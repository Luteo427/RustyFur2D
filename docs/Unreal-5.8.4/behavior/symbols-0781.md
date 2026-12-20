# Записи 780001–781000

[По модулям](README.md) · [Предыдущий том](symbols-0780.md) · [Следующий том](symbols-0782.md)

<a id="sym-780001"></a>

## Vt_DefaultValueFactory::Invoke

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/proxyPolicies.h, строка 144 · function

```
Vt_DefaultValueHolder Vt_DefaultValueFactory::Invoke()
```

AST · строки 144–147

```
145 Вызывает TF_AXIOM(false && "Failed VtValue::Get<SdfPayloadTypePolicy> not allowed")
146 Возвращает Vt_DefaultValueHolder::Create((void*)0)
```

<a id="sym-780002"></a>

## SdfReferenceTypePolicy::Canonicalize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/proxyPolicies.h, строка 158 · function

```
const value_type & SdfReferenceTypePolicy::Canonicalize(const value_type & x)
```

Границы Ctags · строки 158–161

```
160 Возвращает x
```

<a id="sym-780003"></a>

## SdfReferenceTypePolicy::Canonicalize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/proxyPolicies.h, строка 163 · function

```
const std::vector<value_type> & SdfReferenceTypePolicy::Canonicalize(const std::vector<value_type> & x)
```

Границы Ctags · строки 163–167

```
166 Возвращает x
```

<a id="sym-780004"></a>

## Vt_DefaultValueFactory::Invoke

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/proxyPolicies.h, строка 173 · function

```
Vt_DefaultValueHolder Vt_DefaultValueFactory::Invoke()
```

AST · строки 173–176

```
174 Вызывает TF_AXIOM(false && "Failed VtValue::Get<SdfReferenceTypePolicy> not allowed")
175 Возвращает Vt_DefaultValueHolder::Create((void*)0)
```

<a id="sym-780005"></a>

## SdfSubLayerTypePolicy::Canonicalize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/proxyPolicies.h, строка 187 · function

```
const value_type & SdfSubLayerTypePolicy::Canonicalize(const value_type & x)
```

Границы Ctags · строки 187–190

```
189 Возвращает x
```

<a id="sym-780006"></a>

## SdfSubLayerTypePolicy::Canonicalize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/proxyPolicies.h, строка 192 · function

```
const std::vector<value_type> & SdfSubLayerTypePolicy::Canonicalize(const std::vector<value_type> & x)
```

Границы Ctags · строки 192–196

```
195 Возвращает x
```

<a id="sym-780007"></a>

## SdfRelocatesMapProxyValuePolicy::CanonicalizeType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/proxyPolicies.h, строка 212 · prototype

```
SDF_API Type SdfRelocatesMapProxyValuePolicy::CanonicalizeType(const SdfSpecHandle & v,const Type & x)
```

Реализация для этой записи пока не установлена.

<a id="sym-780008"></a>

## SdfRelocatesMapProxyValuePolicy::CanonicalizeKey

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/proxyPolicies.h, строка 214 · prototype

```
SDF_API key_type SdfRelocatesMapProxyValuePolicy::CanonicalizeKey(const SdfSpecHandle & v,const key_type & x)
```

Реализация для этой записи пока не установлена.

<a id="sym-780009"></a>

## SdfRelocatesMapProxyValuePolicy::CanonicalizeValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/proxyPolicies.h, строка 217 · prototype

```
SDF_API mapped_type SdfRelocatesMapProxyValuePolicy::CanonicalizeValue(const SdfSpecHandle & v,const mapped_type & x)
```

Реализация для этой записи пока не установлена.

<a id="sym-780010"></a>

## SdfRelocatesMapProxyValuePolicy::CanonicalizePair

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/proxyPolicies.h, строка 220 · prototype

```
SDF_API value_type SdfRelocatesMapProxyValuePolicy::CanonicalizePair(const SdfSpecHandle & v,const value_type & x)
```

Реализация для этой записи пока не установлена.

<a id="sym-780011"></a>

## SdfGenericSpecViewPredicate::SdfGenericSpecViewPredicate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/proxyPolicies.h, строка 230 · function

```
SdfGenericSpecViewPredicate::SdfGenericSpecViewPredicate(SdfSpecType type)
```

AST · строки 230–230

```
230 Инициализирует — : _type(type)
230 Пустое тело функции.
```

<a id="sym-780012"></a>

## SdfGenericSpecViewPredicate::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/proxyPolicies.h, строка 233 · function

```
bool SdfGenericSpecViewPredicate::operator ()(const SdfHandle<T> & x) const
```

AST · строки 233–240

```
236 Если (x)
237   Возвращает x->GetSpecType() == _type
239 Возвращает false
```

<a id="sym-780013"></a>

## SdfAttributeViewPredicate::SdfAttributeViewPredicate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/proxyPolicies.h, строка 253 · prototype

```
SDF_API SdfAttributeViewPredicate::SdfAttributeViewPredicate()
```

Реализация для этой записи пока не установлена.

<a id="sym-780014"></a>

## SdfRelationshipViewPredicate::SdfRelationshipViewPredicate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/proxyPolicies.h, строка 263 · prototype

```
SDF_API SdfRelationshipViewPredicate::SdfRelationshipViewPredicate()
```

Реализация для этой записи пока не установлена.

<a id="sym-780015"></a>

## SDF_DECLARE_HANDLES

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/proxyTypes.h, строка 22 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE SDF_DECLARE_HANDLES(SdfSpec)
```

[Одноимённые определения макроса](macros.md#macro-1769)

<a id="sym-780016"></a>

## SdfGetNameEditorProxy

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/proxyTypes.h, строка 62 · prototype

```
SdfNameEditorProxy SdfGetNameEditorProxy(const SdfSpecHandle & spec,const TfToken & nameField)
```

Реализация для этой записи пока не установлена.

<a id="sym-780017"></a>

## SdfGetPathEditorProxy

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/proxyTypes.h, строка 69 · prototype

```
SdfPathEditorProxy SdfGetPathEditorProxy(const SdfSpecHandle & spec,const TfToken & pathField)
```

Реализация для этой записи пока не установлена.

<a id="sym-780018"></a>

## SdfGetReferenceEditorProxy

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/proxyTypes.h, строка 76 · prototype

```
SdfReferenceEditorProxy SdfGetReferenceEditorProxy(const SdfSpecHandle & spec,const TfToken & referenceField)
```

Реализация для этой записи пока не установлена.

<a id="sym-780019"></a>

## SdfGetPayloadEditorProxy

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/proxyTypes.h, строка 83 · prototype

```
SdfPayloadEditorProxy SdfGetPayloadEditorProxy(const SdfSpecHandle & spec,const TfToken & payloadField)
```

Реализация для этой записи пока не установлена.

<a id="sym-780020"></a>

## SdfGetNameOrderProxy

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/proxyTypes.h, строка 90 · prototype

```
SdfNameOrderProxy SdfGetNameOrderProxy(const SdfSpecHandle & spec,const TfToken & orderField)
```

Реализация для этой записи пока не установлена.

<a id="sym-780021"></a>

## SDF_DECLARE_HANDLES

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pseudoRootSpec.h, строка 18 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE SDF_DECLARE_HANDLES(SdfPseudoRootSpec)
```

[Одноимённые определения макроса](macros.md#macro-1769)

<a id="sym-780022"></a>

## SdfPseudoRootSpec::SDF_DECLARE_SPEC

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pseudoRootSpec.h, строка 22 · prototype

```
SdfPseudoRootSpec::SDF_DECLARE_SPEC(SdfPseudoRootSpec,SdfPrimSpec)
```

[Одноимённые определения макроса](macros.md#macro-1770)

<a id="sym-780023"></a>

## SdfPyChildrenProxy::SdfPyChildrenProxy

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pyChildrenProxy.h, строка 34 · function

```
SdfPyChildrenProxy::SdfPyChildrenProxy(const Proxy & proxy)
```

AST · строки 34–37

```
34 Инициализирует — : _proxy(proxy)
36 Вызывает _Init()
```

<a id="sym-780024"></a>

## SdfPyChildrenProxy::SdfPyChildrenProxy

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pyChildrenProxy.h, строка 39 · function

```
SdfPyChildrenProxy::SdfPyChildrenProxy(const View & view,const std::string & type,int permission=Proxy::CanSet|Proxy::CanInsert|Proxy::CanErase)
```

AST · строки 39–46

```
42 Инициализирует — : _proxy(view, type, permission)
45 Вызывает _Init()
```

<a id="sym-780025"></a>

## SdfPyChildrenProxy::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pyChildrenProxy.h, строка 48 · function

```
bool SdfPyChildrenProxy::operator ==(const This & other) const
```

Результат определяет оператор == для левого операнда _proxy и правого операнда other._proxy.

AST · строки 48–51

```
50 Возвращает _proxy == other._proxy
```

<a id="sym-780026"></a>

## SdfPyChildrenProxy::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pyChildrenProxy.h, строка 53 · function

```
bool SdfPyChildrenProxy::operator !=(const This & other) const
```

Результат определяет оператор != для левого операнда _proxy и правого операнда other._proxy.

AST · строки 53–56

```
55 Возвращает _proxy != other._proxy
```

<a id="sym-780027"></a>

## SdfPyChildrenProxy::_ExtractItem::Get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pyChildrenProxy.h, строка 63 · function

```
pxr_boost::python::object SdfPyChildrenProxy::_ExtractItem::Get(const _const_iterator & i)
```

Возвращает результат pxr_boost::python::make_tuple с аргументами i->first, i->second. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–66

```
65 Возвращает pxr_boost::python::make_tuple(i->first, i->second)
```

<a id="sym-780028"></a>

## SdfPyChildrenProxy::_ExtractKey::Get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pyChildrenProxy.h, строка 70 · function

```
pxr_boost::python::object SdfPyChildrenProxy::_ExtractKey::Get(const _const_iterator & i)
```

Возвращает результат pxr_boost::python::object с аргументами i->first. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–73

```
72 Возвращает pxr_boost::python::object(i->first)
```

<a id="sym-780029"></a>

## SdfPyChildrenProxy::_ExtractValue::Get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pyChildrenProxy.h, строка 77 · function

```
pxr_boost::python::object SdfPyChildrenProxy::_ExtractValue::Get(const _const_iterator & i)
```

Возвращает результат pxr_boost::python::object с аргументами i->second. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–80

```
79 Возвращает pxr_boost::python::object(i->second)
```

<a id="sym-780030"></a>

## SdfPyChildrenProxy::_Iterator::_Iterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pyChildrenProxy.h, строка 86 · function

```
SdfPyChildrenProxy::_Iterator::_Iterator(const pxr_boost::python::object & object)
```

AST · строки 86–91

```
86 Инициализирует — : _object(object), _owner(pxr_boost::python::extract<const This&>(object)()._proxy)
90 Записывает в _cur значение _owner.begin()
```

<a id="sym-780031"></a>

## SdfPyChildrenProxy::_Iterator::GetCopy

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pyChildrenProxy.h, строка 93 · function

```
_Iterator<E> SdfPyChildrenProxy::_Iterator::GetCopy() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

AST · строки 93–96

```
95 Возвращает *this
```

<a id="sym-780032"></a>

## SdfPyChildrenProxy::_Iterator::GetNext

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pyChildrenProxy.h, строка 98 · function

```
pxr_boost::python::object SdfPyChildrenProxy::_Iterator::GetNext()
```

AST · строки 98–106

```
100 Если (_cur == _owner.end())
101   Вызывает TfPyThrowStopIteration("End of ChildrenProxy iteration")
103 Объявляет — pxr_boost::python::object result = E::Get(_cur);
104 Операция — ++_cur
105 Возвращает result
```

<a id="sym-780033"></a>

## SdfPyChildrenProxy::_Init

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pyChildrenProxy.h, строка 114 · function

```
void SdfPyChildrenProxy::_Init()
```

AST · строки 114–117

```
116 Вызывает TfPyWrapOnce<This>(&This::_Wrap)
```

<a id="sym-780034"></a>

## SdfPyChildrenProxy::_Wrap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pyChildrenProxy.h, строка 119 · function

```
void SdfPyChildrenProxy::_Wrap()
```

AST · строки 119–169

```
121 Объявляет — using namespace pxr_boost::python;
123 Объявляет — std::string name = _GetName();
125 Объявляет — scope thisScope = class_<This>(name.c_str(), no_init) .def("__repr__", &This::_GetRepr, TfPyRaiseOnError<>()) .def("__len__", &This::_GetSize, TfPyRaiseOnError<>()) .def("__getitem__", &This::_GetItemByKey, TfPyRaiseOnError<>()) .def("__getitem__", &This::_GetItemByIndex, TfPyRaiseOnError<>()) .def("__setitem__", &This::_SetItemByKey, TfPyRaiseOnError<>()) .def("__setitem__", &This::_SetItemBySlice, TfPyRaiseOnError<>()) .def("__delitem__", &This::_DelItemByKey, TfPyRaiseOnError<>()) .def("__delitem__", &This::_DelItemByIndex, TfPyRaiseOnError<>()) .def("__contains__", &This::_HasKey, TfPyRaiseOnError<>()) .def("__contains__", &This::_HasValue, TfPyRaiseOnError<>()) .def("__iter__", &This::_GetValueIterator, TfPyRaiseOnError<>()) .def("clear", &This::_Clear, TfPyRaiseOnError<>()) .def("append", &This::_AppendItem, TfPyRaiseOnError<>()) .def("insert", &This::_InsertItemByIndex, TfPyRaiseOnError<>()) .def("get", &This::_PyGet, TfPyRaiseOnError<>()) .def("get", &This::_PyGetDefault, TfPyRaiseOnError<>()) .def("items", &This::_GetItemIterator, TfPyRaiseOnError<>()) .def("keys", &This::_GetKeyIterator, TfPyRaiseOnError<>()) .def("values", &This::_GetValueIterator, TfPyRaiseOnError<>()) .def("index", &This::_FindIndexByKey, TfPyRaiseOnError<>()) .def("index", &This::_FindIndexByValue, TfPyRaiseOnError<>()) .def("__eq__", &This::operator==, TfPyRaiseOnError<>()) .def("__ne__", &This::operator!=, TfPyRaiseOnError<>()) ;
152 Вызывает class_<_Iterator<_ExtractItem> > ((name + "_Iterator").c_str(), no_init) .def("__iter__", &This::template _Iterator<_ExtractItem>::GetCopy) .def("__next__", &This::template _Iterator<_ExtractItem>::GetNext)
158 Вызывает class_<_Iterator<_ExtractKey> > ((name + "_KeyIterator").c_str(), no_init) .def("__iter__", &This::template _Iterator<_ExtractKey>::GetCopy) .def("__next__", &This::template _Iterator<_ExtractKey>::GetNext)
164 Вызывает class_<_Iterator<_ExtractValue> > ((name + "_ValueIterator").c_str(), no_init) .def("__iter__", &This::template _Iterator<_ExtractValue>::GetCopy) .def("__next__", &This::template _Iterator<_ExtractValue>::GetNext)
```

<a id="sym-780035"></a>

## SdfPyChildrenProxy::_GetName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pyChildrenProxy.h, строка 171 · function

```
std::string SdfPyChildrenProxy::_GetName()
```

AST · строки 171–181

```
173 Объявляет — std::string name = "ChildrenProxy_" + ArchGetDemangled<View>();
175 Записывает в name значение TfStringReplace(name, " ", "_")
176 Записывает в name значение TfStringReplace(name, ",", "_")
177 Записывает в name значение TfStringReplace(name, "::", "_")
178 Записывает в name значение TfStringReplace(name, "<", "_")
179 Записывает в name значение TfStringReplace(name, ">", "_")
180 Возвращает name
```

<a id="sym-780036"></a>

## SdfPyChildrenProxy::_GetView

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pyChildrenProxy.h, строка 183 · function

```
const View & SdfPyChildrenProxy::_GetView() const
```

Границы Ctags · строки 183–186

```
185 Возвращает _proxy._view
```

<a id="sym-780037"></a>

## SdfPyChildrenProxy::_GetView

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pyChildrenProxy.h, строка 188 · function

```
View & SdfPyChildrenProxy::_GetView()
```

Границы Ctags · строки 188–191

```
190 Возвращает _proxy._view
```

<a id="sym-780038"></a>

## SdfPyChildrenProxy::_GetRepr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pyChildrenProxy.h, строка 193 · function

```
std::string SdfPyChildrenProxy::_GetRepr() const
```

AST · строки 193–206

```
195 Объявляет — std::string result("{");
196 Если (! _proxy.empty())
197   Объявляет — _const_iterator i = _proxy.begin(), n = _proxy.end();
198   Обновляет result операцией += с TfPyRepr(i->first) + ": " + TfPyRepr(i->second)
199   Цикл с условием — while (++i != n)
200     Обновляет result операцией += с ", " + TfPyRepr(i->first) + ": " + TfPyRepr(i->second)
204 Обновляет result операцией += с "}"
205 Возвращает result
```

<a id="sym-780039"></a>

## SdfPyChildrenProxy::_GetSize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pyChildrenProxy.h, строка 208 · function

```
size_type SdfPyChildrenProxy::_GetSize() const
```

Возвращает результат _proxy.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 208–211

```
210 Возвращает _proxy.size()
```

<a id="sym-780040"></a>

## SdfPyChildrenProxy::_GetItemByKey

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pyChildrenProxy.h, строка 213 · function

```
mapped_type SdfPyChildrenProxy::_GetItemByKey(const key_type & key) const
```

AST · строки 213–223

```
215 Объявляет — _view_const_iterator i = _GetView().find(key);
216 Если (i == _GetView().end())
217   Вызывает TfPyThrowIndexError(TfPyRepr(key))
218   Возвращает mapped_type()
220 Иначе
221   Возвращает *i
```

<a id="sym-780041"></a>

## SdfPyChildrenProxy::_GetItemByIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pyChildrenProxy.h, строка 225 · function

```
mapped_type SdfPyChildrenProxy::_GetItemByIndex(int index) const
```

AST · строки 225–229

```
227 Записывает в index значение TfPyNormalizeIndex(index, _proxy.size(), true /*throwError*/)
228 Возвращает _GetView()[index]
```

<a id="sym-780042"></a>

## SdfPyChildrenProxy::_SetItemByKey

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pyChildrenProxy.h, строка 231 · function

```
void SdfPyChildrenProxy::_SetItemByKey(const key_type & key,const mapped_type & value)
```

AST · строки 231–235

```
233 Вызывает TF_CODING_ERROR("can't directly reparent a %s", _proxy._GetType().c_str())
```

<a id="sym-780043"></a>

## SdfPyChildrenProxy::_SetItemBySlice

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pyChildrenProxy.h, строка 237 · function

```
void SdfPyChildrenProxy::_SetItemBySlice(const pxr_boost::python::slice & slice,const mapped_vector_type & values)
```

AST · строки 237–248

```
240 Если (! TfPyIsNone(slice.start()) || ! TfPyIsNone(slice.stop()) || ! TfPyIsNone(slice.step()))
243   Вызывает TfPyThrowIndexError("can only assign to full slice [:]")
245 Иначе
246   Вызывает _proxy._Copy(values)
```

<a id="sym-780044"></a>

## SdfPyChildrenProxy::_DelItemByKey

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pyChildrenProxy.h, строка 250 · function

```
void SdfPyChildrenProxy::_DelItemByKey(const key_type & key)
```

AST · строки 250–256

```
252 Если (_GetView().find(key) == _GetView().end())
253   Вызывает TfPyThrowIndexError(TfPyRepr(key))
255 Вызывает _proxy._Erase(key)
```

<a id="sym-780045"></a>

## SdfPyChildrenProxy::_DelItemByIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pyChildrenProxy.h, строка 258 · function

```
void SdfPyChildrenProxy::_DelItemByIndex(int index)
```

AST · строки 258–261

```
260 Вызывает _proxy._Erase(_GetView().key(_GetItemByIndex(index)))
```

<a id="sym-780046"></a>

## SdfPyChildrenProxy::_Clear

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pyChildrenProxy.h, строка 263 · function

```
void SdfPyChildrenProxy::_Clear()
```

AST · строки 263–266

```
265 Вызывает _proxy._Copy(mapped_vector_type())
```

<a id="sym-780047"></a>

## SdfPyChildrenProxy::_AppendItem

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pyChildrenProxy.h, строка 268 · function

```
void SdfPyChildrenProxy::_AppendItem(const mapped_type & value)
```

AST · строки 268–271

```
270 Вызывает _proxy._Insert(value, _proxy.size())
```

<a id="sym-780048"></a>

## SdfPyChildrenProxy::_InsertItemByIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pyChildrenProxy.h, строка 273 · function

```
void SdfPyChildrenProxy::_InsertItemByIndex(int index,const mapped_type & value)
```

AST · строки 273–281

```
276 Записывает в index значение index < (int)_proxy.size() ? TfPyNormalizeIndex(index, _proxy.size(), false /*throwError*/) : -1
280 Вызывает _proxy._Insert(value, index)
```

<a id="sym-780049"></a>

## SdfPyChildrenProxy::_PyGet

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pyChildrenProxy.h, строка 283 · function

```
pxr_boost::python::object SdfPyChildrenProxy::_PyGet(const key_type & key) const
```

AST · строки 283–288

```
285 Объявляет — _view_const_iterator i = _GetView().find(key);
286 Возвращает i == _GetView().end() ? pxr_boost::python::object() : pxr_boost::python::object(*i)
```

<a id="sym-780050"></a>

## SdfPyChildrenProxy::_PyGetDefault

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pyChildrenProxy.h, строка 290 · function

```
pxr_boost::python::object SdfPyChildrenProxy::_PyGetDefault(const key_type & key,const mapped_type & def) const
```

AST · строки 290–296

```
293 Объявляет — _view_const_iterator i = _GetView().find(key);
294 Возвращает i == _GetView().end() ? pxr_boost::python::object(def) : pxr_boost::python::object(*i)
```

<a id="sym-780051"></a>

## SdfPyChildrenProxy::_HasKey

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pyChildrenProxy.h, строка 298 · function

```
bool SdfPyChildrenProxy::_HasKey(const key_type & key) const
```

AST · строки 298–301

```
300 Возвращает _GetView().find(key) != _GetView().end()
```

<a id="sym-780052"></a>

## SdfPyChildrenProxy::_HasValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pyChildrenProxy.h, строка 303 · function

```
bool SdfPyChildrenProxy::_HasValue(const mapped_type & value) const
```

AST · строки 303–306

```
305 Возвращает _GetView().find(value) != _GetView().end()
```

<a id="sym-780053"></a>

## SdfPyChildrenProxy::_GetItemIterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pyChildrenProxy.h, строка 309 · function

```
_Iterator<_ExtractItem> SdfPyChildrenProxy::_GetItemIterator(const pxr_boost::python::object & x)
```

AST · строки 309–312

```
311 Возвращает _Iterator<_ExtractItem>(x)
```

<a id="sym-780054"></a>

## SdfPyChildrenProxy::_GetKeyIterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pyChildrenProxy.h, строка 315 · function

```
_Iterator<_ExtractKey> SdfPyChildrenProxy::_GetKeyIterator(const pxr_boost::python::object & x)
```

AST · строки 315–318

```
317 Возвращает _Iterator<_ExtractKey>(x)
```

<a id="sym-780055"></a>

## SdfPyChildrenProxy::_GetValueIterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pyChildrenProxy.h, строка 321 · function

```
_Iterator<_ExtractValue> SdfPyChildrenProxy::_GetValueIterator(const pxr_boost::python::object & x)
```

AST · строки 321–324

```
323 Возвращает _Iterator<_ExtractValue>(x)
```

<a id="sym-780056"></a>

## SdfPyChildrenProxy::_Get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pyChildrenProxy.h, строка 327 · function

```
pxr_boost::python::list SdfPyChildrenProxy::_Get() const
```

AST · строки 327–334

```
329 Объявляет — pxr_boost::python::list result;
330 Цикл — for (_const_iterator i = _proxy.begin(), n = _proxy.end(); i != n; ++i)
331   Вызывает result.append(E::Get(i))
333 Возвращает result
```

<a id="sym-780057"></a>

## SdfPyChildrenProxy::_FindIndexByKey

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pyChildrenProxy.h, строка 336 · function

```
int SdfPyChildrenProxy::_FindIndexByKey(const key_type & key) const
```

AST · строки 336–340

```
338 Объявляет — size_t i = std::distance(_GetView().begin(), _GetView().find(key));
339 Возвращает i == _GetView().size() ? -1 : i
```

<a id="sym-780058"></a>

## SdfPyChildrenProxy::_FindIndexByValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pyChildrenProxy.h, строка 342 · function

```
int SdfPyChildrenProxy::_FindIndexByValue(const mapped_type & value) const
```

AST · строки 342–346

```
344 Объявляет — size_t i = std::distance(_GetView().begin(), _GetView().find(value));
345 Возвращает i == _GetView().size() ? -1 : i
```

<a id="sym-780059"></a>

## SdfPyWrapChildrenView::SdfPyWrapChildrenView

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pyChildrenView.h, строка 32 · function

```
SdfPyWrapChildrenView::SdfPyWrapChildrenView()
```

AST · строки 32–35

```
34 Вызывает TfPyWrapOnce<View>(&This::_Wrap)
```

<a id="sym-780060"></a>

## SdfPyWrapChildrenView::_ExtractItem::Get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pyChildrenView.h, строка 39 · function

```
pxr_boost::python::object SdfPyWrapChildrenView::_ExtractItem::Get(const View & x,const const_iterator & i)
```

AST · строки 39–42

```
41 Возвращает pxr_boost::python::make_tuple(x.key(i), *i)
```

<a id="sym-780061"></a>

## SdfPyWrapChildrenView::_ExtractKey::Get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pyChildrenView.h, строка 46 · function

```
pxr_boost::python::object SdfPyWrapChildrenView::_ExtractKey::Get(const View & x,const const_iterator & i)
```

AST · строки 46–49

```
48 Возвращает pxr_boost::python::object(x.key(i))
```

<a id="sym-780062"></a>

## SdfPyWrapChildrenView::_ExtractValue::Get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pyChildrenView.h, строка 53 · function

```
pxr_boost::python::object SdfPyWrapChildrenView::_ExtractValue::Get(const View & x,const const_iterator & i)
```

Возвращает результат pxr_boost::python::object с аргументами *i. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–56

```
55 Возвращает pxr_boost::python::object(*i)
```

<a id="sym-780063"></a>

## SdfPyWrapChildrenView::_Iterator::_Iterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pyChildrenView.h, строка 62 · function

```
SdfPyWrapChildrenView::_Iterator::_Iterator(const pxr_boost::python::object & object)
```

AST · строки 62–69

```
62 Инициализирует — : _object(object), _owner(pxr_boost::python::extract<const View&>(object)), _cur(_owner.begin()), _end(_owner.end())
67 Пустое тело функции.
```

<a id="sym-780064"></a>

## SdfPyWrapChildrenView::_Iterator::GetCopy

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pyChildrenView.h, строка 71 · function

```
_Iterator<E> SdfPyWrapChildrenView::_Iterator::GetCopy() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

AST · строки 71–74

```
73 Возвращает *this
```

<a id="sym-780065"></a>

## SdfPyWrapChildrenView::_Iterator::GetNext

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pyChildrenView.h, строка 76 · function

```
pxr_boost::python::object SdfPyWrapChildrenView::_Iterator::GetNext()
```

AST · строки 76–84

```
78 Если (_cur == _end)
79   Вызывает TfPyThrowStopIteration("End of ChildrenProxy iteration")
81 Объявляет — pxr_boost::python::object result = E::Get(_owner, _cur);
82 Операция — ++_cur
83 Возвращает result
```

<a id="sym-780066"></a>

## SdfPyWrapChildrenView::_Wrap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pyChildrenView.h, строка 93 · function

```
void SdfPyWrapChildrenView::_Wrap()
```

AST · строки 93–139

```
95 Объявляет — using namespace pxr_boost::python;
97 Объявляет — std::string name = _GetName();
103 Объявляет — scope thisScope = class_<View>(name.c_str(), no_init) .def("__repr__", &This::_GetRepr) .def("__len__", &View::size) .def("__getitem__", &This::_GetItemByKey) .def("__getitem__", &This::_GetItemByIndex) .def("get", &This::_PyGet) .def("__contains__", &This::_HasKey) .def("__contains__", &This::_HasValue) .def("__iter__", &This::_GetValueIterator) .def("items", &This::_GetItemIterator) .def("keys", &This::_GetKeyIterator) .def("values", &This::_GetValueIterator) .def("index", &This::_FindIndexByKey) .def("index", &This::_FindIndexByValue) .def(self == self) .def(self != self) ;
122 Вызывает class_<_Iterator<_ExtractItem> > ((name + "_Iterator").c_str(), no_init) .def("__iter__", &This::template _Iterator<_ExtractItem>::GetCopy) .def("__next__", &This::template _Iterator<_ExtractItem>::GetNext)
128 Вызывает class_<_Iterator<_ExtractKey> > ((name + "_KeyIterator").c_str(), no_init) .def("__iter__", &This::template _Iterator<_ExtractKey>::GetCopy) .def("__next__", &This::template _Iterator<_ExtractKey>::GetNext)
134 Вызывает class_<_Iterator<_ExtractValue> > ((name + "_ValueIterator").c_str(), no_init) .def("__iter__", &This::template _Iterator<_ExtractValue>::GetCopy) .def("__next__", &This::template _Iterator<_ExtractValue>::GetNext)
```

<a id="sym-780067"></a>

## SdfPyWrapChildrenView::_GetName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pyChildrenView.h, строка 141 · function

```
std::string SdfPyWrapChildrenView::_GetName()
```

AST · строки 141–152

```
143 Объявляет — std::string name = "ChildrenView_" + ArchGetDemangled<ChildPolicy>() + "_" + ArchGetDemangled<Predicate>();
146 Записывает в name значение TfStringReplace(name, " ", "_")
147 Записывает в name значение TfStringReplace(name, ",", "_")
148 Записывает в name значение TfStringReplace(name, "::", "_")
149 Записывает в name значение TfStringReplace(name, "<", "_")
150 Записывает в name значение TfStringReplace(name, ">", "_")
151 Возвращает name
```

<a id="sym-780068"></a>

## SdfPyWrapChildrenView::_GetRepr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pyChildrenView.h, строка 154 · function

```
std::string SdfPyWrapChildrenView::_GetRepr(const View & x)
```

AST · строки 154–166

```
156 Объявляет — std::string result("{");
157 Если (! x.empty())
158   Объявляет — const_iterator i = x.begin(), n = x.end();
159   Обновляет result операцией += с TfPyRepr(x.key(i)) + ": " + TfPyRepr(*i)
160   Цикл с условием — while (++i != n)
161     Обновляет result операцией += с ", " + TfPyRepr(x.key(i)) + ": " + TfPyRepr(*i)
164 Обновляет result операцией += с "}"
165 Возвращает result
```

<a id="sym-780069"></a>

## SdfPyWrapChildrenView::_GetItemByKey

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pyChildrenView.h, строка 168 · function

```
value_type SdfPyWrapChildrenView::_GetItemByKey(const View & x,const key_type & key)
```

AST · строки 168–178

```
170 Объявляет — const_iterator i = x.find(key);
171 Если (i == x.end())
172   Вызывает TfPyThrowIndexError(TfPyRepr(key))
173   Возвращает value_type()
175 Иначе
176   Возвращает *i
```

<a id="sym-780070"></a>

## SdfPyWrapChildrenView::_GetItemByIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pyChildrenView.h, строка 180 · function

```
value_type SdfPyWrapChildrenView::_GetItemByIndex(const View & x,size_t index)
```

AST · строки 180–186

```
182 Если (index >= x.size())
183   Вызывает TfPyThrowIndexError("list index out of range")
185 Возвращает x[index]
```

<a id="sym-780071"></a>

## SdfPyWrapChildrenView::_PyGet

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pyChildrenView.h, строка 188 · function

```
pxr_boost::python::object SdfPyWrapChildrenView::_PyGet(const View & x,const key_type & key)
```

AST · строки 188–193

```
190 Объявляет — const_iterator i = x.find(key);
191 Возвращает i == x.end() ? pxr_boost::python::object() : pxr_boost::python::object(*i)
```

<a id="sym-780072"></a>

## SdfPyWrapChildrenView::_HasKey

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pyChildrenView.h, строка 195 · function

```
bool SdfPyWrapChildrenView::_HasKey(const View & x,const key_type & key)
```

AST · строки 195–198

```
197 Возвращает x.find(key) != x.end()
```

<a id="sym-780073"></a>

## SdfPyWrapChildrenView::_HasValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pyChildrenView.h, строка 200 · function

```
bool SdfPyWrapChildrenView::_HasValue(const View & x,const value_type & value)
```

AST · строки 200–203

```
202 Возвращает x.find(value) != x.end()
```

<a id="sym-780074"></a>

## SdfPyWrapChildrenView::_GetItemIterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pyChildrenView.h, строка 206 · function

```
_Iterator<_ExtractItem> SdfPyWrapChildrenView::_GetItemIterator(const pxr_boost::python::object & x)
```

AST · строки 206–209

```
208 Возвращает _Iterator<_ExtractItem>(x)
```

<a id="sym-780075"></a>

## SdfPyWrapChildrenView::_GetKeyIterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pyChildrenView.h, строка 212 · function

```
_Iterator<_ExtractKey> SdfPyWrapChildrenView::_GetKeyIterator(const pxr_boost::python::object & x)
```

AST · строки 212–215

```
214 Возвращает _Iterator<_ExtractKey>(x)
```

<a id="sym-780076"></a>

## SdfPyWrapChildrenView::_GetValueIterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pyChildrenView.h, строка 218 · function

```
_Iterator<_ExtractValue> SdfPyWrapChildrenView::_GetValueIterator(const pxr_boost::python::object & x)
```

AST · строки 218–221

```
220 Возвращает _Iterator<_ExtractValue>(x)
```

<a id="sym-780077"></a>

## SdfPyWrapChildrenView::_Get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pyChildrenView.h, строка 224 · function

```
pxr_boost::python::list SdfPyWrapChildrenView::_Get(const View & x)
```

AST · строки 224–231

```
226 Объявляет — pxr_boost::python::list result;
227 Цикл — for (const_iterator i = x.begin(), n = x.end(); i != n; ++i)
228   Вызывает result.append(E::Get(x, i))
230 Возвращает result
```

<a id="sym-780078"></a>

## SdfPyWrapChildrenView::_FindIndexByKey

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pyChildrenView.h, строка 233 · function

```
int SdfPyWrapChildrenView::_FindIndexByKey(const View & x,const key_type & key)
```

AST · строки 233–237

```
235 Объявляет — size_t i = std::distance(x.begin(), x.find(key));
236 Возвращает i == x.size() ? -1 : i
```

<a id="sym-780079"></a>

## SdfPyWrapChildrenView::_FindIndexByValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pyChildrenView.h, строка 239 · function

```
int SdfPyWrapChildrenView::_FindIndexByValue(const View & x,const value_type & value)
```

AST · строки 239–243

```
241 Объявляет — size_t i = std::distance(x.begin(), x.find(value));
242 Возвращает i == x.size() ? -1 : i
```

<a id="sym-780080"></a>

## Sdf_PyListEditorUtils::ApplyHelper::ApplyHelper

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pyListEditorProxy.h, строка 33 · function

```
Sdf_PyListEditorUtils::ApplyHelper::ApplyHelper(const T & owner,const pxr_boost::python::object & callback)
```

AST · строки 33–38

```
33 Инициализирует — : _owner(owner), _callback(callback)
36 Пустое тело функции.
```

<a id="sym-780081"></a>

## Sdf_PyListEditorUtils::ApplyHelper::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pyListEditorProxy.h, строка 40 · function

```
std::optional<V> Sdf_PyListEditorUtils::ApplyHelper::operator ()(SdfListOpType op,const V & value)
```

AST · строки 40–57

```
42 Объявляет — using namespace pxr_boost::python;
44 Объявляет — TfPyLock pyLock;
45 Объявляет — object result = _callback(_owner, value, op);
46 Если (! TfPyIsNone(result))
47   Объявляет — extract<V> e(result);
48   Если (e.check())
49     Возвращает std::optional<V>(e())
51   Иначе
52     Вызывает TF_CODING_ERROR("ApplyEditsToList callback has " "incorrect return type.")
56 Возвращает std::optional<V>()
```

<a id="sym-780082"></a>

## Sdf_PyListEditorUtils::ModifyHelper::ModifyHelper

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pyListEditorProxy.h, строка 67 · function

```
Sdf_PyListEditorUtils::ModifyHelper::ModifyHelper(const pxr_boost::python::object & callback)
```

AST · строки 67–71

```
67 Инициализирует — : _callback(callback)
69 Пустое тело функции.
```

<a id="sym-780083"></a>

## Sdf_PyListEditorUtils::ModifyHelper::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pyListEditorProxy.h, строка 73 · function

```
std::optional<V> Sdf_PyListEditorUtils::ModifyHelper::operator ()(const V & value)
```

AST · строки 73–90

```
75 Объявляет — using namespace pxr_boost::python;
77 Объявляет — TfPyLock pyLock;
78 Объявляет — object result = _callback(value);
79 Если (! TfPyIsNone(result))
80   Объявляет — extract<V> e(result);
81   Если (e.check())
82     Возвращает std::optional<V>(e())
84   Иначе
85     Вызывает TF_CODING_ERROR("ModifyItemEdits callback has " "incorrect return type.")
89 Возвращает std::optional<V>()
```

<a id="sym-780084"></a>

## SdfPyWrapListEditorProxy::SdfPyWrapListEditorProxy

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pyListEditorProxy.h, строка 109 · function

```
SdfPyWrapListEditorProxy::SdfPyWrapListEditorProxy()
```

AST · строки 109–113

```
111 Вызывает TfPyWrapOnce<Type>(&This::_Wrap)
112 Вызывает SdfPyWrapListProxy<ListProxy>()
```

<a id="sym-780085"></a>

## SdfPyWrapListEditorProxy::_Wrap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pyListEditorProxy.h, строка 116 · function

```
void SdfPyWrapListEditorProxy::_Wrap()
```

AST · строки 116–170

```
118 Объявляет — using namespace pxr_boost::python;
120 Вызывает class_<Type>(_GetName().c_str(), no_init) .def("__str__", &This::_GetStr) .add_property("isExpired", &Type::IsExpired) .add_property("explicitItems", &Type::GetExplicitItems, &This::_SetExplicitProxy) .add_property("addedItems", &Type::GetAddedItems, &This::_SetAddedProxy) .add_property("prependedItems", &Type::GetPrependedItems, &This::_SetPrependedProxy) .add_property("appendedItems", &Type::GetAppendedItems, &This::_SetAppendedProxy) .add_property("deletedItems", &Type::GetDeletedItems, &This::_SetDeletedProxy) .add_property("orderedItems", &Type::GetOrderedItems, &This::_SetOrderedProxy) .def("GetAddedOrExplicitItems", &Type::GetAppliedItems, return_value_policy<TfPySequenceToTuple>()) // deprecated .def("GetAppliedItems", &Type::GetAppliedItems, return_value_policy<TfPySequenceToTuple>()) .add_property("isExplicit", &Type::IsExplicit) .add_property("isOrderedOnly", &Type::IsOrderedOnly) .def("ApplyEditsToList", &This::_ApplyEditsToList, return_value_policy<TfPySequenceToList>()) .def("ApplyEditsToList", &This::_ApplyEditsToList2, return_value_policy<TfPySequenceToList>()) .def("CopyItems", &Type::CopyItems) .def("ClearEdits", &Type::ClearEdits) .def("ClearEditsAndMakeExplicit", &Type::ClearEditsAndMakeExplicit) .def("ContainsItemEdit", &Type::ContainsItemEdit, (arg("item"), arg("onlyAddOrExplicit")=false)) .def("RemoveItemEdits", &Type::RemoveItemEdits) .def("ReplaceItemEdits", &Type::ReplaceItemEdits) .def("ModifyItemEdits", &This::_ModifyEdits) // New API (see bug 8710) .def("Add", &Type::Add) .def("Prepend", &Type::Prepend) .def("Append", &Type::Append) .def("Remove", &Type::Remove) .def("Erase", &Type::Erase)
```

<a id="sym-780086"></a>

## SdfPyWrapListEditorProxy::_GetName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pyListEditorProxy.h, строка 172 · function

```
std::string SdfPyWrapListEditorProxy::_GetName()
```

AST · строки 172–182

```
174 Объявляет — std::string name = "ListEditorProxy_" + ArchGetDemangled<TypePolicy>();
176 Записывает в name значение TfStringReplace(name, " ", "_")
177 Записывает в name значение TfStringReplace(name, ",", "_")
178 Записывает в name значение TfStringReplace(name, "::", "_")
179 Записывает в name значение TfStringReplace(name, "<", "_")
180 Записывает в name значение TfStringReplace(name, ">", "_")
181 Возвращает name
```

<a id="sym-780087"></a>

## SdfPyWrapListEditorProxy::_GetStr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pyListEditorProxy.h, строка 184 · function

```
std::string SdfPyWrapListEditorProxy::_GetStr(const Type & x)
```

AST · строки 184–187

```
186 Возвращает x._listEditor ? TfStringify(*x._listEditor) : std::string()
```

<a id="sym-780088"></a>

## SdfPyWrapListEditorProxy::_SetExplicitProxy

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pyListEditorProxy.h, строка 189 · function

```
void SdfPyWrapListEditorProxy::_SetExplicitProxy(Type & x,const value_vector_type & v)
```

AST · строки 189–192

```
191 Записывает в x.GetExplicitItems() значение v
```

<a id="sym-780089"></a>

## SdfPyWrapListEditorProxy::_SetAddedProxy

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pyListEditorProxy.h, строка 194 · function

```
void SdfPyWrapListEditorProxy::_SetAddedProxy(Type & x,const value_vector_type & v)
```

AST · строки 194–197

```
196 Записывает в x.GetAddedItems() значение v
```

<a id="sym-780090"></a>

## SdfPyWrapListEditorProxy::_SetPrependedProxy

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pyListEditorProxy.h, строка 199 · function

```
void SdfPyWrapListEditorProxy::_SetPrependedProxy(Type & x,const value_vector_type & v)
```

AST · строки 199–202

```
201 Записывает в x.GetPrependedItems() значение v
```

<a id="sym-780091"></a>

## SdfPyWrapListEditorProxy::_SetAppendedProxy

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pyListEditorProxy.h, строка 204 · function

```
void SdfPyWrapListEditorProxy::_SetAppendedProxy(Type & x,const value_vector_type & v)
```

AST · строки 204–207

```
206 Записывает в x.GetAppendedItems() значение v
```

<a id="sym-780092"></a>

## SdfPyWrapListEditorProxy::_SetDeletedProxy

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pyListEditorProxy.h, строка 209 · function

```
void SdfPyWrapListEditorProxy::_SetDeletedProxy(Type & x,const value_vector_type & v)
```

AST · строки 209–212

```
211 Записывает в x.GetDeletedItems() значение v
```

<a id="sym-780093"></a>

## SdfPyWrapListEditorProxy::_SetOrderedProxy

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pyListEditorProxy.h, строка 214 · function

```
void SdfPyWrapListEditorProxy::_SetOrderedProxy(Type & x,const value_vector_type & v)
```

AST · строки 214–217

```
216 Записывает в x.GetOrderedItems() значение v
```

<a id="sym-780094"></a>

## SdfPyWrapListEditorProxy::_ApplyEditsToList

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pyListEditorProxy.h, строка 219 · function

```
value_vector_type SdfPyWrapListEditorProxy::_ApplyEditsToList(const Type & x,const value_vector_type & v)
```

AST · строки 219–225

```
222 Объявляет — value_vector_type tmp = v;
223 Вызывает x.ApplyEditsToList(&tmp)
224 Возвращает tmp
```

<a id="sym-780095"></a>

## SdfPyWrapListEditorProxy::_ApplyEditsToList2

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pyListEditorProxy.h, строка 227 · function

```
value_vector_type SdfPyWrapListEditorProxy::_ApplyEditsToList2(const Type & x,const value_vector_type & v,const pxr_boost::python::object & cb)
```

AST · строки 227–235

```
231 Объявляет — value_vector_type tmp = v;
232 Вызывает x.ApplyEditsToList(&tmp, Sdf_PyListEditorUtils::ApplyHelper<Type, value_type>(x, cb))
234 Возвращает tmp
```

<a id="sym-780096"></a>

## SdfPyWrapListEditorProxy::_ModifyEdits

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pyListEditorProxy.h, строка 237 · function

```
void SdfPyWrapListEditorProxy::_ModifyEdits(Type & x,const pxr_boost::python::object & cb)
```

AST · строки 237–240

```
239 Вызывает x.ModifyItemEdits(Sdf_PyListEditorUtils::ModifyHelper<value_type>(cb))
```

<a id="sym-780097"></a>

## SdfPyWrapListOp::SdfPyWrapListOp

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pyListOp.h, строка 34 · function

```
SdfPyWrapListOp::SdfPyWrapListOp(const std::string & name)
```

AST · строки 34–37

```
36 Вызывает TfPyWrapOnce<T>([name]() { SdfPyWrapListOp::_Wrap(name); })
```

<a id="sym-780098"></a>

## SdfPyWrapListOp::SdfPyWrapListOp::__anonb04215df0102

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pyListOp.h, строка 36 · function

```
SdfPyWrapListOp::SdfPyWrapListOp::__anonb04215df0102()
```

Лямбда AST · строки 36–36

```
36 Захват лямбды — [name]
36 Вызывает SdfPyWrapListOp::_Wrap(name)
```

<a id="sym-780099"></a>

## SdfPyWrapListOp::_ApplyOperations1

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pyListOp.h, строка 40 · function

```
ItemVector SdfPyWrapListOp::_ApplyOperations1(const T & listOp,ItemVector input)
```

AST · строки 40–44

```
41 Объявляет — ItemVector result = input;
42 Вызывает listOp.ApplyOperations(&result)
43 Возвращает result
```

<a id="sym-780100"></a>

## SdfPyWrapListOp::_ApplyOperations2

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pyListOp.h, строка 46 · function

```
pxr_boost::python::object SdfPyWrapListOp::_ApplyOperations2(const T & outer,const T & inner)
```

AST · строки 46–52

```
47 Если (std::optional<T> r = outer.ApplyOperations(inner))
48   Возвращает pxr_boost::python::object(*r)
49 Иначе
50   Возвращает pxr_boost::python::object()
```

<a id="sym-780101"></a>

## SdfPyWrapListOp::_Hash

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pyListOp.h, строка 54 · function

```
size_t SdfPyWrapListOp::_Hash(const T & self)
```

AST · строки 54–56

```
55 Возвращает TfHash()(self)
```

<a id="sym-780102"></a>

## SdfPyWrapListOp::_Wrap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pyListOp.h, строка 58 · function

```
void SdfPyWrapListOp::_Wrap(const std::string & name)
```

AST с фрагментами · строки 58–121

```
60 Объявляет — using namespace pxr_boost::python;
62 Операция — using ItemVector = typename T::ItemVector;
64 Вызывает class_<T>(name.c_str()) .def("__str__", &This::_GetStr) .def("__hash__", &This::_Hash) .def("Create", &T::Create, (arg("prependedItems") = ItemVector(), arg("appendedItems") = ItemVector(), arg("deletedItems") = ItemVector())) .staticmethod("Create") .def("CreateExplicit", &T::CreateExplicit, (arg("explicitItems") = ItemVector())) .staticmethod("CreateExplicit") .def(self == self) .def(self != self) .def("HasItem", &T::HasItem) .def("Clear", &T::Clear) .def("ClearAndMakeExplicit", &T::ClearAndMakeExplicit) .def("ApplyOperations", &This::_ApplyOperations1) .def("ApplyOperations", &This::_ApplyOperations2) .add_property("explicitItems", make_function(&T::GetExplicitItems, return_value_policy<return_by_value>()), +[](T& t, const ItemVector& items){t.SetExplicitItems(items);}) .add_property("addedItems", make_function(&T::GetAddedItems, return_value_policy<return_by_value>()), &T::SetAddedItems) .add_property("prependedItems", make_function(&T::GetPrependedItems, return_value_policy<return_by_value>()), +[](T& t, const ItemVector& items){t.SetPrependedItems(items);}) .add_property("appendedItems", make_function(&T::GetAppendedItems, return_value_policy<return_by_value>()), +[](T& t, const ItemVector& items){t.SetAppendedItems(items);}) .add_property("deletedItems", make_function(&T::GetDeletedItems, return_value_policy<return_by_value>()), +[](T& t, const ItemVector& items){t.SetDeletedItems(items);}) .add_property("orderedItems", make_function(&T::GetOrderedItems, return_value_policy<return_by_value>()), &T::SetOrderedItems) .def("GetAddedOrExplicitItems", &T::GetAppliedItems) //deprecated .def("GetAppliedItems", &T::GetAppliedItems) .add_property("isExplicit", &T::IsExplicit)
```

<a id="sym-780103"></a>

## SdfPyWrapListOp::_Wrap::__anonb04215df0202

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pyListOp.h, строка 91 · function

```
SdfPyWrapListOp::_Wrap::__anonb04215df0202(T& t, const ItemVector& items)
```

Лямбда AST · строки 91–91

```
91 Захват лямбды — []
91 Вызывает t.SetExplicitItems(items)
```

<a id="sym-780104"></a>

## SdfPyWrapListOp::_Wrap::__anonb04215df0302

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pyListOp.h, строка 99 · function

```
SdfPyWrapListOp::_Wrap::__anonb04215df0302(T& t, const ItemVector& items)
```

Лямбда AST · строки 99–99

```
99 Захват лямбды — []
99 Вызывает t.SetPrependedItems(items)
```

<a id="sym-780105"></a>

## SdfPyWrapListOp::_Wrap::__anonb04215df0402

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pyListOp.h, строка 103 · function

```
SdfPyWrapListOp::_Wrap::__anonb04215df0402(T& t, const ItemVector& items)
```

Лямбда AST · строки 103–103

```
103 Захват лямбды — []
103 Вызывает t.SetAppendedItems(items)
```

<a id="sym-780106"></a>

## SdfPyWrapListOp::_Wrap::__anonb04215df0502

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pyListOp.h, строка 107 · function

```
SdfPyWrapListOp::_Wrap::__anonb04215df0502(T& t, const ItemVector& items)
```

Лямбда AST · строки 107–107

```
107 Захват лямбды — []
107 Вызывает t.SetDeletedItems(items)
```

<a id="sym-780107"></a>

## SdfPyWrapListOp::_GetStr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pyListOp.h, строка 123 · function

```
std::string SdfPyWrapListOp::_GetStr(const T & listOp)
```

Возвращает результат TfStringify с аргументами listOp. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 123–126

```
125 Возвращает TfStringify(listOp)
```

<a id="sym-780108"></a>

## SdfPyWrapListProxy::SdfPyWrapListProxy

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pyListProxy.h, строка 35 · function

```
SdfPyWrapListProxy::SdfPyWrapListProxy()
```

AST · строки 35–38

```
37 Вызывает TfPyWrapOnce<Type>(&This::_Wrap)
```

<a id="sym-780109"></a>

## SdfPyWrapListProxy::_Wrap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pyListProxy.h, строка 41 · function

```
void SdfPyWrapListProxy::_Wrap()
```

AST с фрагментами · строки 41–81

```
43 Объявляет — using namespace pxr_boost::python;
45 Вызывает class_<Type>(_GetName().c_str(), no_init) .def("__str__", &This::_GetStr) .def("__len__", &Type::size) .def("__getitem__", &This::_GetItemIndex) .def("__getitem__", &This::_GetItemSlice) .def("__setitem__", &This::_SetItemIndex) .def("__setitem__", &This::_SetItemSlice) .def("__delitem__", &This::_DelItemIndex) .def("__delitem__", &This::_DelItemSlice) .def("__delitem__", &Type::Remove) .def("count", &Type::Count) .def("copy", &Type::operator value_vector_type, return_value_policy<TfPySequenceToList>()) .def("index", &This::_FindIndex) .def("clear", &Type::clear) .def("insert", &This::_Insert) .def("append", &Type::push_back) .def("remove", &Type::Remove) .def("replace", &Type::Replace) .def("ApplyList", &Type::ApplyList) .def("ApplyEditsToList", &This::_ApplyEditsToList) .add_property("expired", &This::_IsExpired) .add_static_property("invalidIndex", &This::_GetInvalidIndex) .def(self == self) .def(self != self) .def(self < self) .def(self <= self) .def(self > self) .def(self >= self) .def(self == other<value_vector_type>()) .def(self != other<value_vector_type>()) .def(self < other<value_vector_type>()) .def(self <= other<value_vector_type>()) .def(self > other<value_vector_type>()) .def(self >= other<value_vector_type>())
```

<a id="sym-780110"></a>

## SdfPyWrapListProxy::_GetName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pyListProxy.h, строка 83 · function

```
std::string SdfPyWrapListProxy::_GetName()
```

AST · строки 83–93

```
85 Объявляет — std::string name = "ListProxy_" + ArchGetDemangled<TypePolicy>();
87 Записывает в name значение TfStringReplace(name, " ", "_")
88 Записывает в name значение TfStringReplace(name, ",", "_")
89 Записывает в name значение TfStringReplace(name, "::", "_")
90 Записывает в name значение TfStringReplace(name, "<", "_")
91 Записывает в name значение TfStringReplace(name, ">", "_")
92 Возвращает name
```

<a id="sym-780111"></a>

## SdfPyWrapListProxy::_GetStr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pyListProxy.h, строка 95 · function

```
std::string SdfPyWrapListProxy::_GetStr(const Type & x)
```

AST · строки 95–98

```
97 Возвращает TfPyRepr(static_cast<value_vector_type>(x))
```

<a id="sym-780112"></a>

## SdfPyWrapListProxy::_GetItemIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pyListProxy.h, строка 100 · function

```
value_type SdfPyWrapListProxy::_GetItemIndex(const Type & x,int index)
```

AST · строки 100–103

```
102 Возвращает x[TfPyNormalizeIndex(index, x._GetSize(), true)]
```

<a id="sym-780113"></a>

## SdfPyWrapListProxy::_GetItemSlice

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pyListProxy.h, строка 105 · function

```
pxr_boost::python::list SdfPyWrapListProxy::_GetItemSlice(const Type & x,const pxr_boost::python::slice & index)
```

AST · строки 105–127

```
108 Объявляет — using namespace pxr_boost::python;
110 Объявляет — list result;
112 Если (x._Validate())
113   Защищённый блок — try
114     Объявляет — slice::range<typename Type::const_iterator> range = index.get_indicies(x.begin(), x.end());
116     Цикл — for (; range.start != range.stop; range.start += range.step)
117       Вызывает result.append(*range.start)
119     Вызывает result.append(*range.start)
121     Обработчик исключения — catch (const std::invalid_argument&)
126 Возвращает result
```

<a id="sym-780114"></a>

## SdfPyWrapListProxy::_SetItemIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pyListProxy.h, строка 129 · function

```
void SdfPyWrapListProxy::_SetItemIndex(Type & x,int index,const value_type & value)
```

AST · строки 129–132

```
131 Записывает в x[TfPyNormalizeIndex(index, x._GetSize(), true)] значение value
```

<a id="sym-780115"></a>

## SdfPyWrapListProxy::_SetItemSlice

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pyListProxy.h, строка 134 · function

```
void SdfPyWrapListProxy::_SetItemSlice(Type & x,const pxr_boost::python::slice & index,const value_vector_type & values)
```

AST · строки 134–182

```
137 Объявляет — using namespace pxr_boost::python;
139 Если (! x._Validate())
140   Завершает вызов без значения
144 Объявляет — size_t start, step, count;
145 Защищённый блок — try
146   Объявляет — slice::range<typename Type::iterator> range = index.get_indicies(x.begin(), x.end());
148   Записывает в start значение range.start - x.begin()
149   Записывает в step значение range.step
150   Записывает в count значение 1 + (range.stop - range.start) / range.step
152   Обработчик исключения — catch (const std::invalid_argument&)
154     Объявляет — extract<int> e(index.start());
155     Записывает в start значение e.check() ? TfPyNormalizeIndex(e(), x._GetSize(), true) : 0
156     Записывает в step значение 0
157     Записывает в count значение 0
160 Если (TfPyIsNone(index.step()))
162   Вызывает x._Edit(start, count, values)
164 Иначе
166   Если (count != values.size())
167     Вызывает TfPyThrowValueError( TfStringPrintf("attempt to assign sequence of size %zd " "to extended slice of size %zd", values.size(), count).c_str())
172   Иначе
172     Если (step == 1)
173       Вызывает x._Edit(start, count, values)
175     Иначе
176       Объявляет — SdfChangeBlock block;
177       Цикл — for (size_t i = 0, j = start; i != count; j += step, ++i)
178         Вызывает x._Edit(j, 1, value_vector_type(1, values[i]))
```

<a id="sym-780116"></a>

## SdfPyWrapListProxy::_DelItemIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pyListProxy.h, строка 184 · function

```
void SdfPyWrapListProxy::_DelItemIndex(Type & x,int i)
```

AST · строки 184–188

```
186 Вызывает x._Edit(TfPyNormalizeIndex(i, x._GetSize(), true), 1, value_vector_type())
```

<a id="sym-780117"></a>

## SdfPyWrapListProxy::_DelItemSlice

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pyListProxy.h, строка 190 · function

```
void SdfPyWrapListProxy::_DelItemSlice(Type & x,const pxr_boost::python::slice & index)
```

AST · строки 190–219

```
192 Объявляет — using namespace pxr_boost::python;
194 Если (x._Validate())
195   Защищённый блок — try
197     Объявляет — slice::range<typename Type::iterator> range = index.get_indicies(x.begin(), x.end());
199     Объявляет — size_t start = range.start - x.begin();
200     Объявляет — size_t step = range.step;
201     Объявляет — size_t count = 1 + (range.stop - range.start) / range.step;
204     Если (step == 1)
205       Вызывает x._Edit(start, count, value_vector_type())
207     Иначе
208       Объявляет — SdfChangeBlock block;
209       Объявляет — value_vector_type empty;
210       Цикл — for (size_t j = start; count > 0; j += step - 1, --count)
211         Вызывает x._Edit(j, 1, empty)
215     Обработчик исключения — catch (const std::invalid_argument&)
```

<a id="sym-780118"></a>

## SdfPyWrapListProxy::_GetInvalidIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pyListProxy.h, строка 221 · function

```
int SdfPyWrapListProxy::_GetInvalidIndex()
```

AST · строки 221–227

```
226 Возвращает -1
```

<a id="sym-780119"></a>

## SdfPyWrapListProxy::_FindIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pyListProxy.h, строка 229 · function

```
int SdfPyWrapListProxy::_FindIndex(const Type & x,const value_type & value)
```

AST · строки 229–240

```
231 Если (x._Validate())
232   Объявляет — const size_t index = x.Find(value);
233   Возвращает index == Type::invalidIndex ? _GetInvalidIndex() : static_cast<int>(index)
237 Иначе
238   Возвращает _GetInvalidIndex()
```

<a id="sym-780120"></a>

## SdfPyWrapListProxy::_Insert

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pyListProxy.h, строка 242 · function

```
void SdfPyWrapListProxy::_Insert(Type & x,int index,const value_type & value)
```

AST · строки 242–251

```
244 Если (index < 0)
245   Обновляет index операцией += с x._GetSize()
247 Если (index < 0 || index > static_cast<int>(x._GetSize()))
248   Вызывает TfPyThrowIndexError("list index out of range")
250 Вызывает x._Edit(index, 0, value_vector_type(1, value))
```

<a id="sym-780121"></a>

## SdfPyWrapListProxy::_IsExpired

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pyListProxy.h, строка 253 · function

```
bool SdfPyWrapListProxy::_IsExpired(const Type & x)
```

Возвращает результат x.IsExpired без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 253–256

```
255 Возвращает x.IsExpired()
```

<a id="sym-780122"></a>

## SdfPyWrapListProxy::_ApplyEditsToList

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pyListProxy.h, строка 258 · function

```
value_vector_type SdfPyWrapListProxy::_ApplyEditsToList(Type & x,const value_vector_type & values)
```

AST · строки 258–264

```
261 Объявляет — value_vector_type newValues = values;
262 Вызывает x.ApplyEditsToList(&newValues)
263 Возвращает newValues
```

<a id="sym-780123"></a>

## SdfPyWrapMapEditProxy::SdfPyWrapMapEditProxy

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pyMapEditProxy.h, строка 33 · function

```
SdfPyWrapMapEditProxy::SdfPyWrapMapEditProxy()
```

AST · строки 33–36

```
35 Вызывает TfPyWrapOnce<Type>(&This::_Wrap)
```

<a id="sym-780124"></a>

## SdfPyWrapMapEditProxy::_ExtractItem::Get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pyMapEditProxy.h, строка 42 · function

```
pxr_boost::python::object SdfPyWrapMapEditProxy::_ExtractItem::Get(const const_iterator & i)
```

Возвращает результат pxr_boost::python::make_tuple с аргументами i->first, i->second. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–45

```
44 Возвращает pxr_boost::python::make_tuple(i->first, i->second)
```

<a id="sym-780125"></a>

## SdfPyWrapMapEditProxy::_ExtractKey::Get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pyMapEditProxy.h, строка 49 · function

```
pxr_boost::python::object SdfPyWrapMapEditProxy::_ExtractKey::Get(const const_iterator & i)
```

Возвращает результат pxr_boost::python::object с аргументами i->first. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–52

```
51 Возвращает pxr_boost::python::object(i->first)
```

<a id="sym-780126"></a>

## SdfPyWrapMapEditProxy::_ExtractValue::Get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pyMapEditProxy.h, строка 56 · function

```
pxr_boost::python::object SdfPyWrapMapEditProxy::_ExtractValue::Get(const const_iterator & i)
```

Возвращает результат pxr_boost::python::object с аргументами i->second. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–59

```
58 Возвращает pxr_boost::python::object(i->second)
```

<a id="sym-780127"></a>

## SdfPyWrapMapEditProxy::_Iterator::_Iterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pyMapEditProxy.h, строка 65 · function

```
SdfPyWrapMapEditProxy::_Iterator::_Iterator(const pxr_boost::python::object & object)
```

AST · строки 65–72

```
65 Инициализирует — : _object(object), _owner(pxr_boost::python::extract<const Type&>(object)), _cur(_owner.begin()), _end(_owner.end())
70 Пустое тело функции.
```

<a id="sym-780128"></a>

## SdfPyWrapMapEditProxy::_Iterator::GetCopy

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pyMapEditProxy.h, строка 74 · function

```
_Iterator<E> SdfPyWrapMapEditProxy::_Iterator::GetCopy() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

AST · строки 74–77

```
76 Возвращает *this
```

<a id="sym-780129"></a>

## SdfPyWrapMapEditProxy::_Iterator::GetNext

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pyMapEditProxy.h, строка 79 · function

```
pxr_boost::python::object SdfPyWrapMapEditProxy::_Iterator::GetNext()
```

AST · строки 79–87

```
81 Если (_cur == _end)
82   Вызывает TfPyThrowStopIteration("End of MapEditProxy iteration")
84 Объявляет — pxr_boost::python::object result = E::Get(_cur);
85 Операция — ++_cur
86 Возвращает result
```

<a id="sym-780130"></a>

## SdfPyWrapMapEditProxy::_Wrap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pyMapEditProxy.h, строка 96 · function

```
void SdfPyWrapMapEditProxy::_Wrap()
```

AST · строки 96–147

```
98 Объявляет — using namespace pxr_boost::python;
100 Объявляет — std::string name = _GetName();
102 Объявляет — scope thisScope = class_<Type>(name.c_str()) .def("__repr__", &This::_GetRepr) .def("__str__", &This::_GetStr) .def("__len__", &Type::size) .def("__getitem__", &This::_GetItem) .def("__setitem__", &This::_SetItem) .def("__delitem__", &This::_DelItem) .def("__contains__", &This::_HasKey) .def("__iter__", &This::_GetKeyIterator) .def("values", &This::_GetValueIterator) .def("keys", &This::_GetKeyIterator) .def("items", &This::_GetItemIterator) .def("clear", &Type::clear) .def("get", &This::_PyGet) .def("get", &This::_PyGetDefault) .def("pop", &This::_Pop) .def("popitem", &This::_PopItem) .def("setdefault", &This::_SetDefault) .def("update", &This::_UpdateDict) .def("update", &This::_UpdateList) .def("copy", &This::_Copy) .add_property("expired", &Type::IsExpired) .def("__bool__", &This::_IsValid) .def(self == self) .def(self != self) ;
130 Вызывает class_<_Iterator<_ExtractItem> > ((name + "_Iterator").c_str(), no_init) .def("__iter__", &This::template _Iterator<_ExtractItem>::GetCopy) .def("__next__", &This::template _Iterator<_ExtractItem>::GetNext)
136 Вызывает class_<_Iterator<_ExtractKey> > ((name + "_KeyIterator").c_str(), no_init) .def("__iter__", &This::template _Iterator<_ExtractKey>::GetCopy) .def("__next__", &This::template _Iterator<_ExtractKey>::GetNext)
142 Вызывает class_<_Iterator<_ExtractValue> > ((name + "_ValueIterator").c_str(), no_init) .def("__iter__", &This::template _Iterator<_ExtractValue>::GetCopy) .def("__next__", &This::template _Iterator<_ExtractValue>::GetNext)
```

<a id="sym-780131"></a>

## SdfPyWrapMapEditProxy::_GetName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pyMapEditProxy.h, строка 149 · function

```
std::string SdfPyWrapMapEditProxy::_GetName()
```

AST · строки 149–159

```
151 Объявляет — std::string name = "MapEditProxy_" + ArchGetDemangled<typename Type::Type>();
153 Записывает в name значение TfStringReplace(name, " ", "_")
154 Записывает в name значение TfStringReplace(name, ",", "_")
155 Записывает в name значение TfStringReplace(name, "::", "_")
156 Записывает в name значение TfStringReplace(name, "<", "_")
157 Записывает в name значение TfStringReplace(name, ">", "_")
158 Возвращает name
```

<a id="sym-780132"></a>

## SdfPyWrapMapEditProxy::_GetRepr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pyMapEditProxy.h, строка 161 · function

```
std::string SdfPyWrapMapEditProxy::_GetRepr(const Type & x)
```

AST · строки 161–171

```
163 Объявляет — std::string arg;
164 Если (x)
165   Записывает в arg значение TfStringPrintf("<%s>", x._Location().c_str())
167 Иначе
168   Записывает в arg значение "<invalid>"
170 Возвращает TF_PY_REPR_PREFIX + _GetName() + "(" + arg + ")"
```

<a id="sym-780133"></a>

## SdfPyWrapMapEditProxy::_GetStr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pyMapEditProxy.h, строка 173 · function

```
std::string SdfPyWrapMapEditProxy::_GetStr(const Type & x)
```

AST · строки 173–185

```
175 Объявляет — std::string result("{");
176 Если (x && ! x.empty())
177   Объявляет — const_iterator i = x.begin(), n = x.end();
178   Обновляет result операцией += с TfPyRepr(i->first) + ": " + TfPyRepr(i->second)
179   Цикл с условием — while (++i != n)
180     Обновляет result операцией += с ", " + TfPyRepr(i->first) + ": " + TfPyRepr(i->second)
183 Обновляет result операцией += с "}"
184 Возвращает result
```

<a id="sym-780134"></a>

## SdfPyWrapMapEditProxy::_GetItem

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pyMapEditProxy.h, строка 187 · function

```
mapped_type SdfPyWrapMapEditProxy::_GetItem(const Type & x,const key_type & key)
```

AST · строки 187–197

```
189 Объявляет — const_iterator i = x.find(key);
190 Если (i == x.end())
191   Вызывает TfPyThrowKeyError(TfPyRepr(key))
192   Возвращает mapped_type()
194 Иначе
195   Возвращает i->second
```

<a id="sym-780135"></a>

## SdfPyWrapMapEditProxy::_SetItem

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pyMapEditProxy.h, строка 199 · function

```
void SdfPyWrapMapEditProxy::_SetItem(Type & x,const key_type & key,const mapped_type & value)
```

AST с фрагментами · строки 199–206

```
201 Объявляет — std::pair<typename Type::iterator, bool> i = x.insert(value_type(key, value));
203 Если (! i.second && i.first != typename Type::iterator())
204   Записывает в i.first->second значение value
```

<a id="sym-780136"></a>

## SdfPyWrapMapEditProxy::_DelItem

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pyMapEditProxy.h, строка 208 · function

```
void SdfPyWrapMapEditProxy::_DelItem(Type & x,const key_type & key)
```

Передаёт управление x.erase с аргументами key. Сам вызов записан как отдельная инструкция.

AST · строки 208–211

```
210 Вызывает x.erase(key)
```

<a id="sym-780137"></a>

## SdfPyWrapMapEditProxy::_HasKey

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pyMapEditProxy.h, строка 213 · function

```
bool SdfPyWrapMapEditProxy::_HasKey(const Type & x,const key_type & key)
```

AST · строки 213–216

```
215 Возвращает x.count(key) != 0
```

<a id="sym-780138"></a>

## SdfPyWrapMapEditProxy::_GetItemIterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pyMapEditProxy.h, строка 219 · function

```
_Iterator<_ExtractItem> SdfPyWrapMapEditProxy::_GetItemIterator(const pxr_boost::python::object & x)
```

AST · строки 219–222

```
221 Возвращает _Iterator<_ExtractItem>(x)
```

<a id="sym-780139"></a>

## SdfPyWrapMapEditProxy::_GetKeyIterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pyMapEditProxy.h, строка 225 · function

```
_Iterator<_ExtractKey> SdfPyWrapMapEditProxy::_GetKeyIterator(const pxr_boost::python::object & x)
```

AST · строки 225–228

```
227 Возвращает _Iterator<_ExtractKey>(x)
```

<a id="sym-780140"></a>

## SdfPyWrapMapEditProxy::_GetValueIterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pyMapEditProxy.h, строка 231 · function

```
_Iterator<_ExtractValue> SdfPyWrapMapEditProxy::_GetValueIterator(const pxr_boost::python::object & x)
```

AST · строки 231–234

```
233 Возвращает _Iterator<_ExtractValue>(x)
```

<a id="sym-780141"></a>

## SdfPyWrapMapEditProxy::_PyGet

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pyMapEditProxy.h, строка 236 · function

```
pxr_boost::python::object SdfPyWrapMapEditProxy::_PyGet(const Type & x,const key_type & key)
```

AST · строки 236–241

```
238 Объявляет — const_iterator i = x.find(key);
239 Возвращает i == x.end() ? pxr_boost::python::object() : pxr_boost::python::object(i->second)
```

<a id="sym-780142"></a>

## SdfPyWrapMapEditProxy::_PyGetDefault

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pyMapEditProxy.h, строка 243 · function

```
mapped_type SdfPyWrapMapEditProxy::_PyGetDefault(const Type & x,const key_type & key,const mapped_type & def)
```

AST · строки 243–248

```
246 Объявляет — const_iterator i = x.find(key);
247 Возвращает i == x.end() ? def : i->second
```

<a id="sym-780143"></a>

## SdfPyWrapMapEditProxy::_Get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pyMapEditProxy.h, строка 251 · function

```
pxr_boost::python::list SdfPyWrapMapEditProxy::_Get(const Type & x)
```

AST · строки 251–258

```
253 Объявляет — pxr_boost::python::list result;
254 Цикл — for (const_iterator i = x.begin(), n = x.end(); i != n; ++i)
255   Вызывает result.append(E::Get(i))
257 Возвращает result
```

<a id="sym-780144"></a>

## SdfPyWrapMapEditProxy::_Pop

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pyMapEditProxy.h, строка 260 · function

```
mapped_type SdfPyWrapMapEditProxy::_Pop(Type & x,const key_type & key)
```

AST · строки 260–272

```
262 Объявляет — iterator i = x.find(key);
263 Если (i == x.end())
264   Вызывает TfPyThrowKeyError(TfPyRepr(key))
265   Возвращает mapped_type()
267 Иначе
268   Объявляет — mapped_type result = i->second;
269   Вызывает x.erase(i)
270   Возвращает result
```

<a id="sym-780145"></a>

## SdfPyWrapMapEditProxy::_PopItem

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pyMapEditProxy.h, строка 274 · function

```
pxr_boost::python::tuple SdfPyWrapMapEditProxy::_PopItem(Type & x)
```

AST · строки 274–286

```
276 Если (x.empty())
277   Вызывает TfPyThrowKeyError("MapEditProxy is empty")
278   Возвращает pxr_boost::python::tuple()
280 Иначе
281   Объявляет — iterator i = x.begin();
282   Объявляет — value_type result = *i;
283   Вызывает x.erase(i)
284   Возвращает pxr_boost::python::make_tuple(result.first, result.second)
```

<a id="sym-780146"></a>

## SdfPyWrapMapEditProxy::_SetDefault

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pyMapEditProxy.h, строка 288 · function

```
mapped_type SdfPyWrapMapEditProxy::_SetDefault(Type & x,const key_type & key,const mapped_type & def)
```

AST · строки 288–298

```
291 Объявляет — const_iterator i = x.find(key);
292 Если (i != x.end())
293   Возвращает i->second
295 Иначе
296   Возвращает x[key] = def
```

<a id="sym-780147"></a>

## SdfPyWrapMapEditProxy::_Update

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pyMapEditProxy.h, строка 300 · function

```
void SdfPyWrapMapEditProxy::_Update(Type & x,const std::vector<pair_type> & values)
```

AST · строки 300–306

```
302 Объявляет — SdfChangeBlock block;
303 Вложенное определение — TF_FOR_ALL(i, values) {
```

<a id="sym-780148"></a>

## SdfPyWrapMapEditProxy::_UpdateDict

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pyMapEditProxy.h, строка 308 · function

```
void SdfPyWrapMapEditProxy::_UpdateDict(Type & x,const pxr_boost::python::dict & d)
```

AST · строки 308–311

```
310 Вызывает _UpdateList(x, d.items())
```

<a id="sym-780149"></a>

## SdfPyWrapMapEditProxy::_UpdateList

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pyMapEditProxy.h, строка 313 · function

```
void SdfPyWrapMapEditProxy::_UpdateList(Type & x,const pxr_boost::python::list & pairs)
```

AST · строки 313–324

```
315 Объявляет — using namespace pxr_boost::python;
317 Объявляет — std::vector<pair_type> values;
318 Цикл — for (int i = 0, n = len(pairs); i != n; ++i)
319   Вызывает values.push_back(pair_type( extract<key_type>(pairs[i][0])(), extract<mapped_type>(pairs[i][1])()))
323 Вызывает _Update(x, values)
```

<a id="sym-780150"></a>

## SdfPyWrapMapEditProxy::_Copy

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pyMapEditProxy.h, строка 326 · function

```
void SdfPyWrapMapEditProxy::_Copy(Type & x,const typename Type::Type & other)
```

Выполняет присваивание x из other. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 326–329

```
328 Записывает в x значение other
```

<a id="sym-780151"></a>

## SdfPyWrapMapEditProxy::_IsValid

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pyMapEditProxy.h, строка 331 · function

```
bool SdfPyWrapMapEditProxy::_IsValid(const Type & x)
```

AST · строки 331–334

```
333 Возвращает static_cast<bool>(x)
```

<a id="sym-780152"></a>

## Sdf_PySpecDetail::_DummyInit

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pySpec.h, строка 91 · prototype

```
SDF_API bp::object Sdf_PySpecDetail::_DummyInit(bp::tuple const &,bp::dict const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-780153"></a>

## Sdf_PySpecDetail::NewVisitor::NewVisitor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pySpec.h, строка 96 · function

```
Sdf_PySpecDetail::NewVisitor::NewVisitor(const std::string & doc=std::string ())
```

AST · строки 96–96

```
96 Инициализирует — : _doc(doc)
96 Пустое тело функции.
```

<a id="sym-780154"></a>

## Sdf_PySpecDetail::NewVisitor::visit

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pySpec.h, строка 99 · function

```
void Sdf_PySpecDetail::NewVisitor::visit(CLS & c) const
```

AST · строки 99–119

```
113 Если (PyObject_HasAttrString(c.ptr(), "__new__"))
114   Записывает в c.attr("__new__") значение c.attr("__new__")
115 Вызывает c.def("__new__", CTOR::template __new__<CLS>, _doc.c_str())
116 Вызывает c.staticmethod("__new__")
118 Вызывает c.def("__init__", bp::raw_function(_DummyInit))
```

<a id="sym-780155"></a>

## Sdf_PySpecDetail::NewVisitor::visit

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pySpec.h, строка 122 · function

```
void Sdf_PySpecDetail::NewVisitor::visit(CLS & c,char const * name,Options & options) const
```

AST · строки 122–147

```
136 Если (PyObject_HasAttrString(c.ptr(), "__new__"))
137   Записывает в c.attr("__new__") значение c.attr("__new__")
138 Вызывает c.def("__new__", CTOR::template __new__<CLS>, // Note: we ignore options.doc() in favor of _doc _doc.c_str(), options.keywords(), options.policies() )
144 Вызывает c.staticmethod("__new__")
146 Вызывает c.def("__init__", bp::raw_function(_DummyInit))
```

<a id="sym-780156"></a>

## Sdf_PySpecDetail::CtorBase::SetFunc

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pySpec.h, строка 161 · function

```
void Sdf_PySpecDetail::CtorBase::SetFunc(Sig * func)
```

AST · строки 161–173

```
163 Если (! _func)
164   Записывает в _func значение func
166 Иначе
168   Вызывает TF_CODING_ERROR("Ctor with signature '%s' is already registered.  " "Duplicate will be ignored.", ArchGetDemangled(typeid(Sig)).c_str())
```

<a id="sym-780157"></a>

## SdfMakePySpecConstructor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pySpec.h, строка 184 · function

```
Sdf_PySpecDetail::NewVisitor<typename Sdf_PySpecDetail::NewCtor<T>> SdfMakePySpecConstructor(T * func,const std::string & doc=std::string ())
```

AST · строки 184–189

```
187 Объявляет — Sdf_PySpecDetail::NewCtor<T> Ctor(func);
188 Возвращает Sdf_PySpecDetail::NewVisitor<Sdf_PySpecDetail::NewCtor<T> >(doc)
```

<a id="sym-780158"></a>

## Sdf_PySpecDetail::_SpecRepr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pySpec.h, строка 194 · prototype

```
SDF_API std::string Sdf_PySpecDetail::_SpecRepr(const bp::object &,const SdfSpec *)
```

Комментарий исходника

```
Create the repr for a spec using Sdf.Find().
```

<a id="sym-780159"></a>

## Sdf_PySpecDetail::_RegisterHolderCreator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pySpec.h, строка 199 · prototype

```
SDF_API void Sdf_PySpecDetail::_RegisterHolderCreator(const std::type_info &,_HolderCreator)
```

Реализация для этой записи пока не установлена.

<a id="sym-780160"></a>

## Sdf_PySpecDetail::_CreateHolder

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pySpec.h, строка 200 · prototype

```
SDF_API PyObject * Sdf_PySpecDetail::_CreateHolder(const std::type_info &,const SdfSpec &)
```

Реализация для этой записи пока не установлена.

<a id="sym-780161"></a>

## Sdf_PySpecDetail::_ConstHandleToPython::_ConstHandleToPython

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pySpec.h, строка 207 · function

```
Sdf_PySpecDetail::_ConstHandleToPython::_ConstHandleToPython()
```

AST · строки 207–209

```
208 Вызывает bp::to_python_converter<ConstHandle, _ConstHandleToPython<SpecType> >()
```

<a id="sym-780162"></a>

## Sdf_PySpecDetail::_ConstHandleToPython::convert

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pySpec.h, строка 210 · function

```
PyObject * Sdf_PySpecDetail::_ConstHandleToPython::convert(ConstHandle const & p)
```

AST · строки 210–212

```
211 Возвращает bp::incref(bp::object(TfConst_cast<Handle>(p)).ptr())
```

<a id="sym-780163"></a>

## Sdf_PySpecDetail::_HandleToPython::Register

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pySpec.h, строка 224 · function

```
void Sdf_PySpecDetail::_HandleToPython::Register()
```

AST · строки 224–228

```
226 Записывает в _originalConverter значение _RegisterConverter<Handle>(&This::_Convert)
227 Вызывает _RegisterHolderCreator(typeid(SpecType), &This::_Creator)
```

<a id="sym-780164"></a>

## Sdf_PySpecDetail::_HandleToPython::convert

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pySpec.h, строка 230 · function

```
PyObject * Sdf_PySpecDetail::_HandleToPython::convert(const Handle & x)
```

AST · строки 230–233

```
232 Возвращает _CreateHolder(typeid(SpecType), x.GetSpec())
```

<a id="sym-780165"></a>

## Sdf_PySpecDetail::_HandleToPython::_Creator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pySpec.h, строка 236 · function

```
PyObject * Sdf_PySpecDetail::_HandleToPython::_Creator(const SdfSpec & spec)
```

AST · строки 236–240

```
238 Объявляет — Handle x(Sdf_CastAccess::CastSpec<SpecType,SdfSpec>(spec));
239 Возвращает bp::objects::make_ptr_instance<SpecType, Holder>::execute(x)
```

<a id="sym-780166"></a>

## Sdf_PySpecDetail::_HandleToPython::_RegisterConverter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pySpec.h, строка 245 · function

```
bp::converter::to_python_function_t Sdf_PySpecDetail::_HandleToPython::_RegisterConverter(bp::converter::to_python_function_t f)
```

AST · строки 245–265

```
250 Объявляет — bp::converter::registration* r = const_cast<bp::converter::registration*>( bp::converter::registry::query(bp::type_id<T>()));
253 Если (r)
254   Объявляет — bp::converter::to_python_function_t old = r->m_to_python;
255   Записывает в r->m_to_python значение f
256   Возвращает old
258 Иначе
260   Вызывает TF_CODING_ERROR("No python registration for '%s'!", ArchGetDemangled(typeid(Handle)).c_str())
262   Возвращает 0
```

<a id="sym-780167"></a>

## Sdf_PySpecDetail::_HandleToPython::_Convert

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pySpec.h, строка 267 · function

```
PyObject * Sdf_PySpecDetail::_HandleToPython::_Convert(const void * p)
```

AST · строки 267–271

```
269 Объявляет — const Handle& x = *static_cast<const Handle*>(p);
270 Возвращает _CreateHolder(typeid(SpecType), x.GetSpec())
```

<a id="sym-780168"></a>

## Sdf_PySpecDetail::_HandleFromPython::_HandleFromPython

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pySpec.h, строка 285 · function

```
Sdf_PySpecDetail::_HandleFromPython::_HandleFromPython()
```

AST · строки 285–289

```
287 Вызывает bp::converter::registry::insert(&convertible, &construct, bp::type_id<Handle>())
```

<a id="sym-780169"></a>

## Sdf_PySpecDetail::_HandleFromPython::convertible

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pySpec.h, строка 292 · function

```
void * Sdf_PySpecDetail::_HandleFromPython::convertible(PyObject * p)
```

AST · строки 292–300

```
294 Если (p == Py_None)
295   Возвращает p
296 Объявляет — void *result = bp::converter::get_lvalue_from_python(p, bp::converter::registered<SpecType>::converters);
299 Возвращает result
```

<a id="sym-780170"></a>

## Sdf_PySpecDetail::_HandleFromPython::construct

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pySpec.h, строка 302 · function

```
void Sdf_PySpecDetail::_HandleFromPython::construct(PyObject * source,bp::converter::rvalue_from_python_stage1_data * data)
```

AST · строки 302–315

```
305 Объявляет — void* const storage = ((bp::converter::rvalue_from_python_storage<Handle>*) data)->storage.bytes;
309 Если (data->convertible == source)
310   Операция — new (storage) Handle()
311 Иначе
312   Операция — new (storage) Handle(*static_cast<SpecType*>(data->convertible))
314 Записывает в data->convertible значение storage
```

<a id="sym-780171"></a>

## Sdf_PySpecDetail::SpecVisitor::_Helper::Repr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pySpec.h, строка 330 · function

```
std::string Sdf_PySpecDetail::SpecVisitor::_Helper::Repr(const bp::object & self)
```

AST · строки 330–334

```
332 Объявляет — const HeldType& held = bp::extract<const HeldType&>(self);
333 Возвращает _SpecRepr(self, get_pointer(held))
```

<a id="sym-780172"></a>

## Sdf_PySpecDetail::SpecVisitor::_Helper::IsExpired

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pySpec.h, строка 336 · function

```
bool Sdf_PySpecDetail::SpecVisitor::_Helper::IsExpired(const HeldType & self)
```

Возвращает результат применения оператора ! к self.

AST · строки 336–339

```
338 Возвращает !self
```

<a id="sym-780173"></a>

## Sdf_PySpecDetail::SpecVisitor::_Helper::IsValid

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pySpec.h, строка 341 · function

```
bool Sdf_PySpecDetail::SpecVisitor::_Helper::IsValid(const HeldType & self)
```

AST · строки 341–344

```
343 Возвращает self
```

<a id="sym-780174"></a>

## Sdf_PySpecDetail::SpecVisitor::_Helper::__hash__

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pySpec.h, строка 346 · function

```
size_t Sdf_PySpecDetail::SpecVisitor::_Helper::__hash__(const HeldType & self)
```

Возвращает результат hash_value с аргументами self. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 346–349

```
348 Возвращает hash_value(self)
```

<a id="sym-780175"></a>

## Sdf_PySpecDetail::SpecVisitor::_Helper::__eq__

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pySpec.h, строка 351 · function

```
bool Sdf_PySpecDetail::SpecVisitor::_Helper::__eq__(const HeldType & a,const HeldType & b)
```

Результат определяет оператор == для левого операнда a и правого операнда b.

AST · строки 351–354

```
353 Возвращает a == b
```

<a id="sym-780176"></a>

## Sdf_PySpecDetail::SpecVisitor::_Helper::__ne__

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pySpec.h, строка 356 · function

```
bool Sdf_PySpecDetail::SpecVisitor::_Helper::__ne__(const HeldType & a,const HeldType & b)
```

Результат определяет оператор != для левого операнда a и правого операнда b.

AST · строки 356–359

```
358 Возвращает a != b
```

<a id="sym-780177"></a>

## Sdf_PySpecDetail::SpecVisitor::_Helper::__lt__

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pySpec.h, строка 361 · function

```
bool Sdf_PySpecDetail::SpecVisitor::_Helper::__lt__(const HeldType & a,const HeldType & b)
```

Результат определяет оператор < для левого операнда a и правого операнда b.

AST · строки 361–364

```
363 Возвращает a < b
```

<a id="sym-780178"></a>

## Sdf_PySpecDetail::SpecVisitor::_Helper::__le__

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pySpec.h, строка 366 · function

```
bool Sdf_PySpecDetail::SpecVisitor::_Helper::__le__(const HeldType & a,const HeldType & b)
```

Результат определяет оператор <= для левого операнда a и правого операнда b.

AST · строки 366–369

```
368 Возвращает a <= b
```

<a id="sym-780179"></a>

## Sdf_PySpecDetail::SpecVisitor::_Helper::__gt__

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pySpec.h, строка 371 · function

```
bool Sdf_PySpecDetail::SpecVisitor::_Helper::__gt__(const HeldType & a,const HeldType & b)
```

Результат определяет оператор > для левого операнда a и правого операнда b.

AST · строки 371–374

```
373 Возвращает a > b
```

<a id="sym-780180"></a>

## Sdf_PySpecDetail::SpecVisitor::_Helper::__ge__

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pySpec.h, строка 376 · function

```
bool Sdf_PySpecDetail::SpecVisitor::_Helper::__ge__(const HeldType & a,const HeldType & b)
```

Результат определяет оператор >= для левого операнда a и правого операнда b.

AST · строки 376–379

```
378 Возвращает a >= b
```

<a id="sym-780181"></a>

## Sdf_PySpecDetail::SpecVisitor::SpecVisitor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pySpec.h, строка 383 · function

```
Sdf_PySpecDetail::SpecVisitor::SpecVisitor(bool addRepr=true)
```

AST · строки 383–383

```
383 Инициализирует — : _addRepr(addRepr)
383 Пустое тело функции.
```

<a id="sym-780182"></a>

## Sdf_PySpecDetail::SpecVisitor::visit

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pySpec.h, строка 386 · function

```
void Sdf_PySpecDetail::SpecVisitor::visit(CLS & c) const
```

AST · строки 386–419

```
388 Операция — typedef typename CLS::wrapped_type SpecType;
389 Операция — typedef typename CLS::metadata::held_type HeldType;
390 Операция — typedef typename CLS::metadata::held_type_arg HeldArgType;
391 Операция — typedef typename CLS::metadata::holder HolderType;
393 Операция — static_assert(std::is_same<HeldType, SdfHandle<SpecType> >::value, "HeldType must be SdfHandle<SpecType>.");
397 Вызывает c.add_property("expired", &_Helper<CLS>::IsExpired)
398 Вызывает c.def("__bool__", &_Helper<CLS>::IsValid)
399 Вызывает c.def("__hash__", &_Helper<CLS>::__hash__)
400 Вызывает c.def("__eq__", &_Helper<CLS>::__eq__)
401 Вызывает c.def("__ne__", &_Helper<CLS>::__ne__)
402 Вызывает c.def("__lt__", &_Helper<CLS>::__lt__)
403 Вызывает c.def("__le__", &_Helper<CLS>::__le__)
404 Вызывает c.def("__gt__", &_Helper<CLS>::__gt__)
405 Вызывает c.def("__ge__", &_Helper<CLS>::__ge__)
408 Вызывает _ConstHandleToPython<SpecType>()
411 Вызывает _HandleFromPython<SpecType>()
412 Вызывает _HandleFromPython<const SpecType>()
413 Вызывает _HandleToPython<SpecType, HeldArgType, HolderType>::Register()
416 Если (_addRepr)
417   Вызывает c.def("__repr__", &_Helper<CLS>::Repr)
```

<a id="sym-780183"></a>

## SdfPySpec

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pySpec.h, строка 429 · function

```
Sdf_PySpecDetail::SpecVisitor<false> SdfPySpec()
```

AST · строки 429–432

```
431 Возвращает Sdf_PySpecDetail::SpecVisitor<false>()
```

<a id="sym-780184"></a>

## SdfPyAbstractSpec

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pySpec.h, строка 436 · function

```
Sdf_PySpecDetail::SpecVisitor<true> SdfPyAbstractSpec()
```

AST · строки 436–439

```
438 Возвращает Sdf_PySpecDetail::SpecVisitor<true>()
```

<a id="sym-780185"></a>

## SdfPySpecNoRepr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pySpec.h, строка 443 · function

```
Sdf_PySpecDetail::SpecVisitor<false> SdfPySpecNoRepr()
```

AST · строки 443–446

```
445 Возвращает Sdf_PySpecDetail::SpecVisitor<false>(false)
```

<a id="sym-780186"></a>

## SdfPyAbstractSpecNoRepr

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pySpec.h, строка 450 · function

```
Sdf_PySpecDetail::SpecVisitor<true> SdfPyAbstractSpecNoRepr()
```

AST · строки 450–453

```
452 Возвращает Sdf_PySpecDetail::SpecVisitor<true>(false)
```

<a id="sym-780187"></a>

## Sdf_PySpecDetail::NewCtor::NewCtor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pySpec.h, строка 465 · function

```
Sdf_PySpecDetail::NewCtor::NewCtor(Sig * func)
```

Передаёт управление Base::SetFunc с аргументами func. Сам вызов записан как отдельная инструкция.

AST · строки 465–465

```
465 Вызывает Base::SetFunc(func)
```

<a id="sym-780188"></a>

## Sdf_PySpecDetail::NewCtor::__new__

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pySpec.h, строка 468 · function

```
bp::object Sdf_PySpecDetail::NewCtor::__new__(bp::object & cls,Args...args)
```

AST · строки 468–484

```
469 Операция — typedef typename CLS::metadata::held_type HeldType;
470 Объявляет — TfErrorMark m;
471 Объявляет — HeldType specHandle(Base::_func(args...));
472 Если (TfPyConvertTfErrorsToPythonException(m))
473   Вызывает bp::throw_error_already_set()
474 Объявляет — bp::object result = TfPyObject(specHandle);
475 Если (TfPyIsNone(result))
476   Вызывает TfPyThrowRuntimeError("could not construct " + ArchGetDemangled(typeid(HeldType)))
479 Вызывает bp::detail::initialize_wrapper(result.ptr(), get_pointer(specHandle))
481 Вызывает bp::setattr(result, "__class__", cls)
483 Возвращает result
```

<a id="sym-780189"></a>

## SdfFileFormatArgumentsFromPython

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/pyUtils.h, строка 26 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE SDF_API bool SdfFileFormatArgumentsFromPython(const pxr_boost::python::dict & dict,SdfLayer::FileFormatArguments * args,std::string * errMsg=NULL)
```

Реализация для этой записи пока не установлена.

<a id="sym-780190"></a>

## SdfReference::SdfReference

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/reference.h, строка 66 · prototype

```
SDF_API SdfReference::SdfReference(const std::string & assetPath=std::string (),const SdfPath & primPath=SdfPath (),const SdfLayerOffset & layerOffset=SdfLayerOffset (),const VtDictionary & customData=VtDictionary ())
```

Комментарий исходника

```
Creates a reference with all its meta data.  The default reference is an
internal reference to the default prim.  See SdfAssetPath for what
characters are valid in \p assetPath.  If \p assetPath contains invalid
characters, issue an error and set this reference's asset path to the
empty asset path.
```

<a id="sym-780191"></a>

## SdfReference::GetAssetPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/reference.h, строка 75 · function

```
const std::string & SdfReference::GetAssetPath() const
```

Границы Ctags · строки 75–77

```
76 Возвращает _assetPath
```

<a id="sym-780192"></a>

## SdfReference::SetAssetPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/reference.h, строка 84 · function

```
void SdfReference::SetAssetPath(const std::string & assetPath)
```

AST · строки 84–88

```
87 Записывает в _assetPath значение SdfAssetPath(assetPath).GetAssetPath()
```

<a id="sym-780193"></a>

## SdfReference::GetPrimPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/reference.h, строка 94 · function

```
const SdfPath & SdfReference::GetPrimPath() const
```

Границы Ctags · строки 94–96

```
95 Возвращает _primPath
```

<a id="sym-780194"></a>

## SdfReference::SetPrimPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/reference.h, строка 102 · function

```
void SdfReference::SetPrimPath(const SdfPath & primPath)
```

Выполняет присваивание _primPath из primPath. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 102–104

```
103 Записывает в _primPath значение primPath
```

<a id="sym-780195"></a>

## SdfReference::GetLayerOffset

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/reference.h, строка 108 · function

```
const SdfLayerOffset & SdfReference::GetLayerOffset() const
```

Границы Ctags · строки 108–110

```
109 Возвращает _layerOffset
```

<a id="sym-780196"></a>

## SdfReference::SetLayerOffset

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/reference.h, строка 114 · function

```
void SdfReference::SetLayerOffset(const SdfLayerOffset & layerOffset)
```

Выполняет присваивание _layerOffset из layerOffset. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 114–116

```
115 Записывает в _layerOffset значение layerOffset
```

<a id="sym-780197"></a>

## SdfReference::GetCustomData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/reference.h, строка 120 · function

```
const VtDictionary & SdfReference::GetCustomData() const
```

Границы Ctags · строки 120–122

```
121 Возвращает _customData
```

<a id="sym-780198"></a>

## SdfReference::SetCustomData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/reference.h, строка 126 · function

```
void SdfReference::SetCustomData(const VtDictionary & customData)
```

Выполняет присваивание _customData из customData. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 126–128

```
127 Записывает в _customData значение customData
```

<a id="sym-780199"></a>

## SdfReference::SetCustomData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/reference.h, строка 134 · prototype

```
SDF_API void SdfReference::SetCustomData(const std::string & name,const VtValue & value)
```

Комментарий исходника

```
Sets a custom data entry for the reference.

If \a value is empty, then this removes the given custom data entry.
```

<a id="sym-780200"></a>

## SdfReference::SwapCustomData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/reference.h, строка 137 · function

```
void SdfReference::SwapCustomData(VtDictionary & customData)
```

Передаёт управление _customData.swap с аргументами customData. Сам вызов записан как отдельная инструкция.

AST · строки 137–139

```
138 Вызывает _customData.swap(customData)
```

<a id="sym-780201"></a>

## SdfReference::IsInternal

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/reference.h, строка 145 · prototype

```
SDF_API bool SdfReference::IsInternal() const
```

Комментарий исходника

```
Returns \c true in the case of an internal reference.

An internal reference is a reference with an empty asset path.
```

<a id="sym-780202"></a>

## hash_value

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/reference.h, строка 147 · function

```
size_t hash_value(const SdfReference & r)
```

Возвращает результат TfHash::Combine с аргументами  r._assetPath, r._primPath, r._layerOffset, r._customData . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 147–154

```
148 Возвращает TfHash::Combine( r._assetPath, r._primPath, r._layerOffset, r._customData )
```

<a id="sym-780203"></a>

## SdfReference::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/reference.h, строка 157 · prototype

```
SDF_API bool SdfReference::operator ==(const SdfReference & rhs) const
```

Комментарий исходника

```
Returns whether this reference equals \a rhs.
```

<a id="sym-780204"></a>

## SdfReference::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/reference.h, строка 160 · function

```
bool SdfReference::operator !=(const SdfReference & rhs) const
```

AST · строки 160–162

```
161 Возвращает !(*this == rhs)
```

<a id="sym-780205"></a>

## SdfReference::operator <

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/reference.h, строка 166 · prototype

```
SDF_API bool SdfReference::operator <(const SdfReference & rhs) const
```

Комментарий исходника

```
Returns whether this reference is less than \a rhs.  The meaning
of less than is somewhat arbitrary.
```

<a id="sym-780206"></a>

## SdfReference::operator >

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/reference.h, строка 169 · function

```
bool SdfReference::operator >(const SdfReference & rhs) const
```

AST · строки 169–171

```
170 Возвращает rhs < *this
```

<a id="sym-780207"></a>

## SdfReference::operator <=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/reference.h, строка 174 · function

```
bool SdfReference::operator <=(const SdfReference & rhs) const
```

AST · строки 174–176

```
175 Возвращает !(rhs < *this)
```

<a id="sym-780208"></a>

## SdfReference::operator >=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/reference.h, строка 179 · function

```
bool SdfReference::operator >=(const SdfReference & rhs) const
```

AST · строки 179–181

```
180 Возвращает !(*this < rhs)
```

<a id="sym-780209"></a>

## SdfReference::IdentityEqual::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/reference.h, строка 187 · function

```
bool SdfReference::IdentityEqual::operator ()(const SdfReference & lhs,const SdfReference & rhs) const
```

AST · строки 187–190

```
188 Возвращает lhs._assetPath == rhs._assetPath && lhs._primPath == rhs._primPath
```

<a id="sym-780210"></a>

## SdfReference::IdentityLessThan::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/reference.h, строка 197 · function

```
bool SdfReference::IdentityLessThan::operator ()(const SdfReference & lhs,const SdfReference & rhs) const
```

AST · строки 197–201

```
198 Возвращает lhs._assetPath < rhs._assetPath || (lhs._assetPath == rhs._assetPath && lhs._primPath < rhs._primPath)
```

<a id="sym-780211"></a>

## SdfFindReferenceByIdentity

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/reference.h, строка 228 · prototype

```
SDF_API int SdfFindReferenceByIdentity(const SdfReferenceVector & references,const SdfReference & referenceId)
```

Комментарий исходника

```
Convenience function to find the index of the reference in \a references
that has the same identity as the given reference \a referenceId.

A reference's identity is given by its asset path and prim path alone
(i.e. the layer offset and custom data is ignored).

If no reference with the same identity exists in \a reference, -1 is
returned.  If more than one reference with the same identity exist in
\a references the index of the first one is returned.
```

<a id="sym-780212"></a>

## operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/reference.h, строка 233 · prototype

```
SDF_API std::ostream & operator <<(std::ostream & out,const SdfReference & reference)
```

Комментарий исходника

```
Writes the string representation of \a SdfReference to \a out.
```

<a id="sym-780213"></a>

## SdfRelationshipSpec::SDF_DECLARE_SPEC

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/relationshipSpec.h, строка 36 · prototype

```
SdfRelationshipSpec::SDF_DECLARE_SPEC(SdfRelationshipSpec,SdfPropertySpec)
```

[Одноимённые определения макроса](macros.md#macro-1770)

<a id="sym-780214"></a>

## SdfRelationshipSpec::New

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/relationshipSpec.h, строка 52 · prototype

```
SDF_API SdfRelationshipSpecHandle SdfRelationshipSpec::New(const SdfPrimSpecHandle & owner,const std::string & name,bool custom=true,SdfVariability variability=SdfVariabilityUniform)
```

Реализация для этой записи пока не установлена.

<a id="sym-780215"></a>

## SdfRelationshipSpec::GetTargetPathList

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/relationshipSpec.h, строка 67 · prototype

```
SDF_API SdfTargetsProxy SdfRelationshipSpec::GetTargetPathList() const
```

Реализация для этой записи пока не установлена.

<a id="sym-780216"></a>

## SdfRelationshipSpec::HasTargetPathList

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/relationshipSpec.h, строка 71 · prototype

```
SDF_API bool SdfRelationshipSpec::HasTargetPathList() const
```

Реализация для этой записи пока не установлена.

<a id="sym-780217"></a>

## SdfRelationshipSpec::ClearTargetPathList

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/relationshipSpec.h, строка 75 · prototype

```
SDF_API void SdfRelationshipSpec::ClearTargetPathList() const
```

Реализация для этой записи пока не установлена.

<a id="sym-780218"></a>

## SdfRelationshipSpec::ReplaceTargetPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/relationshipSpec.h, строка 82 · prototype

```
SDF_API void SdfRelationshipSpec::ReplaceTargetPath(const SdfPath & oldPath,const SdfPath & newPath)
```

Реализация для этой записи пока не установлена.

<a id="sym-780219"></a>

## SdfRelationshipSpec::RemoveTargetPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/relationshipSpec.h, строка 91 · prototype

```
SDF_API void SdfRelationshipSpec::RemoveTargetPath(const SdfPath & path,bool preserveTargetOrder=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-780220"></a>

## SdfRelationshipSpec::GetNoLoadHint

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/relationshipSpec.h, строка 98 · prototype

```
SDF_API bool SdfRelationshipSpec::GetNoLoadHint(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-780221"></a>

## SdfRelationshipSpec::SetNoLoadHint

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/relationshipSpec.h, строка 103 · prototype

```
SDF_API void SdfRelationshipSpec::SetNoLoadHint(bool noload)
```

Реализация для этой записи пока не установлена.

<a id="sym-780222"></a>

## SdfRelationshipSpec::_CanonicalizeTargetPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/relationshipSpec.h, строка 106 · prototype

```
SdfPath SdfRelationshipSpec::_CanonicalizeTargetPath(const SdfPath & path) const
```

Реализация для этой записи пока не установлена.

<a id="sym-780223"></a>

## SdfRelationshipSpec::_MakeCompleteTargetSpecPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/relationshipSpec.h, строка 108 · prototype

```
SdfPath SdfRelationshipSpec::_MakeCompleteTargetSpecPath(const SdfPath & srcPath) const
```

Реализация для этой записи пока не установлена.

<a id="sym-780224"></a>

## SdfRelationshipSpec::_GetTargetSpec

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/relationshipSpec.h, строка 110 · prototype

```
SdfSpecHandle SdfRelationshipSpec::_GetTargetSpec(const SdfPath & path) const
```

Реализация для этой записи пока не установлена.

<a id="sym-780225"></a>

## SdfCreateRelationshipInLayer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/relationshipSpec.h, строка 132 · prototype

```
SDF_API SdfRelationshipSpecHandle SdfCreateRelationshipInLayer(const SdfLayerHandle & layer,const SdfPath & relPath,SdfVariability variability=SdfVariabilityVarying,bool isCustom=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-780226"></a>

## SdfJustCreateRelationshipInLayer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/relationshipSpec.h, строка 154 · prototype

```
SDF_API bool SdfJustCreateRelationshipInLayer(const SdfLayerHandle & layer,const SdfPath & relPath,SdfVariability variability=SdfVariabilityVarying,bool isCustom=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-780227"></a>

## TF_DECLARE_WEAK_PTRS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/schema.h, строка 38 · prototype

```
TF_DECLARE_WEAK_PTRS(PlugPlugin)
```

[Одноимённые определения макроса](macros.md#macro-1867)

<a id="sym-780228"></a>

## SdfSchemaBase::SdfSchemaBase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/schema.h, строка 46 · prototype

```
SdfSchemaBase::SdfSchemaBase(const SdfSchemaBase &)
```

Явное объявление · строки 46–46

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-780229"></a>

## SdfSchemaBase::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/schema.h, строка 47 · prototype

```
SdfSchemaBase & SdfSchemaBase::operator =(const SdfSchemaBase &)
```

Явное объявление · строки 47–47

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-780230"></a>

## SdfSchemaBase::FieldDefinition::FieldDefinition

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/schema.h, строка 58 · prototype

```
SdfSchemaBase::FieldDefinition::FieldDefinition(const SdfSchemaBase & schema,const TfToken & name,const VtValue & fallbackValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-780231"></a>

## SdfSchemaBase::FieldDefinition::GetName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/schema.h, строка 65 · prototype

```
SDF_API const TfToken & SdfSchemaBase::FieldDefinition::GetName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-780232"></a>

## SdfSchemaBase::FieldDefinition::GetFallbackValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/schema.h, строка 66 · prototype

```
SDF_API const VtValue & SdfSchemaBase::FieldDefinition::GetFallbackValue() const
```

Реализация для этой записи пока не установлена.

<a id="sym-780233"></a>

## SdfSchemaBase::FieldDefinition::GetInfo

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/schema.h, строка 67 · prototype

```
SDF_API const InfoVec & SdfSchemaBase::FieldDefinition::GetInfo() const
```

Реализация для этой записи пока не установлена.

<a id="sym-780234"></a>

## SdfSchemaBase::FieldDefinition::IsPlugin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/schema.h, строка 69 · prototype

```
SDF_API bool SdfSchemaBase::FieldDefinition::IsPlugin() const
```

Реализация для этой записи пока не установлена.

<a id="sym-780235"></a>

## SdfSchemaBase::FieldDefinition::IsReadOnly

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/schema.h, строка 70 · prototype

```
SDF_API bool SdfSchemaBase::FieldDefinition::IsReadOnly() const
```

Реализация для этой записи пока не установлена.

<a id="sym-780236"></a>

## SdfSchemaBase::FieldDefinition::HoldsChildren

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/schema.h, строка 71 · prototype

```
SDF_API bool SdfSchemaBase::FieldDefinition::HoldsChildren() const
```

Реализация для этой записи пока не установлена.

<a id="sym-780237"></a>

## SdfSchemaBase::FieldDefinition::IsValidValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/schema.h, строка 78 · function

```
SdfAllowed SdfSchemaBase::FieldDefinition::IsValidValue(const T & value) const
```

AST · строки 78–83

```
80 Возвращает (_valueValidator ? _valueValidator(_schema, VtValue(value)) : SdfAllowed(true))
```

<a id="sym-780238"></a>

## SdfSchemaBase::FieldDefinition::IsValidListValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/schema.h, строка 86 · function

```
SdfAllowed SdfSchemaBase::FieldDefinition::IsValidListValue(const T & value) const
```

AST · строки 86–91

```
88 Возвращает (_listValueValidator ? _listValueValidator(_schema, VtValue(value)) : SdfAllowed(true))
```

<a id="sym-780239"></a>

## SdfSchemaBase::FieldDefinition::IsValidMapKey

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/schema.h, строка 94 · function

```
SdfAllowed SdfSchemaBase::FieldDefinition::IsValidMapKey(const T & value) const
```

AST · строки 94–99

```
96 Возвращает (_mapKeyValidator ? _mapKeyValidator(_schema, VtValue(value)) : SdfAllowed(true))
```

<a id="sym-780240"></a>

## SdfSchemaBase::FieldDefinition::IsValidMapValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/schema.h, строка 102 · function

```
SdfAllowed SdfSchemaBase::FieldDefinition::IsValidMapValue(const T & value) const
```

AST · строки 102–107

```
104 Возвращает (_mapValueValidator ? _mapValueValidator(_schema, VtValue(value)) : SdfAllowed(true))
```

<a id="sym-780241"></a>

## SdfSchemaBase::FieldDefinition::FallbackValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/schema.h, строка 114 · prototype

```
FieldDefinition & SdfSchemaBase::FieldDefinition::FallbackValue(const VtValue & v)
```

Реализация для этой записи пока не установлена.

<a id="sym-780242"></a>

## SdfSchemaBase::FieldDefinition::Plugin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/schema.h, строка 116 · prototype

```
FieldDefinition & SdfSchemaBase::FieldDefinition::Plugin()
```

Реализация для этой записи пока не установлена.

<a id="sym-780243"></a>

## SdfSchemaBase::FieldDefinition::Children

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/schema.h, строка 117 · prototype

```
FieldDefinition & SdfSchemaBase::FieldDefinition::Children()
```

Реализация для этой записи пока не установлена.

<a id="sym-780244"></a>

## SdfSchemaBase::FieldDefinition::ReadOnly

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/schema.h, строка 118 · prototype

```
FieldDefinition & SdfSchemaBase::FieldDefinition::ReadOnly()
```

Реализация для этой записи пока не установлена.

<a id="sym-780245"></a>

## SdfSchemaBase::FieldDefinition::AddInfo

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/schema.h, строка 119 · prototype

```
FieldDefinition & SdfSchemaBase::FieldDefinition::AddInfo(const TfToken & tok,const JsValue & val)
```

Реализация для этой записи пока не установлена.

<a id="sym-780246"></a>

## SdfSchemaBase::FieldDefinition::ValueValidator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/schema.h, строка 123 · prototype

```
FieldDefinition & SdfSchemaBase::FieldDefinition::ValueValidator(Validator v)
```

Реализация для этой записи пока не установлена.

<a id="sym-780247"></a>

## SdfSchemaBase::FieldDefinition::ListValueValidator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/schema.h, строка 124 · prototype

```
FieldDefinition & SdfSchemaBase::FieldDefinition::ListValueValidator(Validator v)
```

Реализация для этой записи пока не установлена.

<a id="sym-780248"></a>

## SdfSchemaBase::FieldDefinition::MapKeyValidator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/schema.h, строка 125 · prototype

```
FieldDefinition & SdfSchemaBase::FieldDefinition::MapKeyValidator(Validator v)
```

Реализация для этой записи пока не установлена.

<a id="sym-780249"></a>

## SdfSchemaBase::FieldDefinition::MapValueValidator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/schema.h, строка 126 · prototype

```
FieldDefinition & SdfSchemaBase::FieldDefinition::MapValueValidator(Validator v)
```

Реализация для этой записи пока не установлена.

<a id="sym-780250"></a>

## SdfSchemaBase::_FieldInfo::_FieldInfo

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/schema.h, строка 149 · function

```
SdfSchemaBase::_FieldInfo::_FieldInfo()
```

AST · строки 149–149

```
149 Инициализирует — : required(false), metadata(false)
149 Пустое тело функции.
```

<a id="sym-780251"></a>

## SdfSchemaBase::SpecDefinition::GetFields

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/schema.h, строка 164 · prototype

```
SDF_API TfTokenVector SdfSchemaBase::SpecDefinition::GetFields() const
```

Комментарий исходника

```
Returns all fields for this spec.
```

<a id="sym-780252"></a>

## SdfSchemaBase::SpecDefinition::GetRequiredFields

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/schema.h, строка 167 · function

```
TfTokenVector const & SdfSchemaBase::SpecDefinition::GetRequiredFields() const
```

Границы Ctags · строки 167–169

```
168 Возвращает _requiredFields
```

<a id="sym-780253"></a>

## SdfSchemaBase::SpecDefinition::GetMetadataFields

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/schema.h, строка 172 · prototype

```
SDF_API TfTokenVector SdfSchemaBase::SpecDefinition::GetMetadataFields() const
```

Комментарий исходника

```
Returns all value fields marked as metadata for this spec.
```

<a id="sym-780254"></a>

## SdfSchemaBase::SpecDefinition::IsValidField

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/schema.h, строка 175 · prototype

```
SDF_API bool SdfSchemaBase::SpecDefinition::IsValidField(const TfToken & name) const
```

Комментарий исходника

```
Returns whether the given field is valid for this spec.
```

<a id="sym-780255"></a>

## SdfSchemaBase::SpecDefinition::IsMetadataField

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/schema.h, строка 178 · prototype

```
SDF_API bool SdfSchemaBase::SpecDefinition::IsMetadataField(const TfToken & name) const
```

Комментарий исходника

```
Returns whether the given field is metadata for this spec.
```

<a id="sym-780256"></a>

## SdfSchemaBase::SpecDefinition::GetMetadataFieldDisplayGroup

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/schema.h, строка 184 · prototype

```
SDF_API TfToken SdfSchemaBase::SpecDefinition::GetMetadataFieldDisplayGroup(const TfToken & name) const
```

Реализация для этой записи пока не установлена.

<a id="sym-780257"></a>

## SdfSchemaBase::SpecDefinition::IsRequiredField

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/schema.h, строка 187 · prototype

```
SDF_API bool SdfSchemaBase::SpecDefinition::IsRequiredField(const TfToken & name) const
```

Комментарий исходника

```
Returns whether the given field is required for this spec.
```

<a id="sym-780258"></a>

## SdfSchemaBase::SpecDefinition::_AddField

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/schema.h, строка 201 · prototype

```
void SdfSchemaBase::SpecDefinition::_AddField(const TfToken & name,const _FieldInfo & fieldInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-780259"></a>

## SdfSchemaBase::GetFieldDefinition

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/schema.h, строка 207 · prototype

```
SDF_API const FieldDefinition * SdfSchemaBase::GetFieldDefinition(const TfToken & fieldKey) const
```

Реализация для этой записи пока не установлена.

<a id="sym-780260"></a>

## SdfSchemaBase::GetSpecDefinition

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/schema.h, строка 211 · function

```
const SpecDefinition * SdfSchemaBase::GetSpecDefinition(SdfSpecType specType) const
```

AST · строки 211–222

```
212 Ветка препроцессора — #ifdef PXR_PREFER_SAFETY_OVER_SPEED
213   Если (ARCH_UNLIKELY(specType < SdfSpecTypeUnknown || specType >= SdfNumSpecTypes))
216     Возвращает _IssueErrorForInvalidSpecType(specType)
220 Возвращает _specDefinitions[specType].second ? &_specDefinitions[specType].first : nullptr
```

<a id="sym-780261"></a>

## SdfSchemaBase::IsRegistered

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/schema.h, строка 230 · prototype

```
SDF_API bool SdfSchemaBase::IsRegistered(const TfToken & fieldKey,VtValue * fallback=NULL) const
```

Реализация для этой записи пока не установлена.

<a id="sym-780262"></a>

## SdfSchemaBase::HoldsChildren

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/schema.h, строка 235 · prototype

```
SDF_API bool SdfSchemaBase::HoldsChildren(const TfToken & fieldKey) const
```

Реализация для этой записи пока не установлена.

<a id="sym-780263"></a>

## SdfSchemaBase::GetFallback

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/schema.h, строка 240 · prototype

```
SDF_API const VtValue & SdfSchemaBase::GetFallback(const TfToken & fieldKey) const
```

Реализация для этой записи пока не установлена.

<a id="sym-780264"></a>

## SdfSchemaBase::CastToTypeOf

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/schema.h, строка 244 · prototype

```
SDF_API VtValue SdfSchemaBase::CastToTypeOf(const TfToken & fieldKey,const VtValue & value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-780265"></a>

## SdfSchemaBase::IsValidFieldForSpec

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/schema.h, строка 248 · prototype

```
SDF_API bool SdfSchemaBase::IsValidFieldForSpec(const TfToken & fieldKey,SdfSpecType specType) const
```

Реализация для этой записи пока не установлена.

<a id="sym-780266"></a>

## SdfSchemaBase::GetFields

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/schema.h, строка 251 · prototype

```
SDF_API TfTokenVector SdfSchemaBase::GetFields(SdfSpecType specType) const
```

Комментарий исходника

```
Returns all fields registered for the given spec type.
```

<a id="sym-780267"></a>

## SdfSchemaBase::GetMetadataFields

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/schema.h, строка 254 · prototype

```
SDF_API TfTokenVector SdfSchemaBase::GetMetadataFields(SdfSpecType specType) const
```

Комментарий исходника

```
Returns all metadata fields registered for the given spec type.
```

<a id="sym-780268"></a>

## SdfSchemaBase::GetMetadataFieldDisplayGroup

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/schema.h, строка 260 · prototype

```
SDF_API TfToken SdfSchemaBase::GetMetadataFieldDisplayGroup(SdfSpecType specType,TfToken const & metadataField) const
```

Реализация для этой записи пока не установлена.

<a id="sym-780269"></a>

## SdfSchemaBase::GetRequiredFields

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/schema.h, строка 264 · prototype

```
SDF_API const TfTokenVector & SdfSchemaBase::GetRequiredFields(SdfSpecType specType) const
```

Комментарий исходника

```
Returns all required fields registered for the given spec type.
```

<a id="sym-780270"></a>

## SdfSchemaBase::IsRequiredFieldName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/schema.h, строка 270 · function

```
bool SdfSchemaBase::IsRequiredFieldName(const TfToken & fieldName) const
```

AST · строки 270–277

```
271 Перебор — for (TfToken const &fname: _requiredFieldNames)
272   Если (fname == fieldName)
273     Возвращает true
276 Возвращает false
```

<a id="sym-780271"></a>

## SdfSchemaBase::IsValidAttributeConnectionPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/schema.h, строка 287 · prototype

```
SDF_API SdfAllowed SdfSchemaBase::IsValidAttributeConnectionPath(const SdfPath & path)
```

Реализация для этой записи пока не установлена.

<a id="sym-780272"></a>

## SdfSchemaBase::IsValidIdentifier

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/schema.h, строка 289 · prototype

```
SDF_API SdfAllowed SdfSchemaBase::IsValidIdentifier(const std::string & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-780273"></a>

## SdfSchemaBase::IsValidNamespacedIdentifier

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/schema.h, строка 291 · prototype

```
SDF_API SdfAllowed SdfSchemaBase::IsValidNamespacedIdentifier(const std::string & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-780274"></a>

## SdfSchemaBase::IsValidInheritPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/schema.h, строка 293 · prototype

```
SDF_API SdfAllowed SdfSchemaBase::IsValidInheritPath(const SdfPath & path)
```

Реализация для этой записи пока не установлена.

<a id="sym-780275"></a>

## SdfSchemaBase::IsValidPayload

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/schema.h, строка 295 · prototype

```
SDF_API SdfAllowed SdfSchemaBase::IsValidPayload(const SdfPayload & payload)
```

Реализация для этой записи пока не установлена.

<a id="sym-780276"></a>

## SdfSchemaBase::IsValidReference

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/schema.h, строка 297 · prototype

```
SDF_API SdfAllowed SdfSchemaBase::IsValidReference(const SdfReference & ref)
```

Реализация для этой записи пока не установлена.

<a id="sym-780277"></a>

## SdfSchemaBase::IsValidRelationshipTargetPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/schema.h, строка 299 · prototype

```
SDF_API SdfAllowed SdfSchemaBase::IsValidRelationshipTargetPath(const SdfPath & path)
```

Реализация для этой записи пока не установлена.

<a id="sym-780278"></a>

## SdfSchemaBase::IsValidRelocatesSourcePath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/schema.h, строка 301 · prototype

```
SDF_API SdfAllowed SdfSchemaBase::IsValidRelocatesSourcePath(const SdfPath & path)
```

Реализация для этой записи пока не установлена.

<a id="sym-780279"></a>

## SdfSchemaBase::IsValidRelocatesTargetPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/schema.h, строка 303 · prototype

```
SDF_API SdfAllowed SdfSchemaBase::IsValidRelocatesTargetPath(const SdfPath & path)
```

Реализация для этой записи пока не установлена.

<a id="sym-780280"></a>

## SdfSchemaBase::IsValidRelocate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/schema.h, строка 305 · prototype

```
SDF_API SdfAllowed SdfSchemaBase::IsValidRelocate(const SdfRelocate & relocate)
```

Реализация для этой записи пока не установлена.

<a id="sym-780281"></a>

## SdfSchemaBase::IsValidSpecializesPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/schema.h, строка 307 · prototype

```
SDF_API SdfAllowed SdfSchemaBase::IsValidSpecializesPath(const SdfPath & path)
```

Реализация для этой записи пока не установлена.

<a id="sym-780282"></a>

## SdfSchemaBase::IsValidSubLayer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/schema.h, строка 309 · prototype

```
SDF_API SdfAllowed SdfSchemaBase::IsValidSubLayer(const std::string & sublayer)
```

Реализация для этой записи пока не установлена.

<a id="sym-780283"></a>

## SdfSchemaBase::IsValidVariantIdentifier

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/schema.h, строка 311 · prototype

```
SDF_API SdfAllowed SdfSchemaBase::IsValidVariantIdentifier(const std::string & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-780284"></a>

## SdfSchemaBase::IsValidVariantSelection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/schema.h, строка 313 · prototype

```
SDF_API SdfAllowed SdfSchemaBase::IsValidVariantSelection(const std::string & sel)
```

Реализация для этой записи пока не установлена.

<a id="sym-780285"></a>

## SdfSchemaBase::IsValidValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/schema.h, строка 326 · prototype

```
SDF_API SdfAllowed SdfSchemaBase::IsValidValue(const VtValue & value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-780286"></a>

## SdfSchemaBase::GetAllTypes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/schema.h, строка 330 · prototype

```
SDF_API std::vector<SdfValueTypeName> SdfSchemaBase::GetAllTypes() const
```

Реализация для этой записи пока не установлена.

<a id="sym-780287"></a>

## SdfSchemaBase::FindType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/schema.h, строка 334 · prototype

```
SDF_API SdfValueTypeName SdfSchemaBase::FindType(const TfToken & typeName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-780288"></a>

## SdfSchemaBase::FindType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/schema.h, строка 337 · prototype

```
SDF_API SdfValueTypeName SdfSchemaBase::FindType(const char * typeName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-780289"></a>

## SdfSchemaBase::FindType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/schema.h, строка 340 · prototype

```
SDF_API SdfValueTypeName SdfSchemaBase::FindType(std::string const & typeName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-780290"></a>

## SdfSchemaBase::FindType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/schema.h, строка 344 · prototype

```
SDF_API SdfValueTypeName SdfSchemaBase::FindType(const TfType & type,const TfToken & role=TfToken ()) const
```

Реализация для этой записи пока не установлена.

<a id="sym-780291"></a>

## SdfSchemaBase::FindType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/schema.h, строка 349 · prototype

```
SDF_API SdfValueTypeName SdfSchemaBase::FindType(const VtValue & value,const TfToken & role=TfToken ()) const
```

Реализация для этой записи пока не установлена.

<a id="sym-780292"></a>

## SdfSchemaBase::FindOrCreateType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/schema.h, строка 356 · prototype

```
SDF_API SdfValueTypeName SdfSchemaBase::FindOrCreateType(const TfToken & typeName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-780293"></a>

## SdfSchemaBase::_SpecDefiner::Field

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/schema.h, строка 370 · prototype

```
_SpecDefiner & SdfSchemaBase::_SpecDefiner::Field(const TfToken & name,bool required=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-780294"></a>

## SdfSchemaBase::_SpecDefiner::MetadataField

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/schema.h, строка 372 · prototype

```
_SpecDefiner & SdfSchemaBase::_SpecDefiner::MetadataField(const TfToken & name,bool required=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-780295"></a>

## SdfSchemaBase::_SpecDefiner::MetadataField

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/schema.h, строка 374 · prototype

```
_SpecDefiner & SdfSchemaBase::_SpecDefiner::MetadataField(const TfToken & name,const TfToken & displayGroup,bool required=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-780296"></a>

## SdfSchemaBase::_SpecDefiner::CopyFrom

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/schema.h, строка 378 · prototype

```
_SpecDefiner & SdfSchemaBase::_SpecDefiner::CopyFrom(const SpecDefinition & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-780297"></a>

## SdfSchemaBase::_SpecDefiner::_SpecDefiner

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/schema.h, строка 383 · function

```
SdfSchemaBase::_SpecDefiner::_SpecDefiner(SdfSchemaBase * schema,SpecDefinition * definition)
```

AST · строки 383–386

```
384 Инициализирует — : _schema(schema) , _definition(definition)
386 Пустое тело функции.
```

<a id="sym-780298"></a>

## SdfSchemaBase::_ValueTypeRegistrar::_ValueTypeRegistrar

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/schema.h, строка 394 · prototype

```
SdfSchemaBase::_ValueTypeRegistrar::_ValueTypeRegistrar(Sdf_ValueTypeRegistry *)
```

Реализация для этой записи пока не установлена.

<a id="sym-780299"></a>

## SdfSchemaBase::_ValueTypeRegistrar::Type::~Type

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/schema.h, строка 399 · prototype

```
SdfSchemaBase::_ValueTypeRegistrar::Type::~Type()
```

Реализация для этой записи пока не установлена.

<a id="sym-780300"></a>

## SdfSchemaBase::_ValueTypeRegistrar::Type::Type

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/schema.h, строка 404 · function

```
SdfSchemaBase::_ValueTypeRegistrar::Type::Type(const TfToken & name,const T & defaultValue)
```

AST · строки 404–406

```
405 Инициализирует — : Type(name, VtValue(defaultValue), VtValue(VtArray<T>()))
406 Пустое тело функции.
```

<a id="sym-780301"></a>

## SdfSchemaBase::_ValueTypeRegistrar::Type::Type

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/schema.h, строка 408 · function

```
SdfSchemaBase::_ValueTypeRegistrar::Type::Type(char const * name,const T & defaultValue)
```

AST · строки 408–411

```
409 Инициализирует — : Type(TfToken(name), VtValue(defaultValue), VtValue(VtArray<T>()))
411 Пустое тело функции.
```

<a id="sym-780302"></a>

## SdfSchemaBase::_ValueTypeRegistrar::Type::Type

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/schema.h, строка 415 · prototype

```
SdfSchemaBase::_ValueTypeRegistrar::Type::Type(const TfToken & name,const TfType & type)
```

Комментарий исходника

```
Specify a type with the given name and underlying C++ type.
No default value or array value will be registered.
```

<a id="sym-780303"></a>

## SdfSchemaBase::_ValueTypeRegistrar::Type::CPPTypeName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/schema.h, строка 419 · prototype

```
Type & SdfSchemaBase::_ValueTypeRegistrar::Type::CPPTypeName(const std::string & cppTypeName)
```

Комментарий исходника

```
Set C++ type name string for this type. Defaults to type name
from TfType.
```

<a id="sym-780304"></a>

## SdfSchemaBase::_ValueTypeRegistrar::Type::Dimensions

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/schema.h, строка 422 · prototype

```
Type & SdfSchemaBase::_ValueTypeRegistrar::Type::Dimensions(const SdfTupleDimensions & dims)
```

Комментарий исходника

```
Set shape for this type. Defaults to shapeless.
```

<a id="sym-780305"></a>

## SdfSchemaBase::_ValueTypeRegistrar::Type::DefaultUnit

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/schema.h, строка 425 · prototype

```
Type & SdfSchemaBase::_ValueTypeRegistrar::Type::DefaultUnit(TfEnum unit)
```

Комментарий исходника

```
Set default unit for this type. Defaults to dimensionless unit.
```

<a id="sym-780306"></a>

## SdfSchemaBase::_ValueTypeRegistrar::Type::Role

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/schema.h, строка 428 · prototype

```
Type & SdfSchemaBase::_ValueTypeRegistrar::Type::Role(const TfToken & role)
```

Комментарий исходника

```
Set role for this type. Defaults to no role.
```

<a id="sym-780307"></a>

## SdfSchemaBase::_ValueTypeRegistrar::Type::NoArrays

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/schema.h, строка 431 · prototype

```
Type & SdfSchemaBase::_ValueTypeRegistrar::Type::NoArrays()
```

Комментарий исходника

```
Indicate that arrays of this type are not supported.
```

<a id="sym-780308"></a>

## SdfSchemaBase::_ValueTypeRegistrar::Type::Type

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/schema.h, строка 434 · prototype

```
SdfSchemaBase::_ValueTypeRegistrar::Type::Type(const TfToken & name,const VtValue & defaultValue,const VtValue & defaultArrayValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-780309"></a>

## SdfSchemaBase::_ValueTypeRegistrar::AddType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/schema.h, строка 445 · prototype

```
void SdfSchemaBase::_ValueTypeRegistrar::AddType(const Type & type)
```

Комментарий исходника

```
Register a value type and its corresponding array value type.
```

<a id="sym-780310"></a>

## SdfSchemaBase::SdfSchemaBase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/schema.h, строка 451 · prototype

```
SdfSchemaBase::SdfSchemaBase()
```

Реализация для этой записи пока не установлена.

<a id="sym-780311"></a>

## SdfSchemaBase::SdfSchemaBase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/schema.h, строка 456 · prototype

```
SdfSchemaBase::SdfSchemaBase(EmptyTag)
```

Реализация для этой записи пока не установлена.

<a id="sym-780312"></a>

## SdfSchemaBase::~SdfSchemaBase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/schema.h, строка 458 · prototype

```
SdfSchemaBase::~SdfSchemaBase()
```

Реализация для этой записи пока не установлена.

<a id="sym-780313"></a>

## SdfSchemaBase::_RegisterField

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/schema.h, строка 468 · function

```
FieldDefinition & SdfSchemaBase::_RegisterField(const TfToken & fieldKey,const T & fallback,bool plugin=false)
```

Границы Ctags · строки 468–472

```
471 Возвращает _CreateField(fieldKey, VtValue(fallback), plugin)
```

<a id="sym-780314"></a>

## SdfSchemaBase::_Define

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/schema.h, строка 476 · function

```
_SpecDefiner SdfSchemaBase::_Define(SdfSpecType type)
```

AST · строки 476–480

```
478 Записывает в _specDefinitions[type].second значение true
479 Возвращает _SpecDefiner(this, &_specDefinitions[type].first)
```

<a id="sym-780315"></a>

## SdfSchemaBase::_ExtendSpecDefinition

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/schema.h, строка 484 · prototype

```
_SpecDefiner SdfSchemaBase::_ExtendSpecDefinition(SdfSpecType specType)
```

Комментарий исходника

```
Returns a _SpecDefiner for the previously-defined spec \p type
for specifying additional fields.
```

<a id="sym-780316"></a>

## SdfSchemaBase::_RegisterStandardFields

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/schema.h, строка 487 · prototype

```
void SdfSchemaBase::_RegisterStandardFields()
```

Комментарий исходника

```
Registers the standard fields.
```

<a id="sym-780317"></a>

## SdfSchemaBase::_RegisterPluginFields

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/schema.h, строка 491 · prototype

```
void SdfSchemaBase::_RegisterPluginFields()
```

Комментарий исходника

```
Registers plugin fields and sets up handling so that fields will
be added when additional plugins are registered.
```

<a id="sym-780318"></a>

## SdfSchemaBase::_RegisterStandardTypes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/schema.h, строка 494 · prototype

```
void SdfSchemaBase::_RegisterStandardTypes()
```

Комментарий исходника

```
Registers standard attribute value types.
```

<a id="sym-780319"></a>

## SdfSchemaBase::_RegisterLegacyTypes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/schema.h, строка 497 · prototype

```
void SdfSchemaBase::_RegisterLegacyTypes()
```

Комментарий исходника

```
Registers legacy attribute value types.
```

<a id="sym-780320"></a>

## SdfSchemaBase::_GetTypeRegistrar

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/schema.h, строка 500 · prototype

```
_ValueTypeRegistrar SdfSchemaBase::_GetTypeRegistrar() const
```

Комментарий исходника

```
Returns a type registrar.
```

<a id="sym-780321"></a>

## SdfSchemaBase::_UpdateMetadataFromPlugins

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/schema.h, строка 511 · prototype

```
const std::vector<const SdfSchemaBase::FieldDefinition * > SdfSchemaBase::_UpdateMetadataFromPlugins(const PlugPluginPtrVector & plugins,const std::string & metadataTag=std::string (),const _DefaultValueFactoryFn & defFactory=_DefaultValueFactoryFn ())
```

Реализация для этой записи пока не установлена.

<a id="sym-780322"></a>

## SdfSchemaBase::_OnDidRegisterPlugins

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/schema.h, строка 520 · prototype

```
void SdfSchemaBase::_OnDidRegisterPlugins(const PlugNotice::DidRegisterPlugins & n)
```

Реализация для этой записи пока не установлена.

<a id="sym-780323"></a>

## SdfSchemaBase::_Define

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/schema.h, строка 523 · function

```
_SpecDefiner SdfSchemaBase::_Define(SpecDefinition * local)
```

Возвращает результат _SpecDefiner с аргументами this, local. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 523–525

```
524 Возвращает _SpecDefiner(this, local)
```

<a id="sym-780324"></a>

## SdfSchemaBase::_AddRequiredFieldName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/schema.h, строка 527 · prototype

```
void SdfSchemaBase::_AddRequiredFieldName(const TfToken & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-780325"></a>

## SdfSchemaBase::_CheckAndGetSpecDefinition

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/schema.h, строка 529 · prototype

```
const SpecDefinition * SdfSchemaBase::_CheckAndGetSpecDefinition(SdfSpecType type) const
```

Реализация для этой записи пока не установлена.

<a id="sym-780326"></a>

## SdfSchemaBase::_IssueErrorForInvalidSpecType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/schema.h, строка 532 · prototype

```
SDF_API const SpecDefinition * SdfSchemaBase::_IssueErrorForInvalidSpecType(SdfSpecType specType) const
```

Реализация для этой записи пока не установлена.

<a id="sym-780327"></a>

## SdfSchemaBase::_CreateField

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/schema.h, строка 535 · prototype

```
FieldDefinition & SdfSchemaBase::_CreateField(const TfToken & fieldKey,const VtValue & fallback,bool plugin=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-780328"></a>

## SdfSchemaBase::_DoRegisterField

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/schema.h, строка 539 · function

```
FieldDefinition & SdfSchemaBase::_DoRegisterField(const TfToken & fieldKey,const T & fallback)
```

Границы Ctags · строки 539–542

```
541 Возвращает _DoRegisterField(fieldKey, VtValue(fallback))
```

<a id="sym-780329"></a>

## SdfSchemaBase::_DoRegisterField

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/schema.h, строка 544 · prototype

```
FieldDefinition & SdfSchemaBase::_DoRegisterField(const TfToken & fieldKey,const VtValue & fallback)
```

Реализация для этой записи пока не установлена.

<a id="sym-780330"></a>

## SdfSchema::GetInstance

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/schema.h, строка 569 · function

```
SDF_API const SdfSchema & SdfSchema::GetInstance()
```

Границы Ctags · строки 569–572

```
571 Возвращает TfSingleton<SdfSchema>::GetInstance()
```

<a id="sym-780331"></a>

## SdfSchema::SdfSchema

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/schema.h, строка 576 · prototype

```
SdfSchema::SdfSchema()
```

Реализация для этой записи пока не установлена.

<a id="sym-780332"></a>

## SdfSchema::~SdfSchema

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/schema.h, строка 577 · prototype

```
SdfSchema::~SdfSchema()
```

Реализация для этой записи пока не установлена.

<a id="sym-780333"></a>

## SDF_API_TEMPLATE_CLASS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/schema.h, строка 580 · prototype

```
SDF_API_TEMPLATE_CLASS(TfSingleton<SdfSchema>)
```

[Одноимённые определения макроса](macros.md#macro-1766)

<a id="sym-780334"></a>

## TF_DECLARE_PUBLIC_TOKENS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/schema.h, строка 664 · prototype

```
TF_DECLARE_PUBLIC_TOKENS(SdfFieldKeys,SDF_API,SDF_FIELD_KEYS)
```

[Одноимённые определения макроса](macros.md#macro-1864)

<a id="sym-780335"></a>

## TF_DECLARE_PUBLIC_TOKENS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/schema.h, строка 665 · prototype

```
TF_DECLARE_PUBLIC_TOKENS(SdfChildrenKeys,SDF_API,SDF_CHILDREN_KEYS)
```

[Одноимённые определения макроса](macros.md#macro-1864)

<a id="sym-780336"></a>

## SdfRegisterFields

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/schemaTypeRegistration.h, строка 121 · function

```
PXR_NAMESPACE_OPEN_SCOPE void SdfRegisterFields(Registrar * reg)
```

AST с фрагментами · строки 121–128

```
123 Операция — #define _SDF_REGISTER_FIELDS(unused, elem) \ reg->template RegisterField< _SDF_FIELDS_TYPE(elem) >(_SDF_FIELDS_NAME(elem));
126 Вызывает TF_PP_SEQ_FOR_EACH(_SDF_REGISTER_FIELDS, ~, _SDF_FIELDS)
127 Операция — #undef _SDF_REGISTER_FIELDS
```

<a id="sym-780337"></a>

## SdfRegisterTypes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/schemaTypeRegistration.h, строка 141 · function

```
void SdfRegisterTypes(Registrar * reg)
```

AST с фрагментами · строки 141–169

```
144 Операция — #define _SDF_REGISTER_TYPES(unused, elem) \ reg->template RegisterType< _SDF_FIELDS_TYPE(elem) >();
147 Вызывает TF_PP_SEQ_FOR_EACH(_SDF_REGISTER_TYPES, ~, _SDF_FIELDS)
148 Операция — #undef _SDF_REGISTER_TYPES
151 Операция — #define _SDF_REGISTER_VALUE_TYPES(unused, elem) \ { \ reg->template RegisterType<SDF_VALUE_CPP_TYPE(elem)>(); \ reg->template RegisterType<SDF_VALUE_CPP_ARRAY_TYPE(elem)>(); \ }
156 Вызывает TF_PP_SEQ_FOR_EACH(_SDF_REGISTER_VALUE_TYPES, ~, SDF_VALUE_TYPES)
157 Операция — #undef _SDF_REGISTER_VALUE_TYPES
161 Вызывает reg->template RegisterType<SdfIntListOp>()
162 Вызывает reg->template RegisterType<SdfInt64ListOp>()
163 Вызывает reg->template RegisterType<SdfUIntListOp>()
164 Вызывает reg->template RegisterType<SdfUInt64ListOp>()
165 Вызывает reg->template RegisterType<SdfStringListOp>()
166 Вызывает reg->template RegisterType<SdfTokenListOp>()
167 Вызывает reg->template RegisterType<SdfValueBlock>()
168 Вызывает reg->template RegisterType<SdfAnimationBlock>()
```

<a id="sym-780338"></a>

## SdfSite::SdfSite

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/site.h, строка 28 · function

```
SdfSite::SdfSite()
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-780339"></a>

## SdfSite::SdfSite

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/site.h, строка 29 · function

```
SdfSite::SdfSite(const SdfLayerHandle & layer_,const SdfPath & path_)
```

AST · строки 29–32

```
30 Инициализирует — : layer(layer_) , path(path_)
32 Пустое тело функции.
```

<a id="sym-780340"></a>

## SdfSite::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/site.h, строка 34 · function

```
bool SdfSite::operator ==(const SdfSite & other) const
```

AST · строки 34–37

```
36 Возвращает layer == other.layer && path == other.path
```

<a id="sym-780341"></a>

## SdfSite::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/site.h, строка 39 · function

```
bool SdfSite::operator !=(const SdfSite & other) const
```

AST · строки 39–42

```
41 Возвращает !(*this == other)
```

<a id="sym-780342"></a>

## SdfSite::operator <

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/site.h, строка 44 · function

```
bool SdfSite::operator <(const SdfSite & other) const
```

AST · строки 44–48

```
46 Возвращает layer < other.layer || (!(other.layer < layer) && path < other.path)
```

<a id="sym-780343"></a>

## SdfSite::operator >

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/site.h, строка 50 · function

```
bool SdfSite::operator >(const SdfSite & other) const
```

AST · строки 50–53

```
52 Возвращает other < *this
```

<a id="sym-780344"></a>

## SdfSite::operator <=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/site.h, строка 55 · function

```
bool SdfSite::operator <=(const SdfSite & other) const
```

AST · строки 55–58

```
57 Возвращает !(other < *this)
```

<a id="sym-780345"></a>

## SdfSite::operator >=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/site.h, строка 60 · function

```
bool SdfSite::operator >=(const SdfSite & other) const
```

AST · строки 60–63

```
62 Возвращает !(*this < other)
```

<a id="sym-780346"></a>

## SdfSite::operator bool

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/site.h, строка 69 · function

```
SdfSite::operator bool() const
```

Границы Ctags · строки 69–72

```
71 Возвращает layer && !path.IsEmpty()
```

<a id="sym-780347"></a>

## SdfGetObjectAtPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/siteUtils.h, строка 27 · function

```
PXR_NAMESPACE_OPEN_SCOPE SdfSpecHandle SdfGetObjectAtPath(const SdfSite & site)
```

Возвращает результат site.layer->GetObjectAtPath с аргументами site.path. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает site.layer->GetObjectAtPath(site.path)
```

<a id="sym-780348"></a>

## SdfGetPrimAtPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/siteUtils.h, строка 34 · function

```
SdfPrimSpecHandle SdfGetPrimAtPath(const SdfSite & site)
```

Возвращает результат site.layer->GetPrimAtPath с аргументами site.path. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–37

```
36 Возвращает site.layer->GetPrimAtPath(site.path)
```

<a id="sym-780349"></a>

## SdfGetPropertyAtPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/siteUtils.h, строка 41 · function

```
SdfPropertySpecHandle SdfGetPropertyAtPath(const SdfSite & site)
```

Возвращает результат site.layer->GetPropertyAtPath с аргументами site.path. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–44

```
43 Возвращает site.layer->GetPropertyAtPath(site.path)
```

<a id="sym-780350"></a>

## SdfHasField

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/siteUtils.h, строка 48 · function

```
bool SdfHasField(const SdfSite & site,const TfToken & field)
```

Возвращает результат site.layer->HasField с аргументами site.path, field. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–51

```
50 Возвращает site.layer->HasField(site.path, field)
```

<a id="sym-780351"></a>

## SdfHasField

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/siteUtils.h, строка 55 · function

```
bool SdfHasField(const SdfSite & site,const TfToken & field,T * value)
```

Возвращает результат site.layer->HasField с аргументами site.path, field, value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–58

```
57 Возвращает site.layer->HasField(site.path, field, value)
```

<a id="sym-780352"></a>

## SdfGetField

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/siteUtils.h, строка 62 · function

```
const VtValue SdfGetField(const SdfSite & site,const TfToken & field)
```

Возвращает результат site.layer->GetField с аргументами site.path, field. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–65

```
64 Возвращает site.layer->GetField(site.path, field)
```

<a id="sym-780353"></a>

## SdfGetFieldAs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/siteUtils.h, строка 70 · function

```
T SdfGetFieldAs(const SdfSite & site,const TfToken & field,const T & defaultValue=T ())
```

AST · строки 70–74

```
73 Возвращает site.layer->GetFieldAs<T>(site.path, field, defaultValue)
```

<a id="sym-780354"></a>

## SdfSpec::SDF_DECLARE_BASE_SPEC

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/spec.h, строка 34 · prototype

```
SdfSpec::SDF_DECLARE_BASE_SPEC(SdfSpec)
```

[Одноимённые определения макроса](macros.md#macro-1768)

<a id="sym-780355"></a>

## SdfSpec::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/spec.h, строка 38 · prototype

```
SDF_API SdfSpec & SdfSpec::operator =(const SdfSpec & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-780356"></a>

## SdfSpec::~SdfSpec

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/spec.h, строка 41 · prototype

```
SDF_API SdfSpec::~SdfSpec()
```

Реализация для этой записи пока не установлена.

<a id="sym-780357"></a>

## SdfSpec::GetSchema

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/spec.h, строка 49 · prototype

```
SDF_API const SdfSchemaBase & SdfSpec::GetSchema() const
```

Реализация для этой записи пока не установлена.

<a id="sym-780358"></a>

## SdfSpec::GetSpecType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/spec.h, строка 54 · prototype

```
SDF_API SdfSpecType SdfSpec::GetSpecType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-780359"></a>

## SdfSpec::IsDormant

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/spec.h, строка 58 · prototype

```
SDF_API bool SdfSpec::IsDormant() const
```

Реализация для этой записи пока не установлена.

<a id="sym-780360"></a>

## SdfSpec::GetLayer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/spec.h, строка 62 · prototype

```
SDF_API SdfLayerHandle SdfSpec::GetLayer() const
```

Реализация для этой записи пока не установлена.

<a id="sym-780361"></a>

## SdfSpec::GetPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/spec.h, строка 66 · prototype

```
SDF_API SdfPath SdfSpec::GetPath() const
```

Реализация для этой записи пока не установлена.

<a id="sym-780362"></a>

## SdfSpec::PermissionToEdit

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/spec.h, строка 70 · prototype

```
SDF_API bool SdfSpec::PermissionToEdit() const
```

Реализация для этой записи пока не установлена.

<a id="sym-780363"></a>

## SdfSpec::ListInfoKeys

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/spec.h, строка 75 · prototype

```
SDF_API std::vector<TfToken> SdfSpec::ListInfoKeys() const
```

Реализация для этой записи пока не установлена.

<a id="sym-780364"></a>

## SdfSpec::GetMetaDataInfoKeys

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/spec.h, строка 86 · prototype

```
SDF_API std::vector<TfToken> SdfSpec::GetMetaDataInfoKeys() const
```

Реализация для этой записи пока не установлена.

<a id="sym-780365"></a>

## SdfSpec::GetMetaDataDisplayGroup

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/spec.h, строка 91 · prototype

```
SDF_API TfToken SdfSpec::GetMetaDataDisplayGroup(TfToken const & key) const
```

Реализация для этой записи пока не установлена.

<a id="sym-780366"></a>

## SdfSpec::GetInfo

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/spec.h, строка 98 · prototype

```
SDF_API VtValue SdfSpec::GetInfo(const TfToken & key) const
```

Реализация для этой записи пока не установлена.

<a id="sym-780367"></a>

## SdfSpec::SetInfo

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/spec.h, строка 108 · prototype

```
SDF_API void SdfSpec::SetInfo(const TfToken & key,const VtValue & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-780368"></a>

## SdfSpec::SetInfoDictionaryValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/spec.h, строка 113 · prototype

```
SDF_API void SdfSpec::SetInfoDictionaryValue(const TfToken & dictionaryKey,const TfToken & entryKey,const VtValue & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-780369"></a>

## SdfSpec::HasInfo

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/spec.h, строка 133 · prototype

```
SDF_API bool SdfSpec::HasInfo(const TfToken & key) const
```

Реализация для этой записи пока не установлена.

<a id="sym-780370"></a>

## SdfSpec::ClearInfo

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/spec.h, строка 144 · prototype

```
SDF_API void SdfSpec::ClearInfo(const TfToken & key)
```

Реализация для этой записи пока не установлена.

<a id="sym-780371"></a>

## SdfSpec::GetTypeForInfo

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/spec.h, строка 148 · prototype

```
SDF_API TfType SdfSpec::GetTypeForInfo(const TfToken & key) const
```

Реализация для этой записи пока не установлена.

<a id="sym-780372"></a>

## SdfSpec::GetFallbackForInfo

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/spec.h, строка 152 · prototype

```
SDF_API const VtValue & SdfSpec::GetFallbackForInfo(const TfToken & key) const
```

Реализация для этой записи пока не установлена.

<a id="sym-780373"></a>

## SdfSpec::WriteToStream

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/spec.h, строка 156 · prototype

```
SDF_API bool SdfSpec::WriteToStream(std::ostream &,size_t indent=0) const
```

Реализация для этой записи пока не установлена.

<a id="sym-780374"></a>

## SdfSpec::IsInert

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/spec.h, строка 167 · prototype

```
SDF_API bool SdfSpec::IsInert(bool ignoreChildren=false) const
```

Реализация для этой записи пока не установлена.

<a id="sym-780375"></a>

## SdfSpec::ListFields

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/spec.h, строка 176 · prototype

```
SDF_API std::vector<TfToken> SdfSpec::ListFields() const
```

Реализация для этой записи пока не установлена.

<a id="sym-780376"></a>

## SdfSpec::HasField

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/spec.h, строка 181 · prototype

```
SDF_API bool SdfSpec::HasField(const TfToken & name) const
```

Реализация для этой записи пока не установлена.

<a id="sym-780377"></a>

## SdfSpec::HasField

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/spec.h, строка 187 · function

```
bool SdfSpec::HasField(const TfToken & name,T * value) const
```

AST · строки 187–195

```
189 Если (!value)
190   Возвращает HasField(name)
193 Объявляет — SdfAbstractDataTypedValue<T> outValue(value);
194 Возвращает _HasField(name, &outValue)
```

<a id="sym-780378"></a>

## SdfSpec::GetField

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/spec.h, строка 199 · prototype

```
SDF_API VtValue SdfSpec::GetField(const TfToken & name) const
```

Реализация для этой записи пока не установлена.

<a id="sym-780379"></a>

## SdfSpec::GetFieldAs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/spec.h, строка 205 · function

```
T SdfSpec::GetFieldAs(const TfToken & name,const T & defaultValue=T ()) const
```

AST · строки 205–211

```
207 Объявляет — VtValue v = GetField(name);
208 Если (v.IsEmpty() || !v.IsHolding<T>())
209   Возвращает defaultValue
210 Возвращает v.UncheckedGet<T>()
```

<a id="sym-780380"></a>

## SdfSpec::SetField

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/spec.h, строка 215 · prototype

```
SDF_API bool SdfSpec::SetField(const TfToken & name,const VtValue & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-780381"></a>

## SdfSpec::SetField

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/spec.h, строка 219 · function

```
bool SdfSpec::SetField(const TfToken & name,const T & value)
```

AST · строки 219–222

```
221 Возвращает SetField(name, VtValue(value))
```

<a id="sym-780382"></a>

## SdfSpec::ClearField

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/spec.h, строка 226 · prototype

```
SDF_API bool SdfSpec::ClearField(const TfToken & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-780383"></a>

## SdfSpec::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/spec.h, строка 233 · prototype

```
SDF_API bool SdfSpec::operator ==(const SdfSpec & rhs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-780384"></a>

## SdfSpec::operator <

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/spec.h, строка 234 · prototype

```
SDF_API bool SdfSpec::operator <(const SdfSpec & rhs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-780385"></a>

## SdfSpec::_HasField

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/spec.h, строка 244 · prototype

```
SDF_API bool SdfSpec::_HasField(const TfToken & name,SdfAbstractDataValue * value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-780386"></a>

## SdfSpec::_MoveSpec

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/spec.h, строка 247 · prototype

```
bool SdfSpec::_MoveSpec(const SdfPath & oldPath,const SdfPath & newPath) const
```

Реализация для этой записи пока не установлена.

<a id="sym-780387"></a>

## SdfSpec::_DeleteSpec

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/spec.h, строка 248 · prototype

```
bool SdfSpec::_DeleteSpec(const SdfPath & path)
```

Реализация для этой записи пока не установлена.

<a id="sym-780388"></a>

## TfHashAppend

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/spec.h, строка 255 · function

```
void TfHashAppend(HashState & h,const SdfSpec & x)
```

AST · строки 255–257

```
256 Вызывает h.Append(x._id.get())
```

<a id="sym-780389"></a>

## hash_value

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/spec.h, строка 259 · function

```
size_t hash_value(const SdfSpec & x)
```

AST · строки 259–261

```
260 Возвращает TfHash()(x)
```

<a id="sym-780390"></a>

## SdfSpecTypeRegistration::RegisterSpecType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/specType.h, строка 44 · function

```
void SdfSpecTypeRegistration::RegisterSpecType(SdfSpecType specTypeEnum)
```

AST · строки 44–47

```
45 Вызывает _RegisterSpecType( typeid(SpecType), specTypeEnum, typeid(SchemaType))
```

<a id="sym-780391"></a>

## SdfSpecTypeRegistration::RegisterAbstractSpecType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/specType.h, строка 51 · function

```
void SdfSpecTypeRegistration::RegisterAbstractSpecType()
```

AST · строки 51–54

```
52 Вызывает _RegisterSpecType( typeid(SpecType), SdfSpecTypeUnknown, typeid(SchemaType))
```

<a id="sym-780392"></a>

## SdfSpecTypeRegistration::_RegisterSpecType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/specType.h, строка 58 · prototype

```
SDF_API void SdfSpecTypeRegistration::_RegisterSpecType(const std::type_info & specCPPType,SdfSpecType specEnumType,const std::type_info & schemaType)
```

Реализация для этой записи пока не установлена.

<a id="sym-780393"></a>

## Sdf_SpecType::Cast

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/specType.h, строка 71 · prototype

```
TfType Sdf_SpecType::Cast(const SdfSpec & spec,const std::type_info & to)
```

Комментарий исходника

```
If \p spec can be represented by the C++ spec class \p to, returns
the TfType for \p to. This includes verifying that \p spec's schema
matches the schema associated with \p to.
```

<a id="sym-780394"></a>

## Sdf_SpecType::CanCast

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/specType.h, строка 76 · prototype

```
bool Sdf_SpecType::CanCast(const SdfSpec & spec,const std::type_info & to)
```

Комментарий исходника

```
Returns whether the \p spec can be represented by the C++ spec
class \p to. This includes verifying that \p spec's schema matches
the schema associated with \p to.
```

<a id="sym-780395"></a>

## Sdf_SpecType::CanCast

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/specType.h, строка 80 · prototype

```
bool Sdf_SpecType::CanCast(SdfSpecType from,const std::type_info & to)
```

Комментарий исходника

```
Returns whether a spec with spec type \p from can be represented by
the C++ spec class \p to, regardless of schema.
```

<a id="sym-780396"></a>

## Sdf_ParseValueFromString

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/textParserUtils.h, строка 23 · prototype

```
SDF_API VtValue Sdf_ParseValueFromString(const std::string & input,const SdfValueTypeName & expectedSdfType)
```

Реализация для этой записи пока не установлена.

<a id="sym-780397"></a>

## Sdf_QuoteString

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/textParserUtils.h, строка 30 · prototype

```
SDF_API std::string Sdf_QuoteString(const std::string & input)
```

Реализация для этой записи пока не установлена.

<a id="sym-780398"></a>

## Sdf_QuoteAssetPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/textParserUtils.h, строка 36 · prototype

```
SDF_API std::string Sdf_QuoteAssetPath(const std::string & path)
```

Реализация для этой записи пока не установлена.

<a id="sym-780399"></a>

## SdfTimeCode::SdfTimeCode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/timeCode.h, строка 38 · function

```
SdfTimeCode::SdfTimeCode(double time=0.0)
```

AST · строки 38–38

```
38 Инициализирует — : _time(time)
38 Пустое тело функции.
```

<a id="sym-780400"></a>

## SdfTimeCode::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/timeCode.h, строка 45 · function

```
bool SdfTimeCode::operator ==(const SdfTimeCode & rhs) const
```

Результат определяет оператор == для левого операнда _time и правого операнда rhs._time.

AST · строки 45–46

```
46 Возвращает _time == rhs._time
```

<a id="sym-780401"></a>

## SdfTimeCode::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/timeCode.h, строка 47 · function

```
bool SdfTimeCode::operator !=(const SdfTimeCode & rhs) const
```

Результат определяет оператор != для левого операнда _time и правого операнда rhs._time.

AST · строки 47–48

```
48 Возвращает _time != rhs._time
```

<a id="sym-780402"></a>

## SdfTimeCode::operator <

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/timeCode.h, строка 49 · function

```
bool SdfTimeCode::operator <(const SdfTimeCode & rhs) const
```

Результат определяет оператор < для левого операнда _time и правого операнда rhs._time.

AST · строки 49–50

```
50 Возвращает _time < rhs._time
```

<a id="sym-780403"></a>

## SdfTimeCode::operator >

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/timeCode.h, строка 51 · function

```
bool SdfTimeCode::operator >(const SdfTimeCode & rhs) const
```

Результат определяет оператор > для левого операнда _time и правого операнда rhs._time.

AST · строки 51–52

```
52 Возвращает _time > rhs._time
```

<a id="sym-780404"></a>

## SdfTimeCode::operator <=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/timeCode.h, строка 53 · function

```
bool SdfTimeCode::operator <=(const SdfTimeCode & rhs) const
```

Результат определяет оператор <= для левого операнда _time и правого операнда rhs._time.

AST · строки 53–54

```
54 Возвращает _time <= rhs._time
```

<a id="sym-780405"></a>

## SdfTimeCode::operator >=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/timeCode.h, строка 55 · function

```
bool SdfTimeCode::operator >=(const SdfTimeCode & rhs) const
```

Результат определяет оператор >= для левого операнда _time и правого операнда rhs._time.

AST · строки 55–56

```
56 Возвращает _time >= rhs._time
```

<a id="sym-780406"></a>

## SdfTimeCode::operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/timeCode.h, строка 58 · function

```
SdfTimeCode SdfTimeCode::operator *(const SdfTimeCode & rhs) const
```

Возвращает результат SdfTimeCode с аргументами _time * rhs._time. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–59

```
59 Возвращает SdfTimeCode(_time * rhs._time)
```

<a id="sym-780407"></a>

## SdfTimeCode::operator /

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/timeCode.h, строка 60 · function

```
SdfTimeCode SdfTimeCode::operator /(const SdfTimeCode & rhs) const
```

Возвращает результат SdfTimeCode с аргументами _time / rhs._time. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–61

```
61 Возвращает SdfTimeCode(_time / rhs._time)
```

<a id="sym-780408"></a>

## SdfTimeCode::operator +

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/timeCode.h, строка 62 · function

```
SdfTimeCode SdfTimeCode::operator +(const SdfTimeCode & rhs) const
```

Возвращает результат SdfTimeCode с аргументами _time + rhs._time. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–63

```
63 Возвращает SdfTimeCode(_time + rhs._time)
```

<a id="sym-780409"></a>

## SdfTimeCode::operator -

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/timeCode.h, строка 64 · function

```
SdfTimeCode SdfTimeCode::operator -(const SdfTimeCode & rhs) const
```

Возвращает результат SdfTimeCode с аргументами _time - rhs._time. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–65

```
65 Возвращает SdfTimeCode(_time - rhs._time)
```

<a id="sym-780410"></a>

## SdfTimeCode::operator double

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/timeCode.h, строка 68 · function

```
SdfTimeCode::operator double() const
```

Границы Ctags · строки 68–68

```
68 Возвращает _time
```

<a id="sym-780411"></a>

## SdfTimeCode::GetHash

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/timeCode.h, строка 71 · function

```
size_t SdfTimeCode::GetHash() const
```

AST · строки 71–73

```
72 Возвращает std::hash<double>()(_time)
```

<a id="sym-780412"></a>

## SdfTimeCode::Hash::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/timeCode.h, строка 78 · function

```
size_t SdfTimeCode::Hash::operator ()(const SdfTimeCode & ap) const
```

Возвращает результат ap.GetHash без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–80

```
79 Возвращает ap.GetHash()
```

<a id="sym-780413"></a>

## hash_value

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/timeCode.h, строка 83 · function

```
size_t hash_value(const SdfTimeCode & ap)
```

Возвращает результат ap.GetHash без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–83

```
83 Возвращает ap.GetHash()
```

<a id="sym-780414"></a>

## SdfTimeCode::GetValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/timeCode.h, строка 91 · function

```
double SdfTimeCode::GetValue() const
```

AST · строки 91–93

```
92 Возвращает _time
```

<a id="sym-780415"></a>

## swap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/timeCode.h, строка 98 · function

```
void swap(SdfTimeCode & lhs,SdfTimeCode & rhs)
```

Передаёт управление std::swap с аргументами lhs._time, rhs._time. Сам вызов записан как отдельная инструкция.

AST · строки 98–100

```
99 Вызывает std::swap(lhs._time, rhs._time)
```

<a id="sym-780416"></a>

## VT_VALUE_TYPE_CAN_TRANSFORM

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/timeCode.h, строка 106 · prototype

```
VT_VALUE_TYPE_CAN_TRANSFORM(SdfTimeCode)
```

[Одноимённые определения макроса](macros.md#macro-2029)

Комментарий исходника

```
SdfTimeCode supports value transformations.
```

<a id="sym-780417"></a>

## operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/timeCode.h, строка 113 · function

```
SdfTimeCode operator *(double time,const SdfTimeCode & timeCode)
```

AST · строки 113–114

```
114 Возвращает SdfTimeCode(time) * timeCode
```

<a id="sym-780418"></a>

## operator /

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/timeCode.h, строка 117 · function

```
SdfTimeCode operator /(double time,const SdfTimeCode & timeCode)
```

AST · строки 117–118

```
118 Возвращает SdfTimeCode(time) / timeCode
```

<a id="sym-780419"></a>

## operator +

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/timeCode.h, строка 121 · function

```
SdfTimeCode operator +(double time,const SdfTimeCode & timeCode)
```

AST · строки 121–122

```
122 Возвращает SdfTimeCode(time) + timeCode
```

<a id="sym-780420"></a>

## operator -

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/timeCode.h, строка 125 · function

```
SdfTimeCode operator -(double time,const SdfTimeCode & timeCode)
```

AST · строки 125–126

```
126 Возвращает SdfTimeCode(time) - timeCode
```

<a id="sym-780421"></a>

## operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/timeCode.h, строка 129 · function

```
bool operator ==(double time,const SdfTimeCode & timeCode)
```

AST · строки 129–130

```
130 Возвращает SdfTimeCode(time) == timeCode
```

<a id="sym-780422"></a>

## operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/timeCode.h, строка 133 · function

```
bool operator !=(double time,const SdfTimeCode & timeCode)
```

AST · строки 133–134

```
134 Возвращает SdfTimeCode(time) != timeCode
```

<a id="sym-780423"></a>

## operator <

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/timeCode.h, строка 137 · function

```
bool operator <(double time,const SdfTimeCode & timeCode)
```

AST · строки 137–138

```
138 Возвращает SdfTimeCode(time) < timeCode
```

<a id="sym-780424"></a>

## operator >

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/timeCode.h, строка 141 · function

```
bool operator >(double time,const SdfTimeCode & timeCode)
```

AST · строки 141–142

```
142 Возвращает SdfTimeCode(time) > timeCode
```

<a id="sym-780425"></a>

## operator <=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/timeCode.h, строка 145 · function

```
bool operator <=(double time,const SdfTimeCode & timeCode)
```

AST · строки 145–146

```
146 Возвращает SdfTimeCode(time) <= timeCode
```

<a id="sym-780426"></a>

## operator >=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/timeCode.h, строка 149 · function

```
bool operator >=(double time,const SdfTimeCode & timeCode)
```

AST · строки 149–150

```
150 Возвращает SdfTimeCode(time) >= timeCode
```

<a id="sym-780427"></a>

## operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/timeCode.h, строка 153 · prototype

```
SDF_API std::ostream & operator <<(std::ostream & out,const SdfTimeCode & ap)
```

Комментарий исходника

```
Stream insertion operator for the string representation of this time code.
```

<a id="sym-780428"></a>

## TF_DECLARE_PUBLIC_TOKENS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/tokens.h, строка 20 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_DECLARE_PUBLIC_TOKENS(SdfTokens,SDF_API,SDF_TOKENS)
```

[Одноимённые определения макроса](macros.md#macro-1864)

<a id="sym-780429"></a>

## TF_DECLARE_PUBLIC_TOKENS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/tokens.h, строка 51 · prototype

```
TF_DECLARE_PUBLIC_TOKENS(SdfPathTokens,SDF_API,SDF_PATH_TOKENS)
```

[Одноимённые определения макроса](macros.md#macro-1864)

<a id="sym-780430"></a>

## TF_DECLARE_PUBLIC_TOKENS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/tokens.h, строка 61 · prototype

```
TF_DECLARE_PUBLIC_TOKENS(SdfMetadataDisplayGroupTokens,SDF_API,SDF_METADATA_DISPLAYGROUP_TOKENS)
```

[Одноимённые определения макроса](macros.md#macro-1864)

<a id="sym-780431"></a>

## SdfIsDefiningSpecifier

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/types.h, строка 113 · function

```
bool SdfIsDefiningSpecifier(SdfSpecifier spec)
```

AST · строки 113–116

```
115 Возвращает (spec != SdfSpecifierOver)
```

<a id="sym-780432"></a>

## VT_VALUE_TYPE_CAN_TRANSFORM

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/types.h, строка 281 · prototype

```
VT_VALUE_TYPE_CAN_TRANSFORM(SdfTimeSampleMap)
```

[Одноимённые определения макроса](macros.md#macro-2029)

<a id="sym-780433"></a>

## VT_VALUE_TYPE_CAN_COMPOSE

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/types.h, строка 282 · prototype

```
VT_VALUE_TYPE_CAN_COMPOSE(SdfTimeSampleMap)
```

[Одноимённые определения макроса](macros.md#macro-2028)

<a id="sym-780434"></a>

## SdfComposeTimeSampleMaps

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/types.h, строка 290 · prototype

```
SDF_API SdfTimeSampleMap SdfComposeTimeSampleMaps(SdfTimeSampleMap const & strong,SdfTimeSampleMap const & weak)
```

Реализация для этой записи пока не установлена.

<a id="sym-780435"></a>

## SdfDefaultUnit

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/types.h, строка 294 · prototype

```
SDF_API TfEnum SdfDefaultUnit(TfToken const & typeName)
```

Комментарий исходника

```
Gets the show default unit for the given /a typeName.
```

<a id="sym-780436"></a>

## SdfDefaultUnit

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/types.h, строка 297 · prototype

```
SDF_API const TfEnum & SdfDefaultUnit(const TfEnum & unit)
```

Комментарий исходника

```
Gets the show default unit for the given /a unit.
```

<a id="sym-780437"></a>

## SdfUnitCategory

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/types.h, строка 300 · prototype

```
SDF_API const std::string & SdfUnitCategory(const TfEnum & unit)
```

Комментарий исходника

```
Gets the unit category for a given /a unit.
```

<a id="sym-780438"></a>

## SdfConvertUnit

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/types.h, строка 304 · prototype

```
SDF_API double SdfConvertUnit(const TfEnum & fromUnit,const TfEnum & toUnit)
```

Комментарий исходника

```
Converts from one unit of measure to another. The \a fromUnit and \a toUnit
units must be of the same type (for example, both of type SdfLengthUnit).
```

<a id="sym-780439"></a>

## SdfGetNameForUnit

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/types.h, строка 307 · prototype

```
SDF_API const std::string & SdfGetNameForUnit(const TfEnum & unit)
```

Комментарий исходника

```
Gets the name for a given /a unit.
```

<a id="sym-780440"></a>

## SdfGetUnitFromName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/types.h, строка 310 · prototype

```
SDF_API const TfEnum & SdfGetUnitFromName(const std::string & name)
```

Комментарий исходника

```
Gets a unit for the given /a name
```

<a id="sym-780441"></a>

## SdfValueHasValidType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/types.h, строка 313 · prototype

```
SDF_API bool SdfValueHasValidType(VtValue const & value)
```

Комментарий исходника

```
Given a value, returns if there is a valid corresponding valueType.
```

<a id="sym-780442"></a>

## SdfGetTypeForValueTypeName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/types.h, строка 317 · prototype

```
SDF_API TfType SdfGetTypeForValueTypeName(TfToken const & name)
```

Комментарий исходника

```
Given an sdf valueType name, produce TfType if the type name specifies a
valid sdf value type.
```

<a id="sym-780443"></a>

## SdfGetValueTypeNameForValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/types.h, строка 322 · prototype

```
SDF_API SdfValueTypeName SdfGetValueTypeNameForValue(VtValue const & value)
```

Комментарий исходника

```
Given a value, produce the sdf valueType name.  If you provide a value that
does not return true for SdfValueHasValidType, the return value is
unspecified.
```

<a id="sym-780444"></a>

## SdfGetRoleNameForValueTypeName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/types.h, строка 326 · prototype

```
SDF_API TfToken SdfGetRoleNameForValueTypeName(TfToken const & typeName)
```

Комментарий исходника

```
Return role name for \p typeName.  Return empty token if \p typeName has no
associated role name.
```

<a id="sym-780445"></a>

## SdfConvertToValidMetadataDictionary

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/types.h, строка 434 · prototype

```
SDF_API bool SdfConvertToValidMetadataDictionary(VtDictionary * dict,std::string * errMsg)
```

Реализация для этой записи пока не установлена.

<a id="sym-780446"></a>

## TF_DECLARE_PUBLIC_TOKENS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/types.h, строка 449 · prototype

```
TF_DECLARE_PUBLIC_TOKENS(SdfValueRoleNames,SDF_API,SDF_VALUE_ROLE_NAME_TOKENS)
```

[Одноимённые определения макроса](macros.md#macro-1864)

<a id="sym-780447"></a>

## SDF_DECLARE_HANDLES

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/types.h, строка 451 · prototype

```
SDF_DECLARE_HANDLES(SdfLayer)
```

[Одноимённые определения макроса](macros.md#macro-1769)

<a id="sym-780448"></a>

## SDF_DECLARE_HANDLES

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/types.h, строка 453 · prototype

```
SDF_DECLARE_HANDLES(SdfAttributeSpec)
```

[Одноимённые определения макроса](macros.md#macro-1769)

<a id="sym-780449"></a>

## SDF_DECLARE_HANDLES

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/types.h, строка 454 · prototype

```
SDF_DECLARE_HANDLES(SdfPrimSpec)
```

[Одноимённые определения макроса](macros.md#macro-1769)

<a id="sym-780450"></a>

## SDF_DECLARE_HANDLES

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/types.h, строка 455 · prototype

```
SDF_DECLARE_HANDLES(SdfPropertySpec)
```

[Одноимённые определения макроса](macros.md#macro-1769)

<a id="sym-780451"></a>

## SDF_DECLARE_HANDLES

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/types.h, строка 456 · prototype

```
SDF_DECLARE_HANDLES(SdfSpec)
```

[Одноимённые определения макроса](macros.md#macro-1769)

<a id="sym-780452"></a>

## SDF_DECLARE_HANDLES

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/types.h, строка 457 · prototype

```
SDF_DECLARE_HANDLES(SdfRelationshipSpec)
```

[Одноимённые определения макроса](macros.md#macro-1769)

<a id="sym-780453"></a>

## SDF_DECLARE_HANDLES

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/types.h, строка 458 · prototype

```
SDF_DECLARE_HANDLES(SdfVariantSetSpec)
```

[Одноимённые определения макроса](macros.md#macro-1769)

<a id="sym-780454"></a>

## SDF_DECLARE_HANDLES

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/types.h, строка 459 · prototype

```
SDF_DECLARE_HANDLES(SdfVariantSpec)
```

[Одноимённые определения макроса](macros.md#macro-1769)

<a id="sym-780455"></a>

## operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/types.h, строка 466 · prototype

```
SDF_API std::ostream & operator <<(std::ostream & out,const SdfSpecifier & spec)
```

Реализация для этой записи пока не установлена.

<a id="sym-780456"></a>

## operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/types.h, строка 470 · prototype

```
SDF_API std::ostream & operator <<(std::ostream & out,const SdfRelocatesMap & reloMap)
```

Реализация для этой записи пока не установлена.

<a id="sym-780457"></a>

## operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/types.h, строка 475 · prototype

```
SDF_API std::ostream & operator <<(std::ostream & out,const SdfRelocates & relocates)
```

Реализация для этой записи пока не установлена.

<a id="sym-780458"></a>

## operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/types.h, строка 480 · prototype

```
SDF_API std::ostream & operator <<(std::ostream & out,const SdfTimeSampleMap & sampleMap)
```

Реализация для этой записи пока не установлена.

<a id="sym-780459"></a>

## VtStreamOut

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/types.h, строка 484 · prototype

```
SDF_API std::ostream & VtStreamOut(const SdfVariantSelectionMap &,std::ostream &)
```

Реализация для этой записи пока не установлена.

<a id="sym-780460"></a>

## SdfUnregisteredValue::SdfUnregisteredValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/types.h, строка 498 · prototype

```
SDF_API SdfUnregisteredValue::SdfUnregisteredValue()
```

Комментарий исходника

```
Wraps an empty VtValue
```

<a id="sym-780461"></a>

## SdfUnregisteredValue::SdfUnregisteredValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/types.h, строка 501 · prototype

```
SDF_API SdfUnregisteredValue::SdfUnregisteredValue(const std::string & value)
```

Комментарий исходника

```
Wraps a std::string
```

<a id="sym-780462"></a>

## SdfUnregisteredValue::SdfUnregisteredValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/types.h, строка 504 · prototype

```
SDF_API SdfUnregisteredValue::SdfUnregisteredValue(const VtDictionary & value)
```

Комментарий исходника

```
Wraps a VtDictionary
```

<a id="sym-780463"></a>

## SdfUnregisteredValue::SdfUnregisteredValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/types.h, строка 507 · prototype

```
SDF_API SdfUnregisteredValue::SdfUnregisteredValue(const SdfUnregisteredValueListOp & value)
```

Комментарий исходника

```
Wraps a SdfUnregisteredValueListOp
```

<a id="sym-780464"></a>

## SdfUnregisteredValue::GetValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/types.h, строка 510 · function

```
const VtValue & SdfUnregisteredValue::GetValue() const
```

Границы Ctags · строки 510–512

```
511 Возвращает _value
```

<a id="sym-780465"></a>

## hash_value

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/types.h, строка 515 · function

```
size_t hash_value(const SdfUnregisteredValue & uv)
```

Возвращает результат uv._value.GetHash без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 515–517

```
516 Возвращает uv._value.GetHash()
```

<a id="sym-780466"></a>

## SdfUnregisteredValue::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/types.h, строка 520 · prototype

```
SDF_API bool SdfUnregisteredValue::operator ==(const SdfUnregisteredValue & other) const
```

Комментарий исходника

```
Returns true if the wrapped VtValues are equal
```

<a id="sym-780467"></a>

## SdfUnregisteredValue::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/types.h, строка 523 · prototype

```
SDF_API bool SdfUnregisteredValue::operator !=(const SdfUnregisteredValue & other) const
```

Комментарий исходника

```
Returns true if the wrapped VtValues are not equal
```

<a id="sym-780468"></a>

## operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/types.h, строка 530 · prototype

```
SDF_API std::ostream & operator <<(std::ostream & out,const SdfUnregisteredValue & value)
```

Комментарий исходника

```
Writes the string representation of \c SdfUnregisteredValue to \a out.
```

<a id="sym-780469"></a>

## Sdf_ValueTypeNamesType::Sdf_ValueTypeNamesType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/types.h, строка 533 · prototype

```
Sdf_ValueTypeNamesType::Sdf_ValueTypeNamesType(const Sdf_ValueTypeNamesType &)
```

Явное объявление · строки 533–533

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-780470"></a>

## Sdf_ValueTypeNamesType::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/types.h, строка 534 · prototype

```
Sdf_ValueTypeNamesType & Sdf_ValueTypeNamesType::operator =(const Sdf_ValueTypeNamesType &)
```

Явное объявление · строки 534–534

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-780471"></a>

## Sdf_ValueTypeNamesType::~Sdf_ValueTypeNamesType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/types.h, строка 578 · prototype

```
SDF_API Sdf_ValueTypeNamesType::~Sdf_ValueTypeNamesType()
```

Реализация для этой записи пока не установлена.

<a id="sym-780472"></a>

## Sdf_ValueTypeNamesType::_Init::New

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/types.h, строка 580 · prototype

```
SDF_API const Sdf_ValueTypeNamesType * Sdf_ValueTypeNamesType::_Init::New()
```

Реализация для этой записи пока не установлена.

<a id="sym-780473"></a>

## Sdf_ValueTypeNamesType::GetSerializationName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/types.h, строка 584 · prototype

```
TfToken Sdf_ValueTypeNamesType::GetSerializationName(const SdfValueTypeName &) const
```

Комментарий исходника

```
For Pixar internal backwards compatibility.
```

<a id="sym-780474"></a>

## Sdf_ValueTypeNamesType::GetSerializationName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/types.h, строка 585 · prototype

```
TfToken Sdf_ValueTypeNamesType::GetSerializationName(const VtValue &) const
```

Реализация для этой записи пока не установлена.

<a id="sym-780475"></a>

## Sdf_ValueTypeNamesType::GetSerializationName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/types.h, строка 586 · prototype

```
TfToken Sdf_ValueTypeNamesType::GetSerializationName(const TfToken &) const
```

Реализация для этой записи пока не установлена.

<a id="sym-780476"></a>

## Sdf_ValueTypeNamesType::Sdf_ValueTypeNamesType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/types.h, строка 590 · prototype

```
Sdf_ValueTypeNamesType::Sdf_ValueTypeNamesType()
```

Реализация для этой записи пока не установлена.

<a id="sym-780477"></a>

## SdfValueBlock::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/types.h, строка 611 · function

```
bool SdfValueBlock::operator ==(const SdfValueBlock & block) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 611–611

```
611 Возвращает true
```

<a id="sym-780478"></a>

## SdfValueBlock::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/types.h, строка 612 · function

```
bool SdfValueBlock::operator !=(const SdfValueBlock & block) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 612–612

```
612 Возвращает false
```

<a id="sym-780479"></a>

## hash_value

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/types.h, строка 615 · function

```
size_t hash_value(const SdfValueBlock & block)
```

AST · строки 615–615

```
615 Возвращает 0
```

<a id="sym-780480"></a>

## operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/types.h, строка 619 · prototype

```
SDF_API std::ostream & operator <<(std::ostream &,SdfValueBlock const &)
```

Комментарий исходника

```
Write out the string representation of a block.
```

<a id="sym-780481"></a>

## SdfAnimationBlock::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/types.h, строка 626 · function

```
bool SdfAnimationBlock::operator ==(const SdfAnimationBlock & block) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 626–626

```
626 Возвращает true
```

<a id="sym-780482"></a>

## SdfAnimationBlock::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/types.h, строка 627 · function

```
bool SdfAnimationBlock::operator !=(const SdfAnimationBlock & block) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 627–627

```
627 Возвращает false
```

<a id="sym-780483"></a>

## hash_value

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/types.h, строка 630 · function

```
size_t hash_value(const SdfAnimationBlock & block)
```

AST · строки 630–630

```
630 Возвращает 0
```

<a id="sym-780484"></a>

## operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/types.h, строка 634 · prototype

```
SDF_API std::ostream & operator <<(std::ostream &,SdfAnimationBlock const &)
```

Комментарий исходника

```
Write out the string representation of an animation block.
```

<a id="sym-780485"></a>

## SdfHumanReadableValue::SdfHumanReadableValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/types.h, строка 640 · prototype

```
SdfHumanReadableValue::SdfHumanReadableValue()
```

Явное объявление · строки 640–640

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-780486"></a>

## SdfHumanReadableValue::SdfHumanReadableValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/types.h, строка 641 · function

```
SdfHumanReadableValue::SdfHumanReadableValue(std::string const & text)
```

AST · строки 641–641

```
641 Инициализирует — : _text(text)
641 Пустое тело функции.
```

<a id="sym-780487"></a>

## SdfHumanReadableValue::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/types.h, строка 643 · function

```
bool SdfHumanReadableValue::operator ==(SdfHumanReadableValue const & other) const
```

AST · строки 643–645

```
644 Возвращает GetText() == other.GetText()
```

<a id="sym-780488"></a>

## SdfHumanReadableValue::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/types.h, строка 646 · function

```
bool SdfHumanReadableValue::operator !=(SdfHumanReadableValue const & other) const
```

AST · строки 646–648

```
647 Возвращает !(*this == other)
```

<a id="sym-780489"></a>

## SdfHumanReadableValue::GetText

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/types.h, строка 650 · function

```
std::string const & SdfHumanReadableValue::GetText() const
```

Границы Ctags · строки 650–650

```
650 Возвращает _text
```

<a id="sym-780490"></a>

## operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/types.h, строка 656 · prototype

```
SDF_API std::ostream & operator <<(std::ostream & out,const SdfHumanReadableValue & hrval)
```

Реализация для этой записи пока не установлена.

<a id="sym-780491"></a>

## hash_value

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/types.h, строка 659 · prototype

```
SDF_API size_t hash_value(const SdfHumanReadableValue & hrval)
```

Реализация для этой записи пока не установлена.

<a id="sym-780492"></a>

## TF_DECLARE_WEAK_AND_REF_PTRS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/usdFileFormat.h, строка 19 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_DECLARE_WEAK_AND_REF_PTRS(SdfUsdFileFormat)
```

[Одноимённые определения макроса](macros.md#macro-1866)

<a id="sym-780493"></a>

## TF_DECLARE_PUBLIC_TOKENS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/usdFileFormat.h, строка 27 · prototype

```
TF_DECLARE_PUBLIC_TOKENS(SdfUsdFileFormatTokens,SDF_API,SDF_USD_FILE_FORMAT_TOKENS)
```

[Одноимённые определения макроса](macros.md#macro-1864)

<a id="sym-780494"></a>

## SdfUsdFileFormat::InitData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/usdFileFormat.h, строка 50 · prototype

```
SDF_API SdfAbstractDataRefPtr SdfUsdFileFormat::InitData(const FileFormatArguments & args) const
```

Реализация для этой записи пока не установлена.

<a id="sym-780495"></a>

## SdfUsdFileFormat::CanRead

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/usdFileFormat.h, строка 53 · prototype

```
SDF_API bool SdfUsdFileFormat::CanRead(const std::string & file) const
```

Реализация для этой записи пока не установлена.

<a id="sym-780496"></a>

## SdfUsdFileFormat::Read

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/usdFileFormat.h, строка 56 · prototype

```
SDF_API bool SdfUsdFileFormat::Read(SdfLayer * layer,const std::string & resolvedPath,bool metadataOnly) const
```

Реализация для этой записи пока не установлена.

<a id="sym-780497"></a>

## SdfUsdFileFormat::WriteToFile

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/usdFileFormat.h, строка 62 · prototype

```
SDF_API bool SdfUsdFileFormat::WriteToFile(const SdfLayer & layer,const std::string & filePath,const std::string & comment=std::string (),const FileFormatArguments & args=FileFormatArguments ()) const
```

Реализация для этой записи пока не установлена.

<a id="sym-780498"></a>

## SdfUsdFileFormat::SaveToFile

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/usdFileFormat.h, строка 69 · prototype

```
SDF_API bool SdfUsdFileFormat::SaveToFile(const SdfLayer & layer,const std::string & filePath,const std::string & comment=std::string (),const FileFormatArguments & args=FileFormatArguments ()) const
```

Реализация для этой записи пока не установлена.

<a id="sym-780499"></a>

## SdfUsdFileFormat::ReadFromString

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/usdFileFormat.h, строка 76 · prototype

```
SDF_API bool SdfUsdFileFormat::ReadFromString(SdfLayer * layer,const std::string & str) const
```

Реализация для этой записи пока не установлена.

<a id="sym-780500"></a>

## SdfUsdFileFormat::WriteToString

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/usdFileFormat.h, строка 81 · prototype

```
SDF_API bool SdfUsdFileFormat::WriteToString(const SdfLayer & layer,std::string * str,const std::string & comment=std::string ()) const
```

Реализация для этой записи пока не установлена.

<a id="sym-780501"></a>

## SdfUsdFileFormat::WriteToStream

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/usdFileFormat.h, строка 87 · prototype

```
SDF_API bool SdfUsdFileFormat::WriteToStream(const SdfSpecHandle & spec,std::ostream & out,size_t indent) const
```

Реализация для этой записи пока не установлена.

<a id="sym-780502"></a>

## SdfUsdFileFormat::GetUnderlyingFormatForLayer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/usdFileFormat.h, строка 98 · prototype

```
SDF_API TfToken SdfUsdFileFormat::GetUnderlyingFormatForLayer(const SdfLayer & layer)
```

Реализация для этой записи пока не установлена.

<a id="sym-780503"></a>

## SdfUsdFileFormat::_InitDetachedData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/usdFileFormat.h, строка 103 · prototype

```
SdfAbstractDataRefPtr SdfUsdFileFormat::_InitDetachedData(const FileFormatArguments & args) const
```

Реализация для этой записи пока не установлена.

<a id="sym-780504"></a>

## SdfUsdFileFormat::_ReadDetached

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/usdFileFormat.h, строка 106 · prototype

```
bool SdfUsdFileFormat::_ReadDetached(SdfLayer * layer,const std::string & resolvedPath,bool metadataOnly) const
```

Реализация для этой записи пока не установлена.

<a id="sym-780505"></a>

## SdfUsdFileFormat::SdfUsdFileFormat

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/usdFileFormat.h, строка 112 · prototype

```
SdfUsdFileFormat::SdfUsdFileFormat()
```

Реализация для этой записи пока не установлена.

<a id="sym-780506"></a>

## SdfUsdFileFormat::~SdfUsdFileFormat

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/usdFileFormat.h, строка 113 · prototype

```
SdfUsdFileFormat::~SdfUsdFileFormat()
```

Реализация для этой записи пока не установлена.

<a id="sym-780507"></a>

## SdfUsdFileFormat::_GetUnderlyingFileFormatForLayer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/usdFileFormat.h, строка 116 · prototype

```
SdfFileFormatConstPtr SdfUsdFileFormat::_GetUnderlyingFileFormatForLayer(const SdfLayer & layer)
```

Реализация для этой записи пока не установлена.

<a id="sym-780508"></a>

## SdfUsdFileFormat::_ReadHelper

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/usdFileFormat.h, строка 119 · prototype

```
bool SdfUsdFileFormat::_ReadHelper(SdfLayer * layer,const std::string & resolvedPath,bool metadataOnly) const
```

Реализация для этой записи пока не установлена.

<a id="sym-780509"></a>

## TF_DECLARE_WEAK_AND_REF_PTRS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/usdaData.h, строка 17 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_DECLARE_WEAK_AND_REF_PTRS(SdfUsdaData)
```

[Одноимённые определения макроса](macros.md#macro-1866)

<a id="sym-780510"></a>

## SdfUsdaData::SdfUsdaData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/usdaData.h, строка 27 · prototype

```
SDF_API SdfUsdaData::SdfUsdaData()
```

Реализация для этой записи пока не установлена.

<a id="sym-780511"></a>

## SdfUsdaData::~SdfUsdaData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/usdaData.h, строка 30 · prototype

```
SDF_API SdfUsdaData::~SdfUsdaData()
```

Реализация для этой записи пока не установлена.

<a id="sym-780512"></a>

## SdfUsdaData::CanRead

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/usdaData.h, строка 34 · prototype

```
SDF_API bool SdfUsdaData::CanRead(const std::string & assetPath)
```

Реализация для этой записи пока не установлена.

<a id="sym-780513"></a>

## SdfUsdaData::CanRead

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/usdaData.h, строка 38 · prototype

```
SDF_API bool SdfUsdaData::CanRead(const std::string & assetPath,const std::shared_ptr<ArAsset> & asset)
```

Реализация для этой записи пока не установлена.

<a id="sym-780514"></a>

## SdfUsdaData::ValidateLayerVersionString

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/usdaData.h, строка 49 · prototype

```
SDF_API SdfFileVersion SdfUsdaData::ValidateLayerVersionString(const std::string & versionStr,std::string * reason)
```

Реализация для этой записи пока не установлена.

<a id="sym-780515"></a>

## SdfUsdaData::GetLayerVersion

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/usdaData.h, строка 55 · function

```
SDF_API SdfFileVersion SdfUsdaData::GetLayerVersion() const
```

AST · строки 55–58

```
57 Возвращает _layerVersion
```

<a id="sym-780516"></a>

## SdfUsdaData::SetLayerVersion

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/usdaData.h, строка 63 · prototype

```
SDF_API void SdfUsdaData::SetLayerVersion(const SdfFileVersion & version)
```

Реализация для этой записи пока не установлена.

<a id="sym-780517"></a>

## TF_DECLARE_PUBLIC_TOKENS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/usdaFileFormat.h, строка 31 · prototype

```
TF_DECLARE_PUBLIC_TOKENS(SdfUsdaFileFormatTokens,SDF_API,SDF_USDA_FILE_FORMAT_TOKENS)
```

[Одноимённые определения макроса](macros.md#macro-1864)

<a id="sym-780518"></a>

## TF_DECLARE_WEAK_AND_REF_PTRS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/usdaFileFormat.h, строка 33 · prototype

```
TF_DECLARE_WEAK_AND_REF_PTRS(SdfUsdaFileFormat)
```

[Одноимённые определения макроса](macros.md#macro-1866)

<a id="sym-780519"></a>

## SDF_DECLARE_HANDLES

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/usdaFileFormat.h, строка 35 · prototype

```
SDF_DECLARE_HANDLES(SdfSpec)
```

[Одноимённые определения макроса](macros.md#macro-1769)

<a id="sym-780520"></a>

## SdfUsdaFileFormat::InitData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/usdaFileFormat.h, строка 57 · prototype

```
SDF_API SdfAbstractDataRefPtr SdfUsdaFileFormat::InitData(const FileFormatArguments & args) const
```

Реализация для этой записи пока не установлена.

<a id="sym-780521"></a>

## SdfUsdaFileFormat::CanRead

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/usdaFileFormat.h, строка 61 · prototype

```
SDF_API bool SdfUsdaFileFormat::CanRead(const std::string & file) const
```

Реализация для этой записи пока не установлена.

<a id="sym-780522"></a>

## SdfUsdaFileFormat::Read

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/usdaFileFormat.h, строка 64 · prototype

```
SDF_API bool SdfUsdaFileFormat::Read(SdfLayer * layer,const std::string & resolvedPath,bool metadataOnly) const
```

Реализация для этой записи пока не установлена.

<a id="sym-780523"></a>

## SdfUsdaFileFormat::WriteToFile

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/usdaFileFormat.h, строка 72 · prototype

```
SDF_API bool SdfUsdaFileFormat::WriteToFile(const SdfLayer & layer,const std::string & filePath,const std::string & comment=std::string (),const FileFormatArguments & args=FileFormatArguments ()) const
```

Реализация для этой записи пока не установлена.

<a id="sym-780524"></a>

## SdfUsdaFileFormat::SaveToFile

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/usdaFileFormat.h, строка 81 · prototype

```
SDF_API bool SdfUsdaFileFormat::SaveToFile(const SdfLayer & layer,const std::string & filePath,const std::string & comment=std::string (),const FileFormatArguments & args=FileFormatArguments ()) const
```

Реализация для этой записи пока не установлена.

<a id="sym-780525"></a>

## SdfUsdaFileFormat::ReadFromString

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/usdaFileFormat.h, строка 88 · prototype

```
SDF_API bool SdfUsdaFileFormat::ReadFromString(SdfLayer * layer,const std::string & str) const
```

Реализация для этой записи пока не установлена.

<a id="sym-780526"></a>

## SdfUsdaFileFormat::WriteToString

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/usdaFileFormat.h, строка 93 · prototype

```
SDF_API bool SdfUsdaFileFormat::WriteToString(const SdfLayer & layer,std::string * str,const std::string & comment=std::string ()) const
```

Реализация для этой записи пока не установлена.

<a id="sym-780527"></a>

## SdfUsdaFileFormat::WriteToStream

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/usdaFileFormat.h, строка 99 · prototype

```
SDF_API bool SdfUsdaFileFormat::WriteToStream(const SdfSpecHandle & spec,std::ostream & out,size_t indent) const
```

Реализация для этой записи пока не установлена.

<a id="sym-780528"></a>

## SdfUsdaFileFormat::GetMinInputVersion

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/usdaFileFormat.h, строка 112 · prototype

```
SdfFileVersion SdfUsdaFileFormat::GetMinInputVersion()
```

Комментарий исходника

```
Return the minimum version that is is possible for the software to read.
```

<a id="sym-780529"></a>

## SdfUsdaFileFormat::GetMinOutputVersion

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/usdaFileFormat.h, строка 115 · prototype

```
SdfFileVersion SdfUsdaFileFormat::GetMinOutputVersion()
```

Комментарий исходника

```
Return the minimum version that it is possible for the software to write.
```

<a id="sym-780530"></a>

## SdfUsdaFileFormat::GetMaxInputVersion

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/usdaFileFormat.h, строка 118 · prototype

```
SdfFileVersion SdfUsdaFileFormat::GetMaxInputVersion()
```

Комментарий исходника

```
Return the maximum version that is is possible for the software to read.
```

<a id="sym-780531"></a>

## SdfUsdaFileFormat::GetMaxOutputVersion

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/usdaFileFormat.h, строка 121 · prototype

```
SdfFileVersion SdfUsdaFileFormat::GetMaxOutputVersion()
```

Комментарий исходника

```
Return the maximum version that it is possible for the software to write.
```

<a id="sym-780532"></a>

## SdfUsdaFileFormat::GetDefaultOutputVersion

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/usdaFileFormat.h, строка 124 · prototype

```
SdfFileVersion SdfUsdaFileFormat::GetDefaultOutputVersion()
```

Комментарий исходника

```
Return the default version for newly created files.
```

<a id="sym-780533"></a>

## SdfUsdaFileFormat::~SdfUsdaFileFormat

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/usdaFileFormat.h, строка 133 · prototype

```
SDF_API SdfUsdaFileFormat::~SdfUsdaFileFormat()
```

Реализация для этой записи пока не установлена.

<a id="sym-780534"></a>

## SdfUsdaFileFormat::SdfUsdaFileFormat

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/usdaFileFormat.h, строка 137 · prototype

```
SDF_API SdfUsdaFileFormat::SdfUsdaFileFormat()
```

Реализация для этой записи пока не установлена.

<a id="sym-780535"></a>

## SdfUsdaFileFormat::SdfUsdaFileFormat

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/usdaFileFormat.h, строка 145 · prototype

```
SDF_API SdfUsdaFileFormat::SdfUsdaFileFormat(const TfToken & formatId,const TfToken & versionString=TfToken (),const TfToken & target=TfToken ())
```

Реализация для этой записи пока не установлена.

<a id="sym-780536"></a>

## SdfUsdaFileFormat::_CanReadFromAsset

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/usdaFileFormat.h, строка 151 · prototype

```
SDF_API bool SdfUsdaFileFormat::_CanReadFromAsset(const std::string & resolvedPath,const std::shared_ptr<ArAsset> & asset) const
```

Реализация для этой записи пока не установлена.

<a id="sym-780537"></a>

## SdfUsdaFileFormat::_ReadFromAsset

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/usdaFileFormat.h, строка 157 · prototype

```
SDF_API bool SdfUsdaFileFormat::_ReadFromAsset(SdfLayer * layer,const std::string & resolvedPath,const std::shared_ptr<ArAsset> & asset,bool metadataOnly) const
```

Реализация для этой записи пока не установлена.

<a id="sym-780538"></a>

## SdfUsdaFileFormat::_ShouldSkipAnonymousReload

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/usdaFileFormat.h, строка 166 · prototype

```
SDF_API bool SdfUsdaFileFormat::_ShouldSkipAnonymousReload() const
```

Комментарий исходника

```
Override to return false.  Reloading anonymous text layers clears their
content.
```

<a id="sym-780539"></a>

## TF_DECLARE_PUBLIC_TOKENS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/usdcFileFormat.h, строка 21 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_DECLARE_PUBLIC_TOKENS(SdfUsdcFileFormatTokens,SDF_API,SDF_USDC_FILE_FORMAT_TOKENS)
```

[Одноимённые определения макроса](macros.md#macro-1864)

<a id="sym-780540"></a>

## TF_DECLARE_WEAK_AND_REF_PTRS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/usdcFileFormat.h, строка 23 · prototype

```
TF_DECLARE_WEAK_AND_REF_PTRS(SdfUsdcFileFormat)
```

[Одноимённые определения макроса](macros.md#macro-1866)

<a id="sym-780541"></a>

## SdfUsdcFileFormat::InitData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/usdcFileFormat.h, строка 37 · prototype

```
SdfAbstractDataRefPtr SdfUsdcFileFormat::InitData(const FileFormatArguments & args) const
```

Реализация для этой записи пока не установлена.

<a id="sym-780542"></a>

## SdfUsdcFileFormat::CanRead

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/usdcFileFormat.h, строка 40 · prototype

```
bool SdfUsdcFileFormat::CanRead(const string & file) const
```

Реализация для этой записи пока не установлена.

<a id="sym-780543"></a>

## SdfUsdcFileFormat::Read

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/usdcFileFormat.h, строка 42 · prototype

```
bool SdfUsdcFileFormat::Read(SdfLayer * layer,const string & resolvedPath,bool metadataOnly) const
```

Реализация для этой записи пока не установлена.

<a id="sym-780544"></a>

## SdfUsdcFileFormat::WriteToFile

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/usdcFileFormat.h, строка 47 · prototype

```
bool SdfUsdcFileFormat::WriteToFile(const SdfLayer & layer,const string & filePath,const string & comment=string (),const FileFormatArguments & args=FileFormatArguments ()) const
```

Реализация для этой записи пока не установлена.

<a id="sym-780545"></a>

## SdfUsdcFileFormat::SaveToFile

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/usdcFileFormat.h, строка 53 · prototype

```
bool SdfUsdcFileFormat::SaveToFile(const SdfLayer & layer,const string & filePath,const string & comment=string (),const FileFormatArguments & args=FileFormatArguments ()) const
```

Реализация для этой записи пока не установлена.

<a id="sym-780546"></a>

## SdfUsdcFileFormat::ReadFromString

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/usdcFileFormat.h, строка 59 · prototype

```
bool SdfUsdcFileFormat::ReadFromString(SdfLayer * layer,const string & str) const
```

Реализация для этой записи пока не установлена.

<a id="sym-780547"></a>

## SdfUsdcFileFormat::WriteToString

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/usdcFileFormat.h, строка 62 · prototype

```
bool SdfUsdcFileFormat::WriteToString(const SdfLayer & layer,string * str,const string & comment=string ()) const
```

Реализация для этой записи пока не установлена.

<a id="sym-780548"></a>

## SdfUsdcFileFormat::WriteToStream

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/usdcFileFormat.h, строка 66 · prototype

```
bool SdfUsdcFileFormat::WriteToStream(const SdfSpecHandle & spec,std::ostream & out,size_t indent) const
```

Реализация для этой записи пока не установлена.

<a id="sym-780549"></a>

## SdfUsdcFileFormat::SdfUsdcFileFormat

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/usdcFileFormat.h, строка 73 · prototype

```
SdfUsdcFileFormat::SdfUsdcFileFormat()
```

Реализация для этой записи пока не установлена.

<a id="sym-780550"></a>

## SdfUsdcFileFormat::~SdfUsdcFileFormat

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/usdcFileFormat.h, строка 74 · prototype

```
SdfUsdcFileFormat::~SdfUsdcFileFormat()
```

Реализация для этой записи пока не установлена.

<a id="sym-780551"></a>

## SdfUsdcFileFormat::_InitDetachedData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/usdcFileFormat.h, строка 79 · prototype

```
SdfAbstractDataRefPtr SdfUsdcFileFormat::_InitDetachedData(const FileFormatArguments & args) const
```

Реализация для этой записи пока не установлена.

<a id="sym-780552"></a>

## SdfUsdcFileFormat::_ReadDetached

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/usdcFileFormat.h, строка 82 · prototype

```
bool SdfUsdcFileFormat::_ReadDetached(SdfLayer * layer,const std::string & resolvedPath,bool metadataOnly) const
```

Реализация для этой записи пока не установлена.

<a id="sym-780553"></a>

## SdfUsdcFileFormat::_CanReadFromAsset

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/usdcFileFormat.h, строка 87 · prototype

```
bool SdfUsdcFileFormat::_CanReadFromAsset(const std::string & resolvedPath,const std::shared_ptr<ArAsset> & asset) const
```

Реализация для этой записи пока не установлена.

<a id="sym-780554"></a>

## SdfUsdcFileFormat::_ReadFromAsset

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/usdcFileFormat.h, строка 91 · prototype

```
bool SdfUsdcFileFormat::_ReadFromAsset(SdfLayer * layer,const std::string & resolvedPath,const std::shared_ptr<ArAsset> & asset,bool metadataOnly,bool detached) const
```

Реализация для этой записи пока не установлена.

<a id="sym-780555"></a>

## SdfUsdcFileFormat::_ReadHelper

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/usdcFileFormat.h, строка 99 · prototype

```
bool SdfUsdcFileFormat::_ReadHelper(SdfLayer * layer,const std::string & resolvedPath,bool metadataOnly,Args &&...args) const
```

Реализация для этой записи пока не установлена.

<a id="sym-780556"></a>

## TF_DECLARE_WEAK_AND_REF_PTRS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/usdzFileFormat.h, строка 19 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_DECLARE_WEAK_AND_REF_PTRS(SdfUsdzFileFormat)
```

[Одноимённые определения макроса](macros.md#macro-1866)

<a id="sym-780557"></a>

## TF_DECLARE_PUBLIC_TOKENS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/usdzFileFormat.h, строка 26 · prototype

```
TF_DECLARE_PUBLIC_TOKENS(SdfUsdzFileFormatTokens,SDF_API,SDF_USDZ_FILE_FORMAT_TOKENS)
```

[Одноимённые определения макроса](macros.md#macro-1864)

<a id="sym-780558"></a>

## SdfUsdzFileFormat::IsPackage

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/usdzFileFormat.h, строка 38 · prototype

```
SDF_API bool SdfUsdzFileFormat::IsPackage() const
```

Реализация для этой записи пока не установлена.

<a id="sym-780559"></a>

## SdfUsdzFileFormat::GetPackageRootLayerPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/usdzFileFormat.h, строка 41 · prototype

```
SDF_API std::string SdfUsdzFileFormat::GetPackageRootLayerPath(const std::string & resolvedPath) const
```

Реализация для этой записи пока не установлена.

<a id="sym-780560"></a>

## SdfUsdzFileFormat::InitData

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/usdzFileFormat.h, строка 46 · prototype

```
SDF_API SdfAbstractDataRefPtr SdfUsdzFileFormat::InitData(const FileFormatArguments & args) const
```

Реализация для этой записи пока не установлена.

<a id="sym-780561"></a>

## SdfUsdzFileFormat::CanRead

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/usdzFileFormat.h, строка 49 · prototype

```
SDF_API bool SdfUsdzFileFormat::CanRead(const std::string & file) const
```

Реализация для этой записи пока не установлена.

<a id="sym-780562"></a>

## SdfUsdzFileFormat::Read

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/usdzFileFormat.h, строка 52 · prototype

```
SDF_API bool SdfUsdzFileFormat::Read(SdfLayer * layer,const std::string & resolvedPath,bool metadataOnly) const
```

Реализация для этой записи пока не установлена.

<a id="sym-780563"></a>

## SdfUsdzFileFormat::WriteToFile

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/usdzFileFormat.h, строка 58 · prototype

```
SDF_API bool SdfUsdzFileFormat::WriteToFile(const SdfLayer & layer,const std::string & filePath,const std::string & comment=std::string (),const FileFormatArguments & args=FileFormatArguments ()) const
```

Реализация для этой записи пока не установлена.

<a id="sym-780564"></a>

## SdfUsdzFileFormat::ReadFromString

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/usdzFileFormat.h, строка 65 · prototype

```
SDF_API bool SdfUsdzFileFormat::ReadFromString(SdfLayer * layer,const std::string & str) const
```

Реализация для этой записи пока не установлена.

<a id="sym-780565"></a>

## SdfUsdzFileFormat::WriteToString

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/usdzFileFormat.h, строка 70 · prototype

```
SDF_API bool SdfUsdzFileFormat::WriteToString(const SdfLayer & layer,std::string * str,const std::string & comment=std::string ()) const
```

Реализация для этой записи пока не установлена.

<a id="sym-780566"></a>

## SdfUsdzFileFormat::WriteToStream

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/usdzFileFormat.h, строка 76 · prototype

```
SDF_API bool SdfUsdzFileFormat::WriteToStream(const SdfSpecHandle & spec,std::ostream & out,size_t indent) const
```

Реализация для этой записи пока не установлена.

<a id="sym-780567"></a>

## SdfUsdzFileFormat::_ReadDetached

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/usdzFileFormat.h, строка 84 · prototype

```
bool SdfUsdzFileFormat::_ReadDetached(SdfLayer * layer,const std::string & resolvedPath,bool metadataOnly) const
```

Реализация для этой записи пока не установлена.

<a id="sym-780568"></a>

## SdfUsdzFileFormat::SdfUsdzFileFormat

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/usdzFileFormat.h, строка 90 · prototype

```
SdfUsdzFileFormat::SdfUsdzFileFormat()
```

Реализация для этой записи пока не установлена.

<a id="sym-780569"></a>

## SdfUsdzFileFormat::~SdfUsdzFileFormat

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/usdzFileFormat.h, строка 91 · prototype

```
SdfUsdzFileFormat::~SdfUsdzFileFormat()
```

Реализация для этой записи пока не установлена.

<a id="sym-780570"></a>

## SdfUsdzFileFormat::_ReadHelper

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/usdzFileFormat.h, строка 94 · prototype

```
bool SdfUsdzFileFormat::_ReadHelper(SdfLayer * layer,const std::string & resolvedPath,bool metadataOnly) const
```

Реализация для этой записи пока не установлена.

<a id="sym-780571"></a>

## SdfTupleDimensions::SdfTupleDimensions

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/valueTypeName.h, строка 33 · function

```
SdfTupleDimensions::SdfTupleDimensions()
```

AST · строки 33–33

```
33 Инициализирует — : size(0)
33 Пустое тело функции.
```

<a id="sym-780572"></a>

## SdfTupleDimensions::SdfTupleDimensions

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/valueTypeName.h, строка 34 · function

```
SdfTupleDimensions::SdfTupleDimensions(size_t m)
```

AST · строки 34–34

```
34 Инициализирует — : size(1)
34 Записывает в d[0] значение m
```

<a id="sym-780573"></a>

## SdfTupleDimensions::SdfTupleDimensions

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/valueTypeName.h, строка 35 · function

```
SdfTupleDimensions::SdfTupleDimensions(size_t m,size_t n)
```

AST · строки 35–35

```
35 Инициализирует — : size(2)
35 Записывает в d[0] значение m
35 Записывает в d[1] значение n
```

<a id="sym-780574"></a>

## SdfTupleDimensions::SdfTupleDimensions

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/valueTypeName.h, строка 36 · function

```
SdfTupleDimensions::SdfTupleDimensions(const size_t (& s)[2])
```

AST · строки 36–37

```
37 Инициализирует — : size(2)
37 Записывает в d[0] значение s[0]
37 Записывает в d[1] значение s[1]
```

<a id="sym-780575"></a>

## SdfTupleDimensions::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/valueTypeName.h, строка 40 · prototype

```
SDF_API bool SdfTupleDimensions::operator ==(const SdfTupleDimensions & rhs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-780576"></a>

## SdfTupleDimensions::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/valueTypeName.h, строка 41 · function

```
bool SdfTupleDimensions::operator !=(const SdfTupleDimensions & rhs) const
```

AST · строки 41–43

```
42 Возвращает !(*this == rhs)
```

<a id="sym-780577"></a>

## SdfValueTypeName::SdfValueTypeName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/valueTypeName.h, строка 76 · prototype

```
SDF_API SdfValueTypeName::SdfValueTypeName()
```

Реализация для этой записи пока не установлена.

<a id="sym-780578"></a>

## SdfValueTypeName::GetAsToken

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/valueTypeName.h, строка 81 · prototype

```
SDF_API TfToken SdfValueTypeName::GetAsToken() const
```

Реализация для этой записи пока не установлена.

<a id="sym-780579"></a>

## SdfValueTypeName::GetType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/valueTypeName.h, строка 85 · prototype

```
SDF_API const TfType & SdfValueTypeName::GetType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-780580"></a>

## SdfValueTypeName::CanRepresent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/valueTypeName.h, строка 93 · prototype

```
SDF_API bool SdfValueTypeName::CanRepresent(const VtValue & value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-780581"></a>

## SdfValueTypeName::CanRepresent

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/valueTypeName.h, строка 97 · prototype

```
SDF_API bool SdfValueTypeName::CanRepresent(const SdfAbstractDataConstValue & value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-780582"></a>

## SdfValueTypeName::GetCPPTypeName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/valueTypeName.h, строка 104 · prototype

```
SDF_API const std::string & SdfValueTypeName::GetCPPTypeName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-780583"></a>

## SdfValueTypeName::GetRole

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/valueTypeName.h, строка 108 · prototype

```
SDF_API const TfToken & SdfValueTypeName::GetRole() const
```

Реализация для этой записи пока не установлена.

<a id="sym-780584"></a>

## SdfValueTypeName::GetDefaultValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/valueTypeName.h, строка 112 · prototype

```
SDF_API const VtValue & SdfValueTypeName::GetDefaultValue() const
```

Реализация для этой записи пока не установлена.

<a id="sym-780585"></a>

## SdfValueTypeName::GetDefaultUnit

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/valueTypeName.h, строка 116 · prototype

```
SDF_API const TfEnum & SdfValueTypeName::GetDefaultUnit() const
```

Реализация для этой записи пока не установлена.

<a id="sym-780586"></a>

## SdfValueTypeName::GetScalarType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/valueTypeName.h, строка 122 · prototype

```
SDF_API SdfValueTypeName SdfValueTypeName::GetScalarType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-780587"></a>

## SdfValueTypeName::GetArrayType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/valueTypeName.h, строка 128 · prototype

```
SDF_API SdfValueTypeName SdfValueTypeName::GetArrayType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-780588"></a>

## SdfValueTypeName::IsScalar

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/valueTypeName.h, строка 133 · prototype

```
SDF_API bool SdfValueTypeName::IsScalar() const
```

Реализация для этой записи пока не установлена.

<a id="sym-780589"></a>

## SdfValueTypeName::IsArray

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/valueTypeName.h, строка 138 · prototype

```
SDF_API bool SdfValueTypeName::IsArray() const
```

Реализация для этой записи пока не установлена.

<a id="sym-780590"></a>

## SdfValueTypeName::GetDimensions

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/valueTypeName.h, строка 142 · prototype

```
SDF_API SdfTupleDimensions SdfValueTypeName::GetDimensions() const
```

Реализация для этой записи пока не установлена.

<a id="sym-780591"></a>

## SdfValueTypeName::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/valueTypeName.h, строка 147 · prototype

```
SDF_API bool SdfValueTypeName::operator ==(const SdfValueTypeName & rhs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-780592"></a>

## SdfValueTypeName::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/valueTypeName.h, строка 148 · function

```
bool SdfValueTypeName::operator !=(const SdfValueTypeName & rhs) const
```

AST · строки 148–150

```
149 Возвращает !(*this == rhs)
```

<a id="sym-780593"></a>

## SdfValueTypeName::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/valueTypeName.h, строка 155 · prototype

```
SDF_API bool SdfValueTypeName::operator ==(const std::string & rhs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-780594"></a>

## SdfValueTypeName::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/valueTypeName.h, строка 156 · function

```
bool SdfValueTypeName::operator !=(const std::string & rhs) const
```

AST · строки 156–158

```
157 Возвращает !(*this == rhs)
```

<a id="sym-780595"></a>

## SdfValueTypeName::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/valueTypeName.h, строка 163 · prototype

```
SDF_API bool SdfValueTypeName::operator ==(const TfToken & rhs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-780596"></a>

## SdfValueTypeName::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/valueTypeName.h, строка 164 · function

```
bool SdfValueTypeName::operator !=(const TfToken & rhs) const
```

AST · строки 164–166

```
165 Возвращает !(*this == rhs)
```

<a id="sym-780597"></a>

## operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/valueTypeName.h, строка 169 · function

```
bool operator ==(const std::string & lhs,const SdfValueTypeName & rhs)
```

Результат определяет оператор == для левого операнда rhs и правого операнда lhs.

AST · строки 169–171

```
170 Возвращает rhs == lhs
```

<a id="sym-780598"></a>

## operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/valueTypeName.h, строка 173 · function

```
bool operator !=(const std::string & lhs,const SdfValueTypeName & rhs)
```

AST · строки 173–175

```
174 Возвращает !(rhs == lhs)
```

<a id="sym-780599"></a>

## operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/valueTypeName.h, строка 178 · function

```
bool operator ==(const TfToken & lhs,const SdfValueTypeName & rhs)
```

Результат определяет оператор == для левого операнда rhs и правого операнда lhs.

AST · строки 178–180

```
179 Возвращает rhs == lhs
```

<a id="sym-780600"></a>

## operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/valueTypeName.h, строка 182 · function

```
bool operator !=(const TfToken & lhs,const SdfValueTypeName & rhs)
```

AST · строки 182–184

```
183 Возвращает !(rhs == lhs)
```

<a id="sym-780601"></a>

## SdfValueTypeName::GetHash

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/valueTypeName.h, строка 188 · prototype

```
SDF_API size_t SdfValueTypeName::GetHash() const
```

Реализация для этой записи пока не установлена.

<a id="sym-780602"></a>

## SdfValueTypeName::operator bool

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/valueTypeName.h, строка 192 · function

```
SdfValueTypeName::operator bool() const
```

Границы Ctags · строки 192–195

```
194 Возвращает !_IsEmpty()
```

<a id="sym-780603"></a>

## SdfValueTypeName::GetAliasesAsTokens

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/valueTypeName.h, строка 200 · prototype

```
SDF_API std::vector<TfToken> SdfValueTypeName::GetAliasesAsTokens() const
```

Реализация для этой записи пока не установлена.

<a id="sym-780604"></a>

## SdfValueTypeName::SdfValueTypeName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/valueTypeName.h, строка 207 · prototype

```
SDF_API SdfValueTypeName::SdfValueTypeName(const Sdf_ValueTypeImpl *)
```

Реализация для этой записи пока не установлена.

<a id="sym-780605"></a>

## SdfValueTypeName::_IsEmpty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/valueTypeName.h, строка 210 · prototype

```
SDF_API bool SdfValueTypeName::_IsEmpty() const
```

Реализация для этой записи пока не установлена.

<a id="sym-780606"></a>

## SdfValueTypeNameHash::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/valueTypeName.h, строка 218 · function

```
size_t SdfValueTypeNameHash::operator ()(const SdfValueTypeName & x) const
```

Возвращает результат x.GetHash без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 218–221

```
220 Возвращает x.GetHash()
```

<a id="sym-780607"></a>

## hash_value

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/valueTypeName.h, строка 225 · function

```
size_t hash_value(const SdfValueTypeName & typeName)
```

Возвращает результат typeName.GetHash без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 225–228

```
227 Возвращает typeName.GetHash()
```

<a id="sym-780608"></a>

## operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/valueTypeName.h, строка 230 · prototype

```
SDF_API std::ostream & operator <<(std::ostream &,const SdfValueTypeName & typeName)
```

Реализация для этой записи пока не установлена.

<a id="sym-780609"></a>

## SdfVariableExpression::SdfVariableExpression

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/variableExpression.h, строка 70 · prototype

```
SDF_API SdfVariableExpression::SdfVariableExpression(const std::string & expr)
```

Реализация для этой записи пока не установлена.

<a id="sym-780610"></a>

## SdfVariableExpression::SdfVariableExpression

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/variableExpression.h, строка 74 · prototype

```
SDF_API SdfVariableExpression::SdfVariableExpression(std::string && expr)
```

Реализация для этой записи пока не установлена.

<a id="sym-780611"></a>

## SdfVariableExpression::SdfVariableExpression

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/variableExpression.h, строка 78 · prototype

```
SDF_API SdfVariableExpression::SdfVariableExpression()
```

Реализация для этой записи пока не установлена.

<a id="sym-780612"></a>

## SdfVariableExpression::~SdfVariableExpression

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/variableExpression.h, строка 81 · prototype

```
SDF_API SdfVariableExpression::~SdfVariableExpression()
```

Реализация для этой записи пока не установлена.

<a id="sym-780613"></a>

## SdfVariableExpression::IsExpression

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/variableExpression.h, строка 90 · prototype

```
SDF_API bool SdfVariableExpression::IsExpression(const std::string & s)
```

Реализация для этой записи пока не установлена.

<a id="sym-780614"></a>

## SdfVariableExpression::IsValidVariableType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/variableExpression.h, строка 100 · prototype

```
SDF_API bool SdfVariableExpression::IsValidVariableType(const VtValue & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-780615"></a>

## SdfVariableExpression::operator bool

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/variableExpression.h, строка 110 · prototype

```
SDF_API SdfVariableExpression::operator bool() const
```

Реализация для этой записи пока не установлена.

<a id="sym-780616"></a>

## SdfVariableExpression::GetString

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/variableExpression.h, строка 114 · prototype

```
SDF_API const std::string & SdfVariableExpression::GetString() const
```

Реализация для этой записи пока не установлена.

<a id="sym-780617"></a>

## SdfVariableExpression::GetErrors

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/variableExpression.h, строка 122 · prototype

```
SDF_API const std::vector<std::string> & SdfVariableExpression::GetErrors() const
```

Реализация для этой записи пока не установлена.

<a id="sym-780618"></a>

## SdfVariableExpression::Evaluate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/variableExpression.h, строка 180 · prototype

```
SDF_API Result SdfVariableExpression::Evaluate(const VtDictionary & variables) const
```

Реализация для этой записи пока не установлена.

<a id="sym-780619"></a>

## SdfVariableExpression::EvaluateTyped

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/variableExpression.h, строка 201 · function

```
Result SdfVariableExpression::EvaluateTyped(const VtDictionary & variables) const
```

AST · строки 201–214

```
203 Объявляет — Result r = Evaluate(variables);
205 Если (VtIsArray<ResultType>::value && r.value.IsHolding<EmptyList>())
206   Записывает в r.value значение VtValue(ResultType())
208 Иначе
208   Если (!r.value.IsEmpty() && !r.value.IsHolding<ResultType>())
209     Вызывает r.errors.push_back( _FormatUnexpectedTypeError(r.value, VtValue(ResultType())))
211     Записывает в r.value значение VtValue()
213 Возвращает r
```

<a id="sym-780620"></a>

## SdfVariableExpression::Builder::operator SdfVariableExpression

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/variableExpression.h, строка 250 · prototype

```
SDF_API SdfVariableExpression::Builder::operator SdfVariableExpression() const
```

Реализация для этой записи пока не установлена.

<a id="sym-780621"></a>

## SdfVariableExpression::Builder::Builder

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/variableExpression.h, строка 254 · function

```
SdfVariableExpression::Builder::Builder(std::string && expr)
```

AST · строки 254–254

```
254 Инициализирует — : _expr(std::move(expr))
254 Пустое тело функции.
```

<a id="sym-780622"></a>

## SdfVariableExpression::FunctionBuilder::AddArgument

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/variableExpression.h, строка 267 · prototype

```
FunctionBuilder & SdfVariableExpression::FunctionBuilder::AddArgument(Argument && arg)
```

Комментарий исходника

```
Add an expression as an argument to the function call.
\see MakeFunction
```

<a id="sym-780623"></a>

## SdfVariableExpression::FunctionBuilder::operator SdfVariableExpression

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/variableExpression.h, строка 269 · prototype

```
SDF_API SdfVariableExpression::FunctionBuilder::operator SdfVariableExpression() const
```

Реализация для этой записи пока не установлена.

<a id="sym-780624"></a>

## SdfVariableExpression::FunctionBuilder::operator Builder

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/variableExpression.h, строка 270 · prototype

```
SDF_API SdfVariableExpression::FunctionBuilder::operator Builder() const
```

Реализация для этой записи пока не установлена.

<a id="sym-780625"></a>

## SdfVariableExpression::FunctionBuilder::operator Builder

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/variableExpression.h, строка 271 · prototype

```
SDF_API SdfVariableExpression::FunctionBuilder::operator Builder()
```

Реализация для этой записи пока не установлена.

<a id="sym-780626"></a>

## SdfVariableExpression::FunctionBuilder::FunctionBuilder

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/variableExpression.h, строка 275 · function

```
SdfVariableExpression::FunctionBuilder::FunctionBuilder(const std::string & name)
```

AST · строки 275–275

```
275 Инициализирует — : _expr(name + '(')
275 Пустое тело функции.
```

<a id="sym-780627"></a>

## SdfVariableExpression::ListBuilder::AddElement

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/variableExpression.h, строка 288 · prototype

```
ListBuilder & SdfVariableExpression::ListBuilder::AddElement(Element && elem)
```

Комментарий исходника

```
Add an expression as an element to the list.
\see MakeList
```

<a id="sym-780628"></a>

## SdfVariableExpression::ListBuilder::AddLiteralValues

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/variableExpression.h, строка 293 · prototype

```
ListBuilder & SdfVariableExpression::ListBuilder::AddLiteralValues(const std::vector<T> & values)
```

Комментарий исходника

```
Add values in \p values as literal expressions to the list.
\see MakeList
```

<a id="sym-780629"></a>

## SdfVariableExpression::ListBuilder::operator SdfVariableExpression

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/variableExpression.h, строка 295 · prototype

```
SDF_API SdfVariableExpression::ListBuilder::operator SdfVariableExpression() const
```

Реализация для этой записи пока не установлена.

<a id="sym-780630"></a>

## SdfVariableExpression::ListBuilder::operator Builder

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/variableExpression.h, строка 296 · prototype

```
SDF_API SdfVariableExpression::ListBuilder::operator Builder() const
```

Реализация для этой записи пока не установлена.

<a id="sym-780631"></a>

## SdfVariableExpression::ListBuilder::operator Builder

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/variableExpression.h, строка 297 · prototype

```
SDF_API SdfVariableExpression::ListBuilder::operator Builder()
```

Реализация для этой записи пока не установлена.

<a id="sym-780632"></a>

## SdfVariableExpression::ListBuilder::ListBuilder

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/variableExpression.h, строка 301 · function

```
SdfVariableExpression::ListBuilder::ListBuilder()
```

AST · строки 301–301

```
301 Инициализирует — : _expr("[")
301 Пустое тело функции.
```

<a id="sym-780633"></a>

## SdfVariableExpression::MakeFunction

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/variableExpression.h, строка 313 · function

```
FunctionBuilder SdfVariableExpression::MakeFunction(const std::string & fnName,Arguments &&...fnArgs)
```

AST · строки 313–318

```
315 Объявляет — FunctionBuilder b(fnName);
316 Операция — (b.AddArgument(std::forward<Arguments>(fnArgs)), ...)
317 Возвращает b
```

<a id="sym-780634"></a>

## SdfVariableExpression::MakeList

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/variableExpression.h, строка 327 · function

```
ListBuilder SdfVariableExpression::MakeList(Elements &&...elems)
```

AST · строки 327–332

```
329 Объявляет — ListBuilder b;
330 Операция — (b.AddElement(std::forward<Elements>(elems)), ...)
331 Возвращает b
```

<a id="sym-780635"></a>

## SdfVariableExpression::MakeListOfLiterals

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/variableExpression.h, строка 341 · function

```
ListBuilder SdfVariableExpression::MakeListOfLiterals(const std::vector<T> & values)
```

AST · строки 341–344

```
343 Возвращает ListBuilder().AddLiteralValues(values)
```

<a id="sym-780636"></a>

## SdfVariableExpression::MakeLiteral

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/variableExpression.h, строка 347 · prototype

```
SDF_API Builder SdfVariableExpression::MakeLiteral(int64_t value)
```

Комментарий исходника

```
Create a literal expression for \p value.
```

<a id="sym-780637"></a>

## SdfVariableExpression::MakeLiteral

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/variableExpression.h, строка 348 · prototype

```
SDF_API Builder SdfVariableExpression::MakeLiteral(bool value)
```

Реализация для этой записи пока не установлена.

<a id="sym-780638"></a>

## SdfVariableExpression::MakeLiteral

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/variableExpression.h, строка 349 · prototype

```
SDF_API Builder SdfVariableExpression::MakeLiteral(const std::string & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-780639"></a>

## SdfVariableExpression::MakeLiteral

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/variableExpression.h, строка 350 · prototype

```
SDF_API Builder SdfVariableExpression::MakeLiteral(const char * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-780640"></a>

## SdfVariableExpression::MakeNone

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/variableExpression.h, строка 353 · prototype

```
SDF_API Builder SdfVariableExpression::MakeNone()
```

Комментарий исходника

```
Create a "None" literal expression.
```

<a id="sym-780641"></a>

## SdfVariableExpression::MakeVariable

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/variableExpression.h, строка 357 · prototype

```
SDF_API Builder SdfVariableExpression::MakeVariable(const std::string & name)
```

Комментарий исходника

```
Create a variable reference expression for the variable named
\p name, i.e. `${name}`.
```

<a id="sym-780642"></a>

## SdfVariableExpression::_FormatUnexpectedTypeError

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/variableExpression.h, строка 364 · prototype

```
SDF_API std::string SdfVariableExpression::_FormatUnexpectedTypeError(const VtValue & got,const VtValue & expected)
```

Реализация для этой записи пока не установлена.

<a id="sym-780643"></a>

## SdfVariableExpression::_AppendExpression

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/variableExpression.h, строка 368 · prototype

```
SDF_API void SdfVariableExpression::_AppendExpression(std::string * expr,const SdfVariableExpression & arg,bool first)
```

Реализация для этой записи пока не установлена.

<a id="sym-780644"></a>

## SdfVariableExpression::_AppendBuilder

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/variableExpression.h, строка 373 · prototype

```
SDF_API void SdfVariableExpression::_AppendBuilder(std::string * expr,const Builder & b,bool first)
```

Реализация для этой записи пока не установлена.

<a id="sym-780645"></a>

## SdfVariableExpression::_Append

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/variableExpression.h, строка 377 · function

```
void SdfVariableExpression::_Append(std::string * expr,Argument && arg,bool first)
```

AST · строки 377–388

```
381 Если (std::is_same_v< std::decay_t<Argument>, SdfVariableExpression>)
383   Вызывает _AppendExpression(expr, std::forward<Argument>(arg), first)
385 Иначе
386   Вызывает _AppendBuilder(expr, std::forward<Argument>(arg), first)
```

<a id="sym-780646"></a>

## operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/variableExpression.h, строка 396 · function

```
bool operator ==(const SdfVariableExpression::EmptyList &,const SdfVariableExpression::EmptyList &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 396–401

```
400 Возвращает true
```

<a id="sym-780647"></a>

## operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/variableExpression.h, строка 404 · function

```
bool operator !=(const SdfVariableExpression::EmptyList &,const SdfVariableExpression::EmptyList &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 404–409

```
408 Возвращает false
```

<a id="sym-780648"></a>

## SdfVariableExpression::FunctionBuilder::AddArgument

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/variableExpression.h, строка 413 · function

```
SdfVariableExpression::FunctionBuilder & SdfVariableExpression::FunctionBuilder::AddArgument(Argument && arg)
```

Границы Ctags · строки 413–419

```
415 Вызывает SdfVariableExpression::_Append( &_expr, std::forward<Argument>(arg), /* first = */ *_expr.rbegin() == '(')
418 Возвращает *this
```

<a id="sym-780649"></a>

## SdfVariableExpression::ListBuilder::AddElement

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/variableExpression.h, строка 423 · function

```
SdfVariableExpression::ListBuilder & SdfVariableExpression::ListBuilder::AddElement(Element && arg)
```

Границы Ctags · строки 423–429

```
425 Вызывает SdfVariableExpression::_Append( &_expr, std::forward<Element>(arg), /* first = */ *_expr.rbegin() == '[')
428 Возвращает *this
```

<a id="sym-780650"></a>

## SdfVariableExpression::ListBuilder::AddLiteralValues

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/variableExpression.h, строка 433 · function

```
SdfVariableExpression::ListBuilder & SdfVariableExpression::ListBuilder::AddLiteralValues(const std::vector<T> & values)
```

Границы Ctags · строки 433–440

```
436 Перебор — for (const T& v : values)
437   Вызывает AddElement(SdfVariableExpression::MakeLiteral(v))
439 Возвращает *this
```

<a id="sym-780651"></a>

## SdfVariableExpressionASTNodes::Node::~Node

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/variableExpressionAST.h, строка 29 · prototype

```
SDF_API SdfVariableExpressionASTNodes::Node::~Node()
```

Реализация для этой записи пока не установлена.

<a id="sym-780652"></a>

## SdfVariableExpressionASTNodes::Node::Clone

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/variableExpressionAST.h, строка 30 · prototype

```
SDF_API std::unique_ptr<Node> SdfVariableExpressionASTNodes::Node::Clone() const
```

Реализация для этой записи пока не установлена.

<a id="sym-780653"></a>

## SdfVariableExpressionASTNodes::Node::GetExpression

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/variableExpressionAST.h, строка 35 · prototype

```
SDF_API SdfVariableExpression SdfVariableExpressionASTNodes::Node::GetExpression() const
```

Комментарий исходника

```
Return SdfVariableExpression for this node.

\see SdfVariableExpressionAST::GetExpression
```

<a id="sym-780654"></a>

## SdfVariableExpressionASTNodes::Node::GetExpressionBuilder

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/variableExpressionAST.h, строка 41 · prototype

```
SDF_API SdfVariableExpression::Builder SdfVariableExpressionASTNodes::Node::GetExpressionBuilder() const
```

Комментарий исходника

```
Return SdfVariableExpression::Builder for this node.
This can be used when creating expressions using the various
SdfVariableExpression API for building expressions without
incurring extra overhead from parsing into an SdfVariableExpression.
```

<a id="sym-780655"></a>

## SdfVariableExpressionASTNodes::Node::As

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/variableExpressionAST.h, строка 55 · function

```
T * SdfVariableExpressionASTNodes::Node::As()
```

AST · строки 55–59

```
57 Операция — static_assert(std::is_base_of_v<Node, T>);
58 Возвращает dynamic_cast<T*>(this)
```

<a id="sym-780656"></a>

## SdfVariableExpressionASTNodes::Node::As

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/variableExpressionAST.h, строка 62 · function

```
const T * SdfVariableExpressionASTNodes::Node::As() const
```

AST · строки 62–66

```
64 Операция — static_assert(std::is_base_of_v<Node, T>);
65 Возвращает dynamic_cast<const T*>(this)
```

<a id="sym-780657"></a>

## SdfVariableExpressionASTNodes::Node::Node

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/variableExpressionAST.h, строка 70 · prototype

```
SdfVariableExpressionASTNodes::Node::Node()
```

Явное объявление · строки 70–70

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-780658"></a>

## SdfVariableExpressionASTNodes::Node::_Clone

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/variableExpressionAST.h, строка 72 · prototype

```
Node * SdfVariableExpressionASTNodes::Node::_Clone() const
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-780659"></a>

## SdfVariableExpressionASTNodes::Node::_GetExpressionBuilder

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/variableExpressionAST.h, строка 73 · prototype

```
SdfVariableExpression::Builder SdfVariableExpressionASTNodes::Node::_GetExpressionBuilder() const
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-780660"></a>

## SdfVariableExpressionASTNodes::NodeList::NodeList

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/variableExpressionAST.h, строка 81 · prototype

```
SdfVariableExpressionASTNodes::NodeList::NodeList()
```

Явное объявление · строки 81–81

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-780661"></a>

## SdfVariableExpressionASTNodes::NodeList::NodeList

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/variableExpressionAST.h, строка 82 · prototype

```
SdfVariableExpressionASTNodes::NodeList::NodeList(std::vector<std::unique_ptr<Node>> && nodes)
```

Реализация для этой записи пока не установлена.

<a id="sym-780662"></a>

## SdfVariableExpressionASTNodes::NodeList::GetNodes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/variableExpressionAST.h, строка 85 · prototype

```
SDF_API std::vector<Node * > SdfVariableExpressionASTNodes::NodeList::GetNodes()
```

Комментарий исходника

```
Return list of nodes in this collection.
```

<a id="sym-780663"></a>

## SdfVariableExpressionASTNodes::NodeList::GetNodes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/variableExpressionAST.h, строка 88 · prototype

```
SDF_API std::vector<const Node * > SdfVariableExpressionASTNodes::NodeList::GetNodes() const
```

Комментарий исходника

```
Return list of nodes in this collection.
```

<a id="sym-780664"></a>

## SdfVariableExpressionASTNodes::NodeList::Append

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/variableExpressionAST.h, строка 91 · prototype

```
SDF_API void SdfVariableExpressionASTNodes::NodeList::Append(const Node & node)
```

Комментарий исходника

```
Append a copy of \p node to the end of this collection.
```

<a id="sym-780665"></a>

## SdfVariableExpressionASTNodes::NodeList::Set

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/variableExpressionAST.h, строка 97 · prototype

```
SDF_API void SdfVariableExpressionASTNodes::NodeList::Set(size_t i,const Node & node)
```

Комментарий исходника

```
Set the node at index \p i to a copy of \p node.

If \p i is not the index of a node in this list, a coding
error will be emitted and no changes will be made.
```

<a id="sym-780666"></a>

## SdfVariableExpressionASTNodes::NodeList::Insert

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/variableExpressionAST.h, строка 104 · prototype

```
SDF_API void SdfVariableExpressionASTNodes::NodeList::Insert(size_t i,const Node & node)
```

Комментарий исходника

```
Insert a copy of \p node at index \p i.

\p i must be in the range [0, GetNodes().size()]. Otherwise,
a coding error will be emitted and no changes will be made
to this list.
```

<a id="sym-780667"></a>

## SdfVariableExpressionASTNodes::NodeList::Remove

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/variableExpressionAST.h, строка 110 · prototype

```
SDF_API void SdfVariableExpressionASTNodes::NodeList::Remove(size_t i)
```

Комментарий исходника

```
Remove the node at index \p i.

If \p i is not the index of a node in this list, a coding
error will be emitted and no changes will be made.
```

<a id="sym-780668"></a>

## SdfVariableExpressionASTNodes::NodeList::Clear

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/variableExpressionAST.h, строка 113 · prototype

```
SDF_API void SdfVariableExpressionASTNodes::NodeList::Clear()
```

Комментарий исходника

```
Clear all nodes.
```

<a id="sym-780669"></a>

## SdfVariableExpressionASTNodes::NodeList::Clone

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/variableExpressionAST.h, строка 116 · prototype

```
SDF_API NodeList SdfVariableExpressionASTNodes::NodeList::Clone() const
```

Комментарий исходника

```
Copy all nodes in this collection to a new collection.
```

<a id="sym-780670"></a>

## SdfVariableExpressionASTNodes::LiteralNode::GetValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/variableExpressionAST.h, строка 138 · function

```
const LiteralValue & SdfVariableExpressionASTNodes::LiteralNode::GetValue() const
```

Границы Ctags · строки 138–138

```
138 Возвращает _value
```

<a id="sym-780671"></a>

## SdfVariableExpressionASTNodes::LiteralNode::SetValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/variableExpressionAST.h, строка 139 · function

```
void SdfVariableExpressionASTNodes::LiteralNode::SetValue(const LiteralValue & value)
```

Выполняет присваивание _value из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 139–139

```
139 Записывает в _value значение value
```

<a id="sym-780672"></a>

## SdfVariableExpressionASTNodes::LiteralNode::LiteralNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/variableExpressionAST.h, строка 146 · prototype

```
SdfVariableExpressionASTNodes::LiteralNode::LiteralNode()
```

Явное объявление · строки 146–146

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-780673"></a>

## SdfVariableExpressionASTNodes::LiteralNode::LiteralNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/variableExpressionAST.h, строка 149 · function

```
SdfVariableExpressionASTNodes::LiteralNode::LiteralNode(T && value)
```

AST · строки 149–151

```
150 Инициализирует — : _value(std::forward<T>(value))
151 Пустое тело функции.
```

<a id="sym-780674"></a>

## SdfVariableExpressionASTNodes::LiteralNode::_Clone

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/variableExpressionAST.h, строка 153 · prototype

```
Node * SdfVariableExpressionASTNodes::LiteralNode::_Clone() const
```

Реализация для этой записи пока не установлена.

<a id="sym-780675"></a>

## SdfVariableExpressionASTNodes::LiteralNode::_GetExpressionBuilder

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/variableExpressionAST.h, строка 154 · prototype

```
SdfVariableExpression::Builder SdfVariableExpressionASTNodes::LiteralNode::_GetExpressionBuilder() const
```

Реализация для этой записи пока не установлена.

<a id="sym-780676"></a>

## SdfVariableExpressionASTNodes::VariableNode::GetName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/variableExpressionAST.h, строка 171 · function

```
const std::string & SdfVariableExpressionASTNodes::VariableNode::GetName() const
```

Границы Ctags · строки 171–171

```
171 Возвращает _name
```

<a id="sym-780677"></a>

## SdfVariableExpressionASTNodes::VariableNode::SetName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/variableExpressionAST.h, строка 172 · function

```
void SdfVariableExpressionASTNodes::VariableNode::SetName(const std::string & name)
```

Выполняет присваивание _name из name. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 172–172

```
172 Записывает в _name значение name
```

<a id="sym-780678"></a>

## SdfVariableExpressionASTNodes::VariableNode::VariableNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/variableExpressionAST.h, строка 178 · function

```
SdfVariableExpressionASTNodes::VariableNode::VariableNode(std::string && varName)
```

AST · строки 178–180

```
178 Инициализирует — : _name(std::move(varName))
180 Пустое тело функции.
```

<a id="sym-780679"></a>

## SdfVariableExpressionASTNodes::VariableNode::_Clone

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/variableExpressionAST.h, строка 182 · prototype

```
Node * SdfVariableExpressionASTNodes::VariableNode::_Clone() const
```

Реализация для этой записи пока не установлена.

<a id="sym-780680"></a>

## SdfVariableExpressionASTNodes::VariableNode::_GetExpressionBuilder

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/variableExpressionAST.h, строка 183 · prototype

```
SdfVariableExpression::Builder SdfVariableExpressionASTNodes::VariableNode::_GetExpressionBuilder() const
```

Реализация для этой записи пока не установлена.

<a id="sym-780681"></a>

## SdfVariableExpressionASTNodes::ListNode::GetExpressionBuilder

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/variableExpressionAST.h, строка 194 · prototype

```
SDF_API SdfVariableExpression::ListBuilder SdfVariableExpressionASTNodes::ListNode::GetExpressionBuilder() const
```

Реализация для этой записи пока не установлена.

<a id="sym-780682"></a>

## SdfVariableExpressionASTNodes::ListNode::GetElements

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/variableExpressionAST.h, строка 198 · function

```
NodeList & SdfVariableExpressionASTNodes::ListNode::GetElements()
```

Границы Ctags · строки 198–198

```
198 Возвращает _elems
```

<a id="sym-780683"></a>

## SdfVariableExpressionASTNodes::ListNode::GetElements

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/variableExpressionAST.h, строка 199 · function

```
const NodeList & SdfVariableExpressionASTNodes::ListNode::GetElements() const
```

Границы Ctags · строки 199–199

```
199 Возвращает _elems
```

<a id="sym-780684"></a>

## SdfVariableExpressionASTNodes::ListNode::ListNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/variableExpressionAST.h, строка 205 · function

```
SdfVariableExpressionASTNodes::ListNode::ListNode(NodeList && elems)
```

AST · строки 205–207

```
206 Инициализирует — : _elems(std::move(elems))
207 Пустое тело функции.
```

<a id="sym-780685"></a>

## SdfVariableExpressionASTNodes::ListNode::_Clone

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/variableExpressionAST.h, строка 209 · prototype

```
Node * SdfVariableExpressionASTNodes::ListNode::_Clone() const
```

Реализация для этой записи пока не установлена.

<a id="sym-780686"></a>

## SdfVariableExpressionASTNodes::ListNode::_GetExpressionBuilder

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/variableExpressionAST.h, строка 210 · prototype

```
SdfVariableExpression::Builder SdfVariableExpressionASTNodes::ListNode::_GetExpressionBuilder() const
```

Реализация для этой записи пока не установлена.

<a id="sym-780687"></a>

## SdfVariableExpressionASTNodes::FunctionNode::GetExpressionBuilder

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/variableExpressionAST.h, строка 221 · prototype

```
SDF_API SdfVariableExpression::FunctionBuilder SdfVariableExpressionASTNodes::FunctionNode::GetExpressionBuilder() const
```

Реализация для этой записи пока не установлена.

<a id="sym-780688"></a>

## SdfVariableExpressionASTNodes::FunctionNode::GetName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/variableExpressionAST.h, строка 225 · function

```
const std::string & SdfVariableExpressionASTNodes::FunctionNode::GetName() const
```

Границы Ctags · строки 225–225

```
225 Возвращает _functionName
```

<a id="sym-780689"></a>

## SdfVariableExpressionASTNodes::FunctionNode::SetName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/variableExpressionAST.h, строка 226 · function

```
void SdfVariableExpressionASTNodes::FunctionNode::SetName(const std::string & name)
```

Выполняет присваивание _functionName из name. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 226–226

```
226 Записывает в _functionName значение name
```

<a id="sym-780690"></a>

## SdfVariableExpressionASTNodes::FunctionNode::GetArguments

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/variableExpressionAST.h, строка 231 · function

```
const NodeList & SdfVariableExpressionASTNodes::FunctionNode::GetArguments() const
```

Границы Ctags · строки 231–231

```
231 Возвращает _functionArgs
```

<a id="sym-780691"></a>

## SdfVariableExpressionASTNodes::FunctionNode::GetArguments

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/variableExpressionAST.h, строка 232 · function

```
NodeList & SdfVariableExpressionASTNodes::FunctionNode::GetArguments()
```

Границы Ctags · строки 232–232

```
232 Возвращает _functionArgs
```

<a id="sym-780692"></a>

## SdfVariableExpressionASTNodes::FunctionNode::FunctionNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/variableExpressionAST.h, строка 238 · function

```
SdfVariableExpressionASTNodes::FunctionNode::FunctionNode(std::string && functionName,NodeList && functionArgs)
```

AST · строки 238–241

```
239 Инициализирует — : _functionName(std::move(functionName)) , _functionArgs(std::move(functionArgs))
241 Пустое тело функции.
```

<a id="sym-780693"></a>

## SdfVariableExpressionASTNodes::FunctionNode::_Clone

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/variableExpressionAST.h, строка 243 · prototype

```
Node * SdfVariableExpressionASTNodes::FunctionNode::_Clone() const
```

Реализация для этой записи пока не установлена.

<a id="sym-780694"></a>

## SdfVariableExpressionASTNodes::FunctionNode::_GetExpressionBuilder

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/variableExpressionAST.h, строка 244 · prototype

```
SdfVariableExpression::Builder SdfVariableExpressionASTNodes::FunctionNode::_GetExpressionBuilder() const
```

Реализация для этой записи пока не установлена.

<a id="sym-780695"></a>

## SdfVariableExpressionAST::SdfVariableExpressionAST

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/variableExpressionAST.h, строка 259 · prototype

```
SDF_API SdfVariableExpressionAST::SdfVariableExpressionAST()
```

Комментарий исходника

```
Construct an invalid AST.
```

<a id="sym-780696"></a>

## SdfVariableExpressionAST::SdfVariableExpressionAST

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/variableExpressionAST.h, строка 263 · prototype

```
SDF_API SdfVariableExpressionAST::SdfVariableExpressionAST(const std::string & expr)
```

Комментарий исходника

```
Construct the AST for the variable expression \p expr. Creates an
invalid AST if \p expr cannot be parsed.
```

<a id="sym-780697"></a>

## SdfVariableExpressionAST::SdfVariableExpressionAST

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/variableExpressionAST.h, строка 268 · prototype

```
SDF_API SdfVariableExpressionAST::SdfVariableExpressionAST(const SdfVariableExpression & expr)
```

Реализация для этой записи пока не установлена.

<a id="sym-780698"></a>

## SdfVariableExpressionAST::SdfVariableExpressionAST

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/variableExpressionAST.h, строка 271 · prototype

```
SDF_API SdfVariableExpressionAST::SdfVariableExpressionAST(const SdfVariableExpressionAST & rhs)
```

Комментарий исходника

```
Copy constructor. Performs a deep copy of the AST in \p rhs.
```

<a id="sym-780699"></a>

## SdfVariableExpressionAST::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/variableExpressionAST.h, строка 275 · prototype

```
SDF_API SdfVariableExpressionAST & SdfVariableExpressionAST::operator =(const SdfVariableExpressionAST & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-780700"></a>

## SdfVariableExpressionAST::SdfVariableExpressionAST

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/variableExpressionAST.h, строка 277 · prototype

```
SdfVariableExpressionAST::SdfVariableExpressionAST(SdfVariableExpressionAST && rhs)
```

Явное объявление · строки 277–277

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-780701"></a>

## SdfVariableExpressionAST::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/variableExpressionAST.h, строка 279 · prototype

```
SdfVariableExpressionAST & SdfVariableExpressionAST::operator =(SdfVariableExpressionAST && rhs)
```

Явное объявление · строки 279–279

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-780702"></a>

## SdfVariableExpressionAST::operator bool

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/variableExpressionAST.h, строка 282 · prototype

```
SDF_API SdfVariableExpressionAST::operator bool() const
```

Комментарий исходника

```
Return true if this is a valid AST, false otherwise.
```

<a id="sym-780703"></a>

## SdfVariableExpressionAST::GetErrors

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/variableExpressionAST.h, строка 286 · prototype

```
SDF_API const std::vector<std::string> & SdfVariableExpressionAST::GetErrors() const
```

Комментарий исходника

```
Return list of errors encountered when parsing the expression
passed to the constructor.
```

<a id="sym-780704"></a>

## SdfVariableExpressionAST::GetRoot

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/variableExpressionAST.h, строка 292 · prototype

```
SDF_API SdfVariableExpressionASTNodes::Node * SdfVariableExpressionAST::GetRoot()
```

Комментарий исходника

```
Return the root node of the syntax tree corresponding to the
outermost expression if this is a valid AST or \c nullptr
otherwise. The returned pointer is valid for the lifetime of
its associated SdfVariableExpressionAST.
```

<a id="sym-780705"></a>

## SdfVariableExpressionAST::GetRoot

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/variableExpressionAST.h, строка 295 · prototype

```
SDF_API const SdfVariableExpressionASTNodes::Node * SdfVariableExpressionAST::GetRoot() const
```

Комментарий исходника

```
\overload
```

<a id="sym-780706"></a>

## SdfVariableExpressionAST::GetExpression

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/variableExpressionAST.h, строка 308 · prototype

```
SDF_API SdfVariableExpression SdfVariableExpressionAST::GetExpression() const
```

Комментарий исходника

```
Return the expression represented by this AST if this is a
valid AST or a default constructed SdfVariableExpression otherwise.

The expression string may be formatted differently than what
was in the original expression passed to the constructor.

The returned SdfVariableExpression may be an invalid expression
that cannot be evaluated, e.g. if the expression contains an
unrecognized function name. However, calling GetString on the
returned SdfVariableExpression will still return the expression
string for inspection.
```

<a id="sym-780707"></a>

## SdfVariantSetSpec::SDF_DECLARE_SPEC

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/variantSetSpec.h, строка 47 · prototype

```
SdfVariantSetSpec::SDF_DECLARE_SPEC(SdfVariantSetSpec,SdfSpec)
```

[Одноимённые определения макроса](macros.md#macro-1770)

<a id="sym-780708"></a>

## SdfVariantSetSpec::New

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/variantSetSpec.h, строка 57 · prototype

```
SDF_API SdfVariantSetSpecHandle SdfVariantSetSpec::New(const SdfPrimSpecHandle & prim,const std::string & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-780709"></a>

## SdfVariantSetSpec::New

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/variantSetSpec.h, строка 62 · prototype

```
SDF_API SdfVariantSetSpecHandle SdfVariantSetSpec::New(const SdfVariantSpecHandle & prim,const std::string & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-780710"></a>

## SdfVariantSetSpec::GetName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/variantSetSpec.h, строка 71 · prototype

```
SDF_API std::string SdfVariantSetSpec::GetName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-780711"></a>

## SdfVariantSetSpec::GetNameToken

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/variantSetSpec.h, строка 75 · prototype

```
SDF_API TfToken SdfVariantSetSpec::GetNameToken() const
```

Реализация для этой записи пока не установлена.

<a id="sym-780712"></a>

## SdfVariantSetSpec::GetOwner

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/variantSetSpec.h, строка 83 · prototype

```
SDF_API SdfSpecHandle SdfVariantSetSpec::GetOwner() const
```

Реализация для этой записи пока не установлена.

<a id="sym-780713"></a>

## SdfVariantSetSpec::GetVariants

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/variantSetSpec.h, строка 91 · prototype

```
SDF_API SdfVariantView SdfVariantSetSpec::GetVariants() const
```

Реализация для этой записи пока не установлена.

<a id="sym-780714"></a>

## SdfVariantSetSpec::GetVariantList

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/variantSetSpec.h, строка 95 · prototype

```
SDF_API SdfVariantSpecHandleVector SdfVariantSetSpec::GetVariantList() const
```

Реализация для этой записи пока не установлена.

<a id="sym-780715"></a>

## SdfVariantSetSpec::RemoveVariant

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/variantSetSpec.h, строка 102 · prototype

```
SDF_API void SdfVariantSetSpec::RemoveVariant(const SdfVariantSpecHandle & variant)
```

Реализация для этой записи пока не установлена.

<a id="sym-780716"></a>

## SDF_DECLARE_HANDLES

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/variantSpec.h, строка 21 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE SDF_DECLARE_HANDLES(SdfLayer)
```

[Одноимённые определения макроса](macros.md#macro-1769)

<a id="sym-780717"></a>

## SDF_DECLARE_HANDLES

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/variantSpec.h, строка 22 · prototype

```
SDF_DECLARE_HANDLES(SdfPrimSpec)
```

[Одноимённые определения макроса](macros.md#macro-1769)

<a id="sym-780718"></a>

## SDF_DECLARE_HANDLES

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/variantSpec.h, строка 23 · prototype

```
SDF_DECLARE_HANDLES(SdfVariantSpec)
```

[Одноимённые определения макроса](macros.md#macro-1769)

<a id="sym-780719"></a>

## SDF_DECLARE_HANDLES

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/variantSpec.h, строка 24 · prototype

```
SDF_DECLARE_HANDLES(SdfVariantSetSpec)
```

[Одноимённые определения макроса](macros.md#macro-1769)

<a id="sym-780720"></a>

## SdfVariantSpec::SDF_DECLARE_SPEC

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/variantSpec.h, строка 40 · prototype

```
SdfVariantSpec::SDF_DECLARE_SPEC(SdfVariantSpec,SdfSpec)
```

[Одноимённые определения макроса](macros.md#macro-1770)

<a id="sym-780721"></a>

## SdfVariantSpec::New

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/variantSpec.h, строка 49 · prototype

```
SDF_API SdfVariantSpecHandle SdfVariantSpec::New(const SdfVariantSetSpecHandle & owner,const std::string & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-780722"></a>

## SdfVariantSpec::GetName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/variantSpec.h, строка 59 · prototype

```
SDF_API std::string SdfVariantSpec::GetName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-780723"></a>

## SdfVariantSpec::GetNameToken

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/variantSpec.h, строка 63 · prototype

```
SDF_API TfToken SdfVariantSpec::GetNameToken() const
```

Реализация для этой записи пока не установлена.

<a id="sym-780724"></a>

## SdfVariantSpec::GetOwner

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/variantSpec.h, строка 71 · prototype

```
SDF_API SdfVariantSetSpecHandle SdfVariantSpec::GetOwner() const
```

Реализация для этой записи пока не установлена.

<a id="sym-780725"></a>

## SdfVariantSpec::GetPrimSpec

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/variantSpec.h, строка 75 · prototype

```
SDF_API SdfPrimSpecHandle SdfVariantSpec::GetPrimSpec() const
```

Реализация для этой записи пока не установлена.

<a id="sym-780726"></a>

## SdfVariantSpec::GetVariantSets

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/variantSpec.h, строка 82 · prototype

```
SDF_API SdfVariantSetsProxy SdfVariantSpec::GetVariantSets() const
```

Реализация для этой записи пока не установлена.

<a id="sym-780727"></a>

## SdfVariantSpec::GetVariantNames

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/variantSpec.h, строка 86 · prototype

```
SDF_API std::vector<std::string> SdfVariantSpec::GetVariantNames(const std::string & name) const
```

Реализация для этой записи пока не установлена.

<a id="sym-780728"></a>

## SdfCreateVariantInLayer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/variantSpec.h, строка 101 · prototype

```
SDF_API SdfVariantSpecHandle SdfCreateVariantInLayer(const SdfLayerHandle & layer,const SdfPath & primPath,const std::string & variantSetName,const std::string & variantName)
```

Комментарий исходника

```
Convenience function to create a variant spec for a given variant set and
a prim at the given path with.

The function creates the prim spec if it doesn't exist already and any
necessary parent prims, in the given layer.

It adds the variant set to the variant set list if it doesn't already exist.

It creates a variant spec with the given name under the specified variant
set if it doesn't already exist.
```

<a id="sym-780729"></a>

## SdfZipFile::Open

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/zipFile.h, строка 49 · prototype

```
SDF_API SdfZipFile SdfZipFile::Open(const std::string & filePath)
```

Реализация для этой записи пока не установлена.

<a id="sym-780730"></a>

## SdfZipFile::Open

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/zipFile.h, строка 54 · prototype

```
SDF_API SdfZipFile SdfZipFile::Open(const std::shared_ptr<ArAsset> & asset)
```

Реализация для этой записи пока не установлена.

<a id="sym-780731"></a>

## SdfZipFile::SdfZipFile

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/zipFile.h, строка 58 · prototype

```
SDF_API SdfZipFile::SdfZipFile()
```

Реализация для этой записи пока не установлена.

<a id="sym-780732"></a>

## SdfZipFile::~SdfZipFile

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/zipFile.h, строка 61 · prototype

```
SDF_API SdfZipFile::~SdfZipFile()
```

Реализация для этой записи пока не установлена.

<a id="sym-780733"></a>

## SdfZipFile::operator bool

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/zipFile.h, строка 65 · function

```
SDF_API SdfZipFile::operator bool() const
```

Границы Ctags · строки 65–65

```
65 Возвращает static_cast<bool>(_impl)
```

<a id="sym-780734"></a>

## SdfZipFile::Iterator::_ArrowProxy::_ArrowProxy

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/zipFile.h, строка 106 · function

```
SdfZipFile::Iterator::_ArrowProxy::_ArrowProxy(const std::string & s)
```

AST · строки 106–106

```
106 Инициализирует — : _s(s)
106 Пустое тело функции.
```

<a id="sym-780735"></a>

## SdfZipFile::Iterator::_ArrowProxy::operator ->

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/zipFile.h, строка 107 · function

```
const std::string * SdfZipFile::Iterator::_ArrowProxy::operator ->() const
```

Применяет унарный оператор & к _s и возвращает результат.

AST · строки 107–107

```
107 Возвращает &_s
```

<a id="sym-780736"></a>

## SdfZipFile::Iterator::Iterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/zipFile.h, строка 114 · prototype

```
SDF_API SdfZipFile::Iterator::Iterator()
```

Реализация для этой записи пока не установлена.

<a id="sym-780737"></a>

## SdfZipFile::Iterator::~Iterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/zipFile.h, строка 117 · prototype

```
SDF_API SdfZipFile::Iterator::~Iterator()
```

Реализация для этой записи пока не установлена.

<a id="sym-780738"></a>

## SdfZipFile::Iterator::Iterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/zipFile.h, строка 120 · prototype

```
SDF_API SdfZipFile::Iterator::Iterator(const Iterator & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-780739"></a>

## SdfZipFile::Iterator::Iterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/zipFile.h, строка 123 · prototype

```
SDF_API SdfZipFile::Iterator::Iterator(Iterator && rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-780740"></a>

## SdfZipFile::Iterator::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/zipFile.h, строка 126 · prototype

```
SDF_API Iterator & SdfZipFile::Iterator::operator =(const Iterator & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-780741"></a>

## SdfZipFile::Iterator::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/zipFile.h, строка 129 · prototype

```
SDF_API Iterator & SdfZipFile::Iterator::operator =(Iterator && rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-780742"></a>

## SdfZipFile::Iterator::operator ++

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/zipFile.h, строка 138 · prototype

```
SDF_API Iterator & SdfZipFile::Iterator::operator ++()
```

Реализация для этой записи пока не установлена.

<a id="sym-780743"></a>

## SdfZipFile::Iterator::operator ++

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/zipFile.h, строка 140 · prototype

```
SDF_API Iterator SdfZipFile::Iterator::operator ++(int)
```

Реализация для этой записи пока не установлена.

<a id="sym-780744"></a>

## SdfZipFile::Iterator::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/zipFile.h, строка 143 · prototype

```
SDF_API bool SdfZipFile::Iterator::operator ==(const Iterator & rhs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-780745"></a>

## SdfZipFile::Iterator::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/zipFile.h, строка 145 · prototype

```
SDF_API bool SdfZipFile::Iterator::operator !=(const Iterator & rhs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-780746"></a>

## SdfZipFile::Iterator::operator *

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/zipFile.h, строка 149 · prototype

```
SDF_API reference SdfZipFile::Iterator::operator *() const
```

Реализация для этой записи пока не установлена.

<a id="sym-780747"></a>

## SdfZipFile::Iterator::operator ->

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/zipFile.h, строка 153 · prototype

```
SDF_API pointer SdfZipFile::Iterator::operator ->() const
```

Реализация для этой записи пока не установлена.

<a id="sym-780748"></a>

## SdfZipFile::Iterator::GetFile

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/zipFile.h, строка 162 · prototype

```
SDF_API const char * SdfZipFile::Iterator::GetFile() const
```

Реализация для этой записи пока не установлена.

<a id="sym-780749"></a>

## SdfZipFile::Iterator::GetFileInfo

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/zipFile.h, строка 167 · prototype

```
SDF_API FileInfo SdfZipFile::Iterator::GetFileInfo() const
```

Реализация для этой записи пока не установлена.

<a id="sym-780750"></a>

## SdfZipFile::Iterator::Iterator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/zipFile.h, строка 171 · prototype

```
SdfZipFile::Iterator::Iterator(const _Impl * impl,size_t offset=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-780751"></a>

## SdfZipFile::begin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/zipFile.h, строка 179 · prototype

```
SDF_API Iterator SdfZipFile::begin() const
```

Реализация для этой записи пока не установлена.

<a id="sym-780752"></a>

## SdfZipFile::cbegin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/zipFile.h, строка 182 · function

```
Iterator SdfZipFile::cbegin() const
```

Возвращает результат begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 182–182

```
182 Возвращает begin()
```

<a id="sym-780753"></a>

## SdfZipFile::end

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/zipFile.h, строка 186 · prototype

```
SDF_API Iterator SdfZipFile::end() const
```

Реализация для этой записи пока не установлена.

<a id="sym-780754"></a>

## SdfZipFile::cend

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/zipFile.h, строка 189 · function

```
Iterator SdfZipFile::cend() const
```

Возвращает результат end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 189–189

```
189 Возвращает end()
```

<a id="sym-780755"></a>

## SdfZipFile::Find

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/zipFile.h, строка 194 · prototype

```
SDF_API Iterator SdfZipFile::Find(const std::string & path) const
```

Реализация для этой записи пока не установлена.

<a id="sym-780756"></a>

## SdfZipFile::DumpContents

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/zipFile.h, строка 199 · prototype

```
SDF_API void SdfZipFile::DumpContents() const
```

Реализация для этой записи пока не установлена.

<a id="sym-780757"></a>

## SdfZipFile::SdfZipFile

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/zipFile.h, строка 202 · prototype

```
SdfZipFile::SdfZipFile(std::shared_ptr<_Impl> && impl)
```

Реализация для этой записи пока не установлена.

<a id="sym-780758"></a>

## SdfZipFileWriter::CreateNew

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/zipFile.h, строка 224 · prototype

```
SDF_API SdfZipFileWriter SdfZipFileWriter::CreateNew(const std::string & filePath)
```

Реализация для этой записи пока не установлена.

<a id="sym-780759"></a>

## SdfZipFileWriter::SdfZipFileWriter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/zipFile.h, строка 228 · prototype

```
SDF_API SdfZipFileWriter::SdfZipFileWriter()
```

Реализация для этой записи пока не установлена.

<a id="sym-780760"></a>

## SdfZipFileWriter::~SdfZipFileWriter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/zipFile.h, строка 232 · prototype

```
SDF_API SdfZipFileWriter::~SdfZipFileWriter()
```

Реализация для этой записи пока не установлена.

<a id="sym-780761"></a>

## SdfZipFileWriter::SdfZipFileWriter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/zipFile.h, строка 234 · prototype

```
SdfZipFileWriter::SdfZipFileWriter(const SdfZipFileWriter &)
```

Явное объявление · строки 234–234

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-780762"></a>

## SdfZipFileWriter::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/zipFile.h, строка 235 · prototype

```
SdfZipFileWriter & SdfZipFileWriter::operator =(const SdfZipFileWriter &)
```

Явное объявление · строки 235–235

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-780763"></a>

## SdfZipFileWriter::SdfZipFileWriter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/zipFile.h, строка 238 · prototype

```
SDF_API SdfZipFileWriter::SdfZipFileWriter(SdfZipFileWriter && rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-780764"></a>

## SdfZipFileWriter::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/zipFile.h, строка 240 · prototype

```
SDF_API SdfZipFileWriter & SdfZipFileWriter::operator =(SdfZipFileWriter && rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-780765"></a>

## SdfZipFileWriter::operator bool

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/zipFile.h, строка 244 · function

```
SDF_API SdfZipFileWriter::operator bool() const
```

Границы Ctags · строки 244–244

```
244 Возвращает static_cast<bool>(_impl)
```

<a id="sym-780766"></a>

## SdfZipFileWriter::AddFile

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/zipFile.h, строка 256 · prototype

```
SDF_API std::string SdfZipFileWriter::AddFile(const std::string & filePath,const std::string & filePathInArchive=std::string ())
```

Реализация для этой записи пока не установлена.

<a id="sym-780767"></a>

## SdfZipFileWriter::Save

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/zipFile.h, строка 263 · prototype

```
SDF_API bool SdfZipFileWriter::Save()
```

Реализация для этой записи пока не установлена.

<a id="sym-780768"></a>

## SdfZipFileWriter::Discard

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/zipFile.h, строка 269 · prototype

```
SDF_API void SdfZipFileWriter::Discard()
```

Реализация для этой записи пока не установлена.

<a id="sym-780769"></a>

## SdfZipFileWriter::SdfZipFileWriter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdf/zipFile.h, строка 273 · prototype

```
SdfZipFileWriter::SdfZipFileWriter(std::unique_ptr<_Impl> && impl)
```

Реализация для этой записи пока не установлена.

<a id="sym-780770"></a>

## TF_DEBUG_CODES

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/debugCodes.h, строка 16 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_DEBUG_CODES(SDR_DISCOVERY,SDR_PARSING,SDR_INFO,SDR_STATS,SDR_DEBUG,SDR_TYPE_CONFORMANCE)
```

[Одноимённые определения макроса](macros.md#macro-1863)

<a id="sym-780771"></a>

## SdrGetIdentifierString

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/declare.h, строка 33 · function

```
const std::string & SdrGetIdentifierString(const SdrIdentifier & id)
```

Возвращает результат id.GetString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–33

```
33 Возвращает id.GetString()
```

<a id="sym-780772"></a>

## SdrVersion::SdrVersion

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/declare.h, строка 71 · prototype

```
SDR_API SdrVersion::SdrVersion()
```

Явное объявление · строки 71–71

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-780773"></a>

## SdrVersion::SdrVersion

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/declare.h, строка 76 · prototype

```
SDR_API SdrVersion::SdrVersion(int major,int minor=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-780774"></a>

## SdrVersion::SdrVersion

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/declare.h, строка 80 · prototype

```
SDR_API SdrVersion::SdrVersion(const std::string & x)
```

Реализация для этой записи пока не установлена.

<a id="sym-780775"></a>

## SdrVersion::GetAsDefault

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/declare.h, строка 85 · function

```
SDR_API SdrVersion SdrVersion::GetAsDefault() const
```

Возвращает результат SdrVersion с аргументами *this, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–88

```
87 Возвращает SdrVersion(*this, true)
```

<a id="sym-780776"></a>

## SdrVersion::GetMajor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/declare.h, строка 92 · function

```
SDR_API int SdrVersion::GetMajor() const
```

AST · строки 92–92

```
92 Возвращает _major
```

<a id="sym-780777"></a>

## SdrVersion::GetMinor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/declare.h, строка 95 · function

```
SDR_API int SdrVersion::GetMinor() const
```

AST · строки 95–95

```
95 Возвращает _minor
```

<a id="sym-780778"></a>

## SdrVersion::IsDefault

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/declare.h, строка 98 · function

```
SDR_API bool SdrVersion::IsDefault() const
```

AST · строки 98–98

```
98 Возвращает _isDefault
```

<a id="sym-780779"></a>

## SdrVersion::GetString

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/declare.h, строка 102 · prototype

```
SDR_API std::string SdrVersion::GetString() const
```

Реализация для этой записи пока не установлена.

<a id="sym-780780"></a>

## SdrVersion::GetStringSuffix

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/declare.h, строка 106 · prototype

```
SDR_API std::string SdrVersion::GetStringSuffix() const
```

Реализация для этой записи пока не установлена.

<a id="sym-780781"></a>

## SdrVersion::GetHash

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/declare.h, строка 110 · function

```
SDR_API std::size_t SdrVersion::GetHash() const
```

Возвращает результат TfHash::Combine с аргументами _major, _minor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 110–113

```
112 Возвращает TfHash::Combine(_major, _minor)
```

<a id="sym-780782"></a>

## SdrVersion::operator bool

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/declare.h, строка 117 · function

```
SDR_API SdrVersion::operator bool() const
```

Границы Ctags · строки 117–120

```
119 Возвращает !!*this
```

<a id="sym-780783"></a>

## SdrVersion::operator !

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/declare.h, строка 124 · function

```
SDR_API bool SdrVersion::operator !() const
```

AST · строки 124–127

```
126 Возвращает _major == 0 && _minor == 0
```

<a id="sym-780784"></a>

## operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/declare.h, строка 131 · function

```
SDR_API bool operator ==(const SdrVersion & lhs,const SdrVersion & rhs)
```

AST · строки 131–134

```
133 Возвращает lhs._major == rhs._major && lhs._minor == rhs._minor
```

<a id="sym-780785"></a>

## operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/declare.h, строка 138 · function

```
SDR_API bool operator !=(const SdrVersion & lhs,const SdrVersion & rhs)
```

AST · строки 138–141

```
140 Возвращает !(lhs == rhs)
```

<a id="sym-780786"></a>

## operator <

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/declare.h, строка 145 · function

```
SDR_API bool operator <(const SdrVersion & lhs,const SdrVersion & rhs)
```

AST · строки 145–149

```
147 Возвращает lhs._major < rhs._major || (lhs._major == rhs._major && lhs._minor < rhs._minor)
```

<a id="sym-780787"></a>

## operator <=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/declare.h, строка 153 · function

```
SDR_API bool operator <=(const SdrVersion & lhs,const SdrVersion & rhs)
```

AST · строки 153–157

```
155 Возвращает lhs._major < rhs._major || (lhs._major == rhs._major && lhs._minor <= rhs._minor)
```

<a id="sym-780788"></a>

## operator >

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/declare.h, строка 161 · function

```
SDR_API bool operator >(const SdrVersion & lhs,const SdrVersion & rhs)
```

AST · строки 161–164

```
163 Возвращает !(lhs <= rhs)
```

<a id="sym-780789"></a>

## operator >=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/declare.h, строка 168 · function

```
SDR_API bool operator >=(const SdrVersion & lhs,const SdrVersion & rhs)
```

AST · строки 168–171

```
170 Возвращает !(lhs < rhs)
```

<a id="sym-780790"></a>

## SdrVersion::SdrVersion

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/declare.h, строка 174 · function

```
SdrVersion::SdrVersion(const SdrVersion & x,bool)
```

AST · строки 174–175

```
175 Инициализирует — : _major(x._major), _minor(x._minor), _isDefault(true)
175 Пустое тело функции.
```

<a id="sym-780791"></a>

## TF_DECLARE_WEAK_AND_REF_PTRS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/discoveryPlugin.h, строка 33 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_DECLARE_WEAK_AND_REF_PTRS(SdrDiscoveryPluginContext)
```

[Одноимённые определения макроса](macros.md#macro-1866)

<a id="sym-780792"></a>

## SdrDiscoveryPluginContext::~SdrDiscoveryPluginContext

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/discoveryPlugin.h, строка 41 · prototype

```
SDR_API SdrDiscoveryPluginContext::~SdrDiscoveryPluginContext()
```

Явное объявление · строки 41–41

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-780793"></a>

## SdrDiscoveryPluginContext::GetSourceType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/discoveryPlugin.h, строка 44 · prototype

```
SDR_API TfToken SdrDiscoveryPluginContext::GetSourceType(const TfToken & discoveryType) const
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-780794"></a>

## TF_DECLARE_WEAK_AND_REF_PTRS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/discoveryPlugin.h, строка 47 · prototype

```
TF_DECLARE_WEAK_AND_REF_PTRS(SdrDiscoveryPlugin)
```

[Одноимённые определения макроса](macros.md#macro-1866)

<a id="sym-780795"></a>

## SdrDiscoveryPlugin::SdrDiscoveryPlugin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/discoveryPlugin.h, строка 129 · prototype

```
SDR_API SdrDiscoveryPlugin::SdrDiscoveryPlugin()
```

Реализация для этой записи пока не установлена.

<a id="sym-780796"></a>

## SdrDiscoveryPlugin::~SdrDiscoveryPlugin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/discoveryPlugin.h, строка 131 · prototype

```
SDR_API SdrDiscoveryPlugin::~SdrDiscoveryPlugin()
```

Реализация для этой записи пока не установлена.

<a id="sym-780797"></a>

## SdrDiscoveryPlugin::DiscoverShaderNodes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/discoveryPlugin.h, строка 136 · prototype

```
SDR_API SdrShaderNodeDiscoveryResultVec SdrDiscoveryPlugin::DiscoverShaderNodes(const Context &)
```

Явное объявление · строки 136–136

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-780798"></a>

## SdrDiscoveryPlugin::GetSearchURIs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/discoveryPlugin.h, строка 141 · prototype

```
SDR_API const SdrStringVec & SdrDiscoveryPlugin::GetSearchURIs() const
```

Явное объявление · строки 141–141

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-780799"></a>

## SdrDiscoveryPluginFactoryBase::New

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/discoveryPlugin.h, строка 151 · prototype

```
SDR_API SdrDiscoveryPluginRefPtr SdrDiscoveryPluginFactoryBase::New() const
```

Явное объявление · строки 151–151

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-780800"></a>

## SdrDiscoveryPluginFactory::New

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/discoveryPlugin.h, строка 158 · function

```
SdrDiscoveryPluginRefPtr SdrDiscoveryPluginFactory::New() const
```

Возвращает результат TfCreateRefPtr с аргументами new T. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 158–161

```
160 Возвращает TfCreateRefPtr(new T)
```

<a id="sym-780801"></a>

## TF_DECLARE_WEAK_AND_REF_PTRS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/filesystemDiscovery.h, строка 21 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_DECLARE_WEAK_AND_REF_PTRS(_SdrFilesystemDiscoveryPlugin)
```

[Одноимённые определения макроса](macros.md#macro-1866)

<a id="sym-780802"></a>

## _SdrFilesystemDiscoveryPlugin::_SdrFilesystemDiscoveryPlugin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/filesystemDiscovery.h, строка 54 · prototype

```
SDR_API _SdrFilesystemDiscoveryPlugin::_SdrFilesystemDiscoveryPlugin()
```

Реализация для этой записи пока не установлена.

<a id="sym-780803"></a>

## _SdrFilesystemDiscoveryPlugin::_SdrFilesystemDiscoveryPlugin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/filesystemDiscovery.h, строка 60 · prototype

```
SDR_API _SdrFilesystemDiscoveryPlugin::_SdrFilesystemDiscoveryPlugin(Filter filter)
```

Реализация для этой записи пока не установлена.

<a id="sym-780804"></a>

## _SdrFilesystemDiscoveryPlugin::~_SdrFilesystemDiscoveryPlugin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/filesystemDiscovery.h, строка 64 · function

```
SDR_API _SdrFilesystemDiscoveryPlugin::~_SdrFilesystemDiscoveryPlugin()
```

AST · строки 64–64

```
64 Пустое тело функции.
```

<a id="sym-780805"></a>

## _SdrFilesystemDiscoveryPlugin::DiscoverShaderNodes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/filesystemDiscovery.h, строка 69 · prototype

```
SDR_API SdrShaderNodeDiscoveryResultVec _SdrFilesystemDiscoveryPlugin::DiscoverShaderNodes(const Context &)
```

Реализация для этой записи пока не установлена.

<a id="sym-780806"></a>

## _SdrFilesystemDiscoveryPlugin::GetSearchURIs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/filesystemDiscovery.h, строка 74 · function

```
SDR_API const SdrStringVec & _SdrFilesystemDiscoveryPlugin::GetSearchURIs() const
```

Границы Ctags · строки 74–74

```
74 Возвращает _searchPaths
```

<a id="sym-780807"></a>

## SdrFsHelpersSplitShaderIdentifier

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/filesystemDiscoveryHelpers.h, строка 59 · prototype

```
SDR_API bool SdrFsHelpersSplitShaderIdentifier(const TfToken & identifier,TfToken * family,TfToken * name,SdrVersion * version)
```

Реализация для этой записи пока не установлена.

<a id="sym-780808"></a>

## SdrFsHelpersDiscoverShaderNodes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/filesystemDiscoveryHelpers.h, строка 85 · prototype

```
SDR_API SdrShaderNodeDiscoveryResultVec SdrFsHelpersDiscoverShaderNodes(const SdrStringVec & searchPaths,const SdrStringVec & allowedExtensions,bool followSymlinks=true,const SdrDiscoveryPluginContext * context=nullptr,const SdrParseIdentifierFn & parseIdentifierFn=SdrFsHelpersSplitShaderIdentifier)
```

Реализация для этой записи пока не установлена.

<a id="sym-780809"></a>

## SdrFsHelpersDiscoverFiles

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/filesystemDiscoveryHelpers.h, строка 118 · prototype

```
SDR_API SdrDiscoveryUriVec SdrFsHelpersDiscoverFiles(const SdrStringVec & searchPaths,const SdrStringVec & allowedExtensions,bool followSymlinks=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-780810"></a>

## SdrParserPlugin::SdrParserPlugin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/parserPlugin.h, строка 113 · prototype

```
SDR_API SdrParserPlugin::SdrParserPlugin()
```

Реализация для этой записи пока не установлена.

<a id="sym-780811"></a>

## SdrParserPlugin::~SdrParserPlugin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/parserPlugin.h, строка 115 · prototype

```
SDR_API SdrParserPlugin::~SdrParserPlugin()
```

Реализация для этой записи пока не установлена.

<a id="sym-780812"></a>

## SdrParserPlugin::ParseShaderNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/parserPlugin.h, строка 121 · prototype

```
SDR_API SdrShaderNodeUniquePtr SdrParserPlugin::ParseShaderNode(const SdrShaderNodeDiscoveryResult & discoveryResult)
```

Явное объявление · строки 121–121

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-780813"></a>

## SdrParserPlugin::GetDiscoveryTypes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/parserPlugin.h, строка 132 · prototype

```
SDR_API const SdrTokenVec & SdrParserPlugin::GetDiscoveryTypes() const
```

Явное объявление · строки 132–132

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-780814"></a>

## SdrParserPlugin::GetSourceType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/parserPlugin.h, строка 141 · prototype

```
SDR_API const TfToken & SdrParserPlugin::GetSourceType() const
```

Явное объявление · строки 141–141

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-780815"></a>

## SdrParserPlugin::GetInvalidShaderNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/parserPlugin.h, строка 147 · prototype

```
SDR_API SdrShaderNodeUniquePtr SdrParserPlugin::GetInvalidShaderNode(const SdrShaderNodeDiscoveryResult & dr)
```

Реализация для этой записи пока не установлена.

<a id="sym-780816"></a>

## SdrParserPluginFactoryBase::New

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/parserPlugin.h, строка 156 · prototype

```
SdrParserPlugin * SdrParserPluginFactoryBase::New() const
```

Явное объявление · строки 156–156

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-780817"></a>

## SdrParserPluginFactory::New

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/parserPlugin.h, строка 163 · function

```
SdrParserPlugin * SdrParserPluginFactory::New() const
```

AST · строки 163–166

```
165 Возвращает new T
```

<a id="sym-780818"></a>

## SdrRegistry::GetInstance

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/registry.h, строка 57 · prototype

```
SDR_API SdrRegistry & SdrRegistry::GetInstance()
```

Реализация для этой записи пока не установлена.

<a id="sym-780819"></a>

## SdrRegistry::SetExtraDiscoveryPlugins

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/registry.h, строка 67 · prototype

```
SDR_API void SdrRegistry::SetExtraDiscoveryPlugins(DiscoveryPluginRefPtrVec plugins)
```

Реализация для этой записи пока не установлена.

<a id="sym-780820"></a>

## SdrRegistry::SetExtraDiscoveryPlugins

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/registry.h, строка 77 · prototype

```
SDR_API void SdrRegistry::SetExtraDiscoveryPlugins(const std::vector<TfType> & pluginTypes)
```

Реализация для этой записи пока не установлена.

<a id="sym-780821"></a>

## SdrRegistry::AddDiscoveryResult

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/registry.h, строка 88 · prototype

```
SDR_API void SdrRegistry::AddDiscoveryResult(SdrShaderNodeDiscoveryResult && discoveryResult)
```

Реализация для этой записи пока не установлена.

<a id="sym-780822"></a>

## SdrRegistry::AddDiscoveryResult

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/registry.h, строка 95 · prototype

```
SDR_API void SdrRegistry::AddDiscoveryResult(const SdrShaderNodeDiscoveryResult & discoveryResult)
```

Реализация для этой записи пока не установлена.

<a id="sym-780823"></a>

## SdrRegistry::SetExtraParserPlugins

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/registry.h, строка 105 · prototype

```
SDR_API void SdrRegistry::SetExtraParserPlugins(const std::vector<TfType> & pluginTypes)
```

Реализация для этой записи пока не установлена.

<a id="sym-780824"></a>

## SdrRegistry::GetSearchURIs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/registry.h, строка 112 · prototype

```
SDR_API SdrStringVec SdrRegistry::GetSearchURIs() const
```

Реализация для этой записи пока не установлена.

<a id="sym-780825"></a>

## SdrRegistry::GetShaderNodeIdentifiers

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/registry.h, строка 123 · prototype

```
SDR_API SdrIdentifierVec SdrRegistry::GetShaderNodeIdentifiers(const TfToken & family=TfToken (),SdrVersionFilter filter=SdrVersionFilterDefaultOnly) const
```

Реализация для этой записи пока не установлена.

<a id="sym-780826"></a>

## SdrRegistry::GetShaderNodeNames

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/registry.h, строка 134 · prototype

```
SDR_API SdrStringVec SdrRegistry::GetShaderNodeNames(const TfToken & family=TfToken ()) const
```

Реализация для этой записи пока не установлена.

<a id="sym-780827"></a>

## SdrRegistry::GetShaderNodeByIdentifier

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/registry.h, строка 158 · prototype

```
SDR_API SdrShaderNodeConstPtr SdrRegistry::GetShaderNodeByIdentifier(const SdrIdentifier & identifier,const SdrTokenVec & typePriority=SdrTokenVec ())
```

Реализация для этой записи пока не установлена.

<a id="sym-780828"></a>

## SdrRegistry::GetShaderNodeByIdentifierAndType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/registry.h, строка 165 · prototype

```
SDR_API SdrShaderNodeConstPtr SdrRegistry::GetShaderNodeByIdentifierAndType(const SdrIdentifier & identifier,const TfToken & nodeType)
```

Реализация для этой записи пока не установлена.

<a id="sym-780829"></a>

## SdrRegistry::GetShaderNodeByName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/registry.h, строка 180 · prototype

```
SDR_API SdrShaderNodeConstPtr SdrRegistry::GetShaderNodeByName(const std::string & name,const SdrTokenVec & typePriority=SdrTokenVec (),SdrVersionFilter filter=SdrVersionFilterDefaultOnly)
```

Реализация для этой записи пока не установлена.

<a id="sym-780830"></a>

## SdrRegistry::GetShaderNodeByNameAndType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/registry.h, строка 194 · prototype

```
SDR_API SdrShaderNodeConstPtr SdrRegistry::GetShaderNodeByNameAndType(const std::string & name,const TfToken & nodeType,SdrVersionFilter filter=SdrVersionFilterDefaultOnly)
```

Реализация для этой записи пока не установлена.

<a id="sym-780831"></a>

## SdrRegistry::GetShaderNodeFromAsset

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/registry.h, строка 222 · prototype

```
SDR_API SdrShaderNodeConstPtr SdrRegistry::GetShaderNodeFromAsset(const SdfAssetPath & shaderAsset,const SdrTokenMap & metadata=SdrTokenMap (),const TfToken & subIdentifier=TfToken (),const TfToken & sourceType=TfToken ())
```

Реализация для этой записи пока не установлена.

<a id="sym-780832"></a>

## SdrRegistry::GetShaderNodeFromSourceCode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/registry.h, строка 244 · prototype

```
SDR_API SdrShaderNodeConstPtr SdrRegistry::GetShaderNodeFromSourceCode(const std::string & sourceCode,const TfToken & sourceType,const SdrTokenMap & metadata=SdrTokenMap ())
```

Реализация для этой записи пока не установлена.

<a id="sym-780833"></a>

## SdrRegistry::GetShaderNodesByIdentifier

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/registry.h, строка 253 · prototype

```
SDR_API SdrShaderNodePtrVec SdrRegistry::GetShaderNodesByIdentifier(const SdrIdentifier & identifier)
```

Реализация для этой записи пока не установлена.

<a id="sym-780834"></a>

## SdrRegistry::GetShaderNodesByName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/registry.h, строка 260 · prototype

```
SDR_API SdrShaderNodePtrVec SdrRegistry::GetShaderNodesByName(const std::string & name,SdrVersionFilter filter=SdrVersionFilterDefaultOnly)
```

Реализация для этой записи пока не установлена.

<a id="sym-780835"></a>

## SdrRegistry::GetShaderNodesByFamily

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/registry.h, строка 271 · prototype

```
SDR_API SdrShaderNodePtrVec SdrRegistry::GetShaderNodesByFamily(const TfToken & family=TfToken (),SdrVersionFilter filter=SdrVersionFilterDefaultOnly)
```

Реализация для этой записи пока не установлена.

<a id="sym-780836"></a>

## SdrRegistry::GetAllShaderNodes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/registry.h, строка 284 · prototype

```
SDR_API SdrShaderNodePtrVec SdrRegistry::GetAllShaderNodes()
```

Реализация для этой записи пока не установлена.

<a id="sym-780837"></a>

## SdrRegistry::GetAllShaderNodeSourceTypes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/registry.h, строка 298 · prototype

```
SDR_API SdrTokenVec SdrRegistry::GetAllShaderNodeSourceTypes() const
```

Реализация для этой записи пока не установлена.

<a id="sym-780838"></a>

## SdrRegistry::RunQuery

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/registry.h, строка 306 · prototype

```
SDR_API SdrShaderNodeQueryResult SdrRegistry::RunQuery(const SdrShaderNodeQuery & query)
```

Реализация для этой записи пока не установлена.

<a id="sym-780839"></a>

## SdrRegistry::ParseAll

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/registry.h, строка 315 · prototype

```
SDR_API void SdrRegistry::ParseAll()
```

Реализация для этой записи пока не установлена.

<a id="sym-780840"></a>

## SdrRegistry::SdrRegistry

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/registry.h, строка 320 · prototype

```
SdrRegistry::SdrRegistry(const SdrRegistry &)
```

Явное объявление · строки 320–320

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-780841"></a>

## SdrRegistry::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/registry.h, строка 321 · prototype

```
SdrRegistry & SdrRegistry::operator =(const SdrRegistry &)
```

Явное объявление · строки 321–321

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-780842"></a>

## SdrRegistry::SdrRegistry

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/registry.h, строка 324 · prototype

```
SDR_API SdrRegistry::SdrRegistry()
```

Реализация для этой записи пока не установлена.

<a id="sym-780843"></a>

## SdrRegistry::~SdrRegistry

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/registry.h, строка 327 · prototype

```
SDR_API SdrRegistry::~SdrRegistry()
```

Реализация для этой записи пока не установлена.

<a id="sym-780844"></a>

## SdrRegistry::_RunDiscoveryPlugins

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/registry.h, строка 370 · prototype

```
void SdrRegistry::_RunDiscoveryPlugins(const DiscoveryPluginRefPtrVec & discoveryPlugins)
```

Комментарий исходника

```
Runs each discovery plugin provided and adds the results to the
internal discovery result maps
```

<a id="sym-780845"></a>

## SdrRegistry::_AddDiscoveryResultNoLock

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/registry.h, строка 375 · prototype

```
void SdrRegistry::_AddDiscoveryResultNoLock(SdrShaderNodeDiscoveryResult && dr)
```

Комментарий исходника

```
Takes the discovery and puts in the maps that hold the discovery
results, keeping them in sync.
```

<a id="sym-780846"></a>

## SdrRegistry::_FindAndInstantiateDiscoveryPlugins

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/registry.h, строка 378 · prototype

```
void SdrRegistry::_FindAndInstantiateDiscoveryPlugins()
```

Комментарий исходника

```
Finds and instantiates the discovery plugins
```

<a id="sym-780847"></a>

## SdrRegistry::_FindAndInstantiateParserPlugins

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/registry.h, строка 381 · prototype

```
void SdrRegistry::_FindAndInstantiateParserPlugins()
```

Комментарий исходника

```
Finds and instantiates the parser plugins
```

<a id="sym-780848"></a>

## SdrRegistry::_InstantiateParserPlugins

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/registry.h, строка 385 · prototype

```
void SdrRegistry::_InstantiateParserPlugins(const std::set<TfType> & parserPluginTypes)
```

Комментарий исходника

```
Instantiates the specified parser plugins and adds them to
the registry.
```

<a id="sym-780849"></a>

## SdrRegistry::_ParseNodeFromAssetOrSourceCode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/registry.h, строка 392 · prototype

```
SdrShaderNodeConstPtr SdrRegistry::_ParseNodeFromAssetOrSourceCode(SdrParserPlugin & parser,SdrShaderNodeDiscoveryResult && dr)
```

Комментарий исходника

```
Parses the node for the discovery result if adding it to the node map if
able and adds the discovery result to the discovery result maps.
Intended for the GetShadeNodeFromAsset and GetShaderNodeFromSourceCode
APIs which can add nodes that don't already appear in the discovery
results.
```

<a id="sym-780850"></a>

## SdrRegistry::_GetNodeInIdentifierRangeWithSourceType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/registry.h, строка 397 · prototype

```
SdrShaderNodeConstPtr SdrRegistry::_GetNodeInIdentifierRangeWithSourceType(_DiscoveryResultsByIdentifierRange range,const TfToken & sourceType)
```

Комментарий исходника

```
Implementation helper for getting the first node of the given sourceType
in the range of node discovery results for a paricular identifier.
```

<a id="sym-780851"></a>

## SdrRegistry::_GetNodeInNameRangeWithSourceType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/registry.h, строка 403 · prototype

```
SdrShaderNodeConstPtr SdrRegistry::_GetNodeInNameRangeWithSourceType(_DiscoveryResultPtrsByNameRange range,const TfToken & sourceType,SdrVersionFilter filter)
```

Комментарий исходника

```
Implementation helper for getting the first node of the given sourceType
and matching the given version filter in the range of node discovery
results for a paricular name.
```

<a id="sym-780852"></a>

## SdrRegistry::_FindNodeInCache

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/registry.h, строка 408 · prototype

```
SdrShaderNodeConstPtr SdrRegistry::_FindNodeInCache(const _ShaderNodeMapKey & key) const
```

Комментарий исходника

```
Thread-safe find of a shader node in the cache by key.
```

<a id="sym-780853"></a>

## SdrRegistry::_InsertNodeInCache

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/registry.h, строка 415 · prototype

```
SdrShaderNodeConstPtr SdrRegistry::_InsertNodeInCache(_ShaderNodeMapKey && key,SdrShaderNodeUniquePtr && node)
```

Комментарий исходника

```
Thread-safe insertion of a node into the cache with a given key. If a
node with the same key already exists in the cache, the pointer to the
existing node will be returned, otherwise the pointer to pointer to the
inserted node is returned.
```

<a id="sym-780854"></a>

## SdrRegistry::_FindOrParseNodeInCache

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/registry.h, строка 422 · prototype

```
SdrShaderNodeConstPtr SdrRegistry::_FindOrParseNodeInCache(const SdrShaderNodeDiscoveryResult & dr)
```

Комментарий исходника

```
Finds an existing node in the node cache for the discovery result if one
exists. Otherwise it parses the new node, inserts it into the cache, and
returns it. If there was an error parsing or validating the node,
`nullptr` will be returned.
```

<a id="sym-780855"></a>

## SdrRegistry::_GetParserForDiscoveryType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/registry.h, строка 428 · prototype

```
SdrParserPlugin * SdrRegistry::_GetParserForDiscoveryType(const TfToken & discoveryType) const
```

Реализация для этой записи пока не установлена.

<a id="sym-780856"></a>

## SdrSdfTypeIndicator::SdrSdfTypeIndicator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/sdfTypeIndicator.h, строка 37 · prototype

```
SDR_API SdrSdfTypeIndicator::SdrSdfTypeIndicator()
```

Реализация для этой записи пока не установлена.

<a id="sym-780857"></a>

## SdrSdfTypeIndicator::SdrSdfTypeIndicator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/sdfTypeIndicator.h, строка 42 · prototype

```
SDR_API SdrSdfTypeIndicator::SdrSdfTypeIndicator(const SdfValueTypeName & sdfType,const TfToken & sdrType,bool hasSdfTypeMapping=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-780858"></a>

## SdrSdfTypeIndicator::GetSdrType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/sdfTypeIndicator.h, строка 50 · prototype

```
SDR_API TfToken SdrSdfTypeIndicator::GetSdrType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-780859"></a>

## SdrSdfTypeIndicator::HasSdfType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/sdfTypeIndicator.h, строка 55 · prototype

```
SDR_API bool SdrSdfTypeIndicator::HasSdfType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-780860"></a>

## SdrSdfTypeIndicator::GetSdfType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/sdfTypeIndicator.h, строка 61 · prototype

```
SDR_API SdfValueTypeName SdrSdfTypeIndicator::GetSdfType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-780861"></a>

## SdrSdfTypeIndicator::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/sdfTypeIndicator.h, строка 65 · prototype

```
SDR_API bool SdrSdfTypeIndicator::operator ==(const SdrSdfTypeIndicator & rhs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-780862"></a>

## SdrSdfTypeIndicator::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/sdfTypeIndicator.h, строка 69 · prototype

```
SDR_API bool SdrSdfTypeIndicator::operator !=(const SdrSdfTypeIndicator & rhs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-780863"></a>

## ShaderMetadataHelpers::IsTruthy

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderMetadataHelpers.h, строка 45 · prototype

```
SDR_API bool ShaderMetadataHelpers::IsTruthy(const TfToken & key,const SdrTokenMap & metadata)
```

Реализация для этой записи пока не установлена.

<a id="sym-780864"></a>

## ShaderMetadataHelpers::StringVal

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderMetadataHelpers.h, строка 55 · prototype

```
SDR_API std::string ShaderMetadataHelpers::StringVal(const TfToken & key,const SdrTokenMap & metadata,const std::string & defaultValue=std::string ())
```

Реализация для этой записи пока не установлена.

<a id="sym-780865"></a>

## ShaderMetadataHelpers::TokenVal

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderMetadataHelpers.h, строка 67 · prototype

```
SDR_API TfToken ShaderMetadataHelpers::TokenVal(const TfToken & key,const SdrTokenMap & metadata,const TfToken & defaultValue=TfToken ())
```

Реализация для этой записи пока не установлена.

<a id="sym-780866"></a>

## ShaderMetadataHelpers::IntVal

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderMetadataHelpers.h, строка 79 · prototype

```
SDR_API int ShaderMetadataHelpers::IntVal(const TfToken & key,const SdrTokenMap & metadata,int defaultValue=std::numeric_limits<int>::max ())
```

Реализация для этой записи пока не установлена.

<a id="sym-780867"></a>

## ShaderMetadataHelpers::StringVecVal

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderMetadataHelpers.h, строка 90 · prototype

```
SDR_API SdrStringVec ShaderMetadataHelpers::StringVecVal(const TfToken & key,const SdrTokenMap & metadata)
```

Реализация для этой записи пока не установлена.

<a id="sym-780868"></a>

## ShaderMetadataHelpers::TokenVecVal

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderMetadataHelpers.h, строка 100 · prototype

```
SDR_API SdrTokenVec ShaderMetadataHelpers::TokenVecVal(const TfToken & key,const SdrTokenMap & metadata)
```

Реализация для этой записи пока не установлена.

<a id="sym-780869"></a>

## ShaderMetadataHelpers::OptionVecVal

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderMetadataHelpers.h, строка 105 · prototype

```
SDR_API SdrOptionVec ShaderMetadataHelpers::OptionVecVal(const std::string & optionStr)
```

Реализация для этой записи пока не установлена.

<a id="sym-780870"></a>

## ShaderMetadataHelpers::CreateStringFromStringVec

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderMetadataHelpers.h, строка 115 · prototype

```
SDR_API std::string ShaderMetadataHelpers::CreateStringFromStringVec(const SdrStringVec & stringVec)
```

Реализация для этой записи пока не установлена.

<a id="sym-780871"></a>

## ShaderMetadataHelpers::IsPropertyAnAssetIdentifier

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderMetadataHelpers.h, строка 125 · prototype

```
SDR_API bool ShaderMetadataHelpers::IsPropertyAnAssetIdentifier(const SdrTokenMap & metadata)
```

Реализация для этой записи пока не установлена.

<a id="sym-780872"></a>

## ShaderMetadataHelpers::IsPropertyATerminal

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderMetadataHelpers.h, строка 131 · prototype

```
SDR_API bool ShaderMetadataHelpers::IsPropertyATerminal(const SdrTokenMap & metadata)
```

Реализация для этой записи пока не установлена.

<a id="sym-780873"></a>

## ShaderMetadataHelpers::GetRoleFromMetadata

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderMetadataHelpers.h, строка 137 · prototype

```
SDR_API TfToken ShaderMetadataHelpers::GetRoleFromMetadata(const SdrShaderPropertyMetadata & metadata)
```

Реализация для этой записи пока не установлена.

<a id="sym-780874"></a>

## ShaderMetadataHelpers::ParseSdfValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderMetadataHelpers.h, строка 157 · prototype

```
SDR_API VtValue ShaderMetadataHelpers::ParseSdfValue(const std::string & valueStr,const SdrShaderPropertyConstPtr & property,std::string * err)
```

Реализация для этой записи пока не установлена.

<a id="sym-780875"></a>

## ShaderMetadataHelpers::ComputeShownIfFromMetadata

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderMetadataHelpers.h, строка 168 · prototype

```
SDR_API std::string ShaderMetadataHelpers::ComputeShownIfFromMetadata(SdrShaderPropertyConstPtr property,const SdrShaderPropertyUniquePtrVec & allProperties,SdrShaderNodeConstPtr shader)
```

Реализация для этой записи пока не установлена.

<a id="sym-780876"></a>

## ShaderMetadataHelpers::ComputeShownIfFromMetadata

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderMetadataHelpers.h, строка 180 · prototype

```
SDR_API std::string ShaderMetadataHelpers::ComputeShownIfFromMetadata(const SdrTokenMap & metadata,const std::string & pageName,const SdrShaderPropertyUniquePtrVec & properties,const std::string & shaderUri)
```

Реализация для этой записи пока не установлена.

<a id="sym-780877"></a>

## TF_DECLARE_PUBLIC_TOKENS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderNode.h, строка 32 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_DECLARE_PUBLIC_TOKENS(SdrNodeFieldKey,SDR_API,SDR_NODE_FIELD_KEY_TOKENS)
```

[Одноимённые определения макроса](macros.md#macro-1864)

<a id="sym-780878"></a>

## SdrShaderNode::SdrShaderNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderNode.h, строка 52 · prototype

```
SDR_API SdrShaderNode::SdrShaderNode(const SdrIdentifier & identifier,const SdrVersion & version,const std::string & name,const TfToken & family,const TfToken & context,const TfToken & sourceType,const std::string & definitionURI,const std::string & implementationURI,SdrShaderPropertyUniquePtrVec && properties,const SdrShaderNodeMetadata & metadata=SdrShaderNodeMetadata (),const std::string & sourceCode=std::string ())
```

Реализация для этой записи пока не установлена.

<a id="sym-780879"></a>

## SdrShaderNode::~SdrShaderNode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderNode.h, строка 67 · prototype

```
SDR_API SdrShaderNode::~SdrShaderNode()
```

Реализация для этой записи пока не установлена.

<a id="sym-780880"></a>

## SdrShaderNode::GetIdentifier

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderNode.h, строка 73 · function

```
const SdrIdentifier & SdrShaderNode::GetIdentifier() const
```

Границы Ctags · строки 73–73

```
73 Возвращает _identifier
```

<a id="sym-780881"></a>

## SdrShaderNode::GetShaderVersion

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderNode.h, строка 76 · function

```
SdrVersion SdrShaderNode::GetShaderVersion() const
```

AST · строки 76–76

```
76 Возвращает _version
```

<a id="sym-780882"></a>

## SdrShaderNode::GetName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderNode.h, строка 79 · function

```
const std::string & SdrShaderNode::GetName() const
```

Границы Ctags · строки 79–79

```
79 Возвращает _name
```

<a id="sym-780883"></a>

## SdrShaderNode::GetFamily

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderNode.h, строка 83 · function

```
const TfToken & SdrShaderNode::GetFamily() const
```

Границы Ctags · строки 83–83

```
83 Возвращает _family
```

<a id="sym-780884"></a>

## SdrShaderNode::GetContext

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderNode.h, строка 97 · function

```
const TfToken & SdrShaderNode::GetContext() const
```

Границы Ctags · строки 97–97

```
97 Возвращает _context
```

<a id="sym-780885"></a>

## SdrShaderNode::GetSourceType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderNode.h, строка 111 · function

```
const TfToken & SdrShaderNode::GetSourceType() const
```

Границы Ctags · строки 111–111

```
111 Возвращает _sourceType
```

<a id="sym-780886"></a>

## SdrShaderNode::GetResolvedDefinitionURI

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderNode.h, строка 118 · function

```
const std::string & SdrShaderNode::GetResolvedDefinitionURI() const
```

Границы Ctags · строки 118–118

```
118 Возвращает _definitionURI
```

<a id="sym-780887"></a>

## SdrShaderNode::GetResolvedImplementationURI

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderNode.h, строка 125 · function

```
const std::string & SdrShaderNode::GetResolvedImplementationURI() const
```

Границы Ctags · строки 125–127

```
126 Возвращает _implementationURI
```

<a id="sym-780888"></a>

## SdrShaderNode::GetSourceCode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderNode.h, строка 140 · function

```
const std::string & SdrShaderNode::GetSourceCode() const
```

Границы Ctags · строки 140–140

```
140 Возвращает _sourceCode
```

<a id="sym-780889"></a>

## SdrShaderNode::IsValid

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderNode.h, строка 151 · function

```
SDR_API bool SdrShaderNode::IsValid() const
```

AST · строки 151–151

```
151 Возвращает _isValid
```

<a id="sym-780890"></a>

## SdrShaderNode::GetInfoString

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderNode.h, строка 156 · prototype

```
SDR_API std::string SdrShaderNode::GetInfoString() const
```

Реализация для этой записи пока не установлена.

<a id="sym-780891"></a>

## SdrShaderNode::GetShaderInputNames

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderNode.h, строка 166 · prototype

```
SDR_API const SdrTokenVec & SdrShaderNode::GetShaderInputNames() const
```

Реализация для этой записи пока не установлена.

<a id="sym-780892"></a>

## SdrShaderNode::GetShaderOutputNames

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderNode.h, строка 170 · prototype

```
SDR_API const SdrTokenVec & SdrShaderNode::GetShaderOutputNames() const
```

Реализация для этой записи пока не установлена.

<a id="sym-780893"></a>

## SdrShaderNode::GetShaderInput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderNode.h, строка 175 · prototype

```
SDR_API SdrShaderPropertyConstPtr SdrShaderNode::GetShaderInput(const TfToken & inputName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-780894"></a>

## SdrShaderNode::GetShaderOutput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderNode.h, строка 180 · prototype

```
SDR_API SdrShaderPropertyConstPtr SdrShaderNode::GetShaderOutput(const TfToken & outputName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-780895"></a>

## SdrShaderNode::GetAssetIdentifierInputNames

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderNode.h, строка 185 · prototype

```
SDR_API SdrTokenVec SdrShaderNode::GetAssetIdentifierInputNames() const
```

Реализация для этой записи пока не установлена.

<a id="sym-780896"></a>

## SdrShaderNode::GetDefaultInput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderNode.h, строка 192 · prototype

```
SDR_API SdrShaderPropertyConstPtr SdrShaderNode::GetDefaultInput() const
```

Реализация для этой записи пока не установлена.

<a id="sym-780897"></a>

## SdrShaderNode::GetMetadata

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderNode.h, строка 214 · prototype

```
SDR_API const SdrTokenMap & SdrShaderNode::GetMetadata() const
```

Реализация для этой записи пока не установлена.

<a id="sym-780898"></a>

## SdrShaderNode::GetMetadataObject

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderNode.h, строка 218 · prototype

```
SDR_API const SdrShaderNodeMetadata & SdrShaderNode::GetMetadataObject() const
```

Реализация для этой записи пока не установлена.

<a id="sym-780899"></a>

## SdrShaderNode::GetLabel

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderNode.h, строка 226 · function

```
SDR_API const TfToken & SdrShaderNode::GetLabel() const
```

Границы Ctags · строки 226–226

```
226 Возвращает _label
```

<a id="sym-780900"></a>

## SdrShaderNode::GetCategory

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderNode.h, строка 233 · function

```
SDR_API const TfToken & SdrShaderNode::GetCategory() const
```

Границы Ctags · строки 233–233

```
233 Возвращает _category
```

<a id="sym-780901"></a>

## SdrShaderNode::GetRole

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderNode.h, строка 242 · prototype

```
SDR_API TfToken SdrShaderNode::GetRole() const
```

Реализация для этой записи пока не установлена.

<a id="sym-780902"></a>

## SdrShaderNode::GetHelp

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderNode.h, строка 248 · prototype

```
SDR_API std::string SdrShaderNode::GetHelp() const
```

Реализация для этой записи пока не установлена.

<a id="sym-780903"></a>

## SdrShaderNode::GetDepartments

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderNode.h, строка 252 · function

```
SDR_API const SdrTokenVec & SdrShaderNode::GetDepartments() const
```

Границы Ctags · строки 252–252

```
252 Возвращает _departments
```

<a id="sym-780904"></a>

## SdrShaderNode::GetPages

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderNode.h, строка 260 · function

```
SDR_API const SdrTokenVec & SdrShaderNode::GetPages() const
```

Границы Ctags · строки 260–260

```
260 Возвращает _pages
```

<a id="sym-780905"></a>

## SdrShaderNode::GetOpenPages

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderNode.h, строка 264 · function

```
SDR_API const SdrTokenVec & SdrShaderNode::GetOpenPages() const
```

Границы Ctags · строки 264–264

```
264 Возвращает _openPages
```

<a id="sym-780906"></a>

## SdrShaderNode::GetPagesShownIf

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderNode.h, строка 268 · function

```
SDR_API const SdrTokenMap & SdrShaderNode::GetPagesShownIf() const
```

Границы Ctags · строки 268–268

```
268 Возвращает _pagesShownIf
```

<a id="sym-780907"></a>

## SdrShaderNode::GetPrimvars

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderNode.h, строка 281 · function

```
SDR_API const SdrTokenVec & SdrShaderNode::GetPrimvars() const
```

Границы Ctags · строки 281–281

```
281 Возвращает _primvars
```

<a id="sym-780908"></a>

## SdrShaderNode::GetAdditionalPrimvarProperties

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderNode.h, строка 290 · function

```
SDR_API const SdrTokenVec & SdrShaderNode::GetAdditionalPrimvarProperties() const
```

Границы Ctags · строки 290–292

```
291 Возвращает _primvarNamingProperties
```

<a id="sym-780909"></a>

## SdrShaderNode::GetImplementationName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderNode.h, строка 302 · prototype

```
SDR_API std::string SdrShaderNode::GetImplementationName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-780910"></a>

## SdrShaderNode::GetPropertyNamesForPage

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderNode.h, строка 314 · prototype

```
SDR_API SdrTokenVec SdrShaderNode::GetPropertyNamesForPage(const std::string & pageName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-780911"></a>

## SdrShaderNode::GetAllVstructNames

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderNode.h, строка 318 · prototype

```
SDR_API SdrTokenVec SdrShaderNode::GetAllVstructNames() const
```

Реализация для этой записи пока не установлена.

<a id="sym-780912"></a>

## SdrShaderNode::CheckPropertyCompliance

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderNode.h, строка 340 · prototype

```
SDR_API ComplianceResults SdrShaderNode::CheckPropertyCompliance(const std::vector<SdrShaderNodeConstPtr> & shaderNodes)
```

Реализация для этой записи пока не установлена.

<a id="sym-780913"></a>

## SdrShaderNode::_PostProcessProperties

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderNode.h, строка 349 · prototype

```
void SdrShaderNode::_PostProcessProperties()
```

Комментарий исходника

```
Performs a post-process on properties to determine information that can
only be determined after parsing or in aggregate. Clients SHOULD NOT
need to call this.
```

<a id="sym-780914"></a>

## SdrShaderNode::GetDataForKey

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderNode.h, строка 373 · prototype

```
SDR_API VtValue SdrShaderNode::GetDataForKey(const TfToken & key) const
```

Реализация для этой записи пока не установлена.

<a id="sym-780915"></a>

## SdrShaderNode::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderNode.h, строка 376 · prototype

```
SdrShaderNode & SdrShaderNode::operator =(const SdrShaderNode &)
```

Явное объявление · строки 376–376

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-780916"></a>

## SdrShaderNode::_InitializePrimvars

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderNode.h, строка 417 · prototype

```
void SdrShaderNode::_InitializePrimvars()
```

Комментарий исходника

```
Initializes `_primvars` and `_primvarNamingProperties`
```

<a id="sym-780917"></a>

## SdrShaderNode::_ComputePages

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderNode.h, строка 420 · prototype

```
SdrTokenVec SdrShaderNode::_ComputePages() const
```

Комментарий исходника

```
Determines which pages are present on the node's properties
```

<a id="sym-780918"></a>

## SdrShaderNodeDiscoveryResult::SdrShaderNodeDiscoveryResult

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderNodeDiscoveryResult.h, строка 21 · function

```
SdrShaderNodeDiscoveryResult::SdrShaderNodeDiscoveryResult(const SdrIdentifier & identifier,const SdrVersion & version,const std::string & name,const TfToken & family,const TfToken & discoveryType,const TfToken & sourceType,const std::string & uri,const std::string & resolvedUri,const std::string & sourceCode=std::string (),const SdrTokenMap & metadata=SdrTokenMap (),const std::string & blindData=std::string (),const TfToken & subIdentifier=TfToken ())
```

AST · строки 21–46

```
34 Инициализирует — : identifier(identifier), version(version), name(name), family(family), discoveryType(discoveryType), sourceType(sourceType), uri(uri), resolvedUri(resolvedUri), sourceCode(sourceCode), metadata(metadata), blindData(blindData), subIdentifier(subIdentifier)
46 Пустое тело функции.
```

<a id="sym-780919"></a>

## TF_DECLARE_PUBLIC_TOKENS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderNodeMetadata.h, строка 62 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_DECLARE_PUBLIC_TOKENS(SdrNodeMetadata,SDR_API,SDR_NODE_METADATA_TOKENS)
```

[Одноимённые определения макроса](macros.md#macro-1864)

<a id="sym-780920"></a>

## TF_DECLARE_PUBLIC_TOKENS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderNodeMetadata.h, строка 63 · prototype

```
TF_DECLARE_PUBLIC_TOKENS(SdrNodeContext,SDR_API,SDR_NODE_CONTEXT_TOKENS)
```

[Одноимённые определения макроса](macros.md#macro-1864)

<a id="sym-780921"></a>

## TF_DECLARE_PUBLIC_TOKENS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderNodeMetadata.h, строка 64 · prototype

```
TF_DECLARE_PUBLIC_TOKENS(SdrNodeRole,SDR_API,SDR_NODE_ROLE_TOKENS)
```

[Одноимённые определения макроса](macros.md#macro-1864)

<a id="sym-780922"></a>

## SdrShaderNodeMetadata::SdrShaderNodeMetadata

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderNodeMetadata.h, строка 86 · prototype

```
SDR_API SdrShaderNodeMetadata::SdrShaderNodeMetadata(const SdrTokenMap & legacyMetadata)
```

Реализация для этой записи пока не установлена.

<a id="sym-780923"></a>

## SdrShaderNodeMetadata::SdrShaderNodeMetadata

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderNodeMetadata.h, строка 93 · function

```
SdrShaderNodeMetadata::SdrShaderNodeMetadata(const std::initializer_list<std::pair<TfToken,std::string>> & init)
```

AST · строки 93–95

```
95 Инициализирует — : SdrShaderNodeMetadata(_LegacyCtorFromInitializer(init))
95 Пустое тело функции.
```

<a id="sym-780924"></a>

## SdrShaderNodeMetadata::SdrShaderNodeMetadata

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderNodeMetadata.h, строка 98 · prototype

```
SDR_API SdrShaderNodeMetadata::SdrShaderNodeMetadata(const VtDictionary & items)
```

Реализация для этой записи пока не установлена.

<a id="sym-780925"></a>

## SdrShaderNodeMetadata::SdrShaderNodeMetadata

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderNodeMetadata.h, строка 101 · prototype

```
SDR_API SdrShaderNodeMetadata::SdrShaderNodeMetadata(VtDictionary && items)
```

Реализация для этой записи пока не установлена.

<a id="sym-780926"></a>

## SdrShaderNodeMetadata::SdrShaderNodeMetadata

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderNodeMetadata.h, строка 103 · function

```
SdrShaderNodeMetadata::SdrShaderNodeMetadata()
```

AST · строки 103–103

```
103 Пустое тело функции.
```

<a id="sym-780927"></a>

## SdrShaderNodeMetadata::HasItem

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderNodeMetadata.h, строка 107 · prototype

```
SDR_API bool SdrShaderNodeMetadata::HasItem(const TfToken & key) const
```

Реализация для этой записи пока не установлена.

<a id="sym-780928"></a>

## SdrShaderNodeMetadata::SetItem

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderNodeMetadata.h, строка 121 · prototype

```
SDR_API void SdrShaderNodeMetadata::SetItem(const TfToken & key,const VtValue & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-780929"></a>

## SdrShaderNodeMetadata::SetItem

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderNodeMetadata.h, строка 125 · function

```
void SdrShaderNodeMetadata::SetItem(const TfToken & key,const T & value)
```

AST · строки 125–127

```
126 Вызывает SetItem(key, VtValue(value))
```

<a id="sym-780930"></a>

## SdrShaderNodeMetadata::GetItemValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderNodeMetadata.h, строка 137 · prototype

```
SDR_API VtValue SdrShaderNodeMetadata::GetItemValue(const TfToken & key) const
```

Реализация для этой записи пока не установлена.

<a id="sym-780931"></a>

## SdrShaderNodeMetadata::GetItemValueAs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderNodeMetadata.h, строка 144 · function

```
T SdrShaderNodeMetadata::GetItemValueAs(const TfToken & key) const
```

AST · строки 144–154

```
145 Объявляет — const VtValue v = GetItemValue(key);
146 Если (!v.IsEmpty())
147   Объявляет — const VtValue converted = VtValue::Cast<T>(v);
148   Если (!converted.IsEmpty())
149     Возвращает converted.UncheckedGet<T>()
153 Возвращает {}
```

<a id="sym-780932"></a>

## SdrShaderNodeMetadata::ClearItem

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderNodeMetadata.h, строка 158 · prototype

```
SDR_API void SdrShaderNodeMetadata::ClearItem(const TfToken & key)
```

Реализация для этой записи пока не установлена.

<a id="sym-780933"></a>

## SdrShaderNodeMetadata::GetItems

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderNodeMetadata.h, строка 161 · function

```
const VtDictionary & SdrShaderNodeMetadata::GetItems() const
```

Границы Ctags · строки 161–161

```
161 Возвращает _items
```

<a id="sym-780934"></a>

## SdrShaderNodeMetadata::GetItems

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderNodeMetadata.h, строка 164 · function

```
VtDictionary SdrShaderNodeMetadata::GetItems()
```

Возвращает результат std::move с аргументами _items. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 164–164

```
164 Возвращает std::move(_items)
```

<a id="sym-780935"></a>

## SdrShaderNodeMetadata::HasLabel

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderNodeMetadata.h, строка 171 · prototype

```
SDR_API bool SdrShaderNodeMetadata::HasLabel() const
```

Реализация для этой записи пока не установлена.

<a id="sym-780936"></a>

## SdrShaderNodeMetadata::GetLabel

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderNodeMetadata.h, строка 173 · prototype

```
SDR_API TfToken SdrShaderNodeMetadata::GetLabel() const
```

Реализация для этой записи пока не установлена.

<a id="sym-780937"></a>

## SdrShaderNodeMetadata::SetLabel

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderNodeMetadata.h, строка 175 · prototype

```
SDR_API void SdrShaderNodeMetadata::SetLabel(const TfToken & v)
```

Реализация для этой записи пока не установлена.

<a id="sym-780938"></a>

## SdrShaderNodeMetadata::ClearLabel

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderNodeMetadata.h, строка 177 · prototype

```
SDR_API void SdrShaderNodeMetadata::ClearLabel()
```

Реализация для этой записи пока не установлена.

<a id="sym-780939"></a>

## SdrShaderNodeMetadata::HasCategory

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderNodeMetadata.h, строка 180 · prototype

```
SDR_API bool SdrShaderNodeMetadata::HasCategory() const
```

Реализация для этой записи пока не установлена.

<a id="sym-780940"></a>

## SdrShaderNodeMetadata::GetCategory

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderNodeMetadata.h, строка 182 · prototype

```
SDR_API TfToken SdrShaderNodeMetadata::GetCategory() const
```

Реализация для этой записи пока не установлена.

<a id="sym-780941"></a>

## SdrShaderNodeMetadata::SetCategory

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderNodeMetadata.h, строка 184 · prototype

```
SDR_API void SdrShaderNodeMetadata::SetCategory(const TfToken & v)
```

Реализация для этой записи пока не установлена.

<a id="sym-780942"></a>

## SdrShaderNodeMetadata::ClearCategory

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderNodeMetadata.h, строка 186 · prototype

```
SDR_API void SdrShaderNodeMetadata::ClearCategory()
```

Реализация для этой записи пока не установлена.

<a id="sym-780943"></a>

## SdrShaderNodeMetadata::HasRole

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderNodeMetadata.h, строка 194 · prototype

```
SDR_API bool SdrShaderNodeMetadata::HasRole() const
```

Реализация для этой записи пока не установлена.

<a id="sym-780944"></a>

## SdrShaderNodeMetadata::GetRole

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderNodeMetadata.h, строка 196 · prototype

```
SDR_API TfToken SdrShaderNodeMetadata::GetRole() const
```

Реализация для этой записи пока не установлена.

<a id="sym-780945"></a>

## SdrShaderNodeMetadata::SetRole

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderNodeMetadata.h, строка 198 · prototype

```
SDR_API void SdrShaderNodeMetadata::SetRole(const TfToken & v)
```

Реализация для этой записи пока не установлена.

<a id="sym-780946"></a>

## SdrShaderNodeMetadata::ClearRole

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderNodeMetadata.h, строка 200 · prototype

```
SDR_API void SdrShaderNodeMetadata::ClearRole()
```

Реализация для этой записи пока не установлена.

<a id="sym-780947"></a>

## SdrShaderNodeMetadata::HasHelp

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderNodeMetadata.h, строка 204 · prototype

```
SDR_API bool SdrShaderNodeMetadata::HasHelp() const
```

Реализация для этой записи пока не установлена.

<a id="sym-780948"></a>

## SdrShaderNodeMetadata::GetHelp

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderNodeMetadata.h, строка 206 · prototype

```
SDR_API std::string SdrShaderNodeMetadata::GetHelp() const
```

Реализация для этой записи пока не установлена.

<a id="sym-780949"></a>

## SdrShaderNodeMetadata::SetHelp

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderNodeMetadata.h, строка 208 · prototype

```
SDR_API void SdrShaderNodeMetadata::SetHelp(const std::string & v)
```

Реализация для этой записи пока не установлена.

<a id="sym-780950"></a>

## SdrShaderNodeMetadata::ClearHelp

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderNodeMetadata.h, строка 210 · prototype

```
SDR_API void SdrShaderNodeMetadata::ClearHelp()
```

Реализация для этой записи пока не установлена.

<a id="sym-780951"></a>

## SdrShaderNodeMetadata::HasDepartments

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderNodeMetadata.h, строка 213 · prototype

```
SDR_API bool SdrShaderNodeMetadata::HasDepartments() const
```

Реализация для этой записи пока не установлена.

<a id="sym-780952"></a>

## SdrShaderNodeMetadata::GetDepartments

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderNodeMetadata.h, строка 215 · prototype

```
SDR_API SdrTokenVec SdrShaderNodeMetadata::GetDepartments() const
```

Реализация для этой записи пока не установлена.

<a id="sym-780953"></a>

## SdrShaderNodeMetadata::SetDepartments

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderNodeMetadata.h, строка 217 · prototype

```
SDR_API void SdrShaderNodeMetadata::SetDepartments(const SdrTokenVec & v)
```

Реализация для этой записи пока не установлена.

<a id="sym-780954"></a>

## SdrShaderNodeMetadata::ClearDepartments

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderNodeMetadata.h, строка 219 · prototype

```
SDR_API void SdrShaderNodeMetadata::ClearDepartments()
```

Реализация для этой записи пока не установлена.

<a id="sym-780955"></a>

## SdrShaderNodeMetadata::HasPages

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderNodeMetadata.h, строка 229 · prototype

```
SDR_API bool SdrShaderNodeMetadata::HasPages() const
```

Реализация для этой записи пока не установлена.

<a id="sym-780956"></a>

## SdrShaderNodeMetadata::GetPages

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderNodeMetadata.h, строка 231 · prototype

```
SDR_API SdrTokenVec SdrShaderNodeMetadata::GetPages() const
```

Реализация для этой записи пока не установлена.

<a id="sym-780957"></a>

## SdrShaderNodeMetadata::SetPages

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderNodeMetadata.h, строка 233 · prototype

```
SDR_API void SdrShaderNodeMetadata::SetPages(const SdrTokenVec & v)
```

Реализация для этой записи пока не установлена.

<a id="sym-780958"></a>

## SdrShaderNodeMetadata::ClearPages

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderNodeMetadata.h, строка 235 · prototype

```
SDR_API void SdrShaderNodeMetadata::ClearPages()
```

Реализация для этой записи пока не установлена.

<a id="sym-780959"></a>

## SdrShaderNodeMetadata::HasOpenPages

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderNodeMetadata.h, строка 239 · prototype

```
SDR_API bool SdrShaderNodeMetadata::HasOpenPages() const
```

Реализация для этой записи пока не установлена.

<a id="sym-780960"></a>

## SdrShaderNodeMetadata::GetOpenPages

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderNodeMetadata.h, строка 241 · prototype

```
SDR_API SdrTokenVec SdrShaderNodeMetadata::GetOpenPages() const
```

Реализация для этой записи пока не установлена.

<a id="sym-780961"></a>

## SdrShaderNodeMetadata::SetOpenPages

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderNodeMetadata.h, строка 243 · prototype

```
SDR_API void SdrShaderNodeMetadata::SetOpenPages(const SdrTokenVec & v)
```

Реализация для этой записи пока не установлена.

<a id="sym-780962"></a>

## SdrShaderNodeMetadata::ClearOpenPages

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderNodeMetadata.h, строка 245 · prototype

```
SDR_API void SdrShaderNodeMetadata::ClearOpenPages()
```

Реализация для этой записи пока не установлена.

<a id="sym-780963"></a>

## SdrShaderNodeMetadata::HasPagesShownIf

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderNodeMetadata.h, строка 258 · prototype

```
SDR_API bool SdrShaderNodeMetadata::HasPagesShownIf() const
```

Реализация для этой записи пока не установлена.

<a id="sym-780964"></a>

## SdrShaderNodeMetadata::GetPagesShownIf

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderNodeMetadata.h, строка 260 · prototype

```
SDR_API SdrTokenMap SdrShaderNodeMetadata::GetPagesShownIf() const
```

Реализация для этой записи пока не установлена.

<a id="sym-780965"></a>

## SdrShaderNodeMetadata::SetPagesShownIf

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderNodeMetadata.h, строка 262 · prototype

```
SDR_API void SdrShaderNodeMetadata::SetPagesShownIf(const SdrTokenMap & v)
```

Реализация для этой записи пока не установлена.

<a id="sym-780966"></a>

## SdrShaderNodeMetadata::ClearPagesShownIf

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderNodeMetadata.h, строка 264 · prototype

```
SDR_API void SdrShaderNodeMetadata::ClearPagesShownIf()
```

Реализация для этой записи пока не установлена.

<a id="sym-780967"></a>

## SdrShaderNodeMetadata::HasPrimvars

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderNodeMetadata.h, строка 268 · prototype

```
SDR_API bool SdrShaderNodeMetadata::HasPrimvars() const
```

Реализация для этой записи пока не установлена.

<a id="sym-780968"></a>

## SdrShaderNodeMetadata::GetPrimvars

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderNodeMetadata.h, строка 270 · prototype

```
SDR_API SdrStringVec SdrShaderNodeMetadata::GetPrimvars() const
```

Реализация для этой записи пока не установлена.

<a id="sym-780969"></a>

## SdrShaderNodeMetadata::SetPrimvars

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderNodeMetadata.h, строка 272 · prototype

```
SDR_API void SdrShaderNodeMetadata::SetPrimvars(const SdrStringVec & v)
```

Реализация для этой записи пока не установлена.

<a id="sym-780970"></a>

## SdrShaderNodeMetadata::ClearPrimvars

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderNodeMetadata.h, строка 274 · prototype

```
SDR_API void SdrShaderNodeMetadata::ClearPrimvars()
```

Реализация для этой записи пока не установлена.

<a id="sym-780971"></a>

## SdrShaderNodeMetadata::HasImplementationName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderNodeMetadata.h, строка 277 · prototype

```
SDR_API bool SdrShaderNodeMetadata::HasImplementationName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-780972"></a>

## SdrShaderNodeMetadata::GetImplementationName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderNodeMetadata.h, строка 279 · prototype

```
SDR_API std::string SdrShaderNodeMetadata::GetImplementationName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-780973"></a>

## SdrShaderNodeMetadata::SetImplementationName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderNodeMetadata.h, строка 281 · prototype

```
SDR_API void SdrShaderNodeMetadata::SetImplementationName(const std::string & v)
```

Реализация для этой записи пока не установлена.

<a id="sym-780974"></a>

## SdrShaderNodeMetadata::ClearImplementationName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderNodeMetadata.h, строка 283 · prototype

```
SDR_API void SdrShaderNodeMetadata::ClearImplementationName()
```

Реализация для этой записи пока не установлена.

<a id="sym-780975"></a>

## SdrShaderNodeMetadata::HasSdrUsdEncodingVersion

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderNodeMetadata.h, строка 286 · prototype

```
SDR_API bool SdrShaderNodeMetadata::HasSdrUsdEncodingVersion() const
```

Реализация для этой записи пока не установлена.

<a id="sym-780976"></a>

## SdrShaderNodeMetadata::GetSdrUsdEncodingVersion

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderNodeMetadata.h, строка 288 · prototype

```
SDR_API int SdrShaderNodeMetadata::GetSdrUsdEncodingVersion() const
```

Реализация для этой записи пока не установлена.

<a id="sym-780977"></a>

## SdrShaderNodeMetadata::SetSdrUsdEncodingVersion

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderNodeMetadata.h, строка 290 · prototype

```
SDR_API void SdrShaderNodeMetadata::SetSdrUsdEncodingVersion(const int & v)
```

Реализация для этой записи пока не установлена.

<a id="sym-780978"></a>

## SdrShaderNodeMetadata::ClearSdrUsdEncodingVersion

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderNodeMetadata.h, строка 292 · prototype

```
SDR_API void SdrShaderNodeMetadata::ClearSdrUsdEncodingVersion()
```

Реализация для этой записи пока не установлена.

<a id="sym-780979"></a>

## SdrShaderNodeMetadata::HasSdrDefinitionNameFallbackPrefix

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderNodeMetadata.h, строка 295 · prototype

```
SDR_API bool SdrShaderNodeMetadata::HasSdrDefinitionNameFallbackPrefix() const
```

Реализация для этой записи пока не установлена.

<a id="sym-780980"></a>

## SdrShaderNodeMetadata::GetSdrDefinitionNameFallbackPrefix

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderNodeMetadata.h, строка 297 · prototype

```
SDR_API std::string SdrShaderNodeMetadata::GetSdrDefinitionNameFallbackPrefix() const
```

Реализация для этой записи пока не установлена.

<a id="sym-780981"></a>

## SdrShaderNodeMetadata::SetSdrDefinitionNameFallbackPrefix

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderNodeMetadata.h, строка 299 · prototype

```
SDR_API void SdrShaderNodeMetadata::SetSdrDefinitionNameFallbackPrefix(const std::string & v)
```

Реализация для этой записи пока не установлена.

<a id="sym-780982"></a>

## SdrShaderNodeMetadata::ClearSdrDefinitionNameFallbackPrefix

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderNodeMetadata.h, строка 301 · prototype

```
SDR_API void SdrShaderNodeMetadata::ClearSdrDefinitionNameFallbackPrefix()
```

Реализация для этой записи пока не установлена.

<a id="sym-780983"></a>

## SdrShaderNodeMetadata::_EncodeLegacyMetadata

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderNodeMetadata.h, строка 312 · prototype

```
SdrTokenMap SdrShaderNodeMetadata::_EncodeLegacyMetadata() const
```

Комментарий исходника

```
Deprecated function for legacy metadata support.

Unnamed metadata with non-string values are not returned in
the legacy map.
```

<a id="sym-780984"></a>

## SdrShaderNodeMetadata::_LegacyCtorFromInitializer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderNodeMetadata.h, строка 315 · function

```
SdrTokenMap SdrShaderNodeMetadata::_LegacyCtorFromInitializer(std::initializer_list<std::pair<TfToken,std::string>> f)
```

AST · строки 315–319

```
318 Возвращает SdrTokenMap(f.begin(), f.end())
```

<a id="sym-780985"></a>

## SdrShaderNodeQuery::SelectDistinct

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderNodeQuery.h, строка 99 · prototype

```
SDR_API SdrShaderNodeQuery & SdrShaderNodeQuery::SelectDistinct(const TfToken & key)
```

Реализация для этой записи пока не установлена.

<a id="sym-780986"></a>

## SdrShaderNodeQuery::SelectDistinct

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderNodeQuery.h, строка 104 · prototype

```
SDR_API SdrShaderNodeQuery & SdrShaderNodeQuery::SelectDistinct(const std::vector<TfToken> & key)
```

Реализация для этой записи пока не установлена.

<a id="sym-780987"></a>

## SdrShaderNodeQuery::NodeValueIs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderNodeQuery.h, строка 132 · prototype

```
SDR_API SdrShaderNodeQuery & SdrShaderNodeQuery::NodeValueIs(const TfToken & key,const VtValue & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-780988"></a>

## SdrShaderNodeQuery::NodeValueIs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderNodeQuery.h, строка 135 · function

```
SdrShaderNodeQuery & SdrShaderNodeQuery::NodeValueIs(const TfToken & key,const T & value)
```

Границы Ctags · строки 135–137

```
136 Возвращает NodeValueIs(key, VtValue(value))
```

<a id="sym-780989"></a>

## SdrShaderNodeQuery::NodeValueIsIn

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderNodeQuery.h, строка 142 · prototype

```
SDR_API SdrShaderNodeQuery & SdrShaderNodeQuery::NodeValueIsIn(const TfToken & key,const std::vector<VtValue> & values)
```

Реализация для этой записи пока не установлена.

<a id="sym-780990"></a>

## SdrShaderNodeQuery::NodeHasValueFor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderNodeQuery.h, строка 148 · prototype

```
SDR_API SdrShaderNodeQuery & SdrShaderNodeQuery::NodeHasValueFor(const TfToken & key)
```

Реализация для этой записи пока не установлена.

<a id="sym-780991"></a>

## SdrShaderNodeQuery::NodeValueIsNot

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderNodeQuery.h, строка 153 · prototype

```
SDR_API SdrShaderNodeQuery & SdrShaderNodeQuery::NodeValueIsNot(const TfToken & key,const VtValue & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-780992"></a>

## SdrShaderNodeQuery::NodeValueIsNot

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderNodeQuery.h, строка 156 · function

```
SdrShaderNodeQuery & SdrShaderNodeQuery::NodeValueIsNot(const TfToken & key,const T & value)
```

Границы Ctags · строки 156–158

```
157 Возвращает NodeValueIsNot(key, VtValue(value))
```

<a id="sym-780993"></a>

## SdrShaderNodeQuery::NodeValueIsNotIn

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderNodeQuery.h, строка 164 · prototype

```
SDR_API SdrShaderNodeQuery & SdrShaderNodeQuery::NodeValueIsNotIn(const TfToken & key,const std::vector<VtValue> & values)
```

Реализация для этой записи пока не установлена.

<a id="sym-780994"></a>

## SdrShaderNodeQuery::NodeHasNoValueFor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderNodeQuery.h, строка 170 · prototype

```
SDR_API SdrShaderNodeQuery & SdrShaderNodeQuery::NodeHasNoValueFor(const TfToken & key)
```

Реализация для этой записи пока не установлена.

<a id="sym-780995"></a>

## SdrShaderNodeQuery::CustomFilter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderNodeQuery.h, строка 180 · prototype

```
SDR_API SdrShaderNodeQuery & SdrShaderNodeQuery::CustomFilter(FilterFn fn)
```

Реализация для этой записи пока не установлена.

<a id="sym-780996"></a>

## SdrShaderNodeQuery::Run

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderNodeQuery.h, строка 186 · prototype

```
SDR_API SdrShaderNodeQueryResult SdrShaderNodeQuery::Run()
```

Реализация для этой записи пока не установлена.

<a id="sym-780997"></a>

## SdrShaderNodeQueryResult::GetKeys

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderNodeQuery.h, строка 206 · function

```
const TfTokenVector & SdrShaderNodeQueryResult::GetKeys() const
```

Границы Ctags · строки 206–206

```
206 Возвращает _keys
```

<a id="sym-780998"></a>

## SdrShaderNodeQueryResult::GetKeys

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderNodeQuery.h, строка 209 · function

```
TfTokenVector SdrShaderNodeQueryResult::GetKeys()
```

Возвращает результат std::move с аргументами _keys. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 209–209

```
209 Возвращает std::move(_keys)
```

<a id="sym-780999"></a>

## SdrShaderNodeQueryResult::GetValues

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderNodeQuery.h, строка 223 · function

```
const std::vector<std::vector<VtValue>> & SdrShaderNodeQueryResult::GetValues() const
```

Границы Ctags · строки 223–223

```
223 Возвращает _values
```

<a id="sym-781000"></a>

## SdrShaderNodeQueryResult::GetValues

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/usd/sdr/shaderNodeQuery.h, строка 226 · function

```
std::vector<std::vector<VtValue>> SdrShaderNodeQueryResult::GetValues()
```

Возвращает результат std::move с аргументами _values. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 226–228

```
227 Возвращает std::move(_values)
```

