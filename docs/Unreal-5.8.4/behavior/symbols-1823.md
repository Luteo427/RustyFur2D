# Записи 1822001–1823000

[По модулям](README.md) · [Предыдущий том](symbols-1822.md) · [Следующий том](symbols-1824.md)

<a id="sym-1822001"></a>

## testing::internal::FlatTuple::FlatTuple

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-internal.h, строка 1192 · function

```
testing::internal::FlatTuple::FlatTuple(T...t)
```

AST · строки 1192–1192

```
1192 Инициализирует — : FlatTuple::FlatTupleBase(std::move(t)...)
1192 Пустое тело функции.
```

<a id="sym-1822002"></a>

## testing::internal::FlatTuple::Get

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-internal.h, строка 1195 · function

```
const typename ElemFromList<I,Indices,T...>::type & testing::internal::FlatTuple::Get() const
```

Границы Ctags · строки 1195–1197

```
1196 Возвращает static_cast<const FlatTupleElemBase<FlatTuple, I>*>(this)->value
```

<a id="sym-1822003"></a>

## testing::internal::FlatTuple::Get

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-internal.h, строка 1200 · function

```
ElemFromList<I,Indices,T...>::type & testing::internal::FlatTuple::Get()
```

Границы Ctags · строки 1200–1202

```
1201 Возвращает static_cast<FlatTupleElemBase<FlatTuple, I>*>(this)->value
```

<a id="sym-1822004"></a>

## testing::internal::InstantiateTestCase_P_IsDeprecated

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-internal.h, строка 1210 · function

```
GTEST_INTERNAL_DEPRECATED ("INSTANTIATE_TEST_CASE_P is deprecated, please use ""INSTANTIATE_TEST_SUITE_P")bool testing::internal::InstantiateTestCase_P_IsDeprecated()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1210–1210

```
1210 Возвращает true
```

<a id="sym-1822005"></a>

## testing::internal::TypedTestCase_P_IsDeprecated

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-internal.h, строка 1215 · function

```
GTEST_INTERNAL_DEPRECATED ("TYPED_TEST_CASE_P is deprecated, please use ""TYPED_TEST_SUITE_P")bool testing::internal::TypedTestCase_P_IsDeprecated()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1215–1215

```
1215 Возвращает true
```

<a id="sym-1822006"></a>

## testing::internal::TypedTestCaseIsDeprecated

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-internal.h, строка 1220 · function

```
GTEST_INTERNAL_DEPRECATED ("TYPED_TEST_CASE is deprecated, please use ""TYPED_TEST_SUITE")bool testing::internal::TypedTestCaseIsDeprecated()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1220–1220

```
1220 Возвращает true
```

<a id="sym-1822007"></a>

## testing::internal::RegisterTypedTestCase_P_IsDeprecated

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-internal.h, строка 1225 · function

```
GTEST_INTERNAL_DEPRECATED ("REGISTER_TYPED_TEST_CASE_P is deprecated, please use ""REGISTER_TYPED_TEST_SUITE_P")bool testing::internal::RegisterTypedTestCase_P_IsDeprecated()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1225–1225

```
1225 Возвращает true
```

<a id="sym-1822008"></a>

## testing::internal::InstantiateTypedTestCase_P_IsDeprecated

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-internal.h, строка 1230 · function

```
GTEST_INTERNAL_DEPRECATED ("INSTANTIATE_TYPED_TEST_CASE_P is deprecated, please use ""INSTANTIATE_TYPED_TEST_SUITE_P")bool testing::internal::InstantiateTypedTestCase_P_IsDeprecated()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1230–1230

```
1230 Возвращает true
```

<a id="sym-1822009"></a>

## testing::internal::GTEST_DECLARE_STATIC_MUTEX_

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-linked_ptr.h, строка 80 · prototype

```
GTEST_API_ testing::internal::GTEST_DECLARE_STATIC_MUTEX_(g_linked_ptr_mutex)
```

[Одноимённые определения макроса](macros.md#macro-599)

Комментарий исходника

```
Protects copying of all linked_ptr objects.
```

<a id="sym-1822010"></a>

## testing::internal::linked_ptr_internal::join_new

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-linked_ptr.h, строка 92 · function

```
void testing::internal::linked_ptr_internal::join_new()
```

Выполняет присваивание next_ из this. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 92–94

```
93 Записывает в next_ значение this
```

<a id="sym-1822011"></a>

## testing::internal::linked_ptr_internal::join

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-linked_ptr.h, строка 108 · function

```
void testing::internal::linked_ptr_internal::join(linked_ptr_internal const * ptr)
```

Границы Ctags · строки 108–121

```
110 Объявляет — MutexLock lock(&g_linked_ptr_mutex);
112 Объявляет — linked_ptr_internal const* p = ptr;
113 Цикл с условием — while (p->next_ != ptr)
114   Вызывает assert(p->next_ != this && "Trying to join() a linked ring we are already in. " "Is GMock thread safety enabled?")
117   Записывает в p значение p->next_
119 Записывает в p->next_ значение this
120 Записывает в next_ значение ptr
```

<a id="sym-1822012"></a>

## testing::internal::linked_ptr_internal::depart

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-linked_ptr.h, строка 125 · function

```
bool testing::internal::linked_ptr_internal::depart()
```

Границы Ctags · строки 125–139

```
127 Объявляет — MutexLock lock(&g_linked_ptr_mutex);
129 Если (next_ == this)
129   Возвращает true
130 Объявляет — linked_ptr_internal const* p = next_;
131 Цикл с условием — while (p->next_ != this)
132   Вызывает assert(p->next_ != next_ && "Trying to depart() a linked ring we are not in. " "Is GMock thread safety enabled?")
135   Записывает в p значение p->next_
137 Записывает в p->next_ значение next_
138 Возвращает false
```

<a id="sym-1822013"></a>

## testing::internal::linked_ptr::linked_ptr

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-linked_ptr.h, строка 152 · function

```
testing::internal::linked_ptr::linked_ptr(T * ptr=NULL)
```

Передаёт управление capture с аргументами ptr. Сам вызов записан как отдельная инструкция.

AST · строки 152–152

```
152 Вызывает capture(ptr)
```

<a id="sym-1822014"></a>

## testing::internal::linked_ptr::~linked_ptr

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-linked_ptr.h, строка 153 · function

```
testing::internal::linked_ptr::~linked_ptr()
```

Передаёт управление depart без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 153–153

```
153 Вызывает depart()
```

<a id="sym-1822015"></a>

## testing::internal::linked_ptr::linked_ptr

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-linked_ptr.h, строка 156 · function

```
testing::internal::linked_ptr::linked_ptr(linked_ptr<U> const & ptr)
```

Передаёт управление copy с аргументами &ptr. Сам вызов записан как отдельная инструкция.

AST · строки 156–156

```
156 Вызывает copy(&ptr)
```

<a id="sym-1822016"></a>

## testing::internal::linked_ptr::linked_ptr

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-linked_ptr.h, строка 157 · function

```
testing::internal::linked_ptr::linked_ptr(linked_ptr const & ptr)
```

AST · строки 157–160

```
158 Вызывает assert(&ptr != this)
159 Вызывает copy(&ptr)
```

<a id="sym-1822017"></a>

## testing::internal::linked_ptr::operator =

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-linked_ptr.h, строка 163 · function

```
linked_ptr & testing::internal::linked_ptr::operator =(linked_ptr<U> const & ptr)
```

Границы Ctags · строки 163–167

```
164 Вызывает depart()
165 Вызывает copy(&ptr)
166 Возвращает *this
```

<a id="sym-1822018"></a>

## testing::internal::linked_ptr::operator =

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-linked_ptr.h, строка 169 · function

```
linked_ptr & testing::internal::linked_ptr::operator =(linked_ptr const & ptr)
```

Границы Ctags · строки 169–175

```
170 Если (&ptr != this)
171   Вызывает depart()
172   Вызывает copy(&ptr)
174 Возвращает *this
```

<a id="sym-1822019"></a>

## testing::internal::linked_ptr::reset

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-linked_ptr.h, строка 178 · function

```
void testing::internal::linked_ptr::reset(T * ptr=NULL)
```

AST · строки 178–181

```
179 Вызывает depart()
180 Вызывает capture(ptr)
```

<a id="sym-1822020"></a>

## testing::internal::linked_ptr::get

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-linked_ptr.h, строка 182 · function

```
T * testing::internal::linked_ptr::get() const
```

AST · строки 182–182

```
182 Возвращает value_
```

<a id="sym-1822021"></a>

## testing::internal::linked_ptr::operator ->

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-linked_ptr.h, строка 183 · function

```
T * testing::internal::linked_ptr::operator ->() const
```

AST · строки 183–183

```
183 Возвращает value_
```

<a id="sym-1822022"></a>

## testing::internal::linked_ptr::operator *

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-linked_ptr.h, строка 184 · function

```
T & testing::internal::linked_ptr::operator *() const
```

Границы Ctags · строки 184–184

```
184 Возвращает *value_
```

<a id="sym-1822023"></a>

## testing::internal::linked_ptr::operator ==

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-linked_ptr.h, строка 186 · function

```
bool testing::internal::linked_ptr::operator ==(T * p) const
```

Результат определяет оператор == для левого операнда value_ и правого операнда p.

AST · строки 186–186

```
186 Возвращает value_ == p
```

<a id="sym-1822024"></a>

## testing::internal::linked_ptr::operator !=

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-linked_ptr.h, строка 187 · function

```
bool testing::internal::linked_ptr::operator !=(T * p) const
```

Результат определяет оператор != для левого операнда value_ и правого операнда p.

AST · строки 187–187

```
187 Возвращает value_ != p
```

<a id="sym-1822025"></a>

## testing::internal::linked_ptr::operator ==

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-linked_ptr.h, строка 189 · function

```
bool testing::internal::linked_ptr::operator ==(linked_ptr<U> const & ptr) const
```

AST · строки 189–191

```
190 Возвращает value_ == ptr.get()
```

<a id="sym-1822026"></a>

## testing::internal::linked_ptr::operator !=

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-linked_ptr.h, строка 193 · function

```
bool testing::internal::linked_ptr::operator !=(linked_ptr<U> const & ptr) const
```

AST · строки 193–195

```
194 Возвращает value_ != ptr.get()
```

<a id="sym-1822027"></a>

## testing::internal::linked_ptr::depart

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-linked_ptr.h, строка 204 · function

```
void testing::internal::linked_ptr::depart()
```

AST · строки 204–206

```
205 Если (link_.depart())
205   Операция — delete value_
```

<a id="sym-1822028"></a>

## testing::internal::linked_ptr::capture

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-linked_ptr.h, строка 208 · function

```
void testing::internal::linked_ptr::capture(T * ptr)
```

AST · строки 208–211

```
209 Записывает в value_ значение ptr
210 Вызывает link_.join_new()
```

<a id="sym-1822029"></a>

## testing::internal::linked_ptr::copy

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-linked_ptr.h, строка 213 · function

```
void testing::internal::linked_ptr::copy(linked_ptr<U> const * ptr)
```

AST · строки 213–219

```
214 Записывает в value_ значение ptr->get()
215 Если (value_)
216   Вызывает link_.join(&ptr->link_)
217 Иначе
218   Вызывает link_.join_new()
```

<a id="sym-1822030"></a>

## testing::internal::operator ==

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-linked_ptr.h, строка 223 · function

```
bool testing::internal::operator ==(T * ptr,const linked_ptr<T> & x)
```

AST · строки 223–225

```
224 Возвращает ptr == x.get()
```

<a id="sym-1822031"></a>

## testing::internal::operator !=

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-linked_ptr.h, строка 228 · function

```
bool testing::internal::operator !=(T * ptr,const linked_ptr<T> & x)
```

AST · строки 228–230

```
229 Возвращает ptr != x.get()
```

<a id="sym-1822032"></a>

## testing::internal::make_linked_ptr

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-linked_ptr.h, строка 236 · function

```
linked_ptr<T> testing::internal::make_linked_ptr(T * ptr)
```

AST · строки 236–238

```
237 Возвращает linked_ptr<T>(ptr)
```

<a id="sym-1822033"></a>

## testing::ValuesIn

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 64 · prototype

```
internal::ParamGenerator<typename::testing::internal::IteratorTraits<ForwardIterator>::value_type> testing::ValuesIn(ForwardIterator begin,ForwardIterator end)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822034"></a>

## testing::ValuesIn

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 67 · prototype

```
internal::ParamGenerator<T> testing::ValuesIn(const T (& array)[N])
```

[Разбор связанной реализации](symbols-1822.md#sym-1821453)

<a id="sym-1822035"></a>

## testing::ValuesIn

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 70 · prototype

```
internal::ParamGenerator<typename Container::value_type> testing::ValuesIn(const Container & container)
```

[Разбор связанной реализации](symbols-1822.md#sym-1821454)

<a id="sym-1822036"></a>

## testing::internal::ValueArray1::ValueArray1

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 79 · function

```
testing::internal::ValueArray1::ValueArray1(T1 v1)
```

AST · строки 79–79

```
79 Инициализирует — : v1_(v1)
79 Пустое тело функции.
```

<a id="sym-1822037"></a>

## testing::internal::ValueArray1::operator ParamGenerator<T>

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 82 · function

```
testing::internal::ValueArray1::operator ParamGenerator<T>() const
```

Границы Ctags · строки 82–85

```
83 Объявляет — const T array[] = {static_cast<T>(v1_)};
84 Возвращает ValuesIn(array)
```

<a id="sym-1822038"></a>

## testing::internal::ValueArray1::operator =

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 89 · prototype

```
void testing::internal::ValueArray1::operator =(const ValueArray1 & other)
```

Комментарий исходника

```
No implementation - assignment is unsupported.
```

<a id="sym-1822039"></a>

## testing::internal::ValueArray2::ValueArray2

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 97 · function

```
testing::internal::ValueArray2::ValueArray2(T1 v1,T2 v2)
```

AST · строки 97–97

```
97 Инициализирует — : v1_(v1), v2_(v2)
97 Пустое тело функции.
```

<a id="sym-1822040"></a>

## testing::internal::ValueArray2::operator ParamGenerator<T>

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 100 · function

```
testing::internal::ValueArray2::operator ParamGenerator<T>() const
```

Границы Ctags · строки 100–103

```
101 Объявляет — const T array[] = {static_cast<T>(v1_), static_cast<T>(v2_)};
102 Возвращает ValuesIn(array)
```

<a id="sym-1822041"></a>

## testing::internal::ValueArray2::operator =

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 107 · prototype

```
void testing::internal::ValueArray2::operator =(const ValueArray2 & other)
```

Комментарий исходника

```
No implementation - assignment is unsupported.
```

<a id="sym-1822042"></a>

## testing::internal::ValueArray3::ValueArray3

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 116 · function

```
testing::internal::ValueArray3::ValueArray3(T1 v1,T2 v2,T3 v3)
```

AST · строки 116–116

```
116 Инициализирует — : v1_(v1), v2_(v2), v3_(v3)
116 Пустое тело функции.
```

<a id="sym-1822043"></a>

## testing::internal::ValueArray3::operator ParamGenerator<T>

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 119 · function

```
testing::internal::ValueArray3::operator ParamGenerator<T>() const
```

Границы Ctags · строки 119–123

```
120 Объявляет — const T array[] = {static_cast<T>(v1_), static_cast<T>(v2_), static_cast<T>(v3_)};
122 Возвращает ValuesIn(array)
```

<a id="sym-1822044"></a>

## testing::internal::ValueArray3::operator =

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 127 · prototype

```
void testing::internal::ValueArray3::operator =(const ValueArray3 & other)
```

Комментарий исходника

```
No implementation - assignment is unsupported.
```

<a id="sym-1822045"></a>

## testing::internal::ValueArray4::ValueArray4

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 137 · function

```
testing::internal::ValueArray4::ValueArray4(T1 v1,T2 v2,T3 v3,T4 v4)
```

AST · строки 137–138

```
137 Инициализирует — : v1_(v1), v2_(v2), v3_(v3), v4_(v4)
138 Пустое тело функции.
```

<a id="sym-1822046"></a>

## testing::internal::ValueArray4::operator ParamGenerator<T>

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 141 · function

```
testing::internal::ValueArray4::operator ParamGenerator<T>() const
```

Границы Ctags · строки 141–145

```
142 Объявляет — const T array[] = {static_cast<T>(v1_), static_cast<T>(v2_), static_cast<T>(v3_), static_cast<T>(v4_)};
144 Возвращает ValuesIn(array)
```

<a id="sym-1822047"></a>

## testing::internal::ValueArray4::operator =

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 149 · prototype

```
void testing::internal::ValueArray4::operator =(const ValueArray4 & other)
```

Комментарий исходника

```
No implementation - assignment is unsupported.
```

<a id="sym-1822048"></a>

## testing::internal::ValueArray5::ValueArray5

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 160 · function

```
testing::internal::ValueArray5::ValueArray5(T1 v1,T2 v2,T3 v3,T4 v4,T5 v5)
```

AST · строки 160–161

```
160 Инициализирует — : v1_(v1), v2_(v2), v3_(v3), v4_(v4), v5_(v5)
161 Пустое тело функции.
```

<a id="sym-1822049"></a>

## testing::internal::ValueArray5::operator ParamGenerator<T>

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 164 · function

```
testing::internal::ValueArray5::operator ParamGenerator<T>() const
```

Границы Ctags · строки 164–168

```
165 Объявляет — const T array[] = {static_cast<T>(v1_), static_cast<T>(v2_), static_cast<T>(v3_), static_cast<T>(v4_), static_cast<T>(v5_)};
167 Возвращает ValuesIn(array)
```

<a id="sym-1822050"></a>

## testing::internal::ValueArray5::operator =

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 172 · prototype

```
void testing::internal::ValueArray5::operator =(const ValueArray5 & other)
```

Комментарий исходника

```
No implementation - assignment is unsupported.
```

<a id="sym-1822051"></a>

## testing::internal::ValueArray6::ValueArray6

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 185 · function

```
testing::internal::ValueArray6::ValueArray6(T1 v1,T2 v2,T3 v3,T4 v4,T5 v5,T6 v6)
```

AST · строки 185–186

```
185 Инициализирует — : v1_(v1), v2_(v2), v3_(v3), v4_(v4), v5_(v5), v6_(v6)
186 Пустое тело функции.
```

<a id="sym-1822052"></a>

## testing::internal::ValueArray6::operator ParamGenerator<T>

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 189 · function

```
testing::internal::ValueArray6::operator ParamGenerator<T>() const
```

Границы Ctags · строки 189–194

```
190 Объявляет — const T array[] = {static_cast<T>(v1_), static_cast<T>(v2_), static_cast<T>(v3_), static_cast<T>(v4_), static_cast<T>(v5_), static_cast<T>(v6_)};
193 Возвращает ValuesIn(array)
```

<a id="sym-1822053"></a>

## testing::internal::ValueArray6::operator =

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 198 · prototype

```
void testing::internal::ValueArray6::operator =(const ValueArray6 & other)
```

Комментарий исходника

```
No implementation - assignment is unsupported.
```

<a id="sym-1822054"></a>

## testing::internal::ValueArray7::ValueArray7

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 212 · function

```
testing::internal::ValueArray7::ValueArray7(T1 v1,T2 v2,T3 v3,T4 v4,T5 v5,T6 v6,T7 v7)
```

AST · строки 212–213

```
212 Инициализирует — : v1_(v1), v2_(v2), v3_(v3), v4_(v4), v5_(v5), v6_(v6), v7_(v7)
213 Пустое тело функции.
```

<a id="sym-1822055"></a>

## testing::internal::ValueArray7::operator ParamGenerator<T>

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 216 · function

```
testing::internal::ValueArray7::operator ParamGenerator<T>() const
```

Границы Ctags · строки 216–221

```
217 Объявляет — const T array[] = {static_cast<T>(v1_), static_cast<T>(v2_), static_cast<T>(v3_), static_cast<T>(v4_), static_cast<T>(v5_), static_cast<T>(v6_), static_cast<T>(v7_)};
220 Возвращает ValuesIn(array)
```

<a id="sym-1822056"></a>

## testing::internal::ValueArray7::operator =

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 225 · prototype

```
void testing::internal::ValueArray7::operator =(const ValueArray7 & other)
```

Комментарий исходника

```
No implementation - assignment is unsupported.
```

<a id="sym-1822057"></a>

## testing::internal::ValueArray8::ValueArray8

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 240 · function

```
testing::internal::ValueArray8::ValueArray8(T1 v1,T2 v2,T3 v3,T4 v4,T5 v5,T6 v6,T7 v7,T8 v8)
```

AST · строки 240–242

```
241 Инициализирует — : v1_(v1), v2_(v2), v3_(v3), v4_(v4), v5_(v5), v6_(v6), v7_(v7), v8_(v8)
242 Пустое тело функции.
```

<a id="sym-1822058"></a>

## testing::internal::ValueArray8::operator ParamGenerator<T>

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 245 · function

```
testing::internal::ValueArray8::operator ParamGenerator<T>() const
```

Границы Ctags · строки 245–250

```
246 Объявляет — const T array[] = {static_cast<T>(v1_), static_cast<T>(v2_), static_cast<T>(v3_), static_cast<T>(v4_), static_cast<T>(v5_), static_cast<T>(v6_), static_cast<T>(v7_), static_cast<T>(v8_)};
249 Возвращает ValuesIn(array)
```

<a id="sym-1822059"></a>

## testing::internal::ValueArray8::operator =

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 254 · prototype

```
void testing::internal::ValueArray8::operator =(const ValueArray8 & other)
```

Комментарий исходника

```
No implementation - assignment is unsupported.
```

<a id="sym-1822060"></a>

## testing::internal::ValueArray9::ValueArray9

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 270 · function

```
testing::internal::ValueArray9::ValueArray9(T1 v1,T2 v2,T3 v3,T4 v4,T5 v5,T6 v6,T7 v7,T8 v8,T9 v9)
```

AST · строки 270–272

```
271 Инициализирует — : v1_(v1), v2_(v2), v3_(v3), v4_(v4), v5_(v5), v6_(v6), v7_(v7), v8_(v8), v9_(v9)
272 Пустое тело функции.
```

<a id="sym-1822061"></a>

## testing::internal::ValueArray9::operator ParamGenerator<T>

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 275 · function

```
testing::internal::ValueArray9::operator ParamGenerator<T>() const
```

Границы Ctags · строки 275–281

```
276 Объявляет — const T array[] = {static_cast<T>(v1_), static_cast<T>(v2_), static_cast<T>(v3_), static_cast<T>(v4_), static_cast<T>(v5_), static_cast<T>(v6_), static_cast<T>(v7_), static_cast<T>(v8_), static_cast<T>(v9_)};
280 Возвращает ValuesIn(array)
```

<a id="sym-1822062"></a>

## testing::internal::ValueArray9::operator =

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 285 · prototype

```
void testing::internal::ValueArray9::operator =(const ValueArray9 & other)
```

Комментарий исходника

```
No implementation - assignment is unsupported.
```

<a id="sym-1822063"></a>

## testing::internal::ValueArray10::ValueArray10

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 302 · function

```
testing::internal::ValueArray10::ValueArray10(T1 v1,T2 v2,T3 v3,T4 v4,T5 v5,T6 v6,T7 v7,T8 v8,T9 v9,T10 v10)
```

AST · строки 302–304

```
303 Инициализирует — : v1_(v1), v2_(v2), v3_(v3), v4_(v4), v5_(v5), v6_(v6), v7_(v7), v8_(v8), v9_(v9), v10_(v10)
304 Пустое тело функции.
```

<a id="sym-1822064"></a>

## testing::internal::ValueArray10::operator ParamGenerator<T>

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 307 · function

```
testing::internal::ValueArray10::operator ParamGenerator<T>() const
```

Границы Ctags · строки 307–313

```
308 Объявляет — const T array[] = {static_cast<T>(v1_), static_cast<T>(v2_), static_cast<T>(v3_), static_cast<T>(v4_), static_cast<T>(v5_), static_cast<T>(v6_), static_cast<T>(v7_), static_cast<T>(v8_), static_cast<T>(v9_), static_cast<T>(v10_)};
312 Возвращает ValuesIn(array)
```

<a id="sym-1822065"></a>

## testing::internal::ValueArray10::operator =

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 317 · prototype

```
void testing::internal::ValueArray10::operator =(const ValueArray10 & other)
```

Комментарий исходника

```
No implementation - assignment is unsupported.
```

<a id="sym-1822066"></a>

## testing::internal::ValueArray11::ValueArray11

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 336 · function

```
testing::internal::ValueArray11::ValueArray11(T1 v1,T2 v2,T3 v3,T4 v4,T5 v5,T6 v6,T7 v7,T8 v8,T9 v9,T10 v10,T11 v11)
```

AST · строки 336–338

```
337 Инициализирует — : v1_(v1), v2_(v2), v3_(v3), v4_(v4), v5_(v5), v6_(v6), v7_(v7), v8_(v8), v9_(v9), v10_(v10), v11_(v11)
338 Пустое тело функции.
```

<a id="sym-1822067"></a>

## testing::internal::ValueArray11::operator ParamGenerator<T>

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 341 · function

```
testing::internal::ValueArray11::operator ParamGenerator<T>() const
```

Границы Ctags · строки 341–347

```
342 Объявляет — const T array[] = {static_cast<T>(v1_), static_cast<T>(v2_), static_cast<T>(v3_), static_cast<T>(v4_), static_cast<T>(v5_), static_cast<T>(v6_), static_cast<T>(v7_), static_cast<T>(v8_), static_cast<T>(v9_), static_cast<T>(v10_), static_cast<T>(v11_)};
346 Возвращает ValuesIn(array)
```

<a id="sym-1822068"></a>

## testing::internal::ValueArray11::operator =

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 351 · prototype

```
void testing::internal::ValueArray11::operator =(const ValueArray11 & other)
```

Комментарий исходника

```
No implementation - assignment is unsupported.
```

<a id="sym-1822069"></a>

## testing::internal::ValueArray12::ValueArray12

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 371 · function

```
testing::internal::ValueArray12::ValueArray12(T1 v1,T2 v2,T3 v3,T4 v4,T5 v5,T6 v6,T7 v7,T8 v8,T9 v9,T10 v10,T11 v11,T12 v12)
```

AST · строки 371–373

```
372 Инициализирует — : v1_(v1), v2_(v2), v3_(v3), v4_(v4), v5_(v5), v6_(v6), v7_(v7), v8_(v8), v9_(v9), v10_(v10), v11_(v11), v12_(v12)
373 Пустое тело функции.
```

<a id="sym-1822070"></a>

## testing::internal::ValueArray12::operator ParamGenerator<T>

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 376 · function

```
testing::internal::ValueArray12::operator ParamGenerator<T>() const
```

Границы Ctags · строки 376–383

```
377 Объявляет — const T array[] = {static_cast<T>(v1_), static_cast<T>(v2_), static_cast<T>(v3_), static_cast<T>(v4_), static_cast<T>(v5_), static_cast<T>(v6_), static_cast<T>(v7_), static_cast<T>(v8_), static_cast<T>(v9_), static_cast<T>(v10_), static_cast<T>(v11_), static_cast<T>(v12_)};
382 Возвращает ValuesIn(array)
```

<a id="sym-1822071"></a>

## testing::internal::ValueArray12::operator =

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 387 · prototype

```
void testing::internal::ValueArray12::operator =(const ValueArray12 & other)
```

Комментарий исходника

```
No implementation - assignment is unsupported.
```

<a id="sym-1822072"></a>

## testing::internal::ValueArray13::ValueArray13

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 408 · function

```
testing::internal::ValueArray13::ValueArray13(T1 v1,T2 v2,T3 v3,T4 v4,T5 v5,T6 v6,T7 v7,T8 v8,T9 v9,T10 v10,T11 v11,T12 v12,T13 v13)
```

AST · строки 408–411

```
409 Инициализирует — : v1_(v1), v2_(v2), v3_(v3), v4_(v4), v5_(v5), v6_(v6), v7_(v7), v8_(v8), v9_(v9), v10_(v10), v11_(v11), v12_(v12), v13_(v13)
411 Пустое тело функции.
```

<a id="sym-1822073"></a>

## testing::internal::ValueArray13::operator ParamGenerator<T>

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 414 · function

```
testing::internal::ValueArray13::operator ParamGenerator<T>() const
```

Границы Ctags · строки 414–421

```
415 Объявляет — const T array[] = {static_cast<T>(v1_), static_cast<T>(v2_), static_cast<T>(v3_), static_cast<T>(v4_), static_cast<T>(v5_), static_cast<T>(v6_), static_cast<T>(v7_), static_cast<T>(v8_), static_cast<T>(v9_), static_cast<T>(v10_), static_cast<T>(v11_), static_cast<T>(v12_), static_cast<T>(v13_)};
420 Возвращает ValuesIn(array)
```

<a id="sym-1822074"></a>

## testing::internal::ValueArray13::operator =

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 425 · prototype

```
void testing::internal::ValueArray13::operator =(const ValueArray13 & other)
```

Комментарий исходника

```
No implementation - assignment is unsupported.
```

<a id="sym-1822075"></a>

## testing::internal::ValueArray14::ValueArray14

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 447 · function

```
testing::internal::ValueArray14::ValueArray14(T1 v1,T2 v2,T3 v3,T4 v4,T5 v5,T6 v6,T7 v7,T8 v8,T9 v9,T10 v10,T11 v11,T12 v12,T13 v13,T14 v14)
```

AST · строки 447–450

```
448 Инициализирует — : v1_(v1), v2_(v2), v3_(v3), v4_(v4), v5_(v5), v6_(v6), v7_(v7), v8_(v8), v9_(v9), v10_(v10), v11_(v11), v12_(v12), v13_(v13), v14_(v14)
450 Пустое тело функции.
```

<a id="sym-1822076"></a>

## testing::internal::ValueArray14::operator ParamGenerator<T>

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 453 · function

```
testing::internal::ValueArray14::operator ParamGenerator<T>() const
```

Границы Ctags · строки 453–460

```
454 Объявляет — const T array[] = {static_cast<T>(v1_), static_cast<T>(v2_), static_cast<T>(v3_), static_cast<T>(v4_), static_cast<T>(v5_), static_cast<T>(v6_), static_cast<T>(v7_), static_cast<T>(v8_), static_cast<T>(v9_), static_cast<T>(v10_), static_cast<T>(v11_), static_cast<T>(v12_), static_cast<T>(v13_), static_cast<T>(v14_)};
459 Возвращает ValuesIn(array)
```

<a id="sym-1822077"></a>

## testing::internal::ValueArray14::operator =

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 464 · prototype

```
void testing::internal::ValueArray14::operator =(const ValueArray14 & other)
```

Комментарий исходника

```
No implementation - assignment is unsupported.
```

<a id="sym-1822078"></a>

## testing::internal::ValueArray15::ValueArray15

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 487 · function

```
testing::internal::ValueArray15::ValueArray15(T1 v1,T2 v2,T3 v3,T4 v4,T5 v5,T6 v6,T7 v7,T8 v8,T9 v9,T10 v10,T11 v11,T12 v12,T13 v13,T14 v14,T15 v15)
```

AST · строки 487–490

```
488 Инициализирует — : v1_(v1), v2_(v2), v3_(v3), v4_(v4), v5_(v5), v6_(v6), v7_(v7), v8_(v8), v9_(v9), v10_(v10), v11_(v11), v12_(v12), v13_(v13), v14_(v14), v15_(v15)
490 Пустое тело функции.
```

<a id="sym-1822079"></a>

## testing::internal::ValueArray15::operator ParamGenerator<T>

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 493 · function

```
testing::internal::ValueArray15::operator ParamGenerator<T>() const
```

Границы Ctags · строки 493–501

```
494 Объявляет — const T array[] = {static_cast<T>(v1_), static_cast<T>(v2_), static_cast<T>(v3_), static_cast<T>(v4_), static_cast<T>(v5_), static_cast<T>(v6_), static_cast<T>(v7_), static_cast<T>(v8_), static_cast<T>(v9_), static_cast<T>(v10_), static_cast<T>(v11_), static_cast<T>(v12_), static_cast<T>(v13_), static_cast<T>(v14_), static_cast<T>(v15_)};
500 Возвращает ValuesIn(array)
```

<a id="sym-1822080"></a>

## testing::internal::ValueArray15::operator =

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 505 · prototype

```
void testing::internal::ValueArray15::operator =(const ValueArray15 & other)
```

Комментарий исходника

```
No implementation - assignment is unsupported.
```

<a id="sym-1822081"></a>

## testing::internal::ValueArray16::ValueArray16

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 530 · function

```
testing::internal::ValueArray16::ValueArray16(T1 v1,T2 v2,T3 v3,T4 v4,T5 v5,T6 v6,T7 v7,T8 v8,T9 v9,T10 v10,T11 v11,T12 v12,T13 v13,T14 v14,T15 v15,T16 v16)
```

AST · строки 530–534

```
531 Инициализирует — : v1_(v1), v2_(v2), v3_(v3), v4_(v4), v5_(v5), v6_(v6), v7_(v7), v8_(v8), v9_(v9), v10_(v10), v11_(v11), v12_(v12), v13_(v13), v14_(v14), v15_(v15), v16_(v16)
534 Пустое тело функции.
```

<a id="sym-1822082"></a>

## testing::internal::ValueArray16::operator ParamGenerator<T>

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 537 · function

```
testing::internal::ValueArray16::operator ParamGenerator<T>() const
```

Границы Ctags · строки 537–545

```
538 Объявляет — const T array[] = {static_cast<T>(v1_), static_cast<T>(v2_), static_cast<T>(v3_), static_cast<T>(v4_), static_cast<T>(v5_), static_cast<T>(v6_), static_cast<T>(v7_), static_cast<T>(v8_), static_cast<T>(v9_), static_cast<T>(v10_), static_cast<T>(v11_), static_cast<T>(v12_), static_cast<T>(v13_), static_cast<T>(v14_), static_cast<T>(v15_), static_cast<T>(v16_)};
544 Возвращает ValuesIn(array)
```

<a id="sym-1822083"></a>

## testing::internal::ValueArray16::operator =

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 549 · prototype

```
void testing::internal::ValueArray16::operator =(const ValueArray16 & other)
```

Комментарий исходника

```
No implementation - assignment is unsupported.
```

<a id="sym-1822084"></a>

## testing::internal::ValueArray17::ValueArray17

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 575 · function

```
testing::internal::ValueArray17::ValueArray17(T1 v1,T2 v2,T3 v3,T4 v4,T5 v5,T6 v6,T7 v7,T8 v8,T9 v9,T10 v10,T11 v11,T12 v12,T13 v13,T14 v14,T15 v15,T16 v16,T17 v17)
```

AST · строки 575–579

```
577 Инициализирует — : v1_(v1), v2_(v2), v3_(v3), v4_(v4), v5_(v5), v6_(v6), v7_(v7), v8_(v8), v9_(v9), v10_(v10), v11_(v11), v12_(v12), v13_(v13), v14_(v14), v15_(v15), v16_(v16), v17_(v17)
579 Пустое тело функции.
```

<a id="sym-1822085"></a>

## testing::internal::ValueArray17::operator ParamGenerator<T>

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 582 · function

```
testing::internal::ValueArray17::operator ParamGenerator<T>() const
```

Границы Ctags · строки 582–590

```
583 Объявляет — const T array[] = {static_cast<T>(v1_), static_cast<T>(v2_), static_cast<T>(v3_), static_cast<T>(v4_), static_cast<T>(v5_), static_cast<T>(v6_), static_cast<T>(v7_), static_cast<T>(v8_), static_cast<T>(v9_), static_cast<T>(v10_), static_cast<T>(v11_), static_cast<T>(v12_), static_cast<T>(v13_), static_cast<T>(v14_), static_cast<T>(v15_), static_cast<T>(v16_), static_cast<T>(v17_)};
589 Возвращает ValuesIn(array)
```

<a id="sym-1822086"></a>

## testing::internal::ValueArray17::operator =

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 594 · prototype

```
void testing::internal::ValueArray17::operator =(const ValueArray17 & other)
```

Комментарий исходника

```
No implementation - assignment is unsupported.
```

<a id="sym-1822087"></a>

## testing::internal::ValueArray18::ValueArray18

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 621 · function

```
testing::internal::ValueArray18::ValueArray18(T1 v1,T2 v2,T3 v3,T4 v4,T5 v5,T6 v6,T7 v7,T8 v8,T9 v9,T10 v10,T11 v11,T12 v12,T13 v13,T14 v14,T15 v15,T16 v16,T17 v17,T18 v18)
```

AST · строки 621–625

```
623 Инициализирует — : v1_(v1), v2_(v2), v3_(v3), v4_(v4), v5_(v5), v6_(v6), v7_(v7), v8_(v8), v9_(v9), v10_(v10), v11_(v11), v12_(v12), v13_(v13), v14_(v14), v15_(v15), v16_(v16), v17_(v17), v18_(v18)
625 Пустое тело функции.
```

<a id="sym-1822088"></a>

## testing::internal::ValueArray18::operator ParamGenerator<T>

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 628 · function

```
testing::internal::ValueArray18::operator ParamGenerator<T>() const
```

Границы Ctags · строки 628–637

```
629 Объявляет — const T array[] = {static_cast<T>(v1_), static_cast<T>(v2_), static_cast<T>(v3_), static_cast<T>(v4_), static_cast<T>(v5_), static_cast<T>(v6_), static_cast<T>(v7_), static_cast<T>(v8_), static_cast<T>(v9_), static_cast<T>(v10_), static_cast<T>(v11_), static_cast<T>(v12_), static_cast<T>(v13_), static_cast<T>(v14_), static_cast<T>(v15_), static_cast<T>(v16_), static_cast<T>(v17_), static_cast<T>(v18_)};
636 Возвращает ValuesIn(array)
```

<a id="sym-1822089"></a>

## testing::internal::ValueArray18::operator =

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 641 · prototype

```
void testing::internal::ValueArray18::operator =(const ValueArray18 & other)
```

Комментарий исходника

```
No implementation - assignment is unsupported.
```

<a id="sym-1822090"></a>

## testing::internal::ValueArray19::ValueArray19

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 669 · function

```
testing::internal::ValueArray19::ValueArray19(T1 v1,T2 v2,T3 v3,T4 v4,T5 v5,T6 v6,T7 v7,T8 v8,T9 v9,T10 v10,T11 v11,T12 v12,T13 v13,T14 v14,T15 v15,T16 v16,T17 v17,T18 v18,T19 v19)
```

AST · строки 669–673

```
671 Инициализирует — : v1_(v1), v2_(v2), v3_(v3), v4_(v4), v5_(v5), v6_(v6), v7_(v7), v8_(v8), v9_(v9), v10_(v10), v11_(v11), v12_(v12), v13_(v13), v14_(v14), v15_(v15), v16_(v16), v17_(v17), v18_(v18), v19_(v19)
673 Пустое тело функции.
```

<a id="sym-1822091"></a>

## testing::internal::ValueArray19::operator ParamGenerator<T>

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 676 · function

```
testing::internal::ValueArray19::operator ParamGenerator<T>() const
```

Границы Ctags · строки 676–685

```
677 Объявляет — const T array[] = {static_cast<T>(v1_), static_cast<T>(v2_), static_cast<T>(v3_), static_cast<T>(v4_), static_cast<T>(v5_), static_cast<T>(v6_), static_cast<T>(v7_), static_cast<T>(v8_), static_cast<T>(v9_), static_cast<T>(v10_), static_cast<T>(v11_), static_cast<T>(v12_), static_cast<T>(v13_), static_cast<T>(v14_), static_cast<T>(v15_), static_cast<T>(v16_), static_cast<T>(v17_), static_cast<T>(v18_), static_cast<T>(v19_)};
684 Возвращает ValuesIn(array)
```

<a id="sym-1822092"></a>

## testing::internal::ValueArray19::operator =

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 689 · prototype

```
void testing::internal::ValueArray19::operator =(const ValueArray19 & other)
```

Комментарий исходника

```
No implementation - assignment is unsupported.
```

<a id="sym-1822093"></a>

## testing::internal::ValueArray20::ValueArray20

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 718 · function

```
testing::internal::ValueArray20::ValueArray20(T1 v1,T2 v2,T3 v3,T4 v4,T5 v5,T6 v6,T7 v7,T8 v8,T9 v9,T10 v10,T11 v11,T12 v12,T13 v13,T14 v14,T15 v15,T16 v16,T17 v17,T18 v18,T19 v19,T20 v20)
```

AST · строки 718–723

```
720 Инициализирует — : v1_(v1), v2_(v2), v3_(v3), v4_(v4), v5_(v5), v6_(v6), v7_(v7), v8_(v8), v9_(v9), v10_(v10), v11_(v11), v12_(v12), v13_(v13), v14_(v14), v15_(v15), v16_(v16), v17_(v17), v18_(v18), v19_(v19), v20_(v20)
723 Пустое тело функции.
```

<a id="sym-1822094"></a>

## testing::internal::ValueArray20::operator ParamGenerator<T>

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 726 · function

```
testing::internal::ValueArray20::operator ParamGenerator<T>() const
```

Границы Ctags · строки 726–735

```
727 Объявляет — const T array[] = {static_cast<T>(v1_), static_cast<T>(v2_), static_cast<T>(v3_), static_cast<T>(v4_), static_cast<T>(v5_), static_cast<T>(v6_), static_cast<T>(v7_), static_cast<T>(v8_), static_cast<T>(v9_), static_cast<T>(v10_), static_cast<T>(v11_), static_cast<T>(v12_), static_cast<T>(v13_), static_cast<T>(v14_), static_cast<T>(v15_), static_cast<T>(v16_), static_cast<T>(v17_), static_cast<T>(v18_), static_cast<T>(v19_), static_cast<T>(v20_)};
734 Возвращает ValuesIn(array)
```

<a id="sym-1822095"></a>

## testing::internal::ValueArray20::operator =

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 739 · prototype

```
void testing::internal::ValueArray20::operator =(const ValueArray20 & other)
```

Комментарий исходника

```
No implementation - assignment is unsupported.
```

<a id="sym-1822096"></a>

## testing::internal::ValueArray21::ValueArray21

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 770 · function

```
testing::internal::ValueArray21::ValueArray21(T1 v1,T2 v2,T3 v3,T4 v4,T5 v5,T6 v6,T7 v7,T8 v8,T9 v9,T10 v10,T11 v11,T12 v12,T13 v13,T14 v14,T15 v15,T16 v16,T17 v17,T18 v18,T19 v19,T20 v20,T21 v21)
```

AST · строки 770–775

```
772 Инициализирует — : v1_(v1), v2_(v2), v3_(v3), v4_(v4), v5_(v5), v6_(v6), v7_(v7), v8_(v8), v9_(v9), v10_(v10), v11_(v11), v12_(v12), v13_(v13), v14_(v14), v15_(v15), v16_(v16), v17_(v17), v18_(v18), v19_(v19), v20_(v20), v21_(v21)
775 Пустое тело функции.
```

<a id="sym-1822097"></a>

## testing::internal::ValueArray21::operator ParamGenerator<T>

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 778 · function

```
testing::internal::ValueArray21::operator ParamGenerator<T>() const
```

Границы Ctags · строки 778–788

```
779 Объявляет — const T array[] = {static_cast<T>(v1_), static_cast<T>(v2_), static_cast<T>(v3_), static_cast<T>(v4_), static_cast<T>(v5_), static_cast<T>(v6_), static_cast<T>(v7_), static_cast<T>(v8_), static_cast<T>(v9_), static_cast<T>(v10_), static_cast<T>(v11_), static_cast<T>(v12_), static_cast<T>(v13_), static_cast<T>(v14_), static_cast<T>(v15_), static_cast<T>(v16_), static_cast<T>(v17_), static_cast<T>(v18_), static_cast<T>(v19_), static_cast<T>(v20_), static_cast<T>(v21_)};
787 Возвращает ValuesIn(array)
```

<a id="sym-1822098"></a>

## testing::internal::ValueArray21::operator =

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 792 · prototype

```
void testing::internal::ValueArray21::operator =(const ValueArray21 & other)
```

Комментарий исходника

```
No implementation - assignment is unsupported.
```

<a id="sym-1822099"></a>

## testing::internal::ValueArray22::ValueArray22

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 824 · function

```
testing::internal::ValueArray22::ValueArray22(T1 v1,T2 v2,T3 v3,T4 v4,T5 v5,T6 v6,T7 v7,T8 v8,T9 v9,T10 v10,T11 v11,T12 v12,T13 v13,T14 v14,T15 v15,T16 v16,T17 v17,T18 v18,T19 v19,T20 v20,T21 v21,T22 v22)
```

AST · строки 824–829

```
826 Инициализирует — : v1_(v1), v2_(v2), v3_(v3), v4_(v4), v5_(v5), v6_(v6), v7_(v7), v8_(v8), v9_(v9), v10_(v10), v11_(v11), v12_(v12), v13_(v13), v14_(v14), v15_(v15), v16_(v16), v17_(v17), v18_(v18), v19_(v19), v20_(v20), v21_(v21), v22_(v22)
829 Пустое тело функции.
```

<a id="sym-1822100"></a>

## testing::internal::ValueArray22::operator ParamGenerator<T>

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 832 · function

```
testing::internal::ValueArray22::operator ParamGenerator<T>() const
```

Границы Ctags · строки 832–842

```
833 Объявляет — const T array[] = {static_cast<T>(v1_), static_cast<T>(v2_), static_cast<T>(v3_), static_cast<T>(v4_), static_cast<T>(v5_), static_cast<T>(v6_), static_cast<T>(v7_), static_cast<T>(v8_), static_cast<T>(v9_), static_cast<T>(v10_), static_cast<T>(v11_), static_cast<T>(v12_), static_cast<T>(v13_), static_cast<T>(v14_), static_cast<T>(v15_), static_cast<T>(v16_), static_cast<T>(v17_), static_cast<T>(v18_), static_cast<T>(v19_), static_cast<T>(v20_), static_cast<T>(v21_), static_cast<T>(v22_)};
841 Возвращает ValuesIn(array)
```

<a id="sym-1822101"></a>

## testing::internal::ValueArray22::operator =

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 846 · prototype

```
void testing::internal::ValueArray22::operator =(const ValueArray22 & other)
```

Комментарий исходника

```
No implementation - assignment is unsupported.
```

<a id="sym-1822102"></a>

## testing::internal::ValueArray23::ValueArray23

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 879 · function

```
testing::internal::ValueArray23::ValueArray23(T1 v1,T2 v2,T3 v3,T4 v4,T5 v5,T6 v6,T7 v7,T8 v8,T9 v9,T10 v10,T11 v11,T12 v12,T13 v13,T14 v14,T15 v15,T16 v16,T17 v17,T18 v18,T19 v19,T20 v20,T21 v21,T22 v22,T23 v23)
```

AST · строки 879–885

```
881 Инициализирует — : v1_(v1), v2_(v2), v3_(v3), v4_(v4), v5_(v5), v6_(v6), v7_(v7), v8_(v8), v9_(v9), v10_(v10), v11_(v11), v12_(v12), v13_(v13), v14_(v14), v15_(v15), v16_(v16), v17_(v17), v18_(v18), v19_(v19), v20_(v20), v21_(v21), v22_(v22), v23_(v23)
885 Пустое тело функции.
```

<a id="sym-1822103"></a>

## testing::internal::ValueArray23::operator ParamGenerator<T>

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 888 · function

```
testing::internal::ValueArray23::operator ParamGenerator<T>() const
```

Границы Ctags · строки 888–898

```
889 Объявляет — const T array[] = {static_cast<T>(v1_), static_cast<T>(v2_), static_cast<T>(v3_), static_cast<T>(v4_), static_cast<T>(v5_), static_cast<T>(v6_), static_cast<T>(v7_), static_cast<T>(v8_), static_cast<T>(v9_), static_cast<T>(v10_), static_cast<T>(v11_), static_cast<T>(v12_), static_cast<T>(v13_), static_cast<T>(v14_), static_cast<T>(v15_), static_cast<T>(v16_), static_cast<T>(v17_), static_cast<T>(v18_), static_cast<T>(v19_), static_cast<T>(v20_), static_cast<T>(v21_), static_cast<T>(v22_), static_cast<T>(v23_)};
897 Возвращает ValuesIn(array)
```

<a id="sym-1822104"></a>

## testing::internal::ValueArray23::operator =

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 902 · prototype

```
void testing::internal::ValueArray23::operator =(const ValueArray23 & other)
```

Комментарий исходника

```
No implementation - assignment is unsupported.
```

<a id="sym-1822105"></a>

## testing::internal::ValueArray24::ValueArray24

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 936 · function

```
testing::internal::ValueArray24::ValueArray24(T1 v1,T2 v2,T3 v3,T4 v4,T5 v5,T6 v6,T7 v7,T8 v8,T9 v9,T10 v10,T11 v11,T12 v12,T13 v13,T14 v14,T15 v15,T16 v16,T17 v17,T18 v18,T19 v19,T20 v20,T21 v21,T22 v22,T23 v23,T24 v24)
```

AST · строки 936–942

```
938 Инициализирует — : v1_(v1), v2_(v2), v3_(v3), v4_(v4), v5_(v5), v6_(v6), v7_(v7), v8_(v8), v9_(v9), v10_(v10), v11_(v11), v12_(v12), v13_(v13), v14_(v14), v15_(v15), v16_(v16), v17_(v17), v18_(v18), v19_(v19), v20_(v20), v21_(v21), v22_(v22), v23_(v23), v24_(v24)
942 Пустое тело функции.
```

<a id="sym-1822106"></a>

## testing::internal::ValueArray24::operator ParamGenerator<T>

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 945 · function

```
testing::internal::ValueArray24::operator ParamGenerator<T>() const
```

Границы Ctags · строки 945–956

```
946 Объявляет — const T array[] = {static_cast<T>(v1_), static_cast<T>(v2_), static_cast<T>(v3_), static_cast<T>(v4_), static_cast<T>(v5_), static_cast<T>(v6_), static_cast<T>(v7_), static_cast<T>(v8_), static_cast<T>(v9_), static_cast<T>(v10_), static_cast<T>(v11_), static_cast<T>(v12_), static_cast<T>(v13_), static_cast<T>(v14_), static_cast<T>(v15_), static_cast<T>(v16_), static_cast<T>(v17_), static_cast<T>(v18_), static_cast<T>(v19_), static_cast<T>(v20_), static_cast<T>(v21_), static_cast<T>(v22_), static_cast<T>(v23_), static_cast<T>(v24_)};
955 Возвращает ValuesIn(array)
```

<a id="sym-1822107"></a>

## testing::internal::ValueArray24::operator =

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 960 · prototype

```
void testing::internal::ValueArray24::operator =(const ValueArray24 & other)
```

Комментарий исходника

```
No implementation - assignment is unsupported.
```

<a id="sym-1822108"></a>

## testing::internal::ValueArray25::ValueArray25

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 995 · function

```
testing::internal::ValueArray25::ValueArray25(T1 v1,T2 v2,T3 v3,T4 v4,T5 v5,T6 v6,T7 v7,T8 v8,T9 v9,T10 v10,T11 v11,T12 v12,T13 v13,T14 v14,T15 v15,T16 v16,T17 v17,T18 v18,T19 v19,T20 v20,T21 v21,T22 v22,T23 v23,T24 v24,T25 v25)
```

AST · строки 995–1001

```
998 Инициализирует — : v1_(v1), v2_(v2), v3_(v3), v4_(v4), v5_(v5), v6_(v6), v7_(v7), v8_(v8), v9_(v9), v10_(v10), v11_(v11), v12_(v12), v13_(v13), v14_(v14), v15_(v15), v16_(v16), v17_(v17), v18_(v18), v19_(v19), v20_(v20), v21_(v21), v22_(v22), v23_(v23), v24_(v24), v25_(v25)
1001 Пустое тело функции.
```

<a id="sym-1822109"></a>

## testing::internal::ValueArray25::operator ParamGenerator<T>

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 1004 · function

```
testing::internal::ValueArray25::operator ParamGenerator<T>() const
```

Границы Ctags · строки 1004–1015

```
1005 Объявляет — const T array[] = {static_cast<T>(v1_), static_cast<T>(v2_), static_cast<T>(v3_), static_cast<T>(v4_), static_cast<T>(v5_), static_cast<T>(v6_), static_cast<T>(v7_), static_cast<T>(v8_), static_cast<T>(v9_), static_cast<T>(v10_), static_cast<T>(v11_), static_cast<T>(v12_), static_cast<T>(v13_), static_cast<T>(v14_), static_cast<T>(v15_), static_cast<T>(v16_), static_cast<T>(v17_), static_cast<T>(v18_), static_cast<T>(v19_), static_cast<T>(v20_), static_cast<T>(v21_), static_cast<T>(v22_), static_cast<T>(v23_), static_cast<T>(v24_), static_cast<T>(v25_)};
1014 Возвращает ValuesIn(array)
```

<a id="sym-1822110"></a>

## testing::internal::ValueArray25::operator =

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 1019 · prototype

```
void testing::internal::ValueArray25::operator =(const ValueArray25 & other)
```

Комментарий исходника

```
No implementation - assignment is unsupported.
```

<a id="sym-1822111"></a>

## testing::internal::ValueArray26::ValueArray26

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 1056 · function

```
testing::internal::ValueArray26::ValueArray26(T1 v1,T2 v2,T3 v3,T4 v4,T5 v5,T6 v6,T7 v7,T8 v8,T9 v9,T10 v10,T11 v11,T12 v12,T13 v13,T14 v14,T15 v15,T16 v16,T17 v17,T18 v18,T19 v19,T20 v20,T21 v21,T22 v22,T23 v23,T24 v24,T25 v25,T26 v26)
```

AST · строки 1056–1062

```
1059 Инициализирует — : v1_(v1), v2_(v2), v3_(v3), v4_(v4), v5_(v5), v6_(v6), v7_(v7), v8_(v8), v9_(v9), v10_(v10), v11_(v11), v12_(v12), v13_(v13), v14_(v14), v15_(v15), v16_(v16), v17_(v17), v18_(v18), v19_(v19), v20_(v20), v21_(v21), v22_(v22), v23_(v23), v24_(v24), v25_(v25), v26_(v26)
1062 Пустое тело функции.
```

<a id="sym-1822112"></a>

## testing::internal::ValueArray26::operator ParamGenerator<T>

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 1065 · function

```
testing::internal::ValueArray26::operator ParamGenerator<T>() const
```

Границы Ctags · строки 1065–1076

```
1066 Объявляет — const T array[] = {static_cast<T>(v1_), static_cast<T>(v2_), static_cast<T>(v3_), static_cast<T>(v4_), static_cast<T>(v5_), static_cast<T>(v6_), static_cast<T>(v7_), static_cast<T>(v8_), static_cast<T>(v9_), static_cast<T>(v10_), static_cast<T>(v11_), static_cast<T>(v12_), static_cast<T>(v13_), static_cast<T>(v14_), static_cast<T>(v15_), static_cast<T>(v16_), static_cast<T>(v17_), static_cast<T>(v18_), static_cast<T>(v19_), static_cast<T>(v20_), static_cast<T>(v21_), static_cast<T>(v22_), static_cast<T>(v23_), static_cast<T>(v24_), static_cast<T>(v25_), static_cast<T>(v26_)};
1075 Возвращает ValuesIn(array)
```

<a id="sym-1822113"></a>

## testing::internal::ValueArray26::operator =

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 1080 · prototype

```
void testing::internal::ValueArray26::operator =(const ValueArray26 & other)
```

Комментарий исходника

```
No implementation - assignment is unsupported.
```

<a id="sym-1822114"></a>

## testing::internal::ValueArray27::ValueArray27

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 1118 · function

```
testing::internal::ValueArray27::ValueArray27(T1 v1,T2 v2,T3 v3,T4 v4,T5 v5,T6 v6,T7 v7,T8 v8,T9 v9,T10 v10,T11 v11,T12 v12,T13 v13,T14 v14,T15 v15,T16 v16,T17 v17,T18 v18,T19 v19,T20 v20,T21 v21,T22 v22,T23 v23,T24 v24,T25 v25,T26 v26,T27 v27)
```

AST · строки 1118–1125

```
1121 Инициализирует — : v1_(v1), v2_(v2), v3_(v3), v4_(v4), v5_(v5), v6_(v6), v7_(v7), v8_(v8), v9_(v9), v10_(v10), v11_(v11), v12_(v12), v13_(v13), v14_(v14), v15_(v15), v16_(v16), v17_(v17), v18_(v18), v19_(v19), v20_(v20), v21_(v21), v22_(v22), v23_(v23), v24_(v24), v25_(v25), v26_(v26), v27_(v27)
1125 Пустое тело функции.
```

<a id="sym-1822115"></a>

## testing::internal::ValueArray27::operator ParamGenerator<T>

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 1128 · function

```
testing::internal::ValueArray27::operator ParamGenerator<T>() const
```

Границы Ctags · строки 1128–1140

```
1129 Объявляет — const T array[] = {static_cast<T>(v1_), static_cast<T>(v2_), static_cast<T>(v3_), static_cast<T>(v4_), static_cast<T>(v5_), static_cast<T>(v6_), static_cast<T>(v7_), static_cast<T>(v8_), static_cast<T>(v9_), static_cast<T>(v10_), static_cast<T>(v11_), static_cast<T>(v12_), static_cast<T>(v13_), static_cast<T>(v14_), static_cast<T>(v15_), static_cast<T>(v16_), static_cast<T>(v17_), static_cast<T>(v18_), static_cast<T>(v19_), static_cast<T>(v20_), static_cast<T>(v21_), static_cast<T>(v22_), static_cast<T>(v23_), static_cast<T>(v24_), static_cast<T>(v25_), static_cast<T>(v26_), static_cast<T>(v27_)};
1139 Возвращает ValuesIn(array)
```

<a id="sym-1822116"></a>

## testing::internal::ValueArray27::operator =

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 1144 · prototype

```
void testing::internal::ValueArray27::operator =(const ValueArray27 & other)
```

Комментарий исходника

```
No implementation - assignment is unsupported.
```

<a id="sym-1822117"></a>

## testing::internal::ValueArray28::ValueArray28

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 1183 · function

```
testing::internal::ValueArray28::ValueArray28(T1 v1,T2 v2,T3 v3,T4 v4,T5 v5,T6 v6,T7 v7,T8 v8,T9 v9,T10 v10,T11 v11,T12 v12,T13 v13,T14 v14,T15 v15,T16 v16,T17 v17,T18 v18,T19 v19,T20 v20,T21 v21,T22 v22,T23 v23,T24 v24,T25 v25,T26 v26,T27 v27,T28 v28)
```

AST · строки 1183–1190

```
1186 Инициализирует — : v1_(v1), v2_(v2), v3_(v3), v4_(v4), v5_(v5), v6_(v6), v7_(v7), v8_(v8), v9_(v9), v10_(v10), v11_(v11), v12_(v12), v13_(v13), v14_(v14), v15_(v15), v16_(v16), v17_(v17), v18_(v18), v19_(v19), v20_(v20), v21_(v21), v22_(v22), v23_(v23), v24_(v24), v25_(v25), v26_(v26), v27_(v27), v28_(v28)
1190 Пустое тело функции.
```

<a id="sym-1822118"></a>

## testing::internal::ValueArray28::operator ParamGenerator<T>

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 1193 · function

```
testing::internal::ValueArray28::operator ParamGenerator<T>() const
```

Границы Ctags · строки 1193–1205

```
1194 Объявляет — const T array[] = {static_cast<T>(v1_), static_cast<T>(v2_), static_cast<T>(v3_), static_cast<T>(v4_), static_cast<T>(v5_), static_cast<T>(v6_), static_cast<T>(v7_), static_cast<T>(v8_), static_cast<T>(v9_), static_cast<T>(v10_), static_cast<T>(v11_), static_cast<T>(v12_), static_cast<T>(v13_), static_cast<T>(v14_), static_cast<T>(v15_), static_cast<T>(v16_), static_cast<T>(v17_), static_cast<T>(v18_), static_cast<T>(v19_), static_cast<T>(v20_), static_cast<T>(v21_), static_cast<T>(v22_), static_cast<T>(v23_), static_cast<T>(v24_), static_cast<T>(v25_), static_cast<T>(v26_), static_cast<T>(v27_), static_cast<T>(v28_)};
1204 Возвращает ValuesIn(array)
```

<a id="sym-1822119"></a>

## testing::internal::ValueArray28::operator =

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 1209 · prototype

```
void testing::internal::ValueArray28::operator =(const ValueArray28 & other)
```

Комментарий исходника

```
No implementation - assignment is unsupported.
```

<a id="sym-1822120"></a>

## testing::internal::ValueArray29::ValueArray29

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 1249 · function

```
testing::internal::ValueArray29::ValueArray29(T1 v1,T2 v2,T3 v3,T4 v4,T5 v5,T6 v6,T7 v7,T8 v8,T9 v9,T10 v10,T11 v11,T12 v12,T13 v13,T14 v14,T15 v15,T16 v16,T17 v17,T18 v18,T19 v19,T20 v20,T21 v21,T22 v22,T23 v23,T24 v24,T25 v25,T26 v26,T27 v27,T28 v28,T29 v29)
```

AST · строки 1249–1256

```
1252 Инициализирует — : v1_(v1), v2_(v2), v3_(v3), v4_(v4), v5_(v5), v6_(v6), v7_(v7), v8_(v8), v9_(v9), v10_(v10), v11_(v11), v12_(v12), v13_(v13), v14_(v14), v15_(v15), v16_(v16), v17_(v17), v18_(v18), v19_(v19), v20_(v20), v21_(v21), v22_(v22), v23_(v23), v24_(v24), v25_(v25), v26_(v26), v27_(v27), v28_(v28), v29_(v29)
1256 Пустое тело функции.
```

<a id="sym-1822121"></a>

## testing::internal::ValueArray29::operator ParamGenerator<T>

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 1259 · function

```
testing::internal::ValueArray29::operator ParamGenerator<T>() const
```

Границы Ctags · строки 1259–1271

```
1260 Объявляет — const T array[] = {static_cast<T>(v1_), static_cast<T>(v2_), static_cast<T>(v3_), static_cast<T>(v4_), static_cast<T>(v5_), static_cast<T>(v6_), static_cast<T>(v7_), static_cast<T>(v8_), static_cast<T>(v9_), static_cast<T>(v10_), static_cast<T>(v11_), static_cast<T>(v12_), static_cast<T>(v13_), static_cast<T>(v14_), static_cast<T>(v15_), static_cast<T>(v16_), static_cast<T>(v17_), static_cast<T>(v18_), static_cast<T>(v19_), static_cast<T>(v20_), static_cast<T>(v21_), static_cast<T>(v22_), static_cast<T>(v23_), static_cast<T>(v24_), static_cast<T>(v25_), static_cast<T>(v26_), static_cast<T>(v27_), static_cast<T>(v28_), static_cast<T>(v29_)};
1270 Возвращает ValuesIn(array)
```

<a id="sym-1822122"></a>

## testing::internal::ValueArray29::operator =

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 1275 · prototype

```
void testing::internal::ValueArray29::operator =(const ValueArray29 & other)
```

Комментарий исходника

```
No implementation - assignment is unsupported.
```

<a id="sym-1822123"></a>

## testing::internal::ValueArray30::ValueArray30

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 1316 · function

```
testing::internal::ValueArray30::ValueArray30(T1 v1,T2 v2,T3 v3,T4 v4,T5 v5,T6 v6,T7 v7,T8 v8,T9 v9,T10 v10,T11 v11,T12 v12,T13 v13,T14 v14,T15 v15,T16 v16,T17 v17,T18 v18,T19 v19,T20 v20,T21 v21,T22 v22,T23 v23,T24 v24,T25 v25,T26 v26,T27 v27,T28 v28,T29 v29,T30 v30)
```

AST · строки 1316–1324

```
1319 Инициализирует — : v1_(v1), v2_(v2), v3_(v3), v4_(v4), v5_(v5), v6_(v6), v7_(v7), v8_(v8), v9_(v9), v10_(v10), v11_(v11), v12_(v12), v13_(v13), v14_(v14), v15_(v15), v16_(v16), v17_(v17), v18_(v18), v19_(v19), v20_(v20), v21_(v21), v22_(v22), v23_(v23), v24_(v24), v25_(v25), v26_(v26), v27_(v27), v28_(v28), v29_(v29), v30_(v30)
1324 Пустое тело функции.
```

<a id="sym-1822124"></a>

## testing::internal::ValueArray30::operator ParamGenerator<T>

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 1327 · function

```
testing::internal::ValueArray30::operator ParamGenerator<T>() const
```

Границы Ctags · строки 1327–1340

```
1328 Объявляет — const T array[] = {static_cast<T>(v1_), static_cast<T>(v2_), static_cast<T>(v3_), static_cast<T>(v4_), static_cast<T>(v5_), static_cast<T>(v6_), static_cast<T>(v7_), static_cast<T>(v8_), static_cast<T>(v9_), static_cast<T>(v10_), static_cast<T>(v11_), static_cast<T>(v12_), static_cast<T>(v13_), static_cast<T>(v14_), static_cast<T>(v15_), static_cast<T>(v16_), static_cast<T>(v17_), static_cast<T>(v18_), static_cast<T>(v19_), static_cast<T>(v20_), static_cast<T>(v21_), static_cast<T>(v22_), static_cast<T>(v23_), static_cast<T>(v24_), static_cast<T>(v25_), static_cast<T>(v26_), static_cast<T>(v27_), static_cast<T>(v28_), static_cast<T>(v29_), static_cast<T>(v30_)};
1339 Возвращает ValuesIn(array)
```

<a id="sym-1822125"></a>

## testing::internal::ValueArray30::operator =

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 1344 · prototype

```
void testing::internal::ValueArray30::operator =(const ValueArray30 & other)
```

Комментарий исходника

```
No implementation - assignment is unsupported.
```

<a id="sym-1822126"></a>

## testing::internal::ValueArray31::ValueArray31

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 1387 · function

```
testing::internal::ValueArray31::ValueArray31(T1 v1,T2 v2,T3 v3,T4 v4,T5 v5,T6 v6,T7 v7,T8 v8,T9 v9,T10 v10,T11 v11,T12 v12,T13 v13,T14 v14,T15 v15,T16 v16,T17 v17,T18 v18,T19 v19,T20 v20,T21 v21,T22 v22,T23 v23,T24 v24,T25 v25,T26 v26,T27 v27,T28 v28,T29 v29,T30 v30,T31 v31)
```

AST · строки 1387–1395

```
1390 Инициализирует — : v1_(v1), v2_(v2), v3_(v3), v4_(v4), v5_(v5), v6_(v6), v7_(v7), v8_(v8), v9_(v9), v10_(v10), v11_(v11), v12_(v12), v13_(v13), v14_(v14), v15_(v15), v16_(v16), v17_(v17), v18_(v18), v19_(v19), v20_(v20), v21_(v21), v22_(v22), v23_(v23), v24_(v24), v25_(v25), v26_(v26), v27_(v27), v28_(v28), v29_(v29), v30_(v30), v31_(v31)
1395 Пустое тело функции.
```

<a id="sym-1822127"></a>

## testing::internal::ValueArray31::operator ParamGenerator<T>

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 1398 · function

```
testing::internal::ValueArray31::operator ParamGenerator<T>() const
```

Границы Ctags · строки 1398–1411

```
1399 Объявляет — const T array[] = {static_cast<T>(v1_), static_cast<T>(v2_), static_cast<T>(v3_), static_cast<T>(v4_), static_cast<T>(v5_), static_cast<T>(v6_), static_cast<T>(v7_), static_cast<T>(v8_), static_cast<T>(v9_), static_cast<T>(v10_), static_cast<T>(v11_), static_cast<T>(v12_), static_cast<T>(v13_), static_cast<T>(v14_), static_cast<T>(v15_), static_cast<T>(v16_), static_cast<T>(v17_), static_cast<T>(v18_), static_cast<T>(v19_), static_cast<T>(v20_), static_cast<T>(v21_), static_cast<T>(v22_), static_cast<T>(v23_), static_cast<T>(v24_), static_cast<T>(v25_), static_cast<T>(v26_), static_cast<T>(v27_), static_cast<T>(v28_), static_cast<T>(v29_), static_cast<T>(v30_), static_cast<T>(v31_)};
1410 Возвращает ValuesIn(array)
```

<a id="sym-1822128"></a>

## testing::internal::ValueArray31::operator =

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 1415 · prototype

```
void testing::internal::ValueArray31::operator =(const ValueArray31 & other)
```

Комментарий исходника

```
No implementation - assignment is unsupported.
```

<a id="sym-1822129"></a>

## testing::internal::ValueArray32::ValueArray32

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 1459 · function

```
testing::internal::ValueArray32::ValueArray32(T1 v1,T2 v2,T3 v3,T4 v4,T5 v5,T6 v6,T7 v7,T8 v8,T9 v9,T10 v10,T11 v11,T12 v12,T13 v13,T14 v14,T15 v15,T16 v16,T17 v17,T18 v18,T19 v19,T20 v20,T21 v21,T22 v22,T23 v23,T24 v24,T25 v25,T26 v26,T27 v27,T28 v28,T29 v29,T30 v30,T31 v31,T32 v32)
```

AST · строки 1459–1467

```
1462 Инициализирует — : v1_(v1), v2_(v2), v3_(v3), v4_(v4), v5_(v5), v6_(v6), v7_(v7), v8_(v8), v9_(v9), v10_(v10), v11_(v11), v12_(v12), v13_(v13), v14_(v14), v15_(v15), v16_(v16), v17_(v17), v18_(v18), v19_(v19), v20_(v20), v21_(v21), v22_(v22), v23_(v23), v24_(v24), v25_(v25), v26_(v26), v27_(v27), v28_(v28), v29_(v29), v30_(v30), v31_(v31), v32_(v32)
1467 Пустое тело функции.
```

<a id="sym-1822130"></a>

## testing::internal::ValueArray32::operator ParamGenerator<T>

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 1470 · function

```
testing::internal::ValueArray32::operator ParamGenerator<T>() const
```

Границы Ctags · строки 1470–1483

```
1471 Объявляет — const T array[] = {static_cast<T>(v1_), static_cast<T>(v2_), static_cast<T>(v3_), static_cast<T>(v4_), static_cast<T>(v5_), static_cast<T>(v6_), static_cast<T>(v7_), static_cast<T>(v8_), static_cast<T>(v9_), static_cast<T>(v10_), static_cast<T>(v11_), static_cast<T>(v12_), static_cast<T>(v13_), static_cast<T>(v14_), static_cast<T>(v15_), static_cast<T>(v16_), static_cast<T>(v17_), static_cast<T>(v18_), static_cast<T>(v19_), static_cast<T>(v20_), static_cast<T>(v21_), static_cast<T>(v22_), static_cast<T>(v23_), static_cast<T>(v24_), static_cast<T>(v25_), static_cast<T>(v26_), static_cast<T>(v27_), static_cast<T>(v28_), static_cast<T>(v29_), static_cast<T>(v30_), static_cast<T>(v31_), static_cast<T>(v32_)};
1482 Возвращает ValuesIn(array)
```

<a id="sym-1822131"></a>

## testing::internal::ValueArray32::operator =

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 1487 · prototype

```
void testing::internal::ValueArray32::operator =(const ValueArray32 & other)
```

Комментарий исходника

```
No implementation - assignment is unsupported.
```

<a id="sym-1822132"></a>

## testing::internal::ValueArray33::ValueArray33

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 1532 · function

```
testing::internal::ValueArray33::ValueArray33(T1 v1,T2 v2,T3 v3,T4 v4,T5 v5,T6 v6,T7 v7,T8 v8,T9 v9,T10 v10,T11 v11,T12 v12,T13 v13,T14 v14,T15 v15,T16 v16,T17 v17,T18 v18,T19 v19,T20 v20,T21 v21,T22 v22,T23 v23,T24 v24,T25 v25,T26 v26,T27 v27,T28 v28,T29 v29,T30 v30,T31 v31,T32 v32,T33 v33)
```

AST · строки 1532–1541

```
1536 Инициализирует — : v1_(v1), v2_(v2), v3_(v3), v4_(v4), v5_(v5), v6_(v6), v7_(v7), v8_(v8), v9_(v9), v10_(v10), v11_(v11), v12_(v12), v13_(v13), v14_(v14), v15_(v15), v16_(v16), v17_(v17), v18_(v18), v19_(v19), v20_(v20), v21_(v21), v22_(v22), v23_(v23), v24_(v24), v25_(v25), v26_(v26), v27_(v27), v28_(v28), v29_(v29), v30_(v30), v31_(v31), v32_(v32), v33_(v33)
1541 Пустое тело функции.
```

<a id="sym-1822133"></a>

## testing::internal::ValueArray33::operator ParamGenerator<T>

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 1544 · function

```
testing::internal::ValueArray33::operator ParamGenerator<T>() const
```

Границы Ctags · строки 1544–1558

```
1545 Объявляет — const T array[] = {static_cast<T>(v1_), static_cast<T>(v2_), static_cast<T>(v3_), static_cast<T>(v4_), static_cast<T>(v5_), static_cast<T>(v6_), static_cast<T>(v7_), static_cast<T>(v8_), static_cast<T>(v9_), static_cast<T>(v10_), static_cast<T>(v11_), static_cast<T>(v12_), static_cast<T>(v13_), static_cast<T>(v14_), static_cast<T>(v15_), static_cast<T>(v16_), static_cast<T>(v17_), static_cast<T>(v18_), static_cast<T>(v19_), static_cast<T>(v20_), static_cast<T>(v21_), static_cast<T>(v22_), static_cast<T>(v23_), static_cast<T>(v24_), static_cast<T>(v25_), static_cast<T>(v26_), static_cast<T>(v27_), static_cast<T>(v28_), static_cast<T>(v29_), static_cast<T>(v30_), static_cast<T>(v31_), static_cast<T>(v32_), static_cast<T>(v33_)};
1557 Возвращает ValuesIn(array)
```

<a id="sym-1822134"></a>

## testing::internal::ValueArray33::operator =

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 1562 · prototype

```
void testing::internal::ValueArray33::operator =(const ValueArray33 & other)
```

Комментарий исходника

```
No implementation - assignment is unsupported.
```

<a id="sym-1822135"></a>

## testing::internal::ValueArray34::ValueArray34

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 1608 · function

```
testing::internal::ValueArray34::ValueArray34(T1 v1,T2 v2,T3 v3,T4 v4,T5 v5,T6 v6,T7 v7,T8 v8,T9 v9,T10 v10,T11 v11,T12 v12,T13 v13,T14 v14,T15 v15,T16 v16,T17 v17,T18 v18,T19 v19,T20 v20,T21 v21,T22 v22,T23 v23,T24 v24,T25 v25,T26 v26,T27 v27,T28 v28,T29 v29,T30 v30,T31 v31,T32 v32,T33 v33,T34 v34)
```

AST · строки 1608–1617

```
1612 Инициализирует — : v1_(v1), v2_(v2), v3_(v3), v4_(v4), v5_(v5), v6_(v6), v7_(v7), v8_(v8), v9_(v9), v10_(v10), v11_(v11), v12_(v12), v13_(v13), v14_(v14), v15_(v15), v16_(v16), v17_(v17), v18_(v18), v19_(v19), v20_(v20), v21_(v21), v22_(v22), v23_(v23), v24_(v24), v25_(v25), v26_(v26), v27_(v27), v28_(v28), v29_(v29), v30_(v30), v31_(v31), v32_(v32), v33_(v33), v34_(v34)
1617 Пустое тело функции.
```

<a id="sym-1822136"></a>

## testing::internal::ValueArray34::operator ParamGenerator<T>

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 1620 · function

```
testing::internal::ValueArray34::operator ParamGenerator<T>() const
```

Границы Ctags · строки 1620–1634

```
1621 Объявляет — const T array[] = {static_cast<T>(v1_), static_cast<T>(v2_), static_cast<T>(v3_), static_cast<T>(v4_), static_cast<T>(v5_), static_cast<T>(v6_), static_cast<T>(v7_), static_cast<T>(v8_), static_cast<T>(v9_), static_cast<T>(v10_), static_cast<T>(v11_), static_cast<T>(v12_), static_cast<T>(v13_), static_cast<T>(v14_), static_cast<T>(v15_), static_cast<T>(v16_), static_cast<T>(v17_), static_cast<T>(v18_), static_cast<T>(v19_), static_cast<T>(v20_), static_cast<T>(v21_), static_cast<T>(v22_), static_cast<T>(v23_), static_cast<T>(v24_), static_cast<T>(v25_), static_cast<T>(v26_), static_cast<T>(v27_), static_cast<T>(v28_), static_cast<T>(v29_), static_cast<T>(v30_), static_cast<T>(v31_), static_cast<T>(v32_), static_cast<T>(v33_), static_cast<T>(v34_)};
1633 Возвращает ValuesIn(array)
```

<a id="sym-1822137"></a>

## testing::internal::ValueArray34::operator =

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 1638 · prototype

```
void testing::internal::ValueArray34::operator =(const ValueArray34 & other)
```

Комментарий исходника

```
No implementation - assignment is unsupported.
```

<a id="sym-1822138"></a>

## testing::internal::ValueArray35::ValueArray35

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 1685 · function

```
testing::internal::ValueArray35::ValueArray35(T1 v1,T2 v2,T3 v3,T4 v4,T5 v5,T6 v6,T7 v7,T8 v8,T9 v9,T10 v10,T11 v11,T12 v12,T13 v13,T14 v14,T15 v15,T16 v16,T17 v17,T18 v18,T19 v19,T20 v20,T21 v21,T22 v22,T23 v23,T24 v24,T25 v25,T26 v26,T27 v27,T28 v28,T29 v29,T30 v30,T31 v31,T32 v32,T33 v33,T34 v34,T35 v35)
```

AST · строки 1685–1694

```
1689 Инициализирует — : v1_(v1), v2_(v2), v3_(v3), v4_(v4), v5_(v5), v6_(v6), v7_(v7), v8_(v8), v9_(v9), v10_(v10), v11_(v11), v12_(v12), v13_(v13), v14_(v14), v15_(v15), v16_(v16), v17_(v17), v18_(v18), v19_(v19), v20_(v20), v21_(v21), v22_(v22), v23_(v23), v24_(v24), v25_(v25), v26_(v26), v27_(v27), v28_(v28), v29_(v29), v30_(v30), v31_(v31), v32_(v32), v33_(v33), v34_(v34), v35_(v35)
1694 Пустое тело функции.
```

<a id="sym-1822139"></a>

## testing::internal::ValueArray35::operator ParamGenerator<T>

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 1697 · function

```
testing::internal::ValueArray35::operator ParamGenerator<T>() const
```

Границы Ctags · строки 1697–1711

```
1698 Объявляет — const T array[] = {static_cast<T>(v1_), static_cast<T>(v2_), static_cast<T>(v3_), static_cast<T>(v4_), static_cast<T>(v5_), static_cast<T>(v6_), static_cast<T>(v7_), static_cast<T>(v8_), static_cast<T>(v9_), static_cast<T>(v10_), static_cast<T>(v11_), static_cast<T>(v12_), static_cast<T>(v13_), static_cast<T>(v14_), static_cast<T>(v15_), static_cast<T>(v16_), static_cast<T>(v17_), static_cast<T>(v18_), static_cast<T>(v19_), static_cast<T>(v20_), static_cast<T>(v21_), static_cast<T>(v22_), static_cast<T>(v23_), static_cast<T>(v24_), static_cast<T>(v25_), static_cast<T>(v26_), static_cast<T>(v27_), static_cast<T>(v28_), static_cast<T>(v29_), static_cast<T>(v30_), static_cast<T>(v31_), static_cast<T>(v32_), static_cast<T>(v33_), static_cast<T>(v34_), static_cast<T>(v35_)};
1710 Возвращает ValuesIn(array)
```

<a id="sym-1822140"></a>

## testing::internal::ValueArray35::operator =

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 1715 · prototype

```
void testing::internal::ValueArray35::operator =(const ValueArray35 & other)
```

Комментарий исходника

```
No implementation - assignment is unsupported.
```

<a id="sym-1822141"></a>

## testing::internal::ValueArray36::ValueArray36

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 1764 · function

```
testing::internal::ValueArray36::ValueArray36(T1 v1,T2 v2,T3 v3,T4 v4,T5 v5,T6 v6,T7 v7,T8 v8,T9 v9,T10 v10,T11 v11,T12 v12,T13 v13,T14 v14,T15 v15,T16 v16,T17 v17,T18 v18,T19 v19,T20 v20,T21 v21,T22 v22,T23 v23,T24 v24,T25 v25,T26 v26,T27 v27,T28 v28,T29 v29,T30 v30,T31 v31,T32 v32,T33 v33,T34 v34,T35 v35,T36 v36)
```

AST · строки 1764–1773

```
1768 Инициализирует — : v1_(v1), v2_(v2), v3_(v3), v4_(v4), v5_(v5), v6_(v6), v7_(v7), v8_(v8), v9_(v9), v10_(v10), v11_(v11), v12_(v12), v13_(v13), v14_(v14), v15_(v15), v16_(v16), v17_(v17), v18_(v18), v19_(v19), v20_(v20), v21_(v21), v22_(v22), v23_(v23), v24_(v24), v25_(v25), v26_(v26), v27_(v27), v28_(v28), v29_(v29), v30_(v30), v31_(v31), v32_(v32), v33_(v33), v34_(v34), v35_(v35), v36_(v36)
1773 Пустое тело функции.
```

<a id="sym-1822142"></a>

## testing::internal::ValueArray36::operator ParamGenerator<T>

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 1776 · function

```
testing::internal::ValueArray36::operator ParamGenerator<T>() const
```

Границы Ctags · строки 1776–1791

```
1777 Объявляет — const T array[] = {static_cast<T>(v1_), static_cast<T>(v2_), static_cast<T>(v3_), static_cast<T>(v4_), static_cast<T>(v5_), static_cast<T>(v6_), static_cast<T>(v7_), static_cast<T>(v8_), static_cast<T>(v9_), static_cast<T>(v10_), static_cast<T>(v11_), static_cast<T>(v12_), static_cast<T>(v13_), static_cast<T>(v14_), static_cast<T>(v15_), static_cast<T>(v16_), static_cast<T>(v17_), static_cast<T>(v18_), static_cast<T>(v19_), static_cast<T>(v20_), static_cast<T>(v21_), static_cast<T>(v22_), static_cast<T>(v23_), static_cast<T>(v24_), static_cast<T>(v25_), static_cast<T>(v26_), static_cast<T>(v27_), static_cast<T>(v28_), static_cast<T>(v29_), static_cast<T>(v30_), static_cast<T>(v31_), static_cast<T>(v32_), static_cast<T>(v33_), static_cast<T>(v34_), static_cast<T>(v35_), static_cast<T>(v36_)};
1790 Возвращает ValuesIn(array)
```

<a id="sym-1822143"></a>

## testing::internal::ValueArray36::operator =

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 1795 · prototype

```
void testing::internal::ValueArray36::operator =(const ValueArray36 & other)
```

Комментарий исходника

```
No implementation - assignment is unsupported.
```

<a id="sym-1822144"></a>

## testing::internal::ValueArray37::ValueArray37

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 1845 · function

```
testing::internal::ValueArray37::ValueArray37(T1 v1,T2 v2,T3 v3,T4 v4,T5 v5,T6 v6,T7 v7,T8 v8,T9 v9,T10 v10,T11 v11,T12 v12,T13 v13,T14 v14,T15 v15,T16 v16,T17 v17,T18 v18,T19 v19,T20 v20,T21 v21,T22 v22,T23 v23,T24 v24,T25 v25,T26 v26,T27 v27,T28 v28,T29 v29,T30 v30,T31 v31,T32 v32,T33 v33,T34 v34,T35 v35,T36 v36,T37 v37)
```

AST · строки 1845–1855

```
1849 Инициализирует — : v1_(v1), v2_(v2), v3_(v3), v4_(v4), v5_(v5), v6_(v6), v7_(v7), v8_(v8), v9_(v9), v10_(v10), v11_(v11), v12_(v12), v13_(v13), v14_(v14), v15_(v15), v16_(v16), v17_(v17), v18_(v18), v19_(v19), v20_(v20), v21_(v21), v22_(v22), v23_(v23), v24_(v24), v25_(v25), v26_(v26), v27_(v27), v28_(v28), v29_(v29), v30_(v30), v31_(v31), v32_(v32), v33_(v33), v34_(v34), v35_(v35), v36_(v36), v37_(v37)
1855 Пустое тело функции.
```

<a id="sym-1822145"></a>

## testing::internal::ValueArray37::operator ParamGenerator<T>

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 1858 · function

```
testing::internal::ValueArray37::operator ParamGenerator<T>() const
```

Границы Ctags · строки 1858–1873

```
1859 Объявляет — const T array[] = {static_cast<T>(v1_), static_cast<T>(v2_), static_cast<T>(v3_), static_cast<T>(v4_), static_cast<T>(v5_), static_cast<T>(v6_), static_cast<T>(v7_), static_cast<T>(v8_), static_cast<T>(v9_), static_cast<T>(v10_), static_cast<T>(v11_), static_cast<T>(v12_), static_cast<T>(v13_), static_cast<T>(v14_), static_cast<T>(v15_), static_cast<T>(v16_), static_cast<T>(v17_), static_cast<T>(v18_), static_cast<T>(v19_), static_cast<T>(v20_), static_cast<T>(v21_), static_cast<T>(v22_), static_cast<T>(v23_), static_cast<T>(v24_), static_cast<T>(v25_), static_cast<T>(v26_), static_cast<T>(v27_), static_cast<T>(v28_), static_cast<T>(v29_), static_cast<T>(v30_), static_cast<T>(v31_), static_cast<T>(v32_), static_cast<T>(v33_), static_cast<T>(v34_), static_cast<T>(v35_), static_cast<T>(v36_), static_cast<T>(v37_)};
1872 Возвращает ValuesIn(array)
```

<a id="sym-1822146"></a>

## testing::internal::ValueArray37::operator =

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 1877 · prototype

```
void testing::internal::ValueArray37::operator =(const ValueArray37 & other)
```

Комментарий исходника

```
No implementation - assignment is unsupported.
```

<a id="sym-1822147"></a>

## testing::internal::ValueArray38::ValueArray38

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 1928 · function

```
testing::internal::ValueArray38::ValueArray38(T1 v1,T2 v2,T3 v3,T4 v4,T5 v5,T6 v6,T7 v7,T8 v8,T9 v9,T10 v10,T11 v11,T12 v12,T13 v13,T14 v14,T15 v15,T16 v16,T17 v17,T18 v18,T19 v19,T20 v20,T21 v21,T22 v22,T23 v23,T24 v24,T25 v25,T26 v26,T27 v27,T28 v28,T29 v29,T30 v30,T31 v31,T32 v32,T33 v33,T34 v34,T35 v35,T36 v36,T37 v37,T38 v38)
```

AST · строки 1928–1938

```
1932 Инициализирует — : v1_(v1), v2_(v2), v3_(v3), v4_(v4), v5_(v5), v6_(v6), v7_(v7), v8_(v8), v9_(v9), v10_(v10), v11_(v11), v12_(v12), v13_(v13), v14_(v14), v15_(v15), v16_(v16), v17_(v17), v18_(v18), v19_(v19), v20_(v20), v21_(v21), v22_(v22), v23_(v23), v24_(v24), v25_(v25), v26_(v26), v27_(v27), v28_(v28), v29_(v29), v30_(v30), v31_(v31), v32_(v32), v33_(v33), v34_(v34), v35_(v35), v36_(v36), v37_(v37), v38_(v38)
1938 Пустое тело функции.
```

<a id="sym-1822148"></a>

## testing::internal::ValueArray38::operator ParamGenerator<T>

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 1941 · function

```
testing::internal::ValueArray38::operator ParamGenerator<T>() const
```

Границы Ctags · строки 1941–1956

```
1942 Объявляет — const T array[] = {static_cast<T>(v1_), static_cast<T>(v2_), static_cast<T>(v3_), static_cast<T>(v4_), static_cast<T>(v5_), static_cast<T>(v6_), static_cast<T>(v7_), static_cast<T>(v8_), static_cast<T>(v9_), static_cast<T>(v10_), static_cast<T>(v11_), static_cast<T>(v12_), static_cast<T>(v13_), static_cast<T>(v14_), static_cast<T>(v15_), static_cast<T>(v16_), static_cast<T>(v17_), static_cast<T>(v18_), static_cast<T>(v19_), static_cast<T>(v20_), static_cast<T>(v21_), static_cast<T>(v22_), static_cast<T>(v23_), static_cast<T>(v24_), static_cast<T>(v25_), static_cast<T>(v26_), static_cast<T>(v27_), static_cast<T>(v28_), static_cast<T>(v29_), static_cast<T>(v30_), static_cast<T>(v31_), static_cast<T>(v32_), static_cast<T>(v33_), static_cast<T>(v34_), static_cast<T>(v35_), static_cast<T>(v36_), static_cast<T>(v37_), static_cast<T>(v38_)};
1955 Возвращает ValuesIn(array)
```

<a id="sym-1822149"></a>

## testing::internal::ValueArray38::operator =

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 1960 · prototype

```
void testing::internal::ValueArray38::operator =(const ValueArray38 & other)
```

Комментарий исходника

```
No implementation - assignment is unsupported.
```

<a id="sym-1822150"></a>

## testing::internal::ValueArray39::ValueArray39

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 2012 · function

```
testing::internal::ValueArray39::ValueArray39(T1 v1,T2 v2,T3 v3,T4 v4,T5 v5,T6 v6,T7 v7,T8 v8,T9 v9,T10 v10,T11 v11,T12 v12,T13 v13,T14 v14,T15 v15,T16 v16,T17 v17,T18 v18,T19 v19,T20 v20,T21 v21,T22 v22,T23 v23,T24 v24,T25 v25,T26 v26,T27 v27,T28 v28,T29 v29,T30 v30,T31 v31,T32 v32,T33 v33,T34 v34,T35 v35,T36 v36,T37 v37,T38 v38,T39 v39)
```

AST · строки 2012–2022

```
2016 Инициализирует — : v1_(v1), v2_(v2), v3_(v3), v4_(v4), v5_(v5), v6_(v6), v7_(v7), v8_(v8), v9_(v9), v10_(v10), v11_(v11), v12_(v12), v13_(v13), v14_(v14), v15_(v15), v16_(v16), v17_(v17), v18_(v18), v19_(v19), v20_(v20), v21_(v21), v22_(v22), v23_(v23), v24_(v24), v25_(v25), v26_(v26), v27_(v27), v28_(v28), v29_(v29), v30_(v30), v31_(v31), v32_(v32), v33_(v33), v34_(v34), v35_(v35), v36_(v36), v37_(v37), v38_(v38), v39_(v39)
2022 Пустое тело функции.
```

<a id="sym-1822151"></a>

## testing::internal::ValueArray39::operator ParamGenerator<T>

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 2025 · function

```
testing::internal::ValueArray39::operator ParamGenerator<T>() const
```

Границы Ctags · строки 2025–2041

```
2026 Объявляет — const T array[] = {static_cast<T>(v1_), static_cast<T>(v2_), static_cast<T>(v3_), static_cast<T>(v4_), static_cast<T>(v5_), static_cast<T>(v6_), static_cast<T>(v7_), static_cast<T>(v8_), static_cast<T>(v9_), static_cast<T>(v10_), static_cast<T>(v11_), static_cast<T>(v12_), static_cast<T>(v13_), static_cast<T>(v14_), static_cast<T>(v15_), static_cast<T>(v16_), static_cast<T>(v17_), static_cast<T>(v18_), static_cast<T>(v19_), static_cast<T>(v20_), static_cast<T>(v21_), static_cast<T>(v22_), static_cast<T>(v23_), static_cast<T>(v24_), static_cast<T>(v25_), static_cast<T>(v26_), static_cast<T>(v27_), static_cast<T>(v28_), static_cast<T>(v29_), static_cast<T>(v30_), static_cast<T>(v31_), static_cast<T>(v32_), static_cast<T>(v33_), static_cast<T>(v34_), static_cast<T>(v35_), static_cast<T>(v36_), static_cast<T>(v37_), static_cast<T>(v38_), static_cast<T>(v39_)};
2040 Возвращает ValuesIn(array)
```

<a id="sym-1822152"></a>

## testing::internal::ValueArray39::operator =

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 2045 · prototype

```
void testing::internal::ValueArray39::operator =(const ValueArray39 & other)
```

Комментарий исходника

```
No implementation - assignment is unsupported.
```

<a id="sym-1822153"></a>

## testing::internal::ValueArray40::ValueArray40

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 2098 · function

```
testing::internal::ValueArray40::ValueArray40(T1 v1,T2 v2,T3 v3,T4 v4,T5 v5,T6 v6,T7 v7,T8 v8,T9 v9,T10 v10,T11 v11,T12 v12,T13 v13,T14 v14,T15 v15,T16 v16,T17 v17,T18 v18,T19 v19,T20 v20,T21 v21,T22 v22,T23 v23,T24 v24,T25 v25,T26 v26,T27 v27,T28 v28,T29 v29,T30 v30,T31 v31,T32 v32,T33 v33,T34 v34,T35 v35,T36 v36,T37 v37,T38 v38,T39 v39,T40 v40)
```

AST · строки 2098–2109

```
2102 Инициализирует — : v1_(v1), v2_(v2), v3_(v3), v4_(v4), v5_(v5), v6_(v6), v7_(v7), v8_(v8), v9_(v9), v10_(v10), v11_(v11), v12_(v12), v13_(v13), v14_(v14), v15_(v15), v16_(v16), v17_(v17), v18_(v18), v19_(v19), v20_(v20), v21_(v21), v22_(v22), v23_(v23), v24_(v24), v25_(v25), v26_(v26), v27_(v27), v28_(v28), v29_(v29), v30_(v30), v31_(v31), v32_(v32), v33_(v33), v34_(v34), v35_(v35), v36_(v36), v37_(v37), v38_(v38), v39_(v39), v40_(v40)
2109 Пустое тело функции.
```

<a id="sym-1822154"></a>

## testing::internal::ValueArray40::operator ParamGenerator<T>

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 2112 · function

```
testing::internal::ValueArray40::operator ParamGenerator<T>() const
```

Границы Ctags · строки 2112–2128

```
2113 Объявляет — const T array[] = {static_cast<T>(v1_), static_cast<T>(v2_), static_cast<T>(v3_), static_cast<T>(v4_), static_cast<T>(v5_), static_cast<T>(v6_), static_cast<T>(v7_), static_cast<T>(v8_), static_cast<T>(v9_), static_cast<T>(v10_), static_cast<T>(v11_), static_cast<T>(v12_), static_cast<T>(v13_), static_cast<T>(v14_), static_cast<T>(v15_), static_cast<T>(v16_), static_cast<T>(v17_), static_cast<T>(v18_), static_cast<T>(v19_), static_cast<T>(v20_), static_cast<T>(v21_), static_cast<T>(v22_), static_cast<T>(v23_), static_cast<T>(v24_), static_cast<T>(v25_), static_cast<T>(v26_), static_cast<T>(v27_), static_cast<T>(v28_), static_cast<T>(v29_), static_cast<T>(v30_), static_cast<T>(v31_), static_cast<T>(v32_), static_cast<T>(v33_), static_cast<T>(v34_), static_cast<T>(v35_), static_cast<T>(v36_), static_cast<T>(v37_), static_cast<T>(v38_), static_cast<T>(v39_), static_cast<T>(v40_)};
2127 Возвращает ValuesIn(array)
```

<a id="sym-1822155"></a>

## testing::internal::ValueArray40::operator =

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 2132 · prototype

```
void testing::internal::ValueArray40::operator =(const ValueArray40 & other)
```

Комментарий исходника

```
No implementation - assignment is unsupported.
```

<a id="sym-1822156"></a>

## testing::internal::ValueArray41::ValueArray41

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 2187 · function

```
testing::internal::ValueArray41::ValueArray41(T1 v1,T2 v2,T3 v3,T4 v4,T5 v5,T6 v6,T7 v7,T8 v8,T9 v9,T10 v10,T11 v11,T12 v12,T13 v13,T14 v14,T15 v15,T16 v16,T17 v17,T18 v18,T19 v19,T20 v20,T21 v21,T22 v22,T23 v23,T24 v24,T25 v25,T26 v26,T27 v27,T28 v28,T29 v29,T30 v30,T31 v31,T32 v32,T33 v33,T34 v34,T35 v35,T36 v36,T37 v37,T38 v38,T39 v39,T40 v40,T41 v41)
```

AST · строки 2187–2198

```
2192 Инициализирует — : v1_(v1), v2_(v2), v3_(v3), v4_(v4), v5_(v5), v6_(v6), v7_(v7), v8_(v8), v9_(v9), v10_(v10), v11_(v11), v12_(v12), v13_(v13), v14_(v14), v15_(v15), v16_(v16), v17_(v17), v18_(v18), v19_(v19), v20_(v20), v21_(v21), v22_(v22), v23_(v23), v24_(v24), v25_(v25), v26_(v26), v27_(v27), v28_(v28), v29_(v29), v30_(v30), v31_(v31), v32_(v32), v33_(v33), v34_(v34), v35_(v35), v36_(v36), v37_(v37), v38_(v38), v39_(v39), v40_(v40), v41_(v41)
2198 Пустое тело функции.
```

<a id="sym-1822157"></a>

## testing::internal::ValueArray41::operator ParamGenerator<T>

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 2201 · function

```
testing::internal::ValueArray41::operator ParamGenerator<T>() const
```

Границы Ctags · строки 2201–2217

```
2202 Объявляет — const T array[] = {static_cast<T>(v1_), static_cast<T>(v2_), static_cast<T>(v3_), static_cast<T>(v4_), static_cast<T>(v5_), static_cast<T>(v6_), static_cast<T>(v7_), static_cast<T>(v8_), static_cast<T>(v9_), static_cast<T>(v10_), static_cast<T>(v11_), static_cast<T>(v12_), static_cast<T>(v13_), static_cast<T>(v14_), static_cast<T>(v15_), static_cast<T>(v16_), static_cast<T>(v17_), static_cast<T>(v18_), static_cast<T>(v19_), static_cast<T>(v20_), static_cast<T>(v21_), static_cast<T>(v22_), static_cast<T>(v23_), static_cast<T>(v24_), static_cast<T>(v25_), static_cast<T>(v26_), static_cast<T>(v27_), static_cast<T>(v28_), static_cast<T>(v29_), static_cast<T>(v30_), static_cast<T>(v31_), static_cast<T>(v32_), static_cast<T>(v33_), static_cast<T>(v34_), static_cast<T>(v35_), static_cast<T>(v36_), static_cast<T>(v37_), static_cast<T>(v38_), static_cast<T>(v39_), static_cast<T>(v40_), static_cast<T>(v41_)};
2216 Возвращает ValuesIn(array)
```

<a id="sym-1822158"></a>

## testing::internal::ValueArray41::operator =

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 2221 · prototype

```
void testing::internal::ValueArray41::operator =(const ValueArray41 & other)
```

Комментарий исходника

```
No implementation - assignment is unsupported.
```

<a id="sym-1822159"></a>

## testing::internal::ValueArray42::ValueArray42

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 2277 · function

```
testing::internal::ValueArray42::ValueArray42(T1 v1,T2 v2,T3 v3,T4 v4,T5 v5,T6 v6,T7 v7,T8 v8,T9 v9,T10 v10,T11 v11,T12 v12,T13 v13,T14 v14,T15 v15,T16 v16,T17 v17,T18 v18,T19 v19,T20 v20,T21 v21,T22 v22,T23 v23,T24 v24,T25 v25,T26 v26,T27 v27,T28 v28,T29 v29,T30 v30,T31 v31,T32 v32,T33 v33,T34 v34,T35 v35,T36 v36,T37 v37,T38 v38,T39 v39,T40 v40,T41 v41,T42 v42)
```

AST · строки 2277–2288

```
2282 Инициализирует — : v1_(v1), v2_(v2), v3_(v3), v4_(v4), v5_(v5), v6_(v6), v7_(v7), v8_(v8), v9_(v9), v10_(v10), v11_(v11), v12_(v12), v13_(v13), v14_(v14), v15_(v15), v16_(v16), v17_(v17), v18_(v18), v19_(v19), v20_(v20), v21_(v21), v22_(v22), v23_(v23), v24_(v24), v25_(v25), v26_(v26), v27_(v27), v28_(v28), v29_(v29), v30_(v30), v31_(v31), v32_(v32), v33_(v33), v34_(v34), v35_(v35), v36_(v36), v37_(v37), v38_(v38), v39_(v39), v40_(v40), v41_(v41), v42_(v42)
2288 Пустое тело функции.
```

<a id="sym-1822160"></a>

## testing::internal::ValueArray42::operator ParamGenerator<T>

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 2291 · function

```
testing::internal::ValueArray42::operator ParamGenerator<T>() const
```

Границы Ctags · строки 2291–2308

```
2292 Объявляет — const T array[] = {static_cast<T>(v1_), static_cast<T>(v2_), static_cast<T>(v3_), static_cast<T>(v4_), static_cast<T>(v5_), static_cast<T>(v6_), static_cast<T>(v7_), static_cast<T>(v8_), static_cast<T>(v9_), static_cast<T>(v10_), static_cast<T>(v11_), static_cast<T>(v12_), static_cast<T>(v13_), static_cast<T>(v14_), static_cast<T>(v15_), static_cast<T>(v16_), static_cast<T>(v17_), static_cast<T>(v18_), static_cast<T>(v19_), static_cast<T>(v20_), static_cast<T>(v21_), static_cast<T>(v22_), static_cast<T>(v23_), static_cast<T>(v24_), static_cast<T>(v25_), static_cast<T>(v26_), static_cast<T>(v27_), static_cast<T>(v28_), static_cast<T>(v29_), static_cast<T>(v30_), static_cast<T>(v31_), static_cast<T>(v32_), static_cast<T>(v33_), static_cast<T>(v34_), static_cast<T>(v35_), static_cast<T>(v36_), static_cast<T>(v37_), static_cast<T>(v38_), static_cast<T>(v39_), static_cast<T>(v40_), static_cast<T>(v41_), static_cast<T>(v42_)};
2307 Возвращает ValuesIn(array)
```

<a id="sym-1822161"></a>

## testing::internal::ValueArray42::operator =

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 2312 · prototype

```
void testing::internal::ValueArray42::operator =(const ValueArray42 & other)
```

Комментарий исходника

```
No implementation - assignment is unsupported.
```

<a id="sym-1822162"></a>

## testing::internal::ValueArray43::ValueArray43

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 2369 · function

```
testing::internal::ValueArray43::ValueArray43(T1 v1,T2 v2,T3 v3,T4 v4,T5 v5,T6 v6,T7 v7,T8 v8,T9 v9,T10 v10,T11 v11,T12 v12,T13 v13,T14 v14,T15 v15,T16 v16,T17 v17,T18 v18,T19 v19,T20 v20,T21 v21,T22 v22,T23 v23,T24 v24,T25 v25,T26 v26,T27 v27,T28 v28,T29 v29,T30 v30,T31 v31,T32 v32,T33 v33,T34 v34,T35 v35,T36 v36,T37 v37,T38 v38,T39 v39,T40 v40,T41 v41,T42 v42,T43 v43)
```

AST · строки 2369–2380

```
2374 Инициализирует — : v1_(v1), v2_(v2), v3_(v3), v4_(v4), v5_(v5), v6_(v6), v7_(v7), v8_(v8), v9_(v9), v10_(v10), v11_(v11), v12_(v12), v13_(v13), v14_(v14), v15_(v15), v16_(v16), v17_(v17), v18_(v18), v19_(v19), v20_(v20), v21_(v21), v22_(v22), v23_(v23), v24_(v24), v25_(v25), v26_(v26), v27_(v27), v28_(v28), v29_(v29), v30_(v30), v31_(v31), v32_(v32), v33_(v33), v34_(v34), v35_(v35), v36_(v36), v37_(v37), v38_(v38), v39_(v39), v40_(v40), v41_(v41), v42_(v42), v43_(v43)
2380 Пустое тело функции.
```

<a id="sym-1822163"></a>

## testing::internal::ValueArray43::operator ParamGenerator<T>

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 2383 · function

```
testing::internal::ValueArray43::operator ParamGenerator<T>() const
```

Границы Ctags · строки 2383–2400

```
2384 Объявляет — const T array[] = {static_cast<T>(v1_), static_cast<T>(v2_), static_cast<T>(v3_), static_cast<T>(v4_), static_cast<T>(v5_), static_cast<T>(v6_), static_cast<T>(v7_), static_cast<T>(v8_), static_cast<T>(v9_), static_cast<T>(v10_), static_cast<T>(v11_), static_cast<T>(v12_), static_cast<T>(v13_), static_cast<T>(v14_), static_cast<T>(v15_), static_cast<T>(v16_), static_cast<T>(v17_), static_cast<T>(v18_), static_cast<T>(v19_), static_cast<T>(v20_), static_cast<T>(v21_), static_cast<T>(v22_), static_cast<T>(v23_), static_cast<T>(v24_), static_cast<T>(v25_), static_cast<T>(v26_), static_cast<T>(v27_), static_cast<T>(v28_), static_cast<T>(v29_), static_cast<T>(v30_), static_cast<T>(v31_), static_cast<T>(v32_), static_cast<T>(v33_), static_cast<T>(v34_), static_cast<T>(v35_), static_cast<T>(v36_), static_cast<T>(v37_), static_cast<T>(v38_), static_cast<T>(v39_), static_cast<T>(v40_), static_cast<T>(v41_), static_cast<T>(v42_), static_cast<T>(v43_)};
2399 Возвращает ValuesIn(array)
```

<a id="sym-1822164"></a>

## testing::internal::ValueArray43::operator =

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 2404 · prototype

```
void testing::internal::ValueArray43::operator =(const ValueArray43 & other)
```

Комментарий исходника

```
No implementation - assignment is unsupported.
```

<a id="sym-1822165"></a>

## testing::internal::ValueArray44::ValueArray44

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 2462 · function

```
testing::internal::ValueArray44::ValueArray44(T1 v1,T2 v2,T3 v3,T4 v4,T5 v5,T6 v6,T7 v7,T8 v8,T9 v9,T10 v10,T11 v11,T12 v12,T13 v13,T14 v14,T15 v15,T16 v16,T17 v17,T18 v18,T19 v19,T20 v20,T21 v21,T22 v22,T23 v23,T24 v24,T25 v25,T26 v26,T27 v27,T28 v28,T29 v29,T30 v30,T31 v31,T32 v32,T33 v33,T34 v34,T35 v35,T36 v36,T37 v37,T38 v38,T39 v39,T40 v40,T41 v41,T42 v42,T43 v43,T44 v44)
```

AST · строки 2462–2474

```
2467 Инициализирует — : v1_(v1), v2_(v2), v3_(v3), v4_(v4), v5_(v5), v6_(v6), v7_(v7), v8_(v8), v9_(v9), v10_(v10), v11_(v11), v12_(v12), v13_(v13), v14_(v14), v15_(v15), v16_(v16), v17_(v17), v18_(v18), v19_(v19), v20_(v20), v21_(v21), v22_(v22), v23_(v23), v24_(v24), v25_(v25), v26_(v26), v27_(v27), v28_(v28), v29_(v29), v30_(v30), v31_(v31), v32_(v32), v33_(v33), v34_(v34), v35_(v35), v36_(v36), v37_(v37), v38_(v38), v39_(v39), v40_(v40), v41_(v41), v42_(v42), v43_(v43), v44_(v44)
2474 Пустое тело функции.
```

<a id="sym-1822166"></a>

## testing::internal::ValueArray44::operator ParamGenerator<T>

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 2477 · function

```
testing::internal::ValueArray44::operator ParamGenerator<T>() const
```

Границы Ctags · строки 2477–2494

```
2478 Объявляет — const T array[] = {static_cast<T>(v1_), static_cast<T>(v2_), static_cast<T>(v3_), static_cast<T>(v4_), static_cast<T>(v5_), static_cast<T>(v6_), static_cast<T>(v7_), static_cast<T>(v8_), static_cast<T>(v9_), static_cast<T>(v10_), static_cast<T>(v11_), static_cast<T>(v12_), static_cast<T>(v13_), static_cast<T>(v14_), static_cast<T>(v15_), static_cast<T>(v16_), static_cast<T>(v17_), static_cast<T>(v18_), static_cast<T>(v19_), static_cast<T>(v20_), static_cast<T>(v21_), static_cast<T>(v22_), static_cast<T>(v23_), static_cast<T>(v24_), static_cast<T>(v25_), static_cast<T>(v26_), static_cast<T>(v27_), static_cast<T>(v28_), static_cast<T>(v29_), static_cast<T>(v30_), static_cast<T>(v31_), static_cast<T>(v32_), static_cast<T>(v33_), static_cast<T>(v34_), static_cast<T>(v35_), static_cast<T>(v36_), static_cast<T>(v37_), static_cast<T>(v38_), static_cast<T>(v39_), static_cast<T>(v40_), static_cast<T>(v41_), static_cast<T>(v42_), static_cast<T>(v43_), static_cast<T>(v44_)};
2493 Возвращает ValuesIn(array)
```

<a id="sym-1822167"></a>

## testing::internal::ValueArray44::operator =

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 2498 · prototype

```
void testing::internal::ValueArray44::operator =(const ValueArray44 & other)
```

Комментарий исходника

```
No implementation - assignment is unsupported.
```

<a id="sym-1822168"></a>

## testing::internal::ValueArray45::ValueArray45

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 2557 · function

```
testing::internal::ValueArray45::ValueArray45(T1 v1,T2 v2,T3 v3,T4 v4,T5 v5,T6 v6,T7 v7,T8 v8,T9 v9,T10 v10,T11 v11,T12 v12,T13 v13,T14 v14,T15 v15,T16 v16,T17 v17,T18 v18,T19 v19,T20 v20,T21 v21,T22 v22,T23 v23,T24 v24,T25 v25,T26 v26,T27 v27,T28 v28,T29 v29,T30 v30,T31 v31,T32 v32,T33 v33,T34 v34,T35 v35,T36 v36,T37 v37,T38 v38,T39 v39,T40 v40,T41 v41,T42 v42,T43 v43,T44 v44,T45 v45)
```

AST · строки 2557–2569

```
2562 Инициализирует — : v1_(v1), v2_(v2), v3_(v3), v4_(v4), v5_(v5), v6_(v6), v7_(v7), v8_(v8), v9_(v9), v10_(v10), v11_(v11), v12_(v12), v13_(v13), v14_(v14), v15_(v15), v16_(v16), v17_(v17), v18_(v18), v19_(v19), v20_(v20), v21_(v21), v22_(v22), v23_(v23), v24_(v24), v25_(v25), v26_(v26), v27_(v27), v28_(v28), v29_(v29), v30_(v30), v31_(v31), v32_(v32), v33_(v33), v34_(v34), v35_(v35), v36_(v36), v37_(v37), v38_(v38), v39_(v39), v40_(v40), v41_(v41), v42_(v42), v43_(v43), v44_(v44), v45_(v45)
2569 Пустое тело функции.
```

<a id="sym-1822169"></a>

## testing::internal::ValueArray45::operator ParamGenerator<T>

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 2572 · function

```
testing::internal::ValueArray45::operator ParamGenerator<T>() const
```

Границы Ctags · строки 2572–2590

```
2573 Объявляет — const T array[] = {static_cast<T>(v1_), static_cast<T>(v2_), static_cast<T>(v3_), static_cast<T>(v4_), static_cast<T>(v5_), static_cast<T>(v6_), static_cast<T>(v7_), static_cast<T>(v8_), static_cast<T>(v9_), static_cast<T>(v10_), static_cast<T>(v11_), static_cast<T>(v12_), static_cast<T>(v13_), static_cast<T>(v14_), static_cast<T>(v15_), static_cast<T>(v16_), static_cast<T>(v17_), static_cast<T>(v18_), static_cast<T>(v19_), static_cast<T>(v20_), static_cast<T>(v21_), static_cast<T>(v22_), static_cast<T>(v23_), static_cast<T>(v24_), static_cast<T>(v25_), static_cast<T>(v26_), static_cast<T>(v27_), static_cast<T>(v28_), static_cast<T>(v29_), static_cast<T>(v30_), static_cast<T>(v31_), static_cast<T>(v32_), static_cast<T>(v33_), static_cast<T>(v34_), static_cast<T>(v35_), static_cast<T>(v36_), static_cast<T>(v37_), static_cast<T>(v38_), static_cast<T>(v39_), static_cast<T>(v40_), static_cast<T>(v41_), static_cast<T>(v42_), static_cast<T>(v43_), static_cast<T>(v44_), static_cast<T>(v45_)};
2589 Возвращает ValuesIn(array)
```

<a id="sym-1822170"></a>

## testing::internal::ValueArray45::operator =

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 2594 · prototype

```
void testing::internal::ValueArray45::operator =(const ValueArray45 & other)
```

Комментарий исходника

```
No implementation - assignment is unsupported.
```

<a id="sym-1822171"></a>

## testing::internal::ValueArray46::ValueArray46

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 2655 · function

```
testing::internal::ValueArray46::ValueArray46(T1 v1,T2 v2,T3 v3,T4 v4,T5 v5,T6 v6,T7 v7,T8 v8,T9 v9,T10 v10,T11 v11,T12 v12,T13 v13,T14 v14,T15 v15,T16 v16,T17 v17,T18 v18,T19 v19,T20 v20,T21 v21,T22 v22,T23 v23,T24 v24,T25 v25,T26 v26,T27 v27,T28 v28,T29 v29,T30 v30,T31 v31,T32 v32,T33 v33,T34 v34,T35 v35,T36 v36,T37 v37,T38 v38,T39 v39,T40 v40,T41 v41,T42 v42,T43 v43,T44 v44,T45 v45,T46 v46)
```

AST · строки 2655–2667

```
2660 Инициализирует — : v1_(v1), v2_(v2), v3_(v3), v4_(v4), v5_(v5), v6_(v6), v7_(v7), v8_(v8), v9_(v9), v10_(v10), v11_(v11), v12_(v12), v13_(v13), v14_(v14), v15_(v15), v16_(v16), v17_(v17), v18_(v18), v19_(v19), v20_(v20), v21_(v21), v22_(v22), v23_(v23), v24_(v24), v25_(v25), v26_(v26), v27_(v27), v28_(v28), v29_(v29), v30_(v30), v31_(v31), v32_(v32), v33_(v33), v34_(v34), v35_(v35), v36_(v36), v37_(v37), v38_(v38), v39_(v39), v40_(v40), v41_(v41), v42_(v42), v43_(v43), v44_(v44), v45_(v45), v46_(v46)
2667 Пустое тело функции.
```

<a id="sym-1822172"></a>

## testing::internal::ValueArray46::operator ParamGenerator<T>

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 2670 · function

```
testing::internal::ValueArray46::operator ParamGenerator<T>() const
```

Границы Ctags · строки 2670–2688

```
2671 Объявляет — const T array[] = {static_cast<T>(v1_), static_cast<T>(v2_), static_cast<T>(v3_), static_cast<T>(v4_), static_cast<T>(v5_), static_cast<T>(v6_), static_cast<T>(v7_), static_cast<T>(v8_), static_cast<T>(v9_), static_cast<T>(v10_), static_cast<T>(v11_), static_cast<T>(v12_), static_cast<T>(v13_), static_cast<T>(v14_), static_cast<T>(v15_), static_cast<T>(v16_), static_cast<T>(v17_), static_cast<T>(v18_), static_cast<T>(v19_), static_cast<T>(v20_), static_cast<T>(v21_), static_cast<T>(v22_), static_cast<T>(v23_), static_cast<T>(v24_), static_cast<T>(v25_), static_cast<T>(v26_), static_cast<T>(v27_), static_cast<T>(v28_), static_cast<T>(v29_), static_cast<T>(v30_), static_cast<T>(v31_), static_cast<T>(v32_), static_cast<T>(v33_), static_cast<T>(v34_), static_cast<T>(v35_), static_cast<T>(v36_), static_cast<T>(v37_), static_cast<T>(v38_), static_cast<T>(v39_), static_cast<T>(v40_), static_cast<T>(v41_), static_cast<T>(v42_), static_cast<T>(v43_), static_cast<T>(v44_), static_cast<T>(v45_), static_cast<T>(v46_)};
2687 Возвращает ValuesIn(array)
```

<a id="sym-1822173"></a>

## testing::internal::ValueArray46::operator =

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 2692 · prototype

```
void testing::internal::ValueArray46::operator =(const ValueArray46 & other)
```

Комментарий исходника

```
No implementation - assignment is unsupported.
```

<a id="sym-1822174"></a>

## testing::internal::ValueArray47::ValueArray47

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 2754 · function

```
testing::internal::ValueArray47::ValueArray47(T1 v1,T2 v2,T3 v3,T4 v4,T5 v5,T6 v6,T7 v7,T8 v8,T9 v9,T10 v10,T11 v11,T12 v12,T13 v13,T14 v14,T15 v15,T16 v16,T17 v17,T18 v18,T19 v19,T20 v20,T21 v21,T22 v22,T23 v23,T24 v24,T25 v25,T26 v26,T27 v27,T28 v28,T29 v29,T30 v30,T31 v31,T32 v32,T33 v33,T34 v34,T35 v35,T36 v36,T37 v37,T38 v38,T39 v39,T40 v40,T41 v41,T42 v42,T43 v43,T44 v44,T45 v45,T46 v46,T47 v47)
```

AST · строки 2754–2767

```
2759 Инициализирует — : v1_(v1), v2_(v2), v3_(v3), v4_(v4), v5_(v5), v6_(v6), v7_(v7), v8_(v8), v9_(v9), v10_(v10), v11_(v11), v12_(v12), v13_(v13), v14_(v14), v15_(v15), v16_(v16), v17_(v17), v18_(v18), v19_(v19), v20_(v20), v21_(v21), v22_(v22), v23_(v23), v24_(v24), v25_(v25), v26_(v26), v27_(v27), v28_(v28), v29_(v29), v30_(v30), v31_(v31), v32_(v32), v33_(v33), v34_(v34), v35_(v35), v36_(v36), v37_(v37), v38_(v38), v39_(v39), v40_(v40), v41_(v41), v42_(v42), v43_(v43), v44_(v44), v45_(v45), v46_(v46), v47_(v47)
2767 Пустое тело функции.
```

<a id="sym-1822175"></a>

## testing::internal::ValueArray47::operator ParamGenerator<T>

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 2770 · function

```
testing::internal::ValueArray47::operator ParamGenerator<T>() const
```

Границы Ctags · строки 2770–2788

```
2771 Объявляет — const T array[] = {static_cast<T>(v1_), static_cast<T>(v2_), static_cast<T>(v3_), static_cast<T>(v4_), static_cast<T>(v5_), static_cast<T>(v6_), static_cast<T>(v7_), static_cast<T>(v8_), static_cast<T>(v9_), static_cast<T>(v10_), static_cast<T>(v11_), static_cast<T>(v12_), static_cast<T>(v13_), static_cast<T>(v14_), static_cast<T>(v15_), static_cast<T>(v16_), static_cast<T>(v17_), static_cast<T>(v18_), static_cast<T>(v19_), static_cast<T>(v20_), static_cast<T>(v21_), static_cast<T>(v22_), static_cast<T>(v23_), static_cast<T>(v24_), static_cast<T>(v25_), static_cast<T>(v26_), static_cast<T>(v27_), static_cast<T>(v28_), static_cast<T>(v29_), static_cast<T>(v30_), static_cast<T>(v31_), static_cast<T>(v32_), static_cast<T>(v33_), static_cast<T>(v34_), static_cast<T>(v35_), static_cast<T>(v36_), static_cast<T>(v37_), static_cast<T>(v38_), static_cast<T>(v39_), static_cast<T>(v40_), static_cast<T>(v41_), static_cast<T>(v42_), static_cast<T>(v43_), static_cast<T>(v44_), static_cast<T>(v45_), static_cast<T>(v46_), static_cast<T>(v47_)};
2787 Возвращает ValuesIn(array)
```

<a id="sym-1822176"></a>

## testing::internal::ValueArray47::operator =

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 2792 · prototype

```
void testing::internal::ValueArray47::operator =(const ValueArray47 & other)
```

Комментарий исходника

```
No implementation - assignment is unsupported.
```

<a id="sym-1822177"></a>

## testing::internal::ValueArray48::ValueArray48

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 2855 · function

```
testing::internal::ValueArray48::ValueArray48(T1 v1,T2 v2,T3 v3,T4 v4,T5 v5,T6 v6,T7 v7,T8 v8,T9 v9,T10 v10,T11 v11,T12 v12,T13 v13,T14 v14,T15 v15,T16 v16,T17 v17,T18 v18,T19 v19,T20 v20,T21 v21,T22 v22,T23 v23,T24 v24,T25 v25,T26 v26,T27 v27,T28 v28,T29 v29,T30 v30,T31 v31,T32 v32,T33 v33,T34 v34,T35 v35,T36 v36,T37 v37,T38 v38,T39 v39,T40 v40,T41 v41,T42 v42,T43 v43,T44 v44,T45 v45,T46 v46,T47 v47,T48 v48)
```

AST · строки 2855–2868

```
2860 Инициализирует — : v1_(v1), v2_(v2), v3_(v3), v4_(v4), v5_(v5), v6_(v6), v7_(v7), v8_(v8), v9_(v9), v10_(v10), v11_(v11), v12_(v12), v13_(v13), v14_(v14), v15_(v15), v16_(v16), v17_(v17), v18_(v18), v19_(v19), v20_(v20), v21_(v21), v22_(v22), v23_(v23), v24_(v24), v25_(v25), v26_(v26), v27_(v27), v28_(v28), v29_(v29), v30_(v30), v31_(v31), v32_(v32), v33_(v33), v34_(v34), v35_(v35), v36_(v36), v37_(v37), v38_(v38), v39_(v39), v40_(v40), v41_(v41), v42_(v42), v43_(v43), v44_(v44), v45_(v45), v46_(v46), v47_(v47), v48_(v48)
2868 Пустое тело функции.
```

<a id="sym-1822178"></a>

## testing::internal::ValueArray48::operator ParamGenerator<T>

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 2871 · function

```
testing::internal::ValueArray48::operator ParamGenerator<T>() const
```

Границы Ctags · строки 2871–2890

```
2872 Объявляет — const T array[] = {static_cast<T>(v1_), static_cast<T>(v2_), static_cast<T>(v3_), static_cast<T>(v4_), static_cast<T>(v5_), static_cast<T>(v6_), static_cast<T>(v7_), static_cast<T>(v8_), static_cast<T>(v9_), static_cast<T>(v10_), static_cast<T>(v11_), static_cast<T>(v12_), static_cast<T>(v13_), static_cast<T>(v14_), static_cast<T>(v15_), static_cast<T>(v16_), static_cast<T>(v17_), static_cast<T>(v18_), static_cast<T>(v19_), static_cast<T>(v20_), static_cast<T>(v21_), static_cast<T>(v22_), static_cast<T>(v23_), static_cast<T>(v24_), static_cast<T>(v25_), static_cast<T>(v26_), static_cast<T>(v27_), static_cast<T>(v28_), static_cast<T>(v29_), static_cast<T>(v30_), static_cast<T>(v31_), static_cast<T>(v32_), static_cast<T>(v33_), static_cast<T>(v34_), static_cast<T>(v35_), static_cast<T>(v36_), static_cast<T>(v37_), static_cast<T>(v38_), static_cast<T>(v39_), static_cast<T>(v40_), static_cast<T>(v41_), static_cast<T>(v42_), static_cast<T>(v43_), static_cast<T>(v44_), static_cast<T>(v45_), static_cast<T>(v46_), static_cast<T>(v47_), static_cast<T>(v48_)};
2889 Возвращает ValuesIn(array)
```

<a id="sym-1822179"></a>

## testing::internal::ValueArray48::operator =

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 2894 · prototype

```
void testing::internal::ValueArray48::operator =(const ValueArray48 & other)
```

Комментарий исходника

```
No implementation - assignment is unsupported.
```

<a id="sym-1822180"></a>

## testing::internal::ValueArray49::ValueArray49

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 2958 · function

```
testing::internal::ValueArray49::ValueArray49(T1 v1,T2 v2,T3 v3,T4 v4,T5 v5,T6 v6,T7 v7,T8 v8,T9 v9,T10 v10,T11 v11,T12 v12,T13 v13,T14 v14,T15 v15,T16 v16,T17 v17,T18 v18,T19 v19,T20 v20,T21 v21,T22 v22,T23 v23,T24 v24,T25 v25,T26 v26,T27 v27,T28 v28,T29 v29,T30 v30,T31 v31,T32 v32,T33 v33,T34 v34,T35 v35,T36 v36,T37 v37,T38 v38,T39 v39,T40 v40,T41 v41,T42 v42,T43 v43,T44 v44,T45 v45,T46 v46,T47 v47,T48 v48,T49 v49)
```

AST · строки 2958–2971

```
2964 Инициализирует — : v1_(v1), v2_(v2), v3_(v3), v4_(v4), v5_(v5), v6_(v6), v7_(v7), v8_(v8), v9_(v9), v10_(v10), v11_(v11), v12_(v12), v13_(v13), v14_(v14), v15_(v15), v16_(v16), v17_(v17), v18_(v18), v19_(v19), v20_(v20), v21_(v21), v22_(v22), v23_(v23), v24_(v24), v25_(v25), v26_(v26), v27_(v27), v28_(v28), v29_(v29), v30_(v30), v31_(v31), v32_(v32), v33_(v33), v34_(v34), v35_(v35), v36_(v36), v37_(v37), v38_(v38), v39_(v39), v40_(v40), v41_(v41), v42_(v42), v43_(v43), v44_(v44), v45_(v45), v46_(v46), v47_(v47), v48_(v48), v49_(v49)
2971 Пустое тело функции.
```

<a id="sym-1822181"></a>

## testing::internal::ValueArray49::operator ParamGenerator<T>

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 2974 · function

```
testing::internal::ValueArray49::operator ParamGenerator<T>() const
```

Границы Ctags · строки 2974–2993

```
2975 Объявляет — const T array[] = {static_cast<T>(v1_), static_cast<T>(v2_), static_cast<T>(v3_), static_cast<T>(v4_), static_cast<T>(v5_), static_cast<T>(v6_), static_cast<T>(v7_), static_cast<T>(v8_), static_cast<T>(v9_), static_cast<T>(v10_), static_cast<T>(v11_), static_cast<T>(v12_), static_cast<T>(v13_), static_cast<T>(v14_), static_cast<T>(v15_), static_cast<T>(v16_), static_cast<T>(v17_), static_cast<T>(v18_), static_cast<T>(v19_), static_cast<T>(v20_), static_cast<T>(v21_), static_cast<T>(v22_), static_cast<T>(v23_), static_cast<T>(v24_), static_cast<T>(v25_), static_cast<T>(v26_), static_cast<T>(v27_), static_cast<T>(v28_), static_cast<T>(v29_), static_cast<T>(v30_), static_cast<T>(v31_), static_cast<T>(v32_), static_cast<T>(v33_), static_cast<T>(v34_), static_cast<T>(v35_), static_cast<T>(v36_), static_cast<T>(v37_), static_cast<T>(v38_), static_cast<T>(v39_), static_cast<T>(v40_), static_cast<T>(v41_), static_cast<T>(v42_), static_cast<T>(v43_), static_cast<T>(v44_), static_cast<T>(v45_), static_cast<T>(v46_), static_cast<T>(v47_), static_cast<T>(v48_), static_cast<T>(v49_)};
2992 Возвращает ValuesIn(array)
```

<a id="sym-1822182"></a>

## testing::internal::ValueArray49::operator =

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 2997 · prototype

```
void testing::internal::ValueArray49::operator =(const ValueArray49 & other)
```

Комментарий исходника

```
No implementation - assignment is unsupported.
```

<a id="sym-1822183"></a>

## testing::internal::ValueArray50::ValueArray50

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 3062 · function

```
testing::internal::ValueArray50::ValueArray50(T1 v1,T2 v2,T3 v3,T4 v4,T5 v5,T6 v6,T7 v7,T8 v8,T9 v9,T10 v10,T11 v11,T12 v12,T13 v13,T14 v14,T15 v15,T16 v16,T17 v17,T18 v18,T19 v19,T20 v20,T21 v21,T22 v22,T23 v23,T24 v24,T25 v25,T26 v26,T27 v27,T28 v28,T29 v29,T30 v30,T31 v31,T32 v32,T33 v33,T34 v34,T35 v35,T36 v36,T37 v37,T38 v38,T39 v39,T40 v40,T41 v41,T42 v42,T43 v43,T44 v44,T45 v45,T46 v46,T47 v47,T48 v48,T49 v49,T50 v50)
```

AST · строки 3062–3075

```
3068 Инициализирует — : v1_(v1), v2_(v2), v3_(v3), v4_(v4), v5_(v5), v6_(v6), v7_(v7), v8_(v8), v9_(v9), v10_(v10), v11_(v11), v12_(v12), v13_(v13), v14_(v14), v15_(v15), v16_(v16), v17_(v17), v18_(v18), v19_(v19), v20_(v20), v21_(v21), v22_(v22), v23_(v23), v24_(v24), v25_(v25), v26_(v26), v27_(v27), v28_(v28), v29_(v29), v30_(v30), v31_(v31), v32_(v32), v33_(v33), v34_(v34), v35_(v35), v36_(v36), v37_(v37), v38_(v38), v39_(v39), v40_(v40), v41_(v41), v42_(v42), v43_(v43), v44_(v44), v45_(v45), v46_(v46), v47_(v47), v48_(v48), v49_(v49), v50_(v50)
3075 Пустое тело функции.
```

<a id="sym-1822184"></a>

## testing::internal::ValueArray50::operator ParamGenerator<T>

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 3078 · function

```
testing::internal::ValueArray50::operator ParamGenerator<T>() const
```

Границы Ctags · строки 3078–3097

```
3079 Объявляет — const T array[] = {static_cast<T>(v1_), static_cast<T>(v2_), static_cast<T>(v3_), static_cast<T>(v4_), static_cast<T>(v5_), static_cast<T>(v6_), static_cast<T>(v7_), static_cast<T>(v8_), static_cast<T>(v9_), static_cast<T>(v10_), static_cast<T>(v11_), static_cast<T>(v12_), static_cast<T>(v13_), static_cast<T>(v14_), static_cast<T>(v15_), static_cast<T>(v16_), static_cast<T>(v17_), static_cast<T>(v18_), static_cast<T>(v19_), static_cast<T>(v20_), static_cast<T>(v21_), static_cast<T>(v22_), static_cast<T>(v23_), static_cast<T>(v24_), static_cast<T>(v25_), static_cast<T>(v26_), static_cast<T>(v27_), static_cast<T>(v28_), static_cast<T>(v29_), static_cast<T>(v30_), static_cast<T>(v31_), static_cast<T>(v32_), static_cast<T>(v33_), static_cast<T>(v34_), static_cast<T>(v35_), static_cast<T>(v36_), static_cast<T>(v37_), static_cast<T>(v38_), static_cast<T>(v39_), static_cast<T>(v40_), static_cast<T>(v41_), static_cast<T>(v42_), static_cast<T>(v43_), static_cast<T>(v44_), static_cast<T>(v45_), static_cast<T>(v46_), static_cast<T>(v47_), static_cast<T>(v48_), static_cast<T>(v49_), static_cast<T>(v50_)};
3096 Возвращает ValuesIn(array)
```

<a id="sym-1822185"></a>

## testing::internal::ValueArray50::operator =

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 3101 · prototype

```
void testing::internal::ValueArray50::operator =(const ValueArray50 & other)
```

Комментарий исходника

```
No implementation - assignment is unsupported.
```

<a id="sym-1822186"></a>

## testing::internal::CartesianProductGenerator2::CartesianProductGenerator2

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 3167 · function

```
testing::internal::CartesianProductGenerator2::CartesianProductGenerator2(const ParamGenerator<T1> & g1,const ParamGenerator<T2> & g2)
```

AST · строки 3167–3169

```
3169 Инициализирует — : g1_(g1), g2_(g2)
3169 Пустое тело функции.
```

<a id="sym-1822187"></a>

## testing::internal::CartesianProductGenerator2::~CartesianProductGenerator2

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 3170 · function

```
testing::internal::CartesianProductGenerator2::~CartesianProductGenerator2()
```

AST · строки 3170–3170

```
3170 Пустое тело функции.
```

<a id="sym-1822188"></a>

## testing::internal::CartesianProductGenerator2::Begin

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 3172 · function

```
ParamIteratorInterface<ParamType> * testing::internal::CartesianProductGenerator2::Begin() const
```

AST · строки 3172–3174

```
3173 Возвращает new Iterator(this, g1_, g1_.begin(), g2_, g2_.begin())
```

<a id="sym-1822189"></a>

## testing::internal::CartesianProductGenerator2::End

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 3175 · function

```
ParamIteratorInterface<ParamType> * testing::internal::CartesianProductGenerator2::End() const
```

AST · строки 3175–3177

```
3176 Возвращает new Iterator(this, g1_, g1_.end(), g2_, g2_.end())
```

<a id="sym-1822190"></a>

## testing::internal::CartesianProductGenerator2::Iterator::Iterator

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 3182 · function

```
testing::internal::CartesianProductGenerator2::Iterator::Iterator(const ParamGeneratorInterface<ParamType> * base,const ParamGenerator<T1> & g1,const typename ParamGenerator<T1>::iterator & current1,const ParamGenerator<T2> & g2,const typename ParamGenerator<T2>::iterator & current2)
```

AST · строки 3182–3191

```
3187 Инициализирует — : base_(base), begin1_(g1.begin()), end1_(g1.end()), current1_(current1), begin2_(g2.begin()), end2_(g2.end()), current2_(current2)
3190 Вызывает ComputeCurrentValue()
```

<a id="sym-1822191"></a>

## testing::internal::CartesianProductGenerator2::Iterator::~Iterator

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 3192 · function

```
testing::internal::CartesianProductGenerator2::Iterator::~Iterator()
```

AST · строки 3192–3192

```
3192 Пустое тело функции.
```

<a id="sym-1822192"></a>

## testing::internal::CartesianProductGenerator2::Iterator::BaseGenerator

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 3194 · function

```
const ParamGeneratorInterface<ParamType> * testing::internal::CartesianProductGenerator2::Iterator::BaseGenerator() const
```

AST · строки 3194–3196

```
3195 Возвращает base_
```

<a id="sym-1822193"></a>

## testing::internal::CartesianProductGenerator2::Iterator::Advance

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 3199 · function

```
void testing::internal::CartesianProductGenerator2::Iterator::Advance()
```

AST · строки 3199–3207

```
3200 Вызывает assert(!AtEnd())
3201 Операция — ++current2_
3202 Если (current2_ == end2_)
3203   Записывает в current2_ значение begin2_
3204   Операция — ++current1_
3206 Вызывает ComputeCurrentValue()
```

<a id="sym-1822194"></a>

## testing::internal::CartesianProductGenerator2::Iterator::Clone

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 3208 · function

```
ParamIteratorInterface<ParamType> * testing::internal::CartesianProductGenerator2::Iterator::Clone() const
```

AST · строки 3208–3210

```
3209 Возвращает new Iterator(*this)
```

<a id="sym-1822195"></a>

## testing::internal::CartesianProductGenerator2::Iterator::Current

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 3211 · function

```
const ParamType * testing::internal::CartesianProductGenerator2::Iterator::Current() const
```

Применяет унарный оператор & к current_value_ и возвращает результат.

AST · строки 3211–3211

```
3211 Возвращает &current_value_
```

<a id="sym-1822196"></a>

## testing::internal::CartesianProductGenerator2::Iterator::Equals

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 3212 · function

```
bool testing::internal::CartesianProductGenerator2::Iterator::Equals(const ParamIteratorInterface<ParamType> & other) const
```

AST · строки 3212–3227

```
3215 Операция — GTEST_CHECK_(BaseGenerator() == other.BaseGenerator()) << "The program attempted to compare iterators " << "from different generators." << std::endl
3218 Объявляет — const Iterator* typed_other = CheckedDowncastToActualType<const Iterator>(&other);
3223 Возвращает (AtEnd() && typed_other->AtEnd()) || ( current1_ == typed_other->current1_ && current2_ == typed_other->current2_)
```

<a id="sym-1822197"></a>

## testing::internal::CartesianProductGenerator2::Iterator::Iterator

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 3230 · function

```
testing::internal::CartesianProductGenerator2::Iterator::Iterator(const Iterator & other)
```

AST · строки 3230–3239

```
3231 Инициализирует — : base_(other.base_), begin1_(other.begin1_), end1_(other.end1_), current1_(other.current1_), begin2_(other.begin2_), end2_(other.end2_), current2_(other.current2_)
3238 Вызывает ComputeCurrentValue()
```

<a id="sym-1822198"></a>

## testing::internal::CartesianProductGenerator2::Iterator::ComputeCurrentValue

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 3241 · function

```
void testing::internal::CartesianProductGenerator2::Iterator::ComputeCurrentValue()
```

AST · строки 3241–3244

```
3242 Если (!AtEnd())
3243   Записывает в current_value_ значение ParamType(*current1_, *current2_)
```

<a id="sym-1822199"></a>

## testing::internal::CartesianProductGenerator2::Iterator::AtEnd

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 3245 · function

```
bool testing::internal::CartesianProductGenerator2::Iterator::AtEnd() const
```

AST · строки 3245–3251

```
3248 Возвращает current1_ == end1_ || current2_ == end2_
```

<a id="sym-1822200"></a>

## testing::internal::CartesianProductGenerator2::Iterator::operator =

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 3254 · prototype

```
void testing::internal::CartesianProductGenerator2::Iterator::operator =(const Iterator & other)
```

Комментарий исходника

```
No implementation - assignment is unsupported.
```

<a id="sym-1822201"></a>

## testing::internal::CartesianProductGenerator2::operator =

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 3269 · prototype

```
void testing::internal::CartesianProductGenerator2::operator =(const CartesianProductGenerator2 & other)
```

Комментарий исходника

```
No implementation - assignment is unsupported.
```

<a id="sym-1822202"></a>

## testing::internal::CartesianProductGenerator3::CartesianProductGenerator3

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 3282 · function

```
testing::internal::CartesianProductGenerator3::CartesianProductGenerator3(const ParamGenerator<T1> & g1,const ParamGenerator<T2> & g2,const ParamGenerator<T3> & g3)
```

AST · строки 3282–3284

```
3284 Инициализирует — : g1_(g1), g2_(g2), g3_(g3)
3284 Пустое тело функции.
```

<a id="sym-1822203"></a>

## testing::internal::CartesianProductGenerator3::~CartesianProductGenerator3

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 3285 · function

```
testing::internal::CartesianProductGenerator3::~CartesianProductGenerator3()
```

AST · строки 3285–3285

```
3285 Пустое тело функции.
```

<a id="sym-1822204"></a>

## testing::internal::CartesianProductGenerator3::Begin

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 3287 · function

```
ParamIteratorInterface<ParamType> * testing::internal::CartesianProductGenerator3::Begin() const
```

AST · строки 3287–3290

```
3288 Возвращает new Iterator(this, g1_, g1_.begin(), g2_, g2_.begin(), g3_, g3_.begin())
```

<a id="sym-1822205"></a>

## testing::internal::CartesianProductGenerator3::End

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 3291 · function

```
ParamIteratorInterface<ParamType> * testing::internal::CartesianProductGenerator3::End() const
```

AST · строки 3291–3293

```
3292 Возвращает new Iterator(this, g1_, g1_.end(), g2_, g2_.end(), g3_, g3_.end())
```

<a id="sym-1822206"></a>

## testing::internal::CartesianProductGenerator3::Iterator::Iterator

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 3298 · function

```
testing::internal::CartesianProductGenerator3::Iterator::Iterator(const ParamGeneratorInterface<ParamType> * base,const ParamGenerator<T1> & g1,const typename ParamGenerator<T1>::iterator & current1,const ParamGenerator<T2> & g2,const typename ParamGenerator<T2>::iterator & current2,const ParamGenerator<T3> & g3,const typename ParamGenerator<T3>::iterator & current3)
```

AST · строки 3298–3310

```
3305 Инициализирует — : base_(base), begin1_(g1.begin()), end1_(g1.end()), current1_(current1), begin2_(g2.begin()), end2_(g2.end()), current2_(current2), begin3_(g3.begin()), end3_(g3.end()), current3_(current3)
3309 Вызывает ComputeCurrentValue()
```

<a id="sym-1822207"></a>

## testing::internal::CartesianProductGenerator3::Iterator::~Iterator

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 3311 · function

```
testing::internal::CartesianProductGenerator3::Iterator::~Iterator()
```

AST · строки 3311–3311

```
3311 Пустое тело функции.
```

<a id="sym-1822208"></a>

## testing::internal::CartesianProductGenerator3::Iterator::BaseGenerator

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 3313 · function

```
const ParamGeneratorInterface<ParamType> * testing::internal::CartesianProductGenerator3::Iterator::BaseGenerator() const
```

AST · строки 3313–3315

```
3314 Возвращает base_
```

<a id="sym-1822209"></a>

## testing::internal::CartesianProductGenerator3::Iterator::Advance

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 3318 · function

```
void testing::internal::CartesianProductGenerator3::Iterator::Advance()
```

AST · строки 3318–3330

```
3319 Вызывает assert(!AtEnd())
3320 Операция — ++current3_
3321 Если (current3_ == end3_)
3322   Записывает в current3_ значение begin3_
3323   Операция — ++current2_
3325 Если (current2_ == end2_)
3326   Записывает в current2_ значение begin2_
3327   Операция — ++current1_
3329 Вызывает ComputeCurrentValue()
```

<a id="sym-1822210"></a>

## testing::internal::CartesianProductGenerator3::Iterator::Clone

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 3331 · function

```
ParamIteratorInterface<ParamType> * testing::internal::CartesianProductGenerator3::Iterator::Clone() const
```

AST · строки 3331–3333

```
3332 Возвращает new Iterator(*this)
```

<a id="sym-1822211"></a>

## testing::internal::CartesianProductGenerator3::Iterator::Current

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 3334 · function

```
const ParamType * testing::internal::CartesianProductGenerator3::Iterator::Current() const
```

Применяет унарный оператор & к current_value_ и возвращает результат.

AST · строки 3334–3334

```
3334 Возвращает &current_value_
```

<a id="sym-1822212"></a>

## testing::internal::CartesianProductGenerator3::Iterator::Equals

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 3335 · function

```
bool testing::internal::CartesianProductGenerator3::Iterator::Equals(const ParamIteratorInterface<ParamType> & other) const
```

AST · строки 3335–3351

```
3338 Операция — GTEST_CHECK_(BaseGenerator() == other.BaseGenerator()) << "The program attempted to compare iterators " << "from different generators." << std::endl
3341 Объявляет — const Iterator* typed_other = CheckedDowncastToActualType<const Iterator>(&other);
3346 Возвращает (AtEnd() && typed_other->AtEnd()) || ( current1_ == typed_other->current1_ && current2_ == typed_other->current2_ && current3_ == typed_other->current3_)
```

<a id="sym-1822213"></a>

## testing::internal::CartesianProductGenerator3::Iterator::Iterator

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 3354 · function

```
testing::internal::CartesianProductGenerator3::Iterator::Iterator(const Iterator & other)
```

AST · строки 3354–3366

```
3355 Инициализирует — : base_(other.base_), begin1_(other.begin1_), end1_(other.end1_), current1_(other.current1_), begin2_(other.begin2_), end2_(other.end2_), current2_(other.current2_), begin3_(other.begin3_), end3_(other.end3_), current3_(other.current3_)
3365 Вызывает ComputeCurrentValue()
```

<a id="sym-1822214"></a>

## testing::internal::CartesianProductGenerator3::Iterator::ComputeCurrentValue

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 3368 · function

```
void testing::internal::CartesianProductGenerator3::Iterator::ComputeCurrentValue()
```

AST · строки 3368–3371

```
3369 Если (!AtEnd())
3370   Записывает в current_value_ значение ParamType(*current1_, *current2_, *current3_)
```

<a id="sym-1822215"></a>

## testing::internal::CartesianProductGenerator3::Iterator::AtEnd

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 3372 · function

```
bool testing::internal::CartesianProductGenerator3::Iterator::AtEnd() const
```

AST · строки 3372–3379

```
3375 Возвращает current1_ == end1_ || current2_ == end2_ || current3_ == end3_
```

<a id="sym-1822216"></a>

## testing::internal::CartesianProductGenerator3::Iterator::operator =

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 3382 · prototype

```
void testing::internal::CartesianProductGenerator3::Iterator::operator =(const Iterator & other)
```

Комментарий исходника

```
No implementation - assignment is unsupported.
```

<a id="sym-1822217"></a>

## testing::internal::CartesianProductGenerator3::operator =

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 3400 · prototype

```
void testing::internal::CartesianProductGenerator3::operator =(const CartesianProductGenerator3 & other)
```

Комментарий исходника

```
No implementation - assignment is unsupported.
```

<a id="sym-1822218"></a>

## testing::internal::CartesianProductGenerator4::CartesianProductGenerator4

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 3414 · function

```
testing::internal::CartesianProductGenerator4::CartesianProductGenerator4(const ParamGenerator<T1> & g1,const ParamGenerator<T2> & g2,const ParamGenerator<T3> & g3,const ParamGenerator<T4> & g4)
```

AST · строки 3414–3417

```
3417 Инициализирует — : g1_(g1), g2_(g2), g3_(g3), g4_(g4)
3417 Пустое тело функции.
```

<a id="sym-1822219"></a>

## testing::internal::CartesianProductGenerator4::~CartesianProductGenerator4

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 3418 · function

```
testing::internal::CartesianProductGenerator4::~CartesianProductGenerator4()
```

AST · строки 3418–3418

```
3418 Пустое тело функции.
```

<a id="sym-1822220"></a>

## testing::internal::CartesianProductGenerator4::Begin

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 3420 · function

```
ParamIteratorInterface<ParamType> * testing::internal::CartesianProductGenerator4::Begin() const
```

AST · строки 3420–3423

```
3421 Возвращает new Iterator(this, g1_, g1_.begin(), g2_, g2_.begin(), g3_, g3_.begin(), g4_, g4_.begin())
```

<a id="sym-1822221"></a>

## testing::internal::CartesianProductGenerator4::End

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 3424 · function

```
ParamIteratorInterface<ParamType> * testing::internal::CartesianProductGenerator4::End() const
```

AST · строки 3424–3427

```
3425 Возвращает new Iterator(this, g1_, g1_.end(), g2_, g2_.end(), g3_, g3_.end(), g4_, g4_.end())
```

<a id="sym-1822222"></a>

## testing::internal::CartesianProductGenerator4::Iterator::Iterator

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 3432 · function

```
testing::internal::CartesianProductGenerator4::Iterator::Iterator(const ParamGeneratorInterface<ParamType> * base,const ParamGenerator<T1> & g1,const typename ParamGenerator<T1>::iterator & current1,const ParamGenerator<T2> & g2,const typename ParamGenerator<T2>::iterator & current2,const ParamGenerator<T3> & g3,const typename ParamGenerator<T3>::iterator & current3,const ParamGenerator<T4> & g4,const typename ParamGenerator<T4>::iterator & current4)
```

AST · строки 3432–3447

```
3441 Инициализирует — : base_(base), begin1_(g1.begin()), end1_(g1.end()), current1_(current1), begin2_(g2.begin()), end2_(g2.end()), current2_(current2), begin3_(g3.begin()), end3_(g3.end()), current3_(current3), begin4_(g4.begin()), end4_(g4.end()), current4_(current4)
3446 Вызывает ComputeCurrentValue()
```

<a id="sym-1822223"></a>

## testing::internal::CartesianProductGenerator4::Iterator::~Iterator

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 3448 · function

```
testing::internal::CartesianProductGenerator4::Iterator::~Iterator()
```

AST · строки 3448–3448

```
3448 Пустое тело функции.
```

<a id="sym-1822224"></a>

## testing::internal::CartesianProductGenerator4::Iterator::BaseGenerator

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 3450 · function

```
const ParamGeneratorInterface<ParamType> * testing::internal::CartesianProductGenerator4::Iterator::BaseGenerator() const
```

AST · строки 3450–3452

```
3451 Возвращает base_
```

<a id="sym-1822225"></a>

## testing::internal::CartesianProductGenerator4::Iterator::Advance

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 3455 · function

```
void testing::internal::CartesianProductGenerator4::Iterator::Advance()
```

AST · строки 3455–3471

```
3456 Вызывает assert(!AtEnd())
3457 Операция — ++current4_
3458 Если (current4_ == end4_)
3459   Записывает в current4_ значение begin4_
3460   Операция — ++current3_
3462 Если (current3_ == end3_)
3463   Записывает в current3_ значение begin3_
3464   Операция — ++current2_
3466 Если (current2_ == end2_)
3467   Записывает в current2_ значение begin2_
3468   Операция — ++current1_
3470 Вызывает ComputeCurrentValue()
```

<a id="sym-1822226"></a>

## testing::internal::CartesianProductGenerator4::Iterator::Clone

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 3472 · function

```
ParamIteratorInterface<ParamType> * testing::internal::CartesianProductGenerator4::Iterator::Clone() const
```

AST · строки 3472–3474

```
3473 Возвращает new Iterator(*this)
```

<a id="sym-1822227"></a>

## testing::internal::CartesianProductGenerator4::Iterator::Current

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 3475 · function

```
const ParamType * testing::internal::CartesianProductGenerator4::Iterator::Current() const
```

Применяет унарный оператор & к current_value_ и возвращает результат.

AST · строки 3475–3475

```
3475 Возвращает &current_value_
```

<a id="sym-1822228"></a>

## testing::internal::CartesianProductGenerator4::Iterator::Equals

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 3476 · function

```
bool testing::internal::CartesianProductGenerator4::Iterator::Equals(const ParamIteratorInterface<ParamType> & other) const
```

AST · строки 3476–3493

```
3479 Операция — GTEST_CHECK_(BaseGenerator() == other.BaseGenerator()) << "The program attempted to compare iterators " << "from different generators." << std::endl
3482 Объявляет — const Iterator* typed_other = CheckedDowncastToActualType<const Iterator>(&other);
3487 Возвращает (AtEnd() && typed_other->AtEnd()) || ( current1_ == typed_other->current1_ && current2_ == typed_other->current2_ && current3_ == typed_other->current3_ && current4_ == typed_other->current4_)
```

<a id="sym-1822229"></a>

## testing::internal::CartesianProductGenerator4::Iterator::Iterator

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 3496 · function

```
testing::internal::CartesianProductGenerator4::Iterator::Iterator(const Iterator & other)
```

AST · строки 3496–3511

```
3497 Инициализирует — : base_(other.base_), begin1_(other.begin1_), end1_(other.end1_), current1_(other.current1_), begin2_(other.begin2_), end2_(other.end2_), current2_(other.current2_), begin3_(other.begin3_), end3_(other.end3_), current3_(other.current3_), begin4_(other.begin4_), end4_(other.end4_), current4_(other.current4_)
3510 Вызывает ComputeCurrentValue()
```

<a id="sym-1822230"></a>

## testing::internal::CartesianProductGenerator4::Iterator::ComputeCurrentValue

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 3513 · function

```
void testing::internal::CartesianProductGenerator4::Iterator::ComputeCurrentValue()
```

AST · строки 3513–3517

```
3514 Если (!AtEnd())
3515   Записывает в current_value_ значение ParamType(*current1_, *current2_, *current3_, *current4_)
```

<a id="sym-1822231"></a>

## testing::internal::CartesianProductGenerator4::Iterator::AtEnd

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 3518 · function

```
bool testing::internal::CartesianProductGenerator4::Iterator::AtEnd() const
```

AST · строки 3518–3526

```
3521 Возвращает current1_ == end1_ || current2_ == end2_ || current3_ == end3_ || current4_ == end4_
```

<a id="sym-1822232"></a>

## testing::internal::CartesianProductGenerator4::Iterator::operator =

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 3529 · prototype

```
void testing::internal::CartesianProductGenerator4::Iterator::operator =(const Iterator & other)
```

Комментарий исходника

```
No implementation - assignment is unsupported.
```

<a id="sym-1822233"></a>

## testing::internal::CartesianProductGenerator4::operator =

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 3550 · prototype

```
void testing::internal::CartesianProductGenerator4::operator =(const CartesianProductGenerator4 & other)
```

Комментарий исходника

```
No implementation - assignment is unsupported.
```

<a id="sym-1822234"></a>

## testing::internal::CartesianProductGenerator5::CartesianProductGenerator5

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 3565 · function

```
testing::internal::CartesianProductGenerator5::CartesianProductGenerator5(const ParamGenerator<T1> & g1,const ParamGenerator<T2> & g2,const ParamGenerator<T3> & g3,const ParamGenerator<T4> & g4,const ParamGenerator<T5> & g5)
```

AST · строки 3565–3568

```
3568 Инициализирует — : g1_(g1), g2_(g2), g3_(g3), g4_(g4), g5_(g5)
3568 Пустое тело функции.
```

<a id="sym-1822235"></a>

## testing::internal::CartesianProductGenerator5::~CartesianProductGenerator5

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 3569 · function

```
testing::internal::CartesianProductGenerator5::~CartesianProductGenerator5()
```

AST · строки 3569–3569

```
3569 Пустое тело функции.
```

<a id="sym-1822236"></a>

## testing::internal::CartesianProductGenerator5::Begin

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 3571 · function

```
ParamIteratorInterface<ParamType> * testing::internal::CartesianProductGenerator5::Begin() const
```

AST · строки 3571–3574

```
3572 Возвращает new Iterator(this, g1_, g1_.begin(), g2_, g2_.begin(), g3_, g3_.begin(), g4_, g4_.begin(), g5_, g5_.begin())
```

<a id="sym-1822237"></a>

## testing::internal::CartesianProductGenerator5::End

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 3575 · function

```
ParamIteratorInterface<ParamType> * testing::internal::CartesianProductGenerator5::End() const
```

AST · строки 3575–3578

```
3576 Возвращает new Iterator(this, g1_, g1_.end(), g2_, g2_.end(), g3_, g3_.end(), g4_, g4_.end(), g5_, g5_.end())
```

<a id="sym-1822238"></a>

## testing::internal::CartesianProductGenerator5::Iterator::Iterator

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 3583 · function

```
testing::internal::CartesianProductGenerator5::Iterator::Iterator(const ParamGeneratorInterface<ParamType> * base,const ParamGenerator<T1> & g1,const typename ParamGenerator<T1>::iterator & current1,const ParamGenerator<T2> & g2,const typename ParamGenerator<T2>::iterator & current2,const ParamGenerator<T3> & g3,const typename ParamGenerator<T3>::iterator & current3,const ParamGenerator<T4> & g4,const typename ParamGenerator<T4>::iterator & current4,const ParamGenerator<T5> & g5,const typename ParamGenerator<T5>::iterator & current5)
```

AST · строки 3583–3601

```
3594 Инициализирует — : base_(base), begin1_(g1.begin()), end1_(g1.end()), current1_(current1), begin2_(g2.begin()), end2_(g2.end()), current2_(current2), begin3_(g3.begin()), end3_(g3.end()), current3_(current3), begin4_(g4.begin()), end4_(g4.end()), current4_(current4), begin5_(g5.begin()), end5_(g5.end()), current5_(current5)
3600 Вызывает ComputeCurrentValue()
```

<a id="sym-1822239"></a>

## testing::internal::CartesianProductGenerator5::Iterator::~Iterator

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 3602 · function

```
testing::internal::CartesianProductGenerator5::Iterator::~Iterator()
```

AST · строки 3602–3602

```
3602 Пустое тело функции.
```

<a id="sym-1822240"></a>

## testing::internal::CartesianProductGenerator5::Iterator::BaseGenerator

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 3604 · function

```
const ParamGeneratorInterface<ParamType> * testing::internal::CartesianProductGenerator5::Iterator::BaseGenerator() const
```

AST · строки 3604–3606

```
3605 Возвращает base_
```

<a id="sym-1822241"></a>

## testing::internal::CartesianProductGenerator5::Iterator::Advance

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 3609 · function

```
void testing::internal::CartesianProductGenerator5::Iterator::Advance()
```

AST · строки 3609–3629

```
3610 Вызывает assert(!AtEnd())
3611 Операция — ++current5_
3612 Если (current5_ == end5_)
3613   Записывает в current5_ значение begin5_
3614   Операция — ++current4_
3616 Если (current4_ == end4_)
3617   Записывает в current4_ значение begin4_
3618   Операция — ++current3_
3620 Если (current3_ == end3_)
3621   Записывает в current3_ значение begin3_
3622   Операция — ++current2_
3624 Если (current2_ == end2_)
3625   Записывает в current2_ значение begin2_
3626   Операция — ++current1_
3628 Вызывает ComputeCurrentValue()
```

<a id="sym-1822242"></a>

## testing::internal::CartesianProductGenerator5::Iterator::Clone

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 3630 · function

```
ParamIteratorInterface<ParamType> * testing::internal::CartesianProductGenerator5::Iterator::Clone() const
```

AST · строки 3630–3632

```
3631 Возвращает new Iterator(*this)
```

<a id="sym-1822243"></a>

## testing::internal::CartesianProductGenerator5::Iterator::Current

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 3633 · function

```
const ParamType * testing::internal::CartesianProductGenerator5::Iterator::Current() const
```

Применяет унарный оператор & к current_value_ и возвращает результат.

AST · строки 3633–3633

```
3633 Возвращает &current_value_
```

<a id="sym-1822244"></a>

## testing::internal::CartesianProductGenerator5::Iterator::Equals

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 3634 · function

```
bool testing::internal::CartesianProductGenerator5::Iterator::Equals(const ParamIteratorInterface<ParamType> & other) const
```

AST · строки 3634–3652

```
3637 Операция — GTEST_CHECK_(BaseGenerator() == other.BaseGenerator()) << "The program attempted to compare iterators " << "from different generators." << std::endl
3640 Объявляет — const Iterator* typed_other = CheckedDowncastToActualType<const Iterator>(&other);
3645 Возвращает (AtEnd() && typed_other->AtEnd()) || ( current1_ == typed_other->current1_ && current2_ == typed_other->current2_ && current3_ == typed_other->current3_ && current4_ == typed_other->current4_ && current5_ == typed_other->current5_)
```

<a id="sym-1822245"></a>

## testing::internal::CartesianProductGenerator5::Iterator::Iterator

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 3655 · function

```
testing::internal::CartesianProductGenerator5::Iterator::Iterator(const Iterator & other)
```

AST · строки 3655–3673

```
3656 Инициализирует — : base_(other.base_), begin1_(other.begin1_), end1_(other.end1_), current1_(other.current1_), begin2_(other.begin2_), end2_(other.end2_), current2_(other.current2_), begin3_(other.begin3_), end3_(other.end3_), current3_(other.current3_), begin4_(other.begin4_), end4_(other.end4_), current4_(other.current4_), begin5_(other.begin5_), end5_(other.end5_), current5_(other.current5_)
3672 Вызывает ComputeCurrentValue()
```

<a id="sym-1822246"></a>

## testing::internal::CartesianProductGenerator5::Iterator::ComputeCurrentValue

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 3675 · function

```
void testing::internal::CartesianProductGenerator5::Iterator::ComputeCurrentValue()
```

AST · строки 3675–3679

```
3676 Если (!AtEnd())
3677   Записывает в current_value_ значение ParamType(*current1_, *current2_, *current3_, *current4_, *current5_)
```

<a id="sym-1822247"></a>

## testing::internal::CartesianProductGenerator5::Iterator::AtEnd

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 3680 · function

```
bool testing::internal::CartesianProductGenerator5::Iterator::AtEnd() const
```

AST · строки 3680–3689

```
3683 Возвращает current1_ == end1_ || current2_ == end2_ || current3_ == end3_ || current4_ == end4_ || current5_ == end5_
```

<a id="sym-1822248"></a>

## testing::internal::CartesianProductGenerator5::Iterator::operator =

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 3692 · prototype

```
void testing::internal::CartesianProductGenerator5::Iterator::operator =(const Iterator & other)
```

Комментарий исходника

```
No implementation - assignment is unsupported.
```

<a id="sym-1822249"></a>

## testing::internal::CartesianProductGenerator5::operator =

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 3716 · prototype

```
void testing::internal::CartesianProductGenerator5::operator =(const CartesianProductGenerator5 & other)
```

Комментарий исходника

```
No implementation - assignment is unsupported.
```

<a id="sym-1822250"></a>

## testing::internal::CartesianProductGenerator6::CartesianProductGenerator6

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 3734 · function

```
testing::internal::CartesianProductGenerator6::CartesianProductGenerator6(const ParamGenerator<T1> & g1,const ParamGenerator<T2> & g2,const ParamGenerator<T3> & g3,const ParamGenerator<T4> & g4,const ParamGenerator<T5> & g5,const ParamGenerator<T6> & g6)
```

AST · строки 3734–3738

```
3738 Инициализирует — : g1_(g1), g2_(g2), g3_(g3), g4_(g4), g5_(g5), g6_(g6)
3738 Пустое тело функции.
```

<a id="sym-1822251"></a>

## testing::internal::CartesianProductGenerator6::~CartesianProductGenerator6

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 3739 · function

```
testing::internal::CartesianProductGenerator6::~CartesianProductGenerator6()
```

AST · строки 3739–3739

```
3739 Пустое тело функции.
```

<a id="sym-1822252"></a>

## testing::internal::CartesianProductGenerator6::Begin

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 3741 · function

```
ParamIteratorInterface<ParamType> * testing::internal::CartesianProductGenerator6::Begin() const
```

AST · строки 3741–3744

```
3742 Возвращает new Iterator(this, g1_, g1_.begin(), g2_, g2_.begin(), g3_, g3_.begin(), g4_, g4_.begin(), g5_, g5_.begin(), g6_, g6_.begin())
```

<a id="sym-1822253"></a>

## testing::internal::CartesianProductGenerator6::End

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 3745 · function

```
ParamIteratorInterface<ParamType> * testing::internal::CartesianProductGenerator6::End() const
```

AST · строки 3745–3748

```
3746 Возвращает new Iterator(this, g1_, g1_.end(), g2_, g2_.end(), g3_, g3_.end(), g4_, g4_.end(), g5_, g5_.end(), g6_, g6_.end())
```

<a id="sym-1822254"></a>

## testing::internal::CartesianProductGenerator6::Iterator::Iterator

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 3753 · function

```
testing::internal::CartesianProductGenerator6::Iterator::Iterator(const ParamGeneratorInterface<ParamType> * base,const ParamGenerator<T1> & g1,const typename ParamGenerator<T1>::iterator & current1,const ParamGenerator<T2> & g2,const typename ParamGenerator<T2>::iterator & current2,const ParamGenerator<T3> & g3,const typename ParamGenerator<T3>::iterator & current3,const ParamGenerator<T4> & g4,const typename ParamGenerator<T4>::iterator & current4,const ParamGenerator<T5> & g5,const typename ParamGenerator<T5>::iterator & current5,const ParamGenerator<T6> & g6,const typename ParamGenerator<T6>::iterator & current6)
```

AST · строки 3753–3774

```
3766 Инициализирует — : base_(base), begin1_(g1.begin()), end1_(g1.end()), current1_(current1), begin2_(g2.begin()), end2_(g2.end()), current2_(current2), begin3_(g3.begin()), end3_(g3.end()), current3_(current3), begin4_(g4.begin()), end4_(g4.end()), current4_(current4), begin5_(g5.begin()), end5_(g5.end()), current5_(current5), begin6_(g6.begin()), end6_(g6.end()), current6_(current6)
3773 Вызывает ComputeCurrentValue()
```

<a id="sym-1822255"></a>

## testing::internal::CartesianProductGenerator6::Iterator::~Iterator

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 3775 · function

```
testing::internal::CartesianProductGenerator6::Iterator::~Iterator()
```

AST · строки 3775–3775

```
3775 Пустое тело функции.
```

<a id="sym-1822256"></a>

## testing::internal::CartesianProductGenerator6::Iterator::BaseGenerator

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 3777 · function

```
const ParamGeneratorInterface<ParamType> * testing::internal::CartesianProductGenerator6::Iterator::BaseGenerator() const
```

AST · строки 3777–3779

```
3778 Возвращает base_
```

<a id="sym-1822257"></a>

## testing::internal::CartesianProductGenerator6::Iterator::Advance

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 3782 · function

```
void testing::internal::CartesianProductGenerator6::Iterator::Advance()
```

AST · строки 3782–3806

```
3783 Вызывает assert(!AtEnd())
3784 Операция — ++current6_
3785 Если (current6_ == end6_)
3786   Записывает в current6_ значение begin6_
3787   Операция — ++current5_
3789 Если (current5_ == end5_)
3790   Записывает в current5_ значение begin5_
3791   Операция — ++current4_
3793 Если (current4_ == end4_)
3794   Записывает в current4_ значение begin4_
3795   Операция — ++current3_
3797 Если (current3_ == end3_)
3798   Записывает в current3_ значение begin3_
3799   Операция — ++current2_
3801 Если (current2_ == end2_)
3802   Записывает в current2_ значение begin2_
3803   Операция — ++current1_
3805 Вызывает ComputeCurrentValue()
```

<a id="sym-1822258"></a>

## testing::internal::CartesianProductGenerator6::Iterator::Clone

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 3807 · function

```
ParamIteratorInterface<ParamType> * testing::internal::CartesianProductGenerator6::Iterator::Clone() const
```

AST · строки 3807–3809

```
3808 Возвращает new Iterator(*this)
```

<a id="sym-1822259"></a>

## testing::internal::CartesianProductGenerator6::Iterator::Current

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 3810 · function

```
const ParamType * testing::internal::CartesianProductGenerator6::Iterator::Current() const
```

Применяет унарный оператор & к current_value_ и возвращает результат.

AST · строки 3810–3810

```
3810 Возвращает &current_value_
```

<a id="sym-1822260"></a>

## testing::internal::CartesianProductGenerator6::Iterator::Equals

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 3811 · function

```
bool testing::internal::CartesianProductGenerator6::Iterator::Equals(const ParamIteratorInterface<ParamType> & other) const
```

AST · строки 3811–3830

```
3814 Операция — GTEST_CHECK_(BaseGenerator() == other.BaseGenerator()) << "The program attempted to compare iterators " << "from different generators." << std::endl
3817 Объявляет — const Iterator* typed_other = CheckedDowncastToActualType<const Iterator>(&other);
3822 Возвращает (AtEnd() && typed_other->AtEnd()) || ( current1_ == typed_other->current1_ && current2_ == typed_other->current2_ && current3_ == typed_other->current3_ && current4_ == typed_other->current4_ && current5_ == typed_other->current5_ && current6_ == typed_other->current6_)
```

<a id="sym-1822261"></a>

## testing::internal::CartesianProductGenerator6::Iterator::Iterator

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 3833 · function

```
testing::internal::CartesianProductGenerator6::Iterator::Iterator(const Iterator & other)
```

AST · строки 3833–3854

```
3834 Инициализирует — : base_(other.base_), begin1_(other.begin1_), end1_(other.end1_), current1_(other.current1_), begin2_(other.begin2_), end2_(other.end2_), current2_(other.current2_), begin3_(other.begin3_), end3_(other.end3_), current3_(other.current3_), begin4_(other.begin4_), end4_(other.end4_), current4_(other.current4_), begin5_(other.begin5_), end5_(other.end5_), current5_(other.current5_), begin6_(other.begin6_), end6_(other.end6_), current6_(other.current6_)
3853 Вызывает ComputeCurrentValue()
```

<a id="sym-1822262"></a>

## testing::internal::CartesianProductGenerator6::Iterator::ComputeCurrentValue

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 3856 · function

```
void testing::internal::CartesianProductGenerator6::Iterator::ComputeCurrentValue()
```

AST · строки 3856–3860

```
3857 Если (!AtEnd())
3858   Записывает в current_value_ значение ParamType(*current1_, *current2_, *current3_, *current4_, *current5_, *current6_)
```

<a id="sym-1822263"></a>

## testing::internal::CartesianProductGenerator6::Iterator::AtEnd

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 3861 · function

```
bool testing::internal::CartesianProductGenerator6::Iterator::AtEnd() const
```

AST · строки 3861–3871

```
3864 Возвращает current1_ == end1_ || current2_ == end2_ || current3_ == end3_ || current4_ == end4_ || current5_ == end5_ || current6_ == end6_
```

<a id="sym-1822264"></a>

## testing::internal::CartesianProductGenerator6::Iterator::operator =

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 3874 · prototype

```
void testing::internal::CartesianProductGenerator6::Iterator::operator =(const Iterator & other)
```

Комментарий исходника

```
No implementation - assignment is unsupported.
```

<a id="sym-1822265"></a>

## testing::internal::CartesianProductGenerator6::operator =

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 3901 · prototype

```
void testing::internal::CartesianProductGenerator6::operator =(const CartesianProductGenerator6 & other)
```

Комментарий исходника

```
No implementation - assignment is unsupported.
```

<a id="sym-1822266"></a>

## testing::internal::CartesianProductGenerator7::CartesianProductGenerator7

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 3920 · function

```
testing::internal::CartesianProductGenerator7::CartesianProductGenerator7(const ParamGenerator<T1> & g1,const ParamGenerator<T2> & g2,const ParamGenerator<T3> & g3,const ParamGenerator<T4> & g4,const ParamGenerator<T5> & g5,const ParamGenerator<T6> & g6,const ParamGenerator<T7> & g7)
```

AST · строки 3920–3924

```
3924 Инициализирует — : g1_(g1), g2_(g2), g3_(g3), g4_(g4), g5_(g5), g6_(g6), g7_(g7)
3924 Пустое тело функции.
```

<a id="sym-1822267"></a>

## testing::internal::CartesianProductGenerator7::~CartesianProductGenerator7

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 3925 · function

```
testing::internal::CartesianProductGenerator7::~CartesianProductGenerator7()
```

AST · строки 3925–3925

```
3925 Пустое тело функции.
```

<a id="sym-1822268"></a>

## testing::internal::CartesianProductGenerator7::Begin

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 3927 · function

```
ParamIteratorInterface<ParamType> * testing::internal::CartesianProductGenerator7::Begin() const
```

AST · строки 3927–3931

```
3928 Возвращает new Iterator(this, g1_, g1_.begin(), g2_, g2_.begin(), g3_, g3_.begin(), g4_, g4_.begin(), g5_, g5_.begin(), g6_, g6_.begin(), g7_, g7_.begin())
```

<a id="sym-1822269"></a>

## testing::internal::CartesianProductGenerator7::End

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 3932 · function

```
ParamIteratorInterface<ParamType> * testing::internal::CartesianProductGenerator7::End() const
```

AST · строки 3932–3935

```
3933 Возвращает new Iterator(this, g1_, g1_.end(), g2_, g2_.end(), g3_, g3_.end(), g4_, g4_.end(), g5_, g5_.end(), g6_, g6_.end(), g7_, g7_.end())
```

<a id="sym-1822270"></a>

## testing::internal::CartesianProductGenerator7::Iterator::Iterator

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 3940 · function

```
testing::internal::CartesianProductGenerator7::Iterator::Iterator(const ParamGeneratorInterface<ParamType> * base,const ParamGenerator<T1> & g1,const typename ParamGenerator<T1>::iterator & current1,const ParamGenerator<T2> & g2,const typename ParamGenerator<T2>::iterator & current2,const ParamGenerator<T3> & g3,const typename ParamGenerator<T3>::iterator & current3,const ParamGenerator<T4> & g4,const typename ParamGenerator<T4>::iterator & current4,const ParamGenerator<T5> & g5,const typename ParamGenerator<T5>::iterator & current5,const ParamGenerator<T6> & g6,const typename ParamGenerator<T6>::iterator & current6,const ParamGenerator<T7> & g7,const typename ParamGenerator<T7>::iterator & current7)
```

AST · строки 3940–3964

```
3955 Инициализирует — : base_(base), begin1_(g1.begin()), end1_(g1.end()), current1_(current1), begin2_(g2.begin()), end2_(g2.end()), current2_(current2), begin3_(g3.begin()), end3_(g3.end()), current3_(current3), begin4_(g4.begin()), end4_(g4.end()), current4_(current4), begin5_(g5.begin()), end5_(g5.end()), current5_(current5), begin6_(g6.begin()), end6_(g6.end()), current6_(current6), begin7_(g7.begin()), end7_(g7.end()), current7_(current7)
3963 Вызывает ComputeCurrentValue()
```

<a id="sym-1822271"></a>

## testing::internal::CartesianProductGenerator7::Iterator::~Iterator

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 3965 · function

```
testing::internal::CartesianProductGenerator7::Iterator::~Iterator()
```

AST · строки 3965–3965

```
3965 Пустое тело функции.
```

<a id="sym-1822272"></a>

## testing::internal::CartesianProductGenerator7::Iterator::BaseGenerator

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 3967 · function

```
const ParamGeneratorInterface<ParamType> * testing::internal::CartesianProductGenerator7::Iterator::BaseGenerator() const
```

AST · строки 3967–3969

```
3968 Возвращает base_
```

<a id="sym-1822273"></a>

## testing::internal::CartesianProductGenerator7::Iterator::Advance

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 3972 · function

```
void testing::internal::CartesianProductGenerator7::Iterator::Advance()
```

AST · строки 3972–4000

```
3973 Вызывает assert(!AtEnd())
3974 Операция — ++current7_
3975 Если (current7_ == end7_)
3976   Записывает в current7_ значение begin7_
3977   Операция — ++current6_
3979 Если (current6_ == end6_)
3980   Записывает в current6_ значение begin6_
3981   Операция — ++current5_
3983 Если (current5_ == end5_)
3984   Записывает в current5_ значение begin5_
3985   Операция — ++current4_
3987 Если (current4_ == end4_)
3988   Записывает в current4_ значение begin4_
3989   Операция — ++current3_
3991 Если (current3_ == end3_)
3992   Записывает в current3_ значение begin3_
3993   Операция — ++current2_
3995 Если (current2_ == end2_)
3996   Записывает в current2_ значение begin2_
3997   Операция — ++current1_
3999 Вызывает ComputeCurrentValue()
```

<a id="sym-1822274"></a>

## testing::internal::CartesianProductGenerator7::Iterator::Clone

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 4001 · function

```
ParamIteratorInterface<ParamType> * testing::internal::CartesianProductGenerator7::Iterator::Clone() const
```

AST · строки 4001–4003

```
4002 Возвращает new Iterator(*this)
```

<a id="sym-1822275"></a>

## testing::internal::CartesianProductGenerator7::Iterator::Current

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 4004 · function

```
const ParamType * testing::internal::CartesianProductGenerator7::Iterator::Current() const
```

Применяет унарный оператор & к current_value_ и возвращает результат.

AST · строки 4004–4004

```
4004 Возвращает &current_value_
```

<a id="sym-1822276"></a>

## testing::internal::CartesianProductGenerator7::Iterator::Equals

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 4005 · function

```
bool testing::internal::CartesianProductGenerator7::Iterator::Equals(const ParamIteratorInterface<ParamType> & other) const
```

AST · строки 4005–4025

```
4008 Операция — GTEST_CHECK_(BaseGenerator() == other.BaseGenerator()) << "The program attempted to compare iterators " << "from different generators." << std::endl
4011 Объявляет — const Iterator* typed_other = CheckedDowncastToActualType<const Iterator>(&other);
4016 Возвращает (AtEnd() && typed_other->AtEnd()) || ( current1_ == typed_other->current1_ && current2_ == typed_other->current2_ && current3_ == typed_other->current3_ && current4_ == typed_other->current4_ && current5_ == typed_other->current5_ && current6_ == typed_other->current6_ && current7_ == typed_other->current7_)
```

<a id="sym-1822277"></a>

## testing::internal::CartesianProductGenerator7::Iterator::Iterator

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 4028 · function

```
testing::internal::CartesianProductGenerator7::Iterator::Iterator(const Iterator & other)
```

AST · строки 4028–4052

```
4029 Инициализирует — : base_(other.base_), begin1_(other.begin1_), end1_(other.end1_), current1_(other.current1_), begin2_(other.begin2_), end2_(other.end2_), current2_(other.current2_), begin3_(other.begin3_), end3_(other.end3_), current3_(other.current3_), begin4_(other.begin4_), end4_(other.end4_), current4_(other.current4_), begin5_(other.begin5_), end5_(other.end5_), current5_(other.current5_), begin6_(other.begin6_), end6_(other.end6_), current6_(other.current6_), begin7_(other.begin7_), end7_(other.end7_), current7_(other.current7_)
4051 Вызывает ComputeCurrentValue()
```

<a id="sym-1822278"></a>

## testing::internal::CartesianProductGenerator7::Iterator::ComputeCurrentValue

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 4054 · function

```
void testing::internal::CartesianProductGenerator7::Iterator::ComputeCurrentValue()
```

AST · строки 4054–4058

```
4055 Если (!AtEnd())
4056   Записывает в current_value_ значение ParamType(*current1_, *current2_, *current3_, *current4_, *current5_, *current6_, *current7_)
```

<a id="sym-1822279"></a>

## testing::internal::CartesianProductGenerator7::Iterator::AtEnd

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 4059 · function

```
bool testing::internal::CartesianProductGenerator7::Iterator::AtEnd() const
```

AST · строки 4059–4070

```
4062 Возвращает current1_ == end1_ || current2_ == end2_ || current3_ == end3_ || current4_ == end4_ || current5_ == end5_ || current6_ == end6_ || current7_ == end7_
```

<a id="sym-1822280"></a>

## testing::internal::CartesianProductGenerator7::Iterator::operator =

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 4073 · prototype

```
void testing::internal::CartesianProductGenerator7::Iterator::operator =(const Iterator & other)
```

Комментарий исходника

```
No implementation - assignment is unsupported.
```

<a id="sym-1822281"></a>

## testing::internal::CartesianProductGenerator7::operator =

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 4103 · prototype

```
void testing::internal::CartesianProductGenerator7::operator =(const CartesianProductGenerator7 & other)
```

Комментарий исходника

```
No implementation - assignment is unsupported.
```

<a id="sym-1822282"></a>

## testing::internal::CartesianProductGenerator8::CartesianProductGenerator8

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 4123 · function

```
testing::internal::CartesianProductGenerator8::CartesianProductGenerator8(const ParamGenerator<T1> & g1,const ParamGenerator<T2> & g2,const ParamGenerator<T3> & g3,const ParamGenerator<T4> & g4,const ParamGenerator<T5> & g5,const ParamGenerator<T6> & g6,const ParamGenerator<T7> & g7,const ParamGenerator<T8> & g8)
```

AST · строки 4123–4129

```
4128 Инициализирует — : g1_(g1), g2_(g2), g3_(g3), g4_(g4), g5_(g5), g6_(g6), g7_(g7), g8_(g8)
4129 Пустое тело функции.
```

<a id="sym-1822283"></a>

## testing::internal::CartesianProductGenerator8::~CartesianProductGenerator8

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 4130 · function

```
testing::internal::CartesianProductGenerator8::~CartesianProductGenerator8()
```

AST · строки 4130–4130

```
4130 Пустое тело функции.
```

<a id="sym-1822284"></a>

## testing::internal::CartesianProductGenerator8::Begin

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 4132 · function

```
ParamIteratorInterface<ParamType> * testing::internal::CartesianProductGenerator8::Begin() const
```

AST · строки 4132–4136

```
4133 Возвращает new Iterator(this, g1_, g1_.begin(), g2_, g2_.begin(), g3_, g3_.begin(), g4_, g4_.begin(), g5_, g5_.begin(), g6_, g6_.begin(), g7_, g7_.begin(), g8_, g8_.begin())
```

<a id="sym-1822285"></a>

## testing::internal::CartesianProductGenerator8::End

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 4137 · function

```
ParamIteratorInterface<ParamType> * testing::internal::CartesianProductGenerator8::End() const
```

AST · строки 4137–4141

```
4138 Возвращает new Iterator(this, g1_, g1_.end(), g2_, g2_.end(), g3_, g3_.end(), g4_, g4_.end(), g5_, g5_.end(), g6_, g6_.end(), g7_, g7_.end(), g8_, g8_.end())
```

<a id="sym-1822286"></a>

## testing::internal::CartesianProductGenerator8::Iterator::Iterator

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 4146 · function

```
testing::internal::CartesianProductGenerator8::Iterator::Iterator(const ParamGeneratorInterface<ParamType> * base,const ParamGenerator<T1> & g1,const typename ParamGenerator<T1>::iterator & current1,const ParamGenerator<T2> & g2,const typename ParamGenerator<T2>::iterator & current2,const ParamGenerator<T3> & g3,const typename ParamGenerator<T3>::iterator & current3,const ParamGenerator<T4> & g4,const typename ParamGenerator<T4>::iterator & current4,const ParamGenerator<T5> & g5,const typename ParamGenerator<T5>::iterator & current5,const ParamGenerator<T6> & g6,const typename ParamGenerator<T6>::iterator & current6,const ParamGenerator<T7> & g7,const typename ParamGenerator<T7>::iterator & current7,const ParamGenerator<T8> & g8,const typename ParamGenerator<T8>::iterator & current8)
```

AST · строки 4146–4173

```
4163 Инициализирует — : base_(base), begin1_(g1.begin()), end1_(g1.end()), current1_(current1), begin2_(g2.begin()), end2_(g2.end()), current2_(current2), begin3_(g3.begin()), end3_(g3.end()), current3_(current3), begin4_(g4.begin()), end4_(g4.end()), current4_(current4), begin5_(g5.begin()), end5_(g5.end()), current5_(current5), begin6_(g6.begin()), end6_(g6.end()), current6_(current6), begin7_(g7.begin()), end7_(g7.end()), current7_(current7), begin8_(g8.begin()), end8_(g8.end()), current8_(current8)
4172 Вызывает ComputeCurrentValue()
```

<a id="sym-1822287"></a>

## testing::internal::CartesianProductGenerator8::Iterator::~Iterator

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 4174 · function

```
testing::internal::CartesianProductGenerator8::Iterator::~Iterator()
```

AST · строки 4174–4174

```
4174 Пустое тело функции.
```

<a id="sym-1822288"></a>

## testing::internal::CartesianProductGenerator8::Iterator::BaseGenerator

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 4176 · function

```
const ParamGeneratorInterface<ParamType> * testing::internal::CartesianProductGenerator8::Iterator::BaseGenerator() const
```

AST · строки 4176–4178

```
4177 Возвращает base_
```

<a id="sym-1822289"></a>

## testing::internal::CartesianProductGenerator8::Iterator::Advance

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 4181 · function

```
void testing::internal::CartesianProductGenerator8::Iterator::Advance()
```

AST · строки 4181–4213

```
4182 Вызывает assert(!AtEnd())
4183 Операция — ++current8_
4184 Если (current8_ == end8_)
4185   Записывает в current8_ значение begin8_
4186   Операция — ++current7_
4188 Если (current7_ == end7_)
4189   Записывает в current7_ значение begin7_
4190   Операция — ++current6_
4192 Если (current6_ == end6_)
4193   Записывает в current6_ значение begin6_
4194   Операция — ++current5_
4196 Если (current5_ == end5_)
4197   Записывает в current5_ значение begin5_
4198   Операция — ++current4_
4200 Если (current4_ == end4_)
4201   Записывает в current4_ значение begin4_
4202   Операция — ++current3_
4204 Если (current3_ == end3_)
4205   Записывает в current3_ значение begin3_
4206   Операция — ++current2_
4208 Если (current2_ == end2_)
4209   Записывает в current2_ значение begin2_
4210   Операция — ++current1_
4212 Вызывает ComputeCurrentValue()
```

<a id="sym-1822290"></a>

## testing::internal::CartesianProductGenerator8::Iterator::Clone

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 4214 · function

```
ParamIteratorInterface<ParamType> * testing::internal::CartesianProductGenerator8::Iterator::Clone() const
```

AST · строки 4214–4216

```
4215 Возвращает new Iterator(*this)
```

<a id="sym-1822291"></a>

## testing::internal::CartesianProductGenerator8::Iterator::Current

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 4217 · function

```
const ParamType * testing::internal::CartesianProductGenerator8::Iterator::Current() const
```

Применяет унарный оператор & к current_value_ и возвращает результат.

AST · строки 4217–4217

```
4217 Возвращает &current_value_
```

<a id="sym-1822292"></a>

## testing::internal::CartesianProductGenerator8::Iterator::Equals

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 4218 · function

```
bool testing::internal::CartesianProductGenerator8::Iterator::Equals(const ParamIteratorInterface<ParamType> & other) const
```

AST · строки 4218–4239

```
4221 Операция — GTEST_CHECK_(BaseGenerator() == other.BaseGenerator()) << "The program attempted to compare iterators " << "from different generators." << std::endl
4224 Объявляет — const Iterator* typed_other = CheckedDowncastToActualType<const Iterator>(&other);
4229 Возвращает (AtEnd() && typed_other->AtEnd()) || ( current1_ == typed_other->current1_ && current2_ == typed_other->current2_ && current3_ == typed_other->current3_ && current4_ == typed_other->current4_ && current5_ == typed_other->current5_ && current6_ == typed_other->current6_ && current7_ == typed_other->current7_ && current8_ == typed_other->current8_)
```

<a id="sym-1822293"></a>

## testing::internal::CartesianProductGenerator8::Iterator::Iterator

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 4242 · function

```
testing::internal::CartesianProductGenerator8::Iterator::Iterator(const Iterator & other)
```

AST · строки 4242–4269

```
4243 Инициализирует — : base_(other.base_), begin1_(other.begin1_), end1_(other.end1_), current1_(other.current1_), begin2_(other.begin2_), end2_(other.end2_), current2_(other.current2_), begin3_(other.begin3_), end3_(other.end3_), current3_(other.current3_), begin4_(other.begin4_), end4_(other.end4_), current4_(other.current4_), begin5_(other.begin5_), end5_(other.end5_), current5_(other.current5_), begin6_(other.begin6_), end6_(other.end6_), current6_(other.current6_), begin7_(other.begin7_), end7_(other.end7_), current7_(other.current7_), begin8_(other.begin8_), end8_(other.end8_), current8_(other.current8_)
4268 Вызывает ComputeCurrentValue()
```

<a id="sym-1822294"></a>

## testing::internal::CartesianProductGenerator8::Iterator::ComputeCurrentValue

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 4271 · function

```
void testing::internal::CartesianProductGenerator8::Iterator::ComputeCurrentValue()
```

AST · строки 4271–4275

```
4272 Если (!AtEnd())
4273   Записывает в current_value_ значение ParamType(*current1_, *current2_, *current3_, *current4_, *current5_, *current6_, *current7_, *current8_)
```

<a id="sym-1822295"></a>

## testing::internal::CartesianProductGenerator8::Iterator::AtEnd

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 4276 · function

```
bool testing::internal::CartesianProductGenerator8::Iterator::AtEnd() const
```

AST · строки 4276–4288

```
4279 Возвращает current1_ == end1_ || current2_ == end2_ || current3_ == end3_ || current4_ == end4_ || current5_ == end5_ || current6_ == end6_ || current7_ == end7_ || current8_ == end8_
```

<a id="sym-1822296"></a>

## testing::internal::CartesianProductGenerator8::Iterator::operator =

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 4291 · prototype

```
void testing::internal::CartesianProductGenerator8::Iterator::operator =(const Iterator & other)
```

Комментарий исходника

```
No implementation - assignment is unsupported.
```

<a id="sym-1822297"></a>

## testing::internal::CartesianProductGenerator8::operator =

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 4324 · prototype

```
void testing::internal::CartesianProductGenerator8::operator =(const CartesianProductGenerator8 & other)
```

Комментарий исходника

```
No implementation - assignment is unsupported.
```

<a id="sym-1822298"></a>

## testing::internal::CartesianProductGenerator9::CartesianProductGenerator9

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 4345 · function

```
testing::internal::CartesianProductGenerator9::CartesianProductGenerator9(const ParamGenerator<T1> & g1,const ParamGenerator<T2> & g2,const ParamGenerator<T3> & g3,const ParamGenerator<T4> & g4,const ParamGenerator<T5> & g5,const ParamGenerator<T6> & g6,const ParamGenerator<T7> & g7,const ParamGenerator<T8> & g8,const ParamGenerator<T9> & g9)
```

AST · строки 4345–4351

```
4350 Инициализирует — : g1_(g1), g2_(g2), g3_(g3), g4_(g4), g5_(g5), g6_(g6), g7_(g7), g8_(g8), g9_(g9)
4351 Пустое тело функции.
```

<a id="sym-1822299"></a>

## testing::internal::CartesianProductGenerator9::~CartesianProductGenerator9

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 4352 · function

```
testing::internal::CartesianProductGenerator9::~CartesianProductGenerator9()
```

AST · строки 4352–4352

```
4352 Пустое тело функции.
```

<a id="sym-1822300"></a>

## testing::internal::CartesianProductGenerator9::Begin

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 4354 · function

```
ParamIteratorInterface<ParamType> * testing::internal::CartesianProductGenerator9::Begin() const
```

AST · строки 4354–4358

```
4355 Возвращает new Iterator(this, g1_, g1_.begin(), g2_, g2_.begin(), g3_, g3_.begin(), g4_, g4_.begin(), g5_, g5_.begin(), g6_, g6_.begin(), g7_, g7_.begin(), g8_, g8_.begin(), g9_, g9_.begin())
```

<a id="sym-1822301"></a>

## testing::internal::CartesianProductGenerator9::End

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 4359 · function

```
ParamIteratorInterface<ParamType> * testing::internal::CartesianProductGenerator9::End() const
```

AST · строки 4359–4363

```
4360 Возвращает new Iterator(this, g1_, g1_.end(), g2_, g2_.end(), g3_, g3_.end(), g4_, g4_.end(), g5_, g5_.end(), g6_, g6_.end(), g7_, g7_.end(), g8_, g8_.end(), g9_, g9_.end())
```

<a id="sym-1822302"></a>

## testing::internal::CartesianProductGenerator9::Iterator::Iterator

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 4368 · function

```
testing::internal::CartesianProductGenerator9::Iterator::Iterator(const ParamGeneratorInterface<ParamType> * base,const ParamGenerator<T1> & g1,const typename ParamGenerator<T1>::iterator & current1,const ParamGenerator<T2> & g2,const typename ParamGenerator<T2>::iterator & current2,const ParamGenerator<T3> & g3,const typename ParamGenerator<T3>::iterator & current3,const ParamGenerator<T4> & g4,const typename ParamGenerator<T4>::iterator & current4,const ParamGenerator<T5> & g5,const typename ParamGenerator<T5>::iterator & current5,const ParamGenerator<T6> & g6,const typename ParamGenerator<T6>::iterator & current6,const ParamGenerator<T7> & g7,const typename ParamGenerator<T7>::iterator & current7,const ParamGenerator<T8> & g8,const typename ParamGenerator<T8>::iterator & current8,const ParamGenerator<T9> & g9,const typename ParamGenerator<T9>::iterator & current9)
```

AST · строки 4368–4398

```
4387 Инициализирует — : base_(base), begin1_(g1.begin()), end1_(g1.end()), current1_(current1), begin2_(g2.begin()), end2_(g2.end()), current2_(current2), begin3_(g3.begin()), end3_(g3.end()), current3_(current3), begin4_(g4.begin()), end4_(g4.end()), current4_(current4), begin5_(g5.begin()), end5_(g5.end()), current5_(current5), begin6_(g6.begin()), end6_(g6.end()), current6_(current6), begin7_(g7.begin()), end7_(g7.end()), current7_(current7), begin8_(g8.begin()), end8_(g8.end()), current8_(current8), begin9_(g9.begin()), end9_(g9.end()), current9_(current9)
4397 Вызывает ComputeCurrentValue()
```

<a id="sym-1822303"></a>

## testing::internal::CartesianProductGenerator9::Iterator::~Iterator

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 4399 · function

```
testing::internal::CartesianProductGenerator9::Iterator::~Iterator()
```

AST · строки 4399–4399

```
4399 Пустое тело функции.
```

<a id="sym-1822304"></a>

## testing::internal::CartesianProductGenerator9::Iterator::BaseGenerator

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 4401 · function

```
const ParamGeneratorInterface<ParamType> * testing::internal::CartesianProductGenerator9::Iterator::BaseGenerator() const
```

AST · строки 4401–4403

```
4402 Возвращает base_
```

<a id="sym-1822305"></a>

## testing::internal::CartesianProductGenerator9::Iterator::Advance

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 4406 · function

```
void testing::internal::CartesianProductGenerator9::Iterator::Advance()
```

AST · строки 4406–4442

```
4407 Вызывает assert(!AtEnd())
4408 Операция — ++current9_
4409 Если (current9_ == end9_)
4410   Записывает в current9_ значение begin9_
4411   Операция — ++current8_
4413 Если (current8_ == end8_)
4414   Записывает в current8_ значение begin8_
4415   Операция — ++current7_
4417 Если (current7_ == end7_)
4418   Записывает в current7_ значение begin7_
4419   Операция — ++current6_
4421 Если (current6_ == end6_)
4422   Записывает в current6_ значение begin6_
4423   Операция — ++current5_
4425 Если (current5_ == end5_)
4426   Записывает в current5_ значение begin5_
4427   Операция — ++current4_
4429 Если (current4_ == end4_)
4430   Записывает в current4_ значение begin4_
4431   Операция — ++current3_
4433 Если (current3_ == end3_)
4434   Записывает в current3_ значение begin3_
4435   Операция — ++current2_
4437 Если (current2_ == end2_)
4438   Записывает в current2_ значение begin2_
4439   Операция — ++current1_
4441 Вызывает ComputeCurrentValue()
```

<a id="sym-1822306"></a>

## testing::internal::CartesianProductGenerator9::Iterator::Clone

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 4443 · function

```
ParamIteratorInterface<ParamType> * testing::internal::CartesianProductGenerator9::Iterator::Clone() const
```

AST · строки 4443–4445

```
4444 Возвращает new Iterator(*this)
```

<a id="sym-1822307"></a>

## testing::internal::CartesianProductGenerator9::Iterator::Current

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 4446 · function

```
const ParamType * testing::internal::CartesianProductGenerator9::Iterator::Current() const
```

Применяет унарный оператор & к current_value_ и возвращает результат.

AST · строки 4446–4446

```
4446 Возвращает &current_value_
```

<a id="sym-1822308"></a>

## testing::internal::CartesianProductGenerator9::Iterator::Equals

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 4447 · function

```
bool testing::internal::CartesianProductGenerator9::Iterator::Equals(const ParamIteratorInterface<ParamType> & other) const
```

AST · строки 4447–4469

```
4450 Операция — GTEST_CHECK_(BaseGenerator() == other.BaseGenerator()) << "The program attempted to compare iterators " << "from different generators." << std::endl
4453 Объявляет — const Iterator* typed_other = CheckedDowncastToActualType<const Iterator>(&other);
4458 Возвращает (AtEnd() && typed_other->AtEnd()) || ( current1_ == typed_other->current1_ && current2_ == typed_other->current2_ && current3_ == typed_other->current3_ && current4_ == typed_other->current4_ && current5_ == typed_other->current5_ && current6_ == typed_other->current6_ && current7_ == typed_other->current7_ && current8_ == typed_other->current8_ && current9_ == typed_other->current9_)
```

<a id="sym-1822309"></a>

## testing::internal::CartesianProductGenerator9::Iterator::Iterator

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 4472 · function

```
testing::internal::CartesianProductGenerator9::Iterator::Iterator(const Iterator & other)
```

AST · строки 4472–4502

```
4473 Инициализирует — : base_(other.base_), begin1_(other.begin1_), end1_(other.end1_), current1_(other.current1_), begin2_(other.begin2_), end2_(other.end2_), current2_(other.current2_), begin3_(other.begin3_), end3_(other.end3_), current3_(other.current3_), begin4_(other.begin4_), end4_(other.end4_), current4_(other.current4_), begin5_(other.begin5_), end5_(other.end5_), current5_(other.current5_), begin6_(other.begin6_), end6_(other.end6_), current6_(other.current6_), begin7_(other.begin7_), end7_(other.end7_), current7_(other.current7_), begin8_(other.begin8_), end8_(other.end8_), current8_(other.current8_), begin9_(other.begin9_), end9_(other.end9_), current9_(other.current9_)
4501 Вызывает ComputeCurrentValue()
```

<a id="sym-1822310"></a>

## testing::internal::CartesianProductGenerator9::Iterator::ComputeCurrentValue

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 4504 · function

```
void testing::internal::CartesianProductGenerator9::Iterator::ComputeCurrentValue()
```

AST · строки 4504–4509

```
4505 Если (!AtEnd())
4506   Записывает в current_value_ значение ParamType(*current1_, *current2_, *current3_, *current4_, *current5_, *current6_, *current7_, *current8_, *current9_)
```

<a id="sym-1822311"></a>

## testing::internal::CartesianProductGenerator9::Iterator::AtEnd

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 4510 · function

```
bool testing::internal::CartesianProductGenerator9::Iterator::AtEnd() const
```

AST · строки 4510–4523

```
4513 Возвращает current1_ == end1_ || current2_ == end2_ || current3_ == end3_ || current4_ == end4_ || current5_ == end5_ || current6_ == end6_ || current7_ == end7_ || current8_ == end8_ || current9_ == end9_
```

<a id="sym-1822312"></a>

## testing::internal::CartesianProductGenerator9::Iterator::operator =

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 4526 · prototype

```
void testing::internal::CartesianProductGenerator9::Iterator::operator =(const Iterator & other)
```

Комментарий исходника

```
No implementation - assignment is unsupported.
```

<a id="sym-1822313"></a>

## testing::internal::CartesianProductGenerator9::operator =

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 4562 · prototype

```
void testing::internal::CartesianProductGenerator9::operator =(const CartesianProductGenerator9 & other)
```

Комментарий исходника

```
No implementation - assignment is unsupported.
```

<a id="sym-1822314"></a>

## testing::internal::CartesianProductGenerator10::CartesianProductGenerator10

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 4584 · function

```
testing::internal::CartesianProductGenerator10::CartesianProductGenerator10(const ParamGenerator<T1> & g1,const ParamGenerator<T2> & g2,const ParamGenerator<T3> & g3,const ParamGenerator<T4> & g4,const ParamGenerator<T5> & g5,const ParamGenerator<T6> & g6,const ParamGenerator<T7> & g7,const ParamGenerator<T8> & g8,const ParamGenerator<T9> & g9,const ParamGenerator<T10> & g10)
```

AST · строки 4584–4591

```
4590 Инициализирует — : g1_(g1), g2_(g2), g3_(g3), g4_(g4), g5_(g5), g6_(g6), g7_(g7), g8_(g8), g9_(g9), g10_(g10)
4591 Пустое тело функции.
```

<a id="sym-1822315"></a>

## testing::internal::CartesianProductGenerator10::~CartesianProductGenerator10

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 4592 · function

```
testing::internal::CartesianProductGenerator10::~CartesianProductGenerator10()
```

AST · строки 4592–4592

```
4592 Пустое тело функции.
```

<a id="sym-1822316"></a>

## testing::internal::CartesianProductGenerator10::Begin

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 4594 · function

```
ParamIteratorInterface<ParamType> * testing::internal::CartesianProductGenerator10::Begin() const
```

AST · строки 4594–4598

```
4595 Возвращает new Iterator(this, g1_, g1_.begin(), g2_, g2_.begin(), g3_, g3_.begin(), g4_, g4_.begin(), g5_, g5_.begin(), g6_, g6_.begin(), g7_, g7_.begin(), g8_, g8_.begin(), g9_, g9_.begin(), g10_, g10_.begin())
```

<a id="sym-1822317"></a>

## testing::internal::CartesianProductGenerator10::End

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 4599 · function

```
ParamIteratorInterface<ParamType> * testing::internal::CartesianProductGenerator10::End() const
```

AST · строки 4599–4603

```
4600 Возвращает new Iterator(this, g1_, g1_.end(), g2_, g2_.end(), g3_, g3_.end(), g4_, g4_.end(), g5_, g5_.end(), g6_, g6_.end(), g7_, g7_.end(), g8_, g8_.end(), g9_, g9_.end(), g10_, g10_.end())
```

<a id="sym-1822318"></a>

## testing::internal::CartesianProductGenerator10::Iterator::Iterator

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 4608 · function

```
testing::internal::CartesianProductGenerator10::Iterator::Iterator(const ParamGeneratorInterface<ParamType> * base,const ParamGenerator<T1> & g1,const typename ParamGenerator<T1>::iterator & current1,const ParamGenerator<T2> & g2,const typename ParamGenerator<T2>::iterator & current2,const ParamGenerator<T3> & g3,const typename ParamGenerator<T3>::iterator & current3,const ParamGenerator<T4> & g4,const typename ParamGenerator<T4>::iterator & current4,const ParamGenerator<T5> & g5,const typename ParamGenerator<T5>::iterator & current5,const ParamGenerator<T6> & g6,const typename ParamGenerator<T6>::iterator & current6,const ParamGenerator<T7> & g7,const typename ParamGenerator<T7>::iterator & current7,const ParamGenerator<T8> & g8,const typename ParamGenerator<T8>::iterator & current8,const ParamGenerator<T9> & g9,const typename ParamGenerator<T9>::iterator & current9,const ParamGenerator<T10> & g10,const typename ParamGenerator<T10>::iterator & current10)
```

AST · строки 4608–4641

```
4629 Инициализирует — : base_(base), begin1_(g1.begin()), end1_(g1.end()), current1_(current1), begin2_(g2.begin()), end2_(g2.end()), current2_(current2), begin3_(g3.begin()), end3_(g3.end()), current3_(current3), begin4_(g4.begin()), end4_(g4.end()), current4_(current4), begin5_(g5.begin()), end5_(g5.end()), current5_(current5), begin6_(g6.begin()), end6_(g6.end()), current6_(current6), begin7_(g7.begin()), end7_(g7.end()), current7_(current7), begin8_(g8.begin()), end8_(g8.end()), current8_(current8), begin9_(g9.begin()), end9_(g9.end()), current9_(current9), begin10_(g10.begin()), end10_(g10.end()), current10_(current10)
4640 Вызывает ComputeCurrentValue()
```

<a id="sym-1822319"></a>

## testing::internal::CartesianProductGenerator10::Iterator::~Iterator

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 4642 · function

```
testing::internal::CartesianProductGenerator10::Iterator::~Iterator()
```

AST · строки 4642–4642

```
4642 Пустое тело функции.
```

<a id="sym-1822320"></a>

## testing::internal::CartesianProductGenerator10::Iterator::BaseGenerator

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 4644 · function

```
const ParamGeneratorInterface<ParamType> * testing::internal::CartesianProductGenerator10::Iterator::BaseGenerator() const
```

AST · строки 4644–4646

```
4645 Возвращает base_
```

<a id="sym-1822321"></a>

## testing::internal::CartesianProductGenerator10::Iterator::Advance

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 4649 · function

```
void testing::internal::CartesianProductGenerator10::Iterator::Advance()
```

AST · строки 4649–4689

```
4650 Вызывает assert(!AtEnd())
4651 Операция — ++current10_
4652 Если (current10_ == end10_)
4653   Записывает в current10_ значение begin10_
4654   Операция — ++current9_
4656 Если (current9_ == end9_)
4657   Записывает в current9_ значение begin9_
4658   Операция — ++current8_
4660 Если (current8_ == end8_)
4661   Записывает в current8_ значение begin8_
4662   Операция — ++current7_
4664 Если (current7_ == end7_)
4665   Записывает в current7_ значение begin7_
4666   Операция — ++current6_
4668 Если (current6_ == end6_)
4669   Записывает в current6_ значение begin6_
4670   Операция — ++current5_
4672 Если (current5_ == end5_)
4673   Записывает в current5_ значение begin5_
4674   Операция — ++current4_
4676 Если (current4_ == end4_)
4677   Записывает в current4_ значение begin4_
4678   Операция — ++current3_
4680 Если (current3_ == end3_)
4681   Записывает в current3_ значение begin3_
4682   Операция — ++current2_
4684 Если (current2_ == end2_)
4685   Записывает в current2_ значение begin2_
4686   Операция — ++current1_
4688 Вызывает ComputeCurrentValue()
```

<a id="sym-1822322"></a>

## testing::internal::CartesianProductGenerator10::Iterator::Clone

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 4690 · function

```
ParamIteratorInterface<ParamType> * testing::internal::CartesianProductGenerator10::Iterator::Clone() const
```

AST · строки 4690–4692

```
4691 Возвращает new Iterator(*this)
```

<a id="sym-1822323"></a>

## testing::internal::CartesianProductGenerator10::Iterator::Current

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 4693 · function

```
const ParamType * testing::internal::CartesianProductGenerator10::Iterator::Current() const
```

Применяет унарный оператор & к current_value_ и возвращает результат.

AST · строки 4693–4693

```
4693 Возвращает &current_value_
```

<a id="sym-1822324"></a>

## testing::internal::CartesianProductGenerator10::Iterator::Equals

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 4694 · function

```
bool testing::internal::CartesianProductGenerator10::Iterator::Equals(const ParamIteratorInterface<ParamType> & other) const
```

AST · строки 4694–4717

```
4697 Операция — GTEST_CHECK_(BaseGenerator() == other.BaseGenerator()) << "The program attempted to compare iterators " << "from different generators." << std::endl
4700 Объявляет — const Iterator* typed_other = CheckedDowncastToActualType<const Iterator>(&other);
4705 Возвращает (AtEnd() && typed_other->AtEnd()) || ( current1_ == typed_other->current1_ && current2_ == typed_other->current2_ && current3_ == typed_other->current3_ && current4_ == typed_other->current4_ && current5_ == typed_other->current5_ && current6_ == typed_other->current6_ && current7_ == typed_other->current7_ && current8_ == typed_other->current8_ && current9_ == typed_other->current9_ && current10_ == typed_other->current10_)
```

<a id="sym-1822325"></a>

## testing::internal::CartesianProductGenerator10::Iterator::Iterator

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 4720 · function

```
testing::internal::CartesianProductGenerator10::Iterator::Iterator(const Iterator & other)
```

AST · строки 4720–4753

```
4721 Инициализирует — : base_(other.base_), begin1_(other.begin1_), end1_(other.end1_), current1_(other.current1_), begin2_(other.begin2_), end2_(other.end2_), current2_(other.current2_), begin3_(other.begin3_), end3_(other.end3_), current3_(other.current3_), begin4_(other.begin4_), end4_(other.end4_), current4_(other.current4_), begin5_(other.begin5_), end5_(other.end5_), current5_(other.current5_), begin6_(other.begin6_), end6_(other.end6_), current6_(other.current6_), begin7_(other.begin7_), end7_(other.end7_), current7_(other.current7_), begin8_(other.begin8_), end8_(other.end8_), current8_(other.current8_), begin9_(other.begin9_), end9_(other.end9_), current9_(other.current9_), begin10_(other.begin10_), end10_(other.end10_), current10_(other.current10_)
4752 Вызывает ComputeCurrentValue()
```

<a id="sym-1822326"></a>

## testing::internal::CartesianProductGenerator10::Iterator::ComputeCurrentValue

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 4755 · function

```
void testing::internal::CartesianProductGenerator10::Iterator::ComputeCurrentValue()
```

AST · строки 4755–4760

```
4756 Если (!AtEnd())
4757   Записывает в current_value_ значение ParamType(*current1_, *current2_, *current3_, *current4_, *current5_, *current6_, *current7_, *current8_, *current9_, *current10_)
```

<a id="sym-1822327"></a>

## testing::internal::CartesianProductGenerator10::Iterator::AtEnd

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 4761 · function

```
bool testing::internal::CartesianProductGenerator10::Iterator::AtEnd() const
```

AST · строки 4761–4775

```
4764 Возвращает current1_ == end1_ || current2_ == end2_ || current3_ == end3_ || current4_ == end4_ || current5_ == end5_ || current6_ == end6_ || current7_ == end7_ || current8_ == end8_ || current9_ == end9_ || current10_ == end10_
```

<a id="sym-1822328"></a>

## testing::internal::CartesianProductGenerator10::Iterator::operator =

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 4778 · prototype

```
void testing::internal::CartesianProductGenerator10::Iterator::operator =(const Iterator & other)
```

Комментарий исходника

```
No implementation - assignment is unsupported.
```

<a id="sym-1822329"></a>

## testing::internal::CartesianProductGenerator10::operator =

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 4817 · prototype

```
void testing::internal::CartesianProductGenerator10::operator =(const CartesianProductGenerator10 & other)
```

Комментарий исходника

```
No implementation - assignment is unsupported.
```

<a id="sym-1822330"></a>

## testing::internal::CartesianProductHolder2::CartesianProductHolder2

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 4841 · function

```
testing::internal::CartesianProductHolder2::CartesianProductHolder2(const Generator1 & g1,const Generator2 & g2)
```

AST · строки 4841–4842

```
4842 Инициализирует — : g1_(g1), g2_(g2)
4842 Пустое тело функции.
```

<a id="sym-1822331"></a>

## testing::internal::CartesianProductHolder2::operator ParamGenerator<::testing::tuple<T1,T2>>

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 4844 · function

```
testing::internal::CartesianProductHolder2::operator ParamGenerator<::testing::tuple<T1,T2>>() const
```

Границы Ctags · строки 4844–4849

```
4845 Возвращает ParamGenerator< ::testing::tuple<T1, T2> >( new CartesianProductGenerator2<T1, T2>( static_cast<ParamGenerator<T1> >(g1_), static_cast<ParamGenerator<T2> >(g2_)))
```

<a id="sym-1822332"></a>

## testing::internal::CartesianProductHolder2::operator =

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 4853 · prototype

```
void testing::internal::CartesianProductHolder2::operator =(const CartesianProductHolder2 & other)
```

Комментарий исходника

```
No implementation - assignment is unsupported.
```

<a id="sym-1822333"></a>

## testing::internal::CartesianProductHolder3::CartesianProductHolder3

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 4862 · function

```
testing::internal::CartesianProductHolder3::CartesianProductHolder3(const Generator1 & g1,const Generator2 & g2,const Generator3 & g3)
```

AST · строки 4862–4864

```
4864 Инициализирует — : g1_(g1), g2_(g2), g3_(g3)
4864 Пустое тело функции.
```

<a id="sym-1822334"></a>

## testing::internal::CartesianProductHolder3::operator ParamGenerator<::testing::tuple<T1,T2,T3>>

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 4866 · function

```
testing::internal::CartesianProductHolder3::operator ParamGenerator<::testing::tuple<T1,T2,T3>>() const
```

Границы Ctags · строки 4866–4872

```
4867 Возвращает ParamGenerator< ::testing::tuple<T1, T2, T3> >( new CartesianProductGenerator3<T1, T2, T3>( static_cast<ParamGenerator<T1> >(g1_), static_cast<ParamGenerator<T2> >(g2_), static_cast<ParamGenerator<T3> >(g3_)))
```

<a id="sym-1822335"></a>

## testing::internal::CartesianProductHolder3::operator =

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 4876 · prototype

```
void testing::internal::CartesianProductHolder3::operator =(const CartesianProductHolder3 & other)
```

Комментарий исходника

```
No implementation - assignment is unsupported.
```

<a id="sym-1822336"></a>

## testing::internal::CartesianProductHolder4::CartesianProductHolder4

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 4887 · function

```
testing::internal::CartesianProductHolder4::CartesianProductHolder4(const Generator1 & g1,const Generator2 & g2,const Generator3 & g3,const Generator4 & g4)
```

AST · строки 4887–4889

```
4889 Инициализирует — : g1_(g1), g2_(g2), g3_(g3), g4_(g4)
4889 Пустое тело функции.
```

<a id="sym-1822337"></a>

## testing::internal::CartesianProductHolder4::operator ParamGenerator<::testing::tuple<T1,T2,T3,T4>>

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 4891 · function

```
testing::internal::CartesianProductHolder4::operator ParamGenerator<::testing::tuple<T1,T2,T3,T4>>() const
```

Границы Ctags · строки 4891–4898

```
4892 Возвращает ParamGenerator< ::testing::tuple<T1, T2, T3, T4> >( new CartesianProductGenerator4<T1, T2, T3, T4>( static_cast<ParamGenerator<T1> >(g1_), static_cast<ParamGenerator<T2> >(g2_), static_cast<ParamGenerator<T3> >(g3_), static_cast<ParamGenerator<T4> >(g4_)))
```

<a id="sym-1822338"></a>

## testing::internal::CartesianProductHolder4::operator =

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 4902 · prototype

```
void testing::internal::CartesianProductHolder4::operator =(const CartesianProductHolder4 & other)
```

Комментарий исходника

```
No implementation - assignment is unsupported.
```

<a id="sym-1822339"></a>

## testing::internal::CartesianProductHolder5::CartesianProductHolder5

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 4914 · function

```
testing::internal::CartesianProductHolder5::CartesianProductHolder5(const Generator1 & g1,const Generator2 & g2,const Generator3 & g3,const Generator4 & g4,const Generator5 & g5)
```

AST · строки 4914–4916

```
4916 Инициализирует — : g1_(g1), g2_(g2), g3_(g3), g4_(g4), g5_(g5)
4916 Пустое тело функции.
```

<a id="sym-1822340"></a>

## testing::internal::CartesianProductHolder5::operator ParamGenerator<::testing::tuple<T1,T2,T3,T4,T5>>

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 4918 · function

```
testing::internal::CartesianProductHolder5::operator ParamGenerator<::testing::tuple<T1,T2,T3,T4,T5>>() const
```

Границы Ctags · строки 4918–4926

```
4919 Возвращает ParamGenerator< ::testing::tuple<T1, T2, T3, T4, T5> >( new CartesianProductGenerator5<T1, T2, T3, T4, T5>( static_cast<ParamGenerator<T1> >(g1_), static_cast<ParamGenerator<T2> >(g2_), static_cast<ParamGenerator<T3> >(g3_), static_cast<ParamGenerator<T4> >(g4_), static_cast<ParamGenerator<T5> >(g5_)))
```

<a id="sym-1822341"></a>

## testing::internal::CartesianProductHolder5::operator =

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 4930 · prototype

```
void testing::internal::CartesianProductHolder5::operator =(const CartesianProductHolder5 & other)
```

Комментарий исходника

```
No implementation - assignment is unsupported.
```

<a id="sym-1822342"></a>

## testing::internal::CartesianProductHolder6::CartesianProductHolder6

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 4943 · function

```
testing::internal::CartesianProductHolder6::CartesianProductHolder6(const Generator1 & g1,const Generator2 & g2,const Generator3 & g3,const Generator4 & g4,const Generator5 & g5,const Generator6 & g6)
```

AST · строки 4943–4946

```
4946 Инициализирует — : g1_(g1), g2_(g2), g3_(g3), g4_(g4), g5_(g5), g6_(g6)
4946 Пустое тело функции.
```

<a id="sym-1822343"></a>

## testing::internal::CartesianProductHolder6::operator ParamGenerator<::testing::tuple<T1,T2,T3,T4,T5,T6>>

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 4949 · function

```
testing::internal::CartesianProductHolder6::operator ParamGenerator<::testing::tuple<T1,T2,T3,T4,T5,T6>>() const
```

Границы Ctags · строки 4949–4958

```
4950 Возвращает ParamGenerator< ::testing::tuple<T1, T2, T3, T4, T5, T6> >( new CartesianProductGenerator6<T1, T2, T3, T4, T5, T6>( static_cast<ParamGenerator<T1> >(g1_), static_cast<ParamGenerator<T2> >(g2_), static_cast<ParamGenerator<T3> >(g3_), static_cast<ParamGenerator<T4> >(g4_), static_cast<ParamGenerator<T5> >(g5_), static_cast<ParamGenerator<T6> >(g6_)))
```

<a id="sym-1822344"></a>

## testing::internal::CartesianProductHolder6::operator =

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 4962 · prototype

```
void testing::internal::CartesianProductHolder6::operator =(const CartesianProductHolder6 & other)
```

Комментарий исходника

```
No implementation - assignment is unsupported.
```

<a id="sym-1822345"></a>

## testing::internal::CartesianProductHolder7::CartesianProductHolder7

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 4976 · function

```
testing::internal::CartesianProductHolder7::CartesianProductHolder7(const Generator1 & g1,const Generator2 & g2,const Generator3 & g3,const Generator4 & g4,const Generator5 & g5,const Generator6 & g6,const Generator7 & g7)
```

AST · строки 4976–4979

```
4979 Инициализирует — : g1_(g1), g2_(g2), g3_(g3), g4_(g4), g5_(g5), g6_(g6), g7_(g7)
4979 Пустое тело функции.
```

<a id="sym-1822346"></a>

## testing::internal::CartesianProductHolder7::operator ParamGenerator<::testing::tuple<T1,T2,T3,T4,T5,T6,T7>>

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 4982 · function

```
testing::internal::CartesianProductHolder7::operator ParamGenerator<::testing::tuple<T1,T2,T3,T4,T5,T6,T7>>() const
```

Границы Ctags · строки 4982–4993

```
4984 Возвращает ParamGenerator< ::testing::tuple<T1, T2, T3, T4, T5, T6, T7> >( new CartesianProductGenerator7<T1, T2, T3, T4, T5, T6, T7>( static_cast<ParamGenerator<T1> >(g1_), static_cast<ParamGenerator<T2> >(g2_), static_cast<ParamGenerator<T3> >(g3_), static_cast<ParamGenerator<T4> >(g4_), static_cast<ParamGenerator<T5> >(g5_), static_cast<ParamGenerator<T6> >(g6_), static_cast<ParamGenerator<T7> >(g7_)))
```

<a id="sym-1822347"></a>

## testing::internal::CartesianProductHolder7::operator =

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 4997 · prototype

```
void testing::internal::CartesianProductHolder7::operator =(const CartesianProductHolder7 & other)
```

Комментарий исходника

```
No implementation - assignment is unsupported.
```

<a id="sym-1822348"></a>

## testing::internal::CartesianProductHolder8::CartesianProductHolder8

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 5013 · function

```
testing::internal::CartesianProductHolder8::CartesianProductHolder8(const Generator1 & g1,const Generator2 & g2,const Generator3 & g3,const Generator4 & g4,const Generator5 & g5,const Generator6 & g6,const Generator7 & g7,const Generator8 & g8)
```

AST · строки 5013–5017

```
5016 Инициализирует — : g1_(g1), g2_(g2), g3_(g3), g4_(g4), g5_(g5), g6_(g6), g7_(g7), g8_(g8)
5017 Пустое тело функции.
```

<a id="sym-1822349"></a>

## testing::internal::CartesianProductHolder8::operator ParamGenerator<::testing::tuple<T1,T2,T3,T4,T5,T6,T7,T8>>

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 5020 · function

```
testing::internal::CartesianProductHolder8::operator ParamGenerator<::testing::tuple<T1,T2,T3,T4,T5,T6,T7,T8>>() const
```

Границы Ctags · строки 5020–5032

```
5022 Возвращает ParamGenerator< ::testing::tuple<T1, T2, T3, T4, T5, T6, T7, T8> >( new CartesianProductGenerator8<T1, T2, T3, T4, T5, T6, T7, T8>( static_cast<ParamGenerator<T1> >(g1_), static_cast<ParamGenerator<T2> >(g2_), static_cast<ParamGenerator<T3> >(g3_), static_cast<ParamGenerator<T4> >(g4_), static_cast<ParamGenerator<T5> >(g5_), static_cast<ParamGenerator<T6> >(g6_), static_cast<ParamGenerator<T7> >(g7_), static_cast<ParamGenerator<T8> >(g8_)))
```

<a id="sym-1822350"></a>

## testing::internal::CartesianProductHolder8::operator =

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 5036 · prototype

```
void testing::internal::CartesianProductHolder8::operator =(const CartesianProductHolder8 & other)
```

Комментарий исходника

```
No implementation - assignment is unsupported.
```

<a id="sym-1822351"></a>

## testing::internal::CartesianProductHolder9::CartesianProductHolder9

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 5053 · function

```
testing::internal::CartesianProductHolder9::CartesianProductHolder9(const Generator1 & g1,const Generator2 & g2,const Generator3 & g3,const Generator4 & g4,const Generator5 & g5,const Generator6 & g6,const Generator7 & g7,const Generator8 & g8,const Generator9 & g9)
```

AST · строки 5053–5058

```
5057 Инициализирует — : g1_(g1), g2_(g2), g3_(g3), g4_(g4), g5_(g5), g6_(g6), g7_(g7), g8_(g8), g9_(g9)
5058 Пустое тело функции.
```

<a id="sym-1822352"></a>

## testing::internal::CartesianProductHolder9::operator ParamGenerator<::testing::tuple<T1,T2,T3,T4,T5,T6,T7,T8,T9>>

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 5061 · function

```
testing::internal::CartesianProductHolder9::operator ParamGenerator<::testing::tuple<T1,T2,T3,T4,T5,T6,T7,T8,T9>>() const
```

Границы Ctags · строки 5061–5075

```
5063 Возвращает ParamGenerator< ::testing::tuple<T1, T2, T3, T4, T5, T6, T7, T8, T9> >( new CartesianProductGenerator9<T1, T2, T3, T4, T5, T6, T7, T8, T9>( static_cast<ParamGenerator<T1> >(g1_), static_cast<ParamGenerator<T2> >(g2_), static_cast<ParamGenerator<T3> >(g3_), static_cast<ParamGenerator<T4> >(g4_), static_cast<ParamGenerator<T5> >(g5_), static_cast<ParamGenerator<T6> >(g6_), static_cast<ParamGenerator<T7> >(g7_), static_cast<ParamGenerator<T8> >(g8_), static_cast<ParamGenerator<T9> >(g9_)))
```

<a id="sym-1822353"></a>

## testing::internal::CartesianProductHolder9::operator =

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 5079 · prototype

```
void testing::internal::CartesianProductHolder9::operator =(const CartesianProductHolder9 & other)
```

Комментарий исходника

```
No implementation - assignment is unsupported.
```

<a id="sym-1822354"></a>

## testing::internal::CartesianProductHolder10::CartesianProductHolder10

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 5097 · function

```
testing::internal::CartesianProductHolder10::CartesianProductHolder10(const Generator1 & g1,const Generator2 & g2,const Generator3 & g3,const Generator4 & g4,const Generator5 & g5,const Generator6 & g6,const Generator7 & g7,const Generator8 & g8,const Generator9 & g9,const Generator10 & g10)
```

AST · строки 5097–5102

```
5101 Инициализирует — : g1_(g1), g2_(g2), g3_(g3), g4_(g4), g5_(g5), g6_(g6), g7_(g7), g8_(g8), g9_(g9), g10_(g10)
5102 Пустое тело функции.
```

<a id="sym-1822355"></a>

## testing::internal::CartesianProductHolder10::operator ParamGenerator<::testing::tuple<T1,T2,T3,T4,T5,T6,T7,T8,T9,T10>>

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 5105 · function

```
testing::internal::CartesianProductHolder10::operator ParamGenerator<::testing::tuple<T1,T2,T3,T4,T5,T6,T7,T8,T9,T10>>() const
```

Границы Ctags · строки 5105–5121

```
5107 Возвращает ParamGenerator< ::testing::tuple<T1, T2, T3, T4, T5, T6, T7, T8, T9, T10> >( new CartesianProductGenerator10<T1, T2, T3, T4, T5, T6, T7, T8, T9, T10>( static_cast<ParamGenerator<T1> >(g1_), static_cast<ParamGenerator<T2> >(g2_), static_cast<ParamGenerator<T3> >(g3_), static_cast<ParamGenerator<T4> >(g4_), static_cast<ParamGenerator<T5> >(g5_), static_cast<ParamGenerator<T6> >(g6_), static_cast<ParamGenerator<T7> >(g7_), static_cast<ParamGenerator<T8> >(g8_), static_cast<ParamGenerator<T9> >(g9_), static_cast<ParamGenerator<T10> >(g10_)))
```

<a id="sym-1822356"></a>

## testing::internal::CartesianProductHolder10::operator =

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util-generated.h, строка 5125 · prototype

```
void testing::internal::CartesianProductHolder10::operator =(const CartesianProductHolder10 & other)
```

Комментарий исходника

```
No implementation - assignment is unsupported.
```

<a id="sym-1822357"></a>

## testing::TestParamInfo::TestParamInfo

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util.h, строка 57 · function

```
testing::TestParamInfo::TestParamInfo(const ParamType & a_param,size_t an_index)
```

AST · строки 57–59

```
57 Инициализирует — : param(a_param), index(an_index)
59 Пустое тело функции.
```

<a id="sym-1822358"></a>

## testing::PrintToStringParamName::operator ()

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util.h, строка 68 · function

```
std::string testing::PrintToStringParamName::operator ()(const TestParamInfo<ParamType> & info) const
```

Возвращает результат PrintToString с аргументами info.param. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–70

```
69 Возвращает PrintToString(info.param)
```

<a id="sym-1822359"></a>

## testing::internal::ReportInvalidTestSuiteType

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util.h, строка 82 · prototype

```
GTEST_API_ void testing::internal::ReportInvalidTestSuiteType(const char * test_suite_name,CodeLocation code_location)
```

Комментарий исходника

```
Outputs a message explaining invalid registration of different
fixture class for the same test suite. This may happen when
TEST_P macro is used to define two tests with the same name
but in different namespaces.
```

<a id="sym-1822360"></a>

## testing::internal::ParamIteratorInterface::~ParamIteratorInterface

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util.h, строка 93 · function

```
testing::internal::ParamIteratorInterface::~ParamIteratorInterface()
```

AST · строки 93–93

```
93 Пустое тело функции.
```

<a id="sym-1822361"></a>

## testing::internal::ParamIteratorInterface::BaseGenerator

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util.h, строка 97 · prototype

```
const ParamGeneratorInterface<T> * testing::internal::ParamIteratorInterface::BaseGenerator() const
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1822362"></a>

## testing::internal::ParamIteratorInterface::Advance

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util.h, строка 102 · prototype

```
void testing::internal::ParamIteratorInterface::Advance()
```

Явное объявление · строки 102–102

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1822363"></a>

## testing::internal::ParamIteratorInterface::Clone

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util.h, строка 105 · prototype

```
ParamIteratorInterface * testing::internal::ParamIteratorInterface::Clone() const
```

Явное объявление · строки 105–105

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1822364"></a>

## testing::internal::ParamIteratorInterface::Current

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util.h, строка 110 · prototype

```
const T * testing::internal::ParamIteratorInterface::Current() const
```

Явное объявление · строки 110–110

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1822365"></a>

## testing::internal::ParamIteratorInterface::Equals

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util.h, строка 114 · prototype

```
bool testing::internal::ParamIteratorInterface::Equals(const ParamIteratorInterface & other) const
```

Явное объявление · строки 114–114

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1822366"></a>

## testing::internal::ParamIterator::ParamIterator

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util.h, строка 128 · function

```
testing::internal::ParamIterator::ParamIterator(const ParamIterator & other)
```

AST · строки 128–128

```
128 Инициализирует — : impl_(other.impl_->Clone())
128 Пустое тело функции.
```

<a id="sym-1822367"></a>

## testing::internal::ParamIterator::operator =

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util.h, строка 129 · function

```
ParamIterator & testing::internal::ParamIterator::operator =(const ParamIterator & other)
```

Границы Ctags · строки 129–133

```
130 Если (this != &other)
131   Вызывает impl_.reset(other.impl_->Clone())
132 Возвращает *this
```

<a id="sym-1822368"></a>

## testing::internal::ParamIterator::operator *

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util.h, строка 135 · function

```
const T & testing::internal::ParamIterator::operator *() const
```

Границы Ctags · строки 135–135

```
135 Возвращает *impl_->Current()
```

<a id="sym-1822369"></a>

## testing::internal::ParamIterator::operator ->

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util.h, строка 136 · function

```
const T * testing::internal::ParamIterator::operator ->() const
```

Возвращает результат impl_->Current без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 136–136

```
136 Возвращает impl_->Current()
```

<a id="sym-1822370"></a>

## testing::internal::ParamIterator::operator ++

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util.h, строка 138 · function

```
ParamIterator & testing::internal::ParamIterator::operator ++()
```

Границы Ctags · строки 138–141

```
139 Вызывает impl_->Advance()
140 Возвращает *this
```

<a id="sym-1822371"></a>

## testing::internal::ParamIterator::operator ++

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util.h, строка 143 · function

```
ParamIterator testing::internal::ParamIterator::operator ++(int)
```

AST · строки 143–147

```
144 Объявляет — ParamIteratorInterface<T>* clone = impl_->Clone();
145 Вызывает impl_->Advance()
146 Возвращает ParamIterator(clone)
```

<a id="sym-1822372"></a>

## testing::internal::ParamIterator::operator ==

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util.h, строка 148 · function

```
bool testing::internal::ParamIterator::operator ==(const ParamIterator & other) const
```

AST · строки 148–150

```
149 Возвращает impl_.get() == other.impl_.get() || impl_->Equals(*other.impl_)
```

<a id="sym-1822373"></a>

## testing::internal::ParamIterator::operator !=

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util.h, строка 151 · function

```
bool testing::internal::ParamIterator::operator !=(const ParamIterator & other) const
```

AST · строки 151–153

```
152 Возвращает !(*this == other)
```

<a id="sym-1822374"></a>

## testing::internal::ParamIterator::ParamIterator

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util.h, строка 157 · function

```
testing::internal::ParamIterator::ParamIterator(ParamIteratorInterface<T> * impl)
```

AST · строки 157–157

```
157 Инициализирует — : impl_(impl)
157 Пустое тело функции.
```

<a id="sym-1822375"></a>

## testing::internal::ParamGeneratorInterface::~ParamGeneratorInterface

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util.h, строка 168 · function

```
testing::internal::ParamGeneratorInterface::~ParamGeneratorInterface()
```

AST · строки 168–168

```
168 Пустое тело функции.
```

<a id="sym-1822376"></a>

## testing::internal::ParamGeneratorInterface::Begin

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util.h, строка 171 · prototype

```
ParamIteratorInterface<T> * testing::internal::ParamGeneratorInterface::Begin() const
```

Явное объявление · строки 171–171

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1822377"></a>

## testing::internal::ParamGeneratorInterface::End

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util.h, строка 172 · prototype

```
ParamIteratorInterface<T> * testing::internal::ParamGeneratorInterface::End() const
```

Явное объявление · строки 172–172

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1822378"></a>

## testing::internal::ParamGenerator::ParamGenerator

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util.h, строка 185 · function

```
testing::internal::ParamGenerator::ParamGenerator(ParamGeneratorInterface<T> * impl)
```

AST · строки 185–185

```
185 Инициализирует — : impl_(impl)
185 Пустое тело функции.
```

<a id="sym-1822379"></a>

## testing::internal::ParamGenerator::ParamGenerator

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util.h, строка 186 · function

```
testing::internal::ParamGenerator::ParamGenerator(const ParamGenerator & other)
```

AST · строки 186–186

```
186 Инициализирует — : impl_(other.impl_)
186 Пустое тело функции.
```

<a id="sym-1822380"></a>

## testing::internal::ParamGenerator::operator =

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util.h, строка 188 · function

```
ParamGenerator & testing::internal::ParamGenerator::operator =(const ParamGenerator & other)
```

Границы Ctags · строки 188–191

```
189 Записывает в impl_ значение other.impl_
190 Возвращает *this
```

<a id="sym-1822381"></a>

## testing::internal::ParamGenerator::begin

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util.h, строка 193 · function

```
iterator testing::internal::ParamGenerator::begin() const
```

AST · строки 193–193

```
193 Возвращает iterator(impl_->Begin())
```

<a id="sym-1822382"></a>

## testing::internal::ParamGenerator::end

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util.h, строка 194 · function

```
iterator testing::internal::ParamGenerator::end() const
```

AST · строки 194–194

```
194 Возвращает iterator(impl_->End())
```

<a id="sym-1822383"></a>

## testing::internal::RangeGenerator::RangeGenerator

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util.h, строка 207 · function

```
testing::internal::RangeGenerator::RangeGenerator(T begin,T end,IncrementT step)
```

AST · строки 207–209

```
208 Инициализирует — : begin_(begin), end_(end), step_(step), end_index_(CalculateEndIndex(begin, end, step))
209 Пустое тело функции.
```

<a id="sym-1822384"></a>

## testing::internal::RangeGenerator::~RangeGenerator

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util.h, строка 210 · function

```
testing::internal::RangeGenerator::~RangeGenerator()
```

AST · строки 210–210

```
210 Пустое тело функции.
```

<a id="sym-1822385"></a>

## testing::internal::RangeGenerator::Begin

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util.h, строка 212 · function

```
ParamIteratorInterface<T> * testing::internal::RangeGenerator::Begin() const
```

AST · строки 212–214

```
213 Возвращает new Iterator(this, begin_, 0, step_)
```

<a id="sym-1822386"></a>

## testing::internal::RangeGenerator::End

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util.h, строка 215 · function

```
ParamIteratorInterface<T> * testing::internal::RangeGenerator::End() const
```

AST · строки 215–217

```
216 Возвращает new Iterator(this, end_, end_index_, step_)
```

<a id="sym-1822387"></a>

## testing::internal::RangeGenerator::Iterator::Iterator

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util.h, строка 222 · function

```
testing::internal::RangeGenerator::Iterator::Iterator(const ParamGeneratorInterface<T> * base,T value,int index,IncrementT step)
```

AST · строки 222–224

```
224 Инициализирует — : base_(base), value_(value), index_(index), step_(step)
224 Пустое тело функции.
```

<a id="sym-1822388"></a>

## testing::internal::RangeGenerator::Iterator::~Iterator

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util.h, строка 225 · function

```
testing::internal::RangeGenerator::Iterator::~Iterator()
```

AST · строки 225–225

```
225 Пустое тело функции.
```

<a id="sym-1822389"></a>

## testing::internal::RangeGenerator::Iterator::BaseGenerator

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util.h, строка 227 · function

```
const ParamGeneratorInterface<T> * testing::internal::RangeGenerator::Iterator::BaseGenerator() const
```

AST · строки 227–229

```
228 Возвращает base_
```

<a id="sym-1822390"></a>

## testing::internal::RangeGenerator::Iterator::Advance

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util.h, строка 230 · function

```
void testing::internal::RangeGenerator::Iterator::Advance()
```

AST · строки 230–233

```
231 Записывает в value_ значение static_cast<T>(value_ + step_)
232 Операция — index_++
```

<a id="sym-1822391"></a>

## testing::internal::RangeGenerator::Iterator::Clone

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util.h, строка 234 · function

```
ParamIteratorInterface<T> * testing::internal::RangeGenerator::Iterator::Clone() const
```

AST · строки 234–236

```
235 Возвращает new Iterator(*this)
```

<a id="sym-1822392"></a>

## testing::internal::RangeGenerator::Iterator::Current

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util.h, строка 237 · function

```
const T * testing::internal::RangeGenerator::Iterator::Current() const
```

Применяет унарный оператор & к value_ и возвращает результат.

AST · строки 237–237

```
237 Возвращает &value_
```

<a id="sym-1822393"></a>

## testing::internal::RangeGenerator::Iterator::Equals

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util.h, строка 238 · function

```
bool testing::internal::RangeGenerator::Iterator::Equals(const ParamIteratorInterface<T> & other) const
```

AST · строки 238–247

```
241 Операция — GTEST_CHECK_(BaseGenerator() == other.BaseGenerator()) << "The program attempted to compare iterators " << "from different generators." << std::endl
244 Объявляет — const int other_index = CheckedDowncastToActualType<const Iterator>(&other)->index_;
246 Возвращает index_ == other_index
```

<a id="sym-1822394"></a>

## testing::internal::RangeGenerator::Iterator::Iterator

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util.h, строка 250 · function

```
testing::internal::RangeGenerator::Iterator::Iterator(const Iterator & other)
```

AST · строки 250–253

```
251 Инициализирует — : ParamIteratorInterface<T>(), base_(other.base_), value_(other.value_), index_(other.index_), step_(other.step_)
253 Пустое тело функции.
```

<a id="sym-1822395"></a>

## testing::internal::RangeGenerator::Iterator::operator =

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util.h, строка 256 · prototype

```
void testing::internal::RangeGenerator::Iterator::operator =(const Iterator & other)
```

Комментарий исходника

```
No implementation - assignment is unsupported.
```

<a id="sym-1822396"></a>

## testing::internal::RangeGenerator::CalculateEndIndex

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util.h, строка 264 · function

```
int testing::internal::RangeGenerator::CalculateEndIndex(const T & begin,const T & end,const IncrementT & step)
```

AST · строки 264–271

```
267 Объявляет — int end_index = 0;
268 Цикл — for (T i = begin; i < end; i = static_cast<T>(i + step))
269   Операция — end_index++
270 Возвращает end_index
```

<a id="sym-1822397"></a>

## testing::internal::RangeGenerator::operator =

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util.h, строка 274 · prototype

```
void testing::internal::RangeGenerator::operator =(const RangeGenerator & other)
```

Комментарий исходника

```
No implementation - assignment is unsupported.
```

<a id="sym-1822398"></a>

## testing::internal::ValuesInIteratorRangeGenerator::ValuesInIteratorRangeGenerator

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util.h, строка 293 · function

```
testing::internal::ValuesInIteratorRangeGenerator::ValuesInIteratorRangeGenerator(ForwardIterator begin,ForwardIterator end)
```

AST · строки 293–294

```
294 Инициализирует — : container_(begin, end)
294 Пустое тело функции.
```

<a id="sym-1822399"></a>

## testing::internal::ValuesInIteratorRangeGenerator::~ValuesInIteratorRangeGenerator

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util.h, строка 295 · function

```
testing::internal::ValuesInIteratorRangeGenerator::~ValuesInIteratorRangeGenerator()
```

AST · строки 295–295

```
295 Пустое тело функции.
```

<a id="sym-1822400"></a>

## testing::internal::ValuesInIteratorRangeGenerator::Begin

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util.h, строка 297 · function

```
ParamIteratorInterface<T> * testing::internal::ValuesInIteratorRangeGenerator::Begin() const
```

AST · строки 297–299

```
298 Возвращает new Iterator(this, container_.begin())
```

<a id="sym-1822401"></a>

## testing::internal::ValuesInIteratorRangeGenerator::End

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util.h, строка 300 · function

```
ParamIteratorInterface<T> * testing::internal::ValuesInIteratorRangeGenerator::End() const
```

AST · строки 300–302

```
301 Возвращает new Iterator(this, container_.end())
```

<a id="sym-1822402"></a>

## testing::internal::ValuesInIteratorRangeGenerator::Iterator::Iterator

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util.h, строка 309 · function

```
testing::internal::ValuesInIteratorRangeGenerator::Iterator::Iterator(const ParamGeneratorInterface<T> * base,typename ContainerType::const_iterator iterator)
```

AST · строки 309–311

```
311 Инициализирует — : base_(base), iterator_(iterator)
311 Пустое тело функции.
```

<a id="sym-1822403"></a>

## testing::internal::ValuesInIteratorRangeGenerator::Iterator::~Iterator

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util.h, строка 312 · function

```
testing::internal::ValuesInIteratorRangeGenerator::Iterator::~Iterator()
```

AST · строки 312–312

```
312 Пустое тело функции.
```

<a id="sym-1822404"></a>

## testing::internal::ValuesInIteratorRangeGenerator::Iterator::BaseGenerator

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util.h, строка 314 · function

```
const ParamGeneratorInterface<T> * testing::internal::ValuesInIteratorRangeGenerator::Iterator::BaseGenerator() const
```

AST · строки 314–316

```
315 Возвращает base_
```

<a id="sym-1822405"></a>

## testing::internal::ValuesInIteratorRangeGenerator::Iterator::Advance

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util.h, строка 317 · function

```
void testing::internal::ValuesInIteratorRangeGenerator::Iterator::Advance()
```

AST · строки 317–320

```
318 Операция — ++iterator_
319 Вызывает value_.reset()
```

<a id="sym-1822406"></a>

## testing::internal::ValuesInIteratorRangeGenerator::Iterator::Clone

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util.h, строка 321 · function

```
ParamIteratorInterface<T> * testing::internal::ValuesInIteratorRangeGenerator::Iterator::Clone() const
```

AST · строки 321–323

```
322 Возвращает new Iterator(*this)
```

<a id="sym-1822407"></a>

## testing::internal::ValuesInIteratorRangeGenerator::Iterator::Current

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util.h, строка 331 · function

```
const T * testing::internal::ValuesInIteratorRangeGenerator::Iterator::Current() const
```

AST · строки 331–334

```
332 Если (value_.get() == nullptr)
332   Вызывает value_.reset(new T(*iterator_))
333 Возвращает value_.get()
```

<a id="sym-1822408"></a>

## testing::internal::ValuesInIteratorRangeGenerator::Iterator::Equals

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util.h, строка 335 · function

```
bool testing::internal::ValuesInIteratorRangeGenerator::Iterator::Equals(const ParamIteratorInterface<T> & other) const
```

AST · строки 335–343

```
338 Операция — GTEST_CHECK_(BaseGenerator() == other.BaseGenerator()) << "The program attempted to compare iterators " << "from different generators." << std::endl
341 Возвращает iterator_ == CheckedDowncastToActualType<const Iterator>(&other)->iterator_
```

<a id="sym-1822409"></a>

## testing::internal::ValuesInIteratorRangeGenerator::Iterator::Iterator

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util.h, строка 346 · function

```
testing::internal::ValuesInIteratorRangeGenerator::Iterator::Iterator(const Iterator & other)
```

AST · строки 346–351

```
349 Инициализирует — : ParamIteratorInterface<T>(), base_(other.base_), iterator_(other.iterator_)
351 Пустое тело функции.
```

<a id="sym-1822410"></a>

## testing::internal::ValuesInIteratorRangeGenerator::operator =

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util.h, строка 364 · prototype

```
void testing::internal::ValuesInIteratorRangeGenerator::operator =(const ValuesInIteratorRangeGenerator & other)
```

Комментарий исходника

```
No implementation - assignment is unsupported.
```

<a id="sym-1822411"></a>

## testing::internal::DefaultParamName

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util.h, строка 374 · function

```
std::string testing::internal::DefaultParamName(const TestParamInfo<ParamType> & info)
```

AST · строки 374–378

```
375 Объявляет — Message name_stream;
376 Операция — name_stream << info.index
377 Возвращает name_stream.GetString()
```

<a id="sym-1822412"></a>

## testing::internal::TestNotEmpty

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util.h, строка 381 · function

```
void testing::internal::TestNotEmpty()
```

AST · строки 381–383

```
382 Операция — static_assert(sizeof(T) == 0, "Empty arguments are not allowed.");
```

<a id="sym-1822413"></a>

## testing::internal::TestNotEmpty

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util.h, строка 385 · function

```
void testing::internal::TestNotEmpty(const T &)
```

AST · строки 385–385

```
385 Пустое тело функции.
```

<a id="sym-1822414"></a>

## testing::internal::ParameterizedTestFactory::ParameterizedTestFactory

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util.h, строка 395 · function

```
testing::internal::ParameterizedTestFactory::ParameterizedTestFactory(ParamType parameter)
```

AST · строки 395–396

```
395 Инициализирует — : parameter_(parameter)
396 Пустое тело функции.
```

<a id="sym-1822415"></a>

## testing::internal::ParameterizedTestFactory::CreateTest

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util.h, строка 397 · function

```
Test * testing::internal::ParameterizedTestFactory::CreateTest()
```

AST · строки 397–400

```
398 Вызывает TestClass::SetParam(&parameter_)
399 Возвращает new TestClass()
```

<a id="sym-1822416"></a>

## testing::internal::ParameterizedTestFactory::GTEST_DISALLOW_COPY_AND_ASSIGN_

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util.h, строка 405 · prototype

```
testing::internal::ParameterizedTestFactory::GTEST_DISALLOW_COPY_AND_ASSIGN_(ParameterizedTestFactory)
```

[Одноимённые определения макроса](macros.md#macro-606)

<a id="sym-1822417"></a>

## testing::internal::TestMetaFactoryBase::~TestMetaFactoryBase

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util.h, строка 415 · function

```
testing::internal::TestMetaFactoryBase::~TestMetaFactoryBase()
```

AST · строки 415–415

```
415 Пустое тело функции.
```

<a id="sym-1822418"></a>

## testing::internal::TestMetaFactoryBase::CreateTestFactory

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util.h, строка 417 · prototype

```
TestFactoryBase * testing::internal::TestMetaFactoryBase::CreateTestFactory(ParamType parameter)
```

Явное объявление · строки 417–417

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1822419"></a>

## testing::internal::TestMetaFactory::TestMetaFactory

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util.h, строка 434 · function

```
testing::internal::TestMetaFactory::TestMetaFactory()
```

AST · строки 434–434

```
434 Пустое тело функции.
```

<a id="sym-1822420"></a>

## testing::internal::TestMetaFactory::CreateTestFactory

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util.h, строка 436 · function

```
TestFactoryBase * testing::internal::TestMetaFactory::CreateTestFactory(ParamType parameter)
```

AST · строки 436–438

```
437 Возвращает new ParameterizedTestFactory<TestSuite>(parameter)
```

<a id="sym-1822421"></a>

## testing::internal::TestMetaFactory::GTEST_DISALLOW_COPY_AND_ASSIGN_

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util.h, строка 441 · prototype

```
testing::internal::TestMetaFactory::GTEST_DISALLOW_COPY_AND_ASSIGN_(TestMetaFactory)
```

[Одноимённые определения макроса](macros.md#macro-606)

<a id="sym-1822422"></a>

## testing::internal::ParameterizedTestSuiteInfoBase::~ParameterizedTestSuiteInfoBase

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util.h, строка 456 · function

```
testing::internal::ParameterizedTestSuiteInfoBase::~ParameterizedTestSuiteInfoBase()
```

AST · строки 456–456

```
456 Пустое тело функции.
```

<a id="sym-1822423"></a>

## testing::internal::ParameterizedTestSuiteInfoBase::GetTestSuiteName

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util.h, строка 459 · prototype

```
const std::string & testing::internal::ParameterizedTestSuiteInfoBase::GetTestSuiteName() const
```

Явное объявление · строки 459–459

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1822424"></a>

## testing::internal::ParameterizedTestSuiteInfoBase::GetTestSuiteTypeId

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util.h, строка 461 · prototype

```
TypeId testing::internal::ParameterizedTestSuiteInfoBase::GetTestSuiteTypeId() const
```

Явное объявление · строки 461–461

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1822425"></a>

## testing::internal::ParameterizedTestSuiteInfoBase::RegisterTests

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util.h, строка 466 · prototype

```
void testing::internal::ParameterizedTestSuiteInfoBase::RegisterTests()
```

Явное объявление · строки 466–466

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1822426"></a>

## testing::internal::ParameterizedTestSuiteInfoBase::ParameterizedTestSuiteInfoBase

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util.h, строка 469 · function

```
testing::internal::ParameterizedTestSuiteInfoBase::ParameterizedTestSuiteInfoBase()
```

AST · строки 469–469

```
469 Пустое тело функции.
```

<a id="sym-1822427"></a>

## testing::internal::ParameterizedTestSuiteInfoBase::GTEST_DISALLOW_COPY_AND_ASSIGN_

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util.h, строка 472 · prototype

```
testing::internal::ParameterizedTestSuiteInfoBase::GTEST_DISALLOW_COPY_AND_ASSIGN_(ParameterizedTestSuiteInfoBase)
```

[Одноимённые определения макроса](macros.md#macro-606)

<a id="sym-1822428"></a>

## testing::internal::ParameterizedTestSuiteInfo::ParameterizedTestSuiteInfo

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util.h, строка 493 · function

```
testing::internal::ParameterizedTestSuiteInfo::ParameterizedTestSuiteInfo(const char * name,CodeLocation code_location)
```

AST · строки 493–495

```
495 Инициализирует — : test_suite_name_(name), code_location_(code_location)
495 Пустое тело функции.
```

<a id="sym-1822429"></a>

## testing::internal::ParameterizedTestSuiteInfo::GetTestSuiteName

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util.h, строка 498 · function

```
const std::string & testing::internal::ParameterizedTestSuiteInfo::GetTestSuiteName() const
```

Границы Ctags · строки 498–500

```
499 Возвращает test_suite_name_
```

<a id="sym-1822430"></a>

## testing::internal::ParameterizedTestSuiteInfo::GetTestSuiteTypeId

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util.h, строка 502 · function

```
TypeId testing::internal::ParameterizedTestSuiteInfo::GetTestSuiteTypeId() const
```

AST · строки 502–502

```
502 Возвращает GetTypeId<TestSuite>()
```

<a id="sym-1822431"></a>

## testing::internal::ParameterizedTestSuiteInfo::AddTestPattern

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util.h, строка 509 · function

```
void testing::internal::ParameterizedTestSuiteInfo::AddTestPattern(const char * test_suite_name,const char * test_base_name,TestMetaFactoryBase<ParamType> * meta_factory)
```

AST · строки 509–513

```
511 Вызывает tests_.push_back(std::shared_ptr<TestInfo>( new TestInfo(test_suite_name, test_base_name, meta_factory)))
```

<a id="sym-1822432"></a>

## testing::internal::ParameterizedTestSuiteInfo::AddTestSuiteInstantiation

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util.h, строка 516 · function

```
int testing::internal::ParameterizedTestSuiteInfo::AddTestSuiteInstantiation(const std::string & instantiation_name,GeneratorCreationFunc * func,ParamNameGeneratorFunc * name_func,const char * file,int line)
```

AST · строки 516–523

```
520 Вызывает instantiations_.push_back( InstantiationInfo(instantiation_name, func, name_func, file, line))
522 Возвращает 0
```

<a id="sym-1822433"></a>

## testing::internal::ParameterizedTestSuiteInfo::RegisterTests

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util.h, строка 529 · function

```
void testing::internal::ParameterizedTestSuiteInfo::RegisterTests()
```

AST · строки 529–583

```
530 Цикл — for (typename TestInfoContainer::iterator test_it = tests_.begin(); test_it != tests_.end(); ++test_it)
532   Объявляет — std::shared_ptr<TestInfo> test_info = *test_it;
533   Цикл — for (typename InstantiationContainer::iterator gen_it = instantiations_.begin(); gen_it != instantiations_.end(); ++gen_it)
536     Объявляет — const std::string& instantiation_name = gen_it->name;
537     Объявляет — ParamGenerator<ParamType> generator((*gen_it->generator)());
538     Объявляет — ParamNameGeneratorFunc* name_func = gen_it->name_func;
539     Объявляет — const char* file = gen_it->file;
540     Объявляет — int line = gen_it->line;
542     Объявляет — std::string test_suite_name;
543     Если ( !instantiation_name.empty() )
544       Записывает в test_suite_name значение instantiation_name + "/"
545     Обновляет test_suite_name операцией += с test_info->test_suite_base_name
547     Объявляет — size_t i = 0;
548     Объявляет — std::set<std::string> test_param_names;
549     Цикл — for (typename ParamGenerator<ParamType>::iterator param_it = generator.begin(); param_it != generator.end(); ++param_it, ++i)
552       Объявляет — Message test_name_stream;
554       Объявляет — std::string param_name = name_func( TestParamInfo<ParamType>(*param_it, i));
557       Операция — GTEST_CHECK_(IsValidParamName(param_name)) << "Parameterized test name '" << param_name << "' is invalid, in " << file << " line " << line << std::endl
562       Операция — GTEST_CHECK_(test_param_names.count(param_name) == 0) << "Duplicate parameterized test name '" << param_name << "', in " << file << " line " << line << std::endl
566       Вызывает test_param_names.insert(param_name)
568       Если (!test_info->test_base_name.empty())
569         Операция — test_name_stream << test_info->test_base_name << "/"
571       Операция — test_name_stream << param_name
572       Вызывает MakeAndRegisterTestInfo( test_suite_name.c_str(), test_name_stream.GetString().c_str(), nullptr, // No type parameter. PrintToString(*param_it).c_str(), code_location_, GetTestSuiteTypeId(), SuiteApiResolver<TestSuite>::GetSetUpCaseOrSuite(file, line), SuiteApiResolver<TestSuite>::GetTearDownCaseOrSuite(file, line), test_info->test_meta_factory->CreateTestFactory(*param_it))
```

<a id="sym-1822434"></a>

## testing::internal::ParameterizedTestSuiteInfo::TestInfo::TestInfo

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util.h, строка 589 · function

```
testing::internal::ParameterizedTestSuiteInfo::TestInfo::TestInfo(const char * a_test_suite_base_name,const char * a_test_base_name,TestMetaFactoryBase<ParamType> * a_test_meta_factory)
```

AST · строки 589–593

```
591 Инициализирует — : test_suite_base_name(a_test_suite_base_name), test_base_name(a_test_base_name), test_meta_factory(a_test_meta_factory)
593 Пустое тело функции.
```

<a id="sym-1822435"></a>

## testing::internal::ParameterizedTestSuiteInfo::InstantiationInfo::InstantiationInfo

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util.h, строка 604 · function

```
testing::internal::ParameterizedTestSuiteInfo::InstantiationInfo::InstantiationInfo(const std::string & name_in,GeneratorCreationFunc * generator_in,ParamNameGeneratorFunc * name_func_in,const char * file_in,int line_in)
```

AST · строки 604–613

```
609 Инициализирует — : name(name_in), generator(generator_in), name_func(name_func_in), file(file_in), line(line_in)
613 Пустое тело функции.
```

<a id="sym-1822436"></a>

## testing::internal::ParameterizedTestSuiteInfo::IsValidParamName

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util.h, строка 623 · function

```
bool testing::internal::ParameterizedTestSuiteInfo::IsValidParamName(const std::string & name)
```

AST · строки 623–635

```
625 Если (name.empty())
626   Возвращает false
629 Цикл — for (std::string::size_type index = 0; index < name.size(); ++index)
630   Если (!isalnum(name[index]) && name[index] != '_')
631     Возвращает false
634 Возвращает true
```

<a id="sym-1822437"></a>

## testing::internal::ParameterizedTestSuiteInfo::GTEST_DISALLOW_COPY_AND_ASSIGN_

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util.h, строка 642 · prototype

```
testing::internal::ParameterizedTestSuiteInfo::GTEST_DISALLOW_COPY_AND_ASSIGN_(ParameterizedTestSuiteInfo)
```

[Одноимённые определения макроса](macros.md#macro-606)

<a id="sym-1822438"></a>

## testing::internal::ParameterizedTestSuiteRegistry::ParameterizedTestSuiteRegistry

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util.h, строка 659 · function

```
testing::internal::ParameterizedTestSuiteRegistry::ParameterizedTestSuiteRegistry()
```

AST · строки 659–659

```
659 Пустое тело функции.
```

<a id="sym-1822439"></a>

## testing::internal::ParameterizedTestSuiteRegistry::~ParameterizedTestSuiteRegistry

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util.h, строка 660 · function

```
testing::internal::ParameterizedTestSuiteRegistry::~ParameterizedTestSuiteRegistry()
```

AST · строки 660–664

```
661 Перебор — for (auto& test_suite_info : test_suite_infos_)
662   Операция — delete test_suite_info
```

<a id="sym-1822440"></a>

## testing::internal::ParameterizedTestSuiteRegistry::GetTestSuitePatternHolder

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util.h, строка 669 · function

```
ParameterizedTestSuiteInfo<TestSuite> * testing::internal::ParameterizedTestSuiteRegistry::GetTestSuitePatternHolder(const char * test_suite_name,CodeLocation code_location)
```

AST · строки 669–696

```
671 Объявляет — ParameterizedTestSuiteInfo<TestSuite>* typed_test_info = nullptr;
672 Перебор — for (auto& test_suite_info : test_suite_infos_)
673   Если (test_suite_info->GetTestSuiteName() == test_suite_name)
674     Если (test_suite_info->GetTestSuiteTypeId() != GetTypeId<TestSuite>())
678       Вызывает ReportInvalidTestSuiteType(test_suite_name, code_location)
679       Вызывает posix::Abort()
680     Иначе
684       Записывает в typed_test_info значение CheckedDowncastToActualType< ParameterizedTestSuiteInfo<TestSuite> >(test_suite_info)
687     Выходит из ближайшего цикла или switch — break;
690 Если (typed_test_info == nullptr)
691   Записывает в typed_test_info значение new ParameterizedTestSuiteInfo<TestSuite>( test_suite_name, code_location)
693   Вызывает test_suite_infos_.push_back(typed_test_info)
695 Возвращает typed_test_info
```

<a id="sym-1822441"></a>

## testing::internal::ParameterizedTestSuiteRegistry::RegisterTests

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util.h, строка 697 · function

```
void testing::internal::ParameterizedTestSuiteRegistry::RegisterTests()
```

AST · строки 697–701

```
698 Перебор — for (auto& test_suite_info : test_suite_infos_)
699   Вызывает test_suite_info->RegisterTests()
```

<a id="sym-1822442"></a>

## testing::internal::ParameterizedTestSuiteRegistry::GetTestCasePatternHolder

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util.h, строка 705 · function

```
ParameterizedTestCaseInfo<TestCase> * testing::internal::ParameterizedTestSuiteRegistry::GetTestCasePatternHolder(const char * test_case_name,CodeLocation code_location)
```

AST · строки 705–708

```
707 Возвращает GetTestSuitePatternHolder<TestCase>(test_case_name, code_location)
```

<a id="sym-1822443"></a>

## testing::internal::ParameterizedTestSuiteRegistry::GTEST_DISALLOW_COPY_AND_ASSIGN_

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util.h, строка 717 · prototype

```
testing::internal::ParameterizedTestSuiteRegistry::GTEST_DISALLOW_COPY_AND_ASSIGN_(ParameterizedTestSuiteRegistry)
```

[Одноимённые определения макроса](macros.md#macro-606)

<a id="sym-1822444"></a>

## testing::ValuesIn

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util.h, строка 725 · prototype

```
internal::ParamGenerator<typename Container::value_type> testing::ValuesIn(const Container & container)
```

[Разбор связанной реализации](symbols-1822.md#sym-1821454)

Комментарий исходника

```
Forward declarations of ValuesIn(), which is implemented in
include/gtest/gtest-param-test.h.
```

<a id="sym-1822445"></a>

## testing::internal::ValueArray::ValueArray

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util.h, строка 734 · function

```
testing::internal::ValueArray::ValueArray(Ts...v)
```

AST · строки 734–734

```
734 Инициализирует — : v_{std::move(v)...}
734 Пустое тело функции.
```

<a id="sym-1822446"></a>

## testing::internal::ValueArray::operator ParamGenerator<T>

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util.h, строка 737 · function

```
testing::internal::ValueArray::operator ParamGenerator<T>() const
```

Границы Ctags · строки 737–739

```
738 Возвращает ValuesIn(MakeVector<T>(MakeIndexSequence<sizeof...(Ts)>()))
```

<a id="sym-1822447"></a>

## testing::internal::ValueArray::MakeVector

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util.h, строка 743 · function

```
std::vector<T> testing::internal::ValueArray::MakeVector(IndexSequence<I...>) const
```

AST · строки 743–745

```
744 Возвращает std::vector<T>{static_cast<T>(v_.template Get<I>())...}
```

<a id="sym-1822448"></a>

## testing::internal::CartesianProductGenerator::CartesianProductGenerator

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util.h, строка 756 · function

```
testing::internal::CartesianProductGenerator::CartesianProductGenerator(const std::tuple<ParamGenerator<T>...> & g)
```

AST · строки 756–757

```
757 Инициализирует — : generators_(g)
757 Пустое тело функции.
```

<a id="sym-1822449"></a>

## testing::internal::CartesianProductGenerator::~CartesianProductGenerator

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util.h, строка 758 · function

```
testing::internal::CartesianProductGenerator::~CartesianProductGenerator()
```

AST · строки 758–758

```
758 Пустое тело функции.
```

<a id="sym-1822450"></a>

## testing::internal::CartesianProductGenerator::Begin

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util.h, строка 760 · function

```
ParamIteratorInterface<ParamType> * testing::internal::CartesianProductGenerator::Begin() const
```

AST · строки 760–762

```
761 Возвращает new Iterator(this, generators_, false)
```

<a id="sym-1822451"></a>

## testing::internal::CartesianProductGenerator::End

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util.h, строка 763 · function

```
ParamIteratorInterface<ParamType> * testing::internal::CartesianProductGenerator::End() const
```

AST · строки 763–765

```
764 Возвращает new Iterator(this, generators_, true)
```

<a id="sym-1822452"></a>

## testing::internal::CartesianProductGenerator::IteratorImpl::IteratorImpl

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util.h, строка 774 · function

```
testing::internal::CartesianProductGenerator::IteratorImpl::IteratorImpl(const ParamGeneratorInterface<ParamType> * base,const std::tuple<ParamGenerator<T>...> & generators,bool is_end)
```

AST · строки 774–781

```
776 Инициализирует — : base_(base), begin_(std::get<I>(generators).begin()...), end_(std::get<I>(generators).end()...), current_(is_end ? end_ : begin_)
780 Вызывает ComputeCurrentValue()
```

<a id="sym-1822453"></a>

## testing::internal::CartesianProductGenerator::IteratorImpl::~IteratorImpl

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util.h, строка 782 · function

```
testing::internal::CartesianProductGenerator::IteratorImpl::~IteratorImpl()
```

AST · строки 782–782

```
782 Пустое тело функции.
```

<a id="sym-1822454"></a>

## testing::internal::CartesianProductGenerator::IteratorImpl::BaseGenerator

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util.h, строка 784 · function

```
const ParamGeneratorInterface<ParamType> * testing::internal::CartesianProductGenerator::IteratorImpl::BaseGenerator() const
```

AST · строки 784–786

```
785 Возвращает base_
```

<a id="sym-1822455"></a>

## testing::internal::CartesianProductGenerator::IteratorImpl::Advance

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util.h, строка 789 · function

```
void testing::internal::CartesianProductGenerator::IteratorImpl::Advance()
```

AST · строки 789–796

```
790 Вызывает assert(!AtEnd())
792 Операция — ++std::get<sizeof...(T) - 1>(current_)
794 Вызывает AdvanceIfEnd<sizeof...(T) - 1>()
795 Вызывает ComputeCurrentValue()
```

<a id="sym-1822456"></a>

## testing::internal::CartesianProductGenerator::IteratorImpl::Clone

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util.h, строка 797 · function

```
ParamIteratorInterface<ParamType> * testing::internal::CartesianProductGenerator::IteratorImpl::Clone() const
```

AST · строки 797–799

```
798 Возвращает new IteratorImpl(*this)
```

<a id="sym-1822457"></a>

## testing::internal::CartesianProductGenerator::IteratorImpl::Current

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util.h, строка 801 · function

```
const ParamType * testing::internal::CartesianProductGenerator::IteratorImpl::Current() const
```

Возвращает результат current_value_.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 801–801

```
801 Возвращает current_value_.get()
```

<a id="sym-1822458"></a>

## testing::internal::CartesianProductGenerator::IteratorImpl::Equals

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util.h, строка 803 · function

```
bool testing::internal::CartesianProductGenerator::IteratorImpl::Equals(const ParamIteratorInterface<ParamType> & other) const
```

AST · строки 803–823

```
806 Операция — GTEST_CHECK_(BaseGenerator() == other.BaseGenerator()) << "The program attempted to compare iterators " << "from different generators." << std::endl
809 Объявляет — const IteratorImpl* typed_other = CheckedDowncastToActualType<const IteratorImpl>(&other);
815 Если (AtEnd() && typed_other->AtEnd())
815   Возвращает true
817 Объявляет — bool same = true;
818 Объявляет — bool dummy[] = { (same = same && std::get<I>(current_) == std::get<I>(typed_other->current_))...};
821 Операция — (void)dummy
822 Возвращает same
```

<a id="sym-1822459"></a>

## testing::internal::CartesianProductGenerator::IteratorImpl::AdvanceIfEnd

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util.h, строка 827 · function

```
void testing::internal::CartesianProductGenerator::IteratorImpl::AdvanceIfEnd()
```

AST · строки 827–840

```
828 Если (std::get<ThisI>(current_) != std::get<ThisI>(end_))
828   Завершает вызов без значения
830 Объявляет — bool last = ThisI == 0;
831 Если (last)
833   Завершает вызов без значения
836 Объявляет — constexpr size_t NextI = ThisI - (ThisI != 0);
837 Записывает в std::get<ThisI>(current_) значение std::get<ThisI>(begin_)
838 Операция — ++std::get<NextI>(current_)
839 Вызывает AdvanceIfEnd<NextI>()
```

<a id="sym-1822460"></a>

## testing::internal::CartesianProductGenerator::IteratorImpl::ComputeCurrentValue

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util.h, строка 842 · function

```
void testing::internal::CartesianProductGenerator::IteratorImpl::ComputeCurrentValue()
```

AST · строки 842–845

```
843 Если (!AtEnd())
844   Записывает в current_value_ значение std::make_shared<ParamType>(*std::get<I>(current_)...)
```

<a id="sym-1822461"></a>

## testing::internal::CartesianProductGenerator::IteratorImpl::AtEnd

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util.h, строка 846 · function

```
bool testing::internal::CartesianProductGenerator::IteratorImpl::AtEnd() const
```

AST · строки 846–852

```
847 Объявляет — bool at_end = false;
848 Объявляет — bool dummy[] = { (at_end = at_end || std::get<I>(current_) == std::get<I>(end_))...};
850 Операция — (void)dummy
851 Возвращает at_end
```

<a id="sym-1822462"></a>

## testing::internal::CartesianProductHolder::CartesianProductHolder

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util.h, строка 869 · function

```
testing::internal::CartesianProductHolder::CartesianProductHolder(const Gen &...g)
```

AST · строки 869–869

```
869 Инициализирует — : generators_(g...)
869 Пустое тело функции.
```

<a id="sym-1822463"></a>

## testing::internal::CartesianProductHolder::operator ParamGenerator<::std::tuple<T...>>

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-param-util.h, строка 871 · function

```
testing::internal::CartesianProductHolder::operator ParamGenerator<::std::tuple<T...>>() const
```

Границы Ctags · строки 871–874

```
872 Возвращает ParamGenerator<::std::tuple<T...>>( new CartesianProductGenerator<T...>(generators_))
```

<a id="sym-1822464"></a>

## testing::internal::IsTrue

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 864 · prototype

```
GTEST_API_ bool testing::internal::IsTrue(bool condition)
```

Комментарий исходника

```
A helper for suppressing warnings on constant condition.  It just
returns 'condition'.
```

<a id="sym-1822465"></a>

## testing::internal::RE::RE

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 878 · function

```
testing::internal::RE::RE(const RE & other)
```

AST · строки 878–878

```
878 Вызывает Init(other.pattern())
```

<a id="sym-1822466"></a>

## testing::internal::RE::RE

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 881 · function

```
testing::internal::RE::RE(const::std::string & regex)
```

AST · строки 881–881

```
881 Вызывает Init(regex.c_str())
```

<a id="sym-1822467"></a>

## testing::internal::RE::RE

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 883 · function

```
testing::internal::RE::RE(const char * regex)
```

Передаёт управление Init с аргументами regex. Сам вызов записан как отдельная инструкция.

AST · строки 883–883

```
883 Вызывает Init(regex)
```

<a id="sym-1822468"></a>

## testing::internal::RE::~RE

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 884 · prototype

```
testing::internal::RE::~RE()
```

Реализация для этой записи пока не установлена.

<a id="sym-1822469"></a>

## testing::internal::RE::pattern

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 887 · function

```
const char * testing::internal::RE::pattern() const
```

AST · строки 887–887

```
887 Возвращает pattern_
```

<a id="sym-1822470"></a>

## testing::internal::RE::FullMatch

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 893 · function

```
bool testing::internal::RE::FullMatch(const::std::string & str,const RE & re)
```

AST · строки 893–895

```
894 Возвращает FullMatch(str.c_str(), re)
```

<a id="sym-1822471"></a>

## testing::internal::RE::PartialMatch

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 896 · function

```
bool testing::internal::RE::PartialMatch(const::std::string & str,const RE & re)
```

AST · строки 896–898

```
897 Возвращает PartialMatch(str.c_str(), re)
```

<a id="sym-1822472"></a>

## testing::internal::RE::FullMatch

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 900 · prototype

```
bool testing::internal::RE::FullMatch(const char * str,const RE & re)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822473"></a>

## testing::internal::RE::PartialMatch

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 901 · prototype

```
bool testing::internal::RE::PartialMatch(const char * str,const RE & re)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822474"></a>

## testing::internal::RE::Init

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 904 · prototype

```
void testing::internal::RE::Init(const char * regex)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 878](symbols-1823.md#sym-1822465) · [строка 881](symbols-1823.md#sym-1822466) · [строка 883](symbols-1823.md#sym-1822467)

<a id="sym-1822475"></a>

## testing::internal::RE::GTEST_DISALLOW_ASSIGN_

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 919 · prototype

```
testing::internal::RE::GTEST_DISALLOW_ASSIGN_(RE)
```

[Одноимённые определения макроса](macros.md#macro-605)

<a id="sym-1822476"></a>

## testing::internal::FormatFileLocation

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 926 · prototype

```
GTEST_API_::std::string testing::internal::FormatFileLocation(const char * file,int line)
```

Комментарий исходника

```
Formats a source file path and a line number as they would appear
in an error message from the compiler used to compile this code.
```

<a id="sym-1822477"></a>

## testing::internal::FormatCompilerIndependentFileLocation

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 931 · prototype

```
GTEST_API_::std::string testing::internal::FormatCompilerIndependentFileLocation(const char * file,int line)
```

Комментарий исходника

```
Formats a file location for compiler-independent XML output.
Although this function is not platform dependent, we put it next to
FormatFileLocation in order to contrast the two functions.
```

<a id="sym-1822478"></a>

## testing::internal::GTestLog::GTestLog

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 952 · prototype

```
testing::internal::GTestLog::GTestLog(GTestLogSeverity severity,const char * file,int line)
```

Вхождение вызова · строки 952–952

```
952 В теле другой функции вызывается GTestLog(GTestLogSeverity severity, const char* file, int line). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1822479"></a>

## testing::internal::GTestLog::~GTestLog

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 955 · prototype

```
testing::internal::GTestLog::~GTestLog()
```

Комментарий исходника

```
Flushes the buffers and, if severity is GTEST_FATAL, aborts the program.
```

<a id="sym-1822480"></a>

## testing::internal::GTestLog::GetStream

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 957 · function

```
::std::ostream & testing::internal::GTestLog::GetStream()
```

Границы Ctags · строки 957–957

```
957 Возвращает ::std::cerr
```

<a id="sym-1822481"></a>

## testing::internal::GTestLog::GTEST_DISALLOW_COPY_AND_ASSIGN_

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 962 · prototype

```
testing::internal::GTestLog::GTEST_DISALLOW_COPY_AND_ASSIGN_(GTestLog)
```

[Одноимённые определения макроса](macros.md#macro-606)

<a id="sym-1822482"></a>

## testing::internal::LogToStderr

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 971 · function

```
void testing::internal::LogToStderr()
```

AST · строки 971–971

```
971 Пустое тело функции.
```

<a id="sym-1822483"></a>

## testing::internal::FlushInfoLog

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 972 · function

```
void testing::internal::FlushInfoLog()
```

Передаёт управление fflush с аргументами nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 972–972

```
972 Вызывает fflush(nullptr)
```

<a id="sym-1822484"></a>

## testing::internal::ImplicitCast_

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1050 · function

```
To testing::internal::ImplicitCast_(To x)
```

AST · строки 1050–1050

```
1050 Возвращает x
```

<a id="sym-1822485"></a>

## testing::internal::DownCast_

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1074 · function

```
To testing::internal::DownCast_(From * f)
```

AST с фрагментами · строки 1074–1091

```
1079 Вызывает GTEST_INTENTIONAL_CONST_COND_PUSH_()
1080 Если (false)
1081   Фрагмент с неоднозначным синтаксисом — GTEST_INTENTIONAL_CONST_COND_POP_() const
1082   Объявляет — To to = nullptr;
1083   Вызывает ::testing::internal::ImplicitCast_<From*>(to)
1086 Ветка препроцессора — #if GTEST_HAS_RTTI
1088   Вызывает GTEST_CHECK_(f == nullptr || dynamic_cast<To>(f) != nullptr)
1090 Возвращает static_cast<To>(f)
```

<a id="sym-1822486"></a>

## testing::internal::CheckedDowncastToActualType

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1099 · function

```
Derived * testing::internal::CheckedDowncastToActualType(Base * base)
```

AST · строки 1099–1111

```
1100 Ветка препроцессора — #if GTEST_HAS_RTTI
1101   Вызывает GTEST_CHECK_(typeid(*base) == typeid(Derived))
1104 Ветка препроцессора — #if GTEST_HAS_DOWNCAST_
1105   Возвращает ::down_cast<Derived*>(base)
1106   Ветка препроцессора — #elif GTEST_HAS_RTTI
1107     Возвращает dynamic_cast<Derived*>(base)
1108     Ветка препроцессора — #else
1109       Возвращает static_cast<Derived*>(base)
```

<a id="sym-1822487"></a>

## testing::internal::CaptureStdout

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1121 · prototype

```
GTEST_API_ void testing::internal::CaptureStdout()
```

Комментарий исходника

```
Defines the stderr capturer:
CaptureStdout     - starts capturing stdout.
GetCapturedStdout - stops capturing stdout and returns the captured string.
CaptureStderr     - starts capturing stderr.
GetCapturedStderr - stops capturing stderr and returns the captured string.
```

<a id="sym-1822488"></a>

## testing::internal::GetCapturedStdout

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1122 · prototype

```
GTEST_API_ std::string testing::internal::GetCapturedStdout()
```

Реализация для этой записи пока не установлена.

<a id="sym-1822489"></a>

## testing::internal::CaptureStderr

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1123 · prototype

```
GTEST_API_ void testing::internal::CaptureStderr()
```

Реализация для этой записи пока не установлена.

<a id="sym-1822490"></a>

## testing::internal::GetCapturedStderr

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1124 · prototype

```
GTEST_API_ std::string testing::internal::GetCapturedStderr()
```

Реализация для этой записи пока не установлена.

<a id="sym-1822491"></a>

## testing::internal::GetFileSize

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1128 · prototype

```
GTEST_API_ size_t testing::internal::GetFileSize(FILE * file)
```

Комментарий исходника

```
Returns the size (in bytes) of a file.
```

<a id="sym-1822492"></a>

## testing::internal::ReadEntireFile

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1131 · prototype

```
GTEST_API_ std::string testing::internal::ReadEntireFile(FILE * file)
```

Комментарий исходника

```
Reads the entire content of a file as a string.
```

<a id="sym-1822493"></a>

## testing::internal::GetArgvs

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1134 · prototype

```
GTEST_API_ std::vector<std::string> testing::internal::GetArgvs()
```

Комментарий исходника

```
All command line arguments.
```

<a id="sym-1822494"></a>

## testing::internal::GetInjectableArgvs

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1138 · prototype

```
std::vector<std::string> testing::internal::GetInjectableArgvs()
```

Реализация для этой записи пока не установлена.

<a id="sym-1822495"></a>

## testing::internal::SetInjectableArgvs

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1140 · prototype

```
void testing::internal::SetInjectableArgvs(const std::vector<std::string> * new_argvs)
```

Комментарий исходника

```
Deprecated: pass the args vector by value instead.
```

<a id="sym-1822496"></a>

## testing::internal::SetInjectableArgvs

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1141 · prototype

```
void testing::internal::SetInjectableArgvs(const std::vector<std::string> & new_argvs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822497"></a>

## testing::internal::ClearInjectableArgvs

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1142 · prototype

```
void testing::internal::ClearInjectableArgvs()
```

Реализация для этой записи пока не установлена.

<a id="sym-1822498"></a>

## testing::internal::SleepMilliseconds

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1152 · function

```
void testing::internal::SleepMilliseconds(int n)
```

AST · строки 1152–1158

```
1153 Объявляет — const timespec time = { 0, // 0 seconds. n * 1000L * 1000L, // And n ms. };
1157 Вызывает nanosleep(&time, nullptr)
```

<a id="sym-1822499"></a>

## testing::internal::Notification::Notification

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1174 · function

```
testing::internal::Notification::Notification()
```

AST · строки 1174–1176

```
1174 Инициализирует — : notified_(false)
1175 Вызывает GTEST_CHECK_POSIX_SUCCESS_(pthread_mutex_init(&mutex_, nullptr))
```

<a id="sym-1822500"></a>

## testing::internal::Notification::~Notification

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1177 · function

```
testing::internal::Notification::~Notification()
```

Передаёт управление pthread_mutex_destroy с аргументами &mutex_. Сам вызов записан как отдельная инструкция.

AST · строки 1177–1179

```
1178 Вызывает pthread_mutex_destroy(&mutex_)
```

<a id="sym-1822501"></a>

## testing::internal::Notification::Notify

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1183 · function

```
void testing::internal::Notification::Notify()
```

AST · строки 1183–1187

```
1184 Вызывает pthread_mutex_lock(&mutex_)
1185 Записывает в notified_ значение true
1186 Вызывает pthread_mutex_unlock(&mutex_)
```

<a id="sym-1822502"></a>

## testing::internal::Notification::WaitForNotification

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1191 · function

```
void testing::internal::Notification::WaitForNotification()
```

AST · строки 1191–1200

```
1192 Цикл — for (;;)
1193   Вызывает pthread_mutex_lock(&mutex_)
1194   Объявляет — const bool notified = notified_;
1195   Вызывает pthread_mutex_unlock(&mutex_)
1196   Если (notified)
1197     Выходит из ближайшего цикла или switch — break;
1198   Вызывает SleepMilliseconds(10)
```

<a id="sym-1822503"></a>

## testing::internal::Notification::GTEST_DISALLOW_COPY_AND_ASSIGN_

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1206 · prototype

```
testing::internal::Notification::GTEST_DISALLOW_COPY_AND_ASSIGN_(Notification)
```

[Одноимённые определения макроса](macros.md#macro-606)

<a id="sym-1822504"></a>

## testing::internal::SleepMilliseconds

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1211 · prototype

```
GTEST_API_ void testing::internal::SleepMilliseconds(int n)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822505"></a>

## testing::internal::AutoHandle::AutoHandle

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1223 · prototype

```
testing::internal::AutoHandle::AutoHandle()
```

Вхождение вызова · строки 1223–1223

```
1223 В теле другой функции вызывается AutoHandle(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1822506"></a>

## testing::internal::AutoHandle::AutoHandle

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1224 · prototype

```
testing::internal::AutoHandle::AutoHandle(Handle handle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822507"></a>

## testing::internal::AutoHandle::~AutoHandle

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1226 · prototype

```
testing::internal::AutoHandle::~AutoHandle()
```

Реализация для этой записи пока не установлена.

<a id="sym-1822508"></a>

## testing::internal::AutoHandle::Get

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1228 · prototype

```
Handle testing::internal::AutoHandle::Get() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1822509"></a>

## testing::internal::AutoHandle::Reset

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1229 · prototype

```
void testing::internal::AutoHandle::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1822510"></a>

## testing::internal::AutoHandle::Reset

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1230 · prototype

```
void testing::internal::AutoHandle::Reset(Handle handle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822511"></a>

## testing::internal::AutoHandle::IsCloseable

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1235 · prototype

```
bool testing::internal::AutoHandle::IsCloseable() const
```

Комментарий исходника

```
Returns true if and only if the handle is a valid handle object that can be
closed.
```

<a id="sym-1822512"></a>

## testing::internal::AutoHandle::GTEST_DISALLOW_COPY_AND_ASSIGN_

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1239 · prototype

```
testing::internal::AutoHandle::GTEST_DISALLOW_COPY_AND_ASSIGN_(AutoHandle)
```

[Одноимённые определения макроса](macros.md#macro-606)

<a id="sym-1822513"></a>

## testing::internal::Notification::Notification

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1250 · prototype

```
testing::internal::Notification::Notification()
```

[Разбор связанной реализации](symbols-1823.md#sym-1822499)

<a id="sym-1822514"></a>

## testing::internal::Notification::Notify

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1251 · prototype

```
void testing::internal::Notification::Notify()
```

[Разбор связанной реализации](symbols-1823.md#sym-1822501)

<a id="sym-1822515"></a>

## testing::internal::Notification::WaitForNotification

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1252 · prototype

```
void testing::internal::Notification::WaitForNotification()
```

[Разбор связанной реализации](symbols-1823.md#sym-1822502)

<a id="sym-1822516"></a>

## testing::internal::Notification::GTEST_DISALLOW_COPY_AND_ASSIGN_

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1257 · prototype

```
testing::internal::Notification::GTEST_DISALLOW_COPY_AND_ASSIGN_(Notification)
```

[Одноимённые определения макроса](macros.md#macro-606)

<a id="sym-1822517"></a>

## testing::internal::ThreadWithParamBase::~ThreadWithParamBase

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1273 · function

```
testing::internal::ThreadWithParamBase::~ThreadWithParamBase()
```

AST · строки 1273–1273

```
1273 Пустое тело функции.
```

<a id="sym-1822518"></a>

## testing::internal::ThreadWithParamBase::Run

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1274 · prototype

```
void testing::internal::ThreadWithParamBase::Run()
```

Явное объявление · строки 1274–1274

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1822519"></a>

## testing::internal::ThreadFuncWithCLinkage

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1283 · function

```
void * testing::internal::ThreadFuncWithCLinkage(void * thread)
```

AST · строки 1283–1286

```
1284 Вызывает static_cast<ThreadWithParamBase*>(thread)->Run()
1285 Возвращает nullptr
```

<a id="sym-1822520"></a>

## testing::internal::ThreadWithParam::ThreadWithParam

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1305 · function

```
testing::internal::ThreadWithParam::ThreadWithParam(UserThreadFunc * func,T param,Notification * thread_can_start)
```

AST · строки 1305–1315

```
1306 Инициализирует — : func_(func), param_(param), thread_can_start_(thread_can_start), finished_(false)
1310 Объявляет — ThreadWithParamBase* const base = this;
1313 Вызывает GTEST_CHECK_POSIX_SUCCESS_( pthread_create(&thread_, nullptr, &ThreadFuncWithCLinkage, base))
```

<a id="sym-1822521"></a>

## testing::internal::ThreadWithParam::~ThreadWithParam

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1316 · function

```
testing::internal::ThreadWithParam::~ThreadWithParam()
```

Передаёт управление Join без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1316–1316

```
1316 Вызывает Join()
```

<a id="sym-1822522"></a>

## testing::internal::ThreadWithParam::Join

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1318 · function

```
void testing::internal::ThreadWithParam::Join()
```

AST · строки 1318–1323

```
1319 Если (!finished_)
1320   Вызывает GTEST_CHECK_POSIX_SUCCESS_(pthread_join(thread_, nullptr))
1321   Записывает в finished_ значение true
```

<a id="sym-1822523"></a>

## testing::internal::ThreadWithParam::Run

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1325 · function

```
void testing::internal::ThreadWithParam::Run()
```

AST · строки 1325–1328

```
1326 Если (thread_can_start_ != nullptr)
1326   Вызывает thread_can_start_->WaitForNotification()
1327 Вызывает func_(param_)
```

<a id="sym-1822524"></a>

## testing::internal::ThreadWithParam::GTEST_DISALLOW_COPY_AND_ASSIGN_

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1340 · prototype

```
testing::internal::ThreadWithParam::GTEST_DISALLOW_COPY_AND_ASSIGN_(ThreadWithParam)
```

[Одноимённые определения макроса](macros.md#macro-606)

<a id="sym-1822525"></a>

## testing::internal::Mutex::Mutex

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1376 · function

```
testing::internal::Mutex::Mutex(StaticConstructorSelector)
```

AST · строки 1376–1376

```
1376 Пустое тело функции.
```

<a id="sym-1822526"></a>

## testing::internal::Mutex::Mutex

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1378 · prototype

```
testing::internal::Mutex::Mutex()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1823.md#sym-1822582) · [вариант 2](symbols-1823.md#sym-1822614)

<a id="sym-1822527"></a>

## testing::internal::Mutex::~Mutex

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1379 · prototype

```
testing::internal::Mutex::~Mutex()
```

[Разбор связанной реализации](symbols-1823.md#sym-1822583)

<a id="sym-1822528"></a>

## testing::internal::Mutex::Lock

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1381 · prototype

```
void testing::internal::Mutex::Lock()
```

[Разбор связанной реализации](symbols-1823.md#sym-1822615)

<a id="sym-1822529"></a>

## testing::internal::Mutex::Unlock

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1383 · prototype

```
void testing::internal::Mutex::Unlock()
```

[Разбор связанной реализации](symbols-1823.md#sym-1822616)

<a id="sym-1822530"></a>

## testing::internal::Mutex::AssertHeld

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1387 · prototype

```
void testing::internal::Mutex::AssertHeld()
```

Комментарий исходника

```
Does nothing if the current thread holds the mutex. Otherwise, crashes
with high probability.
```

<a id="sym-1822531"></a>

## testing::internal::Mutex::ThreadSafeLazyInit

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1391 · prototype

```
void testing::internal::Mutex::ThreadSafeLazyInit()
```

Комментарий исходника

```
Initializes owner_thread_id_ and critical_section_ in static mutexes.
```

<a id="sym-1822532"></a>

## testing::internal::Mutex::GTEST_DISALLOW_COPY_AND_ASSIGN_

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1403 · prototype

```
testing::internal::Mutex::GTEST_DISALLOW_COPY_AND_ASSIGN_(Mutex)
```

[Одноимённые определения макроса](macros.md#macro-606)

<a id="sym-1822533"></a>

## testing::internal::GTestMutexLock::GTestMutexLock

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1419 · function

```
testing::internal::GTestMutexLock::GTestMutexLock(Mutex * mutex)
```

AST · строки 1419–1420

```
1420 Инициализирует — : mutex_(mutex)
1420 Вызывает mutex_->Lock()
```

<a id="sym-1822534"></a>

## testing::internal::GTestMutexLock::~GTestMutexLock

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1422 · function

```
testing::internal::GTestMutexLock::~GTestMutexLock()
```

Передаёт управление mutex_->Unlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1422–1422

```
1422 Вызывает mutex_->Unlock()
```

<a id="sym-1822535"></a>

## testing::internal::GTestMutexLock::GTEST_DISALLOW_COPY_AND_ASSIGN_

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1427 · prototype

```
testing::internal::GTestMutexLock::GTEST_DISALLOW_COPY_AND_ASSIGN_(GTestMutexLock)
```

[Одноимённые определения макроса](macros.md#macro-606)

<a id="sym-1822536"></a>

## testing::internal::ThreadLocalValueHolderBase::~ThreadLocalValueHolderBase

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1436 · function

```
testing::internal::ThreadLocalValueHolderBase::~ThreadLocalValueHolderBase()
```

AST · строки 1436–1436

```
1436 Пустое тело функции.
```

<a id="sym-1822537"></a>

## testing::internal::ThreadLocalBase::NewValueForCurrentThread

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1447 · prototype

```
ThreadLocalValueHolderBase * testing::internal::ThreadLocalBase::NewValueForCurrentThread() const
```

Явное объявление · строки 1447–1447

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1822538"></a>

## testing::internal::ThreadLocalBase::ThreadLocalBase

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1450 · function

```
testing::internal::ThreadLocalBase::ThreadLocalBase()
```

AST · строки 1450–1450

```
1450 Пустое тело функции.
```

<a id="sym-1822539"></a>

## testing::internal::ThreadLocalBase::~ThreadLocalBase

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1451 · function

```
testing::internal::ThreadLocalBase::~ThreadLocalBase()
```

AST · строки 1451–1451

```
1451 Пустое тело функции.
```

<a id="sym-1822540"></a>

## testing::internal::ThreadLocalBase::GTEST_DISALLOW_COPY_AND_ASSIGN_

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1454 · prototype

```
testing::internal::ThreadLocalBase::GTEST_DISALLOW_COPY_AND_ASSIGN_(ThreadLocalBase)
```

[Одноимённые определения макроса](macros.md#macro-606)

<a id="sym-1822541"></a>

## testing::internal::ThreadLocalRegistry::GetValueOnCurrentThread

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1464 · prototype

```
ThreadLocalValueHolderBase * testing::internal::ThreadLocalRegistry::GetValueOnCurrentThread(const ThreadLocalBase * thread_local_instance)
```

Комментарий исходника

```
Registers thread_local_instance as having value on the current thread.
Returns a value that can be used to identify the thread from other threads.
```

<a id="sym-1822542"></a>

## testing::internal::ThreadLocalRegistry::OnThreadLocalDestroyed

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1468 · prototype

```
void testing::internal::ThreadLocalRegistry::OnThreadLocalDestroyed(const ThreadLocalBase * thread_local_instance)
```

Комментарий исходника

```
Invoked when a ThreadLocal instance is destroyed.
```

<a id="sym-1822543"></a>

## testing::internal::ThreadWithParamBase::Join

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1474 · prototype

```
void testing::internal::ThreadWithParamBase::Join()
```

Реализация для этой записи пока не установлена.

<a id="sym-1822544"></a>

## testing::internal::ThreadWithParamBase::Runnable::~Runnable

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1479 · function

```
testing::internal::ThreadWithParamBase::Runnable::~Runnable()
```

AST · строки 1479–1479

```
1479 Пустое тело функции.
```

<a id="sym-1822545"></a>

## testing::internal::ThreadWithParamBase::Runnable::Run

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1480 · prototype

```
void testing::internal::ThreadWithParamBase::Runnable::Run()
```

Явное объявление · строки 1480–1480

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1822546"></a>

## testing::internal::ThreadWithParamBase::ThreadWithParamBase

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1483 · prototype

```
testing::internal::ThreadWithParamBase::ThreadWithParamBase(Runnable * runnable,Notification * thread_can_start)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822547"></a>

## testing::internal::ThreadWithParamBase::~ThreadWithParamBase

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1484 · prototype

```
testing::internal::ThreadWithParamBase::~ThreadWithParamBase()
```

[Разбор связанной реализации](symbols-1823.md#sym-1822517)

<a id="sym-1822548"></a>

## testing::internal::ThreadWithParam::ThreadWithParam

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1496 · function

```
testing::internal::ThreadWithParam::ThreadWithParam(UserThreadFunc * func,T param,Notification * thread_can_start)
```

AST · строки 1496–1498

```
1497 Инициализирует — : ThreadWithParamBase(new RunnableImpl(func, param), thread_can_start)
1497 Пустое тело функции.
```

<a id="sym-1822549"></a>

## testing::internal::ThreadWithParam::~ThreadWithParam

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1499 · function

```
testing::internal::ThreadWithParam::~ThreadWithParam()
```

AST · строки 1499–1499

```
1499 Пустое тело функции.
```

<a id="sym-1822550"></a>

## testing::internal::ThreadWithParam::RunnableImpl::RunnableImpl

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1504 · function

```
testing::internal::ThreadWithParam::RunnableImpl::RunnableImpl(UserThreadFunc * func,T param)
```

AST · строки 1504–1507

```
1505 Инициализирует — : func_(func), param_(param)
1506 Пустое тело функции.
```

<a id="sym-1822551"></a>

## testing::internal::ThreadWithParam::RunnableImpl::~RunnableImpl

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1508 · function

```
testing::internal::ThreadWithParam::RunnableImpl::~RunnableImpl()
```

AST · строки 1508–1508

```
1508 Пустое тело функции.
```

<a id="sym-1822552"></a>

## testing::internal::ThreadWithParam::RunnableImpl::Run

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1509 · function

```
void testing::internal::ThreadWithParam::RunnableImpl::Run()
```

Передаёт управление func_ с аргументами param_. Сам вызов записан как отдельная инструкция.

AST · строки 1509–1511

```
1510 Вызывает func_(param_)
```

<a id="sym-1822553"></a>

## testing::internal::ThreadWithParam::RunnableImpl::GTEST_DISALLOW_COPY_AND_ASSIGN_

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1517 · prototype

```
testing::internal::ThreadWithParam::RunnableImpl::GTEST_DISALLOW_COPY_AND_ASSIGN_(RunnableImpl)
```

[Одноимённые определения макроса](macros.md#macro-606)

<a id="sym-1822554"></a>

## testing::internal::ThreadWithParam::GTEST_DISALLOW_COPY_AND_ASSIGN_

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1520 · prototype

```
testing::internal::ThreadWithParam::GTEST_DISALLOW_COPY_AND_ASSIGN_(ThreadWithParam)
```

[Одноимённые определения макроса](macros.md#macro-606)

<a id="sym-1822555"></a>

## testing::internal::ThreadLocal::ThreadLocal

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1553 · function

```
testing::internal::ThreadLocal::ThreadLocal()
```

AST · строки 1553–1553

```
1553 Инициализирует — : default_factory_(new DefaultValueHolderFactory())
1553 Пустое тело функции.
```

<a id="sym-1822556"></a>

## testing::internal::ThreadLocal::ThreadLocal

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1554 · function

```
testing::internal::ThreadLocal::ThreadLocal(const T & value)
```

AST · строки 1554–1555

```
1555 Инициализирует — : default_factory_(new InstanceValueHolderFactory(value))
1555 Пустое тело функции.
```

<a id="sym-1822557"></a>

## testing::internal::ThreadLocal::~ThreadLocal

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1557 · function

```
testing::internal::ThreadLocal::~ThreadLocal()
```

Передаёт управление ThreadLocalRegistry::OnThreadLocalDestroyed с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 1557–1557

```
1557 Вызывает ThreadLocalRegistry::OnThreadLocalDestroyed(this)
```

<a id="sym-1822558"></a>

## testing::internal::ThreadLocal::pointer

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1559 · function

```
T * testing::internal::ThreadLocal::pointer()
```

Возвращает результат GetOrCreateValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1559–1559

```
1559 Возвращает GetOrCreateValue()
```

<a id="sym-1822559"></a>

## testing::internal::ThreadLocal::pointer

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1560 · function

```
const T * testing::internal::ThreadLocal::pointer() const
```

Возвращает результат GetOrCreateValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1560–1560

```
1560 Возвращает GetOrCreateValue()
```

<a id="sym-1822560"></a>

## testing::internal::ThreadLocal::get

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1561 · function

```
const T & testing::internal::ThreadLocal::get() const
```

Границы Ctags · строки 1561–1561

```
1561 Возвращает *pointer()
```

<a id="sym-1822561"></a>

## testing::internal::ThreadLocal::set

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1562 · function

```
void testing::internal::ThreadLocal::set(const T & value)
```

AST · строки 1562–1562

```
1562 Записывает в *pointer() значение value
```

<a id="sym-1822562"></a>

## testing::internal::ThreadLocal::ValueHolder::ValueHolder

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1569 · function

```
testing::internal::ThreadLocal::ValueHolder::ValueHolder()
```

AST · строки 1569–1569

```
1569 Инициализирует — : value_()
1569 Пустое тело функции.
```

<a id="sym-1822563"></a>

## testing::internal::ThreadLocal::ValueHolder::ValueHolder

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1570 · function

```
testing::internal::ThreadLocal::ValueHolder::ValueHolder(const T & value)
```

AST · строки 1570–1570

```
1570 Инициализирует — : value_(value)
1570 Пустое тело функции.
```

<a id="sym-1822564"></a>

## testing::internal::ThreadLocal::ValueHolder::pointer

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1572 · function

```
T * testing::internal::ThreadLocal::ValueHolder::pointer()
```

Применяет унарный оператор & к value_ и возвращает результат.

AST · строки 1572–1572

```
1572 Возвращает &value_
```

<a id="sym-1822565"></a>

## testing::internal::ThreadLocal::ValueHolder::GTEST_DISALLOW_COPY_AND_ASSIGN_

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1576 · prototype

```
testing::internal::ThreadLocal::ValueHolder::GTEST_DISALLOW_COPY_AND_ASSIGN_(ValueHolder)
```

[Одноимённые определения макроса](macros.md#macro-606)

<a id="sym-1822566"></a>

## testing::internal::ThreadLocal::GetOrCreateValue

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1580 · function

```
T * testing::internal::ThreadLocal::GetOrCreateValue() const
```

AST · строки 1580–1583

```
1581 Возвращает static_cast<ValueHolder*>( ThreadLocalRegistry::GetValueOnCurrentThread(this))->pointer()
```

<a id="sym-1822567"></a>

## testing::internal::ThreadLocal::NewValueForCurrentThread

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1585 · function

```
ThreadLocalValueHolderBase * testing::internal::ThreadLocal::NewValueForCurrentThread() const
```

Возвращает результат default_factory_->MakeNewHolder без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1585–1587

```
1586 Возвращает default_factory_->MakeNewHolder()
```

<a id="sym-1822568"></a>

## testing::internal::ThreadLocal::ValueHolderFactory::ValueHolderFactory

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1591 · function

```
testing::internal::ThreadLocal::ValueHolderFactory::ValueHolderFactory()
```

AST · строки 1591–1591

```
1591 Пустое тело функции.
```

<a id="sym-1822569"></a>

## testing::internal::ThreadLocal::ValueHolderFactory::~ValueHolderFactory

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1592 · function

```
testing::internal::ThreadLocal::ValueHolderFactory::~ValueHolderFactory()
```

AST · строки 1592–1592

```
1592 Пустое тело функции.
```

<a id="sym-1822570"></a>

## testing::internal::ThreadLocal::ValueHolderFactory::MakeNewHolder

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1593 · prototype

```
ValueHolder * testing::internal::ThreadLocal::ValueHolderFactory::MakeNewHolder() const
```

Явное объявление · строки 1593–1593

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1822571"></a>

## testing::internal::ThreadLocal::ValueHolderFactory::GTEST_DISALLOW_COPY_AND_ASSIGN_

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1596 · prototype

```
testing::internal::ThreadLocal::ValueHolderFactory::GTEST_DISALLOW_COPY_AND_ASSIGN_(ValueHolderFactory)
```

[Одноимённые определения макроса](macros.md#macro-606)

<a id="sym-1822572"></a>

## testing::internal::ThreadLocal::DefaultValueHolderFactory::DefaultValueHolderFactory

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1601 · function

```
testing::internal::ThreadLocal::DefaultValueHolderFactory::DefaultValueHolderFactory()
```

AST · строки 1601–1601

```
1601 Пустое тело функции.
```

<a id="sym-1822573"></a>

## testing::internal::ThreadLocal::DefaultValueHolderFactory::MakeNewHolder

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1602 · function

```
ValueHolder * testing::internal::ThreadLocal::DefaultValueHolderFactory::MakeNewHolder() const
```

AST · строки 1602–1602

```
1602 Возвращает new ValueHolder()
```

<a id="sym-1822574"></a>

## testing::internal::ThreadLocal::DefaultValueHolderFactory::GTEST_DISALLOW_COPY_AND_ASSIGN_

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1605 · prototype

```
testing::internal::ThreadLocal::DefaultValueHolderFactory::GTEST_DISALLOW_COPY_AND_ASSIGN_(DefaultValueHolderFactory)
```

[Одноимённые определения макроса](macros.md#macro-606)

<a id="sym-1822575"></a>

## testing::internal::ThreadLocal::InstanceValueHolderFactory::InstanceValueHolderFactory

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1610 · function

```
testing::internal::ThreadLocal::InstanceValueHolderFactory::InstanceValueHolderFactory(const T & value)
```

AST · строки 1610–1610

```
1610 Инициализирует — : value_(value)
1610 Пустое тело функции.
```

<a id="sym-1822576"></a>

## testing::internal::ThreadLocal::InstanceValueHolderFactory::MakeNewHolder

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1611 · function

```
ValueHolder * testing::internal::ThreadLocal::InstanceValueHolderFactory::MakeNewHolder() const
```

AST · строки 1611–1613

```
1612 Возвращает new ValueHolder(value_)
```

<a id="sym-1822577"></a>

## testing::internal::ThreadLocal::InstanceValueHolderFactory::GTEST_DISALLOW_COPY_AND_ASSIGN_

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1618 · prototype

```
testing::internal::ThreadLocal::InstanceValueHolderFactory::GTEST_DISALLOW_COPY_AND_ASSIGN_(InstanceValueHolderFactory)
```

[Одноимённые определения макроса](macros.md#macro-606)

<a id="sym-1822578"></a>

## testing::internal::ThreadLocal::GTEST_DISALLOW_COPY_AND_ASSIGN_

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1623 · prototype

```
testing::internal::ThreadLocal::GTEST_DISALLOW_COPY_AND_ASSIGN_(ThreadLocal)
```

[Одноимённые определения макроса](macros.md#macro-606)

<a id="sym-1822579"></a>

## testing::internal::MutexBase::Lock

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1632 · function

```
void testing::internal::MutexBase::Lock()
```

AST · строки 1632–1636

```
1633 Вызывает GTEST_CHECK_POSIX_SUCCESS_(pthread_mutex_lock(&mutex_))
1634 Записывает в owner_ значение pthread_self()
1635 Записывает в has_owner_ значение true
```

<a id="sym-1822580"></a>

## testing::internal::MutexBase::Unlock

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1639 · function

```
void testing::internal::MutexBase::Unlock()
```

AST · строки 1639–1646

```
1644 Записывает в has_owner_ значение false
1645 Вызывает GTEST_CHECK_POSIX_SUCCESS_(pthread_mutex_unlock(&mutex_))
```

<a id="sym-1822581"></a>

## testing::internal::MutexBase::AssertHeld

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1650 · function

```
void testing::internal::MutexBase::AssertHeld() const
```

AST · строки 1650–1653

```
1651 Операция — GTEST_CHECK_(has_owner_ && pthread_equal(owner_, pthread_self())) << "The current thread is not holding the mutex @" << this
```

<a id="sym-1822582"></a>

## testing::internal::Mutex::Mutex

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1689 · function

```
testing::internal::Mutex::Mutex()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef GTEST_INCLUDE_GTEST_INTERNAL_GTEST_PORT_H_
#if GTEST_IS_THREADSAFE
#if GTEST_HAS_MUTEX_AND_THREAD_LOCAL_ → #elif GTEST_OS_WINDOWS && !GTEST_OS_WINDOWS_PHONE && !GTEST_OS_WINDOWS_RT → #elif GTEST_HAS_PTHREAD
```

AST · строки 1689–1692

```
1690 Вызывает GTEST_CHECK_POSIX_SUCCESS_(pthread_mutex_init(&mutex_, nullptr))
1691 Записывает в has_owner_ значение false
```

<a id="sym-1822583"></a>

## testing::internal::Mutex::~Mutex

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1693 · function

```
testing::internal::Mutex::~Mutex()
```

AST · строки 1693–1695

```
1694 Вызывает GTEST_CHECK_POSIX_SUCCESS_(pthread_mutex_destroy(&mutex_))
```

<a id="sym-1822584"></a>

## testing::internal::Mutex::GTEST_DISALLOW_COPY_AND_ASSIGN_

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1698 · prototype

```
testing::internal::Mutex::GTEST_DISALLOW_COPY_AND_ASSIGN_(Mutex)
```

[Одноимённые определения макроса](macros.md#macro-606)

<a id="sym-1822585"></a>

## testing::internal::GTestMutexLock::GTestMutexLock

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1708 · function

```
testing::internal::GTestMutexLock::GTestMutexLock(MutexBase * mutex)
```

AST · строки 1708–1709

```
1709 Инициализирует — : mutex_(mutex)
1709 Вызывает mutex_->Lock()
```

<a id="sym-1822586"></a>

## testing::internal::GTestMutexLock::~GTestMutexLock

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1711 · function

```
testing::internal::GTestMutexLock::~GTestMutexLock()
```

Передаёт управление mutex_->Unlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1711–1711

```
1711 Вызывает mutex_->Unlock()
```

<a id="sym-1822587"></a>

## testing::internal::GTestMutexLock::GTEST_DISALLOW_COPY_AND_ASSIGN_

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1716 · prototype

```
testing::internal::GTestMutexLock::GTEST_DISALLOW_COPY_AND_ASSIGN_(GTestMutexLock)
```

[Одноимённые определения макроса](macros.md#macro-606)

<a id="sym-1822588"></a>

## testing::internal::ThreadLocalValueHolderBase::~ThreadLocalValueHolderBase

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1729 · function

```
testing::internal::ThreadLocalValueHolderBase::~ThreadLocalValueHolderBase()
```

AST · строки 1729–1729

```
1729 Пустое тело функции.
```

<a id="sym-1822589"></a>

## testing::internal::DeleteThreadLocalValue

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1734 · function

```
void testing::internal::DeleteThreadLocalValue(void * value_holder)
```

AST · строки 1734–1736

```
1735 Операция — delete static_cast<ThreadLocalValueHolderBase*>(value_holder)
```

<a id="sym-1822590"></a>

## testing::internal::ThreadLocal::ThreadLocal

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1742 · function

```
testing::internal::ThreadLocal::ThreadLocal()
```

AST · строки 1742–1743

```
1743 Инициализирует — : key_(CreateKey()), default_factory_(new DefaultValueHolderFactory())
1743 Пустое тело функции.
```

<a id="sym-1822591"></a>

## testing::internal::ThreadLocal::ThreadLocal

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1744 · function

```
testing::internal::ThreadLocal::ThreadLocal(const T & value)
```

AST · строки 1744–1746

```
1745 Инициализирует — : key_(CreateKey()), default_factory_(new InstanceValueHolderFactory(value))
1746 Пустое тело функции.
```

<a id="sym-1822592"></a>

## testing::internal::ThreadLocal::~ThreadLocal

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1748 · function

```
testing::internal::ThreadLocal::~ThreadLocal()
```

AST · строки 1748–1755

```
1750 Вызывает DeleteThreadLocalValue(pthread_getspecific(key_))
1754 Вызывает GTEST_CHECK_POSIX_SUCCESS_(pthread_key_delete(key_))
```

<a id="sym-1822593"></a>

## testing::internal::ThreadLocal::pointer

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1757 · function

```
T * testing::internal::ThreadLocal::pointer()
```

Возвращает результат GetOrCreateValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1757–1757

```
1757 Возвращает GetOrCreateValue()
```

<a id="sym-1822594"></a>

## testing::internal::ThreadLocal::pointer

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1758 · function

```
const T * testing::internal::ThreadLocal::pointer() const
```

Возвращает результат GetOrCreateValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1758–1758

```
1758 Возвращает GetOrCreateValue()
```

<a id="sym-1822595"></a>

## testing::internal::ThreadLocal::get

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1759 · function

```
const T & testing::internal::ThreadLocal::get() const
```

Границы Ctags · строки 1759–1759

```
1759 Возвращает *pointer()
```

<a id="sym-1822596"></a>

## testing::internal::ThreadLocal::set

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1760 · function

```
void testing::internal::ThreadLocal::set(const T & value)
```

AST · строки 1760–1760

```
1760 Записывает в *pointer() значение value
```

<a id="sym-1822597"></a>

## testing::internal::ThreadLocal::ValueHolder::ValueHolder

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1766 · function

```
testing::internal::ThreadLocal::ValueHolder::ValueHolder()
```

AST · строки 1766–1766

```
1766 Инициализирует — : value_()
1766 Пустое тело функции.
```

<a id="sym-1822598"></a>

## testing::internal::ThreadLocal::ValueHolder::ValueHolder

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1767 · function

```
testing::internal::ThreadLocal::ValueHolder::ValueHolder(const T & value)
```

AST · строки 1767–1767

```
1767 Инициализирует — : value_(value)
1767 Пустое тело функции.
```

<a id="sym-1822599"></a>

## testing::internal::ThreadLocal::ValueHolder::pointer

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1769 · function

```
T * testing::internal::ThreadLocal::ValueHolder::pointer()
```

Применяет унарный оператор & к value_ и возвращает результат.

AST · строки 1769–1769

```
1769 Возвращает &value_
```

<a id="sym-1822600"></a>

## testing::internal::ThreadLocal::ValueHolder::GTEST_DISALLOW_COPY_AND_ASSIGN_

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1773 · prototype

```
testing::internal::ThreadLocal::ValueHolder::GTEST_DISALLOW_COPY_AND_ASSIGN_(ValueHolder)
```

[Одноимённые определения макроса](macros.md#macro-606)

<a id="sym-1822601"></a>

## testing::internal::ThreadLocal::CreateKey

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1776 · function

```
pthread_key_t testing::internal::ThreadLocal::CreateKey()
```

AST · строки 1776–1783

```
1777 Объявляет — pthread_key_t key;
1780 Вызывает GTEST_CHECK_POSIX_SUCCESS_( pthread_key_create(&key, &DeleteThreadLocalValue))
1782 Возвращает key
```

<a id="sym-1822602"></a>

## testing::internal::ThreadLocal::GetOrCreateValue

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1785 · function

```
T * testing::internal::ThreadLocal::GetOrCreateValue() const
```

AST · строки 1785–1796

```
1786 Объявляет — ThreadLocalValueHolderBase* const holder = static_cast<ThreadLocalValueHolderBase*>(pthread_getspecific(key_));
1788 Если (holder != nullptr)
1789   Возвращает CheckedDowncastToActualType<ValueHolder>(holder)->pointer()
1792 Объявляет — ValueHolder* const new_holder = default_factory_->MakeNewHolder();
1793 Объявляет — ThreadLocalValueHolderBase* const holder_base = new_holder;
1794 Вызывает GTEST_CHECK_POSIX_SUCCESS_(pthread_setspecific(key_, holder_base))
1795 Возвращает new_holder->pointer()
```

<a id="sym-1822603"></a>

## testing::internal::ThreadLocal::ValueHolderFactory::ValueHolderFactory

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1800 · function

```
testing::internal::ThreadLocal::ValueHolderFactory::ValueHolderFactory()
```

AST · строки 1800–1800

```
1800 Пустое тело функции.
```

<a id="sym-1822604"></a>

## testing::internal::ThreadLocal::ValueHolderFactory::~ValueHolderFactory

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1801 · function

```
testing::internal::ThreadLocal::ValueHolderFactory::~ValueHolderFactory()
```

AST · строки 1801–1801

```
1801 Пустое тело функции.
```

<a id="sym-1822605"></a>

## testing::internal::ThreadLocal::ValueHolderFactory::MakeNewHolder

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1802 · prototype

```
ValueHolder * testing::internal::ThreadLocal::ValueHolderFactory::MakeNewHolder() const
```

Явное объявление · строки 1802–1802

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1822606"></a>

## testing::internal::ThreadLocal::ValueHolderFactory::GTEST_DISALLOW_COPY_AND_ASSIGN_

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1805 · prototype

```
testing::internal::ThreadLocal::ValueHolderFactory::GTEST_DISALLOW_COPY_AND_ASSIGN_(ValueHolderFactory)
```

[Одноимённые определения макроса](macros.md#macro-606)

<a id="sym-1822607"></a>

## testing::internal::ThreadLocal::DefaultValueHolderFactory::DefaultValueHolderFactory

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1810 · function

```
testing::internal::ThreadLocal::DefaultValueHolderFactory::DefaultValueHolderFactory()
```

AST · строки 1810–1810

```
1810 Пустое тело функции.
```

<a id="sym-1822608"></a>

## testing::internal::ThreadLocal::DefaultValueHolderFactory::MakeNewHolder

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1811 · function

```
ValueHolder * testing::internal::ThreadLocal::DefaultValueHolderFactory::MakeNewHolder() const
```

AST · строки 1811–1811

```
1811 Возвращает new ValueHolder()
```

<a id="sym-1822609"></a>

## testing::internal::ThreadLocal::DefaultValueHolderFactory::GTEST_DISALLOW_COPY_AND_ASSIGN_

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1814 · prototype

```
testing::internal::ThreadLocal::DefaultValueHolderFactory::GTEST_DISALLOW_COPY_AND_ASSIGN_(DefaultValueHolderFactory)
```

[Одноимённые определения макроса](macros.md#macro-606)

<a id="sym-1822610"></a>

## testing::internal::ThreadLocal::InstanceValueHolderFactory::InstanceValueHolderFactory

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1819 · function

```
testing::internal::ThreadLocal::InstanceValueHolderFactory::InstanceValueHolderFactory(const T & value)
```

AST · строки 1819–1819

```
1819 Инициализирует — : value_(value)
1819 Пустое тело функции.
```

<a id="sym-1822611"></a>

## testing::internal::ThreadLocal::InstanceValueHolderFactory::MakeNewHolder

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1820 · function

```
ValueHolder * testing::internal::ThreadLocal::InstanceValueHolderFactory::MakeNewHolder() const
```

AST · строки 1820–1822

```
1821 Возвращает new ValueHolder(value_)
```

<a id="sym-1822612"></a>

## testing::internal::ThreadLocal::InstanceValueHolderFactory::GTEST_DISALLOW_COPY_AND_ASSIGN_

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1827 · prototype

```
testing::internal::ThreadLocal::InstanceValueHolderFactory::GTEST_DISALLOW_COPY_AND_ASSIGN_(InstanceValueHolderFactory)
```

[Одноимённые определения макроса](macros.md#macro-606)

<a id="sym-1822613"></a>

## testing::internal::ThreadLocal::GTEST_DISALLOW_COPY_AND_ASSIGN_

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1834 · prototype

```
testing::internal::ThreadLocal::GTEST_DISALLOW_COPY_AND_ASSIGN_(ThreadLocal)
```

[Одноимённые определения макроса](macros.md#macro-606)

<a id="sym-1822614"></a>

## testing::internal::Mutex::Mutex

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1848 · function

```
testing::internal::Mutex::Mutex()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef GTEST_INCLUDE_GTEST_INTERNAL_GTEST_PORT_H_
#if GTEST_IS_THREADSAFE → #else // GTEST_IS_THREADSAFE
```

AST · строки 1848–1848

```
1848 Пустое тело функции.
```

<a id="sym-1822615"></a>

## testing::internal::Mutex::Lock

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1849 · function

```
void testing::internal::Mutex::Lock()
```

AST · строки 1849–1849

```
1849 Пустое тело функции.
```

<a id="sym-1822616"></a>

## testing::internal::Mutex::Unlock

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1850 · function

```
void testing::internal::Mutex::Unlock()
```

AST · строки 1850–1850

```
1850 Пустое тело функции.
```

<a id="sym-1822617"></a>

## testing::internal::Mutex::AssertHeld

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1851 · function

```
void testing::internal::Mutex::AssertHeld() const
```

AST · строки 1851–1851

```
1851 Пустое тело функции.
```

<a id="sym-1822618"></a>

## testing::internal::GTestMutexLock::GTestMutexLock

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1866 · function

```
testing::internal::GTestMutexLock::GTestMutexLock(Mutex *)
```

AST · строки 1866–1866

```
1866 Пустое тело функции.
```

<a id="sym-1822619"></a>

## testing::internal::ThreadLocal::ThreadLocal

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1874 · function

```
testing::internal::ThreadLocal::ThreadLocal()
```

AST · строки 1874–1874

```
1874 Инициализирует — : value_()
1874 Пустое тело функции.
```

<a id="sym-1822620"></a>

## testing::internal::ThreadLocal::ThreadLocal

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1875 · function

```
testing::internal::ThreadLocal::ThreadLocal(const T & value)
```

AST · строки 1875–1875

```
1875 Инициализирует — : value_(value)
1875 Пустое тело функции.
```

<a id="sym-1822621"></a>

## testing::internal::ThreadLocal::pointer

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1876 · function

```
T * testing::internal::ThreadLocal::pointer()
```

Применяет унарный оператор & к value_ и возвращает результат.

AST · строки 1876–1876

```
1876 Возвращает &value_
```

<a id="sym-1822622"></a>

## testing::internal::ThreadLocal::pointer

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1877 · function

```
const T * testing::internal::ThreadLocal::pointer() const
```

Применяет унарный оператор & к value_ и возвращает результат.

AST · строки 1877–1877

```
1877 Возвращает &value_
```

<a id="sym-1822623"></a>

## testing::internal::ThreadLocal::get

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1878 · function

```
const T & testing::internal::ThreadLocal::get() const
```

Границы Ctags · строки 1878–1878

```
1878 Возвращает value_
```

<a id="sym-1822624"></a>

## testing::internal::ThreadLocal::set

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1879 · function

```
void testing::internal::ThreadLocal::set(const T & value)
```

Выполняет присваивание value_ из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1879–1879

```
1879 Записывает в value_ значение value
```

<a id="sym-1822625"></a>

## testing::internal::GetThreadCount

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1888 · prototype

```
GTEST_API_ size_t testing::internal::GetThreadCount()
```

Комментарий исходника

```
Returns the number of threads running in the process, or 0 to indicate that
we cannot detect it.
```

<a id="sym-1822626"></a>

## testing::internal::IsAlpha

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1911 · function

```
bool testing::internal::IsAlpha(char ch)
```

AST · строки 1911–1913

```
1912 Возвращает isalpha(static_cast<unsigned char>(ch)) != 0
```

<a id="sym-1822627"></a>

## testing::internal::IsAlNum

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1914 · function

```
bool testing::internal::IsAlNum(char ch)
```

AST · строки 1914–1916

```
1915 Возвращает isalnum(static_cast<unsigned char>(ch)) != 0
```

<a id="sym-1822628"></a>

## testing::internal::IsDigit

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1917 · function

```
bool testing::internal::IsDigit(char ch)
```

AST · строки 1917–1919

```
1918 Возвращает isdigit(static_cast<unsigned char>(ch)) != 0
```

<a id="sym-1822629"></a>

## testing::internal::IsLower

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1920 · function

```
bool testing::internal::IsLower(char ch)
```

AST · строки 1920–1922

```
1921 Возвращает islower(static_cast<unsigned char>(ch)) != 0
```

<a id="sym-1822630"></a>

## testing::internal::IsSpace

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1923 · function

```
bool testing::internal::IsSpace(char ch)
```

AST · строки 1923–1925

```
1924 Возвращает isspace(static_cast<unsigned char>(ch)) != 0
```

<a id="sym-1822631"></a>

## testing::internal::IsUpper

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1926 · function

```
bool testing::internal::IsUpper(char ch)
```

AST · строки 1926–1928

```
1927 Возвращает isupper(static_cast<unsigned char>(ch)) != 0
```

<a id="sym-1822632"></a>

## testing::internal::IsXDigit

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1929 · function

```
bool testing::internal::IsXDigit(char ch)
```

AST · строки 1929–1931

```
1930 Возвращает isxdigit(static_cast<unsigned char>(ch)) != 0
```

<a id="sym-1822633"></a>

## testing::internal::IsXDigit

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1932 · function

```
bool testing::internal::IsXDigit(wchar_t ch)
```

AST · строки 1932–1935

```
1933 Объявляет — const unsigned char low_byte = static_cast<unsigned char>(ch);
1934 Возвращает ch == low_byte && isxdigit(low_byte) != 0
```

<a id="sym-1822634"></a>

## testing::internal::ToLower

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1937 · function

```
char testing::internal::ToLower(char ch)
```

AST · строки 1937–1939

```
1938 Возвращает static_cast<char>(tolower(static_cast<unsigned char>(ch)))
```

<a id="sym-1822635"></a>

## testing::internal::ToUpper

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1940 · function

```
char testing::internal::ToUpper(char ch)
```

AST · строки 1940–1942

```
1941 Возвращает static_cast<char>(toupper(static_cast<unsigned char>(ch)))
```

<a id="sym-1822636"></a>

## testing::internal::StripTrailingSpaces

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1944 · function

```
std::string testing::internal::StripTrailingSpaces(std::string str)
```

AST · строки 1944–1949

```
1945 Объявляет — std::string::iterator it = str.end();
1946 Цикл с условием — while (it != str.begin() && IsSpace(*--it))
1947   Записывает в it значение str.erase(it)
1948 Возвращает str
```

<a id="sym-1822637"></a>

## testing::internal::posix::IsATTY

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1966 · function

```
int testing::internal::posix::IsATTY(int fd)
```

Возвращает результат isatty с аргументами fd. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1966–1966

```
1966 Возвращает isatty(fd)
```

<a id="sym-1822638"></a>

## testing::internal::posix::StrCaseCmp

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1967 · function

```
int testing::internal::posix::StrCaseCmp(const char * s1,const char * s2)
```

Возвращает результат stricmp с аргументами s1, s2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1967–1969

```
1968 Возвращает stricmp(s1, s2)
```

<a id="sym-1822639"></a>

## testing::internal::posix::StrDup

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1970 · function

```
char * testing::internal::posix::StrDup(const char * src)
```

Возвращает результат strdup с аргументами src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1970–1970

```
1970 Возвращает strdup(src)
```

<a id="sym-1822640"></a>

## testing::internal::posix::IsATTY

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1973 · function

```
int testing::internal::posix::IsATTY(int)
```

AST · строки 1973–1973

```
1973 Возвращает 0
```

<a id="sym-1822641"></a>

## testing::internal::posix::IsATTY

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1975 · function

```
int testing::internal::posix::IsATTY(int fd)
```

Возвращает результат _isatty с аргументами fd. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1975–1975

```
1975 Возвращает _isatty(fd)
```

<a id="sym-1822642"></a>

## testing::internal::posix::StrCaseCmp

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1977 · function

```
int testing::internal::posix::StrCaseCmp(const char * s1,const char * s2)
```

Возвращает результат _stricmp с аргументами s1, s2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1977–1979

```
1978 Возвращает _stricmp(s1, s2)
```

<a id="sym-1822643"></a>

## testing::internal::posix::StrDup

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1980 · function

```
char * testing::internal::posix::StrDup(const char * src)
```

Возвращает результат _strdup с аргументами src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1980–1980

```
1980 Возвращает _strdup(src)
```

<a id="sym-1822644"></a>

## testing::internal::posix::FileNo

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1984 · function

```
int testing::internal::posix::FileNo(FILE * file)
```

AST · строки 1984–1984

```
1984 Возвращает reinterpret_cast<int>(_fileno(file))
```

<a id="sym-1822645"></a>

## testing::internal::posix::FileNo

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1988 · function

```
int testing::internal::posix::FileNo(FILE * file)
```

Возвращает результат _fileno с аргументами file. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1988–1988

```
1988 Возвращает _fileno(file)
```

<a id="sym-1822646"></a>

## testing::internal::posix::Stat

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1989 · function

```
int testing::internal::posix::Stat(const char * path,StatStruct * buf)
```

Возвращает результат _stat с аргументами path, buf. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1989–1989

```
1989 Возвращает _stat(path, buf)
```

<a id="sym-1822647"></a>

## testing::internal::posix::RmDir

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1990 · function

```
int testing::internal::posix::RmDir(const char * dir)
```

Возвращает результат _rmdir с аргументами dir. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1990–1990

```
1990 Возвращает _rmdir(dir)
```

<a id="sym-1822648"></a>

## testing::internal::posix::IsDir

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 1991 · function

```
bool testing::internal::posix::IsDir(const StatStruct & st)
```

AST · строки 1991–1993

```
1992 Возвращает (_S_IFDIR & st.st_mode) != 0
```

<a id="sym-1822649"></a>

## testing::internal::posix::GTEST_DISABLE_MSC_DEPRECATED_PUSH_

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 2014 · function

```
testing::internal::posix::GTEST_DISABLE_MSC_DEPRECATED_PUSH_() const
```

Возвращает результат strncpy с аргументами dest, src, n. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2014–2018

```
2017 Возвращает strncpy(dest, src, n)
```

<a id="sym-1822650"></a>

## testing::internal::posix::ChDir

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 2025 · function

```
int testing::internal::posix::ChDir(const char * dir)
```

Возвращает результат chdir с аргументами dir. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2025–2025

```
2025 Возвращает chdir(dir)
```

<a id="sym-1822651"></a>

## testing::internal::posix::FOpen

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 2027 · function

```
FILE * testing::internal::posix::FOpen(const char * path,const char * mode)
```

Возвращает результат fopen с аргументами path, mode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2027–2029

```
2028 Возвращает fopen(path, mode)
```

<a id="sym-1822652"></a>

## testing::internal::posix::FReopen

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 2031 · function

```
FILE * testing::internal::posix::FReopen(const char * path,const char * mode,FILE * stream)
```

Возвращает результат freopen с аргументами path, mode, stream. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2031–2033

```
2032 Возвращает freopen(path, mode, stream)
```

<a id="sym-1822653"></a>

## testing::internal::posix::FDOpen

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 2034 · function

```
FILE * testing::internal::posix::FDOpen(int fd,const char * mode)
```

Возвращает результат fdopen с аргументами fd, mode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2034–2034

```
2034 Возвращает fdopen(fd, mode)
```

<a id="sym-1822654"></a>

## testing::internal::posix::FClose

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 2036 · function

```
int testing::internal::posix::FClose(FILE * fp)
```

Возвращает результат fclose с аргументами fp. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2036–2036

```
2036 Возвращает fclose(fp)
```

<a id="sym-1822655"></a>

## testing::internal::posix::Read

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 2038 · function

```
int testing::internal::posix::Read(int fd,void * buf,unsigned int count)
```

AST · строки 2038–2040

```
2039 Возвращает static_cast<int>(read(fd, buf, count))
```

<a id="sym-1822656"></a>

## testing::internal::posix::Write

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 2041 · function

```
int testing::internal::posix::Write(int fd,const void * buf,unsigned int count)
```

AST · строки 2041–2043

```
2042 Возвращает static_cast<int>(write(fd, buf, count))
```

<a id="sym-1822657"></a>

## testing::internal::posix::Close

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 2044 · function

```
int testing::internal::posix::Close(int fd)
```

Возвращает результат close с аргументами fd. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2044–2044

```
2044 Возвращает close(fd)
```

<a id="sym-1822658"></a>

## testing::internal::posix::StrError

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 2045 · function

```
const char * testing::internal::posix::StrError(int errnum)
```

Возвращает результат strerror с аргументами errnum. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2045–2045

```
2045 Возвращает strerror(errnum)
```

<a id="sym-1822659"></a>

## testing::internal::posix::GetEnv

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 2047 · function

```
const char * testing::internal::posix::GetEnv(const char * name)
```

AST · строки 2047–2060

```
2048 Ветка препроцессора — #if GTEST_OS_WINDOWS_MOBILE || GTEST_OS_WINDOWS_PHONE || GTEST_OS_WINDOWS_RT
2050   Вызывает static_cast<void>(name)
2051   Возвращает nullptr
2052   Ветка препроцессора — #elif defined(__BORLANDC__) || defined(__SunOS_5_8) || defined(__SunOS_5_9)
2055     Объявляет — const char* const env = getenv(name);
2056     Возвращает (env != nullptr && env[0] != '\0') ? env : nullptr
2057     Ветка препроцессора — #else
2058       Возвращает getenv(name)
```

<a id="sym-1822660"></a>

## testing::internal::posix::GTEST_DISABLE_MSC_DEPRECATED_POP_

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 2062 · prototype

```
testing::internal::posix::GTEST_DISABLE_MSC_DEPRECATED_POP_()
```

[Одноимённые определения макроса](macros.md#macro-603)

<a id="sym-1822661"></a>

## testing::internal::ParseInt32

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 2199 · prototype

```
bool testing::internal::ParseInt32(const Message & src_text,const char * str,Int32 * value)
```

Комментарий исходника

```
Parses 'str' for a 32-bit signed integer.  If successful, writes the result
to *value and returns true; otherwise leaves *value unchanged and returns
false.
```

<a id="sym-1822662"></a>

## testing::internal::BoolFromGTestEnv

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 2203 · prototype

```
bool testing::internal::BoolFromGTestEnv(const char * flag,bool default_val)
```

Комментарий исходника

```
Parses a bool/Int32/string from the environment variable
corresponding to the given Google Test flag.
```

<a id="sym-1822663"></a>

## testing::internal::Int32FromGTestEnv

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 2204 · prototype

```
GTEST_API_ Int32 testing::internal::Int32FromGTestEnv(const char * flag,Int32 default_val)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822664"></a>

## testing::internal::OutputFlagAlsoCheckEnvVar

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 2205 · prototype

```
std::string testing::internal::OutputFlagAlsoCheckEnvVar()
```

Реализация для этой записи пока не установлена.

<a id="sym-1822665"></a>

## testing::internal::StringFromGTestEnv

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-port.h, строка 2206 · prototype

```
const char * testing::internal::StringFromGTestEnv(const char * flag,const char * default_val)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822666"></a>

## testing::internal::String::CloneCString

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-string.h, строка 69 · prototype

```
const char * testing::internal::String::CloneCString(const char * c_str)
```

Комментарий исходника

```
Clones a 0-terminated C string, allocating memory using new.  The
caller is responsible for deleting the return value using
delete[].  Returns the cloned string, or NULL if the input is
NULL.

This is different from strdup() in string.h, which allocates
memory using malloc().
```

<a id="sym-1822667"></a>

## testing::internal::String::AnsiToUtf16

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-string.h, строка 84 · prototype

```
LPCWSTR testing::internal::String::AnsiToUtf16(const char * c_str)
```

Комментарий исходника

```
Creates a UTF-16 wide string from the given ANSI string, allocating
memory using new. The caller is responsible for deleting the return
value using delete[]. Returns the wide string, or NULL if the
input is NULL.

The wide string is created using the ANSI codepage (CP_ACP) to
match the behaviour of the ANSI versions of Win32 calls and the
C runtime.
```

<a id="sym-1822668"></a>

## testing::internal::String::Utf16ToAnsi

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-string.h, строка 94 · prototype

```
const char * testing::internal::String::Utf16ToAnsi(LPCWSTR utf16_str)
```

Комментарий исходника

```
Creates an ANSI string from the given wide string, allocating
memory using new. The caller is responsible for deleting the return
value using delete[]. Returns the ANSI string, or NULL if the
input is NULL.

The returned string is created using the ANSI codepage (CP_ACP) to
match the behaviour of the ANSI versions of Win32 calls and the
C runtime.
```

<a id="sym-1822669"></a>

## testing::internal::String::CStringEquals

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-string.h, строка 103 · prototype

```
bool testing::internal::String::CStringEquals(const char * lhs,const char * rhs)
```

Комментарий исходника

```
Compares two C strings.  Returns true if and only if they have the same
content.

Unlike strcmp(), this function can handle NULL argument(s).  A
NULL C string is considered different to any non-NULL C string,
including the empty string.
```

<a id="sym-1822670"></a>

## testing::internal::String::ShowWideCString

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-string.h, строка 109 · prototype

```
std::string testing::internal::String::ShowWideCString(const wchar_t * wide_c_str)
```

Комментарий исходника

```
Converts a wide C string to a String using the UTF-8 encoding.
NULL will be converted to "(null)".  If an error occurred during
the conversion, "(failed to convert from wide string)" is
returned.
```

<a id="sym-1822671"></a>

## testing::internal::String::WideCStringEquals

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-string.h, строка 117 · prototype

```
bool testing::internal::String::WideCStringEquals(const wchar_t * lhs,const wchar_t * rhs)
```

Комментарий исходника

```
Compares two wide C strings.  Returns true if and only if they have the
same content.

Unlike wcscmp(), this function can handle NULL argument(s).  A
NULL C string is considered different to any non-NULL C string,
including the empty string.
```

<a id="sym-1822672"></a>

## testing::internal::String::CaseInsensitiveCStringEquals

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-string.h, строка 125 · prototype

```
bool testing::internal::String::CaseInsensitiveCStringEquals(const char * lhs,const char * rhs)
```

Комментарий исходника

```
Compares two C strings, ignoring case.  Returns true if and only if
they have the same content.

Unlike strcasecmp(), this function can handle NULL argument(s).
A NULL C string is considered different to any non-NULL C string,
including the empty string.
```

<a id="sym-1822673"></a>

## testing::internal::String::CaseInsensitiveWideCStringEquals

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-string.h, строка 140 · prototype

```
bool testing::internal::String::CaseInsensitiveWideCStringEquals(const wchar_t * lhs,const wchar_t * rhs)
```

Комментарий исходника

```
Compares two wide C strings, ignoring case.  Returns true if and only if
they have the same content.

Unlike wcscasecmp(), this function can handle NULL argument(s).
A NULL C string is considered different to any non-NULL wide C string,
including the empty string.
NB: The implementations on different platforms slightly differ.
On windows, this method uses _wcsicmp which compares according to LC_CTYPE
environment variable. On GNU platform this method uses wcscasecmp
which compares according to LC_CTYPE category of the current locale.
On MacOS X, it uses towlower, which also uses LC_CTYPE category of the
current locale.
```

<a id="sym-1822674"></a>

## testing::internal::String::EndsWithCaseInsensitive

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-string.h, строка 145 · prototype

```
bool testing::internal::String::EndsWithCaseInsensitive(const std::string & str,const std::string & suffix)
```

Комментарий исходника

```
Returns true if and only if the given string ends with the given suffix,
ignoring case. Any string is considered to end with an empty suffix.
```

<a id="sym-1822675"></a>

## testing::internal::String::FormatIntWidth2

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-string.h, строка 149 · prototype

```
std::string testing::internal::String::FormatIntWidth2(int value)
```

Комментарий исходника

```
Formats an int value as "%02d".
```

<a id="sym-1822676"></a>

## testing::internal::String::FormatHexInt

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-string.h, строка 152 · prototype

```
std::string testing::internal::String::FormatHexInt(int value)
```

Комментарий исходника

```
Formats an int value as "%X".
```

<a id="sym-1822677"></a>

## testing::internal::String::FormatHexUInt32

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-string.h, строка 155 · prototype

```
std::string testing::internal::String::FormatHexUInt32(UInt32 value)
```

Комментарий исходника

```
Formats an int value as "%X".
```

<a id="sym-1822678"></a>

## testing::internal::String::FormatByte

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-string.h, строка 158 · prototype

```
std::string testing::internal::String::FormatByte(unsigned char value)
```

Комментарий исходника

```
Formats a byte as "%02X".
```

<a id="sym-1822679"></a>

## testing::internal::String::String

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-string.h, строка 161 · prototype

```
testing::internal::String::String()
```

Вхождение вызова · строки 161–161

```
161 В теле другой функции вызывается String(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1822680"></a>

## testing::internal::StringStreamToString

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-string.h, строка 166 · prototype

```
GTEST_API_ std::string testing::internal::StringStreamToString(::std::stringstream * stream)
```

Комментарий исходника

```
Gets the content of the stringstream's buffer as an std::string.  Each '\0'
character in the buffer is replaced with "\\0".
```

<a id="sym-1822681"></a>

## std::tr1::tuple::tuple

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-tuple.h, строка 207 · function

```
std::tr1::tuple::tuple()
```

AST · строки 207–207

```
207 Пустое тело функции.
```

<a id="sym-1822682"></a>

## std::tr1::tuple::tuple

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-tuple.h, строка 208 · function

```
std::tr1::tuple::tuple(const tuple &)
```

AST · строки 208–208

```
208 Пустое тело функции.
```

<a id="sym-1822683"></a>

## std::tr1::tuple::operator =

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-tuple.h, строка 209 · function

```
tuple & std::tr1::tuple::operator =(const tuple &)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 209–209

```
209 Возвращает *this
```

<a id="sym-1822684"></a>

## std::tr1::GTEST_1_TUPLE_

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-tuple.h, строка 213 · function

```
meta:class std::tr1::GTEST_1_TUPLE_(T)
```

[Одноимённые определения макроса](macros.md#macro-597)

<a id="sym-1822685"></a>

## testing::internal::CanonicalizeForStdLibVersioning

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-type-util.h, строка 64 · function

```
std::string testing::internal::CanonicalizeForStdLibVersioning(std::string s)
```

AST · строки 64–74

```
65 Объявляет — static const char prefix[] = "std::__";
66 Если (s.compare(0, strlen(prefix), prefix) == 0)
67   Объявляет — std::string::size_type end = s.find("::", strlen(prefix));
68   Если (end != s.npos)
70     Вызывает s.erase(strlen("std"), end - strlen("std"))
73 Возвращает s
```

<a id="sym-1822686"></a>

## testing::internal::GetTypeName

Source/ThirdParty/GoogleTest/include/gtest/internal/gtest-type-util.h, строка 80 · function

```
std::string testing::internal::GetTypeName()
```

AST · строки 80–104

```
81 Ветка препроцессора — # if GTEST_HAS_RTTI
83   Объявляет — const char* const name = typeid(T).name();
84   Ветка препроцессора — # if GTEST_HAS_CXXABI_H_ || defined(__HP_aCC)
85     Объявляет — int status = 0;
88     Ветка препроцессора — # if GTEST_HAS_CXXABI_H_
89       Объявляет — using abi::__cxa_demangle;
91     Объявляет — char* const readable_name = __cxa_demangle(name, nullptr, nullptr, &status);
92     Объявляет — const std::string name_str(status == 0 ? readable_name : name);
93     Вызывает free(readable_name)
94     Возвращает CanonicalizeForStdLibVersioning(name_str)
95     Ветка препроцессора — # else
96       Возвращает name
99   Ветка препроцессора — # else
101     Возвращает "<type>"
```

<a id="sym-1822687"></a>

## HapMaxEncodedLength

Source/ThirdParty/HAPMedia/HAPLib/include/hap.h, строка 76 · prototype

```
unsigned long HapMaxEncodedLength(unsigned int count,unsigned long * lengths,unsigned int * textureFormats,unsigned int * chunkCounts)
```

Комментарий исходника

```
Returns the maximum size of an output buffer for a frame composed of one or more textures, or returns 0 on error.
count is the number of textures (1 or 2) and matches the number of values in the array arguments
lengths is an array of input texture lengths in bytes
textureFormats is an array of HapTextureFormats
chunkCounts is an array of chunk counts (1 or more)
```

<a id="sym-1822688"></a>

## HapEncode

Source/ThirdParty/HAPMedia/HAPLib/include/hap.h, строка 98 · prototype

```
unsigned int HapEncode(unsigned int count,const void ** inputBuffers,unsigned long * inputBuffersBytes,unsigned int * textureFormats,unsigned int * compressors,unsigned int * chunkCounts,void * outputBuffer,unsigned long outputBufferBytes,unsigned long * outputBufferBytesUsed)
```

Комментарий исходника

```
Encodes one or multiple textures into one Hap frame, or returns an error.

Permitted multiple-texture combinations are:
HapTextureFormat_YCoCg_DXT5 + HapTextureFormat_A_RGTC1

Use HapMaxEncodedLength() to discover the minimal value for outputBufferBytes.
count is the number of textures (1 or 2) and matches the number of values in the array arguments
inputBuffers is an array of count pointers to texture data
inputBufferBytes is an array of texture data lengths in bytes
textureFormats is an array of HapTextureFormats
compressors is an array of HapCompressors
chunkCounts is an array of chunk counts to permit multithreaded decoding (1 or more)
outputBuffer is the destination buffer to receive the encoded frame
outputBufferBytes is the destination buffer's length in bytes
outputBufferBytesUsed will be set to the actual encoded length of the frame on return
```

<a id="sym-1822689"></a>

## HapDecode

Source/ThirdParty/HAPMedia/HAPLib/include/hap.h, строка 132 · prototype

```
unsigned int HapDecode(const void * inputBuffer,unsigned long inputBufferBytes,unsigned int index,HapDecodeCallback callback,void * info,void * outputBuffer,unsigned long outputBufferBytes,unsigned long * outputBufferBytesUsed,unsigned int * outputBufferTextureFormat)
```

Комментарий исходника

```
Decodes a texture from inputBuffer which is a Hap frame.

A frame may contain multiple textures which are to be combined to create the final image. Use HapGetFrameTextureCount()
to discover the number of textures in a frame, and then access each texture by incrementing the index argument to this
function.

If the frame permits multithreaded decoding, callback will be called once for you to invoke a platform-appropriate
mechanism to assign work to threads, and trigger that work by calling the function passed to your callback the number
of times indicated by the count argument, usually from a number of different threads. This callback must not return
until all the work has been completed.

void MyHapDecodeCallback(HapDecodeWorkFunction function, void *p, unsigned int count, void *info)
{
int i;
for (i = 0; i < count; i++) {
// Invoke your multithreading mechanism to cause this function to be called
// on a suitable number of threads.
function(p, i);
}
}
info is an argument for your own use to pass context to the callback.
If the frame does not permit multithreaded decoding, callback will not be called.
If outputBufferBytesUsed is not NULL then it will be set to the decoded length of the output buffer.
outputBufferTextureFormat must be non-NULL, and will be set to one of the HapTextureFormat constants.
```

<a id="sym-1822690"></a>

## HapGetFrameTextureCount

Source/ThirdParty/HAPMedia/HAPLib/include/hap.h, строка 142 · prototype

```
unsigned int HapGetFrameTextureCount(const void * inputBuffer,unsigned long inputBufferBytes,unsigned int * outputTextureCount)
```

Комментарий исходника

```
If this returns HapResult_No_Error then outputTextureCount is set to the count of textures in the frame.
```

<a id="sym-1822691"></a>

## HapGetFrameTextureFormat

Source/ThirdParty/HAPMedia/HAPLib/include/hap.h, строка 147 · prototype

```
unsigned int HapGetFrameTextureFormat(const void * inputBuffer,unsigned long inputBufferBytes,unsigned int index,unsigned int * outputBufferTextureFormat)
```

Комментарий исходника

```
On return sets outputBufferTextureFormat to a HapTextureFormat constant describing the format of the texture at index in the frame.
```

<a id="sym-1822692"></a>

## HapGetFrameTextureChunkCount

Source/ThirdParty/HAPMedia/HAPLib/include/hap.h, строка 152 · prototype

```
unsigned int HapGetFrameTextureChunkCount(const void * inputBuffer,unsigned long inputBufferBytes,unsigned int index,int * chunk_count)
```

Комментарий исходника

```
On return sets chunk_count to the chunk count value of the texture at index in the frame.
```

<a id="sym-1822693"></a>

## snappy_compress

Source/ThirdParty/HAPMedia/SnappyLib/include/snappy-c.h, строка 71 · prototype

```
snappy_status snappy_compress(const char * input,size_t input_length,char * compressed,size_t * compressed_length)
```

Комментарий исходника

```
Takes the data stored in "input[0..input_length-1]" and stores
it in the array pointed to by "compressed".

<compressed_length> signals the space available in "compressed".
If it is not at least equal to "snappy_max_compressed_length(input_length)",
SNAPPY_BUFFER_TOO_SMALL is returned. After successful compression,
<compressed_length> contains the true length of the compressed output,
and SNAPPY_OK is returned.

Example:
  size_t output_length = snappy_max_compressed_length(input_length);
  char* output = (char*)malloc(output_length);
  if (snappy_compress(input, input_length, output, &output_length)
      == SNAPPY_OK) {
    ... Process(output, output_length) ...
  }
  free(output);
```

<a id="sym-1822694"></a>

## snappy_uncompress

Source/ThirdParty/HAPMedia/SnappyLib/include/snappy-c.h, строка 103 · prototype

```
snappy_status snappy_uncompress(const char * compressed,size_t compressed_length,char * uncompressed,size_t * uncompressed_length)
```

Комментарий исходника

```
Given data in "compressed[0..compressed_length-1]" generated by
calling the snappy_compress routine, this routine stores
the uncompressed data to
  uncompressed[0..uncompressed_length-1].
Returns failure (a value not equal to SNAPPY_OK) if the message
is corrupted and could not be decrypted.

<uncompressed_length> signals the space available in "uncompressed".
If it is not at least equal to the value returned by
snappy_uncompressed_length for this stream, SNAPPY_BUFFER_TOO_SMALL
is returned. After successful decompression, <uncompressed_length>
contains the true length of the decompressed output.

Example:
  size_t output_length;
  if (snappy_uncompressed_length(input, input_length, &output_length)
      != SNAPPY_OK) {
    ... fail ...
  }
  char* output = (char*)malloc(output_length);
  if (snappy_uncompress(input, input_length, output, &output_length)
      == SNAPPY_OK) {
    ... Process(output, output_length) ...
  }
  free(output);
```

<a id="sym-1822695"></a>

## snappy_max_compressed_length

Source/ThirdParty/HAPMedia/SnappyLib/include/snappy-c.h, строка 112 · prototype

```
size_t snappy_max_compressed_length(size_t source_length)
```

Комментарий исходника

```
Returns the maximal size of the compressed representation of
input data that is "source_length" bytes in length.
```

<a id="sym-1822696"></a>

## snappy_uncompressed_length

Source/ThirdParty/HAPMedia/SnappyLib/include/snappy-c.h, строка 120 · prototype

```
snappy_status snappy_uncompressed_length(const char * compressed,size_t compressed_length,size_t * result)
```

Комментарий исходника

```
REQUIRES: "compressed[]" was produced by snappy_compress()
Returns SNAPPY_OK and stores the length of the uncompressed data in
*result normally. Returns SNAPPY_INVALID_INPUT on parsing error.
This operation takes O(1) time.
```

<a id="sym-1822697"></a>

## snappy_validate_compressed_buffer

Source/ThirdParty/HAPMedia/SnappyLib/include/snappy-c.h, строка 131 · prototype

```
snappy_status snappy_validate_compressed_buffer(const char * compressed,size_t compressed_length)
```

Комментарий исходника

```
Check if the contents of "compressed[]" can be uncompressed successfully.
Does not return the uncompressed data; if so, returns SNAPPY_OK,
or if not, returns SNAPPY_INVALID_INPUT.
Takes time proportional to compressed_length, but is usually at least a
factor of four faster than actual decompression.
```

<a id="sym-1822698"></a>

## hb_blob_create

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-blob.h, строка 68 · prototype

```
HB_EXTERN hb_blob_t * hb_blob_create(const char * data,unsigned int length,hb_memory_mode_t mode,void * user_data,hb_destroy_func_t destroy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822699"></a>

## hb_blob_create_sub_blob

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-blob.h, строка 81 · prototype

```
HB_EXTERN hb_blob_t * hb_blob_create_sub_blob(hb_blob_t * parent,unsigned int offset,unsigned int length)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822700"></a>

## hb_blob_get_empty

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-blob.h, строка 86 · prototype

```
HB_EXTERN hb_blob_t * hb_blob_get_empty(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822701"></a>

## hb_blob_reference

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-blob.h, строка 89 · prototype

```
HB_EXTERN hb_blob_t * hb_blob_reference(hb_blob_t * blob)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822702"></a>

## hb_blob_destroy

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-blob.h, строка 92 · prototype

```
HB_EXTERN void hb_blob_destroy(hb_blob_t * blob)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822703"></a>

## hb_blob_set_user_data

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-blob.h, строка 95 · prototype

```
HB_EXTERN hb_bool_t hb_blob_set_user_data(hb_blob_t * blob,hb_user_data_key_t * key,void * data,hb_destroy_func_t destroy,hb_bool_t replace)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822704"></a>

## hb_blob_get_user_data

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-blob.h, строка 103 · prototype

```
HB_EXTERN void * hb_blob_get_user_data(hb_blob_t * blob,hb_user_data_key_t * key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822705"></a>

## hb_blob_make_immutable

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-blob.h, строка 108 · prototype

```
HB_EXTERN void hb_blob_make_immutable(hb_blob_t * blob)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822706"></a>

## hb_blob_is_immutable

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-blob.h, строка 111 · prototype

```
HB_EXTERN hb_bool_t hb_blob_is_immutable(hb_blob_t * blob)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822707"></a>

## hb_blob_get_length

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-blob.h, строка 115 · prototype

```
HB_EXTERN unsigned int hb_blob_get_length(hb_blob_t * blob)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822708"></a>

## hb_blob_get_data

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-blob.h, строка 118 · prototype

```
HB_EXTERN const char * hb_blob_get_data(hb_blob_t * blob,unsigned int * length)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822709"></a>

## hb_blob_get_data_writable

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-blob.h, строка 121 · prototype

```
HB_EXTERN char * hb_blob_get_data_writable(hb_blob_t * blob,unsigned int * length)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822710"></a>

## hb_segment_properties_equal

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-buffer.h, строка 126 · prototype

```
HB_EXTERN hb_bool_t hb_segment_properties_equal(const hb_segment_properties_t * a,const hb_segment_properties_t * b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822711"></a>

## hb_segment_properties_hash

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-buffer.h, строка 130 · prototype

```
HB_EXTERN unsigned int hb_segment_properties_hash(const hb_segment_properties_t * p)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822712"></a>

## hb_buffer_create

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-buffer.h, строка 144 · prototype

```
HB_EXTERN hb_buffer_t * hb_buffer_create(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822713"></a>

## hb_buffer_get_empty

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-buffer.h, строка 147 · prototype

```
HB_EXTERN hb_buffer_t * hb_buffer_get_empty(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822714"></a>

## hb_buffer_reference

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-buffer.h, строка 150 · prototype

```
HB_EXTERN hb_buffer_t * hb_buffer_reference(hb_buffer_t * buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822715"></a>

## hb_buffer_destroy

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-buffer.h, строка 153 · prototype

```
HB_EXTERN void hb_buffer_destroy(hb_buffer_t * buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822716"></a>

## hb_buffer_set_user_data

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-buffer.h, строка 156 · prototype

```
HB_EXTERN hb_bool_t hb_buffer_set_user_data(hb_buffer_t * buffer,hb_user_data_key_t * key,void * data,hb_destroy_func_t destroy,hb_bool_t replace)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822717"></a>

## hb_buffer_get_user_data

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-buffer.h, строка 163 · prototype

```
HB_EXTERN void * hb_buffer_get_user_data(hb_buffer_t * buffer,hb_user_data_key_t * key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822718"></a>

## hb_buffer_set_content_type

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-buffer.h, строка 179 · prototype

```
HB_EXTERN void hb_buffer_set_content_type(hb_buffer_t * buffer,hb_buffer_content_type_t content_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822719"></a>

## hb_buffer_get_content_type

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-buffer.h, строка 183 · prototype

```
HB_EXTERN hb_buffer_content_type_t hb_buffer_get_content_type(hb_buffer_t * buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822720"></a>

## hb_buffer_set_unicode_funcs

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-buffer.h, строка 187 · prototype

```
HB_EXTERN void hb_buffer_set_unicode_funcs(hb_buffer_t * buffer,hb_unicode_funcs_t * unicode_funcs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822721"></a>

## hb_buffer_get_unicode_funcs

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-buffer.h, строка 191 · prototype

```
HB_EXTERN hb_unicode_funcs_t * hb_buffer_get_unicode_funcs(hb_buffer_t * buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822722"></a>

## hb_buffer_set_direction

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-buffer.h, строка 194 · prototype

```
HB_EXTERN void hb_buffer_set_direction(hb_buffer_t * buffer,hb_direction_t direction)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822723"></a>

## hb_buffer_get_direction

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-buffer.h, строка 198 · prototype

```
HB_EXTERN hb_direction_t hb_buffer_get_direction(hb_buffer_t * buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822724"></a>

## hb_buffer_set_script

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-buffer.h, строка 201 · prototype

```
HB_EXTERN void hb_buffer_set_script(hb_buffer_t * buffer,hb_script_t script)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822725"></a>

## hb_buffer_get_script

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-buffer.h, строка 205 · prototype

```
HB_EXTERN hb_script_t hb_buffer_get_script(hb_buffer_t * buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822726"></a>

## hb_buffer_set_language

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-buffer.h, строка 208 · prototype

```
HB_EXTERN void hb_buffer_set_language(hb_buffer_t * buffer,hb_language_t language)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822727"></a>

## hb_buffer_get_language

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-buffer.h, строка 213 · prototype

```
HB_EXTERN hb_language_t hb_buffer_get_language(hb_buffer_t * buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822728"></a>

## hb_buffer_set_segment_properties

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-buffer.h, строка 216 · prototype

```
HB_EXTERN void hb_buffer_set_segment_properties(hb_buffer_t * buffer,const hb_segment_properties_t * props)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822729"></a>

## hb_buffer_get_segment_properties

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-buffer.h, строка 220 · prototype

```
HB_EXTERN void hb_buffer_get_segment_properties(hb_buffer_t * buffer,hb_segment_properties_t * props)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822730"></a>

## hb_buffer_guess_segment_properties

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-buffer.h, строка 224 · prototype

```
HB_EXTERN void hb_buffer_guess_segment_properties(hb_buffer_t * buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822731"></a>

## hb_buffer_set_flags

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-buffer.h, строка 254 · prototype

```
HB_EXTERN void hb_buffer_set_flags(hb_buffer_t * buffer,hb_buffer_flags_t flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822732"></a>

## hb_buffer_get_flags

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-buffer.h, строка 258 · prototype

```
HB_EXTERN hb_buffer_flags_t hb_buffer_get_flags(hb_buffer_t * buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822733"></a>

## hb_buffer_set_cluster_level

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-buffer.h, строка 271 · prototype

```
HB_EXTERN void hb_buffer_set_cluster_level(hb_buffer_t * buffer,hb_buffer_cluster_level_t cluster_level)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822734"></a>

## hb_buffer_get_cluster_level

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-buffer.h, строка 275 · prototype

```
HB_EXTERN hb_buffer_cluster_level_t hb_buffer_get_cluster_level(hb_buffer_t * buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822735"></a>

## hb_buffer_set_replacement_codepoint

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-buffer.h, строка 288 · prototype

```
HB_EXTERN void hb_buffer_set_replacement_codepoint(hb_buffer_t * buffer,hb_codepoint_t replacement)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822736"></a>

## hb_buffer_get_replacement_codepoint

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-buffer.h, строка 292 · prototype

```
HB_EXTERN hb_codepoint_t hb_buffer_get_replacement_codepoint(hb_buffer_t * buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822737"></a>

## hb_buffer_reset

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-buffer.h, строка 296 · prototype

```
HB_EXTERN void hb_buffer_reset(hb_buffer_t * buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822738"></a>

## hb_buffer_clear_contents

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-buffer.h, строка 299 · prototype

```
HB_EXTERN void hb_buffer_clear_contents(hb_buffer_t * buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822739"></a>

## hb_buffer_pre_allocate

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-buffer.h, строка 302 · prototype

```
HB_EXTERN hb_bool_t hb_buffer_pre_allocate(hb_buffer_t * buffer,unsigned int size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822740"></a>

## hb_buffer_allocation_successful

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-buffer.h, строка 307 · prototype

```
HB_EXTERN hb_bool_t hb_buffer_allocation_successful(hb_buffer_t * buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822741"></a>

## hb_buffer_reverse

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-buffer.h, строка 310 · prototype

```
HB_EXTERN void hb_buffer_reverse(hb_buffer_t * buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822742"></a>

## hb_buffer_reverse_range

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-buffer.h, строка 313 · prototype

```
HB_EXTERN void hb_buffer_reverse_range(hb_buffer_t * buffer,unsigned int start,unsigned int end)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822743"></a>

## hb_buffer_reverse_clusters

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-buffer.h, строка 317 · prototype

```
HB_EXTERN void hb_buffer_reverse_clusters(hb_buffer_t * buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822744"></a>

## hb_buffer_add

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-buffer.h, строка 323 · prototype

```
HB_EXTERN void hb_buffer_add(hb_buffer_t * buffer,hb_codepoint_t codepoint,unsigned int cluster)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822745"></a>

## hb_buffer_add_utf8

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-buffer.h, строка 328 · prototype

```
HB_EXTERN void hb_buffer_add_utf8(hb_buffer_t * buffer,const char * text,int text_length,unsigned int item_offset,int item_length)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822746"></a>

## hb_buffer_add_utf16

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-buffer.h, строка 335 · prototype

```
HB_EXTERN void hb_buffer_add_utf16(hb_buffer_t * buffer,const uint16_t * text,int text_length,unsigned int item_offset,int item_length)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822747"></a>

## hb_buffer_add_utf32

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-buffer.h, строка 342 · prototype

```
HB_EXTERN void hb_buffer_add_utf32(hb_buffer_t * buffer,const uint32_t * text,int text_length,unsigned int item_offset,int item_length)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822748"></a>

## hb_buffer_add_latin1

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-buffer.h, строка 349 · prototype

```
HB_EXTERN void hb_buffer_add_latin1(hb_buffer_t * buffer,const uint8_t * text,int text_length,unsigned int item_offset,int item_length)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822749"></a>

## hb_buffer_add_codepoints

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-buffer.h, строка 356 · prototype

```
HB_EXTERN void hb_buffer_add_codepoints(hb_buffer_t * buffer,const hb_codepoint_t * text,int text_length,unsigned int item_offset,int item_length)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822750"></a>

## hb_buffer_set_length

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-buffer.h, строка 364 · prototype

```
HB_EXTERN hb_bool_t hb_buffer_set_length(hb_buffer_t * buffer,unsigned int length)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822751"></a>

## hb_buffer_get_length

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-buffer.h, строка 368 · prototype

```
HB_EXTERN unsigned int hb_buffer_get_length(hb_buffer_t * buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822752"></a>

## hb_buffer_get_glyph_infos

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-buffer.h, строка 373 · prototype

```
HB_EXTERN hb_glyph_info_t * hb_buffer_get_glyph_infos(hb_buffer_t * buffer,unsigned int * length)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822753"></a>

## hb_buffer_get_glyph_positions

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-buffer.h, строка 377 · prototype

```
HB_EXTERN hb_glyph_position_t * hb_buffer_get_glyph_positions(hb_buffer_t * buffer,unsigned int * length)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822754"></a>

## hb_buffer_normalize_glyphs

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-buffer.h, строка 382 · prototype

```
HB_EXTERN void hb_buffer_normalize_glyphs(hb_buffer_t * buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822755"></a>

## hb_buffer_serialize_format_from_string

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-buffer.h, строка 427 · prototype

```
HB_EXTERN hb_buffer_serialize_format_t hb_buffer_serialize_format_from_string(const char * str,int len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822756"></a>

## hb_buffer_serialize_format_to_string

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-buffer.h, строка 430 · prototype

```
HB_EXTERN const char * hb_buffer_serialize_format_to_string(hb_buffer_serialize_format_t format)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822757"></a>

## hb_buffer_serialize_list_formats

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-buffer.h, строка 433 · prototype

```
HB_EXTERN const char ** hb_buffer_serialize_list_formats(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822758"></a>

## hb_buffer_serialize_glyphs

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-buffer.h, строка 436 · prototype

```
HB_EXTERN unsigned int hb_buffer_serialize_glyphs(hb_buffer_t * buffer,unsigned int start,unsigned int end,char * buf,unsigned int buf_size,unsigned int * buf_consumed,hb_font_t * font,hb_buffer_serialize_format_t format,hb_buffer_serialize_flags_t flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822759"></a>

## hb_buffer_deserialize_glyphs

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-buffer.h, строка 447 · prototype

```
HB_EXTERN hb_bool_t hb_buffer_deserialize_glyphs(hb_buffer_t * buffer,const char * buf,int buf_len,const char ** end_ptr,hb_font_t * font,hb_buffer_serialize_format_t format)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822760"></a>

## hb_buffer_set_message_func

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-buffer.h, строка 465 · prototype

```
HB_EXTERN void hb_buffer_set_message_func(hb_buffer_t * buffer,hb_buffer_message_func_t func,void * user_data,hb_destroy_func_t destroy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822761"></a>

## hb_tag_from_string

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-common.h, строка 102 · prototype

```
HB_EXTERN hb_tag_t hb_tag_from_string(const char * str,int len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822762"></a>

## hb_tag_to_string

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-common.h, строка 106 · prototype

```
HB_EXTERN void hb_tag_to_string(hb_tag_t tag,char * buf)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822763"></a>

## hb_direction_from_string

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-common.h, строка 127 · prototype

```
HB_EXTERN hb_direction_t hb_direction_from_string(const char * str,int len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822764"></a>

## hb_direction_to_string

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-common.h, строка 130 · prototype

```
HB_EXTERN const char * hb_direction_to_string(hb_direction_t direction)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822765"></a>

## hb_language_from_string

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-common.h, строка 146 · prototype

```
HB_EXTERN hb_language_t hb_language_from_string(const char * str,int len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822766"></a>

## hb_language_to_string

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-common.h, строка 149 · prototype

```
HB_EXTERN const char * hb_language_to_string(hb_language_t language)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822767"></a>

## hb_language_get_default

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-common.h, строка 154 · prototype

```
HB_EXTERN hb_language_t hb_language_get_default(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822768"></a>

## hb_script_from_iso15924_tag

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-common.h, строка 333 · prototype

```
HB_EXTERN hb_script_t hb_script_from_iso15924_tag(hb_tag_t tag)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822769"></a>

## hb_script_from_string

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-common.h, строка 336 · prototype

```
HB_EXTERN hb_script_t hb_script_from_string(const char * str,int len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822770"></a>

## hb_script_to_iso15924_tag

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-common.h, строка 339 · prototype

```
HB_EXTERN hb_tag_t hb_script_to_iso15924_tag(hb_script_t script)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822771"></a>

## hb_script_get_horizontal_direction

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-common.h, строка 342 · prototype

```
HB_EXTERN hb_direction_t hb_script_get_horizontal_direction(hb_script_t script)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822772"></a>

## hb_coretext_face_create

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-coretext.h, строка 48 · prototype

```
HB_BEGIN_DECLS HB_EXTERN hb_face_t * hb_coretext_face_create(CGFontRef cg_font)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822773"></a>

## hb_coretext_face_get_cg_font

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-coretext.h, строка 52 · prototype

```
HB_EXTERN CGFontRef hb_coretext_face_get_cg_font(hb_face_t * face)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822774"></a>

## hb_coretext_font_get_ct_font

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-coretext.h, строка 55 · prototype

```
HB_EXTERN CTFontRef hb_coretext_font_get_ct_font(hb_font_t * font)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822775"></a>

## hb_font_funcs_set_glyph_func

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-deprecated.h, строка 53 · prototype

```
HB_EXTERN void hb_font_funcs_set_glyph_func(hb_font_funcs_t * ffuncs,hb_font_get_glyph_func_t func,void * user_data,hb_destroy_func_t destroy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822776"></a>

## hb_face_create

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-face.h, строка 47 · prototype

```
HB_EXTERN hb_face_t * hb_face_create(hb_blob_t * blob,unsigned int index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822777"></a>

## hb_face_create_for_tables

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-face.h, строка 54 · prototype

```
HB_EXTERN hb_face_t * hb_face_create_for_tables(hb_reference_table_func_t reference_table_func,void * user_data,hb_destroy_func_t destroy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822778"></a>

## hb_face_get_empty

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-face.h, строка 59 · prototype

```
HB_EXTERN hb_face_t * hb_face_get_empty(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822779"></a>

## hb_face_reference

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-face.h, строка 62 · prototype

```
HB_EXTERN hb_face_t * hb_face_reference(hb_face_t * face)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822780"></a>

## hb_face_destroy

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-face.h, строка 65 · prototype

```
HB_EXTERN void hb_face_destroy(hb_face_t * face)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822781"></a>

## hb_face_set_user_data

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-face.h, строка 68 · prototype

```
HB_EXTERN hb_bool_t hb_face_set_user_data(hb_face_t * face,hb_user_data_key_t * key,void * data,hb_destroy_func_t destroy,hb_bool_t replace)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822782"></a>

## hb_face_get_user_data

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-face.h, строка 76 · prototype

```
HB_EXTERN void * hb_face_get_user_data(hb_face_t * face,hb_user_data_key_t * key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822783"></a>

## hb_face_make_immutable

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-face.h, строка 80 · prototype

```
HB_EXTERN void hb_face_make_immutable(hb_face_t * face)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822784"></a>

## hb_face_is_immutable

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-face.h, строка 83 · prototype

```
HB_EXTERN hb_bool_t hb_face_is_immutable(hb_face_t * face)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822785"></a>

## hb_face_reference_table

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-face.h, строка 87 · prototype

```
HB_EXTERN hb_blob_t * hb_face_reference_table(hb_face_t * face,hb_tag_t tag)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822786"></a>

## hb_face_reference_blob

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-face.h, строка 91 · prototype

```
HB_EXTERN hb_blob_t * hb_face_reference_blob(hb_face_t * face)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822787"></a>

## hb_face_set_index

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-face.h, строка 94 · prototype

```
HB_EXTERN void hb_face_set_index(hb_face_t * face,unsigned int index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822788"></a>

## hb_face_get_index

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-face.h, строка 98 · prototype

```
HB_EXTERN unsigned int hb_face_get_index(hb_face_t * face)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822789"></a>

## hb_face_set_upem

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-face.h, строка 101 · prototype

```
HB_EXTERN void hb_face_set_upem(hb_face_t * face,unsigned int upem)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822790"></a>

## hb_face_get_upem

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-face.h, строка 105 · prototype

```
HB_EXTERN unsigned int hb_face_get_upem(hb_face_t * face)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822791"></a>

## hb_face_set_glyph_count

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-face.h, строка 108 · prototype

```
HB_EXTERN void hb_face_set_glyph_count(hb_face_t * face,unsigned int glyph_count)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822792"></a>

## hb_face_get_glyph_count

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-face.h, строка 112 · prototype

```
HB_EXTERN unsigned int hb_face_get_glyph_count(hb_face_t * face)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822793"></a>

## hb_font_funcs_create

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-font.h, строка 50 · prototype

```
HB_EXTERN hb_font_funcs_t * hb_font_funcs_create(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822794"></a>

## hb_font_funcs_get_empty

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-font.h, строка 53 · prototype

```
HB_EXTERN hb_font_funcs_t * hb_font_funcs_get_empty(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822795"></a>

## hb_font_funcs_reference

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-font.h, строка 56 · prototype

```
HB_EXTERN hb_font_funcs_t * hb_font_funcs_reference(hb_font_funcs_t * ffuncs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822796"></a>

## hb_font_funcs_destroy

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-font.h, строка 59 · prototype

```
HB_EXTERN void hb_font_funcs_destroy(hb_font_funcs_t * ffuncs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822797"></a>

## hb_font_funcs_set_user_data

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-font.h, строка 62 · prototype

```
HB_EXTERN hb_bool_t hb_font_funcs_set_user_data(hb_font_funcs_t * ffuncs,hb_user_data_key_t * key,void * data,hb_destroy_func_t destroy,hb_bool_t replace)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822798"></a>

## hb_font_funcs_get_user_data

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-font.h, строка 70 · prototype

```
HB_EXTERN void * hb_font_funcs_get_user_data(hb_font_funcs_t * ffuncs,hb_user_data_key_t * key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822799"></a>

## hb_font_funcs_make_immutable

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-font.h, строка 75 · prototype

```
HB_EXTERN void hb_font_funcs_make_immutable(hb_font_funcs_t * ffuncs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822800"></a>

## hb_font_funcs_is_immutable

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-font.h, строка 78 · prototype

```
HB_EXTERN hb_bool_t hb_font_funcs_is_immutable(hb_font_funcs_t * ffuncs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822801"></a>

## hb_font_funcs_set_font_h_extents_func

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-font.h, строка 183 · prototype

```
HB_EXTERN void hb_font_funcs_set_font_h_extents_func(hb_font_funcs_t * ffuncs,hb_font_get_font_h_extents_func_t func,void * user_data,hb_destroy_func_t destroy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822802"></a>

## hb_font_funcs_set_font_v_extents_func

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-font.h, строка 199 · prototype

```
HB_EXTERN void hb_font_funcs_set_font_v_extents_func(hb_font_funcs_t * ffuncs,hb_font_get_font_v_extents_func_t func,void * user_data,hb_destroy_func_t destroy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822803"></a>

## hb_font_funcs_set_nominal_glyph_func

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-font.h, строка 215 · prototype

```
HB_EXTERN void hb_font_funcs_set_nominal_glyph_func(hb_font_funcs_t * ffuncs,hb_font_get_nominal_glyph_func_t func,void * user_data,hb_destroy_func_t destroy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822804"></a>

## hb_font_funcs_set_variation_glyph_func

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-font.h, строка 231 · prototype

```
HB_EXTERN void hb_font_funcs_set_variation_glyph_func(hb_font_funcs_t * ffuncs,hb_font_get_variation_glyph_func_t func,void * user_data,hb_destroy_func_t destroy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822805"></a>

## hb_font_funcs_set_glyph_h_advance_func

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-font.h, строка 247 · prototype

```
HB_EXTERN void hb_font_funcs_set_glyph_h_advance_func(hb_font_funcs_t * ffuncs,hb_font_get_glyph_h_advance_func_t func,void * user_data,hb_destroy_func_t destroy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822806"></a>

## hb_font_funcs_set_glyph_v_advance_func

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-font.h, строка 263 · prototype

```
HB_EXTERN void hb_font_funcs_set_glyph_v_advance_func(hb_font_funcs_t * ffuncs,hb_font_get_glyph_v_advance_func_t func,void * user_data,hb_destroy_func_t destroy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822807"></a>

## hb_font_funcs_set_glyph_h_origin_func

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-font.h, строка 279 · prototype

```
HB_EXTERN void hb_font_funcs_set_glyph_h_origin_func(hb_font_funcs_t * ffuncs,hb_font_get_glyph_h_origin_func_t func,void * user_data,hb_destroy_func_t destroy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822808"></a>

## hb_font_funcs_set_glyph_v_origin_func

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-font.h, строка 295 · prototype

```
HB_EXTERN void hb_font_funcs_set_glyph_v_origin_func(hb_font_funcs_t * ffuncs,hb_font_get_glyph_v_origin_func_t func,void * user_data,hb_destroy_func_t destroy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822809"></a>

## hb_font_funcs_set_glyph_h_kerning_func

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-font.h, строка 311 · prototype

```
HB_EXTERN void hb_font_funcs_set_glyph_h_kerning_func(hb_font_funcs_t * ffuncs,hb_font_get_glyph_h_kerning_func_t func,void * user_data,hb_destroy_func_t destroy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822810"></a>

## hb_font_funcs_set_glyph_v_kerning_func

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-font.h, строка 327 · prototype

```
HB_EXTERN void hb_font_funcs_set_glyph_v_kerning_func(hb_font_funcs_t * ffuncs,hb_font_get_glyph_v_kerning_func_t func,void * user_data,hb_destroy_func_t destroy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822811"></a>

## hb_font_funcs_set_glyph_extents_func

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-font.h, строка 343 · prototype

```
HB_EXTERN void hb_font_funcs_set_glyph_extents_func(hb_font_funcs_t * ffuncs,hb_font_get_glyph_extents_func_t func,void * user_data,hb_destroy_func_t destroy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822812"></a>

## hb_font_funcs_set_glyph_contour_point_func

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-font.h, строка 359 · prototype

```
HB_EXTERN void hb_font_funcs_set_glyph_contour_point_func(hb_font_funcs_t * ffuncs,hb_font_get_glyph_contour_point_func_t func,void * user_data,hb_destroy_func_t destroy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822813"></a>

## hb_font_funcs_set_glyph_name_func

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-font.h, строка 375 · prototype

```
HB_EXTERN void hb_font_funcs_set_glyph_name_func(hb_font_funcs_t * ffuncs,hb_font_get_glyph_name_func_t func,void * user_data,hb_destroy_func_t destroy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822814"></a>

## hb_font_funcs_set_glyph_from_name_func

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-font.h, строка 391 · prototype

```
HB_EXTERN void hb_font_funcs_set_glyph_from_name_func(hb_font_funcs_t * ffuncs,hb_font_get_glyph_from_name_func_t func,void * user_data,hb_destroy_func_t destroy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822815"></a>

## hb_font_get_h_extents

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-font.h, строка 398 · prototype

```
HB_EXTERN hb_bool_t hb_font_get_h_extents(hb_font_t * font,hb_font_extents_t * extents)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822816"></a>

## hb_font_get_v_extents

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-font.h, строка 401 · prototype

```
HB_EXTERN hb_bool_t hb_font_get_v_extents(hb_font_t * font,hb_font_extents_t * extents)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822817"></a>

## hb_font_get_nominal_glyph

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-font.h, строка 405 · prototype

```
HB_EXTERN hb_bool_t hb_font_get_nominal_glyph(hb_font_t * font,hb_codepoint_t unicode,hb_codepoint_t * glyph)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822818"></a>

## hb_font_get_variation_glyph

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-font.h, строка 409 · prototype

```
HB_EXTERN hb_bool_t hb_font_get_variation_glyph(hb_font_t * font,hb_codepoint_t unicode,hb_codepoint_t variation_selector,hb_codepoint_t * glyph)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822819"></a>

## hb_font_get_glyph_h_advance

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-font.h, строка 414 · prototype

```
HB_EXTERN hb_position_t hb_font_get_glyph_h_advance(hb_font_t * font,hb_codepoint_t glyph)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822820"></a>

## hb_font_get_glyph_v_advance

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-font.h, строка 417 · prototype

```
HB_EXTERN hb_position_t hb_font_get_glyph_v_advance(hb_font_t * font,hb_codepoint_t glyph)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822821"></a>

## hb_font_get_glyph_h_origin

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-font.h, строка 421 · prototype

```
HB_EXTERN hb_bool_t hb_font_get_glyph_h_origin(hb_font_t * font,hb_codepoint_t glyph,hb_position_t * x,hb_position_t * y)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822822"></a>

## hb_font_get_glyph_v_origin

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-font.h, строка 425 · prototype

```
HB_EXTERN hb_bool_t hb_font_get_glyph_v_origin(hb_font_t * font,hb_codepoint_t glyph,hb_position_t * x,hb_position_t * y)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822823"></a>

## hb_font_get_glyph_h_kerning

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-font.h, строка 430 · prototype

```
HB_EXTERN hb_position_t hb_font_get_glyph_h_kerning(hb_font_t * font,hb_codepoint_t left_glyph,hb_codepoint_t right_glyph)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822824"></a>

## hb_font_get_glyph_v_kerning

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-font.h, строка 433 · prototype

```
HB_EXTERN hb_position_t hb_font_get_glyph_v_kerning(hb_font_t * font,hb_codepoint_t top_glyph,hb_codepoint_t bottom_glyph)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822825"></a>

## hb_font_get_glyph_extents

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-font.h, строка 437 · prototype

```
HB_EXTERN hb_bool_t hb_font_get_glyph_extents(hb_font_t * font,hb_codepoint_t glyph,hb_glyph_extents_t * extents)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822826"></a>

## hb_font_get_glyph_contour_point

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-font.h, строка 442 · prototype

```
HB_EXTERN hb_bool_t hb_font_get_glyph_contour_point(hb_font_t * font,hb_codepoint_t glyph,unsigned int point_index,hb_position_t * x,hb_position_t * y)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822827"></a>

## hb_font_get_glyph_name

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-font.h, строка 447 · prototype

```
HB_EXTERN hb_bool_t hb_font_get_glyph_name(hb_font_t * font,hb_codepoint_t glyph,char * name,unsigned int size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822828"></a>

## hb_font_get_glyph_from_name

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-font.h, строка 451 · prototype

```
HB_EXTERN hb_bool_t hb_font_get_glyph_from_name(hb_font_t * font,const char * name,int len,hb_codepoint_t * glyph)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822829"></a>

## hb_font_get_glyph

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-font.h, строка 461 · prototype

```
HB_EXTERN hb_bool_t hb_font_get_glyph(hb_font_t * font,hb_codepoint_t unicode,hb_codepoint_t variation_selector,hb_codepoint_t * glyph)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822830"></a>

## hb_font_get_extents_for_direction

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-font.h, строка 466 · prototype

```
HB_EXTERN void hb_font_get_extents_for_direction(hb_font_t * font,hb_direction_t direction,hb_font_extents_t * extents)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822831"></a>

## hb_font_get_glyph_advance_for_direction

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-font.h, строка 470 · prototype

```
HB_EXTERN void hb_font_get_glyph_advance_for_direction(hb_font_t * font,hb_codepoint_t glyph,hb_direction_t direction,hb_position_t * x,hb_position_t * y)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822832"></a>

## hb_font_get_glyph_origin_for_direction

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-font.h, строка 475 · prototype

```
HB_EXTERN void hb_font_get_glyph_origin_for_direction(hb_font_t * font,hb_codepoint_t glyph,hb_direction_t direction,hb_position_t * x,hb_position_t * y)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822833"></a>

## hb_font_add_glyph_origin_for_direction

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-font.h, строка 480 · prototype

```
HB_EXTERN void hb_font_add_glyph_origin_for_direction(hb_font_t * font,hb_codepoint_t glyph,hb_direction_t direction,hb_position_t * x,hb_position_t * y)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822834"></a>

## hb_font_subtract_glyph_origin_for_direction

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-font.h, строка 485 · prototype

```
HB_EXTERN void hb_font_subtract_glyph_origin_for_direction(hb_font_t * font,hb_codepoint_t glyph,hb_direction_t direction,hb_position_t * x,hb_position_t * y)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822835"></a>

## hb_font_get_glyph_kerning_for_direction

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-font.h, строка 491 · prototype

```
HB_EXTERN void hb_font_get_glyph_kerning_for_direction(hb_font_t * font,hb_codepoint_t first_glyph,hb_codepoint_t second_glyph,hb_direction_t direction,hb_position_t * x,hb_position_t * y)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822836"></a>

## hb_font_get_glyph_extents_for_origin

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-font.h, строка 497 · prototype

```
HB_EXTERN hb_bool_t hb_font_get_glyph_extents_for_origin(hb_font_t * font,hb_codepoint_t glyph,hb_direction_t direction,hb_glyph_extents_t * extents)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822837"></a>

## hb_font_get_glyph_contour_point_for_origin

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-font.h, строка 503 · prototype

```
HB_EXTERN hb_bool_t hb_font_get_glyph_contour_point_for_origin(hb_font_t * font,hb_codepoint_t glyph,unsigned int point_index,hb_direction_t direction,hb_position_t * x,hb_position_t * y)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822838"></a>

## hb_font_glyph_to_string

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-font.h, строка 510 · prototype

```
HB_EXTERN void hb_font_glyph_to_string(hb_font_t * font,hb_codepoint_t glyph,char * s,unsigned int size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822839"></a>

## hb_font_glyph_from_string

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-font.h, строка 515 · prototype

```
HB_EXTERN hb_bool_t hb_font_glyph_from_string(hb_font_t * font,const char * s,int len,hb_codepoint_t * glyph)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822840"></a>

## hb_font_create

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-font.h, строка 527 · prototype

```
HB_EXTERN hb_font_t * hb_font_create(hb_face_t * face)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822841"></a>

## hb_font_create_sub_font

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-font.h, строка 530 · prototype

```
HB_EXTERN hb_font_t * hb_font_create_sub_font(hb_font_t * parent)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822842"></a>

## hb_font_get_empty

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-font.h, строка 533 · prototype

```
HB_EXTERN hb_font_t * hb_font_get_empty(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822843"></a>

## hb_font_reference

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-font.h, строка 536 · prototype

```
HB_EXTERN hb_font_t * hb_font_reference(hb_font_t * font)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822844"></a>

## hb_font_destroy

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-font.h, строка 539 · prototype

```
HB_EXTERN void hb_font_destroy(hb_font_t * font)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822845"></a>

## hb_font_set_user_data

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-font.h, строка 542 · prototype

```
HB_EXTERN hb_bool_t hb_font_set_user_data(hb_font_t * font,hb_user_data_key_t * key,void * data,hb_destroy_func_t destroy,hb_bool_t replace)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822846"></a>

## hb_font_get_user_data

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-font.h, строка 550 · prototype

```
HB_EXTERN void * hb_font_get_user_data(hb_font_t * font,hb_user_data_key_t * key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822847"></a>

## hb_font_make_immutable

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-font.h, строка 554 · prototype

```
HB_EXTERN void hb_font_make_immutable(hb_font_t * font)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822848"></a>

## hb_font_is_immutable

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-font.h, строка 557 · prototype

```
HB_EXTERN hb_bool_t hb_font_is_immutable(hb_font_t * font)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822849"></a>

## hb_font_set_parent

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-font.h, строка 560 · prototype

```
HB_EXTERN void hb_font_set_parent(hb_font_t * font,hb_font_t * parent)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822850"></a>

## hb_font_get_parent

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-font.h, строка 564 · prototype

```
HB_EXTERN hb_font_t * hb_font_get_parent(hb_font_t * font)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822851"></a>

## hb_font_get_face

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-font.h, строка 567 · prototype

```
HB_EXTERN hb_face_t * hb_font_get_face(hb_font_t * font)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822852"></a>

## hb_font_set_funcs

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-font.h, строка 571 · prototype

```
HB_EXTERN void hb_font_set_funcs(hb_font_t * font,hb_font_funcs_t * klass,void * font_data,hb_destroy_func_t destroy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822853"></a>

## hb_font_set_funcs_data

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-font.h, строка 578 · prototype

```
HB_EXTERN void hb_font_set_funcs_data(hb_font_t * font,void * font_data,hb_destroy_func_t destroy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822854"></a>

## hb_font_set_scale

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-font.h, строка 584 · prototype

```
HB_EXTERN void hb_font_set_scale(hb_font_t * font,int x_scale,int y_scale)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822855"></a>

## hb_font_get_scale

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-font.h, строка 589 · prototype

```
HB_EXTERN void hb_font_get_scale(hb_font_t * font,int * x_scale,int * y_scale)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822856"></a>

## hb_font_set_ppem

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-font.h, строка 597 · prototype

```
HB_EXTERN void hb_font_set_ppem(hb_font_t * font,unsigned int x_ppem,unsigned int y_ppem)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822857"></a>

## hb_font_get_ppem

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-font.h, строка 602 · prototype

```
HB_EXTERN void hb_font_get_ppem(hb_font_t * font,unsigned int * x_ppem,unsigned int * y_ppem)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822858"></a>

## hb_ft_face_create

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-ft.h, строка 63 · prototype

```
HB_BEGIN_DECLS HB_EXTERN hb_face_t * hb_ft_face_create(FT_Face ft_face,hb_destroy_func_t destroy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822859"></a>

## hb_ft_face_create_cached

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-ft.h, строка 75 · prototype

```
HB_EXTERN hb_face_t * hb_ft_face_create_cached(FT_Face ft_face)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822860"></a>

## hb_ft_face_create_referenced

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-ft.h, строка 85 · prototype

```
HB_EXTERN hb_face_t * hb_ft_face_create_referenced(FT_Face ft_face)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822861"></a>

## hb_ft_font_create

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-ft.h, строка 102 · prototype

```
HB_EXTERN hb_font_t * hb_ft_font_create(FT_Face ft_face,hb_destroy_func_t destroy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822862"></a>

## hb_ft_font_create_referenced

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-ft.h, строка 108 · prototype

```
HB_EXTERN hb_font_t * hb_ft_font_create_referenced(FT_Face ft_face)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822863"></a>

## hb_ft_font_get_face

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-ft.h, строка 111 · prototype

```
HB_EXTERN FT_Face hb_ft_font_get_face(hb_font_t * font)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822864"></a>

## hb_ft_font_set_load_flags

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-ft.h, строка 114 · prototype

```
HB_EXTERN void hb_ft_font_set_load_flags(hb_font_t * font,int load_flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822865"></a>

## hb_ft_font_get_load_flags

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-ft.h, строка 117 · prototype

```
HB_EXTERN int hb_ft_font_get_load_flags(hb_font_t * font)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822866"></a>

## hb_ft_font_set_funcs

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-ft.h, строка 121 · prototype

```
HB_EXTERN void hb_ft_font_set_funcs(hb_font_t * font)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822867"></a>

## hb_glib_script_to_script

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-glib.h, строка 40 · prototype

```
HB_BEGIN_DECLS HB_EXTERN hb_script_t hb_glib_script_to_script(GUnicodeScript script)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822868"></a>

## hb_glib_script_from_script

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-glib.h, строка 43 · prototype

```
HB_EXTERN GUnicodeScript hb_glib_script_from_script(hb_script_t script)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822869"></a>

## hb_glib_get_unicode_funcs

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-glib.h, строка 47 · prototype

```
HB_EXTERN hb_unicode_funcs_t * hb_glib_get_unicode_funcs(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822870"></a>

## hb_glib_blob_create

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-glib.h, строка 50 · prototype

```
HB_EXTERN hb_blob_t * hb_glib_blob_create(GBytes * gbytes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822871"></a>

## hb_gobject_blob_get_type

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-gobject-structs.h, строка 46 · prototype

```
HB_BEGIN_DECLS HB_EXTERN GType hb_gobject_blob_get_type(void)
```

Комментарий исходника

```
Since: 0.9.2
```

<a id="sym-1822872"></a>

## hb_gobject_buffer_get_type

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-gobject-structs.h, строка 52 · prototype

```
HB_EXTERN GType hb_gobject_buffer_get_type(void)
```

Комментарий исходника

```
Since: 0.9.2
```

<a id="sym-1822873"></a>

## hb_gobject_face_get_type

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-gobject-structs.h, строка 58 · prototype

```
HB_EXTERN GType hb_gobject_face_get_type(void)
```

Комментарий исходника

```
Since: 0.9.2
```

<a id="sym-1822874"></a>

## hb_gobject_font_get_type

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-gobject-structs.h, строка 64 · prototype

```
HB_EXTERN GType hb_gobject_font_get_type(void)
```

Комментарий исходника

```
Since: 0.9.2
```

<a id="sym-1822875"></a>

## hb_gobject_font_funcs_get_type

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-gobject-structs.h, строка 70 · prototype

```
HB_EXTERN GType hb_gobject_font_funcs_get_type(void)
```

Комментарий исходника

```
Since: 0.9.2
```

<a id="sym-1822876"></a>

## hb_gobject_set_get_type

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-gobject-structs.h, строка 73 · prototype

```
HB_EXTERN GType hb_gobject_set_get_type(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822877"></a>

## hb_gobject_shape_plan_get_type

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-gobject-structs.h, строка 76 · prototype

```
HB_EXTERN GType hb_gobject_shape_plan_get_type(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822878"></a>

## hb_gobject_unicode_funcs_get_type

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-gobject-structs.h, строка 82 · prototype

```
HB_EXTERN GType hb_gobject_unicode_funcs_get_type(void)
```

Комментарий исходника

```
Since: 0.9.2
```

<a id="sym-1822879"></a>

## hb_gobject_feature_get_type

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-gobject-structs.h, строка 87 · prototype

```
HB_EXTERN GType hb_gobject_feature_get_type(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822880"></a>

## hb_gobject_glyph_info_get_type

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-gobject-structs.h, строка 90 · prototype

```
HB_EXTERN GType hb_gobject_glyph_info_get_type(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822881"></a>

## hb_gobject_glyph_position_get_type

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-gobject-structs.h, строка 93 · prototype

```
HB_EXTERN GType hb_gobject_glyph_position_get_type(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822882"></a>

## hb_gobject_segment_properties_get_type

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-gobject-structs.h, строка 96 · prototype

```
HB_EXTERN GType hb_gobject_segment_properties_get_type(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822883"></a>

## hb_gobject_user_data_key_get_type

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-gobject-structs.h, строка 99 · prototype

```
HB_EXTERN GType hb_gobject_user_data_key_get_type(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822884"></a>

## hb_graphite2_face_get_gr_face

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-graphite2.h, строка 40 · prototype

```
HB_BEGIN_DECLS HB_EXTERN gr_face * hb_graphite2_face_get_gr_face(hb_face_t * face)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822885"></a>

## hb_graphite2_font_get_gr_font

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-graphite2.h, строка 43 · prototype

```
HB_EXTERN gr_font * hb_graphite2_font_get_gr_font(hb_font_t * font)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822886"></a>

## hb_icu_script_to_script

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-icu.h, строка 40 · prototype

```
HB_BEGIN_DECLS HB_EXTERN hb_script_t hb_icu_script_to_script(UScriptCode script)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822887"></a>

## hb_icu_script_from_script

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-icu.h, строка 43 · prototype

```
HB_EXTERN UScriptCode hb_icu_script_from_script(hb_script_t script)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822888"></a>

## hb_icu_get_unicode_funcs

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-icu.h, строка 47 · prototype

```
HB_EXTERN hb_unicode_funcs_t * hb_icu_get_unicode_funcs(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822889"></a>

## hb_ot_font_set_funcs

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-ot-font.h, строка 40 · prototype

```
HB_BEGIN_DECLS HB_EXTERN void hb_ot_font_set_funcs(hb_font_t * font)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822890"></a>

## hb_ot_layout_has_glyph_classes

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-ot-layout.h, строка 52 · prototype

```
HB_BEGIN_DECLS HB_EXTERN hb_bool_t hb_ot_layout_has_glyph_classes(hb_face_t * face)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822891"></a>

## hb_ot_layout_get_glyph_class

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-ot-layout.h, строка 63 · prototype

```
HB_EXTERN hb_ot_layout_glyph_class_t hb_ot_layout_get_glyph_class(hb_face_t * face,hb_codepoint_t glyph)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822892"></a>

## hb_ot_layout_get_glyphs_in_class

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-ot-layout.h, строка 67 · prototype

```
HB_EXTERN void hb_ot_layout_get_glyphs_in_class(hb_face_t * face,hb_ot_layout_glyph_class_t klass,hb_set_t * glyphs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822893"></a>

## hb_ot_layout_get_attach_points

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-ot-layout.h, строка 75 · prototype

```
HB_EXTERN unsigned int hb_ot_layout_get_attach_points(hb_face_t * face,hb_codepoint_t glyph,unsigned int start_offset,unsigned int * point_count,unsigned int * point_array)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822894"></a>

## hb_ot_layout_get_ligature_carets

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-ot-layout.h, строка 83 · prototype

```
HB_EXTERN unsigned int hb_ot_layout_get_ligature_carets(hb_font_t * font,hb_direction_t direction,hb_codepoint_t glyph,unsigned int start_offset,unsigned int * caret_count,hb_position_t * caret_array)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822895"></a>

## hb_ot_layout_table_get_script_tags

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-ot-layout.h, строка 100 · prototype

```
HB_EXTERN unsigned int hb_ot_layout_table_get_script_tags(hb_face_t * face,hb_tag_t table_tag,unsigned int start_offset,unsigned int * script_count,hb_tag_t * script_tags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822896"></a>

## hb_ot_layout_table_find_script

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-ot-layout.h, строка 107 · prototype

```
HB_EXTERN hb_bool_t hb_ot_layout_table_find_script(hb_face_t * face,hb_tag_t table_tag,hb_tag_t script_tag,unsigned int * script_index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822897"></a>

## hb_ot_layout_table_choose_script

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-ot-layout.h, строка 114 · prototype

```
HB_EXTERN hb_bool_t hb_ot_layout_table_choose_script(hb_face_t * face,hb_tag_t table_tag,const hb_tag_t * script_tags,unsigned int * script_index,hb_tag_t * chosen_script)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822898"></a>

## hb_ot_layout_table_get_feature_tags

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-ot-layout.h, строка 121 · prototype

```
HB_EXTERN unsigned int hb_ot_layout_table_get_feature_tags(hb_face_t * face,hb_tag_t table_tag,unsigned int start_offset,unsigned int * feature_count,hb_tag_t * feature_tags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822899"></a>

## hb_ot_layout_script_get_language_tags

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-ot-layout.h, строка 128 · prototype

```
HB_EXTERN unsigned int hb_ot_layout_script_get_language_tags(hb_face_t * face,hb_tag_t table_tag,unsigned int script_index,unsigned int start_offset,unsigned int * language_count,hb_tag_t * language_tags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822900"></a>

## hb_ot_layout_script_find_language

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-ot-layout.h, строка 136 · prototype

```
HB_EXTERN hb_bool_t hb_ot_layout_script_find_language(hb_face_t * face,hb_tag_t table_tag,unsigned int script_index,hb_tag_t language_tag,unsigned int * language_index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822901"></a>

## hb_ot_layout_language_get_required_feature_index

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-ot-layout.h, строка 143 · prototype

```
HB_EXTERN hb_bool_t hb_ot_layout_language_get_required_feature_index(hb_face_t * face,hb_tag_t table_tag,unsigned int script_index,unsigned int language_index,unsigned int * feature_index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822902"></a>

## hb_ot_layout_language_get_required_feature

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-ot-layout.h, строка 150 · prototype

```
HB_EXTERN hb_bool_t hb_ot_layout_language_get_required_feature(hb_face_t * face,hb_tag_t table_tag,unsigned int script_index,unsigned int language_index,unsigned int * feature_index,hb_tag_t * feature_tag)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822903"></a>

## hb_ot_layout_language_get_feature_indexes

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-ot-layout.h, строка 158 · prototype

```
HB_EXTERN unsigned int hb_ot_layout_language_get_feature_indexes(hb_face_t * face,hb_tag_t table_tag,unsigned int script_index,unsigned int language_index,unsigned int start_offset,unsigned int * feature_count,unsigned int * feature_indexes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822904"></a>

## hb_ot_layout_language_get_feature_tags

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-ot-layout.h, строка 167 · prototype

```
HB_EXTERN unsigned int hb_ot_layout_language_get_feature_tags(hb_face_t * face,hb_tag_t table_tag,unsigned int script_index,unsigned int language_index,unsigned int start_offset,unsigned int * feature_count,hb_tag_t * feature_tags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822905"></a>

## hb_ot_layout_language_find_feature

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-ot-layout.h, строка 176 · prototype

```
HB_EXTERN hb_bool_t hb_ot_layout_language_find_feature(hb_face_t * face,hb_tag_t table_tag,unsigned int script_index,unsigned int language_index,hb_tag_t feature_tag,unsigned int * feature_index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822906"></a>

## hb_ot_layout_feature_get_lookups

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-ot-layout.h, строка 184 · prototype

```
HB_EXTERN unsigned int hb_ot_layout_feature_get_lookups(hb_face_t * face,hb_tag_t table_tag,unsigned int feature_index,unsigned int start_offset,unsigned int * lookup_count,unsigned int * lookup_indexes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822907"></a>

## hb_ot_layout_table_get_lookup_count

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-ot-layout.h, строка 192 · prototype

```
HB_EXTERN unsigned int hb_ot_layout_table_get_lookup_count(hb_face_t * face,hb_tag_t table_tag)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822908"></a>

## hb_ot_layout_collect_lookups

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-ot-layout.h, строка 197 · prototype

```
HB_EXTERN void hb_ot_layout_collect_lookups(hb_face_t * face,hb_tag_t table_tag,const hb_tag_t * scripts,const hb_tag_t * languages,const hb_tag_t * features,hb_set_t * lookup_indexes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822909"></a>

## hb_ot_layout_lookup_collect_glyphs

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-ot-layout.h, строка 205 · prototype

```
HB_EXTERN void hb_ot_layout_lookup_collect_glyphs(hb_face_t * face,hb_tag_t table_tag,unsigned int lookup_index,hb_set_t * glyphs_before,hb_set_t * glyphs_input,hb_set_t * glyphs_after,hb_set_t * glyphs_output)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822910"></a>

## Xhb_ot_layout_lookup_enumerate_sequences

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-ot-layout.h, строка 232 · prototype

```
HB_EXTERN void Xhb_ot_layout_lookup_enumerate_sequences(hb_face_t * face,hb_tag_t table_tag,unsigned int lookup_index,hb_ot_layout_glyph_sequence_func_t callback,void * user_data)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822911"></a>

## hb_ot_layout_has_substitution

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-ot-layout.h, строка 245 · prototype

```
HB_EXTERN hb_bool_t hb_ot_layout_has_substitution(hb_face_t * face)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822912"></a>

## hb_ot_layout_lookup_would_substitute

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-ot-layout.h, строка 248 · prototype

```
HB_EXTERN hb_bool_t hb_ot_layout_lookup_would_substitute(hb_face_t * face,unsigned int lookup_index,const hb_codepoint_t * glyphs,unsigned int glyphs_length,hb_bool_t zero_context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822913"></a>

## hb_ot_layout_lookup_substitute_closure

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-ot-layout.h, строка 255 · prototype

```
HB_EXTERN void hb_ot_layout_lookup_substitute_closure(hb_face_t * face,unsigned int lookup_index,hb_set_t * glyphs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822914"></a>

## Xhb_ot_layout_lookup_substitute

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-ot-layout.h, строка 263 · prototype

```
HB_EXTERN hb_bool_t Xhb_ot_layout_lookup_substitute(hb_font_t * font,unsigned int lookup_index,const hb_ot_layout_glyph_sequence_t * sequence,unsigned int out_size,hb_codepoint_t * glyphs_out,unsigned int * clusters_out,unsigned int * out_length)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822915"></a>

## hb_ot_layout_has_positioning

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-ot-layout.h, строка 278 · prototype

```
HB_EXTERN hb_bool_t hb_ot_layout_has_positioning(hb_face_t * face)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822916"></a>

## Xhb_ot_layout_lookup_position

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-ot-layout.h, строка 283 · prototype

```
HB_EXTERN hb_bool_t Xhb_ot_layout_lookup_position(hb_font_t * font,unsigned int lookup_index,const hb_ot_layout_glyph_sequence_t * sequence,hb_glyph_position_t * positions)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822917"></a>

## hb_ot_layout_get_size_params

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-ot-layout.h, строка 292 · prototype

```
HB_EXTERN hb_bool_t hb_ot_layout_get_size_params(hb_face_t * face,unsigned int * design_size,unsigned int * subfamily_id,unsigned int * subfamily_name_id,unsigned int * range_start,unsigned int * range_end)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822918"></a>

## hb_ot_shape_glyphs_closure

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-ot-shape.h, строка 40 · prototype

```
HB_BEGIN_DECLS HB_EXTERN void hb_ot_shape_glyphs_closure(hb_font_t * font,hb_buffer_t * buffer,const hb_feature_t * features,unsigned int num_features,hb_set_t * glyphs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822919"></a>

## hb_ot_shape_plan_collect_lookups

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-ot-shape.h, строка 47 · prototype

```
HB_EXTERN void hb_ot_shape_plan_collect_lookups(hb_shape_plan_t * shape_plan,hb_tag_t table_tag,hb_set_t * lookup_indexes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822920"></a>

## hb_ot_tags_from_script

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-ot-tag.h, строка 43 · prototype

```
HB_BEGIN_DECLS HB_EXTERN void hb_ot_tags_from_script(hb_script_t script,hb_tag_t * script_tag_1,hb_tag_t * script_tag_2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822921"></a>

## hb_ot_tag_to_script

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-ot-tag.h, строка 48 · prototype

```
HB_EXTERN hb_script_t hb_ot_tag_to_script(hb_tag_t tag)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822922"></a>

## hb_ot_tag_from_language

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-ot-tag.h, строка 51 · prototype

```
HB_EXTERN hb_tag_t hb_ot_tag_from_language(hb_language_t language)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822923"></a>

## hb_ot_tag_to_language

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-ot-tag.h, строка 54 · prototype

```
HB_EXTERN hb_language_t hb_ot_tag_to_language(hb_tag_t tag)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822924"></a>

## hb_set_create

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-set.h, строка 48 · prototype

```
HB_EXTERN hb_set_t * hb_set_create(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822925"></a>

## hb_set_get_empty

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-set.h, строка 51 · prototype

```
HB_EXTERN hb_set_t * hb_set_get_empty(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822926"></a>

## hb_set_reference

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-set.h, строка 54 · prototype

```
HB_EXTERN hb_set_t * hb_set_reference(hb_set_t * set)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822927"></a>

## hb_set_destroy

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-set.h, строка 57 · prototype

```
HB_EXTERN void hb_set_destroy(hb_set_t * set)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822928"></a>

## hb_set_set_user_data

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-set.h, строка 60 · prototype

```
HB_EXTERN hb_bool_t hb_set_set_user_data(hb_set_t * set,hb_user_data_key_t * key,void * data,hb_destroy_func_t destroy,hb_bool_t replace)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822929"></a>

## hb_set_get_user_data

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-set.h, строка 67 · prototype

```
HB_EXTERN void * hb_set_get_user_data(hb_set_t * set,hb_user_data_key_t * key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822930"></a>

## hb_set_allocation_successful

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-set.h, строка 73 · prototype

```
HB_EXTERN hb_bool_t hb_set_allocation_successful(const hb_set_t * set)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822931"></a>

## hb_set_clear

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-set.h, строка 76 · prototype

```
HB_EXTERN void hb_set_clear(hb_set_t * set)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822932"></a>

## hb_set_is_empty

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-set.h, строка 79 · prototype

```
HB_EXTERN hb_bool_t hb_set_is_empty(const hb_set_t * set)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822933"></a>

## hb_set_has

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-set.h, строка 82 · prototype

```
HB_EXTERN hb_bool_t hb_set_has(const hb_set_t * set,hb_codepoint_t codepoint)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822934"></a>

## hb_set_add

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-set.h, строка 88 · prototype

```
HB_EXTERN void hb_set_add(hb_set_t * set,hb_codepoint_t codepoint)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822935"></a>

## hb_set_add_range

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-set.h, строка 92 · prototype

```
HB_EXTERN void hb_set_add_range(hb_set_t * set,hb_codepoint_t first,hb_codepoint_t last)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822936"></a>

## hb_set_del

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-set.h, строка 97 · prototype

```
HB_EXTERN void hb_set_del(hb_set_t * set,hb_codepoint_t codepoint)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822937"></a>

## hb_set_del_range

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-set.h, строка 101 · prototype

```
HB_EXTERN void hb_set_del_range(hb_set_t * set,hb_codepoint_t first,hb_codepoint_t last)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822938"></a>

## hb_set_is_equal

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-set.h, строка 106 · prototype

```
HB_EXTERN hb_bool_t hb_set_is_equal(const hb_set_t * set,const hb_set_t * other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822939"></a>

## hb_set_set

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-set.h, строка 110 · prototype

```
HB_EXTERN void hb_set_set(hb_set_t * set,const hb_set_t * other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822940"></a>

## hb_set_union

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-set.h, строка 114 · prototype

```
HB_EXTERN void hb_set_union(hb_set_t * set,const hb_set_t * other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822941"></a>

## hb_set_intersect

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-set.h, строка 118 · prototype

```
HB_EXTERN void hb_set_intersect(hb_set_t * set,const hb_set_t * other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822942"></a>

## hb_set_subtract

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-set.h, строка 122 · prototype

```
HB_EXTERN void hb_set_subtract(hb_set_t * set,const hb_set_t * other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822943"></a>

## hb_set_symmetric_difference

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-set.h, строка 126 · prototype

```
HB_EXTERN void hb_set_symmetric_difference(hb_set_t * set,const hb_set_t * other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822944"></a>

## hb_set_invert

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-set.h, строка 130 · prototype

```
HB_EXTERN void hb_set_invert(hb_set_t * set)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822945"></a>

## hb_set_get_population

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-set.h, строка 133 · prototype

```
HB_EXTERN unsigned int hb_set_get_population(const hb_set_t * set)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822946"></a>

## hb_set_get_min

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-set.h, строка 137 · prototype

```
HB_EXTERN hb_codepoint_t hb_set_get_min(const hb_set_t * set)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822947"></a>

## hb_set_get_max

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-set.h, строка 141 · prototype

```
HB_EXTERN hb_codepoint_t hb_set_get_max(const hb_set_t * set)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822948"></a>

## hb_set_next

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-set.h, строка 145 · prototype

```
HB_EXTERN hb_bool_t hb_set_next(const hb_set_t * set,hb_codepoint_t * codepoint)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822949"></a>

## hb_set_next_range

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-set.h, строка 150 · prototype

```
HB_EXTERN hb_bool_t hb_set_next_range(const hb_set_t * set,hb_codepoint_t * first,hb_codepoint_t * last)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822950"></a>

## hb_shape_plan_create

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-shape-plan.h, строка 42 · prototype

```
HB_EXTERN hb_shape_plan_t * hb_shape_plan_create(hb_face_t * face,const hb_segment_properties_t * props,const hb_feature_t * user_features,unsigned int num_user_features,const char * const * shaper_list)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822951"></a>

## hb_shape_plan_create_cached

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-shape-plan.h, строка 49 · prototype

```
HB_EXTERN hb_shape_plan_t * hb_shape_plan_create_cached(hb_face_t * face,const hb_segment_properties_t * props,const hb_feature_t * user_features,unsigned int num_user_features,const char * const * shaper_list)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822952"></a>

## hb_shape_plan_get_empty

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-shape-plan.h, строка 56 · prototype

```
HB_EXTERN hb_shape_plan_t * hb_shape_plan_get_empty(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822953"></a>

## hb_shape_plan_reference

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-shape-plan.h, строка 59 · prototype

```
HB_EXTERN hb_shape_plan_t * hb_shape_plan_reference(hb_shape_plan_t * shape_plan)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822954"></a>

## hb_shape_plan_destroy

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-shape-plan.h, строка 62 · prototype

```
HB_EXTERN void hb_shape_plan_destroy(hb_shape_plan_t * shape_plan)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822955"></a>

## hb_shape_plan_set_user_data

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-shape-plan.h, строка 65 · prototype

```
HB_EXTERN hb_bool_t hb_shape_plan_set_user_data(hb_shape_plan_t * shape_plan,hb_user_data_key_t * key,void * data,hb_destroy_func_t destroy,hb_bool_t replace)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822956"></a>

## hb_shape_plan_get_user_data

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-shape-plan.h, строка 72 · prototype

```
HB_EXTERN void * hb_shape_plan_get_user_data(hb_shape_plan_t * shape_plan,hb_user_data_key_t * key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822957"></a>

## hb_shape_plan_execute

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-shape-plan.h, строка 77 · prototype

```
HB_EXTERN hb_bool_t hb_shape_plan_execute(hb_shape_plan_t * shape_plan,hb_font_t * font,hb_buffer_t * buffer,const hb_feature_t * features,unsigned int num_features)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822958"></a>

## hb_shape_plan_get_shaper

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-shape-plan.h, строка 84 · prototype

```
HB_EXTERN const char * hb_shape_plan_get_shaper(hb_shape_plan_t * shape_plan)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822959"></a>

## hb_feature_from_string

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-shape.h, строка 51 · prototype

```
HB_EXTERN hb_bool_t hb_feature_from_string(const char * str,int len,hb_feature_t * feature)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822960"></a>

## hb_feature_to_string

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-shape.h, строка 55 · prototype

```
HB_EXTERN void hb_feature_to_string(hb_feature_t * feature,char * buf,unsigned int size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822961"></a>

## hb_shape

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-shape.h, строка 60 · prototype

```
HB_EXTERN void hb_shape(hb_font_t * font,hb_buffer_t * buffer,const hb_feature_t * features,unsigned int num_features)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822962"></a>

## hb_shape_full

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-shape.h, строка 66 · prototype

```
HB_EXTERN hb_bool_t hb_shape_full(hb_font_t * font,hb_buffer_t * buffer,const hb_feature_t * features,unsigned int num_features,const char * const * shaper_list)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822963"></a>

## hb_shape_list_shapers

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-shape.h, строка 73 · prototype

```
HB_EXTERN const char ** hb_shape_list_shapers(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822964"></a>

## ucdn_get_unicode_version

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-ucdn/ucdn.h, строка 261 · prototype

```
HB_BEGIN_HEADER const char * ucdn_get_unicode_version(void)
```

Комментарий исходника

```
Return version of the Unicode database.

@return Unicode database version
```

<a id="sym-1822965"></a>

## ucdn_get_combining_class

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-ucdn/ucdn.h, строка 269 · prototype

```
int ucdn_get_combining_class(uint32_t code)
```

Комментарий исходника

```
Get combining class of a codepoint.

@param code Unicode codepoint
@return combining class value, as defined in UAX#44
```

<a id="sym-1822966"></a>

## ucdn_get_east_asian_width

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-ucdn/ucdn.h, строка 277 · prototype

```
int ucdn_get_east_asian_width(uint32_t code)
```

Комментарий исходника

```
Get east-asian width of a codepoint.

@param code Unicode codepoint
@return value according to UCDN_EAST_ASIAN_* and as defined in UAX#11.
```

<a id="sym-1822967"></a>

## ucdn_get_general_category

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-ucdn/ucdn.h, строка 286 · prototype

```
int ucdn_get_general_category(uint32_t code)
```

Комментарий исходника

```
Get general category of a codepoint.

@param code Unicode codepoint
@return value according to UCDN_GENERAL_CATEGORY_* and as defined in
UAX#44.
```

<a id="sym-1822968"></a>

## ucdn_get_bidi_class

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-ucdn/ucdn.h, строка 294 · prototype

```
int ucdn_get_bidi_class(uint32_t code)
```

Комментарий исходника

```
Get bidirectional class of a codepoint.

@param code Unicode codepoint
@return value according to UCDN_BIDI_CLASS_* and as defined in UAX#44.
```

<a id="sym-1822969"></a>

## ucdn_get_script

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-ucdn/ucdn.h, строка 302 · prototype

```
int ucdn_get_script(uint32_t code)
```

Комментарий исходника

```
Get script of a codepoint.

@param code Unicode codepoint
@return value according to UCDN_SCRIPT_* and as defined in UAX#24.
```

<a id="sym-1822970"></a>

## ucdn_get_mirrored

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-ucdn/ucdn.h, строка 310 · prototype

```
int ucdn_get_mirrored(uint32_t code)
```

Комментарий исходника

```
Check if codepoint can be mirrored.

@param code Unicode codepoint
@return 1 if mirrored character exists, otherwise 0
```

<a id="sym-1822971"></a>

## ucdn_mirror

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-ucdn/ucdn.h, строка 319 · prototype

```
uint32_t ucdn_mirror(uint32_t code)
```

Комментарий исходника

```
Mirror a codepoint.

@param code Unicode codepoint
@return mirrored codepoint or the original codepoint if no
mirrored character exists
```

<a id="sym-1822972"></a>

## ucdn_decompose

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-ucdn/ucdn.h, строка 334 · prototype

```
int ucdn_decompose(uint32_t code,uint32_t * a,uint32_t * b)
```

Комментарий исходника

```
Pairwise canonical decomposition of a codepoint. This includes
Hangul Jamo decomposition (see chapter 3.12 of the Unicode core
specification).

Hangul is decomposed into L and V jamos for LV forms, and an
LV precomposed syllable and a T jamo for LVT forms.

@param code Unicode codepoint
@param a filled with first codepoint of decomposition
@param b filled with second codepoint of decomposition, or 0
@return success
```

<a id="sym-1822973"></a>

## ucdn_compat_decompose

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-ucdn/ucdn.h, строка 344 · prototype

```
int ucdn_compat_decompose(uint32_t code,uint32_t * decomposed)
```

Комментарий исходника

```
Compatibility decomposition of a codepoint.

@param code Unicode codepoint
@param decomposed filled with decomposition, must be able to hold 18
characters
@return length of decomposition or 0 in case none exists
```

<a id="sym-1822974"></a>

## ucdn_compose

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-ucdn/ucdn.h, строка 360 · prototype

```
int ucdn_compose(uint32_t * code,uint32_t a,uint32_t b)
```

Комментарий исходника

```
Pairwise canonical composition of two codepoints. This includes
Hangul Jamo composition (see chapter 3.12 of the Unicode core
specification).

Hangul composition expects either L and V jamos, or an LV
precomposed syllable and a T jamo. This is exactly the inverse
of pairwise Hangul decomposition.

@param code filled with composition
@param a first codepoint
@param b second codepoint
@return success
```

<a id="sym-1822975"></a>

## hb_unicode_funcs_get_default

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-unicode.h, строка 178 · prototype

```
HB_EXTERN hb_unicode_funcs_t * hb_unicode_funcs_get_default(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822976"></a>

## hb_unicode_funcs_create

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-unicode.h, строка 182 · prototype

```
HB_EXTERN hb_unicode_funcs_t * hb_unicode_funcs_create(hb_unicode_funcs_t * parent)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822977"></a>

## hb_unicode_funcs_get_empty

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-unicode.h, строка 185 · prototype

```
HB_EXTERN hb_unicode_funcs_t * hb_unicode_funcs_get_empty(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822978"></a>

## hb_unicode_funcs_reference

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-unicode.h, строка 188 · prototype

```
HB_EXTERN hb_unicode_funcs_t * hb_unicode_funcs_reference(hb_unicode_funcs_t * ufuncs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822979"></a>

## hb_unicode_funcs_destroy

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-unicode.h, строка 191 · prototype

```
HB_EXTERN void hb_unicode_funcs_destroy(hb_unicode_funcs_t * ufuncs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822980"></a>

## hb_unicode_funcs_set_user_data

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-unicode.h, строка 194 · prototype

```
HB_EXTERN hb_bool_t hb_unicode_funcs_set_user_data(hb_unicode_funcs_t * ufuncs,hb_user_data_key_t * key,void * data,hb_destroy_func_t destroy,hb_bool_t replace)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822981"></a>

## hb_unicode_funcs_get_user_data

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-unicode.h, строка 202 · prototype

```
HB_EXTERN void * hb_unicode_funcs_get_user_data(hb_unicode_funcs_t * ufuncs,hb_user_data_key_t * key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822982"></a>

## hb_unicode_funcs_make_immutable

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-unicode.h, строка 207 · prototype

```
HB_EXTERN void hb_unicode_funcs_make_immutable(hb_unicode_funcs_t * ufuncs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822983"></a>

## hb_unicode_funcs_is_immutable

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-unicode.h, строка 210 · prototype

```
HB_EXTERN hb_bool_t hb_unicode_funcs_is_immutable(hb_unicode_funcs_t * ufuncs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822984"></a>

## hb_unicode_funcs_get_parent

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-unicode.h, строка 213 · prototype

```
HB_EXTERN hb_unicode_funcs_t * hb_unicode_funcs_get_parent(hb_unicode_funcs_t * ufuncs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822985"></a>

## hb_unicode_funcs_set_combining_class_func

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-unicode.h, строка 289 · prototype

```
HB_EXTERN void hb_unicode_funcs_set_combining_class_func(hb_unicode_funcs_t * ufuncs,hb_unicode_combining_class_func_t func,void * user_data,hb_destroy_func_t destroy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822986"></a>

## hb_unicode_funcs_set_eastasian_width_func

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-unicode.h, строка 305 · prototype

```
HB_EXTERN void hb_unicode_funcs_set_eastasian_width_func(hb_unicode_funcs_t * ufuncs,hb_unicode_eastasian_width_func_t func,void * user_data,hb_destroy_func_t destroy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822987"></a>

## hb_unicode_funcs_set_general_category_func

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-unicode.h, строка 321 · prototype

```
HB_EXTERN void hb_unicode_funcs_set_general_category_func(hb_unicode_funcs_t * ufuncs,hb_unicode_general_category_func_t func,void * user_data,hb_destroy_func_t destroy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822988"></a>

## hb_unicode_funcs_set_mirroring_func

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-unicode.h, строка 337 · prototype

```
HB_EXTERN void hb_unicode_funcs_set_mirroring_func(hb_unicode_funcs_t * ufuncs,hb_unicode_mirroring_func_t func,void * user_data,hb_destroy_func_t destroy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822989"></a>

## hb_unicode_funcs_set_script_func

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-unicode.h, строка 353 · prototype

```
HB_EXTERN void hb_unicode_funcs_set_script_func(hb_unicode_funcs_t * ufuncs,hb_unicode_script_func_t func,void * user_data,hb_destroy_func_t destroy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822990"></a>

## hb_unicode_funcs_set_compose_func

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-unicode.h, строка 369 · prototype

```
HB_EXTERN void hb_unicode_funcs_set_compose_func(hb_unicode_funcs_t * ufuncs,hb_unicode_compose_func_t func,void * user_data,hb_destroy_func_t destroy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822991"></a>

## hb_unicode_funcs_set_decompose_func

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-unicode.h, строка 385 · prototype

```
HB_EXTERN void hb_unicode_funcs_set_decompose_func(hb_unicode_funcs_t * ufuncs,hb_unicode_decompose_func_t func,void * user_data,hb_destroy_func_t destroy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822992"></a>

## hb_unicode_funcs_set_decompose_compatibility_func

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-unicode.h, строка 401 · prototype

```
HB_EXTERN void hb_unicode_funcs_set_decompose_compatibility_func(hb_unicode_funcs_t * ufuncs,hb_unicode_decompose_compatibility_func_t func,void * user_data,hb_destroy_func_t destroy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822993"></a>

## hb_unicode_combining_class

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-unicode.h, строка 413 · prototype

```
HB_EXTERN hb_unicode_combining_class_t hb_unicode_combining_class(hb_unicode_funcs_t * ufuncs,hb_codepoint_t unicode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822994"></a>

## hb_unicode_eastasian_width

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-unicode.h, строка 422 · prototype

```
HB_EXTERN unsigned int hb_unicode_eastasian_width(hb_unicode_funcs_t * ufuncs,hb_codepoint_t unicode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822995"></a>

## hb_unicode_general_category

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-unicode.h, строка 431 · prototype

```
HB_EXTERN hb_unicode_general_category_t hb_unicode_general_category(hb_unicode_funcs_t * ufuncs,hb_codepoint_t unicode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822996"></a>

## hb_unicode_mirroring

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-unicode.h, строка 440 · prototype

```
HB_EXTERN hb_codepoint_t hb_unicode_mirroring(hb_unicode_funcs_t * ufuncs,hb_codepoint_t unicode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822997"></a>

## hb_unicode_script

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-unicode.h, строка 449 · prototype

```
HB_EXTERN hb_script_t hb_unicode_script(hb_unicode_funcs_t * ufuncs,hb_codepoint_t unicode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822998"></a>

## hb_unicode_compose

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-unicode.h, строка 458 · prototype

```
HB_EXTERN hb_bool_t hb_unicode_compose(hb_unicode_funcs_t * ufuncs,hb_codepoint_t a,hb_codepoint_t b,hb_codepoint_t * ab)
```

Реализация для этой записи пока не установлена.

<a id="sym-1822999"></a>

## hb_unicode_decompose

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-unicode.h, строка 469 · prototype

```
HB_EXTERN hb_bool_t hb_unicode_decompose(hb_unicode_funcs_t * ufuncs,hb_codepoint_t ab,hb_codepoint_t * a,hb_codepoint_t * b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1823000"></a>

## hb_unicode_decompose_compatibility

Source/ThirdParty/HarfBuzz/harfbuzz-1.2.4/src/hb-unicode.h, строка 480 · prototype

```
HB_EXTERN unsigned int hb_unicode_decompose_compatibility(hb_unicode_funcs_t * ufuncs,hb_codepoint_t u,hb_codepoint_t * decomposed)
```

Реализация для этой записи пока не установлена.

