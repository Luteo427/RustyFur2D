# Записи 2028001–2029000

[По модулям](README.md) · [Предыдущий том](symbols-2028.md) · [Следующий том](symbols-2030.md)

<a id="sym-2028001"></a>

## absl::macros_internal::ArraySizeHelper

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/macros.h, строка 53 · prototype

```
char (&)[N] absl::macros_internal::ArraySizeHelper(const T (& array)[N])
```

Комментарий исходника

```
Note: this internal template function declaration is used by ABSL_ARRAYSIZE.
The function doesn't need a definition, as we only use its type.
```

<a id="sym-2028002"></a>

## absl::base_internal::ts_unchecked_read

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/thread_annotations.h, строка 320 · function

```
const T & absl::base_internal::ts_unchecked_read(const T & v)
```

Границы Ctags · строки 320–322

```
321 Возвращает v
```

<a id="sym-2028003"></a>

## absl::base_internal::ts_unchecked_read

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/base/thread_annotations.h, строка 325 · function

```
T & absl::base_internal::ts_unchecked_read(T & v)
```

Границы Ctags · строки 325–327

```
326 Возвращает v
```

<a id="sym-2028004"></a>

## absl::Cleanup::Cleanup

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/cleanup/cleanup.h, строка 89 · function

```
absl::Cleanup::Cleanup(Callback callback)
```

AST · строки 89–89

```
89 Инициализирует — : storage_(std::move(callback))
89 Пустое тело функции.
```

<a id="sym-2028005"></a>

## absl::Cleanup::Cleanup

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/cleanup/cleanup.h, строка 91 · prototype

```
absl::Cleanup::Cleanup(Cleanup && other)
```

Явное объявление · строки 91–91

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2028006"></a>

## absl::Cleanup::Cancel

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/cleanup/cleanup.h, строка 93 · function

```
void absl::Cleanup::Cancel()
```

AST · строки 93–96

```
94 Вызывает ABSL_HARDENING_ASSERT(storage_.IsCallbackEngaged())
95 Вызывает storage_.DestroyCallback()
```

<a id="sym-2028007"></a>

## absl::Cleanup::Invoke

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/cleanup/cleanup.h, строка 98 · function

```
void absl::Cleanup::Invoke()
```

AST · строки 98–102

```
99 Вызывает ABSL_HARDENING_ASSERT(storage_.IsCallbackEngaged())
100 Вызывает storage_.InvokeCallback()
101 Вызывает storage_.DestroyCallback()
```

<a id="sym-2028008"></a>

## absl::Cleanup::~Cleanup

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/cleanup/cleanup.h, строка 104 · function

```
absl::Cleanup::~Cleanup()
```

AST · строки 104–109

```
105 Если (storage_.IsCallbackEngaged())
106   Вызывает storage_.InvokeCallback()
107   Вызывает storage_.DestroyCallback()
```

<a id="sym-2028009"></a>

## absl::Cleanup

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/cleanup/cleanup.h, строка 120 · prototype

```
absl::Cleanup(Callback callback)
```

Реализация для этой записи пока не установлена.

<a id="sym-2028010"></a>

## absl::MakeCleanup

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/cleanup/cleanup.h, строка 127 · function

```
absl::Cleanup<cleanup_internal::Tag,Callback> absl::MakeCleanup(Callback callback)
```

AST · строки 127–135

```
128 Операция — static_assert(cleanup_internal::WasDeduced<cleanup_internal::Tag, Args...>(), "Explicit template parameters are not supported.");
131 Операция — static_assert(cleanup_internal::ReturnsVoid<Callback>(), "Callbacks that return values are not supported.");
134 Возвращает {std::move(callback)}
```

<a id="sym-2028011"></a>

## absl::cleanup_internal::WasDeduced

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/cleanup/internal/cleanup.h, строка 35 · function

```
bool absl::cleanup_internal::WasDeduced()
```

AST · строки 35–38

```
36 Возвращает (std::is_same<cleanup_internal::Tag, Arg>::value) && (sizeof...(Args) == 0)
```

<a id="sym-2028012"></a>

## absl::cleanup_internal::ReturnsVoid

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/cleanup/internal/cleanup.h, строка 41 · function

```
bool absl::cleanup_internal::ReturnsVoid()
```

AST · строки 41–43

```
42 Возвращает (std::is_same<base_internal::invoke_result_t<Callback>, void>::value)
```

<a id="sym-2028013"></a>

## absl::cleanup_internal::Storage::Storage

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/cleanup/internal/cleanup.h, строка 48 · prototype

```
absl::cleanup_internal::Storage::Storage()
```

Явное объявление · строки 48–48

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2028014"></a>

## absl::cleanup_internal::Storage::Storage

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/cleanup/internal/cleanup.h, строка 50 · function

```
absl::cleanup_internal::Storage::Storage(Callback callback)
```

AST · строки 50–56

```
54 Операция — ::new (GetCallbackBuffer()) Callback(std::move(callback))
55 Записывает в is_callback_engaged_ значение true
```

<a id="sym-2028015"></a>

## absl::cleanup_internal::Storage::Storage

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/cleanup/internal/cleanup.h, строка 58 · function

```
absl::cleanup_internal::Storage::Storage(Storage && other)
```

AST · строки 58–65

```
59 Вызывает ABSL_HARDENING_ASSERT(other.IsCallbackEngaged())
61 Операция — ::new (GetCallbackBuffer()) Callback(std::move(other.GetCallback()))
62 Записывает в is_callback_engaged_ значение true
64 Вызывает other.DestroyCallback()
```

<a id="sym-2028016"></a>

## absl::cleanup_internal::Storage::Storage

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/cleanup/internal/cleanup.h, строка 67 · prototype

```
absl::cleanup_internal::Storage::Storage(const Storage & other)
```

Явное объявление · строки 67–67

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2028017"></a>

## absl::cleanup_internal::Storage::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/cleanup/internal/cleanup.h, строка 69 · prototype

```
Storage & absl::cleanup_internal::Storage::operator =(Storage && other)
```

Явное объявление · строки 69–69

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2028018"></a>

## absl::cleanup_internal::Storage::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/cleanup/internal/cleanup.h, строка 71 · prototype

```
Storage & absl::cleanup_internal::Storage::operator =(const Storage & other)
```

Явное объявление · строки 71–71

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2028019"></a>

## absl::cleanup_internal::Storage::GetCallbackBuffer

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/cleanup/internal/cleanup.h, строка 73 · function

```
void * absl::cleanup_internal::Storage::GetCallbackBuffer()
```

AST · строки 73–73

```
73 Возвращает static_cast<void*>(+callback_buffer_)
```

<a id="sym-2028020"></a>

## absl::cleanup_internal::Storage::GetCallback

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/cleanup/internal/cleanup.h, строка 75 · function

```
Callback & absl::cleanup_internal::Storage::GetCallback()
```

Границы Ctags · строки 75–77

```
76 Возвращает *reinterpret_cast<Callback*>(GetCallbackBuffer())
```

<a id="sym-2028021"></a>

## absl::cleanup_internal::Storage::IsCallbackEngaged

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/cleanup/internal/cleanup.h, строка 79 · function

```
bool absl::cleanup_internal::Storage::IsCallbackEngaged() const
```

AST · строки 79–79

```
79 Возвращает is_callback_engaged_
```

<a id="sym-2028022"></a>

## absl::cleanup_internal::Storage::DestroyCallback

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/cleanup/internal/cleanup.h, строка 81 · function

```
void absl::cleanup_internal::Storage::DestroyCallback()
```

AST · строки 81–84

```
82 Записывает в is_callback_engaged_ значение false
83 Вызывает GetCallback().~Callback()
```

<a id="sym-2028023"></a>

## absl::cleanup_internal::Storage::InvokeCallback

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/cleanup/internal/cleanup.h, строка 86 · function

```
void absl::cleanup_internal::Storage::InvokeCallback()
```

Границы Ctags · строки 86–88

```
87 Вызывает std::move(GetCallback())()
```

<a id="sym-2028024"></a>

## absl::btree_map::btree_map

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/btree_map.h, строка 133 · function

```
absl::btree_map::btree_map()
```

AST · строки 133–133

```
133 Пустое тело функции.
```

<a id="sym-2028025"></a>

## absl::swap

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/btree_map.h, строка 478 · function

```
void absl::swap(btree_map<K,V,C,A> & x,btree_map<K,V,C,A> & y)
```

Возвращает результат x.swap с аргументами y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 478–480

```
479 Возвращает x.swap(y)
```

<a id="sym-2028026"></a>

## absl::erase_if

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/btree_map.h, строка 487 · function

```
btree_map<K,V,C,A>::size_type absl::erase_if(btree_map<K,V,C,A> & map,Pred pred)
```

AST · строки 487–490

```
489 Возвращает container_internal::btree_access::erase_if(map, std::move(pred))
```

<a id="sym-2028027"></a>

## absl::btree_multimap::btree_multimap

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/btree_map.h, строка 556 · function

```
absl::btree_multimap::btree_multimap()
```

AST · строки 556–556

```
556 Пустое тело функции.
```

<a id="sym-2028028"></a>

## absl::swap

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/btree_map.h, строка 805 · function

```
void absl::swap(btree_multimap<K,V,C,A> & x,btree_multimap<K,V,C,A> & y)
```

Возвращает результат x.swap с аргументами y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 805–807

```
806 Возвращает x.swap(y)
```

<a id="sym-2028029"></a>

## absl::erase_if

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/btree_map.h, строка 814 · function

```
btree_multimap<K,V,C,A>::size_type absl::erase_if(btree_multimap<K,V,C,A> & map,Pred pred)
```

AST · строки 814–817

```
816 Возвращает container_internal::btree_access::erase_if(map, std::move(pred))
```

<a id="sym-2028030"></a>

## absl::container_internal::map_params::key

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/btree_map.h, строка 837 · function

```
decltype(value.first) absl::container_internal::map_params::key(const V & value)
```

AST · строки 837–839

```
838 Возвращает value.first
```

<a id="sym-2028031"></a>

## absl::container_internal::map_params::key

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/btree_map.h, строка 840 · function

```
const Key & absl::container_internal::map_params::key(const slot_type * s)
```

Возвращает результат slot_policy::key с аргументами s. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 840–840

```
840 Возвращает slot_policy::key(s)
```

<a id="sym-2028032"></a>

## absl::container_internal::map_params::key

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/btree_map.h, строка 841 · function

```
const Key & absl::container_internal::map_params::key(slot_type * s)
```

Возвращает результат slot_policy::key с аргументами s. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 841–841

```
841 Возвращает slot_policy::key(s)
```

<a id="sym-2028033"></a>

## absl::container_internal::map_params::mutable_key

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/btree_map.h, строка 843 · function

```
decltype(slot_policy::mutable_key (s)) absl::container_internal::map_params::mutable_key(slot_type * s)
```

Возвращает результат slot_policy::mutable_key с аргументами s. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 843–846

```
845 Возвращает slot_policy::mutable_key(s)
```

<a id="sym-2028034"></a>

## absl::container_internal::map_params::value

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/btree_map.h, строка 847 · function

```
mapped_type & absl::container_internal::map_params::value(value_type * value)
```

Границы Ctags · строки 847–847

```
847 Возвращает value->second
```

<a id="sym-2028035"></a>

## absl::btree_set::btree_set

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/btree_set.h, строка 135 · function

```
absl::btree_set::btree_set()
```

AST · строки 135–135

```
135 Пустое тело функции.
```

<a id="sym-2028036"></a>

## absl::swap

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/btree_set.h, строка 398 · function

```
void absl::swap(btree_set<K,C,A> & x,btree_set<K,C,A> & y)
```

Возвращает результат x.swap с аргументами y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 398–400

```
399 Возвращает x.swap(y)
```

<a id="sym-2028037"></a>

## absl::erase_if

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/btree_set.h, строка 407 · function

```
btree_set<K,C,A>::size_type absl::erase_if(btree_set<K,C,A> & set,Pred pred)
```

AST · строки 407–410

```
409 Возвращает container_internal::btree_access::erase_if(set, std::move(pred))
```

<a id="sym-2028038"></a>

## absl::btree_multiset::btree_multiset

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/btree_set.h, строка 476 · function

```
absl::btree_multiset::btree_multiset()
```

AST · строки 476–476

```
476 Пустое тело функции.
```

<a id="sym-2028039"></a>

## absl::swap

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/btree_set.h, строка 720 · function

```
void absl::swap(btree_multiset<K,C,A> & x,btree_multiset<K,C,A> & y)
```

Возвращает результат x.swap с аргументами y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 720–722

```
721 Возвращает x.swap(y)
```

<a id="sym-2028040"></a>

## absl::erase_if

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/btree_set.h, строка 729 · function

```
btree_multiset<K,C,A>::size_type absl::erase_if(btree_multiset<K,C,A> & set,Pred pred)
```

AST · строки 729–732

```
731 Возвращает container_internal::btree_access::erase_if(set, std::move(pred))
```

<a id="sym-2028041"></a>

## absl::container_internal::set_slot_policy::element

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/btree_set.h, строка 744 · function

```
value_type & absl::container_internal::set_slot_policy::element(slot_type * slot)
```

Границы Ctags · строки 744–744

```
744 Возвращает *slot
```

<a id="sym-2028042"></a>

## absl::container_internal::set_slot_policy::element

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/btree_set.h, строка 745 · function

```
const value_type & absl::container_internal::set_slot_policy::element(const slot_type * slot)
```

Границы Ctags · строки 745–745

```
745 Возвращает *slot
```

<a id="sym-2028043"></a>

## absl::container_internal::set_slot_policy::construct

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/btree_set.h, строка 748 · function

```
void absl::container_internal::set_slot_policy::construct(Alloc * alloc,slot_type * slot,Args &&...args)
```

AST · строки 748–751

```
749 Вызывает absl::allocator_traits<Alloc>::construct(*alloc, slot, std::forward<Args>(args)...)
```

<a id="sym-2028044"></a>

## absl::container_internal::set_slot_policy::construct

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/btree_set.h, строка 754 · function

```
void absl::container_internal::set_slot_policy::construct(Alloc * alloc,slot_type * slot,slot_type * other)
```

AST · строки 754–756

```
755 Вызывает absl::allocator_traits<Alloc>::construct(*alloc, slot, std::move(*other))
```

<a id="sym-2028045"></a>

## absl::container_internal::set_slot_policy::construct

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/btree_set.h, строка 759 · function

```
void absl::container_internal::set_slot_policy::construct(Alloc * alloc,slot_type * slot,const slot_type * other)
```

AST · строки 759–761

```
760 Вызывает absl::allocator_traits<Alloc>::construct(*alloc, slot, *other)
```

<a id="sym-2028046"></a>

## absl::container_internal::set_slot_policy::destroy

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/btree_set.h, строка 764 · function

```
void absl::container_internal::set_slot_policy::destroy(Alloc * alloc,slot_type * slot)
```

AST · строки 764–766

```
765 Вызывает absl::allocator_traits<Alloc>::destroy(*alloc, slot)
```

<a id="sym-2028047"></a>

## absl::container_internal::set_params::key

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/btree_set.h, строка 779 · function

```
const V & absl::container_internal::set_params::key(const V & value)
```

Границы Ctags · строки 779–781

```
780 Возвращает value
```

<a id="sym-2028048"></a>

## absl::container_internal::set_params::key

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/btree_set.h, строка 782 · function

```
const Key & absl::container_internal::set_params::key(const slot_type * slot)
```

Границы Ctags · строки 782–782

```
782 Возвращает *slot
```

<a id="sym-2028049"></a>

## absl::container_internal::set_params::key

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/btree_set.h, строка 783 · function

```
const Key & absl::container_internal::set_params::key(slot_type * slot)
```

Границы Ctags · строки 783–783

```
783 Возвращает *slot
```

<a id="sym-2028050"></a>

## absl::container_internal::KeyOfValue::type::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/btree_test.h, строка 51 · function

```
const K & absl::container_internal::KeyOfValue::type::operator ()(const V & p) const
```

Границы Ctags · строки 51–51

```
51 Возвращает p.first
```

<a id="sym-2028051"></a>

## absl::container_internal::KeyOfValue::type::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/btree_test.h, строка 60 · function

```
const K & absl::container_internal::KeyOfValue::type::operator ()(const K & k) const
```

Границы Ctags · строки 60–60

```
60 Возвращает k
```

<a id="sym-2028052"></a>

## absl::container_internal::GenerateDigits

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/btree_test.h, строка 64 · function

```
char * absl::container_internal::GenerateDigits(char buf[16],unsigned val,unsigned maxval)
```

AST · строки 64–75

```
65 Вызывает assert(val <= maxval)
66 Объявляет — constexpr unsigned kBase = 64;
67 Объявляет — unsigned p = 15;
68 Записывает в buf[p--] значение 0
69 Цикл с условием — while (maxval > 0)
70   Записывает в buf[p--] значение ' ' + (val % kBase)
71   Обновляет val операцией /= с kBase
72   Обновляет maxval операцией /= с kBase
74 Возвращает buf + p + 1
```

<a id="sym-2028053"></a>

## absl::container_internal::Generator::Generator

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/btree_test.h, строка 80 · function

```
absl::container_internal::Generator::Generator(int m)
```

AST · строки 80–80

```
80 Инициализирует — : maxval(m)
80 Пустое тело функции.
```

<a id="sym-2028054"></a>

## absl::container_internal::Generator::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/btree_test.h, строка 81 · function

```
K absl::container_internal::Generator::operator ()(int i) const
```

AST · строки 81–84

```
82 Вызывает assert(i <= maxval)
83 Возвращает K(i)
```

<a id="sym-2028055"></a>

## absl::container_internal::Generator::Generator

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/btree_test.h, строка 90 · function

```
absl::container_internal::Generator::Generator(int m)
```

AST · строки 90–90

```
90 Инициализирует — : maxval(m)
90 Пустое тело функции.
```

<a id="sym-2028056"></a>

## absl::container_internal::Generator::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/btree_test.h, строка 91 · function

```
absl::Time absl::container_internal::Generator::operator ()(int i) const
```

Возвращает результат absl::FromUnixMillis с аргументами i. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–91

```
91 Возвращает absl::FromUnixMillis(i)
```

<a id="sym-2028057"></a>

## absl::container_internal::Generator::Generator

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/btree_test.h, строка 97 · function

```
absl::container_internal::Generator::Generator(int m)
```

AST · строки 97–97

```
97 Инициализирует — : maxval(m)
97 Пустое тело функции.
```

<a id="sym-2028058"></a>

## absl::container_internal::Generator::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/btree_test.h, строка 98 · function

```
std::string absl::container_internal::Generator::operator ()(int i) const
```

AST · строки 98–101

```
99 Объявляет — char buf[16];
100 Возвращает GenerateDigits(buf, i, maxval)
```

<a id="sym-2028059"></a>

## absl::container_internal::Generator::Generator

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/btree_test.h, строка 107 · function

```
absl::container_internal::Generator::Generator(int m)
```

AST · строки 107–107

```
107 Инициализирует — : maxval(m)
107 Пустое тело функции.
```

<a id="sym-2028060"></a>

## absl::container_internal::Generator::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/btree_test.h, строка 108 · function

```
Cord absl::container_internal::Generator::operator ()(int i) const
```

AST · строки 108–111

```
109 Объявляет — char buf[16];
110 Возвращает Cord(GenerateDigits(buf, i, maxval))
```

<a id="sym-2028061"></a>

## absl::container_internal::Generator::Generator

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/btree_test.h, строка 119 · function

```
absl::container_internal::Generator::Generator(int m)
```

AST · строки 119–119

```
119 Инициализирует — : tgen(m), ugen(m)
119 Пустое тело функции.
```

<a id="sym-2028062"></a>

## absl::container_internal::Generator::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/btree_test.h, строка 120 · function

```
std::pair<T,U> absl::container_internal::Generator::operator ()(int i) const
```

AST · строки 120–122

```
121 Возвращает std::make_pair(tgen(i), ugen(i))
```

<a id="sym-2028063"></a>

## absl::container_internal::GenerateNumbersWithSeed

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/btree_test.h, строка 126 · function

```
std::vector<int> absl::container_internal::GenerateNumbersWithSeed(int n,int maxval,int seed)
```

AST · строки 126–145

```
130 Объявляет — std::minstd_rand0 rng(seed);
132 Объявляет — std::vector<int> values;
133 Объявляет — absl::flat_hash_set<int> unique_values;
134 Если (values.size() < n)
135   Цикл — for (int i = values.size(); i < n; i++)
136     Объявляет — int value;
137     Тело цикла — do
138       Записывает в value значение static_cast<int>(rng()) % (maxval + 1)
137     Условие продолжения — (!unique_values.insert(value).second)
141     Вызывает values.push_back(value)
144 Возвращает values
```

<a id="sym-2028064"></a>

## absl::container_internal::GenerateValuesWithSeed

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/btree_test.h, строка 149 · function

```
std::vector<V> absl::container_internal::GenerateValuesWithSeed(int n,int maxval,int seed)
```

AST · строки 149–160

```
150 Объявляет — const std::vector<int> nums = GenerateNumbersWithSeed(n, maxval, seed);
151 Объявляет — Generator<V> gen(maxval);
152 Объявляет — std::vector<V> vec;
154 Вызывает vec.reserve(n)
155 Цикл — for (int i = 0; i < n; i++)
156   Вызывает vec.push_back(gen(nums[i]))
159 Возвращает vec
```

<a id="sym-2028065"></a>

## absl::FixedArray::NoexceptCopyable

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/fixed_array.h, строка 91 · function

```
bool absl::FixedArray::NoexceptCopyable()
```

AST · строки 91–94

```
92 Возвращает std::is_nothrow_copy_constructible<StorageElement>::value && absl::allocator_is_nothrow<allocator_type>::value
```

<a id="sym-2028066"></a>

## absl::FixedArray::NoexceptMovable

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/fixed_array.h, строка 95 · function

```
bool absl::FixedArray::NoexceptMovable()
```

AST · строки 95–98

```
96 Возвращает std::is_nothrow_move_constructible<StorageElement>::value && absl::allocator_is_nothrow<allocator_type>::value
```

<a id="sym-2028067"></a>

## absl::FixedArray::DefaultConstructorIsNonTrivial

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/fixed_array.h, строка 99 · function

```
bool absl::FixedArray::DefaultConstructorIsNonTrivial()
```

AST · строки 99–101

```
100 Возвращает !absl::is_trivially_default_constructible<StorageElement>::value
```

<a id="sym-2028068"></a>

## absl::FixedArray::FixedArray

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/fixed_array.h, строка 121 · function

```
absl::FixedArray::FixedArray(const FixedArray & other,const allocator_type & a=allocator_type ())
```

AST · строки 121–124

```
124 Инициализирует — : FixedArray(other.begin(), other.end(), a)
124 Пустое тело функции.
```

<a id="sym-2028069"></a>

## absl::FixedArray::FixedArray

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/fixed_array.h, строка 126 · function

```
absl::FixedArray::FixedArray(FixedArray && other,const allocator_type & a=allocator_type ())
```

AST · строки 126–130

```
129 Инициализирует — : FixedArray(std::make_move_iterator(other.begin()), std::make_move_iterator(other.end()), a)
130 Пустое тело функции.
```

<a id="sym-2028070"></a>

## absl::FixedArray::FixedArray

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/fixed_array.h, строка 134 · function

```
absl::FixedArray::FixedArray(size_type n,const allocator_type & a=allocator_type ())
```

AST · строки 134–140

```
135 Инициализирует — : storage_(n, a)
136 Если (DefaultConstructorIsNonTrivial())
137   Вызывает memory_internal::ConstructRange(storage_.alloc(), storage_.begin(), storage_.end())
```

<a id="sym-2028071"></a>

## absl::FixedArray::FixedArray

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/fixed_array.h, строка 143 · function

```
absl::FixedArray::FixedArray(size_type n,const value_type & val,const allocator_type & a=allocator_type ())
```

AST · строки 143–148

```
145 Инициализирует — : storage_(n, a)
146 Вызывает memory_internal::ConstructRange(storage_.alloc(), storage_.begin(), storage_.end(), val)
```

<a id="sym-2028072"></a>

## absl::FixedArray::FixedArray

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/fixed_array.h, строка 151 · function

```
absl::FixedArray::FixedArray(std::initializer_list<value_type> init_list,const allocator_type & a=allocator_type ())
```

AST · строки 151–153

```
153 Инициализирует — : FixedArray(init_list.begin(), init_list.end(), a)
153 Пустое тело функции.
```

<a id="sym-2028073"></a>

## absl::FixedArray::FixedArray

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/fixed_array.h, строка 159 · function

```
absl::FixedArray::FixedArray(Iterator first,Iterator last,const allocator_type & a=allocator_type ())
```

AST · строки 159–163

```
161 Инициализирует — : storage_(std::distance(first, last), a)
162 Вызывает memory_internal::CopyRange(storage_.alloc(), storage_.begin(), first, last)
```

<a id="sym-2028074"></a>

## absl::FixedArray::~FixedArray

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/fixed_array.h, строка 165 · function

```
absl::FixedArray::~FixedArray()
```

AST · строки 165–169

```
166 Цикл — for (auto* cur = storage_.begin(); cur != storage_.end(); ++cur)
167   Вызывает AllocatorTraits::destroy(storage_.alloc(), cur)
```

<a id="sym-2028075"></a>

## absl::FixedArray::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/fixed_array.h, строка 173 · prototype

```
void absl::FixedArray::operator =(FixedArray &&)
```

Явное объявление · строки 173–173

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2028076"></a>

## absl::FixedArray::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/fixed_array.h, строка 174 · prototype

```
void absl::FixedArray::operator =(const FixedArray &)
```

Явное объявление · строки 174–174

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2028077"></a>

## absl::FixedArray::size

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/fixed_array.h, строка 179 · function

```
size_type absl::FixedArray::size() const
```

Возвращает результат storage_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 179–179

```
179 Возвращает storage_.size()
```

<a id="sym-2028078"></a>

## absl::FixedArray::max_size

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/fixed_array.h, строка 186 · function

```
size_type absl::FixedArray::max_size() const
```

AST · строки 186–188

```
187 Возвращает (std::numeric_limits<difference_type>::max)() / sizeof(value_type)
```

<a id="sym-2028079"></a>

## absl::FixedArray::empty

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/fixed_array.h, строка 193 · function

```
bool absl::FixedArray::empty() const
```

AST · строки 193–193

```
193 Возвращает size() == 0
```

<a id="sym-2028080"></a>

## absl::FixedArray::memsize

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/fixed_array.h, строка 198 · function

```
size_t absl::FixedArray::memsize() const
```

AST · строки 198–198

```
198 Возвращает size() * sizeof(value_type)
```

<a id="sym-2028081"></a>

## absl::FixedArray::data

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/fixed_array.h, строка 204 · function

```
const_pointer absl::FixedArray::data() const
```

AST · строки 204–204

```
204 Возвращает AsValueType(storage_.begin())
```

<a id="sym-2028082"></a>

## absl::FixedArray::data

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/fixed_array.h, строка 209 · function

```
pointer absl::FixedArray::data()
```

AST · строки 209–209

```
209 Возвращает AsValueType(storage_.begin())
```

<a id="sym-2028083"></a>

## absl::FixedArray::operator []

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/fixed_array.h, строка 215 · function

```
reference absl::FixedArray::operator [](size_type i)
```

AST · строки 215–218

```
216 Вызывает ABSL_HARDENING_ASSERT(i < size())
217 Возвращает data()[i]
```

<a id="sym-2028084"></a>

## absl::FixedArray::operator []

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/fixed_array.h, строка 223 · function

```
const_reference absl::FixedArray::operator [](size_type i) const
```

AST · строки 223–226

```
224 Вызывает ABSL_HARDENING_ASSERT(i < size())
225 Возвращает data()[i]
```

<a id="sym-2028085"></a>

## absl::FixedArray::at

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/fixed_array.h, строка 232 · function

```
reference absl::FixedArray::at(size_type i)
```

AST · строки 232–237

```
233 Если (ABSL_PREDICT_FALSE(i >= size()))
234   Вызывает base_internal::ThrowStdOutOfRange("FixedArray::at failed bounds check")
236 Возвращает data()[i]
```

<a id="sym-2028086"></a>

## absl::FixedArray::at

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/fixed_array.h, строка 241 · function

```
const_reference absl::FixedArray::at(size_type i) const
```

AST · строки 241–246

```
242 Если (ABSL_PREDICT_FALSE(i >= size()))
243   Вызывает base_internal::ThrowStdOutOfRange("FixedArray::at failed bounds check")
245 Возвращает data()[i]
```

<a id="sym-2028087"></a>

## absl::FixedArray::front

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/fixed_array.h, строка 251 · function

```
reference absl::FixedArray::front()
```

AST · строки 251–254

```
252 Вызывает ABSL_HARDENING_ASSERT(!empty())
253 Возвращает data()[0]
```

<a id="sym-2028088"></a>

## absl::FixedArray::front

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/fixed_array.h, строка 258 · function

```
const_reference absl::FixedArray::front() const
```

AST · строки 258–261

```
259 Вызывает ABSL_HARDENING_ASSERT(!empty())
260 Возвращает data()[0]
```

<a id="sym-2028089"></a>

## absl::FixedArray::back

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/fixed_array.h, строка 266 · function

```
reference absl::FixedArray::back()
```

AST · строки 266–269

```
267 Вызывает ABSL_HARDENING_ASSERT(!empty())
268 Возвращает data()[size() - 1]
```

<a id="sym-2028090"></a>

## absl::FixedArray::back

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/fixed_array.h, строка 273 · function

```
const_reference absl::FixedArray::back() const
```

AST · строки 273–276

```
274 Вызывает ABSL_HARDENING_ASSERT(!empty())
275 Возвращает data()[size() - 1]
```

<a id="sym-2028091"></a>

## absl::FixedArray::begin

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/fixed_array.h, строка 281 · function

```
iterator absl::FixedArray::begin()
```

Возвращает результат data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 281–281

```
281 Возвращает data()
```

<a id="sym-2028092"></a>

## absl::FixedArray::begin

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/fixed_array.h, строка 285 · function

```
const_iterator absl::FixedArray::begin() const
```

Возвращает результат data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 285–285

```
285 Возвращает data()
```

<a id="sym-2028093"></a>

## absl::FixedArray::cbegin

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/fixed_array.h, строка 290 · function

```
const_iterator absl::FixedArray::cbegin() const
```

Возвращает результат begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 290–290

```
290 Возвращает begin()
```

<a id="sym-2028094"></a>

## absl::FixedArray::end

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/fixed_array.h, строка 295 · function

```
iterator absl::FixedArray::end()
```

AST · строки 295–295

```
295 Возвращает data() + size()
```

<a id="sym-2028095"></a>

## absl::FixedArray::end

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/fixed_array.h, строка 299 · function

```
const_iterator absl::FixedArray::end() const
```

AST · строки 299–299

```
299 Возвращает data() + size()
```

<a id="sym-2028096"></a>

## absl::FixedArray::cend

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/fixed_array.h, строка 304 · function

```
const_iterator absl::FixedArray::cend() const
```

Возвращает результат end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 304–304

```
304 Возвращает end()
```

<a id="sym-2028097"></a>

## absl::FixedArray::rbegin

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/fixed_array.h, строка 309 · function

```
reverse_iterator absl::FixedArray::rbegin()
```

AST · строки 309–309

```
309 Возвращает reverse_iterator(end())
```

<a id="sym-2028098"></a>

## absl::FixedArray::rbegin

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/fixed_array.h, строка 313 · function

```
const_reverse_iterator absl::FixedArray::rbegin() const
```

AST · строки 313–315

```
314 Возвращает const_reverse_iterator(end())
```

<a id="sym-2028099"></a>

## absl::FixedArray::crbegin

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/fixed_array.h, строка 320 · function

```
const_reverse_iterator absl::FixedArray::crbegin() const
```

Возвращает результат rbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 320–320

```
320 Возвращает rbegin()
```

<a id="sym-2028100"></a>

## absl::FixedArray::rend

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/fixed_array.h, строка 325 · function

```
reverse_iterator absl::FixedArray::rend()
```

AST · строки 325–325

```
325 Возвращает reverse_iterator(begin())
```

<a id="sym-2028101"></a>

## absl::FixedArray::rend

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/fixed_array.h, строка 329 · function

```
const_reverse_iterator absl::FixedArray::rend() const
```

AST · строки 329–331

```
330 Возвращает const_reverse_iterator(begin())
```

<a id="sym-2028102"></a>

## absl::FixedArray::crend

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/fixed_array.h, строка 336 · function

```
const_reverse_iterator absl::FixedArray::crend() const
```

Возвращает результат rend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 336–336

```
336 Возвращает rend()
```

<a id="sym-2028103"></a>

## absl::FixedArray::fill

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/fixed_array.h, строка 341 · function

```
void absl::FixedArray::fill(const value_type & val)
```

AST · строки 341–341

```
341 Вызывает std::fill(begin(), end(), val)
```

<a id="sym-2028104"></a>

## absl::operator ==

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/fixed_array.h, строка 345 · function

```
bool absl::operator ==(const FixedArray & lhs,const FixedArray & rhs)
```

AST · строки 345–347

```
346 Возвращает absl::equal(lhs.begin(), lhs.end(), rhs.begin(), rhs.end())
```

<a id="sym-2028105"></a>

## absl::operator !=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/fixed_array.h, строка 349 · function

```
bool absl::operator !=(const FixedArray & lhs,const FixedArray & rhs)
```

AST · строки 349–351

```
350 Возвращает !(lhs == rhs)
```

<a id="sym-2028106"></a>

## absl::operator <

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/fixed_array.h, строка 353 · function

```
bool absl::operator <(const FixedArray & lhs,const FixedArray & rhs)
```

AST · строки 353–356

```
354 Возвращает std::lexicographical_compare(lhs.begin(), lhs.end(), rhs.begin(), rhs.end())
```

<a id="sym-2028107"></a>

## absl::operator >

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/fixed_array.h, строка 358 · function

```
bool absl::operator >(const FixedArray & lhs,const FixedArray & rhs)
```

Результат определяет оператор < для левого операнда rhs и правого операнда lhs.

AST · строки 358–360

```
359 Возвращает rhs < lhs
```

<a id="sym-2028108"></a>

## absl::operator <=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/fixed_array.h, строка 362 · function

```
bool absl::operator <=(const FixedArray & lhs,const FixedArray & rhs)
```

AST · строки 362–364

```
363 Возвращает !(rhs < lhs)
```

<a id="sym-2028109"></a>

## absl::operator >=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/fixed_array.h, строка 366 · function

```
bool absl::operator >=(const FixedArray & lhs,const FixedArray & rhs)
```

AST · строки 366–368

```
367 Возвращает !(lhs < rhs)
```

<a id="sym-2028110"></a>

## absl::AbslHashValue

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/fixed_array.h, строка 371 · function

```
H absl::AbslHashValue(H h,const FixedArray & v)
```

AST · строки 371–374

```
372 Возвращает H::combine(H::combine_contiguous(std::move(h), v.data(), v.size()), v.size())
```

<a id="sym-2028111"></a>

## absl::FixedArray::AsValueType

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/fixed_array.h, строка 407 · function

```
pointer absl::FixedArray::AsValueType(pointer ptr)
```

AST · строки 407–407

```
407 Возвращает ptr
```

<a id="sym-2028112"></a>

## absl::FixedArray::AsValueType

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/fixed_array.h, строка 408 · function

```
pointer absl::FixedArray::AsValueType(StorageElementWrapper<value_type> * ptr)
```

Возвращает результат std::addressof с аргументами ptr->array. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 408–410

```
409 Возвращает std::addressof(ptr->array)
```

<a id="sym-2028113"></a>

## absl::FixedArray::NonEmptyInlinedStorage::data

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/fixed_array.h, строка 417 · function

```
StorageElement * absl::FixedArray::NonEmptyInlinedStorage::data()
```

AST · строки 417–417

```
417 Возвращает reinterpret_cast<StorageElement*>(buff_)
```

<a id="sym-2028114"></a>

## absl::FixedArray::NonEmptyInlinedStorage::AnnotateConstruct

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/fixed_array.h, строка 418 · prototype

```
void absl::FixedArray::NonEmptyInlinedStorage::AnnotateConstruct(size_type n)
```

Реализация для этой записи пока не установлена.

<a id="sym-2028115"></a>

## absl::FixedArray::NonEmptyInlinedStorage::AnnotateDestruct

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/fixed_array.h, строка 419 · prototype

```
void absl::FixedArray::NonEmptyInlinedStorage::AnnotateDestruct(size_type n)
```

Реализация для этой записи пока не установлена.

<a id="sym-2028116"></a>

## absl::FixedArray::NonEmptyInlinedStorage::RedzoneBegin

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/fixed_array.h, строка 422 · function

```
void * absl::FixedArray::NonEmptyInlinedStorage::RedzoneBegin()
```

Применяет унарный оператор & к redzone_begin_ и возвращает результат.

AST · строки 422–422

```
422 Возвращает &redzone_begin_
```

<a id="sym-2028117"></a>

## absl::FixedArray::NonEmptyInlinedStorage::RedzoneEnd

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/fixed_array.h, строка 423 · function

```
void * absl::FixedArray::NonEmptyInlinedStorage::RedzoneEnd()
```

AST · строки 423–423

```
423 Возвращает &redzone_end_ + 1
```

<a id="sym-2028118"></a>

## absl::FixedArray::NonEmptyInlinedStorage::ABSL_ADDRESS_SANITIZER_REDZONE

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/fixed_array.h, строка 427 · prototype

```
absl::FixedArray::NonEmptyInlinedStorage::ABSL_ADDRESS_SANITIZER_REDZONE(redzone_begin_)
```

[Одноимённые определения макроса](macros.md#macro-1)

<a id="sym-2028119"></a>

## absl::FixedArray::NonEmptyInlinedStorage::ABSL_ADDRESS_SANITIZER_REDZONE

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/fixed_array.h, строка 429 · prototype

```
absl::FixedArray::NonEmptyInlinedStorage::ABSL_ADDRESS_SANITIZER_REDZONE(redzone_end_)
```

[Одноимённые определения макроса](macros.md#macro-1)

<a id="sym-2028120"></a>

## absl::FixedArray::EmptyInlinedStorage::data

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/fixed_array.h, строка 434 · function

```
StorageElement * absl::FixedArray::EmptyInlinedStorage::data()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 434–434

```
434 Возвращает nullptr
```

<a id="sym-2028121"></a>

## absl::FixedArray::EmptyInlinedStorage::AnnotateConstruct

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/fixed_array.h, строка 435 · function

```
void absl::FixedArray::EmptyInlinedStorage::AnnotateConstruct(size_type)
```

AST · строки 435–435

```
435 Пустое тело функции.
```

<a id="sym-2028122"></a>

## absl::FixedArray::EmptyInlinedStorage::AnnotateDestruct

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/fixed_array.h, строка 436 · function

```
void absl::FixedArray::EmptyInlinedStorage::AnnotateDestruct(size_type)
```

AST · строки 436–436

```
436 Пустое тело функции.
```

<a id="sym-2028123"></a>

## absl::FixedArray::Storage::Storage

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/fixed_array.h, строка 453 · function

```
absl::FixedArray::Storage::Storage(size_type n,const allocator_type & a)
```

AST · строки 453–454

```
454 Инициализирует — : size_alloc_(n, a), data_(InitializeData())
454 Пустое тело функции.
```

<a id="sym-2028124"></a>

## absl::FixedArray::Storage::~Storage

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/fixed_array.h, строка 456 · function

```
absl::FixedArray::Storage::~Storage()
```

AST · строки 456–462

```
457 Если (UsingInlinedStorage(size()))
458   Вызывает InlinedStorage::AnnotateDestruct(size())
459 Иначе
460   Вызывает AllocatorTraits::deallocate(alloc(), AsValueType(begin()), size())
```

<a id="sym-2028125"></a>

## absl::FixedArray::Storage::size

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/fixed_array.h, строка 464 · function

```
size_type absl::FixedArray::Storage::size() const
```

AST · строки 464–464

```
464 Возвращает size_alloc_.template get<0>()
```

<a id="sym-2028126"></a>

## absl::FixedArray::Storage::begin

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/fixed_array.h, строка 465 · function

```
StorageElement * absl::FixedArray::Storage::begin() const
```

AST · строки 465–465

```
465 Возвращает data_
```

<a id="sym-2028127"></a>

## absl::FixedArray::Storage::end

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/fixed_array.h, строка 466 · function

```
StorageElement * absl::FixedArray::Storage::end() const
```

AST · строки 466–466

```
466 Возвращает begin() + size()
```

<a id="sym-2028128"></a>

## absl::FixedArray::Storage::alloc

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/fixed_array.h, строка 467 · function

```
allocator_type & absl::FixedArray::Storage::alloc()
```

Границы Ctags · строки 467–467

```
467 Возвращает size_alloc_.template get<1>()
```

<a id="sym-2028129"></a>

## absl::FixedArray::Storage::UsingInlinedStorage

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/fixed_array.h, строка 470 · function

```
bool absl::FixedArray::Storage::UsingInlinedStorage(size_type n)
```

Результат определяет оператор <= для левого операнда n и правого операнда inline_elements.

AST · строки 470–472

```
471 Возвращает n <= inline_elements
```

<a id="sym-2028130"></a>

## absl::FixedArray::Storage::InitializeData

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/fixed_array.h, строка 477 · function

```
ABSL_ATTRIBUTE_NOINLINE StorageElement * absl::FixedArray::Storage::InitializeData()
```

AST · строки 477–485

```
478 Если (UsingInlinedStorage(size()))
479   Вызывает InlinedStorage::AnnotateConstruct(size())
480   Возвращает InlinedStorage::data()
481 Иначе
482   Возвращает reinterpret_cast<StorageElement*>( AllocatorTraits::allocate(alloc(), size()))
```

<a id="sym-2028131"></a>

## absl::FixedArray::NonEmptyInlinedStorage::AnnotateConstruct

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/fixed_array.h, строка 505 · function

```
void absl::FixedArray::NonEmptyInlinedStorage::AnnotateConstruct(typename FixedArray<T,N,A>::size_type n)
```

Границы Ctags · строки 505–515

```
507 Ветка препроцессора — #ifdef ABSL_HAVE_ADDRESS_SANITIZER
508   Если (!n)
508     Завершает вызов без значения
509   Вызывает ABSL_ANNOTATE_CONTIGUOUS_CONTAINER(data(), RedzoneEnd(), RedzoneEnd(), data() + n)
511   Вызывает ABSL_ANNOTATE_CONTIGUOUS_CONTAINER(RedzoneBegin(), data(), data(), RedzoneBegin())
514 Вызывает static_cast<void>(n)
```

<a id="sym-2028132"></a>

## absl::FixedArray::NonEmptyInlinedStorage::AnnotateDestruct

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/fixed_array.h, строка 518 · function

```
void absl::FixedArray::NonEmptyInlinedStorage::AnnotateDestruct(typename FixedArray<T,N,A>::size_type n)
```

Границы Ctags · строки 518–528

```
520 Ветка препроцессора — #ifdef ABSL_HAVE_ADDRESS_SANITIZER
521   Если (!n)
521     Завершает вызов без значения
522   Вызывает ABSL_ANNOTATE_CONTIGUOUS_CONTAINER(data(), RedzoneEnd(), data() + n, RedzoneEnd())
524   Вызывает ABSL_ANNOTATE_CONTIGUOUS_CONTAINER(RedzoneBegin(), data(), RedzoneBegin(), data())
527 Вызывает static_cast<void>(n)
```

<a id="sym-2028133"></a>

## absl::flat_hash_map::flat_hash_map

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/flat_hash_map.h, строка 159 · function

```
absl::flat_hash_map::flat_hash_map()
```

AST · строки 159–159

```
159 Пустое тело функции.
```

<a id="sym-2028134"></a>

## absl::erase_if

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/flat_hash_map.h, строка 552 · function

```
flat_hash_map<K,V,H,E,A>::size_type absl::erase_if(flat_hash_map<K,V,H,E,A> & c,Predicate pred)
```

Возвращает результат container_internal::EraseIf с аргументами pred, &c. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 552–555

```
554 Возвращает container_internal::EraseIf(pred, &c)
```

<a id="sym-2028135"></a>

## absl::container_internal::FlatHashMapPolicy::construct

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/flat_hash_map.h, строка 568 · function

```
void absl::container_internal::FlatHashMapPolicy::construct(Allocator * alloc,slot_type * slot,Args &&...args)
```

AST · строки 568–570

```
569 Вызывает slot_policy::construct(alloc, slot, std::forward<Args>(args)...)
```

<a id="sym-2028136"></a>

## absl::container_internal::FlatHashMapPolicy::destroy

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/flat_hash_map.h, строка 573 · function

```
void absl::container_internal::FlatHashMapPolicy::destroy(Allocator * alloc,slot_type * slot)
```

Передаёт управление slot_policy::destroy с аргументами alloc, slot. Сам вызов записан как отдельная инструкция.

AST · строки 573–575

```
574 Вызывает slot_policy::destroy(alloc, slot)
```

<a id="sym-2028137"></a>

## absl::container_internal::FlatHashMapPolicy::transfer

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/flat_hash_map.h, строка 578 · function

```
void absl::container_internal::FlatHashMapPolicy::transfer(Allocator * alloc,slot_type * new_slot,slot_type * old_slot)
```

Передаёт управление slot_policy::transfer с аргументами alloc, new_slot, old_slot. Сам вызов записан как отдельная инструкция.

AST · строки 578–581

```
580 Вызывает slot_policy::transfer(alloc, new_slot, old_slot)
```

<a id="sym-2028138"></a>

## absl::container_internal::FlatHashMapPolicy::apply

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/flat_hash_map.h, строка 586 · function

```
decltype(absl::container_internal::DecomposePair (std::declval<F> (),std::declval<Args> ()...)) absl::container_internal::FlatHashMapPolicy::apply(F && f,Args &&...args)
```

AST · строки 586–589

```
587 Возвращает absl::container_internal::DecomposePair(std::forward<F>(f), std::forward<Args>(args)...)
```

<a id="sym-2028139"></a>

## absl::container_internal::FlatHashMapPolicy::space_used

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/flat_hash_map.h, строка 591 · function

```
size_t absl::container_internal::FlatHashMapPolicy::space_used(const slot_type *)
```

AST · строки 591–591

```
591 Возвращает 0
```

<a id="sym-2028140"></a>

## absl::container_internal::FlatHashMapPolicy::element

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/flat_hash_map.h, строка 593 · function

```
std::pair<const K,V> & absl::container_internal::FlatHashMapPolicy::element(slot_type * slot)
```

Границы Ctags · строки 593–593

```
593 Возвращает slot->value
```

<a id="sym-2028141"></a>

## absl::container_internal::FlatHashMapPolicy::value

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/flat_hash_map.h, строка 595 · function

```
V & absl::container_internal::FlatHashMapPolicy::value(std::pair<const K,V> * kv)
```

Границы Ctags · строки 595–595

```
595 Возвращает kv->second
```

<a id="sym-2028142"></a>

## absl::container_internal::FlatHashMapPolicy::value

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/flat_hash_map.h, строка 596 · function

```
const V & absl::container_internal::FlatHashMapPolicy::value(const std::pair<const K,V> * kv)
```

Границы Ctags · строки 596–596

```
596 Возвращает kv->second
```

<a id="sym-2028143"></a>

## absl::flat_hash_set::flat_hash_set

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/flat_hash_set.h, строка 151 · function

```
absl::flat_hash_set::flat_hash_set()
```

AST · строки 151–151

```
151 Пустое тело функции.
```

<a id="sym-2028144"></a>

## absl::erase_if

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/flat_hash_set.h, строка 452 · function

```
flat_hash_set<T,H,E,A>::size_type absl::erase_if(flat_hash_set<T,H,E,A> & c,Predicate pred)
```

Возвращает результат container_internal::EraseIf с аргументами pred, &c. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 452–455

```
454 Возвращает container_internal::EraseIf(pred, &c)
```

<a id="sym-2028145"></a>

## absl::container_internal::FlatHashSetPolicy::construct

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/flat_hash_set.h, строка 467 · function

```
void absl::container_internal::FlatHashSetPolicy::construct(Allocator * alloc,slot_type * slot,Args &&...args)
```

AST · строки 467–470

```
468 Вызывает absl::allocator_traits<Allocator>::construct(*alloc, slot, std::forward<Args>(args)...)
```

<a id="sym-2028146"></a>

## absl::container_internal::FlatHashSetPolicy::destroy

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/flat_hash_set.h, строка 473 · function

```
void absl::container_internal::FlatHashSetPolicy::destroy(Allocator * alloc,slot_type * slot)
```

AST · строки 473–475

```
474 Вызывает absl::allocator_traits<Allocator>::destroy(*alloc, slot)
```

<a id="sym-2028147"></a>

## absl::container_internal::FlatHashSetPolicy::element

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/flat_hash_set.h, строка 477 · function

```
T & absl::container_internal::FlatHashSetPolicy::element(slot_type * slot)
```

Границы Ctags · строки 477–477

```
477 Возвращает *slot
```

<a id="sym-2028148"></a>

## absl::container_internal::FlatHashSetPolicy::apply

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/flat_hash_set.h, строка 482 · function

```
decltype(absl::container_internal::DecomposeValue (std::declval<F> (),std::declval<Args> ()...)) absl::container_internal::FlatHashSetPolicy::apply(F && f,Args &&...args)
```

AST · строки 482–485

```
483 Возвращает absl::container_internal::DecomposeValue( std::forward<F>(f), std::forward<Args>(args)...)
```

<a id="sym-2028149"></a>

## absl::container_internal::FlatHashSetPolicy::space_used

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/flat_hash_set.h, строка 487 · function

```
size_t absl::container_internal::FlatHashSetPolicy::space_used(const T *)
```

AST · строки 487–487

```
487 Возвращает 0
```

<a id="sym-2028150"></a>

## absl::InlinedVector::InlinedVector

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/inlined_vector.h, строка 126 · function

```
absl::InlinedVector::InlinedVector()
```

AST · строки 126–126

```
126 Инициализирует — : storage_()
126 Пустое тело функции.
```

<a id="sym-2028151"></a>

## absl::InlinedVector::InlinedVector

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/inlined_vector.h, строка 129 · function

```
absl::InlinedVector::InlinedVector(const allocator_type & allocator)
```

AST · строки 129–130

```
130 Инициализирует — : storage_(allocator)
130 Пустое тело функции.
```

<a id="sym-2028152"></a>

## absl::InlinedVector::InlinedVector

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/inlined_vector.h, строка 133 · function

```
absl::InlinedVector::InlinedVector(size_type n,const allocator_type & allocator=allocator_type ())
```

AST · строки 133–137

```
135 Инициализирует — : storage_(allocator)
136 Вызывает storage_.Initialize(DefaultValueAdapter<A>(), n)
```

<a id="sym-2028153"></a>

## absl::InlinedVector::InlinedVector

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/inlined_vector.h, строка 140 · function

```
absl::InlinedVector::InlinedVector(size_type n,const_reference v,const allocator_type & allocator=allocator_type ())
```

AST · строки 140–144

```
142 Инициализирует — : storage_(allocator)
143 Вызывает storage_.Initialize(CopyValueAdapter<A>(std::addressof(v)), n)
```

<a id="sym-2028154"></a>

## absl::InlinedVector::InlinedVector

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/inlined_vector.h, строка 147 · function

```
absl::InlinedVector::InlinedVector(std::initializer_list<value_type> list,const allocator_type & allocator=allocator_type ())
```

AST · строки 147–149

```
149 Инициализирует — : InlinedVector(list.begin(), list.end(), allocator)
149 Пустое тело функции.
```

<a id="sym-2028155"></a>

## absl::InlinedVector::InlinedVector

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/inlined_vector.h, строка 159 · function

```
absl::InlinedVector::InlinedVector(ForwardIterator first,ForwardIterator last,const allocator_type & allocator=allocator_type ())
```

AST · строки 159–164

```
161 Инициализирует — : storage_(allocator)
162 Вызывает storage_.Initialize(IteratorValueAdapter<A, ForwardIterator>(first), static_cast<size_t>(std::distance(first, last)))
```

<a id="sym-2028156"></a>

## absl::InlinedVector::InlinedVector

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/inlined_vector.h, строка 170 · function

```
absl::InlinedVector::InlinedVector(InputIterator first,InputIterator last,const allocator_type & allocator=allocator_type ())
```

AST · строки 170–174

```
172 Инициализирует — : storage_(allocator)
173 Вызывает std::copy(first, last, std::back_inserter(*this))
```

<a id="sym-2028157"></a>

## absl::InlinedVector::InlinedVector

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/inlined_vector.h, строка 178 · function

```
absl::InlinedVector::InlinedVector(const InlinedVector & other)
```

AST · строки 178–179

```
179 Инициализирует — : InlinedVector(other, other.storage_.GetAllocator())
179 Пустое тело функции.
```

<a id="sym-2028158"></a>

## absl::InlinedVector::InlinedVector

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/inlined_vector.h, строка 183 · function

```
absl::InlinedVector::InlinedVector(const InlinedVector & other,const allocator_type & allocator)
```

AST · строки 183–193

```
184 Инициализирует — : storage_(allocator)
185 Если (other.empty())
187 Иначе
187   Если (IsMemcpyOk<A>::value && !other.storage_.GetIsAllocated())
189     Вызывает storage_.MemcpyFrom(other.storage_)
190   Иначе
191     Вызывает storage_.InitFrom(other.storage_)
```

<a id="sym-2028159"></a>

## absl::InlinedVector::InlinedVector

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/inlined_vector.h, строка 209 · function

```
absl::InlinedVector::InlinedVector(InlinedVector && other)
```

AST · строки 209–233

```
212 Инициализирует — : storage_(other.storage_.GetAllocator())
213 Если (IsMemcpyOk<A>::value)
214   Вызывает storage_.MemcpyFrom(other.storage_)
216   Вызывает other.storage_.SetInlinedSize(0)
217 Иначе
217   Если (other.storage_.GetIsAllocated())
218     Вызывает storage_.SetAllocation({other.storage_.GetAllocatedData(), other.storage_.GetAllocatedCapacity()})
220     Вызывает storage_.SetAllocatedSize(other.storage_.GetSize())
222     Вызывает other.storage_.SetInlinedSize(0)
223   Иначе
224     Объявляет — IteratorValueAdapter<A, MoveIterator<A>> other_values( MoveIterator<A>(other.storage_.GetInlinedData()));
227     Вызывает inlined_vector_internal::ConstructElements<A>( storage_.GetAllocator(), storage_.GetInlinedData(), other_values, other.storage_.GetSize())
231     Вызывает storage_.SetInlinedSize(other.storage_.GetSize())
```

<a id="sym-2028160"></a>

## absl::InlinedVector::InlinedVector

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/inlined_vector.h, строка 242 · function

```
absl::InlinedVector::InlinedVector(InlinedVector && other,const allocator_type & allocator)
```

AST · строки 242–263

```
246 Инициализирует — : storage_(allocator)
247 Если (IsMemcpyOk<A>::value)
248   Вызывает storage_.MemcpyFrom(other.storage_)
250   Вызывает other.storage_.SetInlinedSize(0)
251 Иначе
251   Если ((storage_.GetAllocator() == other.storage_.GetAllocator()) && other.storage_.GetIsAllocated())
253     Вызывает storage_.SetAllocation({other.storage_.GetAllocatedData(), other.storage_.GetAllocatedCapacity()})
255     Вызывает storage_.SetAllocatedSize(other.storage_.GetSize())
257     Вызывает other.storage_.SetInlinedSize(0)
258   Иначе
259     Вызывает storage_.Initialize(IteratorValueAdapter<A, MoveIterator<A>>( MoveIterator<A>(other.data())), other.size())
```

<a id="sym-2028161"></a>

## absl::InlinedVector::~InlinedVector

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/inlined_vector.h, строка 265 · function

```
absl::InlinedVector::~InlinedVector()
```

AST · строки 265–265

```
265 Пустое тело функции.
```

<a id="sym-2028162"></a>

## absl::InlinedVector::empty

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/inlined_vector.h, строка 274 · function

```
bool absl::InlinedVector::empty() const
```

AST · строки 274–274

```
274 Возвращает !size()
```

<a id="sym-2028163"></a>

## absl::InlinedVector::size

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/inlined_vector.h, строка 279 · function

```
size_type absl::InlinedVector::size() const
```

Возвращает результат storage_.GetSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 279–279

```
279 Возвращает storage_.GetSize()
```

<a id="sym-2028164"></a>

## absl::InlinedVector::max_size

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/inlined_vector.h, строка 284 · function

```
size_type absl::InlinedVector::max_size() const
```

AST · строки 284–291

```
289 Возвращает (std::min)(AllocatorTraits<A>::max_size(storage_.GetAllocator()), (std::numeric_limits<size_type>::max)() / 2)
```

<a id="sym-2028165"></a>

## absl::InlinedVector::capacity

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/inlined_vector.h, строка 302 · function

```
size_type absl::InlinedVector::capacity() const
```

AST · строки 302–305

```
303 Возвращает storage_.GetIsAllocated() ? storage_.GetAllocatedCapacity() : storage_.GetInlinedCapacity()
```

<a id="sym-2028166"></a>

## absl::InlinedVector::data

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/inlined_vector.h, строка 313 · function

```
pointer absl::InlinedVector::data()
```

AST · строки 313–316

```
314 Возвращает storage_.GetIsAllocated() ? storage_.GetAllocatedData() : storage_.GetInlinedData()
```

<a id="sym-2028167"></a>

## absl::InlinedVector::data

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/inlined_vector.h, строка 323 · function

```
const_pointer absl::InlinedVector::data() const
```

AST · строки 323–326

```
324 Возвращает storage_.GetIsAllocated() ? storage_.GetAllocatedData() : storage_.GetInlinedData()
```

<a id="sym-2028168"></a>

## absl::InlinedVector::operator []

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/inlined_vector.h, строка 331 · function

```
reference absl::InlinedVector::operator [](size_type i)
```

AST · строки 331–334

```
332 Вызывает ABSL_HARDENING_ASSERT(i < size())
333 Возвращает data()[i]
```

<a id="sym-2028169"></a>

## absl::InlinedVector::operator []

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/inlined_vector.h, строка 338 · function

```
const_reference absl::InlinedVector::operator [](size_type i) const
```

AST · строки 338–341

```
339 Вызывает ABSL_HARDENING_ASSERT(i < size())
340 Возвращает data()[i]
```

<a id="sym-2028170"></a>

## absl::InlinedVector::at

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/inlined_vector.h, строка 349 · function

```
reference absl::InlinedVector::at(size_type i)
```

AST · строки 349–355

```
350 Если (ABSL_PREDICT_FALSE(i >= size()))
351   Вызывает base_internal::ThrowStdOutOfRange( "`InlinedVector::at(size_type)` failed bounds check")
354 Возвращает data()[i]
```

<a id="sym-2028171"></a>

## absl::InlinedVector::at

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/inlined_vector.h, строка 362 · function

```
const_reference absl::InlinedVector::at(size_type i) const
```

AST · строки 362–368

```
363 Если (ABSL_PREDICT_FALSE(i >= size()))
364   Вызывает base_internal::ThrowStdOutOfRange( "`InlinedVector::at(size_type) const` failed bounds check")
367 Возвращает data()[i]
```

<a id="sym-2028172"></a>

## absl::InlinedVector::front

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/inlined_vector.h, строка 373 · function

```
reference absl::InlinedVector::front()
```

AST · строки 373–376

```
374 Вызывает ABSL_HARDENING_ASSERT(!empty())
375 Возвращает data()[0]
```

<a id="sym-2028173"></a>

## absl::InlinedVector::front

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/inlined_vector.h, строка 380 · function

```
const_reference absl::InlinedVector::front() const
```

AST · строки 380–383

```
381 Вызывает ABSL_HARDENING_ASSERT(!empty())
382 Возвращает data()[0]
```

<a id="sym-2028174"></a>

## absl::InlinedVector::back

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/inlined_vector.h, строка 388 · function

```
reference absl::InlinedVector::back()
```

AST · строки 388–391

```
389 Вызывает ABSL_HARDENING_ASSERT(!empty())
390 Возвращает data()[size() - 1]
```

<a id="sym-2028175"></a>

## absl::InlinedVector::back

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/inlined_vector.h, строка 395 · function

```
const_reference absl::InlinedVector::back() const
```

AST · строки 395–398

```
396 Вызывает ABSL_HARDENING_ASSERT(!empty())
397 Возвращает data()[size() - 1]
```

<a id="sym-2028176"></a>

## absl::InlinedVector::begin

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/inlined_vector.h, строка 403 · function

```
iterator absl::InlinedVector::begin()
```

Возвращает результат data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 403–403

```
403 Возвращает data()
```

<a id="sym-2028177"></a>

## absl::InlinedVector::begin

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/inlined_vector.h, строка 407 · function

```
const_iterator absl::InlinedVector::begin() const
```

Возвращает результат data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 407–407

```
407 Возвращает data()
```

<a id="sym-2028178"></a>

## absl::InlinedVector::end

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/inlined_vector.h, строка 412 · function

```
iterator absl::InlinedVector::end()
```

AST · строки 412–412

```
412 Возвращает data() + size()
```

<a id="sym-2028179"></a>

## absl::InlinedVector::end

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/inlined_vector.h, строка 416 · function

```
const_iterator absl::InlinedVector::end() const
```

AST · строки 416–416

```
416 Возвращает data() + size()
```

<a id="sym-2028180"></a>

## absl::InlinedVector::cbegin

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/inlined_vector.h, строка 421 · function

```
const_iterator absl::InlinedVector::cbegin() const
```

Возвращает результат begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 421–421

```
421 Возвращает begin()
```

<a id="sym-2028181"></a>

## absl::InlinedVector::cend

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/inlined_vector.h, строка 426 · function

```
const_iterator absl::InlinedVector::cend() const
```

Возвращает результат end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 426–426

```
426 Возвращает end()
```

<a id="sym-2028182"></a>

## absl::InlinedVector::rbegin

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/inlined_vector.h, строка 431 · function

```
reverse_iterator absl::InlinedVector::rbegin()
```

AST · строки 431–431

```
431 Возвращает reverse_iterator(end())
```

<a id="sym-2028183"></a>

## absl::InlinedVector::rbegin

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/inlined_vector.h, строка 435 · function

```
const_reverse_iterator absl::InlinedVector::rbegin() const
```

AST · строки 435–437

```
436 Возвращает const_reverse_iterator(end())
```

<a id="sym-2028184"></a>

## absl::InlinedVector::rend

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/inlined_vector.h, строка 442 · function

```
reverse_iterator absl::InlinedVector::rend()
```

AST · строки 442–442

```
442 Возвращает reverse_iterator(begin())
```

<a id="sym-2028185"></a>

## absl::InlinedVector::rend

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/inlined_vector.h, строка 446 · function

```
const_reverse_iterator absl::InlinedVector::rend() const
```

AST · строки 446–448

```
447 Возвращает const_reverse_iterator(begin())
```

<a id="sym-2028186"></a>

## absl::InlinedVector::crbegin

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/inlined_vector.h, строка 453 · function

```
const_reverse_iterator absl::InlinedVector::crbegin() const
```

Возвращает результат rbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 453–453

```
453 Возвращает rbegin()
```

<a id="sym-2028187"></a>

## absl::InlinedVector::crend

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/inlined_vector.h, строка 459 · function

```
const_reverse_iterator absl::InlinedVector::crend() const
```

Возвращает результат rend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 459–459

```
459 Возвращает rend()
```

<a id="sym-2028188"></a>

## absl::InlinedVector::get_allocator

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/inlined_vector.h, строка 464 · function

```
allocator_type absl::InlinedVector::get_allocator() const
```

Возвращает результат storage_.GetAllocator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 464–464

```
464 Возвращает storage_.GetAllocator()
```

<a id="sym-2028189"></a>

## absl::InlinedVector::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/inlined_vector.h, строка 474 · function

```
InlinedVector & absl::InlinedVector::operator =(std::initializer_list<value_type> list)
```

Границы Ctags · строки 474–478

```
475 Вызывает assign(list.begin(), list.end())
477 Возвращает *this
```

<a id="sym-2028190"></a>

## absl::InlinedVector::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/inlined_vector.h, строка 482 · function

```
InlinedVector & absl::InlinedVector::operator =(const InlinedVector & other)
```

Границы Ctags · строки 482–489

```
483 Если (ABSL_PREDICT_TRUE(this != std::addressof(other)))
484   Объявляет — const_pointer other_data = other.data();
485   Вызывает assign(other_data, other_data + other.size())
488 Возвращает *this
```

<a id="sym-2028191"></a>

## absl::InlinedVector::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/inlined_vector.h, строка 496 · function

```
InlinedVector & absl::InlinedVector::operator =(InlinedVector && other)
```

Границы Ctags · строки 496–502

```
497 Если (ABSL_PREDICT_TRUE(this != std::addressof(other)))
498   Вызывает MoveAssignment(MoveAssignmentPolicy{}, std::move(other))
501 Возвращает *this
```

<a id="sym-2028192"></a>

## absl::InlinedVector::assign

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/inlined_vector.h, строка 507 · function

```
void absl::InlinedVector::assign(size_type n,const_reference v)
```

AST · строки 507–509

```
508 Вызывает storage_.Assign(CopyValueAdapter<A>(std::addressof(v)), n)
```

<a id="sym-2028193"></a>

## absl::InlinedVector::assign

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/inlined_vector.h, строка 513 · function

```
void absl::InlinedVector::assign(std::initializer_list<value_type> list)
```

AST · строки 513–515

```
514 Вызывает assign(list.begin(), list.end())
```

<a id="sym-2028194"></a>

## absl::InlinedVector::assign

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/inlined_vector.h, строка 523 · function

```
void absl::InlinedVector::assign(ForwardIterator first,ForwardIterator last)
```

AST · строки 523–526

```
524 Вызывает storage_.Assign(IteratorValueAdapter<A, ForwardIterator>(first), static_cast<size_t>(std::distance(first, last)))
```

<a id="sym-2028195"></a>

## absl::InlinedVector::assign

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/inlined_vector.h, строка 534 · function

```
void absl::InlinedVector::assign(InputIterator first,InputIterator last)
```

AST · строки 534–542

```
535 Объявляет — size_type i = 0;
536 Цикл — for (; i < size() && first != last; ++i, static_cast<void>(++first))
537   Записывает в data()[i] значение *first
540 Вызывает erase(data() + i, data() + size())
541 Вызывает std::copy(first, last, std::back_inserter(*this))
```

<a id="sym-2028196"></a>

## absl::InlinedVector::resize

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/inlined_vector.h, строка 550 · function

```
void absl::InlinedVector::resize(size_type n)
```

AST · строки 550–553

```
551 Вызывает ABSL_HARDENING_ASSERT(n <= max_size())
552 Вызывает storage_.Resize(DefaultValueAdapter<A>(), n)
```

<a id="sym-2028197"></a>

## absl::InlinedVector::resize

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/inlined_vector.h, строка 560 · function

```
void absl::InlinedVector::resize(size_type n,const_reference v)
```

AST · строки 560–563

```
561 Вызывает ABSL_HARDENING_ASSERT(n <= max_size())
562 Вызывает storage_.Resize(CopyValueAdapter<A>(std::addressof(v)), n)
```

<a id="sym-2028198"></a>

## absl::InlinedVector::insert

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/inlined_vector.h, строка 569 · function

```
iterator absl::InlinedVector::insert(const_iterator pos,const_reference v)
```

Возвращает результат emplace с аргументами pos, v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 569–571

```
570 Возвращает emplace(pos, v)
```

<a id="sym-2028199"></a>

## absl::InlinedVector::insert

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/inlined_vector.h, строка 575 · function

```
iterator absl::InlinedVector::insert(const_iterator pos,value_type && v)
```

AST · строки 575–577

```
576 Возвращает emplace(pos, std::move(v))
```

<a id="sym-2028200"></a>

## absl::InlinedVector::insert

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/inlined_vector.h, строка 582 · function

```
iterator absl::InlinedVector::insert(const_iterator pos,size_type n,const_reference v)
```

AST · строки 582–605

```
583 Вызывает ABSL_HARDENING_ASSERT(pos >= begin())
584 Вызывает ABSL_HARDENING_ASSERT(pos <= end())
586 Если (ABSL_PREDICT_TRUE(n != 0))
587   Объявляет — value_type dealias = v;
593   Ветка препроцессора — #if !defined(__clang__) && defined(__GNUC__)
594     Операция — #pragma GCC diagnostic push
595     Операция — #pragma GCC diagnostic ignored "-Wmaybe-uninitialized"
597   Возвращает storage_.Insert(pos, CopyValueAdapter<A>(std::addressof(dealias)), n)
599   Ветка препроцессора — #if !defined(__clang__) && defined(__GNUC__)
600     Операция — #pragma GCC diagnostic pop
602 Иначе
603   Возвращает const_cast<iterator>(pos)
```

<a id="sym-2028201"></a>

## absl::InlinedVector::insert

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/inlined_vector.h, строка 610 · function

```
iterator absl::InlinedVector::insert(const_iterator pos,std::initializer_list<value_type> list)
```

AST · строки 610–612

```
611 Возвращает insert(pos, list.begin(), list.end())
```

<a id="sym-2028202"></a>

## absl::InlinedVector::insert

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/inlined_vector.h, строка 621 · function

```
iterator absl::InlinedVector::insert(const_iterator pos,ForwardIterator first,ForwardIterator last)
```

AST · строки 621–633

```
623 Вызывает ABSL_HARDENING_ASSERT(pos >= begin())
624 Вызывает ABSL_HARDENING_ASSERT(pos <= end())
626 Если (ABSL_PREDICT_TRUE(first != last))
627   Возвращает storage_.Insert( pos, IteratorValueAdapter<A, ForwardIterator>(first), static_cast<size_type>(std::distance(first, last)))
630 Иначе
631   Возвращает const_cast<iterator>(pos)
```

<a id="sym-2028203"></a>

## absl::InlinedVector::insert

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/inlined_vector.h, строка 642 · function

```
iterator absl::InlinedVector::insert(const_iterator pos,InputIterator first,InputIterator last)
```

AST · строки 642–652

```
643 Вызывает ABSL_HARDENING_ASSERT(pos >= begin())
644 Вызывает ABSL_HARDENING_ASSERT(pos <= end())
646 Объявляет — size_type index = static_cast<size_type>(std::distance(cbegin(), pos));
647 Цикл — for (size_type i = index; first != last; ++i, static_cast<void>(++first))
648   Вызывает insert(data() + i, *first)
651 Возвращает iterator(data() + index)
```

<a id="sym-2028204"></a>

## absl::InlinedVector::emplace

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/inlined_vector.h, строка 659 · function

```
iterator absl::InlinedVector::emplace(const_iterator pos,Args &&...args)
```

AST · строки 659–668

```
660 Вызывает ABSL_HARDENING_ASSERT(pos >= begin())
661 Вызывает ABSL_HARDENING_ASSERT(pos <= end())
663 Объявляет — value_type dealias(std::forward<Args>(args)...);
664 Возвращает storage_.Insert(pos, IteratorValueAdapter<A, MoveIterator<A>>( MoveIterator<A>(std::addressof(dealias))), 1)
```

<a id="sym-2028205"></a>

## absl::InlinedVector::emplace_back

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/inlined_vector.h, строка 675 · function

```
reference absl::InlinedVector::emplace_back(Args &&...args)
```

AST · строки 675–677

```
676 Возвращает storage_.EmplaceBack(std::forward<Args>(args)...)
```

<a id="sym-2028206"></a>

## absl::InlinedVector::push_back

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/inlined_vector.h, строка 682 · function

```
void absl::InlinedVector::push_back(const_reference v)
```

AST · строки 682–682

```
682 Вызывает static_cast<void>(emplace_back(v))
```

<a id="sym-2028207"></a>

## absl::InlinedVector::push_back

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/inlined_vector.h, строка 686 · function

```
void absl::InlinedVector::push_back(value_type && v)
```

AST · строки 686–688

```
687 Вызывает static_cast<void>(emplace_back(std::move(v)))
```

<a id="sym-2028208"></a>

## absl::InlinedVector::pop_back

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/inlined_vector.h, строка 693 · function

```
void absl::InlinedVector::pop_back()
```

AST · строки 693–698

```
694 Вызывает ABSL_HARDENING_ASSERT(!empty())
696 Вызывает AllocatorTraits<A>::destroy(storage_.GetAllocator(), data() + (size() - 1))
697 Вызывает storage_.SubtractSize(1)
```

<a id="sym-2028209"></a>

## absl::InlinedVector::erase

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/inlined_vector.h, строка 706 · function

```
iterator absl::InlinedVector::erase(const_iterator pos)
```

AST · строки 706–711

```
707 Вызывает ABSL_HARDENING_ASSERT(pos >= begin())
708 Вызывает ABSL_HARDENING_ASSERT(pos < end())
710 Возвращает storage_.Erase(pos, pos + 1)
```

<a id="sym-2028210"></a>

## absl::InlinedVector::erase

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/inlined_vector.h, строка 718 · function

```
iterator absl::InlinedVector::erase(const_iterator from,const_iterator to)
```

AST · строки 718–728

```
719 Вызывает ABSL_HARDENING_ASSERT(from >= begin())
720 Вызывает ABSL_HARDENING_ASSERT(from <= to)
721 Вызывает ABSL_HARDENING_ASSERT(to <= end())
723 Если (ABSL_PREDICT_TRUE(from != to))
724   Возвращает storage_.Erase(from, to)
725 Иначе
726   Возвращает const_cast<iterator>(from)
```

<a id="sym-2028211"></a>

## absl::InlinedVector::clear

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/inlined_vector.h, строка 734 · function

```
void absl::InlinedVector::clear()
```

AST · строки 734–740

```
735 Вызывает inlined_vector_internal::DestroyAdapter<A>::DestroyElements( storage_.GetAllocator(), data(), size())
737 Вызывает storage_.DeallocateIfAllocated()
739 Вызывает storage_.SetInlinedSize(0)
```

<a id="sym-2028212"></a>

## absl::InlinedVector::reserve

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/inlined_vector.h, строка 745 · function

```
void absl::InlinedVector::reserve(size_type n)
```

Передаёт управление storage_.Reserve с аргументами n. Сам вызов записан как отдельная инструкция.

AST · строки 745–745

```
745 Вызывает storage_.Reserve(n)
```

<a id="sym-2028213"></a>

## absl::InlinedVector::shrink_to_fit

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/inlined_vector.h, строка 755 · function

```
void absl::InlinedVector::shrink_to_fit()
```

AST · строки 755–759

```
756 Если (storage_.GetIsAllocated())
757   Вызывает storage_.ShrinkToFit()
```

<a id="sym-2028214"></a>

## absl::InlinedVector::swap

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/inlined_vector.h, строка 764 · function

```
void absl::InlinedVector::swap(InlinedVector & other)
```

AST · строки 764–768

```
765 Если (ABSL_PREDICT_TRUE(this != std::addressof(other)))
766   Вызывает storage_.Swap(std::addressof(other.storage_))
```

<a id="sym-2028215"></a>

## absl::InlinedVector::MoveAssignment

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/inlined_vector.h, строка 774 · function

```
void absl::InlinedVector::MoveAssignment(MemcpyPolicy,InlinedVector && other)
```

AST · строки 774–781

```
775 Вызывает inlined_vector_internal::DestroyAdapter<A>::DestroyElements( storage_.GetAllocator(), data(), size())
777 Вызывает storage_.DeallocateIfAllocated()
778 Вызывает storage_.MemcpyFrom(other.storage_)
780 Вызывает other.storage_.SetInlinedSize(0)
```

<a id="sym-2028216"></a>

## absl::InlinedVector::MoveAssignment

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/inlined_vector.h, строка 783 · function

```
void absl::InlinedVector::MoveAssignment(ElementwiseAssignPolicy,InlinedVector && other)
```

AST · строки 783–791

```
784 Если (other.storage_.GetIsAllocated())
785   Вызывает MoveAssignment(MemcpyPolicy{}, std::move(other))
786 Иначе
787   Вызывает storage_.Assign(IteratorValueAdapter<A, MoveIterator<A>>( MoveIterator<A>(other.storage_.GetInlinedData())), other.size())
```

<a id="sym-2028217"></a>

## absl::InlinedVector::MoveAssignment

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/inlined_vector.h, строка 793 · function

```
void absl::InlinedVector::MoveAssignment(ElementwiseConstructPolicy,InlinedVector && other)
```

AST · строки 793–808

```
794 Если (other.storage_.GetIsAllocated())
795   Вызывает MoveAssignment(MemcpyPolicy{}, std::move(other))
796 Иначе
797   Вызывает inlined_vector_internal::DestroyAdapter<A>::DestroyElements( storage_.GetAllocator(), data(), size())
799   Вызывает storage_.DeallocateIfAllocated()
801   Объявляет — IteratorValueAdapter<A, MoveIterator<A>> other_values( MoveIterator<A>(other.storage_.GetInlinedData()));
803   Вызывает inlined_vector_internal::ConstructElements<A>( storage_.GetAllocator(), storage_.GetInlinedData(), other_values, other.storage_.GetSize())
806   Вызывает storage_.SetInlinedSize(other.storage_.GetSize())
```

<a id="sym-2028218"></a>

## absl::swap

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/inlined_vector.h, строка 821 · function

```
void absl::swap(absl::InlinedVector<T,N,A> & a,absl::InlinedVector<T,N,A> & b)
```

Передаёт управление a.swap с аргументами b. Сам вызов записан как отдельная инструкция.

AST · строки 821–824

```
823 Вызывает a.swap(b)
```

<a id="sym-2028219"></a>

## absl::operator ==

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/inlined_vector.h, строка 830 · function

```
bool absl::operator ==(const absl::InlinedVector<T,N,A> & a,const absl::InlinedVector<T,N,A> & b)
```

AST · строки 830–835

```
832 Объявляет — auto a_data = a.data();
833 Объявляет — auto b_data = b.data();
834 Возвращает absl::equal(a_data, a_data + a.size(), b_data, b_data + b.size())
```

<a id="sym-2028220"></a>

## absl::operator !=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/inlined_vector.h, строка 841 · function

```
bool absl::operator !=(const absl::InlinedVector<T,N,A> & a,const absl::InlinedVector<T,N,A> & b)
```

AST · строки 841–844

```
843 Возвращает !(a == b)
```

<a id="sym-2028221"></a>

## absl::operator <

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/inlined_vector.h, строка 851 · function

```
bool absl::operator <(const absl::InlinedVector<T,N,A> & a,const absl::InlinedVector<T,N,A> & b)
```

AST · строки 851–857

```
853 Объявляет — auto a_data = a.data();
854 Объявляет — auto b_data = b.data();
855 Возвращает std::lexicographical_compare(a_data, a_data + a.size(), b_data, b_data + b.size())
```

<a id="sym-2028222"></a>

## absl::operator >

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/inlined_vector.h, строка 864 · function

```
bool absl::operator >(const absl::InlinedVector<T,N,A> & a,const absl::InlinedVector<T,N,A> & b)
```

Результат определяет оператор < для левого операнда b и правого операнда a.

AST · строки 864–867

```
866 Возвращает b < a
```

<a id="sym-2028223"></a>

## absl::operator <=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/inlined_vector.h, строка 874 · function

```
bool absl::operator <=(const absl::InlinedVector<T,N,A> & a,const absl::InlinedVector<T,N,A> & b)
```

AST · строки 874–877

```
876 Возвращает !(b < a)
```

<a id="sym-2028224"></a>

## absl::operator >=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/inlined_vector.h, строка 884 · function

```
bool absl::operator >=(const absl::InlinedVector<T,N,A> & a,const absl::InlinedVector<T,N,A> & b)
```

AST · строки 884–887

```
886 Возвращает !(a < b)
```

<a id="sym-2028225"></a>

## absl::AbslHashValue

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/inlined_vector.h, строка 894 · function

```
H absl::AbslHashValue(H h,const absl::InlinedVector<T,N,A> & a)
```

AST · строки 894–897

```
895 Объявляет — auto size = a.size();
896 Возвращает H::combine(H::combine_contiguous(std::move(h), a.data(), size), size)
```

<a id="sym-2028226"></a>

## absl::container_internal::StringBtreeDefaultLess::StringBtreeDefaultLess

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 101 · prototype

```
absl::container_internal::StringBtreeDefaultLess::StringBtreeDefaultLess()
```

Явное объявление · строки 101–101

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2028227"></a>

## absl::container_internal::StringBtreeDefaultLess::StringBtreeDefaultLess

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 104 · function

```
absl::container_internal::StringBtreeDefaultLess::StringBtreeDefaultLess(std::less<std::string>)
```

AST · строки 104–104

```
104 Пустое тело функции.
```

<a id="sym-2028228"></a>

## absl::container_internal::StringBtreeDefaultLess::StringBtreeDefaultLess

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 105 · function

```
absl::container_internal::StringBtreeDefaultLess::StringBtreeDefaultLess(std::less<absl::string_view>)
```

AST · строки 105–105

```
105 Пустое тело функции.
```

<a id="sym-2028229"></a>

## absl::container_internal::StringBtreeDefaultLess::operator std::less<std::string>

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 108 · function

```
absl::container_internal::StringBtreeDefaultLess::operator std::less<std::string>() const
```

Границы Ctags · строки 108–108

```
108 Возвращает {}
```

<a id="sym-2028230"></a>

## absl::container_internal::StringBtreeDefaultLess::operator std::less<absl::string_view>

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 109 · function

```
absl::container_internal::StringBtreeDefaultLess::operator std::less<absl::string_view>() const
```

Границы Ctags · строки 109–109

```
109 Возвращает {}
```

<a id="sym-2028231"></a>

## absl::container_internal::StringBtreeDefaultLess::operator std::less<absl::Cord>

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 110 · function

```
absl::container_internal::StringBtreeDefaultLess::operator std::less<absl::Cord>() const
```

Границы Ctags · строки 110–110

```
110 Возвращает {}
```

<a id="sym-2028232"></a>

## absl::container_internal::StringBtreeDefaultLess::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 112 · function

```
absl::weak_ordering absl::container_internal::StringBtreeDefaultLess::operator ()(absl::string_view lhs,absl::string_view rhs) const
```

AST · строки 112–115

```
114 Возвращает compare_internal::compare_result_as_ordering(lhs.compare(rhs))
```

<a id="sym-2028233"></a>

## absl::container_internal::StringBtreeDefaultLess::StringBtreeDefaultLess

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 116 · function

```
absl::container_internal::StringBtreeDefaultLess::StringBtreeDefaultLess(std::less<absl::Cord>)
```

AST · строки 116–116

```
116 Пустое тело функции.
```

<a id="sym-2028234"></a>

## absl::container_internal::StringBtreeDefaultLess::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 117 · function

```
absl::weak_ordering absl::container_internal::StringBtreeDefaultLess::operator ()(const absl::Cord & lhs,const absl::Cord & rhs) const
```

AST · строки 117–120

```
119 Возвращает compare_internal::compare_result_as_ordering(lhs.Compare(rhs))
```

<a id="sym-2028235"></a>

## absl::container_internal::StringBtreeDefaultLess::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 121 · function

```
absl::weak_ordering absl::container_internal::StringBtreeDefaultLess::operator ()(const absl::Cord & lhs,absl::string_view rhs) const
```

AST · строки 121–124

```
123 Возвращает compare_internal::compare_result_as_ordering(lhs.Compare(rhs))
```

<a id="sym-2028236"></a>

## absl::container_internal::StringBtreeDefaultLess::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 125 · function

```
absl::weak_ordering absl::container_internal::StringBtreeDefaultLess::operator ()(absl::string_view lhs,const absl::Cord & rhs) const
```

AST · строки 125–128

```
127 Возвращает compare_internal::compare_result_as_ordering(-rhs.Compare(lhs))
```

<a id="sym-2028237"></a>

## absl::container_internal::StringBtreeDefaultGreater::StringBtreeDefaultGreater

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 134 · prototype

```
absl::container_internal::StringBtreeDefaultGreater::StringBtreeDefaultGreater()
```

Явное объявление · строки 134–134

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2028238"></a>

## absl::container_internal::StringBtreeDefaultGreater::StringBtreeDefaultGreater

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 136 · function

```
absl::container_internal::StringBtreeDefaultGreater::StringBtreeDefaultGreater(std::greater<std::string>)
```

AST · строки 136–136

```
136 Пустое тело функции.
```

<a id="sym-2028239"></a>

## absl::container_internal::StringBtreeDefaultGreater::StringBtreeDefaultGreater

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 137 · function

```
absl::container_internal::StringBtreeDefaultGreater::StringBtreeDefaultGreater(std::greater<absl::string_view>)
```

AST · строки 137–137

```
137 Пустое тело функции.
```

<a id="sym-2028240"></a>

## absl::container_internal::StringBtreeDefaultGreater::operator std::greater<std::string>

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 140 · function

```
absl::container_internal::StringBtreeDefaultGreater::operator std::greater<std::string>() const
```

Границы Ctags · строки 140–140

```
140 Возвращает {}
```

<a id="sym-2028241"></a>

## absl::container_internal::StringBtreeDefaultGreater::operator std::greater<absl::string_view>

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 141 · function

```
absl::container_internal::StringBtreeDefaultGreater::operator std::greater<absl::string_view>() const
```

Границы Ctags · строки 141–141

```
141 Возвращает {}
```

<a id="sym-2028242"></a>

## absl::container_internal::StringBtreeDefaultGreater::operator std::greater<absl::Cord>

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 142 · function

```
absl::container_internal::StringBtreeDefaultGreater::operator std::greater<absl::Cord>() const
```

Границы Ctags · строки 142–142

```
142 Возвращает {}
```

<a id="sym-2028243"></a>

## absl::container_internal::StringBtreeDefaultGreater::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 144 · function

```
absl::weak_ordering absl::container_internal::StringBtreeDefaultGreater::operator ()(absl::string_view lhs,absl::string_view rhs) const
```

AST · строки 144–147

```
146 Возвращает compare_internal::compare_result_as_ordering(rhs.compare(lhs))
```

<a id="sym-2028244"></a>

## absl::container_internal::StringBtreeDefaultGreater::StringBtreeDefaultGreater

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 148 · function

```
absl::container_internal::StringBtreeDefaultGreater::StringBtreeDefaultGreater(std::greater<absl::Cord>)
```

AST · строки 148–148

```
148 Пустое тело функции.
```

<a id="sym-2028245"></a>

## absl::container_internal::StringBtreeDefaultGreater::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 149 · function

```
absl::weak_ordering absl::container_internal::StringBtreeDefaultGreater::operator ()(const absl::Cord & lhs,const absl::Cord & rhs) const
```

AST · строки 149–152

```
151 Возвращает compare_internal::compare_result_as_ordering(rhs.Compare(lhs))
```

<a id="sym-2028246"></a>

## absl::container_internal::StringBtreeDefaultGreater::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 153 · function

```
absl::weak_ordering absl::container_internal::StringBtreeDefaultGreater::operator ()(const absl::Cord & lhs,absl::string_view rhs) const
```

AST · строки 153–156

```
155 Возвращает compare_internal::compare_result_as_ordering(-lhs.Compare(rhs))
```

<a id="sym-2028247"></a>

## absl::container_internal::StringBtreeDefaultGreater::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 157 · function

```
absl::weak_ordering absl::container_internal::StringBtreeDefaultGreater::operator ()(absl::string_view lhs,const absl::Cord & rhs) const
```

AST · строки 157–160

```
159 Возвращает compare_internal::compare_result_as_ordering(rhs.Compare(lhs))
```

<a id="sym-2028248"></a>

## absl::container_internal::checked_compare_base::checked_compare_base

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 167 · function

```
absl::container_internal::checked_compare_base::checked_compare_base(Compare c)
```

AST · строки 167–167

```
167 Инициализирует — : Compare(std::move(c))
167 Пустое тело функции.
```

<a id="sym-2028249"></a>

## absl::container_internal::checked_compare_base::comp

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 168 · function

```
const Compare & absl::container_internal::checked_compare_base::comp() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 168–168

```
168 Возвращает *this
```

<a id="sym-2028250"></a>

## absl::container_internal::checked_compare_base::checked_compare_base

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 172 · function

```
absl::container_internal::checked_compare_base::checked_compare_base(Compare c)
```

AST · строки 172–172

```
172 Инициализирует — : compare(std::move(c))
172 Пустое тело функции.
```

<a id="sym-2028251"></a>

## absl::container_internal::checked_compare_base::comp

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 173 · function

```
const Compare & absl::container_internal::checked_compare_base::comp() const
```

Границы Ctags · строки 173–173

```
173 Возвращает compare
```

<a id="sym-2028252"></a>

## absl::container_internal::key_compare_adapter::checked_compare::is_self_equivalent

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 208 · function

```
bool absl::container_internal::key_compare_adapter::checked_compare::is_self_equivalent(const Key & k) const
```

AST · строки 208–211

```
210 Возвращает comp()(k, k) == 0
```

<a id="sym-2028253"></a>

## absl::container_internal::key_compare_adapter::checked_compare::is_self_equivalent

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 214 · function

```
bool absl::container_internal::key_compare_adapter::checked_compare::is_self_equivalent(const T &) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 214–216

```
215 Возвращает true
```

<a id="sym-2028254"></a>

## absl::container_internal::key_compare_adapter::checked_compare::checked_compare

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 220 · function

```
absl::container_internal::key_compare_adapter::checked_compare::checked_compare(Compare comp)
```

AST · строки 220–220

```
220 Инициализирует — : Base(std::move(comp))
220 Пустое тело функции.
```

<a id="sym-2028255"></a>

## absl::container_internal::key_compare_adapter::checked_compare::operator Compare

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 223 · function

```
absl::container_internal::key_compare_adapter::checked_compare::operator Compare() const
```

Возвращает результат comp без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 223–223

```
223 Возвращает comp()
```

<a id="sym-2028256"></a>

## absl::container_internal::key_compare_adapter::checked_compare::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 229 · function

```
bool absl::container_internal::key_compare_adapter::checked_compare::operator ()(const T & lhs,const U & rhs) const
```

AST · строки 229–238

```
233 Вызывает assert(is_self_equivalent(lhs))
234 Вызывает assert(is_self_equivalent(rhs))
235 Объявляет — const bool lhs_comp_rhs = comp()(lhs, rhs);
236 Вызывает assert(!lhs_comp_rhs || !comp()(rhs, lhs))
237 Возвращает lhs_comp_rhs
```

<a id="sym-2028257"></a>

## absl::container_internal::key_compare_adapter::checked_compare::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 245 · function

```
absl::weak_ordering absl::container_internal::key_compare_adapter::checked_compare::operator ()(const T & lhs,const U & rhs) const
```

AST · строки 245–263

```
249 Вызывает assert(is_self_equivalent(lhs))
250 Вызывает assert(is_self_equivalent(rhs))
251 Объявляет — const absl::weak_ordering lhs_comp_rhs = comp()(lhs, rhs);
252 Ветка препроцессора — #ifndef NDEBUG
253   Объявляет — const absl::weak_ordering rhs_comp_lhs = comp()(rhs, lhs);
254   Если (lhs_comp_rhs > 0)
255     Вызывает assert(rhs_comp_lhs < 0 && "lhs_comp_rhs > 0 -> rhs_comp_lhs < 0")
256   Иначе
256     Если (lhs_comp_rhs == 0)
257       Вызывает assert(rhs_comp_lhs == 0 && "lhs_comp_rhs == 0 -> rhs_comp_lhs == 0")
258     Иначе
259       Вызывает assert(rhs_comp_lhs > 0 && "lhs_comp_rhs < 0 -> rhs_comp_lhs > 0")
262 Возвращает lhs_comp_rhs
```

<a id="sym-2028258"></a>

## absl::container_internal::compare_has_valid_result_type

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 333 · function

```
bool absl::container_internal::compare_has_valid_result_type()
```

AST · строки 333–337

```
334 Операция — using compare_result_type = compare_result_t<Compare, Key, Key>;
335 Возвращает std::is_same<compare_result_type, bool>::value || std::is_convertible<compare_result_type, absl::weak_ordering>::value
```

<a id="sym-2028259"></a>

## absl::container_internal::map_value_compare::map_value_compare

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 347 · function

```
absl::container_internal::map_value_compare::map_value_compare(original_key_compare c)
```

AST · строки 347–347

```
347 Инициализирует — : comp(std::move(c))
347 Пустое тело функции.
```

<a id="sym-2028260"></a>

## absl::container_internal::map_value_compare::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 352 · function

```
decltype(comp (lhs.first,rhs.first)) absl::container_internal::map_value_compare::operator ()(const value_type & lhs,const value_type & rhs) const
```

Возвращает результат comp с аргументами lhs.first, rhs.first. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 352–355

```
354 Возвращает comp(lhs.first, rhs.first)
```

<a id="sym-2028261"></a>

## absl::container_internal::common_params::can_have_multiple_equivalent_keys

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 421 · function

```
bool absl::container_internal::common_params::can_have_multiple_equivalent_keys()
```

AST · строки 421–425

```
422 Возвращает IsMulti || (IsTransparent<key_compare>::value && !std::is_same<LookupKey, Key>::value && !kIsKeyCompareStringAdapted)
```

<a id="sym-2028262"></a>

## absl::container_internal::upper_bound_adapter::upper_bound_adapter

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 450 · function

```
absl::container_internal::upper_bound_adapter::upper_bound_adapter(const Compare & c)
```

AST · строки 450–450

```
450 Инициализирует — : comp(c)
450 Пустое тело функции.
```

<a id="sym-2028263"></a>

## absl::container_internal::upper_bound_adapter::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 452 · function

```
bool absl::container_internal::upper_bound_adapter::operator ()(const K1 & a,const K2 & b) const
```

AST · строки 452–455

```
454 Возвращает !compare_internal::compare_result_as_less_than(comp(b, a))
```

<a id="sym-2028264"></a>

## absl::container_internal::SearchResult::HasMatch

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 468 · function

```
bool absl::container_internal::SearchResult::HasMatch()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 468–468

```
468 Возвращает true
```

<a id="sym-2028265"></a>

## absl::container_internal::SearchResult::IsEq

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 469 · function

```
bool absl::container_internal::SearchResult::IsEq() const
```

Результат определяет оператор == для левого операнда match и правого операнда MatchKind::kEq.

AST · строки 469–469

```
469 Возвращает match == MatchKind::kEq
```

<a id="sym-2028266"></a>

## absl::container_internal::SearchResult::SearchResult

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 477 · function

```
absl::container_internal::SearchResult::SearchResult()
```

AST · строки 477–477

```
477 Пустое тело функции.
```

<a id="sym-2028267"></a>

## absl::container_internal::SearchResult::SearchResult

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 478 · function

```
absl::container_internal::SearchResult::SearchResult(V v)
```

AST · строки 478–478

```
478 Инициализирует — : value(v)
478 Пустое тело функции.
```

<a id="sym-2028268"></a>

## absl::container_internal::SearchResult::SearchResult

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 479 · function

```
absl::container_internal::SearchResult::SearchResult(V v,MatchKind)
```

AST · строки 479–479

```
479 Инициализирует — : value(v)
479 Пустое тело функции.
```

<a id="sym-2028269"></a>

## absl::container_internal::SearchResult::HasMatch

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 483 · function

```
bool absl::container_internal::SearchResult::HasMatch()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 483–483

```
483 Возвращает false
```

<a id="sym-2028270"></a>

## absl::container_internal::SearchResult::IsEq

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 484 · function

```
bool absl::container_internal::SearchResult::IsEq()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 484–484

```
484 Возвращает false
```

<a id="sym-2028271"></a>

## absl::container_internal::btree_node::~btree_node

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 571 · prototype

```
absl::container_internal::btree_node::~btree_node()
```

Явное объявление · строки 571–571

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2028272"></a>

## absl::container_internal::btree_node::btree_node

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 572 · prototype

```
absl::container_internal::btree_node::btree_node(btree_node const &)
```

Явное объявление · строки 572–572

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2028273"></a>

## absl::container_internal::btree_node::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 573 · prototype

```
btree_node & absl::container_internal::btree_node::operator =(btree_node const &)
```

Явное объявление · строки 573–573

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2028274"></a>

## absl::container_internal::btree_node::Alignment

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 576 · function

```
size_type absl::container_internal::btree_node::Alignment()
```

AST · строки 576–580

```
577 Операция — static_assert(LeafLayout(1).Alignment() == InternalLayout().Alignment(), "Alignment of all nodes must be equal.");
579 Возвращает InternalLayout().Alignment()
```

<a id="sym-2028275"></a>

## absl::container_internal::btree_node::btree_node

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 583 · prototype

```
absl::container_internal::btree_node::btree_node()
```

Явное объявление · строки 583–583

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2028276"></a>

## absl::container_internal::btree_node::SizeWithNSlots

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 589 · function

```
size_type absl::container_internal::btree_node::SizeWithNSlots(size_type n)
```

AST · строки 589–597

```
590 Возвращает layout_type( /*parent*/ 1, /*generation*/ params_type::kEnableGenerations ? 1 : 0, /*position, start, finish, max_count*/ 4, /*slots*/ n, /*children*/ 0) .AllocSize()
```

<a id="sym-2028277"></a>

## absl::container_internal::btree_node::MinimumOverhead

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 599 · function

```
size_type absl::container_internal::btree_node::MinimumOverhead()
```

AST · строки 599–601

```
600 Возвращает SizeWithNSlots(1) - sizeof(slot_type)
```

<a id="sym-2028278"></a>

## absl::container_internal::btree_node::NodeTargetSlots

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 605 · function

```
size_type absl::container_internal::btree_node::NodeTargetSlots(const size_type begin,const size_type end)
```

AST · строки 605–612

```
607 Возвращает begin == end ? begin : SizeWithNSlots((begin + end) / 2 + 1) > params_type::kTargetNodeSize ? NodeTargetSlots(begin, (begin + end) / 2) : NodeTargetSlots((begin + end) / 2 + 1, end)
```

<a id="sym-2028279"></a>

## absl::container_internal::btree_node::LeafLayout

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 633 · function

```
layout_type absl::container_internal::btree_node::LeafLayout(const size_type slot_count=kNodeSlots)
```

Возвращает результат layout_type с аргументами  /*parent*/ 1, /*generation*/ params_type::kEnableGenerations ? 1 : 0, /*position, start, finish, max_count*/ 4, /*slots*/ slot_count, /*children*/ 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 633–641

```
635 Возвращает layout_type( /*parent*/ 1, /*generation*/ params_type::kEnableGenerations ? 1 : 0, /*position, start, finish, max_count*/ 4, /*slots*/ slot_count, /*children*/ 0)
```

<a id="sym-2028280"></a>

## absl::container_internal::btree_node::InternalLayout

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 642 · function

```
layout_type absl::container_internal::btree_node::InternalLayout()
```

Возвращает результат layout_type с аргументами  /*parent*/ 1, /*generation*/ params_type::kEnableGenerations ? 1 : 0, /*position, start, finish, max_count*/ 4, /*slots*/ kNodeSlots, /*children*/ kNodeSlots + 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 642–649

```
643 Возвращает layout_type( /*parent*/ 1, /*generation*/ params_type::kEnableGenerations ? 1 : 0, /*position, start, finish, max_count*/ 4, /*slots*/ kNodeSlots, /*children*/ kNodeSlots + 1)
```

<a id="sym-2028281"></a>

## absl::container_internal::btree_node::LeafSize

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 650 · function

```
size_type absl::container_internal::btree_node::LeafSize(const size_type slot_count=kNodeSlots)
```

AST · строки 650–652

```
651 Возвращает LeafLayout(slot_count).AllocSize()
```

<a id="sym-2028282"></a>

## absl::container_internal::btree_node::InternalSize

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 653 · function

```
size_type absl::container_internal::btree_node::InternalSize()
```

AST · строки 653–655

```
654 Возвращает InternalLayout().AllocSize()
```

<a id="sym-2028283"></a>

## absl::container_internal::btree_node::GetField

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 660 · function

```
layout_type::ElementType * absl::container_internal::btree_node::GetField()
```

AST · строки 660–664

```
662 Вызывает assert(N < 4 || is_internal())
663 Возвращает InternalLayout().template Pointer<N>(reinterpret_cast<char *>(this))
```

<a id="sym-2028284"></a>

## absl::container_internal::btree_node::GetField

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 666 · function

```
const typename layout_type::ElementType * absl::container_internal::btree_node::GetField() const
```

AST · строки 666–670

```
667 Вызывает assert(N < 4 || is_internal())
668 Возвращает InternalLayout().template Pointer<N>( reinterpret_cast<const char *>(this))
```

<a id="sym-2028285"></a>

## absl::container_internal::btree_node::set_parent

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 671 · function

```
void absl::container_internal::btree_node::set_parent(btree_node * p)
```

AST · строки 671–671

```
671 Записывает в *GetField<0>() значение p
```

<a id="sym-2028286"></a>

## absl::container_internal::btree_node::mutable_finish

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 672 · function

```
field_type & absl::container_internal::btree_node::mutable_finish()
```

Границы Ctags · строки 672–672

```
672 Возвращает GetField<2>()[2]
```

<a id="sym-2028287"></a>

## absl::container_internal::btree_node::slot

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 673 · function

```
slot_type * absl::container_internal::btree_node::slot(size_type i)
```

AST · строки 673–673

```
673 Возвращает &GetField<3>()[i]
```

<a id="sym-2028288"></a>

## absl::container_internal::btree_node::start_slot

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 674 · function

```
slot_type * absl::container_internal::btree_node::start_slot()
```

AST · строки 674–674

```
674 Возвращает slot(start())
```

<a id="sym-2028289"></a>

## absl::container_internal::btree_node::finish_slot

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 675 · function

```
slot_type * absl::container_internal::btree_node::finish_slot()
```

AST · строки 675–675

```
675 Возвращает slot(finish())
```

<a id="sym-2028290"></a>

## absl::container_internal::btree_node::slot

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 676 · function

```
const slot_type * absl::container_internal::btree_node::slot(size_type i) const
```

AST · строки 676–676

```
676 Возвращает &GetField<3>()[i]
```

<a id="sym-2028291"></a>

## absl::container_internal::btree_node::set_position

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 677 · function

```
void absl::container_internal::btree_node::set_position(field_type v)
```

AST · строки 677–677

```
677 Записывает в GetField<2>()[0] значение v
```

<a id="sym-2028292"></a>

## absl::container_internal::btree_node::set_start

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 678 · function

```
void absl::container_internal::btree_node::set_start(field_type v)
```

AST · строки 678–678

```
678 Записывает в GetField<2>()[1] значение v
```

<a id="sym-2028293"></a>

## absl::container_internal::btree_node::set_finish

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 679 · function

```
void absl::container_internal::btree_node::set_finish(field_type v)
```

AST · строки 679–679

```
679 Записывает в GetField<2>()[2] значение v
```

<a id="sym-2028294"></a>

## absl::container_internal::btree_node::set_max_count

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 681 · function

```
void absl::container_internal::btree_node::set_max_count(field_type v)
```

AST · строки 681–681

```
681 Записывает в GetField<2>()[3] значение v
```

<a id="sym-2028295"></a>

## absl::container_internal::btree_node::is_leaf

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 686 · function

```
bool absl::container_internal::btree_node::is_leaf() const
```

AST · строки 686–686

```
686 Возвращает GetField<2>()[3] != kInternalNodeMaxCount
```

<a id="sym-2028296"></a>

## absl::container_internal::btree_node::is_internal

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 689 · function

```
bool absl::container_internal::btree_node::is_internal() const
```

AST · строки 689–689

```
689 Возвращает !is_leaf()
```

<a id="sym-2028297"></a>

## absl::container_internal::btree_node::position

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 692 · function

```
field_type absl::container_internal::btree_node::position() const
```

AST · строки 692–692

```
692 Возвращает GetField<2>()[0]
```

<a id="sym-2028298"></a>

## absl::container_internal::btree_node::start

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 695 · function

```
field_type absl::container_internal::btree_node::start() const
```

AST · строки 695–699

```
697 Вызывает assert(GetField<2>()[1] == 0)
698 Возвращает 0
```

<a id="sym-2028299"></a>

## absl::container_internal::btree_node::finish

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 702 · function

```
field_type absl::container_internal::btree_node::finish() const
```

AST · строки 702–702

```
702 Возвращает GetField<2>()[2]
```

<a id="sym-2028300"></a>

## absl::container_internal::btree_node::count

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 705 · function

```
field_type absl::container_internal::btree_node::count() const
```

AST · строки 705–708

```
706 Вызывает assert(finish() >= start())
707 Возвращает finish() - start()
```

<a id="sym-2028301"></a>

## absl::container_internal::btree_node::max_count

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 709 · function

```
field_type absl::container_internal::btree_node::max_count() const
```

AST · строки 709–716

```
712 Объявляет — const field_type max_count = GetField<2>()[3];
713 Возвращает max_count == field_type{kInternalNodeMaxCount} ? field_type{kNodeSlots} : max_count
```

<a id="sym-2028302"></a>

## absl::container_internal::btree_node::parent

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 719 · function

```
btree_node * absl::container_internal::btree_node::parent() const
```

AST · строки 719–719

```
719 Возвращает *GetField<0>()
```

<a id="sym-2028303"></a>

## absl::container_internal::btree_node::is_root

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 723 · function

```
bool absl::container_internal::btree_node::is_root() const
```

AST · строки 723–723

```
723 Возвращает parent()->is_leaf()
```

<a id="sym-2028304"></a>

## absl::container_internal::btree_node::make_root

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 724 · function

```
void absl::container_internal::btree_node::make_root()
```

AST · строки 724–728

```
725 Вызывает assert(parent()->is_root())
726 Вызывает set_generation(parent()->generation())
727 Вызывает set_parent(parent()->parent())
```

<a id="sym-2028305"></a>

## absl::container_internal::btree_node::get_root_generation

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 731 · function

```
uint32_t * absl::container_internal::btree_node::get_root_generation() const
```

AST · строки 731–736

```
732 Вызывает assert(params_type::kEnableGenerations)
733 Объявляет — const btree_node *curr = this;
734 Цикл — for (; !curr->is_root(); curr = curr->parent())
734   Переходит к следующей итерации — continue;
735 Возвращает const_cast<uint32_t *>(&curr->GetField<1>()[0])
```

<a id="sym-2028306"></a>

## absl::container_internal::btree_node::generation

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 739 · function

```
uint32_t absl::container_internal::btree_node::generation() const
```

AST · строки 739–741

```
740 Возвращает params_type::kEnableGenerations ? *get_root_generation() : 0
```

<a id="sym-2028307"></a>

## absl::container_internal::btree_node::set_generation

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 744 · function

```
void absl::container_internal::btree_node::set_generation(uint32_t generation)
```

AST · строки 744–746

```
745 Если (params_type::kEnableGenerations)
745   Записывает в GetField<1>()[0] значение generation
```

<a id="sym-2028308"></a>

## absl::container_internal::btree_node::next_generation

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 748 · function

```
void absl::container_internal::btree_node::next_generation()
```

AST · строки 748–750

```
749 Если (params_type::kEnableGenerations)
749   Операция — ++*get_root_generation()
```

<a id="sym-2028309"></a>

## absl::container_internal::btree_node::key

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 753 · function

```
const key_type & absl::container_internal::btree_node::key(size_type i) const
```

Границы Ctags · строки 753–753

```
753 Возвращает params_type::key(slot(i))
```

<a id="sym-2028310"></a>

## absl::container_internal::btree_node::value

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 754 · function

```
reference absl::container_internal::btree_node::value(size_type i)
```

AST · строки 754–754

```
754 Возвращает params_type::element(slot(i))
```

<a id="sym-2028311"></a>

## absl::container_internal::btree_node::value

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 755 · function

```
const_reference absl::container_internal::btree_node::value(size_type i) const
```

AST · строки 755–757

```
756 Возвращает params_type::element(slot(i))
```

<a id="sym-2028312"></a>

## absl::container_internal::btree_node::child

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 760 · function

```
btree_node * absl::container_internal::btree_node::child(field_type i) const
```

AST · строки 760–760

```
760 Возвращает GetField<4>()[i]
```

<a id="sym-2028313"></a>

## absl::container_internal::btree_node::start_child

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 761 · function

```
btree_node * absl::container_internal::btree_node::start_child() const
```

AST · строки 761–761

```
761 Возвращает child(start())
```

<a id="sym-2028314"></a>

## absl::container_internal::btree_node::mutable_child

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 762 · function

```
btree_node * & absl::container_internal::btree_node::mutable_child(field_type i)
```

Границы Ctags · строки 762–762

```
762 Возвращает GetField<4>()[i]
```

<a id="sym-2028315"></a>

## absl::container_internal::btree_node::clear_child

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 763 · function

```
void absl::container_internal::btree_node::clear_child(field_type i)
```

AST · строки 763–765

```
764 Вызывает absl::container_internal::SanitizerPoisonObject(&mutable_child(i))
```

<a id="sym-2028316"></a>

## absl::container_internal::btree_node::set_child

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 766 · function

```
void absl::container_internal::btree_node::set_child(field_type i,btree_node * c)
```

AST · строки 766–770

```
767 Вызывает absl::container_internal::SanitizerUnpoisonObject(&mutable_child(i))
768 Записывает в mutable_child(i) значение c
769 Вызывает c->set_position(i)
```

<a id="sym-2028317"></a>

## absl::container_internal::btree_node::init_child

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 771 · function

```
void absl::container_internal::btree_node::init_child(field_type i,btree_node * c)
```

AST · строки 771–774

```
772 Вызывает set_child(i, c)
773 Вызывает c->set_parent(this)
```

<a id="sym-2028318"></a>

## absl::container_internal::btree_node::lower_bound

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 778 · function

```
SearchResult<size_type,is_key_compare_to::value> absl::container_internal::btree_node::lower_bound(const K & k,const key_compare & comp) const
```

AST · строки 778–782

```
780 Возвращает use_linear_search::value ? linear_search(k, comp) : binary_search(k, comp)
```

<a id="sym-2028319"></a>

## absl::container_internal::btree_node::upper_bound

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 785 · function

```
size_type absl::container_internal::btree_node::upper_bound(const K & k,const key_compare & comp) const
```

AST · строки 785–789

```
786 Объявляет — auto upper_compare = upper_bound_adapter<key_compare>(comp);
787 Возвращает use_linear_search::value ? linear_search(k, upper_compare).value : binary_search(k, upper_compare).value
```

<a id="sym-2028320"></a>

## absl::container_internal::btree_node::linear_search

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 793 · function

```
SearchResult<size_type,btree_is_key_compare_to<Compare,key_type>::value> absl::container_internal::btree_node::linear_search(const K & k,const Compare & comp) const
```

AST · строки 793–796

```
794 Возвращает linear_search_impl(k, start(), finish(), comp, btree_is_key_compare_to<Compare, key_type>())
```

<a id="sym-2028321"></a>

## absl::container_internal::btree_node::binary_search

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 800 · function

```
SearchResult<size_type,btree_is_key_compare_to<Compare,key_type>::value> absl::container_internal::btree_node::binary_search(const K & k,const Compare & comp) const
```

AST · строки 800–803

```
801 Возвращает binary_search_impl(k, start(), finish(), comp, btree_is_key_compare_to<Compare, key_type>())
```

<a id="sym-2028322"></a>

## absl::container_internal::btree_node::linear_search_impl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 808 · function

```
SearchResult<size_type,false> absl::container_internal::btree_node::linear_search_impl(const K & k,size_type s,const size_type e,const Compare & comp,std::false_type) const
```

AST · строки 808–818

```
811 Цикл с условием — while (s < e)
812   Если (!comp(key(s), k))
813     Выходит из ближайшего цикла или switch — break;
815   Операция — ++s
817 Возвращает SearchResult<size_type, false>{s}
```

<a id="sym-2028323"></a>

## absl::container_internal::btree_node::linear_search_impl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 823 · function

```
SearchResult<size_type,true> absl::container_internal::btree_node::linear_search_impl(const K & k,size_type s,const size_type e,const Compare & comp,std::true_type) const
```

AST · строки 823–836

```
826 Цикл с условием — while (s < e)
827   Объявляет — const absl::weak_ordering c = comp(key(s), k);
828   Если (c == 0)
829     Возвращает {s, MatchKind::kEq}
830   Иначе
830     Если (c > 0)
831       Выходит из ближайшего цикла или switch — break;
833   Операция — ++s
835 Возвращает {s, MatchKind::kNe}
```

<a id="sym-2028324"></a>

## absl::container_internal::btree_node::binary_search_impl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 841 · function

```
SearchResult<size_type,false> absl::container_internal::btree_node::binary_search_impl(const K & k,size_type s,size_type e,const Compare & comp,std::false_type) const
```

AST · строки 841–853

```
844 Цикл с условием — while (s != e)
845   Объявляет — const size_type mid = (s + e) >> 1;
846   Если (comp(key(mid), k))
847     Записывает в s значение mid + 1
848   Иначе
849     Записывает в e значение mid
852 Возвращает SearchResult<size_type, false>{s}
```

<a id="sym-2028325"></a>

## absl::container_internal::btree_node::binary_search_impl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 858 · function

```
SearchResult<size_type,true> absl::container_internal::btree_node::binary_search_impl(const K & k,size_type s,size_type e,const CompareTo & comp,std::true_type) const
```

AST · строки 858–893

```
861 Если (params_type::template can_have_multiple_equivalent_keys<K>())
862   Объявляет — MatchKind exact_match = MatchKind::kNe;
863   Цикл с условием — while (s != e)
864     Объявляет — const size_type mid = (s + e) >> 1;
865     Объявляет — const absl::weak_ordering c = comp(key(mid), k);
866     Если (c < 0)
867       Записывает в s значение mid + 1
868     Иначе
869       Записывает в e значение mid
870       Если (c == 0)
874         Записывает в exact_match значение MatchKind::kEq
878   Возвращает {s, exact_match}
879 Иначе
880   Цикл с условием — while (s != e)
881     Объявляет — const size_type mid = (s + e) >> 1;
882     Объявляет — const absl::weak_ordering c = comp(key(mid), k);
883     Если (c < 0)
884       Записывает в s значение mid + 1
885     Иначе
885       Если (c > 0)
886         Записывает в e значение mid
887       Иначе
888         Возвращает {mid, MatchKind::kEq}
891   Возвращает {s, MatchKind::kNe}
```

<a id="sym-2028326"></a>

## absl::container_internal::btree_node::emplace_value

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 898 · prototype

```
void absl::container_internal::btree_node::emplace_value(field_type i,allocator_type * alloc,Args &&...args)
```

[Разбор связанной реализации](symbols-2029.md#sym-2028459)

Комментарий исходника

```
Emplaces a value at position i, shifting all existing values and
children at positions >= i to the right by 1.
```

<a id="sym-2028327"></a>

## absl::container_internal::btree_node::remove_values

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 903 · prototype

```
void absl::container_internal::btree_node::remove_values(field_type i,field_type to_erase,allocator_type * alloc)
```

[Разбор связанной реализации](symbols-2029.md#sym-2028460)

Комментарий исходника

```
Removes the values at positions [i, i + to_erase), shifting all existing
values and children after that range to the left by to_erase. Clears all
children between [i, i + to_erase).
```

<a id="sym-2028328"></a>

## absl::container_internal::btree_node::rebalance_right_to_left

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 906 · prototype

```
void absl::container_internal::btree_node::rebalance_right_to_left(field_type to_move,btree_node * right,allocator_type * alloc)
```

[Разбор связанной реализации](symbols-2029.md#sym-2028461)

Комментарий исходника

```
Rebalances a node with its right sibling.
```

<a id="sym-2028329"></a>

## absl::container_internal::btree_node::rebalance_left_to_right

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 908 · prototype

```
void absl::container_internal::btree_node::rebalance_left_to_right(field_type to_move,btree_node * right,allocator_type * alloc)
```

[Разбор связанной реализации](symbols-2029.md#sym-2028462)

<a id="sym-2028330"></a>

## absl::container_internal::btree_node::split

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 912 · prototype

```
void absl::container_internal::btree_node::split(int insert_position,btree_node * dest,allocator_type * alloc)
```

[Разбор связанной реализации](symbols-2029.md#sym-2028463)

Комментарий исходника

```
Splits a node, moving a portion of the node's values to its right sibling.
```

<a id="sym-2028331"></a>

## absl::container_internal::btree_node::merge

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 916 · prototype

```
void absl::container_internal::btree_node::merge(btree_node * src,allocator_type * alloc)
```

[Разбор связанной реализации](symbols-2029.md#sym-2028464)

Комментарий исходника

```
Merges a node with its right sibling, moving all of the values and the
delimiting key in the parent node onto itself, and deleting the src node.
```

<a id="sym-2028332"></a>

## absl::container_internal::btree_node::init_leaf

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 919 · function

```
void absl::container_internal::btree_node::init_leaf(field_type max_count,btree_node * parent)
```

AST · строки 919–928

```
920 Вызывает set_generation(0)
921 Вызывает set_parent(parent)
922 Вызывает set_position(0)
923 Вызывает set_start(0)
924 Вызывает set_finish(0)
925 Вызывает set_max_count(max_count)
926 Вызывает absl::container_internal::SanitizerPoisonMemoryRegion( start_slot(), max_count * sizeof(slot_type))
```

<a id="sym-2028333"></a>

## absl::container_internal::btree_node::init_internal

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 929 · function

```
void absl::container_internal::btree_node::init_internal(btree_node * parent)
```

AST · строки 929–936

```
930 Вызывает init_leaf(kNodeSlots, parent)
933 Вызывает set_max_count(kInternalNodeMaxCount)
934 Вызывает absl::container_internal::SanitizerPoisonMemoryRegion( &mutable_child(start()), (kNodeSlots + 1) * sizeof(btree_node *))
```

<a id="sym-2028334"></a>

## absl::container_internal::btree_node::deallocate

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 938 · function

```
void absl::container_internal::btree_node::deallocate(const size_type size,btree_node * node,allocator_type * alloc)
```

AST · строки 938–942

```
940 Вызывает absl::container_internal::SanitizerUnpoisonMemoryRegion(node, size)
941 Вызывает absl::container_internal::Deallocate<Alignment()>(alloc, node, size)
```

<a id="sym-2028335"></a>

## absl::container_internal::btree_node::clear_and_delete

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 945 · prototype

```
void absl::container_internal::btree_node::clear_and_delete(btree_node * node,allocator_type * alloc)
```

[Разбор связанной реализации](symbols-2029.md#sym-2028465)

Комментарий исходника

```
Deletes a node and all of its children.
```

<a id="sym-2028336"></a>

## absl::container_internal::btree_node::value_init

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 949 · function

```
void absl::container_internal::btree_node::value_init(const field_type i,allocator_type * alloc,Args &&...args)
```

AST · строки 949–953

```
950 Вызывает next_generation()
951 Вызывает absl::container_internal::SanitizerUnpoisonObject(slot(i))
952 Вызывает params_type::construct(alloc, slot(i), std::forward<Args>(args)...)
```

<a id="sym-2028337"></a>

## absl::container_internal::btree_node::value_destroy

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 954 · function

```
void absl::container_internal::btree_node::value_destroy(const field_type i,allocator_type * alloc)
```

AST · строки 954–958

```
955 Вызывает next_generation()
956 Вызывает params_type::destroy(alloc, slot(i))
957 Вызывает absl::container_internal::SanitizerPoisonObject(slot(i))
```

<a id="sym-2028338"></a>

## absl::container_internal::btree_node::value_destroy_n

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 959 · function

```
void absl::container_internal::btree_node::value_destroy_n(const field_type i,const field_type n,allocator_type * alloc)
```

AST · строки 959–966

```
961 Вызывает next_generation()
962 Цикл — for (slot_type *s = slot(i), *end = slot(i + n); s != end; ++s)
963   Вызывает params_type::destroy(alloc, s)
964   Вызывает absl::container_internal::SanitizerPoisonObject(s)
```

<a id="sym-2028339"></a>

## absl::container_internal::btree_node::transfer

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 968 · function

```
void absl::container_internal::btree_node::transfer(slot_type * dest,slot_type * src,allocator_type * alloc)
```

AST · строки 968–972

```
969 Вызывает absl::container_internal::SanitizerUnpoisonObject(dest)
970 Вызывает params_type::transfer(alloc, dest, src)
971 Вызывает absl::container_internal::SanitizerPoisonObject(src)
```

<a id="sym-2028340"></a>

## absl::container_internal::btree_node::transfer

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 975 · function

```
void absl::container_internal::btree_node::transfer(const size_type dest_i,const size_type src_i,btree_node * src_node,allocator_type * alloc)
```

AST · строки 975–979

```
977 Вызывает next_generation()
978 Вызывает transfer(slot(dest_i), src_node->slot(src_i), alloc)
```

<a id="sym-2028341"></a>

## absl::container_internal::btree_node::transfer_n

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 983 · function

```
void absl::container_internal::btree_node::transfer_n(const size_type n,const size_type dest_i,const size_type src_i,btree_node * src_node,allocator_type * alloc)
```

AST · строки 983–992

```
986 Вызывает next_generation()
987 Цикл — for (slot_type *src = src_node->slot(src_i), *end = src + n, *dest = slot(dest_i); src != end; ++src, ++dest)
990   Вызывает transfer(dest, src, alloc)
```

<a id="sym-2028342"></a>

## absl::container_internal::btree_node::transfer_n_backward

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 996 · function

```
void absl::container_internal::btree_node::transfer_n_backward(const size_type n,const size_type dest_i,const size_type src_i,btree_node * src_node,allocator_type * alloc)
```

AST · строки 996–1010

```
999 Вызывает next_generation()
1000 Цикл — for (slot_type *src = src_node->slot(src_i + n), *end = src - n, *dest = slot(dest_i + n); src != end; --src, --dest)
1008   Вызывает transfer(dest - 1, src - 1, alloc)
```

<a id="sym-2028343"></a>

## absl::container_internal::btree_iterator::btree_iterator

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 1050 · function

```
absl::container_internal::btree_iterator::btree_iterator()
```

AST · строки 1050–1050

```
1050 Инициализирует — : btree_iterator(nullptr, -1)
1050 Пустое тело функции.
```

<a id="sym-2028344"></a>

## absl::container_internal::btree_iterator::btree_iterator

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 1051 · function

```
absl::container_internal::btree_iterator::btree_iterator(Node * n)
```

AST · строки 1051–1051

```
1051 Инициализирует — : btree_iterator(n, n->start())
1051 Пустое тело функции.
```

<a id="sym-2028345"></a>

## absl::container_internal::btree_iterator::btree_iterator

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 1052 · function

```
absl::container_internal::btree_iterator::btree_iterator(Node * n,int p)
```

AST · строки 1052–1058

```
1052 Инициализирует — : node_(n), position_(p)
1053 Ветка препроцессора — #ifdef ABSL_BTREE_ENABLE_GENERATIONS
1056   Записывает в generation_ значение n != nullptr ? n->generation() : ~uint32_t{}
```

<a id="sym-2028346"></a>

## absl::container_internal::btree_iterator::btree_iterator

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 1068 · function

```
absl::container_internal::btree_iterator::btree_iterator(const btree_iterator<N,R,P> other)
```

AST · строки 1068–1073

```
1069 Инициализирует — : node_(other.node_), position_(other.position_)
1070 Ветка препроцессора — #ifdef ABSL_BTREE_ENABLE_GENERATIONS
1071   Записывает в generation_ значение other.generation_
```

<a id="sym-2028347"></a>

## absl::container_internal::btree_iterator::operator ==

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 1075 · function

```
bool absl::container_internal::btree_iterator::operator ==(const iterator & other) const
```

AST · строки 1075–1077

```
1076 Возвращает node_ == other.node_ && position_ == other.position_
```

<a id="sym-2028348"></a>

## absl::container_internal::btree_iterator::operator ==

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 1078 · function

```
bool absl::container_internal::btree_iterator::operator ==(const const_iterator & other) const
```

AST · строки 1078–1080

```
1079 Возвращает node_ == other.node_ && position_ == other.position_
```

<a id="sym-2028349"></a>

## absl::container_internal::btree_iterator::operator !=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 1081 · function

```
bool absl::container_internal::btree_iterator::operator !=(const iterator & other) const
```

AST · строки 1081–1083

```
1082 Возвращает node_ != other.node_ || position_ != other.position_
```

<a id="sym-2028350"></a>

## absl::container_internal::btree_iterator::operator !=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 1084 · function

```
bool absl::container_internal::btree_iterator::operator !=(const const_iterator & other) const
```

AST · строки 1084–1086

```
1085 Возвращает node_ != other.node_ || position_ != other.position_
```

<a id="sym-2028351"></a>

## absl::container_internal::btree_iterator::operator -

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 1090 · function

```
difference_type absl::container_internal::btree_iterator::operator -(const_iterator other) const
```

AST · строки 1090–1096

```
1091 Если (node_ == other.node_)
1092   Если (node_->is_leaf())
1092     Возвращает position_ - other.position_
1093   Если (position_ == other.position_)
1093     Возвращает 0
1095 Возвращает distance_slow(other)
```

<a id="sym-2028352"></a>

## absl::container_internal::btree_iterator::operator *

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 1099 · function

```
reference absl::container_internal::btree_iterator::operator *() const
```

AST · строки 1099–1108

```
1100 Вызывает ABSL_HARDENING_ASSERT(node_ != nullptr)
1101 Вызывает assert_valid_generation()
1102 Вызывает ABSL_HARDENING_ASSERT(position_ >= node_->start())
1103 Если (position_ >= node_->finish())
1104   Вызывает ABSL_HARDENING_ASSERT(!IsEndIterator() && "Dereferencing end() iterator")
1105   Вызывает ABSL_HARDENING_ASSERT(position_ < node_->finish())
1107 Возвращает node_->value(static_cast<field_type>(position_))
```

<a id="sym-2028353"></a>

## absl::container_internal::btree_iterator::operator ->

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 1109 · function

```
pointer absl::container_internal::btree_iterator::operator ->() const
```

AST с фрагментами · строки 1109–1109

```
1109 Возвращает &operator*()
```

<a id="sym-2028354"></a>

## absl::container_internal::btree_iterator::operator ++

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 1111 · function

```
btree_iterator & absl::container_internal::btree_iterator::operator ++()
```

Границы Ctags · строки 1111–1114

```
1112 Вызывает increment()
1113 Возвращает *this
```

<a id="sym-2028355"></a>

## absl::container_internal::btree_iterator::operator --

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 1115 · function

```
btree_iterator & absl::container_internal::btree_iterator::operator --()
```

Границы Ctags · строки 1115–1118

```
1116 Вызывает decrement()
1117 Возвращает *this
```

<a id="sym-2028356"></a>

## absl::container_internal::btree_iterator::operator ++

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 1119 · function

```
btree_iterator absl::container_internal::btree_iterator::operator ++(int)
```

AST · строки 1119–1123

```
1120 Объявляет — btree_iterator tmp = *this;
1121 Операция — ++*this
1122 Возвращает tmp
```

<a id="sym-2028357"></a>

## absl::container_internal::btree_iterator::operator --

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 1124 · function

```
btree_iterator absl::container_internal::btree_iterator::operator --(int)
```

AST · строки 1124–1128

```
1125 Объявляет — btree_iterator tmp = *this;
1126 Операция — --*this
1127 Возвращает tmp
```

<a id="sym-2028358"></a>

## absl::container_internal::btree_iterator::btree_iterator

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 1156 · function

```
absl::container_internal::btree_iterator::btree_iterator(const btree_iterator<N,R,P> other)
```

AST · строки 1156–1162

```
1157 Инициализирует — : node_(const_cast<node_type *>(other.node_)), position_(other.position_)
1159 Ветка препроцессора — #ifdef ABSL_BTREE_ENABLE_GENERATIONS
1160   Записывает в generation_ значение other.generation_
```

<a id="sym-2028359"></a>

## absl::container_internal::btree_iterator::IsEndIterator

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 1164 · function

```
bool absl::container_internal::btree_iterator::IsEndIterator() const
```

AST · строки 1164–1171

```
1165 Если (position_ != node_->finish())
1165   Возвращает false
1167 Объявляет — node_type *node = node_;
1168 Цикл с условием — while (!node->is_root())
1168   Записывает в node значение node->parent()
1169 Цикл с условием — while (node->is_internal())
1169   Записывает в node значение node->child(node->finish())
1170 Возвращает node == node_
```

<a id="sym-2028360"></a>

## absl::container_internal::btree_iterator::distance_slow

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 1176 · prototype

```
difference_type absl::container_internal::btree_iterator::distance_slow(const_iterator other) const
```

[Разбор связанной реализации](symbols-2029.md#sym-2028466)

Комментарий исходника

```
Returns n such that n calls to ++other yields *this.
Precondition: n exists && (this->node_ != other.node_ ||
!this->node_->is_leaf() || this->position_ != other.position_).
```

<a id="sym-2028361"></a>

## absl::container_internal::btree_iterator::increment

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 1179 · function

```
void absl::container_internal::btree_iterator::increment()
```

AST · строки 1179–1185

```
1180 Вызывает assert_valid_generation()
1181 Если (node_->is_leaf() && ++position_ < node_->finish())
1182   Завершает вызов без значения
1184 Вызывает increment_slow()
```

<a id="sym-2028362"></a>

## absl::container_internal::btree_iterator::increment_slow

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 1186 · prototype

```
void absl::container_internal::btree_iterator::increment_slow()
```

[Разбор связанной реализации](symbols-2029.md#sym-2028467)

<a id="sym-2028363"></a>

## absl::container_internal::btree_iterator::decrement

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 1188 · function

```
void absl::container_internal::btree_iterator::decrement()
```

AST · строки 1188–1194

```
1189 Вызывает assert_valid_generation()
1190 Если (node_->is_leaf() && --position_ >= node_->start())
1191   Завершает вызов без значения
1193 Вызывает decrement_slow()
```

<a id="sym-2028364"></a>

## absl::container_internal::btree_iterator::decrement_slow

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 1195 · prototype

```
void absl::container_internal::btree_iterator::decrement_slow()
```

[Разбор связанной реализации](symbols-2029.md#sym-2028468)

<a id="sym-2028365"></a>

## absl::container_internal::btree_iterator::update_generation

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 1199 · function

```
void absl::container_internal::btree_iterator::update_generation()
```

AST · строки 1199–1203

```
1200 Ветка препроцессора — #ifdef ABSL_BTREE_ENABLE_GENERATIONS
1201   Если (node_ != nullptr)
1201     Записывает в generation_ значение node_->generation()
```

<a id="sym-2028366"></a>

## absl::container_internal::btree_iterator::key

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 1205 · function

```
const key_type & absl::container_internal::btree_iterator::key() const
```

Границы Ctags · строки 1205–1207

```
1206 Возвращает node_->key(static_cast<size_type>(position_))
```

<a id="sym-2028367"></a>

## absl::container_internal::btree_iterator::slot

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 1208 · function

```
decltype(std::declval<Node * > ()->slot (0)) absl::container_internal::btree_iterator::slot()
```

AST · строки 1208–1210

```
1209 Возвращает node_->slot(static_cast<size_type>(position_))
```

<a id="sym-2028368"></a>

## absl::container_internal::btree_iterator::assert_valid_generation

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 1212 · function

```
void absl::container_internal::btree_iterator::assert_valid_generation() const
```

AST · строки 1212–1221

```
1213 Ветка препроцессора — #ifdef ABSL_BTREE_ENABLE_GENERATIONS
1214   Если (node_ != nullptr && node_->generation() != generation_)
1215     Вызывает ABSL_INTERNAL_LOG( FATAL, "Attempting to use an invalidated iterator. The corresponding b-tree " "container has been mutated since this iterator was constructed.")
```

<a id="sym-2028369"></a>

## absl::container_internal::btree::EmptyNodeType::EmptyNodeType

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 1258 · function

```
absl::container_internal::btree::EmptyNodeType::EmptyNodeType()
```

AST · строки 1258–1258

```
1258 Инициализирует — : parent(this)
1258 Пустое тело функции.
```

<a id="sym-2028370"></a>

## absl::container_internal::btree::EmptyNodeType::EmptyNodeType

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 1260 · function

```
absl::container_internal::btree::EmptyNodeType::EmptyNodeType(node_type * p)
```

AST · строки 1260–1260

```
1260 Инициализирует — : parent(p)
1260 Пустое тело функции.
```

<a id="sym-2028371"></a>

## absl::container_internal::btree::EmptyNode

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 1264 · function

```
node_type * absl::container_internal::btree::EmptyNode()
```

AST · строки 1264–1275

```
1265 Ветка препроцессора — #ifdef _MSC_VER
1266   Объявляет — static EmptyNodeType *empty_node = new EmptyNodeType;
1268   Вызывает assert(empty_node->parent == empty_node)
1269   Возвращает empty_node
1270   Ветка препроцессора — #else
1271     Объявляет — static constexpr EmptyNodeType empty_node( const_cast<EmptyNodeType *>(&empty_node));
1273     Возвращает const_cast<EmptyNodeType *>(&empty_node)
```

<a id="sym-2028372"></a>

## absl::container_internal::btree::node_stats::node_stats

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 1285 · function

```
absl::container_internal::btree::node_stats::node_stats(size_type l,size_type i)
```

AST · строки 1285–1285

```
1285 Инициализирует — : leaf_nodes(l), internal_nodes(i)
1285 Пустое тело функции.
```

<a id="sym-2028373"></a>

## absl::container_internal::btree::node_stats::operator +=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 1287 · function

```
node_stats & absl::container_internal::btree::node_stats::operator +=(const node_stats & other)
```

Границы Ctags · строки 1287–1291

```
1288 Обновляет leaf_nodes операцией += с other.leaf_nodes
1289 Обновляет internal_nodes операцией += с other.internal_nodes
1290 Возвращает *this
```

<a id="sym-2028374"></a>

## absl::container_internal::btree::copy_or_move_values_in_order

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 1327 · prototype

```
void absl::container_internal::btree::copy_or_move_values_in_order(Btree & other)
```

[Разбор связанной реализации](symbols-2029.md#sym-2028469)

Комментарий исходника

```
Copies or moves (depending on the template parameter) the values in
other into this btree in their order in other. This btree must be empty
before this method is called. This method is used in copy construction,
copy assignment, and move assignment.
```

<a id="sym-2028375"></a>

## absl::container_internal::btree::static_assert_validation

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 1330 · prototype

```
bool absl::container_internal::btree::static_assert_validation()
```

[Разбор связанной реализации](symbols-2029.md#sym-2028470)

Комментарий исходника

```
Validates that various assumptions/requirements are true at compile time.
```

<a id="sym-2028376"></a>

## absl::container_internal::btree::btree

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 1333 · function

```
absl::container_internal::btree::btree(const key_compare & comp,const allocator_type & alloc)
```

AST · строки 1333–1334

```
1334 Инициализирует — : root_(EmptyNode()), rightmost_(comp, alloc, EmptyNode()), size_(0)
1334 Пустое тело функции.
```

<a id="sym-2028377"></a>

## absl::container_internal::btree::btree

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 1336 · function

```
absl::container_internal::btree::btree(const btree & other)
```

AST · строки 1336–1336

```
1336 Инициализирует — : btree(other, other.allocator())
1336 Пустое тело функции.
```

<a id="sym-2028378"></a>

## absl::container_internal::btree::btree

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 1337 · function

```
absl::container_internal::btree::btree(const btree & other,const allocator_type & alloc)
```

AST · строки 1337–1340

```
1338 Инициализирует — : btree(other.key_comp(), alloc)
1339 Вызывает copy_or_move_values_in_order(other)
```

<a id="sym-2028379"></a>

## absl::container_internal::btree::btree

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 1341 · function

```
absl::container_internal::btree::btree(btree && other)
```

AST · строки 1341–1346

```
1342 Инициализирует — : root_(absl::exchange(other.root_, EmptyNode())), rightmost_(std::move(other.rightmost_)), size_(absl::exchange(other.size_, 0u))
1345 Записывает в other.mutable_rightmost() значение EmptyNode()
```

<a id="sym-2028380"></a>

## absl::container_internal::btree::btree

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 1347 · function

```
absl::container_internal::btree::btree(btree && other,const allocator_type & alloc)
```

AST · строки 1347–1355

```
1348 Инициализирует — : btree(other.key_comp(), alloc)
1349 Если (alloc == other.allocator())
1350   Вызывает swap(other)
1351 Иначе
1353   Вызывает copy_or_move_values_in_order(other)
```

<a id="sym-2028381"></a>

## absl::container_internal::btree::~btree

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 1357 · function

```
absl::container_internal::btree::~btree()
```

AST · строки 1357–1362

```
1360 Операция — static_assert(static_assert_validation(), "This call must be elided.");
1361 Вызывает clear()
```

<a id="sym-2028382"></a>

## absl::container_internal::btree::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 1365 · prototype

```
btree & absl::container_internal::btree::operator =(const btree & other)
```

[Разбор связанной реализации](symbols-2029.md#sym-2028480)

Комментарий исходника

```
Assign the contents of other to *this.
```

<a id="sym-2028383"></a>

## absl::container_internal::btree::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 1366 · prototype

```
btree & absl::container_internal::btree::operator =(btree && other)
```

Реализация для этой записи пока не установлена.

<a id="sym-2028384"></a>

## absl::container_internal::btree::begin

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 1368 · function

```
iterator absl::container_internal::btree::begin()
```

AST · строки 1368–1368

```
1368 Возвращает iterator(leftmost())
```

<a id="sym-2028385"></a>

## absl::container_internal::btree::begin

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 1369 · function

```
const_iterator absl::container_internal::btree::begin() const
```

AST · строки 1369–1369

```
1369 Возвращает const_iterator(leftmost())
```

<a id="sym-2028386"></a>

## absl::container_internal::btree::end

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 1370 · function

```
iterator absl::container_internal::btree::end()
```

AST · строки 1370–1370

```
1370 Возвращает iterator(rightmost(), rightmost()->finish())
```

<a id="sym-2028387"></a>

## absl::container_internal::btree::end

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 1371 · function

```
const_iterator absl::container_internal::btree::end() const
```

AST · строки 1371–1373

```
1372 Возвращает const_iterator(rightmost(), rightmost()->finish())
```

<a id="sym-2028388"></a>

## absl::container_internal::btree::rbegin

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 1374 · function

```
reverse_iterator absl::container_internal::btree::rbegin()
```

AST · строки 1374–1374

```
1374 Возвращает reverse_iterator(end())
```

<a id="sym-2028389"></a>

## absl::container_internal::btree::rbegin

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 1375 · function

```
const_reverse_iterator absl::container_internal::btree::rbegin() const
```

AST · строки 1375–1377

```
1376 Возвращает const_reverse_iterator(end())
```

<a id="sym-2028390"></a>

## absl::container_internal::btree::rend

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 1378 · function

```
reverse_iterator absl::container_internal::btree::rend()
```

AST · строки 1378–1378

```
1378 Возвращает reverse_iterator(begin())
```

<a id="sym-2028391"></a>

## absl::container_internal::btree::rend

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 1379 · function

```
const_reverse_iterator absl::container_internal::btree::rend() const
```

AST · строки 1379–1381

```
1380 Возвращает const_reverse_iterator(begin())
```

<a id="sym-2028392"></a>

## absl::container_internal::btree::lower_bound

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 1385 · function

```
iterator absl::container_internal::btree::lower_bound(const K & key)
```

AST · строки 1385–1387

```
1386 Возвращает internal_end(internal_lower_bound(key).value)
```

<a id="sym-2028393"></a>

## absl::container_internal::btree::lower_bound

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 1389 · function

```
const_iterator absl::container_internal::btree::lower_bound(const K & key) const
```

AST · строки 1389–1391

```
1390 Возвращает internal_end(internal_lower_bound(key).value)
```

<a id="sym-2028394"></a>

## absl::container_internal::btree::lower_bound_equal

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 1396 · prototype

```
std::pair<iterator,bool> absl::container_internal::btree::lower_bound_equal(const K & key) const
```

[Разбор связанной реализации](symbols-2029.md#sym-2028471)

Комментарий исходника

```
Finds the first element whose key is not less than `key` and also returns
whether that element is equal to `key`.
```

<a id="sym-2028395"></a>

## absl::container_internal::btree::upper_bound

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 1400 · function

```
iterator absl::container_internal::btree::upper_bound(const K & key)
```

AST · строки 1400–1402

```
1401 Возвращает internal_end(internal_upper_bound(key))
```

<a id="sym-2028396"></a>

## absl::container_internal::btree::upper_bound

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 1404 · function

```
const_iterator absl::container_internal::btree::upper_bound(const K & key) const
```

AST · строки 1404–1406

```
1405 Возвращает internal_end(internal_upper_bound(key))
```

<a id="sym-2028397"></a>

## absl::container_internal::btree::equal_range

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 1412 · prototype

```
std::pair<iterator,iterator> absl::container_internal::btree::equal_range(const K & key)
```

[Разбор связанной реализации](symbols-2029.md#sym-2028472)

Комментарий исходника

```
Finds the range of values which compare equal to key. The first member of
the returned pair is equal to lower_bound(key). The second member of the
pair is equal to upper_bound(key).
```

<a id="sym-2028398"></a>

## absl::container_internal::btree::equal_range

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 1414 · function

```
std::pair<const_iterator,const_iterator> absl::container_internal::btree::equal_range(const K & key) const
```

AST · строки 1414–1416

```
1415 Возвращает const_cast<btree *>(this)->equal_range(key)
```

<a id="sym-2028399"></a>

## absl::container_internal::btree::insert_unique

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 1423 · prototype

```
std::pair<iterator,bool> absl::container_internal::btree::insert_unique(const K & key,Args &&...args)
```

[Разбор связанной реализации](symbols-2029.md#sym-2028473)

Комментарий исходника

```
Inserts a value into the btree only if it does not already exist. The
boolean return value indicates whether insertion succeeded or failed.
Requirement: if `key` already exists in the btree, does not consume `args`.
Requirement: `key` is never referenced after consuming `args`.
```

<a id="sym-2028400"></a>

## absl::container_internal::btree::insert_hint_unique

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 1432 · prototype

```
std::pair<iterator,bool> absl::container_internal::btree::insert_hint_unique(iterator position,const K & key,Args &&...args)
```

[Разбор связанной реализации](symbols-2029.md#sym-2028474)

Комментарий исходника

```
Inserts with hint. Checks to see if the value should be placed immediately
before `position` in the tree. If so, then the insertion will take
amortized constant time. If not, the insertion will take amortized
logarithmic time as if a call to insert_unique() were made.
Requirement: if `key` already exists in the btree, does not consume `args`.
Requirement: `key` is never referenced after consuming `args`.
```

<a id="sym-2028401"></a>

## absl::container_internal::btree::insert_iterator_unique

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 1442 · prototype

```
void absl::container_internal::btree::insert_iterator_unique(InputIterator b,InputIterator e,int)
```

[Разбор связанной реализации](symbols-2029.md#sym-2028475)

<a id="sym-2028402"></a>

## absl::container_internal::btree::insert_iterator_unique

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 1446 · prototype

```
void absl::container_internal::btree::insert_iterator_unique(InputIterator b,InputIterator e,char)
```

[Разбор связанной реализации](symbols-2029.md#sym-2028476)

Комментарий исходника

```
We need the second overload for cases in which we need to construct a
value_type in order to compare it with the keys already in the btree.
```

<a id="sym-2028403"></a>

## absl::container_internal::btree::insert_multi

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 1450 · prototype

```
iterator absl::container_internal::btree::insert_multi(const key_type & key,ValueType && v)
```

[Разбор связанной реализации](symbols-2029.md#sym-2028477)

Комментарий исходника

```
Inserts a value into the btree.
```

<a id="sym-2028404"></a>

## absl::container_internal::btree::insert_multi

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 1454 · function

```
iterator absl::container_internal::btree::insert_multi(ValueType && v)
```

AST · строки 1454–1456

```
1455 Возвращает insert_multi(params_type::key(v), std::forward<ValueType>(v))
```

<a id="sym-2028405"></a>

## absl::container_internal::btree::insert_hint_multi

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 1463 · prototype

```
iterator absl::container_internal::btree::insert_hint_multi(iterator position,ValueType && v)
```

[Разбор связанной реализации](symbols-2029.md#sym-2028478)

Комментарий исходника

```
Insert with hint. Check to see if the value should be placed immediately
before position in the tree. If it does, then the insertion will take
amortized constant time. If not, the insertion will take amortized
logarithmic time as if a call to insert_multi(v) were made.
```

<a id="sym-2028406"></a>

## absl::container_internal::btree::insert_iterator_multi

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 1467 · prototype

```
void absl::container_internal::btree::insert_iterator_multi(InputIterator b,InputIterator e)
```

[Разбор связанной реализации](symbols-2029.md#sym-2028479)

Комментарий исходника

```
Insert a range of values into the btree.
```

<a id="sym-2028407"></a>

## absl::container_internal::btree::erase

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 1473 · prototype

```
iterator absl::container_internal::btree::erase(iterator iter)
```

[Разбор связанной реализации](symbols-2029.md#sym-2028482)

Комментарий исходника

```
Erase the specified iterator from the btree. The iterator must be valid
(i.e. not equal to end()).  Return an iterator pointing to the node after
the one that was erased (or end() if none exists).
Requirement: does not read the value at `*iter`.
```

<a id="sym-2028408"></a>

## absl::container_internal::btree::erase_range

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 1477 · prototype

```
std::pair<size_type,iterator> absl::container_internal::btree::erase_range(iterator begin,iterator end)
```

[Разбор связанной реализации](symbols-2029.md#sym-2028484)

Комментарий исходника

```
Erases range. Returns the number of keys erased and an iterator pointing
to the element after the last erased element.
```

<a id="sym-2028409"></a>

## absl::container_internal::btree::find

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 1482 · function

```
iterator absl::container_internal::btree::find(const K & key)
```

AST · строки 1482–1484

```
1483 Возвращает internal_end(internal_find(key))
```

<a id="sym-2028410"></a>

## absl::container_internal::btree::find

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 1486 · function

```
const_iterator absl::container_internal::btree::find(const K & key) const
```

AST · строки 1486–1488

```
1487 Возвращает internal_end(internal_find(key))
```

<a id="sym-2028411"></a>

## absl::container_internal::btree::clear

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 1491 · prototype

```
void absl::container_internal::btree::clear()
```

[Разбор связанной реализации](symbols-2029.md#sym-2028485)

Комментарий исходника

```
Clear the btree, deleting all of the values it contains.
```

<a id="sym-2028412"></a>

## absl::container_internal::btree::swap

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 1494 · prototype

```
void absl::container_internal::btree::swap(btree & other)
```

[Разбор связанной реализации](symbols-2029.md#sym-2028486)

Комментарий исходника

```
Swaps the contents of `this` and `other`.
```

<a id="sym-2028413"></a>

## absl::container_internal::btree::key_comp

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 1496 · function

```
const key_compare & absl::container_internal::btree::key_comp() const
```

Границы Ctags · строки 1496–1498

```
1497 Возвращает rightmost_.template get<0>()
```

<a id="sym-2028414"></a>

## absl::container_internal::btree::compare_keys

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 1500 · function

```
bool absl::container_internal::btree::compare_keys(const K1 & a,const K2 & b) const
```

AST · строки 1500–1502

```
1501 Возвращает compare_internal::compare_result_as_less_than(key_comp()(a, b))
```

<a id="sym-2028415"></a>

## absl::container_internal::btree::value_comp

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 1504 · function

```
value_compare absl::container_internal::btree::value_comp() const
```

AST · строки 1504–1506

```
1505 Возвращает value_compare(original_key_compare(key_comp()))
```

<a id="sym-2028416"></a>

## absl::container_internal::btree::verify

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 1509 · prototype

```
void absl::container_internal::btree::verify() const
```

[Разбор связанной реализации](symbols-2029.md#sym-2028487)

Комментарий исходника

```
Verifies the structure of the btree.
```

<a id="sym-2028417"></a>

## absl::container_internal::btree::size

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 1512 · function

```
size_type absl::container_internal::btree::size() const
```

AST · строки 1512–1512

```
1512 Возвращает size_
```

<a id="sym-2028418"></a>

## absl::container_internal::btree::max_size

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 1513 · function

```
size_type absl::container_internal::btree::max_size() const
```

AST · строки 1513–1513

```
1513 Возвращает (std::numeric_limits<size_type>::max)()
```

<a id="sym-2028419"></a>

## absl::container_internal::btree::empty

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 1514 · function

```
bool absl::container_internal::btree::empty() const
```

Результат определяет оператор == для левого операнда size_ и правого операнда 0.

AST · строки 1514–1514

```
1514 Возвращает size_ == 0
```

<a id="sym-2028420"></a>

## absl::container_internal::btree::height

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 1517 · function

```
size_type absl::container_internal::btree::height() const
```

AST · строки 1517–1531

```
1518 Объявляет — size_type h = 0;
1519 Если (!empty())
1524   Объявляет — const node_type *n = root();
1525   Тело цикла — do
1526     Операция — ++h
1527     Записывает в n значение n->parent()
1525   Условие продолжения — (n != root())
1530 Возвращает h
```

<a id="sym-2028421"></a>

## absl::container_internal::btree::leaf_nodes

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 1534 · function

```
size_type absl::container_internal::btree::leaf_nodes() const
```

AST · строки 1534–1534

```
1534 Возвращает internal_stats(root()).leaf_nodes
```

<a id="sym-2028422"></a>

## absl::container_internal::btree::internal_nodes

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 1535 · function

```
size_type absl::container_internal::btree::internal_nodes() const
```

AST · строки 1535–1537

```
1536 Возвращает internal_stats(root()).internal_nodes
```

<a id="sym-2028423"></a>

## absl::container_internal::btree::nodes

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 1538 · function

```
size_type absl::container_internal::btree::nodes() const
```

AST · строки 1538–1541

```
1539 Объявляет — node_stats stats = internal_stats(root());
1540 Возвращает stats.leaf_nodes + stats.internal_nodes
```

<a id="sym-2028424"></a>

## absl::container_internal::btree::bytes_used

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 1545 · function

```
size_type absl::container_internal::btree::bytes_used() const
```

AST · строки 1545–1553

```
1546 Объявляет — node_stats stats = internal_stats(root());
1547 Если (stats.leaf_nodes == 1 && stats.internal_nodes == 0)
1548   Возвращает sizeof(*this) + node_type::LeafSize(root()->max_count())
1549 Иначе
1550   Возвращает sizeof(*this) + stats.leaf_nodes * node_type::LeafSize() + stats.internal_nodes * node_type::InternalSize()
```

<a id="sym-2028425"></a>

## absl::container_internal::btree::average_bytes_per_value

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 1557 · function

```
double absl::container_internal::btree::average_bytes_per_value()
```

AST · строки 1557–1562

```
1560 Объявляет — const double expected_values_per_node = (kNodeSlots + kMinNodeValues) / 2.0;
1561 Возвращает node_type::LeafSize() / expected_values_per_node
```

<a id="sym-2028426"></a>

## absl::container_internal::btree::fullness

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 1569 · function

```
double absl::container_internal::btree::fullness() const
```

AST · строки 1569–1572

```
1570 Если (empty())
1570   Возвращает 0.0
1571 Возвращает static_cast<double>(size()) / (nodes() * kNodeSlots)
```

<a id="sym-2028427"></a>

## absl::container_internal::btree::overhead

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 1577 · function

```
double absl::container_internal::btree::overhead() const
```

AST · строки 1577–1581

```
1578 Если (empty())
1578   Возвращает 0.0
1579 Возвращает (bytes_used() - size() * sizeof(value_type)) / static_cast<double>(size())
```

<a id="sym-2028428"></a>

## absl::container_internal::btree::get_allocator

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 1584 · function

```
allocator_type absl::container_internal::btree::get_allocator() const
```

Возвращает результат allocator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1584–1584

```
1584 Возвращает allocator()
```

<a id="sym-2028429"></a>

## absl::container_internal::btree::root

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 1590 · function

```
node_type * absl::container_internal::btree::root()
```

AST · строки 1590–1590

```
1590 Возвращает root_
```

<a id="sym-2028430"></a>

## absl::container_internal::btree::root

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 1591 · function

```
const node_type * absl::container_internal::btree::root() const
```

AST · строки 1591–1591

```
1591 Возвращает root_
```

<a id="sym-2028431"></a>

## absl::container_internal::btree::mutable_root

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 1592 · function

```
node_type * & absl::container_internal::btree::mutable_root()
```

Границы Ctags · строки 1592–1592

```
1592 Возвращает root_
```

<a id="sym-2028432"></a>

## absl::container_internal::btree::rightmost

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 1593 · function

```
node_type * absl::container_internal::btree::rightmost()
```

AST · строки 1593–1593

```
1593 Возвращает rightmost_.template get<2>()
```

<a id="sym-2028433"></a>

## absl::container_internal::btree::rightmost

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 1594 · function

```
const node_type * absl::container_internal::btree::rightmost() const
```

AST · строки 1594–1594

```
1594 Возвращает rightmost_.template get<2>()
```

<a id="sym-2028434"></a>

## absl::container_internal::btree::mutable_rightmost

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 1595 · function

```
node_type * & absl::container_internal::btree::mutable_rightmost()
```

Границы Ctags · строки 1595–1597

```
1596 Возвращает rightmost_.template get<2>()
```

<a id="sym-2028435"></a>

## absl::container_internal::btree::mutable_key_comp

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 1598 · function

```
key_compare * absl::container_internal::btree::mutable_key_comp()
```

AST · строки 1598–1600

```
1599 Возвращает &rightmost_.template get<0>()
```

<a id="sym-2028436"></a>

## absl::container_internal::btree::leftmost

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 1603 · function

```
node_type * absl::container_internal::btree::leftmost()
```

AST · строки 1603–1603

```
1603 Возвращает root()->parent()
```

<a id="sym-2028437"></a>

## absl::container_internal::btree::leftmost

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 1604 · function

```
const node_type * absl::container_internal::btree::leftmost() const
```

AST · строки 1604–1604

```
1604 Возвращает root()->parent()
```

<a id="sym-2028438"></a>

## absl::container_internal::btree::mutable_allocator

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 1607 · function

```
allocator_type * absl::container_internal::btree::mutable_allocator()
```

AST · строки 1607–1609

```
1608 Возвращает &rightmost_.template get<1>()
```

<a id="sym-2028439"></a>

## absl::container_internal::btree::allocator

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 1610 · function

```
const allocator_type & absl::container_internal::btree::allocator() const
```

Границы Ctags · строки 1610–1612

```
1611 Возвращает rightmost_.template get<1>()
```

<a id="sym-2028440"></a>

## absl::container_internal::btree::allocate

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 1616 · function

```
node_type * absl::container_internal::btree::allocate(size_type size)
```

AST · строки 1616–1620

```
1617 Возвращает reinterpret_cast<node_type *>( absl::container_internal::Allocate<node_type::Alignment()>( mutable_allocator(), size))
```

<a id="sym-2028441"></a>

## absl::container_internal::btree::new_internal_node

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 1623 · function

```
node_type * absl::container_internal::btree::new_internal_node(node_type * parent)
```

AST · строки 1623–1627

```
1624 Объявляет — node_type *n = allocate(node_type::InternalSize());
1625 Вызывает n->init_internal(parent)
1626 Возвращает n
```

<a id="sym-2028442"></a>

## absl::container_internal::btree::new_leaf_node

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 1628 · function

```
node_type * absl::container_internal::btree::new_leaf_node(node_type * parent)
```

AST · строки 1628–1632

```
1629 Объявляет — node_type *n = allocate(node_type::LeafSize());
1630 Вызывает n->init_leaf(kNodeSlots, parent)
1631 Возвращает n
```

<a id="sym-2028443"></a>

## absl::container_internal::btree::new_leaf_root_node

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 1633 · function

```
node_type * absl::container_internal::btree::new_leaf_root_node(field_type max_count)
```

AST · строки 1633–1637

```
1634 Объявляет — node_type *n = allocate(node_type::LeafSize(max_count));
1635 Вызывает n->init_leaf(max_count, /*parent=*/n)
1636 Возвращает n
```

<a id="sym-2028444"></a>

## absl::container_internal::btree::rebalance_after_delete

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 1640 · prototype

```
iterator absl::container_internal::btree::rebalance_after_delete(iterator iter)
```

[Разбор связанной реализации](symbols-2029.md#sym-2028483)

Комментарий исходника

```
Deletion helper routines.
```

<a id="sym-2028445"></a>

## absl::container_internal::btree::rebalance_or_split

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 1643 · prototype

```
void absl::container_internal::btree::rebalance_or_split(iterator * iter)
```

[Разбор связанной реализации](symbols-2029.md#sym-2028488)

Комментарий исходника

```
Rebalances or splits the node iter points to.
```

<a id="sym-2028446"></a>

## absl::container_internal::btree::merge_nodes

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 1647 · prototype

```
void absl::container_internal::btree::merge_nodes(node_type * left,node_type * right)
```

[Разбор связанной реализации](symbols-2029.md#sym-2028489)

Комментарий исходника

```
Merges the values of left, right and the delimiting key on their parent
onto left, removing the delimiting key and deleting right.
```

<a id="sym-2028447"></a>

## absl::container_internal::btree::try_merge_or_rebalance

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 1653 · prototype

```
bool absl::container_internal::btree::try_merge_or_rebalance(iterator * iter)
```

[Разбор связанной реализации](symbols-2029.md#sym-2028490)

Комментарий исходника

```
Tries to merge node with its left or right sibling, and failing that,
rebalance with its left or right sibling. Returns true if a merge
occurred, at which point it is no longer valid to access node. Returns
false if no merging took place.
```

<a id="sym-2028448"></a>

## absl::container_internal::btree::try_shrink

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 1656 · prototype

```
void absl::container_internal::btree::try_shrink()
```

[Разбор связанной реализации](symbols-2029.md#sym-2028491)

Комментарий исходника

```
Tries to shrink the height of the tree by 1.
```

<a id="sym-2028449"></a>

## absl::container_internal::btree::internal_end

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 1658 · function

```
iterator absl::container_internal::btree::internal_end(iterator iter)
```

AST · строки 1658–1660

```
1659 Возвращает iter.node_ != nullptr ? iter : end()
```

<a id="sym-2028450"></a>

## absl::container_internal::btree::internal_end

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 1661 · function

```
const_iterator absl::container_internal::btree::internal_end(const_iterator iter) const
```

AST · строки 1661–1663

```
1662 Возвращает iter.node_ != nullptr ? iter : end()
```

<a id="sym-2028451"></a>

## absl::container_internal::btree::internal_emplace

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 1668 · prototype

```
iterator absl::container_internal::btree::internal_emplace(iterator iter,Args &&...args)
```

[Разбор связанной реализации](symbols-2029.md#sym-2028493)

Комментарий исходника

```
Emplaces a value into the btree immediately before iter. Requires that
key(v) <= iter.key() and (--iter).key() <= key(v).
```

<a id="sym-2028452"></a>

## absl::container_internal::btree::internal_last

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 1675 · prototype

```
IterType absl::container_internal::btree::internal_last(IterType iter)
```

[Разбор связанной реализации](symbols-2029.md#sym-2028492)

Комментарий исходника

```
Returns an iterator pointing to the first value >= the value "iter" is
pointing at. Note that "iter" might be pointing to an invalid location such
as iter.position_ == iter.node_->finish(). This routine simply moves iter
up in the tree to a valid location. Requires: iter.node_ is non-null.
```

<a id="sym-2028453"></a>

## absl::container_internal::btree::internal_locate

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 1684 · prototype

```
SearchResult<iterator,is_key_compare_to::value> absl::container_internal::btree::internal_locate(const K & key) const
```

[Разбор связанной реализации](symbols-2029.md#sym-2028494)

Комментарий исходника

```
Returns an iterator pointing to the leaf position at which key would
reside in the tree, unless there is an exact match - in which case, the
result may not be on a leaf. When there's a three-way comparator, we can
return whether there was an exact match. This allows the caller to avoid a
subsequent comparison to determine if an exact match was made, which is
important for keys with expensive comparison, such as strings.
```

<a id="sym-2028454"></a>

## absl::container_internal::btree::internal_lower_bound

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 1689 · prototype

```
SearchResult<iterator,is_key_compare_to::value> absl::container_internal::btree::internal_lower_bound(const K & key) const
```

[Разбор связанной реализации](symbols-2029.md#sym-2028495)

Комментарий исходника

```
Internal routine which implements lower_bound().
```

<a id="sym-2028455"></a>

## absl::container_internal::btree::internal_upper_bound

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 1694 · prototype

```
iterator absl::container_internal::btree::internal_upper_bound(const K & key) const
```

[Разбор связанной реализации](symbols-2029.md#sym-2028496)

Комментарий исходника

```
Internal routine which implements upper_bound().
```

<a id="sym-2028456"></a>

## absl::container_internal::btree::internal_find

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 1698 · prototype

```
iterator absl::container_internal::btree::internal_find(const K & key) const
```

[Разбор связанной реализации](symbols-2029.md#sym-2028497)

Комментарий исходника

```
Internal routine which implements find().
```

<a id="sym-2028457"></a>

## absl::container_internal::btree::internal_verify

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 1701 · prototype

```
size_type absl::container_internal::btree::internal_verify(const node_type * node,const key_type * lo,const key_type * hi) const
```

[Разбор связанной реализации](symbols-2029.md#sym-2028498)

Комментарий исходника

```
Verifies the tree structure of node.
```

<a id="sym-2028458"></a>

## absl::container_internal::btree::internal_stats

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 1704 · function

```
node_stats absl::container_internal::btree::internal_stats(const node_type * node) const
```

AST · строки 1704–1717

```
1706 Если (node == nullptr || (node == root() && empty()))
1707   Возвращает node_stats(0, 0)
1709 Если (node->is_leaf())
1710   Возвращает node_stats(1, 0)
1712 Объявляет — node_stats res(0, 1);
1713 Цикл — for (int i = node->start(); i <= node->finish(); ++i)
1714   Обновляет res операцией += с internal_stats(node->child(i))
1716 Возвращает res
```

<a id="sym-2028459"></a>

## absl::container_internal::btree_node::emplace_value

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 1736 · function

```
void absl::container_internal::btree_node::emplace_value(const field_type i,allocator_type * alloc,Args &&...args)
```

AST · строки 1736–1756

```
1739 Вызывает assert(i >= start())
1740 Вызывает assert(i <= finish())
1743 Если (i < finish())
1744   Вызывает transfer_n_backward(finish() - i, /*dest_i=*/i + 1, /*src_i=*/i, this, alloc)
1747 Вызывает value_init(static_cast<field_type>(i), alloc, std::forward<Args>(args)...)
1748 Вызывает set_finish(finish() + 1)
1750 Если (is_internal() && finish() > i + 1)
1751   Цикл — for (field_type j = finish(); j > i + 1; --j)
1752     Вызывает set_child(j, child(j - 1))
1754   Вызывает clear_child(i + 1)
```

<a id="sym-2028460"></a>

## absl::container_internal::btree_node::remove_values

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 1759 · function

```
void absl::container_internal::btree_node::remove_values(const field_type i,const field_type to_erase,allocator_type * alloc)
```

AST · строки 1759–1780

```
1763 Вызывает value_destroy_n(i, to_erase, alloc)
1764 Объявляет — const field_type orig_finish = finish();
1765 Объявляет — const field_type src_i = i + to_erase;
1766 Вызывает transfer_n(orig_finish - src_i, i, src_i, this, alloc)
1768 Если (is_internal())
1770   Цикл — for (field_type j = 0; j < to_erase; ++j)
1771     Вызывает clear_and_delete(child(i + j + 1), alloc)
1774   Цикл — for (field_type j = i + to_erase + 1; j <= orig_finish; ++j)
1775     Вызывает set_child(j - to_erase, child(j))
1776     Вызывает clear_child(j)
1779 Вызывает set_finish(orig_finish - to_erase)
```

<a id="sym-2028461"></a>

## absl::container_internal::btree_node::rebalance_right_to_left

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 1783 · function

```
void absl::container_internal::btree_node::rebalance_right_to_left(field_type to_move,btree_node * right,allocator_type * alloc)
```

AST · строки 1783–1820

```
1786 Вызывает assert(parent() == right->parent())
1787 Вызывает assert(position() + 1 == right->position())
1788 Вызывает assert(right->count() >= count())
1789 Вызывает assert(to_move >= 1)
1790 Вызывает assert(to_move <= right->count())
1793 Вызывает transfer(finish(), position(), parent(), alloc)
1796 Вызывает transfer_n(to_move - 1, finish() + 1, right->start(), right, alloc)
1799 Вызывает parent()->transfer(position(), right->start() + to_move - 1, right, alloc)
1802 Вызывает right->transfer_n(right->count() - to_move, right->start(), right->start() + to_move, right, alloc)
1805 Если (is_internal())
1807   Цикл — for (field_type i = 0; i < to_move; ++i)
1808     Вызывает init_child(finish() + i + 1, right->child(i))
1810   Цикл — for (field_type i = right->start(); i <= right->finish() - to_move; ++i)
1811     Вызывает assert(i + to_move <= right->max_count())
1812     Вызывает right->init_child(i, right->child(i + to_move))
1813     Вызывает right->clear_child(i + to_move)
1818 Вызывает set_finish(finish() + to_move)
1819 Вызывает right->set_finish(right->finish() - to_move)
```

<a id="sym-2028462"></a>

## absl::container_internal::btree_node::rebalance_left_to_right

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 1823 · function

```
void absl::container_internal::btree_node::rebalance_left_to_right(field_type to_move,btree_node * right,allocator_type * alloc)
```

AST · строки 1823–1867

```
1826 Вызывает assert(parent() == right->parent())
1827 Вызывает assert(position() + 1 == right->position())
1828 Вызывает assert(count() >= right->count())
1829 Вызывает assert(to_move >= 1)
1830 Вызывает assert(to_move <= count())
1839 Вызывает right->transfer_n_backward(right->count(), right->start() + to_move, right->start(), right, alloc)
1843 Вызывает right->transfer(right->start() + to_move - 1, position(), parent(), alloc)
1846 Вызывает right->transfer_n(to_move - 1, right->start(), finish() - (to_move - 1), this, alloc)
1850 Вызывает parent()->transfer(position(), finish() - to_move, this, alloc)
1852 Если (is_internal())
1854   Цикл — for (field_type i = right->finish() + 1; i > right->start(); --i)
1855     Вызывает right->init_child(i - 1 + to_move, right->child(i - 1))
1856     Вызывает right->clear_child(i - 1)
1858   Цикл — for (field_type i = 1; i <= to_move; ++i)
1859     Вызывает right->init_child(i - 1, child(finish() - to_move + i))
1860     Вызывает clear_child(finish() - to_move + i)
1865 Вызывает set_finish(finish() - to_move)
1866 Вызывает right->set_finish(right->finish() + to_move)
```

<a id="sym-2028463"></a>

## absl::container_internal::btree_node::split

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 1870 · function

```
void absl::container_internal::btree_node::split(const int insert_position,btree_node * dest,allocator_type * alloc)
```

AST · строки 1870–1906

```
1872 Вызывает assert(dest->count() == 0)
1873 Вызывает assert(max_count() == kNodeSlots)
1879 Если (insert_position == start())
1880   Вызывает dest->set_finish(dest->start() + finish() - 1)
1881 Иначе
1881   Если (insert_position == kNodeSlots)
1882     Вызывает dest->set_finish(dest->start())
1883   Иначе
1884     Вызывает dest->set_finish(dest->start() + count() / 2)
1886 Вызывает set_finish(finish() - dest->count())
1887 Вызывает assert(count() >= 1)
1890 Вызывает dest->transfer_n(dest->count(), dest->start(), finish(), this, alloc)
1893 Операция — --mutable_finish()
1894 Вызывает parent()->emplace_value(position(), alloc, finish_slot())
1895 Вызывает value_destroy(finish(), alloc)
1896 Вызывает parent()->init_child(position() + 1, dest)
1898 Если (is_internal())
1899   Цикл — for (field_type i = dest->start(), j = finish() + 1; i <= dest->finish(); ++i, ++j)
1901     Вызывает assert(child(j) != nullptr)
1902     Вызывает dest->init_child(i, child(j))
1903     Вызывает clear_child(j)
```

<a id="sym-2028464"></a>

## absl::container_internal::btree_node::merge

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 1909 · function

```
void absl::container_internal::btree_node::merge(btree_node * src,allocator_type * alloc)
```

AST · строки 1909–1934

```
1910 Вызывает assert(parent() == src->parent())
1911 Вызывает assert(position() + 1 == src->position())
1914 Вызывает value_init(finish(), alloc, parent()->slot(position()))
1917 Вызывает transfer_n(src->count(), finish() + 1, src->start(), src, alloc)
1919 Если (is_internal())
1921   Цикл — for (field_type i = src->start(), j = finish() + 1; i <= src->finish(); ++i, ++j)
1923     Вызывает init_child(j, src->child(i))
1924     Вызывает src->clear_child(i)
1929 Вызывает set_finish(start() + 1 + count() + src->count())
1930 Вызывает src->set_finish(src->start())
1933 Вызывает parent()->remove_values(position(), /*to_erase=*/1, alloc)
```

<a id="sym-2028465"></a>

## absl::container_internal::btree_node::clear_and_delete

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 1937 · function

```
void absl::container_internal::btree_node::clear_and_delete(btree_node * node,allocator_type * alloc)
```

AST с фрагментами · строки 1937–2001

```
1938 Если (node->is_leaf())
1939   Вызывает node->value_destroy_n(node->start(), node->count(), alloc)
1940   Вызывает deallocate(LeafSize(node->max_count()), node, alloc)
1941   Завершает вызов без значения
1943 Если (node->count() == 0)
1944   Вызывает deallocate(InternalSize(), node, alloc)
1945   Завершает вызов без значения
1949 Объявляет — btree_node *delete_root_parent = node->parent();
1952 Цикл с условием — while (node->is_internal())
1952   Записывает в node значение node->start_child()
1953 Ветка препроцессора — #ifdef ABSL_BTREE_ENABLE_GENERATIONS
1959   Объявляет — btree_node *leftmost_leaf = node;
1963 Объявляет — size_type pos = node->position();
1964 Объявляет — btree_node *parent = node->parent();
1965 Цикл — for (;;)
1967   Вызывает assert(pos <= parent->finish())
1968   Тело цикла — do
1969     Записывает в node значение parent->child(static_cast<field_type>(pos))
1970     Если (node->is_internal())
1972       Цикл с условием — while (node->is_internal())
1972         Записывает в node значение node->start_child()
1973       Записывает в pos значение node->position()
1974       Записывает в parent значение node->parent()
1976     Вызывает node->value_destroy_n(node->start(), node->count(), alloc)
1977     Ветка препроцессора — #ifdef ABSL_BTREE_ENABLE_GENERATIONS
1978       Если (leftmost_leaf != node)
1978         Операция — 
1980     Вызывает deallocate(LeafSize(node->max_count()), node, alloc)
1981     Операция — ++pos
1968   Условие продолжения — (pos <= parent->finish())
1985   Вызывает assert(pos > parent->finish())
1986   Тело цикла — do
1987     Записывает в node значение parent
1988     Записывает в pos значение node->position()
1989     Записывает в parent значение node->parent()
1990     Вызывает node->value_destroy_n(node->start(), node->count(), alloc)
1991     Вызывает deallocate(InternalSize(), node, alloc)
1992     Если (parent == delete_root_parent)
1993       Ветка препроцессора — #ifdef ABSL_BTREE_ENABLE_GENERATIONS
1994         Вызывает deallocate(LeafSize(leftmost_leaf->max_count()), leftmost_leaf, alloc)
1996       Завершает вызов без значения
1998     Операция — ++pos
1986   Условие продолжения — (pos > parent->finish())
```

<a id="sym-2028466"></a>

## absl::container_internal::btree_iterator::distance_slow

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 2008 · function

```
difference_type absl::container_internal::btree_iterator::distance_slow(const_iterator other) const
```

AST · строки 2008–2061

```
2010 Объявляет — const_iterator begin = other;
2011 Объявляет — const_iterator end = *this;
2012 Вызывает assert(begin.node_ != end.node_ || !begin.node_->is_leaf() || begin.position_ != end.position_)
2015 Объявляет — const node_type *node = begin.node_;
2017 Объявляет — difference_type count = node->is_leaf() ? -begin.position_ : 0;
2020 Если (node->is_internal())
2021   Операция — ++count
2022   Записывает в node значение node->child(begin.position_ + 1)
2024 Цикл с условием — while (node->is_internal())
2024   Записывает в node значение node->start_child()
2028 Объявляет — size_type pos = node->position();
2029 Объявляет — const node_type *parent = node->parent();
2030 Цикл — for (;;)
2032   Вызывает assert(pos <= parent->finish())
2033   Тело цикла — do
2034     Записывает в node значение parent->child(static_cast<field_type>(pos))
2035     Если (node->is_internal())
2037       Цикл с условием — while (node->is_internal())
2037         Записывает в node значение node->start_child()
2038       Записывает в pos значение node->position()
2039       Записывает в parent значение node->parent()
2041     Если (node == end.node_)
2041       Возвращает count + end.position_
2042     Если (parent == end.node_ && pos == static_cast<size_type>(end.position_))
2043       Возвращает count + node->count()
2045     Обновляет count операцией += с node->count() + 1
2046     Операция — ++pos
2033   Условие продолжения — (pos <= parent->finish())
2050   Вызывает assert(pos > parent->finish())
2051   Тело цикла — do
2052     Записывает в node значение parent
2053     Записывает в pos значение node->position()
2054     Записывает в parent значение node->parent()
2056     Если (parent == end.node_ && pos == static_cast<size_type>(end.position_))
2057       Возвращает count - 1
2058     Операция — ++pos
2051   Условие продолжения — (pos > parent->finish())
```

<a id="sym-2028467"></a>

## absl::container_internal::btree_iterator::increment_slow

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 2064 · function

```
void absl::container_internal::btree_iterator::increment_slow()
```

AST · строки 2064–2085

```
2065 Если (node_->is_leaf())
2066   Вызывает assert(position_ >= node_->finish())
2067   Объявляет — btree_iterator save(*this);
2068   Цикл с условием — while (position_ == node_->finish() && !node_->is_root())
2069     Вызывает assert(node_->parent()->child(node_->position()) == node_)
2070     Записывает в position_ значение node_->position()
2071     Записывает в node_ значение node_->parent()
2074   Если (position_ == node_->finish())
2075     Записывает в *this значение save
2077 Иначе
2078   Вызывает assert(position_ < node_->finish())
2079   Записывает в node_ значение node_->child(static_cast<field_type>(position_ + 1))
2080   Цикл с условием — while (node_->is_internal())
2081     Записывает в node_ значение node_->start_child()
2083   Записывает в position_ значение node_->start()
```

<a id="sym-2028468"></a>

## absl::container_internal::btree_iterator::decrement_slow

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 2088 · function

```
void absl::container_internal::btree_iterator::decrement_slow()
```

AST · строки 2088–2109

```
2089 Если (node_->is_leaf())
2090   Вызывает assert(position_ <= -1)
2091   Объявляет — btree_iterator save(*this);
2092   Цикл с условием — while (position_ < node_->start() && !node_->is_root())
2093     Вызывает assert(node_->parent()->child(node_->position()) == node_)
2094     Записывает в position_ значение node_->position() - 1
2095     Записывает в node_ значение node_->parent()
2098   Если (position_ < node_->start())
2099     Записывает в *this значение save
2101 Иначе
2102   Вызывает assert(position_ >= node_->start())
2103   Записывает в node_ значение node_->child(static_cast<field_type>(position_))
2104   Цикл с условием — while (node_->is_internal())
2105     Записывает в node_ значение node_->child(node_->finish())
2107   Записывает в position_ значение node_->finish() - 1
```

<a id="sym-2028469"></a>

## absl::container_internal::btree::copy_or_move_values_in_order

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 2115 · function

```
void absl::container_internal::btree::copy_or_move_values_in_order(Btree & other)
```

AST · строки 2115–2132

```
2116 Операция — static_assert(std::is_same<btree, Btree>::value || std::is_same<const btree, Btree>::value, "Btree type must be same or const.");
2119 Вызывает assert(empty())
2123 Объявляет — auto iter = other.begin();
2124 Если (iter == other.end())
2124   Завершает вызов без значения
2125 Вызывает insert_multi(iter.slot())
2126 Операция — ++iter
2127 Цикл — for (; iter != other.end(); ++iter)
2130   Вызывает internal_emplace(end(), iter.slot())
```

<a id="sym-2028470"></a>

## absl::container_internal::btree::static_assert_validation

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 2135 · function

```
bool absl::container_internal::btree::static_assert_validation()
```

AST · строки 2135–2160

```
2136 Операция — static_assert(std::is_nothrow_copy_constructible<key_compare>::value, "Key comparison must be nothrow copy constructible");
2138 Операция — static_assert(std::is_nothrow_copy_constructible<allocator_type>::value, "Allocator must be nothrow copy constructible");
2140 Операция — static_assert(type_traits_internal::is_trivially_copyable<iterator>::value, "iterator not trivially copyable.");
2145 Операция — static_assert( kNodeSlots < (1 << (8 * sizeof(typename node_type::field_type))), "target node size too large");
2150 Операция — static_assert( compare_has_valid_result_type<key_compare, key_type>(), "key comparison function must return absl::{weak,strong}_ordering or " "bool.");
2156 Операция — static_assert(node_type::MinimumOverhead() >= sizeof(void *) + 4, "node space assumption incorrect");
2159 Возвращает true
```

<a id="sym-2028471"></a>

## absl::container_internal::btree::lower_bound_equal

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 2164 · function

```
std::pair<iterator,bool> absl::container_internal::btree::lower_bound_equal(const K & key) const
```

AST · строки 2164–2173

```
2166 Объявляет — const SearchResult<iterator, is_key_compare_to::value> res = internal_lower_bound(key);
2168 Объявляет — const iterator lower = iterator(internal_end(res.value));
2169 Объявляет — const bool equal = res.HasMatch() ? res.IsEq() : lower != end() && !compare_keys(key, lower.key());
2172 Возвращает {lower, equal}
```

<a id="sym-2028472"></a>

## absl::container_internal::btree::equal_range

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 2177 · function

```
std::pair<iterator,iterator> absl::container_internal::btree::equal_range(const K & key)
```

AST · строки 2177–2202

```
2178 Объявляет — const std::pair<iterator, bool> lower_and_equal = lower_bound_equal(key);
2179 Объявляет — const iterator lower = lower_and_equal.first;
2180 Если (!lower_and_equal.second)
2181   Возвращает {lower, lower}
2184 Объявляет — const iterator next = std::next(lower);
2185 Если (!params_type::template can_have_multiple_equivalent_keys<K>())
2190   Вызывает assert(next == end() || compare_keys(key, next.key()))
2191   Возвращает {lower, next}
2197 Если (next == end() || compare_keys(key, next.key()))
2197   Возвращает {lower, next}
2201 Возвращает {lower, upper_bound(key)}
```

<a id="sym-2028473"></a>

## absl::container_internal::btree::insert_unique

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 2206 · function

```
std::pair<iterator,bool> absl::container_internal::btree::insert_unique(const K & key,Args &&...args)
```

AST · строки 2206–2228

```
2208 Если (empty())
2209   Записывает в mutable_root() значение mutable_rightmost() = new_leaf_root_node(1)
2212 Объявляет — SearchResult<iterator, is_key_compare_to::value> res = internal_locate(key);
2213 Объявляет — iterator iter = res.value;
2215 Если (res.HasMatch())
2216   Если (res.IsEq())
2218     Возвращает {iter, false}
2220 Иначе
2221   Объявляет — iterator last = internal_last(iter);
2222   Если (last.node_ && !compare_keys(key, last.key()))
2224     Возвращает {last, false}
2227 Возвращает {internal_emplace(iter, std::forward<Args>(args)...), true}
```

<a id="sym-2028474"></a>

## absl::container_internal::btree::insert_hint_unique

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 2232 · function

```
std::pair<iterator,bool> absl::container_internal::btree::insert_hint_unique(iterator position,const K & key,Args &&...args)
```

AST · строки 2232–2253

```
2235 Если (!empty())
2236   Если (position == end() || compare_keys(key, position.key()))
2237     Если (position == begin() || compare_keys(std::prev(position).key(), key))
2239       Возвращает {internal_emplace(position, std::forward<Args>(args)...), true}
2241   Иначе
2241     Если (compare_keys(position.key(), key))
2242       Операция — ++position
2243       Если (position == end() || compare_keys(key, position.key()))
2245         Возвращает {internal_emplace(position, std::forward<Args>(args)...), true}
2247     Иначе
2249       Возвращает {position, false}
2252 Возвращает insert_unique(key, std::forward<Args>(args)...)
```

<a id="sym-2028475"></a>

## absl::container_internal::btree::insert_iterator_unique

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 2257 · function

```
void absl::container_internal::btree::insert_iterator_unique(InputIterator b,InputIterator e,int)
```

AST · строки 2257–2261

```
2258 Цикл — for (; b != e; ++b)
2259   Вызывает insert_hint_unique(end(), params_type::key(*b), *b)
```

<a id="sym-2028476"></a>

## absl::container_internal::btree::insert_iterator_unique

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 2265 · function

```
void absl::container_internal::btree::insert_iterator_unique(InputIterator b,InputIterator e,char)
```

AST · строки 2265–2273

```
2266 Цикл — for (; b != e; ++b)
2268   Объявляет — auto node_handle = CommonAccess::Construct<node_handle_type>(get_allocator(), *b);
2270   Объявляет — slot_type *slot = CommonAccess::GetSlot(node_handle);
2271   Вызывает insert_hint_unique(end(), params_type::key(slot), slot)
```

<a id="sym-2028477"></a>

## absl::container_internal::btree::insert_multi

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 2277 · function

```
iterator absl::container_internal::btree::insert_multi(const key_type & key,ValueType && v)
```

AST · строки 2277–2287

```
2278 Если (empty())
2279   Записывает в mutable_root() значение mutable_rightmost() = new_leaf_root_node(1)
2282 Объявляет — iterator iter = internal_upper_bound(key);
2283 Если (iter.node_ == nullptr)
2284   Записывает в iter значение end()
2286 Возвращает internal_emplace(iter, std::forward<ValueType>(v))
```

<a id="sym-2028478"></a>

## absl::container_internal::btree::insert_hint_multi

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 2291 · function

```
iterator absl::container_internal::btree::insert_hint_multi(iterator position,ValueType && v)
```

AST · строки 2291–2309

```
2292 Если (!empty())
2293   Объявляет — const key_type &key = params_type::key(v);
2294   Если (position == end() || !compare_keys(position.key(), key))
2295     Если (position == begin() || !compare_keys(key, std::prev(position).key()))
2298       Возвращает internal_emplace(position, std::forward<ValueType>(v))
2300   Иначе
2301     Операция — ++position
2302     Если (position == end() || !compare_keys(position.key(), key))
2304       Возвращает internal_emplace(position, std::forward<ValueType>(v))
2308 Возвращает insert_multi(std::forward<ValueType>(v))
```

<a id="sym-2028479"></a>

## absl::container_internal::btree::insert_iterator_multi

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 2313 · function

```
void absl::container_internal::btree::insert_iterator_multi(InputIterator b,InputIterator e)
```

AST · строки 2313–2317

```
2314 Цикл — for (; b != e; ++b)
2315   Вызывает insert_hint_multi(end(), *b)
```

<a id="sym-2028480"></a>

## absl::container_internal::btree::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 2320 · function

```
btree & absl::container_internal::btree::operator =(const btree & other)
```

AST · строки 2320–2333

```
2321 Если (this != &other)
2322   Вызывает clear()
2324   Записывает в *mutable_key_comp() значение other.key_comp()
2325   Если (absl::allocator_traits< allocator_type>::propagate_on_container_copy_assignment::value)
2327     Записывает в *mutable_allocator() значение other.allocator()
2330   Вызывает copy_or_move_values_in_order(other)
2332 Возвращает *this
```

<a id="sym-2028481"></a>

## absl::container_internal::btree::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 2336 · function

```
auto absl::container_internal::btree::operator =(btree && other)
```

AST · строки 2336–2365

```
2337 Если (this != &other)
2338   Вызывает clear()
2340   Объявляет — using std::swap;
2341   Если (absl::allocator_traits< allocator_type>::propagate_on_container_copy_assignment::value)
2343     Вызывает swap(root_, other.root_)
2345     Вызывает swap(rightmost_, other.rightmost_)
2346     Вызывает swap(size_, other.size_)
2347   Иначе
2348     Если (allocator() == other.allocator())
2349       Вызывает swap(mutable_root(), other.mutable_root())
2350       Вызывает swap(*mutable_key_comp(), *other.mutable_key_comp())
2351       Вызывает swap(mutable_rightmost(), other.mutable_rightmost())
2352       Вызывает swap(size_, other.size_)
2353     Иначе
2359       Записывает в *mutable_key_comp() значение other.key_comp()
2360       Вызывает copy_or_move_values_in_order(other)
2364 Возвращает *this
```

<a id="sym-2028482"></a>

## absl::container_internal::btree::erase

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 2368 · function

```
iterator absl::container_internal::btree::erase(iterator iter)
```

AST · строки 2368–2413

```
2369 Вызывает iter.node_->value_destroy(static_cast<field_type>(iter.position_), mutable_allocator())
2371 Вызывает iter.update_generation()
2373 Объявляет — const bool internal_delete = iter.node_->is_internal();
2374 Если (internal_delete)
2378   Объявляет — iterator internal_iter(iter);
2379   Операция — --iter
2380   Вызывает assert(iter.node_->is_leaf())
2381   Вызывает internal_iter.node_->transfer( static_cast<size_type>(internal_iter.position_), static_cast<size_type>(iter.position_), iter.node_, mutable_allocator())
2385 Иначе
2388   Объявляет — const field_type transfer_from = static_cast<field_type>(iter.position_ + 1);
2390   Объявляет — const field_type num_to_transfer = iter.node_->finish() - transfer_from;
2391   Вызывает iter.node_->transfer_n(num_to_transfer, static_cast<size_type>(iter.position_), transfer_from, iter.node_, mutable_allocator())
2396 Вызывает iter.node_->set_finish(iter.node_->finish() - 1)
2397 Операция — --size_
2406 Объявляет — iterator res = rebalance_after_delete(iter);
2409 Если (internal_delete)
2410   Операция — ++res
2412 Возвращает res
```

<a id="sym-2028483"></a>

## absl::container_internal::btree::rebalance_after_delete

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 2416 · function

```
iterator absl::container_internal::btree::rebalance_after_delete(iterator iter)
```

AST · строки 2416–2454

```
2418 Объявляет — iterator res(iter);
2419 Объявляет — bool first_iteration = true;
2420 Цикл — for (;;)
2421   Если (iter.node_ == root())
2422     Вызывает try_shrink()
2423     Если (empty())
2424       Возвращает end()
2426     Выходит из ближайшего цикла или switch — break;
2428   Если (iter.node_->count() >= kMinNodeValues)
2429     Выходит из ближайшего цикла или switch — break;
2431   Объявляет — bool merged = try_merge_or_rebalance(&iter);
2434   Если (first_iteration)
2435     Записывает в res значение iter
2436     Записывает в first_iteration значение false
2438   Если (!merged)
2439     Выходит из ближайшего цикла или switch — break;
2441   Записывает в iter.position_ значение iter.node_->position()
2442   Записывает в iter.node_ значение iter.node_->parent()
2444 Вызывает res.update_generation()
2448 Если (res.position_ == res.node_->finish())
2449   Записывает в res.position_ значение res.node_->finish() - 1
2450   Операция — ++res
2453 Возвращает res
```

<a id="sym-2028484"></a>

## absl::container_internal::btree::erase_range

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 2457 · function

```
std::pair<size_type,iterator> absl::container_internal::btree::erase_range(iterator begin,iterator end)
```

AST · строки 2457–2499

```
2459 Объявляет — size_type count = static_cast<size_type>(end - begin);
2460 Вызывает assert(count >= 0)
2462 Если (count == 0)
2463   Возвращает {0, begin}
2466 Если (static_cast<size_type>(count) == size_)
2467   Вызывает clear()
2468   Возвращает {count, this->end()}
2471 Если (begin.node_ == end.node_)
2472   Вызывает assert(end.position_ > begin.position_)
2473   Вызывает begin.node_->remove_values( static_cast<field_type>(begin.position_), static_cast<field_type>(end.position_ - begin.position_), mutable_allocator())
2477   Обновляет size_ операцией -= с count
2478   Возвращает {count, rebalance_after_delete(begin)}
2481 Объявляет — const size_type target_size = size_ - count;
2482 Цикл с условием — while (size_ > target_size)
2483   Если (begin.node_->is_leaf())
2484     Объявляет — const size_type remaining_to_erase = size_ - target_size;
2485     Объявляет — const size_type remaining_in_node = static_cast<size_type>(begin.node_->finish() - begin.position_);
2487     Объявляет — const field_type to_erase = static_cast<field_type>( (std::min)(remaining_to_erase, remaining_in_node));
2489     Вызывает begin.node_->remove_values(static_cast<field_type>(begin.position_), to_erase, mutable_allocator())
2491     Обновляет size_ операцией -= с to_erase
2492     Записывает в begin значение rebalance_after_delete(begin)
2493   Иначе
2494     Записывает в begin значение erase(begin)
2497 Вызывает begin.update_generation()
2498 Возвращает {count, begin}
```

<a id="sym-2028485"></a>

## absl::container_internal::btree::clear

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 2502 · function

```
void absl::container_internal::btree::clear()
```

AST · строки 2502–2508

```
2503 Если (!empty())
2504   Вызывает node_type::clear_and_delete(root(), mutable_allocator())
2506 Записывает в mutable_root() значение mutable_rightmost() = EmptyNode()
2507 Записывает в size_ значение 0
```

<a id="sym-2028486"></a>

## absl::container_internal::btree::swap

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 2511 · function

```
void absl::container_internal::btree::swap(btree & other)
```

AST · строки 2511–2525

```
2512 Объявляет — using std::swap;
2513 Если (absl::allocator_traits< allocator_type>::propagate_on_container_swap::value)
2516   Вызывает swap(rightmost_, other.rightmost_)
2517 Иначе
2519   Вызывает assert(allocator() == other.allocator())
2520   Вызывает swap(mutable_rightmost(), other.mutable_rightmost())
2521   Вызывает swap(*mutable_key_comp(), *other.mutable_key_comp())
2523 Вызывает swap(mutable_root(), other.mutable_root())
2524 Вызывает swap(size_, other.size_)
```

<a id="sym-2028487"></a>

## absl::container_internal::btree::verify

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 2528 · function

```
void absl::container_internal::btree::verify() const
```

AST · строки 2528–2537

```
2529 Вызывает assert(root() != nullptr)
2530 Вызывает assert(leftmost() != nullptr)
2531 Вызывает assert(rightmost() != nullptr)
2532 Вызывает assert(empty() || size() == internal_verify(root(), nullptr, nullptr))
2533 Вызывает assert(leftmost() == (++const_iterator(root(), -1)).node_)
2534 Вызывает assert(rightmost() == (--const_iterator(root(), root()->finish())).node_)
2535 Вызывает assert(leftmost()->is_leaf())
2536 Вызывает assert(rightmost()->is_leaf())
```

<a id="sym-2028488"></a>

## absl::container_internal::btree::rebalance_or_split

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 2540 · function

```
void absl::container_internal::btree::rebalance_or_split(iterator * iter)
```

AST · строки 2540–2644

```
2541 Объявляет — node_type *&node = iter->node_;
2542 Объявляет — int &insert_position = iter->position_;
2543 Вызывает assert(node->count() == node->max_count())
2544 Вызывает assert(kNodeSlots == node->max_count())
2547 Объявляет — node_type *parent = node->parent();
2548 Если (node != root())
2549   Если (node->position() > parent->start())
2551     Объявляет — node_type *left = parent->child(node->position() - 1);
2552     Вызывает assert(left->max_count() == kNodeSlots)
2553     Если (left->count() < kNodeSlots)
2557       Объявляет — field_type to_move = (kNodeSlots - left->count()) / (1 + (static_cast<field_type>(insert_position) < kNodeSlots));
2560       Записывает в to_move значение (std::max)(field_type{1}, to_move)
2562       Если (static_cast<field_type>(insert_position) - to_move >= node->start() || left->count() + to_move < kNodeSlots)
2565         Вызывает left->rebalance_right_to_left(to_move, node, mutable_allocator())
2567         Вызывает assert(node->max_count() - node->count() == to_move)
2568         Записывает в insert_position значение static_cast<int>( static_cast<field_type>(insert_position) - to_move)
2570         Если (insert_position < node->start())
2571           Записывает в insert_position значение insert_position + left->count() + 1
2572           Записывает в node значение left
2575         Вызывает assert(node->count() < node->max_count())
2576         Завершает вызов без значения
2581   Если (node->position() < parent->finish())
2583     Объявляет — node_type *right = parent->child(node->position() + 1);
2584     Вызывает assert(right->max_count() == kNodeSlots)
2585     Если (right->count() < kNodeSlots)
2589       Объявляет — field_type to_move = (kNodeSlots - right->count()) / (1 + (insert_position > node->start()));
2591       Записывает в to_move значение (std::max)(field_type{1}, to_move)
2593       Если (static_cast<field_type>(insert_position) <= node->finish() - to_move || right->count() + to_move < kNodeSlots)
2596         Вызывает node->rebalance_left_to_right(to_move, right, mutable_allocator())
2598         Если (insert_position > node->finish())
2599           Записывает в insert_position значение insert_position - node->count() - 1
2600           Записывает в node значение right
2603         Вызывает assert(node->count() < node->max_count())
2604         Завершает вызов без значения
2611   Вызывает assert(parent->max_count() == kNodeSlots)
2612   Если (parent->count() == kNodeSlots)
2613     Объявляет — iterator parent_iter(node->parent(), node->position());
2614     Вызывает rebalance_or_split(&parent_iter)
2616 Иначе
2620   Записывает в parent значение new_internal_node(parent)
2621   Вызывает parent->set_generation(root()->generation())
2622   Вызывает parent->init_child(parent->start(), root())
2623   Записывает в mutable_root() значение parent
2625   Вызывает assert(parent->start_child()->is_internal() || parent->start_child() == rightmost())
2630 Объявляет — node_type *split_node;
2631 Если (node->is_leaf())
2632   Записывает в split_node значение new_leaf_node(parent)
2633   Вызывает node->split(insert_position, split_node, mutable_allocator())
2634   Если (rightmost() == node)
2634     Записывает в mutable_rightmost() значение split_node
2635 Иначе
2636   Записывает в split_node значение new_internal_node(parent)
2637   Вызывает node->split(insert_position, split_node, mutable_allocator())
2640 Если (insert_position > node->finish())
2641   Записывает в insert_position значение insert_position - node->count() - 1
2642   Записывает в node значение split_node
```

<a id="sym-2028489"></a>

## absl::container_internal::btree::merge_nodes

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 2647 · function

```
void absl::container_internal::btree::merge_nodes(node_type * left,node_type * right)
```

AST · строки 2647–2650

```
2648 Вызывает left->merge(right, mutable_allocator())
2649 Если (rightmost() == right)
2649   Записывает в mutable_rightmost() значение left
```

<a id="sym-2028490"></a>

## absl::container_internal::btree::try_merge_or_rebalance

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 2653 · function

```
bool absl::container_internal::btree::try_merge_or_rebalance(iterator * iter)
```

AST · строки 2653–2704

```
2654 Объявляет — node_type *parent = iter->node_->parent();
2655 Если (iter->node_->position() > parent->start())
2657   Объявляет — node_type *left = parent->child(iter->node_->position() - 1);
2658   Вызывает assert(left->max_count() == kNodeSlots)
2659   Если (1U + left->count() + iter->node_->count() <= kNodeSlots)
2660     Обновляет iter->position_ операцией += с 1 + left->count()
2661     Вызывает merge_nodes(left, iter->node_)
2662     Записывает в iter->node_ значение left
2663     Возвращает true
2666 Если (iter->node_->position() < parent->finish())
2668   Объявляет — node_type *right = parent->child(iter->node_->position() + 1);
2669   Вызывает assert(right->max_count() == kNodeSlots)
2670   Если (1U + iter->node_->count() + right->count() <= kNodeSlots)
2671     Вызывает merge_nodes(iter->node_, right)
2672     Возвращает true
2678   Если (right->count() > kMinNodeValues && (iter->node_->count() == 0 || iter->position_ > iter->node_->start()))
2680     Объявляет — field_type to_move = (right->count() - iter->node_->count()) / 2;
2681     Записывает в to_move значение (std::min)(to_move, static_cast<field_type>(right->count() - 1))
2683     Вызывает iter->node_->rebalance_right_to_left(to_move, right, mutable_allocator())
2684     Возвращает false
2687 Если (iter->node_->position() > parent->start())
2692   Объявляет — node_type *left = parent->child(iter->node_->position() - 1);
2693   Если (left->count() > kMinNodeValues && (iter->node_->count() == 0 || iter->position_ < iter->node_->finish()))
2696     Объявляет — field_type to_move = (left->count() - iter->node_->count()) / 2;
2697     Записывает в to_move значение (std::min)(to_move, static_cast<field_type>(left->count() - 1))
2698     Вызывает left->rebalance_left_to_right(to_move, iter->node_, mutable_allocator())
2699     Обновляет iter->position_ операцией += с to_move
2700     Возвращает false
2703 Возвращает false
```

<a id="sym-2028491"></a>

## absl::container_internal::btree::try_shrink

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 2707 · function

```
void absl::container_internal::btree::try_shrink()
```

AST · строки 2707–2722

```
2708 Объявляет — node_type *orig_root = root();
2709 Если (orig_root->count() > 0)
2710   Завершает вызов без значения
2713 Если (orig_root->is_leaf())
2714   Вызывает assert(size() == 0)
2715   Записывает в mutable_root() значение mutable_rightmost() = EmptyNode()
2716 Иначе
2717   Объявляет — node_type *child = orig_root->start_child();
2718   Вызывает child->make_root()
2719   Записывает в mutable_root() значение child
2721 Вызывает node_type::clear_and_delete(orig_root, mutable_allocator())
```

<a id="sym-2028492"></a>

## absl::container_internal::btree::internal_last

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 2726 · function

```
IterType absl::container_internal::btree::internal_last(IterType iter)
```

AST · строки 2726–2738

```
2727 Вызывает assert(iter.node_ != nullptr)
2728 Цикл с условием — while (iter.position_ == iter.node_->finish())
2729   Записывает в iter.position_ значение iter.node_->position()
2730   Записывает в iter.node_ значение iter.node_->parent()
2731   Если (iter.node_->is_leaf())
2732     Записывает в iter.node_ значение nullptr
2733     Выходит из ближайшего цикла или switch — break;
2736 Вызывает iter.update_generation()
2737 Возвращает iter
```

<a id="sym-2028493"></a>

## absl::container_internal::btree::internal_emplace

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 2742 · function

```
iterator absl::container_internal::btree::internal_emplace(iterator iter,Args &&...args)
```

AST · строки 2742–2779

```
2744 Если (iter.node_->is_internal())
2747   Операция — --iter
2748   Операция — ++iter.position_
2750 Объявляет — const field_type max_count = iter.node_->max_count();
2751 Объявляет — allocator_type *alloc = mutable_allocator();
2752 Если (iter.node_->count() == max_count)
2754   Если (max_count < kNodeSlots)
2757     Вызывает assert(iter.node_ == root())
2758     Записывает в iter.node_ значение new_leaf_root_node(static_cast<field_type>( (std::min)(static_cast<int>(kNodeSlots), 2 * max_count)))
2761     Объявляет — node_type *old_root = root();
2762     Объявляет — node_type *new_root = iter.node_;
2763     Вызывает new_root->transfer_n(old_root->count(), new_root->start(), old_root->start(), old_root, alloc)
2765     Вызывает new_root->set_finish(old_root->finish())
2766     Вызывает old_root->set_finish(old_root->start())
2767     Вызывает new_root->set_generation(old_root->generation())
2768     Вызывает node_type::clear_and_delete(old_root, alloc)
2769     Записывает в mutable_root() значение mutable_rightmost() = new_root
2770   Иначе
2771     Вызывает rebalance_or_split(&iter)
2774 Вызывает iter.node_->emplace_value(static_cast<field_type>(iter.position_), alloc, std::forward<Args>(args)...)
2776 Операция — ++size_
2777 Вызывает iter.update_generation()
2778 Возвращает iter
```

<a id="sym-2028494"></a>

## absl::container_internal::btree::internal_locate

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 2783 · function

```
SearchResult<iterator,is_key_compare_to::value> absl::container_internal::btree::internal_locate(const K & key) const
```

AST · строки 2783–2805

```
2785 Объявляет — iterator iter(const_cast<node_type *>(root()));
2786 Цикл — for (;;)
2787   Объявляет — SearchResult<size_type, is_key_compare_to::value> res = iter.node_->lower_bound(key, key_comp());
2789   Записывает в iter.position_ значение static_cast<int>(res.value)
2790   Если (res.IsEq())
2791     Возвращает {iter, MatchKind::kEq}
2797   Если (iter.node_->is_leaf())
2798     Выходит из ближайшего цикла или switch — break;
2800   Записывает в iter.node_ значение iter.node_->child(static_cast<field_type>(iter.position_))
2804 Возвращает {iter, MatchKind::kNe}
```

<a id="sym-2028495"></a>

## absl::container_internal::btree::internal_lower_bound

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 2809 · function

```
SearchResult<iterator,is_key_compare_to::value> absl::container_internal::btree::internal_lower_bound(const K & key) const
```

AST · строки 2809–2830

```
2811 Если (!params_type::template can_have_multiple_equivalent_keys<K>())
2812   Объявляет — SearchResult<iterator, is_key_compare_to::value> ret = internal_locate(key);
2813   Записывает в ret.value значение internal_last(ret.value)
2814   Возвращает ret
2816 Объявляет — iterator iter(const_cast<node_type *>(root()));
2817 Объявляет — SearchResult<size_type, is_key_compare_to::value> res;
2818 Объявляет — bool seen_eq = false;
2819 Цикл — for (;;)
2820   Записывает в res значение iter.node_->lower_bound(key, key_comp())
2821   Записывает в iter.position_ значение static_cast<int>(res.value)
2822   Если (iter.node_->is_leaf())
2823     Выходит из ближайшего цикла или switch — break;
2825   Записывает в seen_eq значение seen_eq || res.IsEq()
2826   Записывает в iter.node_ значение iter.node_->child(static_cast<field_type>(iter.position_))
2828 Если (res.IsEq())
2828   Возвращает {iter, MatchKind::kEq}
2829 Возвращает {internal_last(iter), seen_eq ? MatchKind::kEq : MatchKind::kNe}
```

<a id="sym-2028496"></a>

## absl::container_internal::btree::internal_upper_bound

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 2834 · function

```
iterator absl::container_internal::btree::internal_upper_bound(const K & key) const
```

AST · строки 2834–2844

```
2835 Объявляет — iterator iter(const_cast<node_type *>(root()));
2836 Цикл — for (;;)
2837   Записывает в iter.position_ значение static_cast<int>(iter.node_->upper_bound(key, key_comp()))
2838   Если (iter.node_->is_leaf())
2839     Выходит из ближайшего цикла или switch — break;
2841   Записывает в iter.node_ значение iter.node_->child(static_cast<field_type>(iter.position_))
2843 Возвращает internal_last(iter)
```

<a id="sym-2028497"></a>

## absl::container_internal::btree::internal_find

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 2848 · function

```
iterator absl::container_internal::btree::internal_find(const K & key) const
```

AST · строки 2848–2861

```
2849 Объявляет — SearchResult<iterator, is_key_compare_to::value> res = internal_locate(key);
2850 Если (res.HasMatch())
2851   Если (res.IsEq())
2852     Возвращает res.value
2854 Иначе
2855   Объявляет — const iterator iter = internal_last(res.value);
2856   Если (iter.node_ != nullptr && !compare_keys(key, iter.key()))
2857     Возвращает iter
2860 Возвращает {nullptr, 0}
```

<a id="sym-2028498"></a>

## absl::container_internal::btree::internal_verify

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 2864 · function

```
btree<P>::size_type absl::container_internal::btree::internal_verify(const node_type * node,const key_type * lo,const key_type * hi) const
```

AST · строки 2864–2889

```
2866 Вызывает assert(node->count() > 0)
2867 Вызывает assert(node->count() <= node->max_count())
2868 Если (lo)
2869   Вызывает assert(!compare_keys(node->key(node->start()), *lo))
2871 Если (hi)
2872   Вызывает assert(!compare_keys(*hi, node->key(node->finish() - 1)))
2874 Цикл — for (int i = node->start() + 1; i < node->finish(); ++i)
2875   Вызывает assert(!compare_keys(node->key(i), node->key(i - 1)))
2877 Объявляет — size_type count = node->count();
2878 Если (node->is_internal())
2879   Цикл — for (field_type i = node->start(); i <= node->finish(); ++i)
2880     Вызывает assert(node->child(i) != nullptr)
2881     Вызывает assert(node->child(i)->parent() == node)
2882     Вызывает assert(node->child(i)->position() == i)
2883     Обновляет count операцией += с internal_verify(node->child(i), i == node->start() ? lo : &node->key(i - 1), i == node->finish() ? hi : &node->key(i))
2888 Возвращает count
```

<a id="sym-2028499"></a>

## absl::container_internal::btree_access::erase_if

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree.h, строка 2893 · function

```
BtreeContainer::size_type absl::container_internal::btree_access::erase_if(BtreeContainer & container,Pred pred)
```

AST · строки 2893–2930

```
2895 Объявляет — const auto initial_size = container.size();
2896 Объявляет — auto &tree = container.tree_;
2897 Объявляет — auto *alloc = tree.mutable_allocator();
2898 Цикл — for (auto it = container.begin(); it != container.end();)
2899   Если (!pred(*it))
2900     Операция — ++it
2901     Переходит к следующей итерации — continue;
2903   Объявляет — auto *node = it.node_;
2904   Если (node->is_internal())
2906     Записывает в it значение container.erase(it)
2907     Переходит к следующей итерации — continue;
2913   Объявляет — int to_pos = it.position_;
2914   Вызывает node->value_destroy(it.position_, alloc)
2915   Цикл с условием — while (++it.position_ < node->finish())
2916     Вызывает it.update_generation()
2917     Если (pred(*it))
2918       Вызывает node->value_destroy(it.position_, alloc)
2919     Иначе
2920       Вызывает node->transfer(node->slot(to_pos++), node->slot(it.position_), alloc)
2923   Объявляет — const int num_deleted = node->finish() - to_pos;
2924   Обновляет tree.size_ операцией -= с num_deleted
2925   Вызывает node->set_finish(to_pos)
2926   Записывает в it.position_ значение to_pos
2927   Записывает в it значение tree.rebalance_after_delete(it)
2929 Возвращает initial_size - container.size()
```

<a id="sym-2028500"></a>

## absl::container_internal::btree_container::btree_container

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree_container.h, строка 69 · function

```
absl::container_internal::btree_container::btree_container()
```

AST · строки 69–69

```
69 Инициализирует — : tree_(key_compare(), allocator_type())
69 Пустое тело функции.
```

<a id="sym-2028501"></a>

## absl::container_internal::btree_container::btree_container

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree_container.h, строка 70 · function

```
absl::container_internal::btree_container::btree_container(const key_compare & comp,const allocator_type & alloc=allocator_type ())
```

AST · строки 70–72

```
72 Инициализирует — : tree_(comp, alloc)
72 Пустое тело функции.
```

<a id="sym-2028502"></a>

## absl::container_internal::btree_container::btree_container

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree_container.h, строка 73 · function

```
absl::container_internal::btree_container::btree_container(const allocator_type & alloc)
```

AST · строки 73–74

```
74 Инициализирует — : tree_(key_compare(), alloc)
74 Пустое тело функции.
```

<a id="sym-2028503"></a>

## absl::container_internal::btree_container::btree_container

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree_container.h, строка 76 · function

```
absl::container_internal::btree_container::btree_container(const btree_container & other)
```

AST · строки 76–79

```
77 Инициализирует — : btree_container(other, absl::allocator_traits<allocator_type>:: select_on_container_copy_construction( other.get_allocator()))
79 Пустое тело функции.
```

<a id="sym-2028504"></a>

## absl::container_internal::btree_container::btree_container

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree_container.h, строка 80 · function

```
absl::container_internal::btree_container::btree_container(const btree_container & other,const allocator_type & alloc)
```

AST · строки 80–81

```
81 Инициализирует — : tree_(other.tree_, alloc)
81 Пустое тело функции.
```

<a id="sym-2028505"></a>

## absl::container_internal::btree_container::btree_container

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree_container.h, строка 83 · prototype

```
absl::container_internal::btree_container::btree_container(btree_container && other)
```

Реализация для этой записи пока не установлена.

<a id="sym-2028506"></a>

## absl::container_internal::btree_container::btree_container

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree_container.h, строка 85 · function

```
absl::container_internal::btree_container::btree_container(btree_container && other,const allocator_type & alloc)
```

AST · строки 85–86

```
86 Инициализирует — : tree_(std::move(other.tree_), alloc)
86 Пустое тело функции.
```

<a id="sym-2028507"></a>

## absl::container_internal::btree_container::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree_container.h, строка 88 · prototype

```
btree_container & absl::container_internal::btree_container::operator =(const btree_container & other)
```

Явное объявление · строки 88–88

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2028508"></a>

## absl::container_internal::btree_container::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree_container.h, строка 89 · prototype

```
btree_container & absl::container_internal::btree_container::operator =(btree_container && other)
```

Явное объявление · строки 89–89

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2028509"></a>

## absl::container_internal::btree_container::begin

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree_container.h, строка 93 · function

```
iterator absl::container_internal::btree_container::begin()
```

Возвращает результат tree_.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–93

```
93 Возвращает tree_.begin()
```

<a id="sym-2028510"></a>

## absl::container_internal::btree_container::begin

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree_container.h, строка 94 · function

```
const_iterator absl::container_internal::btree_container::begin() const
```

Возвращает результат tree_.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–94

```
94 Возвращает tree_.begin()
```

<a id="sym-2028511"></a>

## absl::container_internal::btree_container::cbegin

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree_container.h, строка 95 · function

```
const_iterator absl::container_internal::btree_container::cbegin() const
```

Возвращает результат tree_.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–95

```
95 Возвращает tree_.begin()
```

<a id="sym-2028512"></a>

## absl::container_internal::btree_container::end

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree_container.h, строка 96 · function

```
iterator absl::container_internal::btree_container::end()
```

Возвращает результат tree_.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–96

```
96 Возвращает tree_.end()
```

<a id="sym-2028513"></a>

## absl::container_internal::btree_container::end

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree_container.h, строка 97 · function

```
const_iterator absl::container_internal::btree_container::end() const
```

Возвращает результат tree_.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–97

```
97 Возвращает tree_.end()
```

<a id="sym-2028514"></a>

## absl::container_internal::btree_container::cend

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree_container.h, строка 98 · function

```
const_iterator absl::container_internal::btree_container::cend() const
```

Возвращает результат tree_.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–98

```
98 Возвращает tree_.end()
```

<a id="sym-2028515"></a>

## absl::container_internal::btree_container::rbegin

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree_container.h, строка 99 · function

```
reverse_iterator absl::container_internal::btree_container::rbegin()
```

Возвращает результат tree_.rbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–99

```
99 Возвращает tree_.rbegin()
```

<a id="sym-2028516"></a>

## absl::container_internal::btree_container::rbegin

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree_container.h, строка 100 · function

```
const_reverse_iterator absl::container_internal::btree_container::rbegin() const
```

Возвращает результат tree_.rbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 100–100

```
100 Возвращает tree_.rbegin()
```

<a id="sym-2028517"></a>

## absl::container_internal::btree_container::crbegin

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree_container.h, строка 101 · function

```
const_reverse_iterator absl::container_internal::btree_container::crbegin() const
```

Возвращает результат tree_.rbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–101

```
101 Возвращает tree_.rbegin()
```

<a id="sym-2028518"></a>

## absl::container_internal::btree_container::rend

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree_container.h, строка 102 · function

```
reverse_iterator absl::container_internal::btree_container::rend()
```

Возвращает результат tree_.rend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–102

```
102 Возвращает tree_.rend()
```

<a id="sym-2028519"></a>

## absl::container_internal::btree_container::rend

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree_container.h, строка 103 · function

```
const_reverse_iterator absl::container_internal::btree_container::rend() const
```

Возвращает результат tree_.rend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 103–103

```
103 Возвращает tree_.rend()
```

<a id="sym-2028520"></a>

## absl::container_internal::btree_container::crend

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree_container.h, строка 104 · function

```
const_reverse_iterator absl::container_internal::btree_container::crend() const
```

Возвращает результат tree_.rend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 104–104

```
104 Возвращает tree_.rend()
```

<a id="sym-2028521"></a>

## absl::container_internal::btree_container::count

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree_container.h, строка 108 · function

```
size_type absl::container_internal::btree_container::count(const key_arg<K> & key) const
```

AST · строки 108–111

```
109 Объявляет — auto equal_range = this->equal_range(key);
110 Возвращает equal_range.second - equal_range.first
```

<a id="sym-2028522"></a>

## absl::container_internal::btree_container::find

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree_container.h, строка 113 · function

```
iterator absl::container_internal::btree_container::find(const key_arg<K> & key)
```

Возвращает результат tree_.find с аргументами key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–115

```
114 Возвращает tree_.find(key)
```

<a id="sym-2028523"></a>

## absl::container_internal::btree_container::find

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree_container.h, строка 117 · function

```
const_iterator absl::container_internal::btree_container::find(const key_arg<K> & key) const
```

Возвращает результат tree_.find с аргументами key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 117–119

```
118 Возвращает tree_.find(key)
```

<a id="sym-2028524"></a>

## absl::container_internal::btree_container::contains

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree_container.h, строка 121 · function

```
bool absl::container_internal::btree_container::contains(const key_arg<K> & key) const
```

AST · строки 121–123

```
122 Возвращает find(key) != end()
```

<a id="sym-2028525"></a>

## absl::container_internal::btree_container::lower_bound

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree_container.h, строка 125 · function

```
iterator absl::container_internal::btree_container::lower_bound(const key_arg<K> & key)
```

Возвращает результат tree_.lower_bound с аргументами key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 125–127

```
126 Возвращает tree_.lower_bound(key)
```

<a id="sym-2028526"></a>

## absl::container_internal::btree_container::lower_bound

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree_container.h, строка 129 · function

```
const_iterator absl::container_internal::btree_container::lower_bound(const key_arg<K> & key) const
```

Возвращает результат tree_.lower_bound с аргументами key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 129–131

```
130 Возвращает tree_.lower_bound(key)
```

<a id="sym-2028527"></a>

## absl::container_internal::btree_container::upper_bound

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree_container.h, строка 133 · function

```
iterator absl::container_internal::btree_container::upper_bound(const key_arg<K> & key)
```

Возвращает результат tree_.upper_bound с аргументами key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 133–135

```
134 Возвращает tree_.upper_bound(key)
```

<a id="sym-2028528"></a>

## absl::container_internal::btree_container::upper_bound

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree_container.h, строка 137 · function

```
const_iterator absl::container_internal::btree_container::upper_bound(const key_arg<K> & key) const
```

Возвращает результат tree_.upper_bound с аргументами key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 137–139

```
138 Возвращает tree_.upper_bound(key)
```

<a id="sym-2028529"></a>

## absl::container_internal::btree_container::equal_range

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree_container.h, строка 141 · function

```
std::pair<iterator,iterator> absl::container_internal::btree_container::equal_range(const key_arg<K> & key)
```

Возвращает результат tree_.equal_range с аргументами key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 141–143

```
142 Возвращает tree_.equal_range(key)
```

<a id="sym-2028530"></a>

## absl::container_internal::btree_container::equal_range

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree_container.h, строка 145 · function

```
std::pair<const_iterator,const_iterator> absl::container_internal::btree_container::equal_range(const key_arg<K> & key) const
```

Возвращает результат tree_.equal_range с аргументами key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 145–148

```
147 Возвращает tree_.equal_range(key)
```

<a id="sym-2028531"></a>

## absl::container_internal::btree_container::erase

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree_container.h, строка 156 · function

```
iterator absl::container_internal::btree_container::erase(const_iterator iter)
```

AST · строки 156–156

```
156 Возвращает tree_.erase(iterator(iter))
```

<a id="sym-2028532"></a>

## absl::container_internal::btree_container::erase

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree_container.h, строка 157 · function

```
iterator absl::container_internal::btree_container::erase(iterator iter)
```

Возвращает результат tree_.erase с аргументами iter. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 157–157

```
157 Возвращает tree_.erase(iter)
```

<a id="sym-2028533"></a>

## absl::container_internal::btree_container::erase

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree_container.h, строка 158 · function

```
iterator absl::container_internal::btree_container::erase(const_iterator first,const_iterator last)
```

AST · строки 158–160

```
159 Возвращает tree_.erase_range(iterator(first), iterator(last)).second
```

<a id="sym-2028534"></a>

## absl::container_internal::btree_container::erase

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree_container.h, строка 162 · function

```
size_type absl::container_internal::btree_container::erase(const key_arg<K> & key)
```

AST · строки 162–165

```
163 Объявляет — auto equal_range = this->equal_range(key);
164 Возвращает tree_.erase_range(equal_range.first, equal_range.second).first
```

<a id="sym-2028535"></a>

## absl::container_internal::btree_container::extract

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree_container.h, строка 168 · function

```
node_type absl::container_internal::btree_container::extract(iterator position)
```

AST · строки 168–175

```
171 Объявляет — auto node = CommonAccess::Construct<node_type>(get_allocator(), position.slot());
173 Вызывает erase(position)
174 Возвращает node
```

<a id="sym-2028536"></a>

## absl::container_internal::btree_container::extract

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree_container.h, строка 176 · function

```
node_type absl::container_internal::btree_container::extract(const_iterator position)
```

AST · строки 176–178

```
177 Возвращает extract(iterator(position))
```

<a id="sym-2028537"></a>

## absl::container_internal::btree_container::clear

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree_container.h, строка 181 · function

```
ABSL_ATTRIBUTE_REINITIALIZES void absl::container_internal::btree_container::clear()
```

Передаёт управление tree_.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 181–181

```
181 Вызывает tree_.clear()
```

<a id="sym-2028538"></a>

## absl::container_internal::btree_container::swap

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree_container.h, строка 182 · function

```
void absl::container_internal::btree_container::swap(btree_container & other)
```

Передаёт управление tree_.swap с аргументами other.tree_. Сам вызов записан как отдельная инструкция.

AST · строки 182–182

```
182 Вызывает tree_.swap(other.tree_)
```

<a id="sym-2028539"></a>

## absl::container_internal::btree_container::verify

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree_container.h, строка 183 · function

```
void absl::container_internal::btree_container::verify() const
```

Передаёт управление tree_.verify без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 183–183

```
183 Вызывает tree_.verify()
```

<a id="sym-2028540"></a>

## absl::container_internal::btree_container::size

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree_container.h, строка 186 · function

```
size_type absl::container_internal::btree_container::size() const
```

Возвращает результат tree_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 186–186

```
186 Возвращает tree_.size()
```

<a id="sym-2028541"></a>

## absl::container_internal::btree_container::max_size

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree_container.h, строка 187 · function

```
size_type absl::container_internal::btree_container::max_size() const
```

Возвращает результат tree_.max_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 187–187

```
187 Возвращает tree_.max_size()
```

<a id="sym-2028542"></a>

## absl::container_internal::btree_container::empty

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree_container.h, строка 188 · function

```
bool absl::container_internal::btree_container::empty() const
```

Возвращает результат tree_.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 188–188

```
188 Возвращает tree_.empty()
```

<a id="sym-2028543"></a>

## absl::container_internal::operator ==

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree_container.h, строка 190 · function

```
bool absl::container_internal::operator ==(const btree_container & x,const btree_container & y)
```

AST · строки 190–193

```
191 Если (x.size() != y.size())
191   Возвращает false
192 Возвращает std::equal(x.begin(), x.end(), y.begin())
```

<a id="sym-2028544"></a>

## absl::container_internal::operator !=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree_container.h, строка 195 · function

```
bool absl::container_internal::operator !=(const btree_container & x,const btree_container & y)
```

AST · строки 195–197

```
196 Возвращает !(x == y)
```

<a id="sym-2028545"></a>

## absl::container_internal::operator <

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree_container.h, строка 199 · function

```
bool absl::container_internal::operator <(const btree_container & x,const btree_container & y)
```

AST · строки 199–201

```
200 Возвращает std::lexicographical_compare(x.begin(), x.end(), y.begin(), y.end())
```

<a id="sym-2028546"></a>

## absl::container_internal::operator >

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree_container.h, строка 203 · function

```
bool absl::container_internal::operator >(const btree_container & x,const btree_container & y)
```

Результат определяет оператор < для левого операнда y и правого операнда x.

AST · строки 203–205

```
204 Возвращает y < x
```

<a id="sym-2028547"></a>

## absl::container_internal::operator <=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree_container.h, строка 207 · function

```
bool absl::container_internal::operator <=(const btree_container & x,const btree_container & y)
```

AST · строки 207–209

```
208 Возвращает !(y < x)
```

<a id="sym-2028548"></a>

## absl::container_internal::operator >=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree_container.h, строка 211 · function

```
bool absl::container_internal::operator >=(const btree_container & x,const btree_container & y)
```

AST · строки 211–213

```
212 Возвращает !(x < y)
```

<a id="sym-2028549"></a>

## absl::container_internal::btree_container::get_allocator

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree_container.h, строка 216 · function

```
allocator_type absl::container_internal::btree_container::get_allocator() const
```

Возвращает результат tree_.get_allocator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 216–216

```
216 Возвращает tree_.get_allocator()
```

<a id="sym-2028550"></a>

## absl::container_internal::btree_container::key_comp

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree_container.h, строка 219 · function

```
key_compare absl::container_internal::btree_container::key_comp() const
```

AST · строки 219–219

```
219 Возвращает key_compare(tree_.key_comp())
```

<a id="sym-2028551"></a>

## absl::container_internal::btree_container::value_comp

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree_container.h, строка 220 · function

```
value_compare absl::container_internal::btree_container::value_comp() const
```

Возвращает результат tree_.value_comp без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 220–220

```
220 Возвращает tree_.value_comp()
```

<a id="sym-2028552"></a>

## absl::container_internal::AbslHashValue

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree_container.h, строка 224 · function

```
State absl::container_internal::AbslHashValue(State h,const btree_container & b)
```

AST · строки 224–229

```
225 Перебор — for (const auto &v : b)
226   Записывает в h значение State::combine(std::move(h), v)
228 Возвращает State::combine(std::move(h), b.size())
```

<a id="sym-2028553"></a>

## absl::container_internal::btree_set_container::btree_set_container

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree_container.h, строка 262 · function

```
absl::container_internal::btree_set_container::btree_set_container()
```

AST · строки 262–262

```
262 Пустое тело функции.
```

<a id="sym-2028554"></a>

## absl::container_internal::btree_set_container::btree_set_container

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree_container.h, строка 266 · function

```
absl::container_internal::btree_set_container::btree_set_container(InputIterator b,InputIterator e,const key_compare & comp=key_compare (),const allocator_type & alloc=allocator_type ())
```

AST · строки 266–271

```
269 Инициализирует — : super_type(comp, alloc)
270 Вызывает insert(b, e)
```

<a id="sym-2028555"></a>

## absl::container_internal::btree_set_container::btree_set_container

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree_container.h, строка 273 · function

```
absl::container_internal::btree_set_container::btree_set_container(InputIterator b,InputIterator e,const allocator_type & alloc)
```

AST · строки 273–275

```
275 Инициализирует — : btree_set_container(b, e, key_compare(), alloc)
275 Пустое тело функции.
```

<a id="sym-2028556"></a>

## absl::container_internal::btree_set_container::btree_set_container

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree_container.h, строка 278 · function

```
absl::container_internal::btree_set_container::btree_set_container(std::initializer_list<init_type> init,const key_compare & comp=key_compare (),const allocator_type & alloc=allocator_type ())
```

AST · строки 278–281

```
281 Инициализирует — : btree_set_container(init.begin(), init.end(), comp, alloc)
281 Пустое тело функции.
```

<a id="sym-2028557"></a>

## absl::container_internal::btree_set_container::btree_set_container

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree_container.h, строка 282 · function

```
absl::container_internal::btree_set_container::btree_set_container(std::initializer_list<init_type> init,const allocator_type & alloc)
```

AST · строки 282–284

```
284 Инициализирует — : btree_set_container(init.begin(), init.end(), alloc)
284 Пустое тело функции.
```

<a id="sym-2028558"></a>

## absl::container_internal::btree_set_container::insert

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree_container.h, строка 287 · function

```
std::pair<iterator,bool> absl::container_internal::btree_set_container::insert(const value_type & v)
```

AST · строки 287–289

```
288 Возвращает this->tree_.insert_unique(params_type::key(v), v)
```

<a id="sym-2028559"></a>

## absl::container_internal::btree_set_container::insert

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree_container.h, строка 290 · function

```
std::pair<iterator,bool> absl::container_internal::btree_set_container::insert(value_type && v)
```

AST · строки 290–292

```
291 Возвращает this->tree_.insert_unique(params_type::key(v), std::move(v))
```

<a id="sym-2028560"></a>

## absl::container_internal::btree_set_container::emplace

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree_container.h, строка 294 · function

```
std::pair<iterator,bool> absl::container_internal::btree_set_container::emplace(Args &&...args)
```

AST · строки 294–300

```
296 Объявляет — auto node = CommonAccess::Construct<node_type>(this->get_allocator(), std::forward<Args>(args)...);
298 Объявляет — auto *slot = CommonAccess::GetSlot(node);
299 Возвращает this->tree_.insert_unique(params_type::key(slot), slot)
```

<a id="sym-2028561"></a>

## absl::container_internal::btree_set_container::insert

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree_container.h, строка 301 · function

```
iterator absl::container_internal::btree_set_container::insert(const_iterator hint,const value_type & v)
```

AST · строки 301–305

```
302 Возвращает this->tree_ .insert_hint_unique(iterator(hint), params_type::key(v), v) .first
```

<a id="sym-2028562"></a>

## absl::container_internal::btree_set_container::insert

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree_container.h, строка 306 · function

```
iterator absl::container_internal::btree_set_container::insert(const_iterator hint,value_type && v)
```

AST · строки 306–310

```
307 Возвращает this->tree_ .insert_hint_unique(iterator(hint), params_type::key(v), std::move(v)) .first
```

<a id="sym-2028563"></a>

## absl::container_internal::btree_set_container::emplace_hint

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree_container.h, строка 312 · function

```
iterator absl::container_internal::btree_set_container::emplace_hint(const_iterator hint,Args &&...args)
```

AST · строки 312–320

```
314 Объявляет — auto node = CommonAccess::Construct<node_type>(this->get_allocator(), std::forward<Args>(args)...);
316 Объявляет — auto *slot = CommonAccess::GetSlot(node);
317 Возвращает this->tree_ .insert_hint_unique(iterator(hint), params_type::key(slot), slot) .first
```

<a id="sym-2028564"></a>

## absl::container_internal::btree_set_container::insert

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree_container.h, строка 322 · function

```
void absl::container_internal::btree_set_container::insert(InputIterator b,InputIterator e)
```

Передаёт управление this->tree_.insert_iterator_unique с аргументами b, e, 0. Сам вызов записан как отдельная инструкция.

AST · строки 322–324

```
323 Вызывает this->tree_.insert_iterator_unique(b, e, 0)
```

<a id="sym-2028565"></a>

## absl::container_internal::btree_set_container::insert

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree_container.h, строка 325 · function

```
void absl::container_internal::btree_set_container::insert(std::initializer_list<init_type> init)
```

AST · строки 325–327

```
326 Вызывает this->tree_.insert_iterator_unique(init.begin(), init.end(), 0)
```

<a id="sym-2028566"></a>

## absl::container_internal::btree_set_container::insert

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree_container.h, строка 328 · function

```
insert_return_type absl::container_internal::btree_set_container::insert(node_type && node)
```

AST · строки 328–339

```
329 Если (!node)
329   Возвращает {this->end(), false, node_type()}
330 Объявляет — std::pair<iterator, bool> res = this->tree_.insert_unique(params_type::key(CommonAccess::GetSlot(node)), CommonAccess::GetSlot(node));
333 Если (res.second)
334   Вызывает CommonAccess::Destroy(&node)
335   Возвращает {res.first, true, node_type()}
336 Иначе
337   Возвращает {res.first, false, std::move(node)}
```

<a id="sym-2028567"></a>

## absl::container_internal::btree_set_container::insert

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree_container.h, строка 340 · function

```
iterator absl::container_internal::btree_set_container::insert(const_iterator hint,node_type && node)
```

AST · строки 340–347

```
341 Если (!node)
341   Возвращает this->end()
342 Объявляет — std::pair<iterator, bool> res = this->tree_.insert_hint_unique( iterator(hint), params_type::key(CommonAccess::GetSlot(node)), CommonAccess::GetSlot(node));
345 Если (res.second)
345   Вызывает CommonAccess::Destroy(&node)
346 Возвращает res.first
```

<a id="sym-2028568"></a>

## absl::container_internal::btree_set_container::extract

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree_container.h, строка 351 · function

```
node_type absl::container_internal::btree_set_container::extract(const key_arg<K> & key)
```

AST · строки 351–356

```
352 Объявляет — const std::pair<iterator, bool> lower_and_equal = this->tree_.lower_bound_equal(key);
354 Возвращает lower_and_equal.second ? extract(lower_and_equal.first) : node_type()
```

<a id="sym-2028569"></a>

## absl::container_internal::btree_set_container::merge

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree_container.h, строка 371 · function

```
void absl::container_internal::btree_set_container::merge(btree_container<T> & src)
```

AST · строки 371–379

```
372 Цикл — for (auto src_it = src.begin(); src_it != src.end();)
373   Если (insert(std::move(params_type::element(src_it.slot()))).second)
374     Записывает в src_it значение src.erase(src_it)
375   Иначе
376     Операция — ++src_it
```

<a id="sym-2028570"></a>

## absl::container_internal::btree_set_container::merge

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree_container.h, строка 390 · function

```
void absl::container_internal::btree_set_container::merge(btree_container<T> && src)
```

Передаёт управление merge с аргументами src. Сам вызов записан как отдельная инструкция.

AST · строки 390–392

```
391 Вызывает merge(src)
```

<a id="sym-2028571"></a>

## absl::container_internal::btree_map_container::btree_map_container

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree_container.h, строка 417 · function

```
absl::container_internal::btree_map_container::btree_map_container()
```

AST · строки 417–417

```
417 Пустое тело функции.
```

<a id="sym-2028572"></a>

## absl::container_internal::btree_map_container::insert_or_assign

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree_container.h, строка 423 · function

```
std::pair<iterator,bool> absl::container_internal::btree_map_container::insert_or_assign(const key_arg<K> & k,const M & obj)
```

Возвращает результат insert_or_assign_impl с аргументами k, obj. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 423–426

```
425 Возвращает insert_or_assign_impl(k, obj)
```

<a id="sym-2028573"></a>

## absl::container_internal::btree_map_container::insert_or_assign

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree_container.h, строка 428 · function

```
std::pair<iterator,bool> absl::container_internal::btree_map_container::insert_or_assign(key_arg<K> && k,const M & obj)
```

AST · строки 428–430

```
429 Возвращает insert_or_assign_impl(std::forward<K>(k), obj)
```

<a id="sym-2028574"></a>

## absl::container_internal::btree_map_container::insert_or_assign

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree_container.h, строка 432 · function

```
std::pair<iterator,bool> absl::container_internal::btree_map_container::insert_or_assign(const key_arg<K> & k,M && obj)
```

AST · строки 432–434

```
433 Возвращает insert_or_assign_impl(k, std::forward<M>(obj))
```

<a id="sym-2028575"></a>

## absl::container_internal::btree_map_container::insert_or_assign

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree_container.h, строка 436 · function

```
std::pair<iterator,bool> absl::container_internal::btree_map_container::insert_or_assign(key_arg<K> && k,M && obj)
```

AST · строки 436–438

```
437 Возвращает insert_or_assign_impl(std::forward<K>(k), std::forward<M>(obj))
```

<a id="sym-2028576"></a>

## absl::container_internal::btree_map_container::insert_or_assign

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree_container.h, строка 440 · function

```
iterator absl::container_internal::btree_map_container::insert_or_assign(const_iterator hint,const key_arg<K> & k,const M & obj)
```

Возвращает результат insert_or_assign_hint_impl с аргументами hint, k, obj. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 440–443

```
442 Возвращает insert_or_assign_hint_impl(hint, k, obj)
```

<a id="sym-2028577"></a>

## absl::container_internal::btree_map_container::insert_or_assign

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree_container.h, строка 445 · function

```
iterator absl::container_internal::btree_map_container::insert_or_assign(const_iterator hint,key_arg<K> && k,const M & obj)
```

AST · строки 445–447

```
446 Возвращает insert_or_assign_hint_impl(hint, std::forward<K>(k), obj)
```

<a id="sym-2028578"></a>

## absl::container_internal::btree_map_container::insert_or_assign

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree_container.h, строка 449 · function

```
iterator absl::container_internal::btree_map_container::insert_or_assign(const_iterator hint,const key_arg<K> & k,M && obj)
```

AST · строки 449–451

```
450 Возвращает insert_or_assign_hint_impl(hint, k, std::forward<M>(obj))
```

<a id="sym-2028579"></a>

## absl::container_internal::btree_map_container::insert_or_assign

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree_container.h, строка 453 · function

```
iterator absl::container_internal::btree_map_container::insert_or_assign(const_iterator hint,key_arg<K> && k,M && obj)
```

AST · строки 453–456

```
454 Возвращает insert_or_assign_hint_impl(hint, std::forward<K>(k), std::forward<M>(obj))
```

<a id="sym-2028580"></a>

## absl::container_internal::btree_map_container::try_emplace

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree_container.h, строка 461 · function

```
std::pair<iterator,bool> absl::container_internal::btree_map_container::try_emplace(const key_arg<K> & k,Args &&...args)
```

AST · строки 461–463

```
462 Возвращает try_emplace_impl(k, std::forward<Args>(args)...)
```

<a id="sym-2028581"></a>

## absl::container_internal::btree_map_container::try_emplace

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree_container.h, строка 467 · function

```
std::pair<iterator,bool> absl::container_internal::btree_map_container::try_emplace(key_arg<K> && k,Args &&...args)
```

AST · строки 467–469

```
468 Возвращает try_emplace_impl(std::forward<K>(k), std::forward<Args>(args)...)
```

<a id="sym-2028582"></a>

## absl::container_internal::btree_map_container::try_emplace

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree_container.h, строка 471 · function

```
iterator absl::container_internal::btree_map_container::try_emplace(const_iterator hint,const key_arg<K> & k,Args &&...args)
```

AST · строки 471–474

```
473 Возвращает try_emplace_hint_impl(hint, k, std::forward<Args>(args)...)
```

<a id="sym-2028583"></a>

## absl::container_internal::btree_map_container::try_emplace

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree_container.h, строка 476 · function

```
iterator absl::container_internal::btree_map_container::try_emplace(const_iterator hint,key_arg<K> && k,Args &&...args)
```

AST · строки 476–479

```
477 Возвращает try_emplace_hint_impl(hint, std::forward<K>(k), std::forward<Args>(args)...)
```

<a id="sym-2028584"></a>

## absl::container_internal::btree_map_container::operator []

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree_container.h, строка 482 · function

```
mapped_type & absl::container_internal::btree_map_container::operator [](const key_arg<K> & k)
```

Границы Ctags · строки 482–484

```
483 Возвращает try_emplace(k).first->second
```

<a id="sym-2028585"></a>

## absl::container_internal::btree_map_container::operator []

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree_container.h, строка 486 · function

```
mapped_type & absl::container_internal::btree_map_container::operator [](key_arg<K> && k)
```

Границы Ctags · строки 486–488

```
487 Возвращает try_emplace(std::forward<K>(k)).first->second
```

<a id="sym-2028586"></a>

## absl::container_internal::btree_map_container::at

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree_container.h, строка 491 · function

```
mapped_type & absl::container_internal::btree_map_container::at(const key_arg<K> & key)
```

Границы Ctags · строки 491–496

```
492 Объявляет — auto it = this->find(key);
493 Если (it == this->end())
494   Вызывает base_internal::ThrowStdOutOfRange("absl::btree_map::at")
495 Возвращает it->second
```

<a id="sym-2028587"></a>

## absl::container_internal::btree_map_container::at

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree_container.h, строка 498 · function

```
const mapped_type & absl::container_internal::btree_map_container::at(const key_arg<K> & key) const
```

Границы Ctags · строки 498–503

```
499 Объявляет — auto it = this->find(key);
500 Если (it == this->end())
501   Вызывает base_internal::ThrowStdOutOfRange("absl::btree_map::at")
502 Возвращает it->second
```

<a id="sym-2028588"></a>

## absl::container_internal::btree_map_container::insert_or_assign_impl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree_container.h, строка 510 · function

```
std::pair<iterator,bool> absl::container_internal::btree_map_container::insert_or_assign_impl(K && k,M && obj)
```

AST · строки 510–515

```
511 Объявляет — const std::pair<iterator, bool> ret = this->tree_.insert_unique(k, std::forward<K>(k), std::forward<M>(obj));
513 Если (!ret.second)
513   Записывает в ret.first->second значение std::forward<M>(obj)
514 Возвращает ret
```

<a id="sym-2028589"></a>

## absl::container_internal::btree_map_container::insert_or_assign_hint_impl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree_container.h, строка 517 · function

```
iterator absl::container_internal::btree_map_container::insert_or_assign_hint_impl(const_iterator hint,K && k,M && obj)
```

AST · строки 517–522

```
518 Объявляет — const std::pair<iterator, bool> ret = this->tree_.insert_hint_unique( iterator(hint), k, std::forward<K>(k), std::forward<M>(obj));
520 Если (!ret.second)
520   Записывает в ret.first->second значение std::forward<M>(obj)
521 Возвращает ret.first
```

<a id="sym-2028590"></a>

## absl::container_internal::btree_map_container::try_emplace_impl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree_container.h, строка 525 · function

```
std::pair<iterator,bool> absl::container_internal::btree_map_container::try_emplace_impl(K && k,Args &&...args)
```

AST · строки 525–529

```
526 Возвращает this->tree_.insert_unique( k, std::piecewise_construct, std::forward_as_tuple(std::forward<K>(k)), std::forward_as_tuple(std::forward<Args>(args)...))
```

<a id="sym-2028591"></a>

## absl::container_internal::btree_map_container::try_emplace_hint_impl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree_container.h, строка 531 · function

```
iterator absl::container_internal::btree_map_container::try_emplace_hint_impl(const_iterator hint,K && k,Args &&...args)
```

AST · строки 531–537

```
532 Возвращает this->tree_ .insert_hint_unique(iterator(hint), k, std::piecewise_construct, std::forward_as_tuple(std::forward<K>(k)), std::forward_as_tuple(std::forward<Args>(args)...)) .first
```

<a id="sym-2028592"></a>

## absl::container_internal::btree_multiset_container::btree_multiset_container

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree_container.h, строка 564 · function

```
absl::container_internal::btree_multiset_container::btree_multiset_container()
```

AST · строки 564–564

```
564 Пустое тело функции.
```

<a id="sym-2028593"></a>

## absl::container_internal::btree_multiset_container::btree_multiset_container

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree_container.h, строка 568 · function

```
absl::container_internal::btree_multiset_container::btree_multiset_container(InputIterator b,InputIterator e,const key_compare & comp=key_compare (),const allocator_type & alloc=allocator_type ())
```

AST · строки 568–573

```
571 Инициализирует — : super_type(comp, alloc)
572 Вызывает insert(b, e)
```

<a id="sym-2028594"></a>

## absl::container_internal::btree_multiset_container::btree_multiset_container

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree_container.h, строка 575 · function

```
absl::container_internal::btree_multiset_container::btree_multiset_container(InputIterator b,InputIterator e,const allocator_type & alloc)
```

AST · строки 575–577

```
577 Инициализирует — : btree_multiset_container(b, e, key_compare(), alloc)
577 Пустое тело функции.
```

<a id="sym-2028595"></a>

## absl::container_internal::btree_multiset_container::btree_multiset_container

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree_container.h, строка 580 · function

```
absl::container_internal::btree_multiset_container::btree_multiset_container(std::initializer_list<init_type> init,const key_compare & comp=key_compare (),const allocator_type & alloc=allocator_type ())
```

AST · строки 580–583

```
583 Инициализирует — : btree_multiset_container(init.begin(), init.end(), comp, alloc)
583 Пустое тело функции.
```

<a id="sym-2028596"></a>

## absl::container_internal::btree_multiset_container::btree_multiset_container

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree_container.h, строка 584 · function

```
absl::container_internal::btree_multiset_container::btree_multiset_container(std::initializer_list<init_type> init,const allocator_type & alloc)
```

AST · строки 584–586

```
586 Инициализирует — : btree_multiset_container(init.begin(), init.end(), alloc)
586 Пустое тело функции.
```

<a id="sym-2028597"></a>

## absl::container_internal::btree_multiset_container::insert

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree_container.h, строка 589 · function

```
iterator absl::container_internal::btree_multiset_container::insert(const value_type & v)
```

Возвращает результат this->tree_.insert_multi с аргументами v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 589–589

```
589 Возвращает this->tree_.insert_multi(v)
```

<a id="sym-2028598"></a>

## absl::container_internal::btree_multiset_container::insert

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree_container.h, строка 590 · function

```
iterator absl::container_internal::btree_multiset_container::insert(value_type && v)
```

AST · строки 590–592

```
591 Возвращает this->tree_.insert_multi(std::move(v))
```

<a id="sym-2028599"></a>

## absl::container_internal::btree_multiset_container::insert

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree_container.h, строка 593 · function

```
iterator absl::container_internal::btree_multiset_container::insert(const_iterator hint,const value_type & v)
```

AST · строки 593–595

```
594 Возвращает this->tree_.insert_hint_multi(iterator(hint), v)
```

<a id="sym-2028600"></a>

## absl::container_internal::btree_multiset_container::insert

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree_container.h, строка 596 · function

```
iterator absl::container_internal::btree_multiset_container::insert(const_iterator hint,value_type && v)
```

AST · строки 596–598

```
597 Возвращает this->tree_.insert_hint_multi(iterator(hint), std::move(v))
```

<a id="sym-2028601"></a>

## absl::container_internal::btree_multiset_container::insert

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree_container.h, строка 600 · function

```
void absl::container_internal::btree_multiset_container::insert(InputIterator b,InputIterator e)
```

Передаёт управление this->tree_.insert_iterator_multi с аргументами b, e. Сам вызов записан как отдельная инструкция.

AST · строки 600–602

```
601 Вызывает this->tree_.insert_iterator_multi(b, e)
```

<a id="sym-2028602"></a>

## absl::container_internal::btree_multiset_container::insert

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree_container.h, строка 603 · function

```
void absl::container_internal::btree_multiset_container::insert(std::initializer_list<init_type> init)
```

AST · строки 603–605

```
604 Вызывает this->tree_.insert_iterator_multi(init.begin(), init.end())
```

<a id="sym-2028603"></a>

## absl::container_internal::btree_multiset_container::emplace

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree_container.h, строка 607 · function

```
iterator absl::container_internal::btree_multiset_container::emplace(Args &&...args)
```

AST · строки 607–612

```
609 Объявляет — auto node = CommonAccess::Construct<node_type>(this->get_allocator(), std::forward<Args>(args)...);
611 Возвращает this->tree_.insert_multi(CommonAccess::GetSlot(node))
```

<a id="sym-2028604"></a>

## absl::container_internal::btree_multiset_container::emplace_hint

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree_container.h, строка 614 · function

```
iterator absl::container_internal::btree_multiset_container::emplace_hint(const_iterator hint,Args &&...args)
```

AST · строки 614–620

```
616 Объявляет — auto node = CommonAccess::Construct<node_type>(this->get_allocator(), std::forward<Args>(args)...);
618 Возвращает this->tree_.insert_hint_multi(iterator(hint), CommonAccess::GetSlot(node))
```

<a id="sym-2028605"></a>

## absl::container_internal::btree_multiset_container::insert

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree_container.h, строка 621 · function

```
iterator absl::container_internal::btree_multiset_container::insert(node_type && node)
```

AST · строки 621–628

```
622 Если (!node)
622   Возвращает this->end()
623 Объявляет — iterator res = this->tree_.insert_multi(params_type::key(CommonAccess::GetSlot(node)), CommonAccess::GetSlot(node));
626 Вызывает CommonAccess::Destroy(&node)
627 Возвращает res
```

<a id="sym-2028606"></a>

## absl::container_internal::btree_multiset_container::insert

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree_container.h, строка 629 · function

```
iterator absl::container_internal::btree_multiset_container::insert(const_iterator hint,node_type && node)
```

AST · строки 629–636

```
630 Если (!node)
630   Возвращает this->end()
631 Объявляет — iterator res = this->tree_.insert_hint_multi( iterator(hint), std::move(params_type::element(CommonAccess::GetSlot(node))));
634 Вызывает CommonAccess::Destroy(&node)
635 Возвращает res
```

<a id="sym-2028607"></a>

## absl::container_internal::btree_multiset_container::extract

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree_container.h, строка 640 · function

```
node_type absl::container_internal::btree_multiset_container::extract(const key_arg<K> & key)
```

AST · строки 640–645

```
641 Объявляет — const std::pair<iterator, bool> lower_and_equal = this->tree_.lower_bound_equal(key);
643 Возвращает lower_and_equal.second ? extract(lower_and_equal.first) : node_type()
```

<a id="sym-2028608"></a>

## absl::container_internal::btree_multiset_container::merge

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree_container.h, строка 659 · function

```
void absl::container_internal::btree_multiset_container::merge(btree_container<T> & src)
```

AST · строки 659–664

```
660 Цикл — for (auto src_it = src.begin(), end = src.end(); src_it != end; ++src_it)
661   Вызывает insert(std::move(params_type::element(src_it.slot())))
663 Вызывает src.clear()
```

<a id="sym-2028609"></a>

## absl::container_internal::btree_multiset_container::merge

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree_container.h, строка 675 · function

```
void absl::container_internal::btree_multiset_container::merge(btree_container<T> && src)
```

Передаёт управление merge с аргументами src. Сам вызов записан как отдельная инструкция.

AST · строки 675–677

```
676 Вызывает merge(src)
```

<a id="sym-2028610"></a>

## absl::container_internal::btree_multimap_container::btree_multimap_container

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/btree_container.h, строка 692 · function

```
absl::container_internal::btree_multimap_container::btree_multimap_container()
```

AST · строки 692–692

```
692 Пустое тело функции.
```

<a id="sym-2028611"></a>

## absl::container_internal::node_handle_base::node_handle_base

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/common.h, строка 59 · prototype

```
absl::container_internal::node_handle_base::node_handle_base()
```

Явное объявление · строки 59–59

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2028612"></a>

## absl::container_internal::node_handle_base::node_handle_base

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/common.h, строка 60 · function

```
absl::container_internal::node_handle_base::node_handle_base(node_handle_base && other)
```

AST · строки 60–62

```
61 Записывает в *this значение std::move(other)
```

<a id="sym-2028613"></a>

## absl::container_internal::node_handle_base::~node_handle_base

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/common.h, строка 63 · function

```
absl::container_internal::node_handle_base::~node_handle_base()
```

Передаёт управление destroy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 63–63

```
63 Вызывает destroy()
```

<a id="sym-2028614"></a>

## absl::container_internal::node_handle_base::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/common.h, строка 64 · function

```
node_handle_base & absl::container_internal::node_handle_base::operator =(node_handle_base && other)
```

Границы Ctags · строки 64–72

```
65 Вызывает destroy()
66 Если (!other.empty())
67   Записывает в alloc_ значение other.alloc_
68   Вызывает PolicyTraits::transfer(alloc(), slot(), other.slot())
69   Вызывает other.reset()
71 Возвращает *this
```

<a id="sym-2028615"></a>

## absl::container_internal::node_handle_base::empty

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/common.h, строка 74 · function

```
bool absl::container_internal::node_handle_base::empty() const
```

Возвращает результат применения оператора ! к alloc_.

AST · строки 74–74

```
74 Возвращает !alloc_
```

<a id="sym-2028616"></a>

## absl::container_internal::node_handle_base::operator bool

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/common.h, строка 75 · function

```
absl::container_internal::node_handle_base::operator bool() const
```

Границы Ctags · строки 75–75

```
75 Возвращает !empty()
```

<a id="sym-2028617"></a>

## absl::container_internal::node_handle_base::get_allocator

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/common.h, строка 76 · function

```
allocator_type absl::container_internal::node_handle_base::get_allocator() const
```

AST · строки 76–76

```
76 Возвращает *alloc_
```

<a id="sym-2028618"></a>

## absl::container_internal::node_handle_base::node_handle_base

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/common.h, строка 82 · function

```
absl::container_internal::node_handle_base::node_handle_base(transfer_tag_t,const allocator_type & a,slot_type * s)
```

AST · строки 82–85

```
83 Инициализирует — : alloc_(a)
84 Вызывает PolicyTraits::transfer(alloc(), slot(), s)
```

<a id="sym-2028619"></a>

## absl::container_internal::node_handle_base::node_handle_base

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/common.h, строка 89 · function

```
absl::container_internal::node_handle_base::node_handle_base(construct_tag_t,const allocator_type & a,Args &&...args)
```

AST · строки 89–92

```
90 Инициализирует — : alloc_(a)
91 Вызывает PolicyTraits::construct(alloc(), slot(), std::forward<Args>(args)...)
```

<a id="sym-2028620"></a>

## absl::container_internal::node_handle_base::destroy

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/common.h, строка 94 · function

```
void absl::container_internal::node_handle_base::destroy()
```

AST · строки 94–99

```
95 Если (!empty())
96   Вызывает PolicyTraits::destroy(alloc(), slot())
97   Вызывает reset()
```

<a id="sym-2028621"></a>

## absl::container_internal::node_handle_base::reset

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/common.h, строка 101 · function

```
void absl::container_internal::node_handle_base::reset()
```

AST · строки 101–104

```
102 Вызывает assert(alloc_.has_value())
103 Записывает в alloc_ значение absl::nullopt
```

<a id="sym-2028622"></a>

## absl::container_internal::node_handle_base::slot

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/common.h, строка 106 · function

```
slot_type * absl::container_internal::node_handle_base::slot() const
```

AST · строки 106–109

```
107 Вызывает assert(!empty())
108 Возвращает reinterpret_cast<slot_type*>(std::addressof(slot_space_))
```

<a id="sym-2028623"></a>

## absl::container_internal::node_handle_base::alloc

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/common.h, строка 110 · function

```
allocator_type * absl::container_internal::node_handle_base::alloc()
```

Возвращает результат std::addressof с аргументами *alloc_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 110–110

```
110 Возвращает std::addressof(*alloc_)
```

<a id="sym-2028624"></a>

## absl::container_internal::node_handle::node_handle

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/common.h, строка 126 · function

```
absl::container_internal::node_handle::node_handle()
```

AST · строки 126–126

```
126 Пустое тело функции.
```

<a id="sym-2028625"></a>

## absl::container_internal::node_handle::value

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/common.h, строка 128 · function

```
value_type & absl::container_internal::node_handle::value() const
```

Границы Ctags · строки 128–128

```
128 Возвращает PolicyTraits::element(this->slot())
```

<a id="sym-2028626"></a>

## absl::container_internal::node_handle::node_handle

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/common.h, строка 148 · function

```
absl::container_internal::node_handle::node_handle()
```

AST · строки 148–148

```
148 Пустое тело функции.
```

<a id="sym-2028627"></a>

## absl::container_internal::node_handle::key

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/common.h, строка 152 · function

```
decltype(PolicyTraits::mutable_key (std::declval<slot_type * > ())) absl::container_internal::node_handle::key() const
```

AST · строки 152–155

```
154 Возвращает PolicyTraits::mutable_key(this->slot())
```

<a id="sym-2028628"></a>

## absl::container_internal::node_handle::mapped

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/common.h, строка 157 · function

```
mapped_type & absl::container_internal::node_handle::mapped() const
```

Границы Ctags · строки 157–159

```
158 Возвращает PolicyTraits::value(&PolicyTraits::element(this->slot()))
```

<a id="sym-2028629"></a>

## absl::container_internal::CommonAccess::GetSlot

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/common.h, строка 170 · function

```
decltype(node.slot ()) absl::container_internal::CommonAccess::GetSlot(const Node & node)
```

Возвращает результат node.slot без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 170–172

```
171 Возвращает node.slot()
```

<a id="sym-2028630"></a>

## absl::container_internal::CommonAccess::Destroy

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/common.h, строка 175 · function

```
void absl::container_internal::CommonAccess::Destroy(Node * node)
```

Передаёт управление node->destroy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 175–177

```
176 Вызывает node->destroy()
```

<a id="sym-2028631"></a>

## absl::container_internal::CommonAccess::Reset

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/common.h, строка 180 · function

```
void absl::container_internal::CommonAccess::Reset(Node * node)
```

Передаёт управление node->reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 180–182

```
181 Вызывает node->reset()
```

<a id="sym-2028632"></a>

## absl::container_internal::CommonAccess::Transfer

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/common.h, строка 185 · function

```
T absl::container_internal::CommonAccess::Transfer(Args &&...args)
```

AST с фрагментами · строки 185–187

```
186 Возвращает T(typename T::transfer_tag_t{}, std::forward<Args>(args)...)
```

<a id="sym-2028633"></a>

## absl::container_internal::CommonAccess::Construct

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/common.h, строка 190 · function

```
T absl::container_internal::CommonAccess::Construct(Args &&...args)
```

AST с фрагментами · строки 190–192

```
191 Возвращает T(typename T::construct_tag_t{}, std::forward<Args>(args)...)
```

<a id="sym-2028634"></a>

## absl::container_internal::common_policy_traits::construct

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/common_policy_traits.h, строка 42 · function

```
void absl::container_internal::common_policy_traits::construct(Alloc * alloc,slot_type * slot,Args &&...args)
```

AST · строки 42–44

```
43 Вызывает Policy::construct(alloc, slot, std::forward<Args>(args)...)
```

<a id="sym-2028635"></a>

## absl::container_internal::common_policy_traits::destroy

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/common_policy_traits.h, строка 49 · function

```
void absl::container_internal::common_policy_traits::destroy(Alloc * alloc,slot_type * slot)
```

Передаёт управление Policy::destroy с аргументами alloc, slot. Сам вызов записан как отдельная инструкция.

AST · строки 49–51

```
50 Вызывает Policy::destroy(alloc, slot)
```

<a id="sym-2028636"></a>

## absl::container_internal::common_policy_traits::transfer

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/common_policy_traits.h, строка 65 · function

```
void absl::container_internal::common_policy_traits::transfer(Alloc * alloc,slot_type * new_slot,slot_type * old_slot)
```

Передаёт управление transfer_impl с аргументами alloc, new_slot, old_slot, 0. Сам вызов записан как отдельная инструкция.

AST · строки 65–67

```
66 Вызывает transfer_impl(alloc, new_slot, old_slot, 0)
```

<a id="sym-2028637"></a>

## absl::container_internal::common_policy_traits::element

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/common_policy_traits.h, строка 74 · function

```
decltype(P::element (slot)) absl::container_internal::common_policy_traits::element(absl::remove_const_t<slot_type> * slot)
```

Возвращает результат P::element с аргументами slot. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–77

```
76 Возвращает P::element(slot)
```

<a id="sym-2028638"></a>

## absl::container_internal::common_policy_traits::element

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/common_policy_traits.h, строка 79 · function

```
decltype(P::element (slot)) absl::container_internal::common_policy_traits::element(const slot_type * slot)
```

Возвращает результат P::element с аргументами slot. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–81

```
80 Возвращает P::element(slot)
```

<a id="sym-2028639"></a>

## absl::container_internal::common_policy_traits::transfer_impl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/common_policy_traits.h, строка 86 · function

```
decltype((void)P::transfer (alloc,new_slot,old_slot)) absl::container_internal::common_policy_traits::transfer_impl(Alloc * alloc,slot_type * new_slot,slot_type * old_slot,int)
```

Передаёт управление P::transfer с аргументами alloc, new_slot, old_slot. Сам вызов записан как отдельная инструкция.

AST · строки 86–90

```
89 Вызывает P::transfer(alloc, new_slot, old_slot)
```

<a id="sym-2028640"></a>

## absl::container_internal::common_policy_traits::transfer_impl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/common_policy_traits.h, строка 92 · function

```
void absl::container_internal::common_policy_traits::transfer_impl(Alloc * alloc,slot_type * new_slot,slot_type * old_slot,char)
```

AST · строки 92–108

```
94 Ветка препроцессора — #if defined(__cpp_lib_launder) && __cpp_lib_launder >= 201606
95   Если (absl::is_trivially_relocatable<value_type>())
97     Вызывает std::memcpy(static_cast<void*>( std::launder(const_cast<std::remove_const_t<value_type>*>( &element(new_slot)))), static_cast<const void*>(&element(old_slot)), sizeof(value_type))
102     Завершает вызов без значения
106 Вызывает construct(alloc, new_slot, std::move(element(old_slot)))
107 Вызывает destroy(alloc, old_slot)
```

<a id="sym-2028641"></a>

## absl::container_internal::internal_compressed_tuple::IsFinal

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/compressed_tuple.h, строка 72 · function

```
bool absl::container_internal::internal_compressed_tuple::IsFinal()
```

AST · строки 72–78

```
73 Ветка препроцессора — #if defined(__clang__) || defined(__GNUC__)
74   Возвращает __is_final(T)
75   Ветка препроцессора — #else
76     Возвращает false
```

<a id="sym-2028642"></a>

## absl::container_internal::internal_compressed_tuple::ShouldUseBase

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/compressed_tuple.h, строка 88 · function

```
bool absl::container_internal::internal_compressed_tuple::ShouldUseBase()
```

AST · строки 88–91

```
89 Возвращает std::is_class<T>::value && std::is_empty<T>::value && !IsFinal<T>() && !std::is_base_of<uses_inheritance, T>::value
```

<a id="sym-2028643"></a>

## absl::container_internal::internal_compressed_tuple::Storage::Storage

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/compressed_tuple.h, строка 105 · prototype

```
absl::container_internal::internal_compressed_tuple::Storage::Storage()
```

Явное объявление · строки 105–105

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2028644"></a>

## absl::container_internal::internal_compressed_tuple::Storage::Storage

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/compressed_tuple.h, строка 107 · function

```
absl::container_internal::internal_compressed_tuple::Storage::Storage(absl::in_place_t,V && v)
```

AST · строки 107–108

```
108 Инициализирует — : value(absl::forward<V>(v))
108 Пустое тело функции.
```

<a id="sym-2028645"></a>

## absl::container_internal::internal_compressed_tuple::Storage::get

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/compressed_tuple.h, строка 109 · function

```
const T & absl::container_internal::internal_compressed_tuple::Storage::get() const
```

Границы Ctags · строки 109–109

```
109 Возвращает value
```

<a id="sym-2028646"></a>

## absl::container_internal::internal_compressed_tuple::Storage::get

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/compressed_tuple.h, строка 110 · function

```
T & absl::container_internal::internal_compressed_tuple::Storage::get()
```

Границы Ctags · строки 110–110

```
110 Возвращает value
```

<a id="sym-2028647"></a>

## absl::container_internal::internal_compressed_tuple::Storage::get

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/compressed_tuple.h, строка 111 · function

```
const T && absl::container_internal::internal_compressed_tuple::Storage::get() const
```

Границы Ctags · строки 111–111

```
111 Возвращает absl::move(*this).value
```

<a id="sym-2028648"></a>

## absl::container_internal::internal_compressed_tuple::Storage::get

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/compressed_tuple.h, строка 112 · function

```
T && absl::container_internal::internal_compressed_tuple::Storage::get()
```

Границы Ctags · строки 112–112

```
112 Возвращает std::move(*this).value
```

<a id="sym-2028649"></a>

## absl::container_internal::internal_compressed_tuple::Storage::Storage

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/compressed_tuple.h, строка 117 · prototype

```
absl::container_internal::internal_compressed_tuple::Storage::Storage()
```

Явное объявление · строки 117–117

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2028650"></a>

## absl::container_internal::internal_compressed_tuple::Storage::Storage

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/compressed_tuple.h, строка 120 · function

```
absl::container_internal::internal_compressed_tuple::Storage::Storage(absl::in_place_t,V && v)
```

AST · строки 120–121

```
121 Инициализирует — : T(absl::forward<V>(v))
121 Пустое тело функции.
```

<a id="sym-2028651"></a>

## absl::container_internal::internal_compressed_tuple::Storage::get

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/compressed_tuple.h, строка 123 · function

```
const T & absl::container_internal::internal_compressed_tuple::Storage::get() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 123–123

```
123 Возвращает *this
```

<a id="sym-2028652"></a>

## absl::container_internal::internal_compressed_tuple::Storage::get

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/compressed_tuple.h, строка 124 · function

```
T & absl::container_internal::internal_compressed_tuple::Storage::get()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 124–124

```
124 Возвращает *this
```

<a id="sym-2028653"></a>

## absl::container_internal::internal_compressed_tuple::Storage::get

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/compressed_tuple.h, строка 125 · function

```
const T && absl::container_internal::internal_compressed_tuple::Storage::get() const
```

Возвращает результат absl::move с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 125–125

```
125 Возвращает absl::move(*this)
```

<a id="sym-2028654"></a>

## absl::container_internal::internal_compressed_tuple::Storage::get

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/compressed_tuple.h, строка 126 · function

```
T && absl::container_internal::internal_compressed_tuple::Storage::get()
```

Возвращает результат std::move с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 126–126

```
126 Возвращает std::move(*this)
```

<a id="sym-2028655"></a>

## absl::container_internal::internal_compressed_tuple::CompressedTupleImpl::CompressedTupleImpl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/compressed_tuple.h, строка 141 · prototype

```
absl::container_internal::internal_compressed_tuple::CompressedTupleImpl::CompressedTupleImpl()
```

Явное объявление · строки 141–141

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2028656"></a>

## absl::container_internal::internal_compressed_tuple::CompressedTupleImpl::CompressedTupleImpl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/compressed_tuple.h, строка 143 · function

```
absl::container_internal::internal_compressed_tuple::CompressedTupleImpl::CompressedTupleImpl(absl::in_place_t,Vs &&...args)
```

AST · строки 143–144

```
144 Инициализирует — : Storage<Ts, I>(absl::in_place, absl::forward<Vs>(args))...
144 Пустое тело функции.
```

<a id="sym-2028657"></a>

## absl::container_internal::internal_compressed_tuple::CompressedTupleImpl::CompressedTupleImpl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/compressed_tuple.h, строка 153 · prototype

```
absl::container_internal::internal_compressed_tuple::CompressedTupleImpl::CompressedTupleImpl()
```

Явное объявление · строки 153–153

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2028658"></a>

## absl::container_internal::internal_compressed_tuple::CompressedTupleImpl::CompressedTupleImpl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/compressed_tuple.h, строка 155 · function

```
absl::container_internal::internal_compressed_tuple::CompressedTupleImpl::CompressedTupleImpl(absl::in_place_t,Vs &&...args)
```

AST · строки 155–156

```
156 Инициализирует — : Storage<Ts, I, false>(absl::in_place, absl::forward<Vs>(args))...
156 Пустое тело функции.
```

<a id="sym-2028659"></a>

## absl::container_internal::internal_compressed_tuple::Or

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/compressed_tuple.h, строка 160 · prototype

```
std::false_type absl::container_internal::internal_compressed_tuple::Or(std::initializer_list<std::false_type>)
```

Реализация для этой записи пока не установлена.

<a id="sym-2028660"></a>

## absl::container_internal::internal_compressed_tuple::Or

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/compressed_tuple.h, строка 161 · prototype

```
std::true_type absl::container_internal::internal_compressed_tuple::Or(std::initializer_list<bool>)
```

Реализация для этой записи пока не установлена.

<a id="sym-2028661"></a>

## absl::container_internal::internal_compressed_tuple::ShouldAnyUseBase

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/compressed_tuple.h, строка 166 · function

```
bool absl::container_internal::internal_compressed_tuple::ShouldAnyUseBase()
```

AST с фрагментами · строки 166–169

```
167 Возвращает decltype( Or({std::integral_constant<bool, ShouldUseBase<Ts>()>()...})){}
```

<a id="sym-2028662"></a>

## absl::container_internal::CompressedTuple::CompressedTuple

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/compressed_tuple.h, строка 237 · function

```
absl::container_internal::CompressedTuple::CompressedTuple()
```

AST · строки 237–237

```
237 Инициализирует — : CompressedTuple::CompressedTupleImpl()
237 Пустое тело функции.
```

<a id="sym-2028663"></a>

## absl::container_internal::CompressedTuple::CompressedTuple

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/compressed_tuple.h, строка 241 · function

```
absl::container_internal::CompressedTuple::CompressedTuple(const Ts &...base)
```

AST · строки 241–242

```
242 Инициализирует — : CompressedTuple::CompressedTupleImpl(absl::in_place, base...)
242 Пустое тело функции.
```

<a id="sym-2028664"></a>

## absl::container_internal::CompressedTuple::CompressedTuple

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/compressed_tuple.h, строка 253 · function

```
absl::container_internal::CompressedTuple::CompressedTuple(First && first,Vs &&...base)
```

AST · строки 253–256

```
254 Инициализирует — : CompressedTuple::CompressedTupleImpl(absl::in_place, absl::forward<First>(first), absl::forward<Vs>(base)...)
256 Пустое тело функции.
```

<a id="sym-2028665"></a>

## absl::container_internal::CompressedTuple::get

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/compressed_tuple.h, строка 259 · function

```
ElemT<I> & absl::container_internal::CompressedTuple::get()
```

Границы Ctags · строки 259–261

```
260 Возвращает StorageT<I>::get()
```

<a id="sym-2028666"></a>

## absl::container_internal::CompressedTuple::get

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/compressed_tuple.h, строка 264 · function

```
const ElemT<I> & absl::container_internal::CompressedTuple::get() const
```

Границы Ctags · строки 264–266

```
265 Возвращает StorageT<I>::get()
```

<a id="sym-2028667"></a>

## absl::container_internal::CompressedTuple::get

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/compressed_tuple.h, строка 269 · function

```
ElemT<I> && absl::container_internal::CompressedTuple::get()
```

Границы Ctags · строки 269–271

```
270 Возвращает std::move(*this).StorageT<I>::get()
```

<a id="sym-2028668"></a>

## absl::container_internal::CompressedTuple::get

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/compressed_tuple.h, строка 274 · function

```
const ElemT<I> && absl::container_internal::CompressedTuple::get() const
```

Границы Ctags · строки 274–276

```
275 Возвращает absl::move(*this).StorageT<I>::get()
```

<a id="sym-2028669"></a>

## absl::container_internal::Allocate

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/container_memory.h, строка 55 · function

```
void * absl::container_internal::Allocate(Alloc * alloc,size_t n)
```

AST · строки 55–69

```
56 Операция — static_assert(Alignment > 0, "");
57 Вызывает assert(n && "n must be positive")
58 Операция — using M = AlignedType<Alignment>;
59 Операция — using A = typename absl::allocator_traits<Alloc>::template rebind_alloc<M>;
60 Операция — using AT = typename absl::allocator_traits<Alloc>::template rebind_traits<M>;
64 Объявляет — A my_mem_alloc(*alloc);
65 Объявляет — void* p = AT::allocate(my_mem_alloc, (n + sizeof(M) - 1) / sizeof(M));
66 Вызывает assert(reinterpret_cast<uintptr_t>(p) % Alignment == 0 && "allocator does not respect alignment")
68 Возвращает p
```

<a id="sym-2028670"></a>

## absl::container_internal::Deallocate

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/container_memory.h, строка 74 · function

```
void absl::container_internal::Deallocate(Alloc * alloc,void * p,size_t n)
```

AST · строки 74–86

```
75 Операция — static_assert(Alignment > 0, "");
76 Вызывает assert(n && "n must be positive")
77 Операция — using M = AlignedType<Alignment>;
78 Операция — using A = typename absl::allocator_traits<Alloc>::template rebind_alloc<M>;
79 Операция — using AT = typename absl::allocator_traits<Alloc>::template rebind_traits<M>;
83 Объявляет — A my_mem_alloc(*alloc);
84 Вызывает AT::deallocate(my_mem_alloc, static_cast<M*>(p), (n + sizeof(M) - 1) / sizeof(M))
```

<a id="sym-2028671"></a>

## absl::container_internal::memory_internal::ConstructFromTupleImpl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/container_memory.h, строка 93 · function

```
void absl::container_internal::memory_internal::ConstructFromTupleImpl(Alloc * alloc,T * ptr,Tuple && t,absl::index_sequence<I...>)
```

AST · строки 93–97

```
95 Вызывает absl::allocator_traits<Alloc>::construct( *alloc, ptr, std::get<I>(std::forward<Tuple>(t))...)
```

<a id="sym-2028672"></a>

## absl::container_internal::memory_internal::WithConstructedImplF::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/container_memory.h, строка 102 · function

```
decltype(std::declval<F> ()(std::declval<T> ())) absl::container_internal::memory_internal::WithConstructedImplF::operator ()(Args &&...args) const
```

AST · строки 102–105

```
104 Возвращает std::forward<F>(f)(T(std::forward<Args>(args)...))
```

<a id="sym-2028673"></a>

## absl::container_internal::memory_internal::WithConstructedImpl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/container_memory.h, строка 110 · function

```
decltype(std::declval<F> ()(std::declval<T> ())) absl::container_internal::memory_internal::WithConstructedImpl(Tuple && t,absl::index_sequence<Is...>,F && f)
```

AST · строки 110–114

```
112 Возвращает WithConstructedImplF<T, F>{std::forward<F>(f)}( std::get<Is>(std::forward<Tuple>(t))...)
```

<a id="sym-2028674"></a>

## absl::container_internal::memory_internal::TupleRefImpl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/container_memory.h, строка 117 · function

```
decltype(std::forward_as_tuple (std::get<Is> (std::forward<T> (t))...)) absl::container_internal::memory_internal::TupleRefImpl(T && t,absl::index_sequence<Is...>)
```

AST · строки 117–120

```
119 Возвращает std::forward_as_tuple(std::get<Is>(std::forward<T>(t))...)
```

<a id="sym-2028675"></a>

## absl::container_internal::memory_internal::TupleRef

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/container_memory.h, строка 125 · function

```
decltype(TupleRefImpl (std::forward<T> (t),absl::make_index_sequence<std::tuple_size<typename std::decay<T>::type>::value> ())) absl::container_internal::memory_internal::TupleRef(T && t)
```

AST · строки 125–133

```
129 Возвращает TupleRefImpl( std::forward<T>(t), absl::make_index_sequence< std::tuple_size<typename std::decay<T>::type>::value>())
```

<a id="sym-2028676"></a>

## absl::container_internal::memory_internal::DecomposePairImpl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/container_memory.h, строка 138 · function

```
decltype(std::declval<F> ()(std::declval<const K &> (),std::piecewise_construct,std::declval<std::tuple<K>> (),std::declval<V> ())) absl::container_internal::memory_internal::DecomposePairImpl(F && f,std::pair<std::tuple<K>,V> p)
```

AST · строки 138–142

```
139 Объявляет — const auto& key = std::get<0>(p.first);
140 Возвращает std::forward<F>(f)(key, std::piecewise_construct, std::move(p.first), std::move(p.second))
```

<a id="sym-2028677"></a>

## absl::container_internal::ConstructFromTuple

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/container_memory.h, строка 149 · function

```
void absl::container_internal::ConstructFromTuple(Alloc * alloc,T * ptr,Tuple && t)
```

AST · строки 149–154

```
150 Вызывает memory_internal::ConstructFromTupleImpl( alloc, ptr, std::forward<Tuple>(t), absl::make_index_sequence< std::tuple_size<typename std::decay<Tuple>::type>::value>())
```

<a id="sym-2028678"></a>

## absl::container_internal::WithConstructed

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/container_memory.h, строка 159 · function

```
decltype(std::declval<F> ()(std::declval<T> ())) absl::container_internal::WithConstructed(Tuple && t,F && f)
```

AST · строки 159–166

```
161 Возвращает memory_internal::WithConstructedImpl<T>( std::forward<Tuple>(t), absl::make_index_sequence< std::tuple_size<typename std::decay<Tuple>::type>::value>(), std::forward<F>(f))
```

<a id="sym-2028679"></a>

## absl::container_internal::PairArgs

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/container_memory.h, строка 179 · function

```
std::pair<std::tuple<>,std::tuple<>> absl::container_internal::PairArgs()
```

AST · строки 179–179

```
179 Возвращает {}
```

<a id="sym-2028680"></a>

## absl::container_internal::PairArgs

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/container_memory.h, строка 181 · function

```
std::pair<std::tuple<F &&>,std::tuple<S &&>> absl::container_internal::PairArgs(F && f,S && s)
```

AST · строки 181–184

```
182 Возвращает {std::piecewise_construct, std::forward_as_tuple(std::forward<F>(f)), std::forward_as_tuple(std::forward<S>(s))}
```

<a id="sym-2028681"></a>

## absl::container_internal::PairArgs

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/container_memory.h, строка 186 · function

```
std::pair<std::tuple<const F &>,std::tuple<const S &>> absl::container_internal::PairArgs(const std::pair<F,S> & p)
```

Возвращает результат PairArgs с аргументами p.first, p.second. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 186–189

```
188 Возвращает PairArgs(p.first, p.second)
```

<a id="sym-2028682"></a>

## absl::container_internal::PairArgs

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/container_memory.h, строка 191 · function

```
std::pair<std::tuple<F &&>,std::tuple<S &&>> absl::container_internal::PairArgs(std::pair<F,S> && p)
```

AST · строки 191–193

```
192 Возвращает PairArgs(std::forward<F>(p.first), std::forward<S>(p.second))
```

<a id="sym-2028683"></a>

## absl::container_internal::PairArgs

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/container_memory.h, строка 195 · function

```
decltype(std::make_pair (memory_internal::TupleRef (std::forward<F> (f)),memory_internal::TupleRef (std::forward<S> (s)))) absl::container_internal::PairArgs(std::piecewise_construct_t,F && f,S && s)
```

AST · строки 195–200

```
198 Возвращает std::make_pair(memory_internal::TupleRef(std::forward<F>(f)), memory_internal::TupleRef(std::forward<S>(s)))
```

<a id="sym-2028684"></a>

## absl::container_internal::DecomposePair

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/container_memory.h, строка 204 · function

```
decltype(memory_internal::DecomposePairImpl (std::forward<F> (f),PairArgs (std::forward<Args> (args)...))) absl::container_internal::DecomposePair(F && f,Args &&...args)
```

AST · строки 204–209

```
207 Возвращает memory_internal::DecomposePairImpl( std::forward<F>(f), PairArgs(std::forward<Args>(args)...))
```

<a id="sym-2028685"></a>

## absl::container_internal::DecomposeValue

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/container_memory.h, строка 214 · function

```
decltype(std::declval<F> ()(std::declval<const Arg &> (),std::declval<Arg> ())) absl::container_internal::DecomposeValue(F && f,Arg && arg)
```

AST · строки 214–217

```
215 Объявляет — const auto& key = arg;
216 Возвращает std::forward<F>(f)(key, std::forward<Arg>(arg))
```

<a id="sym-2028686"></a>

## absl::container_internal::SanitizerPoisonMemoryRegion

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/container_memory.h, строка 220 · function

```
void absl::container_internal::SanitizerPoisonMemoryRegion(const void * m,size_t s)
```

AST · строки 220–229

```
221 Ветка препроцессора — #ifdef ABSL_HAVE_ADDRESS_SANITIZER
222   Вызывает ASAN_POISON_MEMORY_REGION(m, s)
224 Ветка препроцессора — #ifdef ABSL_HAVE_MEMORY_SANITIZER
225   Вызывает __msan_poison(m, s)
227 Операция — (void)m
228 Операция — (void)s
```

<a id="sym-2028687"></a>

## absl::container_internal::SanitizerUnpoisonMemoryRegion

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/container_memory.h, строка 231 · function

```
void absl::container_internal::SanitizerUnpoisonMemoryRegion(const void * m,size_t s)
```

AST · строки 231–240

```
232 Ветка препроцессора — #ifdef ABSL_HAVE_ADDRESS_SANITIZER
233   Вызывает ASAN_UNPOISON_MEMORY_REGION(m, s)
235 Ветка препроцессора — #ifdef ABSL_HAVE_MEMORY_SANITIZER
236   Вызывает __msan_unpoison(m, s)
238 Операция — (void)m
239 Операция — (void)s
```

<a id="sym-2028688"></a>

## absl::container_internal::SanitizerPoisonObject

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/container_memory.h, строка 243 · function

```
void absl::container_internal::SanitizerPoisonObject(const T * object)
```

AST · строки 243–245

```
244 Вызывает SanitizerPoisonMemoryRegion(object, sizeof(T))
```

<a id="sym-2028689"></a>

## absl::container_internal::SanitizerUnpoisonObject

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/container_memory.h, строка 248 · function

```
void absl::container_internal::SanitizerUnpoisonObject(const T * object)
```

AST · строки 248–250

```
249 Вызывает SanitizerUnpoisonMemoryRegion(object, sizeof(T))
```

<a id="sym-2028690"></a>

## absl::container_internal::memory_internal::IsLayoutCompatible::LayoutCompatible

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/container_memory.h, строка 282 · function

```
bool absl::container_internal::memory_internal::IsLayoutCompatible::LayoutCompatible()
```

AST · строки 282–289

```
283 Возвращает std::is_standard_layout<P>() && sizeof(P) == sizeof(Pair) && alignof(P) == alignof(Pair) && memory_internal::OffsetOf<P>::kFirst == memory_internal::OffsetOf<Pair>::kFirst && memory_internal::OffsetOf<P>::kSecond == memory_internal::OffsetOf<Pair>::kSecond
```

<a id="sym-2028691"></a>

## absl::container_internal::map_slot_type::map_slot_type

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/container_memory.h, строка 329 · function

```
absl::container_internal::map_slot_type::map_slot_type()
```

AST · строки 329–329

```
329 Пустое тело функции.
```

<a id="sym-2028692"></a>

## absl::container_internal::map_slot_type::~map_slot_type

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/container_memory.h, строка 330 · prototype

```
absl::container_internal::map_slot_type::~map_slot_type()
```

Явное объявление · строки 330–330

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2028693"></a>

## absl::container_internal::map_slot_policy::emplace

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/container_memory.h, строка 348 · function

```
void absl::container_internal::map_slot_policy::emplace(slot_type * slot)
```

AST · строки 348–352

```
351 Операция — new (slot) slot_type
```

<a id="sym-2028694"></a>

## absl::container_internal::map_slot_policy::element

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/container_memory.h, строка 359 · function

```
value_type & absl::container_internal::map_slot_policy::element(slot_type * slot)
```

Границы Ctags · строки 359–359

```
359 Возвращает slot->value
```

<a id="sym-2028695"></a>

## absl::container_internal::map_slot_policy::element

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/container_memory.h, строка 360 · function

```
const value_type & absl::container_internal::map_slot_policy::element(const slot_type * slot)
```

Границы Ctags · строки 360–362

```
361 Возвращает slot->value
```

<a id="sym-2028696"></a>

## absl::container_internal::map_slot_policy::mutable_key

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/container_memory.h, строка 367 · function

```
K & absl::container_internal::map_slot_policy::mutable_key(slot_type * slot)
```

Границы Ctags · строки 367–373

```
370 Возвращает kMutableKeys::value ? slot->key : *std::launder(const_cast<K*>( std::addressof(slot->value.first)))
```

<a id="sym-2028697"></a>

## absl::container_internal::map_slot_policy::mutable_key

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/container_memory.h, строка 375 · function

```
const K & absl::container_internal::map_slot_policy::mutable_key(slot_type * slot)
```

Возвращает результат key с аргументами slot. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 375–375

```
375 Возвращает key(slot)
```

<a id="sym-2028698"></a>

## absl::container_internal::map_slot_policy::key

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/container_memory.h, строка 378 · function

```
const K & absl::container_internal::map_slot_policy::key(const slot_type * slot)
```

Выбирает возвращаемое выражение по условию kMutableKeys::value. При истинном условии вычисляется slot->key, при ложном — slot->value.first.

Границы Ctags · строки 378–380

```
379 Возвращает kMutableKeys::value ? slot->key : slot->value.first
```

<a id="sym-2028699"></a>

## absl::container_internal::map_slot_policy::construct

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/container_memory.h, строка 383 · function

```
void absl::container_internal::map_slot_policy::construct(Allocator * alloc,slot_type * slot,Args &&...args)
```

AST · строки 383–392

```
384 Вызывает emplace(slot)
385 Если (kMutableKeys::value)
386   Вызывает absl::allocator_traits<Allocator>::construct(*alloc, &slot->mutable_value, std::forward<Args>(args)...)
388 Иначе
389   Вызывает absl::allocator_traits<Allocator>::construct(*alloc, &slot->value, std::forward<Args>(args)...)
```

<a id="sym-2028700"></a>

## absl::container_internal::map_slot_policy::construct

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/container_memory.h, строка 396 · function

```
void absl::container_internal::map_slot_policy::construct(Allocator * alloc,slot_type * slot,slot_type * other)
```

AST · строки 396–405

```
397 Вызывает emplace(slot)
398 Если (kMutableKeys::value)
399   Вызывает absl::allocator_traits<Allocator>::construct( *alloc, &slot->mutable_value, std::move(other->mutable_value))
401 Иначе
402   Вызывает absl::allocator_traits<Allocator>::construct(*alloc, &slot->value, std::move(other->value))
```

<a id="sym-2028701"></a>

## absl::container_internal::map_slot_policy::construct

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/container_memory.h, строка 409 · function

```
void absl::container_internal::map_slot_policy::construct(Allocator * alloc,slot_type * slot,const slot_type * other)
```

AST · строки 409–414

```
411 Вызывает emplace(slot)
412 Вызывает absl::allocator_traits<Allocator>::construct(*alloc, &slot->value, other->value)
```

<a id="sym-2028702"></a>

## absl::container_internal::map_slot_policy::destroy

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/container_memory.h, строка 417 · function

```
void absl::container_internal::map_slot_policy::destroy(Allocator * alloc,slot_type * slot)
```

AST · строки 417–423

```
418 Если (kMutableKeys::value)
419   Вызывает absl::allocator_traits<Allocator>::destroy(*alloc, &slot->mutable_value)
420 Иначе
421   Вызывает absl::allocator_traits<Allocator>::destroy(*alloc, &slot->value)
```

<a id="sym-2028703"></a>

## absl::container_internal::map_slot_policy::transfer

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/container_memory.h, строка 426 · function

```
void absl::container_internal::map_slot_policy::transfer(Allocator * alloc,slot_type * new_slot,slot_type * old_slot)
```

AST · строки 426–447

```
428 Вызывает emplace(new_slot)
429 Ветка препроцессора — #if defined(__cpp_lib_launder) && __cpp_lib_launder >= 201606
430   Если (absl::is_trivially_relocatable<value_type>())
432     Вызывает std::memcpy(static_cast<void*>(std::launder(&new_slot->value)), static_cast<const void*>(&old_slot->value), sizeof(value_type))
435     Завершает вызов без значения
439 Если (kMutableKeys::value)
440   Вызывает absl::allocator_traits<Allocator>::construct( *alloc, &new_slot->mutable_value, std::move(old_slot->mutable_value))
442 Иначе
443   Вызывает absl::allocator_traits<Allocator>::construct(*alloc, &new_slot->value, std::move(old_slot->value))
446 Вызывает destroy(alloc, old_slot)
```

<a id="sym-2028704"></a>

## absl::container_internal::CountingAllocator::CountingAllocator

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/counting_allocator.h, строка 43 · prototype

```
absl::container_internal::CountingAllocator::CountingAllocator()
```

Явное объявление · строки 43–43

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2028705"></a>

## absl::container_internal::CountingAllocator::CountingAllocator

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/counting_allocator.h, строка 44 · function

```
absl::container_internal::CountingAllocator::CountingAllocator(int64_t * bytes_used)
```

AST · строки 44–44

```
44 Инициализирует — : bytes_used_(bytes_used)
44 Пустое тело функции.
```

<a id="sym-2028706"></a>

## absl::container_internal::CountingAllocator::CountingAllocator

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/counting_allocator.h, строка 45 · function

```
absl::container_internal::CountingAllocator::CountingAllocator(int64_t * bytes_used,int64_t * instance_count)
```

AST · строки 45–46

```
46 Инициализирует — : bytes_used_(bytes_used), instance_count_(instance_count)
46 Пустое тело функции.
```

<a id="sym-2028707"></a>

## absl::container_internal::CountingAllocator::CountingAllocator

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/counting_allocator.h, строка 49 · function

```
absl::container_internal::CountingAllocator::CountingAllocator(const CountingAllocator<U> & x)
```

AST · строки 49–50

```
50 Инициализирует — : bytes_used_(x.bytes_used_), instance_count_(x.instance_count_)
50 Пустое тело функции.
```

<a id="sym-2028708"></a>

## absl::container_internal::CountingAllocator::allocate

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/counting_allocator.h, строка 52 · function

```
pointer absl::container_internal::CountingAllocator::allocate(size_type n,typename AllocatorTraits::const_void_pointer hint=nullptr)
```

AST · строки 52–61

```
55 Объявляет — Allocator allocator;
56 Объявляет — pointer ptr = AllocatorTraits::allocate(allocator, n, hint);
57 Если (bytes_used_ != nullptr)
58   Обновляет *bytes_used_ операцией += с n * sizeof(T)
60 Возвращает ptr
```

<a id="sym-2028709"></a>

## absl::container_internal::CountingAllocator::deallocate

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/counting_allocator.h, строка 63 · function

```
void absl::container_internal::CountingAllocator::deallocate(pointer p,size_type n)
```

AST · строки 63–69

```
64 Объявляет — Allocator allocator;
65 Вызывает AllocatorTraits::deallocate(allocator, p, n)
66 Если (bytes_used_ != nullptr)
67   Обновляет *bytes_used_ операцией -= с n * sizeof(T)
```

<a id="sym-2028710"></a>

## absl::container_internal::CountingAllocator::construct

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/counting_allocator.h, строка 72 · function

```
void absl::container_internal::CountingAllocator::construct(U * p,Args &&...args)
```

AST · строки 72–78

```
73 Объявляет — Allocator allocator;
74 Вызывает AllocatorTraits::construct(allocator, p, std::forward<Args>(args)...)
75 Если (instance_count_ != nullptr)
76   Обновляет *instance_count_ операцией += с 1
```

<a id="sym-2028711"></a>

## absl::container_internal::CountingAllocator::destroy

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/counting_allocator.h, строка 81 · function

```
void absl::container_internal::CountingAllocator::destroy(U * p)
```

AST · строки 81–95

```
82 Объявляет — Allocator allocator;
84 Ветка препроцессора — #if ABSL_INTERNAL_HAVE_MIN_GNUC_VERSION(12, 0)
85   Операция — #pragma GCC diagnostic push
86   Операция — #pragma GCC diagnostic ignored "-Wuse-after-free"
88 Вызывает AllocatorTraits::destroy(allocator, p)
89 Ветка препроцессора — #if ABSL_INTERNAL_HAVE_MIN_GNUC_VERSION(12, 0)
90   Операция — #pragma GCC diagnostic pop
92 Если (instance_count_ != nullptr)
93   Обновляет *instance_count_ операцией -= с 1
```

<a id="sym-2028712"></a>

## absl::container_internal::operator ==

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/counting_allocator.h, строка 103 · function

```
bool absl::container_internal::operator ==(const CountingAllocator & a,const CountingAllocator & b)
```

AST · строки 103–107

```
105 Возвращает a.bytes_used_ == b.bytes_used_ && a.instance_count_ == b.instance_count_
```

<a id="sym-2028713"></a>

## absl::container_internal::operator !=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/counting_allocator.h, строка 109 · function

```
bool absl::container_internal::operator !=(const CountingAllocator & a,const CountingAllocator & b)
```

AST · строки 109–112

```
111 Возвращает !(a == b)
```

<a id="sym-2028714"></a>

## absl::container_internal::StringHash::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/hash_function_defaults.h, строка 73 · function

```
size_t absl::container_internal::StringHash::operator ()(absl::string_view v) const
```

AST · строки 73–75

```
74 Возвращает absl::Hash<absl::string_view>{}(v)
```

<a id="sym-2028715"></a>

## absl::container_internal::StringHash::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/hash_function_defaults.h, строка 76 · function

```
size_t absl::container_internal::StringHash::operator ()(const absl::Cord & v) const
```

AST · строки 76–78

```
77 Возвращает absl::Hash<absl::Cord>{}(v)
```

<a id="sym-2028716"></a>

## absl::container_internal::StringEq::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/hash_function_defaults.h, строка 83 · function

```
bool absl::container_internal::StringEq::operator ()(absl::string_view lhs,absl::string_view rhs) const
```

Результат определяет оператор == для левого операнда lhs и правого операнда rhs.

AST · строки 83–85

```
84 Возвращает lhs == rhs
```

<a id="sym-2028717"></a>

## absl::container_internal::StringEq::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/hash_function_defaults.h, строка 86 · function

```
bool absl::container_internal::StringEq::operator ()(const absl::Cord & lhs,const absl::Cord & rhs) const
```

Результат определяет оператор == для левого операнда lhs и правого операнда rhs.

AST · строки 86–88

```
87 Возвращает lhs == rhs
```

<a id="sym-2028718"></a>

## absl::container_internal::StringEq::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/hash_function_defaults.h, строка 89 · function

```
bool absl::container_internal::StringEq::operator ()(const absl::Cord & lhs,absl::string_view rhs) const
```

Результат определяет оператор == для левого операнда lhs и правого операнда rhs.

AST · строки 89–91

```
90 Возвращает lhs == rhs
```

<a id="sym-2028719"></a>

## absl::container_internal::StringEq::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/hash_function_defaults.h, строка 92 · function

```
bool absl::container_internal::StringEq::operator ()(absl::string_view lhs,const absl::Cord & rhs) const
```

Результат определяет оператор == для левого операнда lhs и правого операнда rhs.

AST · строки 92–94

```
93 Возвращает lhs == rhs
```

<a id="sym-2028720"></a>

## absl::container_internal::HashEq::Hash::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/hash_function_defaults.h, строка 116 · function

```
size_t absl::container_internal::HashEq::Hash::operator ()(const U & ptr) const
```

AST · строки 116–118

```
117 Возвращает absl::Hash<const T*>{}(HashEq::ToPtr(ptr))
```

<a id="sym-2028721"></a>

## absl::container_internal::HashEq::Eq::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/hash_function_defaults.h, строка 123 · function

```
bool absl::container_internal::HashEq::Eq::operator ()(const A & a,const B & b) const
```

AST · строки 123–125

```
124 Возвращает HashEq::ToPtr(a) == HashEq::ToPtr(b)
```

<a id="sym-2028722"></a>

## absl::container_internal::HashEq::ToPtr

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/hash_function_defaults.h, строка 129 · function

```
const T * absl::container_internal::HashEq::ToPtr(const T * ptr)
```

AST · строки 129–129

```
129 Возвращает ptr
```

<a id="sym-2028723"></a>

## absl::container_internal::HashEq::ToPtr

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/hash_function_defaults.h, строка 131 · function

```
const T * absl::container_internal::HashEq::ToPtr(const std::unique_ptr<U,D> & ptr)
```

Возвращает результат ptr.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 131–133

```
132 Возвращает ptr.get()
```

<a id="sym-2028724"></a>

## absl::container_internal::HashEq::ToPtr

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/hash_function_defaults.h, строка 135 · function

```
const T * absl::container_internal::HashEq::ToPtr(const std::shared_ptr<U> & ptr)
```

Возвращает результат ptr.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 135–137

```
136 Возвращает ptr.get()
```

<a id="sym-2028725"></a>

## absl::container_internal::hash_internal::GetSharedRng

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/hash_generator_testing.h, строка 51 · prototype

```
std::mt19937_64 * absl::container_internal::hash_internal::GetSharedRng()
```

Реализация для этой записи пока не установлена.

<a id="sym-2028726"></a>

## absl::container_internal::hash_internal::operator <<

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/hash_generator_testing.h, строка 63 · function

```
std::ostream & absl::container_internal::hash_internal::operator <<(std::ostream & o,const EnumClass & ec)
```

Границы Ctags · строки 63–65

```
64 Возвращает o << static_cast<uint64_t>(ec)
```

<a id="sym-2028727"></a>

## absl::container_internal::hash_internal::Generator::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/hash_generator_testing.h, строка 72 · function

```
T absl::container_internal::hash_internal::Generator::operator ()() const
```

AST · строки 72–75

```
73 Объявляет — std::uniform_int_distribution<T> dist;
74 Возвращает dist(*GetSharedRng())
```

<a id="sym-2028728"></a>

## absl::container_internal::hash_internal::Generator::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/hash_generator_testing.h, строка 80 · function

```
Enum absl::container_internal::hash_internal::Generator::operator ()() const
```

AST · строки 80–88

```
81 Объявляет — std::uniform_int_distribution<typename std::underlying_type<Enum>::type> dist;
83 Цикл с условием — while (true)
84   Объявляет — auto variate = dist(*GetSharedRng());
85   Если (variate != kEnumEmpty && variate != kEnumDeleted)
86     Возвращает static_cast<Enum>(variate)
```

<a id="sym-2028729"></a>

## absl::container_internal::hash_internal::Generator::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/hash_generator_testing.h, строка 93 · function

```
EnumClass absl::container_internal::hash_internal::Generator::operator ()() const
```

AST · строки 93–102

```
94 Объявляет — std::uniform_int_distribution< typename std::underlying_type<EnumClass>::type> dist;
97 Цикл с условием — while (true)
98   Объявляет — EnumClass variate = static_cast<EnumClass>(dist(*GetSharedRng()));
99   Если (variate != EnumClass::kEmpty && variate != EnumClass::kDeleted)
100     Возвращает static_cast<EnumClass>(variate)
```

<a id="sym-2028730"></a>

## absl::container_internal::hash_internal::Generator::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/hash_generator_testing.h, строка 107 · prototype

```
std::string absl::container_internal::hash_internal::Generator::operator ()() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2028731"></a>

## absl::container_internal::hash_internal::Generator::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/hash_generator_testing.h, строка 112 · prototype

```
absl::string_view absl::container_internal::hash_internal::Generator::operator ()() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2028732"></a>

## absl::container_internal::hash_internal::Generator::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/hash_generator_testing.h, строка 117 · function

```
NonStandardLayout absl::container_internal::hash_internal::Generator::operator ()() const
```

AST · строки 117–119

```
118 Возвращает NonStandardLayout(Generator<std::string>()())
```

<a id="sym-2028733"></a>

## absl::container_internal::hash_internal::Generator::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/hash_generator_testing.h, строка 124 · function

```
std::pair<K,V> absl::container_internal::hash_internal::Generator::operator ()() const
```

AST · строки 124–127

```
125 Возвращает std::pair<K, V>(Generator<typename std::decay<K>::type>()(), Generator<typename std::decay<V>::type>()())
```

<a id="sym-2028734"></a>

## absl::container_internal::hash_internal::Generator::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/hash_generator_testing.h, строка 132 · function

```
std::tuple<Ts...> absl::container_internal::hash_internal::Generator::operator ()() const
```

AST · строки 132–134

```
133 Возвращает std::tuple<Ts...>(Generator<typename std::decay<Ts>::type>()()...)
```

<a id="sym-2028735"></a>

## absl::container_internal::hash_internal::Generator::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/hash_generator_testing.h, строка 139 · function

```
std::unique_ptr<T> absl::container_internal::hash_internal::Generator::operator ()() const
```

AST · строки 139–141

```
140 Возвращает absl::make_unique<T>(Generator<T>()())
```

<a id="sym-2028736"></a>

## absl::container_internal::hash_internal::UniqueGenerator::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/hash_generator_testing.h, строка 165 · function

```
T absl::container_internal::hash_internal::UniqueGenerator::operator ()()
```

AST · строки 165–174

```
166 Вызывает assert(values.size() < kMaxValues)
167 Цикл — for (;;)
168   Объявляет — T value = gen();
169   Если (std::find(values.begin(), values.end(), value) == values.end())
170     Вызывает values.push_back(value)
171     Возвращает value
```

<a id="sym-2028737"></a>

## absl::container_internal::hash_testing_internal::WithId::WithId

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/hash_policy_testing.h, строка 39 · function

```
absl::container_internal::hash_testing_internal::WithId::WithId()
```

AST · строки 39–39

```
39 Инициализирует — : id_(next_id<Derived>())
39 Пустое тело функции.
```

<a id="sym-2028738"></a>

## absl::container_internal::hash_testing_internal::WithId::WithId

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/hash_policy_testing.h, строка 40 · function

```
absl::container_internal::hash_testing_internal::WithId::WithId(const WithId & that)
```

AST · строки 40–40

```
40 Инициализирует — : id_(that.id_)
40 Пустое тело функции.
```

<a id="sym-2028739"></a>

## absl::container_internal::hash_testing_internal::WithId::WithId

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/hash_policy_testing.h, строка 41 · function

```
absl::container_internal::hash_testing_internal::WithId::WithId(WithId && that)
```

AST · строки 41–41

```
41 Инициализирует — : id_(that.id_)
41 Записывает в that.id_ значение 0
```

<a id="sym-2028740"></a>

## absl::container_internal::hash_testing_internal::WithId::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/hash_policy_testing.h, строка 42 · function

```
WithId & absl::container_internal::hash_testing_internal::WithId::operator =(const WithId & that)
```

Границы Ctags · строки 42–45

```
43 Записывает в id_ значение that.id_
44 Возвращает *this
```

<a id="sym-2028741"></a>

## absl::container_internal::hash_testing_internal::WithId::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/hash_policy_testing.h, строка 46 · function

```
WithId & absl::container_internal::hash_testing_internal::WithId::operator =(WithId && that)
```

Границы Ctags · строки 46–50

```
47 Записывает в id_ значение that.id_
48 Записывает в that.id_ значение 0
49 Возвращает *this
```

<a id="sym-2028742"></a>

## absl::container_internal::hash_testing_internal::WithId::id

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/hash_policy_testing.h, строка 52 · function

```
size_t absl::container_internal::hash_testing_internal::WithId::id() const
```

AST · строки 52–52

```
52 Возвращает id_
```

<a id="sym-2028743"></a>

## absl::container_internal::hash_testing_internal::operator ==

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/hash_policy_testing.h, строка 54 · function

```
bool absl::container_internal::hash_testing_internal::operator ==(const WithId & a,const WithId & b)
```

Результат определяет оператор == для левого операнда a.id_ и правого операнда b.id_.

AST · строки 54–56

```
55 Возвращает a.id_ == b.id_
```

<a id="sym-2028744"></a>

## absl::container_internal::hash_testing_internal::operator !=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/hash_policy_testing.h, строка 57 · function

```
bool absl::container_internal::hash_testing_internal::operator !=(const WithId & a,const WithId & b)
```

AST · строки 57–57

```
57 Возвращает !(a == b)
```

<a id="sym-2028745"></a>

## absl::container_internal::hash_testing_internal::WithId::WithId

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/hash_policy_testing.h, строка 60 · function

```
absl::container_internal::hash_testing_internal::WithId::WithId(size_t id)
```

AST · строки 60–60

```
60 Инициализирует — : id_(id)
60 Пустое тело функции.
```

<a id="sym-2028746"></a>

## absl::container_internal::hash_testing_internal::WithId::next_id

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/hash_policy_testing.h, строка 66 · function

```
size_t absl::container_internal::hash_testing_internal::WithId::next_id()
```

AST · строки 66–70

```
68 Объявляет — static size_t gId = 1;
69 Возвращает gId++
```

<a id="sym-2028747"></a>

## absl::container_internal::NonStandardLayout::NonStandardLayout

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/hash_policy_testing.h, строка 76 · function

```
absl::container_internal::NonStandardLayout::NonStandardLayout()
```

AST · строки 76–76

```
76 Пустое тело функции.
```

<a id="sym-2028748"></a>

## absl::container_internal::NonStandardLayout::NonStandardLayout

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/hash_policy_testing.h, строка 77 · function

```
absl::container_internal::NonStandardLayout::NonStandardLayout(std::string s)
```

AST · строки 77–77

```
77 Инициализирует — : value(std::move(s))
77 Пустое тело функции.
```

<a id="sym-2028749"></a>

## absl::container_internal::NonStandardLayout::~NonStandardLayout

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/hash_policy_testing.h, строка 78 · function

```
absl::container_internal::NonStandardLayout::~NonStandardLayout()
```

AST · строки 78–78

```
78 Пустое тело функции.
```

<a id="sym-2028750"></a>

## absl::container_internal::operator ==

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/hash_policy_testing.h, строка 80 · function

```
bool absl::container_internal::operator ==(const NonStandardLayout & a,const NonStandardLayout & b)
```

Результат определяет оператор == для левого операнда a.value и правого операнда b.value.

AST · строки 80–83

```
82 Возвращает a.value == b.value
```

<a id="sym-2028751"></a>

## absl::container_internal::operator !=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/hash_policy_testing.h, строка 84 · function

```
bool absl::container_internal::operator !=(const NonStandardLayout & a,const NonStandardLayout & b)
```

Результат определяет оператор != для левого операнда a.value и правого операнда b.value.

AST · строки 84–87

```
86 Возвращает a.value != b.value
```

<a id="sym-2028752"></a>

## absl::container_internal::AbslHashValue

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/hash_policy_testing.h, строка 90 · function

```
H absl::container_internal::AbslHashValue(H h,const NonStandardLayout & v)
```

AST · строки 90–92

```
91 Возвращает H::combine(std::move(h), v.value)
```

<a id="sym-2028753"></a>

## absl::container_internal::StatefulTestingHash::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/hash_policy_testing.h, строка 101 · function

```
size_t absl::container_internal::StatefulTestingHash::operator ()(const T & t) const
```

AST · строки 101–103

```
102 Возвращает absl::Hash<T>{}(t)
```

<a id="sym-2028754"></a>

## absl::container_internal::StatefulTestingEqual::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/hash_policy_testing.h, строка 110 · function

```
bool absl::container_internal::StatefulTestingEqual::operator ()(const T & t,const U & u) const
```

Результат определяет оператор == для левого операнда t и правого операнда u.

AST · строки 110–112

```
111 Возвращает t == u
```

<a id="sym-2028755"></a>

## absl::container_internal::Alloc::Alloc

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/hash_policy_testing.h, строка 122 · function

```
absl::container_internal::Alloc::Alloc(size_t id=0)
```

AST · строки 122–122

```
122 Инициализирует — : id_(id)
122 Пустое тело функции.
```

<a id="sym-2028756"></a>

## absl::container_internal::Alloc::Alloc

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/hash_policy_testing.h, строка 124 · prototype

```
absl::container_internal::Alloc::Alloc(const Alloc &)
```

Явное объявление · строки 124–124

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2028757"></a>

## absl::container_internal::Alloc::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/hash_policy_testing.h, строка 125 · prototype

```
Alloc & absl::container_internal::Alloc::operator =(const Alloc &)
```

Явное объявление · строки 125–125

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2028758"></a>

## absl::container_internal::Alloc::Alloc

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/hash_policy_testing.h, строка 128 · function

```
absl::container_internal::Alloc::Alloc(const Alloc<U> & that)
```

AST · строки 128–128

```
128 Инициализирует — : std::allocator<T>(that), id_(that.id())
128 Пустое тело функции.
```

<a id="sym-2028759"></a>

## absl::container_internal::Alloc::id

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/hash_policy_testing.h, строка 135 · function

```
size_t absl::container_internal::Alloc::id() const
```

AST · строки 135–135

```
135 Возвращает id_
```

<a id="sym-2028760"></a>

## absl::container_internal::operator ==

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/hash_policy_testing.h, строка 137 · function

```
bool absl::container_internal::operator ==(const Alloc & a,const Alloc & b)
```

Результат определяет оператор == для левого операнда a.id_ и правого операнда b.id_.

AST · строки 137–139

```
138 Возвращает a.id_ == b.id_
```

<a id="sym-2028761"></a>

## absl::container_internal::operator !=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/hash_policy_testing.h, строка 140 · function

```
bool absl::container_internal::operator !=(const Alloc & a,const Alloc & b)
```

AST · строки 140–140

```
140 Возвращает !(a == b)
```

<a id="sym-2028762"></a>

## absl::container_internal::items

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/hash_policy_testing.h, строка 147 · function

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

<a id="sym-2028763"></a>

## absl::container_internal::keys

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/hash_policy_testing.h, строка 157 · function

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

<a id="sym-2028764"></a>

## absl::container_internal::hash_policy_traits::ReturnKey::Impl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/hash_policy_traits.h, строка 44 · function

```
key_type & absl::container_internal::hash_policy_traits::ReturnKey::Impl(Key && k,int)
```

Границы Ctags · строки 44–47

```
45 Возвращает *std::launder( const_cast<key_type*>(std::addressof(std::forward<Key>(k))))
```

<a id="sym-2028765"></a>

## absl::container_internal::hash_policy_traits::ReturnKey::Impl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/hash_policy_traits.h, строка 51 · function

```
Key absl::container_internal::hash_policy_traits::ReturnKey::Impl(Key && k,char)
```

AST · строки 51–53

```
52 Возвращает std::forward<Key>(k)
```

<a id="sym-2028766"></a>

## absl::container_internal::hash_policy_traits::ReturnKey::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/hash_policy_traits.h, строка 59 · function

```
decltype(Impl (std::forward<Key> (k),0)) absl::container_internal::hash_policy_traits::ReturnKey::operator ()(Key && k,const Args &...) const
```

AST · строки 59–62

```
61 Возвращает Impl(std::forward<Key>(k), 0)
```

<a id="sym-2028767"></a>

## absl::container_internal::hash_policy_traits::space_used

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/hash_policy_traits.h, строка 98 · function

```
size_t absl::container_internal::hash_policy_traits::space_used(const slot_type * slot)
```

Возвращает результат P::space_used с аргументами slot. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–100

```
99 Возвращает P::space_used(slot)
```

<a id="sym-2028768"></a>

## absl::container_internal::hash_policy_traits::apply

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/hash_policy_traits.h, строка 132 · function

```
decltype(P::apply (std::forward<F> (f),std::forward<Ts> (ts)...)) absl::container_internal::hash_policy_traits::apply(F && f,Ts &&...ts)
```

AST · строки 132–135

```
134 Возвращает P::apply(std::forward<F>(f), std::forward<Ts>(ts)...)
```

<a id="sym-2028769"></a>

## absl::container_internal::hash_policy_traits::mutable_key

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/hash_policy_traits.h, строка 140 · function

```
decltype(P::apply (ReturnKey (),hash_policy_traits::element (slot))) absl::container_internal::hash_policy_traits::mutable_key(slot_type * slot)
```

AST · строки 140–143

```
142 Возвращает P::apply(ReturnKey(), hash_policy_traits::element(slot))
```

<a id="sym-2028770"></a>

## absl::container_internal::hash_policy_traits::value

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/hash_policy_traits.h, строка 148 · function

```
decltype(P::value (elem)) absl::container_internal::hash_policy_traits::value(T * elem)
```

Возвращает результат P::value с аргументами elem. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 148–150

```
149 Возвращает P::value(elem)
```

<a id="sym-2028771"></a>

## absl::container_internal::GetHashtableDebugNumProbes

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/hashtable_debug.h, строка 49 · function

```
size_t absl::container_internal::GetHashtableDebugNumProbes(const C & c,const typename C::key_type & key)
```

AST · строки 49–53

```
51 Возвращает absl::container_internal::hashtable_debug_internal:: HashtableDebugAccess<C>::GetNumProbes(c, key)
```

<a id="sym-2028772"></a>

## absl::container_internal::GetHashtableDebugNumProbesHistogram

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/hashtable_debug.h, строка 58 · function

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

<a id="sym-2028773"></a>

## absl::container_internal::GetHashtableDebugProbeSummary

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/hashtable_debug.h, строка 79 · function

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

<a id="sym-2028774"></a>

## absl::container_internal::AllocatedByteSize

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/hashtable_debug.h, строка 93 · function

```
size_t absl::container_internal::AllocatedByteSize(const C & c)
```

AST · строки 93–96

```
94 Возвращает absl::container_internal::hashtable_debug_internal:: HashtableDebugAccess<C>::AllocatedByteSize(c)
```

<a id="sym-2028775"></a>

## absl::container_internal::LowerBoundAllocatedByteSize

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/hashtable_debug.h, строка 101 · function

```
size_t absl::container_internal::LowerBoundAllocatedByteSize(size_t num_elements)
```

AST · строки 101–104

```
102 Возвращает absl::container_internal::hashtable_debug_internal:: HashtableDebugAccess<C>::LowerBoundAllocatedByteSize(num_elements)
```

<a id="sym-2028776"></a>

## absl::container_internal::hashtable_debug_internal::GetKey

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/hashtable_debug_hooks.h, строка 36 · function

```
decltype(get<0> (pair)) absl::container_internal::hashtable_debug_internal::GetKey(const typename T::value_type & pair,int)
```

AST · строки 36–38

```
37 Возвращает get<0>(pair)
```

<a id="sym-2028777"></a>

## absl::container_internal::hashtable_debug_internal::GetKey

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/hashtable_debug_hooks.h, строка 42 · function

```
const typename T::key_type & absl::container_internal::hashtable_debug_internal::GetKey(const typename T::key_type & key,char)
```

Границы Ctags · строки 42–44

```
43 Возвращает key
```

<a id="sym-2028778"></a>

## absl::container_internal::hashtable_debug_internal::HashtableDebugAccess::GetNumProbes

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/hashtable_debug_hooks.h, строка 58 · function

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

<a id="sym-2028779"></a>

## absl::container_internal::HashtablezInfo::HashtablezInfo

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/hashtablez_sampler.h, строка 63 · prototype

```
absl::container_internal::HashtablezInfo::HashtablezInfo()
```

Комментарий исходника

```
Constructs the object but does not fill in any fields.
```

<a id="sym-2028780"></a>

## absl::container_internal::HashtablezInfo::~HashtablezInfo

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/hashtablez_sampler.h, строка 64 · prototype

```
absl::container_internal::HashtablezInfo::~HashtablezInfo()
```

Реализация для этой записи пока не установлена.

<a id="sym-2028781"></a>

## absl::container_internal::HashtablezInfo::HashtablezInfo

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/hashtablez_sampler.h, строка 65 · prototype

```
absl::container_internal::HashtablezInfo::HashtablezInfo(const HashtablezInfo &)
```

Явное объявление · строки 65–65

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2028782"></a>

## absl::container_internal::HashtablezInfo::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/hashtablez_sampler.h, строка 66 · prototype

```
HashtablezInfo & absl::container_internal::HashtablezInfo::operator =(const HashtablezInfo &)
```

Явное объявление · строки 66–66

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2028783"></a>

## absl::container_internal::HashtablezInfo::PrepareForSampling

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/hashtablez_sampler.h, строка 70 · prototype

```
void absl::container_internal::HashtablezInfo::PrepareForSampling(int64_t stride,size_t inline_element_size_value)
```

Комментарий исходника

```
Puts the object into a clean state, fills in the logically `const` members,
blocking for any readers that are currently sampling the object.
```

<a id="sym-2028784"></a>

## absl::container_internal::RecordRehashSlow

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/hashtablez_sampler.h, строка 98 · function

```
void absl::container_internal::RecordRehashSlow(HashtablezInfo * info,size_t total_probe_length)
```

AST · строки 98–111

```
99 Ветка препроцессора — #ifdef ABSL_INTERNAL_HAVE_SSE2
100   Обновляет total_probe_length операцией /= с 16
101   Ветка препроцессора — #else
102     Обновляет total_probe_length операцией /= с 8
104 Вызывает info->total_probe_length.store(total_probe_length, std::memory_order_relaxed)
105 Вызывает info->num_erases.store(0, std::memory_order_relaxed)
108 Вызывает info->num_rehashes.store( 1 + info->num_rehashes.load(std::memory_order_relaxed), std::memory_order_relaxed)
```

<a id="sym-2028785"></a>

## absl::container_internal::RecordReservationSlow

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/hashtablez_sampler.h, строка 113 · function

```
void absl::container_internal::RecordReservationSlow(HashtablezInfo * info,size_t target_capacity)
```

AST · строки 113–119

```
115 Вызывает info->max_reserve.store( (std::max)(info->max_reserve.load(std::memory_order_relaxed), target_capacity), std::memory_order_relaxed)
```

<a id="sym-2028786"></a>

## absl::container_internal::RecordClearedReservationSlow

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/hashtablez_sampler.h, строка 121 · function

```
void absl::container_internal::RecordClearedReservationSlow(HashtablezInfo * info)
```

Передаёт управление info->max_reserve.store с аргументами 0, std::memory_order_relaxed. Сам вызов записан как отдельная инструкция.

AST · строки 121–123

```
122 Вызывает info->max_reserve.store(0, std::memory_order_relaxed)
```

<a id="sym-2028787"></a>

## absl::container_internal::RecordStorageChangedSlow

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/hashtablez_sampler.h, строка 125 · function

```
void absl::container_internal::RecordStorageChangedSlow(HashtablezInfo * info,size_t size,size_t capacity)
```

AST · строки 125–134

```
127 Вызывает info->size.store(size, std::memory_order_relaxed)
128 Вызывает info->capacity.store(capacity, std::memory_order_relaxed)
129 Если (size == 0)
131   Вызывает info->total_probe_length.store(0, std::memory_order_relaxed)
132   Вызывает info->num_erases.store(0, std::memory_order_relaxed)
```

<a id="sym-2028788"></a>

## absl::container_internal::RecordInsertSlow

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/hashtablez_sampler.h, строка 136 · prototype

```
void absl::container_internal::RecordInsertSlow(HashtablezInfo * info,size_t hash,size_t distance_from_desired)
```

Реализация для этой записи пока не установлена.

<a id="sym-2028789"></a>

## absl::container_internal::RecordEraseSlow

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/hashtablez_sampler.h, строка 139 · function

```
void absl::container_internal::RecordEraseSlow(HashtablezInfo * info)
```

AST · строки 139–146

```
140 Вызывает info->size.fetch_sub(1, std::memory_order_relaxed)
143 Вызывает info->num_erases.store( 1 + info->num_erases.load(std::memory_order_relaxed), std::memory_order_relaxed)
```

<a id="sym-2028790"></a>

## absl::container_internal::SampleSlow

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/hashtablez_sampler.h, строка 155 · prototype

```
HashtablezInfo * absl::container_internal::SampleSlow(SamplingState & next_sample,size_t inline_element_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2028791"></a>

## absl::container_internal::UnsampleSlow

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/hashtablez_sampler.h, строка 157 · prototype

```
void absl::container_internal::UnsampleSlow(HashtablezInfo * info)
```

Реализация для этой записи пока не установлена.

<a id="sym-2028792"></a>

## absl::container_internal::HashtablezInfoHandle::HashtablezInfoHandle

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/hashtablez_sampler.h, строка 166 · function

```
absl::container_internal::HashtablezInfoHandle::HashtablezInfoHandle()
```

AST · строки 166–166

```
166 Инициализирует — : info_(nullptr)
166 Пустое тело функции.
```

<a id="sym-2028793"></a>

## absl::container_internal::HashtablezInfoHandle::HashtablezInfoHandle

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/hashtablez_sampler.h, строка 167 · function

```
absl::container_internal::HashtablezInfoHandle::HashtablezInfoHandle(HashtablezInfo * info)
```

AST · строки 167–167

```
167 Инициализирует — : info_(info)
167 Пустое тело функции.
```

<a id="sym-2028794"></a>

## absl::container_internal::HashtablezInfoHandle::~HashtablezInfoHandle

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/hashtablez_sampler.h, строка 168 · function

```
absl::container_internal::HashtablezInfoHandle::~HashtablezInfoHandle()
```

AST · строки 168–171

```
169 Если (ABSL_PREDICT_TRUE(info_ == nullptr))
169   Завершает вызов без значения
170 Вызывает UnsampleSlow(info_)
```

<a id="sym-2028795"></a>

## absl::container_internal::HashtablezInfoHandle::HashtablezInfoHandle

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/hashtablez_sampler.h, строка 173 · prototype

```
absl::container_internal::HashtablezInfoHandle::HashtablezInfoHandle(const HashtablezInfoHandle &)
```

Явное объявление · строки 173–173

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2028796"></a>

## absl::container_internal::HashtablezInfoHandle::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/hashtablez_sampler.h, строка 174 · prototype

```
HashtablezInfoHandle & absl::container_internal::HashtablezInfoHandle::operator =(const HashtablezInfoHandle &)
```

Явное объявление · строки 174–174

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2028797"></a>

## absl::container_internal::HashtablezInfoHandle::HashtablezInfoHandle

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/hashtablez_sampler.h, строка 176 · function

```
absl::container_internal::HashtablezInfoHandle::HashtablezInfoHandle(HashtablezInfoHandle && o)
```

AST · строки 176–177

```
177 Инициализирует — : info_(absl::exchange(o.info_, nullptr))
177 Пустое тело функции.
```

<a id="sym-2028798"></a>

## absl::container_internal::HashtablezInfoHandle::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/hashtablez_sampler.h, строка 178 · function

```
HashtablezInfoHandle & absl::container_internal::HashtablezInfoHandle::operator =(HashtablezInfoHandle && o)
```

Границы Ctags · строки 178–184

```
179 Если (ABSL_PREDICT_FALSE(info_ != nullptr))
180   Вызывает UnsampleSlow(info_)
182 Записывает в info_ значение absl::exchange(o.info_, nullptr)
183 Возвращает *this
```

<a id="sym-2028799"></a>

## absl::container_internal::HashtablezInfoHandle::RecordStorageChanged

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/hashtablez_sampler.h, строка 186 · function

```
void absl::container_internal::HashtablezInfoHandle::RecordStorageChanged(size_t size,size_t capacity)
```

AST · строки 186–189

```
187 Если (ABSL_PREDICT_TRUE(info_ == nullptr))
187   Завершает вызов без значения
188 Вызывает RecordStorageChangedSlow(info_, size, capacity)
```

<a id="sym-2028800"></a>

## absl::container_internal::HashtablezInfoHandle::RecordRehash

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/hashtablez_sampler.h, строка 191 · function

```
void absl::container_internal::HashtablezInfoHandle::RecordRehash(size_t total_probe_length)
```

AST · строки 191–194

```
192 Если (ABSL_PREDICT_TRUE(info_ == nullptr))
192   Завершает вызов без значения
193 Вызывает RecordRehashSlow(info_, total_probe_length)
```

<a id="sym-2028801"></a>

## absl::container_internal::HashtablezInfoHandle::RecordReservation

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/hashtablez_sampler.h, строка 196 · function

```
void absl::container_internal::HashtablezInfoHandle::RecordReservation(size_t target_capacity)
```

AST · строки 196–199

```
197 Если (ABSL_PREDICT_TRUE(info_ == nullptr))
197   Завершает вызов без значения
198 Вызывает RecordReservationSlow(info_, target_capacity)
```

<a id="sym-2028802"></a>

## absl::container_internal::HashtablezInfoHandle::RecordClearedReservation

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/hashtablez_sampler.h, строка 201 · function

```
void absl::container_internal::HashtablezInfoHandle::RecordClearedReservation()
```

AST · строки 201–204

```
202 Если (ABSL_PREDICT_TRUE(info_ == nullptr))
202   Завершает вызов без значения
203 Вызывает RecordClearedReservationSlow(info_)
```

<a id="sym-2028803"></a>

## absl::container_internal::HashtablezInfoHandle::RecordInsert

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/hashtablez_sampler.h, строка 206 · function

```
void absl::container_internal::HashtablezInfoHandle::RecordInsert(size_t hash,size_t distance_from_desired)
```

AST · строки 206–209

```
207 Если (ABSL_PREDICT_TRUE(info_ == nullptr))
207   Завершает вызов без значения
208 Вызывает RecordInsertSlow(info_, hash, distance_from_desired)
```

<a id="sym-2028804"></a>

## absl::container_internal::HashtablezInfoHandle::RecordErase

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/hashtablez_sampler.h, строка 211 · function

```
void absl::container_internal::HashtablezInfoHandle::RecordErase()
```

AST · строки 211–214

```
212 Если (ABSL_PREDICT_TRUE(info_ == nullptr))
212   Завершает вызов без значения
213 Вызывает RecordEraseSlow(info_)
```

<a id="sym-2028805"></a>

## absl::container_internal::swap

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/hashtablez_sampler.h, строка 216 · function

```
void absl::container_internal::swap(HashtablezInfoHandle & lhs,HashtablezInfoHandle & rhs)
```

Передаёт управление std::swap с аргументами lhs.info_, rhs.info_. Сам вызов записан как отдельная инструкция.

AST · строки 216–219

```
218 Вызывает std::swap(lhs.info_, rhs.info_)
```

<a id="sym-2028806"></a>

## absl::container_internal::HashtablezInfoHandle::HashtablezInfoHandle

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/hashtablez_sampler.h, строка 230 · prototype

```
absl::container_internal::HashtablezInfoHandle::HashtablezInfoHandle()
```

[Разбор связанной реализации](symbols-2029.md#sym-2028792)

<a id="sym-2028807"></a>

## absl::container_internal::HashtablezInfoHandle::HashtablezInfoHandle

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/hashtablez_sampler.h, строка 231 · function

```
absl::container_internal::HashtablezInfoHandle::HashtablezInfoHandle(std::nullptr_t)
```

AST · строки 231–231

```
231 Пустое тело функции.
```

<a id="sym-2028808"></a>

## absl::container_internal::HashtablezInfoHandle::RecordStorageChanged

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/hashtablez_sampler.h, строка 233 · function

```
void absl::container_internal::HashtablezInfoHandle::RecordStorageChanged(size_t,size_t)
```

AST · строки 233–233

```
233 Пустое тело функции.
```

<a id="sym-2028809"></a>

## absl::container_internal::HashtablezInfoHandle::RecordRehash

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/hashtablez_sampler.h, строка 234 · function

```
void absl::container_internal::HashtablezInfoHandle::RecordRehash(size_t)
```

AST · строки 234–234

```
234 Пустое тело функции.
```

<a id="sym-2028810"></a>

## absl::container_internal::HashtablezInfoHandle::RecordReservation

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/hashtablez_sampler.h, строка 235 · function

```
void absl::container_internal::HashtablezInfoHandle::RecordReservation(size_t)
```

AST · строки 235–235

```
235 Пустое тело функции.
```

<a id="sym-2028811"></a>

## absl::container_internal::HashtablezInfoHandle::RecordClearedReservation

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/hashtablez_sampler.h, строка 236 · function

```
void absl::container_internal::HashtablezInfoHandle::RecordClearedReservation()
```

AST · строки 236–236

```
236 Пустое тело функции.
```

<a id="sym-2028812"></a>

## absl::container_internal::HashtablezInfoHandle::RecordInsert

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/hashtablez_sampler.h, строка 237 · function

```
void absl::container_internal::HashtablezInfoHandle::RecordInsert(size_t,size_t)
```

AST · строки 237–237

```
237 Пустое тело функции.
```

<a id="sym-2028813"></a>

## absl::container_internal::HashtablezInfoHandle::RecordErase

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/hashtablez_sampler.h, строка 238 · function

```
void absl::container_internal::HashtablezInfoHandle::RecordErase()
```

AST · строки 238–238

```
238 Пустое тело функции.
```

<a id="sym-2028814"></a>

## absl::container_internal::swap

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/hashtablez_sampler.h, строка 240 · function

```
void absl::container_internal::swap(HashtablezInfoHandle &,HashtablezInfoHandle &)
```

AST · строки 240–241

```
241 Пустое тело функции.
```

<a id="sym-2028815"></a>

## absl::container_internal::Sample

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/hashtablez_sampler.h, строка 251 · function

```
HashtablezInfoHandle absl::container_internal::Sample(size_t inline_element_size ABSL_ATTRIBUTE_UNUSED)
```

AST · строки 251–262

```
253 Ветка препроцессора — #if defined(ABSL_INTERNAL_HASHTABLEZ_SAMPLE)
254   Если (ABSL_PREDICT_TRUE(--global_next_sample.next_sample > 0))
255     Возвращает HashtablezInfoHandle(nullptr)
257   Возвращает HashtablezInfoHandle( SampleSlow(global_next_sample, inline_element_size))
259   Ветка препроцессора — #else
260     Возвращает HashtablezInfoHandle(nullptr)
```

<a id="sym-2028816"></a>

## absl::container_internal::GlobalHashtablezSampler

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/hashtablez_sampler.h, строка 268 · prototype

```
HashtablezSampler & absl::container_internal::GlobalHashtablezSampler()
```

Комментарий исходника

```
Returns a global Sampler.
```

<a id="sym-2028817"></a>

## absl::container_internal::SetHashtablezConfigListener

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/hashtablez_sampler.h, строка 271 · prototype

```
void absl::container_internal::SetHashtablezConfigListener(HashtablezConfigListener l)
```

Реализация для этой записи пока не установлена.

<a id="sym-2028818"></a>

## absl::container_internal::IsHashtablezEnabled

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/hashtablez_sampler.h, строка 274 · prototype

```
bool absl::container_internal::IsHashtablezEnabled()
```

Комментарий исходника

```
Enables or disables sampling for Swiss tables.
```

<a id="sym-2028819"></a>

## absl::container_internal::SetHashtablezEnabled

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/hashtablez_sampler.h, строка 275 · prototype

```
void absl::container_internal::SetHashtablezEnabled(bool enabled)
```

Реализация для этой записи пока не установлена.

<a id="sym-2028820"></a>

## absl::container_internal::SetHashtablezEnabledInternal

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/hashtablez_sampler.h, строка 276 · prototype

```
void absl::container_internal::SetHashtablezEnabledInternal(bool enabled)
```

Реализация для этой записи пока не установлена.

<a id="sym-2028821"></a>

## absl::container_internal::GetHashtablezSampleParameter

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/hashtablez_sampler.h, строка 279 · prototype

```
int32_t absl::container_internal::GetHashtablezSampleParameter()
```

Комментарий исходника

```
Sets the rate at which Swiss tables will be sampled.
```

<a id="sym-2028822"></a>

## absl::container_internal::SetHashtablezSampleParameter

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/hashtablez_sampler.h, строка 280 · prototype

```
void absl::container_internal::SetHashtablezSampleParameter(int32_t rate)
```

Реализация для этой записи пока не установлена.

<a id="sym-2028823"></a>

## absl::container_internal::SetHashtablezSampleParameterInternal

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/hashtablez_sampler.h, строка 281 · prototype

```
void absl::container_internal::SetHashtablezSampleParameterInternal(int32_t rate)
```

Реализация для этой записи пока не установлена.

<a id="sym-2028824"></a>

## absl::container_internal::GetHashtablezMaxSamples

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/hashtablez_sampler.h, строка 284 · prototype

```
size_t absl::container_internal::GetHashtablezMaxSamples()
```

Комментарий исходника

```
Sets a soft max for the number of samples that will be kept.
```

<a id="sym-2028825"></a>

## absl::container_internal::SetHashtablezMaxSamples

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/hashtablez_sampler.h, строка 285 · prototype

```
void absl::container_internal::SetHashtablezMaxSamples(size_t max)
```

Реализация для этой записи пока не установлена.

<a id="sym-2028826"></a>

## absl::container_internal::SetHashtablezMaxSamplesInternal

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/hashtablez_sampler.h, строка 286 · prototype

```
void absl::container_internal::SetHashtablezMaxSamplesInternal(size_t max)
```

Реализация для этой записи пока не установлена.

<a id="sym-2028827"></a>

## absl::container_internal::ABSL_INTERNAL_C_SYMBOL

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/hashtablez_sampler.h, строка 293 · prototype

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

<a id="sym-2028828"></a>

## absl::inlined_vector_internal::DestroyAdapter::DestroyElements

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/inlined_vector.h, строка 107 · function

```
void absl::inlined_vector_internal::DestroyAdapter::DestroyElements(A & allocator,Pointer<A> destroy_first,SizeType<A> destroy_size)
```

AST · строки 107–113

```
109 Цикл — for (SizeType<A> i = destroy_size; i != 0;)
110   Операция — --i
111   Вызывает AllocatorTraits<A>::destroy(allocator, destroy_first + i)
```

<a id="sym-2028829"></a>

## absl::inlined_vector_internal::DestroyAdapter::DestroyElements

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/inlined_vector.h, строка 118 · function

```
void absl::inlined_vector_internal::DestroyAdapter::DestroyElements(A & allocator,Pointer<A> destroy_first,SizeType<A> destroy_size)
```

AST · строки 118–123

```
120 Вызывает static_cast<void>(allocator)
121 Вызывает static_cast<void>(destroy_first)
122 Вызывает static_cast<void>(destroy_size)
```

<a id="sym-2028830"></a>

## absl::inlined_vector_internal::MallocAdapter::Allocate

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/inlined_vector.h, строка 136 · function

```
Allocation<A> absl::inlined_vector_internal::MallocAdapter::Allocate(A & allocator,SizeType<A> requested_capacity)
```

AST · строки 136–139

```
137 Возвращает {AllocatorTraits<A>::allocate(allocator, requested_capacity), requested_capacity}
```

<a id="sym-2028831"></a>

## absl::inlined_vector_internal::MallocAdapter::Deallocate

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/inlined_vector.h, строка 141 · function

```
void absl::inlined_vector_internal::MallocAdapter::Deallocate(A & allocator,Pointer<A> pointer,SizeType<A> capacity)
```

AST · строки 141–144

```
143 Вызывает AllocatorTraits<A>::deallocate(allocator, pointer, capacity)
```

<a id="sym-2028832"></a>

## absl::inlined_vector_internal::ConstructElements

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/inlined_vector.h, строка 148 · function

```
void absl::inlined_vector_internal::ConstructElements(NoTypeDeduction<A> & allocator,Pointer<A> construct_first,ValueAdapter & values,SizeType<A> construct_size)
```

AST с фрагментами · строки 148–158

```
151 Цикл — for (SizeType<A> i = 0; i < construct_size; ++i)
152   Операция — ABSL_INTERNAL_TRY { values.ConstructNext(allocator, construct_first + i)
153 Операция — ABSL_INTERNAL_CATCH_ANY { DestroyAdapter<A>::DestroyElements(allocator, construct_first, i)
155 Операция — ABSL_INTERNAL_RETHROW
```

<a id="sym-2028833"></a>

## absl::inlined_vector_internal::AssignElements

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/inlined_vector.h, строка 161 · function

```
void absl::inlined_vector_internal::AssignElements(Pointer<A> assign_first,ValueAdapter & values,SizeType<A> assign_size)
```

AST · строки 161–166

```
163 Цикл — for (SizeType<A> i = 0; i < assign_size; ++i)
164   Вызывает values.AssignNext(assign_first + i)
```

<a id="sym-2028834"></a>

## absl::inlined_vector_internal::IteratorValueAdapter::IteratorValueAdapter

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/inlined_vector.h, строка 178 · function

```
absl::inlined_vector_internal::IteratorValueAdapter::IteratorValueAdapter(const Iterator & it)
```

AST · строки 178–178

```
178 Инициализирует — : it_(it)
178 Пустое тело функции.
```

<a id="sym-2028835"></a>

## absl::inlined_vector_internal::IteratorValueAdapter::ConstructNext

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/inlined_vector.h, строка 180 · function

```
void absl::inlined_vector_internal::IteratorValueAdapter::ConstructNext(A & allocator,Pointer<A> construct_at)
```

AST · строки 180–183

```
181 Вызывает AllocatorTraits<A>::construct(allocator, construct_at, *it_)
182 Операция — ++it_
```

<a id="sym-2028836"></a>

## absl::inlined_vector_internal::IteratorValueAdapter::AssignNext

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/inlined_vector.h, строка 185 · function

```
void absl::inlined_vector_internal::IteratorValueAdapter::AssignNext(Pointer<A> assign_at)
```

AST · строки 185–188

```
186 Записывает в *assign_at значение *it_
187 Операция — ++it_
```

<a id="sym-2028837"></a>

## absl::inlined_vector_internal::CopyValueAdapter::CopyValueAdapter

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/inlined_vector.h, строка 197 · function

```
absl::inlined_vector_internal::CopyValueAdapter::CopyValueAdapter(ConstPointer<A> p)
```

AST · строки 197–197

```
197 Инициализирует — : ptr_(p)
197 Пустое тело функции.
```

<a id="sym-2028838"></a>

## absl::inlined_vector_internal::CopyValueAdapter::ConstructNext

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/inlined_vector.h, строка 199 · function

```
void absl::inlined_vector_internal::CopyValueAdapter::ConstructNext(A & allocator,Pointer<A> construct_at)
```

AST · строки 199–201

```
200 Вызывает AllocatorTraits<A>::construct(allocator, construct_at, *ptr_)
```

<a id="sym-2028839"></a>

## absl::inlined_vector_internal::CopyValueAdapter::AssignNext

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/inlined_vector.h, строка 203 · function

```
void absl::inlined_vector_internal::CopyValueAdapter::AssignNext(Pointer<A> assign_at)
```

AST · строки 203–203

```
203 Записывает в *assign_at значение *ptr_
```

<a id="sym-2028840"></a>

## absl::inlined_vector_internal::DefaultValueAdapter::DefaultValueAdapter

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/inlined_vector.h, строка 212 · function

```
absl::inlined_vector_internal::DefaultValueAdapter::DefaultValueAdapter()
```

AST · строки 212–212

```
212 Пустое тело функции.
```

<a id="sym-2028841"></a>

## absl::inlined_vector_internal::DefaultValueAdapter::ConstructNext

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/inlined_vector.h, строка 214 · function

```
void absl::inlined_vector_internal::DefaultValueAdapter::ConstructNext(A & allocator,Pointer<A> construct_at)
```

AST · строки 214–216

```
215 Вызывает AllocatorTraits<A>::construct(allocator, construct_at)
```

<a id="sym-2028842"></a>

## absl::inlined_vector_internal::DefaultValueAdapter::AssignNext

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/inlined_vector.h, строка 218 · function

```
void absl::inlined_vector_internal::DefaultValueAdapter::AssignNext(Pointer<A> assign_at)
```

AST · строки 218–218

```
218 Записывает в *assign_at значение ValueType<A>()
```

<a id="sym-2028843"></a>

## absl::inlined_vector_internal::AllocationTransaction::AllocationTransaction

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/inlined_vector.h, строка 224 · function

```
absl::inlined_vector_internal::AllocationTransaction::AllocationTransaction(A & allocator)
```

AST · строки 224–225

```
225 Инициализирует — : allocator_data_(allocator, nullptr), capacity_(0)
225 Пустое тело функции.
```

<a id="sym-2028844"></a>

## absl::inlined_vector_internal::AllocationTransaction::~AllocationTransaction

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/inlined_vector.h, строка 227 · function

```
absl::inlined_vector_internal::AllocationTransaction::~AllocationTransaction()
```

AST · строки 227–231

```
228 Если (DidAllocate())
229   Вызывает MallocAdapter<A>::Deallocate(GetAllocator(), GetData(), GetCapacity())
```

<a id="sym-2028845"></a>

## absl::inlined_vector_internal::AllocationTransaction::AllocationTransaction

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/inlined_vector.h, строка 233 · prototype

```
absl::inlined_vector_internal::AllocationTransaction::AllocationTransaction(const AllocationTransaction &)
```

Явное объявление · строки 233–233

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2028846"></a>

## absl::inlined_vector_internal::AllocationTransaction::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/inlined_vector.h, строка 234 · prototype

```
void absl::inlined_vector_internal::AllocationTransaction::operator =(const AllocationTransaction &)
```

Явное объявление · строки 234–234

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2028847"></a>

## absl::inlined_vector_internal::AllocationTransaction::GetAllocator

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/inlined_vector.h, строка 236 · function

```
A & absl::inlined_vector_internal::AllocationTransaction::GetAllocator()
```

Границы Ctags · строки 236–236

```
236 Возвращает allocator_data_.template get<0>()
```

<a id="sym-2028848"></a>

## absl::inlined_vector_internal::AllocationTransaction::GetData

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/inlined_vector.h, строка 237 · function

```
Pointer<A> & absl::inlined_vector_internal::AllocationTransaction::GetData()
```

Границы Ctags · строки 237–237

```
237 Возвращает allocator_data_.template get<1>()
```

<a id="sym-2028849"></a>

## absl::inlined_vector_internal::AllocationTransaction::GetCapacity

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/inlined_vector.h, строка 238 · function

```
SizeType<A> & absl::inlined_vector_internal::AllocationTransaction::GetCapacity()
```

Границы Ctags · строки 238–238

```
238 Возвращает capacity_
```

<a id="sym-2028850"></a>

## absl::inlined_vector_internal::AllocationTransaction::DidAllocate

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/inlined_vector.h, строка 240 · function

```
bool absl::inlined_vector_internal::AllocationTransaction::DidAllocate()
```

AST · строки 240–240

```
240 Возвращает GetData() != nullptr
```

<a id="sym-2028851"></a>

## absl::inlined_vector_internal::AllocationTransaction::Allocate

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/inlined_vector.h, строка 242 · function

```
Pointer<A> absl::inlined_vector_internal::AllocationTransaction::Allocate(SizeType<A> requested_capacity)
```

AST · строки 242–248

```
243 Объявляет — Allocation<A> result = MallocAdapter<A>::Allocate(GetAllocator(), requested_capacity);
245 Записывает в GetData() значение result.data
246 Записывает в GetCapacity() значение result.capacity
247 Возвращает result.data
```

<a id="sym-2028852"></a>

## absl::inlined_vector_internal::AllocationTransaction::Release

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/inlined_vector.h, строка 250 · function

```
ABSL_MUST_USE_RESULT Allocation<A> absl::inlined_vector_internal::AllocationTransaction::Release()
```

AST · строки 250–254

```
251 Объявляет — Allocation<A> result = {GetData(), GetCapacity()};
252 Вызывает Reset()
253 Возвращает result
```

<a id="sym-2028853"></a>

## absl::inlined_vector_internal::AllocationTransaction::Reset

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/inlined_vector.h, строка 257 · function

```
void absl::inlined_vector_internal::AllocationTransaction::Reset()
```

AST · строки 257–260

```
258 Записывает в GetData() значение nullptr
259 Вложенное определение — GetCapacity() = 0;
```

<a id="sym-2028854"></a>

## absl::inlined_vector_internal::ConstructionTransaction::ConstructionTransaction

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/inlined_vector.h, строка 269 · function

```
absl::inlined_vector_internal::ConstructionTransaction::ConstructionTransaction(A & allocator)
```

AST · строки 269–270

```
270 Инициализирует — : allocator_data_(allocator, nullptr), size_(0)
270 Пустое тело функции.
```

<a id="sym-2028855"></a>

## absl::inlined_vector_internal::ConstructionTransaction::~ConstructionTransaction

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/inlined_vector.h, строка 272 · function

```
absl::inlined_vector_internal::ConstructionTransaction::~ConstructionTransaction()
```

AST · строки 272–276

```
273 Если (DidConstruct())
274   Вызывает DestroyAdapter<A>::DestroyElements(GetAllocator(), GetData(), GetSize())
```

<a id="sym-2028856"></a>

## absl::inlined_vector_internal::ConstructionTransaction::ConstructionTransaction

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/inlined_vector.h, строка 278 · prototype

```
absl::inlined_vector_internal::ConstructionTransaction::ConstructionTransaction(const ConstructionTransaction &)
```

Явное объявление · строки 278–278

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2028857"></a>

## absl::inlined_vector_internal::ConstructionTransaction::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/inlined_vector.h, строка 279 · prototype

```
void absl::inlined_vector_internal::ConstructionTransaction::operator =(const ConstructionTransaction &)
```

Явное объявление · строки 279–279

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2028858"></a>

## absl::inlined_vector_internal::ConstructionTransaction::GetAllocator

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/inlined_vector.h, строка 281 · function

```
A & absl::inlined_vector_internal::ConstructionTransaction::GetAllocator()
```

Границы Ctags · строки 281–281

```
281 Возвращает allocator_data_.template get<0>()
```

<a id="sym-2028859"></a>

## absl::inlined_vector_internal::ConstructionTransaction::GetData

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/inlined_vector.h, строка 282 · function

```
Pointer<A> & absl::inlined_vector_internal::ConstructionTransaction::GetData()
```

Границы Ctags · строки 282–282

```
282 Возвращает allocator_data_.template get<1>()
```

<a id="sym-2028860"></a>

## absl::inlined_vector_internal::ConstructionTransaction::GetSize

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/inlined_vector.h, строка 283 · function

```
SizeType<A> & absl::inlined_vector_internal::ConstructionTransaction::GetSize()
```

Границы Ctags · строки 283–283

```
283 Возвращает size_
```

<a id="sym-2028861"></a>

## absl::inlined_vector_internal::ConstructionTransaction::DidConstruct

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/inlined_vector.h, строка 285 · function

```
bool absl::inlined_vector_internal::ConstructionTransaction::DidConstruct()
```

AST · строки 285–285

```
285 Возвращает GetData() != nullptr
```

<a id="sym-2028862"></a>

## absl::inlined_vector_internal::ConstructionTransaction::Construct

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/inlined_vector.h, строка 287 · function

```
void absl::inlined_vector_internal::ConstructionTransaction::Construct(Pointer<A> data,ValueAdapter & values,SizeType<A> size)
```

AST · строки 287–291

```
288 Вызывает ConstructElements<A>(GetAllocator(), data, values, size)
289 Записывает в GetData() значение data
290 Записывает в GetSize() значение size
```

<a id="sym-2028863"></a>

## absl::inlined_vector_internal::ConstructionTransaction::Commit

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/inlined_vector.h, строка 292 · function

```
void absl::inlined_vector_internal::ConstructionTransaction::Commit()
```

AST · строки 292–295

```
293 Записывает в GetData() значение nullptr
294 Вложенное определение — GetSize() = 0;
```

<a id="sym-2028864"></a>

## absl::inlined_vector_internal::Storage::NextCapacity

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/inlined_vector.h, строка 319 · function

```
SizeType<A> absl::inlined_vector_internal::Storage::NextCapacity(SizeType<A> current_capacity)
```

AST · строки 319–321

```
320 Возвращает current_capacity * 2
```

<a id="sym-2028865"></a>

## absl::inlined_vector_internal::Storage::ComputeCapacity

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/inlined_vector.h, строка 323 · function

```
SizeType<A> absl::inlined_vector_internal::Storage::ComputeCapacity(SizeType<A> current_capacity,SizeType<A> requested_capacity)
```

AST · строки 323–326

```
325 Возвращает (std::max)(NextCapacity(current_capacity), requested_capacity)
```

<a id="sym-2028866"></a>

## absl::inlined_vector_internal::Storage::Storage

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/inlined_vector.h, строка 332 · function

```
absl::inlined_vector_internal::Storage::Storage()
```

AST · строки 332–332

```
332 Инициализирует — : metadata_(A(), /* size and is_allocated */ 0u)
332 Пустое тело функции.
```

<a id="sym-2028867"></a>

## absl::inlined_vector_internal::Storage::Storage

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/inlined_vector.h, строка 334 · function

```
absl::inlined_vector_internal::Storage::Storage(const A & allocator)
```

AST · строки 334–335

```
335 Инициализирует — : metadata_(allocator, /* size and is_allocated */ 0u)
335 Пустое тело функции.
```

<a id="sym-2028868"></a>

## absl::inlined_vector_internal::Storage::~Storage

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/inlined_vector.h, строка 337 · function

```
absl::inlined_vector_internal::Storage::~Storage()
```

AST · строки 337–346

```
338 Если (GetSizeAndIsAllocated() == 0)
340 Иначе
340   Если (IsMemcpyOk<A>::value)
342     Вызывает DeallocateIfAllocated()
343   Иначе
344     Вызывает DestroyContents()
```

<a id="sym-2028869"></a>

## absl::inlined_vector_internal::Storage::GetSizeAndIsAllocated

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/inlined_vector.h, строка 352 · function

```
SizeType<A> & absl::inlined_vector_internal::Storage::GetSizeAndIsAllocated()
```

Границы Ctags · строки 352–352

```
352 Возвращает metadata_.template get<1>()
```

<a id="sym-2028870"></a>

## absl::inlined_vector_internal::Storage::GetSizeAndIsAllocated

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/inlined_vector.h, строка 354 · function

```
const SizeType<A> & absl::inlined_vector_internal::Storage::GetSizeAndIsAllocated() const
```

Границы Ctags · строки 354–356

```
355 Возвращает metadata_.template get<1>()
```

<a id="sym-2028871"></a>

## absl::inlined_vector_internal::Storage::GetSize

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/inlined_vector.h, строка 358 · function

```
SizeType<A> absl::inlined_vector_internal::Storage::GetSize() const
```

AST · строки 358–358

```
358 Возвращает GetSizeAndIsAllocated() >> 1
```

<a id="sym-2028872"></a>

## absl::inlined_vector_internal::Storage::GetIsAllocated

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/inlined_vector.h, строка 360 · function

```
bool absl::inlined_vector_internal::Storage::GetIsAllocated() const
```

AST · строки 360–360

```
360 Возвращает GetSizeAndIsAllocated() & 1
```

<a id="sym-2028873"></a>

## absl::inlined_vector_internal::Storage::GetAllocatedData

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/inlined_vector.h, строка 362 · function

```
Pointer<A> absl::inlined_vector_internal::Storage::GetAllocatedData()
```

AST · строки 362–362

```
362 Возвращает data_.allocated.allocated_data
```

<a id="sym-2028874"></a>

## absl::inlined_vector_internal::Storage::GetAllocatedData

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/inlined_vector.h, строка 364 · function

```
ConstPointer<A> absl::inlined_vector_internal::Storage::GetAllocatedData() const
```

AST · строки 364–366

```
365 Возвращает data_.allocated.allocated_data
```

<a id="sym-2028875"></a>

## absl::inlined_vector_internal::Storage::GetInlinedData

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/inlined_vector.h, строка 368 · function

```
Pointer<A> absl::inlined_vector_internal::Storage::GetInlinedData()
```

AST · строки 368–371

```
369 Возвращает reinterpret_cast<Pointer<A>>( std::addressof(data_.inlined.inlined_data[0]))
```

<a id="sym-2028876"></a>

## absl::inlined_vector_internal::Storage::GetInlinedData

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/inlined_vector.h, строка 373 · function

```
ConstPointer<A> absl::inlined_vector_internal::Storage::GetInlinedData() const
```

AST · строки 373–376

```
374 Возвращает reinterpret_cast<ConstPointer<A>>( std::addressof(data_.inlined.inlined_data[0]))
```

<a id="sym-2028877"></a>

## absl::inlined_vector_internal::Storage::GetAllocatedCapacity

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/inlined_vector.h, строка 378 · function

```
SizeType<A> absl::inlined_vector_internal::Storage::GetAllocatedCapacity() const
```

AST · строки 378–380

```
379 Возвращает data_.allocated.allocated_capacity
```

<a id="sym-2028878"></a>

## absl::inlined_vector_internal::Storage::GetInlinedCapacity

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/inlined_vector.h, строка 382 · function

```
SizeType<A> absl::inlined_vector_internal::Storage::GetInlinedCapacity() const
```

AST · строки 382–382

```
382 Возвращает static_cast<SizeType<A>>(N)
```

<a id="sym-2028879"></a>

## absl::inlined_vector_internal::Storage::MakeStorageView

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/inlined_vector.h, строка 384 · function

```
StorageView<A> absl::inlined_vector_internal::Storage::MakeStorageView()
```

AST · строки 384–389

```
385 Возвращает GetIsAllocated() ? StorageView<A>{GetAllocatedData(), GetSize(), GetAllocatedCapacity()} : StorageView<A>{GetInlinedData(), GetSize(), GetInlinedCapacity()}
```

<a id="sym-2028880"></a>

## absl::inlined_vector_internal::Storage::GetAllocator

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/inlined_vector.h, строка 391 · function

```
A & absl::inlined_vector_internal::Storage::GetAllocator()
```

Границы Ctags · строки 391–391

```
391 Возвращает metadata_.template get<0>()
```

<a id="sym-2028881"></a>

## absl::inlined_vector_internal::Storage::GetAllocator

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/inlined_vector.h, строка 393 · function

```
const A & absl::inlined_vector_internal::Storage::GetAllocator() const
```

Границы Ctags · строки 393–393

```
393 Возвращает metadata_.template get<0>()
```

<a id="sym-2028882"></a>

## absl::inlined_vector_internal::Storage::InitFrom

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/inlined_vector.h, строка 399 · prototype

```
ABSL_ATTRIBUTE_NOINLINE void absl::inlined_vector_internal::Storage::InitFrom(const Storage & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-2028883"></a>

## absl::inlined_vector_internal::Storage::Initialize

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/inlined_vector.h, строка 402 · prototype

```
void absl::inlined_vector_internal::Storage::Initialize(ValueAdapter values,SizeType<A> new_size)
```

[Разбор связанной реализации](symbols-2029.md#sym-2028910)

<a id="sym-2028884"></a>

## absl::inlined_vector_internal::Storage::Assign

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/inlined_vector.h, строка 405 · prototype

```
void absl::inlined_vector_internal::Storage::Assign(ValueAdapter values,SizeType<A> new_size)
```

[Разбор связанной реализации](symbols-2029.md#sym-2028911)

<a id="sym-2028885"></a>

## absl::inlined_vector_internal::Storage::Resize

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/inlined_vector.h, строка 408 · prototype

```
void absl::inlined_vector_internal::Storage::Resize(ValueAdapter values,SizeType<A> new_size)
```

[Разбор связанной реализации](symbols-2029.md#sym-2028912)

<a id="sym-2028886"></a>

## absl::inlined_vector_internal::Storage::Insert

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/inlined_vector.h, строка 411 · prototype

```
Iterator<A> absl::inlined_vector_internal::Storage::Insert(ConstIterator<A> pos,ValueAdapter values,SizeType<A> insert_count)
```

[Разбор связанной реализации](symbols-2029.md#sym-2028913)

<a id="sym-2028887"></a>

## absl::inlined_vector_internal::Storage::EmplaceBack

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/inlined_vector.h, строка 415 · prototype

```
Reference<A> absl::inlined_vector_internal::Storage::EmplaceBack(Args &&...args)
```

[Разбор связанной реализации](symbols-2029.md#sym-2028914)

<a id="sym-2028888"></a>

## absl::inlined_vector_internal::Storage::Erase

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/inlined_vector.h, строка 417 · prototype

```
Iterator<A> absl::inlined_vector_internal::Storage::Erase(ConstIterator<A> from,ConstIterator<A> to)
```

[Разбор связанной реализации](symbols-2029.md#sym-2028916)

<a id="sym-2028889"></a>

## absl::inlined_vector_internal::Storage::Reserve

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/inlined_vector.h, строка 419 · prototype

```
void absl::inlined_vector_internal::Storage::Reserve(SizeType<A> requested_capacity)
```

[Разбор связанной реализации](symbols-2029.md#sym-2028917)

<a id="sym-2028890"></a>

## absl::inlined_vector_internal::Storage::ShrinkToFit

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/inlined_vector.h, строка 421 · prototype

```
void absl::inlined_vector_internal::Storage::ShrinkToFit()
```

[Разбор связанной реализации](symbols-2029.md#sym-2028918)

<a id="sym-2028891"></a>

## absl::inlined_vector_internal::Storage::Swap

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/inlined_vector.h, строка 423 · prototype

```
void absl::inlined_vector_internal::Storage::Swap(Storage * other_storage_ptr)
```

[Разбор связанной реализации](symbols-2029.md#sym-2028919)

<a id="sym-2028892"></a>

## absl::inlined_vector_internal::Storage::SetIsAllocated

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/inlined_vector.h, строка 425 · function

```
void absl::inlined_vector_internal::Storage::SetIsAllocated()
```

AST · строки 425–427

```
426 Обновляет GetSizeAndIsAllocated() операцией |= с static_cast<SizeType<A>>(1)
```

<a id="sym-2028893"></a>

## absl::inlined_vector_internal::Storage::UnsetIsAllocated

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/inlined_vector.h, строка 429 · function

```
void absl::inlined_vector_internal::Storage::UnsetIsAllocated()
```

AST · строки 429–431

```
430 Обновляет GetSizeAndIsAllocated() операцией &= с ((std::numeric_limits<SizeType<A>>::max)() - 1)
```

<a id="sym-2028894"></a>

## absl::inlined_vector_internal::Storage::SetSize

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/inlined_vector.h, строка 433 · function

```
void absl::inlined_vector_internal::Storage::SetSize(SizeType<A> size)
```

AST · строки 433–436

```
434 Записывает в GetSizeAndIsAllocated() значение (size << 1) | static_cast<SizeType<A>>(GetIsAllocated())
```

<a id="sym-2028895"></a>

## absl::inlined_vector_internal::Storage::SetAllocatedSize

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/inlined_vector.h, строка 438 · function

```
void absl::inlined_vector_internal::Storage::SetAllocatedSize(SizeType<A> size)
```

AST · строки 438–440

```
439 Записывает в GetSizeAndIsAllocated() значение (size << 1) | static_cast<SizeType<A>>(1)
```

<a id="sym-2028896"></a>

## absl::inlined_vector_internal::Storage::SetInlinedSize

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/inlined_vector.h, строка 442 · function

```
void absl::inlined_vector_internal::Storage::SetInlinedSize(SizeType<A> size)
```

AST · строки 442–444

```
443 Записывает в GetSizeAndIsAllocated() значение size << static_cast<SizeType<A>>(1)
```

<a id="sym-2028897"></a>

## absl::inlined_vector_internal::Storage::AddSize

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/inlined_vector.h, строка 446 · function

```
void absl::inlined_vector_internal::Storage::AddSize(SizeType<A> count)
```

AST · строки 446–448

```
447 Обновляет GetSizeAndIsAllocated() операцией += с count << static_cast<SizeType<A>>(1)
```

<a id="sym-2028898"></a>

## absl::inlined_vector_internal::Storage::SubtractSize

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/inlined_vector.h, строка 450 · function

```
void absl::inlined_vector_internal::Storage::SubtractSize(SizeType<A> count)
```

AST · строки 450–454

```
451 Вызывает ABSL_HARDENING_ASSERT(count <= GetSize())
453 Обновляет GetSizeAndIsAllocated() операцией -= с count << static_cast<SizeType<A>>(1)
```

<a id="sym-2028899"></a>

## absl::inlined_vector_internal::Storage::SetAllocation

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/inlined_vector.h, строка 456 · function

```
void absl::inlined_vector_internal::Storage::SetAllocation(Allocation<A> allocation)
```

AST · строки 456–459

```
457 Записывает в data_.allocated.allocated_data значение allocation.data
458 Записывает в data_.allocated.allocated_capacity значение allocation.capacity
```

<a id="sym-2028900"></a>

## absl::inlined_vector_internal::Storage::MemcpyFrom

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/inlined_vector.h, строка 461 · function

```
void absl::inlined_vector_internal::Storage::MemcpyFrom(const Storage & other_storage)
```

AST · строки 461–467

```
462 Вызывает ABSL_HARDENING_ASSERT(IsMemcpyOk<A>::value || other_storage.GetIsAllocated())
465 Записывает в GetSizeAndIsAllocated() значение other_storage.GetSizeAndIsAllocated()
466 Записывает в data_ значение other_storage.data_
```

<a id="sym-2028901"></a>

## absl::inlined_vector_internal::Storage::DeallocateIfAllocated

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/inlined_vector.h, строка 469 · function

```
void absl::inlined_vector_internal::Storage::DeallocateIfAllocated()
```

AST · строки 469–474

```
470 Если (GetIsAllocated())
471   Вызывает MallocAdapter<A>::Deallocate(GetAllocator(), GetAllocatedData(), GetAllocatedCapacity())
```

<a id="sym-2028902"></a>

## absl::inlined_vector_internal::Storage::DestroyContents

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/inlined_vector.h, строка 477 · prototype

```
ABSL_ATTRIBUTE_NOINLINE void absl::inlined_vector_internal::Storage::DestroyContents()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 344](symbols-2029.md#sym-2028868)

<a id="sym-2028903"></a>

## absl::inlined_vector_internal::Storage::SwapN

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/inlined_vector.h, строка 495 · prototype

```
void absl::inlined_vector_internal::Storage::SwapN(ElementwiseSwapPolicy,Storage * other,SizeType<A> n)
```

[Разбор связанной реализации](symbols-2029.md#sym-2028920)

<a id="sym-2028904"></a>

## absl::inlined_vector_internal::Storage::SwapN

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/inlined_vector.h, строка 496 · prototype

```
void absl::inlined_vector_internal::Storage::SwapN(ElementwiseConstructPolicy,Storage * other,SizeType<A> n)
```

[Разбор связанной реализации](symbols-2029.md#sym-2028921)

<a id="sym-2028905"></a>

## absl::inlined_vector_internal::Storage::SwapInlinedElements

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/inlined_vector.h, строка 498 · prototype

```
void absl::inlined_vector_internal::Storage::SwapInlinedElements(MemcpyPolicy,Storage * other)
```

[Разбор связанной реализации](symbols-2029.md#sym-2028922)

<a id="sym-2028906"></a>

## absl::inlined_vector_internal::Storage::SwapInlinedElements

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/inlined_vector.h, строка 500 · prototype

```
void absl::inlined_vector_internal::Storage::SwapInlinedElements(NotMemcpyPolicy,Storage * other)
```

[Разбор связанной реализации](symbols-2029.md#sym-2028923)

<a id="sym-2028907"></a>

## absl::inlined_vector_internal::Storage::EmplaceBackSlow

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/inlined_vector.h, строка 503 · prototype

```
ABSL_ATTRIBUTE_NOINLINE Reference<A> absl::inlined_vector_internal::Storage::EmplaceBackSlow(Args &&...args)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 771](symbols-2029.md#sym-2028914)

<a id="sym-2028908"></a>

## absl::inlined_vector_internal::Storage::DestroyContents

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/inlined_vector.h, строка 510 · function

```
void absl::inlined_vector_internal::Storage::DestroyContents()
```

AST · строки 510–514

```
511 Объявляет — Pointer<A> data = GetIsAllocated() ? GetAllocatedData() : GetInlinedData();
512 Вызывает DestroyAdapter<A>::DestroyElements(GetAllocator(), data, GetSize())
513 Вызывает DeallocateIfAllocated()
```

<a id="sym-2028909"></a>

## absl::inlined_vector_internal::Storage::InitFrom

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/inlined_vector.h, строка 517 · function

```
void absl::inlined_vector_internal::Storage::InitFrom(const Storage & other)
```

AST · строки 517–544

```
518 Объявляет — const SizeType<A> n = other.GetSize();
519 Вызывает ABSL_HARDENING_ASSERT(n > 0)
520 Объявляет — ConstPointer<A> src;
521 Объявляет — Pointer<A> dst;
522 Если (!other.GetIsAllocated())
523   Записывает в dst значение GetInlinedData()
524   Записывает в src значение other.GetInlinedData()
525 Иначе
529   Объявляет — SizeType<A> requested_capacity = ComputeCapacity(GetInlinedCapacity(), n);
530   Объявляет — Allocation<A> allocation = MallocAdapter<A>::Allocate(GetAllocator(), requested_capacity);
532   Вызывает SetAllocation(allocation)
533   Записывает в dst значение allocation.data
534   Записывает в src значение other.GetAllocatedData()
536 Если (IsMemcpyOk<A>::value)
537   Вызывает std::memcpy(reinterpret_cast<char*>(dst), reinterpret_cast<const char*>(src), n * sizeof(ValueType<A>))
539 Иначе
540   Объявляет — auto values = IteratorValueAdapter<A, ConstPointer<A>>(src);
541   Вызывает ConstructElements<A>(GetAllocator(), dst, values, n)
543 Записывает в GetSizeAndIsAllocated() значение other.GetSizeAndIsAllocated()
```

<a id="sym-2028910"></a>

## absl::inlined_vector_internal::Storage::Initialize

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/inlined_vector.h, строка 548 · function

```
void absl::inlined_vector_internal::Storage::Initialize(ValueAdapter values,SizeType<A> new_size)
```

AST · строки 548–576

```
551 Вызывает ABSL_HARDENING_ASSERT(!GetIsAllocated())
552 Вызывает ABSL_HARDENING_ASSERT(GetSize() == 0)
554 Объявляет — Pointer<A> construct_data;
555 Если (new_size > GetInlinedCapacity())
559   Объявляет — SizeType<A> requested_capacity = ComputeCapacity(GetInlinedCapacity(), new_size);
561   Объявляет — Allocation<A> allocation = MallocAdapter<A>::Allocate(GetAllocator(), requested_capacity);
563   Записывает в construct_data значение allocation.data
564   Вызывает SetAllocation(allocation)
565   Вызывает SetIsAllocated()
566 Иначе
567   Записывает в construct_data значение GetInlinedData()
570 Вызывает ConstructElements<A>(GetAllocator(), construct_data, values, new_size)
575 Вызывает AddSize(new_size)
```

<a id="sym-2028911"></a>

## absl::inlined_vector_internal::Storage::Assign

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/inlined_vector.h, строка 580 · function

```
void absl::inlined_vector_internal::Storage::Assign(ValueAdapter values,SizeType<A> new_size)
```

AST · строки 580–619

```
582 Объявляет — StorageView<A> storage_view = MakeStorageView();
584 Объявляет — AllocationTransaction<A> allocation_tx(GetAllocator());
586 Объявляет — absl::Span<ValueType<A>> assign_loop;
587 Объявляет — absl::Span<ValueType<A>> construct_loop;
588 Объявляет — absl::Span<ValueType<A>> destroy_loop;
590 Если (new_size > storage_view.capacity)
591   Объявляет — SizeType<A> requested_capacity = ComputeCapacity(storage_view.capacity, new_size);
593   Записывает в construct_loop значение {allocation_tx.Allocate(requested_capacity), new_size}
594   Записывает в destroy_loop значение {storage_view.data, storage_view.size}
595 Иначе
595   Если (new_size > storage_view.size)
596     Записывает в assign_loop значение {storage_view.data, storage_view.size}
597     Записывает в construct_loop значение {storage_view.data + storage_view.size, new_size - storage_view.size}
599   Иначе
600     Записывает в assign_loop значение {storage_view.data, new_size}
601     Записывает в destroy_loop значение {storage_view.data + new_size, storage_view.size - new_size}
604 Вызывает AssignElements<A>(assign_loop.data(), values, assign_loop.size())
606 Вызывает ConstructElements<A>(GetAllocator(), construct_loop.data(), values, construct_loop.size())
609 Вызывает DestroyAdapter<A>::DestroyElements(GetAllocator(), destroy_loop.data(), destroy_loop.size())
612 Если (allocation_tx.DidAllocate())
613   Вызывает DeallocateIfAllocated()
614   Вызывает SetAllocation(std::move(allocation_tx).Release())
615   Вызывает SetIsAllocated()
618 Вызывает SetSize(new_size)
```

<a id="sym-2028912"></a>

## absl::inlined_vector_internal::Storage::Resize

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/inlined_vector.h, строка 623 · function

```
void absl::inlined_vector_internal::Storage::Resize(ValueAdapter values,SizeType<A> new_size)
```

AST · строки 623–662

```
625 Объявляет — StorageView<A> storage_view = MakeStorageView();
626 Объявляет — Pointer<A> const base = storage_view.data;
627 Объявляет — const SizeType<A> size = storage_view.size;
628 Объявляет — A& alloc = GetAllocator();
629 Если (new_size <= size)
631   Вызывает DestroyAdapter<A>::DestroyElements(alloc, base + new_size, size - new_size)
632 Иначе
632   Если (new_size <= storage_view.capacity)
634     Вызывает ConstructElements<A>(alloc, base + size, values, new_size - size)
635   Иначе
643     Объявляет — AllocationTransaction<A> allocation_tx(alloc);
644     Объявляет — SizeType<A> requested_capacity = ComputeCapacity(storage_view.capacity, new_size);
646     Объявляет — Pointer<A> new_data = allocation_tx.Allocate(requested_capacity);
648     Объявляет — ConstructionTransaction<A> construction_tx(alloc);
649     Вызывает construction_tx.Construct(new_data + size, values, new_size - size)
651     Объявляет — IteratorValueAdapter<A, MoveIterator<A>> move_values( (MoveIterator<A>(base)));
653     Вызывает ConstructElements<A>(alloc, new_data, move_values, size)
655     Вызывает DestroyAdapter<A>::DestroyElements(alloc, base, size)
656     Вызывает std::move(construction_tx).Commit()
657     Вызывает DeallocateIfAllocated()
658     Вызывает SetAllocation(std::move(allocation_tx).Release())
659     Вызывает SetIsAllocated()
661 Вызывает SetSize(new_size)
```

<a id="sym-2028913"></a>

## absl::inlined_vector_internal::Storage::Insert

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/inlined_vector.h, строка 666 · function

```
Iterator<A> absl::inlined_vector_internal::Storage::Insert(ConstIterator<A> pos,ValueAdapter values,SizeType<A> insert_count)
```

AST · строки 666–755

```
668 Объявляет — StorageView<A> storage_view = MakeStorageView();
670 Объявляет — auto insert_index = static_cast<SizeType<A>>( std::distance(ConstIterator<A>(storage_view.data), pos));
672 Объявляет — SizeType<A> insert_end_index = insert_index + insert_count;
673 Объявляет — SizeType<A> new_size = storage_view.size + insert_count;
675 Если (new_size > storage_view.capacity)
676   Объявляет — AllocationTransaction<A> allocation_tx(GetAllocator());
677   Объявляет — ConstructionTransaction<A> construction_tx(GetAllocator());
678   Объявляет — ConstructionTransaction<A> move_construction_tx(GetAllocator());
680   Объявляет — IteratorValueAdapter<A, MoveIterator<A>> move_values( MoveIterator<A>(storage_view.data));
683   Объявляет — SizeType<A> requested_capacity = ComputeCapacity(storage_view.capacity, new_size);
685   Объявляет — Pointer<A> new_data = allocation_tx.Allocate(requested_capacity);
687   Вызывает construction_tx.Construct(new_data + insert_index, values, insert_count)
689   Вызывает move_construction_tx.Construct(new_data, move_values, insert_index)
691   Вызывает ConstructElements<A>(GetAllocator(), new_data + insert_end_index, move_values, storage_view.size - insert_index)
694   Вызывает DestroyAdapter<A>::DestroyElements(GetAllocator(), storage_view.data, storage_view.size)
697   Вызывает std::move(construction_tx).Commit()
698   Вызывает std::move(move_construction_tx).Commit()
699   Вызывает DeallocateIfAllocated()
700   Вызывает SetAllocation(std::move(allocation_tx).Release())
702   Вызывает SetAllocatedSize(new_size)
703   Возвращает Iterator<A>(new_data + insert_index)
704 Иначе
705   Объявляет — SizeType<A> move_construction_destination_index = (std::max)(insert_end_index, storage_view.size);
708   Объявляет — ConstructionTransaction<A> move_construction_tx(GetAllocator());
710   Объявляет — IteratorValueAdapter<A, MoveIterator<A>> move_construction_values( MoveIterator<A>(storage_view.data + (move_construction_destination_index - insert_count)));
713   Объявляет — absl::Span<ValueType<A>> move_construction = { storage_view.data + move_construction_destination_index, new_size - move_construction_destination_index};
717   Объявляет — Pointer<A> move_assignment_values = storage_view.data + insert_index;
718   Объявляет — absl::Span<ValueType<A>> move_assignment = { storage_view.data + insert_end_index, move_construction_destination_index - insert_end_index};
722   Объявляет — absl::Span<ValueType<A>> insert_assignment = {move_assignment_values, move_construction.size()};
725   Объявляет — absl::Span<ValueType<A>> insert_construction = { insert_assignment.data() + insert_assignment.size(), insert_count - insert_assignment.size()};
729   Вызывает move_construction_tx.Construct(move_construction.data(), move_construction_values, move_construction.size())
733   Цикл — for (Pointer<A> destination = move_assignment.data() + move_assignment.size(), last_destination = move_assignment.data(), source = move_assignment_values + move_assignment.size(); ;)
738     Операция — --destination
739     Операция — --source
740     Если (destination < last_destination)
740       Выходит из ближайшего цикла или switch — break;
741     Записывает в *destination значение std::move(*source)
744   Вызывает AssignElements<A>(insert_assignment.data(), values, insert_assignment.size())
747   Вызывает ConstructElements<A>(GetAllocator(), insert_construction.data(), values, insert_construction.size())
750   Вызывает std::move(move_construction_tx).Commit()
752   Вызывает AddSize(insert_count)
753   Возвращает Iterator<A>(storage_view.data + insert_index)
```

<a id="sym-2028914"></a>

## absl::inlined_vector_internal::Storage::EmplaceBack

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/inlined_vector.h, строка 759 · function

```
Reference<A> absl::inlined_vector_internal::Storage::EmplaceBack(Args &&...args)
```

AST · строки 759–772

```
760 Объявляет — StorageView<A> storage_view = MakeStorageView();
761 Объявляет — const SizeType<A> n = storage_view.size;
762 Если (ABSL_PREDICT_TRUE(n != storage_view.capacity))
764   Объявляет — Pointer<A> last_ptr = storage_view.data + n;
765   Вызывает AllocatorTraits<A>::construct(GetAllocator(), last_ptr, std::forward<Args>(args)...)
767   Вызывает AddSize(1)
768   Возвращает *last_ptr
771 Возвращает EmplaceBackSlow(std::forward<Args>(args)...)
```

<a id="sym-2028915"></a>

## absl::inlined_vector_internal::Storage::EmplaceBackSlow

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/inlined_vector.h, строка 776 · function

```
Reference<A> absl::inlined_vector_internal::Storage::EmplaceBackSlow(Args &&...args)
```

AST с фрагментами · строки 776–806

```
777 Объявляет — StorageView<A> storage_view = MakeStorageView();
778 Объявляет — AllocationTransaction<A> allocation_tx(GetAllocator());
779 Объявляет — IteratorValueAdapter<A, MoveIterator<A>> move_values( MoveIterator<A>(storage_view.data));
781 Объявляет — SizeType<A> requested_capacity = NextCapacity(storage_view.capacity);
782 Объявляет — Pointer<A> construct_data = allocation_tx.Allocate(requested_capacity);
783 Объявляет — Pointer<A> last_ptr = construct_data + storage_view.size;
786 Вызывает AllocatorTraits<A>::construct(GetAllocator(), last_ptr, std::forward<Args>(args)...)
789 Операция — ABSL_INTERNAL_TRY { ConstructElements<A>(GetAllocator(), allocation_tx.GetData(), move_values, storage_view.size)
```

<a id="sym-2028916"></a>

## absl::inlined_vector_internal::Storage::Erase

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/inlined_vector.h, строка 809 · function

```
Iterator<A> absl::inlined_vector_internal::Storage::Erase(ConstIterator<A> from,ConstIterator<A> to)
```

AST · строки 809–830

```
811 Объявляет — StorageView<A> storage_view = MakeStorageView();
813 Объявляет — auto erase_size = static_cast<SizeType<A>>(std::distance(from, to));
814 Объявляет — auto erase_index = static_cast<SizeType<A>>( std::distance(ConstIterator<A>(storage_view.data), from));
816 Объявляет — SizeType<A> erase_end_index = erase_index + erase_size;
818 Объявляет — IteratorValueAdapter<A, MoveIterator<A>> move_values( MoveIterator<A>(storage_view.data + erase_end_index));
821 Вызывает AssignElements<A>(storage_view.data + erase_index, move_values, storage_view.size - erase_end_index)
824 Вызывает DestroyAdapter<A>::DestroyElements( GetAllocator(), storage_view.data + (storage_view.size - erase_size), erase_size)
828 Вызывает SubtractSize(erase_size)
829 Возвращает Iterator<A>(storage_view.data + erase_index)
```

<a id="sym-2028917"></a>

## absl::inlined_vector_internal::Storage::Reserve

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/inlined_vector.h, строка 833 · function

```
void absl::inlined_vector_internal::Storage::Reserve(SizeType<A> requested_capacity)
```

AST · строки 833–856

```
834 Объявляет — StorageView<A> storage_view = MakeStorageView();
836 Если (ABSL_PREDICT_FALSE(requested_capacity <= storage_view.capacity))
836   Завершает вызов без значения
838 Объявляет — AllocationTransaction<A> allocation_tx(GetAllocator());
840 Объявляет — IteratorValueAdapter<A, MoveIterator<A>> move_values( MoveIterator<A>(storage_view.data));
843 Объявляет — SizeType<A> new_requested_capacity = ComputeCapacity(storage_view.capacity, requested_capacity);
845 Объявляет — Pointer<A> new_data = allocation_tx.Allocate(new_requested_capacity);
847 Вызывает ConstructElements<A>(GetAllocator(), new_data, move_values, storage_view.size)
850 Вызывает DestroyAdapter<A>::DestroyElements(GetAllocator(), storage_view.data, storage_view.size)
853 Вызывает DeallocateIfAllocated()
854 Вызывает SetAllocation(std::move(allocation_tx).Release())
855 Вызывает SetIsAllocated()
```

<a id="sym-2028918"></a>

## absl::inlined_vector_internal::Storage::ShrinkToFit

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/inlined_vector.h, строка 859 · function

```
void absl::inlined_vector_internal::Storage::ShrinkToFit()
```

AST с фрагментами · строки 859–905

```
861 Вызывает ABSL_HARDENING_ASSERT(GetIsAllocated())
863 Объявляет — StorageView<A> storage_view{GetAllocatedData(), GetSize(), GetAllocatedCapacity()};
866 Если (ABSL_PREDICT_FALSE(storage_view.size == storage_view.capacity))
866   Завершает вызов без значения
868 Объявляет — AllocationTransaction<A> allocation_tx(GetAllocator());
870 Объявляет — IteratorValueAdapter<A, MoveIterator<A>> move_values( MoveIterator<A>(storage_view.data));
873 Объявляет — Pointer<A> construct_data;
874 Если (storage_view.size > GetInlinedCapacity())
875   Объявляет — SizeType<A> requested_capacity = storage_view.size;
876   Записывает в construct_data значение allocation_tx.Allocate(requested_capacity)
877   Если (allocation_tx.GetCapacity() >= storage_view.capacity)
879     Завершает вызов без значения
881 Иначе
882   Записывает в construct_data значение GetInlinedData()
885 Операция — ABSL_INTERNAL_TRY { ConstructElements<A>(GetAllocator(), construct_data, move_values, storage_view.size)
```

<a id="sym-2028919"></a>

## absl::inlined_vector_internal::Storage::Swap

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/inlined_vector.h, строка 908 · function

```
void absl::inlined_vector_internal::Storage::Swap(Storage * other_storage_ptr)
```

AST с фрагментами · строки 908–949

```
909 Объявляет — using std::swap;
910 Вызывает ABSL_HARDENING_ASSERT(this != other_storage_ptr)
912 Если (GetIsAllocated() && other_storage_ptr->GetIsAllocated())
913   Вызывает swap(data_.allocated, other_storage_ptr->data_.allocated)
914 Иначе
914   Если (!GetIsAllocated() && !other_storage_ptr->GetIsAllocated())
915     Вызывает SwapInlinedElements(SwapPolicy{}, other_storage_ptr)
916   Иначе
917     Объявляет — Storage* allocated_ptr = this;
918     Объявляет — Storage* inlined_ptr = other_storage_ptr;
919     Если (!allocated_ptr->GetIsAllocated())
919       Вызывает swap(allocated_ptr, inlined_ptr)
921     Объявляет — StorageView<A> allocated_storage_view{ allocated_ptr->GetAllocatedData(), allocated_ptr->GetSize(), allocated_ptr->GetAllocatedCapacity()};
925     Объявляет — IteratorValueAdapter<A, MoveIterator<A>> move_values( MoveIterator<A>(inlined_ptr->GetInlinedData()));
928     Операция — ABSL_INTERNAL_TRY { ConstructElements<A>(inlined_ptr->GetAllocator(), allocated_ptr->GetInlinedData(), move_values, inlined_ptr->GetSize())
933 Операция — ABSL_INTERNAL_CATCH_ANY { allocated_ptr->SetAllocation(Allocation<A>{ allocated_storage_view.data, allocated_storage_view.capacity})
936 Операция — ABSL_INTERNAL_RETHROW
```

<a id="sym-2028920"></a>

## absl::inlined_vector_internal::Storage::SwapN

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/inlined_vector.h, строка 952 · function

```
void absl::inlined_vector_internal::Storage::SwapN(ElementwiseSwapPolicy,Storage * other,SizeType<A> n)
```

AST · строки 952–956

```
954 Вызывает std::swap_ranges(GetInlinedData(), GetInlinedData() + n, other->GetInlinedData())
```

<a id="sym-2028921"></a>

## absl::inlined_vector_internal::Storage::SwapN

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/inlined_vector.h, строка 959 · function

```
void absl::inlined_vector_internal::Storage::SwapN(ElementwiseConstructPolicy,Storage * other,SizeType<A> n)
```

AST · строки 959–975

```
961 Объявляет — Pointer<A> a = GetInlinedData();
962 Объявляет — Pointer<A> b = other->GetInlinedData();
964 Объявляет — A& allocator_a = GetAllocator();
965 Объявляет — A& allocator_b = other->GetAllocator();
966 Цикл — for (SizeType<A> i = 0; i < n; ++i, ++a, ++b)
967   Объявляет — ValueType<A> tmp(std::move(*a));
969   Вызывает AllocatorTraits<A>::destroy(allocator_a, a)
970   Вызывает AllocatorTraits<A>::construct(allocator_b, a, std::move(*b))
972   Вызывает AllocatorTraits<A>::destroy(allocator_b, b)
973   Вызывает AllocatorTraits<A>::construct(allocator_a, b, std::move(tmp))
```

<a id="sym-2028922"></a>

## absl::inlined_vector_internal::Storage::SwapInlinedElements

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/inlined_vector.h, строка 978 · function

```
void absl::inlined_vector_internal::Storage::SwapInlinedElements(MemcpyPolicy,Storage * other)
```

AST · строки 978–982

```
979 Объявляет — Data tmp = data_;
980 Записывает в data_ значение other->data_
981 Записывает в other->data_ значение tmp
```

<a id="sym-2028923"></a>

## absl::inlined_vector_internal::Storage::SwapInlinedElements

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/inlined_vector.h, строка 986 · function

```
void absl::inlined_vector_internal::Storage::SwapInlinedElements(NotMemcpyPolicy policy,Storage * other)
```

AST · строки 986–1011

```
991 Объявляет — Storage* small_ptr = this;
992 Объявляет — Storage* large_ptr = other;
993 Если (small_ptr->GetSize() > large_ptr->GetSize())
994   Вызывает std::swap(small_ptr, large_ptr)
997 Объявляет — auto small_size = small_ptr->GetSize();
998 Объявляет — auto diff = large_ptr->GetSize() - small_size;
999 Вызывает SwapN(policy, other, small_size)
1001 Объявляет — IteratorValueAdapter<A, MoveIterator<A>> move_values( MoveIterator<A>(large_ptr->GetInlinedData() + small_size));
1004 Вызывает ConstructElements<A>(large_ptr->GetAllocator(), small_ptr->GetInlinedData() + small_size, move_values, diff)
1008 Вызывает DestroyAdapter<A>::DestroyElements(large_ptr->GetAllocator(), large_ptr->GetInlinedData() + small_size, diff)
```

<a id="sym-2028924"></a>

## absl::container_internal::internal_layout::adl_barrier::Find

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/layout.h, строка 269 · function

```
size_t absl::container_internal::internal_layout::adl_barrier::Find(Needle,Needle,Ts...)
```

AST · строки 269–272

```
270 Операция — static_assert(!Contains<Needle, Ts...>(), "Duplicate element type");
271 Возвращает 0
```

<a id="sym-2028925"></a>

## absl::container_internal::internal_layout::adl_barrier::Find

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/layout.h, строка 275 · function

```
size_t absl::container_internal::internal_layout::adl_barrier::Find(Needle,T,Ts...)
```

AST · строки 275–277

```
276 Возвращает adl_barrier::Find(Needle(), Ts()...) + 1
```

<a id="sym-2028926"></a>

## absl::container_internal::internal_layout::adl_barrier::IsPow2

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/layout.h, строка 279 · function

```
bool absl::container_internal::internal_layout::adl_barrier::IsPow2(size_t n)
```

AST · строки 279–279

```
279 Возвращает !(n & (n - 1))
```

<a id="sym-2028927"></a>

## absl::container_internal::internal_layout::adl_barrier::Align

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/layout.h, строка 283 · function

```
size_t absl::container_internal::internal_layout::adl_barrier::Align(size_t n,size_t m)
```

AST · строки 283–283

```
283 Возвращает (n + m - 1) & ~(m - 1)
```

<a id="sym-2028928"></a>

## absl::container_internal::internal_layout::adl_barrier::Min

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/layout.h, строка 285 · function

```
size_t absl::container_internal::internal_layout::adl_barrier::Min(size_t a,size_t b)
```

AST · строки 285–285

```
285 Возвращает b < a ? b : a
```

<a id="sym-2028929"></a>

## absl::container_internal::internal_layout::adl_barrier::Max

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/layout.h, строка 287 · function

```
size_t absl::container_internal::internal_layout::adl_barrier::Max(size_t a)
```

AST · строки 287–287

```
287 Возвращает a
```

<a id="sym-2028930"></a>

## absl::container_internal::internal_layout::adl_barrier::Max

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/layout.h, строка 290 · function

```
size_t absl::container_internal::internal_layout::adl_barrier::Max(size_t a,size_t b,Ts...rest)
```

Возвращает результат adl_barrier::Max с аргументами b < a ? a : b, rest.... Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 290–292

```
291 Возвращает adl_barrier::Max(b < a ? a : b, rest...)
```

<a id="sym-2028931"></a>

## absl::container_internal::internal_layout::adl_barrier::TypeName

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/layout.h, строка 295 · function

```
std::string absl::container_internal::internal_layout::adl_barrier::TypeName()
```

AST · строки 295–311

```
296 Объявляет — std::string out;
297 Объявляет — int status = 0;
298 Объявляет — char* demangled = nullptr;
299 Ветка препроцессора — #ifdef ABSL_INTERNAL_HAS_CXA_DEMANGLE
300   Записывает в demangled значение abi::__cxa_demangle(typeid(T).name(), nullptr, nullptr, &status)
302 Если (status == 0 && demangled != nullptr)
303   Вызывает absl::StrAppend(&out, "<", demangled, ">")
304   Вызывает free(demangled)
305 Иначе
306   Ветка препроцессора — #if defined(__GXX_RTTI) || defined(_CPPRTTI)
307     Вызывает absl::StrAppend(&out, "<", typeid(T).name(), ">")
310 Возвращает out
```

<a id="sym-2028932"></a>

## absl::container_internal::internal_layout::LayoutImpl::ElementIndex

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/layout.h, строка 362 · function

```
size_t absl::container_internal::internal_layout::LayoutImpl::ElementIndex()
```

AST · строки 362–367

```
363 Операция — static_assert(Contains<Type<T>, Type<typename Type<Elements>::type>...>(), "Type not found");
365 Возвращает adl_barrier::Find(Type<T>(), Type<typename Type<Elements>::type>()...)
```

<a id="sym-2028933"></a>

## absl::container_internal::internal_layout::LayoutImpl::LayoutImpl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/layout.h, строка 381 · function

```
absl::container_internal::internal_layout::LayoutImpl::LayoutImpl(IntToSize<SizeSeq>...sizes)
```

AST · строки 381–382

```
382 Инициализирует — : size_{sizes...}
382 Пустое тело функции.
```

<a id="sym-2028934"></a>

## absl::container_internal::internal_layout::LayoutImpl::Alignment

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/layout.h, строка 386 · function

```
size_t absl::container_internal::internal_layout::LayoutImpl::Alignment()
```

Возвращает результат adl_barrier::Max с аргументами AlignOf<Elements>::value.... Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 386–388

```
387 Возвращает adl_barrier::Max(AlignOf<Elements>::value...)
```

<a id="sym-2028935"></a>

## absl::container_internal::internal_layout::LayoutImpl::Offset

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/layout.h, строка 399 · function

```
size_t absl::container_internal::internal_layout::LayoutImpl::Offset() const
```

AST · строки 399–401

```
400 Возвращает 0
```

<a id="sym-2028936"></a>

## absl::container_internal::internal_layout::LayoutImpl::Offset

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/layout.h, строка 404 · function

```
size_t absl::container_internal::internal_layout::LayoutImpl::Offset() const
```

AST · строки 404–409

```
405 Операция — static_assert(N < NumOffsets, "Index out of bounds");
406 Возвращает adl_barrier::Align( Offset<N - 1>() + SizeOf<ElementType<N - 1>>::value * size_[N - 1], ElementAlignment<N>::value)
```

<a id="sym-2028937"></a>

## absl::container_internal::internal_layout::LayoutImpl::Offset

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/layout.h, строка 420 · function

```
size_t absl::container_internal::internal_layout::LayoutImpl::Offset() const
```

AST · строки 420–422

```
421 Возвращает Offset<ElementIndex<T>()>()
```

<a id="sym-2028938"></a>

## absl::container_internal::internal_layout::LayoutImpl::Offsets

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/layout.h, строка 425 · function

```
std::array<size_t,NumOffsets> absl::container_internal::internal_layout::LayoutImpl::Offsets() const
```

AST · строки 425–427

```
426 Возвращает {{Offset<OffsetSeq>()...}}
```

<a id="sym-2028939"></a>

## absl::container_internal::internal_layout::LayoutImpl::Size

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/layout.h, строка 439 · function

```
size_t absl::container_internal::internal_layout::LayoutImpl::Size() const
```

AST · строки 439–442

```
440 Операция — static_assert(N < NumSizes, "Index out of bounds");
441 Возвращает size_[N]
```

<a id="sym-2028940"></a>

## absl::container_internal::internal_layout::LayoutImpl::Size

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/layout.h, строка 453 · function

```
size_t absl::container_internal::internal_layout::LayoutImpl::Size() const
```

AST · строки 453–455

```
454 Возвращает Size<ElementIndex<T>()>()
```

<a id="sym-2028941"></a>

## absl::container_internal::internal_layout::LayoutImpl::Sizes

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/layout.h, строка 458 · function

```
std::array<size_t,NumSizes> absl::container_internal::internal_layout::LayoutImpl::Sizes() const
```

AST · строки 458–460

```
459 Возвращает {{Size<SizeSeq>()...}}
```

<a id="sym-2028942"></a>

## absl::container_internal::internal_layout::LayoutImpl::Pointer

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/layout.h, строка 475 · function

```
CopyConst<Char,ElementType<N>> * absl::container_internal::internal_layout::LayoutImpl::Pointer(Char * p) const
```

AST · строки 475–485

```
476 Операция — using C = typename std::remove_const<Char>::type;
477 Операция — static_assert( std::is_same<C, char>() || std::is_same<C, unsigned char>() || std::is_same<C, signed char>(), "The argument must be a pointer to [const] [signed|unsigned] char");
481 Объявляет — constexpr size_t alignment = Alignment();
482 Операция — (void)alignment
483 Вызывает assert(reinterpret_cast<uintptr_t>(p) % alignment == 0)
484 Возвращает reinterpret_cast<CopyConst<Char, ElementType<N>>*>(p + Offset<N>())
```

<a id="sym-2028943"></a>

## absl::container_internal::internal_layout::LayoutImpl::Pointer

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/layout.h, строка 501 · function

```
CopyConst<Char,T> * absl::container_internal::internal_layout::LayoutImpl::Pointer(Char * p) const
```

AST · строки 501–503

```
502 Возвращает Pointer<ElementIndex<T>()>(p)
```

<a id="sym-2028944"></a>

## absl::container_internal::internal_layout::LayoutImpl::Pointers

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/layout.h, строка 524 · function

```
std::tuple<CopyConst<Char,typename std::tuple_element<OffsetSeq,ElementTypes>::type> * ...> absl::container_internal::internal_layout::LayoutImpl::Pointers(Char * p) const
```

AST · строки 524–527

```
525 Возвращает std::tuple<CopyConst<Char, ElementType<OffsetSeq>>*...>( Pointer<OffsetSeq>(p)...)
```

<a id="sym-2028945"></a>

## absl::container_internal::internal_layout::LayoutImpl::Slice

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/layout.h, строка 542 · function

```
SliceType<CopyConst<Char,ElementType<N>>> absl::container_internal::internal_layout::LayoutImpl::Slice(Char * p) const
```

AST · строки 542–544

```
543 Возвращает SliceType<CopyConst<Char, ElementType<N>>>(Pointer<N>(p), Size<N>())
```

<a id="sym-2028946"></a>

## absl::container_internal::internal_layout::LayoutImpl::Slice

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/layout.h, строка 559 · function

```
SliceType<CopyConst<Char,T>> absl::container_internal::internal_layout::LayoutImpl::Slice(Char * p) const
```

AST · строки 559–561

```
560 Возвращает Slice<ElementIndex<T>()>(p)
```

<a id="sym-2028947"></a>

## absl::container_internal::internal_layout::LayoutImpl::Slices

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/layout.h, строка 582 · function

```
std::tuple<SliceType<CopyConst<Char,typename std::tuple_element<SizeSeq,ElementTypes>::type>>...> absl::container_internal::internal_layout::LayoutImpl::Slices(Char * p) const
```

AST · строки 582–588

```
585 Операция — (void)p
586 Возвращает std::tuple<SliceType<CopyConst<Char, ElementType<SizeSeq>>>...>( Slice<SizeSeq>(p)...)
```

<a id="sym-2028948"></a>

## absl::container_internal::internal_layout::LayoutImpl::AllocSize

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/layout.h, строка 597 · function

```
size_t absl::container_internal::internal_layout::LayoutImpl::AllocSize() const
```

AST · строки 597–601

```
598 Операция — static_assert(NumTypes == NumSizes, "You must specify sizes of all fields");
599 Возвращает Offset<NumTypes - 1>() + SizeOf<ElementType<NumTypes - 1>>::value * size_[NumTypes - 1]
```

<a id="sym-2028949"></a>

## absl::container_internal::internal_layout::LayoutImpl::PoisonPadding

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/layout.h, строка 611 · function

```
void absl::container_internal::internal_layout::LayoutImpl::PoisonPadding(const Char * p) const
```

AST · строки 611–613

```
612 Вызывает Pointer<0>(p)
```

<a id="sym-2028950"></a>

## absl::container_internal::internal_layout::LayoutImpl::PoisonPadding

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/layout.h, строка 616 · function

```
void absl::container_internal::internal_layout::LayoutImpl::PoisonPadding(const Char * p) const
```

AST · строки 616–628

```
617 Операция — static_assert(N < NumOffsets, "Index out of bounds");
618 Операция — (void)p
619 Ветка препроцессора — #ifdef ABSL_HAVE_ADDRESS_SANITIZER
620   Вызывает PoisonPadding<Char, N - 1>(p)
622   Если (ElementAlignment<N - 1>::value % ElementAlignment<N>::value)
623     Объявляет — size_t start = Offset<N - 1>() + SizeOf<ElementType<N - 1>>::value * size_[N - 1];
625     Вызывает ASAN_POISON_MEMORY_REGION(p + start, Offset<N>() - start)
```

<a id="sym-2028951"></a>

## absl::container_internal::internal_layout::LayoutImpl::DebugString

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/layout.h, строка 646 · function

```
std::string absl::container_internal::internal_layout::LayoutImpl::DebugString() const
```

AST · строки 646–663

```
647 Объявляет — const auto offsets = Offsets();
648 Объявляет — const size_t sizes[] = {SizeOf<ElementType<OffsetSeq>>::value...};
649 Объявляет — const std::string types[] = { adl_barrier::TypeName<ElementType<OffsetSeq>>()...};
651 Объявляет — std::string res = absl::StrCat("@0", types[0], "(", sizes[0], ")");
652 Цикл — for (size_t i = 0; i != NumOffsets - 1; ++i)
653   Вызывает absl::StrAppend(&res, "[", size_[i], "]; @", offsets[i + 1], types[i + 1], "(", sizes[i + 1], ")")
658 Объявляет — int last = static_cast<int>(NumSizes) - 1;
659 Если (NumTypes == NumSizes && last >= 0)
660   Вызывает absl::StrAppend(&res, "[", size_[last], "]")
662 Возвращает res
```

<a id="sym-2028952"></a>

## absl::container_internal::Layout::Partial

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/layout.h, строка 722 · function

```
PartialType<sizeof...(Sizes)> absl::container_internal::Layout::Partial(Sizes &&...sizes)
```

AST · строки 722–725

```
723 Операция — static_assert(sizeof...(Sizes) <= sizeof...(Ts), "");
724 Возвращает PartialType<sizeof...(Sizes)>(absl::forward<Sizes>(sizes)...)
```

<a id="sym-2028953"></a>

## absl::container_internal::Layout::Layout

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/layout.h, строка 735 · function

```
absl::container_internal::Layout::Layout(internal_layout::TypeToSize<Ts>...sizes)
```

AST · строки 735–736

```
736 Инициализирует — : internal_layout::LayoutType<sizeof...(Ts), Ts...>(sizes...)
736 Пустое тело функции.
```

<a id="sym-2028954"></a>

## absl::container_internal::node_slot_policy::construct

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/node_slot_policy.h, строка 56 · function

```
void absl::container_internal::node_slot_policy::construct(Alloc * alloc,slot_type * slot,Args &&...args)
```

AST · строки 56–58

```
57 Записывает в *slot значение Policy::new_element(alloc, std::forward<Args>(args)...)
```

<a id="sym-2028955"></a>

## absl::container_internal::node_slot_policy::destroy

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/node_slot_policy.h, строка 61 · function

```
void absl::container_internal::node_slot_policy::destroy(Alloc * alloc,slot_type * slot)
```

Передаёт управление Policy::delete_element с аргументами alloc, *slot. Сам вызов записан как отдельная инструкция.

AST · строки 61–63

```
62 Вызывает Policy::delete_element(alloc, *slot)
```

<a id="sym-2028956"></a>

## absl::container_internal::node_slot_policy::transfer

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/node_slot_policy.h, строка 66 · function

```
void absl::container_internal::node_slot_policy::transfer(Alloc *,slot_type * new_slot,slot_type * old_slot)
```

AST · строки 66–68

```
67 Записывает в *new_slot значение *old_slot
```

<a id="sym-2028957"></a>

## absl::container_internal::node_slot_policy::space_used

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/node_slot_policy.h, строка 70 · function

```
size_t absl::container_internal::node_slot_policy::space_used(const slot_type * slot)
```

AST · строки 70–73

```
71 Если (slot == nullptr)
71   Возвращает Policy::element_space_used(nullptr)
72 Возвращает Policy::element_space_used(*slot)
```

<a id="sym-2028958"></a>

## absl::container_internal::node_slot_policy::element

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/node_slot_policy.h, строка 75 · function

```
Reference absl::container_internal::node_slot_policy::element(slot_type * slot)
```

AST · строки 75–75

```
75 Возвращает **slot
```

<a id="sym-2028959"></a>

## absl::container_internal::node_slot_policy::value

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/node_slot_policy.h, строка 78 · function

```
decltype(P::value (elem)) absl::container_internal::node_slot_policy::value(T * elem)
```

Возвращает результат P::value с аргументами elem. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–80

```
79 Возвращает P::value(elem)
```

<a id="sym-2028960"></a>

## absl::container_internal::node_slot_policy::apply

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/node_slot_policy.h, строка 83 · function

```
decltype(P::apply (std::forward<Ts> (ts)...)) absl::container_internal::node_slot_policy::apply(Ts &&...ts)
```

AST · строки 83–85

```
84 Возвращает P::apply(std::forward<Ts>(ts)...)
```

<a id="sym-2028961"></a>

## absl::container_internal::raw_hash_map::raw_hash_map

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_map.h, строка 62 · function

```
absl::container_internal::raw_hash_map::raw_hash_map()
```

AST · строки 62–62

```
62 Пустое тело функции.
```

<a id="sym-2028962"></a>

## absl::container_internal::raw_hash_map::insert_or_assign

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_map.h, строка 74 · function

```
std::pair<iterator,bool> absl::container_internal::raw_hash_map::insert_or_assign(key_arg<K> && k,V && v)
```

AST · строки 74–76

```
75 Возвращает insert_or_assign_impl(std::forward<K>(k), std::forward<V>(v))
```

<a id="sym-2028963"></a>

## absl::container_internal::raw_hash_map::insert_or_assign

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_map.h, строка 79 · function

```
std::pair<iterator,bool> absl::container_internal::raw_hash_map::insert_or_assign(key_arg<K> && k,const V & v)
```

AST · строки 79–81

```
80 Возвращает insert_or_assign_impl(std::forward<K>(k), v)
```

<a id="sym-2028964"></a>

## absl::container_internal::raw_hash_map::insert_or_assign

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_map.h, строка 84 · function

```
std::pair<iterator,bool> absl::container_internal::raw_hash_map::insert_or_assign(const key_arg<K> & k,V && v)
```

AST · строки 84–86

```
85 Возвращает insert_or_assign_impl(k, std::forward<V>(v))
```

<a id="sym-2028965"></a>

## absl::container_internal::raw_hash_map::insert_or_assign

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_map.h, строка 89 · function

```
std::pair<iterator,bool> absl::container_internal::raw_hash_map::insert_or_assign(const key_arg<K> & k,const V & v)
```

Возвращает результат insert_or_assign_impl с аргументами k, v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–91

```
90 Возвращает insert_or_assign_impl(k, v)
```

<a id="sym-2028966"></a>

## absl::container_internal::raw_hash_map::insert_or_assign

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_map.h, строка 95 · function

```
iterator absl::container_internal::raw_hash_map::insert_or_assign(const_iterator,key_arg<K> && k,V && v)
```

AST · строки 95–97

```
96 Возвращает insert_or_assign(std::forward<K>(k), std::forward<V>(v)).first
```

<a id="sym-2028967"></a>

## absl::container_internal::raw_hash_map::insert_or_assign

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_map.h, строка 100 · function

```
iterator absl::container_internal::raw_hash_map::insert_or_assign(const_iterator,key_arg<K> && k,const V & v)
```

AST · строки 100–102

```
101 Возвращает insert_or_assign(std::forward<K>(k), v).first
```

<a id="sym-2028968"></a>

## absl::container_internal::raw_hash_map::insert_or_assign

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_map.h, строка 105 · function

```
iterator absl::container_internal::raw_hash_map::insert_or_assign(const_iterator,const key_arg<K> & k,V && v)
```

AST · строки 105–107

```
106 Возвращает insert_or_assign(k, std::forward<V>(v)).first
```

<a id="sym-2028969"></a>

## absl::container_internal::raw_hash_map::insert_or_assign

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_map.h, строка 110 · function

```
iterator absl::container_internal::raw_hash_map::insert_or_assign(const_iterator,const key_arg<K> & k,const V & v)
```

AST · строки 110–112

```
111 Возвращает insert_or_assign(k, v).first
```

<a id="sym-2028970"></a>

## absl::container_internal::raw_hash_map::try_emplace

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_map.h, строка 121 · function

```
std::pair<iterator,bool> absl::container_internal::raw_hash_map::try_emplace(key_arg<K> && k,Args &&...args)
```

AST · строки 121–123

```
122 Возвращает try_emplace_impl(std::forward<K>(k), std::forward<Args>(args)...)
```

<a id="sym-2028971"></a>

## absl::container_internal::raw_hash_map::try_emplace

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_map.h, строка 128 · function

```
std::pair<iterator,bool> absl::container_internal::raw_hash_map::try_emplace(const key_arg<K> & k,Args &&...args)
```

AST · строки 128–130

```
129 Возвращает try_emplace_impl(k, std::forward<Args>(args)...)
```

<a id="sym-2028972"></a>

## absl::container_internal::raw_hash_map::try_emplace

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_map.h, строка 133 · function

```
iterator absl::container_internal::raw_hash_map::try_emplace(const_iterator,key_arg<K> && k,Args &&...args)
```

AST · строки 133–135

```
134 Возвращает try_emplace(std::forward<K>(k), std::forward<Args>(args)...).first
```

<a id="sym-2028973"></a>

## absl::container_internal::raw_hash_map::try_emplace

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_map.h, строка 138 · function

```
iterator absl::container_internal::raw_hash_map::try_emplace(const_iterator,const key_arg<K> & k,Args &&...args)
```

AST · строки 138–140

```
139 Возвращает try_emplace(k, std::forward<Args>(args)...).first
```

<a id="sym-2028974"></a>

## absl::container_internal::raw_hash_map::at

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_map.h, строка 143 · function

```
MappedReference<P> absl::container_internal::raw_hash_map::at(const key_arg<K> & key)
```

AST · строки 143–150

```
144 Объявляет — auto it = this->find(key);
145 Если (it == this->end())
146   Вызывает base_internal::ThrowStdOutOfRange( "absl::container_internal::raw_hash_map<>::at")
149 Возвращает Policy::value(&*it)
```

<a id="sym-2028975"></a>

## absl::container_internal::raw_hash_map::at

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_map.h, строка 153 · function

```
MappedConstReference<P> absl::container_internal::raw_hash_map::at(const key_arg<K> & key) const
```

AST · строки 153–160

```
154 Объявляет — auto it = this->find(key);
155 Если (it == this->end())
156   Вызывает base_internal::ThrowStdOutOfRange( "absl::container_internal::raw_hash_map<>::at")
159 Возвращает Policy::value(&*it)
```

<a id="sym-2028976"></a>

## absl::container_internal::raw_hash_map::operator []

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_map.h, строка 163 · function

```
MappedReference<P> absl::container_internal::raw_hash_map::operator [](key_arg<K> && key)
```

AST · строки 163–165

```
164 Возвращает Policy::value(&*try_emplace(std::forward<K>(key)).first)
```

<a id="sym-2028977"></a>

## absl::container_internal::raw_hash_map::operator []

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_map.h, строка 168 · function

```
MappedReference<P> absl::container_internal::raw_hash_map::operator [](const key_arg<K> & key)
```

AST · строки 168–170

```
169 Возвращает Policy::value(&*try_emplace(key).first)
```

<a id="sym-2028978"></a>

## absl::container_internal::raw_hash_map::insert_or_assign_impl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_map.h, строка 174 · function

```
std::pair<iterator,bool> absl::container_internal::raw_hash_map::insert_or_assign_impl(K && k,V && v)
```

AST · строки 174–181

```
175 Объявляет — auto res = this->find_or_prepare_insert(k);
176 Если (res.second)
177   Вызывает this->emplace_at(res.first, std::forward<K>(k), std::forward<V>(v))
178 Иначе
179   Записывает в Policy::value(&*this->iterator_at(res.first)) значение std::forward<V>(v)
180 Возвращает {this->iterator_at(res.first), res.second}
```

<a id="sym-2028979"></a>

## absl::container_internal::raw_hash_map::try_emplace_impl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_map.h, строка 184 · function

```
std::pair<iterator,bool> absl::container_internal::raw_hash_map::try_emplace_impl(K && k,Args &&...args)
```

AST · строки 184–191

```
185 Объявляет — auto res = this->find_or_prepare_insert(k);
186 Если (res.second)
187   Вызывает this->emplace_at(res.first, std::piecewise_construct, std::forward_as_tuple(std::forward<K>(k)), std::forward_as_tuple(std::forward<Args>(args)...))
190 Возвращает {this->iterator_at(res.first), res.second}
```

<a id="sym-2028980"></a>

## absl::container_internal::SwapAlloc

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 223 · function

```
void absl::container_internal::SwapAlloc(AllocType & lhs,AllocType & rhs,std::true_type)
```

AST · строки 223–227

```
225 Объявляет — using std::swap;
226 Вызывает swap(lhs, rhs)
```

<a id="sym-2028981"></a>

## absl::container_internal::SwapAlloc

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 229 · function

```
void absl::container_internal::SwapAlloc(AllocType &,AllocType &,std::false_type)
```

AST · строки 229–230

```
230 Пустое тело функции.
```

<a id="sym-2028982"></a>

## absl::container_internal::probe_seq::probe_seq

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 259 · function

```
absl::container_internal::probe_seq::probe_seq(size_t hash,size_t mask)
```

AST · строки 259–263

```
260 Вызывает assert(((mask + 1) & mask) == 0 && "not a mask")
261 Записывает в mask_ значение mask
262 Записывает в offset_ значение hash & mask_
```

<a id="sym-2028983"></a>

## absl::container_internal::probe_seq::offset

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 266 · function

```
size_t absl::container_internal::probe_seq::offset() const
```

AST · строки 266–266

```
266 Возвращает offset_
```

<a id="sym-2028984"></a>

## absl::container_internal::probe_seq::offset

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 267 · function

```
size_t absl::container_internal::probe_seq::offset(size_t i) const
```

AST · строки 267–267

```
267 Возвращает (offset_ + i) & mask_
```

<a id="sym-2028985"></a>

## absl::container_internal::probe_seq::next

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 269 · function

```
void absl::container_internal::probe_seq::next()
```

AST · строки 269–273

```
270 Обновляет index_ операцией += с Width
271 Обновляет offset_ операцией += с index_
272 Обновляет offset_ операцией &= с mask_
```

<a id="sym-2028986"></a>

## absl::container_internal::probe_seq::index

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 275 · function

```
size_t absl::container_internal::probe_seq::index() const
```

AST · строки 275–275

```
275 Возвращает index_
```

<a id="sym-2028987"></a>

## absl::container_internal::RequireUsableKey::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 290 · prototype

```
std::pair<decltype(std::declval<const Hash &> ()(std::declval<const PassedKey &> ())) ,decltype(std::declval<const Eq &> ()(std::declval<const ContainerKey &> (),std::declval<const PassedKey &> ())) > * absl::container_internal::RequireUsableKey::operator ()(const PassedKey &,const Args &...) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2028988"></a>

## absl::container_internal::IsNoThrowSwappable

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 305 · function

```
bool absl::container_internal::IsNoThrowSwappable(std::true_type={} )
```

Границы Ctags · строки 305–308

```
306 Объявляет — using std::swap;
307 Возвращает noexcept(swap(std::declval<T&>(), std::declval<T&>()))
```

<a id="sym-2028989"></a>

## absl::container_internal::IsNoThrowSwappable

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 310 · function

```
bool absl::container_internal::IsNoThrowSwappable(std::false_type)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 310–312

```
311 Возвращает false
```

<a id="sym-2028990"></a>

## absl::container_internal::TrailingZeros

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 315 · function

```
uint32_t absl::container_internal::TrailingZeros(T x)
```

AST · строки 315–318

```
316 Вызывает ABSL_ASSUME(x != 0)
317 Возвращает static_cast<uint32_t>(countr_zero(x))
```

<a id="sym-2028991"></a>

## absl::container_internal::NonIterableBitMask::NonIterableBitMask

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 332 · function

```
absl::container_internal::NonIterableBitMask::NonIterableBitMask(T mask)
```

AST · строки 332–332

```
332 Инициализирует — : mask_(mask)
332 Пустое тело функции.
```

<a id="sym-2028992"></a>

## absl::container_internal::NonIterableBitMask::operator bool

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 334 · function

```
absl::container_internal::NonIterableBitMask::operator bool() const
```

Результат определяет оператор != для левого операнда this->mask_ и правого операнда 0.

Границы Ctags · строки 334–334

```
334 Возвращает this->mask_ != 0
```

<a id="sym-2028993"></a>

## absl::container_internal::NonIterableBitMask::LowestBitSet

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 337 · function

```
uint32_t absl::container_internal::NonIterableBitMask::LowestBitSet() const
```

AST · строки 337–339

```
338 Возвращает container_internal::TrailingZeros(mask_) >> Shift
```

<a id="sym-2028994"></a>

## absl::container_internal::NonIterableBitMask::HighestBitSet

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 342 · function

```
uint32_t absl::container_internal::NonIterableBitMask::HighestBitSet() const
```

AST · строки 342–344

```
343 Возвращает static_cast<uint32_t>((bit_width(mask_) - 1) >> Shift)
```

<a id="sym-2028995"></a>

## absl::container_internal::NonIterableBitMask::TrailingZeros

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 347 · function

```
uint32_t absl::container_internal::NonIterableBitMask::TrailingZeros() const
```

AST · строки 347–349

```
348 Возвращает container_internal::TrailingZeros(mask_) >> Shift
```

<a id="sym-2028996"></a>

## absl::container_internal::NonIterableBitMask::LeadingZeros

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 352 · function

```
uint32_t absl::container_internal::NonIterableBitMask::LeadingZeros() const
```

AST · строки 352–356

```
353 Объявляет — constexpr int total_significant_bits = SignificantBits << Shift;
354 Объявляет — constexpr int extra_bits = sizeof(T) * 8 - total_significant_bits;
355 Возвращает static_cast<uint32_t>(countl_zero(mask_ << extra_bits)) >> Shift
```

<a id="sym-2028997"></a>

## absl::container_internal::BitMask::BitMask

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 378 · function

```
absl::container_internal::BitMask::BitMask(T mask)
```

AST · строки 378–378

```
378 Инициализирует — : Base(mask)
378 Пустое тело функции.
```

<a id="sym-2028998"></a>

## absl::container_internal::BitMask::operator ++

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 384 · function

```
BitMask & absl::container_internal::BitMask::operator ++()
```

Границы Ctags · строки 384–387

```
385 Обновляет this->mask_ операцией &= с (this->mask_ - 1)
386 Возвращает *this
```

<a id="sym-2028999"></a>

## absl::container_internal::BitMask::operator *

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 389 · function

```
uint32_t absl::container_internal::BitMask::operator *() const
```

Возвращает результат Base::LowestBitSet без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 389–389

```
389 Возвращает Base::LowestBitSet()
```

<a id="sym-2029000"></a>

## absl::container_internal::BitMask::begin

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 391 · function

```
BitMask absl::container_internal::BitMask::begin() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

AST · строки 391–391

```
391 Возвращает *this
```

