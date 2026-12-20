# Записи 767001–768000

[По модулям](README.md) · [Предыдущий том](symbols-0767.md) · [Следующий том](symbols-0769.md)

<a id="sym-767001"></a>

## VdfObjectPtr::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/object.h, строка 154 · function

```
bool VdfObjectPtr::operator ==(const VdfObjectPtr & rhs) const
```

AST · строки 154–158

```
156 Возвращает _type == rhs._type && _node == rhs._node
```

<a id="sym-767002"></a>

## VdfObjectPtr::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/object.h, строка 162 · function

```
bool VdfObjectPtr::operator !=(const VdfObjectPtr & rhs) const
```

AST · строки 162–165

```
164 Возвращает !(*this == rhs)
```

<a id="sym-767003"></a>

## VdfObjectPtr::HashFunctor::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/object.h, строка 171 · function

```
size_t VdfObjectPtr::HashFunctor::operator ()(const VdfObjectPtr & obj) const
```

AST · строки 171–174

```
173 Возвращает (size_t)obj._node
```

<a id="sym-767004"></a>

## VdfObjectPtr::operator bool

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/object.h, строка 179 · function

```
VdfObjectPtr::operator bool() const
```

Границы Ctags · строки 179–182

```
181 Возвращает _node
```

<a id="sym-767005"></a>

## VdfObjectPtr::GetType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/object.h, строка 186 · function

```
Type VdfObjectPtr::GetType() const
```

AST · строки 186–189

```
188 Возвращает _type
```

<a id="sym-767006"></a>

## VdfObjectPtr::IsConst

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/object.h, строка 193 · function

```
bool VdfObjectPtr::IsConst() const
```

AST · строки 193–196

```
195 Возвращает _isConst
```

<a id="sym-767007"></a>

## VdfObjectPtr::IsNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/object.h, строка 200 · function

```
bool VdfObjectPtr::IsNode() const
```

Результат определяет оператор == для левого операнда _type и правого операнда Node.

AST · строки 200–203

```
202 Возвращает _type == Node
```

<a id="sym-767008"></a>

## VdfObjectPtr::IsConnection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/object.h, строка 207 · function

```
bool VdfObjectPtr::IsConnection() const
```

Результат определяет оператор == для левого операнда _type и правого операнда Connection.

AST · строки 207–210

```
209 Возвращает _type == Connection
```

<a id="sym-767009"></a>

## VdfObjectPtr::IsInput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/object.h, строка 214 · function

```
bool VdfObjectPtr::IsInput() const
```

Результат определяет оператор == для левого операнда _type и правого операнда Input.

AST · строки 214–217

```
216 Возвращает _type == Input
```

<a id="sym-767010"></a>

## VdfObjectPtr::IsOutput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/object.h, строка 221 · function

```
bool VdfObjectPtr::IsOutput() const
```

Результат определяет оператор == для левого операнда _type и правого операнда Output.

AST · строки 221–224

```
223 Возвращает _type == Output
```

<a id="sym-767011"></a>

## VdfObjectPtr::GetNonConstNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/object.h, строка 229 · function

```
VdfNode * VdfObjectPtr::GetNonConstNode() const
```

AST · строки 229–234

```
231 Вызывает TF_AXIOM(IsNode())
232 Вызывает TF_AXIOM(!IsConst())
233 Возвращает _node
```

<a id="sym-767012"></a>

## VdfObjectPtr::GetNonConstConnection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/object.h, строка 239 · function

```
VdfConnection * VdfObjectPtr::GetNonConstConnection() const
```

AST · строки 239–244

```
241 Вызывает TF_AXIOM(IsConnection())
242 Вызывает TF_AXIOM(!IsConst())
243 Возвращает _connection
```

<a id="sym-767013"></a>

## VdfObjectPtr::GetNonConstInput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/object.h, строка 249 · function

```
VdfInput * VdfObjectPtr::GetNonConstInput() const
```

AST · строки 249–254

```
251 Вызывает TF_AXIOM(IsInput())
252 Вызывает TF_AXIOM(!IsConst())
253 Возвращает _input
```

<a id="sym-767014"></a>

## VdfObjectPtr::GetNonConstOutput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/object.h, строка 259 · function

```
VdfOutput * VdfObjectPtr::GetNonConstOutput() const
```

AST · строки 259–264

```
261 Вызывает TF_AXIOM(IsOutput())
262 Вызывает TF_AXIOM(!IsConst())
263 Возвращает _output
```

<a id="sym-767015"></a>

## VdfObjectPtr::GetNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/object.h, строка 268 · function

```
const VdfNode & VdfObjectPtr::GetNode() const
```

Границы Ctags · строки 268–272

```
270 Вызывает TF_AXIOM(IsNode())
271 Возвращает *_constNode
```

<a id="sym-767016"></a>

## VdfObjectPtr::GetConnection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/object.h, строка 277 · function

```
const VdfConnection & VdfObjectPtr::GetConnection() const
```

Границы Ctags · строки 277–281

```
279 Вызывает TF_AXIOM(IsConnection())
280 Возвращает *_constConnection
```

<a id="sym-767017"></a>

## VdfObjectPtr::GetInput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/object.h, строка 285 · function

```
const VdfInput & VdfObjectPtr::GetInput() const
```

Границы Ctags · строки 285–289

```
287 Вызывает TF_AXIOM(IsInput())
288 Возвращает *_constInput
```

<a id="sym-767018"></a>

## VdfObjectPtr::GetOutput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/object.h, строка 294 · function

```
const VdfOutput & VdfObjectPtr::GetOutput() const
```

Границы Ctags · строки 294–298

```
296 Вызывает TF_AXIOM(IsOutput())
297 Возвращает *_constOutput
```

<a id="sym-767019"></a>

## VdfObjectPtr::GetIfNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/object.h, строка 303 · function

```
const VdfNode * VdfObjectPtr::GetIfNode() const
```

AST · строки 303–306

```
305 Возвращает IsNode() ? _constNode : NULL
```

<a id="sym-767020"></a>

## VdfObjectPtr::GetIfConnection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/object.h, строка 311 · function

```
const VdfConnection * VdfObjectPtr::GetIfConnection() const
```

AST · строки 311–314

```
313 Возвращает IsConnection() ? _constConnection : NULL
```

<a id="sym-767021"></a>

## VdfObjectPtr::GetIfInput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/object.h, строка 319 · function

```
const VdfInput * VdfObjectPtr::GetIfInput() const
```

AST · строки 319–322

```
321 Возвращает IsInput() ? _constInput : NULL
```

<a id="sym-767022"></a>

## VdfObjectPtr::GetIfOutput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/object.h, строка 327 · function

```
const VdfOutput * VdfObjectPtr::GetIfOutput() const
```

AST · строки 327–330

```
329 Возвращает IsOutput() ? _constOutput : NULL
```

<a id="sym-767023"></a>

## VdfObjectPtr::GetIfNonConstNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/object.h, строка 335 · function

```
VdfNode * VdfObjectPtr::GetIfNonConstNode() const
```

AST · строки 335–338

```
337 Возвращает (!IsConst() && IsNode()) ? _node : NULL
```

<a id="sym-767024"></a>

## VdfObjectPtr::GetIfNonConstConnection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/object.h, строка 343 · function

```
VdfConnection * VdfObjectPtr::GetIfNonConstConnection() const
```

AST · строки 343–346

```
345 Возвращает (!IsConst() && IsConnection()) ? _connection : NULL
```

<a id="sym-767025"></a>

## VdfObjectPtr::GetIfNonConstInput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/object.h, строка 351 · function

```
VdfInput * VdfObjectPtr::GetIfNonConstInput() const
```

AST · строки 351–354

```
353 Возвращает (!IsConst() && IsInput()) ? _input : NULL
```

<a id="sym-767026"></a>

## VdfObjectPtr::GetIfNonConstOutput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/object.h, строка 359 · function

```
VdfOutput * VdfObjectPtr::GetIfNonConstOutput() const
```

AST · строки 359–362

```
361 Возвращает (!IsConst() && IsOutput()) ? _output : NULL
```

<a id="sym-767027"></a>

## VdfObjectPtr::GetOwningNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/object.h, строка 369 · prototype

```
VDF_API const VdfNode * VdfObjectPtr::GetOwningNode() const
```

Реализация для этой записи пока не установлена.

<a id="sym-767028"></a>

## VdfObjectPtr::GetDebugName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/object.h, строка 374 · prototype

```
VDF_API std::string VdfObjectPtr::GetDebugName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-767029"></a>

## VdfObjectPtr::GetIdentity

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/object.h, строка 378 · function

```
const void * VdfObjectPtr::GetIdentity() const
```

AST · строки 378–383

```
382 Возвращает _constNode
```

<a id="sym-767030"></a>

## VdfOutput::VdfOutput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/output.h, строка 38 · prototype

```
VDF_API VdfOutput::VdfOutput(VdfNode & owner,int specIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-767031"></a>

## VdfOutput::~VdfOutput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/output.h, строка 43 · prototype

```
VDF_API VdfOutput::~VdfOutput()
```

Реализация для этой записи пока не установлена.

<a id="sym-767032"></a>

## VdfOutput::GetConnections

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/output.h, строка 47 · function

```
const VdfConnectionVector & VdfOutput::GetConnections() const
```

Границы Ctags · строки 47–47

```
47 Возвращает _connections
```

<a id="sym-767033"></a>

## VdfOutput::GetNumConnections

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/output.h, строка 51 · function

```
size_t VdfOutput::GetNumConnections() const
```

Возвращает результат _connections.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–53

```
52 Возвращает _connections.size()
```

<a id="sym-767034"></a>

## VdfOutput::GetNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/output.h, строка 57 · function

```
const VdfNode & VdfOutput::GetNode() const
```

Границы Ctags · строки 57–57

```
57 Возвращает _owner
```

<a id="sym-767035"></a>

## VdfOutput::GetNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/output.h, строка 61 · function

```
VdfNode & VdfOutput::GetNode()
```

Границы Ctags · строки 61–61

```
61 Возвращает _owner
```

<a id="sym-767036"></a>

## VdfOutput::GetName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/output.h, строка 66 · prototype

```
VDF_API const TfToken & VdfOutput::GetName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-767037"></a>

## VdfOutput::SetAssociatedInput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/output.h, строка 72 · prototype

```
VDF_API void VdfOutput::SetAssociatedInput(const VdfInput * input)
```

Реализация для этой записи пока не установлена.

<a id="sym-767038"></a>

## VdfOutput::GetAssociatedInput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/output.h, строка 76 · function

```
const VdfInput * VdfOutput::GetAssociatedInput() const
```

AST · строки 76–78

```
77 Возвращает _associatedInput
```

<a id="sym-767039"></a>

## VdfOutput::GetAffectsMask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/output.h, строка 85 · function

```
const VdfMask * VdfOutput::GetAffectsMask() const
```

AST · строки 85–87

```
86 Возвращает _affectsMask.IsEmpty() ? nullptr : &_affectsMask
```

<a id="sym-767040"></a>

## VdfOutput::SetAffectsMask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/output.h, строка 95 · prototype

```
VDF_API void VdfOutput::SetAffectsMask(const VdfMask & mask)
```

Реализация для этой записи пока не установлена.

<a id="sym-767041"></a>

## VdfOutput::GetId

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/output.h, строка 100 · function

```
VdfId VdfOutput::GetId() const
```

AST · строки 100–102

```
101 Возвращает _id
```

<a id="sym-767042"></a>

## VdfOutput::GetIndexFromId

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/output.h, строка 109 · function

```
VdfIndex VdfOutput::GetIndexFromId(const VdfId id)
```

AST · строки 109–111

```
110 Возвращает static_cast<VdfIndex>(id)
```

<a id="sym-767043"></a>

## VdfOutput::GetVersionFromId

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/output.h, строка 118 · function

```
VdfVersion VdfOutput::GetVersionFromId(const VdfId id)
```

AST · строки 118–120

```
119 Возвращает static_cast<VdfVersion>(id >> 32)
```

<a id="sym-767044"></a>

## VdfOutput::GetSpec

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/output.h, строка 125 · prototype

```
VDF_API const VdfOutputSpec & VdfOutput::GetSpec() const
```

Реализация для этой записи пока не установлена.

<a id="sym-767045"></a>

## VdfOutput::GetDebugName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/output.h, строка 133 · prototype

```
VDF_API std::string VdfOutput::GetDebugName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-767046"></a>

## VdfOutput::GetNumDataEntries

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/output.h, строка 142 · prototype

```
VDF_API int VdfOutput::GetNumDataEntries() const
```

Реализация для этой записи пока не установлена.

<a id="sym-767047"></a>

## VdfOutput::_Connect

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/output.h, строка 156 · prototype

```
VdfConnection * VdfOutput::_Connect(VdfNode * node,const TfToken & inputName,const VdfMask & mask,int atIndex)
```

Комментарий исходника

```
Connects \p node's input named \p inputName to this output with a
given \p mask.  If \p atIndex is >= 0 the connection will be placed at
index \p atIndex on the target input.  Otherwise the connection will
be appended at the end.
```

<a id="sym-767048"></a>

## VdfOutput::_RemoveConnection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/output.h, строка 162 · prototype

```
void VdfOutput::_RemoveConnection(VdfConnection * connection)
```

Комментарий исходника

```
Removes \p connection from this output.
```

<a id="sym-767049"></a>

## VdfOutputSpec::New

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/outputSpec.h, строка 45 · function

```
VdfOutputSpec * VdfOutputSpec::New(const TfToken & name)
```

AST · строки 45–47

```
46 Возвращает new VdfOutputSpec(_GenerateTypeInfo<T>(), name)
```

<a id="sym-767050"></a>

## VdfOutputSpec::New

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/outputSpec.h, строка 50 · prototype

```
VDF_API VdfOutputSpec * VdfOutputSpec::New(TfType type,const TfToken & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-767051"></a>

## VdfOutputSpec::~VdfOutputSpec

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/outputSpec.h, строка 53 · prototype

```
VDF_API VdfOutputSpec::~VdfOutputSpec()
```

Реализация для этой записи пока не установлена.

<a id="sym-767052"></a>

## VdfOutputSpec::GetTypeName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/outputSpec.h, строка 57 · prototype

```
VDF_API std::string VdfOutputSpec::GetTypeName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-767053"></a>

## VdfOutputSpec::GetType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/outputSpec.h, строка 60 · function

```
TfType VdfOutputSpec::GetType() const
```

AST · строки 60–60

```
60 Возвращает _typeinfo->type
```

<a id="sym-767054"></a>

## VdfOutputSpec::GetName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/outputSpec.h, строка 63 · function

```
const TfToken & VdfOutputSpec::GetName() const
```

Границы Ctags · строки 63–63

```
63 Возвращает _name
```

<a id="sym-767055"></a>

## VdfOutputSpec::AllocateCache

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/outputSpec.h, строка 67 · prototype

```
VDF_API VdfVector * VdfOutputSpec::AllocateCache() const
```

Реализация для этой записи пока не установлена.

<a id="sym-767056"></a>

## VdfOutputSpec::ResizeCache

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/outputSpec.h, строка 71 · prototype

```
VDF_API void VdfOutputSpec::ResizeCache(VdfVector * vector,const VdfMask::Bits & bits) const
```

Реализация для этой записи пока не установлена.

<a id="sym-767057"></a>

## VdfOutputSpec::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/outputSpec.h, строка 75 · function

```
bool VdfOutputSpec::operator ==(const VdfOutputSpec & rhs) const
```

AST · строки 75–77

```
76 Возвращает GetType() == rhs.GetType() && _name == rhs._name
```

<a id="sym-767058"></a>

## VdfOutputSpec::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/outputSpec.h, строка 78 · function

```
bool VdfOutputSpec::operator !=(const VdfOutputSpec & rhs) const
```

AST · строки 78–80

```
79 Возвращает !(*this == rhs)
```

<a id="sym-767059"></a>

## VdfOutputSpec::GetHash

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/outputSpec.h, строка 84 · prototype

```
VDF_API size_t VdfOutputSpec::GetHash() const
```

Реализация для этой записи пока не установлена.

<a id="sym-767060"></a>

## VdfOutputSpec::VdfOutputSpec

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/outputSpec.h, строка 88 · function

```
VdfOutputSpec::VdfOutputSpec(const Vdf_OutputSpecTypeInfo * typeinfo,const TfToken & name)
```

AST · строки 88–93

```
91 Инициализирует — : _typeinfo(typeinfo) , _name(name)
93 Пустое тело функции.
```

<a id="sym-767061"></a>

## VdfOutputSpec::_AllocateCache

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/outputSpec.h, строка 96 · function

```
VdfVector * VdfOutputSpec::_AllocateCache()
```

AST · строки 96–98

```
97 Возвращает new VdfTypedVector<T>()
```

<a id="sym-767062"></a>

## VdfOutputSpec::_ResizeCache

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/outputSpec.h, строка 101 · function

```
void VdfOutputSpec::_ResizeCache(VdfVector * cache,const VdfMask::Bits & bits)
```

AST · строки 101–103

```
102 Вызывает cache->Resize<T>(bits)
```

<a id="sym-767063"></a>

## VdfOutputSpec::_GenerateTypeInfo

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/outputSpec.h, строка 107 · function

```
const Vdf_OutputSpecTypeInfo * VdfOutputSpec::_GenerateTypeInfo()
```

AST · строки 107–112

```
108 Объявляет — static const Vdf_OutputSpecTypeInfo ti = { TfType::Find<T>(), _AllocateCache<T>, _ResizeCache<T> };
111 Возвращает &ti
```

<a id="sym-767064"></a>

## VdfOutputSpec::_RegisterType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/outputSpec.h, строка 118 · prototype

```
VDF_API void VdfOutputSpec::_RegisterType(const Vdf_OutputSpecTypeInfo *)
```

Реализация для этой записи пока не установлена.

<a id="sym-767065"></a>

## VdfOutputSpec::_RegisterType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/outputSpec.h, строка 121 · function

```
void VdfOutputSpec::_RegisterType()
```

AST · строки 121–123

```
122 Вызывает _RegisterType(_GenerateTypeInfo<T>())
```

<a id="sym-767066"></a>

## VdfParallelDataManagerVector::VdfParallelDataManagerVector

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelDataManagerVector.h, строка 71 · function

```
VdfParallelDataManagerVector::VdfParallelDataManagerVector()
```

AST · строки 71–71

```
71 Инициализирует — : _data(nullptr)
71 Пустое тело функции.
```

<a id="sym-767067"></a>

## VdfParallelDataManagerVector::~VdfParallelDataManagerVector

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelDataManagerVector.h, строка 76 · prototype

```
VDF_API VdfParallelDataManagerVector::~VdfParallelDataManagerVector()
```

Реализация для этой записи пока не установлена.

<a id="sym-767068"></a>

## VdfParallelDataManagerVector::Resize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelDataManagerVector.h, строка 84 · prototype

```
VDF_API void VdfParallelDataManagerVector::Resize(const VdfNetwork & network)
```

Реализация для этой записи пока не установлена.

<a id="sym-767069"></a>

## VdfParallelDataManagerVector::IsValidDataHandle

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelDataManagerVector.h, строка 92 · function

```
bool VdfParallelDataManagerVector::IsValidDataHandle(const DataHandle handle) const
```

Результат определяет оператор != для левого операнда handle и правого операнда Vdf_ParallelExecutorDataVector::InvalidHandle.

AST · строки 92–94

```
93 Возвращает handle != Vdf_ParallelExecutorDataVector::InvalidHandle
```

<a id="sym-767070"></a>

## VdfParallelDataManagerVector::GetOrCreateDataHandle

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelDataManagerVector.h, строка 105 · function

```
DataHandle VdfParallelDataManagerVector::GetOrCreateDataHandle(const VdfId outputId) const
```

Возвращает результат _data->GetOrCreateDataHandle с аргументами outputId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 105–107

```
106 Возвращает _data->GetOrCreateDataHandle(outputId)
```

<a id="sym-767071"></a>

## VdfParallelDataManagerVector::GetDataHandle

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelDataManagerVector.h, строка 113 · function

```
DataHandle VdfParallelDataManagerVector::GetDataHandle(const VdfId outputId) const
```

AST · строки 113–117

```
114 Возвращает _data ? _data->GetDataHandle(outputId) : Vdf_ParallelExecutorDataVector::InvalidHandle
```

<a id="sym-767072"></a>

## VdfParallelDataManagerVector::GetPrivateBufferData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelDataManagerVector.h, строка 124 · function

```
VdfExecutorBufferData * VdfParallelDataManagerVector::GetPrivateBufferData(const DataHandle handle) const
```

Возвращает результат _data->GetPrivateBufferData с аргументами handle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–126

```
125 Возвращает _data->GetPrivateBufferData(handle)
```

<a id="sym-767073"></a>

## VdfParallelDataManagerVector::GetScratchBufferData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelDataManagerVector.h, строка 133 · function

```
VdfExecutorBufferData * VdfParallelDataManagerVector::GetScratchBufferData(const DataHandle handle) const
```

Возвращает результат _data->GetScratchBufferData с аргументами handle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 133–135

```
134 Возвращает _data->GetScratchBufferData(handle)
```

<a id="sym-767074"></a>

## VdfParallelDataManagerVector::GetPublicBufferData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelDataManagerVector.h, строка 142 · function

```
VdfExecutorBufferData * VdfParallelDataManagerVector::GetPublicBufferData(const DataHandle handle) const
```

Возвращает результат _data->GetPublicBufferData с аргументами handle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 142–144

```
143 Возвращает _data->GetPublicBufferData(handle)
```

<a id="sym-767075"></a>

## VdfParallelDataManagerVector::PublishPrivateBufferData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelDataManagerVector.h, строка 154 · function

```
void VdfParallelDataManagerVector::PublishPrivateBufferData(const DataHandle handle) const
```

Передаёт управление _data->PublishPrivateBufferData с аргументами handle. Сам вызов записан как отдельная инструкция.

AST · строки 154–156

```
155 Вызывает _data->PublishPrivateBufferData(handle)
```

<a id="sym-767076"></a>

## VdfParallelDataManagerVector::PublishScratchBufferData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelDataManagerVector.h, строка 166 · function

```
void VdfParallelDataManagerVector::PublishScratchBufferData(const DataHandle handle) const
```

Передаёт управление _data->PublishScratchBufferData с аргументами handle. Сам вызов записан как отдельная инструкция.

AST · строки 166–168

```
167 Вызывает _data->PublishScratchBufferData(handle)
```

<a id="sym-767077"></a>

## VdfParallelDataManagerVector::GetTransferredBufferData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelDataManagerVector.h, строка 177 · function

```
VdfExecutorBufferData * VdfParallelDataManagerVector::GetTransferredBufferData(const DataHandle handle) const
```

Возвращает результат _data->GetTransferredBufferData с аргументами handle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 177–180

```
179 Возвращает _data->GetTransferredBufferData(handle)
```

<a id="sym-767078"></a>

## VdfParallelDataManagerVector::TransferBufferData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelDataManagerVector.h, строка 194 · function

```
bool VdfParallelDataManagerVector::TransferBufferData(const DataHandle handle,VdfVector * value,const VdfMask & mask)
```

Возвращает результат _data->TransferBufferData с аргументами handle, value, mask. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 194–199

```
198 Возвращает _data->TransferBufferData(handle, value, mask)
```

<a id="sym-767079"></a>

## VdfParallelDataManagerVector::ResetTransferredBufferData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelDataManagerVector.h, строка 208 · function

```
void VdfParallelDataManagerVector::ResetTransferredBufferData(const DataHandle handle)
```

Передаёт управление _data->ResetTransferredBufferData с аргументами handle. Сам вызов записан как отдельная инструкция.

AST · строки 208–210

```
209 Вызывает _data->ResetTransferredBufferData(handle)
```

<a id="sym-767080"></a>

## VdfParallelDataManagerVector::GetInvalidationData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelDataManagerVector.h, строка 218 · function

```
VdfExecutorInvalidationData * VdfParallelDataManagerVector::GetInvalidationData(const DataHandle handle) const
```

Возвращает результат _data->GetInvalidationData с аргументами handle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 218–221

```
220 Возвращает _data->GetInvalidationData(handle)
```

<a id="sym-767081"></a>

## VdfParallelDataManagerVector::GetInvalidationTimestamp

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelDataManagerVector.h, строка 233 · function

```
VdfInvalidationTimestamp VdfParallelDataManagerVector::GetInvalidationTimestamp(const DataHandle handle) const
```

Возвращает результат _data->GetInvalidationTimestamp с аргументами handle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 233–236

```
235 Возвращает _data->GetInvalidationTimestamp(handle)
```

<a id="sym-767082"></a>

## VdfParallelDataManagerVector::SetInvalidationTimestamp

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelDataManagerVector.h, строка 243 · function

```
void VdfParallelDataManagerVector::SetInvalidationTimestamp(const DataHandle handle,VdfInvalidationTimestamp timestamp)
```

Передаёт управление _data->SetInvalidationTimestamp с аргументами handle, timestamp. Сам вызов записан как отдельная инструкция.

AST · строки 243–247

```
246 Вызывает _data->SetInvalidationTimestamp(handle, timestamp)
```

<a id="sym-767083"></a>

## VdfParallelDataManagerVector::IsTouched

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelDataManagerVector.h, строка 252 · function

```
bool VdfParallelDataManagerVector::IsTouched(const VdfId outputId) const
```

Возвращает результат _data->IsTouched с аргументами outputId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 252–254

```
253 Возвращает _data->IsTouched(outputId)
```

<a id="sym-767084"></a>

## VdfParallelDataManagerVector::Touch

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelDataManagerVector.h, строка 259 · function

```
void VdfParallelDataManagerVector::Touch(const VdfId outputId) const
```

Передаёт управление _data->Touch с аргументами outputId. Сам вызов записан как отдельная инструкция.

AST · строки 259–261

```
260 Вызывает _data->Touch(outputId)
```

<a id="sym-767085"></a>

## VdfParallelDataManagerVector::Untouch

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelDataManagerVector.h, строка 266 · function

```
bool VdfParallelDataManagerVector::Untouch(const VdfId outputId)
```

Возвращает результат _data->Untouch с аргументами outputId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 266–268

```
267 Возвращает _data->Untouch(outputId)
```

<a id="sym-767086"></a>

## VdfParallelDataManagerVector::ClearDataForOutput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelDataManagerVector.h, строка 276 · prototype

```
VDF_API void VdfParallelDataManagerVector::ClearDataForOutput(const VdfId outputId)
```

Реализация для этой записи пока не установлена.

<a id="sym-767087"></a>

## VdfParallelDataManagerVector::Clear

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelDataManagerVector.h, строка 284 · prototype

```
VDF_API void VdfParallelDataManagerVector::Clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-767088"></a>

## VdfParallelDataManagerVector::IsEmpty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelDataManagerVector.h, строка 288 · function

```
bool VdfParallelDataManagerVector::IsEmpty() const
```

AST · строки 288–290

```
289 Возвращает !_data || _data->GetNumData() == 0
```

<a id="sym-767089"></a>

## VdfParallelExecutorDataManager::GetInputValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorDataManager.h, строка 67 · prototype

```
VdfVector * VdfParallelExecutorDataManager::GetInputValue(const VdfConnection & connection,const VdfMask & mask) const
```

[Разбор связанной реализации](symbols-0768.md#sym-767107)

Комментарий исходника

```
Returns the input value flowing across the given \p connection with the
given \p mask.  If the the cache is not valid, or if the cache does not
contain all the elements in \p mask, returns NULL. If no output data
exists for \p output, it will not be created.
```

<a id="sym-767090"></a>

## VdfParallelExecutorDataManager::GetOutputValueForReading

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorDataManager.h, строка 76 · prototype

```
VdfVector * VdfParallelExecutorDataManager::GetOutputValueForReading(const DataHandle dataHandle,const VdfMask & mask) const
```

[Разбор связанной реализации](symbols-0768.md#sym-767108)

Комментарий исходника

```
Returns the cached value for a given \p output and \p mask.  If the the
cache is not valid, or if the cache does not contain all the elements in
\p mask, returns NULL.  If no output data exists for \p output, it will
not be created.
```

<a id="sym-767091"></a>

## VdfParallelExecutorDataManager::GetOrCreateOutputValueForWriting

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorDataManager.h, строка 82 · prototype

```
VdfVector * VdfParallelExecutorDataManager::GetOrCreateOutputValueForWriting(const VdfOutput & output,const DataHandle dataHandle) const
```

[Разбор связанной реализации](symbols-0768.md#sym-767109)

Комментарий исходника

```
Returns a new or existing output value.
```

<a id="sym-767092"></a>

## VdfParallelExecutorDataManager::SetOutputValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorDataManager.h, строка 99 · prototype

```
void VdfParallelExecutorDataManager::SetOutputValue(const VdfOutput & output,const VdfVector & value,const VdfMask & mask)
```

[Разбор связанной реализации](symbols-0768.md#sym-767110)

Комментарий исходника

```
Sets the cached value for a given \p output, creating the output cache
if necessary.

If the output already contains data, it will be merged with the new
data as indicated by \p value and \p mask.

This method provides very limited thread-safety: It is safe to call
this method if the data manager is already sized appropriately, and
during a round of evaluation, data is set no more than once per
individual output. It is not safe to call this method concurrently on
the same output, including an output that may have its value mutated as
part of a concurrent round of evaluation.
```

<a id="sym-767093"></a>

## VdfParallelExecutorDataManager::TakeOutputValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorDataManager.h, строка 113 · prototype

```
bool VdfParallelExecutorDataManager::TakeOutputValue(const VdfOutput & output,VdfVector * value,const VdfMask & mask)
```

[Разбор связанной реализации](symbols-0768.md#sym-767111)

Комментарий исходника

```
Transfers the ownership of \p value to the given \p output. Returns
\c true if this succeeds. The output will assume responsibility for the
lifetime management of \p value, if successful. Otherwise, the call site
maintains this responsibility.

If a value has previously been transferred to this \p output, the
method will fail to transfer the ownership of this \p value and return
\c false.
```

<a id="sym-767094"></a>

## VdfParallelExecutorDataManager::SetReferenceOutputValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorDataManager.h, строка 121 · prototype

```
void VdfParallelExecutorDataManager::SetReferenceOutputValue(const VdfVector * sourceValue,const VdfId destOutputId) const
```

[Разбор связанной реализации](symbols-0768.md#sym-767112)

Комментарий исходника

```
Called to set destOutput's buffer output to be a reference to the
\p sourceValue.
```

<a id="sym-767095"></a>

## VdfParallelExecutorDataManager::CreateOutputCache

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorDataManager.h, строка 127 · prototype

```
VdfVector * VdfParallelExecutorDataManager::CreateOutputCache(const VdfOutput & output,VdfExecutorBufferData * bufferData)
```

[Разбор связанной реализации](symbols-0768.md#sym-767113)

Комментарий исходника

```
Creates a new cache for an output, given the output data object.
```

<a id="sym-767096"></a>

## VdfParallelExecutorDataManager::CreateOutputCache

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorDataManager.h, строка 135 · prototype

```
VdfVector * VdfParallelExecutorDataManager::CreateOutputCache(const VdfOutput & output,VdfExecutorBufferData * bufferData,const VdfMask::Bits & bits)
```

[Разбор связанной реализации](symbols-0768.md#sym-767114)

Комментарий исходника

```
Creates a new cache for an output, given the output data object. This
method makes sure that the returned vector is properly resized to
accommodate all the elements set in the specified \p bits.
```

<a id="sym-767097"></a>

## VdfParallelExecutorDataManager::DuplicateOutputData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorDataManager.h, строка 145 · prototype

```
void VdfParallelExecutorDataManager::DuplicateOutputData(const VdfOutput & sourceOutput,const VdfOutput & destOutput)
```

[Разбор связанной реализации](symbols-0768.md#sym-767115)

Комментарий исходника

```
Duplicates the output data associated with \p sourceOutput and copies
it to \p destOutput.

This method is not thread-safe.
```

<a id="sym-767098"></a>

## VdfParallelExecutorDataManager::IsOutputInvalid

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorDataManager.h, строка 152 · prototype

```
bool VdfParallelExecutorDataManager::IsOutputInvalid(const VdfId outputId,const VdfMask & invalidationMask) const
```

[Разбор связанной реализации](symbols-0768.md#sym-767116)

Комментарий исходника

```
Returns \c true if the output is already invalid for the given
\p invalidationMask.
```

<a id="sym-767099"></a>

## VdfParallelExecutorDataManager::InvalidateOutput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorDataManager.h, строка 163 · prototype

```
bool VdfParallelExecutorDataManager::InvalidateOutput(const VdfOutput & output,const VdfMask & invalidationMask)
```

[Разбор связанной реализации](symbols-0768.md#sym-767117)

Комментарий исходника

```
Marks \p output as invalid.

Returns \c true if there was anything to invalidate and false if the
\p output was already invalid.

This method is not thread-safe.
```

<a id="sym-767100"></a>

## VdfParallelExecutorDataManager::Touch

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorDataManager.h, строка 170 · prototype

```
void VdfParallelExecutorDataManager::Touch(const VdfOutput & output) const
```

[Разбор связанной реализации](symbols-0768.md#sym-767118)

Комментарий исходника

```
Marks the data at the given \p output as having been touched by
evaluation.
```

<a id="sym-767101"></a>

## VdfParallelExecutorDataManager::UpdateInvalidationTimestamp

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorDataManager.h, строка 176 · function

```
void VdfParallelExecutorDataManager::UpdateInvalidationTimestamp(const VdfInvalidationTimestamp & timestamp)
```

Выполняет присваивание _invalidationTimestamp из timestamp. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 176–179

```
178 Записывает в _invalidationTimestamp значение timestamp
```

<a id="sym-767102"></a>

## VdfParallelExecutorDataManager::GetInvalidationTimestamp

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorDataManager.h, строка 183 · function

```
const VdfInvalidationTimestamp & VdfParallelExecutorDataManager::GetInvalidationTimestamp() const
```

Границы Ctags · строки 183–185

```
184 Возвращает _invalidationTimestamp
```

<a id="sym-767103"></a>

## VdfParallelExecutorDataManager::HasInvalidationTimestampMismatch

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorDataManager.h, строка 191 · prototype

```
bool VdfParallelExecutorDataManager::HasInvalidationTimestampMismatch(const DataHandle & sourceHandle,const DataHandle & destHandle) const
```

[Разбор связанной реализации](symbols-0768.md#sym-767119)

Комментарий исходника

```
Returns \c true, if the invalidation timestamps between
\p sourceExecutorData and \p destExecutorData do not match, i.e. the
source output should be mung buffer locked.
```

<a id="sym-767104"></a>

## VdfParallelExecutorDataManager::VdfParallelExecutorDataManager

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorDataManager.h, строка 199 · function

```
VdfParallelExecutorDataManager::VdfParallelExecutorDataManager()
```

AST · строки 199–202

```
199 Инициализирует — : _invalidationTimestamp( VdfExecutorInvalidationData::InitialInvalidationTimestamp + 1)
202 Пустое тело функции.
```

<a id="sym-767105"></a>

## VdfParallelExecutorDataManager::~VdfParallelExecutorDataManager

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorDataManager.h, строка 206 · function

```
VdfParallelExecutorDataManager::~VdfParallelExecutorDataManager()
```

AST · строки 206–206

```
206 Пустое тело функции.
```

<a id="sym-767106"></a>

## VdfParallelExecutorDataManager::_GetOutputValueForReading

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorDataManager.h, строка 212 · prototype

```
VdfVector * VdfParallelExecutorDataManager::_GetOutputValueForReading(VdfExecutorBufferData * bufferData,const VdfMask & mask) const
```

[Разбор связанной реализации](symbols-0768.md#sym-767120)

Комментарий исходника

```
Returns an output value for reading.
```

<a id="sym-767107"></a>

## VdfParallelExecutorDataManager::GetInputValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorDataManager.h, строка 228 · function

```
VdfVector * VdfParallelExecutorDataManager::GetInputValue(const VdfConnection & connection,const VdfMask & mask) const
```

AST · строки 228–257

```
238 Объявляет — const VdfInput &input = connection.GetTargetInput();
239 Объявляет — const VdfOutput *ao = input.GetAssociatedOutput();
241 Если (!ao || input.GetNumConnections() != 1)
242   Возвращает GetOutputValueForReading( Base::_GetDataHandle(connection.GetSourceOutput().GetId()), mask)
252 Объявляет — const DataHandle dataHandle = Base::_GetDataHandle(ao->GetId());
253 Возвращает Base::_IsValidDataHandle(dataHandle) ? _GetOutputValueForReading( Base::_GetPrivateBufferData(dataHandle), mask) : nullptr
```

<a id="sym-767108"></a>

## VdfParallelExecutorDataManager::GetOutputValueForReading

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorDataManager.h, строка 261 · function

```
VdfVector * VdfParallelExecutorDataManager::GetOutputValueForReading(const DataHandle dataHandle,const VdfMask & mask) const
```

AST · строки 261–287

```
271 Если (!Base::_IsValidDataHandle(dataHandle))
272   Возвращает nullptr
276 Объявляет — VdfExecutorBufferData *publicData = Base::_GetPublicBufferData(dataHandle);
277 Если (VdfVector *value = _GetOutputValueForReading(publicData, mask))
278   Возвращает value
282 Объявляет — VdfExecutorBufferData *transferData = Base::_GetTransferredBufferData(dataHandle);
284 Возвращает transferData ? _GetOutputValueForReading(transferData, mask) : nullptr
```

<a id="sym-767109"></a>

## VdfParallelExecutorDataManager::GetOrCreateOutputValueForWriting

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorDataManager.h, строка 291 · function

```
VdfVector * VdfParallelExecutorDataManager::GetOrCreateOutputValueForWriting(const VdfOutput & output,const DataHandle handle) const
```

AST · строки 291–311

```
296 Если (!Base::_IsValidDataHandle(handle))
297   Возвращает nullptr
304 Объявляет — VdfExecutorBufferData *bufferData = Base::_GetPrivateBufferData(handle);
305 Если (VdfVector *value = bufferData->GetExecutorCache())
306   Возвращает value
310 Возвращает CreateOutputCache(output, bufferData)
```

<a id="sym-767110"></a>

## VdfParallelExecutorDataManager::SetOutputValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorDataManager.h, строка 315 · function

```
void VdfParallelExecutorDataManager::SetOutputValue(const VdfOutput & output,const VdfVector & value,const VdfMask & mask)
```

AST · строки 315–361

```
321 Вызывает Base::_Resize(output.GetNode().GetNetwork())
325 Объявляет — const VdfId outputId = output.GetId();
326 Вызывает Base::_Touch(outputId)
329 Объявляет — const DataHandle handle = Base::_GetOrCreateDataHandle(outputId);
330 Объявляет — VdfExecutorBufferData *privateBuffer = Base::_GetPrivateBufferData(handle);
331 Объявляет — VdfExecutorBufferData *publicBuffer = Base::_GetPublicBufferData(handle);
334 Объявляет — const VdfMask &publicMask = publicBuffer->GetExecutorCacheMask();
335 Объявляет — const VdfVector *publicValue = publicBuffer->GetExecutorCache();
336 Объявляет — const bool mergeData = publicValue && !publicMask.IsEmpty() && publicMask != mask;
343 Если (mergeData)
344   Объявляет — const VdfMask privateMask = publicMask | mask;
345   Объявляет — VdfVector *outputValue = privateBuffer->CreateExecutorCache( output.GetSpec(), privateMask.GetBits());
347   Вызывает outputValue->Merge(*publicValue, publicMask - mask)
348   Вызывает outputValue->Merge(value, mask)
349   Вызывает privateBuffer->SetExecutorCacheMask(privateMask)
350 Иначе
351   Объявляет — VdfVector *outputValue = privateBuffer->CreateExecutorCache(output.GetSpec());
353   Вызывает outputValue->Copy(value, mask)
354   Вызывает privateBuffer->SetExecutorCacheMask(mask)
360 Вызывает Base::_PublishPrivateBufferData(handle)
```

<a id="sym-767111"></a>

## VdfParallelExecutorDataManager::TakeOutputValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorDataManager.h, строка 365 · function

```
bool VdfParallelExecutorDataManager::TakeOutputValue(const VdfOutput & output,VdfVector * value,const VdfMask & mask)
```

AST · строки 365–383

```
371 Вызывает Base::_Resize(output.GetNode().GetNetwork())
375 Объявляет — const VdfId outputId = output.GetId();
376 Вызывает Base::_Touch(outputId)
379 Объявляет — const DataHandle handle = Base::_GetOrCreateDataHandle(outputId);
382 Возвращает Base::_TransferBufferData(handle, value, mask)
```

<a id="sym-767112"></a>

## VdfParallelExecutorDataManager::SetReferenceOutputValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorDataManager.h, строка 387 · function

```
void VdfParallelExecutorDataManager::SetReferenceOutputValue(const VdfVector * sourceValue,const VdfId destOutputId) const
```

AST · строки 387–398

```
391 Объявляет — const DataHandle handle = Base::_GetDataHandle(destOutputId);
392 Вызывает TF_DEV_AXIOM(Base::_IsValidDataHandle(handle))
394 Объявляет — VdfExecutorBufferData *bufferData = Base::_GetPrivateBufferData(handle);
397 Вызывает bufferData->YieldOwnership(const_cast<VdfVector *>(sourceValue))
```

<a id="sym-767113"></a>

## VdfParallelExecutorDataManager::CreateOutputCache

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorDataManager.h, строка 402 · function

```
VdfVector * VdfParallelExecutorDataManager::CreateOutputCache(const VdfOutput & output,VdfExecutorBufferData * bufferData)
```

AST · строки 402–415

```
406 Объявляет — TfAutoMallocTag2 tag( "Vdf", "VdfParallelExecutorDataManager::CreateOutputCache");
412 Вызывает TF_DEV_AXIOM(!bufferData->GetExecutorCache())
414 Возвращает bufferData->CreateExecutorCache(output.GetSpec())
```

<a id="sym-767114"></a>

## VdfParallelExecutorDataManager::CreateOutputCache

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorDataManager.h, строка 419 · function

```
VdfVector * VdfParallelExecutorDataManager::CreateOutputCache(const VdfOutput & output,VdfExecutorBufferData * bufferData,const VdfMask::Bits & bits)
```

AST · строки 419–433

```
424 Объявляет — TfAutoMallocTag2 tag( "Vdf", "VdfParallelExecutorDataManager::CreateOutputCache");
430 Вызывает TF_DEV_AXIOM(!bufferData->GetExecutorCache())
432 Возвращает bufferData->CreateExecutorCache(output.GetSpec(), bits)
```

<a id="sym-767115"></a>

## VdfParallelExecutorDataManager::DuplicateOutputData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorDataManager.h, строка 437 · function

```
void VdfParallelExecutorDataManager::DuplicateOutputData(const VdfOutput & sourceOutput,const VdfOutput & destOutput)
```

AST · строки 437–476

```
443 Вызывает Base::_Resize(destOutput.GetNode().GetNetwork())
447 Объявляет — const VdfId destOutputId = destOutput.GetId();
448 Объявляет — const VdfId sourceOutputId = sourceOutput.GetId();
449 Вызывает Base::_Untouch(destOutputId)
450 Если (Base::_Untouch(sourceOutputId))
451   Вызывает Base::_Touch(sourceOutputId)
452   Вызывает Base::_Touch(destOutputId)
457 Объявляет — const DataHandle sourceHandle = Base::_GetDataHandle(sourceOutputId);
458 Если (!Base::_IsValidDataHandle(sourceHandle))
459   Завершает вызов без значения
463 Объявляет — const DataHandle destHandle = Base::_GetOrCreateDataHandle(destOutputId);
466 Вызывает Base::_GetPublicBufferData(sourceHandle)->Clone( Base::_GetPublicBufferData(destHandle))
470 Вызывает Base::_GetInvalidationData(sourceHandle)->Clone( Base::_GetInvalidationData(destHandle))
474 Вызывает Base::_SetInvalidationTimestamp( destHandle, Base::_GetInvalidationTimestamp(sourceHandle))
```

<a id="sym-767116"></a>

## VdfParallelExecutorDataManager::IsOutputInvalid

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorDataManager.h, строка 480 · function

```
bool VdfParallelExecutorDataManager::IsOutputInvalid(const VdfId outputId,const VdfMask & invalidationMask) const
```

AST · строки 480–501

```
485 Объявляет — const bool wasTouched = Base::_IsTouched(outputId);
486 Если (wasTouched)
487   Возвращает false
492 Объявляет — const DataHandle handle = Base::_GetDataHandle(outputId);
493 Если (!Base::_IsValidDataHandle(handle))
494   Возвращает true
499 Возвращает Base::_GetInvalidationData(handle)->IsInvalid( invalidationMask, wasTouched)
```

<a id="sym-767117"></a>

## VdfParallelExecutorDataManager::InvalidateOutput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorDataManager.h, строка 505 · function

```
bool VdfParallelExecutorDataManager::InvalidateOutput(const VdfOutput & output,const VdfMask & invalidationMask)
```

AST · строки 505–584

```
512 Объявляет — const VdfId outputId = output.GetId();
513 Объявляет — const bool wasTouched = Base::_Untouch(outputId);
516 Объявляет — const DataHandle handle = wasTouched ? Base::_GetOrCreateDataHandle(outputId) : Base::_GetDataHandle(outputId);
522 Если (!Base::_IsValidDataHandle(handle))
523   Возвращает false
529 Объявляет — const bool didInvalidate = Base::_GetInvalidationData(handle)->Invalidate( invalidationMask, wasTouched);
534 Если (didInvalidate)
538   Вызывает Base::_SetInvalidationTimestamp(handle, GetInvalidationTimestamp())
541   Объявляет — VdfExecutorBufferData *bufferData = Base::_GetPublicBufferData(handle);
544   Если (!bufferData->GetExecutorCacheMask().IsEmpty())
548     Если (Vdf_IsPoolOutput(output))
557       Объявляет — VdfMask newCacheMask = bufferData->GetExecutorCacheMask() - invalidationMask;
562       Если (newCacheMask.IsAllZeros())
563         Вызывает bufferData->ResetExecutorCache()
564       Иначе
565         Вызывает bufferData->SetExecutorCacheMask(newCacheMask)
570     Иначе
571       Вызывает bufferData->ResetExecutorCache()
576   Вызывает Base::_ResetTransferredBufferData(handle)
579   Возвращает true
583 Возвращает false
```

<a id="sym-767118"></a>

## VdfParallelExecutorDataManager::Touch

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorDataManager.h, строка 588 · function

```
void VdfParallelExecutorDataManager::Touch(const VdfOutput & output) const
```

AST · строки 588–592

```
591 Вызывает Base::_Touch(output.GetId())
```

<a id="sym-767119"></a>

## VdfParallelExecutorDataManager::HasInvalidationTimestampMismatch

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorDataManager.h, строка 596 · function

```
bool VdfParallelExecutorDataManager::HasInvalidationTimestampMismatch(const DataHandle & sourceHandle,const DataHandle & destHandle) const
```

AST · строки 596–619

```
612 Возвращает Base::_IsValidDataHandle(sourceHandle) && Base::_IsValidDataHandle(destHandle) && Base::_GetInvalidationTimestamp(sourceHandle) != _invalidationTimestamp && Base::_GetInvalidationTimestamp(destHandle) == _invalidationTimestamp
```

<a id="sym-767120"></a>

## VdfParallelExecutorDataManager::_GetOutputValueForReading

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorDataManager.h, строка 623 · function

```
VdfVector * VdfParallelExecutorDataManager::_GetOutputValueForReading(VdfExecutorBufferData * bufferData,const VdfMask & mask) const
```

AST · строки 623–646

```
638 Объявляет — VdfVector *value = bufferData->GetExecutorCache();
639 Объявляет — const bool hasValue = value && (mask.IsAllZeros() || (bufferData->GetExecutorCacheMask().IsAnySet() && bufferData->GetExecutorCacheMask().Contains(mask)));
645 Возвращает hasValue ? value : nullptr
```

<a id="sym-767121"></a>

## Vdf_ParallelExecutorDataManagerInterface::Vdf_ParallelExecutorDataManagerInterface

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorDataManagerInterface.h, строка 36 · function

```
Vdf_ParallelExecutorDataManagerInterface::Vdf_ParallelExecutorDataManagerInterface()
```

AST · строки 36–36

```
36 Пустое тело функции.
```

<a id="sym-767122"></a>

## Vdf_ParallelExecutorDataManagerInterface::~Vdf_ParallelExecutorDataManagerInterface

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorDataManagerInterface.h, строка 40 · function

```
Vdf_ParallelExecutorDataManagerInterface::~Vdf_ParallelExecutorDataManagerInterface()
```

AST · строки 40–40

```
40 Пустое тело функции.
```

<a id="sym-767123"></a>

## Vdf_ParallelExecutorDataManagerInterface::_Resize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorDataManagerInterface.h, строка 45 · function

```
void Vdf_ParallelExecutorDataManagerInterface::_Resize(const VdfNetwork & network)
```

AST · строки 45–47

```
46 Вызывает _Self()->Resize(network)
```

<a id="sym-767124"></a>

## Vdf_ParallelExecutorDataManagerInterface::_IsValidDataHandle

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorDataManagerInterface.h, строка 55 · function

```
bool Vdf_ParallelExecutorDataManagerInterface::_IsValidDataHandle(const DataHandle handle) const
```

AST · строки 55–57

```
56 Возвращает _Self()->IsValidDataHandle(handle)
```

<a id="sym-767125"></a>

## Vdf_ParallelExecutorDataManagerInterface::_GetOrCreateDataHandle

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorDataManagerInterface.h, строка 64 · function

```
DataHandle Vdf_ParallelExecutorDataManagerInterface::_GetOrCreateDataHandle(const VdfId outputId) const
```

AST · строки 64–66

```
65 Возвращает _Self()->GetOrCreateDataHandle(outputId)
```

<a id="sym-767126"></a>

## Vdf_ParallelExecutorDataManagerInterface::_GetDataHandle

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorDataManagerInterface.h, строка 72 · function

```
DataHandle Vdf_ParallelExecutorDataManagerInterface::_GetDataHandle(const VdfId outputId) const
```

AST · строки 72–74

```
73 Возвращает _Self()->GetDataHandle(outputId)
```

<a id="sym-767127"></a>

## Vdf_ParallelExecutorDataManagerInterface::_GetPrivateBufferData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorDataManagerInterface.h, строка 82 · function

```
VdfExecutorBufferData * Vdf_ParallelExecutorDataManagerInterface::_GetPrivateBufferData(const DataHandle handle) const
```

AST · строки 82–85

```
84 Возвращает _Self()->GetPrivateBufferData(handle)
```

<a id="sym-767128"></a>

## Vdf_ParallelExecutorDataManagerInterface::_GetScratchBufferData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorDataManagerInterface.h, строка 93 · function

```
VdfExecutorBufferData * Vdf_ParallelExecutorDataManagerInterface::_GetScratchBufferData(const DataHandle handle) const
```

AST · строки 93–96

```
95 Возвращает _Self()->GetScratchBufferData(handle)
```

<a id="sym-767129"></a>

## Vdf_ParallelExecutorDataManagerInterface::_GetPublicBufferData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorDataManagerInterface.h, строка 104 · function

```
VdfExecutorBufferData * Vdf_ParallelExecutorDataManagerInterface::_GetPublicBufferData(const DataHandle handle) const
```

AST · строки 104–107

```
106 Возвращает _Self()->GetPublicBufferData(handle)
```

<a id="sym-767130"></a>

## Vdf_ParallelExecutorDataManagerInterface::_PublishPrivateBufferData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorDataManagerInterface.h, строка 117 · function

```
void Vdf_ParallelExecutorDataManagerInterface::_PublishPrivateBufferData(const DataHandle handle) const
```

AST · строки 117–119

```
118 Вызывает _Self()->PublishPrivateBufferData(handle)
```

<a id="sym-767131"></a>

## Vdf_ParallelExecutorDataManagerInterface::_PublishScratchBufferData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorDataManagerInterface.h, строка 129 · function

```
void Vdf_ParallelExecutorDataManagerInterface::_PublishScratchBufferData(const DataHandle handle) const
```

AST · строки 129–131

```
130 Вызывает _Self()->PublishScratchBufferData(handle)
```

<a id="sym-767132"></a>

## Vdf_ParallelExecutorDataManagerInterface::_GetTransferredBufferData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorDataManagerInterface.h, строка 140 · function

```
VdfExecutorBufferData * Vdf_ParallelExecutorDataManagerInterface::_GetTransferredBufferData(const DataHandle handle) const
```

AST · строки 140–143

```
142 Возвращает _Self()->GetTransferredBufferData(handle)
```

<a id="sym-767133"></a>

## Vdf_ParallelExecutorDataManagerInterface::_TransferBufferData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorDataManagerInterface.h, строка 157 · function

```
bool Vdf_ParallelExecutorDataManagerInterface::_TransferBufferData(const DataHandle handle,VdfVector * value,const VdfMask & mask)
```

AST · строки 157–162

```
161 Возвращает _Self()->TransferBufferData(handle, value, mask)
```

<a id="sym-767134"></a>

## Vdf_ParallelExecutorDataManagerInterface::_ResetTransferredBufferData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorDataManagerInterface.h, строка 171 · function

```
void Vdf_ParallelExecutorDataManagerInterface::_ResetTransferredBufferData(const DataHandle handle)
```

AST · строки 171–173

```
172 Вызывает _Self()->ResetTransferredBufferData(handle)
```

<a id="sym-767135"></a>

## Vdf_ParallelExecutorDataManagerInterface::_GetInvalidationData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorDataManagerInterface.h, строка 181 · function

```
VdfExecutorInvalidationData * Vdf_ParallelExecutorDataManagerInterface::_GetInvalidationData(const DataHandle handle) const
```

AST · строки 181–184

```
183 Возвращает _Self()->GetInvalidationData(handle)
```

<a id="sym-767136"></a>

## Vdf_ParallelExecutorDataManagerInterface::_GetInvalidationTimestamp

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorDataManagerInterface.h, строка 192 · function

```
VdfInvalidationTimestamp Vdf_ParallelExecutorDataManagerInterface::_GetInvalidationTimestamp(const DataHandle handle) const
```

AST · строки 192–195

```
194 Возвращает _Self()->GetInvalidationTimestamp(handle)
```

<a id="sym-767137"></a>

## Vdf_ParallelExecutorDataManagerInterface::_SetInvalidationTimestamp

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorDataManagerInterface.h, строка 202 · function

```
void Vdf_ParallelExecutorDataManagerInterface::_SetInvalidationTimestamp(const DataHandle handle,VdfInvalidationTimestamp ts)
```

AST · строки 202–206

```
205 Вызывает _Self()->SetInvalidationTimestamp(handle, ts)
```

<a id="sym-767138"></a>

## Vdf_ParallelExecutorDataManagerInterface::_IsTouched

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorDataManagerInterface.h, строка 211 · function

```
bool Vdf_ParallelExecutorDataManagerInterface::_IsTouched(const VdfId outputId) const
```

AST · строки 211–213

```
212 Возвращает _Self()->IsTouched(outputId)
```

<a id="sym-767139"></a>

## Vdf_ParallelExecutorDataManagerInterface::_Touch

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorDataManagerInterface.h, строка 218 · function

```
void Vdf_ParallelExecutorDataManagerInterface::_Touch(const VdfId outputId) const
```

AST · строки 218–220

```
219 Вызывает _Self()->Touch(outputId)
```

<a id="sym-767140"></a>

## Vdf_ParallelExecutorDataManagerInterface::_Untouch

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorDataManagerInterface.h, строка 225 · function

```
bool Vdf_ParallelExecutorDataManagerInterface::_Untouch(const VdfId outputId)
```

AST · строки 225–227

```
226 Возвращает _Self()->Untouch(outputId)
```

<a id="sym-767141"></a>

## Vdf_ParallelExecutorDataManagerInterface::_ClearDataForOutput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorDataManagerInterface.h, строка 231 · function

```
void Vdf_ParallelExecutorDataManagerInterface::_ClearDataForOutput(const VdfOutput & output)
```

AST · строки 231–233

```
232 Возвращает _Self()->ClearDataForOutput(output)
```

<a id="sym-767142"></a>

## Vdf_ParallelExecutorDataManagerInterface::_Self

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorDataManagerInterface.h, строка 238 · function

```
const DerivedClass * Vdf_ParallelExecutorDataManagerInterface::_Self() const
```

AST · строки 238–240

```
239 Возвращает static_cast<const DerivedClass *>(this)
```

<a id="sym-767143"></a>

## Vdf_ParallelExecutorDataManagerInterface::_Self

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorDataManagerInterface.h, строка 244 · function

```
DerivedClass * Vdf_ParallelExecutorDataManagerInterface::_Self()
```

AST · строки 244–246

```
245 Возвращает static_cast<DerivedClass *>(this)
```

<a id="sym-767144"></a>

## Vdf_ParallelExecutorDataVector::Vdf_ParallelExecutorDataVector

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorDataVector.h, строка 54 · function

```
Vdf_ParallelExecutorDataVector::Vdf_ParallelExecutorDataVector()
```

AST · строки 54–57

```
54 Инициализирует — : _numSegments(0), _numTouched(0)
57 Пустое тело функции.
```

<a id="sym-767145"></a>

## Vdf_ParallelExecutorDataVector::~Vdf_ParallelExecutorDataVector

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorDataVector.h, строка 62 · prototype

```
VDF_API Vdf_ParallelExecutorDataVector::~Vdf_ParallelExecutorDataVector()
```

Реализация для этой записи пока не установлена.

<a id="sym-767146"></a>

## Vdf_ParallelExecutorDataVector::Resize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorDataVector.h, строка 70 · prototype

```
VDF_API void Vdf_ParallelExecutorDataVector::Resize(const VdfNetwork & network)
```

Реализация для этой записи пока не установлена.

<a id="sym-767147"></a>

## Vdf_ParallelExecutorDataVector::GetOrCreateDataHandle

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorDataVector.h, строка 77 · prototype

```
DataHandle Vdf_ParallelExecutorDataVector::GetOrCreateDataHandle(const VdfId outputId) const
```

Комментарий исходника

```
Returns an existing data handle, or creates a new one for the given
\p output.

This method is guaranteed to return a valid data handle.
```

<a id="sym-767148"></a>

## Vdf_ParallelExecutorDataVector::GetDataHandle

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorDataVector.h, строка 83 · prototype

```
DataHandle Vdf_ParallelExecutorDataVector::GetDataHandle(const VdfId outputId) const
```

Комментарий исходника

```
Returns an existing data handle for the given \p output. This method
will return an invalid data handle, if no handle has been created
for the given \p output.
```

<a id="sym-767149"></a>

## Vdf_ParallelExecutorDataVector::GetPrivateBufferData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorDataVector.h, строка 90 · function

```
VdfExecutorBufferData * Vdf_ParallelExecutorDataVector::GetPrivateBufferData(const DataHandle handle) const
```

AST · строки 90–93

```
91 Объявляет — const uint8_t idx = _outputData[handle].bufferIndices.GetPrivateIndex();
92 Возвращает &_bufferData[idx][handle]
```

<a id="sym-767150"></a>

## Vdf_ParallelExecutorDataVector::GetScratchBufferData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorDataVector.h, строка 100 · function

```
VdfExecutorBufferData * Vdf_ParallelExecutorDataVector::GetScratchBufferData(const DataHandle handle) const
```

AST · строки 100–103

```
101 Объявляет — const uint8_t idx = _outputData[handle].bufferIndices.GetScratchIndex();
102 Возвращает &_bufferData[idx][handle]
```

<a id="sym-767151"></a>

## Vdf_ParallelExecutorDataVector::GetPublicBufferData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorDataVector.h, строка 110 · function

```
VdfExecutorBufferData * Vdf_ParallelExecutorDataVector::GetPublicBufferData(const DataHandle handle) const
```

AST · строки 110–113

```
111 Объявляет — const uint8_t idx = _outputData[handle].bufferIndices.GetPublicIndex();
112 Возвращает &_bufferData[idx][handle]
```

<a id="sym-767152"></a>

## Vdf_ParallelExecutorDataVector::PublishPrivateBufferData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorDataVector.h, строка 122 · function

```
void Vdf_ParallelExecutorDataVector::PublishPrivateBufferData(const DataHandle handle) const
```

AST · строки 122–124

```
123 Вызывает _outputData[handle].bufferIndices.PublishPrivateIndex()
```

<a id="sym-767153"></a>

## Vdf_ParallelExecutorDataVector::PublishScratchBufferData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorDataVector.h, строка 133 · function

```
void Vdf_ParallelExecutorDataVector::PublishScratchBufferData(const DataHandle handle) const
```

AST · строки 133–135

```
134 Вызывает _outputData[handle].bufferIndices.PublishScratchIndex()
```

<a id="sym-767154"></a>

## Vdf_ParallelExecutorDataVector::GetTransferredBufferData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorDataVector.h, строка 144 · function

```
VdfExecutorBufferData * Vdf_ParallelExecutorDataVector::GetTransferredBufferData(const DataHandle handle) const
```

AST · строки 144–147

```
146 Возвращает _inboxes[handle].Get()
```

<a id="sym-767155"></a>

## Vdf_ParallelExecutorDataVector::TransferBufferData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorDataVector.h, строка 161 · function

```
bool Vdf_ParallelExecutorDataVector::TransferBufferData(const DataHandle handle,VdfVector * value,const VdfMask & mask)
```

AST · строки 161–166

```
165 Возвращает _inboxes[handle].Take(value, mask)
```

<a id="sym-767156"></a>

## Vdf_ParallelExecutorDataVector::ResetTransferredBufferData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorDataVector.h, строка 175 · function

```
void Vdf_ParallelExecutorDataVector::ResetTransferredBufferData(const DataHandle handle)
```

AST · строки 175–177

```
176 Вызывает _inboxes[handle].Reset()
```

<a id="sym-767157"></a>

## Vdf_ParallelExecutorDataVector::GetInvalidationData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorDataVector.h, строка 185 · function

```
VdfExecutorInvalidationData * Vdf_ParallelExecutorDataVector::GetInvalidationData(const DataHandle handle) const
```

AST · строки 185–188

```
187 Возвращает &_invalidationData[handle]
```

<a id="sym-767158"></a>

## Vdf_ParallelExecutorDataVector::GetInvalidationTimestamp

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorDataVector.h, строка 196 · function

```
VdfInvalidationTimestamp Vdf_ParallelExecutorDataVector::GetInvalidationTimestamp(const DataHandle handle) const
```

AST · строки 196–199

```
198 Возвращает _outputData[handle].invalidationTimestamp
```

<a id="sym-767159"></a>

## Vdf_ParallelExecutorDataVector::SetInvalidationTimestamp

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorDataVector.h, строка 208 · function

```
void Vdf_ParallelExecutorDataVector::SetInvalidationTimestamp(const DataHandle handle,VdfInvalidationTimestamp timestamp)
```

AST · строки 208–212

```
211 Записывает в _outputData[handle].invalidationTimestamp значение timestamp
```

<a id="sym-767160"></a>

## Vdf_ParallelExecutorDataVector::IsTouched

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorDataVector.h, строка 217 · function

```
bool Vdf_ParallelExecutorDataVector::IsTouched(const VdfId outputId) const
```

AST · строки 217–225

```
218 Объявляет — const VdfIndex outputIdx = VdfOutput::GetIndexFromId(outputId);
219 Объявляет — const uint32_t idx = outputIdx / _TouchedWordBits;
220 Объявляет — const uint64_t bit = UINT64_C(1) << (outputIdx & (_TouchedWordBits - 1));
222 Возвращает idx < _numTouched.load(std::memory_order_acquire) && (_touched[idx].load(std::memory_order_relaxed) & bit) != 0
```

<a id="sym-767161"></a>

## Vdf_ParallelExecutorDataVector::Touch

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorDataVector.h, строка 230 · function

```
void Vdf_ParallelExecutorDataVector::Touch(const VdfId outputId)
```

AST · строки 230–243

```
232 Если (ARCH_UNLIKELY(_numTouched.load(std::memory_order_acquire) == 0))
233   Вызывает _GrowTouched()
236 Объявляет — const VdfIndex outputIdx = VdfOutput::GetIndexFromId(outputId);
237 Объявляет — const uint32_t idx = outputIdx / _TouchedWordBits;
238 Объявляет — const uint64_t bit = UINT64_C(1) << (outputIdx & (_TouchedWordBits - 1));
240 Если ((_touched[idx].load(std::memory_order_relaxed) & bit) == 0)
241   Вызывает _touched[idx].fetch_or(bit)
```

<a id="sym-767162"></a>

## Vdf_ParallelExecutorDataVector::Untouch

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorDataVector.h, строка 251 · function

```
bool Vdf_ParallelExecutorDataVector::Untouch(const VdfId outputId)
```

AST · строки 251–261

```
252 Объявляет — const VdfIndex outputIdx = VdfOutput::GetIndexFromId(outputId);
253 Объявляет — const uint32_t idx = outputIdx / _TouchedWordBits;
254 Объявляет — const uint64_t bit = UINT64_C(1) << (outputIdx & (_TouchedWordBits - 1));
256 Если (idx < _numTouched.load(std::memory_order_acquire) && (_touched[idx].load(std::memory_order_relaxed) & bit) != 0)
258   Возвращает (_touched[idx].fetch_and(~bit) & bit) != 0
260 Возвращает false
```

<a id="sym-767163"></a>

## Vdf_ParallelExecutorDataVector::GetNumData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorDataVector.h, строка 268 · function

```
size_t Vdf_ParallelExecutorDataVector::GetNumData() const
```

Возвращает результат _outputData.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 268–270

```
269 Возвращает _outputData.size()
```

<a id="sym-767164"></a>

## Vdf_ParallelExecutorDataVector::Reset

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorDataVector.h, строка 277 · prototype

```
VDF_API void Vdf_ParallelExecutorDataVector::Reset(const DataHandle handle,const VdfId outputId) const
```

Реализация для этой записи пока не установлена.

<a id="sym-767165"></a>

## Vdf_ParallelExecutorDataVector::Clear

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorDataVector.h, строка 285 · prototype

```
VDF_API void Vdf_ParallelExecutorDataVector::Clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-767166"></a>

## Vdf_ParallelExecutorDataVector::_BufferIndices::_BufferIndices

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorDataVector.h, строка 297 · function

```
Vdf_ParallelExecutorDataVector::_BufferIndices::_BufferIndices()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 297–299

```
298 Вызывает Reset()
```

<a id="sym-767167"></a>

## Vdf_ParallelExecutorDataVector::_BufferIndices::Reset

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorDataVector.h, строка 303 · function

```
void Vdf_ParallelExecutorDataVector::_BufferIndices::Reset()
```

AST · строки 303–308

```
304 Записывает в _indices значение (0 << _privateOffset) | (1 << _scratchOffset) | (2 << _publicOffset)
```

<a id="sym-767168"></a>

## Vdf_ParallelExecutorDataVector::_BufferIndices::GetPrivateIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorDataVector.h, строка 312 · function

```
const uint8_t Vdf_ParallelExecutorDataVector::_BufferIndices::GetPrivateIndex() const
```

AST · строки 312–315

```
313 Возвращает (_indices.load(std::memory_order_acquire) & _privateMask) >> _privateOffset
```

<a id="sym-767169"></a>

## Vdf_ParallelExecutorDataVector::_BufferIndices::GetScratchIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorDataVector.h, строка 319 · function

```
const uint8_t Vdf_ParallelExecutorDataVector::_BufferIndices::GetScratchIndex() const
```

AST · строки 319–322

```
320 Возвращает (_indices.load(std::memory_order_acquire) & _scratchMask) >> _scratchOffset
```

<a id="sym-767170"></a>

## Vdf_ParallelExecutorDataVector::_BufferIndices::GetPublicIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorDataVector.h, строка 326 · function

```
const uint8_t Vdf_ParallelExecutorDataVector::_BufferIndices::GetPublicIndex() const
```

AST · строки 326–329

```
327 Возвращает (_indices.load(std::memory_order_acquire) & _publicMask) >> _publicOffset
```

<a id="sym-767171"></a>

## Vdf_ParallelExecutorDataVector::_BufferIndices::PublishPrivateIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorDataVector.h, строка 333 · function

```
void Vdf_ParallelExecutorDataVector::_BufferIndices::PublishPrivateIndex()
```

AST · строки 333–343

```
334 Объявляет — uint8_t indices = _indices.load(std::memory_order_relaxed);
335 Объявляет — uint8_t newIndices = // Scratch index stays. (indices & _scratchMask) | // Public index replaces the private index. ((indices >> _publicOffset) & _privateMask) | // Private index replaces the public index. ((indices & _privateMask) << _publicOffset);
342 Вызывает _indices.compare_exchange_strong(indices, newIndices)
```

<a id="sym-767172"></a>

## Vdf_ParallelExecutorDataVector::_BufferIndices::PublishScratchIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorDataVector.h, строка 347 · function

```
void Vdf_ParallelExecutorDataVector::_BufferIndices::PublishScratchIndex()
```

AST · строки 347–357

```
348 Объявляет — uint8_t indices = _indices.load(std::memory_order_relaxed);
349 Объявляет — uint8_t newIndices = // Private index stays. (indices & _privateMask) | // Public index replaces the scratch index. ((indices >> _scratchOffset) & _scratchMask) | // Scratch index replaces the public index. ((indices & _scratchMask) << _scratchOffset);
356 Вызывает _indices.compare_exchange_strong(indices, newIndices)
```

<a id="sym-767173"></a>

## Vdf_ParallelExecutorDataVector::_OutputData::_OutputData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorDataVector.h, строка 387 · prototype

```
Vdf_ParallelExecutorDataVector::_OutputData::_OutputData(const _OutputData &)
```

Явное объявление · строки 387–387

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-767174"></a>

## Vdf_ParallelExecutorDataVector::_OutputData::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorDataVector.h, строка 388 · prototype

```
_OutputData & Vdf_ParallelExecutorDataVector::_OutputData::operator =(const _OutputData &)
```

Явное объявление · строки 388–388

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-767175"></a>

## Vdf_ParallelExecutorDataVector::_OutputData::_OutputData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorDataVector.h, строка 392 · function

```
Vdf_ParallelExecutorDataVector::_OutputData::_OutputData(const VdfId oid)
```

Передаёт управление Reset с аргументами oid. Сам вызов записан как отдельная инструкция.

AST · строки 392–394

```
393 Вызывает Reset(oid)
```

<a id="sym-767176"></a>

## Vdf_ParallelExecutorDataVector::_OutputData::Reset

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorDataVector.h, строка 398 · function

```
void Vdf_ParallelExecutorDataVector::_OutputData::Reset(const VdfId oid)
```

AST · строки 398–409

```
400 Вызывает bufferIndices.Reset()
403 Записывает в invalidationTimestamp значение VdfExecutorInvalidationData::InitialInvalidationTimestamp
408 Вызывает outputId.store(oid, std::memory_order_release)
```

<a id="sym-767177"></a>

## Vdf_ParallelExecutorDataVector::_Inbox::_Inbox

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorDataVector.h, строка 461 · function

```
Vdf_ParallelExecutorDataVector::_Inbox::_Inbox()
```

AST · строки 461–461

```
461 Инициализирует — : _buffer()
461 Пустое тело функции.
```

<a id="sym-767178"></a>

## Vdf_ParallelExecutorDataVector::_Inbox::~_Inbox

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorDataVector.h, строка 465 · function

```
Vdf_ParallelExecutorDataVector::_Inbox::~_Inbox()
```

AST · строки 465–471

```
466 Объявляет — VdfExecutorBufferData *buffer = _buffer.load(std::memory_order_acquire);
468 Если (buffer)
469   Операция — delete buffer
```

<a id="sym-767179"></a>

## Vdf_ParallelExecutorDataVector::_Inbox::Take

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorDataVector.h, строка 480 · prototype

```
VDF_API bool Vdf_ParallelExecutorDataVector::_Inbox::Take(VdfVector * value,const VdfMask & mask)
```

Реализация для этой записи пока не установлена.

<a id="sym-767180"></a>

## Vdf_ParallelExecutorDataVector::_Inbox::Get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorDataVector.h, строка 484 · function

```
VdfExecutorBufferData * Vdf_ParallelExecutorDataVector::_Inbox::Get() const
```

Возвращает результат _buffer.load с аргументами std::memory_order_acquire. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 484–486

```
485 Возвращает _buffer.load(std::memory_order_acquire)
```

<a id="sym-767181"></a>

## Vdf_ParallelExecutorDataVector::_Inbox::Reset

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorDataVector.h, строка 490 · function

```
void Vdf_ParallelExecutorDataVector::_Inbox::Reset()
```

AST · строки 490–494

```
491 Если (_buffer.load(std::memory_order_relaxed))
492   Операция — delete _buffer.exchange(nullptr)
```

<a id="sym-767182"></a>

## Vdf_ParallelExecutorDataVector::_GrowTouched

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorDataVector.h, строка 515 · prototype

```
VDF_API void Vdf_ParallelExecutorDataVector::_GrowTouched()
```

Реализация для этой записи пока не установлена.

<a id="sym-767183"></a>

## Vdf_ParallelExecutorDataVector::_CreateSegment

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorDataVector.h, строка 520 · prototype

```
VDF_API _LocationsSegment Vdf_ParallelExecutorDataVector::_CreateSegment(size_t segmentIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-767184"></a>

## Vdf_ParallelExecutorDataVector::_CreateLocation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorDataVector.h, строка 526 · prototype

```
VDF_API int Vdf_ParallelExecutorDataVector::_CreateLocation(const VdfId outputId,int currentLocation,std::atomic<int> * newLocation) const
```

Реализация для этой записи пока не установлена.

<a id="sym-767185"></a>

## Vdf_ParallelExecutorDataVector::_CreateData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorDataVector.h, строка 535 · prototype

```
VDF_API int Vdf_ParallelExecutorDataVector::_CreateData(const VdfId outputId) const
```

Реализация для этой записи пока не установлена.

<a id="sym-767186"></a>

## Vdf_ParallelExecutorDataVector::_ResetLocation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorDataVector.h, строка 540 · prototype

```
VDF_API void Vdf_ParallelExecutorDataVector::_ResetLocation(const VdfId outputId,int currentLocation,std::atomic<int> * newLocation) const
```

Реализация для этой записи пока не установлена.

<a id="sym-767187"></a>

## Vdf_ParallelExecutorDataVector::_WaitForLocation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorDataVector.h, строка 548 · prototype

```
VDF_API int Vdf_ParallelExecutorDataVector::_WaitForLocation(int currentLocation,std::atomic<int> * newLocation) const
```

Реализация для этой записи пока не установлена.

<a id="sym-767188"></a>

## Vdf_ParallelExecutorDataVector::GetOrCreateDataHandle

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorDataVector.h, строка 616 · function

```
Vdf_ParallelExecutorDataVector::DataHandle Vdf_ParallelExecutorDataVector::GetOrCreateDataHandle(const VdfId outputId) const
```

AST · строки 616–654

```
620 Объявляет — const VdfIndex outputIndex = VdfOutput::GetIndexFromId(outputId);
623 Объявляет — const size_t segmentIndex = outputIndex / _SegmentSize;
624 Вызывает TF_DEV_AXIOM(segmentIndex < _numSegments)
627 Объявляет — _LocationsSegment segment = _locations[segmentIndex].load(std::memory_order_acquire);
631 Если (!segment)
632   Записывает в segment значение _CreateSegment(segmentIndex)
636 Объявляет — const size_t segmentOffset = outputIndex & (_SegmentSize - 1);
637 Объявляет — std::atomic<int> *location = &segment[segmentOffset];
638 Объявляет — const int currentLocation = location->load(std::memory_order_acquire);
641 Если (currentLocation < 0)
642   Возвращает _CreateLocation(outputId, currentLocation, location)
647 Иначе
647   Если (outputId != _outputData[currentLocation].outputId.load( std::memory_order_acquire))
649     Вызывает _ResetLocation(outputId, currentLocation, location)
653 Возвращает currentLocation
```

<a id="sym-767189"></a>

## Vdf_ParallelExecutorDataVector::GetDataHandle

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorDataVector.h, строка 657 · function

```
Vdf_ParallelExecutorDataVector::DataHandle Vdf_ParallelExecutorDataVector::GetDataHandle(const VdfId outputId) const
```

AST · строки 657–700

```
660 Объявляет — const VdfIndex outputIndex = VdfOutput::GetIndexFromId(outputId);
663 Объявляет — const size_t segmentIndex = outputIndex / _SegmentSize;
666 Если (segmentIndex >= _numSegments)
667   Возвращает InvalidHandle
671 Объявляет — _LocationsSegment segment = _locations[segmentIndex].load(std::memory_order_acquire);
675 Если (!segment)
676   Возвращает InvalidHandle
683 Объявляет — const size_t segmentOffset = outputIndex & (_SegmentSize - 1);
684 Объявляет — std::atomic<int> * const location = &segment[segmentOffset];
685 Объявляет — int currentLocation = location->load(std::memory_order_acquire);
690 Если (ARCH_UNLIKELY(currentLocation == _LocationPending))
691   Записывает в currentLocation значение _WaitForLocation(currentLocation, location)
694 Возвращает currentLocation >= 0 && _outputData[currentLocation].outputId.load( std::memory_order_acquire) == outputId ? currentLocation : InvalidHandle
```

<a id="sym-767190"></a>

## VdfParallelExecutorEngine::VdfParallelExecutorEngine

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorEngine.h, строка 65 · function

```
VdfParallelExecutorEngine::VdfParallelExecutorEngine(const VdfExecutorInterface & executor,DataManagerType * dataManager)
```

AST · строки 65–69

```
67 Инициализирует — : Base(executor, dataManager)
69 Пустое тело функции.
```

<a id="sym-767191"></a>

## VdfParallelExecutorEngine::_DetectCycle

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorEngine.h, строка 80 · prototype

```
bool VdfParallelExecutorEngine::_DetectCycle(const VdfEvaluationState & state,const VdfNode & node)
```

[Разбор связанной реализации](symbols-0768.md#sym-767204)

Комментарий исходника

```
This executor engine does not do cycle detection.
```

<a id="sym-767192"></a>

## VdfParallelExecutorEngine::_Touch

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorEngine.h, строка 86 · prototype

```
void VdfParallelExecutorEngine::_Touch(const VdfOutput & output)
```

[Разбор связанной реализации](symbols-0768.md#sym-767205)

Комментарий исходника

```
This executor engine supports touching.
```

<a id="sym-767193"></a>

## VdfParallelExecutorEngine::_FinalizeOutput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorEngine.h, строка 90 · prototype

```
void VdfParallelExecutorEngine::_FinalizeOutput(const VdfEvaluationState & state,const VdfOutput & output,const VdfSchedule::OutputId outputId,const typename Base::_DataHandle dataHandle,const VdfScheduleTaskIndex invocationIndex,const VdfOutput * passToOutput)
```

[Разбор связанной реализации](symbols-0768.md#sym-767206)

Комментарий исходника

```
Finalize the output before publishing any buffers.
```

<a id="sym-767194"></a>

## VdfParallelExecutorEngine::_FinalizeEvaluation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorEngine.h, строка 100 · prototype

```
void VdfParallelExecutorEngine::_FinalizeEvaluation()
```

[Разбор связанной реализации](symbols-0768.md#sym-767207)

Комментарий исходника

```
Finalize state after evaluation completed.
```

<a id="sym-767195"></a>

## VdfParallelExecutorEngine::_LockBuffer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorEngine.h, строка 104 · prototype

```
void VdfParallelExecutorEngine::_LockBuffer(const VdfEvaluationState & state,const VdfSchedule::OutputId outputId,const typename Base::_DataHandle dataHandle,const VdfScheduleTaskIndex invocationIndex)
```

[Разбор связанной реализации](symbols-0768.md#sym-767208)

Комментарий исходника

```
Lock the buffer for a given output for mung buffer locking.
```

<a id="sym-767196"></a>

## VdfParallelExecutorEngine::_PublishLockedBuffers

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorEngine.h, строка 113 · prototype

```
void VdfParallelExecutorEngine::_PublishLockedBuffers()
```

[Разбор связанной реализации](symbols-0768.md#sym-767209)

Комментарий исходника

```
Publish all locked buffers. This method must not be invoked before all
outputs with locked buffers had their private/scratch buffers published.
```

<a id="sym-767197"></a>

## VdfParallelExecutorEngine::_LockedData::_LockedData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorEngine.h, строка 122 · prototype

```
VdfParallelExecutorEngine::_LockedData::_LockedData(const VdfOutputSpec & spec,const VdfMask & mask,const size_t numTasks)
```

[Разбор связанной реализации](symbols-0768.md#sym-767213)

Комментарий исходника

```
Constructor.
```

<a id="sym-767198"></a>

## VdfParallelExecutorEngine::_LockedData::~_LockedData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorEngine.h, строка 129 · function

```
VdfParallelExecutorEngine::_LockedData::~_LockedData()
```

AST · строки 129–131

```
130 Операция — delete _value
```

<a id="sym-767199"></a>

## VdfParallelExecutorEngine::_LockedData::Merge

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorEngine.h, строка 135 · prototype

```
void VdfParallelExecutorEngine::_LockedData::Merge(const VdfVector & value,const VdfMask & mask)
```

[Разбор связанной реализации](symbols-0768.md#sym-767214)

Комментарий исходника

```
Merge values into this buffer.
```

<a id="sym-767200"></a>

## VdfParallelExecutorEngine::_LockedData::TransferOwnership

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorEngine.h, строка 141 · prototype

```
void VdfParallelExecutorEngine::_LockedData::TransferOwnership(VdfExecutorBufferData * destination)
```

[Разбор связанной реализации](symbols-0768.md#sym-767215)

Комментарий исходника

```
Transfer ownership of this buffer.
```

<a id="sym-767201"></a>

## VdfParallelExecutorEngine::_PublishLockedDataTask::_PublishLockedDataTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorEngine.h, строка 169 · function

```
VdfParallelExecutorEngine::_PublishLockedDataTask::_PublishLockedDataTask(DataManagerType * dataManager,const typename Base::_DataHandle dataHandle,_LockedData * lockedData)
```

AST · строки 169–176

```
172 Инициализирует — : _dataManager(dataManager), _dataHandle(dataHandle), _lockedData(lockedData)
176 Пустое тело функции.
```

<a id="sym-767202"></a>

## VdfParallelExecutorEngine::_PublishLockedDataTask::execute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorEngine.h, строка 180 · prototype

```
WorkTaskGraph::BaseTask * VdfParallelExecutorEngine::_PublishLockedDataTask::execute()
```

[Разбор связанной реализации](symbols-0768.md#sym-767212)

Комментарий исходника

```
Task execution entry point.
```

<a id="sym-767203"></a>

## VdfParallelExecutorEngine::_InsertLockedData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorEngine.h, строка 190 · prototype

```
_LockedData * VdfParallelExecutorEngine::_InsertLockedData(const VdfEvaluationState & state,const VdfSchedule::OutputId outputId,const typename Base::_DataHandle dataHandle)
```

Комментарий исходника

```
Insert a new entry into the locked data map.
```

<a id="sym-767204"></a>

## VdfParallelExecutorEngine::_DetectCycle

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorEngine.h, строка 207 · function

```
bool VdfParallelExecutorEngine::_DetectCycle(const VdfEvaluationState & state,const VdfNode & node)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 207–212

```
211 Возвращает false
```

<a id="sym-767205"></a>

## VdfParallelExecutorEngine::_Touch

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorEngine.h, строка 216 · function

```
void VdfParallelExecutorEngine::_Touch(const VdfOutput & output)
```

Передаёт управление Base::_dataManager->DataManagerType::Base::Touch с аргументами output. Сам вызов записан как отдельная инструкция.

AST · строки 216–220

```
219 Вызывает Base::_dataManager->DataManagerType::Base::Touch(output)
```

<a id="sym-767206"></a>

## VdfParallelExecutorEngine::_FinalizeOutput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorEngine.h, строка 224 · function

```
void VdfParallelExecutorEngine::_FinalizeOutput(const VdfEvaluationState & state,const VdfOutput & output,const VdfSchedule::OutputId outputId,const typename Base::_DataHandle dataHandle,const VdfScheduleTaskIndex invocationIndex,const VdfOutput * passToOutput)
```

AST · строки 224–238

```
233 Если (passToOutput && Base::_dataManager->HasInvalidationTimestampMismatch( dataHandle, Base::_dataManager->GetDataHandle(passToOutput->GetId())))
236   Вызывает _LockBuffer(state, outputId, dataHandle, invocationIndex)
```

<a id="sym-767207"></a>

## VdfParallelExecutorEngine::_FinalizeEvaluation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorEngine.h, строка 242 · function

```
void VdfParallelExecutorEngine::_FinalizeEvaluation()
```

Передаёт управление _PublishLockedBuffers без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 242–245

```
244 Вызывает _PublishLockedBuffers()
```

<a id="sym-767208"></a>

## VdfParallelExecutorEngine::_LockBuffer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorEngine.h, строка 249 · function

```
void VdfParallelExecutorEngine::_LockBuffer(const VdfEvaluationState & state,const VdfSchedule::OutputId outputId,const typename Base::_DataHandle dataHandle,const VdfScheduleTaskIndex invocationIndex)
```

AST · строки 249–279

```
255 Вызывает PEE_TRACE_SCOPE("VdfParallelExecutorEngine::_LockBuffer")
260 Объявляет — typename _LockedDataMap::iterator it = _lockedDataMap.find(dataHandle);
261 Объявляет — _LockedData *lockedData = it == _lockedDataMap.end() ? _InsertLockedData(state, outputId, dataHandle) : it->second;
266 Объявляет — VdfExecutorBufferData *privateBuffer = Base::_dataManager->GetPrivateBufferData(dataHandle);
272 Объявляет — const VdfSchedule &schedule = state.GetSchedule();
273 Объявляет — const VdfMask &lockMask = !VdfScheduleTaskIsInvalid(invocationIndex) ? schedule.GetRequestMask(invocationIndex) : schedule.GetRequestMask(outputId);
278 Вызывает lockedData->Merge(*privateBuffer->GetExecutorCache(), lockMask)
```

<a id="sym-767209"></a>

## VdfParallelExecutorEngine::_PublishLockedBuffers

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorEngine.h, строка 283 · function

```
void VdfParallelExecutorEngine::_PublishLockedBuffers()
```

AST · строки 283–315

```
286 Если (_lockedDataMap.empty())
287   Завершает вызов без значения
290 Вызывает PEE_TRACE_SCOPE("VdfParallelExecutorEngine::_PublishLockedBuffers")
292 Вызывает Base::_isolatingDispatcher.Run( [&lockedDataMap = _lockedDataMap, &taskGraph = Base::_taskGraph, &dataManager = Base::_dataManager] { // For each entry in the locked data map, spawn a new task to publish // the locked data. for (const auto &data : lockedDataMap) { // Allocate a new task responsible for publishing the data. Note // that the _PublishLockedDataTask will take ownership of the locked // data structure, and is responsible for deallocating it. _PublishLockedDataTask * const task = taskGraph.template AllocateTask<_PublishLockedDataTask>( dataManager, data.first, data.second); taskGraph.RunTask(task); } // Clear the map, while the data is still being published. lockedDataMap.clear(); // Wait for all the publishing to complete. taskGraph.Wait(); })
314 Вызывает Base::_isolatingDispatcher.Wait()
```

<a id="sym-767210"></a>

## VdfParallelExecutorEngine::_PublishLockedBuffers::__anon7ffc0de90102

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorEngine.h, строка 294 · function

```
VdfParallelExecutorEngine::_PublishLockedBuffers::__anon7ffc0de90102
```

Лямбда AST · строки 294–312

```
293 Захват лямбды — [&lockedDataMap = _lockedDataMap, &taskGraph = Base::_taskGraph, &dataManager = Base::_dataManager]
297 Перебор — for (const auto &data : lockedDataMap)
301   Объявляет — _PublishLockedDataTask * const task = taskGraph.template AllocateTask<_PublishLockedDataTask>( dataManager, data.first, data.second);
304   Вызывает taskGraph.RunTask(task)
308 Вызывает lockedDataMap.clear()
311 Вызывает taskGraph.Wait()
```

<a id="sym-767211"></a>

## VdfParallelExecutorEngine::_InsertLockedData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorEngine.h, строка 319 · function

```
VdfParallelExecutorEngine<DataManagerType>::_LockedData * VdfParallelExecutorEngine::_InsertLockedData(const VdfEvaluationState & state,const VdfSchedule::OutputId outputId,const typename Base::_DataHandle dataHandle)
```

AST · строки 319–364

```
325 Объявляет — const VdfSchedule &schedule = state.GetSchedule();
326 Объявляет — const VdfOutput &output = *schedule.GetOutput(outputId);
327 Объявляет — const VdfNode &node = output.GetNode();
330 Объявляет — VdfSchedule::TaskIdRange tasks = schedule.GetComputeTaskIds(node);
333 Объявляет — _LockedData *newData = new _LockedData( output.GetSpec(), schedule.GetRequestMask(outputId), tasks.size());
339 Объявляет — std::pair<typename _LockedDataMap::iterator, bool> res = _lockedDataMap.insert(std::make_pair(dataHandle, newData));
345 Если (!res.second)
346   Операция — delete newData
355 Иначе
355   Если (tasks.size() > 1)
356     Вызывает Base::_taskGraph.RunTask( Base::_taskGraph.template AllocateTask< typename Base::_ComputeAllTask>(this, state, node))
363 Возвращает res.first->second
```

<a id="sym-767212"></a>

## VdfParallelExecutorEngine::_PublishLockedDataTask::execute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorEngine.h, строка 368 · function

```
WorkTaskGraph::BaseTask * VdfParallelExecutorEngine::_PublishLockedDataTask::execute()
```

Границы Ctags · строки 368–379

```
371 Объявляет — VdfExecutorBufferData *publicBuffer = _dataManager->GetPublicBufferData(_dataHandle);
375 Вызывает _lockedData->TransferOwnership(publicBuffer)
378 Возвращает nullptr
```

<a id="sym-767213"></a>

## VdfParallelExecutorEngine::_LockedData::_LockedData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorEngine.h, строка 382 · function

```
VdfParallelExecutorEngine::_LockedData::_LockedData(const VdfOutputSpec & spec,const VdfMask & mask,const size_t numTasks)
```

Границы Ctags · строки 382–399

```
389 Записывает в _value значение spec.AllocateCache()
393 Вызывает spec.ResizeCache(_value, mask.GetBits())
398 Вызывает _masks.reset(new VdfMask[numTasks])
```

<a id="sym-767214"></a>

## VdfParallelExecutorEngine::_LockedData::Merge

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorEngine.h, строка 403 · function

```
void VdfParallelExecutorEngine::_LockedData::Merge(const VdfVector & value,const VdfMask & mask)
```

Границы Ctags · строки 403–414

```
408 Вызывает _value->Merge(value, mask)
412 Объявляет — const size_t maskIdx = _num.fetch_add(1, std::memory_order_release);
413 Записывает в _masks[maskIdx] значение mask
```

<a id="sym-767215"></a>

## VdfParallelExecutorEngine::_LockedData::TransferOwnership

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorEngine.h, строка 418 · function

```
void VdfParallelExecutorEngine::_LockedData::TransferOwnership(VdfExecutorBufferData * destination)
```

Границы Ctags · строки 418–463

```
422 Объявляет — const size_t num = _num.load(std::memory_order_acquire);
423 Если (num == 0)
424   Завершает вызов без значения
430 Если (num == 1 && !destination->GetExecutorCache())
431   Вызывает destination->SetExecutorCacheMask(_masks[0])
432   Вызывает destination->TakeOwnership(_value)
433   Записывает в _value значение nullptr
434   Завершает вызов без значения
438 Объявляет — VdfMask::Bits unionBits(_masks[0].GetBits());
439 Цикл — for (size_t i = 1; i < num; ++i)
440   Обновляет unionBits операцией |= с _masks[i].GetBits()
447 Если (VdfVector *value = destination->GetExecutorCache())
448   Вызывает value->Merge(*_value, unionBits)
449   Обновляет unionBits операцией |= с destination->GetExecutorCacheMask().GetBits()
456 Иначе
457   Вызывает destination->TakeOwnership(_value)
458   Записывает в _value значение nullptr
462 Вызывает destination->SetExecutorCacheMask(VdfMask(unionBits))
```

<a id="sym-767216"></a>

## VdfParallelExecutorEngineBase::VdfParallelExecutorEngineBase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorEngineBase.h, строка 65 · prototype

```
VdfParallelExecutorEngineBase::VdfParallelExecutorEngineBase(const VdfParallelExecutorEngineBase &)
```

Явное объявление · строки 65–65

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-767217"></a>

## VdfParallelExecutorEngineBase::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorEngineBase.h, строка 67 · prototype

```
VdfParallelExecutorEngineBase & VdfParallelExecutorEngineBase::operator =(const VdfParallelExecutorEngineBase &)
```

Явное объявление · строки 67–67

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-767218"></a>

## VdfParallelExecutorEngineBase::VdfParallelExecutorEngineBase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorEngineBase.h, строка 73 · prototype

```
VdfParallelExecutorEngineBase::VdfParallelExecutorEngineBase(const VdfExecutorInterface & executor,DataManager * dataManager)
```

[Разбор связанной реализации](symbols-0768.md#sym-767273)

Комментарий исходника

```
Constructor.
```

<a id="sym-767219"></a>

## VdfParallelExecutorEngineBase::~VdfParallelExecutorEngineBase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorEngineBase.h, строка 79 · prototype

```
VdfParallelExecutorEngineBase::~VdfParallelExecutorEngineBase()
```

[Разбор связанной реализации](symbols-0768.md#sym-767274)

Комментарий исходника

```
Destructor.
```

<a id="sym-767220"></a>

## VdfParallelExecutorEngineBase::RunSchedule

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorEngineBase.h, строка 84 · function

```
void VdfParallelExecutorEngineBase::RunSchedule(const VdfSchedule & schedule,const VdfRequest & computeRequest,VdfExecutorErrorLogger * errorLogger)
```

AST · строки 84–91

```
88 Вызывает RunSchedule( schedule, computeRequest, errorLogger, [](const VdfMaskedOutput &, size_t){})
```

<a id="sym-767221"></a>

## VdfParallelExecutorEngineBase::RunSchedule::__anon481c1f040102

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorEngineBase.h, строка 90 · function

```
VdfParallelExecutorEngineBase::RunSchedule::__anon481c1f040102(const VdfMaskedOutput &, size_t)
```

Лямбда AST · строки 90–90

```
90 Захват лямбды — []
90 Пустое тело функции.
```

<a id="sym-767222"></a>

## VdfParallelExecutorEngineBase::RunSchedule

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorEngineBase.h, строка 99 · prototype

```
void VdfParallelExecutorEngineBase::RunSchedule(const VdfSchedule & schedule,const VdfRequest & computeRequest,VdfExecutorErrorLogger * errorLogger,Callback && callback)
```

[Разбор связанной реализации](symbols-0768.md#sym-767275)

Комментарий исходника

```
Executes the given \p schedule with a \p computeRequest and an optional
\p errorLogger. Concurrently invokes \p callback after evaluation of
each uncached output in the request, and immediatelly after hitting the
cache for cached outputs in the request.
```

<a id="sym-767223"></a>

## VdfParallelExecutorEngineBase::_LeafTask::_LeafTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorEngineBase.h, строка 117 · function

```
VdfParallelExecutorEngineBase::_LeafTask::_LeafTask(This * engine,const VdfEvaluationState & state,const VdfMaskedOutput & output,const size_t requestedIndex,Callback & callback)
```

AST · строки 117–129

```
122 Инициализирует — : _engine(engine), _state(state), _output(output), _requestedIndex(requestedIndex), _callback(callback), _evaluationStage(0)
129 Пустое тело функции.
```

<a id="sym-767224"></a>

## VdfParallelExecutorEngineBase::_LeafTask::execute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorEngineBase.h, строка 132 · prototype

```
WorkTaskGraph::BaseTask * VdfParallelExecutorEngineBase::_LeafTask::execute()
```

[Разбор связанной реализации](symbols-0768.md#sym-767280)

Комментарий исходника

```
Task execution entry point.
```

<a id="sym-767225"></a>

## VdfParallelExecutorEngineBase::_ComputeTask::_ComputeTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorEngineBase.h, строка 147 · function

```
VdfParallelExecutorEngineBase::_ComputeTask::_ComputeTask(This * engine,const VdfEvaluationState & state,const VdfNode & node,VdfScheduleTaskId taskIndex)
```

AST · строки 147–157

```
151 Инициализирует — : _engine(engine), _state(state), _node(node), _taskIndex(taskIndex), _evaluationStage(0)
157 Пустое тело функции.
```

<a id="sym-767226"></a>

## VdfParallelExecutorEngineBase::_ComputeTask::execute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorEngineBase.h, строка 160 · prototype

```
WorkTaskGraph::BaseTask * VdfParallelExecutorEngineBase::_ComputeTask::execute()
```

[Разбор связанной реализации](symbols-0768.md#sym-767281)

Комментарий исходника

```
Task execution entry point.
```

<a id="sym-767227"></a>

## VdfParallelExecutorEngineBase::_InputsTask::_InputsTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorEngineBase.h, строка 174 · function

```
VdfParallelExecutorEngineBase::_InputsTask::_InputsTask(This * engine,const VdfEvaluationState & state,const VdfNode & node,VdfScheduleTaskIndex taskIndex)
```

AST · строки 174–184

```
178 Инициализирует — : _engine(engine), _state(state), _node(node), _taskIndex(taskIndex), _evaluationStage(0)
184 Пустое тело функции.
```

<a id="sym-767228"></a>

## VdfParallelExecutorEngineBase::_InputsTask::execute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorEngineBase.h, строка 187 · prototype

```
WorkTaskGraph::BaseTask * VdfParallelExecutorEngineBase::_InputsTask::execute()
```

[Разбор связанной реализации](symbols-0768.md#sym-767282)

Комментарий исходника

```
Task execution entry point.
```

<a id="sym-767229"></a>

## VdfParallelExecutorEngineBase::_KeepTask::_KeepTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorEngineBase.h, строка 201 · function

```
VdfParallelExecutorEngineBase::_KeepTask::_KeepTask(This * engine,const VdfEvaluationState & state,const VdfNode & node,VdfScheduleTaskIndex taskIndex)
```

AST · строки 201–211

```
205 Инициализирует — : _engine(engine), _state(state), _node(node), _taskIndex(taskIndex), _evaluationStage(0)
211 Пустое тело функции.
```

<a id="sym-767230"></a>

## VdfParallelExecutorEngineBase::_KeepTask::execute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorEngineBase.h, строка 214 · prototype

```
WorkTaskGraph::BaseTask * VdfParallelExecutorEngineBase::_KeepTask::execute()
```

[Разбор связанной реализации](symbols-0768.md#sym-767283)

Комментарий исходника

```
Task execution entry point.
```

<a id="sym-767231"></a>

## VdfParallelExecutorEngineBase::_TouchTask::_TouchTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorEngineBase.h, строка 229 · function

```
VdfParallelExecutorEngineBase::_TouchTask::_TouchTask(This * engine,const VdfOutput & dest,const VdfOutput & source)
```

AST · строки 229–236

```
232 Инициализирует — : _engine(engine), _dest(dest), _source(source)
236 Пустое тело функции.
```

<a id="sym-767232"></a>

## VdfParallelExecutorEngineBase::_TouchTask::execute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorEngineBase.h, строка 239 · prototype

```
WorkTaskGraph::BaseTask * VdfParallelExecutorEngineBase::_TouchTask::execute()
```

[Разбор связанной реализации](symbols-0768.md#sym-767284)

Комментарий исходника

```
Task execution entry point.
```

<a id="sym-767233"></a>

## VdfParallelExecutorEngineBase::_ComputeAllTask::_ComputeAllTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorEngineBase.h, строка 250 · function

```
VdfParallelExecutorEngineBase::_ComputeAllTask::_ComputeAllTask(This * engine,const VdfEvaluationState & state,const VdfNode & node)
```

AST · строки 250–258

```
253 Инициализирует — : _engine(engine), _state(state), _node(node), _completed(false)
258 Пустое тело функции.
```

<a id="sym-767234"></a>

## VdfParallelExecutorEngineBase::_ComputeAllTask::execute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorEngineBase.h, строка 260 · prototype

```
WorkTaskGraph::BaseTask * VdfParallelExecutorEngineBase::_ComputeAllTask::execute()
```

[Разбор связанной реализации](symbols-0768.md#sym-767285)

<a id="sym-767235"></a>

## VdfParallelExecutorEngineBase::_ResetState

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorEngineBase.h, строка 271 · prototype

```
void VdfParallelExecutorEngineBase::_ResetState(const VdfSchedule & schedule)
```

[Разбор связанной реализации](symbols-0768.md#sym-767278)

Комментарий исходника

```
Reset the engine's internal state. Every round of evaluation starts with
clean state.
```

<a id="sym-767236"></a>

## VdfParallelExecutorEngineBase::_RunOutput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorEngineBase.h, строка 277 · prototype

```
void VdfParallelExecutorEngineBase::_RunOutput(const VdfEvaluationState & state,const VdfMaskedOutput & maskedOutput,const size_t requestedIndex,Callback & callback,WorkTaskGraph::TaskList * taskList)
```

[Разбор связанной реализации](symbols-0768.md#sym-767279)

Комментарий исходника

```
Run a single, requested output. If the output is uncached, this will
reset the internal state (if not already done), and add the leaf task to
the task list.
```

<a id="sym-767237"></a>

## VdfParallelExecutorEngineBase::_SpawnRequestedTasks

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorEngineBase.h, строка 287 · prototype

```
void VdfParallelExecutorEngineBase::_SpawnRequestedTasks(const VdfEvaluationState & state,const VdfNode & node,WorkTaskGraph::BaseTask * successor,WorkTaskGraph::BaseTask ** bypass)
```

[Разбор связанной реализации](symbols-0768.md#sym-767286)

Комментарий исходника

```
Spawn the task(s) requested for a given node. These are the tasks spawn
as entry points into evaluating the schedule. Remaining tasks will be
spawn as input dependencies to these requested tasks.
```

<a id="sym-767238"></a>

## VdfParallelExecutorEngineBase::_SpawnOrBypass

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorEngineBase.h, строка 297 · prototype

```
void VdfParallelExecutorEngineBase::_SpawnOrBypass(WorkTaskGraph::BaseTask * task,WorkTaskGraph::BaseTask ** bypass)
```

[Разбор связанной реализации](symbols-0768.md#sym-767287)

Комментарий исходника

```
Spawn a new task, or assign the task to the bypass output parameter,
if no task has previously been assigned to bypass. The output
parameter can later be used to drive scheduler bypassing in order to
reduce scheduling overhead.
```

<a id="sym-767239"></a>

## VdfParallelExecutorEngineBase::_ProcessLeafTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorEngineBase.h, строка 307 · prototype

```
bool VdfParallelExecutorEngineBase::_ProcessLeafTask(WorkTaskGraph::BaseTask * task,const VdfEvaluationState & state,const VdfMaskedOutput & maskedOutput,const size_t requestedIndex,Callback & callback,_EvaluationStage * evaluationStage,WorkTaskGraph::BaseTask ** bypass)
```

[Разбор связанной реализации](symbols-0768.md#sym-767288)

Комментарий исходника

```
The task execution entry point for the scheduled leaf tasks. These tasks
are the main entry points to evaluation. The engine will spawn one leaf
task for each uncached requested output. Returns true if the task is not
done after returning, and must therefore be recycled for re-execution
after all its input dependencies have been completed.
```

<a id="sym-767240"></a>

## VdfParallelExecutorEngineBase::_ProcessComputeTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorEngineBase.h, строка 320 · prototype

```
bool VdfParallelExecutorEngineBase::_ProcessComputeTask(WorkTaskGraph::BaseTask * task,const VdfEvaluationState & state,const VdfNode & node,const VdfScheduleComputeTask & scheduleTask,_EvaluationStage * evaluationStage,WorkTaskGraph::BaseTask ** bypass)
```

[Разбор связанной реализации](symbols-0768.md#sym-767289)

Комментарий исходника

```
The task execution entry point for scheduled compute tasks. Returns
true if the task is not done after returning, and must therefore be
recycled for re-execution after all its input dependencies have been
completed.
```

<a id="sym-767241"></a>

## VdfParallelExecutorEngineBase::_ProcessInputsTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorEngineBase.h, строка 332 · prototype

```
bool VdfParallelExecutorEngineBase::_ProcessInputsTask(WorkTaskGraph::BaseTask * task,const VdfEvaluationState & state,const VdfNode & node,const VdfScheduleInputsTask & scheduleTask,_EvaluationStage * evaluationStage,WorkTaskGraph::BaseTask ** bypass)
```

[Разбор связанной реализации](symbols-0768.md#sym-767290)

Комментарий исходника

```
The task execution entry point for scheduled inputs tasks. Returns
true if the task is not done after returning, and must therefore be
recycled for re-execution after all its input dependencies have been
completed.
```

<a id="sym-767242"></a>

## VdfParallelExecutorEngineBase::_ProcessKeepTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorEngineBase.h, строка 344 · prototype

```
bool VdfParallelExecutorEngineBase::_ProcessKeepTask(WorkTaskGraph::BaseTask * task,const VdfEvaluationState & state,const VdfNode & node,_EvaluationStage * evaluationStage,WorkTaskGraph::BaseTask ** bypass)
```

[Разбор связанной реализации](symbols-0768.md#sym-767291)

Комментарий исходника

```
The task execution entry point for scheduled keep tasks. Returns
true if the task is not done after returning, and must therefore be
recycled for re-execution after all its input dependencies have been
completed.
```

<a id="sym-767243"></a>

## VdfParallelExecutorEngineBase::_InvokeKeepTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorEngineBase.h, строка 355 · prototype

```
bool VdfParallelExecutorEngineBase::_InvokeKeepTask(const VdfScheduleTaskIndex idx,const VdfNode & node,const VdfEvaluationState & state,WorkTaskGraph::BaseTask * successor,WorkTaskGraph::BaseTask ** bypass)
```

[Разбор связанной реализации](symbols-0768.md#sym-767292)

Комментарий исходника

```
Invokes a keep task, as an input dependency to the successor task.
Returns true if the successor must wait for completion of the newly
invoked task. If this method returns false, the input dependency
has already been fulfilled.
```

<a id="sym-767244"></a>

## VdfParallelExecutorEngineBase::_InvokeTouchTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorEngineBase.h, строка 365 · prototype

```
void VdfParallelExecutorEngineBase::_InvokeTouchTask(const VdfOutput & dest,const VdfOutput & source)
```

[Разбор связанной реализации](symbols-0768.md#sym-767293)

Комментарий исходника

```
Invokes a touch task, touching all outputs between dest and source. The
touching happens in the background. Only the root task synchronizes on
this work.
```

<a id="sym-767245"></a>

## VdfParallelExecutorEngineBase::_InvokeComputeTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorEngineBase.h, строка 373 · prototype

```
bool VdfParallelExecutorEngineBase::_InvokeComputeTask(const VdfScheduleTaskId taskIndex,const VdfEvaluationState & state,const VdfNode & node,WorkTaskGraph::BaseTask * successor,WorkTaskGraph::BaseTask ** bypass)
```

[Разбор связанной реализации](symbols-0768.md#sym-767294)

Комментарий исходника

```
Invokes a compute task, as an input dependency to the successor task.
Returns true if the successor must wait for completion of the newly
invoked task. If this method returns false, the input dependency
has already been fulfilled.
```

<a id="sym-767246"></a>

## VdfParallelExecutorEngineBase::_InvokeComputeTasks

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorEngineBase.h, строка 382 · prototype

```
bool VdfParallelExecutorEngineBase::_InvokeComputeTasks(const Iterable & tasks,const VdfEvaluationState & state,const VdfNode & node,WorkTaskGraph::BaseTask * successor,WorkTaskGraph::BaseTask ** bypass)
```

[Разбор связанной реализации](symbols-0768.md#sym-767295)

Комментарий исходника

```
Calls _InvokeComputeTask on an iterable range of tasks.
```

<a id="sym-767247"></a>

## VdfParallelExecutorEngineBase::_IsInputDependencyCached

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorEngineBase.h, строка 391 · prototype

```
bool VdfParallelExecutorEngineBase::_IsInputDependencyCached(VdfScheduleInputDependencyUniqueIndex uniqueIndex,const VdfOutput & output,const VdfMask & mask)
```

[Разбор связанной реализации](symbols-0768.md#sym-767296)

Комментарий исходника

```
Check whether the output attached to the input dependency has already
been cached.
```

<a id="sym-767248"></a>

## VdfParallelExecutorEngineBase::_InvokeComputeOrKeepTasks

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorEngineBase.h, строка 399 · prototype

```
bool VdfParallelExecutorEngineBase::_InvokeComputeOrKeepTasks(const VdfScheduleInputDependency & input,const VdfEvaluationState & state,WorkTaskGraph::BaseTask * successor,WorkTaskGraph::BaseTask ** bypass)
```

[Разбор связанной реализации](symbols-0768.md#sym-767297)

Комментарий исходника

```
Calls _InvokeComputeTask on a range of tasks specified by input.
Alternatively, if input specifies a keep task, this method will invoke
the keep task instead.
```

<a id="sym-767249"></a>

## VdfParallelExecutorEngineBase::_InvokeComputeOrKeepTasks

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorEngineBase.h, строка 409 · prototype

```
bool VdfParallelExecutorEngineBase::_InvokeComputeOrKeepTasks(const VdfOutput & output,const VdfEvaluationState & state,WorkTaskGraph::BaseTask * successor,WorkTaskGraph::BaseTask ** bypass)
```

[Разбор связанной реализации](symbols-0768.md#sym-767298)

Комментарий исходника

```
Calls _InvokeComputeTask on a range of tasks providing values for the
specified output. Alternatively, if the values for the specified output
are being provided by a keep task, this method will invoke the keep task
instead.
```

<a id="sym-767250"></a>

## VdfParallelExecutorEngineBase::_InvokePrereqInputs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorEngineBase.h, строка 419 · prototype

```
bool VdfParallelExecutorEngineBase::_InvokePrereqInputs(const VdfScheduleInputsTask & scheduleTask,const VdfEvaluationState & state,WorkTaskGraph::BaseTask * successor,WorkTaskGraph::BaseTask ** bypass)
```

[Разбор связанной реализации](symbols-0768.md#sym-767299)

Комментарий исходника

```
Invokes all the compute tasks required to fulfill all prereq
dependencies. Returns true if the successor must wait for completion of
the newly invoked tasks. If this method returns false, the input
dependencies have already been fulfilled.
```

<a id="sym-767251"></a>

## VdfParallelExecutorEngineBase::_InvokeOptionalInputs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorEngineBase.h, строка 430 · prototype

```
bool VdfParallelExecutorEngineBase::_InvokeOptionalInputs(const VdfScheduleInputsTask & scheduleTask,const VdfEvaluationState & state,const VdfNode & node,WorkTaskGraph::BaseTask * successor,WorkTaskGraph::BaseTask ** bypass)
```

[Разбор связанной реализации](symbols-0768.md#sym-767300)

Комментарий исходника

```
Invokes all the compute tasks required to fulfill all optional input
dependencies (those dependent on the results of prereqs). Returns true
if the successor must wait for completion of the newly invoked tasks. If
this method returns false, the input dependencies have already been
fulfilled.
```

<a id="sym-767252"></a>

## VdfParallelExecutorEngineBase::_InvokeRequiredInputs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorEngineBase.h, строка 442 · prototype

```
bool VdfParallelExecutorEngineBase::_InvokeRequiredInputs(const VdfScheduleComputeTask & scheduleTask,const VdfEvaluationState & state,WorkTaskGraph::BaseTask * successor,WorkTaskGraph::BaseTask ** bypass)
```

[Разбор связанной реализации](symbols-0768.md#sym-767301)

Комментарий исходника

```
Invokes all the compute tasks required to fulfill all required input
dependencies (those not dependent on prereqs, and read/writes). Returns
true if the successor must wait for completion of the newly invoked
tasks. If this method returns false, the input dependencies have already
been fulfilled.
```

<a id="sym-767253"></a>

## VdfParallelExecutorEngineBase::_InvokeInputsTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorEngineBase.h, строка 452 · prototype

```
bool VdfParallelExecutorEngineBase::_InvokeInputsTask(const VdfScheduleComputeTask & scheduleTask,const VdfEvaluationState & state,const VdfNode & node,WorkTaskGraph::BaseTask * successor,WorkTaskGraph::BaseTask ** bypass)
```

[Разбор связанной реализации](symbols-0768.md#sym-767302)

Комментарий исходника

```
Invokes an inputs task, as an input dependency to the successor task.
Returns true if the successor must wait for completion of the newly
invoked task. If this method returns false, the input dependency
has already been fulfilled.
```

<a id="sym-767254"></a>

## VdfParallelExecutorEngineBase::_InvokePrepTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorEngineBase.h, строка 463 · prototype

```
bool VdfParallelExecutorEngineBase::_InvokePrepTask(const VdfScheduleComputeTask & scheduleTask,const VdfEvaluationState & state,const VdfNode & node,WorkTaskGraph::BaseTask * successor)
```

[Разбор связанной реализации](symbols-0768.md#sym-767303)

Комментарий исходника

```
Invokes a task that prepares a node for execution, as an input
dependency to the successor task. Returns true if the successor must
wait for completion of the newly invoked task. If this method returns
false, the input dependency has already been fulfilled.
```

<a id="sym-767255"></a>

## VdfParallelExecutorEngineBase::_PrepareNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorEngineBase.h, строка 472 · prototype

```
void VdfParallelExecutorEngineBase::_PrepareNode(const VdfEvaluationState & state,const VdfNode & node)
```

[Разбор связанной реализации](symbols-0768.md#sym-767304)

Комментарий исходника

```
Prepares a node for execution. Every node has to be prepared exactly
once. Nodes with multiple invocations will be prepared by the first
compute task that gets to the node preparation stage.
```

<a id="sym-767256"></a>

## VdfParallelExecutorEngineBase::_PrepareOutput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorEngineBase.h, строка 477 · prototype

```
void VdfParallelExecutorEngineBase::_PrepareOutput(const VdfSchedule & schedule,const VdfSchedule::OutputId outputId)
```

[Разбор связанной реализации](symbols-0768.md#sym-767305)

Комментарий исходника

```
Prepares an output for execution.
```

<a id="sym-767257"></a>

## VdfParallelExecutorEngineBase::_CreateScratchCache

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorEngineBase.h, строка 483 · prototype

```
void VdfParallelExecutorEngineBase::_CreateScratchCache(const VdfOutput & output,const _DataHandle dataHandle,const VdfMask & mask,VdfExecutorBufferData * scratchBuffer)
```

[Разбор связанной реализации](symbols-0768.md#sym-767306)

Комментарий исходника

```
Create the cache for the scratch buffer. This will make sure the cache
can accomodate all the data denoted by mask.
```

<a id="sym-767258"></a>

## VdfParallelExecutorEngineBase::_EvaluateNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorEngineBase.h, строка 491 · prototype

```
void VdfParallelExecutorEngineBase::_EvaluateNode(const VdfScheduleComputeTask & scheduleTask,const VdfEvaluationState & state,const VdfNode & node,WorkTaskGraph::BaseTask * successor)
```

[Разбор связанной реализации](symbols-0768.md#sym-767307)

Комментарий исходника

```
Evaluate a node by either invoking its Compute() method, or passing
through all data.
```

<a id="sym-767259"></a>

## VdfParallelExecutorEngineBase::_ComputeNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorEngineBase.h, строка 498 · prototype

```
void VdfParallelExecutorEngineBase::_ComputeNode(const VdfScheduleComputeTask & scheduleTask,const VdfEvaluationState & state,const VdfNode & node)
```

[Разбор связанной реализации](symbols-0768.md#sym-767308)

Комментарий исходника

```
Compute a node by invoking its Compute() method.
```

<a id="sym-767260"></a>

## VdfParallelExecutorEngineBase::_PassThroughNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorEngineBase.h, строка 504 · prototype

```
void VdfParallelExecutorEngineBase::_PassThroughNode(const VdfScheduleComputeTask & scheduleTask,const VdfEvaluationState & state,const VdfNode & node)
```

[Разбор связанной реализации](symbols-0768.md#sym-767309)

Комментарий исходника

```
Pass all the read/write data through the node.
```

<a id="sym-767261"></a>

## VdfParallelExecutorEngineBase::_ProcessOutput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorEngineBase.h, строка 510 · prototype

```
void VdfParallelExecutorEngineBase::_ProcessOutput(const VdfScheduleComputeTask & scheduleTask,const VdfEvaluationState & state,const VdfOutput & output,const VdfSchedule::OutputId outputId,const _DataHandle dataHandle,const bool hasAssociatedInput,VdfExecutorBufferData * privateBuffer)
```

[Разбор связанной реализации](symbols-0768.md#sym-767310)

Комментарий исходника

```
Process an output after execution.
```

<a id="sym-767262"></a>

## VdfParallelExecutorEngineBase::_PrepareReadWriteBuffer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorEngineBase.h, строка 521 · prototype

```
void VdfParallelExecutorEngineBase::_PrepareReadWriteBuffer(const VdfOutput & output,const VdfSchedule::OutputId outputId,const VdfMask & mask,const VdfSchedule & schedule,VdfExecutorBufferData * privateBuffer)
```

[Разбор связанной реализации](symbols-0768.md#sym-767311)

Комментарий исходника

```
Prepares a read/write buffer by ensure that the private data is
available at the output.
```

<a id="sym-767263"></a>

## VdfParallelExecutorEngineBase::_PassOrCopyBuffer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorEngineBase.h, строка 530 · prototype

```
void VdfParallelExecutorEngineBase::_PassOrCopyBuffer(const VdfOutput & output,const VdfOutput & source,const VdfMask & inputMask,const VdfSchedule & schedule,VdfExecutorBufferData * privateBuffer)
```

[Разбор связанной реализации](symbols-0768.md#sym-767312)

Комментарий исходника

```
Pass a read/write buffer from the source output to the destination
output, or copy the data if required.
```

<a id="sym-767264"></a>

## VdfParallelExecutorEngineBase::_PassBuffer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorEngineBase.h, строка 540 · prototype

```
void VdfParallelExecutorEngineBase::_PassBuffer(VdfExecutorBufferData * fromBuffer,VdfExecutorBufferData * toBuffer) const
```

[Разбор связанной реализации](symbols-0768.md#sym-767313)

Комментарий исходника

```
Pass a read/write buffer from the source buffer to the destination
buffer.
```

<a id="sym-767265"></a>

## VdfParallelExecutorEngineBase::_CopyBuffer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorEngineBase.h, строка 546 · prototype

```
void VdfParallelExecutorEngineBase::_CopyBuffer(const VdfOutput & output,const VdfOutput & source,const VdfMask & fromMask,VdfExecutorBufferData * toData) const
```

[Разбор связанной реализации](symbols-0768.md#sym-767314)

Комментарий исходника

```
Copy a read/write buffer from the source output to the destination
output.
```

<a id="sym-767266"></a>

## VdfParallelExecutorEngineBase::_PublishScratchBuffers

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorEngineBase.h, строка 553 · prototype

```
void VdfParallelExecutorEngineBase::_PublishScratchBuffers(const VdfSchedule & schedule,const VdfNode & node)
```

[Разбор связанной реализации](symbols-0768.md#sym-767315)

Комментарий исходника

```
Publish the data in the scratch buffers of this node.
```

<a id="sym-767267"></a>

## VdfParallelExecutorEngineBase::_AbsorbPublicBuffer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorEngineBase.h, строка 560 · prototype

```
VdfVector * VdfParallelExecutorEngineBase::_AbsorbPublicBuffer(const VdfOutput & output,const _DataHandle dataHandle,const VdfMask & haveMask)
```

[Разбор связанной реализации](symbols-0768.md#sym-767316)

Комментарий исходника

```
Copies all of the publicly available data missing from \p haveMask into
the scratch buffer and extends the executor cache mask. Returns a pointer
to the destination vector if any data was copied.
```

<a id="sym-767268"></a>

## VdfParallelExecutorEngineBase::_DetectInterruption

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorEngineBase.h, строка 568 · prototype

```
bool VdfParallelExecutorEngineBase::_DetectInterruption(const VdfEvaluationState & state,const VdfNode & node)
```

[Разбор связанной реализации](symbols-0768.md#sym-767317)

Комментарий исходника

```
Detects interruption by querying the executor interruption API and
calling into the derived engine to do cycle detection. Sets the
interruption flag if interruption (or a cycle) has been detected.
```

<a id="sym-767269"></a>

## VdfParallelExecutorEngineBase::_HasDetectedInterruption

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorEngineBase.h, строка 574 · prototype

```
bool VdfParallelExecutorEngineBase::_HasDetectedInterruption() const
```

[Разбор связанной реализации](symbols-0768.md#sym-767318)

Комментарий исходника

```
Returns true if the interruption flag (as determined by
_DetectInterruption()) has been set.
```

<a id="sym-767270"></a>

## VdfParallelExecutorEngineBase::_TransportErrors

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorEngineBase.h, строка 578 · prototype

```
void VdfParallelExecutorEngineBase::_TransportErrors(const TfErrorMark & errorMark)
```

[Разбор связанной реализации](symbols-0768.md#sym-767319)

Комментарий исходника

```
Create an error transport out of an error mark to enable transferring
the errors to the calling thread later on.
```

<a id="sym-767271"></a>

## VdfParallelExecutorEngineBase::_PostTransportedErrors

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorEngineBase.h, строка 581 · prototype

```
void VdfParallelExecutorEngineBase::_PostTransportedErrors()
```

[Разбор связанной реализации](symbols-0768.md#sym-767320)

Комментарий исходника

```
Post all the transported errors on the calling thread.
```

<a id="sym-767272"></a>

## VdfParallelExecutorEngineBase::_Self

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorEngineBase.h, строка 584 · function

```
Derived & VdfParallelExecutorEngineBase::_Self()
```

Границы Ctags · строки 584–586

```
585 Возвращает *static_cast<Derived *>(this)
```

<a id="sym-767273"></a>

## VdfParallelExecutorEngineBase::VdfParallelExecutorEngineBase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorEngineBase.h, строка 625 · function

```
VdfParallelExecutorEngineBase::VdfParallelExecutorEngineBase(const VdfExecutorInterface & executor,DataManager * dataManager)
```

AST · строки 625–637

```
627 Инициализирует — : _executor(executor), _dataManager(dataManager), _resetState(), _computeTasks(&_taskGraph), _inputsTasks(&_taskGraph), _prepTasks(&_taskGraph), _keepTasks(&_taskGraph), _isInterrupted()
636 Пустое тело функции.
```

<a id="sym-767274"></a>

## VdfParallelExecutorEngineBase::~VdfParallelExecutorEngineBase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorEngineBase.h, строка 641 · function

```
VdfParallelExecutorEngineBase::~VdfParallelExecutorEngineBase()
```

AST · строки 641–643

```
642 Пустое тело функции.
```

<a id="sym-767275"></a>

## VdfParallelExecutorEngineBase::RunSchedule

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorEngineBase.h, строка 648 · function

```
void VdfParallelExecutorEngineBase::RunSchedule(const VdfSchedule & schedule,const VdfRequest & computeRequest,VdfExecutorErrorLogger * errorLogger,Callback && callback)
```

AST · строки 648–722

```
654 Вызывает TRACE_SCOPE("VdfParallelExecutorEngineBase::RunSchedule")
657 Вызывает TF_PY_ALLOW_THREADS_IN_SCOPE()
660 Вызывает _dataManager->Resize(*schedule.GetNetwork())
663 Вызывает _resetState.store(false, std::memory_order_relaxed)
666 Объявляет — VdfEvaluationState state(_executor, schedule, errorLogger);
670 Объявляет — VdfRequest::IndexedView view(computeRequest);
675 Объявляет — VdfParallelExecutorEngineBase<Derived, DataManager> *engine = this;
676 Вызывает _isolatingDispatcher.Run([engine, &state, &view, &callback] { // Collect all the leaf tasks, which are the entry point for evaluation. // We will later spawn all these tasks together. WorkTaskGraph::TaskLists taskLists; // Run all the outputs in parallel. This will reset the internal state, // if necessary, and collect all the leaf tasks for uncached outputs. WorkParallelForN( view.GetSize(), [engine, &state, &view, &callback, &taskLists] (size_t b, size_t e) { WorkTaskGraph::TaskList *taskList = &taskLists.local(); for (size_t i = b; i != e; ++i) { if (const VdfMaskedOutput *maskedOutput = view.Get(i)) { engine->_RunOutput( state, *maskedOutput, i, callback, taskList); } } }); // Now, spawn all the leaf tasks for uncached outputs. We need to first // check the cache for all requested outputs, before even running the // first uncached one. Otherwise, we could get cache hits for outputs // that were just computed, failing to invoke the callback. engine->_taskGraph.RunLists(taskLists); // Now, wait for all the tasks to complete. { TRACE_SCOPE( "VdfParallelExecutorEngineBase::RunSchedule " "(wait for parallel tasks)"); engine->_taskGraph.Wait(); } })
711 Вызывает _isolatingDispatcher.Wait()
715 Вызывает _Self()._FinalizeEvaluation()
718 Вызывает _isInterrupted.store(false, std::memory_order_relaxed)
721 Вызывает _PostTransportedErrors()
```

<a id="sym-767276"></a>

## VdfParallelExecutorEngineBase::RunSchedule::__anon481c1f040202

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorEngineBase.h, строка 676 · function

```
VdfParallelExecutorEngineBase::RunSchedule::__anon481c1f040202
```

Лямбда AST · строки 676–709

```
676 Захват лямбды — [engine, &state, &view, &callback]
679 Объявляет — WorkTaskGraph::TaskLists taskLists;
683 Вызывает WorkParallelForN( view.GetSize(), [engine, &state, &view, &callback, &taskLists] (size_t b, size_t e) { WorkTaskGraph::TaskList *taskList = &taskLists.local(); for (size_t i = b; i != e; ++i) { if (const VdfMaskedOutput *maskedOutput = view.Get(i)) { engine->_RunOutput( state, *maskedOutput, i, callback, taskList); } } })
700 Вызывает engine->_taskGraph.RunLists(taskLists)
704 Вызывает TRACE_SCOPE( "VdfParallelExecutorEngineBase::RunSchedule " "(wait for parallel tasks)")
707 Вызывает engine->_taskGraph.Wait()
```

<a id="sym-767277"></a>

## VdfParallelExecutorEngineBase::RunSchedule::__anon481c1f040202::__anon481c1f040302

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorEngineBase.h, строка 686 · function

```
VdfParallelExecutorEngineBase::RunSchedule::__anon481c1f040202::__anon481c1f040302(size_t b, size_t e)
```

Лямбда AST · строки 686–694

```
685 Захват лямбды — [engine, &state, &view, &callback, &taskLists]
687 Объявляет — WorkTaskGraph::TaskList *taskList = &taskLists.local();
688 Цикл — for (size_t i = b; i != e; ++i)
689   Если (const VdfMaskedOutput *maskedOutput = view.Get(i))
690     Вызывает engine->_RunOutput( state, *maskedOutput, i, callback, taskList)
```

<a id="sym-767278"></a>

## VdfParallelExecutorEngineBase::_ResetState

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorEngineBase.h, строка 726 · function

```
void VdfParallelExecutorEngineBase::_ResetState(const VdfSchedule & schedule)
```

AST · строки 726–748

```
729 Вызывает TRACE_FUNCTION()
735 Объявляет — const size_t numUniqueDeps = schedule.GetNumUniqueInputDependencies();
736 Вызывает _dependencyState.reset(new std::atomic<uint8_t>[numUniqueDeps])
737 Объявляет — char *const dependencyState = reinterpret_cast<char*>(_dependencyState.get());
739 Вызывает memset(dependencyState, 0, sizeof(std::atomic<uint8_t>) * numUniqueDeps)
744 Вызывает _computeTasks.Reset(schedule.GetNumComputeTasks())
745 Вызывает _inputsTasks.Reset(schedule.GetNumInputsTasks())
746 Вызывает _prepTasks.Reset(schedule.GetNumPrepTasks())
747 Вызывает _keepTasks.Reset(schedule.GetNumKeepTasks())
```

<a id="sym-767279"></a>

## VdfParallelExecutorEngineBase::_RunOutput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorEngineBase.h, строка 753 · function

```
void VdfParallelExecutorEngineBase::_RunOutput(const VdfEvaluationState & state,const VdfMaskedOutput & maskedOutput,const size_t requestedIndex,Callback & callback,WorkTaskGraph::TaskList * taskList)
```

AST · строки 753–787

```
761 Объявляет — const VdfOutput &output = *maskedOutput.GetOutput();
762 Объявляет — const VdfMask &mask = maskedOutput.GetMask();
768 Если (_executor.GetOutputValue(output, mask))
769   Вызывает callback(maskedOutput, requestedIndex)
770   Завершает вызов без значения
776 Объявляет — bool isReset = _resetState.load(std::memory_order_relaxed);
777 Если (!isReset && _resetState.compare_exchange_strong(isReset, true))
778   Вызывает _ResetState(state.GetSchedule())
783 Объявляет — WorkTaskGraph::BaseTask * task = _taskGraph.AllocateTask< _LeafTask<Callback> >( this, state, maskedOutput, requestedIndex, callback);
786 Вызывает taskList->push_back(task)
```

<a id="sym-767280"></a>

## VdfParallelExecutorEngineBase::_LeafTask::execute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorEngineBase.h, строка 793 · function

```
WorkTaskGraph::BaseTask * VdfParallelExecutorEngineBase::_LeafTask::execute()
```

AST · строки 793–820

```
798 Вызывает AddChildReference()
801 Объявляет — WorkTaskGraph::BaseTask *bypass = nullptr;
805 Если (_engine->_ProcessLeafTask( this, _state, _output, _requestedIndex, _callback, &_evaluationStage, &bypass))
808   Вызывает _RecycleAsContinuation()
814 Иначе
815   Вызывает RemoveChildReference()
819 Возвращает bypass
```

<a id="sym-767281"></a>

## VdfParallelExecutorEngineBase::_ComputeTask::execute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorEngineBase.h, строка 824 · function

```
WorkTaskGraph::BaseTask * VdfParallelExecutorEngineBase::_ComputeTask::execute()
```

Границы Ctags · строки 824–865

```
828 Объявляет — TfErrorMark errorMark;
833 Вызывает AddChildReference()
836 Объявляет — WorkTaskGraph::BaseTask *bypass = nullptr;
839 Объявляет — const VdfScheduleComputeTask &scheduleTask = _state.GetSchedule().GetComputeTask(_taskIndex);
844 Если (_engine->_ProcessComputeTask( this, _state, _node, scheduleTask, &_evaluationStage, &bypass))
846   Вызывает _RecycleAsContinuation()
852 Иначе
853   Вызывает _engine->_computeTasks.MarkDone(_taskIndex)
854   Вызывает RemoveChildReference()
859 Если (!errorMark.IsClean())
860   Вызывает _engine->_TransportErrors(errorMark)
864 Возвращает bypass
```

<a id="sym-767282"></a>

## VdfParallelExecutorEngineBase::_InputsTask::execute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorEngineBase.h, строка 869 · function

```
WorkTaskGraph::BaseTask * VdfParallelExecutorEngineBase::_InputsTask::execute()
```

Границы Ctags · строки 869–899

```
874 Вызывает AddChildReference()
877 Объявляет — WorkTaskGraph::BaseTask *bypass = nullptr;
880 Объявляет — const VdfScheduleInputsTask &scheduleTask = _state.GetSchedule().GetInputsTask(_taskIndex);
885 Если (_engine->_ProcessInputsTask( this, _state, _node, scheduleTask, &_evaluationStage, &bypass))
887   Вызывает _RecycleAsContinuation()
892 Иначе
893   Вызывает _engine->_inputsTasks.MarkDone(_taskIndex)
894   Вызывает RemoveChildReference()
898 Возвращает bypass
```

<a id="sym-767283"></a>

## VdfParallelExecutorEngineBase::_KeepTask::execute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorEngineBase.h, строка 903 · function

```
WorkTaskGraph::BaseTask * VdfParallelExecutorEngineBase::_KeepTask::execute()
```

Границы Ctags · строки 903–929

```
908 Вызывает AddChildReference()
911 Объявляет — WorkTaskGraph::BaseTask *bypass = nullptr;
915 Если (_engine->_ProcessKeepTask( this, _state, _node, &_evaluationStage, &bypass))
917   Вызывает _RecycleAsContinuation()
922 Иначе
923   Вызывает _engine->_keepTasks.MarkDone(_taskIndex)
924   Вызывает RemoveChildReference()
928 Возвращает bypass
```

<a id="sym-767284"></a>

## VdfParallelExecutorEngineBase::_TouchTask::execute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorEngineBase.h, строка 933 · function

```
WorkTaskGraph::BaseTask * VdfParallelExecutorEngineBase::_TouchTask::execute()
```

Границы Ctags · строки 933–945

```
937 Объявляет — const VdfOutput *output = VdfGetAssociatedSourceOutput(_dest);
938 Цикл с условием — while (output && output != &_source)
939   Вызывает _engine->_Self()._Touch(*output)
940   Записывает в output значение VdfGetAssociatedSourceOutput(*output)
944 Возвращает nullptr
```

<a id="sym-767285"></a>

## VdfParallelExecutorEngineBase::_ComputeAllTask::execute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorEngineBase.h, строка 949 · function

```
WorkTaskGraph::BaseTask * VdfParallelExecutorEngineBase::_ComputeAllTask::execute()
```

Границы Ctags · строки 949–982

```
951 Если (_completed)
952   Возвращает nullptr
958 Вызывает AddChildReference()
961 Объявляет — const bool invoked = _engine->_InvokeComputeTasks( _state.GetSchedule().GetComputeTaskIds(_node), _state, _node, this, nullptr);
969 Если (invoked)
970   Вызывает _RecycleAsContinuation()
971   Записывает в _completed значение true
976 Иначе
977   Вызывает RemoveChildReference()
981 Возвращает nullptr
```

<a id="sym-767286"></a>

## VdfParallelExecutorEngineBase::_SpawnRequestedTasks

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorEngineBase.h, строка 986 · function

```
void VdfParallelExecutorEngineBase::_SpawnRequestedTasks(const VdfEvaluationState & state,const VdfNode & node,WorkTaskGraph::BaseTask * successor,WorkTaskGraph::BaseTask ** bypass)
```

AST · строки 986–1031

```
993 Объявляет — const VdfSchedule &schedule = state.GetSchedule();
994 Объявляет — VdfSchedule::TaskIdRange tasks = schedule.GetComputeTaskIds(node);
1006 Если (tasks.size() > 1)
1007   Объявляет — const VdfScheduleTaskIndex keepTaskIndex = schedule.GetKeepTaskIndex(node);
1009   Если (!VdfScheduleTaskIsInvalid(keepTaskIndex))
1010     Если (_keepTasks.Claim(keepTaskIndex, successor) == VdfParallelTaskSync::State::Claimed)
1012       Объявляет — _KeepTask *task = successor->AllocateChild<_KeepTask>( this, state, node, keepTaskIndex);
1015       Вызывает _SpawnOrBypass(task, bypass)
1017     Завершает вызов без значения
1022 Перебор — for (const VdfScheduleTaskId computeTaskIndex : tasks)
1023   Если (_computeTasks.Claim(computeTaskIndex, successor) == VdfParallelTaskSync::State::Claimed)
1025     Объявляет — _ComputeTask *task = successor->AllocateChild<_ComputeTask>( this, state, node, computeTaskIndex);
1028     Вызывает _SpawnOrBypass(task, bypass)
```

<a id="sym-767287"></a>

## VdfParallelExecutorEngineBase::_SpawnOrBypass

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorEngineBase.h, строка 1035 · function

```
void VdfParallelExecutorEngineBase::_SpawnOrBypass(WorkTaskGraph::BaseTask * task,WorkTaskGraph::BaseTask ** bypass)
```

AST · строки 1035–1048

```
1043 Если (!bypass || *bypass)
1044   Вызывает _taskGraph.RunTask(task)
1045 Иначе
1046   Записывает в *bypass значение task
```

<a id="sym-767288"></a>

## VdfParallelExecutorEngineBase::_ProcessLeafTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorEngineBase.h, строка 1053 · function

```
bool VdfParallelExecutorEngineBase::_ProcessLeafTask(WorkTaskGraph::BaseTask * task,const VdfEvaluationState & state,const VdfMaskedOutput & maskedOutput,const size_t requestedIndex,Callback & callback,_EvaluationStage * evaluationStage,WorkTaskGraph::BaseTask ** bypass)
```

AST · строки 1053–1089

```
1063 Операция — enum { EvaluationStageSpawn, EvaluationStageCallback }
1069 Выбор ветви — switch (*evaluationStage)
1074   Ветка EvaluationStageSpawn
1075     Объявляет — const VdfNode &node = maskedOutput.GetOutput()->GetNode();
1076     Вызывает _SpawnRequestedTasks(state, node, task, bypass)
1077     Записывает в *evaluationStage значение EvaluationStageCallback
1078     Возвращает true
1083   Ветка EvaluationStageCallback
1084     Вызывает callback(maskedOutput, requestedIndex)
1088 Возвращает false
```

<a id="sym-767289"></a>

## VdfParallelExecutorEngineBase::_ProcessComputeTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorEngineBase.h, строка 1093 · function

```
bool VdfParallelExecutorEngineBase::_ProcessComputeTask(WorkTaskGraph::BaseTask * task,const VdfEvaluationState & state,const VdfNode & node,const VdfScheduleComputeTask & scheduleTask,_EvaluationStage * evaluationStage,WorkTaskGraph::BaseTask ** bypass)
```

AST · строки 1093–1174

```
1102 Операция — enum { EvaluationStageInputs, EvaluationStagePrepNode, EvaluationStageEvaluateNode }
1109 Выбор ветви — switch (*evaluationStage)
1112   Ветка EvaluationStageInputs
1116     Если (_DetectInterruption(state, node))
1117       Возвращает false
1121     Объявляет — VdfExecutionStats::ScopedEvent scopedEvent( _executor.GetExecutionStats(), node, VdfExecutionStats::NodeRequiredInputsEvent);
1126     Объявляет — const bool invokedRequireds = _InvokeRequiredInputs(scheduleTask, state, task, bypass);
1128     Объявляет — const bool invokedInputsTask = _InvokeInputsTask(scheduleTask, state, node, task, bypass);
1133     Если (invokedRequireds || invokedInputsTask)
1134       Записывает в *evaluationStage значение EvaluationStagePrepNode
1135       Возвращает true
1140   Ветка EvaluationStagePrepNode
1145     Если (_DetectInterruption(state, node))
1146       Возвращает false
1151     Если (_InvokePrepTask(scheduleTask, state, node, task))
1152       Записывает в *evaluationStage значение EvaluationStageEvaluateNode
1153       Возвращает true
1158   Ветка EvaluationStageEvaluateNode
1163     Если (_HasDetectedInterruption())
1164       Возвращает false
1168     Вызывает _EvaluateNode(scheduleTask, state, node, task)
1173 Возвращает false
```

<a id="sym-767290"></a>

## VdfParallelExecutorEngineBase::_ProcessInputsTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorEngineBase.h, строка 1178 · function

```
bool VdfParallelExecutorEngineBase::_ProcessInputsTask(WorkTaskGraph::BaseTask * task,const VdfEvaluationState & state,const VdfNode & node,const VdfScheduleInputsTask & scheduleTask,_EvaluationStage * evaluationStage,WorkTaskGraph::BaseTask ** bypass)
```

AST · строки 1178–1237

```
1187 Операция — enum { EvaluationStagePrereqs, EvaluationStageOptionals, EvaluationStageDone }
1194 Объявляет — VdfExecutionStats::ScopedEvent scopedEvent( _executor.GetExecutionStats(), node, VdfExecutionStats::NodeInputsTaskEvent);
1199 Выбор ветви — switch (*evaluationStage)
1202   Ветка EvaluationStagePrereqs
1206     Если (_InvokePrereqInputs( scheduleTask, state, task, bypass))
1208       Записывает в *evaluationStage значение EvaluationStageOptionals
1209       Возвращает true
1214   Ветка EvaluationStageOptionals
1220     Если (_HasDetectedInterruption())
1221       Возвращает false
1227     Если (_InvokeOptionalInputs( scheduleTask, state, node, task, bypass))
1229       Записывает в *evaluationStage значение EvaluationStageDone
1230       Возвращает true
1236 Возвращает false
```

<a id="sym-767291"></a>

## VdfParallelExecutorEngineBase::_ProcessKeepTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorEngineBase.h, строка 1241 · function

```
bool VdfParallelExecutorEngineBase::_ProcessKeepTask(WorkTaskGraph::BaseTask * task,const VdfEvaluationState & state,const VdfNode & node,_EvaluationStage * evaluationStage,WorkTaskGraph::BaseTask ** bypass)
```

AST · строки 1241–1303

```
1249 Операция — enum { EvaluationStageKeep, EvaluationStagePublish }
1256 Объявляет — const VdfSchedule &schedule = state.GetSchedule();
1259 Выбор ветви — switch (*evaluationStage)
1262   Ветка EvaluationStageKeep
1263     Объявляет — VdfSchedule::TaskIdRange tasks = schedule.GetComputeTaskIds(node);
1264     Вызывает TF_DEV_AXIOM(!tasks.empty())
1269     Объявляет — bool invoked = false;
1270     Перебор — for (const VdfScheduleTaskId taskId : tasks)
1271       Объявляет — const VdfScheduleComputeTask &computeTask = schedule.GetComputeTask(taskId);
1276       Если (computeTask.flags.hasKeep)
1277         Обновляет invoked операцией |= с _InvokeComputeTask( taskId, state, node, task, bypass)
1284     Если (invoked)
1285       Записывает в *evaluationStage значение EvaluationStagePublish
1286       Возвращает true
1291   Ветка EvaluationStagePublish
1293     Если (_HasDetectedInterruption())
1294       Возвращает false
1298     Вызывает _PublishScratchBuffers(schedule, node)
1302 Возвращает false
```

<a id="sym-767292"></a>

## VdfParallelExecutorEngineBase::_InvokeKeepTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorEngineBase.h, строка 1307 · function

```
bool VdfParallelExecutorEngineBase::_InvokeKeepTask(const VdfScheduleTaskIndex idx,const VdfNode & node,const VdfEvaluationState & state,WorkTaskGraph::BaseTask * successor,WorkTaskGraph::BaseTask ** bypass)
```

AST · строки 1307–1328

```
1315 Объявляет — VdfParallelTaskSync::State claimState = _keepTasks.Claim(idx, successor);
1319 Если (claimState == VdfParallelTaskSync::State::Claimed)
1320   Объявляет — _KeepTask *task = successor->AllocateChild<_KeepTask>( this, state, node, idx);
1322   Вызывает _SpawnOrBypass(task, bypass)
1327 Возвращает claimState != VdfParallelTaskSync::State::Done
```

<a id="sym-767293"></a>

## VdfParallelExecutorEngineBase::_InvokeTouchTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorEngineBase.h, строка 1332 · function

```
void VdfParallelExecutorEngineBase::_InvokeTouchTask(const VdfOutput & dest,const VdfOutput & source)
```

AST · строки 1332–1343

```
1340 Объявляет — _TouchTask *task = _taskGraph.AllocateTask<_TouchTask>( this, dest, source);
1342 Вызывает _taskGraph.RunTask(task)
```

<a id="sym-767294"></a>

## VdfParallelExecutorEngineBase::_InvokeComputeTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorEngineBase.h, строка 1347 · function

```
bool VdfParallelExecutorEngineBase::_InvokeComputeTask(const VdfScheduleTaskId taskIndex,const VdfEvaluationState & state,const VdfNode & node,WorkTaskGraph::BaseTask * successor,WorkTaskGraph::BaseTask ** bypass)
```

AST · строки 1347–1370

```
1355 Объявляет — VdfParallelTaskSync::State claimState = VdfParallelTaskSync::State::Claimed;
1356 Записывает в claimState значение _computeTasks.Claim(taskIndex, successor)
1360 Если (claimState == VdfParallelTaskSync::State::Claimed)
1361   Объявляет — _ComputeTask *task = successor->AllocateChild<_ComputeTask>( this, state, node, taskIndex);
1364   Вызывает _SpawnOrBypass(task, bypass)
1369 Возвращает claimState != VdfParallelTaskSync::State::Done
```

<a id="sym-767295"></a>

## VdfParallelExecutorEngineBase::_InvokeComputeTasks

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorEngineBase.h, строка 1375 · function

```
bool VdfParallelExecutorEngineBase::_InvokeComputeTasks(const Iterable & tasks,const VdfEvaluationState & state,const VdfNode & node,WorkTaskGraph::BaseTask * successor,WorkTaskGraph::BaseTask ** bypass)
```

AST · строки 1375–1390

```
1383 Объявляет — bool invoked = false;
1384 Перебор — for (const VdfScheduleTaskId taskId : tasks)
1385   Обновляет invoked операцией |= с _InvokeComputeTask(taskId, state, node, successor, bypass)
1389 Возвращает invoked
```

<a id="sym-767296"></a>

## VdfParallelExecutorEngineBase::_IsInputDependencyCached

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorEngineBase.h, строка 1394 · function

```
bool VdfParallelExecutorEngineBase::_IsInputDependencyCached(VdfScheduleInputDependencyUniqueIndex uniqueIndex,const VdfOutput & output,const VdfMask & mask)
```

AST · строки 1394–1426

```
1399 Операция — enum { StateUndecided, StateCached, StateUncached }
1406 Объявляет — std::atomic<uint8_t> *state = &_dependencyState[uniqueIndex];
1407 Объявляет — uint8_t currentState = state->load(std::memory_order_relaxed);
1411 Если (currentState == StateUndecided)
1413   Объявляет — const bool isCached = _executor.GetOutputValue(output, mask);
1414   Объявляет — const uint8_t newState = isCached ? StateCached : StateUncached;
1419   Если (state->compare_exchange_strong(currentState, newState))
1420     Возвращает isCached
1425 Возвращает currentState == StateCached
```

<a id="sym-767297"></a>

## VdfParallelExecutorEngineBase::_InvokeComputeOrKeepTasks

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorEngineBase.h, строка 1430 · function

```
bool VdfParallelExecutorEngineBase::_InvokeComputeOrKeepTasks(const VdfScheduleInputDependency & input,const VdfEvaluationState & state,WorkTaskGraph::BaseTask * successor,WorkTaskGraph::BaseTask ** bypass)
```

AST · строки 1430–1471

```
1446 Если (_IsInputDependencyCached(input.uniqueIndex, input.output, input.mask))
1447   Возвращает false
1451 Объявляет — const VdfSchedule &schedule = state.GetSchedule();
1454 Объявляет — VdfSchedule::TaskIdRange tasks = schedule.GetComputeTaskIds(input);
1457 Объявляет — const VdfNode &node = input.output.GetNode();
1460 Объявляет — bool invoked = _InvokeComputeTasks(tasks, state, node, successor, bypass);
1464 Объявляет — const VdfScheduleTaskIndex keepTask = input.computeOrKeepTaskId;
1465 Если (input.computeTaskNum == 0 && !VdfScheduleTaskIsInvalid(keepTask))
1466   Обновляет invoked операцией |= с _InvokeKeepTask(keepTask, node, state, successor, bypass)
1470 Возвращает invoked
```

<a id="sym-767298"></a>

## VdfParallelExecutorEngineBase::_InvokeComputeOrKeepTasks

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorEngineBase.h, строка 1475 · function

```
bool VdfParallelExecutorEngineBase::_InvokeComputeOrKeepTasks(const VdfOutput & output,const VdfEvaluationState & state,WorkTaskGraph::BaseTask * successor,WorkTaskGraph::BaseTask ** bypass)
```

AST · строки 1475–1515

```
1482 Объявляет — const VdfSchedule &schedule = state.GetSchedule();
1485 Объявляет — VdfSchedule::OutputId oid = schedule.GetOutputId(output);
1486 Если (!oid.IsValid())
1487   Возвращает false
1492 Объявляет — const VdfMask &requestMask = schedule.GetRequestMask(oid);
1493 Если (_executor.GetOutputValue(output, requestMask))
1494   Возвращает false
1498 Объявляет — const VdfNode &node = output.GetNode();
1501 Объявляет — VdfSchedule::TaskIdRange tasks = schedule.GetComputeTaskIds(node);
1504 Объявляет — bool invoked = _InvokeComputeTasks(tasks, state, node, successor, bypass);
1508 Объявляет — const VdfScheduleTaskIndex keepTask = schedule.GetKeepTaskIndex(node);
1509 Если (!VdfScheduleTaskIsInvalid(keepTask))
1510   Обновляет invoked операцией |= с _InvokeKeepTask(keepTask, node, state, successor, bypass)
1514 Возвращает invoked
```

<a id="sym-767299"></a>

## VdfParallelExecutorEngineBase::_InvokePrereqInputs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorEngineBase.h, строка 1519 · function

```
bool VdfParallelExecutorEngineBase::_InvokePrereqInputs(const VdfScheduleInputsTask & scheduleTask,const VdfEvaluationState & state,WorkTaskGraph::BaseTask * successor,WorkTaskGraph::BaseTask ** bypass)
```

AST · строки 1519–1545

```
1525 Вызывает PEE_TRACE_SCOPE("VdfParallelExecutorEngineBase::_InvokePrereqInputs")
1528 Если (!scheduleTask.prereqsNum)
1529   Возвращает false
1533 Объявляет — VdfSchedule::InputDependencyRange prereqs = state.GetSchedule().GetPrereqInputDependencies(scheduleTask);
1538 Объявляет — bool invoked = false;
1539 Перебор — for (const VdfScheduleInputDependency &i : prereqs)
1540   Обновляет invoked операцией |= с _InvokeComputeOrKeepTasks(i, state, successor, bypass)
1544 Возвращает invoked
```

<a id="sym-767300"></a>

## VdfParallelExecutorEngineBase::_InvokeOptionalInputs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorEngineBase.h, строка 1549 · function

```
bool VdfParallelExecutorEngineBase::_InvokeOptionalInputs(const VdfScheduleInputsTask & scheduleTask,const VdfEvaluationState & state,const VdfNode & node,WorkTaskGraph::BaseTask * successor,WorkTaskGraph::BaseTask ** bypass)
```

AST · строки 1549–1611

```
1556 Вызывает PEE_TRACE_SCOPE("VdfParallelExecutorEngineBase::_InvokeOptionalInputs")
1559 Если (!scheduleTask.optionalsNum)
1560   Возвращает false
1564 Объявляет — const VdfSchedule &schedule = state.GetSchedule();
1567 Объявляет — VdfSchedule::InputDependencyRange inputs = schedule.GetOptionalInputDependencies(scheduleTask);
1571 Объявляет — VdfRequiredInputsPredicate inputsPredicate = node.GetRequiredInputsPredicate(VdfContext(state, node));
1575 Если (!inputsPredicate.HasRequiredReads())
1576   Возвращает false
1580 Объявляет — bool invoked = false;
1585 Если (inputsPredicate.RequiresAllReads())
1586   Перебор — for (const VdfScheduleInputDependency &i : inputs)
1587     Обновляет invoked операцией |= с _InvokeComputeOrKeepTasks(i, state, successor, bypass)
1593 Иначе
1594   Вызывает PEE_TRACE_SCOPE("Task Inversion")
1601   Перебор — for (const VdfScheduleInput &scheduleInput : schedule.GetInputs(node))
1602     Если (inputsPredicate.IsRequiredRead(*scheduleInput.input))
1603       Обновляет invoked операцией |= с _InvokeComputeOrKeepTasks( *scheduleInput.source, state, successor, bypass)
1610 Возвращает invoked
```

<a id="sym-767301"></a>

## VdfParallelExecutorEngineBase::_InvokeRequiredInputs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorEngineBase.h, строка 1615 · function

```
bool VdfParallelExecutorEngineBase::_InvokeRequiredInputs(const VdfScheduleComputeTask & scheduleTask,const VdfEvaluationState & state,WorkTaskGraph::BaseTask * successor,WorkTaskGraph::BaseTask ** bypass)
```

AST · строки 1615–1638

```
1621 Вызывает PEE_TRACE_SCOPE("VdfParallelExecutorEngineBase::_InvokeRequiredInputs")
1624 Объявляет — const VdfSchedule &schedule = state.GetSchedule();
1627 Объявляет — VdfSchedule::InputDependencyRange requireds = schedule.GetRequiredInputDependencies(scheduleTask);
1631 Объявляет — bool invoked = false;
1632 Перебор — for (const VdfScheduleInputDependency &i : requireds)
1633   Обновляет invoked операцией |= с _InvokeComputeOrKeepTasks(i, state, successor, bypass)
1637 Возвращает invoked
```

<a id="sym-767302"></a>

## VdfParallelExecutorEngineBase::_InvokeInputsTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorEngineBase.h, строка 1642 · function

```
bool VdfParallelExecutorEngineBase::_InvokeInputsTask(const VdfScheduleComputeTask & scheduleTask,const VdfEvaluationState & state,const VdfNode & node,WorkTaskGraph::BaseTask * successor,WorkTaskGraph::BaseTask ** bypass)
```

AST · строки 1642–1674

```
1649 Вызывает PEE_TRACE_SCOPE("VdfParallelExecutorEngineBase::_InvokeInputsTask")
1653 Объявляет — const VdfScheduleTaskIndex inputsTaskIndex = scheduleTask.inputsTaskIndex;
1654 Если (VdfScheduleTaskIsInvalid(inputsTaskIndex))
1655   Возвращает false
1659 Объявляет — VdfParallelTaskSync::State claimState = _inputsTasks.Claim(inputsTaskIndex, successor);
1664 Если (claimState == VdfParallelTaskSync::State::Claimed)
1665   Объявляет — _InputsTask *task = successor->AllocateChild<_InputsTask>( this, state, node, inputsTaskIndex);
1668   Вызывает _SpawnOrBypass(task, bypass)
1673 Возвращает claimState != VdfParallelTaskSync::State::Done
```

<a id="sym-767303"></a>

## VdfParallelExecutorEngineBase::_InvokePrepTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorEngineBase.h, строка 1678 · function

```
bool VdfParallelExecutorEngineBase::_InvokePrepTask(const VdfScheduleComputeTask & scheduleTask,const VdfEvaluationState & state,const VdfNode & node,WorkTaskGraph::BaseTask * successor)
```

AST · строки 1678–1719

```
1684 Вызывает PEE_TRACE_SCOPE("VdfParallelExecutorEngineBase::_InvokePrepTask")
1693 Объявляет — const VdfScheduleTaskIndex prepTaskIndex = scheduleTask.prepTaskIndex;
1694 Если (VdfScheduleTaskIsInvalid(prepTaskIndex))
1695   Вызывает _PrepareNode(state, node)
1696   Возвращает false
1699 Вызывает PEE_TRACE_SCOPE("VdfParallelExecutorEngineBase::_InvokePrepTask (task)")
1702 Объявляет — VdfParallelTaskSync::State claimState = _prepTasks.Claim(prepTaskIndex, successor);
1709 Если (claimState == VdfParallelTaskSync::State::Claimed)
1710   Вызывает _PrepareNode(state, node)
1711   Вызывает _prepTasks.MarkDone(prepTaskIndex)
1712   Возвращает false
1718 Возвращает claimState == VdfParallelTaskSync::State::Wait
```

<a id="sym-767304"></a>

## VdfParallelExecutorEngineBase::_PrepareNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorEngineBase.h, строка 1723 · function

```
void VdfParallelExecutorEngineBase::_PrepareNode(const VdfEvaluationState & state,const VdfNode & node)
```

AST · строки 1723–1739

```
1727 Вызывает PEE_TRACE_SCOPE("VdfParallelExecutorEngineBase::_PrepareNode")
1730 Объявляет — VdfExecutionStats::ScopedEvent scopedEvent( _executor.GetExecutionStats(), node, VdfExecutionStats::NodePrepareEvent);
1735 Объявляет — const VdfSchedule &schedule = state.GetSchedule();
1736 Вложенное определение — VDF_FOR_EACH_SCHEDULED_OUTPUT_ID(outputId, schedule, node) {
```

<a id="sym-767305"></a>

## VdfParallelExecutorEngineBase::_PrepareOutput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorEngineBase.h, строка 1743 · function

```
void VdfParallelExecutorEngineBase::_PrepareOutput(const VdfSchedule & schedule,const VdfSchedule::OutputId outputId)
```

AST · строки 1743–1787

```
1748 Объявляет — const VdfOutput &output = *schedule.GetOutput(outputId);
1753 Вызывает _Self()._Touch(output)
1756 Объявляет — _DataHandle dataHandle = _dataManager->GetOrCreateDataHandle(output.GetId());
1760 Объявляет — const VdfMask &requestMask = schedule.GetRequestMask(outputId);
1761 Объявляет — VdfExecutorBufferData *privateBuffer = _dataManager->GetPrivateBufferData(dataHandle);
1763 Вызывает privateBuffer->ResetExecutorCache(requestMask)
1768 Если (output.GetAssociatedInput())
1769   Вызывает _PrepareReadWriteBuffer( output, outputId, requestMask, schedule, privateBuffer)
1774 Объявляет — const VdfMask &keepMask = schedule.GetKeepMask(outputId);
1775 Объявляет — VdfExecutorBufferData *scratchBuffer = _dataManager->GetScratchBufferData(dataHandle);
1777 Вызывает scratchBuffer->ResetExecutorCache(keepMask)
1784 Если (!keepMask.IsEmpty())
1785   Вызывает _CreateScratchCache(output, dataHandle, keepMask, scratchBuffer)
```

<a id="sym-767306"></a>

## VdfParallelExecutorEngineBase::_CreateScratchCache

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorEngineBase.h, строка 1791 · function

```
void VdfParallelExecutorEngineBase::_CreateScratchCache(const VdfOutput & output,const _DataHandle dataHandle,const VdfMask & mask,VdfExecutorBufferData * scratchBuffer)
```

AST · строки 1791–1817

```
1797 Объявляет — VdfExecutorBufferData *publicBuffer = _dataManager->GetPublicBufferData(dataHandle);
1799 Объявляет — const VdfMask &publicMask = publicBuffer->GetExecutorCacheMask();
1803 Если (publicMask.IsEmpty() || publicMask.IsAllZeros())
1804   Вызывает _dataManager->CreateOutputCache(output, scratchBuffer, mask.GetBits())
1810 Иначе
1811   Объявляет — VdfMask::Bits unionBits( mask.GetSize(), std::min(mask.GetFirstSet(), publicMask.GetFirstSet()), std::max(mask.GetLastSet(), publicMask.GetLastSet()));
1815   Вызывает _dataManager->CreateOutputCache(output, scratchBuffer, unionBits)
```

<a id="sym-767307"></a>

## VdfParallelExecutorEngineBase::_EvaluateNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorEngineBase.h, строка 1821 · function

```
void VdfParallelExecutorEngineBase::_EvaluateNode(const VdfScheduleComputeTask & scheduleTask,const VdfEvaluationState & state,const VdfNode & node,WorkTaskGraph::BaseTask * successor)
```

AST · строки 1821–1844

```
1827 Вызывает PEE_TRACE_SCOPE("VdfParallelExecutorEngineBase::_EvaluateNode")
1830 Объявляет — VdfExecutionStats::ScopedMallocEvent scopedEvent( _executor.GetExecutionStats(), node, VdfExecutionStats::NodeEvaluateEvent);
1835 Если (scheduleTask.flags.isAffective)
1836   Вызывает _ComputeNode(scheduleTask, state, node)
1841 Иначе
1842   Вызывает _PassThroughNode(scheduleTask, state, node)
```

<a id="sym-767308"></a>

## VdfParallelExecutorEngineBase::_ComputeNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorEngineBase.h, строка 1848 · function

```
void VdfParallelExecutorEngineBase::_ComputeNode(const VdfScheduleComputeTask & scheduleTask,const VdfEvaluationState & state,const VdfNode & node)
```

AST · строки 1848–1916

```
1853 Вызывает PEE_TRACE_SCOPE("VdfParallelExecutorEngineBase::_ComputeNode")
1856 Если (VdfExecutionStats *stats = _executor.GetExecutionStats())
1857   Вызывает stats->LogTimestamp(VdfExecutionStats::NodeDidComputeEvent, node)
1863 Вызывает node.Compute(VdfContext(state, node, scheduleTask.invocationIndex))
1869 Если (_DetectInterruption(state, node))
1870   Завершает вызов без значения
1876 Объявляет — const VdfSchedule &schedule = state.GetSchedule();
1877 Вложенное определение — VDF_FOR_EACH_SCHEDULED_OUTPUT_ID(outputId, schedule, node) {
```

<a id="sym-767309"></a>

## VdfParallelExecutorEngineBase::_PassThroughNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorEngineBase.h, строка 1920 · function

```
void VdfParallelExecutorEngineBase::_PassThroughNode(const VdfScheduleComputeTask & scheduleTask,const VdfEvaluationState & state,const VdfNode & node)
```

AST · строки 1920–1949

```
1925 Вызывает PEE_TRACE_SCOPE("VdfParallelExecutorEngineBase::_PassThroughNode")
1929 Объявляет — const VdfSchedule &schedule = state.GetSchedule();
1930 Вложенное определение — VDF_FOR_EACH_SCHEDULED_OUTPUT_ID(outputId, schedule, node) {
```

<a id="sym-767310"></a>

## VdfParallelExecutorEngineBase::_ProcessOutput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorEngineBase.h, строка 1953 · function

```
void VdfParallelExecutorEngineBase::_ProcessOutput(const VdfScheduleComputeTask & scheduleTask,const VdfEvaluationState & state,const VdfOutput & output,const VdfSchedule::OutputId outputId,const _DataHandle dataHandle,const bool hasAssociatedInput,VdfExecutorBufferData * privateBuffer)
```

AST · строки 1953–2048

```
1964 Объявляет — const VdfScheduleTaskIndex invocationIndex = scheduleTask.invocationIndex;
1965 Объявляет — const bool hasMultipleInvocations = !VdfScheduleTaskIsInvalid(invocationIndex);
1969 Объявляет — const VdfSchedule &schedule = state.GetSchedule();
1970 Объявляет — const VdfOutput *passToOutput = schedule.GetPassToOutput(outputId);
1974 Вызывает _Self()._FinalizeOutput( state, output, outputId, dataHandle, invocationIndex, passToOutput)
1980 Если (!passToOutput)
1984   Вызывает TF_DEV_AXIOM(!hasMultipleInvocations)
1991   Объявляет — const VdfMask &privateMask = privateBuffer->GetExecutorCacheMask();
1992   Объявляет — VdfVector *scratchBuffer = _AbsorbPublicBuffer(output, dataHandle, privateMask);
1998   Если (scratchBuffer)
1999     Вызывает scratchBuffer->Merge( *privateBuffer->GetExecutorCache(), privateMask)
2001     Вызывает _dataManager->PublishScratchBufferData(dataHandle)
2006   Иначе
2007     Вызывает _dataManager->PublishPrivateBufferData(dataHandle)
2012 Иначе
2014   Объявляет — VdfExecutorBufferData *scratchBuffer = _dataManager->GetScratchBufferData(dataHandle);
2019   Если (VdfVector *scratchValue = scratchBuffer->GetExecutorCache())
2022     Объявляет — const VdfMask &keepMask = hasMultipleInvocations ? schedule.GetKeepMask(invocationIndex) : schedule.GetKeepMask(outputId);
2032     Вызывает PEE_TRACE_SCOPE( "VdfParallelExecutorEngineBase::_FinalizeOutput (keep)")
2034     Вызывает scratchValue->Merge( *privateBuffer->GetExecutorCache(), keepMask)
2041     Если (!hasMultipleInvocations)
2042       Вызывает _AbsorbPublicBuffer( output, dataHandle, scratchBuffer->GetExecutorCacheMask())
2044       Вызывает _dataManager->PublishScratchBufferData(dataHandle)
```

<a id="sym-767311"></a>

## VdfParallelExecutorEngineBase::_PrepareReadWriteBuffer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorEngineBase.h, строка 2052 · function

```
void VdfParallelExecutorEngineBase::_PrepareReadWriteBuffer(const VdfOutput & output,const VdfSchedule::OutputId outputId,const VdfMask & mask,const VdfSchedule & schedule,VdfExecutorBufferData * privateBuffer)
```

AST · строки 2052–2084

```
2062 Если (const VdfOutput *source = schedule.GetFromBufferOutput(outputId))
2063   Вызывает _PassOrCopyBuffer(output, *source, mask, schedule, privateBuffer)
2064   Вызывает _InvokeTouchTask(output, *source)
2065   Завершает вызов без значения
2071 Объявляет — const VdfInput *input = output.GetAssociatedInput();
2072 Объявляет — const size_t numInputNodes = input->GetNumConnections();
2075 Если (numInputNodes == 1 && !(*input)[0].GetMask().IsAllZeros())
2076   Объявляет — const VdfOutput &source = (*input)[0].GetSourceOutput();
2077   Вызывает _PassOrCopyBuffer(output, source, mask, schedule, privateBuffer)
2078   Завершает вызов без значения
2083 Вызывает _dataManager->CreateOutputCache(output, privateBuffer)
```

<a id="sym-767312"></a>

## VdfParallelExecutorEngineBase::_PassOrCopyBuffer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorEngineBase.h, строка 2088 · function

```
void VdfParallelExecutorEngineBase::_PassOrCopyBuffer(const VdfOutput & output,const VdfOutput & source,const VdfMask & inputMask,const VdfSchedule & schedule,VdfExecutorBufferData * privateBuffer)
```

AST · строки 2088–2129

```
2096 Объявляет — bool passBuffer = false;
2099 Объявляет — _DataHandle sourceHandle = _dataManager->GetDataHandle(source.GetId());
2100 Если (_dataManager->IsValidDataHandle(sourceHandle))
2103   Объявляет — const VdfSchedule::OutputId sourceOid = schedule.GetOutputId(source);
2104   Если (schedule.GetPassToOutput(sourceOid) == &output)
2110     Объявляет — const VdfScheduleInputDependencyUniqueIndex uniqueIndex = schedule.GetUniqueIndex(sourceOid);
2112     Вызывает TF_DEV_AXIOM(uniqueIndex != VdfScheduleTaskInvalid)
2113     Записывает в passBuffer значение !_IsInputDependencyCached( uniqueIndex, source, inputMask)
2119 Если (passBuffer)
2120   Объявляет — VdfExecutorBufferData *sourcePrivateBuffer = _dataManager->GetPrivateBufferData(sourceHandle);
2122   Вызывает _PassBuffer(sourcePrivateBuffer, privateBuffer)
2126 Иначе
2127   Вызывает _CopyBuffer(output, source, inputMask, privateBuffer)
```

<a id="sym-767313"></a>

## VdfParallelExecutorEngineBase::_PassBuffer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorEngineBase.h, строка 2133 · function

```
void VdfParallelExecutorEngineBase::_PassBuffer(VdfExecutorBufferData * fromBuffer,VdfExecutorBufferData * toBuffer) const
```

AST · строки 2133–2144

```
2137 Объявляет — VdfVector *sourceValue = fromBuffer->GetExecutorCache();
2138 Вызывает TF_DEV_AXIOM(sourceValue)
2142 Вызывает toBuffer->TakeOwnership(sourceValue)
2143 Вызывает fromBuffer->YieldOwnership()
```

<a id="sym-767314"></a>

## VdfParallelExecutorEngineBase::_CopyBuffer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorEngineBase.h, строка 2148 · function

```
void VdfParallelExecutorEngineBase::_CopyBuffer(const VdfOutput & output,const VdfOutput & source,const VdfMask & fromMask,VdfExecutorBufferData * toBuffer) const
```

AST · строки 2148–2170

```
2154 Вызывает PEE_TRACE_SCOPE("VdfParallelExecutorEngineBase::_CopyBuffer")
2160 Объявляет — const VdfVector *sourceVector = _executor.GetOutputValue(source, fromMask);
2161 Если (!sourceVector)
2162   Вызывает VDF_FATAL_ERROR( source.GetNode(), "No cache for output " + source.GetDebugName())
2168 Объявляет — VdfVector *destValue = _dataManager->CreateOutputCache(output, toBuffer);
2169 Вызывает destValue->Copy(*sourceVector, fromMask)
```

<a id="sym-767315"></a>

## VdfParallelExecutorEngineBase::_PublishScratchBuffers

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorEngineBase.h, строка 2174 · function

```
void VdfParallelExecutorEngineBase::_PublishScratchBuffers(const VdfSchedule & schedule,const VdfNode & node)
```

AST · строки 2174–2199

```
2179 Вложенное определение — VDF_FOR_EACH_SCHEDULED_OUTPUT_ID(outputId, schedule, node) {
```

<a id="sym-767316"></a>

## VdfParallelExecutorEngineBase::_AbsorbPublicBuffer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorEngineBase.h, строка 2203 · function

```
VdfVector * VdfParallelExecutorEngineBase::_AbsorbPublicBuffer(const VdfOutput & output,const _DataHandle dataHandle,const VdfMask & haveMask)
```

AST · строки 2203–2246

```
2209 Объявляет — const VdfExecutorBufferData *publicBuffer = _dataManager->GetPublicBufferData(dataHandle);
2211 Объявляет — const VdfVector *publicValue = publicBuffer->GetExecutorCache();
2212 Объявляет — const VdfMask &publicMask = publicBuffer->GetExecutorCacheMask();
2216 Если (!publicValue || publicMask.IsEmpty() || publicMask == haveMask)
2217   Возвращает nullptr
2222 Объявляет — const VdfMask::Bits mergeBits = publicMask.GetBits() - haveMask.GetBits();
2223 Если (mergeBits.AreAllUnset())
2224   Возвращает nullptr
2228 Объявляет — VdfExecutorBufferData *scratchBuffer = _dataManager->GetScratchBufferData(dataHandle);
2233 Объявляет — VdfVector *scratchValue = scratchBuffer->GetExecutorCache();
2234 Объявляет — const VdfMask extendedMask = publicMask | haveMask;
2235 Если (!scratchValue)
2236   Записывает в scratchValue значение _dataManager->CreateOutputCache( output, scratchBuffer, extendedMask.GetBits())
2243 Вызывает scratchValue->Merge(*publicValue, mergeBits)
2244 Вызывает scratchBuffer->SetExecutorCacheMask(extendedMask)
2245 Возвращает scratchValue
```

<a id="sym-767317"></a>

## VdfParallelExecutorEngineBase::_DetectInterruption

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorEngineBase.h, строка 2250 · function

```
bool VdfParallelExecutorEngineBase::_DetectInterruption(const VdfEvaluationState & state,const VdfNode & node)
```

AST · строки 2250–2271

```
2257 Объявляет — const bool hasCycle = _Self()._DetectCycle(state, node);
2264 Если (hasCycle || _executor.HasBeenInterrupted())
2265   Вызывает _isInterrupted.store(true, std::memory_order_relaxed)
2266   Возвращает true
2270 Возвращает _HasDetectedInterruption()
```

<a id="sym-767318"></a>

## VdfParallelExecutorEngineBase::_HasDetectedInterruption

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorEngineBase.h, строка 2276 · function

```
bool VdfParallelExecutorEngineBase::_HasDetectedInterruption() const
```

Возвращает результат _isInterrupted.load с аргументами std::memory_order_relaxed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2276–2279

```
2278 Возвращает _isInterrupted.load(std::memory_order_relaxed)
```

<a id="sym-767319"></a>

## VdfParallelExecutorEngineBase::_TransportErrors

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorEngineBase.h, строка 2283 · function

```
void VdfParallelExecutorEngineBase::_TransportErrors(const TfErrorMark & errorMark)
```

AST · строки 2283–2288

```
2286 Объявляет — TfErrorTransport transport = errorMark.Transport();
2287 Вызывает _errors.grow_by(1)->swap(transport)
```

<a id="sym-767320"></a>

## VdfParallelExecutorEngineBase::_PostTransportedErrors

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelExecutorEngineBase.h, строка 2292 · function

```
void VdfParallelExecutorEngineBase::_PostTransportedErrors()
```

AST · строки 2292–2305

```
2294 Если (_errors.empty())
2295   Завершает вызов без значения
2299 Перебор — for (TfErrorTransport &errorTransport : _errors)
2300   Вызывает errorTransport.Post()
2304 Вызывает _errors.clear()
```

<a id="sym-767321"></a>

## VdfParallelSpeculationExecutorEngine::VdfParallelSpeculationExecutorEngine

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelSpeculationExecutorEngine.h, строка 50 · prototype

```
VdfParallelSpeculationExecutorEngine::VdfParallelSpeculationExecutorEngine(const VdfSpeculationExecutorBase & speculationExecutor,DataManagerType * dataManager)
```

[Разбор связанной реализации](symbols-0768.md#sym-767326)

Комментарий исходника

```
Constructor.
```

<a id="sym-767322"></a>

## VdfParallelSpeculationExecutorEngine::_DetectCycle

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelSpeculationExecutorEngine.h, строка 64 · prototype

```
bool VdfParallelSpeculationExecutorEngine::_DetectCycle(const VdfEvaluationState & state,const VdfNode & node)
```

[Разбор связанной реализации](symbols-0768.md#sym-767327)

Комментарий исходника

```
Detect a cycle by looking at the current node and determining whether it
is the same node that started the speculation.
```

<a id="sym-767323"></a>

## VdfParallelSpeculationExecutorEngine::_Touch

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelSpeculationExecutorEngine.h, строка 71 · prototype

```
void VdfParallelSpeculationExecutorEngine::_Touch(const VdfOutput & output)
```

[Разбор связанной реализации](symbols-0768.md#sym-767328)

Комментарий исходника

```
This executor engine does not need to do any touching on itself. It does,
however, touch output buffers on the parent executor.
```

<a id="sym-767324"></a>

## VdfParallelSpeculationExecutorEngine::_FinalizeOutput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelSpeculationExecutorEngine.h, строка 75 · prototype

```
void VdfParallelSpeculationExecutorEngine::_FinalizeOutput(const VdfEvaluationState & state,const VdfOutput & output,const VdfSchedule::OutputId outputId,const typename Base::_DataHandle dataHandle,const VdfScheduleTaskIndex invocationIndex,const VdfOutput * passToOutput)
```

[Разбор связанной реализации](symbols-0768.md#sym-767329)

Комментарий исходника

```
Finalize the output before publishing any buffers.
```

<a id="sym-767325"></a>

## VdfParallelSpeculationExecutorEngine::_FinalizeEvaluation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelSpeculationExecutorEngine.h, строка 85 · function

```
void VdfParallelSpeculationExecutorEngine::_FinalizeEvaluation()
```

AST · строки 85–85

```
85 Пустое тело функции.
```

<a id="sym-767326"></a>

## VdfParallelSpeculationExecutorEngine::VdfParallelSpeculationExecutorEngine

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelSpeculationExecutorEngine.h, строка 96 · function

```
VdfParallelSpeculationExecutorEngine::VdfParallelSpeculationExecutorEngine(const VdfSpeculationExecutorBase & speculationExecutor,DataManagerType * dataManager)
```

AST · строки 96–104

```
98 Инициализирует — : Base(speculationExecutor, dataManager), _writeBackExecutor(const_cast<VdfExecutorInterface *>( speculationExecutor.GetNonSpeculationParentExecutor()))
102 Пустое тело функции.
```

<a id="sym-767327"></a>

## VdfParallelSpeculationExecutorEngine::_DetectCycle

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelSpeculationExecutorEngine.h, строка 108 · function

```
bool VdfParallelSpeculationExecutorEngine::_DetectCycle(const VdfEvaluationState & state,const VdfNode & node)
```

AST · строки 108–120

```
114 Объявляет — const VdfSpeculationExecutorBase &speculationExecutor = static_cast<const VdfSpeculationExecutorBase &>(state.GetExecutor());
119 Возвращает speculationExecutor.IsSpeculatingNode(&node)
```

<a id="sym-767328"></a>

## VdfParallelSpeculationExecutorEngine::_Touch

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelSpeculationExecutorEngine.h, строка 124 · function

```
void VdfParallelSpeculationExecutorEngine::_Touch(const VdfOutput & output)
```

Передаёт управление Base::_executor._TouchOutput с аргументами output. Сам вызов записан как отдельная инструкция.

AST · строки 124–130

```
129 Вызывает Base::_executor._TouchOutput(output)
```

<a id="sym-767329"></a>

## VdfParallelSpeculationExecutorEngine::_FinalizeOutput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelSpeculationExecutorEngine.h, строка 134 · function

```
void VdfParallelSpeculationExecutorEngine::_FinalizeOutput(const VdfEvaluationState & state,const VdfOutput & output,const VdfSchedule::OutputId outputId,const typename Base::_DataHandle dataHandle,const VdfScheduleTaskIndex invocationIndex,const VdfOutput * passToOutput)
```

AST · строки 134–168

```
143 Если (passToOutput)
144   Завершает вызов без значения
149 Объявляет — VdfExecutorBufferData *privateBuffer = Base::_dataManager->GetPrivateBufferData(dataHandle);
151 Если (!privateBuffer->HasOwnership())
152   Завершает вызов без значения
156 Объявляет — const VdfMask &mask = privateBuffer->GetExecutorCacheMask();
157 Если (_writeBackExecutor->GetOutputValue(output, mask))
158   Завершает вызов без значения
164 Объявляет — VdfVector *value = privateBuffer->GetExecutorCache();
165 Если (_writeBackExecutor->TakeOutputValue(output, value, mask))
166   Вызывает privateBuffer->YieldOwnership()
```

<a id="sym-767330"></a>

## VdfParallelTaskSync::VdfParallelTaskSync

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelTaskSync.h, строка 39 · prototype

```
VdfParallelTaskSync::VdfParallelTaskSync(const VdfParallelTaskSync &)
```

Явное объявление · строки 39–39

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-767331"></a>

## VdfParallelTaskSync::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelTaskSync.h, строка 40 · prototype

```
VdfParallelTaskSync & VdfParallelTaskSync::operator =(const VdfParallelTaskSync &)
```

Явное объявление · строки 40–40

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-767332"></a>

## VdfParallelTaskSync::VdfParallelTaskSync

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelTaskSync.h, строка 44 · function

```
VdfParallelTaskSync::VdfParallelTaskSync(WorkTaskGraph * taskGraph)
```

AST · строки 44–48

```
45 Инициализирует — : _waitlists(1000) , _num(0) , _taskGraph(taskGraph)
48 Пустое тело функции.
```

<a id="sym-767333"></a>

## VdfParallelTaskSync::Reset

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelTaskSync.h, строка 57 · prototype

```
VDF_API void VdfParallelTaskSync::Reset(const size_t num)
```

Реализация для этой записи пока не установлена.

<a id="sym-767334"></a>

## VdfParallelTaskSync::Claim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelTaskSync.h, строка 78 · prototype

```
State VdfParallelTaskSync::Claim(const size_t idx,WorkTaskGraph::BaseTask * successor)
```

Комментарий исходника

```
Claims the task \p idx for processing, and returns the new task state.

This method will automatically increment the reference count of the
\p successor, if the task has already been claimed, and will cause
the reference count of \p successor to be automatically decremented as
soon as the task completes.
```

<a id="sym-767335"></a>

## VdfParallelTaskSync::MarkDone

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelTaskSync.h, строка 85 · prototype

```
void VdfParallelTaskSync::MarkDone(const size_t idx)
```

[Разбор связанной реализации](symbols-0768.md#sym-767337)

Комментарий исходника

```
Mark the task \p idx as done.

This method will notify any tasks depending on \p idx about the
completion of \p idx.
```

<a id="sym-767336"></a>

## VdfParallelTaskSync::Claim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelTaskSync.h, строка 116 · function

```
VdfParallelTaskSync::State VdfParallelTaskSync::Claim(const size_t idx,WorkTaskGraph::BaseTask * successor)
```

AST · строки 116–138

```
119 Объявляет — uint8_t state = _state[idx].load(std::memory_order_acquire);
122 Если (state == _TaskStateDone)
123   Возвращает State::Done
128 Иначе
128   Если (state == _TaskStateUnclaimed && _state[idx].compare_exchange_strong(state, _TaskStateClaimed))
130     Возвращает State::Claimed
135 Возвращает _waitlists.WaitOn(&_waiting[idx], successor) ? State::Wait : State::Done
```

<a id="sym-767337"></a>

## VdfParallelTaskSync::MarkDone

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelTaskSync.h, строка 141 · function

```
void VdfParallelTaskSync::MarkDone(const size_t idx)
```

AST · строки 141–148

```
144 Вызывает _state[idx].store(_TaskStateDone, std::memory_order_release)
147 Вызывает _waitlists.CloseAndNotify(&_waiting[idx], _taskGraph)
```

<a id="sym-767338"></a>

## VdfParallelTaskWaitlist::VdfParallelTaskWaitlist

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelTaskWaitlist.h, строка 56 · prototype

```
VdfParallelTaskWaitlist::VdfParallelTaskWaitlist(const VdfParallelTaskWaitlist &)
```

Явное объявление · строки 56–56

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-767339"></a>

## VdfParallelTaskWaitlist::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelTaskWaitlist.h, строка 57 · prototype

```
VdfParallelTaskWaitlist & VdfParallelTaskWaitlist::operator =(const VdfParallelTaskWaitlist &)
```

Явное объявление · строки 57–57

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-767340"></a>

## VdfParallelTaskWaitlist::VdfParallelTaskWaitlist

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelTaskWaitlist.h, строка 67 · prototype

```
VDF_API VdfParallelTaskWaitlist::VdfParallelTaskWaitlist(size_t numReserved=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-767341"></a>

## VdfParallelTaskWaitlist::~VdfParallelTaskWaitlist

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelTaskWaitlist.h, строка 72 · prototype

```
VDF_API VdfParallelTaskWaitlist::~VdfParallelTaskWaitlist()
```

Реализация для этой записи пока не установлена.

<a id="sym-767342"></a>

## VdfParallelTaskWaitlist::Rewind

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelTaskWaitlist.h, строка 78 · prototype

```
VDF_API void VdfParallelTaskWaitlist::Rewind()
```

Реализация для этой записи пока не установлена.

<a id="sym-767343"></a>

## VdfParallelTaskWaitlist::WaitOn

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelTaskWaitlist.h, строка 86 · prototype

```
VDF_API bool VdfParallelTaskWaitlist::WaitOn(HeadPtr * headPtr,WorkTaskGraph::BaseTask * successor)
```

Реализация для этой записи пока не установлена.

<a id="sym-767344"></a>

## VdfParallelTaskWaitlist::CloseAndNotify

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelTaskWaitlist.h, строка 93 · prototype

```
VDF_API bool VdfParallelTaskWaitlist::CloseAndNotify(HeadPtr * headPtr,WorkTaskGraph * taskGraph)
```

Реализация для этой записи пока не установлена.

<a id="sym-767345"></a>

## VdfParallelTaskWaitlist::_AllocateNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/parallelTaskWaitlist.h, строка 99 · prototype

```
VDF_API Node * VdfParallelTaskWaitlist::_AllocateNode(WorkTaskGraph::BaseTask * task,Node * next)
```

Реализация для этой записи пока не установлена.

<a id="sym-767346"></a>

## VdfPoolChainIndex::operator <

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/poolChainIndex.h, строка 26 · function

```
bool VdfPoolChainIndex::operator <(VdfPoolChainIndex rhs) const
```

Результат определяет оператор < для левого операнда _index и правого операнда rhs._index.

AST · строки 26–29

```
28 Возвращает _index < rhs._index
```

<a id="sym-767347"></a>

## VdfPoolChainIndex::operator <=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/poolChainIndex.h, строка 31 · function

```
bool VdfPoolChainIndex::operator <=(VdfPoolChainIndex rhs) const
```

AST · строки 31–34

```
33 Возвращает !(rhs < *this)
```

<a id="sym-767348"></a>

## VdfPoolChainIndex::operator >

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/poolChainIndex.h, строка 36 · function

```
bool VdfPoolChainIndex::operator >(VdfPoolChainIndex rhs) const
```

AST · строки 36–39

```
38 Возвращает rhs < *this
```

<a id="sym-767349"></a>

## VdfPoolChainIndex::operator >=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/poolChainIndex.h, строка 41 · function

```
bool VdfPoolChainIndex::operator >=(VdfPoolChainIndex rhs) const
```

AST · строки 41–44

```
43 Возвращает !(*this < rhs)
```

<a id="sym-767350"></a>

## VdfPoolChainIndex::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/poolChainIndex.h, строка 46 · function

```
bool VdfPoolChainIndex::operator ==(VdfPoolChainIndex rhs) const
```

Результат определяет оператор == для левого операнда _index и правого операнда rhs._index.

AST · строки 46–49

```
48 Возвращает _index == rhs._index
```

<a id="sym-767351"></a>

## VdfPoolChainIndex::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/poolChainIndex.h, строка 51 · function

```
bool VdfPoolChainIndex::operator !=(VdfPoolChainIndex rhs) const
```

AST · строки 51–54

```
53 Возвращает !(*this == rhs)
```

<a id="sym-767352"></a>

## VdfPoolChainIndex::VdfPoolChainIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/poolChainIndex.h, строка 58 · function

```
VdfPoolChainIndex::VdfPoolChainIndex(int poolChainIndex,uint32_t outputIndex)
```

AST · строки 58–67

```
65 Инициализирует — : _index(((static_cast<size_t>(poolChainIndex)+1) << 32ull) | outputIndex)
67 Пустое тело функции.
```

<a id="sym-767353"></a>

## Vdf_IsPoolOutput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/poolChainIndex.h, строка 78 · function

```
bool Vdf_IsPoolOutput(const VdfOutput & output)
```

AST · строки 78–81

```
80 Возвращает output.GetAssociatedInput() && output.GetNumDataEntries() > 1
```

<a id="sym-767354"></a>

## VdfPullBasedExecutorEngine::VdfPullBasedExecutorEngine

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/pullBasedExecutorEngine.h, строка 81 · function

```
VdfPullBasedExecutorEngine::VdfPullBasedExecutorEngine(const VdfExecutorInterface & executor,DataManagerType * dataManager)
```

AST · строки 81–86

```
83 Инициализирует — : _executor(executor), _dataManager(dataManager)
86 Пустое тело функции.
```

<a id="sym-767355"></a>

## VdfPullBasedExecutorEngine::RunSchedule

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/pullBasedExecutorEngine.h, строка 91 · function

```
void VdfPullBasedExecutorEngine::RunSchedule(const VdfSchedule & schedule,const VdfRequest & computeRequest,VdfExecutorErrorLogger * errorLogger)
```

AST · строки 91–98

```
95 Вызывает RunSchedule( schedule, computeRequest, errorLogger, [](const VdfMaskedOutput &, size_t){})
```

<a id="sym-767356"></a>

## VdfPullBasedExecutorEngine::RunSchedule::__anond0228b580102

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/pullBasedExecutorEngine.h, строка 97 · function

```
VdfPullBasedExecutorEngine::RunSchedule::__anond0228b580102(const VdfMaskedOutput &, size_t)
```

Лямбда AST · строки 97–97

```
97 Захват лямбды — []
97 Пустое тело функции.
```

<a id="sym-767357"></a>

## VdfPullBasedExecutorEngine::RunSchedule

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/pullBasedExecutorEngine.h, строка 106 · prototype

```
void VdfPullBasedExecutorEngine::RunSchedule(const VdfSchedule & schedule,const VdfRequest & computeRequest,VdfExecutorErrorLogger * errorLogger,F && callback)
```

[Разбор связанной реализации](symbols-0768.md#sym-767372)

Комментарий исходника

```
Executes the given \p schedule with a \p computeRequest and an optional
/p errorLogger. Invokes \p callback after evaluation of each uncached
output in the request, and immediatelly after hitting the cache for
cached outputs in the request.
```

<a id="sym-767358"></a>

## VdfPullBasedExecutorEngine::_ComputeNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/pullBasedExecutorEngine.h, строка 140 · prototype

```
void VdfPullBasedExecutorEngine::_ComputeNode(const VdfEvaluationState & state,const VdfNode & node,bool absorbLockedCache=false)
```

[Разбор связанной реализации](symbols-0768.md#sym-767380)

Комментарий исходника

```
Computes \p node.

This is the method that ends up calling Compute() on the VdfNode.
```

<a id="sym-767359"></a>

## VdfPullBasedExecutorEngine::_PassThroughNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/pullBasedExecutorEngine.h, строка 157 · prototype

```
bool VdfPullBasedExecutorEngine::_PassThroughNode(const VdfSchedule & schedule,const VdfNode & node,bool absorbLockedCache=false)
```

[Разбор связанной реализации](symbols-0768.md#sym-767381)

Комментарий исходника

```
Causes the outputs with associated inputs in \p node to have
their data passed through.

For outputs that don't have associated inputs, the default value
registered for the output's value type is used.

It is an error to call this method on a node that was computed
with _ComputeNode() -- these two calls are mutually exclusive.

Returns \c true if any output had data to be passed through, and
false otherwise.
```

<a id="sym-767360"></a>

## VdfPullBasedExecutorEngine::_CopyCache

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/pullBasedExecutorEngine.h, строка 166 · prototype

```
VdfVector * VdfPullBasedExecutorEngine::_CopyCache(const VdfOutput & toOutput,VdfExecutorBufferData * toBuffer,const VdfOutput & fromOutput,const VdfMask & fromMask) const
```

[Разбор связанной реализации](symbols-0768.md#sym-767373)

Комментарий исходника

```
Helper method to _PrepareReadWriteBuffer that copies the cache from
\p fromOutput to \p toOutput.
```

<a id="sym-767361"></a>

## VdfPullBasedExecutorEngine::_GetExecutor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/pullBasedExecutorEngine.h, строка 174 · function

```
const VdfExecutorInterface & VdfPullBasedExecutorEngine::_GetExecutor()
```

Границы Ctags · строки 174–174

```
174 Возвращает _executor
```

<a id="sym-767362"></a>

## VdfPullBasedExecutorEngine::_GetDataManager

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/pullBasedExecutorEngine.h, строка 178 · function

```
DataManagerType * VdfPullBasedExecutorEngine::_GetDataManager()
```

AST · строки 178–178

```
178 Возвращает _dataManager
```

<a id="sym-767363"></a>

## VdfPullBasedExecutorEngine::_PassOrCopySourceOutputBuffer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/pullBasedExecutorEngine.h, строка 185 · prototype

```
VdfVector * VdfPullBasedExecutorEngine::_PassOrCopySourceOutputBuffer(const _DataHandle dataHandle,const VdfOutput & output,const VdfOutput & source,const VdfMask & inputMask,const VdfSchedule & schedule)
```

[Разбор связанной реализации](symbols-0768.md#sym-767374)

Комментарий исходника

```
Fast path for when we know ahead of time the output from which
we wish to pass the buffer (or copy) and it is not necessarily
the one that is directly connected to the output's associated
input.
```

<a id="sym-767364"></a>

## VdfPullBasedExecutorEngine::_PassOrCopyBufferInternal

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/pullBasedExecutorEngine.h, строка 197 · prototype

```
VdfVector * VdfPullBasedExecutorEngine::_PassOrCopyBufferInternal(const _DataHandle dataHandle,const VdfOutput & output,const VdfOutput & source,const VdfMask & inputMask,const VdfSchedule & schedule) const
```

[Разбор связанной реализации](symbols-0768.md#sym-767375)

Комментарий исходника

```
Common method for _PrepareReadWriteBuffer and
_PassOrCopySourceOutputBuffer that attempts to pass the buffer
from \p source to \p output.
```

<a id="sym-767365"></a>

## VdfPullBasedExecutorEngine::_PrepareReadWriteBuffer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/pullBasedExecutorEngine.h, строка 209 · prototype

```
void VdfPullBasedExecutorEngine::_PrepareReadWriteBuffer(const _DataHandle dataHandle,const VdfInput & input,const VdfMask & mask,const VdfSchedule & schedule)
```

[Разбор связанной реализации](symbols-0768.md#sym-767376)

Комментарий исходника

```
Prepares a buffer for a read/write output. This method makes sure that
the output buffer has been passed down from the input. If at the input
there is no buffer available for passing, this method will create a
new one.
```

<a id="sym-767366"></a>

## VdfPullBasedExecutorEngine::_IsNotPassing

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/pullBasedExecutorEngine.h, строка 219 · function

```
bool VdfPullBasedExecutorEngine::_IsNotPassing(const VdfOutput & output,const VdfSchedule::OutputId & outputId,const VdfSchedule & schedule)
```

AST · строки 219–226

```
224 Возвращает output.GetAssociatedInput() && !schedule.GetPassToOutput(outputId)
```

<a id="sym-767367"></a>

## VdfPullBasedExecutorEngine::_OutputToExecute::_OutputToExecute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/pullBasedExecutorEngine.h, строка 235 · function

```
VdfPullBasedExecutorEngine::_OutputToExecute::_OutputToExecute(const VdfSchedule::OutputId & outputId,const VdfMask & lockedCacheMask,bool affective)
```

AST · строки 235–244

```
238 Инициализирует — : outputId(outputId), stage(ExecutionStageStart), lockedCacheMask(lockedCacheMask), affective(affective), absorbLockedCache(false)
244 Пустое тело функции.
```

<a id="sym-767368"></a>

## VdfPullBasedExecutorEngine::_PushBackOutput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/pullBasedExecutorEngine.h, строка 268 · prototype

```
bool VdfPullBasedExecutorEngine::_PushBackOutput(std::vector<_OutputToExecute> * outputs,const VdfMask & lockedCacheMask,const VdfOutput & output,const VdfSchedule & schedule)
```

[Разбор связанной реализации](symbols-0768.md#sym-767377)

Комментарий исходника

```
Helper method to _ExecuteOutput.

This method adds \p output to the \p outputs vector.
Returns \c true if it added a new output and \c false otherwise.
```

<a id="sym-767369"></a>

## VdfPullBasedExecutorEngine::_ExecuteOutput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/pullBasedExecutorEngine.h, строка 276 · prototype

```
void VdfPullBasedExecutorEngine::_ExecuteOutput(const VdfEvaluationState & state,const VdfOutput & output,TfBits * executedNodes)
```

[Разбор связанной реализации](symbols-0768.md#sym-767379)

Комментарий исходника

```
Executes the given \p output.
```

<a id="sym-767370"></a>

## VdfPullBasedExecutorEngine::_FinalizeComputedOutput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/pullBasedExecutorEngine.h, строка 285 · prototype

```
void VdfPullBasedExecutorEngine::_FinalizeComputedOutput(const _DataHandle dataHandle,const VdfMask & requestMask,const bool hasBeenInterrupted,const bool extendRequestMask)
```

[Разбор связанной реализации](symbols-0768.md#sym-767382)

Комментарий исходника

```
Finalize the output buffer after computing or passing through. This
sets the computed output mask as well as merges in any data that has
been temporarily held on to.
```

<a id="sym-767371"></a>

## VdfPullBasedExecutorEngine::_UpdateOutputForSMBL

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/pullBasedExecutorEngine.h, строка 297 · prototype

```
bool VdfPullBasedExecutorEngine::_UpdateOutputForSMBL(const VdfOutput & output,_OutputToExecute * stackEntry,const VdfSchedule & schedule)
```

[Разбор связанной реализации](symbols-0768.md#sym-767378)

Комментарий исходника

```
Update the output stack entry for SMBL. This refreshes the affectiveness
flag, the lockedCacheMask and the flag that determines whether the
locked cache needs to be absorbed into the executor cache. This method
returns true if any of the relevant flags on the stackEntry object have
been modified.
```

<a id="sym-767372"></a>

## VdfPullBasedExecutorEngine::RunSchedule

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/pullBasedExecutorEngine.h, строка 322 · function

```
void VdfPullBasedExecutorEngine::RunSchedule(const VdfSchedule & schedule,const VdfRequest & computeRequest,VdfExecutorErrorLogger * errorLogger,F && callback)
```

AST · строки 322–373

```
328 Вызывает TRACE_FUNCTION()
331 Вызывает _dataManager->Resize(*schedule.GetNetwork())
334 Объявляет — TfBits executedNodes(schedule.GetScheduleNodeVector().size());
337 Объявляет — VdfEvaluationState state(_GetExecutor(), schedule, errorLogger);
340 Объявляет — VdfRequest::IndexedView requestView(computeRequest);
341 Цикл — for (size_t i = 0; i < requestView.GetSize(); ++i)
343   Объявляет — const VdfMaskedOutput *maskedOutput = requestView.Get(i);
344   Если (!maskedOutput)
345     Переходит к следующей итерации — continue;
351   Объявляет — const VdfOutput &output = *maskedOutput->GetOutput();
352   Объявляет — const VdfMask &mask = maskedOutput->GetMask();
353   Если (_GetExecutor().GetOutputValue(output, mask))
354     Вызывает callback(*maskedOutput, i)
355     Переходит к следующей итерации — continue;
358   Вызывает VDF_PBEE_TRACE_SCOPE( "VdfPullBasedExecutorEngine<T>::RunSchedule (executing output)")
360   Вызывает _ExecuteOutput(state, output, &executedNodes)
363   Если (_GetExecutor().HasBeenInterrupted())
364     Выходит из ближайшего цикла или switch — break;
369   Иначе
370     Вызывает callback(*maskedOutput, i)
```

<a id="sym-767373"></a>

## VdfPullBasedExecutorEngine::_CopyCache

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/pullBasedExecutorEngine.h, строка 377 · function

```
VdfVector * VdfPullBasedExecutorEngine::_CopyCache(const VdfOutput & toOutput,VdfExecutorBufferData * toBuffer,const VdfOutput & fromOutput,const VdfMask & fromMask) const
```

AST · строки 377–410

```
383 Объявляет — TfAutoMallocTag2 tag("Vdf", "VdfPullBasedExecutorEngine<T>::_CopyCache");
389 Объявляет — const VdfVector *sourceVector = _executor.GetOutputValue(fromOutput, fromMask);
392 Если (!sourceVector)
394   Вызывает VDF_FATAL_ERROR(fromOutput.GetNode(), "No cache for output " + fromOutput.GetDebugName())
399 Объявляет — VdfVector *result = _dataManager->CreateOutputCache(toOutput, toBuffer);
400 Вызывает result->Copy(*sourceVector, fromMask)
402 Если (VdfExecutionStats* stats = _executor.GetExecutionStats())
403   Вызывает stats->LogData( VdfExecutionStats::ElementsCopiedEvent, toOutput.GetNode(), fromMask.GetNumSet())
409 Возвращает result
```

<a id="sym-767374"></a>

## VdfPullBasedExecutorEngine::_PassOrCopySourceOutputBuffer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/pullBasedExecutorEngine.h, строка 415 · function

```
VdfVector * VdfPullBasedExecutorEngine::_PassOrCopySourceOutputBuffer(const _DataHandle dataHandle,const VdfOutput & output,const VdfOutput & source,const VdfMask & inputMask,const VdfSchedule & schedule)
```

AST · строки 415–440

```
422 Вызывает VDF_PBEE_TRACE_FUNCTION()
432 Объявляет — const VdfOutput *betweenOutput = VdfGetAssociatedSourceOutput(output);
433 Цикл с условием — while (betweenOutput && betweenOutput != &source)
434   Вызывает _GetExecutor()._TouchOutput(*betweenOutput)
435   Записывает в betweenOutput значение VdfGetAssociatedSourceOutput(*betweenOutput)
438 Возвращает _PassOrCopyBufferInternal( dataHandle, output, source, inputMask, schedule)
```

<a id="sym-767375"></a>

## VdfPullBasedExecutorEngine::_PassOrCopyBufferInternal

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/pullBasedExecutorEngine.h, строка 444 · function

```
VdfVector * VdfPullBasedExecutorEngine::_PassOrCopyBufferInternal(const _DataHandle dataHandle,const VdfOutput & output,const VdfOutput & source,const VdfMask & inputMask,const VdfSchedule & schedule) const
```

AST · строки 444–540

```
455 Объявляет — const _DataHandle sourceHandle = _dataManager->GetDataHandle(source.GetId());
457 Объявляет — VdfSchedule::OutputId sourceId = schedule.GetOutputId(source);
459 Объявляет — VdfVector *result = NULL;
463 Если (_dataManager->IsValidDataHandle(sourceHandle) && &output == schedule.GetPassToOutput(sourceId))
467   Объявляет — VdfExecutorBufferData *sourceBuffer = _dataManager->GetBufferData(sourceHandle);
472   Если (sourceBuffer->GetExecutorCache() && sourceBuffer->GetExecutorCacheMask().IsAnySet())
483     Если (_dataManager->HasInvalidationTimestampMismatch( sourceHandle, dataHandle))
485       Вызывает TF_DEBUG(VDF_MUNG_BUFFER_LOCKING) .Msg("Mung buffer locking between outputs " "'%s' and '%s'.\n", source.GetDebugName().c_str(), output.GetDebugName().c_str())
494     Иначе
508       Если (sourceBuffer->GetExecutorCacheMask().Contains(inputMask))
509         Объявляет — const VdfMask &keepMask = schedule.GetKeepMask(sourceId);
510         Записывает в result значение _dataManager->PassBuffer( source, sourceBuffer, output, _dataManager->GetBufferData(dataHandle), keepMask)
515         Если (VdfExecutionStats* stats = _executor.GetExecutionStats())
517           Вызывает stats->LogData( VdfExecutionStats::ElementsCopiedEvent, source.GetNode(), keepMask.GetNumSet())
531 Если (!result)
532   Вызывает VDF_PBEE_TRACE_SCOPE( "VdfPullBasedExecutorEngine<T>::_PassOrCopyBufferInternal " "(copying vector)")
535   Записывает в result значение _CopyCache( output, _dataManager->GetBufferData(dataHandle), source, inputMask)
539 Возвращает result
```

<a id="sym-767376"></a>

## VdfPullBasedExecutorEngine::_PrepareReadWriteBuffer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/pullBasedExecutorEngine.h, строка 544 · function

```
void VdfPullBasedExecutorEngine::_PrepareReadWriteBuffer(const _DataHandle dataHandle,const VdfInput & input,const VdfMask & mask,const VdfSchedule & schedule)
```

AST · строки 544–567

```
551 Объявляет — const VdfOutput *output = input.GetAssociatedOutput();
552 Вызывает TF_DEV_AXIOM(output)
557 Объявляет — const size_t numInputNodes = input.GetNumConnections();
558 Если (numInputNodes == 1 && !input[0].GetMask().IsAllZeros())
559   Вызывает _PassOrCopyBufferInternal( dataHandle, *output, input[0].GetSourceOutput(), mask, schedule)
561   Завершает вызов без значения
565 Вызывает _dataManager->CreateOutputCache( *output, _dataManager->GetBufferData(dataHandle))
```

<a id="sym-767377"></a>

## VdfPullBasedExecutorEngine::_PushBackOutput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/pullBasedExecutorEngine.h, строка 571 · function

```
bool VdfPullBasedExecutorEngine::_PushBackOutput(std::vector<_OutputToExecute> * outputs,const VdfMask & lockedCacheMask,const VdfOutput & output,const VdfSchedule & schedule)
```

AST · строки 571–593

```
577 Объявляет — VdfSchedule::OutputId outputId = schedule.GetOutputId(output);
579 Если (outputId.IsValid())
581   Вызывает outputs->push_back( _OutputToExecute( outputId, lockedCacheMask, schedule.IsAffective(outputId)))
586   Возвращает true
592 Возвращает false
```

<a id="sym-767378"></a>

## VdfPullBasedExecutorEngine::_UpdateOutputForSMBL

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/pullBasedExecutorEngine.h, строка 597 · function

```
bool VdfPullBasedExecutorEngine::_UpdateOutputForSMBL(const VdfOutput & output,_OutputToExecute * stackEntry,const VdfSchedule & schedule)
```

AST · строки 597–688

```
602 Вызывает VDF_PBEE_TRACE_FUNCTION()
605 Объявляет — const _DataHandle dataHandle = _dataManager->GetDataHandle(output.GetId());
606 Если (!_dataManager->IsValidDataHandle(dataHandle))
607   Возвращает false
611 Объявляет — const VdfInvalidationTimestamp invalidationTs = _dataManager->GetInvalidationTimestamp(dataHandle);
615 Если (!invalidationTs)
616   Возвращает false
627 Если (invalidationTs != _dataManager->GetInvalidationTimestamp())
628   Если (!stackEntry->lockedCacheMask.IsEmpty())
629     Записывает в stackEntry->lockedCacheMask значение VdfMask()
630     Возвращает true
632   Возвращает false
636 Объявляет — bool updated = false;
641 Объявляет — VdfExecutorBufferData *outputBuffer = _dataManager->GetBufferData(dataHandle);
643 Объявляет — VdfSMBLData *smblData = _dataManager->GetOrCreateSMBLData(dataHandle);
644 Объявляет — const VdfSchedule::OutputId &outputId = stackEntry->outputId;
645 Объявляет — const VdfMask &keepMask = schedule.GetKeepMask(outputId);
646 Если (outputBuffer->GetExecutorCache() && !outputBuffer->GetExecutorCacheMask().IsEmpty() && !keepMask.IsEmpty())
649   Вызывает smblData->ExtendLockedCacheMask( &stackEntry->lockedCacheMask, outputBuffer->GetExecutorCacheMask())
652   Записывает в stackEntry->absorbLockedCache значение true
653   Записывает в updated значение true
657 Если (stackEntry->lockedCacheMask.IsEmpty())
658   Возвращает false
666 Если (!keepMask.IsEmpty())
667   Вызывает smblData->RemoveUncachedMask( &stackEntry->lockedCacheMask, outputBuffer->GetExecutorCacheMask(), keepMask)
671   Записывает в updated значение true
678 Если (stackEntry->affective && !smblData->ComputeAffectiveness( stackEntry->lockedCacheMask, schedule.GetAffectsMask(outputId)))
682   Записывает в stackEntry->affective значение false
683   Возвращает true
687 Возвращает updated
```

<a id="sym-767379"></a>

## VdfPullBasedExecutorEngine::_ExecuteOutput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/pullBasedExecutorEngine.h, строка 692 · function

```
void VdfPullBasedExecutorEngine::_ExecuteOutput(const VdfEvaluationState & state,const VdfOutput & output,TfBits * executedNodes)
```

AST · строки 692–902

```
697 Вызывает TF_DEBUG(VDF_PBEE_TRACE).Msg( "----------------- _ExecuteOutput --------- \n")
701 Объявляет — const VdfSchedule &schedule = state.GetSchedule();
710 Объявляет — const bool enableSMBL = schedule.HasSMBL() && !_GetExecutor().GetInterruptionFlag();
714 Объявляет — std::vector< _OutputToExecute > outputsStack;
717 Вызывает _PushBackOutput(&outputsStack, VdfMask(), output, schedule)
719 Цикл с условием — while (!outputsStack.empty())
722   Если (_GetExecutor().HasBeenInterrupted())
723     Выходит из ближайшего цикла или switch — break;
727   Объявляет — VdfSchedule::OutputId outputId = outputsStack.back().outputId;
728   Объявляет — bool affective = outputsStack.back().affective;
729   Объявляет — VdfMask lockedCacheMask = outputsStack.back().lockedCacheMask;
730   Объявляет — bool absorbLockedCache = outputsStack.back().absorbLockedCache;
733   Объявляет — const VdfMask *requestMask = NULL;
734   Объявляет — const VdfOutput *output = NULL;
735   Объявляет — const VdfNode &node = *schedule.GetNode(outputId);
736   Объявляет — bool added = false;
738   Выбор ветви — switch (outputsStack.back().stage)
740     Ветка ExecutionStageStart
742       Вызывает TF_DEBUG(VDF_PBEE_TRACE) .Msg("{ BeginNode(\"%s\");\n", node.GetDebugName().c_str())
751       Записывает в output значение schedule.GetOutput(outputId)
752       Записывает в requestMask значение &schedule.GetRequestMask(outputId)
753       Если (executedNodes->IsSet(schedule.GetScheduleNodeIndex(outputId)) || _GetExecutor().GetOutputValue(*output, *requestMask))
757         Вызывает outputsStack.pop_back()
759         Вызывает TF_DEBUG(VDF_PBEE_TRACE).Msg(" EndNodeFoundCache(); }\n")
760         Переходит к следующей итерации — continue;
766       Если (enableSMBL && Vdf_IsPoolOutput(*output))
770         Объявляет — _OutputToExecute *stackTop = &outputsStack.back();
771         Если (_UpdateOutputForSMBL(*output, stackTop, schedule))
772           Записывает в affective значение stackTop->affective
773           Записывает в lockedCacheMask значение stackTop->lockedCacheMask
774           Записывает в absorbLockedCache значение stackTop->absorbLockedCache
783       Записывает в outputsStack.back().stage значение ExecutionStagePreRequisitesDone
786       Если (affective)
787         Перебор — for (const VdfScheduleInput &input : schedule.GetInputs(node))
788           Если (input.input->GetSpec().IsPrerequisite())
789             Обновляет added операцией |= с _PushBackOutput( &outputsStack, VdfMask(), *input.source, schedule)
798       Если (added)
799         Выходит из ближайшего цикла или switch — break;
802     Ветка ExecutionStagePreRequisitesDone
810       Записывает в outputsStack.back().stage значение ExecutionStageCompute
817       Если (affective)
821         Объявляет — VdfRequiredInputsPredicate inputsPredicate = node.GetRequiredInputsPredicate(VdfContext(state, node));
827         Если (inputsPredicate.HasRequiredReads())
828           Перебор — for (const VdfScheduleInput &input : schedule.GetInputs(node))
830             Если (inputsPredicate.IsRequiredRead(*input.input))
831               Обновляет added операцией |= с _PushBackOutput( &outputsStack, VdfMask(), *input.source, schedule)
841       Перебор — for (const VdfScheduleInput &input : schedule.GetInputs(node))
842         Объявляет — const VdfOutput *assocOutput = input.input->GetAssociatedOutput();
844         Если (!assocOutput)
845           Переходит к следующей итерации — continue;
849         Объявляет — const VdfSchedule::OutputId &assocOutputId = schedule.GetOutputId(*assocOutput);
851         Если (assocOutputId.IsValid())
852           Если (const VdfOutput *fromBufferOutput = schedule.GetFromBufferOutput(assocOutputId))
854             Обновляет added операцией |= с _PushBackOutput( &outputsStack, lockedCacheMask, *fromBufferOutput, schedule)
857             Переходит к следующей итерации — continue;
864         Обновляет added операцией |= с _PushBackOutput( &outputsStack, lockedCacheMask, *input.source, schedule)
871       Если (added)
872         Выходит из ближайшего цикла или switch — break;
875     Ветка default
878       Вызывает executedNodes->Set(schedule.GetScheduleNodeIndex(outputId))
881       Если (affective)
882         Вызывает _ComputeNode(state, node, absorbLockedCache)
884         Вызывает TF_DEBUG(VDF_PBEE_TRACE).Msg( "ComputedNode(\"%s\"); }\n", node.GetDebugName().c_str())
887       Иначе
891         Вызывает _PassThroughNode(schedule, node, absorbLockedCache)
893         Вызывает TF_DEBUG(VDF_PBEE_TRACE) .Msg("ComputedNodeInaffective(\"%s\"); }\n", node.GetDebugName().c_str())
899       Вызывает outputsStack.pop_back()
```

<a id="sym-767380"></a>

## VdfPullBasedExecutorEngine::_ComputeNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/pullBasedExecutorEngine.h, строка 906 · function

```
void VdfPullBasedExecutorEngine::_ComputeNode(const VdfEvaluationState & state,const VdfNode & node,bool absorbLockedCache)
```

AST · строки 906–1059

```
911 Вызывает VDF_PBEE_TRACE_FUNCTION()
913 Объявляет — VdfExecutionStats *stats = _executor.GetExecutionStats();
915 Объявляет — VdfExecutionStats::ScopedMallocEvent compute(stats, node, VdfExecutionStats::NodeEvaluateEvent);
918 Если (stats)
919   Вызывает stats->LogTimestamp(VdfExecutionStats::NodeDidComputeEvent, node)
924 Объявляет — const VdfSchedule &schedule = state.GetSchedule();
927 Вызывает _dataHandleCache.clear()
929 Вложенное определение — VDF_FOR_EACH_SCHEDULED_OUTPUT_ID(outputId, schedule, node) {
974 Вызывает VDF_PBEE_TRACE_SCOPE( "VdfPullBasedExecutorEngine<T>::_ComputeNode " "(node callback)")
978 Вызывает node.Compute(VdfContext(state, node))
982 Объявляет — const bool hasBeenInterrupted = _GetExecutor().HasBeenInterrupted();
987 Если (const VdfOutput* ctd = schedule.GetOutputToClear(node))
991   Объявляет — const _DataHandle dataHandle = _dataManager->GetDataHandle(ctd->GetId());
993   Если (_dataManager->IsValidDataHandle(dataHandle))
994     Вызывает _dataManager->GetBufferData(dataHandle)->Reset()
999 Объявляет — size_t outputIndex = 0;
1000 Вложенное определение — VDF_FOR_EACH_SCHEDULED_OUTPUT_ID(outputId, schedule, node) {
```

<a id="sym-767381"></a>

## VdfPullBasedExecutorEngine::_PassThroughNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/pullBasedExecutorEngine.h, строка 1063 · function

```
bool VdfPullBasedExecutorEngine::_PassThroughNode(const VdfSchedule & schedule,const VdfNode & node,bool absorbLockedCache)
```

AST · строки 1063–1137

```
1068 Вызывает VDF_PBEE_TRACE_FUNCTION()
1070 Объявляет — bool passedThrough = false;
1072 Объявляет — VdfExecutionStats *stats = _executor.GetExecutionStats();
1073 Объявляет — VdfExecutionStats::ScopedMallocEvent compute(stats, node, VdfExecutionStats::NodeEvaluateEvent);
1076 Вложенное определение — VDF_FOR_EACH_SCHEDULED_OUTPUT_ID(outputId, schedule, node) {
1136 Возвращает passedThrough
```

<a id="sym-767382"></a>

## VdfPullBasedExecutorEngine::_FinalizeComputedOutput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/pullBasedExecutorEngine.h, строка 1141 · function

```
void VdfPullBasedExecutorEngine::_FinalizeComputedOutput(const _DataHandle dataHandle,const VdfMask & requestMask,const bool hasBeenInterrupted,const bool extendRequestMask)
```

AST · строки 1141–1172

```
1148 Объявляет — VdfExecutorBufferData *bufferData = _dataManager->GetBufferData(dataHandle);
1152 Объявляет — VdfMask lockedMask = bufferData->ReleaseExecutorCache(_dataManager->GetSMBLData(dataHandle));
1157 Если (hasBeenInterrupted)
1158   Вызывает _dataManager->SetComputedOutputMask(bufferData, VdfMask())
1162 Иначе
1166   Вызывает _dataManager->SetComputedOutputMask( bufferData, extendRequestMask && !lockedMask.IsEmpty() ? lockedMask | requestMask : requestMask)
```

<a id="sym-767383"></a>

## VdfRawValueAccessor::VdfRawValueAccessor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/rawValueAccessor.h, строка 45 · function

```
VdfRawValueAccessor::VdfRawValueAccessor(const VdfContext & context)
```

AST · строки 45–45

```
45 Инициализирует — : _context(context)
45 Пустое тело функции.
```

<a id="sym-767384"></a>

## VdfRawValueAccessor::GetInputVector

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/rawValueAccessor.h, строка 55 · prototype

```
VDF_API const VdfVector * VdfRawValueAccessor::GetInputVector(const VdfInput & input,VdfMask * mask=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-767385"></a>

## VdfRawValueAccessor::SetOutputVector

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/rawValueAccessor.h, строка 66 · prototype

```
VDF_API void VdfRawValueAccessor::SetOutputVector(const VdfOutput & output,const VdfMask & mask,const VdfVector & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-767386"></a>

## VdfRawValueAccessor::SetOutputVector

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/rawValueAccessor.h, строка 74 · prototype

```
VDF_API void VdfRawValueAccessor::SetOutputVector(const VdfOutput & output,const VdfMask & mask,VdfVector && value)
```

Реализация для этой записи пока не установлена.

<a id="sym-767387"></a>

## VdfRawValueAccessor::_SetOutputVector

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/rawValueAccessor.h, строка 83 · prototype

```
void VdfRawValueAccessor::_SetOutputVector(const VdfOutput & output,const VdfMask & mask,Vector && value)
```

Комментарий исходника

```
Common implementation of SetOutputVector overloads.
```

<a id="sym-767388"></a>

## VdfReadIterator::VdfReadIterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/readIterator.h, строка 64 · prototype

```
VdfReadIterator::VdfReadIterator(const VdfContext & context,const TfToken & inputName)
```

[Разбор связанной реализации](symbols-0768.md#sym-767404)

Комментарий исходника

```
Constructs a read iterator
```

<a id="sym-767389"></a>

## VdfReadIterator::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/readIterator.h, строка 68 · prototype

```
bool VdfReadIterator::operator ==(const VdfReadIterator & rhs) const
```

[Разбор связанной реализации](symbols-0768.md#sym-767406)

Комментарий исходника

```
Returns \c true if this iterator and \p rhs compare equal.
```

<a id="sym-767390"></a>

## VdfReadIterator::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/readIterator.h, строка 72 · function

```
bool VdfReadIterator::operator !=(const VdfReadIterator & rhs) const
```

AST · строки 72–74

```
73 Возвращает !operator==(rhs)
```

<a id="sym-767391"></a>

## VdfReadIterator::operator ++

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/readIterator.h, строка 79 · prototype

```
VdfReadIterator & VdfReadIterator::operator ++()
```

Комментарий исходника

```
Increment operator to point to the next element. Calling this on an
iterator that IsAtEnd() is invalid and will lead to undefined behavior.
```

<a id="sym-767392"></a>

## VdfReadIterator::operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/readIterator.h, строка 84 · function

```
reference VdfReadIterator::operator *() const
```

AST с фрагментами · строки 84–86

```
85 Возвращает *operator->()
```

<a id="sym-767393"></a>

## VdfReadIterator::operator ->

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/readIterator.h, строка 91 · prototype

```
pointer VdfReadIterator::operator ->() const
```

Комментарий исходника

```
Returns pointer to current element. Calling this on an iterator that
IsAtEnd() is invalid and will lead to undefined behavior.
```

<a id="sym-767394"></a>

## VdfReadIterator::IsAtEnd

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/readIterator.h, строка 95 · function

```
bool VdfReadIterator::IsAtEnd() const
```

Результат определяет оператор == для левого операнда _connectionIndex и правого операнда -1.

AST · строки 95–97

```
96 Возвращает _connectionIndex == -1
```

<a id="sym-767395"></a>

## VdfReadIterator::ComputeSize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/readIterator.h, строка 101 · prototype

```
size_t VdfReadIterator::ComputeSize() const
```

[Разбор связанной реализации](symbols-0768.md#sym-767409)

Комментарий исходника

```
Returns the total number of data elements that will be iterated over.
```

<a id="sym-767396"></a>

## VdfReadIterator::AdvanceToEnd

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/readIterator.h, строка 105 · prototype

```
void VdfReadIterator::AdvanceToEnd()
```

[Разбор связанной реализации](symbols-0768.md#sym-767410)

Комментарий исходника

```
Advance the iterator to the end.
```

<a id="sym-767397"></a>

## VdfReadIterator::VdfReadIterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/readIterator.h, строка 115 · prototype

```
VdfReadIterator::VdfReadIterator(const VdfContext & context,const TfToken & inputName,int connectionIndex,unsigned int boxedIndex)
```

[Разбор связанной реализации](symbols-0768.md#sym-767405)

Комментарий исходника

```
Construct a read iterator beginning at the specified connection and boxed
index. Will seek to the next valid connection if the specified connection
does not provide data.
```

<a id="sym-767398"></a>

## Vdf_GetIteratorIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/readIterator.h, строка 122 · function

```
int Vdf_GetIteratorIndex(const VdfReadIterator & it)
```

AST · строки 122–124

```
123 Возвращает *it._iterator + it._boxedIndex
```

<a id="sym-767399"></a>

## Vdf_IsIteratorSourcePool

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/readIterator.h, строка 127 · function

```
bool Vdf_IsIteratorSourcePool(const VdfReadIterator & it)
```

AST · строки 127–130

```
128 Возвращает Vdf_IsPoolOutput( (*it._input)[it._connectionIndex].GetSourceOutput())
```

<a id="sym-767400"></a>

## VdfReadIterator::_SetCurrentConnection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/readIterator.h, строка 136 · prototype

```
bool VdfReadIterator::_SetCurrentConnection(int connectionIndex)
```

[Разбор связанной реализации](symbols-0768.md#sym-767411)

Комментарий исходника

```
Sets the current connection from our input connector and returns true if
the connection is valid. If the connection is not valid, we need to jump
to the next connection. Returns true if the specified connection is
a valid data source.
```

<a id="sym-767401"></a>

## VdfReadIterator::_SetCurrentBoxedIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/readIterator.h, строка 142 · prototype

```
bool VdfReadIterator::_SetCurrentBoxedIndex(unsigned int boxedIndex)
```

[Разбор связанной реализации](symbols-0768.md#sym-767412)

Комментарий исходника

```
Sets the current boxed index to the specified index, or advances to the
next valid connection if the index exceeds the number of input values
available on this connection. Returns true if a valid data source is
available.
```

<a id="sym-767402"></a>

## VdfReadIterator::_Advance

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/readIterator.h, строка 147 · prototype

```
bool VdfReadIterator::_Advance()
```

[Разбор связанной реализации](symbols-0768.md#sym-767413)

Комментарий исходника

```
Advances to the next input and returns true if one exists,
otherwise returns false to indicate at end. Returns true if there is
a valid data element to advance to.
```

<a id="sym-767403"></a>

## VdfReadIterator::_AdvanceConnection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/readIterator.h, строка 151 · prototype

```
bool VdfReadIterator::_AdvanceConnection(int connectionIndex)
```

[Разбор связанной реализации](symbols-0768.md#sym-767414)

Комментарий исходника

```
Advances to the next input connection with scheduled output data to
source from.
```

<a id="sym-767404"></a>

## VdfReadIterator::VdfReadIterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/readIterator.h, строка 177 · function

```
VdfReadIterator::VdfReadIterator(const VdfContext & context,const TfToken & inputName)
```

AST · строки 177–196

```
179 Инициализирует — : _context(&context), _input(_GetNode(context).GetInput(inputName)), _connectionIndex(-1), _boxedIndex(0)
187 Если (!_input || _input->GetNumConnections() == 0)
188   Завершает вызов без значения
193 Если (!_AdvanceConnection(-1))
194   Вызывает AdvanceToEnd()
```

<a id="sym-767405"></a>

## VdfReadIterator::VdfReadIterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/readIterator.h, строка 199 · function

```
VdfReadIterator::VdfReadIterator(const VdfContext & context,const TfToken & inputName,int connectionIndex,unsigned int boxedIndex)
```

AST · строки 199–224

```
203 Инициализирует — : _context(&context), _input(_GetNode(context).GetInput(inputName)), _connectionIndex(-1), _boxedIndex(0)
211 Если (!_input || connectionIndex < 0 || static_cast<size_t>(connectionIndex) >= _input->GetNumConnections())
214   Завершает вызов без значения
220 Если (!_AdvanceConnection(connectionIndex - 1) || !_SetCurrentBoxedIndex(boxedIndex))
222   Вызывает AdvanceToEnd()
```

<a id="sym-767406"></a>

## VdfReadIterator::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/readIterator.h, строка 228 · function

```
bool VdfReadIterator::operator ==(const VdfReadIterator & rhs) const
```

AST · строки 228–235

```
230 Возвращает _input == rhs._input && _connectionIndex == rhs._connectionIndex && _boxedIndex == rhs._boxedIndex && _iterator == rhs._iterator
```

<a id="sym-767407"></a>

## VdfReadIterator::operator ++

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/readIterator.h, строка 239 · function

```
VdfReadIterator<T> & VdfReadIterator::operator ++()
```

AST · строки 239–252

```
242 Если (IsAtEnd())
243   Возвращает *this
247 Если (!_Advance())
248   Вызывает AdvanceToEnd()
251 Возвращает *this
```

<a id="sym-767408"></a>

## VdfReadIterator::operator ->

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/readIterator.h, строка 256 · function

```
VdfReadIterator<T>::pointer VdfReadIterator::operator ->() const
```

AST · строки 256–263

```
258 Вызывает TF_DEV_AXIOM(!IsAtEnd())
259 Объявляет — const size_t idx = *_iterator + _boxedIndex;
261 Вызывает TF_DEV_AXIOM(idx < _accessor.GetNumValues())
262 Возвращает &_accessor[idx]
```

<a id="sym-767409"></a>

## VdfReadIterator::ComputeSize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/readIterator.h, строка 267 · function

```
size_t VdfReadIterator::ComputeSize() const
```

AST · строки 267–311

```
270 Если (!_input || _input->GetNumConnections() == 0)
271   Возвращает 0
275 Если (_input->GetNumConnections() == 1 && _accessor.IsBoxed())
276   Возвращает _accessor.GetNumValues()
280 Объявляет — size_t size = 0;
281 Перебор — for (const VdfConnection *connection : _input->GetConnections())
286   Объявляет — const VdfMask &mask = connection->GetMask();
287   Если (mask.GetSize() == 1 && mask.IsAllOnes())
291     Если (_IsRequiredInput(*_context, *connection))
293       Если (const VdfVector *v = _GetInputValue(*_context, *connection, mask))
295         Объявляет — VdfVector::ReadAccessor<T> accessor = v->template GetReadAccessor<T>();
297         Обновляет size операцией += с accessor.GetNumValues()
304   Иначе
305     Обновляет size операцией += с mask.GetNumSet()
310 Возвращает size
```

<a id="sym-767410"></a>

## VdfReadIterator::AdvanceToEnd

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/readIterator.h, строка 315 · function

```
void VdfReadIterator::AdvanceToEnd()
```

AST · строки 315–320

```
317 Записывает в _connectionIndex значение -1
318 Записывает в _boxedIndex значение 0
319 Записывает в _iterator значение VdfMask::iterator()
```

<a id="sym-767411"></a>

## VdfReadIterator::_SetCurrentConnection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/readIterator.h, строка 324 · function

```
bool VdfReadIterator::_SetCurrentConnection(int connectionIndex)
```

AST · строки 324–357

```
326 Объявляет — const VdfConnection &connection = (*_input)[connectionIndex];
327 Объявляет — const VdfMask &mask = connection.GetMask();
330 Записывает в _connectionIndex значение connectionIndex
331 Записывает в _boxedIndex значение 0
332 Записывает в _iterator значение mask.begin()
335 Записывает в _accessor значение VdfVector::ReadAccessor<T>()
339 Если (!_IsRequiredInput(*_context, connection))
340   Возвращает false
344 Объявляет — const VdfVector *data = _GetInputValue(*_context, connection, mask);
345 Если (!data)
346   Возвращает false
348 Записывает в _accessor значение data->GetReadAccessor<T>()
351 Если (!_accessor.GetNumValues())
352   Возвращает false
356 Возвращает !_iterator.IsAtEnd()
```

<a id="sym-767412"></a>

## VdfReadIterator::_SetCurrentBoxedIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/readIterator.h, строка 361 · function

```
bool VdfReadIterator::_SetCurrentBoxedIndex(unsigned int boxedIndex)
```

AST · строки 361–374

```
365 Если (boxedIndex >= _accessor.GetNumValues())
366   Возвращает _AdvanceConnection(_connectionIndex)
370 Записывает в _boxedIndex значение boxedIndex
373 Возвращает true
```

<a id="sym-767413"></a>

## VdfReadIterator::_Advance

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/readIterator.h, строка 378 · function

```
bool VdfReadIterator::_Advance()
```

AST · строки 378–405

```
382 Если (_accessor.IsBoxed())
383   Операция — ++_boxedIndex
387   Если (_boxedIndex >= _accessor.GetNumValues())
388     Возвращает _AdvanceConnection(_connectionIndex)
394 Иначе
395   Операция — ++_iterator
398   Если (_iterator.IsAtEnd())
399     Возвращает _AdvanceConnection(_connectionIndex)
404 Возвращает true
```

<a id="sym-767414"></a>

## VdfReadIterator::_AdvanceConnection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/readIterator.h, строка 409 · function

```
bool VdfReadIterator::_AdvanceConnection(int connectionIndex)
```

AST · строки 409–424

```
413 Объявляет — const int numConnections = _input->GetNumConnections();
414 Цикл — for (int i = connectionIndex + 1; i < numConnections; ++i)
418   Если (_SetCurrentConnection(i))
419     Возвращает true
423 Возвращает false
```

<a id="sym-767415"></a>

## VdfReadWriteAccessor::VdfReadWriteAccessor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/readWriteAccessor.h, строка 58 · prototype

```
VdfReadWriteAccessor::VdfReadWriteAccessor(const VdfContext & context,const TfToken & name)
```

[Разбор связанной реализации](symbols-0768.md#sym-767421)

Комментарий исходника

```
Constructs a read/write accessor for the given input or output. If no
input with the specified \p name exists on the current node, or if the
input does not have an associated output, attempt to find an output
named \p name. Emits a coding error if \p name does not name an input
or an output.
```

<a id="sym-767416"></a>

## VdfReadWriteAccessor::VdfReadWriteAccessor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/readWriteAccessor.h, строка 64 · function

```
VdfReadWriteAccessor::VdfReadWriteAccessor(const VdfContext & context)
```

AST · строки 64–66

```
64 Инициализирует — : VdfReadWriteAccessor(context, TfToken())
66 Пустое тело функции.
```

<a id="sym-767417"></a>

## VdfReadWriteAccessor::operator []

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/readWriteAccessor.h, строка 72 · function

```
const T & VdfReadWriteAccessor::operator [](size_t index) const
```

Границы Ctags с фрагментами · строки 72–74

```
73 Возвращает const_cast<VdfReadWriteAccessor *>(this)->operator[](index)
```

<a id="sym-767418"></a>

## VdfReadWriteAccessor::operator []

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/readWriteAccessor.h, строка 80 · prototype

```
T & VdfReadWriteAccessor::operator [](size_t index)
```

[Разбор связанной реализации](symbols-0768.md#sym-767422)

Комментарий исходника

```
Provides mutable random access to the data stored at the output. Note
that \p index must be within [0, GetSize()). Out of bounds access will
lead to undefined behavior.
```

<a id="sym-767419"></a>

## VdfReadWriteAccessor::IsEmpty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/readWriteAccessor.h, строка 84 · function

```
bool VdfReadWriteAccessor::IsEmpty() const
```

AST · строки 84–86

```
85 Возвращает GetSize() == 0
```

<a id="sym-767420"></a>

## VdfReadWriteAccessor::GetSize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/readWriteAccessor.h, строка 90 · function

```
size_t VdfReadWriteAccessor::GetSize() const
```

AST · строки 90–92

```
91 Возвращает _size
```

<a id="sym-767421"></a>

## VdfReadWriteAccessor::VdfReadWriteAccessor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/readWriteAccessor.h, строка 114 · function

```
VdfReadWriteAccessor::VdfReadWriteAccessor(const VdfContext & context,const TfToken & name)
```

AST · строки 114–165

```
116 Инициализирует — : _offset(0), _size(0)
122 Объявляет — const VdfOutput *output = _GetRequiredOutputForWriting(context, name);
123 Если (!output)
124   Завершает вызов без значения
129 Объявляет — const VdfMask *requestMask = nullptr;
130 Объявляет — const VdfMask *affectsMask = nullptr;
131 Если (!_GetOutputMasks(context, *output, &requestMask, &affectsMask))
132   Завершает вызов без значения
137 Объявляет — VdfVector *v = _GetOutputValueForWriting(context, *output);
138 Если (!TF_VERIFY(v, "Output '%s' is missing buffer.", output->GetName().GetText()))
140   Завершает вызов без значения
144 Записывает в _accessor значение v->GetReadWriteAccessor<T>()
150 Если (affectsMask && !affectsMask->IsAllOnes())
151   Если (affectsMask->IsContiguous())
152     Записывает в _offset значение affectsMask->GetFirstSet()
153   Иначе
154     Записывает в _mask значение *affectsMask
156   Записывает в _size значение affectsMask->GetNumSet()
162 Иначе
163   Записывает в _size значение _accessor.GetNumValues()
```

<a id="sym-767422"></a>

## VdfReadWriteAccessor::operator []

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/readWriteAccessor.h, строка 169 · function

```
T & VdfReadWriteAccessor::operator [](size_t index)
```

AST · строки 169–184

```
172 Вызывает TF_DEV_AXIOM(index < GetSize())
177 Если (ARCH_LIKELY(_mask.IsEmpty()))
178   Возвращает _accessor[index + _offset]
183 Возвращает _accessor[_mask.GetBits().FindNthSet(index)]
```

<a id="sym-767423"></a>

## VdfReadWriteIterator::VdfReadWriteIterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/readWriteIterator.h, строка 84 · prototype

```
VdfReadWriteIterator::VdfReadWriteIterator(const VdfContext & context,const TfToken & name)
```

[Разбор связанной реализации](symbols-0768.md#sym-767437)

Комментарий исходника

```
Constructs a read/write iterator for the given input or output. If no
input with the specified \p name exists on the current node, or if the
input does not have an associated output, attempt to find an output
named \p name. Emits a coding error if \p name does not name an input
or an output.
```

<a id="sym-767424"></a>

## VdfReadWriteIterator::VdfReadWriteIterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/readWriteIterator.h, строка 90 · function

```
VdfReadWriteIterator::VdfReadWriteIterator(const VdfContext & context)
```

AST · строки 90–92

```
90 Инициализирует — : VdfReadWriteIterator(context, TfToken())
92 Пустое тело функции.
```

<a id="sym-767425"></a>

## VdfReadWriteIterator::Allocate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/readWriteIterator.h, строка 104 · prototype

```
VdfReadWriteIterator VdfReadWriteIterator::Allocate(const VdfContext & context,const TfToken & name,size_t count)
```

Комментарий исходника

```
Allocates storage for \p count elements at the given input or output
and returns a read/write iterator at the beginning of that newly
allocated storage. The elements in the storage will be default
initialized.

If no input with the specified \p name exists on the current node, or if
the input does not have an associated output, attempt to find an output
named \p name. Emits a coding error if \p name does not name an input
or an output.
```

<a id="sym-767426"></a>

## VdfReadWriteIterator::Allocate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/readWriteIterator.h, строка 117 · prototype

```
VdfReadWriteIterator VdfReadWriteIterator::Allocate(const VdfContext & context,size_t count)
```

Комментарий исходника

```
Allocates storage for \p count elements at the only output on the
current node and returns a read/write iterator at the beginning of that
newly allocated storage. The elements in the storage will be default
initialized.

If the node has more than a single output, a coding error will
be emitted.
```

<a id="sym-767427"></a>

## VdfReadWriteIterator::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/readWriteIterator.h, строка 123 · prototype

```
bool VdfReadWriteIterator::operator ==(const VdfReadWriteIterator & rhs) const
```

[Разбор связанной реализации](symbols-0768.md#sym-767440)

Комментарий исходника

```
Returns \c true if this iterator and \p rhs compare equal.
```

<a id="sym-767428"></a>

## VdfReadWriteIterator::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/readWriteIterator.h, строка 127 · function

```
bool VdfReadWriteIterator::operator !=(const VdfReadWriteIterator & rhs) const
```

AST · строки 127–129

```
128 Возвращает !operator==(rhs)
```

<a id="sym-767429"></a>

## VdfReadWriteIterator::operator ++

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/readWriteIterator.h, строка 134 · prototype

```
VdfReadWriteIterator & VdfReadWriteIterator::operator ++()
```

Комментарий исходника

```
Increment operator to point to the next element. Calling this on an
iterator that IsAtEnd() is invalid and will lead to undefined behavior.
```

<a id="sym-767430"></a>

## VdfReadWriteIterator::operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/readWriteIterator.h, строка 139 · function

```
reference VdfReadWriteIterator::operator *() const
```

AST · строки 139–143

```
140 Вызывает TF_DEV_AXIOM( !IsAtEnd() )
141 Вызывает TF_DEV_AXIOM( *_iterator < _accessor.GetNumValues() )
142 Возвращает _accessor[*_iterator]
```

<a id="sym-767431"></a>

## VdfReadWriteIterator::operator ->

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/readWriteIterator.h, строка 148 · function

```
pointer VdfReadWriteIterator::operator ->() const
```

AST · строки 148–152

```
149 Вызывает TF_DEV_AXIOM( !IsAtEnd() )
150 Вызывает TF_DEV_AXIOM( *_iterator < _accessor.GetNumValues() )
151 Возвращает &_accessor[*_iterator]
```

<a id="sym-767432"></a>

## VdfReadWriteIterator::IsAtEnd

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/readWriteIterator.h, строка 156 · function

```
bool VdfReadWriteIterator::IsAtEnd() const
```

Возвращает результат _iterator.IsAtEnd без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 156–158

```
157 Возвращает _iterator.IsAtEnd()
```

<a id="sym-767433"></a>

## VdfReadWriteIterator::AdvanceToEnd

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/readWriteIterator.h, строка 162 · function

```
void VdfReadWriteIterator::AdvanceToEnd()
```

AST · строки 162–164

```
163 Записывает в _iterator значение VdfMask::Bits::AllSetView::const_iterator()
```

<a id="sym-767434"></a>

## VdfReadWriteIterator::VdfReadWriteIterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/readWriteIterator.h, строка 169 · function

```
VdfReadWriteIterator::VdfReadWriteIterator()
```

AST · строки 169–169

```
169 Инициализирует — : _output(nullptr)
169 Пустое тело функции.
```

<a id="sym-767435"></a>

## Vdf_GetIteratorIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/readWriteIterator.h, строка 172 · function

```
int Vdf_GetIteratorIndex(const VdfReadWriteIterator & it)
```

AST · строки 172–174

```
173 Возвращает *it._iterator
```

<a id="sym-767436"></a>

## VdfReadWriteIterator::_Initialize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/readWriteIterator.h, строка 177 · prototype

```
void VdfReadWriteIterator::_Initialize(const VdfContext & context)
```

[Разбор связанной реализации](symbols-0768.md#sym-767442)

Комментарий исходника

```
Initialize the iterator.
```

<a id="sym-767437"></a>

## VdfReadWriteIterator::VdfReadWriteIterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/readWriteIterator.h, строка 199 · function

```
VdfReadWriteIterator::VdfReadWriteIterator(const VdfContext & context,const TfToken & name)
```

AST · строки 199–211

```
205 Записывает в _output значение _GetRequiredOutputForWriting(context, name)
208 Если (_output)
209   Вызывает _Initialize(context)
```

<a id="sym-767438"></a>

## VdfReadWriteIterator::Allocate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/readWriteIterator.h, строка 215 · function

```
VdfReadWriteIterator<T> VdfReadWriteIterator::Allocate(const VdfContext & context,const TfToken & name,size_t count)
```

AST · строки 215–223

```
220 Возвращает Vdf_AllocateBoxedValue<T>(context, name, count) ? VdfReadWriteIterator(context, name) : VdfReadWriteIterator()
```

<a id="sym-767439"></a>

## VdfReadWriteIterator::Allocate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/readWriteIterator.h, строка 227 · function

```
VdfReadWriteIterator<T> VdfReadWriteIterator::Allocate(const VdfContext & context,size_t count)
```

AST · строки 227–234

```
231 Возвращает Vdf_AllocateBoxedValue<T>(context, TfToken(), count) ? VdfReadWriteIterator(context) : VdfReadWriteIterator()
```

<a id="sym-767440"></a>

## VdfReadWriteIterator::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/readWriteIterator.h, строка 238 · function

```
bool VdfReadWriteIterator::operator ==(const VdfReadWriteIterator & rhs) const
```

AST · строки 238–255

```
241 Если (_output != rhs._output)
242   Возвращает false
246 Объявляет — const bool atEnd = IsAtEnd();
247 Объявляет — const bool rhsAtEnd = rhs.IsAtEnd();
248 Если (atEnd || rhsAtEnd)
249   Возвращает atEnd == rhsAtEnd
254 Возвращает *_iterator == *rhs._iterator
```

<a id="sym-767441"></a>

## VdfReadWriteIterator::operator ++

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/readWriteIterator.h, строка 259 · function

```
VdfReadWriteIterator<T> & VdfReadWriteIterator::operator ++()
```

AST · строки 259–263

```
261 Операция — ++_iterator
262 Возвращает *this
```

<a id="sym-767442"></a>

## VdfReadWriteIterator::_Initialize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/readWriteIterator.h, строка 267 · function

```
void VdfReadWriteIterator::_Initialize(const VdfContext & context)
```

AST · строки 267–310

```
270 Объявляет — const VdfMask *requestMask = nullptr;
271 Объявляет — const VdfMask *affectsMask = nullptr;
272 Если (!_GetOutputMasks(context, *_output, &requestMask, &affectsMask))
273   Завершает вызов без значения
278 Объявляет — VdfVector *v = _GetOutputValueForWriting(context, *_output);
279 Если (!TF_VERIFY( v, "Output '%s' is missing buffer.", _output->GetName().GetText()))
282   Завершает вызов без значения
287 Записывает в _accessor значение v->GetReadWriteAccessor<T>()
288 Если (_accessor.IsEmpty())
289   Завершает вызов без значения
296 Если (ARCH_UNLIKELY(affectsMask->GetSize() != _accessor.GetNumValues()))
297   Вызывает TF_DEV_AXIOM( (affectsMask->IsEmpty()) || (affectsMask->GetSize() == 1 && _accessor.IsBoxed()))
301   Записывает в _bits значение std::make_shared<VdfMask::Bits>(_accessor.GetNumValues())
302   Вызывает _bits->Complement()
303   Записывает в _iterator значение _bits->GetAllSetView().begin()
307 Иначе
308   Записывает в _iterator значение affectsMask->GetBits().GetAllSetView().begin()
```

<a id="sym-767443"></a>

## VdfRequest::VdfRequest

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/request.h, строка 36 · prototype

```
VDF_API VdfRequest::VdfRequest()
```

Реализация для этой записи пока не установлена.

<a id="sym-767444"></a>

## VdfRequest::VdfRequest

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/request.h, строка 41 · prototype

```
VDF_API VdfRequest::VdfRequest(const VdfMaskedOutput & output)
```

Реализация для этой записи пока не установлена.

<a id="sym-767445"></a>

## VdfRequest::VdfRequest

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/request.h, строка 48 · prototype

```
VDF_API VdfRequest::VdfRequest(const VdfMaskedOutputVector & vector)
```

Реализация для этой записи пока не установлена.

<a id="sym-767446"></a>

## VdfRequest::VdfRequest

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/request.h, строка 56 · prototype

```
VDF_API VdfRequest::VdfRequest(VdfMaskedOutputVector && vector)
```

Реализация для этой записи пока не установлена.

<a id="sym-767447"></a>

## VdfRequest::~VdfRequest

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/request.h, строка 61 · prototype

```
VDF_API VdfRequest::~VdfRequest()
```

Реализация для этой записи пока не установлена.

<a id="sym-767448"></a>

## VdfRequest::IsEmpty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/request.h, строка 70 · prototype

```
VDF_API bool VdfRequest::IsEmpty() const
```

Реализация для этой записи пока не установлена.

<a id="sym-767449"></a>

## VdfRequest::GetSize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/request.h, строка 75 · prototype

```
VDF_API size_t VdfRequest::GetSize() const
```

Реализация для этой записи пока не установлена.

<a id="sym-767450"></a>

## VdfRequest::GetNetwork

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/request.h, строка 82 · prototype

```
VDF_API const VdfNetwork * VdfRequest::GetNetwork() const
```

Реализация для этой записи пока не установлена.

<a id="sym-767451"></a>

## VdfRequest::const_iterator::const_iterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/request.h, строка 98 · prototype

```
VDF_API VdfRequest::const_iterator::const_iterator()
```

Реализация для этой записи пока не установлена.

<a id="sym-767452"></a>

## VdfRequest::const_iterator::operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/request.h, строка 100 · function

```
reference VdfRequest::const_iterator::operator *() const
```

Возвращает результат _Dereference без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 100–100

```
100 Возвращает _Dereference()
```

<a id="sym-767453"></a>

## VdfRequest::const_iterator::operator ->

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/request.h, строка 101 · function

```
pointer VdfRequest::const_iterator::operator ->() const
```

AST · строки 101–101

```
101 Возвращает &(_Dereference())
```

<a id="sym-767454"></a>

## VdfRequest::const_iterator::operator ++

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/request.h, строка 103 · function

```
const_iterator & VdfRequest::const_iterator::operator ++()
```

Границы Ctags · строки 103–106

```
104 Вызывает _Increment()
105 Возвращает *this
```

<a id="sym-767455"></a>

## VdfRequest::const_iterator::operator ++

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/request.h, строка 108 · function

```
const_iterator VdfRequest::const_iterator::operator ++(int)
```

AST · строки 108–112

```
109 Объявляет — const_iterator r(*this);
110 Вызывает _Increment()
111 Возвращает r
```

<a id="sym-767456"></a>

## VdfRequest::const_iterator::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/request.h, строка 114 · function

```
bool VdfRequest::const_iterator::operator ==(const const_iterator & rhs) const
```

Возвращает результат _Equal с аргументами rhs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–116

```
115 Возвращает _Equal(rhs)
```

<a id="sym-767457"></a>

## VdfRequest::const_iterator::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/request.h, строка 118 · function

```
bool VdfRequest::const_iterator::operator !=(const const_iterator & rhs) const
```

AST · строки 118–120

```
119 Возвращает !_Equal(rhs)
```

<a id="sym-767458"></a>

## VdfRequest::const_iterator::const_iterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/request.h, строка 126 · prototype

```
VDF_API VdfRequest::const_iterator::const_iterator(const VdfMaskedOutput * mo,const VdfMaskedOutput * first,const TfBits * bits)
```

Реализация для этой записи пока не установлена.

<a id="sym-767459"></a>

## VdfRequest::const_iterator::_Increment

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/request.h, строка 132 · prototype

```
VDF_API void VdfRequest::const_iterator::_Increment()
```

Реализация для этой записи пока не установлена.

<a id="sym-767460"></a>

## VdfRequest::const_iterator::_Equal

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/request.h, строка 134 · function

```
bool VdfRequest::const_iterator::_Equal(const const_iterator & rhs) const
```

Результат определяет оператор == для левого операнда _mo и правого операнда rhs._mo.

AST · строки 134–136

```
135 Возвращает _mo == rhs._mo
```

<a id="sym-767461"></a>

## VdfRequest::const_iterator::_Dereference

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/request.h, строка 138 · function

```
const VdfMaskedOutput & VdfRequest::const_iterator::_Dereference() const
```

Границы Ctags · строки 138–140

```
139 Возвращает *_mo
```

<a id="sym-767462"></a>

## VdfRequest::const_iterator::_ComputeIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/request.h, строка 143 · prototype

```
VDF_API size_t VdfRequest::const_iterator::_ComputeIndex() const
```

Реализация для этой записи пока не установлена.

<a id="sym-767463"></a>

## VdfRequest::begin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/request.h, строка 154 · prototype

```
VDF_API const_iterator VdfRequest::begin() const
```

Реализация для этой записи пока не установлена.

<a id="sym-767464"></a>

## VdfRequest::end

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/request.h, строка 159 · prototype

```
VDF_API const_iterator VdfRequest::end() const
```

Реализация для этой записи пока не установлена.

<a id="sym-767465"></a>

## VdfRequest::IndexedView::IndexedView

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/request.h, строка 170 · function

```
VdfRequest::IndexedView::IndexedView(const VdfRequest & request)
```

AST · строки 170–170

```
170 Инициализирует — : _r(&request)
170 Пустое тело функции.
```

<a id="sym-767466"></a>

## VdfRequest::IndexedView::GetSize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/request.h, строка 174 · function

```
size_t VdfRequest::IndexedView::GetSize() const
```

Возвращает результат _r->_request->size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 174–176

```
175 Возвращает _r->_request->size()
```

<a id="sym-767467"></a>

## VdfRequest::IndexedView::Get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/request.h, строка 182 · function

```
const VdfMaskedOutput * VdfRequest::IndexedView::Get(const size_t i) const
```

AST · строки 182–186

```
183 Возвращает !_r->_bits.GetSize() || _r->_bits.IsSet(i) ? &(*_r->_request)[i] : nullptr
```

<a id="sym-767468"></a>

## VdfRequest::Add

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/request.h, строка 200 · prototype

```
VDF_API void VdfRequest::Add(const const_iterator & iterator)
```

Реализация для этой записи пока не установлена.

<a id="sym-767469"></a>

## VdfRequest::Remove

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/request.h, строка 206 · prototype

```
VDF_API void VdfRequest::Remove(const const_iterator & iterator)
```

Реализация для этой записи пока не установлена.

<a id="sym-767470"></a>

## VdfRequest::AddAll

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/request.h, строка 212 · prototype

```
VDF_API void VdfRequest::AddAll()
```

Реализация для этой записи пока не установлена.

<a id="sym-767471"></a>

## VdfRequest::RemoveAll

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/request.h, строка 219 · prototype

```
VDF_API void VdfRequest::RemoveAll()
```

Реализация для этой записи пока не установлена.

<a id="sym-767472"></a>

## operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/request.h, строка 224 · function

```
bool operator ==(const VdfRequest & lhs,const VdfRequest & rhs)
```

AST · строки 224–229

```
226 Возвращает (lhs._request == rhs._request || *lhs._request == *rhs._request) && lhs._bits == rhs._bits
```

<a id="sym-767473"></a>

## operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/request.h, строка 234 · function

```
bool operator !=(const VdfRequest & lhs,const VdfRequest & rhs)
```

AST · строки 234–237

```
236 Возвращает !(lhs == rhs)
```

<a id="sym-767474"></a>

## VdfRequest::Hash::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/request.h, строка 240 · function

```
size_t VdfRequest::Hash::operator ()(const VdfRequest & request) const
```

AST · строки 240–261

```
242 Объявляет — size_t hash = TfBits::Hash()(request._bits);
246 Объявляет — const size_t num = std::min<size_t>(request.GetSize(), 3);
248 Объявляет — const VdfMaskedOutputVector &outputs = *request._request;
249 Цикл — for(size_t i = 0; i < num; i++)
250   Записывает в hash значение TfHash::Combine( hash, VdfMaskedOutput::Hash()(outputs[i]))
255 Если (request.GetSize() > 3)
256   Записывает в hash значение TfHash::Combine( hash, VdfMaskedOutput::Hash()(outputs.back()))
260 Возвращает hash
```

<a id="sym-767475"></a>

## VdfRequest::_Add

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/request.h, строка 269 · prototype

```
void VdfRequest::_Add(size_t index)
```

Комментарий исходника

```
Marks the element at \p index in the request as being "added". The bit
set should be the same size as the length of the vector and the bit
at \p index should be set.
```

<a id="sym-767476"></a>

## VdfRequest::_Remove

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/request.h, строка 275 · prototype

```
void VdfRequest::_Remove(size_t index)
```

Комментарий исходника

```
Marks the element at \p index in the request as being "removed". The bit
set should be the same size as the length of the vector and the bit at
\p index should be unset.
```

<a id="sym-767477"></a>

## VdfRequiredInputsPredicate::AllReads

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/requiredInputsPredicate.h, строка 30 · function

```
VdfRequiredInputsPredicate VdfRequiredInputsPredicate::AllReads(const VdfNode & node)
```

Возвращает результат VdfRequiredInputsPredicate с аргументами _Selector::AllReads, node, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–32

```
31 Возвращает VdfRequiredInputsPredicate(_Selector::AllReads, node, nullptr)
```

<a id="sym-767478"></a>

## VdfRequiredInputsPredicate::NoReads

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/requiredInputsPredicate.h, строка 36 · function

```
VdfRequiredInputsPredicate VdfRequiredInputsPredicate::NoReads(const VdfNode & node)
```

Возвращает результат VdfRequiredInputsPredicate с аргументами _Selector::NoReads, node, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–38

```
37 Возвращает VdfRequiredInputsPredicate(_Selector::NoReads, node, nullptr)
```

<a id="sym-767479"></a>

## VdfRequiredInputsPredicate::OneRead

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/requiredInputsPredicate.h, строка 42 · function

```
VdfRequiredInputsPredicate VdfRequiredInputsPredicate::OneRead(const VdfNode & node,const VdfInput & input)
```

Возвращает результат VdfRequiredInputsPredicate с аргументами _Selector::OneRead, node, &input. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–46

```
45 Возвращает VdfRequiredInputsPredicate(_Selector::OneRead, node, &input)
```

<a id="sym-767480"></a>

## VdfRequiredInputsPredicate::IsRequiredRead

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/requiredInputsPredicate.h, строка 51 · function

```
bool VdfRequiredInputsPredicate::IsRequiredRead(const VdfInput & input) const
```

AST · строки 51–58

```
52 Возвращает _selector != _Selector::NoReads && !input.GetAssociatedOutput() && !input.GetSpec().IsPrerequisite() && (_selector == _Selector::AllReads || (_oneRead == &input && &input.GetNode() == &_node))
```

<a id="sym-767481"></a>

## VdfRequiredInputsPredicate::HasRequiredReads

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/requiredInputsPredicate.h, строка 62 · function

```
bool VdfRequiredInputsPredicate::HasRequiredReads() const
```

Результат определяет оператор != для левого операнда _selector и правого операнда _Selector::NoReads.

AST · строки 62–64

```
63 Возвращает _selector != _Selector::NoReads
```

<a id="sym-767482"></a>

## VdfRequiredInputsPredicate::RequiresAllReads

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/requiredInputsPredicate.h, строка 68 · function

```
bool VdfRequiredInputsPredicate::RequiresAllReads() const
```

Результат определяет оператор == для левого операнда _selector и правого операнда _Selector::AllReads.

AST · строки 68–70

```
69 Возвращает _selector == _Selector::AllReads
```

<a id="sym-767483"></a>

## VdfRequiredInputsPredicate::VdfRequiredInputsPredicate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/requiredInputsPredicate.h, строка 82 · function

```
VdfRequiredInputsPredicate::VdfRequiredInputsPredicate(_Selector selector,const VdfNode & node,const VdfInput * oneRead)
```

AST · строки 82–89

```
85 Инициализирует — : _selector(selector), _node(node), _oneRead(oneRead)
89 Пустое тело функции.
```

<a id="sym-767484"></a>

## VdfRootNode::IsARootNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/rootNode.h, строка 36 · function

```
bool VdfRootNode::IsARootNode(const VdfNode & node)
```

AST · строки 36–38

```
37 Возвращает node.GetNumInputs() == 0 && node.IsA<VdfRootNode>()
```

<a id="sym-767485"></a>

## VdfRootNode::VdfRootNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/rootNode.h, строка 44 · function

```
VdfRootNode::VdfRootNode(VdfNetwork * network,const VdfOutputSpecs & outputSpecs)
```

AST · строки 44–47

```
47 Инициализирует — : VdfNode(network, VdfInputSpecs(), outputSpecs)
47 Пустое тело функции.
```

<a id="sym-767486"></a>

## VdfRootNode::~VdfRootNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/rootNode.h, строка 50 · prototype

```
VDF_API VdfRootNode::~VdfRootNode()
```

Реализация для этой записи пока не установлена.

<a id="sym-767487"></a>

## VdfRootNode::Compute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/rootNode.h, строка 57 · prototype

```
VDF_API void VdfRootNode::Compute(const VdfContext & context) const
```

Реализация для этой записи пока не установлена.

<a id="sym-767488"></a>

## VdfSchedule::IteratorRange::IteratorRange

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/schedule.h, строка 50 · function

```
VdfSchedule::IteratorRange::IteratorRange(IteratorConvertible begin,IteratorConvertible end)
```

AST · строки 50–51

```
50 Инициализирует — : _begin(begin), _end(end)
51 Пустое тело функции.
```

<a id="sym-767489"></a>

## VdfSchedule::IteratorRange::begin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/schedule.h, строка 53 · function

```
Iterator VdfSchedule::IteratorRange::begin() const
```

AST · строки 53–53

```
53 Возвращает _begin
```

<a id="sym-767490"></a>

## VdfSchedule::IteratorRange::end

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/schedule.h, строка 54 · function

```
Iterator VdfSchedule::IteratorRange::end() const
```

AST · строки 54–54

```
54 Возвращает _end
```

<a id="sym-767491"></a>

## VdfSchedule::IteratorRange::empty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/schedule.h, строка 55 · function

```
bool VdfSchedule::IteratorRange::empty() const
```

Результат определяет оператор == для левого операнда _begin и правого операнда _end.

AST · строки 55–55

```
55 Возвращает _begin == _end
```

<a id="sym-767492"></a>

## VdfSchedule::IteratorRange::size

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/schedule.h, строка 56 · function

```
size_t VdfSchedule::IteratorRange::size() const
```

Возвращает результат std::distance с аргументами _begin, _end. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–56

```
56 Возвращает std::distance(_begin, _end)
```

<a id="sym-767493"></a>

## VdfSchedule::VdfSchedule

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/schedule.h, строка 65 · prototype

```
VdfSchedule::VdfSchedule(const VdfSchedule &)
```

Явное объявление · строки 65–65

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-767494"></a>

## VdfSchedule::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/schedule.h, строка 66 · prototype

```
VdfSchedule & VdfSchedule::operator =(const VdfSchedule &)
```

Явное объявление · строки 66–66

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-767495"></a>

## VdfSchedule::OutputId::IsValid

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/schedule.h, строка 97 · function

```
bool VdfSchedule::OutputId::IsValid() const
```

AST · строки 97–99

```
98 Возвращает _scheduleNodeIndex >= 0 && _secondaryIndex >= 0
```

<a id="sym-767496"></a>

## VdfSchedule::OutputId::operator ++

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/schedule.h, строка 108 · function

```
OutputId & VdfSchedule::OutputId::operator ++()
```

Границы Ctags · строки 108–111

```
109 Операция — _secondaryIndex++
110 Возвращает *this
```

<a id="sym-767497"></a>

## VdfSchedule::OutputId::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/schedule.h, строка 115 · function

```
bool VdfSchedule::OutputId::operator ==(const OutputId & rhs) const
```

AST · строки 115–118

```
116 Возвращает _scheduleNodeIndex == rhs._scheduleNodeIndex && _secondaryIndex == rhs._secondaryIndex
```

<a id="sym-767498"></a>

## VdfSchedule::OutputId::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/schedule.h, строка 120 · function

```
bool VdfSchedule::OutputId::operator !=(const OutputId & rhs) const
```

AST · строки 120–122

```
121 Возвращает !(*this == rhs)
```

<a id="sym-767499"></a>

## VdfSchedule::OutputId::OutputId

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/schedule.h, строка 138 · function

```
VdfSchedule::OutputId::OutputId(int scheduleNodeIndex,int secondaryIndex)
```

AST · строки 138–141

```
138 Инициализирует — : _scheduleNodeIndex(scheduleNodeIndex), _secondaryIndex(secondaryIndex)
141 Пустое тело функции.
```

<a id="sym-767500"></a>

## VdfSchedule::VdfSchedule

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/schedule.h, строка 154 · prototype

```
VDF_API VdfSchedule::VdfSchedule()
```

Реализация для этой записи пока не установлена.

<a id="sym-767501"></a>

## VdfSchedule::~VdfSchedule

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/schedule.h, строка 159 · prototype

```
VDF_API VdfSchedule::~VdfSchedule()
```

Реализация для этой записи пока не установлена.

<a id="sym-767502"></a>

## VdfSchedule::Clear

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/schedule.h, строка 167 · prototype

```
VDF_API void VdfSchedule::Clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-767503"></a>

## VdfSchedule::IsValid

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/schedule.h, строка 172 · function

```
bool VdfSchedule::IsValid() const
```

AST · строки 172–174

```
173 Возвращает _isValid
```

<a id="sym-767504"></a>

## VdfSchedule::GetNetwork

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/schedule.h, строка 178 · function

```
const VdfNetwork * VdfSchedule::GetNetwork() const
```

AST · строки 178–178

```
178 Возвращает _network
```

<a id="sym-767505"></a>

## VdfSchedule::IsScheduled

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/schedule.h, строка 185 · prototype

```
VDF_API bool VdfSchedule::IsScheduled(const VdfNode & node) const
```

Реализация для этой записи пока не установлена.

<a id="sym-767506"></a>

## VdfSchedule::GetOutputId

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/schedule.h, строка 193 · prototype

```
VDF_API OutputId VdfSchedule::GetOutputId(const VdfOutput & output) const
```

Реализация для этой записи пока не установлена.

<a id="sym-767507"></a>

## VdfSchedule::GetOrCreateOutputId

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/schedule.h, строка 200 · prototype

```
VDF_API OutputId VdfSchedule::GetOrCreateOutputId(const VdfOutput & output)
```

Реализация для этой записи пока не установлена.

<a id="sym-767508"></a>

## VdfSchedule::AddInput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/schedule.h, строка 208 · prototype

```
VDF_API void VdfSchedule::AddInput(const VdfConnection & connection,const VdfMask & mask)
```

Реализация для этой записи пока не установлена.

<a id="sym-767509"></a>

## VdfSchedule::DeduplicateInputs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/schedule.h, строка 218 · prototype

```
VDF_API void VdfSchedule::DeduplicateInputs()
```

Реализация для этой записи пока не установлена.

<a id="sym-767510"></a>

## VdfSchedule::GetNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/schedule.h, строка 224 · prototype

```
VDF_API const VdfNode * VdfSchedule::GetNode(const OutputId & outputId) const
```

Реализация для этой записи пока не установлена.

<a id="sym-767511"></a>

## VdfSchedule::GetOutputIdsBegin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/schedule.h, строка 237 · prototype

```
VDF_API OutputId VdfSchedule::GetOutputIdsBegin(const VdfNode & node) const
```

Реализация для этой записи пока не установлена.

<a id="sym-767512"></a>

## VdfSchedule::GetOutputIdsEnd

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/schedule.h, строка 251 · prototype

```
VDF_API OutputId VdfSchedule::GetOutputIdsEnd(const VdfNode & node) const
```

Реализация для этой записи пока не установлена.

<a id="sym-767513"></a>

## VdfSchedule::GetInputs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/schedule.h, строка 257 · prototype

```
VDF_API InputsRange VdfSchedule::GetInputs(const VdfNode & node) const
```

Реализация для этой записи пока не установлена.

<a id="sym-767514"></a>

## VdfSchedule::IsAffective

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/schedule.h, строка 266 · prototype

```
VDF_API bool VdfSchedule::IsAffective(const OutputId & outputId) const
```

Реализация для этой записи пока не установлена.

<a id="sym-767515"></a>

## VdfSchedule::GetOutput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/schedule.h, строка 279 · prototype

```
VDF_API const VdfOutput * VdfSchedule::GetOutput(const OutputId & outputId) const
```

Реализация для этой записи пока не установлена.

<a id="sym-767516"></a>

## VdfSchedule::GetOutputToClear

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/schedule.h, строка 285 · prototype

```
VDF_API const VdfOutput * VdfSchedule::GetOutputToClear(const VdfNode & node) const
```

Реализация для этой записи пока не установлена.

<a id="sym-767517"></a>

## VdfSchedule::GetRequestMask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/schedule.h, строка 290 · prototype

```
VDF_API const VdfMask & VdfSchedule::GetRequestMask(const OutputId & outputId) const
```

Реализация для этой записи пока не установлена.

<a id="sym-767518"></a>

## VdfSchedule::GetRequestMask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/schedule.h, строка 294 · function

```
const VdfMask & VdfSchedule::GetRequestMask(const VdfScheduleTaskIndex invocationIndex) const
```

Границы Ctags · строки 294–298

```
296 Вызывает TF_DEV_AXIOM(!VdfScheduleTaskIsInvalid(invocationIndex))
297 Возвращает _nodeInvocations[invocationIndex].requestMask
```

<a id="sym-767519"></a>

## VdfSchedule::GetRequestAndAffectsMask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/schedule.h, строка 305 · prototype

```
VDF_API void VdfSchedule::GetRequestAndAffectsMask(const OutputId & outputId,const VdfMask ** requestMask,const VdfMask ** affectsMask) const
```

Реализация для этой записи пока не установлена.

<a id="sym-767520"></a>

## VdfSchedule::GetRequestAndAffectsMask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/schedule.h, строка 313 · function

```
void VdfSchedule::GetRequestAndAffectsMask(const VdfScheduleTaskIndex invocationIndex,const VdfMask ** requestMask,const VdfMask ** affectsMask) const
```

AST · строки 313–320

```
317 Вызывает TF_DEV_AXIOM(!VdfScheduleTaskIsInvalid(invocationIndex))
318 Записывает в *requestMask значение &_nodeInvocations[invocationIndex].requestMask
319 Записывает в *affectsMask значение &_nodeInvocations[invocationIndex].affectsMask
```

<a id="sym-767521"></a>

## VdfSchedule::GetAffectsMask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/schedule.h, строка 325 · prototype

```
VDF_API const VdfMask & VdfSchedule::GetAffectsMask(const OutputId & outputId) const
```

Реализация для этой записи пока не установлена.

<a id="sym-767522"></a>

## VdfSchedule::GetKeepMask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/schedule.h, строка 330 · prototype

```
VDF_API const VdfMask & VdfSchedule::GetKeepMask(const OutputId & outputId) const
```

Реализация для этой записи пока не установлена.

<a id="sym-767523"></a>

## VdfSchedule::GetKeepMask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/schedule.h, строка 334 · function

```
const VdfMask & VdfSchedule::GetKeepMask(const VdfScheduleTaskIndex invocationIndex) const
```

Границы Ctags · строки 334–338

```
336 Вызывает TF_DEV_AXIOM(!VdfScheduleTaskIsInvalid(invocationIndex))
337 Возвращает _nodeInvocations[invocationIndex].keepMask
```

<a id="sym-767524"></a>

## VdfSchedule::GetPassToOutput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/schedule.h, строка 343 · prototype

```
VDF_API const VdfOutput * VdfSchedule::GetPassToOutput(const OutputId & outputId) const
```

Реализация для этой записи пока не установлена.

<a id="sym-767525"></a>

## VdfSchedule::GetFromBufferOutput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/schedule.h, строка 348 · prototype

```
VDF_API const VdfOutput * VdfSchedule::GetFromBufferOutput(const OutputId & outputId) const
```

Реализация для этой записи пока не установлена.

<a id="sym-767526"></a>

## VdfSchedule::HasSMBL

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/schedule.h, строка 353 · function

```
bool VdfSchedule::HasSMBL() const
```

AST · строки 353–355

```
354 Возвращает _hasSMBL
```

<a id="sym-767527"></a>

## VdfSchedule::ForEachScheduledOutput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/schedule.h, строка 363 · prototype

```
VDF_API void VdfSchedule::ForEachScheduledOutput(const VdfNode & node,const VdfScheduledOutputCallback & callback) const
```

Реализация для этой записи пока не установлена.

<a id="sym-767528"></a>

## VdfSchedule::GetNumUniqueInputDependencies

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/schedule.h, строка 371 · function

```
size_t VdfSchedule::GetNumUniqueInputDependencies() const
```

AST · строки 371–373

```
372 Возвращает _numUniqueInputDeps
```

<a id="sym-767529"></a>

## VdfSchedule::GetNumComputeTasks

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/schedule.h, строка 377 · function

```
size_t VdfSchedule::GetNumComputeTasks() const
```

Возвращает результат _computeTasks.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 377–379

```
378 Возвращает _computeTasks.size()
```

<a id="sym-767530"></a>

## VdfSchedule::GetNumInputsTasks

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/schedule.h, строка 383 · function

```
size_t VdfSchedule::GetNumInputsTasks() const
```

Возвращает результат _inputsTasks.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 383–385

```
384 Возвращает _inputsTasks.size()
```

<a id="sym-767531"></a>

## VdfSchedule::GetNumPrepTasks

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/schedule.h, строка 389 · function

```
size_t VdfSchedule::GetNumPrepTasks() const
```

AST · строки 389–391

```
390 Возвращает _numPrepTasks
```

<a id="sym-767532"></a>

## VdfSchedule::GetNumKeepTasks

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/schedule.h, строка 395 · function

```
size_t VdfSchedule::GetNumKeepTasks() const
```

AST · строки 395–397

```
396 Возвращает _numKeepTasks
```

<a id="sym-767533"></a>

## VdfSchedule::GetComputeTaskIds

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/schedule.h, строка 402 · function

```
const TaskIdRange VdfSchedule::GetComputeTaskIds(const VdfNode & node) const
```

AST · строки 402–409

```
403 Объявляет — int scheduleNodeIndex = _GetScheduleNodeIndex(node);
404 Вызывает TF_DEV_AXIOM(scheduleNodeIndex >= 0)
405 Возвращает TaskIdRange( _nodesToComputeTasks[scheduleNodeIndex].taskId, _nodesToComputeTasks[scheduleNodeIndex].taskId + _nodesToComputeTasks[scheduleNodeIndex].taskNum)
```

<a id="sym-767534"></a>

## VdfSchedule::GetComputeTaskIds

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/schedule.h, строка 413 · function

```
TaskIdRange VdfSchedule::GetComputeTaskIds(const VdfScheduleInputDependency & input) const
```

Возвращает результат TaskIdRange с аргументами  input.computeOrKeepTaskId, input.computeOrKeepTaskId + input.computeTaskNum. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 413–418

```
415 Возвращает TaskIdRange( input.computeOrKeepTaskId, input.computeOrKeepTaskId + input.computeTaskNum)
```

<a id="sym-767535"></a>

## VdfSchedule::GetKeepTaskIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/schedule.h, строка 422 · function

```
const VdfScheduleTaskIndex VdfSchedule::GetKeepTaskIndex(const VdfNode & node) const
```

AST · строки 422–427

```
423 Объявляет — int scheduleNodeIndex = _GetScheduleNodeIndex(node);
424 Возвращает scheduleNodeIndex >= 0 ? _nodesToKeepTasks[scheduleNodeIndex] : VdfScheduleTaskInvalid
```

<a id="sym-767536"></a>

## VdfSchedule::GetComputeTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/schedule.h, строка 431 · function

```
const VdfScheduleComputeTask & VdfSchedule::GetComputeTask(const VdfScheduleTaskIndex index) const
```

Границы Ctags · строки 431–435

```
433 Вызывает TF_DEV_AXIOM(index < _computeTasks.size())
434 Возвращает _computeTasks[index]
```

<a id="sym-767537"></a>

## VdfSchedule::GetInputsTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/schedule.h, строка 439 · function

```
const VdfScheduleInputsTask & VdfSchedule::GetInputsTask(const VdfScheduleTaskIndex index) const
```

Границы Ctags · строки 439–443

```
441 Вызывает TF_DEV_AXIOM(index < _inputsTasks.size())
442 Возвращает _inputsTasks[index]
```

<a id="sym-767538"></a>

## VdfSchedule::GetPrereqInputDependencies

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/schedule.h, строка 448 · function

```
InputDependencyRange VdfSchedule::GetPrereqInputDependencies(const VdfScheduleInputsTask & task) const
```

AST · строки 448–453

```
450 Объявляет — std::vector<VdfScheduleInputDependency>::const_iterator begin = _inputDeps.begin() + task.inputDepIndex;
452 Возвращает InputDependencyRange(begin, begin + task.prereqsNum)
```

<a id="sym-767539"></a>

## VdfSchedule::GetOptionalInputDependencies

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/schedule.h, строка 458 · function

```
InputDependencyRange VdfSchedule::GetOptionalInputDependencies(const VdfScheduleInputsTask & task) const
```

AST · строки 458–463

```
460 Объявляет — std::vector<VdfScheduleInputDependency>::const_iterator begin = _inputDeps.begin() + task.inputDepIndex + task.prereqsNum;
462 Возвращает InputDependencyRange(begin, begin + task.optionalsNum)
```

<a id="sym-767540"></a>

## VdfSchedule::GetRequiredInputDependencies

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/schedule.h, строка 468 · function

```
InputDependencyRange VdfSchedule::GetRequiredInputDependencies(const VdfScheduleComputeTask & task) const
```

AST · строки 468–473

```
470 Объявляет — std::vector<VdfScheduleInputDependency>::const_iterator begin = _inputDeps.begin() + task.requiredsIndex;
472 Возвращает InputDependencyRange(begin, begin + task.requiredsNum)
```

<a id="sym-767541"></a>

## VdfSchedule::GetUniqueIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/schedule.h, строка 478 · prototype

```
VDF_API VdfScheduleInputDependencyUniqueIndex VdfSchedule::GetUniqueIndex(const OutputId outputId) const
```

Реализация для этой записи пока не установлена.

<a id="sym-767542"></a>

## VdfSchedule::IsSmallSchedule

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/schedule.h, строка 487 · function

```
bool VdfSchedule::IsSmallSchedule() const
```

AST · строки 487–487

```
487 Возвращает _isSmallSchedule
```

<a id="sym-767543"></a>

## VdfSchedule::SetRequest

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/schedule.h, строка 492 · prototype

```
VDF_API void VdfSchedule::SetRequest(const VdfRequest & request)
```

Реализация для этой записи пока не установлена.

<a id="sym-767544"></a>

## VdfSchedule::GetRequest

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/schedule.h, строка 496 · function

```
const VdfRequest & VdfSchedule::GetRequest() const
```

Границы Ctags · строки 496–496

```
496 Возвращает _request
```

<a id="sym-767545"></a>

## VdfSchedule::GetScheduleNodeVector

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/schedule.h, строка 503 · function

```
ScheduleNodeVector & VdfSchedule::GetScheduleNodeVector()
```

Границы Ctags · строки 503–505

```
504 Возвращает _nodes
```

<a id="sym-767546"></a>

## VdfSchedule::GetScheduleNodeVector

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/schedule.h, строка 507 · function

```
const ScheduleNodeVector & VdfSchedule::GetScheduleNodeVector() const
```

Границы Ctags · строки 507–509

```
508 Возвращает _nodes
```

<a id="sym-767547"></a>

## VdfSchedule::GetScheduleNodeIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/schedule.h, строка 514 · function

```
int VdfSchedule::GetScheduleNodeIndex(const OutputId & outputId) const
```

AST · строки 514–516

```
515 Возвращает outputId._scheduleNodeIndex
```

<a id="sym-767548"></a>

## VdfSchedule::GetScheduledNodeBits

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/schedule.h, строка 521 · function

```
const TfBits & VdfSchedule::GetScheduledNodeBits() const
```

Границы Ctags · строки 521–521

```
521 Возвращает _scheduledNodes
```

<a id="sym-767549"></a>

## VdfSchedule::SetRequestMask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/schedule.h, строка 526 · prototype

```
VDF_API void VdfSchedule::SetRequestMask(const OutputId & outputId,const VdfMask & mask)
```

Реализация для этой записи пока не установлена.

<a id="sym-767550"></a>

## VdfSchedule::SetAffectsMask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/schedule.h, строка 531 · prototype

```
VDF_API void VdfSchedule::SetAffectsMask(const OutputId & outputId,const VdfMask & mask)
```

Реализация для этой записи пока не установлена.

<a id="sym-767551"></a>

## VdfSchedule::SetKeepMask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/schedule.h, строка 536 · prototype

```
VDF_API void VdfSchedule::SetKeepMask(const OutputId & outputId,const VdfMask & mask)
```

Реализация для этой записи пока не установлена.

<a id="sym-767552"></a>

## VdfSchedule::SetPassToOutput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/schedule.h, строка 541 · prototype

```
VDF_API void VdfSchedule::SetPassToOutput(const OutputId & outputId,const VdfOutput * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-767553"></a>

## VdfSchedule::SetFromBufferOutput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/schedule.h, строка 546 · prototype

```
VDF_API void VdfSchedule::SetFromBufferOutput(const OutputId & outputId,const VdfOutput * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-767554"></a>

## VdfSchedule::SetOutputToClear

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/schedule.h, строка 552 · prototype

```
VDF_API void VdfSchedule::SetOutputToClear(const VdfNode & node,const VdfOutput * outputToClear)
```

Реализация для этой записи пока не установлена.

<a id="sym-767555"></a>

## VdfSchedule::InitializeFromNetwork

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/schedule.h, строка 557 · prototype

```
VDF_API void VdfSchedule::InitializeFromNetwork(const VdfNetwork & network)
```

Реализация для этой записи пока не установлена.

<a id="sym-767556"></a>

## VdfSchedule::SetHasSMBL

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/schedule.h, строка 561 · function

```
void VdfSchedule::SetHasSMBL(bool enable)
```

Выполняет присваивание _hasSMBL из enable. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 561–563

```
562 Записывает в _hasSMBL значение enable
```

<a id="sym-767557"></a>

## VdfSchedule::_SetIsValidForNetwork

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/schedule.h, строка 576 · prototype

```
void VdfSchedule::_SetIsValidForNetwork(const VdfNetwork * network)
```

Комментарий исходника

```
The VdfScheduler calls this method to make sure that this schedule
is marked as valid and registered with a particular network.
```

<a id="sym-767558"></a>

## VdfSchedule::_GetScheduleNodeIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/schedule.h, строка 582 · prototype

```
VDF_API int VdfSchedule::_GetScheduleNodeIndex(const VdfNode & node) const
```

Реализация для этой записи пока не установлена.

<a id="sym-767559"></a>

## VdfSchedule::_EnsureNodeInSchedule

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/schedule.h, строка 587 · prototype

```
int VdfSchedule::_EnsureNodeInSchedule(const VdfNode & node)
```

Комментарий исходника

```
Ensures that \p node is in the schedule and returns its scheduleNode
index.
```

<a id="sym-767560"></a>

## VdfScheduleOutput::VdfScheduleOutput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/scheduleNode.h, строка 36 · function

```
VdfScheduleOutput::VdfScheduleOutput(const VdfOutput * o,const VdfMask & m)
```

AST · строки 36–39

```
37 Инициализирует — : output(o), requestMask(m), passToOutput(NULL), fromBufferOutput(NULL), uniqueIndex(VdfScheduleTaskInvalid)
39 Пустое тело функции.
```

<a id="sym-767561"></a>

## VdfScheduleNode::VdfScheduleNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/scheduleNode.h, строка 96 · function

```
VdfScheduleNode::VdfScheduleNode(const VdfNode * n)
```

AST · строки 96–97

```
96 Инициализирует — : node(n), outputToClear(nullptr), affective(false)
97 Пустое тело функции.
```

<a id="sym-767562"></a>

## VdfScheduleNode::GetOutputIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/scheduleNode.h, строка 102 · function

```
int VdfScheduleNode::GetOutputIndex(const VdfOutput * output) const
```

AST · строки 102–110

```
103 Объявляет — size_t size = outputs.size();
104 Цикл — for (size_t i = 0; i < size; ++i)
105   Если (ARCH_LIKELY(outputs[i].output == output))
106     Возвращает i
109 Возвращает -1
```

<a id="sym-767563"></a>

## VdfScheduleTaskIsInvalid

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/scheduleTasks.h, строка 41 · function

```
bool VdfScheduleTaskIsInvalid(uint32_t task)
```

Результат определяет оператор == для левого операнда task и правого операнда VdfScheduleTaskInvalid.

AST · строки 41–43

```
42 Возвращает task == VdfScheduleTaskInvalid
```

<a id="sym-767564"></a>

## VdfScheduler::Schedule

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/scheduler.h, строка 49 · prototype

```
VDF_API void VdfScheduler::Schedule(const VdfRequest & request,VdfSchedule * schedule,bool topologicallySort)
```

Реализация для этой записи пока не установлена.

<a id="sym-767565"></a>

## VdfScheduler::UpdateAffectsMaskForOutput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/scheduler.h, строка 55 · prototype

```
VDF_API bool VdfScheduler::UpdateAffectsMaskForOutput(VdfSchedule * schedule,const VdfOutput & output)
```

Реализация для этой записи пока не установлена.

<a id="sym-767566"></a>

## VdfScheduler::_SetScheduleValid

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/scheduler.h, строка 64 · prototype

```
VDF_API void VdfScheduler::_SetScheduleValid(VdfSchedule * schedule,const VdfNetwork * network)
```

Реализация для этой записи пока не установлена.

<a id="sym-767567"></a>

## VdfScheduler::_InitializeRequestMasks

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/scheduler.h, строка 77 · prototype

```
VDF_API void VdfScheduler::_InitializeRequestMasks(const VdfRequest & request,VdfSchedule * schedule,PoolPriorityVector * poolOutputs)
```

Реализация для этой записи пока не установлена.

<a id="sym-767568"></a>

## VdfScheduler::_MarkSmallSchedule

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/scheduler.h, строка 84 · prototype

```
VDF_API void VdfScheduler::_MarkSmallSchedule(VdfSchedule * schedule)
```

Реализация для этой записи пока не установлена.

<a id="sym-767569"></a>

## VdfScheduler::_ScheduleBufferPasses

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/scheduler.h, строка 93 · prototype

```
VDF_API void VdfScheduler::_ScheduleBufferPasses(const VdfRequest & request,VdfSchedule * schedule)
```

Реализация для этой записи пока не установлена.

<a id="sym-767570"></a>

## VdfScheduler::_ScheduleForPassThroughs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/scheduler.h, строка 107 · prototype

```
VDF_API void VdfScheduler::_ScheduleForPassThroughs(const VdfRequest & request,VdfSchedule * schedule,const PoolPriorityVector & sortedPoolOutputs)
```

Реализация для этой записи пока не установлена.

<a id="sym-767571"></a>

## VdfScheduler::_GenerateTasks

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/scheduler.h, строка 116 · prototype

```
VDF_API void VdfScheduler::_GenerateTasks(VdfSchedule * schedule,const PoolPriorityVector & sortedPoolOutputs)
```

Реализация для этой записи пока не установлена.

<a id="sym-767572"></a>

## VdfScheduler::_ScheduleTaskGraph

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/scheduler.h, строка 124 · prototype

```
VDF_API void VdfScheduler::_ScheduleTaskGraph(VdfSchedule * schedule,const PoolPriorityVector & sortedPoolOutputs)
```

Реализация для этой записи пока не установлена.

<a id="sym-767573"></a>

## VdfScheduler::_ComputeLockMasks

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/scheduler.h, строка 137 · prototype

```
VDF_API void VdfScheduler::_ComputeLockMasks(const VdfRequest & request,VdfSchedule * schedule,const PoolPriorityVector & sortedPoolOutputs)
```

Реализация для этой записи пока не установлена.

<a id="sym-767574"></a>

## VdfScheduler::_ApplyAffectsMasks

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/scheduler.h, строка 145 · prototype

```
VDF_API void VdfScheduler::_ApplyAffectsMasks(VdfSchedule * schedule)
```

Реализация для этой записи пока не установлена.

<a id="sym-767575"></a>

## VdfScheduler::_ApplyAffectsMasksForNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/scheduler.h, строка 156 · prototype

```
VDF_API bool VdfScheduler::_ApplyAffectsMasksForNode(VdfScheduleNode * node)
```

Реализация для этой записи пока не установлена.

<a id="sym-767576"></a>

## VdfScheduler::_UpdateAffectsMaskForInvocation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/scheduler.h, строка 161 · prototype

```
VDF_API void VdfScheduler::_UpdateAffectsMaskForInvocation(VdfSchedule * schedule,VdfScheduleNode * node)
```

Реализация для этой записи пока не установлена.

<a id="sym-767577"></a>

## VdfScheduler::_UpdateAffectsMasksForNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/scheduler.h, строка 168 · prototype

```
VDF_API bool VdfScheduler::_UpdateAffectsMasksForNode(VdfSchedule * schedule,VdfScheduleNode * node)
```

Реализация для этой записи пока не установлена.

<a id="sym-767578"></a>

## VdfScheduler::_UpdateLockMaskForNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/scheduler.h, строка 175 · prototype

```
VDF_API void VdfScheduler::_UpdateLockMaskForNode(VdfSchedule * schedule,VdfScheduleNode * node)
```

Реализация для этой записи пока не установлена.

<a id="sym-767579"></a>

## VdfSimpleExecutor::~VdfSimpleExecutor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/simpleExecutor.h, строка 42 · prototype

```
VDF_API VdfSimpleExecutor::~VdfSimpleExecutor()
```

Реализация для этой записи пока не установлена.

<a id="sym-767580"></a>

## VdfSimpleExecutor::GetFactory

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/simpleExecutor.h, строка 47 · prototype

```
VDF_API const VdfExecutorFactoryBase & VdfSimpleExecutor::GetFactory() const
```

Реализация для этой записи пока не установлена.

<a id="sym-767581"></a>

## VdfSimpleExecutor::_Run

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/simpleExecutor.h, строка 65 · prototype

```
VDF_API void VdfSimpleExecutor::_Run(const VdfSchedule & schedule,const VdfRequest & computeRequest,VdfExecutorErrorLogger * errorLogger)
```

Реализация для этой записи пока не установлена.

<a id="sym-767582"></a>

## VdfSimpleExecutor::_PrepareReadWriteBuffer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/simpleExecutor.h, строка 73 · prototype

```
VDF_API void VdfSimpleExecutor::_PrepareReadWriteBuffer(VdfExecutorBufferData * bufferData,const VdfInput & input,const VdfMask & mask,const VdfSchedule & schedule)
```

Реализация для этой записи пока не установлена.

<a id="sym-767583"></a>

## VdfSMBLData::VdfSMBLData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/smblData.h, строка 35 · prototype

```
VdfSMBLData::VdfSMBLData(const VdfSMBLData &)
```

Явное объявление · строки 35–35

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-767584"></a>

## VdfSMBLData::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/smblData.h, строка 36 · prototype

```
VdfSMBLData & VdfSMBLData::operator =(const VdfSMBLData &)
```

Явное объявление · строки 36–36

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-767585"></a>

## VdfSMBLData::VdfSMBLData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/smblData.h, строка 40 · function

```
VdfSMBLData::VdfSMBLData()
```

AST · строки 40–42

```
40 Инициализирует — : _cache(NULL)
42 Пустое тело функции.
```

<a id="sym-767586"></a>

## VdfSMBLData::~VdfSMBLData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/smblData.h, строка 45 · prototype

```
VDF_API VdfSMBLData::~VdfSMBLData()
```

Реализация для этой записи пока не установлена.

<a id="sym-767587"></a>

## VdfSMBLData::InvalidateCacheMask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/smblData.h, строка 57 · prototype

```
VdfMask VdfSMBLData::InvalidateCacheMask(const VdfMask & cacheMask,const VdfMask & invalidationMask)
```

[Разбор связанной реализации](symbols-0768.md#sym-767602)

Комментарий исходника

```
Invalidates the executor \p cacheMask given an \p invalidationMask.
Returns the \p cacheMask with the bits in the \p invalidationMask
removed.
This is a memoized computation.
```

<a id="sym-767588"></a>

## VdfSMBLData::ExtendLockedCacheMask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/smblData.h, строка 65 · function

```
void VdfSMBLData::ExtendLockedCacheMask(VdfMask * lockedCacheMask,const VdfMask & cacheMask)
```

AST · строки 65–69

```
68 Записывает в *lockedCacheMask значение _cachedExtend(*lockedCacheMask, cacheMask)
```

<a id="sym-767589"></a>

## VdfSMBLData::RemoveUncachedMask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/smblData.h, строка 77 · prototype

```
void VdfSMBLData::RemoveUncachedMask(VdfMask * lockedCacheMask,const VdfMask & cacheMask,const VdfMask & keepMask)
```

[Разбор связанной реализации](symbols-0768.md#sym-767603)

Комментарий исходника

```
Make sure that all the bits in the keepMask are provided by the
cacheMask. Any data bits that are not provided by the cacheMask should
not be contained in the lockedCacheMask, so remove them from the
lockedCacheMask. This makes it so that nodes, which must provide data
to be kept at the output, do not become un-affective.
```

<a id="sym-767590"></a>

## VdfSMBLData::ComputeAffectiveness

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/smblData.h, строка 87 · function

```
bool VdfSMBLData::ComputeAffectiveness(const VdfMask & lockedCacheMask,const VdfMask & affectsMask)
```

AST · строки 87–91

```
90 Возвращает !_cachedAffective(lockedCacheMask, affectsMask)
```

<a id="sym-767591"></a>

## VdfSMBLData::Retain

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/smblData.h, строка 107 · prototype

```
VdfVector * VdfSMBLData::Retain(const VdfOutputSpec & spec,VdfVector * cache,const VdfMask & cacheMask)
```

[Разбор связанной реализации](symbols-0768.md#sym-767604)

Комментарий исходника

```
Locally retains the passed in \p cache with the given \p cacheMask.
This method returns a pointer to a (new) cache, which the client is now
free to use.
Consequently, this method passes the ownership of the \p cache pointer
to this object, while giving up the ownership of the returned vector.
This is to avoid a copy of the underlying data.
```

<a id="sym-767592"></a>

## VdfSMBLData::Release

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/smblData.h, строка 117 · function

```
void VdfSMBLData::Release()
```

AST · строки 117–121

```
118 Если (!_cacheMask.IsEmpty())
119   Записывает в _cacheMask значение VdfMask()
```

<a id="sym-767593"></a>

## VdfSMBLData::Clear

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/smblData.h, строка 126 · prototype

```
VDF_API void VdfSMBLData::Clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-767594"></a>

## VdfSMBLData::GetCache

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/smblData.h, строка 130 · function

```
VdfVector * VdfSMBLData::GetCache() const
```

AST · строки 130–132

```
131 Возвращает _cache
```

<a id="sym-767595"></a>

## VdfSMBLData::GetCacheMask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/smblData.h, строка 136 · function

```
const VdfMask & VdfSMBLData::GetCacheMask() const
```

Границы Ctags · строки 136–138

```
137 Возвращает _cacheMask
```

<a id="sym-767596"></a>

## VdfSMBLData::HasCache

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/smblData.h, строка 143 · function

```
bool VdfSMBLData::HasCache() const
```

AST · строки 143–145

```
144 Возвращает _cache && !_cacheMask.IsEmpty()
```

<a id="sym-767597"></a>

## VdfSMBLData::_MaskOpMemoizer::_MaskOpMemoizer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/smblData.h, строка 162 · function

```
VdfSMBLData::_MaskOpMemoizer::_MaskOpMemoizer()
```

AST · строки 162–165

```
162 Инициализирует — : // Initialize the default result to avoid correctness problems _result(OP()(_opA, _opB))
165 Пустое тело функции.
```

<a id="sym-767598"></a>

## VdfSMBLData::_MaskOpMemoizer::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/smblData.h, строка 168 · function

```
VdfByValueOrConstRef<R> VdfSMBLData::_MaskOpMemoizer::operator ()(const VdfMask & opA,const VdfMask & opB)
```

AST · строки 168–178

```
170 Если (_opA != opA || _opB != opB)
171   Записывает в _opA значение opA
172   Записывает в _opB значение opB
173   Записывает в _result значение OP()(opA, opB)
177 Возвращает _result
```

<a id="sym-767599"></a>

## VdfSMBLData::_MaskSubtract::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/smblData.h, строка 194 · function

```
VdfMask VdfSMBLData::_MaskSubtract::operator ()(const VdfMask & lhs,const VdfMask & rhs) const
```

AST · строки 194–196

```
195 Возвращает lhs - rhs
```

<a id="sym-767600"></a>

## VdfSMBLData::_MaskSetOrAppend::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/smblData.h, строка 201 · function

```
VdfMask VdfSMBLData::_MaskSetOrAppend::operator ()(const VdfMask & lhs,const VdfMask & rhs) const
```

AST · строки 201–205

```
202 Объявляет — VdfMask res(lhs);
203 Вызывает res.SetOrAppend(rhs)
204 Возвращает res
```

<a id="sym-767601"></a>

## VdfSMBLData::_MaskContains::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/smblData.h, строка 210 · function

```
bool VdfSMBLData::_MaskContains::operator ()(const VdfMask & lhs,const VdfMask & rhs) const
```

Возвращает результат lhs.Contains с аргументами rhs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 210–212

```
211 Возвращает lhs.Contains(rhs)
```

<a id="sym-767602"></a>

## VdfSMBLData::InvalidateCacheMask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/smblData.h, строка 240 · function

```
VdfMask VdfSMBLData::InvalidateCacheMask(const VdfMask & cacheMask,const VdfMask & invalidationMask)
```

AST · строки 240–247

```
244 Возвращает cacheMask.IsEmpty() ? cacheMask : _cachedInvalidate(cacheMask, invalidationMask)
```

<a id="sym-767603"></a>

## VdfSMBLData::RemoveUncachedMask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/smblData.h, строка 250 · function

```
void VdfSMBLData::RemoveUncachedMask(VdfMask * lockedCacheMask,const VdfMask & cacheMask,const VdfMask & keepMask)
```

AST · строки 250–265

```
258 Объявляет — const VdfMask &uncached = cacheMask.IsEmpty() ? keepMask : _cachedRequiredMask(keepMask, cacheMask);
264 Записывает в *lockedCacheMask значение _cachedRequiredLockedCache(*lockedCacheMask, uncached)
```

<a id="sym-767604"></a>

## VdfSMBLData::Retain

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/smblData.h, строка 268 · function

```
VdfVector * VdfSMBLData::Retain(const VdfOutputSpec & spec,VdfVector * cache,const VdfMask & cacheMask)
```

AST · строки 268–288

```
275 Если (!_cache)
276   Записывает в _cache значение spec.AllocateCache()
280 Объявляет — VdfVector *freeCache = _cache;
283 Записывает в _cache значение cache
284 Записывает в _cacheMask значение cacheMask
287 Возвращает freeCache
```

<a id="sym-767605"></a>

## VdfSparseInputPathFinder::Traverse

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/sparseInputPathFinder.h, строка 66 · prototype

```
VDF_API void VdfSparseInputPathFinder::Traverse(const VdfMaskedOutput & start,const VdfMaskedOutput & target,InputCallback inputCallback,std::vector<VdfConnectionConstVector> * paths)
```

Реализация для этой записи пока не установлена.

<a id="sym-767606"></a>

## VdfSparseInputPathFinder::FindAllCyclePaths

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/sparseInputPathFinder.h, строка 79 · prototype

```
VDF_API void VdfSparseInputPathFinder::FindAllCyclePaths(const VdfMaskedOutput & start,InputCallback inputCallback,std::vector<VdfConnectionConstVector> * paths)
```

Реализация для этой записи пока не установлена.

<a id="sym-767607"></a>

## VdfSparseInputPathFinder::VdfSparseInputPathFinder

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/sparseInputPathFinder.h, строка 88 · prototype

```
VdfSparseInputPathFinder::VdfSparseInputPathFinder(const VdfMaskedOutput & start,const VdfMaskedOutput & target,InputCallback inputCallback,std::vector<VdfConnectionConstVector> * paths)
```

Реализация для этой записи пока не установлена.

<a id="sym-767608"></a>

## VdfSparseInputPathFinder::_PathSegment::_PathSegment

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/sparseInputPathFinder.h, строка 97 · function

```
VdfSparseInputPathFinder::_PathSegment::_PathSegment()
```

AST · строки 97–98

```
98 Инициализирует — : id(0), len(0)
98 Пустое тело функции.
```

<a id="sym-767609"></a>

## VdfSparseInputPathFinder::_PathSegment::_PathSegment

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/sparseInputPathFinder.h, строка 100 · function

```
VdfSparseInputPathFinder::_PathSegment::_PathSegment(unsigned int id,unsigned int len)
```

AST · строки 100–101

```
101 Инициализирует — : id(id), len(len)
101 Пустое тело функции.
```

<a id="sym-767610"></a>

## VdfSparseInputPathFinder::_PathSegment::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/sparseInputPathFinder.h, строка 104 · function

```
bool VdfSparseInputPathFinder::_PathSegment::operator ==(const _PathSegment & rhs) const
```

AST · строки 104–106

```
105 Возвращает id == rhs.id && len == rhs.len
```

<a id="sym-767611"></a>

## VdfSparseInputPathFinder::_PathSegment::GetAsString

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/sparseInputPathFinder.h, строка 108 · function

```
std::string VdfSparseInputPathFinder::_PathSegment::GetAsString() const
```

Возвращает результат TfStringPrintf с аргументами "{#%u / %u}", id, len. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–110

```
109 Возвращает TfStringPrintf("{#%u / %u}", id, len)
```

<a id="sym-767612"></a>

## VdfSparseInputPathFinder::_StackFrame::_StackFrame

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/sparseInputPathFinder.h, строка 119 · function

```
VdfSparseInputPathFinder::_StackFrame::_StackFrame(const VdfMaskedOutput & maskedOutput,const _PathSegment & segment)
```

AST · строки 119–123

```
122 Инициализирует — : _PathSegment(segment), maskedOutput(maskedOutput)
123 Пустое тело функции.
```

<a id="sym-767613"></a>

## VdfSparseInputPathFinder::_PotentialResult::_PotentialResult

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/sparseInputPathFinder.h, строка 140 · function

```
VdfSparseInputPathFinder::_PotentialResult::_PotentialResult(const _PathSegment & ending,const _PathSegment & encountered)
```

AST · строки 140–143

```
142 Инициализирует — : ending(ending), encountered(encountered)
143 Пустое тело функции.
```

<a id="sym-767614"></a>

## VdfSparseInputPathFinder::_PotentialResult::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/sparseInputPathFinder.h, строка 146 · function

```
bool VdfSparseInputPathFinder::_PotentialResult::operator ==(const _PotentialResult & rhs) const
```

AST · строки 146–148

```
147 Возвращает ending == rhs.ending && encountered == rhs.encountered
```

<a id="sym-767615"></a>

## VdfSparseInputPathFinder::_PotentialResult::HashFunctor::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/sparseInputPathFinder.h, строка 152 · function

```
size_t VdfSparseInputPathFinder::_PotentialResult::HashFunctor::operator ()(const _PotentialResult & p) const
```

Возвращает результат TfHash::Combine с аргументами  p.ending.id, p.ending.len, p.encountered.id, p.encountered.len. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 152–158

```
153 Возвращает TfHash::Combine( p.ending.id, p.ending.len, p.encountered.id, p.encountered.len)
```

<a id="sym-767616"></a>

## VdfSparseInputPathFinder::_TraverseFrame

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/sparseInputPathFinder.h, строка 206 · prototype

```
void VdfSparseInputPathFinder::_TraverseFrame(const _StackFrame & frame,bool isStartFrame)
```

Комментарий исходника

```
Helper to traverse a frame.
```

<a id="sym-767617"></a>

## VdfSparseInputPathFinder::_TraverseSeenConnection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/sparseInputPathFinder.h, строка 209 · prototype

```
void VdfSparseInputPathFinder::_TraverseSeenConnection(const _PathSegment & ending,const _PathSegment & encountered)
```

Комментарий исходника

```
Helper for _TraverseOutput.
```

<a id="sym-767618"></a>

## VdfSparseInputPathFinder::_BuildFullPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/sparseInputPathFinder.h, строка 213 · prototype

```
VdfConnectionConstVector VdfSparseInputPathFinder::_BuildFullPath(const _PathSegment & end,const _PathSegment * start) const
```

Комментарий исходника

```
Helper to build the full path from pathId (including all parent paths).
```

<a id="sym-767619"></a>

## VdfSparseInputPathFinder::_FinalizePendingResults

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/sparseInputPathFinder.h, строка 217 · prototype

```
void VdfSparseInputPathFinder::_FinalizePendingResults(std::vector<VdfConnectionConstVector> * paths) const
```

Комментарий исходника

```
Helper to finalize pending results.
```

<a id="sym-767620"></a>

## VdfSparseInputPathFinder::_AppendChildPathsToWorkingSet

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/sparseInputPathFinder.h, строка 221 · prototype

```
void VdfSparseInputPathFinder::_AppendChildPathsToWorkingSet(std::set<unsigned int> * pathToLookup,unsigned int pathId,const _PathSegment & encounteredSegment,unsigned int joiningPathId) const
```

Комментарий исходника

```
Helper to _FinalizePendingResults().
```

<a id="sym-767621"></a>

## VdfSparseInputTraverser::Traverse

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/sparseInputTraverser.h, строка 86 · prototype

```
VDF_API void VdfSparseInputTraverser::Traverse(const VdfMaskedOutputVector & outputs,const NodeCallback & nodeCallback,CallbackMode callbackMode=CallbackModeAllNodes)
```

Реализация для этой записи пока не установлена.

<a id="sym-767622"></a>

## VdfSparseInputTraverser::TraverseWithConnectionCallback

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/sparseInputTraverser.h, строка 111 · prototype

```
VDF_API void VdfSparseInputTraverser::TraverseWithConnectionCallback(const VdfMaskedOutputVector & outputs,const ConnectionCallback & connectionCallback)
```

Реализация для этой записи пока не установлена.

<a id="sym-767623"></a>

## VdfSparseInputTraverser::TraverseWithPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/sparseInputTraverser.h, строка 161 · prototype

```
VDF_API void VdfSparseInputTraverser::TraverseWithPath(const VdfMaskedOutputVector & outputs,const NodePathCallback & nodePathCallback,const ConnectionPathCallback & connectionPathCallback,CallbackMode callbackMode=CallbackModeAllNodes)
```

Реализация для этой записи пока не установлена.

<a id="sym-767624"></a>

## VdfSparseInputTraverser::_InitTraversal

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/sparseInputTraverser.h, строка 195 · prototype

```
void VdfSparseInputTraverser::_InitTraversal(const VdfMaskedOutputVector & outputs,_TraversalState * state,const CallbackMode callbackMode=CallbackModeAllNodes)
```

Комментарий исходника

```
Helper to initialize a traversal.
```

<a id="sym-767625"></a>

## VdfSparseInputTraverser::_TraverseOutput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/sparseInputTraverser.h, строка 201 · prototype

```
void VdfSparseInputTraverser::_TraverseOutput(_TraversalState * state,const _StackFrame & frame,const CallbackMode callbackMode)
```

Комментарий исходника

```
Helper to traverse an output.
```

<a id="sym-767626"></a>

## VdfSparseInputTraverser::_NodePathCallbackAdapter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/sparseInputTraverser.h, строка 213 · function

```
bool VdfSparseInputTraverser::_NodePathCallbackAdapter(const NodeCallback & nodeCallback,const VdfNode & node,const VdfObjectPtrVector &)
```

Возвращает результат nodeCallback с аргументами node. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 213–219

```
218 Возвращает nodeCallback(node)
```

<a id="sym-767627"></a>

## VdfSparseInputTraverser::_ConnectionPathCallbackAdapter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/sparseInputTraverser.h, строка 224 · function

```
bool VdfSparseInputTraverser::_ConnectionPathCallbackAdapter(const ConnectionCallback & connectionCallback,const VdfConnection & connection,const VdfMask & dependencyMask,const VdfObjectPtrVector &)
```

Возвращает результат connectionCallback с аргументами connection, dependencyMask. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 224–231

```
230 Возвращает connectionCallback(connection, dependencyMask)
```

<a id="sym-767628"></a>

## VdfSparseOutputTraverser::VdfSparseOutputTraverser

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/sparseOutputTraverser.h, строка 63 · prototype

```
VDF_API VdfSparseOutputTraverser::VdfSparseOutputTraverser(bool enableCaching=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-767629"></a>

## VdfSparseOutputTraverser::Traverse

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/sparseOutputTraverser.h, строка 96 · prototype

```
VDF_API void VdfSparseOutputTraverser::Traverse(const VdfMaskedOutputVector & outputs,const OutputCallback & outputCallback,const VdfNodeCallback & nodeCallback)
```

Реализация для этой записи пока не установлена.

<a id="sym-767630"></a>

## VdfSparseOutputTraverser::TraverseWithCaching

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/sparseOutputTraverser.h, строка 109 · prototype

```
VDF_API void VdfSparseOutputTraverser::TraverseWithCaching(const VdfMaskedOutputVector & outputs,const OutputCallback & outputCallback,const VdfNodeCallback & nodeCallback)
```

Реализация для этой записи пока не установлена.

<a id="sym-767631"></a>

## VdfSparseOutputTraverser::InvalidateAll

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/sparseOutputTraverser.h, строка 122 · prototype

```
VDF_API void VdfSparseOutputTraverser::InvalidateAll()
```

Реализация для этой записи пока не установлена.

<a id="sym-767632"></a>

## VdfSparseOutputTraverser::_GetOrCreateCacheEntry

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/sparseOutputTraverser.h, строка 142 · prototype

```
_Cache * VdfSparseOutputTraverser::_GetOrCreateCacheEntry(const VdfMaskedOutputVector & sortedOutputs)
```

Комментарий исходника

```
Returns a new or existing cache entry keyed off of the sorted request.
This method will also enforce the eviction policy.
```

<a id="sym-767633"></a>

## VdfSparseVectorizedInputTraverser::Traverse

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/sparseVectorizedInputTraverser.h, строка 91 · prototype

```
VDF_API void VdfSparseVectorizedInputTraverser::Traverse(const VdfMaskedOutputVector & sharedMaskedOutputs,const NodeCallback & nodeCallback,CallbackMode callbackMode)
```

Реализация для этой записи пока не установлена.

<a id="sym-767634"></a>

## VdfSparseVectorizedInputTraverser::TraverseWithConnectionCallback

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/sparseVectorizedInputTraverser.h, строка 118 · prototype

```
VDF_API void VdfSparseVectorizedInputTraverser::TraverseWithConnectionCallback(const VdfMaskedOutputVector & sharedMaskedOutputs,const ConnectionCallback & connectionCallback)
```

Реализация для этой записи пока не установлена.

<a id="sym-767635"></a>

## VdfSparseVectorizedInputTraverser::_MasksToRequestsMap::_MasksToRequestsMap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/sparseVectorizedInputTraverser.h, строка 138 · function

```
VdfSparseVectorizedInputTraverser::_MasksToRequestsMap::_MasksToRequestsMap(size_t numRequests=0)
```

AST · строки 138–139

```
139 Инициализирует — : _numRequests(numRequests)
139 Пустое тело функции.
```

<a id="sym-767636"></a>

## VdfSparseVectorizedInputTraverser::_MasksToRequestsMap::_MasksToRequestsMap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/sparseVectorizedInputTraverser.h, строка 142 · function

```
VdfSparseVectorizedInputTraverser::_MasksToRequestsMap::_MasksToRequestsMap(const VdfMask & mask,const TfBits & requestBits)
```

AST · строки 142–145

```
143 Инициализирует — : _numRequests(requestBits.GetSize())
144 Записывает в _maskToRequestBitsMap[mask] значение requestBits
```

<a id="sym-767637"></a>

## VdfSparseVectorizedInputTraverser::_MasksToRequestsMap::AddMask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/sparseVectorizedInputTraverser.h, строка 148 · function

```
void VdfSparseVectorizedInputTraverser::_MasksToRequestsMap::AddMask(const VdfMask & mask,size_t requestIndex)
```

AST · строки 148–162

```
150 Объявляет — static TfBits empty;
152 Объявляет — std::pair<_MaskToRequestBitsMap::iterator, bool> res = _maskToRequestBitsMap.insert(std::make_pair(mask, empty));
155 Если (res.second)
156   Вызывает res.first->second.Resize(_numRequests)
157   Вызывает res.first->second.ClearAll()
160 Вызывает TF_VERIFY(!res.first->second.IsSet(requestIndex))
161 Вызывает res.first->second.Set(requestIndex)
```

<a id="sym-767638"></a>

## VdfSparseVectorizedInputTraverser::_MasksToRequestsMap::AddMask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/sparseVectorizedInputTraverser.h, строка 165 · function

```
void VdfSparseVectorizedInputTraverser::_MasksToRequestsMap::AddMask(const VdfMask & mask,const TfBits & requestBits)
```

AST · строки 165–175

```
167 Объявляет — std::pair<_MaskToRequestBitsMap::iterator, bool> res = _maskToRequestBitsMap.insert(std::make_pair(mask, requestBits));
173 Если (!res.second)
174   Обновляет res.first->second операцией |= с requestBits
```

<a id="sym-767639"></a>

## VdfSparseVectorizedInputTraverser::_MasksToRequestsMap::begin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/sparseVectorizedInputTraverser.h, строка 180 · function

```
const_iterator VdfSparseVectorizedInputTraverser::_MasksToRequestsMap::begin() const
```

Возвращает результат _maskToRequestBitsMap.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 180–182

```
181 Возвращает _maskToRequestBitsMap.begin()
```

<a id="sym-767640"></a>

## VdfSparseVectorizedInputTraverser::_MasksToRequestsMap::end

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/sparseVectorizedInputTraverser.h, строка 184 · function

```
const_iterator VdfSparseVectorizedInputTraverser::_MasksToRequestsMap::end() const
```

Возвращает результат _maskToRequestBitsMap.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 184–186

```
185 Возвращает _maskToRequestBitsMap.end()
```

<a id="sym-767641"></a>

## VdfSparseVectorizedInputTraverser::_MasksToRequestsMap::GetRequestBits

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/sparseVectorizedInputTraverser.h, строка 190 · prototype

```
const TfBits * VdfSparseVectorizedInputTraverser::_MasksToRequestsMap::GetRequestBits(const VdfMask & mask) const
```

Комментарий исходника

```
Returns the request bits for \p mask.  Note that mask doesn't need
to be an exact match.
```

<a id="sym-767642"></a>

## VdfSparseVectorizedInputTraverser::_Traverse

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/sparseVectorizedInputTraverser.h, строка 200 · prototype

```
void VdfSparseVectorizedInputTraverser::_Traverse(const VdfMaskedOutputVector & sharedMaskedOutputs)
```

Комментарий исходника

```
Helper to kick off the traversal.
```

<a id="sym-767643"></a>

## VdfSparseVectorizedInputTraverser::_TraverseOutput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/sparseVectorizedInputTraverser.h, строка 203 · prototype

```
void VdfSparseVectorizedInputTraverser::_TraverseOutput(const VdfOutput * output,const _MasksToRequestsMap & masks)
```

Комментарий исходника

```
Helper to traverse an output.
```

<a id="sym-767644"></a>

## VdfSparseVectorizedOutputTraverser::Traverse

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/sparseVectorizedOutputTraverser.h, строка 54 · prototype

```
VDF_API void VdfSparseVectorizedOutputTraverser::Traverse(const VdfMaskedOutputVector & outputs,const NodeCallback & callback)
```

Реализация для этой записи пока не установлена.

<a id="sym-767645"></a>

## VdfSparseVectorizedOutputTraverser::Invalidate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/sparseVectorizedOutputTraverser.h, строка 61 · prototype

```
VDF_API void VdfSparseVectorizedOutputTraverser::Invalidate()
```

Реализация для этой записи пока не установлена.

<a id="sym-767646"></a>

## VdfSparseVectorizedOutputTraverser::_Visit

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/sparseVectorizedOutputTraverser.h, строка 99 · prototype

```
bool VdfSparseVectorizedOutputTraverser::_Visit(const _OutputAndMask & outputAndMask,_VisitedOutputs * visitedOutputs)
```

Комментарий исходника

```
Returns true if the output should be visited and false if it already has
been visited with the given mask.
```

<a id="sym-767647"></a>

## VdfSparseVectorizedOutputTraverser::_Traverse

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/sparseVectorizedOutputTraverser.h, строка 104 · prototype

```
void VdfSparseVectorizedOutputTraverser::_Traverse(size_t index,const VdfMaskedOutput & maskedOutput,const NodeCallback & callback)
```

Комментарий исходника

```
Start a new traversal at the given output.
```

<a id="sym-767648"></a>

## VdfSparseVectorizedOutputTraverser::_TraverseOutput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/sparseVectorizedOutputTraverser.h, строка 110 · prototype

```
void VdfSparseVectorizedOutputTraverser::_TraverseOutput(size_t index,const _OutputAndMask & outputAndMask,const NodeCallback & callback,_OutputStack * stack,_PoolQueue * queue)
```

Комментарий исходника

```
Visits a single output.
```

<a id="sym-767649"></a>

## VdfSparseVectorizedOutputTraverser::_QueuePoolOutput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/sparseVectorizedOutputTraverser.h, строка 118 · prototype

```
void VdfSparseVectorizedOutputTraverser::_QueuePoolOutput(const VdfPoolChainIndex & poolChainIndex,const _OutputAndMask & outputAndMask,_PoolQueue * queue)
```

Комментарий исходника

```
Queue a pool output.
```

<a id="sym-767650"></a>

## VdfSparseVectorizedOutputTraverser::_TakePoolShortcut

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/sparseVectorizedOutputTraverser.h, строка 124 · prototype

```
bool VdfSparseVectorizedOutputTraverser::_TakePoolShortcut(const _OutputAndMask & outputAndMask,_PoolQueue * queue)
```

Комментарий исходника

```
Take a shortcut through the pool, if possible.
```

<a id="sym-767651"></a>

## VdfSparseVectorizedOutputTraverser::_GetDependencies

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/sparseVectorizedOutputTraverser.h, строка 130 · prototype

```
const _Dependencies & VdfSparseVectorizedOutputTraverser::_GetDependencies(const _OutputAndMask & outputAndMask)
```

Комментарий исходника

```
Retrieves the dependencies for a single output, if cached, or computes
dependencies of uncached.
```

<a id="sym-767652"></a>

## VdfSparseVectorizedOutputTraverser::_ComputeDependencies

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/sparseVectorizedOutputTraverser.h, строка 134 · prototype

```
void VdfSparseVectorizedOutputTraverser::_ComputeDependencies(const _OutputAndMask & outputAndMask,_Dependencies * dependencies)
```

Комментарий исходника

```
Computes the dependencies for a single output.
```

<a id="sym-767653"></a>

## VdfSpeculationExecutor::VdfSpeculationExecutor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/speculationExecutor.h, строка 61 · prototype

```
VdfSpeculationExecutor::VdfSpeculationExecutor(const VdfSpeculationNode * speculationNode,const VdfExecutorInterface * parentExecutor)
```

[Разбор связанной реализации](symbols-0768.md#sym-767661)

Комментарий исходника

```
Constructs a speculation executor that was initiated from
\p speculationNode while being computed by \p parentExecutor.
```

<a id="sym-767654"></a>

## VdfSpeculationExecutor::VdfSpeculationExecutor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/speculationExecutor.h, строка 68 · function

```
VdfSpeculationExecutor::VdfSpeculationExecutor(const VdfExecutorInterface * parentExecutor)
```

AST · строки 68–71

```
69 Инициализирует — : VdfSpeculationExecutor(nullptr, parentExecutor)
71 Пустое тело функции.
```

<a id="sym-767655"></a>

## VdfSpeculationExecutor::~VdfSpeculationExecutor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/speculationExecutor.h, строка 75 · function

```
VdfSpeculationExecutor::~VdfSpeculationExecutor()
```

AST · строки 75–75

```
75 Пустое тело функции.
```

<a id="sym-767656"></a>

## VdfSpeculationExecutor::SetOutputValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/speculationExecutor.h, строка 79 · prototype

```
void VdfSpeculationExecutor::SetOutputValue(const VdfOutput & output,const VdfVector & value,const VdfMask & mask)
```

[Разбор связанной реализации](symbols-0768.md#sym-767662)

Комментарий исходника

```
Set the cached value for a given \p output.
```

<a id="sym-767657"></a>

## VdfSpeculationExecutor::TakeOutputValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/speculationExecutor.h, строка 86 · prototype

```
bool VdfSpeculationExecutor::TakeOutputValue(const VdfOutput & output,VdfVector * value,const VdfMask & mask)
```

[Разбор связанной реализации](symbols-0768.md#sym-767663)

Комментарий исходника

```
Transfers ownership of \p value to the given \p output.
```

<a id="sym-767658"></a>

## VdfSpeculationExecutor::GetFactory

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/speculationExecutor.h, строка 93 · function

```
const VdfExecutorFactoryBase & VdfSpeculationExecutor::GetFactory() const
```

Границы Ctags · строки 93–95

```
94 Возвращает _factory
```

<a id="sym-767659"></a>

## VdfSpeculationExecutor::_Run

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/speculationExecutor.h, строка 101 · prototype

```
void VdfSpeculationExecutor::_Run(const VdfSchedule & schedule,const VdfRequest & computeRequest,VdfExecutorErrorLogger * errorLogger)
```

[Разбор связанной реализации](symbols-0768.md#sym-767664)

Комментарий исходника

```
Run this executor with the given \p schedule and \p request.
```

<a id="sym-767660"></a>

## VdfSpeculationExecutor::_TouchOutput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/speculationExecutor.h, строка 111 · function

```
void VdfSpeculationExecutor::_TouchOutput(const VdfOutput & output) const
```

AST · строки 111–113

```
112 Вызывает Base::GetNonSpeculationParentExecutor()->_TouchOutput(output)
```

<a id="sym-767661"></a>

## VdfSpeculationExecutor::VdfSpeculationExecutor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/speculationExecutor.h, строка 134 · function

```
VdfSpeculationExecutor::VdfSpeculationExecutor(const VdfSpeculationNode * speculationNode,const VdfExecutorInterface * parentExecutor)
```

AST · строки 134–157

```
136 Инициализирует — : Base(parentExecutor), _engine(*this, &this->_dataManager)
141 Вызывает Base::_SetSpeculationNode(speculationNode)
146 Объявляет — VdfExecutionStats *stats = parentExecutor->GetExecutionStats();
147 Объявляет — VdfExecutionStats *subStats = stats && speculationNode ? stats->AddSubStat(&speculationNode->GetNetwork(), speculationNode) : stats;
150 Вызывает Base::SetExecutionStats(subStats)
156 Вызывает Base::SetInterruptionFlag(parentExecutor->GetInterruptionFlag())
```

<a id="sym-767662"></a>

## VdfSpeculationExecutor::SetOutputValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/speculationExecutor.h, строка 161 · function

```
void VdfSpeculationExecutor::SetOutputValue(const VdfOutput & output,const VdfVector & value,const VdfMask & mask)
```

AST · строки 161–171

```
167 Вызывает Base::SetOutputValue(output, value, mask)
170 Вызывает _TouchOutput(output)
```

<a id="sym-767663"></a>

## VdfSpeculationExecutor::TakeOutputValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/speculationExecutor.h, строка 175 · function

```
bool VdfSpeculationExecutor::TakeOutputValue(const VdfOutput & output,VdfVector * value,const VdfMask & mask)
```

AST · строки 175–187

```
181 Объявляет — const bool success = Base::TakeOutputValue(output, value, mask);
184 Вызывает _TouchOutput(output)
186 Возвращает success
```

<a id="sym-767664"></a>

## VdfSpeculationExecutor::_Run

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/speculationExecutor.h, строка 191 · function

```
void VdfSpeculationExecutor::_Run(const VdfSchedule & schedule,const VdfRequest & computeRequest,VdfExecutorErrorLogger * errorLogger)
```

AST · строки 191–211

```
196 Вызывает TRACE_FUNCTION()
198 Вызывает TF_VERIFY(Base::GetParentExecutor())
207 Вызывает WorkWithScopedParallelism( [&engine = _engine, &schedule, &computeRequest, errorLogger]() { engine.RunSchedule(schedule, computeRequest, errorLogger); })
```

<a id="sym-767665"></a>

## VdfSpeculationExecutor::_Run::__anon591bcbed0102

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/speculationExecutor.h, строка 208 · function

```
VdfSpeculationExecutor::_Run::__anon591bcbed0102()
```

Лямбда AST · строки 208–210

```
208 Захват лямбды — [&engine = _engine, &schedule, &computeRequest, errorLogger]
209 Вызывает engine.RunSchedule(schedule, computeRequest, errorLogger)
```

<a id="sym-767666"></a>

## VdfSpeculationExecutorBase::~VdfSpeculationExecutorBase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/speculationExecutorBase.h, строка 32 · prototype

```
VDF_API VdfSpeculationExecutorBase::~VdfSpeculationExecutorBase()
```

Реализация для этой записи пока не установлена.

<a id="sym-767667"></a>

## VdfSpeculationExecutorBase::IsSpeculatingNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/speculationExecutorBase.h, строка 37 · prototype

```
bool VdfSpeculationExecutorBase::IsSpeculatingNode(const VdfNode * node) const
```

[Разбор связанной реализации](symbols-0768.md#sym-767671)

Комментарий исходника

```
Returns true if the given node is a not that this executor (or any
one of its parents) is speculating about
```

<a id="sym-767668"></a>

## VdfSpeculationExecutorBase::GetNonSpeculationParentExecutor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/speculationExecutorBase.h, строка 42 · function

```
const VdfExecutorInterface * VdfSpeculationExecutorBase::GetNonSpeculationParentExecutor() const
```

AST · строки 42–44

```
43 Возвращает _parentNonSpeculationExecutor
```

<a id="sym-767669"></a>

## VdfSpeculationExecutorBase::VdfSpeculationExecutorBase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/speculationExecutorBase.h, строка 51 · prototype

```
VDF_API VdfSpeculationExecutorBase::VdfSpeculationExecutorBase(const VdfExecutorInterface * parentExecutor)
```

Реализация для этой записи пока не установлена.

<a id="sym-767670"></a>

## VdfSpeculationExecutorBase::_SetSpeculationNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/speculationExecutorBase.h, строка 56 · function

```
void VdfSpeculationExecutorBase::_SetSpeculationNode(const VdfNode * speculationNode)
```

Выполняет присваивание _speculationNode из speculationNode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 56–58

```
57 Записывает в _speculationNode значение speculationNode
```

<a id="sym-767671"></a>

## VdfSpeculationExecutorBase::IsSpeculatingNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/speculationExecutorBase.h, строка 76 · function

```
bool VdfSpeculationExecutorBase::IsSpeculatingNode(const VdfNode * node) const
```

AST · строки 76–85

```
78 Объявляет — bool isSpeculatingNode = false;
79 Объявляет — const VdfSpeculationExecutorBase *speculationExecutor = this;
80 Цикл с условием — while (speculationExecutor)
81   Обновляет isSpeculatingNode операцией |= с (node == speculationExecutor->_speculationNode)
82   Записывает в speculationExecutor значение speculationExecutor->_parentSpeculationExecutor
84 Возвращает isSpeculatingNode
```

<a id="sym-767672"></a>

## VdfSpeculationExecutorEngine::VdfSpeculationExecutorEngine

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/speculationExecutorEngine.h, строка 50 · function

```
VdfSpeculationExecutorEngine::VdfSpeculationExecutorEngine(const VdfSpeculationExecutorBase & speculationExecutor,DataManagerType * dataManager)
```

AST · строки 50–58

```
52 Инициализирует — : VdfPullBasedExecutorEngine<DataManagerType>( speculationExecutor, dataManager), _writeBackExecutor(const_cast<VdfExecutorInterface *>( speculationExecutor.GetNonSpeculationParentExecutor()))
57 Вызывает TF_VERIFY(_writeBackExecutor)
```

<a id="sym-767673"></a>

## VdfSpeculationExecutorEngine::RunSchedule

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/speculationExecutorEngine.h, строка 63 · function

```
void VdfSpeculationExecutorEngine::RunSchedule(const VdfSchedule & schedule,const VdfRequest & computeRequest,VdfExecutorErrorLogger * errorLogger)
```

AST · строки 63–70

```
67 Вызывает RunSchedule( schedule, computeRequest, errorLogger, [](const VdfMaskedOutput &, size_t){})
```

<a id="sym-767674"></a>

## VdfSpeculationExecutorEngine::RunSchedule::__anon32e741c30102

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/speculationExecutorEngine.h, строка 69 · function

```
VdfSpeculationExecutorEngine::RunSchedule::__anon32e741c30102(const VdfMaskedOutput &, size_t)
```

Лямбда AST · строки 69–69

```
69 Захват лямбды — []
69 Пустое тело функции.
```

<a id="sym-767675"></a>

## VdfSpeculationExecutorEngine::RunSchedule

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/speculationExecutorEngine.h, строка 78 · prototype

```
void VdfSpeculationExecutorEngine::RunSchedule(const VdfSchedule & schedule,const VdfRequest & computeRequest,VdfExecutorErrorLogger * errorLogger,F && callback)
```

[Разбор связанной реализации](symbols-0768.md#sym-767681)

Комментарий исходника

```
Executes the given \p schedule with a \p computeRequest and an optional
/p errorLogger. Invokes \p callback after evaluation of each uncached
output in the request, and immediatelly after hitting the cache for
cached outputs in the request.
```

<a id="sym-767676"></a>

## VdfSpeculationExecutorEngine::_OutputToExecute::_OutputToExecute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/speculationExecutorEngine.h, строка 99 · function

```
VdfSpeculationExecutorEngine::_OutputToExecute::_OutputToExecute(const VdfSchedule::OutputId & outputId)
```

AST · строки 99–104

```
99 Инициализирует — : outputId(outputId), stage(_ExecutionStageStart), numPushed(0), inputsSpeculate(false)
104 Пустое тело функции.
```

<a id="sym-767677"></a>

## VdfSpeculationExecutorEngine::_PushBackOutputForSpeculation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/speculationExecutorEngine.h, строка 122 · prototype

```
bool VdfSpeculationExecutorEngine::_PushBackOutputForSpeculation(std::vector<_OutputToExecute> * outputs,const VdfOutput & output,const VdfSchedule & schedule)
```

[Разбор связанной реализации](symbols-0768.md#sym-767680)

Комментарий исходника

```
This method adds \p output to the \p outputs vector.
Returns \c true if it added a new output and \c false otherwise.
```

<a id="sym-767678"></a>

## VdfSpeculationExecutorEngine::_ExecuteOutputForSpeculation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/speculationExecutorEngine.h, строка 130 · prototype

```
void VdfSpeculationExecutorEngine::_ExecuteOutputForSpeculation(const VdfEvaluationState & state,const VdfOutput & output,TfBits * executedNodes,TfBits * speculatedNodes)
```

[Разбор связанной реализации](symbols-0768.md#sym-767682)

Комментарий исходника

```
Method that makes sure that data is available for the given \p output
before returning.
```

<a id="sym-767679"></a>

## VdfSpeculationExecutorEngine::_WriteBackComputedOutput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/speculationExecutorEngine.h, строка 137 · prototype

```
void VdfSpeculationExecutorEngine::_WriteBackComputedOutput(const VdfOutput & output,const VdfSchedule::OutputId & outputId,const VdfSchedule & schedule)
```

[Разбор связанной реализации](symbols-0768.md#sym-767683)

Комментарий исходника

```
Write the computed output back to the write-back executor.
```

<a id="sym-767680"></a>

## VdfSpeculationExecutorEngine::_PushBackOutputForSpeculation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/speculationExecutorEngine.h, строка 151 · function

```
bool VdfSpeculationExecutorEngine::_PushBackOutputForSpeculation(std::vector<_OutputToExecute> * outputs,const VdfOutput & output,const VdfSchedule & schedule)
```

AST · строки 151–167

```
156 Объявляет — VdfSchedule::OutputId outputId = schedule.GetOutputId(output);
158 Если (outputId.IsValid())
159   Вызывает outputs->push_back(_OutputToExecute(outputId))
160   Возвращает true
166 Возвращает false
```

<a id="sym-767681"></a>

## VdfSpeculationExecutorEngine::RunSchedule

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/speculationExecutorEngine.h, строка 172 · function

```
void VdfSpeculationExecutorEngine::RunSchedule(const VdfSchedule & schedule,const VdfRequest & computeRequest,VdfExecutorErrorLogger * errorLogger,F && callback)
```

AST · строки 172–227

```
178 Вызывает TRACE_FUNCTION()
181 Вызывает Base::_GetDataManager()->Resize(*schedule.GetNetwork())
183 Объявляет — const size_t numNodes = schedule.GetScheduleNodeVector().size();
186 Объявляет — TfBits executedNodes(numNodes);
189 Объявляет — TfBits speculatedNodes(numNodes);
192 Объявляет — VdfEvaluationState state(Base::_GetExecutor(), schedule, errorLogger);
195 Объявляет — VdfRequest::IndexedView requestView(computeRequest);
196 Цикл — for (size_t i = 0; i < requestView.GetSize(); ++i)
198   Объявляет — const VdfMaskedOutput *maskedOutput = requestView.Get(i);
199   Если (!maskedOutput)
200     Переходит к следующей итерации — continue;
206   Объявляет — const VdfOutput &output = *maskedOutput->GetOutput();
207   Объявляет — const VdfMask &mask = maskedOutput->GetMask();
208   Если (Base::_GetExecutor().GetOutputValue(output, mask))
209     Вызывает callback(*maskedOutput, i)
210     Переходит к следующей итерации — continue;
213   Вызывает _ExecuteOutputForSpeculation( state, output, &executedNodes, &speculatedNodes)
217   Если (Base::_GetExecutor().HasBeenInterrupted())
218     Выходит из ближайшего цикла или switch — break;
223   Иначе
224     Вызывает callback(*maskedOutput, i)
```

<a id="sym-767682"></a>

## VdfSpeculationExecutorEngine::_ExecuteOutputForSpeculation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/speculationExecutorEngine.h, строка 231 · function

```
void VdfSpeculationExecutorEngine::_ExecuteOutputForSpeculation(const VdfEvaluationState & state,const VdfOutput & output,TfBits * executedNodes,TfBits * speculatedNodes)
```

AST с фрагментами · строки 231–525

```
237 Вызывает TF_DEBUG(VDF_SEE_TRACE).Msg("{ SpeculationOutputExecuteBegin();\n")
240 Объявляет — const VdfSchedule &schedule = state.GetSchedule();
243 Объявляет — std::vector< _OutputToExecute > outputsStack;
250 Объявляет — std::vector< bool > speculated;
254 Вызывает _PushBackOutputForSpeculation(&outputsStack, output, schedule)
256 Объявляет — bool hasBeenInterrupted = Base::_GetExecutor().HasBeenInterrupted();
258 Цикл с условием — while (!outputsStack.empty() && !hasBeenInterrupted)
260   Объявляет — const VdfSchedule::OutputId &outputId = outputsStack.back().outputId;
261   Объявляет — const int scheduleNodeIndex = schedule.GetScheduleNodeIndex(outputId);
262   Объявляет — const VdfNode &node = *schedule.GetNode(outputId);
263   Объявляет — typename Base::_ExecutionStage stage = outputsStack.back().stage;
264   Объявляет — const size_t outputIndex = outputsStack.size() - 1;
266   Объявляет — bool affective = schedule.IsAffective(outputId);
271   Объявляет — bool previousStageSpeculated = false;
272   Цикл с условием — while (outputsStack.back().numPushed)
273     Операция — outputsStack.back().numPushed--
274     Обновляет previousStageSpeculated операцией |= с speculated.back()
275     Вызывает speculated.pop_back()
278   Выбор ветви — switch (stage)
280     Ветка Base::ExecutionStageStart
282       Вызывает TF_DEBUG(VDF_SEE_TRACE) .Msg("{ SpeculationBeginNode(%p, \"%s\");\n", &node, node.GetDebugName().c_str())
290       Если (static_cast<const VdfSpeculationExecutorBase &>( Base::_GetExecutor()).IsSpeculatingNode(&node))
292         Вызывает speculated.push_back(true)
293         Вызывает outputsStack.pop_back()
295         Вызывает TF_DEBUG(VDF_SEE_TRACE) .Msg("SpeculationEndNodeSpeculationNode(); (cycle) }\n")
298         Переходит к следующей итерации — continue;
305       Если (executedNodes->IsSet(scheduleNodeIndex))
306         Вызывает speculated.push_back( speculatedNodes->IsSet(scheduleNodeIndex))
308         Вызывает outputsStack.pop_back()
310         Вызывает TF_DEBUG(VDF_SEE_TRACE) .Msg("SpeculationEndNodeRedundantCompute(); }\n")
313         Переходит к следующей итерации — continue;
318       Если (Base::_GetExecutor().GetOutputValue( *schedule.GetOutput(outputId), schedule.GetRequestMask(outputId)))
321         Вызывает speculated.push_back(false)
322         Вызывает outputsStack.pop_back()
324         Вызывает TF_DEBUG(VDF_SEE_TRACE) .Msg("SpeculationEndNodeFoundCache(); }\n")
327         Переходит к следующей итерации — continue;
330       Вызывает TF_DEV_AXIOM(outputsStack.back().numPushed == 0)
334       Записывает в outputsStack.back().stage значение Base::ExecutionStagePreRequisitesDone
337       Если (affective)
338         Перебор — for (const VdfScheduleInput &input : schedule.GetInputs(node))
339           Если (input.input->GetSpec().IsPrerequisite())
340             Объявляет — const bool pushed = _PushBackOutputForSpeculation( &outputsStack, *input.source, schedule);
342             Обновляет outputsStack[outputIndex].numPushed операцией += с pushed
349       Если (outputsStack[outputIndex].numPushed > 0)
350         Выходит из ближайшего цикла или switch — break;
354     Ветка Base::ExecutionStagePreRequisitesDone
361       Обновляет outputsStack.back().inputsSpeculate операцией |= с previousStageSpeculated
368       Записывает в outputsStack.back().stage значение Base::ExecutionStageReadsDone
372       Если (affective && !previousStageSpeculated)
376         Объявляет — VdfRequiredInputsPredicate inputsPredicate = node.GetRequiredInputsPredicate(VdfContext(state, node));
383         Если (inputsPredicate.HasRequiredReads())
384           Перебор — for (const VdfScheduleInput &input : schedule.GetInputs(node))
386             Если (inputsPredicate.IsRequiredRead(*input.input))
387               Объявляет — const bool pushed = _PushBackOutputForSpeculation( &outputsStack, *input.source, schedule);
389               Обновляет outputsStack[outputIndex].numPushed операцией += с pushed
397       Если (outputsStack[outputIndex].numPushed > 0)
398         Выходит из ближайшего цикла или switch — break;
401     Ветка Base::ExecutionStageReadsDone
404       Записывает в outputsStack.back().stage значение Base::ExecutionStageCompute
407       Обновляет outputsStack.back().inputsSpeculate операцией |= с previousStageSpeculated
410       Перебор — for (const VdfScheduleInput &input : schedule.GetInputs(node))
411         Объявляет — const VdfOutput *assocOutput = input.input->GetAssociatedOutput();
413         Если (!assocOutput)
414           Переходит к следующей итерации — continue;
418         Объявляет — const VdfSchedule::OutputId &assocOutputId = schedule.GetOutputId(*assocOutput);
420         Если (assocOutputId.IsValid())
421           Если (const VdfOutput *fromBufferOutput = schedule.GetFromBufferOutput(assocOutputId))
423             Объявляет — const bool pushed = _PushBackOutputForSpeculation( &outputsStack, *fromBufferOutput, schedule);
425             Обновляет outputsStack[outputIndex].numPushed операцией += с pushed
426             Переходит к следующей итерации — continue;
433         Объявляет — const bool pushed = _PushBackOutputForSpeculation( &outputsStack, *input.source, schedule);
435         Обновляет outputsStack[outputIndex].numPushed операцией += с pushed
440       Если (outputsStack[outputIndex].numPushed > 0)
441         Выходит из ближайшего цикла или switch — break;
445     Ветка default
449       Обновляет outputsStack.back().inputsSpeculate операцией |= с previousStageSpeculated
452       Вызывает executedNodes->Set(scheduleNodeIndex)
456       Если (outputsStack.back().inputsSpeculate)
458         Вызывает TF_DEBUG(VDF_SEE_TRACE) .Msg("SpeculationSkipNode (cycle) (\"%s\"); }\n", node.GetDebugName().c_str())
463         Вызывает speculatedNodes->Set(scheduleNodeIndex)
464         Вызывает speculated.push_back(true)
468       Иначе
468         Если (affective)
471           Вызывает Base::_ComputeNode(state, node)
472           Вызывает speculated.push_back(false)
474           Вызывает TF_DEBUG(VDF_SEE_TRACE) .Msg("SpeculationComputedNode(\"%s\"); }\n", node.GetDebugName().c_str())
480         Иначе
486           Вызывает TF_DEBUG(VDF_SEE_TRACE) .Msg("SpeculationPassThrough(\"%s\"); }\n", node.GetDebugName().c_str())
490           Вызывает Base::_PassThroughNode(schedule, node)
491           Вызывает speculated.push_back(false)
496       Записывает в hasBeenInterrupted значение Base::_GetExecutor().HasBeenInterrupted()
510       Вызывает VDF_FOR_EACH_SCHEDULED_OUTPUT_ID(outputId, schedule, node)
511       Объявляет — const VdfOutput& output = *schedule.GetOutput(outputId);
512       Если (_writeBackExecutor && !hasBeenInterrupted && !outputsStack.back().inputsSpeculate)
515         Вызывает _WriteBackComputedOutput(output, outputId, schedule)
517       Вызывает Base::_GetExecutor()._TouchOutput(output)
520       Вызывает outputsStack.pop_back()
524 Вызывает TF_DEBUG(VDF_SEE_TRACE).Msg("SpeculationOutputExecuteEnd(); }\n")
```

<a id="sym-767683"></a>

## VdfSpeculationExecutorEngine::_WriteBackComputedOutput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/speculationExecutorEngine.h, строка 529 · function

```
void VdfSpeculationExecutorEngine::_WriteBackComputedOutput(const VdfOutput & output,const VdfSchedule::OutputId & outputId,const VdfSchedule & schedule)
```

AST · строки 529–606

```
535 Объявляет — const typename Base::_DataHandle dataHandle = Base::_GetDataManager()->GetDataHandle(output.GetId());
537 Если (!Base::_GetDataManager()->IsValidDataHandle(dataHandle))
538   Завершает вызов без значения
542 Объявляет — VdfExecutorBufferData *bufferData = Base::_GetDataManager()->GetBufferData(dataHandle);
546 Объявляет — const VdfVector *value = bufferData->GetExecutorCache();
550 Если (!value)
551   Завершает вызов без значения
554 Объявляет — const VdfMask &computedMask = bufferData->GetExecutorCacheMask();
560 Если (computedMask.IsEmpty() || computedMask.IsAllZeros())
561   Завершает вызов без значения
566 Если (!output.GetAssociatedInput())
567   Вызывает _writeBackExecutor->SetOutputValue(output, *value, computedMask)
580   Вызывает bufferData->ResetExecutorCache()
585 Иначе
594   Объявляет — const VdfMask *writeBackMask = &computedMask;
595   Объявляет — const VdfOutput *passToOutput = schedule.GetPassToOutput(outputId);
596   Если (passToOutput && !_writeBackExecutor->HasInvalidationTimestampMismatch( output, *passToOutput))
599     Записывает в writeBackMask значение &schedule.GetKeepMask(outputId)
602   Если (!writeBackMask->IsEmpty())
603     Вызывает _writeBackExecutor->SetOutputValue(output, *value, *writeBackMask)
```

<a id="sym-767684"></a>

## VdfSpeculationNode::VdfSpeculationNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/speculationNode.h, строка 41 · prototype

```
VDF_API VdfSpeculationNode::VdfSpeculationNode(VdfNetwork * network,const VdfInputSpecs & inputSpecs,const VdfOutputSpecs & outputSpecs)
```

Реализация для этой записи пока не установлена.

<a id="sym-767685"></a>

## VdfSpeculationNode::IsSpeculationNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/speculationNode.h, строка 48 · function

```
bool VdfSpeculationNode::IsSpeculationNode() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 48–48

```
48 Возвращает true
```

<a id="sym-767686"></a>

## VdfSpeculationNode::GetRequiredInputsPredicate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/speculationNode.h, строка 56 · function

```
VdfRequiredInputsPredicate VdfSpeculationNode::GetRequiredInputsPredicate(const VdfContext & context) const
```

Возвращает результат VdfRequiredInputsPredicate::NoReads с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–59

```
58 Возвращает VdfRequiredInputsPredicate::NoReads(*this)
```

<a id="sym-767687"></a>

## VdfSpeculationNode::Compute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/speculationNode.h, строка 64 · prototype

```
VDF_API void VdfSpeculationNode::Compute(const VdfContext & context) const
```

Реализация для этой записи пока не установлена.

<a id="sym-767688"></a>

## VdfSpeculationNode::GetSchedule

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/speculationNode.h, строка 70 · prototype

```
VDF_API const VdfSchedule & VdfSpeculationNode::GetSchedule(const VdfSchedule * requestingSched) const
```

Реализация для этой записи пока не установлена.

<a id="sym-767689"></a>

## VdfSpeculationNode::~VdfSpeculationNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/speculationNode.h, строка 76 · prototype

```
VDF_API VdfSpeculationNode::~VdfSpeculationNode()
```

Реализация для этой записи пока не установлена.

<a id="sym-767690"></a>

## VdfSpeculationNode::_GetContextExecutor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/speculationNode.h, строка 80 · function

```
const VdfExecutorInterface & VdfSpeculationNode::_GetContextExecutor(const VdfContext & context) const
```

Возвращает результат context._GetExecutor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 80–83

```
82 Возвращает context._GetExecutor()
```

<a id="sym-767691"></a>

## VdfSpeculationNode::_GetInputRequest

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/speculationNode.h, строка 90 · prototype

```
VdfRequest VdfSpeculationNode::_GetInputRequest(const VdfSchedule & requestingSched) const
```

Комментарий исходника

```
Returns the request for this speculation node, given the requesting
schedule \p requestingSched.  This is the request that this speculation
node must compute in order to satisfy its input requirements to meet
the output request by \p requestingSched.
```

<a id="sym-767692"></a>

## VdfSpeculationNode::_GetSchedule

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/speculationNode.h, строка 95 · prototype

```
const VdfSchedule * VdfSpeculationNode::_GetSchedule(const VdfRequest & request) const
```

Комментарий исходника

```
Looks up a schedule for the given \p inputRequest and schedules it if
necessary.
```

<a id="sym-767693"></a>

## VdfSpeculationNode::_ComputeOutputDependencyMask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/speculationNode.h, строка 101 · prototype

```
VdfMask VdfSpeculationNode::_ComputeOutputDependencyMask(const VdfConnection & inputConnection,const VdfMask & inputDependencyMask,const VdfOutput & output) const
```

Комментарий исходника

```
Overridden to provide sparse dependency information in the
input-to-output direction, since all outputs of a speculation
node don't depend on all inputs.
```

<a id="sym-767694"></a>

## VdfSpeculationNode::_ComputeInputDependencyMask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/speculationNode.h, строка 110 · prototype

```
VdfMask::Bits VdfSpeculationNode::_ComputeInputDependencyMask(const VdfMaskedOutput & maskedOutput,const VdfConnection & inputConnection) const
```

Комментарий исходника

```
Overridden to provide sparse dependency information in the
output-to-input direction, since all outputs of a speculation
node don't depend on all inputs.
```

<a id="sym-767695"></a>

## VdfSpeculationNode::_HashRequest::equal

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/speculationNode.h, строка 118 · function

```
bool VdfSpeculationNode::_HashRequest::equal(const VdfRequest & lhs,const VdfRequest & rhs) const
```

Результат определяет оператор == для левого операнда lhs и правого операнда rhs.

AST · строки 118–120

```
119 Возвращает lhs == rhs
```

<a id="sym-767696"></a>

## VdfSpeculationNode::_HashRequest::hash

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/speculationNode.h, строка 122 · function

```
size_t VdfSpeculationNode::_HashRequest::hash(const VdfRequest & request) const
```

AST · строки 122–124

```
123 Возвращает VdfRequest::Hash()(request)
```

<a id="sym-767697"></a>

## VdfSubrangeView::VdfSubrangeView

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/subrangeView.h, строка 73 · function

```
VdfSubrangeView::VdfSubrangeView(const VdfContext & context,const TfToken & inputName)
```

AST · строки 73–76

```
73 Инициализирует — : _context(&context), _inputName(inputName)
76 Пустое тело функции.
```

<a id="sym-767698"></a>

## VdfSubrangeView::const_iterator::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/subrangeView.h, строка 102 · function

```
bool VdfSubrangeView::const_iterator::operator ==(const const_iterator & rhs) const
```

AST · строки 102–107

```
103 Возвращает _view->_inputName == rhs._view->_inputName && _connectionIndex == rhs._connectionIndex && _rangeIndex == rhs._rangeIndex
```

<a id="sym-767699"></a>

## VdfSubrangeView::const_iterator::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/subrangeView.h, строка 111 · function

```
bool VdfSubrangeView::const_iterator::operator !=(const const_iterator & rhs) const
```

AST · строки 111–113

```
112 Возвращает !operator==(rhs)
```

<a id="sym-767700"></a>

## VdfSubrangeView::const_iterator::operator ++

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/subrangeView.h, строка 118 · prototype

```
const_iterator & VdfSubrangeView::const_iterator::operator ++()
```

Комментарий исходника

```
Increment the iterator to make it point at the next subrange of
input values.
```

<a id="sym-767701"></a>

## VdfSubrangeView::const_iterator::operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/subrangeView.h, строка 122 · function

```
reference VdfSubrangeView::const_iterator::operator *() const
```

AST · строки 122–124

```
123 Возвращает _subrange
```

<a id="sym-767702"></a>

## VdfSubrangeView::const_iterator::operator ->

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/subrangeView.h, строка 128 · function

```
pointer VdfSubrangeView::const_iterator::operator ->() const
```

Применяет унарный оператор & к _subrange и возвращает результат.

AST · строки 128–130

```
129 Возвращает &_subrange
```

<a id="sym-767703"></a>

## VdfSubrangeView::const_iterator::const_iterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/subrangeView.h, строка 140 · prototype

```
VdfSubrangeView::const_iterator::const_iterator(const VdfSubrangeView & view,int connectionIndex)
```

[Разбор связанной реализации](symbols-0768.md#sym-767711)

Комментарий исходника

```
Construct an iterator owned by the specified view at the given
connection index. Constructs an iterator at-end if connectionIndex is
less than 0.
```

<a id="sym-767704"></a>

## VdfSubrangeView::const_iterator::_AdvanceSubrange

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/subrangeView.h, строка 143 · prototype

```
void VdfSubrangeView::const_iterator::_AdvanceSubrange(unsigned int rangeIndex)
```

[Разбор связанной реализации](symbols-0768.md#sym-767713)

Комментарий исходника

```
Sets the subrange from the currently set connection- and range index.
```

<a id="sym-767705"></a>

## VdfSubrangeView::const_iterator::_SubrangeFromConnectionIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/subrangeView.h, строка 146 · prototype

```
bool VdfSubrangeView::const_iterator::_SubrangeFromConnectionIndex(const VdfContext & context,const TfToken & inputName)
```

[Разбор связанной реализации](symbols-0768.md#sym-767714)

Комментарий исходника

```
Set the subrange from the currently set connection.
```

<a id="sym-767706"></a>

## VdfSubrangeView::const_iterator::_SubrangeFromRangeIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/subrangeView.h, строка 151 · prototype

```
bool VdfSubrangeView::const_iterator::_SubrangeFromRangeIndex(const VdfContext & context,const TfToken & inputName,const Vdf_VectorSubrangeAccessor<T> & accessor)
```

[Разбор связанной реализации](symbols-0768.md#sym-767715)

Комментарий исходника

```
Sets the subrange from the currently set range index.
```

<a id="sym-767707"></a>

## VdfSubrangeView::const_iterator::_SubrangeAtEnd

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/subrangeView.h, строка 158 · prototype

```
Subrange VdfSubrangeView::const_iterator::_SubrangeAtEnd()
```

Комментарий исходника

```
Returns a subrange that is at-end, i.e. an empty range with both
begin and end iterators at-end.
```

<a id="sym-767708"></a>

## VdfSubrangeView::const_iterator::_AdvanceToEnd

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/subrangeView.h, строка 161 · prototype

```
void VdfSubrangeView::const_iterator::_AdvanceToEnd()
```

[Разбор связанной реализации](symbols-0768.md#sym-767717)

Комментарий исходника

```
Advances this iterator to the end.
```

<a id="sym-767709"></a>

## VdfSubrangeView::begin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/subrangeView.h, строка 180 · function

```
const_iterator VdfSubrangeView::begin() const
```

Возвращает результат const_iterator с аргументами *this, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 180–182

```
181 Возвращает const_iterator(*this, 0)
```

<a id="sym-767710"></a>

## VdfSubrangeView::end

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/subrangeView.h, строка 187 · function

```
const_iterator VdfSubrangeView::end() const
```

Возвращает результат const_iterator с аргументами *this, -1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 187–189

```
188 Возвращает const_iterator(*this, -1)
```

<a id="sym-767711"></a>

## VdfSubrangeView::const_iterator::const_iterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/subrangeView.h, строка 205 · function

```
VdfSubrangeView::const_iterator::const_iterator(const VdfSubrangeView & view,int connectionIndex)
```

Границы Ctags · строки 205–217

```
214 Если (connectionIndex >= 0)
215   Вызывает _AdvanceSubrange(0)
```

<a id="sym-767712"></a>

## VdfSubrangeView::const_iterator::operator ++

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/subrangeView.h, строка 221 · function

```
VdfSubrangeView<VdfReadIteratorRange<T>>::const_iterator & VdfSubrangeView::const_iterator::operator ++()
```

Границы Ctags · строки 221–226

```
224 Вызывает _AdvanceSubrange(_rangeIndex + 1)
225 Возвращает *this
```

<a id="sym-767713"></a>

## VdfSubrangeView::const_iterator::_AdvanceSubrange

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/subrangeView.h, строка 230 · function

```
void VdfSubrangeView::const_iterator::_AdvanceSubrange(unsigned int rangeIndex)
```

Границы Ctags · строки 230–297

```
233 Объявляет — const VdfContext &context = *_view->_context;
234 Объявляет — const TfToken &inputName = _view->_inputName;
235 Объявляет — const VdfInput *input = _view->_GetNode(context).GetInput(inputName);
238 Записывает в _rangeIndex значение rangeIndex
241 Если (input && _connectionIndex >= 0)
246   Объявляет — const int numConnections = input->GetNumConnections();
247   Цикл — for (; _connectionIndex < numConnections; ++_connectionIndex)
250     Объявляет — const VdfConnection &c = (*input)[_connectionIndex];
251     Объявляет — const VdfMask &mask = c.GetMask();
255     Если (mask.IsAllZeros() || !_view->_IsRequiredInput(context, c))
256       Переходит к следующей итерации — continue;
261     Объявляет — const VdfVector *v = _view->_GetInputValue(context, c, mask);
262     Если (!v)
263       Если (_SubrangeFromConnectionIndex(context, inputName))
264         Завершает вызов без значения
266     Иначе
267       Объявляет — const Vdf_VectorSubrangeAccessor<T> accessor = v->GetSubrangeAccessor<T>();
272       Если (!accessor.IsBoxed())
273         Если (_SubrangeFromConnectionIndex(context, inputName))
274           Завершает вызов без значения
281       Иначе
282         Если (_SubrangeFromRangeIndex(context, inputName, accessor))
283           Завершает вызов без значения
290     Записывает в _rangeIndex значение 0
296 Вызывает _AdvanceToEnd()
```

<a id="sym-767714"></a>

## VdfSubrangeView::const_iterator::_SubrangeFromConnectionIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/subrangeView.h, строка 302 · function

```
bool VdfSubrangeView::const_iterator::_SubrangeFromConnectionIndex(const VdfContext & context,const TfToken & inputName)
```

AST · строки 302–322

```
306 Операция — using Iterator = typename Subrange::iterator;
311 Если (_rangeIndex > 0)
312   Возвращает false
317 Записывает в _subrange значение Subrange( Iterator(context, inputName, _connectionIndex, 0), Iterator(context, inputName, _connectionIndex + 1, 0))
321 Возвращает true
```

<a id="sym-767715"></a>

## VdfSubrangeView::const_iterator::_SubrangeFromRangeIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/subrangeView.h, строка 327 · function

```
bool VdfSubrangeView::const_iterator::_SubrangeFromRangeIndex(const VdfContext & context,const TfToken & inputName,const Vdf_VectorSubrangeAccessor<T> & accessor)
```

AST · строки 327–356

```
332 Операция — using Iterator = typename Subrange::iterator;
335 Объявляет — const Vdf_BoxedRanges &boxedRanges = accessor.GetBoxedRanges();
340 Если (_rangeIndex >= boxedRanges.GetNumRanges())
341   Возвращает false
346 Объявляет — const Vdf_BoxedRanges::Range boxedRange = boxedRanges.GetRange(_rangeIndex);
351 Записывает в _subrange значение Subrange( Iterator(context, inputName, _connectionIndex, boxedRange.begin), Iterator(context, inputName, _connectionIndex, boxedRange.end))
355 Возвращает true
```

<a id="sym-767716"></a>

## VdfSubrangeView::const_iterator::_SubrangeAtEnd

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/subrangeView.h, строка 360 · function

```
VdfSubrangeView<VdfReadIteratorRange<T>>::Subrange VdfSubrangeView::const_iterator::_SubrangeAtEnd()
```

Границы Ctags · строки 360–367

```
362 Операция — using Iterator = typename Subrange::iterator;
364 Возвращает Subrange( Iterator(*_view->_context, _view->_inputName, -1, 0), Iterator(*_view->_context, _view->_inputName, -1, 0))
```

<a id="sym-767717"></a>

## VdfSubrangeView::const_iterator::_AdvanceToEnd

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/subrangeView.h, строка 371 · function

```
void VdfSubrangeView::const_iterator::_AdvanceToEnd()
```

Границы Ctags · строки 371–376

```
373 Записывает в _connectionIndex значение -1
374 Записывает в _rangeIndex значение 0
375 Записывает в _subrange значение _SubrangeAtEnd()
```

<a id="sym-767718"></a>

## VdfTestUtils::CallbackNode::CallbackNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/testUtils.h, строка 88 · function

```
VdfTestUtils::CallbackNode::CallbackNode(VdfNetwork * network,const VdfInputSpecs & inputSpecs,const VdfOutputSpecs & outputSpecs,ValueFunction * const cb)
```

AST · строки 88–94

```
93 Инициализирует — : VdfNode(network, inputSpecs, outputSpecs), _cb(cb)
94 Пустое тело функции.
```

<a id="sym-767719"></a>

## VdfTestUtils::CallbackNode::Compute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/testUtils.h, строка 96 · function

```
void VdfTestUtils::CallbackNode::Compute(const VdfContext & context) const
```

AST · строки 96–98

```
97 Вызывает (*_cb)(context)
```

<a id="sym-767720"></a>

## VdfTestUtils::CallbackNode::~CallbackNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/testUtils.h, строка 102 · function

```
VdfTestUtils::CallbackNode::~CallbackNode()
```

AST · строки 102–102

```
102 Пустое тело функции.
```

<a id="sym-767721"></a>

## VdfTestUtils::CallbackNode::_IsDerivedEqual

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/testUtils.h, строка 104 · function

```
bool VdfTestUtils::CallbackNode::_IsDerivedEqual(const VdfNode & rhs) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 104–106

```
105 Возвращает false
```

<a id="sym-767722"></a>

## VdfTestUtils::OutputAccessor::OutputAccessor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/testUtils.h, строка 121 · function

```
VdfTestUtils::OutputAccessor::OutputAccessor(const VdfContext & context)
```

AST · строки 121–121

```
121 Инициализирует — : _context(context)
121 Пустое тело функции.
```

<a id="sym-767723"></a>

## VdfTestUtils::OutputAccessor::GetOutput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/testUtils.h, строка 123 · function

```
const VdfOutput * VdfTestUtils::OutputAccessor::GetOutput() const
```

AST · строки 123–125

```
124 Возвращает _GetNode(_context).GetOutput()
```

<a id="sym-767724"></a>

## VdfTestUtils::DependencyCallbackNode::DependencyCallbackNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/testUtils.h, строка 150 · function

```
VdfTestUtils::DependencyCallbackNode::DependencyCallbackNode(VdfNetwork * network,const VdfInputSpecs & inputSpecs,const VdfOutputSpecs & outputSpecs,ValueFunction * function,const InputDependencyFunction & inputDependencyFunction,const OutputDependencyFunction & outputDependencyFunction)
```

AST · строки 150–160

```
156 Инициализирует — : CallbackNode(network, inputSpecs, outputSpecs, function), _inputDependencyFunction(inputDependencyFunction), _outputDependencyFunction(outputDependencyFunction)
159 Пустое тело функции.
```

<a id="sym-767725"></a>

## VdfTestUtils::DependencyCallbackNode::_ComputeInputDependencyMask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/testUtils.h, строка 163 · function

```
VdfMask::Bits VdfTestUtils::DependencyCallbackNode::_ComputeInputDependencyMask(const VdfMaskedOutput & maskedOutput,const VdfConnection & inputConnection) const
```

AST · строки 163–173

```
166 Если (_inputDependencyFunction)
167   Возвращает _inputDependencyFunction( maskedOutput, inputConnection)
169 Иначе
170   Возвращает VdfNode::_ComputeInputDependencyMask( maskedOutput, inputConnection)
```

<a id="sym-767726"></a>

## VdfTestUtils::DependencyCallbackNode::_ComputeOutputDependencyMask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/testUtils.h, строка 175 · function

```
VdfMask VdfTestUtils::DependencyCallbackNode::_ComputeOutputDependencyMask(const VdfConnection & inputConnection,const VdfMask & inputDependencyMask,const VdfOutput & output) const
```

AST · строки 175–186

```
179 Если (_outputDependencyFunction)
180   Возвращает _outputDependencyFunction( inputConnection, inputDependencyMask, output)
182 Иначе
183   Возвращает VdfNode::_ComputeOutputDependencyMask( inputConnection, inputDependencyMask, output)
```

<a id="sym-767727"></a>

## VdfTestUtils::NodeType::~NodeType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/testUtils.h, строка 203 · prototype

```
VDF_API VdfTestUtils::NodeType::~NodeType()
```

Реализация для этой записи пока не установлена.

<a id="sym-767728"></a>

## VdfTestUtils::NodeType::NewNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/testUtils.h, строка 204 · prototype

```
VdfNode * VdfTestUtils::NodeType::NewNode(VdfNetwork * net) const
```

Явное объявление · строки 204–204

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-767729"></a>

## VdfTestUtils::InputNodeType::InputNodeType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/testUtils.h, строка 217 · function

```
VdfTestUtils::InputNodeType::InputNodeType(size_t size)
```

AST · строки 217–217

```
217 Инициализирует — : _size(size)
217 Пустое тело функции.
```

<a id="sym-767730"></a>

## VdfTestUtils::InputNodeType::NewNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/testUtils.h, строка 221 · function

```
VdfNode * VdfTestUtils::InputNodeType::NewNode(VdfNetwork * net) const
```

AST · строки 221–224

```
223 Возвращает new VdfInputVector<T>(net, _size)
```

<a id="sym-767731"></a>

## VdfTestUtils::CallbackNodeType::CallbackNodeType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/testUtils.h, строка 243 · function

```
VdfTestUtils::CallbackNodeType::CallbackNodeType(CallbackNode::ValueFunction * function)
```

AST · строки 243–245

```
243 Инициализирует — : _function(function)
244 Пустое тело функции.
```

<a id="sym-767732"></a>

## VdfTestUtils::CallbackNodeType::NewNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/testUtils.h, строка 249 · function

```
VdfNode * VdfTestUtils::CallbackNodeType::NewNode(VdfNetwork * net) const
```

AST · строки 249–254

```
251 Возвращает new DependencyCallbackNode( net, _inputSpecs, _outputSpecs, _function, _inputDependencyFunction, _outputDependencyFunction)
```

<a id="sym-767733"></a>

## VdfTestUtils::CallbackNodeType::Read

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/testUtils.h, строка 259 · function

```
CallbackNodeType & VdfTestUtils::CallbackNodeType::Read(const TfToken & name)
```

Границы Ctags · строки 259–262

```
260 Вызывает _inputSpecs.ReadConnector<T>(name)
261 Возвращает *this
```

<a id="sym-767734"></a>

## VdfTestUtils::CallbackNodeType::ReadWrite

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/testUtils.h, строка 267 · function

```
CallbackNodeType & VdfTestUtils::CallbackNodeType::ReadWrite(const TfToken & name,const TfToken & outName)
```

Границы Ctags · строки 267–271

```
268 Вызывает _inputSpecs.ReadWriteConnector<T>(name, outName)
269 Вызывает _outputSpecs.Connector<T>(outName)
270 Возвращает *this
```

<a id="sym-767735"></a>

## VdfTestUtils::CallbackNodeType::Out

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/testUtils.h, строка 276 · function

```
CallbackNodeType & VdfTestUtils::CallbackNodeType::Out(const TfToken & name)
```

Границы Ctags · строки 276–279

```
277 Вызывает _outputSpecs.Connector<T>(name)
278 Возвращает *this
```

<a id="sym-767736"></a>

## VdfTestUtils::CallbackNodeType::ComputeInputDependencyMaskCallback

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/testUtils.h, строка 284 · function

```
CallbackNodeType & VdfTestUtils::CallbackNodeType::ComputeInputDependencyMaskCallback(const DependencyCallbackNode::InputDependencyFunction & function)
```

Границы Ctags · строки 284–288

```
286 Записывает в _inputDependencyFunction значение function
287 Возвращает *this
```

<a id="sym-767737"></a>

## VdfTestUtils::CallbackNodeType::ComputeOutputDependencyMaskCallback

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/testUtils.h, строка 293 · function

```
CallbackNodeType & VdfTestUtils::CallbackNodeType::ComputeOutputDependencyMaskCallback(const DependencyCallbackNode::OutputDependencyFunction & function)
```

Границы Ctags · строки 293–297

```
295 Записывает в _outputDependencyFunction значение function
296 Возвращает *this
```

<a id="sym-767738"></a>

## VdfTestUtils::Node::_NodeOutput::operator >>

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/testUtils.h, строка 337 · prototype

```
VDF_API Node & VdfTestUtils::Node::_NodeOutput::operator >>(const _NodeInput & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-767739"></a>

## VdfTestUtils::Node::operator >>

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/testUtils.h, строка 350 · prototype

```
VDF_API Node & VdfTestUtils::Node::operator >>(const _NodeInput & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-767740"></a>

## VdfTestUtils::Node::In

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/testUtils.h, строка 355 · prototype

```
VDF_API _NodeInput VdfTestUtils::Node::In(const TfToken & inputName,const VdfMask & inputMask)
```

Реализация для этой записи пока не установлена.

<a id="sym-767741"></a>

## VdfTestUtils::Node::Output

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/testUtils.h, строка 360 · prototype

```
VDF_API _NodeOutput VdfTestUtils::Node::Output(const TfToken & outputName)
```

Реализация для этой записи пока не установлена.

<a id="sym-767742"></a>

## VdfTestUtils::Node::SetValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/testUtils.h, строка 367 · function

```
Node & VdfTestUtils::Node::SetValue(int index,const T & val)
```

Границы Ctags · строки 367–370

```
368 Вызывает dynamic_cast<VdfInputVector<T> *>(_vdfNode)->SetValue(index, val)
369 Возвращает *this
```

<a id="sym-767743"></a>

## VdfTestUtils::Node::operator VdfNode*

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/testUtils.h, строка 374 · function

```
VdfTestUtils::Node::operator VdfNode*()
```

Возвращает результат GetVdfNode без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 374–374

```
374 Возвращает GetVdfNode()
```

<a id="sym-767744"></a>

## VdfTestUtils::Node::GetVdfNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/testUtils.h, строка 376 · function

```
VdfNode * VdfTestUtils::Node::GetVdfNode()
```

AST · строки 376–376

```
376 Возвращает _vdfNode
```

<a id="sym-767745"></a>

## VdfTestUtils::Node::GetVdfNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/testUtils.h, строка 378 · function

```
const VdfNode * VdfTestUtils::Node::GetVdfNode() const
```

AST · строки 378–378

```
378 Возвращает _vdfNode
```

<a id="sym-767746"></a>

## VdfTestUtils::Node::GetOutput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/testUtils.h, строка 380 · function

```
VdfOutput * VdfTestUtils::Node::GetOutput() const
```

Возвращает результат _vdfNode->GetOutput без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 380–380

```
380 Возвращает _vdfNode->GetOutput()
```

<a id="sym-767747"></a>

## VdfTestUtils::Node::_Connect

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/testUtils.h, строка 386 · prototype

```
void VdfTestUtils::Node::_Connect(const _NodeInput & rhs,VdfOutput * output)
```

Комментарий исходника

```
Helper method to actually do the connection.
```

<a id="sym-767748"></a>

## VdfTestUtils::Network::_EditMonitor::_EditMonitor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/testUtils.h, строка 422 · function

```
VdfTestUtils::Network::_EditMonitor::_EditMonitor(Network * network)
```

AST · строки 422–422

```
422 Инициализирует — : _network(network)
422 Пустое тело функции.
```

<a id="sym-767749"></a>

## VdfTestUtils::Network::_EditMonitor::~_EditMonitor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/testUtils.h, строка 425 · prototype

```
VDF_API VdfTestUtils::Network::_EditMonitor::~_EditMonitor()
```

Реализация для этой записи пока не установлена.

<a id="sym-767750"></a>

## VdfTestUtils::Network::_EditMonitor::WillDelete

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/testUtils.h, строка 434 · prototype

```
VDF_API void VdfTestUtils::Network::_EditMonitor::WillDelete(const VdfNode * node)
```

Реализация для этой записи пока не установлена.

<a id="sym-767751"></a>

## VdfTestUtils::Network::_EditMonitor::WillClear

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/testUtils.h, строка 440 · prototype

```
VDF_API void VdfTestUtils::Network::_EditMonitor::WillClear()
```

Реализация для этой записи пока не установлена.

<a id="sym-767752"></a>

## VdfTestUtils::Network::_EditMonitor::DidConnect

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/testUtils.h, строка 445 · function

```
void VdfTestUtils::Network::_EditMonitor::DidConnect(const VdfConnection * connection)
```

AST · строки 445–445

```
445 Пустое тело функции.
```

<a id="sym-767753"></a>

## VdfTestUtils::Network::_EditMonitor::DidAddNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/testUtils.h, строка 446 · function

```
void VdfTestUtils::Network::_EditMonitor::DidAddNode(const VdfNode * node)
```

AST · строки 446–446

```
446 Пустое тело функции.
```

<a id="sym-767754"></a>

## VdfTestUtils::Network::_EditMonitor::WillDelete

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/testUtils.h, строка 447 · function

```
void VdfTestUtils::Network::_EditMonitor::WillDelete(const VdfConnection * connection)
```

AST · строки 447–447

```
447 Пустое тело функции.
```

<a id="sym-767755"></a>

## VdfTestUtils::Network::Network

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/testUtils.h, строка 458 · function

```
VdfTestUtils::Network::Network()
```

AST · строки 458–460

```
458 Инициализирует — : _editMonitor(this)
459 Вызывает _network.RegisterEditMonitor(&_editMonitor)
```

<a id="sym-767756"></a>

## VdfTestUtils::Network::~Network

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/testUtils.h, строка 462 · function

```
VdfTestUtils::Network::~Network()
```

Передаёт управление _network.UnregisterEditMonitor с аргументами &_editMonitor. Сам вызов записан как отдельная инструкция.

AST · строки 462–464

```
463 Вызывает _network.UnregisterEditMonitor(&_editMonitor)
```

<a id="sym-767757"></a>

## VdfTestUtils::Network::Add

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/testUtils.h, строка 475 · prototype

```
VDF_API void VdfTestUtils::Network::Add(const std::string & nodeName,const NodeType & nodeType)
```

Реализация для этой записи пока не установлена.

<a id="sym-767758"></a>

## VdfTestUtils::Network::Add

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/testUtils.h, строка 482 · prototype

```
VDF_API void VdfTestUtils::Network::Add(const std::string & nodeName,VdfNode * customNode)
```

Реализация для этой записи пока не установлена.

<a id="sym-767759"></a>

## VdfTestUtils::Network::AddInputVector

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/testUtils.h, строка 487 · function

```
void VdfTestUtils::Network::AddInputVector(const std::string & nodeName,size_t size=1)
```

AST · строки 487–489

```
488 Вызывает Add(nodeName, InputNodeType<T>(size))
```

<a id="sym-767760"></a>

## VdfTestUtils::Network::operator []

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/testUtils.h, строка 494 · prototype

```
VDF_API Node & VdfTestUtils::Network::operator [](const std::string & nodeName)
```

Реализация для этой записи пока не установлена.

<a id="sym-767761"></a>

## VdfTestUtils::Network::operator []

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/testUtils.h, строка 499 · prototype

```
VDF_API const Node & VdfTestUtils::Network::operator [](const std::string & nodeName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-767762"></a>

## VdfTestUtils::Network::GetNodeName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/testUtils.h, строка 505 · prototype

```
VDF_API const std::string VdfTestUtils::Network::GetNodeName(const VdfId nodeId)
```

Реализация для этой записи пока не установлена.

<a id="sym-767763"></a>

## VdfTestUtils::Network::GetConnection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/testUtils.h, строка 518 · prototype

```
VDF_API VdfConnection * VdfTestUtils::Network::GetConnection(const std::string & connectionName)
```

Реализация для этой записи пока не установлена.

<a id="sym-767764"></a>

## VdfTestUtils::Network::GetNetwork

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/testUtils.h, строка 522 · function

```
VdfNetwork & VdfTestUtils::Network::GetNetwork()
```

Границы Ctags · строки 522–522

```
522 Возвращает _network
```

<a id="sym-767765"></a>

## VdfTestUtils::Network::GetNetwork

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/testUtils.h, строка 526 · function

```
const VdfNetwork & VdfTestUtils::Network::GetNetwork() const
```

Границы Ctags · строки 526–526

```
526 Возвращает _network
```

<a id="sym-767766"></a>

## VdfTestUtils::ExecutionStatsProcessor::ExecutionStatsProcessor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/testUtils.h, строка 560 · function

```
VdfTestUtils::ExecutionStatsProcessor::ExecutionStatsProcessor()
```

AST · строки 560–560

```
560 Инициализирует — : VdfExecutionStatsProcessor()
560 Пустое тело функции.
```

<a id="sym-767767"></a>

## VdfTestUtils::ExecutionStatsProcessor::~ExecutionStatsProcessor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/testUtils.h, строка 565 · prototype

```
VDF_API VdfTestUtils::ExecutionStatsProcessor::~ExecutionStatsProcessor()
```

Реализация для этой записи пока не установлена.

<a id="sym-767768"></a>

## VdfTestUtils::ExecutionStatsProcessor::_ProcessEvent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/testUtils.h, строка 580 · prototype

```
VDF_API void VdfTestUtils::ExecutionStatsProcessor::_ProcessEvent(VdfExecutionStatsProcessor::ThreadId threadId,const VdfExecutionStats::Event & event)
```

Реализация для этой записи пока не установлена.

<a id="sym-767769"></a>

## VdfTestUtils::ExecutionStatsProcessor::_ProcessSubStat

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/testUtils.h, строка 587 · prototype

```
VDF_API void VdfTestUtils::ExecutionStatsProcessor::_ProcessSubStat(const VdfExecutionStats * stats)
```

Реализация для этой записи пока не установлена.

<a id="sym-767770"></a>

## VdfTestUtils::ExecutionStats::ExecutionStats

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/testUtils.h, строка 602 · function

```
VdfTestUtils::ExecutionStats::ExecutionStats()
```

AST · строки 602–602

```
602 Инициализирует — : _stats(std::make_unique<_ExecutionStats>())
602 Пустое тело функции.
```

<a id="sym-767771"></a>

## VdfTestUtils::ExecutionStats::~ExecutionStats

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/testUtils.h, строка 606 · function

```
VdfTestUtils::ExecutionStats::~ExecutionStats()
```

AST · строки 606–606

```
606 Пустое тело функции.
```

<a id="sym-767772"></a>

## VdfTestUtils::ExecutionStats::Log

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/testUtils.h, строка 611 · prototype

```
VDF_API void VdfTestUtils::ExecutionStats::Log(VdfExecutionStats::EventType event,VdfId nodeId,uint64_t data)
```

Реализация для этой записи пока не установлена.

<a id="sym-767773"></a>

## VdfTestUtils::ExecutionStats::LogBegin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/testUtils.h, строка 616 · prototype

```
VDF_API void VdfTestUtils::ExecutionStats::LogBegin(VdfExecutionStats::EventType event,VdfId nodeId,uint64_t data)
```

Реализация для этой записи пока не установлена.

<a id="sym-767774"></a>

## VdfTestUtils::ExecutionStats::LogEnd

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/testUtils.h, строка 624 · prototype

```
VDF_API void VdfTestUtils::ExecutionStats::LogEnd(VdfExecutionStats::EventType event,VdfId nodeId,uint64_t data)
```

Реализация для этой записи пока не установлена.

<a id="sym-767775"></a>

## VdfTestUtils::ExecutionStats::GetProcessedStats

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/testUtils.h, строка 632 · prototype

```
VDF_API void VdfTestUtils::ExecutionStats::GetProcessedStats(VdfExecutionStatsProcessor * processor) const
```

Реализация для этой записи пока не установлена.

<a id="sym-767776"></a>

## VdfTestUtils::ExecutionStats::AddSubStat

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/testUtils.h, строка 637 · prototype

```
VDF_API void VdfTestUtils::ExecutionStats::AddSubStat(VdfId nodeId)
```

Реализация для этой записи пока не установлена.

<a id="sym-767777"></a>

## VdfTestUtils::ExecutionStats::_ExecutionStats::_ExecutionStats

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/testUtils.h, строка 645 · function

```
VdfTestUtils::ExecutionStats::_ExecutionStats::_ExecutionStats()
```

AST · строки 645–645

```
645 Инициализирует — : VdfExecutionStats(&_network)
645 Пустое тело функции.
```

<a id="sym-767778"></a>

## VdfTestUtils::ExecutionStats::_ExecutionStats::~_ExecutionStats

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/testUtils.h, строка 646 · function

```
VdfTestUtils::ExecutionStats::_ExecutionStats::~_ExecutionStats()
```

AST · строки 646–646

```
646 Пустое тело функции.
```

<a id="sym-767779"></a>

## VdfTestUtils::ExecutionStats::_ExecutionStats::Log

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/testUtils.h, строка 648 · prototype

```
void VdfTestUtils::ExecutionStats::_ExecutionStats::Log(VdfExecutionStats::EventType event,VdfId nodeId,uint64_t data)
```

Реализация для этой записи пока не установлена.

<a id="sym-767780"></a>

## VdfTestUtils::ExecutionStats::_ExecutionStats::LogBegin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/testUtils.h, строка 653 · prototype

```
void VdfTestUtils::ExecutionStats::_ExecutionStats::LogBegin(VdfExecutionStats::EventType event,VdfId nodeId,uint64_t data)
```

Реализация для этой записи пока не установлена.

<a id="sym-767781"></a>

## VdfTestUtils::ExecutionStats::_ExecutionStats::LogEnd

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/testUtils.h, строка 658 · prototype

```
void VdfTestUtils::ExecutionStats::_ExecutionStats::LogEnd(VdfExecutionStats::EventType event,VdfId nodeId,uint64_t data)
```

Реализация для этой записи пока не установлена.

<a id="sym-767782"></a>

## VdfTestUtils::ExecutionStats::_ExecutionStats::AddSubStat

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/testUtils.h, строка 663 · prototype

```
void VdfTestUtils::ExecutionStats::_ExecutionStats::AddSubStat(VdfId nodeId)
```

Реализация для этой записи пока не установлена.

<a id="sym-767783"></a>

## VdfTestUtils::CreateSpeculationExecutor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/testUtils.h, строка 678 · function

```
std::unique_ptr<VdfSpeculationExecutorBase> VdfTestUtils::CreateSpeculationExecutor(const VdfSpeculationNode * speculationNode,const VdfExecutorInterface * parentExecutor)
```

AST · строки 678–696

```
682 Если (VdfIsParallelEvaluationEnabled())
683   Возвращает std::unique_ptr<VdfSpeculationExecutorBase>( new VdfSpeculationExecutor< VdfParallelSpeculationExecutorEngine, VdfParallelDataManagerVector>( speculationNode, parentExecutor))
691 Возвращает std::unique_ptr<VdfSpeculationExecutorBase>( new VdfSpeculationExecutor< VdfSpeculationExecutorEngine, VdfDataManagerVector<VdfDataManagerDeallocationMode::Background> >( speculationNode, parentExecutor))
```

<a id="sym-767784"></a>

## TF_DECLARE_PUBLIC_TOKENS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/tokens.h, строка 25 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_DECLARE_PUBLIC_TOKENS(VdfTokens,VDF_API,VDF_TOKENS)
```

[Одноимённые определения макроса](macros.md#macro-1864)

<a id="sym-767785"></a>

## Vdf_TypeDispatchTableBase::IsTypeRegistered

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/typeDispatchTable.h, строка 36 · prototype

```
VDF_API bool Vdf_TypeDispatchTableBase::IsTypeRegistered(TfType t) const
```

Реализация для этой записи пока не установлена.

<a id="sym-767786"></a>

## Vdf_TypeDispatchTableBase::_RegisterType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/typeDispatchTable.h, строка 42 · prototype

```
VDF_API bool Vdf_TypeDispatchTableBase::_RegisterType(const std::type_info & ti,void * f)
```

Реализация для этой записи пока не установлена.

<a id="sym-767787"></a>

## Vdf_TypeDispatchTableBase::_FindOrFatalError

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/typeDispatchTable.h, строка 47 · prototype

```
VDF_API void * Vdf_TypeDispatchTableBase::_FindOrFatalError(TfType t) const
```

Реализация для этой записи пока не установлена.

<a id="sym-767788"></a>

## Vdf_TypeDispatchTableBase::Vdf_TypeDispatchTableBase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/typeDispatchTable.h, строка 50 · prototype

```
VDF_API Vdf_TypeDispatchTableBase::Vdf_TypeDispatchTableBase()
```

Реализация для этой записи пока не установлена.

<a id="sym-767789"></a>

## Vdf_TypeDispatchTableBase::~Vdf_TypeDispatchTableBase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/typeDispatchTable.h, строка 53 · prototype

```
VDF_API Vdf_TypeDispatchTableBase::~Vdf_TypeDispatchTableBase()
```

Реализация для этой записи пока не установлена.

<a id="sym-767790"></a>

## VdfTypeDispatchTable::RegisterType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/typeDispatchTable.h, строка 136 · function

```
bool VdfTypeDispatchTable::RegisterType()
```

AST · строки 136–143

```
140 Объявляет — const std::type_info &ti = typeid(Type);
141 Объявляет — FnSignature *f = &Fn<Type>::Call;
142 Возвращает _RegisterType(ti, reinterpret_cast<void *>(f))
```

<a id="sym-767791"></a>

## VdfTypeDispatchTable::Call

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/typeDispatchTable.h, строка 150 · function

```
RetType VdfTypeDispatchTable::Call(TfType key,Args &&...args) const
```

AST · строки 150–154

```
152 Возвращает reinterpret_cast<FnSignature *>(this->_FindOrFatalError(key)) (std::forward<Args>(args)...)
```

<a id="sym-767792"></a>

## VdfTypedVector::VdfTypedVector

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/typedVector.h, строка 31 · function

```
VdfTypedVector::VdfTypedVector()
```

AST · строки 31–35

```
32 Операция — static_assert(sizeof(VdfTypedVector) == sizeof(VdfVector), "VdfTypedVector must have same size as VdfVector");
34 Вызывает _data.New<Vdf_VectorImplEmpty<TYPE>>(0)
```

<a id="sym-767793"></a>

## VdfTypedVector::VdfTypedVector

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/typedVector.h, строка 38 · function

```
VdfTypedVector::VdfTypedVector(const TYPE & value)
```

AST · строки 38–42

```
39 Операция — static_assert(sizeof(VdfTypedVector) == sizeof(VdfVector), "VdfTypedVector must have same size as VdfVector");
41 Вызывает _data.New<Vdf_VectorImplSingle<TYPE>>(value)
```

<a id="sym-767794"></a>

## VdfTypedVector::CreateWithSize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/typedVector.h, строка 45 · function

```
VdfTypedVector VdfTypedVector::CreateWithSize(size_t size)
```

Возвращает результат VdfTypedVector с аргументами size, _WithSize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–47

```
46 Возвращает VdfTypedVector(size, _WithSize)
```

<a id="sym-767795"></a>

## VdfTypedVector::VdfTypedVector

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/typedVector.h, строка 51 · function

```
VdfTypedVector::VdfTypedVector(size_t size,_WithSizeTag)
```

AST · строки 51–65

```
52 Операция — static_assert(sizeof(VdfTypedVector) == sizeof(VdfVector), "VdfTypedVector must have same size as VdfVector");
54 Выбор ветви — switch (size)
55   Ветка 0
56     Вызывает _data.New<Vdf_VectorImplEmpty<TYPE>>(0)
57     Выходит из ближайшего цикла или switch — break;
58   Ветка 1
59     Вызывает _data.New<Vdf_VectorImplSingle<TYPE>>()
60     Выходит из ближайшего цикла или switch — break;
61   Ветка default
62     Вызывает _data.New<Vdf_VectorImplContiguous<TYPE>>(size)
63     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-767796"></a>

## VdfIsParallelEvaluationEnabled

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/types.h, строка 38 · prototype

```
VDF_API bool VdfIsParallelEvaluationEnabled()
```

Реализация для этой записи пока не установлена.

<a id="sym-767797"></a>

## VdfVector::VdfVector

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vector.h, строка 61 · function

```
VdfVector::VdfVector(const VdfVector & rhs)
```

AST · строки 61–67

```
65 Вызывает rhs._data.Get()->NewEmpty(0, &_data)
66 Вызывает rhs._data.Get()->Clone(&_data)
```

<a id="sym-767798"></a>

## VdfVector::VdfVector

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vector.h, строка 71 · function

```
VdfVector::VdfVector(const VdfVector & rhs,const VdfMask & mask)
```

AST · строки 71–86

```
77 Вызывает rhs._data.Get()->NewEmpty(0, &_data)
81 Если (mask.IsAllOnes())
82   Вызывает rhs._data.Get()->Clone(&_data)
83 Иначе
83   Если (mask.IsAnySet())
84     Вызывает rhs._data.Get()->CloneSubset(mask, &_data)
```

<a id="sym-767799"></a>

## VdfVector::VdfVector

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vector.h, строка 94 · function

```
VdfVector::VdfVector(const VdfVector & rhs,const VdfMask & mask,ConstructBoxedCopyTag)
```

AST · строки 94–111

```
99 Если (rhs.GetSize() != mask.GetSize())
100   Вызывает TF_CODING_ERROR( "size mismatch: rhs.GetSize() (%zu) != mask.GetSize() (%zu)", rhs.GetSize(), mask.GetSize())
107 Вызывает rhs._data.Get()->NewEmpty(0, &_data)
108 Если (mask.IsAnySet())
109   Вызывает rhs._data.Get()->Box(mask.GetBits(), &_data)
```

<a id="sym-767800"></a>

## VdfVector::VdfVector

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vector.h, строка 116 · function

```
VdfVector::VdfVector(const VdfVector & rhs,size_t size)
```

AST · строки 116–127

```
120 Если (size == 0)
121   Вызывает rhs._data.Get()->NewEmpty(0, &_data)
122 Иначе
122   Если (size == 1)
123     Вызывает rhs._data.Get()->NewSingle(&_data)
124   Иначе
125     Вызывает rhs._data.Get()->NewDense(size, &_data)
```

<a id="sym-767801"></a>

## VdfVector::VdfVector

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vector.h, строка 131 · function

```
VdfVector::VdfVector(VdfVector && rhs)
```

AST · строки 131–135

```
133 Вызывает rhs._data.Get()->NewEmpty(0, &_data)
134 Вызывает rhs._data.Get()->MoveInto(&_data)
```

<a id="sym-767802"></a>

## VdfVector::~VdfVector

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vector.h, строка 139 · function

```
VdfVector::~VdfVector()
```

Передаёт управление _data.Destroy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 139–142

```
141 Вызывает _data.Destroy()
```

<a id="sym-767803"></a>

## VdfVector::GetSize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vector.h, строка 146 · function

```
size_t VdfVector::GetSize() const
```

AST · строки 146–146

```
146 Возвращает _data.Get()->GetSize()
```

<a id="sym-767804"></a>

## VdfVector::IsEmpty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vector.h, строка 150 · function

```
bool VdfVector::IsEmpty() const
```

AST · строки 150–150

```
150 Возвращает GetSize() == 0
```

<a id="sym-767805"></a>

## VdfVector::GetNumStoredElements

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vector.h, строка 154 · function

```
size_t VdfVector::GetNumStoredElements() const
```

AST · строки 154–157

```
156 Возвращает _data.Get()->GetNumStoredElements()
```

<a id="sym-767806"></a>

## VdfVector::Set

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vector.h, строка 162 · function

```
void VdfVector::Set(TYPE && data)
```

AST · строки 162–172

```
167 Операция — using T = typename std::decay<TYPE>::type;
169 Вызывает _CheckType<T>()
170 Вызывает _data.Destroy()
171 Вызывает _data.New<Vdf_VectorImplSingle<T>>(std::forward<TYPE>(data))
```

<a id="sym-767807"></a>

## VdfVector::Set

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vector.h, строка 177 · function

```
void VdfVector::Set(const Vdf_BoxedContainer<TYPE> & data)
```

AST · строки 177–182

```
179 Вызывает _CheckType<TYPE>()
180 Вызывает _data.Destroy()
181 Вызывает _data.New<Vdf_VectorImplBoxed<TYPE>>(data)
```

<a id="sym-767808"></a>

## VdfVector::Set

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vector.h, строка 189 · function

```
void VdfVector::Set(Vdf_BoxedContainer<TYPE> & data)
```

AST · строки 189–193

```
191 Объявляет — const Vdf_BoxedContainer<TYPE> &cdata = data;
192 Вызывает this->Set(cdata)
```

<a id="sym-767809"></a>

## VdfVector::Set

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vector.h, строка 195 · function

```
void VdfVector::Set(const Vdf_BoxedContainer<TYPE> && data)
```

AST · строки 195–199

```
197 Объявляет — const Vdf_BoxedContainer<TYPE> &cdata = data;
198 Вызывает this->Set(cdata)
```

<a id="sym-767810"></a>

## VdfVector::Set

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vector.h, строка 204 · function

```
void VdfVector::Set(Vdf_BoxedContainer<TYPE> && data)
```

AST · строки 204–209

```
206 Вызывает _CheckType<TYPE>()
207 Вызывает _data.Destroy()
208 Вызывает _data.New<Vdf_VectorImplBoxed<TYPE>>(std::move(data))
```

<a id="sym-767811"></a>

## VdfVector::Resize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vector.h, строка 218 · function

```
void VdfVector::Resize(size_t size)
```

AST · строки 218–235

```
220 Вызывает _CheckType<TYPE>()
222 Вызывает _data.Destroy()
229 Если (size == 0)
230   Вызывает _data.New< Vdf_VectorImplEmpty<TYPE> >(0)
231 Иначе
231   Если (size == 1)
232     Вызывает _data.New< Vdf_VectorImplSingle<TYPE> >()
233   Иначе
234     Вызывает _data.New< Vdf_VectorImplContiguous<TYPE> >(size)
```

<a id="sym-767812"></a>

## VdfVector::Resize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vector.h, строка 244 · function

```
void VdfVector::Resize(const VdfMask::Bits & bits)
```

AST · строки 244–265

```
246 Вызывает _CheckType<TYPE>()
248 Вызывает _data.Destroy()
255 Объявляет — const size_t size = bits.GetSize();
257 Если (size == 0)
258   Вызывает _data.New< Vdf_VectorImplEmpty<TYPE> >(0)
259 Иначе
259   Если (size == 1)
260     Вызывает _data.New< Vdf_VectorImplSingle<TYPE> >()
261   Иначе
261     Если (bits.AreAllUnset())
262       Вызывает _data.New< Vdf_VectorImplEmpty<TYPE> >(size)
263     Иначе
264       Вызывает _data.New< Vdf_VectorImplContiguous<TYPE> >(bits)
```

<a id="sym-767813"></a>

## VdfVector::Copy

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vector.h, строка 274 · function

```
void VdfVector::Copy(const VdfVector & rhs,const VdfMask & mask)
```

AST · строки 274–303

```
276 Вызывает _CheckType(rhs)
279 Если (ARCH_UNLIKELY(_data.Get()->GetInfo().ownership == Vdf_VectorData::Info::Ownership::Shared))
281   Вызывает Vdf_VectorImplShared::Detach(&_data)
286 Если (mask.IsAllOnes())
287   Вызывает rhs._data.Get()->Clone(&_data)
290 Иначе
290   Если (mask.IsAnySet())
291     Вызывает rhs._data.Get()->CloneSubset(mask, &_data)
299   Иначе
300     Вызывает _data.Destroy()
301     Вызывает rhs._data.Get()->NewEmpty(mask.GetSize(), &_data)
```

<a id="sym-767814"></a>

## VdfVector::Merge

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vector.h, строка 312 · prototype

```
VDF_API void VdfVector::Merge(const VdfVector & rhs,const VdfMask::Bits & bits)
```

Реализация для этой записи пока не установлена.

<a id="sym-767815"></a>

## VdfVector::Merge

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vector.h, строка 316 · function

```
void VdfVector::Merge(const VdfVector & rhs,const VdfMask & mask)
```

AST · строки 316–318

```
317 Вызывает Merge(rhs, mask.GetBits())
```

<a id="sym-767816"></a>

## VdfVector::Share

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vector.h, строка 327 · function

```
bool VdfVector::Share() const
```

AST · строки 327–344

```
330 Если (!_data.Get()->IsSharable())
331   Возвращает false
336 Объявляет — Vdf_VectorData::DataHolder tmp;
337 Вызывает tmp.New<Vdf_VectorImplShared>(&_data)
340 Вызывает tmp.Get()->MoveInto(&_data)
341 Вызывает tmp.Destroy()
343 Возвращает true
```

<a id="sym-767817"></a>

## VdfVector::IsShared

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vector.h, строка 350 · function

```
bool VdfVector::IsShared() const
```

AST · строки 350–354

```
352 Возвращает _data.Get()->GetInfo().ownership == Vdf_VectorData::Info::Ownership::Shared
```

<a id="sym-767818"></a>

## VdfVector::IsSharable

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vector.h, строка 358 · function

```
bool VdfVector::IsSharable() const
```

AST · строки 358–361

```
360 Возвращает _data.Get()->IsSharable()
```

<a id="sym-767819"></a>

## VdfVector::ExtractAsVtArray

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vector.h, строка 370 · function

```
VtArray<T> VdfVector::ExtractAsVtArray(const size_t size,const int offset) const
```

AST · строки 370–397

```
372 Объявляет — Vdf_VectorData* data = _data.Get();
373 Объявляет — const Vdf_VectorData::Info& info = data->GetInfo();
375 Если (ARCH_UNLIKELY(info.compressedIndexMapping))
376   Возвращает _DecompressAsVtArray( reinterpret_cast<T *>(info.data), *info.compressedIndexMapping, size, offset)
384 Объявляет — T *access;
385 Если (info.layout == Vdf_VectorData::Info::Layout::Boxed)
386   Операция — using BoxedVectorType = Vdf_BoxedContainer<T>;
387   Записывает в access значение reinterpret_cast<BoxedVectorType *>(info.data)->data()
388 Иначе
389   Записывает в access значение reinterpret_cast<T *>(info.data) - info.first
392 Обновляет access операцией += с offset
394 Возвращает info.ownership == Vdf_VectorData::Info::Ownership::Shared ? VtArray<T>(data->GetSharedSource(), access, size) : VtArray<T>(access, access + size)
```

<a id="sym-767820"></a>

## VdfVector::ReadWriteAccessor::ReadWriteAccessor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vector.h, строка 408 · prototype

```
VdfVector::ReadWriteAccessor::ReadWriteAccessor()
```

Явное объявление · строки 408–408

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-767821"></a>

## VdfVector::ReadWriteAccessor::IsEmpty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vector.h, строка 412 · function

```
bool VdfVector::ReadWriteAccessor::IsEmpty() const
```

Возвращает результат _accessor.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 412–412

```
412 Возвращает _accessor.IsEmpty()
```

<a id="sym-767822"></a>

## VdfVector::ReadWriteAccessor::GetNumValues

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vector.h, строка 416 · function

```
size_t VdfVector::ReadWriteAccessor::GetNumValues() const
```

Возвращает результат _accessor.GetNumValues без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 416–416

```
416 Возвращает _accessor.GetNumValues()
```

<a id="sym-767823"></a>

## VdfVector::ReadWriteAccessor::IsBoxed

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vector.h, строка 421 · function

```
bool VdfVector::ReadWriteAccessor::IsBoxed() const
```

Возвращает результат _accessor.IsBoxed без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 421–421

```
421 Возвращает _accessor.IsBoxed()
```

<a id="sym-767824"></a>

## VdfVector::ReadWriteAccessor::operator []

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vector.h, строка 425 · function

```
TYPE & VdfVector::ReadWriteAccessor::operator [](size_t i) const
```

Возвращает результат индексирования _accessor значением i. Проверка допустимости индекса внутри оператора [] зависит от типа _accessor.

Границы Ctags · строки 425–425

```
425 Возвращает _accessor[i]
```

<a id="sym-767825"></a>

## VdfVector::ReadWriteAccessor::ReadWriteAccessor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vector.h, строка 433 · function

```
VdfVector::ReadWriteAccessor::ReadWriteAccessor(Vdf_VectorData * data,const Vdf_VectorData::Info & info)
```

AST · строки 433–437

```
435 Инициализирует — : _accessor(data, info)
437 Пустое тело функции.
```

<a id="sym-767826"></a>

## VdfVector::GetReadWriteAccessor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vector.h, строка 449 · function

```
ReadWriteAccessor<TYPE> VdfVector::GetReadWriteAccessor() const
```

AST · строки 449–463

```
451 Объявляет — Vdf_VectorData::Info info = _data.Get()->GetInfo();
453 Если (ARCH_UNLIKELY(info.ownership == Vdf_VectorData::Info::Ownership::Shared))
456   Вызывает Vdf_VectorImplShared::Detach(&_data)
459   Записывает в info значение _data.Get()->GetInfo()
462 Возвращает ReadWriteAccessor<TYPE>(_data.Get(), info)
```

<a id="sym-767827"></a>

## VdfVector::ReadAccessor::ReadAccessor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vector.h, строка 474 · prototype

```
VdfVector::ReadAccessor::ReadAccessor()
```

Явное объявление · строки 474–474

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-767828"></a>

## VdfVector::ReadAccessor::IsEmpty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vector.h, строка 478 · function

```
bool VdfVector::ReadAccessor::IsEmpty() const
```

Возвращает результат _accessor.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 478–478

```
478 Возвращает _accessor.IsEmpty()
```

<a id="sym-767829"></a>

## VdfVector::ReadAccessor::GetNumValues

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vector.h, строка 482 · function

```
size_t VdfVector::ReadAccessor::GetNumValues() const
```

Возвращает результат _accessor.GetNumValues без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 482–482

```
482 Возвращает _accessor.GetNumValues()
```

<a id="sym-767830"></a>

## VdfVector::ReadAccessor::IsBoxed

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vector.h, строка 487 · function

```
bool VdfVector::ReadAccessor::IsBoxed() const
```

Возвращает результат _accessor.IsBoxed без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 487–487

```
487 Возвращает _accessor.IsBoxed()
```

<a id="sym-767831"></a>

## VdfVector::ReadAccessor::operator []

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vector.h, строка 491 · function

```
const TYPE & VdfVector::ReadAccessor::operator [](size_t i) const
```

Возвращает результат индексирования _accessor значением i. Проверка допустимости индекса внутри оператора [] зависит от типа _accessor.

Границы Ctags · строки 491–491

```
491 Возвращает _accessor[i]
```

<a id="sym-767832"></a>

## VdfVector::ReadAccessor::ReadAccessor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vector.h, строка 499 · function

```
VdfVector::ReadAccessor::ReadAccessor(Vdf_VectorData * data,const Vdf_VectorData::Info & info)
```

AST · строки 499–503

```
501 Инициализирует — : _accessor(data, info)
503 Пустое тело функции.
```

<a id="sym-767833"></a>

## VdfVector::GetReadAccessor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vector.h, строка 514 · function

```
ReadAccessor<TYPE> VdfVector::GetReadAccessor() const
```

AST · строки 514–517

```
516 Возвращает ReadAccessor<TYPE>(_data.Get(), _data.Get()->GetInfo())
```

<a id="sym-767834"></a>

## VdfVector::GetSubrangeAccessor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vector.h, строка 525 · function

```
Vdf_VectorSubrangeAccessor<TYPE> VdfVector::GetSubrangeAccessor() const
```

AST · строки 525–529

```
527 Возвращает Vdf_VectorSubrangeAccessor<TYPE>( _data.Get(), _data.Get()->GetInfo())
```

<a id="sym-767835"></a>

## VdfVector::Holds

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vector.h, строка 534 · function

```
bool VdfVector::Holds() const
```

AST · строки 534–541

```
536 Операция — static_assert( !Vdf_IsBoxedContainer<TYPE>, "VdfVector::Holds cannot check for boxed-ness");
540 Возвращает TfSafeTypeCompare(_GetTypeInfo(), typeid(TYPE))
```

<a id="sym-767836"></a>

## VdfVector::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vector.h, строка 549 · function

```
VdfVector & VdfVector::operator =(const VdfVector & rhs)
```

Границы Ctags · строки 549–559

```
551 Если (&rhs == this)
552   Возвращает *this
554 Вызывает _CheckType(rhs)
556 Вызывает rhs._data.Get()->Clone(&_data)
558 Возвращает *this
```

<a id="sym-767837"></a>

## VdfVector::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vector.h, строка 566 · function

```
VdfVector & VdfVector::operator =(VdfVector && rhs)
```

Границы Ctags · строки 566–576

```
568 Если (&rhs == this)
569   Возвращает *this
571 Вызывает _CheckType(rhs)
573 Вызывает rhs._data.Get()->MoveInto(&_data)
575 Возвращает *this
```

<a id="sym-767838"></a>

## VdfVector::EstimateElementMemory

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vector.h, строка 585 · function

```
size_t VdfVector::EstimateElementMemory() const
```

AST · строки 585–588

```
587 Возвращает _data.Get()->EstimateElementMemory()
```

<a id="sym-767839"></a>

## VdfVector::DebugPrintable::DebugPrintable

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vector.h, строка 612 · function

```
VdfVector::DebugPrintable::DebugPrintable(const Vdf_VectorData * data,const VdfMask & mask)
```

AST · строки 612–614

```
612 Инициализирует — : _data(data), _mask(mask)
614 Пустое тело функции.
```

<a id="sym-767840"></a>

## VdfVector::GetDebugPrintable

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vector.h, строка 627 · function

```
DebugPrintable VdfVector::GetDebugPrintable(const VdfMask & mask) const
```

AST · строки 627–630

```
629 Возвращает DebugPrintable(_data.Get(), mask)
```

<a id="sym-767841"></a>

## VdfVector::VdfVector

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vector.h, строка 640 · function

```
VdfVector::VdfVector()
```

AST · строки 640–644

```
641 Пустое тело функции.
```

<a id="sym-767842"></a>

## VdfVector::_DecompressAsVtArray

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vector.h, строка 653 · function

```
VtArray<T> VdfVector::_DecompressAsVtArray(const T * const access,const Vdf_CompressedIndexMapping & indexMapping,const size_t size,const int offset)
```

AST · строки 653–670

```
659 Объявляет — VtArray<T> array;
664 Если (size_t dataIdx; _ComputeCompressedExtractionIndex( indexMapping, size, offset, &dataIdx))
666   Объявляет — const T* const src = access + dataIdx;
667   Вызывает array.assign(src, src+size)
669 Возвращает array
```

<a id="sym-767843"></a>

## VdfVector::_ComputeCompressedExtractionIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vector.h, строка 678 · prototype

```
VDF_API bool VdfVector::_ComputeCompressedExtractionIndex(const Vdf_CompressedIndexMapping & indexMapping,size_t size,int offset,size_t * dataIdx)
```

Реализация для этой записи пока не установлена.

<a id="sym-767844"></a>

## VdfVector::_PostTypeError

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vector.h, строка 686 · prototype

```
VDF_API void VdfVector::_PostTypeError(const std::type_info & thisTypeInfo,const std::type_info & otherTypeInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-767845"></a>

## VdfVector::_CheckType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vector.h, строка 690 · function

```
void VdfVector::_CheckType(const std::type_info & otherTypeInfo) const
```

AST · строки 690–697

```
693 Объявляет — const std::type_info &thisTypeInfo = _GetTypeInfo();
694 Если (!TfSafeTypeCompare(thisTypeInfo, otherTypeInfo))
695   Вызывает _PostTypeError(thisTypeInfo, otherTypeInfo)
```

<a id="sym-767846"></a>

## VdfVector::_CheckType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vector.h, строка 699 · function

```
void VdfVector::_CheckType(const VdfVector & rhs) const
```

AST · строки 699–702

```
701 Вызывает _CheckType(rhs._GetTypeInfo())
```

<a id="sym-767847"></a>

## VdfVector::_CheckType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vector.h, строка 705 · function

```
void VdfVector::_CheckType() const
```

AST · строки 705–708

```
707 Вызывает _CheckType(typeid(TYPE))
```

<a id="sym-767848"></a>

## VdfVector::_GetTypeInfo

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vector.h, строка 710 · function

```
const std::type_info & VdfVector::_GetTypeInfo() const
```

Границы Ctags · строки 710–713

```
712 Возвращает _data.Get()->GetTypeInfo()
```

<a id="sym-767849"></a>

## Vdf_VectorAccessor::Vdf_VectorAccessor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorAccessor.h, строка 36 · function

```
Vdf_VectorAccessor::Vdf_VectorAccessor()
```

AST · строки 36–39

```
36 Инициализирует — : _numValues(0), _boxed(false)
39 Пустое тело функции.
```

<a id="sym-767850"></a>

## Vdf_VectorAccessor::Vdf_VectorAccessor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorAccessor.h, строка 43 · function

```
Vdf_VectorAccessor::Vdf_VectorAccessor(Vdf_VectorData * data,const Vdf_VectorData::Info & info)
```

AST · строки 43–84

```
46 Инициализирует — : _boxed(info.layout == Vdf_VectorData::Info::Layout::Boxed)
48 Объявляет — const std::type_info &haveType = data->GetTypeInfo();
50 Если (ARCH_UNLIKELY(!TfSafeTypeCompare(haveType, typeid(T))))
51   Вызывает TF_FATAL_ERROR( "Invalid type.  Vector is holding %s, tried to use as %s", ArchGetDemangled(haveType).c_str(), ArchGetDemangled(typeid(T)).c_str())
58 Записывает в _indexMapping значение nullptr
59 Если (ARCH_UNLIKELY(info.compressedIndexMapping))
60   Записывает в _numValues значение info.size
61   Записывает в _data значение (T *)info.data
62   Записывает в _indexMapping значение info.compressedIndexMapping
63   Записывает в _indexMappingHint значение 0
67 Иначе
67   Если (!_boxed)
68     Записывает в _numValues значение info.size
69     Записывает в _data значение (T *)info.data - info.first
73   Иначе
75     Вызывает TF_DEV_AXIOM( !info.compressedIndexMapping && info.size == 1 && info.first == 0 && info.last == 0)
79     Операция — using BoxedVectorType = Vdf_BoxedContainer<T>;
80     Объявляет — BoxedVectorType *boxedVector = (BoxedVectorType *)info.data;
81     Записывает в _numValues значение boxedVector->size()
82     Записывает в _data значение boxedVector->data()
```

<a id="sym-767851"></a>

## Vdf_VectorAccessor::IsEmpty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorAccessor.h, строка 88 · function

```
bool Vdf_VectorAccessor::IsEmpty() const
```

Результат определяет оператор == для левого операнда _numValues и правого операнда 0.

AST · строки 88–88

```
88 Возвращает _numValues == 0
```

<a id="sym-767852"></a>

## Vdf_VectorAccessor::GetNumValues

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorAccessor.h, строка 92 · function

```
size_t Vdf_VectorAccessor::GetNumValues() const
```

AST · строки 92–92

```
92 Возвращает _numValues
```

<a id="sym-767853"></a>

## Vdf_VectorAccessor::IsBoxed

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorAccessor.h, строка 97 · function

```
bool Vdf_VectorAccessor::IsBoxed() const
```

AST · строки 97–97

```
97 Возвращает _boxed
```

<a id="sym-767854"></a>

## Vdf_VectorAccessor::operator []

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorAccessor.h, строка 101 · function

```
T & Vdf_VectorAccessor::operator [](size_t idx) const
```

Границы Ctags · строки 101–106

```
102 Если (ARCH_UNLIKELY(_indexMapping))
103   Записывает в idx значение _indexMapping->FindDataIndex(idx, &_indexMappingHint)
105 Возвращает _data[idx]
```

<a id="sym-767855"></a>

## Vdf_VectorData::Vdf_VectorData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorData.h, строка 44 · prototype

```
Vdf_VectorData::Vdf_VectorData()
```

Явное объявление · строки 44–44

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-767856"></a>

## Vdf_VectorData::Vdf_VectorData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorData.h, строка 51 · prototype

```
Vdf_VectorData::Vdf_VectorData(const Vdf_VectorData &)
```

Явное объявление · строки 51–51

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-767857"></a>

## Vdf_VectorData::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorData.h, строка 52 · prototype

```
Vdf_VectorData & Vdf_VectorData::operator =(const Vdf_VectorData &)
```

Явное объявление · строки 52–52

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-767858"></a>

## Vdf_VectorData::Vdf_VectorData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorData.h, строка 54 · prototype

```
Vdf_VectorData::Vdf_VectorData(Vdf_VectorData &&)
```

Явное объявление · строки 54–54

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-767859"></a>

## Vdf_VectorData::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorData.h, строка 55 · prototype

```
Vdf_VectorData & Vdf_VectorData::operator =(Vdf_VectorData &&)
```

Явное объявление · строки 55–55

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-767860"></a>

## Vdf_VectorData::~Vdf_VectorData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorData.h, строка 58 · prototype

```
VDF_API Vdf_VectorData::~Vdf_VectorData()
```

Реализация для этой записи пока не установлена.

<a id="sym-767861"></a>

## Vdf_VectorData::GetTypeInfo

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorData.h, строка 62 · prototype

```
const std::type_info & Vdf_VectorData::GetTypeInfo() const
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-767862"></a>

## Vdf_VectorData::NewEmpty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorData.h, строка 69 · prototype

```
void Vdf_VectorData::NewEmpty(size_t size,DataHolder * destData) const
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-767863"></a>

## Vdf_VectorData::NewSingle

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorData.h, строка 76 · prototype

```
void Vdf_VectorData::NewSingle(DataHolder * destData) const
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-767864"></a>

## Vdf_VectorData::NewSparse

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorData.h, строка 83 · prototype

```
void Vdf_VectorData::NewSparse(size_t size,size_t first,size_t last,DataHolder * destData) const
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-767865"></a>

## Vdf_VectorData::NewDense

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorData.h, строка 91 · prototype

```
void Vdf_VectorData::NewDense(size_t size,DataHolder * destData) const
```

Явное объявление · строки 91–91

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-767866"></a>

## Vdf_VectorData::MoveInto

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorData.h, строка 98 · prototype

```
void Vdf_VectorData::MoveInto(DataHolder * destData)
```

Явное объявление · строки 98–98

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-767867"></a>

## Vdf_VectorData::Clone

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorData.h, строка 104 · prototype

```
void Vdf_VectorData::Clone(DataHolder * destData) const
```

Явное объявление · строки 104–104

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-767868"></a>

## Vdf_VectorData::CloneSubset

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorData.h, строка 111 · prototype

```
void Vdf_VectorData::CloneSubset(const VdfMask & mask,DataHolder * destData) const
```

Явное объявление · строки 111–111

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-767869"></a>

## Vdf_VectorData::Box

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorData.h, строка 123 · prototype

```
void Vdf_VectorData::Box(const VdfMask::Bits & bits,DataHolder * destData) const
```

Явное объявление · строки 123–123

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-767870"></a>

## Vdf_VectorData::Merge

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorData.h, строка 130 · prototype

```
void Vdf_VectorData::Merge(const VdfMask::Bits & bits,DataHolder * destData) const
```

Явное объявление · строки 130–130

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-767871"></a>

## Vdf_VectorData::Expand

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorData.h, строка 137 · prototype

```
VDF_API void Vdf_VectorData::Expand(size_t first,size_t last)
```

Реализация для этой записи пока не установлена.

<a id="sym-767872"></a>

## Vdf_VectorData::GetSize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorData.h, строка 142 · prototype

```
size_t Vdf_VectorData::GetSize() const
```

Явное объявление · строки 142–142

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-767873"></a>

## Vdf_VectorData::GetNumStoredElements

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorData.h, строка 146 · prototype

```
size_t Vdf_VectorData::GetNumStoredElements() const
```

Явное объявление · строки 146–146

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-767874"></a>

## Vdf_VectorData::GetSharedSource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorData.h, строка 153 · prototype

```
VDF_API Vt_ArrayForeignDataSource * Vdf_VectorData::GetSharedSource() const
```

Реализация для этой записи пока не установлена.

<a id="sym-767875"></a>

## Vdf_VectorData::IsSharable

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorData.h, строка 158 · prototype

```
VDF_API bool Vdf_VectorData::IsSharable() const
```

Реализация для этой записи пока не установлена.

<a id="sym-767876"></a>

## Vdf_VectorData::Info::Info

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorData.h, строка 175 · function

```
Vdf_VectorData::Info::Info(void * data_,size_t size_,size_t first_=0,size_t last_=0,Vdf_CompressedIndexMapping * compressedIndexMapping_=NULL,Layout layout_=Info::Layout::Unboxed,Ownership ownership_=Info::Ownership::Exclusive)
```

AST · строки 175–190

```
182 Инициализирует — : data(data_), size(size_), first(first_), last(last_), compressedIndexMapping(compressedIndexMapping_), layout(layout_), ownership(ownership_)
190 Пустое тело функции.
```

<a id="sym-767877"></a>

## Vdf_VectorData::GetInfo

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorData.h, строка 216 · prototype

```
Info Vdf_VectorData::GetInfo()
```

Явное объявление · строки 216–216

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-767878"></a>

## Vdf_VectorData::EstimateElementMemory

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorData.h, строка 221 · prototype

```
size_t Vdf_VectorData::EstimateElementMemory() const
```

Явное объявление · строки 221–221

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-767879"></a>

## Vdf_VectorData::ShouldStoreCompressed

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorData.h, строка 232 · prototype

```
VDF_API bool Vdf_VectorData::ShouldStoreCompressed(const VdfMask::Bits & bits,int elementSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-767880"></a>

## Vdf_VectorData::DebugPrint

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorData.h, строка 241 · prototype

```
VDF_API void Vdf_VectorData::DebugPrint(const VdfMask & mask,std::ostream * o) const
```

Реализация для этой записи пока не установлена.

<a id="sym-767881"></a>

## Vdf_VectorDataTyped::GetTypeInfo

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorDataTyped.h, строка 31 · function

```
const std::type_info & Vdf_VectorDataTyped::GetTypeInfo() const
```

Возвращает результат typeid с аргументами TYPE. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 31–34

```
33 Возвращает typeid(TYPE)
```

<a id="sym-767882"></a>

## Vdf_VectorDataTyped::NewEmpty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorDataTyped.h, строка 36 · function

```
void Vdf_VectorDataTyped::NewEmpty(size_t size,DataHolder * destData) const
```

AST · строки 36–39

```
38 Вызывает destData->New< Vdf_VectorImplEmpty<TYPE> >(size)
```

<a id="sym-767883"></a>

## Vdf_VectorDataTyped::NewSingle

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorDataTyped.h, строка 41 · function

```
void Vdf_VectorDataTyped::NewSingle(DataHolder * destData) const
```

AST · строки 41–44

```
43 Вызывает destData->New< Vdf_VectorImplSingle<TYPE> >()
```

<a id="sym-767884"></a>

## Vdf_VectorDataTyped::NewSparse

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorDataTyped.h, строка 46 · function

```
void Vdf_VectorDataTyped::NewSparse(size_t size,size_t first,size_t last,DataHolder * destData) const
```

AST · строки 46–51

```
50 Вызывает destData->New< Vdf_VectorImplContiguous<TYPE> >(size, first, last)
```

<a id="sym-767885"></a>

## Vdf_VectorDataTyped::NewDense

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorDataTyped.h, строка 53 · function

```
void Vdf_VectorDataTyped::NewDense(size_t size,DataHolder * destData) const
```

AST · строки 53–56

```
55 Вызывает destData->New< Vdf_VectorImplContiguous<TYPE> >(size)
```

<a id="sym-767886"></a>

## Vdf_VectorDataTyped::EstimateElementMemory

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorDataTyped.h, строка 58 · function

```
size_t Vdf_VectorDataTyped::EstimateElementMemory() const
```

Возвращает результат sizeof с аргументами TYPE. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–64

```
63 Возвращает sizeof(TYPE)
```

<a id="sym-767887"></a>

## Vdf_VectorImplBoxed::Vdf_VectorImplBoxed

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorImpl_Boxed.h, строка 32 · function

```
Vdf_VectorImplBoxed::Vdf_VectorImplBoxed(const Vdf_BoxedContainer<T> & box)
```

AST · строки 32–34

```
33 Инициализирует — : _box(box)
34 Пустое тело функции.
```

<a id="sym-767888"></a>

## Vdf_VectorImplBoxed::Vdf_VectorImplBoxed

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorImpl_Boxed.h, строка 36 · function

```
Vdf_VectorImplBoxed::Vdf_VectorImplBoxed(Vdf_BoxedContainer<T> && box)
```

AST · строки 36–38

```
37 Инициализирует — : _box(std::move(box))
38 Пустое тело функции.
```

<a id="sym-767889"></a>

## Vdf_VectorImplBoxed::Vdf_VectorImplBoxed

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorImpl_Boxed.h, строка 40 · function

```
Vdf_VectorImplBoxed::Vdf_VectorImplBoxed(const Vdf_VectorImplBoxed & o)
```

AST · строки 40–42

```
41 Инициализирует — : Vdf_VectorImplBoxed(o._box)
42 Пустое тело функции.
```

<a id="sym-767890"></a>

## Vdf_VectorImplBoxed::Vdf_VectorImplBoxed

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorImpl_Boxed.h, строка 44 · function

```
Vdf_VectorImplBoxed::Vdf_VectorImplBoxed(Vdf_VectorImplBoxed && o)
```

AST · строки 44–46

```
45 Инициализирует — : Vdf_VectorImplBoxed(std::move(o._box))
46 Пустое тело функции.
```

<a id="sym-767891"></a>

## Vdf_VectorImplBoxed::~Vdf_VectorImplBoxed

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorImpl_Boxed.h, строка 48 · prototype

```
Vdf_VectorImplBoxed::~Vdf_VectorImplBoxed()
```

Явное объявление · строки 48–48

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-767892"></a>

## Vdf_VectorImplBoxed::MoveInto

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorImpl_Boxed.h, строка 50 · function

```
void Vdf_VectorImplBoxed::MoveInto(Vdf_VectorData::DataHolder * destData)
```

AST · строки 50–54

```
51 Объявляет — TfAutoMallocTag tag("Vdf", __ARCH_PRETTY_FUNCTION__);
52 Вызывает destData->Destroy()
53 Вызывает destData->New< Vdf_VectorImplBoxed >(std::move(*this))
```

<a id="sym-767893"></a>

## Vdf_VectorImplBoxed::Clone

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorImpl_Boxed.h, строка 56 · function

```
void Vdf_VectorImplBoxed::Clone(Vdf_VectorData::DataHolder * destData) const
```

AST · строки 56–60

```
57 Объявляет — TfAutoMallocTag tag("Vdf", __ARCH_PRETTY_FUNCTION__);
58 Вызывает destData->Destroy()
59 Вызывает destData->New< Vdf_VectorImplBoxed >(*this)
```

<a id="sym-767894"></a>

## Vdf_VectorImplBoxed::CloneSubset

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorImpl_Boxed.h, строка 62 · function

```
void Vdf_VectorImplBoxed::CloneSubset(const VdfMask & mask,Vdf_VectorData::DataHolder * destData) const
```

Передаёт управление Clone с аргументами destData. Сам вызов записан как отдельная инструкция.

AST · строки 62–68

```
67 Вызывает Clone(destData)
```

<a id="sym-767895"></a>

## Vdf_VectorImplBoxed::Box

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorImpl_Boxed.h, строка 70 · function

```
void Vdf_VectorImplBoxed::Box(const VdfMask::Bits & bits,Vdf_VectorData::DataHolder * destData) const
```

AST · строки 70–81

```
73 Объявляет — TfAutoMallocTag tag("Vdf", __ARCH_PRETTY_FUNCTION__);
75 Вызывает destData->Destroy()
76 Если (bits.GetSize() == 1 && bits.AreAllSet())
77   Вызывает destData->New< Vdf_VectorImplBoxed >(*this)
78 Иначе
79   Вызывает destData->New< Vdf_VectorImplEmpty<T> >(1)
```

<a id="sym-767896"></a>

## Vdf_VectorImplBoxed::Merge

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorImpl_Boxed.h, строка 83 · function

```
void Vdf_VectorImplBoxed::Merge(const VdfMask::Bits & bits,Vdf_VectorData::DataHolder * destData) const
```

AST · строки 83–90

```
87 Если (bits.AreAllSet())
88   Вызывает Clone(destData)
```

<a id="sym-767897"></a>

## Vdf_VectorImplBoxed::GetSize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorImpl_Boxed.h, строка 92 · function

```
size_t Vdf_VectorImplBoxed::GetSize() const
```

AST · строки 92–94

```
93 Возвращает 1
```

<a id="sym-767898"></a>

## Vdf_VectorImplBoxed::GetNumStoredElements

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorImpl_Boxed.h, строка 96 · function

```
size_t Vdf_VectorImplBoxed::GetNumStoredElements() const
```

AST · строки 96–98

```
97 Возвращает 1
```

<a id="sym-767899"></a>

## Vdf_VectorImplBoxed::IsSharable

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorImpl_Boxed.h, строка 100 · function

```
bool Vdf_VectorImplBoxed::IsSharable() const
```

AST · строки 100–102

```
101 Возвращает _box.size() >= Vdf_VectorData::_VectorSharingSize
```

<a id="sym-767900"></a>

## Vdf_VectorImplBoxed::EstimateElementMemory

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorImpl_Boxed.h, строка 104 · function

```
size_t Vdf_VectorImplBoxed::EstimateElementMemory() const
```

AST · строки 104–115

```
107 Объявляет — size_t elementSize = VdfEstimateSize(_box);
108 Если (!_box.empty())
109   Обновляет elementSize операцией += с VdfEstimateSize(_box[0]) * _box.size() + VdfEstimateSize(Vdf_BoxedRanges::Range{}) * _box.GetRanges().GetNumRanges()
114 Возвращает elementSize
```

<a id="sym-767901"></a>

## Vdf_VectorImplBoxed::GetInfo

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorImpl_Boxed.h, строка 117 · function

```
Vdf_VectorData::Info Vdf_VectorImplBoxed::GetInfo()
```

Возвращает результат Vdf_VectorData::Info с аргументами  /* data = */ &_box, /* size = */ 1, /* first = */ 0, /* last = */ 0, /* compressedIndexMapping = */ nullptr, /* layout = */ Vdf_VectorData::Info::Layout::Boxed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 117–125

```
118 Возвращает Vdf_VectorData::Info( /* data = */ &_box, /* size = */ 1, /* first = */ 0, /* last = */ 0, /* compressedIndexMapping = */ nullptr, /* layout = */ Vdf_VectorData::Info::Layout::Boxed)
```

<a id="sym-767902"></a>

## Vdf_VectorImplCompressed::Vdf_VectorImplCompressed

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorImpl_Compressed.h, строка 43 · function

```
Vdf_VectorImplCompressed::Vdf_VectorImplCompressed(const TYPE * data,const VdfMask::Bits & bits)
```

AST · строки 43–48

```
43 Инициализирует — : _compressedIndexMapping(new Vdf_CompressedIndexMapping())
46 Вызывает _AllocateSpace(bits)
47 Вызывает _Initialize(data, bits)
```

<a id="sym-767903"></a>

## Vdf_VectorImplCompressed::Vdf_VectorImplCompressed

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorImpl_Compressed.h, строка 51 · function

```
Vdf_VectorImplCompressed::Vdf_VectorImplCompressed(const VdfMask::Bits & bits)
```

AST · строки 51–56

```
51 Инициализирует — : _compressedIndexMapping(new Vdf_CompressedIndexMapping())
54 Вызывает _AllocateSpace(bits)
55 Вызывает _Initialize(NULL, bits)
```

<a id="sym-767904"></a>

## Vdf_VectorImplCompressed::Vdf_VectorImplCompressed

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorImpl_Compressed.h, строка 58 · prototype

```
Vdf_VectorImplCompressed::Vdf_VectorImplCompressed(const Vdf_VectorImplCompressed & rhs)
```

[Разбор связанной реализации](symbols-0768.md#sym-767918)

<a id="sym-767905"></a>

## Vdf_VectorImplCompressed::Vdf_VectorImplCompressed

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorImpl_Compressed.h, строка 61 · function

```
Vdf_VectorImplCompressed::Vdf_VectorImplCompressed(Vdf_VectorImplCompressed && sourceData)
```

AST · строки 61–69

```
61 Инициализирует — : _data(sourceData._data), _logicalSize(sourceData._logicalSize), _compressedIndexMapping(sourceData._compressedIndexMapping)
66 Записывает в sourceData._data значение NULL
67 Записывает в sourceData._logicalSize значение 0
68 Записывает в sourceData._compressedIndexMapping значение NULL
```

<a id="sym-767906"></a>

## Vdf_VectorImplCompressed::~Vdf_VectorImplCompressed

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorImpl_Compressed.h, строка 71 · function

```
Vdf_VectorImplCompressed::~Vdf_VectorImplCompressed()
```

AST · строки 71–78

```
73 Если (_data)
74   Операция — delete [] _data
76 Если (_compressedIndexMapping)
77   Операция — delete _compressedIndexMapping
```

<a id="sym-767907"></a>

## Vdf_VectorImplCompressed::MoveInto

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorImpl_Compressed.h, строка 80 · function

```
void Vdf_VectorImplCompressed::MoveInto(Vdf_VectorData::DataHolder * destData)
```

AST · строки 80–85

```
82 Объявляет — TfAutoMallocTag tag("Vdf", __ARCH_PRETTY_FUNCTION__);
83 Вызывает destData->Destroy()
84 Вызывает destData->New< Vdf_VectorImplCompressed >(std::move(*this))
```

<a id="sym-767908"></a>

## Vdf_VectorImplCompressed::Clone

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorImpl_Compressed.h, строка 87 · function

```
void Vdf_VectorImplCompressed::Clone(Vdf_VectorData::DataHolder * destData) const
```

AST · строки 87–92

```
89 Объявляет — TfAutoMallocTag tag("Vdf", __ARCH_PRETTY_FUNCTION__);
90 Вызывает destData->Destroy()
91 Вызывает destData->New< Vdf_VectorImplCompressed >(*this)
```

<a id="sym-767909"></a>

## Vdf_VectorImplCompressed::Assign

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorImpl_Compressed.h, строка 97 · function

```
void Vdf_VectorImplCompressed::Assign(const TYPE * data,const VdfMask & mask)
```

AST · строки 97–108

```
102 Если (GetNumStoredElements() != mask.GetNumSet())
103   Операция — delete [] _data
104   Записывает в _data значение new TYPE[mask.GetNumSet()]
107 Вызывает _Initialize(data, mask.GetBits())
```

<a id="sym-767910"></a>

## Vdf_VectorImplCompressed::CloneSubset

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorImpl_Compressed.h, строка 110 · prototype

```
void Vdf_VectorImplCompressed::CloneSubset(const VdfMask & mask,Vdf_VectorData::DataHolder * destData) const
```

[Разбор связанной реализации](symbols-0768.md#sym-767919)

<a id="sym-767911"></a>

## Vdf_VectorImplCompressed::Box

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorImpl_Compressed.h, строка 113 · prototype

```
void Vdf_VectorImplCompressed::Box(const VdfMask::Bits & bits,Vdf_VectorData::DataHolder * destData) const
```

[Разбор связанной реализации](symbols-0768.md#sym-767920)

<a id="sym-767912"></a>

## Vdf_VectorImplCompressed::Merge

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorImpl_Compressed.h, строка 116 · prototype

```
void Vdf_VectorImplCompressed::Merge(const VdfMask::Bits & bits,Vdf_VectorData::DataHolder * destData) const
```

[Разбор связанной реализации](symbols-0768.md#sym-767921)

<a id="sym-767913"></a>

## Vdf_VectorImplCompressed::GetSize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorImpl_Compressed.h, строка 119 · function

```
size_t Vdf_VectorImplCompressed::GetSize() const
```

AST · строки 119–122

```
121 Возвращает _logicalSize
```

<a id="sym-767914"></a>

## Vdf_VectorImplCompressed::GetNumStoredElements

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorImpl_Compressed.h, строка 124 · function

```
size_t Vdf_VectorImplCompressed::GetNumStoredElements() const
```

AST · строки 124–131

```
126 Если (_compressedIndexMapping->_blockMappings.size() > 0)
127   Возвращает _compressedIndexMapping->_blockMappings.back().dataEndIndex
128 Иначе
129   Возвращает 0
```

<a id="sym-767915"></a>

## Vdf_VectorImplCompressed::GetInfo

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorImpl_Compressed.h, строка 133 · function

```
Vdf_VectorData::Info Vdf_VectorImplCompressed::GetInfo()
```

AST · строки 133–141

```
135 Возвращает Vdf_VectorData::Info( /* data = */ _data, /* size = */ _logicalSize, /* first = */ _compressedIndexMapping->GetFirstIndex(), /* last = */ _compressedIndexMapping->GetLastIndex(), /* compressedIndexMapping = */ _compressedIndexMapping)
```

<a id="sym-767916"></a>

## Vdf_VectorImplCompressed::_Initialize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorImpl_Compressed.h, строка 155 · prototype

```
void Vdf_VectorImplCompressed::_Initialize(const TYPE * data,const VdfMask::Bits & bits)
```

[Разбор связанной реализации](symbols-0768.md#sym-767922)

Комментарий исходника

```
Constructs a compressed vector containing the elements from \p data that
are specified by \p mask.

Note that the block of memory allocated by the sparse vector is
contiguous even if the mask contains holes.  Only the elements
specified by the mask will be stored, and all other elements will be
omitted.

If \p data is NULL, the compressed vector is left uninitialized.
```

<a id="sym-767917"></a>

## Vdf_VectorImplCompressed::_AllocateSpace

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorImpl_Compressed.h, строка 157 · function

```
void Vdf_VectorImplCompressed::_AllocateSpace(const VdfMask::Bits & bits)
```

AST · строки 157–160

```
159 Записывает в _data значение new TYPE[bits.GetNumSet()]
```

<a id="sym-767918"></a>

## Vdf_VectorImplCompressed::Vdf_VectorImplCompressed

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorImpl_Compressed.h, строка 172 · function

```
Vdf_VectorImplCompressed::Vdf_VectorImplCompressed(const Vdf_VectorImplCompressed & rhs)
```

AST · строки 172–191

```
173 Инициализирует — : _logicalSize(rhs._logicalSize), _compressedIndexMapping(new Vdf_CompressedIndexMapping( *rhs._compressedIndexMapping))
178 Если (rhs._data)
179   Объявляет — const size_t numUsed = rhs.GetNumStoredElements();
181   Записывает в _data значение new TYPE[numUsed]
182   Вызывает TF_DEV_AXIOM(_data)
183   Вызывает Vdf_VectorImplDispatch<TYPE>::Copy(_data, rhs._data, numUsed)
185 Иначе
187   Записывает в _data значение NULL
```

<a id="sym-767919"></a>

## Vdf_VectorImplCompressed::CloneSubset

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorImpl_Compressed.h, строка 195 · function

```
void Vdf_VectorImplCompressed::CloneSubset(const VdfMask & mask,Vdf_VectorData::DataHolder * destData) const
```

AST · строки 195–228

```
198 Объявляет — TfAutoMallocTag tag("Vdf", __ARCH_PRETTY_FUNCTION__);
199 Вызывает TF_DEV_AXIOM(_logicalSize == mask.GetSize())
200 Объявляет — const VdfMask::Bits &bits = mask.GetBits();
204 Вызывает destData->Destroy()
205 Вызывает destData->New< Vdf_VectorImplCompressed >(bits)
206 Объявляет — Vdf_VectorImplCompressed * destImpl = dynamic_cast<Vdf_VectorImplCompressed *>(destData->Get());
211 Объявляет — size_t srcBlockHint = 0;
212 Объявляет — size_t destBlockHint = 0;
213 Операция — using View = VdfMask::Bits::PlatformsView;
214 Объявляет — View platforms = bits.GetPlatformsView();
215 Цикл — for (View::const_iterator it=platforms.begin(), e=platforms.end(); it != e; ++it)
217   Если (it.IsSet())
218     Объявляет — const size_t index = *it;
219     Объявляет — const size_t srcDataIdx = _compressedIndexMapping->FindDataIndex(index, &srcBlockHint);
221     Объявляет — const size_t destDataIdx = destImpl-> _compressedIndexMapping->FindDataIndex(index, &destBlockHint);
223     Вызывает Vdf_VectorImplDispatch<TYPE>::Copy( destImpl->_data + destDataIdx, _data + srcDataIdx, it.GetPlatformSize())
```

<a id="sym-767920"></a>

## Vdf_VectorImplCompressed::Box

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorImpl_Compressed.h, строка 232 · function

```
void Vdf_VectorImplCompressed::Box(const VdfMask::Bits & bits,Vdf_VectorData::DataHolder * destData) const
```

AST · строки 232–251

```
235 Объявляет — TfAutoMallocTag tag("Vdf", __ARCH_PRETTY_FUNCTION__);
236 Вызывает TF_VERIFY(bits.GetFirstSet() >= _compressedIndexMapping->GetFirstIndex())
237 Вызывает TF_VERIFY(bits.GetLastSet() <= _compressedIndexMapping->GetLastIndex())
239 Объявляет — Vdf_BoxedContainer<TYPE> v(bits.GetNumSet());
241 Объявляет — size_t i = 0;
242 Объявляет — size_t blockHint = 0;
243 Перебор — for (const uint32_t idx : bits.GetAllSetView())
244   Объявляет — const size_t dataIdx = _compressedIndexMapping->FindDataIndex(idx, &blockHint);
246   Записывает в v[i++] значение _data[dataIdx]
249 Вызывает destData->Destroy()
250 Вызывает destData->New< Vdf_VectorImplBoxed<TYPE> >(std::move(v))
```

<a id="sym-767921"></a>

## Vdf_VectorImplCompressed::Merge

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorImpl_Compressed.h, строка 255 · function

```
void Vdf_VectorImplCompressed::Merge(const VdfMask::Bits & bits,Vdf_VectorData::DataHolder * destData) const
```

AST · строки 255–288

```
259 Объявляет — Vdf_VectorData::Info info = destData->Get()->GetInfo();
262 Если (!TF_VERIFY( info.size > 1 && info.compressedIndexMapping == NULL && info.data, "destData is not a Vdf_VectorImplDense."))
266   Завершает вызов без значения
271 Объявляет — size_t srcBlockHint = 0;
272 Объявляет — TYPE *typedDest = static_cast<TYPE*>(info.data);
275 Операция — using View = VdfMask::Bits::PlatformsView;
276 Объявляет — View platforms = bits.GetPlatformsView();
277 Цикл — for (View::const_iterator it=platforms.begin(), e=platforms.end(); it != e; ++it)
279   Если (it.IsSet())
280     Объявляет — const size_t index = *it;
281     Объявляет — const size_t srcDataIdx = _compressedIndexMapping->FindDataIndex(index, &srcBlockHint);
283     Вызывает Vdf_VectorImplDispatch<TYPE>::Copy( typedDest + index - info.first, _data + srcDataIdx, it.GetPlatformSize())
```

<a id="sym-767922"></a>

## Vdf_VectorImplCompressed::_Initialize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorImpl_Compressed.h, строка 292 · function

```
void Vdf_VectorImplCompressed::_Initialize(const TYPE * srcData,const VdfMask::Bits & bits)
```

AST · строки 292–334

```
297 Записывает в _logicalSize значение bits.GetSize()
298 Объявляет — const size_t newStorageSize = bits.GetNumSet();
301 Если (newStorageSize == 0)
303   Завершает вызов без значения
311 Вызывает _compressedIndexMapping->Initialize(bits)
316 Если (srcData)
317   Объявляет — size_t destDataIdx = 0;
318   Операция — using View = VdfMask::Bits::PlatformsView;
319   Объявляет — View platforms = bits.GetPlatformsView();
320   Цикл — for (View::const_iterator it=platforms.begin(), e=platforms.end(); it != e; ++it)
322     Если (it.IsSet())
323       Объявляет — const size_t platformSize = it.GetPlatformSize();
324       Вызывает Vdf_VectorImplDispatch<TYPE>::Copy( _data + destDataIdx, srcData + *it, platformSize)
326       Обновляет destDataIdx операцией += с platformSize
332 Вызывает TF_DEV_AXIOM(_logicalSize > 0)
333 Вызывает TF_DEV_AXIOM(_data)
```

<a id="sym-767923"></a>

## Vdf_VectorImplContiguous::Vdf_VectorImplContiguous

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorImpl_Contiguous.h, строка 43 · function

```
Vdf_VectorImplContiguous::Vdf_VectorImplContiguous(size_t size)
```

AST · строки 43–49

```
44 Инициализирует — : _data(size ? new TYPE[size] : nullptr) , _size(size) , _first(0) , _last(size ? size-1 : 0)
48 Пустое тело функции.
```

<a id="sym-767924"></a>

## Vdf_VectorImplContiguous::Vdf_VectorImplContiguous

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorImpl_Contiguous.h, строка 56 · function

```
Vdf_VectorImplContiguous::Vdf_VectorImplContiguous(size_t size,size_t first,size_t last)
```

Передаёт управление _AllocateSpace с аргументами size, first, last. Сам вызов записан как отдельная инструкция.

AST · строки 56–59

```
58 Вызывает _AllocateSpace(size, first, last)
```

<a id="sym-767925"></a>

## Vdf_VectorImplContiguous::Vdf_VectorImplContiguous

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorImpl_Contiguous.h, строка 66 · function

```
Vdf_VectorImplContiguous::Vdf_VectorImplContiguous(const VdfMask::Bits & bits)
```

Передаёт управление _AllocateSpace с аргументами bits. Сам вызов записан как отдельная инструкция.

AST · строки 66–69

```
68 Вызывает _AllocateSpace(bits)
```

<a id="sym-767926"></a>

## Vdf_VectorImplContiguous::Vdf_VectorImplContiguous

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorImpl_Contiguous.h, строка 81 · function

```
Vdf_VectorImplContiguous::Vdf_VectorImplContiguous(const TYPE * data,const VdfMask::Bits & bits)
```

AST · строки 81–91

```
83 Вызывает _AllocateSpace(bits)
85 Если (_data)
88   Объявляет — const size_t firstSet = bits.GetFirstSet();
89   Вызывает Vdf_VectorImplDispatch<TYPE>::Copy(_data - firstSet, data, bits)
```

<a id="sym-767927"></a>

## Vdf_VectorImplContiguous::Vdf_VectorImplContiguous

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorImpl_Contiguous.h, строка 93 · function

```
Vdf_VectorImplContiguous::Vdf_VectorImplContiguous(const Vdf_VectorImplContiguous & rhs)
```

AST · строки 93–107

```
93 Инициализирует — : _size(rhs._size), _first(rhs._first), _last(rhs._last)
98 Если (rhs._data)
99   Объявляет — const size_t numUsed = _last - _first + 1;
100   Записывает в _data значение new TYPE[numUsed]
101   Вызывает TF_DEV_AXIOM(_data)
103   Вызывает Vdf_VectorImplDispatch<TYPE>::Copy(_data, rhs._data, numUsed)
104 Иначе
105   Записывает в _data значение NULL
```

<a id="sym-767928"></a>

## Vdf_VectorImplContiguous::Vdf_VectorImplContiguous

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorImpl_Contiguous.h, строка 109 · function

```
Vdf_VectorImplContiguous::Vdf_VectorImplContiguous(Vdf_VectorImplContiguous && sourceData)
```

AST · строки 109–119

```
109 Инициализирует — : _data(sourceData._data), _size(sourceData._size), _first(sourceData._first), _last(sourceData._last)
115 Записывает в sourceData._data значение NULL
116 Записывает в sourceData._size значение 0
117 Записывает в sourceData._first значение 0
118 Записывает в sourceData._last значение 0
```

<a id="sym-767929"></a>

## Vdf_VectorImplContiguous::~Vdf_VectorImplContiguous

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorImpl_Contiguous.h, строка 121 · function

```
Vdf_VectorImplContiguous::~Vdf_VectorImplContiguous()
```

AST · строки 121–124

```
123 Операция — delete [] _data
```

<a id="sym-767930"></a>

## Vdf_VectorImplContiguous::MoveInto

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorImpl_Contiguous.h, строка 126 · function

```
void Vdf_VectorImplContiguous::MoveInto(Vdf_VectorData::DataHolder * destData)
```

AST · строки 126–131

```
128 Объявляет — TfAutoMallocTag tag("Vdf", __ARCH_PRETTY_FUNCTION__);
129 Вызывает destData->Destroy()
130 Вызывает destData->New< Vdf_VectorImplContiguous >(std::move(*this))
```

<a id="sym-767931"></a>

## Vdf_VectorImplContiguous::Clone

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorImpl_Contiguous.h, строка 133 · function

```
void Vdf_VectorImplContiguous::Clone(Vdf_VectorData::DataHolder * destData) const
```

AST · строки 133–138

```
135 Объявляет — TfAutoMallocTag tag("Vdf", __ARCH_PRETTY_FUNCTION__);
136 Вызывает destData->Destroy()
137 Вызывает destData->New< Vdf_VectorImplContiguous >(*this)
```

<a id="sym-767932"></a>

## Vdf_VectorImplContiguous::CloneSubset

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorImpl_Contiguous.h, строка 140 · function

```
void Vdf_VectorImplContiguous::CloneSubset(const VdfMask & mask,Vdf_VectorData::DataHolder * destData) const
```

AST · строки 140–191

```
143 Объявляет — TfAutoMallocTag tag("Vdf", __ARCH_PRETTY_FUNCTION__);
144 Вызывает TF_DEV_AXIOM(_size == mask.GetSize())
147 Если (mask.IsAllZeros())
151   Вызывает destData->Destroy()
152   Вызывает destData->New< Vdf_VectorImplEmpty<TYPE> >(mask.GetSize())
154 Иначе
154   Если (Vdf_VectorData::ShouldStoreCompressed( mask.GetBits(), sizeof(TYPE)) )
161     Объявляет — Vdf_VectorImplCompressed<TYPE> *destCompressed = dynamic_cast<Vdf_VectorImplCompressed<TYPE> *>(destData->Get());
163     Если (destCompressed)
164       Вызывает destCompressed->Assign(_data - _first, mask)
165     Иначе
166       Вызывает destData->Destroy()
167       Вызывает destData->New< Vdf_VectorImplCompressed<TYPE> >( _data - _first, mask.GetBits() )
171   Иначе
174     Объявляет — size_t firstSet = mask.GetFirstSet();
175     Объявляет — size_t lastSet = mask.GetLastSet();
177     Если (firstSet == _first && lastSet == _last)
180       Вызывает Clone(destData)
182     Иначе
186       Вызывает destData->Destroy()
187       Вызывает destData->New< Vdf_VectorImplContiguous >( _data - _first, mask.GetBits())
```

<a id="sym-767933"></a>

## Vdf_VectorImplContiguous::Box

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorImpl_Contiguous.h, строка 193 · function

```
void Vdf_VectorImplContiguous::Box(const VdfMask::Bits & bits,Vdf_VectorData::DataHolder * destData) const
```

AST · строки 193–215

```
196 Объявляет — TfAutoMallocTag tag("Vdf", __ARCH_PRETTY_FUNCTION__);
197 Вызывает TF_VERIFY(bits.GetFirstSet() >= _first)
198 Вызывает TF_VERIFY(bits.GetLastSet() <= _last)
200 Объявляет — Vdf_BoxedContainer<TYPE> v(bits.GetNumSet());
201 Если (bits.AreContiguouslySet())
202   Объявляет — const size_t offset = bits.GetFirstSet() - _first;
203   Цикл — for (size_t i = 0; i < v.size(); ++i)
204     Записывает в v[i] значение _data[offset + i]
206 Иначе
207   Объявляет — size_t i = 0;
208   Перебор — for (const uint32_t idx : bits.GetAllSetView())
209     Записывает в v[i++] значение _data[idx - _first]
213 Вызывает destData->Destroy()
214 Вызывает destData->New< Vdf_VectorImplBoxed<TYPE> >(std::move(v))
```

<a id="sym-767934"></a>

## Vdf_VectorImplContiguous::Merge

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorImpl_Contiguous.h, строка 217 · function

```
void Vdf_VectorImplContiguous::Merge(const VdfMask::Bits & bits,Vdf_VectorData::DataHolder * destData) const
```

AST · строки 217–235

```
221 Объявляет — Vdf_VectorData::Info info = destData->Get()->GetInfo();
224 Если (!TF_VERIFY( info.size > 1 && info.compressedIndexMapping == NULL && info.data, "destData is not a Vdf_VectorImplContiguous."))
228   Завершает вызов без значения
232 Объявляет — TYPE *typedDest = static_cast<TYPE*>(info.data);
233 Вызывает Vdf_VectorImplDispatch<TYPE>::Copy( typedDest - info.first, _data - _first, bits)
```

<a id="sym-767935"></a>

## Vdf_VectorImplContiguous::Expand

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorImpl_Contiguous.h, строка 237 · function

```
void Vdf_VectorImplContiguous::Expand(size_t first,size_t last)
```

AST · строки 237–268

```
241 Объявляет — const size_t newFirst = _data ? std::min(_first, first) : first;
242 Объявляет — const size_t newLast = _data ? std::max(_last, last) : last;
246 Если (_first == newFirst && _last == newLast)
247   Завершает вызов без значения
251 Объявляет — TYPE *oldData = _data;
254 Объявляет — const size_t newSize = newLast - newFirst + 1;
255 Записывает в _data значение new TYPE[newSize]
256 Вызывает TF_DEV_AXIOM(_data)
259 Если (oldData)
260   Вызывает Vdf_VectorImplDispatch<TYPE>::Copy( _data + _first - newFirst, oldData, _last - _first + 1)
262   Операция — delete[] oldData
266 Записывает в _first значение newFirst
267 Записывает в _last значение newLast
```

<a id="sym-767936"></a>

## Vdf_VectorImplContiguous::GetSize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorImpl_Contiguous.h, строка 270 · function

```
size_t Vdf_VectorImplContiguous::GetSize() const
```

AST · строки 270–273

```
272 Возвращает _size
```

<a id="sym-767937"></a>

## Vdf_VectorImplContiguous::GetNumStoredElements

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorImpl_Contiguous.h, строка 275 · function

```
size_t Vdf_VectorImplContiguous::GetNumStoredElements() const
```

AST · строки 275–281

```
277 Если (!_data)
278   Возвращает 0
280 Возвращает _last - _first + 1
```

<a id="sym-767938"></a>

## Vdf_VectorImplContiguous::IsSharable

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorImpl_Contiguous.h, строка 283 · function

```
bool Vdf_VectorImplContiguous::IsSharable() const
```

Результат определяет оператор >= для левого операнда _size и правого операнда Vdf_VectorData::_VectorSharingSize.

AST · строки 283–286

```
285 Возвращает _size >= Vdf_VectorData::_VectorSharingSize
```

<a id="sym-767939"></a>

## Vdf_VectorImplContiguous::GetInfo

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorImpl_Contiguous.h, строка 288 · function

```
Vdf_VectorData::Info Vdf_VectorImplContiguous::GetInfo()
```

Возвращает результат Vdf_VectorData::Info с аргументами  /* data = */ _data, /* size = */ _size, /* first = */ _first, /* last = */ _last. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 288–295

```
290 Возвращает Vdf_VectorData::Info( /* data = */ _data, /* size = */ _size, /* first = */ _first, /* last = */ _last)
```

<a id="sym-767940"></a>

## Vdf_VectorImplContiguous::_AllocateSpace

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorImpl_Contiguous.h, строка 299 · function

```
void Vdf_VectorImplContiguous::_AllocateSpace(const VdfMask::Bits & bits)
```

AST · строки 299–311

```
301 Если (bits.AreAllUnset())
302   Записывает в _data значение nullptr
303   Записывает в _size значение bits.GetSize()
304   Записывает в _first значение 0
305   Записывает в _last значение 0
306 Иначе
307   Вызывает _AllocateSpace(bits.GetSize(), bits.GetFirstSet(), bits.GetLastSet())
```

<a id="sym-767941"></a>

## Vdf_VectorImplContiguous::_AllocateSpace

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorImpl_Contiguous.h, строка 313 · function

```
void Vdf_VectorImplContiguous::_AllocateSpace(size_t size,size_t firstIndex,size_t lastIndex)
```

AST · строки 313–326

```
315 Записывает в _size значение size
317 Записывает в _first значение firstIndex
318 Вызывает TF_DEV_AXIOM(_first < _size)
320 Записывает в _last значение lastIndex
321 Вызывает TF_DEV_AXIOM(_last >= _first)
323 Объявляет — const size_t numUsed = _last - _first + 1;
324 Записывает в _data значение new TYPE[numUsed]
325 Вызывает TF_DEV_AXIOM(_data)
```

<a id="sym-767942"></a>

## Vdf_VectorImplDispatch::Copy

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorImpl_Dispatch.h, строка 29 · function

```
void Vdf_VectorImplDispatch::Copy(T * dest,const T * source,size_t size)
```

AST · строки 29–31

```
30 Вызывает _Copy(dest, source, size, Memcopyable())
```

<a id="sym-767943"></a>

## Vdf_VectorImplDispatch::Copy

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorImpl_Dispatch.h, строка 34 · function

```
void Vdf_VectorImplDispatch::Copy(T * dest,const T * source,const VdfMask::Bits & bits)
```

AST · строки 34–44

```
35 Операция — using View = VdfMask::Bits::PlatformsView;
36 Объявляет — View platforms = bits.GetPlatformsView();
37 Цикл — for (View::const_iterator it=platforms.begin(), e=platforms.end(); it != e; ++it)
39   Если (it.IsSet())
40     Объявляет — const size_t index = *it;
41     Вызывает Copy(dest + index, source + index, it.GetPlatformSize())
```

<a id="sym-767944"></a>

## Vdf_VectorImplDispatch::_Copy

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorImpl_Dispatch.h, строка 49 · function

```
void Vdf_VectorImplDispatch::_Copy(U * dest,const U * source,size_t size,const std::false_type &)
```

Передаёт управление std::copy с аргументами source, source + size, dest. Сам вызов записан как отдельная инструкция.

AST · строки 49–52

```
51 Вызывает std::copy(source, source + size, dest)
```

<a id="sym-767945"></a>

## Vdf_VectorImplDispatch::_Copy

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorImpl_Dispatch.h, строка 56 · function

```
void Vdf_VectorImplDispatch::_Copy(U * dest,const U * source,size_t size,const std::true_type &)
```

AST · строки 56–59

```
58 Вызывает memcpy(dest, source, sizeof(T) * size)
```

<a id="sym-767946"></a>

## Vdf_VectorImplEmpty::Vdf_VectorImplEmpty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorImpl_Empty.h, строка 35 · function

```
Vdf_VectorImplEmpty::Vdf_VectorImplEmpty(size_t size)
```

AST · строки 35–35

```
35 Инициализирует — : _size(size)
35 Пустое тело функции.
```

<a id="sym-767947"></a>

## Vdf_VectorImplEmpty::Vdf_VectorImplEmpty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorImpl_Empty.h, строка 37 · function

```
Vdf_VectorImplEmpty::Vdf_VectorImplEmpty(const Vdf_VectorImplEmpty & sourceData)
```

AST · строки 37–39

```
37 Инициализирует — : _size(sourceData._size)
39 Пустое тело функции.
```

<a id="sym-767948"></a>

## Vdf_VectorImplEmpty::MoveInto

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorImpl_Empty.h, строка 41 · function

```
void Vdf_VectorImplEmpty::MoveInto(Vdf_VectorData::DataHolder * destData)
```

AST · строки 41–45

```
43 Вызывает destData->Destroy()
44 Вызывает destData->New< Vdf_VectorImplEmpty >(*this)
```

<a id="sym-767949"></a>

## Vdf_VectorImplEmpty::Clone

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorImpl_Empty.h, строка 47 · function

```
void Vdf_VectorImplEmpty::Clone(Vdf_VectorData::DataHolder * destData) const
```

AST · строки 47–51

```
49 Вызывает destData->Destroy()
50 Вызывает destData->New< Vdf_VectorImplEmpty >(_size)
```

<a id="sym-767950"></a>

## Vdf_VectorImplEmpty::CloneSubset

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorImpl_Empty.h, строка 53 · function

```
void Vdf_VectorImplEmpty::CloneSubset(const VdfMask & mask,Vdf_VectorData::DataHolder * destData) const
```

Передаёт управление Clone с аргументами destData. Сам вызов записан как отдельная инструкция.

AST · строки 53–57

```
56 Вызывает Clone(destData)
```

<a id="sym-767951"></a>

## Vdf_VectorImplEmpty::Box

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorImpl_Empty.h, строка 59 · function

```
void Vdf_VectorImplEmpty::Box(const VdfMask::Bits & bits,Vdf_VectorData::DataHolder * destData) const
```

AST · строки 59–64

```
62 Вызывает destData->Destroy()
63 Вызывает destData->New< Vdf_VectorImplEmpty >(_size)
```

<a id="sym-767952"></a>

## Vdf_VectorImplEmpty::Merge

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorImpl_Empty.h, строка 66 · function

```
void Vdf_VectorImplEmpty::Merge(const VdfMask::Bits & bits,Vdf_VectorData::DataHolder * destData) const
```

AST · строки 66–70

```
68 Пустое тело функции.
```

<a id="sym-767953"></a>

## Vdf_VectorImplEmpty::GetSize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorImpl_Empty.h, строка 72 · function

```
size_t Vdf_VectorImplEmpty::GetSize() const
```

AST · строки 72–75

```
74 Возвращает _size
```

<a id="sym-767954"></a>

## Vdf_VectorImplEmpty::GetNumStoredElements

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorImpl_Empty.h, строка 77 · function

```
size_t Vdf_VectorImplEmpty::GetNumStoredElements() const
```

AST · строки 77–80

```
79 Возвращает 0
```

<a id="sym-767955"></a>

## Vdf_VectorImplEmpty::GetInfo

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorImpl_Empty.h, строка 82 · function

```
Vdf_VectorData::Info Vdf_VectorImplEmpty::GetInfo()
```

Возвращает результат Vdf_VectorData::Info с аргументами  /* data = */ NULL, /* size = */ _size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–87

```
84 Возвращает Vdf_VectorData::Info( /* data = */ NULL, /* size = */ _size)
```

<a id="sym-767956"></a>

## Vdf_VectorImplShared::Vdf_VectorImplShared

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorImpl_Shared.h, строка 36 · prototype

```
VDF_API Vdf_VectorImplShared::Vdf_VectorImplShared(DataHolder * srcData)
```

Реализация для этой записи пока не установлена.

<a id="sym-767957"></a>

## Vdf_VectorImplShared::Vdf_VectorImplShared

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorImpl_Shared.h, строка 38 · prototype

```
VDF_API Vdf_VectorImplShared::Vdf_VectorImplShared(const Vdf_VectorImplShared & o)
```

Реализация для этой записи пока не установлена.

<a id="sym-767958"></a>

## Vdf_VectorImplShared::Vdf_VectorImplShared

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorImpl_Shared.h, строка 40 · prototype

```
VDF_API Vdf_VectorImplShared::Vdf_VectorImplShared(Vdf_VectorImplShared && o)
```

Реализация для этой записи пока не установлена.

<a id="sym-767959"></a>

## Vdf_VectorImplShared::~Vdf_VectorImplShared

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorImpl_Shared.h, строка 42 · prototype

```
VDF_API Vdf_VectorImplShared::~Vdf_VectorImplShared()
```

Реализация для этой записи пока не установлена.

<a id="sym-767960"></a>

## Vdf_VectorImplShared::GetTypeInfo

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorImpl_Shared.h, строка 47 · prototype

```
VDF_API const std::type_info & Vdf_VectorImplShared::GetTypeInfo() const
```

Реализация для этой записи пока не установлена.

<a id="sym-767961"></a>

## Vdf_VectorImplShared::NewEmpty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorImpl_Shared.h, строка 52 · prototype

```
VDF_API void Vdf_VectorImplShared::NewEmpty(size_t size,DataHolder * destData) const
```

Реализация для этой записи пока не установлена.

<a id="sym-767962"></a>

## Vdf_VectorImplShared::NewSingle

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorImpl_Shared.h, строка 57 · prototype

```
VDF_API void Vdf_VectorImplShared::NewSingle(DataHolder * destData) const
```

Реализация для этой записи пока не установлена.

<a id="sym-767963"></a>

## Vdf_VectorImplShared::NewSparse

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorImpl_Shared.h, строка 62 · prototype

```
VDF_API void Vdf_VectorImplShared::NewSparse(size_t size,size_t first,size_t last,DataHolder * destData) const
```

Реализация для этой записи пока не установлена.

<a id="sym-767964"></a>

## Vdf_VectorImplShared::NewDense

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorImpl_Shared.h, строка 68 · prototype

```
VDF_API void Vdf_VectorImplShared::NewDense(size_t size,DataHolder * destData) const
```

Реализация для этой записи пока не установлена.

<a id="sym-767965"></a>

## Vdf_VectorImplShared::MoveInto

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorImpl_Shared.h, строка 73 · prototype

```
VDF_API void Vdf_VectorImplShared::MoveInto(Vdf_VectorData::DataHolder * destData)
```

Реализация для этой записи пока не установлена.

<a id="sym-767966"></a>

## Vdf_VectorImplShared::Clone

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorImpl_Shared.h, строка 79 · prototype

```
VDF_API void Vdf_VectorImplShared::Clone(Vdf_VectorData::DataHolder * destData) const
```

Реализация для этой записи пока не установлена.

<a id="sym-767967"></a>

## Vdf_VectorImplShared::CloneSubset

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorImpl_Shared.h, строка 86 · prototype

```
VDF_API void Vdf_VectorImplShared::CloneSubset(const VdfMask & mask,Vdf_VectorData::DataHolder * destData) const
```

Реализация для этой записи пока не установлена.

<a id="sym-767968"></a>

## Vdf_VectorImplShared::Box

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorImpl_Shared.h, строка 97 · prototype

```
VDF_API void Vdf_VectorImplShared::Box(const VdfMask::Bits & bits,Vdf_VectorData::DataHolder * destData) const
```

Реализация для этой записи пока не установлена.

<a id="sym-767969"></a>

## Vdf_VectorImplShared::Merge

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorImpl_Shared.h, строка 103 · prototype

```
VDF_API void Vdf_VectorImplShared::Merge(const VdfMask::Bits & bits,Vdf_VectorData::DataHolder * destData) const
```

Реализация для этой записи пока не установлена.

<a id="sym-767970"></a>

## Vdf_VectorImplShared::Expand

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorImpl_Shared.h, строка 113 · prototype

```
VDF_API void Vdf_VectorImplShared::Expand(size_t first,size_t last)
```

Реализация для этой записи пока не установлена.

<a id="sym-767971"></a>

## Vdf_VectorImplShared::GetSize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorImpl_Shared.h, строка 119 · prototype

```
VDF_API size_t Vdf_VectorImplShared::GetSize() const
```

Реализация для этой записи пока не установлена.

<a id="sym-767972"></a>

## Vdf_VectorImplShared::GetNumStoredElements

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorImpl_Shared.h, строка 124 · prototype

```
VDF_API size_t Vdf_VectorImplShared::GetNumStoredElements() const
```

Реализация для этой записи пока не установлена.

<a id="sym-767973"></a>

## Vdf_VectorImplShared::GetSharedSource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorImpl_Shared.h, строка 130 · prototype

```
VDF_API Vt_ArrayForeignDataSource * Vdf_VectorImplShared::GetSharedSource() const
```

Реализация для этой записи пока не установлена.

<a id="sym-767974"></a>

## Vdf_VectorImplShared::GetInfo

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorImpl_Shared.h, строка 135 · prototype

```
VDF_API Info Vdf_VectorImplShared::GetInfo()
```

Реализация для этой записи пока не установлена.

<a id="sym-767975"></a>

## Vdf_VectorImplShared::EstimateElementMemory

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorImpl_Shared.h, строка 141 · prototype

```
VDF_API size_t Vdf_VectorImplShared::EstimateElementMemory() const
```

Реализация для этой записи пока не установлена.

<a id="sym-767976"></a>

## Vdf_VectorImplShared::Detach

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorImpl_Shared.h, строка 164 · prototype

```
VDF_API void Vdf_VectorImplShared::Detach(Vdf_VectorData::DataHolder * data)
```

Реализация для этой записи пока не установлена.

<a id="sym-767977"></a>

## Vdf_VectorImplShared::_SharedSource::_SharedSource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorImpl_Shared.h, строка 172 · prototype

```
Vdf_VectorImplShared::_SharedSource::_SharedSource(DataHolder * srcData)
```

Реализация для этой записи пока не установлена.

<a id="sym-767978"></a>

## Vdf_VectorImplShared::_SharedSource::~_SharedSource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorImpl_Shared.h, строка 174 · prototype

```
Vdf_VectorImplShared::_SharedSource::~_SharedSource()
```

Реализация для этой записи пока не установлена.

<a id="sym-767979"></a>

## Vdf_VectorImplShared::_SharedSource::GetHolder

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorImpl_Shared.h, строка 177 · function

```
Vdf_VectorData::DataHolder * Vdf_VectorImplShared::_SharedSource::GetHolder()
```

Применяет унарный оператор & к _data и возвращает результат.

AST · строки 177–179

```
178 Возвращает &_data
```

<a id="sym-767980"></a>

## Vdf_VectorImplShared::_SharedSource::IsUnique

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorImpl_Shared.h, строка 183 · function

```
bool Vdf_VectorImplShared::_SharedSource::IsUnique() const
```

AST · строки 183–185

```
184 Возвращает _refCount.load(std::memory_order_acquire) == 1
```

<a id="sym-767981"></a>

## Vdf_VectorImplShared::TfDelegatedCountIncrement

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorImpl_Shared.h, строка 189 · function

```
void Vdf_VectorImplShared::TfDelegatedCountIncrement(_SharedSource * s)
```

Передаёт управление s->_refCount.fetch_add с аргументами 1, std::memory_order_relaxed. Сам вызов записан как отдельная инструкция.

AST · строки 189–191

```
190 Вызывает s->_refCount.fetch_add(1, std::memory_order_relaxed)
```

<a id="sym-767982"></a>

## Vdf_VectorImplShared::TfDelegatedCountDecrement

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorImpl_Shared.h, строка 194 · function

```
void Vdf_VectorImplShared::TfDelegatedCountDecrement(_SharedSource * s)
```

AST · строки 194–199

```
195 Если (s->_refCount.fetch_sub(1, std::memory_order_release) == 1)
196   Вызывает std::atomic_thread_fence(std::memory_order_acquire)
197   Операция — delete s
```

<a id="sym-767983"></a>

## Vdf_VectorImplShared::_SharedSource::_Detached

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorImpl_Shared.h, строка 203 · prototype

```
void Vdf_VectorImplShared::_SharedSource::_Detached(Vt_ArrayForeignDataSource * selfBase)
```

Комментарий исходника

```
Callback for VtArray foreign data source.
```

<a id="sym-767984"></a>

## Vdf_VectorImplSingle::Vdf_VectorImplSingle

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorImpl_Single.h, строка 37 · prototype

```
Vdf_VectorImplSingle::Vdf_VectorImplSingle()
```

Явное объявление · строки 37–37

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-767985"></a>

## Vdf_VectorImplSingle::Vdf_VectorImplSingle

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorImpl_Single.h, строка 39 · function

```
Vdf_VectorImplSingle::Vdf_VectorImplSingle(const TYPE & value)
```

AST · строки 39–41

```
39 Инициализирует — : _data(value)
40 Пустое тело функции.
```

<a id="sym-767986"></a>

## Vdf_VectorImplSingle::Vdf_VectorImplSingle

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorImpl_Single.h, строка 43 · function

```
Vdf_VectorImplSingle::Vdf_VectorImplSingle(TYPE && value)
```

AST · строки 43–45

```
43 Инициализирует — : _data(std::move(value))
44 Пустое тело функции.
```

<a id="sym-767987"></a>

## Vdf_VectorImplSingle::Vdf_VectorImplSingle

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorImpl_Single.h, строка 47 · function

```
Vdf_VectorImplSingle::Vdf_VectorImplSingle(const Vdf_VectorImplSingle & rhs)
```

AST · строки 47–49

```
47 Инициализирует — : _data(rhs._data)
48 Пустое тело функции.
```

<a id="sym-767988"></a>

## Vdf_VectorImplSingle::Vdf_VectorImplSingle

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorImpl_Single.h, строка 51 · function

```
Vdf_VectorImplSingle::Vdf_VectorImplSingle(Vdf_VectorImplSingle && rhs)
```

AST · строки 51–53

```
51 Инициализирует — : _data(std::move(rhs._data))
52 Пустое тело функции.
```

<a id="sym-767989"></a>

## Vdf_VectorImplSingle::~Vdf_VectorImplSingle

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorImpl_Single.h, строка 55 · prototype

```
Vdf_VectorImplSingle::~Vdf_VectorImplSingle()
```

Явное объявление · строки 55–55

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-767990"></a>

## Vdf_VectorImplSingle::MoveInto

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorImpl_Single.h, строка 57 · function

```
void Vdf_VectorImplSingle::MoveInto(Vdf_VectorData::DataHolder * destData)
```

AST · строки 57–61

```
59 Вызывает destData->Destroy()
60 Вызывает destData->New< Vdf_VectorImplSingle >(std::move(*this))
```

<a id="sym-767991"></a>

## Vdf_VectorImplSingle::Clone

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorImpl_Single.h, строка 63 · function

```
void Vdf_VectorImplSingle::Clone(Vdf_VectorData::DataHolder * destData) const
```

AST · строки 63–72

```
70 Вызывает destData->Destroy()
71 Вызывает destData->New< Vdf_VectorImplSingle >(*this)
```

<a id="sym-767992"></a>

## Vdf_VectorImplSingle::CloneSubset

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorImpl_Single.h, строка 74 · function

```
void Vdf_VectorImplSingle::CloneSubset(const VdfMask & mask,Vdf_VectorData::DataHolder * destData) const
```

Передаёт управление Clone с аргументами destData. Сам вызов записан как отдельная инструкция.

AST · строки 74–79

```
78 Вызывает Clone(destData)
```

<a id="sym-767993"></a>

## Vdf_VectorImplSingle::Box

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorImpl_Single.h, строка 81 · function

```
void Vdf_VectorImplSingle::Box(const VdfMask::Bits & bits,Vdf_VectorData::DataHolder * destData) const
```

AST · строки 81–96

```
87 Вызывает TF_VERIFY(false, "Attempted to box single-element vector")
89 Если (bits.GetSize() == 1 && bits.AreAllSet())
90   Вызывает destData->Destroy()
91   Вызывает destData->New< Vdf_VectorImplSingle >(*this)
92 Иначе
93   Вызывает destData->Destroy()
94   Вызывает destData->New< Vdf_VectorImplEmpty<TYPE> >(1)
```

<a id="sym-767994"></a>

## Vdf_VectorImplSingle::Merge

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorImpl_Single.h, строка 98 · function

```
void Vdf_VectorImplSingle::Merge(const VdfMask::Bits & bits,Vdf_VectorData::DataHolder * destData) const
```

AST · строки 98–104

```
101 Если (bits.AreAllSet())
102   Вызывает Clone(destData)
```

<a id="sym-767995"></a>

## Vdf_VectorImplSingle::GetSize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorImpl_Single.h, строка 106 · function

```
size_t Vdf_VectorImplSingle::GetSize() const
```

AST · строки 106–109

```
108 Возвращает 1
```

<a id="sym-767996"></a>

## Vdf_VectorImplSingle::GetNumStoredElements

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorImpl_Single.h, строка 111 · function

```
size_t Vdf_VectorImplSingle::GetNumStoredElements() const
```

AST · строки 111–114

```
113 Возвращает 1
```

<a id="sym-767997"></a>

## Vdf_VectorImplSingle::EstimateElementMemory

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorImpl_Single.h, строка 116 · function

```
size_t Vdf_VectorImplSingle::EstimateElementMemory() const
```

AST · строки 116–121

```
120 Возвращает VdfEstimateSize(_data.Get())
```

<a id="sym-767998"></a>

## Vdf_VectorImplSingle::GetInfo

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorImpl_Single.h, строка 123 · function

```
Vdf_VectorData::Info Vdf_VectorImplSingle::GetInfo()
```

AST · строки 123–128

```
125 Возвращает Vdf_VectorData::Info( /* data = */ &_data.GetMutable(), /* size = */ 1)
```

<a id="sym-767999"></a>

## Vdf_VectorSubrangeAccessorPostFatalError

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorSubrangeAccessor.h, строка 29 · prototype

```
VDF_API void Vdf_VectorSubrangeAccessorPostFatalError(const std::type_info & haveType,const std::type_info & wantType)
```

Реализация для этой записи пока не установлена.

<a id="sym-768000"></a>

## Vdf_VectorSubrangeAccessor::Vdf_VectorSubrangeAccessor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/exec/vdf/vectorSubrangeAccessor.h, строка 47 · function

```
Vdf_VectorSubrangeAccessor::Vdf_VectorSubrangeAccessor(Vdf_VectorData * data,const Vdf_VectorData::Info & info)
```

AST · строки 47–63

```
50 Инициализирует — : _boxedRanges(nullptr)
52 Объявляет — const std::type_info &haveType = data->GetTypeInfo();
53 Объявляет — const std::type_info &wantType = typeid(T);
54 Если (ARCH_UNLIKELY(!TfSafeTypeCompare(haveType, wantType)))
55   Вызывает Vdf_VectorSubrangeAccessorPostFatalError(haveType, wantType)
58 Если (info.layout == Vdf_VectorData::Info::Layout::Boxed)
59   Объявляет — const Vdf_BoxedContainer<T> *boxedContainer = static_cast<const Vdf_BoxedContainer<T>*>(info.data);
61   Записывает в _boxedRanges значение &boxedContainer->GetRanges()
```

