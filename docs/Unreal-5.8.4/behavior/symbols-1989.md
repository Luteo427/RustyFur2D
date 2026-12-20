# Записи 1988001–1989000

[По модулям](README.md) · [Предыдущий том](symbols-1988.md) · [Следующий том](symbols-1990.md)

<a id="sym-1988001"></a>

## base::Erase

Source/ThirdParty/WebRTC/5414/Include/base/containers/cxx20_erase_forward_list.h, строка 33 · function

```
size_t base::Erase(std::forward_list<T,Allocator> & container,const Value & value)
```

AST · строки 33–38

```
37 Возвращает EraseIf(container, [&](const T& cur) { return cur == value; })
```

<a id="sym-1988002"></a>

## base::Erase::__anonfac7c9fd0102

Source/ThirdParty/WebRTC/5414/Include/base/containers/cxx20_erase_forward_list.h, строка 37 · function

```
base::Erase::__anonfac7c9fd0102(const T& cur)
```

Лямбда AST · строки 37–37

```
37 Захват лямбды — [&]
37 Возвращает cur == value
```

<a id="sym-1988003"></a>

## base::internal::IterateAndEraseIf

Source/ThirdParty/WebRTC/5414/Include/base/containers/cxx20_erase_internal.h, строка 18 · function

```
size_t base::internal::IterateAndEraseIf(Container & container,Predicate pred)
```

AST · строки 18–27

```
19 Объявляет — size_t old_size = container.size();
20 Цикл — for (auto it = container.begin(), last = container.end(); it != last;)
21   Если (pred(*it))
22     Записывает в it значение container.erase(it)
23   Иначе
24     Операция — ++it
26 Возвращает old_size - container.size()
```

<a id="sym-1988004"></a>

## base::EraseIf

Source/ThirdParty/WebRTC/5414/Include/base/containers/cxx20_erase_list.h, строка 22 · function

```
size_t base::EraseIf(std::list<T,Allocator> & container,Predicate pred)
```

AST · строки 22–26

```
23 Объявляет — size_t old_size = container.size();
24 Вызывает container.remove_if(pred)
25 Возвращает old_size - container.size()
```

<a id="sym-1988005"></a>

## base::Erase

Source/ThirdParty/WebRTC/5414/Include/base/containers/cxx20_erase_list.h, строка 29 · function

```
size_t base::Erase(std::list<T,Allocator> & container,const Value & value)
```

AST · строки 29–34

```
33 Возвращает EraseIf(container, [&](const T& cur) { return cur == value; })
```

<a id="sym-1988006"></a>

## base::Erase::__anona3b2f4090102

Source/ThirdParty/WebRTC/5414/Include/base/containers/cxx20_erase_list.h, строка 33 · function

```
base::Erase::__anona3b2f4090102(const T& cur)
```

Лямбда AST · строки 33–33

```
33 Захват лямбды — [&]
33 Возвращает cur == value
```

<a id="sym-1988007"></a>

## base::EraseIf

Source/ThirdParty/WebRTC/5414/Include/base/containers/cxx20_erase_map.h, строка 24 · function

```
size_t base::EraseIf(std::map<Key,T,Compare,Allocator> & container,Predicate pred)
```

Возвращает результат internal::IterateAndEraseIf с аргументами container, pred. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает internal::IterateAndEraseIf(container, pred)
```

<a id="sym-1988008"></a>

## base::EraseIf

Source/ThirdParty/WebRTC/5414/Include/base/containers/cxx20_erase_map.h, строка 30 · function

```
size_t base::EraseIf(std::multimap<Key,T,Compare,Allocator> & container,Predicate pred)
```

Возвращает результат internal::IterateAndEraseIf с аргументами container, pred. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает internal::IterateAndEraseIf(container, pred)
```

<a id="sym-1988009"></a>

## base::EraseIf

Source/ThirdParty/WebRTC/5414/Include/base/containers/cxx20_erase_set.h, строка 24 · function

```
size_t base::EraseIf(std::set<Key,Compare,Allocator> & container,Predicate pred)
```

Возвращает результат internal::IterateAndEraseIf с аргументами container, pred. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–26

```
25 Возвращает internal::IterateAndEraseIf(container, pred)
```

<a id="sym-1988010"></a>

## base::EraseIf

Source/ThirdParty/WebRTC/5414/Include/base/containers/cxx20_erase_set.h, строка 29 · function

```
size_t base::EraseIf(std::multiset<Key,Compare,Allocator> & container,Predicate pred)
```

Возвращает результат internal::IterateAndEraseIf с аргументами container, pred. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает internal::IterateAndEraseIf(container, pred)
```

<a id="sym-1988011"></a>

## base::Erase

Source/ThirdParty/WebRTC/5414/Include/base/containers/cxx20_erase_string.h, строка 24 · function

```
size_t base::Erase(std::basic_string<CharT,Traits,Allocator> & container,const Value & value)
```

AST · строки 24–30

```
26 Объявляет — auto it = std::remove(container.begin(), container.end(), value);
27 Объявляет — size_t removed = std::distance(it, container.end());
28 Вызывает container.erase(it, container.end())
29 Возвращает removed
```

<a id="sym-1988012"></a>

## base::EraseIf

Source/ThirdParty/WebRTC/5414/Include/base/containers/cxx20_erase_string.h, строка 33 · function

```
size_t base::EraseIf(std::basic_string<CharT,Traits,Allocator> & container,Predicate pred)
```

AST · строки 33–39

```
35 Объявляет — auto it = std::remove_if(container.begin(), container.end(), pred);
36 Объявляет — size_t removed = std::distance(it, container.end());
37 Вызывает container.erase(it, container.end())
38 Возвращает removed
```

<a id="sym-1988013"></a>

## base::EraseIf

Source/ThirdParty/WebRTC/5414/Include/base/containers/cxx20_erase_unordered_map.h, строка 29 · function

```
size_t base::EraseIf(std::unordered_map<Key,T,Hash,KeyEqual,Allocator> & container,Predicate pred)
```

Возвращает результат internal::IterateAndEraseIf с аргументами container, pred. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает internal::IterateAndEraseIf(container, pred)
```

<a id="sym-1988014"></a>

## base::EraseIf

Source/ThirdParty/WebRTC/5414/Include/base/containers/cxx20_erase_unordered_map.h, строка 40 · function

```
size_t base::EraseIf(std::unordered_multimap<Key,T,Hash,KeyEqual,Allocator> & container,Predicate pred)
```

Возвращает результат internal::IterateAndEraseIf с аргументами container, pred. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–44

```
43 Возвращает internal::IterateAndEraseIf(container, pred)
```

<a id="sym-1988015"></a>

## base::EraseIf

Source/ThirdParty/WebRTC/5414/Include/base/containers/cxx20_erase_unordered_set.h, строка 28 · function

```
size_t base::EraseIf(std::unordered_set<Key,Hash,KeyEqual,Allocator> & container,Predicate pred)
```

Возвращает результат internal::IterateAndEraseIf с аргументами container, pred. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–31

```
30 Возвращает internal::IterateAndEraseIf(container, pred)
```

<a id="sym-1988016"></a>

## base::EraseIf

Source/ThirdParty/WebRTC/5414/Include/base/containers/cxx20_erase_unordered_set.h, строка 38 · function

```
size_t base::EraseIf(std::unordered_multiset<Key,Hash,KeyEqual,Allocator> & container,Predicate pred)
```

Возвращает результат internal::IterateAndEraseIf с аргументами container, pred. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–42

```
41 Возвращает internal::IterateAndEraseIf(container, pred)
```

<a id="sym-1988017"></a>

## base::Erase

Source/ThirdParty/WebRTC/5414/Include/base/containers/cxx20_erase_vector.h, строка 24 · function

```
size_t base::Erase(std::vector<T,Allocator> & container,const Value & value)
```

AST · строки 24–29

```
25 Объявляет — auto it = std::remove(container.begin(), container.end(), value);
26 Объявляет — size_t removed = static_cast<size_t>(std::distance(it, container.end()));
27 Вызывает container.erase(it, container.end())
28 Возвращает removed
```

<a id="sym-1988018"></a>

## base::EraseIf

Source/ThirdParty/WebRTC/5414/Include/base/containers/cxx20_erase_vector.h, строка 32 · function

```
size_t base::EraseIf(std::vector<T,Allocator> & container,Predicate pred)
```

AST · строки 32–37

```
33 Объявляет — auto it = std::remove_if(container.begin(), container.end(), pred);
34 Объявляет — size_t removed = static_cast<size_t>(std::distance(it, container.end()));
35 Вызывает container.erase(it, container.end())
36 Возвращает removed
```

<a id="sym-1988019"></a>

## base::Union

Source/ThirdParty/WebRTC/5414/Include/base/containers/enum_set.h, строка 24 · prototype

```
EnumSet<E,Min,Max> base::Union(EnumSet<E,Min,Max> set1,EnumSet<E,Min,Max> set2)
```

[Разбор связанной реализации](symbols-1989.md#sym-1988061)

<a id="sym-1988020"></a>

## base::Intersection

Source/ThirdParty/WebRTC/5414/Include/base/containers/enum_set.h, строка 28 · prototype

```
EnumSet<E,Min,Max> base::Intersection(EnumSet<E,Min,Max> set1,EnumSet<E,Min,Max> set2)
```

[Разбор связанной реализации](symbols-1989.md#sym-1988062)

<a id="sym-1988021"></a>

## base::Difference

Source/ThirdParty/WebRTC/5414/Include/base/containers/enum_set.h, строка 32 · prototype

```
EnumSet<E,Min,Max> base::Difference(EnumSet<E,Min,Max> set1,EnumSet<E,Min,Max> set2)
```

[Разбор связанной реализации](symbols-1989.md#sym-1988063)

<a id="sym-1988022"></a>

## base::EnumSet::InRange

Source/ThirdParty/WebRTC/5414/Include/base/containers/enum_set.h, строка 52 · function

```
bool base::EnumSet::InRange(E value)
```

AST · строки 52–54

```
53 Возвращает (value >= MinEnumValue) && (value <= MaxEnumValue)
```

<a id="sym-1988023"></a>

## base::EnumSet::GetUnderlyingValue

Source/ThirdParty/WebRTC/5414/Include/base/containers/enum_set.h, строка 56 · function

```
enum_underlying_type base::EnumSet::GetUnderlyingValue(E value)
```

AST · строки 56–58

```
57 Возвращает static_cast<enum_underlying_type>(value)
```

<a id="sym-1988024"></a>

## base::EnumSet::Iterator::Iterator

Source/ThirdParty/WebRTC/5414/Include/base/containers/enum_set.h, строка 102 · function

```
base::EnumSet::Iterator::Iterator()
```

AST · строки 102–102

```
102 Инициализирует — : enums_(nullptr), i_(kValueCount)
102 Пустое тело функции.
```

<a id="sym-1988025"></a>

## base::EnumSet::Iterator::~Iterator

Source/ThirdParty/WebRTC/5414/Include/base/containers/enum_set.h, строка 103 · prototype

```
base::EnumSet::Iterator::~Iterator()
```

Явное объявление · строки 103–103

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1988026"></a>

## base::EnumSet::Iterator::operator ==

Source/ThirdParty/WebRTC/5414/Include/base/containers/enum_set.h, строка 105 · function

```
bool base::EnumSet::Iterator::operator ==(const Iterator & other) const
```

Результат определяет оператор == для левого операнда i_ и правого операнда other.i_.

AST · строки 105–105

```
105 Возвращает i_ == other.i_
```

<a id="sym-1988027"></a>

## base::EnumSet::Iterator::operator !=

Source/ThirdParty/WebRTC/5414/Include/base/containers/enum_set.h, строка 107 · function

```
bool base::EnumSet::Iterator::operator !=(const Iterator & other) const
```

AST · строки 107–107

```
107 Возвращает !(*this == other)
```

<a id="sym-1988028"></a>

## base::EnumSet::Iterator::operator *

Source/ThirdParty/WebRTC/5414/Include/base/containers/enum_set.h, строка 109 · function

```
E base::EnumSet::Iterator::operator *() const
```

AST · строки 109–112

```
110 Вызывает DCHECK(Good())
111 Возвращает FromIndex(i_)
```

<a id="sym-1988029"></a>

## base::EnumSet::Iterator::operator ++

Source/ThirdParty/WebRTC/5414/Include/base/containers/enum_set.h, строка 114 · function

```
Iterator & base::EnumSet::Iterator::operator ++()
```

Границы Ctags · строки 114–121

```
115 Вызывает DCHECK(Good())
118 Записывает в i_ значение FindNext(i_ + 1)
120 Возвращает *this
```

<a id="sym-1988030"></a>

## base::EnumSet::Iterator::operator ++

Source/ThirdParty/WebRTC/5414/Include/base/containers/enum_set.h, строка 123 · function

```
Iterator base::EnumSet::Iterator::operator ++(int)
```

AST · строки 123–132

```
124 Вызывает DCHECK(Good())
125 Объявляет — Iterator old(*this);
129 Записывает в i_ значение FindNext(i_ + 1)
131 Возвращает std::move(old)
```

<a id="sym-1988031"></a>

## base::EnumSet::Iterator::Iterator

Source/ThirdParty/WebRTC/5414/Include/base/containers/enum_set.h, строка 137 · function

```
base::EnumSet::Iterator::Iterator(const EnumBitSet & enums)
```

AST · строки 137–138

```
138 Инициализирует — : enums_(&enums), i_(FindNext(0))
138 Пустое тело функции.
```

<a id="sym-1988032"></a>

## base::EnumSet::Iterator::Good

Source/ThirdParty/WebRTC/5414/Include/base/containers/enum_set.h, строка 142 · function

```
bool base::EnumSet::Iterator::Good() const
```

AST · строки 142–142

```
142 Возвращает enums_ && i_ < kValueCount && enums_->test(i_)
```

<a id="sym-1988033"></a>

## base::EnumSet::Iterator::FindNext

Source/ThirdParty/WebRTC/5414/Include/base/containers/enum_set.h, строка 144 · function

```
size_t base::EnumSet::Iterator::FindNext(size_t i)
```

AST · строки 144–149

```
145 Цикл с условием — while ((i < kValueCount) && !enums_->test(i))
146   Операция — ++i
148 Возвращает i
```

<a id="sym-1988034"></a>

## base::EnumSet::EnumSet

Source/ThirdParty/WebRTC/5414/Include/base/containers/enum_set.h, строка 155 · prototype

```
base::EnumSet::EnumSet()
```

Явное объявление · строки 155–155

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1988035"></a>

## base::EnumSet::~EnumSet

Source/ThirdParty/WebRTC/5414/Include/base/containers/enum_set.h, строка 157 · prototype

```
base::EnumSet::~EnumSet()
```

Явное объявление · строки 157–157

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1988036"></a>

## base::EnumSet::single_val_bitstring

Source/ThirdParty/WebRTC/5414/Include/base/containers/enum_set.h, строка 159 · function

```
uint64_t base::EnumSet::single_val_bitstring(E val)
```

AST · строки 159–164

```
160 Объявляет — const uint64_t bitstring = 1;
161 Объявляет — const size_t shift_amount = ToIndex(val);
162 Вызывает CHECK_LT(shift_amount, sizeof(bitstring) * 8)
163 Возвращает bitstring << shift_amount
```

<a id="sym-1988037"></a>

## base::EnumSet::bitstring

Source/ThirdParty/WebRTC/5414/Include/base/containers/enum_set.h, строка 167 · function

```
uint64_t base::EnumSet::bitstring(T...values)
```

AST · строки 167–173

```
168 Объявляет — uint64_t converted[] = {single_val_bitstring(values)...};
169 Объявляет — uint64_t result = 0;
170 Перебор — for (uint64_t e : converted)
171   Обновляет result операцией |= с e
172 Возвращает result
```

<a id="sym-1988038"></a>

## base::EnumSet::EnumSet

Source/ThirdParty/WebRTC/5414/Include/base/containers/enum_set.h, строка 176 · function

```
base::EnumSet::EnumSet(E head,T...tail)
```

AST · строки 176–177

```
177 Инициализирует — : EnumSet(EnumBitSet(bitstring(head, tail...)))
177 Пустое тело функции.
```

<a id="sym-1988039"></a>

## base::EnumSet::All

Source/ThirdParty/WebRTC/5414/Include/base/containers/enum_set.h, строка 180 · function

```
EnumSet base::EnumSet::All()
```

AST · строки 180–182

```
181 Возвращает EnumSet(EnumBitSet((1ULL << kValueCount) - 1))
```

<a id="sym-1988040"></a>

## base::EnumSet::FromRange

Source/ThirdParty/WebRTC/5414/Include/base/containers/enum_set.h, строка 185 · function

```
EnumSet base::EnumSet::FromRange(E start,E end)
```

AST · строки 185–190

```
186 Вызывает CHECK_LE(start, end)
187 Возвращает EnumSet(EnumBitSet( ((single_val_bitstring(end)) - (single_val_bitstring(start))) | (single_val_bitstring(end))))
```

<a id="sym-1988041"></a>

## base::EnumSet::FromEnumBitmask

Source/ThirdParty/WebRTC/5414/Include/base/containers/enum_set.h, строка 202 · function

```
EnumSet base::EnumSet::FromEnumBitmask(const uint64_t bitmask)
```

AST · строки 202–208

```
203 Операция — static_assert(GetUnderlyingValue(kMaxValue) < 64, "The highest enum value must be < 64 for FromEnumBitmask ");
205 Операция — static_assert(GetUnderlyingValue(kMinValue) >= 0, "The lowest enum value must be >= 0 for FromEnumBitmask ");
207 Возвращает EnumSet(EnumBitSet(bitmask >> GetUnderlyingValue(kMinValue)))
```

<a id="sym-1988042"></a>

## base::EnumSet::ToEnumBitmask

Source/ThirdParty/WebRTC/5414/Include/base/containers/enum_set.h, строка 210 · function

```
uint64_t base::EnumSet::ToEnumBitmask() const
```

AST · строки 210–216

```
211 Операция — static_assert(GetUnderlyingValue(kMaxValue) < 64, "The highest enum value must be < 64 for ToEnumBitmask ");
213 Операция — static_assert(GetUnderlyingValue(kMinValue) >= 0, "The lowest enum value must be >= 0 for FromEnumBitmask ");
215 Возвращает enums_.to_ullong() << GetUnderlyingValue(kMinValue)
```

<a id="sym-1988043"></a>

## base::EnumSet::Put

Source/ThirdParty/WebRTC/5414/Include/base/containers/enum_set.h, строка 223 · function

```
void base::EnumSet::Put(E value)
```

AST · строки 223–223

```
223 Вызывает enums_.set(ToIndex(value))
```

<a id="sym-1988044"></a>

## base::EnumSet::PutAll

Source/ThirdParty/WebRTC/5414/Include/base/containers/enum_set.h, строка 226 · function

```
void base::EnumSet::PutAll(EnumSet other)
```

AST · строки 226–226

```
226 Обновляет enums_ операцией |= с other.enums_
```

<a id="sym-1988045"></a>

## base::EnumSet::PutRange

Source/ThirdParty/WebRTC/5414/Include/base/containers/enum_set.h, строка 229 · function

```
void base::EnumSet::PutRange(E start,E end)
```

AST · строки 229–236

```
230 Вызывает CHECK_LE(start, end)
231 Объявляет — size_t endIndexInclusive = ToIndex(end);
232 Цикл — for (size_t current = ToIndex(start); current <= endIndexInclusive; ++current)
234   Вызывает enums_.set(current)
```

<a id="sym-1988046"></a>

## base::EnumSet::RetainAll

Source/ThirdParty/WebRTC/5414/Include/base/containers/enum_set.h, строка 241 · function

```
void base::EnumSet::RetainAll(EnumSet other)
```

AST · строки 241–241

```
241 Обновляет enums_ операцией &= с other.enums_
```

<a id="sym-1988047"></a>

## base::EnumSet::Remove

Source/ThirdParty/WebRTC/5414/Include/base/containers/enum_set.h, строка 244 · function

```
void base::EnumSet::Remove(E value)
```

AST · строки 244–248

```
245 Если (InRange(value))
246   Вызывает enums_.reset(ToIndex(value))
```

<a id="sym-1988048"></a>

## base::EnumSet::RemoveAll

Source/ThirdParty/WebRTC/5414/Include/base/containers/enum_set.h, строка 251 · function

```
void base::EnumSet::RemoveAll(EnumSet other)
```

AST · строки 251–251

```
251 Обновляет enums_ операцией &= с ~other.enums_
```

<a id="sym-1988049"></a>

## base::EnumSet::Clear

Source/ThirdParty/WebRTC/5414/Include/base/containers/enum_set.h, строка 254 · function

```
void base::EnumSet::Clear()
```

Передаёт управление enums_.reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 254–254

```
254 Вызывает enums_.reset()
```

<a id="sym-1988050"></a>

## base::EnumSet::Has

Source/ThirdParty/WebRTC/5414/Include/base/containers/enum_set.h, строка 257 · function

```
bool base::EnumSet::Has(E value) const
```

AST · строки 257–259

```
258 Возвращает InRange(value) && enums_[ToIndex(value)]
```

<a id="sym-1988051"></a>

## base::EnumSet::HasAll

Source/ThirdParty/WebRTC/5414/Include/base/containers/enum_set.h, строка 262 · function

```
bool base::EnumSet::HasAll(EnumSet other) const
```

AST · строки 262–264

```
263 Возвращает (enums_ & other.enums_) == other.enums_
```

<a id="sym-1988052"></a>

## base::EnumSet::Empty

Source/ThirdParty/WebRTC/5414/Include/base/containers/enum_set.h, строка 267 · function

```
bool base::EnumSet::Empty() const
```

AST · строки 267–267

```
267 Возвращает !enums_.any()
```

<a id="sym-1988053"></a>

## base::EnumSet::Size

Source/ThirdParty/WebRTC/5414/Include/base/containers/enum_set.h, строка 270 · function

```
size_t base::EnumSet::Size() const
```

Возвращает результат enums_.count без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 270–270

```
270 Возвращает enums_.count()
```

<a id="sym-1988054"></a>

## base::EnumSet::begin

Source/ThirdParty/WebRTC/5414/Include/base/containers/enum_set.h, строка 273 · function

```
Iterator base::EnumSet::begin() const
```

Возвращает результат Iterator с аргументами enums_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 273–273

```
273 Возвращает Iterator(enums_)
```

<a id="sym-1988055"></a>

## base::EnumSet::end

Source/ThirdParty/WebRTC/5414/Include/base/containers/enum_set.h, строка 277 · function

```
Iterator base::EnumSet::end() const
```

Возвращает результат Iterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 277–277

```
277 Возвращает Iterator()
```

<a id="sym-1988056"></a>

## base::EnumSet::operator ==

Source/ThirdParty/WebRTC/5414/Include/base/containers/enum_set.h, строка 280 · function

```
bool base::EnumSet::operator ==(const EnumSet & other) const
```

Результат определяет оператор == для левого операнда enums_ и правого операнда other.enums_.

AST · строки 280–280

```
280 Возвращает enums_ == other.enums_
```

<a id="sym-1988057"></a>

## base::EnumSet::operator !=

Source/ThirdParty/WebRTC/5414/Include/base/containers/enum_set.h, строка 284 · function

```
bool base::EnumSet::operator !=(const EnumSet & other) const
```

Результат определяет оператор != для левого операнда enums_ и правого операнда other.enums_.

AST · строки 284–284

```
284 Возвращает enums_ != other.enums_
```

<a id="sym-1988058"></a>

## base::EnumSet::EnumSet

Source/ThirdParty/WebRTC/5414/Include/base/containers/enum_set.h, строка 298 · function

```
base::EnumSet::EnumSet(EnumBitSet enums)
```

AST · строки 298–301

```
298 Инициализирует — : enums_(enums)
299 Операция — static_assert(kValueCount <= 64, "Max number of enum values is 64 for constexpr constructor");
```

<a id="sym-1988059"></a>

## base::EnumSet::ToIndex

Source/ThirdParty/WebRTC/5414/Include/base/containers/enum_set.h, строка 304 · function

```
size_t base::EnumSet::ToIndex(E value)
```

AST · строки 304–308

```
305 Вызывает CHECK(InRange(value))
306 Возвращает static_cast<size_t>(GetUnderlyingValue(value)) - static_cast<size_t>(GetUnderlyingValue(MinEnumValue))
```

<a id="sym-1988060"></a>

## base::EnumSet::FromIndex

Source/ThirdParty/WebRTC/5414/Include/base/containers/enum_set.h, строка 310 · function

```
E base::EnumSet::FromIndex(size_t i)
```

AST · строки 310–313

```
311 Вызывает DCHECK_LT(i, kValueCount)
312 Возвращает static_cast<E>(GetUnderlyingValue(MinEnumValue) + i)
```

<a id="sym-1988061"></a>

## base::Union

Source/ThirdParty/WebRTC/5414/Include/base/containers/enum_set.h, строка 330 · function

```
EnumSet<E,Min,Max> base::Union(EnumSet<E,Min,Max> set1,EnumSet<E,Min,Max> set2)
```

AST · строки 330–333

```
332 Возвращает EnumSet<E, Min, Max>(set1.enums_ | set2.enums_)
```

<a id="sym-1988062"></a>

## base::Intersection

Source/ThirdParty/WebRTC/5414/Include/base/containers/enum_set.h, строка 336 · function

```
EnumSet<E,Min,Max> base::Intersection(EnumSet<E,Min,Max> set1,EnumSet<E,Min,Max> set2)
```

AST · строки 336–339

```
338 Возвращает EnumSet<E, Min, Max>(set1.enums_ & set2.enums_)
```

<a id="sym-1988063"></a>

## base::Difference

Source/ThirdParty/WebRTC/5414/Include/base/containers/enum_set.h, строка 342 · function

```
EnumSet<E,Min,Max> base::Difference(EnumSet<E,Min,Max> set1,EnumSet<E,Min,Max> set2)
```

AST · строки 342–345

```
344 Возвращает EnumSet<E, Min, Max>(set1.enums_ & ~set2.enums_)
```

<a id="sym-1988064"></a>

## base::Extend

Source/ThirdParty/WebRTC/5414/Include/base/containers/extend.h, строка 16 · function

```
void base::Extend(std::vector<T> & dst,std::vector<T> && src)
```

AST · строки 16–20

```
17 Вызывает dst.insert(dst.end(), std::make_move_iterator(src.begin()), std::make_move_iterator(src.end()))
19 Вызывает src.clear()
```

<a id="sym-1988065"></a>

## base::Extend

Source/ThirdParty/WebRTC/5414/Include/base/containers/extend.h, строка 25 · function

```
void base::Extend(std::vector<T> & dst,const std::vector<T> & src)
```

AST · строки 25–27

```
26 Вызывает dst.insert(dst.end(), src.begin(), src.end())
```

<a id="sym-1988066"></a>

## base::CHECK

Source/ThirdParty/WebRTC/5414/Include/base/containers/fixed_flat_map.h, строка 104 · prototype

```
base::CHECK(internal::is_sorted_and_unique (data,value_comp))
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 21](symbols-1989.md#sym-1988762)

<a id="sym-1988067"></a>

## base::CHECK

Source/ThirdParty/WebRTC/5414/Include/base/containers/fixed_flat_set.h, строка 94 · prototype

```
base::CHECK(internal::is_sorted_and_unique (data,comp))
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 21](symbols-1989.md#sym-1988762)

<a id="sym-1988068"></a>

## base::internal::GetFirst::operator ()

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_map.h, строка 25 · function

```
const Key & base::internal::GetFirst::operator ()(const std::pair<Key,Mapped> & p) const
```

Границы Ctags · строки 25–27

```
26 Возвращает p.first
```

<a id="sym-1988069"></a>

## base::flat_map::at

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_map.h, строка 216 · prototype

```
mapped_type & base::flat_map::at(const K & key)
```

[Разбор связанной реализации](symbols-1989.md#sym-1988079)

Комментарий исходника

```
Out-of-bound calls to at() will CHECK.
```

<a id="sym-1988070"></a>

## base::flat_map::at

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_map.h, строка 218 · prototype

```
const mapped_type & base::flat_map::at(const K & key) const
```

[Разбор связанной реализации](symbols-1989.md#sym-1988080)

<a id="sym-1988071"></a>

## base::flat_map::operator []

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_map.h, строка 228 · prototype

```
mapped_type & base::flat_map::operator [](const key_type & key)
```

[Разбор связанной реализации](symbols-1989.md#sym-1988081)

<a id="sym-1988072"></a>

## base::flat_map::operator []

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_map.h, строка 229 · prototype

```
mapped_type & base::flat_map::operator [](key_type && key)
```

[Разбор связанной реализации](symbols-1989.md#sym-1988082)

<a id="sym-1988073"></a>

## base::flat_map::insert_or_assign

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_map.h, строка 232 · prototype

```
std::pair<iterator,bool> base::flat_map::insert_or_assign(K && key,M && obj)
```

[Разбор связанной реализации](symbols-1989.md#sym-1988083)

<a id="sym-1988074"></a>

## base::flat_map::insert_or_assign

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_map.h, строка 234 · prototype

```
iterator base::flat_map::insert_or_assign(const_iterator hint,K && key,M && obj)
```

[Разбор связанной реализации](symbols-1989.md#sym-1988084)

<a id="sym-1988075"></a>

## base::flat_map::try_emplace

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_map.h, строка 239 · prototype

```
std::enable_if_t<std::is_constructible<key_type,K &&>::value,std::pair<iterator,bool>> base::flat_map::try_emplace(K && key,Args &&...args)
```

[Разбор связанной реализации](symbols-1989.md#sym-1988085)

<a id="sym-1988076"></a>

## base::flat_map::try_emplace

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_map.h, строка 243 · prototype

```
std::enable_if_t<std::is_constructible<key_type,K &&>::value,iterator> base::flat_map::try_emplace(const_iterator hint,K && key,Args &&...args)
```

[Разбор связанной реализации](symbols-1989.md#sym-1988086)

<a id="sym-1988077"></a>

## base::flat_map::swap

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_map.h, строка 250 · prototype

```
void base::flat_map::swap(flat_map & other)
```

[Разбор связанной реализации](symbols-1989.md#sym-1988087)

<a id="sym-1988078"></a>

## base::swap

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_map.h, строка 252 · function

```
void base::swap(flat_map & lhs,flat_map & rhs)
```

Передаёт управление lhs.swap с аргументами rhs. Сам вызов записан как отдельная инструкция.

AST · строки 252–252

```
252 Вызывает lhs.swap(rhs)
```

<a id="sym-1988079"></a>

## base::flat_map::at

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_map.h, строка 260 · function

```
mapped_type & base::flat_map::at(const K & key)
```

AST · строки 260–265

```
262 Объявляет — iterator found = tree::find(key);
263 Вызывает CHECK(found != tree::end())
264 Возвращает found->second
```

<a id="sym-1988080"></a>

## base::flat_map::at

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_map.h, строка 269 · function

```
const mapped_type & base::flat_map::at(const K & key) const
```

AST · строки 269–274

```
271 Объявляет — const_iterator found = tree::find(key);
272 Вызывает CHECK(found != tree::cend())
273 Возвращает found->second
```

<a id="sym-1988081"></a>

## base::flat_map::operator []

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_map.h, строка 280 · function

```
mapped_type & base::flat_map::operator [](const key_type & key)
```

AST · строки 280–286

```
282 Объявляет — iterator found = tree::lower_bound(key);
283 Если (found == tree::end() || tree::key_comp()(key, found->first))
284   Записывает в found значение tree::unsafe_emplace(found, key, mapped_type())
285 Возвращает found->second
```

<a id="sym-1988082"></a>

## base::flat_map::operator []

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_map.h, строка 289 · function

```
mapped_type & base::flat_map::operator [](key_type && key)
```

AST · строки 289–295

```
291 Объявляет — iterator found = tree::lower_bound(key);
292 Если (found == tree::end() || tree::key_comp()(key, found->first))
293   Записывает в found значение tree::unsafe_emplace(found, std::move(key), mapped_type())
294 Возвращает found->second
```

<a id="sym-1988083"></a>

## base::flat_map::insert_or_assign

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_map.h, строка 299 · function

```
std::pair<iterator,bool> base::flat_map::insert_or_assign(K && key,M && obj)
```

AST · строки 299–307

```
302 Объявляет — auto result = tree::emplace_key_args(key, std::forward<K>(key), std::forward<M>(obj));
304 Если (!result.second)
305   Записывает в result.first->second значение std::forward<M>(obj)
306 Возвращает result
```

<a id="sym-1988084"></a>

## base::flat_map::insert_or_assign

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_map.h, строка 311 · function

```
iterator base::flat_map::insert_or_assign(const_iterator hint,K && key,M && obj)
```

AST · строки 311–320

```
315 Объявляет — auto result = tree::emplace_hint_key_args(hint, key, std::forward<K>(key), std::forward<M>(obj));
317 Если (!result.second)
318   Записывает в result.first->second значение std::forward<M>(obj)
319 Возвращает result.first
```

<a id="sym-1988085"></a>

## base::flat_map::try_emplace

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_map.h, строка 324 · function

```
std::enable_if_t<std::is_constructible<key_type,K &&>::value,std::pair<iterator,bool>> base::flat_map::try_emplace(K && key,Args &&...args)
```

AST · строки 324–332

```
328 Возвращает tree::emplace_key_args( key, std::piecewise_construct, std::forward_as_tuple(std::forward<K>(key)), std::forward_as_tuple(std::forward<Args>(args)...))
```

<a id="sym-1988086"></a>

## base::flat_map::try_emplace

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_map.h, строка 336 · function

```
std::enable_if_t<std::is_constructible<key_type,K &&>::value,iterator> base::flat_map::try_emplace(const_iterator hint,K && key,Args &&...args)
```

AST · строки 336–345

```
340 Возвращает tree::emplace_hint_key_args( hint, key, std::piecewise_construct, std::forward_as_tuple(std::forward<K>(key)), std::forward_as_tuple(std::forward<Args>(args)...)) .first
```

<a id="sym-1988087"></a>

## base::flat_map::swap

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_map.h, строка 351 · function

```
void base::flat_map::swap(flat_map & other)
```

Передаёт управление tree::swap с аргументами other. Сам вызов записан как отдельная инструкция.

AST · строки 351–353

```
352 Вызывает tree::swap(other)
```

<a id="sym-1988088"></a>

## base::MakeFlatMap

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_map.h, строка 373 · function

```
flat_map<Key,Mapped,KeyCompare,Container> base::MakeFlatMap(const InputContainer & unprojected_elements,const KeyCompare & comp=KeyCompare (),const Projection & proj=Projection ())
```

AST · строки 373–383

```
377 Объявляет — Container elements;
378 Вызывает internal::ReserveIfSupported(elements, unprojected_elements)
379 Вызывает base::ranges::transform(unprojected_elements, std::back_inserter(elements), proj)
381 Возвращает flat_map<Key, Mapped, KeyCompare, Container>(std::move(elements), comp)
```

<a id="sym-1988089"></a>

## base::MakeFlatSet

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_set.h, строка 173 · function

```
flat_set<Key,Compare,Container> base::MakeFlatSet(const InputContainer & unprojected_elements,const Compare & comp=Compare (),const Projection & proj=Projection ())
```

AST · строки 173–182

```
177 Объявляет — Container elements;
178 Вызывает internal::ReserveIfSupported(elements, unprojected_elements)
179 Вызывает base::ranges::transform(unprojected_elements, std::back_inserter(elements), proj)
181 Возвращает flat_set<Key, Compare, Container>(std::move(elements), comp)
```

<a id="sym-1988090"></a>

## base::sorted_unique_t::sorted_unique_t

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 26 · prototype

```
base::sorted_unique_t::sorted_unique_t()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1988091"></a>

## base::internal::is_sorted_and_unique

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 35 · function

```
bool base::internal::is_sorted_and_unique(const Range & range,Comp comp)
```

AST · строки 35–40

```
39 Возвращает ranges::adjacent_find(range, base::not_fn(comp)) == ranges::end(range)
```

<a id="sym-1988092"></a>

## base::internal::ToArrayImpl

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 65 · function

```
std::array<U,N> base::internal::ToArrayImpl(const T (& data)[N],std::index_sequence<I...>)
```

AST · строки 65–68

```
67 Возвращает {{data[I]...}}
```

<a id="sym-1988093"></a>

## base::internal::ToArray

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 71 · function

```
std::array<U,N> base::internal::ToArray(const T (& data)[N])
```

AST · строки 71–73

```
72 Возвращает ToArrayImpl<U>(data, std::make_index_sequence<N>())
```

<a id="sym-1988094"></a>

## base::internal::ReserveIfSupported

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 77 · function

```
void base::internal::ReserveIfSupported(const T &,const U &)
```

AST · строки 77–77

```
77 Пустое тело функции.
```

<a id="sym-1988095"></a>

## base::internal::ReserveIfSupported

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 80 · function

```
decltype(container.reserve (std::size (source)),void ()) base::internal::ReserveIfSupported(T & container,const U & source)
```

AST · строки 80–83

```
82 Вызывает container.reserve(std::size(source))
```

<a id="sym-1988096"></a>

## base::internal::Assign

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 88 · function

```
void base::internal::Assign(T & lhs,T && rhs)
```

AST · строки 88–90

```
89 Записывает в lhs значение std::move(rhs)
```

<a id="sym-1988097"></a>

## base::internal::Assign

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 93 · function

```
void base::internal::Assign(std::pair<T,U> & lhs,std::pair<T,U> && rhs)
```

AST · строки 93–96

```
94 Вызывает Assign(lhs.first, std::move(rhs.first))
95 Вызывает Assign(lhs.second, std::move(rhs.second))
```

<a id="sym-1988098"></a>

## base::internal::Swap

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 100 · function

```
void base::internal::Swap(T & lhs,T & rhs)
```

AST · строки 100–104

```
101 Объявляет — T tmp = std::move(lhs);
102 Вызывает Assign(lhs, std::move(rhs))
103 Вызывает Assign(rhs, std::move(tmp))
```

<a id="sym-1988099"></a>

## base::internal::Prev

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 108 · function

```
BidirIt base::internal::Prev(BidirIt it)
```

AST · строки 108–110

```
109 Возвращает --it
```

<a id="sym-1988100"></a>

## base::internal::Next

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 114 · function

```
InputIt base::internal::Next(InputIt it)
```

AST · строки 114–116

```
115 Возвращает ++it
```

<a id="sym-1988101"></a>

## base::internal::InsertionSort

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 123 · function

```
void base::internal::InsertionSort(BidirIt first,BidirIt last,const Compare & comp)
```

AST · строки 123–131

```
124 Если (first == last)
125   Завершает вызов без значения
127 Цикл — for (auto it = Next(first); it != last; ++it)
128   Цикл — for (auto curr = it; curr != first && comp(*curr, *Prev(curr)); --curr)
129     Вызывает Swap(*curr, *Prev(curr))
```

<a id="sym-1988102"></a>

## base::internal::flat_tree::value_compare::operator ()

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 158 · function

```
bool base::internal::flat_tree::value_compare::operator ()(const value_type & left,const value_type & right) const
```

AST · строки 158–162

```
160 Объявляет — GetKeyFromValue extractor;
161 Возвращает comp(extractor(left), extractor(right))
```

<a id="sym-1988103"></a>

## base::internal::flat_tree::flat_tree

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 195 · prototype

```
base::internal::flat_tree::flat_tree()
```

Явное объявление · строки 195–195

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1988104"></a>

## base::internal::flat_tree::flat_tree

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 196 · prototype

```
base::internal::flat_tree::flat_tree(const flat_tree &)
```

Явное объявление · строки 196–196

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1988105"></a>

## base::internal::flat_tree::flat_tree

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 197 · prototype

```
base::internal::flat_tree::flat_tree(flat_tree &&)
```

Явное объявление · строки 197–197

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1988106"></a>

## base::internal::flat_tree::flat_tree

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 199 · prototype

```
base::internal::flat_tree::flat_tree(const key_compare & comp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1988107"></a>

## base::internal::flat_tree::flat_tree

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 202 · prototype

```
base::internal::flat_tree::flat_tree(InputIterator first,InputIterator last,const key_compare & comp=key_compare ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1988108"></a>

## base::internal::flat_tree::flat_tree

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 206 · prototype

```
base::internal::flat_tree::flat_tree(const container_type & items,const key_compare & comp=key_compare ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1988109"></a>

## base::internal::flat_tree::flat_tree

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 209 · prototype

```
base::internal::flat_tree::flat_tree(container_type && items,const key_compare & comp=key_compare ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1988110"></a>

## base::internal::flat_tree::flat_tree

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 211 · prototype

```
base::internal::flat_tree::flat_tree(std::initializer_list<value_type> ilist,const key_compare & comp=key_compare ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1988111"></a>

## base::internal::flat_tree::flat_tree

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 215 · prototype

```
base::internal::flat_tree::flat_tree(sorted_unique_t,InputIterator first,InputIterator last,const key_compare & comp=key_compare ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1988112"></a>

## base::internal::flat_tree::flat_tree

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 220 · prototype

```
base::internal::flat_tree::flat_tree(sorted_unique_t,const container_type & items,const key_compare & comp=key_compare ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1988113"></a>

## base::internal::flat_tree::flat_tree

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 224 · prototype

```
base::internal::flat_tree::flat_tree(sorted_unique_t,container_type && items,const key_compare & comp=key_compare ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1988114"></a>

## base::internal::flat_tree::flat_tree

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 228 · prototype

```
base::internal::flat_tree::flat_tree(sorted_unique_t,std::initializer_list<value_type> ilist,const key_compare & comp=key_compare ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1988115"></a>

## base::internal::flat_tree::~flat_tree

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 232 · prototype

```
base::internal::flat_tree::~flat_tree()
```

Явное объявление · строки 232–232

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1988116"></a>

## base::internal::flat_tree::operator =

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 239 · prototype

```
flat_tree & base::internal::flat_tree::operator =(const flat_tree &)
```

Явное объявление · строки 239–239

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1988117"></a>

## base::internal::flat_tree::operator =

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 240 · prototype

```
flat_tree & base::internal::flat_tree::operator =(flat_tree &&)
```

Явное объявление · строки 240–240

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1988118"></a>

## base::internal::flat_tree::operator =

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 242 · prototype

```
flat_tree & base::internal::flat_tree::operator =(std::initializer_list<value_type> ilist)
```

[Разбор связанной реализации](symbols-1989.md#sym-1988204)

Комментарий исходника

```
Takes the first if there are duplicates in the initializer list.
```

<a id="sym-1988119"></a>

## base::internal::flat_tree::reserve

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 253 · prototype

```
void base::internal::flat_tree::reserve(size_type new_capacity)
```

[Разбор связанной реализации](symbols-1989.md#sym-1988205)

<a id="sym-1988120"></a>

## base::internal::flat_tree::capacity

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 254 · prototype

```
size_type base::internal::flat_tree::capacity() const
```

[Разбор связанной реализации](symbols-1989.md#sym-1988206)

<a id="sym-1988121"></a>

## base::internal::flat_tree::shrink_to_fit

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 255 · prototype

```
void base::internal::flat_tree::shrink_to_fit()
```

[Разбор связанной реализации](symbols-1989.md#sym-1988207)

<a id="sym-1988122"></a>

## base::internal::flat_tree::clear

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 262 · prototype

```
void base::internal::flat_tree::clear()
```

[Разбор связанной реализации](symbols-1989.md#sym-1988208)

<a id="sym-1988123"></a>

## base::internal::flat_tree::size

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 264 · prototype

```
size_type base::internal::flat_tree::size() const
```

[Разбор связанной реализации](symbols-1989.md#sym-1988209)

<a id="sym-1988124"></a>

## base::internal::flat_tree::max_size

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 265 · prototype

```
size_type base::internal::flat_tree::max_size() const
```

[Разбор связанной реализации](symbols-1989.md#sym-1988210)

<a id="sym-1988125"></a>

## base::internal::flat_tree::empty

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 266 · prototype

```
bool base::internal::flat_tree::empty() const
```

[Разбор связанной реализации](symbols-1989.md#sym-1988211)

<a id="sym-1988126"></a>

## base::internal::flat_tree::begin

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 274 · prototype

```
iterator base::internal::flat_tree::begin()
```

[Разбор связанной реализации](symbols-1989.md#sym-1988212)

<a id="sym-1988127"></a>

## base::internal::flat_tree::begin

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 275 · prototype

```
const_iterator base::internal::flat_tree::begin() const
```

[Разбор связанной реализации](symbols-1989.md#sym-1988213)

<a id="sym-1988128"></a>

## base::internal::flat_tree::cbegin

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 276 · prototype

```
const_iterator base::internal::flat_tree::cbegin() const
```

[Разбор связанной реализации](symbols-1989.md#sym-1988214)

<a id="sym-1988129"></a>

## base::internal::flat_tree::end

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 278 · prototype

```
iterator base::internal::flat_tree::end()
```

[Разбор связанной реализации](symbols-1989.md#sym-1988215)

<a id="sym-1988130"></a>

## base::internal::flat_tree::end

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 279 · prototype

```
const_iterator base::internal::flat_tree::end() const
```

[Разбор связанной реализации](symbols-1989.md#sym-1988216)

<a id="sym-1988131"></a>

## base::internal::flat_tree::cend

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 280 · prototype

```
const_iterator base::internal::flat_tree::cend() const
```

[Разбор связанной реализации](symbols-1989.md#sym-1988217)

<a id="sym-1988132"></a>

## base::internal::flat_tree::rbegin

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 282 · prototype

```
reverse_iterator base::internal::flat_tree::rbegin()
```

[Разбор связанной реализации](symbols-1989.md#sym-1988218)

<a id="sym-1988133"></a>

## base::internal::flat_tree::rbegin

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 283 · prototype

```
const_reverse_iterator base::internal::flat_tree::rbegin() const
```

[Разбор связанной реализации](symbols-1989.md#sym-1988219)

<a id="sym-1988134"></a>

## base::internal::flat_tree::crbegin

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 284 · prototype

```
const_reverse_iterator base::internal::flat_tree::crbegin() const
```

[Разбор связанной реализации](symbols-1989.md#sym-1988220)

<a id="sym-1988135"></a>

## base::internal::flat_tree::rend

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 286 · prototype

```
reverse_iterator base::internal::flat_tree::rend()
```

[Разбор связанной реализации](symbols-1989.md#sym-1988221)

<a id="sym-1988136"></a>

## base::internal::flat_tree::rend

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 287 · prototype

```
const_reverse_iterator base::internal::flat_tree::rend() const
```

[Разбор связанной реализации](symbols-1989.md#sym-1988222)

<a id="sym-1988137"></a>

## base::internal::flat_tree::crend

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 288 · prototype

```
const_reverse_iterator base::internal::flat_tree::crend() const
```

[Разбор связанной реализации](symbols-1989.md#sym-1988223)

<a id="sym-1988138"></a>

## base::internal::flat_tree::insert

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 300 · prototype

```
std::pair<iterator,bool> base::internal::flat_tree::insert(const value_type & val)
```

[Разбор связанной реализации](symbols-1989.md#sym-1988224)

<a id="sym-1988139"></a>

## base::internal::flat_tree::insert

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 301 · prototype

```
std::pair<iterator,bool> base::internal::flat_tree::insert(value_type && val)
```

[Разбор связанной реализации](symbols-1989.md#sym-1988225)

<a id="sym-1988140"></a>

## base::internal::flat_tree::insert

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 303 · prototype

```
iterator base::internal::flat_tree::insert(const_iterator position_hint,const value_type & x)
```

[Разбор связанной реализации](symbols-1989.md#sym-1988226)

<a id="sym-1988141"></a>

## base::internal::flat_tree::insert

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 304 · prototype

```
iterator base::internal::flat_tree::insert(const_iterator position_hint,value_type && x)
```

[Разбор связанной реализации](symbols-1989.md#sym-1988227)

<a id="sym-1988142"></a>

## base::internal::flat_tree::insert

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 309 · prototype

```
void base::internal::flat_tree::insert(InputIterator first,InputIterator last)
```

[Разбор связанной реализации](symbols-1989.md#sym-1988228)

Комментарий исходника

```
This method inserts the values from the range [first, last) into the
current tree.
```

<a id="sym-1988143"></a>

## base::internal::flat_tree::emplace

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 312 · prototype

```
std::pair<iterator,bool> base::internal::flat_tree::emplace(Args &&...args)
```

[Разбор связанной реализации](symbols-1989.md#sym-1988230)

<a id="sym-1988144"></a>

## base::internal::flat_tree::emplace_hint

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 315 · prototype

```
iterator base::internal::flat_tree::emplace_hint(const_iterator position_hint,Args &&...args)
```

[Разбор связанной реализации](symbols-1989.md#sym-1988231)

<a id="sym-1988145"></a>

## base::internal::flat_tree::extract

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 324 · prototype

```
container_type base::internal::flat_tree::extract()
```

Комментарий исходника

```
Extracts the container_type and returns it to the caller. Ensures that
`this` is `empty()` afterwards.
```

<a id="sym-1988146"></a>

## base::internal::flat_tree::replace

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 328 · prototype

```
void base::internal::flat_tree::replace(container_type && body)
```

[Разбор связанной реализации](symbols-1989.md#sym-1988233)

Комментарий исходника

```
Replaces the container_type with `body`. Expects that `body` is sorted
and has no repeated elements with regard to value_comp().
```

<a id="sym-1988147"></a>

## base::internal::flat_tree::erase

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 341 · prototype

```
iterator base::internal::flat_tree::erase(iterator position)
```

[Разбор связанной реализации](symbols-1989.md#sym-1988234)

<a id="sym-1988148"></a>

## base::internal::flat_tree::erase

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 345 · prototype

```
iterator base::internal::flat_tree::erase(const_iterator position)
```

[Разбор связанной реализации](symbols-1989.md#sym-1988235)

Комментарий исходника

```
Artificially templatized to break ambiguity if `iterator` and
`const_iterator` are the same type.
```

<a id="sym-1988149"></a>

## base::internal::flat_tree::erase

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 346 · prototype

```
iterator base::internal::flat_tree::erase(const_iterator first,const_iterator last)
```

[Разбор связанной реализации](symbols-1989.md#sym-1988238)

<a id="sym-1988150"></a>

## base::internal::flat_tree::erase

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 347 · prototype

```
size_type base::internal::flat_tree::erase(const Key & key)
```

[Разбор связанной реализации](symbols-1989.md#sym-1988236)

<a id="sym-1988151"></a>

## base::internal::flat_tree::erase

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 349 · prototype

```
size_type base::internal::flat_tree::erase(const K & key)
```

[Разбор связанной реализации](symbols-1989.md#sym-1988237)

<a id="sym-1988152"></a>

## base::internal::flat_tree::key_comp

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 354 · prototype

```
key_compare base::internal::flat_tree::key_comp() const
```

[Разбор связанной реализации](symbols-1989.md#sym-1988239)

<a id="sym-1988153"></a>

## base::internal::flat_tree::value_comp

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 355 · prototype

```
value_compare base::internal::flat_tree::value_comp() const
```

[Разбор связанной реализации](symbols-1989.md#sym-1988240)

<a id="sym-1988154"></a>

## base::internal::flat_tree::count

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 362 · prototype

```
size_type base::internal::flat_tree::count(const Key & key) const
```

[Разбор связанной реализации](symbols-1989.md#sym-1988242)

<a id="sym-1988155"></a>

## base::internal::flat_tree::count

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 364 · prototype

```
size_type base::internal::flat_tree::count(const K & key) const
```

[Разбор связанной реализации](symbols-1989.md#sym-1988241)

<a id="sym-1988156"></a>

## base::internal::flat_tree::find

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 366 · prototype

```
iterator base::internal::flat_tree::find(const Key & key)
```

[Разбор связанной реализации](symbols-1989.md#sym-1988243)

<a id="sym-1988157"></a>

## base::internal::flat_tree::find

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 367 · prototype

```
const_iterator base::internal::flat_tree::find(const Key & key) const
```

[Разбор связанной реализации](symbols-1989.md#sym-1988244)

<a id="sym-1988158"></a>

## base::internal::flat_tree::find

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 369 · prototype

```
iterator base::internal::flat_tree::find(const K & key)
```

[Разбор связанной реализации](symbols-1989.md#sym-1988245)

<a id="sym-1988159"></a>

## base::internal::flat_tree::find

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 371 · prototype

```
const_iterator base::internal::flat_tree::find(const K & key) const
```

[Разбор связанной реализации](symbols-1989.md#sym-1988246)

<a id="sym-1988160"></a>

## base::internal::flat_tree::contains

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 373 · prototype

```
bool base::internal::flat_tree::contains(const Key & key) const
```

[Разбор связанной реализации](symbols-1989.md#sym-1988247)

<a id="sym-1988161"></a>

## base::internal::flat_tree::contains

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 375 · prototype

```
bool base::internal::flat_tree::contains(const K & key) const
```

[Разбор связанной реализации](symbols-1989.md#sym-1988248)

<a id="sym-1988162"></a>

## base::internal::flat_tree::equal_range

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 377 · prototype

```
std::pair<iterator,iterator> base::internal::flat_tree::equal_range(const Key & key)
```

[Разбор связанной реализации](symbols-1989.md#sym-1988249)

<a id="sym-1988163"></a>

## base::internal::flat_tree::equal_range

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 378 · prototype

```
std::pair<const_iterator,const_iterator> base::internal::flat_tree::equal_range(const Key & key) const
```

[Разбор связанной реализации](symbols-1989.md#sym-1988250)

<a id="sym-1988164"></a>

## base::internal::flat_tree::equal_range

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 380 · prototype

```
std::pair<iterator,iterator> base::internal::flat_tree::equal_range(const K & key)
```

[Разбор связанной реализации](symbols-1989.md#sym-1988251)

<a id="sym-1988165"></a>

## base::internal::flat_tree::equal_range

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 382 · prototype

```
std::pair<const_iterator,const_iterator> base::internal::flat_tree::equal_range(const K & key) const
```

[Разбор связанной реализации](symbols-1989.md#sym-1988252)

<a id="sym-1988166"></a>

## base::internal::flat_tree::lower_bound

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 384 · prototype

```
iterator base::internal::flat_tree::lower_bound(const Key & key)
```

[Разбор связанной реализации](symbols-1989.md#sym-1988253)

<a id="sym-1988167"></a>

## base::internal::flat_tree::lower_bound

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 385 · prototype

```
const_iterator base::internal::flat_tree::lower_bound(const Key & key) const
```

[Разбор связанной реализации](symbols-1989.md#sym-1988254)

<a id="sym-1988168"></a>

## base::internal::flat_tree::lower_bound

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 387 · prototype

```
iterator base::internal::flat_tree::lower_bound(const K & key)
```

[Разбор связанной реализации](symbols-1989.md#sym-1988255)

<a id="sym-1988169"></a>

## base::internal::flat_tree::lower_bound

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 389 · prototype

```
const_iterator base::internal::flat_tree::lower_bound(const K & key) const
```

[Разбор связанной реализации](symbols-1989.md#sym-1988256)

<a id="sym-1988170"></a>

## base::internal::flat_tree::upper_bound

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 391 · prototype

```
iterator base::internal::flat_tree::upper_bound(const Key & key)
```

[Разбор связанной реализации](symbols-1989.md#sym-1988257)

<a id="sym-1988171"></a>

## base::internal::flat_tree::upper_bound

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 392 · prototype

```
const_iterator base::internal::flat_tree::upper_bound(const Key & key) const
```

[Разбор связанной реализации](symbols-1989.md#sym-1988258)

<a id="sym-1988172"></a>

## base::internal::flat_tree::upper_bound

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 394 · prototype

```
iterator base::internal::flat_tree::upper_bound(const K & key)
```

[Разбор связанной реализации](symbols-1989.md#sym-1988259)

<a id="sym-1988173"></a>

## base::internal::flat_tree::upper_bound

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 396 · prototype

```
const_iterator base::internal::flat_tree::upper_bound(const K & key) const
```

[Разбор связанной реализации](symbols-1989.md#sym-1988260)

<a id="sym-1988174"></a>

## base::internal::flat_tree::swap

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 409 · prototype

```
void base::internal::flat_tree::swap(flat_tree & other)
```

[Разбор связанной реализации](symbols-1989.md#sym-1988261)

<a id="sym-1988175"></a>

## base::internal::operator ==

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 411 · function

```
bool base::internal::operator ==(const flat_tree & lhs,const flat_tree & rhs)
```

Результат определяет оператор == для левого операнда lhs.body_ и правого операнда rhs.body_.

AST · строки 411–413

```
412 Возвращает lhs.body_ == rhs.body_
```

<a id="sym-1988176"></a>

## base::internal::operator !=

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 415 · function

```
bool base::internal::operator !=(const flat_tree & lhs,const flat_tree & rhs)
```

AST · строки 415–417

```
416 Возвращает !(lhs == rhs)
```

<a id="sym-1988177"></a>

## base::internal::operator <

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 419 · function

```
bool base::internal::operator <(const flat_tree & lhs,const flat_tree & rhs)
```

Результат определяет оператор < для левого операнда lhs.body_ и правого операнда rhs.body_.

AST · строки 419–421

```
420 Возвращает lhs.body_ < rhs.body_
```

<a id="sym-1988178"></a>

## base::internal::operator >

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 423 · function

```
bool base::internal::operator >(const flat_tree & lhs,const flat_tree & rhs)
```

Результат определяет оператор < для левого операнда rhs и правого операнда lhs.

AST · строки 423–425

```
424 Возвращает rhs < lhs
```

<a id="sym-1988179"></a>

## base::internal::operator >=

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 427 · function

```
bool base::internal::operator >=(const flat_tree & lhs,const flat_tree & rhs)
```

AST · строки 427–429

```
428 Возвращает !(lhs < rhs)
```

<a id="sym-1988180"></a>

## base::internal::operator <=

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 431 · function

```
bool base::internal::operator <=(const flat_tree & lhs,const flat_tree & rhs)
```

AST · строки 431–433

```
432 Возвращает !(lhs > rhs)
```

<a id="sym-1988181"></a>

## base::internal::swap

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 435 · function

```
void base::internal::swap(flat_tree & lhs,flat_tree & rhs)
```

Передаёт управление lhs.swap с аргументами rhs. Сам вызов записан как отдельная инструкция.

AST · строки 435–435

```
435 Вызывает lhs.swap(rhs)
```

<a id="sym-1988182"></a>

## base::internal::flat_tree::unsafe_emplace

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 441 · prototype

```
iterator base::internal::flat_tree::unsafe_emplace(const_iterator position,Args &&...args)
```

[Разбор связанной реализации](symbols-1989.md#sym-1988262)

Комментарий исходника

```
Emplaces a new item into the tree that is known not to be in it. This
is for implementing map operator[].
```

<a id="sym-1988183"></a>

## base::internal::flat_tree::emplace_key_args

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 448 · prototype

```
std::pair<iterator,bool> base::internal::flat_tree::emplace_key_args(const K & key,Args &&...args)
```

[Разбор связанной реализации](symbols-1989.md#sym-1988263)

Комментарий исходника

```
Attempts to emplace a new element with key |key|. Only if |key| is not yet
present, construct value_type from |args| and insert it. Returns an
iterator to the element with key |key| and a bool indicating whether an
insertion happened.
```

<a id="sym-1988184"></a>

## base::internal::flat_tree::emplace_hint_key_args

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 453 · prototype

```
std::pair<iterator,bool> base::internal::flat_tree::emplace_hint_key_args(const_iterator hint,const K & key,Args &&...args)
```

[Разбор связанной реализации](symbols-1989.md#sym-1988264)

Комментарий исходника

```
Similar to |emplace_key_args|, but checks |hint| first as a possible
insertion position.
```

<a id="sym-1988185"></a>

## base::internal::flat_tree::KeyValueCompare::KeyValueCompare

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 462 · function

```
base::internal::flat_tree::KeyValueCompare::KeyValueCompare(const key_compare & comp)
```

AST · строки 462–462

```
462 Инициализирует — : comp_(comp)
462 Пустое тело функции.
```

<a id="sym-1988186"></a>

## base::internal::flat_tree::KeyValueCompare::operator ()

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 465 · function

```
bool base::internal::flat_tree::KeyValueCompare::operator ()(const T & lhs,const U & rhs) const
```

AST · строки 465–467

```
466 Возвращает comp_(extract_if_value_type(lhs), extract_if_value_type(rhs))
```

<a id="sym-1988187"></a>

## base::internal::flat_tree::KeyValueCompare::extract_if_value_type

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 470 · function

```
const key_type & base::internal::flat_tree::KeyValueCompare::extract_if_value_type(const value_type & v) const
```

Границы Ctags · строки 470–473

```
471 Объявляет — GetKeyFromValue extractor;
472 Возвращает extractor(v)
```

<a id="sym-1988188"></a>

## base::internal::flat_tree::KeyValueCompare::extract_if_value_type

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 476 · function

```
const K & base::internal::flat_tree::KeyValueCompare::extract_if_value_type(const K & k) const
```

Границы Ctags · строки 476–478

```
477 Возвращает k
```

<a id="sym-1988189"></a>

## base::internal::flat_tree::const_cast_it

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 483 · function

```
iterator base::internal::flat_tree::const_cast_it(const_iterator c_it)
```

AST · строки 483–486

```
484 Объявляет — auto distance = std::distance(cbegin(), c_it);
485 Возвращает std::next(begin(), distance)
```

<a id="sym-1988190"></a>

## base::internal::flat_tree::insert_or_assign

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 494 · function

```
std::pair<iterator,bool> base::internal::flat_tree::insert_or_assign(V && val)
```

AST · строки 494–502

```
495 Объявляет — auto position = lower_bound(GetKeyFromValue()(val));
497 Если (position == end() || value_comp()(val, *position))
498   Возвращает {body_.emplace(position, std::forward<V>(val)), true}
500 Записывает в *position значение std::forward<V>(val)
501 Возвращает {position, false}
```

<a id="sym-1988191"></a>

## base::internal::flat_tree::append_or_assign

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 510 · function

```
std::pair<iterator,bool> base::internal::flat_tree::append_or_assign(iterator first,iterator last,V && val)
```

AST · строки 510–525

```
513 Объявляет — auto position = std::lower_bound(first, last, val, value_comp());
515 Если (position == last || value_comp()(val, *position))
518   Объявляет — const difference_type distance = std::distance(begin(), position);
519   Вызывает body_.emplace_back(std::forward<V>(val))
520   Возвращает {std::next(begin(), distance), true}
523 Записывает в *position значение std::forward<V>(val)
524 Возвращает {position, false}
```

<a id="sym-1988192"></a>

## base::internal::flat_tree::append_unique

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 533 · function

```
std::pair<iterator,bool> base::internal::flat_tree::append_unique(iterator first,iterator last,V && val)
```

AST · строки 533–547

```
536 Объявляет — auto position = std::lower_bound(first, last, val, value_comp());
538 Если (position == last || value_comp()(val, *position))
541   Объявляет — const difference_type distance = std::distance(begin(), position);
542   Вызывает body_.emplace_back(std::forward<V>(val))
543   Возвращает {std::next(begin(), distance), true}
546 Возвращает {position, false}
```

<a id="sym-1988193"></a>

## base::internal::flat_tree::sort_and_unique

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 549 · function

```
void base::internal::flat_tree::sort_and_unique(iterator first,iterator last)
```

AST · строки 549–556

```
551 Вызывает std::stable_sort(first, last, value_comp())
554 Объявляет — auto equal_comp = base::not_fn(value_comp());
555 Вызывает erase(std::unique(first, last, equal_comp), last)
```

<a id="sym-1988194"></a>

## base::internal::flat_tree::sort_and_unique

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 558 · function

```
void base::internal::flat_tree::sort_and_unique()
```

AST · строки 558–558

```
558 Вызывает sort_and_unique(begin(), end())
```

<a id="sym-1988195"></a>

## base::internal::flat_tree::flat_tree

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 578 · function

```
base::internal::flat_tree::flat_tree(const KeyCompare & comp)
```

AST · строки 578–580

```
580 Инициализирует — : comp_(comp)
580 Пустое тело функции.
```

<a id="sym-1988196"></a>

## base::internal::flat_tree::flat_tree

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 584 · function

```
base::internal::flat_tree::flat_tree(InputIterator first,InputIterator last,const KeyCompare & comp)
```

AST · строки 584–590

```
588 Инициализирует — : comp_(comp), body_(first, last)
589 Вызывает sort_and_unique()
```

<a id="sym-1988197"></a>

## base::internal::flat_tree::flat_tree

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 593 · function

```
base::internal::flat_tree::flat_tree(const container_type & items,const KeyCompare & comp)
```

AST · строки 593–598

```
596 Инициализирует — : comp_(comp), body_(items)
597 Вызывает sort_and_unique()
```

<a id="sym-1988198"></a>

## base::internal::flat_tree::flat_tree

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 601 · function

```
base::internal::flat_tree::flat_tree(container_type && items,const KeyCompare & comp)
```

AST · строки 601–606

```
604 Инициализирует — : comp_(comp), body_(std::move(items))
605 Вызывает sort_and_unique()
```

<a id="sym-1988199"></a>

## base::internal::flat_tree::flat_tree

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 609 · function

```
base::internal::flat_tree::flat_tree(std::initializer_list<value_type> ilist,const KeyCompare & comp)
```

AST · строки 609–612

```
612 Инициализирует — : flat_tree(std::begin(ilist), std::end(ilist), comp)
612 Пустое тело функции.
```

<a id="sym-1988200"></a>

## base::internal::flat_tree::flat_tree

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 616 · function

```
base::internal::flat_tree::flat_tree(sorted_unique_t,InputIterator first,InputIterator last,const KeyCompare & comp)
```

AST · строки 616–623

```
621 Инициализирует — : comp_(comp), body_(first, last)
622 Вызывает DCHECK(is_sorted_and_unique(*this, value_comp()))
```

<a id="sym-1988201"></a>

## base::internal::flat_tree::flat_tree

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 626 · function

```
base::internal::flat_tree::flat_tree(sorted_unique_t,const container_type & items,const KeyCompare & comp)
```

AST · строки 626–632

```
630 Инициализирует — : comp_(comp), body_(items)
631 Вызывает DCHECK(is_sorted_and_unique(*this, value_comp()))
```

<a id="sym-1988202"></a>

## base::internal::flat_tree::flat_tree

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 635 · function

```
base::internal::flat_tree::flat_tree(sorted_unique_t,container_type && items,const KeyCompare & comp)
```

AST · строки 635–641

```
639 Инициализирует — : comp_(comp), body_(std::move(items))
640 Вызывает DCHECK(is_sorted_and_unique(*this, value_comp()))
```

<a id="sym-1988203"></a>

## base::internal::flat_tree::flat_tree

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 644 · function

```
base::internal::flat_tree::flat_tree(sorted_unique_t,std::initializer_list<value_type> ilist,const KeyCompare & comp)
```

AST · строки 644–648

```
648 Инициализирует — : flat_tree(sorted_unique, std::begin(ilist), std::end(ilist), comp)
648 Пустое тело функции.
```

<a id="sym-1988204"></a>

## base::internal::flat_tree::operator =

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 654 · function

```
flat_tree & base::internal::flat_tree::operator =(std::initializer_list<value_type> ilist)
```

AST · строки 654–659

```
656 Записывает в body_ значение ilist
657 Вызывает sort_and_unique()
658 Возвращает *this
```

<a id="sym-1988205"></a>

## base::internal::flat_tree::reserve

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 665 · function

```
void base::internal::flat_tree::reserve(size_type new_capacity)
```

Передаёт управление body_.reserve с аргументами new_capacity. Сам вызов записан как отдельная инструкция.

AST · строки 665–668

```
667 Вызывает body_.reserve(new_capacity)
```

<a id="sym-1988206"></a>

## base::internal::flat_tree::capacity

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 671 · function

```
size_type base::internal::flat_tree::capacity() const
```

Возвращает результат body_.capacity без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 671–674

```
673 Возвращает body_.capacity()
```

<a id="sym-1988207"></a>

## base::internal::flat_tree::shrink_to_fit

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 677 · function

```
void base::internal::flat_tree::shrink_to_fit()
```

Передаёт управление body_.shrink_to_fit без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 677–679

```
678 Вызывает body_.shrink_to_fit()
```

<a id="sym-1988208"></a>

## base::internal::flat_tree::clear

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 685 · function

```
void base::internal::flat_tree::clear()
```

Передаёт управление body_.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 685–687

```
686 Вызывает body_.clear()
```

<a id="sym-1988209"></a>

## base::internal::flat_tree::size

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 690 · function

```
size_type base::internal::flat_tree::size() const
```

Возвращает результат body_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 690–693

```
692 Возвращает body_.size()
```

<a id="sym-1988210"></a>

## base::internal::flat_tree::max_size

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 697 · function

```
size_type base::internal::flat_tree::max_size() const
```

Возвращает результат body_.max_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 697–700

```
699 Возвращает body_.max_size()
```

<a id="sym-1988211"></a>

## base::internal::flat_tree::empty

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 703 · function

```
bool base::internal::flat_tree::empty() const
```

Возвращает результат body_.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 703–706

```
705 Возвращает body_.empty()
```

<a id="sym-1988212"></a>

## base::internal::flat_tree::begin

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 712 · function

```
iterator base::internal::flat_tree::begin()
```

Возвращает результат body_.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 712–715

```
714 Возвращает body_.begin()
```

<a id="sym-1988213"></a>

## base::internal::flat_tree::begin

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 718 · function

```
const_iterator base::internal::flat_tree::begin() const
```

Возвращает результат ranges::begin с аргументами body_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 718–721

```
720 Возвращает ranges::begin(body_)
```

<a id="sym-1988214"></a>

## base::internal::flat_tree::cbegin

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 724 · function

```
const_iterator base::internal::flat_tree::cbegin() const
```

Возвращает результат body_.cbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 724–727

```
726 Возвращает body_.cbegin()
```

<a id="sym-1988215"></a>

## base::internal::flat_tree::end

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 730 · function

```
iterator base::internal::flat_tree::end()
```

Возвращает результат body_.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 730–732

```
731 Возвращает body_.end()
```

<a id="sym-1988216"></a>

## base::internal::flat_tree::end

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 735 · function

```
const_iterator base::internal::flat_tree::end() const
```

Возвращает результат ranges::end с аргументами body_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 735–738

```
737 Возвращает ranges::end(body_)
```

<a id="sym-1988217"></a>

## base::internal::flat_tree::cend

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 741 · function

```
const_iterator base::internal::flat_tree::cend() const
```

Возвращает результат body_.cend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 741–744

```
743 Возвращает body_.cend()
```

<a id="sym-1988218"></a>

## base::internal::flat_tree::rbegin

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 747 · function

```
reverse_iterator base::internal::flat_tree::rbegin()
```

Возвращает результат body_.rbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 747–750

```
749 Возвращает body_.rbegin()
```

<a id="sym-1988219"></a>

## base::internal::flat_tree::rbegin

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 753 · function

```
const_reverse_iterator base::internal::flat_tree::rbegin() const
```

Возвращает результат body_.rbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 753–756

```
755 Возвращает body_.rbegin()
```

<a id="sym-1988220"></a>

## base::internal::flat_tree::crbegin

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 759 · function

```
const_reverse_iterator base::internal::flat_tree::crbegin() const
```

Возвращает результат body_.crbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 759–762

```
761 Возвращает body_.crbegin()
```

<a id="sym-1988221"></a>

## base::internal::flat_tree::rend

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 765 · function

```
reverse_iterator base::internal::flat_tree::rend()
```

Возвращает результат body_.rend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 765–768

```
767 Возвращает body_.rend()
```

<a id="sym-1988222"></a>

## base::internal::flat_tree::rend

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 771 · function

```
const_reverse_iterator base::internal::flat_tree::rend() const
```

Возвращает результат body_.rend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 771–774

```
773 Возвращает body_.rend()
```

<a id="sym-1988223"></a>

## base::internal::flat_tree::crend

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 777 · function

```
const_reverse_iterator base::internal::flat_tree::crend() const
```

Возвращает результат body_.crend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 777–780

```
779 Возвращает body_.crend()
```

<a id="sym-1988224"></a>

## base::internal::flat_tree::insert

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 789 · function

```
std::pair<iterator,bool> base::internal::flat_tree::insert(const value_type & val)
```

AST · строки 789–792

```
791 Возвращает emplace_key_args(GetKeyFromValue()(val), val)
```

<a id="sym-1988225"></a>

## base::internal::flat_tree::insert

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 795 · function

```
std::pair<iterator,bool> base::internal::flat_tree::insert(value_type && val)
```

AST · строки 795–798

```
797 Возвращает emplace_key_args(GetKeyFromValue()(val), std::move(val))
```

<a id="sym-1988226"></a>

## base::internal::flat_tree::insert

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 801 · function

```
iterator base::internal::flat_tree::insert(const_iterator position_hint,const value_type & val)
```

AST · строки 801–806

```
804 Возвращает emplace_hint_key_args(position_hint, GetKeyFromValue()(val), val) .first
```

<a id="sym-1988227"></a>

## base::internal::flat_tree::insert

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 809 · function

```
iterator base::internal::flat_tree::insert(const_iterator position_hint,value_type && val)
```

AST · строки 809–815

```
812 Возвращает emplace_hint_key_args(position_hint, GetKeyFromValue()(val), std::move(val)) .first
```

<a id="sym-1988228"></a>

## base::internal::flat_tree::insert

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 819 · function

```
void base::internal::flat_tree::insert(InputIterator first,InputIterator last)
```

AST · строки 819–857

```
822 Если (first == last)
823   Завершает вызов без значения
827 Если (is_multipass<InputIterator>() && std::next(first) == last)
828   Вызывает insert(end(), *first)
829   Завершает вызов без значения
834 Объявляет — auto middle = [this, size = size()] { return std::next(begin(), static_cast<difference_type>(size)); };
839 Объявляет — auto pos_first_new = static_cast<difference_type>(size());
843 Цикл — for (; first != last; ++first)
844   Объявляет — std::pair<iterator, bool> result = append_unique(begin(), middle(), *first);
845   Если (result.second)
846     Записывает в pos_first_new значение std::min(pos_first_new, std::distance(begin(), result.first))
854 Вызывает sort_and_unique(middle(), end())
855 Вызывает std::inplace_merge(std::next(begin(), pos_first_new), middle(), end(), value_comp())
```

<a id="sym-1988229"></a>

## base::internal::flat_tree::insert::__anone46ab2c00102

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 834 · function

```
base::internal::flat_tree::insert::__anone46ab2c00102
```

Лямбда AST · строки 834–836

```
834 Захват лямбды — [this, size = size()]
835 Возвращает std::next(begin(), static_cast<difference_type>(size))
```

<a id="sym-1988230"></a>

## base::internal::flat_tree::emplace

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 861 · function

```
std::pair<iterator,bool> base::internal::flat_tree::emplace(Args &&...args)
```

AST · строки 861–864

```
863 Возвращает insert(value_type(std::forward<Args>(args)...))
```

<a id="sym-1988231"></a>

## base::internal::flat_tree::emplace_hint

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 868 · function

```
iterator base::internal::flat_tree::emplace_hint(const_iterator position_hint,Args &&...args)
```

AST · строки 868–872

```
871 Возвращает insert(position_hint, value_type(std::forward<Args>(args)...))
```

<a id="sym-1988232"></a>

## base::internal::flat_tree::extract

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 879 · function

```
auto base::internal::flat_tree::extract()
```

AST · строки 879–881

```
880 Возвращает std::exchange(body_, container_type())
```

<a id="sym-1988233"></a>

## base::internal::flat_tree::replace

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 884 · function

```
void base::internal::flat_tree::replace(container_type && body)
```

AST · строки 884–890

```
888 Вызывает DCHECK(is_sorted_and_unique(body, value_comp()))
889 Записывает в body_ значение std::move(body)
```

<a id="sym-1988234"></a>

## base::internal::flat_tree::erase

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 896 · function

```
iterator base::internal::flat_tree::erase(iterator position)
```

AST · строки 896–900

```
898 Вызывает CHECK(position != body_.end())
899 Возвращает body_.erase(position)
```

<a id="sym-1988235"></a>

## base::internal::flat_tree::erase

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 904 · function

```
iterator base::internal::flat_tree::erase(const_iterator position)
```

AST · строки 904–908

```
906 Вызывает CHECK(position != body_.end())
907 Возвращает body_.erase(position)
```

<a id="sym-1988236"></a>

## base::internal::flat_tree::erase

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 911 · function

```
size_type base::internal::flat_tree::erase(const Key & val)
```

AST · строки 911–918

```
913 Объявляет — auto eq_range = equal_range(val);
914 Объявляет — auto res = static_cast<size_type>(std::distance(eq_range.first, eq_range.second));
916 Вызывает erase(eq_range.first, eq_range.second)
917 Возвращает res
```

<a id="sym-1988237"></a>

## base::internal::flat_tree::erase

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 922 · function

```
size_type base::internal::flat_tree::erase(const K & val)
```

AST · строки 922–929

```
924 Объявляет — auto eq_range = equal_range(val);
925 Объявляет — auto res = static_cast<size_type>(std::distance(eq_range.first, eq_range.second));
927 Вызывает erase(eq_range.first, eq_range.second)
928 Возвращает res
```

<a id="sym-1988238"></a>

## base::internal::flat_tree::erase

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 932 · function

```
iterator base::internal::flat_tree::erase(const_iterator first,const_iterator last)
```

Возвращает результат body_.erase с аргументами first, last. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 932–936

```
935 Возвращает body_.erase(first, last)
```

<a id="sym-1988239"></a>

## base::internal::flat_tree::key_comp

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 943 · function

```
key_compare base::internal::flat_tree::key_comp() const
```

AST · строки 943–946

```
945 Возвращает comp_
```

<a id="sym-1988240"></a>

## base::internal::flat_tree::value_comp

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 950 · function

```
value_compare base::internal::flat_tree::value_comp() const
```

AST · строки 950–953

```
952 Возвращает value_compare{comp_}
```

<a id="sym-1988241"></a>

## base::internal::flat_tree::count

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 960 · function

```
size_type base::internal::flat_tree::count(const K & key) const
```

AST · строки 960–964

```
962 Объявляет — auto eq_range = equal_range(key);
963 Возвращает static_cast<size_type>(std::distance(eq_range.first, eq_range.second))
```

<a id="sym-1988242"></a>

## base::internal::flat_tree::count

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 967 · function

```
size_type base::internal::flat_tree::count(const Key & key) const
```

AST · строки 967–971

```
969 Объявляет — auto eq_range = equal_range(key);
970 Возвращает static_cast<size_type>(std::distance(eq_range.first, eq_range.second))
```

<a id="sym-1988243"></a>

## base::internal::flat_tree::find

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 974 · function

```
iterator base::internal::flat_tree::find(const Key & key)
```

AST · строки 974–977

```
976 Возвращает const_cast_it(std::as_const(*this).find(key))
```

<a id="sym-1988244"></a>

## base::internal::flat_tree::find

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 980 · function

```
const_iterator base::internal::flat_tree::find(const Key & key) const
```

AST · строки 980–984

```
982 Объявляет — auto eq_range = equal_range(key);
983 Возвращает (eq_range.first == eq_range.second) ? end() : eq_range.first
```

<a id="sym-1988245"></a>

## base::internal::flat_tree::find

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 988 · function

```
iterator base::internal::flat_tree::find(const K & key)
```

AST · строки 988–991

```
990 Возвращает const_cast_it(std::as_const(*this).find(key))
```

<a id="sym-1988246"></a>

## base::internal::flat_tree::find

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 995 · function

```
const_iterator base::internal::flat_tree::find(const K & key) const
```

AST · строки 995–999

```
997 Объявляет — auto eq_range = equal_range(key);
998 Возвращает (eq_range.first == eq_range.second) ? end() : eq_range.first
```

<a id="sym-1988247"></a>

## base::internal::flat_tree::contains

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 1002 · function

```
bool base::internal::flat_tree::contains(const Key & key) const
```

AST · строки 1002–1006

```
1004 Объявляет — auto lower = lower_bound(key);
1005 Возвращает lower != end() && !comp_(key, GetKeyFromValue()(*lower))
```

<a id="sym-1988248"></a>

## base::internal::flat_tree::contains

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 1010 · function

```
bool base::internal::flat_tree::contains(const K & key) const
```

AST · строки 1010–1014

```
1012 Объявляет — auto lower = lower_bound(key);
1013 Возвращает lower != end() && !comp_(key, GetKeyFromValue()(*lower))
```

<a id="sym-1988249"></a>

## base::internal::flat_tree::equal_range

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 1017 · function

```
std::pair<iterator,iterator> base::internal::flat_tree::equal_range(const Key & key)
```

AST · строки 1017–1021

```
1019 Объявляет — auto res = std::as_const(*this).equal_range(key);
1020 Возвращает {const_cast_it(res.first), const_cast_it(res.second)}
```

<a id="sym-1988250"></a>

## base::internal::flat_tree::equal_range

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 1024 · function

```
std::pair<const_iterator,const_iterator> base::internal::flat_tree::equal_range(const Key & key) const
```

AST · строки 1024–1033

```
1026 Объявляет — auto lower = lower_bound(key);
1028 Объявляет — KeyValueCompare comp(comp_);
1029 Если (lower == end() || comp(key, *lower))
1030   Возвращает {lower, lower}
1032 Возвращает {lower, std::next(lower)}
```

<a id="sym-1988251"></a>

## base::internal::flat_tree::equal_range

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 1037 · function

```
std::pair<iterator,iterator> base::internal::flat_tree::equal_range(const K & key)
```

AST · строки 1037–1041

```
1039 Объявляет — auto res = std::as_const(*this).equal_range(key);
1040 Возвращает {const_cast_it(res.first), const_cast_it(res.second)}
```

<a id="sym-1988252"></a>

## base::internal::flat_tree::equal_range

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 1045 · function

```
std::pair<const_iterator,const_iterator> base::internal::flat_tree::equal_range(const K & key) const
```

AST · строки 1045–1054

```
1047 Объявляет — auto lower = lower_bound(key);
1049 Объявляет — KeyValueCompare comp(comp_);
1050 Если (lower == end() || comp(key, *lower))
1051   Возвращает {lower, lower}
1053 Возвращает {lower, std::next(lower)}
```

<a id="sym-1988253"></a>

## base::internal::flat_tree::lower_bound

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 1057 · function

```
iterator base::internal::flat_tree::lower_bound(const Key & key)
```

AST · строки 1057–1060

```
1059 Возвращает const_cast_it(std::as_const(*this).lower_bound(key))
```

<a id="sym-1988254"></a>

## base::internal::flat_tree::lower_bound

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 1063 · function

```
const_iterator base::internal::flat_tree::lower_bound(const Key & key) const
```

AST · строки 1063–1067

```
1065 Объявляет — KeyValueCompare comp(comp_);
1066 Возвращает ranges::lower_bound(*this, key, comp)
```

<a id="sym-1988255"></a>

## base::internal::flat_tree::lower_bound

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 1071 · function

```
iterator base::internal::flat_tree::lower_bound(const K & key)
```

AST · строки 1071–1074

```
1073 Возвращает const_cast_it(std::as_const(*this).lower_bound(key))
```

<a id="sym-1988256"></a>

## base::internal::flat_tree::lower_bound

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 1078 · function

```
const_iterator base::internal::flat_tree::lower_bound(const K & key) const
```

AST · строки 1078–1088

```
1080 Операция — static_assert(std::is_convertible<const KeyTypeOrK<K>&, const K&>::value, "Requested type cannot be bound to the container's key_type " "which is required for a non-transparent compare.");
1084 Объявляет — const KeyTypeOrK<K>& key_ref = key;
1086 Объявляет — KeyValueCompare comp(comp_);
1087 Возвращает ranges::lower_bound(*this, key_ref, comp)
```

<a id="sym-1988257"></a>

## base::internal::flat_tree::upper_bound

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 1091 · function

```
iterator base::internal::flat_tree::upper_bound(const Key & key)
```

AST · строки 1091–1094

```
1093 Возвращает const_cast_it(std::as_const(*this).upper_bound(key))
```

<a id="sym-1988258"></a>

## base::internal::flat_tree::upper_bound

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 1097 · function

```
const_iterator base::internal::flat_tree::upper_bound(const Key & key) const
```

AST · строки 1097–1101

```
1099 Объявляет — KeyValueCompare comp(comp_);
1100 Возвращает ranges::upper_bound(*this, key, comp)
```

<a id="sym-1988259"></a>

## base::internal::flat_tree::upper_bound

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 1105 · function

```
iterator base::internal::flat_tree::upper_bound(const K & key)
```

AST · строки 1105–1108

```
1107 Возвращает const_cast_it(std::as_const(*this).upper_bound(key))
```

<a id="sym-1988260"></a>

## base::internal::flat_tree::upper_bound

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 1112 · function

```
const_iterator base::internal::flat_tree::upper_bound(const K & key) const
```

AST · строки 1112–1122

```
1114 Операция — static_assert(std::is_convertible<const KeyTypeOrK<K>&, const K&>::value, "Requested type cannot be bound to the container's key_type " "which is required for a non-transparent compare.");
1118 Объявляет — const KeyTypeOrK<K>& key_ref = key;
1120 Объявляет — KeyValueCompare comp(comp_);
1121 Возвращает ranges::upper_bound(*this, key_ref, comp)
```

<a id="sym-1988261"></a>

## base::internal::flat_tree::swap

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 1128 · function

```
void base::internal::flat_tree::swap(flat_tree & other)
```

Передаёт управление std::swap с аргументами *this, other. Сам вызов записан как отдельная инструкция.

AST · строки 1128–1131

```
1130 Вызывает std::swap(*this, other)
```

<a id="sym-1988262"></a>

## base::internal::flat_tree::unsafe_emplace

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 1135 · function

```
iterator base::internal::flat_tree::unsafe_emplace(const_iterator position,Args &&...args)
```

AST · строки 1135–1139

```
1138 Возвращает body_.emplace(position, std::forward<Args>(args)...)
```

<a id="sym-1988263"></a>

## base::internal::flat_tree::emplace_key_args

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 1143 · function

```
std::pair<iterator,bool> base::internal::flat_tree::emplace_key_args(const K & key,Args &&...args)
```

AST · строки 1143–1150

```
1146 Объявляет — auto lower = lower_bound(key);
1147 Если (lower == end() || comp_(key, GetKeyFromValue()(*lower)))
1148   Возвращает {unsafe_emplace(lower, std::forward<Args>(args)...), true}
1149 Возвращает {lower, false}
```

<a id="sym-1988264"></a>

## base::internal::flat_tree::emplace_hint_key_args

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 1155 · function

```
std::pair<iterator,bool> base::internal::flat_tree::emplace_hint_key_args(const_iterator hint,const K & key,Args &&...args)
```

AST · строки 1155–1170

```
1157 Объявляет — KeyValueCompare comp(comp_);
1158 Если ((hint == begin() || comp(*std::prev(hint), key)))
1159   Если (hint == end() || comp(key, *hint))
1161     Возвращает {unsafe_emplace(hint, std::forward<Args>(args)...), true}
1163   Если (!comp(*hint, key))
1165     Возвращает {const_cast_it(hint), false}
1169 Возвращает emplace_key_args(key, std::forward<Args>(args)...)
```

<a id="sym-1988265"></a>

## base::EraseIf

Source/ThirdParty/WebRTC/5414/Include/base/containers/flat_tree.h, строка 1183 · function

```
size_t base::EraseIf(base::internal::flat_tree<Key,GetKeyFromValue,KeyCompare,Container> & container,Predicate pred)
```

AST · строки 1183–1191

```
1187 Объявляет — auto it = ranges::remove_if(container, pred);
1188 Объявляет — size_t removed = std::distance(it, container.end());
1189 Вызывает container.erase(it, container.end())
1190 Возвращает removed
```

<a id="sym-1988266"></a>

## base::IDMap::IDMap

Source/ThirdParty/WebRTC/5414/Include/base/containers/id_map.h, строка 48 · function

```
base::IDMap::IDMap()
```

AST · строки 48–54

```
48 Инициализирует — : iteration_depth_(0), next_id_(1), check_on_null_data_(false)
53 Вызывает DETACH_FROM_SEQUENCE(sequence_checker_)
```

<a id="sym-1988267"></a>

## base::IDMap::IDMap

Source/ThirdParty/WebRTC/5414/Include/base/containers/id_map.h, строка 56 · prototype

```
base::IDMap::IDMap(const IDMap &)
```

Явное объявление · строки 56–56

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1988268"></a>

## base::IDMap::operator =

Source/ThirdParty/WebRTC/5414/Include/base/containers/id_map.h, строка 57 · prototype

```
IDMap & base::IDMap::operator =(const IDMap &)
```

Явное объявление · строки 57–57

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1988269"></a>

## base::IDMap::~IDMap

Source/ThirdParty/WebRTC/5414/Include/base/containers/id_map.h, строка 59 · function

```
base::IDMap::~IDMap()
```

Передаёт управление DETACH_FROM_SEQUENCE с аргументами sequence_checker_. Сам вызов записан как отдельная инструкция.

AST · строки 59–64

```
63 Вызывает DETACH_FROM_SEQUENCE(sequence_checker_)
```

<a id="sym-1988270"></a>

## base::IDMap::set_check_on_null_data

Source/ThirdParty/WebRTC/5414/Include/base/containers/id_map.h, строка 68 · function

```
void base::IDMap::set_check_on_null_data(bool value)
```

Выполняет присваивание check_on_null_data_ из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 68–68

```
68 Записывает в check_on_null_data_ значение value
```

<a id="sym-1988271"></a>

## base::IDMap::Add

Source/ThirdParty/WebRTC/5414/Include/base/containers/id_map.h, строка 71 · function

```
KeyType base::IDMap::Add(V data)
```

AST · строки 71–71

```
71 Возвращает AddInternal(std::move(data))
```

<a id="sym-1988272"></a>

## base::IDMap::AddWithID

Source/ThirdParty/WebRTC/5414/Include/base/containers/id_map.h, строка 77 · function

```
void base::IDMap::AddWithID(V data,KeyType id)
```

AST · строки 77–77

```
77 Вызывает AddWithIDInternal(std::move(data), id)
```

<a id="sym-1988273"></a>

## base::IDMap::Remove

Source/ThirdParty/WebRTC/5414/Include/base/containers/id_map.h, строка 79 · function

```
void base::IDMap::Remove(KeyType id)
```

AST · строки 79–92

```
80 Вызывает DCHECK_CALLED_ON_VALID_SEQUENCE(sequence_checker_)
81 Объявляет — typename HashTable::iterator i = data_.find(id);
82 Если (i == data_.end() || IsRemoved(id))
83   Операция — NOTREACHED() << "Attempting to remove an item not in the list"
84   Завершает вызов без значения
87 Если (iteration_depth_ == 0)
88   Вызывает data_.erase(i)
89 Иначе
90   Вызывает removed_ids_.insert(id)
```

<a id="sym-1988274"></a>

## base::IDMap::Replace

Source/ThirdParty/WebRTC/5414/Include/base/containers/id_map.h, строка 96 · function

```
V base::IDMap::Replace(KeyType id,V new_data)
```

AST · строки 96–106

```
97 Вызывает DCHECK_CALLED_ON_VALID_SEQUENCE(sequence_checker_)
98 Вызывает DCHECK(!check_on_null_data_ || new_data)
99 Объявляет — typename HashTable::iterator i = data_.find(id);
100 Вызывает DCHECK(i != data_.end())
101 Вызывает DCHECK(!IsRemoved(id))
103 Объявляет — using std::swap;
104 Вызывает swap(i->second, new_data)
105 Возвращает new_data
```

<a id="sym-1988275"></a>

## base::IDMap::Clear

Source/ThirdParty/WebRTC/5414/Include/base/containers/id_map.h, строка 108 · function

```
void base::IDMap::Clear()
```

AST · строки 108–116

```
109 Вызывает DCHECK_CALLED_ON_VALID_SEQUENCE(sequence_checker_)
110 Если (iteration_depth_ == 0)
111   Вызывает data_.clear()
112 Иначе
113   Вызывает removed_ids_.reserve(data_.size())
114   Вызывает removed_ids_.insert(KeyIterator(data_.begin()), KeyIterator(data_.end()))
```

<a id="sym-1988276"></a>

## base::IDMap::IsEmpty

Source/ThirdParty/WebRTC/5414/Include/base/containers/id_map.h, строка 118 · function

```
bool base::IDMap::IsEmpty() const
```

AST · строки 118–121

```
119 Вызывает DCHECK_CALLED_ON_VALID_SEQUENCE(sequence_checker_)
120 Возвращает size() == 0u
```

<a id="sym-1988277"></a>

## base::IDMap::Lookup

Source/ThirdParty/WebRTC/5414/Include/base/containers/id_map.h, строка 123 · function

```
T * base::IDMap::Lookup(KeyType id) const
```

AST · строки 123–129

```
124 Вызывает DCHECK_CALLED_ON_VALID_SEQUENCE(sequence_checker_)
125 Объявляет — typename HashTable::const_iterator i = data_.find(id);
126 Если (i == data_.end() || !i->second || IsRemoved(id))
127   Возвращает nullptr
128 Возвращает &*i->second
```

<a id="sym-1988278"></a>

## base::IDMap::size

Source/ThirdParty/WebRTC/5414/Include/base/containers/id_map.h, строка 131 · function

```
size_t base::IDMap::size() const
```

AST · строки 131–134

```
132 Вызывает DCHECK_CALLED_ON_VALID_SEQUENCE(sequence_checker_)
133 Возвращает data_.size() - removed_ids_.size()
```

<a id="sym-1988279"></a>

## base::IDMap::iteration_depth

Source/ThirdParty/WebRTC/5414/Include/base/containers/id_map.h, строка 137 · function

```
int base::IDMap::iteration_depth() const
```

AST · строки 137–139

```
138 Возвращает iteration_depth_
```

<a id="sym-1988280"></a>

## base::IDMap::Iterator::Iterator

Source/ThirdParty/WebRTC/5414/Include/base/containers/id_map.h, строка 147 · function

```
base::IDMap::Iterator::Iterator(IDMap<V,K> * map)
```

AST · строки 147–149

```
147 Инициализирует — : map_(map), iter_(map_->data_.begin())
148 Вызывает Init()
```

<a id="sym-1988281"></a>

## base::IDMap::Iterator::Iterator

Source/ThirdParty/WebRTC/5414/Include/base/containers/id_map.h, строка 151 · function

```
base::IDMap::Iterator::Iterator(const Iterator & iter)
```

AST · строки 151–155

```
152 Инициализирует — : map_(iter.map_), iter_(iter.iter_)
154 Вызывает Init()
```

<a id="sym-1988282"></a>

## base::IDMap::Iterator::operator =

Source/ThirdParty/WebRTC/5414/Include/base/containers/id_map.h, строка 157 · function

```
const Iterator & base::IDMap::Iterator::operator =(const Iterator & iter)
```

Границы Ctags · строки 157–162

```
158 Записывает в map_ значение iter.map
159 Записывает в iter_ значение iter.iter
160 Вызывает Init()
161 Возвращает *this
```

<a id="sym-1988283"></a>

## base::IDMap::Iterator::~Iterator

Source/ThirdParty/WebRTC/5414/Include/base/containers/id_map.h, строка 164 · function

```
base::IDMap::Iterator::~Iterator()
```

AST · строки 164–173

```
165 Вызывает DCHECK_CALLED_ON_VALID_SEQUENCE(map_->sequence_checker_)
169 Вызывает DCHECK_LT(0, map_->iteration_depth_)
171 Если (--map_->iteration_depth_ == 0)
172   Вызывает map_->Compact()
```

<a id="sym-1988284"></a>

## base::IDMap::Iterator::IsAtEnd

Source/ThirdParty/WebRTC/5414/Include/base/containers/id_map.h, строка 175 · function

```
bool base::IDMap::Iterator::IsAtEnd() const
```

AST · строки 175–178

```
176 Вызывает DCHECK_CALLED_ON_VALID_SEQUENCE(map_->sequence_checker_)
177 Возвращает iter_ == map_->data_.end()
```

<a id="sym-1988285"></a>

## base::IDMap::Iterator::GetCurrentKey

Source/ThirdParty/WebRTC/5414/Include/base/containers/id_map.h, строка 180 · function

```
KeyType base::IDMap::Iterator::GetCurrentKey() const
```

AST · строки 180–183

```
181 Вызывает DCHECK_CALLED_ON_VALID_SEQUENCE(map_->sequence_checker_)
182 Возвращает iter_->first
```

<a id="sym-1988286"></a>

## base::IDMap::Iterator::GetCurrentValue

Source/ThirdParty/WebRTC/5414/Include/base/containers/id_map.h, строка 185 · function

```
ReturnType * base::IDMap::Iterator::GetCurrentValue() const
```

AST · строки 185–190

```
186 Вызывает DCHECK_CALLED_ON_VALID_SEQUENCE(map_->sequence_checker_)
187 Если (!iter_->second || map_->IsRemoved(iter_->first))
188   Возвращает nullptr
189 Возвращает &*iter_->second
```

<a id="sym-1988287"></a>

## base::IDMap::Iterator::Advance

Source/ThirdParty/WebRTC/5414/Include/base/containers/id_map.h, строка 192 · function

```
void base::IDMap::Iterator::Advance()
```

AST · строки 192–196

```
193 Вызывает DCHECK_CALLED_ON_VALID_SEQUENCE(map_->sequence_checker_)
194 Операция — ++iter_
195 Вызывает SkipRemovedEntries()
```

<a id="sym-1988288"></a>

## base::IDMap::Iterator::Init

Source/ThirdParty/WebRTC/5414/Include/base/containers/id_map.h, строка 199 · function

```
void base::IDMap::Iterator::Init()
```

AST · строки 199–203

```
200 Вызывает DCHECK_CALLED_ON_VALID_SEQUENCE(map_->sequence_checker_)
201 Операция — ++map_->iteration_depth_
202 Вызывает SkipRemovedEntries()
```

<a id="sym-1988289"></a>

## base::IDMap::Iterator::SkipRemovedEntries

Source/ThirdParty/WebRTC/5414/Include/base/containers/id_map.h, строка 205 · function

```
void base::IDMap::Iterator::SkipRemovedEntries()
```

AST · строки 205–208

```
206 Цикл с условием — while (iter_ != map_->data_.end() && map_->IsRemoved(iter_->first))
207   Операция — ++iter_
```

<a id="sym-1988290"></a>

## base::IDMap::KeyIterator::KeyIterator

Source/ThirdParty/WebRTC/5414/Include/base/containers/id_map.h, строка 230 · function

```
base::IDMap::KeyIterator::KeyIterator(inner_iterator iter)
```

AST · строки 230–230

```
230 Инициализирует — : iter_(iter)
230 Пустое тело функции.
```

<a id="sym-1988291"></a>

## base::IDMap::KeyIterator::operator *

Source/ThirdParty/WebRTC/5414/Include/base/containers/id_map.h, строка 231 · function

```
KeyType base::IDMap::KeyIterator::operator *() const
```

AST · строки 231–231

```
231 Возвращает iter_->first
```

<a id="sym-1988292"></a>

## base::IDMap::KeyIterator::operator ++

Source/ThirdParty/WebRTC/5414/Include/base/containers/id_map.h, строка 232 · function

```
KeyIterator & base::IDMap::KeyIterator::operator ++()
```

Границы Ctags · строки 232–235

```
233 Операция — ++iter_
234 Возвращает *this
```

<a id="sym-1988293"></a>

## base::IDMap::KeyIterator::operator ++

Source/ThirdParty/WebRTC/5414/Include/base/containers/id_map.h, строка 236 · function

```
KeyIterator base::IDMap::KeyIterator::operator ++(int)
```

Возвращает результат KeyIterator с аргументами iter_++. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 236–236

```
236 Возвращает KeyIterator(iter_++)
```

<a id="sym-1988294"></a>

## base::IDMap::KeyIterator::operator ==

Source/ThirdParty/WebRTC/5414/Include/base/containers/id_map.h, строка 237 · function

```
bool base::IDMap::KeyIterator::operator ==(const KeyIterator & other) const
```

Результат определяет оператор == для левого операнда iter_ и правого операнда other.iter_.

AST · строки 237–239

```
238 Возвращает iter_ == other.iter_
```

<a id="sym-1988295"></a>

## base::IDMap::KeyIterator::operator !=

Source/ThirdParty/WebRTC/5414/Include/base/containers/id_map.h, строка 240 · function

```
bool base::IDMap::KeyIterator::operator !=(const KeyIterator & other) const
```

Результат определяет оператор != для левого операнда iter_ и правого операнда other.iter_.

AST · строки 240–242

```
241 Возвращает iter_ != other.iter_
```

<a id="sym-1988296"></a>

## base::IDMap::AddInternal

Source/ThirdParty/WebRTC/5414/Include/base/containers/id_map.h, строка 245 · function

```
KeyType base::IDMap::AddInternal(V data)
```

AST · строки 245–253

```
246 Вызывает DCHECK_CALLED_ON_VALID_SEQUENCE(sequence_checker_)
247 Вызывает DCHECK(!check_on_null_data_ || data)
248 Объявляет — KeyType this_id = next_id_;
249 Операция — DCHECK(data_.find(this_id) == data_.end()) << "Inserting duplicate item"
250 Записывает в data_[this_id] значение std::move(data)
251 Операция — next_id_++
252 Возвращает this_id
```

<a id="sym-1988297"></a>

## base::IDMap::AddWithIDInternal

Source/ThirdParty/WebRTC/5414/Include/base/containers/id_map.h, строка 255 · function

```
void base::IDMap::AddWithIDInternal(V data,KeyType id)
```

AST · строки 255–264

```
256 Вызывает DCHECK_CALLED_ON_VALID_SEQUENCE(sequence_checker_)
257 Вызывает DCHECK(!check_on_null_data_ || data)
258 Если (IsRemoved(id))
259   Вызывает removed_ids_.erase(id)
260 Иначе
261   Операция — DCHECK(data_.find(id) == data_.end()) << "Inserting duplicate item"
263 Записывает в data_[id] значение std::move(data)
```

<a id="sym-1988298"></a>

## base::IDMap::IsRemoved

Source/ThirdParty/WebRTC/5414/Include/base/containers/id_map.h, строка 266 · function

```
bool base::IDMap::IsRemoved(KeyType key) const
```

AST · строки 266–268

```
267 Возвращает removed_ids_.find(key) != removed_ids_.end()
```

<a id="sym-1988299"></a>

## base::IDMap::Compact

Source/ThirdParty/WebRTC/5414/Include/base/containers/id_map.h, строка 270 · function

```
void base::IDMap::Compact()
```

AST · строки 270–275

```
271 Вызывает DCHECK_EQ(0, iteration_depth_)
272 Перебор — for (const auto& i : removed_ids_)
273   Вызывает data_.erase(i)
274 Вызывает removed_ids_.clear()
```

<a id="sym-1988300"></a>

## base::IDMap::SEQUENCE_CHECKER

Source/ThirdParty/WebRTC/5414/Include/base/containers/id_map.h, строка 294 · prototype

```
base::IDMap::SEQUENCE_CHECKER(sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1776)

<a id="sym-1988301"></a>

## base::HeapHandle::HeapHandle

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 158 · prototype

```
base::HeapHandle::HeapHandle()
```

Явное объявление · строки 158–158

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1988302"></a>

## base::HeapHandle::HeapHandle

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 159 · prototype

```
base::HeapHandle::HeapHandle(const HeapHandle & other)
```

Явное объявление · строки 159–159

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1988303"></a>

## base::HeapHandle::HeapHandle

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 160 · function

```
base::HeapHandle::HeapHandle(HeapHandle && other)
```

AST · строки 160–161

```
161 Инициализирует — : index_(std::exchange(other.index_, kInvalidIndex))
161 Пустое тело функции.
```

<a id="sym-1988304"></a>

## base::HeapHandle::~HeapHandle

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 162 · prototype

```
base::HeapHandle::~HeapHandle()
```

Явное объявление · строки 162–162

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1988305"></a>

## base::HeapHandle::operator =

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 164 · prototype

```
HeapHandle & base::HeapHandle::operator =(const HeapHandle & other)
```

Явное объявление · строки 164–164

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1988306"></a>

## base::HeapHandle::operator =

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 165 · function

```
HeapHandle & base::HeapHandle::operator =(HeapHandle && other)
```

Границы Ctags · строки 165–168

```
166 Записывает в index_ значение std::exchange(other.index_, kInvalidIndex)
167 Возвращает *this
```

<a id="sym-1988307"></a>

## base::HeapHandle::Invalid

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 170 · prototype

```
HeapHandle base::HeapHandle::Invalid()
```

Реализация для этой записи пока не установлена.

<a id="sym-1988308"></a>

## base::HeapHandle::reset

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 173 · function

```
void base::HeapHandle::reset()
```

Выполняет присваивание index_ из kInvalidIndex. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 173–173

```
173 Записывает в index_ значение kInvalidIndex
```

<a id="sym-1988309"></a>

## base::HeapHandle::index

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 176 · function

```
size_t base::HeapHandle::index() const
```

AST · строки 176–176

```
176 Возвращает index_
```

<a id="sym-1988310"></a>

## base::HeapHandle::IsValid

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 177 · function

```
bool base::HeapHandle::IsValid() const
```

Результат определяет оператор != для левого операнда index_ и правого операнда kInvalidIndex.

AST · строки 177–177

```
177 Возвращает index_ != kInvalidIndex
```

<a id="sym-1988311"></a>

## base::operator ==

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 180 · function

```
bool base::operator ==(const HeapHandle & lhs,const HeapHandle & rhs)
```

Результат определяет оператор == для левого операнда lhs.index_ и правого операнда rhs.index_.

AST · строки 180–182

```
181 Возвращает lhs.index_ == rhs.index_
```

<a id="sym-1988312"></a>

## base::operator !=

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 183 · function

```
bool base::operator !=(const HeapHandle & lhs,const HeapHandle & rhs)
```

Результат определяет оператор != для левого операнда lhs.index_ и правого операнда rhs.index_.

AST · строки 183–185

```
184 Возвращает lhs.index_ != rhs.index_
```

<a id="sym-1988313"></a>

## base::operator <

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 186 · function

```
bool base::operator <(const HeapHandle & lhs,const HeapHandle & rhs)
```

Результат определяет оператор < для левого операнда lhs.index_ и правого операнда rhs.index_.

AST · строки 186–188

```
187 Возвращает lhs.index_ < rhs.index_
```

<a id="sym-1988314"></a>

## base::operator >

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 189 · function

```
bool base::operator >(const HeapHandle & lhs,const HeapHandle & rhs)
```

Результат определяет оператор > для левого операнда lhs.index_ и правого операнда rhs.index_.

AST · строки 189–191

```
190 Возвращает lhs.index_ > rhs.index_
```

<a id="sym-1988315"></a>

## base::operator <=

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 192 · function

```
bool base::operator <=(const HeapHandle & lhs,const HeapHandle & rhs)
```

Результат определяет оператор <= для левого операнда lhs.index_ и правого операнда rhs.index_.

AST · строки 192–194

```
193 Возвращает lhs.index_ <= rhs.index_
```

<a id="sym-1988316"></a>

## base::operator >=

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 195 · function

```
bool base::operator >=(const HeapHandle & lhs,const HeapHandle & rhs)
```

Результат определяет оператор >= для левого операнда lhs.index_ и правого операнда rhs.index_.

AST · строки 195–197

```
196 Возвращает lhs.index_ >= rhs.index_
```

<a id="sym-1988317"></a>

## base::HeapHandle::HeapHandle

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 204 · function

```
base::HeapHandle::HeapHandle(size_t index)
```

AST · строки 204–204

```
204 Инициализирует — : index_(index)
204 Пустое тело функции.
```

<a id="sym-1988318"></a>

## base::DefaultHeapHandleAccessor::SetHeapHandle

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 213 · function

```
void base::DefaultHeapHandleAccessor::SetHeapHandle(T * element,HeapHandle handle) const
```

Передаёт управление element->SetHeapHandle с аргументами handle. Сам вызов записан как отдельная инструкция.

AST · строки 213–215

```
214 Вызывает element->SetHeapHandle(handle)
```

<a id="sym-1988319"></a>

## base::DefaultHeapHandleAccessor::ClearHeapHandle

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 217 · function

```
void base::DefaultHeapHandleAccessor::ClearHeapHandle(T * element) const
```

Передаёт управление element->ClearHeapHandle без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 217–217

```
217 Вызывает element->ClearHeapHandle()
```

<a id="sym-1988320"></a>

## base::DefaultHeapHandleAccessor::GetHeapHandle

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 219 · function

```
HeapHandle base::DefaultHeapHandleAccessor::GetHeapHandle(const T * element) const
```

Возвращает результат element->GetHeapHandle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 219–221

```
220 Возвращает element->GetHeapHandle()
```

<a id="sym-1988321"></a>

## base::IntrusiveHeap::IntrusiveHeap

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 260 · prototype

```
base::IntrusiveHeap::IntrusiveHeap()
```

Явное объявление · строки 260–260

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1988322"></a>

## base::IntrusiveHeap::IntrusiveHeap

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 261 · function

```
base::IntrusiveHeap::IntrusiveHeap(const value_compare & comp,const heap_handle_accessor & access)
```

AST · строки 261–262

```
262 Инициализирует — : impl_(comp, access)
262 Пустое тело функции.
```

<a id="sym-1988323"></a>

## base::IntrusiveHeap::IntrusiveHeap

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 265 · function

```
base::IntrusiveHeap::IntrusiveHeap(InputIterator first,InputIterator last,const value_compare & comp=value_compare (),const heap_handle_accessor & access=heap_handle_accessor ())
```

AST · строки 265–271

```
269 Инициализирует — : impl_(comp, access)
270 Вызывает insert(first, last)
```

<a id="sym-1988324"></a>

## base::IntrusiveHeap::IntrusiveHeap

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 275 · prototype

```
base::IntrusiveHeap::IntrusiveHeap(IntrusiveHeap && other)
```

Явное объявление · строки 275–275

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1988325"></a>

## base::IntrusiveHeap::IntrusiveHeap

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 278 · prototype

```
base::IntrusiveHeap::IntrusiveHeap(const IntrusiveHeap &)
```

[Разбор связанной реализации](symbols-1989.md#sym-1988445)

Комментарий исходника

```
Copy constructor for an intrusive heap.
```

<a id="sym-1988326"></a>

## base::IntrusiveHeap::IntrusiveHeap

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 282 · function

```
base::IntrusiveHeap::IntrusiveHeap(std::initializer_list<U> ilist,const value_compare & comp=value_compare (),const heap_handle_accessor & access=heap_handle_accessor ())
```

AST · строки 282–287

```
285 Инициализирует — : impl_(comp, access)
286 Вызывает insert(std::begin(ilist), std::end(ilist))
```

<a id="sym-1988327"></a>

## base::IntrusiveHeap::~IntrusiveHeap

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 289 · prototype

```
base::IntrusiveHeap::~IntrusiveHeap()
```

[Разбор связанной реализации](symbols-1989.md#sym-1988446)

<a id="sym-1988328"></a>

## base::IntrusiveHeap::operator =

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 294 · prototype

```
IntrusiveHeap & base::IntrusiveHeap::operator =(IntrusiveHeap &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-1988329"></a>

## base::IntrusiveHeap::operator =

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 295 · prototype

```
IntrusiveHeap & base::IntrusiveHeap::operator =(const IntrusiveHeap &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1988330"></a>

## base::IntrusiveHeap::operator =

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 296 · prototype

```
IntrusiveHeap & base::IntrusiveHeap::operator =(std::initializer_list<value_type> ilist)
```

Реализация для этой записи пока не установлена.

<a id="sym-1988331"></a>

## base::IntrusiveHeap::at

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 307 · function

```
const_reference base::IntrusiveHeap::at(size_type pos) const
```

Возвращает результат impl_.heap_.at с аргументами pos. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 307–307

```
307 Возвращает impl_.heap_.at(pos)
```

<a id="sym-1988332"></a>

## base::IntrusiveHeap::at

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 308 · function

```
const_reference base::IntrusiveHeap::at(HeapHandle pos) const
```

AST · строки 308–310

```
309 Возвращает impl_.heap_.at(pos.index())
```

<a id="sym-1988333"></a>

## base::IntrusiveHeap::operator []

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 311 · function

```
const_reference base::IntrusiveHeap::operator [](size_type pos) const
```

Возвращает результат индексирования impl_.heap_ значением pos. Проверка допустимости индекса внутри оператора [] зависит от типа impl_.heap_.

AST · строки 311–311

```
311 Возвращает impl_.heap_[pos]
```

<a id="sym-1988334"></a>

## base::IntrusiveHeap::operator []

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 312 · function

```
const_reference base::IntrusiveHeap::operator [](HeapHandle pos) const
```

AST · строки 312–314

```
313 Возвращает impl_.heap_[pos.index()]
```

<a id="sym-1988335"></a>

## base::IntrusiveHeap::front

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 315 · function

```
const_reference base::IntrusiveHeap::front() const
```

Возвращает результат impl_.heap_.front без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 315–315

```
315 Возвращает impl_.heap_.front()
```

<a id="sym-1988336"></a>

## base::IntrusiveHeap::back

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 316 · function

```
const_reference base::IntrusiveHeap::back() const
```

Возвращает результат impl_.heap_.back без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 316–316

```
316 Возвращает impl_.heap_.back()
```

<a id="sym-1988337"></a>

## base::IntrusiveHeap::top

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 317 · function

```
const_reference base::IntrusiveHeap::top() const
```

Возвращает результат impl_.heap_.front без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 317–317

```
317 Возвращает impl_.heap_.front()
```

<a id="sym-1988338"></a>

## base::IntrusiveHeap::data

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 320 · function

```
const_pointer base::IntrusiveHeap::data() const
```

Возвращает результат impl_.heap_.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 320–320

```
320 Возвращает impl_.heap_.data()
```

<a id="sym-1988339"></a>

## base::IntrusiveHeap::reserve

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 325 · function

```
void base::IntrusiveHeap::reserve(size_type new_capacity)
```

Передаёт управление impl_.heap_.reserve с аргументами new_capacity. Сам вызов записан как отдельная инструкция.

AST · строки 325–325

```
325 Вызывает impl_.heap_.reserve(new_capacity)
```

<a id="sym-1988340"></a>

## base::IntrusiveHeap::capacity

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 326 · function

```
size_type base::IntrusiveHeap::capacity() const
```

Возвращает результат impl_.heap_.capacity без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 326–326

```
326 Возвращает impl_.heap_.capacity()
```

<a id="sym-1988341"></a>

## base::IntrusiveHeap::shrink_to_fit

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 327 · function

```
void base::IntrusiveHeap::shrink_to_fit()
```

Передаёт управление impl_.heap_.shrink_to_fit без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 327–327

```
327 Вызывает impl_.heap_.shrink_to_fit()
```

<a id="sym-1988342"></a>

## base::IntrusiveHeap::clear

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 332 · prototype

```
void base::IntrusiveHeap::clear()
```

[Разбор связанной реализации](symbols-1989.md#sym-1988450)

<a id="sym-1988343"></a>

## base::IntrusiveHeap::size

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 333 · function

```
size_type base::IntrusiveHeap::size() const
```

Возвращает результат impl_.heap_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 333–333

```
333 Возвращает impl_.heap_.size()
```

<a id="sym-1988344"></a>

## base::IntrusiveHeap::max_size

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 334 · function

```
size_type base::IntrusiveHeap::max_size() const
```

Возвращает результат impl_.heap_.max_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 334–334

```
334 Возвращает impl_.heap_.max_size()
```

<a id="sym-1988345"></a>

## base::IntrusiveHeap::empty

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 335 · function

```
bool base::IntrusiveHeap::empty() const
```

Возвращает результат impl_.heap_.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 335–335

```
335 Возвращает impl_.heap_.empty()
```

<a id="sym-1988346"></a>

## base::IntrusiveHeap::begin

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 342 · function

```
const_iterator base::IntrusiveHeap::begin() const
```

Возвращает результат impl_.heap_.cbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 342–342

```
342 Возвращает impl_.heap_.cbegin()
```

<a id="sym-1988347"></a>

## base::IntrusiveHeap::cbegin

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 343 · function

```
const_iterator base::IntrusiveHeap::cbegin() const
```

Возвращает результат impl_.heap_.cbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 343–343

```
343 Возвращает impl_.heap_.cbegin()
```

<a id="sym-1988348"></a>

## base::IntrusiveHeap::end

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 345 · function

```
const_iterator base::IntrusiveHeap::end() const
```

Возвращает результат impl_.heap_.cend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 345–345

```
345 Возвращает impl_.heap_.cend()
```

<a id="sym-1988349"></a>

## base::IntrusiveHeap::cend

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 346 · function

```
const_iterator base::IntrusiveHeap::cend() const
```

Возвращает результат impl_.heap_.cend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 346–346

```
346 Возвращает impl_.heap_.cend()
```

<a id="sym-1988350"></a>

## base::IntrusiveHeap::rbegin

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 348 · function

```
const_reverse_iterator base::IntrusiveHeap::rbegin() const
```

Возвращает результат impl_.heap_.crbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 348–348

```
348 Возвращает impl_.heap_.crbegin()
```

<a id="sym-1988351"></a>

## base::IntrusiveHeap::crbegin

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 349 · function

```
const_reverse_iterator base::IntrusiveHeap::crbegin() const
```

Возвращает результат impl_.heap_.crbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 349–349

```
349 Возвращает impl_.heap_.crbegin()
```

<a id="sym-1988352"></a>

## base::IntrusiveHeap::rend

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 351 · function

```
const_reverse_iterator base::IntrusiveHeap::rend() const
```

Возвращает результат impl_.heap_.crend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 351–351

```
351 Возвращает impl_.heap_.crend()
```

<a id="sym-1988353"></a>

## base::IntrusiveHeap::crend

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 352 · function

```
const_reverse_iterator base::IntrusiveHeap::crend() const
```

Возвращает результат impl_.heap_.crend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 352–352

```
352 Возвращает impl_.heap_.crend()
```

<a id="sym-1988354"></a>

## base::IntrusiveHeap::insert

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 361 · function

```
const_iterator base::IntrusiveHeap::insert(const value_type & value)
```

Возвращает результат InsertImpl с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 361–361

```
361 Возвращает InsertImpl(value)
```

<a id="sym-1988355"></a>

## base::IntrusiveHeap::insert

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 362 · function

```
const_iterator base::IntrusiveHeap::insert(value_type && value)
```

AST · строки 362–364

```
363 Возвращает InsertImpl(std::move_if_noexcept(value))
```

<a id="sym-1988356"></a>

## base::IntrusiveHeap::insert

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 367 · prototype

```
void base::IntrusiveHeap::insert(InputIterator first,InputIterator last)
```

[Разбор связанной реализации](symbols-1989.md#sym-1988451)

<a id="sym-1988357"></a>

## base::IntrusiveHeap::emplace

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 370 · prototype

```
const_iterator base::IntrusiveHeap::emplace(Args &&...args)
```

[Разбор связанной реализации](symbols-1989.md#sym-1988452)

<a id="sym-1988358"></a>

## base::IntrusiveHeap::take

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 385 · prototype

```
value_type base::IntrusiveHeap::take(size_type pos)
```

[Разбор связанной реализации](symbols-1989.md#sym-1988453)

Комментарий исходника

```
Takes the element from the heap at the given position, erasing that entry
from the heap. This can only be called if |value_type| is movable.
```

<a id="sym-1988359"></a>

## base::IntrusiveHeap::take

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 390 · function

```
value_type base::IntrusiveHeap::take(P pos)
```

AST · строки 390–392

```
391 Возвращает take(ToIndex(pos))
```

<a id="sym-1988360"></a>

## base::IntrusiveHeap::take_top

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 395 · function

```
value_type base::IntrusiveHeap::take_top()
```

Возвращает результат take с аргументами 0u. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 395–395

```
395 Возвращает take(0u)
```

<a id="sym-1988361"></a>

## base::IntrusiveHeap::erase

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 398 · prototype

```
void base::IntrusiveHeap::erase(size_type pos)
```

[Разбор связанной реализации](symbols-1989.md#sym-1988454)

Комментарий исходника

```
Erases the element at the given position |pos|.
```

<a id="sym-1988362"></a>

## base::IntrusiveHeap::erase

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 402 · function

```
void base::IntrusiveHeap::erase(P pos)
```

AST · строки 402–404

```
403 Вызывает erase(ToIndex(pos))
```

<a id="sym-1988363"></a>

## base::IntrusiveHeap::pop

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 408 · function

```
void base::IntrusiveHeap::pop()
```

Передаёт управление erase с аргументами 0u. Сам вызов записан как отдельная инструкция.

AST · строки 408–408

```
408 Вызывает erase(0u)
```

<a id="sym-1988364"></a>

## base::IntrusiveHeap::EraseIf

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 417 · function

```
void base::IntrusiveHeap::EraseIf(Functor predicate)
```

AST · строки 417–451

```
420 Объявляет — auto erase_start = std::stable_partition( impl_.heap_.begin(), impl_.heap_.end(), [&](const auto& element) { return !predicate(element); });
425 Цикл — for (size_t i = static_cast<size_t>(erase_start - impl_.heap_.begin()); i < impl_.heap_.size(); ++i)
427   Вызывает ClearHeapHandle(i)
434 Объявляет — StackVector<value_type, 8> elements_to_delete;
435 Вызывает std::move(erase_start, impl_.heap_.end(), std::back_inserter(elements_to_delete.container()))
438 Вызывает impl_.heap_.erase(erase_start, impl_.heap_.end())
441 Если (elements_to_delete->empty())
442   Завершает вызов без значения
445 Вызывает ranges::make_heap(impl_.heap_, value_comp())
446 Цикл — for (size_t i = 0; i < size(); ++i)
447   Вызывает SetHeapHandle(i)
450 Вызывает elements_to_delete->clear()
```

<a id="sym-1988365"></a>

## base::IntrusiveHeap::EraseIf::__anon69af03300202

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 422 · function

```
base::IntrusiveHeap::EraseIf::__anon69af03300202(const auto& element)
```

Лямбда AST · строки 422–422

```
422 Захват лямбды — [&]
422 Возвращает !predicate(element)
```

<a id="sym-1988366"></a>

## base::IntrusiveHeap::Replace

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 459 · function

```
const_iterator base::IntrusiveHeap::Replace(size_type pos,const T & element)
```

Возвращает результат ReplaceImpl с аргументами pos, element. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 459–461

```
460 Возвращает ReplaceImpl(pos, element)
```

<a id="sym-1988367"></a>

## base::IntrusiveHeap::Replace

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 462 · function

```
const_iterator base::IntrusiveHeap::Replace(size_type pos,T && element)
```

AST · строки 462–464

```
463 Возвращает ReplaceImpl(pos, std::move_if_noexcept(element))
```

<a id="sym-1988368"></a>

## base::IntrusiveHeap::Replace

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 468 · function

```
const_iterator base::IntrusiveHeap::Replace(P pos,const T & element)
```

AST · строки 468–470

```
469 Возвращает ReplaceImpl(ToIndex(pos), element)
```

<a id="sym-1988369"></a>

## base::IntrusiveHeap::Replace

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 472 · function

```
const_iterator base::IntrusiveHeap::Replace(P pos,T && element)
```

AST · строки 472–474

```
473 Возвращает ReplaceImpl(ToIndex(pos), std::move_if_noexcept(element))
```

<a id="sym-1988370"></a>

## base::IntrusiveHeap::ReplaceTop

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 477 · function

```
const_iterator base::IntrusiveHeap::ReplaceTop(const T & element)
```

Возвращает результат ReplaceTopImpl с аргументами element. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 477–479

```
478 Возвращает ReplaceTopImpl(element)
```

<a id="sym-1988371"></a>

## base::IntrusiveHeap::ReplaceTop

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 480 · function

```
const_iterator base::IntrusiveHeap::ReplaceTop(T && element)
```

AST · строки 480–482

```
481 Возвращает ReplaceTopImpl(std::move_if_noexcept(element))
```

<a id="sym-1988372"></a>

## base::IntrusiveHeap::Update

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 488 · prototype

```
const_iterator base::IntrusiveHeap::Update(size_type pos)
```

[Разбор связанной реализации](symbols-1989.md#sym-1988455)

Комментарий исходника

```
Causes the object at the given location to be resorted into an appropriate
position in the heap. To be used if the object in the heap was externally
modified, and the heap needs to be repaired. This only works if a single
heap element has been modified, otherwise the behaviour is undefined.
```

<a id="sym-1988373"></a>

## base::IntrusiveHeap::Update

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 490 · function

```
const_iterator base::IntrusiveHeap::Update(P pos)
```

AST · строки 490–492

```
491 Возвращает Update(ToIndex(pos))
```

<a id="sym-1988374"></a>

## base::IntrusiveHeap::Modify

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 498 · function

```
const_iterator base::IntrusiveHeap::Modify(P pos,UnaryOperation unary_op)
```

AST · строки 498–502

```
499 Объявляет — size_type index = ToIndex(pos);
500 Вызывает unary_op(impl_.heap_.at(index))
501 Возвращает Update(index)
```

<a id="sym-1988375"></a>

## base::IntrusiveHeap::value_comp

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 507 · function

```
const value_compare & base::IntrusiveHeap::value_comp() const
```

Возвращает результат impl_.get_value_compare без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 507–507

```
507 Возвращает impl_.get_value_compare()
```

<a id="sym-1988376"></a>

## base::IntrusiveHeap::heap_handle_access

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 509 · function

```
const heap_handle_accessor & base::IntrusiveHeap::heap_handle_access() const
```

Возвращает результат impl_.get_heap_handle_access без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 509–511

```
510 Возвращает impl_.get_heap_handle_access()
```

<a id="sym-1988377"></a>

## base::IntrusiveHeap::swap

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 516 · prototype

```
void base::IntrusiveHeap::swap(IntrusiveHeap & other)
```

[Разбор связанной реализации](symbols-1989.md#sym-1988456)

<a id="sym-1988378"></a>

## base::swap

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 517 · function

```
void base::swap(IntrusiveHeap & lhs,IntrusiveHeap & rhs)
```

Передаёт управление lhs.swap с аргументами rhs. Сам вызов записан как отдельная инструкция.

AST · строки 517–517

```
517 Вызывает lhs.swap(rhs)
```

<a id="sym-1988379"></a>

## base::operator ==

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 522 · function

```
bool base::operator ==(const IntrusiveHeap & lhs,const IntrusiveHeap & rhs)
```

Результат определяет оператор == для левого операнда lhs.impl_.heap_ и правого операнда rhs.impl_.heap_.

AST · строки 522–524

```
523 Возвращает lhs.impl_.heap_ == rhs.impl_.heap_
```

<a id="sym-1988380"></a>

## base::operator !=

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 525 · function

```
bool base::operator !=(const IntrusiveHeap & lhs,const IntrusiveHeap & rhs)
```

Результат определяет оператор != для левого операнда lhs.impl_.heap_ и правого операнда rhs.impl_.heap_.

AST · строки 525–527

```
526 Возвращает lhs.impl_.heap_ != rhs.impl_.heap_
```

<a id="sym-1988381"></a>

## base::IntrusiveHeap::ToIndex

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 534 · function

```
size_type base::IntrusiveHeap::ToIndex(HeapHandle handle)
```

Возвращает результат handle.index без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 534–534

```
534 Возвращает handle.index()
```

<a id="sym-1988382"></a>

## base::IntrusiveHeap::ToIndex

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 535 · prototype

```
size_type base::IntrusiveHeap::ToIndex(const_iterator pos)
```

[Разбор связанной реализации](symbols-1989.md#sym-1988457)

<a id="sym-1988383"></a>

## base::IntrusiveHeap::ToIndex

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 536 · prototype

```
size_type base::IntrusiveHeap::ToIndex(const_reverse_iterator pos)
```

[Разбор связанной реализации](symbols-1989.md#sym-1988458)

<a id="sym-1988384"></a>

## base::IntrusiveHeap::ToIndex

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 542 · function

```
size_type base::IntrusiveHeap::ToIndex(I pos)
```

AST · строки 542–544

```
543 Возвращает static_cast<size_type>(pos)
```

<a id="sym-1988385"></a>

## base::IntrusiveHeap::GetLastIndex

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 547 · function

```
size_type base::IntrusiveHeap::GetLastIndex() const
```

AST · строки 547–547

```
547 Возвращает impl_.heap_.size() - 1
```

<a id="sym-1988386"></a>

## base::IntrusiveHeap::SetHeapHandle

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 550 · prototype

```
void base::IntrusiveHeap::SetHeapHandle(size_type i)
```

[Разбор связанной реализации](symbols-1989.md#sym-1988459)

Комментарий исходника

```
Helper functions for setting heap handles.
```

<a id="sym-1988387"></a>

## base::IntrusiveHeap::ClearHeapHandle

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 551 · prototype

```
void base::IntrusiveHeap::ClearHeapHandle(size_type i)
```

[Разбор связанной реализации](symbols-1989.md#sym-1988460)

<a id="sym-1988388"></a>

## base::IntrusiveHeap::GetHeapHandle

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 552 · prototype

```
HeapHandle base::IntrusiveHeap::GetHeapHandle(size_type i)
```

[Разбор связанной реализации](symbols-1989.md#sym-1988461)

<a id="sym-1988389"></a>

## base::IntrusiveHeap::Less

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 556 · prototype

```
bool base::IntrusiveHeap::Less(size_type i,size_type j)
```

[Разбор связанной реализации](symbols-1989.md#sym-1988462)

Комментарий исходника

```
Helpers for doing comparisons between elements inside and outside of the
heap.
```

<a id="sym-1988390"></a>

## base::IntrusiveHeap::Less

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 557 · prototype

```
bool base::IntrusiveHeap::Less(const T & element,size_type i)
```

[Разбор связанной реализации](symbols-1989.md#sym-1988463)

<a id="sym-1988391"></a>

## base::IntrusiveHeap::Less

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 558 · prototype

```
bool base::IntrusiveHeap::Less(size_type i,const T & element)
```

[Разбор связанной реализации](symbols-1989.md#sym-1988464)

<a id="sym-1988392"></a>

## base::IntrusiveHeap::MakeHole

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 569 · prototype

```
void base::IntrusiveHeap::MakeHole(size_type pos)
```

[Разбор связанной реализации](symbols-1989.md#sym-1988465)

Комментарий исходника

```
Primitive helpers for adding removing / elements to the heap. To minimize
moves, the heap is implemented by making a hole where an element used to
be (or where a new element will soon be), and moving the hole around,
before finally filling the hole or deleting the entry corresponding to the
hole.
```

<a id="sym-1988393"></a>

## base::IntrusiveHeap::FillHole

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 571 · prototype

```
void base::IntrusiveHeap::FillHole(size_type hole,U element)
```

[Разбор связанной реализации](symbols-1989.md#sym-1988466)

<a id="sym-1988394"></a>

## base::IntrusiveHeap::MoveHole

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 572 · prototype

```
void base::IntrusiveHeap::MoveHole(size_type new_hole_pos,size_type old_hole_pos)
```

[Разбор связанной реализации](symbols-1989.md#sym-1988467)

<a id="sym-1988395"></a>

## base::IntrusiveHeap::MoveHoleUpAndFill

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 577 · prototype

```
size_type base::IntrusiveHeap::MoveHoleUpAndFill(size_type hole_pos,U element)
```

[Разбор связанной реализации](symbols-1989.md#sym-1988468)

Комментарий исходника

```
Moves a hold up the tree and fills it with the provided |element|. Returns
the final index of the element.
```

<a id="sym-1988396"></a>

## base::IntrusiveHeap::MoveHoleDownAndFill

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 590 · prototype

```
size_type base::IntrusiveHeap::MoveHoleDownAndFill(size_type hole_pos,U element)
```

[Разбор связанной реализации](symbols-1989.md#sym-1988469)

<a id="sym-1988397"></a>

## base::IntrusiveHeap::InsertImpl

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 595 · prototype

```
const_iterator base::IntrusiveHeap::InsertImpl(U element)
```

[Разбор связанной реализации](symbols-1989.md#sym-1988470)

Комментарий исходника

```
Implementation of Insert and Replace built on top of the MoveHole
primitives.
```

<a id="sym-1988398"></a>

## base::IntrusiveHeap::ReplaceImpl

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 597 · prototype

```
const_iterator base::IntrusiveHeap::ReplaceImpl(size_type pos,U element)
```

[Разбор связанной реализации](symbols-1989.md#sym-1988471)

<a id="sym-1988399"></a>

## base::IntrusiveHeap::ReplaceTopImpl

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 599 · prototype

```
const_iterator base::IntrusiveHeap::ReplaceTopImpl(U element)
```

[Разбор связанной реализации](symbols-1989.md#sym-1988472)

<a id="sym-1988400"></a>

## base::IntrusiveHeap::Impl::Impl

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 607 · function

```
base::IntrusiveHeap::Impl::Impl(const value_compare & value_comp,const heap_handle_accessor & heap_handle_access)
```

AST · строки 607–609

```
609 Инициализирует — : value_compare(value_comp), heap_handle_accessor(heap_handle_access)
609 Пустое тело функции.
```

<a id="sym-1988401"></a>

## base::IntrusiveHeap::Impl::Impl

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 611 · prototype

```
base::IntrusiveHeap::Impl::Impl()
```

Явное объявление · строки 611–611

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1988402"></a>

## base::IntrusiveHeap::Impl::Impl

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 612 · prototype

```
base::IntrusiveHeap::Impl::Impl(Impl &&)
```

Явное объявление · строки 612–612

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1988403"></a>

## base::IntrusiveHeap::Impl::Impl

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 613 · prototype

```
base::IntrusiveHeap::Impl::Impl(const Impl &)
```

Явное объявление · строки 613–613

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1988404"></a>

## base::IntrusiveHeap::Impl::operator =

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 614 · prototype

```
Impl & base::IntrusiveHeap::Impl::operator =(Impl && other)
```

Явное объявление · строки 614–614

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1988405"></a>

## base::IntrusiveHeap::Impl::operator =

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 615 · prototype

```
Impl & base::IntrusiveHeap::Impl::operator =(const Impl & other)
```

Явное объявление · строки 615–615

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1988406"></a>

## base::IntrusiveHeap::Impl::get_value_compare

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 617 · function

```
const value_compare & base::IntrusiveHeap::Impl::get_value_compare() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 617–617

```
617 Возвращает *this
```

<a id="sym-1988407"></a>

## base::IntrusiveHeap::Impl::get_value_compare

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 618 · function

```
value_compare & base::IntrusiveHeap::Impl::get_value_compare()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 618–618

```
618 Возвращает *this
```

<a id="sym-1988408"></a>

## base::IntrusiveHeap::Impl::get_heap_handle_access

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 620 · function

```
const heap_handle_accessor & base::IntrusiveHeap::Impl::get_heap_handle_access() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 620–620

```
620 Возвращает *this
```

<a id="sym-1988409"></a>

## base::IntrusiveHeap::Impl::get_heap_handle_access

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 621 · function

```
heap_handle_accessor & base::IntrusiveHeap::Impl::get_heap_handle_access()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 621–621

```
621 Возвращает *this
```

<a id="sym-1988410"></a>

## base::InternalHeapHandleStorage::InternalHeapHandleStorage

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 634 · prototype

```
base::InternalHeapHandleStorage::InternalHeapHandleStorage()
```

Вхождение вызова · строки 634–634

```
634 В теле другой функции вызывается InternalHeapHandleStorage(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1988411"></a>

## base::InternalHeapHandleStorage::InternalHeapHandleStorage

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 635 · prototype

```
base::InternalHeapHandleStorage::InternalHeapHandleStorage(const InternalHeapHandleStorage &)
```

Явное объявление · строки 635–635

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1988412"></a>

## base::InternalHeapHandleStorage::InternalHeapHandleStorage

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 636 · prototype

```
base::InternalHeapHandleStorage::InternalHeapHandleStorage(InternalHeapHandleStorage && other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1988413"></a>

## base::InternalHeapHandleStorage::~InternalHeapHandleStorage

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 637 · prototype

```
base::InternalHeapHandleStorage::~InternalHeapHandleStorage()
```

Реализация для этой записи пока не установлена.

<a id="sym-1988414"></a>

## base::InternalHeapHandleStorage::operator =

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 639 · prototype

```
InternalHeapHandleStorage & base::InternalHeapHandleStorage::operator =(const InternalHeapHandleStorage &)
```

Явное объявление · строки 639–639

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1988415"></a>

## base::InternalHeapHandleStorage::operator =

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 641 · prototype

```
InternalHeapHandleStorage & base::InternalHeapHandleStorage::operator =(InternalHeapHandleStorage && other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1988416"></a>

## base::InternalHeapHandleStorage::handle

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 646 · function

```
HeapHandle * base::InternalHeapHandleStorage::handle() const
```

Возвращает результат handle_.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 646–646

```
646 Возвращает handle_.get()
```

<a id="sym-1988417"></a>

## base::InternalHeapHandleStorage::SetHeapHandle

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 650 · function

```
void base::InternalHeapHandleStorage::SetHeapHandle(HeapHandle handle)
```

AST · строки 650–654

```
651 Вызывает DCHECK(handle.IsValid())
652 Если (handle_)
653   Записывает в *handle_ значение handle
```

<a id="sym-1988418"></a>

## base::InternalHeapHandleStorage::ClearHeapHandle

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 655 · function

```
void base::InternalHeapHandleStorage::ClearHeapHandle()
```

AST · строки 655–658

```
656 Если (handle_)
657   Вызывает handle_->reset()
```

<a id="sym-1988419"></a>

## base::InternalHeapHandleStorage::GetHeapHandle

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 659 · function

```
HeapHandle base::InternalHeapHandleStorage::GetHeapHandle() const
```

AST · строки 659–663

```
660 Если (handle_)
661   Возвращает *handle_
662 Возвращает HeapHandle::Invalid()
```

<a id="sym-1988420"></a>

## base::InternalHeapHandleStorage::swap

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 666 · prototype

```
void base::InternalHeapHandleStorage::swap(InternalHeapHandleStorage & other)
```

Комментарий исходника

```
Utility functions.
```

<a id="sym-1988421"></a>

## base::swap

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 667 · function

```
void base::swap(InternalHeapHandleStorage & lhs,InternalHeapHandleStorage & rhs)
```

Передаёт управление lhs.swap с аргументами rhs. Сам вызов записан как отдельная инструкция.

AST · строки 667–670

```
669 Вызывает lhs.swap(rhs)
```

<a id="sym-1988422"></a>

## base::WithHeapHandle::WithHeapHandle

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 682 · prototype

```
base::WithHeapHandle::WithHeapHandle()
```

Явное объявление · строки 682–682

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1988423"></a>

## base::WithHeapHandle::WithHeapHandle

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 686 · function

```
base::WithHeapHandle::WithHeapHandle(U value)
```

AST · строки 686–686

```
686 Инициализирует — : value_(std::move_if_noexcept(value))
686 Пустое тело функции.
```

<a id="sym-1988424"></a>

## base::WithHeapHandle::WithHeapHandle

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 687 · function

```
base::WithHeapHandle::WithHeapHandle(T && value)
```

AST · строки 687–687

```
687 Инициализирует — : value_(std::move(value))
687 Пустое тело функции.
```

<a id="sym-1988425"></a>

## base::WithHeapHandle::WithHeapHandle

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 690 · prototype

```
base::WithHeapHandle::WithHeapHandle(Args &&...args)
```

[Разбор связанной реализации](symbols-1989.md#sym-1988473)

Комментарий исходника

```
Constructor that forwards all arguments along to |value_|.
```

<a id="sym-1988426"></a>

## base::WithHeapHandle::WithHeapHandle

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 691 · prototype

```
base::WithHeapHandle::WithHeapHandle(const WithHeapHandle &)
```

Явное объявление · строки 691–691

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1988427"></a>

## base::WithHeapHandle::WithHeapHandle

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 692 · prototype

```
base::WithHeapHandle::WithHeapHandle(WithHeapHandle && other)
```

Явное объявление · строки 692–692

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1988428"></a>

## base::WithHeapHandle::~WithHeapHandle

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 693 · prototype

```
base::WithHeapHandle::~WithHeapHandle()
```

Явное объявление · строки 693–693

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1988429"></a>

## base::WithHeapHandle::operator =

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 695 · prototype

```
WithHeapHandle & base::WithHeapHandle::operator =(const WithHeapHandle &)
```

Явное объявление · строки 695–695

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1988430"></a>

## base::WithHeapHandle::operator =

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 696 · prototype

```
WithHeapHandle & base::WithHeapHandle::operator =(WithHeapHandle && other)
```

Явное объявление · строки 696–696

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1988431"></a>

## base::WithHeapHandle::value

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 698 · function

```
T & base::WithHeapHandle::value()
```

Границы Ctags · строки 698–698

```
698 Возвращает value_
```

<a id="sym-1988432"></a>

## base::WithHeapHandle::value

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 699 · function

```
const T & base::WithHeapHandle::value() const
```

Границы Ctags · строки 699–699

```
699 Возвращает value_
```

<a id="sym-1988433"></a>

## base::WithHeapHandle::swap

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 702 · prototype

```
void base::WithHeapHandle::swap(WithHeapHandle & other)
```

[Разбор связанной реализации](symbols-1989.md#sym-1988474)

Комментарий исходника

```
Utility functions.
```

<a id="sym-1988434"></a>

## base::swap

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 703 · function

```
void base::swap(WithHeapHandle & lhs,WithHeapHandle & rhs)
```

Передаёт управление lhs.swap с аргументами rhs. Сам вызов записан как отдельная инструкция.

AST · строки 703–703

```
703 Вызывает lhs.swap(rhs)
```

<a id="sym-1988435"></a>

## base::operator ==

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 706 · function

```
bool base::operator ==(const WithHeapHandle & lhs,const WithHeapHandle & rhs)
```

Результат определяет оператор == для левого операнда lhs.value_ и правого операнда rhs.value_.

AST · строки 706–708

```
707 Возвращает lhs.value_ == rhs.value_
```

<a id="sym-1988436"></a>

## base::operator !=

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 709 · function

```
bool base::operator !=(const WithHeapHandle & lhs,const WithHeapHandle & rhs)
```

Результат определяет оператор != для левого операнда lhs.value_ и правого операнда rhs.value_.

AST · строки 709–711

```
710 Возвращает lhs.value_ != rhs.value_
```

<a id="sym-1988437"></a>

## base::operator <=

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 712 · function

```
bool base::operator <=(const WithHeapHandle & lhs,const WithHeapHandle & rhs)
```

Результат определяет оператор <= для левого операнда lhs.value_ и правого операнда rhs.value_.

AST · строки 712–714

```
713 Возвращает lhs.value_ <= rhs.value_
```

<a id="sym-1988438"></a>

## base::operator <

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 715 · function

```
bool base::operator <(const WithHeapHandle & lhs,const WithHeapHandle & rhs)
```

Результат определяет оператор < для левого операнда lhs.value_ и правого операнда rhs.value_.

AST · строки 715–717

```
716 Возвращает lhs.value_ < rhs.value_
```

<a id="sym-1988439"></a>

## base::operator >=

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 718 · function

```
bool base::operator >=(const WithHeapHandle & lhs,const WithHeapHandle & rhs)
```

Результат определяет оператор >= для левого операнда lhs.value_ и правого операнда rhs.value_.

AST · строки 718–720

```
719 Возвращает lhs.value_ >= rhs.value_
```

<a id="sym-1988440"></a>

## base::operator >

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 721 · function

```
bool base::operator >(const WithHeapHandle & lhs,const WithHeapHandle & rhs)
```

Результат определяет оператор > для левого операнда lhs.value_ и правого операнда rhs.value_.

AST · строки 721–723

```
722 Возвращает lhs.value_ > rhs.value_
```

<a id="sym-1988441"></a>

## base::intrusive_heap::ParentIndex

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 734 · function

```
BASE_EXPORT size_t base::intrusive_heap::ParentIndex(size_t i)
```

AST · строки 734–737

```
735 Вызывает DCHECK_NE(0u, i)
736 Возвращает (i - 1) / 2
```

<a id="sym-1988442"></a>

## base::intrusive_heap::LeftIndex

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 739 · function

```
BASE_EXPORT size_t base::intrusive_heap::LeftIndex(size_t i)
```

AST · строки 739–741

```
740 Возвращает 2 * i + 1
```

<a id="sym-1988443"></a>

## base::intrusive_heap::IsInvalid

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 744 · function

```
bool base::intrusive_heap::IsInvalid(const HandleType & handle)
```

AST · строки 744–746

```
745 Возвращает !handle || !handle->IsValid()
```

<a id="sym-1988444"></a>

## base::intrusive_heap::CheckInvalidOrEqualTo

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 748 · function

```
BASE_EXPORT void base::intrusive_heap::CheckInvalidOrEqualTo(HeapHandle handle,size_t index)
```

AST · строки 748–751

```
749 Если (handle.IsValid())
750   Вызывает DCHECK_EQ(index, handle.index())
```

<a id="sym-1988445"></a>

## base::IntrusiveHeap::IntrusiveHeap

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 759 · function

```
base::IntrusiveHeap::IntrusiveHeap(const IntrusiveHeap & other)
```

AST · строки 759–765

```
761 Инициализирует — : impl_(other.impl_)
762 Цикл — for (size_t i = 0; i < size(); ++i)
763   Вызывает SetHeapHandle(i)
```

<a id="sym-1988446"></a>

## base::IntrusiveHeap::~IntrusiveHeap

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 768 · function

```
base::IntrusiveHeap::~IntrusiveHeap()
```

Передаёт управление clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 768–770

```
769 Вызывает clear()
```

<a id="sym-1988447"></a>

## base::IntrusiveHeap::operator =

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 774 · function

```
IntrusiveHeap<T,Compare,HeapHandleAccessor> & base::IntrusiveHeap::operator =(IntrusiveHeap && other)
```

AST · строки 774–779

```
776 Вызывает clear()
777 Записывает в impl_ значение std::move(other.impl_)
778 Возвращает *this
```

<a id="sym-1988448"></a>

## base::IntrusiveHeap::operator =

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 783 · function

```
IntrusiveHeap<T,Compare,HeapHandleAccessor> & base::IntrusiveHeap::operator =(const IntrusiveHeap & other)
```

AST · строки 783–791

```
785 Вызывает clear()
786 Записывает в impl_ значение other.impl_
787 Цикл — for (size_t i = 0; i < size(); ++i)
788   Вызывает SetHeapHandle(i)
790 Возвращает *this
```

<a id="sym-1988449"></a>

## base::IntrusiveHeap::operator =

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 795 · function

```
IntrusiveHeap<T,Compare,HeapHandleAccessor> & base::IntrusiveHeap::operator =(std::initializer_list<value_type> ilist)
```

AST · строки 795–799

```
797 Вызывает clear()
798 Вызывает insert(std::begin(ilist), std::end(ilist))
```

<a id="sym-1988450"></a>

## base::IntrusiveHeap::clear

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 802 · function

```
void base::IntrusiveHeap::clear()
```

AST · строки 802–810

```
804 Цикл — for (size_type i = 0; i < size(); ++i)
805   Вызывает ClearHeapHandle(i)
809 Вызывает impl_.heap_.clear()
```

<a id="sym-1988451"></a>

## base::IntrusiveHeap::insert

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 814 · function

```
void base::IntrusiveHeap::insert(InputIterator first,InputIterator last)
```

AST · строки 814–819

```
816 Цикл — for (auto it = first; it != last; ++it)
817   Вызывает insert(value_type(*it))
```

<a id="sym-1988452"></a>

## base::IntrusiveHeap::emplace

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 824 · function

```
IntrusiveHeap<T,Compare,HeapHandleAccessor>::const_iterator base::IntrusiveHeap::emplace(Args &&...args)
```

AST · строки 824–827

```
825 Объявляет — value_type value(std::forward<Args>(args)...);
826 Возвращает InsertImpl(std::move_if_noexcept(value))
```

<a id="sym-1988453"></a>

## base::IntrusiveHeap::take

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 831 · function

```
IntrusiveHeap<T,Compare,HeapHandleAccessor>::value_type base::IntrusiveHeap::take(size_type pos)
```

AST · строки 831–850

```
833 Вызывает MakeHole(pos)
834 Объявляет — value_type val = std::move(impl_.heap_[pos]);
838 Если (pos != GetLastIndex())
839   Вызывает MakeHole(GetLastIndex())
843   Вызывает MoveHoleDownAndFill<WithLeafElement>( pos, std::move(impl_.heap_[GetLastIndex()]))
847 Вызывает impl_.heap_.pop_back()
849 Возвращает val
```

<a id="sym-1988454"></a>

## base::IntrusiveHeap::erase

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 854 · function

```
void base::IntrusiveHeap::erase(size_type pos)
```

AST · строки 854–871

```
855 Вызывает DCHECK_LT(pos, size())
857 Вызывает MakeHole(pos)
861 Если (pos != GetLastIndex())
862   Вызывает MakeHole(GetLastIndex())
866   Вызывает MoveHoleDownAndFill<WithLeafElement>( pos, std::move_if_noexcept(impl_.heap_[GetLastIndex()]))
870 Вызывает impl_.heap_.pop_back()
```

<a id="sym-1988455"></a>

## base::IntrusiveHeap::Update

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 875 · function

```
IntrusiveHeap<T,Compare,HeapHandleAccessor>::const_iterator base::IntrusiveHeap::Update(size_type pos)
```

AST · строки 875–895

```
876 Вызывает DCHECK_LT(pos, size())
877 Вызывает MakeHole(pos)
880 Объявляет — bool child_greater_eq_parent = false;
881 Объявляет — size_type i = 0;
882 Если (pos > 0)
883   Записывает в i значение intrusive_heap::ParentIndex(pos)
884   Записывает в child_greater_eq_parent значение !Less(pos, i)
887 Если (child_greater_eq_parent)
888   Записывает в i значение MoveHoleUpAndFill(pos, std::move_if_noexcept(impl_.heap_[pos]))
889 Иначе
890   Записывает в i значение MoveHoleDownAndFill<WithElement>( pos, std::move_if_noexcept(impl_.heap_[pos]))
894 Возвращает cbegin() + i
```

<a id="sym-1988456"></a>

## base::IntrusiveHeap::swap

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 898 · function

```
void base::IntrusiveHeap::swap(IntrusiveHeap & other)
```

AST · строки 898–904

```
900 Вызывает std::swap(impl_.get_value_compare(), other.impl_.get_value_compare())
901 Вызывает std::swap(impl_.get_heap_handle_access(), other.impl_.get_heap_handle_access())
903 Вызывает std::swap(impl_.heap_, other.impl_.heap_)
```

<a id="sym-1988457"></a>

## base::IntrusiveHeap::ToIndex

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 908 · function

```
IntrusiveHeap<T,Compare,HeapHandleAccessor>::size_type base::IntrusiveHeap::ToIndex(const_iterator pos)
```

AST · строки 908–914

```
909 Вызывает DCHECK(cbegin() <= pos)
910 Вызывает DCHECK(pos <= cend())
911 Если (pos == cend())
912   Возвращает HeapHandle::kInvalidIndex
913 Возвращает pos - cbegin()
```

<a id="sym-1988458"></a>

## base::IntrusiveHeap::ToIndex

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 918 · function

```
IntrusiveHeap<T,Compare,HeapHandleAccessor>::size_type base::IntrusiveHeap::ToIndex(const_reverse_iterator pos)
```

AST · строки 918–925

```
920 Вызывает DCHECK(crbegin() <= pos)
921 Вызывает DCHECK(pos <= crend())
922 Если (pos == crend())
923   Возвращает HeapHandle::kInvalidIndex
924 Возвращает (pos.base() - cbegin()) - 1
```

<a id="sym-1988459"></a>

## base::IntrusiveHeap::SetHeapHandle

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 928 · function

```
void base::IntrusiveHeap::SetHeapHandle(size_type i)
```

AST · строки 928–931

```
929 Вызывает impl_.get_heap_handle_access().SetHeapHandle(&impl_.heap_[i], HeapHandle(i))
930 Вызывает intrusive_heap::CheckInvalidOrEqualTo(GetHeapHandle(i), i)
```

<a id="sym-1988460"></a>

## base::IntrusiveHeap::ClearHeapHandle

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 934 · function

```
void base::IntrusiveHeap::ClearHeapHandle(size_type i)
```

AST · строки 934–938

```
936 Вызывает impl_.get_heap_handle_access().ClearHeapHandle(&impl_.heap_[i])
937 Вызывает DCHECK(!GetHeapHandle(i).IsValid())
```

<a id="sym-1988461"></a>

## base::IntrusiveHeap::GetHeapHandle

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 941 · function

```
HeapHandle base::IntrusiveHeap::GetHeapHandle(size_type i)
```

AST · строки 941–944

```
943 Возвращает impl_.get_heap_handle_access().GetHeapHandle(&impl_.heap_[i])
```

<a id="sym-1988462"></a>

## base::IntrusiveHeap::Less

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 947 · function

```
bool base::IntrusiveHeap::Less(size_type i,size_type j)
```

AST · строки 947–952

```
949 Вызывает DCHECK_LT(i, size())
950 Вызывает DCHECK_LT(j, size())
951 Возвращает impl_.get_value_compare()(impl_.heap_[i], impl_.heap_[j])
```

<a id="sym-1988463"></a>

## base::IntrusiveHeap::Less

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 955 · function

```
bool base::IntrusiveHeap::Less(const T & element,size_type i)
```

AST · строки 955–959

```
957 Вызывает DCHECK_LT(i, size())
958 Возвращает impl_.get_value_compare()(element, impl_.heap_[i])
```

<a id="sym-1988464"></a>

## base::IntrusiveHeap::Less

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 962 · function

```
bool base::IntrusiveHeap::Less(size_type i,const T & element)
```

AST · строки 962–966

```
964 Вызывает DCHECK_LT(i, size())
965 Возвращает impl_.get_value_compare()(impl_.heap_[i], element)
```

<a id="sym-1988465"></a>

## base::IntrusiveHeap::MakeHole

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 969 · function

```
void base::IntrusiveHeap::MakeHole(size_type pos)
```

AST · строки 969–972

```
970 Вызывает DCHECK_LT(pos, size())
971 Вызывает ClearHeapHandle(pos)
```

<a id="sym-1988466"></a>

## base::IntrusiveHeap::FillHole

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 976 · function

```
void base::IntrusiveHeap::FillHole(size_type hole_pos,U element)
```

AST · строки 976–987

```
980 Вызывает DCHECK_LE(hole_pos, size())
981 Если (hole_pos == size())
982   Вызывает impl_.heap_.push_back(std::move_if_noexcept(element))
983 Иначе
984   Записывает в impl_.heap_[hole_pos] значение std::move_if_noexcept(element)
986 Вызывает SetHeapHandle(hole_pos)
```

<a id="sym-1988467"></a>

## base::IntrusiveHeap::MoveHole

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 990 · function

```
void base::IntrusiveHeap::MoveHole(size_type new_hole_pos,size_type old_hole_pos)
```

AST · строки 990–1006

```
995 Вызывает DCHECK_NE(new_hole_pos, old_hole_pos)
996 Вызывает DCHECK_LT(new_hole_pos, size())
997 Вызывает DCHECK_LE(old_hole_pos, size())
999 Если (old_hole_pos == size())
1000   Вызывает impl_.heap_.push_back(std::move_if_noexcept(impl_.heap_[new_hole_pos]))
1001 Иначе
1002   Записывает в impl_.heap_[old_hole_pos] значение std::move_if_noexcept(impl_.heap_[new_hole_pos])
1005 Вызывает SetHeapHandle(old_hole_pos)
```

<a id="sym-1988468"></a>

## base::IntrusiveHeap::MoveHoleUpAndFill

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 1011 · function

```
IntrusiveHeap<T,Compare,HeapHandleAccessor>::size_type base::IntrusiveHeap::MoveHoleUpAndFill(size_type hole_pos,U element)
```

AST · строки 1011–1031

```
1016 Вызывает DCHECK_LE(hole_pos, size())
1019 Цикл с условием — while (hole_pos != 0)
1021   Объявляет — size_type parent = intrusive_heap::ParentIndex(hole_pos);
1022   Если (!Less(parent, element))
1023     Выходит из ближайшего цикла или switch — break;
1025   Вызывает MoveHole(parent, hole_pos)
1026   Записывает в hole_pos значение parent
1029 Вызывает FillHole(hole_pos, std::move_if_noexcept(element))
1030 Возвращает hole_pos
```

<a id="sym-1988469"></a>

## base::IntrusiveHeap::MoveHoleDownAndFill

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 1036 · function

```
IntrusiveHeap<T,Compare,HeapHandleAccessor>::size_type base::IntrusiveHeap::MoveHoleDownAndFill(size_type hole_pos,U element)
```

AST · строки 1036–1077

```
1039 Вызывает DCHECK_LT(hole_pos, size())
1043 Объявляет — const size_type n = size() - (FillElementType::kIsLeafElement ? 1 : 0);
1045 Вызывает DCHECK_LT(hole_pos, n)
1046 Вызывает DCHECK(!GetHeapHandle(hole_pos).IsValid())
1048 Цикл с условием — while (true)
1050   Объявляет — size_type left = intrusive_heap::LeftIndex(hole_pos);
1051   Если (left >= n)
1052     Выходит из ближайшего цикла или switch — break;
1053   Объявляет — size_type right = left + 1;
1056   Объявляет — size_type largest = left;
1057   Если (right < n && Less(left, right))
1058     Записывает в largest значение right
1062   Если (!FillElementType::kIsLeafElement && !Less(element, largest))
1063     Выходит из ближайшего цикла или switch — break;
1065   Вызывает MoveHole(largest, hole_pos)
1066   Записывает в hole_pos значение largest
1069 Если (FillElementType::kIsLeafElement)
1072   Записывает в hole_pos значение MoveHoleUpAndFill(hole_pos, std::move_if_noexcept(element))
1073 Иначе
1074   Вызывает FillHole(hole_pos, std::move_if_noexcept(element))
1076 Возвращает hole_pos
```

<a id="sym-1988470"></a>

## base::IntrusiveHeap::InsertImpl

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 1082 · function

```
IntrusiveHeap<T,Compare,HeapHandleAccessor>::const_iterator base::IntrusiveHeap::InsertImpl(U element)
```

AST · строки 1082–1088

```
1086 Объявляет — size_type i = MoveHoleUpAndFill(size(), std::move_if_noexcept(element));
1087 Возвращает cbegin() + static_cast<difference_type>(i)
```

<a id="sym-1988471"></a>

## base::IntrusiveHeap::ReplaceImpl

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 1093 · function

```
IntrusiveHeap<T,Compare,HeapHandleAccessor>::const_iterator base::IntrusiveHeap::ReplaceImpl(size_type pos,U element)
```

AST · строки 1093–1105

```
1097 Вызывает MakeHole(pos)
1098 Объявляет — size_type i = 0;
1099 Если (!Less(element, pos))
1100   Записывает в i значение MoveHoleUpAndFill(pos, std::move_if_noexcept(element))
1101 Иначе
1102   Записывает в i значение MoveHoleDownAndFill<WithElement>(pos, std::move_if_noexcept(element))
1104 Возвращает cbegin() + static_cast<difference_type>(i)
```

<a id="sym-1988472"></a>

## base::IntrusiveHeap::ReplaceTopImpl

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 1110 · function

```
IntrusiveHeap<T,Compare,HeapHandleAccessor>::const_iterator base::IntrusiveHeap::ReplaceTopImpl(U element)
```

AST · строки 1110–1115

```
1111 Вызывает MakeHole(0u)
1112 Объявляет — size_type i = MoveHoleDownAndFill<WithElement>(0u, std::move_if_noexcept(element));
1114 Возвращает cbegin() + static_cast<difference_type>(i)
```

<a id="sym-1988473"></a>

## base::WithHeapHandle::WithHeapHandle

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 1122 · function

```
base::WithHeapHandle::WithHeapHandle(Args &&...args)
```

AST · строки 1122–1123

```
1123 Инициализирует — : value_(std::forward<Args>(args)...)
1123 Пустое тело функции.
```

<a id="sym-1988474"></a>

## base::WithHeapHandle::swap

Source/ThirdParty/WebRTC/5414/Include/base/containers/intrusive_heap.h, строка 1126 · function

```
void base::WithHeapHandle::swap(WithHeapHandle & other)
```

AST · строки 1126–1129

```
1127 Вызывает InternalHeapHandleStorage::swap(other)
1128 Вызывает std::swap(value_, other.value_)
```

<a id="sym-1988475"></a>

## base::internal::LinkNodeBase::RemoveFromList

Source/ThirdParty/WebRTC/5414/Include/base/containers/linked_list.h, строка 90 · prototype

```
void base::internal::LinkNodeBase::RemoveFromList()
```

Реализация для этой записи пока не установлена.

<a id="sym-1988476"></a>

## base::internal::LinkNodeBase::LinkNodeBase

Source/ThirdParty/WebRTC/5414/Include/base/containers/linked_list.h, строка 93 · prototype

```
base::internal::LinkNodeBase::LinkNodeBase()
```

Вхождение вызова · строки 93–93

```
93 В теле другой функции вызывается LinkNodeBase(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1988477"></a>

## base::internal::LinkNodeBase::LinkNodeBase

Source/ThirdParty/WebRTC/5414/Include/base/containers/linked_list.h, строка 94 · prototype

```
base::internal::LinkNodeBase::LinkNodeBase(LinkNodeBase * previous,LinkNodeBase * next)
```

Вхождение вызова · строки 94–94

```
94 В теле другой функции вызывается LinkNodeBase(LinkNodeBase* previous, LinkNodeBase* next). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1988478"></a>

## base::internal::LinkNodeBase::LinkNodeBase

Source/ThirdParty/WebRTC/5414/Include/base/containers/linked_list.h, строка 95 · prototype

```
base::internal::LinkNodeBase::LinkNodeBase(LinkNodeBase && rhs)
```

Вхождение вызова · строки 95–95

```
95 В теле другой функции вызывается LinkNodeBase(LinkNodeBase&& rhs). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1988479"></a>

## base::internal::LinkNodeBase::LinkNodeBase

Source/ThirdParty/WebRTC/5414/Include/base/containers/linked_list.h, строка 96 · prototype

```
base::internal::LinkNodeBase::LinkNodeBase(const LinkNodeBase &)
```

Явное объявление · строки 96–96

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1988480"></a>

## base::internal::LinkNodeBase::~LinkNodeBase

Source/ThirdParty/WebRTC/5414/Include/base/containers/linked_list.h, строка 97 · prototype

```
base::internal::LinkNodeBase::~LinkNodeBase()
```

Явное объявление · строки 97–97

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1988481"></a>

## base::internal::LinkNodeBase::operator =

Source/ThirdParty/WebRTC/5414/Include/base/containers/linked_list.h, строка 99 · prototype

```
LinkNodeBase & base::internal::LinkNodeBase::operator =(const LinkNodeBase &)
```

Явное объявление · строки 99–99

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1988482"></a>

## base::internal::LinkNodeBase::InsertBeforeBase

Source/ThirdParty/WebRTC/5414/Include/base/containers/linked_list.h, строка 104 · prototype

```
void base::internal::LinkNodeBase::InsertBeforeBase(LinkNodeBase * e)
```

Комментарий исходника

```
Calling these with |e| as a different LinkNode type as |this| is
unsafe. These are protected and only called from LinkNode<T> to
ensure safety.
```

<a id="sym-1988483"></a>

## base::internal::LinkNodeBase::InsertAfterBase

Source/ThirdParty/WebRTC/5414/Include/base/containers/linked_list.h, строка 105 · prototype

```
void base::internal::LinkNodeBase::InsertAfterBase(LinkNodeBase * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1988484"></a>

## base::internal::LinkNodeBase::previous_base

Source/ThirdParty/WebRTC/5414/Include/base/containers/linked_list.h, строка 107 · function

```
LinkNodeBase * base::internal::LinkNodeBase::previous_base() const
```

AST · строки 107–107

```
107 Возвращает previous_
```

<a id="sym-1988485"></a>

## base::internal::LinkNodeBase::next_base

Source/ThirdParty/WebRTC/5414/Include/base/containers/linked_list.h, строка 108 · function

```
LinkNodeBase * base::internal::LinkNodeBase::next_base() const
```

AST · строки 108–108

```
108 Возвращает next_
```

<a id="sym-1988486"></a>

## base::LinkNode::LinkNode

Source/ThirdParty/WebRTC/5414/Include/base/containers/linked_list.h, строка 123 · prototype

```
base::LinkNode::LinkNode()
```

Явное объявление · строки 123–123

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1988487"></a>

## base::LinkNode::LinkNode

Source/ThirdParty/WebRTC/5414/Include/base/containers/linked_list.h, строка 124 · function

```
base::LinkNode::LinkNode(LinkNode<T> * previous,LinkNode<T> * next)
```

AST · строки 124–125

```
125 Инициализирует — : internal::LinkNodeBase(previous, next)
125 Пустое тело функции.
```

<a id="sym-1988488"></a>

## base::LinkNode::LinkNode

Source/ThirdParty/WebRTC/5414/Include/base/containers/linked_list.h, строка 127 · prototype

```
base::LinkNode::LinkNode(LinkNode<T> &&)
```

Явное объявление · строки 127–127

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1988489"></a>

## base::LinkNode::LinkNode

Source/ThirdParty/WebRTC/5414/Include/base/containers/linked_list.h, строка 129 · prototype

```
base::LinkNode::LinkNode(const LinkNode &)
```

Явное объявление · строки 129–129

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1988490"></a>

## base::LinkNode::operator =

Source/ThirdParty/WebRTC/5414/Include/base/containers/linked_list.h, строка 130 · prototype

```
LinkNode & base::LinkNode::operator =(const LinkNode &)
```

Явное объявление · строки 130–130

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1988491"></a>

## base::LinkNode::InsertBefore

Source/ThirdParty/WebRTC/5414/Include/base/containers/linked_list.h, строка 134 · function

```
void base::LinkNode::InsertBefore(LinkNode<T> * e)
```

Передаёт управление InsertBeforeBase с аргументами e. Сам вызов записан как отдельная инструкция.

AST · строки 134–134

```
134 Вызывает InsertBeforeBase(e)
```

<a id="sym-1988492"></a>

## base::LinkNode::InsertAfter

Source/ThirdParty/WebRTC/5414/Include/base/containers/linked_list.h, строка 138 · function

```
void base::LinkNode::InsertAfter(LinkNode<T> * e)
```

Передаёт управление InsertAfterBase с аргументами e. Сам вызов записан как отдельная инструкция.

AST · строки 138–138

```
138 Вызывает InsertAfterBase(e)
```

<a id="sym-1988493"></a>

## base::LinkNode::previous

Source/ThirdParty/WebRTC/5414/Include/base/containers/linked_list.h, строка 140 · function

```
LinkNode<T> * base::LinkNode::previous() const
```

AST · строки 140–142

```
141 Возвращает static_cast<LinkNode<T>*>(previous_base())
```

<a id="sym-1988494"></a>

## base::LinkNode::next

Source/ThirdParty/WebRTC/5414/Include/base/containers/linked_list.h, строка 144 · function

```
LinkNode<T> * base::LinkNode::next() const
```

AST · строки 144–144

```
144 Возвращает static_cast<LinkNode<T>*>(next_base())
```

<a id="sym-1988495"></a>

## base::LinkNode::value

Source/ThirdParty/WebRTC/5414/Include/base/containers/linked_list.h, строка 147 · function

```
const T * base::LinkNode::value() const
```

AST · строки 147–149

```
148 Возвращает static_cast<const T*>(this)
```

<a id="sym-1988496"></a>

## base::LinkNode::value

Source/ThirdParty/WebRTC/5414/Include/base/containers/linked_list.h, строка 151 · function

```
T * base::LinkNode::value()
```

AST · строки 151–153

```
152 Возвращает static_cast<T*>(this)
```

<a id="sym-1988497"></a>

## base::LinkedList::LinkedList

Source/ThirdParty/WebRTC/5414/Include/base/containers/linked_list.h, строка 162 · function

```
base::LinkedList::LinkedList()
```

AST · строки 162–162

```
162 Инициализирует — : root_(&root_, &root_)
162 Пустое тело функции.
```

<a id="sym-1988498"></a>

## base::LinkedList::LinkedList

Source/ThirdParty/WebRTC/5414/Include/base/containers/linked_list.h, строка 163 · prototype

```
base::LinkedList::LinkedList(const LinkedList &)
```

Явное объявление · строки 163–163

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1988499"></a>

## base::LinkedList::operator =

Source/ThirdParty/WebRTC/5414/Include/base/containers/linked_list.h, строка 164 · prototype

```
LinkedList & base::LinkedList::operator =(const LinkedList &)
```

Явное объявление · строки 164–164

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1988500"></a>

## base::LinkedList::Append

Source/ThirdParty/WebRTC/5414/Include/base/containers/linked_list.h, строка 167 · function

```
void base::LinkedList::Append(LinkNode<T> * e)
```

Передаёт управление e->InsertBefore с аргументами &root_. Сам вызов записан как отдельная инструкция.

AST · строки 167–169

```
168 Вызывает e->InsertBefore(&root_)
```

<a id="sym-1988501"></a>

## base::LinkedList::head

Source/ThirdParty/WebRTC/5414/Include/base/containers/linked_list.h, строка 171 · function

```
LinkNode<T> * base::LinkedList::head() const
```

Возвращает результат root_.next без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 171–173

```
172 Возвращает root_.next()
```

<a id="sym-1988502"></a>

## base::LinkedList::tail

Source/ThirdParty/WebRTC/5414/Include/base/containers/linked_list.h, строка 175 · function

```
LinkNode<T> * base::LinkedList::tail() const
```

Возвращает результат root_.previous без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 175–177

```
176 Возвращает root_.previous()
```

<a id="sym-1988503"></a>

## base::LinkedList::end

Source/ThirdParty/WebRTC/5414/Include/base/containers/linked_list.h, строка 179 · function

```
const LinkNode<T> * base::LinkedList::end() const
```

Применяет унарный оператор & к root_ и возвращает результат.

AST · строки 179–181

```
180 Возвращает &root_
```

<a id="sym-1988504"></a>

## base::LinkedList::empty

Source/ThirdParty/WebRTC/5414/Include/base/containers/linked_list.h, строка 183 · function

```
bool base::LinkedList::empty() const
```

AST · строки 183–183

```
183 Возвращает head() == end()
```

<a id="sym-1988505"></a>

## base::trace_event::internal::DoEstimateMemoryUsageForLruCache

Source/ThirdParty/WebRTC/5414/Include/base/containers/lru_cache.h, строка 36 · prototype

```
size_t base::trace_event::internal::DoEstimateMemoryUsageForLruCache(const LruCacheType &)
```

[Разбор связанной реализации](symbols-2000.md#sym-1999976)

<a id="sym-1988506"></a>

## base::internal::GetKeyFromKVPair::operator ()

Source/ThirdParty/WebRTC/5414/Include/base/containers/lru_cache.h, строка 44 · function

```
const T1 & base::internal::GetKeyFromKVPair::operator ()(const std::pair<T1,T2> & pair)
```

Границы Ctags · строки 44–46

```
45 Возвращает pair.first
```

<a id="sym-1988507"></a>

## base::internal::LRUCacheBase::LRUCacheBase

Source/ThirdParty/WebRTC/5414/Include/base/containers/lru_cache.h, строка 78 · function

```
base::internal::LRUCacheBase::LRUCacheBase(size_type max_size)
```

AST · строки 78–78

```
78 Инициализирует — : max_size_(max_size)
78 Пустое тело функции.
```

<a id="sym-1988508"></a>

## base::internal::LRUCacheBase::LRUCacheBase

Source/ThirdParty/WebRTC/5414/Include/base/containers/lru_cache.h, строка 80 · prototype

```
base::internal::LRUCacheBase::LRUCacheBase(const LRUCacheBase &)
```

Явное объявление · строки 80–80

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1988509"></a>

## base::internal::LRUCacheBase::operator =

Source/ThirdParty/WebRTC/5414/Include/base/containers/lru_cache.h, строка 81 · prototype

```
LRUCacheBase & base::internal::LRUCacheBase::operator =(const LRUCacheBase &)
```

Явное объявление · строки 81–81

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1988510"></a>

## base::internal::LRUCacheBase::~LRUCacheBase

Source/ThirdParty/WebRTC/5414/Include/base/containers/lru_cache.h, строка 83 · prototype

```
base::internal::LRUCacheBase::~LRUCacheBase()
```

Явное объявление · строки 83–83

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1988511"></a>

## base::internal::LRUCacheBase::max_size

Source/ThirdParty/WebRTC/5414/Include/base/containers/lru_cache.h, строка 85 · function

```
size_type base::internal::LRUCacheBase::max_size() const
```

AST · строки 85–85

```
85 Возвращает max_size_
```

<a id="sym-1988512"></a>

## base::internal::LRUCacheBase::Put

Source/ThirdParty/WebRTC/5414/Include/base/containers/lru_cache.h, строка 92 · function

```
iterator base::internal::LRUCacheBase::Put(value_type && value)
```

AST · строки 92–109

```
94 Объявляет — key_type key = GetKeyFromValue{}(value);
95 Объявляет — typename KeyIndex::iterator index_iter = index_.find(key);
96 Если (index_iter != index_.end())
99   Вызывает Erase(index_iter->second)
100 Иначе
100   Если (max_size_ != NO_AUTO_EVICT)
103     Вызывает ShrinkToSize(max_size_ - 1)
106 Вызывает ordering_.push_front(std::move(value))
107 Вызывает index_.emplace(std::move(key), ordering_.begin())
108 Возвращает ordering_.begin()
```

<a id="sym-1988513"></a>

## base::internal::LRUCacheBase::Put

Source/ThirdParty/WebRTC/5414/Include/base/containers/lru_cache.h, строка 119 · function

```
iterator base::internal::LRUCacheBase::Put(K && key,V && value)
```

AST · строки 119–121

```
120 Возвращает Put(value_type{std::forward<K>(key), std::forward<V>(value)})
```

<a id="sym-1988514"></a>

## base::internal::LRUCacheBase::Get

Source/ThirdParty/WebRTC/5414/Include/base/containers/lru_cache.h, строка 126 · function

```
iterator base::internal::LRUCacheBase::Get(const key_type & key)
```

AST · строки 126–135

```
127 Объявляет — typename KeyIndex::iterator index_iter = index_.find(key);
128 Если (index_iter == index_.end())
129   Возвращает end()
130 Объявляет — typename ValueList::iterator iter = index_iter->second;
133 Вызывает ordering_.splice(ordering_.begin(), ordering_, iter)
134 Возвращает ordering_.begin()
```

<a id="sym-1988515"></a>

## base::internal::LRUCacheBase::Peek

Source/ThirdParty/WebRTC/5414/Include/base/containers/lru_cache.h, строка 139 · function

```
iterator base::internal::LRUCacheBase::Peek(const key_type & key)
```

AST · строки 139–144

```
140 Объявляет — typename KeyIndex::const_iterator index_iter = index_.find(key);
141 Если (index_iter == index_.end())
142   Возвращает end()
143 Возвращает index_iter->second
```

<a id="sym-1988516"></a>

## base::internal::LRUCacheBase::Peek

Source/ThirdParty/WebRTC/5414/Include/base/containers/lru_cache.h, строка 146 · function

```
const_iterator base::internal::LRUCacheBase::Peek(const key_type & key) const
```

AST · строки 146–151

```
147 Объявляет — typename KeyIndex::const_iterator index_iter = index_.find(key);
148 Если (index_iter == index_.end())
149   Возвращает end()
150 Возвращает index_iter->second
```

<a id="sym-1988517"></a>

## base::internal::LRUCacheBase::Swap

Source/ThirdParty/WebRTC/5414/Include/base/containers/lru_cache.h, строка 154 · function

```
void base::internal::LRUCacheBase::Swap(LRUCacheBase & other)
```

AST · строки 154–158

```
155 Вызывает ordering_.swap(other.ordering_)
156 Вызывает index_.swap(other.index_)
157 Вызывает std::swap(max_size_, other.max_size_)
```

<a id="sym-1988518"></a>

## base::internal::LRUCacheBase::Erase

Source/ThirdParty/WebRTC/5414/Include/base/containers/lru_cache.h, строка 162 · function

```
iterator base::internal::LRUCacheBase::Erase(iterator pos)
```

AST · строки 162–165

```
163 Вызывает index_.erase(GetKeyFromValue()(*pos))
164 Возвращает ordering_.erase(pos)
```

<a id="sym-1988519"></a>

## base::internal::LRUCacheBase::Erase

Source/ThirdParty/WebRTC/5414/Include/base/containers/lru_cache.h, строка 169 · function

```
reverse_iterator base::internal::LRUCacheBase::Erase(reverse_iterator pos)
```

AST · строки 169–174

```
173 Возвращает reverse_iterator(Erase((++pos).base()))
```

<a id="sym-1988520"></a>

## base::internal::LRUCacheBase::ShrinkToSize

Source/ThirdParty/WebRTC/5414/Include/base/containers/lru_cache.h, строка 178 · function

```
void base::internal::LRUCacheBase::ShrinkToSize(size_type new_size)
```

AST · строки 178–181

```
179 Цикл — for (size_type i = size(); i > new_size; i--)
180   Вызывает Erase(rbegin())
```

<a id="sym-1988521"></a>

## base::internal::LRUCacheBase::Clear

Source/ThirdParty/WebRTC/5414/Include/base/containers/lru_cache.h, строка 184 · function

```
void base::internal::LRUCacheBase::Clear()
```

AST · строки 184–187

```
185 Вызывает index_.clear()
186 Вызывает ordering_.clear()
```

<a id="sym-1988522"></a>

## base::internal::LRUCacheBase::size

Source/ThirdParty/WebRTC/5414/Include/base/containers/lru_cache.h, строка 190 · function

```
size_type base::internal::LRUCacheBase::size() const
```

AST · строки 190–195

```
193 Вызывает DCHECK(index_.size() == ordering_.size())
194 Возвращает index_.size()
```

<a id="sym-1988523"></a>

## base::internal::LRUCacheBase::begin

Source/ThirdParty/WebRTC/5414/Include/base/containers/lru_cache.h, строка 203 · function

```
iterator base::internal::LRUCacheBase::begin()
```

Возвращает результат ordering_.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 203–203

```
203 Возвращает ordering_.begin()
```

<a id="sym-1988524"></a>

## base::internal::LRUCacheBase::begin

Source/ThirdParty/WebRTC/5414/Include/base/containers/lru_cache.h, строка 204 · function

```
const_iterator base::internal::LRUCacheBase::begin() const
```

Возвращает результат ordering_.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 204–204

```
204 Возвращает ordering_.begin()
```

<a id="sym-1988525"></a>

## base::internal::LRUCacheBase::end

Source/ThirdParty/WebRTC/5414/Include/base/containers/lru_cache.h, строка 205 · function

```
iterator base::internal::LRUCacheBase::end()
```

Возвращает результат ordering_.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 205–205

```
205 Возвращает ordering_.end()
```

<a id="sym-1988526"></a>

## base::internal::LRUCacheBase::end

Source/ThirdParty/WebRTC/5414/Include/base/containers/lru_cache.h, строка 206 · function

```
const_iterator base::internal::LRUCacheBase::end() const
```

Возвращает результат ordering_.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 206–206

```
206 Возвращает ordering_.end()
```

<a id="sym-1988527"></a>

## base::internal::LRUCacheBase::rbegin

Source/ThirdParty/WebRTC/5414/Include/base/containers/lru_cache.h, строка 208 · function

```
reverse_iterator base::internal::LRUCacheBase::rbegin()
```

Возвращает результат ordering_.rbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 208–208

```
208 Возвращает ordering_.rbegin()
```

<a id="sym-1988528"></a>

## base::internal::LRUCacheBase::rbegin

Source/ThirdParty/WebRTC/5414/Include/base/containers/lru_cache.h, строка 209 · function

```
const_reverse_iterator base::internal::LRUCacheBase::rbegin() const
```

Возвращает результат ordering_.rbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 209–209

```
209 Возвращает ordering_.rbegin()
```

<a id="sym-1988529"></a>

## base::internal::LRUCacheBase::rend

Source/ThirdParty/WebRTC/5414/Include/base/containers/lru_cache.h, строка 210 · function

```
reverse_iterator base::internal::LRUCacheBase::rend()
```

Возвращает результат ordering_.rend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 210–210

```
210 Возвращает ordering_.rend()
```

<a id="sym-1988530"></a>

## base::internal::LRUCacheBase::rend

Source/ThirdParty/WebRTC/5414/Include/base/containers/lru_cache.h, строка 211 · function

```
const_reverse_iterator base::internal::LRUCacheBase::rend() const
```

Возвращает результат ordering_.rend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 211–211

```
211 Возвращает ordering_.rend()
```

<a id="sym-1988531"></a>

## base::internal::LRUCacheBase::empty

Source/ThirdParty/WebRTC/5414/Include/base/containers/lru_cache.h, строка 213 · function

```
bool base::internal::LRUCacheBase::empty() const
```

Возвращает результат ordering_.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 213–213

```
213 Возвращает ordering_.empty()
```

<a id="sym-1988532"></a>

## base::RingBuffer::RingBuffer

Source/ThirdParty/WebRTC/5414/Include/base/containers/ring_buffer.h, строка 26 · function

```
base::RingBuffer::RingBuffer()
```

AST · строки 26–26

```
26 Инициализирует — : current_index_(0)
26 Пустое тело функции.
```

<a id="sym-1988533"></a>

## base::RingBuffer::RingBuffer

Source/ThirdParty/WebRTC/5414/Include/base/containers/ring_buffer.h, строка 27 · prototype

```
base::RingBuffer::RingBuffer(const RingBuffer &)
```

Явное объявление · строки 27–27

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1988534"></a>

## base::RingBuffer::operator =

Source/ThirdParty/WebRTC/5414/Include/base/containers/ring_buffer.h, строка 28 · prototype

```
RingBuffer & base::RingBuffer::operator =(const RingBuffer &)
```

Явное объявление · строки 28–28

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1988535"></a>

## base::RingBuffer::BufferSize

Source/ThirdParty/WebRTC/5414/Include/base/containers/ring_buffer.h, строка 30 · function

```
size_t base::RingBuffer::BufferSize() const
```

AST · строки 30–30

```
30 Возвращает kSize
```

<a id="sym-1988536"></a>

## base::RingBuffer::CurrentIndex

Source/ThirdParty/WebRTC/5414/Include/base/containers/ring_buffer.h, строка 32 · function

```
size_t base::RingBuffer::CurrentIndex() const
```

AST · строки 32–32

```
32 Возвращает current_index_
```

<a id="sym-1988537"></a>

## base::RingBuffer::IsFilledIndex

Source/ThirdParty/WebRTC/5414/Include/base/containers/ring_buffer.h, строка 35 · function

```
bool base::RingBuffer::IsFilledIndex(size_t n) const
```

AST · строки 35–37

```
36 Возвращает IsFilledIndexByBufferIndex(BufferIndex(n))
```

<a id="sym-1988538"></a>

## base::RingBuffer::ReadBuffer

Source/ThirdParty/WebRTC/5414/Include/base/containers/ring_buffer.h, строка 43 · function

```
const T & base::RingBuffer::ReadBuffer(size_t n) const
```

Границы Ctags · строки 43–47

```
44 Объявляет — const size_t buffer_index = BufferIndex(n);
45 Вызывает CHECK(IsFilledIndexByBufferIndex(buffer_index))
46 Возвращает buffer_[buffer_index]
```

<a id="sym-1988539"></a>

## base::RingBuffer::MutableReadBuffer

Source/ThirdParty/WebRTC/5414/Include/base/containers/ring_buffer.h, строка 49 · function

```
T * base::RingBuffer::MutableReadBuffer(size_t n)
```

AST · строки 49–53

```
50 Объявляет — const size_t buffer_index = BufferIndex(n);
51 Вызывает CHECK(IsFilledIndexByBufferIndex(buffer_index))
52 Возвращает &buffer_[buffer_index]
```

<a id="sym-1988540"></a>

## base::RingBuffer::SaveToBuffer

Source/ThirdParty/WebRTC/5414/Include/base/containers/ring_buffer.h, строка 55 · function

```
void base::RingBuffer::SaveToBuffer(const T & value)
```

AST · строки 55–58

```
56 Записывает в buffer_[BufferIndex(0)] значение value
57 Операция — current_index_++
```

<a id="sym-1988541"></a>

## base::RingBuffer::Clear

Source/ThirdParty/WebRTC/5414/Include/base/containers/ring_buffer.h, строка 60 · function

```
void base::RingBuffer::Clear()
```

Выполняет присваивание current_index_ из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 60–60

```
60 Записывает в current_index_ значение 0
```

<a id="sym-1988542"></a>

## base::RingBuffer::Iterator::index

Source/ThirdParty/WebRTC/5414/Include/base/containers/ring_buffer.h, строка 65 · function

```
size_t base::RingBuffer::Iterator::index() const
```

AST · строки 65–65

```
65 Возвращает index_
```

<a id="sym-1988543"></a>

## base::RingBuffer::Iterator::operator ->

Source/ThirdParty/WebRTC/5414/Include/base/containers/ring_buffer.h, строка 67 · function

```
const T * base::RingBuffer::Iterator::operator ->() const
```

AST · строки 67–67

```
67 Возвращает &buffer_.ReadBuffer(index_)
```

<a id="sym-1988544"></a>

## base::RingBuffer::Iterator::operator *

Source/ThirdParty/WebRTC/5414/Include/base/containers/ring_buffer.h, строка 68 · function

```
const T * base::RingBuffer::Iterator::operator *() const
```

AST · строки 68–68

```
68 Возвращает &buffer_.ReadBuffer(index_)
```

<a id="sym-1988545"></a>

## base::RingBuffer::Iterator::operator ++

Source/ThirdParty/WebRTC/5414/Include/base/containers/ring_buffer.h, строка 70 · function

```
Iterator & base::RingBuffer::Iterator::operator ++()
```

Границы Ctags · строки 70–75

```
71 Операция — index_++
72 Если (index_ == kSize)
73   Записывает в out_of_range_ значение true
74 Возвращает *this
```

<a id="sym-1988546"></a>

## base::RingBuffer::Iterator::operator --

Source/ThirdParty/WebRTC/5414/Include/base/containers/ring_buffer.h, строка 77 · function

```
Iterator & base::RingBuffer::Iterator::operator --()
```

Границы Ctags · строки 77–82

```
78 Если (index_ == 0)
79   Записывает в out_of_range_ значение true
80 Операция — index_--
81 Возвращает *this
```

<a id="sym-1988547"></a>

## base::RingBuffer::Iterator::operator bool

Source/ThirdParty/WebRTC/5414/Include/base/containers/ring_buffer.h, строка 84 · function

```
base::RingBuffer::Iterator::operator bool() const
```

Границы Ctags · строки 84–86

```
85 Возвращает !out_of_range_ && buffer_.IsFilledIndex(index_)
```

<a id="sym-1988548"></a>

## base::RingBuffer::Iterator::Iterator

Source/ThirdParty/WebRTC/5414/Include/base/containers/ring_buffer.h, строка 89 · function

```
base::RingBuffer::Iterator::Iterator(const RingBuffer<T,kSize> & buffer,size_t index)
```

AST · строки 89–90

```
90 Инициализирует — : buffer_(buffer), index_(index), out_of_range_(false)
90 Пустое тело функции.
```

<a id="sym-1988549"></a>

## base::RingBuffer::Begin

Source/ThirdParty/WebRTC/5414/Include/base/containers/ring_buffer.h, строка 102 · function

```
Iterator base::RingBuffer::Begin() const
```

AST · строки 102–106

```
103 Если (current_index_ < kSize)
104   Возвращает Iterator(*this, kSize - current_index_)
105 Возвращает Iterator(*this, 0)
```

<a id="sym-1988550"></a>

## base::RingBuffer::End

Source/ThirdParty/WebRTC/5414/Include/base/containers/ring_buffer.h, строка 111 · function

```
Iterator base::RingBuffer::End() const
```

Возвращает результат Iterator с аргументами *this, kSize - 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 111–111

```
111 Возвращает Iterator(*this, kSize - 1)
```

<a id="sym-1988551"></a>

## base::RingBuffer::BufferIndex

Source/ThirdParty/WebRTC/5414/Include/base/containers/ring_buffer.h, строка 114 · function

```
size_t base::RingBuffer::BufferIndex(size_t n) const
```

AST · строки 114–116

```
115 Возвращает (current_index_ + n) % kSize
```

<a id="sym-1988552"></a>

## base::RingBuffer::IsFilledIndexByBufferIndex

Source/ThirdParty/WebRTC/5414/Include/base/containers/ring_buffer.h, строка 122 · function

```
bool base::RingBuffer::IsFilledIndexByBufferIndex(size_t buffer_index) const
```

Результат определяет оператор < для левого операнда buffer_index и правого операнда current_index_.

AST · строки 122–124

```
123 Возвращает buffer_index < current_index_
```

<a id="sym-1988553"></a>

## base::internal::small_map_default_init::operator ()

Source/ThirdParty/WebRTC/5414/Include/base/containers/small_map.h, строка 95 · function

```
void base::internal::small_map_default_init::operator ()(NormalMap * map) const
```

AST · строки 95–95

```
95 Операция — new (map) NormalMap()
```

<a id="sym-1988554"></a>

## base::internal::has_key_equal::test

Source/ThirdParty/WebRTC/5414/Include/base/containers/small_map.h, строка 107 · prototype

```
big base::internal::has_key_equal::test(typename U::key_equal *)
```

Комментарий исходника

```
Two functions, one accepts types that have a key_equal member, and one that
accepts anything. They each return a value of a different size, so we can
determine at compile-time which function would have been called.
```

<a id="sym-1988555"></a>

## base::internal::has_key_equal::test

Source/ThirdParty/WebRTC/5414/Include/base/containers/small_map.h, строка 108 · prototype

```
sml base::internal::has_key_equal::test(...)
```

Комментарий исходника

```
Two functions, one accepts types that have a key_equal member, and one that
accepts anything. They each return a value of a different size, so we can
determine at compile-time which function would have been called.
```

<a id="sym-1988556"></a>

## base::internal::select_equal_key::equal_key::operator ()

Source/ThirdParty/WebRTC/5414/Include/base/containers/small_map.h, строка 125 · function

```
bool base::internal::select_equal_key::equal_key::operator ()(const typename M::key_type & left,const typename M::key_type & right)
```

AST · строки 125–130

```
128 Объявляет — typename M::key_compare comp;
129 Возвращает !comp(left, right) && !comp(right, left)
```

<a id="sym-1988557"></a>

## base::small_map::small_map

Source/ThirdParty/WebRTC/5414/Include/base/containers/small_map.h, строка 161 · function

```
base::small_map::small_map()
```

AST · строки 161–161

```
161 Инициализирует — : size_(0), functor_(MapInit())
161 Пустое тело функции.
```

<a id="sym-1988558"></a>

## base::small_map::small_map

Source/ThirdParty/WebRTC/5414/Include/base/containers/small_map.h, строка 163 · function

```
base::small_map::small_map(const MapInit & functor)
```

AST · строки 163–163

```
163 Инициализирует — : size_(0), functor_(functor)
163 Пустое тело функции.
```

<a id="sym-1988559"></a>

## base::small_map::small_map

Source/ThirdParty/WebRTC/5414/Include/base/containers/small_map.h, строка 166 · function

```
base::small_map::small_map(const small_map & src)
```

Передаёт управление InitFrom с аргументами src. Сам вызов записан как отдельная инструкция.

AST · строки 166–169

```
168 Вызывает InitFrom(src)
```

<a id="sym-1988560"></a>

## base::small_map::operator =

Source/ThirdParty/WebRTC/5414/Include/base/containers/small_map.h, строка 171 · function

```
void base::small_map::operator =(const small_map & src)
```

AST · строки 171–180

```
172 Если (&src == this)
172   Завершает вызов без значения
178 Вызывает Destroy()
179 Вызывает InitFrom(src)
```

<a id="sym-1988561"></a>

## base::small_map::~small_map

Source/ThirdParty/WebRTC/5414/Include/base/containers/small_map.h, строка 182 · function

```
base::small_map::~small_map()
```

Передаёт управление Destroy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 182–182

```
182 Вызывает Destroy()
```

<a id="sym-1988562"></a>

## base::small_map::iterator::iterator

Source/ThirdParty/WebRTC/5414/Include/base/containers/small_map.h, строка 194 · function

```
base::small_map::iterator::iterator()
```

AST · строки 194–194

```
194 Инициализирует — : array_iter_(nullptr)
194 Пустое тело функции.
```

<a id="sym-1988563"></a>

## base::small_map::iterator::operator ++

Source/ThirdParty/WebRTC/5414/Include/base/containers/small_map.h, строка 196 · function

```
iterator & base::small_map::iterator::operator ++()
```

Границы Ctags · строки 196–203

```
197 Если (array_iter_ != nullptr)
198   Операция — ++array_iter_
199 Иначе
200   Операция — ++map_iter_
202 Возвращает *this
```

<a id="sym-1988564"></a>

## base::small_map::iterator::operator ++

Source/ThirdParty/WebRTC/5414/Include/base/containers/small_map.h, строка 205 · function

```
iterator base::small_map::iterator::operator ++(int)
```

AST · строки 205–209

```
206 Объявляет — iterator result(*this);
207 Операция — ++(*this)
208 Возвращает result
```

<a id="sym-1988565"></a>

## base::small_map::iterator::operator --

Source/ThirdParty/WebRTC/5414/Include/base/containers/small_map.h, строка 211 · function

```
iterator & base::small_map::iterator::operator --()
```

Границы Ctags · строки 211–218

```
212 Если (array_iter_ != nullptr)
213   Операция — --array_iter_
214 Иначе
215   Операция — --map_iter_
217 Возвращает *this
```

<a id="sym-1988566"></a>

## base::small_map::iterator::operator --

Source/ThirdParty/WebRTC/5414/Include/base/containers/small_map.h, строка 220 · function

```
iterator base::small_map::iterator::operator --(int)
```

AST · строки 220–224

```
221 Объявляет — iterator result(*this);
222 Операция — --(*this)
223 Возвращает result
```

<a id="sym-1988567"></a>

## base::small_map::iterator::operator ->

Source/ThirdParty/WebRTC/5414/Include/base/containers/small_map.h, строка 226 · function

```
value_type * base::small_map::iterator::operator ->() const
```

AST с фрагментами · строки 226–228

```
227 Возвращает array_iter_ ? array_iter_.get() : map_iter_.operator->()
```

<a id="sym-1988568"></a>

## base::small_map::iterator::operator *

Source/ThirdParty/WebRTC/5414/Include/base/containers/small_map.h, строка 230 · function

```
value_type & base::small_map::iterator::operator *() const
```

Границы Ctags · строки 230–232

```
231 Возвращает array_iter_ ? *array_iter_ : *map_iter_
```

<a id="sym-1988569"></a>

## base::small_map::iterator::operator ==

Source/ThirdParty/WebRTC/5414/Include/base/containers/small_map.h, строка 234 · function

```
bool base::small_map::iterator::operator ==(const iterator & other) const
```

AST · строки 234–240

```
235 Если (array_iter_ != nullptr)
236   Возвращает array_iter_ == other.array_iter_
237 Иначе
238   Возвращает other.array_iter_ == nullptr && map_iter_ == other.map_iter_
```

<a id="sym-1988570"></a>

## base::small_map::iterator::operator !=

Source/ThirdParty/WebRTC/5414/Include/base/containers/small_map.h, строка 242 · function

```
bool base::small_map::iterator::operator !=(const iterator & other) const
```

AST · строки 242–244

```
243 Возвращает !(*this == other)
```

<a id="sym-1988571"></a>

## base::small_map::iterator::iterator

Source/ThirdParty/WebRTC/5414/Include/base/containers/small_map.h, строка 249 · function

```
base::small_map::iterator::iterator(value_type * init)
```

AST · строки 249–249

```
249 Инициализирует — : array_iter_(init)
249 Пустое тело функции.
```

<a id="sym-1988572"></a>

## base::small_map::iterator::iterator

Source/ThirdParty/WebRTC/5414/Include/base/containers/small_map.h, строка 250 · function

```
base::small_map::iterator::iterator(const typename NormalMap::iterator & init)
```

AST · строки 250–251

```
251 Инициализирует — : array_iter_(nullptr), map_iter_(init)
251 Пустое тело функции.
```

<a id="sym-1988573"></a>

## base::small_map::const_iterator::const_iterator

Source/ThirdParty/WebRTC/5414/Include/base/containers/small_map.h, строка 266 · function

```
base::small_map::const_iterator::const_iterator()
```

AST · строки 266–266

```
266 Инициализирует — : array_iter_(nullptr)
266 Пустое тело функции.
```

<a id="sym-1988574"></a>

## base::small_map::const_iterator::const_iterator

Source/ThirdParty/WebRTC/5414/Include/base/containers/small_map.h, строка 270 · function

```
base::small_map::const_iterator::const_iterator(const iterator & other)
```

AST · строки 270–271

```
271 Инициализирует — : array_iter_(other.array_iter_), map_iter_(other.map_iter_)
271 Пустое тело функции.
```

<a id="sym-1988575"></a>

## base::small_map::const_iterator::operator ++

Source/ThirdParty/WebRTC/5414/Include/base/containers/small_map.h, строка 273 · function

```
const_iterator & base::small_map::const_iterator::operator ++()
```

Границы Ctags · строки 273–280

```
274 Если (array_iter_ != nullptr)
275   Операция — ++array_iter_
276 Иначе
277   Операция — ++map_iter_
279 Возвращает *this
```

<a id="sym-1988576"></a>

## base::small_map::const_iterator::operator ++

Source/ThirdParty/WebRTC/5414/Include/base/containers/small_map.h, строка 282 · function

```
const_iterator base::small_map::const_iterator::operator ++(int)
```

AST · строки 282–286

```
283 Объявляет — const_iterator result(*this);
284 Операция — ++(*this)
285 Возвращает result
```

<a id="sym-1988577"></a>

## base::small_map::const_iterator::operator --

Source/ThirdParty/WebRTC/5414/Include/base/containers/small_map.h, строка 288 · function

```
const_iterator & base::small_map::const_iterator::operator --()
```

Границы Ctags · строки 288–295

```
289 Если (array_iter_ != nullptr)
290   Операция — --array_iter_
291 Иначе
292   Операция — --map_iter_
294 Возвращает *this
```

<a id="sym-1988578"></a>

## base::small_map::const_iterator::operator --

Source/ThirdParty/WebRTC/5414/Include/base/containers/small_map.h, строка 297 · function

```
const_iterator base::small_map::const_iterator::operator --(int)
```

AST · строки 297–301

```
298 Объявляет — const_iterator result(*this);
299 Операция — --(*this)
300 Возвращает result
```

<a id="sym-1988579"></a>

## base::small_map::const_iterator::operator ->

Source/ThirdParty/WebRTC/5414/Include/base/containers/small_map.h, строка 303 · function

```
const value_type * base::small_map::const_iterator::operator ->() const
```

AST с фрагментами · строки 303–305

```
304 Возвращает array_iter_ ? array_iter_.get() : map_iter_.operator->()
```

<a id="sym-1988580"></a>

## base::small_map::const_iterator::operator *

Source/ThirdParty/WebRTC/5414/Include/base/containers/small_map.h, строка 307 · function

```
const value_type & base::small_map::const_iterator::operator *() const
```

Границы Ctags · строки 307–309

```
308 Возвращает array_iter_ ? *array_iter_ : *map_iter_
```

<a id="sym-1988581"></a>

## base::small_map::const_iterator::operator ==

Source/ThirdParty/WebRTC/5414/Include/base/containers/small_map.h, строка 311 · function

```
bool base::small_map::const_iterator::operator ==(const const_iterator & other) const
```

AST · строки 311–316

```
312 Если (array_iter_ != nullptr)
313   Возвращает array_iter_ == other.array_iter_
315 Возвращает other.array_iter_ == nullptr && map_iter_ == other.map_iter_
```

<a id="sym-1988582"></a>

## base::small_map::const_iterator::operator !=

Source/ThirdParty/WebRTC/5414/Include/base/containers/small_map.h, строка 318 · function

```
bool base::small_map::const_iterator::operator !=(const const_iterator & other) const
```

AST · строки 318–320

```
319 Возвращает !(*this == other)
```

<a id="sym-1988583"></a>

## base::small_map::const_iterator::const_iterator

Source/ThirdParty/WebRTC/5414/Include/base/containers/small_map.h, строка 324 · function

```
base::small_map::const_iterator::const_iterator(const value_type * init)
```

AST · строки 324–325

```
325 Инициализирует — : array_iter_(init)
325 Пустое тело функции.
```

<a id="sym-1988584"></a>

## base::small_map::const_iterator::const_iterator

Source/ThirdParty/WebRTC/5414/Include/base/containers/small_map.h, строка 326 · function

```
base::small_map::const_iterator::const_iterator(const typename NormalMap::const_iterator & init)
```

AST · строки 326–328

```
328 Инициализирует — : array_iter_(nullptr), map_iter_(init)
328 Пустое тело функции.
```

<a id="sym-1988585"></a>

## base::small_map::find

Source/ThirdParty/WebRTC/5414/Include/base/containers/small_map.h, строка 334 · function

```
iterator base::small_map::find(const key_type & key)
```

AST · строки 334–347

```
335 Объявляет — key_equal compare;
337 Если (UsingFullMap())
338   Возвращает iterator(map()->find(key))
341 Цикл — for (size_t i = 0; i < size_; ++i)
342   Если (compare(array_[i].first, key))
343     Возвращает iterator(array_ + i)
346 Возвращает iterator(array_ + size_)
```

<a id="sym-1988586"></a>

## base::small_map::find

Source/ThirdParty/WebRTC/5414/Include/base/containers/small_map.h, строка 349 · function

```
const_iterator base::small_map::find(const key_type & key) const
```

AST · строки 349–362

```
350 Объявляет — key_equal compare;
352 Если (UsingFullMap())
353   Возвращает const_iterator(map()->find(key))
356 Цикл — for (size_t i = 0; i < size_; ++i)
357   Если (compare(array_[i].first, key))
358     Возвращает const_iterator(array_ + i)
361 Возвращает const_iterator(array_ + size_)
```

<a id="sym-1988587"></a>

## base::small_map::operator []

Source/ThirdParty/WebRTC/5414/Include/base/containers/small_map.h, строка 365 · function

```
data_type & base::small_map::operator [](const key_type & key)
```

Границы Ctags · строки 365–388

```
366 Объявляет — key_equal compare;
368 Если (UsingFullMap())
369   Возвращает map_[key]
373 Цикл — for (size_t i = size_; i > 0; --i)
374   Объявляет — const size_t index = i - 1;
375   Если (compare(array_[index].first, key))
376     Возвращает array_[index].second
380 Если (size_ == kArraySize)
381   Вызывает ConvertToRealMap()
382   Возвращает map_[key]
385 Вызывает DCHECK(size_ < kArraySize)
386 Операция — new (&array_[size_]) value_type(key, data_type())
387 Возвращает array_[size_++].second
```

<a id="sym-1988588"></a>

## base::small_map::insert

Source/ThirdParty/WebRTC/5414/Include/base/containers/small_map.h, строка 391 · function

```
std::pair<iterator,bool> base::small_map::insert(const value_type & x)
```

AST · строки 391–414

```
392 Объявляет — key_equal compare;
394 Если (UsingFullMap())
395   Объявляет — std::pair<typename NormalMap::iterator, bool> ret = map_.insert(x);
396   Возвращает std::make_pair(iterator(ret.first), ret.second)
399 Цикл — for (size_t i = 0; i < size_; ++i)
400   Если (compare(array_[i].first, x.first))
401     Возвращает std::make_pair(iterator(array_ + i), false)
405 Если (size_ == kArraySize)
406   Вызывает ConvertToRealMap()
407   Объявляет — std::pair<typename NormalMap::iterator, bool> ret = map_.insert(x);
408   Возвращает std::make_pair(iterator(ret.first), ret.second)
411 Вызывает DCHECK(size_ < kArraySize)
412 Операция — new (&array_[size_]) value_type(x)
413 Возвращает std::make_pair(iterator(array_ + size_++), true)
```

<a id="sym-1988589"></a>

## base::small_map::insert

Source/ThirdParty/WebRTC/5414/Include/base/containers/small_map.h, строка 418 · function

```
void base::small_map::insert(InputIterator f,InputIterator l)
```

AST · строки 418–423

```
419 Цикл с условием — while (f != l)
420   Вызывает insert(*f)
421   Операция — ++f
```

<a id="sym-1988590"></a>

## base::small_map::emplace

Source/ThirdParty/WebRTC/5414/Include/base/containers/small_map.h, строка 427 · function

```
std::pair<iterator,bool> base::small_map::emplace(Args &&...args)
```

AST · строки 427–453

```
428 Объявляет — key_equal compare;
430 Если (UsingFullMap())
431   Объявляет — std::pair<typename NormalMap::iterator, bool> ret = map_.emplace(std::forward<Args>(args)...);
433   Возвращает std::make_pair(iterator(ret.first), ret.second)
436 Объявляет — value_type x(std::forward<Args>(args)...);
437 Цикл — for (size_t i = 0; i < size_; ++i)
438   Если (compare(array_[i].first, x.first))
439     Возвращает std::make_pair(iterator(array_ + i), false)
443 Если (size_ == kArraySize)
444   Вызывает ConvertToRealMap()
445   Объявляет — std::pair<typename NormalMap::iterator, bool> ret = map_.emplace(std::move(x));
447   Возвращает std::make_pair(iterator(ret.first), ret.second)
450 Вызывает DCHECK(size_ < kArraySize)
451 Операция — new (&array_[size_]) value_type(std::move(x))
452 Возвращает std::make_pair(iterator(array_ + size_++), true)
```

<a id="sym-1988591"></a>

## base::small_map::begin

Source/ThirdParty/WebRTC/5414/Include/base/containers/small_map.h, строка 455 · function

```
iterator base::small_map::begin()
```

AST · строки 455–457

```
456 Возвращает UsingFullMap() ? iterator(map_.begin()) : iterator(array_)
```

<a id="sym-1988592"></a>

## base::small_map::begin

Source/ThirdParty/WebRTC/5414/Include/base/containers/small_map.h, строка 459 · function

```
const_iterator base::small_map::begin() const
```

AST · строки 459–462

```
460 Возвращает UsingFullMap() ? const_iterator(map_.begin()) : const_iterator(array_)
```

<a id="sym-1988593"></a>

## base::small_map::end

Source/ThirdParty/WebRTC/5414/Include/base/containers/small_map.h, строка 464 · function

```
iterator base::small_map::end()
```

AST · строки 464–466

```
465 Возвращает UsingFullMap() ? iterator(map_.end()) : iterator(array_ + size_)
```

<a id="sym-1988594"></a>

## base::small_map::end

Source/ThirdParty/WebRTC/5414/Include/base/containers/small_map.h, строка 468 · function

```
const_iterator base::small_map::end() const
```

AST · строки 468–471

```
469 Возвращает UsingFullMap() ? const_iterator(map_.end()) : const_iterator(array_ + size_)
```

<a id="sym-1988595"></a>

## base::small_map::clear

Source/ThirdParty/WebRTC/5414/Include/base/containers/small_map.h, строка 473 · function

```
void base::small_map::clear()
```

AST · строки 473–482

```
474 Если (UsingFullMap())
475   Вызывает map_.~NormalMap()
476 Иначе
477   Цикл — for (size_t i = 0; i < size_; ++i)
478     Вызывает array_[i].~value_type()
481 Записывает в size_ значение 0
```

<a id="sym-1988596"></a>

## base::small_map::erase

Source/ThirdParty/WebRTC/5414/Include/base/containers/small_map.h, строка 485 · function

```
iterator base::small_map::erase(const iterator & position)
```

AST · строки 485–502

```
486 Если (UsingFullMap())
487   Возвращает iterator(map_.erase(position.map_iter_))
490 Объявляет — size_t i = static_cast<size_t>(position.array_iter_ - array_);
493 Вызывает CHECK_LE(i, size_)
494 Вызывает array_[i].~value_type()
495 Операция — --size_
496 Если (i != size_)
497   Операция — new (&array_[i]) value_type(std::move(array_[size_]))
498   Вызывает array_[size_].~value_type()
499   Возвращает iterator(array_ + i)
501 Возвращает end()
```

<a id="sym-1988597"></a>

## base::small_map::erase

Source/ThirdParty/WebRTC/5414/Include/base/containers/small_map.h, строка 504 · function

```
size_t base::small_map::erase(const key_type & key)
```

AST · строки 504–511

```
505 Объявляет — iterator iter = find(key);
506 Если (iter == end())
507   Возвращает 0
509 Вызывает erase(iter)
510 Возвращает 1
```

<a id="sym-1988598"></a>

## base::small_map::count

Source/ThirdParty/WebRTC/5414/Include/base/containers/small_map.h, строка 513 · function

```
size_t base::small_map::count(const key_type & key) const
```

AST · строки 513–515

```
514 Возвращает (find(key) == end()) ? 0 : 1
```

<a id="sym-1988599"></a>

## base::small_map::size

Source/ThirdParty/WebRTC/5414/Include/base/containers/small_map.h, строка 517 · function

```
size_t base::small_map::size() const
```

AST · строки 517–517

```
517 Возвращает UsingFullMap() ? map_.size() : size_
```

<a id="sym-1988600"></a>

## base::small_map::empty

Source/ThirdParty/WebRTC/5414/Include/base/containers/small_map.h, строка 519 · function

```
bool base::small_map::empty() const
```

AST · строки 519–519

```
519 Возвращает UsingFullMap() ? map_.empty() : size_ == 0
```

<a id="sym-1988601"></a>

## base::small_map::UsingFullMap

Source/ThirdParty/WebRTC/5414/Include/base/containers/small_map.h, строка 523 · function

```
bool base::small_map::UsingFullMap() const
```

Результат определяет оператор == для левого операнда size_ и правого операнда kUsingFullMapSentinel.

AST · строки 523–523

```
523 Возвращает size_ == kUsingFullMapSentinel
```

<a id="sym-1988602"></a>

## base::small_map::map

Source/ThirdParty/WebRTC/5414/Include/base/containers/small_map.h, строка 525 · function

```
NormalMap * base::small_map::map()
```

AST · строки 525–528

```
526 Вызывает CHECK(UsingFullMap())
527 Возвращает &map_
```

<a id="sym-1988603"></a>

## base::small_map::map

Source/ThirdParty/WebRTC/5414/Include/base/containers/small_map.h, строка 530 · function

```
const NormalMap * base::small_map::map() const
```

AST · строки 530–533

```
531 Вызывает CHECK(UsingFullMap())
532 Возвращает &map_
```

<a id="sym-1988604"></a>

## base::small_map::ConvertToRealMap

Source/ThirdParty/WebRTC/5414/Include/base/containers/small_map.h, строка 551 · function

```
void base::small_map::ConvertToRealMap()
```

AST · строки 551–576

```
555 Объявляет — union Storage { Storage() {} ~Storage() {} value_type array[kArraySize]; } temp;
562 Цикл — for (size_t i = 0; i < kArraySize; ++i)
563   Операция — new (&temp.array[i]) value_type(std::move(array_[i]))
564   Вызывает array_[i].~value_type()
568 Записывает в size_ значение kUsingFullMapSentinel
569 Вызывает functor_(&map_)
572 Цикл — for (size_t i = 0; i < kArraySize; ++i)
573   Вызывает map_.insert(std::move(temp.array[i]))
574   Вызывает temp.array[i].~value_type()
```

<a id="sym-1988605"></a>

## base::small_map::ConvertToRealMap::Storage::Storage

Source/ThirdParty/WebRTC/5414/Include/base/containers/small_map.h, строка 556 · function

```
base::small_map::ConvertToRealMap::Storage::Storage()
```

AST · строки 556–556

```
556 Пустое тело функции.
```

<a id="sym-1988606"></a>

## base::small_map::ConvertToRealMap::Storage::~Storage

Source/ThirdParty/WebRTC/5414/Include/base/containers/small_map.h, строка 557 · function

```
base::small_map::ConvertToRealMap::Storage::~Storage()
```

AST · строки 557–557

```
557 Пустое тело функции.
```

<a id="sym-1988607"></a>

## base::small_map::InitFrom

Source/ThirdParty/WebRTC/5414/Include/base/containers/small_map.h, строка 579 · function

```
void base::small_map::InitFrom(const small_map & src)
```

AST · строки 579–590

```
580 Записывает в functor_ значение src.functor_
581 Записывает в size_ значение src.size_
582 Если (src.UsingFullMap())
583   Вызывает functor_(&map_)
584   Записывает в map_ значение src.map_
585 Иначе
586   Цикл — for (size_t i = 0; i < size_; ++i)
587     Операция — new (&array_[i]) value_type(src.array_[i])
```

<a id="sym-1988608"></a>

## base::small_map::Destroy

Source/ThirdParty/WebRTC/5414/Include/base/containers/small_map.h, строка 592 · function

```
void base::small_map::Destroy()
```

AST · строки 592–600

```
593 Если (UsingFullMap())
594   Вызывает map_.~NormalMap()
595 Иначе
596   Цикл — for (size_t i = 0; i < size_; ++i)
597     Вызывает array_[i].~value_type()
```

<a id="sym-1988609"></a>

## base::internal::ExtentStorage::ExtentStorage

Source/ThirdParty/WebRTC/5414/Include/base/containers/span.h, строка 128 · function

```
base::internal::ExtentStorage::ExtentStorage(size_t size)
```

AST · строки 128–128

```
128 Пустое тело функции.
```

<a id="sym-1988610"></a>

## base::internal::ExtentStorage::size

Source/ThirdParty/WebRTC/5414/Include/base/containers/span.h, строка 129 · function

```
size_t base::internal::ExtentStorage::size() const
```

AST · строки 129–129

```
129 Возвращает Extent
```

<a id="sym-1988611"></a>

## base::internal::ExtentStorage::ExtentStorage

Source/ThirdParty/WebRTC/5414/Include/base/containers/span.h, строка 136 · function

```
base::internal::ExtentStorage::ExtentStorage(size_t size)
```

AST · строки 136–136

```
136 Инициализирует — : size_(size)
136 Пустое тело функции.
```

<a id="sym-1988612"></a>

## base::internal::ExtentStorage::size

Source/ThirdParty/WebRTC/5414/Include/base/containers/span.h, строка 137 · function

```
size_t base::internal::ExtentStorage::size() const
```

AST · строки 137–137

```
137 Возвращает size_
```

<a id="sym-1988613"></a>

## base::internal::must_not_be_dynamic_extent

Source/ThirdParty/WebRTC/5414/Include/base/containers/span.h, строка 146 · function

```
size_t base::internal::must_not_be_dynamic_extent()
```

AST · строки 146–151

```
147 Операция — static_assert( kExtent != dynamic_extent, "EXTENT should only be used for containers with a static extent.");
150 Возвращает kExtent
```

<a id="sym-1988614"></a>

## base::span::span

Source/ThirdParty/WebRTC/5414/Include/base/containers/span.h, строка 253 · function

```
base::span::span()
```

AST · строки 253–255

```
253 Инициализирует — : ExtentStorage(0), data_(nullptr)
254 Операция — static_assert(Extent == dynamic_extent || Extent == 0, "Invalid Extent");
```

<a id="sym-1988615"></a>

## base::span::span

Source/ThirdParty/WebRTC/5414/Include/base/containers/span.h, строка 259 · function

```
base::span::span(It first,size_t count)
```

AST · строки 259–282

```
260 Инициализирует — : ExtentStorage(count), // The use of to_address() here is to handle the case where the iterator // `first` is pointing to the container's `end()`. In that case we can
        // not use the address returned from the iterator, or dereference it
        // through the iterator's `operator*`, but we can store it. We must assume // in this case that `count` is 0, since the iterator does not point to // valid data. Future hardening of iterators may disallow pulling the // address from `end()`, as demonstrated by asserts() in libstdc++: // https://gcc.gnu.org/bugzilla/show_bug.cgi?id=93960. // // The span API dictates that the `data()` is accessible when size is 0, // since the pointer may be valid, so we cannot prevent storing and // giving out an invalid pointer here without breaking API compatibility // and our unit tests. Thus protecting against this can likely only be // successful from inside iterators themselves, where the context about // the pointer is known. // // We can not protect here generally against an invalid iterator/count // being passed in, since we have no context to determine if the // iterator or count are valid. data_(base::to_address(first))
281 Вызывает CHECK(Extent == dynamic_extent || Extent == count)
```

<a id="sym-1988616"></a>

## base::span::span

Source/ThirdParty/WebRTC/5414/Include/base/containers/span.h, строка 289 · function

```
base::span::span(It begin,End end)
```

AST · строки 289–295

```
292 Инициализирует — : span(begin, static_cast<size_t>(end - begin))
294 Вызывает CHECK(begin <= end)
```

<a id="sym-1988617"></a>

## base::span::span

Source/ThirdParty/WebRTC/5414/Include/base/containers/span.h, строка 300 · function

```
base::span::span(T (& array)[N])
```

AST · строки 300–300

```
300 Инициализирует — : span(std::data(array), N)
300 Пустое тело функции.
```

<a id="sym-1988618"></a>

## base::span::span

Source/ThirdParty/WebRTC/5414/Include/base/containers/span.h, строка 307 · function

```
base::span::span(std::array<U,N> & array)
```

AST · строки 307–308

```
308 Инициализирует — : span(std::data(array), N)
308 Пустое тело функции.
```

<a id="sym-1988619"></a>

## base::span::span

Source/ThirdParty/WebRTC/5414/Include/base/containers/span.h, строка 314 · function

```
base::span::span(const std::array<U,N> & array)
```

AST · строки 314–315

```
315 Инициализирует — : span(std::data(array), N)
315 Пустое тело функции.
```

<a id="sym-1988620"></a>

## base::span::span

Source/ThirdParty/WebRTC/5414/Include/base/containers/span.h, строка 325 · function

```
base::span::span(Container & container)
```

AST · строки 325–326

```
326 Инициализирует — : span(std::data(container), std::size(container))
326 Пустое тело функции.
```

<a id="sym-1988621"></a>

## base::span::span

Source/ThirdParty/WebRTC/5414/Include/base/containers/span.h, строка 334 · function

```
base::span::span(const Container & container)
```

AST · строки 334–335

```
335 Инициализирует — : span(std::data(container), std::size(container))
335 Пустое тело функции.
```

<a id="sym-1988622"></a>

## base::span::span

Source/ThirdParty/WebRTC/5414/Include/base/containers/span.h, строка 337 · prototype

```
base::span::span(const span & other)
```

Явное объявление · строки 337–337

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1988623"></a>

## base::span::span

Source/ThirdParty/WebRTC/5414/Include/base/containers/span.h, строка 347 · function

```
base::span::span(const span<U,OtherExtent> & other)
```

AST · строки 347–348

```
348 Инициализирует — : span(other.data(), other.size())
348 Пустое тело функции.
```

<a id="sym-1988624"></a>

## base::span::operator =

Source/ThirdParty/WebRTC/5414/Include/base/containers/span.h, строка 350 · prototype

```
span & base::span::operator =(const span & other)
```

Явное объявление · строки 350–350

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1988625"></a>

## base::span::~span

Source/ThirdParty/WebRTC/5414/Include/base/containers/span.h, строка 351 · prototype

```
base::span::~span()
```

Явное объявление · строки 351–351

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1988626"></a>

## base::span::first

Source/ThirdParty/WebRTC/5414/Include/base/containers/span.h, строка 355 · function

```
span<T,Count> base::span::first() const
```

AST · строки 355–359

```
356 Операция — static_assert(Count <= Extent, "Count must not exceed Extent");
357 Вызывает CHECK(Extent != dynamic_extent || Count <= size())
358 Возвращает {data(), Count}
```

<a id="sym-1988627"></a>

## base::span::last

Source/ThirdParty/WebRTC/5414/Include/base/containers/span.h, строка 362 · function

```
span<T,Count> base::span::last() const
```

AST · строки 362–366

```
363 Операция — static_assert(Count <= Extent, "Count must not exceed Extent");
364 Вызывает CHECK(Extent != dynamic_extent || Count <= size())
365 Возвращает {data() + (size() - Count), Count}
```

<a id="sym-1988628"></a>

## base::span::subspan

Source/ThirdParty/WebRTC/5414/Include/base/containers/span.h, строка 374 · function

```
span<T,(Count!=dynamic_extent?Count:(Extent!=dynamic_extent?Extent-Offset:dynamic_extent))> base::span::subspan() const
```

AST · строки 374–382

```
375 Операция — static_assert(Offset <= Extent, "Offset must not exceed Extent");
376 Операция — static_assert(Count == dynamic_extent || Count <= Extent - Offset, "Count must not exceed Extent - Offset");
378 Вызывает CHECK(Extent != dynamic_extent || Offset <= size())
379 Вызывает CHECK(Extent != dynamic_extent || Count == dynamic_extent || Count <= size() - Offset)
381 Возвращает {data() + Offset, Count != dynamic_extent ? Count : size() - Offset}
```

<a id="sym-1988629"></a>

## base::span::first

Source/ThirdParty/WebRTC/5414/Include/base/containers/span.h, строка 384 · function

```
span<T,dynamic_extent> base::span::first(size_t count) const
```

AST · строки 384–388

```
386 Вызывает CHECK(count <= size())
387 Возвращает {data(), count}
```

<a id="sym-1988630"></a>

## base::span::last

Source/ThirdParty/WebRTC/5414/Include/base/containers/span.h, строка 390 · function

```
span<T,dynamic_extent> base::span::last(size_t count) const
```

AST · строки 390–394

```
392 Вызывает CHECK(count <= size())
393 Возвращает {data() + (size() - count), count}
```

<a id="sym-1988631"></a>

## base::span::subspan

Source/ThirdParty/WebRTC/5414/Include/base/containers/span.h, строка 396 · function

```
span<T,dynamic_extent> base::span::subspan(size_t offset,size_t count=dynamic_extent) const
```

AST · строки 396–403

```
400 Вызывает CHECK(offset <= size())
401 Вызывает CHECK(count == dynamic_extent || count <= size() - offset)
402 Возвращает {data() + offset, count != dynamic_extent ? count : size() - offset}
```

<a id="sym-1988632"></a>

## base::span::size

Source/ThirdParty/WebRTC/5414/Include/base/containers/span.h, строка 406 · function

```
size_t base::span::size() const
```

Возвращает результат ExtentStorage::size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 406–406

```
406 Возвращает ExtentStorage::size()
```

<a id="sym-1988633"></a>

## base::span::size_bytes

Source/ThirdParty/WebRTC/5414/Include/base/containers/span.h, строка 407 · function

```
size_t base::span::size_bytes() const
```

AST · строки 407–407

```
407 Возвращает size() * sizeof(T)
```

<a id="sym-1988634"></a>

## base::span::empty

Source/ThirdParty/WebRTC/5414/Include/base/containers/span.h, строка 408 · function

```
bool base::span::empty() const
```

AST · строки 408–408

```
408 Возвращает size() == 0
```

<a id="sym-1988635"></a>

## base::span::operator []

Source/ThirdParty/WebRTC/5414/Include/base/containers/span.h, строка 411 · function

```
T & base::span::operator [](size_t idx) const
```

Границы Ctags · строки 411–415

```
413 Вызывает CHECK(idx < size())
414 Возвращает *(data() + idx)
```

<a id="sym-1988636"></a>

## base::span::front

Source/ThirdParty/WebRTC/5414/Include/base/containers/span.h, строка 417 · function

```
T & base::span::front() const
```

Границы Ctags · строки 417–422

```
418 Операция — static_assert(Extent == dynamic_extent || Extent > 0, "Extent must not be 0");
420 Вызывает CHECK(Extent != dynamic_extent || !empty())
421 Возвращает *data()
```

<a id="sym-1988637"></a>

## base::span::back

Source/ThirdParty/WebRTC/5414/Include/base/containers/span.h, строка 424 · function

```
T & base::span::back() const
```

Границы Ctags · строки 424–429

```
425 Операция — static_assert(Extent == dynamic_extent || Extent > 0, "Extent must not be 0");
427 Вызывает CHECK(Extent != dynamic_extent || !empty())
428 Возвращает *(data() + size() - 1)
```

<a id="sym-1988638"></a>

## base::span::data

Source/ThirdParty/WebRTC/5414/Include/base/containers/span.h, строка 431 · function

```
T * base::span::data() const
```

AST · строки 431–431

```
431 Возвращает data_
```

<a id="sym-1988639"></a>

## base::span::begin

Source/ThirdParty/WebRTC/5414/Include/base/containers/span.h, строка 434 · function

```
iterator base::span::begin() const
```

AST · строки 434–436

```
435 Возвращает iterator(data_, data_ + size())
```

<a id="sym-1988640"></a>

## base::span::end

Source/ThirdParty/WebRTC/5414/Include/base/containers/span.h, строка 438 · function

```
iterator base::span::end() const
```

AST · строки 438–440

```
439 Возвращает iterator(data_, data_ + size(), data_ + size())
```

<a id="sym-1988641"></a>

## base::span::rbegin

Source/ThirdParty/WebRTC/5414/Include/base/containers/span.h, строка 442 · function

```
reverse_iterator base::span::rbegin() const
```

AST · строки 442–444

```
443 Возвращает reverse_iterator(end())
```

<a id="sym-1988642"></a>

## base::span::rend

Source/ThirdParty/WebRTC/5414/Include/base/containers/span.h, строка 446 · function

```
reverse_iterator base::span::rend() const
```

AST · строки 446–448

```
447 Возвращает reverse_iterator(begin())
```

<a id="sym-1988643"></a>

## base::as_bytes

Source/ThirdParty/WebRTC/5414/Include/base/containers/span.h, строка 462 · function

```
span<const uint8_t,(X==dynamic_extent?dynamic_extent:sizeof (T)* X)> base::as_bytes(span<T,X> s)
```

AST · строки 462–464

```
463 Возвращает {reinterpret_cast<const uint8_t*>(s.data()), s.size_bytes()}
```

<a id="sym-1988644"></a>

## base::as_writable_bytes

Source/ThirdParty/WebRTC/5414/Include/base/containers/span.h, строка 470 · function

```
span<uint8_t,(X==dynamic_extent?dynamic_extent:sizeof (T)* X)> base::as_writable_bytes(span<T,X> s)
```

AST · строки 470–472

```
471 Возвращает {reinterpret_cast<uint8_t*>(s.data()), s.size_bytes()}
```

<a id="sym-1988645"></a>

## base::make_span

Source/ThirdParty/WebRTC/5414/Include/base/containers/span.h, строка 476 · function

```
auto base::make_span(It it,size_t size)
```

AST · строки 476–479

```
477 Операция — using T = std::remove_reference_t<iter_reference_t<It>>;
478 Возвращает span<T>(it, size)
```

<a id="sym-1988646"></a>

## base::make_span

Source/ThirdParty/WebRTC/5414/Include/base/containers/span.h, строка 485 · function

```
auto base::make_span(It it,End end)
```

AST · строки 485–488

```
486 Операция — using T = std::remove_reference_t<iter_reference_t<It>>;
487 Возвращает span<T>(it, end)
```

<a id="sym-1988647"></a>

## base::make_span

Source/ThirdParty/WebRTC/5414/Include/base/containers/span.h, строка 495 · function

```
auto base::make_span(Container && container)
```

AST · строки 495–500

```
496 Операция — using T = std::remove_pointer_t<decltype(std::data(std::declval<Container>()))>;
498 Операция — using Extent = internal::Extent<Container>;
499 Возвращает span<T, Extent::value>(std::forward<Container>(container))
```

<a id="sym-1988648"></a>

## base::make_span

Source/ThirdParty/WebRTC/5414/Include/base/containers/span.h, строка 511 · function

```
auto base::make_span(It it,size_t size)
```

AST · строки 511–514

```
512 Операция — using T = std::remove_reference_t<iter_reference_t<It>>;
513 Возвращает span<T, N>(it, size)
```

<a id="sym-1988649"></a>

## base::make_span

Source/ThirdParty/WebRTC/5414/Include/base/containers/span.h, строка 521 · function

```
auto base::make_span(It it,End end)
```

AST · строки 521–524

```
522 Операция — using T = std::remove_reference_t<iter_reference_t<It>>;
523 Возвращает span<T, N>(it, end)
```

<a id="sym-1988650"></a>

## base::make_span

Source/ThirdParty/WebRTC/5414/Include/base/containers/span.h, строка 527 · function

```
auto base::make_span(Container && container)
```

AST · строки 527–531

```
528 Операция — using T = std::remove_pointer_t<decltype(std::data(std::declval<Container>()))>;
530 Возвращает span<T, N>(std::data(container), std::size(container))
```

<a id="sym-1988651"></a>

## base::SpanToRustSlice

Source/ThirdParty/WebRTC/5414/Include/base/containers/span_rust.h, строка 16 · function

```
rust::Slice<const uint8_t> base::SpanToRustSlice(span<const uint8_t> span)
```

AST · строки 16–18

```
17 Возвращает rust::Slice<const uint8_t>(span.data(), span.size())
```

<a id="sym-1988652"></a>

## base::StackAllocator::Source::Source

Source/ThirdParty/WebRTC/5414/Include/base/containers/stack_container.h, строка 47 · function

```
base::StackAllocator::Source::Source()
```

AST · строки 47–48

```
47 Инициализирует — : used_stack_buffer_(false)
47 Пустое тело функции.
```

<a id="sym-1988653"></a>

## base::StackAllocator::Source::stack_buffer

Source/ThirdParty/WebRTC/5414/Include/base/containers/stack_container.h, строка 52 · function

```
base::StackAllocator::Source::stack_buffer()
```

AST · строки 52–52

```
52 Возвращает reinterpret_cast<T*>(stack_buffer_)
```

<a id="sym-1988654"></a>

## base::StackAllocator::Source::stack_buffer

Source/ThirdParty/WebRTC/5414/Include/base/containers/stack_container.h, строка 54 · function

```
NO_SANITIZE ("cfi-unrelated-cast")const T * base::StackAllocator::Source::stack_buffer() const
```

AST · строки 54–56

```
55 Возвращает reinterpret_cast<const T*>(&stack_buffer_)
```

<a id="sym-1988655"></a>

## base::StackAllocator::StackAllocator

Source/ThirdParty/WebRTC/5414/Include/base/containers/stack_container.h, строка 78 · function

```
base::StackAllocator::StackAllocator(const StackAllocator<T,stack_capacity,FallbackAllocator> & rhs)
```

AST · строки 78–80

```
80 Инициализирует — : source_(rhs.source_)
80 Пустое тело функции.
```

<a id="sym-1988656"></a>

## base::StackAllocator::StackAllocator

Source/ThirdParty/WebRTC/5414/Include/base/containers/stack_container.h, строка 92 · function

```
base::StackAllocator::StackAllocator(const StackAllocator<U,other_capacity,FA> & other)
```

AST · строки 92–93

```
93 Инициализирует — : source_(nullptr)
93 Пустое тело функции.
```

<a id="sym-1988657"></a>

## base::StackAllocator::StackAllocator

Source/ThirdParty/WebRTC/5414/Include/base/containers/stack_container.h, строка 99 · function

```
base::StackAllocator::StackAllocator()
```

AST · строки 99–99

```
99 Инициализирует — : source_(nullptr)
99 Пустое тело функции.
```

<a id="sym-1988658"></a>

## base::StackAllocator::StackAllocator

Source/ThirdParty/WebRTC/5414/Include/base/containers/stack_container.h, строка 101 · function

```
base::StackAllocator::StackAllocator(Source * source)
```

AST · строки 101–102

```
101 Инициализирует — : source_(source)
101 Пустое тело функции.
```

<a id="sym-1988659"></a>

## base::StackAllocator::allocate

Source/ThirdParty/WebRTC/5414/Include/base/containers/stack_container.h, строка 107 · function

```
pointer base::StackAllocator::allocate(size_type n)
```

AST · строки 107–114

```
108 Если (source_ && !source_->used_stack_buffer_ && n <= stack_capacity)
109   Записывает в source_->used_stack_buffer_ значение true
110   Возвращает source_->stack_buffer()
111 Иначе
112   Возвращает std::allocator_traits<FallbackAllocator>::allocate(*this, n)
```

<a id="sym-1988660"></a>

## base::StackAllocator::deallocate

Source/ThirdParty/WebRTC/5414/Include/base/containers/stack_container.h, строка 118 · function

```
void base::StackAllocator::deallocate(pointer p,size_type n)
```

AST · строки 118–123

```
119 Если (source_ && p == source_->stack_buffer())
120   Записывает в source_->used_stack_buffer_ значение false
121 Иначе
122   Вызывает std::allocator_traits<FallbackAllocator>::deallocate(*this, p, n)
```

<a id="sym-1988661"></a>

## base::StackContainer::StackContainer

Source/ThirdParty/WebRTC/5414/Include/base/containers/stack_container.h, строка 150 · function

```
base::StackContainer::StackContainer()
```

AST · строки 150–154

```
150 Инициализирует — : allocator_(&stack_data_), container_(allocator_)
153 Вызывает container_.reserve(stack_capacity)
```

<a id="sym-1988662"></a>

## base::StackContainer::StackContainer

Source/ThirdParty/WebRTC/5414/Include/base/containers/stack_container.h, строка 155 · prototype

```
base::StackContainer::StackContainer(const StackContainer &)
```

Явное объявление · строки 155–155

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1988663"></a>

## base::StackContainer::operator =

Source/ThirdParty/WebRTC/5414/Include/base/containers/stack_container.h, строка 156 · prototype

```
StackContainer & base::StackContainer::operator =(const StackContainer &)
```

Явное объявление · строки 156–156

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1988664"></a>

## base::StackContainer::container

Source/ThirdParty/WebRTC/5414/Include/base/containers/stack_container.h, строка 164 · function

```
ContainerType & base::StackContainer::container()
```

Границы Ctags · строки 164–164

```
164 Возвращает container_
```

<a id="sym-1988665"></a>

## base::StackContainer::container

Source/ThirdParty/WebRTC/5414/Include/base/containers/stack_container.h, строка 165 · function

```
const ContainerType & base::StackContainer::container() const
```

Границы Ctags · строки 165–165

```
165 Возвращает container_
```

<a id="sym-1988666"></a>

## base::StackContainer::operator ->

Source/ThirdParty/WebRTC/5414/Include/base/containers/stack_container.h, строка 170 · function

```
ContainerType * base::StackContainer::operator ->()
```

Применяет унарный оператор & к container_ и возвращает результат.

AST · строки 170–170

```
170 Возвращает &container_
```

<a id="sym-1988667"></a>

## base::StackContainer::operator ->

Source/ThirdParty/WebRTC/5414/Include/base/containers/stack_container.h, строка 171 · function

```
const ContainerType * base::StackContainer::operator ->() const
```

Применяет унарный оператор & к container_ и возвращает результат.

AST · строки 171–171

```
171 Возвращает &container_
```

<a id="sym-1988668"></a>

## base::StackContainer::stack_data

Source/ThirdParty/WebRTC/5414/Include/base/containers/stack_container.h, строка 176 · function

```
const typename Allocator::Source & base::StackContainer::stack_data() const
```

Границы Ctags · строки 176–178

```
177 Возвращает stack_data_
```

<a id="sym-1988669"></a>

## base::begin

Source/ThirdParty/WebRTC/5414/Include/base/containers/stack_container.h, строка 189 · function

```
decltype(begin (stack_container.container ())) base::begin(const StackContainer<TContainerType,stack_capacity> & stack_container)
```

AST · строки 189–193

```
192 Возвращает begin(stack_container.container())
```

<a id="sym-1988670"></a>

## base::begin

Source/ThirdParty/WebRTC/5414/Include/base/containers/stack_container.h, строка 196 · function

```
decltype(begin (stack_container.container ())) base::begin(StackContainer<TContainerType,stack_capacity> & stack_container)
```

AST · строки 196–199

```
198 Возвращает begin(stack_container.container())
```

<a id="sym-1988671"></a>

## base::end

Source/ThirdParty/WebRTC/5414/Include/base/containers/stack_container.h, строка 202 · function

```
decltype(end (stack_container.container ())) base::end(StackContainer<TContainerType,stack_capacity> & stack_container)
```

AST · строки 202–205

```
204 Возвращает end(stack_container.container())
```

<a id="sym-1988672"></a>

## base::end

Source/ThirdParty/WebRTC/5414/Include/base/containers/stack_container.h, строка 208 · function

```
decltype(end (stack_container.container ())) base::end(const StackContainer<TContainerType,stack_capacity> & stack_container)
```

AST · строки 208–211

```
210 Возвращает end(stack_container.container())
```

<a id="sym-1988673"></a>

## base::StackVector::StackVector

Source/ThirdParty/WebRTC/5414/Include/base/containers/stack_container.h, строка 227 · function

```
base::StackVector::StackVector()
```

AST · строки 227–231

```
228 Инициализирует — : StackContainer< std::vector<T, StackAllocator<T, stack_capacity, FallbackAllocator>>, stack_capacity>()
231 Пустое тело функции.
```

<a id="sym-1988674"></a>

## base::StackVector::StackVector

Source/ThirdParty/WebRTC/5414/Include/base/containers/stack_container.h, строка 237 · function

```
base::StackVector::StackVector(const StackVector<T,stack_capacity,FallbackAllocator> & other)
```

AST · строки 237–243

```
238 Инициализирует — : StackContainer< std::vector<T, StackAllocator<T, stack_capacity, FallbackAllocator>>, stack_capacity>()
242 Вызывает this->container().assign(other->begin(), other->end())
```

<a id="sym-1988675"></a>

## base::StackVector::operator =

Source/ThirdParty/WebRTC/5414/Include/base/containers/stack_container.h, строка 245 · function

```
StackVector<T,stack_capacity,FallbackAllocator> & base::StackVector::operator =(const StackVector<T,stack_capacity,FallbackAllocator> & other)
```

Границы Ctags · строки 245–249

```
247 Вызывает this->container().assign(other->begin(), other->end())
248 Возвращает *this
```

<a id="sym-1988676"></a>

## base::StackVector::operator []

Source/ThirdParty/WebRTC/5414/Include/base/containers/stack_container.h, строка 253 · function

```
T & base::StackVector::operator [](size_t i)
```

Границы Ctags с фрагментами · строки 253–253

```
253 Возвращает this->container().operator[](i)
```

<a id="sym-1988677"></a>

## base::StackVector::operator []

Source/ThirdParty/WebRTC/5414/Include/base/containers/stack_container.h, строка 254 · function

```
const T & base::StackVector::operator [](size_t i) const
```

Границы Ctags с фрагментами · строки 254–256

```
255 Возвращает this->container().operator[](i)
```

<a id="sym-1988678"></a>

## base::UniquePtrComparator::operator ()

Source/ThirdParty/WebRTC/5414/Include/base/containers/unique_ptr_adapters.h, строка 33 · function

```
bool base::UniquePtrComparator::operator ()(const std::unique_ptr<T,Deleter> & lhs,const std::unique_ptr<T,Deleter> & rhs) const
```

Результат определяет оператор < для левого операнда lhs и правого операнда rhs.

AST · строки 33–36

```
35 Возвращает lhs < rhs
```

<a id="sym-1988679"></a>

## base::UniquePtrComparator::operator ()

Source/ThirdParty/WebRTC/5414/Include/base/containers/unique_ptr_adapters.h, строка 39 · function

```
bool base::UniquePtrComparator::operator ()(const T * lhs,const std::unique_ptr<T,Deleter> & rhs) const
```

AST · строки 39–41

```
40 Возвращает lhs < rhs.get()
```

<a id="sym-1988680"></a>

## base::UniquePtrComparator::operator ()

Source/ThirdParty/WebRTC/5414/Include/base/containers/unique_ptr_adapters.h, строка 44 · function

```
bool base::UniquePtrComparator::operator ()(const std::unique_ptr<T,Deleter> & lhs,const T * rhs) const
```

AST · строки 44–46

```
45 Возвращает lhs.get() < rhs
```

<a id="sym-1988681"></a>

## base::UniquePtrMatcher::UniquePtrMatcher

Source/ThirdParty/WebRTC/5414/Include/base/containers/unique_ptr_adapters.h, строка 62 · function

```
base::UniquePtrMatcher::UniquePtrMatcher(T * t)
```

AST · строки 62–62

```
62 Инициализирует — : t_(t)
62 Пустое тело функции.
```

<a id="sym-1988682"></a>

## base::UniquePtrMatcher::operator ()

Source/ThirdParty/WebRTC/5414/Include/base/containers/unique_ptr_adapters.h, строка 64 · function

```
bool base::UniquePtrMatcher::operator ()(const std::unique_ptr<T,Deleter> & o)
```

AST · строки 64–66

```
65 Возвращает o.get() == t_
```

<a id="sym-1988683"></a>

## base::MatchesUniquePtr

Source/ThirdParty/WebRTC/5414/Include/base/containers/unique_ptr_adapters.h, строка 73 · function

```
UniquePtrMatcher<T,Deleter> base::MatchesUniquePtr(T * t)
```

AST · строки 73–75

```
74 Возвращает UniquePtrMatcher<T, Deleter>(t)
```

<a id="sym-1988684"></a>

## base::get_uintptr

Source/ThirdParty/WebRTC/5414/Include/base/containers/util.h, строка 15 · function

```
uintptr_t base::get_uintptr(const T * t)
```

AST · строки 15–17

```
16 Возвращает reinterpret_cast<uintptr_t>(t)
```

<a id="sym-1988685"></a>

## base::internal::VectorBuffer::VectorBuffer

Source/ThirdParty/WebRTC/5414/Include/base/containers/vector_buffer.h, строка 43 · prototype

```
base::internal::VectorBuffer::VectorBuffer()
```

Явное объявление · строки 43–43

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1988686"></a>

## base::internal::VectorBuffer::VectorBuffer

Source/ThirdParty/WebRTC/5414/Include/base/containers/vector_buffer.h, строка 50 · function

```
base::internal::VectorBuffer::VectorBuffer(size_t count)
```

AST · строки 50–54

```
51 Инициализирует — : buffer_(reinterpret_cast<T*>( malloc(CheckMul(sizeof(T), count).ValueOrDie()))), capacity_(count)
53 Пустое тело функции.
```

<a id="sym-1988687"></a>

## base::internal::VectorBuffer::VectorBuffer

Source/ThirdParty/WebRTC/5414/Include/base/containers/vector_buffer.h, строка 55 · function

```
base::internal::VectorBuffer::VectorBuffer(VectorBuffer && other)
```

AST · строки 55–59

```
56 Инициализирует — : buffer_(other.buffer_), capacity_(other.capacity_)
57 Записывает в other.buffer_ значение nullptr
58 Записывает в other.capacity_ значение 0
```

<a id="sym-1988688"></a>

## base::internal::VectorBuffer::VectorBuffer

Source/ThirdParty/WebRTC/5414/Include/base/containers/vector_buffer.h, строка 61 · prototype

```
base::internal::VectorBuffer::VectorBuffer(const VectorBuffer &)
```

Явное объявление · строки 61–61

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1988689"></a>

## base::internal::VectorBuffer::operator =

Source/ThirdParty/WebRTC/5414/Include/base/containers/vector_buffer.h, строка 62 · prototype

```
VectorBuffer & base::internal::VectorBuffer::operator =(const VectorBuffer &)
```

Явное объявление · строки 62–62

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1988690"></a>

## base::internal::VectorBuffer::~VectorBuffer

Source/ThirdParty/WebRTC/5414/Include/base/containers/vector_buffer.h, строка 64 · function

```
base::internal::VectorBuffer::~VectorBuffer()
```

Передаёт управление free с аргументами buffer_. Сам вызов записан как отдельная инструкция.

AST · строки 64–64

```
64 Вызывает free(buffer_)
```

<a id="sym-1988691"></a>

## base::internal::VectorBuffer::operator =

Source/ThirdParty/WebRTC/5414/Include/base/containers/vector_buffer.h, строка 66 · function

```
VectorBuffer & base::internal::VectorBuffer::operator =(VectorBuffer && other)
```

Границы Ctags · строки 66–74

```
67 Вызывает free(buffer_)
68 Записывает в buffer_ значение other.buffer_
69 Записывает в capacity_ значение other.capacity_
71 Записывает в other.buffer_ значение nullptr
72 Записывает в other.capacity_ значение 0
73 Возвращает *this
```

<a id="sym-1988692"></a>

## base::internal::VectorBuffer::capacity

Source/ThirdParty/WebRTC/5414/Include/base/containers/vector_buffer.h, строка 76 · function

```
size_t base::internal::VectorBuffer::capacity() const
```

AST · строки 76–76

```
76 Возвращает capacity_
```

<a id="sym-1988693"></a>

## base::internal::VectorBuffer::operator []

Source/ThirdParty/WebRTC/5414/Include/base/containers/vector_buffer.h, строка 78 · function

```
T & base::internal::VectorBuffer::operator [](size_t i)
```

Границы Ctags · строки 78–86

```
84 Вызывает CHECK_LE(i, capacity_)
85 Возвращает buffer_[i]
```

<a id="sym-1988694"></a>

## base::internal::VectorBuffer::operator []

Source/ThirdParty/WebRTC/5414/Include/base/containers/vector_buffer.h, строка 88 · function

```
const T & base::internal::VectorBuffer::operator [](size_t i) const
```

Границы Ctags · строки 88–91

```
89 Вызывает CHECK_LE(i, capacity_)
90 Возвращает buffer_[i]
```

<a id="sym-1988695"></a>

## base::internal::VectorBuffer::begin

Source/ThirdParty/WebRTC/5414/Include/base/containers/vector_buffer.h, строка 93 · function

```
T * base::internal::VectorBuffer::begin()
```

AST · строки 93–93

```
93 Возвращает buffer_
```

<a id="sym-1988696"></a>

## base::internal::VectorBuffer::end

Source/ThirdParty/WebRTC/5414/Include/base/containers/vector_buffer.h, строка 94 · function

```
T * base::internal::VectorBuffer::end()
```

AST · строки 94–94

```
94 Возвращает &buffer_[capacity_]
```

<a id="sym-1988697"></a>

## base::internal::VectorBuffer::DestructRange

Source/ThirdParty/WebRTC/5414/Include/base/containers/vector_buffer.h, строка 102 · function

```
void base::internal::VectorBuffer::DestructRange(T * begin,T * end)
```

AST · строки 102–102

```
102 Пустое тело функции.
```

<a id="sym-1988698"></a>

## base::internal::VectorBuffer::DestructRange

Source/ThirdParty/WebRTC/5414/Include/base/containers/vector_buffer.h, строка 109 · function

```
void base::internal::VectorBuffer::DestructRange(T * begin,T * end)
```

AST · строки 109–115

```
110 Вызывает CHECK_LE(begin, end)
111 Цикл с условием — while (begin != end)
112   Вызывает begin->~T()
113   Операция — begin++
```

<a id="sym-1988699"></a>

## base::internal::VectorBuffer::MoveRange

Source/ThirdParty/WebRTC/5414/Include/base/containers/vector_buffer.h, строка 131 · function

```
void base::internal::VectorBuffer::MoveRange(T * from_begin,T * from_end,T * to)
```

AST · строки 131–137

```
132 Вызывает CHECK(!RangesOverlap(from_begin, from_end, to))
134 Вызывает memcpy( to, from_begin, CheckSub(get_uintptr(from_end), get_uintptr(from_begin)).ValueOrDie())
```

<a id="sym-1988700"></a>

## base::internal::VectorBuffer::MoveRange

Source/ThirdParty/WebRTC/5414/Include/base/containers/vector_buffer.h, строка 145 · function

```
void base::internal::VectorBuffer::MoveRange(T * from_begin,T * from_end,T * to)
```

AST · строки 145–153

```
146 Вызывает CHECK(!RangesOverlap(from_begin, from_end, to))
147 Цикл с условием — while (from_begin != from_end)
148   Операция — new (to) T(std::move(*from_begin))
149   Вызывает from_begin->~T()
150   Операция — from_begin++
151   Операция — to++
```

<a id="sym-1988701"></a>

## base::internal::VectorBuffer::MoveRange

Source/ThirdParty/WebRTC/5414/Include/base/containers/vector_buffer.h, строка 161 · function

```
void base::internal::VectorBuffer::MoveRange(T * from_begin,T * from_end,T * to)
```

AST · строки 161–169

```
162 Вызывает CHECK(!RangesOverlap(from_begin, from_end, to))
163 Цикл с условием — while (from_begin != from_end)
164   Операция — new (to) T(*from_begin)
165   Вызывает from_begin->~T()
166   Операция — from_begin++
167   Операция — to++
```

<a id="sym-1988702"></a>

## base::internal::VectorBuffer::RangesOverlap

Source/ThirdParty/WebRTC/5414/Include/base/containers/vector_buffer.h, строка 172 · function

```
bool base::internal::VectorBuffer::RangesOverlap(const T * from_begin,const T * from_end,const T * to)
```

AST · строки 172–182

```
175 Объявляет — const auto from_begin_uintptr = get_uintptr(from_begin);
176 Объявляет — const auto from_end_uintptr = get_uintptr(from_end);
177 Объявляет — const auto to_uintptr = get_uintptr(to);
178 Возвращает !( to >= from_end || CheckAdd(to_uintptr, CheckSub(from_end_uintptr, from_begin_uintptr)) .ValueOrDie() <= from_begin_uintptr)
```

<a id="sym-1988703"></a>

## base::internal::ComputeX86FamilyAndModel

Source/ThirdParty/WebRTC/5414/Include/base/cpu.h, строка 28 · prototype

```
BASE_EXPORT X86ModelInfo base::internal::ComputeX86FamilyAndModel(const std::string & vendor,int signature)
```

Комментарий исходника

```
Compute the CPU family and model based on the vendor and CPUID signature.
```

<a id="sym-1988704"></a>

## base::CPU::CPU

Source/ThirdParty/WebRTC/5414/Include/base/cpu.h, строка 37 · prototype

```
base::CPU::CPU()
```

Вхождение вызова · строки 37–37

```
37 В теле другой функции вызывается CPU(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1988705"></a>

## base::CPU::CPU

Source/ThirdParty/WebRTC/5414/Include/base/cpu.h, строка 38 · prototype

```
base::CPU::CPU(CPU &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-1988706"></a>

## base::CPU::CPU

Source/ThirdParty/WebRTC/5414/Include/base/cpu.h, строка 39 · prototype

```
base::CPU::CPU(const CPU &)
```

Явное объявление · строки 39–39

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1988707"></a>

## base::CPU::GetInstanceNoAllocation

Source/ThirdParty/WebRTC/5414/Include/base/cpu.h, строка 45 · prototype

```
const CPU & base::CPU::GetInstanceNoAllocation()
```

Комментарий исходника

```
Get a preallocated instance of CPU.
This can be used in very early application startup. The instance of CPU is
created without branding, see CPU(bool requires_branding) for details and
implications.
```

<a id="sym-1988708"></a>

## base::CPU::vendor_name

Source/ThirdParty/WebRTC/5414/Include/base/cpu.h, строка 62 · function

```
const std::string & base::CPU::vendor_name() const
```

Границы Ctags · строки 62–62

```
62 Возвращает cpu_vendor_
```

<a id="sym-1988709"></a>

## base::CPU::signature

Source/ThirdParty/WebRTC/5414/Include/base/cpu.h, строка 63 · function

```
int base::CPU::signature() const
```

AST · строки 63–63

```
63 Возвращает signature_
```

<a id="sym-1988710"></a>

## base::CPU::stepping

Source/ThirdParty/WebRTC/5414/Include/base/cpu.h, строка 64 · function

```
int base::CPU::stepping() const
```

AST · строки 64–64

```
64 Возвращает stepping_
```

<a id="sym-1988711"></a>

## base::CPU::model

Source/ThirdParty/WebRTC/5414/Include/base/cpu.h, строка 65 · function

```
int base::CPU::model() const
```

AST · строки 65–65

```
65 Возвращает model_
```

<a id="sym-1988712"></a>

## base::CPU::family

Source/ThirdParty/WebRTC/5414/Include/base/cpu.h, строка 66 · function

```
int base::CPU::family() const
```

AST · строки 66–66

```
66 Возвращает family_
```

<a id="sym-1988713"></a>

## base::CPU::type

Source/ThirdParty/WebRTC/5414/Include/base/cpu.h, строка 67 · function

```
int base::CPU::type() const
```

AST · строки 67–67

```
67 Возвращает type_
```

<a id="sym-1988714"></a>

## base::CPU::extended_model

Source/ThirdParty/WebRTC/5414/Include/base/cpu.h, строка 68 · function

```
int base::CPU::extended_model() const
```

AST · строки 68–68

```
68 Возвращает ext_model_
```

<a id="sym-1988715"></a>

## base::CPU::extended_family

Source/ThirdParty/WebRTC/5414/Include/base/cpu.h, строка 69 · function

```
int base::CPU::extended_family() const
```

AST · строки 69–69

```
69 Возвращает ext_family_
```

<a id="sym-1988716"></a>

## base::CPU::has_mmx

Source/ThirdParty/WebRTC/5414/Include/base/cpu.h, строка 70 · function

```
bool base::CPU::has_mmx() const
```

AST · строки 70–70

```
70 Возвращает has_mmx_
```

<a id="sym-1988717"></a>

## base::CPU::has_sse

Source/ThirdParty/WebRTC/5414/Include/base/cpu.h, строка 71 · function

```
bool base::CPU::has_sse() const
```

AST · строки 71–71

```
71 Возвращает has_sse_
```

<a id="sym-1988718"></a>

## base::CPU::has_sse2

Source/ThirdParty/WebRTC/5414/Include/base/cpu.h, строка 72 · function

```
bool base::CPU::has_sse2() const
```

AST · строки 72–72

```
72 Возвращает has_sse2_
```

<a id="sym-1988719"></a>

## base::CPU::has_sse3

Source/ThirdParty/WebRTC/5414/Include/base/cpu.h, строка 73 · function

```
bool base::CPU::has_sse3() const
```

AST · строки 73–73

```
73 Возвращает has_sse3_
```

<a id="sym-1988720"></a>

## base::CPU::has_ssse3

Source/ThirdParty/WebRTC/5414/Include/base/cpu.h, строка 74 · function

```
bool base::CPU::has_ssse3() const
```

AST · строки 74–74

```
74 Возвращает has_ssse3_
```

<a id="sym-1988721"></a>

## base::CPU::has_sse41

Source/ThirdParty/WebRTC/5414/Include/base/cpu.h, строка 75 · function

```
bool base::CPU::has_sse41() const
```

AST · строки 75–75

```
75 Возвращает has_sse41_
```

<a id="sym-1988722"></a>

## base::CPU::has_sse42

Source/ThirdParty/WebRTC/5414/Include/base/cpu.h, строка 76 · function

```
bool base::CPU::has_sse42() const
```

AST · строки 76–76

```
76 Возвращает has_sse42_
```

<a id="sym-1988723"></a>

## base::CPU::has_popcnt

Source/ThirdParty/WebRTC/5414/Include/base/cpu.h, строка 77 · function

```
bool base::CPU::has_popcnt() const
```

AST · строки 77–77

```
77 Возвращает has_popcnt_
```

<a id="sym-1988724"></a>

## base::CPU::has_avx

Source/ThirdParty/WebRTC/5414/Include/base/cpu.h, строка 78 · function

```
bool base::CPU::has_avx() const
```

AST · строки 78–78

```
78 Возвращает has_avx_
```

<a id="sym-1988725"></a>

## base::CPU::has_fma3

Source/ThirdParty/WebRTC/5414/Include/base/cpu.h, строка 79 · function

```
bool base::CPU::has_fma3() const
```

AST · строки 79–79

```
79 Возвращает has_fma3_
```

<a id="sym-1988726"></a>

## base::CPU::has_avx2

Source/ThirdParty/WebRTC/5414/Include/base/cpu.h, строка 80 · function

```
bool base::CPU::has_avx2() const
```

AST · строки 80–80

```
80 Возвращает has_avx2_
```

<a id="sym-1988727"></a>

## base::CPU::has_aesni

Source/ThirdParty/WebRTC/5414/Include/base/cpu.h, строка 81 · function

```
bool base::CPU::has_aesni() const
```

AST · строки 81–81

```
81 Возвращает has_aesni_
```

<a id="sym-1988728"></a>

## base::CPU::has_non_stop_time_stamp_counter

Source/ThirdParty/WebRTC/5414/Include/base/cpu.h, строка 82 · function

```
bool base::CPU::has_non_stop_time_stamp_counter() const
```

AST · строки 82–84

```
83 Возвращает has_non_stop_time_stamp_counter_
```

<a id="sym-1988729"></a>

## base::CPU::is_running_in_vm

Source/ThirdParty/WebRTC/5414/Include/base/cpu.h, строка 85 · function

```
bool base::CPU::is_running_in_vm() const
```

AST · строки 85–85

```
85 Возвращает is_running_in_vm_
```

<a id="sym-1988730"></a>

## base::CPU::implementer

Source/ThirdParty/WebRTC/5414/Include/base/cpu.h, строка 92 · function

```
uint8_t base::CPU::implementer() const
```

AST · строки 92–92

```
92 Возвращает implementer_
```

<a id="sym-1988731"></a>

## base::CPU::part_number

Source/ThirdParty/WebRTC/5414/Include/base/cpu.h, строка 93 · function

```
uint32_t base::CPU::part_number() const
```

AST · строки 93–93

```
93 Возвращает part_number_
```

<a id="sym-1988732"></a>

## base::CPU::has_mte

Source/ThirdParty/WebRTC/5414/Include/base/cpu.h, строка 98 · function

```
bool base::CPU::has_mte() const
```

AST · строки 98–98

```
98 Возвращает has_mte_
```

<a id="sym-1988733"></a>

## base::CPU::has_bti

Source/ThirdParty/WebRTC/5414/Include/base/cpu.h, строка 99 · function

```
bool base::CPU::has_bti() const
```

AST · строки 99–99

```
99 Возвращает has_bti_
```

<a id="sym-1988734"></a>

## base::CPU::has_mte

Source/ThirdParty/WebRTC/5414/Include/base/cpu.h, строка 101 · function

```
bool base::CPU::has_mte() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 101–101

```
101 Возвращает false
```

<a id="sym-1988735"></a>

## base::CPU::has_bti

Source/ThirdParty/WebRTC/5414/Include/base/cpu.h, строка 102 · function

```
bool base::CPU::has_bti() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 102–102

```
102 Возвращает false
```

<a id="sym-1988736"></a>

## base::CPU::has_pku

Source/ThirdParty/WebRTC/5414/Include/base/cpu.h, строка 107 · function

```
bool base::CPU::has_pku() const
```

AST · строки 107–107

```
107 Возвращает has_pku_
```

<a id="sym-1988737"></a>

## base::CPU::has_pku

Source/ThirdParty/WebRTC/5414/Include/base/cpu.h, строка 109 · function

```
bool base::CPU::has_pku() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 109–109

```
109 Возвращает false
```

<a id="sym-1988738"></a>

## base::CPU::GetIntelMicroArchitecture

Source/ThirdParty/WebRTC/5414/Include/base/cpu.h, строка 113 · prototype

```
IntelMicroArchitecture base::CPU::GetIntelMicroArchitecture() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1988739"></a>

## base::CPU::cpu_brand

Source/ThirdParty/WebRTC/5414/Include/base/cpu.h, строка 115 · function

```
const std::string & base::CPU::cpu_brand() const
```

Границы Ctags · строки 115–115

```
115 Возвращает cpu_brand_
```

<a id="sym-1988740"></a>

## base::CPU::GetGuessedCoreTypes

Source/ThirdParty/WebRTC/5414/Include/base/cpu.h, строка 136 · prototype

```
const std::vector<CoreType> & base::CPU::GetGuessedCoreTypes()
```

Комментарий исходника

```
Attempts to guess the core types of individual CPU cores based on frequency
information from /sys/devices/system/cpu/cpuN/cpufreq/cpuinfo_max_freq.
Beware that it is kernel/hardware dependent whether the information from
sys is accurate. Returns a reference to a static-storage vector (leaked on
shutdown) with the guessed type for core N at index N.
```

<a id="sym-1988741"></a>

## base::CPU::GetTimeInState

Source/ThirdParty/WebRTC/5414/Include/base/cpu.h, строка 156 · prototype

```
bool base::CPU::GetTimeInState(TimeInState &)
```

Комментарий исходника

```
For each CPU core, emits the cumulative time spent in different frequency
states into the output parameter (replacing its current contents). One
entry in the output parameter is added for each cluster core index
+ frequency state combination with a non-zero CPU time value. Returns false
on failure. We return the usage via an output parameter to allow reuse of
TimeInState's std::vector by the caller, e.g. to avoid allocations between
repeated calls to this method.

NOTE: Currently only supported on Linux/Android, and only on kernels with
cpufreq-stats driver.
```

<a id="sym-1988742"></a>

## base::CPU::GetCumulativeCoreIdleTimes

Source/ThirdParty/WebRTC/5414/Include/base/cpu.h, строка 167 · prototype

```
bool base::CPU::GetCumulativeCoreIdleTimes(CoreIdleTimes &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1988743"></a>

## base::CPU::Initialize

Source/ThirdParty/WebRTC/5414/Include/base/cpu.h, строка 173 · prototype

```
void base::CPU::Initialize(bool requires_branding)
```

Комментарий исходника

```
Query the processor for CPUID information.
```

<a id="sym-1988744"></a>

## base::CPU::CPU

Source/ThirdParty/WebRTC/5414/Include/base/cpu.h, строка 174 · prototype

```
base::CPU::CPU(bool requires_branding)
```

Реализация для этой записи пока не установлена.

<a id="sym-1988745"></a>

## base::IsRunningCpuReductionExperiment

Source/ThirdParty/WebRTC/5414/Include/base/cpu_reduction_experiment.h, строка 15 · prototype

```
BASE_EXPORT bool base::IsRunningCpuReductionExperiment()
```

Комментарий исходника

```
Returns whether the cpu cycle reduction experiment is running.
The goal of this experiment is to better understand the relationship between
total CPU cycles used across the fleet and top-line chrome metrics.
```

<a id="sym-1988746"></a>

## base::InitializeCpuReductionExperiment

Source/ThirdParty/WebRTC/5414/Include/base/cpu_reduction_experiment.h, строка 19 · prototype

```
BASE_EXPORT void base::InitializeCpuReductionExperiment()
```

Комментарий исходника

```
Must be called after FeatureList initialization and while chrome is still
single-threaded.
```

<a id="sym-1988747"></a>

## base::ShouldLogHistogramForCpuReductionExperiment

Source/ThirdParty/WebRTC/5414/Include/base/cpu_reduction_experiment.h, строка 25 · prototype

```
BASE_EXPORT bool base::ShouldLogHistogramForCpuReductionExperiment()
```

Комментарий исходника

```
Returns true if the next sample should be recorded to an histogram
sub-sampled under the CPU reduction experiment. Returns true randomly for
~1/1000 calls when the experiment is enabled, or always returns true when the
experiment is disabled.
```

<a id="sym-1988748"></a>

## base::internal::ImmediateCriticalClosure::ImmediateCriticalClosure

Source/ThirdParty/WebRTC/5414/Include/base/critical_closure.h, строка 31 · prototype

```
base::internal::ImmediateCriticalClosure::ImmediateCriticalClosure(StringPiece task_name,OnceClosure closure)
```

Реализация для этой записи пока не установлена.

<a id="sym-1988749"></a>

## base::internal::ImmediateCriticalClosure::ImmediateCriticalClosure

Source/ThirdParty/WebRTC/5414/Include/base/critical_closure.h, строка 32 · prototype

```
base::internal::ImmediateCriticalClosure::ImmediateCriticalClosure(const ImmediateCriticalClosure &)
```

Явное объявление · строки 32–32

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1988750"></a>

## base::internal::ImmediateCriticalClosure::operator =

Source/ThirdParty/WebRTC/5414/Include/base/critical_closure.h, строка 33 · prototype

```
ImmediateCriticalClosure & base::internal::ImmediateCriticalClosure::operator =(const ImmediateCriticalClosure &)
```

Явное объявление · строки 33–33

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1988751"></a>

## base::internal::ImmediateCriticalClosure::~ImmediateCriticalClosure

Source/ThirdParty/WebRTC/5414/Include/base/critical_closure.h, строка 34 · prototype

```
base::internal::ImmediateCriticalClosure::~ImmediateCriticalClosure()
```

Реализация для этой записи пока не установлена.

<a id="sym-1988752"></a>

## base::internal::ImmediateCriticalClosure::Run

Source/ThirdParty/WebRTC/5414/Include/base/critical_closure.h, строка 35 · prototype

```
void base::internal::ImmediateCriticalClosure::Run()
```

Реализация для этой записи пока не установлена.

<a id="sym-1988753"></a>

## base::internal::PendingCriticalClosure::PendingCriticalClosure

Source/ThirdParty/WebRTC/5414/Include/base/critical_closure.h, строка 46 · prototype

```
base::internal::PendingCriticalClosure::PendingCriticalClosure(StringPiece task_name,OnceClosure closure)
```

Реализация для этой записи пока не установлена.

<a id="sym-1988754"></a>

## base::internal::PendingCriticalClosure::PendingCriticalClosure

Source/ThirdParty/WebRTC/5414/Include/base/critical_closure.h, строка 47 · prototype

```
base::internal::PendingCriticalClosure::PendingCriticalClosure(const PendingCriticalClosure &)
```

Явное объявление · строки 47–47

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1988755"></a>

## base::internal::PendingCriticalClosure::operator =

Source/ThirdParty/WebRTC/5414/Include/base/critical_closure.h, строка 48 · prototype

```
PendingCriticalClosure & base::internal::PendingCriticalClosure::operator =(const PendingCriticalClosure &)
```

Явное объявление · строки 48–48

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1988756"></a>

## base::internal::PendingCriticalClosure::~PendingCriticalClosure

Source/ThirdParty/WebRTC/5414/Include/base/critical_closure.h, строка 49 · prototype

```
base::internal::PendingCriticalClosure::~PendingCriticalClosure()
```

Реализация для этой записи пока не установлена.

<a id="sym-1988757"></a>

## base::internal::PendingCriticalClosure::Run

Source/ThirdParty/WebRTC/5414/Include/base/critical_closure.h, строка 50 · prototype

```
void base::internal::PendingCriticalClosure::Run()
```

Реализация для этой записи пока не установлена.

<a id="sym-1988758"></a>

## base::MakeCriticalClosure

Source/ThirdParty/WebRTC/5414/Include/base/critical_closure.h, строка 79 · function

```
OnceClosure base::MakeCriticalClosure(StringPiece task_name,OnceClosure closure,bool is_immediate)
```

AST · строки 79–91

```
82 Если (is_immediate)
83   Возвращает base::BindOnce(&internal::ImmediateCriticalClosure::Run, Owned(new internal::ImmediateCriticalClosure( task_name, std::move(closure))))
86 Иначе
87   Возвращает base::BindOnce(&internal::PendingCriticalClosure::Run, Owned(new internal::PendingCriticalClosure( task_name, std::move(closure))))
```

<a id="sym-1988759"></a>

## base::MakeCriticalClosure

Source/ThirdParty/WebRTC/5414/Include/base/critical_closure.h, строка 93 · function

```
OnceClosure base::MakeCriticalClosure(const Location & posted_from,OnceClosure closure,bool is_immediate)
```

AST · строки 93–98

```
96 Возвращает MakeCriticalClosure(posted_from.ToString(), std::move(closure), is_immediate)
```

<a id="sym-1988760"></a>

## base::MakeCriticalClosure

Source/ThirdParty/WebRTC/5414/Include/base/critical_closure.h, строка 102 · function

```
OnceClosure base::MakeCriticalClosure(StringPiece task_name,OnceClosure closure,bool is_immediate)
```

AST · строки 102–108

```
107 Возвращает closure
```

<a id="sym-1988761"></a>

## base::MakeCriticalClosure

Source/ThirdParty/WebRTC/5414/Include/base/critical_closure.h, строка 110 · function

```
OnceClosure base::MakeCriticalClosure(const Location & posted_from,OnceClosure closure,bool is_immediate)
```

AST · строки 110–114

```
113 Возвращает closure
```

<a id="sym-1988762"></a>

## base::clamp

Source/ThirdParty/WebRTC/5414/Include/base/cxx17_backports.h, строка 20 · function

```
const T & base::clamp(const T & v,const T & lo,const T & hi,Compare comp)
```

Границы Ctags · строки 20–23

```
21 Вызывает CHECK(!comp(hi, lo))
22 Возвращает comp(v, lo) ? lo : comp(hi, v) ? hi : v
```

<a id="sym-1988763"></a>

## base::clamp

Source/ThirdParty/WebRTC/5414/Include/base/cxx17_backports.h, строка 26 · function

```
const T & base::clamp(const T & v,const T & lo,const T & hi)
```

Возвращает результат base::clamp с аргументами v, lo, hi, std::less<T>{}. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 26–28

```
27 Возвращает base::clamp(v, lo, hi, std::less<T>{})
```

<a id="sym-1988764"></a>

## base::is_constant_evaluated

Source/ThirdParty/WebRTC/5414/Include/base/cxx20_is_constant_evaluated.h, строка 15 · function

```
bool base::is_constant_evaluated()
```

Возвращает результат __builtin_is_constant_evaluated без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–17

```
16 Возвращает __builtin_is_constant_evaluated()
```

<a id="sym-1988765"></a>

## base::to_address

Source/ThirdParty/WebRTC/5414/Include/base/cxx20_to_address.h, строка 33 · function

```
T * base::to_address(T * p)
```

AST · строки 33–37

```
34 Операция — static_assert(!std::is_function<T>::value, "Error: T must not be a function type.");
36 Возвращает p
```

<a id="sym-1988766"></a>

## base::to_address

Source/ThirdParty/WebRTC/5414/Include/base/cxx20_to_address.h, строка 40 · function

```
auto base::to_address(const Ptr & p)
```

AST с фрагментами · строки 40–46

```
41 Если (has_std_to_address<Ptr>::value)
42   Возвращает std::pointer_traits<Ptr>::to_address(p)
43 Иначе
44   Возвращает base::to_address(p.operator->())
```

<a id="sym-1988767"></a>

## base::debug::ThreadActivityAnalyzer::Snapshot::Snapshot

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_analyzer.h, строка 30 · prototype

```
base::debug::ThreadActivityAnalyzer::Snapshot::Snapshot()
```

Вхождение вызова · строки 30–30

```
30 В теле другой функции вызывается Snapshot(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1988768"></a>

## base::debug::ThreadActivityAnalyzer::Snapshot::~Snapshot

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_analyzer.h, строка 31 · prototype

```
base::debug::ThreadActivityAnalyzer::Snapshot::~Snapshot()
```

Реализация для этой записи пока не установлена.

<a id="sym-1988769"></a>

## base::debug::ThreadActivityAnalyzer::ThreadKey::ThreadKey

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_analyzer.h, строка 42 · function

```
base::debug::ThreadActivityAnalyzer::ThreadKey::ThreadKey(ProcessId pid,int64_t tid)
```

AST · строки 42–42

```
42 Инициализирует — : pid_(pid), tid_(tid)
42 Пустое тело функции.
```

<a id="sym-1988770"></a>

## base::debug::ThreadActivityAnalyzer::ThreadKey::operator <

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_analyzer.h, строка 44 · function

```
bool base::debug::ThreadActivityAnalyzer::ThreadKey::operator <(const ThreadKey & rhs) const
```

AST · строки 44–48

```
45 Если (pid_ != rhs.pid_)
46   Возвращает pid_ < rhs.pid_
47 Возвращает tid_ < rhs.tid_
```

<a id="sym-1988771"></a>

## base::debug::ThreadActivityAnalyzer::ThreadKey::operator ==

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_analyzer.h, строка 50 · function

```
bool base::debug::ThreadActivityAnalyzer::ThreadKey::operator ==(const ThreadKey & rhs) const
```

AST · строки 50–52

```
51 Возвращает (pid_ == rhs.pid_ && tid_ == rhs.tid_)
```

<a id="sym-1988772"></a>

## base::debug::ThreadActivityAnalyzer::ThreadActivityAnalyzer

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_analyzer.h, строка 61 · prototype

```
base::debug::ThreadActivityAnalyzer::ThreadActivityAnalyzer(const ThreadActivityTracker & tracker)
```

Комментарий исходника

```
Creates an analyzer for an existing activity |tracker|. A snapshot is taken
immediately and the tracker is not referenced again.
```

<a id="sym-1988773"></a>

## base::debug::ThreadActivityAnalyzer::ThreadActivityAnalyzer

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_analyzer.h, строка 66 · prototype

```
base::debug::ThreadActivityAnalyzer::ThreadActivityAnalyzer(void * base,size_t size)
```

Комментарий исходника

```
Creates an analyzer for a block of memory currently or previously in-use
by an activity-tracker. A snapshot is taken immediately and the memory
is not referenced again.
```

<a id="sym-1988774"></a>

## base::debug::ThreadActivityAnalyzer::ThreadActivityAnalyzer

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_analyzer.h, строка 71 · prototype

```
base::debug::ThreadActivityAnalyzer::ThreadActivityAnalyzer(PersistentMemoryAllocator * allocator,PersistentMemoryAllocator::Reference reference)
```

Комментарий исходника

```
Creates an analyzer for a block of memory held within a persistent-memory
|allocator| at the given |reference|. A snapshot is taken immediately and
the memory is not referenced again.
```

<a id="sym-1988775"></a>

## base::debug::ThreadActivityAnalyzer::ThreadActivityAnalyzer

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_analyzer.h, строка 74 · prototype

```
base::debug::ThreadActivityAnalyzer::ThreadActivityAnalyzer(const ThreadActivityAnalyzer &)
```

Явное объявление · строки 74–74

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1988776"></a>

## base::debug::ThreadActivityAnalyzer::operator =

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_analyzer.h, строка 75 · prototype

```
ThreadActivityAnalyzer & base::debug::ThreadActivityAnalyzer::operator =(const ThreadActivityAnalyzer &)
```

Явное объявление · строки 75–75

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1988777"></a>

## base::debug::ThreadActivityAnalyzer::~ThreadActivityAnalyzer

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_analyzer.h, строка 77 · prototype

```
base::debug::ThreadActivityAnalyzer::~ThreadActivityAnalyzer()
```

Реализация для этой записи пока не установлена.

<a id="sym-1988778"></a>

## base::debug::ThreadActivityAnalyzer::AddGlobalInformation

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_analyzer.h, строка 80 · prototype

```
void base::debug::ThreadActivityAnalyzer::AddGlobalInformation(GlobalActivityAnalyzer * global)
```

Комментарий исходника

```
Adds information from the global analyzer.
```

<a id="sym-1988779"></a>

## base::debug::ThreadActivityAnalyzer::IsValid

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_analyzer.h, строка 84 · function

```
bool base::debug::ThreadActivityAnalyzer::IsValid()
```

AST · строки 84–84

```
84 Возвращает activity_snapshot_valid_
```

<a id="sym-1988780"></a>

## base::debug::ThreadActivityAnalyzer::GetProcessId

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_analyzer.h, строка 87 · function

```
ProcessId base::debug::ThreadActivityAnalyzer::GetProcessId(int64_t * out_stamp=nullptr)
```

AST · строки 87–91

```
88 Если (out_stamp)
89   Записывает в *out_stamp значение activity_snapshot_.create_stamp
90 Возвращает activity_snapshot_.process_id
```

<a id="sym-1988781"></a>

## base::debug::ThreadActivityAnalyzer::GetThreadName

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_analyzer.h, строка 94 · function

```
const std::string & base::debug::ThreadActivityAnalyzer::GetThreadName()
```

Границы Ctags · строки 94–96

```
95 Возвращает activity_snapshot_.thread_name
```

<a id="sym-1988782"></a>

## base::debug::ThreadActivityAnalyzer::GetThreadKey

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_analyzer.h, строка 99 · function

```
ThreadKey base::debug::ThreadActivityAnalyzer::GetThreadKey()
```

Возвращает результат ThreadKey с аргументами activity_snapshot_.process_id, activity_snapshot_.thread_id. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–102

```
100 Возвращает ThreadKey(activity_snapshot_.process_id, activity_snapshot_.thread_id)
```

<a id="sym-1988783"></a>

## base::debug::ThreadActivityAnalyzer::activity_snapshot

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_analyzer.h, строка 104 · function

```
const Snapshot & base::debug::ThreadActivityAnalyzer::activity_snapshot()
```

Границы Ctags · строки 104–104

```
104 Возвращает activity_snapshot_
```

<a id="sym-1988784"></a>

## base::debug::GlobalActivityAnalyzer::GlobalActivityAnalyzer

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_analyzer.h, строка 138 · prototype

```
base::debug::GlobalActivityAnalyzer::GlobalActivityAnalyzer(std::unique_ptr<PersistentMemoryAllocator> allocator)
```

Комментарий исходника

```
Creates a global analyzer from a persistent memory allocator.
```

<a id="sym-1988785"></a>

## base::debug::GlobalActivityAnalyzer::GlobalActivityAnalyzer

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_analyzer.h, строка 141 · prototype

```
base::debug::GlobalActivityAnalyzer::GlobalActivityAnalyzer(const GlobalActivityAnalyzer &)
```

Явное объявление · строки 141–141

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1988786"></a>

## base::debug::GlobalActivityAnalyzer::operator =

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_analyzer.h, строка 142 · prototype

```
GlobalActivityAnalyzer & base::debug::GlobalActivityAnalyzer::operator =(const GlobalActivityAnalyzer &)
```

Явное объявление · строки 142–142

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1988787"></a>

## base::debug::GlobalActivityAnalyzer::~GlobalActivityAnalyzer

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_analyzer.h, строка 144 · prototype

```
base::debug::GlobalActivityAnalyzer::~GlobalActivityAnalyzer()
```

Реализация для этой записи пока не установлена.

<a id="sym-1988788"></a>

## base::debug::GlobalActivityAnalyzer::CreateWithAllocator

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_analyzer.h, строка 147 · prototype

```
std::unique_ptr<GlobalActivityAnalyzer> base::debug::GlobalActivityAnalyzer::CreateWithAllocator(std::unique_ptr<PersistentMemoryAllocator> allocator)
```

Комментарий исходника

```
Creates a global analyzer using a given persistent-memory |allocator|.
```

<a id="sym-1988789"></a>

## base::debug::GlobalActivityAnalyzer::CreateWithFile

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_analyzer.h, строка 153 · prototype

```
std::unique_ptr<GlobalActivityAnalyzer> base::debug::GlobalActivityAnalyzer::CreateWithFile(const FilePath & file_path)
```

Комментарий исходника

```
Creates a global analyzer using the contents of a file given in
|file_path|.
```

<a id="sym-1988790"></a>

## base::debug::GlobalActivityAnalyzer::CreateWithSharedMemory

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_analyzer.h, строка 158 · prototype

```
std::unique_ptr<GlobalActivityAnalyzer> base::debug::GlobalActivityAnalyzer::CreateWithSharedMemory(base::ReadOnlySharedMemoryMapping mapping)
```

Комментарий исходника

```
Like above but accesses an allocator in a mapped shared-memory segment.
```

<a id="sym-1988791"></a>

## base::debug::GlobalActivityAnalyzer::GetFirstProcess

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_analyzer.h, строка 168 · prototype

```
ProcessId base::debug::GlobalActivityAnalyzer::GetFirstProcess()
```

Комментарий исходника

```
Iterates over all known valid processes and returns their PIDs or zero
if there are no more. Calls to GetFirstProcess() will perform a global
snapshot in order to provide a relatively consistent state across the
future calls to GetNextProcess() and GetFirst/NextAnalyzer(). PIDs are
returned in the order they're found meaning that a first-launched
controlling process will be found first. Note, however, that space
freed by an exiting process may be re-used by a later process.
```

<a id="sym-1988792"></a>

## base::debug::GlobalActivityAnalyzer::GetNextProcess

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_analyzer.h, строка 169 · prototype

```
ProcessId base::debug::GlobalActivityAnalyzer::GetNextProcess()
```

Реализация для этой записи пока не установлена.

<a id="sym-1988793"></a>

## base::debug::GlobalActivityAnalyzer::GetFirstAnalyzer

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_analyzer.h, строка 177 · prototype

```
ThreadActivityAnalyzer * base::debug::GlobalActivityAnalyzer::GetFirstAnalyzer(ProcessId pid)
```

Комментарий исходника

```
Iterates over all known valid analyzers for the a given process or returns
null if there are no more.

GetFirstProcess() must be called first in order to capture a global
snapshot! Ownership stays with the global analyzer object and all existing
analyzer pointers are invalidated when GetFirstProcess() is called.
```

<a id="sym-1988794"></a>

## base::debug::GlobalActivityAnalyzer::GetNextAnalyzer

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_analyzer.h, строка 178 · prototype

```
ThreadActivityAnalyzer * base::debug::GlobalActivityAnalyzer::GetNextAnalyzer()
```

Реализация для этой записи пока не установлена.

<a id="sym-1988795"></a>

## base::debug::GlobalActivityAnalyzer::GetAnalyzerForThread

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_analyzer.h, строка 182 · prototype

```
ThreadActivityAnalyzer * base::debug::GlobalActivityAnalyzer::GetAnalyzerForThread(const ThreadKey & key)
```

Комментарий исходника

```
Gets the analyzer for a specific thread or null if there is none.
Ownership stays with the global analyzer object.
```

<a id="sym-1988796"></a>

## base::debug::GlobalActivityAnalyzer::GetUserDataSnapshot

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_analyzer.h, строка 185 · prototype

```
ActivityUserData::Snapshot base::debug::GlobalActivityAnalyzer::GetUserDataSnapshot(ProcessId pid,uint32_t ref,uint32_t id)
```

Комментарий исходника

```
Extract user data based on a reference and its identifier.
```

<a id="sym-1988797"></a>

## base::debug::GlobalActivityAnalyzer::GetProcessDataSnapshot

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_analyzer.h, строка 191 · prototype

```
const ActivityUserData::Snapshot & base::debug::GlobalActivityAnalyzer::GetProcessDataSnapshot(ProcessId pid)
```

Комментарий исходника

```
Extract the data for a specific process. An empty snapshot will be
returned if the process is not known.
```

<a id="sym-1988798"></a>

## base::debug::GlobalActivityAnalyzer::GetLogMessages

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_analyzer.h, строка 194 · prototype

```
std::vector<std::string> base::debug::GlobalActivityAnalyzer::GetLogMessages()
```

Комментарий исходника

```
Gets all log messages stored within.
```

<a id="sym-1988799"></a>

## base::debug::GlobalActivityAnalyzer::GetModules

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_analyzer.h, строка 199 · prototype

```
std::vector<GlobalActivityTracker::ModuleInfo> base::debug::GlobalActivityAnalyzer::GetModules(ProcessId pid)
```

Комментарий исходника

```
Gets modules corresponding to a pid. This pid must come from a call to
GetFirst/NextProcess. Only modules that were first registered prior to
GetFirstProcess's snapshot are returned.
```

<a id="sym-1988800"></a>

## base::debug::GlobalActivityAnalyzer::GetProgramLocationFromAddress

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_analyzer.h, строка 203 · prototype

```
ProgramLocation base::debug::GlobalActivityAnalyzer::GetProgramLocationFromAddress(uint64_t address)
```

Комментарий исходника

```
Gets the corresponding "program location" for a given "program counter".
This will return {0,0} if no mapping could be found.
```

<a id="sym-1988801"></a>

## base::debug::GlobalActivityAnalyzer::IsDataComplete

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_analyzer.h, строка 207 · prototype

```
bool base::debug::GlobalActivityAnalyzer::IsDataComplete() const
```

Комментарий исходника

```
Returns whether the data is complete. Data can be incomplete if the
recording size quota is hit.
```

<a id="sym-1988802"></a>

## base::debug::GlobalActivityAnalyzer::UserDataSnapshot::UserDataSnapshot

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_analyzer.h, строка 215 · prototype

```
base::debug::GlobalActivityAnalyzer::UserDataSnapshot::UserDataSnapshot()
```

Комментарий исходника

```
Complex class needs out-of-line ctor/dtor.
```

<a id="sym-1988803"></a>

## base::debug::GlobalActivityAnalyzer::UserDataSnapshot::UserDataSnapshot

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_analyzer.h, строка 216 · prototype

```
base::debug::GlobalActivityAnalyzer::UserDataSnapshot::UserDataSnapshot(const UserDataSnapshot & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1988804"></a>

## base::debug::GlobalActivityAnalyzer::UserDataSnapshot::UserDataSnapshot

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_analyzer.h, строка 217 · prototype

```
base::debug::GlobalActivityAnalyzer::UserDataSnapshot::UserDataSnapshot(UserDataSnapshot && rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1988805"></a>

## base::debug::GlobalActivityAnalyzer::UserDataSnapshot::~UserDataSnapshot

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_analyzer.h, строка 218 · prototype

```
base::debug::GlobalActivityAnalyzer::UserDataSnapshot::~UserDataSnapshot()
```

Реализация для этой записи пока не установлена.

<a id="sym-1988806"></a>

## base::debug::GlobalActivityAnalyzer::PrepareAllAnalyzers

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_analyzer.h, строка 226 · prototype

```
void base::debug::GlobalActivityAnalyzer::PrepareAllAnalyzers()
```

Комментарий исходника

```
Finds, creates, and indexes analyzers for all known processes and threads.
```

<a id="sym-1988807"></a>

## base::debug::OwningProcess::OwningProcess

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 65 · prototype

```
base::debug::OwningProcess::OwningProcess()
```

Реализация для этой записи пока не установлена.

<a id="sym-1988808"></a>

## base::debug::OwningProcess::~OwningProcess

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 66 · prototype

```
base::debug::OwningProcess::~OwningProcess()
```

Реализация для этой записи пока не установлена.

<a id="sym-1988809"></a>

## base::debug::OwningProcess::Release_Initialize

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 71 · prototype

```
void base::debug::OwningProcess::Release_Initialize(ProcessId pid=0)
```

Комментарий исходника

```
Initializes structure with the current process id and the current time.
These can uniquely identify a process. A unique non-zero data_id will be
set making it possible to tell using atomic reads if the data has changed.
```

<a id="sym-1988810"></a>

## base::debug::OwningProcess::SetOwningProcessIdForTesting

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 74 · prototype

```
void base::debug::OwningProcess::SetOwningProcessIdForTesting(ProcessId pid,int64_t stamp)
```

Комментарий исходника

```
Explicitly sets the process ID.
```

<a id="sym-1988811"></a>

## base::debug::OwningProcess::GetOwningProcessId

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 79 · prototype

```
bool base::debug::OwningProcess::GetOwningProcessId(const void * memory,ProcessId * out_id,int64_t * out_stamp)
```

Комментарий исходника

```
Gets the associated process ID, in native form, and the creation timestamp
from memory without loading the entire structure for analysis. This will
return false if no valid process ID is available.
```

<a id="sym-1988812"></a>

## base::debug::ActivityData::ForGeneric

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 135 · function

```
ActivityData base::debug::ActivityData::ForGeneric(uint32_t id,int32_t info)
```

AST · строки 135–140

```
136 Объявляет — ActivityData data;
137 Записывает в data.generic.id значение id
138 Записывает в data.generic.info значение info
139 Возвращает data
```

<a id="sym-1988813"></a>

## base::debug::ActivityData::ForTask

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 142 · function

```
ActivityData base::debug::ActivityData::ForTask(uint64_t sequence)
```

AST · строки 142–146

```
143 Объявляет — ActivityData data;
144 Записывает в data.task.sequence_id значение sequence
145 Возвращает data
```

<a id="sym-1988814"></a>

## base::debug::ActivityData::ForLock

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 148 · function

```
ActivityData base::debug::ActivityData::ForLock(const void * lock)
```

AST · строки 148–152

```
149 Объявляет — ActivityData data;
150 Записывает в data.lock.lock_address значение reinterpret_cast<uintptr_t>(lock)
151 Возвращает data
```

<a id="sym-1988815"></a>

## base::debug::ActivityData::ForEvent

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 154 · function

```
ActivityData base::debug::ActivityData::ForEvent(const void * event)
```

AST · строки 154–158

```
155 Объявляет — ActivityData data;
156 Записывает в data.event.event_address значение reinterpret_cast<uintptr_t>(event)
157 Возвращает data
```

<a id="sym-1988816"></a>

## base::debug::ActivityData::ForThread

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 160 · prototype

```
ActivityData base::debug::ActivityData::ForThread(const PlatformThreadHandle & handle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1988817"></a>

## base::debug::ActivityData::ForThread

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 161 · function

```
ActivityData base::debug::ActivityData::ForThread(const int64_t id)
```

AST · строки 161–165

```
162 Объявляет — ActivityData data;
163 Записывает в data.thread.thread_id значение id
164 Возвращает data
```

<a id="sym-1988818"></a>

## base::debug::ActivityData::ForProcess

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 167 · function

```
ActivityData base::debug::ActivityData::ForProcess(const ProcessId id)
```

AST · строки 167–171

```
168 Объявляет — ActivityData data;
169 Записывает в data.process.process_id значение static_cast<int64_t>(id)
170 Возвращает data
```

<a id="sym-1988819"></a>

## base::debug::ActivityData::ForException

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 173 · function

```
ActivityData base::debug::ActivityData::ForException(const uint32_t code)
```

AST · строки 173–177

```
174 Объявляет — ActivityData data;
175 Записывает в data.exception.code значение code
176 Возвращает data
```

<a id="sym-1988820"></a>

## base::debug::ActivityTrackerMemoryAllocator::ActivityTrackerMemoryAllocator

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 196 · prototype

```
base::debug::ActivityTrackerMemoryAllocator::ActivityTrackerMemoryAllocator(PersistentMemoryAllocator * allocator,uint32_t object_type,uint32_t object_free_type,size_t object_size,size_t cache_size,bool make_iterable)
```

Комментарий исходника

```
Creates a instance for allocating objects of a fixed |object_type|, a
corresponding |object_free| type, and the |object_size|. An internal
cache of the last |cache_size| released references will be kept for
quick future fetches. If |make_iterable| then allocated objects will
be marked "iterable" in the allocator.
```

<a id="sym-1988821"></a>

## base::debug::ActivityTrackerMemoryAllocator::ActivityTrackerMemoryAllocator

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 203 · prototype

```
base::debug::ActivityTrackerMemoryAllocator::ActivityTrackerMemoryAllocator(const ActivityTrackerMemoryAllocator &)
```

Явное объявление · строки 203–203

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1988822"></a>

## base::debug::ActivityTrackerMemoryAllocator::operator =

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 205 · prototype

```
ActivityTrackerMemoryAllocator & base::debug::ActivityTrackerMemoryAllocator::operator =(const ActivityTrackerMemoryAllocator &)
```

Явное объявление · строки 205–205

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1988823"></a>

## base::debug::ActivityTrackerMemoryAllocator::~ActivityTrackerMemoryAllocator

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 208 · prototype

```
base::debug::ActivityTrackerMemoryAllocator::~ActivityTrackerMemoryAllocator()
```

Реализация для этой записи пока не установлена.

<a id="sym-1988824"></a>

## base::debug::ActivityTrackerMemoryAllocator::GetObjectReference

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 212 · prototype

```
Reference base::debug::ActivityTrackerMemoryAllocator::GetObjectReference()
```

Комментарий исходника

```
Gets a reference to an object of the configured type. This can return
a null reference if it was not possible to allocate the memory.
```

<a id="sym-1988825"></a>

## base::debug::ActivityTrackerMemoryAllocator::ReleaseObjectReference

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 215 · prototype

```
void base::debug::ActivityTrackerMemoryAllocator::ReleaseObjectReference(Reference ref)
```

Комментарий исходника

```
Returns an object to the "free" pool.
```

<a id="sym-1988826"></a>

## base::debug::ActivityTrackerMemoryAllocator::GetAsObject

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 219 · function

```
T * base::debug::ActivityTrackerMemoryAllocator::GetAsObject(Reference ref)
```

AST · строки 219–221

```
220 Возвращает allocator_->GetAsObject<T>(ref)
```

<a id="sym-1988827"></a>

## base::debug::ActivityTrackerMemoryAllocator::GetAsArray

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 225 · function

```
T * base::debug::ActivityTrackerMemoryAllocator::GetAsArray(Reference ref,size_t count)
```

AST · строки 225–227

```
226 Возвращает allocator_->GetAsArray<T>(ref, object_type_, count)
```

<a id="sym-1988828"></a>

## base::debug::ActivityTrackerMemoryAllocator::cache_used

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 230 · function

```
size_t base::debug::ActivityTrackerMemoryAllocator::cache_used() const
```

AST · строки 230–230

```
230 Возвращает cache_used_
```

<a id="sym-1988829"></a>

## base::debug::Activity::FillFrom

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 342 · prototype

```
void base::debug::Activity::FillFrom(Activity * activity,const void * program_counter,const void * origin,Type type,const ActivityData & data)
```

Реализация для этой записи пока не установлена.

<a id="sym-1988830"></a>

## base::debug::ActivityUserData::TypedValue::TypedValue

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 373 · prototype

```
base::debug::ActivityUserData::TypedValue::TypedValue()
```

Вхождение вызова · строки 373–373

```
373 В теле другой функции вызывается TypedValue(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1988831"></a>

## base::debug::ActivityUserData::TypedValue::TypedValue

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 374 · prototype

```
base::debug::ActivityUserData::TypedValue::TypedValue(const TypedValue & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1988832"></a>

## base::debug::ActivityUserData::TypedValue::~TypedValue

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 375 · prototype

```
base::debug::ActivityUserData::TypedValue::~TypedValue()
```

Реализация для этой записи пока не установлена.

<a id="sym-1988833"></a>

## base::debug::ActivityUserData::TypedValue::type

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 377 · function

```
ValueType base::debug::ActivityUserData::TypedValue::type() const
```

AST · строки 377–377

```
377 Возвращает type_
```

<a id="sym-1988834"></a>

## base::debug::ActivityUserData::TypedValue::Get

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 380 · prototype

```
StringPiece base::debug::ActivityUserData::TypedValue::Get() const
```

Комментарий исходника

```
These methods return the extracted value in the correct format.
```

<a id="sym-1988835"></a>

## base::debug::ActivityUserData::TypedValue::GetString

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 381 · prototype

```
StringPiece base::debug::ActivityUserData::TypedValue::GetString() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1988836"></a>

## base::debug::ActivityUserData::TypedValue::GetBool

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 382 · prototype

```
bool base::debug::ActivityUserData::TypedValue::GetBool() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1988837"></a>

## base::debug::ActivityUserData::TypedValue::GetChar

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 383 · prototype

```
char base::debug::ActivityUserData::TypedValue::GetChar() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1988838"></a>

## base::debug::ActivityUserData::TypedValue::GetInt

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 384 · prototype

```
int64_t base::debug::ActivityUserData::TypedValue::GetInt() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1988839"></a>

## base::debug::ActivityUserData::TypedValue::GetUint

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 385 · prototype

```
uint64_t base::debug::ActivityUserData::TypedValue::GetUint() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1988840"></a>

## base::debug::ActivityUserData::TypedValue::GetReference

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 395 · prototype

```
StringPiece base::debug::ActivityUserData::TypedValue::GetReference() const
```

Комментарий исходника

```
These methods return references to process memory as originally provided
to corresponding Set calls. USE WITH CAUTION! There is no guarantee that
the referenced memory is assessible or useful.  It's possible that:
- the memory was free'd and reallocated for a different purpose
- the memory has been released back to the OS
- the memory belongs to a different process's address space
Dereferencing the returned StringPiece when the memory is not accessible
will cause the program to SEGV!
```

<a id="sym-1988841"></a>

## base::debug::ActivityUserData::TypedValue::GetStringReference

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 396 · prototype

```
StringPiece base::debug::ActivityUserData::TypedValue::GetStringReference() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1988842"></a>

## base::debug::ActivityUserData::ActivityUserData

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 411 · prototype

```
base::debug::ActivityUserData::ActivityUserData()
```

Комментарий исходника

```
Initialize the object either as a "sink" that just accepts and discards
data or an active one that writes to a given (zeroed) memory block.
```

<a id="sym-1988843"></a>

## base::debug::ActivityUserData::ActivityUserData

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 412 · prototype

```
base::debug::ActivityUserData::ActivityUserData(void * memory,size_t size,ProcessId pid=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1988844"></a>

## base::debug::ActivityUserData::ActivityUserData

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 414 · prototype

```
base::debug::ActivityUserData::ActivityUserData(const ActivityUserData &)
```

Явное объявление · строки 414–414

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1988845"></a>

## base::debug::ActivityUserData::operator =

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 415 · prototype

```
ActivityUserData & base::debug::ActivityUserData::operator =(const ActivityUserData &)
```

Явное объявление · строки 415–415

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1988846"></a>

## base::debug::ActivityUserData::~ActivityUserData

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 417 · prototype

```
base::debug::ActivityUserData::~ActivityUserData()
```

Реализация для этой записи пока не установлена.

<a id="sym-1988847"></a>

## base::debug::ActivityUserData::id

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 422 · function

```
uint32_t base::debug::ActivityUserData::id() const
```

AST · строки 422–424

```
423 Возвращает header_ ? header_->owner.data_id.load(std::memory_order_relaxed) : 0
```

<a id="sym-1988848"></a>

## base::debug::ActivityUserData::Set

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 442 · function

```
void base::debug::ActivityUserData::Set(StringPiece name,const void * memory,size_t size)
```

Передаёт управление Set с аргументами name, RAW_VALUE, memory, size. Сам вызов записан как отдельная инструкция.

AST · строки 442–444

```
443 Вызывает Set(name, RAW_VALUE, memory, size)
```

<a id="sym-1988849"></a>

## base::debug::ActivityUserData::SetString

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 445 · function

```
void base::debug::ActivityUserData::SetString(StringPiece name,StringPiece value)
```

AST · строки 445–447

```
446 Вызывает Set(name, STRING_VALUE, value.data(), value.length())
```

<a id="sym-1988850"></a>

## base::debug::ActivityUserData::SetString

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 448 · function

```
void base::debug::ActivityUserData::SetString(StringPiece name,StringPiece16 value)
```

AST · строки 448–450

```
449 Вызывает SetString(name, UTF16ToUTF8(value))
```

<a id="sym-1988851"></a>

## base::debug::ActivityUserData::SetBool

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 451 · function

```
std::atomic<bool> * base::debug::ActivityUserData::SetBool(StringPiece name,bool value)
```

AST · строки 451–455

```
452 Объявляет — char cvalue = value ? 1 : 0;
453 Объявляет — void* addr = Set(name, BOOL_VALUE, &cvalue, sizeof(cvalue));
454 Возвращает reinterpret_cast<std::atomic<bool>*>(addr)
```

<a id="sym-1988852"></a>

## base::debug::ActivityUserData::SetChar

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 456 · function

```
std::atomic<char> * base::debug::ActivityUserData::SetChar(StringPiece name,char value)
```

AST · строки 456–459

```
457 Объявляет — void* addr = Set(name, CHAR_VALUE, &value, sizeof(value));
458 Возвращает reinterpret_cast<std::atomic<char>*>(addr)
```

<a id="sym-1988853"></a>

## base::debug::ActivityUserData::SetInt

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 460 · function

```
std::atomic<int64_t> * base::debug::ActivityUserData::SetInt(StringPiece name,int64_t value)
```

AST · строки 460–463

```
461 Объявляет — void* addr = Set(name, SIGNED_VALUE, &value, sizeof(value));
462 Возвращает reinterpret_cast<std::atomic<int64_t>*>(addr)
```

<a id="sym-1988854"></a>

## base::debug::ActivityUserData::SetUint

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 464 · function

```
std::atomic<uint64_t> * base::debug::ActivityUserData::SetUint(StringPiece name,uint64_t value)
```

AST · строки 464–467

```
465 Объявляет — void* addr = Set(name, UNSIGNED_VALUE, &value, sizeof(value));
466 Возвращает reinterpret_cast<std::atomic<uint64_t>*>(addr)
```

<a id="sym-1988855"></a>

## base::debug::ActivityUserData::SetReference

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 473 · function

```
void base::debug::ActivityUserData::SetReference(StringPiece name,const void * memory,size_t size)
```

Передаёт управление SetReference с аргументами name, RAW_VALUE_REFERENCE, memory, size. Сам вызов записан как отдельная инструкция.

AST · строки 473–475

```
474 Вызывает SetReference(name, RAW_VALUE_REFERENCE, memory, size)
```

<a id="sym-1988856"></a>

## base::debug::ActivityUserData::SetStringReference

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 476 · function

```
void base::debug::ActivityUserData::SetStringReference(StringPiece name,StringPiece value)
```

AST · строки 476–478

```
477 Вызывает SetReference(name, STRING_VALUE_REFERENCE, value.data(), value.length())
```

<a id="sym-1988857"></a>

## base::debug::ActivityUserData::CreateSnapshot

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 485 · prototype

```
bool base::debug::ActivityUserData::CreateSnapshot(Snapshot * output_snapshot) const
```

Комментарий исходника

```
Creates a snapshot of the key/value pairs contained within. The returned
data will be fixed, independent of whatever changes afterward. There is
some protection against concurrent modification. This will return false
if the data is invalid or if a complete overwrite of the contents is
detected.
```

<a id="sym-1988858"></a>

## base::debug::ActivityUserData::GetBaseAddress

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 488 · prototype

```
const void * base::debug::ActivityUserData::GetBaseAddress() const
```

Комментарий исходника

```
Gets the base memory address used for storing data.
```

<a id="sym-1988859"></a>

## base::debug::ActivityUserData::SetOwningProcessIdForTesting

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 491 · prototype

```
void base::debug::ActivityUserData::SetOwningProcessIdForTesting(ProcessId pid,int64_t stamp)
```

Комментарий исходника

```
Explicitly sets the process ID.
```

<a id="sym-1988860"></a>

## base::debug::ActivityUserData::GetOwningProcessId

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 496 · prototype

```
bool base::debug::ActivityUserData::GetOwningProcessId(const void * memory,ProcessId * out_id,int64_t * out_stamp)
```

Комментарий исходника

```
Gets the associated process ID, in native form, and the creation timestamp
from tracker memory without loading the entire structure for analysis. This
will return false if no valid process ID is available.
```

<a id="sym-1988861"></a>

## base::debug::ActivityUserData::Set

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 501 · prototype

```
void * base::debug::ActivityUserData::Set(StringPiece name,ValueType type,const void * memory,size_t size)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 446](symbols-1989.md#sym-1988849)

<a id="sym-1988862"></a>

## base::debug::ActivityUserData::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 507 · prototype

```
base::debug::ActivityUserData::FRIEND_TEST_ALL_PREFIXES(ActivityTrackerTest,UserDataTest)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-1988863"></a>

## base::debug::ActivityUserData::MemoryHeader::MemoryHeader

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 513 · prototype

```
base::debug::ActivityUserData::MemoryHeader::MemoryHeader()
```

Реализация для этой записи пока не установлена.

<a id="sym-1988864"></a>

## base::debug::ActivityUserData::MemoryHeader::~MemoryHeader

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 514 · prototype

```
base::debug::ActivityUserData::MemoryHeader::~MemoryHeader()
```

Реализация для этой записи пока не установлена.

<a id="sym-1988865"></a>

## base::debug::ActivityUserData::FieldHeader::FieldHeader

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 521 · prototype

```
base::debug::ActivityUserData::FieldHeader::FieldHeader()
```

Реализация для этой записи пока не установлена.

<a id="sym-1988866"></a>

## base::debug::ActivityUserData::FieldHeader::~FieldHeader

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 522 · prototype

```
base::debug::ActivityUserData::FieldHeader::~FieldHeader()
```

Реализация для этой записи пока не установлена.

<a id="sym-1988867"></a>

## base::debug::ActivityUserData::ValueInfo::ValueInfo

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 539 · prototype

```
base::debug::ActivityUserData::ValueInfo::ValueInfo()
```

Реализация для этой записи пока не установлена.

<a id="sym-1988868"></a>

## base::debug::ActivityUserData::ValueInfo::ValueInfo

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 540 · prototype

```
base::debug::ActivityUserData::ValueInfo::ValueInfo(ValueInfo &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-1988869"></a>

## base::debug::ActivityUserData::ValueInfo::~ValueInfo

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 541 · prototype

```
base::debug::ActivityUserData::ValueInfo::~ValueInfo()
```

Реализация для этой записи пока не установлена.

<a id="sym-1988870"></a>

## base::debug::ActivityUserData::SetReference

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 551 · prototype

```
void base::debug::ActivityUserData::SetReference(StringPiece name,ValueType type,const void * memory,size_t size)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 477](symbols-1989.md#sym-1988856)

<a id="sym-1988871"></a>

## base::debug::ActivityUserData::ImportExistingData

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 561 · prototype

```
void base::debug::ActivityUserData::ImportExistingData() const
```

Комментарий исходника

```
Loads any data already in the memory segment. This allows for accessing
records created previously. If this detects that the underlying data has
gone away (cleared by another thread/process), it will invalidate all the
data in this object and turn it into simple "sink" with no values to
return.
```

<a id="sym-1988872"></a>

## base::debug::ThreadActivityTracker::Snapshot::Snapshot

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 608 · prototype

```
base::debug::ThreadActivityTracker::Snapshot::Snapshot()
```

Комментарий исходника

```
Explicit constructor/destructor are needed because of complex types
with non-trivial default constructors and destructors.
```

<a id="sym-1988873"></a>

## base::debug::ThreadActivityTracker::Snapshot::~Snapshot

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 609 · prototype

```
base::debug::ThreadActivityTracker::Snapshot::~Snapshot()
```

Реализация для этой записи пока не установлена.

<a id="sym-1988874"></a>

## base::debug::ThreadActivityTracker::ScopedActivity::ScopedActivity

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 643 · prototype

```
base::debug::ThreadActivityTracker::ScopedActivity::ScopedActivity(ThreadActivityTracker * tracker,const void * program_counter,const void * origin,Activity::Type type,const ActivityData & data)
```

Вхождение вызова · строки 643–647

```
643 В теле другой функции вызывается ScopedActivity(ThreadActivityTracker* tracker, const void* program_counter, const void* origin, Activity::Type type, const ActivityData& data). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1988875"></a>

## base::debug::ThreadActivityTracker::ScopedActivity::ScopedActivity

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 649 · prototype

```
base::debug::ThreadActivityTracker::ScopedActivity::ScopedActivity(const ScopedActivity &)
```

Явное объявление · строки 649–649

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1988876"></a>

## base::debug::ThreadActivityTracker::ScopedActivity::operator =

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 650 · prototype

```
ScopedActivity & base::debug::ThreadActivityTracker::ScopedActivity::operator =(const ScopedActivity &)
```

Явное объявление · строки 650–650

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1988877"></a>

## base::debug::ThreadActivityTracker::ScopedActivity::~ScopedActivity

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 652 · prototype

```
base::debug::ThreadActivityTracker::ScopedActivity::~ScopedActivity()
```

Реализация для этой записи пока не установлена.

<a id="sym-1988878"></a>

## base::debug::ThreadActivityTracker::ScopedActivity::IsRecorded

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 657 · prototype

```
bool base::debug::ThreadActivityTracker::ScopedActivity::IsRecorded()
```

Комментарий исходника

```
Indicates if this activity is actually being recorded. It may not be if
(a) activity tracking is not enabled globally or
(b) there was insufficient stack space to hold it.
```

<a id="sym-1988879"></a>

## base::debug::ThreadActivityTracker::ScopedActivity::ChangeTypeAndData

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 660 · prototype

```
void base::debug::ThreadActivityTracker::ScopedActivity::ChangeTypeAndData(Activity::Type type,const ActivityData & data)
```

Комментарий исходника

```
Changes some basic metadata about the activity.
```

<a id="sym-1988880"></a>

## base::debug::ThreadActivityTracker::ThreadActivityTracker

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 674 · prototype

```
base::debug::ThreadActivityTracker::ThreadActivityTracker(void * base,size_t size)
```

Комментарий исходника

```
A ThreadActivityTracker runs on top of memory that is managed externally.
It must be large enough for the internal header and a few Activity
blocks. See SizeForStackDepth().
```

<a id="sym-1988881"></a>

## base::debug::ThreadActivityTracker::ThreadActivityTracker

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 676 · prototype

```
base::debug::ThreadActivityTracker::ThreadActivityTracker(const ThreadActivityTracker &)
```

Явное объявление · строки 676–676

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1988882"></a>

## base::debug::ThreadActivityTracker::operator =

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 677 · prototype

```
ThreadActivityTracker & base::debug::ThreadActivityTracker::operator =(const ThreadActivityTracker &)
```

Явное объявление · строки 677–677

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1988883"></a>

## base::debug::ThreadActivityTracker::~ThreadActivityTracker

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 679 · prototype

```
base::debug::ThreadActivityTracker::~ThreadActivityTracker()
```

Реализация для этой записи пока не установлена.

<a id="sym-1988884"></a>

## base::debug::ThreadActivityTracker::PushActivity

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 686 · prototype

```
ActivityId base::debug::ThreadActivityTracker::PushActivity(const void * program_counter,const void * origin,Activity::Type type,const ActivityData & data)
```

Комментарий исходника

```
Indicates that an activity has started from a given |origin| address in
the code, though it can be null if the creator's address is not known.
The |type| and |data| describe the activity. |program_counter| should be
the result of GetProgramCounter() where push is called. Returned is an
ID that can be used to adjust the pushed activity.
```

<a id="sym-1988885"></a>

## base::debug::ThreadActivityTracker::PushActivity

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 694 · function

```
ALWAYS_INLINE ActivityId base::debug::ThreadActivityTracker::PushActivity(const void * origin,Activity::Type type,const ActivityData & data)
```

AST · строки 694–698

```
697 Возвращает PushActivity(GetProgramCounter(), origin, type, data)
```

<a id="sym-1988886"></a>

## base::debug::ThreadActivityTracker::ChangeActivity

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 707 · prototype

```
void base::debug::ThreadActivityTracker::ChangeActivity(ActivityId id,Activity::Type type,const ActivityData & data)
```

Комментарий исходника

```
Changes the activity |type| and |data| of the top-most entry on the stack.
This is useful if the information has changed and it is desireable to
track that change without creating a new stack entry. If the type is
ACT_NULL or the data is kNullActivityData then that value will remain
unchanged. The type, if changed, must remain in the same category.
Changing both is not atomic so a snapshot operation could occur between
the update of |type| and |data| or between update of |data| fields.
```

<a id="sym-1988887"></a>

## base::debug::ThreadActivityTracker::PopActivity

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 712 · prototype

```
void base::debug::ThreadActivityTracker::PopActivity(ActivityId id)
```

Комментарий исходника

```
Indicates that an activity has completed.
```

<a id="sym-1988888"></a>

## base::debug::ThreadActivityTracker::IsRecorded

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 715 · prototype

```
bool base::debug::ThreadActivityTracker::IsRecorded(ActivityId id)
```

Комментарий исходника

```
Indicates if an activity is actually being recorded.
```

<a id="sym-1988889"></a>

## base::debug::ThreadActivityTracker::GetUserData

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 718 · prototype

```
std::unique_ptr<ActivityUserData> base::debug::ThreadActivityTracker::GetUserData(ActivityId id,ActivityTrackerMemoryAllocator * allocator)
```

Комментарий исходника

```
Sets the user-data information for an activity.
```

<a id="sym-1988890"></a>

## base::debug::ThreadActivityTracker::HasUserData

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 724 · prototype

```
bool base::debug::ThreadActivityTracker::HasUserData(ActivityId id)
```

Комментарий исходника

```
Returns if there is true use-data associated with a given ActivityId since
it's possible than any returned object is just a sink.
```

<a id="sym-1988891"></a>

## base::debug::ThreadActivityTracker::ReleaseUserData

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 727 · prototype

```
void base::debug::ThreadActivityTracker::ReleaseUserData(ActivityId id,ActivityTrackerMemoryAllocator * allocator)
```

Комментарий исходника

```
Release the user-data information for an activity.
```

<a id="sym-1988892"></a>

## base::debug::ThreadActivityTracker::RecordExceptionActivity

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 731 · prototype

```
void base::debug::ThreadActivityTracker::RecordExceptionActivity(const void * program_counter,const void * origin,Activity::Type type,const ActivityData & data)
```

Комментарий исходника

```
Save an exception. |origin| is the location of the exception.
```

<a id="sym-1988893"></a>

## base::debug::ThreadActivityTracker::IsValid

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 738 · prototype

```
bool base::debug::ThreadActivityTracker::IsValid() const
```

Комментарий исходника

```
Returns whether the current data is valid or not. It is not valid if
corruption has been detected in the header or other data structures.
```

<a id="sym-1988894"></a>

## base::debug::ThreadActivityTracker::CreateSnapshot

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 744 · prototype

```
bool base::debug::ThreadActivityTracker::CreateSnapshot(Snapshot * output_snapshot) const
```

Комментарий исходника

```
Gets a copy of the tracker contents for analysis. Returns false if a
snapshot was not possible, perhaps because the data is not valid; the
contents of |output_snapshot| are undefined in that case. The current
implementation does not support concurrent snapshot operations.
```

<a id="sym-1988895"></a>

## base::debug::ThreadActivityTracker::GetBaseAddress

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 747 · prototype

```
const void * base::debug::ThreadActivityTracker::GetBaseAddress()
```

Комментарий исходника

```
Gets the base memory address used for storing data.
```

<a id="sym-1988896"></a>

## base::debug::ThreadActivityTracker::GetDataVersionForTesting

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 751 · prototype

```
uint32_t base::debug::ThreadActivityTracker::GetDataVersionForTesting()
```

Комментарий исходника

```
Access the "data version" value so tests can determine if an activity
was pushed and popped in a single call.
```

<a id="sym-1988897"></a>

## base::debug::ThreadActivityTracker::SetOwningProcessIdForTesting

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 754 · prototype

```
void base::debug::ThreadActivityTracker::SetOwningProcessIdForTesting(ProcessId pid,int64_t stamp)
```

Комментарий исходника

```
Explicitly sets the process ID.
```

<a id="sym-1988898"></a>

## base::debug::ThreadActivityTracker::GetOwningProcessId

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 759 · prototype

```
bool base::debug::ThreadActivityTracker::GetOwningProcessId(const void * memory,ProcessId * out_id,int64_t * out_stamp)
```

Комментарий исходника

```
Gets the associated process ID, in native form, and the creation timestamp
from tracker memory without loading the entire structure for analysis. This
will return false if no valid process ID is available.
```

<a id="sym-1988899"></a>

## base::debug::ThreadActivityTracker::SizeForStackDepth

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 765 · prototype

```
size_t base::debug::ThreadActivityTracker::SizeForStackDepth(int stack_depth)
```

Комментарий исходника

```
Calculates the memory size required for a given stack depth, including
the internal header structure for the stack.
```

<a id="sym-1988900"></a>

## base::debug::ThreadActivityTracker::CalledOnValidThread

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 770 · prototype

```
bool base::debug::ThreadActivityTracker::CalledOnValidThread()
```

Реализация для этой записи пока не установлена.

<a id="sym-1988901"></a>

## base::debug::ThreadActivityTracker::CreateUserDataForActivity

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 772 · prototype

```
std::unique_ptr<ActivityUserData> base::debug::ThreadActivityTracker::CreateUserDataForActivity(Activity * activity,ActivityTrackerMemoryAllocator * allocator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1988902"></a>

## base::debug::GlobalActivityTracker::ModuleInfo::ModuleInfo

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 844 · prototype

```
base::debug::GlobalActivityTracker::ModuleInfo::ModuleInfo()
```

Вхождение вызова · строки 844–844

```
844 В теле другой функции вызывается ModuleInfo(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1988903"></a>

## base::debug::GlobalActivityTracker::ModuleInfo::ModuleInfo

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 845 · prototype

```
base::debug::GlobalActivityTracker::ModuleInfo::ModuleInfo(ModuleInfo && rhs)
```

Вхождение вызова · строки 845–845

```
845 В теле другой функции вызывается ModuleInfo(ModuleInfo&& rhs). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1988904"></a>

## base::debug::GlobalActivityTracker::ModuleInfo::ModuleInfo

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 846 · prototype

```
base::debug::GlobalActivityTracker::ModuleInfo::ModuleInfo(const ModuleInfo & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1988905"></a>

## base::debug::GlobalActivityTracker::ModuleInfo::~ModuleInfo

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 847 · prototype

```
base::debug::GlobalActivityTracker::ModuleInfo::~ModuleInfo()
```

Реализация для этой записи пока не установлена.

<a id="sym-1988906"></a>

## base::debug::GlobalActivityTracker::ModuleInfo::operator =

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 849 · prototype

```
ModuleInfo & base::debug::GlobalActivityTracker::ModuleInfo::operator =(ModuleInfo && rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1988907"></a>

## base::debug::GlobalActivityTracker::ModuleInfo::operator =

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 850 · prototype

```
ModuleInfo & base::debug::GlobalActivityTracker::ModuleInfo::operator =(const ModuleInfo & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1988908"></a>

## base::debug::GlobalActivityTracker::ScopedThreadActivity::ScopedThreadActivity

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 873 · prototype

```
base::debug::GlobalActivityTracker::ScopedThreadActivity::ScopedThreadActivity(const void * program_counter,const void * origin,Activity::Type type,const ActivityData & data,bool lock_allowed)
```

Вхождение вызова · строки 873–877

```
873 В теле другой функции вызывается ScopedThreadActivity(const void* program_counter, const void* origin, Activity::Type type, const ActivityData& data, bool lock_allowed). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1988909"></a>

## base::debug::GlobalActivityTracker::ScopedThreadActivity::ScopedThreadActivity

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 879 · prototype

```
base::debug::GlobalActivityTracker::ScopedThreadActivity::ScopedThreadActivity(const ScopedThreadActivity &)
```

Явное объявление · строки 879–879

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1988910"></a>

## base::debug::GlobalActivityTracker::ScopedThreadActivity::operator =

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 880 · prototype

```
ScopedThreadActivity & base::debug::GlobalActivityTracker::ScopedThreadActivity::operator =(const ScopedThreadActivity &)
```

Явное объявление · строки 880–880

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1988911"></a>

## base::debug::GlobalActivityTracker::ScopedThreadActivity::~ScopedThreadActivity

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 882 · prototype

```
base::debug::GlobalActivityTracker::ScopedThreadActivity::~ScopedThreadActivity()
```

Реализация для этой записи пока не установлена.

<a id="sym-1988912"></a>

## base::debug::GlobalActivityTracker::ScopedThreadActivity::user_data

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 885 · prototype

```
ActivityUserData & base::debug::GlobalActivityTracker::ScopedThreadActivity::user_data()
```

Комментарий исходника

```
Returns an object for manipulating user data.
```

<a id="sym-1988913"></a>

## base::debug::GlobalActivityTracker::ScopedThreadActivity::GetOrCreateTracker

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 893 · function

```
ThreadActivityTracker * base::debug::GlobalActivityTracker::ScopedThreadActivity::GetOrCreateTracker(bool lock_allowed)
```

AST · строки 893–902

```
894 Объявляет — GlobalActivityTracker* global_tracker = Get();
895 Если (!global_tracker)
896   Возвращает nullptr
898 Если (lock_allowed)
899   Возвращает global_tracker->GetOrCreateTrackerForCurrentThread()
900 Иначе
901   Возвращает global_tracker->GetTrackerForCurrentThread()
```

<a id="sym-1988914"></a>

## base::debug::GlobalActivityTracker::GlobalActivityTracker

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 908 · prototype

```
base::debug::GlobalActivityTracker::GlobalActivityTracker(const GlobalActivityTracker &)
```

Явное объявление · строки 908–908

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1988915"></a>

## base::debug::GlobalActivityTracker::operator =

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 909 · prototype

```
GlobalActivityTracker & base::debug::GlobalActivityTracker::operator =(const GlobalActivityTracker &)
```

Явное объявление · строки 909–909

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1988916"></a>

## base::debug::GlobalActivityTracker::~GlobalActivityTracker

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 911 · prototype

```
base::debug::GlobalActivityTracker::~GlobalActivityTracker()
```

Реализация для этой записи пока не установлена.

<a id="sym-1988917"></a>

## base::debug::GlobalActivityTracker::CreateWithAllocator

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 918 · prototype

```
void base::debug::GlobalActivityTracker::CreateWithAllocator(std::unique_ptr<PersistentMemoryAllocator> allocator,int stack_depth,ProcessId process_id)
```

Комментарий исходника

```
Creates a global tracker using a given persistent-memory |allocator| and
providing the given |stack_depth| to each thread tracker it manages. The
created object is activated so tracking will begin immediately upon return.
The |process_id| can be zero to get it from the OS but is taken for testing
purposes.
```

<a id="sym-1988918"></a>

## base::debug::GlobalActivityTracker::CreateWithFile

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 928 · prototype

```
bool base::debug::GlobalActivityTracker::CreateWithFile(const FilePath & file_path,size_t size,uint64_t id,StringPiece name,int stack_depth)
```

Комментарий исходника

```
Like above but internally creates an allocator around a disk file with
the specified |size| at the given |file_path|. Any existing file will be
overwritten. The |id| and |name| are arbitrary and stored in the allocator
for reference by whatever process reads it. Returns true if successful.
```

<a id="sym-1988919"></a>

## base::debug::GlobalActivityTracker::CreateWithLocalMemory

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 938 · prototype

```
bool base::debug::GlobalActivityTracker::CreateWithLocalMemory(size_t size,uint64_t id,StringPiece name,int stack_depth,ProcessId process_id)
```

Комментарий исходника

```
Like above but internally creates an allocator using local heap memory of
the specified size. This is used primarily for unit tests. The |process_id|
can be zero to get it from the OS but is taken for testing purposes.
```

<a id="sym-1988920"></a>

## base::debug::GlobalActivityTracker::CreateWithSharedMemory

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 946 · prototype

```
bool base::debug::GlobalActivityTracker::CreateWithSharedMemory(base::WritableSharedMemoryMapping mapping,uint64_t id,StringPiece name,int stack_depth)
```

Комментарий исходника

```
Like above but internally creates an allocator using a shared-memory
segment that is already mapped into the local memory space.
```

<a id="sym-1988921"></a>

## base::debug::GlobalActivityTracker::Get

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 952 · function

```
GlobalActivityTracker * base::debug::GlobalActivityTracker::Get()
```

Возвращает результат g_tracker_.load с аргументами std::memory_order_acquire. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 952–954

```
953 Возвращает g_tracker_.load(std::memory_order_acquire)
```

<a id="sym-1988922"></a>

## base::debug::GlobalActivityTracker::SetForTesting

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 957 · prototype

```
void base::debug::GlobalActivityTracker::SetForTesting(std::unique_ptr<GlobalActivityTracker> tracker)
```

Комментарий исходника

```
Sets the global activity-tracker for testing purposes.
```

<a id="sym-1988923"></a>

## base::debug::GlobalActivityTracker::ReleaseForTesting

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 963 · prototype

```
std::unique_ptr<GlobalActivityTracker> base::debug::GlobalActivityTracker::ReleaseForTesting()
```

Комментарий исходника

```
This access to the persistent allocator is only for testing; it extracts
the global tracker completely. All tracked threads must exit before
calling this. Tracking for the current thread will be automatically
stopped.
```

<a id="sym-1988924"></a>

## base::debug::GlobalActivityTracker::IsEnabled

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 966 · function

```
bool base::debug::GlobalActivityTracker::IsEnabled()
```

AST · строки 966–966

```
966 Возвращает Get() != nullptr
```

<a id="sym-1988925"></a>

## base::debug::GlobalActivityTracker::allocator

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 971 · function

```
PersistentMemoryAllocator * base::debug::GlobalActivityTracker::allocator()
```

Возвращает результат allocator_.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 971–971

```
971 Возвращает allocator_.get()
```

<a id="sym-1988926"></a>

## base::debug::GlobalActivityTracker::GetTrackerForCurrentThread

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 977 · function

```
ThreadActivityTracker * base::debug::GlobalActivityTracker::GetTrackerForCurrentThread()
```

AST · строки 977–983

```
979 Если (base::ThreadLocalStorage::HasBeenDestroyed())
980   Возвращает nullptr
982 Возвращает this_thread_tracker_.Get()
```

<a id="sym-1988927"></a>

## base::debug::GlobalActivityTracker::GetOrCreateTrackerForCurrentThread

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 988 · function

```
ThreadActivityTracker * base::debug::GlobalActivityTracker::GetOrCreateTrackerForCurrentThread()
```

AST · строки 988–993

```
989 Объявляет — ThreadActivityTracker* tracker = GetTrackerForCurrentThread();
990 Если (tracker)
991   Возвращает tracker
992 Возвращает CreateTrackerForCurrentThread()
```

<a id="sym-1988928"></a>

## base::debug::GlobalActivityTracker::CreateTrackerForCurrentThread

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 996 · prototype

```
ThreadActivityTracker * base::debug::GlobalActivityTracker::CreateTrackerForCurrentThread()
```

Комментарий исходника

```
Creates an activity-tracker for the current thread.
```

<a id="sym-1988929"></a>

## base::debug::GlobalActivityTracker::ReleaseTrackerForCurrentThreadForTesting

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 999 · prototype

```
void base::debug::GlobalActivityTracker::ReleaseTrackerForCurrentThreadForTesting()
```

Комментарий исходника

```
Releases the activity-tracker for the current thread (for testing only).
```

<a id="sym-1988930"></a>

## base::debug::GlobalActivityTracker::SetBackgroundTaskRunner

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 1002 · prototype

```
void base::debug::GlobalActivityTracker::SetBackgroundTaskRunner(const scoped_refptr<SequencedTaskRunner> & runner)
```

Комментарий исходника

```
Sets a task-runner that can be used for background work.
```

<a id="sym-1988931"></a>

## base::debug::GlobalActivityTracker::SetProcessExitCallback

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 1006 · prototype

```
void base::debug::GlobalActivityTracker::SetProcessExitCallback(ProcessExitCallback callback)
```

Комментарий исходника

```
Sets an optional callback to be called when a process exits.
```

<a id="sym-1988932"></a>

## base::debug::GlobalActivityTracker::RecordProcessLaunch

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 1012 · prototype

```
void base::debug::GlobalActivityTracker::RecordProcessLaunch(ProcessId process_id,const FilePath::StringType & cmd)
```

Комментарий исходника

```
Manages process lifetimes. These are called by the process that launched
and reaped the subprocess, not the subprocess itself. If it is expensive
to generate the parameters, Get() the global tracker and call these
conditionally rather than using the static versions.
```

<a id="sym-1988933"></a>

## base::debug::GlobalActivityTracker::RecordProcessLaunch

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 1014 · prototype

```
void base::debug::GlobalActivityTracker::RecordProcessLaunch(ProcessId process_id,const FilePath::StringType & exe,const FilePath::StringType & args)
```

Реализация для этой записи пока не установлена.

<a id="sym-1988934"></a>

## base::debug::GlobalActivityTracker::RecordProcessExit

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 1017 · prototype

```
void base::debug::GlobalActivityTracker::RecordProcessExit(ProcessId process_id,int exit_code)
```

Реализация для этой записи пока не установлена.

<a id="sym-1988935"></a>

## base::debug::GlobalActivityTracker::RecordProcessLaunchIfEnabled

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 1018 · function

```
void base::debug::GlobalActivityTracker::RecordProcessLaunchIfEnabled(ProcessId process_id,const FilePath::StringType & cmd)
```

AST · строки 1018–1023

```
1020 Объявляет — GlobalActivityTracker* tracker = Get();
1021 Если (tracker)
1022   Вызывает tracker->RecordProcessLaunch(process_id, cmd)
```

<a id="sym-1988936"></a>

## base::debug::GlobalActivityTracker::RecordProcessLaunchIfEnabled

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 1024 · function

```
void base::debug::GlobalActivityTracker::RecordProcessLaunchIfEnabled(ProcessId process_id,const FilePath::StringType & exe,const FilePath::StringType & args)
```

AST · строки 1024–1030

```
1027 Объявляет — GlobalActivityTracker* tracker = Get();
1028 Если (tracker)
1029   Вызывает tracker->RecordProcessLaunch(process_id, exe, args)
```

<a id="sym-1988937"></a>

## base::debug::GlobalActivityTracker::RecordProcessExitIfEnabled

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 1031 · function

```
void base::debug::GlobalActivityTracker::RecordProcessExitIfEnabled(ProcessId process_id,int exit_code)
```

AST · строки 1031–1035

```
1032 Объявляет — GlobalActivityTracker* tracker = Get();
1033 Если (tracker)
1034   Вызывает tracker->RecordProcessExit(process_id, exit_code)
```

<a id="sym-1988938"></a>

## base::debug::GlobalActivityTracker::SetProcessPhase

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 1039 · prototype

```
void base::debug::GlobalActivityTracker::SetProcessPhase(ProcessPhase phase)
```

Комментарий исходника

```
Sets the "phase" of the current process, useful for knowing what it was
doing when it last reported.
```

<a id="sym-1988939"></a>

## base::debug::GlobalActivityTracker::SetProcessPhaseIfEnabled

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 1040 · function

```
void base::debug::GlobalActivityTracker::SetProcessPhaseIfEnabled(ProcessPhase phase)
```

AST · строки 1040–1044

```
1041 Объявляет — GlobalActivityTracker* tracker = Get();
1042 Если (tracker)
1043   Вызывает tracker->SetProcessPhase(phase)
```

<a id="sym-1988940"></a>

## base::debug::GlobalActivityTracker::RecordLogMessage

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 1048 · prototype

```
void base::debug::GlobalActivityTracker::RecordLogMessage(StringPiece message)
```

Комментарий исходника

```
Records a log message. The current implementation does NOT recycle these
only store critical messages such as FATAL ones.
```

<a id="sym-1988941"></a>

## base::debug::GlobalActivityTracker::RecordLogMessageIfEnabled

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 1049 · function

```
void base::debug::GlobalActivityTracker::RecordLogMessageIfEnabled(StringPiece message)
```

AST · строки 1049–1053

```
1050 Объявляет — GlobalActivityTracker* tracker = Get();
1051 Если (tracker)
1052   Вызывает tracker->RecordLogMessage(message)
```

<a id="sym-1988942"></a>

## base::debug::GlobalActivityTracker::RecordModuleInfo

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 1057 · prototype

```
void base::debug::GlobalActivityTracker::RecordModuleInfo(const ModuleInfo & info)
```

Комментарий исходника

```
Records a module load/unload event. This is safe to call multiple times
even with the same information.
```

<a id="sym-1988943"></a>

## base::debug::GlobalActivityTracker::RecordModuleInfoIfEnabled

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 1058 · function

```
void base::debug::GlobalActivityTracker::RecordModuleInfoIfEnabled(const ModuleInfo & info)
```

AST · строки 1058–1062

```
1059 Объявляет — GlobalActivityTracker* tracker = Get();
1060 Если (tracker)
1061   Вызывает tracker->RecordModuleInfo(info)
```

<a id="sym-1988944"></a>

## base::debug::GlobalActivityTracker::RecordException

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 1066 · function

```
ALWAYS_INLINE void base::debug::GlobalActivityTracker::RecordException(const void * origin,uint32_t code)
```

AST · строки 1066–1068

```
1067 Возвращает RecordExceptionImpl(GetProgramCounter(), origin, code)
```

<a id="sym-1988945"></a>

## base::debug::GlobalActivityTracker::RecordException

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 1069 · prototype

```
void base::debug::GlobalActivityTracker::RecordException(const void * pc,const void * origin,uint32_t code)
```

Реализация для этой записи пока не установлена.

<a id="sym-1988946"></a>

## base::debug::GlobalActivityTracker::MarkDeleted

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 1072 · prototype

```
void base::debug::GlobalActivityTracker::MarkDeleted()
```

Комментарий исходника

```
Marks the tracked data as deleted.
```

<a id="sym-1988947"></a>

## base::debug::GlobalActivityTracker::process_id

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 1076 · function

```
ProcessId base::debug::GlobalActivityTracker::process_id() const
```

AST · строки 1076–1076

```
1076 Возвращает process_id_
```

<a id="sym-1988948"></a>

## base::debug::GlobalActivityTracker::process_data

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 1080 · function

```
ActivityUserData & base::debug::GlobalActivityTracker::process_data()
```

Границы Ctags · строки 1080–1080

```
1080 Возвращает process_data_
```

<a id="sym-1988949"></a>

## base::debug::GlobalActivityTracker::ThreadSafeUserData::ThreadSafeUserData

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 1100 · prototype

```
base::debug::GlobalActivityTracker::ThreadSafeUserData::ThreadSafeUserData(void * memory,size_t size,ProcessId pid=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1988950"></a>

## base::debug::GlobalActivityTracker::ThreadSafeUserData::ThreadSafeUserData

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 1102 · prototype

```
base::debug::GlobalActivityTracker::ThreadSafeUserData::ThreadSafeUserData(const ThreadSafeUserData &)
```

Явное объявление · строки 1102–1102

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1988951"></a>

## base::debug::GlobalActivityTracker::ThreadSafeUserData::operator =

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 1103 · prototype

```
ThreadSafeUserData & base::debug::GlobalActivityTracker::ThreadSafeUserData::operator =(const ThreadSafeUserData &)
```

Явное объявление · строки 1103–1103

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1988952"></a>

## base::debug::GlobalActivityTracker::ThreadSafeUserData::Set

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 1108 · prototype

```
void * base::debug::GlobalActivityTracker::ThreadSafeUserData::Set(StringPiece name,ValueType type,const void * memory,size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1988953"></a>

## base::debug::GlobalActivityTracker::ModuleInfoRecord::ModuleInfoRecord

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 1131 · prototype

```
base::debug::GlobalActivityTracker::ModuleInfoRecord::ModuleInfoRecord()
```

Комментарий исходника

```
The atomic unfortunately makes this a "complex" class on some compilers
and thus requires an out-of-line constructor & destructor even though
they do nothing.
```

<a id="sym-1988954"></a>

## base::debug::GlobalActivityTracker::ModuleInfoRecord::ModuleInfoRecord

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 1133 · prototype

```
base::debug::GlobalActivityTracker::ModuleInfoRecord::ModuleInfoRecord(const ModuleInfoRecord &)
```

Явное объявление · строки 1133–1133

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1988955"></a>

## base::debug::GlobalActivityTracker::ModuleInfoRecord::operator =

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 1134 · prototype

```
ModuleInfoRecord & base::debug::GlobalActivityTracker::ModuleInfoRecord::operator =(const ModuleInfoRecord &)
```

Явное объявление · строки 1134–1134

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1988956"></a>

## base::debug::GlobalActivityTracker::ModuleInfoRecord::~ModuleInfoRecord

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 1136 · prototype

```
base::debug::GlobalActivityTracker::ModuleInfoRecord::~ModuleInfoRecord()
```

Реализация для этой записи пока не установлена.

<a id="sym-1988957"></a>

## base::debug::GlobalActivityTracker::ModuleInfoRecord::DecodeTo

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 1151 · prototype

```
bool base::debug::GlobalActivityTracker::ModuleInfoRecord::DecodeTo(GlobalActivityTracker::ModuleInfo * info,size_t record_size) const
```

Комментарий исходника

```
Decodes/encodes storage structure from more generic info structure.
```

<a id="sym-1988958"></a>

## base::debug::GlobalActivityTracker::ModuleInfoRecord::CreateFrom

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 1153 · prototype

```
ModuleInfoRecord * base::debug::GlobalActivityTracker::ModuleInfoRecord::CreateFrom(const GlobalActivityTracker::ModuleInfo & info,PersistentMemoryAllocator * allocator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1988959"></a>

## base::debug::GlobalActivityTracker::ModuleInfoRecord::UpdateFrom

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 1159 · prototype

```
bool base::debug::GlobalActivityTracker::ModuleInfoRecord::UpdateFrom(const GlobalActivityTracker::ModuleInfo & info)
```

Комментарий исходника

```
Updates the core information without changing the encoded strings. This
is useful when a known module changes state (i.e. new load or unload).
```

<a id="sym-1988960"></a>

## base::debug::GlobalActivityTracker::ManagedActivityTracker::ManagedActivityTracker

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 1166 · prototype

```
base::debug::GlobalActivityTracker::ManagedActivityTracker::ManagedActivityTracker(PersistentMemoryAllocator::Reference mem_reference,void * base,size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1988961"></a>

## base::debug::GlobalActivityTracker::ManagedActivityTracker::ManagedActivityTracker

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 1170 · prototype

```
base::debug::GlobalActivityTracker::ManagedActivityTracker::ManagedActivityTracker(const ManagedActivityTracker &)
```

Явное объявление · строки 1170–1170

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1988962"></a>

## base::debug::GlobalActivityTracker::ManagedActivityTracker::operator =

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 1171 · prototype

```
ManagedActivityTracker & base::debug::GlobalActivityTracker::ManagedActivityTracker::operator =(const ManagedActivityTracker &)
```

Явное объявление · строки 1171–1171

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1988963"></a>

## base::debug::GlobalActivityTracker::GlobalActivityTracker

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 1188 · prototype

```
base::debug::GlobalActivityTracker::GlobalActivityTracker(std::unique_ptr<PersistentMemoryAllocator> allocator,int stack_depth,ProcessId process_id)
```

Комментарий исходника

```
Creates a global tracker using a given persistent-memory |allocator| and
providing the given |stack_depth| to each thread tracker it manages. The
created object is activated so tracking has already started upon return.
The |process_id| can be zero to get it from the OS but is taken for testing
purposes.
```

<a id="sym-1988964"></a>

## base::debug::GlobalActivityTracker::ReturnTrackerMemory

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 1194 · prototype

```
void base::debug::GlobalActivityTracker::ReturnTrackerMemory(ManagedActivityTracker * tracker)
```

Комментарий исходника

```
Returns the memory used by an activity-tracker managed by this class.
It is called during the destruction of a ManagedActivityTracker object.
```

<a id="sym-1988965"></a>

## base::debug::GlobalActivityTracker::RecordExceptionImpl

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 1197 · prototype

```
void base::debug::GlobalActivityTracker::RecordExceptionImpl(const void * pc,const void * origin,uint32_t code)
```

Комментарий исходника

```
Records exception information.
```

<a id="sym-1988966"></a>

## base::debug::GlobalActivityTracker::OnTLSDestroy

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 1202 · prototype

```
void base::debug::GlobalActivityTracker::OnTLSDestroy(void * value)
```

Комментарий исходника

```
Releases the activity-tracker associcated with thread. It is called
automatically when a thread is joined and thus there is nothing more to
be tracked. |value| is a pointer to a ManagedActivityTracker.
```

<a id="sym-1988967"></a>

## base::debug::GlobalActivityTracker::CleanupAfterProcess

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 1205 · prototype

```
void base::debug::GlobalActivityTracker::CleanupAfterProcess(ProcessId process_id,int64_t exit_stamp,int exit_code,std::string && command_line)
```

Комментарий исходника

```
Does process-exit work. This can be run on any thread.
```

<a id="sym-1988968"></a>

## base::debug::GlobalActivityTracker::GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 1230 · prototype

```
ActivityTrackerMemoryAllocator thread_tracker_allocator_ base::debug::GlobalActivityTracker::GUARDED_BY(thread_tracker_allocator_lock_)
```

[Одноимённые определения макроса](macros.md#macro-609)

<a id="sym-1988969"></a>

## base::debug::GlobalActivityTracker::GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 1235 · prototype

```
ActivityTrackerMemoryAllocator user_data_allocator_ base::debug::GlobalActivityTracker::GUARDED_BY(user_data_allocator_lock_)
```

[Одноимённые определения макроса](macros.md#macro-609)

<a id="sym-1988970"></a>

## base::debug::GlobalActivityTracker::GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 1243 · prototype

```
std::map<const std::string,ModuleInfoRecord * > modules_ base::debug::GlobalActivityTracker::GUARDED_BY(modules_lock_)
```

[Одноимённые определения макроса](macros.md#macro-609)

<a id="sym-1988971"></a>

## base::debug::GlobalActivityTracker::GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 1253 · prototype

```
std::map<ProcessId,std::string> known_processes_ base::debug::GlobalActivityTracker::GUARDED_BY(global_tracker_lock_)
```

[Одноимённые определения макроса](macros.md#macro-609)

<a id="sym-1988972"></a>

## base::debug::GlobalActivityTracker::GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 1257 · prototype

```
scoped_refptr<SequencedTaskRunner> background_task_runner_ base::debug::GlobalActivityTracker::GUARDED_BY(global_tracker_lock_)
```

[Одноимённые определения макроса](macros.md#macro-609)

<a id="sym-1988973"></a>

## base::debug::GlobalActivityTracker::GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 1263 · prototype

```
ProcessExitCallback process_exit_callback_ base::debug::GlobalActivityTracker::GUARDED_BY(global_tracker_lock_)
```

[Одноимённые определения макроса](macros.md#macro-609)

Комментарий исходника

```
A callback performed when a subprocess exits, including its exit-code
and the phase it was in when that occurred. This will be called via
the |background_task_runner_| if one is set or whatever thread reaped
the process otherwise.
```

<a id="sym-1988974"></a>

## base::debug::ScopedActivity::ScopedActivity

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 1286 · function

```
ALWAYS_INLINE base::debug::ScopedActivity::ScopedActivity(uint8_t action,uint32_t id,int32_t info)
```

AST · строки 1286–1287

```
1287 Инициализирует — : ScopedActivity(GetProgramCounter(), action, id, info)
1287 Пустое тело функции.
```

<a id="sym-1988975"></a>

## base::debug::ScopedActivity::ScopedActivity

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 1288 · function

```
base::debug::ScopedActivity::ScopedActivity(Location from_here,uint8_t action,uint32_t id,int32_t info)
```

AST · строки 1288–1289

```
1289 Инициализирует — : ScopedActivity(from_here.program_counter(), action, id, info)
1289 Пустое тело функции.
```

<a id="sym-1988976"></a>

## base::debug::ScopedActivity::ScopedActivity

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 1290 · function

```
base::debug::ScopedActivity::ScopedActivity()
```

AST · строки 1290–1290

```
1290 Инициализирует — : ScopedActivity(0, 0, 0)
1290 Пустое тело функции.
```

<a id="sym-1988977"></a>

## base::debug::ScopedActivity::ScopedActivity

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 1292 · prototype

```
base::debug::ScopedActivity::ScopedActivity(const ScopedActivity &)
```

Явное объявление · строки 1292–1292

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1988978"></a>

## base::debug::ScopedActivity::operator =

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 1293 · prototype

```
ScopedActivity & base::debug::ScopedActivity::operator =(const ScopedActivity &)
```

Явное объявление · строки 1293–1293

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1988979"></a>

## base::debug::ScopedActivity::ChangeAction

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 1300 · prototype

```
void base::debug::ScopedActivity::ChangeAction(uint8_t action)
```

Комментарий исходника

```
Changes the |action| and/or |info| of this activity on the stack. This
is useful for tracking progress through a function, updating the action
to indicate "milestones" in the block (max 16 milestones: 0-15) or the
info to reflect other changes. Changing both is not atomic so a snapshot
operation could occur between the update of |action| and |info|.
```

<a id="sym-1988980"></a>

## base::debug::ScopedActivity::ChangeInfo

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 1301 · prototype

```
void base::debug::ScopedActivity::ChangeInfo(int32_t info)
```

Реализация для этой записи пока не установлена.

<a id="sym-1988981"></a>

## base::debug::ScopedActivity::ChangeActionAndInfo

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 1302 · prototype

```
void base::debug::ScopedActivity::ChangeActionAndInfo(uint8_t action,int32_t info)
```

Реализация для этой записи пока не установлена.

<a id="sym-1988982"></a>

## base::debug::ScopedActivity::ScopedActivity

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 1306 · prototype

```
base::debug::ScopedActivity::ScopedActivity(const void * program_counter,uint8_t action,uint32_t id,int32_t info)
```

Комментарий исходника

```
Constructs the object using a passed-in program-counter.
```

<a id="sym-1988983"></a>

## base::debug::ScopedTaskRunActivity::ScopedTaskRunActivity

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 1323 · function

```
ALWAYS_INLINE base::debug::ScopedTaskRunActivity::ScopedTaskRunActivity(const PendingTask & task)
```

AST · строки 1323–1324

```
1324 Инициализирует — : ScopedTaskRunActivity(GetProgramCounter(), task)
1324 Пустое тело функции.
```

<a id="sym-1988984"></a>

## base::debug::ScopedTaskRunActivity::ScopedTaskRunActivity

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 1326 · prototype

```
base::debug::ScopedTaskRunActivity::ScopedTaskRunActivity(const ScopedTaskRunActivity &)
```

Явное объявление · строки 1326–1326

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1988985"></a>

## base::debug::ScopedTaskRunActivity::operator =

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 1327 · prototype

```
ScopedTaskRunActivity & base::debug::ScopedTaskRunActivity::operator =(const ScopedTaskRunActivity &)
```

Явное объявление · строки 1327–1327

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1988986"></a>

## base::debug::ScopedTaskRunActivity::ScopedTaskRunActivity

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 1330 · prototype

```
base::debug::ScopedTaskRunActivity::ScopedTaskRunActivity(const void * program_counter,const PendingTask & task)
```

Вхождение вызова · строки 1330–1330

```
1330 В теле другой функции вызывается ScopedTaskRunActivity(const void* program_counter, const PendingTask& task). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1988987"></a>

## base::debug::ScopedLockAcquireActivity::ScopedLockAcquireActivity

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 1337 · function

```
ALWAYS_INLINE base::debug::ScopedLockAcquireActivity::ScopedLockAcquireActivity(const base::internal::LockImpl * lock)
```

AST · строки 1337–1338

```
1338 Инициализирует — : ScopedLockAcquireActivity(GetProgramCounter(), lock)
1338 Пустое тело функции.
```

<a id="sym-1988988"></a>

## base::debug::ScopedLockAcquireActivity::ScopedLockAcquireActivity

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 1340 · prototype

```
base::debug::ScopedLockAcquireActivity::ScopedLockAcquireActivity(const ScopedLockAcquireActivity &)
```

Явное объявление · строки 1340–1340

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1988989"></a>

## base::debug::ScopedLockAcquireActivity::operator =

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 1341 · prototype

```
ScopedLockAcquireActivity & base::debug::ScopedLockAcquireActivity::operator =(const ScopedLockAcquireActivity &)
```

Явное объявление · строки 1341–1341

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1988990"></a>

## base::debug::ScopedLockAcquireActivity::ScopedLockAcquireActivity

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 1345 · prototype

```
base::debug::ScopedLockAcquireActivity::ScopedLockAcquireActivity(const void * program_counter,const base::internal::LockImpl * lock)
```

Вхождение вызова · строки 1345–1346

```
1345 В теле другой функции вызывается ScopedLockAcquireActivity(const void* program_counter, const base::internal::LockImpl* lock). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1988991"></a>

## base::debug::ScopedEventWaitActivity::ScopedEventWaitActivity

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 1353 · function

```
ALWAYS_INLINE base::debug::ScopedEventWaitActivity::ScopedEventWaitActivity(const WaitableEvent * event)
```

AST · строки 1353–1354

```
1354 Инициализирует — : ScopedEventWaitActivity(GetProgramCounter(), event)
1354 Пустое тело функции.
```

<a id="sym-1988992"></a>

## base::debug::ScopedEventWaitActivity::ScopedEventWaitActivity

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 1356 · prototype

```
base::debug::ScopedEventWaitActivity::ScopedEventWaitActivity(const ScopedEventWaitActivity &)
```

Явное объявление · строки 1356–1356

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1988993"></a>

## base::debug::ScopedEventWaitActivity::operator =

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 1357 · prototype

```
ScopedEventWaitActivity & base::debug::ScopedEventWaitActivity::operator =(const ScopedEventWaitActivity &)
```

Явное объявление · строки 1357–1357

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1988994"></a>

## base::debug::ScopedEventWaitActivity::ScopedEventWaitActivity

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 1360 · prototype

```
base::debug::ScopedEventWaitActivity::ScopedEventWaitActivity(const void * program_counter,const WaitableEvent * event)
```

Вхождение вызова · строки 1360–1361

```
1360 В теле другой функции вызывается ScopedEventWaitActivity(const void* program_counter, const WaitableEvent* event). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1988995"></a>

## base::debug::ScopedThreadJoinActivity::ScopedThreadJoinActivity

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 1368 · function

```
ALWAYS_INLINE base::debug::ScopedThreadJoinActivity::ScopedThreadJoinActivity(const PlatformThreadHandle * thread)
```

AST · строки 1368–1369

```
1369 Инициализирует — : ScopedThreadJoinActivity(GetProgramCounter(), thread)
1369 Пустое тело функции.
```

<a id="sym-1988996"></a>

## base::debug::ScopedThreadJoinActivity::ScopedThreadJoinActivity

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 1371 · prototype

```
base::debug::ScopedThreadJoinActivity::ScopedThreadJoinActivity(const ScopedThreadJoinActivity &)
```

Явное объявление · строки 1371–1371

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1988997"></a>

## base::debug::ScopedThreadJoinActivity::operator =

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 1372 · prototype

```
ScopedThreadJoinActivity & base::debug::ScopedThreadJoinActivity::operator =(const ScopedThreadJoinActivity &)
```

Явное объявление · строки 1372–1372

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1988998"></a>

## base::debug::ScopedThreadJoinActivity::ScopedThreadJoinActivity

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 1375 · prototype

```
base::debug::ScopedThreadJoinActivity::ScopedThreadJoinActivity(const void * program_counter,const PlatformThreadHandle * thread)
```

Вхождение вызова · строки 1375–1376

```
1375 В теле другой функции вызывается ScopedThreadJoinActivity(const void* program_counter, const PlatformThreadHandle* thread). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1988999"></a>

## base::debug::ScopedProcessWaitActivity::ScopedProcessWaitActivity

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 1385 · function

```
ALWAYS_INLINE base::debug::ScopedProcessWaitActivity::ScopedProcessWaitActivity(const Process * process)
```

AST · строки 1385–1386

```
1386 Инициализирует — : ScopedProcessWaitActivity(GetProgramCounter(), process)
1386 Пустое тело функции.
```

<a id="sym-1989000"></a>

## base::debug::ScopedProcessWaitActivity::ScopedProcessWaitActivity

Source/ThirdParty/WebRTC/5414/Include/base/debug/activity_tracker.h, строка 1388 · prototype

```
base::debug::ScopedProcessWaitActivity::ScopedProcessWaitActivity(const ScopedProcessWaitActivity &)
```

Явное объявление · строки 1388–1388

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

