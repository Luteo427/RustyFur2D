# Записи 285001–286000

[По модулям](README.md) · [Предыдущий том](symbols-0285.md) · [Следующий том](symbols-0287.md)

<a id="sym-285001"></a>

## ONNX_NAMESPACE::AttributeValue::kind

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 108 · prototype

```
AttributeKind ONNX_NAMESPACE::AttributeValue::kind() const
```

Явное объявление · строки 108–108

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-285002"></a>

## ONNX_NAMESPACE::AttributeValue::clone

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 109 · prototype

```
Ptr ONNX_NAMESPACE::AttributeValue::clone() const
```

Явное объявление · строки 109–109

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-285003"></a>

## ONNX_NAMESPACE::AttributeValue::~AttributeValue

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 110 · prototype

```
ONNX_NAMESPACE::AttributeValue::~AttributeValue()
```

Явное объявление · строки 110–110

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-285004"></a>

## ONNX_NAMESPACE::ScalarAttributeValue::ScalarAttributeValue

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 117 · function

```
ONNX_NAMESPACE::ScalarAttributeValue::ScalarAttributeValue(Symbol name,ConstructorType value_)
```

AST · строки 117–117

```
117 Инициализирует — : AttributeValue(name), value_(value_)
117 Пустое тело функции.
```

<a id="sym-285005"></a>

## ONNX_NAMESPACE::ScalarAttributeValue::value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 118 · function

```
ValueType & ONNX_NAMESPACE::ScalarAttributeValue::value()
```

Границы Ctags · строки 118–120

```
119 Возвращает value_
```

<a id="sym-285006"></a>

## ONNX_NAMESPACE::ScalarAttributeValue::clone

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 121 · function

```
Ptr ONNX_NAMESPACE::ScalarAttributeValue::clone() const
```

AST · строки 121–123

```
122 Возвращает Ptr(new ScalarAttributeValue(name, value_))
```

<a id="sym-285007"></a>

## ONNX_NAMESPACE::ScalarAttributeValue::kind

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 124 · function

```
AttributeKind ONNX_NAMESPACE::ScalarAttributeValue::kind() const
```

AST · строки 124–126

```
125 Возвращает Kind
```

<a id="sym-285008"></a>

## ONNX_NAMESPACE::VectorAttributeValue::VectorAttributeValue

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 136 · function

```
ONNX_NAMESPACE::VectorAttributeValue::VectorAttributeValue(Symbol name,ConstructorType value_)
```

AST · строки 136–136

```
136 Инициализирует — : AttributeValue(name), value_(std::move(value_))
136 Пустое тело функции.
```

<a id="sym-285009"></a>

## ONNX_NAMESPACE::VectorAttributeValue::value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 137 · function

```
ValueType & ONNX_NAMESPACE::VectorAttributeValue::value()
```

Границы Ctags · строки 137–139

```
138 Возвращает value_
```

<a id="sym-285010"></a>

## ONNX_NAMESPACE::VectorAttributeValue::kind

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 140 · function

```
AttributeKind ONNX_NAMESPACE::VectorAttributeValue::kind() const
```

AST · строки 140–142

```
141 Возвращает Kind
```

<a id="sym-285011"></a>

## ONNX_NAMESPACE::VectorAttributeValue::clone

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 143 · function

```
std::unique_ptr<AttributeValue> ONNX_NAMESPACE::VectorAttributeValue::clone() const
```

AST · строки 143–146

```
144 Объявляет — auto copy = value_;
145 Возвращает Ptr(new VectorAttributeValue(name, std::move(copy)))
```

<a id="sym-285012"></a>

## ONNX_NAMESPACE::Attributes::Attributes

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 171 · function

```
ONNX_NAMESPACE::Attributes::Attributes()
```

AST · строки 171–171

```
171 Пустое тело функции.
```

<a id="sym-285013"></a>

## ONNX_NAMESPACE::Attributes::copyAttributes

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 172 · function

```
void ONNX_NAMESPACE::Attributes::copyAttributes(const Attributes & rhs)
```

AST · строки 172–178

```
173 Вызывает values_.clear()
174 Вызывает values_.reserve(rhs.values_.size())
175 Перебор — for (auto& i : rhs.values_)
176   Вызывает values_.push_back(i->clone())
```

<a id="sym-285014"></a>

## ONNX_NAMESPACE::Attributes::hasAttribute

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 179 · function

```
bool ONNX_NAMESPACE::Attributes::hasAttribute(Symbol name) const
```

AST · строки 179–181

```
180 Возвращает find(name, false) != values_.end()
```

<a id="sym-285015"></a>

## ONNX_NAMESPACE::Attributes::kindOf

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 182 · function

```
AttributeKind ONNX_NAMESPACE::Attributes::kindOf(Symbol name) const
```

AST · строки 182–184

```
183 Возвращает (*find(name, true))->kind()
```

<a id="sym-285016"></a>

## ONNX_NAMESPACE::Attributes::removeAttribute

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 185 · function

```
Derived * ONNX_NAMESPACE::Attributes::removeAttribute(Symbol name)
```

AST · строки 185–188

```
186 Вызывает values_.erase(find(name, true))
187 Возвращает This()
```

<a id="sym-285017"></a>

## ONNX_NAMESPACE::Attributes::hasAttributes

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 189 · function

```
bool ONNX_NAMESPACE::Attributes::hasAttributes() const
```

AST · строки 189–191

```
190 Возвращает !values_.empty()
```

<a id="sym-285018"></a>

## ONNX_NAMESPACE::Attributes::attributeNames

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 193 · function

```
std::vector<Symbol> ONNX_NAMESPACE::Attributes::attributeNames() const
```

AST · строки 193–199

```
194 Объявляет — std::vector<Symbol> names;
195 Вызывает names.reserve(values_.size())
196 Перебор — for (auto& a : values_)
197   Вызывает names.push_back(a->name)
198 Возвращает names
```

<a id="sym-285019"></a>

## ONNX_NAMESPACE::Attributes::This

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 224 · function

```
Derived * ONNX_NAMESPACE::Attributes::This()
```

AST · строки 224–226

```
225 Возвращает static_cast<Derived*>(this)
```

<a id="sym-285020"></a>

## ONNX_NAMESPACE::Attributes::set

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 228 · function

```
Derived * ONNX_NAMESPACE::Attributes::set(Symbol name,typename T::ConstructorType v)
```

AST · строки 228–237

```
229 Объявляет — auto it = find(name, false);
230 Объявляет — auto nv = AVPtr(new T(name, std::forward<typename T::ConstructorType>(v)));
231 Если (it == values_.end())
232   Вызывает values_.push_back(std::move(nv))
233 Иначе
234   Записывает в *it значение std::move(nv)
236 Возвращает This()
```

<a id="sym-285021"></a>

## ONNX_NAMESPACE::Attributes::get

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 239 · function

```
T::ValueType & ONNX_NAMESPACE::Attributes::get(Symbol name) const
```

Границы Ctags · строки 239–243

```
240 Объявляет — auto it = find(name, true);
241 Объявляет — T* child = static_cast<T*>(it->get());
242 Возвращает child->value()
```

<a id="sym-285022"></a>

## ONNX_NAMESPACE::Attributes::find

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 250 · function

```
iterator ONNX_NAMESPACE::Attributes::find(Symbol name,bool required)
```

AST · строки 250–254

```
251 Объявляет — auto it = std::find_if(values_.begin(), values_.end(), [&](const AVPtr& v) { return v->name == name; });
252 Вызывает ONNX_ASSERT(!required || it != values_.end())
253 Возвращает it
```

<a id="sym-285023"></a>

## ONNX_NAMESPACE::Attributes::find::__anon618226c50102

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 251 · function

```
ONNX_NAMESPACE::Attributes::find::__anon618226c50102(const AVPtr& v)
```

Лямбда AST · строки 251–251

```
251 Захват лямбды — [&]
251 Возвращает v->name == name
```

<a id="sym-285024"></a>

## ONNX_NAMESPACE::Attributes::find

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 256 · function

```
const_iterator ONNX_NAMESPACE::Attributes::find(Symbol name,bool required) const
```

AST · строки 256–266

```
257 Объявляет — auto it = std::find_if(values_.begin(), values_.end(), [&](const AVPtr& v) { return v->name == name; });
258 Вызывает ONNX_ASSERTM( !required || it != values_.end(), "%s:%u: %s: required undefined attribute '%s'", __FILE__, __LINE__, __func__, name.toString())
265 Возвращает it
```

<a id="sym-285025"></a>

## ONNX_NAMESPACE::Attributes::find::__anon618226c50202

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 257 · function

```
ONNX_NAMESPACE::Attributes::find::__anon618226c50202(const AVPtr& v)
```

Лямбда AST · строки 257–257

```
257 Захват лямбды — [&]
257 Возвращает v->name == name
```

<a id="sym-285026"></a>

## ONNX_NAMESPACE::Use::Use

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 273 · function

```
ONNX_NAMESPACE::Use::Use(Node * user,size_t offset)
```

AST · строки 273–273

```
273 Инициализирует — : user(user), offset(offset)
273 Пустое тело функции.
```

<a id="sym-285027"></a>

## ONNX_NAMESPACE::operator ==

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 278 · function

```
bool ONNX_NAMESPACE::operator ==(const Use & a,const Use & b)
```

AST · строки 278–280

```
279 Возвращает a.user == b.user && a.offset == b.offset
```

<a id="sym-285028"></a>

## ONNX_NAMESPACE::Value::ONNX_DISALLOW_COPY_AND_ASSIGN

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 290 · prototype

```
ONNX_NAMESPACE::Value::ONNX_DISALLOW_COPY_AND_ASSIGN(Value)
```

[Одноимённые определения макроса](macros.md#macro-1603)

<a id="sym-285029"></a>

## ONNX_NAMESPACE::Value::Value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 291 · prototype

```
ONNX_NAMESPACE::Value::Value(Node * node_,size_t offset_)
```

[Разбор связанной реализации](symbols-0286.md#sym-285185)

<a id="sym-285030"></a>

## ONNX_NAMESPACE::Value::Value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 292 · prototype

```
ONNX_NAMESPACE::Value::Value(Value &&)
```

Явное объявление · строки 292–292

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-285031"></a>

## ONNX_NAMESPACE::Value::operator =

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 293 · prototype

```
Value & ONNX_NAMESPACE::Value::operator =(Value &&)
```

Явное объявление · строки 293–293

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-285032"></a>

## ONNX_NAMESPACE::Value::~Value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 294 · prototype

```
ONNX_NAMESPACE::Value::~Value()
```

Явное объявление · строки 294–294

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-285033"></a>

## ONNX_NAMESPACE::Value::setElemType

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 311 · function

```
Value * ONNX_NAMESPACE::Value::setElemType(int32_t elem_type)
```

AST · строки 311–314

```
312 Записывает в elem_type_ значение elem_type
313 Возвращает this
```

<a id="sym-285034"></a>

## ONNX_NAMESPACE::Value::elemType

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 315 · function

```
int32_t ONNX_NAMESPACE::Value::elemType() const
```

AST · строки 315–317

```
316 Возвращает elem_type_
```

<a id="sym-285035"></a>

## ONNX_NAMESPACE::Value::has_sizes

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 318 · function

```
bool ONNX_NAMESPACE::Value::has_sizes() const
```

AST · строки 318–320

```
319 Возвращает has_sizes_
```

<a id="sym-285036"></a>

## ONNX_NAMESPACE::Value::setSizes

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 321 · function

```
Value * ONNX_NAMESPACE::Value::setSizes(std::vector<Dimension> sizes)
```

AST · строки 321–325

```
322 Записывает в has_sizes_ значение true
323 Записывает в sizes_ значение std::move(sizes)
324 Возвращает this
```

<a id="sym-285037"></a>

## ONNX_NAMESPACE::Value::wipeSizes

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 326 · function

```
Value * ONNX_NAMESPACE::Value::wipeSizes()
```

AST · строки 326–330

```
327 Записывает в has_sizes_ значение false
328 Записывает в sizes_ значение std::vector<Dimension>()
329 Возвращает this
```

<a id="sym-285038"></a>

## ONNX_NAMESPACE::Value::sizes

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 331 · function

```
const std::vector<Dimension> & ONNX_NAMESPACE::Value::sizes() const
```

Границы Ctags · строки 331–333

```
332 Возвращает sizes_
```

<a id="sym-285039"></a>

## ONNX_NAMESPACE::Value::unique

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 334 · function

```
size_t ONNX_NAMESPACE::Value::unique() const
```

AST · строки 334–336

```
335 Возвращает unique_
```

<a id="sym-285040"></a>

## ONNX_NAMESPACE::Value::has_unique_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 337 · function

```
bool ONNX_NAMESPACE::Value::has_unique_name() const
```

AST · строки 337–339

```
338 Возвращает has_unique_name_
```

<a id="sym-285041"></a>

## ONNX_NAMESPACE::Value::uniqueName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 340 · function

```
std::string ONNX_NAMESPACE::Value::uniqueName() const
```

AST · строки 340–344

```
341 Если (has_unique_name())
342   Возвращает unique_name_
343 Возвращает ONNX_NAMESPACE::to_string(unique())
```

<a id="sym-285042"></a>

## ONNX_NAMESPACE::Value::setUniqueName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 345 · prototype

```
Value * ONNX_NAMESPACE::Value::setUniqueName(const std::string & name,bool rename_subgraph_captured_nodes=true)
```

[Разбор связанной реализации](symbols-0286.md#sym-285188)

<a id="sym-285043"></a>

## ONNX_NAMESPACE::Value::setStage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 346 · function

```
Value * ONNX_NAMESPACE::Value::setStage(size_t s)
```

AST · строки 346–349

```
347 Записывает в stage_ значение s
348 Возвращает this
```

<a id="sym-285044"></a>

## ONNX_NAMESPACE::Value::stage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 350 · function

```
size_t ONNX_NAMESPACE::Value::stage() const
```

AST · строки 350–352

```
351 Возвращает stage_
```

<a id="sym-285045"></a>

## ONNX_NAMESPACE::Value::node

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 353 · function

```
Node * ONNX_NAMESPACE::Value::node()
```

AST · строки 353–355

```
354 Возвращает node_
```

<a id="sym-285046"></a>

## ONNX_NAMESPACE::Value::offset

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 356 · function

```
size_t ONNX_NAMESPACE::Value::offset() const
```

AST · строки 356–358

```
357 Возвращает offset_
```

<a id="sym-285047"></a>

## ONNX_NAMESPACE::Value::node

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 359 · function

```
const Node * ONNX_NAMESPACE::Value::node() const
```

AST · строки 359–361

```
360 Возвращает node_
```

<a id="sym-285048"></a>

## ONNX_NAMESPACE::Value::owningGraph

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 362 · prototype

```
Graph * ONNX_NAMESPACE::Value::owningGraph()
```

[Разбор связанной реализации](symbols-0286.md#sym-285186)

<a id="sym-285049"></a>

## ONNX_NAMESPACE::Value::owningGraph

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 363 · prototype

```
const Graph * ONNX_NAMESPACE::Value::owningGraph() const
```

[Разбор связанной реализации](symbols-0286.md#sym-285187)

<a id="sym-285050"></a>

## ONNX_NAMESPACE::Value::uses

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 365 · prototype

```
const use_list ONNX_NAMESPACE::Value::uses() const
```

[Разбор связанной реализации](symbols-0286.md#sym-285200)

Комментарий исходника

```
TODO: make this more const correct
```

<a id="sym-285051"></a>

## ONNX_NAMESPACE::Value::replaceAllUsesWith

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 376 · prototype

```
void ONNX_NAMESPACE::Value::replaceAllUsesWith(Value * newValue)
```

[Разбор связанной реализации](symbols-0286.md#sym-285190)

Комментарий исходника

```
Replaces all uses of this node with 'newValue'.

Given:   %3 = f(%1, %2)
%4 = g(%3)
%5 = h(%3, %3)
Execute: %3.replaceAllUsesWith(%6)
Result:  %3 = f(%1, %2)
%4 = g(%6)
%5 = h(%6, %6)
```

<a id="sym-285052"></a>

## ONNX_NAMESPACE::Value::copyMetadata

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 378 · function

```
Value * ONNX_NAMESPACE::Value::copyMetadata(Value * from)
```

AST · строки 378–385

```
379 Вызывает setElemType(from->elemType())
380 Вызывает setSizes(from->sizes())
381 Если (from->has_unique_name())
382   Вызывает setUniqueName(from->uniqueName())
384 Возвращает this
```

<a id="sym-285053"></a>

## ONNX_NAMESPACE::Node::ONNX_DISALLOW_COPY_AND_ASSIGN

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 389 · prototype

```
ONNX_NAMESPACE::Node::ONNX_DISALLOW_COPY_AND_ASSIGN(Node)
```

[Одноимённые определения макроса](macros.md#macro-1603)

<a id="sym-285054"></a>

## ONNX_NAMESPACE::Node::next

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 407 · function

```
Node * & ONNX_NAMESPACE::Node::next()
```

Возвращает результат индексирования next_in_graph значением kNextDirection. Проверка допустимости индекса внутри оператора [] зависит от типа next_in_graph.

Границы Ctags · строки 407–409

```
408 Возвращает next_in_graph[kNextDirection]
```

<a id="sym-285055"></a>

## ONNX_NAMESPACE::Node::prev

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 410 · function

```
Node * & ONNX_NAMESPACE::Node::prev()
```

Возвращает результат индексирования next_in_graph значением kPrevDirection. Проверка допустимости индекса внутри оператора [] зависит от типа next_in_graph.

Границы Ctags · строки 410–412

```
411 Возвращает next_in_graph[kPrevDirection]
```

<a id="sym-285056"></a>

## ONNX_NAMESPACE::Node::next

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 413 · function

```
Node * const & ONNX_NAMESPACE::Node::next() const
```

Возвращает результат индексирования next_in_graph значением kNextDirection. Проверка допустимости индекса внутри оператора [] зависит от типа next_in_graph.

Границы Ctags · строки 413–415

```
414 Возвращает next_in_graph[kNextDirection]
```

<a id="sym-285057"></a>

## ONNX_NAMESPACE::Node::prev

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 416 · function

```
Node * const & ONNX_NAMESPACE::Node::prev() const
```

Возвращает результат индексирования next_in_graph значением kPrevDirection. Проверка допустимости индекса внутри оператора [] зависит от типа next_in_graph.

Границы Ctags · строки 416–418

```
417 Возвращает next_in_graph[kPrevDirection]
```

<a id="sym-285058"></a>

## ONNX_NAMESPACE::Node::Node

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 433 · prototype

```
ONNX_NAMESPACE::Node::Node(Graph * graph_,NodeKind kind_)
```

[Разбор связанной реализации](symbols-0286.md#sym-285192)

<a id="sym-285059"></a>

## ONNX_NAMESPACE::Node::has_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 436 · function

```
bool ONNX_NAMESPACE::Node::has_name() const
```

AST · строки 436–438

```
437 Возвращает has_name_
```

<a id="sym-285060"></a>

## ONNX_NAMESPACE::Node::name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 439 · function

```
const std::string & ONNX_NAMESPACE::Node::name() const
```

Границы Ctags · строки 439–441

```
440 Возвращает name_
```

<a id="sym-285061"></a>

## ONNX_NAMESPACE::Node::setName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 442 · function

```
void ONNX_NAMESPACE::Node::setName(std::string name)
```

AST · строки 442–445

```
443 Записывает в has_name_ значение true
444 Записывает в name_ значение std::move(name)
```

<a id="sym-285062"></a>

## ONNX_NAMESPACE::Node::has_domain

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 446 · function

```
bool ONNX_NAMESPACE::Node::has_domain() const
```

AST · строки 446–448

```
447 Возвращает has_domain_
```

<a id="sym-285063"></a>

## ONNX_NAMESPACE::Node::domain

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 449 · function

```
const std::string & ONNX_NAMESPACE::Node::domain() const
```

Границы Ctags · строки 449–451

```
450 Возвращает domain_
```

<a id="sym-285064"></a>

## ONNX_NAMESPACE::Node::setDomain

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 452 · function

```
void ONNX_NAMESPACE::Node::setDomain(std::string domain)
```

AST · строки 452–455

```
453 Записывает в has_domain_ значение true
454 Записывает в domain_ значение std::move(domain)
```

<a id="sym-285065"></a>

## ONNX_NAMESPACE::Node::has_doc_string

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 456 · function

```
bool ONNX_NAMESPACE::Node::has_doc_string() const
```

AST · строки 456–458

```
457 Возвращает has_doc_string_
```

<a id="sym-285066"></a>

## ONNX_NAMESPACE::Node::docString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 459 · function

```
const std::string & ONNX_NAMESPACE::Node::docString() const
```

Границы Ctags · строки 459–461

```
460 Возвращает doc_string_
```

<a id="sym-285067"></a>

## ONNX_NAMESPACE::Node::setDocString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 462 · function

```
void ONNX_NAMESPACE::Node::setDocString(std::string doc_string)
```

AST · строки 462–465

```
463 Записывает в has_doc_string_ значение true
464 Записывает в doc_string_ значение std::move(doc_string)
```

<a id="sym-285068"></a>

## ONNX_NAMESPACE::Node::kind

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 466 · function

```
NodeKind ONNX_NAMESPACE::Node::kind() const
```

AST · строки 466–468

```
467 Возвращает kind_
```

<a id="sym-285069"></a>

## ONNX_NAMESPACE::Node::owningGraph

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 469 · function

```
Graph * ONNX_NAMESPACE::Node::owningGraph()
```

AST · строки 469–471

```
470 Возвращает graph_
```

<a id="sym-285070"></a>

## ONNX_NAMESPACE::Node::owningGraph

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 472 · function

```
const Graph * ONNX_NAMESPACE::Node::owningGraph() const
```

AST · строки 472–474

```
473 Возвращает graph_
```

<a id="sym-285071"></a>

## ONNX_NAMESPACE::Node::stage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 475 · function

```
size_t ONNX_NAMESPACE::Node::stage() const
```

AST · строки 475–477

```
476 Возвращает stage_
```

<a id="sym-285072"></a>

## ONNX_NAMESPACE::Node::setStage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 478 · function

```
Node * ONNX_NAMESPACE::Node::setStage(size_t s)
```

AST · строки 478–481

```
479 Записывает в stage_ значение s
480 Возвращает this
```

<a id="sym-285073"></a>

## ONNX_NAMESPACE::Node::inputs

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 488 · function

```
ArrayRef<Value * > ONNX_NAMESPACE::Node::inputs()
```

AST · строки 488–490

```
489 Возвращает inputs_
```

<a id="sym-285074"></a>

## ONNX_NAMESPACE::Node::inputs

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 491 · function

```
ArrayRef<const Value * > ONNX_NAMESPACE::Node::inputs() const
```

AST · строки 491–495

```
494 Возвращает {inputs_.data(), inputs_.size()}
```

<a id="sym-285075"></a>

## ONNX_NAMESPACE::Node::outputs

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 502 · function

```
ArrayRef<Value * > ONNX_NAMESPACE::Node::outputs()
```

AST · строки 502–504

```
503 Возвращает outputs_
```

<a id="sym-285076"></a>

## ONNX_NAMESPACE::Node::outputs

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 505 · function

```
ArrayRef<const Value * > ONNX_NAMESPACE::Node::outputs() const
```

AST · строки 505–509

```
508 Возвращает {outputs_.data(), outputs_.size()}
```

<a id="sym-285077"></a>

## ONNX_NAMESPACE::Node::hasUses

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 510 · function

```
bool ONNX_NAMESPACE::Node::hasUses() const
```

AST · строки 510–516

```
511 Перебор — for (auto o : outputs())
512   Если (!o->uses().empty())
513     Возвращает true
515 Возвращает false
```

<a id="sym-285078"></a>

## ONNX_NAMESPACE::Node::replaceAllUsesWith

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 517 · function

```
void ONNX_NAMESPACE::Node::replaceAllUsesWith(Node * n)
```

AST · строки 517–523

```
518 Вызывает ONNX_ASSERT(outputs().size() == n->outputs().size())
519 Объявляет — size_t nOutputs = outputs().size();
520 Цикл — for (size_t i = 0; i < nOutputs; i++)
521   Вызывает outputs()[i]->replaceAllUsesWith(n->outputs()[i])
```

<a id="sym-285079"></a>

## ONNX_NAMESPACE::Node::input

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 526 · function

```
Value * ONNX_NAMESPACE::Node::input()
```

AST · строки 526–529

```
527 Вызывает ONNX_ASSERT(inputs_.size() == 1)
528 Возвращает inputs_.at(0)
```

<a id="sym-285080"></a>

## ONNX_NAMESPACE::Node::output

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 530 · function

```
Value * ONNX_NAMESPACE::Node::output()
```

AST · строки 530–533

```
531 Вызывает ONNX_ASSERT(outputs_.size() == 1)
532 Возвращает outputs_.at(0)
```

<a id="sym-285081"></a>

## ONNX_NAMESPACE::Node::input

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 534 · function

```
const Value * ONNX_NAMESPACE::Node::input() const
```

AST · строки 534–537

```
535 Вызывает ONNX_ASSERT(inputs_.size() == 1)
536 Возвращает inputs_.at(0)
```

<a id="sym-285082"></a>

## ONNX_NAMESPACE::Node::output

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 538 · function

```
Value * ONNX_NAMESPACE::Node::output() const
```

AST · строки 538–541

```
539 Вызывает ONNX_ASSERT(outputs_.size() == 1)
540 Возвращает outputs_.at(0)
```

<a id="sym-285083"></a>

## ONNX_NAMESPACE::Node::input

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 543 · function

```
Value * ONNX_NAMESPACE::Node::input(size_t i)
```

Возвращает результат inputs_.at с аргументами i. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 543–545

```
544 Возвращает inputs_.at(i)
```

<a id="sym-285084"></a>

## ONNX_NAMESPACE::Node::input

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 546 · function

```
const Value * ONNX_NAMESPACE::Node::input(size_t i) const
```

Возвращает результат inputs_.at с аргументами i. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 546–548

```
547 Возвращает inputs_.at(i)
```

<a id="sym-285085"></a>

## ONNX_NAMESPACE::Node::addInput

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 570 · function

```
Value * ONNX_NAMESPACE::Node::addInput(Value * node)
```

AST · строки 570–575

```
571 Вызывает ONNX_ASSERT(graph_ == node->owningGraph())
572 Вызывает node->uses_in_current_graph_.emplace_back(this, inputs_.size())
573 Вызывает inputs_.push_back(node)
574 Возвращает node
```

<a id="sym-285086"></a>

## ONNX_NAMESPACE::Node::replaceInput

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 583 · function

```
Value * ONNX_NAMESPACE::Node::replaceInput(size_t i,Value * newValue)
```

AST · строки 583–589

```
584 Вызывает ONNX_ASSERT(newValue->owningGraph() == graph_)
585 Объявляет — Value* old = dropInput(i);
586 Записывает в inputs_[i] значение newValue
587 Вызывает newValue->uses_in_current_graph_.emplace_back(this, i)
588 Возвращает old
```

<a id="sym-285087"></a>

## ONNX_NAMESPACE::Node::replaceInputWith

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 597 · function

```
void ONNX_NAMESPACE::Node::replaceInputWith(Value * from,Value * to)
```

AST · строки 597–606

```
598 Вызывает ONNX_ASSERT(from->owningGraph() == graph_)
599 Вызывает ONNX_ASSERT(to->owningGraph() == graph_)
600 Объявляет — size_t i = 0;
601 Перебор — for (auto input : inputs())
602   Если (input == from)
603     Вызывает replaceInput(i, to)
604   Операция — i++
```

<a id="sym-285088"></a>

## ONNX_NAMESPACE::Node::addOutput

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 608 · function

```
Value * ONNX_NAMESPACE::Node::addOutput()
```

AST · строки 608–611

```
609 Вызывает outputs_.push_back(new Value(this, outputs_.size()))
610 Возвращает outputs_.back()
```

<a id="sym-285089"></a>

## ONNX_NAMESPACE::Node::eraseOutput

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 613 · prototype

```
void ONNX_NAMESPACE::Node::eraseOutput(size_t i)
```

[Разбор связанной реализации](symbols-0286.md#sym-285193)

<a id="sym-285090"></a>

## ONNX_NAMESPACE::Node::insertBefore

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 625 · function

```
Node * ONNX_NAMESPACE::Node::insertBefore(Node * n)
```

AST · строки 625–629

```
626 Вызывает ONNX_ASSERT(n->inGraphList())
627 Вызывает insertAfter(n->prev())
628 Возвращает this
```

<a id="sym-285091"></a>

## ONNX_NAMESPACE::Node::insertAfter

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 641 · function

```
Node * ONNX_NAMESPACE::Node::insertAfter(Node * n)
```

AST · строки 641–649

```
642 Вызывает ONNX_ASSERT(!inGraphList() && n->inGraphList())
643 Объявляет — Node* next = n->next();
644 Записывает в n->next() значение this
645 Записывает в this->prev() значение n
646 Записывает в this->next() значение next
647 Записывает в next->prev() значение this
648 Возвращает this
```

<a id="sym-285092"></a>

## ONNX_NAMESPACE::Node::moveAfter

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 659 · function

```
void ONNX_NAMESPACE::Node::moveAfter(Node * n)
```

AST · строки 659–662

```
660 Вызывает removeFromList()
661 Вызывает insertAfter(n)
```

<a id="sym-285093"></a>

## ONNX_NAMESPACE::Node::moveBefore

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 671 · function

```
void ONNX_NAMESPACE::Node::moveBefore(Node * n)
```

AST · строки 671–674

```
672 Вызывает removeFromList()
673 Вызывает insertBefore(n)
```

<a id="sym-285094"></a>

## ONNX_NAMESPACE::Node::removeInput

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 684 · function

```
void ONNX_NAMESPACE::Node::removeInput(size_t i)
```

AST · строки 684–693

```
685 Вызывает dropInput(i)
688 Цикл — for (size_t j = i + 1; j < inputs_.size(); j++)
689   Объявляет — auto it = findUseForInput(j);
690   Операция — it->offset--
692 Вызывает inputs_.erase(inputs_.begin() + i)
```

<a id="sym-285095"></a>

## ONNX_NAMESPACE::Node::removeAllInputs

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 700 · function

```
void ONNX_NAMESPACE::Node::removeAllInputs()
```

AST · строки 700–704

```
701 Цикл — for (size_t i = 0; i < inputs().size(); ++i)
702   Вызывает dropInput(i)
703 Вызывает inputs_.clear()
```

<a id="sym-285096"></a>

## ONNX_NAMESPACE::Node::isBefore

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 707 · prototype

```
bool ONNX_NAMESPACE::Node::isBefore(Node * n)
```

[Разбор связанной реализации](symbols-0286.md#sym-285194)

Комментарий исходника

```
Check whether this node is before node n in the graph.
```

<a id="sym-285097"></a>

## ONNX_NAMESPACE::Node::iterator

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 711 · prototype

```
graph_node_list_iterator ONNX_NAMESPACE::Node::iterator()
```

[Разбор связанной реализации](symbols-0286.md#sym-285196)

Комментарий исходника

```
iterators of the node list starting at this node
useful for resuming a search starting at this node
```

<a id="sym-285098"></a>

## ONNX_NAMESPACE::Node::reverseIterator

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 712 · prototype

```
graph_node_list_iterator ONNX_NAMESPACE::Node::reverseIterator()
```

[Разбор связанной реализации](symbols-0286.md#sym-285197)

<a id="sym-285099"></a>

## ONNX_NAMESPACE::Node::iterator

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 713 · prototype

```
const_graph_node_list_iterator ONNX_NAMESPACE::Node::iterator() const
```

[Разбор связанной реализации](symbols-0286.md#sym-285198)

<a id="sym-285100"></a>

## ONNX_NAMESPACE::Node::reverseIterator

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 714 · prototype

```
const_graph_node_list_iterator ONNX_NAMESPACE::Node::reverseIterator() const
```

[Разбор связанной реализации](symbols-0286.md#sym-285199)

<a id="sym-285101"></a>

## ONNX_NAMESPACE::Node::destroy

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 724 · prototype

```
void ONNX_NAMESPACE::Node::destroy()
```

[Разбор связанной реализации](symbols-0286.md#sym-285195)

Комментарий исходника

```
Remove 'this' from the instruction list and deallocate it.

Invariant: no outputs of 'this' may have any uses.

Given: %2 = f(%1)
%3 = g(%1)
Execute: %2.destroy()
Result: %3 = g(%1)
```

<a id="sym-285102"></a>

## ONNX_NAMESPACE::Node::cast

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 733 · function

```
T * ONNX_NAMESPACE::Node::cast()
```

AST · строки 733–737

```
734 Если (T::Kind == kind())
735   Возвращает static_cast<T*>(this)
736 Возвращает nullptr
```

<a id="sym-285103"></a>

## ONNX_NAMESPACE::Node::expect

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 739 · function

```
T * ONNX_NAMESPACE::Node::expect()
```

AST · строки 739–742

```
740 Вызывает ONNX_ASSERTM(T::Kind == kind(), "expected a %s but found a %s", T::Kind.toString(), kind().toString())
741 Возвращает static_cast<T*>(this)
```

<a id="sym-285104"></a>

## ONNX_NAMESPACE::Node::~Node

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 744 · prototype

```
ONNX_NAMESPACE::Node::~Node()
```

Явное объявление · строки 744–744

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-285105"></a>

## ONNX_NAMESPACE::Node::findUseForInput

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 748 · function

```
use_list::iterator ONNX_NAMESPACE::Node::findUseForInput(size_t i)
```

AST · строки 748–755

```
749 Объявляет — auto& input_uses = inputs_[i]->uses_in_current_graph_;
752 Объявляет — auto use_it = std::find(input_uses.begin(), input_uses.end(), Use(this, i));
753 Вызывает ONNX_ASSERT(use_it != input_uses.end())
754 Возвращает use_it
```

<a id="sym-285106"></a>

## ONNX_NAMESPACE::Node::dropInput

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 760 · function

```
Value * ONNX_NAMESPACE::Node::dropInput(size_t i)
```

AST · строки 760–767

```
761 Вызывает ONNX_ASSERT(i < inputs_.size())
762 Объявляет — auto input_node = inputs_[i];
763 Объявляет — auto use_it = findUseForInput(i);
764 Вызывает input_node->uses_in_current_graph_.erase(use_it)
765 Записывает в inputs_[i] значение nullptr
766 Возвращает input_node
```

<a id="sym-285107"></a>

## ONNX_NAMESPACE::Node::inGraphList

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 769 · function

```
bool ONNX_NAMESPACE::Node::inGraphList() const
```

AST · строки 769–772

```
770 Вызывает ONNX_ASSERT(next() != nullptr || prev() == nullptr)
771 Возвращает next() != nullptr
```

<a id="sym-285108"></a>

## ONNX_NAMESPACE::Node::removeFromList

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 773 · function

```
void ONNX_NAMESPACE::Node::removeFromList()
```

AST · строки 773–781

```
774 Вызывает ONNX_ASSERT(inGraphList())
775 Объявляет — Node* next = this->next();
776 Объявляет — Node* prev = this->prev();
777 Записывает в prev->next() значение next
778 Записывает в next->prev() значение prev
779 Записывает в this->next() значение nullptr
780 Записывает в this->prev() значение nullptr
```

<a id="sym-285109"></a>

## ONNX_NAMESPACE::Node::allocNewInstance

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 789 · function

```
Node * ONNX_NAMESPACE::Node::allocNewInstance(Graph * g)
```

AST · строки 789–791

```
790 Возвращает new Node(g, kind())
```

<a id="sym-285110"></a>

## ONNX_NAMESPACE::Node::cloneFrom

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 799 · function

```
void ONNX_NAMESPACE::Node::cloneFrom(Node * s)
```

Передаёт управление copyAttributes с аргументами *s. Сам вызов записан как отдельная инструкция.

AST · строки 799–801

```
800 Вызывает copyAttributes(*s)
```

<a id="sym-285111"></a>

## ONNX_NAMESPACE::OpSetID::OpSetID

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 812 · function

```
ONNX_NAMESPACE::OpSetID::OpSetID(const OperatorSetIdProto & proto)
```

AST · строки 812–812

```
812 Инициализирует — : domain_(proto.domain()), version_(proto.version())
812 Пустое тело функции.
```

<a id="sym-285112"></a>

## ONNX_NAMESPACE::OpSetID::OpSetID

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 815 · function

```
ONNX_NAMESPACE::OpSetID::OpSetID(const int64_t version)
```

AST · строки 815–815

```
815 Инициализирует — : domain_(""), version_(version)
815 Пустое тело функции.
```

<a id="sym-285113"></a>

## ONNX_NAMESPACE::OpSetID::OpSetID

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 817 · function

```
ONNX_NAMESPACE::OpSetID::OpSetID(const std::string & domain,int64_t version)
```

AST · строки 817–817

```
817 Инициализирует — : domain_(domain), version_(version)
817 Пустое тело функции.
```

<a id="sym-285114"></a>

## ONNX_NAMESPACE::OpSetID::toString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 820 · function

```
std::string ONNX_NAMESPACE::OpSetID::toString() const
```

AST · строки 820–822

```
821 Возвращает domain_ + "$" + ONNX_NAMESPACE::to_string(version_)
```

<a id="sym-285115"></a>

## ONNX_NAMESPACE::OpSetID::fromString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 825 · function

```
OpSetID ONNX_NAMESPACE::OpSetID::fromString(const std::string & target)
```

AST с фрагментами · строки 825–842

```
826 Операция — ONNX_TRY { std::string new_domain = target.substr(0, target.find("$"))
828 Объявляет — int new_version = ONNX_NAMESPACE::stoi(target.substr(target.find("$") + 1, target.length()).c_str());
829 Возвращает OpSetID(new_domain, new_version)
```

<a id="sym-285116"></a>

## ONNX_NAMESPACE::OpSetID::fromString::__anon618226c50302

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 832 · function

```
ONNX_NAMESPACE::OpSetID::fromString::__anon618226c50302()
```

Лямбда AST · строки 832–832

```
832 Захват лямбды — [&]
832 Вызывает ONNX_ASSERTM(false, "Error in fromString: %s", e.what())
```

<a id="sym-285117"></a>

## ONNX_NAMESPACE::OpSetID::domain

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 844 · function

```
const std::string & ONNX_NAMESPACE::OpSetID::domain() const
```

Границы Ctags · строки 844–846

```
845 Возвращает domain_
```

<a id="sym-285118"></a>

## ONNX_NAMESPACE::OpSetID::version

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 848 · function

```
int64_t ONNX_NAMESPACE::OpSetID::version() const
```

AST · строки 848–850

```
849 Возвращает version_
```

<a id="sym-285119"></a>

## ONNX_NAMESPACE::OpSetID::incrementVersion

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 852 · function

```
void ONNX_NAMESPACE::OpSetID::incrementVersion(int64_t step)
```

AST · строки 852–854

```
853 Обновляет version_ операцией += с step
```

<a id="sym-285120"></a>

## ONNX_NAMESPACE::OpSetID::setVersion

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 856 · function

```
void ONNX_NAMESPACE::OpSetID::setVersion(int64_t newVal)
```

Выполняет присваивание version_ из newVal. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 856–858

```
857 Записывает в version_ значение newVal
```

<a id="sym-285121"></a>

## ONNX_NAMESPACE::Graph::ONNX_DISALLOW_COPY_AND_ASSIGN

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 862 · prototype

```
ONNX_NAMESPACE::Graph::ONNX_DISALLOW_COPY_AND_ASSIGN(Graph)
```

[Одноимённые определения макроса](macros.md#macro-1603)

<a id="sym-285122"></a>

## ONNX_NAMESPACE::Graph::isNameUnique

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 896 · function

```
bool ONNX_NAMESPACE::Graph::isNameUnique(const std::string & name) const
```

AST · строки 896–926

```
897 Если (std::find(initializer_names_.cbegin(), initializer_names_.cend(), name) != initializer_names_.cend())
898   Возвращает false
900 Объявляет — const auto f = [&name](const Value* v) { return v->uniqueName() == name; };
901 Перебор — for (const Node* node : all_nodes)
902   Перебор — for (const auto& attr : node->attributeNames())
903     Если (node->kindOf(attr) == AttributeKind::g)
904       Объявляет — const auto& subgraph = node->g(attr);
905       Если (!subgraph->isNameUnique(name))
906         Возвращает false
908     Иначе
908       Если (node->kindOf(attr) == AttributeKind::gs)
909         Перебор — for (const auto& subgraph : node->gs(attr))
910           Если (!subgraph->isNameUnique(name))
911             Возвращает false
916   Объявляет — const auto found_in = std::find_if(node->inputs().begin(), node->inputs().end(), f);
917   Если (found_in != node->inputs().end())
918     Возвращает false
920   Объявляет — const auto found_out = std::find_if(node->outputs().begin(), node->outputs().end(), f);
921   Если (found_out != node->outputs().end())
922     Возвращает false
925 Возвращает true
```

<a id="sym-285123"></a>

## ONNX_NAMESPACE::Graph::isNameUnique::__anon618226c50402

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 900 · function

```
ONNX_NAMESPACE::Graph::isNameUnique::__anon618226c50402(const Value* v)
```

Лямбда AST · строки 900–900

```
900 Захват лямбды — [&name]
900 Возвращает v->uniqueName() == name
```

<a id="sym-285124"></a>

## ONNX_NAMESPACE::Graph::Graph

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 929 · function

```
ONNX_NAMESPACE::Graph::Graph()
```

AST · строки 929–936

```
930 Инициализирует — : next_unique_(0), new_node_stage_(0), output_(initOutput(create(kReturn, 0))), input_(create(kParam, 0)), initializer_node_(create(kParam, 0)), has_name_(false), has_doc_string_(false)
936 Пустое тело функции.
```

<a id="sym-285125"></a>

## ONNX_NAMESPACE::Graph::has_doc_string

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 938 · function

```
bool ONNX_NAMESPACE::Graph::has_doc_string() const
```

AST · строки 938–940

```
939 Возвращает has_doc_string_
```

<a id="sym-285126"></a>

## ONNX_NAMESPACE::Graph::docString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 941 · function

```
const std::string & ONNX_NAMESPACE::Graph::docString()
```

Границы Ctags · строки 941–943

```
942 Возвращает doc_string_
```

<a id="sym-285127"></a>

## ONNX_NAMESPACE::Graph::setDocString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 944 · function

```
void ONNX_NAMESPACE::Graph::setDocString(std::string doc_string)
```

AST · строки 944–947

```
945 Записывает в has_doc_string_ значение true
946 Записывает в doc_string_ значение std::move(doc_string)
```

<a id="sym-285128"></a>

## ONNX_NAMESPACE::Graph::addInitializer

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 949 · function

```
void ONNX_NAMESPACE::Graph::addInitializer(Tensor & initializer)
```

AST · строки 949–955

```
950 Если (initializer.name().empty())
951   Вызывает initializer.setName(ONNX_NAMESPACE::to_string(getNextUnique()))
953 Вызывает initializers_.push_back(initializer)
954 Вызывает initializer_names_.push_back(initializer.name())
```

<a id="sym-285129"></a>

## ONNX_NAMESPACE::Graph::addInitializerAndCreateValue

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 959 · function

```
Value * ONNX_NAMESPACE::Graph::addInitializerAndCreateValue(Tensor & initializer)
```

AST · строки 959–967

```
960 Вызывает addInitializer(initializer)
961 Объявляет — auto* init_value = initializer_node_->addOutput();
962 Объявляет — std::vector<Dimension> dim_sizes{initializer.sizes().cbegin(), initializer.sizes().cend()};
963 Вызывает init_value->setUniqueName(initializer.name())
964 Вызывает init_value->setSizes(dim_sizes)
965 Вызывает init_value->setElemType(initializer.elem_type())
966 Возвращает init_value
```

<a id="sym-285130"></a>

## ONNX_NAMESPACE::Graph::eraseInitializer

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 969 · function

```
void ONNX_NAMESPACE::Graph::eraseInitializer(const std::string & name)
```

AST · строки 969–984

```
970 Вызывает initializers_.erase( std::remove_if( initializers_.begin(), initializers_.end(), [&name](Tensor& initializer) { return initializer.name() == name; }), initializers_.end())
976 Вызывает initializer_names_.erase( std::remove(initializer_names_.begin(), initializer_names_.end(), name), initializer_names_.end())
978 Цикл — for (size_t i = 0; i < initializer_node_->outputs().size(); i++)
979   Если (initializer_node_->outputs()[i]->uniqueName() == name)
980     Вызывает initializer_node_->eraseOutput(i)
981     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-285131"></a>

## ONNX_NAMESPACE::Graph::eraseInitializer::__anon618226c50502

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 974 · function

```
ONNX_NAMESPACE::Graph::eraseInitializer::__anon618226c50502(Tensor& initializer)
```

Лямбда AST · строки 974–974

```
974 Захват лямбды — [&name]
974 Возвращает initializer.name() == name
```

<a id="sym-285132"></a>

## ONNX_NAMESPACE::Graph::clearInitializers

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 985 · function

```
void ONNX_NAMESPACE::Graph::clearInitializers()
```

AST · строки 985–988

```
986 Вызывает initializers_.clear()
987 Вызывает initializer_names_.clear()
```

<a id="sym-285133"></a>

## ONNX_NAMESPACE::Graph::initializers

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 989 · function

```
const std::vector<Tensor> & ONNX_NAMESPACE::Graph::initializers() const
```

Границы Ctags · строки 989–991

```
990 Возвращает initializers_
```

<a id="sym-285134"></a>

## ONNX_NAMESPACE::Graph::initializer_names

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 992 · function

```
const std::vector<std::string> & ONNX_NAMESPACE::Graph::initializer_names() const
```

Границы Ctags · строки 992–994

```
993 Возвращает initializer_names_
```

<a id="sym-285135"></a>

## ONNX_NAMESPACE::Graph::getInitializer

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 995 · function

```
std::vector<Tensor>::const_iterator ONNX_NAMESPACE::Graph::getInitializer(const std::string & name) const
```

AST · строки 995–1002

```
996 Цикл — for (auto it = initializers_.cbegin(); it != initializers_.cend(); ++it)
997   Если (name == it->name())
998     Возвращает it
1001 Возвращает initializers_.end()
```

<a id="sym-285136"></a>

## ONNX_NAMESPACE::Graph::is_constant_initializer

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 1003 · function

```
bool ONNX_NAMESPACE::Graph::is_constant_initializer(const Value * value) const
```

AST · строки 1003–1005

```
1004 Возвращает value->node() == initializer_node_
```

<a id="sym-285137"></a>

## ONNX_NAMESPACE::Graph::inputs

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 1006 · function

```
ArrayRef<Value * > ONNX_NAMESPACE::Graph::inputs()
```

Возвращает результат input_->outputs без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1006–1008

```
1007 Возвращает input_->outputs()
```

<a id="sym-285138"></a>

## ONNX_NAMESPACE::Graph::inputs

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 1009 · function

```
ArrayRef<const Value * > ONNX_NAMESPACE::Graph::inputs() const
```

AST · строки 1009–1012

```
1010 Объявляет — const auto& inputs = input_->outputs();
1011 Возвращает {inputs.data(), inputs.size()}
```

<a id="sym-285139"></a>

## ONNX_NAMESPACE::Graph::outputs

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 1013 · function

```
ArrayRef<Value * > ONNX_NAMESPACE::Graph::outputs()
```

Возвращает результат output_->inputs без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1013–1015

```
1014 Возвращает output_->inputs()
```

<a id="sym-285140"></a>

## ONNX_NAMESPACE::Graph::outputs

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 1016 · function

```
ArrayRef<const Value * > ONNX_NAMESPACE::Graph::outputs() const
```

AST · строки 1016–1018

```
1017 Возвращает static_cast<const Node*>(output_)->inputs()
```

<a id="sym-285141"></a>

## ONNX_NAMESPACE::Graph::nodes

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 1019 · function

```
graph_node_list ONNX_NAMESPACE::Graph::nodes()
```

Возвращает результат graph_node_list с аргументами output_, kNextDirection. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1019–1021

```
1020 Возвращает graph_node_list(output_, kNextDirection)
```

<a id="sym-285142"></a>

## ONNX_NAMESPACE::Graph::nodes

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 1022 · function

```
const_graph_node_list ONNX_NAMESPACE::Graph::nodes() const
```

Возвращает результат const_graph_node_list с аргументами output_, kNextDirection. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1022–1024

```
1023 Возвращает const_graph_node_list(output_, kNextDirection)
```

<a id="sym-285143"></a>

## ONNX_NAMESPACE::Graph::opset_versions_mutable

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 1026 · function

```
std::vector<OpSetID> & ONNX_NAMESPACE::Graph::opset_versions_mutable()
```

Границы Ctags · строки 1026–1028

```
1027 Возвращает opset_versions_
```

<a id="sym-285144"></a>

## ONNX_NAMESPACE::Graph::getNextUnique

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 1030 · function

```
size_t ONNX_NAMESPACE::Graph::getNextUnique()
```

AST · строки 1030–1036

```
1031 Объявляет — std::string next_unique_name = ONNX_NAMESPACE::to_string(++next_unique_);
1032 Цикл с условием — while (!isNameUnique(next_unique_name))
1033   Записывает в next_unique_name значение ONNX_NAMESPACE::to_string(++next_unique_)
1035 Возвращает next_unique_
```

<a id="sym-285145"></a>

## ONNX_NAMESPACE::Graph::begin

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 1041 · function

```
graph_node_list_iterator ONNX_NAMESPACE::Graph::begin()
```

AST · строки 1041–1043

```
1042 Возвращает nodes().begin()
```

<a id="sym-285146"></a>

## ONNX_NAMESPACE::Graph::begin

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 1044 · function

```
const_graph_node_list_iterator ONNX_NAMESPACE::Graph::begin() const
```

AST · строки 1044–1046

```
1045 Возвращает nodes().begin()
```

<a id="sym-285147"></a>

## ONNX_NAMESPACE::Graph::end

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 1047 · function

```
graph_node_list_iterator ONNX_NAMESPACE::Graph::end()
```

AST · строки 1047–1049

```
1048 Возвращает nodes().end()
```

<a id="sym-285148"></a>

## ONNX_NAMESPACE::Graph::end

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 1050 · function

```
const_graph_node_list_iterator ONNX_NAMESPACE::Graph::end() const
```

AST · строки 1050–1052

```
1051 Возвращает nodes().end()
```

<a id="sym-285149"></a>

## ONNX_NAMESPACE::Graph::rbegin

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 1053 · function

```
graph_node_list_iterator ONNX_NAMESPACE::Graph::rbegin()
```

AST · строки 1053–1055

```
1054 Возвращает nodes().rbegin()
```

<a id="sym-285150"></a>

## ONNX_NAMESPACE::Graph::rbegin

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 1056 · function

```
const_graph_node_list_iterator ONNX_NAMESPACE::Graph::rbegin() const
```

AST · строки 1056–1058

```
1057 Возвращает nodes().rbegin()
```

<a id="sym-285151"></a>

## ONNX_NAMESPACE::Graph::rend

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 1059 · function

```
graph_node_list_iterator ONNX_NAMESPACE::Graph::rend()
```

AST · строки 1059–1061

```
1060 Возвращает nodes().rend()
```

<a id="sym-285152"></a>

## ONNX_NAMESPACE::Graph::rend

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 1062 · function

```
const_graph_node_list_iterator ONNX_NAMESPACE::Graph::rend() const
```

AST · строки 1062–1064

```
1063 Возвращает nodes().rend()
```

<a id="sym-285153"></a>

## ONNX_NAMESPACE::Graph::return_node

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 1065 · function

```
Node * ONNX_NAMESPACE::Graph::return_node()
```

AST · строки 1065–1067

```
1066 Возвращает output_
```

<a id="sym-285154"></a>

## ONNX_NAMESPACE::Graph::return_node

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 1068 · function

```
const Node * ONNX_NAMESPACE::Graph::return_node() const
```

AST · строки 1068–1070

```
1069 Возвращает output_
```

<a id="sym-285155"></a>

## ONNX_NAMESPACE::Graph::addInput

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 1072 · function

```
Value * ONNX_NAMESPACE::Graph::addInput()
```

Возвращает результат input_->addOutput без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1072–1074

```
1073 Возвращает input_->addOutput()
```

<a id="sym-285156"></a>

## ONNX_NAMESPACE::Graph::eraseInput

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 1075 · function

```
void ONNX_NAMESPACE::Graph::eraseInput(size_t i)
```

Передаёт управление input_->eraseOutput с аргументами i. Сам вызов записан как отдельная инструкция.

AST · строки 1075–1077

```
1076 Вызывает input_->eraseOutput(i)
```

<a id="sym-285157"></a>

## ONNX_NAMESPACE::Graph::advanceStage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 1078 · function

```
void ONNX_NAMESPACE::Graph::advanceStage()
```

AST · строки 1078–1080

```
1079 Операция — new_node_stage_++
```

<a id="sym-285158"></a>

## ONNX_NAMESPACE::Graph::setStage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 1081 · function

```
void ONNX_NAMESPACE::Graph::setStage(size_t new_stage)
```

Выполняет присваивание new_node_stage_ из new_stage. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1081–1083

```
1082 Записывает в new_node_stage_ значение new_stage
```

<a id="sym-285159"></a>

## ONNX_NAMESPACE::Graph::stage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 1084 · function

```
size_t ONNX_NAMESPACE::Graph::stage() const
```

AST · строки 1084–1086

```
1085 Возвращает new_node_stage_
```

<a id="sym-285160"></a>

## ONNX_NAMESPACE::Graph::setStageTemporary

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 1087 · function

```
ResourceGuard ONNX_NAMESPACE::Graph::setStageTemporary(size_t s)
```

AST · строки 1087–1091

```
1088 Объявляет — auto prev_stage = new_node_stage_;
1089 Записывает в new_node_stage_ значение s
1090 Возвращает ResourceGuard([prev_stage, this]() { this->new_node_stage_ = prev_stage; })
```

<a id="sym-285161"></a>

## ONNX_NAMESPACE::Graph::setStageTemporary::__anon618226c50602

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 1090 · function

```
ONNX_NAMESPACE::Graph::setStageTemporary::__anon618226c50602()
```

Лямбда AST · строки 1090–1090

```
1090 Захват лямбды — [prev_stage, this]
1090 Записывает в this->new_node_stage_ значение prev_stage
```

<a id="sym-285162"></a>

## ONNX_NAMESPACE::Graph::registerOutput

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 1093 · function

```
size_t ONNX_NAMESPACE::Graph::registerOutput(Value * n)
```

AST · строки 1093–1096

```
1094 Вызывает output_->addInput(n)
1095 Возвращает outputs().size() - 1
```

<a id="sym-285163"></a>

## ONNX_NAMESPACE::Graph::create

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 1098 · function

```
Node * ONNX_NAMESPACE::Graph::create(NodeKind kind,size_t num_outputs=1)
```

AST · строки 1098–1104

```
1100 Объявляет — auto n = new Node(this, kind);
1101 Цикл — for (size_t i = 0; i < num_outputs; i++)
1102   Вызывает n->addOutput()
1103 Возвращает n
```

<a id="sym-285164"></a>

## ONNX_NAMESPACE::Graph::create

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 1106 · function

```
Node * ONNX_NAMESPACE::Graph::create(NodeKind kind,ArrayRef<Value * > inputs,size_t num_outputs=1)
```

AST · строки 1106–1111

```
1107 Объявляет — auto n = create(kind, num_outputs);
1108 Перебор — for (auto i : inputs)
1109   Вызывает n->addInput(i)
1110 Возвращает n
```

<a id="sym-285165"></a>

## ONNX_NAMESPACE::Graph::appendNode

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 1113 · function

```
Node * ONNX_NAMESPACE::Graph::appendNode(Node * n)
```

AST · строки 1113–1117

```
1114 Вызывает ONNX_ASSERT(n->graph_ == this && !n->inGraphList())
1115 Вызывает n->insertBefore(output_)
1116 Возвращает n
```

<a id="sym-285166"></a>

## ONNX_NAMESPACE::Graph::prependNode

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 1119 · function

```
Node * ONNX_NAMESPACE::Graph::prependNode(Node * n)
```

AST · строки 1119–1123

```
1120 Вызывает ONNX_ASSERT(n->graph_ == this && !n->inGraphList())
1121 Вызывает n->insertAfter(output_)
1122 Возвращает n
```

<a id="sym-285167"></a>

## ONNX_NAMESPACE::Graph::addInitializerAndInput

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 1128 · function

```
Value * ONNX_NAMESPACE::Graph::addInitializerAndInput(const Tensor & initializer,const std::string & name)
```

AST · строки 1128–1138

```
1129 Объявляет — Tensor initializerCopy = initializer;
1130 Объявляет — std::vector<Dimension> dim_sizes{initializerCopy.sizes().cbegin(), initializerCopy.sizes().cend()};
1131 Объявляет — Value* new_init = addInput();
1132 Вызывает initializerCopy.setName(name)
1133 Вызывает new_init->setUniqueName(name)
1134 Вызывает new_init->setSizes(dim_sizes)
1135 Вызывает new_init->setElemType(initializerCopy.elem_type())
1136 Вызывает addInitializer(initializerCopy)
1137 Возвращает new_init
```

<a id="sym-285168"></a>

## ONNX_NAMESPACE::Graph::addInitializerAndInput

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 1140 · function

```
Value * ONNX_NAMESPACE::Graph::addInitializerAndInput(const Tensor & initializer)
```

AST · строки 1140–1142

```
1141 Возвращает addInitializerAndInput(initializer, ONNX_NAMESPACE::to_string(getNextUnique()))
```

<a id="sym-285169"></a>

## ONNX_NAMESPACE::Graph::eraseInitializerAndInput

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 1146 · function

```
void ONNX_NAMESPACE::Graph::eraseInitializerAndInput(Value * v)
```

AST · строки 1146–1151

```
1147 Вызывает eraseInitializer(v->uniqueName())
1148 Если (v->node() == input_)
1149   Вызывает eraseInput(v->offset())
```

<a id="sym-285170"></a>

## ONNX_NAMESPACE::Graph::~Graph

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 1153 · function

```
ONNX_NAMESPACE::Graph::~Graph()
```

AST · строки 1153–1158

```
1154 Перебор — for (const Node* n : all_nodes)
1155   Операция — delete n
1156 Перебор — for (const Value* v : all_values)
1157   Операция — delete v
```

<a id="sym-285171"></a>

## ONNX_NAMESPACE::Graph::toString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 1160 · function

```
std::string ONNX_NAMESPACE::Graph::toString() const
```

AST · строки 1160–1164

```
1161 Объявляет — std::ostringstream oss;
1162 Операция — oss << *this
1163 Возвращает oss.str()
```

<a id="sym-285172"></a>

## ONNX_NAMESPACE::Graph::has_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 1166 · function

```
bool ONNX_NAMESPACE::Graph::has_name() const
```

AST · строки 1166–1168

```
1167 Возвращает has_name_
```

<a id="sym-285173"></a>

## ONNX_NAMESPACE::Graph::name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 1170 · function

```
const std::string & ONNX_NAMESPACE::Graph::name() const
```

Границы Ctags · строки 1170–1172

```
1171 Возвращает name_
```

<a id="sym-285174"></a>

## ONNX_NAMESPACE::Graph::setName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 1174 · function

```
void ONNX_NAMESPACE::Graph::setName(std::string name)
```

AST · строки 1174–1177

```
1175 Записывает в has_name_ значение true
1176 Записывает в name_ значение std::move(name)
```

<a id="sym-285175"></a>

## ONNX_NAMESPACE::Graph::forSelfAndEachSubGraph

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 1181 · function

```
void ONNX_NAMESPACE::Graph::forSelfAndEachSubGraph(const std::function<void (Graph *)> & fn)
```

AST · строки 1181–1196

```
1182 Вызывает fn(this)
1184 Перебор — for (const Node* node : all_nodes)
1185   Перебор — for (const auto& attr : node->attributeNames())
1186     Если (node->kindOf(attr) == AttributeKind::g)
1187       Объявляет — std::shared_ptr<Graph> subgraph = node->g(attr);
1188       Вызывает subgraph->forSelfAndEachSubGraph(fn)
1189     Иначе
1189       Если (node->kindOf(attr) == AttributeKind::gs)
1190         Перебор — for (const auto& subgraph : node->gs(attr))
1191           Вызывает subgraph->forSelfAndEachSubGraph(fn)
```

<a id="sym-285176"></a>

## ONNX_NAMESPACE::Graph::forSelfAndEachSubGraph

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 1198 · function

```
void ONNX_NAMESPACE::Graph::forSelfAndEachSubGraph(const std::function<void (const Graph *)> & fn) const
```

AST · строки 1198–1201

```
1199 Объявляет — std::function<void(Graph*)> tmp_fn = [fn](Graph* graph) { fn(graph); };
1200 Вызывает const_cast<Graph*>(this)->forSelfAndEachSubGraph(tmp_fn)
```

<a id="sym-285177"></a>

## ONNX_NAMESPACE::Graph::forSelfAndEachSubGraph::__anon618226c50702

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 1199 · function

```
ONNX_NAMESPACE::Graph::forSelfAndEachSubGraph::__anon618226c50702(Graph* graph)
```

Лямбда AST · строки 1199–1199

```
1199 Захват лямбды — [fn]
1199 Вызывает fn(graph)
```

<a id="sym-285178"></a>

## ONNX_NAMESPACE::Graph::forEachNode

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 1203 · function

```
void ONNX_NAMESPACE::Graph::forEachNode(const std::function<void (Node *)> & fn)
```

AST · строки 1203–1209

```
1204 Вызывает forSelfAndEachSubGraph([fn](Graph* graph) { for (Node* node : graph->nodes()) { fn(node); } })
```

<a id="sym-285179"></a>

## ONNX_NAMESPACE::Graph::forEachNode::__anon618226c50802

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 1204 · function

```
ONNX_NAMESPACE::Graph::forEachNode::__anon618226c50802(Graph* graph)
```

Лямбда AST · строки 1204–1208

```
1204 Захват лямбды — [fn]
1205 Перебор — for (Node* node : graph->nodes())
1206   Вызывает fn(node)
```

<a id="sym-285180"></a>

## ONNX_NAMESPACE::Graph::forEachNode

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 1211 · function

```
void ONNX_NAMESPACE::Graph::forEachNode(const std::function<void (const Node *)> & fn) const
```

AST · строки 1211–1214

```
1212 Объявляет — std::function<void(Node*)> tmp_fn = [fn](Node* node) { fn(node); };
1213 Вызывает const_cast<Graph*>(this)->forEachNode(tmp_fn)
```

<a id="sym-285181"></a>

## ONNX_NAMESPACE::Graph::forEachNode::__anon618226c50902

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 1212 · function

```
ONNX_NAMESPACE::Graph::forEachNode::__anon618226c50902(Node* node)
```

Лямбда AST · строки 1212–1212

```
1212 Захват лямбды — [fn]
1212 Вызывает fn(node)
```

<a id="sym-285182"></a>

## ONNX_NAMESPACE::Graph::initOutput

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 1218 · function

```
Node * ONNX_NAMESPACE::Graph::initOutput(Node * p)
```

AST · строки 1218–1223

```
1219 Записывает в p->next() значение p
1220 Записывает в p->prev() значение p
1221 Вызывает p->setStage(std::numeric_limits<size_t>::max())
1222 Возвращает p
```

<a id="sym-285183"></a>

## ONNX_NAMESPACE::Graph::freeNode

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 1225 · function

```
void ONNX_NAMESPACE::Graph::freeNode(Node * n)
```

AST · строки 1225–1230

```
1226 Объявляет — auto it = all_nodes.find(n);
1227 Вызывает ONNX_ASSERT(it != all_nodes.end())
1228 Операция — delete *it
1229 Вызывает all_nodes.erase(it)
```

<a id="sym-285184"></a>

## ONNX_NAMESPACE::Graph::freeValue

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 1231 · function

```
void ONNX_NAMESPACE::Graph::freeValue(Value * v)
```

AST · строки 1231–1236

```
1232 Объявляет — auto it = all_values.find(v);
1233 Вызывает ONNX_ASSERT(it != all_values.end())
1234 Операция — delete *it
1235 Вызывает all_values.erase(it)
```

<a id="sym-285185"></a>

## ONNX_NAMESPACE::Value::Value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 1239 · function

```
ONNX_NAMESPACE::Value::Value(Node * node_,size_t offset_)
```

AST · строки 1239–1248

```
1240 Инициализирует — : node_(node_), offset_(offset_), unique_(node_->graph_->getNextUnique()), stage_(node_->graph_->new_node_stage_), has_unique_name_(false), elem_type_(ONNX_NAMESPACE::TensorProto_DataType_UNDEFINED), has_sizes_(false)
1247 Вызывает node_->graph_->all_values.emplace(this)
```

<a id="sym-285186"></a>

## ONNX_NAMESPACE::Value::owningGraph

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 1250 · function

```
Graph * ONNX_NAMESPACE::Value::owningGraph()
```

AST · строки 1250–1252

```
1251 Возвращает node()->owningGraph()
```

<a id="sym-285187"></a>

## ONNX_NAMESPACE::Value::owningGraph

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 1254 · function

```
const Graph * ONNX_NAMESPACE::Value::owningGraph() const
```

AST · строки 1254–1256

```
1255 Возвращает node()->owningGraph()
```

<a id="sym-285188"></a>

## ONNX_NAMESPACE::Value::setUniqueName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 1263 · function

```
Value * ONNX_NAMESPACE::Value::setUniqueName(const std::string & name,bool update_related_names)
```

AST · строки 1263–1290

```
1264 Если (has_unique_name() && update_related_names)
1265   Объявляет — auto* graph = owningGraph();
1266   Объявляет — auto old_name = unique_name_;
1267   Цикл — for (size_t i = 0; i < owningGraph()->initializer_names_.size(); i++)
1268     Объявляет — auto& initializer_name = owningGraph()->initializer_names_[i];
1269     Если (initializer_name == old_name)
1270       Записывает в initializer_name значение name
1271       Вызывает owningGraph()->initializers_[i].setName(name)
1274   Вызывает graph->forEachNode([this, &name, &old_name](Node* node) { if (node->owningGraph() == this->owningGraph()) { // skip non-subgraph return; } if (node->kind() == kCaptured) { Value* output = node->output(); if (output->uniqueName() == old_name) { output->setUniqueName(name, false); } } })
1287 Записывает в unique_name_ значение name
1288 Записывает в has_unique_name_ значение true
1289 Возвращает this
```

<a id="sym-285189"></a>

## ONNX_NAMESPACE::Value::setUniqueName::__anon618226c50a02

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 1274 · function

```
ONNX_NAMESPACE::Value::setUniqueName::__anon618226c50a02(Node* node)
```

Лямбда AST · строки 1274–1285

```
1274 Захват лямбды — [this, &name, &old_name]
1275 Если (node->owningGraph() == this->owningGraph())
1277   Завершает вызов без значения
1279 Если (node->kind() == kCaptured)
1280   Объявляет — Value* output = node->output();
1281   Если (output->uniqueName() == old_name)
1282     Вызывает output->setUniqueName(name, false)
```

<a id="sym-285190"></a>

## ONNX_NAMESPACE::Value::replaceAllUsesWith

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 1292 · function

```
void ONNX_NAMESPACE::Value::replaceAllUsesWith(Value * newValue)
```

AST · строки 1292–1329

```
1293 Объявляет — auto* graph = owningGraph();
1294 Вызывает ONNX_ASSERT(graph == newValue->owningGraph())
1296 Если (this->has_sizes())
1297   Вызывает newValue->setSizes(this->sizes())
1299 Если (this->elemType() != ONNX_NAMESPACE::TensorProto_DataType_UNDEFINED)
1300   Вызывает newValue->setElemType(this->elemType())
1302 Объявляет — const auto unique_name = this->uniqueName();
1304 Если (std::find(graph->outputs().rbegin(), graph->outputs().rend(), this) != graph->outputs().rend())
1305   Вызывает newValue->setUniqueName(unique_name)
1308   Вызывает this->setUniqueName(ONNX_NAMESPACE::to_string(graph->getNextUnique()), false)
1310 Вызывает newValue->uses_in_current_graph_.reserve(this->uses_in_current_graph_.size())
1311 Перебор — for (auto u : uses_in_current_graph_)
1312   Записывает в u.user->inputs_[u.offset] значение newValue
1313   Вызывает newValue->uses_in_current_graph_.push_back(u)
1315 Вызывает graph->forEachNode([this, &newValue, &unique_name](Node* node) { if (node->owningGraph() == this->owningGraph()) { // skip non-subgraph return; } if (node->kind() == kCaptured) { Value* output = node->output(); if (output->uniqueName() == unique_name) { output->setUniqueName(newValue->uniqueName()); } } })
1327 Вызывает uses_in_current_graph_.clear()
1328 Вызывает assert(this->uses().empty())
```

<a id="sym-285191"></a>

## ONNX_NAMESPACE::Value::replaceAllUsesWith::__anon618226c50b02

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 1315 · function

```
ONNX_NAMESPACE::Value::replaceAllUsesWith::__anon618226c50b02(Node* node)
```

Лямбда AST · строки 1315–1326

```
1315 Захват лямбды — [this, &newValue, &unique_name]
1316 Если (node->owningGraph() == this->owningGraph())
1318   Завершает вызов без значения
1320 Если (node->kind() == kCaptured)
1321   Объявляет — Value* output = node->output();
1322   Если (output->uniqueName() == unique_name)
1323     Вызывает output->setUniqueName(newValue->uniqueName())
```

<a id="sym-285192"></a>

## ONNX_NAMESPACE::Node::Node

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 1331 · function

```
ONNX_NAMESPACE::Node::Node(Graph * graph_,NodeKind kind_)
```

AST · строки 1331–1339

```
1332 Инициализирует — : kind_(kind_), graph_(graph_), stage_(graph_->new_node_stage_), has_name_(false), has_domain_(false), has_doc_string_(false)
1338 Вызывает graph_->all_nodes.emplace(this)
```

<a id="sym-285193"></a>

## ONNX_NAMESPACE::Node::eraseOutput

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 1341 · function

```
void ONNX_NAMESPACE::Node::eraseOutput(size_t i)
```

AST · строки 1341–1350

```
1342 Вызывает ONNX_ASSERT(i < outputs_.size())
1343 Вызывает ONNX_ASSERT(outputs_[i]->uses().empty())
1344 Объявляет — Value* n = outputs_[i];
1345 Вызывает outputs_.erase(outputs_.begin() + i)
1346 Вызывает owningGraph()->freeValue(n)
1347 Цикл — for (size_t j = i; j < outputs_.size(); j++)
1348   Операция — outputs_[j]->offset_--
```

<a id="sym-285194"></a>

## ONNX_NAMESPACE::Node::isBefore

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 1352 · function

```
bool ONNX_NAMESPACE::Node::isBefore(Node * n)
```

AST · строки 1352–1372

```
1353 Если (n == nullptr || this == n)
1355   Возвращает false
1358 Если (kind_ == kParam)
1359   Возвращает true
1362 Если (n->kind() == kParam)
1363   Возвращает false
1365 Вызывает ONNX_ASSERT(n->inGraphList())
1366 Цикл — for (Node* p = next(); p != *graph_->end(); p = p->next())
1367   Если (p == n)
1368     Возвращает true
1371 Возвращает false
```

<a id="sym-285195"></a>

## ONNX_NAMESPACE::Node::destroy

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 1374 · function

```
void ONNX_NAMESPACE::Node::destroy()
```

AST · строки 1374–1381

```
1375 Вызывает ONNX_ASSERT(inGraphList())
1376 Цикл с условием — while (!outputs().empty())
1377   Вызывает eraseOutput(outputs().size() - 1)
1378 Вызывает removeAllInputs()
1379 Вызывает removeFromList()
1380 Вызывает graph_->freeNode(this)
```

<a id="sym-285196"></a>

## ONNX_NAMESPACE::Node::iterator

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 1385 · function

```
graph_node_list_iterator ONNX_NAMESPACE::Node::iterator()
```

Возвращает результат graph_node_list_iterator с аргументами this, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1385–1387

```
1386 Возвращает graph_node_list_iterator(this, 0)
```

<a id="sym-285197"></a>

## ONNX_NAMESPACE::Node::reverseIterator

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 1388 · function

```
graph_node_list_iterator ONNX_NAMESPACE::Node::reverseIterator()
```

AST · строки 1388–1390

```
1389 Возвращает iterator().reverse()
```

<a id="sym-285198"></a>

## ONNX_NAMESPACE::Node::iterator

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 1391 · function

```
const_graph_node_list_iterator ONNX_NAMESPACE::Node::iterator() const
```

Возвращает результат const_graph_node_list_iterator с аргументами this, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1391–1393

```
1392 Возвращает const_graph_node_list_iterator(this, 0)
```

<a id="sym-285199"></a>

## ONNX_NAMESPACE::Node::reverseIterator

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 1394 · function

```
const_graph_node_list_iterator ONNX_NAMESPACE::Node::reverseIterator() const
```

AST · строки 1394–1396

```
1395 Возвращает iterator().reverse()
```

<a id="sym-285200"></a>

## ONNX_NAMESPACE::Value::uses

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 1402 · function

```
const use_list ONNX_NAMESPACE::Value::uses() const
```

AST · строки 1402–1418

```
1403 Объявляет — use_list all_uses = uses_in_current_graph_;
1404 Вызывает owningGraph()->forEachNode([this, &all_uses](const Node* node) { if (node->owningGraph() == this->owningGraph()) { // skip non-subgraph return; } if (node->kind() == kCaptured) { const Value* output = node->outputs()[0]; if (output->uniqueName() == this->uniqueName()) { const auto output_uses = output->uses(); all_uses.insert(all_uses.end(), output_uses.begin(), output_uses.end()); } } })
1417 Возвращает all_uses
```

<a id="sym-285201"></a>

## ONNX_NAMESPACE::Value::uses::__anon618226c50c02

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir.h, строка 1404 · function

```
ONNX_NAMESPACE::Value::uses::__anon618226c50c02(const Node* node)
```

Лямбда AST · строки 1404–1416

```
1404 Захват лямбды — [this, &all_uses]
1405 Если (node->owningGraph() == this->owningGraph())
1407   Завершает вызов без значения
1409 Если (node->kind() == kCaptured)
1410   Объявляет — const Value* output = node->outputs()[0];
1411   Если (output->uniqueName() == this->uniqueName())
1412     Объявляет — const auto output_uses = output->uses();
1413     Вызывает all_uses.insert(all_uses.end(), output_uses.begin(), output_uses.end())
```

<a id="sym-285202"></a>

## ONNX_NAMESPACE::ConvertError::ConvertError

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir_pb_converter.h, строка 19 · function

```
ONNX_NAMESPACE::ConvertError::ConvertError(const std::string & message)
```

AST · строки 19–19

```
19 Инициализирует — : std::runtime_error(message)
19 Пустое тело функции.
```

<a id="sym-285203"></a>

## ONNX_NAMESPACE::ConvertError::what

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir_pb_converter.h, строка 21 · function

```
const char * ONNX_NAMESPACE::ConvertError::what() const
```

AST · строки 21–26

```
22 Если (!expanded_message_.empty())
23   Возвращает expanded_message_.c_str()
25 Возвращает std::runtime_error::what()
```

<a id="sym-285204"></a>

## ONNX_NAMESPACE::ConvertError::AppendContext

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir_pb_converter.h, строка 28 · function

```
void ONNX_NAMESPACE::ConvertError::AppendContext(const std::string & context)
```

AST · строки 28–30

```
29 Записывает в expanded_message_ значение MakeString(std::runtime_error::what(), "\n\n==> Context: ", context)
```

<a id="sym-285205"></a>

## ONNX_NAMESPACE::ExportModelProto

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir_pb_converter.h, строка 38 · prototype

```
void ONNX_NAMESPACE::ExportModelProto(ModelProto * p_m,const std::shared_ptr<Graph> & g)
```

Реализация для этой записи пока не установлена.

<a id="sym-285206"></a>

## ONNX_NAMESPACE::ImportModelProto

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir_pb_converter.h, строка 40 · prototype

```
std::unique_ptr<Graph> ONNX_NAMESPACE::ImportModelProto(const ModelProto & mp)
```

Реализация для этой записи пока не установлена.

<a id="sym-285207"></a>

## ONNX_NAMESPACE::PrepareOutput

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir_pb_converter.h, строка 42 · prototype

```
ModelProto ONNX_NAMESPACE::PrepareOutput(const ModelProto & mp_in)
```

Реализация для этой записи пока не установлена.

<a id="sym-285208"></a>

## ONNX_NAMESPACE::assertNonNull

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/ir_pb_converter.h, строка 44 · prototype

```
void ONNX_NAMESPACE::assertNonNull(const std::shared_ptr<Graph> & g)
```

Реализация для этой записи пока не установлена.

<a id="sym-285209"></a>

## ONNX_NAMESPACE::BuildNode

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/model_helpers.h, строка 17 · prototype

```
Common::Status ONNX_NAMESPACE::BuildNode(const std::string & name,const std::string & domain,const std::string & doc_string,const std::string & op_type,std::vector<std::string> const & inputs,std::vector<std::string> const & outputs,NodeProto * node)
```

Комментарий исходника

```
Helper function for register nodes in
a FunctionProto. Attributes need to be
registered separately.
```

<a id="sym-285210"></a>

## ONNX_NAMESPACE::path_join

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/path.h, строка 26 · function

```
std::wstring ONNX_NAMESPACE::path_join(const std::wstring & origin,const std::wstring & append)
```

AST · строки 26–28

```
27 Возвращает (std::filesystem::path(origin) / std::filesystem::path(append)).wstring()
```

<a id="sym-285211"></a>

## ONNX_NAMESPACE::utf8str_to_wstring

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/path.h, строка 29 · function

```
std::wstring ONNX_NAMESPACE::utf8str_to_wstring(const std::string & utf8str)
```

AST · строки 29–37

```
30 Если (utf8str.size() > INT_MAX)
31   Вызывает fail_check("utf8str_to_wstring: string is too long for converting to wstring.")
33 Объявляет — int size_required = MultiByteToWideChar(CP_UTF8, 0, utf8str.c_str(), (int)utf8str.size(), NULL, 0);
34 Объявляет — std::wstring ws_str(size_required, 0);
35 Вызывает MultiByteToWideChar(CP_UTF8, 0, utf8str.c_str(), (int)utf8str.size(), &ws_str[0], size_required)
36 Возвращает ws_str
```

<a id="sym-285212"></a>

## ONNX_NAMESPACE::path_join

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/path.h, строка 40 · prototype

```
std::string ONNX_NAMESPACE::path_join(const std::string & origin,const std::string & append)
```

Реализация для этой записи пока не установлена.

<a id="sym-285213"></a>

## ONNX_NAMESPACE::clean_relative_path

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/path.h, строка 44 · prototype

```
std::string ONNX_NAMESPACE::clean_relative_path(const std::string & path)
```

Комментарий исходника

```
TODO: also use std::filesystem::path for clean_relative_path after ONNX has supported C++17 for POSIX
Clean up relative path when there is ".." in the path, e.g.: a/b/../c -> a/c
It cannot work with absolute path
```

<a id="sym-285214"></a>

## ONNX_NAMESPACE::is_processor_little_endian

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/platform_helpers.h, строка 10 · function

```
bool ONNX_NAMESPACE::is_processor_little_endian()
```

AST · строки 10–15

```
11 Объявляет — int num = 1;
12 Если (*(char*)&num == 1)
13   Возвращает true
14 Возвращает false
```

<a id="sym-285215"></a>

## ONNX_NAMESPACE::Common::Status::Status

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/status.h, строка 29 · function

```
ONNX_NAMESPACE::Common::Status::Status()
```

AST · строки 29–29

```
29 Пустое тело функции.
```

<a id="sym-285216"></a>

## ONNX_NAMESPACE::Common::Status::Status

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/status.h, строка 31 · prototype

```
ONNX_NAMESPACE::Common::Status::Status(StatusCategory category,int code,const std::string & msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-285217"></a>

## ONNX_NAMESPACE::Common::Status::Status

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/status.h, строка 33 · prototype

```
ONNX_NAMESPACE::Common::Status::Status(StatusCategory category,int code)
```

Реализация для этой записи пока не установлена.

<a id="sym-285218"></a>

## ONNX_NAMESPACE::Common::Status::Status

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/status.h, строка 35 · function

```
ONNX_NAMESPACE::Common::Status::Status(const Status & other)
```

AST · строки 35–37

```
36 Записывает в *this значение other
```

<a id="sym-285219"></a>

## ONNX_NAMESPACE::Common::Status::operator =

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/status.h, строка 39 · function

```
void ONNX_NAMESPACE::Common::Status::operator =(const Status & other)
```

AST · строки 39–47

```
40 Если (&other != this)
41   Если (nullptr == other.state_)
42     Вызывает state_.reset()
43   Иначе
43     Если (state_ != other.state_)
44       Вызывает state_.reset(new State(*other.state_))
```

<a id="sym-285220"></a>

## ONNX_NAMESPACE::Common::Status::Status

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/status.h, строка 49 · prototype

```
ONNX_NAMESPACE::Common::Status::Status(Status &&)
```

Явное объявление · строки 49–49

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-285221"></a>

## ONNX_NAMESPACE::Common::Status::operator =

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/status.h, строка 50 · prototype

```
Status & ONNX_NAMESPACE::Common::Status::operator =(Status &&)
```

Явное объявление · строки 50–50

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-285222"></a>

## ONNX_NAMESPACE::Common::Status::~Status

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/status.h, строка 51 · prototype

```
ONNX_NAMESPACE::Common::Status::~Status()
```

Явное объявление · строки 51–51

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-285223"></a>

## ONNX_NAMESPACE::Common::Status::IsOK

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/status.h, строка 53 · prototype

```
bool ONNX_NAMESPACE::Common::Status::IsOK() const
```

Реализация для этой записи пока не установлена.

<a id="sym-285224"></a>

## ONNX_NAMESPACE::Common::Status::Code

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/status.h, строка 55 · prototype

```
int ONNX_NAMESPACE::Common::Status::Code() const
```

Реализация для этой записи пока не установлена.

<a id="sym-285225"></a>

## ONNX_NAMESPACE::Common::Status::Category

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/status.h, строка 57 · prototype

```
StatusCategory ONNX_NAMESPACE::Common::Status::Category() const
```

[Одноимённые определения макроса](macros.md#macro-217)

<a id="sym-285226"></a>

## ONNX_NAMESPACE::Common::Status::ErrorMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/status.h, строка 59 · prototype

```
const std::string & ONNX_NAMESPACE::Common::Status::ErrorMessage() const
```

Реализация для этой записи пока не установлена.

<a id="sym-285227"></a>

## ONNX_NAMESPACE::Common::Status::ToString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/status.h, строка 61 · prototype

```
std::string ONNX_NAMESPACE::Common::Status::ToString() const
```

Реализация для этой записи пока не установлена.

<a id="sym-285228"></a>

## ONNX_NAMESPACE::Common::Status::operator ==

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/status.h, строка 63 · function

```
bool ONNX_NAMESPACE::Common::Status::operator ==(const Status & other) const
```

AST · строки 63–65

```
64 Возвращает (this->state_ == other.state_) || (ToString() == other.ToString())
```

<a id="sym-285229"></a>

## ONNX_NAMESPACE::Common::Status::operator !=

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/status.h, строка 67 · function

```
bool ONNX_NAMESPACE::Common::Status::operator !=(const Status & other) const
```

AST · строки 67–69

```
68 Возвращает !(*this == other)
```

<a id="sym-285230"></a>

## ONNX_NAMESPACE::Common::Status::OK

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/status.h, строка 71 · prototype

```
const Status & ONNX_NAMESPACE::Common::Status::OK()
```

Реализация для этой записи пока не установлена.

<a id="sym-285231"></a>

## ONNX_NAMESPACE::Common::Status::State::State

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/status.h, строка 75 · function

```
ONNX_NAMESPACE::Common::Status::State::State(StatusCategory cat_,int code_,std::string msg_)
```

AST · строки 75–75

```
75 Инициализирует — : category(cat_), code(code_), msg(std::move(msg_))
75 Пустое тело функции.
```

<a id="sym-285232"></a>

## ONNX_NAMESPACE::Common::Status::EmptyString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/status.h, строка 82 · prototype

```
const std::string & ONNX_NAMESPACE::Common::Status::EmptyString()
```

Реализация для этой записи пока не установлена.

<a id="sym-285233"></a>

## ONNX_NAMESPACE::Common::operator <<

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/status.h, строка 88 · function

```
std::ostream & ONNX_NAMESPACE::Common::operator <<(std::ostream & out,const Status & status)
```

Границы Ctags · строки 88–90

```
89 Возвращает out << status.ToString()
```

<a id="sym-285234"></a>

## ONNX_NAMESPACE::make_unique

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/stl_backports.h, строка 48 · function

```
std::enable_if<!std::is_array<T>::value,std::unique_ptr<T>>::type ONNX_NAMESPACE::make_unique(Args &&...args)
```

AST · строки 48–50

```
49 Возвращает std::unique_ptr<T>(new T(std::forward<Args>(args)...))
```

<a id="sym-285235"></a>

## ONNX_NAMESPACE::make_unique

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/stl_backports.h, строка 54 · function

```
std::enable_if<std::is_array<T>::value,std::unique_ptr<T>>::type ONNX_NAMESPACE::make_unique(const size_t n)
```

AST · строки 54–56

```
55 Возвращает std::unique_ptr<T>(new typename std::remove_extent<T>::type[n]())
```

<a id="sym-285236"></a>

## ONNX_NAMESPACE::make_unique

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/stl_backports.h, строка 60 · prototype

```
std::enable_if<std::extent<T>::value!=0,std::unique_ptr<T>>::type ONNX_NAMESPACE::make_unique(Args &&...)
```

Явное объявление · строки 60–60

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-285237"></a>

## ONNX_NAMESPACE::Tensor::bin_func

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/tensor.h, строка 40 · prototype

```
void ONNX_NAMESPACE::Tensor::bin_func(const F & f,T * ptr,const T * a_ptr)
```

[Разбор связанной реализации](symbols-0286.md#sym-285287)

<a id="sym-285238"></a>

## ONNX_NAMESPACE::Tensor::un_func

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/tensor.h, строка 43 · prototype

```
void ONNX_NAMESPACE::Tensor::un_func(const F & f,T * ptr)
```

[Разбор связанной реализации](symbols-0286.md#sym-285288)

<a id="sym-285239"></a>

## ONNX_NAMESPACE::Tensor::scale_dim

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/tensor.h, строка 46 · prototype

```
void ONNX_NAMESPACE::Tensor::scale_dim(T * ptr,const T * s_ptr)
```

[Разбор связанной реализации](symbols-0286.md#sym-285289)

<a id="sym-285240"></a>

## ONNX_NAMESPACE::Tensor::Tensor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/tensor.h, строка 49 · function

```
ONNX_NAMESPACE::Tensor::Tensor()
```

AST · строки 49–55

```
50 Инициализирует — : is_segment_(false), segment_begin_(0), segment_end_(0), has_name_(false), elem_type_(ONNX_NAMESPACE::TensorProto_DataType_UNDEFINED), is_raw_data_(false)
55 Пустое тело функции.
```

<a id="sym-285241"></a>

## ONNX_NAMESPACE::Tensor::Tensor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/tensor.h, строка 57 · function

```
ONNX_NAMESPACE::Tensor::Tensor(const Tensor & other)
```

AST · строки 57–77

```
58 Инициализирует — : is_segment_(other.is_segment_), segment_begin_(other.segment_begin_), segment_end_(other.segment_end_), has_name_(other.has_name_), elem_type_(other.elem_type_), sizes_(other.sizes_), float_data_(other.float_data_), double_data_(other.double_data_), int32_data_(other.int32_data_), int64_data_(other.int64_data_), uint64_data_(other.uint64_data_), is_raw_data_(other.is_raw_data_)
71 Вызывает string_data_.resize(other.string_data_.size())
72 Цикл — for (unsigned int i = 0; i < other.string_data_.size(); ++i)
73   Записывает в string_data_[i] значение std::string(other.string_data_[i].data(), other.string_data_[i].size())
75 Записывает в name_ значение std::string(other.name_.data(), other.name_.size())
76 Записывает в raw_data_ значение std::string(other.raw_data_.data(), other.raw_data_.size())
```

<a id="sym-285242"></a>

## ONNX_NAMESPACE::Tensor::Tensor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/tensor.h, строка 78 · prototype

```
ONNX_NAMESPACE::Tensor::Tensor(Tensor &&)
```

Явное объявление · строки 78–78

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-285243"></a>

## ONNX_NAMESPACE::Tensor::~Tensor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/tensor.h, строка 79 · prototype

```
ONNX_NAMESPACE::Tensor::~Tensor()
```

Явное объявление · строки 79–79

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-285244"></a>

## ONNX_NAMESPACE::swap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/tensor.h, строка 81 · function

```
void ONNX_NAMESPACE::swap(Tensor & first,Tensor & second)
```

AST · строки 81–98

```
82 Объявляет — using std::swap;
83 Вызывает swap(first.is_segment_, second.is_segment_)
84 Вызывает swap(first.segment_begin_, second.segment_begin_)
85 Вызывает swap(first.segment_end_, second.segment_end_)
86 Вызывает swap(first.has_name_, second.has_name_)
87 Вызывает swap(first.name_, second.name_)
88 Вызывает swap(first.elem_type_, second.elem_type_)
89 Вызывает swap(first.sizes_, second.sizes_)
90 Вызывает swap(first.float_data_, second.float_data_)
91 Вызывает swap(first.double_data_, second.double_data_)
92 Вызывает swap(first.int32_data_, second.int32_data_)
93 Вызывает swap(first.int64_data_, second.int64_data_)
94 Вызывает swap(first.uint64_data_, second.uint64_data_)
95 Вызывает swap(first.is_raw_data_, second.is_raw_data_)
96 Вызывает swap(first.string_data_, second.string_data_)
97 Вызывает swap(first.raw_data_, second.raw_data_)
```

<a id="sym-285245"></a>

## ONNX_NAMESPACE::Tensor::operator =

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/tensor.h, строка 100 · function

```
Tensor & ONNX_NAMESPACE::Tensor::operator =(Tensor other)
```

Границы Ctags · строки 100–103

```
101 Вызывает swap(*this, other)
102 Возвращает *this
```

<a id="sym-285246"></a>

## ONNX_NAMESPACE::Tensor::sizes

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/tensor.h, строка 105 · function

```
const std::vector<int64_t> & ONNX_NAMESPACE::Tensor::sizes() const
```

Границы Ctags · строки 105–107

```
106 Возвращает sizes_
```

<a id="sym-285247"></a>

## ONNX_NAMESPACE::Tensor::sizes

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/tensor.h, строка 108 · function

```
std::vector<int64_t> & ONNX_NAMESPACE::Tensor::sizes()
```

Границы Ctags · строки 108–110

```
109 Возвращает sizes_
```

<a id="sym-285248"></a>

## ONNX_NAMESPACE::Tensor::size_from_dim

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/tensor.h, строка 112 · function

```
int64_t ONNX_NAMESPACE::Tensor::size_from_dim(int dim) const
```

AST · строки 112–118

```
113 Если (dim < 0)
114   Обновляет dim операцией += с (int)sizes_.size()
116 Вызывает ONNX_ASSERT(dim >= 0 && (size_t)dim < sizes_.size())
117 Возвращает std::accumulate(sizes_.begin() + dim, sizes_.end(), (int64_t)1, std::multiplies<int64_t>{})
```

<a id="sym-285249"></a>

## ONNX_NAMESPACE::Tensor::elem_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/tensor.h, строка 120 · function

```
int32_t ONNX_NAMESPACE::Tensor::elem_type() const
```

AST · строки 120–122

```
121 Возвращает elem_type_
```

<a id="sym-285250"></a>

## ONNX_NAMESPACE::Tensor::elem_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/tensor.h, строка 124 · function

```
int32_t & ONNX_NAMESPACE::Tensor::elem_type()
```

Границы Ctags · строки 124–126

```
125 Возвращает elem_type_
```

<a id="sym-285251"></a>

## ONNX_NAMESPACE::Tensor::strings

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/tensor.h, строка 128 · function

```
std::vector<std::string> & ONNX_NAMESPACE::Tensor::strings()
```

Границы Ctags · строки 128–130

```
129 Возвращает string_data_
```

<a id="sym-285252"></a>

## ONNX_NAMESPACE::Tensor::strings

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/tensor.h, строка 132 · function

```
const std::vector<std::string> & ONNX_NAMESPACE::Tensor::strings() const
```

Границы Ctags · строки 132–134

```
133 Возвращает string_data_
```

<a id="sym-285253"></a>

## ONNX_NAMESPACE::Tensor::floats

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/tensor.h, строка 136 · function

```
std::vector<float> & ONNX_NAMESPACE::Tensor::floats()
```

Границы Ctags · строки 136–138

```
137 Возвращает float_data_
```

<a id="sym-285254"></a>

## ONNX_NAMESPACE::Tensor::floats

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/tensor.h, строка 140 · function

```
const std::vector<float> & ONNX_NAMESPACE::Tensor::floats() const
```

Границы Ctags · строки 140–142

```
141 Возвращает float_data_
```

<a id="sym-285255"></a>

## ONNX_NAMESPACE::Tensor::doubles

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/tensor.h, строка 144 · function

```
std::vector<double> & ONNX_NAMESPACE::Tensor::doubles()
```

Границы Ctags · строки 144–146

```
145 Возвращает double_data_
```

<a id="sym-285256"></a>

## ONNX_NAMESPACE::Tensor::doubles

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/tensor.h, строка 148 · function

```
const std::vector<double> & ONNX_NAMESPACE::Tensor::doubles() const
```

Границы Ctags · строки 148–150

```
149 Возвращает double_data_
```

<a id="sym-285257"></a>

## ONNX_NAMESPACE::Tensor::int32s

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/tensor.h, строка 152 · function

```
std::vector<int32_t> & ONNX_NAMESPACE::Tensor::int32s()
```

Границы Ctags · строки 152–154

```
153 Возвращает int32_data_
```

<a id="sym-285258"></a>

## ONNX_NAMESPACE::Tensor::int32s

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/tensor.h, строка 156 · function

```
const std::vector<int32_t> & ONNX_NAMESPACE::Tensor::int32s() const
```

Границы Ctags · строки 156–158

```
157 Возвращает int32_data_
```

<a id="sym-285259"></a>

## ONNX_NAMESPACE::Tensor::int64s

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/tensor.h, строка 160 · function

```
std::vector<int64_t> & ONNX_NAMESPACE::Tensor::int64s()
```

Границы Ctags · строки 160–162

```
161 Возвращает int64_data_
```

<a id="sym-285260"></a>

## ONNX_NAMESPACE::Tensor::int64s

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/tensor.h, строка 164 · function

```
const std::vector<int64_t> & ONNX_NAMESPACE::Tensor::int64s() const
```

Границы Ctags · строки 164–166

```
165 Возвращает int64_data_
```

<a id="sym-285261"></a>

## ONNX_NAMESPACE::Tensor::uint64s

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/tensor.h, строка 168 · function

```
std::vector<uint64_t> & ONNX_NAMESPACE::Tensor::uint64s()
```

Границы Ctags · строки 168–170

```
169 Возвращает uint64_data_
```

<a id="sym-285262"></a>

## ONNX_NAMESPACE::Tensor::uint64s

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/tensor.h, строка 172 · function

```
const std::vector<uint64_t> & ONNX_NAMESPACE::Tensor::uint64s() const
```

Границы Ctags · строки 172–174

```
173 Возвращает uint64_data_
```

<a id="sym-285263"></a>

## ONNX_NAMESPACE::Tensor::raw

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/tensor.h, строка 176 · function

```
const std::string & ONNX_NAMESPACE::Tensor::raw() const
```

Границы Ctags · строки 176–178

```
177 Возвращает raw_data_
```

<a id="sym-285264"></a>

## ONNX_NAMESPACE::Tensor::set_raw_data

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/tensor.h, строка 180 · function

```
void ONNX_NAMESPACE::Tensor::set_raw_data(std::string raw_data)
```

AST · строки 180–183

```
181 Записывает в is_raw_data_ значение true
182 Записывает в raw_data_ значение std::move(raw_data)
```

<a id="sym-285265"></a>

## ONNX_NAMESPACE::Tensor::data

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/tensor.h, строка 186 · prototype

```
T * ONNX_NAMESPACE::Tensor::data()
```

Реализация для этой записи пока не установлена.

<a id="sym-285266"></a>

## ONNX_NAMESPACE::Tensor::data

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/tensor.h, строка 189 · prototype

```
const T * ONNX_NAMESPACE::Tensor::data() const
```

Реализация для этой записи пока не установлена.

<a id="sym-285267"></a>

## ONNX_NAMESPACE::Tensor::is_segment

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/tensor.h, строка 191 · function

```
bool ONNX_NAMESPACE::Tensor::is_segment() const
```

AST · строки 191–193

```
192 Возвращает is_segment_
```

<a id="sym-285268"></a>

## ONNX_NAMESPACE::Tensor::segment_begin

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/tensor.h, строка 195 · function

```
int64_t ONNX_NAMESPACE::Tensor::segment_begin() const
```

AST · строки 195–197

```
196 Возвращает segment_begin_
```

<a id="sym-285269"></a>

## ONNX_NAMESPACE::Tensor::segment_end

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/tensor.h, строка 199 · function

```
int64_t ONNX_NAMESPACE::Tensor::segment_end() const
```

AST · строки 199–201

```
200 Возвращает segment_end_
```

<a id="sym-285270"></a>

## ONNX_NAMESPACE::Tensor::set_segment_begin_and_end

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/tensor.h, строка 203 · function

```
void ONNX_NAMESPACE::Tensor::set_segment_begin_and_end(int64_t begin,int64_t end)
```

AST · строки 203–207

```
204 Записывает в is_segment_ значение true
205 Записывает в segment_begin_ значение begin
206 Записывает в segment_end_ значение end
```

<a id="sym-285271"></a>

## ONNX_NAMESPACE::Tensor::hasName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/tensor.h, строка 209 · function

```
bool ONNX_NAMESPACE::Tensor::hasName() const
```

AST · строки 209–211

```
210 Возвращает has_name_
```

<a id="sym-285272"></a>

## ONNX_NAMESPACE::Tensor::name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/tensor.h, строка 213 · function

```
const std::string & ONNX_NAMESPACE::Tensor::name() const
```

Границы Ctags · строки 213–215

```
214 Возвращает name_
```

<a id="sym-285273"></a>

## ONNX_NAMESPACE::Tensor::setName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/tensor.h, строка 217 · function

```
void ONNX_NAMESPACE::Tensor::setName(std::string name)
```

AST · строки 217–220

```
218 Записывает в has_name_ значение true
219 Записывает в name_ значение std::move(name)
```

<a id="sym-285274"></a>

## ONNX_NAMESPACE::Tensor::is_raw_data

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/tensor.h, строка 222 · function

```
bool ONNX_NAMESPACE::Tensor::is_raw_data() const
```

AST · строки 222–224

```
223 Возвращает is_raw_data_
```

<a id="sym-285275"></a>

## ONNX_NAMESPACE::Tensor::add

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/tensor.h, строка 231 · prototype

```
void ONNX_NAMESPACE::Tensor::add(const Tensor & a)
```

Комментарий исходника

```
this += a
Supported for
FLOAT, BOOL, INT8, INT16, INT32, UINT8, UINT16, INT64,
UINT32, UINT64, DOUBLE,
TODO: Support for FLOAT16, COMPLEX64, COMPLEX128
```

<a id="sym-285276"></a>

## ONNX_NAMESPACE::Tensor::subtract

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/tensor.h, строка 238 · prototype

```
void ONNX_NAMESPACE::Tensor::subtract(const Tensor & a)
```

Комментарий исходника

```
this -= a
Supported for
FLOAT, BOOL, INT8, INT16, INT32, UINT8, UINT16, INT64,
UINT32, UINT64, DOUBLE
TODO: Support for FLOAT16, COMPLEX64, COMPLEX128
```

<a id="sym-285277"></a>

## ONNX_NAMESPACE::Tensor::multiply

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/tensor.h, строка 245 · prototype

```
void ONNX_NAMESPACE::Tensor::multiply(const Tensor & a)
```

Комментарий исходника

```
this *= a
Supported for
FLOAT, BOOL, INT8, INT16, INT32, UINT8, UINT16, INT64,
UINT32, UINT64, DOUBLE
TODO: Support for FLOAT16, COMPLEX64, COMPLEX128
```

<a id="sym-285278"></a>

## ONNX_NAMESPACE::Tensor::divide

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/tensor.h, строка 252 · prototype

```
void ONNX_NAMESPACE::Tensor::divide(const Tensor & a)
```

Комментарий исходника

```
this /= a
Supported for
FLOAT, INT8, INT16, INT32, UINT8, UINT16, INT64,
UINT32, UINT64, DOUBLE
TODO: Support for FLOAT16, COMPLEX64, COMPLEX128
```

<a id="sym-285279"></a>

## ONNX_NAMESPACE::Tensor::sqrt

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/tensor.h, строка 258 · prototype

```
void ONNX_NAMESPACE::Tensor::sqrt()
```

Комментарий исходника

```
Element-wise square root of This
Supported for
FLOAT, DOUBLE,
TODO: Support for FLOAT16
```

<a id="sym-285280"></a>

## ONNX_NAMESPACE::Tensor::scale_by_first_dim

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/tensor.h, строка 265 · prototype

```
void ONNX_NAMESPACE::Tensor::scale_by_first_dim(const Tensor & s)
```

[Разбор связанной реализации](symbols-0286.md#sym-285291)

Комментарий исходника

```
Element wise scaling of tensor s
s is one dimensional, has size M, where M is size of first dimension of tensor
s must have has data type corresponding to this
Supported for
FLOAT16, FLOAT, DOUBLE
```

<a id="sym-285281"></a>

## ONNX_NAMESPACE::define_data

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/tensor.h, строка 287 · prototype

```
ONNX_NAMESPACE::define_data(float,float_data_)
```

[Одноимённые определения макроса](macros.md#macro-2286)

<a id="sym-285282"></a>

## ONNX_NAMESPACE::define_data

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/tensor.h, строка 288 · prototype

```
ONNX_NAMESPACE::define_data(double,double_data_)
```

[Одноимённые определения макроса](macros.md#macro-2286)

<a id="sym-285283"></a>

## ONNX_NAMESPACE::define_data

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/tensor.h, строка 289 · prototype

```
ONNX_NAMESPACE::define_data(int32_t,int32_data_)
```

[Одноимённые определения макроса](macros.md#macro-2286)

<a id="sym-285284"></a>

## ONNX_NAMESPACE::define_data

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/tensor.h, строка 290 · prototype

```
ONNX_NAMESPACE::define_data(int64_t,int64_data_)
```

[Одноимённые определения макроса](macros.md#macro-2286)

<a id="sym-285285"></a>

## ONNX_NAMESPACE::define_data

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/tensor.h, строка 291 · prototype

```
ONNX_NAMESPACE::define_data(uint64_t,uint64_data_)
```

[Одноимённые определения макроса](macros.md#macro-2286)

<a id="sym-285286"></a>

## ONNX_NAMESPACE::define_data

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/tensor.h, строка 292 · prototype

```
ONNX_NAMESPACE::define_data(std::string,string_data_)
```

[Одноимённые определения макроса](macros.md#macro-2286)

<a id="sym-285287"></a>

## ONNX_NAMESPACE::Tensor::bin_func

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/tensor.h, строка 296 · function

```
void ONNX_NAMESPACE::Tensor::bin_func(const F & f,T * ptr,const T * a_ptr)
```

AST · строки 296–301

```
297 Объявляет — const int64_t num_elements = size_from_dim(0);
298 Цикл — for (int64_t i = 0; i < num_elements; ++i)
299   Записывает в ptr[i] значение f(ptr[i], a_ptr[i])
```

<a id="sym-285288"></a>

## ONNX_NAMESPACE::Tensor::un_func

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/tensor.h, строка 304 · function

```
void ONNX_NAMESPACE::Tensor::un_func(const F & f,T * ptr)
```

AST · строки 304–309

```
305 Объявляет — const int64_t num_elements = size_from_dim(0);
306 Цикл — for (int64_t i = 0; i < num_elements; ++i)
307   Записывает в ptr[i] значение f(ptr[i])
```

<a id="sym-285289"></a>

## ONNX_NAMESPACE::Tensor::scale_dim

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/tensor.h, строка 312 · function

```
void ONNX_NAMESPACE::Tensor::scale_dim(T * ptr,const T * s_ptr)
```

AST · строки 312–321

```
313 Объявляет — int64_t elems_per_first_dim = size_from_dim(1);
314 Объявляет — int64_t first_dim_size = sizes_[0];
315 Объявляет — int64_t counter = 0;
316 Цикл — for (int64_t i = 0; i < first_dim_size; ++i)
317   Цикл — for (int64_t j = 0; j < elems_per_first_dim; ++j)
318     Обновляет ptr[counter++] операцией *= с s_ptr[i]
```

<a id="sym-285290"></a>

## ONNX_NAMESPACE::APPLY_BINARY_FUNCTION

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/tensor.h, строка 369 · function

```
ONNX_NAMESPACE::APPLY_BINARY_FUNCTION(add,std::plus)
```

Границы Ctags · строки 369–389

```
377 Выбор ветви — switch (elem_type_)
378   Ветка ONNX_NAMESPACE::TensorProto_DataType_FLOAT
379     Вызывает un_func<float (*)(float), float>(std::sqrt, data<float>())
380     Выходит из ближайшего цикла или switch — break;
382   Ветка ONNX_NAMESPACE::TensorProto_DataType_DOUBLE
383     Вызывает un_func<double (*)(double), double>(std::sqrt, data<double>())
384     Выходит из ближайшего цикла или switch — break;
386   Ветка default
387     Вызывает TENSOR_ASSERTM(false, "Operation sqrt not supported for data type %s", to_string(elem_type_).c_str())
```

<a id="sym-285291"></a>

## ONNX_NAMESPACE::Tensor::scale_by_first_dim

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/common/tensor.h, строка 391 · function

```
void ONNX_NAMESPACE::Tensor::scale_by_first_dim(const Tensor & other)
```

AST · строки 391–412

```
392 Вызывает ONNX_ASSERT(sizes_.size() > 1 && other.sizes().size() == 1 && other.sizes()[0] == sizes_[0])
393 Вызывает ONNX_ASSERT(other.elem_type() == elem_type_)
395 Выбор ветви — switch (elem_type_)
396   Ветка ONNX_NAMESPACE::TensorProto_DataType_FLOAT
397     Вызывает scale_dim(data<float>(), other.data<float>())
398     Выходит из ближайшего цикла или switch — break;
400   Ветка ONNX_NAMESPACE::TensorProto_DataType_FLOAT16
401     Вызывает scale_dim(data<int32_t>(), other.data<int32_t>())
402     Выходит из ближайшего цикла или switch — break;
404   Ветка ONNX_NAMESPACE::TensorProto_DataType_DOUBLE
405     Вызывает scale_dim(data<double>(), other.data<double>())
406     Выходит из ближайшего цикла или switch — break;
408   Ветка default
409     Вызывает TENSOR_ASSERTM( false, "Operation scale_by_first_dim not supported for data type %s", to_string(elem_type_).c_str())
```

<a id="sym-285292"></a>

## ONNX_NAMESPACE::MakeAttribute

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/attr_proto_util.h, строка 11 · prototype

```
AttributeProto ONNX_NAMESPACE::MakeAttribute(const std::string & attr_name,const float & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-285293"></a>

## ONNX_NAMESPACE::MakeAttribute

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/attr_proto_util.h, строка 12 · prototype

```
AttributeProto ONNX_NAMESPACE::MakeAttribute(const std::string & attr_name,const int64_t & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-285294"></a>

## ONNX_NAMESPACE::MakeAttribute

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/attr_proto_util.h, строка 13 · prototype

```
AttributeProto ONNX_NAMESPACE::MakeAttribute(const std::string & attr_name,const std::string & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-285295"></a>

## ONNX_NAMESPACE::MakeAttribute

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/attr_proto_util.h, строка 14 · prototype

```
AttributeProto ONNX_NAMESPACE::MakeAttribute(const std::string & attr_name,const TensorProto & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-285296"></a>

## ONNX_NAMESPACE::MakeAttribute

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/attr_proto_util.h, строка 15 · prototype

```
AttributeProto ONNX_NAMESPACE::MakeAttribute(const std::string & attr_name,const GraphProto & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-285297"></a>

## ONNX_NAMESPACE::MakeAttribute

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/attr_proto_util.h, строка 16 · prototype

```
AttributeProto ONNX_NAMESPACE::MakeAttribute(const std::string & attr_name,const std::vector<float> & values)
```

Реализация для этой записи пока не установлена.

<a id="sym-285298"></a>

## ONNX_NAMESPACE::MakeAttribute

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/attr_proto_util.h, строка 17 · prototype

```
AttributeProto ONNX_NAMESPACE::MakeAttribute(const std::string & attr_name,const std::vector<int64_t> & values)
```

Реализация для этой записи пока не установлена.

<a id="sym-285299"></a>

## ONNX_NAMESPACE::MakeAttribute

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/attr_proto_util.h, строка 18 · prototype

```
AttributeProto ONNX_NAMESPACE::MakeAttribute(const std::string & attr_name,const std::vector<std::string> & values)
```

Реализация для этой записи пока не установлена.

<a id="sym-285300"></a>

## ONNX_NAMESPACE::MakeAttribute

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/attr_proto_util.h, строка 19 · prototype

```
AttributeProto ONNX_NAMESPACE::MakeAttribute(const std::string & attr_name,const std::vector<TensorProto> & values)
```

Реализация для этой записи пока не установлена.

<a id="sym-285301"></a>

## ONNX_NAMESPACE::MakeAttribute

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/attr_proto_util.h, строка 20 · prototype

```
AttributeProto ONNX_NAMESPACE::MakeAttribute(const std::string & attr_name,const std::vector<GraphProto> & values)
```

Реализация для этой записи пока не установлена.

<a id="sym-285302"></a>

## ONNX_NAMESPACE::MakeRefAttribute

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/attr_proto_util.h, строка 26 · prototype

```
AttributeProto ONNX_NAMESPACE::MakeRefAttribute(const std::string & attr_name,AttributeProto_AttributeType type)
```

Комментарий исходника

```
Make a "reference" attribute for a node in a function body.
<attr_name> specifies the attribute name of both the function node and its
function body node. They're using the same attribute name.
<type> specifies the attribute type.
```

<a id="sym-285303"></a>

## ONNX_NAMESPACE::MakeRefAttribute

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/attr_proto_util.h, строка 33 · prototype

```
AttributeProto ONNX_NAMESPACE::MakeRefAttribute(const std::string & attr_name,const std::string & referred_attr_name,AttributeProto_AttributeType type)
```

Комментарий исходника

```
Make a "reference" attribute for a node in a function body.
<attr_name> specifies the attribute name of the function body node.
<referred_attr_name> specifies the referred attribute name of the function
node.
<type> specifies the attribute type.
```

<a id="sym-285304"></a>

## ONNX_NAMESPACE::appendDimToTensorShapeProto

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/data_propagators.h, строка 9 · function

```
void ONNX_NAMESPACE::appendDimToTensorShapeProto(TensorShapeProto & tsp,const TensorShapeProto * input_data,int index)
```

AST · строки 9–15

```
10 Если (index >= input_data->dim_size() || index < -input_data->dim_size())
11   Вызывает fail_shape_inference("indices must be in [-rank, rank-1].")
12 Иначе
13   Записывает в *tsp.add_dim() значение input_data->dim((index < 0) ? input_data->dim_size() + index : index)
```

<a id="sym-285305"></a>

## ONNX_NAMESPACE::axisIsZero

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/data_propagators.h, строка 18 · function

```
bool ONNX_NAMESPACE::axisIsZero(DataPropagationContext & ctx,bool defaultZero=false)
```

AST · строки 18–44

```
19 Объявляет — auto axisAttr = ctx.getAttribute("axis");
21 Если (!axisAttr)
22   Если (defaultZero)
23     Возвращает true
24   Иначе
25     Вызывает fail_shape_inference("Required attribute axis is missing")
26     Возвращает false
29 Объявляет — int axis = static_cast<int>(axisAttr->i());
30 Объявляет — auto input_data_0 = ctx.getInputData(0);
31 Если (input_data_0 == nullptr)
32   Возвращает false
34 Объявляет — int rank = input_data_0->dim_size();
35 Если (axis < -rank || axis >= rank)
36   Вызывает fail_shape_inference("axis must be in [-rank, rank-1].")
37   Возвращает false
39 Если (axis < 0)
40   Обновляет axis операцией += с rank
43 Возвращает axis == 0
```

<a id="sym-285306"></a>

## ONNX_NAMESPACE::PropagateShapeDataFromInputToOutput

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/data_propagators.h, строка 46 · function

```
void ONNX_NAMESPACE::PropagateShapeDataFromInputToOutput(DataPropagationContext & ctx,int idx)
```

AST · строки 46–54

```
48 Объявляет — const auto input_data = ctx.getInputData(idx);
49 Если (input_data != nullptr)
50   Объявляет — TensorShapeProto tsp;
51   Вызывает tsp.CopyFrom(*input_data)
52   Вызывает ctx.addOutputData(0, std::move(tsp))
```

<a id="sym-285307"></a>

## ONNX_NAMESPACE::GatherOp13DataPropagator

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/data_propagators.h, строка 56 · function

```
void ONNX_NAMESPACE::GatherOp13DataPropagator(DataPropagationContext & ctx)
```

AST · строки 56–79

```
57 Если (!axisIsZero(ctx, true))
58   Завершает вызов без значения
60 Объявляет — const auto input_data = ctx.getInputData(0);
61 Если (input_data == nullptr)
62   Завершает вызов без значения
64 Объявляет — const auto input_indices = ctx.getInputData(1);
65 Если (input_data == nullptr || input_indices == nullptr)
66   Завершает вызов без значения
68 Объявляет — TensorShapeProto tsp;
69 Цикл — for (int i = 0; i < input_indices->dim_size(); ++i)
70   Если (input_indices->dim(i).has_dim_value())
71     Вызывает appendDimToTensorShapeProto(tsp, input_data, input_indices->dim(i).dim_value())
72   Иначе
73     Завершает вызов без значения
76 Если (tsp.dim_size() > 0)
77   Вызывает ctx.addOutputData(0, std::move(tsp))
```

<a id="sym-285308"></a>

## ONNX_NAMESPACE::Utils::DataTypeUtils::ToType

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/data_type_utils.h, строка 41 · prototype

```
DataType ONNX_NAMESPACE::Utils::DataTypeUtils::ToType(const std::string & type_str)
```

Комментарий исходника

```
If the DataType input is invalid, this function will throw std::invalid_argument exception.
If ONNX_NO_EXCEPTIONS is set it will abort.
```

<a id="sym-285309"></a>

## ONNX_NAMESPACE::Utils::DataTypeUtils::ToType

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/data_type_utils.h, строка 45 · prototype

```
DataType ONNX_NAMESPACE::Utils::DataTypeUtils::ToType(const TypeProto & type_proto)
```

Комментарий исходника

```
If the DataType input is invalid, this function will throw std::invalid_argument exception.
If ONNX_NO_EXCEPTIONS is set it will abort.
```

<a id="sym-285310"></a>

## ONNX_NAMESPACE::Utils::DataTypeUtils::ToTypeProto

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/data_type_utils.h, строка 49 · prototype

```
const TypeProto & ONNX_NAMESPACE::Utils::DataTypeUtils::ToTypeProto(const DataType & data_type)
```

Комментарий исходника

```
If the DataType input is invalid, this function will throw std::invalid_argument exception.
If ONNX_NO_EXCEPTIONS is set it will abort.
```

<a id="sym-285311"></a>

## ONNX_NAMESPACE::Utils::DataTypeUtils::ToDataTypeString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/data_type_utils.h, строка 50 · prototype

```
std::string ONNX_NAMESPACE::Utils::DataTypeUtils::ToDataTypeString(int32_t tensor_data_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-285312"></a>

## ONNX_NAMESPACE::Utils::DataTypeUtils::FromString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/data_type_utils.h, строка 53 · prototype

```
void ONNX_NAMESPACE::Utils::DataTypeUtils::FromString(const std::string & type_str,TypeProto & type_proto)
```

Реализация для этой записи пока не установлена.

<a id="sym-285313"></a>

## ONNX_NAMESPACE::Utils::DataTypeUtils::FromDataTypeString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/data_type_utils.h, строка 55 · prototype

```
void ONNX_NAMESPACE::Utils::DataTypeUtils::FromDataTypeString(const std::string & type_str,int32_t & tensor_data_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-285314"></a>

## ONNX_NAMESPACE::Utils::DataTypeUtils::ToString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/data_type_utils.h, строка 57 · prototype

```
std::string ONNX_NAMESPACE::Utils::DataTypeUtils::ToString(const TypeProto & type_proto,const std::string & left="",const std::string & right="")
```

Реализация для этой записи пока не установлена.

<a id="sym-285315"></a>

## ONNX_NAMESPACE::Utils::DataTypeUtils::IsValidDataTypeString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/data_type_utils.h, строка 62 · prototype

```
bool ONNX_NAMESPACE::Utils::DataTypeUtils::IsValidDataTypeString(const std::string & type_str)
```

Реализация для этой записи пока не установлена.

<a id="sym-285316"></a>

## ONNX_NAMESPACE::Utils::DataTypeUtils::GetTypeStrToProtoMap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/data_type_utils.h, строка 64 · prototype

```
std::unordered_map<std::string,TypeProto> & ONNX_NAMESPACE::Utils::DataTypeUtils::GetTypeStrToProtoMap()
```

Реализация для этой записи пока не установлена.

<a id="sym-285317"></a>

## ONNX_NAMESPACE::Utils::DataTypeUtils::GetTypeStrLock

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/data_type_utils.h, строка 67 · prototype

```
std::mutex & ONNX_NAMESPACE::Utils::DataTypeUtils::GetTypeStrLock()
```

Комментарий исходника

```
Returns lock used for concurrent updates to TypeStrToProtoMap.
```

<a id="sym-285318"></a>

## ONNX_NAMESPACE::FunctionExpandHelper

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/function.h, строка 21 · prototype

```
void ONNX_NAMESPACE::FunctionExpandHelper(const NodeProto & node,const FunctionProto & func,GraphProto & g,const std::string & node_prefix="")
```

Комментарий исходника

```
Helper function to expand a function node given the function proto
```

<a id="sym-285319"></a>

## ONNX_NAMESPACE::FunctionBodyHelper::AttributeProtoWrapper::AttributeProtoWrapper

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/function.h, строка 32 · function

```
ONNX_NAMESPACE::FunctionBodyHelper::AttributeProtoWrapper::AttributeProtoWrapper()
```

AST · строки 32–32

```
32 Пустое тело функции.
```

<a id="sym-285320"></a>

## ONNX_NAMESPACE::FunctionBodyHelper::AttributeProtoWrapper::AttributeProtoWrapper

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/function.h, строка 34 · function

```
ONNX_NAMESPACE::FunctionBodyHelper::AttributeProtoWrapper::AttributeProtoWrapper(const AttributeProto & attr_prot)
```

Выполняет присваивание proto из attr_prot. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 34–36

```
35 Записывает в proto значение attr_prot
```

<a id="sym-285321"></a>

## ONNX_NAMESPACE::FunctionBodyHelper::AttributeProtoWrapper::AttributeProtoWrapper

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/function.h, строка 39 · function

```
ONNX_NAMESPACE::FunctionBodyHelper::AttributeProtoWrapper::AttributeProtoWrapper(const std::string & attr_name,const T & value)
```

AST · строки 39–41

```
40 Записывает в proto значение MakeAttribute(attr_name, value)
```

<a id="sym-285322"></a>

## ONNX_NAMESPACE::FunctionBodyHelper::NodeDef::NodeDef

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/function.h, строка 45 · function

```
ONNX_NAMESPACE::FunctionBodyHelper::NodeDef::NodeDef(std::vector<std::string> outputs,std::string op_type,std::vector<std::string> inputs,std::vector<AttributeProtoWrapper> attributes={},std::string domain="")
```

AST · строки 45–55

```
51 Инициализирует — : outputs(std::move(outputs)), op_type(std::move(op_type)), inputs(std::move(inputs)), attributes(std::move(attributes)), domain(std::move(domain))
55 Пустое тело функции.
```

<a id="sym-285323"></a>

## ONNX_NAMESPACE::FunctionBodyHelper::BuildNodes

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/function.h, строка 89 · prototype

```
std::vector<NodeProto> ONNX_NAMESPACE::FunctionBodyHelper::BuildNodes(const std::vector<NodeDef> & node_defs)
```

Комментарий исходника

```
BuildNodes() is an utility function for easily define a Function Body.

To build a simple node:
{{"Z"}, "Add", {"X", "Y"}} represents Z = Add(X,Y)

To build a node with attribute:
{{"Y"}, "Concat", {"X1", "X2", "X3"}, {{"axis", 1}}}
represents Y = Concat(X1,X2,X3) with axis = 1
The attribute type are infered from the attribute value's c++ type
Supported value types are
int64_t -> int, vector<int64_t> -> ints
float -> float, vector<float> -> floats
string -> string, vector<string> ->strings
For refering an attribute from parent, use:
{MakeRefAttribute("axes", AttributeProto::INTS)}}

To build a node which belongs to a domain other than onnx standard domain:
{{"Z"}, "Foo", {"X", "Y"}, "customdomain"} represents Z = customdomain.Foo(X,Y)
or
{{"Y"}, "Bar", {"X1", "X2", "X3"}, {{"axis", 1}}, "customdomain"}
represents Y = customdomain.Bar(X1,X2,X3) with axis = 1

For more examples, please find the references of this function
```

<a id="sym-285324"></a>

## ONNX_NAMESPACE::FunctionBodyHelper::BuildNodes

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/function.h, строка 91 · prototype

```
void ONNX_NAMESPACE::FunctionBodyHelper::BuildNodes(FunctionProto & functionProto,const std::vector<NodeDef> & node_defs)
```

Реализация для этой записи пока не установлена.

<a id="sym-285325"></a>

## ONNX_NAMESPACE::FunctionBodyHelper::BuildFunctionProto

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/function.h, строка 93 · prototype

```
bool ONNX_NAMESPACE::FunctionBodyHelper::BuildFunctionProto(FunctionProto & functionProto,const OpSchema & schema,const std::vector<NodeDef> & node_defs,const std::vector<OperatorSetIdProto> & relied_opsets)
```

Реализация для этой записи пока не установлена.

<a id="sym-285326"></a>

## ONNX_NAMESPACE::FunctionBodyHelper::Const

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/function.h, строка 100 · function

```
NodeDef ONNX_NAMESPACE::FunctionBodyHelper::Const(const std::string & name,const T & value)
```

AST · строки 100–102

```
101 Возвращает NodeDef{{name}, "Constant", {}, {{"value", ToTensor<T>(value)}}}
```

<a id="sym-285327"></a>

## ONNX_NAMESPACE::FunctionBodyHelper::Const

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/function.h, строка 105 · function

```
NodeDef ONNX_NAMESPACE::FunctionBodyHelper::Const(const std::string & name,const std::vector<T> & values)
```

AST · строки 105–107

```
106 Возвращает NodeDef{{name}, "Constant", {}, {{"value", ToTensor<T>(values)}}}
```

<a id="sym-285328"></a>

## ONNX_NAMESPACE::FunctionBuilder::FunctionBuilder

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/function.h, строка 112 · function

```
ONNX_NAMESPACE::FunctionBuilder::FunctionBuilder(FunctionProto & funProto_)
```

AST · строки 112–112

```
112 Инициализирует — : funProto(funProto_)
112 Пустое тело функции.
```

<a id="sym-285329"></a>

## ONNX_NAMESPACE::FunctionBuilder::Add

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/function.h, строка 114 · function

```
FunctionBuilder & ONNX_NAMESPACE::FunctionBuilder::Add(const char * nodes_txt)
```

Границы Ctags · строки 114–125

```
115 Объявляет — OnnxParser parser(nodes_txt);
116 Объявляет — auto& nodes = *funProto.mutable_node();
118 Цикл с условием — while (!parser.EndOfInput())
119   Объявляет — auto status = parser.Parse(*nodes.Add());
120   Если (!status.IsOK())
121     Вызывает ONNX_THROW_EX(std::logic_error("Error parsing node:" + status.ErrorMessage()))
124 Возвращает *this
```

<a id="sym-285330"></a>

## ONNX_NAMESPACE::FunctionBuilder::Add

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/function.h, строка 127 · function

```
FunctionBuilder & ONNX_NAMESPACE::FunctionBuilder::Add(const char * node_txt,const AttributeProto & attr)
```

Границы Ctags · строки 127–142

```
128 Объявляет — OnnxParser parser(node_txt);
129 Объявляет — auto& node = *funProto.add_node();
130 Объявляет — auto status = parser.Parse(node);
131 Если (!status.IsOK())
132   Вызывает ONNX_THROW_EX(std::logic_error("Error parsing node:" + status.ErrorMessage()))
135 Если (!parser.EndOfInput())
136   Вызывает ONNX_THROW_EX(std::logic_error("Error unexpected extra input in node:" + status.ErrorMessage()))
139 Записывает в *node.add_attribute() значение attr
141 Возвращает *this
```

<a id="sym-285331"></a>

## ONNX_NAMESPACE::FunctionBuilder::Add

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/function.h, строка 145 · function

```
FunctionBuilder & ONNX_NAMESPACE::FunctionBuilder::Add(const char * node_txt,const std::string & attr_name,const T & attr_value)
```

Границы Ctags · строки 145–147

```
146 Возвращает Add(node_txt, MakeAttribute(attr_name, attr_value))
```

<a id="sym-285332"></a>

## ONNX_NAMESPACE::FunctionBuilder::Const

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/function.h, строка 149 · function

```
FunctionBuilder & ONNX_NAMESPACE::FunctionBuilder::Const(const std::string & name,const TensorProto & tensor)
```

Границы Ctags · строки 149–153

```
150 Объявляет — std::string constant_op(name);
151 Обновляет constant_op операцией += с " = Constant()"
152 Возвращает Add(constant_op.c_str(), MakeAttribute("value", tensor))
```

<a id="sym-285333"></a>

## ONNX_NAMESPACE::FunctionBuilder::Const

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/function.h, строка 157 · function

```
FunctionBuilder & ONNX_NAMESPACE::FunctionBuilder::Const(const std::string & name,T const_value)
```

Границы Ctags · строки 157–161

```
158 Объявляет — std::string constant_op(name);
159 Обновляет constant_op операцией += с " = Constant()"
160 Возвращает Add(constant_op.c_str(), MakeAttribute("value", ToTensor(const_value)))
```

<a id="sym-285334"></a>

## ONNX_NAMESPACE::FunctionBuilder::Const1D

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/function.h, строка 165 · function

```
FunctionBuilder & ONNX_NAMESPACE::FunctionBuilder::Const1D(const std::string & name,T const_value)
```

Границы Ctags · строки 165–171

```
166 Объявляет — std::string constant_op(name);
167 Обновляет constant_op операцией += с " = Constant()"
168 Объявляет — auto tensor = ToTensor(const_value);
169 Вызывает tensor.add_dims(1)
170 Возвращает Add(constant_op.c_str(), MakeAttribute("value", tensor))
```

<a id="sym-285335"></a>

## ONNX_NAMESPACE::FunctionBuilder::Const

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/function.h, строка 175 · function

```
FunctionBuilder & ONNX_NAMESPACE::FunctionBuilder::Const(const std::string & name,const std::vector<T> & values)
```

Границы Ctags · строки 175–182

```
176 Объявляет — std::string constant_op(name);
177 Обновляет constant_op операцией += с " = Constant()"
178 Объявляет — auto tensor = ToTensor(values);
179 Вызывает tensor.add_dims(values.size())
181 Возвращает Add(constant_op.c_str(), MakeAttribute("value", tensor))
```

<a id="sym-285336"></a>

## ONNX_NAMESPACE::FunctionBuilder::AddOpset

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/function.h, строка 184 · function

```
FunctionBuilder & ONNX_NAMESPACE::FunctionBuilder::AddOpset(const char * domain,int version)
```

Границы Ctags · строки 184–189

```
185 Объявляет — auto* opset = funProto.add_opset_import();
186 Вызывает opset->set_domain(domain)
187 Вызывает opset->set_version(version)
188 Возвращает *this
```

<a id="sym-285337"></a>

## ONNX_NAMESPACE::SoftmaxFamilyDocGenerator

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/math/utils.h, строка 11 · prototype

```
std::function<void (OpSchema &)> ONNX_NAMESPACE::SoftmaxFamilyDocGenerator(const char * name,const char * description,const char * equation)
```

Реализация для этой записи пока не установлена.

<a id="sym-285338"></a>

## ONNX_NAMESPACE::OpSet_Onnx_ver1::ForEachSchema

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/operator_sets.h, строка 111 · function

```
void ONNX_NAMESPACE::OpSet_Onnx_ver1::ForEachSchema(std::function<void (OpSchema &&)> fn)
```

AST · строки 111–207

```
112 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 1, Abs)>())
113 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 1, Add)>())
114 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 1, And)>())
115 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 1, ArgMax)>())
116 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 1, ArgMin)>())
117 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 1, AveragePool)>())
118 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 1, BatchNormalization)>())
119 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 1, Cast)>())
120 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 1, Ceil)>())
121 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 1, Clip)>())
122 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 1, Concat)>())
123 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 1, Constant)>())
124 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 1, Conv)>())
125 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 1, ConvTranspose)>())
126 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 1, DepthToSpace)>())
127 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 1, Div)>())
128 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 1, Dropout)>())
129 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 1, Elu)>())
130 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 1, Equal)>())
131 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 1, Exp)>())
132 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 1, Flatten)>())
133 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 1, Floor)>())
134 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 1, GRU)>())
135 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 1, Gather)>())
136 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 1, Gemm)>())
137 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 1, GlobalAveragePool)>())
138 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 1, GlobalLpPool)>())
139 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 1, GlobalMaxPool)>())
140 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 1, Greater)>())
141 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 1, HardSigmoid)>())
142 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 1, Hardmax)>())
143 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 1, Identity)>())
144 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 1, If)>())
145 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 1, InstanceNormalization)>())
146 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 1, LRN)>())
147 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 1, LSTM)>())
148 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 1, LeakyRelu)>())
149 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 1, Less)>())
150 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 1, Log)>())
151 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 1, LogSoftmax)>())
152 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 1, Loop)>())
153 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 1, LpNormalization)>())
154 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 1, LpPool)>())
155 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 1, MatMul)>())
156 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 1, Max)>())
157 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 1, MaxPool)>())
158 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 1, MaxRoiPool)>())
159 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 1, Mean)>())
160 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 1, Min)>())
161 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 1, Mul)>())
162 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 1, Neg)>())
163 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 1, Not)>())
164 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 1, Or)>())
165 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 1, PRelu)>())
166 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 1, Pad)>())
167 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 1, Pow)>())
168 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 1, RNN)>())
169 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 1, RandomNormal)>())
170 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 1, RandomNormalLike)>())
171 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 1, RandomUniform)>())
172 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 1, RandomUniformLike)>())
173 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 1, Reciprocal)>())
174 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 1, ReduceL1)>())
175 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 1, ReduceL2)>())
176 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 1, ReduceLogSum)>())
177 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 1, ReduceLogSumExp)>())
178 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 1, ReduceMax)>())
179 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 1, ReduceMean)>())
180 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 1, ReduceMin)>())
181 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 1, ReduceProd)>())
182 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 1, ReduceSum)>())
183 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 1, ReduceSumSquare)>())
184 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 1, Relu)>())
185 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 1, Reshape)>())
186 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 1, Selu)>())
187 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 1, Shape)>())
188 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 1, Sigmoid)>())
189 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 1, Size)>())
190 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 1, Slice)>())
191 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 1, Softmax)>())
192 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 1, Softplus)>())
193 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 1, Softsign)>())
194 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 1, SpaceToDepth)>())
195 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 1, Split)>())
196 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 1, Sqrt)>())
197 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 1, Squeeze)>())
198 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 1, Sub)>())
199 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 1, Sum)>())
200 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 1, Tanh)>())
201 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 1, Tile)>())
202 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 1, TopK)>())
203 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 1, Transpose)>())
204 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 1, Unsqueeze)>())
205 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 1, Upsample)>())
206 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 1, Xor)>())
```

<a id="sym-285339"></a>

## ONNX_NAMESPACE::OpSet_Onnx_ver2::ForEachSchema

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/operator_sets.h, строка 219 · function

```
void ONNX_NAMESPACE::OpSet_Onnx_ver2::ForEachSchema(std::function<void (OpSchema &&)> fn)
```

AST · строки 219–224

```
220 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 2, GlobalLpPool)>())
221 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 2, LpPool)>())
222 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 2, Pad)>())
223 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 2, Split)>())
```

<a id="sym-285340"></a>

## ONNX_NAMESPACE::OpSet_Onnx_ver3::ForEachSchema

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/operator_sets.h, строка 233 · function

```
void ONNX_NAMESPACE::OpSet_Onnx_ver3::ForEachSchema(std::function<void (OpSchema &&)> fn)
```

AST · строки 233–235

```
234 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 3, GRU)>())
```

<a id="sym-285341"></a>

## ONNX_NAMESPACE::OpSet_Onnx_ver4::ForEachSchema

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/operator_sets.h, строка 244 · function

```
void ONNX_NAMESPACE::OpSet_Onnx_ver4::ForEachSchema(std::function<void (OpSchema &&)> fn)
```

AST · строки 244–246

```
245 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 4, Concat)>())
```

<a id="sym-285342"></a>

## ONNX_NAMESPACE::OpSet_Onnx_ver5::ForEachSchema

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/operator_sets.h, строка 255 · function

```
void ONNX_NAMESPACE::OpSet_Onnx_ver5::ForEachSchema(std::function<void (OpSchema &&)> fn)
```

AST · строки 255–257

```
256 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 5, Reshape)>())
```

<a id="sym-285343"></a>

## ONNX_NAMESPACE::OpSet_Onnx_ver6::ForEachSchema

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/operator_sets.h, строка 296 · function

```
void ONNX_NAMESPACE::OpSet_Onnx_ver6::ForEachSchema(std::function<void (OpSchema &&)> fn)
```

AST · строки 296–328

```
297 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 6, Abs)>())
298 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 6, Add)>())
299 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 6, BatchNormalization)>())
300 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 6, Cast)>())
301 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 6, Ceil)>())
302 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 6, Clip)>())
303 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 6, Div)>())
304 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 6, Dropout)>())
305 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 6, Elu)>())
306 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 6, Exp)>())
307 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 6, Floor)>())
308 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 6, Gemm)>())
309 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 6, HardSigmoid)>())
310 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 6, InstanceNormalization)>())
311 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 6, LeakyRelu)>())
312 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 6, Log)>())
313 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 6, Max)>())
314 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 6, Mean)>())
315 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 6, Min)>())
316 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 6, Mul)>())
317 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 6, Neg)>())
318 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 6, PRelu)>())
319 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 6, Reciprocal)>())
320 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 6, Relu)>())
321 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 6, Selu)>())
322 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 6, Sigmoid)>())
323 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 6, Sqrt)>())
324 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 6, Sub)>())
325 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 6, Sum)>())
326 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 6, Tanh)>())
327 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 6, Tile)>())
```

<a id="sym-285344"></a>

## ONNX_NAMESPACE::OpSet_Onnx_ver7::ForEachSchema

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/operator_sets.h, строка 363 · function

```
void ONNX_NAMESPACE::OpSet_Onnx_ver7::ForEachSchema(std::function<void (OpSchema &&)> fn)
```

AST · строки 363–391

```
364 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 7, Acos)>())
365 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 7, Add)>())
366 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 7, And)>())
367 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 7, Asin)>())
368 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 7, Atan)>())
369 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 7, AveragePool)>())
370 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 7, BatchNormalization)>())
371 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 7, Cos)>())
372 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 7, Div)>())
373 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 7, Dropout)>())
374 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 7, Equal)>())
375 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 7, Gemm)>())
376 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 7, Greater)>())
377 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 7, GRU)>())
378 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 7, Less)>())
379 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 7, LSTM)>())
380 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 7, Mul)>())
381 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 7, Or)>())
382 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 7, Pow)>())
383 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 7, RNN)>())
384 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 7, Sin)>())
385 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 7, Sub)>())
386 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 7, Tan)>())
387 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 7, Upsample)>())
388 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 7, Multinomial)>())
389 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 7, Xor)>())
390 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 7, PRelu)>())
```

<a id="sym-285345"></a>

## ONNX_NAMESPACE::OpSet_Onnx_ver8::ForEachSchema

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/operator_sets.h, строка 406 · function

```
void ONNX_NAMESPACE::OpSet_Onnx_ver8::ForEachSchema(std::function<void (OpSchema &&)> fn)
```

AST · строки 406–414

```
407 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 8, Expand)>())
408 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 8, Min)>())
409 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 8, Max)>())
410 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 8, Sum)>())
411 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 8, Mean)>())
412 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 8, MaxPool)>())
413 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 8, Scan)>())
```

<a id="sym-285346"></a>

## ONNX_NAMESPACE::OpSet_Onnx_ver9::ForEachSchema

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/operator_sets.h, строка 452 · function

```
void ONNX_NAMESPACE::OpSet_Onnx_ver9::ForEachSchema(std::function<void (OpSchema &&)> fn)
```

AST · строки 452–484

```
453 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 9, BatchNormalization)>())
454 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 9, Compress)>())
455 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 9, ConstantOfShape)>())
456 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 9, EyeLike)>())
457 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 9, Greater)>())
458 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 9, Less)>())
459 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 9, Upsample)>())
460 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 9, MaxUnpool)>())
462 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 9, Constant)>())
463 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 9, MatMul)>())
464 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 9, OneHot)>())
465 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 9, PRelu)>())
466 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 9, Gemm)>())
467 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 9, Flatten)>())
468 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 9, Scatter)>())
469 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 9, Sinh)>())
470 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 9, Cosh)>())
471 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 9, Asinh)>())
472 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 9, Acosh)>())
473 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 9, Atanh)>())
474 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 9, Shrink)>())
475 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 9, IsNaN)>())
476 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 9, Sign)>())
477 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 9, Scan)>())
478 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 9, Erf)>())
479 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 9, Cast)>())
480 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 9, Where)>())
481 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 9, NonZero)>())
482 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 9, TfIdfVectorizer)>())
483 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 9, MeanVarianceNormalization)>())
```

<a id="sym-285347"></a>

## ONNX_NAMESPACE::OpSet_Onnx_ver10::ForEachSchema

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/operator_sets.h, строка 512 · function

```
void ONNX_NAMESPACE::OpSet_Onnx_ver10::ForEachSchema(std::function<void (OpSchema &&)> fn)
```

AST · строки 512–533

```
513 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 10, Upsample)>())
514 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 10, Resize)>())
515 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 10, StringNormalizer)>())
516 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 10, TopK)>())
517 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 10, MaxPool)>())
518 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 10, Mod)>())
519 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 10, AveragePool)>())
520 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 10, Slice)>())
521 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 10, ThresholdedRelu)>())
522 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 10, Dropout)>())
523 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 10, MatMulInteger)>())
524 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 10, QLinearMatMul)>())
525 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 10, ConvInteger)>())
526 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 10, QLinearConv)>())
527 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 10, QuantizeLinear)>())
528 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 10, DequantizeLinear)>())
529 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 10, IsInf)>())
530 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 10, NonMaxSuppression)>())
531 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 10, ReverseSequence)>())
532 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 10, RoiAlign)>())
```

<a id="sym-285348"></a>

## ONNX_NAMESPACE::OpSet_Onnx_ver11::ForEachSchema

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/operator_sets.h, строка 603 · function

```
void ONNX_NAMESPACE::OpSet_Onnx_ver11::ForEachSchema(std::function<void (OpSchema &&)> fn)
```

AST · строки 603–666

```
604 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 11, Loop)>())
605 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 11, BitShift)>())
606 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 11, Unique)>())
607 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 11, CumSum)>())
608 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 11, Round)>())
609 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 11, TopK)>())
610 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 11, DepthToSpace)>())
611 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 11, Equal)>())
612 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 11, Constant)>())
613 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 11, DynamicQuantizeLinear)>())
614 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 11, GatherElements)>())
615 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 11, ScatterElements)>())
616 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 11, Scatter)>())
617 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 11, Clip)>())
618 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 11, Resize)>())
619 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 11, Range)>())
620 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 11, Det)>())
621 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 11, ScatterND)>())
622 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 11, GatherND)>())
623 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 11, Gather)>())
624 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 11, OneHot)>())
625 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 11, Slice)>())
626 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 11, Squeeze)>())
627 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 11, Unsqueeze)>())
628 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 11, Flatten)>())
629 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 11, ArgMin)>())
630 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 11, ArgMax)>())
631 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 11, ReduceL1)>())
632 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 11, ReduceL2)>())
633 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 11, ReduceLogSum)>())
634 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 11, ReduceLogSumExp)>())
635 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 11, ReduceMax)>())
636 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 11, ReduceMean)>())
637 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 11, ReduceMin)>())
638 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 11, ReduceProd)>())
639 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 11, ReduceSum)>())
640 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 11, ReduceSumSquare)>())
641 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 11, Compress)>())
642 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 11, Concat)>())
643 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 11, Hardmax)>())
644 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 11, LogSoftmax)>())
645 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 11, Softmax)>())
646 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 11, Scan)>())
647 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 11, Split)>())
648 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 11, AveragePool)>())
649 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 11, MaxPool)>())
650 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 11, MaxUnpool)>())
651 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 11, LpPool)>())
652 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 11, Conv)>())
653 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 11, ConvTranspose)>())
654 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 11, SequenceEmpty)>())
655 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 11, SequenceConstruct)>())
656 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 11, SequenceInsert)>())
657 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 11, SequenceAt)>())
658 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 11, SequenceErase)>())
659 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 11, SequenceLength)>())
660 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 11, SplitToSequence)>())
661 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 11, ConcatFromSequence)>())
662 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 11, Pad)>())
663 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 11, Gemm)>())
664 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 11, If)>())
665 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 11, NonMaxSuppression)>())
```

<a id="sym-285349"></a>

## ONNX_NAMESPACE::OpSet_Onnx_ver12::ForEachSchema

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/operator_sets.h, строка 692 · function

```
void ONNX_NAMESPACE::OpSet_Onnx_ver12::ForEachSchema(std::function<void (OpSchema &&)> fn)
```

AST · строки 692–711

```
693 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 12, ArgMax)>())
694 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 12, ArgMin)>())
695 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 12, Clip)>())
696 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 12, Einsum)>())
697 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 12, MaxPool)>())
698 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 12, ReduceMax)>())
699 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 12, ReduceMin)>())
700 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 12, GatherND)>())
701 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 12, NegativeLogLikelihoodLoss)>())
702 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 12, Dropout)>())
703 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 12, Constant)>())
704 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 12, Celu)>())
705 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 12, Max)>())
706 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 12, Min)>())
707 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 12, LessOrEqual)>())
708 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 12, GreaterOrEqual)>())
709 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 12, SoftmaxCrossEntropyLoss)>())
710 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 12, Pow)>())
```

<a id="sym-285350"></a>

## ONNX_NAMESPACE::OpSet_Onnx_ver13::ForEachSchema

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/operator_sets.h, строка 797 · function

```
void ONNX_NAMESPACE::OpSet_Onnx_ver13::ForEachSchema(std::function<void (OpSchema &&)> fn)
```

AST · строки 797–877

```
798 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 13, Constant)>())
799 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 13, Greater)>())
800 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 13, Less)>())
801 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 13, Equal)>())
802 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 13, Add)>())
803 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 13, Sub)>())
804 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 13, Mul)>())
805 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 13, Div)>())
806 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 13, Softmax)>())
807 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 13, LogSoftmax)>())
808 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 13, Hardmax)>())
809 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 13, Mod)>())
810 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 13, Neg)>())
811 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 13, Abs)>())
812 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 13, Reciprocal)>())
813 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 13, Floor)>())
814 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 13, Ceil)>())
815 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 13, Sqrt)>())
816 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 13, Relu)>())
817 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 13, Exp)>())
818 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 13, Log)>())
819 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 13, Tanh)>())
820 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 13, Pow)>())
821 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 13, Sigmoid)>())
822 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 13, Max)>())
823 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 13, Min)>())
824 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 13, Sum)>())
825 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 13, Mean)>())
826 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 13, Clip)>())
827 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 13, Gemm)>())
828 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 13, MatMul)>())
829 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 13, Expand)>())
830 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 13, Sign)>())
831 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 13, Erf)>())
832 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 13, SoftmaxCrossEntropyLoss)>())
833 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 13, NegativeLogLikelihoodLoss)>())
834 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 13, Dropout)>())
835 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 13, Flatten)>())
836 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 13, LRN)>())
837 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 13, MeanVarianceNormalization)>())
838 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 13, ReduceMax)>())
839 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 13, ReduceMin)>())
840 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 13, ReduceSum)>())
841 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 13, ReduceSumSquare)>())
842 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 13, ReduceMean)>())
843 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 13, ReduceProd)>())
844 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 13, ReduceLogSum)>())
845 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 13, ReduceLogSumExp)>())
846 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 13, ReduceL1)>())
847 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 13, ReduceL2)>())
848 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 13, ArgMax)>())
849 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 13, ArgMin)>())
850 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 13, Cast)>())
851 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 13, Reshape)>())
852 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 13, Shape)>())
853 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 13, Size)>())
854 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 13, Concat)>())
855 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 13, Split)>())
856 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 13, Slice)>())
857 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 13, Transpose)>())
858 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 13, ScatterND)>())
859 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 13, ScatterElements)>())
860 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 13, Gather)>())
861 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 13, GatherElements)>())
862 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 13, Squeeze)>())
863 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 13, Unsqueeze)>())
864 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 13, SpaceToDepth)>())
865 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 13, DepthToSpace)>())
866 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 13, Tile)>())
867 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 13, Resize)>())
868 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 13, Identity)>())
869 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 13, IsNaN)>())
870 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 13, NonZero)>())
871 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 13, GatherND)>())
872 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 13, Pad)>())
873 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 13, QuantizeLinear)>())
874 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 13, DequantizeLinear)>())
875 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 13, Loop)>())
876 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 13, If)>())
```

<a id="sym-285351"></a>

## ONNX_NAMESPACE::OpSet_Onnx_ver14::ForEachSchema

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/operator_sets.h, строка 899 · function

```
void ONNX_NAMESPACE::OpSet_Onnx_ver14::ForEachSchema(std::function<void (OpSchema &&)> fn)
```

AST · строки 899–914

```
900 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 14, CumSum)>())
901 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 14, Relu)>())
902 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 14, Reshape)>())
903 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 14, GRU)>())
904 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 14, LSTM)>())
905 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 14, RNN)>())
906 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 14, Trilu)>())
907 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 14, BatchNormalization)>())
908 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 14, HardSwish)>())
909 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 14, Add)>())
910 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 14, Sub)>())
911 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 14, Mul)>())
912 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 14, Div)>())
913 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 14, Identity)>())
```

<a id="sym-285352"></a>

## ONNX_NAMESPACE::OpSet_Onnx_ver15::ForEachSchema

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/operator_sets.h, строка 930 · function

```
void ONNX_NAMESPACE::OpSet_Onnx_ver15::ForEachSchema(std::function<void (OpSchema &&)> fn)
```

AST · строки 930–939

```
931 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 15, BatchNormalization)>())
932 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 15, Bernoulli)>())
933 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 15, Pow)>())
934 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 15, Optional)>())
935 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 15, OptionalHasElement)>())
936 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 15, OptionalGetElement)>())
937 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 15, CastLike)>())
938 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 15, Shape)>())
```

<a id="sym-285353"></a>

## ONNX_NAMESPACE::OpSet_Onnx_ver16::ForEachSchema

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/operator_sets.h, строка 960 · function

```
void ONNX_NAMESPACE::OpSet_Onnx_ver16::ForEachSchema(std::function<void (OpSchema &&)> fn)
```

AST · строки 960–974

```
961 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 16, RoiAlign)>())
962 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 16, ScatterND)>())
963 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 16, ScatterElements)>())
964 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 16, If)>())
965 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 16, Loop)>())
966 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 16, Identity)>())
967 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 16, Where)>())
968 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 16, GridSample)>())
969 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 16, Scan)>())
970 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 16, LessOrEqual)>())
971 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 16, GreaterOrEqual)>())
972 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 16, LeakyRelu)>())
973 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 16, PRelu)>())
```

<a id="sym-285354"></a>

## ONNX_NAMESPACE::OpSet_Onnx_ver17::ForEachSchema

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/operator_sets.h, строка 990 · function

```
void ONNX_NAMESPACE::OpSet_Onnx_ver17::ForEachSchema(std::function<void (OpSchema &&)> fn)
```

AST · строки 990–999

```
991 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 17, LayerNormalization)>())
992 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 17, SequenceMap)>())
993 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 17, DFT)>())
994 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 17, HannWindow)>())
995 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 17, HammingWindow)>())
996 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 17, BlackmanWindow)>())
997 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 17, MelWeightMatrix)>())
998 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 17, STFT)>())
```

<a id="sym-285355"></a>

## ONNX_NAMESPACE::OpSet_Onnx_ver18::ForEachSchema

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/operator_sets.h, строка 1032 · function

```
void ONNX_NAMESPACE::OpSet_Onnx_ver18::ForEachSchema(std::function<void (OpSchema &&)> fn)
```

AST · строки 1032–1058

```
1033 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 18, Pad)>())
1034 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 18, CenterCropPad)>())
1035 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 18, Resize)>())
1036 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 18, Mish)>())
1037 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 18, OptionalGetElement)>())
1038 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 18, Split)>())
1039 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 18, OptionalHasElement)>())
1040 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 18, Col2Im)>())
1041 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 18, ScatterND)>())
1042 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 18, ScatterElements)>())
1043 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 18, ReduceSumSquare)>())
1044 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 18, ReduceLogSum)>())
1045 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 18, ReduceLogSumExp)>())
1046 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 18, ReduceL1)>())
1047 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 18, ReduceL2)>())
1048 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 18, ReduceMax)>())
1049 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 18, ReduceMin)>())
1050 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 18, ReduceMean)>())
1051 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 18, ReduceProd)>())
1052 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 18, BitwiseAnd)>())
1053 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 18, BitwiseOr)>())
1054 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 18, BitwiseXor)>())
1055 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 18, BitwiseNot)>())
1056 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 18, GroupNormalization)>())
1057 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(Onnx, 18, LpPool)>())
```

<a id="sym-285356"></a>

## ONNX_NAMESPACE::RegisterOnnxOperatorSetSchema

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/operator_sets.h, строка 1061 · function

```
void ONNX_NAMESPACE::RegisterOnnxOperatorSetSchema()
```

AST · строки 1061–1082

```
1062 Вызывает RegisterOpSetSchema<OpSet_Onnx_ver1>()
1063 Вызывает RegisterOpSetSchema<OpSet_Onnx_ver2>()
1064 Вызывает RegisterOpSetSchema<OpSet_Onnx_ver3>()
1065 Вызывает RegisterOpSetSchema<OpSet_Onnx_ver4>()
1066 Вызывает RegisterOpSetSchema<OpSet_Onnx_ver5>()
1067 Вызывает RegisterOpSetSchema<OpSet_Onnx_ver6>()
1068 Вызывает RegisterOpSetSchema<OpSet_Onnx_ver7>()
1069 Вызывает RegisterOpSetSchema<OpSet_Onnx_ver8>()
1070 Вызывает RegisterOpSetSchema<OpSet_Onnx_ver9>()
1071 Вызывает RegisterOpSetSchema<OpSet_Onnx_ver10>()
1072 Вызывает RegisterOpSetSchema<OpSet_Onnx_ver11>()
1073 Вызывает RegisterOpSetSchema<OpSet_Onnx_ver12>()
1074 Вызывает RegisterOpSetSchema<OpSet_Onnx_ver13>()
1075 Вызывает RegisterOpSetSchema<OpSet_Onnx_ver14>()
1076 Вызывает RegisterOpSetSchema<OpSet_Onnx_ver15>()
1077 Вызывает RegisterOpSetSchema<OpSet_Onnx_ver16>()
1078 Вызывает RegisterOpSetSchema<OpSet_Onnx_ver17>()
1079 Вызывает RegisterOpSetSchema<OpSet_Onnx_ver18>()
1081 Вызывает OpSchemaRegistry::Instance()->SetLoadedSchemaVersion(0)
```

<a id="sym-285357"></a>

## ONNX_NAMESPACE::RegisterOnnxOperatorSetSchema

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/operator_sets.h, строка 1084 · function

```
void ONNX_NAMESPACE::RegisterOnnxOperatorSetSchema(int target_version)
```

AST · строки 1084–1107

```
1087 Вызывает RegisterOpSetSchema<OpSet_Onnx_ver18>(target_version)
1088 Вызывает RegisterOpSetSchema<OpSet_Onnx_ver17>(target_version)
1089 Вызывает RegisterOpSetSchema<OpSet_Onnx_ver16>(target_version)
1090 Вызывает RegisterOpSetSchema<OpSet_Onnx_ver15>(target_version)
1091 Вызывает RegisterOpSetSchema<OpSet_Onnx_ver14>(target_version)
1092 Вызывает RegisterOpSetSchema<OpSet_Onnx_ver13>(target_version)
1093 Вызывает RegisterOpSetSchema<OpSet_Onnx_ver12>(target_version)
1094 Вызывает RegisterOpSetSchema<OpSet_Onnx_ver11>(target_version)
1095 Вызывает RegisterOpSetSchema<OpSet_Onnx_ver10>(target_version)
1096 Вызывает RegisterOpSetSchema<OpSet_Onnx_ver9>(target_version)
1097 Вызывает RegisterOpSetSchema<OpSet_Onnx_ver8>(target_version)
1098 Вызывает RegisterOpSetSchema<OpSet_Onnx_ver7>(target_version)
1099 Вызывает RegisterOpSetSchema<OpSet_Onnx_ver6>(target_version)
1100 Вызывает RegisterOpSetSchema<OpSet_Onnx_ver5>(target_version)
1101 Вызывает RegisterOpSetSchema<OpSet_Onnx_ver4>(target_version)
1102 Вызывает RegisterOpSetSchema<OpSet_Onnx_ver3>(target_version)
1103 Вызывает RegisterOpSetSchema<OpSet_Onnx_ver2>(target_version)
1104 Вызывает RegisterOpSetSchema<OpSet_Onnx_ver1>(target_version)
1106 Вызывает OpSchemaRegistry::Instance()->SetLoadedSchemaVersion(target_version)
```

<a id="sym-285358"></a>

## ONNX_NAMESPACE::OpSet_OnnxML_ver1::ForEachSchema

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/operator_sets_ml.h, строка 36 · function

```
void ONNX_NAMESPACE::OpSet_OnnxML_ver1::ForEachSchema(std::function<void (OpSchema &&)> fn)
```

AST · строки 36–55

```
37 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(OnnxML, 1, ArrayFeatureExtractor)>())
38 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(OnnxML, 1, Binarizer)>())
39 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(OnnxML, 1, CastMap)>())
40 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(OnnxML, 1, CategoryMapper)>())
41 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(OnnxML, 1, DictVectorizer)>())
42 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(OnnxML, 1, FeatureVectorizer)>())
43 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(OnnxML, 1, Imputer)>())
44 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(OnnxML, 1, LabelEncoder)>())
45 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(OnnxML, 1, LinearClassifier)>())
46 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(OnnxML, 1, LinearRegressor)>())
47 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(OnnxML, 1, Normalizer)>())
48 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(OnnxML, 1, OneHotEncoder)>())
49 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(OnnxML, 1, SVMClassifier)>())
50 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(OnnxML, 1, SVMRegressor)>())
51 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(OnnxML, 1, Scaler)>())
52 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(OnnxML, 1, TreeEnsembleClassifier)>())
53 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(OnnxML, 1, TreeEnsembleRegressor)>())
54 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(OnnxML, 1, ZipMap)>())
```

<a id="sym-285359"></a>

## ONNX_NAMESPACE::OpSet_OnnxML_ver2::ForEachSchema

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/operator_sets_ml.h, строка 62 · function

```
void ONNX_NAMESPACE::OpSet_OnnxML_ver2::ForEachSchema(std::function<void (OpSchema &&)> fn)
```

AST · строки 62–64

```
63 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(OnnxML, 2, LabelEncoder)>())
```

<a id="sym-285360"></a>

## ONNX_NAMESPACE::OpSet_OnnxML_ver3::ForEachSchema

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/operator_sets_ml.h, строка 72 · function

```
void ONNX_NAMESPACE::OpSet_OnnxML_ver3::ForEachSchema(std::function<void (OpSchema &&)> fn)
```

AST · строки 72–75

```
73 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(OnnxML, 3, TreeEnsembleClassifier)>())
74 Вызывает fn(GetOpSchema<ONNX_OPERATOR_SET_SCHEMA_CLASS_NAME(OnnxML, 3, TreeEnsembleRegressor)>())
```

<a id="sym-285361"></a>

## ONNX_NAMESPACE::RegisterOnnxMLOperatorSetSchema

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/operator_sets_ml.h, строка 78 · function

```
void ONNX_NAMESPACE::RegisterOnnxMLOperatorSetSchema()
```

AST · строки 78–82

```
79 Вызывает RegisterOpSetSchema<OpSet_OnnxML_ver1>()
80 Вызывает RegisterOpSetSchema<OpSet_OnnxML_ver2>()
81 Вызывает RegisterOpSetSchema<OpSet_OnnxML_ver3>()
```

<a id="sym-285362"></a>

## ONNX_NAMESPACE::OpSet_OnnxPreview_ver1::ForEachSchema

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/operator_sets_preview.h, строка 21 · function

```
void ONNX_NAMESPACE::OpSet_OnnxPreview_ver1::ForEachSchema(std::function<void (OpSchema &&)> fn)
```

AST · строки 21–26

```
22 Вызывает fn(GetOpSchema<ONNX_PREVIEW_OPERATOR_SET_SCHEMA_CLASS_NAME(1, Gradient)>())
23 Вызывает fn(GetOpSchema<ONNX_PREVIEW_OPERATOR_SET_SCHEMA_CLASS_NAME(1, Momentum)>())
24 Вызывает fn(GetOpSchema<ONNX_PREVIEW_OPERATOR_SET_SCHEMA_CLASS_NAME(1, Adagrad)>())
25 Вызывает fn(GetOpSchema<ONNX_PREVIEW_OPERATOR_SET_SCHEMA_CLASS_NAME(1, Adam)>())
```

<a id="sym-285363"></a>

## ONNX_NAMESPACE::RegisterOnnxPreviewOperatorSetSchema

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/operator_sets_preview.h, строка 30 · function

```
void ONNX_NAMESPACE::RegisterOnnxPreviewOperatorSetSchema()
```

AST · строки 30–35

```
34 Вызывает RegisterOpSetSchema<OpSet_OnnxPreview_ver1>()
```

<a id="sym-285364"></a>

## ONNX_NAMESPACE::OpSet_OnnxTraining_ver1::ForEachSchema

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/operator_sets_training.h, строка 16 · function

```
void ONNX_NAMESPACE::OpSet_OnnxTraining_ver1::ForEachSchema(std::function<void (OpSchema &&)>)
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-285365"></a>

## ONNX_NAMESPACE::RegisterOnnxTrainingOperatorSetSchema

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/operator_sets_training.h, строка 20 · function

```
void ONNX_NAMESPACE::RegisterOnnxTrainingOperatorSetSchema()
```

AST · строки 20–22

```
21 Вызывает RegisterOpSetSchema<OpSet_OnnxTraining_ver1>()
```

<a id="sym-285366"></a>

## ONNX_NAMESPACE::StringIntMap::Instance

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/parser.h, строка 47 · function

```
const std::unordered_map<std::string,int32_t> & ONNX_NAMESPACE::StringIntMap::Instance()
```

Границы Ctags · строки 47–50

```
48 Объявляет — static Map instance;
49 Возвращает instance.map_
```

<a id="sym-285367"></a>

## ONNX_NAMESPACE::StringIntMap::Lookup

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/parser.h, строка 52 · function

```
int32_t ONNX_NAMESPACE::StringIntMap::Lookup(const std::string & dtype)
```

AST · строки 52–57

```
53 Объявляет — auto it = Instance().find(dtype);
54 Если (it != Instance().end())
55   Возвращает it->second
56 Возвращает 0
```

<a id="sym-285368"></a>

## ONNX_NAMESPACE::StringIntMap::ToString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/parser.h, строка 59 · function

```
const std::string & ONNX_NAMESPACE::StringIntMap::ToString(int32_t dtype)
```

Границы Ctags · строки 59–66

```
60 Объявляет — static std::string undefined("undefined");
61 Перебор — for (const auto& pair : Instance())
62   Если (pair.second == dtype)
63     Возвращает pair.first
65 Возвращает undefined
```

<a id="sym-285369"></a>

## ONNX_NAMESPACE::PrimitiveTypeNameMap::PrimitiveTypeNameMap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/parser.h, строка 74 · function

```
ONNX_NAMESPACE::PrimitiveTypeNameMap::PrimitiveTypeNameMap()
```

AST · строки 74–91

```
74 Инициализирует — : StringIntMap()
75 Записывает в map_["float"] значение 1
76 Записывает в map_["uint8"] значение 2
77 Записывает в map_["int8"] значение 3
78 Записывает в map_["uint16"] значение 4
79 Записывает в map_["int16"] значение 5
80 Записывает в map_["int32"] значение 6
81 Записывает в map_["int64"] значение 7
82 Записывает в map_["string"] значение 8
83 Записывает в map_["bool"] значение 9
84 Записывает в map_["float16"] значение 10
85 Записывает в map_["double"] значение 11
86 Записывает в map_["uint32"] значение 12
87 Записывает в map_["uint64"] значение 13
88 Записывает в map_["complex64"] значение 14
89 Записывает в map_["complex128"] значение 15
90 Записывает в map_["bfloat16"] значение 16
```

<a id="sym-285370"></a>

## ONNX_NAMESPACE::PrimitiveTypeNameMap::IsTypeName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/parser.h, строка 93 · function

```
bool ONNX_NAMESPACE::PrimitiveTypeNameMap::IsTypeName(const std::string & dtype)
```

AST · строки 93–95

```
94 Возвращает Lookup(dtype) != 0
```

<a id="sym-285371"></a>

## ONNX_NAMESPACE::AttributeTypeNameMap::AttributeTypeNameMap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/parser.h, строка 100 · function

```
ONNX_NAMESPACE::AttributeTypeNameMap::AttributeTypeNameMap()
```

AST · строки 100–115

```
100 Инициализирует — : StringIntMap()
101 Записывает в map_["float"] значение 1
102 Записывает в map_["int"] значение 2
103 Записывает в map_["string"] значение 3
104 Записывает в map_["tensor"] значение 4
105 Записывает в map_["graph"] значение 5
106 Записывает в map_["sparse_tensor"] значение 11
107 Записывает в map_["type_proto"] значение 13
108 Записывает в map_["floats"] значение 6
109 Записывает в map_["ints"] значение 7
110 Записывает в map_["strings"] значение 8
111 Записывает в map_["tensors"] значение 9
112 Записывает в map_["graphs"] значение 10
113 Записывает в map_["sparse_tensors"] значение 12
114 Записывает в map_["type_protos"] значение 14
```

<a id="sym-285372"></a>

## ONNX_NAMESPACE::KeyWordMap::KeyWordMap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/parser.h, строка 136 · function

```
ONNX_NAMESPACE::KeyWordMap::KeyWordMap()
```

AST · строки 136–149

```
137 Записывает в map_["ir_version"] значение KeyWord::IR_VERSION
138 Записывает в map_["opset_import"] значение KeyWord::OPSET_IMPORT
139 Записывает в map_["producer_name"] значение KeyWord::PRODUCER_NAME
140 Записывает в map_["producer_version"] значение KeyWord::PRODUCER_VERSION
141 Записывает в map_["domain"] значение KeyWord::DOMAIN_KW
142 Записывает в map_["model_version"] значение KeyWord::MODEL_VERSION
143 Записывает в map_["doc_string"] значение KeyWord::DOC_STRING
144 Записывает в map_["metadata_props"] значение KeyWord::METADATA_PROPS
145 Записывает в map_["seq"] значение KeyWord::SEQ_TYPE
146 Записывает в map_["map"] значение KeyWord::MAP_TYPE
147 Записывает в map_["optional"] значение KeyWord::OPTIONAL_TYPE
148 Записывает в map_["sparse_tensor"] значение KeyWord::SPARSE_TENSOR_TYPE
```

<a id="sym-285373"></a>

## ONNX_NAMESPACE::KeyWordMap::Instance

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/parser.h, строка 151 · function

```
const std::unordered_map<std::string,KeyWord> & ONNX_NAMESPACE::KeyWordMap::Instance()
```

Границы Ctags · строки 151–154

```
152 Объявляет — static KeyWordMap instance;
153 Возвращает instance.map_
```

<a id="sym-285374"></a>

## ONNX_NAMESPACE::KeyWordMap::Lookup

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/parser.h, строка 156 · function

```
KeyWord ONNX_NAMESPACE::KeyWordMap::Lookup(const std::string & id)
```

AST · строки 156–161

```
157 Объявляет — auto it = Instance().find(id);
158 Если (it != Instance().end())
159   Возвращает it->second
160 Возвращает KeyWord::NONE
```

<a id="sym-285375"></a>

## ONNX_NAMESPACE::KeyWordMap::ToString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/parser.h, строка 163 · function

```
const std::string & ONNX_NAMESPACE::KeyWordMap::ToString(KeyWord kw)
```

Границы Ctags · строки 163–170

```
164 Объявляет — static std::string undefined("undefined");
165 Перебор — for (const auto& pair : Instance())
166   Если (pair.second == kw)
167     Возвращает pair.first
169 Возвращает undefined
```

<a id="sym-285376"></a>

## ONNX_NAMESPACE::ParserBase::ParserBase

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/parser.h, строка 178 · function

```
ONNX_NAMESPACE::ParserBase::ParserBase(const std::string & str)
```

AST · строки 178–179

```
179 Инициализирует — : start_(str.data()), next_(str.data()), end_(str.data() + str.length()), saved_pos_(next_)
179 Пустое тело функции.
```

<a id="sym-285377"></a>

## ONNX_NAMESPACE::ParserBase::ParserBase

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/parser.h, строка 181 · function

```
ONNX_NAMESPACE::ParserBase::ParserBase(const char * cstr)
```

AST · строки 181–181

```
181 Инициализирует — : start_(cstr), next_(cstr), end_(cstr + strlen(cstr)), saved_pos_(next_)
181 Пустое тело функции.
```

<a id="sym-285378"></a>

## ONNX_NAMESPACE::ParserBase::SavePos

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/parser.h, строка 183 · function

```
void ONNX_NAMESPACE::ParserBase::SavePos()
```

Выполняет присваивание saved_pos_ из next_. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 183–185

```
184 Записывает в saved_pos_ значение next_
```

<a id="sym-285379"></a>

## ONNX_NAMESPACE::ParserBase::RestorePos

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/parser.h, строка 187 · function

```
void ONNX_NAMESPACE::ParserBase::RestorePos()
```

Выполняет присваивание next_ из saved_pos_. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 187–189

```
188 Записывает в next_ значение saved_pos_
```

<a id="sym-285380"></a>

## ONNX_NAMESPACE::ParserBase::GetCurrentPos

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/parser.h, строка 191 · function

```
std::string ONNX_NAMESPACE::ParserBase::GetCurrentPos()
```

AST · строки 191–202

```
192 Объявляет — uint32_t line = 1, col = 1;
193 Цикл — for (const char* p = start_; p < next_; ++p)
194   Если (*p == '\n')
195     Операция — ++line
196     Записывает в col значение 1
197   Иначе
198     Операция — ++col
201 Возвращает ONNX_NAMESPACE::MakeString("(line: ", line, " column: ", col, ")")
```

<a id="sym-285381"></a>

## ONNX_NAMESPACE::ParserBase::GetErrorContext

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/parser.h, строка 206 · function

```
std::string ONNX_NAMESPACE::ParserBase::GetErrorContext()
```

AST · строки 206–218

```
208 Объявляет — const char* p = next_ < end_ ? next_ : next_ - 1;
209 Цикл с условием — while ((p > start_) && isspace(*p))
210   Операция — --p
211 Цикл с условием — while ((p > start_) && (*p != '\n'))
212   Операция — --p
214 Объявляет — const char* context_start = (p > start_) ? (p + 1) : start_;
215 Цикл — for (p = context_start; (p < end_) && (*p != '\n'); ++p)
216   Операция — ;
217 Возвращает std::string(context_start, p - context_start)
```

<a id="sym-285382"></a>

## ONNX_NAMESPACE::ParserBase::ParseError

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/parser.h, строка 221 · function

```
Status ONNX_NAMESPACE::ParserBase::ParseError(const Args &...args)
```

AST · строки 221–227

```
222 Возвращает Status( NONE, FAIL, ONNX_NAMESPACE::MakeString( "[ParseError at position ", GetCurrentPos(), "]\n", "Error context: ", GetErrorContext(), "\n", args...))
```

<a id="sym-285383"></a>

## ONNX_NAMESPACE::ParserBase::SkipWhiteSpace

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/parser.h, строка 229 · function

```
void ONNX_NAMESPACE::ParserBase::SkipWhiteSpace()
```

AST · строки 229–239

```
230 Тело цикла — do
231   Цикл с условием — while ((next_ < end_) && (isspace(*next_)))
232     Операция — ++next_
233   Если ((next_ >= end_) || ((*next_) != '#'))
234     Завершает вызов без значения
236   Цикл с условием — while ((next_ < end_) && ((*next_) != '\n'))
237     Операция — ++next_
230 Условие продолжения — (true)
```

<a id="sym-285384"></a>

## ONNX_NAMESPACE::ParserBase::NextChar

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/parser.h, строка 241 · function

```
int ONNX_NAMESPACE::ParserBase::NextChar(bool skipspace=true)
```

AST · строки 241–245

```
242 Если (skipspace)
243   Вызывает SkipWhiteSpace()
244 Возвращает (next_ < end_) ? *next_ : 0
```

<a id="sym-285385"></a>

## ONNX_NAMESPACE::ParserBase::Matches

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/parser.h, строка 247 · function

```
bool ONNX_NAMESPACE::ParserBase::Matches(char ch,bool skipspace=true)
```

AST · строки 247–255

```
248 Если (skipspace)
249   Вызывает SkipWhiteSpace()
250 Если ((next_ < end_) && (*next_ == ch))
251   Операция — ++next_
252   Возвращает true
254 Возвращает false
```

<a id="sym-285386"></a>

## ONNX_NAMESPACE::ParserBase::Match

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/parser.h, строка 257 · function

```
Status ONNX_NAMESPACE::ParserBase::Match(char ch,bool skipspace=true)
```

AST · строки 257–261

```
258 Если (!Matches(ch, skipspace))
259   Возвращает ParseError("Expected character ", ch, " not found.")
260 Возвращает Status::OK()
```

<a id="sym-285387"></a>

## ONNX_NAMESPACE::ParserBase::EndOfInput

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/parser.h, строка 263 · function

```
bool ONNX_NAMESPACE::ParserBase::EndOfInput()
```

AST · строки 263–266

```
264 Вызывает SkipWhiteSpace()
265 Возвращает (next_ >= end_)
```

<a id="sym-285388"></a>

## ONNX_NAMESPACE::ParserBase::Parse

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/parser.h, строка 275 · prototype

```
Status ONNX_NAMESPACE::ParserBase::Parse(Literal & result)
```

Реализация для этой записи пока не установлена.

<a id="sym-285389"></a>

## ONNX_NAMESPACE::ParserBase::Parse

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/parser.h, строка 277 · function

```
Status ONNX_NAMESPACE::ParserBase::Parse(int64_t & val)
```

AST · строки 277–285

```
278 Объявляет — Literal literal;
279 Вызывает CHECK_PARSER_STATUS(Parse(literal))
280 Если (literal.type != LiteralType::INT_LITERAL)
281   Возвращает ParseError("Integer value expected, but not found.")
282 Объявляет — std::string s = literal.value;
283 Записывает в val значение std::stoll(s)
284 Возвращает Status::OK()
```

<a id="sym-285390"></a>

## ONNX_NAMESPACE::ParserBase::Parse

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/parser.h, строка 287 · function

```
Status ONNX_NAMESPACE::ParserBase::Parse(uint64_t & val)
```

AST · строки 287–295

```
288 Объявляет — Literal literal;
289 Вызывает CHECK_PARSER_STATUS(Parse(literal))
290 Если (literal.type != LiteralType::INT_LITERAL)
291   Возвращает ParseError("Integer value expected, but not found.")
292 Объявляет — std::string s = literal.value;
293 Записывает в val значение std::stoull(s)
294 Возвращает Status::OK()
```

<a id="sym-285391"></a>

## ONNX_NAMESPACE::ParserBase::Parse

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/parser.h, строка 297 · function

```
Status ONNX_NAMESPACE::ParserBase::Parse(float & val)
```

AST · строки 297–309

```
298 Объявляет — Literal literal;
299 Вызывает CHECK_PARSER_STATUS(Parse(literal))
300 Выбор ветви — switch (literal.type)
301   Ветка LiteralType::INT_LITERAL
302   Ветка LiteralType::FLOAT_LITERAL
303     Записывает в val значение std::stof(literal.value)
304     Выходит из ближайшего цикла или switch — break;
305   Ветка default
306     Возвращает ParseError("Unexpected literal type.")
308 Возвращает Status::OK()
```

<a id="sym-285392"></a>

## ONNX_NAMESPACE::ParserBase::Parse

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/parser.h, строка 311 · function

```
Status ONNX_NAMESPACE::ParserBase::Parse(double & val)
```

AST · строки 311–323

```
312 Объявляет — Literal literal;
313 Вызывает CHECK_PARSER_STATUS(Parse(literal))
314 Выбор ветви — switch (literal.type)
315   Ветка LiteralType::INT_LITERAL
316   Ветка LiteralType::FLOAT_LITERAL
317     Записывает в val значение std::stod(literal.value)
318     Выходит из ближайшего цикла или switch — break;
319   Ветка default
320     Возвращает ParseError("Unexpected literal type.")
322 Возвращает Status::OK()
```

<a id="sym-285393"></a>

## ONNX_NAMESPACE::ParserBase::Parse

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/parser.h, строка 326 · function

```
Status ONNX_NAMESPACE::ParserBase::Parse(std::string & val)
```

AST · строки 326–333

```
327 Объявляет — Literal literal;
328 Вызывает CHECK_PARSER_STATUS(Parse(literal))
329 Если (literal.type != LiteralType::STRING_LITERAL)
330   Возвращает ParseError("String value expected, but not found.")
331 Записывает в val значение literal.value
332 Возвращает Status::OK()
```

<a id="sym-285394"></a>

## ONNX_NAMESPACE::ParserBase::ParseOptionalIdentifier

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/parser.h, строка 337 · function

```
Status ONNX_NAMESPACE::ParserBase::ParseOptionalIdentifier(std::string & id)
```

AST · строки 337–347

```
338 Вызывает SkipWhiteSpace()
339 Объявляет — auto from = next_;
340 Если ((next_ < end_) && (isalpha(*next_) || (*next_ == '_')))
341   Операция — ++next_
342   Цикл с условием — while ((next_ < end_) && (isalnum(*next_) || (*next_ == '_')))
343     Операция — ++next_
345 Записывает в id значение std::string(from, next_ - from)
346 Возвращает Status::OK()
```

<a id="sym-285395"></a>

## ONNX_NAMESPACE::ParserBase::ParseIdentifier

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/parser.h, строка 349 · function

```
Status ONNX_NAMESPACE::ParserBase::ParseIdentifier(std::string & id)
```

AST · строки 349–354

```
350 Вызывает ParseOptionalIdentifier(id)
351 Если (id.empty())
352   Возвращает ParseError("Identifier expected but not found.")
353 Возвращает Status::OK()
```

<a id="sym-285396"></a>

## ONNX_NAMESPACE::ParserBase::PeekIdentifier

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/parser.h, строка 356 · function

```
Status ONNX_NAMESPACE::ParserBase::PeekIdentifier(std::string & id)
```

AST · строки 356–361

```
357 Вызывает SavePos()
358 Вызывает ParseOptionalIdentifier(id)
359 Вызывает RestorePos()
360 Возвращает Status::OK()
```

<a id="sym-285397"></a>

## ONNX_NAMESPACE::ParserBase::Parse

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/parser.h, строка 363 · function

```
Status ONNX_NAMESPACE::ParserBase::Parse(KeyWordMap::KeyWord & keyword)
```

AST · строки 363–368

```
364 Объявляет — std::string id;
365 Вызывает CHECK_PARSER_STATUS(ParseIdentifier(id))
366 Записывает в keyword значение KeyWordMap::Lookup(id)
367 Возвращает Status::OK()
```

<a id="sym-285398"></a>

## ONNX_NAMESPACE::OnnxParser::OnnxParser

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/parser.h, строка 379 · function

```
ONNX_NAMESPACE::OnnxParser::OnnxParser(const char * cstr)
```

AST · строки 379–379

```
379 Инициализирует — : ParserBase(cstr)
379 Пустое тело функции.
```

<a id="sym-285399"></a>

## ONNX_NAMESPACE::OnnxParser::Parse

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/parser.h, строка 381 · prototype

```
Status ONNX_NAMESPACE::OnnxParser::Parse(TensorShapeProto & shape)
```

Реализация для этой записи пока не установлена.

<a id="sym-285400"></a>

## ONNX_NAMESPACE::OnnxParser::Parse

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/parser.h, строка 383 · prototype

```
Status ONNX_NAMESPACE::OnnxParser::Parse(TypeProto & typeProto)
```

Реализация для этой записи пока не установлена.

<a id="sym-285401"></a>

## ONNX_NAMESPACE::OnnxParser::Parse

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/parser.h, строка 385 · prototype

```
Status ONNX_NAMESPACE::OnnxParser::Parse(TensorProto & tensorProto)
```

Реализация для этой записи пока не установлена.

<a id="sym-285402"></a>

## ONNX_NAMESPACE::OnnxParser::Parse

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/parser.h, строка 387 · prototype

```
Status ONNX_NAMESPACE::OnnxParser::Parse(AttributeProto & attr)
```

Реализация для этой записи пока не установлена.

<a id="sym-285403"></a>

## ONNX_NAMESPACE::OnnxParser::Parse

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/parser.h, строка 389 · prototype

```
Status ONNX_NAMESPACE::OnnxParser::Parse(AttrList & attrlist)
```

Реализация для этой записи пока не установлена.

<a id="sym-285404"></a>

## ONNX_NAMESPACE::OnnxParser::Parse

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/parser.h, строка 391 · prototype

```
Status ONNX_NAMESPACE::OnnxParser::Parse(NodeProto & node)
```

Реализация для этой записи пока не установлена.

<a id="sym-285405"></a>

## ONNX_NAMESPACE::OnnxParser::Parse

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/parser.h, строка 393 · prototype

```
Status ONNX_NAMESPACE::OnnxParser::Parse(NodeList & nodelist)
```

Реализация для этой записи пока не установлена.

<a id="sym-285406"></a>

## ONNX_NAMESPACE::OnnxParser::Parse

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/parser.h, строка 395 · prototype

```
Status ONNX_NAMESPACE::OnnxParser::Parse(GraphProto & graph)
```

Реализация для этой записи пока не установлена.

<a id="sym-285407"></a>

## ONNX_NAMESPACE::OnnxParser::Parse

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/parser.h, строка 397 · prototype

```
Status ONNX_NAMESPACE::OnnxParser::Parse(FunctionProto & fn)
```

Реализация для этой записи пока не установлена.

<a id="sym-285408"></a>

## ONNX_NAMESPACE::OnnxParser::Parse

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/parser.h, строка 399 · prototype

```
Status ONNX_NAMESPACE::OnnxParser::Parse(ModelProto & model)
```

Реализация для этой записи пока не установлена.

<a id="sym-285409"></a>

## ONNX_NAMESPACE::OnnxParser::Parse

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/parser.h, строка 402 · function

```
Status ONNX_NAMESPACE::OnnxParser::Parse(T & parsedData,const char * input)
```

AST · строки 402–405

```
403 Объявляет — OnnxParser parser(input);
404 Возвращает parser.Parse(parsedData)
```

<a id="sym-285410"></a>

## ONNX_NAMESPACE::OnnxParser::Parse

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/parser.h, строка 408 · prototype

```
Status ONNX_NAMESPACE::OnnxParser::Parse(std::string name,GraphProto & graph)
```

Реализация для этой записи пока не установлена.

<a id="sym-285411"></a>

## ONNX_NAMESPACE::OnnxParser::Parse

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/parser.h, строка 410 · prototype

```
Status ONNX_NAMESPACE::OnnxParser::Parse(IdList & idlist)
```

Реализация для этой записи пока не установлена.

<a id="sym-285412"></a>

## ONNX_NAMESPACE::OnnxParser::Parse

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/parser.h, строка 412 · prototype

```
Status ONNX_NAMESPACE::OnnxParser::Parse(char open,IdList & idlist,char close)
```

Реализация для этой записи пока не установлена.

<a id="sym-285413"></a>

## ONNX_NAMESPACE::OnnxParser::ParseSingleAttributeValue

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/parser.h, строка 414 · prototype

```
Status ONNX_NAMESPACE::OnnxParser::ParseSingleAttributeValue(AttributeProto & attr)
```

Реализация для этой записи пока не установлена.

<a id="sym-285414"></a>

## ONNX_NAMESPACE::OnnxParser::Parse

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/parser.h, строка 416 · prototype

```
Status ONNX_NAMESPACE::OnnxParser::Parse(ValueInfoProto & valueinfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-285415"></a>

## ONNX_NAMESPACE::OnnxParser::Parse

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/parser.h, строка 418 · prototype

```
Status ONNX_NAMESPACE::OnnxParser::Parse(ValueInfoList & vilist)
```

Реализация для этой записи пока не установлена.

<a id="sym-285416"></a>

## ONNX_NAMESPACE::OnnxParser::ParseInput

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/parser.h, строка 420 · prototype

```
Status ONNX_NAMESPACE::OnnxParser::ParseInput(ValueInfoList & vilist,TensorList & initializers)
```

Реализация для этой записи пока не установлена.

<a id="sym-285417"></a>

## ONNX_NAMESPACE::OnnxParser::ParseValueInfo

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/parser.h, строка 422 · prototype

```
Status ONNX_NAMESPACE::OnnxParser::ParseValueInfo(ValueInfoList & vilist,TensorList & initializers)
```

Реализация для этой записи пока не установлена.

<a id="sym-285418"></a>

## ONNX_NAMESPACE::OnnxParser::Parse

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/parser.h, строка 424 · prototype

```
Status ONNX_NAMESPACE::OnnxParser::Parse(TensorProto & tensorProto,const TypeProto & tensorTypeProto)
```

Реализация для этой записи пока не установлена.

<a id="sym-285419"></a>

## ONNX_NAMESPACE::OnnxParser::Parse

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/parser.h, строка 426 · prototype

```
Status ONNX_NAMESPACE::OnnxParser::Parse(OpsetIdList & opsets)
```

Реализация для этой записи пока не установлена.

<a id="sym-285420"></a>

## ONNX_NAMESPACE::OnnxParser::NextIsType

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/parser.h, строка 428 · prototype

```
bool ONNX_NAMESPACE::OnnxParser::NextIsType()
```

Реализация для этой записи пока не установлена.

<a id="sym-285421"></a>

## ONNX_NAMESPACE::operator <<

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/printer.h, строка 15 · prototype

```
std::ostream & ONNX_NAMESPACE::operator <<(std::ostream & os,const TensorShapeProto_Dimension & dim)
```

Реализация для этой записи пока не установлена.

<a id="sym-285422"></a>

## ONNX_NAMESPACE::operator <<

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/printer.h, строка 17 · prototype

```
std::ostream & ONNX_NAMESPACE::operator <<(std::ostream & os,const TensorShapeProto & shape)
```

Реализация для этой записи пока не установлена.

<a id="sym-285423"></a>

## ONNX_NAMESPACE::operator <<

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/printer.h, строка 19 · prototype

```
std::ostream & ONNX_NAMESPACE::operator <<(std::ostream & os,const TypeProto_Tensor & tensortype)
```

Реализация для этой записи пока не установлена.

<a id="sym-285424"></a>

## ONNX_NAMESPACE::operator <<

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/printer.h, строка 21 · prototype

```
std::ostream & ONNX_NAMESPACE::operator <<(std::ostream & os,const TypeProto & type)
```

Реализация для этой записи пока не установлена.

<a id="sym-285425"></a>

## ONNX_NAMESPACE::operator <<

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/printer.h, строка 23 · prototype

```
std::ostream & ONNX_NAMESPACE::operator <<(std::ostream & os,const TensorProto & tensor)
```

Реализация для этой записи пока не установлена.

<a id="sym-285426"></a>

## ONNX_NAMESPACE::operator <<

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/printer.h, строка 25 · prototype

```
std::ostream & ONNX_NAMESPACE::operator <<(std::ostream & os,const ValueInfoProto & value_info)
```

Реализация для этой записи пока не установлена.

<a id="sym-285427"></a>

## ONNX_NAMESPACE::operator <<

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/printer.h, строка 27 · prototype

```
std::ostream & ONNX_NAMESPACE::operator <<(std::ostream & os,const ValueInfoList & vilist)
```

Реализация для этой записи пока не установлена.

<a id="sym-285428"></a>

## ONNX_NAMESPACE::operator <<

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/printer.h, строка 29 · prototype

```
std::ostream & ONNX_NAMESPACE::operator <<(std::ostream & os,const AttributeProto & attr)
```

Реализация для этой записи пока не установлена.

<a id="sym-285429"></a>

## ONNX_NAMESPACE::operator <<

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/printer.h, строка 31 · prototype

```
std::ostream & ONNX_NAMESPACE::operator <<(std::ostream & os,const AttrList & attrlist)
```

Реализация для этой записи пока не установлена.

<a id="sym-285430"></a>

## ONNX_NAMESPACE::operator <<

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/printer.h, строка 33 · prototype

```
std::ostream & ONNX_NAMESPACE::operator <<(std::ostream & os,const NodeProto & node)
```

Реализация для этой записи пока не установлена.

<a id="sym-285431"></a>

## ONNX_NAMESPACE::operator <<

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/printer.h, строка 35 · prototype

```
std::ostream & ONNX_NAMESPACE::operator <<(std::ostream & os,const NodeList & nodelist)
```

Реализация для этой записи пока не установлена.

<a id="sym-285432"></a>

## ONNX_NAMESPACE::operator <<

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/printer.h, строка 37 · prototype

```
std::ostream & ONNX_NAMESPACE::operator <<(std::ostream & os,const GraphProto & graph)
```

Реализация для этой записи пока не установлена.

<a id="sym-285433"></a>

## ONNX_NAMESPACE::operator <<

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/printer.h, строка 39 · prototype

```
std::ostream & ONNX_NAMESPACE::operator <<(std::ostream & os,const FunctionProto & fn)
```

Реализация для этой записи пока не установлена.

<a id="sym-285434"></a>

## ONNX_NAMESPACE::operator <<

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/printer.h, строка 41 · prototype

```
std::ostream & ONNX_NAMESPACE::operator <<(std::ostream & os,const ModelProto & model)
```

Реализация для этой записи пока не установлена.

<a id="sym-285435"></a>

## ONNX_NAMESPACE::ProtoToString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/printer.h, строка 44 · function

```
std::string ONNX_NAMESPACE::ProtoToString(const ProtoType & proto)
```

AST · строки 44–48

```
45 Объявляет — std::stringstream ss;
46 Операция — ss << proto
47 Возвращает ss.str()
```

<a id="sym-285436"></a>

## ONNX_NAMESPACE::ReduceDocGenerator_opset13_18

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/reduction/utils.h, строка 13 · prototype

```
std::function<void (OpSchema &)> ONNX_NAMESPACE::ReduceDocGenerator_opset13_18(const char * name,bool supports_8bit_datatypes=false,bool axes_input=false,const char * func_body=nullptr,ContextDependentFunctionBodyBuilder function_builder=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-285437"></a>

## ONNX_NAMESPACE::FunctionBodyBuildContext::getAttribute

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 29 · prototype

```
const AttributeProto * ONNX_NAMESPACE::FunctionBodyBuildContext::getAttribute(const std::string & name) const
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-285438"></a>

## ONNX_NAMESPACE::FunctionBodyBuildContext::hasInput

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 30 · prototype

```
bool ONNX_NAMESPACE::FunctionBodyBuildContext::hasInput(int inputIndex) const
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-285439"></a>

## ONNX_NAMESPACE::FunctionBodyBuildContext::hasOutput

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 31 · prototype

```
bool ONNX_NAMESPACE::FunctionBodyBuildContext::hasOutput(int inputIndex) const
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-285440"></a>

## ONNX_NAMESPACE::FunctionBodyBuildContext::getInputType

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 34 · prototype

```
const TypeProto * ONNX_NAMESPACE::FunctionBodyBuildContext::getInputType(int inputIndex) const
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-285441"></a>

## ONNX_NAMESPACE::FunctionBodyBuildContext::~FunctionBodyBuildContext

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 35 · function

```
ONNX_NAMESPACE::FunctionBodyBuildContext::~FunctionBodyBuildContext()
```

AST · строки 35–35

```
35 Пустое тело функции.
```

<a id="sym-285442"></a>

## ONNX_NAMESPACE::FunctionBodyBuildContextImpl::FunctionBodyBuildContextImpl

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 44 · function

```
ONNX_NAMESPACE::FunctionBodyBuildContextImpl::FunctionBodyBuildContextImpl(const NodeProto & node_proto,const std::vector<TypeProto> & input_types={})
```

AST · строки 44–49

```
45 Инициализирует — : node_proto_(node_proto), input_types_(input_types)
46 Перебор — for (auto& attr : node_proto.attribute())
47   Записывает в attributesByName_[attr.name()] значение &attr
```

<a id="sym-285443"></a>

## ONNX_NAMESPACE::FunctionBodyBuildContextImpl::getAttribute

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 51 · function

```
const AttributeProto * ONNX_NAMESPACE::FunctionBodyBuildContextImpl::getAttribute(const std::string & name) const
```

AST · строки 51–58

```
52 Объявляет — auto iter = attributesByName_.find(name);
53 Если (iter == attributesByName_.end())
54   Возвращает nullptr
55 Иначе
56   Возвращает iter->second
```

<a id="sym-285444"></a>

## ONNX_NAMESPACE::FunctionBodyBuildContextImpl::hasInput

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 60 · function

```
bool ONNX_NAMESPACE::FunctionBodyBuildContextImpl::hasInput(int inputIndex) const
```

AST · строки 60–64

```
61 Если (inputIndex >= node_proto_.input_size())
62   Возвращает false
63 Возвращает node_proto_.input(inputIndex) != ""
```

<a id="sym-285445"></a>

## ONNX_NAMESPACE::FunctionBodyBuildContextImpl::hasOutput

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 66 · function

```
bool ONNX_NAMESPACE::FunctionBodyBuildContextImpl::hasOutput(int inputIndex) const
```

AST · строки 66–70

```
67 Если (inputIndex >= node_proto_.output_size())
68   Возвращает false
69 Возвращает node_proto_.output(inputIndex) != ""
```

<a id="sym-285446"></a>

## ONNX_NAMESPACE::FunctionBodyBuildContextImpl::getInputType

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 72 · function

```
const TypeProto * ONNX_NAMESPACE::FunctionBodyBuildContextImpl::getInputType(int inputIndex) const
```

AST · строки 72–82

```
73 Если (inputIndex < 0)
74   Возвращает nullptr
75 Объявляет — size_t j = static_cast<size_t>(inputIndex);
76 Если (j >= input_types_.size())
77   Возвращает nullptr
79 Если (input_types_[j].value_case() == TypeProto::ValueCase::VALUE_NOT_SET)
80   Возвращает nullptr
81 Возвращает &input_types_[j]
```

<a id="sym-285447"></a>

## ONNX_NAMESPACE::SchemaError::SchemaError

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 100 · function

```
ONNX_NAMESPACE::SchemaError::SchemaError(const std::string & message)
```

AST · строки 100–100

```
100 Инициализирует — : std::runtime_error(message)
100 Пустое тело функции.
```

<a id="sym-285448"></a>

## ONNX_NAMESPACE::SchemaError::what

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 102 · function

```
const char * ONNX_NAMESPACE::SchemaError::what() const
```

AST · строки 102–107

```
103 Если (!expanded_message_.empty())
104   Возвращает expanded_message_.c_str()
106 Возвращает std::runtime_error::what()
```

<a id="sym-285449"></a>

## ONNX_NAMESPACE::SchemaError::AppendContext

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 109 · function

```
void ONNX_NAMESPACE::SchemaError::AppendContext(const std::string & context)
```

AST · строки 109–111

```
110 Записывает в expanded_message_ значение ONNX_NAMESPACE::MakeString(std::runtime_error::what(), "\n\n==> Context: ", context)
```

<a id="sym-285450"></a>

## ONNX_NAMESPACE::OpSchema::FormalParameter::FormalParameter

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 181 · prototype

```
ONNX_NAMESPACE::OpSchema::FormalParameter::FormalParameter()
```

Явное объявление · строки 181–181

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-285451"></a>

## ONNX_NAMESPACE::OpSchema::FormalParameter::FormalParameter

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 183 · function

```
ONNX_NAMESPACE::OpSchema::FormalParameter::FormalParameter(std::string name,DataTypeSet allowed_type_set,std::string type_str,const std::string & description,FormalParameterOption param_option=Single,bool is_homogeneous=true,int min_arity=1,DifferentiationCategory differentiation_category=Unknown)
```

AST · строки 183–205

```
192 Инициализирует — : name_(std::move(name)), type_set_(std::move(allowed_type_set)), type_str_(std::move(type_str)), #ifndef __ONNX_NO_DOC_STRINGS description_(description), #endif param_option_(param_option), is_homogeneous_(is_homogeneous), min_arity_(min_arity), differentiation_category_(differentiation_category)
202 Ветка препроцессора — #ifdef __ONNX_NO_DOC_STRINGS
203   Вызывает ONNX_UNUSED_PARAMETER(description)
```

<a id="sym-285452"></a>

## ONNX_NAMESPACE::OpSchema::FormalParameter::FormalParameter

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 207 · function

```
ONNX_NAMESPACE::OpSchema::FormalParameter::FormalParameter(std::string name,const std::string & description,std::string type_str,FormalParameterOption param_option=Single,bool is_homogeneous=true,int min_arity=1,DifferentiationCategory differentiation_category=Unknown)
```

AST · строки 207–227

```
215 Инициализирует — : name_(std::move(name)), type_str_(std::move(type_str)), #ifndef __ONNX_NO_DOC_STRINGS description_(description), #endif param_option_(param_option), is_homogeneous_(is_homogeneous), min_arity_(min_arity), differentiation_category_(differentiation_category)
224 Ветка препроцессора — #ifdef __ONNX_NO_DOC_STRINGS
225   Вызывает ONNX_UNUSED_PARAMETER(description)
```

<a id="sym-285453"></a>

## ONNX_NAMESPACE::OpSchema::FormalParameter::GetName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 230 · prototype

```
const std::string & ONNX_NAMESPACE::OpSchema::FormalParameter::GetName() const
```

Комментарий исходника

```
Get formal parameter name.
```

<a id="sym-285454"></a>

## ONNX_NAMESPACE::OpSchema::FormalParameter::GetTypes

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 233 · prototype

```
const DataTypeSet & ONNX_NAMESPACE::OpSchema::FormalParameter::GetTypes() const
```

Комментарий исходника

```
Get allowed data types.
```

<a id="sym-285455"></a>

## ONNX_NAMESPACE::OpSchema::FormalParameter::GetTypeStr

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 236 · prototype

```
const std::string & ONNX_NAMESPACE::OpSchema::FormalParameter::GetTypeStr() const
```

Комментарий исходника

```
Get formal parameter type string.
```

<a id="sym-285456"></a>

## ONNX_NAMESPACE::OpSchema::FormalParameter::GetDescription

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 239 · prototype

```
const std::string & ONNX_NAMESPACE::OpSchema::FormalParameter::GetDescription() const
```

Комментарий исходника

```
Get formal parameter description.
```

<a id="sym-285457"></a>

## ONNX_NAMESPACE::OpSchema::FormalParameter::GetOption

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 242 · prototype

```
FormalParameterOption ONNX_NAMESPACE::OpSchema::FormalParameter::GetOption() const
```

Комментарий исходника

```
Get the parameter option, it could be Single, Optional or Variadic.
```

<a id="sym-285458"></a>

## ONNX_NAMESPACE::OpSchema::FormalParameter::GetIsHomogeneous

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 245 · prototype

```
bool ONNX_NAMESPACE::OpSchema::FormalParameter::GetIsHomogeneous() const
```

Комментарий исходника

```
Get whether a variadic parameter requires all to be of same type
```

<a id="sym-285459"></a>

## ONNX_NAMESPACE::OpSchema::FormalParameter::GetMinArity

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 248 · prototype

```
int ONNX_NAMESPACE::OpSchema::FormalParameter::GetMinArity() const
```

Комментарий исходника

```
Get minimum arity. Applicable only in the Variadic case.
```

<a id="sym-285460"></a>

## ONNX_NAMESPACE::OpSchema::FormalParameter::GetDifferentiationCategory

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 251 · prototype

```
DifferentiationCategory ONNX_NAMESPACE::OpSchema::FormalParameter::GetDifferentiationCategory() const
```

Комментарий исходника

```
Get the differentiation property of this formal parameter.
```

<a id="sym-285461"></a>

## ONNX_NAMESPACE::OpSchema::FormalParameter::MutableTypes

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 256 · prototype

```
DataTypeSet & ONNX_NAMESPACE::OpSchema::FormalParameter::MutableTypes()
```

Реализация для этой записи пока не установлена.

<a id="sym-285462"></a>

## ONNX_NAMESPACE::OpSchema::OpSchema

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 295 · function

```
ONNX_NAMESPACE::OpSchema::OpSchema()
```

AST · строки 295–295

```
295 Инициализирует — : OpSchema("unknown", "unknown", 0)
295 Пустое тело функции.
```

<a id="sym-285463"></a>

## ONNX_NAMESPACE::OpSchema::OpSchema

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 296 · function

```
ONNX_NAMESPACE::OpSchema::OpSchema(std::string name,std::string file,int line)
```

AST · строки 296–297

```
297 Инициализирует — : name_(std::move(name)), file_(std::move(file)), line_(line), support_(SupportType::COMMON)
297 Пустое тело функции.
```

<a id="sym-285464"></a>

## ONNX_NAMESPACE::OpSchema::file

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 302 · function

```
const std::string & ONNX_NAMESPACE::OpSchema::file() const
```

Границы Ctags · строки 302–304

```
303 Возвращает file_
```

<a id="sym-285465"></a>

## ONNX_NAMESPACE::OpSchema::line

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 309 · function

```
int ONNX_NAMESPACE::OpSchema::line() const
```

AST · строки 309–311

```
310 Возвращает line_
```

<a id="sym-285466"></a>

## ONNX_NAMESPACE::OpSchema::support_level

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 316 · function

```
SupportType ONNX_NAMESPACE::OpSchema::support_level() const
```

AST · строки 316–318

```
317 Возвращает support_
```

<a id="sym-285467"></a>

## ONNX_NAMESPACE::OpSchema::doc

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 323 · function

```
const char * ONNX_NAMESPACE::OpSchema::doc() const
```

AST · строки 323–325

```
324 Возвращает doc_.empty() ? nullptr : doc_.c_str()
```

<a id="sym-285468"></a>

## ONNX_NAMESPACE::OpSchema::CheckInputOutputType

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 328 · prototype

```
void ONNX_NAMESPACE::OpSchema::CheckInputOutputType(struct InferenceContext &) const
```

Комментарий исходника

```
Check if input and output types fall into valid set and match each other
```

<a id="sym-285469"></a>

## ONNX_NAMESPACE::OpSchema::Verify

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 334 · prototype

```
void ONNX_NAMESPACE::OpSchema::Verify(const NodeProto & node) const
```

Комментарий исходника

```
@brief Verifies if a NodeProto matches the pattern specified in
the schema.
```

<a id="sym-285470"></a>

## ONNX_NAMESPACE::OpSchema::SinceVersion

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 352 · prototype

```
OpSchema & ONNX_NAMESPACE::OpSchema::SinceVersion(OperatorSetVersion n)
```

Комментарий исходника

```
The earliest operator set version which this operator was
present in.  If an operator has had no BC-breaking changes,
this is simply the first operator set the operator was a member
of; if it has had BC-breaking changes, then for the semantics
/as described/ in the OpSchema entry, this version describes
the operator set which introduced the BC-breaking change.

For example, suppose op Foo was added in v3, and had a BC-breaking
change in v6.  Then there will be an op schema entry for Foo with
SinceVersion(3), and another, updated op schema entry for Foo
with SinceVersion(6).
```

<a id="sym-285471"></a>

## ONNX_NAMESPACE::OpSchema::Deprecate

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 359 · prototype

```
OpSchema & ONNX_NAMESPACE::OpSchema::Deprecate()
```

Комментарий исходника

```
Marks this op as deprecated as of it's since_version. This will cause the
Schema() lookup functions to return nullptr when the version is in the
deprecated range.
```

<a id="sym-285472"></a>

## ONNX_NAMESPACE::OpSchema::Deprecated

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 361 · function

```
bool ONNX_NAMESPACE::OpSchema::Deprecated() const
```

AST · строки 361–363

```
362 Возвращает deprecated_
```

<a id="sym-285473"></a>

## ONNX_NAMESPACE::OpSchema::NumInputs

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 368 · prototype

```
OpSchema & ONNX_NAMESPACE::OpSchema::NumInputs(std::set<int> allowed_input_nums)
```

Комментарий исходника

```
@brief Input could be one of the values specified in allowed_input_nums.
```

<a id="sym-285474"></a>

## ONNX_NAMESPACE::OpSchema::NumOutputs

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 373 · prototype

```
OpSchema & ONNX_NAMESPACE::OpSchema::NumOutputs(std::set<int> allowed_output_nums)
```

Комментарий исходника

```
@brief Output could be one of the values specified in allowed_output_nums.
```

<a id="sym-285475"></a>

## ONNX_NAMESPACE::OpSchema::TypeAndShapeInferenceFunction

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 379 · prototype

```
OpSchema & ONNX_NAMESPACE::OpSchema::TypeAndShapeInferenceFunction(InferenceFunction inferenceFunction)
```

Комментарий исходника

```
Shape Inference

Note that signatures are defined to allow for forward-declaring
any structs used from ir.h
```

<a id="sym-285476"></a>

## ONNX_NAMESPACE::OpSchema::GetTypeAndShapeInferenceFunction

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 380 · function

```
InferenceFunction ONNX_NAMESPACE::OpSchema::GetTypeAndShapeInferenceFunction() const
```

Выбирает возвращаемое выражение по условию tensor_inference_function_. При истинном условии вычисляется tensor_inference_function_, при ложном — dummyInferenceFunction.

AST · строки 380–382

```
381 Возвращает tensor_inference_function_ ? tensor_inference_function_ : dummyInferenceFunction
```

<a id="sym-285477"></a>

## ONNX_NAMESPACE::OpSchema::PartialDataPropagationFunction

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 384 · prototype

```
OpSchema & ONNX_NAMESPACE::OpSchema::PartialDataPropagationFunction(DataPropagationFunction dataProgationFunction)
```

Реализация для этой записи пока не установлена.

<a id="sym-285478"></a>

## ONNX_NAMESPACE::OpSchema::GetDataPropagationFunction

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 385 · function

```
DataPropagationFunction ONNX_NAMESPACE::OpSchema::GetDataPropagationFunction() const
```

Выбирает возвращаемое выражение по условию data_propagation_function_. При истинном условии вычисляется data_propagation_function_, при ложном — dummyDataPropagationFunction.

AST · строки 385–387

```
386 Возвращает data_propagation_function_ ? data_propagation_function_ : dummyDataPropagationFunction
```

<a id="sym-285479"></a>

## ONNX_NAMESPACE::OpSchema::SetSupportLevel

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 390 · prototype

```
OpSchema & ONNX_NAMESPACE::OpSchema::SetSupportLevel(SupportType supportType)
```

Комментарий исходника

```
Set the support level for the op schema.
```

<a id="sym-285480"></a>

## ONNX_NAMESPACE::OpSchema::SetDoc

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 394 · function

```
OpSchema & ONNX_NAMESPACE::OpSchema::SetDoc(const char * doc)
```

Границы Ctags · строки 394–402

```
395 Ветка препроцессора — #ifndef __ONNX_NO_DOC_STRINGS
396   Вызывает SetDoc(std::string(doc))
397   Ветка препроцессора — #else
398     Вызывает ONNX_UNUSED_PARAMETER(doc)
401 Возвращает *this
```

<a id="sym-285481"></a>

## ONNX_NAMESPACE::OpSchema::SetDoc

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 404 · function

```
OpSchema & ONNX_NAMESPACE::OpSchema::SetDoc(const std::string & doc)
```

Границы Ctags · строки 404–411

```
405 Ветка препроцессора — #ifndef __ONNX_NO_DOC_STRINGS
406   Записывает в doc_ значение doc
407   Ветка препроцессора — #else
408     Вызывает ONNX_UNUSED_PARAMETER(doc)
410 Возвращает *this
```

<a id="sym-285482"></a>

## ONNX_NAMESPACE::OpSchema::SetName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 414 · prototype

```
OpSchema & ONNX_NAMESPACE::OpSchema::SetName(const char * name)
```

Комментарий исходника

```
Functions to specify name for the operator schema.
```

<a id="sym-285483"></a>

## ONNX_NAMESPACE::OpSchema::SetName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 415 · prototype

```
OpSchema & ONNX_NAMESPACE::OpSchema::SetName(std::string name)
```

Реализация для этой записи пока не установлена.

<a id="sym-285484"></a>

## ONNX_NAMESPACE::OpSchema::SetLocation

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 418 · prototype

```
OpSchema & ONNX_NAMESPACE::OpSchema::SetLocation(const char * file,int line)
```

Комментарий исходника

```
Functions to specify code location for the operator schema.
```

<a id="sym-285485"></a>

## ONNX_NAMESPACE::OpSchema::SetLocation

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 419 · prototype

```
OpSchema & ONNX_NAMESPACE::OpSchema::SetLocation(std::string file,int line)
```

Реализация для этой записи пока не установлена.

<a id="sym-285486"></a>

## ONNX_NAMESPACE::OpSchema::SetDomain

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 423 · prototype

```
OpSchema & ONNX_NAMESPACE::OpSchema::SetDomain(const char * domain)
```

Комментарий исходника

```
Functions to specify domain for the operator schema.
Default domain value (ONNX_DOMAIN) means it's ONNX domain.
```

<a id="sym-285487"></a>

## ONNX_NAMESPACE::OpSchema::SetDomain

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 424 · prototype

```
OpSchema & ONNX_NAMESPACE::OpSchema::SetDomain(std::string domain)
```

Реализация для этой записи пока не установлена.

<a id="sym-285488"></a>

## ONNX_NAMESPACE::OpSchema::Attribute::Attribute

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 427 · function

```
ONNX_NAMESPACE::OpSchema::Attribute::Attribute(std::string name_,std::string description_,AttributeProto::AttributeType type_,bool required_)
```

AST · строки 427–432

```
428 Инициализирует — : name(std::move(name_)), description(std::move(description_)), type(type_), required(required_), default_value()
432 Пустое тело функции.
```

<a id="sym-285489"></a>

## ONNX_NAMESPACE::OpSchema::Attribute::Attribute

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 434 · function

```
ONNX_NAMESPACE::OpSchema::Attribute::Attribute(std::string name_,std::string description_,AttributeProto default_value_)
```

AST · строки 434–439

```
435 Инициализирует — : name(std::move(name_)), description(std::move(description_)), type(default_value_.type()), required(false), default_value(std::move(default_value_))
439 Пустое тело функции.
```

<a id="sym-285490"></a>

## ONNX_NAMESPACE::OpSchema::Attr

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 448 · prototype

```
OpSchema & ONNX_NAMESPACE::OpSchema::Attr(Attribute attr)
```

Реализация для этой записи пока не установлена.

<a id="sym-285491"></a>

## ONNX_NAMESPACE::OpSchema::ATTR_SETTER_WITH_DEFAULT_VALUE

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 464 · prototype

```
int64_t ONNX_NAMESPACE::OpSchema::ATTR_SETTER_WITH_DEFAULT_VALUE(float)
```

[Одноимённые определения макроса](macros.md#macro-34)

<a id="sym-285492"></a>

## ONNX_NAMESPACE::OpSchema::Attr

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 474 · prototype

```
OpSchema & ONNX_NAMESPACE::OpSchema::Attr(const char * name,const char * description,AttributeProto::AttributeType type,bool required=true)
```

Комментарий исходника

```
Non-STL wrapper to reduce binary size
```

<a id="sym-285493"></a>

## ONNX_NAMESPACE::OpSchema::AllowUncheckedAttributes

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 476 · prototype

```
OpSchema & ONNX_NAMESPACE::OpSchema::AllowUncheckedAttributes()
```

Реализация для этой записи пока не установлена.

<a id="sym-285494"></a>

## ONNX_NAMESPACE::OpSchema::TypeConstraintParam::TypeConstraintParam

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 480 · function

```
ONNX_NAMESPACE::OpSchema::TypeConstraintParam::TypeConstraintParam(std::string type_param_str_,std::vector<std::string> allowed_type_strs_,std::string description_)
```

AST · строки 480–486

```
484 Инициализирует — : type_param_str(std::move(type_param_str_)), allowed_type_strs(std::move(allowed_type_strs_)), description(std::move(description_))
486 Пустое тело функции.
```

<a id="sym-285495"></a>

## ONNX_NAMESPACE::OpSchema::Input

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 523 · prototype

```
OpSchema & ONNX_NAMESPACE::OpSchema::Input(int n,std::string name,const std::string & description,std::string type_str,FormalParameterOption param_option=Single,bool is_homogeneous=true,int min_arity=1,DifferentiationCategory differentiation_category=Unknown)
```

Комментарий исходника

```
Grammar for type strings used in Input(), Output().
<type> ::= <data_type> |
tensor(<data_type>) |
seq(<type>) |
map(<data_type>, <type>) |
<type_parameter>
<data_type> :: = float | int32 | string | bool | uint8
| int8 | uint16 | int16 | int64 | float16 | double
<type_parameter> ::= any type parameter string, say "T".

NOTE: 1) <type_parameter> will always be together with a type constraints
specification.
2) <type> ::= <data_type> means the data is scalar (zero dimension).

Example:
ONNX_OPERATOR_SET_SCHEMA(Sum, 1, OpSchema()
.Input(0, "input_a", "the first input", "T")
.Input(1, "input_b", "the second input", "T")
.Output(0, "sum", "the sum of two numbers", "T")
.TypeConstraint("T", {"float", "double", "int32"}, "allowed data types for
sum."))

Optional = true means that the input might have empty input value
(represented as "") in the graph even though the later inputs have values.
It's useful for complex situation when there are several independent
optional inputs.
```

<a id="sym-285496"></a>

## ONNX_NAMESPACE::OpSchema::Input

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 534 · prototype

```
OpSchema & ONNX_NAMESPACE::OpSchema::Input(int n,const char * name,const char * description,const char * type_str,FormalParameterOption param_option=Single,bool is_homogeneous=true,int min_arity=1,DifferentiationCategory differentiation_category=Unknown)
```

Комментарий исходника

```
Non-STL wrapper to reduce binary size
```

<a id="sym-285497"></a>

## ONNX_NAMESPACE::OpSchema::Output

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 544 · prototype

```
OpSchema & ONNX_NAMESPACE::OpSchema::Output(int n,std::string name,const std::string & description,std::string type_str,FormalParameterOption param_option=Single,bool is_homogeneous=true,int min_arity=1,DifferentiationCategory differentiation_category=Unknown)
```

Реализация для этой записи пока не установлена.

<a id="sym-285498"></a>

## ONNX_NAMESPACE::OpSchema::Output

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 555 · prototype

```
OpSchema & ONNX_NAMESPACE::OpSchema::Output(int n,const char * name,const char * description,const char * type_str,FormalParameterOption param_option=Single,bool is_homogeneous=true,int min_arity=1,DifferentiationCategory differentiation_category=Unknown)
```

Комментарий исходника

```
Non-STL wrapper to reduce binary size
```

<a id="sym-285499"></a>

## ONNX_NAMESPACE::OpSchema::TypeConstraint

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 565 · prototype

```
OpSchema & ONNX_NAMESPACE::OpSchema::TypeConstraint(std::string type_str,std::vector<std::string> constraints,std::string description)
```

Реализация для этой записи пока не установлена.

<a id="sym-285500"></a>

## ONNX_NAMESPACE::OpSchema::TypeConstraint

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 569 · prototype

```
OpSchema & ONNX_NAMESPACE::OpSchema::TypeConstraint(const char * type_str,std::initializer_list<const char * > constraints,const char * description)
```

Реализация для этой записи пока не установлена.

<a id="sym-285501"></a>

## ONNX_NAMESPACE::OpSchema::numeric_types_for_math_reduction_with_bfloat

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 574 · function

```
const std::vector<std::string> & ONNX_NAMESPACE::OpSchema::numeric_types_for_math_reduction_with_bfloat()
```

Границы Ctags · строки 574–585

```
575 Объявляет — static const std::vector<std::string> numeric_types_for_math_reduction_with_bfloat = { "tensor(uint32)", "tensor(uint64)", "tensor(int32)", "tensor(int64)", "tensor(float16)", "tensor(float)", "tensor(double)", "tensor(bfloat16)"};
584 Возвращает numeric_types_for_math_reduction_with_bfloat
```

<a id="sym-285502"></a>

## ONNX_NAMESPACE::OpSchema::numeric_types_for_math_reduction

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 587 · function

```
const std::vector<std::string> & ONNX_NAMESPACE::OpSchema::numeric_types_for_math_reduction()
```

Границы Ctags · строки 587–597

```
588 Объявляет — static const std::vector<std::string> numeric_types_for_math_reduction = { "tensor(uint32)", "tensor(uint64)", "tensor(int32)", "tensor(int64)", "tensor(float16)", "tensor(float)", "tensor(double)"};
596 Возвращает numeric_types_for_math_reduction
```

<a id="sym-285503"></a>

## ONNX_NAMESPACE::OpSchema::all_numeric_types_with_bfloat

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 599 · function

```
const std::vector<std::string> & ONNX_NAMESPACE::OpSchema::all_numeric_types_with_bfloat()
```

Границы Ctags · строки 599–614

```
600 Объявляет — static const std::vector<std::string> all_numeric_types_with_bfloat = { "tensor(uint8)", "tensor(uint16)", "tensor(uint32)", "tensor(uint64)", "tensor(int8)", "tensor(int16)", "tensor(int32)", "tensor(int64)", "tensor(float16)", "tensor(float)", "tensor(double)", "tensor(bfloat16)"};
613 Возвращает all_numeric_types_with_bfloat
```

<a id="sym-285504"></a>

## ONNX_NAMESPACE::OpSchema::all_numeric_types

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 616 · function

```
const std::vector<std::string> & ONNX_NAMESPACE::OpSchema::all_numeric_types()
```

Границы Ctags · строки 616–630

```
617 Объявляет — static const std::vector<std::string> all_numeric_types = { "tensor(uint8)", "tensor(uint16)", "tensor(uint32)", "tensor(uint64)", "tensor(int8)", "tensor(int16)", "tensor(int32)", "tensor(int64)", "tensor(float16)", "tensor(float)", "tensor(double)"};
629 Возвращает all_numeric_types
```

<a id="sym-285505"></a>

## ONNX_NAMESPACE::OpSchema::all_numeric_sequence_types

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 632 · function

```
const std::vector<std::string> & ONNX_NAMESPACE::OpSchema::all_numeric_sequence_types()
```

Границы Ctags · строки 632–646

```
633 Объявляет — static const std::vector<std::string> all_numeric_sequence_types = { "seq(tensor(uint8))", "seq(tensor(uint16))", "seq(tensor(uint32))", "seq(tensor(uint64))", "seq(tensor(int8))", "seq(tensor(int16))", "seq(tensor(int32))", "seq(tensor(int64))", "seq(tensor(float16))", "seq(tensor(float))", "seq(tensor(double))"};
645 Возвращает all_numeric_sequence_types
```

<a id="sym-285506"></a>

## ONNX_NAMESPACE::OpSchema::all_tensor_types

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 648 · function

```
const std::vector<std::string> & ONNX_NAMESPACE::OpSchema::all_tensor_types()
```

Границы Ctags · строки 648–666

```
649 Объявляет — static const std::vector<std::string> all_tensor_types = { "tensor(uint8)", "tensor(uint16)", "tensor(uint32)", "tensor(uint64)", "tensor(int8)", "tensor(int16)", "tensor(int32)", "tensor(int64)", "tensor(float16)", "tensor(float)", "tensor(double)", "tensor(string)", "tensor(bool)", "tensor(complex64)", "tensor(complex128)"};
665 Возвращает all_tensor_types
```

<a id="sym-285507"></a>

## ONNX_NAMESPACE::OpSchema::all_tensor_types_with_bfloat

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 668 · function

```
const std::vector<std::string> & ONNX_NAMESPACE::OpSchema::all_tensor_types_with_bfloat()
```

Границы Ctags · строки 668–687

```
669 Объявляет — static const std::vector<std::string> all_tensor_types_with_bfloat = { "tensor(uint8)", "tensor(uint16)", "tensor(uint32)", "tensor(uint64)", "tensor(int8)", "tensor(int16)", "tensor(int32)", "tensor(int64)", "tensor(bfloat16)", "tensor(float16)", "tensor(float)", "tensor(double)", "tensor(string)", "tensor(bool)", "tensor(complex64)", "tensor(complex128)"};
686 Возвращает all_tensor_types_with_bfloat
```

<a id="sym-285508"></a>

## ONNX_NAMESPACE::OpSchema::all_tensor_sequence_types

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 689 · function

```
const std::vector<std::string> & ONNX_NAMESPACE::OpSchema::all_tensor_sequence_types()
```

Границы Ctags · строки 689–707

```
690 Объявляет — static const std::vector<std::string> all_tensor_sequence_types = { "seq(tensor(uint8))", "seq(tensor(uint16))", "seq(tensor(uint32))", "seq(tensor(uint64))", "seq(tensor(int8))", "seq(tensor(int16))", "seq(tensor(int32))", "seq(tensor(int64))", "seq(tensor(float16))", "seq(tensor(float))", "seq(tensor(double))", "seq(tensor(string))", "seq(tensor(bool))", "seq(tensor(complex64))", "seq(tensor(complex128))"};
706 Возвращает all_tensor_sequence_types
```

<a id="sym-285509"></a>

## ONNX_NAMESPACE::OpSchema::all_tensor_sequence_types_with_bfloat

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 709 · function

```
const std::vector<std::string> & ONNX_NAMESPACE::OpSchema::all_tensor_sequence_types_with_bfloat()
```

Границы Ctags · строки 709–728

```
710 Объявляет — static const std::vector<std::string> all_tensor_sequence_types_with_bfloat = { "seq(tensor(uint8))", "seq(tensor(uint16))", "seq(tensor(uint32))", "seq(tensor(uint64))", "seq(tensor(int8))", "seq(tensor(int16))", "seq(tensor(int32))", "seq(tensor(int64))", "seq(tensor(bfloat16))", "seq(tensor(float16))", "seq(tensor(float))", "seq(tensor(double))", "seq(tensor(string))", "seq(tensor(bool))", "seq(tensor(complex64))", "seq(tensor(complex128))"};
727 Возвращает all_tensor_sequence_types_with_bfloat
```

<a id="sym-285510"></a>

## ONNX_NAMESPACE::OpSchema::all_optional_types

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 730 · function

```
const std::vector<std::string> & ONNX_NAMESPACE::OpSchema::all_optional_types()
```

Границы Ctags · строки 730–743

```
731 Объявляет — static const std::vector<std::string> all_optional_types = { "optional(seq(tensor(uint8)))", "optional(seq(tensor(uint16)))", "optional(seq(tensor(uint32)))", "optional(seq(tensor(uint64)))", "optional(seq(tensor(int8)))", "optional(seq(tensor(int16)))", "optional(seq(tensor(int32)))", "optional(seq(tensor(int64)))", "optional(seq(tensor(float16)))", "optional(seq(tensor(float)))", "optional(seq(tensor(double)))", "optional(seq(tensor(string)))", "optional(seq(tensor(bool)))", "optional(seq(tensor(complex64)))", "optional(seq(tensor(complex128)))", "optional(tensor(uint8))", "optional(tensor(uint16))", "optional(tensor(uint32))", "optional(tensor(uint64))", "optional(tensor(int8))", "optional(tensor(int16))", "optional(tensor(int32))", "optional(tensor(int64))", "optional(tensor(float16))", "optional(tensor(float))", "optional(tensor(double))", "optional(tensor(string))", "optional(tensor(bool))", "optional(tensor(complex64))", "optional(tensor(complex128))"};
742 Возвращает all_optional_types
```

<a id="sym-285511"></a>

## ONNX_NAMESPACE::OpSchema::all_optional_types_with_bfloat

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 745 · function

```
const std::vector<std::string> & ONNX_NAMESPACE::OpSchema::all_optional_types_with_bfloat()
```

Границы Ctags · строки 745–759

```
746 Объявляет — static const std::vector<std::string> all_optional_types = { "optional(seq(tensor(uint8)))", "optional(seq(tensor(uint16)))", "optional(seq(tensor(uint32)))", "optional(seq(tensor(uint64)))", "optional(seq(tensor(int8)))", "optional(seq(tensor(int16)))", "optional(seq(tensor(int32)))", "optional(seq(tensor(int64)))", "optional(seq(tensor(bfloat16)))", "optional(seq(tensor(float16)))", "optional(seq(tensor(float)))", "optional(seq(tensor(double)))", "optional(seq(tensor(string)))", "optional(seq(tensor(bool)))", "optional(seq(tensor(complex64)))", "optional(seq(tensor(complex128)))", "optional(tensor(uint8))", "optional(tensor(uint16))", "optional(tensor(uint32))", "optional(tensor(uint64))", "optional(tensor(int8))", "optional(tensor(int16))", "optional(tensor(int32))", "optional(tensor(int64))", "optional(tensor(bfloat16))", "optional(tensor(float16))", "optional(tensor(float))", "optional(tensor(double))", "optional(tensor(string))", "optional(tensor(bool))", "optional(tensor(complex64))", "optional(tensor(complex128))"};
758 Возвращает all_optional_types
```

<a id="sym-285512"></a>

## ONNX_NAMESPACE::OpSchema::FillUsing

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 763 · prototype

```
OpSchema & ONNX_NAMESPACE::OpSchema::FillUsing(const std::function<void (OpSchema &)> & populator)
```

Комментарий исходника

```
Calls the passed function with `this` as an argument. Useful for
adding docs for temlated/macro ops.
```

<a id="sym-285513"></a>

## ONNX_NAMESPACE::OpSchema::domain

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 767 · function

```
const std::string & ONNX_NAMESPACE::OpSchema::domain() const
```

Границы Ctags · строки 767–769

```
768 Возвращает domain_
```

<a id="sym-285514"></a>

## ONNX_NAMESPACE::OpSchema::attributes

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 771 · function

```
const std::map<std::string,Attribute> & ONNX_NAMESPACE::OpSchema::attributes() const
```

Границы Ctags · строки 771–773

```
772 Возвращает attributes_
```

<a id="sym-285515"></a>

## ONNX_NAMESPACE::OpSchema::inputs

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 776 · function

```
const std::vector<FormalParameter> & ONNX_NAMESPACE::OpSchema::inputs() const
```

Границы Ctags · строки 776–778

```
777 Возвращает inputs_
```

<a id="sym-285516"></a>

## ONNX_NAMESPACE::OpSchema::outputs

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 781 · function

```
const std::vector<FormalParameter> & ONNX_NAMESPACE::OpSchema::outputs() const
```

Границы Ctags · строки 781–783

```
782 Возвращает outputs_
```

<a id="sym-285517"></a>

## ONNX_NAMESPACE::OpSchema::typeConstraintParams

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 785 · function

```
const std::vector<TypeConstraintParam> & ONNX_NAMESPACE::OpSchema::typeConstraintParams() const
```

Границы Ctags · строки 785–787

```
786 Возвращает type_constraint_params_
```

<a id="sym-285518"></a>

## ONNX_NAMESPACE::OpSchema::Name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 789 · function

```
const std::string & ONNX_NAMESPACE::OpSchema::Name() const
```

Границы Ctags · строки 789–791

```
790 Возвращает name_
```

<a id="sym-285519"></a>

## ONNX_NAMESPACE::OpSchema::SinceVersion

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 793 · function

```
OperatorSetVersion ONNX_NAMESPACE::OpSchema::SinceVersion() const
```

AST · строки 793–795

```
794 Возвращает since_version_
```

<a id="sym-285520"></a>

## ONNX_NAMESPACE::OpSchema::since_version

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 797 · function

```
int ONNX_NAMESPACE::OpSchema::since_version() const
```

AST · строки 797–799

```
798 Возвращает since_version_
```

<a id="sym-285521"></a>

## ONNX_NAMESPACE::OpSchema::deprecated

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 801 · function

```
bool ONNX_NAMESPACE::OpSchema::deprecated() const
```

AST · строки 801–803

```
802 Возвращает deprecated_
```

<a id="sym-285522"></a>

## ONNX_NAMESPACE::OpSchema::min_input

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 805 · function

```
int ONNX_NAMESPACE::OpSchema::min_input() const
```

AST · строки 805–807

```
806 Возвращает min_input_
```

<a id="sym-285523"></a>

## ONNX_NAMESPACE::OpSchema::max_input

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 808 · function

```
int ONNX_NAMESPACE::OpSchema::max_input() const
```

AST · строки 808–810

```
809 Возвращает max_input_
```

<a id="sym-285524"></a>

## ONNX_NAMESPACE::OpSchema::min_output

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 811 · function

```
int ONNX_NAMESPACE::OpSchema::min_output() const
```

AST · строки 811–813

```
812 Возвращает min_output_
```

<a id="sym-285525"></a>

## ONNX_NAMESPACE::OpSchema::max_output

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 814 · function

```
int ONNX_NAMESPACE::OpSchema::max_output() const
```

AST · строки 814–816

```
815 Возвращает max_output_
```

<a id="sym-285526"></a>

## ONNX_NAMESPACE::OpSchema::has_type_and_shape_inference_function

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 818 · function

```
bool ONNX_NAMESPACE::OpSchema::has_type_and_shape_inference_function() const
```

Выбирает возвращаемое выражение по условию tensor_inference_function_. При истинном условии вычисляется true, при ложном — false.

AST · строки 818–820

```
819 Возвращает tensor_inference_function_ ? true : false
```

<a id="sym-285527"></a>

## ONNX_NAMESPACE::OpSchema::has_data_propagation_function

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 822 · function

```
bool ONNX_NAMESPACE::OpSchema::has_data_propagation_function() const
```

Выбирает возвращаемое выражение по условию data_propagation_function_. При истинном условии вычисляется true, при ложном — false.

AST · строки 822–824

```
823 Возвращает data_propagation_function_ ? true : false
```

<a id="sym-285528"></a>

## ONNX_NAMESPACE::OpSchema::function_opset_versions

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 826 · function

```
std::vector<int> ONNX_NAMESPACE::OpSchema::function_opset_versions() const
```

AST · строки 826–833

```
827 Объявляет — std::vector<int> opset_versions;
828 Объявляет — std::map<int, std::shared_ptr<FunctionProto>>::const_iterator it = opset_version_to_function_body_.cbegin();
829 Цикл — for (; it != opset_version_to_function_body_.cend(); ++it)
830   Вызывает opset_versions.push_back(it->first)
832 Возвращает opset_versions
```

<a id="sym-285529"></a>

## ONNX_NAMESPACE::OpSchema::HasFunction

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 835 · function

```
bool ONNX_NAMESPACE::OpSchema::HasFunction() const
```

AST · строки 835–837

```
836 Возвращает !opset_version_to_function_body_.empty()
```

<a id="sym-285530"></a>

## ONNX_NAMESPACE::OpSchema::FunctionBody

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 839 · prototype

```
OpSchema & ONNX_NAMESPACE::OpSchema::FunctionBody(const std::vector<NodeProto> & func_nodes,int opset_version=kUninitializedSinceVersion)
```

Реализация для этой записи пока не установлена.

<a id="sym-285531"></a>

## ONNX_NAMESPACE::OpSchema::FunctionBody

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 841 · prototype

```
OpSchema & ONNX_NAMESPACE::OpSchema::FunctionBody(const std::vector<NodeProto> & func_nodes,const std::vector<OperatorSetIdProto> & opsets,int opset_version=kUninitializedSinceVersion)
```

Реализация для этой записи пока не установлена.

<a id="sym-285532"></a>

## ONNX_NAMESPACE::OpSchema::FunctionBody

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 846 · prototype

```
OpSchema & ONNX_NAMESPACE::OpSchema::FunctionBody(const char * func_body,int opset_version=kUninitializedSinceVersion)
```

Реализация для этой записи пока не установлена.

<a id="sym-285533"></a>

## ONNX_NAMESPACE::OpSchema::GetFunction

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 865 · prototype

```
const FunctionProto * ONNX_NAMESPACE::OpSchema::GetFunction(int requested_opset_version=OpSchema::kUninitializedSinceVersion,bool validate=false) const
```

Комментарий исходника

```
since_version_ of an OpSchema tells the last opset version when an op is defined.
When the op's definition is changed, a new OpSchema (of the same op_type) is created
with a newer since_version_, reflecting the opset version at the time of change.
For a function op, operators used to define its function body may change
while there is no change to the function op definition itself.
When this happens, mutiple function bodies are provided, each for a specific opset version.

Take LogSoftmax for example. Its latest opset version is 13.
In LogSoftmax's function body, ReduceMax (with since_version_ 1, 11, 12, 18) is used.
When a model containing LogSoftmax with opset_import version within 13 to 17 is loaded, function body
with opset_version 13 is used for inlining.
When the same model but opset_import version 18 is loaded, function body
with opset_version 18 is used for inlining.
Clearly function body for opset_import version 13 will not work
in a model with opset_import version 18 because the function body make worng use of ReduceMax(18).
Inside GetFunction we ensure that ops being used to construct a function body do not endure such
issue.
```

<a id="sym-285534"></a>

## ONNX_NAMESPACE::OpSchema::context_dependent_function_opset_versions

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 869 · function

```
std::vector<int> ONNX_NAMESPACE::OpSchema::context_dependent_function_opset_versions() const
```

AST · строки 869–876

```
870 Объявляет — std::vector<int> opset_versions;
871 Объявляет — std::map<int, ContextDependentFunctionBodyBuilder>::const_iterator it = opset_version_to_function_builder_.cbegin();
872 Цикл — for (; it != opset_version_to_function_builder_.cend(); ++it)
873   Вызывает opset_versions.push_back(it->first)
875 Возвращает opset_versions
```

<a id="sym-285535"></a>

## ONNX_NAMESPACE::OpSchema::HasContextDependentFunction

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 878 · function

```
bool ONNX_NAMESPACE::OpSchema::HasContextDependentFunction() const
```

AST · строки 878–880

```
879 Возвращает !opset_version_to_function_builder_.empty()
```

<a id="sym-285536"></a>

## ONNX_NAMESPACE::OpSchema::HasContextDependentFunctionWithOpsetVersion

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 882 · function

```
bool ONNX_NAMESPACE::OpSchema::HasContextDependentFunctionWithOpsetVersion(int opset_version) const
```

AST · строки 882–884

```
883 Возвращает opset_version_to_function_builder_.find(opset_version) != opset_version_to_function_builder_.end()
```

<a id="sym-285537"></a>

## ONNX_NAMESPACE::OpSchema::SetContextDependentFunctionBodyBuilder

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 886 · prototype

```
OpSchema & ONNX_NAMESPACE::OpSchema::SetContextDependentFunctionBodyBuilder(ContextDependentFunctionBodyBuilder,int opset_version=kUninitializedSinceVersion)
```

Реализация для этой записи пока не установлена.

<a id="sym-285538"></a>

## ONNX_NAMESPACE::OpSchema::BuildContextDependentFunction

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 890 · prototype

```
bool ONNX_NAMESPACE::OpSchema::BuildContextDependentFunction(const FunctionBodyBuildContext & ctx,FunctionProto & function_proto,int requested_opset_version=OpSchema::kUninitializedSinceVersion) const
```

Реализация для этой записи пока не установлена.

<a id="sym-285539"></a>

## ONNX_NAMESPACE::OpSchema::Finalize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 899 · prototype

```
void ONNX_NAMESPACE::OpSchema::Finalize()
```

Комментарий исходника

```
Verifies that the schema is valid and all specifications are compatible.
It will also parse all type strings specified for inputs/outputs into valid
TypeProto and create global unique string pointer as the DataType for
efficiency.
```

<a id="sym-285540"></a>

## ONNX_NAMESPACE::OpSchema::BuildFunction

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 902 · prototype

```
void ONNX_NAMESPACE::OpSchema::BuildFunction(FunctionProto & function_body) const
```

Комментарий исходника

```
Build function with information stored in opschema
```

<a id="sym-285541"></a>

## ONNX_NAMESPACE::OpSchema::ParseAndSetTypes

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 905 · prototype

```
void ONNX_NAMESPACE::OpSchema::ParseAndSetTypes(std::vector<OpSchema::FormalParameter> * formalParameters)
```

Реализация для этой записи пока не установлена.

<a id="sym-285542"></a>

## ONNX_NAMESPACE::OpSchema::ValidateReferencedOpsInFuncton

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 907 · prototype

```
bool ONNX_NAMESPACE::OpSchema::ValidateReferencedOpsInFuncton(const FunctionProto * function,int requested_opset_version,int function_since_version,std::set<std::string> * updated_ops=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-285543"></a>

## ONNX_NAMESPACE::OpSchema::UpdateFunctionProtoOpsetImportVersion

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 912 · prototype

```
void ONNX_NAMESPACE::OpSchema::UpdateFunctionProtoOpsetImportVersion(FunctionProto & function_proto,int opset_version) const
```

Реализация для этой записи пока не установлена.

<a id="sym-285544"></a>

## ONNX_NAMESPACE::OpSchema::__anonc11e0e540102

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 934 · function

```
ONNX_NAMESPACE::OpSchema::__anonc11e0e540102(int)
```

Лямбда AST · строки 934–934

```
934 Захват лямбды — []
934 Возвращает true
```

<a id="sym-285545"></a>

## ONNX_NAMESPACE::OpSchema::__anonc11e0e540202

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 935 · function

```
ONNX_NAMESPACE::OpSchema::__anonc11e0e540202(int)
```

Лямбда AST · строки 935–935

```
935 Захват лямбды — []
935 Возвращает true
```

<a id="sym-285546"></a>

## ONNX_NAMESPACE::ISchemaRegistry::~ISchemaRegistry

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 950 · prototype

```
ONNX_NAMESPACE::ISchemaRegistry::~ISchemaRegistry()
```

Явное объявление · строки 950–950

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-285547"></a>

## ONNX_NAMESPACE::ISchemaRegistry::GetSchema

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 953 · prototype

```
const OpSchema * ONNX_NAMESPACE::ISchemaRegistry::GetSchema(const std::string & key,const int maxInclusiveVersion,const std::string & domain=ONNX_DOMAIN) const
```

Явное объявление · строки 953–953

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-285548"></a>

## ONNX_NAMESPACE::OpSchemaRegistry::DomainToVersionRange::DomainToVersionRange

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 965 · function

```
ONNX_NAMESPACE::OpSchemaRegistry::DomainToVersionRange::DomainToVersionRange()
```

AST · строки 965–983

```
969 Записывает в map_[ONNX_DOMAIN] значение std::make_pair(1, 18)
970 Записывает в map_[AI_ONNX_ML_DOMAIN] значение std::make_pair(1, 3)
971 Записывает в map_[AI_ONNX_TRAINING_DOMAIN] значение std::make_pair(1, 1)
975 Записывает в map_[AI_ONNX_PREVIEW_TRAINING_DOMAIN] значение std::make_pair(1, 1)
979 Записывает в last_release_version_map_[ONNX_DOMAIN] значение 18
980 Записывает в last_release_version_map_[AI_ONNX_ML_DOMAIN] значение 3
981 Записывает в last_release_version_map_[AI_ONNX_TRAINING_DOMAIN] значение 1
982 Записывает в last_release_version_map_[AI_ONNX_PREVIEW_TRAINING_DOMAIN] значение 1
```

<a id="sym-285549"></a>

## ONNX_NAMESPACE::OpSchemaRegistry::DomainToVersionRange::Map

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 985 · function

```
const std::unordered_map<std::string,std::pair<int,int>> & ONNX_NAMESPACE::OpSchemaRegistry::DomainToVersionRange::Map() const
```

Границы Ctags · строки 985–987

```
986 Возвращает map_
```

<a id="sym-285550"></a>

## ONNX_NAMESPACE::OpSchemaRegistry::DomainToVersionRange::LastReleaseVersionMap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 989 · function

```
const std::unordered_map<std::string,int> & ONNX_NAMESPACE::OpSchemaRegistry::DomainToVersionRange::LastReleaseVersionMap() const
```

Границы Ctags · строки 989–991

```
990 Возвращает last_release_version_map_
```

<a id="sym-285551"></a>

## ONNX_NAMESPACE::OpSchemaRegistry::DomainToVersionRange::AddDomainToVersion

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 1001 · function

```
void ONNX_NAMESPACE::OpSchemaRegistry::DomainToVersionRange::AddDomainToVersion(const std::string & domain,int min_version,int max_version,int last_release_version=-1)
```

AST · строки 1001–1011

```
1002 Объявляет — std::lock_guard<std::mutex> lock(mutex_);
1003 Вызывает assert(map_.end() == map_.find(domain))
1004 Записывает в map_[domain] значение std::make_pair(min_version, max_version)
1007 Если (last_release_version == -1)
1008   Записывает в last_release_version значение max_version
1009 Вызывает assert(last_release_version_map_.end() == last_release_version_map_.find(domain))
1010 Записывает в last_release_version_map_[domain] значение last_release_version
```

<a id="sym-285552"></a>

## ONNX_NAMESPACE::OpSchemaRegistry::DomainToVersionRange::Instance

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 1013 · prototype

```
DomainToVersionRange & ONNX_NAMESPACE::OpSchemaRegistry::DomainToVersionRange::Instance()
```

Реализация для этой записи пока не установлена.

<a id="sym-285553"></a>

## ONNX_NAMESPACE::OpSchemaRegistry::OpSchemaRegisterOnce::OpSchemaRegisterOnce

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 1029 · function

```
ONNX_NAMESPACE::OpSchemaRegistry::OpSchemaRegisterOnce::OpSchemaRegisterOnce(OpSchema & op_schema,int opset_version_to_load=0)
```

AST с фрагментами · строки 1029–1085

```
1030 Операция — ONNX_TRY { op_schema.Finalize()
1032 Объявляет — auto& m = GetMapWithoutEnsuringRegistration();
1033 Объявляет — auto& op_name = op_schema.Name();
1034 Объявляет — auto& op_domain = op_schema.domain();
1035 Объявляет — auto ver = op_schema.SinceVersion();
1036 Если (OpSchema::kUninitializedSinceVersion == ver)
1037   Вызывает op_schema.SinceVersion(1)
1038   Записывает в ver значение op_schema.SinceVersion()
1041 Если (opset_version_to_load != 0 && ver > opset_version_to_load)
1042   Завершает вызов без значения
1044 Если (m[op_name][op_domain].count(ver))
1045   Объявляет — const auto& schema = m[op_name][op_domain][ver];
1046   Объявляет — std::stringstream err;
1047   Операция — err << "Trying to register schema with name " << op_name << " (domain: " << op_domain << " version: " << ver << ") from file " << op_schema.file() << " line " << op_schema.line() << ", but it is already registered from file " << schema.file() << " line " << schema.line() << std::endl
1050   Вызывает fail_schema(err.str())
1053 Если (opset_version_to_load != 0 && !m[op_name][op_domain].empty())
1054   Завершает вызов без значения
1056 Объявляет — auto ver_range_map = DomainToVersionRange::Instance().Map();
1057 Объявляет — auto ver_range_it = ver_range_map.find(op_domain);
1058 Если (ver_range_it == ver_range_map.end())
1059   Объявляет — std::stringstream err;
1060   Операция — err << "Trying to register schema with name " << op_name << " (domain: " << op_domain << " version: " << ver << ") from file " << op_schema.file() << " line " << op_schema.line() << ", but its domain is not" << " known by the checker." << std::endl
1064   Вызывает fail_schema(err.str())
1066 Объявляет — auto lower_bound_incl = ver_range_it->second.first;
1067 Объявляет — auto upper_bound_incl = ver_range_it->second.second;
1068 Если (!(lower_bound_incl <= ver && upper_bound_incl >= ver))
1069   Объявляет — std::stringstream err;
1070   Операция — err << "Trying to register schema with name " << op_name << " (domain: " << op_domain << " version: " << ver << ") from file " << op_schema.file() << " line " << op_schema.line() << ", but its version is not " << "in the inclusive range [" << lower_bound_incl << ", " << upper_bound_incl << "] (usually, this means you " << "bumped the operator version but " << "forgot to update the version range in DomainToVersionRange " << "in onnx/defs/schema.h)." << std::endl
1077   Вызывает fail_schema(err.str())
1080 Вызывает m[op_name][op_domain].insert(std::pair<int, OpSchema&&>(ver, std::move(op_schema)))
```

<a id="sym-285554"></a>

## ONNX_NAMESPACE::OpSchemaRegistry::OpSchemaRegisterOnce::OpSchemaRegisterOnce::__anonc11e0e540302

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 1083 · function

```
ONNX_NAMESPACE::OpSchemaRegistry::OpSchemaRegisterOnce::OpSchemaRegisterOnce::__anonc11e0e540302()
```

Лямбда AST · строки 1083–1083

```
1083 Захват лямбды — [&]
1083 Операция — std::cerr << "Schema error: " << e.what() << std::endl
```

<a id="sym-285555"></a>

## ONNX_NAMESPACE::OpSchemaRegistry::Schema

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 1090 · function

```
const OpSchema * ONNX_NAMESPACE::OpSchemaRegistry::Schema(const std::string & key,const std::string & domain=ONNX_DOMAIN)
```

AST · строки 1090–1097

```
1091 Объявляет — auto& m = map();
1092 Если (m.count(key) && m[key].count(domain))
1093   Возвращает &m[key][domain].rbegin()->second
1094 Иначе
1095   Возвращает nullptr
```

<a id="sym-285556"></a>

## ONNX_NAMESPACE::OpSchemaRegistry::Schema

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 1103 · function

```
const OpSchema * ONNX_NAMESPACE::OpSchemaRegistry::Schema(const std::string & key,const int maxInclusiveVersion,const std::string & domain=ONNX_DOMAIN)
```

AST · строки 1103–1122

```
1104 Объявляет — auto& m = map();
1105 Если (m.count(key) && m[key].count(domain))
1106   Объявляет — auto pos = m[key][domain].lower_bound(maxInclusiveVersion);
1107   Если (m[key][domain].begin() == pos && pos->first > maxInclusiveVersion)
1109     Возвращает nullptr
1111   Если (m[key][domain].end() == pos || pos->first > maxInclusiveVersion)
1114     Операция — pos--
1118   Возвращает &(pos->second)
1119 Иначе
1120   Возвращает nullptr
```

<a id="sym-285557"></a>

## ONNX_NAMESPACE::OpSchemaRegistry::Instance

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 1124 · prototype

```
OpSchemaRegistry * ONNX_NAMESPACE::OpSchemaRegistry::Instance()
```

Реализация для этой записи пока не установлена.

<a id="sym-285558"></a>

## ONNX_NAMESPACE::OpSchemaRegistry::GetSchema

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 1126 · function

```
const OpSchema * ONNX_NAMESPACE::OpSchemaRegistry::GetSchema(const std::string & key,const int maxInclusiveVersion,const std::string & domain=ONNX_DOMAIN) const
```

Возвращает результат Schema с аргументами key, maxInclusiveVersion, domain. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1126–1131

```
1130 Возвращает Schema(key, maxInclusiveVersion, domain)
```

<a id="sym-285559"></a>

## ONNX_NAMESPACE::OpSchemaRegistry::SetLoadedSchemaVersion

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 1132 · function

```
void ONNX_NAMESPACE::OpSchemaRegistry::SetLoadedSchemaVersion(int target_version)
```

Выполняет присваивание loaded_schema_version из target_version. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1132–1134

```
1133 Записывает в loaded_schema_version значение target_version
```

<a id="sym-285560"></a>

## ONNX_NAMESPACE::OpSchemaRegistry::GetLoadedSchemaVersion

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 1135 · function

```
int ONNX_NAMESPACE::OpSchemaRegistry::GetLoadedSchemaVersion()
```

AST · строки 1135–1137

```
1136 Возвращает loaded_schema_version
```

<a id="sym-285561"></a>

## ONNX_NAMESPACE::OpSchemaRegistry::OpSchemaRegistry

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 1142 · prototype

```
ONNX_NAMESPACE::OpSchemaRegistry::OpSchemaRegistry()
```

Явное объявление · строки 1142–1142

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-285562"></a>

## ONNX_NAMESPACE::OpSchemaRegistry::GetMapWithoutEnsuringRegistration

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 1154 · prototype

```
OpName_Domain_Version_Schema_Map & ONNX_NAMESPACE::OpSchemaRegistry::GetMapWithoutEnsuringRegistration()
```

Комментарий исходника

```
@brief Returns the underlying string to OpSchema map.

You should not manually manipulate the map object returned. Instead, use
the macros defined such as ONNX_OPERATOR_SET_SCHEMA to register your
operator schema.

We wrap it inside a function to avoid the static initialization order
fiasco.
```

<a id="sym-285563"></a>

## ONNX_NAMESPACE::OpSchemaRegistry::map

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 1155 · prototype

```
OpName_Domain_Version_Schema_Map & ONNX_NAMESPACE::OpSchemaRegistry::map()
```

Реализация для этой записи пока не установлена.

<a id="sym-285564"></a>

## ONNX_NAMESPACE::OpSchemaRegistry::get_all_schemas_with_history

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 1159 · function

```
const std::vector<OpSchema> ONNX_NAMESPACE::OpSchemaRegistry::get_all_schemas_with_history()
```

AST · строки 1159–1169

```
1160 Объявляет — std::vector<OpSchema> r;
1161 Перебор — for (auto& x : map())
1162   Перебор — for (auto& y : x.second)
1163     Перебор — for (auto& z : y.second)
1164       Вызывает r.emplace_back(z.second)
1168 Возвращает r
```

<a id="sym-285565"></a>

## ONNX_NAMESPACE::OpSchemaRegistry::get_all_schemas

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 1171 · function

```
const std::vector<OpSchema> ONNX_NAMESPACE::OpSchemaRegistry::get_all_schemas()
```

AST · строки 1171–1180

```
1172 Объявляет — std::vector<OpSchema> r;
1173 Перебор — for (auto& x : map())
1174   Перебор — for (auto& y : x.second)
1175     Объявляет — auto& version2schema = y.second;
1176     Вызывает r.emplace_back(version2schema.rbegin()->second)
1179 Возвращает r
```

<a id="sym-285566"></a>

## ONNX_NAMESPACE::RegisterSchema

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 1183 · prototype

```
void ONNX_NAMESPACE::RegisterSchema(OpSchema schema,int opset_version_to_load=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-285567"></a>

## ONNX_NAMESPACE::RegisterOpSetSchema

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 1188 · function

```
void ONNX_NAMESPACE::RegisterOpSetSchema(int opset_version_to_load=0)
```

AST · строки 1188–1190

```
1189 Вызывает T::ForEachSchema([opset_version_to_load](OpSchema&& schema) { RegisterSchema(schema, opset_version_to_load); })
```

<a id="sym-285568"></a>

## ONNX_NAMESPACE::RegisterOpSetSchema::__anonc11e0e540402

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 1189 · function

```
ONNX_NAMESPACE::RegisterOpSetSchema::__anonc11e0e540402(OpSchema&& schema)
```

Лямбда AST · строки 1189–1189

```
1189 Захват лямбды — [opset_version_to_load]
1189 Вызывает RegisterSchema(schema, opset_version_to_load)
```

<a id="sym-285569"></a>

## ONNX_NAMESPACE::GetOpSchema

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 1196 · prototype

```
OpSchema ONNX_NAMESPACE::GetOpSchema()
```

Комментарий исходника

```
Forward declaration for the non-specialized GetOpSchema method.  This
enforces a consistent signature on functions that query individual schema,
which are defined as specializations of this function.
```

<a id="sym-285570"></a>

## ONNX_NAMESPACE::DbgOperatorSetTracker::Instance

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 1231 · prototype

```
DbgOperatorSetTracker & ONNX_NAMESPACE::DbgOperatorSetTracker::Instance()
```

Реализация для этой записи пока не установлена.

<a id="sym-285571"></a>

## ONNX_NAMESPACE::DbgOperatorSetTracker::IncrementCount

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 1233 · function

```
size_t ONNX_NAMESPACE::DbgOperatorSetTracker::IncrementCount()
```

AST · строки 1233–1235

```
1234 Возвращает ++count_
```

<a id="sym-285572"></a>

## ONNX_NAMESPACE::DbgOperatorSetTracker::GetCount

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 1237 · function

```
size_t ONNX_NAMESPACE::DbgOperatorSetTracker::GetCount() const
```

AST · строки 1237–1239

```
1238 Возвращает count_
```

<a id="sym-285573"></a>

## ONNX_NAMESPACE::ReplaceAll

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 1254 · prototype

```
size_t ONNX_NAMESPACE::ReplaceAll(std::string & s,const char * from,const char * to)
```

Комментарий исходника

```
Helper function
```

<a id="sym-285574"></a>

## ONNX_NAMESPACE::ReplaceAll

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 1270 · prototype

```
size_t ONNX_NAMESPACE::ReplaceAll(std::string & s,const char * from,const char * to)
```

Комментарий исходника

```
Helper function
```

<a id="sym-285575"></a>

## ONNX_NAMESPACE::GenerateOptionalArgumentsDoc

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 1272 · function

```
std::string ONNX_NAMESPACE::GenerateOptionalArgumentsDoc()
```

AST · строки 1272–1279

```
1273 Возвращает "This operator has **optional** inputs/outputs. " "See [the doc](IR.md) for more details about the representation of " "optional arguments. An empty string may be used in the place of " "an actual argument's name to indicate a missing argument. " "Trailing optional arguments (those not followed by an argument " "that is present) may also be simply omitted.\n"
```

<a id="sym-285576"></a>

## ONNX_NAMESPACE::GenerateBroadcastingDocMul

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 1281 · function

```
std::string ONNX_NAMESPACE::GenerateBroadcastingDocMul()
```

AST · строки 1281–1284

```
1282 Возвращает "This operator supports **multidirectional (i.e., Numpy-style) broadcasting**;" " for more details please check [the doc](Broadcasting.md)."
```

<a id="sym-285577"></a>

## ONNX_NAMESPACE::GenerateBroadcastingDocUni

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/schema.h, строка 1286 · function

```
std::string ONNX_NAMESPACE::GenerateBroadcastingDocUni(const char * from,const char * to)
```

AST · строки 1286–1292

```
1287 Объявляет — std::string ret = "This operator supports **unidirectional broadcasting** (";
1288 Записывает в ret значение ret + from + " should be unidirectional broadcastable to " + to + ");" " for more details please check [the doc](Broadcasting.md)."
1291 Возвращает ret
```

<a id="sym-285578"></a>

## ONNX_NAMESPACE::ShapeInferenceOptions::ShapeInferenceOptions

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/shape_inference.h, строка 26 · function

```
ONNX_NAMESPACE::ShapeInferenceOptions::ShapeInferenceOptions(bool check_type_val=false,int strict_mode_val=0,bool data_prop_val=false)
```

AST · строки 26–27

```
27 Инициализирует — : check_type(check_type_val), error_mode(strict_mode_val), enable_data_propagation(data_prop_val)
27 Пустое тело функции.
```

<a id="sym-285579"></a>

## ONNX_NAMESPACE::SymbolTable::addFromGraph

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/shape_inference.h, строка 34 · prototype

```
void ONNX_NAMESPACE::SymbolTable::addFromGraph(const GraphProto & g)
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-285580"></a>

## ONNX_NAMESPACE::SymbolTable::createNew

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/shape_inference.h, строка 36 · prototype

```
std::string ONNX_NAMESPACE::SymbolTable::createNew(const std::string & symbol_prefix)
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-285581"></a>

## ONNX_NAMESPACE::SymbolTable::~SymbolTable

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/shape_inference.h, строка 37 · prototype

```
ONNX_NAMESPACE::SymbolTable::~SymbolTable()
```

Явное объявление · строки 37–37

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-285582"></a>

## ONNX_NAMESPACE::GraphInferencer::doInferencing

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/shape_inference.h, строка 44 · prototype

```
std::vector<const TypeProto * > ONNX_NAMESPACE::GraphInferencer::doInferencing(const std::vector<const TypeProto * > & inputTypes,const std::vector<const TensorProto * > & inputData)
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-285583"></a>

## ONNX_NAMESPACE::GraphInferencer::~GraphInferencer

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/shape_inference.h, строка 47 · prototype

```
ONNX_NAMESPACE::GraphInferencer::~GraphInferencer()
```

Явное объявление · строки 47–47

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-285584"></a>

## ONNX_NAMESPACE::InferenceError::InferenceError

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/shape_inference.h, строка 56 · function

```
ONNX_NAMESPACE::InferenceError::InferenceError(const std::string & message)
```

AST · строки 56–56

```
56 Инициализирует — : std::runtime_error(message)
56 Пустое тело функции.
```

<a id="sym-285585"></a>

## ONNX_NAMESPACE::InferenceError::what

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/shape_inference.h, строка 58 · function

```
const char * ONNX_NAMESPACE::InferenceError::what() const
```

AST · строки 58–63

```
59 Если (!expanded_message_.empty())
60   Возвращает expanded_message_.c_str()
62 Возвращает std::runtime_error::what()
```

<a id="sym-285586"></a>

## ONNX_NAMESPACE::InferenceError::AppendContext

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/shape_inference.h, строка 65 · function

```
void ONNX_NAMESPACE::InferenceError::AppendContext(const std::string & context)
```

AST · строки 65–67

```
66 Записывает в expanded_message_ значение ONNX_NAMESPACE::MakeString(std::runtime_error::what(), "\n\n==> Context: ", context)
```

<a id="sym-285587"></a>

## ONNX_NAMESPACE::InferenceContext::getAttribute

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/shape_inference.h, строка 80 · prototype

```
const AttributeProto * ONNX_NAMESPACE::InferenceContext::getAttribute(const std::string & name) const
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-285588"></a>

## ONNX_NAMESPACE::InferenceContext::getNumInputs

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/shape_inference.h, строка 81 · prototype

```
size_t ONNX_NAMESPACE::InferenceContext::getNumInputs() const
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-285589"></a>

## ONNX_NAMESPACE::InferenceContext::getInputType

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/shape_inference.h, строка 82 · prototype

```
const TypeProto * ONNX_NAMESPACE::InferenceContext::getInputType(size_t index) const
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-285590"></a>

## ONNX_NAMESPACE::InferenceContext::hasInput

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/shape_inference.h, строка 83 · function

```
bool ONNX_NAMESPACE::InferenceContext::hasInput(size_t index) const
```

AST · строки 83–91

```
90 Возвращает ((index < getNumInputs()) && (getInputType(index) != nullptr))
```

<a id="sym-285591"></a>

## ONNX_NAMESPACE::InferenceContext::getInputData

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/shape_inference.h, строка 92 · prototype

```
const TensorProto * ONNX_NAMESPACE::InferenceContext::getInputData(size_t index) const
```

Явное объявление · строки 92–92

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-285592"></a>

## ONNX_NAMESPACE::InferenceContext::getNumOutputs

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/shape_inference.h, строка 93 · prototype

```
size_t ONNX_NAMESPACE::InferenceContext::getNumOutputs() const
```

Явное объявление · строки 93–93

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-285593"></a>

## ONNX_NAMESPACE::InferenceContext::getOutputType

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/shape_inference.h, строка 94 · prototype

```
TypeProto * ONNX_NAMESPACE::InferenceContext::getOutputType(size_t index)
```

Явное объявление · строки 94–94

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-285594"></a>

## ONNX_NAMESPACE::InferenceContext::getGraphAttributeInferencer

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/shape_inference.h, строка 95 · prototype

```
GraphInferencer * ONNX_NAMESPACE::InferenceContext::getGraphAttributeInferencer(const std::string & attribute_name)
```

Явное объявление · строки 95–95

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-285595"></a>

## ONNX_NAMESPACE::InferenceContext::~InferenceContext

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/shape_inference.h, строка 96 · function

```
ONNX_NAMESPACE::InferenceContext::~InferenceContext()
```

AST · строки 96–96

```
96 Пустое тело функции.
```

<a id="sym-285596"></a>

## ONNX_NAMESPACE::InferenceContext::getInputSparseData

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/shape_inference.h, строка 97 · prototype

```
const SparseTensorProto * ONNX_NAMESPACE::InferenceContext::getInputSparseData(size_t index) const
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-285597"></a>

## ONNX_NAMESPACE::InferenceContext::getSymbolicInput

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/shape_inference.h, строка 99 · prototype

```
const TensorShapeProto * ONNX_NAMESPACE::InferenceContext::getSymbolicInput(size_t index) const
```

Явное объявление · строки 99–99

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-285598"></a>

## ONNX_NAMESPACE::DataPropagationContext::getAttribute

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/shape_inference.h, строка 114 · prototype

```
const AttributeProto * ONNX_NAMESPACE::DataPropagationContext::getAttribute(const std::string & name) const
```

Явное объявление · строки 114–114

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-285599"></a>

## ONNX_NAMESPACE::DataPropagationContext::getNumInputs

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/shape_inference.h, строка 115 · prototype

```
size_t ONNX_NAMESPACE::DataPropagationContext::getNumInputs() const
```

Явное объявление · строки 115–115

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-285600"></a>

## ONNX_NAMESPACE::DataPropagationContext::getInputType

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/shape_inference.h, строка 116 · prototype

```
const TypeProto * ONNX_NAMESPACE::DataPropagationContext::getInputType(size_t index) const
```

Явное объявление · строки 116–116

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-285601"></a>

## ONNX_NAMESPACE::DataPropagationContext::getNumOutputs

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/shape_inference.h, строка 117 · prototype

```
size_t ONNX_NAMESPACE::DataPropagationContext::getNumOutputs() const
```

Явное объявление · строки 117–117

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-285602"></a>

## ONNX_NAMESPACE::DataPropagationContext::getOutputType

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/shape_inference.h, строка 118 · prototype

```
const TypeProto * ONNX_NAMESPACE::DataPropagationContext::getOutputType(size_t index) const
```

Явное объявление · строки 118–118

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-285603"></a>

## ONNX_NAMESPACE::DataPropagationContext::~DataPropagationContext

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/shape_inference.h, строка 119 · function

```
ONNX_NAMESPACE::DataPropagationContext::~DataPropagationContext()
```

AST · строки 119–119

```
119 Пустое тело функции.
```

<a id="sym-285604"></a>

## ONNX_NAMESPACE::DataPropagationContext::getInputData

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/shape_inference.h, строка 120 · prototype

```
const TensorShapeProto * ONNX_NAMESPACE::DataPropagationContext::getInputData(size_t index)
```

Явное объявление · строки 120–120

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-285605"></a>

## ONNX_NAMESPACE::DataPropagationContext::addOutputData

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/shape_inference.h, строка 121 · prototype

```
void ONNX_NAMESPACE::DataPropagationContext::addOutputData(size_t index,TensorShapeProto && tp)
```

Явное объявление · строки 121–121

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-285606"></a>

## ONNX_NAMESPACE::dummyInferenceFunction

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/shape_inference.h, строка 129 · function

```
void ONNX_NAMESPACE::dummyInferenceFunction(InferenceContext &)
```

Границы Ctags · строки 129–129

```
129 Пустое тело функции.
```

<a id="sym-285607"></a>

## ONNX_NAMESPACE::dummyDataPropagationFunction

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/shape_inference.h, строка 132 · function

```
void ONNX_NAMESPACE::dummyDataPropagationFunction(DataPropagationContext &)
```

Границы Ctags · строки 132–132

```
132 Пустое тело функции.
```

<a id="sym-285608"></a>

## ONNX_NAMESPACE::getRepeatedAttribute

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/shape_inference.h, строка 135 · function

```
bool ONNX_NAMESPACE::getRepeatedAttribute(InferenceContext & ctx,std::string attr_name,std::vector<T> & values)
```

AST · строки 135–143

```
136 Объявляет — const auto* attr = ctx.getAttribute(attr_name);
137 Если (attr)
138   Записывает в values значение RetrieveValues<T>(*attr)
139   Возвращает true
140 Иначе
141   Возвращает false
```

<a id="sym-285609"></a>

## ONNX_NAMESPACE::getAttribute

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/shape_inference.h, строка 145 · function

```
int64_t ONNX_NAMESPACE::getAttribute(InferenceContext & ctx,const std::string & attributeName,int64_t defaultValue)
```

AST · строки 145–150

```
146 Объявляет — auto attr_proto = ctx.getAttribute(attributeName);
147 Если ((nullptr != attr_proto) && attr_proto->has_i())
148   Возвращает attr_proto->i()
149 Возвращает defaultValue
```

<a id="sym-285610"></a>

## ONNX_NAMESPACE::getAttribute

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/shape_inference.h, строка 152 · function

```
int64_t ONNX_NAMESPACE::getAttribute(DataPropagationContext & ctx,const std::string & attributeName,int64_t defaultValue)
```

AST · строки 152–157

```
153 Объявляет — auto attr_proto = ctx.getAttribute(attributeName);
154 Если ((nullptr != attr_proto) && attr_proto->has_i())
155   Возвращает attr_proto->i()
156 Возвращает defaultValue
```

<a id="sym-285611"></a>

## ONNX_NAMESPACE::getAttribute

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/shape_inference.h, строка 160 · function

```
std::string ONNX_NAMESPACE::getAttribute(InferenceContext & ctx,const std::string & attributeName,const std::string & defaultValue)
```

AST · строки 160–165

```
161 Объявляет — auto attr_proto = ctx.getAttribute(attributeName);
162 Если ((nullptr != attr_proto) && attr_proto->has_s())
163   Возвращает attr_proto->s()
164 Возвращает defaultValue
```

<a id="sym-285612"></a>

## ONNX_NAMESPACE::operator *

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/shape_inference.h, строка 167 · function

```
TensorShapeProto::Dimension ONNX_NAMESPACE::operator *(TensorShapeProto::Dimension dim1,TensorShapeProto::Dimension dim2)
```

AST · строки 167–177

```
168 Объявляет — TensorShapeProto::Dimension result;
169 Если (dim1.has_dim_value() && dim2.has_dim_value())
170   Вызывает result.set_dim_value(dim1.dim_value() * dim2.dim_value())
171 Иначе
171   Если (dim1.has_dim_value() && (dim1.dim_value() == 1))
172     Возвращает dim2
173   Иначе
173     Если (dim2.has_dim_value() && (dim2.dim_value() == 1))
174       Возвращает dim1
176 Возвращает result
```

<a id="sym-285613"></a>

## ONNX_NAMESPACE::operator *

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/shape_inference.h, строка 179 · function

```
TensorShapeProto::Dimension ONNX_NAMESPACE::operator *(TensorShapeProto::Dimension dim1,int64_t dim2)
```

AST · строки 179–187

```
180 Объявляет — TensorShapeProto::Dimension result;
181 Если (dim1.has_dim_value())
182   Вызывает result.set_dim_value(dim1.dim_value() * dim2)
183 Иначе
183   Если (dim2 == 1)
184     Возвращает dim1
186 Возвращает result
```

<a id="sym-285614"></a>

## ONNX_NAMESPACE::operator /

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/shape_inference.h, строка 189 · function

```
TensorShapeProto::Dimension ONNX_NAMESPACE::operator /(TensorShapeProto::Dimension dim1,int64_t dim2)
```

AST · строки 189–197

```
190 Объявляет — TensorShapeProto::Dimension result;
191 Если (dim1.has_dim_value())
192   Вызывает result.set_dim_value(dim1.dim_value() / dim2)
193 Иначе
193   Если (dim2 == 1)
194     Возвращает dim1
196 Возвращает result
```

<a id="sym-285615"></a>

## ONNX_NAMESPACE::multiplyDims

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/shape_inference.h, строка 202 · function

```
TensorShapeProto::Dimension ONNX_NAMESPACE::multiplyDims(const TensorShapeProto & shape,int from,int upto_exclusive)
```

AST · строки 202–209

```
203 Объявляет — TensorShapeProto::Dimension dim;
204 Вызывает dim.set_dim_value(1)
205 Цикл — for (int i = from; i < upto_exclusive; ++i)
206   Записывает в dim значение dim * shape.dim(i)
208 Возвращает dim
```

<a id="sym-285616"></a>

## ONNX_NAMESPACE::getTensorElementType

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/shape_inference.h, строка 211 · function

```
int32_t ONNX_NAMESPACE::getTensorElementType(const TypeProto & type)
```

AST · строки 211–220

```
212 Объявляет — int32_t result = TensorProto::UNDEFINED;
213 Объявляет — const auto value_case = type.value_case();
214 Если (value_case == TypeProto::kTensorType)
215   Записывает в result значение type.tensor_type().elem_type()
216 Иначе
216   Если (value_case == TypeProto::kSparseTensorType)
217     Записывает в result значение type.sparse_tensor_type().elem_type()
219 Возвращает result
```

<a id="sym-285617"></a>

## ONNX_NAMESPACE::setTensorElementType

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/shape_inference.h, строка 222 · function

```
void ONNX_NAMESPACE::setTensorElementType(int32_t elem_type,TypeProto::ValueCase value_case,TypeProto & type)
```

AST · строки 222–228

```
223 Если (value_case == TypeProto::kTensorType)
224   Вызывает type.mutable_tensor_type()->set_elem_type(elem_type)
225 Иначе
225   Если (value_case == TypeProto::kSparseTensorType)
226     Вызывает type.mutable_sparse_tensor_type()->set_elem_type(elem_type)
```

<a id="sym-285618"></a>

## ONNX_NAMESPACE::propagateElemTypeWithValidation

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/shape_inference.h, строка 230 · prototype

```
void ONNX_NAMESPACE::propagateElemTypeWithValidation(const TypeProto * input_type,TypeProto * output_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-285619"></a>

## ONNX_NAMESPACE::propagateElemTypeFromInputToOutput

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/shape_inference.h, строка 232 · prototype

```
void ONNX_NAMESPACE::propagateElemTypeFromInputToOutput(InferenceContext & ctx,size_t inputIndex,size_t outputIndex)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 408](symbols-0286.md#sym-285632)

<a id="sym-285620"></a>

## ONNX_NAMESPACE::propagateElemTypeFromTensorInputToOutput

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/shape_inference.h, строка 234 · prototype

```
void ONNX_NAMESPACE::propagateElemTypeFromTensorInputToOutput(InferenceContext & ctx,size_t inputIndex,size_t outputIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-285621"></a>

## ONNX_NAMESPACE::propagateElemTypeFromDtypeToOutput

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/shape_inference.h, строка 236 · function

```
void ONNX_NAMESPACE::propagateElemTypeFromDtypeToOutput(InferenceContext & ctx,const int data_type,size_t outputIndex,TypeProto::ValueCase expected_value_case)
```

AST · строки 236–251

```
241 Объявляет — const auto attribute_tensor_datatype = data_type;
242 Объявляет — auto output_type = ctx.getOutputType(outputIndex);
243 Объявляет — const auto output_value_case = output_type->value_case();
244 Если (output_value_case == TypeProto::VALUE_NOT_SET || output_value_case == expected_value_case)
245   Вызывает setTensorElementType(attribute_tensor_datatype, expected_value_case, *output_type)
246 Иначе
248   Вызывает fail_type_inference( "Output ", outputIndex, " expected to have: ", expected_value_case, " or UNDEFINED. Got: ", output_value_case)
```

<a id="sym-285622"></a>

## ONNX_NAMESPACE::propagateElemTypeFromDtypeToOutput

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/shape_inference.h, строка 253 · function

```
void ONNX_NAMESPACE::propagateElemTypeFromDtypeToOutput(InferenceContext & ctx,const int data_type,size_t outputIndex)
```

Передаёт управление propagateElemTypeFromDtypeToOutput с аргументами ctx, data_type, outputIndex, TypeProto::kTensorType. Сам вызов записан как отдельная инструкция.

AST · строки 253–255

```
254 Вызывает propagateElemTypeFromDtypeToOutput(ctx, data_type, outputIndex, TypeProto::kTensorType)
```

<a id="sym-285623"></a>

## ONNX_NAMESPACE::propagateElemTypeFromDtypeToOutput

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/shape_inference.h, строка 257 · function

```
void ONNX_NAMESPACE::propagateElemTypeFromDtypeToOutput(InferenceContext & ctx,const AttributeProto * attr,size_t outputIndex)
```

AST · строки 257–278

```
258 Объявляет — int32_t data_type = TensorProto::UNDEFINED;
259 Объявляет — TypeProto::ValueCase expected_value_case = TypeProto::VALUE_NOT_SET;
260 Объявляет — const auto attr_type = attr->type();
261 Если (attr_type == AttributeProto::TENSOR)
262   Если (attr->t().dims().size() != 1)
263     Вызывает fail_type_inference("Attribute expected to have a one-dim tensor")
265   Записывает в data_type значение attr->t().data_type()
266   Записывает в expected_value_case значение TypeProto::kTensorType
267 Иначе
267   Если (attr_type == AttributeProto::SPARSE_TENSOR)
268     Если (attr->sparse_tensor().dims().size() != 1)
269       Вызывает fail_type_inference("Attribute expected to have a one-dim sparse tensor")
271     Записывает в data_type значение attr->sparse_tensor().values().data_type()
272     Записывает в expected_value_case значение TypeProto::kSparseTensorType
273   Иначе
274     Вызывает fail_type_inference("Attribute expected to have tensor or sparse tensor type")
277 Вызывает propagateElemTypeFromDtypeToOutput(ctx, data_type, outputIndex, expected_value_case)
```

<a id="sym-285624"></a>

## ONNX_NAMESPACE::hasShape

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/shape_inference.h, строка 280 · function

```
bool ONNX_NAMESPACE::hasShape(const TypeProto & type)
```

AST · строки 280–291

```
281 Если (type.has_tensor_type())
282   Возвращает type.tensor_type().has_shape()
283 Иначе
283   Если (type.has_sparse_tensor_type())
284     Возвращает type.sparse_tensor_type().has_shape()
285   Иначе
285     Если (type.has_sequence_type() && type.sequence_type().has_elem_type())
286       Возвращает hasShape(type.sequence_type().elem_type())
287     Иначе
287       Если (type.has_optional_type() && type.optional_type().has_elem_type())
288         Возвращает hasShape(type.optional_type().elem_type())
290 Возвращает false
```

<a id="sym-285625"></a>

## ONNX_NAMESPACE::hasInputShape

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/shape_inference.h, строка 294 · function

```
bool ONNX_NAMESPACE::hasInputShape(Context & ctx,size_t n)
```

AST · строки 294–296

```
295 Возвращает ctx.getNumInputs() > static_cast<size_t>(n) && ctx.getInputType(n) && hasShape(*ctx.getInputType(n))
```

<a id="sym-285626"></a>

## ONNX_NAMESPACE::hasNInputShapes

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/shape_inference.h, строка 299 · function

```
bool ONNX_NAMESPACE::hasNInputShapes(Context & ctx,size_t n)
```

AST · строки 299–306

```
300 Цикл — for (size_t i = 0; i < n; i++)
301   Если (!hasInputShape(ctx, i))
302     Возвращает false
305 Возвращает true
```

<a id="sym-285627"></a>

## ONNX_NAMESPACE::getInputShape

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/shape_inference.h, строка 308 · function

```
const TensorShapeProto & ONNX_NAMESPACE::getInputShape(InferenceContext & ctx,size_t n)
```

Границы Ctags · строки 308–319

```
309 Объявляет — const auto* input_type = ctx.getInputType(n);
310 Объявляет — const auto value_case = input_type->value_case();
311 Если (value_case != TypeProto::kTensorType && value_case != TypeProto::kSparseTensorType)
312   Вызывает fail_type_inference("Attribute expected to have tensor or sparse tensor type")
314 Если (value_case == TypeProto::kTensorType)
315   Возвращает input_type->tensor_type().shape()
316 Иначе
317   Возвращает input_type->sparse_tensor_type().shape()
```

<a id="sym-285628"></a>

## ONNX_NAMESPACE::getOptionalInputShape

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/shape_inference.h, строка 321 · function

```
const TensorShapeProto * ONNX_NAMESPACE::getOptionalInputShape(InferenceContext & ctx,size_t n)
```

AST · строки 321–337

```
322 Объявляет — const auto* input_type = ctx.getInputType(n);
324 Если (input_type == nullptr)
325   Возвращает nullptr
328 Объявляет — const auto value_case = input_type->value_case();
329 Если (value_case != TypeProto::kTensorType && value_case != TypeProto::kSparseTensorType)
330   Вызывает fail_type_inference("Attribute expected to have tensor or sparse tensor type")
332 Если (value_case == TypeProto::kTensorType)
333   Возвращает &input_type->tensor_type().shape()
334 Иначе
335   Возвращает &input_type->sparse_tensor_type().shape()
```

<a id="sym-285629"></a>

## ONNX_NAMESPACE::appendSingleDimCopiedFromInputTypeToOutputType

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/shape_inference.h, строка 340 · function

```
void ONNX_NAMESPACE::appendSingleDimCopiedFromInputTypeToOutputType(InferenceContext & ctx,size_t inputIndex,size_t outputIndex,size_t fromDimIndex)
```

AST · строки 340–370

```
345 Объявляет — auto output_type = ctx.getOutputType(outputIndex);
346 Объявляет — const auto output_value_case = output_type->value_case();
347 Объявляет — auto input_type = ctx.getInputType(inputIndex);
348 Объявляет — const auto input_value_case = input_type->value_case();
349 Если (output_value_case != input_value_case)
350   Вызывает fail_type_inference( "Input: ", inputIndex, " type: ", input_value_case, " does not match type of output: ", outputIndex, "type: ", output_value_case)
360 Если (TypeProto::kTensorType == input_value_case)
361   Объявляет — auto* dim = output_type->mutable_tensor_type()->mutable_shape()->add_dim();
362   Записывает в *dim значение input_type->tensor_type().shape().dim(static_cast<int>(fromDimIndex))
363 Иначе
363   Если (TypeProto::kSparseTensorType == input_value_case)
364     Объявляет — auto* dim = output_type->mutable_sparse_tensor_type()->mutable_shape()->add_dim();
365     Записывает в *dim значение input_type->sparse_tensor_type().shape().dim(static_cast<int>(fromDimIndex))
366   Иначе
367     Вызывает fail_type_inference( "Input ", inputIndex, " and Output ", outputIndex, " expected to have tensor or sparse tensor type")
```

<a id="sym-285630"></a>

## ONNX_NAMESPACE::propagateShape

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/shape_inference.h, строка 372 · function

```
void ONNX_NAMESPACE::propagateShape(const TypeProto * from_type,TypeProto * to_type)
```

AST · строки 372–398

```
373 Объявляет — const auto from_type_case = from_type->value_case();
374 Объявляет — const auto to_type_case = to_type->value_case();
375 Если (from_type_case != to_type_case)
376   Вызывает fail_shape_inference("Mismatch between source and target type. Source=", from_type_case, " Target=", to_type_case)
379 Если (TypeProto::kTensorType == from_type_case || TypeProto::kSparseTensorType == from_type_case)
382   Если (hasShape(*from_type))
383     Если (TypeProto::kTensorType == from_type_case)
384       Записывает в *to_type->mutable_tensor_type()->mutable_shape() значение from_type->tensor_type().shape()
385     Иначе
386       Записывает в *to_type->mutable_sparse_tensor_type()->mutable_shape() значение from_type->sparse_tensor_type().shape()
389 Иначе
389   Если (TypeProto::kSequenceType == from_type_case)
390     Вызывает propagateShape(&from_type->sequence_type().elem_type(), to_type->mutable_sequence_type()->mutable_elem_type())
391   Иначе
391     Если (TypeProto::kOptionalType == from_type_case)
392       Вызывает propagateShape(&from_type->optional_type().elem_type(), to_type->mutable_optional_type()->mutable_elem_type())
393     Иначе
393       Если (TypeProto::kMapType == from_type_case)
394         Вызывает propagateShape(&from_type->map_type().value_type(), to_type->mutable_map_type()->mutable_value_type())
395       Иначе
396         Вызывает fail_shape_inference("Unsupported Source/Target type=", from_type_case)
```

<a id="sym-285631"></a>

## ONNX_NAMESPACE::propagateShapeFromInputToOutput

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/shape_inference.h, строка 400 · function

```
void ONNX_NAMESPACE::propagateShapeFromInputToOutput(InferenceContext & ctx,size_t inputIndex,size_t outputIndex)
```

AST · строки 400–405

```
401 Объявляет — auto output_type = ctx.getOutputType(outputIndex);
402 Объявляет — auto input_type = ctx.getInputType(inputIndex);
404 Вызывает propagateShape(input_type, output_type)
```

<a id="sym-285632"></a>

## ONNX_NAMESPACE::propagateShapeAndTypeFromFirstInput

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/shape_inference.h, строка 407 · function

```
void ONNX_NAMESPACE::propagateShapeAndTypeFromFirstInput(InferenceContext & ctx)
```

AST · строки 407–413

```
408 Вызывает propagateElemTypeFromInputToOutput(ctx, 0, 0)
409 Если (!hasNInputShapes(ctx, 1))
410   Завершает вызов без значения
412 Вызывает propagateShapeFromInputToOutput(ctx, 0, 0)
```

<a id="sym-285633"></a>

## ONNX_NAMESPACE::updateOutputElemType

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/shape_inference.h, строка 416 · function

```
void ONNX_NAMESPACE::updateOutputElemType(InferenceContext & ctx,size_t outputIndex,int32_t elemType,TypeProto::ValueCase expected_type)
```

AST · строки 416–427

```
417 Объявляет — auto output_type = ctx.getOutputType(outputIndex);
418 Если (output_type == nullptr)
419   Вызывает fail_type_inference("Output ", outputIndex, " is null")
421 Если (output_type->value_case() == expected_type || output_type->value_case() == TypeProto::VALUE_NOT_SET)
422   Вызывает setTensorElementType(elemType, expected_type, *output_type)
423 Иначе
425   Вызывает fail_type_inference("Output ", outputIndex, " expected to have tensor or sparse tensor type: ", expected_type)
```

<a id="sym-285634"></a>

## ONNX_NAMESPACE::updateOutputElemType

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/shape_inference.h, строка 429 · function

```
void ONNX_NAMESPACE::updateOutputElemType(InferenceContext & ctx,size_t outputIndex,int32_t elemType)
```

Передаёт управление updateOutputElemType с аргументами ctx, outputIndex, elemType, TypeProto::kTensorType. Сам вызов записан как отдельная инструкция.

AST · строки 429–431

```
430 Вызывает updateOutputElemType(ctx, outputIndex, elemType, TypeProto::kTensorType)
```

<a id="sym-285635"></a>

## ONNX_NAMESPACE::propagateElemTypeFromAttributeToOutput

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/shape_inference.h, строка 435 · function

```
void ONNX_NAMESPACE::propagateElemTypeFromAttributeToOutput(InferenceContext & ctx,const std::string & attributeName,size_t outputIndex,TypeProto::ValueCase expected_type,TensorProto_DataType default_value=TensorProto::UNDEFINED)
```

AST · строки 435–459

```
441 Объявляет — auto attr_proto = ctx.getAttribute(attributeName);
442 Если (nullptr == attr_proto)
443   Если (default_value != TensorProto::UNDEFINED)
444     Вызывает updateOutputElemType(ctx, outputIndex, default_value, expected_type)
445     Завершает вызов без значения
446   Иначе
447     Вызывает fail_type_inference("Value of attribute ", attributeName, " not specified")
450 Если (!attr_proto->has_i())
451   Вызывает fail_type_inference("Attribute ", attributeName, " should be of integer type and specify a type.")
453 Объявляет — auto attr_value = attr_proto->i();
454 Объявляет — auto elem_type = static_cast<TensorProto_DataType>(attr_value);
455 Если (!TensorProto_DataType_IsValid(elem_type))
456   Вызывает fail_type_inference("Attribute ", attributeName, " does not specify a valid type.")
458 Вызывает updateOutputElemType(ctx, outputIndex, elem_type, expected_type)
```

<a id="sym-285636"></a>

## ONNX_NAMESPACE::propagateElemTypeFromAttributeToOutput

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/shape_inference.h, строка 461 · function

```
void ONNX_NAMESPACE::propagateElemTypeFromAttributeToOutput(InferenceContext & ctx,const std::string & attributeName,size_t outputIndex,TensorProto_DataType default_value=TensorProto::UNDEFINED)
```

Передаёт управление propagateElemTypeFromAttributeToOutput с аргументами ctx, attributeName, outputIndex, TypeProto::kTensorType, default_value. Сам вызов записан как отдельная инструкция.

AST · строки 461–467

```
466 Вызывает propagateElemTypeFromAttributeToOutput(ctx, attributeName, outputIndex, TypeProto::kTensorType, default_value)
```

<a id="sym-285637"></a>

## ONNX_NAMESPACE::getTensorMutableShape

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/shape_inference.h, строка 469 · function

```
TensorShapeProto * ONNX_NAMESPACE::getTensorMutableShape(TypeProto::ValueCase value_case,TypeProto & type)
```

AST · строки 469–476

```
470 Если (value_case == TypeProto::kTensorType)
471   Возвращает type.mutable_tensor_type()->mutable_shape()
472 Иначе
472   Если (value_case == TypeProto::kSparseTensorType)
473     Возвращает type.mutable_tensor_type()->mutable_shape()
475 Возвращает nullptr
```

<a id="sym-285638"></a>

## ONNX_NAMESPACE::getOutputShape

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/shape_inference.h, строка 479 · function

```
TensorShapeProto * ONNX_NAMESPACE::getOutputShape(InferenceContext & ctx,size_t n,TypeProto::ValueCase default_type=TypeProto::kTensorType)
```

AST · строки 479–492

```
480 Объявляет — auto output_type = ctx.getOutputType(n);
481 Если (output_type == nullptr)
482   Вызывает fail_type_inference("Output ", n, " expected to have tensor or sparse type")
484 Объявляет — const auto output_value_case = output_type->value_case();
485 Если (output_value_case == TypeProto::kTensorType || output_value_case == TypeProto::kSparseTensorType)
486   Возвращает getTensorMutableShape(output_value_case, *output_type)
487 Иначе
487   Если (output_value_case == TypeProto::VALUE_NOT_SET)
488     Возвращает getTensorMutableShape(default_type, *output_type)
489   Иначе
490     Вызывает fail_type_inference("Output ", n, " expected to have tensor type")
```

<a id="sym-285639"></a>

## ONNX_NAMESPACE::appendDim

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/shape_inference.h, строка 494 · function

```
void ONNX_NAMESPACE::appendDim(TensorShapeProto * shape,int64_t dim_value)
```

AST · строки 494–496

```
495 Вызывает shape->add_dim()->set_dim_value(dim_value)
```

<a id="sym-285640"></a>

## ONNX_NAMESPACE::updateOutputShape

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/shape_inference.h, строка 498 · function

```
void ONNX_NAMESPACE::updateOutputShape(InferenceContext & ctx,size_t outputIndex,const TensorShapeProto & shape,TypeProto::ValueCase default_type=TypeProto::kTensorType)
```

AST · строки 498–505

```
503 Объявляет — auto* output_shape = getOutputShape(ctx, outputIndex, default_type);
504 Записывает в *output_shape значение shape
```

<a id="sym-285641"></a>

## ONNX_NAMESPACE::updateOutputShape

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/shape_inference.h, строка 507 · function

```
void ONNX_NAMESPACE::updateOutputShape(InferenceContext & ctx,size_t outputIndex,const TensorProto & tensorProto,TypeProto::ValueCase default_type=TypeProto::kTensorType)
```

AST · строки 507–517

```
512 Объявляет — auto* output_shape = getOutputShape(ctx, outputIndex, default_type);
513 Перебор — for (auto d : tensorProto.dims())
514   Объявляет — auto* dim = output_shape->add_dim();
515   Вызывает dim->set_dim_value(d)
```

<a id="sym-285642"></a>

## ONNX_NAMESPACE::updateOutputShape

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/shape_inference.h, строка 519 · function

```
void ONNX_NAMESPACE::updateOutputShape(InferenceContext & ctx,size_t outputIndex,std::initializer_list<TensorShapeProto::Dimension> dims,TypeProto::ValueCase default_type=TypeProto::kTensorType)
```

AST · строки 519–529

```
524 Объявляет — auto* output_shape = getOutputShape(ctx, outputIndex, default_type);
525 Перебор — for (auto& d : dims)
526   Объявляет — auto* dim = output_shape->add_dim();
527   Записывает в *dim значение d
```

<a id="sym-285643"></a>

## ONNX_NAMESPACE::getShapeInput

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/shape_inference.h, строка 535 · prototype

```
TensorShapeProto ONNX_NAMESPACE::getShapeInput(InferenceContext & ctx,size_t input_index,bool & found)
```

Комментарий исходника

```
Get shape input by first checking initializer and then propagated symbolic data.
If neither is available, try rank inference.
When one of above succeeds, `true` is stored in `found`.
Otherwise, `false` is stored, which means that returned TensorShapeProto does not make sense.
```

<a id="sym-285644"></a>

## ONNX_NAMESPACE::propagateShapeFromAttributeToOutput

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/shape_inference.h, строка 539 · function

```
void ONNX_NAMESPACE::propagateShapeFromAttributeToOutput(InferenceContext & ctx,const std::string & attributeName,size_t outputIndex,TypeProto::ValueCase default_type=TypeProto::kTensorType)
```

AST · строки 539–559

```
544 Объявляет — auto attr_proto = ctx.getAttribute(attributeName);
545 Если ((nullptr == attr_proto) || (!attr_proto->has_type()) || (attr_proto->type() != AttributeProto_AttributeType_INTS))
547   Вызывает fail_shape_inference("Attribute ", attributeName, " should specify a shape")
549 Объявляет — auto& int_list = attr_proto->ints();
550 Объявляет — TensorShapeProto shape;
551 Перебор — for (auto dim_size : int_list)
552   Если (dim_size < 0)
553     Вызывает fail_shape_inference("Negative values are not allowed in a shape specification")
555   Вызывает shape.add_dim()->set_dim_value(dim_size)
558 Вызывает updateOutputShape(ctx, outputIndex, shape, default_type)
```

<a id="sym-285645"></a>

## ONNX_NAMESPACE::multidirectionalBroadcastShapeInference

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/shape_inference.h, строка 561 · function

```
void ONNX_NAMESPACE::multidirectionalBroadcastShapeInference(const std::vector<const TensorShapeProto * > & shapes,TensorShapeProto & resultShape)
```

AST · строки 561–609

```
564 Объявляет — int result_shape_size = 0;
566 Цикл — for (size_t i = 0; i < shapes.size(); ++i)
567   Если (shapes[i]->dim_size() > result_shape_size)
568     Записывает в result_shape_size значение shapes[i]->dim_size()
572 Цикл — for (int i = 0; i < result_shape_size; ++i)
573   Объявляет — int64_t dim_value = 1;
574   Объявляет — TensorShapeProto_Dimension symbolic_dim;
575   Объявляет — int num_symbolic_dims = 0;
576   Цикл — for (size_t j = 0; j < shapes.size(); ++j)
577     Если (i < result_shape_size - shapes[j]->dim_size())
579       Переходит к следующей итерации — continue;
582     Объявляет — auto dim_i_j = shapes[j]->dim(i - result_shape_size + shapes[j]->dim_size());
583     Если (dim_i_j.has_dim_value())
584       Если (dim_i_j.dim_value() != 1)
585         Если (dim_value != dim_i_j.dim_value() && dim_value != 1)
586           Вызывает fail_shape_inference("Incompatible dimensions")
587         Иначе
588           Записывает в dim_value значение dim_i_j.dim_value()
591     Иначе
592       Если (num_symbolic_dims == 0)
593         Записывает в symbolic_dim значение dim_i_j
594         Операция — ++num_symbolic_dims
595       Иначе
595         Если (dim_i_j.dim_param() != symbolic_dim.dim_param())
596           Операция — ++num_symbolic_dims
601   Если (dim_value != 1 || num_symbolic_dims == 0)
602     Вызывает resultShape.add_dim()->set_dim_value(dim_value)
603   Иначе
603     Если (num_symbolic_dims == 1)
604       Записывает в *resultShape.add_dim() значение symbolic_dim
605     Иначе
606       Вызывает resultShape.add_dim()
```

<a id="sym-285646"></a>

## ONNX_NAMESPACE::bidirectionalBroadcastShapeInference

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/shape_inference.h, строка 611 · function

```
void ONNX_NAMESPACE::bidirectionalBroadcastShapeInference(const TensorShapeProto & shapeL,const TensorShapeProto & shapeR,TensorShapeProto & resultShape)
```

AST · строки 611–619

```
615 Объявляет — std::vector<const TensorShapeProto*> shapes;
616 Вызывает shapes.push_back(&shapeL)
617 Вызывает shapes.push_back(&shapeR)
618 Вызывает multidirectionalBroadcastShapeInference(shapes, resultShape)
```

<a id="sym-285647"></a>

## ONNX_NAMESPACE::mergeInDimensionInfo

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/shape_inference.h, строка 633 · function

```
void ONNX_NAMESPACE::mergeInDimensionInfo(const TensorShapeProto_Dimension & source_dim,TensorShapeProto_Dimension & target_dim,int dim_index)
```

AST · строки 633–664

```
640 Если (source_dim.has_dim_value())
641   Объявляет — auto source_value = source_dim.dim_value();
642   Если (target_dim.has_dim_value())
643     Объявляет — auto target_value = target_dim.dim_value();
644     Если (target_value != source_value)
645       Вызывает fail_shape_inference( "Can't merge shape info. " "Both source and target dimension have values but they differ. Source=", source_value, " Target=", target_value, " Dimension=", dim_index)
654   Иначе
655     Вызывает target_dim.set_dim_value(source_value)
657 Иначе
657   Если (target_dim.has_dim_value())
659   Иначе
659     Если (target_dim.has_dim_param())
661     Иначе
661       Если (source_dim.has_dim_param())
662         Вызывает target_dim.set_dim_param(source_dim.dim_param())
```

<a id="sym-285648"></a>

## ONNX_NAMESPACE::mergeInShapeInfo

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/shape_inference.h, строка 666 · prototype

```
void ONNX_NAMESPACE::mergeInShapeInfo(const TensorShapeProto & source_shape,TypeProto_Tensor & target_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-285649"></a>

## ONNX_NAMESPACE::mergeInShapeInfo

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/shape_inference.h, строка 668 · prototype

```
void ONNX_NAMESPACE::mergeInShapeInfo(const TensorShapeProto & source_shape,TypeProto_SparseTensor & target_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-285650"></a>

## ONNX_NAMESPACE::mergeInShapeInfo

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/shape_inference.h, строка 681 · prototype

```
void ONNX_NAMESPACE::mergeInShapeInfo(const TypeProto_Tensor & source,TypeProto_Tensor & target)
```

Комментарий исходника

```
Merge the shape information from two TypeProto_Tensor instances.
Values are merged into target from source.
If target has no shape information, copy from source.
If source has no shape information, ignore source.
If both have shape information:
- merge each TensorShapeProto_Dimension separately.
- Prefer values over params. If both have values, values must match.
- Prefer target param over source param if mismatched.
Fail if there are mismatches in number of dimensions or dimension values.
```

<a id="sym-285651"></a>

## ONNX_NAMESPACE::mergeInShapeInfo

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/shape_inference.h, строка 683 · prototype

```
void ONNX_NAMESPACE::mergeInShapeInfo(const TypeProto_SparseTensor & source,TypeProto_SparseTensor & target)
```

Реализация для этой записи пока не установлена.

<a id="sym-285652"></a>

## ONNX_NAMESPACE::RemoveIthDimensionFromShape

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/shape_inference.h, строка 686 · function

```
TypeProto ONNX_NAMESPACE::RemoveIthDimensionFromShape(const TypeProto & proto,int removed_dim)
```

AST · строки 686–699

```
687 Объявляет — TypeProto t(proto);
688 Объявляет — auto mutable_shape = t.mutable_tensor_type()->mutable_shape();
689 Вызывает mutable_shape->clear_dim()
691 Объявляет — const auto& dims = proto.tensor_type().shape().dim();
693 Цикл — for (int j = 0, end = dims.size(); j < end; ++j)
694   Если (j != removed_dim)
695     Записывает в (*mutable_shape->add_dim()) значение dims.Get(j)
698 Возвращает t
```

<a id="sym-285653"></a>

## ONNX_NAMESPACE::RemoveDimensionsFromShape

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/shape_inference.h, строка 703 · function

```
TypeProto ONNX_NAMESPACE::RemoveDimensionsFromShape(const TypeProto & proto,int num_dimensions)
```

AST · строки 703–716

```
704 Объявляет — TypeProto t(proto);
705 Объявляет — auto mutable_shape = t.mutable_tensor_type()->mutable_shape();
706 Вызывает mutable_shape->clear_dim()
708 Объявляет — const auto& dims = proto.tensor_type().shape().dim();
711 Цикл — for (int j = num_dimensions, end = dims.size(); j < end; ++j)
712   Записывает в (*mutable_shape->add_dim()) значение dims.Get(j)
715 Возвращает t
```

<a id="sym-285654"></a>

## ONNX_NAMESPACE::narrow_cast

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/shape_inference.h, строка 721 · function

```
T ONNX_NAMESPACE::narrow_cast(U && u)
```

AST · строки 721–723

```
722 Возвращает static_cast<T>(std::forward<U>(u))
```

<a id="sym-285655"></a>

## ONNX_NAMESPACE::checkInputRank

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/shape_inference.h, строка 725 · function

```
void ONNX_NAMESPACE::checkInputRank(InferenceContext & ctx,size_t input_index,int expected_rank)
```

AST · строки 725–733

```
727 Если (hasInputShape(ctx, input_index))
728   Объявляет — auto rank = getInputShape(ctx, input_index).dim_size();
729   Если (rank != expected_rank)
730     Вызывает fail_shape_inference("Input ", input_index, " expected to have rank ", expected_rank, " but has rank ", rank)
```

<a id="sym-285656"></a>

## ONNX_NAMESPACE::checkDimEquality

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/shape_inference.h, строка 742 · function

```
void ONNX_NAMESPACE::checkDimEquality(int64_t value1,int64_t value2)
```

AST · строки 742–746

```
743 Если (value1 != value2)
744   Вызывает fail_shape_inference("Dimension mismatch in unification between ", value1, " and ", value2)
```

<a id="sym-285657"></a>

## ONNX_NAMESPACE::unifyDim

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/shape_inference.h, строка 748 · function

```
void ONNX_NAMESPACE::unifyDim(const Dim & dim1,const Dim & dim2)
```

AST · строки 748–751

```
749 Если (dim1.has_dim_value() && dim2.has_dim_value())
750   Вызывает checkDimEquality(dim1.dim_value(), dim2.dim_value())
```

<a id="sym-285658"></a>

## ONNX_NAMESPACE::unifyDim

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/shape_inference.h, строка 756 · function

```
void ONNX_NAMESPACE::unifyDim(const Dim & source_dim,Dim & target_dim)
```

AST · строки 756–774

```
757 Если (source_dim.has_dim_value())
758   Объявляет — auto source_value = source_dim.dim_value();
759   Если (target_dim.has_dim_value())
760     Объявляет — auto target_value = target_dim.dim_value();
761     Вызывает checkDimEquality(source_value, target_value)
762   Иначе
763     Вызывает target_dim.set_dim_value(source_value)
765 Иначе
765   Если (target_dim.has_dim_value())
768   Иначе
768     Если (target_dim.has_dim_param())
771     Иначе
771       Если (source_dim.has_dim_param())
772         Вызывает target_dim.set_dim_param(source_dim.dim_param())
```

<a id="sym-285659"></a>

## ONNX_NAMESPACE::unifyInputDim

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/shape_inference.h, строка 776 · function

```
void ONNX_NAMESPACE::unifyInputDim(InferenceContext & ctx,size_t input_index,int dim_index,Dim & dim)
```

AST · строки 776–789

```
778 Если (hasInputShape(ctx, input_index))
779   Объявляет — auto& input_shape = getInputShape(ctx, input_index);
781   Если (input_shape.dim_size() <= dim_index)
782     Вызывает fail_shape_inference( "Input ", input_index, " expected to have rank >", dim_index, " but has rank ", input_shape.dim_size())
785   Объявляет — const Dim& input_dim = input_shape.dim(dim_index);
787   Вызывает unifyDim(input_dim, dim)
```

<a id="sym-285660"></a>

## ONNX_NAMESPACE::unifyDim

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/shape_inference.h, строка 793 · function

```
void ONNX_NAMESPACE::unifyDim(Dim & dim,int64_t value)
```

AST · строки 793–798

```
794 Если (dim.has_dim_value())
795   Вызывает checkDimEquality(dim.dim_value(), value)
796 Иначе
797   Вызывает dim.set_dim_value(value)
```

<a id="sym-285661"></a>

## ONNX_NAMESPACE::UnionShapeInfo

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/shape_inference.h, строка 809 · prototype

```
void ONNX_NAMESPACE::UnionShapeInfo(const TensorShapeProto & source_shape,TypeProto_Tensor & target_type)
```

Комментарий исходника

```
target-shape = Union (target-shape, source_shape)
Example 1: same rank, different dimensions
input1 shape: (2, 3, 4, 'x')
input2 shape: (2, 'y', 5, 'x')
output shape: (2, None, None, 'x')
Example 2: different rank
input1 shape: (2, 3, 4, 'x')
input2 shape: (2, 3, 4)
output shape: None
```

<a id="sym-285662"></a>

## ONNX_NAMESPACE::UnionShapeInfo

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/shape_inference.h, строка 811 · prototype

```
void ONNX_NAMESPACE::UnionShapeInfo(const TensorShapeProto & source_shape,TypeProto_SparseTensor & target_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-285663"></a>

## ONNX_NAMESPACE::UnionTypeInfo

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/shape_inference.h, строка 823 · prototype

```
void ONNX_NAMESPACE::UnionTypeInfo(const TypeProto & source_type,TypeProto & target_type)
```

Комментарий исходника

```
target-type = Union (target-type, source-type)
target and source are required to have the same type.
Example 1: same tensor type, different shape
source: tensor elem_type: int64, shape: (2, 3, 4, 'x')
target: tensor elem_type: int64, shape: (2, 'y', 5, 'x')
output: tensor elem_type: int64, shape: (2, None, None, 'x')
Example 2: same sequence type, different shape
source: sequence of tensor, elem_type: float, shape: (2, 3, 4)
target: sequence of tensor, elem_type: float, shape: None
output: sequence of tensor, elem_type: float, shape: None
```

<a id="sym-285664"></a>

## ONNX_NAMESPACE::resizeShapeInference

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/tensor/utils.h, строка 14 · prototype

```
void ONNX_NAMESPACE::resizeShapeInference(InferenceContext & ctx)
```

Комментарий исходника

```
The below is called by ops after opset 11, inclusively.
```

<a id="sym-285665"></a>

## ONNX_NAMESPACE::resizeShapeInferenceHelper

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/tensor/utils.h, строка 16 · prototype

```
void ONNX_NAMESPACE::resizeShapeInferenceHelper(const TensorShapeProto & input_shape,const std::vector<float> & scales_data,TensorShapeProto * output_shape)
```

Реализация для этой записи пока не установлена.

<a id="sym-285666"></a>

## ONNX_NAMESPACE::resizeShapeInferenceHelper

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/tensor/utils.h, строка 21 · prototype

```
void ONNX_NAMESPACE::resizeShapeInferenceHelper(const TensorShapeProto & input_shape,const std::vector<int64_t> & sizes_data,TensorShapeProto * output_shape)
```

Реализация для этой записи пока не установлена.

<a id="sym-285667"></a>

## ONNX_NAMESPACE::resizeShapeInference_opset7_to_10

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/tensor/utils.h, строка 27 · prototype

```
void ONNX_NAMESPACE::resizeShapeInference_opset7_to_10(InferenceContext & ctx)
```

Комментарий исходника

```
Belows are called by ops between opset versions in the name inclusively.
```

<a id="sym-285668"></a>

## ONNX_NAMESPACE::resizeShapeInference_opset11_to_12

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/tensor/utils.h, строка 28 · prototype

```
void ONNX_NAMESPACE::resizeShapeInference_opset11_to_12(InferenceContext & ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-285669"></a>

## ONNX_NAMESPACE::resizeShapeInference_opset13_to_18

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/tensor/utils.h, строка 29 · prototype

```
void ONNX_NAMESPACE::resizeShapeInference_opset13_to_18(InferenceContext & ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-285670"></a>

## ONNX_NAMESPACE::resizeShapeInferenceHelper_opset7_to_10

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/tensor/utils.h, строка 31 · prototype

```
void ONNX_NAMESPACE::resizeShapeInferenceHelper_opset7_to_10(const TensorShapeProto & input_shape,const std::vector<float> & scales_data,TensorShapeProto * output_shape)
```

Реализация для этой записи пока не установлена.

<a id="sym-285671"></a>

## ONNX_NAMESPACE::KeepAspectRatioHelper

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/tensor/utils.h, строка 42 · prototype

```
void ONNX_NAMESPACE::KeepAspectRatioHelper(KeepAspectRatioPolicy policy,const TensorShapeProto & input_shape,const std::vector<int64_t> & axes,std::vector<int64_t> & sizes_data)
```

Реализация для этой записи пока не установлена.

<a id="sym-285672"></a>

## ONNX_NAMESPACE::ToTensor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/tensor_proto_util.h, строка 12 · prototype

```
TensorProto ONNX_NAMESPACE::ToTensor(const T & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-285673"></a>

## ONNX_NAMESPACE::ToTensor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/tensor_proto_util.h, строка 15 · prototype

```
TensorProto ONNX_NAMESPACE::ToTensor(const std::vector<T> & values)
```

Реализация для этой записи пока не установлена.

<a id="sym-285674"></a>

## ONNX_NAMESPACE::ParseData

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/tensor_proto_util.h, строка 18 · prototype

```
const std::vector<T> ONNX_NAMESPACE::ParseData(const TensorProto * tensor_proto)
```

Реализация для этой записи пока не установлена.

<a id="sym-285675"></a>

## ONNX_NAMESPACE::ParseData

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/defs/tensor_util.h, строка 12 · prototype

```
const std::vector<T> ONNX_NAMESPACE::ParseData(const Tensor * tensor)
```

Реализация для этой записи пока не установлена.

<a id="sym-285676"></a>

## Arena::CreateMaybeMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 58 · prototype

```
PROTOBUF_NAMESPACE_OPEN ONNX_API::onnx::MapProto * Arena::CreateMaybeMessage(Arena *)
```

Реализация для этой записи пока не установлена.

<a id="sym-285677"></a>

## Arena::CreateMaybeMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 59 · prototype

```
ONNX_API::onnx::OptionalProto * Arena::CreateMaybeMessage(Arena *)
```

Реализация для этой записи пока не установлена.

<a id="sym-285678"></a>

## Arena::CreateMaybeMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 60 · prototype

```
ONNX_API::onnx::SequenceProto * Arena::CreateMaybeMessage(Arena *)
```

Реализация для этой записи пока не установлена.

<a id="sym-285679"></a>

## onnx::SequenceProto_DataType_IsValid

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 72 · prototype

```
ONNX_API bool onnx::SequenceProto_DataType_IsValid(int value)
```

Реализация для этой записи пока не установлена.

<a id="sym-285680"></a>

## onnx::SequenceProto_DataType_Name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 77 · prototype

```
const std::string & onnx::SequenceProto_DataType_Name(SequenceProto_DataType value)
```

Реализация для этой записи пока не установлена.

<a id="sym-285681"></a>

## onnx::SequenceProto_DataType_Name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 79 · function

```
const std::string & onnx::SequenceProto_DataType_Name(T enum_t_value)
```

Границы Ctags · строки 79–84

```
80 Операция — static_assert(::std::is_same<T, SequenceProto_DataType>::value || ::std::is_integral<T>::value, "Incorrect type passed to function SequenceProto_DataType_Name.");
83 Возвращает SequenceProto_DataType_Name(static_cast<SequenceProto_DataType>(enum_t_value))
```

<a id="sym-285682"></a>

## onnx::SequenceProto_DataType_Parse

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 85 · prototype

```
bool onnx::SequenceProto_DataType_Parse(::PROTOBUF_NAMESPACE_ID::ConstStringParam name,SequenceProto_DataType * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-285683"></a>

## onnx::OptionalProto_DataType_IsValid

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 95 · prototype

```
ONNX_API bool onnx::OptionalProto_DataType_IsValid(int value)
```

Реализация для этой записи пока не установлена.

<a id="sym-285684"></a>

## onnx::OptionalProto_DataType_Name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 100 · prototype

```
const std::string & onnx::OptionalProto_DataType_Name(OptionalProto_DataType value)
```

Реализация для этой записи пока не установлена.

<a id="sym-285685"></a>

## onnx::OptionalProto_DataType_Name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 102 · function

```
const std::string & onnx::OptionalProto_DataType_Name(T enum_t_value)
```

Границы Ctags · строки 102–107

```
103 Операция — static_assert(::std::is_same<T, OptionalProto_DataType>::value || ::std::is_integral<T>::value, "Incorrect type passed to function OptionalProto_DataType_Name.");
106 Возвращает OptionalProto_DataType_Name(static_cast<OptionalProto_DataType>(enum_t_value))
```

<a id="sym-285686"></a>

## onnx::OptionalProto_DataType_Parse

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 108 · prototype

```
bool onnx::OptionalProto_DataType_Parse(::PROTOBUF_NAMESPACE_ID::ConstStringParam name,OptionalProto_DataType * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-285687"></a>

## onnx::SequenceProto::SequenceProto

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 115 · function

```
onnx::SequenceProto::SequenceProto()
```

AST · строки 115–115

```
115 Инициализирует — : SequenceProto(nullptr)
115 Пустое тело функции.
```

<a id="sym-285688"></a>

## onnx::SequenceProto::SequenceProto

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 117 · prototype

```
PROTOBUF_CONSTEXPR onnx::SequenceProto::SequenceProto(::PROTOBUF_NAMESPACE_ID::internal::ConstantInitialized)
```

Реализация для этой записи пока не установлена.

<a id="sym-285689"></a>

## onnx::SequenceProto::SequenceProto

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 119 · prototype

```
onnx::SequenceProto::SequenceProto(const SequenceProto & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-285690"></a>

## onnx::SequenceProto::SequenceProto

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 120 · function

```
onnx::SequenceProto::SequenceProto(SequenceProto && from)
```

AST · строки 120–123

```
121 Инициализирует — : SequenceProto()
122 Записывает в *this значение ::std::move(from)
```

<a id="sym-285691"></a>

## onnx::SequenceProto::operator =

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 125 · function

```
SequenceProto & onnx::SequenceProto::operator =(const SequenceProto & from)
```

Границы Ctags · строки 125–128

```
126 Вызывает CopyFrom(from)
127 Возвращает *this
```

<a id="sym-285692"></a>

## onnx::SequenceProto::operator =

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 129 · function

```
SequenceProto & onnx::SequenceProto::operator =(SequenceProto && from)
```

Границы Ctags с фрагментами · строки 129–141

```
130 Если (this == &from)
130   Возвращает *this
131 Если (GetOwningArena() == from.GetOwningArena() #ifdef PROTOBUF_FORCE_COPY_IN_MOVE && GetOwningArena() != nullptr #endif // !PROTOBUF_FORCE_COPY_IN_MOVE )
136   Вызывает InternalSwap(&from)
137 Иначе
138   Вызывает CopyFrom(from)
140 Возвращает *this
```

<a id="sym-285693"></a>

## onnx::SequenceProto::unknown_fields

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 143 · function

```
const std::string & onnx::SequenceProto::unknown_fields() const
```

Границы Ctags · строки 143–145

```
144 Возвращает _internal_metadata_.unknown_fields<std::string>(::PROTOBUF_NAMESPACE_ID::internal::GetEmptyString)
```

<a id="sym-285694"></a>

## onnx::SequenceProto::mutable_unknown_fields

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 146 · function

```
std::string * onnx::SequenceProto::mutable_unknown_fields()
```

AST · строки 146–148

```
147 Возвращает _internal_metadata_.mutable_unknown_fields<std::string>()
```

<a id="sym-285695"></a>

## onnx::SequenceProto::default_instance

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 150 · function

```
const SequenceProto & onnx::SequenceProto::default_instance()
```

Границы Ctags · строки 150–152

```
151 Возвращает *internal_default_instance()
```

<a id="sym-285696"></a>

## onnx::SequenceProto::internal_default_instance

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 153 · function

```
const SequenceProto * onnx::SequenceProto::internal_default_instance()
```

AST · строки 153–156

```
154 Возвращает reinterpret_cast<const SequenceProto*>( &_SequenceProto_default_instance_)
```

<a id="sym-285697"></a>

## onnx::swap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 160 · function

```
void onnx::swap(SequenceProto & a,SequenceProto & b)
```

Передаёт управление a.Swap с аргументами &b. Сам вызов записан как отдельная инструкция.

AST · строки 160–162

```
161 Вызывает a.Swap(&b)
```

<a id="sym-285698"></a>

## onnx::SequenceProto::Swap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 163 · function

```
void onnx::SequenceProto::Swap(SequenceProto * other)
```

Текст тела в диапазоне Ctags · строки 163–175

```
164 Условие в исходнике — if (other == this) return;
165 Директива препроцессора — #ifdef PROTOBUF_FORCE_COPY_IN_SWAP
166 Условие в исходнике — if (GetOwningArena() != nullptr &&
167 Строка реализации — GetOwningArena() == other->GetOwningArena()) {
168 Директива препроцессора — #else  // PROTOBUF_FORCE_COPY_IN_SWAP
169 Условие в исходнике — if (GetOwningArena() == other->GetOwningArena()) {
170 Директива препроцессора — #endif  // !PROTOBUF_FORCE_COPY_IN_SWAP
171 Строка реализации — InternalSwap(other);
172 Строка реализации — } else {
173 Строка реализации — ::PROTOBUF_NAMESPACE_ID::internal::GenericSwap(this, other);
```

<a id="sym-285699"></a>

## onnx::SequenceProto::UnsafeArenaSwap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 176 · function

```
void onnx::SequenceProto::UnsafeArenaSwap(SequenceProto * other)
```

AST · строки 176–180

```
177 Если (other == this)
177   Завершает вызов без значения
178 Вызывает GOOGLE_DCHECK(GetOwningArena() == other->GetOwningArena())
179 Вызывает InternalSwap(other)
```

<a id="sym-285700"></a>

## onnx::SequenceProto::New

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 184 · function

```
SequenceProto * onnx::SequenceProto::New(::PROTOBUF_NAMESPACE_ID::Arena * arena=nullptr) const
```

AST · строки 184–186

```
185 Возвращает CreateMaybeMessage<SequenceProto>(arena)
```

<a id="sym-285701"></a>

## onnx::SequenceProto::CheckTypeAndMergeFrom

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 187 · prototype

```
void onnx::SequenceProto::CheckTypeAndMergeFrom(const::PROTOBUF_NAMESPACE_ID::MessageLite & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-285702"></a>

## onnx::SequenceProto::CopyFrom

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 188 · prototype

```
void onnx::SequenceProto::CopyFrom(const SequenceProto & from)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 126](symbols-0286.md#sym-285691) · [строка 138](symbols-0286.md#sym-285692)

<a id="sym-285703"></a>

## onnx::SequenceProto::MergeFrom

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 189 · prototype

```
void onnx::SequenceProto::MergeFrom(const SequenceProto & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-285704"></a>

## onnx::SequenceProto::Clear

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 190 · prototype

```
PROTOBUF_ATTRIBUTE_REINITIALIZES void onnx::SequenceProto::Clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-285705"></a>

## onnx::SequenceProto::IsInitialized

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 191 · prototype

```
bool onnx::SequenceProto::IsInitialized() const
```

Реализация для этой записи пока не установлена.

<a id="sym-285706"></a>

## onnx::SequenceProto::ByteSizeLong

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 193 · prototype

```
size_t onnx::SequenceProto::ByteSizeLong() const
```

Реализация для этой записи пока не установлена.

<a id="sym-285707"></a>

## onnx::SequenceProto::_InternalParse

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 194 · prototype

```
const char * onnx::SequenceProto::_InternalParse(const char * ptr,::PROTOBUF_NAMESPACE_ID::internal::ParseContext * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-285708"></a>

## onnx::SequenceProto::_InternalSerialize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 195 · prototype

```
uint8_t * onnx::SequenceProto::_InternalSerialize(uint8_t * target,::PROTOBUF_NAMESPACE_ID::io::EpsCopyOutputStream * stream) const
```

Реализация для этой записи пока не установлена.

<a id="sym-285709"></a>

## onnx::SequenceProto::GetCachedSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 197 · function

```
int onnx::SequenceProto::GetCachedSize() const
```

Возвращает результат _cached_size_.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 197–197

```
197 Возвращает _cached_size_.Get()
```

<a id="sym-285710"></a>

## onnx::SequenceProto::SharedCtor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 200 · prototype

```
void onnx::SequenceProto::SharedCtor()
```

Реализация для этой записи пока не установлена.

<a id="sym-285711"></a>

## onnx::SequenceProto::SharedDtor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 201 · prototype

```
void onnx::SequenceProto::SharedDtor()
```

Реализация для этой записи пока не установлена.

<a id="sym-285712"></a>

## onnx::SequenceProto::SetCachedSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 202 · prototype

```
void onnx::SequenceProto::SetCachedSize(int size) const
```

Реализация для этой записи пока не установлена.

<a id="sym-285713"></a>

## onnx::SequenceProto::InternalSwap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 203 · prototype

```
void onnx::SequenceProto::InternalSwap(SequenceProto * other)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 136](symbols-0286.md#sym-285692) · [строка 179](symbols-0286.md#sym-285699)

<a id="sym-285714"></a>

## onnx::SequenceProto::FullMessageName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 207 · function

```
::PROTOBUF_NAMESPACE_ID::StringPiece onnx::SequenceProto::FullMessageName()
```

AST · строки 207–209

```
208 Возвращает "onnx.SequenceProto"
```

<a id="sym-285715"></a>

## onnx::SequenceProto::SequenceProto

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 211 · prototype

```
onnx::SequenceProto::SequenceProto(::PROTOBUF_NAMESPACE_ID::Arena * arena,bool is_message_owned=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-285716"></a>

## onnx::SequenceProto::GetTypeName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 215 · prototype

```
std::string onnx::SequenceProto::GetTypeName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-285717"></a>

## onnx::SequenceProto::DataType_IsValid

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 232 · function

```
bool onnx::SequenceProto::DataType_IsValid(int value)
```

Возвращает результат SequenceProto_DataType_IsValid с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 232–234

```
233 Возвращает SequenceProto_DataType_IsValid(value)
```

<a id="sym-285718"></a>

## onnx::SequenceProto::DataType_Name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 242 · function

```
const std::string & onnx::SequenceProto::DataType_Name(T enum_t_value)
```

Границы Ctags · строки 242–247

```
243 Операция — static_assert(::std::is_same<T, DataType>::value || ::std::is_integral<T>::value, "Incorrect type passed to function DataType_Name.");
246 Возвращает SequenceProto_DataType_Name(enum_t_value)
```

<a id="sym-285719"></a>

## onnx::SequenceProto::DataType_Parse

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 248 · function

```
bool onnx::SequenceProto::DataType_Parse(::PROTOBUF_NAMESPACE_ID::ConstStringParam name,DataType * value)
```

Возвращает результат SequenceProto_DataType_Parse с аргументами name, value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 248–251

```
250 Возвращает SequenceProto_DataType_Parse(name, value)
```

<a id="sym-285720"></a>

## onnx::SequenceProto::tensor_values_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 265 · prototype

```
int onnx::SequenceProto::tensor_values_size() const
```

[Разбор связанной реализации](symbols-0287.md#sym-286002)

Комментарий исходника

```
repeated .onnx.TensorProto tensor_values = 3;
```

<a id="sym-285721"></a>

## onnx::SequenceProto::_internal_tensor_values_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 267 · prototype

```
int onnx::SequenceProto::_internal_tensor_values_size() const
```

[Разбор связанной реализации](symbols-0287.md#sym-286001)

<a id="sym-285722"></a>

## onnx::SequenceProto::clear_tensor_values

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 269 · prototype

```
void onnx::SequenceProto::clear_tensor_values()
```

Реализация для этой записи пока не установлена.

<a id="sym-285723"></a>

## onnx::SequenceProto::mutable_tensor_values

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 270 · prototype

```
::onnx::TensorProto * onnx::SequenceProto::mutable_tensor_values(int index)
```

[Разбор связанной реализации](symbols-0287.md#sym-286003)

<a id="sym-285724"></a>

## onnx::SequenceProto::mutable_tensor_values

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 272 · prototype

```
::PROTOBUF_NAMESPACE_ID::RepeatedPtrField<::onnx::TensorProto> * onnx::SequenceProto::mutable_tensor_values()
```

[Разбор связанной реализации](symbols-0287.md#sym-286004)

<a id="sym-285725"></a>

## onnx::SequenceProto::_internal_tensor_values

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 274 · prototype

```
const::onnx::TensorProto & onnx::SequenceProto::_internal_tensor_values(int index) const
```

[Разбор связанной реализации](symbols-0287.md#sym-286005)

<a id="sym-285726"></a>

## onnx::SequenceProto::_internal_add_tensor_values

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 275 · prototype

```
::onnx::TensorProto * onnx::SequenceProto::_internal_add_tensor_values()
```

[Разбор связанной реализации](symbols-0287.md#sym-286007)

<a id="sym-285727"></a>

## onnx::SequenceProto::tensor_values

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 277 · prototype

```
const::onnx::TensorProto & onnx::SequenceProto::tensor_values(int index) const
```

[Разбор связанной реализации](symbols-0287.md#sym-286006)

<a id="sym-285728"></a>

## onnx::SequenceProto::add_tensor_values

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 278 · prototype

```
::onnx::TensorProto * onnx::SequenceProto::add_tensor_values()
```

[Разбор связанной реализации](symbols-0287.md#sym-286008)

<a id="sym-285729"></a>

## onnx::SequenceProto::tensor_values

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 280 · prototype

```
const::PROTOBUF_NAMESPACE_ID::RepeatedPtrField<::onnx::TensorProto> & onnx::SequenceProto::tensor_values() const
```

[Разбор связанной реализации](symbols-0287.md#sym-286009)

<a id="sym-285730"></a>

## onnx::SequenceProto::sparse_tensor_values_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 283 · prototype

```
int onnx::SequenceProto::sparse_tensor_values_size() const
```

[Разбор связанной реализации](symbols-0287.md#sym-286011)

Комментарий исходника

```
repeated .onnx.SparseTensorProto sparse_tensor_values = 4;
```

<a id="sym-285731"></a>

## onnx::SequenceProto::_internal_sparse_tensor_values_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 285 · prototype

```
int onnx::SequenceProto::_internal_sparse_tensor_values_size() const
```

[Разбор связанной реализации](symbols-0287.md#sym-286010)

<a id="sym-285732"></a>

## onnx::SequenceProto::clear_sparse_tensor_values

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 287 · prototype

```
void onnx::SequenceProto::clear_sparse_tensor_values()
```

Реализация для этой записи пока не установлена.

<a id="sym-285733"></a>

## onnx::SequenceProto::mutable_sparse_tensor_values

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 288 · prototype

```
::onnx::SparseTensorProto * onnx::SequenceProto::mutable_sparse_tensor_values(int index)
```

[Разбор связанной реализации](symbols-0287.md#sym-286012)

<a id="sym-285734"></a>

## onnx::SequenceProto::mutable_sparse_tensor_values

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 290 · prototype

```
::PROTOBUF_NAMESPACE_ID::RepeatedPtrField<::onnx::SparseTensorProto> * onnx::SequenceProto::mutable_sparse_tensor_values()
```

[Разбор связанной реализации](symbols-0287.md#sym-286013)

<a id="sym-285735"></a>

## onnx::SequenceProto::_internal_sparse_tensor_values

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 292 · prototype

```
const::onnx::SparseTensorProto & onnx::SequenceProto::_internal_sparse_tensor_values(int index) const
```

[Разбор связанной реализации](symbols-0287.md#sym-286014)

<a id="sym-285736"></a>

## onnx::SequenceProto::_internal_add_sparse_tensor_values

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 293 · prototype

```
::onnx::SparseTensorProto * onnx::SequenceProto::_internal_add_sparse_tensor_values()
```

[Разбор связанной реализации](symbols-0287.md#sym-286016)

<a id="sym-285737"></a>

## onnx::SequenceProto::sparse_tensor_values

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 295 · prototype

```
const::onnx::SparseTensorProto & onnx::SequenceProto::sparse_tensor_values(int index) const
```

[Разбор связанной реализации](symbols-0287.md#sym-286015)

<a id="sym-285738"></a>

## onnx::SequenceProto::add_sparse_tensor_values

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 296 · prototype

```
::onnx::SparseTensorProto * onnx::SequenceProto::add_sparse_tensor_values()
```

[Разбор связанной реализации](symbols-0287.md#sym-286017)

<a id="sym-285739"></a>

## onnx::SequenceProto::sparse_tensor_values

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 298 · prototype

```
const::PROTOBUF_NAMESPACE_ID::RepeatedPtrField<::onnx::SparseTensorProto> & onnx::SequenceProto::sparse_tensor_values() const
```

[Разбор связанной реализации](symbols-0287.md#sym-286018)

<a id="sym-285740"></a>

## onnx::SequenceProto::sequence_values_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 301 · prototype

```
int onnx::SequenceProto::sequence_values_size() const
```

[Разбор связанной реализации](symbols-0287.md#sym-286020)

Комментарий исходника

```
repeated .onnx.SequenceProto sequence_values = 5;
```

<a id="sym-285741"></a>

## onnx::SequenceProto::_internal_sequence_values_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 303 · prototype

```
int onnx::SequenceProto::_internal_sequence_values_size() const
```

[Разбор связанной реализации](symbols-0287.md#sym-286019)

<a id="sym-285742"></a>

## onnx::SequenceProto::clear_sequence_values

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 305 · prototype

```
void onnx::SequenceProto::clear_sequence_values()
```

[Разбор связанной реализации](symbols-0287.md#sym-286021)

<a id="sym-285743"></a>

## onnx::SequenceProto::mutable_sequence_values

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 306 · prototype

```
::onnx::SequenceProto * onnx::SequenceProto::mutable_sequence_values(int index)
```

[Разбор связанной реализации](symbols-0287.md#sym-286022)

<a id="sym-285744"></a>

## onnx::SequenceProto::mutable_sequence_values

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 308 · prototype

```
::PROTOBUF_NAMESPACE_ID::RepeatedPtrField<::onnx::SequenceProto> * onnx::SequenceProto::mutable_sequence_values()
```

[Разбор связанной реализации](symbols-0287.md#sym-286023)

<a id="sym-285745"></a>

## onnx::SequenceProto::_internal_sequence_values

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 310 · prototype

```
const::onnx::SequenceProto & onnx::SequenceProto::_internal_sequence_values(int index) const
```

[Разбор связанной реализации](symbols-0287.md#sym-286024)

<a id="sym-285746"></a>

## onnx::SequenceProto::_internal_add_sequence_values

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 311 · prototype

```
::onnx::SequenceProto * onnx::SequenceProto::_internal_add_sequence_values()
```

[Разбор связанной реализации](symbols-0287.md#sym-286026)

<a id="sym-285747"></a>

## onnx::SequenceProto::sequence_values

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 313 · prototype

```
const::onnx::SequenceProto & onnx::SequenceProto::sequence_values(int index) const
```

[Разбор связанной реализации](symbols-0287.md#sym-286025)

<a id="sym-285748"></a>

## onnx::SequenceProto::add_sequence_values

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 314 · prototype

```
::onnx::SequenceProto * onnx::SequenceProto::add_sequence_values()
```

[Разбор связанной реализации](symbols-0287.md#sym-286027)

<a id="sym-285749"></a>

## onnx::SequenceProto::sequence_values

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 316 · prototype

```
const::PROTOBUF_NAMESPACE_ID::RepeatedPtrField<::onnx::SequenceProto> & onnx::SequenceProto::sequence_values() const
```

[Разбор связанной реализации](symbols-0287.md#sym-286028)

<a id="sym-285750"></a>

## onnx::SequenceProto::map_values_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 319 · prototype

```
int onnx::SequenceProto::map_values_size() const
```

[Разбор связанной реализации](symbols-0287.md#sym-286030)

Комментарий исходника

```
repeated .onnx.MapProto map_values = 6;
```

<a id="sym-285751"></a>

## onnx::SequenceProto::_internal_map_values_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 321 · prototype

```
int onnx::SequenceProto::_internal_map_values_size() const
```

[Разбор связанной реализации](symbols-0287.md#sym-286029)

<a id="sym-285752"></a>

## onnx::SequenceProto::clear_map_values

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 323 · prototype

```
void onnx::SequenceProto::clear_map_values()
```

[Разбор связанной реализации](symbols-0287.md#sym-286031)

<a id="sym-285753"></a>

## onnx::SequenceProto::mutable_map_values

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 324 · prototype

```
::onnx::MapProto * onnx::SequenceProto::mutable_map_values(int index)
```

[Разбор связанной реализации](symbols-0287.md#sym-286032)

<a id="sym-285754"></a>

## onnx::SequenceProto::mutable_map_values

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 326 · prototype

```
::PROTOBUF_NAMESPACE_ID::RepeatedPtrField<::onnx::MapProto> * onnx::SequenceProto::mutable_map_values()
```

[Разбор связанной реализации](symbols-0287.md#sym-286033)

<a id="sym-285755"></a>

## onnx::SequenceProto::_internal_map_values

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 328 · prototype

```
const::onnx::MapProto & onnx::SequenceProto::_internal_map_values(int index) const
```

[Разбор связанной реализации](symbols-0287.md#sym-286034)

<a id="sym-285756"></a>

## onnx::SequenceProto::_internal_add_map_values

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 329 · prototype

```
::onnx::MapProto * onnx::SequenceProto::_internal_add_map_values()
```

[Разбор связанной реализации](symbols-0287.md#sym-286036)

<a id="sym-285757"></a>

## onnx::SequenceProto::map_values

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 331 · prototype

```
const::onnx::MapProto & onnx::SequenceProto::map_values(int index) const
```

[Разбор связанной реализации](symbols-0287.md#sym-286035)

<a id="sym-285758"></a>

## onnx::SequenceProto::add_map_values

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 332 · prototype

```
::onnx::MapProto * onnx::SequenceProto::add_map_values()
```

[Разбор связанной реализации](symbols-0287.md#sym-286037)

<a id="sym-285759"></a>

## onnx::SequenceProto::map_values

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 334 · prototype

```
const::PROTOBUF_NAMESPACE_ID::RepeatedPtrField<::onnx::MapProto> & onnx::SequenceProto::map_values() const
```

[Разбор связанной реализации](symbols-0287.md#sym-286038)

<a id="sym-285760"></a>

## onnx::SequenceProto::optional_values_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 337 · prototype

```
int onnx::SequenceProto::optional_values_size() const
```

[Разбор связанной реализации](symbols-0287.md#sym-286040)

Комментарий исходника

```
repeated .onnx.OptionalProto optional_values = 7;
```

<a id="sym-285761"></a>

## onnx::SequenceProto::_internal_optional_values_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 339 · prototype

```
int onnx::SequenceProto::_internal_optional_values_size() const
```

[Разбор связанной реализации](symbols-0287.md#sym-286039)

<a id="sym-285762"></a>

## onnx::SequenceProto::clear_optional_values

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 341 · prototype

```
void onnx::SequenceProto::clear_optional_values()
```

[Разбор связанной реализации](symbols-0287.md#sym-286041)

<a id="sym-285763"></a>

## onnx::SequenceProto::mutable_optional_values

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 342 · prototype

```
::onnx::OptionalProto * onnx::SequenceProto::mutable_optional_values(int index)
```

[Разбор связанной реализации](symbols-0287.md#sym-286042)

<a id="sym-285764"></a>

## onnx::SequenceProto::mutable_optional_values

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 344 · prototype

```
::PROTOBUF_NAMESPACE_ID::RepeatedPtrField<::onnx::OptionalProto> * onnx::SequenceProto::mutable_optional_values()
```

[Разбор связанной реализации](symbols-0287.md#sym-286043)

<a id="sym-285765"></a>

## onnx::SequenceProto::_internal_optional_values

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 346 · prototype

```
const::onnx::OptionalProto & onnx::SequenceProto::_internal_optional_values(int index) const
```

[Разбор связанной реализации](symbols-0287.md#sym-286044)

<a id="sym-285766"></a>

## onnx::SequenceProto::_internal_add_optional_values

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 347 · prototype

```
::onnx::OptionalProto * onnx::SequenceProto::_internal_add_optional_values()
```

[Разбор связанной реализации](symbols-0287.md#sym-286046)

<a id="sym-285767"></a>

## onnx::SequenceProto::optional_values

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 349 · prototype

```
const::onnx::OptionalProto & onnx::SequenceProto::optional_values(int index) const
```

[Разбор связанной реализации](symbols-0287.md#sym-286045)

<a id="sym-285768"></a>

## onnx::SequenceProto::add_optional_values

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 350 · prototype

```
::onnx::OptionalProto * onnx::SequenceProto::add_optional_values()
```

[Разбор связанной реализации](symbols-0287.md#sym-286047)

<a id="sym-285769"></a>

## onnx::SequenceProto::optional_values

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 352 · prototype

```
const::PROTOBUF_NAMESPACE_ID::RepeatedPtrField<::onnx::OptionalProto> & onnx::SequenceProto::optional_values() const
```

[Разбор связанной реализации](symbols-0287.md#sym-286048)

<a id="sym-285770"></a>

## onnx::SequenceProto::has_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 355 · prototype

```
bool onnx::SequenceProto::has_name() const
```

[Разбор связанной реализации](symbols-0286.md#sym-285984)

Комментарий исходника

```
optional string name = 1;
```

<a id="sym-285771"></a>

## onnx::SequenceProto::_internal_has_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 357 · prototype

```
bool onnx::SequenceProto::_internal_has_name() const
```

[Разбор связанной реализации](symbols-0286.md#sym-285983)

<a id="sym-285772"></a>

## onnx::SequenceProto::clear_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 359 · prototype

```
void onnx::SequenceProto::clear_name()
```

[Разбор связанной реализации](symbols-0286.md#sym-285985)

<a id="sym-285773"></a>

## onnx::SequenceProto::name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 360 · prototype

```
const std::string & onnx::SequenceProto::name() const
```

[Разбор связанной реализации](symbols-0286.md#sym-285986)

<a id="sym-285774"></a>

## onnx::SequenceProto::set_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 362 · prototype

```
void onnx::SequenceProto::set_name(ArgT0 && arg0,ArgT...args)
```

Реализация для этой записи пока не установлена.

<a id="sym-285775"></a>

## onnx::SequenceProto::mutable_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 363 · prototype

```
std::string * onnx::SequenceProto::mutable_name()
```

[Разбор связанной реализации](symbols-0286.md#sym-285988)

<a id="sym-285776"></a>

## onnx::SequenceProto::release_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 364 · prototype

```
PROTOBUF_NODISCARD std::string * onnx::SequenceProto::release_name()
```

Реализация для этой записи пока не установлена.

<a id="sym-285777"></a>

## onnx::SequenceProto::set_allocated_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 365 · prototype

```
void onnx::SequenceProto::set_allocated_name(std::string * name)
```

[Разбор связанной реализации](symbols-0286.md#sym-285993)

<a id="sym-285778"></a>

## onnx::SequenceProto::_internal_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 367 · prototype

```
const std::string & onnx::SequenceProto::_internal_name() const
```

[Разбор связанной реализации](symbols-0286.md#sym-285989)

<a id="sym-285779"></a>

## onnx::SequenceProto::_internal_set_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 368 · prototype

```
PROTOBUF_ALWAYS_INLINE void onnx::SequenceProto::_internal_set_name(const std::string & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-285780"></a>

## onnx::SequenceProto::_internal_mutable_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 369 · prototype

```
std::string * onnx::SequenceProto::_internal_mutable_name()
```

[Разбор связанной реализации](symbols-0286.md#sym-285991)

<a id="sym-285781"></a>

## onnx::SequenceProto::has_elem_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 373 · prototype

```
bool onnx::SequenceProto::has_elem_type() const
```

[Разбор связанной реализации](symbols-0286.md#sym-285995)

Комментарий исходника

```
optional int32 elem_type = 2;
```

<a id="sym-285782"></a>

## onnx::SequenceProto::_internal_has_elem_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 375 · prototype

```
bool onnx::SequenceProto::_internal_has_elem_type() const
```

[Разбор связанной реализации](symbols-0286.md#sym-285994)

<a id="sym-285783"></a>

## onnx::SequenceProto::clear_elem_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 377 · prototype

```
void onnx::SequenceProto::clear_elem_type()
```

[Разбор связанной реализации](symbols-0286.md#sym-285996)

<a id="sym-285784"></a>

## onnx::SequenceProto::elem_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 378 · prototype

```
int32_t onnx::SequenceProto::elem_type() const
```

[Разбор связанной реализации](symbols-0286.md#sym-285998)

<a id="sym-285785"></a>

## onnx::SequenceProto::set_elem_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 379 · prototype

```
void onnx::SequenceProto::set_elem_type(int32_t value)
```

[Разбор связанной реализации](symbols-0286.md#sym-286000)

<a id="sym-285786"></a>

## onnx::SequenceProto::_internal_elem_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 381 · prototype

```
int32_t onnx::SequenceProto::_internal_elem_type() const
```

[Разбор связанной реализации](symbols-0286.md#sym-285997)

<a id="sym-285787"></a>

## onnx::SequenceProto::_internal_set_elem_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 382 · prototype

```
void onnx::SequenceProto::_internal_set_elem_type(int32_t value)
```

[Разбор связанной реализации](symbols-0286.md#sym-285999)

<a id="sym-285788"></a>

## onnx::MapProto::MapProto

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 408 · function

```
onnx::MapProto::MapProto()
```

AST · строки 408–408

```
408 Инициализирует — : MapProto(nullptr)
408 Пустое тело функции.
```

<a id="sym-285789"></a>

## onnx::MapProto::MapProto

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 410 · prototype

```
PROTOBUF_CONSTEXPR onnx::MapProto::MapProto(::PROTOBUF_NAMESPACE_ID::internal::ConstantInitialized)
```

Реализация для этой записи пока не установлена.

<a id="sym-285790"></a>

## onnx::MapProto::MapProto

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 412 · prototype

```
onnx::MapProto::MapProto(const MapProto & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-285791"></a>

## onnx::MapProto::MapProto

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 413 · function

```
onnx::MapProto::MapProto(MapProto && from)
```

AST · строки 413–416

```
414 Инициализирует — : MapProto()
415 Записывает в *this значение ::std::move(from)
```

<a id="sym-285792"></a>

## onnx::MapProto::operator =

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 418 · function

```
MapProto & onnx::MapProto::operator =(const MapProto & from)
```

Границы Ctags · строки 418–421

```
419 Вызывает CopyFrom(from)
420 Возвращает *this
```

<a id="sym-285793"></a>

## onnx::MapProto::operator =

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 422 · function

```
MapProto & onnx::MapProto::operator =(MapProto && from)
```

Границы Ctags с фрагментами · строки 422–434

```
423 Если (this == &from)
423   Возвращает *this
424 Если (GetOwningArena() == from.GetOwningArena() #ifdef PROTOBUF_FORCE_COPY_IN_MOVE && GetOwningArena() != nullptr #endif // !PROTOBUF_FORCE_COPY_IN_MOVE )
429   Вызывает InternalSwap(&from)
430 Иначе
431   Вызывает CopyFrom(from)
433 Возвращает *this
```

<a id="sym-285794"></a>

## onnx::MapProto::unknown_fields

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 436 · function

```
const std::string & onnx::MapProto::unknown_fields() const
```

Границы Ctags · строки 436–438

```
437 Возвращает _internal_metadata_.unknown_fields<std::string>(::PROTOBUF_NAMESPACE_ID::internal::GetEmptyString)
```

<a id="sym-285795"></a>

## onnx::MapProto::mutable_unknown_fields

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 439 · function

```
std::string * onnx::MapProto::mutable_unknown_fields()
```

AST · строки 439–441

```
440 Возвращает _internal_metadata_.mutable_unknown_fields<std::string>()
```

<a id="sym-285796"></a>

## onnx::MapProto::default_instance

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 443 · function

```
const MapProto & onnx::MapProto::default_instance()
```

Границы Ctags · строки 443–445

```
444 Возвращает *internal_default_instance()
```

<a id="sym-285797"></a>

## onnx::MapProto::internal_default_instance

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 446 · function

```
const MapProto * onnx::MapProto::internal_default_instance()
```

AST · строки 446–449

```
447 Возвращает reinterpret_cast<const MapProto*>( &_MapProto_default_instance_)
```

<a id="sym-285798"></a>

## onnx::swap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 453 · function

```
void onnx::swap(MapProto & a,MapProto & b)
```

Передаёт управление a.Swap с аргументами &b. Сам вызов записан как отдельная инструкция.

AST · строки 453–455

```
454 Вызывает a.Swap(&b)
```

<a id="sym-285799"></a>

## onnx::MapProto::Swap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 456 · function

```
void onnx::MapProto::Swap(MapProto * other)
```

Текст тела в диапазоне Ctags · строки 456–468

```
457 Условие в исходнике — if (other == this) return;
458 Директива препроцессора — #ifdef PROTOBUF_FORCE_COPY_IN_SWAP
459 Условие в исходнике — if (GetOwningArena() != nullptr &&
460 Строка реализации — GetOwningArena() == other->GetOwningArena()) {
461 Директива препроцессора — #else  // PROTOBUF_FORCE_COPY_IN_SWAP
462 Условие в исходнике — if (GetOwningArena() == other->GetOwningArena()) {
463 Директива препроцессора — #endif  // !PROTOBUF_FORCE_COPY_IN_SWAP
464 Строка реализации — InternalSwap(other);
465 Строка реализации — } else {
466 Строка реализации — ::PROTOBUF_NAMESPACE_ID::internal::GenericSwap(this, other);
```

<a id="sym-285800"></a>

## onnx::MapProto::UnsafeArenaSwap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 469 · function

```
void onnx::MapProto::UnsafeArenaSwap(MapProto * other)
```

AST · строки 469–473

```
470 Если (other == this)
470   Завершает вызов без значения
471 Вызывает GOOGLE_DCHECK(GetOwningArena() == other->GetOwningArena())
472 Вызывает InternalSwap(other)
```

<a id="sym-285801"></a>

## onnx::MapProto::New

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 477 · function

```
MapProto * onnx::MapProto::New(::PROTOBUF_NAMESPACE_ID::Arena * arena=nullptr) const
```

AST · строки 477–479

```
478 Возвращает CreateMaybeMessage<MapProto>(arena)
```

<a id="sym-285802"></a>

## onnx::MapProto::CheckTypeAndMergeFrom

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 480 · prototype

```
void onnx::MapProto::CheckTypeAndMergeFrom(const::PROTOBUF_NAMESPACE_ID::MessageLite & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-285803"></a>

## onnx::MapProto::CopyFrom

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 481 · prototype

```
void onnx::MapProto::CopyFrom(const MapProto & from)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 419](symbols-0286.md#sym-285792) · [строка 431](symbols-0286.md#sym-285793)

<a id="sym-285804"></a>

## onnx::MapProto::MergeFrom

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 482 · prototype

```
void onnx::MapProto::MergeFrom(const MapProto & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-285805"></a>

## onnx::MapProto::Clear

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 483 · prototype

```
PROTOBUF_ATTRIBUTE_REINITIALIZES void onnx::MapProto::Clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-285806"></a>

## onnx::MapProto::IsInitialized

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 484 · prototype

```
bool onnx::MapProto::IsInitialized() const
```

Реализация для этой записи пока не установлена.

<a id="sym-285807"></a>

## onnx::MapProto::ByteSizeLong

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 486 · prototype

```
size_t onnx::MapProto::ByteSizeLong() const
```

Реализация для этой записи пока не установлена.

<a id="sym-285808"></a>

## onnx::MapProto::_InternalParse

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 487 · prototype

```
const char * onnx::MapProto::_InternalParse(const char * ptr,::PROTOBUF_NAMESPACE_ID::internal::ParseContext * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-285809"></a>

## onnx::MapProto::_InternalSerialize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 488 · prototype

```
uint8_t * onnx::MapProto::_InternalSerialize(uint8_t * target,::PROTOBUF_NAMESPACE_ID::io::EpsCopyOutputStream * stream) const
```

Реализация для этой записи пока не установлена.

<a id="sym-285810"></a>

## onnx::MapProto::GetCachedSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 490 · function

```
int onnx::MapProto::GetCachedSize() const
```

Возвращает результат _cached_size_.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 490–490

```
490 Возвращает _cached_size_.Get()
```

<a id="sym-285811"></a>

## onnx::MapProto::SharedCtor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 493 · prototype

```
void onnx::MapProto::SharedCtor()
```

Реализация для этой записи пока не установлена.

<a id="sym-285812"></a>

## onnx::MapProto::SharedDtor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 494 · prototype

```
void onnx::MapProto::SharedDtor()
```

Реализация для этой записи пока не установлена.

<a id="sym-285813"></a>

## onnx::MapProto::SetCachedSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 495 · prototype

```
void onnx::MapProto::SetCachedSize(int size) const
```

Реализация для этой записи пока не установлена.

<a id="sym-285814"></a>

## onnx::MapProto::InternalSwap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 496 · prototype

```
void onnx::MapProto::InternalSwap(MapProto * other)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 429](symbols-0286.md#sym-285793) · [строка 472](symbols-0286.md#sym-285800)

<a id="sym-285815"></a>

## onnx::MapProto::FullMessageName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 500 · function

```
::PROTOBUF_NAMESPACE_ID::StringPiece onnx::MapProto::FullMessageName()
```

AST · строки 500–502

```
501 Возвращает "onnx.MapProto"
```

<a id="sym-285816"></a>

## onnx::MapProto::MapProto

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 504 · prototype

```
onnx::MapProto::MapProto(::PROTOBUF_NAMESPACE_ID::Arena * arena,bool is_message_owned=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-285817"></a>

## onnx::MapProto::GetTypeName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 508 · prototype

```
std::string onnx::MapProto::GetTypeName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-285818"></a>

## onnx::MapProto::keys_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 522 · prototype

```
int onnx::MapProto::keys_size() const
```

[Разбор связанной реализации](symbols-0287.md#sym-286068)

Комментарий исходника

```
repeated int64 keys = 3;
```

<a id="sym-285819"></a>

## onnx::MapProto::_internal_keys_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 524 · prototype

```
int onnx::MapProto::_internal_keys_size() const
```

[Разбор связанной реализации](symbols-0287.md#sym-286067)

<a id="sym-285820"></a>

## onnx::MapProto::clear_keys

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 526 · prototype

```
void onnx::MapProto::clear_keys()
```

[Разбор связанной реализации](symbols-0287.md#sym-286069)

<a id="sym-285821"></a>

## onnx::MapProto::_internal_keys

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 528 · prototype

```
int64_t onnx::MapProto::_internal_keys(int index) const
```

[Разбор связанной реализации](symbols-0287.md#sym-286070)

<a id="sym-285822"></a>

## onnx::MapProto::_internal_keys

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 530 · prototype

```
const::PROTOBUF_NAMESPACE_ID::RepeatedField<int64_t> & onnx::MapProto::_internal_keys() const
```

[Разбор связанной реализации](symbols-0287.md#sym-286075)

<a id="sym-285823"></a>

## onnx::MapProto::_internal_add_keys

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 531 · prototype

```
void onnx::MapProto::_internal_add_keys(int64_t value)
```

[Разбор связанной реализации](symbols-0287.md#sym-286073)

<a id="sym-285824"></a>

## onnx::MapProto::_internal_mutable_keys

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 533 · prototype

```
::PROTOBUF_NAMESPACE_ID::RepeatedField<int64_t> * onnx::MapProto::_internal_mutable_keys()
```

[Разбор связанной реализации](symbols-0287.md#sym-286077)

<a id="sym-285825"></a>

## onnx::MapProto::keys

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 535 · prototype

```
int64_t onnx::MapProto::keys(int index) const
```

[Разбор связанной реализации](symbols-0287.md#sym-286071)

<a id="sym-285826"></a>

## onnx::MapProto::set_keys

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 536 · prototype

```
void onnx::MapProto::set_keys(int index,int64_t value)
```

[Разбор связанной реализации](symbols-0287.md#sym-286072)

<a id="sym-285827"></a>

## onnx::MapProto::add_keys

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 537 · prototype

```
void onnx::MapProto::add_keys(int64_t value)
```

[Разбор связанной реализации](symbols-0287.md#sym-286074)

<a id="sym-285828"></a>

## onnx::MapProto::keys

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 539 · prototype

```
const::PROTOBUF_NAMESPACE_ID::RepeatedField<int64_t> & onnx::MapProto::keys() const
```

[Разбор связанной реализации](symbols-0287.md#sym-286076)

<a id="sym-285829"></a>

## onnx::MapProto::mutable_keys

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 541 · prototype

```
::PROTOBUF_NAMESPACE_ID::RepeatedField<int64_t> * onnx::MapProto::mutable_keys()
```

[Разбор связанной реализации](symbols-0287.md#sym-286078)

<a id="sym-285830"></a>

## onnx::MapProto::string_keys_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 544 · prototype

```
int onnx::MapProto::string_keys_size() const
```

[Разбор связанной реализации](symbols-0287.md#sym-286080)

Комментарий исходника

```
repeated bytes string_keys = 4;
```

<a id="sym-285831"></a>

## onnx::MapProto::_internal_string_keys_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 546 · prototype

```
int onnx::MapProto::_internal_string_keys_size() const
```

[Разбор связанной реализации](symbols-0287.md#sym-286079)

<a id="sym-285832"></a>

## onnx::MapProto::clear_string_keys

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 548 · prototype

```
void onnx::MapProto::clear_string_keys()
```

[Разбор связанной реализации](symbols-0287.md#sym-286081)

<a id="sym-285833"></a>

## onnx::MapProto::string_keys

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 549 · prototype

```
const std::string & onnx::MapProto::string_keys(int index) const
```

[Разбор связанной реализации](symbols-0287.md#sym-286084)

<a id="sym-285834"></a>

## onnx::MapProto::mutable_string_keys

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 550 · prototype

```
std::string * onnx::MapProto::mutable_string_keys(int index)
```

[Разбор связанной реализации](symbols-0287.md#sym-286085)

<a id="sym-285835"></a>

## onnx::MapProto::set_string_keys

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 551 · prototype

```
void onnx::MapProto::set_string_keys(int index,const std::string & value)
```

[Разбор связанной реализации](symbols-0287.md#sym-286086)

<a id="sym-285836"></a>

## onnx::MapProto::set_string_keys

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 552 · prototype

```
void onnx::MapProto::set_string_keys(int index,std::string && value)
```

[Разбор связанной реализации](symbols-0287.md#sym-286087)

<a id="sym-285837"></a>

## onnx::MapProto::set_string_keys

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 553 · prototype

```
void onnx::MapProto::set_string_keys(int index,const char * value)
```

[Разбор связанной реализации](symbols-0287.md#sym-286088)

<a id="sym-285838"></a>

## onnx::MapProto::set_string_keys

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 554 · prototype

```
void onnx::MapProto::set_string_keys(int index,const void * value,size_t size)
```

[Разбор связанной реализации](symbols-0287.md#sym-286089)

<a id="sym-285839"></a>

## onnx::MapProto::add_string_keys

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 555 · prototype

```
std::string * onnx::MapProto::add_string_keys()
```

[Разбор связанной реализации](symbols-0287.md#sym-286082)

<a id="sym-285840"></a>

## onnx::MapProto::add_string_keys

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 556 · prototype

```
void onnx::MapProto::add_string_keys(const std::string & value)
```

[Разбор связанной реализации](symbols-0287.md#sym-286091)

<a id="sym-285841"></a>

## onnx::MapProto::add_string_keys

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 557 · prototype

```
void onnx::MapProto::add_string_keys(std::string && value)
```

[Разбор связанной реализации](symbols-0287.md#sym-286092)

<a id="sym-285842"></a>

## onnx::MapProto::add_string_keys

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 558 · prototype

```
void onnx::MapProto::add_string_keys(const char * value)
```

[Разбор связанной реализации](symbols-0287.md#sym-286093)

<a id="sym-285843"></a>

## onnx::MapProto::add_string_keys

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 559 · prototype

```
void onnx::MapProto::add_string_keys(const void * value,size_t size)
```

[Разбор связанной реализации](symbols-0287.md#sym-286094)

<a id="sym-285844"></a>

## onnx::MapProto::string_keys

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 560 · prototype

```
const::PROTOBUF_NAMESPACE_ID::RepeatedPtrField<std::string> & onnx::MapProto::string_keys() const
```

[Разбор связанной реализации](symbols-0287.md#sym-286095)

<a id="sym-285845"></a>

## onnx::MapProto::mutable_string_keys

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 561 · prototype

```
::PROTOBUF_NAMESPACE_ID::RepeatedPtrField<std::string> * onnx::MapProto::mutable_string_keys()
```

[Разбор связанной реализации](symbols-0287.md#sym-286096)

<a id="sym-285846"></a>

## onnx::MapProto::_internal_string_keys

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 563 · prototype

```
const std::string & onnx::MapProto::_internal_string_keys(int index) const
```

[Разбор связанной реализации](symbols-0287.md#sym-286083)

<a id="sym-285847"></a>

## onnx::MapProto::_internal_add_string_keys

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 564 · prototype

```
std::string * onnx::MapProto::_internal_add_string_keys()
```

[Разбор связанной реализации](symbols-0287.md#sym-286090)

<a id="sym-285848"></a>

## onnx::MapProto::has_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 568 · prototype

```
bool onnx::MapProto::has_name() const
```

[Разбор связанной реализации](symbols-0287.md#sym-286050)

Комментарий исходника

```
optional string name = 1;
```

<a id="sym-285849"></a>

## onnx::MapProto::_internal_has_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 570 · prototype

```
bool onnx::MapProto::_internal_has_name() const
```

[Разбор связанной реализации](symbols-0287.md#sym-286049)

<a id="sym-285850"></a>

## onnx::MapProto::clear_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 572 · prototype

```
void onnx::MapProto::clear_name()
```

[Разбор связанной реализации](symbols-0287.md#sym-286051)

<a id="sym-285851"></a>

## onnx::MapProto::name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 573 · prototype

```
const std::string & onnx::MapProto::name() const
```

[Разбор связанной реализации](symbols-0287.md#sym-286052)

<a id="sym-285852"></a>

## onnx::MapProto::set_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 575 · prototype

```
void onnx::MapProto::set_name(ArgT0 && arg0,ArgT...args)
```

Реализация для этой записи пока не установлена.

<a id="sym-285853"></a>

## onnx::MapProto::mutable_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 576 · prototype

```
std::string * onnx::MapProto::mutable_name()
```

[Разбор связанной реализации](symbols-0287.md#sym-286054)

<a id="sym-285854"></a>

## onnx::MapProto::release_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 577 · prototype

```
PROTOBUF_NODISCARD std::string * onnx::MapProto::release_name()
```

Реализация для этой записи пока не установлена.

<a id="sym-285855"></a>

## onnx::MapProto::set_allocated_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 578 · prototype

```
void onnx::MapProto::set_allocated_name(std::string * name)
```

[Разбор связанной реализации](symbols-0287.md#sym-286059)

<a id="sym-285856"></a>

## onnx::MapProto::_internal_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 580 · prototype

```
const std::string & onnx::MapProto::_internal_name() const
```

[Разбор связанной реализации](symbols-0287.md#sym-286055)

<a id="sym-285857"></a>

## onnx::MapProto::_internal_set_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 581 · prototype

```
PROTOBUF_ALWAYS_INLINE void onnx::MapProto::_internal_set_name(const std::string & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-285858"></a>

## onnx::MapProto::_internal_mutable_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 582 · prototype

```
std::string * onnx::MapProto::_internal_mutable_name()
```

[Разбор связанной реализации](symbols-0287.md#sym-286057)

<a id="sym-285859"></a>

## onnx::MapProto::has_values

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 586 · prototype

```
bool onnx::MapProto::has_values() const
```

[Разбор связанной реализации](symbols-0287.md#sym-286098)

Комментарий исходника

```
optional .onnx.SequenceProto values = 5;
```

<a id="sym-285860"></a>

## onnx::MapProto::_internal_has_values

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 588 · prototype

```
bool onnx::MapProto::_internal_has_values() const
```

[Разбор связанной реализации](symbols-0287.md#sym-286097)

<a id="sym-285861"></a>

## onnx::MapProto::clear_values

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 590 · prototype

```
void onnx::MapProto::clear_values()
```

[Разбор связанной реализации](symbols-0287.md#sym-286099)

<a id="sym-285862"></a>

## onnx::MapProto::values

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 591 · prototype

```
const::onnx::SequenceProto & onnx::MapProto::values() const
```

[Разбор связанной реализации](symbols-0287.md#sym-286101)

<a id="sym-285863"></a>

## onnx::MapProto::release_values

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 592 · prototype

```
PROTOBUF_NODISCARD::onnx::SequenceProto * onnx::MapProto::release_values()
```

Реализация для этой записи пока не установлена.

<a id="sym-285864"></a>

## onnx::MapProto::mutable_values

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 593 · prototype

```
::onnx::SequenceProto * onnx::MapProto::mutable_values()
```

[Разбор связанной реализации](symbols-0287.md#sym-286106)

<a id="sym-285865"></a>

## onnx::MapProto::set_allocated_values

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 594 · prototype

```
void onnx::MapProto::set_allocated_values(::onnx::SequenceProto * values)
```

[Разбор связанной реализации](symbols-0287.md#sym-286107)

<a id="sym-285866"></a>

## onnx::MapProto::_internal_values

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 596 · prototype

```
const::onnx::SequenceProto & onnx::MapProto::_internal_values() const
```

[Разбор связанной реализации](symbols-0287.md#sym-286100)

<a id="sym-285867"></a>

## onnx::MapProto::_internal_mutable_values

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 597 · prototype

```
::onnx::SequenceProto * onnx::MapProto::_internal_mutable_values()
```

[Разбор связанной реализации](symbols-0287.md#sym-286105)

<a id="sym-285868"></a>

## onnx::MapProto::unsafe_arena_set_allocated_values

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 599 · prototype

```
void onnx::MapProto::unsafe_arena_set_allocated_values(::onnx::SequenceProto * values)
```

[Разбор связанной реализации](symbols-0287.md#sym-286102)

<a id="sym-285869"></a>

## onnx::MapProto::unsafe_arena_release_values

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 601 · prototype

```
::onnx::SequenceProto * onnx::MapProto::unsafe_arena_release_values()
```

[Разбор связанной реализации](symbols-0287.md#sym-286104)

<a id="sym-285870"></a>

## onnx::MapProto::has_key_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 604 · prototype

```
bool onnx::MapProto::has_key_type() const
```

[Разбор связанной реализации](symbols-0287.md#sym-286061)

Комментарий исходника

```
optional int32 key_type = 2;
```

<a id="sym-285871"></a>

## onnx::MapProto::_internal_has_key_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 606 · prototype

```
bool onnx::MapProto::_internal_has_key_type() const
```

[Разбор связанной реализации](symbols-0287.md#sym-286060)

<a id="sym-285872"></a>

## onnx::MapProto::clear_key_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 608 · prototype

```
void onnx::MapProto::clear_key_type()
```

[Разбор связанной реализации](symbols-0287.md#sym-286062)

<a id="sym-285873"></a>

## onnx::MapProto::key_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 609 · prototype

```
int32_t onnx::MapProto::key_type() const
```

[Разбор связанной реализации](symbols-0287.md#sym-286064)

<a id="sym-285874"></a>

## onnx::MapProto::set_key_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 610 · prototype

```
void onnx::MapProto::set_key_type(int32_t value)
```

[Разбор связанной реализации](symbols-0287.md#sym-286066)

<a id="sym-285875"></a>

## onnx::MapProto::_internal_key_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 612 · prototype

```
int32_t onnx::MapProto::_internal_key_type() const
```

[Разбор связанной реализации](symbols-0287.md#sym-286063)

<a id="sym-285876"></a>

## onnx::MapProto::_internal_set_key_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 613 · prototype

```
void onnx::MapProto::_internal_set_key_type(int32_t value)
```

[Разбор связанной реализации](symbols-0287.md#sym-286065)

<a id="sym-285877"></a>

## onnx::OptionalProto::OptionalProto

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 637 · function

```
onnx::OptionalProto::OptionalProto()
```

AST · строки 637–637

```
637 Инициализирует — : OptionalProto(nullptr)
637 Пустое тело функции.
```

<a id="sym-285878"></a>

## onnx::OptionalProto::OptionalProto

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 639 · prototype

```
PROTOBUF_CONSTEXPR onnx::OptionalProto::OptionalProto(::PROTOBUF_NAMESPACE_ID::internal::ConstantInitialized)
```

Реализация для этой записи пока не установлена.

<a id="sym-285879"></a>

## onnx::OptionalProto::OptionalProto

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 641 · prototype

```
onnx::OptionalProto::OptionalProto(const OptionalProto & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-285880"></a>

## onnx::OptionalProto::OptionalProto

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 642 · function

```
onnx::OptionalProto::OptionalProto(OptionalProto && from)
```

AST · строки 642–645

```
643 Инициализирует — : OptionalProto()
644 Записывает в *this значение ::std::move(from)
```

<a id="sym-285881"></a>

## onnx::OptionalProto::operator =

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 647 · function

```
OptionalProto & onnx::OptionalProto::operator =(const OptionalProto & from)
```

Границы Ctags · строки 647–650

```
648 Вызывает CopyFrom(from)
649 Возвращает *this
```

<a id="sym-285882"></a>

## onnx::OptionalProto::operator =

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 651 · function

```
OptionalProto & onnx::OptionalProto::operator =(OptionalProto && from)
```

Границы Ctags с фрагментами · строки 651–663

```
652 Если (this == &from)
652   Возвращает *this
653 Если (GetOwningArena() == from.GetOwningArena() #ifdef PROTOBUF_FORCE_COPY_IN_MOVE && GetOwningArena() != nullptr #endif // !PROTOBUF_FORCE_COPY_IN_MOVE )
658   Вызывает InternalSwap(&from)
659 Иначе
660   Вызывает CopyFrom(from)
662 Возвращает *this
```

<a id="sym-285883"></a>

## onnx::OptionalProto::unknown_fields

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 665 · function

```
const std::string & onnx::OptionalProto::unknown_fields() const
```

Границы Ctags · строки 665–667

```
666 Возвращает _internal_metadata_.unknown_fields<std::string>(::PROTOBUF_NAMESPACE_ID::internal::GetEmptyString)
```

<a id="sym-285884"></a>

## onnx::OptionalProto::mutable_unknown_fields

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 668 · function

```
std::string * onnx::OptionalProto::mutable_unknown_fields()
```

AST · строки 668–670

```
669 Возвращает _internal_metadata_.mutable_unknown_fields<std::string>()
```

<a id="sym-285885"></a>

## onnx::OptionalProto::default_instance

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 672 · function

```
const OptionalProto & onnx::OptionalProto::default_instance()
```

Границы Ctags · строки 672–674

```
673 Возвращает *internal_default_instance()
```

<a id="sym-285886"></a>

## onnx::OptionalProto::internal_default_instance

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 675 · function

```
const OptionalProto * onnx::OptionalProto::internal_default_instance()
```

AST · строки 675–678

```
676 Возвращает reinterpret_cast<const OptionalProto*>( &_OptionalProto_default_instance_)
```

<a id="sym-285887"></a>

## onnx::swap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 682 · function

```
void onnx::swap(OptionalProto & a,OptionalProto & b)
```

Передаёт управление a.Swap с аргументами &b. Сам вызов записан как отдельная инструкция.

AST · строки 682–684

```
683 Вызывает a.Swap(&b)
```

<a id="sym-285888"></a>

## onnx::OptionalProto::Swap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 685 · function

```
void onnx::OptionalProto::Swap(OptionalProto * other)
```

Текст тела в диапазоне Ctags · строки 685–697

```
686 Условие в исходнике — if (other == this) return;
687 Директива препроцессора — #ifdef PROTOBUF_FORCE_COPY_IN_SWAP
688 Условие в исходнике — if (GetOwningArena() != nullptr &&
689 Строка реализации — GetOwningArena() == other->GetOwningArena()) {
690 Директива препроцессора — #else  // PROTOBUF_FORCE_COPY_IN_SWAP
691 Условие в исходнике — if (GetOwningArena() == other->GetOwningArena()) {
692 Директива препроцессора — #endif  // !PROTOBUF_FORCE_COPY_IN_SWAP
693 Строка реализации — InternalSwap(other);
694 Строка реализации — } else {
695 Строка реализации — ::PROTOBUF_NAMESPACE_ID::internal::GenericSwap(this, other);
```

<a id="sym-285889"></a>

## onnx::OptionalProto::UnsafeArenaSwap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 698 · function

```
void onnx::OptionalProto::UnsafeArenaSwap(OptionalProto * other)
```

AST · строки 698–702

```
699 Если (other == this)
699   Завершает вызов без значения
700 Вызывает GOOGLE_DCHECK(GetOwningArena() == other->GetOwningArena())
701 Вызывает InternalSwap(other)
```

<a id="sym-285890"></a>

## onnx::OptionalProto::New

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 706 · function

```
OptionalProto * onnx::OptionalProto::New(::PROTOBUF_NAMESPACE_ID::Arena * arena=nullptr) const
```

AST · строки 706–708

```
707 Возвращает CreateMaybeMessage<OptionalProto>(arena)
```

<a id="sym-285891"></a>

## onnx::OptionalProto::CheckTypeAndMergeFrom

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 709 · prototype

```
void onnx::OptionalProto::CheckTypeAndMergeFrom(const::PROTOBUF_NAMESPACE_ID::MessageLite & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-285892"></a>

## onnx::OptionalProto::CopyFrom

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 710 · prototype

```
void onnx::OptionalProto::CopyFrom(const OptionalProto & from)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 648](symbols-0286.md#sym-285881) · [строка 660](symbols-0286.md#sym-285882)

<a id="sym-285893"></a>

## onnx::OptionalProto::MergeFrom

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 711 · prototype

```
void onnx::OptionalProto::MergeFrom(const OptionalProto & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-285894"></a>

## onnx::OptionalProto::Clear

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 712 · prototype

```
PROTOBUF_ATTRIBUTE_REINITIALIZES void onnx::OptionalProto::Clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-285895"></a>

## onnx::OptionalProto::IsInitialized

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 713 · prototype

```
bool onnx::OptionalProto::IsInitialized() const
```

Реализация для этой записи пока не установлена.

<a id="sym-285896"></a>

## onnx::OptionalProto::ByteSizeLong

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 715 · prototype

```
size_t onnx::OptionalProto::ByteSizeLong() const
```

Реализация для этой записи пока не установлена.

<a id="sym-285897"></a>

## onnx::OptionalProto::_InternalParse

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 716 · prototype

```
const char * onnx::OptionalProto::_InternalParse(const char * ptr,::PROTOBUF_NAMESPACE_ID::internal::ParseContext * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-285898"></a>

## onnx::OptionalProto::_InternalSerialize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 717 · prototype

```
uint8_t * onnx::OptionalProto::_InternalSerialize(uint8_t * target,::PROTOBUF_NAMESPACE_ID::io::EpsCopyOutputStream * stream) const
```

Реализация для этой записи пока не установлена.

<a id="sym-285899"></a>

## onnx::OptionalProto::GetCachedSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 719 · function

```
int onnx::OptionalProto::GetCachedSize() const
```

Возвращает результат _cached_size_.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 719–719

```
719 Возвращает _cached_size_.Get()
```

<a id="sym-285900"></a>

## onnx::OptionalProto::SharedCtor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 722 · prototype

```
void onnx::OptionalProto::SharedCtor()
```

Реализация для этой записи пока не установлена.

<a id="sym-285901"></a>

## onnx::OptionalProto::SharedDtor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 723 · prototype

```
void onnx::OptionalProto::SharedDtor()
```

Реализация для этой записи пока не установлена.

<a id="sym-285902"></a>

## onnx::OptionalProto::SetCachedSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 724 · prototype

```
void onnx::OptionalProto::SetCachedSize(int size) const
```

Реализация для этой записи пока не установлена.

<a id="sym-285903"></a>

## onnx::OptionalProto::InternalSwap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 725 · prototype

```
void onnx::OptionalProto::InternalSwap(OptionalProto * other)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 658](symbols-0286.md#sym-285882) · [строка 701](symbols-0286.md#sym-285889)

<a id="sym-285904"></a>

## onnx::OptionalProto::FullMessageName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 729 · function

```
::PROTOBUF_NAMESPACE_ID::StringPiece onnx::OptionalProto::FullMessageName()
```

AST · строки 729–731

```
730 Возвращает "onnx.OptionalProto"
```

<a id="sym-285905"></a>

## onnx::OptionalProto::OptionalProto

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 733 · prototype

```
onnx::OptionalProto::OptionalProto(::PROTOBUF_NAMESPACE_ID::Arena * arena,bool is_message_owned=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-285906"></a>

## onnx::OptionalProto::GetTypeName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 737 · prototype

```
std::string onnx::OptionalProto::GetTypeName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-285907"></a>

## onnx::OptionalProto::DataType_IsValid

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 754 · function

```
bool onnx::OptionalProto::DataType_IsValid(int value)
```

Возвращает результат OptionalProto_DataType_IsValid с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 754–756

```
755 Возвращает OptionalProto_DataType_IsValid(value)
```

<a id="sym-285908"></a>

## onnx::OptionalProto::DataType_Name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 764 · function

```
const std::string & onnx::OptionalProto::DataType_Name(T enum_t_value)
```

Границы Ctags · строки 764–769

```
765 Операция — static_assert(::std::is_same<T, DataType>::value || ::std::is_integral<T>::value, "Incorrect type passed to function DataType_Name.");
768 Возвращает OptionalProto_DataType_Name(enum_t_value)
```

<a id="sym-285909"></a>

## onnx::OptionalProto::DataType_Parse

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 770 · function

```
bool onnx::OptionalProto::DataType_Parse(::PROTOBUF_NAMESPACE_ID::ConstStringParam name,DataType * value)
```

Возвращает результат OptionalProto_DataType_Parse с аргументами name, value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 770–773

```
772 Возвращает OptionalProto_DataType_Parse(name, value)
```

<a id="sym-285910"></a>

## onnx::OptionalProto::has_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 787 · prototype

```
bool onnx::OptionalProto::has_name() const
```

[Разбор связанной реализации](symbols-0287.md#sym-286109)

Комментарий исходника

```
optional string name = 1;
```

<a id="sym-285911"></a>

## onnx::OptionalProto::_internal_has_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 789 · prototype

```
bool onnx::OptionalProto::_internal_has_name() const
```

[Разбор связанной реализации](symbols-0287.md#sym-286108)

<a id="sym-285912"></a>

## onnx::OptionalProto::clear_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 791 · prototype

```
void onnx::OptionalProto::clear_name()
```

[Разбор связанной реализации](symbols-0287.md#sym-286110)

<a id="sym-285913"></a>

## onnx::OptionalProto::name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 792 · prototype

```
const std::string & onnx::OptionalProto::name() const
```

[Разбор связанной реализации](symbols-0287.md#sym-286111)

<a id="sym-285914"></a>

## onnx::OptionalProto::set_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 794 · prototype

```
void onnx::OptionalProto::set_name(ArgT0 && arg0,ArgT...args)
```

Реализация для этой записи пока не установлена.

<a id="sym-285915"></a>

## onnx::OptionalProto::mutable_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 795 · prototype

```
std::string * onnx::OptionalProto::mutable_name()
```

[Разбор связанной реализации](symbols-0287.md#sym-286113)

<a id="sym-285916"></a>

## onnx::OptionalProto::release_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 796 · prototype

```
PROTOBUF_NODISCARD std::string * onnx::OptionalProto::release_name()
```

Реализация для этой записи пока не установлена.

<a id="sym-285917"></a>

## onnx::OptionalProto::set_allocated_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 797 · prototype

```
void onnx::OptionalProto::set_allocated_name(std::string * name)
```

[Разбор связанной реализации](symbols-0287.md#sym-286118)

<a id="sym-285918"></a>

## onnx::OptionalProto::_internal_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 799 · prototype

```
const std::string & onnx::OptionalProto::_internal_name() const
```

[Разбор связанной реализации](symbols-0287.md#sym-286114)

<a id="sym-285919"></a>

## onnx::OptionalProto::_internal_set_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 800 · prototype

```
PROTOBUF_ALWAYS_INLINE void onnx::OptionalProto::_internal_set_name(const std::string & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-285920"></a>

## onnx::OptionalProto::_internal_mutable_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 801 · prototype

```
std::string * onnx::OptionalProto::_internal_mutable_name()
```

[Разбор связанной реализации](symbols-0287.md#sym-286116)

<a id="sym-285921"></a>

## onnx::OptionalProto::has_tensor_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 805 · prototype

```
bool onnx::OptionalProto::has_tensor_value() const
```

[Разбор связанной реализации](symbols-0287.md#sym-286127)

Комментарий исходника

```
optional .onnx.TensorProto tensor_value = 3;
```

<a id="sym-285922"></a>

## onnx::OptionalProto::_internal_has_tensor_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 807 · prototype

```
bool onnx::OptionalProto::_internal_has_tensor_value() const
```

[Разбор связанной реализации](symbols-0287.md#sym-286126)

<a id="sym-285923"></a>

## onnx::OptionalProto::clear_tensor_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 809 · prototype

```
void onnx::OptionalProto::clear_tensor_value()
```

Реализация для этой записи пока не установлена.

<a id="sym-285924"></a>

## onnx::OptionalProto::tensor_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 810 · prototype

```
const::onnx::TensorProto & onnx::OptionalProto::tensor_value() const
```

[Разбор связанной реализации](symbols-0287.md#sym-286129)

<a id="sym-285925"></a>

## onnx::OptionalProto::release_tensor_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 811 · prototype

```
PROTOBUF_NODISCARD::onnx::TensorProto * onnx::OptionalProto::release_tensor_value()
```

Реализация для этой записи пока не установлена.

<a id="sym-285926"></a>

## onnx::OptionalProto::mutable_tensor_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 812 · prototype

```
::onnx::TensorProto * onnx::OptionalProto::mutable_tensor_value()
```

[Разбор связанной реализации](symbols-0287.md#sym-286134)

<a id="sym-285927"></a>

## onnx::OptionalProto::set_allocated_tensor_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 813 · prototype

```
void onnx::OptionalProto::set_allocated_tensor_value(::onnx::TensorProto * tensor_value)
```

[Разбор связанной реализации](symbols-0287.md#sym-286135)

<a id="sym-285928"></a>

## onnx::OptionalProto::_internal_tensor_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 815 · prototype

```
const::onnx::TensorProto & onnx::OptionalProto::_internal_tensor_value() const
```

[Разбор связанной реализации](symbols-0287.md#sym-286128)

<a id="sym-285929"></a>

## onnx::OptionalProto::_internal_mutable_tensor_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 816 · prototype

```
::onnx::TensorProto * onnx::OptionalProto::_internal_mutable_tensor_value()
```

[Разбор связанной реализации](symbols-0287.md#sym-286133)

<a id="sym-285930"></a>

## onnx::OptionalProto::unsafe_arena_set_allocated_tensor_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 818 · prototype

```
void onnx::OptionalProto::unsafe_arena_set_allocated_tensor_value(::onnx::TensorProto * tensor_value)
```

[Разбор связанной реализации](symbols-0287.md#sym-286130)

<a id="sym-285931"></a>

## onnx::OptionalProto::unsafe_arena_release_tensor_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 820 · prototype

```
::onnx::TensorProto * onnx::OptionalProto::unsafe_arena_release_tensor_value()
```

[Разбор связанной реализации](symbols-0287.md#sym-286132)

<a id="sym-285932"></a>

## onnx::OptionalProto::has_sparse_tensor_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 823 · prototype

```
bool onnx::OptionalProto::has_sparse_tensor_value() const
```

[Разбор связанной реализации](symbols-0287.md#sym-286137)

Комментарий исходника

```
optional .onnx.SparseTensorProto sparse_tensor_value = 4;
```

<a id="sym-285933"></a>

## onnx::OptionalProto::_internal_has_sparse_tensor_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 825 · prototype

```
bool onnx::OptionalProto::_internal_has_sparse_tensor_value() const
```

[Разбор связанной реализации](symbols-0287.md#sym-286136)

<a id="sym-285934"></a>

## onnx::OptionalProto::clear_sparse_tensor_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 827 · prototype

```
void onnx::OptionalProto::clear_sparse_tensor_value()
```

Реализация для этой записи пока не установлена.

<a id="sym-285935"></a>

## onnx::OptionalProto::sparse_tensor_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 828 · prototype

```
const::onnx::SparseTensorProto & onnx::OptionalProto::sparse_tensor_value() const
```

[Разбор связанной реализации](symbols-0287.md#sym-286139)

<a id="sym-285936"></a>

## onnx::OptionalProto::release_sparse_tensor_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 829 · prototype

```
PROTOBUF_NODISCARD::onnx::SparseTensorProto * onnx::OptionalProto::release_sparse_tensor_value()
```

Реализация для этой записи пока не установлена.

<a id="sym-285937"></a>

## onnx::OptionalProto::mutable_sparse_tensor_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 830 · prototype

```
::onnx::SparseTensorProto * onnx::OptionalProto::mutable_sparse_tensor_value()
```

[Разбор связанной реализации](symbols-0287.md#sym-286144)

<a id="sym-285938"></a>

## onnx::OptionalProto::set_allocated_sparse_tensor_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 831 · prototype

```
void onnx::OptionalProto::set_allocated_sparse_tensor_value(::onnx::SparseTensorProto * sparse_tensor_value)
```

[Разбор связанной реализации](symbols-0287.md#sym-286145)

<a id="sym-285939"></a>

## onnx::OptionalProto::_internal_sparse_tensor_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 833 · prototype

```
const::onnx::SparseTensorProto & onnx::OptionalProto::_internal_sparse_tensor_value() const
```

[Разбор связанной реализации](symbols-0287.md#sym-286138)

<a id="sym-285940"></a>

## onnx::OptionalProto::_internal_mutable_sparse_tensor_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 834 · prototype

```
::onnx::SparseTensorProto * onnx::OptionalProto::_internal_mutable_sparse_tensor_value()
```

[Разбор связанной реализации](symbols-0287.md#sym-286143)

<a id="sym-285941"></a>

## onnx::OptionalProto::unsafe_arena_set_allocated_sparse_tensor_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 836 · prototype

```
void onnx::OptionalProto::unsafe_arena_set_allocated_sparse_tensor_value(::onnx::SparseTensorProto * sparse_tensor_value)
```

[Разбор связанной реализации](symbols-0287.md#sym-286140)

<a id="sym-285942"></a>

## onnx::OptionalProto::unsafe_arena_release_sparse_tensor_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 838 · prototype

```
::onnx::SparseTensorProto * onnx::OptionalProto::unsafe_arena_release_sparse_tensor_value()
```

[Разбор связанной реализации](symbols-0287.md#sym-286142)

<a id="sym-285943"></a>

## onnx::OptionalProto::has_sequence_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 841 · prototype

```
bool onnx::OptionalProto::has_sequence_value() const
```

[Разбор связанной реализации](symbols-0287.md#sym-286147)

Комментарий исходника

```
optional .onnx.SequenceProto sequence_value = 5;
```

<a id="sym-285944"></a>

## onnx::OptionalProto::_internal_has_sequence_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 843 · prototype

```
bool onnx::OptionalProto::_internal_has_sequence_value() const
```

[Разбор связанной реализации](symbols-0287.md#sym-286146)

<a id="sym-285945"></a>

## onnx::OptionalProto::clear_sequence_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 845 · prototype

```
void onnx::OptionalProto::clear_sequence_value()
```

[Разбор связанной реализации](symbols-0287.md#sym-286148)

<a id="sym-285946"></a>

## onnx::OptionalProto::sequence_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 846 · prototype

```
const::onnx::SequenceProto & onnx::OptionalProto::sequence_value() const
```

[Разбор связанной реализации](symbols-0287.md#sym-286150)

<a id="sym-285947"></a>

## onnx::OptionalProto::release_sequence_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 847 · prototype

```
PROTOBUF_NODISCARD::onnx::SequenceProto * onnx::OptionalProto::release_sequence_value()
```

Реализация для этой записи пока не установлена.

<a id="sym-285948"></a>

## onnx::OptionalProto::mutable_sequence_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 848 · prototype

```
::onnx::SequenceProto * onnx::OptionalProto::mutable_sequence_value()
```

[Разбор связанной реализации](symbols-0287.md#sym-286155)

<a id="sym-285949"></a>

## onnx::OptionalProto::set_allocated_sequence_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 849 · prototype

```
void onnx::OptionalProto::set_allocated_sequence_value(::onnx::SequenceProto * sequence_value)
```

[Разбор связанной реализации](symbols-0287.md#sym-286156)

<a id="sym-285950"></a>

## onnx::OptionalProto::_internal_sequence_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 851 · prototype

```
const::onnx::SequenceProto & onnx::OptionalProto::_internal_sequence_value() const
```

[Разбор связанной реализации](symbols-0287.md#sym-286149)

<a id="sym-285951"></a>

## onnx::OptionalProto::_internal_mutable_sequence_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 852 · prototype

```
::onnx::SequenceProto * onnx::OptionalProto::_internal_mutable_sequence_value()
```

[Разбор связанной реализации](symbols-0287.md#sym-286154)

<a id="sym-285952"></a>

## onnx::OptionalProto::unsafe_arena_set_allocated_sequence_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 854 · prototype

```
void onnx::OptionalProto::unsafe_arena_set_allocated_sequence_value(::onnx::SequenceProto * sequence_value)
```

[Разбор связанной реализации](symbols-0287.md#sym-286151)

<a id="sym-285953"></a>

## onnx::OptionalProto::unsafe_arena_release_sequence_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 856 · prototype

```
::onnx::SequenceProto * onnx::OptionalProto::unsafe_arena_release_sequence_value()
```

[Разбор связанной реализации](symbols-0287.md#sym-286153)

<a id="sym-285954"></a>

## onnx::OptionalProto::has_map_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 859 · prototype

```
bool onnx::OptionalProto::has_map_value() const
```

[Разбор связанной реализации](symbols-0287.md#sym-286158)

Комментарий исходника

```
optional .onnx.MapProto map_value = 6;
```

<a id="sym-285955"></a>

## onnx::OptionalProto::_internal_has_map_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 861 · prototype

```
bool onnx::OptionalProto::_internal_has_map_value() const
```

[Разбор связанной реализации](symbols-0287.md#sym-286157)

<a id="sym-285956"></a>

## onnx::OptionalProto::clear_map_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 863 · prototype

```
void onnx::OptionalProto::clear_map_value()
```

[Разбор связанной реализации](symbols-0287.md#sym-286159)

<a id="sym-285957"></a>

## onnx::OptionalProto::map_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 864 · prototype

```
const::onnx::MapProto & onnx::OptionalProto::map_value() const
```

[Разбор связанной реализации](symbols-0287.md#sym-286161)

<a id="sym-285958"></a>

## onnx::OptionalProto::release_map_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 865 · prototype

```
PROTOBUF_NODISCARD::onnx::MapProto * onnx::OptionalProto::release_map_value()
```

Реализация для этой записи пока не установлена.

<a id="sym-285959"></a>

## onnx::OptionalProto::mutable_map_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 866 · prototype

```
::onnx::MapProto * onnx::OptionalProto::mutable_map_value()
```

[Разбор связанной реализации](symbols-0287.md#sym-286166)

<a id="sym-285960"></a>

## onnx::OptionalProto::set_allocated_map_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 867 · prototype

```
void onnx::OptionalProto::set_allocated_map_value(::onnx::MapProto * map_value)
```

[Разбор связанной реализации](symbols-0287.md#sym-286167)

<a id="sym-285961"></a>

## onnx::OptionalProto::_internal_map_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 869 · prototype

```
const::onnx::MapProto & onnx::OptionalProto::_internal_map_value() const
```

[Разбор связанной реализации](symbols-0287.md#sym-286160)

<a id="sym-285962"></a>

## onnx::OptionalProto::_internal_mutable_map_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 870 · prototype

```
::onnx::MapProto * onnx::OptionalProto::_internal_mutable_map_value()
```

[Разбор связанной реализации](symbols-0287.md#sym-286165)

<a id="sym-285963"></a>

## onnx::OptionalProto::unsafe_arena_set_allocated_map_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 872 · prototype

```
void onnx::OptionalProto::unsafe_arena_set_allocated_map_value(::onnx::MapProto * map_value)
```

[Разбор связанной реализации](symbols-0287.md#sym-286162)

<a id="sym-285964"></a>

## onnx::OptionalProto::unsafe_arena_release_map_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 874 · prototype

```
::onnx::MapProto * onnx::OptionalProto::unsafe_arena_release_map_value()
```

[Разбор связанной реализации](symbols-0287.md#sym-286164)

<a id="sym-285965"></a>

## onnx::OptionalProto::has_optional_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 877 · prototype

```
bool onnx::OptionalProto::has_optional_value() const
```

[Разбор связанной реализации](symbols-0287.md#sym-286169)

Комментарий исходника

```
optional .onnx.OptionalProto optional_value = 7;
```

<a id="sym-285966"></a>

## onnx::OptionalProto::_internal_has_optional_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 879 · prototype

```
bool onnx::OptionalProto::_internal_has_optional_value() const
```

[Разбор связанной реализации](symbols-0287.md#sym-286168)

<a id="sym-285967"></a>

## onnx::OptionalProto::clear_optional_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 881 · prototype

```
void onnx::OptionalProto::clear_optional_value()
```

[Разбор связанной реализации](symbols-0287.md#sym-286170)

<a id="sym-285968"></a>

## onnx::OptionalProto::optional_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 882 · prototype

```
const::onnx::OptionalProto & onnx::OptionalProto::optional_value() const
```

[Разбор связанной реализации](symbols-0287.md#sym-286172)

<a id="sym-285969"></a>

## onnx::OptionalProto::release_optional_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 883 · prototype

```
PROTOBUF_NODISCARD::onnx::OptionalProto * onnx::OptionalProto::release_optional_value()
```

Реализация для этой записи пока не установлена.

<a id="sym-285970"></a>

## onnx::OptionalProto::mutable_optional_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 884 · prototype

```
::onnx::OptionalProto * onnx::OptionalProto::mutable_optional_value()
```

[Разбор связанной реализации](symbols-0287.md#sym-286177)

<a id="sym-285971"></a>

## onnx::OptionalProto::set_allocated_optional_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 885 · prototype

```
void onnx::OptionalProto::set_allocated_optional_value(::onnx::OptionalProto * optional_value)
```

[Разбор связанной реализации](symbols-0287.md#sym-286178)

<a id="sym-285972"></a>

## onnx::OptionalProto::_internal_optional_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 887 · prototype

```
const::onnx::OptionalProto & onnx::OptionalProto::_internal_optional_value() const
```

[Разбор связанной реализации](symbols-0287.md#sym-286171)

<a id="sym-285973"></a>

## onnx::OptionalProto::_internal_mutable_optional_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 888 · prototype

```
::onnx::OptionalProto * onnx::OptionalProto::_internal_mutable_optional_value()
```

[Разбор связанной реализации](symbols-0287.md#sym-286176)

<a id="sym-285974"></a>

## onnx::OptionalProto::unsafe_arena_set_allocated_optional_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 890 · prototype

```
void onnx::OptionalProto::unsafe_arena_set_allocated_optional_value(::onnx::OptionalProto * optional_value)
```

[Разбор связанной реализации](symbols-0287.md#sym-286173)

<a id="sym-285975"></a>

## onnx::OptionalProto::unsafe_arena_release_optional_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 892 · prototype

```
::onnx::OptionalProto * onnx::OptionalProto::unsafe_arena_release_optional_value()
```

[Разбор связанной реализации](symbols-0287.md#sym-286175)

<a id="sym-285976"></a>

## onnx::OptionalProto::has_elem_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 895 · prototype

```
bool onnx::OptionalProto::has_elem_type() const
```

[Разбор связанной реализации](symbols-0287.md#sym-286120)

Комментарий исходника

```
optional int32 elem_type = 2;
```

<a id="sym-285977"></a>

## onnx::OptionalProto::_internal_has_elem_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 897 · prototype

```
bool onnx::OptionalProto::_internal_has_elem_type() const
```

[Разбор связанной реализации](symbols-0287.md#sym-286119)

<a id="sym-285978"></a>

## onnx::OptionalProto::clear_elem_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 899 · prototype

```
void onnx::OptionalProto::clear_elem_type()
```

[Разбор связанной реализации](symbols-0287.md#sym-286121)

<a id="sym-285979"></a>

## onnx::OptionalProto::elem_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 900 · prototype

```
int32_t onnx::OptionalProto::elem_type() const
```

[Разбор связанной реализации](symbols-0287.md#sym-286123)

<a id="sym-285980"></a>

## onnx::OptionalProto::set_elem_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 901 · prototype

```
void onnx::OptionalProto::set_elem_type(int32_t value)
```

[Разбор связанной реализации](symbols-0287.md#sym-286125)

<a id="sym-285981"></a>

## onnx::OptionalProto::_internal_elem_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 903 · prototype

```
int32_t onnx::OptionalProto::_internal_elem_type() const
```

[Разбор связанной реализации](symbols-0287.md#sym-286122)

<a id="sym-285982"></a>

## onnx::OptionalProto::_internal_set_elem_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 904 · prototype

```
void onnx::OptionalProto::_internal_set_elem_type(int32_t value)
```

[Разбор связанной реализации](symbols-0287.md#sym-286124)

<a id="sym-285983"></a>

## onnx::SequenceProto::_internal_has_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 937 · function

```
bool onnx::SequenceProto::_internal_has_name() const
```

AST · строки 937–940

```
938 Объявляет — bool value = (_has_bits_[0] & 0x00000001u) != 0;
939 Возвращает value
```

<a id="sym-285984"></a>

## onnx::SequenceProto::has_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 941 · function

```
bool onnx::SequenceProto::has_name() const
```

Возвращает результат _internal_has_name без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 941–943

```
942 Возвращает _internal_has_name()
```

<a id="sym-285985"></a>

## onnx::SequenceProto::clear_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 944 · function

```
void onnx::SequenceProto::clear_name()
```

AST · строки 944–947

```
945 Вызывает name_.ClearToEmpty()
946 Обновляет _has_bits_[0] операцией &= с ~0x00000001u
```

<a id="sym-285986"></a>

## onnx::SequenceProto::name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 948 · function

```
const std::string & onnx::SequenceProto::name() const
```

Возвращает результат _internal_name без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 948–951

```
950 Возвращает _internal_name()
```

<a id="sym-285987"></a>

## onnx::SequenceProto::set_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 954 · function

```
PROTOBUF_ALWAYS_INLINE void onnx::SequenceProto::set_name(ArgT0 && arg0,ArgT...args)
```

AST · строки 954–958

```
955 Обновляет _has_bits_[0] операцией |= с 0x00000001u
956 Вызывает name_.Set(static_cast<ArgT0 &&>(arg0), args..., GetArenaForAllocation())
```

<a id="sym-285988"></a>

## onnx::SequenceProto::mutable_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 959 · function

```
std::string * onnx::SequenceProto::mutable_name()
```

AST · строки 959–963

```
960 Объявляет — std::string* _s = _internal_mutable_name();
962 Возвращает _s
```

<a id="sym-285989"></a>

## onnx::SequenceProto::_internal_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 964 · function

```
const std::string & onnx::SequenceProto::_internal_name() const
```

Возвращает результат name_.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 964–966

```
965 Возвращает name_.Get()
```

<a id="sym-285990"></a>

## onnx::SequenceProto::_internal_set_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 967 · function

```
void onnx::SequenceProto::_internal_set_name(const std::string & value)
```

AST · строки 967–970

```
968 Обновляет _has_bits_[0] операцией |= с 0x00000001u
969 Вызывает name_.Set(value, GetArenaForAllocation())
```

<a id="sym-285991"></a>

## onnx::SequenceProto::_internal_mutable_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 971 · function

```
std::string * onnx::SequenceProto::_internal_mutable_name()
```

AST · строки 971–974

```
972 Обновляет _has_bits_[0] операцией |= с 0x00000001u
973 Возвращает name_.Mutable(GetArenaForAllocation())
```

<a id="sym-285992"></a>

## onnx::SequenceProto::release_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 975 · function

```
std::string * onnx::SequenceProto::release_name()
```

AST · строки 975–988

```
977 Если (!_internal_has_name())
978   Возвращает nullptr
980 Обновляет _has_bits_[0] операцией &= с ~0x00000001u
981 Объявляет — auto* p = name_.Release();
982 Ветка препроцессора — #ifdef PROTOBUF_FORCE_COPY_DEFAULT_STRING
983   Если (name_.IsDefault())
984     Вызывает name_.Set("", GetArenaForAllocation())
987 Возвращает p
```

<a id="sym-285993"></a>

## onnx::SequenceProto::set_allocated_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 989 · function

```
void onnx::SequenceProto::set_allocated_name(std::string * name)
```

AST · строки 989–1002

```
990 Если (name != nullptr)
991   Обновляет _has_bits_[0] операцией |= с 0x00000001u
992 Иначе
993   Обновляет _has_bits_[0] операцией &= с ~0x00000001u
995 Вызывает name_.SetAllocated(name, GetArenaForAllocation())
996 Ветка препроцессора — #ifdef PROTOBUF_FORCE_COPY_DEFAULT_STRING
997   Если (name_.IsDefault())
998     Вызывает name_.Set("", GetArenaForAllocation())
```

<a id="sym-285994"></a>

## onnx::SequenceProto::_internal_has_elem_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1005 · function

```
bool onnx::SequenceProto::_internal_has_elem_type() const
```

AST · строки 1005–1008

```
1006 Объявляет — bool value = (_has_bits_[0] & 0x00000002u) != 0;
1007 Возвращает value
```

<a id="sym-285995"></a>

## onnx::SequenceProto::has_elem_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1009 · function

```
bool onnx::SequenceProto::has_elem_type() const
```

Возвращает результат _internal_has_elem_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1009–1011

```
1010 Возвращает _internal_has_elem_type()
```

<a id="sym-285996"></a>

## onnx::SequenceProto::clear_elem_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1012 · function

```
void onnx::SequenceProto::clear_elem_type()
```

AST · строки 1012–1015

```
1013 Записывает в elem_type_ значение 0
1014 Обновляет _has_bits_[0] операцией &= с ~0x00000002u
```

<a id="sym-285997"></a>

## onnx::SequenceProto::_internal_elem_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1016 · function

```
int32_t onnx::SequenceProto::_internal_elem_type() const
```

AST · строки 1016–1018

```
1017 Возвращает elem_type_
```

<a id="sym-285998"></a>

## onnx::SequenceProto::elem_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1019 · function

```
int32_t onnx::SequenceProto::elem_type() const
```

Возвращает результат _internal_elem_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1019–1022

```
1021 Возвращает _internal_elem_type()
```

<a id="sym-285999"></a>

## onnx::SequenceProto::_internal_set_elem_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1023 · function

```
void onnx::SequenceProto::_internal_set_elem_type(int32_t value)
```

AST · строки 1023–1026

```
1024 Обновляет _has_bits_[0] операцией |= с 0x00000002u
1025 Записывает в elem_type_ значение value
```

<a id="sym-286000"></a>

## onnx::SequenceProto::set_elem_type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/OnnxEditor/include/onnx/onnx-data.pb.h, строка 1027 · function

```
void onnx::SequenceProto::set_elem_type(int32_t value)
```

Передаёт управление _internal_set_elem_type с аргументами value. Сам вызов записан как отдельная инструкция.

AST · строки 1027–1030

```
1028 Вызывает _internal_set_elem_type(value)
```

