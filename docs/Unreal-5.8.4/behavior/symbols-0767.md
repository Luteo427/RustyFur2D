# Записи 766001–767000

[По модулям](README.md) · [Предыдущий том](symbols-0766.md) · [Следующий том](symbols-0768.md)

<a id="sym-766001"></a>

## VdfConnectorMap::find

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/connectorMap.h, строка 149 · function

```
VdfConnectorMap<Connector>::const_iterator VdfConnectorMap::find(const key_type & k) const
```

AST · строки 149–159

```
151 Объявляет — const const_iterator endIter = end();
152 Цикл — for (const_iterator i = begin(); i != endIter; ++i)
153   Если (i->first == k)
154     Возвращает i
158 Возвращает endIter
```

<a id="sym-766002"></a>

## VdfConnectorMap::try_emplace

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/connectorMap.h, строка 164 · function

```
std::pair<typename VdfConnectorMap<Connector>::const_iterator,bool> VdfConnectorMap::try_emplace(const key_type & k,Args &&...args)
```

AST · строки 164–172

```
166 Если (const const_iterator i = find(k); i != end())
167   Возвращает {i, false}
170 Вызывает _vec.emplace_back(k, new Connector(std::forward<Args>(args)...))
171 Возвращает {std::prev(end()), true}
```

<a id="sym-766003"></a>

## VdfConnectorMap::clear

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/connectorMap.h, строка 176 · function

```
void VdfConnectorMap::clear()
```

AST · строки 176–182

```
178 Перебор — for (const auto &[_, connector] : _vec)
179   Операция — delete connector
181 Вызывает _vec.clear()
```

<a id="sym-766004"></a>

## VdfConnectorSpecs::VdfConnectorSpecs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/connectorSpecs.h, строка 61 · function

```
VdfConnectorSpecs::VdfConnectorSpecs()
```

AST · строки 61–61

```
61 Пустое тело функции.
```

<a id="sym-766005"></a>

## VdfConnectorSpecs::VdfConnectorSpecs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/connectorSpecs.h, строка 64 · function

```
VdfConnectorSpecs::VdfConnectorSpecs(const VdfConnectorSpecs<T> & rhs)
```

Передаёт управление Append с аргументами rhs. Сам вызов записан как отдельная инструкция.

AST · строки 64–67

```
66 Вызывает Append(rhs)
```

<a id="sym-766006"></a>

## VdfConnectorSpecs::VdfConnectorSpecs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/connectorSpecs.h, строка 70 · function

```
VdfConnectorSpecs::VdfConnectorSpecs(VdfConnectorSpecs<T> && rhs)
```

AST · строки 70–72

```
71 Инициализирует — : _specs(std::move(rhs._specs))
71 Пустое тело функции.
```

<a id="sym-766007"></a>

## VdfConnectorSpecs::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/connectorSpecs.h, строка 75 · function

```
VdfConnectorSpecs<T> & VdfConnectorSpecs::operator =(const VdfConnectorSpecs<T> & rhs)
```

Границы Ctags · строки 75–80

```
77 Вызывает _ClearSpecs()
78 Вызывает Append(rhs)
79 Возвращает *this
```

<a id="sym-766008"></a>

## VdfConnectorSpecs::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/connectorSpecs.h, строка 83 · function

```
VdfConnectorSpecs<T> & VdfConnectorSpecs::operator =(VdfConnectorSpecs<T> && rhs)
```

Границы Ctags · строки 83–88

```
85 Вызывает _ClearSpecs()
86 Записывает в _specs значение std::move(rhs._specs)
87 Возвращает *this
```

<a id="sym-766009"></a>

## VdfConnectorSpecs::Append

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/connectorSpecs.h, строка 91 · function

```
void VdfConnectorSpecs::Append(const VdfConnectorSpecs<T> & specs)
```

AST · строки 91–96

```
92 Вызывает _specs.reserve(_specs.size() + specs._specs.size())
93 Перебор — for (const T *spec : specs._specs)
94   Вызывает _specs.push_back( new T(*spec) )
```

<a id="sym-766010"></a>

## VdfConnectorSpecs::Reserve

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/connectorSpecs.h, строка 100 · function

```
void VdfConnectorSpecs::Reserve(size_t numSpecs)
```

Передаёт управление _specs.reserve с аргументами numSpecs. Сам вызов записан как отдельная инструкция.

AST · строки 100–102

```
101 Вызывает _specs.reserve(numSpecs)
```

<a id="sym-766011"></a>

## VdfConnectorSpecs::GetSize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/connectorSpecs.h, строка 105 · function

```
size_t VdfConnectorSpecs::GetSize() const
```

Возвращает результат _specs.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 105–105

```
105 Возвращает _specs.size()
```

<a id="sym-766012"></a>

## VdfConnectorSpecs::begin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/connectorSpecs.h, строка 108 · function

```
const_iterator VdfConnectorSpecs::begin() const
```

Возвращает результат _specs.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–108

```
108 Возвращает _specs.begin()
```

<a id="sym-766013"></a>

## VdfConnectorSpecs::end

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/connectorSpecs.h, строка 111 · function

```
const_iterator VdfConnectorSpecs::end() const
```

Возвращает результат _specs.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 111–111

```
111 Возвращает _specs.end()
```

<a id="sym-766014"></a>

## VdfConnectorSpecs::~VdfConnectorSpecs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/connectorSpecs.h, строка 120 · function

```
VdfConnectorSpecs::~VdfConnectorSpecs()
```

Передаёт управление _ClearSpecs без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 120–122

```
121 Вызывает _ClearSpecs()
```

<a id="sym-766015"></a>

## VdfConnectorSpecs::_ClearSpecs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/connectorSpecs.h, строка 125 · function

```
void VdfConnectorSpecs::_ClearSpecs()
```

AST · строки 125–131

```
126 Объявляет — const_iterator e = _specs.end();
127 Цикл — for (const_iterator i = _specs.begin(); i != e; ++i)
128   Операция — delete *i
130 Вызывает _specs.clear()
```

<a id="sym-766016"></a>

## VdfConnectorSpecs::_GetConnectorSpec

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/connectorSpecs.h, строка 134 · function

```
const T * VdfConnectorSpecs::_GetConnectorSpec(int idx) const
```

Возвращает результат индексирования _specs значением idx. Проверка допустимости индекса внутри оператора [] зависит от типа _specs.

AST · строки 134–137

```
136 Возвращает _specs[idx]
```

<a id="sym-766017"></a>

## VdfConnectorSpecs::_AddConnector

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/connectorSpecs.h, строка 140 · function

```
void VdfConnectorSpecs::_AddConnector(T * cs)
```

Передаёт управление _specs.push_back с аргументами cs. Сам вызов записан как отдельная инструкция.

AST · строки 140–143

```
142 Вызывает _specs.push_back(cs)
```

<a id="sym-766018"></a>

## VdfInputSpecs::ReadConnector

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/connectorSpecs.h, строка 169 · function

```
VdfInputSpecs & VdfInputSpecs::ReadConnector(const TfToken & inName,const TfToken & outName=VdfTokens->empty,bool prerequisite=false)
```

AST · строки 169–176

```
173 Вызывает _AddConnector(VdfInputSpec::New<T>( inName, outName, VdfInputSpec::READ, prerequisite))
175 Возвращает *this
```

<a id="sym-766019"></a>

## VdfInputSpecs::ReadWriteConnector

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/connectorSpecs.h, строка 182 · function

```
VdfInputSpecs & VdfInputSpecs::ReadWriteConnector(const TfToken & inName,const TfToken & outName)
```

AST · строки 182–187

```
184 Вызывает _AddConnector(VdfInputSpec::New<T>( inName, outName, VdfInputSpec::READWRITE, /* prerequisite */false))
186 Возвращает *this
```

<a id="sym-766020"></a>

## VdfInputSpecs::GetInputSpec

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/connectorSpecs.h, строка 191 · function

```
const VdfInputSpec * VdfInputSpecs::GetInputSpec(int idx) const
```

Возвращает результат _GetConnectorSpec с аргументами idx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 191–194

```
193 Возвращает _GetConnectorSpec(idx)
```

<a id="sym-766021"></a>

## VdfInputSpecs::ReadConnector

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/connectorSpecs.h, строка 199 · function

```
VdfInputSpecs & VdfInputSpecs::ReadConnector(const TfType & type,const TfToken & inName,const TfToken & outName=VdfTokens->empty,bool prerequisite=false)
```

AST · строки 199–209

```
205 Вызывает _AddConnector( VdfInputSpec::New( type, inName, outName, VdfInputSpec::READ, prerequisite))
208 Возвращает *this
```

<a id="sym-766022"></a>

## VdfInputSpecs::ReadWriteConnector

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/connectorSpecs.h, строка 214 · function

```
VdfInputSpecs & VdfInputSpecs::ReadWriteConnector(const TfType & type,const TfToken & inName,const TfToken & outName)
```

AST · строки 214–224

```
219 Вызывает _AddConnector( VdfInputSpec::New( type, inName, outName, VdfInputSpec::READWRITE, /*prerequisite*/ false))
223 Возвращает *this
```

<a id="sym-766023"></a>

## VdfInputSpecs::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/connectorSpecs.h, строка 229 · prototype

```
VDF_API bool VdfInputSpecs::operator ==(const VdfInputSpecs & rhs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-766024"></a>

## VdfInputSpecs::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/connectorSpecs.h, строка 230 · function

```
bool VdfInputSpecs::operator !=(const VdfInputSpecs & rhs) const
```

AST · строки 230–232

```
231 Возвращает !(*this == rhs)
```

<a id="sym-766025"></a>

## VdfOutputSpecs::Connector

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/connectorSpecs.h, строка 247 · function

```
VdfOutputSpecs & VdfOutputSpecs::Connector(const TfToken & name)
```

AST · строки 247–251

```
249 Вызывает _AddConnector(VdfOutputSpec::New<T>(name))
250 Возвращает *this
```

<a id="sym-766026"></a>

## VdfOutputSpecs::GetOutputSpec

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/connectorSpecs.h, строка 254 · function

```
const VdfOutputSpec * VdfOutputSpecs::GetOutputSpec(int idx) const
```

Возвращает результат _GetConnectorSpec с аргументами idx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 254–257

```
256 Возвращает _GetConnectorSpec(idx)
```

<a id="sym-766027"></a>

## VdfOutputSpecs::Connector

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/connectorSpecs.h, строка 262 · function

```
VdfOutputSpecs & VdfOutputSpecs::Connector(const TfType & type,const TfToken & name)
```

AST · строки 262–266

```
264 Вызывает _AddConnector(VdfOutputSpec::New(type, name))
265 Возвращает *this
```

<a id="sym-766028"></a>

## VdfOutputSpecs::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/connectorSpecs.h, строка 271 · prototype

```
VDF_API bool VdfOutputSpecs::operator ==(const VdfOutputSpecs & rhs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-766029"></a>

## VdfOutputSpecs::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/connectorSpecs.h, строка 272 · function

```
bool VdfOutputSpecs::operator !=(const VdfOutputSpecs & rhs) const
```

AST · строки 272–274

```
273 Возвращает !(*this == rhs)
```

<a id="sym-766030"></a>

## VdfContext::VdfContext

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/context.h, строка 44 · prototype

```
VdfContext::VdfContext(const VdfContext & rhs)
```

Явное объявление · строки 44–44

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-766031"></a>

## VdfContext::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/context.h, строка 45 · prototype

```
VdfContext & VdfContext::operator =(const VdfContext & rhs)
```

Явное объявление · строки 45–45

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-766032"></a>

## VdfContext::VdfContext

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/context.h, строка 50 · function

```
VdfContext::VdfContext(const VdfEvaluationState & state,const VdfNode & node)
```

AST · строки 50–54

```
52 Инициализирует — : VdfContext(state, node, VdfScheduleTaskInvalid)
54 Пустое тело функции.
```

<a id="sym-766033"></a>

## VdfContext::VdfContext

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/context.h, строка 59 · function

```
VdfContext::VdfContext(const VdfEvaluationState & state,const VdfNode & node,const VdfScheduleTaskIndex invocation)
```

AST · строки 59–66

```
62 Инициализирует — : _state(state), _node(node), _invocation(invocation)
66 Пустое тело функции.
```

<a id="sym-766034"></a>

## VdfContext::GetInputValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/context.h, строка 74 · prototype

```
VdfByValueOrConstRef<T> VdfContext::GetInputValue(const TfToken & name) const
```

[Разбор связанной реализации](symbols-0767.md#sym-766057)

<a id="sym-766035"></a>

## VdfContext::GetInputValuePtr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/context.h, строка 81 · prototype

```
const T * VdfContext::GetInputValuePtr(const TfToken & name) const
```

[Разбор связанной реализации](symbols-0767.md#sym-766058)

<a id="sym-766036"></a>

## VdfContext::GetInputValuePtr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/context.h, строка 88 · prototype

```
const T * VdfContext::GetInputValuePtr(const TfToken & name,const T * defPtr) const
```

[Разбор связанной реализации](symbols-0767.md#sym-766059)

<a id="sym-766037"></a>

## VdfContext::HasInputValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/context.h, строка 94 · prototype

```
bool VdfContext::HasInputValue(const TfToken & name) const
```

[Разбор связанной реализации](symbols-0767.md#sym-766060)

Комментарий исходника

```
Returns true, if there are input values from the input named \c name
of type \c T.
```

<a id="sym-766038"></a>

## VdfContext::IsOutputRequested

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/context.h, строка 108 · prototype

```
VDF_API bool VdfContext::IsOutputRequested(const TfToken & outputName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-766039"></a>

## VdfContext::SetOutput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/context.h, строка 119 · prototype

```
void VdfContext::SetOutput(const TfToken & outputName,const T & value) const
```

[Разбор связанной реализации](symbols-0767.md#sym-766062)

Комментарий исходника

```
Sets the value of the output named \p outputName to \p value.

This can be used when the node already has all the answers and
doesn't want to bother with iterators.

Note that this method currently always performs a full copy, because
it can't tell if we are allowed to take ownership of the given output.
```

<a id="sym-766040"></a>

## VdfContext::SetOutput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/context.h, строка 134 · prototype

```
void VdfContext::SetOutput(const T & value) const
```

[Разбор связанной реализации](symbols-0767.md#sym-766063)

Комментарий исходника

```
Sets the value of the output to \p value.

This can be used when the node already has all the answers and
doesn't want to bother with iterators.

Note that this method currently always performs a full copy, because
it can't tell if we are allowed to take ownership of the given output.

It is invalid to call this method on any node that does not have
exactly one output.
```

<a id="sym-766041"></a>

## VdfContext::SetOutput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/context.h, строка 149 · prototype

```
void VdfContext::SetOutput(T && value) const
```

[Разбор связанной реализации](symbols-0767.md#sym-766064)

Комментарий исходника

```
Sets the value of the output to \p value.

This can be used when the node already has all the answers and
doesn't want to bother with iterators.

This method moves the data into the output, and thus avoids a copy.
However, note that \p value will no longer contain any meaningful data
after this method returned.

It is invalid to call this method on any node that does not have
exactly one output.
```

<a id="sym-766042"></a>

## VdfContext::SetOutput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/context.h, строка 161 · prototype

```
void VdfContext::SetOutput(const TfToken & outputName,T && value) const
```

[Разбор связанной реализации](symbols-0767.md#sym-766065)

Комментарий исходника

```
Sets the value of the output named \p outputName to \p value.

This can be used when the node already has all the answers and
doesn't want to bother with iterators.

This method moves the data into the output, and thus avoids a copy.
However, note that \p value will no longer contain any meaningful data
after this method returned.
```

<a id="sym-766043"></a>

## VdfContext::SetEmptyOutput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/context.h, строка 170 · prototype

```
void VdfContext::SetEmptyOutput() const
```

[Разбор связанной реализации](symbols-0767.md#sym-766066)

Комментарий исходника

```
Sets an empty value on the output.

It is invalid to call this method on any node that does not have
exactly one output.
```

<a id="sym-766044"></a>

## VdfContext::SetEmptyOutput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/context.h, строка 175 · prototype

```
void VdfContext::SetEmptyOutput(const TfToken & outputName) const
```

[Разбор связанной реализации](symbols-0767.md#sym-766067)

Комментарий исходника

```
Sets an empty value on the output named \p outputName.
```

<a id="sym-766045"></a>

## VdfContext::SetOutputToReferenceInput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/context.h, строка 188 · prototype

```
VDF_API void VdfContext::SetOutputToReferenceInput(const TfToken & inputName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-766046"></a>

## VdfContext::Warn

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/context.h, строка 203 · prototype

```
VDF_API void VdfContext::Warn(const char * fmt,...) const
```

Реализация для этой записи пока не установлена.

<a id="sym-766047"></a>

## VdfContext::GetNodeDebugName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/context.h, строка 215 · prototype

```
VDF_API std::string VdfContext::GetNodeDebugName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-766048"></a>

## VdfContext::CodingError

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/context.h, строка 222 · prototype

```
VDF_API void VdfContext::CodingError(const char * fmt,...) const
```

Реализация для этой записи пока не установлена.

<a id="sym-766049"></a>

## VdfContext::_GetFirstInputValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/context.h, строка 239 · prototype

```
const T * VdfContext::_GetFirstInputValue(const TfToken & name) const
```

[Разбор связанной реализации](symbols-0767.md#sym-766061)

Комментарий исходника

```
Returns the first input value on the given input, or a null pointer, if
no such value exists.
```

<a id="sym-766050"></a>

## VdfContext::_GetOutputMasks

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/context.h, строка 248 · prototype

```
VDF_API bool VdfContext::_GetOutputMasks(const VdfOutput & output,const VdfMask ** requestMask,const VdfMask ** affectsMask) const
```

Реализация для этой записи пока не установлена.

<a id="sym-766051"></a>

## VdfContext::_IsRequiredOutput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/context.h, строка 258 · prototype

```
VDF_API bool VdfContext::_IsRequiredOutput(const VdfOutput & output) const
```

Реализация для этой записи пока не установлена.

<a id="sym-766052"></a>

## VdfContext::_GetRequestMask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/context.h, строка 263 · prototype

```
const VdfMask * VdfContext::_GetRequestMask(const VdfOutput & output) const
```

Комментарий исходника

```
Returns the request mask of \p output, if the output has been scheduled
and \c NULL otherwise.
```

<a id="sym-766053"></a>

## VdfContext::_GetNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/context.h, строка 267 · function

```
const VdfNode & VdfContext::_GetNode() const
```

Границы Ctags · строки 267–267

```
267 Возвращает _node
```

<a id="sym-766054"></a>

## VdfContext::_GetExecutor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/context.h, строка 271 · function

```
const VdfExecutorInterface & VdfContext::_GetExecutor() const
```

Возвращает результат _state.GetExecutor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 271–271

```
271 Возвращает _state.GetExecutor()
```

<a id="sym-766055"></a>

## VdfContext::_GetSchedule

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/context.h, строка 275 · function

```
const VdfSchedule & VdfContext::_GetSchedule() const
```

Возвращает результат _state.GetSchedule без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 275–275

```
275 Возвращает _state.GetSchedule()
```

<a id="sym-766056"></a>

## VdfContext::_GetErrorLogger

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/context.h, строка 279 · function

```
VdfExecutorErrorLogger * VdfContext::_GetErrorLogger() const
```

Возвращает результат _state.GetErrorLogger без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 279–281

```
280 Возвращает _state.GetErrorLogger()
```

<a id="sym-766057"></a>

## VdfContext::GetInputValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/context.h, строка 300 · function

```
VdfByValueOrConstRef<T> VdfContext::GetInputValue(const TfToken & name) const
```

AST · строки 300–315

```
305 Если (const T *value = _GetFirstInputValue<T>(name))
306   Возвращает *value
309 Вызывает TF_CODING_ERROR( "No input value for token '%s' on node '%s'", name.GetText(), GetNodeDebugName().c_str())
314 Возвращает VdfExecutionTypeRegistry::GetInstance().GetFallback<T>()
```

<a id="sym-766058"></a>

## VdfContext::GetInputValuePtr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/context.h, строка 319 · function

```
const T * VdfContext::GetInputValuePtr(const TfToken & name) const
```

AST · строки 319–322

```
321 Возвращает _GetFirstInputValue<T>(name)
```

<a id="sym-766059"></a>

## VdfContext::GetInputValuePtr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/context.h, строка 326 · function

```
const T * VdfContext::GetInputValuePtr(const TfToken & name,const T * defPtr) const
```

AST · строки 326–330

```
328 Объявляет — const T *value = _GetFirstInputValue<T>(name);
329 Возвращает value ? value : defPtr
```

<a id="sym-766060"></a>

## VdfContext::HasInputValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/context.h, строка 334 · function

```
bool VdfContext::HasInputValue(const TfToken & name) const
```

AST · строки 334–348

```
347 Возвращает _GetFirstInputValue<T>(name)
```

<a id="sym-766061"></a>

## VdfContext::_GetFirstInputValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/context.h, строка 352 · function

```
const T * VdfContext::_GetFirstInputValue(const TfToken & name) const
```

AST · строки 352–390

```
362 Объявляет — const VdfInput *input = _GetNode().GetInput(name);
363 Если (!input)
364   Возвращает nullptr
367 Перебор — for (const VdfConnection *connection : input->GetConnections())
368   Объявляет — const VdfMask &mask = connection->GetMask();
369   Объявляет — const size_t firstIndex = mask.GetFirstSet();
370   Если (firstIndex < mask.GetSize())
375     Объявляет — const VdfVector *value = _GetExecutor()._GetInputValue( *connection, mask);
378     Если (value)
379       Объявляет — VdfVector::ReadAccessor<T> accessor = value->GetReadAccessor<T>();
381       Если (firstIndex < accessor.GetNumValues())
382         Возвращает &accessor[firstIndex]
389 Возвращает nullptr
```

<a id="sym-766062"></a>

## VdfContext::SetOutput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/context.h, строка 394 · function

```
void VdfContext::SetOutput(const TfToken & outputName,const T & value) const
```

AST · строки 394–405

```
397 Объявляет — TfAutoMallocTag2 tag("Vdf", "VdfContext::SetOutput");
398 Объявляет — TfAutoMallocTag2 tag2("Vdf", __ARCH_PRETTY_FUNCTION__);
401 Объявляет — const VdfOutput *output = _node.GetOutput(outputName);
402 Если (output && _IsRequiredOutput(*output))
403   Если (VdfVector *v = _GetExecutor()._GetOutputValueForWriting(*output))
404     Вызывает v->Set(value)
```

<a id="sym-766063"></a>

## VdfContext::SetOutput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/context.h, строка 409 · function

```
void VdfContext::SetOutput(const T & value) const
```

AST · строки 409–420

```
411 Объявляет — TfAutoMallocTag2 tag("Vdf", "VdfContext::SetOutput");
412 Объявляет — TfAutoMallocTag2 tag2("Vdf", __ARCH_PRETTY_FUNCTION__);
417 Если (const VdfOutput *output = _node.GetOutput())
418   Если (VdfVector *v = _GetExecutor()._GetOutputValueForWriting(*output))
419     Вызывает v->Set(value)
```

<a id="sym-766064"></a>

## VdfContext::SetOutput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/context.h, строка 424 · function

```
void VdfContext::SetOutput(T && value) const
```

AST · строки 424–436

```
426 Объявляет — TfAutoMallocTag2 tag("Vdf", "VdfContext::SetOutput (move)");
427 Объявляет — TfAutoMallocTag2 tag2("Vdf", __ARCH_PRETTY_FUNCTION__);
432 Если (const VdfOutput *output = _node.GetOutput())
433   Если (VdfVector *v = _GetExecutor()._GetOutputValueForWriting(*output))
435     Вызывает v->Set(std::forward<T>(value))
```

<a id="sym-766065"></a>

## VdfContext::SetOutput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/context.h, строка 440 · function

```
void VdfContext::SetOutput(const TfToken & outputName,T && value) const
```

AST · строки 440–451

```
443 Объявляет — TfAutoMallocTag2 tag("Vdf", "VdfContext::SetOutput (move)");
444 Объявляет — TfAutoMallocTag2 tag2("Vdf", __ARCH_PRETTY_FUNCTION__);
447 Объявляет — const VdfOutput *output = _node.GetOutput(outputName);
448 Если (output && _IsRequiredOutput(*output))
449   Если (VdfVector *v = _GetExecutor()._GetOutputValueForWriting(*output))
450     Вызывает v->Set(std::forward<T>(value))
```

<a id="sym-766066"></a>

## VdfContext::SetEmptyOutput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/context.h, строка 455 · function

```
void VdfContext::SetEmptyOutput() const
```

AST · строки 455–471

```
460 Объявляет — const VdfOutput *const output = _node.GetOutput();
461 Если (!output)
462   Завершает вызов без значения
465 Объявляет — VdfVector *const vector = _GetExecutor()._GetOutputValueForWriting(*output);
466 Если (!vector)
467   Вызывает VDF_FATAL_ERROR(_GetNode(), "Couldn't get output vector.")
470 Записывает в *vector значение VdfTypedVector<T>()
```

<a id="sym-766067"></a>

## VdfContext::SetEmptyOutput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/context.h, строка 475 · function

```
void VdfContext::SetEmptyOutput(const TfToken & outputName) const
```

AST · строки 475–489

```
478 Объявляет — const VdfOutput *const output = _node.GetOutput(outputName);
479 Если (!(output && _IsRequiredOutput(*output)))
480   Завершает вызов без значения
483 Объявляет — VdfVector *const vector = _GetExecutor()._GetOutputValueForWriting(*output);
484 Если (!vector)
485   Вызывает VDF_FATAL_ERROR(_GetNode(), "Couldn't get output vector.")
488 Записывает в *vector значение VdfTypedVector<T>()
```

<a id="sym-766068"></a>

## Vdf_CountingIterator::Vdf_CountingIterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/countingIterator.h, строка 29 · function

```
Vdf_CountingIterator::Vdf_CountingIterator()
```

AST · строки 29–29

```
29 Инициализирует — : _integer()
29 Пустое тело функции.
```

<a id="sym-766069"></a>

## Vdf_CountingIterator::Vdf_CountingIterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/countingIterator.h, строка 30 · function

```
Vdf_CountingIterator::Vdf_CountingIterator(T i)
```

AST · строки 30–30

```
30 Инициализирует — : _integer(i)
30 Пустое тело функции.
```

<a id="sym-766070"></a>

## Vdf_CountingIterator::operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/countingIterator.h, строка 32 · function

```
reference Vdf_CountingIterator::operator *() const
```

AST · строки 32–32

```
32 Возвращает _integer
```

<a id="sym-766071"></a>

## Vdf_CountingIterator::operator ->

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/countingIterator.h, строка 33 · function

```
pointer Vdf_CountingIterator::operator ->() const
```

Применяет унарный оператор & к _integer и возвращает результат.

AST · строки 33–33

```
33 Возвращает &_integer
```

<a id="sym-766072"></a>

## Vdf_CountingIterator::operator []

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/countingIterator.h, строка 34 · function

```
value_type Vdf_CountingIterator::operator [](const difference_type n) const
```

AST · строки 34–36

```
35 Возвращает _integer + n
```

<a id="sym-766073"></a>

## Vdf_CountingIterator::operator ++

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/countingIterator.h, строка 38 · function

```
Vdf_CountingIterator & Vdf_CountingIterator::operator ++()
```

Границы Ctags · строки 38–41

```
39 Операция — ++_integer
40 Возвращает *this
```

<a id="sym-766074"></a>

## Vdf_CountingIterator::operator ++

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/countingIterator.h, строка 43 · function

```
Vdf_CountingIterator Vdf_CountingIterator::operator ++(int)
```

AST · строки 43–47

```
44 Объявляет — Vdf_CountingIterator r(*this);
45 Операция — ++_integer
46 Возвращает r
```

<a id="sym-766075"></a>

## Vdf_CountingIterator::operator +

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/countingIterator.h, строка 49 · function

```
Vdf_CountingIterator Vdf_CountingIterator::operator +(const difference_type n) const
```

AST · строки 49–53

```
50 Объявляет — Vdf_CountingIterator r(*this);
51 Обновляет r._integer операцией += с n
52 Возвращает r
```

<a id="sym-766076"></a>

## Vdf_CountingIterator::operator +=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/countingIterator.h, строка 55 · function

```
Vdf_CountingIterator & Vdf_CountingIterator::operator +=(const difference_type n)
```

Границы Ctags · строки 55–58

```
56 Обновляет _integer операцией += с n
57 Возвращает *this
```

<a id="sym-766077"></a>

## Vdf_CountingIterator::operator --

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/countingIterator.h, строка 60 · function

```
Vdf_CountingIterator & Vdf_CountingIterator::operator --()
```

Границы Ctags · строки 60–63

```
61 Операция — --_integer
62 Возвращает *this
```

<a id="sym-766078"></a>

## Vdf_CountingIterator::operator --

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/countingIterator.h, строка 65 · function

```
Vdf_CountingIterator Vdf_CountingIterator::operator --(int)
```

AST · строки 65–69

```
66 Объявляет — Vdf_CountingIterator r(*this);
67 Операция — --_integer
68 Возвращает r
```

<a id="sym-766079"></a>

## Vdf_CountingIterator::operator -

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/countingIterator.h, строка 71 · function

```
Vdf_CountingIterator Vdf_CountingIterator::operator -(const difference_type n) const
```

AST · строки 71–75

```
72 Объявляет — Vdf_CountingIterator r(*this);
73 Обновляет r._integer операцией -= с n
74 Возвращает r
```

<a id="sym-766080"></a>

## Vdf_CountingIterator::operator -=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/countingIterator.h, строка 77 · function

```
Vdf_CountingIterator & Vdf_CountingIterator::operator -=(const difference_type n)
```

Границы Ctags · строки 77–80

```
78 Обновляет _integer операцией -= с n
79 Возвращает *this
```

<a id="sym-766081"></a>

## Vdf_CountingIterator::operator -

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/countingIterator.h, строка 82 · function

```
difference_type Vdf_CountingIterator::operator -(const Vdf_CountingIterator & rhs) const
```

AST · строки 82–84

```
83 Возвращает _integer - rhs._integer
```

<a id="sym-766082"></a>

## Vdf_CountingIterator::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/countingIterator.h, строка 86 · function

```
bool Vdf_CountingIterator::operator ==(const Vdf_CountingIterator & rhs) const
```

Результат определяет оператор == для левого операнда _integer и правого операнда rhs._integer.

AST · строки 86–88

```
87 Возвращает _integer == rhs._integer
```

<a id="sym-766083"></a>

## Vdf_CountingIterator::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/countingIterator.h, строка 90 · function

```
bool Vdf_CountingIterator::operator !=(const Vdf_CountingIterator & rhs) const
```

Результат определяет оператор != для левого операнда _integer и правого операнда rhs._integer.

AST · строки 90–92

```
91 Возвращает _integer != rhs._integer
```

<a id="sym-766084"></a>

## Vdf_CountingIterator::operator <

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/countingIterator.h, строка 94 · function

```
bool Vdf_CountingIterator::operator <(const Vdf_CountingIterator & rhs) const
```

Результат определяет оператор < для левого операнда _integer и правого операнда rhs._integer.

AST · строки 94–96

```
95 Возвращает _integer < rhs._integer
```

<a id="sym-766085"></a>

## Vdf_CountingIterator::operator <=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/countingIterator.h, строка 98 · function

```
bool Vdf_CountingIterator::operator <=(const Vdf_CountingIterator & rhs) const
```

Результат определяет оператор <= для левого операнда _integer и правого операнда rhs._integer.

AST · строки 98–100

```
99 Возвращает _integer <= rhs._integer
```

<a id="sym-766086"></a>

## Vdf_CountingIterator::operator >

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/countingIterator.h, строка 102 · function

```
bool Vdf_CountingIterator::operator >(const Vdf_CountingIterator & rhs) const
```

Результат определяет оператор > для левого операнда _integer и правого операнда rhs._integer.

AST · строки 102–104

```
103 Возвращает _integer > rhs._integer
```

<a id="sym-766087"></a>

## Vdf_CountingIterator::operator >=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/countingIterator.h, строка 106 · function

```
bool Vdf_CountingIterator::operator >=(const Vdf_CountingIterator & rhs) const
```

Результат определяет оператор >= для левого операнда _integer и правого операнда rhs._integer.

AST · строки 106–108

```
107 Возвращает _integer >= rhs._integer
```

<a id="sym-766088"></a>

## VdfDataManagerBasedExecutor::VdfDataManagerBasedExecutor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/dataManagerBasedExecutor.h, строка 37 · function

```
VdfDataManagerBasedExecutor::VdfDataManagerBasedExecutor()
```

AST · строки 37–37

```
37 Пустое тело функции.
```

<a id="sym-766089"></a>

## VdfDataManagerBasedExecutor::VdfDataManagerBasedExecutor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/dataManagerBasedExecutor.h, строка 41 · function

```
VdfDataManagerBasedExecutor::VdfDataManagerBasedExecutor(const VdfExecutorInterface * parentExecutor)
```

AST · строки 41–44

```
42 Инициализирует — : BaseClass(parentExecutor)
44 Пустое тело функции.
```

<a id="sym-766090"></a>

## VdfDataManagerBasedExecutor::~VdfDataManagerBasedExecutor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/dataManagerBasedExecutor.h, строка 48 · function

```
VdfDataManagerBasedExecutor::~VdfDataManagerBasedExecutor()
```

AST · строки 48–48

```
48 Пустое тело функции.
```

<a id="sym-766091"></a>

## VdfDataManagerBasedExecutor::Resize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/dataManagerBasedExecutor.h, строка 52 · function

```
void VdfDataManagerBasedExecutor::Resize(const VdfNetwork & network)
```

Передаёт управление _dataManager.Resize с аргументами network. Сам вызов записан как отдельная инструкция.

AST · строки 52–54

```
53 Вызывает _dataManager.Resize(network)
```

<a id="sym-766092"></a>

## VdfDataManagerBasedExecutor::SetOutputValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/dataManagerBasedExecutor.h, строка 61 · function

```
void VdfDataManagerBasedExecutor::SetOutputValue(const VdfOutput & output,const VdfVector & value,const VdfMask & mask)
```

Передаёт управление _dataManager.SetOutputValue с аргументами output, value, mask. Сам вызов записан как отдельная инструкция.

AST · строки 61–66

```
65 Вызывает _dataManager.SetOutputValue(output, value, mask)
```

<a id="sym-766093"></a>

## VdfDataManagerBasedExecutor::TakeOutputValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/dataManagerBasedExecutor.h, строка 70 · function

```
bool VdfDataManagerBasedExecutor::TakeOutputValue(const VdfOutput & output,VdfVector * value,const VdfMask & mask)
```

Возвращает результат _dataManager.TakeOutputValue с аргументами output, value, mask. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–75

```
74 Возвращает _dataManager.TakeOutputValue(output, value, mask)
```

<a id="sym-766094"></a>

## VdfDataManagerBasedExecutor::DuplicateOutputData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/dataManagerBasedExecutor.h, строка 80 · function

```
void VdfDataManagerBasedExecutor::DuplicateOutputData(const VdfOutput & sourceOutput,const VdfOutput & destOutput)
```

Передаёт управление _dataManager.DuplicateOutputData с аргументами sourceOutput, destOutput. Сам вызов записан как отдельная инструкция.

AST · строки 80–84

```
83 Вызывает _dataManager.DuplicateOutputData(sourceOutput, destOutput)
```

<a id="sym-766095"></a>

## VdfDataManagerBasedExecutor::IsEmpty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/dataManagerBasedExecutor.h, строка 88 · function

```
bool VdfDataManagerBasedExecutor::IsEmpty() const
```

Возвращает результат _dataManager.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–90

```
89 Возвращает _dataManager.IsEmpty()
```

<a id="sym-766096"></a>

## VdfDataManagerBasedExecutor::HasInvalidationTimestampMismatch

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/dataManagerBasedExecutor.h, строка 95 · function

```
bool VdfDataManagerBasedExecutor::HasInvalidationTimestampMismatch(const VdfOutput & source,const VdfOutput & dest) const
```

AST · строки 95–101

```
98 Возвращает _dataManager.HasInvalidationTimestampMismatch( _dataManager.GetDataHandle(source.GetId()), _dataManager.GetDataHandle(dest.GetId()))
```

<a id="sym-766097"></a>

## VdfDataManagerBasedExecutor::_GetInputValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/dataManagerBasedExecutor.h, строка 107 · function

```
const VdfVector * VdfDataManagerBasedExecutor::_GetInputValue(const VdfConnection & connection,const VdfMask & mask) const
```

Возвращает результат _dataManager.GetInputValue с аргументами connection, mask. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 107–111

```
110 Возвращает _dataManager.GetInputValue(connection, mask)
```

<a id="sym-766098"></a>

## VdfDataManagerBasedExecutor::_GetOutputValueForReading

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/dataManagerBasedExecutor.h, строка 115 · function

```
const VdfVector * VdfDataManagerBasedExecutor::_GetOutputValueForReading(const VdfOutput & output,const VdfMask & mask) const
```

AST · строки 115–120

```
118 Возвращает _dataManager.GetOutputValueForReading( _dataManager.GetDataHandle(output.GetId()), mask)
```

<a id="sym-766099"></a>

## VdfDataManagerBasedExecutor::_GetOutputValueForWriting

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/dataManagerBasedExecutor.h, строка 124 · function

```
VdfVector * VdfDataManagerBasedExecutor::_GetOutputValueForWriting(const VdfOutput & output) const
```

AST · строки 124–128

```
126 Возвращает _dataManager.GetOrCreateOutputValueForWriting( output, _dataManager.GetDataHandle(output.GetId()))
```

<a id="sym-766100"></a>

## VdfDataManagerBasedExecutor::_ClearDataForOutput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/dataManagerBasedExecutor.h, строка 132 · function

```
void VdfDataManagerBasedExecutor::_ClearDataForOutput(const VdfId outputId,const VdfId nodeId)
```

Передаёт управление _dataManager.ClearDataForOutput с аргументами outputId. Сам вызов записан как отдельная инструкция.

AST · строки 132–135

```
134 Вызывает _dataManager.ClearDataForOutput(outputId)
```

<a id="sym-766101"></a>

## VdfDataManagerBasedExecutor::_IsOutputInvalid

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/dataManagerBasedExecutor.h, строка 140 · function

```
bool VdfDataManagerBasedExecutor::_IsOutputInvalid(const VdfId outputId,const VdfMask & invalidationMask) const
```

Возвращает результат _dataManager.IsOutputInvalid с аргументами outputId, invalidationMask. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 140–144

```
143 Возвращает _dataManager.IsOutputInvalid(outputId, invalidationMask)
```

<a id="sym-766102"></a>

## VdfDataManagerBasedExecutor::_InvalidateOutput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/dataManagerBasedExecutor.h, строка 156 · function

```
bool VdfDataManagerBasedExecutor::_InvalidateOutput(const VdfOutput & output,const VdfMask & invalidationMask)
```

Возвращает результат _dataManager.InvalidateOutput с аргументами output, invalidationMask. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 156–161

```
160 Возвращает _dataManager.InvalidateOutput(output, invalidationMask)
```

<a id="sym-766103"></a>

## VdfDataManagerBasedExecutor::_UpdateInvalidationTimestamp

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/dataManagerBasedExecutor.h, строка 167 · function

```
void VdfDataManagerBasedExecutor::_UpdateInvalidationTimestamp()
```

AST · строки 167–171

```
169 Вызывает _dataManager.UpdateInvalidationTimestamp( BaseClass::GetExecutorInvalidationTimestamp())
```

<a id="sym-766104"></a>

## VdfDataManagerBasedExecutor::_SetReferenceOutputValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/dataManagerBasedExecutor.h, строка 176 · function

```
void VdfDataManagerBasedExecutor::_SetReferenceOutputValue(const VdfOutput & destOutput,const VdfOutput & sourceOutput,const VdfMask & sourceMask) const
```

AST · строки 176–188

```
185 Объявляет — const VdfVector *sourceValue = _GetOutputValueForReading(sourceOutput, sourceMask);
187 Вызывает _dataManager.SetReferenceOutputValue(sourceValue, destOutput.GetId())
```

<a id="sym-766105"></a>

## VdfDataManagerBasedExecutor::_TouchOutput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/dataManagerBasedExecutor.h, строка 194 · function

```
void VdfDataManagerBasedExecutor::_TouchOutput(const VdfOutput & output) const
```

Передаёт управление _dataManager.DataManagerType::Base::Touch с аргументами output. Сам вызов записан как отдельная инструкция.

AST · строки 194–197

```
196 Вызывает _dataManager.DataManagerType::Base::Touch(output)
```

<a id="sym-766106"></a>

## VdfDataManagerBasedSubExecutor::VdfDataManagerBasedSubExecutor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/dataManagerBasedSubExecutor.h, строка 41 · function

```
VdfDataManagerBasedSubExecutor::VdfDataManagerBasedSubExecutor()
```

AST · строки 41–41

```
41 Пустое тело функции.
```

<a id="sym-766107"></a>

## VdfDataManagerBasedSubExecutor::VdfDataManagerBasedSubExecutor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/dataManagerBasedSubExecutor.h, строка 45 · function

```
VdfDataManagerBasedSubExecutor::VdfDataManagerBasedSubExecutor(const VdfExecutorInterface * parentExecutor)
```

AST · строки 45–48

```
46 Инициализирует — : Base(parentExecutor)
48 Пустое тело функции.
```

<a id="sym-766108"></a>

## VdfDataManagerBasedSubExecutor::~VdfDataManagerBasedSubExecutor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/dataManagerBasedSubExecutor.h, строка 52 · function

```
VdfDataManagerBasedSubExecutor::~VdfDataManagerBasedSubExecutor()
```

AST · строки 52–52

```
52 Пустое тело функции.
```

<a id="sym-766109"></a>

## VdfDataManagerBasedSubExecutor::_GetInputValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/dataManagerBasedSubExecutor.h, строка 58 · function

```
const VdfVector * VdfDataManagerBasedSubExecutor::_GetInputValue(const VdfConnection & connection,const VdfMask & mask) const
```

AST · строки 58–69

```
62 Если (const VdfVector *data = Base::_dataManager.GetInputValue(connection, mask))
64   Возвращает data
68 Возвращает _GetParentExecutorValue(connection.GetSourceOutput(), mask)
```

<a id="sym-766110"></a>

## VdfDataManagerBasedSubExecutor::_GetOutputValueForReading

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/dataManagerBasedSubExecutor.h, строка 73 · function

```
const VdfVector * VdfDataManagerBasedSubExecutor::_GetOutputValueForReading(const VdfOutput & output,const VdfMask & mask) const
```

AST · строки 73–85

```
77 Если (const VdfVector *data = Base::_dataManager.GetOutputValueForReading( Base::_dataManager.GetDataHandle(output.GetId()), mask))
80   Возвращает data
84 Возвращает _GetParentExecutorValue(output, mask)
```

<a id="sym-766111"></a>

## VdfDataManagerBasedSubExecutor::_GetParentExecutorValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/dataManagerBasedSubExecutor.h, строка 90 · function

```
const VdfVector * VdfDataManagerBasedSubExecutor::_GetParentExecutorValue(const VdfOutput & output,const VdfMask & mask) const
```

AST · строки 90–97

```
93 Объявляет — const VdfExecutorInterface *parentExecutor = Base::GetParentExecutor();
94 Возвращает parentExecutor ? parentExecutor->GetOutputValue(output, mask) : nullptr
```

<a id="sym-766112"></a>

## VdfDataManagerFacade::VdfDataManagerFacade

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/dataManagerFacade.h, строка 26 · function

```
VdfDataManagerFacade::VdfDataManagerFacade(const VdfExecutorInterface & executor)
```

AST · строки 26–28

```
27 Инициализирует — : _executor(&executor)
28 Пустое тело функции.
```

<a id="sym-766113"></a>

## VdfDataManagerFacade::GetOutputValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/dataManagerFacade.h, строка 34 · function

```
const VdfVector * VdfDataManagerFacade::GetOutputValue(const VdfOutput & output,const VdfMask & mask) const
```

Возвращает результат _executor->GetOutputValue с аргументами output, mask. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–38

```
37 Возвращает _executor->GetOutputValue(output, mask)
```

<a id="sym-766114"></a>

## Vdf_ExecutorDataManagerTraits::OutputData::OutputData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/dataManagerHashTable.h, строка 45 · function

```
Vdf_ExecutorDataManagerTraits::OutputData::OutputData()
```

AST · строки 45–49

```
45 Инициализирует — : invalidationTimestamp( VdfExecutorInvalidationData::InitialInvalidationTimestamp), touched(false)
49 Пустое тело функции.
```

<a id="sym-766115"></a>

## VdfDataManagerHashTable::Resize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/dataManagerHashTable.h, строка 104 · prototype

```
VDF_API void VdfDataManagerHashTable::Resize(const VdfNetwork & network)
```

Реализация для этой записи пока не установлена.

<a id="sym-766116"></a>

## VdfDataManagerHashTable::IsValidDataHandle

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/dataManagerHashTable.h, строка 112 · function

```
bool VdfDataManagerHashTable::IsValidDataHandle(const DataHandle handle) const
```

Результат определяет оператор != для левого операнда handle и правого операнда nullptr.

AST · строки 112–114

```
113 Возвращает handle != nullptr
```

<a id="sym-766117"></a>

## VdfDataManagerHashTable::GetOrCreateDataHandle

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/dataManagerHashTable.h, строка 121 · function

```
DataHandle VdfDataManagerHashTable::GetOrCreateDataHandle(const VdfId outputId) const
```

AST · строки 121–131

```
122 Объявляет — _DataMap::iterator it = _outputData.find(outputId);
123 Если (it == _outputData.end())
124   Записывает в it значение _outputData.emplace( std::piecewise_construct, std::forward_as_tuple(outputId), std::forward_as_tuple()) .first
130 Возвращает &it->second
```

<a id="sym-766118"></a>

## VdfDataManagerHashTable::GetDataHandle

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/dataManagerHashTable.h, строка 137 · function

```
DataHandle VdfDataManagerHashTable::GetDataHandle(const VdfId outputId) const
```

Возвращает результат TfMapLookupPtr с аргументами _outputData, outputId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 137–139

```
138 Возвращает TfMapLookupPtr(_outputData, outputId)
```

<a id="sym-766119"></a>

## VdfDataManagerHashTable::GetBufferData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/dataManagerHashTable.h, строка 146 · function

```
VdfExecutorBufferData * VdfDataManagerHashTable::GetBufferData(const DataHandle handle) const
```

Применяет унарный оператор & к handle->bufferData и возвращает результат.

AST · строки 146–148

```
147 Возвращает &handle->bufferData
```

<a id="sym-766120"></a>

## VdfDataManagerHashTable::GetInvalidationData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/dataManagerHashTable.h, строка 156 · function

```
VdfExecutorInvalidationData * VdfDataManagerHashTable::GetInvalidationData(const DataHandle handle) const
```

Применяет унарный оператор & к handle->invalidationData и возвращает результат.

AST · строки 156–159

```
158 Возвращает &handle->invalidationData
```

<a id="sym-766121"></a>

## VdfDataManagerHashTable::GetInvalidationTimestamp

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/dataManagerHashTable.h, строка 171 · function

```
VdfInvalidationTimestamp VdfDataManagerHashTable::GetInvalidationTimestamp(const DataHandle handle) const
```

AST · строки 171–174

```
173 Возвращает handle->invalidationTimestamp
```

<a id="sym-766122"></a>

## VdfDataManagerHashTable::SetInvalidationTimestamp

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/dataManagerHashTable.h, строка 181 · function

```
void VdfDataManagerHashTable::SetInvalidationTimestamp(const DataHandle handle,VdfInvalidationTimestamp timestamp)
```

Выполняет присваивание handle->invalidationTimestamp из timestamp. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 181–185

```
184 Записывает в handle->invalidationTimestamp значение timestamp
```

<a id="sym-766123"></a>

## VdfDataManagerHashTable::GetSMBLData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/dataManagerHashTable.h, строка 194 · function

```
VdfSMBLData * VdfDataManagerHashTable::GetSMBLData(const DataHandle handle) const
```

Возвращает результат handle->smblData.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 194–196

```
195 Возвращает handle->smblData.get()
```

<a id="sym-766124"></a>

## VdfDataManagerHashTable::GetOrCreateSMBLData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/dataManagerHashTable.h, строка 204 · function

```
VdfSMBLData * VdfDataManagerHashTable::GetOrCreateSMBLData(const DataHandle handle) const
```

AST · строки 204–209

```
205 Если (!handle->smblData)
206   Вызывает handle->smblData.reset(new VdfSMBLData())
208 Возвращает handle->smblData.get()
```

<a id="sym-766125"></a>

## VdfDataManagerHashTable::IsTouched

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/dataManagerHashTable.h, строка 217 · function

```
bool VdfDataManagerHashTable::IsTouched(const DataHandle handle) const
```

AST · строки 217–219

```
218 Возвращает handle->touched
```

<a id="sym-766126"></a>

## VdfDataManagerHashTable::Touch

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/dataManagerHashTable.h, строка 227 · function

```
void VdfDataManagerHashTable::Touch(const DataHandle handle) const
```

Выполняет присваивание handle->touched из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 227–229

```
228 Записывает в handle->touched значение true
```

<a id="sym-766127"></a>

## VdfDataManagerHashTable::Untouch

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/dataManagerHashTable.h, строка 237 · function

```
bool VdfDataManagerHashTable::Untouch(const DataHandle handle)
```

AST · строки 237–241

```
238 Объявляет — const bool wasTouched = handle->touched;
239 Записывает в handle->touched значение false
240 Возвращает wasTouched
```

<a id="sym-766128"></a>

## VdfDataManagerHashTable::ClearDataForOutput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/dataManagerHashTable.h, строка 245 · function

```
void VdfDataManagerHashTable::ClearDataForOutput(const VdfId outputId)
```

Передаёт управление _outputData.erase с аргументами outputId. Сам вызов записан как отдельная инструкция.

AST · строки 245–247

```
246 Вызывает _outputData.erase(outputId)
```

<a id="sym-766129"></a>

## VdfDataManagerHashTable::Clear

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/dataManagerHashTable.h, строка 251 · function

```
void VdfDataManagerHashTable::Clear()
```

Передаёт управление TfReset с аргументами _outputData. Сам вызов записан как отдельная инструкция.

AST · строки 251–253

```
252 Вызывает TfReset(_outputData)
```

<a id="sym-766130"></a>

## VdfDataManagerHashTable::IsEmpty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/dataManagerHashTable.h, строка 257 · function

```
bool VdfDataManagerHashTable::IsEmpty() const
```

Возвращает результат _outputData.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 257–259

```
258 Возвращает _outputData.empty()
```

<a id="sym-766131"></a>

## Vdf_DataManagerVectorAllocate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/dataManagerVector.h, строка 70 · prototype

```
VDF_API Vdf_ExecutorDataVector * Vdf_DataManagerVectorAllocate(const VdfNetwork & network)
```

Реализация для этой записи пока не установлена.

<a id="sym-766132"></a>

## Vdf_DataManagerVectorDeallocateNow

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/dataManagerVector.h, строка 76 · prototype

```
VDF_API void Vdf_DataManagerVectorDeallocateNow(Vdf_ExecutorDataVector * data)
```

Реализация для этой записи пока не установлена.

<a id="sym-766133"></a>

## Vdf_DataManagerVectorDeallocateLater

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/dataManagerVector.h, строка 83 · prototype

```
VDF_API void Vdf_DataManagerVectorDeallocateLater(Vdf_ExecutorDataVector * data)
```

Реализация для этой записи пока не установлена.

<a id="sym-766134"></a>

## VdfDataManagerVector::VdfDataManagerVector

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/dataManagerVector.h, строка 114 · function

```
VdfDataManagerVector::VdfDataManagerVector()
```

AST · строки 114–114

```
114 Инициализирует — : _data(nullptr)
114 Пустое тело функции.
```

<a id="sym-766135"></a>

## VdfDataManagerVector::~VdfDataManagerVector

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/dataManagerVector.h, строка 118 · prototype

```
VdfDataManagerVector::~VdfDataManagerVector()
```

[Разбор связанной реализации](symbols-0767.md#sym-766152)

Комментарий исходника

```
Destructor
```

<a id="sym-766136"></a>

## VdfDataManagerVector::Resize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/dataManagerVector.h, строка 122 · prototype

```
void VdfDataManagerVector::Resize(const VdfNetwork & network)
```

[Разбор связанной реализации](symbols-0767.md#sym-766153)

Комментарий исходника

```
Resize the data manager to accommodate the given network.
```

<a id="sym-766137"></a>

## VdfDataManagerVector::IsValidDataHandle

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/dataManagerVector.h, строка 130 · function

```
bool VdfDataManagerVector::IsValidDataHandle(const DataHandle handle) const
```

Результат определяет оператор != для левого операнда handle и правого операнда Vdf_ExecutorDataVector::InvalidHandle.

AST · строки 130–132

```
131 Возвращает handle != Vdf_ExecutorDataVector::InvalidHandle
```

<a id="sym-766138"></a>

## VdfDataManagerVector::GetOrCreateDataHandle

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/dataManagerVector.h, строка 139 · function

```
DataHandle VdfDataManagerVector::GetOrCreateDataHandle(const VdfId outputId) const
```

Возвращает результат _data->GetOrCreateDataHandle с аргументами outputId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 139–141

```
140 Возвращает _data->GetOrCreateDataHandle(outputId)
```

<a id="sym-766139"></a>

## VdfDataManagerVector::GetDataHandle

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/dataManagerVector.h, строка 147 · function

```
DataHandle VdfDataManagerVector::GetDataHandle(const VdfId outputId) const
```

AST · строки 147–151

```
148 Возвращает _data ? _data->GetDataHandle(outputId) : Vdf_ExecutorDataVector::InvalidHandle
```

<a id="sym-766140"></a>

## VdfDataManagerVector::GetBufferData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/dataManagerVector.h, строка 158 · function

```
VdfExecutorBufferData * VdfDataManagerVector::GetBufferData(const DataHandle handle) const
```

Возвращает результат _data->GetBufferData с аргументами handle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 158–160

```
159 Возвращает _data->GetBufferData(handle)
```

<a id="sym-766141"></a>

## VdfDataManagerVector::GetInvalidationData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/dataManagerVector.h, строка 168 · function

```
VdfExecutorInvalidationData * VdfDataManagerVector::GetInvalidationData(const DataHandle handle) const
```

Возвращает результат _data->GetInvalidationData с аргументами handle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 168–171

```
170 Возвращает _data->GetInvalidationData(handle)
```

<a id="sym-766142"></a>

## VdfDataManagerVector::GetInvalidationTimestamp

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/dataManagerVector.h, строка 183 · function

```
VdfInvalidationTimestamp VdfDataManagerVector::GetInvalidationTimestamp(const DataHandle handle) const
```

Возвращает результат _data->GetInvalidationTimestamp с аргументами handle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 183–186

```
185 Возвращает _data->GetInvalidationTimestamp(handle)
```

<a id="sym-766143"></a>

## VdfDataManagerVector::SetInvalidationTimestamp

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/dataManagerVector.h, строка 193 · function

```
void VdfDataManagerVector::SetInvalidationTimestamp(const DataHandle handle,VdfInvalidationTimestamp timestamp)
```

Передаёт управление _data->SetInvalidationTimestamp с аргументами handle, timestamp. Сам вызов записан как отдельная инструкция.

AST · строки 193–197

```
196 Вызывает _data->SetInvalidationTimestamp(handle, timestamp)
```

<a id="sym-766144"></a>

## VdfDataManagerVector::GetSMBLData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/dataManagerVector.h, строка 206 · function

```
VdfSMBLData * VdfDataManagerVector::GetSMBLData(const DataHandle handle) const
```

Возвращает результат _data->GetSMBLData с аргументами handle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 206–208

```
207 Возвращает _data->GetSMBLData(handle)
```

<a id="sym-766145"></a>

## VdfDataManagerVector::GetOrCreateSMBLData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/dataManagerVector.h, строка 216 · function

```
VdfSMBLData * VdfDataManagerVector::GetOrCreateSMBLData(const DataHandle handle) const
```

Возвращает результат _data->GetOrCreateSMBLData с аргументами handle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 216–218

```
217 Возвращает _data->GetOrCreateSMBLData(handle)
```

<a id="sym-766146"></a>

## VdfDataManagerVector::IsTouched

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/dataManagerVector.h, строка 226 · function

```
bool VdfDataManagerVector::IsTouched(const DataHandle handle) const
```

Возвращает результат _data->IsTouched с аргументами handle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 226–228

```
227 Возвращает _data->IsTouched(handle)
```

<a id="sym-766147"></a>

## VdfDataManagerVector::Touch

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/dataManagerVector.h, строка 236 · function

```
void VdfDataManagerVector::Touch(const DataHandle handle) const
```

Передаёт управление _data->Touch с аргументами handle. Сам вызов записан как отдельная инструкция.

AST · строки 236–238

```
237 Вызывает _data->Touch(handle)
```

<a id="sym-766148"></a>

## VdfDataManagerVector::Untouch

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/dataManagerVector.h, строка 246 · function

```
bool VdfDataManagerVector::Untouch(const DataHandle handle)
```

Возвращает результат _data->Untouch с аргументами handle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 246–248

```
247 Возвращает _data->Untouch(handle)
```

<a id="sym-766149"></a>

## VdfDataManagerVector::ClearDataForOutput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/dataManagerVector.h, строка 252 · prototype

```
void VdfDataManagerVector::ClearDataForOutput(const VdfId outputId)
```

[Разбор связанной реализации](symbols-0767.md#sym-766154)

Комментарий исходника

```
Clears the executor data for a specific output
```

<a id="sym-766150"></a>

## VdfDataManagerVector::Clear

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/dataManagerVector.h, строка 256 · prototype

```
void VdfDataManagerVector::Clear()
```

[Разбор связанной реализации](symbols-0767.md#sym-766155)

Комментарий исходника

```
Clears all the data from this manager.
```

<a id="sym-766151"></a>

## VdfDataManagerVector::IsEmpty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/dataManagerVector.h, строка 260 · function

```
bool VdfDataManagerVector::IsEmpty() const
```

AST · строки 260–262

```
261 Возвращает !_data || _data->GetNumData() == 0
```

<a id="sym-766152"></a>

## VdfDataManagerVector::~VdfDataManagerVector

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/dataManagerVector.h, строка 275 · function

```
VdfDataManagerVector::~VdfDataManagerVector()
```

AST · строки 275–282

```
277 Если (DeallocationMode == VdfDataManagerDeallocationMode::Immediate)
278   Вызывает Vdf_DataManagerVectorDeallocateNow(_data)
279 Иначе
280   Вызывает Vdf_DataManagerVectorDeallocateLater(_data)
```

<a id="sym-766153"></a>

## VdfDataManagerVector::Resize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/dataManagerVector.h, строка 286 · function

```
void VdfDataManagerVector::Resize(const VdfNetwork & network)
```

AST · строки 286–297

```
289 Если (!_data)
290   Записывает в _data значение Vdf_DataManagerVectorAllocate(network)
294 Иначе
295   Вызывает _data->Resize(network)
```

<a id="sym-766154"></a>

## VdfDataManagerVector::ClearDataForOutput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/dataManagerVector.h, строка 301 · function

```
void VdfDataManagerVector::ClearDataForOutput(const VdfId outputId)
```

AST · строки 301–311

```
305 Если (_data)
306   Объявляет — const DataHandle dataHandle = _data->GetDataHandle(outputId);
307   Если (IsValidDataHandle(dataHandle))
308     Вызывает _data->Reset(dataHandle, outputId)
```

<a id="sym-766155"></a>

## VdfDataManagerVector::Clear

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/dataManagerVector.h, строка 315 · function

```
void VdfDataManagerVector::Clear()
```

AST · строки 315–321

```
318 Если (_data)
319   Вызывает _data->Clear()
```

<a id="sym-766156"></a>

## VdfDatalessExecutor::~VdfDatalessExecutor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/datalessExecutor.h, строка 39 · prototype

```
VDF_API VdfDatalessExecutor::~VdfDatalessExecutor()
```

Реализация для этой записи пока не установлена.

<a id="sym-766157"></a>

## VdfDatalessExecutor::SetOutputValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/datalessExecutor.h, строка 46 · prototype

```
VDF_API void VdfDatalessExecutor::SetOutputValue(const VdfOutput & output,const VdfVector & value,const VdfMask & mask)
```

Реализация для этой записи пока не установлена.

<a id="sym-766158"></a>

## VdfDatalessExecutor::TakeOutputValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/datalessExecutor.h, строка 56 · prototype

```
VDF_API bool VdfDatalessExecutor::TakeOutputValue(const VdfOutput & output,VdfVector * value,const VdfMask & mask)
```

Реализация для этой записи пока не установлена.

<a id="sym-766159"></a>

## VdfDatalessExecutor::IsEmpty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/datalessExecutor.h, строка 66 · function

```
bool VdfDatalessExecutor::IsEmpty() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 66–68

```
67 Возвращает true
```

<a id="sym-766160"></a>

## VdfDatalessExecutor::VdfDatalessExecutor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/datalessExecutor.h, строка 75 · prototype

```
VDF_API VdfDatalessExecutor::VdfDatalessExecutor()
```

Реализация для этой записи пока не установлена.

<a id="sym-766161"></a>

## VdfDatalessExecutor::_GetInputValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/datalessExecutor.h, строка 79 · function

```
const VdfVector * VdfDatalessExecutor::_GetInputValue(const VdfConnection & connection,const VdfMask & mask) const
```

AST · строки 79–83

```
82 Возвращает NULL
```

<a id="sym-766162"></a>

## VdfDatalessExecutor::_GetOutputValueForReading

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/datalessExecutor.h, строка 87 · function

```
const VdfVector * VdfDatalessExecutor::_GetOutputValueForReading(const VdfOutput & output,const VdfMask & mask) const
```

AST · строки 87–91

```
90 Возвращает NULL
```

<a id="sym-766163"></a>

## VdfDatalessExecutor::_GetOutputValueForWriting

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/datalessExecutor.h, строка 95 · function

```
VdfVector * VdfDatalessExecutor::_GetOutputValueForWriting(const VdfOutput & output) const
```

AST · строки 95–98

```
97 Возвращает NULL
```

<a id="sym-766164"></a>

## VdfDatalessExecutor::_ClearDataForOutput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/datalessExecutor.h, строка 104 · function

```
void VdfDatalessExecutor::_ClearDataForOutput(const VdfId outputId,const VdfId nodeId)
```

AST · строки 104–105

```
105 Пустое тело функции.
```

<a id="sym-766165"></a>

## VdfDatalessExecutor::_ClearData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/datalessExecutor.h, строка 111 · function

```
void VdfDatalessExecutor::_ClearData()
```

AST · строки 111–111

```
111 Пустое тело функции.
```

<a id="sym-766166"></a>

## VdfDatalessExecutor::_UpdateInvalidationTimestamp

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/datalessExecutor.h, строка 119 · function

```
void VdfDatalessExecutor::_UpdateInvalidationTimestamp()
```

AST · строки 119–119

```
119 Пустое тело функции.
```

<a id="sym-766167"></a>

## VdfDatalessExecutor::_SetReferenceOutputValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/datalessExecutor.h, строка 127 · prototype

```
VDF_API void VdfDatalessExecutor::_SetReferenceOutputValue(const VdfOutput & destOutput,const VdfOutput & sourceOutput,const VdfMask & sourceMask) const
```

Реализация для этой записи пока не установлена.

<a id="sym-766168"></a>

## VdfDatalessExecutor::_TouchOutput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/datalessExecutor.h, строка 138 · function

```
void VdfDatalessExecutor::_TouchOutput(const VdfOutput & output) const
```

AST · строки 138–138

```
138 Пустое тело функции.
```

<a id="sym-766169"></a>

## TF_DEBUG_CODES

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/debugCodes.h, строка 20 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_DEBUG_CODES(VDF_MUNG_BUFFER_LOCKING,VDF_SPARSE_INPUT_PATH_FINDER,VDF_SCHEDULING)
```

[Одноимённые определения макроса](macros.md#macro-1863)

Комментарий исходника

```
TF_DEBUG codes for Vdf execution.
```

<a id="sym-766170"></a>

## TF_CONDITIONALLY_COMPILE_TIME_ENABLED_DEBUG_CODES

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/debugCodes.h, строка 33 · prototype

```
TF_CONDITIONALLY_COMPILE_TIME_ENABLED_DEBUG_CODES(false,VDF_PBEE_TRACE)
```

[Одноимённые определения макроса](macros.md#macro-1862)

Комментарий исходника

```
Pull-based Executor Engine debug output
```

<a id="sym-766171"></a>

## TF_CONDITIONALLY_COMPILE_TIME_ENABLED_DEBUG_CODES

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/debugCodes.h, строка 39 · prototype

```
TF_CONDITIONALLY_COMPILE_TIME_ENABLED_DEBUG_CODES(false,VDF_SEE_TRACE)
```

[Одноимённые определения макроса](macros.md#macro-1862)

Комментарий исходника

```
Speculation Executor Engine debug output
```

<a id="sym-766172"></a>

## Vdf_DefaultInitAllocator::construct

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/defaultInitAllocator.h, строка 46 · function

```
void Vdf_DefaultInitAllocator::construct(U * ptr)
```

AST · строки 46–50

```
49 Операция — ::new(static_cast<void*>(ptr)) U
```

<a id="sym-766173"></a>

## Vdf_DefaultInitAllocator::construct

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/defaultInitAllocator.h, строка 56 · function

```
void Vdf_DefaultInitAllocator::construct(U * ptr,Args &&...args)
```

AST · строки 56–61

```
57 Вызывает std::allocator_traits<AllocatorBase>::construct( static_cast<AllocatorBase&>(*this), ptr, std::forward<Args>(args)...)
```

<a id="sym-766174"></a>

## Vdf_ErrorHelper::Vdf_ErrorHelper

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/error.h, строка 20 · function

```
Vdf_ErrorHelper::Vdf_ErrorHelper(TfCallContext const & context,TfDiagnosticType type=TF_DIAGNOSTIC_INVALID_TYPE)
```

AST · строки 20–22

```
21 Инициализирует — : Tf_DiagnosticHelper(context, type)
22 Пустое тело функции.
```

<a id="sym-766175"></a>

## Vdf_ErrorHelper::FatalError

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/error.h, строка 24 · prototype

```
VDF_API void Vdf_ErrorHelper::FatalError(const VdfNode & node,std::string const & msg) const
```

[Одноимённые определения макроса](macros.md#macro-568)

<a id="sym-766176"></a>

## Vdf_ErrorHelper::FatalError

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/error.h, строка 26 · prototype

```
VDF_API void Vdf_ErrorHelper::FatalError(const VdfNode & node,char const * fmt,...) const
```

[Одноимённые определения макроса](macros.md#macro-568)

<a id="sym-766177"></a>

## VdfEstimateSize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/estimateSize.h, строка 55 · function

```
PXR_NAMESPACE_OPEN_SCOPE size_t VdfEstimateSize(const T &)
```

Возвращает результат sizeof с аргументами T. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–58

```
57 Возвращает sizeof(T)
```

<a id="sym-766178"></a>

## VdfEstimateSize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/estimateSize.h, строка 64 · function

```
size_t VdfEstimateSize(const TfSmallVector<T,N> & v)
```

AST · строки 64–73

```
69 Объявляет — const size_t numExternal = (v.capacity() > N) ? v.capacity() : 0;
70 Объявляет — const size_t elementSize = v.empty() ? sizeof(T) : VdfEstimateSize(v.front());
72 Возвращает sizeof(TfSmallVector<T, N>) + numExternal * elementSize
```

<a id="sym-766179"></a>

## VdfEstimateSize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/estimateSize.h, строка 79 · function

```
size_t VdfEstimateSize(const std::vector<T,A> & v)
```

AST · строки 79–87

```
84 Объявляет — const size_t elementSize = v.empty() ? sizeof(T) : VdfEstimateSize(v.front());
86 Возвращает sizeof(std::vector<T, A>) + v.capacity() * elementSize
```

<a id="sym-766180"></a>

## VdfEstimateSize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/estimateSize.h, строка 93 · function

```
size_t VdfEstimateSize(const std::shared_ptr<T> & p)
```

AST · строки 93–96

```
95 Возвращает sizeof(std::shared_ptr<T>) + (p ? VdfEstimateSize(*p) : 0)
```

<a id="sym-766181"></a>

## VdfEvaluationState::VdfEvaluationState

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/evaluationState.h, строка 35 · function

```
VdfEvaluationState::VdfEvaluationState(const VdfExecutorInterface & executor,const VdfSchedule & schedule,VdfExecutorErrorLogger * errorLogger)
```

AST · строки 35–42

```
38 Инициализирует — : _executor(executor), _schedule(schedule), _errorLogger(errorLogger)
42 Пустое тело функции.
```

<a id="sym-766182"></a>

## VdfEvaluationState::GetExecutor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/evaluationState.h, строка 46 · function

```
const VdfExecutorInterface & VdfEvaluationState::GetExecutor() const
```

Границы Ctags · строки 46–48

```
47 Возвращает _executor
```

<a id="sym-766183"></a>

## VdfEvaluationState::GetSchedule

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/evaluationState.h, строка 52 · function

```
const VdfSchedule & VdfEvaluationState::GetSchedule() const
```

Границы Ctags · строки 52–54

```
53 Возвращает _schedule
```

<a id="sym-766184"></a>

## VdfEvaluationState::GetErrorLogger

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/evaluationState.h, строка 58 · function

```
VdfExecutorErrorLogger * VdfEvaluationState::GetErrorLogger() const
```

AST · строки 58–60

```
59 Возвращает _errorLogger
```

<a id="sym-766185"></a>

## VdfEvaluationState::LogWarning

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/evaluationState.h, строка 65 · prototype

```
VDF_API void VdfEvaluationState::LogWarning(const VdfNode & node,const std::string & warning) const
```

[Одноимённые определения макроса](macros.md#macro-1533)

<a id="sym-766186"></a>

## Vdf_ExecNodeDebugName::Vdf_ExecNodeDebugName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/execNodeDebugName.h, строка 31 · function

```
Vdf_ExecNodeDebugName::Vdf_ExecNodeDebugName(const VdfNode & node,VdfNodeDebugNameCallback && callback)
```

AST · строки 31–41

```
34 Инициализирует — : _node(&node) , _callback(std::move(callback))
37 Вызывает TF_VERIFY( _callback, "Null callback for node: %s", ArchGetDemangled(typeid(node)).c_str())
```

<a id="sym-766187"></a>

## Vdf_ExecNodeDebugName::_InitializeDebugName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/execNodeDebugName.h, строка 48 · function

```
void Vdf_ExecNodeDebugName::_InitializeDebugName() const
```

AST · строки 48–55

```
52 Записывает в _debugName значение (_callback) ? TfToken(ArchGetDemangled(typeid(*_node)) + " " + _callback()) : TfToken(ArchGetDemangled(typeid(*_node)))
```

<a id="sym-766188"></a>

## Vdf_ExecNodeDebugName::_GetDebugName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/execNodeDebugName.h, строка 60 · function

```
const std::string Vdf_ExecNodeDebugName::_GetDebugName() const
```

AST · строки 60–66

```
62 Если (_debugName.IsEmpty())
63   Вызывает _InitializeDebugName()
65 Возвращает _debugName.GetString()
```

<a id="sym-766189"></a>

## VdfExecutionStats::Event::Event

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executionStats.h, строка 82 · function

```
VdfExecutionStats::Event::Event(EventType event,VdfId nodeId,EventData data)
```

AST · строки 82–86

```
85 Инициализирует — : nodeId(nodeId), data(data), event(event)
86 Пустое тело функции.
```

<a id="sym-766190"></a>

## VdfExecutionStats::ScopedEvent::ScopedEvent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executionStats.h, строка 95 · prototype

```
VDF_API VdfExecutionStats::ScopedEvent::ScopedEvent(VdfExecutionStats * stats,const VdfNode & node,EventType eventType)
```

Реализация для этой записи пока не установлена.

<a id="sym-766191"></a>

## VdfExecutionStats::ScopedEvent::~ScopedEvent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executionStats.h, строка 101 · prototype

```
VDF_API VdfExecutionStats::ScopedEvent::~ScopedEvent()
```

Реализация для этой записи пока не установлена.

<a id="sym-766192"></a>

## VdfExecutionStats::ScopedMallocEvent::ScopedMallocEvent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executionStats.h, строка 116 · prototype

```
VDF_API VdfExecutionStats::ScopedMallocEvent::ScopedMallocEvent(VdfExecutionStats * stats,const VdfNode & node,EventType eventType)
```

Реализация для этой записи пока не установлена.

<a id="sym-766193"></a>

## VdfExecutionStats::ScopedMallocEvent::~ScopedMallocEvent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executionStats.h, строка 122 · prototype

```
VDF_API VdfExecutionStats::ScopedMallocEvent::~ScopedMallocEvent()
```

Реализация для этой записи пока не установлена.

<a id="sym-766194"></a>

## VdfExecutionStats::VdfExecutionStats

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executionStats.h, строка 131 · prototype

```
VDF_API VdfExecutionStats::VdfExecutionStats(const VdfNetwork * network)
```

Реализация для этой записи пока не установлена.

<a id="sym-766195"></a>

## VdfExecutionStats::~VdfExecutionStats

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executionStats.h, строка 136 · prototype

```
VDF_API VdfExecutionStats::~VdfExecutionStats()
```

Реализация для этой записи пока не установлена.

<a id="sym-766196"></a>

## VdfExecutionStats::LogData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executionStats.h, строка 140 · function

```
void VdfExecutionStats::LogData(EventType event,const VdfNode & node,EventData data)
```

AST · строки 140–142

```
141 Вызывает _Log(event, node.GetId(), data)
```

<a id="sym-766197"></a>

## VdfExecutionStats::LogTimestamp

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executionStats.h, строка 146 · function

```
void VdfExecutionStats::LogTimestamp(EventType event,const VdfNode & node)
```

Передаёт управление _LogTime с аргументами event, node. Сам вызов записан как отдельная инструкция.

AST · строки 146–148

```
147 Вызывает _LogTime(event, node)
```

<a id="sym-766198"></a>

## VdfExecutionStats::LogBeginTimestamp

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executionStats.h, строка 153 · function

```
void VdfExecutionStats::LogBeginTimestamp(EventType event,const VdfNode & node)
```

AST · строки 153–155

```
154 Вызывает _LogTime(_TagBegin(event), node)
```

<a id="sym-766199"></a>

## VdfExecutionStats::LogEndTimestamp

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executionStats.h, строка 160 · function

```
void VdfExecutionStats::LogEndTimestamp(EventType event,const VdfNode & node)
```

AST · строки 160–162

```
161 Вызывает _LogTime(_TagEnd(event), node)
```

<a id="sym-766200"></a>

## VdfExecutionStats::AddSubStat

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executionStats.h, строка 167 · prototype

```
VDF_API VdfExecutionStats * VdfExecutionStats::AddSubStat(const VdfNetwork * network,const VdfNode * invokingNode)
```

Реализация для этой записи пока не установлена.

<a id="sym-766201"></a>

## VdfExecutionStats::GetInvokingNodeId

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executionStats.h, строка 173 · function

```
const std::optional<VdfId> & VdfExecutionStats::GetInvokingNodeId() const
```

Границы Ctags · строки 173–175

```
174 Возвращает _invokingNodeId
```

<a id="sym-766202"></a>

## VdfExecutionStats::GetMallocTagName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executionStats.h, строка 180 · prototype

```
VDF_API std::string VdfExecutionStats::GetMallocTagName(const VdfId * invokingNodeId,const VdfNode & node)
```

Реализация для этой записи пока не установлена.

<a id="sym-766203"></a>

## VdfExecutionStats::GetBaseEvent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executionStats.h, строка 186 · function

```
EventType VdfExecutionStats::GetBaseEvent(EventType event)
```

AST · строки 186–188

```
187 Возвращает (EventType)(static_cast<uint8_t>(event) & 0x3F)
```

<a id="sym-766204"></a>

## VdfExecutionStats::IsEndEvent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executionStats.h, строка 193 · function

```
bool VdfExecutionStats::IsEndEvent(EventType event)
```

AST · строки 193–195

```
194 Возвращает 0x40 & static_cast<uint8_t>(event)
```

<a id="sym-766205"></a>

## VdfExecutionStats::IsBeginEvent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executionStats.h, строка 199 · function

```
bool VdfExecutionStats::IsBeginEvent(EventType event)
```

AST · строки 199–201

```
200 Возвращает !IsEndEvent(event)
```

<a id="sym-766206"></a>

## VdfExecutionStats::VdfExecutionStats

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executionStats.h, строка 207 · prototype

```
VDF_API VdfExecutionStats::VdfExecutionStats(const VdfNetwork * network,VdfId nodeId)
```

Реализация для этой записи пока не установлена.

<a id="sym-766207"></a>

## VdfExecutionStats::_Log

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executionStats.h, строка 211 · function

```
void VdfExecutionStats::_Log(EventType event,VdfId nodeId,EventData data)
```

AST · строки 211–214

```
213 Вызывает _events.local().events.push_back(Event(event, nodeId, data))
```

<a id="sym-766208"></a>

## VdfExecutionStats::_LogTime

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executionStats.h, строка 218 · function

```
void VdfExecutionStats::_LogTime(EventType event,const VdfNode & node)
```

AST · строки 218–221

```
220 Вызывает _Log(event, node.GetId(), ArchGetTickTime())
```

<a id="sym-766209"></a>

## VdfExecutionStats::_AddSubStat

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executionStats.h, строка 226 · prototype

```
VDF_API VdfExecutionStats * VdfExecutionStats::_AddSubStat(const VdfNetwork * network,VdfId invokingNodeId)
```

Реализация для этой записи пока не установлена.

<a id="sym-766210"></a>

## VdfExecutionStats::_TagBegin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executionStats.h, строка 232 · function

```
EventType VdfExecutionStats::_TagBegin(EventType event)
```

AST · строки 232–234

```
233 Возвращает (EventType)(static_cast<uint8_t>(event) | _StartFlag)
```

<a id="sym-766211"></a>

## VdfExecutionStats::_TagEnd

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executionStats.h, строка 238 · function

```
EventType VdfExecutionStats::_TagEnd(EventType event)
```

AST · строки 238–240

```
239 Возвращает (EventType)(static_cast<uint8_t>(event) | _EndFlag)
```

<a id="sym-766212"></a>

## VdfExecutionStats::_PerThreadEvents::_PerThreadEvents

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executionStats.h, строка 256 · function

```
VdfExecutionStats::_PerThreadEvents::_PerThreadEvents()
```

AST · строки 256–256

```
256 Инициализирует — : threadId(std::this_thread::get_id())
256 Пустое тело функции.
```

<a id="sym-766213"></a>

## VdfExecutionStatsProcessor::~VdfExecutionStatsProcessor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executionStatsProcessor.h, строка 34 · prototype

```
VDF_API VdfExecutionStatsProcessor::~VdfExecutionStatsProcessor()
```

Реализация для этой записи пока не установлена.

<a id="sym-766214"></a>

## VdfExecutionStatsProcessor::Process

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executionStatsProcessor.h, строка 40 · prototype

```
VDF_API void VdfExecutionStatsProcessor::Process(const VdfExecutionStats * stats)
```

Реализация для этой записи пока не установлена.

<a id="sym-766215"></a>

## VdfExecutionStatsProcessor::GetNetwork

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executionStatsProcessor.h, строка 51 · prototype

```
VDF_API const VdfNetwork * VdfExecutionStatsProcessor::GetNetwork() const
```

Реализация для этой записи пока не установлена.

<a id="sym-766216"></a>

## VdfExecutionStatsProcessor::VdfExecutionStatsProcessor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executionStatsProcessor.h, строка 57 · prototype

```
VDF_API VdfExecutionStatsProcessor::VdfExecutionStatsProcessor()
```

Реализация для этой записи пока не установлена.

<a id="sym-766217"></a>

## VdfExecutionStatsProcessor::_ProcessEvent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executionStatsProcessor.h, строка 62 · prototype

```
void VdfExecutionStatsProcessor::_ProcessEvent(ThreadId threadId,const VdfExecutionStats::Event & event)
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-766218"></a>

## VdfExecutionStatsProcessor::_ProcessSubStat

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executionStatsProcessor.h, строка 73 · prototype

```
void VdfExecutionStatsProcessor::_ProcessSubStat(const VdfExecutionStats * subStat)
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-766219"></a>

## VdfExecutionStatsProcessor::_PreProcess

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executionStatsProcessor.h, строка 78 · function

```
void VdfExecutionStatsProcessor::_PreProcess()
```

AST · строки 78–78

```
78 Пустое тело функции.
```

<a id="sym-766220"></a>

## VdfExecutionStatsProcessor::_PostProcess

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executionStatsProcessor.h, строка 83 · function

```
void VdfExecutionStatsProcessor::_PostProcess()
```

AST · строки 83–83

```
83 Пустое тело функции.
```

<a id="sym-766221"></a>

## VdfExecutionStatsProcessor::_ProcessEvents

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executionStatsProcessor.h, строка 92 · prototype

```
VDF_API void VdfExecutionStatsProcessor::_ProcessEvents(const VdfExecutionStats * stats)
```

Реализация для этой записи пока не установлена.

<a id="sym-766222"></a>

## VdfExecutionStatsProcessor::_ProcessSubStats

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executionStatsProcessor.h, строка 97 · prototype

```
VDF_API void VdfExecutionStatsProcessor::_ProcessSubStats(const VdfExecutionStats * stats)
```

Реализация для этой записи пока не установлена.

<a id="sym-766223"></a>

## VdfExecutionTypeRegistry::VdfExecutionTypeRegistry

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executionTypeRegistry.h, строка 43 · prototype

```
VdfExecutionTypeRegistry::VdfExecutionTypeRegistry(const VdfExecutionTypeRegistry &)
```

Явное объявление · строки 43–43

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-766224"></a>

## VdfExecutionTypeRegistry::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executionTypeRegistry.h, строка 44 · prototype

```
VdfExecutionTypeRegistry & VdfExecutionTypeRegistry::operator =(const VdfExecutionTypeRegistry &)
```

Явное объявление · строки 44–44

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-766225"></a>

## VdfExecutionTypeRegistry::~VdfExecutionTypeRegistry

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executionTypeRegistry.h, строка 48 · prototype

```
VDF_API VdfExecutionTypeRegistry::~VdfExecutionTypeRegistry()
```

Реализация для этой записи пока не установлена.

<a id="sym-766226"></a>

## VdfExecutionTypeRegistry::GetInstance

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executionTypeRegistry.h, строка 53 · prototype

```
VDF_API VdfExecutionTypeRegistry & VdfExecutionTypeRegistry::GetInstance()
```

Реализация для этой записи пока не установлена.

<a id="sym-766227"></a>

## VdfExecutionTypeRegistry::Define

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executionTypeRegistry.h, строка 65 · prototype

```
TfType VdfExecutionTypeRegistry::Define(const T & fallback)
```

Комментарий исходника

```
Registers `T` with execution's runtime type dispatch system.

\p fallback is required because execution supports types that are not
default constructible as well as types for which a default-constructed
value is not the desired fallback value.

This call will also define `T` with TfType if it is not registered
yet.
```

<a id="sym-766228"></a>

## VdfExecutionTypeRegistry::Define

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executionTypeRegistry.h, строка 71 · prototype

```
TfType VdfExecutionTypeRegistry::Define(const T & fallback)
```

Комментарий исходника

```
Registers `T` with execution's runtime type dispatch system as a
derived type of `B`.
```

<a id="sym-766229"></a>

## VdfExecutionTypeRegistry::GetFallback

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executionTypeRegistry.h, строка 78 · prototype

```
const T & VdfExecutionTypeRegistry::GetFallback() const
```

[Разбор связанной реализации](symbols-0767.md#sym-766246)

Комментарий исходника

```
Returns the registered fallback value for `T` from the registry.

It is a fatal error to query types that are not registered.
```

<a id="sym-766230"></a>

## VdfExecutionTypeRegistry::CheckForRegistration

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executionTypeRegistry.h, строка 87 · function

```
TfType VdfExecutionTypeRegistry::CheckForRegistration()
```

AST · строки 87–89

```
88 Возвращает CheckForRegistration(typeid(T))
```

<a id="sym-766231"></a>

## VdfExecutionTypeRegistry::CheckForRegistration

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executionTypeRegistry.h, строка 96 · prototype

```
VDF_API TfType VdfExecutionTypeRegistry::CheckForRegistration(const std::type_info & typeInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-766232"></a>

## VdfExecutionTypeRegistry::CreateEmptyVector

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executionTypeRegistry.h, строка 104 · prototype

```
VDF_API VdfVector VdfExecutionTypeRegistry::CreateEmptyVector(TfType type)
```

Реализация для этой записи пока не установлена.

<a id="sym-766233"></a>

## VdfExecutionTypeRegistry::FillVector

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executionTypeRegistry.h, строка 109 · prototype

```
VDF_API void VdfExecutionTypeRegistry::FillVector(TfType type,size_t numElements,VdfVector * vector)
```

Реализация для этой записи пока не установлена.

<a id="sym-766234"></a>

## VdfExecutionTypeRegistry::VdfExecutionTypeRegistry

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executionTypeRegistry.h, строка 114 · prototype

```
VdfExecutionTypeRegistry::VdfExecutionTypeRegistry()
```

Вхождение вызова · строки 114–114

```
114 В теле другой функции вызывается VdfExecutionTypeRegistry(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-766235"></a>

## VdfExecutionTypeRegistry::_Define

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executionTypeRegistry.h, строка 118 · prototype

```
void VdfExecutionTypeRegistry::_Define(const T & fallback,TfType scalarType)
```

[Разбор связанной реализации](symbols-0767.md#sym-766245)

Комментарий исходника

```
Provides functionality common to both overloads of Define().
```

<a id="sym-766236"></a>

## VdfExecutionTypeRegistry::_InsertRegistration

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executionTypeRegistry.h, строка 128 · prototype

```
VDF_API std::pair<const _Value &,bool> VdfExecutionTypeRegistry::_InsertRegistration(TfType type,_Value && fallback)
```

Реализация для этой записи пока не установлена.

<a id="sym-766237"></a>

## VdfExecutionTypeRegistry::_GetFallback

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executionTypeRegistry.h, строка 135 · prototype

```
VDF_API const _Value & VdfExecutionTypeRegistry::_GetFallback(TfType type) const
```

Реализация для этой записи пока не установлена.

<a id="sym-766238"></a>

## VdfExecutionTypeRegistry::_CreateEmptyVector::Call

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executionTypeRegistry.h, строка 140 · function

```
VdfVector VdfExecutionTypeRegistry::_CreateEmptyVector::Call()
```

AST · строки 140–142

```
141 Возвращает VdfTypedVector<T>()
```

<a id="sym-766239"></a>

## VdfExecutionTypeRegistry::_FillVector::Call

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executionTypeRegistry.h, строка 148 · prototype

```
bool VdfExecutionTypeRegistry::_FillVector::Call(const _Value & fallback,size_t numElements,VdfVector * vector)
```

[Разбор связанной реализации](symbols-0767.md#sym-766247)

<a id="sym-766240"></a>

## VdfExecutionTypeRegistry::_Value::_Value

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executionTypeRegistry.h, строка 177 · function

```
VdfExecutionTypeRegistry::_Value::_Value(const T & fallback)
```

AST · строки 177–179

```
178 Инициализирует — : _ptr(TfAnyUniquePtr::New(fallback))
179 Пустое тело функции.
```

<a id="sym-766241"></a>

## VdfExecutionTypeRegistry::_Value::UncheckedGet

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executionTypeRegistry.h, строка 187 · function

```
const T & VdfExecutionTypeRegistry::_Value::UncheckedGet() const
```

Границы Ctags · строки 187–189

```
188 Возвращает *static_cast<const T*>(_ptr.Get())
```

<a id="sym-766242"></a>

## VdfExecutionTypeRegistry::_Value::Equals

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executionTypeRegistry.h, строка 195 · function

```
bool VdfExecutionTypeRegistry::_Value::Equals(const T & rhs) const
```

AST · строки 195–202

```
196 Если (VdfIsEqualityComparable<T>)
197   Возвращает UncheckedGet<T>() == rhs
199 Иначе
200   Возвращает true
```

<a id="sym-766243"></a>

## VdfExecutionTypeRegistry::Define

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executionTypeRegistry.h, строка 210 · function

```
TfType VdfExecutionTypeRegistry::Define(const T & fallback)
```

AST с фрагментами · строки 210–225

```
212 Объявляет — TfAutoMallocTag mallocTag("Vdf", "VdfExecutionTypeRegistry::Define");
214 Объявляет — TfType scalarType = TfType::Find<T>();
215 Если (scalarType.IsUnknown() || !TF_VERIFY(scalarType.GetTypeid() != typeid(void), "Type '%s' was declared but not defined", scalarType.GetTypeName().c_str()))
220   Записывает в scalarType значение TfType::Define<T>()
223 Вызывает VdfExecutionTypeRegistry::GetInstance()._Define(fallback, scalarType)
224 Возвращает scalarType
```

<a id="sym-766244"></a>

## VdfExecutionTypeRegistry::Define

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executionTypeRegistry.h, строка 229 · function

```
TfType VdfExecutionTypeRegistry::Define(const T & fallback)
```

AST с фрагментами · строки 229–244

```
231 Объявляет — TfAutoMallocTag mallocTag("Vdf", "VdfExecutionTypeRegistry::Define");
233 Объявляет — TfType scalarType = TfType::Find<T>();
234 Если (scalarType.IsUnknown() || !TF_VERIFY(scalarType.GetTypeid() != typeid(void), "Type '%s' was declared but not defined", scalarType.GetTypeName().c_str()))
239   Записывает в scalarType значение TfType::Define<T, B>()
242 Вызывает GetInstance()._Define(fallback, scalarType)
243 Возвращает scalarType
```

<a id="sym-766245"></a>

## VdfExecutionTypeRegistry::_Define

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executionTypeRegistry.h, строка 248 · function

```
void VdfExecutionTypeRegistry::_Define(const T & fallback,TfType scalarType)
```

AST · строки 248–266

```
253 Если (const auto [registeredFallback, inserted] = _InsertRegistration( scalarType, _Value(fallback)); !inserted)
255   Вызывает TF_VERIFY( registeredFallback.Equals(fallback), "Type %s registered more than once with different fallback " "values.", scalarType.GetTypeName().c_str())
260   Завершает вызов без значения
263 Вызывает VdfOutputSpec::_RegisterType<T>()
264 Вызывает _createEmptyVectorTable.RegisterType<T>()
265 Вызывает _fillVectorDispatchTable.RegisterType<T>()
```

<a id="sym-766246"></a>

## VdfExecutionTypeRegistry::GetFallback

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executionTypeRegistry.h, строка 270 · function

```
const T & VdfExecutionTypeRegistry::GetFallback() const
```

AST · строки 270–274

```
272 Объявляет — const _Value &fallback = _GetFallback(TfType::Find<T>());
273 Возвращает fallback.UncheckedGet<T>()
```

<a id="sym-766247"></a>

## VdfExecutionTypeRegistry::_FillVector::Call

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executionTypeRegistry.h, строка 278 · function

```
bool VdfExecutionTypeRegistry::_FillVector::Call(const _Value & fallback,size_t numElements,VdfVector * vector)
```

Границы Ctags · строки 278–293

```
283 Объявляет — const T &fallbackValue = fallback.UncheckedGet<T>();
285 Вызывает vector->Resize<T>(numElements)
286 Объявляет — VdfVector::ReadWriteAccessor<T> accessor = vector->GetReadWriteAccessor<T>();
288 Цикл — for (size_t i = 0; i < numElements; ++i)
289   Записывает в accessor[i] значение fallbackValue
292 Возвращает true
```

<a id="sym-766248"></a>

## VdfExecutorBufferData::VdfExecutorBufferData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorBufferData.h, строка 36 · prototype

```
VdfExecutorBufferData::VdfExecutorBufferData(const VdfExecutorBufferData &)
```

Явное объявление · строки 36–36

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-766249"></a>

## VdfExecutorBufferData::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorBufferData.h, строка 37 · prototype

```
VdfExecutorBufferData & VdfExecutorBufferData::operator =(const VdfExecutorBufferData &)
```

Явное объявление · строки 37–37

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-766250"></a>

## VdfExecutorBufferData::VdfExecutorBufferData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorBufferData.h, строка 41 · function

```
VdfExecutorBufferData::VdfExecutorBufferData()
```

AST · строки 41–41

```
41 Инициализирует — : _cacheAndFlags()
41 Пустое тело функции.
```

<a id="sym-766251"></a>

## VdfExecutorBufferData::~VdfExecutorBufferData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorBufferData.h, строка 46 · prototype

```
VDF_API VdfExecutorBufferData::~VdfExecutorBufferData()
```

Реализация для этой записи пока не установлена.

<a id="sym-766252"></a>

## VdfExecutorBufferData::Reset

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorBufferData.h, строка 51 · prototype

```
VDF_API void VdfExecutorBufferData::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-766253"></a>

## VdfExecutorBufferData::Clone

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorBufferData.h, строка 56 · prototype

```
VDF_API void VdfExecutorBufferData::Clone(VdfExecutorBufferData * dest) const
```

Реализация для этой записи пока не установлена.

<a id="sym-766254"></a>

## VdfExecutorBufferData::CreateExecutorCache

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorBufferData.h, строка 60 · prototype

```
VdfVector * VdfExecutorBufferData::CreateExecutorCache(const VdfOutputSpec & spec)
```

[Разбор связанной реализации](symbols-0767.md#sym-766275)

Комментарий исходника

```
Creates a new executor cache for this buffer.
```

<a id="sym-766255"></a>

## VdfExecutorBufferData::CreateExecutorCache

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorBufferData.h, строка 65 · prototype

```
VdfVector * VdfExecutorBufferData::CreateExecutorCache(const VdfOutputSpec & spec,const VdfMask::Bits & bits)
```

[Разбор связанной реализации](symbols-0767.md#sym-766276)

Комментарий исходника

```
Creates a new executor cache for this buffer. The executor cache will
be sized to accommodate all the entries set in the given \p bits.
```

<a id="sym-766256"></a>

## VdfExecutorBufferData::SwapExecutorCache

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorBufferData.h, строка 71 · prototype

```
VdfVector * VdfExecutorBufferData::SwapExecutorCache(VdfExecutorBufferData * rhs)
```

[Разбор связанной реализации](symbols-0767.md#sym-766277)

Комментарий исходника

```
Swaps the executor cache at this buffer, with that of another buffer.
```

<a id="sym-766257"></a>

## VdfExecutorBufferData::GetExecutorCache

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorBufferData.h, строка 75 · prototype

```
VdfVector * VdfExecutorBufferData::GetExecutorCache() const
```

[Разбор связанной реализации](symbols-0767.md#sym-766278)

Комментарий исходника

```
Returns the executor cache stored at this buffer data instance.
```

<a id="sym-766258"></a>

## VdfExecutorBufferData::GetExecutorCacheMask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorBufferData.h, строка 79 · prototype

```
const VdfMask & VdfExecutorBufferData::GetExecutorCacheMask() const
```

[Разбор связанной реализации](symbols-0767.md#sym-766279)

Комментарий исходника

```
Get the available mask.
```

<a id="sym-766259"></a>

## VdfExecutorBufferData::SetExecutorCacheMask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorBufferData.h, строка 83 · prototype

```
void VdfExecutorBufferData::SetExecutorCacheMask(const VdfMask & mask)
```

[Разбор связанной реализации](symbols-0767.md#sym-766282)

Комментарий исходника

```
Sets the available mask.
```

<a id="sym-766260"></a>

## VdfExecutorBufferData::ResetExecutorCache

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorBufferData.h, строка 88 · prototype

```
void VdfExecutorBufferData::ResetExecutorCache(const VdfMask & mask)
```

[Разбор связанной реализации](symbols-0767.md#sym-766280)

Комментарий исходника

```
Reset the executor cache without releasing any memory and set the
executor cache mask to \p mask.
```

<a id="sym-766261"></a>

## VdfExecutorBufferData::ResetExecutorCache

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorBufferData.h, строка 92 · prototype

```
void VdfExecutorBufferData::ResetExecutorCache()
```

[Разбор связанной реализации](symbols-0767.md#sym-766281)

Комментарий исходника

```
Reset the executor cache without releasing any memory.
```

<a id="sym-766262"></a>

## VdfExecutorBufferData::RetainExecutorCache

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorBufferData.h, строка 98 · prototype

```
VDF_API void VdfExecutorBufferData::RetainExecutorCache(const VdfOutputSpec & spec,VdfSMBLData * smblData)
```

Реализация для этой записи пока не установлена.

<a id="sym-766263"></a>

## VdfExecutorBufferData::ReleaseExecutorCache

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorBufferData.h, строка 105 · prototype

```
VDF_API VdfMask VdfExecutorBufferData::ReleaseExecutorCache(VdfSMBLData * smblData)
```

Реализация для этой записи пока не установлена.

<a id="sym-766264"></a>

## VdfExecutorBufferData::HasOwnership

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorBufferData.h, строка 110 · prototype

```
bool VdfExecutorBufferData::HasOwnership() const
```

[Разбор связанной реализации](symbols-0767.md#sym-766283)

Комментарий исходника

```
Returns \c true if the buffer owns the executor cache. The owner of the
cache is responsible for its lifetime management.
```

<a id="sym-766265"></a>

## VdfExecutorBufferData::YieldOwnership

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorBufferData.h, строка 115 · prototype

```
void VdfExecutorBufferData::YieldOwnership()
```

[Разбор связанной реализации](symbols-0767.md#sym-766284)

Комментарий исходника

```
Yields ownership of the internal vector, i.e. the vector will no
longer be deallocated when this object goes out of scope.
```

<a id="sym-766266"></a>

## VdfExecutorBufferData::YieldOwnership

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorBufferData.h, строка 120 · prototype

```
void VdfExecutorBufferData::YieldOwnership(VdfVector * v)
```

[Разбор связанной реализации](symbols-0767.md#sym-766285)

Комментарий исходника

```
Yields ownership of the given \p vector. Note, this method deallocates
any vector previously owned by this instance.
```

<a id="sym-766267"></a>

## VdfExecutorBufferData::TakeOwnership

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorBufferData.h, строка 127 · prototype

```
void VdfExecutorBufferData::TakeOwnership(VdfVector * v)
```

[Разбор связанной реализации](symbols-0767.md#sym-766286)

Комментарий исходника

```
Assumes ownership of the given vector. Note, this will cause the
given vector to be deallocated when this instance goes out of scope.
The client must ensure that only a single buffer instance maintains
ownership over any vector.
```

<a id="sym-766268"></a>

## VdfExecutorBufferData::_CastToPointer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorBufferData.h, строка 141 · function

```
VdfVector * VdfExecutorBufferData::_CastToPointer(uintptr_t v)
```

AST · строки 141–143

```
142 Возвращает reinterpret_cast<VdfVector *>(reinterpret_cast<void *>(v))
```

<a id="sym-766269"></a>

## VdfExecutorBufferData::_CastToInteger

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorBufferData.h, строка 146 · function

```
uintptr_t VdfExecutorBufferData::_CastToInteger(VdfVector * v)
```

AST · строки 146–148

```
147 Возвращает reinterpret_cast<uintptr_t>(reinterpret_cast<void *>(v))
```

<a id="sym-766270"></a>

## VdfExecutorBufferData::_GetCache

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorBufferData.h, строка 151 · function

```
VdfVector * VdfExecutorBufferData::_GetCache(VdfVector * cacheAndFlags)
```

AST · строки 151–153

```
152 Возвращает _CastToPointer(_CastToInteger(cacheAndFlags) & ~_FlagsMask)
```

<a id="sym-766271"></a>

## VdfExecutorBufferData::_GetFlags

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorBufferData.h, строка 156 · function

```
uintptr_t VdfExecutorBufferData::_GetFlags(VdfVector * cacheAndFlags)
```

AST · строки 156–158

```
157 Возвращает _CastToInteger(cacheAndFlags) & _FlagsMask
```

<a id="sym-766272"></a>

## VdfExecutorBufferData::_SetFlags

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorBufferData.h, строка 161 · function

```
VdfVector * VdfExecutorBufferData::_SetFlags(VdfVector * cacheAndFlags,uintptr_t flags)
```

AST · строки 161–164

```
163 Возвращает _CastToPointer(_CastToInteger(cacheAndFlags) | flags)
```

<a id="sym-766273"></a>

## VdfExecutorBufferData::_UnsetFlags

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorBufferData.h, строка 167 · function

```
VdfVector * VdfExecutorBufferData::_UnsetFlags(VdfVector * cacheAndFlags,uintptr_t flags)
```

AST · строки 167–170

```
169 Возвращает _CastToPointer(_CastToInteger(cacheAndFlags) & ~flags)
```

<a id="sym-766274"></a>

## VdfExecutorBufferData::_Free

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorBufferData.h, строка 174 · prototype

```
VDF_API void VdfExecutorBufferData::_Free()
```

Реализация для этой записи пока не установлена.

<a id="sym-766275"></a>

## VdfExecutorBufferData::CreateExecutorCache

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorBufferData.h, строка 194 · function

```
VdfVector * VdfExecutorBufferData::CreateExecutorCache(const VdfOutputSpec & spec)
```

AST · строки 194–217

```
196 Объявляет — VdfVector *cacheAndFlags = _cacheAndFlags.load(std::memory_order_acquire);
200 Если (_GetCache(cacheAndFlags) && _GetFlags(cacheAndFlags) & _IsOwnedFlag)
201   Вызывает _cacheAndFlags.store( _SetFlags(cacheAndFlags, _IsOccupiedFlag), std::memory_order_release)
204   Возвращает _GetCache(cacheAndFlags)
210 Объявляет — VdfVector *newCache = spec.AllocateCache();
211 Вызывает _cacheAndFlags.store( _SetFlags(newCache, _IsOwnedFlag | _IsOccupiedFlag), std::memory_order_release)
216 Возвращает newCache
```

<a id="sym-766276"></a>

## VdfExecutorBufferData::CreateExecutorCache

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorBufferData.h, строка 220 · function

```
VdfVector * VdfExecutorBufferData::CreateExecutorCache(const VdfOutputSpec & spec,const VdfMask::Bits & bits)
```

AST · строки 220–227

```
224 Объявляет — VdfVector *v = CreateExecutorCache(spec);
225 Вызывает spec.ResizeCache(v, bits)
226 Возвращает v
```

<a id="sym-766277"></a>

## VdfExecutorBufferData::SwapExecutorCache

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorBufferData.h, строка 230 · function

```
VdfVector * VdfExecutorBufferData::SwapExecutorCache(VdfExecutorBufferData * rhs)
```

AST · строки 230–240

```
232 Объявляет — VdfVector *cacheAndFlags = _cacheAndFlags.load(std::memory_order_acquire);
233 Объявляет — VdfVector *rhsCacheAndFlags = rhs->_cacheAndFlags.load(std::memory_order_acquire);
236 Вызывает _cacheAndFlags.store(rhsCacheAndFlags, std::memory_order_release)
237 Вызывает rhs->_cacheAndFlags.store(cacheAndFlags, std::memory_order_release)
239 Возвращает _GetCache(rhsCacheAndFlags)
```

<a id="sym-766278"></a>

## VdfExecutorBufferData::GetExecutorCache

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorBufferData.h, строка 243 · function

```
VdfVector * VdfExecutorBufferData::GetExecutorCache() const
```

AST · строки 243–249

```
245 Объявляет — VdfVector *cacheAndFlags = _cacheAndFlags.load(std::memory_order_acquire);
246 Возвращает (_GetFlags(cacheAndFlags) & _IsOccupiedFlag) ? _GetCache(cacheAndFlags) : nullptr
```

<a id="sym-766279"></a>

## VdfExecutorBufferData::GetExecutorCacheMask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorBufferData.h, строка 252 · function

```
const VdfMask & VdfExecutorBufferData::GetExecutorCacheMask() const
```

AST · строки 252–255

```
254 Возвращает _mask
```

<a id="sym-766280"></a>

## VdfExecutorBufferData::ResetExecutorCache

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorBufferData.h, строка 258 · function

```
void VdfExecutorBufferData::ResetExecutorCache(const VdfMask & mask)
```

AST · строки 258–273

```
262 Объявляет — VdfVector *cacheAndFlags = _cacheAndFlags.load(std::memory_order_acquire);
263 Если (_GetFlags(cacheAndFlags) & _IsOccupiedFlag)
264   Вызывает _cacheAndFlags.store( _UnsetFlags(cacheAndFlags, _IsOccupiedFlag), std::memory_order_release)
270 Если (_mask != mask)
271   Записывает в _mask значение mask
```

<a id="sym-766281"></a>

## VdfExecutorBufferData::ResetExecutorCache

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorBufferData.h, строка 276 · function

```
void VdfExecutorBufferData::ResetExecutorCache()
```

AST · строки 276–279

```
278 Вызывает ResetExecutorCache(VdfMask())
```

<a id="sym-766282"></a>

## VdfExecutorBufferData::SetExecutorCacheMask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorBufferData.h, строка 282 · function

```
void VdfExecutorBufferData::SetExecutorCacheMask(const VdfMask & mask)
```

Выполняет присваивание _mask из mask. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 282–285

```
284 Записывает в _mask значение mask
```

<a id="sym-766283"></a>

## VdfExecutorBufferData::HasOwnership

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorBufferData.h, строка 288 · function

```
bool VdfExecutorBufferData::HasOwnership() const
```

AST · строки 288–292

```
290 Объявляет — VdfVector *cacheAndFlags = _cacheAndFlags.load(std::memory_order_relaxed);
291 Возвращает (_GetFlags(cacheAndFlags) & _IsOwnedFlag) != 0
```

<a id="sym-766284"></a>

## VdfExecutorBufferData::YieldOwnership

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorBufferData.h, строка 295 · function

```
void VdfExecutorBufferData::YieldOwnership()
```

AST · строки 295–300

```
297 Объявляет — VdfVector *cacheAndFlags = _cacheAndFlags.load(std::memory_order_acquire);
298 Вызывает _cacheAndFlags.store( _UnsetFlags(cacheAndFlags, _IsOwnedFlag), std::memory_order_release)
```

<a id="sym-766285"></a>

## VdfExecutorBufferData::YieldOwnership

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorBufferData.h, строка 303 · function

```
void VdfExecutorBufferData::YieldOwnership(VdfVector * v)
```

AST · строки 303–312

```
307 Вызывает TF_DEV_AXIOM(v != GetExecutorCache() || !HasOwnership())
309 Вызывает _Free()
310 Вызывает _cacheAndFlags.store( _SetFlags(v, _IsOccupiedFlag), std::memory_order_release)
```

<a id="sym-766286"></a>

## VdfExecutorBufferData::TakeOwnership

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorBufferData.h, строка 315 · function

```
void VdfExecutorBufferData::TakeOwnership(VdfVector * v)
```

AST · строки 315–325

```
319 Вызывает TF_DEV_AXIOM(v != GetExecutorCache() || !HasOwnership())
321 Вызывает _Free()
322 Вызывает _cacheAndFlags.store( _SetFlags(v, _IsOccupiedFlag | _IsOwnedFlag), std::memory_order_release)
```

<a id="sym-766287"></a>

## VdfExecutorDataManager::GetInputValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorDataManager.h, строка 74 · prototype

```
const VdfVector * VdfExecutorDataManager::GetInputValue(const VdfConnection & connection,const VdfMask & mask) const
```

[Разбор связанной реализации](symbols-0767.md#sym-766305)

Комментарий исходника

```
Returns the input value flowing across the given \p connection with the
given \p mask.  If the the cache is not valid, or if the cache does not
contain all the elements in \p mask, returns NULL.  If no output data
exists for \p output, it will not be created.
```

<a id="sym-766288"></a>

## VdfExecutorDataManager::GetOutputValueForReading

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorDataManager.h, строка 83 · prototype

```
VdfVector * VdfExecutorDataManager::GetOutputValueForReading(const DataHandle handle,const VdfMask & mask) const
```

[Разбор связанной реализации](symbols-0767.md#sym-766306)

Комментарий исходника

```
Returns the cached value for a given \p output and \p mask.  If the the
cache is not valid, or if the cache does not contain all the elements in
\p mask, returns NULL.  If no output data exists for \p output, it will
not be created.
```

<a id="sym-766289"></a>

## VdfExecutorDataManager::GetOrCreateOutputValueForWriting

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorDataManager.h, строка 89 · prototype

```
VdfVector * VdfExecutorDataManager::GetOrCreateOutputValueForWriting(const VdfOutput & output,const DataHandle handle) const
```

[Разбор связанной реализации](symbols-0767.md#sym-766307)

Комментарий исходника

```
Returns a new or existing output value for writing data into.
```

<a id="sym-766290"></a>

## VdfExecutorDataManager::SetOutputValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorDataManager.h, строка 99 · prototype

```
void VdfExecutorDataManager::SetOutputValue(const VdfOutput & output,const VdfVector & value,const VdfMask & mask)
```

[Разбор связанной реализации](symbols-0767.md#sym-766308)

Комментарий исходника

```
Sets the cached value for a given \p output, creating the output cache
if necessary.

If the output already contains data, it will be merged with the new
data as indicated by \p value and \p mask.
```

<a id="sym-766291"></a>

## VdfExecutorDataManager::TakeOutputValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorDataManager.h, строка 108 · prototype

```
bool VdfExecutorDataManager::TakeOutputValue(const VdfOutput & output,VdfVector * value,const VdfMask & mask)
```

[Разбор связанной реализации](symbols-0767.md#sym-766309)

Комментарий исходника

```
Transfers ownership of \p value to the given \p output, returning
\c true if the transfer of ownership succeeds. If successful, the
data manager assumes responsibility for the lifetime of \p value.
```

<a id="sym-766292"></a>

## VdfExecutorDataManager::SetReferenceOutputValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorDataManager.h, строка 116 · prototype

```
void VdfExecutorDataManager::SetReferenceOutputValue(const VdfVector * sourceValue,const VdfId destOutputId) const
```

[Разбор связанной реализации](symbols-0767.md#sym-766310)

Комментарий исходника

```
Called to set destOutput's buffer output to be a reference to the
\p sourceValue.
```

<a id="sym-766293"></a>

## VdfExecutorDataManager::CreateOutputCache

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorDataManager.h, строка 122 · prototype

```
VdfVector * VdfExecutorDataManager::CreateOutputCache(const VdfOutput & output,VdfExecutorBufferData * bufferData) const
```

[Разбор связанной реализации](symbols-0767.md#sym-766311)

Комментарий исходника

```
Creates a new cache for an output, given the output data object.
```

<a id="sym-766294"></a>

## VdfExecutorDataManager::DuplicateOutputData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorDataManager.h, строка 129 · prototype

```
void VdfExecutorDataManager::DuplicateOutputData(const VdfOutput & sourceOutput,const VdfOutput & destOutput)
```

[Разбор связанной реализации](symbols-0767.md#sym-766312)

Комментарий исходника

```
Duplicates the output data associated with \p sourceOutput and copies
it to \p destOutput.
```

<a id="sym-766295"></a>

## VdfExecutorDataManager::SetComputedOutputMask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorDataManager.h, строка 136 · function

```
void VdfExecutorDataManager::SetComputedOutputMask(VdfExecutorBufferData * bufferData,const VdfMask & mask)
```

Передаёт управление bufferData->SetExecutorCacheMask с аргументами mask. Сам вызов записан как отдельная инструкция.

AST · строки 136–140

```
139 Вызывает bufferData->SetExecutorCacheMask(mask)
```

<a id="sym-766296"></a>

## VdfExecutorDataManager::IsOutputInvalid

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorDataManager.h, строка 151 · prototype

```
bool VdfExecutorDataManager::IsOutputInvalid(const VdfId outputId,const VdfMask & invalidationMask) const
```

[Разбор связанной реализации](symbols-0767.md#sym-766313)

Комментарий исходника

```
Returns \c true if the output is already invalid for the given
\p invalidationMask.
```

<a id="sym-766297"></a>

## VdfExecutorDataManager::InvalidateOutput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorDataManager.h, строка 160 · prototype

```
bool VdfExecutorDataManager::InvalidateOutput(const VdfOutput & output,const VdfMask & invalidationMask)
```

[Разбор связанной реализации](symbols-0767.md#sym-766314)

Комментарий исходника

```
Marks \p output as invalid.

Returns \c true if there was anything to invalidate and false if the
\p output was already invalid.
```

<a id="sym-766298"></a>

## VdfExecutorDataManager::Touch

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorDataManager.h, строка 166 · prototype

```
void VdfExecutorDataManager::Touch(const VdfOutput & output) const
```

[Разбор связанной реализации](symbols-0767.md#sym-766315)

Комментарий исходника

```
Marks the data at the given \p output as having been touched by
evaluation.
```

<a id="sym-766299"></a>

## VdfExecutorDataManager::UpdateInvalidationTimestamp

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorDataManager.h, строка 170 · function

```
void VdfExecutorDataManager::UpdateInvalidationTimestamp(VdfInvalidationTimestamp timestamp)
```

Выполняет присваивание _invalidationTimestamp из timestamp. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 170–172

```
171 Записывает в _invalidationTimestamp значение timestamp
```

<a id="sym-766300"></a>

## VdfExecutorDataManager::GetInvalidationTimestamp

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorDataManager.h, строка 176 · function

```
VdfInvalidationTimestamp VdfExecutorDataManager::GetInvalidationTimestamp() const
```

AST · строки 176–178

```
177 Возвращает _invalidationTimestamp
```

<a id="sym-766301"></a>

## VdfExecutorDataManager::HasInvalidationTimestampMismatch

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorDataManager.h, строка 183 · prototype

```
bool VdfExecutorDataManager::HasInvalidationTimestampMismatch(const DataHandle sourceHandle,const DataHandle destHandle) const
```

[Разбор связанной реализации](symbols-0767.md#sym-766317)

Комментарий исходника

```
Returns \c true, if the invalidation timestamps between \p sourceData
and \p destData do not match, i.e. the source output should be
mung buffer locked.
```

<a id="sym-766302"></a>

## VdfExecutorDataManager::PassBuffer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorDataManager.h, строка 199 · prototype

```
VdfVector * VdfExecutorDataManager::PassBuffer(const VdfOutput & fromOutput,VdfExecutorBufferData * fromBuffer,const VdfOutput & toOutput,VdfExecutorBufferData * toBuffer,const VdfMask & keepMask)
```

[Разбор связанной реализации](symbols-0767.md#sym-766316)

Комментарий исходника

```
This method is called to pass a buffer from \p fromOutput to \p
toOutput.  The \p keepMask is the mask of elements that \p fromOutput
should keep after the pass.

Returns the cache data that ends up in \p toOutput.
```

<a id="sym-766303"></a>

## VdfExecutorDataManager::VdfExecutorDataManager

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorDataManager.h, строка 215 · function

```
VdfExecutorDataManager::VdfExecutorDataManager()
```

AST · строки 215–218

```
215 Инициализирует — : _invalidationTimestamp( VdfExecutorInvalidationData::InitialInvalidationTimestamp + 1)
218 Пустое тело функции.
```

<a id="sym-766304"></a>

## VdfExecutorDataManager::~VdfExecutorDataManager

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorDataManager.h, строка 222 · prototype

```
VdfExecutorDataManager::~VdfExecutorDataManager()
```

Явное объявление · строки 222–222

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-766305"></a>

## VdfExecutorDataManager::GetInputValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorDataManager.h, строка 237 · function

```
const VdfVector * VdfExecutorDataManager::GetInputValue(const VdfConnection & connection,const VdfMask & mask) const
```

AST · строки 237–254

```
247 Объявляет — const VdfInput &input = connection.GetTargetInput();
248 Объявляет — const VdfOutput *ao = input.GetAssociatedOutput();
249 Объявляет — const VdfOutput &readOutput = ao && input.GetNumConnections() == 1 ? *ao : connection.GetSourceOutput();
252 Возвращает GetOutputValueForReading( Base::_GetDataHandle(readOutput.GetId()), mask)
```

<a id="sym-766306"></a>

## VdfExecutorDataManager::GetOutputValueForReading

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorDataManager.h, строка 258 · function

```
VdfVector * VdfExecutorDataManager::GetOutputValueForReading(const DataHandle handle,const VdfMask & mask) const
```

AST · строки 258–285

```
273 Объявляет — const bool hasValue = Base::_IsValidDataHandle(handle) && Base::_GetBufferData(handle)->GetExecutorCache() && (mask.IsAllZeros() || (Base::_GetBufferData(handle) ->GetExecutorCacheMask().IsAnySet() && Base::_GetBufferData(handle) ->GetExecutorCacheMask().Contains(mask)));
282 Возвращает hasValue ? Base::_GetBufferData(handle)->GetExecutorCache() : NULL
```

<a id="sym-766307"></a>

## VdfExecutorDataManager::GetOrCreateOutputValueForWriting

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorDataManager.h, строка 289 · function

```
VdfVector * VdfExecutorDataManager::GetOrCreateOutputValueForWriting(const VdfOutput & output,const DataHandle handle) const
```

AST · строки 289–306

```
294 Если (!Base::_IsValidDataHandle(handle))
295   Возвращает nullptr
299 Объявляет — VdfExecutorBufferData *bufferData = Base::_GetBufferData(handle);
300 Если (VdfVector *value = bufferData->GetExecutorCache())
301   Возвращает value
305 Возвращает CreateOutputCache(output, bufferData)
```

<a id="sym-766308"></a>

## VdfExecutorDataManager::SetOutputValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorDataManager.h, строка 310 · function

```
void VdfExecutorDataManager::SetOutputValue(const VdfOutput & output,const VdfVector & value,const VdfMask & mask)
```

AST · строки 310–350

```
316 Вызывает Base::_Resize(output.GetNode().GetNetwork())
319 Объявляет — const DataHandle handle = Base::_GetOrCreateDataHandle(output.GetId());
320 Объявляет — VdfExecutorBufferData *bufferData = Base::_GetBufferData(handle);
323 Объявляет — VdfVector *outputValue = bufferData->GetExecutorCache();
324 Если (!outputValue)
326   Записывает в outputValue значение CreateOutputCache(output, bufferData)
331 Вызывает Base::_Touch(handle)
334 Объявляет — const VdfMask &cacheMask = bufferData->GetExecutorCacheMask();
335 Объявляет — const bool mergeData = !outputValue->IsEmpty() && !cacheMask.IsEmpty() && cacheMask != mask;
342 Если (mergeData)
343   Вызывает outputValue->Merge(value, mask)
344 Иначе
345   Вызывает outputValue->Copy(value, mask)
349 Вызывает SetComputedOutputMask(bufferData, mergeData ? cacheMask | mask : mask)
```

<a id="sym-766309"></a>

## VdfExecutorDataManager::TakeOutputValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorDataManager.h, строка 354 · function

```
bool VdfExecutorDataManager::TakeOutputValue(const VdfOutput & output,VdfVector * value,const VdfMask & mask)
```

AST · строки 354–381

```
360 Вызывает Base::_Resize(output.GetNode().GetNetwork())
363 Объявляет — const DataHandle handle = Base::_GetOrCreateDataHandle(output.GetId());
364 Объявляет — VdfExecutorBufferData *bufferData = Base::_GetBufferData(handle);
367 Если (bufferData->GetExecutorCache())
368   Возвращает false
372 Вызывает bufferData->TakeOwnership(value)
373 Вызывает bufferData->SetExecutorCacheMask(mask)
377 Вызывает Base::_Touch(handle)
380 Возвращает true
```

<a id="sym-766310"></a>

## VdfExecutorDataManager::SetReferenceOutputValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorDataManager.h, строка 385 · function

```
void VdfExecutorDataManager::SetReferenceOutputValue(const VdfVector * sourceValue,const VdfId destOutputId) const
```

AST · строки 385–396

```
389 Объявляет — const DataHandle handle = Base::_GetDataHandle(destOutputId);
390 Вызывает TF_DEV_AXIOM(Base::_IsValidDataHandle(handle))
392 Объявляет — VdfExecutorBufferData *bufferData = Base::_GetBufferData(handle);
395 Вызывает bufferData->YieldOwnership(const_cast<VdfVector *>(sourceValue))
```

<a id="sym-766311"></a>

## VdfExecutorDataManager::CreateOutputCache

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorDataManager.h, строка 400 · function

```
VdfVector * VdfExecutorDataManager::CreateOutputCache(const VdfOutput & output,VdfExecutorBufferData * bufferData) const
```

AST · строки 400–411

```
407 Вызывает TF_DEV_AXIOM(!bufferData->GetExecutorCache())
410 Возвращает bufferData->CreateExecutorCache(output.GetSpec())
```

<a id="sym-766312"></a>

## VdfExecutorDataManager::DuplicateOutputData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorDataManager.h, строка 415 · function

```
void VdfExecutorDataManager::DuplicateOutputData(const VdfOutput & sourceOutput,const VdfOutput & destOutput)
```

AST · строки 415–456

```
421 Объявляет — const DataHandle sourceHandle = Base::_GetDataHandle(sourceOutput.GetId());
422 Если (!Base::_IsValidDataHandle(sourceHandle))
423   Завершает вызов без значения
428 Вызывает Base::_Resize(destOutput.GetNode().GetNetwork())
431 Объявляет — const DataHandle destHandle = Base::_GetOrCreateDataHandle(destOutput.GetId());
435 Вызывает Base::_GetBufferData(sourceHandle)->Clone(Base::_GetBufferData(destHandle))
438 Вызывает Base::_GetInvalidationData(sourceHandle)->Clone( Base::_GetInvalidationData(destHandle))
442 Вызывает Base::_SetInvalidationTimestamp( destHandle, Base::_GetInvalidationTimestamp(sourceHandle))
446 Вызывает Base::_Untouch(destHandle)
447 Если (Base::_Untouch(sourceHandle))
448   Вызывает Base::_Touch(sourceHandle)
449   Вызывает Base::_Touch(destHandle)
453 Если (VdfSMBLData *smblData = Base::_GetSMBLData(destHandle))
454   Вызывает smblData->Clear()
```

<a id="sym-766313"></a>

## VdfExecutorDataManager::IsOutputInvalid

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorDataManager.h, строка 460 · function

```
bool VdfExecutorDataManager::IsOutputInvalid(const VdfId outputId,const VdfMask & invalidationMask) const
```

AST · строки 460–479

```
466 Объявляет — const DataHandle handle = Base::_GetDataHandle(outputId);
467 Если (!Base::_IsValidDataHandle(handle))
468   Возвращает true
474 Объявляет — const bool wasTouched = Base::_IsTouched(handle);
475 Возвращает !wasTouched && Base::_GetInvalidationData(handle)->IsInvalid( invalidationMask, wasTouched)
```

<a id="sym-766314"></a>

## VdfExecutorDataManager::InvalidateOutput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorDataManager.h, строка 483 · function

```
bool VdfExecutorDataManager::InvalidateOutput(const VdfOutput & output,const VdfMask & invalidationMask)
```

AST · строки 483–547

```
488 Объявляет — const DataHandle handle = Base::_GetDataHandle(output.GetId());
491 Если (!Base::_IsValidDataHandle(handle))
492   Возвращает false
498 Объявляет — const bool didInvalidate = Base::_GetInvalidationData(handle)->Invalidate( invalidationMask, Base::_Untouch(handle));
503 Если (didInvalidate)
507   Вызывает Base::_SetInvalidationTimestamp(handle, GetInvalidationTimestamp())
510   Объявляет — VdfExecutorBufferData *bufferData = Base::_GetBufferData(handle);
513   Если (Vdf_IsPoolOutput(output))
522     Объявляет — VdfMask newCacheMask = Base::_GetOrCreateSMBLData(handle)->InvalidateCacheMask( bufferData->GetExecutorCacheMask(), invalidationMask);
529     Если (newCacheMask.IsAllZeros())
530       Вызывает bufferData->ResetExecutorCache()
531     Иначе
532       Вызывает bufferData->SetExecutorCacheMask(newCacheMask)
537   Иначе
538     Вызывает bufferData->ResetExecutorCache()
542   Возвращает true
546 Возвращает false
```

<a id="sym-766315"></a>

## VdfExecutorDataManager::Touch

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorDataManager.h, строка 551 · function

```
void VdfExecutorDataManager::Touch(const VdfOutput & output) const
```

AST · строки 551–554

```
553 Вызывает Base::_Touch(Base::_GetOrCreateDataHandle(output.GetId()))
```

<a id="sym-766316"></a>

## VdfExecutorDataManager::PassBuffer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorDataManager.h, строка 558 · function

```
VdfVector * VdfExecutorDataManager::PassBuffer(const VdfOutput & fromOutput,VdfExecutorBufferData * fromBuffer,const VdfOutput & toOutput,VdfExecutorBufferData * toBuffer,const VdfMask & keepMask)
```

AST · строки 558–605

```
569 Если (!fromBuffer->GetExecutorCache())
570   Возвращает nullptr
574 Объявляет — VdfVector *result = toBuffer->SwapExecutorCache(fromBuffer);
576 Если (keepMask.IsEmpty())
580   Вызывает fromBuffer->ResetExecutorCache()
582 Иначе
583   Объявляет — TfAutoMallocTag2 tag( "Vdf", "VdfExecutorDataManager<DerivedClass>::PassBuffer (keep)");
588   Объявляет — VdfVector *keptValue = CreateOutputCache(fromOutput, fromBuffer);
594   Если (keepMask.IsAnySet())
595     Вызывает keptValue->Copy(*result, keepMask)
599   Вызывает fromBuffer->SetExecutorCacheMask(keepMask)
604 Возвращает result
```

<a id="sym-766317"></a>

## VdfExecutorDataManager::HasInvalidationTimestampMismatch

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorDataManager.h, строка 609 · function

```
bool VdfExecutorDataManager::HasInvalidationTimestampMismatch(const DataHandle sourceHandle,const DataHandle destHandle) const
```

AST · строки 609–632

```
625 Возвращает Base::_IsValidDataHandle(sourceHandle) && Base::_IsValidDataHandle(destHandle) && Base::_GetInvalidationTimestamp(destHandle) == _invalidationTimestamp && Base::_GetInvalidationTimestamp(sourceHandle) != _invalidationTimestamp
```

<a id="sym-766318"></a>

## Vdf_ExecutorDataManagerInterface::Vdf_ExecutorDataManagerInterface

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorDataManagerInterface.h, строка 39 · prototype

```
Vdf_ExecutorDataManagerInterface::Vdf_ExecutorDataManagerInterface()
```

Явное объявление · строки 39–39

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-766319"></a>

## Vdf_ExecutorDataManagerInterface::~Vdf_ExecutorDataManagerInterface

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorDataManagerInterface.h, строка 43 · prototype

```
Vdf_ExecutorDataManagerInterface::~Vdf_ExecutorDataManagerInterface()
```

Явное объявление · строки 43–43

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-766320"></a>

## Vdf_ExecutorDataManagerInterface::_Resize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorDataManagerInterface.h, строка 48 · function

```
void Vdf_ExecutorDataManagerInterface::_Resize(const VdfNetwork & network)
```

AST · строки 48–50

```
49 Вызывает _Self()->Resize(network)
```

<a id="sym-766321"></a>

## Vdf_ExecutorDataManagerInterface::_IsValidDataHandle

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorDataManagerInterface.h, строка 58 · function

```
bool Vdf_ExecutorDataManagerInterface::_IsValidDataHandle(const DataHandle handle) const
```

AST · строки 58–60

```
59 Возвращает _Self()->IsValidDataHandle(handle)
```

<a id="sym-766322"></a>

## Vdf_ExecutorDataManagerInterface::_GetOrCreateDataHandle

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorDataManagerInterface.h, строка 67 · function

```
DataHandle Vdf_ExecutorDataManagerInterface::_GetOrCreateDataHandle(const VdfId outputId) const
```

AST · строки 67–69

```
68 Возвращает _Self()->GetOrCreateDataHandle(outputId)
```

<a id="sym-766323"></a>

## Vdf_ExecutorDataManagerInterface::_GetDataHandle

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorDataManagerInterface.h, строка 75 · function

```
DataHandle Vdf_ExecutorDataManagerInterface::_GetDataHandle(const VdfId outputId) const
```

AST · строки 75–77

```
76 Возвращает _Self()->GetDataHandle(outputId)
```

<a id="sym-766324"></a>

## Vdf_ExecutorDataManagerInterface::_GetBufferData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorDataManagerInterface.h, строка 84 · function

```
VdfExecutorBufferData * Vdf_ExecutorDataManagerInterface::_GetBufferData(const DataHandle handle) const
```

AST · строки 84–86

```
85 Возвращает _Self()->GetBufferData(handle)
```

<a id="sym-766325"></a>

## Vdf_ExecutorDataManagerInterface::_GetInvalidationData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorDataManagerInterface.h, строка 94 · function

```
VdfExecutorInvalidationData * Vdf_ExecutorDataManagerInterface::_GetInvalidationData(const DataHandle handle) const
```

AST · строки 94–97

```
96 Возвращает _Self()->GetInvalidationData(handle)
```

<a id="sym-766326"></a>

## Vdf_ExecutorDataManagerInterface::_GetInvalidationTimestamp

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorDataManagerInterface.h, строка 105 · function

```
VdfInvalidationTimestamp Vdf_ExecutorDataManagerInterface::_GetInvalidationTimestamp(const DataHandle handle) const
```

AST · строки 105–108

```
107 Возвращает _Self()->GetInvalidationTimestamp(handle)
```

<a id="sym-766327"></a>

## Vdf_ExecutorDataManagerInterface::_SetInvalidationTimestamp

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorDataManagerInterface.h, строка 115 · function

```
void Vdf_ExecutorDataManagerInterface::_SetInvalidationTimestamp(const DataHandle handle,VdfInvalidationTimestamp ts)
```

AST · строки 115–119

```
118 Вызывает _Self()->SetInvalidationTimestamp(handle, ts)
```

<a id="sym-766328"></a>

## Vdf_ExecutorDataManagerInterface::_GetSMBLData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorDataManagerInterface.h, строка 128 · function

```
VdfSMBLData * Vdf_ExecutorDataManagerInterface::_GetSMBLData(const DataHandle handle) const
```

AST · строки 128–130

```
129 Возвращает _Self()->GetSMBLData(handle)
```

<a id="sym-766329"></a>

## Vdf_ExecutorDataManagerInterface::_GetOrCreateSMBLData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorDataManagerInterface.h, строка 137 · function

```
VdfSMBLData * Vdf_ExecutorDataManagerInterface::_GetOrCreateSMBLData(const DataHandle handle) const
```

AST · строки 137–139

```
138 Возвращает _Self()->GetOrCreateSMBLData(handle)
```

<a id="sym-766330"></a>

## Vdf_ExecutorDataManagerInterface::_IsTouched

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorDataManagerInterface.h, строка 147 · function

```
bool Vdf_ExecutorDataManagerInterface::_IsTouched(const DataHandle handle) const
```

AST · строки 147–149

```
148 Возвращает _Self()->IsTouched(handle)
```

<a id="sym-766331"></a>

## Vdf_ExecutorDataManagerInterface::_Touch

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorDataManagerInterface.h, строка 157 · function

```
void Vdf_ExecutorDataManagerInterface::_Touch(const DataHandle handle) const
```

AST · строки 157–159

```
158 Вызывает _Self()->Touch(handle)
```

<a id="sym-766332"></a>

## Vdf_ExecutorDataManagerInterface::_Untouch

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorDataManagerInterface.h, строка 167 · function

```
bool Vdf_ExecutorDataManagerInterface::_Untouch(const DataHandle handle)
```

AST · строки 167–169

```
168 Возвращает _Self()->Untouch(handle)
```

<a id="sym-766333"></a>

## Vdf_ExecutorDataManagerInterface::_ClearDataForOutput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorDataManagerInterface.h, строка 173 · function

```
void Vdf_ExecutorDataManagerInterface::_ClearDataForOutput(const VdfOutput & output)
```

AST · строки 173–175

```
174 Возвращает _Self()->ClearDataForOutput(output)
```

<a id="sym-766334"></a>

## Vdf_ExecutorDataManagerInterface::_Self

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorDataManagerInterface.h, строка 180 · function

```
const DerivedClass * Vdf_ExecutorDataManagerInterface::_Self() const
```

AST · строки 180–182

```
181 Возвращает static_cast<const DerivedClass *>(this)
```

<a id="sym-766335"></a>

## Vdf_ExecutorDataManagerInterface::_Self

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorDataManagerInterface.h, строка 186 · function

```
DerivedClass * Vdf_ExecutorDataManagerInterface::_Self()
```

AST · строки 186–188

```
187 Возвращает static_cast<DerivedClass *>(this)
```

<a id="sym-766336"></a>

## Vdf_ExecutorDataVector::~Vdf_ExecutorDataVector

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorDataVector.h, строка 54 · prototype

```
VDF_API Vdf_ExecutorDataVector::~Vdf_ExecutorDataVector()
```

Реализация для этой записи пока не установлена.

<a id="sym-766337"></a>

## Vdf_ExecutorDataVector::Resize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorDataVector.h, строка 60 · prototype

```
VDF_API void Vdf_ExecutorDataVector::Resize(const VdfNetwork & network)
```

Реализация для этой записи пока не установлена.

<a id="sym-766338"></a>

## Vdf_ExecutorDataVector::GetOrCreateDataHandle

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorDataVector.h, строка 67 · prototype

```
DataHandle Vdf_ExecutorDataVector::GetOrCreateDataHandle(const VdfId outputId)
```

Комментарий исходника

```
Returns an existing data handle, or creates a new one for the given
\p output.

This method is guaranteed to return a valid data handle.
```

<a id="sym-766339"></a>

## Vdf_ExecutorDataVector::GetDataHandle

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorDataVector.h, строка 73 · prototype

```
DataHandle Vdf_ExecutorDataVector::GetDataHandle(const VdfId outputId) const
```

Комментарий исходника

```
Returns an existing data handle for the given \p output. This method
will return an invalid data handle, if no handle has been created
for the given \p output.
```

<a id="sym-766340"></a>

## Vdf_ExecutorDataVector::GetBufferData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorDataVector.h, строка 80 · function

```
VdfExecutorBufferData * Vdf_ExecutorDataVector::GetBufferData(const DataHandle handle)
```

AST · строки 80–82

```
81 Возвращает &_bufferData[handle]
```

<a id="sym-766341"></a>

## Vdf_ExecutorDataVector::GetInvalidationData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorDataVector.h, строка 90 · function

```
VdfExecutorInvalidationData * Vdf_ExecutorDataVector::GetInvalidationData(const DataHandle handle)
```

AST · строки 90–92

```
91 Возвращает &_invalidationData[handle]
```

<a id="sym-766342"></a>

## Vdf_ExecutorDataVector::GetInvalidationTimestamp

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorDataVector.h, строка 100 · function

```
VdfInvalidationTimestamp Vdf_ExecutorDataVector::GetInvalidationTimestamp(const DataHandle handle) const
```

AST · строки 100–103

```
102 Возвращает _outputData[handle].invalidationTimestamp
```

<a id="sym-766343"></a>

## Vdf_ExecutorDataVector::SetInvalidationTimestamp

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorDataVector.h, строка 110 · function

```
void Vdf_ExecutorDataVector::SetInvalidationTimestamp(const DataHandle & handle,VdfInvalidationTimestamp ts)
```

AST · строки 110–114

```
113 Записывает в _outputData[handle].invalidationTimestamp значение ts
```

<a id="sym-766344"></a>

## Vdf_ExecutorDataVector::GetSMBLData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorDataVector.h, строка 123 · function

```
VdfSMBLData * Vdf_ExecutorDataVector::GetSMBLData(const DataHandle handle) const
```

AST · строки 123–125

```
124 Возвращает _smblData[handle].get()
```

<a id="sym-766345"></a>

## Vdf_ExecutorDataVector::GetOrCreateSMBLData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorDataVector.h, строка 133 · function

```
VdfSMBLData * Vdf_ExecutorDataVector::GetOrCreateSMBLData(const DataHandle handle)
```

AST · строки 133–138

```
134 Если (!_smblData[handle])
135   Вызывает _smblData[handle].reset(new VdfSMBLData())
137 Возвращает _smblData[handle].get()
```

<a id="sym-766346"></a>

## Vdf_ExecutorDataVector::IsTouched

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorDataVector.h, строка 146 · function

```
bool Vdf_ExecutorDataVector::IsTouched(const DataHandle handle)
```

AST · строки 146–148

```
147 Возвращает _outputData[handle].touched
```

<a id="sym-766347"></a>

## Vdf_ExecutorDataVector::Touch

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorDataVector.h, строка 156 · function

```
void Vdf_ExecutorDataVector::Touch(const DataHandle handle)
```

AST · строки 156–158

```
157 Записывает в _outputData[handle].touched значение true
```

<a id="sym-766348"></a>

## Vdf_ExecutorDataVector::Untouch

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorDataVector.h, строка 166 · function

```
bool Vdf_ExecutorDataVector::Untouch(const DataHandle handle)
```

AST · строки 166–170

```
167 Объявляет — const bool wasTouched = _outputData[handle].touched;
168 Записывает в _outputData[handle].touched значение false
169 Возвращает wasTouched
```

<a id="sym-766349"></a>

## Vdf_ExecutorDataVector::GetSize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorDataVector.h, строка 174 · function

```
size_t Vdf_ExecutorDataVector::GetSize() const
```

Возвращает результат _locations.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 174–176

```
175 Возвращает _locations.size()
```

<a id="sym-766350"></a>

## Vdf_ExecutorDataVector::GetNumData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorDataVector.h, строка 180 · function

```
size_t Vdf_ExecutorDataVector::GetNumData() const
```

Возвращает результат _bufferData.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 180–182

```
181 Возвращает _bufferData.size()
```

<a id="sym-766351"></a>

## Vdf_ExecutorDataVector::Reset

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorDataVector.h, строка 188 · prototype

```
void Vdf_ExecutorDataVector::Reset(const DataHandle handle,const VdfId outputId)
```

[Разбор связанной реализации](symbols-0767.md#sym-766359)

Комментарий исходника

```
Resets the output data at the given data \p handle to a newly
constructed state. The output with \p outputId is the new owner
of the output data.
```

<a id="sym-766352"></a>

## Vdf_ExecutorDataVector::Clear

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorDataVector.h, строка 193 · prototype

```
VDF_API void Vdf_ExecutorDataVector::Clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-766353"></a>

## Vdf_ExecutorDataVector::_OutputData::_OutputData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorDataVector.h, строка 199 · function

```
Vdf_ExecutorDataVector::_OutputData::_OutputData(const VdfId oid)
```

AST · строки 199–204

```
199 Инициализирует — : outputId(oid), invalidationTimestamp( VdfExecutorInvalidationData::InitialInvalidationTimestamp), touched(false)
204 Пустое тело функции.
```

<a id="sym-766354"></a>

## Vdf_ExecutorDataVector::_OutputData::Reset

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorDataVector.h, строка 206 · function

```
void Vdf_ExecutorDataVector::_OutputData::Reset(const VdfId oid)
```

AST · строки 206–211

```
207 Записывает в outputId значение oid
208 Записывает в invalidationTimestamp значение VdfExecutorInvalidationData::InitialInvalidationTimestamp
210 Записывает в touched значение false
```

<a id="sym-766355"></a>

## Vdf_ExecutorDataVector::_CreateSegment

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorDataVector.h, строка 224 · prototype

```
VDF_API _LocationsSegment Vdf_ExecutorDataVector::_CreateSegment(size_t segmentIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-766356"></a>

## Vdf_ExecutorDataVector::_CreateData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorDataVector.h, строка 228 · prototype

```
void Vdf_ExecutorDataVector::_CreateData(const VdfId outputId)
```

[Разбор связанной реализации](symbols-0767.md#sym-766360)

Комментарий исходника

```
Pushes a new data entry into the internal vectors for the output with
the given outputId.
```

<a id="sym-766357"></a>

## Vdf_ExecutorDataVector::GetOrCreateDataHandle

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorDataVector.h, строка 254 · function

```
Vdf_ExecutorDataVector::DataHandle Vdf_ExecutorDataVector::GetOrCreateDataHandle(const VdfId outputId)
```

AST · строки 254–296

```
257 Объявляет — const VdfIndex outputIndex = VdfOutput::GetIndexFromId(outputId);
260 Объявляет — const size_t segmentIndex = outputIndex / _SegmentSize;
261 Вызывает TF_DEV_AXIOM(segmentIndex < _locations.size())
264 Объявляет — _LocationsSegment segment = _locations[segmentIndex];
265 Если (!segment)
266   Записывает в segment значение _CreateSegment(segmentIndex)
270 Объявляет — const size_t segmentOffset = outputIndex & (_SegmentSize - 1);
271 Объявляет — uint32_t * const location = &segment[segmentOffset];
278 Объявляет — const size_t numData = GetNumData();
279 Если (*location >= numData || outputIndex != VdfOutput::GetIndexFromId( _outputData[*location].outputId))
282   Записывает в *location значение numData
283   Вызывает _CreateData(outputId)
290 Иначе
290   Если (outputId != _outputData[*location].outputId)
291     Вызывает Reset(*location, outputId)
295 Возвращает *location
```

<a id="sym-766358"></a>

## Vdf_ExecutorDataVector::GetDataHandle

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorDataVector.h, строка 299 · function

```
Vdf_ExecutorDataVector::DataHandle Vdf_ExecutorDataVector::GetDataHandle(const VdfId outputId) const
```

AST · строки 299–323

```
302 Объявляет — const VdfIndex outputIndex = VdfOutput::GetIndexFromId(outputId);
305 Объявляет — const size_t segmentIndex = outputIndex / _SegmentSize;
309 Если (segmentIndex >= _locations.size() || !_locations[segmentIndex])
310   Возвращает InvalidHandle
317 Объявляет — const size_t segmentOffset = outputIndex & (_SegmentSize - 1);
318 Объявляет — const uint32_t location = _locations[segmentIndex][segmentOffset];
319 Возвращает location < GetNumData() && outputId == _outputData[location].outputId ? location : InvalidHandle
```

<a id="sym-766359"></a>

## Vdf_ExecutorDataVector::Reset

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorDataVector.h, строка 326 · function

```
void Vdf_ExecutorDataVector::Reset(const DataHandle handle,const VdfId outputId)
```

AST · строки 326–332

```
328 Вызывает _outputData[handle].Reset(outputId)
329 Вызывает _bufferData[handle].Reset()
330 Вызывает _invalidationData[handle].Reset()
331 Вызывает _smblData[handle].reset()
```

<a id="sym-766360"></a>

## Vdf_ExecutorDataVector::_CreateData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorDataVector.h, строка 335 · function

```
void Vdf_ExecutorDataVector::_CreateData(const VdfId outputId)
```

AST · строки 335–341

```
337 Вызывает _outputData.emplace_back(outputId)
338 Вызывает _bufferData.emplace_back()
339 Вызывает _invalidationData.emplace_back()
340 Вызывает _smblData.emplace_back()
```

<a id="sym-766361"></a>

## VdfExecutorErrorLogger::VdfExecutorErrorLogger

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorErrorLogger.h, строка 40 · prototype

```
VDF_API VdfExecutorErrorLogger::VdfExecutorErrorLogger()
```

Реализация для этой записи пока не установлена.

<a id="sym-766362"></a>

## VdfExecutorErrorLogger::~VdfExecutorErrorLogger

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorErrorLogger.h, строка 45 · prototype

```
VDF_API VdfExecutorErrorLogger::~VdfExecutorErrorLogger()
```

Реализация для этой записи пока не установлена.

<a id="sym-766363"></a>

## VdfExecutorErrorLogger::GetWarnings

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorErrorLogger.h, строка 59 · prototype

```
VDF_API const NodeToStringMap & VdfExecutorErrorLogger::GetWarnings() const
```

Реализация для этой записи пока не установлена.

<a id="sym-766364"></a>

## VdfExecutorErrorLogger::ReportWarnings

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorErrorLogger.h, строка 71 · prototype

```
VDF_API void VdfExecutorErrorLogger::ReportWarnings() const
```

Реализация для этой записи пока не установлена.

<a id="sym-766365"></a>

## VdfExecutorErrorLogger::IssueDefaultWarning

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorErrorLogger.h, строка 76 · prototype

```
VDF_API void VdfExecutorErrorLogger::IssueDefaultWarning(const VdfNode & node,const std::string & warning)
```

Реализация для этой записи пока не установлена.

<a id="sym-766366"></a>

## VdfExecutorErrorLogger::LogWarning

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorErrorLogger.h, строка 90 · prototype

```
VDF_API void VdfExecutorErrorLogger::LogWarning(const VdfNode & node,const std::string & warning) const
```

[Одноимённые определения макроса](macros.md#macro-1533)

<a id="sym-766367"></a>

## VdfExecutorFactory::ManufactureChildExecutor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorFactory.h, строка 42 · function

```
std::unique_ptr<VdfExecutorInterface> VdfExecutorFactory::ManufactureChildExecutor(const VdfExecutorInterface * parentExecutor) const
```

AST · строки 42–46

```
44 Возвращает std::unique_ptr<VdfExecutorInterface>( new ChildExecutorType(parentExecutor))
```

<a id="sym-766368"></a>

## VdfExecutorFactory::ManufactureSpeculationExecutor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorFactory.h, строка 52 · function

```
std::unique_ptr<VdfSpeculationExecutorBase> VdfExecutorFactory::ManufactureSpeculationExecutor(const VdfSpeculationNode * speculationNode,const VdfExecutorInterface * parentExecutor) const
```

AST · строки 52–57

```
55 Возвращает std::unique_ptr<VdfSpeculationExecutorBase>( new SpeculationExecutorType(speculationNode, parentExecutor))
```

<a id="sym-766369"></a>

## VdfExecutorFactoryBase::ManufactureChildExecutor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorFactoryBase.h, строка 35 · prototype

```
std::unique_ptr<VdfExecutorInterface> VdfExecutorFactoryBase::ManufactureChildExecutor(const VdfExecutorInterface * parentExecutor) const
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-766370"></a>

## VdfExecutorFactoryBase::ManufactureSpeculationExecutor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorFactoryBase.h, строка 42 · prototype

```
std::unique_ptr<VdfSpeculationExecutorBase> VdfExecutorFactoryBase::ManufactureSpeculationExecutor(const VdfSpeculationNode * speculationNode,const VdfExecutorInterface * parentExecutor) const
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-766371"></a>

## VdfExecutorFactoryBase::~VdfExecutorFactoryBase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorFactoryBase.h, строка 51 · prototype

```
VdfExecutorFactoryBase::~VdfExecutorFactoryBase()
```

Явное объявление · строки 51–51

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-766372"></a>

## VdfExecutorInterface::VdfExecutorInterface

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorInterface.h, строка 49 · prototype

```
VdfExecutorInterface::VdfExecutorInterface(const VdfExecutorInterface &)
```

Явное объявление · строки 49–49

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-766373"></a>

## VdfExecutorInterface::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorInterface.h, строка 50 · prototype

```
VdfExecutorInterface & VdfExecutorInterface::operator =(const VdfExecutorInterface &)
```

Явное объявление · строки 50–50

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-766374"></a>

## VdfExecutorInterface::~VdfExecutorInterface

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorInterface.h, строка 55 · prototype

```
VDF_API VdfExecutorInterface::~VdfExecutorInterface()
```

Реализация для этой записи пока не установлена.

<a id="sym-766375"></a>

## VdfExecutorInterface::Run

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorInterface.h, строка 63 · prototype

```
VDF_API void VdfExecutorInterface::Run(const VdfSchedule & schedule,VdfExecutorErrorLogger * errorLogger=NULL)
```

Реализация для этой записи пока не установлена.

<a id="sym-766376"></a>

## VdfExecutorInterface::Run

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorInterface.h, строка 74 · prototype

```
VDF_API void VdfExecutorInterface::Run(const VdfSchedule & schedule,const VdfRequest & computeRequest,VdfExecutorErrorLogger * errorLogger=NULL)
```

Реализация для этой записи пока не установлена.

<a id="sym-766377"></a>

## VdfExecutorInterface::GetFactory

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorInterface.h, строка 88 · prototype

```
const VdfExecutorFactoryBase & VdfExecutorInterface::GetFactory() const
```

Явное объявление · строки 88–88

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-766378"></a>

## VdfExecutorInterface::RegisterObserver

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorInterface.h, строка 100 · prototype

```
VDF_API void VdfExecutorInterface::RegisterObserver(const VdfExecutorObserver * observer) const
```

Реализация для этой записи пока не установлена.

<a id="sym-766379"></a>

## VdfExecutorInterface::UnregisterObserver

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorInterface.h, строка 107 · prototype

```
VDF_API void VdfExecutorInterface::UnregisterObserver(const VdfExecutorObserver * observer) const
```

Реализация для этой записи пока не установлена.

<a id="sym-766380"></a>

## VdfExecutorInterface::Resize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorInterface.h, строка 117 · function

```
void VdfExecutorInterface::Resize(const VdfNetwork & network)
```

AST · строки 117–117

```
117 Пустое тело функции.
```

<a id="sym-766381"></a>

## VdfExecutorInterface::SetOutputValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorInterface.h, строка 121 · prototype

```
void VdfExecutorInterface::SetOutputValue(const VdfOutput & output,const VdfVector & value,const VdfMask & mask)
```

Явное объявление · строки 121–121

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-766382"></a>

## VdfExecutorInterface::TakeOutputValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorInterface.h, строка 132 · prototype

```
bool VdfExecutorInterface::TakeOutputValue(const VdfOutput & output,VdfVector * value,const VdfMask & mask)
```

Явное объявление · строки 132–132

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-766383"></a>

## VdfExecutorInterface::GetOutputValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorInterface.h, строка 141 · function

```
const VdfVector * VdfExecutorInterface::GetOutputValue(const VdfOutput & output,const VdfMask & mask) const
```

Возвращает результат _GetOutputValueForReading с аргументами output, mask. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 141–145

```
144 Возвращает _GetOutputValueForReading(output, mask)
```

<a id="sym-766384"></a>

## VdfExecutorInterface::DuplicateOutputData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorInterface.h, строка 150 · prototype

```
void VdfExecutorInterface::DuplicateOutputData(const VdfOutput & sourceOutput,const VdfOutput & destOutput)
```

Явное объявление · строки 150–150

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-766385"></a>

## VdfExecutorInterface::GetParentExecutor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorInterface.h, строка 162 · function

```
const VdfExecutorInterface * VdfExecutorInterface::GetParentExecutor() const
```

AST · строки 162–164

```
163 Возвращает _parentExecutor
```

<a id="sym-766386"></a>

## VdfExecutorInterface::SetParentExecutor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorInterface.h, строка 175 · prototype

```
VDF_API void VdfExecutorInterface::SetParentExecutor(const VdfExecutorInterface * parentExecutor)
```

Реализация для этой записи пока не установлена.

<a id="sym-766387"></a>

## VdfExecutorInterface::InvalidateValues

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorInterface.h, строка 189 · prototype

```
VDF_API void VdfExecutorInterface::InvalidateValues(const VdfMaskedOutputVector & invalidationRequest)
```

Реализация для этой записи пока не установлена.

<a id="sym-766388"></a>

## VdfExecutorInterface::InvalidateTopologicalState

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorInterface.h, строка 203 · prototype

```
VDF_API void VdfExecutorInterface::InvalidateTopologicalState()
```

Реализация для этой записи пока не установлена.

<a id="sym-766389"></a>

## VdfExecutorInterface::ClearData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorInterface.h, строка 208 · prototype

```
VDF_API void VdfExecutorInterface::ClearData()
```

Реализация для этой записи пока не установлена.

<a id="sym-766390"></a>

## VdfExecutorInterface::ClearDataForOutput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorInterface.h, строка 213 · prototype

```
VDF_API void VdfExecutorInterface::ClearDataForOutput(const VdfId outputId,const VdfId nodeId)
```

Реализация для этой записи пока не установлена.

<a id="sym-766391"></a>

## VdfExecutorInterface::IsEmpty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorInterface.h, строка 217 · prototype

```
bool VdfExecutorInterface::IsEmpty() const
```

Явное объявление · строки 217–217

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-766392"></a>

## VdfExecutorInterface::IncrementExecutorInvalidationTimestamp

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorInterface.h, строка 228 · function

```
void VdfExecutorInterface::IncrementExecutorInvalidationTimestamp()
```

AST · строки 228–230

```
229 Операция — ++_executorInvalidationTimestamp
```

<a id="sym-766393"></a>

## VdfExecutorInterface::InheritExecutorInvalidationTimestamp

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorInterface.h, строка 234 · function

```
void VdfExecutorInterface::InheritExecutorInvalidationTimestamp(const VdfExecutorInterface & executor)
```

AST · строки 234–237

```
235 Записывает в _executorInvalidationTimestamp значение executor.GetExecutorInvalidationTimestamp()
```

<a id="sym-766394"></a>

## VdfExecutorInterface::GetExecutorInvalidationTimestamp

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorInterface.h, строка 241 · function

```
VdfInvalidationTimestamp VdfExecutorInterface::GetExecutorInvalidationTimestamp() const
```

AST · строки 241–243

```
242 Возвращает _executorInvalidationTimestamp
```

<a id="sym-766395"></a>

## VdfExecutorInterface::HasInvalidationTimestampMismatch

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorInterface.h, строка 249 · prototype

```
bool VdfExecutorInterface::HasInvalidationTimestampMismatch(const VdfOutput & source,const VdfOutput & dest) const
```

Явное объявление · строки 249–249

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-766396"></a>

## VdfExecutorInterface::SetInterruptionFlag

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorInterface.h, строка 261 · function

```
void VdfExecutorInterface::SetInterruptionFlag(const std::atomic_bool * interruptionFlag)
```

Выполняет присваивание _interruptionFlag из interruptionFlag. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 261–263

```
262 Записывает в _interruptionFlag значение interruptionFlag
```

<a id="sym-766397"></a>

## VdfExecutorInterface::GetInterruptionFlag

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorInterface.h, строка 267 · function

```
const std::atomic_bool * VdfExecutorInterface::GetInterruptionFlag() const
```

AST · строки 267–269

```
268 Возвращает _interruptionFlag
```

<a id="sym-766398"></a>

## VdfExecutorInterface::HasBeenInterrupted

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorInterface.h, строка 275 · function

```
bool VdfExecutorInterface::HasBeenInterrupted() const
```

AST · строки 275–277

```
276 Возвращает _interruptionFlag && _interruptionFlag->load()
```

<a id="sym-766399"></a>

## VdfExecutorInterface::SetExecutionStats

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorInterface.h, строка 290 · function

```
void VdfExecutorInterface::SetExecutionStats(VdfExecutionStats * stats)
```

Выполняет присваивание _stats из stats. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 290–292

```
291 Записывает в _stats значение stats
```

<a id="sym-766400"></a>

## VdfExecutorInterface::GetExecutionStats

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorInterface.h, строка 296 · function

```
VdfExecutionStats * VdfExecutorInterface::GetExecutionStats() const
```

AST · строки 296–298

```
297 Возвращает _stats
```

<a id="sym-766401"></a>

## VdfExecutorInterface::VdfExecutorInterface

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorInterface.h, строка 308 · prototype

```
VDF_API VdfExecutorInterface::VdfExecutorInterface()
```

Реализация для этой записи пока не установлена.

<a id="sym-766402"></a>

## VdfExecutorInterface::VdfExecutorInterface

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorInterface.h, строка 313 · prototype

```
VDF_API VdfExecutorInterface::VdfExecutorInterface(const VdfExecutorInterface * parentExecutor)
```

Реализация для этой записи пока не установлена.

<a id="sym-766403"></a>

## VdfExecutorInterface::_Run

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorInterface.h, строка 317 · prototype

```
void VdfExecutorInterface::_Run(const VdfSchedule & schedule,const VdfRequest & computeRequest,VdfExecutorErrorLogger * errorLogger)
```

Явное объявление · строки 317–317

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-766404"></a>

## VdfExecutorInterface::_GetInputValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorInterface.h, строка 324 · prototype

```
const VdfVector * VdfExecutorInterface::_GetInputValue(const VdfConnection & connection,const VdfMask & mask) const
```

Явное объявление · строки 324–324

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-766405"></a>

## VdfExecutorInterface::_GetOutputValueForReading

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorInterface.h, строка 330 · prototype

```
const VdfVector * VdfExecutorInterface::_GetOutputValueForReading(const VdfOutput & output,const VdfMask & mask) const
```

Явное объявление · строки 330–330

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-766406"></a>

## VdfExecutorInterface::_GetOutputValueForWriting

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorInterface.h, строка 336 · prototype

```
VdfVector * VdfExecutorInterface::_GetOutputValueForWriting(const VdfOutput & output) const
```

Явное объявление · строки 336–336

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-766407"></a>

## VdfExecutorInterface::_IsOutputInvalid

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorInterface.h, строка 342 · prototype

```
bool VdfExecutorInterface::_IsOutputInvalid(const VdfId outputId,const VdfMask & invalidationMask) const
```

Явное объявление · строки 342–342

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-766408"></a>

## VdfExecutorInterface::_InvalidateOutput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorInterface.h, строка 352 · prototype

```
bool VdfExecutorInterface::_InvalidateOutput(const VdfOutput & output,const VdfMask & invalidationMask)
```

Явное объявление · строки 352–352

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-766409"></a>

## VdfExecutorInterface::_PreProcessInvalidation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorInterface.h, строка 361 · function

```
bool VdfExecutorInterface::_PreProcessInvalidation(const VdfMaskedOutputVector & invalidationRequest,VdfMaskedOutputVector * processedRequest)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 361–365

```
364 Возвращает false
```

<a id="sym-766410"></a>

## VdfExecutorInterface::_UpdateInvalidationTimestamp

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorInterface.h, строка 371 · prototype

```
void VdfExecutorInterface::_UpdateInvalidationTimestamp()
```

Явное объявление · строки 371–371

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-766411"></a>

## VdfExecutorInterface::_ClearData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorInterface.h, строка 377 · prototype

```
VDF_API void VdfExecutorInterface::_ClearData()
```

Реализация для этой записи пока не установлена.

<a id="sym-766412"></a>

## VdfExecutorInterface::_ClearDataForOutput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorInterface.h, строка 383 · prototype

```
VDF_API void VdfExecutorInterface::_ClearDataForOutput(const VdfId outputId,const VdfId nodeId)
```

Реализация для этой записи пока не установлена.

<a id="sym-766413"></a>

## VdfExecutorInterface::_SetReferenceOutputValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorInterface.h, строка 388 · prototype

```
void VdfExecutorInterface::_SetReferenceOutputValue(const VdfOutput & destOutput,const VdfOutput & sourceOutput,const VdfMask & sourceMask) const
```

Явное объявление · строки 388–388

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-766414"></a>

## VdfExecutorInterface::_TouchOutput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorInterface.h, строка 397 · prototype

```
void VdfExecutorInterface::_TouchOutput(const VdfOutput & output) const
```

Явное объявление · строки 397–397

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-766415"></a>

## VdfExecutorInvalidationData::VdfExecutorInvalidationData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorInvalidationData.h, строка 41 · prototype

```
VdfExecutorInvalidationData::VdfExecutorInvalidationData(const VdfExecutorInvalidationData &)
```

Явное объявление · строки 41–41

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-766416"></a>

## VdfExecutorInvalidationData::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorInvalidationData.h, строка 42 · prototype

```
VdfExecutorInvalidationData & VdfExecutorInvalidationData::operator =(const VdfExecutorInvalidationData &)
```

Явное объявление · строки 42–42

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-766417"></a>

## VdfExecutorInvalidationData::VdfExecutorInvalidationData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorInvalidationData.h, строка 47 · function

```
VdfExecutorInvalidationData::VdfExecutorInvalidationData()
```

AST · строки 47–47

```
47 Инициализирует — : _maskState(_MaskState::AllOnes)
47 Пустое тело функции.
```

<a id="sym-766418"></a>

## VdfExecutorInvalidationData::~VdfExecutorInvalidationData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorInvalidationData.h, строка 51 · function

```
VdfExecutorInvalidationData::~VdfExecutorInvalidationData()
```

AST · строки 51–51

```
51 Пустое тело функции.
```

<a id="sym-766419"></a>

## VdfExecutorInvalidationData::Reset

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorInvalidationData.h, строка 56 · prototype

```
VDF_API void VdfExecutorInvalidationData::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-766420"></a>

## VdfExecutorInvalidationData::Clone

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorInvalidationData.h, строка 61 · prototype

```
VDF_API void VdfExecutorInvalidationData::Clone(VdfExecutorInvalidationData * dest) const
```

Реализация для этой записи пока не установлена.

<a id="sym-766421"></a>

## VdfExecutorInvalidationData::IsInvalid

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorInvalidationData.h, строка 67 · prototype

```
bool VdfExecutorInvalidationData::IsInvalid(const VdfMask & invalidationMask,const bool wasTouched) const
```

[Разбор связанной реализации](symbols-0767.md#sym-766425)

Комментарий исходника

```
Returns \c true if the corresponding output has been marked invalid for
the elements identified by \p invalidationMask. \p wasTouched indicates
whether the data has been touched during evaluation.
```

<a id="sym-766422"></a>

## VdfExecutorInvalidationData::Invalidate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorInvalidationData.h, строка 79 · prototype

```
bool VdfExecutorInvalidationData::Invalidate(const VdfMask & invalidationMask,const bool wasTouched)
```

[Разбор связанной реализации](symbols-0767.md#sym-766426)

Комментарий исходника

```
Marks the corresponding output as invalid for the elements identified
by \p invalidationMask. \p wasTouched indicates whether the data has
been touched during evaluation.

Returns \c true if the data has been invalidated.  If the data was
already invalid for all bits in \p invalidationMask, this method
returns \c false.
```

<a id="sym-766423"></a>

## VdfExecutorInvalidationData::_ApplyInvalidationMask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorInvalidationData.h, строка 87 · prototype

```
void VdfExecutorInvalidationData::_ApplyInvalidationMask(const VdfMask & invalidationMask)
```

[Разбор связанной реализации](symbols-0767.md#sym-766424)

Комментарий исходника

```
Apply the invalidation mask, setting the invalidation mask state
and sparse invalidation mask, if required.
```

<a id="sym-766424"></a>

## VdfExecutorInvalidationData::_ApplyInvalidationMask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorInvalidationData.h, строка 106 · function

```
void VdfExecutorInvalidationData::_ApplyInvalidationMask(const VdfMask & invalidationMask)
```

AST · строки 106–134

```
111 Если (invalidationMask.IsAllOnes())
112   Записывает в _maskState значение _MaskState::AllOnes
113   Завершает вызов без значения
119 Если (_maskState == _MaskState::AllZeros || _mask.GetSize() != invalidationMask.GetSize())
121   Записывает в _mask значение invalidationMask
122   Записывает в _maskState значение _MaskState::Sparse
127 Иначе
128   Обновляет _mask операцией |= с invalidationMask
129   Записывает в _maskState значение _mask.IsAllOnes() ? _MaskState::AllOnes : _MaskState::Sparse
```

<a id="sym-766425"></a>

## VdfExecutorInvalidationData::IsInvalid

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorInvalidationData.h, строка 137 · function

```
bool VdfExecutorInvalidationData::IsInvalid(const VdfMask & invalidationMask,const bool wasTouched) const
```

AST · строки 137–163

```
142 Если (wasTouched)
143   Возвращает false
148 Если (_maskState == _MaskState::AllOnes || invalidationMask.IsAllZeros())
150   Возвращает true
155 Иначе
155   Если (_maskState == _MaskState::Sparse && _mask.GetSize() == invalidationMask.GetSize() && _mask.Contains(invalidationMask))
158     Возвращает true
162 Возвращает false
```

<a id="sym-766426"></a>

## VdfExecutorInvalidationData::Invalidate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorInvalidationData.h, строка 166 · function

```
bool VdfExecutorInvalidationData::Invalidate(const VdfMask & invalidationMask,const bool wasTouched)
```

AST · строки 166–195

```
171 Если (wasTouched)
172   Записывает в _maskState значение _MaskState::AllZeros
177 Если (_maskState == _MaskState::AllOnes || invalidationMask.IsAllZeros())
179   Возвращает false
184 Иначе
184   Если (_maskState == _MaskState::Sparse && _mask.GetSize() == invalidationMask.GetSize() && _mask.Contains(invalidationMask))
187     Возвращает false
191 Вызывает _ApplyInvalidationMask(invalidationMask)
194 Возвращает true
```

<a id="sym-766427"></a>

## VdfExecutorInvalidator::VdfExecutorInvalidator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorInvalidator.h, строка 48 · function

```
VdfExecutorInvalidator::VdfExecutorInvalidator(VdfExecutorInterface * executor)
```

AST · строки 48–52

```
48 Инициализирует — : _executor(executor), _timestamp(0), _replayLRU(16)
52 Пустое тело функции.
```

<a id="sym-766428"></a>

## VdfExecutorInvalidator::Invalidate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorInvalidator.h, строка 58 · prototype

```
VDF_API void VdfExecutorInvalidator::Invalidate(const VdfMaskedOutputVector & request)
```

Реализация для этой записи пока не установлена.

<a id="sym-766429"></a>

## VdfExecutorInvalidator::Reset

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorInvalidator.h, строка 64 · prototype

```
VDF_API void VdfExecutorInvalidator::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-766430"></a>

## VdfExecutorInvalidator::_Visited::_Visited

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorInvalidator.h, строка 70 · function

```
VdfExecutorInvalidator::_Visited::_Visited(uint32_t ts)
```

AST · строки 70–70

```
70 Инициализирует — : timestamp(ts), index(0)
70 Пустое тело функции.
```

<a id="sym-766431"></a>

## VdfExecutorInvalidator::_ReplayEntry::_ReplayEntry

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorInvalidator.h, строка 93 · function

```
VdfExecutorInvalidator::_ReplayEntry::_ReplayEntry(const VdfOutput * o)
```

AST · строки 93–93

```
93 Инициализирует — : output(o)
93 Пустое тело функции.
```

<a id="sym-766432"></a>

## VdfExecutorInvalidator::_IsInvalid

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorInvalidator.h, строка 117 · prototype

```
bool VdfExecutorInvalidator::_IsInvalid(const VdfMaskedOutputVector & request) const
```

Комментарий исходника

```
Returns true if all the outputs in the given request are already invalid.
```

<a id="sym-766433"></a>

## VdfExecutorInvalidator::_GetReplayCache

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorInvalidator.h, строка 121 · prototype

```
_ReplayCache * VdfExecutorInvalidator::_GetReplayCache(const VdfMaskedOutputVector & outputs)
```

Комментарий исходника

```
Returns a pointer to an existing replay cache for the given outputs.
Creates a new cache if one does not already exist.
```

<a id="sym-766434"></a>

## VdfExecutorInvalidator::_Visit

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorInvalidator.h, строка 127 · prototype

```
uint32_t * VdfExecutorInvalidator::_Visit(const VdfMaskedOutput & maskedOutput,uint32_t nextIndex)
```

Комментарий исходника

```
Returns a valid pointer to an index if this output should be visited, or
nullptr if the output has already been visited with the given mask. If
the returned index equals nextIndex, the output is being visited for the
first time.
```

<a id="sym-766435"></a>

## VdfExecutorInvalidator::_Traverse

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorInvalidator.h, строка 130 · prototype

```
void VdfExecutorInvalidator::_Traverse(const VdfMaskedOutputVector & request,_ReplayCache * replayCache)
```

Комментарий исходника

```
Initiates a new traversal starting at the outputs in request.
```

<a id="sym-766436"></a>

## VdfExecutorInvalidator::_TraverseOutput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorInvalidator.h, строка 135 · prototype

```
bool VdfExecutorInvalidator::_TraverseOutput(const VdfMaskedOutput & maskedOutput,_OutputStack * stack,_PoolQueue * queue,VdfNodeToInputPtrVectorMap * inputs)
```

Комментарий исходника

```
Visits a single output.
```

<a id="sym-766437"></a>

## VdfExecutorInvalidator::_Replay

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorInvalidator.h, строка 143 · prototype

```
bool VdfExecutorInvalidator::_Replay(const _ReplayCache & replayCache)
```

Комментарий исходника

```
Replay a cached invalidation traversal. Returns false if the cache could
not be successfully replayed and a new traversal must be started.
```

<a id="sym-766438"></a>

## VdfExecutorInvalidator::_GetDependencies

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorInvalidator.h, строка 147 · prototype

```
const _Dependencies & VdfExecutorInvalidator::_GetDependencies(const VdfMaskedOutput & maskedOutput)
```

Комментарий исходника

```
Retrieves the dependencies for a single output, if cached, or computes
dependencies of uncached.
```

<a id="sym-766439"></a>

## VdfExecutorInvalidator::_ComputeDependencies

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorInvalidator.h, строка 151 · prototype

```
void VdfExecutorInvalidator::_ComputeDependencies(const VdfMaskedOutput & maskedOutput,_Dependencies * dependencies)
```

Комментарий исходника

```
Computes the dependencies for a single output.
```

<a id="sym-766440"></a>

## VdfExecutorObserver::~VdfExecutorObserver

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorObserver.h, строка 37 · prototype

```
VDF_API VdfExecutorObserver::~VdfExecutorObserver()
```

Реализация для этой записи пока не установлена.

<a id="sym-766441"></a>

## VdfExecutorObserver::_OnExecutorDelete

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorObserver.h, строка 44 · prototype

```
void VdfExecutorObserver::_OnExecutorDelete(VdfExecutorInterface * executor) const
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-766442"></a>

## VdfExecutorObserver::_OnExecutorClearData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/executorObserver.h, строка 52 · prototype

```
void VdfExecutorObserver::_OnExecutorClearData(VdfExecutorInterface * executor) const
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-766443"></a>

## VdfExtensibleNode::VdfExtensibleNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/extensibleNode.h, строка 37 · prototype

```
VDF_API VdfExtensibleNode::VdfExtensibleNode(VdfNetwork * network,const VdfInputSpecs & inputSpecs,const VdfOutputSpecs & outputSpecs)
```

Реализация для этой записи пока не установлена.

<a id="sym-766444"></a>

## VdfExtensibleNode::AddOutputSpecs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/extensibleNode.h, строка 46 · prototype

```
VDF_API void VdfExtensibleNode::AddOutputSpecs(const VdfOutputSpecs & specs,std::vector<VdfOutput * > * resultOutputs)
```

Реализация для этой записи пока не установлена.

<a id="sym-766445"></a>

## VdfExtensibleNode::AddInputSpecs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/extensibleNode.h, строка 54 · prototype

```
VDF_API void VdfExtensibleNode::AddInputSpecs(const VdfInputSpecs & specs,std::vector<VdfInput * > * resultInputs)
```

Реализация для этой записи пока не установлена.

<a id="sym-766446"></a>

## VdfExtensibleNode::_AcquireInputAndOutputSpecsPointer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/extensibleNode.h, строка 65 · prototype

```
VDF_API const VdfInputAndOutputSpecs * VdfExtensibleNode::_AcquireInputAndOutputSpecsPointer(const VdfInputSpecs & inputSpecs,const VdfOutputSpecs & outputSpecs)
```

Реализация для этой записи пока не установлена.

<a id="sym-766447"></a>

## VdfExtensibleNode::_ReleaseInputAndOutputSpecsPointer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/extensibleNode.h, строка 74 · prototype

```
VDF_API void VdfExtensibleNode::_ReleaseInputAndOutputSpecsPointer(const VdfInputAndOutputSpecs * specs)
```

Реализация для этой записи пока не установлена.

<a id="sym-766448"></a>

## VdfExtensibleNode::~VdfExtensibleNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/extensibleNode.h, строка 78 · prototype

```
VDF_API VdfExtensibleNode::~VdfExtensibleNode()
```

Реализация для этой записи пока не установлена.

<a id="sym-766449"></a>

## Vdf_FixedSizeHolderRemoteStorage::Vdf_FixedSizeHolderRemoteStorage

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/fixedSizeHolder.h, строка 27 · function

```
Vdf_FixedSizeHolderRemoteStorage::Vdf_FixedSizeHolderRemoteStorage()
```

AST · строки 27–31

```
28 Объявляет — TfAutoMallocTag tag("Vdf", "Vdf_FixedSizeHolder::ctor", __ARCH_PRETTY_FUNCTION__);
30 Вызывает _pointer.reset(new T)
```

<a id="sym-766450"></a>

## Vdf_FixedSizeHolderRemoteStorage::Vdf_FixedSizeHolderRemoteStorage

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/fixedSizeHolder.h, строка 34 · function

```
Vdf_FixedSizeHolderRemoteStorage::Vdf_FixedSizeHolderRemoteStorage(U && value)
```

AST · строки 34–38

```
35 Объявляет — TfAutoMallocTag tag("Vdf", "Vdf_FixedSizeHolder::ctor", __ARCH_PRETTY_FUNCTION__);
37 Вызывает _pointer.reset(new T(std::forward<U>(value)))
```

<a id="sym-766451"></a>

## Vdf_FixedSizeHolderRemoteStorage::Vdf_FixedSizeHolderRemoteStorage

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/fixedSizeHolder.h, строка 40 · function

```
Vdf_FixedSizeHolderRemoteStorage::Vdf_FixedSizeHolderRemoteStorage(Vdf_FixedSizeHolderRemoteStorage const & other)
```

AST · строки 40–45

```
42 Объявляет — TfAutoMallocTag tag("Vdf", "Vdf_FixedSizeHolder::copy ctor", __ARCH_PRETTY_FUNCTION__);
44 Вызывает _pointer.reset(new T(other.Get()))
```

<a id="sym-766452"></a>

## Vdf_FixedSizeHolderRemoteStorage::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/fixedSizeHolder.h, строка 46 · function

```
Vdf_FixedSizeHolderRemoteStorage & Vdf_FixedSizeHolderRemoteStorage::operator =(Vdf_FixedSizeHolderRemoteStorage const & other)
```

Границы Ctags · строки 46–54

```
48 Если (this != &other)
49   Объявляет — TfAutoMallocTag tag("Vdf", "Vdf_FixedSizeHolder::assignment", __ARCH_PRETTY_FUNCTION__);
51   Вызывает _pointer.reset(new T(other.Get()))
53 Возвращает *this
```

<a id="sym-766453"></a>

## Vdf_FixedSizeHolderRemoteStorage::Vdf_FixedSizeHolderRemoteStorage

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/fixedSizeHolder.h, строка 56 · prototype

```
Vdf_FixedSizeHolderRemoteStorage::Vdf_FixedSizeHolderRemoteStorage(Vdf_FixedSizeHolderRemoteStorage &&)
```

Явное объявление · строки 56–56

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-766454"></a>

## Vdf_FixedSizeHolderRemoteStorage::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/fixedSizeHolder.h, строка 58 · prototype

```
Vdf_FixedSizeHolderRemoteStorage & Vdf_FixedSizeHolderRemoteStorage::operator =(Vdf_FixedSizeHolderRemoteStorage &&)
```

Явное объявление · строки 58–58

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-766455"></a>

## Vdf_FixedSizeHolderRemoteStorage::Get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/fixedSizeHolder.h, строка 61 · function

```
T const & Vdf_FixedSizeHolderRemoteStorage::Get() const
```

Границы Ctags · строки 61–63

```
62 Возвращает *_pointer
```

<a id="sym-766456"></a>

## Vdf_FixedSizeHolderRemoteStorage::GetMutable

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/fixedSizeHolder.h, строка 64 · function

```
T & Vdf_FixedSizeHolderRemoteStorage::GetMutable()
```

Границы Ctags · строки 64–66

```
65 Возвращает *_pointer
```

<a id="sym-766457"></a>

## Vdf_FixedSizeHolderLocalStorage::Vdf_FixedSizeHolderLocalStorage

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/fixedSizeHolder.h, строка 77 · prototype

```
Vdf_FixedSizeHolderLocalStorage::Vdf_FixedSizeHolderLocalStorage()
```

Явное объявление · строки 77–77

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-766458"></a>

## Vdf_FixedSizeHolderLocalStorage::Vdf_FixedSizeHolderLocalStorage

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/fixedSizeHolder.h, строка 80 · function

```
Vdf_FixedSizeHolderLocalStorage::Vdf_FixedSizeHolderLocalStorage(U && value)
```

AST · строки 80–82

```
81 Инициализирует — : _value(std::forward<U>(value))
82 Пустое тело функции.
```

<a id="sym-766459"></a>

## Vdf_FixedSizeHolderLocalStorage::Get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/fixedSizeHolder.h, строка 83 · function

```
T const & Vdf_FixedSizeHolderLocalStorage::Get() const
```

Границы Ctags · строки 83–85

```
84 Возвращает _value
```

<a id="sym-766460"></a>

## Vdf_FixedSizeHolderLocalStorage::GetMutable

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/fixedSizeHolder.h, строка 86 · function

```
T & Vdf_FixedSizeHolderLocalStorage::GetMutable()
```

Границы Ctags · строки 86–88

```
87 Возвращает _value
```

<a id="sym-766461"></a>

## Vdf_FixedSizeHolder::Vdf_FixedSizeHolder

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/fixedSizeHolder.h, строка 123 · function

```
Vdf_FixedSizeHolder::Vdf_FixedSizeHolder()
```

AST · строки 123–123

```
123 Инициализирует — : _storage()
123 Пустое тело функции.
```

<a id="sym-766462"></a>

## Vdf_FixedSizeHolder::Vdf_FixedSizeHolder

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/fixedSizeHolder.h, строка 126 · function

```
Vdf_FixedSizeHolder::Vdf_FixedSizeHolder(T const & obj)
```

AST · строки 126–128

```
126 Инициализирует — : _storage(obj)
127 Пустое тело функции.
```

<a id="sym-766463"></a>

## Vdf_FixedSizeHolder::Vdf_FixedSizeHolder

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/fixedSizeHolder.h, строка 131 · function

```
Vdf_FixedSizeHolder::Vdf_FixedSizeHolder(T && obj)
```

AST · строки 131–133

```
131 Инициализирует — : _storage(std::move(obj))
132 Пустое тело функции.
```

<a id="sym-766464"></a>

## Vdf_FixedSizeHolder::Vdf_FixedSizeHolder

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/fixedSizeHolder.h, строка 135 · function

```
Vdf_FixedSizeHolder::Vdf_FixedSizeHolder(const Vdf_FixedSizeHolder & other)
```

AST · строки 135–138

```
136 Инициализирует — : _storage(other._storage)
137 Пустое тело функции.
```

<a id="sym-766465"></a>

## Vdf_FixedSizeHolder::Vdf_FixedSizeHolder

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/fixedSizeHolder.h, строка 140 · function

```
Vdf_FixedSizeHolder::Vdf_FixedSizeHolder(Vdf_FixedSizeHolder && other)
```

AST · строки 140–143

```
141 Инициализирует — : _storage(std::move(other._storage))
142 Пустое тело функции.
```

<a id="sym-766466"></a>

## Vdf_FixedSizeHolder::~Vdf_FixedSizeHolder

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/fixedSizeHolder.h, строка 145 · function

```
Vdf_FixedSizeHolder::~Vdf_FixedSizeHolder()
```

AST · строки 145–147

```
146 Вызывает _storage.~_StorageType()
```

<a id="sym-766467"></a>

## Vdf_FixedSizeHolder::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/fixedSizeHolder.h, строка 149 · function

```
Vdf_FixedSizeHolder & Vdf_FixedSizeHolder::operator =(const Vdf_FixedSizeHolder & other)
```

Границы Ctags · строки 149–152

```
150 Записывает в _storage значение other._storage
151 Возвращает *this
```

<a id="sym-766468"></a>

## Vdf_FixedSizeHolder::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/fixedSizeHolder.h, строка 154 · function

```
Vdf_FixedSizeHolder & Vdf_FixedSizeHolder::operator =(Vdf_FixedSizeHolder && other)
```

Границы Ctags · строки 154–157

```
155 Записывает в _storage значение std::move(other._storage)
156 Возвращает *this
```

<a id="sym-766469"></a>

## Vdf_FixedSizeHolder::Get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/fixedSizeHolder.h, строка 159 · function

```
T const & Vdf_FixedSizeHolder::Get() const
```

Возвращает результат _storage.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 159–161

```
160 Возвращает _storage.Get()
```

<a id="sym-766470"></a>

## Vdf_FixedSizeHolder::GetMutable

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/fixedSizeHolder.h, строка 163 · function

```
T & Vdf_FixedSizeHolder::GetMutable()
```

Возвращает результат _storage.GetMutable без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 163–165

```
164 Возвращает _storage.GetMutable()
```

<a id="sym-766471"></a>

## Vdf_FixedSizeHolder::Set

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/fixedSizeHolder.h, строка 167 · function

```
void Vdf_FixedSizeHolder::Set(T const & value)
```

AST · строки 167–169

```
168 Записывает в _storage.GetMutable() значение value
```

<a id="sym-766472"></a>

## Vdf_FixedSizeHolder::Set

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/fixedSizeHolder.h, строка 171 · function

```
void Vdf_FixedSizeHolder::Set(T && value)
```

AST · строки 171–173

```
172 Записывает в _storage.GetMutable() значение std::move(value)
```

<a id="sym-766473"></a>

## Vdf_FixedSizePolymorphicHolder::Vdf_FixedSizePolymorphicHolder

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/fixedSizePolymorphicHolder.h, строка 46 · prototype

```
Vdf_FixedSizePolymorphicHolder::Vdf_FixedSizePolymorphicHolder(Vdf_FixedSizePolymorphicHolder const &)
```

Явное объявление · строки 46–46

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-766474"></a>

## Vdf_FixedSizePolymorphicHolder::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/fixedSizePolymorphicHolder.h, строка 49 · prototype

```
Vdf_FixedSizePolymorphicHolder & Vdf_FixedSizePolymorphicHolder::operator =(Vdf_FixedSizePolymorphicHolder const &)
```

Явное объявление · строки 49–49

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-766475"></a>

## Vdf_FixedSizePolymorphicHolder::Vdf_FixedSizePolymorphicHolder

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/fixedSizePolymorphicHolder.h, строка 51 · prototype

```
Vdf_FixedSizePolymorphicHolder::Vdf_FixedSizePolymorphicHolder()
```

Явное объявление · строки 51–51

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-766476"></a>

## Vdf_FixedSizePolymorphicHolder::New

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/fixedSizePolymorphicHolder.h, строка 59 · function

```
void Vdf_FixedSizePolymorphicHolder::New(Args &&...args)
```

AST · строки 59–75

```
60 Операция — static_assert( std::is_base_of<Base, Derived>::value, "Derived is not a derived class of Base.");
63 Операция — static_assert( sizeof(Derived) <= sizeof(_Storage), "The size of the derived type is larger than the availble storage.");
66 Операция — static_assert( alignof(_Storage) % alignof(Derived) == 0, "The derived type has incompatible alignment.");
69 Операция — new (_GetStorage()) Derived(std::forward<Args>(args)...)
72 Объявляет — void *const bStart = static_cast<Base *>(static_cast<Derived *>(_GetStorage()));
74 Вызывает TF_AXIOM(bStart == _GetStorage())
```

<a id="sym-766477"></a>

## Vdf_FixedSizePolymorphicHolder::Destroy

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/fixedSizePolymorphicHolder.h, строка 81 · function

```
void Vdf_FixedSizePolymorphicHolder::Destroy()
```

AST с фрагментами · строки 81–90

```
82 Ветка препроцессора — #if defined(ARCH_COMPILER_GCC) && ARCH_COMPILER_GCC_MAJOR < 11
83   Объявляет — ARCH_PRAGMA_PUSH ARCH_PRAGMA_MAYBE_UNINITIALIZED
86 Вызывает Get()->~Base()
87 Ветка препроцессора — #if defined(ARCH_COMPILER_GCC) && ARCH_COMPILER_GCC_MAJOR < 11
88   Операция — ARCH_PRAGMA_POP
```

<a id="sym-766478"></a>

## Vdf_FixedSizePolymorphicHolder::Get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/fixedSizePolymorphicHolder.h, строка 93 · function

```
Base const * Vdf_FixedSizePolymorphicHolder::Get() const
```

AST · строки 93–95

```
94 Возвращает static_cast<Base const *>(_GetStorage())
```

<a id="sym-766479"></a>

## Vdf_FixedSizePolymorphicHolder::Get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/fixedSizePolymorphicHolder.h, строка 98 · function

```
Base * Vdf_FixedSizePolymorphicHolder::Get()
```

AST · строки 98–100

```
99 Возвращает static_cast<Base *>(_GetStorage())
```

<a id="sym-766480"></a>

## Vdf_FixedSizePolymorphicHolder::_GetStorage

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/fixedSizePolymorphicHolder.h, строка 105 · function

```
void * Vdf_FixedSizePolymorphicHolder::_GetStorage()
```

Применяет унарный оператор & к _storage и возвращает результат.

AST · строки 105–107

```
106 Возвращает &_storage
```

<a id="sym-766481"></a>

## Vdf_FixedSizePolymorphicHolder::_GetStorage

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/fixedSizePolymorphicHolder.h, строка 110 · function

```
void const * Vdf_FixedSizePolymorphicHolder::_GetStorage() const
```

Применяет унарный оператор & к _storage и возвращает результат.

AST · строки 110–112

```
111 Возвращает &_storage
```

<a id="sym-766482"></a>

## VdfGrapher::GraphToFile

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/grapher.h, строка 64 · prototype

```
VDF_API void VdfGrapher::GraphToFile(const VdfNetwork & network,const std::string & filename)
```

Реализация для этой записи пока не установлена.

<a id="sym-766483"></a>

## VdfGrapher::GraphToFile

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/grapher.h, строка 72 · prototype

```
VDF_API void VdfGrapher::GraphToFile(const VdfNetwork & network,const std::string & filename,const VdfGrapherOptions & options)
```

Реализация для этой записи пока не установлена.

<a id="sym-766484"></a>

## VdfGrapher::GraphToTemporaryFile

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/grapher.h, строка 82 · prototype

```
VDF_API void VdfGrapher::GraphToTemporaryFile(const VdfNetwork & network,const VdfGrapherOptions & options)
```

Реализация для этой записи пока не установлена.

<a id="sym-766485"></a>

## VdfGrapher::GraphNodeNeighborhood

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/grapher.h, строка 88 · prototype

```
VDF_API void VdfGrapher::GraphNodeNeighborhood(const VdfNode & node,int maxInDepth,int maxOutDepth,const std::vector<std::string> & exclude=std::vector<std::string> ())
```

Реализация для этой записи пока не установлена.

<a id="sym-766486"></a>

## VdfGrapher::GetNodesNamed

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/grapher.h, строка 97 · prototype

```
VDF_API std::vector<const VdfNode * > VdfGrapher::GetNodesNamed(const VdfNetwork & network,const std::string & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-766487"></a>

## VdfGrapher::GetDotCommand

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/grapher.h, строка 106 · prototype

```
VDF_API std::string VdfGrapher::GetDotCommand(const std::string & dotFileName)
```

Реализация для этой записи пока не установлена.

<a id="sym-766488"></a>

## VdfGrapherOptions::NodeLimit::NodeLimit

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/grapherOptions.h, строка 72 · function

```
VdfGrapherOptions::NodeLimit::NodeLimit(const VdfNode * n,int maxin,int maxout)
```

AST · строки 72–76

```
72 Инициализирует — : node(n), maxInDepth(maxin), maxOutDepth(maxout)
76 Пустое тело функции.
```

<a id="sym-766489"></a>

## VdfGrapherOptions::VdfGrapherOptions

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/grapherOptions.h, строка 88 · prototype

```
VDF_API VdfGrapherOptions::VdfGrapherOptions()
```

Реализация для этой записи пока не установлена.

<a id="sym-766490"></a>

## VdfGrapherOptions::SetDrawMasks

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/grapherOptions.h, строка 93 · function

```
void VdfGrapherOptions::SetDrawMasks(bool drawMasks)
```

Выполняет присваивание _drawMasks из drawMasks. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 93–93

```
93 Записывает в _drawMasks значение drawMasks
```

<a id="sym-766491"></a>

## VdfGrapherOptions::SetDrawAffectsMasks

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/grapherOptions.h, строка 99 · function

```
void VdfGrapherOptions::SetDrawAffectsMasks(bool drawMasks)
```

Выполняет присваивание _drawAffectsMasks из drawMasks. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 99–99

```
99 Записывает в _drawAffectsMasks значение drawMasks
```

<a id="sym-766492"></a>

## VdfGrapherOptions::GetDrawMasks

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/grapherOptions.h, строка 103 · function

```
bool VdfGrapherOptions::GetDrawMasks() const
```

AST · строки 103–103

```
103 Возвращает _drawMasks
```

<a id="sym-766493"></a>

## VdfGrapherOptions::GetDrawAffectsMasks

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/grapherOptions.h, строка 107 · function

```
bool VdfGrapherOptions::GetDrawAffectsMasks() const
```

AST · строки 107–107

```
107 Возвращает _drawAffectsMasks
```

<a id="sym-766494"></a>

## VdfGrapherOptions::SetPrintSingleOutputs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/grapherOptions.h, строка 112 · function

```
void VdfGrapherOptions::SetPrintSingleOutputs(bool enable)
```

Выполняет присваивание _printSingleOutputs из enable. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 112–113

```
113 Записывает в _printSingleOutputs значение enable
```

<a id="sym-766495"></a>

## VdfGrapherOptions::GetPrintSingleOutputs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/grapherOptions.h, строка 117 · function

```
bool VdfGrapherOptions::GetPrintSingleOutputs() const
```

AST · строки 117–118

```
118 Возвращает _printSingleOutputs
```

<a id="sym-766496"></a>

## VdfGrapherOptions::SetPageSize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/grapherOptions.h, строка 124 · function

```
void VdfGrapherOptions::SetPageSize(double width,double height)
```

AST · строки 124–127

```
125 Записывает в _pageWidth значение width
126 Записывает в _pageHeight значение height
```

<a id="sym-766497"></a>

## VdfGrapherOptions::GetPageHeight

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/grapherOptions.h, строка 131 · function

```
double VdfGrapherOptions::GetPageHeight() const
```

AST · строки 131–131

```
131 Возвращает _pageHeight
```

<a id="sym-766498"></a>

## VdfGrapherOptions::GetPageWidth

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/grapherOptions.h, строка 135 · function

```
double VdfGrapherOptions::GetPageWidth() const
```

AST · строки 135–135

```
135 Возвращает _pageWidth
```

<a id="sym-766499"></a>

## VdfGrapherOptions::SetUniqueIds

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/grapherOptions.h, строка 144 · function

```
void VdfGrapherOptions::SetUniqueIds(bool uniqueIds)
```

Выполняет присваивание _uniqueIds из uniqueIds. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 144–144

```
144 Записывает в _uniqueIds значение uniqueIds
```

<a id="sym-766500"></a>

## VdfGrapherOptions::GetUniqueIds

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/grapherOptions.h, строка 148 · function

```
bool VdfGrapherOptions::GetUniqueIds() const
```

AST · строки 148–148

```
148 Возвращает _uniqueIds
```

<a id="sym-766501"></a>

## VdfGrapherOptions::SetOmitUnconnectedSpecs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/grapherOptions.h, строка 152 · function

```
void VdfGrapherOptions::SetOmitUnconnectedSpecs(bool omit)
```

Выполняет присваивание _omitUnconnectedSpecs из omit. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 152–152

```
152 Записывает в _omitUnconnectedSpecs значение omit
```

<a id="sym-766502"></a>

## VdfGrapherOptions::GetOmitUnconnectedSpecs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/grapherOptions.h, строка 157 · function

```
bool VdfGrapherOptions::GetOmitUnconnectedSpecs() const
```

AST · строки 157–157

```
157 Возвращает _omitUnconnectedSpecs
```

<a id="sym-766503"></a>

## VdfGrapherOptions::SetDrawColorizedConnectionsOnly

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/grapherOptions.h, строка 162 · function

```
void VdfGrapherOptions::SetDrawColorizedConnectionsOnly(bool drawColorizedConnectionsOnly)
```

Выполняет присваивание _drawColorizedConnectionsOnly из drawColorizedConnectionsOnly. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 162–164

```
163 Записывает в _drawColorizedConnectionsOnly значение drawColorizedConnectionsOnly
```

<a id="sym-766504"></a>

## VdfGrapherOptions::GetDrawColorizedConnectionsOnly

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/grapherOptions.h, строка 169 · function

```
bool VdfGrapherOptions::GetDrawColorizedConnectionsOnly() const
```

AST · строки 169–171

```
170 Возвращает _drawColorizedConnectionsOnly
```

<a id="sym-766505"></a>

## VdfGrapherOptions::AddNodeToGraph

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/grapherOptions.h, строка 179 · function

```
void VdfGrapherOptions::AddNodeToGraph(const VdfNode & node,int maxInDepth,int maxOutDepth)
```

AST · строки 179–181

```
180 Вызывает _nodesToGraph.push_back(NodeLimit(&node, maxInDepth, maxOutDepth))
```

<a id="sym-766506"></a>

## VdfGrapherOptions::SetColor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/grapherOptions.h, строка 188 · function

```
void VdfGrapherOptions::SetColor(const VdfObjectPtr & object,const TfToken & color)
```

AST · строки 188–192

```
190 Если (!color.IsEmpty())
191   Записывает в _objectColors[object] значение color
```

<a id="sym-766507"></a>

## VdfGrapherOptions::GetColor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/grapherOptions.h, строка 196 · function

```
TfToken VdfGrapherOptions::GetColor(const VdfObjectPtr & object) const
```

AST · строки 196–198

```
197 Возвращает TfMapLookupByValue(_objectColors, object, TfToken())
```

<a id="sym-766508"></a>

## VdfGrapherOptions::SetAnnotation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/grapherOptions.h, строка 203 · function

```
void VdfGrapherOptions::SetAnnotation(const VdfObjectPtr & object,const std::string & text)
```

AST · строки 203–205

```
204 Записывает в _objectAnnotations[object] значение text
```

<a id="sym-766509"></a>

## VdfGrapherOptions::GetAnnotation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/grapherOptions.h, строка 210 · function

```
std::string VdfGrapherOptions::GetAnnotation(const VdfObjectPtr & object) const
```

AST · строки 210–212

```
211 Возвращает TfMapLookupByValue(_objectAnnotations, object, std::string())
```

<a id="sym-766510"></a>

## VdfGrapherOptions::GetNodesToGraph

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/grapherOptions.h, строка 216 · function

```
const NodeLimitVector & VdfGrapherOptions::GetNodesToGraph() const
```

Границы Ctags · строки 216–216

```
216 Возвращает _nodesToGraph
```

<a id="sym-766511"></a>

## VdfGrapherOptions::SetNodeFilterCallback

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/grapherOptions.h, строка 223 · function

```
void VdfGrapherOptions::SetNodeFilterCallback(const NodeFilterCallback & callback)
```

Выполняет присваивание _nodeFilterCallback из callback. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 223–225

```
224 Записывает в _nodeFilterCallback значение callback
```

<a id="sym-766512"></a>

## VdfGrapherOptions::GetNodeFilterCallback

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/grapherOptions.h, строка 228 · function

```
const NodeFilterCallback & VdfGrapherOptions::GetNodeFilterCallback() const
```

Границы Ctags · строки 228–230

```
229 Возвращает _nodeFilterCallback
```

<a id="sym-766513"></a>

## VdfGrapherOptions::SetNodeStyleCallback

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/grapherOptions.h, строка 235 · function

```
void VdfGrapherOptions::SetNodeStyleCallback(const NodeStyleCallback & callback)
```

Выполняет присваивание _nodeStyleCallback из callback. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 235–237

```
236 Записывает в _nodeStyleCallback значение callback
```

<a id="sym-766514"></a>

## VdfGrapherOptions::GetNodeStyleCallback

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/grapherOptions.h, строка 241 · function

```
const NodeStyleCallback & VdfGrapherOptions::GetNodeStyleCallback() const
```

Границы Ctags · строки 241–243

```
242 Возвращает _nodeStyleCallback
```

<a id="sym-766515"></a>

## VdfGrapherOptions::DebugNameFilter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/grapherOptions.h, строка 252 · prototype

```
VDF_API bool VdfGrapherOptions::DebugNameFilter(const std::vector<std::string> & nameList,bool includeIfInNameList,const VdfNode & node)
```

Реализация для этой записи пока не установлена.

<a id="sym-766516"></a>

## VdfGrapherOptions::SetDisplayStyle

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/grapherOptions.h, строка 259 · function

```
void VdfGrapherOptions::SetDisplayStyle(DisplayStyle style)
```

Выполняет присваивание _displayStyle из style. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 259–261

```
260 Записывает в _displayStyle значение style
```

<a id="sym-766517"></a>

## VdfGrapherOptions::GetDisplayStyle

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/grapherOptions.h, строка 265 · function

```
DisplayStyle VdfGrapherOptions::GetDisplayStyle() const
```

AST · строки 265–265

```
265 Возвращает _displayStyle
```

<a id="sym-766518"></a>

## VdfIndexedData::Add

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/indexedData.h, строка 40 · function

```
void VdfIndexedData::Add(int index,VdfByValueOrConstRef<T> data)
```

AST · строки 40–49

```
41 Объявляет — TfAutoMallocTag2 tag("Vdf", "VdfIndexedData::Add");
42 Объявляет — TfAutoMallocTag tag2(__ARCH_PRETTY_FUNCTION__);
43 Если (!_indices.empty() && index <= _indices.back())
44   Вызывает TF_CODING_ERROR("Indexed data must be added in sorted order.")
45   Завершает вызов без значения
47 Вызывает _indices.push_back(index)
48 Вызывает _data.push_back(data)
```

<a id="sym-766519"></a>

## VdfIndexedData::GetSize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/indexedData.h, строка 53 · function

```
size_t VdfIndexedData::GetSize() const
```

Возвращает результат _indices.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–55

```
54 Возвращает _indices.size()
```

<a id="sym-766520"></a>

## VdfIndexedData::Reserve

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/indexedData.h, строка 60 · function

```
void VdfIndexedData::Reserve(size_t size)
```

AST · строки 60–63

```
61 Вызывает _indices.reserve(size)
62 Вызывает _data.reserve(size)
```

<a id="sym-766521"></a>

## VdfIndexedData::IsEmpty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/indexedData.h, строка 67 · function

```
bool VdfIndexedData::IsEmpty() const
```

Возвращает результат _indices.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–69

```
68 Возвращает _indices.empty()
```

<a id="sym-766522"></a>

## VdfIndexedData::GetIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/indexedData.h, строка 73 · function

```
int VdfIndexedData::GetIndex(size_t i) const
```

Возвращает результат индексирования _indices значением i. Проверка допустимости индекса внутри оператора [] зависит от типа _indices.

AST · строки 73–75

```
74 Возвращает _indices[i]
```

<a id="sym-766523"></a>

## VdfIndexedData::GetData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/indexedData.h, строка 79 · function

```
VdfByValueOrConstRef<T> VdfIndexedData::GetData(size_t i) const
```

Возвращает результат индексирования _data значением i. Проверка допустимости индекса внутри оператора [] зависит от типа _data.

AST · строки 79–81

```
80 Возвращает _data[i]
```

<a id="sym-766524"></a>

## VdfIndexedData::operator []

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/indexedData.h, строка 85 · function

```
T & VdfIndexedData::operator [](size_t i)
```

Возвращает результат индексирования _data значением i. Проверка допустимости индекса внутри оператора [] зависит от типа _data.

Границы Ctags · строки 85–89

```
88 Возвращает _data[i]
```

<a id="sym-766525"></a>

## VdfIndexedData::GetFirstDataIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/indexedData.h, строка 96 · prototype

```
size_t VdfIndexedData::GetFirstDataIndex(size_t currentIndex) const
```

[Разбор связанной реализации](symbols-0767.md#sym-766544)

Комментарий исходника

```
Returns the first index that is greater than or equal to
\p currentIndex.

Returns size (c.f., GetSize()) if no such index has been found.
```

<a id="sym-766526"></a>

## VdfIndexedData::GetFirstDataIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/indexedData.h, строка 104 · function

```
size_t VdfIndexedData::GetFirstDataIndex(size_t currentIndex,size_t startIndex) const
```

AST · строки 104–113

```
105 Объявляет — const size_t size = _indices.size();
106 Цикл — for (size_t i = startIndex; i < size; ++i)
107   Если (_indices[i] >= 0 && static_cast<unsigned int>(_indices[i]) >= currentIndex)
109     Возвращает i
112 Возвращает size
```

<a id="sym-766527"></a>

## VdfIndexedData::Compose

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/indexedData.h, строка 128 · prototype

```
void VdfIndexedData::Compose(VdfIndexedData * result,const VdfIndexedData & weak,const VdfIndexedData & strong)
```

Комментарий исходника

```
Composes indexedData with an over composition, strong over weak.

Indices are the union of weak and strong, strong wins if they
both have data for the same index.

Result needs to be different than weak and strong, we're modifying
result indexedData in place.

XXX:optimization
Try to re-use result indexedData many times, onced it's been
expanded in size this composition doesn't do any mallocs. The
first time through there are mallocs due to push_backs
```

<a id="sym-766528"></a>

## VdfIndexedData::GetMemoryUsage

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/indexedData.h, строка 135 · function

```
size_t VdfIndexedData::GetMemoryUsage() const
```

AST · строки 135–139

```
136 Возвращает sizeof(*this) + sizeof(int)*_indices.capacity() + sizeof(T)*_data.capacity()
```

<a id="sym-766529"></a>

## TfHashAppend

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/indexedData.h, строка 146 · function

```
void TfHashAppend(HashState & h,const VdfIndexedData & d)
```

Передаёт управление h.Append с аргументами d._indices, d._data. Сам вызов записан как отдельная инструкция.

AST · строки 146–148

```
147 Вызывает h.Append(d._indices, d._data)
```

<a id="sym-766530"></a>

## VdfIndexedData::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/indexedData.h, строка 152 · function

```
bool VdfIndexedData::operator ==(const VdfIndexedData & rhs) const
```

AST · строки 152–155

```
153 Возвращает _indices == rhs._indices && _data == rhs._data
```

<a id="sym-766531"></a>

## VdfIndexedData::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/indexedData.h, строка 159 · function

```
bool VdfIndexedData::operator !=(const VdfIndexedData & rhs) const
```

AST · строки 159–161

```
160 Возвращает !(*this == rhs)
```

<a id="sym-766532"></a>

## swap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/indexedData.h, строка 165 · function

```
void swap(VdfIndexedData & lhs,VdfIndexedData & rhs)
```

AST · строки 165–168

```
166 Вызывает lhs._indices.swap(rhs._indices)
167 Вызывает lhs._data.swap(rhs._data)
```

<a id="sym-766533"></a>

## VdfIndexedData::GetIndexIterators

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/indexedData.h, строка 190 · function

```
IndexIteratorRange VdfIndexedData::GetIndexIterators() const
```

AST · строки 190–193

```
191 Возвращает std::make_pair(IndexIterator(_indices.begin()), IndexIterator(_indices.end()))
```

<a id="sym-766534"></a>

## VdfIndexedData::GetDataIterators

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/indexedData.h, строка 201 · function

```
DataIteratorRange VdfIndexedData::GetDataIterators() const
```

AST · строки 201–204

```
202 Возвращает std::make_pair(DataIterator(_data.begin()), DataIterator(_data.end()))
```

<a id="sym-766535"></a>

## VdfIndexedData::_GetWriteIndices

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/indexedData.h, строка 208 · function

```
std::vector<int> & VdfIndexedData::_GetWriteIndices()
```

Границы Ctags · строки 208–210

```
209 Возвращает _indices
```

<a id="sym-766536"></a>

## VdfIndexedData::_GetReadIndices

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/indexedData.h, строка 213 · function

```
const std::vector<int> & VdfIndexedData::_GetReadIndices() const
```

Границы Ctags · строки 213–215

```
214 Возвращает _indices
```

<a id="sym-766537"></a>

## VdfIndexedData::_GetWriteData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/indexedData.h, строка 218 · function

```
std::vector<T> & VdfIndexedData::_GetWriteData()
```

Границы Ctags · строки 218–220

```
219 Возвращает _data
```

<a id="sym-766538"></a>

## VdfIndexedData::_GetReadData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/indexedData.h, строка 223 · function

```
const std::vector<T> & VdfIndexedData::_GetReadData() const
```

Границы Ctags · строки 223–225

```
224 Возвращает _data
```

<a id="sym-766539"></a>

## VdfIndexedData::_GetWriteIndices

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/indexedData.h, строка 229 · function

```
std::vector<int> & VdfIndexedData::_GetWriteIndices(VdfIndexedData<T> * o)
```

Возвращает результат o->_GetWriteIndices без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 229–232

```
231 Возвращает o->_GetWriteIndices()
```

<a id="sym-766540"></a>

## VdfIndexedData::_GetReadIndices

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/indexedData.h, строка 234 · function

```
const std::vector<int> & VdfIndexedData::_GetReadIndices(const VdfIndexedData<T> * o)
```

Возвращает результат o->_GetReadIndices без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 234–237

```
236 Возвращает o->_GetReadIndices()
```

<a id="sym-766541"></a>

## VdfIndexedData::_GetWriteData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/indexedData.h, строка 239 · function

```
std::vector<T> & VdfIndexedData::_GetWriteData(VdfIndexedData<T> * o)
```

Возвращает результат o->_GetWriteData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 239–242

```
241 Возвращает o->_GetWriteData()
```

<a id="sym-766542"></a>

## VdfIndexedData::_GetReadData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/indexedData.h, строка 244 · function

```
const std::vector<T> & VdfIndexedData::_GetReadData(const VdfIndexedData<T> * o)
```

Возвращает результат o->_GetReadData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 244–247

```
246 Возвращает o->_GetReadData()
```

<a id="sym-766543"></a>

## operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/indexedData.h, строка 261 · function

```
std::ostream & operator <<(std::ostream & os,const VdfIndexedData<T> & data)
```

AST · строки 261–275

```
263 Объявляет — size_t sz = data.GetSize();
267 Операция — os << '['
268 Цикл — for(size_t i=0; i<sz; i++)
269   Операция — os << '(' << data.GetIndex(i) << ", " << data.GetData(i) << ')'
270   Если (i+1 < sz)
271     Операция — os << ", "
273 Операция — os << ']'
274 Возвращает os
```

<a id="sym-766544"></a>

## VdfIndexedData::GetFirstDataIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/indexedData.h, строка 279 · function

```
size_t VdfIndexedData::GetFirstDataIndex(size_t currentIndex) const
```

AST · строки 279–284

```
281 Объявляет — std::vector<int>::const_iterator it = std::lower_bound( _indices.begin(), _indices.end(), currentIndex);
283 Возвращает std::distance(_indices.begin(), it)
```

<a id="sym-766545"></a>

## VdfIndexedData::Compose

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/indexedData.h, строка 288 · function

```
void VdfIndexedData::Compose(VdfIndexedData<T> * result,const VdfIndexedData<T> & weak,const VdfIndexedData<T> & strong)
```

AST · строки 288–418

```
293 Если ((&weak == result) || (&strong == result))
295   Вызывает TF_CODING_ERROR("Result indexData must be different than strong or weak.")
296   Завершает вызов без значения
301 Если (strong._indices.empty())
302   Записывает в result->_indices значение weak._indices
303   Записывает в result->_data значение weak._data
304   Завершает вызов без значения
307 Если (weak._indices.empty())
308   Записывает в result->_indices значение strong._indices
309   Записывает в result->_data значение strong._data
310   Завершает вызов без значения
313 Объявляет — std::vector<int> &resultIndices = result->_indices;
314 Объявляет — std::vector<T> &resultData = result->_data;
318 Вызывает resultIndices.clear()
319 Вызывает resultData.clear()
323 Объявляет — size_t strongIndex = 0;
324 Объявляет — bool strongDone = false;
326 Объявляет — size_t weakIndex = 0;
327 Объявляет — bool weakDone = false;
330 Объявляет — const std::vector<int> &strongIndices = strong._indices;
331 Объявляет — const std::vector<int> &weakIndices = weak._indices;
333 Объявляет — size_t numStrongIndices = strongIndices.size();
334 Объявляет — size_t numWeakIndices = weakIndices.size();
338 Цикл с условием — while ( (weakDone == false) || (strongDone == false))
342   Объявляет — bool useStrongValue = true;
344   Объявляет — int strongIndexValue = -1;
345   Объявляет — int weakIndexValue = -1;
347   Если (strongDone)
350     Записывает в useStrongValue значение false
351     Записывает в weakIndexValue значение weakIndices[weakIndex]
353   Иначе
353     Если (weakDone)
356       Записывает в strongIndexValue значение strongIndices[strongIndex]
358     Иначе
363       Записывает в strongIndexValue значение strongIndices[strongIndex]
364       Записывает в weakIndexValue значение weakIndices[weakIndex]
366       Если (weakIndexValue < strongIndexValue)
378         Записывает в useStrongValue значение false
389   Если (useStrongValue)
391     Вызывает TF_DEV_AXIOM(strongIndexValue >= 0)
393     Вызывает resultIndices.push_back(strongIndexValue)
394     Вызывает resultData.push_back(strong._data[strongIndex])
395     Операция — ++strongIndex
396     Если (weakIndexValue == strongIndexValue)
397       Операция — ++weakIndex
400   Иначе
402     Вызывает TF_DEV_AXIOM(weakIndexValue >= 0)
405     Вызывает resultIndices.push_back(weakIndexValue)
406     Вызывает resultData.push_back(weak._data[weakIndex])
407     Операция — ++weakIndex
411   Если (strongIndex >= numStrongIndices)
412     Записывает в strongDone значение true
414   Если (weakIndex >= numWeakIndices)
415     Записывает в weakDone значение true
```

<a id="sym-766546"></a>

## VdfIndexedDataIterator::VdfIndexedDataIterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/indexedDataIterator.h, строка 42 · prototype

```
VdfIndexedDataIterator::VdfIndexedDataIterator()
```

Явное объявление · строки 42–42

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-766547"></a>

## VdfIndexedDataIterator::operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/indexedDataIterator.h, строка 44 · function

```
reference VdfIndexedDataIterator::operator *() const
```

AST · строки 44–44

```
44 Возвращает *_baseIterator
```

<a id="sym-766548"></a>

## VdfIndexedDataIterator::operator ->

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/indexedDataIterator.h, строка 45 · function

```
pointer VdfIndexedDataIterator::operator ->() const
```

AST · строки 45–45

```
45 Возвращает &(*_baseIterator)
```

<a id="sym-766549"></a>

## VdfIndexedDataIterator::operator ++

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/indexedDataIterator.h, строка 47 · function

```
VdfIndexedDataIterator & VdfIndexedDataIterator::operator ++()
```

Границы Ctags · строки 47–50

```
48 Операция — ++_baseIterator
49 Возвращает *this
```

<a id="sym-766550"></a>

## VdfIndexedDataIterator::operator ++

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/indexedDataIterator.h, строка 52 · function

```
VdfIndexedDataIterator VdfIndexedDataIterator::operator ++(int)
```

AST · строки 52–56

```
53 Объявляет — VdfIndexedDataIterator r(*this);
54 Операция — ++_baseIterator
55 Возвращает r
```

<a id="sym-766551"></a>

## VdfIndexedDataIterator::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/indexedDataIterator.h, строка 58 · function

```
bool VdfIndexedDataIterator::operator ==(const VdfIndexedDataIterator & rhs) const
```

Результат определяет оператор == для левого операнда _baseIterator и правого операнда rhs._baseIterator.

AST · строки 58–60

```
59 Возвращает _baseIterator == rhs._baseIterator
```

<a id="sym-766552"></a>

## VdfIndexedDataIterator::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/indexedDataIterator.h, строка 62 · function

```
bool VdfIndexedDataIterator::operator !=(const VdfIndexedDataIterator & rhs) const
```

Результат определяет оператор != для левого операнда _baseIterator и правого операнда rhs._baseIterator.

AST · строки 62–64

```
63 Возвращает _baseIterator != rhs._baseIterator
```

<a id="sym-766553"></a>

## VdfIndexedDataIterator::VdfIndexedDataIterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/indexedDataIterator.h, строка 71 · function

```
VdfIndexedDataIterator::VdfIndexedDataIterator(const BaseIterator & iter)
```

AST · строки 71–72

```
71 Инициализирует — : _baseIterator(iter)
72 Пустое тело функции.
```

<a id="sym-766554"></a>

## VdfIndexedWeightsOperand::VdfIndexedWeightsOperand

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/indexedWeightsOperand.h, строка 74 · prototype

```
VDF_API VdfIndexedWeightsOperand::VdfIndexedWeightsOperand(SetOperation setOperation,const VdfIndexedWeights * externalWeights=NULL)
```

Реализация для этой записи пока не установлена.

<a id="sym-766555"></a>

## VdfIndexedWeightsOperand::Swap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/indexedWeightsOperand.h, строка 85 · prototype

```
VDF_API void VdfIndexedWeightsOperand::Swap(VdfIndexedWeights * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-766556"></a>

## VdfIndexedWeightsOperand::PruneZeros

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/indexedWeightsOperand.h, строка 99 · prototype

```
VDF_API void VdfIndexedWeightsOperand::PruneZeros(const std::vector<This> & operands)
```

Реализация для этой записи пока не установлена.

<a id="sym-766557"></a>

## VdfIndexedWeightsOperand::Fill

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/indexedWeightsOperand.h, строка 114 · prototype

```
VDF_API void VdfIndexedWeightsOperand::Fill(const std::vector<This> & operands,double fillWeight,bool nonZeroSetOperation)
```

Реализация для этой записи пока не установлена.

<a id="sym-766558"></a>

## VdfIndexedWeightsOperand::GetNumMathErrors

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/indexedWeightsOperand.h, строка 122 · prototype

```
VDF_API size_t VdfIndexedWeightsOperand::GetNumMathErrors() const
```

Реализация для этой записи пока не установлена.

<a id="sym-766559"></a>

## VdfIndexedWeightsOperand::ClearMathErrors

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/indexedWeightsOperand.h, строка 129 · prototype

```
VDF_API void VdfIndexedWeightsOperand::ClearMathErrors()
```

Реализация для этой записи пока не установлена.

<a id="sym-766560"></a>

## VdfIndexedWeightsOperand::operator -

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/indexedWeightsOperand.h, строка 134 · function

```
This VdfIndexedWeightsOperand::operator -() const
```

AST · строки 134–137

```
135 Объявляет — This w(*this);
136 Возвращает w *= -1.0
```

<a id="sym-766561"></a>

## VdfIndexedWeightsOperand::operator +

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/indexedWeightsOperand.h, строка 142 · function

```
This VdfIndexedWeightsOperand::operator +(double s) const
```

AST · строки 142–145

```
143 Объявляет — This w(*this);
144 Возвращает w += s
```

<a id="sym-766562"></a>

## VdfIndexedWeightsOperand::operator -

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/indexedWeightsOperand.h, строка 150 · function

```
This VdfIndexedWeightsOperand::operator -(double s) const
```

AST · строки 150–153

```
151 Объявляет — This w(*this);
152 Возвращает w -= s
```

<a id="sym-766563"></a>

## VdfIndexedWeightsOperand::operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/indexedWeightsOperand.h, строка 158 · function

```
This VdfIndexedWeightsOperand::operator *(double s) const
```

AST · строки 158–161

```
159 Объявляет — This w(*this);
160 Возвращает w *= s
```

<a id="sym-766564"></a>

## VdfIndexedWeightsOperand::operator /

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/indexedWeightsOperand.h, строка 166 · function

```
This VdfIndexedWeightsOperand::operator /(double s) const
```

AST · строки 166–169

```
167 Объявляет — This w(*this);
168 Возвращает w /= s
```

<a id="sym-766565"></a>

## VdfIndexedWeightsOperand::operator +

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/indexedWeightsOperand.h, строка 174 · function

```
This VdfIndexedWeightsOperand::operator +(const This & v) const
```

AST · строки 174–177

```
175 Объявляет — This w(*this);
176 Возвращает w += v
```

<a id="sym-766566"></a>

## VdfIndexedWeightsOperand::operator -

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/indexedWeightsOperand.h, строка 183 · function

```
This VdfIndexedWeightsOperand::operator -(const This & v) const
```

AST · строки 183–186

```
184 Объявляет — This w(*this);
185 Возвращает w -= v
```

<a id="sym-766567"></a>

## VdfIndexedWeightsOperand::operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/indexedWeightsOperand.h, строка 191 · function

```
This VdfIndexedWeightsOperand::operator *(const This & v) const
```

AST · строки 191–194

```
192 Объявляет — This w(*this);
193 Возвращает w *= v
```

<a id="sym-766568"></a>

## VdfIndexedWeightsOperand::operator /

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/indexedWeightsOperand.h, строка 199 · function

```
This VdfIndexedWeightsOperand::operator /(const This & v) const
```

AST · строки 199–202

```
200 Объявляет — This w(*this);
201 Возвращает w /= v
```

<a id="sym-766569"></a>

## VdfIndexedWeightsOperand::operator <

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/indexedWeightsOperand.h, строка 215 · prototype

```
VDF_API This VdfIndexedWeightsOperand::operator <(const This & v) const
```

Реализация для этой записи пока не установлена.

<a id="sym-766570"></a>

## VdfIndexedWeightsOperand::operator <=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/indexedWeightsOperand.h, строка 216 · prototype

```
VDF_API This VdfIndexedWeightsOperand::operator <=(const This & v) const
```

Реализация для этой записи пока не установлена.

<a id="sym-766571"></a>

## VdfIndexedWeightsOperand::operator >

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/indexedWeightsOperand.h, строка 217 · prototype

```
VDF_API This VdfIndexedWeightsOperand::operator >(const This & v) const
```

Реализация для этой записи пока не установлена.

<a id="sym-766572"></a>

## VdfIndexedWeightsOperand::operator >=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/indexedWeightsOperand.h, строка 218 · prototype

```
VDF_API This VdfIndexedWeightsOperand::operator >=(const This & v) const
```

Реализация для этой записи пока не установлена.

<a id="sym-766573"></a>

## VdfIndexedWeightsOperand::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/indexedWeightsOperand.h, строка 219 · prototype

```
VDF_API This VdfIndexedWeightsOperand::operator ==(const This & v) const
```

Реализация для этой записи пока не установлена.

<a id="sym-766574"></a>

## VdfIndexedWeightsOperand::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/indexedWeightsOperand.h, строка 220 · prototype

```
VDF_API This VdfIndexedWeightsOperand::operator !=(const This & v) const
```

Реализация для этой записи пока не установлена.

<a id="sym-766575"></a>

## VdfIndexedWeightsOperand::operator <

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/indexedWeightsOperand.h, строка 221 · prototype

```
VDF_API This VdfIndexedWeightsOperand::operator <(double x) const
```

Реализация для этой записи пока не установлена.

<a id="sym-766576"></a>

## VdfIndexedWeightsOperand::operator <=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/indexedWeightsOperand.h, строка 222 · prototype

```
VDF_API This VdfIndexedWeightsOperand::operator <=(double x) const
```

Реализация для этой записи пока не установлена.

<a id="sym-766577"></a>

## VdfIndexedWeightsOperand::operator >

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/indexedWeightsOperand.h, строка 223 · prototype

```
VDF_API This VdfIndexedWeightsOperand::operator >(double x) const
```

Реализация для этой записи пока не установлена.

<a id="sym-766578"></a>

## VdfIndexedWeightsOperand::operator >=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/indexedWeightsOperand.h, строка 224 · prototype

```
VDF_API This VdfIndexedWeightsOperand::operator >=(double x) const
```

Реализация для этой записи пока не установлена.

<a id="sym-766579"></a>

## VdfIndexedWeightsOperand::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/indexedWeightsOperand.h, строка 225 · prototype

```
VDF_API This VdfIndexedWeightsOperand::operator ==(double x) const
```

Реализация для этой записи пока не установлена.

<a id="sym-766580"></a>

## VdfIndexedWeightsOperand::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/indexedWeightsOperand.h, строка 226 · prototype

```
VDF_API This VdfIndexedWeightsOperand::operator !=(double x) const
```

Реализация для этой записи пока не установлена.

<a id="sym-766581"></a>

## VdfIndexedWeightsOperand::acos

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/indexedWeightsOperand.h, строка 237 · prototype

```
VDF_API This VdfIndexedWeightsOperand::acos() const
```

Реализация для этой записи пока не установлена.

<a id="sym-766582"></a>

## VdfIndexedWeightsOperand::acosh

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/indexedWeightsOperand.h, строка 238 · prototype

```
VDF_API This VdfIndexedWeightsOperand::acosh() const
```

Реализация для этой записи пока не установлена.

<a id="sym-766583"></a>

## VdfIndexedWeightsOperand::asin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/indexedWeightsOperand.h, строка 239 · prototype

```
VDF_API This VdfIndexedWeightsOperand::asin() const
```

Реализация для этой записи пока не установлена.

<a id="sym-766584"></a>

## VdfIndexedWeightsOperand::asinh

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/indexedWeightsOperand.h, строка 240 · prototype

```
VDF_API This VdfIndexedWeightsOperand::asinh() const
```

Реализация для этой записи пока не установлена.

<a id="sym-766585"></a>

## VdfIndexedWeightsOperand::atan

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/indexedWeightsOperand.h, строка 241 · prototype

```
VDF_API This VdfIndexedWeightsOperand::atan() const
```

Реализация для этой записи пока не установлена.

<a id="sym-766586"></a>

## VdfIndexedWeightsOperand::atanh

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/indexedWeightsOperand.h, строка 242 · prototype

```
VDF_API This VdfIndexedWeightsOperand::atanh() const
```

Реализация для этой записи пока не установлена.

<a id="sym-766587"></a>

## VdfIndexedWeightsOperand::atan2

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/indexedWeightsOperand.h, строка 243 · prototype

```
VDF_API This VdfIndexedWeightsOperand::atan2(const This & v) const
```

Реализация для этой записи пока не установлена.

<a id="sym-766588"></a>

## VdfIndexedWeightsOperand::ceil

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/indexedWeightsOperand.h, строка 244 · prototype

```
VDF_API This VdfIndexedWeightsOperand::ceil() const
```

Реализация для этой записи пока не установлена.

<a id="sym-766589"></a>

## VdfIndexedWeightsOperand::cos

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/indexedWeightsOperand.h, строка 245 · prototype

```
VDF_API This VdfIndexedWeightsOperand::cos() const
```

[Одноимённые определения макроса](macros.md#macro-2278)

<a id="sym-766590"></a>

## VdfIndexedWeightsOperand::cosh

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/indexedWeightsOperand.h, строка 246 · prototype

```
VDF_API This VdfIndexedWeightsOperand::cosh() const
```

Реализация для этой записи пока не установлена.

<a id="sym-766591"></a>

## VdfIndexedWeightsOperand::exp

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/indexedWeightsOperand.h, строка 247 · prototype

```
VDF_API This VdfIndexedWeightsOperand::exp() const
```

Реализация для этой записи пока не установлена.

<a id="sym-766592"></a>

## VdfIndexedWeightsOperand::fabs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/indexedWeightsOperand.h, строка 248 · prototype

```
VDF_API This VdfIndexedWeightsOperand::fabs() const
```

[Одноимённые определения макроса](macros.md#macro-2288)

<a id="sym-766593"></a>

## VdfIndexedWeightsOperand::floor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/indexedWeightsOperand.h, строка 249 · prototype

```
VDF_API This VdfIndexedWeightsOperand::floor() const
```

Реализация для этой записи пока не установлена.

<a id="sym-766594"></a>

## VdfIndexedWeightsOperand::fmod

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/indexedWeightsOperand.h, строка 250 · prototype

```
VDF_API This VdfIndexedWeightsOperand::fmod(float denominator) const
```

Реализация для этой записи пока не установлена.

<a id="sym-766595"></a>

## VdfIndexedWeightsOperand::log

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/indexedWeightsOperand.h, строка 251 · prototype

```
VDF_API This VdfIndexedWeightsOperand::log() const
```

Реализация для этой записи пока не установлена.

<a id="sym-766596"></a>

## VdfIndexedWeightsOperand::log10

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/indexedWeightsOperand.h, строка 252 · prototype

```
VDF_API This VdfIndexedWeightsOperand::log10() const
```

[Одноимённые определения макроса](macros.md#macro-2319)

<a id="sym-766597"></a>

## VdfIndexedWeightsOperand::pow

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/indexedWeightsOperand.h, строка 253 · prototype

```
VDF_API This VdfIndexedWeightsOperand::pow(float exponent) const
```

Реализация для этой записи пока не установлена.

<a id="sym-766598"></a>

## VdfIndexedWeightsOperand::sin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/indexedWeightsOperand.h, строка 254 · prototype

```
VDF_API This VdfIndexedWeightsOperand::sin() const
```

[Одноимённые определения макроса](macros.md#macro-2343)

<a id="sym-766599"></a>

## VdfIndexedWeightsOperand::sinh

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/indexedWeightsOperand.h, строка 255 · prototype

```
VDF_API This VdfIndexedWeightsOperand::sinh() const
```

Реализация для этой записи пока не установлена.

<a id="sym-766600"></a>

## VdfIndexedWeightsOperand::sqrt

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/indexedWeightsOperand.h, строка 256 · prototype

```
VDF_API This VdfIndexedWeightsOperand::sqrt() const
```

Реализация для этой записи пока не установлена.

<a id="sym-766601"></a>

## VdfIndexedWeightsOperand::tan

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/indexedWeightsOperand.h, строка 257 · prototype

```
VDF_API This VdfIndexedWeightsOperand::tan() const
```

Реализация для этой записи пока не установлена.

<a id="sym-766602"></a>

## VdfIndexedWeightsOperand::tanh

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/indexedWeightsOperand.h, строка 258 · prototype

```
VDF_API This VdfIndexedWeightsOperand::tanh() const
```

Реализация для этой записи пока не установлена.

<a id="sym-766603"></a>

## VdfIndexedWeightsOperand::min

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/indexedWeightsOperand.h, строка 271 · prototype

```
VDF_API This VdfIndexedWeightsOperand::min(const This & v) const
```

Реализация для этой записи пока не установлена.

<a id="sym-766604"></a>

## VdfIndexedWeightsOperand::max

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/indexedWeightsOperand.h, строка 278 · prototype

```
VDF_API This VdfIndexedWeightsOperand::max(const This & v) const
```

Реализация для этой записи пока не установлена.

<a id="sym-766605"></a>

## VdfIndexedWeightsOperand::min

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/indexedWeightsOperand.h, строка 284 · prototype

```
VDF_API This VdfIndexedWeightsOperand::min(float min) const
```

Реализация для этой записи пока не установлена.

<a id="sym-766606"></a>

## VdfIndexedWeightsOperand::max

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/indexedWeightsOperand.h, строка 290 · prototype

```
VDF_API This VdfIndexedWeightsOperand::max(float max) const
```

Реализация для этой записи пока не установлена.

<a id="sym-766607"></a>

## VdfIndexedWeightsOperand::clamp

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/indexedWeightsOperand.h, строка 296 · prototype

```
VDF_API This VdfIndexedWeightsOperand::clamp(float min,float max) const
```

Реализация для этой записи пока не установлена.

<a id="sym-766608"></a>

## VdfIndexedWeightsOperand::smoothstep

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/indexedWeightsOperand.h, строка 303 · prototype

```
VDF_API This VdfIndexedWeightsOperand::smoothstep(float min,float max,float slope0=0,float slope1=0) const
```

Реализация для этой записи пока не установлена.

<a id="sym-766609"></a>

## VdfIndexedWeightsOperand::smoothramp

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/indexedWeightsOperand.h, строка 311 · prototype

```
VDF_API This VdfIndexedWeightsOperand::smoothramp(float min,float max,float shoulder0,float shoulder1) const
```

Реализация для этой записи пока не установлена.

<a id="sym-766610"></a>

## VdfIndexedWeightsOperand::lerp

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/indexedWeightsOperand.h, строка 319 · prototype

```
VDF_API This VdfIndexedWeightsOperand::lerp(const This & v,float a) const
```

Реализация для этой записи пока не установлена.

<a id="sym-766611"></a>

## VdfIndexedWeightsOperand::lerp

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/indexedWeightsOperand.h, строка 326 · prototype

```
VDF_API This VdfIndexedWeightsOperand::lerp(const This & v,const This & a) const
```

Реализация для этой записи пока не установлена.

<a id="sym-766612"></a>

## VdfIndexedWeightsOperand::HasExternalWeights

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/indexedWeightsOperand.h, строка 336 · function

```
bool VdfIndexedWeightsOperand::HasExternalWeights() const
```

AST · строки 336–338

```
337 Возвращает _externalWeights
```

<a id="sym-766613"></a>

## VdfIndexedWeightsOperand::operator +=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/indexedWeightsOperand.h, строка 350 · prototype

```
VDF_API This & VdfIndexedWeightsOperand::operator +=(const This & v)
```

Реализация для этой записи пока не установлена.

<a id="sym-766614"></a>

## VdfIndexedWeightsOperand::operator -=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/indexedWeightsOperand.h, строка 354 · prototype

```
VDF_API This & VdfIndexedWeightsOperand::operator -=(const This & v)
```

Реализация для этой записи пока не установлена.

<a id="sym-766615"></a>

## VdfIndexedWeightsOperand::operator *=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/indexedWeightsOperand.h, строка 358 · prototype

```
VDF_API This & VdfIndexedWeightsOperand::operator *=(const This & v)
```

Реализация для этой записи пока не установлена.

<a id="sym-766616"></a>

## VdfIndexedWeightsOperand::operator /=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/indexedWeightsOperand.h, строка 362 · prototype

```
VDF_API This & VdfIndexedWeightsOperand::operator /=(const This & v)
```

Реализация для этой записи пока не установлена.

<a id="sym-766617"></a>

## VdfIndexedWeightsOperand::operator +=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/indexedWeightsOperand.h, строка 366 · prototype

```
VDF_API This & VdfIndexedWeightsOperand::operator +=(double s)
```

Реализация для этой записи пока не установлена.

<a id="sym-766618"></a>

## VdfIndexedWeightsOperand::operator -=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/indexedWeightsOperand.h, строка 370 · prototype

```
VDF_API This & VdfIndexedWeightsOperand::operator -=(double s)
```

Реализация для этой записи пока не установлена.

<a id="sym-766619"></a>

## VdfIndexedWeightsOperand::operator *=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/indexedWeightsOperand.h, строка 374 · prototype

```
VDF_API This & VdfIndexedWeightsOperand::operator *=(double s)
```

Реализация для этой записи пока не установлена.

<a id="sym-766620"></a>

## VdfIndexedWeightsOperand::operator /=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/indexedWeightsOperand.h, строка 378 · prototype

```
VDF_API This & VdfIndexedWeightsOperand::operator /=(double s)
```

Реализация для этой записи пока не установлена.

<a id="sym-766621"></a>

## VdfIndexedWeightsOperand::_ApplyFunctionToCopy

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/indexedWeightsOperand.h, строка 393 · prototype

```
This VdfIndexedWeightsOperand::_ApplyFunctionToCopy(ModifyFn modify) const
```

Комментарий исходника

```
Common implementation for math functions.  A new VdfIndexedWeightOperand
is returned having a copy of this object's weights, mutated by calling
\p modify on each weight.  If template parameter \p CheckForMathErrors
is \c true, the result of each call is checked for math errors (as
defined above) and the return object is flagged if present.  This check
is opt-in due to the potential cost; callers should take great care in
the state of this check based on the requirements of \c ModifyFn.

\c ModifyFn should have the effective call signature of a unary function
of type \c float.
```

<a id="sym-766622"></a>

## VdfIndexedWeightsOperand::_CopyExternalWeights

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/indexedWeightsOperand.h, строка 398 · prototype

```
void VdfIndexedWeightsOperand::_CopyExternalWeights()
```

Комментарий исходника

```
Makes a local copy of the external weights (that can be modified).
```

<a id="sym-766623"></a>

## VdfIndexedWeightsOperand::_GetWriteIndices

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/indexedWeightsOperand.h, строка 401 · function

```
std::vector<int> & VdfIndexedWeightsOperand::_GetWriteIndices()
```

Возвращает результат VdfIndexedWeights::_GetWriteIndices без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 401–403

```
402 Возвращает VdfIndexedWeights::_GetWriteIndices()
```

<a id="sym-766624"></a>

## VdfIndexedWeightsOperand::_GetReadIndices

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/indexedWeightsOperand.h, строка 406 · function

```
const std::vector<int> & VdfIndexedWeightsOperand::_GetReadIndices() const
```

Границы Ctags · строки 406–410

```
407 Возвращает _externalWeights ? VdfIndexedWeights::_GetReadIndices(_externalWeights) : VdfIndexedWeights::_GetReadIndices()
```

<a id="sym-766625"></a>

## VdfIndexedWeightsOperand::_GetWriteData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/indexedWeightsOperand.h, строка 413 · function

```
std::vector<float> & VdfIndexedWeightsOperand::_GetWriteData()
```

Возвращает результат VdfIndexedWeights::_GetWriteData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 413–415

```
414 Возвращает VdfIndexedWeights::_GetWriteData()
```

<a id="sym-766626"></a>

## VdfIndexedWeightsOperand::_GetReadData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/indexedWeightsOperand.h, строка 418 · function

```
const std::vector<float> & VdfIndexedWeightsOperand::_GetReadData() const
```

Границы Ctags · строки 418–422

```
419 Возвращает _externalWeights ? VdfIndexedWeights::_GetReadData(_externalWeights) : VdfIndexedWeights::_GetReadData()
```

<a id="sym-766627"></a>

## operator +

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/indexedWeightsOperand.h, строка 446 · prototype

```
VDF_API VdfIndexedWeightsOperand operator +(double,const VdfIndexedWeightsOperand &)
```

Комментарий исходника

```
Declare the \c double arithmetic and comparison free function overloads.
```

<a id="sym-766628"></a>

## operator -

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/indexedWeightsOperand.h, строка 447 · prototype

```
VDF_API VdfIndexedWeightsOperand operator -(double,const VdfIndexedWeightsOperand &)
```

Реализация для этой записи пока не установлена.

<a id="sym-766629"></a>

## operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/indexedWeightsOperand.h, строка 448 · prototype

```
VDF_API VdfIndexedWeightsOperand operator *(double,const VdfIndexedWeightsOperand &)
```

Реализация для этой записи пока не установлена.

<a id="sym-766630"></a>

## operator /

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/indexedWeightsOperand.h, строка 449 · prototype

```
VDF_API VdfIndexedWeightsOperand operator /(double,const VdfIndexedWeightsOperand &)
```

Реализация для этой записи пока не установлена.

<a id="sym-766631"></a>

## operator >

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/indexedWeightsOperand.h, строка 451 · prototype

```
VDF_API VdfIndexedWeightsOperand operator >(double,const VdfIndexedWeightsOperand &)
```

Реализация для этой записи пока не установлена.

<a id="sym-766632"></a>

## operator <

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/indexedWeightsOperand.h, строка 452 · prototype

```
VDF_API VdfIndexedWeightsOperand operator <(double,const VdfIndexedWeightsOperand &)
```

Реализация для этой записи пока не установлена.

<a id="sym-766633"></a>

## operator >=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/indexedWeightsOperand.h, строка 453 · prototype

```
VDF_API VdfIndexedWeightsOperand operator >=(double,const VdfIndexedWeightsOperand &)
```

Реализация для этой записи пока не установлена.

<a id="sym-766634"></a>

## operator <=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/indexedWeightsOperand.h, строка 454 · prototype

```
VDF_API VdfIndexedWeightsOperand operator <=(double,const VdfIndexedWeightsOperand &)
```

Реализация для этой записи пока не установлена.

<a id="sym-766635"></a>

## operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/indexedWeightsOperand.h, строка 455 · prototype

```
VDF_API VdfIndexedWeightsOperand operator ==(double,const VdfIndexedWeightsOperand &)
```

Реализация для этой записи пока не установлена.

<a id="sym-766636"></a>

## operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/indexedWeightsOperand.h, строка 456 · prototype

```
VDF_API VdfIndexedWeightsOperand operator !=(double,const VdfIndexedWeightsOperand &)
```

Реализация для этой записи пока не установлена.

<a id="sym-766637"></a>

## VdfInput::~VdfInput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/input.h, строка 42 · prototype

```
VDF_API VdfInput::~VdfInput()
```

Реализация для этой записи пока не установлена.

<a id="sym-766638"></a>

## VdfInput::VdfInput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/input.h, строка 48 · function

```
VdfInput::VdfInput(VdfNode & owner,int specIndex,const VdfOutput * output=NULL)
```

AST · строки 48–50

```
48 Инициализирует — : _owner(owner), _associatedOutput(output), _specIndex(specIndex)
49 Пустое тело функции.
```

<a id="sym-766639"></a>

## VdfInput::GetConnections

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/input.h, строка 54 · function

```
const VdfConnectionVector & VdfInput::GetConnections() const
```

Границы Ctags · строки 54–54

```
54 Возвращает _connections
```

<a id="sym-766640"></a>

## VdfInput::GetNumConnections

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/input.h, строка 58 · function

```
size_t VdfInput::GetNumConnections() const
```

Возвращает результат _connections.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–60

```
59 Возвращает _connections.size()
```

<a id="sym-766641"></a>

## VdfInput::operator []

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/input.h, строка 64 · function

```
const VdfConnection & VdfInput::operator [](size_t index) const
```

Границы Ctags · строки 64–66

```
65 Возвращает *_connections[index]
```

<a id="sym-766642"></a>

## VdfInput::GetNonConstConnection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/input.h, строка 70 · function

```
VdfConnection & VdfInput::GetNonConstConnection(size_t index) const
```

Границы Ctags · строки 70–72

```
71 Возвращает *_connections[index]
```

<a id="sym-766643"></a>

## VdfInput::GetSpec

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/input.h, строка 77 · prototype

```
VDF_API const VdfInputSpec & VdfInput::GetSpec() const
```

Реализация для этой записи пока не установлена.

<a id="sym-766644"></a>

## VdfInput::GetAssociatedOutput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/input.h, строка 82 · function

```
const VdfOutput * VdfInput::GetAssociatedOutput() const
```

AST · строки 82–82

```
82 Возвращает _associatedOutput
```

<a id="sym-766645"></a>

## VdfInput::GetNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/input.h, строка 86 · function

```
const VdfNode & VdfInput::GetNode() const
```

Границы Ctags · строки 86–86

```
86 Возвращает _owner
```

<a id="sym-766646"></a>

## VdfInput::GetNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/input.h, строка 90 · function

```
VdfNode & VdfInput::GetNode()
```

Границы Ctags · строки 90–90

```
90 Возвращает _owner
```

<a id="sym-766647"></a>

## VdfInput::GetName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/input.h, строка 94 · function

```
const TfToken & VdfInput::GetName() const
```

Границы Ctags · строки 94–96

```
95 Возвращает GetSpec().GetName()
```

<a id="sym-766648"></a>

## VdfInput::GetDebugName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/input.h, строка 101 · prototype

```
VDF_API std::string VdfInput::GetDebugName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-766649"></a>

## VdfInput::_GetSpecIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/input.h, строка 116 · function

```
int VdfInput::_GetSpecIndex() const
```

AST · строки 116–118

```
117 Возвращает _specIndex
```

<a id="sym-766650"></a>

## VdfInput::_AddConnection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/input.h, строка 126 · prototype

```
VdfConnection * VdfInput::_AddConnection(VdfOutput & output,const VdfMask & mask,int atIndex)
```

Комментарий исходника

```
Adds a connection to \p output with the given \p mask at index
\p atIndex.

If \p atIndex is VdfNetwork::AppendConnection the connection will be
added at the end.
```

<a id="sym-766651"></a>

## VdfInput::_RemoveConnection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/input.h, строка 132 · prototype

```
void VdfInput::_RemoveConnection(VdfConnection * connection)
```

Комментарий исходника

```
Removes \p connection from this input.
```

<a id="sym-766652"></a>

## VdfInput::_ReorderInputConnections

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/input.h, строка 142 · prototype

```
void VdfInput::_ReorderInputConnections(const TfSpan<const VdfConnectionVector::size_type> & newToOldIndices)
```

Комментарий исходника

```
Rorders all connections according to the mapping defined by \p
newToOldIndices.

For each index `i`, `newToOldIndices[i]` is the old connection index and
`i` is the desired new connection index. The number of indices given
must be the same as the number of input connections, each index must be
a valid connection index, and the indices must be unique.
```

<a id="sym-766653"></a>

## VdfInputAndOutputSpecs::VdfInputAndOutputSpecs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/inputAndOutputSpecs.h, строка 29 · prototype

```
VDF_API VdfInputAndOutputSpecs::VdfInputAndOutputSpecs(const VdfInputSpecs & inputSpecs,const VdfOutputSpecs & outputSpecs)
```

Реализация для этой записи пока не установлена.

<a id="sym-766654"></a>

## VdfInputAndOutputSpecs::VdfInputAndOutputSpecs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/inputAndOutputSpecs.h, строка 33 · prototype

```
VdfInputAndOutputSpecs::VdfInputAndOutputSpecs(const VdfInputAndOutputSpecs &)
```

Явное объявление · строки 33–33

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-766655"></a>

## VdfInputAndOutputSpecs::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/inputAndOutputSpecs.h, строка 34 · prototype

```
VdfInputAndOutputSpecs & VdfInputAndOutputSpecs::operator =(const VdfInputAndOutputSpecs &)
```

Явное объявление · строки 34–34

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-766656"></a>

## VdfInputAndOutputSpecs::VdfInputAndOutputSpecs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/inputAndOutputSpecs.h, строка 37 · prototype

```
VDF_API VdfInputAndOutputSpecs::VdfInputAndOutputSpecs(VdfInputAndOutputSpecs &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-766657"></a>

## VdfInputAndOutputSpecs::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/inputAndOutputSpecs.h, строка 40 · prototype

```
VDF_API VdfInputAndOutputSpecs & VdfInputAndOutputSpecs::operator =(VdfInputAndOutputSpecs &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-766658"></a>

## VdfInputAndOutputSpecs::GetInputSpecs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/inputAndOutputSpecs.h, строка 44 · function

```
const VdfInputSpecs & VdfInputAndOutputSpecs::GetInputSpecs() const
```

Границы Ctags · строки 44–44

```
44 Возвращает _inputSpecs
```

<a id="sym-766659"></a>

## VdfInputAndOutputSpecs::GetOutputSpecs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/inputAndOutputSpecs.h, строка 48 · function

```
const VdfOutputSpecs & VdfInputAndOutputSpecs::GetOutputSpecs() const
```

Границы Ctags · строки 48–48

```
48 Возвращает _outputSpecs
```

<a id="sym-766660"></a>

## VdfInputAndOutputSpecs::AppendInputSpecs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/inputAndOutputSpecs.h, строка 52 · function

```
void VdfInputAndOutputSpecs::AppendInputSpecs(const VdfInputSpecs & inputSpecs)
```

Передаёт управление _inputSpecs.Append с аргументами inputSpecs. Сам вызов записан как отдельная инструкция.

AST · строки 52–54

```
53 Вызывает _inputSpecs.Append(inputSpecs)
```

<a id="sym-766661"></a>

## VdfInputAndOutputSpecs::AppendOutputSpecs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/inputAndOutputSpecs.h, строка 58 · function

```
void VdfInputAndOutputSpecs::AppendOutputSpecs(const VdfOutputSpecs & outputSpecs)
```

Передаёт управление _outputSpecs.Append с аргументами outputSpecs. Сам вызов записан как отдельная инструкция.

AST · строки 58–60

```
59 Вызывает _outputSpecs.Append(outputSpecs)
```

<a id="sym-766662"></a>

## VdfInputAndOutputSpecs::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/inputAndOutputSpecs.h, строка 65 · prototype

```
VDF_API bool VdfInputAndOutputSpecs::operator ==(const VdfInputAndOutputSpecs & rhs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-766663"></a>

## VdfInputAndOutputSpecs::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/inputAndOutputSpecs.h, строка 69 · function

```
bool VdfInputAndOutputSpecs::operator !=(const VdfInputAndOutputSpecs & rhs) const
```

AST · строки 69–71

```
70 Возвращает !(*this == rhs)
```

<a id="sym-766664"></a>

## VdfInputAndOutputSpecs::GetHash

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/inputAndOutputSpecs.h, строка 76 · prototype

```
VDF_API size_t VdfInputAndOutputSpecs::GetHash() const
```

Реализация для этой записи пока не установлена.

<a id="sym-766665"></a>

## VdfInputSpec::New

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/inputSpec.h, строка 41 · function

```
VdfInputSpec * VdfInputSpec::New(const TfToken & inName,const TfToken & outName,Access access,bool prerequisite)
```

AST · строки 41–49

```
47 Возвращает new VdfInputSpec( TfType::Find<T>(), inName, outName, access, prerequisite)
```

<a id="sym-766666"></a>

## VdfInputSpec::New

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/inputSpec.h, строка 51 · function

```
VdfInputSpec * VdfInputSpec::New(TfType type,const TfToken & inName,const TfToken & outName,Access access,bool prerequisite)
```

AST · строки 51–59

```
58 Возвращает new VdfInputSpec(type, inName, outName, access, prerequisite)
```

<a id="sym-766667"></a>

## VdfInputSpec::~VdfInputSpec

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/inputSpec.h, строка 62 · prototype

```
VDF_API VdfInputSpec::~VdfInputSpec()
```

Реализация для этой записи пока не установлена.

<a id="sym-766668"></a>

## VdfInputSpec::GetType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/inputSpec.h, строка 65 · function

```
TfType VdfInputSpec::GetType() const
```

AST · строки 65–65

```
65 Возвращает _type
```

<a id="sym-766669"></a>

## VdfInputSpec::GetName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/inputSpec.h, строка 68 · function

```
const TfToken & VdfInputSpec::GetName() const
```

Границы Ctags · строки 68–68

```
68 Возвращает _name
```

<a id="sym-766670"></a>

## VdfInputSpec::GetTypeName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/inputSpec.h, строка 72 · prototype

```
VDF_API std::string VdfInputSpec::GetTypeName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-766671"></a>

## VdfInputSpec::GetAccess

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/inputSpec.h, строка 75 · function

```
const Access & VdfInputSpec::GetAccess() const
```

Границы Ctags · строки 75–75

```
75 Возвращает _access
```

<a id="sym-766672"></a>

## VdfInputSpec::TypeMatches

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/inputSpec.h, строка 80 · prototype

```
VDF_API bool VdfInputSpec::TypeMatches(const VdfOutputSpec & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-766673"></a>

## VdfInputSpec::GetAssociatedOutputName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/inputSpec.h, строка 85 · function

```
const TfToken & VdfInputSpec::GetAssociatedOutputName() const
```

Границы Ctags · строки 85–87

```
86 Возвращает _associatedOutputName
```

<a id="sym-766674"></a>

## VdfInputSpec::IsPrerequisite

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/inputSpec.h, строка 96 · function

```
bool VdfInputSpec::IsPrerequisite() const
```

AST · строки 96–96

```
96 Возвращает _prerequisite
```

<a id="sym-766675"></a>

## VdfInputSpec::GetHash

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/inputSpec.h, строка 100 · prototype

```
VDF_API size_t VdfInputSpec::GetHash() const
```

Реализация для этой записи пока не установлена.

<a id="sym-766676"></a>

## VdfInputSpec::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/inputSpec.h, строка 104 · function

```
bool VdfInputSpec::operator ==(const VdfInputSpec & rhs) const
```

AST · строки 104–110

```
105 Возвращает _type == rhs._type && _name == rhs._name && _associatedOutputName == rhs._associatedOutputName && _access == rhs._access && _prerequisite == rhs._prerequisite
```

<a id="sym-766677"></a>

## VdfInputSpec::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/inputSpec.h, строка 111 · function

```
bool VdfInputSpec::operator !=(const VdfInputSpec & rhs) const
```

AST · строки 111–113

```
112 Возвращает !(*this == rhs)
```

<a id="sym-766678"></a>

## VdfInputSpec::VdfInputSpec

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/inputSpec.h, строка 116 · function

```
VdfInputSpec::VdfInputSpec(TfType type,const TfToken & inName,const TfToken & outName,Access access,bool prerequisite)
```

AST · строки 116–127

```
122 Инициализирует — : _type(type), _name(inName), _associatedOutputName(outName), _access(access), _prerequisite(prerequisite)
127 Пустое тело функции.
```

<a id="sym-766679"></a>

## VdfInputValuesPointer::VdfInputValuesPointer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/inputValuesPointer.h, строка 85 · prototype

```
VdfInputValuesPointer::VdfInputValuesPointer(const VdfContext & context,const TfToken & inputName)
```

[Разбор связанной реализации](symbols-0767.md#sym-766687)

Комментарий исходника

```
Construct a new instance of this class with access to the input values
provided by the input named \p inputName. If the data provided by \p
inputName is not contiguous in memory, the constructor will make a copy
of the input values.
```

<a id="sym-766680"></a>

## VdfInputValuesPointer::~VdfInputValuesPointer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/inputValuesPointer.h, строка 89 · prototype

```
VdfInputValuesPointer::~VdfInputValuesPointer()
```

[Разбор связанной реализации](symbols-0767.md#sym-766689)

Комментарий исходника

```
Destructor.
```

<a id="sym-766681"></a>

## VdfInputValuesPointer::GetData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/inputValuesPointer.h, строка 95 · function

```
const T * VdfInputValuesPointer::GetData() const
```

AST · строки 95–97

```
96 Возвращает _data
```

<a id="sym-766682"></a>

## VdfInputValuesPointer::GetSize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/inputValuesPointer.h, строка 101 · function

```
size_t VdfInputValuesPointer::GetSize() const
```

AST · строки 101–103

```
102 Возвращает _size
```

<a id="sym-766683"></a>

## VdfInputValuesPointer::operator TfSpan<const T>

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/inputValuesPointer.h, строка 111 · function

```
VdfInputValuesPointer::operator TfSpan<const T>() const
```

Границы Ctags · строки 111–113

```
112 Возвращает TfSpan<const T>(GetData(), GetSize())
```

<a id="sym-766684"></a>

## VdfInputValuesPointer::VdfInputValuesPointer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/inputValuesPointer.h, строка 118 · prototype

```
VdfInputValuesPointer::VdfInputValuesPointer(const VdfInputValuesPointer &)
```

Явное объявление · строки 118–118

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-766685"></a>

## VdfInputValuesPointer::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/inputValuesPointer.h, строка 119 · prototype

```
VdfInputValuesPointer & VdfInputValuesPointer::operator =(const VdfInputValuesPointer &)
```

Явное объявление · строки 119–119

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-766686"></a>

## VdfInputValuesPointer::_CopyInputValues

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/inputValuesPointer.h, строка 122 · prototype

```
void VdfInputValuesPointer::_CopyInputValues(const VdfContext & context,const TfToken & inputName)
```

[Разбор связанной реализации](symbols-0767.md#sym-766688)

Комментарий исходника

```
Make a copy of the input values.
```

<a id="sym-766687"></a>

## VdfInputValuesPointer::VdfInputValuesPointer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/inputValuesPointer.h, строка 138 · function

```
VdfInputValuesPointer::VdfInputValuesPointer(const VdfContext & context,const TfToken & inputName)
```

AST · строки 138–187

```
140 Инициализирует — : _data(nullptr), _size(0), _isCopy(false)
146 Объявляет — const VdfInput * const input = _GetNode(context).GetInput(inputName);
149 Если (!input || input->GetNumConnections() == 0)
150   Завершает вызов без значения
156 Если (input->GetNumConnections() == 1)
157   Объявляет — const VdfConnection &connection = (*input)[0];
158   Объявляет — const VdfMask &mask = connection.GetMask();
161   Если (mask.IsAllZeros())
162     Завершает вызов без значения
167   Если (mask.IsContiguous())
168     Если (const VdfVector * const v = _GetInputValue(context, connection, mask))
170       Объявляет — const VdfVector::ReadAccessor<T> a = v->GetReadAccessor<T>();
174       Если (!a.IsEmpty())
175         Записывает в _size значение a.IsBoxed() ? a.GetNumValues() : mask.GetNumSet()
176         Записывает в _data значение &a[mask.GetFirstSet()]
179     Завершает вызов без значения
186 Вызывает _CopyInputValues(context, inputName)
```

<a id="sym-766688"></a>

## VdfInputValuesPointer::_CopyInputValues

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/inputValuesPointer.h, строка 191 · function

```
void VdfInputValuesPointer::_CopyInputValues(const VdfContext & context,const TfToken & inputName)
```

AST · строки 191–214

```
195 Вызывает TRACE_FUNCTION()
198 Объявляет — VdfReadIterator<T> it(context, inputName);
202 Записывает в _isCopy значение true
203 Записывает в _size значение it.ComputeSize()
204 Объявляет — T *copy = new T[_size];
208 Цикл — for (size_t i = 0; !it.IsAtEnd(); ++i, ++it)
209   Записывает в copy[i] значение *it
213 Записывает в _data значение copy
```

<a id="sym-766689"></a>

## VdfInputValuesPointer::~VdfInputValuesPointer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/inputValuesPointer.h, строка 217 · function

```
VdfInputValuesPointer::~VdfInputValuesPointer()
```

AST · строки 217–223

```
220 Если (_isCopy)
221   Операция — delete[] _data
```

<a id="sym-766690"></a>

## Vdf_InputVectorBase::GetSize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/inputVector.h, строка 33 · function

```
size_t Vdf_InputVectorBase::GetSize() const
```

Возвращает результат _values.GetSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–35

```
34 Возвращает _values.GetSize()
```

<a id="sym-766691"></a>

## Vdf_InputVectorBase::Compute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/inputVector.h, строка 41 · prototype

```
VDF_API void Vdf_InputVectorBase::Compute(const VdfContext & context) const
```

Реализация для этой записи пока не установлена.

<a id="sym-766692"></a>

## Vdf_InputVectorBase::GetMemoryUsage

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/inputVector.h, строка 46 · prototype

```
VDF_API size_t Vdf_InputVectorBase::GetMemoryUsage() const
```

Реализация для этой записи пока не установлена.

<a id="sym-766693"></a>

## Vdf_InputVectorBase::Vdf_InputVectorBase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/inputVector.h, строка 50 · prototype

```
VDF_API Vdf_InputVectorBase::Vdf_InputVectorBase(VdfNetwork * network,const VdfOutputSpecs & outputSpecs,VdfVector && values)
```

Реализация для этой записи пока не установлена.

<a id="sym-766694"></a>

## Vdf_InputVectorBase::~Vdf_InputVectorBase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/inputVector.h, строка 56 · prototype

```
VDF_API Vdf_InputVectorBase::~Vdf_InputVectorBase()
```

Реализация для этой записи пока не установлена.

<a id="sym-766695"></a>

## VdfInputVector::VdfInputVector

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/inputVector.h, строка 71 · function

```
VdfInputVector::VdfInputVector(VdfNetwork * network,size_t n)
```

AST · строки 71–78

```
71 Инициализирует — : Vdf_InputVectorBase( network, VdfOutputSpecs() .Connector<T>(VdfTokens->out), VdfTypedVector<T>::CreateWithSize(n))
77 Пустое тело функции.
```

<a id="sym-766696"></a>

## VdfInputVector::SetValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/inputVector.h, строка 82 · function

```
void VdfInputVector::SetValue(size_t index,const T & val)
```

AST · строки 82–89

```
84 Если (!TF_VERIFY(index >= 0 && index < _values.GetSize()))
85   Завершает вызов без значения
87 Объявляет — VdfVector::ReadWriteAccessor<T> a = _values.GetReadWriteAccessor<T>();
88 Записывает в a[index] значение val
```

<a id="sym-766697"></a>

## VdfInputVector::IsValueEqual

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/inputVector.h, строка 93 · function

```
bool VdfInputVector::IsValueEqual(size_t index,const T & val) const
```

AST · строки 93–99

```
95 Если (const T *v = GetValue(index))
96   Возвращает *v == val
98 Возвращает false
```

<a id="sym-766698"></a>

## VdfInputVector::GetValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/inputVector.h, строка 104 · function

```
const T * VdfInputVector::GetValue(size_t index) const
```

AST · строки 104–111

```
106 Если (!TF_VERIFY(index >= 0 && index < _values.GetSize()))
107   Возвращает nullptr
109 Объявляет — const VdfVector::ReadAccessor<T> a = _values.GetReadAccessor<T>();
110 Возвращает &a[index]
```

<a id="sym-766699"></a>

## VdfInputVector::_IsDerivedEqual

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/inputVector.h, строка 122 · function

```
bool VdfInputVector::_IsDerivedEqual(const VdfNode & rhs) const
```

AST · строки 122–128

```
124 Если (const This *other = dynamic_cast<const This *>(&rhs))
125   Возвращает _ValuesAreEqual(other)
127 Возвращает false
```

<a id="sym-766700"></a>

## VdfInputVector::_ValuesAreEqual

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/inputVector.h, строка 136 · function

```
bool VdfInputVector::_ValuesAreEqual(const This * rhs) const
```

AST · строки 136–153

```
138 Объявляет — const size_t size = _values.GetSize();
139 Если (size == rhs->_values.GetSize())
140   Объявляет — const VdfVector::ReadAccessor<T> a = _values.GetReadAccessor<T>();
142   Объявляет — const VdfVector &rhsValues = rhs->_values;
143   Объявляет — const VdfVector::ReadAccessor<T> b = rhsValues.GetReadAccessor<T>();
145   Цикл — for (size_t i = 0; i < size; ++i)
146     Если (a[i] != b[i])
147       Возвращает false
150   Возвращает true
152 Возвращает false
```

<a id="sym-766701"></a>

## VdfEmptyInputVector::VdfEmptyInputVector

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/inputVector.h, строка 164 · prototype

```
VDF_API VdfEmptyInputVector::VdfEmptyInputVector(VdfNetwork * network,const TfType & type)
```

Реализация для этой записи пока не установлена.

<a id="sym-766702"></a>

## VdfEmptyInputVector::~VdfEmptyInputVector

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/inputVector.h, строка 171 · prototype

```
VDF_API VdfEmptyInputVector::~VdfEmptyInputVector()
```

Реализация для этой записи пока не установлена.

<a id="sym-766703"></a>

## VdfEmptyInputVector::_IsDerivedEqual

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/inputVector.h, строка 176 · prototype

```
VDF_API bool VdfEmptyInputVector::_IsDerivedEqual(const VdfNode & rhs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-766704"></a>

## VdfInputVector::~VdfInputVector

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/inputVector.h, строка 182 · prototype

```
VdfInputVector::~VdfInputVector()
```

Явное объявление · строки 182–182

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-766705"></a>

## VdfIsolatedSubnetwork::VdfIsolatedSubnetwork

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/isolatedSubnetwork.h, строка 51 · prototype

```
VdfIsolatedSubnetwork::VdfIsolatedSubnetwork(const VdfIsolatedSubnetwork &)
```

Явное объявление · строки 51–51

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-766706"></a>

## VdfIsolatedSubnetwork::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/isolatedSubnetwork.h, строка 52 · prototype

```
VdfIsolatedSubnetwork & VdfIsolatedSubnetwork::operator =(const VdfIsolatedSubnetwork &)
```

Явное объявление · строки 52–52

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-766707"></a>

## VdfIsolatedSubnetwork::~VdfIsolatedSubnetwork

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/isolatedSubnetwork.h, строка 55 · prototype

```
VDF_API VdfIsolatedSubnetwork::~VdfIsolatedSubnetwork()
```

Реализация для этой записи пока не установлена.

<a id="sym-766708"></a>

## VdfIsolatedSubnetwork::IsolateBranch

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/isolatedSubnetwork.h, строка 78 · prototype

```
VDF_API std::unique_ptr<VdfIsolatedSubnetwork> VdfIsolatedSubnetwork::IsolateBranch(VdfConnection * connection,EditFilter canDelete)
```

Реализация для этой записи пока не установлена.

<a id="sym-766709"></a>

## VdfIsolatedSubnetwork::IsolateBranch

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/isolatedSubnetwork.h, строка 97 · prototype

```
VDF_API std::unique_ptr<VdfIsolatedSubnetwork> VdfIsolatedSubnetwork::IsolateBranch(VdfNode * node,EditFilter canDelete)
```

Реализация для этой записи пока не установлена.

<a id="sym-766710"></a>

## VdfIsolatedSubnetwork::New

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/isolatedSubnetwork.h, строка 107 · prototype

```
VDF_API std::unique_ptr<VdfIsolatedSubnetwork> VdfIsolatedSubnetwork::New(VdfNetwork * network)
```

Реализация для этой записи пока не установлена.

<a id="sym-766711"></a>

## VdfIsolatedSubnetwork::AddIsolatedBranch

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/isolatedSubnetwork.h, строка 122 · prototype

```
VDF_API bool VdfIsolatedSubnetwork::AddIsolatedBranch(VdfConnection * connection,EditFilter canDelete)
```

Реализация для этой записи пока не установлена.

<a id="sym-766712"></a>

## VdfIsolatedSubnetwork::AddIsolatedBranch

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/isolatedSubnetwork.h, строка 142 · prototype

```
VDF_API bool VdfIsolatedSubnetwork::AddIsolatedBranch(VdfNode * node,EditFilter canDelete)
```

Реализация для этой записи пока не установлена.

<a id="sym-766713"></a>

## VdfIsolatedSubnetwork::RemoveIsolatedObjectsFromNetwork

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/isolatedSubnetwork.h, строка 151 · prototype

```
VDF_API void VdfIsolatedSubnetwork::RemoveIsolatedObjectsFromNetwork()
```

Реализация для этой записи пока не установлена.

<a id="sym-766714"></a>

## VdfIsolatedSubnetwork::GetIsolatedNodes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/isolatedSubnetwork.h, строка 154 · function

```
const std::vector<VdfNode * > & VdfIsolatedSubnetwork::GetIsolatedNodes() const
```

Границы Ctags · строки 154–156

```
155 Возвращает _nodes
```

<a id="sym-766715"></a>

## VdfIsolatedSubnetwork::GetIsolatedConnections

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/isolatedSubnetwork.h, строка 159 · function

```
const ConnectionSet & VdfIsolatedSubnetwork::GetIsolatedConnections() const
```

Границы Ctags · строки 159–161

```
160 Возвращает _connections
```

<a id="sym-766716"></a>

## VdfIsolatedSubnetwork::VdfIsolatedSubnetwork

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/isolatedSubnetwork.h, строка 164 · prototype

```
VdfIsolatedSubnetwork::VdfIsolatedSubnetwork(VdfNetwork * network)
```

Реализация для этой записи пока не установлена.

<a id="sym-766717"></a>

## VdfIsolatedSubnetwork::_CanTraverse

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/isolatedSubnetwork.h, строка 167 · prototype

```
bool VdfIsolatedSubnetwork::_CanTraverse(const VdfNode & sourceNode,EditFilter canDelete)
```

Комментарий исходника

```
Helper that checks if we can traverse past \p sourceNode.
```

<a id="sym-766718"></a>

## VdfIsolatedSubnetwork::_TraverseBranch

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/isolatedSubnetwork.h, строка 172 · prototype

```
void VdfIsolatedSubnetwork::_TraverseBranch(VdfConnection * connection,EditFilter canDelete)
```

Комментарий исходника

```
Helper that traverses a branch.
```

<a id="sym-766719"></a>

## VdfIterator::~VdfIterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/iterator.h, строка 41 · prototype

```
VdfIterator::~VdfIterator()
```

Явное объявление · строки 41–41

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-766720"></a>

## VdfIterator::_GetNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/iterator.h, строка 45 · function

```
const VdfNode & VdfIterator::_GetNode(const VdfContext & context) const
```

Возвращает результат context._GetNode без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 45–47

```
46 Возвращает context._GetNode()
```

<a id="sym-766721"></a>

## VdfIterator::_GetExecutor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/iterator.h, строка 51 · function

```
const VdfExecutorInterface & VdfIterator::_GetExecutor(const VdfContext & context) const
```

Возвращает результат context._GetExecutor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 51–53

```
52 Возвращает context._GetExecutor()
```

<a id="sym-766722"></a>

## VdfIterator::_GetInputValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/iterator.h, строка 60 · prototype

```
VDF_API const VdfVector * VdfIterator::_GetInputValue(const VdfContext & context,const VdfConnection & connection,const VdfMask & mask) const
```

Реализация для этой записи пока не установлена.

<a id="sym-766723"></a>

## VdfIterator::_GetRequiredInputValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/iterator.h, строка 69 · prototype

```
VDF_API const VdfVector & VdfIterator::_GetRequiredInputValue(const VdfContext & context,const VdfConnection & connection,const VdfMask & mask) const
```

Реализация для этой записи пока не установлена.

<a id="sym-766724"></a>

## VdfIterator::_GetRequiredOutputForWriting

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/iterator.h, строка 81 · prototype

```
VDF_API const VdfOutput * VdfIterator::_GetRequiredOutputForWriting(const VdfContext & context,const TfToken & name) const
```

Реализация для этой записи пока не установлена.

<a id="sym-766725"></a>

## VdfIterator::_GetOutputValueForWriting

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/iterator.h, строка 91 · prototype

```
VDF_API VdfVector * VdfIterator::_GetOutputValueForWriting(const VdfContext & context,const VdfOutput & output) const
```

Реализация для этой записи пока не установлена.

<a id="sym-766726"></a>

## VdfIterator::_GetOutputMasks

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/iterator.h, строка 106 · prototype

```
VDF_API bool VdfIterator::_GetOutputMasks(const VdfContext & context,const VdfOutput & output,const VdfMask ** requestMask,const VdfMask ** affectsMask) const
```

Реализация для этой записи пока не установлена.

<a id="sym-766727"></a>

## VdfIterator::_IsRequiredInput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/iterator.h, строка 117 · prototype

```
VDF_API bool VdfIterator::_IsRequiredInput(const VdfContext & context,const VdfConnection & connection) const
```

Реализация для этой записи пока не установлена.

<a id="sym-766728"></a>

## VdfIterator::_GetRequestMask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/iterator.h, строка 125 · prototype

```
VDF_API const VdfMask * VdfIterator::_GetRequestMask(const VdfContext & context,const VdfOutput & output) const
```

Реализация для этой записи пока не установлена.

<a id="sym-766729"></a>

## VdfIterator::_ForEachScheduledOutput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/iterator.h, строка 133 · prototype

```
VDF_API void VdfIterator::_ForEachScheduledOutput(const VdfContext & context,const VdfNode & node,const VdfScheduledOutputCallback & callback) const
```

Реализация для этой записи пока не установлена.

<a id="sym-766730"></a>

## VdfIteratorRange::VdfIteratorRange

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/iteratorRange.h, строка 46 · function

```
VdfIteratorRange::VdfIteratorRange(Args &&...args)
```

AST · строки 46–50

```
46 Инициализирует — : _begin(std::forward<Args>(args)...), _end(_begin)
49 Вызывает _end.AdvanceToEnd()
```

<a id="sym-766731"></a>

## VdfIteratorRange::VdfIteratorRange

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/iteratorRange.h, строка 54 · function

```
VdfIteratorRange::VdfIteratorRange(Iterator begin,Iterator end)
```

AST · строки 54–54

```
54 Инициализирует — : _begin(begin), _end(end)
54 Пустое тело функции.
```

<a id="sym-766732"></a>

## VdfIteratorRange::begin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/iteratorRange.h, строка 58 · function

```
Iterator VdfIteratorRange::begin() const
```

AST · строки 58–60

```
59 Возвращает _begin
```

<a id="sym-766733"></a>

## VdfIteratorRange::end

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/iteratorRange.h, строка 64 · function

```
Iterator VdfIteratorRange::end() const
```

AST · строки 64–66

```
65 Возвращает _end
```

<a id="sym-766734"></a>

## VdfIteratorRange::IsEmpty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/iteratorRange.h, строка 70 · function

```
bool VdfIteratorRange::IsEmpty() const
```

Результат определяет оператор == для левого операнда _begin и правого операнда _end.

AST · строки 70–72

```
71 Возвращает _begin == _end
```

<a id="sym-766735"></a>

## VdfLRUCache::VdfLRUCache

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/lruCache.h, строка 31 · prototype

```
VdfLRUCache::VdfLRUCache(const VdfLRUCache &)
```

Явное объявление · строки 31–31

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-766736"></a>

## VdfLRUCache::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/lruCache.h, строка 32 · prototype

```
VdfLRUCache & VdfLRUCache::operator =(const VdfLRUCache &)
```

Явное объявление · строки 32–32

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-766737"></a>

## VdfLRUCache::VdfLRUCache

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/lruCache.h, строка 35 · prototype

```
VdfLRUCache::VdfLRUCache(VdfLRUCache &&)
```

Явное объявление · строки 35–35

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-766738"></a>

## VdfLRUCache::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/lruCache.h, строка 36 · prototype

```
VdfLRUCache & VdfLRUCache::operator =(VdfLRUCache &&)
```

Явное объявление · строки 36–36

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-766739"></a>

## VdfLRUCache::VdfLRUCache

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/lruCache.h, строка 40 · function

```
VdfLRUCache::VdfLRUCache(size_t capacity)
```

AST · строки 40–40

```
40 Инициализирует — : _capacity(capacity)
40 Пустое тело функции.
```

<a id="sym-766740"></a>

## VdfLRUCache::Lookup

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/lruCache.h, строка 51 · prototype

```
bool VdfLRUCache::Lookup(const Key & key,Value ** value)
```

[Разбор связанной реализации](symbols-0767.md#sym-766743)

Комментарий исходника

```
Performs a lookup into the cache and returns \c true if the cache
contains an entry for the given \p key. If the cache does not contain
and entry for \p key, a new entry will be constructed as long as the
cache is below capacity. If the cache has reached capacity an existing
entry will be repurposed for \p key. In this case, \p value will point
at the evicted entry. and the client will be resonpsible for resetting
\p value. In all cases, \p value will always point at a valid instance
of \p Value.
```

<a id="sym-766741"></a>

## VdfLRUCache::Clear

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/lruCache.h, строка 55 · prototype

```
void VdfLRUCache::Clear()
```

[Разбор связанной реализации](symbols-0767.md#sym-766744)

Комментарий исходника

```
Removes all entries from the cache.
```

<a id="sym-766742"></a>

## VdfLRUCache::_Entry::_Entry

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/lruCache.h, строка 61 · function

```
VdfLRUCache::_Entry::_Entry(size_t h,const Key & k)
```

AST · строки 61–61

```
61 Инициализирует — : hash(h), key(k)
61 Пустое тело функции.
```

<a id="sym-766743"></a>

## VdfLRUCache::Lookup

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/lruCache.h, строка 81 · function

```
bool VdfLRUCache::Lookup(const Key & key,Value ** value)
```

AST · строки 81–122

```
85 Объявляет — const size_t hash = Hash()(key);
88 Объявляет — typename _List::iterator it = _list.begin();
89 Цикл — for (; it != _list.end(); ++it)
91   Если (it->hash == hash && it->key == key)
95     Если (it != _list.begin())
96       Вызывает _list.splice(_list.begin(), _list, it)
100     Записывает в *value значение &it->value
101     Возвращает true
107 Если (_list.size() < _capacity)
108   Вызывает _list.emplace_front(hash, key)
113 Иначе
114   Вызывает _list.splice(_list.begin(), _list, --_list.end())
115   Записывает в _list.front().hash значение hash
116   Записывает в _list.front().key значение key
120 Записывает в *value значение &_list.front().value
121 Возвращает false
```

<a id="sym-766744"></a>

## VdfLRUCache::Clear

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/lruCache.h, строка 126 · function

```
void VdfLRUCache::Clear()
```

Передаёт управление _list.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 126–129

```
128 Вызывает _list.clear()
```

<a id="sym-766745"></a>

## VdfMask::VdfMask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/mask.h, строка 47 · function

```
VdfMask::VdfMask()
```

AST · строки 47–47

```
47 Пустое тело функции.
```

<a id="sym-766746"></a>

## VdfMask::VdfMask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/mask.h, строка 51 · function

```
VdfMask::VdfMask(size_t size)
```

AST · строки 51–59

```
56 Если (size != 0)
57   Записывает в _bits значение _FindOrInsert(VdfMask::Bits(size))
```

<a id="sym-766747"></a>

## VdfMask::VdfMask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/mask.h, строка 63 · function

```
VdfMask::VdfMask(VdfMask::Bits const & bits)
```

AST · строки 63–78

```
67 Если (bits.GetSize() == 1 && bits.AreAllSet())
68   Записывает в *this значение _GetAllOnes1()
75 Иначе
75   Если (bits.GetSize() != 0)
76     Записывает в _bits значение _FindOrInsert(bits)
```

<a id="sym-766748"></a>

## VdfMask::VdfMask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/mask.h, строка 85 · function

```
VdfMask::VdfMask(VdfMask::Bits && bits)
```

AST · строки 85–89

```
86 Если (bits.GetSize() != 0)
87   Записывает в _bits значение _FindOrEmplace(std::move(bits))
```

<a id="sym-766749"></a>

## VdfMask::Swap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/mask.h, строка 93 · function

```
void VdfMask::Swap(VdfMask & rhs)
```

Передаёт управление _bits.swap с аргументами rhs._bits. Сам вызов записан как отдельная инструкция.

AST · строки 93–95

```
94 Вызывает _bits.swap(rhs._bits)
```

<a id="sym-766750"></a>

## swap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/mask.h, строка 99 · function

```
void swap(VdfMask & lhs,VdfMask & rhs)
```

Передаёт управление lhs.Swap с аргументами rhs. Сам вызов записан как отдельная инструкция.

AST · строки 99–101

```
100 Вызывает lhs.Swap(rhs)
```

<a id="sym-766751"></a>

## VdfMask::SetAll

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/mask.h, строка 105 · function

```
void VdfMask::SetAll()
```

AST · строки 105–113

```
106 Если (!_bits)
107   Завершает вызов без значения
110 Объявляет — VdfMask::Bits bits(_bits->Get().GetSize());
111 Вызывает bits.Complement()
112 Записывает в _bits значение _FindOrInsert(bits)
```

<a id="sym-766752"></a>

## VdfMask::SetIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/mask.h, строка 119 · function

```
void VdfMask::SetIndex(size_t index)
```

AST · строки 119–127

```
120 Если (!TF_VERIFY(_bits))
121   Завершает вызов без значения
124 Объявляет — VdfMask::Bits copy(_bits->Get());
125 Вызывает copy.Set(index)
126 Записывает в _bits значение _FindOrEmplace(std::move(copy))
```

<a id="sym-766753"></a>

## VdfMask::IsSet

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/mask.h, строка 131 · function

```
bool VdfMask::IsSet(size_t index) const
```

AST · строки 131–137

```
132 Если (!TF_VERIFY(_bits))
133   Возвращает false
136 Возвращает _bits->Get().IsSet(index)
```

<a id="sym-766754"></a>

## VdfMask::ClearIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/mask.h, строка 143 · function

```
void VdfMask::ClearIndex(size_t index)
```

AST · строки 143–151

```
144 Если (!TF_VERIFY(_bits))
145   Завершает вызов без значения
148 Объявляет — VdfMask::Bits copy(_bits->Get());
149 Вызывает copy.Clear(index)
150 Записывает в _bits значение _FindOrEmplace(std::move(copy))
```

<a id="sym-766755"></a>

## VdfMask::GetSize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/mask.h, строка 158 · function

```
size_t VdfMask::GetSize() const
```

AST · строки 158–164

```
159 Если (!_bits)
160   Возвращает 0
163 Возвращает _bits->Get().GetSize()
```

<a id="sym-766756"></a>

## VdfMask::IsEmpty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/mask.h, строка 168 · function

```
bool VdfMask::IsEmpty() const
```

Возвращает результат применения оператора ! к _bits.

AST · строки 168–170

```
169 Возвращает !_bits
```

<a id="sym-766757"></a>

## VdfMask::Overlaps

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/mask.h, строка 175 · function

```
bool VdfMask::Overlaps(const VdfMask & mask) const
```

AST · строки 175–181

```
176 Если (_bits == mask._bits)
177   Возвращает IsAnySet()
180 Возвращает GetBits().HasNonEmptyIntersection(mask.GetBits())
```

<a id="sym-766758"></a>

## VdfMask::Contains

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/mask.h, строка 186 · function

```
bool VdfMask::Contains(const VdfMask & mask) const
```

AST · строки 186–192

```
187 Если (_bits == mask._bits)
188   Возвращает true
191 Возвращает !mask.GetBits().HasNonEmptyDifference(GetBits())
```

<a id="sym-766759"></a>

## VdfMask::IsAllOnes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/mask.h, строка 196 · function

```
bool VdfMask::IsAllOnes() const
```

AST · строки 196–202

```
197 Если (!_bits)
198   Возвращает true
201 Возвращает _bits->Get().AreAllSet()
```

<a id="sym-766760"></a>

## VdfMask::IsAllZeros

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/mask.h, строка 206 · function

```
bool VdfMask::IsAllZeros() const
```

AST · строки 206–212

```
207 Если (!_bits)
208   Возвращает true
211 Возвращает _bits->Get().AreAllUnset()
```

<a id="sym-766761"></a>

## VdfMask::IsAnySet

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/mask.h, строка 216 · function

```
bool VdfMask::IsAnySet() const
```

AST · строки 216–222

```
217 Если (!_bits)
218   Возвращает false
221 Возвращает _bits->Get().IsAnySet()
```

<a id="sym-766762"></a>

## VdfMask::GetFirstSet

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/mask.h, строка 226 · function

```
size_t VdfMask::GetFirstSet() const
```

AST · строки 226–232

```
227 Если (!_bits)
228   Возвращает 0
231 Возвращает _bits->Get().GetFirstSet()
```

<a id="sym-766763"></a>

## VdfMask::GetLastSet

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/mask.h, строка 236 · function

```
size_t VdfMask::GetLastSet() const
```

AST · строки 236–242

```
237 Если (!_bits)
238   Возвращает 0
241 Возвращает _bits->Get().GetLastSet()
```

<a id="sym-766764"></a>

## VdfMask::GetNumSet

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/mask.h, строка 246 · function

```
size_t VdfMask::GetNumSet() const
```

AST · строки 246–252

```
247 Если (!_bits)
248   Возвращает 0
251 Возвращает _bits->Get().GetNumSet()
```

<a id="sym-766765"></a>

## VdfMask::IsContiguous

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/mask.h, строка 258 · function

```
bool VdfMask::IsContiguous() const
```

AST · строки 258–264

```
259 Если (!_bits)
260   Возвращает false
263 Возвращает _bits->Get().AreContiguouslySet()
```

<a id="sym-766766"></a>

## VdfMask::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/mask.h, строка 271 · function

```
bool VdfMask::operator ==(const VdfMask & rhs) const
```

Результат определяет оператор == для левого операнда _bits и правого операнда rhs._bits.

AST · строки 271–273

```
272 Возвращает _bits == rhs._bits
```

<a id="sym-766767"></a>

## VdfMask::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/mask.h, строка 275 · function

```
bool VdfMask::operator !=(const VdfMask & rhs) const
```

AST · строки 275–277

```
276 Возвращает !(*this == rhs)
```

<a id="sym-766768"></a>

## VdfMask::ArbitraryLessThan::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/mask.h, строка 284 · function

```
bool VdfMask::ArbitraryLessThan::operator ()(const VdfMask & lhs,const VdfMask & rhs) const
```

Результат определяет оператор < для левого операнда lhs._bits и правого операнда rhs._bits.

AST · строки 284–287

```
286 Возвращает lhs._bits < rhs._bits
```

<a id="sym-766769"></a>

## VdfMask::operator &=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/mask.h, строка 294 · function

```
VdfMask & VdfMask::operator &=(const VdfMask & rhs)
```

Границы Ctags · строки 294–301

```
295 Если (_bits == rhs._bits)
296   Возвращает *this
299 Записывает в _bits значение _FindOrEmplace(GetBits() & rhs.GetBits())
300 Возвращает *this
```

<a id="sym-766770"></a>

## VdfMask::operator &

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/mask.h, строка 303 · function

```
VdfMask VdfMask::operator &(const VdfMask & rhs) const
```

AST · строки 303–307

```
304 Объявляет — VdfMask r(*this);
305 Обновляет r операцией &= с rhs
306 Возвращает r
```

<a id="sym-766771"></a>

## VdfMask::operator |=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/mask.h, строка 313 · function

```
VdfMask & VdfMask::operator |=(const VdfMask & rhs)
```

Границы Ctags · строки 313–320

```
314 Если (_bits == rhs._bits)
315   Возвращает *this
318 Записывает в _bits значение _FindOrEmplace(GetBits() | rhs.GetBits())
319 Возвращает *this
```

<a id="sym-766772"></a>

## VdfMask::operator |

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/mask.h, строка 322 · function

```
VdfMask VdfMask::operator |(const VdfMask & rhs) const
```

AST · строки 322–326

```
323 Объявляет — VdfMask r(*this);
324 Обновляет r операцией |= с rhs
325 Возвращает r
```

<a id="sym-766773"></a>

## VdfMask::operator ^=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/mask.h, строка 333 · function

```
VdfMask & VdfMask::operator ^=(const VdfMask & rhs)
```

Границы Ctags · строки 333–340

```
334 Если (!_bits && TF_VERIFY(!rhs._bits))
335   Возвращает *this
338 Записывает в _bits значение _FindOrEmplace(GetBits() ^ rhs.GetBits())
339 Возвращает *this
```

<a id="sym-766774"></a>

## VdfMask::operator ^

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/mask.h, строка 342 · function

```
VdfMask VdfMask::operator ^(const VdfMask & rhs) const
```

AST · строки 342–346

```
343 Объявляет — VdfMask r(*this);
344 Обновляет r операцией ^= с rhs
345 Возвращает r
```

<a id="sym-766775"></a>

## VdfMask::operator -=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/mask.h, строка 353 · function

```
VdfMask & VdfMask::operator -=(const VdfMask & rhs)
```

Границы Ctags · строки 353–362

```
354 Если (!_bits && TF_VERIFY(!rhs._bits))
355   Возвращает *this
358 Объявляет — VdfMask::Bits copy = GetBits();
359 Обновляет copy операцией -= с rhs.GetBits()
360 Записывает в _bits значение _FindOrEmplace(std::move(copy))
361 Возвращает *this
```

<a id="sym-766776"></a>

## VdfMask::operator -

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/mask.h, строка 364 · function

```
VdfMask VdfMask::operator -(const VdfMask & rhs) const
```

AST · строки 364–368

```
365 Объявляет — VdfMask r(*this);
366 Обновляет r операцией -= с rhs
367 Возвращает r
```

<a id="sym-766777"></a>

## VdfMask::Complement

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/mask.h, строка 372 · function

```
VdfMask & VdfMask::Complement()
```

Границы Ctags · строки 372–380

```
373 Если (!_bits)
374   Возвращает *this
377 Записывает в _bits значение _FindOrEmplace( VdfMask::Bits(_bits->Get(), VdfMask::Bits::ComplementTag))
379 Возвращает *this
```

<a id="sym-766778"></a>

## VdfMask::SetOrAppend

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/mask.h, строка 385 · function

```
VdfMask & VdfMask::SetOrAppend(const VdfMask & rhs)
```

Границы Ctags · строки 385–392

```
386 Если (!_bits)
387   Записывает в *this значение rhs
388 Иначе
389   Обновляет *this операцией |= с rhs
391 Возвращает *this
```

<a id="sym-766779"></a>

## VdfMask::iterator::iterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/mask.h, строка 407 · function

```
VdfMask::iterator::iterator()
```

AST · строки 407–407

```
407 Пустое тело функции.
```

<a id="sym-766780"></a>

## VdfMask::iterator::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/mask.h, строка 411 · function

```
bool VdfMask::iterator::operator ==(const iterator & rhs) const
```

Результат определяет оператор == для левого операнда _it и правого операнда rhs._it.

AST · строки 411–413

```
412 Возвращает _it == rhs._it
```

<a id="sym-766781"></a>

## VdfMask::iterator::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/mask.h, строка 417 · function

```
bool VdfMask::iterator::operator !=(const iterator & rhs) const
```

AST · строки 417–419

```
418 Возвращает !operator==(rhs)
```

<a id="sym-766782"></a>

## VdfMask::iterator::operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/mask.h, строка 423 · function

```
value_type VdfMask::iterator::operator *() const
```

AST · строки 423–425

```
424 Возвращает *_it
```

<a id="sym-766783"></a>

## VdfMask::iterator::operator ++

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/mask.h, строка 429 · function

```
iterator & VdfMask::iterator::operator ++()
```

Границы Ctags · строки 429–432

```
430 Операция — ++_it
431 Возвращает *this
```

<a id="sym-766784"></a>

## VdfMask::iterator::IsAtEnd

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/mask.h, строка 436 · function

```
bool VdfMask::iterator::IsAtEnd() const
```

Возвращает результат _it.IsAtEnd без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 436–438

```
437 Возвращает _it.IsAtEnd()
```

<a id="sym-766785"></a>

## VdfMask::iterator::AdvanceToEnd

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/mask.h, строка 442 · function

```
void VdfMask::iterator::AdvanceToEnd()
```

AST · строки 442–444

```
443 Записывает в _it значение _BaseIterator()
```

<a id="sym-766786"></a>

## VdfMask::iterator::AdvanceTo

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/mask.h, строка 449 · function

```
int VdfMask::iterator::AdvanceTo(value_type index)
```

AST · строки 449–463

```
450 Если (_it.IsAtEnd())
451   Возвращает 0
455 Вызывает TF_DEV_AXIOM(index >= *_it)
459 Цикл с условием — while (!_it.IsAtEnd() && *_it < index)
460   Операция — ++_it
462 Возвращает *_it
```

<a id="sym-766787"></a>

## VdfMask::iterator::iterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/mask.h, строка 468 · function

```
VdfMask::iterator::iterator(const VdfMask::Bits * bits)
```

AST · строки 468–470

```
468 Инициализирует — : _it(bits->GetAllSetView().begin())
470 Пустое тело функции.
```

<a id="sym-766788"></a>

## VdfMask::begin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/mask.h, строка 482 · function

```
iterator VdfMask::begin() const
```

AST · строки 482–488

```
483 Если (!_bits)
484   Возвращает iterator(&VdfMask::Bits::GetEmpty())
487 Возвращает iterator(&_bits->Get())
```

<a id="sym-766789"></a>

## VdfMask::AllOnes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/mask.h, строка 494 · function

```
VdfMask VdfMask::AllOnes(size_t size)
```

AST · строки 494–505

```
496 Если (size == 0)
497   Возвращает VdfMask()
498 Иначе
498   Если (size == 1)
499     Возвращает _GetAllOnes1()
502 Объявляет — VdfMask::Bits bits(size);
503 Вызывает bits.SetAll()
504 Возвращает VdfMask(bits)
```

<a id="sym-766790"></a>

## VdfMask::AllZeros

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/mask.h, строка 509 · function

```
VdfMask VdfMask::AllZeros(size_t size)
```

AST · строки 509–516

```
511 Если (size == 0)
512   Возвращает VdfMask()
515 Возвращает VdfMask(size)
```

<a id="sym-766791"></a>

## VdfMask::GetRLEString

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/mask.h, строка 528 · function

```
std::string VdfMask::GetRLEString() const
```

AST · строки 528–534

```
529 Если (!_bits)
530   Возвращает std::string()
533 Возвращает _bits->Get().GetAsRLEString()
```

<a id="sym-766792"></a>

## VdfMask::GetMemoryUsage

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/mask.h, строка 539 · function

```
size_t VdfMask::GetMemoryUsage() const
```

AST · строки 539–545

```
540 Если (!_bits)
541   Возвращает 0
544 Возвращает _bits->Get().GetAllocatedSize()
```

<a id="sym-766793"></a>

## VdfMask::GetBits

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/mask.h, строка 556 · function

```
VdfMask::Bits const & VdfMask::GetBits() const
```

Границы Ctags · строки 556–562

```
557 Если (!_bits)
558   Возвращает VdfMask::Bits::GetEmpty()
561 Возвращает _bits->Get()
```

<a id="sym-766794"></a>

## VdfMask::GetHash

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/mask.h, строка 565 · function

```
size_t VdfMask::GetHash() const
```

AST · строки 565–567

```
566 Возвращает std::hash<_BitsImpl*>()(_bits.get())
```

<a id="sym-766795"></a>

## VdfMask::HashFunctor::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/mask.h, строка 572 · function

```
size_t VdfMask::HashFunctor::operator ()(const VdfMask & mask) const
```

Возвращает результат mask.GetHash без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 572–574

```
573 Возвращает mask.GetHash()
```

<a id="sym-766796"></a>

## VdfMask::_AllOnes1Factory::New

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/mask.h, строка 583 · function

```
VdfMask * VdfMask::_AllOnes1Factory::New()
```

AST · строки 583–586

```
585 Возвращает new VdfMask(_AllOnes1Factory())
```

<a id="sym-766797"></a>

## VdfMask::VdfMask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/mask.h, строка 589 · function

```
VdfMask::VdfMask(const _AllOnes1Factory &)
```

AST · строки 589–593

```
590 Объявляет — Bits allOnes1Bits(1);
591 Вызывает allOnes1Bits.SetAll()
592 Записывает в _bits значение _FindOrInsert(allOnes1Bits)
```

<a id="sym-766798"></a>

## VdfMask::_GetAllOnes1

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/mask.h, строка 595 · function

```
VdfMask VdfMask::_GetAllOnes1()
```

AST · строки 595–597

```
596 Возвращает *_allOnes1
```

<a id="sym-766799"></a>

## VdfMask::_BitsImpl::_BitsImpl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/mask.h, строка 609 · prototype

```
VdfMask::_BitsImpl::_BitsImpl(const _BitsImpl &)
```

Явное объявление · строки 609–609

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-766800"></a>

## VdfMask::_BitsImpl::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/mask.h, строка 610 · prototype

```
_BitsImpl & VdfMask::_BitsImpl::operator =(const _BitsImpl &)
```

Явное объявление · строки 610–610

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-766801"></a>

## VdfMask::_BitsImpl::_BitsImpl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/mask.h, строка 613 · prototype

```
VdfMask::_BitsImpl::_BitsImpl(_BitsImpl &&)
```

Явное объявление · строки 613–613

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-766802"></a>

## VdfMask::_BitsImpl::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/mask.h, строка 614 · prototype

```
_BitsImpl & VdfMask::_BitsImpl::operator =(_BitsImpl &&)
```

Явное объявление · строки 614–614

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-766803"></a>

## VdfMask::_BitsImpl::Get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/mask.h, строка 619 · function

```
const VdfMask::Bits & VdfMask::_BitsImpl::Get() const
```

Границы Ctags · строки 619–619

```
619 Возвращает _bits
```

<a id="sym-766804"></a>

## VdfMask::_BitsImpl::GetHash

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/mask.h, строка 625 · prototype

```
size_t VdfMask::_BitsImpl::GetHash() const
```

Комментарий исходника

```
Return the pre-computed hash value for _bits.

Implemented in MaskRegistry.h
```

<a id="sym-766805"></a>

## VdfMask::_BitsImpl::_BitsImpl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/mask.h, строка 631 · prototype

```
VdfMask::_BitsImpl::_BitsImpl(_BitsImpl * next,size_t hash,VdfMask::Bits && bits)
```

Комментарий исходника

```
next points to the next entry in the hash bucket (if any) for
\p bits.
```

<a id="sym-766806"></a>

## VdfMask::_FindOrEmplace

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/mask.h, строка 662 · prototype

```
VDF_API _BitsImplRefPtr VdfMask::_FindOrEmplace(VdfMask::Bits && bits)
```

Реализация для этой записи пока не установлена.

<a id="sym-766807"></a>

## VdfMask::_FindOrInsert

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/mask.h, строка 669 · prototype

```
VDF_API _BitsImplRefPtr VdfMask::_FindOrInsert(const VdfMask::Bits & bits)
```

Реализация для этой записи пока не установлена.

<a id="sym-766808"></a>

## VdfMask::_EraseBits

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/mask.h, строка 674 · prototype

```
VDF_API void VdfMask::_EraseBits(_BitsImpl * bits)
```

Реализация для этой записи пока не установлена.

<a id="sym-766809"></a>

## TfDelegatedCountIncrement

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/mask.h, строка 686 · function

```
void TfDelegatedCountIncrement(VdfMask::_BitsImpl * p)
```

AST · строки 686–702

```
689 Если (p->_isImmortal)
690   Завершает вызов без значения
701 Вызывает p->_refCount.fetch_add(1, std::memory_order_relaxed)
```

<a id="sym-766810"></a>

## TfDelegatedCountDecrement

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/mask.h, строка 703 · function

```
void TfDelegatedCountDecrement(VdfMask::_BitsImpl * p)
```

AST · строки 703–722

```
706 Если (p->_isImmortal)
707   Завершает вызов без значения
715 Объявляет — const int prevRC = p->_refCount.fetch_sub(1, std::memory_order_release);
716 Если (prevRC == 1)
719   Вызывает std::atomic_thread_fence(std::memory_order_acquire)
720   Вызывает VdfMask::_EraseBits(p)
```

<a id="sym-766811"></a>

## operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/mask.h, строка 727 · prototype

```
VDF_API std::ostream & operator <<(std::ostream & os,const VdfMask & mask)
```

Реализация для этой записи пока не установлена.

<a id="sym-766812"></a>

## VdfMaskMemoizer::Append

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/maskMemoizer.h, строка 38 · function

```
const VdfMask & VdfMaskMemoizer::Append(const VdfMask & lhs,const VdfMask & rhs)
```

Границы Ctags · строки 38–47

```
39 Объявляет — _Key key{lhs, rhs};
41 Объявляет — typename _Cache::iterator it = _appended.find(key);
42 Если (it != _appended.end())
43   Возвращает it->second
46 Возвращает _appended.insert({std::move(key), lhs | rhs}).first->second
```

<a id="sym-766813"></a>

## VdfMaskMemoizer::_Hash::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/maskMemoizer.h, строка 57 · function

```
size_t VdfMaskMemoizer::_Hash::operator ()(const _Key & v) const
```

AST · строки 57–59

```
58 Возвращает TfHash::Combine(v.first.GetHash(), v.second.GetHash())
```

<a id="sym-766814"></a>

## VdfMaskedIterator::VdfMaskedIterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/maskedIterator.h, строка 58 · prototype

```
VdfMaskedIterator::VdfMaskedIterator(const VdfContext & context,const VdfMask & visitMask,Args &&...args)
```

[Разбор связанной реализации](symbols-0767.md#sym-766821)

Комментарий исходника

```
Constructor.  Creates a masked iterator using \p visitMask and \p args.
```

<a id="sym-766815"></a>

## VdfMaskedIterator::operator ++

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/maskedIterator.h, строка 63 · prototype

```
VdfMaskedIterator & VdfMaskedIterator::operator ++()
```

Комментарий исходника

```
Increment operator to point to the next element.
```

<a id="sym-766816"></a>

## VdfMaskedIterator::operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/maskedIterator.h, строка 67 · function

```
reference VdfMaskedIterator::operator *() const
```

AST с фрагментами · строки 67–69

```
68 Возвращает _iterator.operator*()
```

<a id="sym-766817"></a>

## VdfMaskedIterator::IsAtEnd

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/maskedIterator.h, строка 73 · function

```
bool VdfMaskedIterator::IsAtEnd() const
```

Возвращает результат _iterator.IsAtEnd без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–75

```
74 Возвращает _iterator.IsAtEnd()
```

<a id="sym-766818"></a>

## VdfMaskedIterator::AdvanceToEnd

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/maskedIterator.h, строка 79 · function

```
void VdfMaskedIterator::AdvanceToEnd()
```

Передаёт управление _iterator.AdvanceToEnd без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 79–81

```
80 Вызывает _iterator.AdvanceToEnd()
```

<a id="sym-766819"></a>

## Vdf_GetIteratorIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/maskedIterator.h, строка 86 · function

```
int Vdf_GetIteratorIndex(const VdfMaskedIterator & it)
```

Возвращает результат Vdf_GetIteratorIndex с аргументами it._iterator. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–88

```
87 Возвращает Vdf_GetIteratorIndex(it._iterator)
```

<a id="sym-766820"></a>

## VdfMaskedIterator::_AdvanceToIndexWithVisitMask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/maskedIterator.h, строка 91 · prototype

```
void VdfMaskedIterator::_AdvanceToIndexWithVisitMask()
```

[Разбор связанной реализации](symbols-0767.md#sym-766823)

Комментарий исходника

```
Advance the underlying iterator as needed.
```

<a id="sym-766821"></a>

## VdfMaskedIterator::VdfMaskedIterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/maskedIterator.h, строка 104 · function

```
VdfMaskedIterator::VdfMaskedIterator(const VdfContext & context,const VdfMask & visitMask,Args &&...args)
```

AST · строки 104–115

```
105 Инициализирует — : _iterator(context, std::forward<Args>(args)...), _visitMaskIterator(visitMask.begin())
110 Если (visitMask.GetSize() == 0)
111   Вызывает _iterator.AdvanceToEnd()
114 Вызывает _AdvanceToIndexWithVisitMask()
```

<a id="sym-766822"></a>

## VdfMaskedIterator::operator ++

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/maskedIterator.h, строка 119 · function

```
VdfMaskedIterator<IteratorType,mode> & VdfMaskedIterator::operator ++()
```

AST с фрагментами · строки 119–124

```
121 Вызывает _iterator.operator++()
122 Вызывает _AdvanceToIndexWithVisitMask()
123 Возвращает *this
```

<a id="sym-766823"></a>

## VdfMaskedIterator::_AdvanceToIndexWithVisitMask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/maskedIterator.h, строка 128 · function

```
void VdfMaskedIterator::_AdvanceToIndexWithVisitMask()
```

AST с фрагментами · строки 128–168

```
141 Цикл с условием — while (!_iterator.IsAtEnd())
143   Объявляет — const VdfMask::iterator::value_type idx( Vdf_GetIteratorIndex(_iterator));
145   Если (*_visitMaskIterator < idx)
146     Вызывает _visitMaskIterator.AdvanceTo(idx)
149   Объявляет — const VdfMask::iterator::value_type visitIdx = *_visitMaskIterator;
150   Если (mode == VdfMaskedIteratorMode::VisitUnset)
154     Если (visitIdx > idx || visitIdx < idx)
155       Выходит из ближайшего цикла или switch — break;
157   Иначе
161     Если (visitIdx == idx || visitIdx < idx)
162       Выходит из ближайшего цикла или switch — break;
166   Вызывает _iterator.operator++()
```

<a id="sym-766824"></a>

## VdfMaskedOutput::VdfMaskedOutput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/maskedOutput.h, строка 35 · function

```
VdfMaskedOutput::VdfMaskedOutput()
```

AST · строки 35–36

```
35 Инициализирует — : _output(nullptr)
36 Пустое тело функции.
```

<a id="sym-766825"></a>

## VdfMaskedOutput::VdfMaskedOutput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/maskedOutput.h, строка 38 · function

```
VdfMaskedOutput::VdfMaskedOutput(VdfOutput * output,const VdfMask & mask)
```

AST · строки 38–39

```
38 Инициализирует — : _output(output), _mask(mask)
39 Пустое тело функции.
```

<a id="sym-766826"></a>

## VdfMaskedOutput::VdfMaskedOutput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/maskedOutput.h, строка 41 · function

```
VdfMaskedOutput::VdfMaskedOutput(VdfOutput * output,VdfMask && mask)
```

AST · строки 41–42

```
41 Инициализирует — : _output(output), _mask(std::move(mask))
42 Пустое тело функции.
```

<a id="sym-766827"></a>

## VdfMaskedOutput::operator bool

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/maskedOutput.h, строка 46 · function

```
VdfMaskedOutput::operator bool() const
```

Границы Ctags · строки 46–48

```
47 Возвращает static_cast<bool>(_output)
```

<a id="sym-766828"></a>

## VdfMaskedOutput::GetOutput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/maskedOutput.h, строка 52 · function

```
VdfOutput * VdfMaskedOutput::GetOutput() const
```

AST · строки 52–54

```
53 Возвращает _output
```

<a id="sym-766829"></a>

## VdfMaskedOutput::SetOutput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/maskedOutput.h, строка 58 · function

```
void VdfMaskedOutput::SetOutput(VdfOutput * output)
```

Выполняет присваивание _output из output. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 58–60

```
59 Записывает в _output значение output
```

<a id="sym-766830"></a>

## VdfMaskedOutput::GetMask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/maskedOutput.h, строка 64 · function

```
const VdfMask & VdfMaskedOutput::GetMask() const
```

Границы Ctags · строки 64–66

```
65 Возвращает _mask
```

<a id="sym-766831"></a>

## VdfMaskedOutput::SetMask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/maskedOutput.h, строка 70 · function

```
void VdfMaskedOutput::SetMask(const VdfMask & mask)
```

Выполняет присваивание _mask из mask. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 70–72

```
71 Записывает в _mask значение mask
```

<a id="sym-766832"></a>

## VdfMaskedOutput::SetMask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/maskedOutput.h, строка 76 · function

```
void VdfMaskedOutput::SetMask(VdfMask && mask)
```

AST · строки 76–78

```
77 Записывает в _mask значение std::move(mask)
```

<a id="sym-766833"></a>

## VdfMaskedOutput::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/maskedOutput.h, строка 82 · function

```
bool VdfMaskedOutput::operator ==(const VdfMaskedOutput & rhs) const
```

AST · строки 82–85

```
83 Возвращает _output == rhs._output && _mask == rhs._mask
```

<a id="sym-766834"></a>

## VdfMaskedOutput::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/maskedOutput.h, строка 87 · function

```
bool VdfMaskedOutput::operator !=(const VdfMaskedOutput & rhs) const
```

AST · строки 87–89

```
88 Возвращает !(*this == rhs)
```

<a id="sym-766835"></a>

## VdfMaskedOutput::Hash::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/maskedOutput.h, строка 93 · function

```
size_t VdfMaskedOutput::Hash::operator ()(const VdfMaskedOutput & maskedOutput) const
```

AST · строки 93–98

```
96 Возвращает (size_t)maskedOutput.GetOutput() + maskedOutput.GetMask().GetHash()
```

<a id="sym-766836"></a>

## VdfMaskedOutput::operator <

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/maskedOutput.h, строка 101 · function

```
bool VdfMaskedOutput::operator <(const VdfMaskedOutput & rhs) const
```

AST · строки 101–110

```
102 Объявляет — std::less<const VdfOutput *> outputLT;
103 Если (outputLT(_output, rhs._output))
104   Возвращает true
106 Если (outputLT(rhs._output, _output))
107   Возвращает false
109 Возвращает VdfMask::ArbitraryLessThan()(_mask, rhs._mask)
```

<a id="sym-766837"></a>

## VdfMaskedOutput::operator <=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/maskedOutput.h, строка 112 · function

```
bool VdfMaskedOutput::operator <=(const VdfMaskedOutput & rhs) const
```

AST · строки 112–114

```
113 Возвращает !(rhs < *this)
```

<a id="sym-766838"></a>

## VdfMaskedOutput::operator >

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/maskedOutput.h, строка 116 · function

```
bool VdfMaskedOutput::operator >(const VdfMaskedOutput & rhs) const
```

AST · строки 116–118

```
117 Возвращает rhs < *this
```

<a id="sym-766839"></a>

## VdfMaskedOutput::operator >=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/maskedOutput.h, строка 120 · function

```
bool VdfMaskedOutput::operator >=(const VdfMaskedOutput & rhs) const
```

AST · строки 120–122

```
121 Возвращает !(*this < rhs)
```

<a id="sym-766840"></a>

## swap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/maskedOutput.h, строка 124 · function

```
void swap(VdfMaskedOutput & lhs,VdfMaskedOutput & rhs)
```

AST · строки 124–128

```
125 Объявляет — using std::swap;
126 Вызывает swap(lhs._output, rhs._output)
127 Вызывает swap(lhs._mask, rhs._mask)
```

<a id="sym-766841"></a>

## VdfMaskedOutput::GetDebugName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/maskedOutput.h, строка 133 · prototype

```
VDF_API std::string VdfMaskedOutput::GetDebugName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-766842"></a>

## VdfMaskedOutputVector_Hash::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/maskedOutputVector.h, строка 31 · function

```
size_t VdfMaskedOutputVector_Hash::operator ()(const VdfMaskedOutputVector & vector) const
```

AST · строки 31–50

```
33 Объявляет — size_t hash = TfHash::Combine(vector.size());
37 Объявляет — size_t num = std::min<size_t>(vector.size(), 3);
39 Цикл — for(size_t i = 0; i < num; ++i)
40   Записывает в hash значение TfHash::Combine(hash, VdfMaskedOutput::Hash()(vector[i]))
44 Если (vector.size() > 3)
45   Записывает в hash значение TfHash::Combine( hash, VdfMaskedOutput::Hash()(vector.back()))
49 Возвращает hash
```

<a id="sym-766843"></a>

## VdfSortAndUniqueMaskedOutputVector

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/maskedOutputVector.h, строка 56 · prototype

```
VDF_API void VdfSortAndUniqueMaskedOutputVector(VdfMaskedOutputVector * vector)
```

Реализация для этой записи пока не установлена.

<a id="sym-766844"></a>

## VdfGetMaskedOutputVectorNetwork

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/maskedOutputVector.h, строка 63 · prototype

```
VDF_API const VdfNetwork * VdfGetMaskedOutputVectorNetwork(const VdfMaskedOutputVector & vector)
```

Реализация для этой записи пока не установлена.

<a id="sym-766845"></a>

## VdfNetwork::VdfNetwork

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/network.h, строка 71 · prototype

```
VDF_API VdfNetwork::VdfNetwork()
```

Реализация для этой записи пока не установлена.

<a id="sym-766846"></a>

## VdfNetwork::~VdfNetwork

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/network.h, строка 76 · prototype

```
VDF_API VdfNetwork::~VdfNetwork()
```

Реализация для этой записи пока не установлена.

<a id="sym-766847"></a>

## VdfNetwork::GetNodeDebugName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/network.h, строка 81 · prototype

```
VDF_API const std::string VdfNetwork::GetNodeDebugName(const VdfNode * node) const
```

Реализация для этой записи пока не установлена.

<a id="sym-766848"></a>

## VdfNetwork::GetOutputCapacity

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/network.h, строка 87 · function

```
uint32_t VdfNetwork::GetOutputCapacity() const
```

Возвращает результат _outputCapacity.load с аргументами std::memory_order_acquire. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–89

```
88 Возвращает _outputCapacity.load(std::memory_order_acquire)
```

<a id="sym-766849"></a>

## VdfNetwork::GetNodeCapacity

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/network.h, строка 95 · function

```
size_t VdfNetwork::GetNodeCapacity() const
```

Возвращает результат _nodes.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–95

```
95 Возвращает _nodes.size()
```

<a id="sym-766850"></a>

## VdfNetwork::GetNumOwnedNodes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/network.h, строка 99 · function

```
size_t VdfNetwork::GetNumOwnedNodes() const
```

AST · строки 99–101

```
100 Возвращает _nodes.size() - _freeNodeIds.unsafe_size()
```

<a id="sym-766851"></a>

## VdfNetwork::GetNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/network.h, строка 105 · function

```
const VdfNode * VdfNetwork::GetNode(size_t i) const
```

AST · строки 105–107

```
106 Возвращает i < _nodes.size() ? _nodes[i] : nullptr
```

<a id="sym-766852"></a>

## VdfNetwork::GetNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/network.h, строка 111 · function

```
VdfNode * VdfNetwork::GetNode(size_t i)
```

AST · строки 111–113

```
112 Возвращает i < _nodes.size() ? _nodes[i] : nullptr
```

<a id="sym-766853"></a>

## VdfNetwork::GetNodeById

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/network.h, строка 118 · prototype

```
VDF_API const VdfNode * VdfNetwork::GetNodeById(const VdfId nodeId) const
```

Реализация для этой записи пока не установлена.

<a id="sym-766854"></a>

## VdfNetwork::GetNodeById

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/network.h, строка 123 · prototype

```
VDF_API VdfNode * VdfNetwork::GetNodeById(const VdfId nodeId)
```

Реализация для этой записи пока не установлена.

<a id="sym-766855"></a>

## VdfNetwork::EditMonitor::~EditMonitor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/network.h, строка 142 · prototype

```
VDF_API VdfNetwork::EditMonitor::~EditMonitor()
```

Реализация для этой записи пока не установлена.

<a id="sym-766856"></a>

## VdfNetwork::EditMonitor::WillClear

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/network.h, строка 150 · prototype

```
void VdfNetwork::EditMonitor::WillClear()
```

Явное объявление · строки 150–150

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-766857"></a>

## VdfNetwork::EditMonitor::DidConnect

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/network.h, строка 154 · prototype

```
void VdfNetwork::EditMonitor::DidConnect(const VdfConnection * connection)
```

Явное объявление · строки 154–154

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-766858"></a>

## VdfNetwork::EditMonitor::DidAddNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/network.h, строка 158 · prototype

```
void VdfNetwork::EditMonitor::DidAddNode(const VdfNode * node)
```

Явное объявление · строки 158–158

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-766859"></a>

## VdfNetwork::EditMonitor::WillDelete

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/network.h, строка 162 · prototype

```
void VdfNetwork::EditMonitor::WillDelete(const VdfNode * node)
```

Явное объявление · строки 162–162

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-766860"></a>

## VdfNetwork::EditMonitor::WillDelete

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/network.h, строка 166 · prototype

```
void VdfNetwork::EditMonitor::WillDelete(const VdfConnection * connection)
```

Явное объявление · строки 166–166

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-766861"></a>

## VdfNetwork::Clear

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/network.h, строка 172 · prototype

```
VDF_API void VdfNetwork::Clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-766862"></a>

## VdfNetwork::Connect

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/network.h, строка 180 · prototype

```
VDF_API VdfConnection * VdfNetwork::Connect(VdfOutput * output,VdfNode * inputNode,const TfToken & inputName,const VdfMask & mask,int atIndex=AppendConnection)
```

Реализация для этой записи пока не установлена.

<a id="sym-766863"></a>

## VdfNetwork::Connect

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/network.h, строка 193 · prototype

```
VDF_API VdfConnection * VdfNetwork::Connect(const VdfMaskedOutput & maskedOutput,VdfNode * inputNode,const TfToken & inputName,int atIndex=AppendConnection)
```

Реализация для этой записи пока не установлена.

<a id="sym-766864"></a>

## VdfNetwork::Delete

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/network.h, строка 209 · prototype

```
VDF_API bool VdfNetwork::Delete(VdfNode * node)
```

Реализация для этой записи пока не установлена.

<a id="sym-766865"></a>

## VdfNetwork::Disconnect

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/network.h, строка 214 · prototype

```
VDF_API void VdfNetwork::Disconnect(VdfConnection * connection)
```

Реализация для этой записи пока не установлена.

<a id="sym-766866"></a>

## VdfNetwork::DisconnectAndDelete

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/network.h, строка 221 · prototype

```
VDF_API bool VdfNetwork::DisconnectAndDelete(VdfNode * node)
```

Реализация для этой записи пока не установлена.

<a id="sym-766867"></a>

## VdfNetwork::ReorderInputConnections

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/network.h, строка 236 · prototype

```
VDF_API void VdfNetwork::ReorderInputConnections(VdfInput * input,const TfSpan<const VdfConnectionVector::size_type> & newToOldIndices)
```

Реализация для этой записи пока не установлена.

<a id="sym-766868"></a>

## VdfNetwork::RegisterEditMonitor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/network.h, строка 245 · prototype

```
VDF_API void VdfNetwork::RegisterEditMonitor(EditMonitor * monitor)
```

Реализация для этой записи пока не установлена.

<a id="sym-766869"></a>

## VdfNetwork::UnregisterEditMonitor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/network.h, строка 250 · prototype

```
VDF_API void VdfNetwork::UnregisterEditMonitor(EditMonitor * monitor)
```

Реализация для этой записи пока не установлена.

<a id="sym-766870"></a>

## VdfNetwork::GetVersion

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/network.h, строка 259 · function

```
size_t VdfNetwork::GetVersion() const
```

Возвращает результат _version.load с аргументами std::memory_order_acquire. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 259–261

```
260 Возвращает _version.load(std::memory_order_acquire)
```

<a id="sym-766871"></a>

## VdfNetwork::DumpStats

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/network.h, строка 274 · prototype

```
VDF_API size_t VdfNetwork::DumpStats(std::ostream & os) const
```

Реализация для этой записи пока не установлена.

<a id="sym-766872"></a>

## VdfNetwork::GetPoolChainIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/network.h, строка 284 · prototype

```
VDF_API VdfPoolChainIndex VdfNetwork::GetPoolChainIndex(const VdfOutput & output) const
```

Реализация для этой записи пока не установлена.

<a id="sym-766873"></a>

## VdfNetwork::_RegisterNodeDebugName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/network.h, строка 298 · prototype

```
void VdfNetwork::_RegisterNodeDebugName(const VdfNode & node,VdfNodeDebugNameCallback && callback)
```

Комментарий исходника

```
Registers a name for a given node.

Only VdfNode should call this function.
```

<a id="sym-766874"></a>

## VdfNetwork::_UnregisterNodeDebugName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/network.h, строка 305 · prototype

```
void VdfNetwork::_UnregisterNodeDebugName(const VdfNode & node)
```

Комментарий исходника

```
Unregisters a name for a given node.

Should only be called by VdfNode's destructor.
```

<a id="sym-766875"></a>

## VdfNetwork::_AddNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/network.h, строка 313 · prototype

```
void VdfNetwork::_AddNode(VdfNode * node)
```

Комментарий исходника

```
Adds a node to this network.

Returns the index of node that was added.  Once a node is added to the
network, the network takes ownership.  Only VdfNode should call
this function.
```

<a id="sym-766876"></a>

## VdfNetwork::_DeleteNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/network.h, строка 317 · prototype

```
void VdfNetwork::_DeleteNode(VdfNode * node)
```

Комментарий исходника

```
Delete a node helper.
```

<a id="sym-766877"></a>

## VdfNetwork::_RemoveConnection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/network.h, строка 323 · prototype

```
void VdfNetwork::_RemoveConnection(VdfConnection * connection)
```

Комментарий исходника

```
Removes the connection from the network, but does not delete it. Sends
out the deletion notification, as well as invalidates any structures
dependent on the connection state.
```

<a id="sym-766878"></a>

## VdfNetwork::_DeleteConnection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/network.h, строка 328 · prototype

```
void VdfNetwork::_DeleteConnection(VdfConnection * connection)
```

Комментарий исходника

```
Delete a connection helper function. Note that this method won't
send out deletion notification.
```

<a id="sym-766879"></a>

## VdfNetwork::_RemoveNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/network.h, строка 333 · prototype

```
void VdfNetwork::_RemoveNode(VdfNode * node)
```

Комментарий исходника

```
Removes \p node from the network, but doesn't delete it.  Uses \p monitor
to notify about any reindexing.
```

<a id="sym-766880"></a>

## VdfNetwork::_DidChangeAffectsMask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/network.h, строка 337 · prototype

```
void VdfNetwork::_DidChangeAffectsMask(VdfOutput & output)
```

Комментарий исходника

```
Informs the network that the affects mask for \p output has changed.
```

<a id="sym-766881"></a>

## VdfNetwork::_AcquireOutputId

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/network.h, строка 341 · prototype

```
size_t VdfNetwork::_AcquireOutputId()
```

Комментарий исходника

```
Returns an output id for a newly created output to use.
```

<a id="sym-766882"></a>

## VdfNetwork::_ReleaseOutputId

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/network.h, строка 345 · prototype

```
void VdfNetwork::_ReleaseOutputId(const VdfId id)
```

Комментарий исходника

```
Releases an output id for use by a future output.
```

<a id="sym-766883"></a>

## VdfNetwork::_IncrementVersion

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/network.h, строка 349 · prototype

```
void VdfNetwork::_IncrementVersion()
```

Комментарий исходника

```
Increment the network edit version.
```

<a id="sym-766884"></a>

## VdfNetwork::_RegisterSchedule

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/network.h, строка 366 · prototype

```
void VdfNetwork::_RegisterSchedule(VdfSchedule * schedule) const
```

Комментарий исходника

```
Sets that a schedule is referencing this network.
```

<a id="sym-766885"></a>

## VdfNetwork::_UnregisterSchedule

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/network.h, строка 370 · prototype

```
void VdfNetwork::_UnregisterSchedule(VdfSchedule * schedule) const
```

Комментарий исходника

```
Clears the schedule from the list of schedules referencing this network.
```

<a id="sym-766886"></a>

## VdfNetwork::_GetScheduleInvalidator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/network.h, строка 374 · function

```
Vdf_ScheduleInvalidator * VdfNetwork::_GetScheduleInvalidator() const
```

Возвращает результат _scheduleInvalidator.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 374–376

```
375 Возвращает _scheduleInvalidator.get()
```

<a id="sym-766887"></a>

## VdfNetwork::_GetInputOutputSpecsRegistry

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/network.h, строка 382 · function

```
Vdf_InputAndOutputSpecsRegistry & VdfNetwork::_GetInputOutputSpecsRegistry()
```

Границы Ctags · строки 382–384

```
383 Возвращает *_specsRegistry
```

<a id="sym-766888"></a>

## VdfNetworkStats::VdfNetworkStats

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/networkStats.h, строка 52 · prototype

```
VDF_API VdfNetworkStats::VdfNetworkStats(const VdfNetwork & network)
```

Реализация для этой записи пока не установлена.

<a id="sym-766889"></a>

## VdfNetworkStats::GetMaxTypeNameLength

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/networkStats.h, строка 57 · function

```
size_t VdfNetworkStats::GetMaxTypeNameLength() const
```

AST · строки 57–57

```
57 Возвращает _maxTypeNameLength
```

<a id="sym-766890"></a>

## VdfNetworkStats::GetMaxFanIn

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/networkStats.h, строка 61 · function

```
size_t VdfNetworkStats::GetMaxFanIn() const
```

AST · строки 61–61

```
61 Возвращает _maxFanIn
```

<a id="sym-766891"></a>

## VdfNetworkStats::GetMaxFanInNodeName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/networkStats.h, строка 65 · function

```
const std::string & VdfNetworkStats::GetMaxFanInNodeName() const
```

Границы Ctags · строки 65–67

```
66 Возвращает _maxFanInNodeName
```

<a id="sym-766892"></a>

## VdfNetworkStats::GetMaxFanOut

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/networkStats.h, строка 71 · function

```
size_t VdfNetworkStats::GetMaxFanOut() const
```

AST · строки 71–71

```
71 Возвращает _maxFanOut
```

<a id="sym-766893"></a>

## VdfNetworkStats::GetMaxFanOutNodeName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/networkStats.h, строка 75 · function

```
const std::string & VdfNetworkStats::GetMaxFanOutNodeName() const
```

Границы Ctags · строки 75–77

```
76 Возвращает _maxFanOutNodeName
```

<a id="sym-766894"></a>

## VdfNetworkStats::GetStatsMap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/networkStats.h, строка 81 · function

```
const _TypeStatsMap & VdfNetworkStats::GetStatsMap() const
```

Границы Ctags · строки 81–81

```
81 Возвращает _statsMap
```

<a id="sym-766895"></a>

## VdfIsSpeculating

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/networkUtil.h, строка 40 · prototype

```
VDF_API bool VdfIsSpeculating(const VdfMaskedOutput & maskedOutput)
```

Реализация для этой записи пока не установлена.

<a id="sym-766896"></a>

## VdfIsTopologicalSourceNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/networkUtil.h, строка 50 · prototype

```
VDF_API bool VdfIsTopologicalSourceNode(const VdfNode & startNode,const VdfNode & nodeToFind,bool * foundSpecNode=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-766897"></a>

## VdfGetAssociatedSourceOutput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/networkUtil.h, строка 60 · prototype

```
VDF_API const VdfOutput * VdfGetAssociatedSourceOutput(const VdfOutput & output)
```

Реализация для этой записи пока не установлена.

<a id="sym-766898"></a>

## VdfEmptyNodeCallback

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/networkUtil.h, строка 65 · prototype

```
VDF_API void VdfEmptyNodeCallback(const VdfNode &)
```

Реализация для этой записи пока не установлена.

<a id="sym-766899"></a>

## VdfTraverseTopologicalSourceNodes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/networkUtil.h, строка 74 · function

```
void VdfTraverseTopologicalSourceNodes(const VdfNode & startNode,Callable && callback)
```

AST · строки 74–109

```
79 Объявляет — TfBits visited(startNode.GetNetwork().GetNodeCapacity());
82 Объявляет — std::vector<const VdfNode *> stack(1, &startNode);
85 Цикл с условием — while (!stack.empty())
88   Объявляет — const VdfNode *top = stack.back();
89   Вызывает stack.pop_back()
92   Объявляет — const VdfIndex idx = VdfNode::GetIndexFromId(top->GetId());
93   Если (visited.IsSet(idx))
94     Переходит к следующей итерации — continue;
96   Вызывает visited.Set(idx)
100   Если (std::forward<Callable>(callback)(*top))
101     Перебор — for (const std::pair<TfToken, VdfInput *> &i : top->GetInputsIterator())
103       Перебор — for (const VdfConnection *c : i.second->GetConnections())
104         Вызывает stack.push_back(&c->GetSourceNode())
```

<a id="sym-766900"></a>

## VdfNode::InputMapIterator::InputMapIterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/node.h, строка 76 · function

```
VdfNode::InputMapIterator::InputMapIterator(const _TokenInputMap & map)
```

AST · строки 76–76

```
76 Инициализирует — : _map(map)
76 Пустое тело функции.
```

<a id="sym-766901"></a>

## VdfNode::InputMapIterator::begin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/node.h, строка 77 · function

```
const_iterator VdfNode::InputMapIterator::begin() const
```

Возвращает результат _map.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–77

```
77 Возвращает _map.begin()
```

<a id="sym-766902"></a>

## VdfNode::InputMapIterator::end

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/node.h, строка 78 · function

```
const_iterator VdfNode::InputMapIterator::end() const
```

Возвращает результат _map.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–78

```
78 Возвращает _map.end()
```

<a id="sym-766903"></a>

## VdfNode::InputMapIterator::rbegin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/node.h, строка 79 · function

```
const_reverse_iterator VdfNode::InputMapIterator::rbegin() const
```

Возвращает результат _map.rbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–79

```
79 Возвращает _map.rbegin()
```

<a id="sym-766904"></a>

## VdfNode::InputMapIterator::rend

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/node.h, строка 80 · function

```
const_reverse_iterator VdfNode::InputMapIterator::rend() const
```

Возвращает результат _map.rend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–80

```
80 Возвращает _map.rend()
```

<a id="sym-766905"></a>

## VdfNode::OutputMapIterator::OutputMapIterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/node.h, строка 94 · function

```
VdfNode::OutputMapIterator::OutputMapIterator(const _TokenOutputMap & map)
```

AST · строки 94–94

```
94 Инициализирует — : _map(map)
94 Пустое тело функции.
```

<a id="sym-766906"></a>

## VdfNode::OutputMapIterator::begin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/node.h, строка 95 · function

```
const_iterator VdfNode::OutputMapIterator::begin() const
```

Возвращает результат _map.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–95

```
95 Возвращает _map.begin()
```

<a id="sym-766907"></a>

## VdfNode::OutputMapIterator::end

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/node.h, строка 96 · function

```
const_iterator VdfNode::OutputMapIterator::end() const
```

Возвращает результат _map.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–96

```
96 Возвращает _map.end()
```

<a id="sym-766908"></a>

## VdfNode::OutputMapIterator::rbegin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/node.h, строка 97 · function

```
const_reverse_iterator VdfNode::OutputMapIterator::rbegin() const
```

Возвращает результат _map.rbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–97

```
97 Возвращает _map.rbegin()
```

<a id="sym-766909"></a>

## VdfNode::OutputMapIterator::rend

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/node.h, строка 98 · function

```
const_reverse_iterator VdfNode::OutputMapIterator::rend() const
```

Возвращает результат _map.rend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–98

```
98 Возвращает _map.rend()
```

<a id="sym-766910"></a>

## VdfNode::VdfNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/node.h, строка 109 · prototype

```
VDF_API VdfNode::VdfNode(VdfNetwork * network,const VdfInputSpecs & inputSpecs,const VdfOutputSpecs & outputSpecs)
```

Реализация для этой записи пока не установлена.

<a id="sym-766911"></a>

## VdfNode::GetId

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/node.h, строка 116 · function

```
VdfId VdfNode::GetId() const
```

AST · строки 116–116

```
116 Возвращает _id
```

<a id="sym-766912"></a>

## VdfNode::GetIndexFromId

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/node.h, строка 123 · function

```
VdfIndex VdfNode::GetIndexFromId(const VdfId id)
```

AST · строки 123–125

```
124 Возвращает static_cast<VdfIndex>(id)
```

<a id="sym-766913"></a>

## VdfNode::GetVersionFromId

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/node.h, строка 132 · function

```
VdfVersion VdfNode::GetVersionFromId(const VdfId id)
```

AST · строки 132–134

```
133 Возвращает static_cast<VdfVersion>(id >> 32)
```

<a id="sym-766914"></a>

## VdfNode::GetNetwork

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/node.h, строка 138 · function

```
const VdfNetwork & VdfNode::GetNetwork() const
```

Границы Ctags · строки 138–138

```
138 Возвращает _network
```

<a id="sym-766915"></a>

## VdfNode::GetNetwork

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/node.h, строка 142 · function

```
VdfNetwork & VdfNode::GetNetwork()
```

Границы Ctags · строки 142–142

```
142 Возвращает _network
```

<a id="sym-766916"></a>

## VdfNode::IsA

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/node.h, строка 147 · function

```
bool VdfNode::IsA() const
```

AST · строки 147–150

```
149 Возвращает dynamic_cast<const TYPE *>(this)
```

<a id="sym-766917"></a>

## VdfNode::GetInputSpecs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/node.h, строка 157 · function

```
const VdfInputSpecs & VdfNode::GetInputSpecs() const
```

Возвращает результат _specs->GetInputSpecs без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 157–159

```
158 Возвращает _specs->GetInputSpecs()
```

<a id="sym-766918"></a>

## VdfNode::GetInput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/node.h, строка 164 · function

```
const VdfInput * VdfNode::GetInput(const TfToken & inputName) const
```

AST · строки 164–166

```
165 Возвращает const_cast<VdfNode *>(this)->GetInput(inputName)
```

<a id="sym-766919"></a>

## VdfNode::GetInput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/node.h, строка 172 · prototype

```
VDF_API VdfInput * VdfNode::GetInput(const TfToken & inputName)
```

Реализация для этой записи пока не установлена.

<a id="sym-766920"></a>

## VdfNode::GetInputsIterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/node.h, строка 177 · function

```
const InputMapIterator VdfNode::GetInputsIterator() const
```

Возвращает результат InputMapIterator с аргументами _inputs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 177–179

```
178 Возвращает InputMapIterator(_inputs)
```

<a id="sym-766921"></a>

## VdfNode::HasInputConnections

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/node.h, строка 183 · function

```
bool VdfNode::HasInputConnections() const
```

AST · строки 183–189

```
184 Вложенное определение — TF_FOR_ALL(i, _inputs) {
188 Возвращает false
```

<a id="sym-766922"></a>

## VdfNode::HasOutputConnections

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/node.h, строка 193 · function

```
bool VdfNode::HasOutputConnections() const
```

AST · строки 193–199

```
194 Вложенное определение — TF_FOR_ALL(output, _outputs) {
198 Возвращает false
```

<a id="sym-766923"></a>

## VdfNode::GetInputConnections

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/node.h, строка 204 · prototype

```
VDF_API VdfConnectionVector VdfNode::GetInputConnections() const
```

Реализация для этой записи пока не установлена.

<a id="sym-766924"></a>

## VdfNode::GetOutputConnections

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/node.h, строка 209 · prototype

```
VDF_API VdfConnectionVector VdfNode::GetOutputConnections() const
```

Реализация для этой записи пока не установлена.

<a id="sym-766925"></a>

## VdfNode::GetOutputSpecs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/node.h, строка 219 · function

```
const VdfOutputSpecs & VdfNode::GetOutputSpecs() const
```

Возвращает результат _specs->GetOutputSpecs без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 219–221

```
220 Возвращает _specs->GetOutputSpecs()
```

<a id="sym-766926"></a>

## VdfNode::GetOutput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/node.h, строка 227 · function

```
const VdfOutput * VdfNode::GetOutput(const TfToken & name) const
```

AST · строки 227–229

```
228 Возвращает const_cast<VdfNode *>(this)->GetOutput(name)
```

<a id="sym-766927"></a>

## VdfNode::GetOutput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/node.h, строка 236 · prototype

```
VDF_API VdfOutput * VdfNode::GetOutput(const TfToken & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-766928"></a>

## VdfNode::GetOptionalOutput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/node.h, строка 243 · prototype

```
VDF_API VdfOutput * VdfNode::GetOptionalOutput(const TfToken & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-766929"></a>

## VdfNode::GetOptionalOutput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/node.h, строка 249 · function

```
const VdfOutput * VdfNode::GetOptionalOutput(const TfToken & name) const
```

AST · строки 249–251

```
250 Возвращает const_cast<VdfNode *>(this)->GetOptionalOutput(name)
```

<a id="sym-766930"></a>

## VdfNode::GetOutput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/node.h, строка 260 · function

```
const VdfOutput * VdfNode::GetOutput() const
```

AST · строки 260–262

```
261 Возвращает const_cast<VdfNode *>(this)->GetOutput()
```

<a id="sym-766931"></a>

## VdfNode::GetOutput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/node.h, строка 272 · prototype

```
VDF_API VdfOutput * VdfNode::GetOutput()
```

Реализация для этой записи пока не установлена.

<a id="sym-766932"></a>

## VdfNode::GetOutputsIterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/node.h, строка 277 · function

```
const OutputMapIterator VdfNode::GetOutputsIterator() const
```

Возвращает результат OutputMapIterator с аргументами _outputs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 277–279

```
278 Возвращает OutputMapIterator(_outputs)
```

<a id="sym-766933"></a>

## VdfNode::GetNumOutputs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/node.h, строка 283 · function

```
size_t VdfNode::GetNumOutputs() const
```

Возвращает результат _outputs.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 283–285

```
284 Возвращает _outputs.size()
```

<a id="sym-766934"></a>

## VdfNode::GetNumInputs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/node.h, строка 289 · function

```
size_t VdfNode::GetNumInputs() const
```

Возвращает результат _inputs.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 289–291

```
290 Возвращает _inputs.size()
```

<a id="sym-766935"></a>

## VdfNode::SetDebugName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/node.h, строка 305 · prototype

```
VDF_API void VdfNode::SetDebugName(const std::string & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-766936"></a>

## VdfNode::SetDebugNameCallback

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/node.h, строка 313 · function

```
void VdfNode::SetDebugNameCallback(F && f)
```

AST · строки 313–316

```
314 Объявляет — TfAutoMallocTag tag("Vdf", __ARCH_PRETTY_FUNCTION__);
315 Вызывает SetDebugNameCallback(VdfNodeDebugNameCallback(std::forward<F>(f)))
```

<a id="sym-766937"></a>

## VdfNode::SetDebugNameCallback

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/node.h, строка 326 · prototype

```
VDF_API void VdfNode::SetDebugNameCallback(VdfNodeDebugNameCallback && callback)
```

Реализация для этой записи пока не установлена.

<a id="sym-766938"></a>

## VdfNode::GetDebugName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/node.h, строка 332 · prototype

```
VDF_API const std::string VdfNode::GetDebugName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-766939"></a>

## VdfNode::GetMemoryUsage

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/node.h, строка 340 · prototype

```
VDF_API size_t VdfNode::GetMemoryUsage() const
```

Реализация для этой записи пока не установлена.

<a id="sym-766940"></a>

## VdfNode::Compute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/node.h, строка 353 · prototype

```
void VdfNode::Compute(const VdfContext & context) const
```

Явное объявление · строки 353–353

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-766941"></a>

## VdfNode::IsSpeculationNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/node.h, строка 360 · prototype

```
VDF_API bool VdfNode::IsSpeculationNode() const
```

Реализация для этой записи пока не установлена.

<a id="sym-766942"></a>

## VdfNode::GetRequiredInputsPredicate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/node.h, строка 370 · prototype

```
VDF_API VdfRequiredInputsPredicate VdfNode::GetRequiredInputsPredicate(const VdfContext & context) const
```

Реализация для этой записи пока не установлена.

<a id="sym-766943"></a>

## VdfNode::ComputeOutputDependencyMask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/node.h, строка 387 · prototype

```
VDF_API VdfMask VdfNode::ComputeOutputDependencyMask(const VdfConnection & inputConnection,const VdfMask & inputDependencyMask,const VdfOutput & output) const
```

Реализация для этой записи пока не установлена.

<a id="sym-766944"></a>

## VdfNode::ComputeOutputDependencyMasks

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/node.h, строка 397 · prototype

```
VDF_API void VdfNode::ComputeOutputDependencyMasks(const VdfConnection & inputConnection,const VdfMask & inputDependencyMask,VdfMaskedOutputVector * outputDependencies) const
```

Реализация для этой записи пока не установлена.

<a id="sym-766945"></a>

## VdfNode::ComputeInputDependencyMask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/node.h, строка 418 · prototype

```
VDF_API VdfMask::Bits VdfNode::ComputeInputDependencyMask(const VdfMaskedOutput & maskedOutput,const VdfConnection & inputConnection) const
```

Реализация для этой записи пока не установлена.

<a id="sym-766946"></a>

## VdfNode::ComputeInputDependencyMasks

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/node.h, строка 428 · prototype

```
VDF_API VdfConnectionAndMaskVector VdfNode::ComputeInputDependencyMasks(const VdfMaskedOutput & maskedOutput,bool skipAssociatedInputs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-766947"></a>

## VdfNode::ComputeInputDependencyRequest

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/node.h, строка 437 · prototype

```
VDF_API VdfConnectionAndMaskVector VdfNode::ComputeInputDependencyRequest(const VdfMaskedOutputVector & request) const
```

Реализация для этой записи пока не установлена.

<a id="sym-766948"></a>

## VdfNode::IsEqual

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/node.h, строка 446 · prototype

```
VDF_API bool VdfNode::IsEqual(const VdfNode & rhs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-766949"></a>

## VdfNode::VdfNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/node.h, строка 459 · prototype

```
VDF_API VdfNode::VdfNode(VdfNetwork * network)
```

Реализация для этой записи пока не установлена.

<a id="sym-766950"></a>

## VdfNode::_AppendInputs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/node.h, строка 467 · prototype

```
VDF_API void VdfNode::_AppendInputs(const VdfInputSpecs & inputSpecs,std::vector<VdfInput * > * resultingInputs=NULL)
```

Реализация для этой записи пока не установлена.

<a id="sym-766951"></a>

## VdfNode::_AppendOutputs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/node.h, строка 477 · prototype

```
VDF_API void VdfNode::_AppendOutputs(const VdfOutputSpecs & outputSpecs,std::vector<VdfOutput * > * resultingOutputs=NULL)
```

Реализация для этой записи пока не установлена.

<a id="sym-766952"></a>

## VdfNode::_IsDerivedEqual

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/node.h, строка 488 · prototype

```
VDF_API bool VdfNode::_IsDerivedEqual(const VdfNode & rhs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-766953"></a>

## VdfNode::_DidAddInputConnection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/node.h, строка 502 · prototype

```
VDF_API void VdfNode::_DidAddInputConnection(const VdfConnection * c,int atIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-766954"></a>

## VdfNode::_WillRemoveInputConnection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/node.h, строка 511 · prototype

```
VDF_API void VdfNode::_WillRemoveInputConnection(const VdfConnection * c)
```

Реализация для этой записи пока не установлена.

<a id="sym-766955"></a>

## VdfNode::~VdfNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/node.h, строка 522 · prototype

```
VDF_API VdfNode::~VdfNode()
```

Реализация для этой записи пока не установлена.

<a id="sym-766956"></a>

## VdfNode::_SetId

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/node.h, строка 526 · function

```
void VdfNode::_SetId(const VdfVersion version,const VdfIndex index)
```

AST · строки 526–528

```
527 Записывает в _id значение (static_cast<VdfId>(version) << 32) | static_cast<VdfId>(index)
```

<a id="sym-766957"></a>

## VdfNode::_AcquireInputAndOutputSpecsPointer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/node.h, строка 539 · prototype

```
VDF_API const VdfInputAndOutputSpecs * VdfNode::_AcquireInputAndOutputSpecsPointer(const VdfInputSpecs & inputSpecs,const VdfOutputSpecs & outputSpecs)
```

Реализация для этой записи пока не установлена.

<a id="sym-766958"></a>

## VdfNode::_ReleaseInputAndOutputSpecsPointer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/node.h, строка 550 · prototype

```
VDF_API void VdfNode::_ReleaseInputAndOutputSpecsPointer(const VdfInputAndOutputSpecs * specs)
```

Реализация для этой записи пока не установлена.

<a id="sym-766959"></a>

## VdfNode::_InitializeInputAndOutputSpecs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/node.h, строка 559 · prototype

```
VDF_API void VdfNode::_InitializeInputAndOutputSpecs(const VdfInputAndOutputSpecs * specs)
```

Реализация для этой записи пока не установлена.

<a id="sym-766960"></a>

## VdfNode::_ClearInputAndOutputSpecsPointer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/node.h, строка 569 · prototype

```
VDF_API void VdfNode::_ClearInputAndOutputSpecsPointer()
```

Реализация для этой записи пока не установлена.

<a id="sym-766961"></a>

## VdfNode::_ReplaceInputSpecs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/node.h, строка 575 · prototype

```
VDF_API void VdfNode::_ReplaceInputSpecs(const VdfInputSpecs & inputSpecs)
```

Реализация для этой записи пока не установлена.

<a id="sym-766962"></a>

## VdfNode::_GetMemoryUsage

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/node.h, строка 587 · function

```
size_t VdfNode::_GetMemoryUsage(const ClassType & c,size_t dynamicSize)
```

AST · строки 587–592

```
589 Возвращает c.BaseClassType::GetMemoryUsage() + (sizeof(ClassType) - sizeof(BaseClassType)) + dynamicSize
```

<a id="sym-766963"></a>

## VdfNode::_ComputeOutputDependencyMask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/node.h, строка 615 · prototype

```
VDF_API VdfMask VdfNode::_ComputeOutputDependencyMask(const VdfConnection & inputConnection,const VdfMask & inputDependencyMask,const VdfOutput & output) const
```

Реализация для этой записи пока не установлена.

<a id="sym-766964"></a>

## VdfNode::_ComputeOutputDependencyMasks

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/node.h, строка 628 · prototype

```
VDF_API bool VdfNode::_ComputeOutputDependencyMasks(const VdfConnection & inputConnection,const VdfMask & inputDependencyMask,VdfMaskedOutputVector * outputDependencies) const
```

Реализация для этой записи пока не установлена.

<a id="sym-766965"></a>

## VdfNode::_ComputeInputDependencyRequest

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/node.h, строка 640 · prototype

```
VDF_API VdfConnectionAndMaskVector VdfNode::_ComputeInputDependencyRequest(const VdfMaskedOutputVector & request) const
```

Реализация для этой записи пока не установлена.

<a id="sym-766966"></a>

## VdfNode::_ComputeInputDependencyMask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/node.h, строка 664 · prototype

```
VDF_API VdfMask::Bits VdfNode::_ComputeInputDependencyMask(const VdfMaskedOutput & maskedOutput,const VdfConnection & inputConnection) const
```

Реализация для этой записи пока не установлена.

<a id="sym-766967"></a>

## VdfNode::_ComputeInputDependencyMasks

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/node.h, строка 677 · prototype

```
VDF_API VdfConnectionAndMaskVector VdfNode::_ComputeInputDependencyMasks(const VdfMaskedOutput & maskedOutput,bool skipAssociatedInputs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-766968"></a>

## VdfNodeProcessInvalidationInterface::ProcessInvalidation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/nodeProcessInvalidationInterface.h, строка 34 · prototype

```
VDF_API void VdfNodeProcessInvalidationInterface::ProcessInvalidation(const VdfExecutorInterface * executor,const VdfNodeToInputPtrVectorMap & inputs)
```

Реализация для этой записи пока не установлена.

<a id="sym-766969"></a>

## VdfNodeProcessInvalidationInterface::ProcessInvalidation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/nodeProcessInvalidationInterface.h, строка 41 · prototype

```
VDF_API void VdfNodeProcessInvalidationInterface::ProcessInvalidation(const VdfExecutorInterface * executor,const VdfNodeProcessInvalidationInterface & node,const VdfInputPtrVector & inputs)
```

Реализация для этой записи пока не установлена.

<a id="sym-766970"></a>

## VdfNodeProcessInvalidationInterface::_ProcessInvalidation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/nodeProcessInvalidationInterface.h, строка 50 · prototype

```
void VdfNodeProcessInvalidationInterface::_ProcessInvalidation(const VdfInputPtrVector * inputs,const VdfExecutorInterface * executor) const
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-766971"></a>

## VdfNodeProcessInvalidationInterface::_ProcessInvalidationForEntry

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/nodeProcessInvalidationInterface.h, строка 57 · prototype

```
VDF_API void VdfNodeProcessInvalidationInterface::_ProcessInvalidationForEntry(const VdfExecutorInterface * executor,const VdfNodeToInputPtrVectorMap::value_type & entry)
```

Реализация для этой записи пока не установлена.

<a id="sym-766972"></a>

## VdfNodeProcessInvalidationInterface::~VdfNodeProcessInvalidationInterface

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/nodeProcessInvalidationInterface.h, строка 64 · prototype

```
VDF_API VdfNodeProcessInvalidationInterface::~VdfNodeProcessInvalidationInterface()
```

Реализация для этой записи пока не установлена.

<a id="sym-766973"></a>

## VdfNodeSet::VdfNodeSet

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/nodeSet.h, строка 30 · prototype

```
VdfNodeSet::VdfNodeSet()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-766974"></a>

## VdfNodeSet::IsEmpty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/nodeSet.h, строка 34 · function

```
bool VdfNodeSet::IsEmpty() const
```

AST · строки 34–36

```
35 Возвращает _bits.GetSize() == 0 || _bits.GetNumSet() == 0
```

<a id="sym-766975"></a>

## VdfNodeSet::GetSize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/nodeSet.h, строка 40 · function

```
size_t VdfNodeSet::GetSize() const
```

Возвращает результат _bits.GetNumSet без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–42

```
41 Возвращает _bits.GetNumSet()
```

<a id="sym-766976"></a>

## VdfNodeSet::Clear

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/nodeSet.h, строка 49 · prototype

```
VDF_API void VdfNodeSet::Clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-766977"></a>

## VdfNodeSet::Contains

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/nodeSet.h, строка 53 · function

```
bool VdfNodeSet::Contains(const VdfNode & node) const
```

AST · строки 53–55

```
54 Возвращает Contains(VdfNode::GetIndexFromId(node.GetId()))
```

<a id="sym-766978"></a>

## VdfNodeSet::Contains

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/nodeSet.h, строка 59 · function

```
bool VdfNodeSet::Contains(const VdfIndex index) const
```

AST · строки 59–61

```
60 Возвращает index < _bits.GetSize() ? _bits.IsSet(index) : false
```

<a id="sym-766979"></a>

## VdfNodeSet::Insert

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/nodeSet.h, строка 65 · prototype

```
void VdfNodeSet::Insert(const VdfNode & node)
```

[Разбор связанной реализации](symbols-0767.md#sym-766986)

Комментарий исходника

```
Inserts \p node into the set.
```

<a id="sym-766980"></a>

## VdfNodeSet::Insert

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/nodeSet.h, строка 70 · prototype

```
VDF_API void VdfNodeSet::Insert(const VdfNodeSet & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-766981"></a>

## VdfNodeSet::Remove

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/nodeSet.h, строка 77 · prototype

```
VDF_API bool VdfNodeSet::Remove(const VdfNode & node)
```

Реализация для этой записи пока не установлена.

<a id="sym-766982"></a>

## VdfNodeSet::begin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/nodeSet.h, строка 86 · function

```
const_iterator VdfNodeSet::begin() const
```

AST · строки 86–88

```
87 Возвращает _bits.GetAllSetView().begin()
```

<a id="sym-766983"></a>

## VdfNodeSet::end

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/nodeSet.h, строка 92 · function

```
const_iterator VdfNodeSet::end() const
```

AST · строки 92–94

```
93 Возвращает _bits.GetAllSetView().end()
```

<a id="sym-766984"></a>

## swap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/nodeSet.h, строка 98 · function

```
void swap(VdfNodeSet & lhs,VdfNodeSet & rhs)
```

Передаёт управление lhs._bits.Swap с аргументами rhs._bits. Сам вызов записан как отдельная инструкция.

AST · строки 98–100

```
99 Вызывает lhs._bits.Swap(rhs._bits)
```

<a id="sym-766985"></a>

## VdfNodeSet::_Grow

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/nodeSet.h, строка 107 · prototype

```
VDF_API void VdfNodeSet::_Grow(size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-766986"></a>

## VdfNodeSet::Insert

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/nodeSet.h, строка 116 · function

```
void VdfNodeSet::Insert(const VdfNode & node)
```

AST · строки 116–127

```
120 Объявляет — const VdfIndex index = VdfNode::GetIndexFromId(node.GetId());
121 Если (index >= _bits.GetSize())
122   Вызывает _Grow(index + 1)
126 Вызывает _bits.Set(index)
```

<a id="sym-766987"></a>

## VdfObjectPtr::VdfObjectPtr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/object.h, строка 56 · function

```
VdfObjectPtr::VdfObjectPtr()
```

AST · строки 56–59

```
57 Инициализирует — : _node(NULL), _type(Undefined), _isConst(false)
59 Пустое тело функции.
```

<a id="sym-766988"></a>

## VdfObjectPtr::VdfObjectPtr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/object.h, строка 63 · function

```
VdfObjectPtr::VdfObjectPtr(VdfNode * node)
```

AST · строки 63–66

```
64 Инициализирует — : _node(node), _type(Node), _isConst(false)
66 Пустое тело функции.
```

<a id="sym-766989"></a>

## VdfObjectPtr::VdfObjectPtr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/object.h, строка 70 · function

```
VdfObjectPtr::VdfObjectPtr(const VdfNode * node)
```

AST · строки 70–73

```
71 Инициализирует — : _constNode(node), _type(Node), _isConst(true)
73 Пустое тело функции.
```

<a id="sym-766990"></a>

## VdfObjectPtr::VdfObjectPtr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/object.h, строка 77 · function

```
VdfObjectPtr::VdfObjectPtr(VdfConnection * connection)
```

AST · строки 77–80

```
78 Инициализирует — : _connection(connection), _type(Connection), _isConst(false)
80 Пустое тело функции.
```

<a id="sym-766991"></a>

## VdfObjectPtr::VdfObjectPtr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/object.h, строка 84 · function

```
VdfObjectPtr::VdfObjectPtr(const VdfConnection * connection)
```

AST · строки 84–87

```
85 Инициализирует — : _constConnection(connection), _type(Connection), _isConst(true)
87 Пустое тело функции.
```

<a id="sym-766992"></a>

## VdfObjectPtr::VdfObjectPtr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/object.h, строка 91 · function

```
VdfObjectPtr::VdfObjectPtr(VdfInput * input)
```

AST · строки 91–94

```
92 Инициализирует — : _input(input), _type(Input), _isConst(false)
94 Пустое тело функции.
```

<a id="sym-766993"></a>

## VdfObjectPtr::VdfObjectPtr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/object.h, строка 98 · function

```
VdfObjectPtr::VdfObjectPtr(const VdfInput * input)
```

AST · строки 98–101

```
99 Инициализирует — : _constInput(input), _type(Input), _isConst(true)
101 Пустое тело функции.
```

<a id="sym-766994"></a>

## VdfObjectPtr::VdfObjectPtr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/object.h, строка 105 · function

```
VdfObjectPtr::VdfObjectPtr(VdfOutput * output)
```

AST · строки 105–108

```
106 Инициализирует — : _output(output), _type(Output), _isConst(false)
108 Пустое тело функции.
```

<a id="sym-766995"></a>

## VdfObjectPtr::VdfObjectPtr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/object.h, строка 112 · function

```
VdfObjectPtr::VdfObjectPtr(const VdfOutput * output)
```

AST · строки 112–115

```
113 Инициализирует — : _constOutput(output), _type(Output), _isConst(true)
115 Пустое тело функции.
```

<a id="sym-766996"></a>

## VdfObjectPtr::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/object.h, строка 119 · function

```
VdfObjectPtr & VdfObjectPtr::operator =(const VdfObjectPtr & rhs)
```

Границы Ctags · строки 119–126

```
121 Записывает в _node значение rhs._node
122 Записывает в _type значение rhs._type
123 Записывает в _isConst значение rhs._isConst
125 Возвращает *this
```

<a id="sym-766997"></a>

## VdfObjectPtr::operator <

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/object.h, строка 130 · function

```
bool VdfObjectPtr::operator <(const VdfObjectPtr & rhs) const
```

Результат определяет оператор < для левого операнда _node и правого операнда rhs._node.

AST · строки 130–133

```
132 Возвращает _node < rhs._node
```

<a id="sym-766998"></a>

## VdfObjectPtr::operator <=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/object.h, строка 135 · function

```
bool VdfObjectPtr::operator <=(const VdfObjectPtr & rhs) const
```

AST · строки 135–138

```
137 Возвращает !(rhs < *this)
```

<a id="sym-766999"></a>

## VdfObjectPtr::operator >

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/object.h, строка 142 · function

```
bool VdfObjectPtr::operator >(const VdfObjectPtr & rhs) const
```

AST · строки 142–145

```
144 Возвращает rhs < *this
```

<a id="sym-767000"></a>

## VdfObjectPtr::operator >=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/object.h, строка 147 · function

```
bool VdfObjectPtr::operator >=(const VdfObjectPtr & rhs) const
```

AST · строки 147–150

```
149 Возвращает !(*this < rhs)
```

