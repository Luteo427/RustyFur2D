# Записи 316001–317000

[По модулям](README.md) · [Предыдущий том](symbols-0316.md) · [Следующий том](symbols-0318.md)

<a id="sym-316001"></a>

## InitializePyWrapperArrayType::FSequenceFuncs::ConcatInplace

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperArray.cpp, строка 1010 · function

```
PyObject * InitializePyWrapperArrayType::FSequenceFuncs::ConcatInplace(FPyWrapperArray * InSelf,PyObject * InOther)
```

AST · строки 1010–1017

```
1012 Если (FPyWrapperArray::ConcatInplace(InSelf, InOther) != 0)
1014   Возвращает nullptr
1016 Операция — Py_RETURN_NONE
```

<a id="sym-316002"></a>

## InitializePyWrapperArrayType::FSequenceFuncs::Repeat

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperArray.cpp, строка 1019 · function

```
PyObject * InitializePyWrapperArrayType::FSequenceFuncs::Repeat(FPyWrapperArray * InSelf,Py_ssize_t InMultiplier)
```

AST · строки 1019–1022

```
1021 Возвращает (PyObject*)FPyWrapperArray::Repeat(InSelf, InMultiplier)
```

<a id="sym-316003"></a>

## InitializePyWrapperArrayType::FSequenceFuncs::RepeatInplace

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperArray.cpp, строка 1024 · function

```
PyObject * InitializePyWrapperArrayType::FSequenceFuncs::RepeatInplace(FPyWrapperArray * InSelf,Py_ssize_t InMultiplier)
```

AST · строки 1024–1032

```
1026 Если (FPyWrapperArray::RepeatInplace(InSelf, InMultiplier) != 0)
1028   Возвращает nullptr
1031 Операция — Py_RETURN_NONE
```

<a id="sym-316004"></a>

## InitializePyWrapperArrayType::FSequenceFuncs::GetSlice

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperArray.cpp, строка 1034 · function

```
PyObject * InitializePyWrapperArrayType::FSequenceFuncs::GetSlice(FPyWrapperArray * InSelf,Py_ssize_t InSliceStart,Py_ssize_t InSliceStop)
```

AST · строки 1034–1063

```
1036 Если (!FPyWrapperArray::ValidateInternalState(InSelf))
1038   Возвращает nullptr
1041 Объявляет — FScriptArrayHelper SelfScriptArrayHelper(InSelf->ArrayProp, InSelf->ArrayInstance);
1042 Объявляет — const int32 SelfElementCount = SelfScriptArrayHelper.Num();
1043 Объявляет — const Py_ssize_t ResolvedSliceStart = PyUtil::ResolveContainerIndexParam(InSliceStart, SelfElementCount);
1044 Объявляет — const Py_ssize_t ResolvedSliceStop = PyUtil::ResolveContainerIndexParam(InSliceStop, SelfElementCount);
1046 Объявляет — const Py_ssize_t SliceLen = FMath::Max(ResolvedSliceStop - ResolvedSliceStart, (Py_ssize_t)0);
1048 Объявляет — const PyUtil::FPropertyDef SelfElementDef = InSelf->ArrayProp->Inner;
1049 Объявляет — FPyWrapperArrayPtr NewArray = FPyWrapperArrayPtr::StealReference(FPyWrapperArray::New(Py_TYPE(InSelf)));
1050 Если (FPyWrapperArray::Init(NewArray, SelfElementDef) != 0)
1052   Возвращает nullptr
1055 Объявляет — FScriptArrayHelper NewScriptArrayHelper(NewArray->ArrayProp, NewArray->ArrayInstance);
1056 Вызывает NewScriptArrayHelper.Resize(SliceLen)
1058 Цикл — for (Py_ssize_t ElementIndex = ResolvedSliceStart; ElementIndex < ResolvedSliceStop; ++ElementIndex)
1060   Вызывает InSelf->ArrayProp->Inner->CopyCompleteValue(NewScriptArrayHelper.GetRawPtr((int32)(ElementIndex - ResolvedSliceStart)), SelfScriptArrayHelper.GetRawPtr((int32)ElementIndex))
1062 Возвращает (PyObject*)NewArray.Release()
```

<a id="sym-316005"></a>

## InitializePyWrapperArrayType::FSequenceFuncs::SetSlice

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperArray.cpp, строка 1065 · function

```
int InitializePyWrapperArrayType::FSequenceFuncs::SetSlice(FPyWrapperArray * InSelf,Py_ssize_t InSliceStart,Py_ssize_t InSliceStop,PyObject * InValue)
```

AST · строки 1065–1107

```
1067 Если (!FPyWrapperArray::ValidateInternalState(InSelf))
1069   Возвращает -1
1072 Объявляет — FScriptArrayHelper SelfScriptArrayHelper(InSelf->ArrayProp, InSelf->ArrayInstance);
1073 Объявляет — const int32 SelfElementCount = SelfScriptArrayHelper.Num();
1074 Объявляет — const Py_ssize_t ResolvedSliceStart = PyUtil::ResolveContainerIndexParam(InSliceStart, SelfElementCount);
1075 Объявляет — const Py_ssize_t ResolvedSliceStop = PyUtil::ResolveContainerIndexParam(InSliceStop, SelfElementCount);
1077 Объявляет — const Py_ssize_t SliceLen = FMath::Max(ResolvedSliceStop - ResolvedSliceStart, (Py_ssize_t)0);
1080 Объявляет — FPyWrapperArrayPtr Value;
1081 Если (InValue)
1083   Объявляет — const PyUtil::FPropertyDef SelfElementDef = InSelf->ArrayProp->Inner;
1084   Записывает в Value значение FPyWrapperArrayPtr::StealReference(FPyWrapperArray::CastPyObject(InValue, &PyWrapperArrayType, SelfElementDef))
1085   Если (!Value)
1087     Вызывает PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Cannot assign type '%s' to type '%s' during a slice"), *PyUtil::GetFriendlyTypename(InSelf), *PyUtil::GetFriendlyTypename(InValue)))
1088     Возвращает -1
1092 Вызывает SelfScriptArrayHelper.RemoveValues((int32)ResolvedSliceStart, (int32)SliceLen)
1094 Если (Value)
1096   Объявляет — FScriptArrayHelper ValueScriptArrayHelper(Value->ArrayProp, Value->ArrayInstance);
1097   Объявляет — const int32 ValueElementCount = ValueScriptArrayHelper.Num();
1099   Вызывает SelfScriptArrayHelper.InsertValues((int32)ResolvedSliceStart, ValueElementCount)
1100   Цикл — for (int32 ElementIndex = 0; ElementIndex < ValueElementCount; ++ElementIndex)
1102     Вызывает InSelf->ArrayProp->Inner->CopyCompleteValue(SelfScriptArrayHelper.GetRawPtr(ResolvedSliceStart + ElementIndex), ValueScriptArrayHelper.GetRawPtr(ElementIndex))
1106 Возвращает 0
```

<a id="sym-316006"></a>

## InitializePyWrapperArrayType::FMappingFuncs::GetItem

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperArray.cpp, строка 1112 · function

```
PyObject * InitializePyWrapperArrayType::FMappingFuncs::GetItem(FPyWrapperArray * InSelf,PyObject * InIndexer)
```

AST · строки 1112–1149

```
1114 Если (!FPyWrapperArray::ValidateInternalState(InSelf))
1116   Возвращает nullptr
1120 Объявляет — int32 Index = 0;
1121 Если (PyConversion::Nativize(InIndexer, Index, PyConversion::ESetErrorState::No))
1123   Возвращает FPyWrapperArray::GetItem(InSelf, (Py_ssize_t)Index)
1126 Если (PySlice_Check(InIndexer))
1128   Объявляет — Py_ssize_t SliceStart = 0;
1129   Объявляет — Py_ssize_t SliceStop = 0;
1130   Объявляет — Py_ssize_t SliceStep = 0;
1131   Объявляет — Py_ssize_t SliceLen = 0;
1132   Если (PySlice_GetIndicesEx((PyUtil::FPySliceType*)InIndexer, FPyWrapperArray::Len(InSelf), &SliceStart, &SliceStop, &SliceStep, &SliceLen) != 0)
1134     Возвращает nullptr
1136   Если (SliceStep == 1)
1138     Возвращает FSequenceFuncs::GetSlice(InSelf, SliceStart, SliceStop)
1140   Иначе
1142     Вызывает PyUtil::SetPythonError(PyExc_Exception, InSelf, TEXT("Slice step must be 1"))
1143     Возвращает nullptr
1147 Вызывает PyUtil::SetPythonError(PyExc_Exception, InSelf, *FString::Printf(TEXT("Indexer '%s' was invalid for '%s' (%s)"), *PyUtil::GetFriendlyTypename(InIndexer), *InSelf->ArrayProp->GetName(), *InSelf->ArrayProp->GetClass()->GetName()))
1148 Возвращает nullptr
```

<a id="sym-316007"></a>

## InitializePyWrapperArrayType::FMappingFuncs::SetItem

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperArray.cpp, строка 1151 · function

```
int InitializePyWrapperArrayType::FMappingFuncs::SetItem(FPyWrapperArray * InSelf,PyObject * InIndexer,PyObject * InValue)
```

AST · строки 1151–1188

```
1153 Если (!FPyWrapperArray::ValidateInternalState(InSelf))
1155   Возвращает -1
1159 Объявляет — int32 Index = 0;
1160 Если (PyConversion::Nativize(InIndexer, Index, PyConversion::ESetErrorState::No))
1162   Возвращает FPyWrapperArray::SetItem(InSelf, (Py_ssize_t)Index, InValue)
1165 Если (PySlice_Check(InIndexer))
1167   Объявляет — Py_ssize_t SliceStart = 0;
1168   Объявляет — Py_ssize_t SliceStop = 0;
1169   Объявляет — Py_ssize_t SliceStep = 0;
1170   Объявляет — Py_ssize_t SliceLen = 0;
1171   Если (PySlice_GetIndicesEx((PyUtil::FPySliceType*)InIndexer, FPyWrapperArray::Len(InSelf), &SliceStart, &SliceStop, &SliceStep, &SliceLen) != 0)
1173     Возвращает -1
1175   Если (SliceStep == 1)
1177     Возвращает FSequenceFuncs::SetSlice(InSelf, SliceStart, SliceStop, InValue)
1179   Иначе
1181     Вызывает PyUtil::SetPythonError(PyExc_Exception, InSelf, TEXT("Slice step must be 1"))
1182     Возвращает -1
1186 Вызывает PyUtil::SetPythonError(PyExc_Exception, InSelf, *FString::Printf(TEXT("Indexer '%s' was invalid for '%s' (%s)"), *PyUtil::GetFriendlyTypename(InIndexer), *InSelf->ArrayProp->GetName(), *InSelf->ArrayProp->GetClass()->GetName()))
1187 Возвращает -1
```

<a id="sym-316008"></a>

## InitializePyWrapperArrayType::FMethods::GetClassItem

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperArray.cpp, строка 1194 · function

```
PyObject * InitializePyWrapperArrayType::FMethods::GetClassItem(PyObject * Type,PyObject * Item)
```

AST · строки 1194–1198

```
1196 Вызывает Py_INCREF(Type)
1197 Возвращает Type
```

<a id="sym-316009"></a>

## InitializePyWrapperArrayType::FMethods::Cast

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperArray.cpp, строка 1200 · function

```
PyObject * InitializePyWrapperArrayType::FMethods::Cast(PyTypeObject * InType,PyObject * InArgs,PyObject * InKwds)
```

AST · строки 1200–1223

```
1202 Объявляет — PyObject* PyTypeObj = nullptr;
1203 Объявляет — PyObject* PyObj = nullptr;
1205 Объявляет — static const char *ArgsKwdList[] = { "type", "obj", nullptr };
1206 Если (PyArg_ParseTupleAndKeywords(InArgs, InKwds, "OO:call", (char**)ArgsKwdList, &PyTypeObj, &PyObj))
1208   Объявляет — PyUtil::FPropertyDef ArrayElementDef;
1209   Если (PyUtil::ValidateContainerTypeParam(PyTypeObj, ArrayElementDef, "type", *PyUtil::GetErrorContext(InType)) != 0)
1211     Возвращает nullptr
1214   Объявляет — PyObject* PyCastResult = (PyObject*)FPyWrapperArray::CastPyObject(PyObj, InType, ArrayElementDef);
1215   Если (!PyCastResult)
1217     Вызывает PyUtil::SetPythonError(PyExc_TypeError, InType, *FString::Printf(TEXT("Cannot cast type '%s' to '%s'"), *PyUtil::GetFriendlyTypename(PyObj), *PyUtil::GetFriendlyTypename(InType)))
1219   Возвращает PyCastResult
1222 Возвращает nullptr
```

<a id="sym-316010"></a>

## InitializePyWrapperArrayType::FMethods::Copy

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperArray.cpp, строка 1225 · function

```
PyObject * InitializePyWrapperArrayType::FMethods::Copy(FPyWrapperArray * InSelf)
```

AST · строки 1225–1233

```
1227 Если (!FPyWrapperArray::ValidateInternalState(InSelf))
1229   Возвращает nullptr
1232 Возвращает (PyObject*)FPyWrapperArrayFactory::Get().CreateInstance(InSelf->ArrayInstance, InSelf->ArrayProp, FPyWrapperOwnerContext(), EPyConversionMethod::Copy)
```

<a id="sym-316011"></a>

## InitializePyWrapperArrayType::FMethods::Append

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperArray.cpp, строка 1235 · function

```
PyObject * InitializePyWrapperArrayType::FMethods::Append(FPyWrapperArray * InSelf,PyObject * InArgs)
```

AST · строки 1235–1249

```
1237 Объявляет — PyObject* PyObj = nullptr;
1238 Если (!PyArg_ParseTuple(InArgs, "O:append", &PyObj))
1240   Возвращает nullptr
1243 Если (FPyWrapperArray::Append(InSelf, PyObj) != 0)
1245   Возвращает nullptr
1248 Операция — Py_RETURN_NONE
```

<a id="sym-316012"></a>

## InitializePyWrapperArrayType::FMethods::Count

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperArray.cpp, строка 1251 · function

```
PyObject * InitializePyWrapperArrayType::FMethods::Count(FPyWrapperArray * InSelf,PyObject * InArgs)
```

AST · строки 1251–1266

```
1253 Объявляет — PyObject* PyObj = nullptr;
1254 Если (!PyArg_ParseTuple(InArgs, "O:count", &PyObj))
1256   Возвращает nullptr
1259 Объявляет — const int32 ValueCount = FPyWrapperArray::Count(InSelf, PyObj);
1260 Если (ValueCount == -1)
1262   Возвращает nullptr
1265 Возвращает PyConversion::Pythonize(ValueCount)
```

<a id="sym-316013"></a>

## InitializePyWrapperArrayType::FMethods::Extend

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperArray.cpp, строка 1268 · function

```
PyObject * InitializePyWrapperArrayType::FMethods::Extend(FPyWrapperArray * InSelf,PyObject * InArgs)
```

AST · строки 1268–1282

```
1270 Объявляет — PyObject* PyObj = nullptr;
1271 Если (!PyArg_ParseTuple(InArgs, "O:extend", &PyObj))
1273   Возвращает nullptr
1276 Если (FPyWrapperArray::ConcatInplace(InSelf, PyObj) != 0)
1278   Возвращает nullptr
1281 Операция — Py_RETURN_NONE
```

<a id="sym-316014"></a>

## InitializePyWrapperArrayType::FMethods::Index

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperArray.cpp, строка 1284 · function

```
PyObject * InitializePyWrapperArrayType::FMethods::Index(FPyWrapperArray * InSelf,PyObject * InArgs,PyObject * InKwds)
```

AST · строки 1284–1317

```
1286 Объявляет — PyObject* PyValueObj = nullptr;
1287 Объявляет — PyObject* PyStartObj = nullptr;
1288 Объявляет — PyObject* PyStopObj = nullptr;
1290 Объявляет — static const char *ArgsKwdList[] = { "value", "start", "stop", nullptr };
1291 Если (!PyArg_ParseTupleAndKeywords(InArgs, InKwds, "O|OO:index", (char**)ArgsKwdList, &PyValueObj, &PyStartObj, &PyStopObj))
1293   Возвращает nullptr
1296 Объявляет — int32 StartIndex = 0;
1297 Если (PyStartObj && !PyConversion::Nativize(PyStartObj, StartIndex))
1299   Вызывает PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Failed to convert 'start' (%s) to 'int32'"), *PyUtil::GetFriendlyTypename(PyStartObj)))
1300   Возвращает nullptr
1303 Объявляет — int32 StopIndex = -1;
1304 Если (PyStopObj && !PyConversion::Nativize(PyStopObj, StopIndex))
1306   Вызывает PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Failed to convert 'stop' (%s) to 'int32'"), *PyUtil::GetFriendlyTypename(PyStopObj)))
1307   Возвращает nullptr
1310 Объявляет — const int32 ValueIndex = FPyWrapperArray::Index(InSelf, PyValueObj, StartIndex, StopIndex);
1311 Если (ValueIndex == -1)
1313   Возвращает nullptr
1316 Возвращает PyConversion::Pythonize(ValueIndex)
```

<a id="sym-316015"></a>

## InitializePyWrapperArrayType::FMethods::Insert

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperArray.cpp, строка 1319 · function

```
PyObject * InitializePyWrapperArrayType::FMethods::Insert(FPyWrapperArray * InSelf,PyObject * InArgs,PyObject * InKwds)
```

AST · строки 1319–1343

```
1321 Объявляет — PyObject* PyIndexObj = nullptr;
1322 Объявляет — PyObject* PyValueObj = nullptr;
1324 Объявляет — static const char *ArgsKwdList[] = { "index", "value", nullptr };
1325 Если (!PyArg_ParseTupleAndKeywords(InArgs, InKwds, "OO:insert", (char**)ArgsKwdList, &PyIndexObj, &PyValueObj))
1327   Возвращает nullptr
1330 Объявляет — int32 InsertIndex = 0;
1331 Если (!PyConversion::Nativize(PyIndexObj, InsertIndex))
1333   Вызывает PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Failed to convert 'index' (%s) to 'int32'"), *PyUtil::GetFriendlyTypename(PyIndexObj)))
1334   Возвращает nullptr
1337 Если (FPyWrapperArray::Insert(InSelf, InsertIndex, PyValueObj) != 0)
1339   Возвращает nullptr
1342 Операция — Py_RETURN_NONE
```

<a id="sym-316016"></a>

## InitializePyWrapperArrayType::FMethods::Pop

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperArray.cpp, строка 1345 · function

```
PyObject * InitializePyWrapperArrayType::FMethods::Pop(FPyWrapperArray * InSelf,PyObject * InArgs)
```

AST · строки 1345–1361

```
1347 Объявляет — PyObject* PyObj = nullptr;
1348 Если (!PyArg_ParseTuple(InArgs, "|O:pop", &PyObj))
1350   Возвращает nullptr
1353 Объявляет — int32 ValueIndex = INDEX_NONE;
1354 Если (PyObj && !PyConversion::Nativize(PyObj, ValueIndex))
1356   Вызывает PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Failed to convert 'index' (%s) to 'int32'"), *PyUtil::GetFriendlyTypename(PyObj)))
1357   Возвращает nullptr
1360 Возвращает FPyWrapperArray::Pop(InSelf, ValueIndex)
```

<a id="sym-316017"></a>

## InitializePyWrapperArrayType::FMethods::Clear

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperArray.cpp, строка 1363 · function

```
PyObject * InitializePyWrapperArrayType::FMethods::Clear(FPyWrapperArray * InSelf)
```

AST · строки 1363–1371

```
1365 Если (FPyWrapperArray::Clear(InSelf) != 0)
1367   Возвращает nullptr
1370 Операция — Py_RETURN_NONE
```

<a id="sym-316018"></a>

## InitializePyWrapperArrayType::FMethods::Remove

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperArray.cpp, строка 1373 · function

```
PyObject * InitializePyWrapperArrayType::FMethods::Remove(FPyWrapperArray * InSelf,PyObject * InArgs)
```

AST · строки 1373–1387

```
1375 Объявляет — PyObject* PyObj = nullptr;
1376 Если (!PyArg_ParseTuple(InArgs, "O:remove", &PyObj))
1378   Возвращает nullptr
1381 Если (FPyWrapperArray::Remove(InSelf, PyObj) != 0)
1383   Возвращает nullptr
1386 Операция — Py_RETURN_NONE
```

<a id="sym-316019"></a>

## InitializePyWrapperArrayType::FMethods::Reverse

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperArray.cpp, строка 1389 · function

```
PyObject * InitializePyWrapperArrayType::FMethods::Reverse(FPyWrapperArray * InSelf)
```

AST · строки 1389–1397

```
1391 Если (FPyWrapperArray::Reverse(InSelf) != 0)
1393   Возвращает nullptr
1396 Операция — Py_RETURN_NONE
```

<a id="sym-316020"></a>

## InitializePyWrapperArrayType::FMethods::Sort

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperArray.cpp, строка 1399 · function

```
PyObject * InitializePyWrapperArrayType::FMethods::Sort(FPyWrapperArray * InSelf,PyObject * InArgs,PyObject * InKwds)
```

AST · строки 1399–1423

```
1401 Объявляет — PyObject* PyKeyObj = nullptr;
1402 Объявляет — PyObject* PyReverseObj = nullptr;
1404 Объявляет — static const char *ArgsKwdList[] = { "key", "reverse", nullptr };
1405 Если (!PyArg_ParseTupleAndKeywords(InArgs, InKwds, "|OO:sort", (char**)ArgsKwdList, &PyKeyObj, &PyReverseObj))
1407   Возвращает nullptr
1410 Объявляет — bool bReverse = false;
1411 Если (PyReverseObj && !PyConversion::Nativize(PyReverseObj, bReverse))
1413   Вызывает PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Failed to convert 'reverse' (%s) to 'bool'"), *PyUtil::GetFriendlyTypename(PyReverseObj)))
1414   Возвращает nullptr
1417 Если (FPyWrapperArray::Sort(InSelf, PyKeyObj, bReverse) != 0)
1419   Возвращает nullptr
1422 Операция — Py_RETURN_NONE
```

<a id="sym-316021"></a>

## InitializePyWrapperArrayType::FMethods::Resize

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperArray.cpp, строка 1425 · function

```
PyObject * InitializePyWrapperArrayType::FMethods::Resize(FPyWrapperArray * InSelf,PyObject * InArgs)
```

AST · строки 1425–1445

```
1427 Объявляет — PyObject* PyObj = nullptr;
1428 Если (!PyArg_ParseTuple(InArgs, "O:resize", &PyObj))
1430   Возвращает nullptr
1433 Объявляет — int32 Len = 0;
1434 Если (PyUtil::ValidateContainerLenParam(PyObj, Len, "len", *PyUtil::GetErrorContext(InSelf)) != 0)
1436   Возвращает nullptr
1439 Если (FPyWrapperArray::Resize(InSelf, Len) != 0)
1441   Возвращает nullptr
1444 Операция — Py_RETURN_NONE
```

<a id="sym-316022"></a>

## InitializePyWrapperArrayIteratorType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperArray.cpp, строка 1508 · function

```
PyTypeObject InitializePyWrapperArrayIteratorType()
```

AST с фрагментами · строки 1508–1566

```
1510 Операция — struct FFuncs { static PyObject* New(PyTypeObject* InType, PyObject* InArgs, PyObject* InKwds) { return (PyObject*)FPyWrapperArrayIterator::New(InType); } static void Dealloc(FPyWrapperArrayIterator* InSelf) { FPyWrapperArrayIterator::Free(InSelf); } static int Init(FPyWrapperArrayIterator* InSelf, PyObject* InArgs, PyObject* InKwds) { PyObject* PyObj = nullptr; if (!PyArg_ParseTuple(InArgs, "O:call", &PyObj)) { return -1; } if (PyObject_IsInstance(PyObj, (PyObject*)&PyWrapperArrayType) != 1) { PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Cannot initialize '%s' with an instance of '%s'"), *PyUtil::GetFriendlyTypename(InSelf), *PyUtil::GetFriendlyTypename(PyObj))); return -1; } return FPyWrapperArrayIterator::Init(InSelf, (FPyWrapperArray*)PyObj); } static FPyWrapperArrayIterator* GetIter(FPyWrapperArrayIterator* InSelf) { return FPyWrapperArrayIterator::GetIter(InSelf); } static PyObject* IterNext(FPyWrapperArrayIterator* InSelf) { return FPyWrapperArrayIterator::IterNext(InSelf); } }
1550 Объявляет — PyTypeObject PyType = { PyVarObject_HEAD_INIT(nullptr, 0) "ArrayIterator", /* tp_name */ sizeof(FPyWrapperArrayIterator), /* tp_basicsize */ };
1556 Записывает в PyType.tp_new значение (newfunc)&FFuncs::New
1557 Записывает в PyType.tp_dealloc значение (destructor)&FFuncs::Dealloc
1558 Записывает в PyType.tp_init значение (initproc)&FFuncs::Init
1559 Записывает в PyType.tp_iter значение (getiterfunc)&FFuncs::GetIter
1560 Записывает в PyType.tp_iternext значение (iternextfunc)&FFuncs::IterNext
1562 Записывает в PyType.tp_flags значение Py_TPFLAGS_DEFAULT
1563 Записывает в PyType.tp_doc значение "Type for all Unreal exposed array iterators"
1565 Возвращает PyType
```

<a id="sym-316023"></a>

## InitializePyWrapperArrayIteratorType::FFuncs::New

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperArray.cpp, строка 1512 · function

```
PyObject * InitializePyWrapperArrayIteratorType::FFuncs::New(PyTypeObject * InType,PyObject * InArgs,PyObject * InKwds)
```

AST · строки 1512–1515

```
1514 Возвращает (PyObject*)FPyWrapperArrayIterator::New(InType)
```

<a id="sym-316024"></a>

## InitializePyWrapperArrayIteratorType::FFuncs::Dealloc

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperArray.cpp, строка 1517 · function

```
void InitializePyWrapperArrayIteratorType::FFuncs::Dealloc(FPyWrapperArrayIterator * InSelf)
```

Передаёт управление FPyWrapperArrayIterator::Free с аргументами InSelf. Сам вызов записан как отдельная инструкция.

AST · строки 1517–1520

```
1519 Вызывает FPyWrapperArrayIterator::Free(InSelf)
```

<a id="sym-316025"></a>

## InitializePyWrapperArrayIteratorType::FFuncs::Init

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperArray.cpp, строка 1522 · function

```
int InitializePyWrapperArrayIteratorType::FFuncs::Init(FPyWrapperArrayIterator * InSelf,PyObject * InArgs,PyObject * InKwds)
```

AST · строки 1522–1537

```
1524 Объявляет — PyObject* PyObj = nullptr;
1525 Если (!PyArg_ParseTuple(InArgs, "O:call", &PyObj))
1527   Возвращает -1
1530 Если (PyObject_IsInstance(PyObj, (PyObject*)&PyWrapperArrayType) != 1)
1532   Вызывает PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Cannot initialize '%s' with an instance of '%s'"), *PyUtil::GetFriendlyTypename(InSelf), *PyUtil::GetFriendlyTypename(PyObj)))
1533   Возвращает -1
1536 Возвращает FPyWrapperArrayIterator::Init(InSelf, (FPyWrapperArray*)PyObj)
```

<a id="sym-316026"></a>

## InitializePyWrapperArrayIteratorType::FFuncs::GetIter

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperArray.cpp, строка 1539 · function

```
FPyWrapperArrayIterator * InitializePyWrapperArrayIteratorType::FFuncs::GetIter(FPyWrapperArrayIterator * InSelf)
```

Возвращает результат FPyWrapperArrayIterator::GetIter с аргументами InSelf. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1539–1542

```
1541 Возвращает FPyWrapperArrayIterator::GetIter(InSelf)
```

<a id="sym-316027"></a>

## InitializePyWrapperArrayIteratorType::FFuncs::IterNext

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperArray.cpp, строка 1544 · function

```
PyObject * InitializePyWrapperArrayIteratorType::FFuncs::IterNext(FPyWrapperArrayIterator * InSelf)
```

Возвращает результат FPyWrapperArrayIterator::IterNext с аргументами InSelf. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1544–1547

```
1546 Возвращает FPyWrapperArrayIterator::IterNext(InSelf)
```

<a id="sym-316028"></a>

## FPyWrapperArrayMetaData::AddInstanceReferencedObjects

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperArray.cpp, строка 1571 · function

```
void FPyWrapperArrayMetaData::AddInstanceReferencedObjects(FPyWrapperBase * Instance,FReferenceCollector & Collector)
```

AST · строки 1571–1579

```
1573 Объявляет — FPyWrapperArray* Self = static_cast<FPyWrapperArray*>(Instance);
1574 Если (Self->ArrayProp && Self->ArrayInstance && !Self->OwnerContext.HasOwner())
1576   Вызывает Self->ArrayProp.AddReferencedObjects(Collector)
1577   Вызывает FPyReferenceCollector::AddReferencedObjectsFromProperty(Collector, Self->ArrayProp, Self->ArrayInstance)
```

<a id="sym-316029"></a>

## InitializePyWrapperArray

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperArray.h, строка 15 · prototype

```
void InitializePyWrapperArray(PyGenUtil::FNativePythonModule & ModuleInfo)
```

[Разбор связанной реализации](symbols-0316.md#sym-315960)

Комментарий исходника

```
Initialize the PyWrapperArray types and add them to the given Python module
```

<a id="sym-316030"></a>

## FPyWrapperArray::New

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperArray.h, строка 30 · prototype

```
FPyWrapperArray * FPyWrapperArray::New(PyTypeObject * InType)
```

[Разбор связанной реализации](symbols-0316.md#sym-315961)

Комментарий исходника

```
New this wrapper instance (called via tp_new for Python, or directly in C++)
```

<a id="sym-316031"></a>

## FPyWrapperArray::Free

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperArray.h, строка 33 · prototype

```
void FPyWrapperArray::Free(FPyWrapperArray * InSelf)
```

[Разбор связанной реализации](symbols-0316.md#sym-315962)

Комментарий исходника

```
Free this wrapper instance (called via tp_dealloc for Python)
```

<a id="sym-316032"></a>

## FPyWrapperArray::Init

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperArray.h, строка 36 · prototype

```
int FPyWrapperArray::Init(FPyWrapperArray * InSelf,const PyUtil::FPropertyDef & InElementDef)
```

[Разбор связанной реализации](symbols-0316.md#sym-315963)

Комментарий исходника

```
Initialize this wrapper (called via tp_init for Python, or directly in C++)
```

<a id="sym-316033"></a>

## FPyWrapperArray::Init

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperArray.h, строка 39 · prototype

```
int FPyWrapperArray::Init(FPyWrapperArray * InSelf,const FPyWrapperOwnerContext & InOwnerContext,const FArrayProperty * InProp,void * InValue,const EPyConversionMethod InConversionMethod)
```

[Разбор связанной реализации](symbols-0316.md#sym-315964)

Комментарий исходника

```
Initialize this wrapper instance to the given value (called via tp_init for Python, or directly in C++)
```

<a id="sym-316034"></a>

## FPyWrapperArray::Deinit

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperArray.h, строка 42 · prototype

```
void FPyWrapperArray::Deinit(FPyWrapperArray * InSelf)
```

[Разбор связанной реализации](symbols-0316.md#sym-315965)

Комментарий исходника

```
Deinitialize this wrapper instance (called via Init and Free to restore the instance to its New state)
```

<a id="sym-316035"></a>

## FPyWrapperArray::ValidateInternalState

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperArray.h, строка 45 · prototype

```
bool FPyWrapperArray::ValidateInternalState(FPyWrapperArray * InSelf)
```

[Разбор связанной реализации](symbols-0316.md#sym-315966)

Комментарий исходника

```
Called to validate the internal state of this wrapper instance prior to operating on it (should be called by all functions that expect to operate on an initialized type; will set an error state on failure)
```

<a id="sym-316036"></a>

## FPyWrapperArray::CastPyObject

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperArray.h, строка 48 · prototype

```
FPyWrapperArray * FPyWrapperArray::CastPyObject(PyObject * InPyObject,FPyConversionResult * OutCastResult=nullptr)
```

[Разбор связанной реализации](symbols-0316.md#sym-315967)

Комментарий исходника

```
Cast the given Python object to this wrapped type (returns a new reference)
```

<a id="sym-316037"></a>

## FPyWrapperArray::CastPyObject

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperArray.h, строка 51 · prototype

```
FPyWrapperArray * FPyWrapperArray::CastPyObject(PyObject * InPyObject,PyTypeObject * InType,const PyUtil::FPropertyDef & InElementDef,FPyConversionResult * OutCastResult=nullptr)
```

[Разбор связанной реализации](symbols-0316.md#sym-315968)

Комментарий исходника

```
Cast the given Python object to this wrapped type, or attempt to convert the type into a new wrapped instance (returns a new reference)
```

<a id="sym-316038"></a>

## FPyWrapperArray::Len

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperArray.h, строка 54 · prototype

```
Py_ssize_t FPyWrapperArray::Len(FPyWrapperArray * InSelf)
```

[Разбор связанной реализации](symbols-0316.md#sym-315969)

Комментарий исходника

```
Get the length of this container (equivalent to 'len(x)' in Python)
```

<a id="sym-316039"></a>

## FPyWrapperArray::GetItem

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperArray.h, строка 57 · prototype

```
PyObject * FPyWrapperArray::GetItem(FPyWrapperArray * InSelf,Py_ssize_t InIndex)
```

[Разбор связанной реализации](symbols-0316.md#sym-315970)

Комментарий исходника

```
Get the item at index N (equivalent to 'x[N]' in Python, returns new reference)
```

<a id="sym-316040"></a>

## FPyWrapperArray::SetItem

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperArray.h, строка 60 · prototype

```
int FPyWrapperArray::SetItem(FPyWrapperArray * InSelf,Py_ssize_t InIndex,PyObject * InValue)
```

[Разбор связанной реализации](symbols-0316.md#sym-315971)

Комментарий исходника

```
Set the item at index N (equivalent to 'x[N] = v' in Python)
```

<a id="sym-316041"></a>

## FPyWrapperArray::RemoveAt

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperArray.h, строка 63 · prototype

```
int FPyWrapperArray::RemoveAt(FPyWrapperArray * InSelf,Py_ssize_t InIndex)
```

[Разбор связанной реализации](symbols-0316.md#sym-315972)

Комментарий исходника

```
Removes the item at index N
```

<a id="sym-316042"></a>

## FPyWrapperArray::Contains

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperArray.h, строка 66 · prototype

```
int FPyWrapperArray::Contains(FPyWrapperArray * InSelf,PyObject * InValue)
```

[Разбор связанной реализации](symbols-0316.md#sym-315973)

Комментарий исходника

```
Does this container have an entry with the given value? (equivalent to 'v in x' in Python)
```

<a id="sym-316043"></a>

## FPyWrapperArray::Concat

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperArray.h, строка 69 · prototype

```
FPyWrapperArray * FPyWrapperArray::Concat(FPyWrapperArray * InSelf,PyObject * InOther)
```

[Разбор связанной реализации](symbols-0316.md#sym-315974)

Комментарий исходника

```
Concatenate the other object to this one, returning a new container (equivalent to 'x + o' in Python, returns new reference)
```

<a id="sym-316044"></a>

## FPyWrapperArray::ConcatInplace

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperArray.h, строка 72 · prototype

```
int FPyWrapperArray::ConcatInplace(FPyWrapperArray * InSelf,PyObject * InOther)
```

[Разбор связанной реализации](symbols-0316.md#sym-315975)

Комментарий исходника

```
Concatenate the other object to this one in-place (equivalent to 'x += o' in Python)
```

<a id="sym-316045"></a>

## FPyWrapperArray::Repeat

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperArray.h, строка 75 · prototype

```
FPyWrapperArray * FPyWrapperArray::Repeat(FPyWrapperArray * InSelf,Py_ssize_t InMultiplier)
```

[Разбор связанной реализации](symbols-0316.md#sym-315976)

Комментарий исходника

```
Repeat this container by N, returning a new container (equivalent to 'x * N' in Python, returns new reference)
```

<a id="sym-316046"></a>

## FPyWrapperArray::RepeatInplace

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperArray.h, строка 78 · prototype

```
int FPyWrapperArray::RepeatInplace(FPyWrapperArray * InSelf,Py_ssize_t InMultiplier)
```

[Разбор связанной реализации](symbols-0316.md#sym-315977)

Комментарий исходника

```
Repeat this container by N in-place (equivalent to 'x *= N' in Python)
```

<a id="sym-316047"></a>

## FPyWrapperArray::Append

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperArray.h, строка 81 · prototype

```
int FPyWrapperArray::Append(FPyWrapperArray * InSelf,PyObject * InValue)
```

[Разбор связанной реализации](symbols-0316.md#sym-315978)

Комментарий исходника

```
Append the given value to the end this container (equivalent to 'x.append(v)' in Python)
```

<a id="sym-316048"></a>

## FPyWrapperArray::Count

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperArray.h, строка 84 · prototype

```
Py_ssize_t FPyWrapperArray::Count(FPyWrapperArray * InSelf,PyObject * InValue)
```

[Разбор связанной реализации](symbols-0316.md#sym-315979)

Комментарий исходника

```
Count the number of times that the given value appears in this container (equivalent to 'x.count(v)' in Python)
```

<a id="sym-316049"></a>

## FPyWrapperArray::Index

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperArray.h, строка 87 · prototype

```
Py_ssize_t FPyWrapperArray::Index(FPyWrapperArray * InSelf,PyObject * InValue,Py_ssize_t InStartIndex=0,Py_ssize_t InStopIndex=INDEX_NONE)
```

[Разбор связанной реализации](symbols-0316.md#sym-315980)

Комментарий исходника

```
Get the index of the first the given value appears in this container (equivalent to 'x.index(v)' in Python)
```

<a id="sym-316050"></a>

## FPyWrapperArray::Insert

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperArray.h, строка 90 · prototype

```
int FPyWrapperArray::Insert(FPyWrapperArray * InSelf,Py_ssize_t InIndex,PyObject * InValue)
```

[Разбор связанной реализации](symbols-0316.md#sym-315981)

Комментарий исходника

```
Insert the given value into this container at the given index (equivalent to 'x.insert(i, v)' in Python)
```

<a id="sym-316051"></a>

## FPyWrapperArray::Pop

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperArray.h, строка 93 · prototype

```
PyObject * FPyWrapperArray::Pop(FPyWrapperArray * InSelf,Py_ssize_t InIndex=INDEX_NONE)
```

[Разбор связанной реализации](symbols-0316.md#sym-315982)

Комментарий исходника

```
Pop and return the value at the given index (or the end) of this container (equivalent to 'x.pop()' in Python)
```

<a id="sym-316052"></a>

## FPyWrapperArray::Remove

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperArray.h, строка 96 · prototype

```
int FPyWrapperArray::Remove(FPyWrapperArray * InSelf,PyObject * InValue)
```

[Разбор связанной реализации](symbols-0316.md#sym-315983)

Комментарий исходника

```
Remove the given value from this container (equivalent to 'x.remove(v)' in Python)
```

<a id="sym-316053"></a>

## FPyWrapperArray::Clear

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperArray.h, строка 99 · prototype

```
int FPyWrapperArray::Clear(FPyWrapperArray * InSelf)
```

[Разбор связанной реализации](symbols-0316.md#sym-315984)

Комментарий исходника

```
Remove all values from this container (equivalent to 'x.clear()' in Python)
```

<a id="sym-316054"></a>

## FPyWrapperArray::Reverse

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperArray.h, строка 102 · prototype

```
int FPyWrapperArray::Reverse(FPyWrapperArray * InSelf)
```

[Разбор связанной реализации](symbols-0316.md#sym-315985)

Комментарий исходника

```
Reverse this container (equivalent to 'x.reverse()' in Python)
```

<a id="sym-316055"></a>

## FPyWrapperArray::Sort

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperArray.h, строка 105 · prototype

```
int FPyWrapperArray::Sort(FPyWrapperArray * InSelf,PyObject * InKey,bool InReverse)
```

[Разбор связанной реализации](symbols-0316.md#sym-315986)

Комментарий исходника

```
Sort this container (equivalent to 'x.sort()' in Python)
```

<a id="sym-316056"></a>

## FPyWrapperArray::Resize

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperArray.h, строка 108 · prototype

```
int FPyWrapperArray::Resize(FPyWrapperArray * InSelf,Py_ssize_t InLen)
```

[Разбор связанной реализации](symbols-0316.md#sym-315987)

Комментарий исходника

```
Resize this container (equivalent to 'x.resize(l)' in Python)
```

<a id="sym-316057"></a>

## FPyWrapperArrayMetaData::FPyWrapperArrayMetaData

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperArray.h, строка 116 · function

```
FPyWrapperArrayMetaData,FGuid (0xFCD8DF06,0x7AD6426F,0x97482D82,0x6E100C39) FPyWrapperArrayMetaData::FPyWrapperArrayMetaData()
```

AST · строки 116–118

```
117 Пустое тело функции.
```

<a id="sym-316058"></a>

## FPyWrapperArrayMetaData::AddInstanceReferencedObjects

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperArray.h, строка 121 · prototype

```
void FPyWrapperArrayMetaData::AddInstanceReferencedObjects(FPyWrapperBase * Instance,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0317.md#sym-316028)

Комментарий исходника

```
Add object references from the given Python object to the given collector
```

<a id="sym-316059"></a>

## InitializePyWrapperBase

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperBase.cpp, строка 25 · function

```
void InitializePyWrapperBase(PyGenUtil::FNativePythonModule & ModuleInfo)
```

AST · строки 25–33

```
27 Если (PyType_Ready(&PyWrapperBaseType) == 0)
29   Вызывает ModuleInfo.AddType(&PyWrapperBaseType)
32 Вызывает PyType_Ready(&PyWrapperBaseMetaDataType)
```

<a id="sym-316060"></a>

## FPyWrapperBase::New

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperBase.cpp, строка 35 · function

```
FPyWrapperBase * FPyWrapperBase::New(PyTypeObject * InType)
```

AST · строки 35–43

```
37 Объявляет — FPyWrapperBase* Self = (FPyWrapperBase*)InType->tp_alloc(InType, 0);
38 Если (Self)
40   Вызывает FPyReferenceCollector::Get().AddWrappedInstance(Self)
42 Возвращает Self
```

<a id="sym-316061"></a>

## FPyWrapperBase::Free

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperBase.cpp, строка 45 · function

```
void FPyWrapperBase::Free(FPyWrapperBase * InSelf)
```

AST · строки 45–50

```
47 Вызывает FPyReferenceCollector::Get().RemoveWrappedInstance(InSelf)
48 Вызывает Deinit(InSelf)
49 Вызывает Py_TYPE(InSelf)->tp_free((PyObject*)InSelf)
```

<a id="sym-316062"></a>

## FPyWrapperBase::Init

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperBase.cpp, строка 52 · function

```
int FPyWrapperBase::Init(FPyWrapperBase * InSelf)
```

AST · строки 52–56

```
54 Вызывает Deinit(InSelf)
55 Возвращает 0
```

<a id="sym-316063"></a>

## FPyWrapperBase::Deinit

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperBase.cpp, строка 58 · function

```
void FPyWrapperBase::Deinit(FPyWrapperBase * InSelf)
```

AST · строки 58–60

```
59 Пустое тело функции.
```

<a id="sym-316064"></a>

## InitializePyWrapperBaseType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperBase.cpp, строка 62 · function

```
PyTypeObject InitializePyWrapperBaseType()
```

AST с фрагментами · строки 62–96

```
64 Операция — struct FFuncs { static PyObject* New(PyTypeObject* InType, PyObject* InArgs, PyObject* InKwds) { return (PyObject*)FPyWrapperBase::New(InType); } static void Dealloc(FPyWrapperBase* InSelf) { FPyWrapperBase::Free(InSelf); } static int Init(FPyWrapperBase* InSelf, PyObject* InArgs, PyObject* InKwds) { return FPyWrapperBase::Init(InSelf); } }
82 Объявляет — PyTypeObject PyType = { PyVarObject_HEAD_INIT(nullptr, 0) "_WrapperBase", /* tp_name */ sizeof(FPyWrapperBase), /* tp_basicsize */ };
88 Записывает в PyType.tp_new значение (newfunc)&FFuncs::New
89 Записывает в PyType.tp_dealloc значение (destructor)&FFuncs::Dealloc
90 Записывает в PyType.tp_init значение (initproc)&FFuncs::Init
92 Записывает в PyType.tp_flags значение Py_TPFLAGS_DEFAULT
93 Записывает в PyType.tp_doc значение "Base type for all Unreal exposed types"
95 Возвращает PyType
```

<a id="sym-316065"></a>

## InitializePyWrapperBaseType::FFuncs::New

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperBase.cpp, строка 66 · function

```
PyObject * InitializePyWrapperBaseType::FFuncs::New(PyTypeObject * InType,PyObject * InArgs,PyObject * InKwds)
```

AST · строки 66–69

```
68 Возвращает (PyObject*)FPyWrapperBase::New(InType)
```

<a id="sym-316066"></a>

## InitializePyWrapperBaseType::FFuncs::Dealloc

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperBase.cpp, строка 71 · function

```
void InitializePyWrapperBaseType::FFuncs::Dealloc(FPyWrapperBase * InSelf)
```

Передаёт управление FPyWrapperBase::Free с аргументами InSelf. Сам вызов записан как отдельная инструкция.

AST · строки 71–74

```
73 Вызывает FPyWrapperBase::Free(InSelf)
```

<a id="sym-316067"></a>

## InitializePyWrapperBaseType::FFuncs::Init

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperBase.cpp, строка 76 · function

```
int InitializePyWrapperBaseType::FFuncs::Init(FPyWrapperBase * InSelf,PyObject * InArgs,PyObject * InKwds)
```

Возвращает результат FPyWrapperBase::Init с аргументами InSelf. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–79

```
78 Возвращает FPyWrapperBase::Init(InSelf)
```

<a id="sym-316068"></a>

## InitializePyWrapperBaseMetaDataType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperBase.cpp, строка 98 · function

```
PyTypeObject InitializePyWrapperBaseMetaDataType()
```

AST с фрагментами · строки 98–112

```
100 Объявляет — PyTypeObject PyType = { PyVarObject_HEAD_INIT(nullptr, 0) "PyWrapperBaseMetaData", /* tp_name */ sizeof(FPyWrapperBaseMetaDataObject), /* tp_basicsize */ };
106 Записывает в PyType.tp_new значение (newfunc)&PyType_GenericNew
108 Записывает в PyType.tp_flags значение Py_TPFLAGS_DEFAULT
109 Записывает в PyType.tp_doc значение "Python wrapper object for FPyWrapperBaseMetaData"
111 Возвращает PyType
```

<a id="sym-316069"></a>

## FPyWrapperBaseMetaData::SetMetaData

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperBase.cpp, строка 117 · function

```
void FPyWrapperBaseMetaData::SetMetaData(PyTypeObject * PyType,FPyWrapperBaseMetaData * MetaData)
```

AST · строки 117–135

```
119 Если (PyType && PyType->tp_dict)
121   Объявляет — FPyScopedGIL GIL;
123   Объявляет — FPyWrapperBaseMetaDataObject* PyWrapperMetaData = (FPyWrapperBaseMetaDataObject*)PyDict_GetItemString(PyType->tp_dict, "_wrapper_meta_data");
124   Если (!PyWrapperMetaData)
126     Записывает в PyWrapperMetaData значение (FPyWrapperBaseMetaDataObject*)PyObject_CallObject((PyObject*)&PyWrapperBaseMetaDataType, nullptr)
127     Вызывает checkf(PyWrapperMetaData, TEXT("PyWrapperMetaData is null for PyType: %s"), *PyUtil::GetFriendlyTypename(PyType))
130     Вызывает PyDict_SetItemString(PyType->tp_dict, "_wrapper_meta_data", (PyObject*)PyWrapperMetaData)
131     Вызывает Py_DECREF(PyWrapperMetaData)
133   Записывает в PyWrapperMetaData->MetaData значение MetaData
```

<a id="sym-316070"></a>

## FPyWrapperBaseMetaData::GetMetaData

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperBase.cpp, строка 137 · function

```
FPyWrapperBaseMetaData * FPyWrapperBaseMetaData::GetMetaData(PyTypeObject * PyType)
```

AST · строки 137–150

```
139 Если (PyType && PyType->tp_dict)
141   Объявляет — FPyScopedGIL GIL;
143   Объявляет — FPyWrapperBaseMetaDataObject* PyWrapperMetaData = (FPyWrapperBaseMetaDataObject*)PyDict_GetItemString(PyType->tp_dict, "_wrapper_meta_data");
144   Если (PyWrapperMetaData)
146     Возвращает PyWrapperMetaData->MetaData
149 Возвращает nullptr
```

<a id="sym-316071"></a>

## FPyWrapperBaseMetaData::GetMetaData

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperBase.cpp, строка 152 · function

```
FPyWrapperBaseMetaData * FPyWrapperBaseMetaData::GetMetaData(FPyWrapperBase * Instance)
```

AST · строки 152–155

```
154 Возвращает GetMetaData(Py_TYPE(Instance))
```

<a id="sym-316072"></a>

## UPythonResourceOwner::UPythonResourceOwner

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperBase.cpp, строка 159 · function

```
UPythonResourceOwner::UPythonResourceOwner(const FObjectInitializer & ObjectInitializer)
```

AST · строки 159–162

```
160 Инициализирует — : Super(ObjectInitializer)
161 Пустое тело функции.
```

<a id="sym-316073"></a>

## UPythonObjectHandle::Create

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperBase.cpp, строка 166 · function

```
UPythonObjectHandle * UPythonObjectHandle::Create(PyObject * PyObjPtr)
```

AST · строки 166–178

```
168 Объявляет — UPythonObjectHandle* Handle = nullptr;
169 Если (PyObjPtr && PyObjPtr != Py_None)
171   Записывает в Handle значение NewObject<UPythonObjectHandle>()
173   Объявляет — FPyScopedGIL GIL;
174   Записывает в Handle->PyObj значение FPyObjectPtr::NewReference(PyObjPtr)
177 Возвращает Handle
```

<a id="sym-316074"></a>

## UPythonObjectHandle::Resolve

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperBase.cpp, строка 180 · function

```
PyObject * UPythonObjectHandle::Resolve() const
```

AST · строки 180–185

```
182 Объявляет — FPyScopedGIL GIL;
183 Объявляет — PyObject* PyObjPtr = PyObj.GetPtr();
184 Возвращает PyObjPtr ? PyObjPtr : Py_None
```

<a id="sym-316075"></a>

## UPythonObjectHandle::BeginDestroy

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperBase.cpp, строка 187 · function

```
void UPythonObjectHandle::BeginDestroy()
```

AST · строки 187–191

```
189 Вызывает ReleasePythonResources()
190 Вызывает Super::BeginDestroy()
```

<a id="sym-316076"></a>

## UPythonObjectHandle::ReleasePythonResources

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperBase.cpp, строка 193 · function

```
void UPythonObjectHandle::ReleasePythonResources()
```

AST · строки 193–206

```
196 Если (Py_IsInitialized())
198   Объявляет — FPyScopedGIL GIL;
199   Вызывает PyObj.Reset()
201 Иначе
204   Вызывает PyObj.Release()
```

<a id="sym-316077"></a>

## InitializePyWrapperBase

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperBase.h, строка 21 · prototype

```
void InitializePyWrapperBase(PyGenUtil::FNativePythonModule & ModuleInfo)
```

[Разбор связанной реализации](symbols-0317.md#sym-316059)

Комментарий исходника

```
Initialize the PyWrapperBase types and add them to the given Python module
```

<a id="sym-316078"></a>

## FPyWrapperBase::New

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperBase.h, строка 30 · prototype

```
PyObject_HEAD FPyWrapperBase * FPyWrapperBase::New(PyTypeObject * InType)
```

Комментарий исходника

```
New this wrapper instance (called via tp_new for Python, or directly in C++)
```

<a id="sym-316079"></a>

## FPyWrapperBase::Free

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperBase.h, строка 33 · prototype

```
void FPyWrapperBase::Free(FPyWrapperBase * InSelf)
```

[Разбор связанной реализации](symbols-0317.md#sym-316061)

Комментарий исходника

```
Free this wrapper instance (called via tp_dealloc for Python)
```

<a id="sym-316080"></a>

## FPyWrapperBase::Init

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperBase.h, строка 36 · prototype

```
int FPyWrapperBase::Init(FPyWrapperBase * InSelf)
```

[Разбор связанной реализации](symbols-0317.md#sym-316062)

Комментарий исходника

```
Initialize this wrapper instance (called via tp_init for Python, or directly in C++)
```

<a id="sym-316081"></a>

## FPyWrapperBase::Deinit

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperBase.h, строка 39 · prototype

```
void FPyWrapperBase::Deinit(FPyWrapperBase * InSelf)
```

[Разбор связанной реализации](symbols-0317.md#sym-316063)

Комментарий исходника

```
Deinitialize this wrapper instance (called via Init and Free to restore the instance to its New state)
```

<a id="sym-316082"></a>

## FPyWrapperBaseMetaData::SetMetaData

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperBase.h, строка 56 · prototype

```
void FPyWrapperBaseMetaData::SetMetaData(PyTypeObject * PyType,FPyWrapperBaseMetaData * MetaData)
```

[Разбор связанной реализации](symbols-0317.md#sym-316069)

Комментарий исходника

```
Set the meta-data object on the given type
```

<a id="sym-316083"></a>

## FPyWrapperBaseMetaData::GetMetaData

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperBase.h, строка 59 · prototype

```
FPyWrapperBaseMetaData * FPyWrapperBaseMetaData::GetMetaData(PyTypeObject * PyType)
```

[Разбор связанной реализации](symbols-0317.md#sym-316070)

Комментарий исходника

```
Get the meta-data object from the given type
```

<a id="sym-316084"></a>

## FPyWrapperBaseMetaData::GetMetaData

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperBase.h, строка 62 · prototype

```
FPyWrapperBaseMetaData * FPyWrapperBaseMetaData::GetMetaData(FPyWrapperBase * Instance)
```

[Разбор связанной реализации](symbols-0317.md#sym-316071)

Комментарий исходника

```
Get the meta-data object from the type of the given instance
```

<a id="sym-316085"></a>

## FPyWrapperBaseMetaData::FPyWrapperBaseMetaData

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperBase.h, строка 64 · function

```
FPyWrapperBaseMetaData::FPyWrapperBaseMetaData()
```

AST · строки 64–66

```
65 Пустое тело функции.
```

<a id="sym-316086"></a>

## FPyWrapperBaseMetaData::~FPyWrapperBaseMetaData

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperBase.h, строка 68 · prototype

```
FPyWrapperBaseMetaData::~FPyWrapperBaseMetaData()
```

Явное объявление · строки 68–68

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-316087"></a>

## FPyWrapperBaseMetaData::GetTypeId

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperBase.h, строка 71 · prototype

```
FGuid FPyWrapperBaseMetaData::GetTypeId() const
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-316088"></a>

## FPyWrapperBaseMetaData::GetMetaType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperBase.h, строка 74 · function

```
const UField * FPyWrapperBaseMetaData::GetMetaType() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 74–77

```
76 Возвращает nullptr
```

<a id="sym-316089"></a>

## FPyWrapperBaseMetaData::AddTypeReferencedObjects

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperBase.h, строка 80 · function

```
void FPyWrapperBaseMetaData::AddTypeReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 80–82

```
81 Пустое тело функции.
```

<a id="sym-316090"></a>

## FPyWrapperBaseMetaData::AddInstanceReferencedObjects

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperBase.h, строка 85 · function

```
void FPyWrapperBaseMetaData::AddInstanceReferencedObjects(FPyWrapperBase * Instance,FReferenceCollector & Collector)
```

AST · строки 85–87

```
86 Пустое тело функции.
```

<a id="sym-316091"></a>

## IPythonResourceOwner::ReleasePythonResources

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperBase.h, строка 109 · prototype

```
void IPythonResourceOwner::ReleasePythonResources()
```

Явное объявление · строки 109–109

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-316092"></a>

## UPythonObjectHandle::Create

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperBase.h, строка 141 · prototype

```
UPythonObjectHandle * UPythonObjectHandle::Create(PyObject * PyObjPtr)
```

[Разбор связанной реализации](symbols-0317.md#sym-316073)

Комментарий исходника

```
Create a handle that wraps the given Python object.
@note Will return null if passed a null or None Python object.
@param PyObjPtr Python object to wrap, may be null or None.
```

<a id="sym-316093"></a>

## UPythonObjectHandle::Resolve

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperBase.h, строка 147 · prototype

```
PyObject * UPythonObjectHandle::Resolve() const
```

[Разбор связанной реализации](symbols-0317.md#sym-316074)

Комментарий исходника

```
Resolve this handle to its underlying Python object, if any.
@return The wrapped object, or None (but not null; borrowed reference).
```

<a id="sym-316094"></a>

## UPythonObjectHandle::BeginDestroy

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperBase.h, строка 150 · prototype

```
void UPythonObjectHandle::BeginDestroy()
```

[Разбор связанной реализации](symbols-0317.md#sym-316075)

Комментарий исходника

```
~ UObject interface
```

<a id="sym-316095"></a>

## UPythonObjectHandle::ReleasePythonResources

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperBase.h, строка 153 · prototype

```
void UPythonObjectHandle::ReleasePythonResources()
```

[Разбор связанной реализации](symbols-0317.md#sym-316076)

Комментарий исходника

```
~ IPythonResourceOwner interface
```

<a id="sym-316096"></a>

## InitializePyWrapperBasicType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperBasic.h, строка 10 · function

```
PyTypeObject InitializePyWrapperBasicType(const char * InTypeName,const char * InTypeDoc)
```

AST с фрагментами · строки 10–45

```
12 Операция — struct FFuncs { static PyObject* New(PyTypeObject* InType, PyObject* InArgs, PyObject* InKwds) { return (PyObject*)SelfType::New(InType); } static void Dealloc(SelfType* InSelf) { SelfType::Free(InSelf); } static int Init(SelfType* InSelf, PyObject* InArgs, PyObject* InKwds) { return SelfType::Init(InSelf); } }
30 Объявляет — PyTypeObject PyType = { PyVarObject_HEAD_INIT(nullptr, 0) InTypeName, /* tp_name */ sizeof(SelfType), /* tp_basicsize */ };
36 Записывает в PyType.tp_base значение &PyWrapperBaseType
37 Записывает в PyType.tp_new значение (newfunc)&FFuncs::New
38 Записывает в PyType.tp_dealloc значение (destructor)&FFuncs::Dealloc
39 Записывает в PyType.tp_init значение (initproc)&FFuncs::Init
41 Записывает в PyType.tp_flags значение Py_TPFLAGS_DEFAULT
42 Записывает в PyType.tp_doc значение InTypeDoc
44 Возвращает PyType
```

<a id="sym-316097"></a>

## InitializePyWrapperBasicType::FFuncs::New

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperBasic.h, строка 14 · function

```
PyObject * InitializePyWrapperBasicType::FFuncs::New(PyTypeObject * InType,PyObject * InArgs,PyObject * InKwds)
```

AST · строки 14–17

```
16 Возвращает (PyObject*)SelfType::New(InType)
```

<a id="sym-316098"></a>

## InitializePyWrapperBasicType::FFuncs::Dealloc

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperBasic.h, строка 19 · function

```
void InitializePyWrapperBasicType::FFuncs::Dealloc(SelfType * InSelf)
```

Передаёт управление SelfType::Free с аргументами InSelf. Сам вызов записан как отдельная инструкция.

AST · строки 19–22

```
21 Вызывает SelfType::Free(InSelf)
```

<a id="sym-316099"></a>

## InitializePyWrapperBasicType::FFuncs::Init

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperBasic.h, строка 24 · function

```
int InitializePyWrapperBasicType::FFuncs::Init(SelfType * InSelf,PyObject * InArgs,PyObject * InKwds)
```

Возвращает результат SelfType::Init с аргументами InSelf. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает SelfType::Init(InSelf)
```

<a id="sym-316100"></a>

## TPyWrapperBasic::New

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperBasic.h, строка 55 · function

```
SelfType * TPyWrapperBasic::New(PyTypeObject * InType)
```

AST · строки 55–63

```
57 Объявляет — SelfType* Self = (SelfType*)FPyWrapperBase::New(InType);
58 Если (Self)
60   Операция — new(&Self->Value) ValueType()
62 Возвращает Self
```

<a id="sym-316101"></a>

## TPyWrapperBasic::Free

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperBasic.h, строка 66 · function

```
void TPyWrapperBasic::Free(SelfType * InSelf)
```

AST · строки 66–72

```
68 Вызывает Deinit(InSelf)
70 Вызывает InSelf->Value.~ValueType()
71 Вызывает FPyWrapperBase::Free(InSelf)
```

<a id="sym-316102"></a>

## TPyWrapperBasic::Init

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperBasic.h, строка 75 · function

```
int TPyWrapperBasic::Init(SelfType * InSelf)
```

AST · строки 75–87

```
77 Вызывает Deinit(InSelf)
79 Объявляет — const int BaseInit = FPyWrapperBase::Init(InSelf);
80 Если (BaseInit != 0)
82   Возвращает BaseInit
85 Вызывает SelfType::InitValue(InSelf, ValueType())
86 Возвращает 0
```

<a id="sym-316103"></a>

## TPyWrapperBasic::Init

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperBasic.h, строка 90 · function

```
int TPyWrapperBasic::Init(SelfType * InSelf,const ValueType InValue)
```

AST · строки 90–102

```
92 Вызывает Deinit(InSelf)
94 Объявляет — const int BaseInit = FPyWrapperBase::Init(InSelf);
95 Если (BaseInit != 0)
97   Возвращает BaseInit
100 Вызывает SelfType::InitValue(InSelf, InValue)
101 Возвращает 0
```

<a id="sym-316104"></a>

## TPyWrapperBasic::Deinit

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperBasic.h, строка 105 · function

```
void TPyWrapperBasic::Deinit(SelfType * InSelf)
```

Передаёт управление SelfType::DeinitValue с аргументами InSelf. Сам вызов записан как отдельная инструкция.

AST · строки 105–108

```
107 Вызывает SelfType::DeinitValue(InSelf)
```

<a id="sym-316105"></a>

## TPyWrapperBasic::InitValue

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperBasic.h, строка 111 · function

```
void TPyWrapperBasic::InitValue(SelfType * InSelf,const ValueType InValue)
```

Выполняет присваивание InSelf->Value из InValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 111–114

```
113 Записывает в InSelf->Value значение InValue
```

<a id="sym-316106"></a>

## TPyWrapperBasic::DeinitValue

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperBasic.h, строка 117 · function

```
void TPyWrapperBasic::DeinitValue(SelfType * InSelf)
```

AST · строки 117–120

```
119 Записывает в InSelf->Value значение ValueType()
```

<a id="sym-316107"></a>

## DEFINE_FUNCTION

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperDelegate.cpp, строка 21 · function

```
DEFINE_FUNCTION(UPythonCallableForDelegate::CallPythonNative)
```

AST · строки 21–37

```
23 Ветка препроцессора — #if WITH_PYTHON
26   Объявляет — const UFunction* Func = Stack.CurrentNativeFunction;
30   Объявляет — FPyScopedGIL GIL;
31   Если (!PyGenUtil::InvokePythonCallableFromUnrealFunctionThunk(FPyObjectPtr(), P_THIS->PyCallable, Func, Context, Stack, RESULT_PARAM))
33     Вызывает PyUtil::ReThrowPythonError()
```

<a id="sym-316108"></a>

## UPythonCallableForDelegate::BeginDestroy

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperDelegate.cpp, строка 40 · function

```
void UPythonCallableForDelegate::BeginDestroy()
```

AST · строки 40–44

```
42 Вызывает ReleasePythonResources()
43 Вызывает Super::BeginDestroy()
```

<a id="sym-316109"></a>

## UPythonCallableForDelegate::ReleasePythonResources

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperDelegate.cpp, строка 46 · function

```
void UPythonCallableForDelegate::ReleasePythonResources()
```

AST · строки 46–59

```
49 Если (Py_IsInitialized())
51   Объявляет — FPyScopedGIL GIL;
52   Вызывает PyCallable.Reset()
54 Иначе
57   Вызывает PyCallable.Release()
```

<a id="sym-316110"></a>

## UPythonCallableForDelegate::GetCallable

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperDelegate.cpp, строка 61 · function

```
PyObject * UPythonCallableForDelegate::GetCallable() const
```

AST · строки 61–64

```
63 Возвращает (PyObject*)PyCallable.GetPtr()
```

<a id="sym-316111"></a>

## UPythonCallableForDelegate::SetCallable

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperDelegate.cpp, строка 66 · function

```
void UPythonCallableForDelegate::SetCallable(PyObject * InCallable)
```

AST · строки 66–70

```
68 Объявляет — FPyScopedGIL GIL;
69 Записывает в PyCallable значение FPyObjectPtr::NewReference(InCallable)
```

<a id="sym-316112"></a>

## InitializePyWrapperDelegate

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperDelegate.cpp, строка 75 · function

```
void InitializePyWrapperDelegate(PyGenUtil::FNativePythonModule & ModuleInfo)
```

AST · строки 75–90

```
77 Если (PyType_Ready(&PyWrapperDelegateType) == 0)
79   Объявляет — static FPyWrapperDelegateMetaData MetaData;
80   Вызывает FPyWrapperDelegateMetaData::SetMetaData(&PyWrapperDelegateType, &MetaData)
81   Вызывает ModuleInfo.AddType(&PyWrapperDelegateType)
84 Если (PyType_Ready(&PyWrapperMulticastDelegateType) == 0)
86   Объявляет — static FPyWrapperMulticastDelegateMetaData MetaData;
87   Вызывает FPyWrapperMulticastDelegateMetaData::SetMetaData(&PyWrapperMulticastDelegateType, &MetaData)
88   Вызывает ModuleInfo.AddType(&PyWrapperMulticastDelegateType)
```

<a id="sym-316113"></a>

## PyDelegateUtil::AreCallablesEqual

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperDelegate.cpp, строка 103 · function

```
bool PyDelegateUtil::AreCallablesEqual(PyObject * Lhs,PyObject * Rhs)
```

AST · строки 103–116

```
105 Вызывает check(PyCallable_Check(Lhs) && PyCallable_Check(Rhs))
107 Объявляет — bool bAreCallablesEqual = (Lhs->ob_type == Rhs->ob_type);
108 Записывает в bAreCallablesEqual значение bAreCallablesEqual && (Lhs->ob_type->tp_call == Rhs->ob_type->tp_call)
110 Если (bAreCallablesEqual && PyMethod_Check(Lhs))
112   Записывает в bAreCallablesEqual значение (PyMethod_Self(Lhs) == PyMethod_Self(Rhs))
115 Возвращает bAreCallablesEqual
```

<a id="sym-316114"></a>

## PyDelegateUtil::PythonArgsToDelegate_ObjectAndName

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperDelegate.cpp, строка 118 · function

```
bool PyDelegateUtil::PythonArgsToDelegate_ObjectAndName(PyObject * InArgs,const PyGenUtil::FGeneratedWrappedFunction & InDelegateSignature,FScriptDelegate & OutDelegate,const TCHAR * InFuncCtxt,const TCHAR * InErrorCtxt)
```

AST · строки 118–159

```
120 Объявляет — PyObject* PyObj = nullptr;
121 Объявляет — PyObject* PyFuncNameObj = nullptr;
122 Если (!PyArg_ParseTuple(InArgs, TCHAR_TO_UTF8(*FString::Printf(TEXT("OO:%s"), InFuncCtxt)), &PyObj, &PyFuncNameObj))
124   Возвращает false
127 Объявляет — UObject* Obj = nullptr;
128 Если (!PyConversion::Nativize(PyObj, Obj))
130   Вызывает PyUtil::SetPythonError(PyExc_TypeError, InErrorCtxt, *FString::Printf(TEXT("Failed to convert argument 0 (%s) to 'Object'"), *PyUtil::GetFriendlyTypename(PyObj)))
131   Возвращает false
134 Объявляет — FName FuncName;
135 Если (!PyConversion::Nativize(PyFuncNameObj, FuncName))
137   Вызывает PyUtil::SetPythonError(PyExc_TypeError, InErrorCtxt, *FString::Printf(TEXT("Failed to convert argument 1 (%s) to 'Name'"), *PyUtil::GetFriendlyTypename(PyFuncNameObj)))
138   Возвращает false
141 Если (Obj)
143   Вызывает check(PyObj)
146   Записывает в FuncName значение FPyWrapperObjectMetaData::ResolveFunctionName(Py_TYPE(PyObj), FuncName)
147   Объявляет — const UFunction* Func = Obj->FindFunction(FuncName);
150   Если (Func && !InDelegateSignature.Func->IsSignatureCompatibleWith(Func))
152     Вызывает PyUtil::SetPythonError(PyExc_TypeError, InErrorCtxt, *FString::Printf(TEXT("Function '%s' on '%s' does not match the signature required by the delegate '%s'"), *Func->GetName(), *Obj->GetName(), *InDelegateSignature.Func->GetName()))
153     Возвращает false
157 Вызывает OutDelegate.BindUFunction(Obj, FuncName)
158 Возвращает true
```

<a id="sym-316115"></a>

## PyDelegateUtil::PythonArgsToPythonCallable

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperDelegate.cpp, строка 161 · function

```
bool PyDelegateUtil::PythonArgsToPythonCallable(PyObject * InArgs,PyObject * & OutPyCallable,const TCHAR * InFuncCtxt,const TCHAR * InErrorCtxt)
```

AST · строки 161–177

```
163 Объявляет — PyObject* PyObj = nullptr;
164 Если (!PyArg_ParseTuple(InArgs, TCHAR_TO_UTF8(*FString::Printf(TEXT("O:%s"), InFuncCtxt)), &PyObj))
166   Возвращает false
169 Если (!PyCallable_Check(PyObj))
171   Вызывает PyUtil::SetPythonError(PyExc_TypeError, InErrorCtxt, *FString::Printf(TEXT("Given argument is of type '%s' which isn't callable"), *PyUtil::GetFriendlyTypename(PyObj)))
172   Возвращает false
175 Записывает в OutPyCallable значение PyObj
176 Возвращает true
```

<a id="sym-316116"></a>

## PyDelegateUtil::PythonCallableToDelegate

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperDelegate.cpp, строка 179 · function

```
bool PyDelegateUtil::PythonCallableToDelegate(PyObject * InPyCallable,const PyGenUtil::FGeneratedWrappedFunction & InDelegateSignature,const UClass * InPythonCallableForDelegateClass,FScriptDelegate & OutDelegate,const TCHAR * InErrorCtxt)
```

AST · строки 179–214

```
181 Если (!InPythonCallableForDelegateClass)
183   Вызывает PyUtil::SetPythonError(PyExc_Exception, InErrorCtxt, TEXT("Delegate wrapper proxy class is null! Cannot create binding"))
184   Возвращает false
189 Объявляет — TArray<FString> CallableArgNames;
190 Если (PyUtil::InspectFunctionArgs(InPyCallable, CallableArgNames))
193   Объявляет — const bool bHasSelf = PyMethod_Check(InPyCallable) && PyMethod_GET_SELF(InPyCallable);
194   Если (bHasSelf && CallableArgNames.Num() > 0)
196     Вызывает CallableArgNames.RemoveAt(0, EAllowShrinking::No)
199   Если (InDelegateSignature.InputParams.Num() != CallableArgNames.Num())
201     Вызывает PyUtil::SetPythonError(PyExc_Exception, InErrorCtxt, *FString::Printf(TEXT("Callable has the incorrect number of arguments (expected %d, got %d)"), InDelegateSignature.InputParams.Num(), CallableArgNames.Num()))
202     Возвращает false
210 Объявляет — UPythonCallableForDelegate* PythonCallableForDelegate = NewObject<UPythonCallableForDelegate>(GetTransientPackage(), (UClass*)InPythonCallableForDelegateClass);
211 Вызывает PythonCallableForDelegate->SetCallable(InPyCallable)
212 Вызывает OutDelegate.BindUFunction(PythonCallableForDelegate, UPythonCallableForDelegate::GeneratedFuncName)
213 Возвращает true
```

<a id="sym-316117"></a>

## PyDelegateUtil::PythonArgsToDelegate_Callable

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperDelegate.cpp, строка 216 · function

```
bool PyDelegateUtil::PythonArgsToDelegate_Callable(PyObject * InArgs,const PyGenUtil::FGeneratedWrappedFunction & InDelegateSignature,const UClass * InPythonCallableForDelegateClass,FScriptDelegate & OutDelegate,const TCHAR * InFuncCtxt,const TCHAR * InErrorCtxt)
```

AST · строки 216–224

```
218 Объявляет — PyObject* PyCallable = nullptr;
219 Если (!PythonArgsToPythonCallable(InArgs, PyCallable, InFuncCtxt, InErrorCtxt))
221   Возвращает false
223 Возвращает PythonCallableToDelegate(PyCallable, InDelegateSignature, InPythonCallableForDelegateClass, OutDelegate, InErrorCtxt)
```

<a id="sym-316118"></a>

## TPyDelegateInvocation::CanCall

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperDelegate.cpp, строка 237 · function

```
bool TPyDelegateInvocation::CanCall(const FScriptDelegate & Delegate)
```

Возвращает результат Delegate.IsBound без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 237–240

```
239 Возвращает Delegate.IsBound()
```

<a id="sym-316119"></a>

## TPyDelegateInvocation::Call

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperDelegate.cpp, строка 242 · function

```
void TPyDelegateInvocation::Call(const FScriptDelegate & Delegate,void * Params)
```

AST · строки 242–245

```
244 Вызывает Delegate.ProcessDelegate<UObject>(Params)
```

<a id="sym-316120"></a>

## TPyDelegateInvocation::CanCall

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperDelegate.cpp, строка 251 · function

```
bool TPyDelegateInvocation::CanCall(const FMulticastScriptDelegate & Delegate)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 251–254

```
253 Возвращает true
```

<a id="sym-316121"></a>

## TPyDelegateInvocation::Call

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperDelegate.cpp, строка 256 · function

```
void TPyDelegateInvocation::Call(const FMulticastScriptDelegate & Delegate,void * Params)
```

AST · строки 256–259

```
258 Вызывает Delegate.ProcessDelegate<UObject>(Params)
```

<a id="sym-316122"></a>

## TPyWrapperDelegateImpl::New

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperDelegate.cpp, строка 266 · function

```
WrapperType * TPyWrapperDelegateImpl::New(PyTypeObject * InType)
```

AST · строки 266–276

```
268 Объявляет — WrapperType* Self = (WrapperType*)FPyWrapperBase::New(InType);
269 Если (Self)
271   Операция — new(&Self->OwnerContext) FPyWrapperOwnerContext()
272   Записывает в Self->DelegateInstance значение nullptr
273   Операция — new(&Self->InternalDelegateInstance) DelegateType()
275 Возвращает Self
```

<a id="sym-316123"></a>

## TPyWrapperDelegateImpl::Free

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperDelegate.cpp, строка 278 · function

```
void TPyWrapperDelegateImpl::Free(WrapperType * InSelf)
```

AST · строки 278–285

```
280 Вызывает Deinit(InSelf)
282 Вызывает InSelf->OwnerContext.~FPyWrapperOwnerContext()
283 Вызывает InSelf->InternalDelegateInstance.~DelegateType()
284 Вызывает FPyWrapperBase::Free(InSelf)
```

<a id="sym-316124"></a>

## TPyWrapperDelegateImpl::Init

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperDelegate.cpp, строка 287 · function

```
int TPyWrapperDelegateImpl::Init(WrapperType * InSelf)
```

AST · строки 287–301

```
289 Вызывает Deinit(InSelf)
291 Объявляет — const int BaseInit = FPyWrapperBase::Init(InSelf);
292 Если (BaseInit != 0)
294   Возвращает BaseInit
297 Записывает в InSelf->DelegateInstance значение &InSelf->InternalDelegateInstance
299 Вызывает FactoryType::Get().MapInstance(InSelf->DelegateInstance, InSelf)
300 Возвращает 0
```

<a id="sym-316125"></a>

## TPyWrapperDelegateImpl::Init

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperDelegate.cpp, строка 303 · function

```
int TPyWrapperDelegateImpl::Init(WrapperType * InSelf,const FPyWrapperOwnerContext & InOwnerContext,DelegateType * InValue,const EPyConversionMethod InConversionMethod)
```

AST · строки 303–341

```
305 Вызывает InOwnerContext.AssertValidConversionMethod(InConversionMethod)
307 Вызывает Deinit(InSelf)
309 Объявляет — const int BaseInit = FPyWrapperBase::Init(InSelf);
310 Если (BaseInit != 0)
312   Возвращает BaseInit
315 Вызывает check(InValue)
317 Объявляет — DelegateType* DelegateInstanceToUse = &InSelf->InternalDelegateInstance;
318 Выбор ветви — switch (InConversionMethod)
320   Ветка EPyConversionMethod::Copy
321   Ветка EPyConversionMethod::Steal
322     Записывает в InSelf->InternalDelegateInstance значение *InValue
323     Выходит из ближайшего цикла или switch — break;
325   Ветка EPyConversionMethod::Reference
326     Записывает в DelegateInstanceToUse значение InValue
327     Выходит из ближайшего цикла или switch — break;
329   Ветка default
330     Вызывает checkf(false, TEXT("Unknown EPyConversionMethod"))
331     Выходит из ближайшего цикла или switch — break;
334 Вызывает check(DelegateInstanceToUse)
336 Записывает в InSelf->OwnerContext значение InOwnerContext
337 Записывает в InSelf->DelegateInstance значение DelegateInstanceToUse
339 Вызывает FactoryType::Get().MapInstance(InSelf->DelegateInstance, InSelf)
340 Возвращает 0
```

<a id="sym-316126"></a>

## TPyWrapperDelegateImpl::Deinit

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperDelegate.cpp, строка 343 · function

```
void TPyWrapperDelegateImpl::Deinit(WrapperType * InSelf)
```

AST · строки 343–357

```
345 Если (InSelf->DelegateInstance)
347   Вызывает FactoryType::Get().UnmapInstance(InSelf->DelegateInstance, Py_TYPE(InSelf))
350 Если (InSelf->OwnerContext.HasOwner())
352   Вызывает InSelf->OwnerContext.Reset()
355 Записывает в InSelf->DelegateInstance значение nullptr
356 Вызывает InSelf->InternalDelegateInstance.Clear()
```

<a id="sym-316127"></a>

## TPyWrapperDelegateImpl::ValidateInternalState

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperDelegate.cpp, строка 359 · function

```
bool TPyWrapperDelegateImpl::ValidateInternalState(WrapperType * InSelf)
```

AST · строки 359–368

```
361 Если (!InSelf->DelegateInstance)
363   Вызывает PyUtil::SetPythonError(PyExc_Exception, Py_TYPE(InSelf), TEXT("Internal Error - DelegateInstance is null!"))
364   Возвращает false
367 Возвращает true
```

<a id="sym-316128"></a>

## TPyWrapperDelegateImpl::CallDelegate

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperDelegate.cpp, строка 370 · function

```
PyObject * TPyWrapperDelegateImpl::CallDelegate(WrapperType * InSelf,PyObject * InArgs)
```

AST · строки 370–419

```
372 Операция — typedef TPyDelegateInvocation<DelegateType> FDelegateInvocation;
374 Если (!ValidateInternalState(InSelf))
376   Возвращает nullptr
379 Если (!FDelegateInvocation::CanCall(*InSelf->DelegateInstance))
381   Вызывает PyUtil::SetPythonError(PyExc_Exception, InSelf, TEXT("Cannot call an unbound delegate"))
382   Возвращает nullptr
385 Объявляет — const PyGenUtil::FGeneratedWrappedFunction& DelegateSignature = MetaDataType::GetDelegateSignature(InSelf);
387 Если (DelegateSignature.Func->ChildProperties == nullptr)
390   Вызывает FDelegateInvocation::Call(*InSelf->DelegateInstance, nullptr)
391   Операция — Py_RETURN_NONE
395 Объявляет — TArray<PyObject*> Params;
396 Если (!PyGenUtil::ParseMethodParameters(InArgs, nullptr, DelegateSignature.InputParams, "delegate", Params))
398   Возвращает nullptr
401 Вызывает PY_UFUNCTION_STACK(DelegateParams, DelegateSignature.Func)
402 Вызывает PyGenUtil::ApplyParamDefaults(DelegateParams.GetMemory(), DelegateSignature.InputParams)
403 Цикл — for (int32 ParamIndex = 0; ParamIndex < Params.Num(); ++ParamIndex)
405   Объявляет — const PyGenUtil::FGeneratedWrappedMethodParameter& ParamDef = DelegateSignature.InputParams[ParamIndex];
407   Объявляет — PyObject* PyValue = Params[ParamIndex];
408   Если (PyValue)
410     Если (!PyConversion::NativizeProperty_InContainer(PyValue, ParamDef.ParamProp, DelegateParams.GetMemory(), 0))
412       Вызывает PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Failed to convert parameter '%s' when calling delegate"), UTF8_TO_TCHAR(ParamDef.ParamName.GetData())))
413       Возвращает nullptr
417 Вызывает FDelegateInvocation::Call(*InSelf->DelegateInstance, DelegateParams.GetMemory())
418 Возвращает PyGenUtil::PackReturnValues(DelegateParams.GetMemory(), DelegateSignature.OutputParams, *PyUtil::GetErrorContext(InSelf), TEXT("delegate"))
```

<a id="sym-316129"></a>

## FPyWrapperDelegate::New

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperDelegate.cpp, строка 426 · function

```
FPyWrapperDelegate * FPyWrapperDelegate::New(PyTypeObject * InType)
```

Возвращает результат FPyWrapperDelegateImpl::New с аргументами InType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 426–429

```
428 Возвращает FPyWrapperDelegateImpl::New(InType)
```

<a id="sym-316130"></a>

## FPyWrapperDelegate::Free

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperDelegate.cpp, строка 431 · function

```
void FPyWrapperDelegate::Free(FPyWrapperDelegate * InSelf)
```

Передаёт управление FPyWrapperDelegateImpl::Free с аргументами InSelf. Сам вызов записан как отдельная инструкция.

AST · строки 431–434

```
433 Вызывает FPyWrapperDelegateImpl::Free(InSelf)
```

<a id="sym-316131"></a>

## FPyWrapperDelegate::Init

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperDelegate.cpp, строка 436 · function

```
int FPyWrapperDelegate::Init(FPyWrapperDelegate * InSelf)
```

Возвращает результат FPyWrapperDelegateImpl::Init с аргументами InSelf. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 436–439

```
438 Возвращает FPyWrapperDelegateImpl::Init(InSelf)
```

<a id="sym-316132"></a>

## FPyWrapperDelegate::Init

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperDelegate.cpp, строка 441 · function

```
int FPyWrapperDelegate::Init(FPyWrapperDelegate * InSelf,const FPyWrapperOwnerContext & InOwnerContext,FScriptDelegate * InValue,const EPyConversionMethod InConversionMethod)
```

Возвращает результат FPyWrapperDelegateImpl::Init с аргументами InSelf, InOwnerContext, InValue, InConversionMethod. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 441–444

```
443 Возвращает FPyWrapperDelegateImpl::Init(InSelf, InOwnerContext, InValue, InConversionMethod)
```

<a id="sym-316133"></a>

## FPyWrapperDelegate::Deinit

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperDelegate.cpp, строка 446 · function

```
void FPyWrapperDelegate::Deinit(FPyWrapperDelegate * InSelf)
```

Передаёт управление FPyWrapperDelegateImpl::Deinit с аргументами InSelf. Сам вызов записан как отдельная инструкция.

AST · строки 446–449

```
448 Вызывает FPyWrapperDelegateImpl::Deinit(InSelf)
```

<a id="sym-316134"></a>

## FPyWrapperDelegate::ValidateInternalState

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperDelegate.cpp, строка 451 · function

```
bool FPyWrapperDelegate::ValidateInternalState(FPyWrapperDelegate * InSelf)
```

Возвращает результат FPyWrapperDelegateImpl::ValidateInternalState с аргументами InSelf. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 451–454

```
453 Возвращает FPyWrapperDelegateImpl::ValidateInternalState(InSelf)
```

<a id="sym-316135"></a>

## FPyWrapperDelegate::CastPyObject

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperDelegate.cpp, строка 456 · function

```
FPyWrapperDelegate * FPyWrapperDelegate::CastPyObject(PyObject * InPyObject,FPyConversionResult * OutCastResult)
```

AST · строки 456–469

```
458 Вызывает SetOptionalPyConversionResult(FPyConversionResult::Failure(), OutCastResult)
460 Если (PyObject_IsInstance(InPyObject, (PyObject*)&PyWrapperDelegateType) == 1)
462   Вызывает SetOptionalPyConversionResult(FPyConversionResult::Success(), OutCastResult)
464   Вызывает Py_INCREF(InPyObject)
465   Возвращает (FPyWrapperDelegate*)InPyObject
468 Возвращает nullptr
```

<a id="sym-316136"></a>

## FPyWrapperDelegate::CastPyObject

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperDelegate.cpp, строка 471 · function

```
FPyWrapperDelegate * FPyWrapperDelegate::CastPyObject(PyObject * InPyObject,PyTypeObject * InType,FPyConversionResult * OutCastResult)
```

AST · строки 471–487

```
473 Вызывает SetOptionalPyConversionResult(FPyConversionResult::Failure(), OutCastResult)
475 Если (PyObject_IsInstance(InPyObject, (PyObject*)InType) == 1 && (InType == &PyWrapperDelegateType || PyObject_IsInstance(InPyObject, (PyObject*)&PyWrapperDelegateType) == 1))
477   Вызывает SetOptionalPyConversionResult(Py_TYPE(InPyObject) == InType ? FPyConversionResult::Success() : FPyConversionResult::SuccessWithCoercion(), OutCastResult)
479   Вызывает Py_INCREF(InPyObject)
480   Возвращает (FPyWrapperDelegate*)InPyObject
486 Возвращает nullptr
```

<a id="sym-316137"></a>

## FPyWrapperDelegate::CallDelegate

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperDelegate.cpp, строка 489 · function

```
PyObject * FPyWrapperDelegate::CallDelegate(FPyWrapperDelegate * InSelf,PyObject * InArgs)
```

Возвращает результат FPyWrapperDelegateImpl::CallDelegate с аргументами InSelf, InArgs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 489–492

```
491 Возвращает FPyWrapperDelegateImpl::CallDelegate(InSelf, InArgs)
```

<a id="sym-316138"></a>

## FPyWrapperMulticastDelegate::New

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperDelegate.cpp, строка 495 · function

```
FPyWrapperMulticastDelegate * FPyWrapperMulticastDelegate::New(PyTypeObject * InType)
```

Возвращает результат FPyWrapperMulticastDelegateImpl::New с аргументами InType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 495–498

```
497 Возвращает FPyWrapperMulticastDelegateImpl::New(InType)
```

<a id="sym-316139"></a>

## FPyWrapperMulticastDelegate::Free

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperDelegate.cpp, строка 500 · function

```
void FPyWrapperMulticastDelegate::Free(FPyWrapperMulticastDelegate * InSelf)
```

Передаёт управление FPyWrapperMulticastDelegateImpl::Free с аргументами InSelf. Сам вызов записан как отдельная инструкция.

AST · строки 500–503

```
502 Вызывает FPyWrapperMulticastDelegateImpl::Free(InSelf)
```

<a id="sym-316140"></a>

## FPyWrapperMulticastDelegate::Init

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperDelegate.cpp, строка 505 · function

```
int FPyWrapperMulticastDelegate::Init(FPyWrapperMulticastDelegate * InSelf)
```

Возвращает результат FPyWrapperMulticastDelegateImpl::Init с аргументами InSelf. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 505–508

```
507 Возвращает FPyWrapperMulticastDelegateImpl::Init(InSelf)
```

<a id="sym-316141"></a>

## FPyWrapperMulticastDelegate::Init

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperDelegate.cpp, строка 510 · function

```
int FPyWrapperMulticastDelegate::Init(FPyWrapperMulticastDelegate * InSelf,const FPyWrapperOwnerContext & InOwnerContext,FMulticastScriptDelegate * InValue,const EPyConversionMethod InConversionMethod)
```

Возвращает результат FPyWrapperMulticastDelegateImpl::Init с аргументами InSelf, InOwnerContext, InValue, InConversionMethod. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 510–513

```
512 Возвращает FPyWrapperMulticastDelegateImpl::Init(InSelf, InOwnerContext, InValue, InConversionMethod)
```

<a id="sym-316142"></a>

## FPyWrapperMulticastDelegate::Deinit

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperDelegate.cpp, строка 515 · function

```
void FPyWrapperMulticastDelegate::Deinit(FPyWrapperMulticastDelegate * InSelf)
```

Передаёт управление FPyWrapperMulticastDelegateImpl::Deinit с аргументами InSelf. Сам вызов записан как отдельная инструкция.

AST · строки 515–518

```
517 Вызывает FPyWrapperMulticastDelegateImpl::Deinit(InSelf)
```

<a id="sym-316143"></a>

## FPyWrapperMulticastDelegate::ValidateInternalState

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperDelegate.cpp, строка 520 · function

```
bool FPyWrapperMulticastDelegate::ValidateInternalState(FPyWrapperMulticastDelegate * InSelf)
```

Возвращает результат FPyWrapperMulticastDelegateImpl::ValidateInternalState с аргументами InSelf. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 520–523

```
522 Возвращает FPyWrapperMulticastDelegateImpl::ValidateInternalState(InSelf)
```

<a id="sym-316144"></a>

## FPyWrapperMulticastDelegate::CastPyObject

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperDelegate.cpp, строка 525 · function

```
FPyWrapperMulticastDelegate * FPyWrapperMulticastDelegate::CastPyObject(PyObject * InPyObject,FPyConversionResult * OutCastResult)
```

AST · строки 525–538

```
527 Вызывает SetOptionalPyConversionResult(FPyConversionResult::Failure(), OutCastResult)
529 Если (PyObject_IsInstance(InPyObject, (PyObject*)&PyWrapperMulticastDelegateType) == 1)
531   Вызывает SetOptionalPyConversionResult(FPyConversionResult::Success(), OutCastResult)
533   Вызывает Py_INCREF(InPyObject)
534   Возвращает (FPyWrapperMulticastDelegate*)InPyObject
537 Возвращает nullptr
```

<a id="sym-316145"></a>

## FPyWrapperMulticastDelegate::CastPyObject

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperDelegate.cpp, строка 540 · function

```
FPyWrapperMulticastDelegate * FPyWrapperMulticastDelegate::CastPyObject(PyObject * InPyObject,PyTypeObject * InType,FPyConversionResult * OutCastResult)
```

AST · строки 540–553

```
542 Вызывает SetOptionalPyConversionResult(FPyConversionResult::Failure(), OutCastResult)
544 Если (PyObject_IsInstance(InPyObject, (PyObject*)InType) == 1 && (InType == &PyWrapperMulticastDelegateType || PyObject_IsInstance(InPyObject, (PyObject*)&PyWrapperMulticastDelegateType) == 1))
546   Вызывает SetOptionalPyConversionResult(Py_TYPE(InPyObject) == InType ? FPyConversionResult::Success() : FPyConversionResult::SuccessWithCoercion(), OutCastResult)
548   Вызывает Py_INCREF(InPyObject)
549   Возвращает (FPyWrapperMulticastDelegate*)InPyObject
552 Возвращает nullptr
```

<a id="sym-316146"></a>

## FPyWrapperMulticastDelegate::CallDelegate

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperDelegate.cpp, строка 555 · function

```
PyObject * FPyWrapperMulticastDelegate::CallDelegate(FPyWrapperMulticastDelegate * InSelf,PyObject * InArgs)
```

Возвращает результат FPyWrapperMulticastDelegateImpl::CallDelegate с аргументами InSelf, InArgs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 555–558

```
557 Возвращает FPyWrapperMulticastDelegateImpl::CallDelegate(InSelf, InArgs)
```

<a id="sym-316147"></a>

## InitializePyWrapperDelegateType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperDelegate.cpp, строка 561 · function

```
PyTypeObject InitializePyWrapperDelegateType()
```

AST с фрагментами · строки 561–818

```
563 Операция — struct FFuncs { static PyObject* New(PyTypeObject* InType, PyObject* InArgs, PyObject* InKwds) { return (PyObject*)FPyWrapperDelegate::New(InType); } static void Dealloc(FPyWrapperDelegate* InSelf) { FPyWrapperDelegate::Free(InSelf); } static int Init(FPyWrapperDelegate* InSelf, PyObject* InArgs, PyObject* InKwds) { const int BaseInit = FPyWrapperDelegate::Init(InSelf); if (BaseInit != 0) { return BaseInit; } const PyGenUtil::FGeneratedWrappedFunction& DelegateSignature = FPyWrapperDelegateMetaData::GetDelegateSignature(InSelf); const UClass* PythonCallableForDelegateClass = FPyWrapperDelegateMetaData::GetPythonCallableForDelegateClass(InSelf); const int32 ArgsCount = PyTuple_Size(InArgs); if (ArgsCount == 1) { // One argument is assumed to be a callable if (!PyDelegateUtil::PythonArgsToDelegate_Callable(InArgs, DelegateSignature, PythonCallableForDelegateClass, *InSelf->DelegateInstance, TEXT("call"), *PyUtil::GetErrorContext(InSelf))) { return -1; } } else if (ArgsCount > 0) { // Anything else is assumed to be an object and name pair if (!PyDelegateUtil::PythonArgsToDelegate_ObjectAndName(InArgs, DelegateSignature, *InSelf->DelegateInstance, TEXT("call"), *PyUtil::GetErrorContext(InSelf))) { return -1; } } return 0; } static PyObject* Str(FPyWrapperDelegate* InSelf) { if (!FPyWrapperDelegate::ValidateInternalState(InSelf)) { return nullptr; } return PyUnicode_FromFormat("<Delegate '%s' (%p) %s>", TCHAR_TO_UTF8(*PyUtil::GetFriendlyTypename(InSelf)), InSelf->DelegateInstance, TCHAR_TO_UTF8(*InSelf->DelegateInstance->ToString<UObject>())); } static PyObject* Call(FPyWrapperDelegate* InSelf, PyObject* InArgs, PyObject* InKwds) { if (InKwds && PyDict_Size(InKwds) != 0) { PyUtil::SetPythonError(PyExc_Exception, InSelf, TEXT("Cannot call a delegate with keyword arguments")); return nullptr; } return FPyWrapperDelegate::CallDelegate(InSelf, InArgs); } }
629 Операция — struct FNumberFuncs { static int Bool(FPyWrapperDelegate* InSelf) { if (!FPyWrapperDelegate::ValidateInternalState(InSelf)) { return -1; } return InSelf->DelegateInstance->IsBound() ? 1 : 0; } }
642 Операция — struct FMethods { static PyObject* Cast(PyTypeObject* InType, PyObject* InArgs) { PyObject* PyObj = nullptr; if (PyArg_ParseTuple(InArgs, "O:cast", &PyObj)) { PyObject* PyCastResult = (PyObject*)FPyWrapperDelegate::CastPyObject(PyObj, InType); if (!PyCastResult) { PyUtil::SetPythonError(PyExc_TypeError, InType, *FString::Printf(TEXT("Cannot cast type '%s' to '%s'"), *PyUtil::GetFriendlyTypename(PyObj), *PyUtil::GetFriendlyTypename(InType))); } return PyCastResult; } return nullptr; } static PyObject* Copy(FPyWrapperDelegate* InSelf) { if (!FPyWrapperDelegate::ValidateInternalState(InSelf)) { return nullptr; } const PyGenUtil::FGeneratedWrappedFunction& DelegateSignature = FPyWrapperDelegateMetaData::GetDelegateSignature(InSelf); return (PyObject*)FPyWrapperDelegateFactory::Get().CreateInstance(DelegateSignature.Func, InSelf->DelegateInstance, FPyWrapperOwnerContext(), EPyConversionMethod::Copy); } static PyObject* IsBound(FPyWrapperDelegate* InSelf) { if (!FPyWrapperDelegate::ValidateInternalState(InSelf)) { return nullptr; } if (InSelf->DelegateInstance->IsBound()) { Py_RETURN_TRUE; } Py_RETURN_FALSE; } static PyObject* BindDelegate(FPyWrapperDelegate* InSelf, PyObject* InArgs) { if (!FPyWrapperDelegate::ValidateInternalState(InSelf)) { return nullptr; } PyObject* PyObj = nullptr; if (!PyArg_ParseTuple(InArgs, "O:bind_delegate", &PyObj)) { return nullptr; } FPyWrapperDelegate* PyOtherDelegate = FPyWrapperDelegate::CastPyObject(PyObj, Py_TYPE(InSelf)); if (!PyOtherDelegate) { PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Failed to convert argument 0 (%s) to '%s'"), *PyUtil::GetFriendlyTypename(PyObj), *PyUtil::GetFriendlyTypename(InSelf))); return nullptr; } *InSelf->DelegateInstance = *PyOtherDelegate->DelegateInstance; Py_RETURN_NONE; } static PyObject* BindFunction(FPyWrapperDelegate* InSelf, PyObject* InArgs) { if (!FPyWrapperDelegate::ValidateInternalState(InSelf)) { return nullptr; } const PyGenUtil::FGeneratedWrappedFunction& DelegateSignature = FPyWrapperDelegateMetaData::GetDelegateSignature(InSelf); if (!PyDelegateUtil::PythonArgsToDelegate_ObjectAndName(InArgs, DelegateSignature, *InSelf->DelegateInstance, TEXT("bind_function"), *PyUtil::GetErrorContext(InSelf))) { return nullptr; } Py_RETURN_NONE; } static PyObject* BindCallable(FPyWrapperDelegate* InSelf, PyObject* InArgs) { if (!FPyWrapperDelegate::ValidateInternalState(InSelf)) { return nullptr; } const PyGenUtil::FGeneratedWrappedFunction& DelegateSignature = FPyWrapperDelegateMetaData::GetDelegateSignature(InSelf); const UClass* PythonCallableForDelegateClass = FPyWrapperDelegateMetaData::GetPythonCallableForDelegateClass(InSelf); if (!PyDelegateUtil::PythonArgsToDelegate_Callable(InArgs, DelegateSignature, PythonCallableForDelegateClass, *InSelf->DelegateInstance, TEXT("bind_callable"), *PyUtil::GetErrorContext(InSelf))) { return nullptr; } Py_RETURN_NONE; } static PyObject* Unbind(FPyWrapperDelegate* InSelf) { if (!FPyWrapperDelegate::ValidateInternalState(InSelf)) { return nullptr; } InSelf->DelegateInstance->Unbind(); Py_RETURN_NONE; } static PyObject* Execute(FPyWrapperDelegate* InSelf, PyObject* InArgs) { return FPyWrapperDelegate::CallDelegate(InSelf, InArgs); } static PyObject* ExecuteIfBound(FPyWrapperDelegate* InSelf, PyObject* InArgs) { if (!FPyWrapperDelegate::ValidateInternalState(InSelf)) { return nullptr; } if (InSelf->DelegateInstance->IsBound()) { return FPyWrapperDelegate::CallDelegate(InSelf, InArgs); } Py_RETURN_NONE; } }
780 Объявляет — static PyMethodDef PyMethods[] = { { "cast", PyCFunctionCast(&FMethods::Cast), METH_VARARGS | METH_CLASS, "cast(cls: Type[_T], object: object) -> _T -- cast the given object to this Unreal delegate type" }, { "__copy__", PyCFunctionCast(&FMethods::Copy), METH_NOARGS, "__copy__(self) -> Any -- copy this Unreal delegate" }, { "copy", PyCFunctionCast(&FMethods::Copy), METH_NOARGS, "copy(self) -> Any -- copy this Unreal delegate" }, { "is_bound", PyCFunctionCast(&FMethods::IsBound), METH_NOARGS, "is_bound(self) -> bool -- is this Unreal delegate bound to something?" }, { "bind_delegate", PyCFunctionCast(&FMethods::BindDelegate), METH_VARARGS, "bind_delegate(self, delegate: DelegateBase) -> None -- bind this Unreal delegate to the same object and function as another delegate" }, { "bind_function", PyCFunctionCast(&FMethods::BindFunction), METH_VARARGS, "bind_function(self, obj: Object, name: Union[Name, str]) -> None -- bind this Unreal delegate to a named Unreal function on the given object instance" }, { "bind_callable", PyCFunctionCast(&FMethods::BindCallable), METH_VARARGS, "bind_callable(self, callable: Callable[..., Any]) -> None -- bind this Unreal delegate to a Python callable" }, { "unbind", PyCFunctionCast(&FMethods::Unbind), METH_NOARGS, "unbind(self) -> None -- unbind this Unreal delegate" }, { "execute", PyCFunctionCast(&FMethods::Execute), METH_VARARGS, "execute(self, *args: Any) -> Any -- call this Unreal delegate, but error if it's unbound" }, { "execute_if_bound", PyCFunctionCast(&FMethods::ExecuteIfBound), METH_VARARGS, "x.execute_if_bound(self, *args: Any) -> Any -- call this Unreal delegate, but only if it's bound to something" }, { nullptr, nullptr, 0, nullptr } };
794 Объявляет — PyTypeObject PyType = { PyVarObject_HEAD_INIT(nullptr, 0) "DelegateBase", /* tp_name */ sizeof(FPyWrapperDelegate), /* tp_basicsize */ };
800 Записывает в PyType.tp_base значение &PyWrapperBaseType
801 Записывает в PyType.tp_new значение (newfunc)&FFuncs::New
802 Записывает в PyType.tp_dealloc значение (destructor)&FFuncs::Dealloc
803 Записывает в PyType.tp_init значение (initproc)&FFuncs::Init
804 Записывает в PyType.tp_str значение (reprfunc)&FFuncs::Str
805 Записывает в PyType.tp_repr значение (reprfunc)&FFuncs::Str
806 Записывает в PyType.tp_call значение (ternaryfunc)&FFuncs::Call
808 Записывает в PyType.tp_methods значение PyMethods
810 Записывает в PyType.tp_flags значение Py_TPFLAGS_DEFAULT
811 Записывает в PyType.tp_doc значение "Type for all Unreal exposed delegate instances"
813 Объявляет — static PyNumberMethods PyNumber;
814 Записывает в PyNumber.nb_bool значение (inquiry)&FNumberFuncs::Bool
815 Записывает в PyType.tp_as_number значение &PyNumber
817 Возвращает PyType
```

<a id="sym-316148"></a>

## InitializePyWrapperDelegateType::FFuncs::New

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperDelegate.cpp, строка 565 · function

```
PyObject * InitializePyWrapperDelegateType::FFuncs::New(PyTypeObject * InType,PyObject * InArgs,PyObject * InKwds)
```

AST · строки 565–568

```
567 Возвращает (PyObject*)FPyWrapperDelegate::New(InType)
```

<a id="sym-316149"></a>

## InitializePyWrapperDelegateType::FFuncs::Dealloc

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperDelegate.cpp, строка 570 · function

```
void InitializePyWrapperDelegateType::FFuncs::Dealloc(FPyWrapperDelegate * InSelf)
```

Передаёт управление FPyWrapperDelegate::Free с аргументами InSelf. Сам вызов записан как отдельная инструкция.

AST · строки 570–573

```
572 Вызывает FPyWrapperDelegate::Free(InSelf)
```

<a id="sym-316150"></a>

## InitializePyWrapperDelegateType::FFuncs::Init

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperDelegate.cpp, строка 575 · function

```
int InitializePyWrapperDelegateType::FFuncs::Init(FPyWrapperDelegate * InSelf,PyObject * InArgs,PyObject * InKwds)
```

AST · строки 575–605

```
577 Объявляет — const int BaseInit = FPyWrapperDelegate::Init(InSelf);
578 Если (BaseInit != 0)
580   Возвращает BaseInit
583 Объявляет — const PyGenUtil::FGeneratedWrappedFunction& DelegateSignature = FPyWrapperDelegateMetaData::GetDelegateSignature(InSelf);
584 Объявляет — const UClass* PythonCallableForDelegateClass = FPyWrapperDelegateMetaData::GetPythonCallableForDelegateClass(InSelf);
586 Объявляет — const int32 ArgsCount = PyTuple_Size(InArgs);
587 Если (ArgsCount == 1)
590   Если (!PyDelegateUtil::PythonArgsToDelegate_Callable(InArgs, DelegateSignature, PythonCallableForDelegateClass, *InSelf->DelegateInstance, TEXT("call"), *PyUtil::GetErrorContext(InSelf)))
592     Возвращает -1
595 Иначе
595   Если (ArgsCount > 0)
598     Если (!PyDelegateUtil::PythonArgsToDelegate_ObjectAndName(InArgs, DelegateSignature, *InSelf->DelegateInstance, TEXT("call"), *PyUtil::GetErrorContext(InSelf)))
600       Возвращает -1
604 Возвращает 0
```

<a id="sym-316151"></a>

## InitializePyWrapperDelegateType::FFuncs::Str

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperDelegate.cpp, строка 607 · function

```
PyObject * InitializePyWrapperDelegateType::FFuncs::Str(FPyWrapperDelegate * InSelf)
```

AST · строки 607–615

```
609 Если (!FPyWrapperDelegate::ValidateInternalState(InSelf))
611   Возвращает nullptr
614 Возвращает PyUnicode_FromFormat("<Delegate '%s' (%p) %s>", TCHAR_TO_UTF8(*PyUtil::GetFriendlyTypename(InSelf)), InSelf->DelegateInstance, TCHAR_TO_UTF8(*InSelf->DelegateInstance->ToString<UObject>()))
```

<a id="sym-316152"></a>

## InitializePyWrapperDelegateType::FFuncs::Call

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperDelegate.cpp, строка 617 · function

```
PyObject * InitializePyWrapperDelegateType::FFuncs::Call(FPyWrapperDelegate * InSelf,PyObject * InArgs,PyObject * InKwds)
```

AST · строки 617–626

```
619 Если (InKwds && PyDict_Size(InKwds) != 0)
621   Вызывает PyUtil::SetPythonError(PyExc_Exception, InSelf, TEXT("Cannot call a delegate with keyword arguments"))
622   Возвращает nullptr
625 Возвращает FPyWrapperDelegate::CallDelegate(InSelf, InArgs)
```

<a id="sym-316153"></a>

## InitializePyWrapperDelegateType::FNumberFuncs::Bool

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperDelegate.cpp, строка 631 · function

```
int InitializePyWrapperDelegateType::FNumberFuncs::Bool(FPyWrapperDelegate * InSelf)
```

AST · строки 631–639

```
633 Если (!FPyWrapperDelegate::ValidateInternalState(InSelf))
635   Возвращает -1
638 Возвращает InSelf->DelegateInstance->IsBound() ? 1 : 0
```

<a id="sym-316154"></a>

## InitializePyWrapperDelegateType::FMethods::Cast

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperDelegate.cpp, строка 644 · function

```
PyObject * InitializePyWrapperDelegateType::FMethods::Cast(PyTypeObject * InType,PyObject * InArgs)
```

AST · строки 644–658

```
646 Объявляет — PyObject* PyObj = nullptr;
647 Если (PyArg_ParseTuple(InArgs, "O:cast", &PyObj))
649   Объявляет — PyObject* PyCastResult = (PyObject*)FPyWrapperDelegate::CastPyObject(PyObj, InType);
650   Если (!PyCastResult)
652     Вызывает PyUtil::SetPythonError(PyExc_TypeError, InType, *FString::Printf(TEXT("Cannot cast type '%s' to '%s'"), *PyUtil::GetFriendlyTypename(PyObj), *PyUtil::GetFriendlyTypename(InType)))
654   Возвращает PyCastResult
657 Возвращает nullptr
```

<a id="sym-316155"></a>

## InitializePyWrapperDelegateType::FMethods::Copy

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperDelegate.cpp, строка 660 · function

```
PyObject * InitializePyWrapperDelegateType::FMethods::Copy(FPyWrapperDelegate * InSelf)
```

AST · строки 660–669

```
662 Если (!FPyWrapperDelegate::ValidateInternalState(InSelf))
664   Возвращает nullptr
667 Объявляет — const PyGenUtil::FGeneratedWrappedFunction& DelegateSignature = FPyWrapperDelegateMetaData::GetDelegateSignature(InSelf);
668 Возвращает (PyObject*)FPyWrapperDelegateFactory::Get().CreateInstance(DelegateSignature.Func, InSelf->DelegateInstance, FPyWrapperOwnerContext(), EPyConversionMethod::Copy)
```

<a id="sym-316156"></a>

## InitializePyWrapperDelegateType::FMethods::IsBound

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperDelegate.cpp, строка 671 · function

```
PyObject * InitializePyWrapperDelegateType::FMethods::IsBound(FPyWrapperDelegate * InSelf)
```

AST · строки 671–684

```
673 Если (!FPyWrapperDelegate::ValidateInternalState(InSelf))
675   Возвращает nullptr
678 Если (InSelf->DelegateInstance->IsBound())
680   Операция — Py_RETURN_TRUE
683 Операция — Py_RETURN_FALSE
```

<a id="sym-316157"></a>

## InitializePyWrapperDelegateType::FMethods::BindDelegate

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperDelegate.cpp, строка 686 · function

```
PyObject * InitializePyWrapperDelegateType::FMethods::BindDelegate(FPyWrapperDelegate * InSelf,PyObject * InArgs)
```

AST · строки 686–709

```
688 Если (!FPyWrapperDelegate::ValidateInternalState(InSelf))
690   Возвращает nullptr
693 Объявляет — PyObject* PyObj = nullptr;
694 Если (!PyArg_ParseTuple(InArgs, "O:bind_delegate", &PyObj))
696   Возвращает nullptr
699 Объявляет — FPyWrapperDelegate* PyOtherDelegate = FPyWrapperDelegate::CastPyObject(PyObj, Py_TYPE(InSelf));
700 Если (!PyOtherDelegate)
702   Вызывает PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Failed to convert argument 0 (%s) to '%s'"), *PyUtil::GetFriendlyTypename(PyObj), *PyUtil::GetFriendlyTypename(InSelf)))
703   Возвращает nullptr
706 Записывает в *InSelf->DelegateInstance значение *PyOtherDelegate->DelegateInstance
708 Операция — Py_RETURN_NONE
```

<a id="sym-316158"></a>

## InitializePyWrapperDelegateType::FMethods::BindFunction

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperDelegate.cpp, строка 711 · function

```
PyObject * InitializePyWrapperDelegateType::FMethods::BindFunction(FPyWrapperDelegate * InSelf,PyObject * InArgs)
```

AST · строки 711–725

```
713 Если (!FPyWrapperDelegate::ValidateInternalState(InSelf))
715   Возвращает nullptr
718 Объявляет — const PyGenUtil::FGeneratedWrappedFunction& DelegateSignature = FPyWrapperDelegateMetaData::GetDelegateSignature(InSelf);
719 Если (!PyDelegateUtil::PythonArgsToDelegate_ObjectAndName(InArgs, DelegateSignature, *InSelf->DelegateInstance, TEXT("bind_function"), *PyUtil::GetErrorContext(InSelf)))
721   Возвращает nullptr
724 Операция — Py_RETURN_NONE
```

<a id="sym-316159"></a>

## InitializePyWrapperDelegateType::FMethods::BindCallable

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperDelegate.cpp, строка 727 · function

```
PyObject * InitializePyWrapperDelegateType::FMethods::BindCallable(FPyWrapperDelegate * InSelf,PyObject * InArgs)
```

AST · строки 727–742

```
729 Если (!FPyWrapperDelegate::ValidateInternalState(InSelf))
731   Возвращает nullptr
734 Объявляет — const PyGenUtil::FGeneratedWrappedFunction& DelegateSignature = FPyWrapperDelegateMetaData::GetDelegateSignature(InSelf);
735 Объявляет — const UClass* PythonCallableForDelegateClass = FPyWrapperDelegateMetaData::GetPythonCallableForDelegateClass(InSelf);
736 Если (!PyDelegateUtil::PythonArgsToDelegate_Callable(InArgs, DelegateSignature, PythonCallableForDelegateClass, *InSelf->DelegateInstance, TEXT("bind_callable"), *PyUtil::GetErrorContext(InSelf)))
738   Возвращает nullptr
741 Операция — Py_RETURN_NONE
```

<a id="sym-316160"></a>

## InitializePyWrapperDelegateType::FMethods::Unbind

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperDelegate.cpp, строка 744 · function

```
PyObject * InitializePyWrapperDelegateType::FMethods::Unbind(FPyWrapperDelegate * InSelf)
```

AST · строки 744–754

```
746 Если (!FPyWrapperDelegate::ValidateInternalState(InSelf))
748   Возвращает nullptr
751 Вызывает InSelf->DelegateInstance->Unbind()
753 Операция — Py_RETURN_NONE
```

<a id="sym-316161"></a>

## InitializePyWrapperDelegateType::FMethods::Execute

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperDelegate.cpp, строка 756 · function

```
PyObject * InitializePyWrapperDelegateType::FMethods::Execute(FPyWrapperDelegate * InSelf,PyObject * InArgs)
```

Возвращает результат FPyWrapperDelegate::CallDelegate с аргументами InSelf, InArgs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 756–759

```
758 Возвращает FPyWrapperDelegate::CallDelegate(InSelf, InArgs)
```

<a id="sym-316162"></a>

## InitializePyWrapperDelegateType::FMethods::ExecuteIfBound

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperDelegate.cpp, строка 761 · function

```
PyObject * InitializePyWrapperDelegateType::FMethods::ExecuteIfBound(FPyWrapperDelegate * InSelf,PyObject * InArgs)
```

AST · строки 761–774

```
763 Если (!FPyWrapperDelegate::ValidateInternalState(InSelf))
765   Возвращает nullptr
768 Если (InSelf->DelegateInstance->IsBound())
770   Возвращает FPyWrapperDelegate::CallDelegate(InSelf, InArgs)
773 Операция — Py_RETURN_NONE
```

<a id="sym-316163"></a>

## InitializePyWrapperMulticastDelegateType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperDelegate.cpp, строка 820 · function

```
PyTypeObject InitializePyWrapperMulticastDelegateType()
```

AST с фрагментами · строки 820–1244

```
822 Операция — struct FFuncs { static PyObject* New(PyTypeObject* InType, PyObject* InArgs, PyObject* InKwds) { return (PyObject*)FPyWrapperMulticastDelegate::New(InType); } static void Dealloc(FPyWrapperMulticastDelegate* InSelf) { FPyWrapperMulticastDelegate::Free(InSelf); } static int Init(FPyWrapperMulticastDelegate* InSelf, PyObject* InArgs, PyObject* InKwds) { const int BaseInit = FPyWrapperMulticastDelegate::Init(InSelf); if (BaseInit != 0) { return BaseInit; } if (PyTuple_Size(InArgs) > 0) { const PyGenUtil::FGeneratedWrappedFunction& DelegateSignature = FPyWrapperMulticastDelegateMetaData::GetDelegateSignature(InSelf); FScriptDelegate Delegate; if (!PyDelegateUtil::PythonArgsToDelegate_ObjectAndName(InArgs, DelegateSignature, Delegate, TEXT("call"), *PyUtil::GetErrorContext(InSelf))) { return -1; } InSelf->DelegateInstance->Add(Delegate); } return 0; } static PyObject* Str(FPyWrapperMulticastDelegate* InSelf) { if (!FPyWrapperMulticastDelegate::ValidateInternalState(InSelf)) { return nullptr; } return PyUnicode_FromFormat("<Multicast delegate '%s' (%p) %s>", TCHAR_TO_UTF8(*PyUtil::GetFriendlyTypename(InSelf)), InSelf->DelegateInstance, TCHAR_TO_UTF8(*InSelf->DelegateInstance->ToString<UObject>())); } static PyObject* Call(FPyWrapperMulticastDelegate* InSelf, PyObject* InArgs, PyObject* InKwds) { if (InKwds && PyDict_Size(InKwds) != 0) { PyUtil::SetPythonError(PyExc_Exception, InSelf, TEXT("Cannot call a delegate with keyword arguments")); return nullptr; } return FPyWrapperMulticastDelegate::CallDelegate(InSelf, InArgs); } }
879 Операция — struct FNumberFuncs { static int Bool(FPyWrapperMulticastDelegate* InSelf) { if (!FPyWrapperMulticastDelegate::ValidateInternalState(InSelf)) { return -1; } return InSelf->DelegateInstance->IsBound() ? 1 : 0; } }
892 Операция — struct FMethods { static PyObject* Cast(PyTypeObject* InType, PyObject* InArgs) { PyObject* PyObj = nullptr; if (PyArg_ParseTuple(InArgs, "O:cast", &PyObj)) { PyObject* PyCastResult = (PyObject*)FPyWrapperMulticastDelegate::CastPyObject(PyObj, InType); if (!PyCastResult) { PyUtil::SetPythonError(PyExc_TypeError, InType, *FString::Printf(TEXT("Cannot cast type '%s' to '%s'"), *PyUtil::GetFriendlyTypename(PyObj), *PyUtil::GetFriendlyTypename(InType))); } return PyCastResult; } return nullptr; } static PyObject* Copy(FPyWrapperMulticastDelegate* InSelf) { if (!FPyWrapperMulticastDelegate::ValidateInternalState(InSelf)) { return nullptr; } const PyGenUtil::FGeneratedWrappedFunction& DelegateSignature = FPyWrapperMulticastDelegateMetaData::GetDelegateSignature(InSelf); return (PyObject*)FPyWrapperMulticastDelegateFactory::Get().CreateInstance(DelegateSignature.Func, InSelf->DelegateInstance, FPyWrapperOwnerContext(), EPyConversionMethod::Copy); } static PyObject* IsBound(FPyWrapperMulticastDelegate* InSelf) { if (!FPyWrapperMulticastDelegate::ValidateInternalState(InSelf)) { return nullptr; } if (InSelf->DelegateInstance->IsBound()) { Py_RETURN_TRUE; } Py_RETURN_FALSE; } static PyObject* AddFunction(FPyWrapperMulticastDelegate* InSelf, PyObject* InArgs) { if (!FPyWrapperMulticastDelegate::ValidateInternalState(InSelf)) { return nullptr; } const PyGenUtil::FGeneratedWrappedFunction& DelegateSignature = FPyWrapperMulticastDelegateMetaData::GetDelegateSignature(InSelf); FScriptDelegate Delegate; if (!PyDelegateUtil::PythonArgsToDelegate_ObjectAndName(InArgs, DelegateSignature, Delegate, TEXT("add_function"), *PyUtil::GetErrorContext(InSelf))) { return nullptr; } InSelf->DelegateInstance->Add(Delegate); Py_RETURN_NONE; } static PyObject* AddCallable(FPyWrapperMulticastDelegate* InSelf, PyObject* InArgs) { if (!FPyWrapperMulticastDelegate::ValidateInternalState(InSelf)) { return nullptr; } const PyGenUtil::FGeneratedWrappedFunction& DelegateSignature = FPyWrapperMulticastDelegateMetaData::GetDelegateSignature(InSelf); const UClass* PythonCallableForDelegateClass = FPyWrapperMulticastDelegateMetaData::GetPythonCallableForDelegateClass(InSelf); FScriptDelegate Delegate; if (!PyDelegateUtil::PythonArgsToDelegate_Callable(InArgs, DelegateSignature, PythonCallableForDelegateClass, Delegate, TEXT("add_callable"), *PyUtil::GetErrorContext(InSelf))) { return nullptr; } InSelf->DelegateInstance->Add(Delegate); Py_RETURN_NONE; } static PyObject* AddFunctionUnique(FPyWrapperMulticastDelegate* InSelf, PyObject* InArgs) { if (!FPyWrapperMulticastDelegate::ValidateInternalState(InSelf)) { return nullptr; } const PyGenUtil::FGeneratedWrappedFunction& DelegateSignature = FPyWrapperMulticastDelegateMetaData::GetDelegateSignature(InSelf); FScriptDelegate Delegate; if (!PyDelegateUtil::PythonArgsToDelegate_ObjectAndName(InArgs, DelegateSignature, Delegate, TEXT("add_function_unique"), *PyUtil::GetErrorContext(InSelf))) { return nullptr; } InSelf->DelegateInstance->AddUnique(Delegate); Py_RETURN_NONE; } static PyObject* AddCallableUnique(FPyWrapperMulticastDelegate* InSelf, PyObject* InArgs) { if (!FPyWrapperMulticastDelegate::ValidateInternalState(InSelf)) { return nullptr; } // We need to search for an entry using the current callable rather than use the normal AddUnique function, // as that only checks the object and function name and each Python callable proxy is its own instance PyObject* PyCallable = nullptr; if (!PyDelegateUtil::PythonArgsToPythonCallable(InArgs, PyCallable, TEXT("add_callable_unique"), *PyUtil::GetErrorContext(InSelf))) { return nullptr; } bool bAddDelegate = true; for (const UObject* DelegateObj : InSelf->DelegateInstance->GetAllObjects()) { if (const UPythonCallableForDelegate* PythonCallableForDelegate = ::Cast<UPythonCallableForDelegate>(DelegateObj)) { if (PyDelegateUtil::AreCallablesEqual(PythonCallableForDelegate->GetCallable(), PyCallable)) { bAddDelegate = false; break; } } } if (bAddDelegate) { const PyGenUtil::FGeneratedWrappedFunction& DelegateSignature = FPyWrapperMulticastDelegateMetaData::GetDelegateSignature(InSelf); const UClass* PythonCallableForDelegateClass = FPyWrapperMulticastDelegateMetaData::GetPythonCallableForDelegateClass(InSelf); FScriptDelegate Delegate; if (!PyDelegateUtil::PythonCallableToDelegate(PyCallable, DelegateSignature, PythonCallableForDelegateClass, Delegate, *PyUtil::GetErrorContext(InSelf))) { return nullptr; } InSelf->DelegateInstance->Add(Delegate); } Py_RETURN_NONE; } static PyObject* RemoveFunction(FPyWrapperMulticastDelegate* InSelf, PyObject* InArgs) { if (!FPyWrapperMulticastDelegate::ValidateInternalState(InSelf)) { return nullptr; } const PyGenUtil::FGeneratedWrappedFunction& DelegateSignature = FPyWrapperMulticastDelegateMetaData::GetDelegateSignature(InSelf); FScriptDelegate Delegate; if (!PyDelegateUtil::PythonArgsToDelegate_ObjectAndName(InArgs, DelegateSignature, Delegate, TEXT("remove_function"), *PyUtil::GetErrorContext(InSelf))) { return nullptr; } InSelf->DelegateInstance->Remove(Delegate); Py_RETURN_NONE; } static PyObject* RemoveCallable(FPyWrapperMulticastDelegate* InSelf, PyObject* InArgs) { if (!FPyWrapperMulticastDelegate::ValidateInternalState(InSelf)) { return nullptr; } // We need to search for an entry using the current callable rather than use the normal Remove function, // as that only checks the object and function name and each Python callable proxy is its own instance PyObject* PyCallable = nullptr; if (!PyDelegateUtil::PythonArgsToPythonCallable(InArgs, PyCallable, TEXT("remove_callable"), *PyUtil::GetErrorContext(InSelf))) { return nullptr; } UPythonCallableForDelegate* PythonCallableForDelegateToRemove = nullptr; for (UObject* DelegateObj : InSelf->DelegateInstance->GetAllObjects()) { if (UPythonCallableForDelegate* PythonCallableForDelegate = ::Cast<UPythonCallableForDelegate>(DelegateObj)) { if (PyDelegateUtil::AreCallablesEqual(PythonCallableForDelegate->GetCallable(), PyCallable)) { PythonCallableForDelegateToRemove = PythonCallableForDelegate; break; } } } if (PythonCallableForDelegateToRemove) { InSelf->DelegateInstance->RemoveAll(PythonCallableForDelegateToRemove); } Py_RETURN_NONE; } static PyObject* RemoveObject(FPyWrapperMulticastDelegate* InSelf, PyObject* InArgs) { if (!FPyWrapperMulticastDelegate::ValidateInternalState(InSelf)) { return nullptr; } PyObject* PyObj = nullptr; if (!PyArg_ParseTuple(InArgs, "O:remove_object", &PyObj)) { return nullptr; } UObject* Obj = nullptr; if (!PyConversion::Nativize(PyObj, Obj)) { return nullptr; } InSelf->DelegateInstance->RemoveAll(Obj); Py_RETURN_NONE; } static PyObject* ContainsFunction(FPyWrapperMulticastDelegate* InSelf, PyObject* InArgs) { if (!FPyWrapperMulticastDelegate::ValidateInternalState(InSelf)) { return nullptr; } const PyGenUtil::FGeneratedWrappedFunction& DelegateSignature = FPyWrapperMulticastDelegateMetaData::GetDelegateSignature(InSelf); FScriptDelegate Delegate; if (!PyDelegateUtil::PythonArgsToDelegate_ObjectAndName(InArgs, DelegateSignature, Delegate, TEXT("contains_function"), *PyUtil::GetErrorContext(InSelf))) { return nullptr; } if (InSelf->DelegateInstance->Contains(Delegate)) { Py_RETURN_TRUE; } Py_RETURN_FALSE; } static PyObject* ContainsCallable(FPyWrapperMulticastDelegate* InSelf, PyObject* InArgs) { if (!FPyWrapperMulticastDelegate::ValidateInternalState(InSelf)) { return nullptr; } // We need to search for an entry using the current callable rather than use the normal Contains function, // as that only checks the object and function name and each Python callable proxy is its own instance PyObject* PyCallable = nullptr; if (!PyDelegateUtil::PythonArgsToPythonCallable(InArgs, PyCallable, TEXT("contains_callable"), *PyUtil::GetErrorContext(InSelf))) { return nullptr; } bool bContainsCallable = false; for (const UObject* DelegateObj : InSelf->DelegateInstance->GetAllObjects()) { if (const UPythonCallableForDelegate* PythonCallableForDelegate = ::Cast<UPythonCallableForDelegate>(DelegateObj)) { if (PyDelegateUtil::AreCallablesEqual(PythonCallableForDelegate->GetCallable(), PyCallable)) { bContainsCallable = true; break; } } } if (bContainsCallable) { Py_RETURN_TRUE; } Py_RETURN_FALSE; } static PyObject* Clear(FPyWrapperMulticastDelegate* InSelf) { if (!FPyWrapperMulticastDelegate::ValidateInternalState(InSelf)) { return nullptr; } InSelf->DelegateInstance->Clear(); Py_RETURN_NONE; } static PyObject* Broadcast(FPyWrapperMulticastDelegate* InSelf, PyObject* InArgs) { return FPyWrapperMulticastDelegate::CallDelegate(InSelf, InArgs); } }
1201 Объявляет — static PyMethodDef PyMethods[] = { { "cast", PyCFunctionCast(&FMethods::Cast), METH_VARARGS | METH_CLASS, "cast(cls: Type[_T], object: object) -> _T -- cast the given object to this Unreal delegate type" }, { "__copy__", PyCFunctionCast(&FMethods::Copy), METH_NOARGS, "__copy__(self) -> Any -- copy this Unreal delegate" }, { "copy", PyCFunctionCast(&FMethods::Copy), METH_NOARGS, "copy(self) -> Any -- copy this Unreal delegate" }, { "is_bound", PyCFunctionCast(&FMethods::IsBound), METH_NOARGS, "is_bound(self) -> bool -- is this Unreal delegate bound to something?" }, { "add_function", PyCFunctionCast(&FMethods::AddFunction), METH_VARARGS, "add_function(self, obj: Object, name: Union[Name, str]) -> None -- add a binding to a named Unreal function on the given object instance to the invocation list of this Unreal delegate" }, { "add_callable", PyCFunctionCast(&FMethods::AddCallable), METH_VARARGS, "add_callable(self, callable: Callable[..., Any]) -> None -- add a binding to a Python callable to the invocation list of this Unreal delegate" }, { "add_function_unique", PyCFunctionCast(&FMethods::AddFunctionUnique), METH_VARARGS, "add_function_unique(self, obj: Object, name: Union[Name, str]) -> None -- add a unique binding to a named Unreal function on the given object instance to the invocation list of this Unreal delegate" }, { "add_callable_unique", PyCFunctionCast(&FMethods::AddCallableUnique), METH_VARARGS, "add_callable_unique(self, callable: Callable[..., Any]) -> None -- add a unique binding to a Python callable to the invocation list of this Unreal delegate" }, { "remove_function", PyCFunctionCast(&FMethods::RemoveFunction), METH_VARARGS, "remove_function(self, obj: Object, name: Union[Name, str]) -> None -- remove a binding to a named Unreal function on the given object instance from the invocation list of this Unreal delegate" }, { "remove_callable", PyCFunctionCast(&FMethods::RemoveCallable), METH_VARARGS, "remove_callable(self, callable: Callable[..., Any]) -> None -- remove a binding to a Python callable from the invocation list of this Unreal delegate" }, { "remove_object", PyCFunctionCast(&FMethods::RemoveObject), METH_VARARGS, "remove_object(self, obj: Object) -> None -- remove all bindings for the given object instance from the invocation list of this Unreal delegate" }, { "contains_function", PyCFunctionCast(&FMethods::ContainsFunction), METH_VARARGS, "contains_function(self, obj: Object, name: Union[Name, str]) -> bool -- does the invocation list of this Unreal delegate contain a binding to a named Unreal function on the given object instance" }, { "contains_callable", PyCFunctionCast(&FMethods::ContainsCallable), METH_VARARGS, "contains_callable(self, callable: Callable[..., Any]) -> bool -- does the invocation list of this Unreal delegate contain a binding to a Python callable" }, { "clear", PyCFunctionCast(&FMethods::Clear), METH_NOARGS, "x.clear() -> None -- clear the invocation list of this Unreal delegate" }, { "broadcast", PyCFunctionCast(&FMethods::Broadcast), METH_VARARGS, "x.broadcast(*args: Any) -> None -- invoke this Unreal multicast delegate" }, { nullptr, nullptr, 0, nullptr } };
1220 Объявляет — PyTypeObject PyType = { PyVarObject_HEAD_INIT(nullptr, 0) "MulticastDelegateBase", /* tp_name */ sizeof(FPyWrapperMulticastDelegate), /* tp_basicsize */ };
1226 Записывает в PyType.tp_base значение &PyWrapperBaseType
1227 Записывает в PyType.tp_new значение (newfunc)&FFuncs::New
1228 Записывает в PyType.tp_dealloc значение (destructor)&FFuncs::Dealloc
1229 Записывает в PyType.tp_init значение (initproc)&FFuncs::Init
1230 Записывает в PyType.tp_str значение (reprfunc)&FFuncs::Str
1231 Записывает в PyType.tp_repr значение (reprfunc)&FFuncs::Str
1232 Записывает в PyType.tp_call значение (ternaryfunc)&FFuncs::Call
1234 Записывает в PyType.tp_methods значение PyMethods
1236 Записывает в PyType.tp_flags значение Py_TPFLAGS_DEFAULT
1237 Записывает в PyType.tp_doc значение "Type for all Unreal exposed multicast delegate instances"
1239 Объявляет — static PyNumberMethods PyNumber;
1240 Записывает в PyNumber.nb_bool значение (inquiry)&FNumberFuncs::Bool
1241 Записывает в PyType.tp_as_number значение &PyNumber
1243 Возвращает PyType
```

<a id="sym-316164"></a>

## InitializePyWrapperMulticastDelegateType::FFuncs::New

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperDelegate.cpp, строка 824 · function

```
PyObject * InitializePyWrapperMulticastDelegateType::FFuncs::New(PyTypeObject * InType,PyObject * InArgs,PyObject * InKwds)
```

AST · строки 824–827

```
826 Возвращает (PyObject*)FPyWrapperMulticastDelegate::New(InType)
```

<a id="sym-316165"></a>

## InitializePyWrapperMulticastDelegateType::FFuncs::Dealloc

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperDelegate.cpp, строка 829 · function

```
void InitializePyWrapperMulticastDelegateType::FFuncs::Dealloc(FPyWrapperMulticastDelegate * InSelf)
```

Передаёт управление FPyWrapperMulticastDelegate::Free с аргументами InSelf. Сам вызов записан как отдельная инструкция.

AST · строки 829–832

```
831 Вызывает FPyWrapperMulticastDelegate::Free(InSelf)
```

<a id="sym-316166"></a>

## InitializePyWrapperMulticastDelegateType::FFuncs::Init

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperDelegate.cpp, строка 834 · function

```
int InitializePyWrapperMulticastDelegateType::FFuncs::Init(FPyWrapperMulticastDelegate * InSelf,PyObject * InArgs,PyObject * InKwds)
```

AST · строки 834–855

```
836 Объявляет — const int BaseInit = FPyWrapperMulticastDelegate::Init(InSelf);
837 Если (BaseInit != 0)
839   Возвращает BaseInit
842 Если (PyTuple_Size(InArgs) > 0)
844   Объявляет — const PyGenUtil::FGeneratedWrappedFunction& DelegateSignature = FPyWrapperMulticastDelegateMetaData::GetDelegateSignature(InSelf);
846   Объявляет — FScriptDelegate Delegate;
847   Если (!PyDelegateUtil::PythonArgsToDelegate_ObjectAndName(InArgs, DelegateSignature, Delegate, TEXT("call"), *PyUtil::GetErrorContext(InSelf)))
849     Возвращает -1
851   Вызывает InSelf->DelegateInstance->Add(Delegate)
854 Возвращает 0
```

<a id="sym-316167"></a>

## InitializePyWrapperMulticastDelegateType::FFuncs::Str

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperDelegate.cpp, строка 857 · function

```
PyObject * InitializePyWrapperMulticastDelegateType::FFuncs::Str(FPyWrapperMulticastDelegate * InSelf)
```

AST · строки 857–865

```
859 Если (!FPyWrapperMulticastDelegate::ValidateInternalState(InSelf))
861   Возвращает nullptr
864 Возвращает PyUnicode_FromFormat("<Multicast delegate '%s' (%p) %s>", TCHAR_TO_UTF8(*PyUtil::GetFriendlyTypename(InSelf)), InSelf->DelegateInstance, TCHAR_TO_UTF8(*InSelf->DelegateInstance->ToString<UObject>()))
```

<a id="sym-316168"></a>

## InitializePyWrapperMulticastDelegateType::FFuncs::Call

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperDelegate.cpp, строка 867 · function

```
PyObject * InitializePyWrapperMulticastDelegateType::FFuncs::Call(FPyWrapperMulticastDelegate * InSelf,PyObject * InArgs,PyObject * InKwds)
```

AST · строки 867–876

```
869 Если (InKwds && PyDict_Size(InKwds) != 0)
871   Вызывает PyUtil::SetPythonError(PyExc_Exception, InSelf, TEXT("Cannot call a delegate with keyword arguments"))
872   Возвращает nullptr
875 Возвращает FPyWrapperMulticastDelegate::CallDelegate(InSelf, InArgs)
```

<a id="sym-316169"></a>

## InitializePyWrapperMulticastDelegateType::FNumberFuncs::Bool

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperDelegate.cpp, строка 881 · function

```
int InitializePyWrapperMulticastDelegateType::FNumberFuncs::Bool(FPyWrapperMulticastDelegate * InSelf)
```

AST · строки 881–889

```
883 Если (!FPyWrapperMulticastDelegate::ValidateInternalState(InSelf))
885   Возвращает -1
888 Возвращает InSelf->DelegateInstance->IsBound() ? 1 : 0
```

<a id="sym-316170"></a>

## InitializePyWrapperMulticastDelegateType::FMethods::Cast

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperDelegate.cpp, строка 894 · function

```
PyObject * InitializePyWrapperMulticastDelegateType::FMethods::Cast(PyTypeObject * InType,PyObject * InArgs)
```

AST · строки 894–908

```
896 Объявляет — PyObject* PyObj = nullptr;
897 Если (PyArg_ParseTuple(InArgs, "O:cast", &PyObj))
899   Объявляет — PyObject* PyCastResult = (PyObject*)FPyWrapperMulticastDelegate::CastPyObject(PyObj, InType);
900   Если (!PyCastResult)
902     Вызывает PyUtil::SetPythonError(PyExc_TypeError, InType, *FString::Printf(TEXT("Cannot cast type '%s' to '%s'"), *PyUtil::GetFriendlyTypename(PyObj), *PyUtil::GetFriendlyTypename(InType)))
904   Возвращает PyCastResult
907 Возвращает nullptr
```

<a id="sym-316171"></a>

## InitializePyWrapperMulticastDelegateType::FMethods::Copy

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperDelegate.cpp, строка 910 · function

```
PyObject * InitializePyWrapperMulticastDelegateType::FMethods::Copy(FPyWrapperMulticastDelegate * InSelf)
```

AST · строки 910–919

```
912 Если (!FPyWrapperMulticastDelegate::ValidateInternalState(InSelf))
914   Возвращает nullptr
917 Объявляет — const PyGenUtil::FGeneratedWrappedFunction& DelegateSignature = FPyWrapperMulticastDelegateMetaData::GetDelegateSignature(InSelf);
918 Возвращает (PyObject*)FPyWrapperMulticastDelegateFactory::Get().CreateInstance(DelegateSignature.Func, InSelf->DelegateInstance, FPyWrapperOwnerContext(), EPyConversionMethod::Copy)
```

<a id="sym-316172"></a>

## InitializePyWrapperMulticastDelegateType::FMethods::IsBound

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperDelegate.cpp, строка 921 · function

```
PyObject * InitializePyWrapperMulticastDelegateType::FMethods::IsBound(FPyWrapperMulticastDelegate * InSelf)
```

AST · строки 921–934

```
923 Если (!FPyWrapperMulticastDelegate::ValidateInternalState(InSelf))
925   Возвращает nullptr
928 Если (InSelf->DelegateInstance->IsBound())
930   Операция — Py_RETURN_TRUE
933 Операция — Py_RETURN_FALSE
```

<a id="sym-316173"></a>

## InitializePyWrapperMulticastDelegateType::FMethods::AddFunction

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperDelegate.cpp, строка 936 · function

```
PyObject * InitializePyWrapperMulticastDelegateType::FMethods::AddFunction(FPyWrapperMulticastDelegate * InSelf,PyObject * InArgs)
```

AST · строки 936–954

```
938 Если (!FPyWrapperMulticastDelegate::ValidateInternalState(InSelf))
940   Возвращает nullptr
943 Объявляет — const PyGenUtil::FGeneratedWrappedFunction& DelegateSignature = FPyWrapperMulticastDelegateMetaData::GetDelegateSignature(InSelf);
945 Объявляет — FScriptDelegate Delegate;
946 Если (!PyDelegateUtil::PythonArgsToDelegate_ObjectAndName(InArgs, DelegateSignature, Delegate, TEXT("add_function"), *PyUtil::GetErrorContext(InSelf)))
948   Возвращает nullptr
951 Вызывает InSelf->DelegateInstance->Add(Delegate)
953 Операция — Py_RETURN_NONE
```

<a id="sym-316174"></a>

## InitializePyWrapperMulticastDelegateType::FMethods::AddCallable

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperDelegate.cpp, строка 956 · function

```
PyObject * InitializePyWrapperMulticastDelegateType::FMethods::AddCallable(FPyWrapperMulticastDelegate * InSelf,PyObject * InArgs)
```

AST · строки 956–975

```
958 Если (!FPyWrapperMulticastDelegate::ValidateInternalState(InSelf))
960   Возвращает nullptr
963 Объявляет — const PyGenUtil::FGeneratedWrappedFunction& DelegateSignature = FPyWrapperMulticastDelegateMetaData::GetDelegateSignature(InSelf);
964 Объявляет — const UClass* PythonCallableForDelegateClass = FPyWrapperMulticastDelegateMetaData::GetPythonCallableForDelegateClass(InSelf);
966 Объявляет — FScriptDelegate Delegate;
967 Если (!PyDelegateUtil::PythonArgsToDelegate_Callable(InArgs, DelegateSignature, PythonCallableForDelegateClass, Delegate, TEXT("add_callable"), *PyUtil::GetErrorContext(InSelf)))
969   Возвращает nullptr
972 Вызывает InSelf->DelegateInstance->Add(Delegate)
974 Операция — Py_RETURN_NONE
```

<a id="sym-316175"></a>

## InitializePyWrapperMulticastDelegateType::FMethods::AddFunctionUnique

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperDelegate.cpp, строка 977 · function

```
PyObject * InitializePyWrapperMulticastDelegateType::FMethods::AddFunctionUnique(FPyWrapperMulticastDelegate * InSelf,PyObject * InArgs)
```

AST · строки 977–995

```
979 Если (!FPyWrapperMulticastDelegate::ValidateInternalState(InSelf))
981   Возвращает nullptr
984 Объявляет — const PyGenUtil::FGeneratedWrappedFunction& DelegateSignature = FPyWrapperMulticastDelegateMetaData::GetDelegateSignature(InSelf);
986 Объявляет — FScriptDelegate Delegate;
987 Если (!PyDelegateUtil::PythonArgsToDelegate_ObjectAndName(InArgs, DelegateSignature, Delegate, TEXT("add_function_unique"), *PyUtil::GetErrorContext(InSelf)))
989   Возвращает nullptr
992 Вызывает InSelf->DelegateInstance->AddUnique(Delegate)
994 Операция — Py_RETURN_NONE
```

<a id="sym-316176"></a>

## InitializePyWrapperMulticastDelegateType::FMethods::AddCallableUnique

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperDelegate.cpp, строка 997 · function

```
PyObject * InitializePyWrapperMulticastDelegateType::FMethods::AddCallableUnique(FPyWrapperMulticastDelegate * InSelf,PyObject * InArgs)
```

AST · строки 997–1040

```
999 Если (!FPyWrapperMulticastDelegate::ValidateInternalState(InSelf))
1001   Возвращает nullptr
1006 Объявляет — PyObject* PyCallable = nullptr;
1007 Если (!PyDelegateUtil::PythonArgsToPythonCallable(InArgs, PyCallable, TEXT("add_callable_unique"), *PyUtil::GetErrorContext(InSelf)))
1009   Возвращает nullptr
1012 Объявляет — bool bAddDelegate = true;
1013 Перебор — for (const UObject* DelegateObj : InSelf->DelegateInstance->GetAllObjects())
1015   Если (const UPythonCallableForDelegate* PythonCallableForDelegate = ::Cast<UPythonCallableForDelegate>(DelegateObj))
1017     Если (PyDelegateUtil::AreCallablesEqual(PythonCallableForDelegate->GetCallable(), PyCallable))
1019       Записывает в bAddDelegate значение false
1020       Выходит из ближайшего цикла или switch — break;
1025 Если (bAddDelegate)
1027   Объявляет — const PyGenUtil::FGeneratedWrappedFunction& DelegateSignature = FPyWrapperMulticastDelegateMetaData::GetDelegateSignature(InSelf);
1028   Объявляет — const UClass* PythonCallableForDelegateClass = FPyWrapperMulticastDelegateMetaData::GetPythonCallableForDelegateClass(InSelf);
1030   Объявляет — FScriptDelegate Delegate;
1031   Если (!PyDelegateUtil::PythonCallableToDelegate(PyCallable, DelegateSignature, PythonCallableForDelegateClass, Delegate, *PyUtil::GetErrorContext(InSelf)))
1033     Возвращает nullptr
1036   Вызывает InSelf->DelegateInstance->Add(Delegate)
1039 Операция — Py_RETURN_NONE
```

<a id="sym-316177"></a>

## InitializePyWrapperMulticastDelegateType::FMethods::RemoveFunction

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperDelegate.cpp, строка 1042 · function

```
PyObject * InitializePyWrapperMulticastDelegateType::FMethods::RemoveFunction(FPyWrapperMulticastDelegate * InSelf,PyObject * InArgs)
```

AST · строки 1042–1060

```
1044 Если (!FPyWrapperMulticastDelegate::ValidateInternalState(InSelf))
1046   Возвращает nullptr
1049 Объявляет — const PyGenUtil::FGeneratedWrappedFunction& DelegateSignature = FPyWrapperMulticastDelegateMetaData::GetDelegateSignature(InSelf);
1051 Объявляет — FScriptDelegate Delegate;
1052 Если (!PyDelegateUtil::PythonArgsToDelegate_ObjectAndName(InArgs, DelegateSignature, Delegate, TEXT("remove_function"), *PyUtil::GetErrorContext(InSelf)))
1054   Возвращает nullptr
1057 Вызывает InSelf->DelegateInstance->Remove(Delegate)
1059 Операция — Py_RETURN_NONE
```

<a id="sym-316178"></a>

## InitializePyWrapperMulticastDelegateType::FMethods::RemoveCallable

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperDelegate.cpp, строка 1062 · function

```
PyObject * InitializePyWrapperMulticastDelegateType::FMethods::RemoveCallable(FPyWrapperMulticastDelegate * InSelf,PyObject * InArgs)
```

AST · строки 1062–1096

```
1064 Если (!FPyWrapperMulticastDelegate::ValidateInternalState(InSelf))
1066   Возвращает nullptr
1071 Объявляет — PyObject* PyCallable = nullptr;
1072 Если (!PyDelegateUtil::PythonArgsToPythonCallable(InArgs, PyCallable, TEXT("remove_callable"), *PyUtil::GetErrorContext(InSelf)))
1074   Возвращает nullptr
1077 Объявляет — UPythonCallableForDelegate* PythonCallableForDelegateToRemove = nullptr;
1078 Перебор — for (UObject* DelegateObj : InSelf->DelegateInstance->GetAllObjects())
1080   Если (UPythonCallableForDelegate* PythonCallableForDelegate = ::Cast<UPythonCallableForDelegate>(DelegateObj))
1082     Если (PyDelegateUtil::AreCallablesEqual(PythonCallableForDelegate->GetCallable(), PyCallable))
1084       Записывает в PythonCallableForDelegateToRemove значение PythonCallableForDelegate
1085       Выходит из ближайшего цикла или switch — break;
1090 Если (PythonCallableForDelegateToRemove)
1092   Вызывает InSelf->DelegateInstance->RemoveAll(PythonCallableForDelegateToRemove)
1095 Операция — Py_RETURN_NONE
```

<a id="sym-316179"></a>

## InitializePyWrapperMulticastDelegateType::FMethods::RemoveObject

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperDelegate.cpp, строка 1098 · function

```
PyObject * InitializePyWrapperMulticastDelegateType::FMethods::RemoveObject(FPyWrapperMulticastDelegate * InSelf,PyObject * InArgs)
```

AST · строки 1098–1120

```
1100 Если (!FPyWrapperMulticastDelegate::ValidateInternalState(InSelf))
1102   Возвращает nullptr
1105 Объявляет — PyObject* PyObj = nullptr;
1106 Если (!PyArg_ParseTuple(InArgs, "O:remove_object", &PyObj))
1108   Возвращает nullptr
1111 Объявляет — UObject* Obj = nullptr;
1112 Если (!PyConversion::Nativize(PyObj, Obj))
1114   Возвращает nullptr
1117 Вызывает InSelf->DelegateInstance->RemoveAll(Obj)
1119 Операция — Py_RETURN_NONE
```

<a id="sym-316180"></a>

## InitializePyWrapperMulticastDelegateType::FMethods::ContainsFunction

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperDelegate.cpp, строка 1122 · function

```
PyObject * InitializePyWrapperMulticastDelegateType::FMethods::ContainsFunction(FPyWrapperMulticastDelegate * InSelf,PyObject * InArgs)
```

AST · строки 1122–1143

```
1124 Если (!FPyWrapperMulticastDelegate::ValidateInternalState(InSelf))
1126   Возвращает nullptr
1129 Объявляет — const PyGenUtil::FGeneratedWrappedFunction& DelegateSignature = FPyWrapperMulticastDelegateMetaData::GetDelegateSignature(InSelf);
1131 Объявляет — FScriptDelegate Delegate;
1132 Если (!PyDelegateUtil::PythonArgsToDelegate_ObjectAndName(InArgs, DelegateSignature, Delegate, TEXT("contains_function"), *PyUtil::GetErrorContext(InSelf)))
1134   Возвращает nullptr
1137 Если (InSelf->DelegateInstance->Contains(Delegate))
1139   Операция — Py_RETURN_TRUE
1142 Операция — Py_RETURN_FALSE
```

<a id="sym-316181"></a>

## InitializePyWrapperMulticastDelegateType::FMethods::ContainsCallable

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperDelegate.cpp, строка 1145 · function

```
PyObject * InitializePyWrapperMulticastDelegateType::FMethods::ContainsCallable(FPyWrapperMulticastDelegate * InSelf,PyObject * InArgs)
```

AST · строки 1145–1179

```
1147 Если (!FPyWrapperMulticastDelegate::ValidateInternalState(InSelf))
1149   Возвращает nullptr
1154 Объявляет — PyObject* PyCallable = nullptr;
1155 Если (!PyDelegateUtil::PythonArgsToPythonCallable(InArgs, PyCallable, TEXT("contains_callable"), *PyUtil::GetErrorContext(InSelf)))
1157   Возвращает nullptr
1160 Объявляет — bool bContainsCallable = false;
1161 Перебор — for (const UObject* DelegateObj : InSelf->DelegateInstance->GetAllObjects())
1163   Если (const UPythonCallableForDelegate* PythonCallableForDelegate = ::Cast<UPythonCallableForDelegate>(DelegateObj))
1165     Если (PyDelegateUtil::AreCallablesEqual(PythonCallableForDelegate->GetCallable(), PyCallable))
1167       Записывает в bContainsCallable значение true
1168       Выходит из ближайшего цикла или switch — break;
1173 Если (bContainsCallable)
1175   Операция — Py_RETURN_TRUE
1178 Операция — Py_RETURN_FALSE
```

<a id="sym-316182"></a>

## InitializePyWrapperMulticastDelegateType::FMethods::Clear

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperDelegate.cpp, строка 1181 · function

```
PyObject * InitializePyWrapperMulticastDelegateType::FMethods::Clear(FPyWrapperMulticastDelegate * InSelf)
```

AST · строки 1181–1191

```
1183 Если (!FPyWrapperMulticastDelegate::ValidateInternalState(InSelf))
1185   Возвращает nullptr
1188 Вызывает InSelf->DelegateInstance->Clear()
1190 Операция — Py_RETURN_NONE
```

<a id="sym-316183"></a>

## InitializePyWrapperMulticastDelegateType::FMethods::Broadcast

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperDelegate.cpp, строка 1193 · function

```
PyObject * InitializePyWrapperMulticastDelegateType::FMethods::Broadcast(FPyWrapperMulticastDelegate * InSelf,PyObject * InArgs)
```

Возвращает результат FPyWrapperMulticastDelegate::CallDelegate с аргументами InSelf, InArgs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1193–1196

```
1195 Возвращает FPyWrapperMulticastDelegate::CallDelegate(InSelf, InArgs)
```

<a id="sym-316184"></a>

## FPyWrapperDelegateMetaData::AddInstanceReferencedObjects

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperDelegate.cpp, строка 1249 · function

```
void FPyWrapperDelegateMetaData::AddInstanceReferencedObjects(FPyWrapperBase * Instance,FReferenceCollector & Collector)
```

AST · строки 1249–1256

```
1251 Объявляет — FPyWrapperDelegate* Self = static_cast<FPyWrapperDelegate*>(Instance);
1252 Если (Self->DelegateInstance)
1254   Вызывает FPyReferenceCollector::AddReferencedObjectsFromDelegate(Collector, *Self->DelegateInstance)
```

<a id="sym-316185"></a>

## FPyWrapperMulticastDelegateMetaData::AddInstanceReferencedObjects

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperDelegate.cpp, строка 1258 · function

```
void FPyWrapperMulticastDelegateMetaData::AddInstanceReferencedObjects(FPyWrapperBase * Instance,FReferenceCollector & Collector)
```

AST · строки 1258–1265

```
1260 Объявляет — FPyWrapperMulticastDelegate* Self = static_cast<FPyWrapperMulticastDelegate*>(Instance);
1261 Если (Self->DelegateInstance)
1263   Вызывает FPyReferenceCollector::AddReferencedObjectsFromMulticastDelegate(Collector, *Self->DelegateInstance)
```

<a id="sym-316186"></a>

## UPythonCallableForDelegate::DECLARE_FUNCTION

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperDelegate.h, строка 25 · prototype

```
UPythonCallableForDelegate::DECLARE_FUNCTION(CallPythonNative)
```

[Одноимённые определения макроса](macros.md#macro-313)

Комментарий исходника

```
Native function implementation used by the signature correct Unreal functions added to the derived classes (the ones that are bound to the delegate itself)
```

<a id="sym-316187"></a>

## UPythonCallableForDelegate::BeginDestroy

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperDelegate.h, строка 31 · prototype

```
void UPythonCallableForDelegate::BeginDestroy()
```

[Разбор связанной реализации](symbols-0317.md#sym-316108)

Комментарий исходника

```
~ UObject interface
```

<a id="sym-316188"></a>

## UPythonCallableForDelegate::ReleasePythonResources

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperDelegate.h, строка 34 · prototype

```
void UPythonCallableForDelegate::ReleasePythonResources()
```

[Разбор связанной реализации](symbols-0317.md#sym-316109)

Комментарий исходника

```
~ IPythonResourceOwner interface
```

<a id="sym-316189"></a>

## UPythonCallableForDelegate::GetCallable

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperDelegate.h, строка 37 · prototype

```
PyObject * UPythonCallableForDelegate::GetCallable() const
```

[Разбор связанной реализации](symbols-0317.md#sym-316110)

Комментарий исходника

```
Get the Python callable object on this instance (borrowed reference)
```

<a id="sym-316190"></a>

## UPythonCallableForDelegate::SetCallable

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperDelegate.h, строка 40 · prototype

```
void UPythonCallableForDelegate::SetCallable(PyObject * InCallable)
```

[Разбор связанной реализации](symbols-0317.md#sym-316111)

Комментарий исходника

```
Set the Python callable object on this instance
```

<a id="sym-316191"></a>

## UPythonCallableForDelegate::ReleasePythonResources

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperDelegate.h, строка 50 · function

```
void UPythonCallableForDelegate::ReleasePythonResources()
```

AST · строки 50–50

```
50 Пустое тело функции.
```

<a id="sym-316192"></a>

## InitializePyWrapperDelegate

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperDelegate.h, строка 64 · prototype

```
void InitializePyWrapperDelegate(PyGenUtil::FNativePythonModule & ModuleInfo)
```

[Разбор связанной реализации](symbols-0317.md#sym-316112)

Комментарий исходника

```
Initialize the PyWrapperDelegate types and add them to the given Python module
```

<a id="sym-316193"></a>

## TPyWrapperDelegateMetaData::TPyWrapperDelegateMetaData

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperDelegate.h, строка 86 · function

```
TPyWrapperDelegateMetaData TPyWrapperDelegateMetaData::TPyWrapperDelegateMetaData()
```

AST · строки 86–89

```
87 Инициализирует — : PythonCallableForDelegateClass(nullptr)
88 Пустое тело функции.
```

<a id="sym-316194"></a>

## TPyWrapperDelegateMetaData::GetDelegateSignature

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperDelegate.h, строка 92 · function

```
PyGenUtil::FGeneratedWrappedFunction & TPyWrapperDelegateMetaData::GetDelegateSignature(PyTypeObject * PyType)
```

Границы Ctags · строки 92–97

```
94 Объявляет — TPyWrapperDelegateMetaData* PyWrapperMetaData = TPyWrapperDelegateMetaData::GetMetaData(PyType);
95 Объявляет — static PyGenUtil::FGeneratedWrappedFunction NullDelegateSignature = PyGenUtil::FGeneratedWrappedFunction();
96 Возвращает PyWrapperMetaData ? PyWrapperMetaData->DelegateSignature : NullDelegateSignature
```

<a id="sym-316195"></a>

## TPyWrapperDelegateMetaData::GetDelegateSignature

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperDelegate.h, строка 100 · function

```
PyGenUtil::FGeneratedWrappedFunction & TPyWrapperDelegateMetaData::GetDelegateSignature(WrapperType * Instance)
```

Границы Ctags · строки 100–103

```
102 Возвращает GetDelegateSignature(Py_TYPE(Instance))
```

<a id="sym-316196"></a>

## TPyWrapperDelegateMetaData::GetPythonCallableForDelegateClass

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperDelegate.h, строка 106 · function

```
const UClass * TPyWrapperDelegateMetaData::GetPythonCallableForDelegateClass(PyTypeObject * PyType)
```

AST · строки 106–110

```
108 Объявляет — TPyWrapperDelegateMetaData* PyWrapperMetaData = TPyWrapperDelegateMetaData::GetMetaData(PyType);
109 Возвращает PyWrapperMetaData ? PyWrapperMetaData->PythonCallableForDelegateClass : nullptr
```

<a id="sym-316197"></a>

## TPyWrapperDelegateMetaData::GetPythonCallableForDelegateClass

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperDelegate.h, строка 113 · function

```
const UClass * TPyWrapperDelegateMetaData::GetPythonCallableForDelegateClass(WrapperType * Instance)
```

AST · строки 113–116

```
115 Возвращает GetPythonCallableForDelegateClass(Py_TYPE(Instance))
```

<a id="sym-316198"></a>

## TPyWrapperDelegateMetaData::AddTypeReferencedObjects

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperDelegate.h, строка 119 · function

```
void TPyWrapperDelegateMetaData::AddTypeReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 119–123

```
121 Вызывает Collector.AddReferencedObject(DelegateSignature.Func)
122 Вызывает Collector.AddReferencedObject(PythonCallableForDelegateClass)
```

<a id="sym-316199"></a>

## TPyWrapperDelegateMetaData::GetMetaType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperDelegate.h, строка 126 · function

```
const UField * TPyWrapperDelegateMetaData::GetMetaType() const
```

AST · строки 126–129

```
128 Возвращает DelegateSignature.Func
```

<a id="sym-316200"></a>

## FPyWrapperDelegate::New

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperDelegate.h, строка 142 · prototype

```
FPyWrapperDelegate * FPyWrapperDelegate::New(PyTypeObject * InType)
```

[Разбор связанной реализации](symbols-0317.md#sym-316129)

Комментарий исходника

```
New this wrapper instance (called via tp_new for Python, or directly in C++)
```

<a id="sym-316201"></a>

## FPyWrapperDelegate::Free

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperDelegate.h, строка 145 · prototype

```
void FPyWrapperDelegate::Free(FPyWrapperDelegate * InSelf)
```

[Разбор связанной реализации](symbols-0317.md#sym-316130)

Комментарий исходника

```
Free this wrapper instance (called via tp_dealloc for Python)
```

<a id="sym-316202"></a>

## FPyWrapperDelegate::Init

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperDelegate.h, строка 148 · prototype

```
int FPyWrapperDelegate::Init(FPyWrapperDelegate * InSelf)
```

[Разбор связанной реализации](symbols-0317.md#sym-316131)

Комментарий исходника

```
Initialize this wrapper instance (called via tp_init for Python, or directly in C++)
```

<a id="sym-316203"></a>

## FPyWrapperDelegate::Init

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperDelegate.h, строка 151 · prototype

```
int FPyWrapperDelegate::Init(FPyWrapperDelegate * InSelf,const FPyWrapperOwnerContext & InOwnerContext,FScriptDelegate * InValue,const EPyConversionMethod InConversionMethod)
```

[Разбор связанной реализации](symbols-0317.md#sym-316132)

Комментарий исходника

```
Initialize this wrapper instance to the given value (called via tp_init for Python, or directly in C++)
```

<a id="sym-316204"></a>

## FPyWrapperDelegate::Deinit

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperDelegate.h, строка 154 · prototype

```
void FPyWrapperDelegate::Deinit(FPyWrapperDelegate * InSelf)
```

[Разбор связанной реализации](symbols-0317.md#sym-316133)

Комментарий исходника

```
Deinitialize this wrapper instance (called via Init and Free to restore the instance to its New state)
```

<a id="sym-316205"></a>

## FPyWrapperDelegate::ValidateInternalState

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperDelegate.h, строка 157 · prototype

```
bool FPyWrapperDelegate::ValidateInternalState(FPyWrapperDelegate * InSelf)
```

[Разбор связанной реализации](symbols-0317.md#sym-316134)

Комментарий исходника

```
Called to validate the internal state of this wrapper instance prior to operating on it (should be called by all functions that expect to operate on an initialized type; will set an error state on failure)
```

<a id="sym-316206"></a>

## FPyWrapperDelegate::CastPyObject

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperDelegate.h, строка 160 · prototype

```
FPyWrapperDelegate * FPyWrapperDelegate::CastPyObject(PyObject * InPyObject,FPyConversionResult * OutCastResult=nullptr)
```

[Разбор связанной реализации](symbols-0317.md#sym-316135)

Комментарий исходника

```
Cast the given Python object to this wrapped type (returns a new reference)
```

<a id="sym-316207"></a>

## FPyWrapperDelegate::CastPyObject

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperDelegate.h, строка 163 · prototype

```
FPyWrapperDelegate * FPyWrapperDelegate::CastPyObject(PyObject * InPyObject,PyTypeObject * InType,FPyConversionResult * OutCastResult=nullptr)
```

[Разбор связанной реализации](symbols-0317.md#sym-316136)

Комментарий исходника

```
Cast the given Python object to this wrapped type, or attempt to convert the type into a new wrapped instance (returns a new reference)
```

<a id="sym-316208"></a>

## FPyWrapperDelegate::CallDelegate

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperDelegate.h, строка 166 · prototype

```
PyObject * FPyWrapperDelegate::CallDelegate(FPyWrapperDelegate * InSelf,PyObject * InArgs)
```

[Разбор связанной реализации](symbols-0317.md#sym-316137)

Комментарий исходника

```
Call the delegate
```

<a id="sym-316209"></a>

## FPyWrapperDelegateMetaData::AddInstanceReferencedObjects

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperDelegate.h, строка 175 · prototype

```
PY_METADATA_METHODS (FPyWrapperDelegateMetaData,FGuid (0xCB3D0485,0x8A3A443E,0xBEE336F4,0x82888A81))void FPyWrapperDelegateMetaData::AddInstanceReferencedObjects(FPyWrapperBase * Instance,FReferenceCollector & Collector)
```

Комментарий исходника

```
Add object references from the given Python object to the given collector
```

<a id="sym-316210"></a>

## FPyWrapperMulticastDelegate::New

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperDelegate.h, строка 182 · prototype

```
FPyWrapperMulticastDelegate * FPyWrapperMulticastDelegate::New(PyTypeObject * InType)
```

[Разбор связанной реализации](symbols-0317.md#sym-316138)

Комментарий исходника

```
New this wrapper instance (called via tp_new for Python, or directly in C++)
```

<a id="sym-316211"></a>

## FPyWrapperMulticastDelegate::Free

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperDelegate.h, строка 185 · prototype

```
void FPyWrapperMulticastDelegate::Free(FPyWrapperMulticastDelegate * InSelf)
```

[Разбор связанной реализации](symbols-0317.md#sym-316139)

Комментарий исходника

```
Free this wrapper instance (called via tp_dealloc for Python)
```

<a id="sym-316212"></a>

## FPyWrapperMulticastDelegate::Init

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperDelegate.h, строка 188 · prototype

```
int FPyWrapperMulticastDelegate::Init(FPyWrapperMulticastDelegate * InSelf)
```

[Разбор связанной реализации](symbols-0317.md#sym-316140)

Комментарий исходника

```
Initialize this wrapper instance (called via tp_init for Python, or directly in C++)
```

<a id="sym-316213"></a>

## FPyWrapperMulticastDelegate::Init

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperDelegate.h, строка 191 · prototype

```
int FPyWrapperMulticastDelegate::Init(FPyWrapperMulticastDelegate * InSelf,const FPyWrapperOwnerContext & InOwnerContext,FMulticastScriptDelegate * InValue,const EPyConversionMethod InConversionMethod)
```

[Разбор связанной реализации](symbols-0317.md#sym-316141)

Комментарий исходника

```
Initialize this wrapper instance to the given value (called via tp_init for Python, or directly in C++)
```

<a id="sym-316214"></a>

## FPyWrapperMulticastDelegate::Deinit

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperDelegate.h, строка 194 · prototype

```
void FPyWrapperMulticastDelegate::Deinit(FPyWrapperMulticastDelegate * InSelf)
```

[Разбор связанной реализации](symbols-0317.md#sym-316142)

Комментарий исходника

```
Deinitialize this wrapper instance (called via Init and Free to restore the instance to its New state)
```

<a id="sym-316215"></a>

## FPyWrapperMulticastDelegate::ValidateInternalState

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperDelegate.h, строка 197 · prototype

```
bool FPyWrapperMulticastDelegate::ValidateInternalState(FPyWrapperMulticastDelegate * InSelf)
```

[Разбор связанной реализации](symbols-0317.md#sym-316143)

Комментарий исходника

```
Called to validate the internal state of this wrapper instance prior to operating on it (should be called by all functions that expect to operate on an initialized type; will set an error state on failure)
```

<a id="sym-316216"></a>

## FPyWrapperMulticastDelegate::CastPyObject

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperDelegate.h, строка 200 · prototype

```
FPyWrapperMulticastDelegate * FPyWrapperMulticastDelegate::CastPyObject(PyObject * InPyObject,FPyConversionResult * OutCastResult=nullptr)
```

[Разбор связанной реализации](symbols-0317.md#sym-316144)

Комментарий исходника

```
Cast the given Python object to this wrapped type (returns a new reference)
```

<a id="sym-316217"></a>

## FPyWrapperMulticastDelegate::CastPyObject

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperDelegate.h, строка 203 · prototype

```
FPyWrapperMulticastDelegate * FPyWrapperMulticastDelegate::CastPyObject(PyObject * InPyObject,PyTypeObject * InType,FPyConversionResult * OutCastResult=nullptr)
```

[Разбор связанной реализации](symbols-0317.md#sym-316145)

Комментарий исходника

```
Cast the given Python object to this wrapped type, or attempt to convert the type into a new wrapped instance (returns a new reference)
```

<a id="sym-316218"></a>

## FPyWrapperMulticastDelegate::CallDelegate

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperDelegate.h, строка 206 · prototype

```
PyObject * FPyWrapperMulticastDelegate::CallDelegate(FPyWrapperMulticastDelegate * InSelf,PyObject * InArgs)
```

[Разбор связанной реализации](symbols-0317.md#sym-316146)

Комментарий исходника

```
Call the delegate
```

<a id="sym-316219"></a>

## FPyWrapperMulticastDelegateMetaData::AddInstanceReferencedObjects

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperDelegate.h, строка 215 · prototype

```
PY_METADATA_METHODS (FPyWrapperMulticastDelegateMetaData,FGuid (0x448FB4DA,0x38DC4386,0xBCAFF448,0x29C0F3A4))void FPyWrapperMulticastDelegateMetaData::AddInstanceReferencedObjects(FPyWrapperBase * Instance,FReferenceCollector & Collector)
```

Комментарий исходника

```
Add object references from the given Python object to the given collector
```

<a id="sym-316220"></a>

## FPyWrapperEnumIterator::New

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperEnum.cpp, строка 39 · function

```
FPyWrapperEnumIterator * FPyWrapperEnumIterator::New(PyTypeObject * InType)
```

AST · строки 39–48

```
41 Объявляет — FPyWrapperEnumIterator* Self = (FPyWrapperEnumIterator*)InType->tp_alloc(InType, 0);
42 Если (Self)
44   Операция — new(&Self->IterArray) FPyWrapperEnumArrayView()
45   Записывает в Self->IterIndex значение 0
47 Возвращает Self
```

<a id="sym-316221"></a>

## FPyWrapperEnumIterator::Free

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperEnum.cpp, строка 51 · function

```
void FPyWrapperEnumIterator::Free(FPyWrapperEnumIterator * InSelf)
```

AST · строки 51–57

```
53 Вызывает Deinit(InSelf)
55 Вызывает InSelf->IterArray.~FPyWrapperEnumArrayView()
56 Вызывает Py_TYPE(InSelf)->tp_free((PyObject*)InSelf)
```

<a id="sym-316222"></a>

## FPyWrapperEnumIterator::Init

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperEnum.cpp, строка 60 · function

```
int FPyWrapperEnumIterator::Init(FPyWrapperEnumIterator * InSelf,FPyWrapperEnumArrayView InIterArray)
```

AST · строки 60–68

```
62 Вызывает Deinit(InSelf)
64 Записывает в InSelf->IterArray значение InIterArray
65 Записывает в InSelf->IterIndex значение 0
67 Возвращает 0
```

<a id="sym-316223"></a>

## FPyWrapperEnumIterator::Deinit

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperEnum.cpp, строка 71 · function

```
void FPyWrapperEnumIterator::Deinit(FPyWrapperEnumIterator * InSelf)
```

AST · строки 71–75

```
73 Записывает в InSelf->IterArray значение FPyWrapperEnumArrayView()
74 Записывает в InSelf->IterIndex значение 0
```

<a id="sym-316224"></a>

## FPyWrapperEnumIterator::GetIter

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperEnum.cpp, строка 78 · function

```
FPyWrapperEnumIterator * FPyWrapperEnumIterator::GetIter(FPyWrapperEnumIterator * InSelf)
```

AST · строки 78–82

```
80 Вызывает Py_INCREF(InSelf)
81 Возвращает InSelf
```

<a id="sym-316225"></a>

## FPyWrapperEnumIterator::IterNext

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperEnum.cpp, строка 85 · function

```
PyObject * FPyWrapperEnumIterator::IterNext(FPyWrapperEnumIterator * InSelf)
```

AST · строки 85–96

```
87 Если (InSelf->IterArray.IsValidIndex(InSelf->IterIndex))
89   Объявляет — FPyWrapperEnum* EnumEntry = InSelf->IterArray[InSelf->IterIndex++];
90   Вызывает Py_INCREF(EnumEntry)
91   Возвращает (PyObject*)EnumEntry
94 Вызывает PyErr_SetObject(PyExc_StopIteration, Py_None)
95 Возвращает nullptr
```

<a id="sym-316226"></a>

## FPyWrapperEnumValueDescrObject::New

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperEnum.cpp, строка 115 · function

```
FPyWrapperEnumValueDescrObject * FPyWrapperEnumValueDescrObject::New(PyTypeObject * InEnumType,const int64 InEnumEntryValue,const char * InEnumEntryName,const char * InEnumEntryDoc)
```

AST · строки 115–126

```
117 Объявляет — FPyWrapperEnumValueDescrObject* Self = (FPyWrapperEnumValueDescrObject*)PyWrapperEnumValueDescrType.tp_alloc(&PyWrapperEnumValueDescrType, 0);
118 Если (Self)
120   Записывает в Self->EnumEntry значение FPyWrapperEnum::New(InEnumType)
121   Вызывает FPyWrapperEnum::Init(Self->EnumEntry, InEnumEntryValue, InEnumEntryName)
122   Записывает в Self->EnumEntryDoc значение InEnumEntryDoc ? PyUnicode_FromString(InEnumEntryDoc) : nullptr
123   Операция — new(&Self->DeprecationMessage) TOptional<FString>()
125 Возвращает Self
```

<a id="sym-316227"></a>

## FPyWrapperEnumValueDescrObject::NewDeprecated

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperEnum.cpp, строка 129 · function

```
FPyWrapperEnumValueDescrObject * FPyWrapperEnumValueDescrObject::NewDeprecated(FPyWrapperEnum * InEnumEntry,const char * InEnumEntryName,const char * InEnumEntryDoc)
```

AST · строки 129–143

```
131 Объявляет — FPyWrapperEnumValueDescrObject* Self = (FPyWrapperEnumValueDescrObject*)PyWrapperEnumValueDescrType.tp_alloc(&PyWrapperEnumValueDescrType, 0);
132 Если (Self)
134   Вызывает Py_XINCREF(InEnumEntry)
135   Записывает в Self->EnumEntry значение InEnumEntry
136   Записывает в Self->EnumEntryDoc значение InEnumEntryDoc ? PyUnicode_FromString(InEnumEntryDoc) : nullptr
137   Операция — new(&Self->DeprecationMessage) TOptional<FString>(FString::Printf(TEXT("Enum entry '%s.%s' is deprecated: Use '%s.%s'"), UTF8_TO_TCHAR(Py_TYPE(Self->EnumEntry)->tp_name), UTF8_TO_TCHAR(InEnumEntryName), UTF8_TO_TCHAR(Py_TYPE(Self->EnumEntry)->tp_name), *PyUtil::PyObjectToUEString(Self->EnumEntry->EntryName) ))
142 Возвращает Self
```

<a id="sym-316228"></a>

## FPyWrapperEnumValueDescrObject::Free

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperEnum.cpp, строка 146 · function

```
void FPyWrapperEnumValueDescrObject::Free(FPyWrapperEnumValueDescrObject * InSelf)
```

AST с фрагментами · строки 146–157

```
148 Вызывает Py_XDECREF(InSelf->EnumEntry)
149 Записывает в InSelf->EnumEntry значение nullptr
151 Вызывает Py_XDECREF(InSelf->EnumEntryDoc)
152 Записывает в InSelf->EnumEntryDoc значение nullptr
154 Операция — InSelf->DeprecationMessage.~TOptional<FString>()
156 Вызывает Py_TYPE(InSelf)->tp_free((PyObject*)InSelf)
```

<a id="sym-316229"></a>

## InitializePyWrapperEnum

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperEnum.cpp, строка 162 · function

```
void InitializePyWrapperEnum(PyGenUtil::FNativePythonModule & ModuleInfo)
```

AST · строки 162–180

```
164 Вызывает PyType_Ready(&PyWrapperEnumIteratorType)
165 Вызывает PyType_Ready(&PyWrapperEnumMetaclassType)
167 Если (PyType_Ready(&PyWrapperEnumValueDescrType) == 0)
169   Вызывает ModuleInfo.AddType(&PyWrapperEnumValueDescrType)
173 Вызывает Py_SET_TYPE(&PyWrapperEnumType, &PyWrapperEnumMetaclassType)
174 Если (PyType_Ready(&PyWrapperEnumType) == 0)
176   Объявляет — static FPyWrapperEnumMetaData MetaData;
177   Вызывает FPyWrapperEnumMetaData::SetMetaData(&PyWrapperEnumType, &MetaData)
178   Вызывает ModuleInfo.AddType(&PyWrapperEnumType)
```

<a id="sym-316230"></a>

## FPyWrapperEnum::New

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperEnum.cpp, строка 182 · function

```
FPyWrapperEnum * FPyWrapperEnum::New(PyTypeObject * InType)
```

AST · строки 182–191

```
184 Объявляет — FPyWrapperEnum* Self = (FPyWrapperEnum*)FPyWrapperBase::New(InType);
185 Если (Self)
187   Записывает в Self->EntryName значение nullptr
188   Записывает в Self->EntryValue значение nullptr
190 Возвращает Self
```

<a id="sym-316231"></a>

## FPyWrapperEnum::Free

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperEnum.cpp, строка 193 · function

```
void FPyWrapperEnum::Free(FPyWrapperEnum * InSelf)
```

AST · строки 193–198

```
195 Вызывает Deinit(InSelf)
197 Вызывает FPyWrapperBase::Free(InSelf)
```

<a id="sym-316232"></a>

## FPyWrapperEnum::Init

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperEnum.cpp, строка 200 · function

```
int FPyWrapperEnum::Init(FPyWrapperEnum * InSelf)
```

AST · строки 200–204

```
202 Вызывает PyUtil::SetPythonError(PyExc_Exception, InSelf, TEXT("Cannot create instances of enum types"))
203 Возвращает -1
```

<a id="sym-316233"></a>

## FPyWrapperEnum::Init

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperEnum.cpp, строка 206 · function

```
int FPyWrapperEnum::Init(FPyWrapperEnum * InSelf,const int64 InEnumEntryValue,const char * InEnumEntryName)
```

AST · строки 206–217

```
208 Если (FPyWrapperEnumMetaData::IsEnumFinalized(InSelf))
210   Вызывает PyUtil::SetPythonError(PyExc_Exception, InSelf, TEXT("Cannot create instances of enum types"))
211   Возвращает -1
214 Записывает в InSelf->EntryName значение PyUnicode_FromString(InEnumEntryName)
215 Записывает в InSelf->EntryValue значение PyConversion::Pythonize(InEnumEntryValue)
216 Возвращает 0
```

<a id="sym-316234"></a>

## FPyWrapperEnum::Deinit

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperEnum.cpp, строка 219 · function

```
void FPyWrapperEnum::Deinit(FPyWrapperEnum * InSelf)
```

AST · строки 219–226

```
221 Вызывает Py_XDECREF(InSelf->EntryName)
222 Записывает в InSelf->EntryName значение nullptr
224 Вызывает Py_XDECREF(InSelf->EntryValue)
225 Записывает в InSelf->EntryValue значение nullptr
```

<a id="sym-316235"></a>

## FPyWrapperEnum::ValidateInternalState

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperEnum.cpp, строка 228 · function

```
bool FPyWrapperEnum::ValidateInternalState(FPyWrapperEnum * InSelf)
```

AST · строки 228–243

```
230 Если (!InSelf->EntryName)
232   Вызывает PyUtil::SetPythonError(PyExc_Exception, Py_TYPE(InSelf), TEXT("Internal Error - EntryName is null!"))
233   Возвращает false
236 Если (!InSelf->EntryValue)
238   Вызывает PyUtil::SetPythonError(PyExc_Exception, Py_TYPE(InSelf), TEXT("Internal Error - EntryValue is null!"))
239   Возвращает false
242 Возвращает true
```

<a id="sym-316236"></a>

## FPyWrapperEnum::CastPyObject

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperEnum.cpp, строка 245 · function

```
FPyWrapperEnum * FPyWrapperEnum::CastPyObject(PyObject * InPyObject,FPyConversionResult * OutCastResult)
```

AST · строки 245–258

```
247 Вызывает SetOptionalPyConversionResult(FPyConversionResult::Failure(), OutCastResult)
249 Если (PyObject_IsInstance(InPyObject, (PyObject*)&PyWrapperEnumType) == 1)
251   Вызывает SetOptionalPyConversionResult(FPyConversionResult::Success(), OutCastResult)
253   Вызывает Py_INCREF(InPyObject)
254   Возвращает (FPyWrapperEnum*)InPyObject
257 Возвращает nullptr
```

<a id="sym-316237"></a>

## FPyWrapperEnum::CastPyObject

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperEnum.cpp, строка 260 · function

```
FPyWrapperEnum * FPyWrapperEnum::CastPyObject(PyObject * InPyObject,PyTypeObject * InType,FPyConversionResult * OutCastResult)
```

AST · строки 260–309

```
262 Вызывает SetOptionalPyConversionResult(FPyConversionResult::Failure(), OutCastResult)
264 Если (PyObject_IsInstance(InPyObject, (PyObject*)InType) == 1 && (InType == &PyWrapperEnumType || PyObject_IsInstance(InPyObject, (PyObject*)&PyWrapperEnumType) == 1))
266   Вызывает SetOptionalPyConversionResult(Py_TYPE(InPyObject) == InType ? FPyConversionResult::Success() : FPyConversionResult::SuccessWithCoercion(), OutCastResult)
268   Вызывает Py_INCREF(InPyObject)
269   Возвращает (FPyWrapperEnum*)InPyObject
273 Если (PyObject_IsInstance(InPyObject, (PyObject*)&PyWrapperEnumType) == 1)
275   Объявляет — const UEnum* RequiredEnum = FPyWrapperEnumMetaData::GetEnum(InType);
276   Объявляет — const UEnum* ActualEnum = FPyWrapperEnumMetaData::GetEnum(Py_TYPE(InPyObject));
278   Если (RequiredEnum == ActualEnum)
280     Вызывает SetOptionalPyConversionResult(FPyConversionResult::Success(), OutCastResult)
282     Вызывает Py_INCREF(InPyObject)
283     Возвращает (FPyWrapperEnum*)InPyObject
288 Если (const FPyWrapperEnumMetaData* EnumMetaData = FPyWrapperEnumMetaData::GetMetaData(InType))
290   Объявляет — int64 OtherVal = 0;
291   Если (PyConversion::Nativize(InPyObject, OtherVal, PyConversion::ESetErrorState::No))
294     Перебор — for (FPyWrapperEnum* PyEnumEntry : EnumMetaData->EnumEntries)
296       Объявляет — const int64 EnumEntryVal = FPyWrapperEnum::GetEnumEntryValue(PyEnumEntry);
297       Если (EnumEntryVal == OtherVal)
299         Вызывает SetOptionalPyConversionResult(FPyConversionResult::SuccessWithCoercion(), OutCastResult)
301         Вызывает Py_INCREF(PyEnumEntry)
302         Возвращает (FPyWrapperEnum*)PyEnumEntry
308 Возвращает nullptr
```

<a id="sym-316238"></a>

## FPyWrapperEnum::GetEnumEntryName

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperEnum.cpp, строка 311 · function

```
FString FPyWrapperEnum::GetEnumEntryName(FPyWrapperEnum * InSelf)
```

AST · строки 311–319

```
313 Объявляет — FString EnumEntryNameStr;
314 Если (InSelf->EntryName)
316   Вызывает PyConversion::Nativize(InSelf->EntryName, EnumEntryNameStr, PyConversion::ESetErrorState::No)
318 Возвращает EnumEntryNameStr
```

<a id="sym-316239"></a>

## FPyWrapperEnum::GetEnumEntryValue

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperEnum.cpp, строка 321 · function

```
int64 FPyWrapperEnum::GetEnumEntryValue(FPyWrapperEnum * InSelf)
```

AST · строки 321–329

```
323 Объявляет — int64 EnumEntryValueNum = 0;
324 Если (InSelf->EntryValue)
326   Вызывает PyConversion::Nativize(InSelf->EntryValue, EnumEntryValueNum, PyConversion::ESetErrorState::No)
328 Возвращает EnumEntryValueNum
```

<a id="sym-316240"></a>

## FPyWrapperEnum::AddEnumEntry

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperEnum.cpp, строка 331 · function

```
FPyWrapperEnum * FPyWrapperEnum::AddEnumEntry(PyTypeObject * InType,const int64 InEnumEntryValue,const char * InEnumEntryName,const char * InEnumEntryDoc)
```

AST · строки 331–343

```
333 Если (!FPyWrapperEnumMetaData::IsEnumFinalized(InType))
335   Объявляет — FPyWrapperEnumValueDescrObjectPtr PyEnumValueDescr = FPyWrapperEnumValueDescrObjectPtr::StealReference(FPyWrapperEnumValueDescrObject::New(InType, InEnumEntryValue, InEnumEntryName, InEnumEntryDoc));
336   Если (PyEnumValueDescr)
338     Вызывает PyDict_SetItemString(InType->tp_dict, InEnumEntryName, (PyObject*)PyEnumValueDescr.GetPtr())
339     Возвращает PyEnumValueDescr->EnumEntry
342 Возвращает nullptr
```

<a id="sym-316241"></a>

## FPyWrapperEnum::AddDeprecatedEnumEntry

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperEnum.cpp, строка 345 · function

```
FPyWrapperEnum * FPyWrapperEnum::AddDeprecatedEnumEntry(PyTypeObject * InType,FPyWrapperEnum * InEnumEntry,const char * InEnumEntryName,const char * InEnumEntryDoc)
```

AST · строки 345–357

```
347 Если (!FPyWrapperEnumMetaData::IsEnumFinalized(InType))
349   Объявляет — FPyWrapperEnumValueDescrObjectPtr PyEnumValueDescr = FPyWrapperEnumValueDescrObjectPtr::StealReference(FPyWrapperEnumValueDescrObject::NewDeprecated(InEnumEntry, InEnumEntryName, InEnumEntryDoc));
350   Если (PyEnumValueDescr)
352     Вызывает PyDict_SetItemString(InType->tp_dict, InEnumEntryName, (PyObject*)PyEnumValueDescr.GetPtr())
353     Возвращает PyEnumValueDescr->EnumEntry
356 Возвращает nullptr
```

<a id="sym-316242"></a>

## InitializePyWrapperEnumType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperEnum.cpp, строка 359 · function

```
PyTypeObject InitializePyWrapperEnumType()
```

AST с фрагментами · строки 359–496

```
361 Операция — struct FFuncs { static PyObject* New(PyTypeObject* InType, PyObject* InArgs, PyObject* InKwds) { return (PyObject*)FPyWrapperEnum::New(InType); } static void Dealloc(FPyWrapperEnum* InSelf) { FPyWrapperEnum::Free(InSelf); } static int Init(FPyWrapperEnum* InSelf, PyObject* InArgs, PyObject* InKwds) { return FPyWrapperEnum::Init(InSelf); } static PyObject* Str(FPyWrapperEnum* InSelf) { if (!FPyWrapperEnum::ValidateInternalState(InSelf)) { return nullptr; } return PyUnicode_FromFormat("<%s.%s: %d>", Py_TYPE(InSelf)->tp_name, TCHAR_TO_UTF8(*FPyWrapperEnum::GetEnumEntryName(InSelf)), FPyWrapperEnum::GetEnumEntryValue(InSelf)); } static PyObject* RichCmp(FPyWrapperEnum* InSelf, PyObject* InOther, int InOp) { if (!FPyWrapperEnum::ValidateInternalState(InSelf)) { return nullptr; } FPyWrapperEnumPtr Other = FPyWrapperEnumPtr::StealReference(FPyWrapperEnum::CastPyObject(InOther, Py_TYPE(InSelf))); if (!Other) { Py_INCREF(Py_NotImplemented); return Py_NotImplemented; } if (InOp != Py_EQ && InOp != Py_NE) { PyUtil::SetPythonError(PyExc_TypeError, InSelf, TEXT("Only == and != comparison is supported")); return nullptr; } // Compare the objects if both enums are the same type, otherwise compare the values (as cast must have returned a deprecated enum and the entry objects won't match) const bool bIsIdentical = (Py_TYPE(InSelf) == Py_TYPE(Other.GetPtr())) ? InSelf->EntryValue == Other->EntryValue : FPyWrapperEnum::GetEnumEntryValue(InSelf) == FPyWrapperEnum::GetEnumEntryValue(Other); return PyBool_FromLong(InOp == Py_EQ ? bIsIdentical : !bIsIdentical); } static PyUtil::FPyHashType Hash(FPyWrapperEnum* InSelf) { if (!FPyWrapperEnum::ValidateInternalState(InSelf)) { return -1; } return PyObject_Hash(InSelf->EntryValue); } }
424 Операция — struct FMethods { static PyObject* Cast(PyTypeObject* InType, PyObject* InArgs) { PyObject* PyObj = nullptr; if (PyArg_ParseTuple(InArgs, "O:cast", &PyObj)) { PyObject* PyCastResult = (PyObject*)FPyWrapperEnum::CastPyObject(PyObj, InType); if (!PyCastResult) { PyUtil::SetPythonError(PyExc_TypeError, InType, *FString::Printf(TEXT("Cannot cast type '%s' to '%s'"), *PyUtil::GetFriendlyTypename(PyObj), *PyUtil::GetFriendlyTypename(InType))); } return PyCastResult; } return nullptr; } static PyObject* StaticEnum(PyTypeObject* InType) { UEnum* Enum = FPyWrapperEnumMetaData::GetEnum(InType); return PyConversion::Pythonize(Enum); } static PyObject* GetDisplayName(FPyWrapperEnum* InSelf) { if (!FPyWrapperEnum::ValidateInternalState(InSelf)) { return nullptr; } int64 EnumEntryValue = FPyWrapperEnum::GetEnumEntryValue(InSelf); UEnum* Enum = FPyWrapperEnumMetaData::GetEnum(InSelf); return PyConversion::Pythonize(Enum->GetDisplayNameTextByValue(EnumEntryValue)); } }
460 Объявляет — static PyMemberDef PyMembers[] = { { PyCStrCast("name"), T_OBJECT, STRUCT_OFFSET(FPyWrapperEnum, EntryName), READONLY, PyCStrCast("The name of this enum entry") }, { PyCStrCast("value"), T_OBJECT, STRUCT_OFFSET(FPyWrapperEnum, EntryValue), READONLY, PyCStrCast("The numeric value of this enum entry") }, { nullptr, 0, 0, 0, nullptr } };
467 Объявляет — static PyMethodDef PyMethods[] = { { "cast", PyCFunctionCast(&FMethods::Cast), METH_VARARGS | METH_CLASS, "cast(cls: Type[_T], object: object) -> _T -- cast the given object to this Unreal enum type" }, { "static_enum", PyCFunctionCast(&FMethods::StaticEnum), METH_NOARGS | METH_CLASS, "static_enum(cls) -> Enum -- get the Unreal enum of this type" }, { "get_display_name", PyCFunctionCast(&FMethods::GetDisplayName), METH_NOARGS, "get_display_name(self) -> Text -- get the UMETA display name of this type in the current culture" }, { nullptr, nullptr, 0, nullptr } };
474 Объявляет — PyTypeObject PyType = { PyVarObject_HEAD_INIT(nullptr, 0) "EnumBase", /* tp_name */ sizeof(FPyWrapperEnum), /* tp_basicsize */ };
480 Записывает в PyType.tp_base значение &PyWrapperBaseType
481 Записывает в PyType.tp_new значение (newfunc)&FFuncs::New
482 Записывает в PyType.tp_dealloc значение (destructor)&FFuncs::Dealloc
483 Записывает в PyType.tp_init значение (initproc)&FFuncs::Init
484 Записывает в PyType.tp_str значение (reprfunc)&FFuncs::Str
485 Записывает в PyType.tp_repr значение (reprfunc)&FFuncs::Str
486 Записывает в PyType.tp_richcompare значение (richcmpfunc)&FFuncs::RichCmp
487 Записывает в PyType.tp_hash значение (hashfunc)&FFuncs::Hash
489 Записывает в PyType.tp_members значение PyMembers
490 Записывает в PyType.tp_methods значение PyMethods
492 Записывает в PyType.tp_flags значение Py_TPFLAGS_DEFAULT | Py_TPFLAGS_BASETYPE
493 Записывает в PyType.tp_doc значение "Type for all Unreal exposed enum instances"
495 Возвращает PyType
```

<a id="sym-316243"></a>

## InitializePyWrapperEnumType::FFuncs::New

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperEnum.cpp, строка 363 · function

```
PyObject * InitializePyWrapperEnumType::FFuncs::New(PyTypeObject * InType,PyObject * InArgs,PyObject * InKwds)
```

AST · строки 363–366

```
365 Возвращает (PyObject*)FPyWrapperEnum::New(InType)
```

<a id="sym-316244"></a>

## InitializePyWrapperEnumType::FFuncs::Dealloc

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperEnum.cpp, строка 368 · function

```
void InitializePyWrapperEnumType::FFuncs::Dealloc(FPyWrapperEnum * InSelf)
```

Передаёт управление FPyWrapperEnum::Free с аргументами InSelf. Сам вызов записан как отдельная инструкция.

AST · строки 368–371

```
370 Вызывает FPyWrapperEnum::Free(InSelf)
```

<a id="sym-316245"></a>

## InitializePyWrapperEnumType::FFuncs::Init

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperEnum.cpp, строка 373 · function

```
int InitializePyWrapperEnumType::FFuncs::Init(FPyWrapperEnum * InSelf,PyObject * InArgs,PyObject * InKwds)
```

Возвращает результат FPyWrapperEnum::Init с аргументами InSelf. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 373–376

```
375 Возвращает FPyWrapperEnum::Init(InSelf)
```

<a id="sym-316246"></a>

## InitializePyWrapperEnumType::FFuncs::Str

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperEnum.cpp, строка 378 · function

```
PyObject * InitializePyWrapperEnumType::FFuncs::Str(FPyWrapperEnum * InSelf)
```

AST · строки 378–386

```
380 Если (!FPyWrapperEnum::ValidateInternalState(InSelf))
382   Возвращает nullptr
385 Возвращает PyUnicode_FromFormat("<%s.%s: %d>", Py_TYPE(InSelf)->tp_name, TCHAR_TO_UTF8(*FPyWrapperEnum::GetEnumEntryName(InSelf)), FPyWrapperEnum::GetEnumEntryValue(InSelf))
```

<a id="sym-316247"></a>

## InitializePyWrapperEnumType::FFuncs::RichCmp

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperEnum.cpp, строка 388 · function

```
PyObject * InitializePyWrapperEnumType::FFuncs::RichCmp(FPyWrapperEnum * InSelf,PyObject * InOther,int InOp)
```

AST · строки 388–411

```
390 Если (!FPyWrapperEnum::ValidateInternalState(InSelf))
392   Возвращает nullptr
395 Объявляет — FPyWrapperEnumPtr Other = FPyWrapperEnumPtr::StealReference(FPyWrapperEnum::CastPyObject(InOther, Py_TYPE(InSelf)));
396 Если (!Other)
398   Вызывает Py_INCREF(Py_NotImplemented)
399   Возвращает Py_NotImplemented
402 Если (InOp != Py_EQ && InOp != Py_NE)
404   Вызывает PyUtil::SetPythonError(PyExc_TypeError, InSelf, TEXT("Only == and != comparison is supported"))
405   Возвращает nullptr
409 Объявляет — const bool bIsIdentical = (Py_TYPE(InSelf) == Py_TYPE(Other.GetPtr())) ? InSelf->EntryValue == Other->EntryValue : FPyWrapperEnum::GetEnumEntryValue(InSelf) == FPyWrapperEnum::GetEnumEntryValue(Other);
410 Возвращает PyBool_FromLong(InOp == Py_EQ ? bIsIdentical : !bIsIdentical)
```

<a id="sym-316248"></a>

## InitializePyWrapperEnumType::FFuncs::Hash

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperEnum.cpp, строка 413 · function

```
PyUtil::FPyHashType InitializePyWrapperEnumType::FFuncs::Hash(FPyWrapperEnum * InSelf)
```

AST · строки 413–421

```
415 Если (!FPyWrapperEnum::ValidateInternalState(InSelf))
417   Возвращает -1
420 Возвращает PyObject_Hash(InSelf->EntryValue)
```

<a id="sym-316249"></a>

## InitializePyWrapperEnumType::FMethods::Cast

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperEnum.cpp, строка 426 · function

```
PyObject * InitializePyWrapperEnumType::FMethods::Cast(PyTypeObject * InType,PyObject * InArgs)
```

AST · строки 426–440

```
428 Объявляет — PyObject* PyObj = nullptr;
429 Если (PyArg_ParseTuple(InArgs, "O:cast", &PyObj))
431   Объявляет — PyObject* PyCastResult = (PyObject*)FPyWrapperEnum::CastPyObject(PyObj, InType);
432   Если (!PyCastResult)
434     Вызывает PyUtil::SetPythonError(PyExc_TypeError, InType, *FString::Printf(TEXT("Cannot cast type '%s' to '%s'"), *PyUtil::GetFriendlyTypename(PyObj), *PyUtil::GetFriendlyTypename(InType)))
436   Возвращает PyCastResult
439 Возвращает nullptr
```

<a id="sym-316250"></a>

## InitializePyWrapperEnumType::FMethods::StaticEnum

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperEnum.cpp, строка 442 · function

```
PyObject * InitializePyWrapperEnumType::FMethods::StaticEnum(PyTypeObject * InType)
```

AST · строки 442–446

```
444 Объявляет — UEnum* Enum = FPyWrapperEnumMetaData::GetEnum(InType);
445 Возвращает PyConversion::Pythonize(Enum)
```

<a id="sym-316251"></a>

## InitializePyWrapperEnumType::FMethods::GetDisplayName

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperEnum.cpp, строка 448 · function

```
PyObject * InitializePyWrapperEnumType::FMethods::GetDisplayName(FPyWrapperEnum * InSelf)
```

AST · строки 448–457

```
450 Если (!FPyWrapperEnum::ValidateInternalState(InSelf))
452   Возвращает nullptr
454 Объявляет — int64 EnumEntryValue = FPyWrapperEnum::GetEnumEntryValue(InSelf);
455 Объявляет — UEnum* Enum = FPyWrapperEnumMetaData::GetEnum(InSelf);
456 Возвращает PyConversion::Pythonize(Enum->GetDisplayNameTextByValue(EnumEntryValue))
```

<a id="sym-316252"></a>

## InitializePyWrapperEnumValueDescrType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperEnum.cpp, строка 498 · function

```
PyTypeObject InitializePyWrapperEnumValueDescrType()
```

AST с фрагментами · строки 498–598

```
500 Операция — struct FFuncs { static void Dealloc(FPyWrapperEnumValueDescrObject* InSelf) { FPyWrapperEnumValueDescrObject::Free(InSelf); } static PyObject* Str(FPyWrapperEnumValueDescrObject* InSelf) { return PyUnicode_FromString("<built-in enum value>"); } static PyObject* DescrGet(FPyWrapperEnumValueDescrObject* InSelf, PyObject* InObj, PyObject* InType) { if (!FPyWrapperEnum::ValidateInternalState(InSelf->EnumEntry)) { return nullptr; } // Deprecated enums emit a warning { FString DeprecationMessage; if (FPyWrapperEnumMetaData::IsEnumDeprecated(InSelf->EnumEntry, &DeprecationMessage) && PyUtil::SetPythonWarning(PyExc_DeprecationWarning, InSelf->EnumEntry, *FString::Printf(TEXT("Enum '%s' is deprecated: %s"), UTF8_TO_TCHAR(Py_TYPE(InSelf->EnumEntry)->tp_name), *DeprecationMessage)) == -1 ) { // -1 from SetPythonWarning means the warning should be an exception return nullptr; } } // Deprecated enum entries emit a warning if (InSelf->DeprecationMessage.IsSet() && PyUtil::SetPythonWarning(PyExc_DeprecationWarning, InSelf->EnumEntry, *InSelf->DeprecationMessage.GetValue()) == -1) { // -1 from SetPythonWarning means the warning should be an exception return nullptr; } Py_INCREF(InSelf->EnumEntry); return (PyObject*)InSelf->EnumEntry; } static int DescrSet(FPyWrapperEnumValueDescrObject* InSelf, PyObject* InObj, PyObject* InValue) { PyErr_SetString(PyExc_Exception, "Enum values are read-only"); return -1; } }
549 Операция — struct FGetSets { static PyObject* GetName(FPyWrapperEnumValueDescrObject* InSelf, void* InClosure) { if (InSelf->EnumEntry && InSelf->EnumEntry->EntryName) { Py_INCREF(InSelf->EnumEntry->EntryName); return InSelf->EnumEntry->EntryName; } Py_RETURN_NONE; } static PyObject* GetDoc(FPyWrapperEnumValueDescrObject* InSelf, void* InClosure) { if (InSelf->EnumEntryDoc) { Py_INCREF(InSelf->EnumEntryDoc); return InSelf->EnumEntryDoc; } Py_RETURN_NONE; } }
574 Объявляет — static PyGetSetDef PyGetSets[] = { { PyCStrCast("__name__"), (getter)&FGetSets::GetName, nullptr, nullptr, nullptr }, { PyCStrCast("__doc__"), (getter)&FGetSets::GetDoc, nullptr, nullptr, nullptr }, { nullptr, nullptr, nullptr, nullptr, nullptr } };
580 Объявляет — PyTypeObject PyType = { PyVarObject_HEAD_INIT(nullptr, 0) "_EnumEntry", /* tp_name */ sizeof(FPyWrapperEnumValueDescrObject), /* tp_basicsize */ };
586 Записывает в PyType.tp_dealloc значение (destructor)&FFuncs::Dealloc
587 Записывает в PyType.tp_str значение (reprfunc)&FFuncs::Str
588 Записывает в PyType.tp_repr значение (reprfunc)&FFuncs::Str
589 Записывает в PyType.tp_descr_get значение (descrgetfunc)&FFuncs::DescrGet
590 Записывает в PyType.tp_descr_set значение (descrsetfunc)&FFuncs::DescrSet
591 Записывает в PyType.tp_getattro значение (getattrofunc)&PyObject_GenericGetAttr
593 Записывает в PyType.tp_getset значение PyGetSets
595 Записывает в PyType.tp_flags значение Py_TPFLAGS_DEFAULT
597 Возвращает PyType
```

<a id="sym-316253"></a>

## InitializePyWrapperEnumValueDescrType::FFuncs::Dealloc

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperEnum.cpp, строка 502 · function

```
void InitializePyWrapperEnumValueDescrType::FFuncs::Dealloc(FPyWrapperEnumValueDescrObject * InSelf)
```

Передаёт управление FPyWrapperEnumValueDescrObject::Free с аргументами InSelf. Сам вызов записан как отдельная инструкция.

AST · строки 502–505

```
504 Вызывает FPyWrapperEnumValueDescrObject::Free(InSelf)
```

<a id="sym-316254"></a>

## InitializePyWrapperEnumValueDescrType::FFuncs::Str

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperEnum.cpp, строка 507 · function

```
PyObject * InitializePyWrapperEnumValueDescrType::FFuncs::Str(FPyWrapperEnumValueDescrObject * InSelf)
```

Возвращает результат PyUnicode_FromString с аргументами "<built-in enum value>". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 507–510

```
509 Возвращает PyUnicode_FromString("<built-in enum value>")
```

<a id="sym-316255"></a>

## InitializePyWrapperEnumValueDescrType::FFuncs::DescrGet

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperEnum.cpp, строка 512 · function

```
PyObject * InitializePyWrapperEnumValueDescrType::FFuncs::DescrGet(FPyWrapperEnumValueDescrObject * InSelf,PyObject * InObj,PyObject * InType)
```

AST · строки 512–540

```
514 Если (!FPyWrapperEnum::ValidateInternalState(InSelf->EnumEntry))
516   Возвращает nullptr
521 Объявляет — FString DeprecationMessage;
522 Если (FPyWrapperEnumMetaData::IsEnumDeprecated(InSelf->EnumEntry, &DeprecationMessage) && PyUtil::SetPythonWarning(PyExc_DeprecationWarning, InSelf->EnumEntry, *FString::Printf(TEXT("Enum '%s' is deprecated: %s"), UTF8_TO_TCHAR(Py_TYPE(InSelf->EnumEntry)->tp_name), *DeprecationMessage)) == -1 )
527   Возвращает nullptr
532 Если (InSelf->DeprecationMessage.IsSet() && PyUtil::SetPythonWarning(PyExc_DeprecationWarning, InSelf->EnumEntry, *InSelf->DeprecationMessage.GetValue()) == -1)
535   Возвращает nullptr
538 Вызывает Py_INCREF(InSelf->EnumEntry)
539 Возвращает (PyObject*)InSelf->EnumEntry
```

<a id="sym-316256"></a>

## InitializePyWrapperEnumValueDescrType::FFuncs::DescrSet

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperEnum.cpp, строка 542 · function

```
int InitializePyWrapperEnumValueDescrType::FFuncs::DescrSet(FPyWrapperEnumValueDescrObject * InSelf,PyObject * InObj,PyObject * InValue)
```

AST · строки 542–546

```
544 Вызывает PyErr_SetString(PyExc_Exception, "Enum values are read-only")
545 Возвращает -1
```

<a id="sym-316257"></a>

## InitializePyWrapperEnumValueDescrType::FGetSets::GetName

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperEnum.cpp, строка 551 · function

```
PyObject * InitializePyWrapperEnumValueDescrType::FGetSets::GetName(FPyWrapperEnumValueDescrObject * InSelf,void * InClosure)
```

AST · строки 551–560

```
553 Если (InSelf->EnumEntry && InSelf->EnumEntry->EntryName)
555   Вызывает Py_INCREF(InSelf->EnumEntry->EntryName)
556   Возвращает InSelf->EnumEntry->EntryName
559 Операция — Py_RETURN_NONE
```

<a id="sym-316258"></a>

## InitializePyWrapperEnumValueDescrType::FGetSets::GetDoc

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperEnum.cpp, строка 562 · function

```
PyObject * InitializePyWrapperEnumValueDescrType::FGetSets::GetDoc(FPyWrapperEnumValueDescrObject * InSelf,void * InClosure)
```

AST · строки 562–571

```
564 Если (InSelf->EnumEntryDoc)
566   Вызывает Py_INCREF(InSelf->EnumEntryDoc)
567   Возвращает InSelf->EnumEntryDoc
570 Операция — Py_RETURN_NONE
```

<a id="sym-316259"></a>

## InitializePyWrapperEnumMetaclassType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperEnum.cpp, строка 600 · function

```
PyTypeObject InitializePyWrapperEnumMetaclassType()
```

AST с фрагментами · строки 600–654

```
602 Операция — struct FFuncs { static PyObject* GetIter(PyTypeObject* InSelf) { typedef TPyPtr<FPyWrapperEnumIterator> FPyWrapperEnumIteratorPtr; FPyWrapperEnumArrayView EnumEntriesArray; if (const FPyWrapperEnumMetaData* EnumMetaData = FPyWrapperEnumMetaData::GetMetaData(InSelf)) { EnumEntriesArray = EnumMetaData->EnumEntries; } FPyWrapperEnumIteratorPtr NewIter = FPyWrapperEnumIteratorPtr::StealReference(FPyWrapperEnumIterator::New(&PyWrapperEnumIteratorType)); if (FPyWrapperEnumIterator::Init(NewIter, EnumEntriesArray) != 0) { return nullptr; } return (PyObject*)NewIter.Release(); } }
624 Операция — struct FSequenceFuncs { static Py_ssize_t Len(PyTypeObject* InSelf) { if (const FPyWrapperEnumMetaData* EnumMetaData = FPyWrapperEnumMetaData::GetMetaData(InSelf)) { return EnumMetaData->EnumEntries.Num(); } return 0; } }
636 Объявляет — PyTypeObject PyType = { PyVarObject_HEAD_INIT(nullptr, 0) "_EnumType", /* tp_name */ 0, /* tp_basicsize */ };
642 Записывает в PyType.tp_base значение &PyType_Type
643 Записывает в PyType.tp_iter значение (getiterfunc)&FFuncs::GetIter
645 Записывает в PyType.tp_flags значение Py_TPFLAGS_DEFAULT | Py_TPFLAGS_BASETYPE
646 Записывает в PyType.tp_doc значение "Metaclass type for all Unreal exposed enum instances"
648 Объявляет — static PySequenceMethods PySequence;
649 Записывает в PySequence.sq_length значение (lenfunc)&FSequenceFuncs::Len
651 Записывает в PyType.tp_as_sequence значение &PySequence
653 Возвращает PyType
```

<a id="sym-316260"></a>

## InitializePyWrapperEnumMetaclassType::FFuncs::GetIter

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperEnum.cpp, строка 604 · function

```
PyObject * InitializePyWrapperEnumMetaclassType::FFuncs::GetIter(PyTypeObject * InSelf)
```

AST · строки 604–621

```
606 Операция — typedef TPyPtr<FPyWrapperEnumIterator> FPyWrapperEnumIteratorPtr;
608 Объявляет — FPyWrapperEnumArrayView EnumEntriesArray;
609 Если (const FPyWrapperEnumMetaData* EnumMetaData = FPyWrapperEnumMetaData::GetMetaData(InSelf))
611   Записывает в EnumEntriesArray значение EnumMetaData->EnumEntries
614 Объявляет — FPyWrapperEnumIteratorPtr NewIter = FPyWrapperEnumIteratorPtr::StealReference(FPyWrapperEnumIterator::New(&PyWrapperEnumIteratorType));
615 Если (FPyWrapperEnumIterator::Init(NewIter, EnumEntriesArray) != 0)
617   Возвращает nullptr
620 Возвращает (PyObject*)NewIter.Release()
```

<a id="sym-316261"></a>

## InitializePyWrapperEnumMetaclassType::FSequenceFuncs::Len

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperEnum.cpp, строка 626 · function

```
Py_ssize_t InitializePyWrapperEnumMetaclassType::FSequenceFuncs::Len(PyTypeObject * InSelf)
```

AST · строки 626–633

```
628 Если (const FPyWrapperEnumMetaData* EnumMetaData = FPyWrapperEnumMetaData::GetMetaData(InSelf))
630   Возвращает EnumMetaData->EnumEntries.Num()
632 Возвращает 0
```

<a id="sym-316262"></a>

## InitializePyWrapperEnumIteratorType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperEnum.cpp, строка 656 · function

```
PyTypeObject InitializePyWrapperEnumIteratorType()
```

AST с фрагментами · строки 656–720

```
658 Операция — struct FFuncs { static PyObject* New(PyTypeObject* InType, PyObject* InArgs, PyObject* InKwds) { return (PyObject*)FPyWrapperEnumIterator::New(InType); } static void Dealloc(FPyWrapperEnumIterator* InSelf) { FPyWrapperEnumIterator::Free(InSelf); } static int Init(FPyWrapperEnumIterator* InSelf, PyObject* InArgs, PyObject* InKwds) { PyObject* PyObj = nullptr; if (!PyArg_ParseTuple(InArgs, "O:call", &PyObj)) { return -1; } if (PyObject_IsInstance(PyObj, (PyObject*)&PyWrapperEnumType) != 1) { PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Cannot initialize '%s' with an instance of '%s'"), *PyUtil::GetFriendlyTypename(InSelf), *PyUtil::GetFriendlyTypename(PyObj))); return -1; } FPyWrapperEnumArrayView EnumEntriesArray; if (const FPyWrapperEnumMetaData* EnumMetaData = FPyWrapperEnumMetaData::GetMetaData((FPyWrapperEnum*)PyObj)) { EnumEntriesArray = EnumMetaData->EnumEntries; } return FPyWrapperEnumIterator::Init(InSelf, EnumEntriesArray); } static FPyWrapperEnumIterator* GetIter(FPyWrapperEnumIterator* InSelf) { return FPyWrapperEnumIterator::GetIter(InSelf); } static PyObject* IterNext(FPyWrapperEnumIterator* InSelf) { return FPyWrapperEnumIterator::IterNext(InSelf); } }
704 Объявляет — PyTypeObject PyType = { PyVarObject_HEAD_INIT(nullptr, 0) "_EnumIterator", /* tp_name */ sizeof(FPyWrapperEnumIterator), /* tp_basicsize */ };
710 Записывает в PyType.tp_new значение (newfunc)&FFuncs::New
711 Записывает в PyType.tp_dealloc значение (destructor)&FFuncs::Dealloc
712 Записывает в PyType.tp_init значение (initproc)&FFuncs::Init
713 Записывает в PyType.tp_iter значение (getiterfunc)&FFuncs::GetIter
714 Записывает в PyType.tp_iternext значение (iternextfunc)&FFuncs::IterNext
716 Записывает в PyType.tp_flags значение Py_TPFLAGS_DEFAULT
717 Записывает в PyType.tp_doc значение "Type for all Unreal exposed enum iterators"
719 Возвращает PyType
```

<a id="sym-316263"></a>

## InitializePyWrapperEnumIteratorType::FFuncs::New

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperEnum.cpp, строка 660 · function

```
PyObject * InitializePyWrapperEnumIteratorType::FFuncs::New(PyTypeObject * InType,PyObject * InArgs,PyObject * InKwds)
```

AST · строки 660–663

```
662 Возвращает (PyObject*)FPyWrapperEnumIterator::New(InType)
```

<a id="sym-316264"></a>

## InitializePyWrapperEnumIteratorType::FFuncs::Dealloc

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperEnum.cpp, строка 665 · function

```
void InitializePyWrapperEnumIteratorType::FFuncs::Dealloc(FPyWrapperEnumIterator * InSelf)
```

Передаёт управление FPyWrapperEnumIterator::Free с аргументами InSelf. Сам вызов записан как отдельная инструкция.

AST · строки 665–668

```
667 Вызывает FPyWrapperEnumIterator::Free(InSelf)
```

<a id="sym-316265"></a>

## InitializePyWrapperEnumIteratorType::FFuncs::Init

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperEnum.cpp, строка 670 · function

```
int InitializePyWrapperEnumIteratorType::FFuncs::Init(FPyWrapperEnumIterator * InSelf,PyObject * InArgs,PyObject * InKwds)
```

AST · строки 670–691

```
672 Объявляет — PyObject* PyObj = nullptr;
673 Если (!PyArg_ParseTuple(InArgs, "O:call", &PyObj))
675   Возвращает -1
678 Если (PyObject_IsInstance(PyObj, (PyObject*)&PyWrapperEnumType) != 1)
680   Вызывает PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Cannot initialize '%s' with an instance of '%s'"), *PyUtil::GetFriendlyTypename(InSelf), *PyUtil::GetFriendlyTypename(PyObj)))
681   Возвращает -1
684 Объявляет — FPyWrapperEnumArrayView EnumEntriesArray;
685 Если (const FPyWrapperEnumMetaData* EnumMetaData = FPyWrapperEnumMetaData::GetMetaData((FPyWrapperEnum*)PyObj))
687   Записывает в EnumEntriesArray значение EnumMetaData->EnumEntries
690 Возвращает FPyWrapperEnumIterator::Init(InSelf, EnumEntriesArray)
```

<a id="sym-316266"></a>

## InitializePyWrapperEnumIteratorType::FFuncs::GetIter

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperEnum.cpp, строка 693 · function

```
FPyWrapperEnumIterator * InitializePyWrapperEnumIteratorType::FFuncs::GetIter(FPyWrapperEnumIterator * InSelf)
```

Возвращает результат FPyWrapperEnumIterator::GetIter с аргументами InSelf. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 693–696

```
695 Возвращает FPyWrapperEnumIterator::GetIter(InSelf)
```

<a id="sym-316267"></a>

## InitializePyWrapperEnumIteratorType::FFuncs::IterNext

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperEnum.cpp, строка 698 · function

```
PyObject * InitializePyWrapperEnumIteratorType::FFuncs::IterNext(FPyWrapperEnumIterator * InSelf)
```

Возвращает результат FPyWrapperEnumIterator::IterNext с аргументами InSelf. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 698–701

```
700 Возвращает FPyWrapperEnumIterator::IterNext(InSelf)
```

<a id="sym-316268"></a>

## FPyWrapperEnumMetaData::FPyWrapperEnumMetaData

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperEnum.cpp, строка 727 · function

```
FPyWrapperEnumMetaData::FPyWrapperEnumMetaData()
```

AST · строки 727–731

```
728 Инициализирует — : Enum(nullptr) , bFinalized(false)
730 Пустое тело функции.
```

<a id="sym-316269"></a>

## FPyWrapperEnumMetaData::GetEnum

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperEnum.cpp, строка 733 · function

```
UEnum * FPyWrapperEnumMetaData::GetEnum(PyTypeObject * PyType)
```

AST · строки 733–737

```
735 Объявляет — FPyWrapperEnumMetaData* PyWrapperMetaData = FPyWrapperEnumMetaData::GetMetaData(PyType);
736 Возвращает PyWrapperMetaData ? PyWrapperMetaData->Enum : nullptr
```

<a id="sym-316270"></a>

## FPyWrapperEnumMetaData::GetEnum

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperEnum.cpp, строка 739 · function

```
UEnum * FPyWrapperEnumMetaData::GetEnum(FPyWrapperEnum * Instance)
```

AST · строки 739–742

```
741 Возвращает GetEnum(Py_TYPE(Instance))
```

<a id="sym-316271"></a>

## FPyWrapperEnumMetaData::IsEnumDeprecated

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperEnum.cpp, строка 744 · function

```
bool FPyWrapperEnumMetaData::IsEnumDeprecated(PyTypeObject * PyType,FString * OutDeprecationMessage)
```

AST · строки 744–759

```
746 Если (FPyWrapperEnumMetaData* PyWrapperMetaData = FPyWrapperEnumMetaData::GetMetaData(PyType))
748   Если (PyWrapperMetaData->DeprecationMessage.IsSet())
750     Если (OutDeprecationMessage)
752       Записывает в *OutDeprecationMessage значение PyWrapperMetaData->DeprecationMessage.GetValue()
754     Возвращает true
758 Возвращает false
```

<a id="sym-316272"></a>

## FPyWrapperEnumMetaData::IsEnumDeprecated

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperEnum.cpp, строка 761 · function

```
bool FPyWrapperEnumMetaData::IsEnumDeprecated(FPyWrapperEnum * Instance,FString * OutDeprecationMessage)
```

AST · строки 761–764

```
763 Возвращает IsEnumDeprecated(Py_TYPE(Instance), OutDeprecationMessage)
```

<a id="sym-316273"></a>

## FPyWrapperEnumMetaData::IsEnumFinalized

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperEnum.cpp, строка 766 · function

```
bool FPyWrapperEnumMetaData::IsEnumFinalized(PyTypeObject * PyType)
```

AST · строки 766–774

```
768 Если (FPyWrapperEnumMetaData* PyWrapperMetaData = FPyWrapperEnumMetaData::GetMetaData(PyType))
770   Возвращает PyWrapperMetaData->bFinalized
773 Возвращает false
```

<a id="sym-316274"></a>

## FPyWrapperEnumMetaData::IsEnumFinalized

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperEnum.cpp, строка 776 · function

```
bool FPyWrapperEnumMetaData::IsEnumFinalized(FPyWrapperEnum * Instance)
```

AST · строки 776–779

```
778 Возвращает IsEnumFinalized(Py_TYPE(Instance))
```

<a id="sym-316275"></a>

## FPyWrapperEnumMetaData::AddTypeReferencedObjects

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperEnum.cpp, строка 781 · function

```
void FPyWrapperEnumMetaData::AddTypeReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами Enum. Сам вызов записан как отдельная инструкция.

AST · строки 781–784

```
783 Вызывает Collector.AddReferencedObject(Enum)
```

<a id="sym-316276"></a>

## FPythonGeneratedEnumBuilder::FPythonGeneratedEnumBuilder

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperEnum.cpp, строка 789 · function

```
FPythonGeneratedEnumBuilder::FPythonGeneratedEnumBuilder(PyTypeObject * InPyType)
```

AST · строки 789–814

```
790 Инициализирует — : EnumName() , PyType(InPyType) , NewEnum(nullptr)
794 Объявляет — UObject* EnumOuter = nullptr;
795 Вызывает PyUtil::GetGeneratedTypeOuterAndName(PyType, EnumOuter, EnumName)
797 Объявляет — UObjectRedirector* EnumRedirector = CreatePythonTypeLegacyRedirector(PyUtil::GetCleanTypename(InPyType), FTopLevelAssetPath(EnumOuter->GetFName(), *EnumName));
800 Записывает в NewEnum значение FindObject<UPythonGeneratedEnum>(EnumOuter, *EnumName)
801 Если (!NewEnum)
803   Записывает в NewEnum значение NewObject<UPythonGeneratedEnum>(EnumOuter, *EnumName, RF_Public | RF_Transient)
804   Вызывает NewEnum->SetMetaData(TEXT("DisplayName"), *PyUtil::GetGeneratedTypeDisplayName(PyType))
805   Вызывает NewEnum->SetMetaData(TEXT("BlueprintType"), TEXT("true"))
807 Вызывает NewEnum->EnumValueDefs.Reset()
809 Записывает в NewEnum->EnumRedirector значение EnumRedirector
810 Если (NewEnum->EnumRedirector)
812   Записывает в NewEnum->EnumRedirector->DestinationObject значение NewEnum
```

<a id="sym-316277"></a>

## FPythonGeneratedEnumBuilder::~FPythonGeneratedEnumBuilder

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperEnum.cpp, строка 816 · function

```
FPythonGeneratedEnumBuilder::~FPythonGeneratedEnumBuilder()
```

AST с фрагментами · строки 816–828

```
819 Если (NewEnum)
821   Вызывает NewEnum->ClearFlags(RF_Public | RF_Standalone)
822   Записывает в NewEnum значение nullptr
824   Объявляет — Py_BEGIN_ALLOW_THREADS CollectGarbage(GARBAGE_COLLECTION_KEEPFLAGS);
826   Операция — Py_END_ALLOW_THREADS
```

<a id="sym-316278"></a>

## FPythonGeneratedEnumBuilder::Finalize

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperEnum.cpp, строка 830 · function

```
UPythonGeneratedEnum * FPythonGeneratedEnumBuilder::Finalize(const TArray<FPyUValueDef * > & InPyValueDefs)
```

AST · строки 830–857

```
833 Если (!RegisterDescriptors(InPyValueDefs))
835   Возвращает nullptr
839 Вызывает PyType_Modified(PyType)
842 Вызывает NewEnum->Bind()
845 Записывает в NewEnum->PyMetaData.Enum значение NewEnum
846 Записывает в NewEnum->PyMetaData.bFinalized значение true
847 Вызывает FPyWrapperEnumMetaData::SetMetaData(PyType, &NewEnum->PyMetaData)
850 Записывает в NewEnum->PyType значение FPyTypeObjectPtr::NewReference(PyType)
851 Вызывает FPyWrapperTypeRegistry::Get().RegisterWrappedEnumType(NewEnum, PyType, false)
854 Объявляет — UPythonGeneratedEnum* FinalizedEnum = NewEnum;
855 Записывает в NewEnum значение nullptr
856 Возвращает FinalizedEnum
```

<a id="sym-316279"></a>

## FPythonGeneratedEnumBuilder::CreateValueFromDefinition

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperEnum.cpp, строка 859 · function

```
bool FPythonGeneratedEnumBuilder::CreateValueFromDefinition(const FString & InFieldName,FPyUValueDef * InPyValueDef)
```

AST · строки 859–875

```
861 Объявляет — int64 EnumValue = 0;
862 Если (!PyConversion::Nativize(InPyValueDef->Value, EnumValue))
864   Вызывает PyUtil::SetPythonError(PyExc_TypeError, PyType, *FString::Printf(TEXT("Failed to convert enum value for '%s'"), *InFieldName))
865   Возвращает false
869 Объявляет — UPythonGeneratedEnum::FEnumValueDef& EnumValueDef = *NewEnum->EnumValueDefs.Add_GetRef(MakeShared<UPythonGeneratedEnum::FEnumValueDef>());
870 Записывает в EnumValueDef.PyIndex значение NewEnum->EnumValueDefs.Num() - 1
871 Записывает в EnumValueDef.Value значение EnumValue
872 Записывает в EnumValueDef.Name значение InFieldName
874 Возвращает true
```

<a id="sym-316280"></a>

## FPythonGeneratedEnumBuilder::RegisterDescriptors

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperEnum.cpp, строка 878 · function

```
bool FPythonGeneratedEnumBuilder::RegisterDescriptors(const TArray<FPyUValueDef * > & InPyValueDefs)
```

AST · строки 878–925

```
881 Вызывает NewEnum->EnumValueDefs.Sort([](const TSharedPtr<UPythonGeneratedEnum::FEnumValueDef>& EnumValueDefOne, const TSharedPtr<UPythonGeneratedEnum::FEnumValueDef>& EnumValueDefTwo) { return EnumValueDefOne->Value < EnumValueDefTwo->Value; })
887 Вызывает check(InPyValueDefs.Num() == NewEnum->EnumValueDefs.Num())
889 Объявляет — TArray<TPair<FName, int64>> ValueNames;
890 Перебор — for (const TSharedPtr<UPythonGeneratedEnum::FEnumValueDef>& EnumValueDef : NewEnum->EnumValueDefs)
892   Объявляет — const FString NamespacedValueName = FString::Printf(TEXT("%s::%s"), *EnumName, *EnumValueDef->Name);
893   Вызывает ValueNames.Emplace(MakeTuple(FName(*NamespacedValueName), EnumValueDef->Value))
895 Если (!NewEnum->SetEnums(ValueNames, UEnum::ECppForm::Namespaced, UEnum::EUnderlyingType::uint8, EEnumFlags::None, UEnum::EAddMaxKeyIfMissing::Yes))
897   Вызывает PyUtil::SetPythonError(PyExc_Exception, PyType, TEXT("Failed to set enum values"))
898   Возвращает false
903 Цикл — for (int32 EnumValueIndex = 0; EnumValueIndex < NewEnum->EnumValueDefs.Num(); ++EnumValueIndex)
905   Объявляет — TSharedPtr<UPythonGeneratedEnum::FEnumValueDef>& EnumValueDef = NewEnum->EnumValueDefs[EnumValueIndex];
906   Вызывает FPyUValueDef::ApplyMetaData(InPyValueDefs[EnumValueDef->PyIndex], [this, EnumValueIndex](const FString& InMetaDataKey, const FString& InMetaDataValue) { NewEnum->SetMetaData(*InMetaDataKey, *InMetaDataValue, EnumValueIndex); })
910   Записывает в NewEnum->EnumValueDefs[EnumValueIndex]->DocString значение PyGenUtil::GetEnumEntryTooltip(NewEnum, EnumValueIndex)
915 Перебор — for (const TSharedPtr<UPythonGeneratedEnum::FEnumValueDef>& EnumValueDef : NewEnum->EnumValueDefs)
917   Объявляет — FPyWrapperEnum* PyEnumEntry = FPyWrapperEnum::AddEnumEntry(PyType, EnumValueDef->Value, TCHAR_TO_UTF8(*EnumValueDef->Name), TCHAR_TO_UTF8(*EnumValueDef->DocString));
918   Если (PyEnumEntry)
920     Вызывает NewEnum->PyMetaData.EnumEntries.Add(PyEnumEntry)
924 Возвращает true
```

<a id="sym-316281"></a>

## FPythonGeneratedEnumBuilder::RegisterDescriptors::__anon22eb31d70102

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperEnum.cpp, строка 882 · function

```
FPythonGeneratedEnumBuilder::RegisterDescriptors::__anon22eb31d70102(const TSharedPtr<UPythonGeneratedEnum::FEnumValueDef>& EnumValueDefOne, const TSharedPtr<UPythonGeneratedEnum::FEnumValueDef>& EnumValueDefTwo)
```

Лямбда AST · строки 882–884

```
881 Захват лямбды — []
883 Возвращает EnumValueDefOne->Value < EnumValueDefTwo->Value
```

<a id="sym-316282"></a>

## FPythonGeneratedEnumBuilder::RegisterDescriptors::__anon22eb31d70202

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperEnum.cpp, строка 907 · function

```
FPythonGeneratedEnumBuilder::RegisterDescriptors::__anon22eb31d70202(const FString& InMetaDataKey, const FString& InMetaDataValue)
```

Лямбда AST · строки 907–909

```
906 Захват лямбды — [this, EnumValueIndex]
908 Вызывает NewEnum->SetMetaData(*InMetaDataKey, *InMetaDataValue, EnumValueIndex)
```

<a id="sym-316283"></a>

## UPythonGeneratedEnum::AddReferencedObjects

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperEnum.cpp, строка 932 · function

```
void UPythonGeneratedEnum::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

AST · строки 932–938

```
934 Вызывает Super::AddReferencedObjects(InThis, Collector)
936 Объявляет — UPythonGeneratedEnum* This = CastChecked<UPythonGeneratedEnum>(InThis);
937 Вызывает Collector.AddReferencedObject(This->EnumRedirector, This)
```

<a id="sym-316284"></a>

## UPythonGeneratedEnum::BeginDestroy

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperEnum.cpp, строка 940 · function

```
void UPythonGeneratedEnum::BeginDestroy()
```

AST · строки 940–944

```
942 Вызывает ReleasePythonResources()
943 Вызывает Super::BeginDestroy()
```

<a id="sym-316285"></a>

## UPythonGeneratedEnum::ReleasePythonResources

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperEnum.cpp, строка 946 · function

```
void UPythonGeneratedEnum::ReleasePythonResources()
```

AST · строки 946–964

```
949 Если (Py_IsInitialized())
951   Объявляет — FPyScopedGIL GIL;
952   Вызывает UnregisterGeneratedType()
953   Вызывает FPyWrapperEnumMetaData::SetMetaData(PyType.Get(), nullptr)
954   Вызывает PyType.Reset()
956 Иначе
959   Вызывает PyType.Release()
962 Вызывает EnumValueDefs.Reset()
963 Записывает в PyMetaData значение FPyWrapperEnumMetaData()
```

<a id="sym-316286"></a>

## UPythonGeneratedEnum::UnregisterGeneratedType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperEnum.cpp, строка 966 · function

```
void UPythonGeneratedEnum::UnregisterGeneratedType()
```

AST · строки 966–972

```
968 Если (PyType)
970   Вызывает FPyWrapperTypeRegistry::Get().UnregisterWrappedEnumType(this, PyType, false)
```

<a id="sym-316287"></a>

## UPythonGeneratedEnum::GenerateEnum

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperEnum.cpp, строка 974 · function

```
UPythonGeneratedEnum * UPythonGeneratedEnum::GenerateEnum(PyTypeObject * InPyType)
```

AST · строки 974–1018

```
977 Объявляет — FPythonGeneratedEnumBuilder PythonEnumBuilder(InPyType);
980 Объявляет — TArray<FPyUValueDef*> PyValueDefs;
982 Объявляет — PyObject* FieldKey = nullptr;
983 Объявляет — PyObject* FieldValue = nullptr;
984 Объявляет — Py_ssize_t FieldIndex = 0;
985 Цикл с условием — while (PyDict_Next(InPyType->tp_dict, &FieldIndex, &FieldKey, &FieldValue))
987   Объявляет — const FString FieldName = PyUtil::PyObjectToUEString(FieldKey);
989   Если (PyObject_IsInstance(FieldValue, (PyObject*)&PyUValueDefType) == 1)
991     Объявляет — FPyUValueDef* PyValueDef = (FPyUValueDef*)FieldValue;
992     Вызывает PyValueDefs.Add(PyValueDef)
994     Если (!PythonEnumBuilder.CreateValueFromDefinition(FieldName, PyValueDef))
996       Возвращает nullptr
1000   Если (PyObject_IsInstance(FieldValue, (PyObject*)&PyFPropertyDefType) == 1)
1003     Вызывает PyUtil::SetPythonError(PyExc_Exception, InPyType, TEXT("Enums do not support properties"))
1004     Возвращает nullptr
1007   Если (PyObject_IsInstance(FieldValue, (PyObject*)&PyUFunctionDefType) == 1)
1010     Вызывает PyUtil::SetPythonError(PyExc_Exception, InPyType, TEXT("Enums do not support methods"))
1011     Возвращает nullptr
1017 Возвращает PythonEnumBuilder.Finalize(PyValueDefs)
```

<a id="sym-316288"></a>

## InitializePyWrapperEnum

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperEnum.h, строка 20 · prototype

```
void InitializePyWrapperEnum(PyGenUtil::FNativePythonModule & ModuleInfo)
```

[Разбор связанной реализации](symbols-0317.md#sym-316229)

Комментарий исходника

```
Initialize the PyWrapperEnum types and add them to the given Python module
```

<a id="sym-316289"></a>

## FPyWrapperEnum::New

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperEnum.h, строка 32 · prototype

```
FPyWrapperEnum * FPyWrapperEnum::New(PyTypeObject * InType)
```

[Разбор связанной реализации](symbols-0317.md#sym-316230)

Комментарий исходника

```
New this wrapper instance (called via tp_new for Python, or directly in C++)
```

<a id="sym-316290"></a>

## FPyWrapperEnum::Free

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperEnum.h, строка 35 · prototype

```
void FPyWrapperEnum::Free(FPyWrapperEnum * InSelf)
```

[Разбор связанной реализации](symbols-0317.md#sym-316231)

Комментарий исходника

```
Free this wrapper instance (called via tp_dealloc for Python)
```

<a id="sym-316291"></a>

## FPyWrapperEnum::Init

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperEnum.h, строка 38 · prototype

```
int FPyWrapperEnum::Init(FPyWrapperEnum * InSelf)
```

[Разбор связанной реализации](symbols-0317.md#sym-316232)

Комментарий исходника

```
Initialize this wrapper instance (called via tp_init for Python, or directly in C++)
```

<a id="sym-316292"></a>

## FPyWrapperEnum::Init

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperEnum.h, строка 41 · prototype

```
int FPyWrapperEnum::Init(FPyWrapperEnum * InSelf,const int64 InEnumEntryValue,const char * InEnumEntryName)
```

[Разбор связанной реализации](symbols-0317.md#sym-316233)

Комментарий исходника

```
Initialize this wrapper instance (called directly in C++)
```

<a id="sym-316293"></a>

## FPyWrapperEnum::Deinit

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperEnum.h, строка 44 · prototype

```
void FPyWrapperEnum::Deinit(FPyWrapperEnum * InSelf)
```

[Разбор связанной реализации](symbols-0317.md#sym-316234)

Комментарий исходника

```
Deinitialize this wrapper instance (called via Init and Free to restore the instance to its New state)
```

<a id="sym-316294"></a>

## FPyWrapperEnum::ValidateInternalState

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperEnum.h, строка 47 · prototype

```
bool FPyWrapperEnum::ValidateInternalState(FPyWrapperEnum * InSelf)
```

[Разбор связанной реализации](symbols-0317.md#sym-316235)

Комментарий исходника

```
Called to validate the internal state of this wrapper instance prior to operating on it (should be called by all functions that expect to operate on an initialized type; will set an error state on failure)
```

<a id="sym-316295"></a>

## FPyWrapperEnum::CastPyObject

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperEnum.h, строка 50 · prototype

```
FPyWrapperEnum * FPyWrapperEnum::CastPyObject(PyObject * InPyObject,FPyConversionResult * OutCastResult=nullptr)
```

[Разбор связанной реализации](symbols-0317.md#sym-316236)

Комментарий исходника

```
Cast the given Python object to this wrapped type (returns a new reference)
```

<a id="sym-316296"></a>

## FPyWrapperEnum::CastPyObject

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperEnum.h, строка 53 · prototype

```
FPyWrapperEnum * FPyWrapperEnum::CastPyObject(PyObject * InPyObject,PyTypeObject * InType,FPyConversionResult * OutCastResult=nullptr)
```

[Разбор связанной реализации](symbols-0317.md#sym-316237)

Комментарий исходника

```
Cast the given Python object to this wrapped type, or attempt to convert the type into a new wrapped instance (returns a new reference)
```

<a id="sym-316297"></a>

## FPyWrapperEnum::GetEnumEntryName

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperEnum.h, строка 56 · prototype

```
FString FPyWrapperEnum::GetEnumEntryName(FPyWrapperEnum * InSelf)
```

[Разбор связанной реализации](symbols-0317.md#sym-316238)

Комментарий исходника

```
Get the name of the enum entry as a string
```

<a id="sym-316298"></a>

## FPyWrapperEnum::GetEnumEntryValue

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperEnum.h, строка 59 · prototype

```
int64 FPyWrapperEnum::GetEnumEntryValue(FPyWrapperEnum * InSelf)
```

[Разбор связанной реализации](symbols-0317.md#sym-316239)

Комментарий исходника

```
Get the value of the enum entry as an int
```

<a id="sym-316299"></a>

## FPyWrapperEnum::AddEnumEntry

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperEnum.h, строка 62 · prototype

```
FPyWrapperEnum * FPyWrapperEnum::AddEnumEntry(PyTypeObject * InType,const int64 InEnumEntryValue,const char * InEnumEntryName,const char * InEnumEntryDoc)
```

[Разбор связанной реализации](symbols-0317.md#sym-316240)

Комментарий исходника

```
Add the given enum entry on the given enum type (returns borrowed reference)
```

<a id="sym-316300"></a>

## FPyWrapperEnum::AddDeprecatedEnumEntry

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperEnum.h, строка 65 · prototype

```
FPyWrapperEnum * FPyWrapperEnum::AddDeprecatedEnumEntry(PyTypeObject * InType,FPyWrapperEnum * InEnumEntry,const char * InEnumEntryName,const char * InEnumEntryDoc)
```

[Разбор связанной реализации](symbols-0317.md#sym-316241)

Комментарий исходника

```
Add the given deprecated enum entry on the given enum type (returns borrowed reference)
```

<a id="sym-316301"></a>

## FPyWrapperEnumMetaData::FPyWrapperEnumMetaData

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperEnum.h, строка 73 · prototype

```
FPyWrapperEnumMetaData,FGuid (0x1D69987C,0x2F624403,0x8379FCB5,0xF896B595) FPyWrapperEnumMetaData::FPyWrapperEnumMetaData()
```

Реализация для этой записи пока не установлена.

<a id="sym-316302"></a>

## FPyWrapperEnumMetaData::GetEnum

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperEnum.h, строка 76 · prototype

```
UEnum * FPyWrapperEnumMetaData::GetEnum(PyTypeObject * PyType)
```

[Разбор связанной реализации](symbols-0317.md#sym-316269)

Комментарий исходника

```
Get the UEnum from the given type
```

<a id="sym-316303"></a>

## FPyWrapperEnumMetaData::GetEnum

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperEnum.h, строка 79 · prototype

```
UEnum * FPyWrapperEnumMetaData::GetEnum(FPyWrapperEnum * Instance)
```

[Разбор связанной реализации](symbols-0317.md#sym-316270)

Комментарий исходника

```
Get the UEnum from the type of the given instance
```

<a id="sym-316304"></a>

## FPyWrapperEnumMetaData::IsEnumDeprecated

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperEnum.h, строка 82 · prototype

```
bool FPyWrapperEnumMetaData::IsEnumDeprecated(PyTypeObject * PyType,FString * OutDeprecationMessage=nullptr)
```

[Разбор связанной реализации](symbols-0317.md#sym-316271)

Комментарий исходника

```
Check to see if the enum is deprecated, and optionally return its deprecation message
```

<a id="sym-316305"></a>

## FPyWrapperEnumMetaData::IsEnumDeprecated

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperEnum.h, строка 85 · prototype

```
bool FPyWrapperEnumMetaData::IsEnumDeprecated(FPyWrapperEnum * Instance,FString * OutDeprecationMessage=nullptr)
```

[Разбор связанной реализации](symbols-0317.md#sym-316272)

Комментарий исходника

```
Check to see if the enum is deprecated, and optionally return its deprecation message
```

<a id="sym-316306"></a>

## FPyWrapperEnumMetaData::IsEnumFinalized

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperEnum.h, строка 88 · prototype

```
bool FPyWrapperEnumMetaData::IsEnumFinalized(PyTypeObject * PyType)
```

[Разбор связанной реализации](symbols-0317.md#sym-316273)

Комментарий исходника

```
Check to see if the enum is finalized
```

<a id="sym-316307"></a>

## FPyWrapperEnumMetaData::IsEnumFinalized

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperEnum.h, строка 91 · prototype

```
bool FPyWrapperEnumMetaData::IsEnumFinalized(FPyWrapperEnum * Instance)
```

[Разбор связанной реализации](symbols-0317.md#sym-316274)

Комментарий исходника

```
Check to see if the enum is finalized
```

<a id="sym-316308"></a>

## FPyWrapperEnumMetaData::AddTypeReferencedObjects

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperEnum.h, строка 94 · prototype

```
void FPyWrapperEnumMetaData::AddTypeReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0317.md#sym-316275)

Комментарий исходника

```
Add object references from this type meta-data to the given collector
```

<a id="sym-316309"></a>

## FPyWrapperEnumMetaData::GetMetaType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperEnum.h, строка 97 · function

```
const UField * FPyWrapperEnumMetaData::GetMetaType() const
```

AST · строки 97–100

```
99 Возвращает Enum
```

<a id="sym-316310"></a>

## UPythonGeneratedEnum::AddReferencedObjects

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperEnum.h, строка 129 · prototype

```
void UPythonGeneratedEnum::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0317.md#sym-316283)

Комментарий исходника

```
~ UObject interface
```

<a id="sym-316311"></a>

## UPythonGeneratedEnum::BeginDestroy

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperEnum.h, строка 130 · prototype

```
void UPythonGeneratedEnum::BeginDestroy()
```

[Разбор связанной реализации](symbols-0317.md#sym-316284)

<a id="sym-316312"></a>

## UPythonGeneratedEnum::IsAsset

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperEnum.h, строка 131 · function

```
bool UPythonGeneratedEnum::IsAsset() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 131–134

```
133 Возвращает false
```

<a id="sym-316313"></a>

## UPythonGeneratedEnum::ReleasePythonResources

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperEnum.h, строка 137 · prototype

```
void UPythonGeneratedEnum::ReleasePythonResources()
```

[Разбор связанной реализации](symbols-0317.md#sym-316285)

Комментарий исходника

```
~ IPythonResourceOwner interface
```

<a id="sym-316314"></a>

## UPythonGeneratedEnum::UnregisterGeneratedType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperEnum.h, строка 140 · prototype

```
void UPythonGeneratedEnum::UnregisterGeneratedType()
```

[Разбор связанной реализации](symbols-0317.md#sym-316286)

Комментарий исходника

```
Unregister this type from FPyWrapperTypeRegistry
```

<a id="sym-316315"></a>

## UPythonGeneratedEnum::GenerateEnum

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperEnum.h, строка 143 · prototype

```
UPythonGeneratedEnum * UPythonGeneratedEnum::GenerateEnum(PyTypeObject * InPyType)
```

[Разбор связанной реализации](symbols-0317.md#sym-316287)

Комментарий исходника

```
Generate an Unreal enum from the given Python type
```

<a id="sym-316316"></a>

## InitializePyWrapperFieldPath

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperFieldPath.cpp, строка 13 · function

```
void InitializePyWrapperFieldPath(PyGenUtil::FNativePythonModule & ModuleInfo)
```

AST · строки 13–19

```
15 Если (PyType_Ready(&PyWrapperFieldPathType) == 0)
17   Вызывает ModuleInfo.AddType(&PyWrapperFieldPathType)
```

<a id="sym-316317"></a>

## FPyWrapperFieldPath::InitValue

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperFieldPath.cpp, строка 21 · function

```
void FPyWrapperFieldPath::InitValue(FPyWrapperFieldPath * InSelf,const FFieldPath & InValue)
```

AST · строки 21–25

```
23 Вызывает Super::InitValue(InSelf, InValue)
24 Вызывает FPyWrapperFieldPathFactory::Get().MapInstance(InSelf->Value, InSelf)
```

<a id="sym-316318"></a>

## FPyWrapperFieldPath::DeinitValue

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperFieldPath.cpp, строка 28 · function

```
void FPyWrapperFieldPath::DeinitValue(FPyWrapperFieldPath * InSelf)
```

AST · строки 28–32

```
30 Вызывает FPyWrapperFieldPathFactory::Get().UnmapInstance(InSelf->Value, Py_TYPE(InSelf))
31 Вызывает Super::DeinitValue(InSelf)
```

<a id="sym-316319"></a>

## FPyWrapperFieldPath::CastPyObject

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperFieldPath.cpp, строка 34 · function

```
FPyWrapperFieldPath * FPyWrapperFieldPath::CastPyObject(PyObject * InPyObject,FPyConversionResult * OutCastResult)
```

AST · строки 34–47

```
36 Вызывает SetOptionalPyConversionResult(FPyConversionResult::Failure(), OutCastResult)
38 Если (PyObject_IsInstance(InPyObject, (PyObject*)&PyWrapperFieldPathType) == 1)
40   Вызывает SetOptionalPyConversionResult(FPyConversionResult::Success(), OutCastResult)
42   Вызывает Py_INCREF(InPyObject)
43   Возвращает (FPyWrapperFieldPath*)InPyObject
46 Возвращает nullptr
```

<a id="sym-316320"></a>

## FPyWrapperFieldPath::CastPyObject

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperFieldPath.cpp, строка 49 · function

```
FPyWrapperFieldPath * FPyWrapperFieldPath::CastPyObject(PyObject * InPyObject,PyTypeObject * InType,FPyConversionResult * OutCastResult)
```

AST · строки 49–98

```
51 Вызывает SetOptionalPyConversionResult(FPyConversionResult::Failure(), OutCastResult)
53 Если (PyObject_IsInstance(InPyObject, (PyObject*)InType) == 1 && (InType == &PyWrapperFieldPathType || PyObject_IsInstance(InPyObject, (PyObject*)&PyWrapperFieldPathType) == 1))
55   Вызывает SetOptionalPyConversionResult(Py_TYPE(InPyObject) == InType ? FPyConversionResult::Success() : FPyConversionResult::SuccessWithCoercion(), OutCastResult)
57   Вызывает Py_INCREF(InPyObject)
58   Возвращает (FPyWrapperFieldPath*)InPyObject
62 Объявляет — FFieldPath InitValue;
63 Если (PyConversion::Nativize(InPyObject, InitValue, PyConversion::ESetErrorState::No))
65   Объявляет — FPyWrapperFieldPathPtr NewFiedPath = FPyWrapperFieldPathPtr::StealReference(FPyWrapperFieldPath::New(InType));
66   Если (NewFiedPath)
68     Если (FPyWrapperFieldPath::Init(NewFiedPath, InitValue) != 0)
70       Возвращает nullptr
73   Вызывает SetOptionalPyConversionResult(FPyConversionResult::SuccessWithCoercion(), OutCastResult)
74   Возвращает NewFiedPath.Release()
79 Объявляет — FString InitPath;
80 Если (PyConversion::Nativize(InPyObject, InitPath, PyConversion::ESetErrorState::No))
82   Объявляет — FPyWrapperFieldPathPtr NewFiedPath = FPyWrapperFieldPathPtr::StealReference(FPyWrapperFieldPath::New(InType));
83   Если (NewFiedPath)
85     Объявляет — FFieldPath InitValue;
86     Вызывает InitValue.Generate(*InitPath)
87     Если (FPyWrapperFieldPath::Init(NewFiedPath, InitValue) != 0)
89       Возвращает nullptr
92   Вызывает SetOptionalPyConversionResult(FPyConversionResult::SuccessWithCoercion(), OutCastResult)
93   Возвращает NewFiedPath.Release()
97 Возвращает nullptr
```

<a id="sym-316321"></a>

## InitializePyWrapperFieldPathType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperFieldPath.cpp, строка 100 · function

```
PyTypeObject InitializePyWrapperFieldPathType()
```

AST · строки 100–212

```
102 Операция — struct FFuncs { static int Init(FPyWrapperFieldPath* InSelf, PyObject* InArgs, PyObject* InKwds) { PyObject* PyObj = nullptr; if (!PyArg_ParseTuple(InArgs, "|O:call", &PyObj)) { return -1; } FFieldPath InitValue; FString StrValue; if (PyObj && PyConversion::Nativize(PyObj, StrValue, PyConversion::ESetErrorState::No)) // Init from a string. { InitValue.Generate(*StrValue); } else if (PyObj && !PyConversion::Nativize(PyObj, InitValue)) // Init from another FieldPath. { PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Failed to convert init argument '%s' to 'FieldPath'"), *PyUtil::GetFriendlyTypename(PyObj))); return -1; } // else: Default initialization. "f = unreal.FieldPath()". return FPyWrapperFieldPath::Init(InSelf, InitValue); } static PyObject* Str(FPyWrapperFieldPath* InSelf) { return PyUnicode_FromFormat(TCHAR_TO_UTF8(*InSelf->Value.ToString())); } static PyObject* Repr(FPyWrapperFieldPath* InSelf) { return PyUnicode_FromString(TCHAR_TO_UTF8(*FString::Printf(TEXT("FieldPath(\"%s\")"), *InSelf->Value.ToString()))); } static PyObject* RichCmp(FPyWrapperFieldPath* InSelf, PyObject* InOther, int InOp) { FFieldPath Other; if (!PyConversion::Nativize(InOther, Other, PyConversion::ESetErrorState::No)) { Py_INCREF(Py_NotImplemented); return Py_NotImplemented; } if (InOp != Py_EQ && InOp != Py_NE) { PyUtil::SetPythonError(PyExc_TypeError, InSelf, TEXT("Only == and != comparison is supported")); return nullptr; } bool bIdentical = InSelf->Value == Other; return PyBool_FromLong(InOp == Py_EQ ? bIdentical : !bIdentical); } static PyUtil::FPyHashType Hash(FPyWrapperFieldPath* InSelf) { uint32 FieldPathHash = GetTypeHash(InSelf->Value); return FieldPathHash != -1 ? FieldPathHash : 0; } }
164 Операция — struct FMethods { static PyObject* Cast(PyTypeObject* InType, PyObject* InArgs) { PyObject* PyObj = nullptr; if (PyArg_ParseTuple(InArgs, "O:call", &PyObj)) { PyObject* PyCastResult = (PyObject*)FPyWrapperFieldPath::CastPyObject(PyObj, InType); if (!PyCastResult) { PyUtil::SetPythonError(PyExc_TypeError, InType, *FString::Printf(TEXT("Cannot cast type '%s' to '%s'"), *PyUtil::GetFriendlyTypename(PyObj), *PyUtil::GetFriendlyTypename(InType))); } return PyCastResult; } return nullptr; } static PyObject* Copy(FPyWrapperFieldPath* InSelf) { return PyConversion::Pythonize(InSelf->Value); } static PyObject* IsValid(FPyWrapperFieldPath* InSelf) { return PyConversion::Pythonize(InSelf->Value.TryToResolvePath(nullptr) != nullptr); } }
193 Объявляет — static PyMethodDef PyMethods[] = { { "cast", PyCFunctionCast(&FMethods::Cast), METH_VARARGS | METH_CLASS, "cast(cls, obj: object) -> FieldPath -- cast the given object to this Unreal field path type" }, { "__copy__", PyCFunctionCast(&FMethods::Copy), METH_NOARGS, "__copy__(self) -> FieldPath -- copy this Unreal field path" }, { "copy", PyCFunctionCast(&FMethods::Copy), METH_NOARGS, "copy(self) -> FieldPath -- copy this Unreal field path" }, { "is_valid", PyCFunctionCast(&FMethods::IsValid), METH_NOARGS, "is_valid(self) -> bool -- whether this Unreal field path refers to an existing Unreal field" }, { nullptr, nullptr, 0, nullptr } };
201 Объявляет — PyTypeObject PyType = InitializePyWrapperBasicType<FPyWrapperFieldPath>("FieldPath", "Type for all Unreal exposed FieldPath instances");
203 Записывает в PyType.tp_init значение (initproc)&FFuncs::Init
204 Записывает в PyType.tp_str значение (reprfunc)&FFuncs::Str
205 Записывает в PyType.tp_repr значение (reprfunc)&FFuncs::Repr
206 Записывает в PyType.tp_richcompare значение (richcmpfunc)&FFuncs::RichCmp
207 Записывает в PyType.tp_hash значение (hashfunc)&FFuncs::Hash
209 Записывает в PyType.tp_methods значение PyMethods
211 Возвращает PyType
```

<a id="sym-316322"></a>

## InitializePyWrapperFieldPathType::FFuncs::Init

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperFieldPath.cpp, строка 104 · function

```
int InitializePyWrapperFieldPathType::FFuncs::Init(FPyWrapperFieldPath * InSelf,PyObject * InArgs,PyObject * InKwds)
```

AST · строки 104–126

```
106 Объявляет — PyObject* PyObj = nullptr;
107 Если (!PyArg_ParseTuple(InArgs, "|O:call", &PyObj))
109   Возвращает -1
112 Объявляет — FFieldPath InitValue;
113 Объявляет — FString StrValue;
114 Если (PyObj && PyConversion::Nativize(PyObj, StrValue, PyConversion::ESetErrorState::No))
116   Вызывает InitValue.Generate(*StrValue)
118 Иначе
118   Если (PyObj && !PyConversion::Nativize(PyObj, InitValue))
120     Вызывает PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Failed to convert init argument '%s' to 'FieldPath'"), *PyUtil::GetFriendlyTypename(PyObj)))
121     Возвращает -1
125 Возвращает FPyWrapperFieldPath::Init(InSelf, InitValue)
```

<a id="sym-316323"></a>

## InitializePyWrapperFieldPathType::FFuncs::Str

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperFieldPath.cpp, строка 128 · function

```
PyObject * InitializePyWrapperFieldPathType::FFuncs::Str(FPyWrapperFieldPath * InSelf)
```

AST · строки 128–131

```
130 Возвращает PyUnicode_FromFormat(TCHAR_TO_UTF8(*InSelf->Value.ToString()))
```

<a id="sym-316324"></a>

## InitializePyWrapperFieldPathType::FFuncs::Repr

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperFieldPath.cpp, строка 133 · function

```
PyObject * InitializePyWrapperFieldPathType::FFuncs::Repr(FPyWrapperFieldPath * InSelf)
```

AST · строки 133–136

```
135 Возвращает PyUnicode_FromString(TCHAR_TO_UTF8(*FString::Printf(TEXT("FieldPath(\"%s\")"), *InSelf->Value.ToString())))
```

<a id="sym-316325"></a>

## InitializePyWrapperFieldPathType::FFuncs::RichCmp

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperFieldPath.cpp, строка 138 · function

```
PyObject * InitializePyWrapperFieldPathType::FFuncs::RichCmp(FPyWrapperFieldPath * InSelf,PyObject * InOther,int InOp)
```

AST · строки 138–155

```
140 Объявляет — FFieldPath Other;
141 Если (!PyConversion::Nativize(InOther, Other, PyConversion::ESetErrorState::No))
143   Вызывает Py_INCREF(Py_NotImplemented)
144   Возвращает Py_NotImplemented
147 Если (InOp != Py_EQ && InOp != Py_NE)
149   Вызывает PyUtil::SetPythonError(PyExc_TypeError, InSelf, TEXT("Only == and != comparison is supported"))
150   Возвращает nullptr
153 Объявляет — bool bIdentical = InSelf->Value == Other;
154 Возвращает PyBool_FromLong(InOp == Py_EQ ? bIdentical : !bIdentical)
```

<a id="sym-316326"></a>

## InitializePyWrapperFieldPathType::FFuncs::Hash

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperFieldPath.cpp, строка 157 · function

```
PyUtil::FPyHashType InitializePyWrapperFieldPathType::FFuncs::Hash(FPyWrapperFieldPath * InSelf)
```

AST · строки 157–161

```
159 Объявляет — uint32 FieldPathHash = GetTypeHash(InSelf->Value);
160 Возвращает FieldPathHash != -1 ? FieldPathHash : 0
```

<a id="sym-316327"></a>

## InitializePyWrapperFieldPathType::FMethods::Cast

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperFieldPath.cpp, строка 166 · function

```
PyObject * InitializePyWrapperFieldPathType::FMethods::Cast(PyTypeObject * InType,PyObject * InArgs)
```

AST · строки 166–180

```
168 Объявляет — PyObject* PyObj = nullptr;
169 Если (PyArg_ParseTuple(InArgs, "O:call", &PyObj))
171   Объявляет — PyObject* PyCastResult = (PyObject*)FPyWrapperFieldPath::CastPyObject(PyObj, InType);
172   Если (!PyCastResult)
174     Вызывает PyUtil::SetPythonError(PyExc_TypeError, InType, *FString::Printf(TEXT("Cannot cast type '%s' to '%s'"), *PyUtil::GetFriendlyTypename(PyObj), *PyUtil::GetFriendlyTypename(InType)))
176   Возвращает PyCastResult
179 Возвращает nullptr
```

<a id="sym-316328"></a>

## InitializePyWrapperFieldPathType::FMethods::Copy

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperFieldPath.cpp, строка 182 · function

```
PyObject * InitializePyWrapperFieldPathType::FMethods::Copy(FPyWrapperFieldPath * InSelf)
```

Возвращает результат PyConversion::Pythonize с аргументами InSelf->Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 182–185

```
184 Возвращает PyConversion::Pythonize(InSelf->Value)
```

<a id="sym-316329"></a>

## InitializePyWrapperFieldPathType::FMethods::IsValid

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperFieldPath.cpp, строка 187 · function

```
PyObject * InitializePyWrapperFieldPathType::FMethods::IsValid(FPyWrapperFieldPath * InSelf)
```

AST · строки 187–190

```
189 Возвращает PyConversion::Pythonize(InSelf->Value.TryToResolvePath(nullptr) != nullptr)
```

<a id="sym-316330"></a>

## InitializePyWrapperFieldPath

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperFieldPath.h, строка 13 · prototype

```
void InitializePyWrapperFieldPath(PyGenUtil::FNativePythonModule & ModuleInfo)
```

[Разбор связанной реализации](symbols-0317.md#sym-316316)

Комментарий исходника

```
Initialize the PyWrapperFieldPath types and add them to the given Python module
```

<a id="sym-316331"></a>

## FPyWrapperFieldPath::CastPyObject

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperFieldPath.h, строка 21 · prototype

```
FPyWrapperFieldPath * FPyWrapperFieldPath::CastPyObject(PyObject * InPyObject,FPyConversionResult * OutCastResult=nullptr)
```

[Разбор связанной реализации](symbols-0317.md#sym-316319)

Комментарий исходника

```
Cast the given Python object to this wrapped type (returns a new reference)
```

<a id="sym-316332"></a>

## FPyWrapperFieldPath::CastPyObject

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperFieldPath.h, строка 24 · prototype

```
FPyWrapperFieldPath * FPyWrapperFieldPath::CastPyObject(PyObject * InPyObject,PyTypeObject * InType,FPyConversionResult * OutCastResult=nullptr)
```

[Разбор связанной реализации](symbols-0317.md#sym-316320)

Комментарий исходника

```
Cast the given Python object to this wrapped type, or attempt to convert the type into a new wrapped instance (returns a new reference)
```

<a id="sym-316333"></a>

## FPyWrapperFieldPath::InitValue

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperFieldPath.h, строка 27 · prototype

```
void FPyWrapperFieldPath::InitValue(FPyWrapperFieldPath * InSelf,const FFieldPath & InValue)
```

[Разбор связанной реализации](symbols-0317.md#sym-316317)

Комментарий исходника

```
Initialize the value of this wrapper instance (internal)
```

<a id="sym-316334"></a>

## FPyWrapperFieldPath::DeinitValue

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperFieldPath.h, строка 30 · prototype

```
void FPyWrapperFieldPath::DeinitValue(FPyWrapperFieldPath * InSelf)
```

[Разбор связанной реализации](symbols-0317.md#sym-316318)

Комментарий исходника

```
Deinitialize this wrapper instance (called via Init and Free to restore the instance to its New state)
```

<a id="sym-316335"></a>

## FPyWrapperFixedArrayIterator::New

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperFixedArray.cpp, строка 29 · function

```
FPyWrapperFixedArrayIterator * FPyWrapperFixedArrayIterator::New(PyTypeObject * InType)
```

AST · строки 29–38

```
31 Объявляет — FPyWrapperFixedArrayIterator* Self = (FPyWrapperFixedArrayIterator*)InType->tp_alloc(InType, 0);
32 Если (Self)
34   Записывает в Self->IterInstance значение nullptr
35   Записывает в Self->IterIndex значение 0
37 Возвращает Self
```

<a id="sym-316336"></a>

## FPyWrapperFixedArrayIterator::Free

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperFixedArray.cpp, строка 41 · function

```
void FPyWrapperFixedArrayIterator::Free(FPyWrapperFixedArrayIterator * InSelf)
```

AST · строки 41–45

```
43 Вызывает Deinit(InSelf)
44 Вызывает Py_TYPE(InSelf)->tp_free((PyObject*)InSelf)
```

<a id="sym-316337"></a>

## FPyWrapperFixedArrayIterator::Init

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperFixedArray.cpp, строка 48 · function

```
int FPyWrapperFixedArrayIterator::Init(FPyWrapperFixedArrayIterator * InSelf,FPyWrapperFixedArray * InInstance)
```

AST · строки 48–57

```
50 Вызывает Deinit(InSelf)
52 Вызывает Py_INCREF(InInstance)
53 Записывает в InSelf->IterInstance значение InInstance
54 Записывает в InSelf->IterIndex значение 0
56 Возвращает 0
```

<a id="sym-316338"></a>

## FPyWrapperFixedArrayIterator::Deinit

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperFixedArray.cpp, строка 60 · function

```
void FPyWrapperFixedArrayIterator::Deinit(FPyWrapperFixedArrayIterator * InSelf)
```

AST · строки 60–65

```
62 Вызывает Py_XDECREF(InSelf->IterInstance)
63 Записывает в InSelf->IterInstance значение nullptr
64 Записывает в InSelf->IterIndex значение 0
```

<a id="sym-316339"></a>

## FPyWrapperFixedArrayIterator::ValidateInternalState

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperFixedArray.cpp, строка 68 · function

```
bool FPyWrapperFixedArrayIterator::ValidateInternalState(FPyWrapperFixedArrayIterator * InSelf)
```

AST · строки 68–77

```
70 Если (!InSelf->IterInstance)
72   Вызывает PyUtil::SetPythonError(PyExc_Exception, Py_TYPE(InSelf), TEXT("Internal Error - IterInstance is null!"))
73   Возвращает false
76 Возвращает true
```

<a id="sym-316340"></a>

## FPyWrapperFixedArrayIterator::GetIter

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperFixedArray.cpp, строка 80 · function

```
FPyWrapperFixedArrayIterator * FPyWrapperFixedArrayIterator::GetIter(FPyWrapperFixedArrayIterator * InSelf)
```

AST · строки 80–84

```
82 Вызывает Py_INCREF(InSelf)
83 Возвращает InSelf
```

<a id="sym-316341"></a>

## FPyWrapperFixedArrayIterator::IterNext

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperFixedArray.cpp, строка 87 · function

```
PyObject * FPyWrapperFixedArrayIterator::IterNext(FPyWrapperFixedArrayIterator * InSelf)
```

AST · строки 87–101

```
89 Если (!ValidateInternalState(InSelf))
91   Возвращает nullptr
94 Если (InSelf->IterIndex < FPyWrapperFixedArray::Len(InSelf->IterInstance))
96   Возвращает FPyWrapperFixedArray::GetItem(InSelf->IterInstance, InSelf->IterIndex++)
99 Вызывает PyErr_SetObject(PyExc_StopIteration, Py_None)
100 Возвращает nullptr
```

<a id="sym-316342"></a>

## InitializePyWrapperFixedArray

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperFixedArray.cpp, строка 104 · function

```
void InitializePyWrapperFixedArray(PyGenUtil::FNativePythonModule & ModuleInfo)
```

AST · строки 104–114

```
106 Если (PyType_Ready(&PyWrapperFixedArrayType) == 0)
108   Объявляет — static FPyWrapperFixedArrayMetaData MetaData;
109   Вызывает FPyWrapperFixedArrayMetaData::SetMetaData(&PyWrapperFixedArrayType, &MetaData)
110   Вызывает ModuleInfo.AddType(&PyWrapperFixedArrayType)
113 Вызывает PyType_Ready(&PyWrapperFixedArrayIteratorType)
```

<a id="sym-316343"></a>

## FPyWrapperFixedArray::New

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperFixedArray.cpp, строка 116 · function

```
FPyWrapperFixedArray * FPyWrapperFixedArray::New(PyTypeObject * InType)
```

AST · строки 116–126

```
118 Объявляет — FPyWrapperFixedArray* Self = (FPyWrapperFixedArray*)FPyWrapperBase::New(InType);
119 Если (Self)
121   Операция — new(&Self->OwnerContext) FPyWrapperOwnerContext()
122   Операция — new(&Self->ArrayProp) PyUtil::FConstPropOnScope()
123   Записывает в Self->ArrayInstance значение nullptr
125 Возвращает Self
```

<a id="sym-316344"></a>

## FPyWrapperFixedArray::Free

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperFixedArray.cpp, строка 128 · function

```
void FPyWrapperFixedArray::Free(FPyWrapperFixedArray * InSelf)
```

AST · строки 128–135

```
130 Вызывает Deinit(InSelf)
132 Вызывает InSelf->OwnerContext.~FPyWrapperOwnerContext()
133 Вызывает InSelf->ArrayProp.~TPropOnScope()
134 Вызывает FPyWrapperBase::Free(InSelf)
```

<a id="sym-316345"></a>

## FPyWrapperFixedArray::Init

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperFixedArray.cpp, строка 137 · function

```
int FPyWrapperFixedArray::Init(FPyWrapperFixedArray * InSelf,const PyUtil::FPropertyDef & InPropDef,const int32 InLen)
```

AST · строки 137–162

```
139 Вызывает Deinit(InSelf)
141 Объявляет — const int BaseInit = FPyWrapperBase::Init(InSelf);
142 Если (BaseInit != 0)
144   Возвращает BaseInit
147 Объявляет — PyUtil::FConstPropOnScope ArrayProp = PyUtil::FConstPropOnScope::OwnedReference(PyUtil::CreateProperty(InPropDef, InLen));
148 Если (!ArrayProp)
150   Вызывает PyUtil::SetPythonError(PyExc_Exception, InSelf, TEXT("Array property was null during init"))
151   Возвращает -1
154 Объявляет — void* ArrayValue = FMemory::Malloc(ArrayProp->GetSize(), ArrayProp->GetMinAlignment());
155 Вызывает ArrayProp->InitializeValue(ArrayValue)
157 Записывает в InSelf->ArrayProp значение MoveTemp(ArrayProp)
158 Записывает в InSelf->ArrayInstance значение ArrayValue
160 Вызывает FPyWrapperFixedArrayFactory::Get().MapInstance(InSelf->ArrayInstance, InSelf)
161 Возвращает 0
```

<a id="sym-316346"></a>

## FPyWrapperFixedArray::Init

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperFixedArray.cpp, строка 164 · function

```
int FPyWrapperFixedArray::Init(FPyWrapperFixedArray * InSelf,const FPyWrapperOwnerContext & InOwnerContext,const FProperty * InProp,void * InValue,const EPyConversionMethod InConversionMethod)
```

AST · строки 164–218

```
166 Вызывает InOwnerContext.AssertValidConversionMethod(InConversionMethod)
168 Вызывает Deinit(InSelf)
170 Объявляет — const int BaseInit = FPyWrapperBase::Init(InSelf);
171 Если (BaseInit != 0)
173   Возвращает BaseInit
176 Вызывает check(InProp && InValue)
178 Объявляет — PyUtil::FConstPropOnScope PropToUse;
179 Объявляет — void* ArrayInstanceToUse = nullptr;
180 Выбор ветви — switch (InConversionMethod)
182   Ветка EPyConversionMethod::Copy
183   Ветка EPyConversionMethod::Steal
185     Записывает в PropToUse значение PyUtil::FConstPropOnScope::OwnedReference(PyUtil::CreateProperty(InProp))
186     Если (!PropToUse)
188       Вызывает PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Failed to create property from '%s' (%s)"), *InProp->GetName(), *InProp->GetClass()->GetName()))
189       Возвращает -1
192     Записывает в ArrayInstanceToUse значение FMemory::Malloc(PropToUse->GetSize(), PropToUse->GetMinAlignment())
193     Вызывает PropToUse->InitializeValue(ArrayInstanceToUse)
194     Вызывает PropToUse->CopyCompleteValue(ArrayInstanceToUse, InValue)
196     Выходит из ближайшего цикла или switch — break;
198   Ветка EPyConversionMethod::Reference
200     Записывает в PropToUse значение PyUtil::FConstPropOnScope::ExternalReference(InProp)
201     Записывает в ArrayInstanceToUse значение InValue
203     Выходит из ближайшего цикла или switch — break;
205   Ветка default
206     Вызывает checkf(false, TEXT("Unknown EPyConversionMethod"))
207     Выходит из ближайшего цикла или switch — break;
210 Вызывает check(PropToUse && ArrayInstanceToUse)
212 Записывает в InSelf->OwnerContext значение InOwnerContext
213 Записывает в InSelf->ArrayProp значение MoveTemp(PropToUse)
214 Записывает в InSelf->ArrayInstance значение ArrayInstanceToUse
216 Вызывает FPyWrapperFixedArrayFactory::Get().MapInstance(InSelf->ArrayInstance, InSelf)
217 Возвращает 0
```

<a id="sym-316347"></a>

## FPyWrapperFixedArray::Deinit

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperFixedArray.cpp, строка 220 · function

```
void FPyWrapperFixedArray::Deinit(FPyWrapperFixedArray * InSelf)
```

AST · строки 220–241

```
222 Если (InSelf->ArrayInstance)
224   Вызывает FPyWrapperFixedArrayFactory::Get().UnmapInstance(InSelf->ArrayInstance, Py_TYPE(InSelf))
227 Если (InSelf->OwnerContext.HasOwner())
229   Вызывает InSelf->OwnerContext.Reset()
231 Иначе
231   Если (InSelf->ArrayInstance)
233     Если (InSelf->ArrayProp)
235       Вызывает InSelf->ArrayProp->DestroyValue(InSelf->ArrayInstance)
237     Вызывает FMemory::Free(InSelf->ArrayInstance)
239 Вызывает InSelf->ArrayProp.Release()
240 Записывает в InSelf->ArrayInstance значение nullptr
```

<a id="sym-316348"></a>

## FPyWrapperFixedArray::ValidateInternalState

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperFixedArray.cpp, строка 243 · function

```
bool FPyWrapperFixedArray::ValidateInternalState(FPyWrapperFixedArray * InSelf)
```

AST · строки 243–258

```
245 Если (!InSelf->ArrayProp)
247   Вызывает PyUtil::SetPythonError(PyExc_Exception, Py_TYPE(InSelf), TEXT("Internal Error - ArrayProp is null!"))
248   Возвращает false
251 Если (!InSelf->ArrayInstance)
253   Вызывает PyUtil::SetPythonError(PyExc_Exception, Py_TYPE(InSelf), TEXT("Internal Error - ArrayInstance is null!"))
254   Возвращает false
257 Возвращает true
```

<a id="sym-316349"></a>

## FPyWrapperFixedArray::CastPyObject

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperFixedArray.cpp, строка 260 · function

```
FPyWrapperFixedArray * FPyWrapperFixedArray::CastPyObject(PyObject * InPyObject,FPyConversionResult * OutCastResult)
```

AST · строки 260–273

```
262 Вызывает SetOptionalPyConversionResult(FPyConversionResult::Failure(), OutCastResult)
264 Если (PyObject_IsInstance(InPyObject, (PyObject*)&PyWrapperFixedArrayType) == 1)
266   Вызывает SetOptionalPyConversionResult(FPyConversionResult::Success(), OutCastResult)
268   Вызывает Py_INCREF(InPyObject)
269   Возвращает (FPyWrapperFixedArray*)InPyObject
272 Возвращает nullptr
```

<a id="sym-316350"></a>

## FPyWrapperFixedArray::CastPyObject

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperFixedArray.cpp, строка 275 · function

```
FPyWrapperFixedArray * FPyWrapperFixedArray::CastPyObject(PyObject * InPyObject,PyTypeObject * InType,const PyUtil::FPropertyDef & InPropDef,FPyConversionResult * OutCastResult)
```

AST · строки 275–360

```
277 Вызывает SetOptionalPyConversionResult(FPyConversionResult::Failure(), OutCastResult)
279 Если (PyObject_IsInstance(InPyObject, (PyObject*)InType) == 1 && (InType == &PyWrapperFixedArrayType || PyObject_IsInstance(InPyObject, (PyObject*)&PyWrapperFixedArrayType) == 1))
281   Объявляет — FPyWrapperFixedArray* Self = (FPyWrapperFixedArray*)InPyObject;
282   Если (!ValidateInternalState(Self))
284     Возвращает nullptr
287   Объявляет — const PyUtil::FPropertyDef SelfPropDef = Self->ArrayProp.Get();
288   Если (SelfPropDef == InPropDef)
290     Вызывает SetOptionalPyConversionResult(FPyConversionResult::Success(), OutCastResult)
292     Вызывает Py_INCREF(Self)
293     Возвращает Self
296   Объявляет — FPyWrapperFixedArrayPtr NewArray = FPyWrapperFixedArrayPtr::StealReference(FPyWrapperFixedArray::New(InType));
297   Если (FPyWrapperFixedArray::Init(NewArray, InPropDef, Self->ArrayProp->ArrayDim) != 0)
299     Возвращает nullptr
303   Объявляет — FString ExportedEntry;
304   Цикл — for (int32 ArrIndex = 0; ArrIndex < NewArray->ArrayProp->ArrayDim; ++ArrIndex)
306     Вызывает ExportedEntry.Reset()
307     Если (!Self->ArrayProp->ExportText_Direct(ExportedEntry, GetItemPtr(Self, ArrIndex), GetItemPtr(Self, ArrIndex), nullptr, PPF_None))
309       Вызывает PyUtil::SetPythonError(PyExc_Exception, Self, *FString::Printf(TEXT("Failed to export text for property '%s' (%s) at index %d"), *Self->ArrayProp->GetName(), *Self->ArrayProp->GetClass()->GetName(), ArrIndex))
310       Возвращает nullptr
313     Если (!NewArray->ArrayProp->ImportText_Direct(*ExportedEntry, GetItemPtr(NewArray, ArrIndex), nullptr, PPF_None))
315       Вызывает PyUtil::SetPythonError(PyExc_Exception, Self, *FString::Printf(TEXT("Failed to import text '%s' for property '%s' (%s) at index %d"), *ExportedEntry, *NewArray->ArrayProp->GetName(), *NewArray->ArrayProp->GetClass()->GetName(), ArrIndex))
316       Возвращает nullptr
320   Вызывает SetOptionalPyConversionResult(FPyConversionResult::SuccessWithCoercion(), OutCastResult)
321   Возвращает NewArray.Release()
325 Если (!PyUtil::IsMappingType(InPyObject))
327   Объявляет — const Py_ssize_t SequenceLen = PyObject_Length(InPyObject);
328   Если (SequenceLen != -1)
330     Объявляет — FPyObjectPtr PyObjIter = FPyObjectPtr::StealReference(PyObject_GetIter(InPyObject));
331     Если (PyObjIter)
333       Объявляет — FPyWrapperFixedArrayPtr NewArray = FPyWrapperFixedArrayPtr::StealReference(FPyWrapperFixedArray::New(InType));
334       Если (FPyWrapperFixedArray::Init(NewArray, InPropDef, SequenceLen) != 0)
336         Возвращает nullptr
339       Цикл — for (Py_ssize_t SequenceIndex = 0; SequenceIndex < SequenceLen; ++SequenceIndex)
341         Объявляет — FPyObjectPtr SequenceItem = FPyObjectPtr::StealReference(PyIter_Next(PyObjIter));
342         Если (!SequenceItem)
344           Возвращает nullptr
347         Если (!PyConversion::NativizeProperty_Direct(SequenceItem, NewArray->ArrayProp, GetItemPtr(NewArray, SequenceIndex)))
349           Возвращает nullptr
353       Вызывает SetOptionalPyConversionResult(FPyConversionResult::SuccessWithCoercion(), OutCastResult)
354       Возвращает NewArray.Release()
359 Возвращает nullptr
```

<a id="sym-316351"></a>

## FPyWrapperFixedArray::GetItemPtr

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperFixedArray.cpp, строка 362 · function

```
void * FPyWrapperFixedArray::GetItemPtr(FPyWrapperFixedArray * InSelf,Py_ssize_t InIndex)
```

AST · строки 362–370

```
364 Вызывает check(ValidateInternalState(InSelf))
365 Вызывает check(InIndex >= 0 && InIndex < InSelf->ArrayProp->ArrayDim)
369 Возвращает static_cast<uint8*>(InSelf->ArrayInstance) + (InSelf->ArrayProp->GetElementSize() * InIndex)
```

<a id="sym-316352"></a>

## FPyWrapperFixedArray::Len

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperFixedArray.cpp, строка 372 · function

```
Py_ssize_t FPyWrapperFixedArray::Len(FPyWrapperFixedArray * InSelf)
```

AST · строки 372–380

```
374 Если (!ValidateInternalState(InSelf))
376   Возвращает -1
379 Возвращает InSelf->ArrayProp->ArrayDim
```

<a id="sym-316353"></a>

## FPyWrapperFixedArray::GetItem

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperFixedArray.cpp, строка 382 · function

```
PyObject * FPyWrapperFixedArray::GetItem(FPyWrapperFixedArray * InSelf,Py_ssize_t InIndex)
```

AST · строки 382–402

```
384 Если (!ValidateInternalState(InSelf))
386   Возвращает nullptr
389 Объявляет — const Py_ssize_t ResolvedIndex = PyUtil::ResolveContainerIndexParam(InIndex, InSelf->ArrayProp->ArrayDim);
390 Если (PyUtil::ValidateContainerIndexParam(ResolvedIndex, InSelf->ArrayProp->ArrayDim, InSelf->ArrayProp, *PyUtil::GetErrorContext(InSelf)) != 0)
392   Возвращает nullptr
395 Объявляет — PyObject* PyItemObj = nullptr;
396 Если (!PyConversion::PythonizeProperty_Direct(InSelf->ArrayProp, GetItemPtr(InSelf, ResolvedIndex), PyItemObj))
398   Вызывает PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Failed to convert property '%s' (%s) at index %zd"), *InSelf->ArrayProp->GetName(), *InSelf->ArrayProp->GetClass()->GetName(), ResolvedIndex))
399   Возвращает nullptr
401 Возвращает PyItemObj
```

<a id="sym-316354"></a>

## FPyWrapperFixedArray::SetItem

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperFixedArray.cpp, строка 404 · function

```
int FPyWrapperFixedArray::SetItem(FPyWrapperFixedArray * InSelf,Py_ssize_t InIndex,PyObject * InValue)
```

AST · строки 404–425

```
406 Если (!ValidateInternalState(InSelf))
408   Возвращает -1
411 Объявляет — const Py_ssize_t ResolvedIndex = PyUtil::ResolveContainerIndexParam(InIndex, InSelf->ArrayProp->ArrayDim);
412 Объявляет — const int ValidateIndexResult = PyUtil::ValidateContainerIndexParam(ResolvedIndex, InSelf->ArrayProp->ArrayDim, InSelf->ArrayProp, *PyUtil::GetErrorContext(InSelf));
413 Если (ValidateIndexResult != 0)
415   Возвращает ValidateIndexResult
418 Если (!PyConversion::NativizeProperty_Direct(InValue, InSelf->ArrayProp, GetItemPtr(InSelf, ResolvedIndex)))
420   Вызывает PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Failed to convert property '%s' (%s) at index %zd"), *InSelf->ArrayProp->GetName(), *InSelf->ArrayProp->GetClass()->GetName(), ResolvedIndex))
421   Возвращает -1
424 Возвращает 0
```

<a id="sym-316355"></a>

## FPyWrapperFixedArray::Contains

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperFixedArray.cpp, строка 427 · function

```
int FPyWrapperFixedArray::Contains(FPyWrapperFixedArray * InSelf,PyObject * InValue)
```

AST · строки 427–454

```
429 Если (!ValidateInternalState(InSelf))
431   Возвращает -1
434 Объявляет — PyUtil::FFixedArrayElementOnScope ContainerEntryValue(InSelf->ArrayProp);
435 Если (!ContainerEntryValue.IsValid())
437   Возвращает -1
440 Если (!ContainerEntryValue.SetValue(InValue, *PyUtil::GetErrorContext(InSelf)))
442   Возвращает -1
445 Цикл — for (int32 ArrIndex = 0; ArrIndex < InSelf->ArrayProp->ArrayDim; ++ArrIndex)
447   Если (ContainerEntryValue.GetProp()->Identical(GetItemPtr(InSelf, ArrIndex), ContainerEntryValue.GetValue()))
449     Возвращает 1
453 Возвращает 0
```

<a id="sym-316356"></a>

## FPyWrapperFixedArray::Concat

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperFixedArray.cpp, строка 456 · function

```
FPyWrapperFixedArray * FPyWrapperFixedArray::Concat(FPyWrapperFixedArray * InSelf,PyObject * InOther)
```

AST · строки 456–488

```
458 Если (!ValidateInternalState(InSelf))
460   Возвращает nullptr
463 Объявляет — const PyUtil::FPropertyDef SelfPropDef = InSelf->ArrayProp.Get();
464 Объявляет — FPyWrapperFixedArrayPtr Other = FPyWrapperFixedArrayPtr::StealReference(FPyWrapperFixedArray::CastPyObject(InOther, &PyWrapperFixedArrayType, SelfPropDef));
465 Если (!Other)
467   Вызывает PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Cannot concatenate types '%s' and '%s' together"), *PyUtil::GetFriendlyTypename(InSelf), *PyUtil::GetFriendlyTypename(InOther)))
468   Возвращает nullptr
471 Объявляет — const int32 NewArrayLen = InSelf->ArrayProp->ArrayDim + Other->ArrayProp->ArrayDim;
472 Объявляет — FPyWrapperFixedArrayPtr NewArray = FPyWrapperFixedArrayPtr::StealReference(FPyWrapperFixedArray::New(Py_TYPE(InSelf)));
473 Если (FPyWrapperFixedArray::Init(NewArray, SelfPropDef, NewArrayLen) != 0)
475   Возвращает nullptr
478 Объявляет — int32 NewArrayIndex = 0;
479 Цикл — for (int32 ArrIndex = 0; ArrIndex < InSelf->ArrayProp->ArrayDim; ++ArrIndex, ++NewArrayIndex)
481   Вызывает InSelf->ArrayProp->CopySingleValue(GetItemPtr(NewArray, NewArrayIndex), GetItemPtr(InSelf, ArrIndex))
483 Цикл — for (int32 ArrIndex = 0; ArrIndex < Other->ArrayProp->ArrayDim; ++ArrIndex, ++NewArrayIndex)
485   Вызывает Other->ArrayProp->CopySingleValue(GetItemPtr(NewArray, NewArrayIndex), GetItemPtr(Other, ArrIndex))
487 Возвращает NewArray.Release()
```

<a id="sym-316357"></a>

## FPyWrapperFixedArray::Repeat

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperFixedArray.cpp, строка 490 · function

```
FPyWrapperFixedArray * FPyWrapperFixedArray::Repeat(FPyWrapperFixedArray * InSelf,Py_ssize_t InMultiplier)
```

AST · строки 490–520

```
492 Если (!ValidateInternalState(InSelf))
494   Возвращает nullptr
497 Если (InMultiplier <= 0)
499   Вызывает PyUtil::SetPythonError(PyExc_Exception, InSelf, TEXT("Multiplier must be greater than zero"))
500   Возвращает nullptr
503 Объявляет — const PyUtil::FPropertyDef SelfPropDef = InSelf->ArrayProp.Get();
504 Объявляет — const int32 NewArrayLen = InSelf->ArrayProp->ArrayDim * InMultiplier;
505 Объявляет — FPyWrapperFixedArrayPtr NewArray = FPyWrapperFixedArrayPtr::StealReference(FPyWrapperFixedArray::New(Py_TYPE(InSelf)));
506 Если (FPyWrapperFixedArray::Init(NewArray, SelfPropDef, NewArrayLen) != 0)
508   Возвращает nullptr
511 Объявляет — int32 NewArrayIndex = 0;
512 Цикл — for (int32 MultipleIndex = 0; MultipleIndex < (int32)InMultiplier; ++MultipleIndex)
514   Цикл — for (int32 ArrIndex = 0; ArrIndex < InSelf->ArrayProp->ArrayDim; ++ArrIndex, ++NewArrayIndex)
516     Вызывает InSelf->ArrayProp->CopySingleValue(GetItemPtr(NewArray, NewArrayIndex), GetItemPtr(InSelf, ArrIndex))
519 Возвращает NewArray.Release()
```

<a id="sym-316358"></a>

## InitializePyWrapperFixedArrayType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperFixedArray.cpp, строка 522 · function

```
PyTypeObject InitializePyWrapperFixedArrayType()
```

AST с фрагментами · строки 522–848

```
524 Операция — struct FFuncs { static PyObject* New(PyTypeObject* InType, PyObject* InArgs, PyObject* InKwds) { return (PyObject*)FPyWrapperFixedArray::New(InType); } static void Dealloc(FPyWrapperFixedArray* InSelf) { FPyWrapperFixedArray::Free(InSelf); } static int Init(FPyWrapperFixedArray* InSelf, PyObject* InArgs, PyObject* InKwds) { PyObject* PyTypeObj = nullptr; PyObject* PyLenObj = nullptr; static const char *ArgsKwdList[] = { "type", "len", nullptr }; if (!PyArg_ParseTupleAndKeywords(InArgs, InKwds, "OO:call", (char**)ArgsKwdList, &PyTypeObj, &PyLenObj)) { return -1; } PyUtil::FPropertyDef ArrayPropDef; const int ValidateTypeResult = PyUtil::ValidateContainerTypeParam(PyTypeObj, ArrayPropDef, "type", *PyUtil::GetErrorContext(Py_TYPE(InSelf))); if (ValidateTypeResult != 0) { return ValidateTypeResult; } int32 ArrayLen = 0; const int ValidateLenResult = PyUtil::ValidateContainerLenParam(PyLenObj, ArrayLen, "len", *PyUtil::GetErrorContext(Py_TYPE(InSelf))); if (ValidateLenResult != 0) { return ValidateLenResult; } ArrayLen = FMath::Max(ArrayLen, 1); return FPyWrapperFixedArray::Init(InSelf, ArrayPropDef, ArrayLen); } static PyObject* Str(FPyWrapperFixedArray* InSelf) { if (!FPyWrapperFixedArray::ValidateInternalState(InSelf)) { return nullptr; } FString ExportedArray; for (int32 ArrayIndex = 0; ArrayIndex < InSelf->ArrayProp->ArrayDim; ++ArrayIndex) { if (ArrayIndex > 0) { ExportedArray += TEXT(", "); } ExportedArray += PyUtil::GetFriendlyPropertyValue(InSelf->ArrayProp, FPyWrapperFixedArray::GetItemPtr(InSelf, ArrayIndex), PPF_Delimited | PPF_IncludeTransient); } return PyUnicode_FromFormat("[%s]", TCHAR_TO_UTF8(*ExportedArray)); } static PyObject* RichCmp(FPyWrapperFixedArray* InSelf, PyObject* InOther, int InOp) { if (!FPyWrapperFixedArray::ValidateInternalState(InSelf)) { return nullptr; } const PyUtil::FPropertyDef SelfPropDef = InSelf->ArrayProp.Get(); FPyWrapperFixedArrayPtr Other = FPyWrapperFixedArrayPtr::StealReference(FPyWrapperFixedArray::CastPyObject(InOther, &PyWrapperFixedArrayType, SelfPropDef)); if (!Other) { Py_INCREF(Py_NotImplemented); return Py_NotImplemented; } if (InOp != Py_EQ && InOp != Py_NE) { PyUtil::SetPythonError(PyExc_TypeError, InSelf, TEXT("Only == and != comparison is supported")); return nullptr; } bool bIsIdentical = InSelf->ArrayProp->ArrayDim == Other->ArrayProp->ArrayDim; for (int32 ArrayIndex = 0; bIsIdentical && ArrayIndex < InSelf->ArrayProp->ArrayDim; ++ArrayIndex) { bIsIdentical &= InSelf->ArrayProp->Identical_InContainer(InSelf->ArrayInstance, Other->ArrayInstance, ArrayIndex, PPF_None); } return PyBool_FromLong(InOp == Py_EQ ? bIsIdentical : !bIsIdentical); } static PyUtil::FPyHashType Hash(FPyWrapperFixedArray* InSelf) { if (!FPyWrapperFixedArray::ValidateInternalState(InSelf)) { return -1; } if (InSelf->ArrayProp->HasAnyPropertyFlags(CPF_HasGetValueTypeHash)) { uint32 ArrayHash = 0; for (int32 ArrayIndex = 0; ArrayIndex < InSelf->ArrayProp->ArrayDim; ++ArrayIndex) { ArrayHash = HashCombine(ArrayHash, InSelf->ArrayProp->GetValueTypeHash(FPyWrapperFixedArray::GetItemPtr(InSelf, ArrayIndex))); } return (PyUtil::FPyHashType)(ArrayHash != -1 ? ArrayHash : 0); } PyUtil::SetPythonError(PyExc_Exception, InSelf, TEXT("Type cannot be hashed")); return -1; } static PyObject* GetIter(FPyWrapperFixedArray* InSelf) { typedef TPyPtr<FPyWrapperFixedArrayIterator> FPyWrapperFixedArrayIteratorPtr; if (!FPyWrapperFixedArray::ValidateInternalState(InSelf)) { return nullptr; } FPyWrapperFixedArrayIteratorPtr NewIter = FPyWrapperFixedArrayIteratorPtr::StealReference(FPyWrapperFixedArrayIterator::New(&PyWrapperFixedArrayIteratorType)); if (FPyWrapperFixedArrayIterator::Init(NewIter, InSelf) != 0) { return nullptr; } return (PyObject*)NewIter.Release(); } }
654 Операция — struct FSequenceFuncs { static Py_ssize_t Len(FPyWrapperFixedArray* InSelf) { return FPyWrapperFixedArray::Len(InSelf); } static PyObject* GetItem(FPyWrapperFixedArray* InSelf, Py_ssize_t InIndex) { return FPyWrapperFixedArray::GetItem(InSelf, InIndex); } static int SetItem(FPyWrapperFixedArray* InSelf, Py_ssize_t InIndex, PyObject* InValue) { return FPyWrapperFixedArray::SetItem(InSelf, InIndex, InValue); } static int Contains(FPyWrapperFixedArray* InSelf, PyObject* InValue) { return FPyWrapperFixedArray::Contains(InSelf, InValue); } static PyObject* Concat(FPyWrapperFixedArray* InSelf, PyObject* InOther) { return (PyObject*)FPyWrapperFixedArray::Concat(InSelf, InOther); } static PyObject* Repeat(FPyWrapperFixedArray* InSelf, Py_ssize_t InMultiplier) { return (PyObject*)FPyWrapperFixedArray::Repeat(InSelf, InMultiplier); } static PyObject* GetSlice(FPyWrapperFixedArray* InSelf, Py_ssize_t InSliceStart, Py_ssize_t InSliceStop) { if (!FPyWrapperFixedArray::ValidateInternalState(InSelf)) { return nullptr; } const Py_ssize_t ResolvedSliceStart = PyUtil::ResolveContainerIndexParam(InSliceStart, InSelf->ArrayProp->ArrayDim); const Py_ssize_t ResolvedSliceStop = PyUtil::ResolveContainerIndexParam(InSliceStop, InSelf->ArrayProp->ArrayDim); const Py_ssize_t SliceLen = ResolvedSliceStop - ResolvedSliceStart; if (SliceLen <= 0) { PyUtil::SetPythonError(PyExc_Exception, InSelf, TEXT("Slice length must be greater than zero")); return nullptr; } const PyUtil::FPropertyDef SelfPropDef = InSelf->ArrayProp.Get(); FPyWrapperFixedArrayPtr NewArray = FPyWrapperFixedArrayPtr::StealReference(FPyWrapperFixedArray::New(Py_TYPE(InSelf))); if (FPyWrapperFixedArray::Init(NewArray, SelfPropDef, SliceLen) != 0) { return nullptr; } for (Py_ssize_t ArrIndex = ResolvedSliceStart; ArrIndex < ResolvedSliceStop; ++ArrIndex) { InSelf->ArrayProp->CopySingleValue(FPyWrapperFixedArray::GetItemPtr(NewArray, ArrIndex - ResolvedSliceStart), FPyWrapperFixedArray::GetItemPtr(InSelf, ArrIndex)); } return (PyObject*)NewArray.Release(); } }
717 Операция — struct FMappingFuncs { static PyObject* GetItem(FPyWrapperFixedArray* InSelf, PyObject* InIndexer) { if (!FPyWrapperFixedArray::ValidateInternalState(InSelf)) { return nullptr; } // Array types support numeric and slice based indexing int32 Index = 0; if (PyConversion::Nativize(InIndexer, Index, PyConversion::ESetErrorState::No)) { return FPyWrapperFixedArray::GetItem(InSelf, (Py_ssize_t)Index); } if (PySlice_Check(InIndexer)) { Py_ssize_t SliceStart = 0; Py_ssize_t SliceStop = 0; Py_ssize_t SliceStep = 0; Py_ssize_t SliceLen = 0; if (PySlice_GetIndicesEx((PyUtil::FPySliceType*)InIndexer, FPyWrapperFixedArray::Len(InSelf), &SliceStart, &SliceStop, &SliceStep, &SliceLen) != 0) { return nullptr; } if (SliceStep == 1) { return FSequenceFuncs::GetSlice(InSelf, SliceStart, SliceStop); } else { PyUtil::SetPythonError(PyExc_Exception, InSelf, TEXT("Slice step must be 1")); return nullptr; } } PyUtil::SetPythonError(PyExc_Exception, InSelf, *FString::Printf(TEXT("Indexer '%s' was invalid for '%s' (%s)"), *PyUtil::GetFriendlyTypename(InIndexer), *InSelf->ArrayProp->GetName(), *InSelf->ArrayProp->GetClass()->GetName())); return nullptr; } }
759 Операция — struct FMethods { // This is for type hinting, to make the class appears as a generic (https://peps.python.org/pep-0560/) and support hinting like 'a: unreal.FixedArray[int] = unreal.FixedArray(int)' static PyObject* GetClassItem(PyObject* Type, PyObject* Item) { Py_INCREF(Type); return Type; } static PyObject* Cast(PyTypeObject* InType, PyObject* InArgs, PyObject* InKwds) { PyObject* PyTypeObj = nullptr; PyObject* PyObj = nullptr; static const char *ArgsKwdList[] = { "type", "obj", nullptr }; if (PyArg_ParseTupleAndKeywords(InArgs, InKwds, "OO:call", (char**)ArgsKwdList, &PyTypeObj, &PyObj)) { PyUtil::FPropertyDef ArrayPropDef; if (PyUtil::ValidateContainerTypeParam(PyTypeObj, ArrayPropDef, "type", *PyUtil::GetErrorContext(InType)) != 0) { return nullptr; } PyObject* PyCastResult = (PyObject*)FPyWrapperFixedArray::CastPyObject(PyObj, InType, ArrayPropDef); if (!PyCastResult) { PyUtil::SetPythonError(PyExc_TypeError, InType, *FString::Printf(TEXT("Cannot cast type '%s' to '%s'"), *PyUtil::GetFriendlyTypename(PyObj), *PyUtil::GetFriendlyTypename(InType))); } return PyCastResult; } return nullptr; } static PyObject* Copy(FPyWrapperFixedArray* InSelf) { if (!FPyWrapperFixedArray::ValidateInternalState(InSelf)) { return nullptr; } return (PyObject*)FPyWrapperFixedArrayFactory::Get().CreateInstance(InSelf->ArrayInstance, InSelf->ArrayProp, FPyWrapperOwnerContext(), EPyConversionMethod::Copy); } }
805 Объявляет — static PyMethodDef PyMethods[] = { { "__class_getitem__", PyCFunctionCast(FMethods::GetClassItem), METH_O|METH_CLASS, "__class_getitem__(cls, item: _ElemType) -- implemented for type hinting purpose only" }, { "cast", PyCFunctionCast(&FMethods::Cast), METH_VARARGS | METH_KEYWORDS | METH_CLASS, "cast(cls, type: Type[_ElemType], obj: object) -> FixedArray[_ElemType] -- cast the given object to this Unreal fixed-array type" }, { "__copy__", PyCFunctionCast(&FMethods::Copy), METH_NOARGS, "__copy__(self) -> FixedArray[_ElemType] -- copy this Unreal fixed-array" }, { "copy", PyCFunctionCast(&FMethods::Copy), METH_NOARGS, "copy(self) -> FixedArray[_ElemType] -- copy this Unreal fixed-array" }, { nullptr, nullptr, 0, nullptr } };
813 Объявляет — PyTypeObject PyType = { PyVarObject_HEAD_INIT(nullptr, 0) "FixedArray", /* tp_name */ sizeof(FPyWrapperFixedArray), /* tp_basicsize */ };
819 Записывает в PyType.tp_base значение &PyWrapperBaseType
820 Записывает в PyType.tp_new значение (newfunc)&FFuncs::New
821 Записывает в PyType.tp_dealloc значение (destructor)&FFuncs::Dealloc
822 Записывает в PyType.tp_init значение (initproc)&FFuncs::Init
823 Записывает в PyType.tp_str значение (reprfunc)&FFuncs::Str
824 Записывает в PyType.tp_richcompare значение (richcmpfunc)&FFuncs::RichCmp
825 Записывает в PyType.tp_hash значение (hashfunc)&FFuncs::Hash
826 Записывает в PyType.tp_iter значение (getiterfunc)&FFuncs::GetIter
828 Записывает в PyType.tp_methods значение PyMethods
830 Записывает в PyType.tp_flags значение Py_TPFLAGS_DEFAULT
831 Записывает в PyType.tp_doc значение "Type for all Unreal exposed fixed-array instances"
833 Объявляет — static PySequenceMethods PySequence;
834 Записывает в PySequence.sq_length значение (lenfunc)&FSequenceFuncs::Len
835 Записывает в PySequence.sq_item значение (ssizeargfunc)&FSequenceFuncs::GetItem
836 Записывает в PySequence.sq_ass_item значение (ssizeobjargproc)&FSequenceFuncs::SetItem
837 Записывает в PySequence.sq_contains значение (objobjproc)&FSequenceFuncs::Contains
838 Записывает в PySequence.sq_concat значение (binaryfunc)&FSequenceFuncs::Concat
839 Записывает в PySequence.sq_repeat значение (ssizeargfunc)&FSequenceFuncs::Repeat
841 Объявляет — static PyMappingMethods PyMapping;
842 Записывает в PyMapping.mp_subscript значение (binaryfunc)&FMappingFuncs::GetItem
844 Записывает в PyType.tp_as_sequence значение &PySequence
845 Записывает в PyType.tp_as_mapping значение &PyMapping
847 Возвращает PyType
```

<a id="sym-316359"></a>

## InitializePyWrapperFixedArrayType::FFuncs::New

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperFixedArray.cpp, строка 526 · function

```
PyObject * InitializePyWrapperFixedArrayType::FFuncs::New(PyTypeObject * InType,PyObject * InArgs,PyObject * InKwds)
```

AST · строки 526–529

```
528 Возвращает (PyObject*)FPyWrapperFixedArray::New(InType)
```

<a id="sym-316360"></a>

## InitializePyWrapperFixedArrayType::FFuncs::Dealloc

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperFixedArray.cpp, строка 531 · function

```
void InitializePyWrapperFixedArrayType::FFuncs::Dealloc(FPyWrapperFixedArray * InSelf)
```

Передаёт управление FPyWrapperFixedArray::Free с аргументами InSelf. Сам вызов записан как отдельная инструкция.

AST · строки 531–534

```
533 Вызывает FPyWrapperFixedArray::Free(InSelf)
```

<a id="sym-316361"></a>

## InitializePyWrapperFixedArrayType::FFuncs::Init

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperFixedArray.cpp, строка 536 · function

```
int InitializePyWrapperFixedArrayType::FFuncs::Init(FPyWrapperFixedArray * InSelf,PyObject * InArgs,PyObject * InKwds)
```

AST · строки 536–563

```
538 Объявляет — PyObject* PyTypeObj = nullptr;
539 Объявляет — PyObject* PyLenObj = nullptr;
541 Объявляет — static const char *ArgsKwdList[] = { "type", "len", nullptr };
542 Если (!PyArg_ParseTupleAndKeywords(InArgs, InKwds, "OO:call", (char**)ArgsKwdList, &PyTypeObj, &PyLenObj))
544   Возвращает -1
547 Объявляет — PyUtil::FPropertyDef ArrayPropDef;
548 Объявляет — const int ValidateTypeResult = PyUtil::ValidateContainerTypeParam(PyTypeObj, ArrayPropDef, "type", *PyUtil::GetErrorContext(Py_TYPE(InSelf)));
549 Если (ValidateTypeResult != 0)
551   Возвращает ValidateTypeResult
554 Объявляет — int32 ArrayLen = 0;
555 Объявляет — const int ValidateLenResult = PyUtil::ValidateContainerLenParam(PyLenObj, ArrayLen, "len", *PyUtil::GetErrorContext(Py_TYPE(InSelf)));
556 Если (ValidateLenResult != 0)
558   Возвращает ValidateLenResult
561 Записывает в ArrayLen значение FMath::Max(ArrayLen, 1)
562 Возвращает FPyWrapperFixedArray::Init(InSelf, ArrayPropDef, ArrayLen)
```

<a id="sym-316362"></a>

## InitializePyWrapperFixedArrayType::FFuncs::Str

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperFixedArray.cpp, строка 565 · function

```
PyObject * InitializePyWrapperFixedArrayType::FFuncs::Str(FPyWrapperFixedArray * InSelf)
```

AST · строки 565–582

```
567 Если (!FPyWrapperFixedArray::ValidateInternalState(InSelf))
569   Возвращает nullptr
572 Объявляет — FString ExportedArray;
573 Цикл — for (int32 ArrayIndex = 0; ArrayIndex < InSelf->ArrayProp->ArrayDim; ++ArrayIndex)
575   Если (ArrayIndex > 0)
577     Обновляет ExportedArray операцией += с TEXT(", ")
579   Обновляет ExportedArray операцией += с PyUtil::GetFriendlyPropertyValue(InSelf->ArrayProp, FPyWrapperFixedArray::GetItemPtr(InSelf, ArrayIndex), PPF_Delimited | PPF_IncludeTransient)
581 Возвращает PyUnicode_FromFormat("[%s]", TCHAR_TO_UTF8(*ExportedArray))
```

<a id="sym-316363"></a>

## InitializePyWrapperFixedArrayType::FFuncs::RichCmp

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperFixedArray.cpp, строка 584 · function

```
PyObject * InitializePyWrapperFixedArrayType::FFuncs::RichCmp(FPyWrapperFixedArray * InSelf,PyObject * InOther,int InOp)
```

AST · строки 584–612

```
586 Если (!FPyWrapperFixedArray::ValidateInternalState(InSelf))
588   Возвращает nullptr
591 Объявляет — const PyUtil::FPropertyDef SelfPropDef = InSelf->ArrayProp.Get();
592 Объявляет — FPyWrapperFixedArrayPtr Other = FPyWrapperFixedArrayPtr::StealReference(FPyWrapperFixedArray::CastPyObject(InOther, &PyWrapperFixedArrayType, SelfPropDef));
593 Если (!Other)
595   Вызывает Py_INCREF(Py_NotImplemented)
596   Возвращает Py_NotImplemented
599 Если (InOp != Py_EQ && InOp != Py_NE)
601   Вызывает PyUtil::SetPythonError(PyExc_TypeError, InSelf, TEXT("Only == and != comparison is supported"))
602   Возвращает nullptr
605 Объявляет — bool bIsIdentical = InSelf->ArrayProp->ArrayDim == Other->ArrayProp->ArrayDim;
606 Цикл — for (int32 ArrayIndex = 0; bIsIdentical && ArrayIndex < InSelf->ArrayProp->ArrayDim; ++ArrayIndex)
608   Обновляет bIsIdentical операцией &= с InSelf->ArrayProp->Identical_InContainer(InSelf->ArrayInstance, Other->ArrayInstance, ArrayIndex, PPF_None)
611 Возвращает PyBool_FromLong(InOp == Py_EQ ? bIsIdentical : !bIsIdentical)
```

<a id="sym-316364"></a>

## InitializePyWrapperFixedArrayType::FFuncs::Hash

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperFixedArray.cpp, строка 614 · function

```
PyUtil::FPyHashType InitializePyWrapperFixedArrayType::FFuncs::Hash(FPyWrapperFixedArray * InSelf)
```

AST · строки 614–633

```
616 Если (!FPyWrapperFixedArray::ValidateInternalState(InSelf))
618   Возвращает -1
621 Если (InSelf->ArrayProp->HasAnyPropertyFlags(CPF_HasGetValueTypeHash))
623   Объявляет — uint32 ArrayHash = 0;
624   Цикл — for (int32 ArrayIndex = 0; ArrayIndex < InSelf->ArrayProp->ArrayDim; ++ArrayIndex)
626     Записывает в ArrayHash значение HashCombine(ArrayHash, InSelf->ArrayProp->GetValueTypeHash(FPyWrapperFixedArray::GetItemPtr(InSelf, ArrayIndex)))
628   Возвращает (PyUtil::FPyHashType)(ArrayHash != -1 ? ArrayHash : 0)
631 Вызывает PyUtil::SetPythonError(PyExc_Exception, InSelf, TEXT("Type cannot be hashed"))
632 Возвращает -1
```

<a id="sym-316365"></a>

## InitializePyWrapperFixedArrayType::FFuncs::GetIter

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperFixedArray.cpp, строка 635 · function

```
PyObject * InitializePyWrapperFixedArrayType::FFuncs::GetIter(FPyWrapperFixedArray * InSelf)
```

AST · строки 635–651

```
637 Операция — typedef TPyPtr<FPyWrapperFixedArrayIterator> FPyWrapperFixedArrayIteratorPtr;
639 Если (!FPyWrapperFixedArray::ValidateInternalState(InSelf))
641   Возвращает nullptr
644 Объявляет — FPyWrapperFixedArrayIteratorPtr NewIter = FPyWrapperFixedArrayIteratorPtr::StealReference(FPyWrapperFixedArrayIterator::New(&PyWrapperFixedArrayIteratorType));
645 Если (FPyWrapperFixedArrayIterator::Init(NewIter, InSelf) != 0)
647   Возвращает nullptr
650 Возвращает (PyObject*)NewIter.Release()
```

<a id="sym-316366"></a>

## InitializePyWrapperFixedArrayType::FSequenceFuncs::Len

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperFixedArray.cpp, строка 656 · function

```
Py_ssize_t InitializePyWrapperFixedArrayType::FSequenceFuncs::Len(FPyWrapperFixedArray * InSelf)
```

Возвращает результат FPyWrapperFixedArray::Len с аргументами InSelf. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 656–659

```
658 Возвращает FPyWrapperFixedArray::Len(InSelf)
```

<a id="sym-316367"></a>

## InitializePyWrapperFixedArrayType::FSequenceFuncs::GetItem

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperFixedArray.cpp, строка 661 · function

```
PyObject * InitializePyWrapperFixedArrayType::FSequenceFuncs::GetItem(FPyWrapperFixedArray * InSelf,Py_ssize_t InIndex)
```

Возвращает результат FPyWrapperFixedArray::GetItem с аргументами InSelf, InIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 661–664

```
663 Возвращает FPyWrapperFixedArray::GetItem(InSelf, InIndex)
```

<a id="sym-316368"></a>

## InitializePyWrapperFixedArrayType::FSequenceFuncs::SetItem

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperFixedArray.cpp, строка 666 · function

```
int InitializePyWrapperFixedArrayType::FSequenceFuncs::SetItem(FPyWrapperFixedArray * InSelf,Py_ssize_t InIndex,PyObject * InValue)
```

Возвращает результат FPyWrapperFixedArray::SetItem с аргументами InSelf, InIndex, InValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 666–669

```
668 Возвращает FPyWrapperFixedArray::SetItem(InSelf, InIndex, InValue)
```

<a id="sym-316369"></a>

## InitializePyWrapperFixedArrayType::FSequenceFuncs::Contains

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperFixedArray.cpp, строка 671 · function

```
int InitializePyWrapperFixedArrayType::FSequenceFuncs::Contains(FPyWrapperFixedArray * InSelf,PyObject * InValue)
```

Возвращает результат FPyWrapperFixedArray::Contains с аргументами InSelf, InValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 671–674

```
673 Возвращает FPyWrapperFixedArray::Contains(InSelf, InValue)
```

<a id="sym-316370"></a>

## InitializePyWrapperFixedArrayType::FSequenceFuncs::Concat

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperFixedArray.cpp, строка 676 · function

```
PyObject * InitializePyWrapperFixedArrayType::FSequenceFuncs::Concat(FPyWrapperFixedArray * InSelf,PyObject * InOther)
```

AST · строки 676–679

```
678 Возвращает (PyObject*)FPyWrapperFixedArray::Concat(InSelf, InOther)
```

<a id="sym-316371"></a>

## InitializePyWrapperFixedArrayType::FSequenceFuncs::Repeat

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperFixedArray.cpp, строка 681 · function

```
PyObject * InitializePyWrapperFixedArrayType::FSequenceFuncs::Repeat(FPyWrapperFixedArray * InSelf,Py_ssize_t InMultiplier)
```

AST · строки 681–684

```
683 Возвращает (PyObject*)FPyWrapperFixedArray::Repeat(InSelf, InMultiplier)
```

<a id="sym-316372"></a>

## InitializePyWrapperFixedArrayType::FSequenceFuncs::GetSlice

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperFixedArray.cpp, строка 686 · function

```
PyObject * InitializePyWrapperFixedArrayType::FSequenceFuncs::GetSlice(FPyWrapperFixedArray * InSelf,Py_ssize_t InSliceStart,Py_ssize_t InSliceStop)
```

AST · строки 686–714

```
688 Если (!FPyWrapperFixedArray::ValidateInternalState(InSelf))
690   Возвращает nullptr
693 Объявляет — const Py_ssize_t ResolvedSliceStart = PyUtil::ResolveContainerIndexParam(InSliceStart, InSelf->ArrayProp->ArrayDim);
694 Объявляет — const Py_ssize_t ResolvedSliceStop = PyUtil::ResolveContainerIndexParam(InSliceStop, InSelf->ArrayProp->ArrayDim);
695 Объявляет — const Py_ssize_t SliceLen = ResolvedSliceStop - ResolvedSliceStart;
696 Если (SliceLen <= 0)
698   Вызывает PyUtil::SetPythonError(PyExc_Exception, InSelf, TEXT("Slice length must be greater than zero"))
699   Возвращает nullptr
702 Объявляет — const PyUtil::FPropertyDef SelfPropDef = InSelf->ArrayProp.Get();
703 Объявляет — FPyWrapperFixedArrayPtr NewArray = FPyWrapperFixedArrayPtr::StealReference(FPyWrapperFixedArray::New(Py_TYPE(InSelf)));
704 Если (FPyWrapperFixedArray::Init(NewArray, SelfPropDef, SliceLen) != 0)
706   Возвращает nullptr
709 Цикл — for (Py_ssize_t ArrIndex = ResolvedSliceStart; ArrIndex < ResolvedSliceStop; ++ArrIndex)
711   Вызывает InSelf->ArrayProp->CopySingleValue(FPyWrapperFixedArray::GetItemPtr(NewArray, ArrIndex - ResolvedSliceStart), FPyWrapperFixedArray::GetItemPtr(InSelf, ArrIndex))
713 Возвращает (PyObject*)NewArray.Release()
```

<a id="sym-316373"></a>

## InitializePyWrapperFixedArrayType::FMappingFuncs::GetItem

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperFixedArray.cpp, строка 719 · function

```
PyObject * InitializePyWrapperFixedArrayType::FMappingFuncs::GetItem(FPyWrapperFixedArray * InSelf,PyObject * InIndexer)
```

AST · строки 719–756

```
721 Если (!FPyWrapperFixedArray::ValidateInternalState(InSelf))
723   Возвращает nullptr
727 Объявляет — int32 Index = 0;
728 Если (PyConversion::Nativize(InIndexer, Index, PyConversion::ESetErrorState::No))
730   Возвращает FPyWrapperFixedArray::GetItem(InSelf, (Py_ssize_t)Index)
733 Если (PySlice_Check(InIndexer))
735   Объявляет — Py_ssize_t SliceStart = 0;
736   Объявляет — Py_ssize_t SliceStop = 0;
737   Объявляет — Py_ssize_t SliceStep = 0;
738   Объявляет — Py_ssize_t SliceLen = 0;
739   Если (PySlice_GetIndicesEx((PyUtil::FPySliceType*)InIndexer, FPyWrapperFixedArray::Len(InSelf), &SliceStart, &SliceStop, &SliceStep, &SliceLen) != 0)
741     Возвращает nullptr
743   Если (SliceStep == 1)
745     Возвращает FSequenceFuncs::GetSlice(InSelf, SliceStart, SliceStop)
747   Иначе
749     Вызывает PyUtil::SetPythonError(PyExc_Exception, InSelf, TEXT("Slice step must be 1"))
750     Возвращает nullptr
754 Вызывает PyUtil::SetPythonError(PyExc_Exception, InSelf, *FString::Printf(TEXT("Indexer '%s' was invalid for '%s' (%s)"), *PyUtil::GetFriendlyTypename(InIndexer), *InSelf->ArrayProp->GetName(), *InSelf->ArrayProp->GetClass()->GetName()))
755 Возвращает nullptr
```

<a id="sym-316374"></a>

## InitializePyWrapperFixedArrayType::FMethods::GetClassItem

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperFixedArray.cpp, строка 762 · function

```
PyObject * InitializePyWrapperFixedArrayType::FMethods::GetClassItem(PyObject * Type,PyObject * Item)
```

AST · строки 762–766

```
764 Вызывает Py_INCREF(Type)
765 Возвращает Type
```

<a id="sym-316375"></a>

## InitializePyWrapperFixedArrayType::FMethods::Cast

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperFixedArray.cpp, строка 768 · function

```
PyObject * InitializePyWrapperFixedArrayType::FMethods::Cast(PyTypeObject * InType,PyObject * InArgs,PyObject * InKwds)
```

AST · строки 768–791

```
770 Объявляет — PyObject* PyTypeObj = nullptr;
771 Объявляет — PyObject* PyObj = nullptr;
773 Объявляет — static const char *ArgsKwdList[] = { "type", "obj", nullptr };
774 Если (PyArg_ParseTupleAndKeywords(InArgs, InKwds, "OO:call", (char**)ArgsKwdList, &PyTypeObj, &PyObj))
776   Объявляет — PyUtil::FPropertyDef ArrayPropDef;
777   Если (PyUtil::ValidateContainerTypeParam(PyTypeObj, ArrayPropDef, "type", *PyUtil::GetErrorContext(InType)) != 0)
779     Возвращает nullptr
782   Объявляет — PyObject* PyCastResult = (PyObject*)FPyWrapperFixedArray::CastPyObject(PyObj, InType, ArrayPropDef);
783   Если (!PyCastResult)
785     Вызывает PyUtil::SetPythonError(PyExc_TypeError, InType, *FString::Printf(TEXT("Cannot cast type '%s' to '%s'"), *PyUtil::GetFriendlyTypename(PyObj), *PyUtil::GetFriendlyTypename(InType)))
787   Возвращает PyCastResult
790 Возвращает nullptr
```

<a id="sym-316376"></a>

## InitializePyWrapperFixedArrayType::FMethods::Copy

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperFixedArray.cpp, строка 793 · function

```
PyObject * InitializePyWrapperFixedArrayType::FMethods::Copy(FPyWrapperFixedArray * InSelf)
```

AST · строки 793–801

```
795 Если (!FPyWrapperFixedArray::ValidateInternalState(InSelf))
797   Возвращает nullptr
800 Возвращает (PyObject*)FPyWrapperFixedArrayFactory::Get().CreateInstance(InSelf->ArrayInstance, InSelf->ArrayProp, FPyWrapperOwnerContext(), EPyConversionMethod::Copy)
```

<a id="sym-316377"></a>

## InitializePyWrapperFixedArrayIteratorType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperFixedArray.cpp, строка 850 · function

```
PyTypeObject InitializePyWrapperFixedArrayIteratorType()
```

AST с фрагментами · строки 850–908

```
852 Операция — struct FFuncs { static PyObject* New(PyTypeObject* InType, PyObject* InArgs, PyObject* InKwds) { return (PyObject*)FPyWrapperFixedArrayIterator::New(InType); } static void Dealloc(FPyWrapperFixedArrayIterator* InSelf) { FPyWrapperFixedArrayIterator::Free(InSelf); } static int Init(FPyWrapperFixedArrayIterator* InSelf, PyObject* InArgs, PyObject* InKwds) { PyObject* PyObj = nullptr; if (!PyArg_ParseTuple(InArgs, "O:call", &PyObj)) { return -1; } if (PyObject_IsInstance(PyObj, (PyObject*)&PyWrapperFixedArrayType) != 1) { PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Cannot initialize '%s' with an instance of '%s'"), *PyUtil::GetFriendlyTypename(InSelf), *PyUtil::GetFriendlyTypename(PyObj))); return -1; } return FPyWrapperFixedArrayIterator::Init(InSelf, (FPyWrapperFixedArray*)PyObj); } static FPyWrapperFixedArrayIterator* GetIter(FPyWrapperFixedArrayIterator* InSelf) { return FPyWrapperFixedArrayIterator::GetIter(InSelf); } static PyObject* IterNext(FPyWrapperFixedArrayIterator* InSelf) { return FPyWrapperFixedArrayIterator::IterNext(InSelf); } }
892 Объявляет — PyTypeObject PyType = { PyVarObject_HEAD_INIT(nullptr, 0) "FixedArrayIterator", /* tp_name */ sizeof(FPyWrapperFixedArrayIterator), /* tp_basicsize */ };
898 Записывает в PyType.tp_new значение (newfunc)&FFuncs::New
899 Записывает в PyType.tp_dealloc значение (destructor)&FFuncs::Dealloc
900 Записывает в PyType.tp_init значение (initproc)&FFuncs::Init
901 Записывает в PyType.tp_iter значение (getiterfunc)&FFuncs::GetIter
902 Записывает в PyType.tp_iternext значение (iternextfunc)&FFuncs::IterNext
904 Записывает в PyType.tp_flags значение Py_TPFLAGS_DEFAULT
905 Записывает в PyType.tp_doc значение "Type for all Unreal exposed fixed-array iterators"
907 Возвращает PyType
```

<a id="sym-316378"></a>

## InitializePyWrapperFixedArrayIteratorType::FFuncs::New

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperFixedArray.cpp, строка 854 · function

```
PyObject * InitializePyWrapperFixedArrayIteratorType::FFuncs::New(PyTypeObject * InType,PyObject * InArgs,PyObject * InKwds)
```

AST · строки 854–857

```
856 Возвращает (PyObject*)FPyWrapperFixedArrayIterator::New(InType)
```

<a id="sym-316379"></a>

## InitializePyWrapperFixedArrayIteratorType::FFuncs::Dealloc

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperFixedArray.cpp, строка 859 · function

```
void InitializePyWrapperFixedArrayIteratorType::FFuncs::Dealloc(FPyWrapperFixedArrayIterator * InSelf)
```

Передаёт управление FPyWrapperFixedArrayIterator::Free с аргументами InSelf. Сам вызов записан как отдельная инструкция.

AST · строки 859–862

```
861 Вызывает FPyWrapperFixedArrayIterator::Free(InSelf)
```

<a id="sym-316380"></a>

## InitializePyWrapperFixedArrayIteratorType::FFuncs::Init

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperFixedArray.cpp, строка 864 · function

```
int InitializePyWrapperFixedArrayIteratorType::FFuncs::Init(FPyWrapperFixedArrayIterator * InSelf,PyObject * InArgs,PyObject * InKwds)
```

AST · строки 864–879

```
866 Объявляет — PyObject* PyObj = nullptr;
867 Если (!PyArg_ParseTuple(InArgs, "O:call", &PyObj))
869   Возвращает -1
872 Если (PyObject_IsInstance(PyObj, (PyObject*)&PyWrapperFixedArrayType) != 1)
874   Вызывает PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Cannot initialize '%s' with an instance of '%s'"), *PyUtil::GetFriendlyTypename(InSelf), *PyUtil::GetFriendlyTypename(PyObj)))
875   Возвращает -1
878 Возвращает FPyWrapperFixedArrayIterator::Init(InSelf, (FPyWrapperFixedArray*)PyObj)
```

<a id="sym-316381"></a>

## InitializePyWrapperFixedArrayIteratorType::FFuncs::GetIter

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperFixedArray.cpp, строка 881 · function

```
FPyWrapperFixedArrayIterator * InitializePyWrapperFixedArrayIteratorType::FFuncs::GetIter(FPyWrapperFixedArrayIterator * InSelf)
```

Возвращает результат FPyWrapperFixedArrayIterator::GetIter с аргументами InSelf. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 881–884

```
883 Возвращает FPyWrapperFixedArrayIterator::GetIter(InSelf)
```

<a id="sym-316382"></a>

## InitializePyWrapperFixedArrayIteratorType::FFuncs::IterNext

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperFixedArray.cpp, строка 886 · function

```
PyObject * InitializePyWrapperFixedArrayIteratorType::FFuncs::IterNext(FPyWrapperFixedArrayIterator * InSelf)
```

Возвращает результат FPyWrapperFixedArrayIterator::IterNext с аргументами InSelf. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 886–889

```
888 Возвращает FPyWrapperFixedArrayIterator::IterNext(InSelf)
```

<a id="sym-316383"></a>

## FPyWrapperFixedArrayMetaData::AddInstanceReferencedObjects

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperFixedArray.cpp, строка 913 · function

```
void FPyWrapperFixedArrayMetaData::AddInstanceReferencedObjects(FPyWrapperBase * Instance,FReferenceCollector & Collector)
```

AST · строки 913–921

```
915 Объявляет — FPyWrapperFixedArray* Self = static_cast<FPyWrapperFixedArray*>(Instance);
916 Если (Self->ArrayProp && Self->ArrayInstance && !Self->OwnerContext.HasOwner())
918   Вызывает Self->ArrayProp.AddReferencedObjects(Collector)
919   Вызывает FPyReferenceCollector::AddReferencedObjectsFromProperty(Collector, Self->ArrayProp, Self->ArrayInstance)
```

<a id="sym-316384"></a>

## InitializePyWrapperFixedArray

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperFixedArray.h, строка 15 · prototype

```
void InitializePyWrapperFixedArray(PyGenUtil::FNativePythonModule & ModuleInfo)
```

[Разбор связанной реализации](symbols-0317.md#sym-316342)

Комментарий исходника

```
Initialize the PyWrapperFixedArray types and add them to the given Python module
```

<a id="sym-316385"></a>

## FPyWrapperFixedArray::New

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperFixedArray.h, строка 30 · prototype

```
FPyWrapperFixedArray * FPyWrapperFixedArray::New(PyTypeObject * InType)
```

[Разбор связанной реализации](symbols-0317.md#sym-316343)

Комментарий исходника

```
New this wrapper instance (called via tp_new for Python, or directly in C++)
```

<a id="sym-316386"></a>

## FPyWrapperFixedArray::Free

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperFixedArray.h, строка 33 · prototype

```
void FPyWrapperFixedArray::Free(FPyWrapperFixedArray * InSelf)
```

[Разбор связанной реализации](symbols-0317.md#sym-316344)

Комментарий исходника

```
Free this wrapper instance (called via tp_dealloc for Python)
```

<a id="sym-316387"></a>

## FPyWrapperFixedArray::Init

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperFixedArray.h, строка 36 · prototype

```
int FPyWrapperFixedArray::Init(FPyWrapperFixedArray * InSelf,const PyUtil::FPropertyDef & InPropDef,const int32 InLen)
```

[Разбор связанной реализации](symbols-0317.md#sym-316345)

Комментарий исходника

```
Initialize this wrapper (called via tp_init for Python, or directly in C++)
```

<a id="sym-316388"></a>

## FPyWrapperFixedArray::Init

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperFixedArray.h, строка 39 · prototype

```
int FPyWrapperFixedArray::Init(FPyWrapperFixedArray * InSelf,const FPyWrapperOwnerContext & InOwnerContext,const FProperty * InProp,void * InValue,const EPyConversionMethod InConversionMethod)
```

[Разбор связанной реализации](symbols-0317.md#sym-316346)

Комментарий исходника

```
Initialize this wrapper instance to the given value (called via tp_init for Python, or directly in C++)
```

<a id="sym-316389"></a>

## FPyWrapperFixedArray::Deinit

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperFixedArray.h, строка 42 · prototype

```
void FPyWrapperFixedArray::Deinit(FPyWrapperFixedArray * InSelf)
```

[Разбор связанной реализации](symbols-0317.md#sym-316347)

Комментарий исходника

```
Deinitialize this wrapper instance (called via Init and Free to restore the instance to its New state)
```

<a id="sym-316390"></a>

## FPyWrapperFixedArray::ValidateInternalState

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperFixedArray.h, строка 45 · prototype

```
bool FPyWrapperFixedArray::ValidateInternalState(FPyWrapperFixedArray * InSelf)
```

[Разбор связанной реализации](symbols-0317.md#sym-316348)

Комментарий исходника

```
Called to validate the internal state of this wrapper instance prior to operating on it (should be called by all functions that expect to operate on an initialized type; will set an error state on failure)
```

<a id="sym-316391"></a>

## FPyWrapperFixedArray::CastPyObject

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperFixedArray.h, строка 48 · prototype

```
FPyWrapperFixedArray * FPyWrapperFixedArray::CastPyObject(PyObject * InPyObject,FPyConversionResult * OutCastResult=nullptr)
```

[Разбор связанной реализации](symbols-0317.md#sym-316349)

Комментарий исходника

```
Cast the given Python object to this wrapped type (returns a new reference)
```

<a id="sym-316392"></a>

## FPyWrapperFixedArray::CastPyObject

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperFixedArray.h, строка 51 · prototype

```
FPyWrapperFixedArray * FPyWrapperFixedArray::CastPyObject(PyObject * InPyObject,PyTypeObject * InType,const PyUtil::FPropertyDef & InPropDef,FPyConversionResult * OutCastResult=nullptr)
```

[Разбор связанной реализации](symbols-0317.md#sym-316350)

Комментарий исходника

```
Cast the given Python object to this wrapped type, or attempt to convert the type into a new wrapped instance (returns a new reference)
```

<a id="sym-316393"></a>

## FPyWrapperFixedArray::GetItemPtr

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperFixedArray.h, строка 54 · prototype

```
void * FPyWrapperFixedArray::GetItemPtr(FPyWrapperFixedArray * InSelf,Py_ssize_t InIndex)
```

[Разбор связанной реализации](symbols-0317.md#sym-316351)

Комментарий исходника

```
Get the raw pointer to the element at index N (negative indexing not supported)
```

<a id="sym-316394"></a>

## FPyWrapperFixedArray::Len

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperFixedArray.h, строка 57 · prototype

```
Py_ssize_t FPyWrapperFixedArray::Len(FPyWrapperFixedArray * InSelf)
```

[Разбор связанной реализации](symbols-0317.md#sym-316352)

Комментарий исходника

```
Get the length of this container (equivalent to 'len(x)' in Python)
```

<a id="sym-316395"></a>

## FPyWrapperFixedArray::GetItem

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperFixedArray.h, строка 60 · prototype

```
PyObject * FPyWrapperFixedArray::GetItem(FPyWrapperFixedArray * InSelf,Py_ssize_t InIndex)
```

[Разбор связанной реализации](symbols-0317.md#sym-316353)

Комментарий исходника

```
Get the item at index N (equivalent to 'x[N]' in Python, returns new reference)
```

<a id="sym-316396"></a>

## FPyWrapperFixedArray::SetItem

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperFixedArray.h, строка 63 · prototype

```
int FPyWrapperFixedArray::SetItem(FPyWrapperFixedArray * InSelf,Py_ssize_t InIndex,PyObject * InValue)
```

[Разбор связанной реализации](symbols-0317.md#sym-316354)

Комментарий исходника

```
Set the item at index N (equivalent to 'x[N] = v' in Python)
```

<a id="sym-316397"></a>

## FPyWrapperFixedArray::Contains

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperFixedArray.h, строка 66 · prototype

```
int FPyWrapperFixedArray::Contains(FPyWrapperFixedArray * InSelf,PyObject * InValue)
```

[Разбор связанной реализации](symbols-0317.md#sym-316355)

Комментарий исходника

```
Does this container have an entry with the given value? (equivalent to 'v in x' in Python)
```

<a id="sym-316398"></a>

## FPyWrapperFixedArray::Concat

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperFixedArray.h, строка 69 · prototype

```
FPyWrapperFixedArray * FPyWrapperFixedArray::Concat(FPyWrapperFixedArray * InSelf,PyObject * InOther)
```

[Разбор связанной реализации](symbols-0317.md#sym-316356)

Комментарий исходника

```
Concatenate the other object to this one, returning a new container (equivalent to 'x + o' in Python, returns new reference)
```

<a id="sym-316399"></a>

## FPyWrapperFixedArray::Repeat

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperFixedArray.h, строка 72 · prototype

```
FPyWrapperFixedArray * FPyWrapperFixedArray::Repeat(FPyWrapperFixedArray * InSelf,Py_ssize_t InMultiplier)
```

[Разбор связанной реализации](symbols-0317.md#sym-316357)

Комментарий исходника

```
Repeat this container by N, returning a new container (equivalent to 'x * N' in Python, returns new reference)
```

<a id="sym-316400"></a>

## FPyWrapperFixedArrayMetaData::FPyWrapperFixedArrayMetaData

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperFixedArray.h, строка 80 · function

```
FPyWrapperFixedArrayMetaData,FGuid (0x8A8CA89E,0xC8F04627,0xA7D2B568,0xB086C02E) FPyWrapperFixedArrayMetaData::FPyWrapperFixedArrayMetaData()
```

AST · строки 80–82

```
81 Пустое тело функции.
```

<a id="sym-316401"></a>

## FPyWrapperFixedArrayMetaData::AddInstanceReferencedObjects

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperFixedArray.h, строка 85 · prototype

```
void FPyWrapperFixedArrayMetaData::AddInstanceReferencedObjects(FPyWrapperBase * Instance,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0317.md#sym-316383)

Комментарий исходника

```
Add object references from the given Python object to the given collector
```

<a id="sym-316402"></a>

## MakeMapIter

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperMap.cpp, строка 33 · function

```
PyObject * MakeMapIter(FPyWrapperMap * InSelf)
```

AST · строки 33–49

```
35 Операция — typedef TPyPtr<TImpl> FMapIteratorPtr;
37 Если (!FPyWrapperMap::ValidateInternalState(InSelf))
39   Возвращает nullptr
42 Объявляет — FMapIteratorPtr NewIter = FMapIteratorPtr::StealReference(TImpl::New(TImpl::GetType()));
43 Если (TImpl::Init(NewIter, InSelf) != 0)
45   Возвращает nullptr
48 Возвращает (PyObject*)NewIter.Release()
```

<a id="sym-316403"></a>

## MakeListFromMapIter

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperMap.cpp, строка 53 · function

```
PyObject * MakeListFromMapIter(FPyWrapperMap * InSelf)
```

AST · строки 53–76

```
55 Объявляет — FPyObjectPtr IterObj = FPyObjectPtr::StealReference(MakeMapIter<TImpl>(InSelf));
56 Если (!IterObj)
58   Возвращает nullptr
61 Объявляет — const Py_ssize_t MapLen = FPyWrapperMap::Len(InSelf);
62 Объявляет — FPyObjectPtr ListObj = FPyObjectPtr::StealReference(PyList_New(MapLen));
64 Цикл — for (Py_ssize_t MapIndex = 0; MapIndex < MapLen; ++MapIndex)
66   Объявляет — PyObject* MapItem = PyIter_Next(IterObj);
67   Если (!MapItem)
69     Возвращает nullptr
72   Вызывает PyList_SetItem(ListObj, MapIndex, MapItem)
75 Возвращает ListObj.Release()
```

<a id="sym-316404"></a>

## MakeMapView

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperMap.cpp, строка 80 · function

```
PyObject * MakeMapView(FPyWrapperMap * InSelf)
```

AST · строки 80–96

```
82 Операция — typedef TPyPtr<TImpl> FMapViewPtr;
84 Если (!FPyWrapperMap::ValidateInternalState(InSelf))
86   Возвращает nullptr
89 Объявляет — FMapViewPtr NewView = FMapViewPtr::StealReference(TImpl::New(TImpl::GetType()));
90 Если (TImpl::Init(NewView, InSelf) != 0)
92   Возвращает nullptr
95 Возвращает (PyObject*)NewView.Release()
```

<a id="sym-316405"></a>

## TPyWrapperMapIterator::New

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperMap.cpp, строка 112 · function

```
TImpl * TPyWrapperMapIterator::New(PyTypeObject * InType)
```

AST · строки 112–121

```
114 Объявляет — TImpl* Self = (TImpl*)InType->tp_alloc(InType, 0);
115 Если (Self)
117   Записывает в Self->IterInstance значение nullptr
118   Записывает в Self->IterIndex значение 0
120 Возвращает Self
```

<a id="sym-316406"></a>

## TPyWrapperMapIterator::Free

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperMap.cpp, строка 124 · function

```
void TPyWrapperMapIterator::Free(TImpl * InSelf)
```

AST · строки 124–128

```
126 Вызывает Deinit(InSelf)
127 Вызывает Py_TYPE(InSelf)->tp_free((PyObject*)InSelf)
```

<a id="sym-316407"></a>

## TPyWrapperMapIterator::Init

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperMap.cpp, строка 131 · function

```
int TPyWrapperMapIterator::Init(TImpl * InSelf,FPyWrapperMap * InInstance)
```

AST · строки 131–140

```
133 Вызывает Deinit(InSelf)
135 Вызывает Py_INCREF(InInstance)
136 Записывает в InSelf->IterInstance значение InInstance
137 Записывает в InSelf->IterIndex значение GetElementIndex(InSelf, 0)
139 Возвращает 0
```

<a id="sym-316408"></a>

## TPyWrapperMapIterator::Deinit

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperMap.cpp, строка 143 · function

```
void TPyWrapperMapIterator::Deinit(TImpl * InSelf)
```

AST · строки 143–148

```
145 Вызывает Py_XDECREF(InSelf->IterInstance)
146 Записывает в InSelf->IterInstance значение nullptr
147 Записывает в InSelf->IterIndex значение 0
```

<a id="sym-316409"></a>

## TPyWrapperMapIterator::ValidateInternalState

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperMap.cpp, строка 151 · function

```
bool TPyWrapperMapIterator::ValidateInternalState(TImpl * InSelf)
```

AST · строки 151–160

```
153 Если (!InSelf->IterInstance)
155   Вызывает PyUtil::SetPythonError(PyExc_Exception, Py_TYPE(InSelf), TEXT("Internal Error - IterInstance is null!"))
156   Возвращает false
159 Возвращает true
```

<a id="sym-316410"></a>

## TPyWrapperMapIterator::GetElementIndex

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperMap.cpp, строка 163 · function

```
int32 TPyWrapperMapIterator::GetElementIndex(TImpl * InSelf,int32 InSparseIndex)
```

AST · строки 163–178

```
165 Объявляет — FScriptMapHelper ScriptMapHelper(InSelf->IterInstance->MapProp, InSelf->IterInstance->MapInstance);
166 Объявляет — const int32 SparseCount = ScriptMapHelper.GetMaxIndex();
168 Объявляет — int32 ElementIndex = InSparseIndex;
169 Цикл — for (; ElementIndex < SparseCount; ++ElementIndex)
171   Если (ScriptMapHelper.IsValidIndex(ElementIndex))
173     Выходит из ближайшего цикла или switch — break;
177 Возвращает ElementIndex
```

<a id="sym-316411"></a>

## TPyWrapperMapIterator::GetIter

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperMap.cpp, строка 181 · function

```
PyObject * TPyWrapperMapIterator::GetIter(TImpl * InSelf)
```

AST · строки 181–185

```
183 Вызывает Py_INCREF(InSelf)
184 Возвращает (PyObject*)InSelf
```

<a id="sym-316412"></a>

## TPyWrapperMapIterator::IterNext

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperMap.cpp, строка 188 · function

```
PyObject * TPyWrapperMapIterator::IterNext(TImpl * InSelf)
```

AST · строки 188–214

```
190 Если (!ValidateInternalState(InSelf))
192   Возвращает nullptr
195 Объявляет — FScriptMapHelper ScriptMapHelper(InSelf->IterInstance->MapProp, InSelf->IterInstance->MapInstance);
196 Объявляет — const int32 SparseCount = ScriptMapHelper.GetMaxIndex();
198 Если (InSelf->IterIndex < SparseCount)
200   Объявляет — const int32 ElementIndex = InSelf->IterIndex;
201   Записывает в InSelf->IterIndex значение GetElementIndex(InSelf, InSelf->IterIndex + 1)
203   Если (!ScriptMapHelper.IsValidIndex(ElementIndex))
205     Вызывает PyUtil::SetPythonError(PyExc_IndexError, InSelf, TEXT("Iterator was on an invalid element index! Was the map changed while iterating?"))
206     Возвращает nullptr
209   Возвращает TImpl::GetItem(InSelf, ScriptMapHelper, ElementIndex)
212 Вызывает PyErr_SetObject(PyExc_StopIteration, Py_None)
213 Возвращает nullptr
```

<a id="sym-316413"></a>

## FPyWrapperMapItemIterator::GetType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperMap.cpp, строка 220 · function

```
PyTypeObject * FPyWrapperMapItemIterator::GetType()
```

Применяет унарный оператор & к PyWrapperMapItemIteratorType и возвращает результат.

AST · строки 220–223

```
222 Возвращает &PyWrapperMapItemIteratorType
```

<a id="sym-316414"></a>

## FPyWrapperMapItemIterator::GetItem

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperMap.cpp, строка 225 · function

```
PyObject * FPyWrapperMapItemIterator::GetItem(FPyWrapperMapItemIterator * InSelf,FScriptMapHelper & InScriptMapHelper,const int32 InValidatedInternalIndex)
```

AST · строки 225–242

```
227 Объявляет — FPyObjectPtr PyKeyObj;
228 Если (!PyConversion::PythonizeProperty(InScriptMapHelper.GetKeyProperty(), InScriptMapHelper.GetKeyPtr(InValidatedInternalIndex), PyKeyObj.Get()))
230   Вызывает PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Failed to convert key property '%s' (%s)"), *InScriptMapHelper.GetKeyProperty()->GetName(), *InScriptMapHelper.GetKeyProperty()->GetClass()->GetName()))
231   Возвращает nullptr
234 Объявляет — FPyObjectPtr PyValueObj;
235 Если (!PyConversion::PythonizeProperty(InScriptMapHelper.GetValueProperty(), InScriptMapHelper.GetValuePtr(InValidatedInternalIndex), PyValueObj.Get()))
237   Вызывает PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Failed to convert value property '%s' (%s)"), *InScriptMapHelper.GetValueProperty()->GetName(), *InScriptMapHelper.GetValueProperty()->GetClass()->GetName()))
238   Возвращает nullptr
241 Возвращает PyTuple_Pack(2, PyKeyObj.Get(), PyValueObj.Get())
```

<a id="sym-316415"></a>

## FPyWrapperMapKeyIterator::GetType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperMap.cpp, строка 248 · function

```
PyTypeObject * FPyWrapperMapKeyIterator::GetType()
```

Применяет унарный оператор & к PyWrapperMapKeyIteratorType и возвращает результат.

AST · строки 248–251

```
250 Возвращает &PyWrapperMapKeyIteratorType
```

<a id="sym-316416"></a>

## FPyWrapperMapKeyIterator::GetItem

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperMap.cpp, строка 253 · function

```
PyObject * FPyWrapperMapKeyIterator::GetItem(FPyWrapperMapKeyIterator * InSelf,FScriptMapHelper & InScriptMapHelper,const int32 InValidatedInternalIndex)
```

AST · строки 253–262

```
255 Объявляет — PyObject* PyItemObj = nullptr;
256 Если (!PyConversion::PythonizeProperty(InScriptMapHelper.GetKeyProperty(), InScriptMapHelper.GetKeyPtr(InValidatedInternalIndex), PyItemObj))
258   Вызывает PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Failed to convert key property '%s' (%s)"), *InScriptMapHelper.GetKeyProperty()->GetName(), *InScriptMapHelper.GetKeyProperty()->GetClass()->GetName()))
259   Возвращает nullptr
261 Возвращает PyItemObj
```

<a id="sym-316417"></a>

## FPyWrapperMapValueIterator::GetType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperMap.cpp, строка 268 · function

```
PyTypeObject * FPyWrapperMapValueIterator::GetType()
```

Применяет унарный оператор & к PyWrapperMapValueIteratorType и возвращает результат.

AST · строки 268–271

```
270 Возвращает &PyWrapperMapValueIteratorType
```

<a id="sym-316418"></a>

## FPyWrapperMapValueIterator::GetItem

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperMap.cpp, строка 273 · function

```
PyObject * FPyWrapperMapValueIterator::GetItem(FPyWrapperMapValueIterator * InSelf,FScriptMapHelper & InScriptMapHelper,const int32 InValidatedInternalIndex)
```

AST · строки 273–282

```
275 Объявляет — PyObject* PyItemObj = nullptr;
276 Если (!PyConversion::PythonizeProperty(InScriptMapHelper.GetValueProperty(), InScriptMapHelper.GetValuePtr(InValidatedInternalIndex), PyItemObj))
278   Вызывает PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Failed to convert value property '%s' (%s)"), *InScriptMapHelper.GetValueProperty()->GetName(), *InScriptMapHelper.GetValueProperty()->GetClass()->GetName()))
279   Возвращает nullptr
281 Возвращает PyItemObj
```

<a id="sym-316419"></a>

## TPyWrapperMapView::New

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperMap.cpp, строка 296 · function

```
TImpl * TPyWrapperMapView::New(PyTypeObject * InType)
```

AST · строки 296–304

```
298 Объявляет — TImpl* Self = (TImpl*)InType->tp_alloc(InType, 0);
299 Если (Self)
301   Записывает в Self->ViewInstance значение nullptr
303 Возвращает Self
```

<a id="sym-316420"></a>

## TPyWrapperMapView::Free

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperMap.cpp, строка 307 · function

```
void TPyWrapperMapView::Free(TImpl * InSelf)
```

AST · строки 307–311

```
309 Вызывает Deinit(InSelf)
310 Вызывает Py_TYPE(InSelf)->tp_free((PyObject*)InSelf)
```

<a id="sym-316421"></a>

## TPyWrapperMapView::Init

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperMap.cpp, строка 314 · function

```
int TPyWrapperMapView::Init(TImpl * InSelf,FPyWrapperMap * InInstance)
```

AST · строки 314–322

```
316 Вызывает Deinit(InSelf)
318 Вызывает Py_INCREF(InInstance)
319 Записывает в InSelf->ViewInstance значение InInstance
321 Возвращает 0
```

<a id="sym-316422"></a>

## TPyWrapperMapView::Deinit

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperMap.cpp, строка 325 · function

```
void TPyWrapperMapView::Deinit(TImpl * InSelf)
```

AST · строки 325–329

```
327 Вызывает Py_XDECREF(InSelf->ViewInstance)
328 Записывает в InSelf->ViewInstance значение nullptr
```

<a id="sym-316423"></a>

## TPyWrapperMapView::ValidateInternalState

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperMap.cpp, строка 332 · function

```
bool TPyWrapperMapView::ValidateInternalState(TImpl * InSelf)
```

AST · строки 332–341

```
334 Если (!InSelf->ViewInstance)
336   Вызывает PyUtil::SetPythonError(PyExc_Exception, Py_TYPE(InSelf), TEXT("Internal Error - ViewInstance is null!"))
337   Возвращает false
340 Возвращает true
```

<a id="sym-316424"></a>

## TPyWrapperMapView::Len

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperMap.cpp, строка 344 · function

```
Py_ssize_t TPyWrapperMapView::Len(TImpl * InSelf)
```

AST · строки 344–352

```
346 Если (!ValidateInternalState(InSelf))
348   Возвращает -1
351 Возвращает FPyWrapperMap::Len(InSelf->ViewInstance)
```

<a id="sym-316425"></a>

## FPyWrapperMapItemView::GetType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperMap.cpp, строка 358 · function

```
PyTypeObject * FPyWrapperMapItemView::GetType()
```

Применяет унарный оператор & к PyWrapperMapItemViewType и возвращает результат.

AST · строки 358–361

```
360 Возвращает &PyWrapperMapItemViewType
```

<a id="sym-316426"></a>

## FPyWrapperMapItemView::GetIter

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperMap.cpp, строка 363 · function

```
PyObject * FPyWrapperMapItemView::GetIter(FPyWrapperMapItemView * InSelf)
```

AST · строки 363–371

```
365 Если (!ValidateInternalState(InSelf))
367   Возвращает nullptr
370 Возвращает MakeMapIter<FPyWrapperMapItemIterator>(InSelf->ViewInstance)
```

<a id="sym-316427"></a>

## FPyWrapperMapKeyView::GetType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperMap.cpp, строка 377 · function

```
PyTypeObject * FPyWrapperMapKeyView::GetType()
```

Применяет унарный оператор & к PyWrapperMapKeyViewType и возвращает результат.

AST · строки 377–380

```
379 Возвращает &PyWrapperMapKeyViewType
```

<a id="sym-316428"></a>

## FPyWrapperMapKeyView::GetIter

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperMap.cpp, строка 382 · function

```
PyObject * FPyWrapperMapKeyView::GetIter(FPyWrapperMapKeyView * InSelf)
```

AST · строки 382–390

```
384 Если (!ValidateInternalState(InSelf))
386   Возвращает nullptr
389 Возвращает MakeMapIter<FPyWrapperMapKeyIterator>(InSelf->ViewInstance)
```

<a id="sym-316429"></a>

## FPyWrapperMapValueView::GetType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperMap.cpp, строка 396 · function

```
PyTypeObject * FPyWrapperMapValueView::GetType()
```

Применяет унарный оператор & к PyWrapperMapValueViewType и возвращает результат.

AST · строки 396–399

```
398 Возвращает &PyWrapperMapValueViewType
```

<a id="sym-316430"></a>

## FPyWrapperMapValueView::GetIter

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperMap.cpp, строка 401 · function

```
PyObject * FPyWrapperMapValueView::GetIter(FPyWrapperMapValueView * InSelf)
```

AST · строки 401–409

```
403 Если (!ValidateInternalState(InSelf))
405   Возвращает nullptr
408 Возвращает MakeMapIter<FPyWrapperMapValueIterator>(InSelf->ViewInstance)
```

<a id="sym-316431"></a>

## InitializePyWrapperMap

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperMap.cpp, строка 412 · function

```
void InitializePyWrapperMap(PyGenUtil::FNativePythonModule & ModuleInfo)
```

AST · строки 412–428

```
414 Если (PyType_Ready(&PyWrapperMapType) == 0)
416   Объявляет — static FPyWrapperMapMetaData MetaData;
417   Вызывает FPyWrapperMapMetaData::SetMetaData(&PyWrapperMapType, &MetaData)
418   Вызывает ModuleInfo.AddType(&PyWrapperMapType)
421 Вызывает PyType_Ready(&PyWrapperMapItemIteratorType)
422 Вызывает PyType_Ready(&PyWrapperMapKeyIteratorType)
423 Вызывает PyType_Ready(&PyWrapperMapValueIteratorType)
425 Вызывает PyType_Ready(&PyWrapperMapItemViewType)
426 Вызывает PyType_Ready(&PyWrapperMapKeyViewType)
427 Вызывает PyType_Ready(&PyWrapperMapValueViewType)
```

<a id="sym-316432"></a>

## FPyWrapperMap::New

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperMap.cpp, строка 430 · function

```
FPyWrapperMap * FPyWrapperMap::New(PyTypeObject * InType)
```

AST · строки 430–440

```
432 Объявляет — FPyWrapperMap* Self = (FPyWrapperMap*)FPyWrapperBase::New(InType);
433 Если (Self)
435   Операция — new(&Self->OwnerContext) FPyWrapperOwnerContext()
436   Операция — new(&Self->MapProp) PyUtil::FConstMapPropOnScope()
437   Записывает в Self->MapInstance значение nullptr
439 Возвращает Self
```

<a id="sym-316433"></a>

## FPyWrapperMap::Free

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperMap.cpp, строка 442 · function

```
void FPyWrapperMap::Free(FPyWrapperMap * InSelf)
```

AST · строки 442–449

```
444 Вызывает Deinit(InSelf)
446 Вызывает InSelf->OwnerContext.~FPyWrapperOwnerContext()
447 Вызывает InSelf->MapProp.~TPropOnScope()
448 Вызывает FPyWrapperBase::Free(InSelf)
```

<a id="sym-316434"></a>

## FPyWrapperMap::Init

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperMap.cpp, строка 451 · function

```
int FPyWrapperMap::Init(FPyWrapperMap * InSelf,const PyUtil::FPropertyDef & InKeyDef,const PyUtil::FPropertyDef & InValueDef)
```

AST · строки 451–493

```
453 Вызывает Deinit(InSelf)
455 Объявляет — const int BaseInit = FPyWrapperBase::Init(InSelf);
456 Если (BaseInit != 0)
458   Возвращает BaseInit
461 Объявляет — PyUtil::FPropOnScope MapKeyProp = PyUtil::FPropOnScope::OwnedReference(PyUtil::CreateProperty(InKeyDef, 1));
462 Если (!MapKeyProp)
464   Вызывает PyUtil::SetPythonError(PyExc_Exception, InSelf, TEXT("Map key property was null during init"))
465   Возвращает -1
468 Объявляет — PyUtil::FPropOnScope MapValueProp = PyUtil::FPropOnScope::OwnedReference(PyUtil::CreateProperty(InValueDef, 1));
469 Если (!MapValueProp)
471   Вызывает PyUtil::SetPythonError(PyExc_Exception, InSelf, TEXT("Map value property was null during init"))
472   Возвращает -1
475 Объявляет — PyUtil::FMapPropOnScope MapProp = PyUtil::FMapPropOnScope::OwnedReference(new FMapProperty(FFieldVariant(), PyUtil::DefaultPythonPropertyName));
476 Записывает в MapProp->KeyProp значение MapKeyProp.Release()
477 Записывает в MapProp->ValueProp значение MapValueProp.Release()
481 Объявляет — FArchive Ar;
482 Вызывает MapProp->LinkWithoutChangingOffset(Ar)
485 Объявляет — void* MapValue = FMemory::Malloc(MapProp->GetSize(), MapProp->GetMinAlignment());
486 Вызывает MapProp->InitializeValue(MapValue)
488 Записывает в InSelf->MapProp значение MoveTemp(MapProp)
489 Записывает в InSelf->MapInstance значение MapValue
491 Вызывает FPyWrapperMapFactory::Get().MapInstance(InSelf->MapInstance, InSelf)
492 Возвращает 0
```

<a id="sym-316435"></a>

## FPyWrapperMap::Init

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperMap.cpp, строка 495 · function

```
int FPyWrapperMap::Init(FPyWrapperMap * InSelf,const FPyWrapperOwnerContext & InOwnerContext,const FMapProperty * InProp,void * InValue,const EPyConversionMethod InConversionMethod)
```

AST · строки 495–576

```
497 Вызывает InOwnerContext.AssertValidConversionMethod(InConversionMethod)
499 Вызывает Deinit(InSelf)
501 Объявляет — const int BaseInit = FPyWrapperBase::Init(InSelf);
502 Если (BaseInit != 0)
504   Возвращает BaseInit
507 Вызывает check(InProp && InValue)
509 Объявляет — PyUtil::FConstMapPropOnScope PropToUse;
510 Объявляет — void* MapInstanceToUse = nullptr;
511 Выбор ветви — switch (InConversionMethod)
513   Ветка EPyConversionMethod::Copy
514   Ветка EPyConversionMethod::Steal
516     Объявляет — PyUtil::FPropOnScope MapKeyProp = PyUtil::FPropOnScope::OwnedReference(PyUtil::CreateProperty(InProp->KeyProp, 1));
517     Если (!MapKeyProp)
519       Вызывает PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Failed to create key property from '%s' (%s)"), *InProp->KeyProp->GetName(), *InProp->KeyProp->GetClass()->GetName()))
520       Возвращает -1
523     Объявляет — PyUtil::FPropOnScope MapValueProp = PyUtil::FPropOnScope::OwnedReference(PyUtil::CreateProperty(InProp->ValueProp, 1));
524     Если (!MapValueProp)
526       Вызывает PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Failed to create value property from '%s' (%s)"), *InProp->ValueProp->GetName(), *InProp->ValueProp->GetClass()->GetName()))
527       Возвращает -1
530     Объявляет — PyUtil::FMapPropOnScope MapProp = PyUtil::FMapPropOnScope::OwnedReference(new FMapProperty(FFieldVariant(), PyUtil::DefaultPythonPropertyName));
531     Записывает в MapProp->KeyProp значение MapKeyProp.Release()
532     Записывает в MapProp->ValueProp значение MapValueProp.Release()
536     Объявляет — FArchive Ar;
537     Вызывает MapProp->LinkWithoutChangingOffset(Ar)
540     Записывает в PropToUse значение MoveTemp(MapProp)
542     Записывает в MapInstanceToUse значение FMemory::Malloc(PropToUse->GetSize(), PropToUse->GetMinAlignment())
543     Вызывает PropToUse->InitializeValue(MapInstanceToUse)
544     Если (InConversionMethod == EPyConversionMethod::Steal)
546       Объявляет — FScriptMapHelper SelfScriptMapHelper(PropToUse, MapInstanceToUse);
547       Вызывает SelfScriptMapHelper.MoveAssign(InValue)
549     Иначе
551       Вызывает PropToUse->CopyCompleteValue(MapInstanceToUse, InValue)
554     Выходит из ближайшего цикла или switch — break;
556   Ветка EPyConversionMethod::Reference
558     Записывает в PropToUse значение PyUtil::FConstMapPropOnScope::ExternalReference(InProp)
559     Записывает в MapInstanceToUse значение InValue
561     Выходит из ближайшего цикла или switch — break;
563   Ветка default
564     Вызывает checkf(false, TEXT("Unknown EPyConversionMethod"))
565     Выходит из ближайшего цикла или switch — break;
568 Вызывает check(PropToUse && MapInstanceToUse)
570 Записывает в InSelf->OwnerContext значение InOwnerContext
571 Записывает в InSelf->MapProp значение MoveTemp(PropToUse)
572 Записывает в InSelf->MapInstance значение MapInstanceToUse
574 Вызывает FPyWrapperMapFactory::Get().MapInstance(InSelf->MapInstance, InSelf)
575 Возвращает 0
```

<a id="sym-316436"></a>

## FPyWrapperMap::Deinit

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperMap.cpp, строка 578 · function

```
void FPyWrapperMap::Deinit(FPyWrapperMap * InSelf)
```

AST · строки 578–599

```
580 Если (InSelf->MapInstance)
582   Вызывает FPyWrapperMapFactory::Get().UnmapInstance(InSelf->MapInstance, Py_TYPE(InSelf))
585 Если (InSelf->OwnerContext.HasOwner())
587   Вызывает InSelf->OwnerContext.Reset()
589 Иначе
589   Если (InSelf->MapInstance)
591     Если (InSelf->MapProp)
593       Вызывает InSelf->MapProp->DestroyValue(InSelf->MapInstance)
595     Вызывает FMemory::Free(InSelf->MapInstance)
597 Вызывает InSelf->MapProp.Reset()
598 Записывает в InSelf->MapInstance значение nullptr
```

<a id="sym-316437"></a>

## FPyWrapperMap::ValidateInternalState

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperMap.cpp, строка 601 · function

```
bool FPyWrapperMap::ValidateInternalState(FPyWrapperMap * InSelf)
```

AST · строки 601–616

```
603 Если (!InSelf->MapProp)
605   Вызывает PyUtil::SetPythonError(PyExc_Exception, Py_TYPE(InSelf), TEXT("Internal Error - MapProp is null!"))
606   Возвращает false
609 Если (!InSelf->MapInstance)
611   Вызывает PyUtil::SetPythonError(PyExc_Exception, Py_TYPE(InSelf), TEXT("Internal Error - MapInstance is null!"))
612   Возвращает false
615 Возвращает true
```

<a id="sym-316438"></a>

## FPyWrapperMap::CastPyObject

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperMap.cpp, строка 618 · function

```
FPyWrapperMap * FPyWrapperMap::CastPyObject(PyObject * InPyObject,FPyConversionResult * OutCastResult)
```

AST · строки 618–631

```
620 Вызывает SetOptionalPyConversionResult(FPyConversionResult::Failure(), OutCastResult)
622 Если (PyObject_IsInstance(InPyObject, (PyObject*)&PyWrapperMapType) == 1)
624   Вызывает SetOptionalPyConversionResult(FPyConversionResult::Success(), OutCastResult)
626   Вызывает Py_INCREF(InPyObject)
627   Возвращает (FPyWrapperMap*)InPyObject
630 Возвращает nullptr
```

<a id="sym-316439"></a>

## FPyWrapperMap::CastPyObject

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperMap.cpp, строка 633 · function

```
FPyWrapperMap * FPyWrapperMap::CastPyObject(PyObject * InPyObject,PyTypeObject * InType,const PyUtil::FPropertyDef & InKeyDef,const PyUtil::FPropertyDef & InValueDef,FPyConversionResult * OutCastResult)
```

AST · строки 633–796

```
635 Вызывает SetOptionalPyConversionResult(FPyConversionResult::Failure(), OutCastResult)
637 Если (PyObject_IsInstance(InPyObject, (PyObject*)InType) == 1 && (InType == &PyWrapperMapType || PyObject_IsInstance(InPyObject, (PyObject*)&PyWrapperMapType) == 1))
639   Объявляет — FPyWrapperMap* Self = (FPyWrapperMap*)InPyObject;
641   Если (!ValidateInternalState(Self))
643     Возвращает nullptr
646   Объявляет — const PyUtil::FPropertyDef SelfKeyPropDef = Self->MapProp->KeyProp;
647   Объявляет — const PyUtil::FPropertyDef SelfValuePropDef = Self->MapProp->ValueProp;
648   Если (SelfKeyPropDef == InKeyDef && SelfValuePropDef == InValueDef)
650     Вызывает SetOptionalPyConversionResult(FPyConversionResult::Success(), OutCastResult)
652     Вызывает Py_INCREF(Self)
653     Возвращает Self
656   Объявляет — FPyWrapperMapPtr NewMap = FPyWrapperMapPtr::StealReference(FPyWrapperMap::New(InType));
657   Если (FPyWrapperMap::Init(NewMap, InKeyDef, InValueDef) != 0)
659     Возвращает nullptr
664   Объявляет — const FScriptMapHelper SelfScriptMapHelper(Self->MapProp, Self->MapInstance);
665   Объявляет — FScriptMapHelper NewScriptMapHelper(NewMap->MapProp, NewMap->MapInstance);
667   Объявляет — FString ExportedKey;
668   Объявляет — FString ExportedValue;
669   Цикл — for (FScriptMapHelper::FIterator It(SelfScriptMapHelper); It; ++It)
671     Вызывает ExportedKey.Reset()
672     Если (!SelfScriptMapHelper.GetKeyProperty()->ExportText_Direct(ExportedKey, SelfScriptMapHelper.GetKeyPtr(It), SelfScriptMapHelper.GetKeyPtr(It), nullptr, PPF_None))
674       Вызывает PyUtil::SetPythonError(PyExc_Exception, Self, *FString::Printf(TEXT("Failed to export text for key property '%s' (%s) at index %d"), *SelfScriptMapHelper.GetKeyProperty()->GetName(), *SelfScriptMapHelper.GetKeyProperty()->GetClass()->GetName(), It.GetLogicalIndex()))
675       Возвращает nullptr
678     Вызывает ExportedValue.Reset()
679     Если (!SelfScriptMapHelper.GetValueProperty()->ExportText_Direct(ExportedValue, SelfScriptMapHelper.GetValuePtr(It), SelfScriptMapHelper.GetValuePtr(It), nullptr, PPF_None))
681       Вызывает PyUtil::SetPythonError(PyExc_Exception, Self, *FString::Printf(TEXT("Failed to export text for value property '%s' (%s) at index %d"), *SelfScriptMapHelper.GetValueProperty()->GetName(), *SelfScriptMapHelper.GetValueProperty()->GetClass()->GetName(), It.GetLogicalIndex()))
682       Возвращает nullptr
685     Объявляет — const int32 NewElementIndex = NewScriptMapHelper.AddDefaultValue_Invalid_NeedsRehash();
686     Если (!NewScriptMapHelper.GetKeyProperty()->ImportText_Direct(*ExportedKey, NewScriptMapHelper.GetKeyPtr(NewElementIndex), nullptr, PPF_None))
688       Вызывает PyUtil::SetPythonError(PyExc_Exception, Self, *FString::Printf(TEXT("Failed to import text '%s' key for property '%s' (%s) at index %d"), *ExportedKey, *NewScriptMapHelper.GetKeyProperty()->GetName(), *NewScriptMapHelper.GetKeyProperty()->GetClass()->GetName(), NewElementIndex))
689       Возвращает nullptr
691     Если (!NewScriptMapHelper.GetValueProperty()->ImportText_Direct(*ExportedValue, NewScriptMapHelper.GetValuePtr(NewElementIndex), nullptr, PPF_None))
693       Вызывает PyUtil::SetPythonError(PyExc_Exception, Self, *FString::Printf(TEXT("Failed to import text '%s' value for property '%s' (%s) at index %d"), *ExportedValue, *NewScriptMapHelper.GetValueProperty()->GetName(), *NewScriptMapHelper.GetValueProperty()->GetClass()->GetName(), NewElementIndex))
694       Возвращает nullptr
698   Вызывает NewScriptMapHelper.Rehash()
701   Вызывает SetOptionalPyConversionResult(FPyConversionResult::SuccessWithCoercion(), OutCastResult)
702   Возвращает NewMap.Release()
706 Если (PyUtil::HasLength(InPyObject))
708   Объявляет — const Py_ssize_t SequenceLen = PyObject_Length(InPyObject);
709   Если (SequenceLen != -1)
711     Объявляет — FPyObjectPtr PyObjIter = FPyObjectPtr::StealReference(PyObject_GetIter(InPyObject));
712     Если (PyObjIter)
714       Объявляет — FPyWrapperMapPtr NewMap = FPyWrapperMapPtr::StealReference(FPyWrapperMap::New(InType));
715       Если (FPyWrapperMap::Init(NewMap, InKeyDef, InValueDef) != 0)
717         Возвращает nullptr
720       Объявляет — FScriptMapHelper NewScriptMapHelper(NewMap->MapProp, NewMap->MapInstance);
722       Если (PyUtil::IsMappingType(InPyObject))
725         Цикл — for (Py_ssize_t SequenceIndex = 0; SequenceIndex < SequenceLen; ++SequenceIndex)
727           Объявляет — FPyObjectPtr KeyItem = FPyObjectPtr::StealReference(PyIter_Next(PyObjIter));
728           Если (!KeyItem)
730             Возвращает nullptr
733           Объявляет — FPyObjectPtr ValueItem = FPyObjectPtr::StealReference(PyObject_GetItem(InPyObject, KeyItem));
734           Если (!ValueItem)
736             Возвращает nullptr
739           Объявляет — const int32 NewElementIndex = NewScriptMapHelper.AddDefaultValue_Invalid_NeedsRehash();
740           Если (!PyConversion::NativizeProperty(KeyItem, NewScriptMapHelper.GetKeyProperty(), NewScriptMapHelper.GetKeyPtr(NewElementIndex)))
742             Возвращает nullptr
744           Если (!PyConversion::NativizeProperty(ValueItem, NewScriptMapHelper.GetValueProperty(), NewScriptMapHelper.GetValuePtr(NewElementIndex)))
746             Возвращает nullptr
750       Иначе
753         Цикл — for (Py_ssize_t SequenceIndex = 0; SequenceIndex < SequenceLen; ++SequenceIndex)
755           Объявляет — FPyObjectPtr PairItem = FPyObjectPtr::StealReference(PyIter_Next(PyObjIter));
756           Если (!PairItem)
758             Возвращает nullptr
761           Объявляет — FPyObjectPtr PairSequence = FPyObjectPtr::StealReference(PySequence_Fast(PairItem, ""));
762           Если (!PairSequence)
764             Вызывает PyUtil::SetPythonError(PyExc_TypeError, NewMap.Get(), *FString::Printf(TEXT("Failed to convert item at index %zd to a sequence"), SequenceIndex))
765             Возвращает nullptr
768           Объявляет — const Py_ssize_t PairLen = PySequence_Fast_GET_SIZE(PairSequence.Get());
769           Если (PairLen != 2)
771             Вызывает PyUtil::SetPythonError(PyExc_TypeError, NewMap.Get(), *FString::Printf(TEXT("Failed to convert item at index %zd as it was not a pair (len != 2)"), SequenceIndex))
772             Возвращает nullptr
775           Объявляет — const int32 NewElementIndex = NewScriptMapHelper.AddDefaultValue_Invalid_NeedsRehash();
776           Если (!PyConversion::NativizeProperty(PySequence_Fast_GET_ITEM(PairSequence.Get(), 0), NewScriptMapHelper.GetKeyProperty(), NewScriptMapHelper.GetKeyPtr(NewElementIndex)))
778             Возвращает nullptr
780           Если (!PyConversion::NativizeProperty(PySequence_Fast_GET_ITEM(PairSequence.Get(), 1), NewScriptMapHelper.GetValueProperty(), NewScriptMapHelper.GetValuePtr(NewElementIndex)))
782             Возвращает nullptr
787       Вызывает NewScriptMapHelper.Rehash()
789       Вызывает SetOptionalPyConversionResult(FPyConversionResult::SuccessWithCoercion(), OutCastResult)
790       Возвращает NewMap.Release()
795 Возвращает nullptr
```

<a id="sym-316440"></a>

## FPyWrapperMap::Len

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperMap.cpp, строка 798 · function

```
Py_ssize_t FPyWrapperMap::Len(FPyWrapperMap * InSelf)
```

AST · строки 798–807

```
800 Если (!ValidateInternalState(InSelf))
802   Возвращает -1
805 Объявляет — FScriptMapHelper SelfScriptMapHelper(InSelf->MapProp, InSelf->MapInstance);
806 Возвращает SelfScriptMapHelper.Num()
```

<a id="sym-316441"></a>

## FPyWrapperMap::GetItem

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperMap.cpp, строка 809 · function

```
PyObject * FPyWrapperMap::GetItem(FPyWrapperMap * InSelf,PyObject * InKey)
```

Возвращает результат GetItem с аргументами InSelf, InKey, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 809–812

```
811 Возвращает GetItem(InSelf, InKey, nullptr)
```

<a id="sym-316442"></a>

## FPyWrapperMap::GetItem

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperMap.cpp, строка 814 · function

```
PyObject * FPyWrapperMap::GetItem(FPyWrapperMap * InSelf,PyObject * InKey,PyObject * InDefault)
```

AST · строки 814–854

```
816 Если (!ValidateInternalState(InSelf))
818   Возвращает nullptr
821 Объявляет — PyUtil::FMapKeyOnScope MapKey(InSelf->MapProp);
822 Если (!MapKey.IsValid())
824   Возвращает nullptr
827 Если (!MapKey.SetValue(InKey, *PyUtil::GetErrorContext(InSelf)))
829   Возвращает nullptr
832 Объявляет — FScriptMapHelper SelfScriptMapHelper(InSelf->MapProp, InSelf->MapInstance);
834 Объявляет — const void* ValuePtr = SelfScriptMapHelper.FindValueFromHash(MapKey.GetValue());
835 Если (!ValuePtr)
837   Если (!InDefault)
839     Вызывает PyUtil::SetPythonError(PyExc_KeyError, InSelf, *FString::Printf(TEXT("Key '%s' was not found in the map"), *PyUtil::PyObjectToUEString(InKey)))
840     Возвращает nullptr
843   Вызывает Py_INCREF(InDefault)
844   Возвращает InDefault
847 Объявляет — PyObject* PyItemObj = nullptr;
848 Если (!PyConversion::PythonizeProperty(SelfScriptMapHelper.GetValueProperty(), ValuePtr, PyItemObj))
850   Вызывает PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Failed to convert value property '%s' (%s) for key '%s'"), *SelfScriptMapHelper.GetValueProperty()->GetName(), *SelfScriptMapHelper.GetValueProperty()->GetClass()->GetName(), *PyUtil::PyObjectToUEString(InKey)))
851   Возвращает nullptr
853 Возвращает PyItemObj
```

<a id="sym-316443"></a>

## FPyWrapperMap::SetItem

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperMap.cpp, строка 856 · function

```
int FPyWrapperMap::SetItem(FPyWrapperMap * InSelf,PyObject * InKey,PyObject * InValue)
```

AST · строки 856–896

```
858 Если (!ValidateInternalState(InSelf))
860   Возвращает -1
863 Объявляет — PyUtil::FMapKeyOnScope MapKey(InSelf->MapProp);
864 Если (!MapKey.IsValid())
866   Возвращает -1
869 Если (!MapKey.SetValue(InKey, *PyUtil::GetErrorContext(InSelf)))
871   Возвращает -1
874 Объявляет — FScriptMapHelper SelfScriptMapHelper(InSelf->MapProp, InSelf->MapInstance);
875 Если (InValue)
877   Объявляет — PyUtil::FMapValueOnScope MapValue(InSelf->MapProp);
878   Если (!MapValue.IsValid())
880     Возвращает -1
883   Если (!MapValue.SetValue(InValue, *PyUtil::GetErrorContext(InSelf)))
885     Возвращает -1
888   Вызывает SelfScriptMapHelper.AddPair(MapKey.GetValue(), MapValue.GetValue())
890 Иначе
892   Вызывает SelfScriptMapHelper.RemovePair(MapKey.GetValue())
895 Возвращает 0
```

<a id="sym-316444"></a>

## FPyWrapperMap::SetDefault

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperMap.cpp, строка 898 · function

```
PyObject * FPyWrapperMap::SetDefault(FPyWrapperMap * InSelf,PyObject * InKey,PyObject * InValue)
```

AST · строки 898–945

```
900 Если (!ValidateInternalState(InSelf))
902   Возвращает nullptr
905 Объявляет — PyUtil::FMapKeyOnScope MapKey(InSelf->MapProp);
906 Если (!MapKey.IsValid())
908   Возвращает nullptr
911 Если (!MapKey.SetValue(InKey, *PyUtil::GetErrorContext(InSelf)))
913   Возвращает nullptr
916 Объявляет — FScriptMapHelper SelfScriptMapHelper(InSelf->MapProp, InSelf->MapInstance);
918 Объявляет — const void* ValuePtr = SelfScriptMapHelper.FindValueFromHash(MapKey.GetValue());
919 Если (!ValuePtr)
921   Объявляет — PyUtil::FMapValueOnScope MapValue(InSelf->MapProp);
922   Если (!MapValue.IsValid())
924     Возвращает nullptr
927   Если (InValue && !MapValue.SetValue(InValue, *PyUtil::GetErrorContext(InSelf)))
929     Возвращает nullptr
932   Вызывает SelfScriptMapHelper.AddPair(MapKey.GetValue(), MapValue.GetValue())
934   Записывает в ValuePtr значение SelfScriptMapHelper.FindValueFromHash(MapKey.GetValue())
935   Вызывает check(ValuePtr)
938 Объявляет — PyObject* PyItemObj = nullptr;
939 Если (!PyConversion::PythonizeProperty(SelfScriptMapHelper.GetValueProperty(), ValuePtr, PyItemObj))
941   Вызывает PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Failed to convert value property '%s' (%s) for key '%s'"), *SelfScriptMapHelper.GetValueProperty()->GetName(), *SelfScriptMapHelper.GetValueProperty()->GetClass()->GetName(), *PyUtil::PyObjectToUEString(InKey)))
942   Возвращает nullptr
944 Возвращает PyItemObj
```

<a id="sym-316445"></a>

## FPyWrapperMap::Contains

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperMap.cpp, строка 947 · function

```
int FPyWrapperMap::Contains(FPyWrapperMap * InSelf,PyObject * InKey)
```

AST · строки 947–967

```
949 Если (!ValidateInternalState(InSelf))
951   Возвращает -1
954 Объявляет — PyUtil::FMapKeyOnScope MapKey(InSelf->MapProp);
955 Если (!MapKey.IsValid())
957   Возвращает -1
960 Если (!MapKey.SetValue(InKey, *PyUtil::GetErrorContext(InSelf)))
962   Возвращает -1
965 Объявляет — FScriptMapHelper SelfScriptMapHelper(InSelf->MapProp, InSelf->MapInstance);
966 Возвращает SelfScriptMapHelper.FindValueFromHash(MapKey.GetValue()) ? 1 : 0
```

<a id="sym-316446"></a>

## FPyWrapperMap::Clear

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperMap.cpp, строка 969 · function

```
int FPyWrapperMap::Clear(FPyWrapperMap * InSelf)
```

AST · строки 969–980

```
971 Если (!ValidateInternalState(InSelf))
973   Возвращает -1
976 Объявляет — FScriptMapHelper SelfScriptMapHelper(InSelf->MapProp, InSelf->MapInstance);
977 Вызывает SelfScriptMapHelper.EmptyValues()
979 Возвращает 0
```

<a id="sym-316447"></a>

## FPyWrapperMap::Pop

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperMap.cpp, строка 982 · function

```
PyObject * FPyWrapperMap::Pop(FPyWrapperMap * InSelf,PyObject * InKey,PyObject * InDefault)
```

AST · строки 982–1025

```
984 Если (!ValidateInternalState(InSelf))
986   Возвращает nullptr
989 Объявляет — PyUtil::FMapKeyOnScope MapKey(InSelf->MapProp);
990 Если (!MapKey.IsValid())
992   Возвращает nullptr
995 Если (!MapKey.SetValue(InKey, *PyUtil::GetErrorContext(InSelf)))
997   Возвращает nullptr
1000 Объявляет — FScriptMapHelper SelfScriptMapHelper(InSelf->MapProp, InSelf->MapInstance);
1002 Объявляет — const void* ValuePtr = SelfScriptMapHelper.FindValueFromHash(MapKey.GetValue());
1003 Если (!ValuePtr)
1005   Если (!InDefault)
1007     Вызывает PyUtil::SetPythonError(PyExc_KeyError, InSelf, *FString::Printf(TEXT("Key '%s' was not found in the map"), *PyUtil::PyObjectToUEString(InKey)))
1008     Возвращает nullptr
1011   Вызывает Py_INCREF(InDefault)
1012   Возвращает InDefault
1015 Объявляет — PyObject* PyItemObj = nullptr;
1016 Если (!PyConversion::PythonizeProperty(SelfScriptMapHelper.GetValueProperty(), ValuePtr, PyItemObj))
1018   Вызывает PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Failed to convert value property '%s' (%s) for key '%s'"), *SelfScriptMapHelper.GetValueProperty()->GetName(), *SelfScriptMapHelper.GetValueProperty()->GetClass()->GetName(), *PyUtil::PyObjectToUEString(InKey)))
1019   Возвращает nullptr
1022 Вызывает SelfScriptMapHelper.RemovePair(MapKey.GetValue())
1024 Возвращает PyItemObj
```

<a id="sym-316448"></a>

## FPyWrapperMap::PopItem

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperMap.cpp, строка 1027 · function

```
PyObject * FPyWrapperMap::PopItem(FPyWrapperMap * InSelf)
```

AST · строки 1027–1059

```
1029 Если (!ValidateInternalState(InSelf))
1031   Возвращает nullptr
1034 Объявляет — FScriptMapHelper SelfScriptMapHelper(InSelf->MapProp, InSelf->MapInstance);
1035 Объявляет — const FScriptMapHelper::FIterator It(SelfScriptMapHelper);
1036 Если (It)
1038   Объявляет — FPyObjectPtr PyReturnKey;
1039   Если (!PyConversion::PythonizeProperty(SelfScriptMapHelper.GetKeyProperty(), SelfScriptMapHelper.GetKeyPtr(It), PyReturnKey.Get()))
1041     Вызывает PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Failed to convert key property '%s' (%s) at index 0"), *SelfScriptMapHelper.GetKeyProperty()->GetName(), *SelfScriptMapHelper.GetKeyProperty()->GetClass()->GetName()))
1042     Возвращает nullptr
1045   Объявляет — FPyObjectPtr PyReturnValue;
1046   Если (!PyConversion::PythonizeProperty(SelfScriptMapHelper.GetValueProperty(), SelfScriptMapHelper.GetValuePtr(It), PyReturnValue.Get()))
1048     Вызывает PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Failed to convert value property '%s' (%s) at index 0"), *SelfScriptMapHelper.GetValueProperty()->GetName(), *SelfScriptMapHelper.GetValueProperty()->GetClass()->GetName()))
1049     Возвращает nullptr
1052   Вызывает SelfScriptMapHelper.RemoveAt(It.GetInternalIndex())
1054   Возвращает PyTuple_Pack(2, PyReturnKey.Get(), PyReturnValue.Get())
1057 Вызывает PyUtil::SetPythonError(PyExc_KeyError, InSelf, TEXT("Cannot pop from an empty map"))
1058 Возвращает nullptr
```

<a id="sym-316449"></a>

## FPyWrapperMap::Update

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperMap.cpp, строка 1061 · function

```
int FPyWrapperMap::Update(FPyWrapperMap * InSelf,PyObject * InOther)
```

AST · строки 1061–1086

```
1063 Если (!ValidateInternalState(InSelf))
1065   Возвращает -1
1068 Объявляет — const PyUtil::FPropertyDef SelfKeyDef = InSelf->MapProp->KeyProp;
1069 Объявляет — const PyUtil::FPropertyDef SelfValueDef = InSelf->MapProp->ValueProp;
1070 Объявляет — FPyWrapperMapPtr Other = FPyWrapperMapPtr::StealReference(FPyWrapperMap::CastPyObject(InOther, &PyWrapperMapType, SelfKeyDef, SelfValueDef));
1071 Если (!Other)
1073   Вызывает PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Cannot convert argument (%s) to '%s'"), *PyUtil::GetFriendlyTypename(InOther), *PyUtil::GetFriendlyTypename(InSelf)))
1074   Возвращает -1
1077 Объявляет — FScriptMapHelper SelfScriptMapHelper(InSelf->MapProp, InSelf->MapInstance);
1078 Объявляет — const FScriptMapHelper OtherScriptMapHelper(Other->MapProp, Other->MapInstance);
1080 Цикл — for (FScriptMapHelper::FIterator It(OtherScriptMapHelper); It; ++It)
1082   Вызывает SelfScriptMapHelper.AddPair(OtherScriptMapHelper.GetKeyPtr(It), OtherScriptMapHelper.GetValuePtr(It))
1085 Возвращает 0
```

<a id="sym-316450"></a>

## FPyWrapperMap::Items

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperMap.cpp, строка 1088 · function

```
PyObject * FPyWrapperMap::Items(FPyWrapperMap * InSelf)
```

AST · строки 1088–1091

```
1090 Возвращает MakeListFromMapIter<FPyWrapperMapItemIterator>(InSelf)
```

<a id="sym-316451"></a>

## FPyWrapperMap::Keys

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperMap.cpp, строка 1093 · function

```
PyObject * FPyWrapperMap::Keys(FPyWrapperMap * InSelf)
```

AST · строки 1093–1096

```
1095 Возвращает MakeListFromMapIter<FPyWrapperMapKeyIterator>(InSelf)
```

<a id="sym-316452"></a>

## FPyWrapperMap::Values

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperMap.cpp, строка 1098 · function

```
PyObject * FPyWrapperMap::Values(FPyWrapperMap * InSelf)
```

AST · строки 1098–1101

```
1100 Возвращает MakeListFromMapIter<FPyWrapperMapValueIterator>(InSelf)
```

<a id="sym-316453"></a>

## FPyWrapperMap::FromKeys

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperMap.cpp, строка 1103 · function

```
FPyWrapperMap * FPyWrapperMap::FromKeys(PyObject * InSequence,PyObject * InValue,PyTypeObject * InType)
```

AST · строки 1103–1166

```
1105 Объявляет — const Py_ssize_t SequenceLen = PyObject_Length(InSequence);
1106 Если (SequenceLen <= 0)
1108   Вызывает PyUtil::SetPythonError(PyExc_Exception, InType, *FString::Printf(TEXT("'sequence' (%s) cannot be empty"), *PyUtil::GetFriendlyTypename(InSequence)))
1109   Возвращает nullptr
1112 Объявляет — FPyObjectPtr PySequenceIter = FPyObjectPtr::StealReference(PyObject_GetIter(InSequence));
1113 Если (!PySequenceIter)
1115   Вызывает PyUtil::SetPythonError(PyExc_Exception, InType, *FString::Printf(TEXT("'sequence' (%s) must be iterable"), *PyUtil::GetFriendlyTypename(InSequence)))
1116   Возвращает nullptr
1119 Объявляет — PyUtil::FPropertyDef MapKeyDef;
1120 Объявляет — PyUtil::FPropertyDef MapValueDef;
1121 Если (PyUtil::ValidateContainerTypeParam((PyObject*)Py_TYPE(InValue), MapValueDef, "value", *PyUtil::GetErrorContext(InType)) != 0)
1123   Возвращает nullptr
1126 Объявляет — FPyWrapperMapPtr NewMap;
1127 Цикл — for (Py_ssize_t SequenceIndex = 0; SequenceIndex < SequenceLen; ++SequenceIndex)
1129   Объявляет — FPyObjectPtr PyKeyItem = FPyObjectPtr::StealReference(PyIter_Next(PySequenceIter));
1130   Если (!PyKeyItem)
1132     Возвращает nullptr
1135   Если (!NewMap)
1137     Если (PyUtil::ValidateContainerTypeParam((PyObject*)Py_TYPE(PyKeyItem), MapKeyDef, "sequence[0]", *PyUtil::GetErrorContext(InType)) != 0)
1139       Возвращает nullptr
1142     Записывает в NewMap значение FPyWrapperMapPtr::StealReference(FPyWrapperMap::New(InType))
1143     Если (FPyWrapperMap::Init(NewMap, MapKeyDef, MapValueDef) != 0)
1145       Возвращает nullptr
1149   Объявляет — FScriptMapHelper NewScriptMapHelper(NewMap->MapProp, NewMap->MapInstance);
1151   Объявляет — const int32 NewElementIndex = NewScriptMapHelper.AddDefaultValue_Invalid_NeedsRehash();
1152   Если (!PyConversion::NativizeProperty(PyKeyItem, NewScriptMapHelper.GetKeyProperty(), NewScriptMapHelper.GetKeyPtr(NewElementIndex)))
1154     Возвращает nullptr
1156   Если (!PyConversion::NativizeProperty(InValue, NewScriptMapHelper.GetValueProperty(), NewScriptMapHelper.GetValuePtr(NewElementIndex)))
1158     Возвращает nullptr
1162 Объявляет — FScriptMapHelper NewScriptMapHelper(NewMap->MapProp, NewMap->MapInstance);
1163 Вызывает NewScriptMapHelper.Rehash()
1165 Возвращает NewMap.Release()
```

<a id="sym-316454"></a>

## InitializePyWrapperMapType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperMap.cpp, строка 1168 · function

```
PyTypeObject InitializePyWrapperMapType()
```

AST с фрагментами · строки 1168–1518

```
1170 Операция — struct FFuncs { static PyObject* New(PyTypeObject* InType, PyObject* InArgs, PyObject* InKwds) { return (PyObject*)FPyWrapperMap::New(InType); } static void Dealloc(FPyWrapperMap* InSelf) { FPyWrapperMap::Free(InSelf); } static int Init(FPyWrapperMap* InSelf, PyObject* InArgs, PyObject* InKwds) { PyObject* PyKeyObj = nullptr; PyObject* PyValueObj = nullptr; static const char *ArgsKwdList[] = { "key", "value", nullptr }; if (!PyArg_ParseTupleAndKeywords(InArgs, InKwds, "OO:call", (char**)ArgsKwdList, &PyKeyObj, &PyValueObj)) { return -1; } PyUtil::FPropertyDef MapKeyDef; const int ValidateKeyResult = PyUtil::ValidateContainerTypeParam(PyKeyObj, MapKeyDef, "key", *PyUtil::GetErrorContext(Py_TYPE(InSelf))); if (ValidateKeyResult != 0) { return ValidateKeyResult; } PyUtil::FPropertyDef MapValueDef; const int ValidateValueResult = PyUtil::ValidateContainerTypeParam(PyValueObj, MapValueDef, "value", *PyUtil::GetErrorContext(Py_TYPE(InSelf))); if (ValidateValueResult != 0) { return ValidateValueResult; } return FPyWrapperMap::Init(InSelf, MapKeyDef, MapValueDef); } static PyObject* Str(FPyWrapperMap* InSelf) { if (!FPyWrapperMap::ValidateInternalState(InSelf)) { return nullptr; } const FScriptMapHelper SelfScriptMapHelper(InSelf->MapProp, InSelf->MapInstance); FString ExportedMap; for (FScriptMapHelper::FIterator It(SelfScriptMapHelper); It; ++It) { if (It.GetLogicalIndex() > 0) { ExportedMap += TEXT(", "); } ExportedMap += PyUtil::GetFriendlyPropertyValue(SelfScriptMapHelper.GetKeyProperty(), SelfScriptMapHelper.GetKeyPtr(It), PPF_Delimited | PPF_IncludeTransient); ExportedMap += TEXT(": "); ExportedMap += PyUtil::GetFriendlyPropertyValue(SelfScriptMapHelper.GetValueProperty(), SelfScriptMapHelper.GetValuePtr(It), PPF_Delimited | PPF_IncludeTransient); } return PyUnicode_FromFormat("{%s}", TCHAR_TO_UTF8(*ExportedMap)); } static PyObject* RichCmp(FPyWrapperMap* InSelf, PyObject* InOther, int InOp) { if (!FPyWrapperMap::ValidateInternalState(InSelf)) { return nullptr; } const PyUtil::FPropertyDef SelfKeyDef = InSelf->MapProp->KeyProp; const PyUtil::FPropertyDef SelfValueDef = InSelf->MapProp->ValueProp; FPyWrapperMapPtr Other = FPyWrapperMapPtr::StealReference(FPyWrapperMap::CastPyObject(InOther, &PyWrapperMapType, SelfKeyDef, SelfValueDef)); if (!Other) { Py_INCREF(Py_NotImplemented); return Py_NotImplemented; } if (InOp != Py_EQ && InOp != Py_NE) { PyUtil::SetPythonError(PyExc_TypeError, InSelf, TEXT("Only == and != comparison is supported")); return nullptr; } const bool bIsIdentical = InSelf->MapProp->Identical(InSelf->MapInstance, Other->MapInstance, PPF_None); return PyBool_FromLong(InOp == Py_EQ ? bIsIdentical : !bIsIdentical); } static PyUtil::FPyHashType Hash(FPyWrapperMap* InSelf) { if (!FPyWrapperMap::ValidateInternalState(InSelf)) { return -1; } if (InSelf->MapProp->HasAnyPropertyFlags(CPF_HasGetValueTypeHash)) { const uint32 MapHash = InSelf->MapProp->GetValueTypeHash(InSelf->MapInstance); return (PyUtil::FPyHashType)(MapHash != -1 ? MapHash : 0); } PyUtil::SetPythonError(PyExc_Exception, InSelf, TEXT("Type cannot be hashed")); return -1; } static PyObject* GetIter(FPyWrapperMap* InSelf) { return MakeMapIter<FPyWrapperMapKeyIterator>(InSelf); } }
1282 Операция — struct FSequenceFuncs { static int Contains(FPyWrapperMap* InSelf, PyObject* InValue) { return FPyWrapperMap::Contains(InSelf, InValue); } }
1290 Операция — struct FMappingFuncs { static Py_ssize_t Len(FPyWrapperMap* InSelf) { return FPyWrapperMap::Len(InSelf); } static PyObject* GetItem(FPyWrapperMap* InSelf, PyObject* InKey) { return FPyWrapperMap::GetItem(InSelf, InKey); } static int SetItem(FPyWrapperMap* InSelf, PyObject* InKey, PyObject* InValue) { return FPyWrapperMap::SetItem(InSelf, InKey, InValue); } }
1308 Операция — struct FMethods { // This is for type hinting, to make the class appears as a generic (https://peps.python.org/pep-0560/) and support hinting like 'm: unreal.Map[int, str] = unreal.Map(int, str)' static PyObject* GetClassItem(PyObject* Type, PyObject* Item) { Py_INCREF(Type); return Type; } static PyObject* Cast(PyTypeObject* InType, PyObject* InArgs, PyObject* InKwds) { PyObject* PyKeyObj = nullptr; PyObject* PyValueObj = nullptr; PyObject* PyObj = nullptr; static const char *ArgsKwdList[] = { "key", "value", "obj", nullptr }; if (PyArg_ParseTupleAndKeywords(InArgs, InKwds, "OOO:call", (char**)ArgsKwdList, &PyKeyObj, &PyValueObj, &PyObj)) { PyUtil::FPropertyDef MapKeyDef; if (PyUtil::ValidateContainerTypeParam(PyKeyObj, MapKeyDef, "key", *PyUtil::GetErrorContext(InType)) != 0) { return nullptr; } PyUtil::FPropertyDef MapValueDef; if (PyUtil::ValidateContainerTypeParam(PyValueObj, MapValueDef, "value", *PyUtil::GetErrorContext(InType)) != 0) { return nullptr; } PyObject* PyCastResult = (PyObject*)FPyWrapperMap::CastPyObject(PyObj, InType, MapKeyDef, MapValueDef); if (!PyCastResult) { PyUtil::SetPythonError(PyExc_TypeError, InType, *FString::Printf(TEXT("Cannot cast type '%s' to '%s'"), *PyUtil::GetFriendlyTypename(PyObj), *PyUtil::GetFriendlyTypename(InType))); } return PyCastResult; } return nullptr; } static PyObject* Copy(FPyWrapperMap* InSelf) { if (!FPyWrapperMap::ValidateInternalState(InSelf)) { return nullptr; } return (PyObject*)FPyWrapperMapFactory::Get().CreateInstance(InSelf->MapInstance, InSelf->MapProp, FPyWrapperOwnerContext(), EPyConversionMethod::Copy); } static PyObject* Clear(FPyWrapperMap* InSelf) { if (FPyWrapperMap::Clear(InSelf) != 0) { return nullptr; } Py_RETURN_NONE; } static PyObject* FromKeys(PyTypeObject* InType, PyObject* InArgs, PyObject* InKwds) { PyObject* PySequenceObj = nullptr; PyObject* PyValueObj = nullptr; static const char *ArgsKwdList[] = { "sequence", "value", nullptr }; if (!PyArg_ParseTupleAndKeywords(InArgs, InKwds, "O|O:fromkeys", (char**)ArgsKwdList, &PySequenceObj, &PyValueObj)) { return nullptr; } return (PyObject*)FPyWrapperMap::FromKeys(PySequenceObj, PyValueObj ? PyValueObj : Py_None, InType); } static PyObject* Get(FPyWrapperMap* InSelf, PyObject* InArgs, PyObject* InKwds) { PyObject* PyKeyObj = nullptr; PyObject* PyDefaultObj = nullptr; static const char *ArgsKwdList[] = { "key", "default", nullptr }; if (!PyArg_ParseTupleAndKeywords(InArgs, InKwds, "O|O:get", (char**)ArgsKwdList, &PyKeyObj, &PyDefaultObj)) { return nullptr; } return FPyWrapperMap::GetItem(InSelf, PyKeyObj, PyDefaultObj ? PyDefaultObj : Py_None); } static PyObject* SetDefault(FPyWrapperMap* InSelf, PyObject* InArgs, PyObject* InKwds) { PyObject* PyKeyObj = nullptr; PyObject* PyDefaultObj = nullptr; static const char *ArgsKwdList[] = { "key", "default", nullptr }; if (!PyArg_ParseTupleAndKeywords(InArgs, InKwds, "O|O:setdefault", (char**)ArgsKwdList, &PyKeyObj, &PyDefaultObj)) { return nullptr; } return FPyWrapperMap::SetDefault(InSelf, PyKeyObj, PyDefaultObj); } static PyObject* Pop(FPyWrapperMap* InSelf, PyObject* InArgs, PyObject* InKwds) { PyObject* PyKeyObj = nullptr; PyObject* PyDefaultObj = nullptr; static const char *ArgsKwdList[] = { "key", "default", nullptr }; if (!PyArg_ParseTupleAndKeywords(InArgs, InKwds, "O|O:pop", (char**)ArgsKwdList, &PyKeyObj, &PyDefaultObj)) { return nullptr; } return FPyWrapperMap::Pop(InSelf, PyKeyObj, PyDefaultObj); } static PyObject* PopItem(FPyWrapperMap* InSelf) { return FPyWrapperMap::PopItem(InSelf); } static PyObject* Update(FPyWrapperMap* InSelf, PyObject* InArgs, PyObject* InKwds) { PyObject* PyObj = nullptr; if (!PyArg_ParseTuple(InArgs, "|O:update", &PyObj)) { return nullptr; } if (PyObj && FPyWrapperMap::Update(InSelf, PyObj) != 0) { return nullptr; } if (InKwds && FPyWrapperMap::Update(InSelf, InKwds) != 0) { return nullptr; } Py_RETURN_NONE; } static PyObject* Items(FPyWrapperMap* InSelf) { return MakeMapView<FPyWrapperMapItemView>(InSelf); } static PyObject* Keys(FPyWrapperMap* InSelf) { return MakeMapView<FPyWrapperMapKeyView>(InSelf); } static PyObject* Values(FPyWrapperMap* InSelf) { return MakeMapView<FPyWrapperMapValueView>(InSelf); } }
1468 Объявляет — static PyMethodDef PyMethods[] = { { "__class_getitem__", PyCFunctionCast(FMethods::GetClassItem), METH_O|METH_CLASS, "__class_getitem__(cls, item) -- implemented for type hinting purpose only" }, { "cast", PyCFunctionCast(&FMethods::Cast), METH_VARARGS | METH_KEYWORDS | METH_CLASS, "cast(cls, key: Type[_KeyType], value: Type[_ValueType], obj: object) -> Map[_KeyType, _ValueType] -- cast the given object to this Unreal map type" }, { "__copy__", PyCFunctionCast(&FMethods::Copy), METH_NOARGS, "__copy__(self) -> Map[_KeyType, _ValueType] -- copy this Unreal map" }, { "copy", PyCFunctionCast(&FMethods::Copy), METH_NOARGS, "copy(self) -> Map[_KeyType, _ValueType] -- copy this Unreal map" }, { "clear", PyCFunctionCast(&FMethods::Clear), METH_NOARGS, "clear(self) -> None -- remove all items from this Unreal map" }, { "fromkeys", PyCFunctionCast(&FMethods::FromKeys), METH_VARARGS | METH_KEYWORDS | METH_CLASS, "fromkeys(cls, sequence: Iterable[_KeyType], value: _ValueType) -> Map[_KeyType, _ValueType] -- returns a new Unreal map of keys from the sequence using the given value (types are inferred)" }, { "get", PyCFunctionCast(&FMethods::Get), METH_VARARGS | METH_KEYWORDS, "get(self, key: _KeyType, default: _ValueType=...) -> _ValueType -- x[key] if key in x, otherwise default" }, { "setdefault", PyCFunctionCast(&FMethods::SetDefault), METH_VARARGS | METH_KEYWORDS, "setdefault(self, key: _KeyType, default: _ValueType=...) -> _ValueType -- set key to default if key not in x and return the value of key" }, { "pop", PyCFunctionCast(&FMethods::Pop), METH_VARARGS | METH_KEYWORDS, "pop(self, key: _KeyType, default: _ValueType=...) -> _ValueType -- remove key and return its value, or default if key not present, or raise KeyError if no default" }, { "popitem", PyCFunctionCast(&FMethods::PopItem), METH_NOARGS, "popitem(self) -> Tuple[_KeyType, _ValueType] -- remove and return an arbitrary pair from this Unreal map, or raise KeyError if the map is empty" }, { "update", PyCFunctionCast(&FMethods::Update), METH_VARARGS | METH_KEYWORDS, "update(self, pairs: Union[Mapping[_KeyType, _ValueType], Iterable[Tuple[_KeyType, _ValueType]], Iterable[List[Union[_KeyType, _ValueType]]]]) -> None -- update this Unreal map from the given mapping or sequence pairs type or key->value arguments" }, { "items", PyCFunctionCast(&FMethods::Items), METH_NOARGS, "items(self) -> ItemsView[_KeyType, _ValueType] -- a set-like view of the key->value pairs of this Unreal map" }, { "keys", PyCFunctionCast(&FMethods::Keys), METH_NOARGS, "keys(self) -> KeysView[_KeyType] -- a set-like view of the keys of this Unreal map" }, { "values", PyCFunctionCast(&FMethods::Values), METH_NOARGS, "values(self) -> ValuesView[_ValueType] -- a view of the values of this Unreal map" }, { nullptr, nullptr, 0, nullptr } };
1486 Объявляет — PyTypeObject PyType = { PyVarObject_HEAD_INIT(nullptr, 0) "Map", /* tp_name */ sizeof(FPyWrapperMap), /* tp_basicsize */ };
1492 Записывает в PyType.tp_base значение &PyWrapperBaseType
1493 Записывает в PyType.tp_new значение (newfunc)&FFuncs::New
1494 Записывает в PyType.tp_dealloc значение (destructor)&FFuncs::Dealloc
1495 Записывает в PyType.tp_init значение (initproc)&FFuncs::Init
1496 Записывает в PyType.tp_str значение (reprfunc)&FFuncs::Str
1497 Записывает в PyType.tp_richcompare значение (richcmpfunc)&FFuncs::RichCmp
1498 Записывает в PyType.tp_hash значение (hashfunc)&FFuncs::Hash
1499 Записывает в PyType.tp_iter значение (getiterfunc)&FFuncs::GetIter
1501 Записывает в PyType.tp_methods значение PyMethods
1503 Записывает в PyType.tp_flags значение Py_TPFLAGS_DEFAULT
1504 Записывает в PyType.tp_doc значение "Type for all Unreal exposed map instances"
1506 Объявляет — static PySequenceMethods PySequence;
1507 Записывает в PySequence.sq_contains значение (objobjproc)&FSequenceFuncs::Contains
1509 Объявляет — static PyMappingMethods PyMapping;
1510 Записывает в PyMapping.mp_length значение (lenfunc)&FMappingFuncs::Len
1511 Записывает в PyMapping.mp_subscript значение (binaryfunc)&FMappingFuncs::GetItem
1512 Записывает в PyMapping.mp_ass_subscript значение (objobjargproc)&FMappingFuncs::SetItem
1514 Записывает в PyType.tp_as_sequence значение &PySequence
1515 Записывает в PyType.tp_as_mapping значение &PyMapping
1517 Возвращает PyType
```

<a id="sym-316455"></a>

## InitializePyWrapperMapType::FFuncs::New

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperMap.cpp, строка 1172 · function

```
PyObject * InitializePyWrapperMapType::FFuncs::New(PyTypeObject * InType,PyObject * InArgs,PyObject * InKwds)
```

AST · строки 1172–1175

```
1174 Возвращает (PyObject*)FPyWrapperMap::New(InType)
```

<a id="sym-316456"></a>

## InitializePyWrapperMapType::FFuncs::Dealloc

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperMap.cpp, строка 1177 · function

```
void InitializePyWrapperMapType::FFuncs::Dealloc(FPyWrapperMap * InSelf)
```

Передаёт управление FPyWrapperMap::Free с аргументами InSelf. Сам вызов записан как отдельная инструкция.

AST · строки 1177–1180

```
1179 Вызывает FPyWrapperMap::Free(InSelf)
```

<a id="sym-316457"></a>

## InitializePyWrapperMapType::FFuncs::Init

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperMap.cpp, строка 1182 · function

```
int InitializePyWrapperMapType::FFuncs::Init(FPyWrapperMap * InSelf,PyObject * InArgs,PyObject * InKwds)
```

AST · строки 1182–1208

```
1184 Объявляет — PyObject* PyKeyObj = nullptr;
1185 Объявляет — PyObject* PyValueObj = nullptr;
1187 Объявляет — static const char *ArgsKwdList[] = { "key", "value", nullptr };
1188 Если (!PyArg_ParseTupleAndKeywords(InArgs, InKwds, "OO:call", (char**)ArgsKwdList, &PyKeyObj, &PyValueObj))
1190   Возвращает -1
1193 Объявляет — PyUtil::FPropertyDef MapKeyDef;
1194 Объявляет — const int ValidateKeyResult = PyUtil::ValidateContainerTypeParam(PyKeyObj, MapKeyDef, "key", *PyUtil::GetErrorContext(Py_TYPE(InSelf)));
1195 Если (ValidateKeyResult != 0)
1197   Возвращает ValidateKeyResult
1200 Объявляет — PyUtil::FPropertyDef MapValueDef;
1201 Объявляет — const int ValidateValueResult = PyUtil::ValidateContainerTypeParam(PyValueObj, MapValueDef, "value", *PyUtil::GetErrorContext(Py_TYPE(InSelf)));
1202 Если (ValidateValueResult != 0)
1204   Возвращает ValidateValueResult
1207 Возвращает FPyWrapperMap::Init(InSelf, MapKeyDef, MapValueDef)
```

<a id="sym-316458"></a>

## InitializePyWrapperMapType::FFuncs::Str

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperMap.cpp, строка 1210 · function

```
PyObject * InitializePyWrapperMapType::FFuncs::Str(FPyWrapperMap * InSelf)
```

AST · строки 1210–1231

```
1212 Если (!FPyWrapperMap::ValidateInternalState(InSelf))
1214   Возвращает nullptr
1217 Объявляет — const FScriptMapHelper SelfScriptMapHelper(InSelf->MapProp, InSelf->MapInstance);
1219 Объявляет — FString ExportedMap;
1220 Цикл — for (FScriptMapHelper::FIterator It(SelfScriptMapHelper); It; ++It)
1222   Если (It.GetLogicalIndex() > 0)
1224     Обновляет ExportedMap операцией += с TEXT(", ")
1226   Обновляет ExportedMap операцией += с PyUtil::GetFriendlyPropertyValue(SelfScriptMapHelper.GetKeyProperty(), SelfScriptMapHelper.GetKeyPtr(It), PPF_Delimited | PPF_IncludeTransient)
1227   Обновляет ExportedMap операцией += с TEXT(": ")
1228   Обновляет ExportedMap операцией += с PyUtil::GetFriendlyPropertyValue(SelfScriptMapHelper.GetValueProperty(), SelfScriptMapHelper.GetValuePtr(It), PPF_Delimited | PPF_IncludeTransient)
1230 Возвращает PyUnicode_FromFormat("{%s}", TCHAR_TO_UTF8(*ExportedMap))
```

<a id="sym-316459"></a>

## InitializePyWrapperMapType::FFuncs::RichCmp

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperMap.cpp, строка 1233 · function

```
PyObject * InitializePyWrapperMapType::FFuncs::RichCmp(FPyWrapperMap * InSelf,PyObject * InOther,int InOp)
```

AST · строки 1233–1257

```
1235 Если (!FPyWrapperMap::ValidateInternalState(InSelf))
1237   Возвращает nullptr
1240 Объявляет — const PyUtil::FPropertyDef SelfKeyDef = InSelf->MapProp->KeyProp;
1241 Объявляет — const PyUtil::FPropertyDef SelfValueDef = InSelf->MapProp->ValueProp;
1242 Объявляет — FPyWrapperMapPtr Other = FPyWrapperMapPtr::StealReference(FPyWrapperMap::CastPyObject(InOther, &PyWrapperMapType, SelfKeyDef, SelfValueDef));
1243 Если (!Other)
1245   Вызывает Py_INCREF(Py_NotImplemented)
1246   Возвращает Py_NotImplemented
1249 Если (InOp != Py_EQ && InOp != Py_NE)
1251   Вызывает PyUtil::SetPythonError(PyExc_TypeError, InSelf, TEXT("Only == and != comparison is supported"))
1252   Возвращает nullptr
1255 Объявляет — const bool bIsIdentical = InSelf->MapProp->Identical(InSelf->MapInstance, Other->MapInstance, PPF_None);
1256 Возвращает PyBool_FromLong(InOp == Py_EQ ? bIsIdentical : !bIsIdentical)
```

<a id="sym-316460"></a>

## InitializePyWrapperMapType::FFuncs::Hash

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperMap.cpp, строка 1259 · function

```
PyUtil::FPyHashType InitializePyWrapperMapType::FFuncs::Hash(FPyWrapperMap * InSelf)
```

AST · строки 1259–1274

```
1261 Если (!FPyWrapperMap::ValidateInternalState(InSelf))
1263   Возвращает -1
1266 Если (InSelf->MapProp->HasAnyPropertyFlags(CPF_HasGetValueTypeHash))
1268   Объявляет — const uint32 MapHash = InSelf->MapProp->GetValueTypeHash(InSelf->MapInstance);
1269   Возвращает (PyUtil::FPyHashType)(MapHash != -1 ? MapHash : 0)
1272 Вызывает PyUtil::SetPythonError(PyExc_Exception, InSelf, TEXT("Type cannot be hashed"))
1273 Возвращает -1
```

<a id="sym-316461"></a>

## InitializePyWrapperMapType::FFuncs::GetIter

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperMap.cpp, строка 1276 · function

```
PyObject * InitializePyWrapperMapType::FFuncs::GetIter(FPyWrapperMap * InSelf)
```

AST · строки 1276–1279

```
1278 Возвращает MakeMapIter<FPyWrapperMapKeyIterator>(InSelf)
```

<a id="sym-316462"></a>

## InitializePyWrapperMapType::FSequenceFuncs::Contains

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperMap.cpp, строка 1284 · function

```
int InitializePyWrapperMapType::FSequenceFuncs::Contains(FPyWrapperMap * InSelf,PyObject * InValue)
```

Возвращает результат FPyWrapperMap::Contains с аргументами InSelf, InValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1284–1287

```
1286 Возвращает FPyWrapperMap::Contains(InSelf, InValue)
```

<a id="sym-316463"></a>

## InitializePyWrapperMapType::FMappingFuncs::Len

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperMap.cpp, строка 1292 · function

```
Py_ssize_t InitializePyWrapperMapType::FMappingFuncs::Len(FPyWrapperMap * InSelf)
```

Возвращает результат FPyWrapperMap::Len с аргументами InSelf. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1292–1295

```
1294 Возвращает FPyWrapperMap::Len(InSelf)
```

<a id="sym-316464"></a>

## InitializePyWrapperMapType::FMappingFuncs::GetItem

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperMap.cpp, строка 1297 · function

```
PyObject * InitializePyWrapperMapType::FMappingFuncs::GetItem(FPyWrapperMap * InSelf,PyObject * InKey)
```

Возвращает результат FPyWrapperMap::GetItem с аргументами InSelf, InKey. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1297–1300

```
1299 Возвращает FPyWrapperMap::GetItem(InSelf, InKey)
```

<a id="sym-316465"></a>

## InitializePyWrapperMapType::FMappingFuncs::SetItem

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperMap.cpp, строка 1302 · function

```
int InitializePyWrapperMapType::FMappingFuncs::SetItem(FPyWrapperMap * InSelf,PyObject * InKey,PyObject * InValue)
```

Возвращает результат FPyWrapperMap::SetItem с аргументами InSelf, InKey, InValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1302–1305

```
1304 Возвращает FPyWrapperMap::SetItem(InSelf, InKey, InValue)
```

<a id="sym-316466"></a>

## InitializePyWrapperMapType::FMethods::GetClassItem

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperMap.cpp, строка 1311 · function

```
PyObject * InitializePyWrapperMapType::FMethods::GetClassItem(PyObject * Type,PyObject * Item)
```

AST · строки 1311–1315

```
1313 Вызывает Py_INCREF(Type)
1314 Возвращает Type
```

<a id="sym-316467"></a>

## InitializePyWrapperMapType::FMethods::Cast

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperMap.cpp, строка 1317 · function

```
PyObject * InitializePyWrapperMapType::FMethods::Cast(PyTypeObject * InType,PyObject * InArgs,PyObject * InKwds)
```

AST · строки 1317–1347

```
1319 Объявляет — PyObject* PyKeyObj = nullptr;
1320 Объявляет — PyObject* PyValueObj = nullptr;
1321 Объявляет — PyObject* PyObj = nullptr;
1323 Объявляет — static const char *ArgsKwdList[] = { "key", "value", "obj", nullptr };
1324 Если (PyArg_ParseTupleAndKeywords(InArgs, InKwds, "OOO:call", (char**)ArgsKwdList, &PyKeyObj, &PyValueObj, &PyObj))
1326   Объявляет — PyUtil::FPropertyDef MapKeyDef;
1327   Если (PyUtil::ValidateContainerTypeParam(PyKeyObj, MapKeyDef, "key", *PyUtil::GetErrorContext(InType)) != 0)
1329     Возвращает nullptr
1332   Объявляет — PyUtil::FPropertyDef MapValueDef;
1333   Если (PyUtil::ValidateContainerTypeParam(PyValueObj, MapValueDef, "value", *PyUtil::GetErrorContext(InType)) != 0)
1335     Возвращает nullptr
1338   Объявляет — PyObject* PyCastResult = (PyObject*)FPyWrapperMap::CastPyObject(PyObj, InType, MapKeyDef, MapValueDef);
1339   Если (!PyCastResult)
1341     Вызывает PyUtil::SetPythonError(PyExc_TypeError, InType, *FString::Printf(TEXT("Cannot cast type '%s' to '%s'"), *PyUtil::GetFriendlyTypename(PyObj), *PyUtil::GetFriendlyTypename(InType)))
1343   Возвращает PyCastResult
1346 Возвращает nullptr
```

<a id="sym-316468"></a>

## InitializePyWrapperMapType::FMethods::Copy

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperMap.cpp, строка 1349 · function

```
PyObject * InitializePyWrapperMapType::FMethods::Copy(FPyWrapperMap * InSelf)
```

AST · строки 1349–1357

```
1351 Если (!FPyWrapperMap::ValidateInternalState(InSelf))
1353   Возвращает nullptr
1356 Возвращает (PyObject*)FPyWrapperMapFactory::Get().CreateInstance(InSelf->MapInstance, InSelf->MapProp, FPyWrapperOwnerContext(), EPyConversionMethod::Copy)
```

<a id="sym-316469"></a>

## InitializePyWrapperMapType::FMethods::Clear

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperMap.cpp, строка 1359 · function

```
PyObject * InitializePyWrapperMapType::FMethods::Clear(FPyWrapperMap * InSelf)
```

AST · строки 1359–1367

```
1361 Если (FPyWrapperMap::Clear(InSelf) != 0)
1363   Возвращает nullptr
1366 Операция — Py_RETURN_NONE
```

<a id="sym-316470"></a>

## InitializePyWrapperMapType::FMethods::FromKeys

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperMap.cpp, строка 1369 · function

```
PyObject * InitializePyWrapperMapType::FMethods::FromKeys(PyTypeObject * InType,PyObject * InArgs,PyObject * InKwds)
```

AST · строки 1369–1381

```
1371 Объявляет — PyObject* PySequenceObj = nullptr;
1372 Объявляет — PyObject* PyValueObj = nullptr;
1374 Объявляет — static const char *ArgsKwdList[] = { "sequence", "value", nullptr };
1375 Если (!PyArg_ParseTupleAndKeywords(InArgs, InKwds, "O|O:fromkeys", (char**)ArgsKwdList, &PySequenceObj, &PyValueObj))
1377   Возвращает nullptr
1380 Возвращает (PyObject*)FPyWrapperMap::FromKeys(PySequenceObj, PyValueObj ? PyValueObj : Py_None, InType)
```

<a id="sym-316471"></a>

## InitializePyWrapperMapType::FMethods::Get

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperMap.cpp, строка 1383 · function

```
PyObject * InitializePyWrapperMapType::FMethods::Get(FPyWrapperMap * InSelf,PyObject * InArgs,PyObject * InKwds)
```

AST · строки 1383–1395

```
1385 Объявляет — PyObject* PyKeyObj = nullptr;
1386 Объявляет — PyObject* PyDefaultObj = nullptr;
1388 Объявляет — static const char *ArgsKwdList[] = { "key", "default", nullptr };
1389 Если (!PyArg_ParseTupleAndKeywords(InArgs, InKwds, "O|O:get", (char**)ArgsKwdList, &PyKeyObj, &PyDefaultObj))
1391   Возвращает nullptr
1394 Возвращает FPyWrapperMap::GetItem(InSelf, PyKeyObj, PyDefaultObj ? PyDefaultObj : Py_None)
```

<a id="sym-316472"></a>

## InitializePyWrapperMapType::FMethods::SetDefault

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperMap.cpp, строка 1397 · function

```
PyObject * InitializePyWrapperMapType::FMethods::SetDefault(FPyWrapperMap * InSelf,PyObject * InArgs,PyObject * InKwds)
```

AST · строки 1397–1409

```
1399 Объявляет — PyObject* PyKeyObj = nullptr;
1400 Объявляет — PyObject* PyDefaultObj = nullptr;
1402 Объявляет — static const char *ArgsKwdList[] = { "key", "default", nullptr };
1403 Если (!PyArg_ParseTupleAndKeywords(InArgs, InKwds, "O|O:setdefault", (char**)ArgsKwdList, &PyKeyObj, &PyDefaultObj))
1405   Возвращает nullptr
1408 Возвращает FPyWrapperMap::SetDefault(InSelf, PyKeyObj, PyDefaultObj)
```

<a id="sym-316473"></a>

## InitializePyWrapperMapType::FMethods::Pop

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperMap.cpp, строка 1411 · function

```
PyObject * InitializePyWrapperMapType::FMethods::Pop(FPyWrapperMap * InSelf,PyObject * InArgs,PyObject * InKwds)
```

AST · строки 1411–1423

```
1413 Объявляет — PyObject* PyKeyObj = nullptr;
1414 Объявляет — PyObject* PyDefaultObj = nullptr;
1416 Объявляет — static const char *ArgsKwdList[] = { "key", "default", nullptr };
1417 Если (!PyArg_ParseTupleAndKeywords(InArgs, InKwds, "O|O:pop", (char**)ArgsKwdList, &PyKeyObj, &PyDefaultObj))
1419   Возвращает nullptr
1422 Возвращает FPyWrapperMap::Pop(InSelf, PyKeyObj, PyDefaultObj)
```

<a id="sym-316474"></a>

## InitializePyWrapperMapType::FMethods::PopItem

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperMap.cpp, строка 1425 · function

```
PyObject * InitializePyWrapperMapType::FMethods::PopItem(FPyWrapperMap * InSelf)
```

Возвращает результат FPyWrapperMap::PopItem с аргументами InSelf. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1425–1428

```
1427 Возвращает FPyWrapperMap::PopItem(InSelf)
```

<a id="sym-316475"></a>

## InitializePyWrapperMapType::FMethods::Update

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperMap.cpp, строка 1430 · function

```
PyObject * InitializePyWrapperMapType::FMethods::Update(FPyWrapperMap * InSelf,PyObject * InArgs,PyObject * InKwds)
```

AST · строки 1430–1449

```
1432 Объявляет — PyObject* PyObj = nullptr;
1433 Если (!PyArg_ParseTuple(InArgs, "|O:update", &PyObj))
1435   Возвращает nullptr
1438 Если (PyObj && FPyWrapperMap::Update(InSelf, PyObj) != 0)
1440   Возвращает nullptr
1443 Если (InKwds && FPyWrapperMap::Update(InSelf, InKwds) != 0)
1445   Возвращает nullptr
1448 Операция — Py_RETURN_NONE
```

<a id="sym-316476"></a>

## InitializePyWrapperMapType::FMethods::Items

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperMap.cpp, строка 1451 · function

```
PyObject * InitializePyWrapperMapType::FMethods::Items(FPyWrapperMap * InSelf)
```

AST · строки 1451–1454

```
1453 Возвращает MakeMapView<FPyWrapperMapItemView>(InSelf)
```

<a id="sym-316477"></a>

## InitializePyWrapperMapType::FMethods::Keys

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperMap.cpp, строка 1456 · function

```
PyObject * InitializePyWrapperMapType::FMethods::Keys(FPyWrapperMap * InSelf)
```

AST · строки 1456–1459

```
1458 Возвращает MakeMapView<FPyWrapperMapKeyView>(InSelf)
```

<a id="sym-316478"></a>

## InitializePyWrapperMapType::FMethods::Values

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperMap.cpp, строка 1461 · function

```
PyObject * InitializePyWrapperMapType::FMethods::Values(FPyWrapperMap * InSelf)
```

AST · строки 1461–1464

```
1463 Возвращает MakeMapView<FPyWrapperMapValueView>(InSelf)
```

<a id="sym-316479"></a>

## InitializePyWrapperMapIteratorType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperMap.cpp, строка 1521 · function

```
PyTypeObject InitializePyWrapperMapIteratorType(const char * InName)
```

AST с фрагментами · строки 1521–1579

```
1523 Операция — struct FFuncs { static PyObject* New(PyTypeObject* InType, PyObject* InArgs, PyObject* InKwds) { return (PyObject*)TImpl::New(InType); } static void Dealloc(TImpl* InSelf) { TImpl::Free(InSelf); } static int Init(TImpl* InSelf, PyObject* InArgs, PyObject* InKwds) { PyObject* PyObj = nullptr; if (!PyArg_ParseTuple(InArgs, "O:call", &PyObj)) { return -1; } if (PyObject_IsInstance(PyObj, (PyObject*)&PyWrapperMapType) != 1) { PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Cannot initialize '%s' with an instance of '%s'"), *PyUtil::GetFriendlyTypename(InSelf), *PyUtil::GetFriendlyTypename(PyObj))); return -1; } return TImpl::Init(InSelf, (FPyWrapperMap*)PyObj); } static PyObject* GetIter(TImpl* InSelf) { return TImpl::GetIter(InSelf); } static PyObject* IterNext(TImpl* InSelf) { return TImpl::IterNext(InSelf); } }
1563 Объявляет — PyTypeObject PyType = { PyVarObject_HEAD_INIT(nullptr, 0) InName, /* tp_name */ sizeof(TImpl), /* tp_basicsize */ };
1569 Записывает в PyType.tp_new значение (newfunc)&FFuncs::New
1570 Записывает в PyType.tp_dealloc значение (destructor)&FFuncs::Dealloc
1571 Записывает в PyType.tp_init значение (initproc)&FFuncs::Init
1572 Записывает в PyType.tp_iter значение (getiterfunc)&FFuncs::GetIter
1573 Записывает в PyType.tp_iternext значение (iternextfunc)&FFuncs::IterNext
1575 Записывает в PyType.tp_flags значение Py_TPFLAGS_DEFAULT
1576 Записывает в PyType.tp_doc значение "Type for all Unreal exposed map iterators"
1578 Возвращает PyType
```

<a id="sym-316480"></a>

## InitializePyWrapperMapIteratorType::FFuncs::New

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperMap.cpp, строка 1525 · function

```
PyObject * InitializePyWrapperMapIteratorType::FFuncs::New(PyTypeObject * InType,PyObject * InArgs,PyObject * InKwds)
```

AST · строки 1525–1528

```
1527 Возвращает (PyObject*)TImpl::New(InType)
```

<a id="sym-316481"></a>

## InitializePyWrapperMapIteratorType::FFuncs::Dealloc

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperMap.cpp, строка 1530 · function

```
void InitializePyWrapperMapIteratorType::FFuncs::Dealloc(TImpl * InSelf)
```

Передаёт управление TImpl::Free с аргументами InSelf. Сам вызов записан как отдельная инструкция.

AST · строки 1530–1533

```
1532 Вызывает TImpl::Free(InSelf)
```

<a id="sym-316482"></a>

## InitializePyWrapperMapIteratorType::FFuncs::Init

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperMap.cpp, строка 1535 · function

```
int InitializePyWrapperMapIteratorType::FFuncs::Init(TImpl * InSelf,PyObject * InArgs,PyObject * InKwds)
```

AST · строки 1535–1550

```
1537 Объявляет — PyObject* PyObj = nullptr;
1538 Если (!PyArg_ParseTuple(InArgs, "O:call", &PyObj))
1540   Возвращает -1
1543 Если (PyObject_IsInstance(PyObj, (PyObject*)&PyWrapperMapType) != 1)
1545   Вызывает PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Cannot initialize '%s' with an instance of '%s'"), *PyUtil::GetFriendlyTypename(InSelf), *PyUtil::GetFriendlyTypename(PyObj)))
1546   Возвращает -1
1549 Возвращает TImpl::Init(InSelf, (FPyWrapperMap*)PyObj)
```

<a id="sym-316483"></a>

## InitializePyWrapperMapIteratorType::FFuncs::GetIter

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperMap.cpp, строка 1552 · function

```
PyObject * InitializePyWrapperMapIteratorType::FFuncs::GetIter(TImpl * InSelf)
```

Возвращает результат TImpl::GetIter с аргументами InSelf. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1552–1555

```
1554 Возвращает TImpl::GetIter(InSelf)
```

<a id="sym-316484"></a>

## InitializePyWrapperMapIteratorType::FFuncs::IterNext

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperMap.cpp, строка 1557 · function

```
PyObject * InitializePyWrapperMapIteratorType::FFuncs::IterNext(TImpl * InSelf)
```

Возвращает результат TImpl::IterNext с аргументами InSelf. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1557–1560

```
1559 Возвращает TImpl::IterNext(InSelf)
```

<a id="sym-316485"></a>

## InitializePyWrapperMapViewType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperMap.cpp, строка 1582 · function

```
PyTypeObject InitializePyWrapperMapViewType(const char * InName)
```

AST с фрагментами · строки 1582–1659

```
1584 Операция — struct FFuncs { static PyObject* New(PyTypeObject* InType, PyObject* InArgs, PyObject* InKwds) { return (PyObject*)TImpl::New(InType); } static void Dealloc(TImpl* InSelf) { TImpl::Free(InSelf); } static int Init(TImpl* InSelf, PyObject* InArgs, PyObject* InKwds) { PyObject* PyObj = nullptr; if (!PyArg_ParseTuple(InArgs, "O:call", &PyObj)) { return -1; } if (PyObject_IsInstance(PyObj, (PyObject*)&PyWrapperMapType) != 1) { PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Cannot initialize '%s' with an instance of '%s'"), *PyUtil::GetFriendlyTypename(InSelf), *PyUtil::GetFriendlyTypename(PyObj))); return -1; } return TImpl::Init(InSelf, (FPyWrapperMap*)PyObj); } static PyObject* GetIter(TImpl* InSelf) { return TImpl::GetIter(InSelf); } }
1619 Операция — struct FSequenceFuncs { static Py_ssize_t Len(TImpl* InSelf) { return TImpl::Len(InSelf); } static int Contains(TImpl* InSelf, PyObject* InValue) { FPyObjectPtr PySet = FPyObjectPtr::StealReference(PySet_New((PyObject*)InSelf)); if (!PySet) { return -1; } return PySet_Contains(PySet, InValue); } }
1638 Объявляет — PyTypeObject PyType = { PyVarObject_HEAD_INIT(nullptr, 0) InName, /* tp_name */ sizeof(TImpl), /* tp_basicsize */ };
1644 Записывает в PyType.tp_new значение (newfunc)&FFuncs::New
1645 Записывает в PyType.tp_dealloc значение (destructor)&FFuncs::Dealloc
1646 Записывает в PyType.tp_init значение (initproc)&FFuncs::Init
1647 Записывает в PyType.tp_iter значение (getiterfunc)&FFuncs::GetIter
1649 Записывает в PyType.tp_flags значение Py_TPFLAGS_DEFAULT
1650 Записывает в PyType.tp_doc значение "Type for all Unreal exposed map views"
1652 Объявляет — static PySequenceMethods PySequence;
1653 Записывает в PySequence.sq_length значение (lenfunc)&FSequenceFuncs::Len
1654 Записывает в PySequence.sq_contains значение (objobjproc)&FSequenceFuncs::Contains
1656 Записывает в PyType.tp_as_sequence значение &PySequence
1658 Возвращает PyType
```

<a id="sym-316486"></a>

## InitializePyWrapperMapViewType::FFuncs::New

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperMap.cpp, строка 1586 · function

```
PyObject * InitializePyWrapperMapViewType::FFuncs::New(PyTypeObject * InType,PyObject * InArgs,PyObject * InKwds)
```

AST · строки 1586–1589

```
1588 Возвращает (PyObject*)TImpl::New(InType)
```

<a id="sym-316487"></a>

## InitializePyWrapperMapViewType::FFuncs::Dealloc

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperMap.cpp, строка 1591 · function

```
void InitializePyWrapperMapViewType::FFuncs::Dealloc(TImpl * InSelf)
```

Передаёт управление TImpl::Free с аргументами InSelf. Сам вызов записан как отдельная инструкция.

AST · строки 1591–1594

```
1593 Вызывает TImpl::Free(InSelf)
```

<a id="sym-316488"></a>

## InitializePyWrapperMapViewType::FFuncs::Init

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperMap.cpp, строка 1596 · function

```
int InitializePyWrapperMapViewType::FFuncs::Init(TImpl * InSelf,PyObject * InArgs,PyObject * InKwds)
```

AST · строки 1596–1611

```
1598 Объявляет — PyObject* PyObj = nullptr;
1599 Если (!PyArg_ParseTuple(InArgs, "O:call", &PyObj))
1601   Возвращает -1
1604 Если (PyObject_IsInstance(PyObj, (PyObject*)&PyWrapperMapType) != 1)
1606   Вызывает PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Cannot initialize '%s' with an instance of '%s'"), *PyUtil::GetFriendlyTypename(InSelf), *PyUtil::GetFriendlyTypename(PyObj)))
1607   Возвращает -1
1610 Возвращает TImpl::Init(InSelf, (FPyWrapperMap*)PyObj)
```

<a id="sym-316489"></a>

## InitializePyWrapperMapViewType::FFuncs::GetIter

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperMap.cpp, строка 1613 · function

```
PyObject * InitializePyWrapperMapViewType::FFuncs::GetIter(TImpl * InSelf)
```

Возвращает результат TImpl::GetIter с аргументами InSelf. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1613–1616

```
1615 Возвращает TImpl::GetIter(InSelf)
```

<a id="sym-316490"></a>

## InitializePyWrapperMapViewType::FSequenceFuncs::Len

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperMap.cpp, строка 1621 · function

```
Py_ssize_t InitializePyWrapperMapViewType::FSequenceFuncs::Len(TImpl * InSelf)
```

Возвращает результат TImpl::Len с аргументами InSelf. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1621–1624

```
1623 Возвращает TImpl::Len(InSelf)
```

<a id="sym-316491"></a>

## InitializePyWrapperMapViewType::FSequenceFuncs::Contains

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperMap.cpp, строка 1626 · function

```
int InitializePyWrapperMapViewType::FSequenceFuncs::Contains(TImpl * InSelf,PyObject * InValue)
```

AST · строки 1626–1635

```
1628 Объявляет — FPyObjectPtr PySet = FPyObjectPtr::StealReference(PySet_New((PyObject*)InSelf));
1629 Если (!PySet)
1631   Возвращает -1
1634 Возвращает PySet_Contains(PySet, InValue)
```

<a id="sym-316492"></a>

## InitializePyWrapperMapSetViewType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperMap.cpp, строка 1662 · function

```
PyTypeObject InitializePyWrapperMapSetViewType(const char * InName)
```

AST · строки 1662–1726

```
1664 Операция — struct FNumberFuncs { static PyObject* Sub(PyObject* InLHS, PyObject* InRHS) { FPyObjectPtr LHS = FPyObjectPtr::StealReference(PySet_New(InLHS)); FPyObjectPtr RHS = FPyObjectPtr::StealReference(PySet_New(InRHS)); if (!LHS || !RHS) { return nullptr; } return PyNumber_Subtract(LHS, RHS); } static PyObject* And(PyObject* InLHS, PyObject* InRHS) { FPyObjectPtr LHS = FPyObjectPtr::StealReference(PySet_New(InLHS)); FPyObjectPtr RHS = FPyObjectPtr::StealReference(PySet_New(InRHS)); if (!LHS || !RHS) { return nullptr; } return PyNumber_And(LHS, RHS); } static PyObject* Xor(PyObject* InLHS, PyObject* InRHS) { FPyObjectPtr LHS = FPyObjectPtr::StealReference(PySet_New(InLHS)); FPyObjectPtr RHS = FPyObjectPtr::StealReference(PySet_New(InRHS)); if (!LHS || !RHS) { return nullptr; } return PyNumber_Xor(LHS, RHS); } static PyObject* Or(PyObject* InLHS, PyObject* InRHS) { FPyObjectPtr LHS = FPyObjectPtr::StealReference(PySet_New(InLHS)); FPyObjectPtr RHS = FPyObjectPtr::StealReference(PySet_New(InRHS)); if (!LHS || !RHS) { return nullptr; } return PyNumber_Or(LHS, RHS); } }
1715 Объявляет — PyTypeObject PyType = InitializePyWrapperMapViewType<TImpl>(InName);
1717 Объявляет — static PyNumberMethods PyNumber;
1718 Записывает в PyNumber.nb_subtract значение (binaryfunc)&FNumberFuncs::Sub
1719 Записывает в PyNumber.nb_and значение (binaryfunc)&FNumberFuncs::And
1720 Записывает в PyNumber.nb_xor значение (binaryfunc)&FNumberFuncs::Xor
1721 Записывает в PyNumber.nb_or значение (binaryfunc)&FNumberFuncs::Or
1723 Записывает в PyType.tp_as_number значение &PyNumber
1725 Возвращает PyType
```

<a id="sym-316493"></a>

## InitializePyWrapperMapSetViewType::FNumberFuncs::Sub

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperMap.cpp, строка 1666 · function

```
PyObject * InitializePyWrapperMapSetViewType::FNumberFuncs::Sub(PyObject * InLHS,PyObject * InRHS)
```

AST · строки 1666–1676

```
1668 Объявляет — FPyObjectPtr LHS = FPyObjectPtr::StealReference(PySet_New(InLHS));
1669 Объявляет — FPyObjectPtr RHS = FPyObjectPtr::StealReference(PySet_New(InRHS));
1670 Если (!LHS || !RHS)
1672   Возвращает nullptr
1675 Возвращает PyNumber_Subtract(LHS, RHS)
```

<a id="sym-316494"></a>

## InitializePyWrapperMapSetViewType::FNumberFuncs::And

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperMap.cpp, строка 1678 · function

```
PyObject * InitializePyWrapperMapSetViewType::FNumberFuncs::And(PyObject * InLHS,PyObject * InRHS)
```

AST · строки 1678–1688

```
1680 Объявляет — FPyObjectPtr LHS = FPyObjectPtr::StealReference(PySet_New(InLHS));
1681 Объявляет — FPyObjectPtr RHS = FPyObjectPtr::StealReference(PySet_New(InRHS));
1682 Если (!LHS || !RHS)
1684   Возвращает nullptr
1687 Возвращает PyNumber_And(LHS, RHS)
```

<a id="sym-316495"></a>

## InitializePyWrapperMapSetViewType::FNumberFuncs::Xor

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperMap.cpp, строка 1690 · function

```
PyObject * InitializePyWrapperMapSetViewType::FNumberFuncs::Xor(PyObject * InLHS,PyObject * InRHS)
```

AST · строки 1690–1700

```
1692 Объявляет — FPyObjectPtr LHS = FPyObjectPtr::StealReference(PySet_New(InLHS));
1693 Объявляет — FPyObjectPtr RHS = FPyObjectPtr::StealReference(PySet_New(InRHS));
1694 Если (!LHS || !RHS)
1696   Возвращает nullptr
1699 Возвращает PyNumber_Xor(LHS, RHS)
```

<a id="sym-316496"></a>

## InitializePyWrapperMapSetViewType::FNumberFuncs::Or

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperMap.cpp, строка 1702 · function

```
PyObject * InitializePyWrapperMapSetViewType::FNumberFuncs::Or(PyObject * InLHS,PyObject * InRHS)
```

AST · строки 1702–1712

```
1704 Объявляет — FPyObjectPtr LHS = FPyObjectPtr::StealReference(PySet_New(InLHS));
1705 Объявляет — FPyObjectPtr RHS = FPyObjectPtr::StealReference(PySet_New(InRHS));
1706 Если (!LHS || !RHS)
1708   Возвращает nullptr
1711 Возвращает PyNumber_Or(LHS, RHS)
```

<a id="sym-316497"></a>

## FPyWrapperMapMetaData::AddInstanceReferencedObjects

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperMap.cpp, строка 1736 · function

```
void FPyWrapperMapMetaData::AddInstanceReferencedObjects(FPyWrapperBase * Instance,FReferenceCollector & Collector)
```

AST · строки 1736–1744

```
1738 Объявляет — FPyWrapperMap* Self = static_cast<FPyWrapperMap*>(Instance);
1739 Если (Self->MapProp && Self->MapInstance && !Self->OwnerContext.HasOwner())
1741   Вызывает Self->MapProp.AddReferencedObjects(Collector)
1742   Вызывает FPyReferenceCollector::AddReferencedObjectsFromProperty(Collector, Self->MapProp, Self->MapInstance)
```

<a id="sym-316498"></a>

## InitializePyWrapperMap

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperMap.h, строка 15 · prototype

```
void InitializePyWrapperMap(PyGenUtil::FNativePythonModule & ModuleInfo)
```

[Разбор связанной реализации](symbols-0317.md#sym-316431)

Комментарий исходника

```
Initialize the PyWrapperMap types and add them to the given Python module
```

<a id="sym-316499"></a>

## FPyWrapperMap::New

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperMap.h, строка 30 · prototype

```
FPyWrapperMap * FPyWrapperMap::New(PyTypeObject * InType)
```

[Разбор связанной реализации](symbols-0317.md#sym-316432)

Комментарий исходника

```
New this wrapper instance (called via tp_new for Python, or directly in C++)
```

<a id="sym-316500"></a>

## FPyWrapperMap::Free

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperMap.h, строка 33 · prototype

```
void FPyWrapperMap::Free(FPyWrapperMap * InSelf)
```

[Разбор связанной реализации](symbols-0317.md#sym-316433)

Комментарий исходника

```
Free this wrapper instance (called via tp_dealloc for Python)
```

<a id="sym-316501"></a>

## FPyWrapperMap::Init

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperMap.h, строка 36 · prototype

```
int FPyWrapperMap::Init(FPyWrapperMap * InSelf,const PyUtil::FPropertyDef & InKeyDef,const PyUtil::FPropertyDef & InValueDef)
```

[Разбор связанной реализации](symbols-0317.md#sym-316434)

Комментарий исходника

```
Initialize this wrapper (called via tp_init for Python, or directly in C++)
```

<a id="sym-316502"></a>

## FPyWrapperMap::Init

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperMap.h, строка 39 · prototype

```
int FPyWrapperMap::Init(FPyWrapperMap * InSelf,const FPyWrapperOwnerContext & InOwnerContext,const FMapProperty * InProp,void * InValue,const EPyConversionMethod InConversionMethod)
```

[Разбор связанной реализации](symbols-0317.md#sym-316435)

Комментарий исходника

```
Initialize this wrapper instance to the given value (called via tp_init for Python, or directly in C++)
```

<a id="sym-316503"></a>

## FPyWrapperMap::Deinit

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperMap.h, строка 42 · prototype

```
void FPyWrapperMap::Deinit(FPyWrapperMap * InSelf)
```

[Разбор связанной реализации](symbols-0317.md#sym-316436)

Комментарий исходника

```
Deinitialize this wrapper instance (called via Init and Free to restore the instance to its New state)
```

<a id="sym-316504"></a>

## FPyWrapperMap::ValidateInternalState

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperMap.h, строка 45 · prototype

```
bool FPyWrapperMap::ValidateInternalState(FPyWrapperMap * InSelf)
```

[Разбор связанной реализации](symbols-0317.md#sym-316437)

Комментарий исходника

```
Called to validate the internal state of this wrapper instance prior to operating on it (should be called by all functions that expect to operate on an initialized type; will set an error state on failure)
```

<a id="sym-316505"></a>

## FPyWrapperMap::CastPyObject

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperMap.h, строка 48 · prototype

```
FPyWrapperMap * FPyWrapperMap::CastPyObject(PyObject * InPyObject,FPyConversionResult * OutCastResult=nullptr)
```

[Разбор связанной реализации](symbols-0317.md#sym-316438)

Комментарий исходника

```
Cast the given Python object to this wrapped type (returns a new reference)
```

<a id="sym-316506"></a>

## FPyWrapperMap::CastPyObject

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperMap.h, строка 51 · prototype

```
FPyWrapperMap * FPyWrapperMap::CastPyObject(PyObject * InPyObject,PyTypeObject * InType,const PyUtil::FPropertyDef & InKeyDef,const PyUtil::FPropertyDef & InValueDef,FPyConversionResult * OutCastResult=nullptr)
```

[Разбор связанной реализации](symbols-0317.md#sym-316439)

Комментарий исходника

```
Cast the given Python object to this wrapped type, or attempt to convert the type into a new wrapped instance (returns a new reference)
```

<a id="sym-316507"></a>

## FPyWrapperMap::Len

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperMap.h, строка 54 · prototype

```
Py_ssize_t FPyWrapperMap::Len(FPyWrapperMap * InSelf)
```

[Разбор связанной реализации](symbols-0317.md#sym-316440)

Комментарий исходника

```
Get the length of this container (equivalent to 'len(x)' in Python)
```

<a id="sym-316508"></a>

## FPyWrapperMap::GetItem

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperMap.h, строка 57 · prototype

```
PyObject * FPyWrapperMap::GetItem(FPyWrapperMap * InSelf,PyObject * InKey)
```

[Разбор связанной реализации](symbols-0317.md#sym-316441)

Комментарий исходника

```
Get the item with key K (equivalent to 'x[K]' in Python, returns new reference)
```

<a id="sym-316509"></a>

## FPyWrapperMap::GetItem

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperMap.h, строка 60 · prototype

```
PyObject * FPyWrapperMap::GetItem(FPyWrapperMap * InSelf,PyObject * InKey,PyObject * InDefault)
```

[Разбор связанной реализации](symbols-0317.md#sym-316442)

Комментарий исходника

```
Get the item with key K (equivalent to 'x.get(K, D)' in Python, returns new reference)
```

<a id="sym-316510"></a>

## FPyWrapperMap::SetItem

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperMap.h, строка 63 · prototype

```
int FPyWrapperMap::SetItem(FPyWrapperMap * InSelf,PyObject * InKey,PyObject * InValue)
```

[Разбор связанной реализации](symbols-0317.md#sym-316443)

Комментарий исходника

```
Set the item with key K (equivalent to 'x[K] = v' in Python)
```

<a id="sym-316511"></a>

## FPyWrapperMap::SetDefault

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperMap.h, строка 66 · prototype

```
PyObject * FPyWrapperMap::SetDefault(FPyWrapperMap * InSelf,PyObject * InKey,PyObject * InValue)
```

[Разбор связанной реализации](symbols-0317.md#sym-316444)

Комментарий исходника

```
Set the item with key K if K isn't in the map and return the value of K (equivalent to 'x.setdefault(K, v)' in Python)
```

<a id="sym-316512"></a>

## FPyWrapperMap::Contains

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperMap.h, строка 69 · prototype

```
int FPyWrapperMap::Contains(FPyWrapperMap * InSelf,PyObject * InKey)
```

[Разбор связанной реализации](symbols-0317.md#sym-316445)

Комментарий исходника

```
Does this container have an entry with the given value? (equivalent to 'v in x' in Python)
```

<a id="sym-316513"></a>

## FPyWrapperMap::Clear

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperMap.h, строка 72 · prototype

```
int FPyWrapperMap::Clear(FPyWrapperMap * InSelf)
```

[Разбор связанной реализации](symbols-0317.md#sym-316446)

Комментарий исходника

```
Remove all values from this container (equivalent to 'x.clear()' in Python)
```

<a id="sym-316514"></a>

## FPyWrapperMap::Pop

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperMap.h, строка 75 · prototype

```
PyObject * FPyWrapperMap::Pop(FPyWrapperMap * InSelf,PyObject * InKey,PyObject * InDefault)
```

[Разбор связанной реализации](symbols-0317.md#sym-316447)

Комментарий исходника

```
Remove and return the value for key K if present, otherwise return the default, or raise KeyError if no default is given (equivalent to 'x.popitem()' in Python, returns new reference)
```

<a id="sym-316515"></a>

## FPyWrapperMap::PopItem

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperMap.h, строка 78 · prototype

```
PyObject * FPyWrapperMap::PopItem(FPyWrapperMap * InSelf)
```

[Разбор связанной реализации](symbols-0317.md#sym-316448)

Комментарий исходника

```
Remove and return an arbitrary pair from this map (equivalent to 'x.popitem()' in Python, returns new reference)
```

<a id="sym-316516"></a>

## FPyWrapperMap::Update

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperMap.h, строка 81 · prototype

```
int FPyWrapperMap::Update(FPyWrapperMap * InSelf,PyObject * InOther)
```

[Разбор связанной реализации](symbols-0317.md#sym-316449)

Комментарий исходника

```
Update this map from another (equivalent to 'x.update(o)' in Python)
```

<a id="sym-316517"></a>

## FPyWrapperMap::Items

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperMap.h, строка 84 · prototype

```
PyObject * FPyWrapperMap::Items(FPyWrapperMap * InSelf)
```

[Разбор связанной реализации](symbols-0317.md#sym-316450)

Комментарий исходника

```
Get a Python list containing the items from this map as key->value pairs
```

<a id="sym-316518"></a>

## FPyWrapperMap::Keys

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperMap.h, строка 87 · prototype

```
PyObject * FPyWrapperMap::Keys(FPyWrapperMap * InSelf)
```

[Разбор связанной реализации](symbols-0317.md#sym-316451)

Комментарий исходника

```
Get a Python list containing the keys from this map
```

<a id="sym-316519"></a>

## FPyWrapperMap::Values

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperMap.h, строка 90 · prototype

```
PyObject * FPyWrapperMap::Values(FPyWrapperMap * InSelf)
```

[Разбор связанной реализации](symbols-0317.md#sym-316452)

Комментарий исходника

```
Get a Python list containing the values from this map
```

<a id="sym-316520"></a>

## FPyWrapperMap::FromKeys

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperMap.h, строка 93 · prototype

```
FPyWrapperMap * FPyWrapperMap::FromKeys(PyObject * InSequence,PyObject * InValue,PyTypeObject * InType)
```

[Разбор связанной реализации](symbols-0317.md#sym-316453)

Комментарий исходника

```
Create a new map of keys from the sequence using the given value (types are inferred)
```

<a id="sym-316521"></a>

## FPyWrapperMapMetaData::FPyWrapperMapMetaData

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperMap.h, строка 101 · function

```
FPyWrapperMapMetaData,FGuid (0xA6AAB38C,0x5C174F81,0xB80FA903,0xBF50C8A2) FPyWrapperMapMetaData::FPyWrapperMapMetaData()
```

AST · строки 101–103

```
102 Пустое тело функции.
```

<a id="sym-316522"></a>

## FPyWrapperMapMetaData::AddInstanceReferencedObjects

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperMap.h, строка 106 · prototype

```
void FPyWrapperMapMetaData::AddInstanceReferencedObjects(FPyWrapperBase * Instance,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0317.md#sym-316497)

Комментарий исходника

```
Add object references from the given Python object to the given collector
```

<a id="sym-316523"></a>

## InitializePyWrapperMath

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperMath.cpp, строка 12 · function

```
void InitializePyWrapperMath(PyGenUtil::FNativePythonModule & ModuleInfo)
```

AST · строки 12–25

```
14 Вызывает FPyWrapperTypeRegistry::Get().RegisterInlineStructFactory(MakeShared<TPyWrapperInlineStructFactory<FVector>>())
15 Вызывает FPyWrapperTypeRegistry::Get().RegisterInlineStructFactory(MakeShared<TPyWrapperInlineStructFactory<FVector2D>>())
16 Вызывает FPyWrapperTypeRegistry::Get().RegisterInlineStructFactory(MakeShared<TPyWrapperInlineStructFactory<FVector4>>())
17 Вызывает FPyWrapperTypeRegistry::Get().RegisterInlineStructFactory(MakeShared<TPyWrapperInlineStructFactory<FQuat>>())
18 Вызывает FPyWrapperTypeRegistry::Get().RegisterInlineStructFactory(MakeShared<TPyWrapperInlineStructFactory<FRotator>>())
19 Вызывает FPyWrapperTypeRegistry::Get().RegisterInlineStructFactory(MakeShared<TPyWrapperInlineStructFactory<FTransform>>())
20 Вызывает FPyWrapperTypeRegistry::Get().RegisterInlineStructFactory(MakeShared<TPyWrapperInlineStructFactory<FPlane>>())
21 Вызывает FPyWrapperTypeRegistry::Get().RegisterInlineStructFactory(MakeShared<TPyWrapperInlineStructFactory<FBox2D>>())
22 Вызывает FPyWrapperTypeRegistry::Get().RegisterInlineStructFactory(MakeShared<TPyWrapperInlineStructFactory<FColor>>())
23 Вызывает FPyWrapperTypeRegistry::Get().RegisterInlineStructFactory(MakeShared<TPyWrapperInlineStructFactory<FLinearColor>>())
```

<a id="sym-316524"></a>

## InitializePyWrapperMath

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperMath.h, строка 11 · prototype

```
void InitializePyWrapperMath(PyGenUtil::FNativePythonModule & ModuleInfo)
```

[Разбор связанной реализации](symbols-0317.md#sym-316523)

Комментарий исходника

```
Initialize the PyWrapperMath types and add them to the given Python module
```

<a id="sym-316525"></a>

## InitializePyWrapperName

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperName.cpp, строка 10 · function

```
void InitializePyWrapperName(PyGenUtil::FNativePythonModule & ModuleInfo)
```

AST · строки 10–16

```
12 Если (PyType_Ready(&PyWrapperNameType) == 0)
14   Вызывает ModuleInfo.AddType(&PyWrapperNameType)
```

<a id="sym-316526"></a>

## FPyWrapperName::InitValue

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperName.cpp, строка 18 · function

```
void FPyWrapperName::InitValue(FPyWrapperName * InSelf,const FName InValue)
```

AST · строки 18–22

```
20 Вызывает Super::InitValue(InSelf, InValue)
21 Вызывает FPyWrapperNameFactory::Get().MapInstance(InSelf->Value, InSelf)
```

<a id="sym-316527"></a>

## FPyWrapperName::DeinitValue

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperName.cpp, строка 24 · function

```
void FPyWrapperName::DeinitValue(FPyWrapperName * InSelf)
```

AST · строки 24–28

```
26 Вызывает FPyWrapperNameFactory::Get().UnmapInstance(InSelf->Value, Py_TYPE(InSelf))
27 Вызывает Super::DeinitValue(InSelf)
```

<a id="sym-316528"></a>

## FPyWrapperName::CastPyObject

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperName.cpp, строка 30 · function

```
FPyWrapperName * FPyWrapperName::CastPyObject(PyObject * InPyObject,FPyConversionResult * OutCastResult)
```

AST · строки 30–43

```
32 Вызывает SetOptionalPyConversionResult(FPyConversionResult::Failure(), OutCastResult)
34 Если (PyObject_IsInstance(InPyObject, (PyObject*)&PyWrapperNameType) == 1)
36   Вызывает SetOptionalPyConversionResult(FPyConversionResult::Success(), OutCastResult)
38   Вызывает Py_INCREF(InPyObject)
39   Возвращает (FPyWrapperName*)InPyObject
42 Возвращает nullptr
```

<a id="sym-316529"></a>

## FPyWrapperName::CastPyObject

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperName.cpp, строка 45 · function

```
FPyWrapperName * FPyWrapperName::CastPyObject(PyObject * InPyObject,PyTypeObject * InType,FPyConversionResult * OutCastResult)
```

AST · строки 45–75

```
47 Вызывает SetOptionalPyConversionResult(FPyConversionResult::Failure(), OutCastResult)
49 Если (PyObject_IsInstance(InPyObject, (PyObject*)InType) == 1 && (InType == &PyWrapperNameType || PyObject_IsInstance(InPyObject, (PyObject*)&PyWrapperNameType) == 1))
51   Вызывает SetOptionalPyConversionResult(Py_TYPE(InPyObject) == InType ? FPyConversionResult::Success() : FPyConversionResult::SuccessWithCoercion(), OutCastResult)
53   Вызывает Py_INCREF(InPyObject)
54   Возвращает (FPyWrapperName*)InPyObject
58 Объявляет — FName InitValue;
59 Если (PyConversion::Nativize(InPyObject, InitValue))
61   Объявляет — FPyWrapperNamePtr NewName = FPyWrapperNamePtr::StealReference(FPyWrapperName::New(InType));
62   Если (NewName)
64     Если (FPyWrapperName::Init(NewName, InitValue) != 0)
66       Возвращает nullptr
69   Вызывает SetOptionalPyConversionResult(FPyConversionResult::SuccessWithCoercion(), OutCastResult)
70   Возвращает NewName.Release()
74 Возвращает nullptr
```

<a id="sym-316530"></a>

## InitializePyWrapperNameType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperName.cpp, строка 77 · function

```
PyTypeObject InitializePyWrapperNameType()
```

AST · строки 77–186

```
79 Операция — struct FFuncs { static int Init(FPyWrapperName* InSelf, PyObject* InArgs, PyObject* InKwds) { FName InitValue; PyObject* PyObj = nullptr; if (!PyArg_ParseTuple(InArgs, "|O:call", &PyObj)) { return -1; } if (PyObj && !PyConversion::Nativize(PyObj, InitValue)) { PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Failed to convert init argument '%s' to 'Name'"), *PyUtil::GetFriendlyTypename(PyObj))); return -1; } return FPyWrapperName::Init(InSelf, InitValue); } static PyObject* Str(FPyWrapperName* InSelf) { return PyUnicode_FromString(TCHAR_TO_UTF8(*InSelf->Value.ToString())); } static PyObject* Repr(FPyWrapperName* InSelf) { return PyUnicode_FromString(TCHAR_TO_UTF8(*FString::Printf(TEXT("Name(\"%s\")"), *InSelf->Value.ToString()))); } static PyObject* RichCmp(FPyWrapperName* InSelf, PyObject* InOther, int InOp) { FName Other; if (!PyConversion::Nativize(InOther, Other, PyConversion::ESetErrorState::No)) { Py_INCREF(Py_NotImplemented); return Py_NotImplemented; } return PyUtil::PyRichCmp(InSelf->Value.Compare(Other), 0, InOp); } static PyUtil::FPyHashType Hash(FPyWrapperName* InSelf) { const PyUtil::FPyHashType PyHash = (PyUtil::FPyHashType)GetTypeHash(InSelf->Value); return PyHash != -1 ? PyHash : 0; } }
129 Операция — struct FMethods { static PyObject* Cast(PyTypeObject* InType, PyObject* InArgs) { PyObject* PyObj = nullptr; if (PyArg_ParseTuple(InArgs, "O:call", &PyObj)) { PyObject* PyCastResult = (PyObject*)FPyWrapperName::CastPyObject(PyObj, InType); if (!PyCastResult) { PyUtil::SetPythonError(PyExc_TypeError, InType, *FString::Printf(TEXT("Cannot cast type '%s' to '%s'"), *PyUtil::GetFriendlyTypename(PyObj), *PyUtil::GetFriendlyTypename(InType))); } return PyCastResult; } return nullptr; } static PyObject* IsValid(FPyWrapperName* InSelf) { if (InSelf->Value.IsValid()) { Py_RETURN_TRUE; } Py_RETURN_FALSE; } static PyObject* IsNone(FPyWrapperName* InSelf) { if (InSelf->Value.IsNone()) { Py_RETURN_TRUE; } Py_RETURN_FALSE; } }
168 Объявляет — static PyMethodDef PyMethods[] = { { "cast", PyCFunctionCast(&FMethods::Cast), METH_VARARGS | METH_CLASS, "cast(cls, object: object) -> Name -- cast the given object to this Unreal name type" }, { "is_valid", PyCFunctionCast(&FMethods::IsValid), METH_NOARGS, "is_valid(self) -> bool -- is this Unreal name valid?" }, { "is_none", PyCFunctionCast(&FMethods::IsNone), METH_NOARGS, "is_none(self) -> bool -- is this Unreal name set to NAME_None?" }, { nullptr, nullptr, 0, nullptr } };
175 Объявляет — PyTypeObject PyType = InitializePyWrapperBasicType<FPyWrapperName>("Name", "Type for all Unreal exposed name instances");
177 Записывает в PyType.tp_init значение (initproc)&FFuncs::Init
178 Записывает в PyType.tp_str значение (reprfunc)&FFuncs::Str
179 Записывает в PyType.tp_repr значение (reprfunc)&FFuncs::Repr
180 Записывает в PyType.tp_richcompare значение (richcmpfunc)&FFuncs::RichCmp
181 Записывает в PyType.tp_hash значение (hashfunc)&FFuncs::Hash
183 Записывает в PyType.tp_methods значение PyMethods
185 Возвращает PyType
```

<a id="sym-316531"></a>

## InitializePyWrapperNameType::FFuncs::Init

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperName.cpp, строка 81 · function

```
int InitializePyWrapperNameType::FFuncs::Init(FPyWrapperName * InSelf,PyObject * InArgs,PyObject * InKwds)
```

AST · строки 81–98

```
83 Объявляет — FName InitValue;
85 Объявляет — PyObject* PyObj = nullptr;
86 Если (!PyArg_ParseTuple(InArgs, "|O:call", &PyObj))
88   Возвращает -1
91 Если (PyObj && !PyConversion::Nativize(PyObj, InitValue))
93   Вызывает PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Failed to convert init argument '%s' to 'Name'"), *PyUtil::GetFriendlyTypename(PyObj)))
94   Возвращает -1
97 Возвращает FPyWrapperName::Init(InSelf, InitValue)
```

<a id="sym-316532"></a>

## InitializePyWrapperNameType::FFuncs::Str

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperName.cpp, строка 100 · function

```
PyObject * InitializePyWrapperNameType::FFuncs::Str(FPyWrapperName * InSelf)
```

AST · строки 100–103

```
102 Возвращает PyUnicode_FromString(TCHAR_TO_UTF8(*InSelf->Value.ToString()))
```

<a id="sym-316533"></a>

## InitializePyWrapperNameType::FFuncs::Repr

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperName.cpp, строка 105 · function

```
PyObject * InitializePyWrapperNameType::FFuncs::Repr(FPyWrapperName * InSelf)
```

AST · строки 105–108

```
107 Возвращает PyUnicode_FromString(TCHAR_TO_UTF8(*FString::Printf(TEXT("Name(\"%s\")"), *InSelf->Value.ToString())))
```

<a id="sym-316534"></a>

## InitializePyWrapperNameType::FFuncs::RichCmp

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperName.cpp, строка 110 · function

```
PyObject * InitializePyWrapperNameType::FFuncs::RichCmp(FPyWrapperName * InSelf,PyObject * InOther,int InOp)
```

AST · строки 110–120

```
112 Объявляет — FName Other;
113 Если (!PyConversion::Nativize(InOther, Other, PyConversion::ESetErrorState::No))
115   Вызывает Py_INCREF(Py_NotImplemented)
116   Возвращает Py_NotImplemented
119 Возвращает PyUtil::PyRichCmp(InSelf->Value.Compare(Other), 0, InOp)
```

<a id="sym-316535"></a>

## InitializePyWrapperNameType::FFuncs::Hash

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperName.cpp, строка 122 · function

```
PyUtil::FPyHashType InitializePyWrapperNameType::FFuncs::Hash(FPyWrapperName * InSelf)
```

AST · строки 122–126

```
124 Объявляет — const PyUtil::FPyHashType PyHash = (PyUtil::FPyHashType)GetTypeHash(InSelf->Value);
125 Возвращает PyHash != -1 ? PyHash : 0
```

<a id="sym-316536"></a>

## InitializePyWrapperNameType::FMethods::Cast

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperName.cpp, строка 131 · function

```
PyObject * InitializePyWrapperNameType::FMethods::Cast(PyTypeObject * InType,PyObject * InArgs)
```

AST · строки 131–145

```
133 Объявляет — PyObject* PyObj = nullptr;
134 Если (PyArg_ParseTuple(InArgs, "O:call", &PyObj))
136   Объявляет — PyObject* PyCastResult = (PyObject*)FPyWrapperName::CastPyObject(PyObj, InType);
137   Если (!PyCastResult)
139     Вызывает PyUtil::SetPythonError(PyExc_TypeError, InType, *FString::Printf(TEXT("Cannot cast type '%s' to '%s'"), *PyUtil::GetFriendlyTypename(PyObj), *PyUtil::GetFriendlyTypename(InType)))
141   Возвращает PyCastResult
144 Возвращает nullptr
```

<a id="sym-316537"></a>

## InitializePyWrapperNameType::FMethods::IsValid

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperName.cpp, строка 147 · function

```
PyObject * InitializePyWrapperNameType::FMethods::IsValid(FPyWrapperName * InSelf)
```

AST · строки 147–155

```
149 Если (InSelf->Value.IsValid())
151   Операция — Py_RETURN_TRUE
154 Операция — Py_RETURN_FALSE
```

<a id="sym-316538"></a>

## InitializePyWrapperNameType::FMethods::IsNone

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperName.cpp, строка 157 · function

```
PyObject * InitializePyWrapperNameType::FMethods::IsNone(FPyWrapperName * InSelf)
```

AST · строки 157–165

```
159 Если (InSelf->Value.IsNone())
161   Операция — Py_RETURN_TRUE
164 Операция — Py_RETURN_FALSE
```

<a id="sym-316539"></a>

## InitializePyWrapperName

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperName.h, строка 13 · prototype

```
void InitializePyWrapperName(PyGenUtil::FNativePythonModule & ModuleInfo)
```

[Разбор связанной реализации](symbols-0317.md#sym-316525)

Комментарий исходника

```
Initialize the FPyWrapperName types and add them to the given Python module
```

<a id="sym-316540"></a>

## FPyWrapperName::CastPyObject

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperName.h, строка 21 · prototype

```
FPyWrapperName * FPyWrapperName::CastPyObject(PyObject * InPyObject,FPyConversionResult * OutCastResult=nullptr)
```

[Разбор связанной реализации](symbols-0317.md#sym-316528)

Комментарий исходника

```
Cast the given Python object to this wrapped type (returns a new reference)
```

<a id="sym-316541"></a>

## FPyWrapperName::CastPyObject

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperName.h, строка 24 · prototype

```
FPyWrapperName * FPyWrapperName::CastPyObject(PyObject * InPyObject,PyTypeObject * InType,FPyConversionResult * OutCastResult=nullptr)
```

[Разбор связанной реализации](symbols-0317.md#sym-316529)

Комментарий исходника

```
Cast the given Python object to this wrapped type, or attempt to convert the type into a new wrapped instance (returns a new reference)
```

<a id="sym-316542"></a>

## FPyWrapperName::InitValue

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperName.h, строка 27 · prototype

```
void FPyWrapperName::InitValue(FPyWrapperName * InSelf,const FName InValue)
```

[Разбор связанной реализации](symbols-0317.md#sym-316526)

Комментарий исходника

```
Initialize the value of this wrapper instance (internal)
```

<a id="sym-316543"></a>

## FPyWrapperName::DeinitValue

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperName.h, строка 30 · prototype

```
void FPyWrapperName::DeinitValue(FPyWrapperName * InSelf)
```

[Разбор связанной реализации](symbols-0317.md#sym-316527)

Комментарий исходника

```
Deinitialize the value of this wrapper instance (internal)
```

<a id="sym-316544"></a>

## InitializePyWrapperObject

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.cpp, строка 28 · function

```
void InitializePyWrapperObject(PyGenUtil::FNativePythonModule & ModuleInfo)
```

AST · строки 28–36

```
30 Если (PyType_Ready(&PyWrapperObjectType) == 0)
32   Объявляет — static FPyWrapperObjectMetaData MetaData;
33   Вызывает FPyWrapperObjectMetaData::SetMetaData(&PyWrapperObjectType, &MetaData)
34   Вызывает ModuleInfo.AddType(&PyWrapperObjectType)
```

<a id="sym-316545"></a>

## FPyWrapperObject::New

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.cpp, строка 38 · function

```
FPyWrapperObject * FPyWrapperObject::New(PyTypeObject * InType)
```

AST · строки 38–46

```
40 Объявляет — FPyWrapperObject* Self = (FPyWrapperObject*)FPyWrapperBase::New(InType);
41 Если (Self)
43   Записывает в Self->ObjectInstance значение nullptr
45 Возвращает Self
```

<a id="sym-316546"></a>

## FPyWrapperObject::Free

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.cpp, строка 48 · function

```
void FPyWrapperObject::Free(FPyWrapperObject * InSelf)
```

AST · строки 48–53

```
50 Вызывает Deinit(InSelf)
52 Вызывает FPyWrapperBase::Free(InSelf)
```

<a id="sym-316547"></a>

## FPyWrapperObject::Init

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.cpp, строка 55 · function

```
int FPyWrapperObject::Init(FPyWrapperObject * InSelf,UObject * InValue)
```

AST · строки 55–70

```
57 Вызывает Deinit(InSelf)
59 Объявляет — const int BaseInit = FPyWrapperBase::Init(InSelf);
60 Если (BaseInit != 0)
62   Возвращает BaseInit
65 Вызывает check(InValue)
67 Записывает в InSelf->ObjectInstance значение InValue
68 Вызывает FPyWrapperObjectFactory::Get().MapInstance(InSelf->ObjectInstance, InSelf)
69 Возвращает 0
```

<a id="sym-316548"></a>

## FPyWrapperObject::Deinit

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.cpp, строка 72 · function

```
void FPyWrapperObject::Deinit(FPyWrapperObject * InSelf)
```

AST · строки 72–79

```
74 Если (InSelf->ObjectInstance)
76   Вызывает FPyWrapperObjectFactory::Get().UnmapInstance(InSelf->ObjectInstance, Py_TYPE(InSelf))
78 Записывает в InSelf->ObjectInstance значение nullptr
```

<a id="sym-316549"></a>

## FPyWrapperObject::ValidateInternalState

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.cpp, строка 81 · function

```
bool FPyWrapperObject::ValidateInternalState(FPyWrapperObject * InSelf)
```

AST · строки 81–90

```
83 Если (!InSelf->ObjectInstance)
85   Вызывает PyUtil::SetPythonError(PyExc_Exception, Py_TYPE(InSelf), TEXT("Internal Error - ObjectInstance is null!"))
86   Возвращает false
89 Возвращает true
```

<a id="sym-316550"></a>

## FPyWrapperObject::CastPyObject

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.cpp, строка 92 · function

```
FPyWrapperObject * FPyWrapperObject::CastPyObject(PyObject * InPyObject,FPyConversionResult * OutCastResult)
```

AST · строки 92–105

```
94 Вызывает SetOptionalPyConversionResult(FPyConversionResult::Failure(), OutCastResult)
96 Если (PyObject_IsInstance(InPyObject, (PyObject*)&PyWrapperObjectType) == 1)
98   Вызывает SetOptionalPyConversionResult(FPyConversionResult::Success(), OutCastResult)
100   Вызывает Py_INCREF(InPyObject)
101   Возвращает (FPyWrapperObject*)InPyObject
104 Возвращает nullptr
```

<a id="sym-316551"></a>

## FPyWrapperObject::CastPyObject

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.cpp, строка 107 · function

```
FPyWrapperObject * FPyWrapperObject::CastPyObject(PyObject * InPyObject,PyTypeObject * InType,FPyConversionResult * OutCastResult)
```

AST · строки 107–120

```
109 Вызывает SetOptionalPyConversionResult(FPyConversionResult::Failure(), OutCastResult)
111 Если (PyObject_IsInstance(InPyObject, (PyObject*)InType) == 1 && (InType == &PyWrapperObjectType || PyObject_IsInstance(InPyObject, (PyObject*)&PyWrapperObjectType) == 1))
113   Вызывает SetOptionalPyConversionResult(Py_TYPE(InPyObject) == InType ? FPyConversionResult::Success() : FPyConversionResult::SuccessWithCoercion(), OutCastResult)
115   Вызывает Py_INCREF(InPyObject)
116   Возвращает (FPyWrapperObject*)InPyObject
119 Возвращает nullptr
```

<a id="sym-316552"></a>

## FPyWrapperObject::GetPropertyValue

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.cpp, строка 122 · function

```
PyObject * FPyWrapperObject::GetPropertyValue(FPyWrapperObject * InSelf,const PyGenUtil::FGeneratedWrappedProperty & InPropDef,const char * InPythonAttrName)
```

AST · строки 122–130

```
124 Если (!ValidateInternalState(InSelf))
126   Возвращает nullptr
129 Возвращает PyGenUtil::GetPropertyValue(InSelf->ObjectInstance->GetClass(), InSelf->ObjectInstance, InPropDef, InPythonAttrName, (PyObject*)InSelf, *PyUtil::GetErrorContext(InSelf))
```

<a id="sym-316553"></a>

## FPyWrapperObject::SetPropertyValue

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.cpp, строка 132 · function

```
int FPyWrapperObject::SetPropertyValue(FPyWrapperObject * InSelf,PyObject * InValue,const PyGenUtil::FGeneratedWrappedProperty & InPropDef,const char * InPythonAttrName,const EPropertyAccessChangeNotifyMode InNotifyMode,const uint64 InReadOnlyFlags)
```

AST · строки 132–151

```
134 Если (!ValidateInternalState(InSelf))
136   Возвращает -1
139 Объявляет — const TUniquePtr<FPropertyAccessChangeNotify> ChangeNotify = FPyWrapperOwnerContext((PyObject*)InSelf, InPropDef.Prop).BuildChangeNotify(InNotifyMode);
143 Объявляет — TArray<void*> ArchetypeInsts;
144 Объявляет — const bool bIsObjectTemplate = PropertyAccessUtil::IsObjectTemplate(InSelf->ObjectInstance);
145 Если (bIsObjectTemplate)
147   Вызывает PropertyAccessUtil::GetArchetypeInstancesInheritingPropertyValue_AsContainerData(InPropDef.Prop, InSelf->ObjectInstance, ArchetypeInsts)
150 Возвращает PyGenUtil::SetPropertyValue(InSelf->ObjectInstance->GetClass(), InSelf->ObjectInstance, InValue, InPropDef, InPythonAttrName, ChangeNotify.Get(), InReadOnlyFlags, bIsObjectTemplate, *PyUtil::GetErrorContext(InSelf), ArchetypeInsts)
```

<a id="sym-316554"></a>

## FPyWrapperObject::CallGetterFunction

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.cpp, строка 153 · function

```
PyObject * FPyWrapperObject::CallGetterFunction(FPyWrapperObject * InSelf,const PyGenUtil::FGeneratedWrappedFunction & InFuncDef)
```

AST · строки 153–161

```
155 Если (!ValidateInternalState(InSelf))
157   Возвращает nullptr
160 Возвращает CallFunction_Impl(InSelf->ObjectInstance, InFuncDef, InFuncDef.Func ? TCHAR_TO_UTF8(*InFuncDef.Func->GetName()) : "null", *PyUtil::GetErrorContext(InSelf))
```

<a id="sym-316555"></a>

## FPyWrapperObject::CallSetterFunction

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.cpp, строка 163 · function

```
int FPyWrapperObject::CallSetterFunction(FPyWrapperObject * InSelf,PyObject * InValue,const PyGenUtil::FGeneratedWrappedFunction & InFuncDef)
```

AST · строки 163–205

```
165 Если (!ValidateInternalState(InSelf))
167   Возвращает -1
170 Если (ensureAlways(InFuncDef.Func))
173   Если (InFuncDef.DeprecationMessage.IsSet())
175     Если (PyUtil::SetPythonWarning(PyExc_DeprecationWarning, InSelf, *FString::Printf(TEXT("Function '%s.%s' is deprecated: %s"), *InFuncDef.Func->GetOwnerClass()->GetName(), *InFuncDef.Func->GetName(), *InFuncDef.DeprecationMessage.GetValue())) == -1)
178       Возвращает -1
183   Если (InFuncDef.InputParams.Num() != 1 || InFuncDef.OutputParams.Num() != 0)
185     Вызывает PyUtil::SetPythonError(PyExc_Exception, InSelf, *FString::Printf(TEXT("Setter function '%s.%s' on '%s' has the incorrect number of parameters (expected 1 input and 0 output, got %d input and %d output)"), *InFuncDef.Func->GetOwnerClass()->GetName(), *InFuncDef.Func->GetName(), *InSelf->ObjectInstance->GetName(), InFuncDef.InputParams.Num(), InFuncDef.OutputParams.Num()))
186     Возвращает -1
189   Вызывает PY_UFUNCTION_STACK(FuncParams, InFuncDef.Func)
190   Если (InValue)
192     Если (!PyConversion::NativizeProperty_InContainer(InValue, InFuncDef.InputParams[0].ParamProp, FuncParams.GetMemory(), 0))
194       Вызывает PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Failed to convert input parameter when calling function '%s.%s' on '%s'"), *InFuncDef.Func->GetOwnerClass()->GetName(), *InFuncDef.Func->GetName(), *InSelf->ObjectInstance->GetName()))
195       Возвращает -1
198   Если (!PyUtil::InvokeFunctionCall(InSelf->ObjectInstance, InFuncDef.Func, FuncParams.GetMemory(), *PyUtil::GetErrorContext(InSelf)))
200     Возвращает -1
204 Возвращает 0
```

<a id="sym-316556"></a>

## FPyWrapperObject::CallFunction

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.cpp, строка 207 · function

```
PyObject * FPyWrapperObject::CallFunction(PyTypeObject * InType,const PyGenUtil::FGeneratedWrappedFunction & InFuncDef,const char * InPythonFuncName)
```

AST · строки 207–212

```
209 Объявляет — UClass* Class = FPyWrapperObjectMetaData::GetClass(InType);
210 Объявляет — UObject* Obj = Class ? Class->GetDefaultObject() : nullptr;
211 Возвращает CallFunction_Impl(Obj, InFuncDef, InPythonFuncName, *PyUtil::GetErrorContext(InType))
```

<a id="sym-316557"></a>

## FPyWrapperObject::CallFunction

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.cpp, строка 214 · function

```
PyObject * FPyWrapperObject::CallFunction(PyTypeObject * InType,PyObject * InArgs,PyObject * InKwds,const PyGenUtil::FGeneratedWrappedFunction & InFuncDef,const char * InPythonFuncName)
```

AST · строки 214–219

```
216 Объявляет — UClass* Class = FPyWrapperObjectMetaData::GetClass(InType);
217 Объявляет — UObject* Obj = Class ? Class->GetDefaultObject() : nullptr;
218 Возвращает CallFunction_Impl(Obj, InArgs, InKwds, InFuncDef, InPythonFuncName, *PyUtil::GetErrorContext(InType))
```

<a id="sym-316558"></a>

## FPyWrapperObject::CallFunction

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.cpp, строка 221 · function

```
PyObject * FPyWrapperObject::CallFunction(FPyWrapperObject * InSelf,const PyGenUtil::FGeneratedWrappedFunction & InFuncDef,const char * InPythonFuncName)
```

AST · строки 221–229

```
223 Если (!ValidateInternalState(InSelf))
225   Возвращает nullptr
228 Возвращает CallFunction_Impl(InSelf->ObjectInstance, InFuncDef, InPythonFuncName, *PyUtil::GetErrorContext(InSelf))
```

<a id="sym-316559"></a>

## FPyWrapperObject::CallFunction

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.cpp, строка 231 · function

```
PyObject * FPyWrapperObject::CallFunction(FPyWrapperObject * InSelf,PyObject * InArgs,PyObject * InKwds,const PyGenUtil::FGeneratedWrappedFunction & InFuncDef,const char * InPythonFuncName)
```

AST · строки 231–239

```
233 Если (!ValidateInternalState(InSelf))
235   Возвращает nullptr
238 Возвращает CallFunction_Impl(InSelf->ObjectInstance, InArgs, InKwds, InFuncDef, InPythonFuncName, *PyUtil::GetErrorContext(InSelf))
```

<a id="sym-316560"></a>

## FPyWrapperObject::CallFunction_Impl

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.cpp, строка 241 · function

```
PyObject * FPyWrapperObject::CallFunction_Impl(UObject * InObj,const PyGenUtil::FGeneratedWrappedFunction & InFuncDef,const char * InPythonFuncName,const TCHAR * InErrorCtxt)
```

AST · строки 241–276

```
243 Если (InObj && ensureAlways(InFuncDef.Func))
246   Если (InFuncDef.DeprecationMessage.IsSet())
248     Если (PyUtil::SetPythonWarning(PyExc_DeprecationWarning, InErrorCtxt, *FString::Printf(TEXT("Function '%s' on '%s' is deprecated: %s"), UTF8_TO_TCHAR(InPythonFuncName), *InFuncDef.Func->GetOwnerClass()->GetName(), *InFuncDef.DeprecationMessage.GetValue())) == -1)
251       Возвращает nullptr
255   Если (InFuncDef.Func->ChildProperties == nullptr)
258     Если (!PyUtil::InvokeFunctionCall(InObj, InFuncDef.Func, nullptr, InErrorCtxt))
260       Возвращает nullptr
263   Иначе
266     Вызывает PY_UFUNCTION_STACK(FuncParams, InFuncDef.Func)
267     Если (!PyUtil::InvokeFunctionCall(InObj, InFuncDef.Func, FuncParams.GetMemory(), InErrorCtxt))
269       Возвращает nullptr
271     Возвращает PyGenUtil::PackReturnValues(FuncParams.GetMemory(), InFuncDef.OutputParams, InErrorCtxt, *FString::Printf(TEXT("function '%s.%s' on '%s'"), *InFuncDef.Func->GetOwnerClass()->GetName(), *InFuncDef.Func->GetName(), *InObj->GetName()))
275 Операция — Py_RETURN_NONE
```

<a id="sym-316561"></a>

## FPyWrapperObject::CallFunction_Impl

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.cpp, строка 278 · function

```
PyObject * FPyWrapperObject::CallFunction_Impl(UObject * InObj,PyObject * InArgs,PyObject * InKwds,const PyGenUtil::FGeneratedWrappedFunction & InFuncDef,const char * InPythonFuncName,const TCHAR * InErrorCtxt)
```

AST · строки 278–322

```
280 Объявляет — TArray<PyObject*> Params;
281 Если (!PyGenUtil::ParseMethodParameters(InArgs, InKwds, InFuncDef.InputParams, InPythonFuncName, Params))
283   Возвращает nullptr
286 Если (InObj && ensureAlways(InFuncDef.Func))
289   Если (InFuncDef.DeprecationMessage.IsSet())
291     Если (PyUtil::SetPythonWarning(PyExc_DeprecationWarning, InErrorCtxt, *FString::Printf(TEXT("Function '%s' on '%s' is deprecated: %s"), UTF8_TO_TCHAR(InPythonFuncName), *InFuncDef.Func->GetOwnerClass()->GetName(), *InFuncDef.DeprecationMessage.GetValue())) == -1)
294       Возвращает nullptr
298   Вызывает PY_UFUNCTION_STACK(FuncParams, InFuncDef.Func)
299   Вызывает PyGenUtil::ApplyParamDefaults(FuncParams.GetMemory(), InFuncDef.InputParams)
300   Цикл — for (int32 ParamIndex = 0; ParamIndex < Params.Num(); ++ParamIndex)
302     Объявляет — const PyGenUtil::FGeneratedWrappedMethodParameter& ParamDef = InFuncDef.InputParams[ParamIndex];
304     Объявляет — PyObject* PyValue = Params[ParamIndex];
305     Если (PyValue)
307       Если (!PyConversion::NativizeProperty_InContainer(PyValue, ParamDef.ParamProp, FuncParams.GetMemory(), 0))
309         Вызывает PyUtil::SetPythonError(PyExc_TypeError, InErrorCtxt, *FString::Printf(TEXT("Failed to convert parameter '%s' when calling function '%s.%s' on '%s'"), UTF8_TO_TCHAR(ParamDef.ParamName.GetData()), *InFuncDef.Func->GetOwnerClass()->GetName(), *InFuncDef.Func->GetName(), *InObj->GetName()))
310         Возвращает nullptr
314   Если (!PyUtil::InvokeFunctionCall(InObj, InFuncDef.Func, FuncParams.GetMemory(), InErrorCtxt))
316     Возвращает nullptr
318   Возвращает PyGenUtil::PackReturnValues(FuncParams.GetMemory(), InFuncDef.OutputParams, InErrorCtxt, *FString::Printf(TEXT("function '%s.%s' on '%s'"), *InFuncDef.Func->GetOwnerClass()->GetName(), *InFuncDef.Func->GetName(), *InObj->GetName()))
321 Операция — Py_RETURN_NONE
```

<a id="sym-316562"></a>

## FPyWrapperObject::CallClassMethodNoArgs_Impl

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.cpp, строка 324 · function

```
PyObject * FPyWrapperObject::CallClassMethodNoArgs_Impl(PyTypeObject * InType,void * InClosure)
```

AST · строки 324–328

```
326 Объявляет — const PyGenUtil::FGeneratedWrappedMethod* Closure = (PyGenUtil::FGeneratedWrappedMethod*)InClosure;
327 Возвращает CallFunction(InType, Closure->MethodFunc, Closure->MethodName.GetData())
```

<a id="sym-316563"></a>

## FPyWrapperObject::CallClassMethodWithArgs_Impl

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.cpp, строка 330 · function

```
PyObject * FPyWrapperObject::CallClassMethodWithArgs_Impl(PyTypeObject * InType,PyObject * InArgs,PyObject * InKwds,void * InClosure)
```

AST · строки 330–334

```
332 Объявляет — const PyGenUtil::FGeneratedWrappedMethod* Closure = (PyGenUtil::FGeneratedWrappedMethod*)InClosure;
333 Возвращает CallFunction(InType, InArgs, InKwds, Closure->MethodFunc, Closure->MethodName.GetData())
```

<a id="sym-316564"></a>

## FPyWrapperObject::CallMethodNoArgs_Impl

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.cpp, строка 336 · function

```
PyObject * FPyWrapperObject::CallMethodNoArgs_Impl(FPyWrapperObject * InSelf,void * InClosure)
```

AST · строки 336–340

```
338 Объявляет — const PyGenUtil::FGeneratedWrappedMethod* Closure = (PyGenUtil::FGeneratedWrappedMethod*)InClosure;
339 Возвращает CallFunction(InSelf, Closure->MethodFunc, Closure->MethodName.GetData())
```

<a id="sym-316565"></a>

## FPyWrapperObject::CallMethodWithArgs_Impl

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.cpp, строка 342 · function

```
PyObject * FPyWrapperObject::CallMethodWithArgs_Impl(FPyWrapperObject * InSelf,PyObject * InArgs,PyObject * InKwds,void * InClosure)
```

AST · строки 342–346

```
344 Объявляет — const PyGenUtil::FGeneratedWrappedMethod* Closure = (PyGenUtil::FGeneratedWrappedMethod*)InClosure;
345 Возвращает CallFunction(InSelf, InArgs, InKwds, Closure->MethodFunc, Closure->MethodName.GetData())
```

<a id="sym-316566"></a>

## FPyWrapperObject::CallDynamicFunction_Impl

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.cpp, строка 348 · function

```
PyObject * FPyWrapperObject::CallDynamicFunction_Impl(FPyWrapperObject * InSelf,PyObject * InArgs,PyObject * InKwds,const PyGenUtil::FGeneratedWrappedFunction & InFuncDef,const PyGenUtil::FGeneratedWrappedMethodParameter & InSelfParam,const char * InPythonFuncName)
```

AST · строки 348–401

```
350 Объявляет — TArray<PyObject*> Params;
351 Если ((InArgs || InKwds) && !PyGenUtil::ParseMethodParameters(InArgs, InKwds, InFuncDef.InputParams, InPythonFuncName, Params))
353   Возвращает nullptr
356 Если (ensureAlways(InFuncDef.Func))
358   Объявляет — UClass* Class = InFuncDef.Func->GetOwnerClass();
359   Объявляет — UObject* Obj = Class->GetDefaultObject();
362   Если (InFuncDef.DeprecationMessage.IsSet())
364     Если (PyUtil::SetPythonWarning(PyExc_DeprecationWarning, InSelf, *FString::Printf(TEXT("Function '%s' on '%s' is deprecated: %s"), UTF8_TO_TCHAR(InPythonFuncName), *Class->GetName(), *InFuncDef.DeprecationMessage.GetValue())) == -1)
367       Возвращает nullptr
371   Вызывает PY_UFUNCTION_STACK(FuncParams, InFuncDef.Func)
372   Вызывает PyGenUtil::ApplyParamDefaults(FuncParams.GetMemory(), InFuncDef.InputParams)
373   Если (ensureAlways(CastField<FObjectPropertyBase>(InSelfParam.ParamProp)))
375     Объявляет — void* SelfArgInstance = InSelfParam.ParamProp->ContainerPtrToValuePtr<void>(FuncParams.GetMemory());
376     Вызывает CastField<FObjectPropertyBase>(InSelfParam.ParamProp)->SetObjectPropertyValue(SelfArgInstance, InSelf->ObjectInstance)
378   Цикл — for (int32 ParamIndex = 0; ParamIndex < Params.Num(); ++ParamIndex)
380     Объявляет — const PyGenUtil::FGeneratedWrappedMethodParameter& ParamDef = InFuncDef.InputParams[ParamIndex];
382     Объявляет — PyObject* PyValue = Params[ParamIndex];
383     Если (PyValue)
385       Если (!PyConversion::NativizeProperty_InContainer(PyValue, ParamDef.ParamProp, FuncParams.GetMemory(), 0))
387         Вызывает PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Failed to convert parameter '%s' when calling function '%s.%s' on '%s'"), UTF8_TO_TCHAR(ParamDef.ParamName.GetData()), *Class->GetName(), *InFuncDef.Func->GetName(), *Obj->GetName()))
388         Возвращает nullptr
392   Объявляет — const FString ErrorCtxt = PyUtil::GetErrorContext(InSelf);
393   Если (!PyUtil::InvokeFunctionCall(Obj, InFuncDef.Func, FuncParams.GetMemory(), *ErrorCtxt))
395     Возвращает nullptr
397   Возвращает PyGenUtil::PackReturnValues(FuncParams.GetMemory(), InFuncDef.OutputParams, *ErrorCtxt, *FString::Printf(TEXT("function '%s.%s' on '%s'"), *Class->GetName(), *InFuncDef.Func->GetName(), *Obj->GetName()))
400 Операция — Py_RETURN_NONE
```

<a id="sym-316567"></a>

## FPyWrapperObject::CallDynamicMethodNoArgs_Impl

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.cpp, строка 403 · function

```
PyObject * FPyWrapperObject::CallDynamicMethodNoArgs_Impl(FPyWrapperObject * InSelf,void * InClosure)
```

AST · строки 403–412

```
405 Если (!ValidateInternalState(InSelf))
407   Возвращает nullptr
410 Объявляет — const PyGenUtil::FGeneratedWrappedDynamicMethod* Closure = (PyGenUtil::FGeneratedWrappedDynamicMethod*)InClosure;
411 Возвращает CallDynamicFunction_Impl(InSelf, nullptr, nullptr, Closure->MethodFunc, Closure->SelfParam, Closure->MethodName.GetData())
```

<a id="sym-316568"></a>

## FPyWrapperObject::CallDynamicMethodWithArgs_Impl

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.cpp, строка 414 · function

```
PyObject * FPyWrapperObject::CallDynamicMethodWithArgs_Impl(FPyWrapperObject * InSelf,PyObject * InArgs,PyObject * InKwds,void * InClosure)
```

AST · строки 414–423

```
416 Если (!ValidateInternalState(InSelf))
418   Возвращает nullptr
421 Объявляет — const PyGenUtil::FGeneratedWrappedDynamicMethod* Closure = (PyGenUtil::FGeneratedWrappedDynamicMethod*)InClosure;
422 Возвращает CallDynamicFunction_Impl(InSelf, InArgs, InKwds, Closure->MethodFunc, Closure->SelfParam, Closure->MethodName.GetData())
```

<a id="sym-316569"></a>

## FPyWrapperObject::Getter_Impl

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.cpp, строка 425 · function

```
PyObject * FPyWrapperObject::Getter_Impl(FPyWrapperObject * InSelf,void * InClosure)
```

AST · строки 425–431

```
427 Объявляет — const PyGenUtil::FGeneratedWrappedGetSet* Closure = (PyGenUtil::FGeneratedWrappedGetSet*)InClosure;
428 Возвращает Closure->GetFunc.Func ? CallGetterFunction(InSelf, Closure->GetFunc) : GetPropertyValue(InSelf, Closure->Prop, Closure->GetSetName.GetData())
```

<a id="sym-316570"></a>

## FPyWrapperObject::Setter_Impl

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.cpp, строка 433 · function

```
int FPyWrapperObject::Setter_Impl(FPyWrapperObject * InSelf,PyObject * InValue,void * InClosure)
```

AST · строки 433–439

```
435 Объявляет — const PyGenUtil::FGeneratedWrappedGetSet* Closure = (PyGenUtil::FGeneratedWrappedGetSet*)InClosure;
436 Возвращает Closure->SetFunc.Func ? CallSetterFunction(InSelf, InValue, Closure->SetFunc) : SetPropertyValue(InSelf, InValue, Closure->Prop, Closure->GetSetName.GetData())
```

<a id="sym-316571"></a>

## InitializePyWrapperObjectType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.cpp, строка 441 · function

```
PyTypeObject InitializePyWrapperObjectType()
```

AST с фрагментами · строки 441–1159

```
443 Операция — struct FFuncs { static PyObject* New(PyTypeObject* InType, PyObject* InArgs, PyObject* InKwds) { return (PyObject*)FPyWrapperObject::New(InType); } static void Dealloc(FPyWrapperObject* InSelf) { FPyWrapperObject::Free(InSelf); } static int Init(FPyWrapperObject* InSelf, PyObject* InArgs, PyObject* InKwds) { UObject* InitValue = nullptr; UObject* ObjectOuter = GetTransientPackage(); FName ObjectName; // Parse the args { PyObject* PyOuterObj = nullptr; PyObject* PyNameObj = nullptr; static const char *ArgsKwdList[] = { "outer", "name", nullptr }; if (!PyArg_ParseTupleAndKeywords(InArgs, InKwds, "|OO:call", (char**)ArgsKwdList, &PyOuterObj, &PyNameObj)) { return -1; } if (PyOuterObj && !PyConversion::Nativize(PyOuterObj, ObjectOuter)) { PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Failed to convert 'outer' (%s) to 'Object'"), *PyUtil::GetFriendlyTypename(PyOuterObj))); return -1; } if (PyNameObj && !PyConversion::Nativize(PyNameObj, ObjectName)) { PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Failed to convert 'name' (%s) to 'Name'"), *PyUtil::GetFriendlyTypename(PyNameObj))); return -1; } } // Deprecated classes emit a warning { FString DeprecationMessage; if (FPyWrapperObjectMetaData::IsClassDeprecated(InSelf, &DeprecationMessage) && PyUtil::SetPythonWarning(PyExc_DeprecationWarning, InSelf, *FString::Printf(TEXT("Class '%s' is deprecated: %s"), UTF8_TO_TCHAR(Py_TYPE(InSelf)->tp_name), *DeprecationMessage)) == -1 ) { // -1 from SetPythonWarning means the warning should be an exception return -1; } } // Create the instance UClass* ObjClass = FPyWrapperObjectMetaData::GetClass(InSelf); InitValue = PyUtil::NewObject(ObjClass, ObjectOuter, ObjectName, nullptr, *PyUtil::GetErrorContext(InSelf)); if (!InitValue) { // PyUtil::NewObject should have set an error state return -1; } return FPyWrapperObject::Init(InSelf, InitValue); } static PyObject* Str(FPyWrapperObject* InSelf) { if (!FPyWrapperObject::ValidateInternalState(InSelf)) { return nullptr; } return PyUnicode_FromFormat("<Object '%s' (%p) Class '%s'>", TCHAR_TO_UTF8(*InSelf->ObjectInstance->GetPathName()), InSelf->ObjectInstance.Get(), TCHAR_TO_UTF8(*InSelf->ObjectInstance->GetClass()->GetName())); } static PyUtil::FPyHashType Hash(FPyWrapperObject* InSelf) { if (!FPyWrapperObject::ValidateInternalState(InSelf)) { return -1; } const PyUtil::FPyHashType PyHash = (PyUtil::FPyHashType)GetTypeHash(InSelf->ObjectInstance); return PyHash != -1 ? PyHash : 0; } }
532 Операция — struct FMethods { static PyObject* PostInit(FPyWrapperObject* InSelf) { Py_RETURN_NONE; } static PyObject* Cast(PyTypeObject* InType, PyObject* InArgs) { PyObject* PyObj = nullptr; if (PyArg_ParseTuple(InArgs, "O:cast", &PyObj)) { PyObject* PyCastResult = (PyObject*)FPyWrapperObject::CastPyObject(PyObj, InType); if (!PyCastResult) { PyUtil::SetPythonError(PyExc_TypeError, InType, *FString::Printf(TEXT("Cannot cast type '%s' to '%s'"), *PyUtil::GetFriendlyTypename(PyObj), *PyUtil::GetFriendlyTypename(InType))); } return PyCastResult; } return nullptr; } static PyObject* GetDefaultObject(PyTypeObject* InType) { UClass* Class = FPyWrapperObjectMetaData::GetClass(InType); UObject* CDO = Class ? Class->GetDefaultObject() : nullptr; return PyConversion::Pythonize(CDO); } static PyObject* StaticClass(PyTypeObject* InType) { UClass* Class = FPyWrapperObjectMetaData::GetClass(InType); return PyConversion::PythonizeClass(Class); } static PyObject* GetClass(FPyWrapperObject* InSelf) { if (!FPyWrapperObject::ValidateInternalState(InSelf)) { return nullptr; } return PyConversion::PythonizeClass(InSelf->ObjectInstance->GetClass()); } static PyObject* GetOuter(FPyWrapperObject* InSelf) { if (!FPyWrapperObject::ValidateInternalState(InSelf)) { return nullptr; } return PyConversion::Pythonize(InSelf->ObjectInstance->GetOuter()); } static PyObject* GetTypedOuter(FPyWrapperObject* InSelf, PyObject* InArgs) { if (!FPyWrapperObject::ValidateInternalState(InSelf)) { return nullptr; } PyObject* PyOuterType = nullptr; if (!PyArg_ParseTuple(InArgs, "O:get_typed_outer", &PyOuterType)) { return nullptr; } UClass* OuterType = nullptr; if (!PyConversion::NativizeClass(PyOuterType, OuterType, UObject::StaticClass())) { return nullptr; } return PyConversion::Pythonize(InSelf->ObjectInstance->GetTypedOuter(OuterType)); } static PyObject* GetOutermost(FPyWrapperObject* InSelf) { if (!FPyWrapperObject::ValidateInternalState(InSelf)) { return nullptr; } return PyConversion::Pythonize(InSelf->ObjectInstance->GetOutermost()); } static PyObject* IsPackageExternal(FPyWrapperObject* InSelf) { if (!FPyWrapperObject::ValidateInternalState(InSelf)) { return nullptr; } const bool bIsPackageExternal = InSelf->ObjectInstance->IsPackageExternal(); return PyConversion::Pythonize(bIsPackageExternal); } static PyObject* GetPackage(FPyWrapperObject* InSelf) { if (!FPyWrapperObject::ValidateInternalState(InSelf)) { return nullptr; } return PyConversion::Pythonize(InSelf->ObjectInstance->GetPackage()); } static PyObject* GetName(FPyWrapperObject* InSelf) { if (!FPyWrapperObject::ValidateInternalState(InSelf)) { return nullptr; } return PyConversion::Pythonize(InSelf->ObjectInstance->GetName()); } static PyObject* GetFName(FPyWrapperObject* InSelf) { if (!FPyWrapperObject::ValidateInternalState(InSelf)) { return nullptr; } return PyConversion::Pythonize(InSelf->ObjectInstance->GetFName()); } static PyObject* GetFullName(FPyWrapperObject* InSelf) { if (!FPyWrapperObject::ValidateInternalState(InSelf)) { return nullptr; } return PyConversion::Pythonize(InSelf->ObjectInstance->GetFullName()); } static PyObject* GetPathName(FPyWrapperObject* InSelf) { if (!FPyWrapperObject::ValidateInternalState(InSelf)) { return nullptr; } return PyConversion::Pythonize(InSelf->ObjectInstance->GetPathName()); } static PyObject* GetWorld(FPyWrapperObject* InSelf) { if (!FPyWrapperObject::ValidateInternalState(InSelf)) { return nullptr; } return PyConversion::Pythonize(InSelf->ObjectInstance->GetWorld()); } static PyObject* Modify(FPyWrapperObject* InSelf, PyObject* InArgs) { if (!FPyWrapperObject::ValidateInternalState(InSelf)) { return nullptr; } PyObject* PyAlwaysMarkDirty = nullptr; if (!PyArg_ParseTuple(InArgs, "|O:modify", &PyAlwaysMarkDirty)) { return nullptr; } bool bAlwaysMarkDirty = true; if (PyAlwaysMarkDirty && !PyConversion::Nativize(PyAlwaysMarkDirty, bAlwaysMarkDirty)) { return nullptr; } const bool bResult = InSelf->ObjectInstance->Modify(bAlwaysMarkDirty); return PyConversion::Pythonize(bResult); } static PyObject* Rename(FPyWrapperObject* InSelf, PyObject* InArgs, PyObject* InKwds) { if (!FPyWrapperObject::ValidateInternalState(InSelf)) { return nullptr; } PyObject* PyNameObj = nullptr; PyObject* PyOuterObj = nullptr; static const char *ArgsKwdList[] = { "name", "outer", nullptr }; if (!PyArg_ParseTupleAndKeywords(InArgs, InKwds, "|OO:rename", (char**)ArgsKwdList, &PyNameObj, &PyOuterObj)) { return nullptr; } FName NewName; if (PyNameObj && PyNameObj != Py_None && !PyConversion::Nativize(PyNameObj, NewName)) { PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Failed to convert 'name' (%s) to 'Name'"), *PyUtil::GetFriendlyTypename(PyNameObj))); return nullptr; } UObject* NewOuter = nullptr; if (PyOuterObj && !PyConversion::Nativize(PyOuterObj, NewOuter)) { PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Failed to convert 'outer' (%s) to 'Object'"), *PyUtil::GetFriendlyTypename(PyOuterObj))); return nullptr; } const bool bResult = InSelf->ObjectInstance->Rename(NewName.IsNone() ? nullptr : *NewName.ToString(), NewOuter); return PyConversion::Pythonize(bResult); } static PyGenUtil::FGeneratedWrappedProperty FindEditorPropertyImpl(FPyWrapperObject* InSelf, const FName InPythonPropName) { PyGenUtil::FGeneratedWrappedProperty WrappedPropDef; const UClass* Class = InSelf->ObjectInstance->GetClass(); const FName ResolvedName = FPyWrapperObjectMetaData::ResolvePropertyName(InSelf, InPythonPropName); const FProperty* ResolvedProp = Class->FindPropertyByName(ResolvedName); if (InSelf->ObjectInstance->HasAnyFlags(RF_ClassDefaultObject) && (!ResolvedProp || ResolvedProp->HasAnyPropertyFlags(CPF_Deprecated))) { // Look for a sparse member of the same name - the sparse data is treated as an extension of the class default object by the details panel if (const UStruct* SparseDataStruct = Class->GetSparseClassDataStruct()) { if (const FProperty* SparseProp = SparseDataStruct->FindPropertyByName(ResolvedName)) { ResolvedProp = SparseProp; } } } if (!ResolvedProp) { PyUtil::SetPythonError(PyExc_Exception, InSelf, *FString::Printf(TEXT("Failed to find property '%s' for attribute '%s' on '%s'"), *ResolvedName.ToString(), *InPythonPropName.ToString(), *Class->GetName())); return WrappedPropDef; } // If the owner class is set then this property is from 'self', otherwise it's from the sparse class data
			const bool bPropertyIsOwnedBySelf = ResolvedProp->GetOwnerClass() != nullptr;

			TOptional<FString> PropDeprecationMessage;
			if (bPropertyIsOwnedBySelf)
			{
				FString PropDeprecationMessageStr;
				if (FPyWrapperObjectMetaData::IsPropertyDeprecated(InSelf, InPythonPropName, &PropDeprecationMessageStr))
				{
					PropDeprecationMessage = MoveTemp(PropDeprecationMessageStr);
				}
			}
			
			if (PropDeprecationMessage.IsSet())
			{
				WrappedPropDef.SetProperty(ResolvedProp, PyGenUtil::FGeneratedWrappedProperty::SPF_None);
				WrappedPropDef.DeprecationMessage = MoveTemp(PropDeprecationMessage);
			}
			else
			{
				WrappedPropDef.SetProperty(ResolvedProp);
			}

			return WrappedPropDef;
		}

		static PyObject* GetEditorProperty(FPyWrapperObject* InSelf, PyObject* InArgs, PyObject* InKwds)
		{
			if (!FPyWrapperObject::ValidateInternalState(InSelf))
			{
				return nullptr;
			}

			PyObject* PyNameObj = nullptr;

			static const char *ArgsKwdList[] = { "name", nullptr };
			if (!PyArg_ParseTupleAndKeywords(InArgs, InKwds, "O:get_editor_property", (char**)ArgsKwdList, &PyNameObj))
			{
				return nullptr;
			}

			FName Name;
			if (!PyConversion::Nativize(PyNameObj, Name))
			{
				PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Failed to convert 'name' (%s) to 'Name'"), *PyUtil::GetFriendlyTypename(PyNameObj)));
				return nullptr;
			}

			const PyGenUtil::FGeneratedWrappedProperty WrappedPropDef = FindEditorPropertyImpl(InSelf, Name);
			if (!WrappedPropDef.Prop)
			{
				return nullptr;
			}

			// If the owner class is set then this property is from 'self', otherwise it's from the sparse class data const bool bPropertyIsOwnedBySelf = WrappedPropDef.Prop->GetOwnerClass() != nullptr; UClass* Class = InSelf->ObjectInstance->GetClass(); if (bPropertyIsOwnedBySelf) { return PyGenUtil::GetPropertyValue(Class, InSelf->ObjectInstance, WrappedPropDef, TCHAR_TO_UTF8(*Name.ToString()), (PyObject*)InSelf, *PyUtil::GetErrorContext(InSelf)); } else { const UScriptStruct* SparseDataStruct = Class->GetSparseClassDataStruct(); const void* SparseData = Class->GetSparseClassData(EGetSparseClassDataMethod::ArchetypeIfNull); if (SparseDataStruct && SparseData) { return PyGenUtil::GetPropertyValue(SparseDataStruct, SparseData, WrappedPropDef, TCHAR_TO_UTF8(*Name.ToString()), (PyObject*)InSelf, *PyUtil::GetErrorContext(InSelf)); } else { PyUtil::SetPythonError(PyExc_Exception, InSelf, *FString::Printf(TEXT("Failed to get sparse data for '%s'"), *Class->GetName())); return nullptr; } } } static PyObject* SetEditorProperty(FPyWrapperObject* InSelf, PyObject* InArgs, PyObject* InKwds) { if (!FPyWrapperObject::ValidateInternalState(InSelf)) { return nullptr; } PyObject* PyNameObj = nullptr; PyObject* PyValueObj = nullptr; PyObject* PyNotifyModeObj = nullptr; static const char *ArgsKwdList[] = { "name", "value", "notify_mode", nullptr }; if (!PyArg_ParseTupleAndKeywords(InArgs, InKwds, "OO|O:set_editor_property", (char**)ArgsKwdList, &PyNameObj, &PyValueObj, &PyNotifyModeObj)) { return nullptr; } FName Name; if (!PyConversion::Nativize(PyNameObj, Name)) { PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Failed to convert 'name' (%s) to 'Name'"), *PyUtil::GetFriendlyTypename(PyNameObj))); return nullptr; } static const UEnum* PropertyAccessChangeNotifyModeEnum = FindObjectChecked<UEnum>(nullptr, TEXT("/Script/CoreUObject.EPropertyAccessChangeNotifyMode")); EPropertyAccessChangeNotifyMode NotifyMode = EPropertyAccessChangeNotifyMode::Default; if (PyNotifyModeObj && !PyConversion::NativizeEnumEntry(PyNotifyModeObj, PropertyAccessChangeNotifyModeEnum, NotifyMode)) { PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Failed to convert 'notify_mode' (%s) to 'PropertyAccessChangeNotifyMode'"), *PyUtil::GetFriendlyTypename(PyNotifyModeObj))); return nullptr; } const PyGenUtil::FGeneratedWrappedProperty WrappedPropDef = FindEditorPropertyImpl(InSelf, Name); if (!WrappedPropDef.Prop) { return nullptr; } // If the object is a template, gather instances (including subclass CDOs) inheriting their property value from this template. // Those instances are passed into PyGenUtil::SetPropertyValue so that they will receive the value change as well. TArray<void*> ArchetypeInsts; const bool bIsObjectTemplate = PropertyAccessUtil::IsObjectTemplate(InSelf->ObjectInstance); if (bIsObjectTemplate) { PropertyAccessUtil::GetArchetypeInstancesInheritingPropertyValue_AsContainerData(WrappedPropDef.Prop, InSelf->ObjectInstance, ArchetypeInsts); } // If the owner class is set then this property is from 'self', otherwise it's from the sparse class data
			const bool bPropertyIsOwnedBySelf = WrappedPropDef.Prop->GetOwnerClass() != nullptr;
			UClass* Class = InSelf->ObjectInstance->GetClass();
			if (bPropertyIsOwnedBySelf)
			{
				const TUniquePtr<FPropertyAccessChangeNotify> ChangeNotify = FPyWrapperOwnerContext((PyObject*)InSelf, WrappedPropDef.Prop).BuildChangeNotify(NotifyMode);
				const int Result = PyGenUtil::SetPropertyValue(Class, InSelf->ObjectInstance, PyValueObj, WrappedPropDef, TCHAR_TO_UTF8(*Name.ToString()), ChangeNotify.Get(), PropertyAccessUtil::EditorReadOnlyFlags, bIsObjectTemplate, *PyUtil::GetErrorContext(InSelf), ArchetypeInsts);
				if (Result != 0)
				{
					return nullptr;
				}
			}
			else
			{
				const UScriptStruct* SparseDataStruct = Class->GetSparseClassDataStruct();
				void* SparseData = Class->GetOrCreateSparseClassData();
				if (SparseDataStruct && SparseData)
				{
					const TUniquePtr<FPropertyAccessChangeNotify> ChangeNotify = FPyWrapperOwnerContext((PyObject*)InSelf, WrappedPropDef.Prop).BuildChangeNotify(NotifyMode);
					const int Result = PyGenUtil::SetPropertyValue(SparseDataStruct, SparseData, PyValueObj, WrappedPropDef, TCHAR_TO_UTF8(*Name.ToString()), ChangeNotify.Get(), PropertyAccessUtil::EditorReadOnlyFlags, bIsObjectTemplate, *PyUtil::GetErrorContext(InSelf), ArchetypeInsts);
					if (Result != 0)
					{
						return nullptr;
					}
				}
				else
				{
					PyUtil::SetPythonError(PyExc_Exception, InSelf, *FString::Printf(TEXT("Failed to get sparse data for '%s'"), *Class->GetName()));
					return nullptr;
				}
			}

			Py_RETURN_NONE;
		}

		static PyObject* SetEditorProperties(FPyWrapperObject* InSelf, PyObject* InArgs, PyObject* InKwds)
		{
			if (!FPyWrapperObject::ValidateInternalState(InSelf))
			{
				return nullptr;
			}

			PyObject* PyPropertyInfoDict = nullptr;
			if (!PyArg_ParseTuple(InArgs, "O:set_editor_properties", &PyPropertyInfoDict))
			{
				return nullptr;
			}

			if (!PyUtil::IsMappingType(PyPropertyInfoDict))
			{
				PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("'property_info' (%s) is expected to be a mapping type (eg, dict)"), *PyUtil::GetFriendlyTypename(PyPropertyInfoDict)));
				return nullptr;
			}

			// Build up the list of properties and their new values
			typedef TTuple<FName, PyGenUtil::FGeneratedWrappedProperty, FPyObjectPtr> FPropertyInfoPair;
			TArray<FPropertyInfoPair> PropertyInfos;
			{
				FPyObjectPtr PyPropertyInfoDictIter = FPyObjectPtr::StealReference(PyObject_GetIter(PyPropertyInfoDict));
				if (PyPropertyInfoDictIter)
				{
					FPyObjectPtr PyKeyItem;
					while ((PyKeyItem = FPyObjectPtr::StealReference(PyIter_Next(PyPropertyInfoDictIter))))
					{
						FName Name;
						if (!PyConversion::Nativize(PyKeyItem, Name))
						{
							PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Failed to convert dict key (%s) to 'Name'"), *PyUtil::GetFriendlyTypename(PyKeyItem)));
							return nullptr;
						}

						PyGenUtil::FGeneratedWrappedProperty WrappedPropDef = FindEditorPropertyImpl(InSelf, Name);
						if (!WrappedPropDef.Prop)
						{
							return nullptr;
						}

						FPyObjectPtr PyValueItem = FPyObjectPtr::StealReference(PyObject_GetItem(PyPropertyInfoDict, PyKeyItem));
						if (ensure(PyValueItem))
						{
							PropertyInfos.Add(MakeTuple(Name, MoveTemp(WrappedPropDef), MoveTemp(PyValueItem)));
						}
					}

					// Iteration error?
					if (PyErr_Occurred())
					{
						return nullptr;
					}
				}
			}

			// At this point we know that every property we were asked to set was found, but not that the values are going to be compatible
			// Checking value coercion is tricky without actually doing the conversion, so we'll assume that this point that we need to do the change notifies InSelf->ObjectInstance->PreEditChange(nullptr); ON_SCOPE_EXIT { InSelf->ObjectInstance->PostEditChange(); }; // Try and set the value of each property UClass* Class = InSelf->ObjectInstance->GetClass(); const bool bIsObjectTemplate = PropertyAccessUtil::IsObjectTemplate(InSelf->ObjectInstance); for (const FPropertyInfoPair& PropertyInfo : PropertyInfos) { const FName Name = PropertyInfo.Get<0>(); const PyGenUtil::FGeneratedWrappedProperty& WrappedPropDef = PropertyInfo.Get<1>(); PyObject* PyValueObj = PropertyInfo.Get<2>().GetPtr(); // If the object is a template, gather instances (including subclass CDOs) inheriting their property value from this template. // Those instances are passed into PyGenUtil::SetPropertyValue so that they will receive the value change as well. // Each property can have a different set of archetype instances that are inheriting the value. TArray<void*> ArchetypeInsts; if (bIsObjectTemplate) { PropertyAccessUtil::GetArchetypeInstancesInheritingPropertyValue_AsContainerData(WrappedPropDef.Prop, InSelf->ObjectInstance, ArchetypeInsts); } // If the owner class is set then this property is from 'self', otherwise it's from the sparse class data
				const bool bPropertyIsOwnedBySelf = WrappedPropDef.Prop->GetOwnerClass() != nullptr;
				if (bPropertyIsOwnedBySelf)
				{
					const int Result = PyGenUtil::SetPropertyValue(Class, InSelf->ObjectInstance, PyValueObj, WrappedPropDef, TCHAR_TO_UTF8(*Name.ToString()), nullptr, PropertyAccessUtil::EditorReadOnlyFlags, bIsObjectTemplate, *PyUtil::GetErrorContext(InSelf), ArchetypeInsts);
					if (Result != 0)
					{
						return nullptr;
					}
				}
				else
				{
					const UScriptStruct* SparseDataStruct = Class->GetSparseClassDataStruct();
					void* SparseData = Class->GetOrCreateSparseClassData();
					if (SparseDataStruct && SparseData)
					{
						const int Result = PyGenUtil::SetPropertyValue(SparseDataStruct, SparseData, PyValueObj, WrappedPropDef, TCHAR_TO_UTF8(*Name.ToString()), nullptr, PropertyAccessUtil::EditorReadOnlyFlags, bIsObjectTemplate, *PyUtil::GetErrorContext(InSelf), ArchetypeInsts);
						if (Result != 0)
						{
							return nullptr;
						}
					}
					else
					{
						PyUtil::SetPythonError(PyExc_Exception, InSelf, *FString::Printf(TEXT("Failed to get sparse data for '%s'"), *Class->GetName()));
						return nullptr;
					}
				}
			}

			Py_RETURN_NONE;
		}

		static PyObject* CallMethod(FPyWrapperObject* InSelf, PyObject* InArgs, PyObject* InKwds)
		{
			if (!FPyWrapperObject::ValidateInternalState(InSelf))
			{
				return nullptr;
			}

			PyObject* PyNameObj = nullptr;
			PyObject* PyArgsObj = nullptr;
			PyObject* PyKwargsObj = nullptr;

			static const char* ArgsKwdList[] = { "name", "args", "kwargs", nullptr };
			if (!PyArg_ParseTupleAndKeywords(InArgs, InKwds, "O|OO:call_method", (char**)ArgsKwdList, &PyNameObj, &PyArgsObj, &PyKwargsObj))
			{
				return nullptr;
			}

			FName Name;
			if (!PyConversion::Nativize(PyNameObj, Name))
			{
				PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Failed to convert 'name' (%s) to 'Name'"), *PyUtil::GetFriendlyTypename(PyNameObj)));
				return nullptr;
			}

			// Args must be a tuple
			if (PyArgsObj && !PyTuple_Check(PyArgsObj))
			{
				PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("'args' (%s) must be 'tuple'"), *PyUtil::GetFriendlyTypename(PyArgsObj)));
				return nullptr;
			}

			// Kwargs must be a dict
			if (PyKwargsObj && !PyDict_Check(PyKwargsObj))
			{
				PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("'kwargs' (%s) must be 'dict'"), *PyUtil::GetFriendlyTypename(PyKwargsObj)));
				return nullptr;
			}

			// Find the named function we want to call
			const UFunction* Func = InSelf->ObjectInstance->GetClass()->FindFunctionByName(Name);
			if (!Func)
			{
				PyUtil::SetPythonError(PyExc_Exception, InSelf, *FString::Printf(TEXT("Failed to find function '%s' on '%s'"), *Name.ToString(), *InSelf->ObjectInstance->GetClass()->GetName())); return nullptr; } // Args must always be set to a tuple, even if empty, for the parameter validation to work FPyObjectPtr EmptyArgs; if (!PyArgsObj) { EmptyArgs = FPyObjectPtr::StealReference(PyTuple_New(0)); PyArgsObj = EmptyArgs; } // Build temporary glue for this function and call it const FString PythonFunctionName = PyGenUtil::PythonizeName(Func->GetName(), PyGenUtil::EPythonizeNameCase::Lower); PyGenUtil::FGeneratedWrappedFunction GeneratedWrappedFunction; GeneratedWrappedFunction.SetFunction(Func); return FPyWrapperObject::CallFunction(InSelf, PyArgsObj, PyKwargsObj, GeneratedWrappedFunction, TCHAR_TO_UTF8(*PythonFunctionName)); } }
1114 Объявляет — static PyMethodDef PyMethods[] = { { PyGenUtil::PostInitFuncName, PyCFunctionCast(&FMethods::PostInit), METH_NOARGS, "_post_init(self) -> None -- called during Unreal object initialization (equivalent to PostInitProperties in C++)" }, { "cast", PyCFunctionCast(&FMethods::Cast), METH_VARARGS | METH_CLASS, "cast(cls: Type[_T], object: object) -> _T -- cast the given object to this Unreal object type or raise an exception if the cast is not possible" }, { "get_default_object", PyCFunctionCast(&FMethods::GetDefaultObject), METH_NOARGS | METH_CLASS, "get_default_object(cls: Type[_T]) -> _T -- get the Unreal class default object (CDO) of this type" }, { "static_class", PyCFunctionCast(&FMethods::StaticClass), METH_NOARGS | METH_CLASS, "static_class(cls) -> Class -- get the Unreal class of this type" }, { "get_class", PyCFunctionCast(&FMethods::GetClass), METH_NOARGS, "get_class(self) -> Class -- get the Unreal class of this instance" }, { "get_outer", PyCFunctionCast(&FMethods::GetOuter), METH_NOARGS, "get_outer(self) -> Any -- get the outer object from this instance (if any)" }, { "get_typed_outer", PyCFunctionCast(&FMethods::GetTypedOuter), METH_VARARGS, "get_typed_outer(self, type: Union[Class, type]) -> Any -- get the first outer object of the given type from this instance (if any)" }, { "get_outermost", PyCFunctionCast(&FMethods::GetOutermost), METH_NOARGS, "get_outermost(self) -> Package -- get the outermost object (the package) from this instance" }, { "is_package_external", PyCFunctionCast(&FMethods::IsPackageExternal), METH_NOARGS, "is_package_external(self) -> bool -- returns true if this instance has a different package than its outer's package" }, { "get_package", PyCFunctionCast(&FMethods::GetPackage), METH_NOARGS, "get_package(self) -> Package -- get the package directly associated with this instance" }, { "get_name", PyCFunctionCast(&FMethods::GetName), METH_NOARGS, "get_name(self) -> str -- get the name of this instance" }, { "get_fname", PyCFunctionCast(&FMethods::GetFName), METH_NOARGS, "get_fname(self) -> Name -- get the name of this instance" }, { "get_full_name", PyCFunctionCast(&FMethods::GetFullName), METH_NOARGS, "get_full_name(self) -> str -- get the full name (class name + full path) of this instance" }, { "get_path_name", PyCFunctionCast(&FMethods::GetPathName), METH_NOARGS, "get_path_name(self) -> str -- get the path name of this instance" }, { "get_world", PyCFunctionCast(&FMethods::GetWorld), METH_NOARGS, "get_world(self) -> Optional[World] -- get the world associated with this instance (if any)" }, { "modify", PyCFunctionCast(&FMethods::Modify), METH_VARARGS, "modify(self, always_mark_dirty: bool = True) -> bool -- inform that this instance is about to be modified (tracks changes for undo/redo if transactional)" }, { "rename", PyCFunctionCast(&FMethods::Rename), METH_VARARGS | METH_KEYWORDS, "rename(self, name: Union[Name, str]=\"None\", outer: Optional[Object]=None) -> bool -- rename this instance and/or change its outer" }, { "get_editor_property", PyCFunctionCast(&FMethods::GetEditorProperty), METH_VARARGS | METH_KEYWORDS, "get_editor_property(self, name: str) -> object -- get the value of any property visible to the editor" }, { "set_editor_property", PyCFunctionCast(&FMethods::SetEditorProperty), METH_VARARGS | METH_KEYWORDS, "set_editor_property(self, name: str, value: object, notify_mode: PropertyAccessChangeNotifyMode=PropertyAccessChangeNotifyMode.DEFAULT) -> None -- set the value of any property visible to the editor, ensuring that the pre/post change notifications are called" }, { "set_editor_properties", PyCFunctionCast(&FMethods::SetEditorProperties), METH_VARARGS, "set_editor_properties(self, properties: Mapping[str, object]) -> None -- set the value of any properties visible to the editor (from a name->value dict), ensuring that the pre/post change notifications are called" }, { "call_method", PyCFunctionCast(&FMethods::CallMethod), METH_VARARGS | METH_KEYWORDS, "call_method(self, name: str, *args: Tuple[object, ...], **kwargs: Mapping[str, object]) -> Any -- call a method on this object via Unreal reflection using the given ordered (a tuple passed as args) or named (a dict passed as kwargs) argument data - allows calling methods that don't have Python glue" }, { nullptr, nullptr, 0, nullptr } };
1139 Объявляет — PyTypeObject PyType = { PyVarObject_HEAD_INIT(nullptr, 0) "_ObjectBase", /* tp_name */ sizeof(FPyWrapperObject), /* tp_basicsize */ };
1145 Записывает в PyType.tp_base значение &PyWrapperBaseType
1146 Записывает в PyType.tp_new значение (newfunc)&FFuncs::New
1147 Записывает в PyType.tp_dealloc значение (destructor)&FFuncs::Dealloc
1148 Записывает в PyType.tp_init значение (initproc)&FFuncs::Init
1149 Записывает в PyType.tp_str значение (reprfunc)&FFuncs::Str
1150 Записывает в PyType.tp_repr значение (reprfunc)&FFuncs::Str
1151 Записывает в PyType.tp_hash значение (hashfunc)&FFuncs::Hash
1153 Записывает в PyType.tp_methods значение PyMethods
1155 Записывает в PyType.tp_flags значение Py_TPFLAGS_DEFAULT | Py_TPFLAGS_BASETYPE
1156 Записывает в PyType.tp_doc значение "Type for all Unreal exposed object instances"
1158 Возвращает PyType
```

<a id="sym-316572"></a>

## InitializePyWrapperObjectType::FFuncs::New

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.cpp, строка 445 · function

```
PyObject * InitializePyWrapperObjectType::FFuncs::New(PyTypeObject * InType,PyObject * InArgs,PyObject * InKwds)
```

AST · строки 445–448

```
447 Возвращает (PyObject*)FPyWrapperObject::New(InType)
```

<a id="sym-316573"></a>

## InitializePyWrapperObjectType::FFuncs::Dealloc

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.cpp, строка 450 · function

```
void InitializePyWrapperObjectType::FFuncs::Dealloc(FPyWrapperObject * InSelf)
```

Передаёт управление FPyWrapperObject::Free с аргументами InSelf. Сам вызов записан как отдельная инструкция.

AST · строки 450–453

```
452 Вызывает FPyWrapperObject::Free(InSelf)
```

<a id="sym-316574"></a>

## InitializePyWrapperObjectType::FFuncs::Init

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.cpp, строка 455 · function

```
int InitializePyWrapperObjectType::FFuncs::Init(FPyWrapperObject * InSelf,PyObject * InArgs,PyObject * InKwds)
```

AST · строки 455–508

```
457 Объявляет — UObject* InitValue = nullptr;
459 Объявляет — UObject* ObjectOuter = GetTransientPackage();
460 Объявляет — FName ObjectName;
464 Объявляет — PyObject* PyOuterObj = nullptr;
465 Объявляет — PyObject* PyNameObj = nullptr;
467 Объявляет — static const char *ArgsKwdList[] = { "outer", "name", nullptr };
468 Если (!PyArg_ParseTupleAndKeywords(InArgs, InKwds, "|OO:call", (char**)ArgsKwdList, &PyOuterObj, &PyNameObj))
470   Возвращает -1
473 Если (PyOuterObj && !PyConversion::Nativize(PyOuterObj, ObjectOuter))
475   Вызывает PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Failed to convert 'outer' (%s) to 'Object'"), *PyUtil::GetFriendlyTypename(PyOuterObj)))
476   Возвращает -1
479 Если (PyNameObj && !PyConversion::Nativize(PyNameObj, ObjectName))
481   Вызывает PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Failed to convert 'name' (%s) to 'Name'"), *PyUtil::GetFriendlyTypename(PyNameObj)))
482   Возвращает -1
488 Объявляет — FString DeprecationMessage;
489 Если (FPyWrapperObjectMetaData::IsClassDeprecated(InSelf, &DeprecationMessage) && PyUtil::SetPythonWarning(PyExc_DeprecationWarning, InSelf, *FString::Printf(TEXT("Class '%s' is deprecated: %s"), UTF8_TO_TCHAR(Py_TYPE(InSelf)->tp_name), *DeprecationMessage)) == -1 )
494   Возвращает -1
499 Объявляет — UClass* ObjClass = FPyWrapperObjectMetaData::GetClass(InSelf);
500 Записывает в InitValue значение PyUtil::NewObject(ObjClass, ObjectOuter, ObjectName, nullptr, *PyUtil::GetErrorContext(InSelf))
501 Если (!InitValue)
504   Возвращает -1
507 Возвращает FPyWrapperObject::Init(InSelf, InitValue)
```

<a id="sym-316575"></a>

## InitializePyWrapperObjectType::FFuncs::Str

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.cpp, строка 510 · function

```
PyObject * InitializePyWrapperObjectType::FFuncs::Str(FPyWrapperObject * InSelf)
```

AST · строки 510–518

```
512 Если (!FPyWrapperObject::ValidateInternalState(InSelf))
514   Возвращает nullptr
517 Возвращает PyUnicode_FromFormat("<Object '%s' (%p) Class '%s'>", TCHAR_TO_UTF8(*InSelf->ObjectInstance->GetPathName()), InSelf->ObjectInstance.Get(), TCHAR_TO_UTF8(*InSelf->ObjectInstance->GetClass()->GetName()))
```

<a id="sym-316576"></a>

## InitializePyWrapperObjectType::FFuncs::Hash

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.cpp, строка 520 · function

```
PyUtil::FPyHashType InitializePyWrapperObjectType::FFuncs::Hash(FPyWrapperObject * InSelf)
```

AST · строки 520–529

```
522 Если (!FPyWrapperObject::ValidateInternalState(InSelf))
524   Возвращает -1
527 Объявляет — const PyUtil::FPyHashType PyHash = (PyUtil::FPyHashType)GetTypeHash(InSelf->ObjectInstance);
528 Возвращает PyHash != -1 ? PyHash : 0
```

<a id="sym-316577"></a>

## InitializePyWrapperObjectType::FMethods::PostInit

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.cpp, строка 534 · function

```
PyObject * InitializePyWrapperObjectType::FMethods::PostInit(FPyWrapperObject * InSelf)
```

AST · строки 534–537

```
536 Операция — Py_RETURN_NONE
```

<a id="sym-316578"></a>

## InitializePyWrapperObjectType::FMethods::Cast

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.cpp, строка 539 · function

```
PyObject * InitializePyWrapperObjectType::FMethods::Cast(PyTypeObject * InType,PyObject * InArgs)
```

AST · строки 539–553

```
541 Объявляет — PyObject* PyObj = nullptr;
542 Если (PyArg_ParseTuple(InArgs, "O:cast", &PyObj))
544   Объявляет — PyObject* PyCastResult = (PyObject*)FPyWrapperObject::CastPyObject(PyObj, InType);
545   Если (!PyCastResult)
547     Вызывает PyUtil::SetPythonError(PyExc_TypeError, InType, *FString::Printf(TEXT("Cannot cast type '%s' to '%s'"), *PyUtil::GetFriendlyTypename(PyObj), *PyUtil::GetFriendlyTypename(InType)))
549   Возвращает PyCastResult
552 Возвращает nullptr
```

<a id="sym-316579"></a>

## InitializePyWrapperObjectType::FMethods::GetDefaultObject

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.cpp, строка 555 · function

```
PyObject * InitializePyWrapperObjectType::FMethods::GetDefaultObject(PyTypeObject * InType)
```

AST · строки 555–560

```
557 Объявляет — UClass* Class = FPyWrapperObjectMetaData::GetClass(InType);
558 Объявляет — UObject* CDO = Class ? Class->GetDefaultObject() : nullptr;
559 Возвращает PyConversion::Pythonize(CDO)
```

<a id="sym-316580"></a>

## InitializePyWrapperObjectType::FMethods::StaticClass

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.cpp, строка 562 · function

```
PyObject * InitializePyWrapperObjectType::FMethods::StaticClass(PyTypeObject * InType)
```

AST · строки 562–566

```
564 Объявляет — UClass* Class = FPyWrapperObjectMetaData::GetClass(InType);
565 Возвращает PyConversion::PythonizeClass(Class)
```

<a id="sym-316581"></a>

## InitializePyWrapperObjectType::FMethods::GetClass

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.cpp, строка 568 · function

```
PyObject * InitializePyWrapperObjectType::FMethods::GetClass(FPyWrapperObject * InSelf)
```

AST · строки 568–576

```
570 Если (!FPyWrapperObject::ValidateInternalState(InSelf))
572   Возвращает nullptr
575 Возвращает PyConversion::PythonizeClass(InSelf->ObjectInstance->GetClass())
```

<a id="sym-316582"></a>

## InitializePyWrapperObjectType::FMethods::GetOuter

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.cpp, строка 578 · function

```
PyObject * InitializePyWrapperObjectType::FMethods::GetOuter(FPyWrapperObject * InSelf)
```

AST · строки 578–586

```
580 Если (!FPyWrapperObject::ValidateInternalState(InSelf))
582   Возвращает nullptr
585 Возвращает PyConversion::Pythonize(InSelf->ObjectInstance->GetOuter())
```

<a id="sym-316583"></a>

## InitializePyWrapperObjectType::FMethods::GetTypedOuter

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.cpp, строка 588 · function

```
PyObject * InitializePyWrapperObjectType::FMethods::GetTypedOuter(FPyWrapperObject * InSelf,PyObject * InArgs)
```

AST · строки 588–608

```
590 Если (!FPyWrapperObject::ValidateInternalState(InSelf))
592   Возвращает nullptr
595 Объявляет — PyObject* PyOuterType = nullptr;
596 Если (!PyArg_ParseTuple(InArgs, "O:get_typed_outer", &PyOuterType))
598   Возвращает nullptr
601 Объявляет — UClass* OuterType = nullptr;
602 Если (!PyConversion::NativizeClass(PyOuterType, OuterType, UObject::StaticClass()))
604   Возвращает nullptr
607 Возвращает PyConversion::Pythonize(InSelf->ObjectInstance->GetTypedOuter(OuterType))
```

<a id="sym-316584"></a>

## InitializePyWrapperObjectType::FMethods::GetOutermost

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.cpp, строка 610 · function

```
PyObject * InitializePyWrapperObjectType::FMethods::GetOutermost(FPyWrapperObject * InSelf)
```

AST · строки 610–618

```
612 Если (!FPyWrapperObject::ValidateInternalState(InSelf))
614   Возвращает nullptr
617 Возвращает PyConversion::Pythonize(InSelf->ObjectInstance->GetOutermost())
```

<a id="sym-316585"></a>

## InitializePyWrapperObjectType::FMethods::IsPackageExternal

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.cpp, строка 620 · function

```
PyObject * InitializePyWrapperObjectType::FMethods::IsPackageExternal(FPyWrapperObject * InSelf)
```

AST · строки 620–629

```
622 Если (!FPyWrapperObject::ValidateInternalState(InSelf))
624   Возвращает nullptr
627 Объявляет — const bool bIsPackageExternal = InSelf->ObjectInstance->IsPackageExternal();
628 Возвращает PyConversion::Pythonize(bIsPackageExternal)
```

<a id="sym-316586"></a>

## InitializePyWrapperObjectType::FMethods::GetPackage

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.cpp, строка 631 · function

```
PyObject * InitializePyWrapperObjectType::FMethods::GetPackage(FPyWrapperObject * InSelf)
```

AST · строки 631–639

```
633 Если (!FPyWrapperObject::ValidateInternalState(InSelf))
635   Возвращает nullptr
638 Возвращает PyConversion::Pythonize(InSelf->ObjectInstance->GetPackage())
```

<a id="sym-316587"></a>

## InitializePyWrapperObjectType::FMethods::GetName

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.cpp, строка 641 · function

```
PyObject * InitializePyWrapperObjectType::FMethods::GetName(FPyWrapperObject * InSelf)
```

AST · строки 641–649

```
643 Если (!FPyWrapperObject::ValidateInternalState(InSelf))
645   Возвращает nullptr
648 Возвращает PyConversion::Pythonize(InSelf->ObjectInstance->GetName())
```

<a id="sym-316588"></a>

## InitializePyWrapperObjectType::FMethods::GetFName

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.cpp, строка 651 · function

```
PyObject * InitializePyWrapperObjectType::FMethods::GetFName(FPyWrapperObject * InSelf)
```

AST · строки 651–659

```
653 Если (!FPyWrapperObject::ValidateInternalState(InSelf))
655   Возвращает nullptr
658 Возвращает PyConversion::Pythonize(InSelf->ObjectInstance->GetFName())
```

<a id="sym-316589"></a>

## InitializePyWrapperObjectType::FMethods::GetFullName

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.cpp, строка 661 · function

```
PyObject * InitializePyWrapperObjectType::FMethods::GetFullName(FPyWrapperObject * InSelf)
```

AST · строки 661–669

```
663 Если (!FPyWrapperObject::ValidateInternalState(InSelf))
665   Возвращает nullptr
668 Возвращает PyConversion::Pythonize(InSelf->ObjectInstance->GetFullName())
```

<a id="sym-316590"></a>

## InitializePyWrapperObjectType::FMethods::GetPathName

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.cpp, строка 671 · function

```
PyObject * InitializePyWrapperObjectType::FMethods::GetPathName(FPyWrapperObject * InSelf)
```

AST · строки 671–679

```
673 Если (!FPyWrapperObject::ValidateInternalState(InSelf))
675   Возвращает nullptr
678 Возвращает PyConversion::Pythonize(InSelf->ObjectInstance->GetPathName())
```

<a id="sym-316591"></a>

## InitializePyWrapperObjectType::FMethods::GetWorld

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.cpp, строка 681 · function

```
PyObject * InitializePyWrapperObjectType::FMethods::GetWorld(FPyWrapperObject * InSelf)
```

AST · строки 681–689

```
683 Если (!FPyWrapperObject::ValidateInternalState(InSelf))
685   Возвращает nullptr
688 Возвращает PyConversion::Pythonize(InSelf->ObjectInstance->GetWorld())
```

<a id="sym-316592"></a>

## InitializePyWrapperObjectType::FMethods::Modify

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.cpp, строка 691 · function

```
PyObject * InitializePyWrapperObjectType::FMethods::Modify(FPyWrapperObject * InSelf,PyObject * InArgs)
```

AST · строки 691–712

```
693 Если (!FPyWrapperObject::ValidateInternalState(InSelf))
695   Возвращает nullptr
698 Объявляет — PyObject* PyAlwaysMarkDirty = nullptr;
699 Если (!PyArg_ParseTuple(InArgs, "|O:modify", &PyAlwaysMarkDirty))
701   Возвращает nullptr
704 Объявляет — bool bAlwaysMarkDirty = true;
705 Если (PyAlwaysMarkDirty && !PyConversion::Nativize(PyAlwaysMarkDirty, bAlwaysMarkDirty))
707   Возвращает nullptr
710 Объявляет — const bool bResult = InSelf->ObjectInstance->Modify(bAlwaysMarkDirty);
711 Возвращает PyConversion::Pythonize(bResult)
```

<a id="sym-316593"></a>

## InitializePyWrapperObjectType::FMethods::Rename

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.cpp, строка 714 · function

```
PyObject * InitializePyWrapperObjectType::FMethods::Rename(FPyWrapperObject * InSelf,PyObject * InArgs,PyObject * InKwds)
```

AST · строки 714–747

```
716 Если (!FPyWrapperObject::ValidateInternalState(InSelf))
718   Возвращает nullptr
721 Объявляет — PyObject* PyNameObj = nullptr;
722 Объявляет — PyObject* PyOuterObj = nullptr;
724 Объявляет — static const char *ArgsKwdList[] = { "name", "outer", nullptr };
725 Если (!PyArg_ParseTupleAndKeywords(InArgs, InKwds, "|OO:rename", (char**)ArgsKwdList, &PyNameObj, &PyOuterObj))
727   Возвращает nullptr
730 Объявляет — FName NewName;
731 Если (PyNameObj && PyNameObj != Py_None && !PyConversion::Nativize(PyNameObj, NewName))
733   Вызывает PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Failed to convert 'name' (%s) to 'Name'"), *PyUtil::GetFriendlyTypename(PyNameObj)))
734   Возвращает nullptr
737 Объявляет — UObject* NewOuter = nullptr;
738 Если (PyOuterObj && !PyConversion::Nativize(PyOuterObj, NewOuter))
740   Вызывает PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Failed to convert 'outer' (%s) to 'Object'"), *PyUtil::GetFriendlyTypename(PyOuterObj)))
741   Возвращает nullptr
744 Объявляет — const bool bResult = InSelf->ObjectInstance->Rename(NewName.IsNone() ? nullptr : *NewName.ToString(), NewOuter);
746 Возвращает PyConversion::Pythonize(bResult)
```

<a id="sym-316594"></a>

## InitializePyWrapperObjectType::FMethods::FindEditorPropertyImpl

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.cpp, строка 749 · function

```
PyGenUtil::FGeneratedWrappedProperty InitializePyWrapperObjectType::FMethods::FindEditorPropertyImpl(FPyWrapperObject * InSelf,const FName InPythonPropName)
```

AST · строки 749–799

```
751 Объявляет — PyGenUtil::FGeneratedWrappedProperty WrappedPropDef;
753 Объявляет — const UClass* Class = InSelf->ObjectInstance->GetClass();
754 Объявляет — const FName ResolvedName = FPyWrapperObjectMetaData::ResolvePropertyName(InSelf, InPythonPropName);
756 Объявляет — const FProperty* ResolvedProp = Class->FindPropertyByName(ResolvedName);
757 Если (InSelf->ObjectInstance->HasAnyFlags(RF_ClassDefaultObject) && (!ResolvedProp || ResolvedProp->HasAnyPropertyFlags(CPF_Deprecated)))
760   Если (const UStruct* SparseDataStruct = Class->GetSparseClassDataStruct())
762     Если (const FProperty* SparseProp = SparseDataStruct->FindPropertyByName(ResolvedName))
764       Записывает в ResolvedProp значение SparseProp
769 Если (!ResolvedProp)
771   Вызывает PyUtil::SetPythonError(PyExc_Exception, InSelf, *FString::Printf(TEXT("Failed to find property '%s' for attribute '%s' on '%s'"), *ResolvedName.ToString(), *InPythonPropName.ToString(), *Class->GetName()))
772   Возвращает WrappedPropDef
776 Объявляет — const bool bPropertyIsOwnedBySelf = ResolvedProp->GetOwnerClass() != nullptr;
778 Объявляет — TOptional<FString> PropDeprecationMessage;
779 Если (bPropertyIsOwnedBySelf)
781   Объявляет — FString PropDeprecationMessageStr;
782   Если (FPyWrapperObjectMetaData::IsPropertyDeprecated(InSelf, InPythonPropName, &PropDeprecationMessageStr))
784     Записывает в PropDeprecationMessage значение MoveTemp(PropDeprecationMessageStr)
788 Если (PropDeprecationMessage.IsSet())
790   Вызывает WrappedPropDef.SetProperty(ResolvedProp, PyGenUtil::FGeneratedWrappedProperty::SPF_None)
791   Записывает в WrappedPropDef.DeprecationMessage значение MoveTemp(PropDeprecationMessage)
793 Иначе
795   Вызывает WrappedPropDef.SetProperty(ResolvedProp)
798 Возвращает WrappedPropDef
```

<a id="sym-316595"></a>

## InitializePyWrapperObjectType::FMethods::GetEditorProperty

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.cpp, строка 801 · function

```
PyObject * InitializePyWrapperObjectType::FMethods::GetEditorProperty(FPyWrapperObject * InSelf,PyObject * InArgs,PyObject * InKwds)
```

AST · строки 801–850

```
803 Если (!FPyWrapperObject::ValidateInternalState(InSelf))
805   Возвращает nullptr
808 Объявляет — PyObject* PyNameObj = nullptr;
810 Объявляет — static const char *ArgsKwdList[] = { "name", nullptr };
811 Если (!PyArg_ParseTupleAndKeywords(InArgs, InKwds, "O:get_editor_property", (char**)ArgsKwdList, &PyNameObj))
813   Возвращает nullptr
816 Объявляет — FName Name;
817 Если (!PyConversion::Nativize(PyNameObj, Name))
819   Вызывает PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Failed to convert 'name' (%s) to 'Name'"), *PyUtil::GetFriendlyTypename(PyNameObj)))
820   Возвращает nullptr
823 Объявляет — const PyGenUtil::FGeneratedWrappedProperty WrappedPropDef = FindEditorPropertyImpl(InSelf, Name);
824 Если (!WrappedPropDef.Prop)
826   Возвращает nullptr
830 Объявляет — const bool bPropertyIsOwnedBySelf = WrappedPropDef.Prop->GetOwnerClass() != nullptr;
831 Объявляет — UClass* Class = InSelf->ObjectInstance->GetClass();
832 Если (bPropertyIsOwnedBySelf)
834   Возвращает PyGenUtil::GetPropertyValue(Class, InSelf->ObjectInstance, WrappedPropDef, TCHAR_TO_UTF8(*Name.ToString()), (PyObject*)InSelf, *PyUtil::GetErrorContext(InSelf))
836 Иначе
838   Объявляет — const UScriptStruct* SparseDataStruct = Class->GetSparseClassDataStruct();
839   Объявляет — const void* SparseData = Class->GetSparseClassData(EGetSparseClassDataMethod::ArchetypeIfNull);
840   Если (SparseDataStruct && SparseData)
842     Возвращает PyGenUtil::GetPropertyValue(SparseDataStruct, SparseData, WrappedPropDef, TCHAR_TO_UTF8(*Name.ToString()), (PyObject*)InSelf, *PyUtil::GetErrorContext(InSelf))
844   Иначе
846     Вызывает PyUtil::SetPythonError(PyExc_Exception, InSelf, *FString::Printf(TEXT("Failed to get sparse data for '%s'"), *Class->GetName()))
847     Возвращает nullptr
```

<a id="sym-316596"></a>

## InitializePyWrapperObjectType::FMethods::SetEditorProperty

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.cpp, строка 852 · function

```
PyObject * InitializePyWrapperObjectType::FMethods::SetEditorProperty(FPyWrapperObject * InSelf,PyObject * InArgs,PyObject * InKwds)
```

AST · строки 852–933

```
854 Если (!FPyWrapperObject::ValidateInternalState(InSelf))
856   Возвращает nullptr
859 Объявляет — PyObject* PyNameObj = nullptr;
860 Объявляет — PyObject* PyValueObj = nullptr;
861 Объявляет — PyObject* PyNotifyModeObj = nullptr;
863 Объявляет — static const char *ArgsKwdList[] = { "name", "value", "notify_mode", nullptr };
864 Если (!PyArg_ParseTupleAndKeywords(InArgs, InKwds, "OO|O:set_editor_property", (char**)ArgsKwdList, &PyNameObj, &PyValueObj, &PyNotifyModeObj))
866   Возвращает nullptr
869 Объявляет — FName Name;
870 Если (!PyConversion::Nativize(PyNameObj, Name))
872   Вызывает PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Failed to convert 'name' (%s) to 'Name'"), *PyUtil::GetFriendlyTypename(PyNameObj)))
873   Возвращает nullptr
876 Объявляет — static const UEnum* PropertyAccessChangeNotifyModeEnum = FindObjectChecked<UEnum>(nullptr, TEXT("/Script/CoreUObject.EPropertyAccessChangeNotifyMode"));
878 Объявляет — EPropertyAccessChangeNotifyMode NotifyMode = EPropertyAccessChangeNotifyMode::Default;
879 Если (PyNotifyModeObj && !PyConversion::NativizeEnumEntry(PyNotifyModeObj, PropertyAccessChangeNotifyModeEnum, NotifyMode))
881   Вызывает PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Failed to convert 'notify_mode' (%s) to 'PropertyAccessChangeNotifyMode'"), *PyUtil::GetFriendlyTypename(PyNotifyModeObj)))
882   Возвращает nullptr
885 Объявляет — const PyGenUtil::FGeneratedWrappedProperty WrappedPropDef = FindEditorPropertyImpl(InSelf, Name);
886 Если (!WrappedPropDef.Prop)
888   Возвращает nullptr
893 Объявляет — TArray<void*> ArchetypeInsts;
894 Объявляет — const bool bIsObjectTemplate = PropertyAccessUtil::IsObjectTemplate(InSelf->ObjectInstance);
895 Если (bIsObjectTemplate)
897   Вызывает PropertyAccessUtil::GetArchetypeInstancesInheritingPropertyValue_AsContainerData(WrappedPropDef.Prop, InSelf->ObjectInstance, ArchetypeInsts)
901 Объявляет — const bool bPropertyIsOwnedBySelf = WrappedPropDef.Prop->GetOwnerClass() != nullptr;
902 Объявляет — UClass* Class = InSelf->ObjectInstance->GetClass();
903 Если (bPropertyIsOwnedBySelf)
905   Объявляет — const TUniquePtr<FPropertyAccessChangeNotify> ChangeNotify = FPyWrapperOwnerContext((PyObject*)InSelf, WrappedPropDef.Prop).BuildChangeNotify(NotifyMode);
906   Объявляет — const int Result = PyGenUtil::SetPropertyValue(Class, InSelf->ObjectInstance, PyValueObj, WrappedPropDef, TCHAR_TO_UTF8(*Name.ToString()), ChangeNotify.Get(), PropertyAccessUtil::EditorReadOnlyFlags, bIsObjectTemplate, *PyUtil::GetErrorContext(InSelf), ArchetypeInsts);
907   Если (Result != 0)
909     Возвращает nullptr
912 Иначе
914   Объявляет — const UScriptStruct* SparseDataStruct = Class->GetSparseClassDataStruct();
915   Объявляет — void* SparseData = Class->GetOrCreateSparseClassData();
916   Если (SparseDataStruct && SparseData)
918     Объявляет — const TUniquePtr<FPropertyAccessChangeNotify> ChangeNotify = FPyWrapperOwnerContext((PyObject*)InSelf, WrappedPropDef.Prop).BuildChangeNotify(NotifyMode);
919     Объявляет — const int Result = PyGenUtil::SetPropertyValue(SparseDataStruct, SparseData, PyValueObj, WrappedPropDef, TCHAR_TO_UTF8(*Name.ToString()), ChangeNotify.Get(), PropertyAccessUtil::EditorReadOnlyFlags, bIsObjectTemplate, *PyUtil::GetErrorContext(InSelf), ArchetypeInsts);
920     Если (Result != 0)
922       Возвращает nullptr
925   Иначе
927     Вызывает PyUtil::SetPythonError(PyExc_Exception, InSelf, *FString::Printf(TEXT("Failed to get sparse data for '%s'"), *Class->GetName()))
928     Возвращает nullptr
932 Операция — Py_RETURN_NONE
```

<a id="sym-316597"></a>

## InitializePyWrapperObjectType::FMethods::SetEditorProperties

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.cpp, строка 935 · function

```
PyObject * InitializePyWrapperObjectType::FMethods::SetEditorProperties(FPyWrapperObject * InSelf,PyObject * InArgs,PyObject * InKwds)
```

AST с фрагментами · строки 935–1049

```
937 Если (!FPyWrapperObject::ValidateInternalState(InSelf))
939   Возвращает nullptr
942 Объявляет — PyObject* PyPropertyInfoDict = nullptr;
943 Если (!PyArg_ParseTuple(InArgs, "O:set_editor_properties", &PyPropertyInfoDict))
945   Возвращает nullptr
948 Если (!PyUtil::IsMappingType(PyPropertyInfoDict))
950   Вызывает PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("'property_info' (%s) is expected to be a mapping type (eg, dict)"), *PyUtil::GetFriendlyTypename(PyPropertyInfoDict)))
951   Возвращает nullptr
955 Операция — typedef TTuple<FName, PyGenUtil::FGeneratedWrappedProperty, FPyObjectPtr> FPropertyInfoPair;
956 Объявляет — TArray<FPropertyInfoPair> PropertyInfos;
958 Объявляет — FPyObjectPtr PyPropertyInfoDictIter = FPyObjectPtr::StealReference(PyObject_GetIter(PyPropertyInfoDict));
959 Если (PyPropertyInfoDictIter)
961   Объявляет — FPyObjectPtr PyKeyItem;
962   Цикл с условием — while ((PyKeyItem = FPyObjectPtr::StealReference(PyIter_Next(PyPropertyInfoDictIter))))
964     Объявляет — FName Name;
965     Если (!PyConversion::Nativize(PyKeyItem, Name))
967       Вызывает PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Failed to convert dict key (%s) to 'Name'"), *PyUtil::GetFriendlyTypename(PyKeyItem)))
968       Возвращает nullptr
971     Объявляет — PyGenUtil::FGeneratedWrappedProperty WrappedPropDef = FindEditorPropertyImpl(InSelf, Name);
972     Если (!WrappedPropDef.Prop)
974       Возвращает nullptr
977     Объявляет — FPyObjectPtr PyValueItem = FPyObjectPtr::StealReference(PyObject_GetItem(PyPropertyInfoDict, PyKeyItem));
978     Если (ensure(PyValueItem))
980       Вызывает PropertyInfos.Add(MakeTuple(Name, MoveTemp(WrappedPropDef), MoveTemp(PyValueItem)))
985   Если (PyErr_Occurred())
987     Возвращает nullptr
994 Вызывает InSelf->ObjectInstance->PreEditChange(nullptr)
995 Операция — ON_SCOPE_EXIT { InSelf->ObjectInstance->PostEditChange(); }
1001 Объявляет — UClass* Class = InSelf->ObjectInstance->GetClass();
1002 Объявляет — const bool bIsObjectTemplate = PropertyAccessUtil::IsObjectTemplate(InSelf->ObjectInstance);
1003 Перебор — for (const FPropertyInfoPair& PropertyInfo : PropertyInfos)
1005   Объявляет — const FName Name = PropertyInfo.Get<0>();
1006   Объявляет — const PyGenUtil::FGeneratedWrappedProperty& WrappedPropDef = PropertyInfo.Get<1>();
1007   Объявляет — PyObject* PyValueObj = PropertyInfo.Get<2>().GetPtr();
1012   Объявляет — TArray<void*> ArchetypeInsts;
1013   Если (bIsObjectTemplate)
1015     Вызывает PropertyAccessUtil::GetArchetypeInstancesInheritingPropertyValue_AsContainerData(WrappedPropDef.Prop, InSelf->ObjectInstance, ArchetypeInsts)
1019   Объявляет — const bool bPropertyIsOwnedBySelf = WrappedPropDef.Prop->GetOwnerClass() != nullptr;
1020   Если (bPropertyIsOwnedBySelf)
1022     Объявляет — const int Result = PyGenUtil::SetPropertyValue(Class, InSelf->ObjectInstance, PyValueObj, WrappedPropDef, TCHAR_TO_UTF8(*Name.ToString()), nullptr, PropertyAccessUtil::EditorReadOnlyFlags, bIsObjectTemplate, *PyUtil::GetErrorContext(InSelf), ArchetypeInsts);
1023     Если (Result != 0)
1025       Возвращает nullptr
1028   Иначе
1030     Объявляет — const UScriptStruct* SparseDataStruct = Class->GetSparseClassDataStruct();
1031     Объявляет — void* SparseData = Class->GetOrCreateSparseClassData();
1032     Если (SparseDataStruct && SparseData)
1034       Объявляет — const int Result = PyGenUtil::SetPropertyValue(SparseDataStruct, SparseData, PyValueObj, WrappedPropDef, TCHAR_TO_UTF8(*Name.ToString()), nullptr, PropertyAccessUtil::EditorReadOnlyFlags, bIsObjectTemplate, *PyUtil::GetErrorContext(InSelf), ArchetypeInsts);
1035       Если (Result != 0)
1037         Возвращает nullptr
1040     Иначе
1042       Вызывает PyUtil::SetPythonError(PyExc_Exception, InSelf, *FString::Printf(TEXT("Failed to get sparse data for '%s'"), *Class->GetName()))
1043       Возвращает nullptr
1048 Операция — Py_RETURN_NONE
```

<a id="sym-316598"></a>

## InitializePyWrapperObjectType::FMethods::CallMethod

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.cpp, строка 1051 · function

```
PyObject * InitializePyWrapperObjectType::FMethods::CallMethod(FPyWrapperObject * InSelf,PyObject * InArgs,PyObject * InKwds)
```

AST · строки 1051–1110

```
1053 Если (!FPyWrapperObject::ValidateInternalState(InSelf))
1055   Возвращает nullptr
1058 Объявляет — PyObject* PyNameObj = nullptr;
1059 Объявляет — PyObject* PyArgsObj = nullptr;
1060 Объявляет — PyObject* PyKwargsObj = nullptr;
1062 Объявляет — static const char* ArgsKwdList[] = { "name", "args", "kwargs", nullptr };
1063 Если (!PyArg_ParseTupleAndKeywords(InArgs, InKwds, "O|OO:call_method", (char**)ArgsKwdList, &PyNameObj, &PyArgsObj, &PyKwargsObj))
1065   Возвращает nullptr
1068 Объявляет — FName Name;
1069 Если (!PyConversion::Nativize(PyNameObj, Name))
1071   Вызывает PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Failed to convert 'name' (%s) to 'Name'"), *PyUtil::GetFriendlyTypename(PyNameObj)))
1072   Возвращает nullptr
1076 Если (PyArgsObj && !PyTuple_Check(PyArgsObj))
1078   Вызывает PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("'args' (%s) must be 'tuple'"), *PyUtil::GetFriendlyTypename(PyArgsObj)))
1079   Возвращает nullptr
1083 Если (PyKwargsObj && !PyDict_Check(PyKwargsObj))
1085   Вызывает PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("'kwargs' (%s) must be 'dict'"), *PyUtil::GetFriendlyTypename(PyKwargsObj)))
1086   Возвращает nullptr
1090 Объявляет — const UFunction* Func = InSelf->ObjectInstance->GetClass()->FindFunctionByName(Name);
1091 Если (!Func)
1093   Вызывает PyUtil::SetPythonError(PyExc_Exception, InSelf, *FString::Printf(TEXT("Failed to find function '%s' on '%s'"), *Name.ToString(), *InSelf->ObjectInstance->GetClass()->GetName()))
1094   Возвращает nullptr
1098 Объявляет — FPyObjectPtr EmptyArgs;
1099 Если (!PyArgsObj)
1101   Записывает в EmptyArgs значение FPyObjectPtr::StealReference(PyTuple_New(0))
1102   Записывает в PyArgsObj значение EmptyArgs
1106 Объявляет — const FString PythonFunctionName = PyGenUtil::PythonizeName(Func->GetName(), PyGenUtil::EPythonizeNameCase::Lower);
1107 Объявляет — PyGenUtil::FGeneratedWrappedFunction GeneratedWrappedFunction;
1108 Вызывает GeneratedWrappedFunction.SetFunction(Func)
1109 Возвращает FPyWrapperObject::CallFunction(InSelf, PyArgsObj, PyKwargsObj, GeneratedWrappedFunction, TCHAR_TO_UTF8(*PythonFunctionName))
```

<a id="sym-316599"></a>

## FPyWrapperObjectMetaData::AddTypeReferencedObjects

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.cpp, строка 1163 · function

```
void FPyWrapperObjectMetaData::AddTypeReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами Class. Сам вызов записан как отдельная инструкция.

AST · строки 1163–1166

```
1165 Вызывает Collector.AddReferencedObject(Class)
```

<a id="sym-316600"></a>

## FPyWrapperObjectMetaData::AddInstanceReferencedObjects

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.cpp, строка 1168 · function

```
void FPyWrapperObjectMetaData::AddInstanceReferencedObjects(FPyWrapperBase * Instance,FReferenceCollector & Collector)
```

AST · строки 1168–1210

```
1170 Объявляет — FPyWrapperObject* Self = static_cast<FPyWrapperObject*>(Instance);
1172 Объявляет — UObject* OldInstance = Self->ObjectInstance;
1173 Вызывает Collector.AddReferencedObject(Self->ObjectInstance)
1176 Если (Self->ObjectInstance != OldInstance)
1178   Вызывает FPyWrapperObjectFactory::Get().UnmapInstance(OldInstance, Py_TYPE(Self))
1182 Если (Self->ObjectInstance != OldInstance && Self->ObjectInstance)
1185   Объявляет — PyTypeObject* NewPyType = FPyWrapperTypeRegistry::Get().GetWrappedClassType(Self->ObjectInstance->GetClass());
1186   Если (PyType_IsSubtype(NewPyType, &PyWrapperObjectType) && NewPyType->tp_basicsize == Py_TYPE(Self)->tp_basicsize)
1188     Объявляет — PyTypeObject* OldPyType = Py_TYPE(Self);
1189     Вызывает Py_INCREF(NewPyType)
1190     Вызывает Py_SET_TYPE(Self, NewPyType)
1191     Вызывает Py_DECREF(OldPyType)
1193   Иначе
1195     Записывает в Self->ObjectInstance значение nullptr
1200 Если (Self->ObjectInstance != OldInstance && Self->ObjectInstance)
1202   Вызывает FPyWrapperObjectFactory::Get().MapInstance(Self->ObjectInstance, Self)
1206 Если (Self->ObjectInstance)
1208   Вызывает FPyReferenceCollector::AddReferencedObjectsFromStruct(Collector, Self->ObjectInstance->GetClass(), Self->ObjectInstance, EPyReferenceCollectorFlags::IncludeDelegates | EPyReferenceCollectorFlags::IncludeStructs | EPyReferenceCollectorFlags::IncludeContainers)
```

<a id="sym-316601"></a>

## FPyWrapperObjectMetaData::GetClass

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.cpp, строка 1212 · function

```
UClass * FPyWrapperObjectMetaData::GetClass(PyTypeObject * PyType)
```

AST · строки 1212–1216

```
1214 Объявляет — FPyWrapperObjectMetaData* PyWrapperMetaData = FPyWrapperObjectMetaData::GetMetaData(PyType);
1215 Возвращает PyWrapperMetaData ? PyWrapperMetaData->Class : nullptr
```

<a id="sym-316602"></a>

## FPyWrapperObjectMetaData::GetClass

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.cpp, строка 1218 · function

```
UClass * FPyWrapperObjectMetaData::GetClass(FPyWrapperObject * Instance)
```

AST · строки 1218–1221

```
1220 Возвращает GetClass(Py_TYPE(Instance))
```

<a id="sym-316603"></a>

## FPyWrapperObjectMetaData::ResolvePropertyName

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.cpp, строка 1223 · function

```
FName FPyWrapperObjectMetaData::ResolvePropertyName(PyTypeObject * PyType,const FName InPythonPropertyName)
```

AST · строки 1223–1240

```
1225 Если (FPyWrapperObjectMetaData* PyWrapperMetaData = FPyWrapperObjectMetaData::GetMetaData(PyType))
1227   Если (const FName* MappedPropName = PyWrapperMetaData->PythonProperties.Find(InPythonPropertyName))
1229     Возвращает *MappedPropName
1232   Если (const UClass* SuperClass = PyWrapperMetaData->Class ? PyWrapperMetaData->Class->GetSuperClass() : nullptr)
1234     Объявляет — PyTypeObject* SuperClassPyType = FPyWrapperTypeRegistry::Get().GetWrappedClassType(SuperClass);
1235     Возвращает ResolvePropertyName(SuperClassPyType, InPythonPropertyName)
1239 Возвращает InPythonPropertyName
```

<a id="sym-316604"></a>

## FPyWrapperObjectMetaData::ResolvePropertyName

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.cpp, строка 1242 · function

```
FName FPyWrapperObjectMetaData::ResolvePropertyName(FPyWrapperObject * Instance,const FName InPythonPropertyName)
```

AST · строки 1242–1245

```
1244 Возвращает ResolvePropertyName(Py_TYPE(Instance), InPythonPropertyName)
```

<a id="sym-316605"></a>

## FPyWrapperObjectMetaData::IsPropertyDeprecated

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.cpp, строка 1247 · function

```
bool FPyWrapperObjectMetaData::IsPropertyDeprecated(PyTypeObject * PyType,const FName InPythonPropertyName,FString * OutDeprecationMessage)
```

AST · строки 1247–1268

```
1249 Если (FPyWrapperObjectMetaData* PyWrapperMetaData = FPyWrapperObjectMetaData::GetMetaData(PyType))
1251   Если (const FString* DeprecationMessage = PyWrapperMetaData->PythonDeprecatedProperties.Find(InPythonPropertyName))
1253     Если (OutDeprecationMessage)
1255       Записывает в *OutDeprecationMessage значение *DeprecationMessage
1257     Возвращает true
1260   Если (const UClass* SuperClass = PyWrapperMetaData->Class ? PyWrapperMetaData->Class->GetSuperClass() : nullptr)
1262     Объявляет — PyTypeObject* SuperClassPyType = FPyWrapperTypeRegistry::Get().GetWrappedClassType(SuperClass);
1263     Возвращает IsPropertyDeprecated(SuperClassPyType, InPythonPropertyName, OutDeprecationMessage)
1267 Возвращает false
```

<a id="sym-316606"></a>

## FPyWrapperObjectMetaData::IsPropertyDeprecated

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.cpp, строка 1270 · function

```
bool FPyWrapperObjectMetaData::IsPropertyDeprecated(FPyWrapperObject * Instance,const FName InPythonPropertyName,FString * OutDeprecationMessage)
```

AST · строки 1270–1273

```
1272 Возвращает IsPropertyDeprecated(Py_TYPE(Instance), InPythonPropertyName, OutDeprecationMessage)
```

<a id="sym-316607"></a>

## FPyWrapperObjectMetaData::ResolveFunctionName

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.cpp, строка 1275 · function

```
FName FPyWrapperObjectMetaData::ResolveFunctionName(PyTypeObject * PyType,const FName InPythonMethodName)
```

AST · строки 1275–1292

```
1277 Если (FPyWrapperObjectMetaData* PyWrapperMetaData = FPyWrapperObjectMetaData::GetMetaData(PyType))
1279   Если (const FName* MappedFuncName = PyWrapperMetaData->PythonMethods.Find(InPythonMethodName))
1281     Возвращает *MappedFuncName
1284   Если (const UClass* SuperClass = PyWrapperMetaData->Class ? PyWrapperMetaData->Class->GetSuperClass() : nullptr)
1286     Объявляет — PyTypeObject* SuperClassPyType = FPyWrapperTypeRegistry::Get().GetWrappedClassType(SuperClass);
1287     Возвращает ResolveFunctionName(SuperClassPyType, InPythonMethodName)
1291 Возвращает InPythonMethodName
```

<a id="sym-316608"></a>

## FPyWrapperObjectMetaData::ResolveFunctionName

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.cpp, строка 1294 · function

```
FName FPyWrapperObjectMetaData::ResolveFunctionName(FPyWrapperObject * Instance,const FName InPythonMethodName)
```

AST · строки 1294–1297

```
1296 Возвращает ResolveFunctionName(Py_TYPE(Instance), InPythonMethodName)
```

<a id="sym-316609"></a>

## FPyWrapperObjectMetaData::IsFunctionDeprecated

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.cpp, строка 1299 · function

```
bool FPyWrapperObjectMetaData::IsFunctionDeprecated(PyTypeObject * PyType,const FName InPythonMethodName,FString * OutDeprecationMessage)
```

AST · строки 1299–1320

```
1301 Если (FPyWrapperObjectMetaData* PyWrapperMetaData = FPyWrapperObjectMetaData::GetMetaData(PyType))
1303   Если (const FString* DeprecationMessage = PyWrapperMetaData->PythonDeprecatedMethods.Find(InPythonMethodName))
1305     Если (OutDeprecationMessage)
1307       Записывает в *OutDeprecationMessage значение *DeprecationMessage
1309     Возвращает true
1312   Если (const UClass* SuperClass = PyWrapperMetaData->Class ? PyWrapperMetaData->Class->GetSuperClass() : nullptr)
1314     Объявляет — PyTypeObject* SuperClassPyType = FPyWrapperTypeRegistry::Get().GetWrappedClassType(SuperClass);
1315     Возвращает IsFunctionDeprecated(SuperClassPyType, InPythonMethodName, OutDeprecationMessage)
1319 Возвращает false
```

<a id="sym-316610"></a>

## FPyWrapperObjectMetaData::IsFunctionDeprecated

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.cpp, строка 1322 · function

```
bool FPyWrapperObjectMetaData::IsFunctionDeprecated(FPyWrapperObject * Instance,const FName InPythonMethodName,FString * OutDeprecationMessage)
```

AST · строки 1322–1325

```
1324 Возвращает IsFunctionDeprecated(Py_TYPE(Instance), InPythonMethodName, OutDeprecationMessage)
```

<a id="sym-316611"></a>

## FPyWrapperObjectMetaData::IsClassDeprecated

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.cpp, строка 1327 · function

```
bool FPyWrapperObjectMetaData::IsClassDeprecated(PyTypeObject * PyType,FString * OutDeprecationMessage)
```

AST · строки 1327–1342

```
1329 Если (FPyWrapperObjectMetaData* PyWrapperMetaData = FPyWrapperObjectMetaData::GetMetaData(PyType))
1331   Если (PyWrapperMetaData->DeprecationMessage.IsSet())
1333     Если (OutDeprecationMessage)
1335       Записывает в *OutDeprecationMessage значение PyWrapperMetaData->DeprecationMessage.GetValue()
1337     Возвращает true
1341 Возвращает false
```

<a id="sym-316612"></a>

## FPyWrapperObjectMetaData::IsClassDeprecated

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.cpp, строка 1344 · function

```
bool FPyWrapperObjectMetaData::IsClassDeprecated(FPyWrapperObject * Instance,FString * OutDeprecationMessage)
```

AST · строки 1344–1347

```
1346 Возвращает IsClassDeprecated(Py_TYPE(Instance), OutDeprecationMessage)
```

<a id="sym-316613"></a>

## FPythonGeneratedClassBuilder::FPythonGeneratedClassBuilder

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.cpp, строка 1352 · function

```
FPythonGeneratedClassBuilder::FPythonGeneratedClassBuilder(UClass * InSuperClass,PyTypeObject * InPyType)
```

AST · строки 1352–1370

```
1353 Инициализирует — : ClassName() , PyType(InPyType) , OldClass(nullptr) , NewClass(nullptr)
1358 Объявляет — UObject* ClassOuter = nullptr;
1359 Вызывает PyUtil::GetGeneratedTypeOuterAndName(PyType, ClassOuter, ClassName)
1362 Записывает в OldClass значение FindObject<UPythonGeneratedClass>(ClassOuter, *ClassName)
1365 Объявляет — const FString NewClassName = MakeUniqueObjectName(ClassOuter, UPythonGeneratedClass::StaticClass(), *FString::Printf(TEXT("%s_NEWINST"), *ClassName)).ToString();
1366 Записывает в NewClass значение NewObject<UPythonGeneratedClass>(ClassOuter, *NewClassName, RF_Public | RF_Transient)
1367 Вызывает NewClass->SetMetaData(TEXT("DisplayName"), *PyUtil::GetGeneratedTypeDisplayName(PyType))
1368 Вызывает NewClass->SetMetaData(TEXT("BlueprintType"), TEXT("true"))
1369 Вызывает NewClass->SetSuperStruct(InSuperClass)
```

<a id="sym-316614"></a>

## FPythonGeneratedClassBuilder::FPythonGeneratedClassBuilder

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.cpp, строка 1372 · function

```
FPythonGeneratedClassBuilder::FPythonGeneratedClassBuilder(UPythonGeneratedClass * InOldClass,UClass * InSuperClass)
```

AST · строки 1372–1386

```
1373 Инициализирует — : ClassName(InOldClass->GetName()) , PyType(InOldClass->PyType) , OldClass(InOldClass) , NewClass(nullptr)
1378 Объявляет — UObject* ClassOuter = InOldClass->GetOuter();
1381 Объявляет — const FString NewClassName = MakeUniqueObjectName(ClassOuter, UPythonGeneratedClass::StaticClass(), *FString::Printf(TEXT("%s_NEWINST"), *ClassName)).ToString();
1382 Записывает в NewClass значение NewObject<UPythonGeneratedClass>(ClassOuter, *NewClassName, RF_Public | RF_Transient)
1383 Вызывает NewClass->SetMetaData(TEXT("DisplayName"), *PyUtil::GetGeneratedTypeDisplayName(PyType))
1384 Вызывает NewClass->SetMetaData(TEXT("BlueprintType"), TEXT("true"))
1385 Вызывает NewClass->SetSuperStruct(InSuperClass)
```

<a id="sym-316615"></a>

## FPythonGeneratedClassBuilder::~FPythonGeneratedClassBuilder

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.cpp, строка 1388 · function

```
FPythonGeneratedClassBuilder::~FPythonGeneratedClassBuilder()
```

AST с фрагментами · строки 1388–1400

```
1391 Если (NewClass)
1393   Вызывает NewClass->ClearFlags(RF_Public | RF_Standalone)
1394   Записывает в NewClass значение nullptr
1396   Объявляет — Py_BEGIN_ALLOW_THREADS CollectGarbage(GARBAGE_COLLECTION_KEEPFLAGS);
1398   Операция — Py_END_ALLOW_THREADS
```

<a id="sym-316616"></a>

## FPythonGeneratedClassBuilder::Finalize

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.cpp, строка 1402 · function

```
UPythonGeneratedClass * FPythonGeneratedClassBuilder::Finalize(FPyObjectPtr InPyPostInitFunction)
```

AST с фрагментами · строки 1402–1508

```
1405 Записывает в NewClass->PyPostInitFunction значение InPyPostInitFunction
1406 Если (!NewClass->PyPostInitFunction)
1408   Возвращает nullptr
1412 Если (!RegisterDescriptors())
1414   Возвращает nullptr
1418 Если (PyType->tp_doc)
1420   Объявляет — static const FName ToolTipKey = "ToolTip";
1421   Вызывает NewClass->SetMetaData(ToolTipKey, UTF8_TO_TCHAR(PyType->tp_doc))
1425 Вызывает PyType_Modified(PyType)
1428 Если (OldClass)
1430   Вызывает PrepareOldClassForReinstancing()
1433 Объявляет — const FString CleanPyTypeName = PyUtil::GetCleanTypename(PyType);
1435 Объявляет — FNameBuilder CleanCDOName;
1436 Вызывает CleanCDOName.Append(DEFAULT_OBJECT_PREFIX)
1437 Вызывает CleanCDOName.Append(CleanPyTypeName)
1439 Объявляет — Py_BEGIN_ALLOW_THREADS NewClass->ClassRedirector = CreatePythonTypeLegacyRedirector(CleanPyTypeName, FTopLevelAssetPath(NewClass->GetOuter()->GetFName(), *ClassName));
1441 Если (NewClass->ClassRedirector)
1443   Записывает в NewClass->ClassRedirector->DestinationObject значение NewClass
1445 Иначе
1448   Если (UObjectRedirector* ExistingCDORedirector = FindObject<UObjectRedirector>(GetPythonTypeContainer(), *CleanCDOName))
1450     Записывает в ExistingCDORedirector->DestinationObject значение nullptr
1451     Вызывает ExistingCDORedirector->ClearFlags(RF_Public | RF_Standalone)
1452     Вызывает ExistingCDORedirector->Rename(*FString::Printf(TEXT("%s_DELETED"), *CleanCDOName), nullptr, REN_DontCreateRedirectors)
1455 Вызывает NewClass->Rename(*ClassName, nullptr, REN_DontCreateRedirectors)
1458 Вызывает NewClass->Bind()
1459 Вызывает NewClass->StaticLink(true)
1460 Вызывает NewClass->AssembleReferenceTokenStream()
1461 Объявляет — Py_END_ALLOW_THREADS // Add the object meta-data to the type NewClass->PyMetaData.Class = NewClass;
1465 Вызывает FPyWrapperObjectMetaData::SetMetaData(PyType, &NewClass->PyMetaData)
1468 Записывает в NewClass->PyType значение FPyTypeObjectPtr::NewReference(PyType)
1469 Вызывает FPyWrapperTypeRegistry::Get().RegisterWrappedClassType(NewClass, PyType, false)
1472 Вложенное определение — Py_BEGIN_ALLOW_THREADS
1482 Вложенное определение — Py_END_ALLOW_THREADS
1491 Если (FBlueprintActionDatabase* ActionDB = FBlueprintActionDatabase::TryGet())
1493   Объявляет — Py_BEGIN_ALLOW_THREADS // Notify Blueprints that there is a new class to add to the action list ActionDB->RefreshClassActions(NewClass);
1497   Если (OldClass)
1499     Вызывает ActionDB->RefreshClassActions(OldClass)
1501   Операция — Py_END_ALLOW_THREADS
1505 Объявляет — UPythonGeneratedClass* FinalizedClass = NewClass;
1506 Записывает в NewClass значение nullptr
1507 Возвращает FinalizedClass
```

<a id="sym-316617"></a>

## FPythonGeneratedClassBuilder::CreatePropertyFromDefinition

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.cpp, строка 1510 · function

```
bool FPythonGeneratedClassBuilder::CreatePropertyFromDefinition(const FString & InFieldName,FPyFPropertyDef * InPyPropDef)
```

AST · строки 1510–1569

```
1512 Объявляет — UClass* SuperClass = NewClass->GetSuperClass();
1515 Объявляет — const FName PropName = FPyWrapperObjectMetaData::ResolvePropertyName(PyType->tp_base, *InFieldName);
1516 Если (SuperClass->FindPropertyByName(PropName))
1518   Вызывает PyUtil::SetPythonError(PyExc_Exception, PyType, *FString::Printf(TEXT("Property '%s' (%s) cannot override a property from the base type"), *InFieldName, *PyUtil::GetFriendlyTypename(InPyPropDef->PropType)))
1519   Возвращает false
1523 Объявляет — FProperty* Prop = PyUtil::CreateProperty(InPyPropDef->PropType, 1, NewClass, PropName);
1524 Если (!Prop)
1526   Вызывает PyUtil::SetPythonError(PyExc_Exception, PyType, *FString::Printf(TEXT("Failed to create property for '%s' (%s)"), *InFieldName, *PyUtil::GetFriendlyTypename(InPyPropDef->PropType)))
1527   Возвращает false
1529 Обновляет Prop->PropertyFlags операцией |= с (CPF_Edit | CPF_BlueprintVisible)
1530 Вызывает FPyFPropertyDef::ApplyMetaData(InPyPropDef, Prop)
1531 Вызывает NewClass->AddCppProperty(Prop)
1534 Объявляет — const FName GetterFuncName = FPyWrapperObjectMetaData::ResolveFunctionName(PyType->tp_base, *InPyPropDef->GetterFuncName);
1535 Объявляет — const FName SetterFuncName = FPyWrapperObjectMetaData::ResolveFunctionName(PyType->tp_base, *InPyPropDef->SetterFuncName);
1536 Если (!GetterFuncName.IsNone())
1538   Вызывает Prop->SetMetaData(PyGenUtil::BlueprintGetterMetaDataKey, *GetterFuncName.ToString())
1540 Если (!SetterFuncName.IsNone())
1542   Вызывает Prop->SetMetaData(PyGenUtil::BlueprintSetterMetaDataKey, *SetterFuncName.ToString())
1546 Объявляет — PyGenUtil::FPropertyDef& PropDef = *NewClass->PropertyDefs.Add_GetRef(MakeShared<PyGenUtil::FPropertyDef>());
1547 Записывает в PropDef.GeneratedWrappedGetSet.GetSetName значение PyGenUtil::TCHARToUTF8Buffer(*InFieldName)
1548 Записывает в PropDef.GeneratedWrappedGetSet.GetSetDoc значение PyGenUtil::TCHARToUTF8Buffer(*FString::Printf(TEXT("type: %s\n%s"), *PyGenUtil::GetPropertyPythonType(Prop), *PyGenUtil::GetFieldTooltip(Prop)))
1549 Вызывает PropDef.GeneratedWrappedGetSet.Prop.SetProperty(Prop)
1550 Вызывает PropDef.GeneratedWrappedGetSet.GetFunc.SetFunction(NewClass->FindFunctionByName(GetterFuncName))
1551 Вызывает PropDef.GeneratedWrappedGetSet.SetFunc.SetFunction(NewClass->FindFunctionByName(SetterFuncName))
1552 Записывает в PropDef.GeneratedWrappedGetSet.GetCallback значение (getter)&FPyWrapperObject::Getter_Impl
1553 Записывает в PropDef.GeneratedWrappedGetSet.SetCallback значение (setter)&FPyWrapperObject::Setter_Impl
1554 Вызывает PropDef.GeneratedWrappedGetSet.ToPython(PropDef.PyGetSet)
1557 Если (PropDef.GeneratedWrappedGetSet.GetFunc.Func || PropDef.GeneratedWrappedGetSet.SetFunc.Func)
1559   Объявляет — PyGenUtil::FPropertyDef& InternalPropDef = *NewClass->PropertyDefs.Add_GetRef(MakeShared<PyGenUtil::FPropertyDef>());
1560   Записывает в InternalPropDef.GeneratedWrappedGetSet.GetSetName значение PyGenUtil::TCHARToUTF8Buffer(*FString::Printf(TEXT("_%s"), *InFieldName))
1561   Записывает в InternalPropDef.GeneratedWrappedGetSet.GetSetDoc значение PropDef.GeneratedWrappedGetSet.GetSetDoc
1562   Вызывает InternalPropDef.GeneratedWrappedGetSet.Prop.SetProperty(Prop)
1563   Записывает в InternalPropDef.GeneratedWrappedGetSet.GetCallback значение (getter)&FPyWrapperObject::Getter_Impl
1564   Записывает в InternalPropDef.GeneratedWrappedGetSet.SetCallback значение (setter)&FPyWrapperObject::Setter_Impl
1565   Вызывает InternalPropDef.GeneratedWrappedGetSet.ToPython(InternalPropDef.PyGetSet)
1568 Возвращает true
```

<a id="sym-316618"></a>

## FPythonGeneratedClassBuilder::CreateFunctionFromDefinition

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.cpp, строка 1571 · function

```
bool FPythonGeneratedClassBuilder::CreateFunctionFromDefinition(const FString & InFieldName,FPyUFunctionDef * InPyFuncDef)
```

AST · строки 1571–1847

```
1573 Объявляет — UClass* SuperClass = NewClass->GetSuperClass();
1576 Если (EnumHasAllFlags(InPyFuncDef->FuncFlags, EPyUFunctionDefFlags::Override))
1578   Если (EnumHasAnyFlags(InPyFuncDef->FuncFlags, EPyUFunctionDefFlags::Static | EPyUFunctionDefFlags::Getter | EPyUFunctionDefFlags::Setter))
1580     Вызывает PyUtil::SetPythonError(PyExc_Exception, PyType, *FString::Printf(TEXT("Method '%s' specified as 'override' cannot also specify 'static', 'getter', or 'setter'"), *InFieldName))
1581     Возвращает false
1583   Если (InPyFuncDef->FuncRetType != Py_None || InPyFuncDef->FuncParamTypes != Py_None)
1585     Вызывает PyUtil::SetPythonError(PyExc_Exception, PyType, *FString::Printf(TEXT("Method '%s' specified as 'override' cannot also specify 'ret' or 'params'"), *InFieldName))
1586     Возвращает false
1589 Если (EnumHasAllFlags(InPyFuncDef->FuncFlags, EPyUFunctionDefFlags::Static) && EnumHasAnyFlags(InPyFuncDef->FuncFlags, EPyUFunctionDefFlags::Getter | EPyUFunctionDefFlags::Setter))
1591   Вызывает PyUtil::SetPythonError(PyExc_Exception, PyType, *FString::Printf(TEXT("Method '%s' specified as 'static' cannot also specify 'getter' or 'setter'"), *InFieldName))
1592   Возвращает false
1594 Если (EnumHasAllFlags(InPyFuncDef->FuncFlags, EPyUFunctionDefFlags::Getter))
1596   Если (EnumHasAnyFlags(InPyFuncDef->FuncFlags, EPyUFunctionDefFlags::Setter))
1598     Вызывает PyUtil::SetPythonError(PyExc_Exception, PyType, *FString::Printf(TEXT("Method '%s' specified as 'getter' cannot also specify 'setter'"), *InFieldName))
1599     Возвращает false
1601   Если (EnumHasAnyFlags(InPyFuncDef->FuncFlags, EPyUFunctionDefFlags::Impure))
1603     Вызывает PyUtil::SetPythonError(PyExc_Exception, PyType, *FString::Printf(TEXT("Method '%s' specified as 'getter' must also specify 'pure=True'"), *InFieldName))
1604     Возвращает false
1609 Объявляет — const FName FuncName = FPyWrapperObjectMetaData::ResolveFunctionName(PyType->tp_base, *InFieldName);
1610 Объявляет — const UFunction* SuperFunc = SuperClass->FindFunctionByName(FuncName);
1611 Если (SuperFunc && !EnumHasAllFlags(InPyFuncDef->FuncFlags, EPyUFunctionDefFlags::Override))
1613   Вызывает PyUtil::SetPythonError(PyExc_Exception, PyType, *FString::Printf(TEXT("Method '%s' cannot override a method from the base type (did you forget to specify 'override=True'?)"), *InFieldName))
1614   Возвращает false
1616 Если (EnumHasAllFlags(InPyFuncDef->FuncFlags, EPyUFunctionDefFlags::Override))
1618   Если (!SuperFunc)
1620     Вызывает PyUtil::SetPythonError(PyExc_Exception, PyType, *FString::Printf(TEXT("Method '%s' was set to 'override', but no method was found to override"), *InFieldName))
1621     Возвращает false
1623   Если (!SuperFunc->HasAnyFunctionFlags(FUNC_BlueprintEvent))
1625     Вызывает PyUtil::SetPythonError(PyExc_Exception, PyType, *FString::Printf(TEXT("Method '%s' was set to 'override', but the method found to override was not a blueprint event"), *InFieldName))
1626     Возвращает false
1631 Объявляет — TArray<FString> FuncArgNames;
1632 Объявляет — TArray<FPyObjectPtr> FuncArgDefaults;
1633 Если (!PyUtil::InspectFunctionArgs(InPyFuncDef->Func, FuncArgNames, &FuncArgDefaults))
1635   Вызывает PyUtil::SetPythonError(PyExc_Exception, PyType, *FString::Printf(TEXT("Failed to inspect the arguments for '%s'"), *InFieldName))
1636   Возвращает false
1640 Вызывает NewClass->AddNativeFunction(*FuncName.ToString(), &UPythonGeneratedClass::CallPythonFunction)
1641 Объявляет — UFunction* Func = nullptr;
1642 Если (SuperFunc)
1644   Объявляет — FObjectDuplicationParameters FuncDuplicationParams(const_cast<UFunction*>(SuperFunc), NewClass);
1645   Записывает в FuncDuplicationParams.DestName значение FuncName
1646   Обновляет FuncDuplicationParams.InternalFlagMask операцией &= с ~EInternalObjectFlags::Native
1647   Записывает в Func значение CastChecked<UFunction>(StaticDuplicateObjectEx(FuncDuplicationParams))
1649 Иначе
1651   Записывает в Func значение NewObject<UFunction>(NewClass, FuncName)
1653 Если (!SuperFunc)
1655   Обновляет Func->FunctionFlags операцией |= с FUNC_Public
1657   Записывает в Func->Next значение NewClass->Children
1658   Записывает в NewClass->Children значение Func
1660 Если (EnumHasAllFlags(InPyFuncDef->FuncFlags, EPyUFunctionDefFlags::Static))
1662   Обновляет Func->FunctionFlags операцией |= с FUNC_Static
1664 Если (EnumHasAllFlags(InPyFuncDef->FuncFlags, EPyUFunctionDefFlags::Pure))
1666   Обновляет Func->FunctionFlags операцией |= с FUNC_BlueprintPure
1668 Если (EnumHasAllFlags(InPyFuncDef->FuncFlags, EPyUFunctionDefFlags::Impure))
1670   Обновляет Func->FunctionFlags операцией &= с ~FUNC_BlueprintPure
1672 Если (EnumHasAllFlags(InPyFuncDef->FuncFlags, EPyUFunctionDefFlags::Getter))
1674   Вызывает Func->SetMetaData(PyGenUtil::BlueprintGetterMetaDataKey, TEXT(""))
1676 Если (EnumHasAllFlags(InPyFuncDef->FuncFlags, EPyUFunctionDefFlags::Setter))
1678   Вызывает Func->SetMetaData(PyGenUtil::BlueprintSetterMetaDataKey, TEXT(""))
1680 Обновляет Func->FunctionFlags операцией |= с (FUNC_Native | FUNC_Event | FUNC_BlueprintEvent | FUNC_BlueprintCallable)
1681 Вызывает FPyUFunctionDef::ApplyMetaData(InPyFuncDef, Func)
1682 Вызывает NewClass->AddFunctionToFunctionMap(Func, Func->GetFName())
1683 Если (!Func->HasAnyFunctionFlags(FUNC_Static))
1686   Если (FuncArgNames.Num() > 0 && FuncArgDefaults.Num() > 0)
1689     Вызывает FuncArgNames.RemoveAt(0, EAllowShrinking::No)
1690     Вызывает FuncArgDefaults.RemoveAt(0, EAllowShrinking::No)
1692   Иначе
1694     Вызывает PyUtil::SetPythonError(PyExc_Exception, PyType, *FString::Printf(TEXT("Incorrect number of arguments specified for '%s' (missing self?)"), *InFieldName))
1695     Возвращает false
1699 Если (!SuperFunc)
1702   Объявляет — const int32 NumArgTypes = (InPyFuncDef->FuncParamTypes && InPyFuncDef->FuncParamTypes != Py_None) ? PySequence_Size(InPyFuncDef->FuncParamTypes) : 0;
1703   Если (NumArgTypes != FuncArgNames.Num())
1705     Вызывает PyUtil::SetPythonError(PyExc_Exception, PyType, *FString::Printf(TEXT("Incorrect number of arguments specified for '%s' (expected %d, got %d)"), *InFieldName, NumArgTypes, FuncArgNames.Num()))
1706     Возвращает false
1710   Если (InPyFuncDef->FuncRetType && InPyFuncDef->FuncRetType != Py_None)
1713     Объявляет — const bool bIsPackedReturn = PyTuple_Check(InPyFuncDef->FuncRetType) && !PyUtil::IsOptionalPropertyDef(InPyFuncDef->FuncRetType);
1715     Объявляет — PyObject* RetType = bIsPackedReturn ? (PyObject*)&PyBool_Type : InPyFuncDef->FuncRetType;
1716     Объявляет — FProperty* RetProp = PyUtil::CreateProperty(RetType, 1, Func, TEXT("ReturnValue"));
1717     Если (!RetProp)
1719       Вызывает PyUtil::SetPythonError(PyExc_Exception, PyType, *FString::Printf(TEXT("Failed to create return property (%s) for function '%s'"), *PyUtil::GetFriendlyTypename(RetType), *InFieldName))
1720       Возвращает false
1722     Обновляет RetProp->PropertyFlags операцией |= с (CPF_Parm | CPF_OutParm | CPF_ReturnParm)
1723     Вызывает Func->AddCppProperty(RetProp)
1725     Если (bIsPackedReturn)
1728       Объявляет — const int32 NumOutArgs = PyTuple_Size(InPyFuncDef->FuncRetType);
1729       Цикл — for (int32 ArgIndex = NumOutArgs - 1; ArgIndex >= 0; --ArgIndex)
1731         Объявляет — PyObject* ArgTypeObj = PySequence_GetItem(InPyFuncDef->FuncRetType, ArgIndex);
1732         Объявляет — FProperty* ArgProp = PyUtil::CreateProperty(ArgTypeObj, 1, Func, *FString::Printf(TEXT("OutValue%d"), ArgIndex));
1733         Если (!ArgProp)
1735           Вызывает PyUtil::SetPythonError(PyExc_Exception, PyType, *FString::Printf(TEXT("Failed to create output property (%s) for function '%s' at index %d"), *PyUtil::GetFriendlyTypename(ArgTypeObj), *InFieldName, ArgIndex))
1736           Возвращает false
1738         Обновляет ArgProp->PropertyFlags операцией |= с (CPF_Parm | CPF_OutParm)
1739         Вызывает Func->AddCppProperty(ArgProp)
1740         Обновляет Func->FunctionFlags операцией |= с FUNC_HasOutParms
1746   Цикл — for (int32 ArgIndex = FuncArgNames.Num() - 1; ArgIndex >= 0; --ArgIndex)
1748     Объявляет — PyObject* ArgTypeObj = PySequence_GetItem(InPyFuncDef->FuncParamTypes, ArgIndex);
1749     Объявляет — FProperty* ArgProp = PyUtil::CreateProperty(ArgTypeObj, 1, Func, *FuncArgNames[ArgIndex]);
1750     Если (!ArgProp)
1752       Вызывает PyUtil::SetPythonError(PyExc_Exception, PyType, *FString::Printf(TEXT("Failed to create property (%s) for function '%s' argument '%s'"), *PyUtil::GetFriendlyTypename(ArgTypeObj), *InFieldName, *FuncArgNames[ArgIndex]))
1753       Возвращает false
1755     Обновляет ArgProp->PropertyFlags операцией |= с CPF_Parm
1756     Вызывает Func->AddCppProperty(ArgProp)
1760 Объявляет — PyGenUtil::FGeneratedWrappedFunction GeneratedWrappedFunction;
1761 Вызывает GeneratedWrappedFunction.SetFunction(Func)
1763 Цикл — for (int32 InputArgIndex = 0; InputArgIndex < GeneratedWrappedFunction.InputParams.Num(); ++InputArgIndex)
1765   Объявляет — PyGenUtil::FGeneratedWrappedMethodParameter& GeneratedWrappedMethodParam = GeneratedWrappedFunction.InputParams[InputArgIndex];
1766   Объявляет — const FProperty* Param = GeneratedWrappedMethodParam.ParamProp;
1768   Объявляет — const FName DefaultValueMetaDataKey = *FString::Printf(TEXT("CPP_Default_%s"), *Param->GetName());
1770   Объявляет — TOptional<FString> ResolvedDefaultValue;
1771   Если (FuncArgDefaults.IsValidIndex(InputArgIndex) && FuncArgDefaults[InputArgIndex])
1774     Объявляет — PyUtil::FPropValueOnScope DefaultValue(PyUtil::FConstPropOnScope::ExternalReference(Param));
1775     Если (!DefaultValue.IsValid() || !DefaultValue.SetValue(FuncArgDefaults[InputArgIndex], *PyUtil::GetErrorContext(PyType)))
1777       Вызывает PyUtil::SetPythonError(PyExc_Exception, PyType, *FString::Printf(TEXT("Failed to convert default value for function '%s' argument '%s' (%s)"), *InFieldName, *FuncArgNames[InputArgIndex], *Param->GetClass()->GetName()))
1778       Возвращает false
1782     Объявляет — FString ExportedDefaultValue;
1783     Если (!DefaultValue.GetProp()->ExportText_Direct(ExportedDefaultValue, DefaultValue.GetValue(), DefaultValue.GetValue(), nullptr, PPF_None))
1785       Вызывает PyUtil::SetPythonError(PyExc_Exception, PyType, *FString::Printf(TEXT("Failed to export default value for function '%s' argument '%s' (%s)"), *InFieldName, *FuncArgNames[InputArgIndex], *Param->GetClass()->GetName()))
1786       Возвращает false
1789     Записывает в ResolvedDefaultValue значение ExportedDefaultValue
1791   Если (!ResolvedDefaultValue.IsSet() && SuperFunc && SuperFunc->HasAnyFunctionFlags(FUNC_HasDefaults))
1793     Если (SuperFunc->HasMetaData(DefaultValueMetaDataKey))
1795       Записывает в ResolvedDefaultValue значение SuperFunc->GetMetaData(DefaultValueMetaDataKey)
1798   Если (ResolvedDefaultValue.IsSet())
1800     Вызывает Func->SetMetaData(DefaultValueMetaDataKey, *ResolvedDefaultValue.GetValue())
1801     Обновляет Func->FunctionFlags операцией |= с FUNC_HasDefaults
1804   Записывает в GeneratedWrappedMethodParam.ParamName значение PyGenUtil::TCHARToUTF8Buffer(FuncArgNames.IsValidIndex(InputArgIndex) ? *FuncArgNames[InputArgIndex] : *Param->GetName())
1805   Записывает в GeneratedWrappedMethodParam.ParamDefaultValue значение MoveTemp(ResolvedDefaultValue)
1807 Вызывает Func->Bind()
1808 Вызывает Func->StaticLink(true)
1810 Если (GeneratedWrappedFunction.InputParams.Num() != FuncArgNames.Num())
1812   Вызывает PyUtil::SetPythonError(PyExc_Exception, PyType, *FString::Printf(TEXT("Incorrect number of arguments specified for '%s' (expected %d, got %d)"), *InFieldName, GeneratedWrappedFunction.InputParams.Num(), FuncArgNames.Num()))
1813   Возвращает false
1818 Объявляет — static const FName ToolTipKey = TEXT("ToolTip");
1820 Объявляет — const FString DocString = PyUtil::GetDocString(InPyFuncDef->Func);
1821 Если (!DocString.IsEmpty())
1823   Вызывает Func->SetMetaData(ToolTipKey, *DocString)
1828 Объявляет — PyGenUtil::FFunctionDef& FuncDef = *NewClass->FunctionDefs.Add_GetRef(MakeShared<PyGenUtil::FFunctionDef>());
1829 Записывает в FuncDef.GeneratedWrappedMethod.MethodName значение PyGenUtil::TCHARToUTF8Buffer(*InFieldName)
1830 Записывает в FuncDef.GeneratedWrappedMethod.MethodDoc значение PyGenUtil::TCHARToUTF8Buffer(*PyGenUtil::GetFieldTooltip(Func))
1831 Записывает в FuncDef.GeneratedWrappedMethod.MethodFunc значение MoveTemp(GeneratedWrappedFunction)
1832 Записывает в FuncDef.GeneratedWrappedMethod.MethodFlags значение FuncArgNames.Num() > 0 ? METH_VARARGS | METH_KEYWORDS : METH_NOARGS
1833 Если (Func->HasAnyFunctionFlags(FUNC_Static))
1835   Обновляет FuncDef.GeneratedWrappedMethod.MethodFlags операцией |= с METH_CLASS
1836   Записывает в FuncDef.GeneratedWrappedMethod.MethodCallback значение FuncArgNames.Num() > 0 ? PyCFunctionWithClosureCast(&FPyWrapperObject::CallClassMethodWithArgs_Impl) : PyCFunctionWithClosureCast(&FPyWrapperObject::CallClassMethodNoArgs_Impl)
1838 Иначе
1840   Записывает в FuncDef.GeneratedWrappedMethod.MethodCallback значение FuncArgNames.Num() > 0 ? PyCFunctionWithClosureCast(&FPyWrapperObject::CallMethodWithArgs_Impl) : PyCFunctionWithClosureCast(&FPyWrapperObject::CallMethodNoArgs_Impl)
1842 Вызывает FuncDef.GeneratedWrappedMethod.ToPython(FuncDef.PyMethod)
1843 Записывает в FuncDef.PyFunction значение FPyObjectPtr::NewReference(InPyFuncDef->Func)
1844 Записывает в FuncDef.bIsHidden значение EnumHasAnyFlags(InPyFuncDef->FuncFlags, EPyUFunctionDefFlags::Getter | EPyUFunctionDefFlags::Setter)
1846 Возвращает true
```

<a id="sym-316619"></a>

## FPythonGeneratedClassBuilder::CopyPropertiesFromOldClass

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.cpp, строка 1849 · function

```
bool FPythonGeneratedClassBuilder::CopyPropertiesFromOldClass()
```

AST · строки 1849–1885

```
1851 Вызывает check(OldClass)
1853 Вызывает NewClass->PropertyDefs.Reserve(OldClass->PropertyDefs.Num())
1854 Перебор — for (const TSharedPtr<PyGenUtil::FPropertyDef>& OldPropDef : OldClass->PropertyDefs)
1856   Объявляет — const FProperty* OldProp = OldPropDef->GeneratedWrappedGetSet.Prop.Prop;
1857   Объявляет — const UFunction* OldGetter = OldPropDef->GeneratedWrappedGetSet.GetFunc.Func;
1858   Объявляет — const UFunction* OldSetter = OldPropDef->GeneratedWrappedGetSet.SetFunc.Func;
1860   Объявляет — FProperty* Prop = CastFieldChecked<FProperty>(FField::Duplicate(OldProp, NewClass, OldProp->GetFName()));
1861   Если (!Prop)
1863     Вызывает PyUtil::SetPythonError(PyExc_Exception, PyType, *FString::Printf(TEXT("Failed to duplicate property for '%s'"), UTF8_TO_TCHAR(OldPropDef->PyGetSet.name)))
1864     Возвращает false
1867   Вызывает FField::CopyMetaData(OldProp, Prop)
1868   Вызывает NewClass->AddCppProperty(Prop)
1870   Объявляет — PyGenUtil::FPropertyDef& PropDef = *NewClass->PropertyDefs.Add_GetRef(MakeShared<PyGenUtil::FPropertyDef>());
1871   Записывает в PropDef.GeneratedWrappedGetSet значение OldPropDef->GeneratedWrappedGetSet
1872   Вызывает PropDef.GeneratedWrappedGetSet.Prop.SetProperty(Prop)
1873   Если (OldGetter)
1875     Вызывает PropDef.GeneratedWrappedGetSet.GetFunc.SetFunction(NewClass->FindFunctionByName(OldGetter->GetFName()))
1877   Если (OldSetter)
1879     Вызывает PropDef.GeneratedWrappedGetSet.SetFunc.SetFunction(NewClass->FindFunctionByName(OldSetter->GetFName()))
1881   Вызывает PropDef.GeneratedWrappedGetSet.ToPython(PropDef.PyGetSet)
1884 Возвращает true
```

<a id="sym-316620"></a>

## FPythonGeneratedClassBuilder::CopyFunctionsFromOldClass

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.cpp, строка 1887 · function

```
bool FPythonGeneratedClassBuilder::CopyFunctionsFromOldClass()
```

AST · строки 1887–1919

```
1889 Вызывает check(OldClass)
1891 Вызывает NewClass->FunctionDefs.Reserve(OldClass->FunctionDefs.Num())
1892 Перебор — for (const TSharedPtr<PyGenUtil::FFunctionDef>& OldFuncDef : OldClass->FunctionDefs)
1894   Объявляет — const UFunction* OldFunc = OldFuncDef->GeneratedWrappedMethod.MethodFunc.Func;
1896   Вызывает NewClass->AddNativeFunction(*OldFunc->GetName(), &UPythonGeneratedClass::CallPythonFunction)
1897   Объявляет — UFunction* Func = DuplicateObject<UFunction>(OldFunc, NewClass, OldFunc->GetFName());
1898   Если (!Func)
1900     Вызывает PyUtil::SetPythonError(PyExc_Exception, PyType, *FString::Printf(TEXT("Failed to duplicate function for '%s'"), UTF8_TO_TCHAR(OldFuncDef->PyMethod.MethodName)))
1901     Возвращает false
1904   Вызывает FMetaData::CopyMetadata((UFunction*)OldFunc, Func)
1905   Вызывает NewClass->AddFunctionToFunctionMap(Func, Func->GetFName())
1907   Вызывает Func->Bind()
1908   Вызывает Func->StaticLink(true)
1910   Объявляет — PyGenUtil::FFunctionDef& FuncDef = *NewClass->FunctionDefs.Add_GetRef(MakeShared<PyGenUtil::FFunctionDef>());
1911   Записывает в FuncDef.GeneratedWrappedMethod значение OldFuncDef->GeneratedWrappedMethod
1912   Вызывает FuncDef.GeneratedWrappedMethod.MethodFunc.SetFunction(Func)
1913   Записывает в FuncDef.PyFunction значение OldFuncDef->PyFunction
1914   Записывает в FuncDef.bIsHidden значение OldFuncDef->bIsHidden
1915   Вызывает FuncDef.GeneratedWrappedMethod.ToPython(FuncDef.PyMethod)
1918 Возвращает true
```

<a id="sym-316621"></a>

## FPythonGeneratedClassBuilder::ReparentPythonType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.cpp, строка 1921 · function

```
void FPythonGeneratedClassBuilder::ReparentPythonType(PyTypeObject * InNewBasePyType)
```

AST · строки 1921–1942

```
1923 Объявляет — auto UpdateTuple = [](PyObject* InTuple, PyTypeObject* InOldType, PyTypeObject* InNewType) { if (InTuple) { const int32 TupleSize = PyTuple_Size(InTuple); for (int32 TupleIndex = 0; TupleIndex < TupleSize; ++TupleIndex) { if (PyTuple_GetItem(InTuple, TupleIndex) == (PyObject*)InOldType) { FPyTypeObjectPtr NewType = FPyTypeObjectPtr::NewReference(InNewType); PyTuple_SetItem(InTuple, TupleIndex, (PyObject*)NewType.Release()); // PyTuple_SetItem steals the reference } } } };
1939 Вызывает UpdateTuple(PyType->tp_bases, PyType->tp_base, InNewBasePyType)
1940 Вызывает UpdateTuple(PyType->tp_mro, PyType->tp_base, InNewBasePyType)
1941 Записывает в PyType->tp_base значение InNewBasePyType
```

<a id="sym-316622"></a>

## FPythonGeneratedClassBuilder::ReparentPythonType::__anon2b1e07990102

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.cpp, строка 1924 · function

```
FPythonGeneratedClassBuilder::ReparentPythonType::__anon2b1e07990102(PyObject* InTuple, PyTypeObject* InOldType, PyTypeObject* InNewType)
```

Лямбда AST · строки 1924–1937

```
1923 Захват лямбды — []
1925 Если (InTuple)
1927   Объявляет — const int32 TupleSize = PyTuple_Size(InTuple);
1928   Цикл — for (int32 TupleIndex = 0; TupleIndex < TupleSize; ++TupleIndex)
1930     Если (PyTuple_GetItem(InTuple, TupleIndex) == (PyObject*)InOldType)
1932       Объявляет — FPyTypeObjectPtr NewType = FPyTypeObjectPtr::NewReference(InNewType);
1933       Вызывает PyTuple_SetItem(InTuple, TupleIndex, (PyObject*)NewType.Release())
```

<a id="sym-316623"></a>

## FPythonGeneratedClassBuilder::RegisterDescriptors

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.cpp, строка 1945 · function

```
bool FPythonGeneratedClassBuilder::RegisterDescriptors()
```

AST · строки 1945–1985

```
1947 Перебор — for (const TSharedPtr<PyGenUtil::FPropertyDef>& PropDef : NewClass->PropertyDefs)
1949   Объявляет — FPyObjectPtr GetSetDesc = FPyObjectPtr::StealReference(PyDescr_NewGetSet(PyType, &PropDef->PyGetSet));
1950   Если (!GetSetDesc)
1952     Вызывает PyUtil::SetPythonError(PyExc_Exception, PyType, *FString::Printf(TEXT("Failed to create descriptor for '%s'"), UTF8_TO_TCHAR(PropDef->PyGetSet.name)))
1953     Возвращает false
1955   Если (PyDict_SetItemString(PyType->tp_dict, PropDef->PyGetSet.name, GetSetDesc) != 0)
1957     Вызывает PyUtil::SetPythonError(PyExc_Exception, PyType, *FString::Printf(TEXT("Failed to assign descriptor for '%s'"), UTF8_TO_TCHAR(PropDef->PyGetSet.name)))
1958     Возвращает false
1962 Перебор — for (const TSharedPtr<PyGenUtil::FFunctionDef>& FuncDef : NewClass->FunctionDefs)
1964   Если (FuncDef->bIsHidden)
1966     Вызывает PyDict_DelItemString(PyType->tp_dict, FuncDef->PyMethod.MethodName)
1968   Иначе
1970     Объявляет — FPyObjectPtr MethodDesc = FPyObjectPtr::StealReference(FPyMethodWithClosureDef::NewMethodDescriptor(PyType, &FuncDef->PyMethod));
1971     Если (!MethodDesc)
1973       Вызывает PyUtil::SetPythonError(PyExc_Exception, PyType, *FString::Printf(TEXT("Failed to create descriptor for '%s'"), UTF8_TO_TCHAR(FuncDef->PyMethod.MethodName)))
1974       Возвращает false
1976     Если (PyDict_SetItemString(PyType->tp_dict, FuncDef->PyMethod.MethodName, MethodDesc) != 0)
1978       Вызывает PyUtil::SetPythonError(PyExc_Exception, PyType, *FString::Printf(TEXT("Failed to assign descriptor for '%s'"), UTF8_TO_TCHAR(FuncDef->PyMethod.MethodName)))
1979       Возвращает false
1984 Возвращает true
```

<a id="sym-316624"></a>

## FPythonGeneratedClassBuilder::PrepareOldClassForReinstancing

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.cpp, строка 1987 · function

```
void FPythonGeneratedClassBuilder::PrepareOldClassForReinstancing()
```

AST · строки 1987–1997

```
1989 Вызывает check(OldClass)
1991 Объявляет — const FString OldClassName = MakeUniqueObjectName(OldClass->GetOuter(), OldClass->GetClass(), *FString::Printf(TEXT("%s_REINST"), *OldClass->GetName())).ToString();
1992 Обновляет OldClass->ClassFlags операцией |= с CLASS_NewerVersionExists
1993 Вызывает OldClass->SetFlags(RF_NewerVersionExists)
1994 Вызывает OldClass->ClearFlags(RF_Public | RF_Standalone)
1995 Вызывает OldClass->Rename(*OldClassName, nullptr, REN_DontCreateRedirectors)
1996 Вызывает OldClass->UnregisterGeneratedType()
```

<a id="sym-316625"></a>

## UPythonGeneratedClass::AddReferencedObjects

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.cpp, строка 2005 · function

```
void UPythonGeneratedClass::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

AST · строки 2005–2012

```
2007 Вызывает Super::AddReferencedObjects(InThis, Collector)
2009 Объявляет — UPythonGeneratedClass* This = CastChecked<UPythonGeneratedClass>(InThis);
2010 Вызывает Collector.AddReferencedObject(This->ClassRedirector, This)
2011 Вызывает Collector.AddReferencedObject(This->CDORedirector, This)
```

<a id="sym-316626"></a>

## UPythonGeneratedClass::PostRename

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.cpp, строка 2014 · function

```
void UPythonGeneratedClass::PostRename(UObject * OldOuter,const FName OldName)
```

AST · строки 2014–2023

```
2016 Вызывает Super::PostRename(OldOuter, OldName)
2018 Если (PyType)
2020   Вызывает FPyWrapperTypeRegistry::Get().UnregisterWrappedClassType(FSoftObjectPath::ConstructFromAssetPath(FTopLevelAssetPath(OldOuter->GetFName(), OldName)), PyType, false)
2021   Вызывает FPyWrapperTypeRegistry::Get().RegisterWrappedClassType(this, PyType, false)
```

<a id="sym-316627"></a>

## UPythonGeneratedClass::PostInitInstance

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.cpp, строка 2025 · function

```
void UPythonGeneratedClass::PostInitInstance(UObject * InObj,FObjectInstancingGraph * InstanceGraph)
```

AST · строки 2025–2051

```
2027 Вызывает Super::PostInitInstance(InObj, InstanceGraph)
2031 Объявляет — FPyScopedGIL GIL;
2033 Если (PyPostInitFunction)
2035   Объявляет — TGuardValue<bool> IsRunningUserScriptGuard(UE::Python::Private::GIsRunningUserScript, true);
2037   Объявляет — FPyObjectPtr PySelf = FPyObjectPtr::StealReference((PyObject*)FPyWrapperObjectFactory::Get().CreateInstance(InObj));
2038   Если (PySelf && ensureAlwaysMsgf(PySelf->ob_type == PyType, TEXT("Object '%s' (class: %s) had an unexpected PyType when calling PostInitInstance! Self is '%s' but we expected '%s'"), *InObj->GetPathName(), *GetPathName(), *PyUtil::GetFriendlyTypename(PySelf), *PyUtil::GetFriendlyTypename(PyType)))
2040     Объявляет — FPyObjectPtr PyArgs = FPyObjectPtr::StealReference(PyTuple_New(1));
2041     Вызывает PyTuple_SetItem(PyArgs, 0, PySelf.Release())
2043     Объявляет — FPyObjectPtr Result = FPyObjectPtr::StealReference(PyObject_CallObject(PyPostInitFunction, PyArgs));
2044     Если (!Result)
2046       Вызывает PyUtil::ReThrowPythonError()
```

<a id="sym-316628"></a>

## UPythonGeneratedClass::BeginDestroy

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.cpp, строка 2053 · function

```
void UPythonGeneratedClass::BeginDestroy()
```

AST · строки 2053–2057

```
2055 Вызывает ReleasePythonResources()
2056 Вызывает Super::BeginDestroy()
```

<a id="sym-316629"></a>

## UPythonGeneratedClass::ReleasePythonResources

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.cpp, строка 2059 · function

```
void UPythonGeneratedClass::ReleasePythonResources()
```

AST · строки 2059–2088

```
2062 Если (Py_IsInitialized())
2064   Объявляет — FPyScopedGIL GIL;
2065   Вызывает UnregisterGeneratedType()
2066   Вызывает FPyWrapperObjectMetaData::SetMetaData(PyType.Get(), nullptr)
2067   Вызывает PyType.Reset()
2068   Вызывает PyPostInitFunction.Reset()
2069   Перебор — for (const TSharedPtr<PyGenUtil::FFunctionDef>& FunctionDef : FunctionDefs)
2071     Вызывает FunctionDef->PyFunction.Reset()
2074 Иначе
2077   Вызывает PyType.Release()
2078   Вызывает PyPostInitFunction.Release()
2079   Перебор — for (const TSharedPtr<PyGenUtil::FFunctionDef>& FunctionDef : FunctionDefs)
2081     Вызывает FunctionDef->PyFunction.Release()
2085 Вызывает PropertyDefs.Reset()
2086 Вызывает FunctionDefs.Reset()
2087 Записывает в PyMetaData значение FPyWrapperObjectMetaData()
```

<a id="sym-316630"></a>

## UPythonGeneratedClass::UnregisterGeneratedType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.cpp, строка 2090 · function

```
void UPythonGeneratedClass::UnregisterGeneratedType()
```

AST · строки 2090–2096

```
2092 Если (PyType)
2094   Вызывает FPyWrapperTypeRegistry::Get().UnregisterWrappedClassType(this, PyType, false)
```

<a id="sym-316631"></a>

## UPythonGeneratedClass::IsFunctionImplementedInScript

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.cpp, строка 2098 · function

```
bool UPythonGeneratedClass::IsFunctionImplementedInScript(FName InFunctionName) const
```

AST · строки 2098–2102

```
2100 Объявляет — UFunction* Function = FindFunctionByName(InFunctionName);
2101 Возвращает Function && Function->GetOuter() && Function->GetOuter()->IsA(UPythonGeneratedClass::StaticClass())
```

<a id="sym-316632"></a>

## UPythonGeneratedClass::GenerateClass

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.cpp, строка 2104 · function

```
UPythonGeneratedClass * UPythonGeneratedClass::GenerateClass(PyTypeObject * InPyType)
```

AST · строки 2104–2167

```
2107 Объявляет — UClass* SuperClass = FPyWrapperObjectMetaData::GetClass(InPyType->tp_base);
2108 Если (!SuperClass)
2110   Вызывает PyUtil::SetPythonError(PyExc_Exception, InPyType, TEXT("No super class could be found for this Python type"))
2111   Возвращает nullptr
2115 Объявляет — FPythonGeneratedClassBuilder PythonClassBuilder(SuperClass, InPyType);
2120 Объявляет — PyObject* FieldKey = nullptr;
2121 Объявляет — PyObject* FieldValue = nullptr;
2122 Объявляет — Py_ssize_t FieldIndex = 0;
2123 Цикл с условием — while (PyDict_Next(InPyType->tp_dict, &FieldIndex, &FieldKey, &FieldValue))
2125   Объявляет — const FString FieldName = PyUtil::PyObjectToUEString(FieldKey);
2127   Если (PyObject_IsInstance(FieldValue, (PyObject*)&PyUValueDefType) == 1)
2130     Вызывает PyUtil::SetPythonError(PyExc_Exception, InPyType, TEXT("Classes do not support values"))
2131     Возвращает nullptr
2134   Если (PyObject_IsInstance(FieldValue, (PyObject*)&PyUFunctionDefType) == 1)
2136     Объявляет — FPyUFunctionDef* PyFuncDef = (FPyUFunctionDef*)FieldValue;
2137     Если (!PythonClassBuilder.CreateFunctionFromDefinition(FieldName, PyFuncDef))
2139       Возвращает nullptr
2147 Объявляет — PyObject* FieldKey = nullptr;
2148 Объявляет — PyObject* FieldValue = nullptr;
2149 Объявляет — Py_ssize_t FieldIndex = 0;
2150 Цикл с условием — while (PyDict_Next(InPyType->tp_dict, &FieldIndex, &FieldKey, &FieldValue))
2152   Объявляет — const FString FieldName = PyUtil::PyObjectToUEString(FieldKey);
2154   Если (PyObject_IsInstance(FieldValue, (PyObject*)&PyFPropertyDefType) == 1)
2156     Объявляет — FPyFPropertyDef* PyPropDef = (FPyFPropertyDef*)FieldValue;
2157     Если (!PythonClassBuilder.CreatePropertyFromDefinition(FieldName, PyPropDef))
2159       Возвращает nullptr
2166 Возвращает PythonClassBuilder.Finalize(FPyObjectPtr::StealReference(PyGenUtil::GetPostInitFunc(InPyType)))
```

<a id="sym-316633"></a>

## UPythonGeneratedClass::ReparentDerivedClasses

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.cpp, строка 2169 · function

```
bool UPythonGeneratedClass::ReparentDerivedClasses(UPythonGeneratedClass * InOldParent,UPythonGeneratedClass * InNewParent)
```

AST · строки 2169–2192

```
2171 Объявляет — TArray<UClass*> DerivedClasses;
2172 Вызывает GetDerivedClasses(InOldParent, DerivedClasses, /*bRecursive*/false)
2174 Объявляет — bool bSuccess = true;
2176 Перебор — for (UClass* DerivedClass : DerivedClasses)
2178   Если (DerivedClass->HasAnyClassFlags(CLASS_NewerVersionExists))
2180     Переходит к следующей итерации — continue;
2185   Если (UPythonGeneratedClass* PyDerivedClass = Cast<UPythonGeneratedClass>(DerivedClass))
2187     Обновляет bSuccess операцией &= с !!ReparentClass(PyDerivedClass, InNewParent)
2191 Возвращает bSuccess
```

<a id="sym-316634"></a>

## UPythonGeneratedClass::ReparentClass

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.cpp, строка 2194 · function

```
UPythonGeneratedClass * UPythonGeneratedClass::ReparentClass(UPythonGeneratedClass * InOldClass,UPythonGeneratedClass * InNewParent)
```

AST · строки 2194–2216

```
2197 Объявляет — FPythonGeneratedClassBuilder PythonClassBuilder(InOldClass, InNewParent);
2200 Если (!PythonClassBuilder.CopyFunctionsFromOldClass())
2202   Возвращает nullptr
2204 Если (!PythonClassBuilder.CopyPropertiesFromOldClass())
2206   Возвращает nullptr
2209 Объявляет — UPythonGeneratedClass* NewClass = PythonClassBuilder.Finalize(InOldClass->PyPostInitFunction);
2210 Если (NewClass)
2213   Вызывает PythonClassBuilder.ReparentPythonType(InNewParent->PyType)
2215 Возвращает NewClass
```

<a id="sym-316635"></a>

## DEFINE_FUNCTION

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.cpp, строка 2218 · function

```
DEFINE_FUNCTION(UPythonGeneratedClass::CallPythonFunction)
```

AST · строки 2218–2265

```
2222 Объявляет — const UFunction* Func = Stack.CurrentNativeFunction;
2225 Объявляет — TSharedPtr<PyGenUtil::FFunctionDef> FuncDef;
2228 Объявляет — const UPythonGeneratedClass* This = CastChecked<UPythonGeneratedClass>(Func->GetOwnerClass());
2230 Объявляет — const TSharedPtr<PyGenUtil::FFunctionDef>* FuncDefPtr = This->FunctionDefs.FindByPredicate([Func](const TSharedPtr<PyGenUtil::FFunctionDef>& InFuncDef) { return InFuncDef->GeneratedWrappedMethod.MethodFunc.Func == Func; });
2234 Записывает в FuncDef значение FuncDefPtr ? *FuncDefPtr : nullptr
2236 Если (!FuncDef.IsValid())
2238   Вызывает UE_LOGF(LogPython, Error, "Failed to find Python function for '%ls' on '%ls'", *Func->GetName(), *This->GetName())
2243 Объявляет — FPyObjectPtr PySelf;
2244 Объявляет — bool bSelfError = false;
2245 Если (!Func->HasAnyFunctionFlags(FUNC_Static))
2247   Объявляет — FPyScopedGIL GIL;
2248   Записывает в PySelf значение FPyObjectPtr::StealReference((PyObject*)FPyWrapperObjectFactory::Get().CreateInstance(P_THIS_OBJECT))
2249   Если (!PySelf)
2251     Вызывает UE_LOGF(LogPython, Error, "Failed to create a Python wrapper for '%ls'", *P_THIS_OBJECT->GetName())
2252     Записывает в bSelfError значение true
2258 Объявляет — FPyScopedGIL GIL;
2259 Если (!PyGenUtil::InvokePythonCallableFromUnrealFunctionThunk(PySelf, FuncDef ? FuncDef->PyFunction.GetPtr() : nullptr, Func, Context, Stack, RESULT_PARAM) || bSelfError)
2261   Вызывает PyUtil::ReThrowPythonError()
2263 Вызывает PySelf.Reset()
```

<a id="sym-316636"></a>

## DEFINE_FUNCTION::__anon2b1e07990202

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.cpp, строка 2231 · function

```
DEFINE_FUNCTION::__anon2b1e07990202(const TSharedPtr<PyGenUtil::FFunctionDef>& InFuncDef)
```

Лямбда AST · строки 2231–2233

```
2230 Захват лямбды — [Func]
2232 Возвращает InFuncDef->GeneratedWrappedMethod.MethodFunc.Func == Func
```

<a id="sym-316637"></a>

## InitializePyWrapperObject

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.h, строка 19 · prototype

```
void InitializePyWrapperObject(PyGenUtil::FNativePythonModule & ModuleInfo)
```

[Разбор связанной реализации](symbols-0317.md#sym-316544)

Комментарий исходника

```
Initialize the PyWrapperObject types and add them to the given Python module
```

<a id="sym-316638"></a>

## FPyWrapperObject::New

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.h, строка 28 · prototype

```
FPyWrapperObject * FPyWrapperObject::New(PyTypeObject * InType)
```

[Разбор связанной реализации](symbols-0317.md#sym-316545)

Комментарий исходника

```
New this wrapper instance (called via tp_new for Python, or directly in C++)
```

<a id="sym-316639"></a>

## FPyWrapperObject::Free

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.h, строка 31 · prototype

```
void FPyWrapperObject::Free(FPyWrapperObject * InSelf)
```

[Разбор связанной реализации](symbols-0317.md#sym-316546)

Комментарий исходника

```
Free this wrapper instance (called via tp_dealloc for Python)
```

<a id="sym-316640"></a>

## FPyWrapperObject::Init

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.h, строка 34 · prototype

```
int FPyWrapperObject::Init(FPyWrapperObject * InSelf,UObject * InValue)
```

[Разбор связанной реализации](symbols-0317.md#sym-316547)

Комментарий исходника

```
Initialize this wrapper instance to the given value (called via tp_init for Python, or directly in C++)
```

<a id="sym-316641"></a>

## FPyWrapperObject::Deinit

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.h, строка 37 · prototype

```
void FPyWrapperObject::Deinit(FPyWrapperObject * InSelf)
```

[Разбор связанной реализации](symbols-0317.md#sym-316548)

Комментарий исходника

```
Deinitialize this wrapper instance (called via Init and Free to restore the instance to its New state)
```

<a id="sym-316642"></a>

## FPyWrapperObject::ValidateInternalState

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.h, строка 40 · prototype

```
bool FPyWrapperObject::ValidateInternalState(FPyWrapperObject * InSelf)
```

[Разбор связанной реализации](symbols-0317.md#sym-316549)

Комментарий исходника

```
Called to validate the internal state of this wrapper instance prior to operating on it (should be called by all functions that expect to operate on an initialized type; will set an error state on failure)
```

<a id="sym-316643"></a>

## FPyWrapperObject::CastPyObject

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.h, строка 43 · prototype

```
FPyWrapperObject * FPyWrapperObject::CastPyObject(PyObject * InPyObject,FPyConversionResult * OutCastResult=nullptr)
```

[Разбор связанной реализации](symbols-0317.md#sym-316550)

Комментарий исходника

```
Cast the given Python object to this wrapped type (returns a new reference)
```

<a id="sym-316644"></a>

## FPyWrapperObject::CastPyObject

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.h, строка 46 · prototype

```
FPyWrapperObject * FPyWrapperObject::CastPyObject(PyObject * InPyObject,PyTypeObject * InType,FPyConversionResult * OutCastResult=nullptr)
```

[Разбор связанной реализации](symbols-0317.md#sym-316551)

Комментарий исходника

```
Cast the given Python object to this wrapped type, or attempt to convert the type into a new wrapped instance (returns a new reference)
```

<a id="sym-316645"></a>

## FPyWrapperObject::GetPropertyValue

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.h, строка 49 · prototype

```
PyObject * FPyWrapperObject::GetPropertyValue(FPyWrapperObject * InSelf,const PyGenUtil::FGeneratedWrappedProperty & InPropDef,const char * InPythonAttrName)
```

[Разбор связанной реализации](symbols-0317.md#sym-316552)

Комментарий исходника

```
Get a property value from this instance (called via generated code)
```

<a id="sym-316646"></a>

## FPyWrapperObject::SetPropertyValue

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.h, строка 52 · prototype

```
int FPyWrapperObject::SetPropertyValue(FPyWrapperObject * InSelf,PyObject * InValue,const PyGenUtil::FGeneratedWrappedProperty & InPropDef,const char * InPythonAttrName,const EPropertyAccessChangeNotifyMode InNotifyMode=EPropertyAccessChangeNotifyMode::Never,const uint64 InReadOnlyFlags=PropertyAccessUtil::RuntimeReadOnlyFlags)
```

[Разбор связанной реализации](symbols-0317.md#sym-316553)

Комментарий исходника

```
Set a property value on this instance (called via generated code)
```

<a id="sym-316647"></a>

## FPyWrapperObject::CallGetterFunction

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.h, строка 55 · prototype

```
PyObject * FPyWrapperObject::CallGetterFunction(FPyWrapperObject * InSelf,const PyGenUtil::FGeneratedWrappedFunction & InFuncDef)
```

[Разбор связанной реализации](symbols-0317.md#sym-316554)

Комментарий исходника

```
Call a named getter function on this class using the given instance (called via generated code)
```

<a id="sym-316648"></a>

## FPyWrapperObject::CallSetterFunction

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.h, строка 58 · prototype

```
int FPyWrapperObject::CallSetterFunction(FPyWrapperObject * InSelf,PyObject * InValue,const PyGenUtil::FGeneratedWrappedFunction & InFuncDef)
```

[Разбор связанной реализации](symbols-0317.md#sym-316555)

Комментарий исходника

```
Call a named setter function on this class using the given instance (called via generated code)
```

<a id="sym-316649"></a>

## FPyWrapperObject::CallFunction

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.h, строка 61 · prototype

```
PyObject * FPyWrapperObject::CallFunction(PyTypeObject * InType,const PyGenUtil::FGeneratedWrappedFunction & InFuncDef,const char * InPythonFuncName)
```

[Разбор связанной реализации](symbols-0317.md#sym-316556)

Комментарий исходника

```
Call a function on this class (called via generated code)
```

<a id="sym-316650"></a>

## FPyWrapperObject::CallFunction

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.h, строка 64 · prototype

```
PyObject * FPyWrapperObject::CallFunction(PyTypeObject * InType,PyObject * InArgs,PyObject * InKwds,const PyGenUtil::FGeneratedWrappedFunction & InFuncDef,const char * InPythonFuncName)
```

[Разбор связанной реализации](symbols-0317.md#sym-316557)

Комментарий исходника

```
Call a function on this class (called via generated code)
```

<a id="sym-316651"></a>

## FPyWrapperObject::CallFunction

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.h, строка 67 · prototype

```
PyObject * FPyWrapperObject::CallFunction(FPyWrapperObject * InSelf,const PyGenUtil::FGeneratedWrappedFunction & InFuncDef,const char * InPythonFuncName)
```

[Разбор связанной реализации](symbols-0317.md#sym-316558)

Комментарий исходника

```
Call a function on this class using the given instance (called via generated code)
```

<a id="sym-316652"></a>

## FPyWrapperObject::CallFunction

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.h, строка 70 · prototype

```
PyObject * FPyWrapperObject::CallFunction(FPyWrapperObject * InSelf,PyObject * InArgs,PyObject * InKwds,const PyGenUtil::FGeneratedWrappedFunction & InFuncDef,const char * InPythonFuncName)
```

[Разбор связанной реализации](symbols-0317.md#sym-316559)

Комментарий исходника

```
Call a function on this class using the given instance (called via generated code)
```

<a id="sym-316653"></a>

## FPyWrapperObject::CallFunction_Impl

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.h, строка 73 · prototype

```
PyObject * FPyWrapperObject::CallFunction_Impl(UObject * InObj,const PyGenUtil::FGeneratedWrappedFunction & InFuncDef,const char * InPythonFuncName,const TCHAR * InErrorCtxt)
```

[Разбор связанной реализации](symbols-0317.md#sym-316560)

Комментарий исходника

```
Call a function on this instance (CallFunction internal use only)
```

<a id="sym-316654"></a>

## FPyWrapperObject::CallFunction_Impl

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.h, строка 76 · prototype

```
PyObject * FPyWrapperObject::CallFunction_Impl(UObject * InObj,PyObject * InArgs,PyObject * InKwds,const PyGenUtil::FGeneratedWrappedFunction & InFuncDef,const char * InPythonFuncName,const TCHAR * InErrorCtxt)
```

[Разбор связанной реализации](symbols-0317.md#sym-316561)

Комментарий исходника

```
Call a function on this instance (CallFunction internal use only)
```

<a id="sym-316655"></a>

## FPyWrapperObject::CallClassMethodNoArgs_Impl

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.h, строка 79 · prototype

```
PyObject * FPyWrapperObject::CallClassMethodNoArgs_Impl(PyTypeObject * InType,void * InClosure)
```

[Разбор связанной реализации](symbols-0317.md#sym-316562)

Комментарий исходника

```
Implementation of the "call" logic for a Python class method with no arguments (internal Python bindings use only)
```

<a id="sym-316656"></a>

## FPyWrapperObject::CallClassMethodWithArgs_Impl

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.h, строка 82 · prototype

```
PyObject * FPyWrapperObject::CallClassMethodWithArgs_Impl(PyTypeObject * InType,PyObject * InArgs,PyObject * InKwds,void * InClosure)
```

[Разбор связанной реализации](symbols-0317.md#sym-316563)

Комментарий исходника

```
Implementation of the "call" logic for a Python class method with arguments (internal Python bindings use only)
```

<a id="sym-316657"></a>

## FPyWrapperObject::CallMethodNoArgs_Impl

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.h, строка 85 · prototype

```
PyObject * FPyWrapperObject::CallMethodNoArgs_Impl(FPyWrapperObject * InSelf,void * InClosure)
```

[Разбор связанной реализации](symbols-0317.md#sym-316564)

Комментарий исходника

```
Implementation of the "call" logic for a Python method with no arguments (internal Python bindings use only)
```

<a id="sym-316658"></a>

## FPyWrapperObject::CallMethodWithArgs_Impl

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.h, строка 88 · prototype

```
PyObject * FPyWrapperObject::CallMethodWithArgs_Impl(FPyWrapperObject * InSelf,PyObject * InArgs,PyObject * InKwds,void * InClosure)
```

[Разбор связанной реализации](symbols-0317.md#sym-316565)

Комментарий исходника

```
Implementation of the "call" logic for a Python method with arguments (internal Python bindings use only)
```

<a id="sym-316659"></a>

## FPyWrapperObject::CallDynamicFunction_Impl

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.h, строка 91 · prototype

```
PyObject * FPyWrapperObject::CallDynamicFunction_Impl(FPyWrapperObject * InSelf,PyObject * InArgs,PyObject * InKwds,const PyGenUtil::FGeneratedWrappedFunction & InFuncDef,const PyGenUtil::FGeneratedWrappedMethodParameter & InSelfParam,const char * InPythonFuncName)
```

[Разбор связанной реализации](symbols-0317.md#sym-316566)

Комментарий исходника

```
Call a dynamic function on this instance (CallFunction internal use only)
```

<a id="sym-316660"></a>

## FPyWrapperObject::CallDynamicMethodNoArgs_Impl

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.h, строка 94 · prototype

```
PyObject * FPyWrapperObject::CallDynamicMethodNoArgs_Impl(FPyWrapperObject * InSelf,void * InClosure)
```

[Разбор связанной реализации](symbols-0317.md#sym-316567)

Комментарий исходника

```
Implementation of the "call" logic for a dynamic Python method with no arguments (internal Python bindings use only)
```

<a id="sym-316661"></a>

## FPyWrapperObject::CallDynamicMethodWithArgs_Impl

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.h, строка 97 · prototype

```
PyObject * FPyWrapperObject::CallDynamicMethodWithArgs_Impl(FPyWrapperObject * InSelf,PyObject * InArgs,PyObject * InKwds,void * InClosure)
```

[Разбор связанной реализации](symbols-0317.md#sym-316568)

Комментарий исходника

```
Implementation of the "call" logic for a dynamic Python method with arguments (internal Python bindings use only)
```

<a id="sym-316662"></a>

## FPyWrapperObject::Getter_Impl

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.h, строка 100 · prototype

```
PyObject * FPyWrapperObject::Getter_Impl(FPyWrapperObject * InSelf,void * InClosure)
```

[Разбор связанной реализации](symbols-0317.md#sym-316569)

Комментарий исходника

```
Implementation of the "getter" logic for a Python descriptor reading from an object property (internal Python bindings use only)
```

<a id="sym-316663"></a>

## FPyWrapperObject::Setter_Impl

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.h, строка 103 · prototype

```
int FPyWrapperObject::Setter_Impl(FPyWrapperObject * InSelf,PyObject * InValue,void * InClosure)
```

[Разбор связанной реализации](symbols-0317.md#sym-316570)

Комментарий исходника

```
Implementation of the "setter" logic for a Python descriptor writing to an object property (internal Python bindings use only)
```

<a id="sym-316664"></a>

## FPyWrapperObjectMetaData::FPyWrapperObjectMetaData

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.h, строка 111 · function

```
FPyWrapperObjectMetaData,FGuid (0x89FC2465,0xA83F4F31,0xBBCC1E86,0xE9D76551) FPyWrapperObjectMetaData::FPyWrapperObjectMetaData()
```

AST · строки 111–114

```
112 Инициализирует — : Class(nullptr)
113 Пустое тело функции.
```

<a id="sym-316665"></a>

## FPyWrapperObjectMetaData::GetClass

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.h, строка 117 · prototype

```
UClass * FPyWrapperObjectMetaData::GetClass(PyTypeObject * PyType)
```

[Разбор связанной реализации](symbols-0317.md#sym-316601)

Комментарий исходника

```
Get the UClass from the given type
```

<a id="sym-316666"></a>

## FPyWrapperObjectMetaData::GetClass

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.h, строка 120 · prototype

```
UClass * FPyWrapperObjectMetaData::GetClass(FPyWrapperObject * Instance)
```

[Разбор связанной реализации](symbols-0317.md#sym-316602)

Комментарий исходника

```
Get the UClass from the type of the given instance
```

<a id="sym-316667"></a>

## FPyWrapperObjectMetaData::ResolvePropertyName

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.h, строка 123 · prototype

```
FName FPyWrapperObjectMetaData::ResolvePropertyName(PyTypeObject * PyType,const FName InPythonPropertyName)
```

[Разбор связанной реализации](symbols-0317.md#sym-316603)

Комментарий исходника

```
Resolve the original property name of a Python property from the given type
```

<a id="sym-316668"></a>

## FPyWrapperObjectMetaData::ResolvePropertyName

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.h, строка 126 · prototype

```
FName FPyWrapperObjectMetaData::ResolvePropertyName(FPyWrapperObject * Instance,const FName InPythonPropertyName)
```

[Разбор связанной реализации](symbols-0317.md#sym-316604)

Комментарий исходника

```
Resolve the original property name of a Python property of the given instance
```

<a id="sym-316669"></a>

## FPyWrapperObjectMetaData::IsPropertyDeprecated

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.h, строка 129 · prototype

```
bool FPyWrapperObjectMetaData::IsPropertyDeprecated(PyTypeObject * PyType,const FName InPythonPropertyName,FString * OutDeprecationMessage=nullptr)
```

[Разбор связанной реализации](symbols-0317.md#sym-316605)

Комментарий исходника

```
Check to see if the given Python property is deprecated, and optionally return its deprecation message
```

<a id="sym-316670"></a>

## FPyWrapperObjectMetaData::IsPropertyDeprecated

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.h, строка 132 · prototype

```
bool FPyWrapperObjectMetaData::IsPropertyDeprecated(FPyWrapperObject * Instance,const FName InPythonPropertyName,FString * OutDeprecationMessage=nullptr)
```

[Разбор связанной реализации](symbols-0317.md#sym-316606)

Комментарий исходника

```
Check to see if the given Python property is deprecated, and optionally return its deprecation message
```

<a id="sym-316671"></a>

## FPyWrapperObjectMetaData::ResolveFunctionName

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.h, строка 135 · prototype

```
FName FPyWrapperObjectMetaData::ResolveFunctionName(PyTypeObject * PyType,const FName InPythonMethodName)
```

[Разбор связанной реализации](symbols-0317.md#sym-316607)

Комментарий исходника

```
Resolve the original function name of a Python method from the given type
```

<a id="sym-316672"></a>

## FPyWrapperObjectMetaData::ResolveFunctionName

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.h, строка 138 · prototype

```
FName FPyWrapperObjectMetaData::ResolveFunctionName(FPyWrapperObject * Instance,const FName InPythonMethodName)
```

[Разбор связанной реализации](symbols-0317.md#sym-316608)

Комментарий исходника

```
Resolve the original function name of a Python method of the given instance
```

<a id="sym-316673"></a>

## FPyWrapperObjectMetaData::IsFunctionDeprecated

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.h, строка 141 · prototype

```
bool FPyWrapperObjectMetaData::IsFunctionDeprecated(PyTypeObject * PyType,const FName InPythonMethodName,FString * OutDeprecationMessage=nullptr)
```

[Разбор связанной реализации](symbols-0317.md#sym-316609)

Комментарий исходника

```
Check to see if the given Python method is deprecated, and optionally return its deprecation message
```

<a id="sym-316674"></a>

## FPyWrapperObjectMetaData::IsFunctionDeprecated

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.h, строка 144 · prototype

```
bool FPyWrapperObjectMetaData::IsFunctionDeprecated(FPyWrapperObject * Instance,const FName InPythonMethodName,FString * OutDeprecationMessage=nullptr)
```

[Разбор связанной реализации](symbols-0317.md#sym-316610)

Комментарий исходника

```
Check to see if the given Python method is deprecated, and optionally return its deprecation message
```

<a id="sym-316675"></a>

## FPyWrapperObjectMetaData::IsClassDeprecated

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.h, строка 147 · prototype

```
bool FPyWrapperObjectMetaData::IsClassDeprecated(PyTypeObject * PyType,FString * OutDeprecationMessage=nullptr)
```

[Разбор связанной реализации](symbols-0317.md#sym-316611)

Комментарий исходника

```
Check to see if the class is deprecated, and optionally return its deprecation message
```

<a id="sym-316676"></a>

## FPyWrapperObjectMetaData::IsClassDeprecated

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.h, строка 150 · prototype

```
bool FPyWrapperObjectMetaData::IsClassDeprecated(FPyWrapperObject * Instance,FString * OutDeprecationMessage=nullptr)
```

[Разбор связанной реализации](symbols-0317.md#sym-316612)

Комментарий исходника

```
Check to see if the class is deprecated, and optionally return its deprecation message
```

<a id="sym-316677"></a>

## FPyWrapperObjectMetaData::AddTypeReferencedObjects

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.h, строка 153 · prototype

```
void FPyWrapperObjectMetaData::AddTypeReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0317.md#sym-316599)

Комментарий исходника

```
Add object references from this type meta-data to the given collector
```

<a id="sym-316678"></a>

## FPyWrapperObjectMetaData::AddInstanceReferencedObjects

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.h, строка 156 · prototype

```
void FPyWrapperObjectMetaData::AddInstanceReferencedObjects(FPyWrapperBase * Instance,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0317.md#sym-316600)

Комментарий исходника

```
Add object references from the given Python object to the given collector
```

<a id="sym-316679"></a>

## FPyWrapperObjectMetaData::GetMetaType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.h, строка 159 · function

```
const UField * FPyWrapperObjectMetaData::GetMetaType() const
```

AST · строки 159–162

```
161 Возвращает Class
```

<a id="sym-316680"></a>

## UPythonGeneratedClass::AddReferencedObjects

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.h, строка 197 · prototype

```
void UPythonGeneratedClass::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0317.md#sym-316625)

Комментарий исходника

```
~ UObject interface
```

<a id="sym-316681"></a>

## UPythonGeneratedClass::PostRename

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.h, строка 198 · prototype

```
void UPythonGeneratedClass::PostRename(UObject * OldOuter,const FName OldName)
```

[Разбор связанной реализации](symbols-0317.md#sym-316626)

<a id="sym-316682"></a>

## UPythonGeneratedClass::BeginDestroy

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.h, строка 199 · prototype

```
void UPythonGeneratedClass::BeginDestroy()
```

[Разбор связанной реализации](symbols-0317.md#sym-316628)

<a id="sym-316683"></a>

## UPythonGeneratedClass::IsAsset

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.h, строка 200 · function

```
bool UPythonGeneratedClass::IsAsset() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 200–203

```
202 Возвращает false
```

<a id="sym-316684"></a>

## UPythonGeneratedClass::PostInitInstance

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.h, строка 206 · prototype

```
void UPythonGeneratedClass::PostInitInstance(UObject * InObj,FObjectInstancingGraph * InstanceGraph)
```

[Разбор связанной реализации](symbols-0317.md#sym-316627)

Комментарий исходника

```
~ UClass interface
```

<a id="sym-316685"></a>

## UPythonGeneratedClass::ReleasePythonResources

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.h, строка 209 · prototype

```
void UPythonGeneratedClass::ReleasePythonResources()
```

[Разбор связанной реализации](symbols-0317.md#sym-316629)

Комментарий исходника

```
~ IPythonResourceOwner interface
```

<a id="sym-316686"></a>

## UPythonGeneratedClass::UnregisterGeneratedType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.h, строка 212 · prototype

```
void UPythonGeneratedClass::UnregisterGeneratedType()
```

[Разбор связанной реализации](symbols-0317.md#sym-316630)

Комментарий исходника

```
Unregister this type from FPyWrapperTypeRegistry
```

<a id="sym-316687"></a>

## UPythonGeneratedClass::IsFunctionImplementedInScript

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.h, строка 214 · prototype

```
bool UPythonGeneratedClass::IsFunctionImplementedInScript(FName InFunctionName) const
```

[Разбор связанной реализации](symbols-0317.md#sym-316631)

<a id="sym-316688"></a>

## UPythonGeneratedClass::GenerateClass

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.h, строка 217 · prototype

```
UPythonGeneratedClass * UPythonGeneratedClass::GenerateClass(PyTypeObject * InPyType)
```

[Разбор связанной реализации](symbols-0317.md#sym-316632)

Комментарий исходника

```
Generate an Unreal class from the given Python type
```

<a id="sym-316689"></a>

## UPythonGeneratedClass::ReparentDerivedClasses

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.h, строка 220 · prototype

```
bool UPythonGeneratedClass::ReparentDerivedClasses(UPythonGeneratedClass * InOldParent,UPythonGeneratedClass * InNewParent)
```

[Разбор связанной реализации](symbols-0317.md#sym-316633)

Комментарий исходника

```
Generate an Unreal class for all child classes of the old parent using the new parent class as their base (also update the Python types)
```

<a id="sym-316690"></a>

## UPythonGeneratedClass::ReparentClass

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.h, строка 223 · prototype

```
UPythonGeneratedClass * UPythonGeneratedClass::ReparentClass(UPythonGeneratedClass * InOldClass,UPythonGeneratedClass * InNewParent)
```

[Разбор связанной реализации](symbols-0317.md#sym-316634)

Комментарий исходника

```
Generate an Unreal class based on the given class, but using the given parent class (also update the Python type)
```

<a id="sym-316691"></a>

## UPythonGeneratedClass::DECLARE_FUNCTION

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperObject.h, строка 227 · prototype

```
UPythonGeneratedClass::DECLARE_FUNCTION(CallPythonFunction)
```

[Одноимённые определения макроса](macros.md#macro-313)

Комментарий исходника

```
Native function used to call the Python functions from C code
```

<a id="sym-316692"></a>

## FPyWrapperOwnerContext::FPyWrapperOwnerContext

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperOwnerContext.cpp, строка 9 · function

```
FPyWrapperOwnerContext::FPyWrapperOwnerContext()
```

AST · строки 9–13

```
10 Инициализирует — : OwnerObject() , OwnerProperty(nullptr)
12 Пустое тело функции.
```

<a id="sym-316693"></a>

## FPyWrapperOwnerContext::FPyWrapperOwnerContext

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperOwnerContext.cpp, строка 15 · function

```
FPyWrapperOwnerContext::FPyWrapperOwnerContext(PyObject * InOwner,const FProperty * InProp)
```

AST · строки 15–20

```
16 Инициализирует — : OwnerObject(FPyObjectPtr::NewReference(InOwner)) , OwnerProperty(InProp)
19 Вызывает checkf(!OwnerProperty || OwnerObject.IsValid(), TEXT("Owner context cannot have an owner property without an owner object"))
```

<a id="sym-316694"></a>

## FPyWrapperOwnerContext::FPyWrapperOwnerContext

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperOwnerContext.cpp, строка 22 · function

```
FPyWrapperOwnerContext::FPyWrapperOwnerContext(const FPyObjectPtr & InOwner,const FProperty * InProp)
```

AST · строки 22–27

```
23 Инициализирует — : OwnerObject(InOwner) , OwnerProperty(InProp)
26 Вызывает checkf(!OwnerProperty || OwnerObject.IsValid(), TEXT("Owner context cannot have an owner property without an owner object"))
```

<a id="sym-316695"></a>

## FPyWrapperOwnerContext::Reset

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperOwnerContext.cpp, строка 29 · function

```
void FPyWrapperOwnerContext::Reset()
```

AST · строки 29–33

```
31 Вызывает OwnerObject.Reset()
32 Записывает в OwnerProperty значение nullptr
```

<a id="sym-316696"></a>

## FPyWrapperOwnerContext::HasOwner

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperOwnerContext.cpp, строка 35 · function

```
bool FPyWrapperOwnerContext::HasOwner() const
```

Возвращает результат OwnerObject.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает OwnerObject.IsValid()
```

<a id="sym-316697"></a>

## FPyWrapperOwnerContext::GetOwnerObject

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperOwnerContext.cpp, строка 40 · function

```
PyObject * FPyWrapperOwnerContext::GetOwnerObject() const
```

AST · строки 40–43

```
42 Возвращает (PyObject*)OwnerObject.GetPtr()
```

<a id="sym-316698"></a>

## FPyWrapperOwnerContext::GetOwnerProperty

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperOwnerContext.cpp, строка 45 · function

```
const FProperty * FPyWrapperOwnerContext::GetOwnerProperty() const
```

AST · строки 45–48

```
47 Возвращает OwnerProperty
```

<a id="sym-316699"></a>

## FPyWrapperOwnerContext::AssertValidConversionMethod

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperOwnerContext.cpp, строка 50 · function

```
void FPyWrapperOwnerContext::AssertValidConversionMethod(const EPyConversionMethod InMethod) const
```

AST · строки 50–53

```
52 Вызывает ::AssertValidPyConversionOwner(GetOwnerObject(), InMethod)
```

<a id="sym-316700"></a>

## FPyWrapperOwnerContext::BuildChangeNotify

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperOwnerContext.cpp, строка 55 · function

```
TUniquePtr<FPropertyAccessChangeNotify> FPyWrapperOwnerContext::BuildChangeNotify(const EPropertyAccessChangeNotifyMode InNotifyMode) const
```

AST · строки 55–119

```
57 Ветка препроцессора — #if WITH_EDITOR
58   Если (InNotifyMode != EPropertyAccessChangeNotifyMode::Never)
60     Объявляет — TUniquePtr<FPropertyAccessChangeNotify> ChangeNotify = MakeUnique<FPropertyAccessChangeNotify>();
61     Записывает в ChangeNotify->NotifyMode значение InNotifyMode
63     Объявляет — auto AppendOwnerPropertyToChain = [&ChangeNotify](const FPyWrapperOwnerContext& InOwnerContext) -> bool { const FProperty* LeafProp = nullptr; if (PyObject_IsInstance(InOwnerContext.GetOwnerObject(), (PyObject*)&PyWrapperObjectType) == 1 || PyObject_IsInstance(InOwnerContext.GetOwnerObject(), (PyObject*)&PyWrapperStructType) == 1) { LeafProp = InOwnerContext.GetOwnerProperty(); } if (LeafProp) { ChangeNotify->ChangedPropertyChain.AddHead(const_cast<FProperty*>(LeafProp)); return true; } return false; };
80     Объявляет — FPyWrapperOwnerContext OwnerContext = *this;
81     Цикл с условием — while (OwnerContext.HasOwner() && AppendOwnerPropertyToChain(OwnerContext))
83       Объявляет — PyObject* PyObj = OwnerContext.GetOwnerObject();
85       Если (PyObj == GetOwnerObject())
87         Вызывает ChangeNotify->ChangedPropertyChain.SetActivePropertyNode(ChangeNotify->ChangedPropertyChain.GetHead()->GetValue())
90       Если (PyObject_IsInstance(PyObj, (PyObject*)&PyWrapperObjectType) == 1)
93         Записывает в ChangeNotify->ChangedObject значение ((FPyWrapperObject*)PyObj)->ObjectInstance
94         Вызывает ChangeNotify->ChangedPropertyChain.SetActiveMemberPropertyNode(ChangeNotify->ChangedPropertyChain.GetHead()->GetValue())
95         Выходит из ближайшего цикла или switch — break;
98       Если (PyObject_IsInstance(PyObj, (PyObject*)&PyWrapperStructType) == 1)
101         Записывает в OwnerContext значение ((FPyWrapperStruct*)PyObj)->OwnerContext
102         Переходит к следующей итерации — continue;
106       Выходит из ближайшего цикла или switch — break;
110     Если (!ChangeNotify->ChangedObject)
112       Вызывает ChangeNotify.Reset()
115     Возвращает ChangeNotify
118 Возвращает nullptr
```

<a id="sym-316701"></a>

## FPyWrapperOwnerContext::BuildChangeNotify::__anon96bdc3f20102

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperOwnerContext.cpp, строка 64 · function

```
bool FPyWrapperOwnerContext::BuildChangeNotify::__anon96bdc3f20102(const FPyWrapperOwnerContext& InOwnerContext)
```

Лямбда AST · строки 64–78

```
63 Захват лямбды — [&ChangeNotify]
65 Объявляет — const FProperty* LeafProp = nullptr;
66 Если (PyObject_IsInstance(InOwnerContext.GetOwnerObject(), (PyObject*)&PyWrapperObjectType) == 1 || PyObject_IsInstance(InOwnerContext.GetOwnerObject(), (PyObject*)&PyWrapperStructType) == 1)
68   Записывает в LeafProp значение InOwnerContext.GetOwnerProperty()
71 Если (LeafProp)
73   Вызывает ChangeNotify->ChangedPropertyChain.AddHead(const_cast<FProperty*>(LeafProp))
74   Возвращает true
77 Возвращает false
```

<a id="sym-316702"></a>

## FPyWrapperOwnerContext::FindChangeNotifyObject

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperOwnerContext.cpp, строка 121 · function

```
UObject * FPyWrapperOwnerContext::FindChangeNotifyObject() const
```

AST · строки 121–146

```
123 Объявляет — FPyWrapperOwnerContext OwnerContext = *this;
124 Цикл с условием — while (OwnerContext.HasOwner())
126   Объявляет — PyObject* PyObj = OwnerContext.GetOwnerObject();
128   Если (PyObject_IsInstance(PyObj, (PyObject*)&PyWrapperObjectType) == 1)
131     Возвращает ((FPyWrapperObject*)PyObj)->ObjectInstance
134   Если (PyObject_IsInstance(PyObj, (PyObject*)&PyWrapperStructType) == 1)
137     Записывает в OwnerContext значение ((FPyWrapperStruct*)PyObj)->OwnerContext
138     Переходит к следующей итерации — continue;
142   Выходит из ближайшего цикла или switch — break;
145 Возвращает nullptr
```

<a id="sym-316703"></a>

## FPyWrapperOwnerContext::FPyWrapperOwnerContext

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperOwnerContext.h, строка 17 · prototype

```
FPyWrapperOwnerContext::FPyWrapperOwnerContext()
```

[Разбор связанной реализации](symbols-0317.md#sym-316692)

Комментарий исходника

```
Default constructor
```

<a id="sym-316704"></a>

## FPyWrapperOwnerContext::FPyWrapperOwnerContext

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperOwnerContext.h, строка 20 · prototype

```
FPyWrapperOwnerContext::FPyWrapperOwnerContext(PyObject * InOwner,const FProperty * InProp=nullptr)
```

[Разбор связанной реализации](symbols-0317.md#sym-316693)

Комментарий исходника

```
Construct this context from the given Python object and optional property (will create a new reference to the given object)
```

<a id="sym-316705"></a>

## FPyWrapperOwnerContext::FPyWrapperOwnerContext

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperOwnerContext.h, строка 23 · prototype

```
FPyWrapperOwnerContext::FPyWrapperOwnerContext(const FPyObjectPtr & InOwner,const FProperty * InProp=nullptr)
```

[Разбор связанной реализации](symbols-0317.md#sym-316694)

Комментарий исходника

```
Construct this context from the given Python object and optional property
```

<a id="sym-316706"></a>

## FPyWrapperOwnerContext::Reset

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperOwnerContext.h, строка 26 · prototype

```
void FPyWrapperOwnerContext::Reset()
```

[Разбор связанной реализации](symbols-0317.md#sym-316695)

Комментарий исходника

```
Reset this context back to its default state
```

<a id="sym-316707"></a>

## FPyWrapperOwnerContext::HasOwner

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperOwnerContext.h, строка 29 · prototype

```
bool FPyWrapperOwnerContext::HasOwner() const
```

[Разбор связанной реализации](symbols-0317.md#sym-316696)

Комментарий исходника

```
Check to see if this context has an owner set
```

<a id="sym-316708"></a>

## FPyWrapperOwnerContext::GetOwnerObject

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperOwnerContext.h, строка 32 · prototype

```
PyObject * FPyWrapperOwnerContext::GetOwnerObject() const
```

[Разбор связанной реализации](symbols-0317.md#sym-316697)

Комментарий исходника

```
Get the Python object that owns the instance being wrapped (if any, borrowed reference)
```

<a id="sym-316709"></a>

## FPyWrapperOwnerContext::GetOwnerProperty

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperOwnerContext.h, строка 35 · prototype

```
const FProperty * FPyWrapperOwnerContext::GetOwnerProperty() const
```

[Разбор связанной реализации](symbols-0317.md#sym-316698)

Комментарий исходника

```
Get the property on the owner object that owns the instance being wrapped (if known)
```

<a id="sym-316710"></a>

## FPyWrapperOwnerContext::AssertValidConversionMethod

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperOwnerContext.h, строка 38 · prototype

```
void FPyWrapperOwnerContext::AssertValidConversionMethod(const EPyConversionMethod InMethod) const
```

[Разбор связанной реализации](symbols-0317.md#sym-316699)

Комментарий исходника

```
Assert that the given conversion method is valid for this owner context
```

<a id="sym-316711"></a>

## FPyWrapperOwnerContext::BuildChangeNotify

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperOwnerContext.h, строка 41 · prototype

```
TUniquePtr<FPropertyAccessChangeNotify> FPyWrapperOwnerContext::BuildChangeNotify(const EPropertyAccessChangeNotifyMode InNotifyMode) const
```

[Разбор связанной реализации](symbols-0317.md#sym-316700)

Комментарий исходника

```
Build the property change notify that corresponds to this owner context, or null if this owner context shouldn't emit change notifications
```

<a id="sym-316712"></a>

## FPyWrapperOwnerContext::FindChangeNotifyObject

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperOwnerContext.h, строка 44 · prototype

```
UObject * FPyWrapperOwnerContext::FindChangeNotifyObject() const
```

[Разбор связанной реализации](symbols-0317.md#sym-316702)

Комментарий исходника

```
Walk the owner context chain to find a UObject owner instance that should receive change notifications (if any)
```

<a id="sym-316713"></a>

## FPyWrapperSetIterator::New

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperSet.cpp, строка 29 · function

```
FPyWrapperSetIterator * FPyWrapperSetIterator::New(PyTypeObject * InType)
```

AST · строки 29–38

```
31 Объявляет — FPyWrapperSetIterator* Self = (FPyWrapperSetIterator*)InType->tp_alloc(InType, 0);
32 Если (Self)
34   Записывает в Self->IterInstance значение nullptr
35   Записывает в Self->IterIndex значение 0
37 Возвращает Self
```

<a id="sym-316714"></a>

## FPyWrapperSetIterator::Free

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperSet.cpp, строка 41 · function

```
void FPyWrapperSetIterator::Free(FPyWrapperSetIterator * InSelf)
```

AST · строки 41–45

```
43 Вызывает Deinit(InSelf)
44 Вызывает Py_TYPE(InSelf)->tp_free((PyObject*)InSelf)
```

<a id="sym-316715"></a>

## FPyWrapperSetIterator::Init

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperSet.cpp, строка 48 · function

```
int FPyWrapperSetIterator::Init(FPyWrapperSetIterator * InSelf,FPyWrapperSet * InInstance)
```

AST · строки 48–57

```
50 Вызывает Deinit(InSelf)
52 Вызывает Py_INCREF(InInstance)
53 Записывает в InSelf->IterInstance значение InInstance
54 Записывает в InSelf->IterIndex значение GetElementIndex(InSelf, 0)
56 Возвращает 0
```

<a id="sym-316716"></a>

## FPyWrapperSetIterator::Deinit

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperSet.cpp, строка 60 · function

```
void FPyWrapperSetIterator::Deinit(FPyWrapperSetIterator * InSelf)
```

AST · строки 60–65

```
62 Вызывает Py_XDECREF(InSelf->IterInstance)
63 Записывает в InSelf->IterInstance значение nullptr
64 Записывает в InSelf->IterIndex значение 0
```

<a id="sym-316717"></a>

## FPyWrapperSetIterator::ValidateInternalState

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperSet.cpp, строка 68 · function

```
bool FPyWrapperSetIterator::ValidateInternalState(FPyWrapperSetIterator * InSelf)
```

AST · строки 68–77

```
70 Если (!InSelf->IterInstance)
72   Вызывает PyUtil::SetPythonError(PyExc_Exception, Py_TYPE(InSelf), TEXT("Internal Error - IterInstance is null!"))
73   Возвращает false
76 Возвращает true
```

<a id="sym-316718"></a>

## FPyWrapperSetIterator::GetElementIndex

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperSet.cpp, строка 80 · function

```
int32 FPyWrapperSetIterator::GetElementIndex(FPyWrapperSetIterator * InSelf,int32 InSparseIndex)
```

AST · строки 80–95

```
82 Объявляет — FScriptSetHelper ScriptSetHelper(InSelf->IterInstance->SetProp, InSelf->IterInstance->SetInstance);
83 Объявляет — const int32 SparseCount = ScriptSetHelper.GetMaxIndex();
85 Объявляет — int32 ElementIndex = InSparseIndex;
86 Цикл — for (; ElementIndex < SparseCount; ++ElementIndex)
88   Если (ScriptSetHelper.IsValidIndex(ElementIndex))
90     Выходит из ближайшего цикла или switch — break;
94 Возвращает ElementIndex
```

<a id="sym-316719"></a>

## FPyWrapperSetIterator::GetIter

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperSet.cpp, строка 98 · function

```
FPyWrapperSetIterator * FPyWrapperSetIterator::GetIter(FPyWrapperSetIterator * InSelf)
```

AST · строки 98–102

```
100 Вызывает Py_INCREF(InSelf)
101 Возвращает InSelf
```

<a id="sym-316720"></a>

## FPyWrapperSetIterator::IterNext

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperSet.cpp, строка 105 · function

```
PyObject * FPyWrapperSetIterator::IterNext(FPyWrapperSetIterator * InSelf)
```

AST · строки 105–137

```
107 Если (!ValidateInternalState(InSelf))
109   Возвращает nullptr
112 Объявляет — FScriptSetHelper ScriptSetHelper(InSelf->IterInstance->SetProp, InSelf->IterInstance->SetInstance);
113 Объявляет — const int32 SparseCount = ScriptSetHelper.GetMaxIndex();
115 Если (InSelf->IterIndex < SparseCount)
117   Объявляет — const int32 ElementIndex = InSelf->IterIndex;
118   Записывает в InSelf->IterIndex значение GetElementIndex(InSelf, InSelf->IterIndex + 1)
120   Если (!ScriptSetHelper.IsValidIndex(ElementIndex))
122     Вызывает PyUtil::SetPythonError(PyExc_IndexError, InSelf, TEXT("Iterator was on an invalid element index! Was the set changed while iterating?"))
123     Возвращает nullptr
126   Объявляет — PyObject* PyItemObj = nullptr;
127   Если (!PyConversion::PythonizeProperty(ScriptSetHelper.GetElementProperty(), ScriptSetHelper.GetElementPtr(ElementIndex), PyItemObj))
129     Вызывает PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Failed to convert element property '%s' (%s)"), *ScriptSetHelper.GetElementProperty()->GetName(), *ScriptSetHelper.GetElementProperty()->GetClass()->GetName()))
130     Возвращает nullptr
132   Возвращает PyItemObj
135 Вызывает PyErr_SetObject(PyExc_StopIteration, Py_None)
136 Возвращает nullptr
```

<a id="sym-316721"></a>

## InitializePyWrapperSet

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperSet.cpp, строка 140 · function

```
void InitializePyWrapperSet(PyGenUtil::FNativePythonModule & ModuleInfo)
```

AST · строки 140–150

```
142 Если (PyType_Ready(&PyWrapperSetType) == 0)
144   Объявляет — static FPyWrapperSetMetaData MetaData;
145   Вызывает FPyWrapperSetMetaData::SetMetaData(&PyWrapperSetType, &MetaData)
146   Вызывает ModuleInfo.AddType(&PyWrapperSetType)
149 Вызывает PyType_Ready(&PyWrapperSetIteratorType)
```

<a id="sym-316722"></a>

## FPyWrapperSet::New

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperSet.cpp, строка 152 · function

```
FPyWrapperSet * FPyWrapperSet::New(PyTypeObject * InType)
```

AST · строки 152–162

```
154 Объявляет — FPyWrapperSet* Self = (FPyWrapperSet*)FPyWrapperBase::New(InType);
155 Если (Self)
157   Операция — new(&Self->OwnerContext) FPyWrapperOwnerContext()
158   Операция — new(&Self->SetProp) PyUtil::FConstSetPropOnScope()
159   Записывает в Self->SetInstance значение nullptr
161 Возвращает Self
```

<a id="sym-316723"></a>

## FPyWrapperSet::Free

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperSet.cpp, строка 164 · function

```
void FPyWrapperSet::Free(FPyWrapperSet * InSelf)
```

AST · строки 164–171

```
166 Вызывает Deinit(InSelf)
168 Вызывает InSelf->OwnerContext.~FPyWrapperOwnerContext()
169 Вызывает InSelf->SetProp.~TPropOnScope()
170 Вызывает FPyWrapperBase::Free(InSelf)
```

<a id="sym-316724"></a>

## FPyWrapperSet::Init

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperSet.cpp, строка 173 · function

```
int FPyWrapperSet::Init(FPyWrapperSet * InSelf,const PyUtil::FPropertyDef & InElementDef)
```

AST · строки 173–213

```
175 Вызывает Deinit(InSelf)
177 Объявляет — const int BaseInit = FPyWrapperBase::Init(InSelf);
178 Если (BaseInit != 0)
180   Возвращает BaseInit
183 Объявляет — PyUtil::FPropOnScope SetElementProp = PyUtil::FPropOnScope::OwnedReference(PyUtil::CreateProperty(InElementDef, 1));
184 Если (!SetElementProp)
186   Вызывает PyUtil::SetPythonError(PyExc_Exception, InSelf, TEXT("Set element property was null during init"))
187   Возвращает -1
190 Объявляет — PyUtil::FSetPropOnScope SetProp = PyUtil::FSetPropOnScope::OwnedReference(new FSetProperty(FFieldVariant(), PyUtil::DefaultPythonPropertyName));
191 Записывает в SetProp->ElementProp значение SetElementProp.Release()
195 Объявляет — FArchive Ar;
196 Вызывает SetProp->LinkWithoutChangingOffset(Ar)
199 Объявляет — void* SetValue = FMemory::Malloc(SetProp->GetSize(), SetProp->GetMinAlignment());
200 Вызывает SetProp->InitializeValue(SetValue)
202 Записывает в InSelf->SetProp значение MoveTemp(SetProp)
203 Записывает в InSelf->SetInstance значение SetValue
205 Если (!InSelf->SetProp->ElementProp->HasAnyPropertyFlags(CPF_HasGetValueTypeHash))
207   Вызывает PyUtil::SetPythonError(PyExc_Exception, Py_TYPE(InSelf), *FString::Printf(TEXT("Set element type must be hashable: %s (%s)"), *InSelf->SetProp->ElementProp->GetName(), *InSelf->SetProp->ElementProp->GetClass()->GetName()))
208   Возвращает -1
211 Вызывает FPyWrapperSetFactory::Get().MapInstance(InSelf->SetInstance, InSelf)
212 Возвращает 0
```

<a id="sym-316725"></a>

## FPyWrapperSet::Init

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperSet.cpp, строка 215 · function

```
int FPyWrapperSet::Init(FPyWrapperSet * InSelf,const FPyWrapperOwnerContext & InOwnerContext,const FSetProperty * InProp,void * InValue,const EPyConversionMethod InConversionMethod)
```

AST · строки 215–294

```
217 Вызывает InOwnerContext.AssertValidConversionMethod(InConversionMethod)
219 Вызывает Deinit(InSelf)
221 Объявляет — const int BaseInit = FPyWrapperBase::Init(InSelf);
222 Если (BaseInit != 0)
224   Возвращает BaseInit
227 Вызывает check(InProp && InValue)
229 Объявляет — PyUtil::FConstSetPropOnScope PropToUse;
230 Объявляет — void* SetInstanceToUse = nullptr;
231 Выбор ветви — switch (InConversionMethod)
233   Ветка EPyConversionMethod::Copy
234   Ветка EPyConversionMethod::Steal
236     Объявляет — PyUtil::FPropOnScope SetElementProp = PyUtil::FPropOnScope::OwnedReference(PyUtil::CreateProperty(InProp->ElementProp));
237     Если (!SetElementProp)
239       Вызывает PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Failed to create element property from '%s' (%s)"), *InProp->ElementProp->GetName(), *InProp->ElementProp->GetClass()->GetName()))
240       Возвращает -1
243     Объявляет — PyUtil::FSetPropOnScope SetProp = PyUtil::FSetPropOnScope::OwnedReference(new FSetProperty(FFieldVariant(), PyUtil::DefaultPythonPropertyName));
244     Записывает в SetProp->ElementProp значение SetElementProp.Release()
248     Объявляет — FArchive Ar;
249     Вызывает SetProp->LinkWithoutChangingOffset(Ar)
252     Записывает в PropToUse значение MoveTemp(SetProp)
254     Записывает в SetInstanceToUse значение FMemory::Malloc(PropToUse->GetSize(), PropToUse->GetMinAlignment())
255     Вызывает PropToUse->InitializeValue(SetInstanceToUse)
256     Если (InConversionMethod == EPyConversionMethod::Steal)
258       Объявляет — FScriptSetHelper SelfScriptSetHelper(PropToUse, SetInstanceToUse);
259       Вызывает SelfScriptSetHelper.MoveAssign(InValue)
261     Иначе
263       Вызывает PropToUse->CopyCompleteValue(SetInstanceToUse, InValue)
266     Выходит из ближайшего цикла или switch — break;
268   Ветка EPyConversionMethod::Reference
270     Записывает в PropToUse значение PyUtil::FConstSetPropOnScope::ExternalReference(InProp)
271     Записывает в SetInstanceToUse значение InValue
273     Выходит из ближайшего цикла или switch — break;
275   Ветка default
276     Вызывает checkf(false, TEXT("Unknown EPyConversionMethod"))
277     Выходит из ближайшего цикла или switch — break;
280 Вызывает check(PropToUse && SetInstanceToUse)
282 Записывает в InSelf->OwnerContext значение InOwnerContext
283 Записывает в InSelf->SetProp значение MoveTemp(PropToUse)
284 Записывает в InSelf->SetInstance значение SetInstanceToUse
286 Если (!InSelf->SetProp->ElementProp->HasAnyPropertyFlags(CPF_HasGetValueTypeHash))
288   Вызывает PyUtil::SetPythonError(PyExc_Exception, Py_TYPE(InSelf), *FString::Printf(TEXT("Set element type must be hashable: %s (%s)"), *InSelf->SetProp->ElementProp->GetName(), *InSelf->SetProp->ElementProp->GetClass()->GetName()))
289   Возвращает -1
292 Вызывает FPyWrapperSetFactory::Get().MapInstance(InSelf->SetInstance, InSelf)
293 Возвращает 0
```

<a id="sym-316726"></a>

## FPyWrapperSet::Deinit

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperSet.cpp, строка 296 · function

```
void FPyWrapperSet::Deinit(FPyWrapperSet * InSelf)
```

AST · строки 296–317

```
298 Если (InSelf->SetInstance)
300   Вызывает FPyWrapperSetFactory::Get().UnmapInstance(InSelf->SetInstance, Py_TYPE(InSelf))
303 Если (InSelf->OwnerContext.HasOwner())
305   Вызывает InSelf->OwnerContext.Reset()
307 Иначе
307   Если (InSelf->SetInstance)
309     Если (InSelf->SetProp)
311       Вызывает InSelf->SetProp->DestroyValue(InSelf->SetInstance)
313     Вызывает FMemory::Free(InSelf->SetInstance)
315 Вызывает InSelf->SetProp.Reset()
316 Записывает в InSelf->SetInstance значение nullptr
```

<a id="sym-316727"></a>

## FPyWrapperSet::ValidateInternalState

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperSet.cpp, строка 319 · function

```
bool FPyWrapperSet::ValidateInternalState(FPyWrapperSet * InSelf)
```

AST · строки 319–334

```
321 Если (!InSelf->SetProp)
323   Вызывает PyUtil::SetPythonError(PyExc_Exception, Py_TYPE(InSelf), TEXT("Internal Error - SetProp is null!"))
324   Возвращает false
327 Если (!InSelf->SetInstance)
329   Вызывает PyUtil::SetPythonError(PyExc_Exception, Py_TYPE(InSelf), TEXT("Internal Error - SetInstance is null!"))
330   Возвращает false
333 Возвращает true
```

<a id="sym-316728"></a>

## FPyWrapperSet::CastPyObject

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperSet.cpp, строка 336 · function

```
FPyWrapperSet * FPyWrapperSet::CastPyObject(PyObject * InPyObject,FPyConversionResult * OutCastResult)
```

AST · строки 336–349

```
338 Вызывает SetOptionalPyConversionResult(FPyConversionResult::Failure(), OutCastResult)
340 Если (PyObject_IsInstance(InPyObject, (PyObject*)&PyWrapperSetType) == 1)
342   Вызывает SetOptionalPyConversionResult(FPyConversionResult::Success(), OutCastResult)
344   Вызывает Py_INCREF(InPyObject)
345   Возвращает (FPyWrapperSet*)InPyObject
348 Возвращает nullptr
```

<a id="sym-316729"></a>

## FPyWrapperSet::CastPyObject

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperSet.cpp, строка 351 · function

```
FPyWrapperSet * FPyWrapperSet::CastPyObject(PyObject * InPyObject,PyTypeObject * InType,const PyUtil::FPropertyDef & InElementDef,FPyConversionResult * OutCastResult)
```

AST · строки 351–449

```
353 Вызывает SetOptionalPyConversionResult(FPyConversionResult::Failure(), OutCastResult)
355 Если (PyObject_IsInstance(InPyObject, (PyObject*)InType) == 1 && (InType == &PyWrapperSetType || PyObject_IsInstance(InPyObject, (PyObject*)&PyWrapperSetType) == 1))
357   Объявляет — FPyWrapperSet* Self = (FPyWrapperSet*)InPyObject;
359   Если (!ValidateInternalState(Self))
361     Возвращает nullptr
364   Объявляет — const PyUtil::FPropertyDef SelfElementPropDef = Self->SetProp->ElementProp;
365   Если (SelfElementPropDef == InElementDef)
367     Вызывает SetOptionalPyConversionResult(FPyConversionResult::Success(), OutCastResult)
369     Вызывает Py_INCREF(Self)
370     Возвращает Self
373   Объявляет — FPyWrapperSetPtr NewSet = FPyWrapperSetPtr::StealReference(FPyWrapperSet::New(InType));
374   Если (FPyWrapperSet::Init(NewSet, InElementDef) != 0)
376     Возвращает nullptr
381   Объявляет — FScriptSetHelper SelfScriptSetHelper(Self->SetProp, Self->SetInstance);
382   Объявляет — FScriptSetHelper NewScriptSetHelper(NewSet->SetProp, NewSet->SetInstance);
384   Объявляет — FString ExportedEntry;
385   Цикл — for (FScriptSetHelper::FIterator It(SelfScriptSetHelper); It; ++It)
387     Вызывает ExportedEntry.Reset()
388     Если (!SelfScriptSetHelper.GetElementProperty()->ExportText_Direct(ExportedEntry, SelfScriptSetHelper.GetElementPtr(It), SelfScriptSetHelper.GetElementPtr(It), nullptr, PPF_None))
390       Вызывает PyUtil::SetPythonError(PyExc_Exception, Self, *FString::Printf(TEXT("Failed to export text for element property '%s' (%s) at index %d"), *SelfScriptSetHelper.GetElementProperty()->GetName(), *SelfScriptSetHelper.GetElementProperty()->GetClass()->GetName(), It.GetLogicalIndex()))
391       Возвращает nullptr
394     Объявляет — const int32 NewElementIndex = NewScriptSetHelper.AddDefaultValue_Invalid_NeedsRehash();
395     Если (!NewScriptSetHelper.GetElementProperty()->ImportText_Direct(*ExportedEntry, NewScriptSetHelper.GetElementPtr(NewElementIndex), nullptr, PPF_None))
397       Вызывает PyUtil::SetPythonError(PyExc_Exception, Self, *FString::Printf(TEXT("Failed to import text '%s' element for property '%s' (%s) at index %d"), *ExportedEntry, *NewScriptSetHelper.GetElementProperty()->GetName(), *NewScriptSetHelper.GetElementProperty()->GetClass()->GetName(), NewElementIndex))
398       Возвращает nullptr
402   Вызывает NewScriptSetHelper.Rehash()
405   Вызывает SetOptionalPyConversionResult(FPyConversionResult::SuccessWithCoercion(), OutCastResult)
406   Возвращает NewSet.Release()
410 Если (!PyUtil::IsMappingType(InPyObject))
412   Объявляет — const Py_ssize_t SequenceLen = PyObject_Length(InPyObject);
413   Если (SequenceLen != -1)
415     Объявляет — FPyObjectPtr PyObjIter = FPyObjectPtr::StealReference(PyObject_GetIter(InPyObject));
416     Если (PyObjIter)
418       Объявляет — FPyWrapperSetPtr NewSet = FPyWrapperSetPtr::StealReference(FPyWrapperSet::New(InType));
419       Если (FPyWrapperSet::Init(NewSet, InElementDef) != 0)
421         Возвращает nullptr
424       Объявляет — FScriptSetHelper NewScriptSetHelper(NewSet->SetProp, NewSet->SetInstance);
425       Цикл — for (Py_ssize_t SequenceIndex = 0; SequenceIndex < SequenceLen; ++SequenceIndex)
427         Объявляет — FPyObjectPtr SequenceItem = FPyObjectPtr::StealReference(PyIter_Next(PyObjIter));
428         Если (!SequenceItem)
430           Возвращает nullptr
433         Объявляет — const int32 NewElementIndex = NewScriptSetHelper.AddDefaultValue_Invalid_NeedsRehash();
434         Если (!PyConversion::NativizeProperty(SequenceItem, NewScriptSetHelper.GetElementProperty(), NewScriptSetHelper.GetElementPtr(NewElementIndex)))
436           Возвращает nullptr
440       Вызывает NewScriptSetHelper.Rehash()
442       Вызывает SetOptionalPyConversionResult(FPyConversionResult::SuccessWithCoercion(), OutCastResult)
443       Возвращает NewSet.Release()
448 Возвращает nullptr
```

<a id="sym-316730"></a>

## FPyWrapperSet::Len

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperSet.cpp, строка 451 · function

```
Py_ssize_t FPyWrapperSet::Len(FPyWrapperSet * InSelf)
```

AST · строки 451–460

```
453 Если (!ValidateInternalState(InSelf))
455   Возвращает -1
458 Объявляет — FScriptSetHelper SelfScriptSetHelper(InSelf->SetProp, InSelf->SetInstance);
459 Возвращает SelfScriptSetHelper.Num()
```

<a id="sym-316731"></a>

## FPyWrapperSet::Contains

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperSet.cpp, строка 462 · function

```
int FPyWrapperSet::Contains(FPyWrapperSet * InSelf,PyObject * InValue)
```

AST · строки 462–482

```
464 Если (!ValidateInternalState(InSelf))
466   Возвращает -1
469 Объявляет — PyUtil::FSetElementOnScope ContainerEntryValue(InSelf->SetProp);
470 Если (!ContainerEntryValue.IsValid())
472   Возвращает -1
475 Если (!ContainerEntryValue.SetValue(InValue, *PyUtil::GetErrorContext(InSelf)))
477   Возвращает -1
480 Объявляет — FScriptSetHelper SelfScriptSetHelper(InSelf->SetProp, InSelf->SetInstance);
481 Возвращает SelfScriptSetHelper.FindElementIndexFromHash(ContainerEntryValue.GetValue()) != INDEX_NONE
```

<a id="sym-316732"></a>

## FPyWrapperSet::Add

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperSet.cpp, строка 484 · function

```
int FPyWrapperSet::Add(FPyWrapperSet * InSelf,PyObject * InValue)
```

AST · строки 484–506

```
486 Если (!ValidateInternalState(InSelf))
488   Возвращает -1
491 Объявляет — PyUtil::FSetElementOnScope ContainerEntryValue(InSelf->SetProp);
492 Если (!ContainerEntryValue.IsValid())
494   Возвращает -1
497 Если (!ContainerEntryValue.SetValue(InValue, *PyUtil::GetErrorContext(InSelf)))
499   Возвращает -1
502 Объявляет — FScriptSetHelper SelfScriptSetHelper(InSelf->SetProp, InSelf->SetInstance);
503 Вызывает SelfScriptSetHelper.AddElement(ContainerEntryValue.GetValue())
505 Возвращает 0
```

<a id="sym-316733"></a>

## FPyWrapperSet::Discard

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperSet.cpp, строка 508 · function

```
int FPyWrapperSet::Discard(FPyWrapperSet * InSelf,PyObject * InValue)
```

AST · строки 508–530

```
510 Если (!ValidateInternalState(InSelf))
512   Возвращает -1
515 Объявляет — PyUtil::FSetElementOnScope ContainerEntryValue(InSelf->SetProp);
516 Если (!ContainerEntryValue.IsValid())
518   Возвращает -1
521 Если (!ContainerEntryValue.SetValue(InValue, *PyUtil::GetErrorContext(InSelf)))
523   Возвращает -1
526 Объявляет — FScriptSetHelper SelfScriptSetHelper(InSelf->SetProp, InSelf->SetInstance);
527 Объявляет — const bool bWasRemoved = SelfScriptSetHelper.RemoveElement(ContainerEntryValue.GetValue());
529 Возвращает bWasRemoved ? 1 : 0
```

<a id="sym-316734"></a>

## FPyWrapperSet::Remove

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperSet.cpp, строка 532 · function

```
int FPyWrapperSet::Remove(FPyWrapperSet * InSelf,PyObject * InValue)
```

AST · строки 532–547

```
534 Объявляет — const int DiscardResult = Discard(InSelf, InValue);
535 Если (DiscardResult == -1)
537   Возвращает -1
540 Если (DiscardResult == 0)
542   Вызывает PyUtil::SetPythonError(PyExc_KeyError, InSelf, TEXT("The given value was not found in the set"))
543   Возвращает -1
546 Возвращает 0
```

<a id="sym-316735"></a>

## FPyWrapperSet::Pop

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperSet.cpp, строка 549 · function

```
PyObject * FPyWrapperSet::Pop(FPyWrapperSet * InSelf)
```

AST · строки 549–574

```
551 Если (!ValidateInternalState(InSelf))
553   Возвращает nullptr
556 Объявляет — FScriptSetHelper SelfScriptSetHelper(InSelf->SetProp, InSelf->SetInstance);
557 Объявляет — const FScriptSetHelper::FIterator It(SelfScriptSetHelper);
558 Если (It)
560   Объявляет — PyObject* PyReturnValue = nullptr;
561   Если (!PyConversion::PythonizeProperty(SelfScriptSetHelper.GetElementProperty(), SelfScriptSetHelper.GetElementPtr(It), PyReturnValue))
563     Вызывает PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Failed to convert element property '%s' (%s) at index 0"), *SelfScriptSetHelper.GetElementProperty()->GetName(), *SelfScriptSetHelper.GetElementProperty()->GetClass()->GetName()))
564     Возвращает nullptr
567   Вызывает SelfScriptSetHelper.RemoveAt(It.GetInternalIndex())
569   Возвращает PyReturnValue
572 Вызывает PyUtil::SetPythonError(PyExc_KeyError, InSelf, TEXT("Cannot pop from an empty set"))
573 Возвращает nullptr
```

<a id="sym-316736"></a>

## FPyWrapperSet::Clear

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperSet.cpp, строка 576 · function

```
int FPyWrapperSet::Clear(FPyWrapperSet * InSelf)
```

AST · строки 576–587

```
578 Если (!ValidateInternalState(InSelf))
580   Возвращает -1
583 Объявляет — FScriptSetHelper SelfScriptSetHelper(InSelf->SetProp, InSelf->SetInstance);
584 Вызывает SelfScriptSetHelper.EmptyElements()
586 Возвращает 0
```

<a id="sym-316737"></a>

## FPyWrapperSet::Difference

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperSet.cpp, строка 589 · function

```
FPyWrapperSet * FPyWrapperSet::Difference(FPyWrapperSet * InSelf,PyObject * InOthers)
```

AST · строки 589–603

```
591 Если (!ValidateInternalState(InSelf))
593   Возвращает nullptr
596 Объявляет — FPyWrapperSetPtr NewSet = FPyWrapperSetPtr::StealReference(FPyWrapperSetFactory::Get().CreateInstance(InSelf->SetInstance, InSelf->SetProp, FPyWrapperOwnerContext(), EPyConversionMethod::Copy));
597 Если (DifferenceUpdate(NewSet, InOthers) != 0)
599   Возвращает nullptr
602 Возвращает NewSet.Release()
```

<a id="sym-316738"></a>

## FPyWrapperSet::DifferenceUpdate

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperSet.cpp, строка 605 · function

```
int FPyWrapperSet::DifferenceUpdate(FPyWrapperSet * InSelf,PyObject * InOthers)
```

AST · строки 605–657

```
607 Если (!ValidateInternalState(InSelf))
609   Возвращает -1
612 Объявляет — const PyUtil::FPropertyDef SelfElementDef = InSelf->SetProp->ElementProp;
613 Объявляет — FScriptSetHelper SelfScriptSetHelper(InSelf->SetProp, InSelf->SetInstance);
615 Объявляет — auto ProcessOtherObject = [&InSelf, &SelfScriptSetHelper, &SelfElementDef](PyObject* InOtherObj, const int32 InObjIndex) { FPyWrapperSetPtr Other = FPyWrapperSetPtr::StealReference(FPyWrapperSet::CastPyObject(InOtherObj, &PyWrapperSetType, SelfElementDef)); if (!Other) { PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Cannot convert argument %d (%s) to '%s'"), InObjIndex, *PyUtil::GetFriendlyTypename(InOtherObj), *PyUtil::GetFriendlyTypename(InSelf))); return false; } const FScriptSetHelper OtherScriptSetHelper(Other->SetProp, Other->SetInstance); for (FScriptSetHelper::FIterator It(OtherScriptSetHelper); It; ++It) { const void* OtherElementPtr = OtherScriptSetHelper.GetElementPtr(It); SelfScriptSetHelper.RemoveElement(OtherElementPtr); } return true; };
634 Если (PyTuple_Check(InOthers))
637   Объявляет — const Py_ssize_t TupleLen = PyTuple_Size(InOthers);
638   Цикл — for (Py_ssize_t TupleIndex = 0; TupleIndex < TupleLen; ++TupleIndex)
640     Объявляет — PyObject* OtherObj = PyTuple_GetItem(InOthers, TupleIndex);
641     Если (!ProcessOtherObject(OtherObj, TupleIndex))
643       Возвращает -1
647 Иначе
650   Если (!ProcessOtherObject(InOthers, 0))
652     Возвращает -1
656 Возвращает 0
```

<a id="sym-316739"></a>

## FPyWrapperSet::DifferenceUpdate::__anon0284442e0102

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperSet.cpp, строка 616 · function

```
FPyWrapperSet::DifferenceUpdate::__anon0284442e0102(PyObject* InOtherObj, const int32 InObjIndex)
```

Лямбда AST · строки 616–632

```
615 Захват лямбды — [&InSelf, &SelfScriptSetHelper, &SelfElementDef]
617 Объявляет — FPyWrapperSetPtr Other = FPyWrapperSetPtr::StealReference(FPyWrapperSet::CastPyObject(InOtherObj, &PyWrapperSetType, SelfElementDef));
618 Если (!Other)
620   Вызывает PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Cannot convert argument %d (%s) to '%s'"), InObjIndex, *PyUtil::GetFriendlyTypename(InOtherObj), *PyUtil::GetFriendlyTypename(InSelf)))
621   Возвращает false
624 Объявляет — const FScriptSetHelper OtherScriptSetHelper(Other->SetProp, Other->SetInstance);
625 Цикл — for (FScriptSetHelper::FIterator It(OtherScriptSetHelper); It; ++It)
627   Объявляет — const void* OtherElementPtr = OtherScriptSetHelper.GetElementPtr(It);
628   Вызывает SelfScriptSetHelper.RemoveElement(OtherElementPtr)
631 Возвращает true
```

<a id="sym-316740"></a>

## FPyWrapperSet::Intersection

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperSet.cpp, строка 659 · function

```
FPyWrapperSet * FPyWrapperSet::Intersection(FPyWrapperSet * InSelf,PyObject * InOthers)
```

AST · строки 659–673

```
661 Если (!ValidateInternalState(InSelf))
663   Возвращает nullptr
666 Объявляет — FPyWrapperSetPtr NewSet = FPyWrapperSetPtr::StealReference(FPyWrapperSetFactory::Get().CreateInstance(InSelf->SetInstance, InSelf->SetProp, FPyWrapperOwnerContext(), EPyConversionMethod::Copy));
667 Если (IntersectionUpdate(NewSet, InOthers) != 0)
669   Возвращает nullptr
672 Возвращает NewSet.Release()
```

<a id="sym-316741"></a>

## FPyWrapperSet::IntersectionUpdate

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperSet.cpp, строка 675 · function

```
int FPyWrapperSet::IntersectionUpdate(FPyWrapperSet * InSelf,PyObject * InOthers)
```

AST · строки 675–741

```
677 Если (!ValidateInternalState(InSelf))
679   Возвращает -1
682 Объявляет — const PyUtil::FPropertyDef SelfElementDef = InSelf->SetProp->ElementProp;
683 Объявляет — FScriptSetHelper SelfScriptSetHelper(InSelf->SetProp, InSelf->SetInstance);
685 Объявляет — auto ProcessOtherObject = [&InSelf, &SelfScriptSetHelper, &SelfElementDef](PyObject* InOtherObj, const int32 InObjIndex) { FPyWrapperSetPtr Other = FPyWrapperSetPtr::StealReference(FPyWrapperSet::CastPyObject(InOtherObj, &PyWrapperSetType, SelfElementDef)); if (!Other) { PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Cannot convert argument %d (%s) to '%s'"), InObjIndex, *PyUtil::GetFriendlyTypename(InOtherObj), *PyUtil::GetFriendlyTypename(InSelf))); return false; } FScriptSetHelper OtherScriptSetHelper(Other->SetProp, Other->SetInstance); // We iterate in reverse, as when TSet is TCompactSet (see UE_USE_COMPACT_SET_AS_DEFAULT), // it will perform a RemoveSwap, vs TSparseSet which will leave holes until compaction // Reverse iteration works correctly for both implementations, whereas forward iteration // fails for TCompactSet, as it will skip over the element swapped from the end of the set const int32 SelfSparseCount = SelfScriptSetHelper.GetMaxIndex(); for (int32 SelfSparseIndex = SelfSparseCount - 1; SelfSparseIndex >= 0; --SelfSparseIndex) { if (!SelfScriptSetHelper.IsValidIndex(SelfSparseIndex)) { continue; } const void* SelfElementPtr = SelfScriptSetHelper.GetElementPtr(SelfSparseIndex); if (OtherScriptSetHelper.FindElementIndexFromHash(SelfElementPtr) == INDEX_NONE) { SelfScriptSetHelper.RemoveAt(SelfSparseIndex); } } return true; };
718 Если (PyTuple_Check(InOthers))
721   Объявляет — const Py_ssize_t TupleLen = PyTuple_Size(InOthers);
722   Цикл — for (Py_ssize_t TupleIndex = 0; TupleIndex < TupleLen; ++TupleIndex)
724     Объявляет — PyObject* OtherObj = PyTuple_GetItem(InOthers, TupleIndex);
725     Если (!ProcessOtherObject(OtherObj, TupleIndex))
727       Возвращает -1
731 Иначе
734   Если (!ProcessOtherObject(InOthers, 0))
736     Возвращает -1
740 Возвращает 0
```

<a id="sym-316742"></a>

## FPyWrapperSet::IntersectionUpdate::__anon0284442e0202

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperSet.cpp, строка 686 · function

```
FPyWrapperSet::IntersectionUpdate::__anon0284442e0202(PyObject* InOtherObj, const int32 InObjIndex)
```

Лямбда AST · строки 686–716

```
685 Захват лямбды — [&InSelf, &SelfScriptSetHelper, &SelfElementDef]
687 Объявляет — FPyWrapperSetPtr Other = FPyWrapperSetPtr::StealReference(FPyWrapperSet::CastPyObject(InOtherObj, &PyWrapperSetType, SelfElementDef));
688 Если (!Other)
690   Вызывает PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Cannot convert argument %d (%s) to '%s'"), InObjIndex, *PyUtil::GetFriendlyTypename(InOtherObj), *PyUtil::GetFriendlyTypename(InSelf)))
691   Возвращает false
694 Объявляет — FScriptSetHelper OtherScriptSetHelper(Other->SetProp, Other->SetInstance);
700 Объявляет — const int32 SelfSparseCount = SelfScriptSetHelper.GetMaxIndex();
701 Цикл — for (int32 SelfSparseIndex = SelfSparseCount - 1; SelfSparseIndex >= 0; --SelfSparseIndex)
703   Если (!SelfScriptSetHelper.IsValidIndex(SelfSparseIndex))
705     Переходит к следующей итерации — continue;
708   Объявляет — const void* SelfElementPtr = SelfScriptSetHelper.GetElementPtr(SelfSparseIndex);
709   Если (OtherScriptSetHelper.FindElementIndexFromHash(SelfElementPtr) == INDEX_NONE)
711     Вызывает SelfScriptSetHelper.RemoveAt(SelfSparseIndex)
715 Возвращает true
```

<a id="sym-316743"></a>

## FPyWrapperSet::SymmetricDifference

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperSet.cpp, строка 743 · function

```
FPyWrapperSet * FPyWrapperSet::SymmetricDifference(FPyWrapperSet * InSelf,PyObject * InOther)
```

AST · строки 743–757

```
745 Если (!ValidateInternalState(InSelf))
747   Возвращает nullptr
750 Объявляет — FPyWrapperSetPtr NewSet = FPyWrapperSetPtr::StealReference(FPyWrapperSetFactory::Get().CreateInstance(InSelf->SetInstance, InSelf->SetProp, FPyWrapperOwnerContext(), EPyConversionMethod::Copy));
751 Если (SymmetricDifferenceUpdate(NewSet, InOther) != 0)
753   Возвращает nullptr
756 Возвращает NewSet.Release()
```

<a id="sym-316744"></a>

## FPyWrapperSet::SymmetricDifferenceUpdate

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperSet.cpp, строка 759 · function

```
int FPyWrapperSet::SymmetricDifferenceUpdate(FPyWrapperSet * InSelf,PyObject * InOther)
```

AST · строки 759–793

```
761 Если (!ValidateInternalState(InSelf))
763   Возвращает -1
766 Объявляет — const PyUtil::FPropertyDef SelfElementDef = InSelf->SetProp->ElementProp;
767 Объявляет — FScriptSetHelper SelfScriptSetHelper(InSelf->SetProp, InSelf->SetInstance);
769 Объявляет — FPyWrapperSetPtr Other = FPyWrapperSetPtr::StealReference(FPyWrapperSet::CastPyObject(InOther, &PyWrapperSetType, SelfElementDef));
770 Если (!Other)
772   Вызывает PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Cannot convert argument (%s) to '%s'"), *PyUtil::GetFriendlyTypename(InOther), *PyUtil::GetFriendlyTypename(InSelf)))
773   Возвращает -1
776 Объявляет — const FScriptSetHelper OtherScriptSetHelper(Other->SetProp, Other->SetInstance);
779 Цикл — for (FScriptSetHelper::FIterator It(OtherScriptSetHelper); It; ++It)
781   Объявляет — const void* OtherElementPtr = OtherScriptSetHelper.GetElementPtr(It);
782   Если (SelfScriptSetHelper.FindElementIndexFromHash(OtherElementPtr) == INDEX_NONE)
784     Вызывает SelfScriptSetHelper.AddElement(OtherElementPtr)
786   Иначе
788     Вызывает SelfScriptSetHelper.RemoveElement(OtherElementPtr)
792 Возвращает 0
```

<a id="sym-316745"></a>

## FPyWrapperSet::Union

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperSet.cpp, строка 795 · function

```
FPyWrapperSet * FPyWrapperSet::Union(FPyWrapperSet * InSelf,PyObject * InOthers)
```

AST · строки 795–809

```
797 Если (!ValidateInternalState(InSelf))
799   Возвращает nullptr
802 Объявляет — FPyWrapperSetPtr NewSet = FPyWrapperSetPtr::StealReference(FPyWrapperSetFactory::Get().CreateInstance(InSelf->SetInstance, InSelf->SetProp, FPyWrapperOwnerContext(), EPyConversionMethod::Copy));
803 Если (Update(NewSet, InOthers) != 0)
805   Возвращает nullptr
808 Возвращает NewSet.Release()
```

<a id="sym-316746"></a>

## FPyWrapperSet::Update

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperSet.cpp, строка 811 · function

```
int FPyWrapperSet::Update(FPyWrapperSet * InSelf,PyObject * InOthers)
```

AST · строки 811–863

```
813 Если (!ValidateInternalState(InSelf))
815   Возвращает -1
818 Объявляет — const PyUtil::FPropertyDef SelfElementDef = InSelf->SetProp->ElementProp;
819 Объявляет — FScriptSetHelper SelfScriptSetHelper(InSelf->SetProp, InSelf->SetInstance);
821 Объявляет — auto ProcessOtherObject = [&InSelf, &SelfScriptSetHelper, &SelfElementDef](PyObject* InOtherObj, const int32 InObjIndex) { FPyWrapperSetPtr Other = FPyWrapperSetPtr::StealReference(FPyWrapperSet::CastPyObject(InOtherObj, &PyWrapperSetType, SelfElementDef)); if (!Other) { PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Cannot convert argument %d (%s) to '%s'"), InObjIndex, *PyUtil::GetFriendlyTypename(InOtherObj), *PyUtil::GetFriendlyTypename(InSelf))); return false; } const FScriptSetHelper OtherScriptSetHelper(Other->SetProp, Other->SetInstance); for (FScriptSetHelper::FIterator It(OtherScriptSetHelper); It; ++It) { const void* OtherElementPtr = OtherScriptSetHelper.GetElementPtr(It); SelfScriptSetHelper.AddElement(OtherElementPtr); } return true; };
840 Если (PyTuple_Check(InOthers))
843   Объявляет — const Py_ssize_t TupleLen = PyTuple_Size(InOthers);
844   Цикл — for (Py_ssize_t TupleIndex = 0; TupleIndex < TupleLen; ++TupleIndex)
846     Объявляет — PyObject* OtherObj = PyTuple_GetItem(InOthers, TupleIndex);
847     Если (!ProcessOtherObject(OtherObj, TupleIndex))
849       Возвращает -1
853 Иначе
856   Если (!ProcessOtherObject(InOthers, 0))
858     Возвращает -1
862 Возвращает 0
```

<a id="sym-316747"></a>

## FPyWrapperSet::Update::__anon0284442e0302

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperSet.cpp, строка 822 · function

```
FPyWrapperSet::Update::__anon0284442e0302(PyObject* InOtherObj, const int32 InObjIndex)
```

Лямбда AST · строки 822–838

```
821 Захват лямбды — [&InSelf, &SelfScriptSetHelper, &SelfElementDef]
823 Объявляет — FPyWrapperSetPtr Other = FPyWrapperSetPtr::StealReference(FPyWrapperSet::CastPyObject(InOtherObj, &PyWrapperSetType, SelfElementDef));
824 Если (!Other)
826   Вызывает PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Cannot convert argument %d (%s) to '%s'"), InObjIndex, *PyUtil::GetFriendlyTypename(InOtherObj), *PyUtil::GetFriendlyTypename(InSelf)))
827   Возвращает false
830 Объявляет — const FScriptSetHelper OtherScriptSetHelper(Other->SetProp, Other->SetInstance);
831 Цикл — for (FScriptSetHelper::FIterator It(OtherScriptSetHelper); It; ++It)
833   Объявляет — const void* OtherElementPtr = OtherScriptSetHelper.GetElementPtr(It);
834   Вызывает SelfScriptSetHelper.AddElement(OtherElementPtr)
837 Возвращает true
```

<a id="sym-316748"></a>

## FPyWrapperSet::IsDisjoint

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperSet.cpp, строка 865 · function

```
int FPyWrapperSet::IsDisjoint(FPyWrapperSet * InSelf,PyObject * InOther)
```

AST · строки 865–885

```
867 Если (!ValidateInternalState(InSelf))
869   Возвращает -1
872 Объявляет — FPyWrapperSetPtr IntersectionSet = FPyWrapperSetPtr::StealReference(FPyWrapperSet::Intersection(InSelf, InOther));
873 Если (!IntersectionSet)
875   Возвращает -1
878 Объявляет — FScriptSetHelper IntersectionScriptSetHelper(IntersectionSet->SetProp, IntersectionSet->SetInstance);
879 Если (IntersectionScriptSetHelper.Num() == 0)
881   Возвращает 1
884 Возвращает 0
```

<a id="sym-316749"></a>

## FPyWrapperSet::IsSubset

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperSet.cpp, строка 887 · function

```
int FPyWrapperSet::IsSubset(FPyWrapperSet * InSelf,PyObject * InOther)
```

AST · строки 887–915

```
889 Если (!ValidateInternalState(InSelf))
891   Возвращает -1
894 Объявляет — const PyUtil::FPropertyDef SelfElementDef = InSelf->SetProp->ElementProp;
895 Объявляет — FPyWrapperSetPtr Other = FPyWrapperSetPtr::StealReference(FPyWrapperSet::CastPyObject(InOther, &PyWrapperSetType, SelfElementDef));
896 Если (!Other)
898   Вызывает PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Cannot convert argument (%s) to '%s'"), *PyUtil::GetFriendlyTypename(InOther), *PyUtil::GetFriendlyTypename(InSelf)))
899   Возвращает -1
902 Объявляет — const FScriptSetHelper SelfScriptSetHelper(InSelf->SetProp, InSelf->SetInstance);
903 Объявляет — const FScriptSetHelper OtherScriptSetHelper(Other->SetProp, Other->SetInstance);
905 Цикл — for (FScriptSetHelper::FIterator It(SelfScriptSetHelper); It; ++It)
907   Объявляет — const void* SelfElementPtr = SelfScriptSetHelper.GetElementPtr(It);
908   Если (OtherScriptSetHelper.FindElementIndexFromHash(SelfElementPtr) == INDEX_NONE)
910     Возвращает 0
914 Возвращает 1
```

<a id="sym-316750"></a>

## FPyWrapperSet::IsSuperset

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperSet.cpp, строка 917 · function

```
int FPyWrapperSet::IsSuperset(FPyWrapperSet * InSelf,PyObject * InOther)
```

AST · строки 917–945

```
919 Если (!ValidateInternalState(InSelf))
921   Возвращает -1
924 Объявляет — const PyUtil::FPropertyDef SelfElementDef = InSelf->SetProp->ElementProp;
925 Объявляет — FPyWrapperSetPtr Other = FPyWrapperSetPtr::StealReference(FPyWrapperSet::CastPyObject(InOther, &PyWrapperSetType, SelfElementDef));
926 Если (!Other)
928   Вызывает PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Cannot convert argument (%s) to '%s'"), *PyUtil::GetFriendlyTypename(InOther), *PyUtil::GetFriendlyTypename(InSelf)))
929   Возвращает -1
932 Объявляет — const FScriptSetHelper SelfScriptSetHelper(InSelf->SetProp, InSelf->SetInstance);
933 Объявляет — const FScriptSetHelper OtherScriptSetHelper(Other->SetProp, Other->SetInstance);
935 Цикл — for (FScriptSetHelper::FIterator It(OtherScriptSetHelper); It; ++It)
937   Объявляет — const void* OtherElementPtr = OtherScriptSetHelper.GetElementPtr(It);
938   Если (SelfScriptSetHelper.FindElementIndexFromHash(OtherElementPtr) == INDEX_NONE)
940     Возвращает 0
944 Возвращает 1
```

<a id="sym-316751"></a>

## InitializePyWrapperSetType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperSet.cpp, строка 947 · function

```
PyTypeObject InitializePyWrapperSetType()
```

AST с фрагментами · строки 947–1489

```
949 Операция — struct FFuncs { static PyObject* New(PyTypeObject* InType, PyObject* InArgs, PyObject* InKwds) { return (PyObject*)FPyWrapperSet::New(InType); } static void Dealloc(FPyWrapperSet* InSelf) { FPyWrapperSet::Free(InSelf); } static int Init(FPyWrapperSet* InSelf, PyObject* InArgs, PyObject* InKwds) { PyObject* PyTypeObj = nullptr; static const char *ArgsKwdList[] = { "type", nullptr }; if (!PyArg_ParseTupleAndKeywords(InArgs, InKwds, "O:call", (char**)ArgsKwdList, &PyTypeObj)) { return -1; } PyUtil::FPropertyDef SetElementDef; const int ValidateTypeResult = PyUtil::ValidateContainerTypeParam(PyTypeObj, SetElementDef, "type", *PyUtil::GetErrorContext(Py_TYPE(InSelf))); if (ValidateTypeResult != 0) { return ValidateTypeResult; } return FPyWrapperSet::Init(InSelf, SetElementDef); } static PyObject* Str(FPyWrapperSet* InSelf) { if (!FPyWrapperSet::ValidateInternalState(InSelf)) { return nullptr; } const FScriptSetHelper SelfScriptSetHelper(InSelf->SetProp, InSelf->SetInstance); FString ExportedSet; for (FScriptSetHelper::FIterator It(SelfScriptSetHelper); It; ++It) { if (It.GetLogicalIndex() > 0) { ExportedSet += TEXT(", "); } ExportedSet += PyUtil::GetFriendlyPropertyValue(SelfScriptSetHelper.GetElementProperty(), SelfScriptSetHelper.GetElementPtr(It), PPF_Delimited | PPF_IncludeTransient); } return PyUnicode_FromFormat("set([%s])", TCHAR_TO_UTF8(*ExportedSet)); } static PyObject* RichCmp(FPyWrapperSet* InSelf, PyObject* InOther, int InOp) { if (!FPyWrapperSet::ValidateInternalState(InSelf)) { return nullptr; } const PyUtil::FPropertyDef SelfElementDef = InSelf->SetProp->ElementProp; FPyWrapperSetPtr Other = FPyWrapperSetPtr::StealReference(FPyWrapperSet::CastPyObject(InOther, &PyWrapperSetType, SelfElementDef)); if (!Other) { Py_INCREF(Py_NotImplemented); return Py_NotImplemented; } if (InOp != Py_EQ && InOp != Py_NE) { PyUtil::SetPythonError(PyExc_TypeError, InSelf, TEXT("Only == and != comparison is supported")); return nullptr; } const bool bIsIdentical = InSelf->SetProp->Identical(InSelf->SetInstance, Other->SetInstance, PPF_None); return PyBool_FromLong(InOp == Py_EQ ? bIsIdentical : !bIsIdentical); } static PyUtil::FPyHashType Hash(FPyWrapperSet* InSelf) { if (!FPyWrapperSet::ValidateInternalState(InSelf)) { return -1; } if (InSelf->SetProp->HasAnyPropertyFlags(CPF_HasGetValueTypeHash)) { const uint32 SetHash = InSelf->SetProp->GetValueTypeHash(InSelf->SetInstance); return (PyUtil::FPyHashType)(SetHash != -1 ? SetHash : 0); } PyUtil::SetPythonError(PyExc_Exception, InSelf, TEXT("Type cannot be hashed")); return -1; } static PyObject* GetIter(FPyWrapperSet* InSelf) { typedef TPyPtr<FPyWrapperSetIterator> FPyWrapperSetIteratorPtr; if (!FPyWrapperSet::ValidateInternalState(InSelf)) { return nullptr; } FPyWrapperSetIteratorPtr NewIter = FPyWrapperSetIteratorPtr::StealReference(FPyWrapperSetIterator::New(&PyWrapperSetIteratorType)); if (FPyWrapperSetIterator::Init(NewIter, InSelf) != 0) { return nullptr; } return (PyObject*)NewIter.Release(); } }
1063 Операция — struct FNumberFuncs { static PyObject* Sub(PyObject* InLHS, PyObject* InRHS) { FPyWrapperSetPtr LHS = FPyWrapperSetPtr::StealReference(FPyWrapperSet::CastPyObject(InLHS)); FPyWrapperSetPtr RHS = FPyWrapperSetPtr::StealReference(FPyWrapperSet::CastPyObject(InRHS)); if (!LHS && !RHS) { PyUtil::SetPythonError(PyExc_TypeError, *PyUtil::GetErrorContext(&PyWrapperSetType), *FString::Printf(TEXT("One of LHS or RHS must be a '%s'"), *PyUtil::GetFriendlyTypename(&PyWrapperSetType))); return nullptr; } return (PyObject*)(LHS ? FPyWrapperSet::Difference(LHS, InRHS) : FPyWrapperSet::Difference(RHS, InLHS)); } static PyObject* SubInplace(FPyWrapperSet* InSelf, PyObject* InOther) { if (FPyWrapperSet::DifferenceUpdate(InSelf, InOther) != 0) { return nullptr; } Py_RETURN_NONE; } static PyObject* And(PyObject* InLHS, PyObject* InRHS) { FPyWrapperSetPtr LHS = FPyWrapperSetPtr::StealReference(FPyWrapperSet::CastPyObject(InLHS)); FPyWrapperSetPtr RHS = FPyWrapperSetPtr::StealReference(FPyWrapperSet::CastPyObject(InRHS)); if (!LHS && !RHS) { PyUtil::SetPythonError(PyExc_TypeError, *PyUtil::GetErrorContext(&PyWrapperSetType), *FString::Printf(TEXT("One of LHS or RHS must be a '%s'"), *PyUtil::GetFriendlyTypename(&PyWrapperSetType))); return nullptr; } return (PyObject*)(LHS ? FPyWrapperSet::Intersection(LHS, InRHS) : FPyWrapperSet::Intersection(RHS, InLHS)); } static PyObject* AndInplace(FPyWrapperSet* InSelf, PyObject* InOther) { if (FPyWrapperSet::IntersectionUpdate(InSelf, InOther) != 0) { return nullptr; } Py_RETURN_NONE; } static PyObject* Xor(PyObject* InLHS, PyObject* InRHS) { FPyWrapperSetPtr LHS = FPyWrapperSetPtr::StealReference(FPyWrapperSet::CastPyObject(InLHS)); FPyWrapperSetPtr RHS = FPyWrapperSetPtr::StealReference(FPyWrapperSet::CastPyObject(InRHS)); if (!LHS && !RHS) { PyUtil::SetPythonError(PyExc_TypeError, *PyUtil::GetErrorContext(&PyWrapperSetType), *FString::Printf(TEXT("One of LHS or RHS must be a '%s'"), *PyUtil::GetFriendlyTypename(&PyWrapperSetType))); return nullptr; } return (PyObject*)(LHS ? FPyWrapperSet::SymmetricDifference(LHS, InRHS) : FPyWrapperSet::SymmetricDifference(RHS, InLHS)); } static PyObject* XorInplace(FPyWrapperSet* InSelf, PyObject* InOther) { if (FPyWrapperSet::SymmetricDifferenceUpdate(InSelf, InOther) != 0) { return nullptr; } Py_RETURN_NONE; } static PyObject* Or(PyObject* InLHS, PyObject* InRHS) { FPyWrapperSetPtr LHS = FPyWrapperSetPtr::StealReference(FPyWrapperSet::CastPyObject(InLHS)); FPyWrapperSetPtr RHS = FPyWrapperSetPtr::StealReference(FPyWrapperSet::CastPyObject(InRHS)); if (!LHS && !RHS) { PyUtil::SetPythonError(PyExc_TypeError, *PyUtil::GetErrorContext(&PyWrapperSetType), *FString::Printf(TEXT("One of LHS or RHS must be a '%s'"), *PyUtil::GetFriendlyTypename(&PyWrapperSetType))); return nullptr; } return (PyObject*)(LHS ? FPyWrapperSet::Union(LHS, InRHS) : FPyWrapperSet::Union(RHS, InLHS)); } static PyObject* OrInplace(FPyWrapperSet* InSelf, PyObject* InOther) { if (FPyWrapperSet::Update(InSelf, InOther) != 0) { return nullptr; } Py_RETURN_NONE; } }
1158 Операция — struct FSequenceFuncs { static Py_ssize_t Len(FPyWrapperSet* InSelf) { return FPyWrapperSet::Len(InSelf); } static int Contains(FPyWrapperSet* InSelf, PyObject* InValue) { return FPyWrapperSet::Contains(InSelf, InValue); } }
1171 Операция — struct FMethods { // This is for type hinting, to make the class appears as a generic (https://peps.python.org/pep-0560/) and support hinting like 's: unreal.Set[int] = unreal.Set(int)' static PyObject* GetClassItem(PyObject* Type, PyObject* Item) { Py_INCREF(Type); return Type; } static PyObject* Cast(PyTypeObject* InType, PyObject* InArgs, PyObject* InKwds) { PyObject* PyTypeObj = nullptr; PyObject* PyObj = nullptr; static const char *ArgsKwdList[] = { "type", "obj", nullptr }; if (PyArg_ParseTupleAndKeywords(InArgs, InKwds, "OO:call", (char**)ArgsKwdList, &PyTypeObj, &PyObj)) { PyUtil::FPropertyDef SetElementDef; if (PyUtil::ValidateContainerTypeParam(PyTypeObj, SetElementDef, "type", *PyUtil::GetErrorContext(InType)) != 0) { return nullptr; } PyObject* PyCastResult = (PyObject*)FPyWrapperSet::CastPyObject(PyObj, InType, SetElementDef); if (!PyCastResult) { PyUtil::SetPythonError(PyExc_TypeError, InType, *FString::Printf(TEXT("Cannot cast type '%s' to '%s'"), *PyUtil::GetFriendlyTypename(PyObj), *PyUtil::GetFriendlyTypename(InType))); } return PyCastResult; } return nullptr; } static PyObject* Copy(FPyWrapperSet* InSelf) { if (!FPyWrapperSet::ValidateInternalState(InSelf)) { return nullptr; } return (PyObject*)FPyWrapperSetFactory::Get().CreateInstance(InSelf->SetInstance, InSelf->SetProp, FPyWrapperOwnerContext(), EPyConversionMethod::Copy); } static PyObject* Add(FPyWrapperSet* InSelf, PyObject* InArgs) { PyObject* PyObj = nullptr; if (!PyArg_ParseTuple(InArgs, "O:add", &PyObj)) { return nullptr; } if (FPyWrapperSet::Add(InSelf, PyObj) != 0) { return nullptr; } Py_RETURN_NONE; } static PyObject* Discard(FPyWrapperSet* InSelf, PyObject* InArgs) { PyObject* PyObj = nullptr; if (!PyArg_ParseTuple(InArgs, "O:discard", &PyObj)) { return nullptr; } if (FPyWrapperSet::Discard(InSelf, PyObj) == -1) { return nullptr; } Py_RETURN_NONE; } static PyObject* Remove(FPyWrapperSet* InSelf, PyObject* InArgs) { PyObject* PyObj = nullptr; if (!PyArg_ParseTuple(InArgs, "O:remove", &PyObj)) { return nullptr; } if (FPyWrapperSet::Remove(InSelf, PyObj) != 0) { return nullptr; } Py_RETURN_NONE; } static PyObject* Pop(FPyWrapperSet* InSelf) { return FPyWrapperSet::Pop(InSelf); } static PyObject* Clear(FPyWrapperSet* InSelf) { if (FPyWrapperSet::Clear(InSelf) != 0) { return nullptr; } Py_RETURN_NONE; } static PyObject* Difference(FPyWrapperSet* InSelf, PyObject* InArgs) { check(PyTuple_Check(InArgs)); return (PyObject*)FPyWrapperSet::Difference(InSelf, InArgs); } static PyObject* DifferenceUpdate(FPyWrapperSet* InSelf, PyObject* InArgs) { check(PyTuple_Check(InArgs)); if (FPyWrapperSet::DifferenceUpdate(InSelf, InArgs) != 0) { return nullptr; } Py_RETURN_NONE; } static PyObject* Intersection(FPyWrapperSet* InSelf, PyObject* InArgs) { check(PyTuple_Check(InArgs)); return (PyObject*)FPyWrapperSet::Intersection(InSelf, InArgs); } static PyObject* IntersectionUpdate(FPyWrapperSet* InSelf, PyObject* InArgs) { check(PyTuple_Check(InArgs)); if (FPyWrapperSet::IntersectionUpdate(InSelf, InArgs) != 0) { return nullptr; } Py_RETURN_NONE; } static PyObject* SymmetricDifference(FPyWrapperSet* InSelf, PyObject* InArgs) { PyObject* PyObj = nullptr; if (!PyArg_ParseTuple(InArgs, "O:symmetric_difference", &PyObj)) { return nullptr; } return (PyObject*)FPyWrapperSet::SymmetricDifference(InSelf, PyObj); } static PyObject* SymmetricDifferenceUpdate(FPyWrapperSet* InSelf, PyObject* InArgs) { PyObject* PyObj = nullptr; if (!PyArg_ParseTuple(InArgs, "O:symmetric_difference_update", &PyObj)) { return nullptr; } if (FPyWrapperSet::SymmetricDifferenceUpdate(InSelf, PyObj) != 0) { return nullptr; } Py_RETURN_NONE; } static PyObject* Union(FPyWrapperSet* InSelf, PyObject* InArgs) { check(PyTuple_Check(InArgs)); return (PyObject*)FPyWrapperSet::Union(InSelf, InArgs); } static PyObject* Update(FPyWrapperSet* InSelf, PyObject* InArgs) { check(PyTuple_Check(InArgs)); if (FPyWrapperSet::Update(InSelf, InArgs) != 0) { return nullptr; } Py_RETURN_NONE; } static PyObject* IsDisjoint(FPyWrapperSet* InSelf, PyObject* InArgs) { PyObject* PyObj = nullptr; if (!PyArg_ParseTuple(InArgs, "O:isdisjoint", &PyObj)) { return nullptr; } const int IsDisjointResult = FPyWrapperSet::IsDisjoint(InSelf, PyObj); if (IsDisjointResult == -1) { return nullptr; } if (IsDisjointResult == 1) { Py_RETURN_TRUE; } Py_RETURN_FALSE; } static PyObject* IsSubset(FPyWrapperSet* InSelf, PyObject* InArgs) { PyObject* PyObj = nullptr; if (!PyArg_ParseTuple(InArgs, "O:issubset", &PyObj)) { return nullptr; } const int IsSubsetResult = FPyWrapperSet::IsSubset(InSelf, PyObj); if (IsSubsetResult == -1) { return nullptr; } if (IsSubsetResult == 1) { Py_RETURN_TRUE; } Py_RETURN_FALSE; } static PyObject* IsSuperset(FPyWrapperSet* InSelf, PyObject* InArgs) { PyObject* PyObj = nullptr; if (!PyArg_ParseTuple(InArgs, "O:issuperset", &PyObj)) { return nullptr; } const int IsSupersetResult = FPyWrapperSet::IsSuperset(InSelf, PyObj); if (IsSupersetResult == -1) { return nullptr; } if (IsSupersetResult == 1) { Py_RETURN_TRUE; } Py_RETURN_FALSE; } }
1427 Объявляет — static PyMethodDef PyMethods[] = { { "__class_getitem__", PyCFunctionCast(FMethods::GetClassItem), METH_O|METH_CLASS, "__class_getitem__(cls, item: _ElemType) -- implemented for type hinting purpose only" }, { "cast", PyCFunctionCast(&FMethods::Cast), METH_VARARGS | METH_KEYWORDS | METH_CLASS, "cast(cls, type: Type[_ElemType], obj: object) -> Set[_ElemType] -- cast the given object to this Unreal set type" }, { "__copy__", PyCFunctionCast(&FMethods::Copy), METH_NOARGS, "__copy__(self) -> Set[_ElemType] -- copy this Unreal set" }, { "copy", PyCFunctionCast(&FMethods::Copy), METH_NOARGS, "copy(self) -> Set[_ElemType] -- copy this Unreal set" }, { "add", PyCFunctionCast(&FMethods::Add), METH_VARARGS, "add(self, value: _ElemType) -> None -- add the given value to this Unreal set if not already present" }, { "discard", PyCFunctionCast(&FMethods::Discard), METH_VARARGS, "discard(self, value: _ElemType) -> None -- remove the given value from this Unreal set, or do nothing if not present" }, { "remove", PyCFunctionCast(&FMethods::Remove), METH_VARARGS, "remove(self, value: _ElemType) -> None -- remove the given value from this Unreal set, or raise KeyError if not present" }, { "pop", PyCFunctionCast(&FMethods::Pop), METH_NOARGS, "pop(self) -> _ElemType -- remove and return an arbitrary value from this Unreal set, or raise KeyError if the set is empty" }, { "clear", PyCFunctionCast(&FMethods::Clear), METH_NOARGS, "clear(self) -> None -- remove all values from this Unreal set" }, { "difference", PyCFunctionCast(&FMethods::Difference), METH_VARARGS, "difference(self, *iterable: Iterable[_ElemType]) -> Set[_ElemType] -- return the difference between this Unreal set and the other iterables passed for comparison (ie, all values that are in this set but not the others)" }, { "difference_update", PyCFunctionCast(&FMethods::DifferenceUpdate), METH_VARARGS, "difference_update(self, *iterables: Iterable[_ElemType]) -> None -- make this set the difference between this Unreal set and the other iterables passed for comparison (ie, all values that are in this set but not the others)" }, { "intersection", PyCFunctionCast(&FMethods::Intersection), METH_VARARGS, "intersection(self, *iterables: Iterable[_ElemType]) -> Set[_ElemType] -- return the intersection between this Unreal set and the other iterables passed for comparison (ie, values that are common to all of the sets)" }, { "intersection_update", PyCFunctionCast(&FMethods::IntersectionUpdate), METH_VARARGS, "intersection_update(self, *iterables: Iterable[_ElemType]) -> None -- make this set the intersection between this Unreal set and the other iterables passed for comparison (ie, values that are common to all of the sets)" }, { "symmetric_difference", PyCFunctionCast(&FMethods::SymmetricDifference), METH_VARARGS, "symmetric_difference(self, other: Iterable[_ElemType]) -> Set[_ElemType] -- return the symmetric difference between this Unreal set and another (ie, values that are in exactly one of the sets)" }, { "symmetric_difference_update", PyCFunctionCast(&FMethods::SymmetricDifferenceUpdate), METH_VARARGS, "symmetric_difference_update(self, other: Iterable[_ElemType]) -> None -- make this set the symmetric difference between this Unreal set and another (ie, values that are in exactly one of the sets)" }, { "union", PyCFunctionCast(&FMethods::Union), METH_VARARGS, "union(self, *iterables: Iterable[_ElemType]) -> Set[_ElemType] -- return the union between this Unreal set and the other iterables passed for comparison (ie, values that are in any set)" }, { "update", PyCFunctionCast(&FMethods::Update), METH_VARARGS, "update(self, *iterables: Iterable[_ElemType]) -> None -- make this set the union between this Unreal set and the other iterables passed for comparison (ie, values that are in any set)" }, { "isdisjoint", PyCFunctionCast(&FMethods::IsDisjoint), METH_VARARGS, "isdisjoint(self, other: Iterable[_ElemType]) -> bool -- return True if there is a null intersection between this Unreal set and another" }, { "issubset", PyCFunctionCast(&FMethods::IsSubset), METH_VARARGS, "issubset(self, other: Iterable[_ElemType]) -> bool -- return True if another set contains this Unreal set" }, { "issuperset", PyCFunctionCast(&FMethods::IsSuperset), METH_VARARGS, "issuperset(self, other: Iterable[_ElemType]) -> bool -- return True if this Unreal set contains another" }, { nullptr, nullptr, 0, nullptr } };
1451 Объявляет — PyTypeObject PyType = { PyVarObject_HEAD_INIT(nullptr, 0) "Set", /* tp_name */ sizeof(FPyWrapperSet), /* tp_basicsize */ };
1457 Записывает в PyType.tp_base значение &PyWrapperBaseType
1458 Записывает в PyType.tp_new значение (newfunc)&FFuncs::New
1459 Записывает в PyType.tp_dealloc значение (destructor)&FFuncs::Dealloc
1460 Записывает в PyType.tp_init значение (initproc)&FFuncs::Init
1461 Записывает в PyType.tp_str значение (reprfunc)&FFuncs::Str
1462 Записывает в PyType.tp_richcompare значение (richcmpfunc)&FFuncs::RichCmp
1463 Записывает в PyType.tp_hash значение (hashfunc)&FFuncs::Hash
1464 Записывает в PyType.tp_iter значение (getiterfunc)&FFuncs::GetIter
1466 Записывает в PyType.tp_methods значение PyMethods
1468 Записывает в PyType.tp_flags значение Py_TPFLAGS_DEFAULT
1469 Записывает в PyType.tp_doc значение "Type for all Unreal exposed set instances"
1471 Объявляет — static PyNumberMethods PyNumber;
1472 Записывает в PyNumber.nb_subtract значение (binaryfunc)&FNumberFuncs::Sub
1473 Записывает в PyNumber.nb_inplace_subtract значение (binaryfunc)&FNumberFuncs::SubInplace
1474 Записывает в PyNumber.nb_and значение (binaryfunc)&FNumberFuncs::And
1475 Записывает в PyNumber.nb_inplace_and значение (binaryfunc)&FNumberFuncs::AndInplace
1476 Записывает в PyNumber.nb_xor значение (binaryfunc)&FNumberFuncs::Xor
1477 Записывает в PyNumber.nb_inplace_xor значение (binaryfunc)&FNumberFuncs::XorInplace
1478 Записывает в PyNumber.nb_or значение (binaryfunc)&FNumberFuncs::Or
1479 Записывает в PyNumber.nb_inplace_or значение (binaryfunc)&FNumberFuncs::OrInplace
1481 Объявляет — static PySequenceMethods PySequence;
1482 Записывает в PySequence.sq_length значение (lenfunc)&FSequenceFuncs::Len
1483 Записывает в PySequence.sq_contains значение (objobjproc)&FSequenceFuncs::Contains
1485 Записывает в PyType.tp_as_number значение &PyNumber
1486 Записывает в PyType.tp_as_sequence значение &PySequence
1488 Возвращает PyType
```

<a id="sym-316752"></a>

## InitializePyWrapperSetType::FFuncs::New

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperSet.cpp, строка 951 · function

```
PyObject * InitializePyWrapperSetType::FFuncs::New(PyTypeObject * InType,PyObject * InArgs,PyObject * InKwds)
```

AST · строки 951–954

```
953 Возвращает (PyObject*)FPyWrapperSet::New(InType)
```

<a id="sym-316753"></a>

## InitializePyWrapperSetType::FFuncs::Dealloc

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperSet.cpp, строка 956 · function

```
void InitializePyWrapperSetType::FFuncs::Dealloc(FPyWrapperSet * InSelf)
```

Передаёт управление FPyWrapperSet::Free с аргументами InSelf. Сам вызов записан как отдельная инструкция.

AST · строки 956–959

```
958 Вызывает FPyWrapperSet::Free(InSelf)
```

<a id="sym-316754"></a>

## InitializePyWrapperSetType::FFuncs::Init

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperSet.cpp, строка 961 · function

```
int InitializePyWrapperSetType::FFuncs::Init(FPyWrapperSet * InSelf,PyObject * InArgs,PyObject * InKwds)
```

AST · строки 961–979

```
963 Объявляет — PyObject* PyTypeObj = nullptr;
965 Объявляет — static const char *ArgsKwdList[] = { "type", nullptr };
966 Если (!PyArg_ParseTupleAndKeywords(InArgs, InKwds, "O:call", (char**)ArgsKwdList, &PyTypeObj))
968   Возвращает -1
971 Объявляет — PyUtil::FPropertyDef SetElementDef;
972 Объявляет — const int ValidateTypeResult = PyUtil::ValidateContainerTypeParam(PyTypeObj, SetElementDef, "type", *PyUtil::GetErrorContext(Py_TYPE(InSelf)));
973 Если (ValidateTypeResult != 0)
975   Возвращает ValidateTypeResult
978 Возвращает FPyWrapperSet::Init(InSelf, SetElementDef)
```

<a id="sym-316755"></a>

## InitializePyWrapperSetType::FFuncs::Str

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperSet.cpp, строка 981 · function

```
PyObject * InitializePyWrapperSetType::FFuncs::Str(FPyWrapperSet * InSelf)
```

AST · строки 981–1000

```
983 Если (!FPyWrapperSet::ValidateInternalState(InSelf))
985   Возвращает nullptr
988 Объявляет — const FScriptSetHelper SelfScriptSetHelper(InSelf->SetProp, InSelf->SetInstance);
990 Объявляет — FString ExportedSet;
991 Цикл — for (FScriptSetHelper::FIterator It(SelfScriptSetHelper); It; ++It)
993   Если (It.GetLogicalIndex() > 0)
995     Обновляет ExportedSet операцией += с TEXT(", ")
997   Обновляет ExportedSet операцией += с PyUtil::GetFriendlyPropertyValue(SelfScriptSetHelper.GetElementProperty(), SelfScriptSetHelper.GetElementPtr(It), PPF_Delimited | PPF_IncludeTransient)
999 Возвращает PyUnicode_FromFormat("set([%s])", TCHAR_TO_UTF8(*ExportedSet))
```

<a id="sym-316756"></a>

## InitializePyWrapperSetType::FFuncs::RichCmp

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperSet.cpp, строка 1002 · function

```
PyObject * InitializePyWrapperSetType::FFuncs::RichCmp(FPyWrapperSet * InSelf,PyObject * InOther,int InOp)
```

AST · строки 1002–1025

```
1004 Если (!FPyWrapperSet::ValidateInternalState(InSelf))
1006   Возвращает nullptr
1009 Объявляет — const PyUtil::FPropertyDef SelfElementDef = InSelf->SetProp->ElementProp;
1010 Объявляет — FPyWrapperSetPtr Other = FPyWrapperSetPtr::StealReference(FPyWrapperSet::CastPyObject(InOther, &PyWrapperSetType, SelfElementDef));
1011 Если (!Other)
1013   Вызывает Py_INCREF(Py_NotImplemented)
1014   Возвращает Py_NotImplemented
1017 Если (InOp != Py_EQ && InOp != Py_NE)
1019   Вызывает PyUtil::SetPythonError(PyExc_TypeError, InSelf, TEXT("Only == and != comparison is supported"))
1020   Возвращает nullptr
1023 Объявляет — const bool bIsIdentical = InSelf->SetProp->Identical(InSelf->SetInstance, Other->SetInstance, PPF_None);
1024 Возвращает PyBool_FromLong(InOp == Py_EQ ? bIsIdentical : !bIsIdentical)
```

<a id="sym-316757"></a>

## InitializePyWrapperSetType::FFuncs::Hash

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperSet.cpp, строка 1027 · function

```
PyUtil::FPyHashType InitializePyWrapperSetType::FFuncs::Hash(FPyWrapperSet * InSelf)
```

AST · строки 1027–1042

```
1029 Если (!FPyWrapperSet::ValidateInternalState(InSelf))
1031   Возвращает -1
1034 Если (InSelf->SetProp->HasAnyPropertyFlags(CPF_HasGetValueTypeHash))
1036   Объявляет — const uint32 SetHash = InSelf->SetProp->GetValueTypeHash(InSelf->SetInstance);
1037   Возвращает (PyUtil::FPyHashType)(SetHash != -1 ? SetHash : 0)
1040 Вызывает PyUtil::SetPythonError(PyExc_Exception, InSelf, TEXT("Type cannot be hashed"))
1041 Возвращает -1
```

<a id="sym-316758"></a>

## InitializePyWrapperSetType::FFuncs::GetIter

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperSet.cpp, строка 1044 · function

```
PyObject * InitializePyWrapperSetType::FFuncs::GetIter(FPyWrapperSet * InSelf)
```

AST · строки 1044–1060

```
1046 Операция — typedef TPyPtr<FPyWrapperSetIterator> FPyWrapperSetIteratorPtr;
1048 Если (!FPyWrapperSet::ValidateInternalState(InSelf))
1050   Возвращает nullptr
1053 Объявляет — FPyWrapperSetIteratorPtr NewIter = FPyWrapperSetIteratorPtr::StealReference(FPyWrapperSetIterator::New(&PyWrapperSetIteratorType));
1054 Если (FPyWrapperSetIterator::Init(NewIter, InSelf) != 0)
1056   Возвращает nullptr
1059 Возвращает (PyObject*)NewIter.Release()
```

<a id="sym-316759"></a>

## InitializePyWrapperSetType::FNumberFuncs::Sub

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperSet.cpp, строка 1065 · function

```
PyObject * InitializePyWrapperSetType::FNumberFuncs::Sub(PyObject * InLHS,PyObject * InRHS)
```

AST · строки 1065–1076

```
1067 Объявляет — FPyWrapperSetPtr LHS = FPyWrapperSetPtr::StealReference(FPyWrapperSet::CastPyObject(InLHS));
1068 Объявляет — FPyWrapperSetPtr RHS = FPyWrapperSetPtr::StealReference(FPyWrapperSet::CastPyObject(InRHS));
1069 Если (!LHS && !RHS)
1071   Вызывает PyUtil::SetPythonError(PyExc_TypeError, *PyUtil::GetErrorContext(&PyWrapperSetType), *FString::Printf(TEXT("One of LHS or RHS must be a '%s'"), *PyUtil::GetFriendlyTypename(&PyWrapperSetType)))
1072   Возвращает nullptr
1075 Возвращает (PyObject*)(LHS ? FPyWrapperSet::Difference(LHS, InRHS) : FPyWrapperSet::Difference(RHS, InLHS))
```

<a id="sym-316760"></a>

## InitializePyWrapperSetType::FNumberFuncs::SubInplace

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperSet.cpp, строка 1078 · function

```
PyObject * InitializePyWrapperSetType::FNumberFuncs::SubInplace(FPyWrapperSet * InSelf,PyObject * InOther)
```

AST · строки 1078–1086

```
1080 Если (FPyWrapperSet::DifferenceUpdate(InSelf, InOther) != 0)
1082   Возвращает nullptr
1085 Операция — Py_RETURN_NONE
```

<a id="sym-316761"></a>

## InitializePyWrapperSetType::FNumberFuncs::And

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperSet.cpp, строка 1088 · function

```
PyObject * InitializePyWrapperSetType::FNumberFuncs::And(PyObject * InLHS,PyObject * InRHS)
```

AST · строки 1088–1099

```
1090 Объявляет — FPyWrapperSetPtr LHS = FPyWrapperSetPtr::StealReference(FPyWrapperSet::CastPyObject(InLHS));
1091 Объявляет — FPyWrapperSetPtr RHS = FPyWrapperSetPtr::StealReference(FPyWrapperSet::CastPyObject(InRHS));
1092 Если (!LHS && !RHS)
1094   Вызывает PyUtil::SetPythonError(PyExc_TypeError, *PyUtil::GetErrorContext(&PyWrapperSetType), *FString::Printf(TEXT("One of LHS or RHS must be a '%s'"), *PyUtil::GetFriendlyTypename(&PyWrapperSetType)))
1095   Возвращает nullptr
1098 Возвращает (PyObject*)(LHS ? FPyWrapperSet::Intersection(LHS, InRHS) : FPyWrapperSet::Intersection(RHS, InLHS))
```

<a id="sym-316762"></a>

## InitializePyWrapperSetType::FNumberFuncs::AndInplace

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperSet.cpp, строка 1101 · function

```
PyObject * InitializePyWrapperSetType::FNumberFuncs::AndInplace(FPyWrapperSet * InSelf,PyObject * InOther)
```

AST · строки 1101–1109

```
1103 Если (FPyWrapperSet::IntersectionUpdate(InSelf, InOther) != 0)
1105   Возвращает nullptr
1108 Операция — Py_RETURN_NONE
```

<a id="sym-316763"></a>

## InitializePyWrapperSetType::FNumberFuncs::Xor

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperSet.cpp, строка 1111 · function

```
PyObject * InitializePyWrapperSetType::FNumberFuncs::Xor(PyObject * InLHS,PyObject * InRHS)
```

AST · строки 1111–1122

```
1113 Объявляет — FPyWrapperSetPtr LHS = FPyWrapperSetPtr::StealReference(FPyWrapperSet::CastPyObject(InLHS));
1114 Объявляет — FPyWrapperSetPtr RHS = FPyWrapperSetPtr::StealReference(FPyWrapperSet::CastPyObject(InRHS));
1115 Если (!LHS && !RHS)
1117   Вызывает PyUtil::SetPythonError(PyExc_TypeError, *PyUtil::GetErrorContext(&PyWrapperSetType), *FString::Printf(TEXT("One of LHS or RHS must be a '%s'"), *PyUtil::GetFriendlyTypename(&PyWrapperSetType)))
1118   Возвращает nullptr
1121 Возвращает (PyObject*)(LHS ? FPyWrapperSet::SymmetricDifference(LHS, InRHS) : FPyWrapperSet::SymmetricDifference(RHS, InLHS))
```

<a id="sym-316764"></a>

## InitializePyWrapperSetType::FNumberFuncs::XorInplace

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperSet.cpp, строка 1124 · function

```
PyObject * InitializePyWrapperSetType::FNumberFuncs::XorInplace(FPyWrapperSet * InSelf,PyObject * InOther)
```

AST · строки 1124–1132

```
1126 Если (FPyWrapperSet::SymmetricDifferenceUpdate(InSelf, InOther) != 0)
1128   Возвращает nullptr
1131 Операция — Py_RETURN_NONE
```

<a id="sym-316765"></a>

## InitializePyWrapperSetType::FNumberFuncs::Or

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperSet.cpp, строка 1134 · function

```
PyObject * InitializePyWrapperSetType::FNumberFuncs::Or(PyObject * InLHS,PyObject * InRHS)
```

AST · строки 1134–1145

```
1136 Объявляет — FPyWrapperSetPtr LHS = FPyWrapperSetPtr::StealReference(FPyWrapperSet::CastPyObject(InLHS));
1137 Объявляет — FPyWrapperSetPtr RHS = FPyWrapperSetPtr::StealReference(FPyWrapperSet::CastPyObject(InRHS));
1138 Если (!LHS && !RHS)
1140   Вызывает PyUtil::SetPythonError(PyExc_TypeError, *PyUtil::GetErrorContext(&PyWrapperSetType), *FString::Printf(TEXT("One of LHS or RHS must be a '%s'"), *PyUtil::GetFriendlyTypename(&PyWrapperSetType)))
1141   Возвращает nullptr
1144 Возвращает (PyObject*)(LHS ? FPyWrapperSet::Union(LHS, InRHS) : FPyWrapperSet::Union(RHS, InLHS))
```

<a id="sym-316766"></a>

## InitializePyWrapperSetType::FNumberFuncs::OrInplace

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperSet.cpp, строка 1147 · function

```
PyObject * InitializePyWrapperSetType::FNumberFuncs::OrInplace(FPyWrapperSet * InSelf,PyObject * InOther)
```

AST · строки 1147–1155

```
1149 Если (FPyWrapperSet::Update(InSelf, InOther) != 0)
1151   Возвращает nullptr
1154 Операция — Py_RETURN_NONE
```

<a id="sym-316767"></a>

## InitializePyWrapperSetType::FSequenceFuncs::Len

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperSet.cpp, строка 1160 · function

```
Py_ssize_t InitializePyWrapperSetType::FSequenceFuncs::Len(FPyWrapperSet * InSelf)
```

Возвращает результат FPyWrapperSet::Len с аргументами InSelf. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1160–1163

```
1162 Возвращает FPyWrapperSet::Len(InSelf)
```

<a id="sym-316768"></a>

## InitializePyWrapperSetType::FSequenceFuncs::Contains

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperSet.cpp, строка 1165 · function

```
int InitializePyWrapperSetType::FSequenceFuncs::Contains(FPyWrapperSet * InSelf,PyObject * InValue)
```

Возвращает результат FPyWrapperSet::Contains с аргументами InSelf, InValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1165–1168

```
1167 Возвращает FPyWrapperSet::Contains(InSelf, InValue)
```

<a id="sym-316769"></a>

## InitializePyWrapperSetType::FMethods::GetClassItem

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperSet.cpp, строка 1174 · function

```
PyObject * InitializePyWrapperSetType::FMethods::GetClassItem(PyObject * Type,PyObject * Item)
```

AST · строки 1174–1178

```
1176 Вызывает Py_INCREF(Type)
1177 Возвращает Type
```

<a id="sym-316770"></a>

## InitializePyWrapperSetType::FMethods::Cast

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperSet.cpp, строка 1180 · function

```
PyObject * InitializePyWrapperSetType::FMethods::Cast(PyTypeObject * InType,PyObject * InArgs,PyObject * InKwds)
```

AST · строки 1180–1203

```
1182 Объявляет — PyObject* PyTypeObj = nullptr;
1183 Объявляет — PyObject* PyObj = nullptr;
1185 Объявляет — static const char *ArgsKwdList[] = { "type", "obj", nullptr };
1186 Если (PyArg_ParseTupleAndKeywords(InArgs, InKwds, "OO:call", (char**)ArgsKwdList, &PyTypeObj, &PyObj))
1188   Объявляет — PyUtil::FPropertyDef SetElementDef;
1189   Если (PyUtil::ValidateContainerTypeParam(PyTypeObj, SetElementDef, "type", *PyUtil::GetErrorContext(InType)) != 0)
1191     Возвращает nullptr
1194   Объявляет — PyObject* PyCastResult = (PyObject*)FPyWrapperSet::CastPyObject(PyObj, InType, SetElementDef);
1195   Если (!PyCastResult)
1197     Вызывает PyUtil::SetPythonError(PyExc_TypeError, InType, *FString::Printf(TEXT("Cannot cast type '%s' to '%s'"), *PyUtil::GetFriendlyTypename(PyObj), *PyUtil::GetFriendlyTypename(InType)))
1199   Возвращает PyCastResult
1202 Возвращает nullptr
```

<a id="sym-316771"></a>

## InitializePyWrapperSetType::FMethods::Copy

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperSet.cpp, строка 1205 · function

```
PyObject * InitializePyWrapperSetType::FMethods::Copy(FPyWrapperSet * InSelf)
```

AST · строки 1205–1213

```
1207 Если (!FPyWrapperSet::ValidateInternalState(InSelf))
1209   Возвращает nullptr
1212 Возвращает (PyObject*)FPyWrapperSetFactory::Get().CreateInstance(InSelf->SetInstance, InSelf->SetProp, FPyWrapperOwnerContext(), EPyConversionMethod::Copy)
```

<a id="sym-316772"></a>

## InitializePyWrapperSetType::FMethods::Add

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperSet.cpp, строка 1215 · function

```
PyObject * InitializePyWrapperSetType::FMethods::Add(FPyWrapperSet * InSelf,PyObject * InArgs)
```

AST · строки 1215–1229

```
1217 Объявляет — PyObject* PyObj = nullptr;
1218 Если (!PyArg_ParseTuple(InArgs, "O:add", &PyObj))
1220   Возвращает nullptr
1223 Если (FPyWrapperSet::Add(InSelf, PyObj) != 0)
1225   Возвращает nullptr
1228 Операция — Py_RETURN_NONE
```

<a id="sym-316773"></a>

## InitializePyWrapperSetType::FMethods::Discard

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperSet.cpp, строка 1231 · function

```
PyObject * InitializePyWrapperSetType::FMethods::Discard(FPyWrapperSet * InSelf,PyObject * InArgs)
```

AST · строки 1231–1245

```
1233 Объявляет — PyObject* PyObj = nullptr;
1234 Если (!PyArg_ParseTuple(InArgs, "O:discard", &PyObj))
1236   Возвращает nullptr
1239 Если (FPyWrapperSet::Discard(InSelf, PyObj) == -1)
1241   Возвращает nullptr
1244 Операция — Py_RETURN_NONE
```

<a id="sym-316774"></a>

## InitializePyWrapperSetType::FMethods::Remove

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperSet.cpp, строка 1247 · function

```
PyObject * InitializePyWrapperSetType::FMethods::Remove(FPyWrapperSet * InSelf,PyObject * InArgs)
```

AST · строки 1247–1261

```
1249 Объявляет — PyObject* PyObj = nullptr;
1250 Если (!PyArg_ParseTuple(InArgs, "O:remove", &PyObj))
1252   Возвращает nullptr
1255 Если (FPyWrapperSet::Remove(InSelf, PyObj) != 0)
1257   Возвращает nullptr
1260 Операция — Py_RETURN_NONE
```

<a id="sym-316775"></a>

## InitializePyWrapperSetType::FMethods::Pop

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperSet.cpp, строка 1263 · function

```
PyObject * InitializePyWrapperSetType::FMethods::Pop(FPyWrapperSet * InSelf)
```

Возвращает результат FPyWrapperSet::Pop с аргументами InSelf. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1263–1266

```
1265 Возвращает FPyWrapperSet::Pop(InSelf)
```

<a id="sym-316776"></a>

## InitializePyWrapperSetType::FMethods::Clear

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperSet.cpp, строка 1268 · function

```
PyObject * InitializePyWrapperSetType::FMethods::Clear(FPyWrapperSet * InSelf)
```

AST · строки 1268–1276

```
1270 Если (FPyWrapperSet::Clear(InSelf) != 0)
1272   Возвращает nullptr
1275 Операция — Py_RETURN_NONE
```

<a id="sym-316777"></a>

## InitializePyWrapperSetType::FMethods::Difference

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperSet.cpp, строка 1278 · function

```
PyObject * InitializePyWrapperSetType::FMethods::Difference(FPyWrapperSet * InSelf,PyObject * InArgs)
```

AST · строки 1278–1282

```
1280 Вызывает check(PyTuple_Check(InArgs))
1281 Возвращает (PyObject*)FPyWrapperSet::Difference(InSelf, InArgs)
```

<a id="sym-316778"></a>

## InitializePyWrapperSetType::FMethods::DifferenceUpdate

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperSet.cpp, строка 1284 · function

```
PyObject * InitializePyWrapperSetType::FMethods::DifferenceUpdate(FPyWrapperSet * InSelf,PyObject * InArgs)
```

AST · строки 1284–1294

```
1286 Вызывает check(PyTuple_Check(InArgs))
1288 Если (FPyWrapperSet::DifferenceUpdate(InSelf, InArgs) != 0)
1290   Возвращает nullptr
1293 Операция — Py_RETURN_NONE
```

<a id="sym-316779"></a>

## InitializePyWrapperSetType::FMethods::Intersection

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperSet.cpp, строка 1296 · function

```
PyObject * InitializePyWrapperSetType::FMethods::Intersection(FPyWrapperSet * InSelf,PyObject * InArgs)
```

AST · строки 1296–1300

```
1298 Вызывает check(PyTuple_Check(InArgs))
1299 Возвращает (PyObject*)FPyWrapperSet::Intersection(InSelf, InArgs)
```

<a id="sym-316780"></a>

## InitializePyWrapperSetType::FMethods::IntersectionUpdate

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperSet.cpp, строка 1302 · function

```
PyObject * InitializePyWrapperSetType::FMethods::IntersectionUpdate(FPyWrapperSet * InSelf,PyObject * InArgs)
```

AST · строки 1302–1312

```
1304 Вызывает check(PyTuple_Check(InArgs))
1306 Если (FPyWrapperSet::IntersectionUpdate(InSelf, InArgs) != 0)
1308   Возвращает nullptr
1311 Операция — Py_RETURN_NONE
```

<a id="sym-316781"></a>

## InitializePyWrapperSetType::FMethods::SymmetricDifference

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperSet.cpp, строка 1314 · function

```
PyObject * InitializePyWrapperSetType::FMethods::SymmetricDifference(FPyWrapperSet * InSelf,PyObject * InArgs)
```

AST · строки 1314–1323

```
1316 Объявляет — PyObject* PyObj = nullptr;
1317 Если (!PyArg_ParseTuple(InArgs, "O:symmetric_difference", &PyObj))
1319   Возвращает nullptr
1322 Возвращает (PyObject*)FPyWrapperSet::SymmetricDifference(InSelf, PyObj)
```

<a id="sym-316782"></a>

## InitializePyWrapperSetType::FMethods::SymmetricDifferenceUpdate

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperSet.cpp, строка 1325 · function

```
PyObject * InitializePyWrapperSetType::FMethods::SymmetricDifferenceUpdate(FPyWrapperSet * InSelf,PyObject * InArgs)
```

AST · строки 1325–1339

```
1327 Объявляет — PyObject* PyObj = nullptr;
1328 Если (!PyArg_ParseTuple(InArgs, "O:symmetric_difference_update", &PyObj))
1330   Возвращает nullptr
1333 Если (FPyWrapperSet::SymmetricDifferenceUpdate(InSelf, PyObj) != 0)
1335   Возвращает nullptr
1338 Операция — Py_RETURN_NONE
```

<a id="sym-316783"></a>

## InitializePyWrapperSetType::FMethods::Union

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperSet.cpp, строка 1341 · function

```
PyObject * InitializePyWrapperSetType::FMethods::Union(FPyWrapperSet * InSelf,PyObject * InArgs)
```

AST · строки 1341–1345

```
1343 Вызывает check(PyTuple_Check(InArgs))
1344 Возвращает (PyObject*)FPyWrapperSet::Union(InSelf, InArgs)
```

<a id="sym-316784"></a>

## InitializePyWrapperSetType::FMethods::Update

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperSet.cpp, строка 1347 · function

```
PyObject * InitializePyWrapperSetType::FMethods::Update(FPyWrapperSet * InSelf,PyObject * InArgs)
```

AST · строки 1347–1357

```
1349 Вызывает check(PyTuple_Check(InArgs))
1351 Если (FPyWrapperSet::Update(InSelf, InArgs) != 0)
1353   Возвращает nullptr
1356 Операция — Py_RETURN_NONE
```

<a id="sym-316785"></a>

## InitializePyWrapperSetType::FMethods::IsDisjoint

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperSet.cpp, строка 1359 · function

```
PyObject * InitializePyWrapperSetType::FMethods::IsDisjoint(FPyWrapperSet * InSelf,PyObject * InArgs)
```

AST · строки 1359–1379

```
1361 Объявляет — PyObject* PyObj = nullptr;
1362 Если (!PyArg_ParseTuple(InArgs, "O:isdisjoint", &PyObj))
1364   Возвращает nullptr
1367 Объявляет — const int IsDisjointResult = FPyWrapperSet::IsDisjoint(InSelf, PyObj);
1368 Если (IsDisjointResult == -1)
1370   Возвращает nullptr
1373 Если (IsDisjointResult == 1)
1375   Операция — Py_RETURN_TRUE
1378 Операция — Py_RETURN_FALSE
```

<a id="sym-316786"></a>

## InitializePyWrapperSetType::FMethods::IsSubset

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperSet.cpp, строка 1381 · function

```
PyObject * InitializePyWrapperSetType::FMethods::IsSubset(FPyWrapperSet * InSelf,PyObject * InArgs)
```

AST · строки 1381–1401

```
1383 Объявляет — PyObject* PyObj = nullptr;
1384 Если (!PyArg_ParseTuple(InArgs, "O:issubset", &PyObj))
1386   Возвращает nullptr
1389 Объявляет — const int IsSubsetResult = FPyWrapperSet::IsSubset(InSelf, PyObj);
1390 Если (IsSubsetResult == -1)
1392   Возвращает nullptr
1395 Если (IsSubsetResult == 1)
1397   Операция — Py_RETURN_TRUE
1400 Операция — Py_RETURN_FALSE
```

<a id="sym-316787"></a>

## InitializePyWrapperSetType::FMethods::IsSuperset

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperSet.cpp, строка 1403 · function

```
PyObject * InitializePyWrapperSetType::FMethods::IsSuperset(FPyWrapperSet * InSelf,PyObject * InArgs)
```

AST · строки 1403–1423

```
1405 Объявляет — PyObject* PyObj = nullptr;
1406 Если (!PyArg_ParseTuple(InArgs, "O:issuperset", &PyObj))
1408   Возвращает nullptr
1411 Объявляет — const int IsSupersetResult = FPyWrapperSet::IsSuperset(InSelf, PyObj);
1412 Если (IsSupersetResult == -1)
1414   Возвращает nullptr
1417 Если (IsSupersetResult == 1)
1419   Операция — Py_RETURN_TRUE
1422 Операция — Py_RETURN_FALSE
```

<a id="sym-316788"></a>

## InitializePyWrapperSetIteratorType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperSet.cpp, строка 1491 · function

```
PyTypeObject InitializePyWrapperSetIteratorType()
```

AST с фрагментами · строки 1491–1549

```
1493 Операция — struct FFuncs { static PyObject* New(PyTypeObject* InType, PyObject* InArgs, PyObject* InKwds) { return (PyObject*)FPyWrapperSetIterator::New(InType); } static void Dealloc(FPyWrapperSetIterator* InSelf) { FPyWrapperSetIterator::Free(InSelf); } static int Init(FPyWrapperSetIterator* InSelf, PyObject* InArgs, PyObject* InKwds) { PyObject* PyObj = nullptr; if (!PyArg_ParseTuple(InArgs, "O:call", &PyObj)) { return -1; } if (PyObject_IsInstance(PyObj, (PyObject*)&PyWrapperSetType) != 1) { PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Cannot initialize '%s' with an instance of '%s'"), *PyUtil::GetFriendlyTypename(InSelf), *PyUtil::GetFriendlyTypename(PyObj))); return -1; } return FPyWrapperSetIterator::Init(InSelf, (FPyWrapperSet*)PyObj); } static FPyWrapperSetIterator* GetIter(FPyWrapperSetIterator* InSelf) { return FPyWrapperSetIterator::GetIter(InSelf); } static PyObject* IterNext(FPyWrapperSetIterator* InSelf) { return FPyWrapperSetIterator::IterNext(InSelf); } }
1533 Объявляет — PyTypeObject PyType = { PyVarObject_HEAD_INIT(nullptr, 0) "SetIterator", /* tp_name */ sizeof(FPyWrapperSetIterator), /* tp_basicsize */ };
1539 Записывает в PyType.tp_new значение (newfunc)&FFuncs::New
1540 Записывает в PyType.tp_dealloc значение (destructor)&FFuncs::Dealloc
1541 Записывает в PyType.tp_init значение (initproc)&FFuncs::Init
1542 Записывает в PyType.tp_iter значение (getiterfunc)&FFuncs::GetIter
1543 Записывает в PyType.tp_iternext значение (iternextfunc)&FFuncs::IterNext
1545 Записывает в PyType.tp_flags значение Py_TPFLAGS_DEFAULT
1546 Записывает в PyType.tp_doc значение "Type for all Unreal exposed set iterators"
1548 Возвращает PyType
```

<a id="sym-316789"></a>

## InitializePyWrapperSetIteratorType::FFuncs::New

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperSet.cpp, строка 1495 · function

```
PyObject * InitializePyWrapperSetIteratorType::FFuncs::New(PyTypeObject * InType,PyObject * InArgs,PyObject * InKwds)
```

AST · строки 1495–1498

```
1497 Возвращает (PyObject*)FPyWrapperSetIterator::New(InType)
```

<a id="sym-316790"></a>

## InitializePyWrapperSetIteratorType::FFuncs::Dealloc

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperSet.cpp, строка 1500 · function

```
void InitializePyWrapperSetIteratorType::FFuncs::Dealloc(FPyWrapperSetIterator * InSelf)
```

Передаёт управление FPyWrapperSetIterator::Free с аргументами InSelf. Сам вызов записан как отдельная инструкция.

AST · строки 1500–1503

```
1502 Вызывает FPyWrapperSetIterator::Free(InSelf)
```

<a id="sym-316791"></a>

## InitializePyWrapperSetIteratorType::FFuncs::Init

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperSet.cpp, строка 1505 · function

```
int InitializePyWrapperSetIteratorType::FFuncs::Init(FPyWrapperSetIterator * InSelf,PyObject * InArgs,PyObject * InKwds)
```

AST · строки 1505–1520

```
1507 Объявляет — PyObject* PyObj = nullptr;
1508 Если (!PyArg_ParseTuple(InArgs, "O:call", &PyObj))
1510   Возвращает -1
1513 Если (PyObject_IsInstance(PyObj, (PyObject*)&PyWrapperSetType) != 1)
1515   Вызывает PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Cannot initialize '%s' with an instance of '%s'"), *PyUtil::GetFriendlyTypename(InSelf), *PyUtil::GetFriendlyTypename(PyObj)))
1516   Возвращает -1
1519 Возвращает FPyWrapperSetIterator::Init(InSelf, (FPyWrapperSet*)PyObj)
```

<a id="sym-316792"></a>

## InitializePyWrapperSetIteratorType::FFuncs::GetIter

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperSet.cpp, строка 1522 · function

```
FPyWrapperSetIterator * InitializePyWrapperSetIteratorType::FFuncs::GetIter(FPyWrapperSetIterator * InSelf)
```

Возвращает результат FPyWrapperSetIterator::GetIter с аргументами InSelf. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1522–1525

```
1524 Возвращает FPyWrapperSetIterator::GetIter(InSelf)
```

<a id="sym-316793"></a>

## InitializePyWrapperSetIteratorType::FFuncs::IterNext

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperSet.cpp, строка 1527 · function

```
PyObject * InitializePyWrapperSetIteratorType::FFuncs::IterNext(FPyWrapperSetIterator * InSelf)
```

Возвращает результат FPyWrapperSetIterator::IterNext с аргументами InSelf. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1527–1530

```
1529 Возвращает FPyWrapperSetIterator::IterNext(InSelf)
```

<a id="sym-316794"></a>

## FPyWrapperSetMetaData::AddInstanceReferencedObjects

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperSet.cpp, строка 1554 · function

```
void FPyWrapperSetMetaData::AddInstanceReferencedObjects(FPyWrapperBase * Instance,FReferenceCollector & Collector)
```

AST · строки 1554–1562

```
1556 Объявляет — FPyWrapperSet* Self = static_cast<FPyWrapperSet*>(Instance);
1557 Если (Self->SetProp && Self->SetInstance && !Self->OwnerContext.HasOwner())
1559   Вызывает Self->SetProp.AddReferencedObjects(Collector)
1560   Вызывает FPyReferenceCollector::AddReferencedObjectsFromProperty(Collector, Self->SetProp, Self->SetInstance)
```

<a id="sym-316795"></a>

## InitializePyWrapperSet

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperSet.h, строка 15 · prototype

```
void InitializePyWrapperSet(PyGenUtil::FNativePythonModule & ModuleInfo)
```

[Разбор связанной реализации](symbols-0317.md#sym-316721)

Комментарий исходника

```
Initialize the PyWrapperSet types and add them to the given Python module
```

<a id="sym-316796"></a>

## FPyWrapperSet::New

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperSet.h, строка 30 · prototype

```
FPyWrapperSet * FPyWrapperSet::New(PyTypeObject * InType)
```

[Разбор связанной реализации](symbols-0317.md#sym-316722)

Комментарий исходника

```
New this wrapper instance (called via tp_new for Python, or directly in C++)
```

<a id="sym-316797"></a>

## FPyWrapperSet::Free

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperSet.h, строка 33 · prototype

```
void FPyWrapperSet::Free(FPyWrapperSet * InSelf)
```

[Разбор связанной реализации](symbols-0317.md#sym-316723)

Комментарий исходника

```
Free this wrapper instance (called via tp_dealloc for Python)
```

<a id="sym-316798"></a>

## FPyWrapperSet::Init

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperSet.h, строка 36 · prototype

```
int FPyWrapperSet::Init(FPyWrapperSet * InSelf,const PyUtil::FPropertyDef & InElementDef)
```

[Разбор связанной реализации](symbols-0317.md#sym-316724)

Комментарий исходника

```
Initialize this wrapper (called via tp_init for Python, or directly in C++)
```

<a id="sym-316799"></a>

## FPyWrapperSet::Init

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperSet.h, строка 39 · prototype

```
int FPyWrapperSet::Init(FPyWrapperSet * InSelf,const FPyWrapperOwnerContext & InOwnerContext,const FSetProperty * InProp,void * InValue,const EPyConversionMethod InConversionMethod)
```

[Разбор связанной реализации](symbols-0317.md#sym-316725)

Комментарий исходника

```
Initialize this wrapper instance to the given value (called via tp_init for Python, or directly in C++)
```

<a id="sym-316800"></a>

## FPyWrapperSet::Deinit

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperSet.h, строка 42 · prototype

```
void FPyWrapperSet::Deinit(FPyWrapperSet * InSelf)
```

[Разбор связанной реализации](symbols-0317.md#sym-316726)

Комментарий исходника

```
Deinitialize this wrapper instance (called via Init and Free to restore the instance to its New state)
```

<a id="sym-316801"></a>

## FPyWrapperSet::ValidateInternalState

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperSet.h, строка 45 · prototype

```
bool FPyWrapperSet::ValidateInternalState(FPyWrapperSet * InSelf)
```

[Разбор связанной реализации](symbols-0317.md#sym-316727)

Комментарий исходника

```
Called to validate the internal state of this wrapper instance prior to operating on it (should be called by all functions that expect to operate on an initialized type; will set an error state on failure)
```

<a id="sym-316802"></a>

## FPyWrapperSet::CastPyObject

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperSet.h, строка 48 · prototype

```
FPyWrapperSet * FPyWrapperSet::CastPyObject(PyObject * InPyObject,FPyConversionResult * OutCastResult=nullptr)
```

[Разбор связанной реализации](symbols-0317.md#sym-316728)

Комментарий исходника

```
Cast the given Python object to this wrapped type (returns a new reference)
```

<a id="sym-316803"></a>

## FPyWrapperSet::CastPyObject

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperSet.h, строка 51 · prototype

```
FPyWrapperSet * FPyWrapperSet::CastPyObject(PyObject * InPyObject,PyTypeObject * InType,const PyUtil::FPropertyDef & InElementDef,FPyConversionResult * OutCastResult=nullptr)
```

[Разбор связанной реализации](symbols-0317.md#sym-316729)

Комментарий исходника

```
Cast the given Python object to this wrapped type, or attempt to convert the type into a new wrapped instance (returns a new reference)
```

<a id="sym-316804"></a>

## FPyWrapperSet::Len

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperSet.h, строка 54 · prototype

```
Py_ssize_t FPyWrapperSet::Len(FPyWrapperSet * InSelf)
```

[Разбор связанной реализации](symbols-0317.md#sym-316730)

Комментарий исходника

```
Get the length of this container (equivalent to 'len(x)' in Python)
```

<a id="sym-316805"></a>

## FPyWrapperSet::Contains

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperSet.h, строка 57 · prototype

```
int FPyWrapperSet::Contains(FPyWrapperSet * InSelf,PyObject * InValue)
```

[Разбор связанной реализации](symbols-0317.md#sym-316731)

Комментарий исходника

```
Does this container have an entry with the given value? (equivalent to 'v in x' in Python)
```

<a id="sym-316806"></a>

## FPyWrapperSet::Add

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperSet.h, строка 60 · prototype

```
int FPyWrapperSet::Add(FPyWrapperSet * InSelf,PyObject * InValue)
```

[Разбор связанной реализации](symbols-0317.md#sym-316732)

Комментарий исходника

```
Add the given value to this container (equivalent to 'x.add(v)' in Python)
```

<a id="sym-316807"></a>

## FPyWrapperSet::Discard

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperSet.h, строка 63 · prototype

```
int FPyWrapperSet::Discard(FPyWrapperSet * InSelf,PyObject * InValue)
```

[Разбор связанной реализации](symbols-0317.md#sym-316733)

Комментарий исходника

```
Remove the given value from this container, doing nothing if it's not present (equivalent to 'x.discard(v)' in Python)
```

<a id="sym-316808"></a>

## FPyWrapperSet::Remove

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperSet.h, строка 66 · prototype

```
int FPyWrapperSet::Remove(FPyWrapperSet * InSelf,PyObject * InValue)
```

[Разбор связанной реализации](symbols-0317.md#sym-316734)

Комментарий исходника

```
Remove the given value from this container (equivalent to 'x.remove(v)' in Python)
```

<a id="sym-316809"></a>

## FPyWrapperSet::Pop

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperSet.h, строка 69 · prototype

```
PyObject * FPyWrapperSet::Pop(FPyWrapperSet * InSelf)
```

[Разбор связанной реализации](symbols-0317.md#sym-316735)

Комментарий исходника

```
Remove and return an arbitrary value from this container (equivalent to 'x.pop()' in Python, returns new reference)
```

<a id="sym-316810"></a>

## FPyWrapperSet::Clear

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperSet.h, строка 72 · prototype

```
int FPyWrapperSet::Clear(FPyWrapperSet * InSelf)
```

[Разбор связанной реализации](symbols-0317.md#sym-316736)

Комментарий исходника

```
Remove all values from this container (equivalent to 'x.clear()' in Python)
```

<a id="sym-316811"></a>

## FPyWrapperSet::Difference

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperSet.h, строка 75 · prototype

```
FPyWrapperSet * FPyWrapperSet::Difference(FPyWrapperSet * InSelf,PyObject * InOthers)
```

[Разбор связанной реализации](symbols-0317.md#sym-316737)

Комментарий исходника

```
Return the difference between this container and the other iterables passed for comparison (equivalent to 'x.difference(...)' in Python, returns new reference)
```

<a id="sym-316812"></a>

## FPyWrapperSet::DifferenceUpdate

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperSet.h, строка 78 · prototype

```
int FPyWrapperSet::DifferenceUpdate(FPyWrapperSet * InSelf,PyObject * InOthers)
```

[Разбор связанной реализации](symbols-0317.md#sym-316738)

Комментарий исходника

```
Update this container to be the difference between itself and the other iterables passed for comparison (equivalent to 'x.difference_update(...)' in Python)
```

<a id="sym-316813"></a>

## FPyWrapperSet::Intersection

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperSet.h, строка 81 · prototype

```
FPyWrapperSet * FPyWrapperSet::Intersection(FPyWrapperSet * InSelf,PyObject * InOthers)
```

[Разбор связанной реализации](symbols-0317.md#sym-316740)

Комментарий исходника

```
Return the intersection between this container and the other iterables passed for comparison (equivalent to 'x.intersection(...)' in Python, returns new reference)
```

<a id="sym-316814"></a>

## FPyWrapperSet::IntersectionUpdate

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperSet.h, строка 84 · prototype

```
int FPyWrapperSet::IntersectionUpdate(FPyWrapperSet * InSelf,PyObject * InOthers)
```

[Разбор связанной реализации](symbols-0317.md#sym-316741)

Комментарий исходника

```
Update this container to be the intersection between this container and the other iterables passed for comparison (equivalent to 'x.intersection_update(...)' in Python)
```

<a id="sym-316815"></a>

## FPyWrapperSet::SymmetricDifference

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperSet.h, строка 87 · prototype

```
FPyWrapperSet * FPyWrapperSet::SymmetricDifference(FPyWrapperSet * InSelf,PyObject * InOther)
```

[Разбор связанной реализации](symbols-0317.md#sym-316743)

Комментарий исходника

```
Return the symmetric difference between this container and another (equivalent to 'x.symmetric_difference(other)' in Python, returns new reference)
```

<a id="sym-316816"></a>

## FPyWrapperSet::SymmetricDifferenceUpdate

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperSet.h, строка 90 · prototype

```
int FPyWrapperSet::SymmetricDifferenceUpdate(FPyWrapperSet * InSelf,PyObject * InOther)
```

[Разбор связанной реализации](symbols-0317.md#sym-316744)

Комментарий исходника

```
Update this container to be the symmetric difference between this container and another (equivalent to 'x.symmetric_difference_update(other)' in Python)
```

<a id="sym-316817"></a>

## FPyWrapperSet::Union

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperSet.h, строка 93 · prototype

```
FPyWrapperSet * FPyWrapperSet::Union(FPyWrapperSet * InSelf,PyObject * InOthers)
```

[Разбор связанной реализации](symbols-0317.md#sym-316745)

Комментарий исходника

```
Return the union between this container and the other iterables passed for comparison (equivalent to 'x.union(...)' in Python, returns new reference)
```

<a id="sym-316818"></a>

## FPyWrapperSet::Update

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperSet.h, строка 96 · prototype

```
int FPyWrapperSet::Update(FPyWrapperSet * InSelf,PyObject * InOthers)
```

[Разбор связанной реализации](symbols-0317.md#sym-316746)

Комментарий исходника

```
Update this container to be the union between this container and the other iterables passed for comparison (equivalent to 'x.update(...)' in Python)
```

<a id="sym-316819"></a>

## FPyWrapperSet::IsDisjoint

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperSet.h, строка 99 · prototype

```
int FPyWrapperSet::IsDisjoint(FPyWrapperSet * InSelf,PyObject * InOther)
```

[Разбор связанной реализации](symbols-0317.md#sym-316748)

Комментарий исходника

```
Return true if there is a null intersection between this container and another (equivalent to 'x.isdisjoint(other)' in Python)
```

<a id="sym-316820"></a>

## FPyWrapperSet::IsSubset

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperSet.h, строка 102 · prototype

```
int FPyWrapperSet::IsSubset(FPyWrapperSet * InSelf,PyObject * InOther)
```

[Разбор связанной реализации](symbols-0317.md#sym-316749)

Комментарий исходника

```
Return true if there is another container contains this (equivalent to 'x.issubset(other)' in Python)
```

<a id="sym-316821"></a>

## FPyWrapperSet::IsSuperset

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperSet.h, строка 105 · prototype

```
int FPyWrapperSet::IsSuperset(FPyWrapperSet * InSelf,PyObject * InOther)
```

[Разбор связанной реализации](symbols-0317.md#sym-316750)

Комментарий исходника

```
Return true if there this container contains another (equivalent to 'x.issuperset(other)' in Python)
```

<a id="sym-316822"></a>

## FPyWrapperSetMetaData::FPyWrapperSetMetaData

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperSet.h, строка 113 · function

```
FPyWrapperSetMetaData,FGuid (0xB31DDC32,0xAEA548BE,0xB6FB5AB2,0x02E5CA83) FPyWrapperSetMetaData::FPyWrapperSetMetaData()
```

AST · строки 113–115

```
114 Пустое тело функции.
```

<a id="sym-316823"></a>

## FPyWrapperSetMetaData::AddInstanceReferencedObjects

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperSet.h, строка 118 · prototype

```
void FPyWrapperSetMetaData::AddInstanceReferencedObjects(FPyWrapperBase * Instance,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0317.md#sym-316794)

Комментарий исходника

```
Add object references from the given Python object to the given collector
```

<a id="sym-316824"></a>

## InitializePyWrapperStruct

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.cpp, строка 20 · function

```
void InitializePyWrapperStruct(PyGenUtil::FNativePythonModule & ModuleInfo)
```

AST · строки 20–28

```
22 Если (PyType_Ready(&PyWrapperStructType) == 0)
24   Объявляет — static FPyWrapperStructMetaData MetaData;
25   Вызывает FPyWrapperStructMetaData::SetMetaData(&PyWrapperStructType, &MetaData)
26   Вызывает ModuleInfo.AddType(&PyWrapperStructType)
```

<a id="sym-316825"></a>

## GetPyWrapperStructAllocationPolicy

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.cpp, строка 30 · function

```
const IPyWrapperStructAllocationPolicy * GetPyWrapperStructAllocationPolicy(UScriptStruct * InStruct)
```

AST · строки 30–52

```
32 Операция — class FPyWrapperStructAllocationPolicy_Heap : public IPyWrapperStructAllocationPolicy { virtual void* AllocateStruct(const FPyWrapperStruct* InSelf, UScriptStruct* InStruct) const override { return FMemory::Malloc(FMath::Max(InStruct->GetStructureSize(), 1)); } virtual void FreeStruct(const FPyWrapperStruct* InSelf, void* InAlloc) const override { FMemory::Free(InAlloc); } }
45 Если (const IPyWrapperInlineStructFactory* InlineStructFactory = FPyWrapperTypeRegistry::Get().GetInlineStructFactory(InStruct->GetStructPathName()))
47   Возвращает InlineStructFactory->GetPythonObjectAllocationPolicy()
50 Объявляет — static const FPyWrapperStructAllocationPolicy_Heap HeapAllocPolicy = FPyWrapperStructAllocationPolicy_Heap();
51 Возвращает &HeapAllocPolicy
```

<a id="sym-316826"></a>

## GetPyWrapperStructAllocationPolicy::FPyWrapperStructAllocationPolicy_Heap::AllocateStruct

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.cpp, строка 34 · function

```
void * GetPyWrapperStructAllocationPolicy::FPyWrapperStructAllocationPolicy_Heap::AllocateStruct(const FPyWrapperStruct * InSelf,UScriptStruct * InStruct) const
```

AST · строки 34–37

```
36 Возвращает FMemory::Malloc(FMath::Max(InStruct->GetStructureSize(), 1))
```

<a id="sym-316827"></a>

## GetPyWrapperStructAllocationPolicy::FPyWrapperStructAllocationPolicy_Heap::FreeStruct

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.cpp, строка 39 · function

```
void GetPyWrapperStructAllocationPolicy::FPyWrapperStructAllocationPolicy_Heap::FreeStruct(const FPyWrapperStruct * InSelf,void * InAlloc) const
```

Передаёт управление FMemory::Free с аргументами InAlloc. Сам вызов записан как отдельная инструкция.

AST · строки 39–42

```
41 Вызывает FMemory::Free(InAlloc)
```

<a id="sym-316828"></a>

## FPyWrapperStruct::New

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.cpp, строка 54 · function

```
FPyWrapperStruct * FPyWrapperStruct::New(PyTypeObject * InType)
```

AST · строки 54–64

```
56 Объявляет — FPyWrapperStruct* Self = (FPyWrapperStruct*)FPyWrapperBase::New(InType);
57 Если (Self)
59   Операция — new(&Self->OwnerContext) FPyWrapperOwnerContext()
60   Записывает в Self->ScriptStruct значение nullptr
61   Записывает в Self->StructInstance значение nullptr
63 Возвращает Self
```

<a id="sym-316829"></a>

## FPyWrapperStruct::Free

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.cpp, строка 66 · function

```
void FPyWrapperStruct::Free(FPyWrapperStruct * InSelf)
```

AST · строки 66–72

```
68 Вызывает Deinit(InSelf)
70 Вызывает InSelf->OwnerContext.~FPyWrapperOwnerContext()
71 Вызывает FPyWrapperBase::Free(InSelf)
```

<a id="sym-316830"></a>

## FPyWrapperStruct::Init

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.cpp, строка 74 · function

```
int FPyWrapperStruct::Init(FPyWrapperStruct * InSelf)
```

AST · строки 74–118

```
76 Вызывает Deinit(InSelf)
78 Объявляет — const int BaseInit = FPyWrapperBase::Init(InSelf);
79 Если (BaseInit != 0)
81   Возвращает BaseInit
84 Объявляет — UScriptStruct* Struct = FPyWrapperStructMetaData::GetStruct(InSelf);
85 Если (!Struct)
87   Вызывает PyUtil::SetPythonError(PyExc_Exception, InSelf, TEXT("Struct is null"))
88   Возвращает -1
91 Объявляет — const IPyWrapperStructAllocationPolicy* AllocPolicy = GetPyWrapperStructAllocationPolicy(Struct);
92 Если (!AllocPolicy)
94   Вызывает PyUtil::SetPythonError(PyExc_Exception, InSelf, TEXT("AllocPolicy is null"))
95   Возвращает -1
100 Объявляет — FString DeprecationMessage;
101 Если (FPyWrapperStructMetaData::IsStructDeprecated(InSelf, &DeprecationMessage) && PyUtil::SetPythonWarning(PyExc_DeprecationWarning, InSelf, *FString::Printf(TEXT("Struct '%s' is deprecated: %s"), UTF8_TO_TCHAR(Py_TYPE(InSelf)->tp_name), *DeprecationMessage)) == -1 )
106   Возвращает -1
110 Объявляет — void* StructInstance = AllocPolicy->AllocateStruct(InSelf, Struct);
111 Вызывает Struct->InitializeStruct(StructInstance)
113 Записывает в InSelf->ScriptStruct значение Struct
114 Записывает в InSelf->StructInstance значение StructInstance
116 Вызывает FPyWrapperStructFactory::Get().MapInstance(InSelf->StructInstance, InSelf)
117 Возвращает 0
```

<a id="sym-316831"></a>

## FPyWrapperStruct::Init

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.cpp, строка 120 · function

```
int FPyWrapperStruct::Init(FPyWrapperStruct * InSelf,const FPyWrapperOwnerContext & InOwnerContext,UScriptStruct * InStruct,void * InValue,const EPyConversionMethod InConversionMethod)
```

AST · строки 120–172

```
122 Вызывает InOwnerContext.AssertValidConversionMethod(InConversionMethod)
124 Вызывает Deinit(InSelf)
126 Объявляет — const int BaseInit = FPyWrapperBase::Init(InSelf);
127 Если (BaseInit != 0)
129   Возвращает BaseInit
132 Вызывает check(InValue)
134 Объявляет — const IPyWrapperStructAllocationPolicy* AllocPolicy = GetPyWrapperStructAllocationPolicy(InStruct);
135 Если (!AllocPolicy)
137   Вызывает PyUtil::SetPythonError(PyExc_Exception, InSelf, TEXT("AllocPolicy is null"))
138   Возвращает -1
141 Объявляет — void* StructInstanceToUse = nullptr;
142 Выбор ветви — switch (InConversionMethod)
144   Ветка EPyConversionMethod::Copy
145   Ветка EPyConversionMethod::Steal
147     Записывает в StructInstanceToUse значение AllocPolicy->AllocateStruct(InSelf, InStruct)
148     Вызывает InStruct->InitializeStruct(StructInstanceToUse)
149     Вызывает InStruct->CopyScriptStruct(StructInstanceToUse, InValue)
151     Выходит из ближайшего цикла или switch — break;
153   Ветка EPyConversionMethod::Reference
155     Записывает в StructInstanceToUse значение InValue
157     Выходит из ближайшего цикла или switch — break;
159   Ветка default
160     Вызывает checkf(false, TEXT("Unknown EPyConversionMethod"))
161     Выходит из ближайшего цикла или switch — break;
164 Вызывает check(StructInstanceToUse)
166 Записывает в InSelf->OwnerContext значение InOwnerContext
167 Записывает в InSelf->ScriptStruct значение InStruct
168 Записывает в InSelf->StructInstance значение StructInstanceToUse
170 Вызывает FPyWrapperStructFactory::Get().MapInstance(InSelf->StructInstance, InSelf)
171 Возвращает 0
```

<a id="sym-316832"></a>

## FPyWrapperStruct::Deinit

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.cpp, строка 174 · function

```
void FPyWrapperStruct::Deinit(FPyWrapperStruct * InSelf)
```

AST · строки 174–200

```
176 Если (InSelf->StructInstance)
178   Вызывает FPyWrapperStructFactory::Get().UnmapInstance(InSelf->StructInstance, Py_TYPE(InSelf))
181 Если (InSelf->OwnerContext.HasOwner())
183   Вызывает InSelf->OwnerContext.Reset()
185 Иначе
185   Если (InSelf->StructInstance)
187     Если (InSelf->ScriptStruct)
189       Вызывает InSelf->ScriptStruct->DestroyStruct(InSelf->StructInstance)
192     Объявляет — const IPyWrapperStructAllocationPolicy* AllocPolicy = GetPyWrapperStructAllocationPolicy(InSelf->ScriptStruct);
193     Если (AllocPolicy)
195       Вызывает AllocPolicy->FreeStruct(InSelf, InSelf->StructInstance)
198 Записывает в InSelf->ScriptStruct значение nullptr
199 Записывает в InSelf->StructInstance значение nullptr
```

<a id="sym-316833"></a>

## FPyWrapperStruct::ValidateInternalState

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.cpp, строка 202 · function

```
bool FPyWrapperStruct::ValidateInternalState(FPyWrapperStruct * InSelf)
```

AST · строки 202–217

```
204 Если (!InSelf->ScriptStruct)
206   Вызывает PyUtil::SetPythonError(PyExc_Exception, Py_TYPE(InSelf), TEXT("Internal Error - ScriptStruct is null!"))
207   Возвращает false
210 Если (!InSelf->StructInstance)
212   Вызывает PyUtil::SetPythonError(PyExc_Exception, Py_TYPE(InSelf), TEXT("Internal Error - StructInstance is null!"))
213   Возвращает false
216 Возвращает true
```

<a id="sym-316834"></a>

## FPyWrapperStruct::CastPyObject

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.cpp, строка 219 · function

```
FPyWrapperStruct * FPyWrapperStruct::CastPyObject(PyObject * InPyObject,FPyConversionResult * OutCastResult)
```

AST · строки 219–232

```
221 Вызывает SetOptionalPyConversionResult(FPyConversionResult::Failure(), OutCastResult)
223 Если (PyObject_IsInstance(InPyObject, (PyObject*)&PyWrapperStructType) == 1)
225   Вызывает SetOptionalPyConversionResult(FPyConversionResult::Success(), OutCastResult)
227   Вызывает Py_INCREF(InPyObject)
228   Возвращает (FPyWrapperStruct*)InPyObject
231 Возвращает nullptr
```

<a id="sym-316835"></a>

## FPyWrapperStruct::CastPyObject

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.cpp, строка 234 · function

```
FPyWrapperStruct * FPyWrapperStruct::CastPyObject(PyObject * InPyObject,PyTypeObject * InType,FPyConversionResult * OutCastResult)
```

AST · строки 234–344

```
236 Вызывает SetOptionalPyConversionResult(FPyConversionResult::Failure(), OutCastResult)
238 Если (PyObject_IsInstance(InPyObject, (PyObject*)InType) == 1 && (InType == &PyWrapperStructType || PyObject_IsInstance(InPyObject, (PyObject*)&PyWrapperStructType) == 1))
240   Вызывает SetOptionalPyConversionResult(Py_TYPE(InPyObject) == InType ? FPyConversionResult::Success() : FPyConversionResult::SuccessWithCoercion(), OutCastResult)
242   Вызывает Py_INCREF(InPyObject)
243   Возвращает (FPyWrapperStruct*)InPyObject
246 Если (PyUtil::HasLength(InPyObject) && !PyUtil::IsMappingType(InPyObject))
248   Объявляет — FPyWrapperStructPtr NewStruct = FPyWrapperStructPtr::StealReference(FPyWrapperStruct::New(InType));
249   Если (FPyWrapperStruct::Init(NewStruct) != 0)
251     Возвращает nullptr
254   Объявляет — FPyWrapperStructMetaData* StructMetaData = FPyWrapperStructMetaData::GetMetaData(NewStruct);
255   Если (!StructMetaData)
257     Возвращает nullptr
261   Объявляет — const int32 SequenceLen = PyObject_Length(InPyObject);
262   Если (SequenceLen > StructMetaData->InitParams.Num())
264     Вызывает PyUtil::SetPythonError(PyExc_Exception, NewStruct.Get(), *FString::Printf(TEXT("Struct has %d initialization parameters, but the given sequence had %d elements"), StructMetaData->InitParams.Num(), SequenceLen))
265     Возвращает nullptr
269   Объявляет — FPyObjectPtr PyObjIter = FPyObjectPtr::StealReference(PyObject_GetIter(InPyObject));
270   Если (PyObjIter)
272     Перебор — for (const PyGenUtil::FGeneratedWrappedMethodParameter& InitParam : StructMetaData->InitParams)
274       Объявляет — FPyObjectPtr SequenceItem = FPyObjectPtr::StealReference(PyIter_Next(PyObjIter));
275       Если (!SequenceItem)
277         Если (PyErr_Occurred())
279           Возвращает nullptr
281         Выходит из ближайшего цикла или switch — break;
284       Объявляет — const TArray<void*> NoArchetypeInsts;
285       Объявляет — const int Result = PyUtil::SetPropertyValue(NewStruct->ScriptStruct, NewStruct->StructInstance, SequenceItem, InitParam.ParamProp, InitParam.ParamName.GetData(), nullptr, 0, false, *PyUtil::GetErrorContext(NewStruct.Get()), NoArchetypeInsts);
286       Если (Result != 0)
288         Возвращает nullptr
293   Вызывает SetOptionalPyConversionResult(FPyConversionResult::SuccessWithCoercion(), OutCastResult)
294   Возвращает NewStruct.Release()
297 Если (PyUtil::IsMappingType(InPyObject))
299   Объявляет — FPyWrapperStructPtr NewStruct = FPyWrapperStructPtr::StealReference(FPyWrapperStruct::New(InType));
300   Если (FPyWrapperStruct::Init(NewStruct) != 0)
302     Возвращает nullptr
305   Объявляет — FPyWrapperStructMetaData* StructMetaData = FPyWrapperStructMetaData::GetMetaData(NewStruct);
306   Если (!StructMetaData)
308     Возвращает nullptr
312   Объявляет — const int32 DictLen = PyObject_Length(InPyObject);
313   Если (DictLen > StructMetaData->InitParams.Num())
315     Вызывает PyUtil::SetPythonError(PyExc_Exception, NewStruct.Get(), *FString::Printf(TEXT("Struct has %d initialization parameters, but the given dict had %d elements"), StructMetaData->InitParams.Num(), DictLen))
316     Возвращает nullptr
320   Перебор — for (const PyGenUtil::FGeneratedWrappedMethodParameter& InitParam : StructMetaData->InitParams)
322     Объявляет — PyObject* MappingItem = PyMapping_GetItemString(InPyObject, (char*)InitParam.ParamName.GetData());
323     Если (MappingItem)
325       Объявляет — TArray<void*> NoArchetypeInsts;
326       Объявляет — const int Result = PyUtil::SetPropertyValue(NewStruct->ScriptStruct, NewStruct->StructInstance, MappingItem, InitParam.ParamProp, InitParam.ParamName.GetData(), nullptr, 0, false, *PyUtil::GetErrorContext(NewStruct.Get()), NoArchetypeInsts);
327       Если (Result != 0)
329         Возвращает nullptr
332     Иначе
335       Вызывает PyErr_Clear()
339   Вызывает SetOptionalPyConversionResult(FPyConversionResult::SuccessWithCoercion(), OutCastResult)
340   Возвращает NewStruct.Release()
343 Возвращает nullptr
```

<a id="sym-316836"></a>

## FPyWrapperStruct::MakeStruct

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.cpp, строка 346 · function

```
int FPyWrapperStruct::MakeStruct(FPyWrapperStruct * InSelf,PyObject * InArgs,PyObject * InKwds)
```

AST · строки 346–393

```
348 Если (!ValidateInternalState(InSelf))
350   Возвращает -1
353 Объявляет — FPyWrapperStructMetaData* StructMetaData = FPyWrapperStructMetaData::GetMetaData(InSelf);
354 Если (!StructMetaData)
356   Возвращает -1
360 Если (StructMetaData->MakeFunc.Func)
362   Возвращает CallMakeFunction_Impl(InSelf, InArgs, InKwds, StructMetaData->MakeFunc)
366 Если (PyTuple_Size(InArgs) == 0 && (!InKwds || PyDict_Size(InKwds) == 0))
368   Возвращает 0
372 Объявляет — TArray<PyObject*> Params;
373 Если (!PyGenUtil::ParseMethodParameters(InArgs, InKwds, StructMetaData->InitParams, "call", Params))
375   Возвращает -1
378 Цикл — for (int32 ParamIndex = 0; ParamIndex < Params.Num(); ++ParamIndex)
380   Объявляет — PyObject* PyValue = Params[ParamIndex];
381   Если (PyValue)
383     Объявляет — const PyGenUtil::FGeneratedWrappedMethodParameter& InitParam = StructMetaData->InitParams[ParamIndex];
384     Если (!PyConversion::NativizeProperty_InContainer(PyValue, InitParam.ParamProp, InSelf->StructInstance, 0))
386       Вызывает PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Failed to convert type '%s' to property '%s' (%s) for attribute '%s' on '%s'"), *PyUtil::GetFriendlyTypename(PyValue), *InitParam.ParamProp->GetName(), *InitParam.ParamProp->GetClass()->GetName(), UTF8_TO_TCHAR(InitParam.ParamName.GetData()), *InSelf->ScriptStruct->GetName()))
387       Возвращает -1
392 Возвращает 0
```

<a id="sym-316837"></a>

## FPyWrapperStruct::BreakStruct

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.cpp, строка 395 · function

```
PyObject * FPyWrapperStruct::BreakStruct(FPyWrapperStruct * InSelf)
```

AST · строки 395–431

```
397 Если (!ValidateInternalState(InSelf))
399   Возвращает nullptr
402 Объявляет — FPyWrapperStructMetaData* StructMetaData = FPyWrapperStructMetaData::GetMetaData(InSelf);
403 Если (!StructMetaData)
405   Возвращает nullptr
409 Если (StructMetaData->BreakFunc.Func)
411   Возвращает CallBreakFunction_Impl(InSelf, StructMetaData->BreakFunc)
415 Объявляет — FPyObjectPtr PyPropDict = FPyObjectPtr::StealReference(PyDict_New());
416 Цикл — for (int32 ParamIndex = 0; ParamIndex < StructMetaData->InitParams.Num(); ++ParamIndex)
418   Объявляет — const PyGenUtil::FGeneratedWrappedMethodParameter& InitParam = StructMetaData->InitParams[ParamIndex];
419   Объявляет — PyObject* PyValue = nullptr;
420   Если (!PyConversion::PythonizeProperty_InContainer(InitParam.ParamProp, InSelf->StructInstance, 0, PyValue))
422     Вызывает PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Failed to convert property '%s' (%s) for attribute '%s' on '%s'"), *InitParam.ParamProp->GetName(), *InitParam.ParamProp->GetClass()->GetName(), UTF8_TO_TCHAR(InitParam.ParamName.GetData()), *InSelf->ScriptStruct->GetName()))
423     Возвращает nullptr
425   Объявляет — FPyObjectPtr Value = FPyObjectPtr::StealReference(PyValue);
426   Объявляет — FPyObjectPtr Key = FPyObjectPtr::StealReference(PyUnicode_FromString(InitParam.ParamName.GetData()));
427   Вызывает PyDict_SetItem(PyPropDict, Key, Value)
430 Возвращает PyPropDict.Release()
```

<a id="sym-316838"></a>

## FPyWrapperStruct::GetPropertyValue

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.cpp, строка 433 · function

```
PyObject * FPyWrapperStruct::GetPropertyValue(FPyWrapperStruct * InSelf,const PyGenUtil::FGeneratedWrappedProperty & InPropDef,const char * InPythonAttrName)
```

AST · строки 433–441

```
435 Если (!ValidateInternalState(InSelf))
437   Возвращает nullptr
440 Возвращает PyGenUtil::GetPropertyValue(InSelf->ScriptStruct, InSelf->StructInstance, InPropDef, InPythonAttrName, (PyObject*)InSelf, *PyUtil::GetErrorContext(InSelf))
```

<a id="sym-316839"></a>

## FPyWrapperStruct::SetPropertyValue

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.cpp, строка 443 · function

```
int FPyWrapperStruct::SetPropertyValue(FPyWrapperStruct * InSelf,PyObject * InValue,const PyGenUtil::FGeneratedWrappedProperty & InPropDef,const char * InPythonAttrName,const EPropertyAccessChangeNotifyMode InNotifyMode,const uint64 InReadOnlyFlags)
```

AST · строки 443–460

```
445 Если (!ValidateInternalState(InSelf))
447   Возвращает -1
451 Объявляет — bool OwnerIsTemplate = false;
452 Если (const UObject* OwnerObject = PyUtil::GetOwnerObject((PyObject*)InSelf))
454   Записывает в OwnerIsTemplate значение PropertyAccessUtil::IsObjectTemplate(OwnerObject)
457 Объявляет — const TUniquePtr<FPropertyAccessChangeNotify> ChangeNotify = FPyWrapperOwnerContext((PyObject*)InSelf, InPropDef.Prop).BuildChangeNotify(InNotifyMode);
458 Объявляет — const TArray<void*> NoArchetypeInsts;
459 Возвращает PyGenUtil::SetPropertyValue(InSelf->ScriptStruct, InSelf->StructInstance, InValue, InPropDef, InPythonAttrName, ChangeNotify.Get(), InReadOnlyFlags, OwnerIsTemplate, *PyUtil::GetErrorContext(InSelf), NoArchetypeInsts)
```

<a id="sym-316840"></a>

## FPyWrapperStruct::CallMakeFunction_Impl

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.cpp, строка 462 · function

```
int FPyWrapperStruct::CallMakeFunction_Impl(FPyWrapperStruct * InSelf,PyObject * InArgs,PyObject * InKwds,const PyGenUtil::FGeneratedWrappedFunction & InFuncDef)
```

AST · строки 462–505

```
464 Объявляет — TArray<PyObject*> Params;
465 Если (!PyGenUtil::ParseMethodParameters(InArgs, InKwds, InFuncDef.InputParams, "call", Params))
467   Возвращает -1
470 Если (ensureAlways(InFuncDef.Func))
472   Объявляет — UClass* Class = InFuncDef.Func->GetOwnerClass();
473   Объявляет — UObject* Obj = Class->GetDefaultObject();
475   Вызывает PY_UFUNCTION_STACK(FuncParams, InFuncDef.Func)
476   Вызывает PyGenUtil::ApplyParamDefaults(FuncParams.GetMemory(), InFuncDef.InputParams)
477   Цикл — for (int32 ParamIndex = 0; ParamIndex < Params.Num(); ++ParamIndex)
479     Объявляет — const PyGenUtil::FGeneratedWrappedMethodParameter& ParamDef = InFuncDef.InputParams[ParamIndex];
481     Объявляет — PyObject* PyValue = Params[ParamIndex];
482     Если (PyValue)
484       Если (!PyConversion::NativizeProperty_InContainer(PyValue, ParamDef.ParamProp, FuncParams.GetMemory(), 0))
486         Вызывает PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Failed to convert parameter '%s' when calling function '%s.%s' on '%s'"), UTF8_TO_TCHAR(ParamDef.ParamName.GetData()), *Class->GetName(), *InFuncDef.Func->GetName(), *Obj->GetName()))
487         Возвращает -1
491   Если (!PyUtil::InvokeFunctionCall(Obj, InFuncDef.Func, FuncParams.GetMemory(), *PyUtil::GetErrorContext(InSelf)))
493     Возвращает -1
495   Если (ensureAlways(InFuncDef.OutputParams.Num() == 1 && CastField<FStructProperty>(InFuncDef.OutputParams[0].ParamProp) && CastFieldChecked<const FStructProperty>(InFuncDef.OutputParams[0].ParamProp)->Struct->IsChildOf(InSelf->ScriptStruct)))
498     Объявляет — const PyGenUtil::FGeneratedWrappedMethodParameter& ReturnParam = InFuncDef.OutputParams[0];
499     Объявляет — const void* ReturnArgInstance = ReturnParam.ParamProp->ContainerPtrToValuePtr<void>(FuncParams.GetMemory());
500     Вызывает InSelf->ScriptStruct->CopyScriptStruct(InSelf->StructInstance, ReturnArgInstance)
504 Возвращает 0
```

<a id="sym-316841"></a>

## FPyWrapperStruct::CallBreakFunction_Impl

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.cpp, строка 507 · function

```
PyObject * FPyWrapperStruct::CallBreakFunction_Impl(FPyWrapperStruct * InSelf,const PyGenUtil::FGeneratedWrappedFunction & InFuncDef)
```

AST · строки 507–545

```
509 Если (ensureAlways(InFuncDef.Func))
511   Объявляет — UClass* Class = InFuncDef.Func->GetOwnerClass();
512   Объявляет — UObject* Obj = Class->GetDefaultObject();
514   Вызывает PY_UFUNCTION_STACK(FuncParams, InFuncDef.Func)
515   Если (ensureAlways(InFuncDef.InputParams.Num() == 1 && CastField<FStructProperty>(InFuncDef.InputParams[0].ParamProp) && InSelf->ScriptStruct->IsChildOf(CastFieldChecked<const FStructProperty>(InFuncDef.InputParams[0].ParamProp)->Struct)))
518     Объявляет — const PyGenUtil::FGeneratedWrappedMethodParameter& SelfParam = InFuncDef.InputParams[0];
519     Объявляет — void* SelfArgInstance = SelfParam.ParamProp->ContainerPtrToValuePtr<void>(FuncParams.GetMemory());
520     Вызывает CastFieldChecked<const FStructProperty>(SelfParam.ParamProp)->Struct->CopyScriptStruct(SelfArgInstance, InSelf->StructInstance)
522   Если (!PyUtil::InvokeFunctionCall(Obj, InFuncDef.Func, FuncParams.GetMemory(), *PyUtil::GetErrorContext(InSelf)))
524     Возвращает nullptr
526   Объявляет — FPyObjectPtr PyPropDict = FPyObjectPtr::StealReference(PyDict_New());
527   Цикл — for (int32 ParamIndex = 0; ParamIndex < InFuncDef.OutputParams.Num(); ++ParamIndex)
529     Объявляет — const PyGenUtil::FGeneratedWrappedMethodParameter& ParamDef = InFuncDef.OutputParams[ParamIndex];
531     Объявляет — PyObject* PyValue = nullptr;
532     Если (!PyConversion::PythonizeProperty_InContainer(ParamDef.ParamProp, FuncParams.GetMemory(), 0, PyValue, EPyConversionMethod::Steal))
534       Вызывает PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Failed to convert return property '%s' when calling function '%s.%s' on '%s'"), UTF8_TO_TCHAR(ParamDef.ParamName.GetData()), *Class->GetName(), *InFuncDef.Func->GetName(), *Obj->GetName()))
535       Возвращает nullptr
537     Объявляет — FPyObjectPtr Key = FPyObjectPtr::StealReference(PyUnicode_FromString(ParamDef.ParamName.GetData()));
538     Объявляет — FPyObjectPtr Value = FPyObjectPtr::StealReference(PyValue);
539     Вызывает PyDict_SetItem(PyPropDict, Key, Value)
541   Возвращает PyPropDict.Release()
544 Операция — Py_RETURN_NONE
```

<a id="sym-316842"></a>

## FPyWrapperStruct::CallDynamicFunction_Impl

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.cpp, строка 547 · function

```
PyObject * FPyWrapperStruct::CallDynamicFunction_Impl(FPyWrapperStruct * InSelf,PyObject * InArgs,PyObject * InKwds,const PyGenUtil::FGeneratedWrappedFunction & InFuncDef,const PyGenUtil::FGeneratedWrappedMethodParameter & InSelfParam,const PyGenUtil::FGeneratedWrappedMethodParameter & InSelfReturn,const char * InPythonFuncName)
```

AST · строки 547–606

```
549 Объявляет — TArray<PyObject*> Params;
550 Если ((InArgs || InKwds) && !PyGenUtil::ParseMethodParameters(InArgs, InKwds, InFuncDef.InputParams, InPythonFuncName, Params))
552   Возвращает nullptr
555 Если (ensureAlways(InFuncDef.Func))
557   Объявляет — UClass* Class = InFuncDef.Func->GetOwnerClass();
558   Объявляет — UObject* Obj = Class->GetDefaultObject();
561   Если (InFuncDef.DeprecationMessage.IsSet())
563     Если (PyUtil::SetPythonWarning(PyExc_DeprecationWarning, InSelf, *FString::Printf(TEXT("Function '%s' on '%s' is deprecated: %s"), UTF8_TO_TCHAR(InPythonFuncName), *Class->GetName(), *InFuncDef.DeprecationMessage.GetValue())) == -1)
566       Возвращает nullptr
570   Вызывает PY_UFUNCTION_STACK(FuncParams, InFuncDef.Func)
571   Вызывает PyGenUtil::ApplyParamDefaults(FuncParams.GetMemory(), InFuncDef.InputParams)
572   Если (ensureAlways(CastField<FStructProperty>(InSelfParam.ParamProp) && InSelf->ScriptStruct->IsChildOf(CastFieldChecked<const FStructProperty>(InSelfParam.ParamProp)->Struct)))
574     Объявляет — void* SelfArgInstance = InSelfParam.ParamProp->ContainerPtrToValuePtr<void>(FuncParams.GetMemory());
575     Вызывает CastFieldChecked<const FStructProperty>(InSelfParam.ParamProp)->Struct->CopyScriptStruct(SelfArgInstance, InSelf->StructInstance)
577   Цикл — for (int32 ParamIndex = 0; ParamIndex < Params.Num(); ++ParamIndex)
579     Объявляет — const PyGenUtil::FGeneratedWrappedMethodParameter& ParamDef = InFuncDef.InputParams[ParamIndex];
581     Объявляет — PyObject* PyValue = Params[ParamIndex];
582     Если (PyValue)
584       Если (!PyConversion::NativizeProperty_InContainer(PyValue, ParamDef.ParamProp, FuncParams.GetMemory(), 0))
586         Вызывает PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Failed to convert parameter '%s' when calling function '%s.%s' on '%s'"), UTF8_TO_TCHAR(ParamDef.ParamName.GetData()), *Class->GetName(), *InFuncDef.Func->GetName(), *Obj->GetName()))
587         Возвращает nullptr
591   Объявляет — const FString ErrorCtxt = PyUtil::GetErrorContext(InSelf);
592   Если (!PyUtil::InvokeFunctionCall(Obj, InFuncDef.Func, FuncParams.GetMemory(), *ErrorCtxt))
594     Возвращает nullptr
596   Если (InSelfReturn.ParamProp && ensureAlways(CastField<FStructProperty>(InSelfReturn.ParamProp) && CastFieldChecked<const FStructProperty>(InSelfReturn.ParamProp)->Struct->IsChildOf(InSelf->ScriptStruct)))
599     Объявляет — const void* SelfReturnInstance = InSelfReturn.ParamProp->ContainerPtrToValuePtr<void>(FuncParams.GetMemory());
600     Вызывает InSelf->ScriptStruct->CopyScriptStruct(InSelf->StructInstance, SelfReturnInstance)
602   Возвращает PyGenUtil::PackReturnValues(FuncParams.GetMemory(), InFuncDef.OutputParams, *ErrorCtxt, *FString::Printf(TEXT("function '%s.%s' on '%s'"), *Class->GetName(), *InFuncDef.Func->GetName(), *Obj->GetName()))
605 Операция — Py_RETURN_NONE
```

<a id="sym-316843"></a>

## FPyWrapperStruct::CallDynamicMethodNoArgs_Impl

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.cpp, строка 608 · function

```
PyObject * FPyWrapperStruct::CallDynamicMethodNoArgs_Impl(FPyWrapperStruct * InSelf,void * InClosure)
```

AST · строки 608–617

```
610 Если (!ValidateInternalState(InSelf))
612   Возвращает nullptr
615 Объявляет — const PyGenUtil::FGeneratedWrappedDynamicMethod* Closure = (PyGenUtil::FGeneratedWrappedDynamicMethod*)InClosure;
616 Возвращает CallDynamicFunction_Impl(InSelf, nullptr, nullptr, Closure->MethodFunc, Closure->SelfParam, Closure->SelfReturn, Closure->MethodName.GetData())
```

<a id="sym-316844"></a>

## FPyWrapperStruct::CallDynamicMethodWithArgs_Impl

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.cpp, строка 619 · function

```
PyObject * FPyWrapperStruct::CallDynamicMethodWithArgs_Impl(FPyWrapperStruct * InSelf,PyObject * InArgs,PyObject * InKwds,void * InClosure)
```

AST · строки 619–628

```
621 Если (!ValidateInternalState(InSelf))
623   Возвращает nullptr
626 Объявляет — const PyGenUtil::FGeneratedWrappedDynamicMethod* Closure = (PyGenUtil::FGeneratedWrappedDynamicMethod*)InClosure;
627 Возвращает CallDynamicFunction_Impl(InSelf, InArgs, InKwds, Closure->MethodFunc, Closure->SelfParam, Closure->SelfReturn, Closure->MethodName.GetData())
```

<a id="sym-316845"></a>

## FPyWrapperStruct::CallOperatorFunction_Impl

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.cpp, строка 630 · function

```
PyObject * FPyWrapperStruct::CallOperatorFunction_Impl(FPyWrapperStruct * InSelf,PyObject * InRHS,const PyGenUtil::FGeneratedWrappedOperatorFunction & InOpFunc,const TOptional<EPyConversionResultState> InRequiredConversionResult,FPyConversionResult * OutRHSConversionResult)
```

AST · строки 630–699

```
632 Вызывает SetOptionalPyConversionResult(FPyConversionResult::Failure(), OutRHSConversionResult)
634 Если (ensureAlways(InOpFunc.Func))
636   Объявляет — UClass* Class = InOpFunc.Func->GetOwnerClass();
637   Объявляет — UObject* Obj = Class->GetDefaultObject();
640   Вызывает PY_UFUNCTION_STACK(FuncParams, InOpFunc.Func)
641   Вызывает PyGenUtil::ApplyParamDefaults(FuncParams.GetMemory(), InOpFunc.AdditionalParams)
642   Если (InOpFunc.OtherParam.ParamProp)
644     Объявляет — TArray<void*> NoArchetypeInsts;
645     Объявляет — const FPyConversionResult RHSResult = PyConversion::NativizeProperty_InContainer(InRHS, InOpFunc.OtherParam.ParamProp, FuncParams.GetMemory(), 0, NoArchetypeInsts, nullptr, PyConversion::ESetErrorState::No);
646     Вызывает SetOptionalPyConversionResult(RHSResult, OutRHSConversionResult)
648     Если (!RHSResult)
650       Возвращает nullptr
653     Если (InRequiredConversionResult.IsSet() && RHSResult.GetState() != InRequiredConversionResult.GetValue())
655       Возвращает nullptr
658   Если (ensureAlways(CastField<FStructProperty>(InOpFunc.SelfParam.ParamProp) && InSelf->ScriptStruct->IsChildOf(CastFieldChecked<const FStructProperty>(InOpFunc.SelfParam.ParamProp)->Struct)))
660     Объявляет — void* StructArgInstance = InOpFunc.SelfParam.ParamProp->ContainerPtrToValuePtr<void>(FuncParams.GetMemory());
661     Вызывает CastFieldChecked<const FStructProperty>(InOpFunc.SelfParam.ParamProp)->Struct->CopyScriptStruct(StructArgInstance, InSelf->StructInstance)
663   Если (!PyUtil::InvokeFunctionCall(Obj, InOpFunc.Func, FuncParams.GetMemory(), *PyUtil::GetErrorContext(InSelf)))
665     Возвращает nullptr
668   Объявляет — PyObject* ReturnPyObj = nullptr;
669   Если (InOpFunc.SelfReturn.ParamProp)
671     Если (ensureAlways(CastField<FStructProperty>(InOpFunc.SelfReturn.ParamProp) && CastFieldChecked<const FStructProperty>(InOpFunc.SelfReturn.ParamProp)->Struct->IsChildOf(InSelf->ScriptStruct)))
674       Объявляет — const void* SelfReturnInstance = InOpFunc.SelfReturn.ParamProp->ContainerPtrToValuePtr<void>(FuncParams.GetMemory());
675       Вызывает InSelf->ScriptStruct->CopyScriptStruct(InSelf->StructInstance, SelfReturnInstance)
678     Вызывает Py_INCREF(InSelf)
679     Записывает в ReturnPyObj значение (PyObject*)InSelf
681   Иначе
681     Если (InOpFunc.ReturnParam.ParamProp)
683       Если (!PyConversion::PythonizeProperty_InContainer(InOpFunc.ReturnParam.ParamProp, FuncParams.GetMemory(), 0, ReturnPyObj, EPyConversionMethod::Steal))
685         Вызывает PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Failed to convert return property '%s' (%s) when calling function '%s' on '%s'"), *InOpFunc.ReturnParam.ParamProp->GetName(), *InOpFunc.ReturnParam.ParamProp->GetClass()->GetName(), *InOpFunc.Func->GetName(), *Obj->GetName()))
686         Возвращает nullptr
689     Иначе
691       Вызывает Py_INCREF(Py_None)
692       Записывает в ReturnPyObj значение Py_None
695   Возвращает ReturnPyObj
698 Возвращает nullptr
```

<a id="sym-316846"></a>

## FPyWrapperStruct::CallOperator_Impl

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.cpp, строка 701 · function

```
PyObject * FPyWrapperStruct::CallOperator_Impl(FPyWrapperStruct * InSelf,PyObject * InRHS,const PyGenUtil::EGeneratedWrappedOperatorType InOpType)
```

AST · строки 701–766

```
703 Если (!ValidateInternalState(InSelf))
705   Возвращает nullptr
710 Объявляет — TArray<PyGenUtil::FGeneratedWrappedOperatorFunction>* OpFuncsPtr = nullptr;
712 Объявляет — PyTypeObject* PyType = Py_TYPE(InSelf);
713 Тело цикла — do
715   Объявляет — PyTypeObject* NextPyType = nullptr;
716   Если (FPyWrapperStructMetaData* PyWrapperMetaData = FPyWrapperStructMetaData::GetMetaData(PyType))
718     Если (PyWrapperMetaData->OpStacks[(int32)InOpType].Funcs.Num() > 0)
720       Записывает в OpFuncsPtr значение &PyWrapperMetaData->OpStacks[(int32)InOpType].Funcs
721       Выходит из ближайшего цикла или switch — break;
724     Если (const UScriptStruct* SuperStruct = PyWrapperMetaData->Struct ? Cast<UScriptStruct>(PyWrapperMetaData->Struct->GetSuperStruct()) : nullptr)
726       Записывает в NextPyType значение FPyWrapperTypeRegistry::Get().GetWrappedStructType(SuperStruct)
729   Записывает в PyType значение NextPyType
713 Условие продолжения — (PyType)
734 Если (OpFuncsPtr)
740   Объявляет — const PyGenUtil::FGeneratedWrappedOperatorFunction* CoercedOpFunc = nullptr;
741   Перебор — for (const PyGenUtil::FGeneratedWrappedOperatorFunction& OpFunc : *OpFuncsPtr)
743     Объявляет — FPyConversionResult RHSConversionResult = FPyConversionResult::Failure();
744     Объявляет — PyObject* PyResult = CallOperatorFunction_Impl(InSelf, InRHS, OpFunc, EPyConversionResultState::Success, &RHSConversionResult);
745     Если (PyResult)
747       Возвращает PyResult
749     Иначе
749       Если (!CoercedOpFunc && RHSConversionResult.GetState() == EPyConversionResultState::SuccessWithCoercion)
751         Записывает в CoercedOpFunc значение &OpFunc
754   Если (CoercedOpFunc)
756     Объявляет — PyObject* PyResult = CallOperatorFunction_Impl(InSelf, InRHS, *CoercedOpFunc);
757     Если (PyResult)
759       Возвращает PyResult
764 Вызывает Py_INCREF(Py_NotImplemented)
765 Возвращает Py_NotImplemented
```

<a id="sym-316847"></a>

## FPyWrapperStruct::Getter_Impl

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.cpp, строка 768 · function

```
PyObject * FPyWrapperStruct::Getter_Impl(FPyWrapperStruct * InSelf,void * InClosure)
```

AST · строки 768–772

```
770 Объявляет — const PyGenUtil::FGeneratedWrappedGetSet* Closure = (PyGenUtil::FGeneratedWrappedGetSet*)InClosure;
771 Возвращает GetPropertyValue(InSelf, Closure->Prop, Closure->GetSetName.GetData())
```

<a id="sym-316848"></a>

## FPyWrapperStruct::Setter_Impl

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.cpp, строка 774 · function

```
int FPyWrapperStruct::Setter_Impl(FPyWrapperStruct * InSelf,PyObject * InValue,void * InClosure)
```

AST · строки 774–778

```
776 Объявляет — const PyGenUtil::FGeneratedWrappedGetSet* Closure = (PyGenUtil::FGeneratedWrappedGetSet*)InClosure;
777 Возвращает SetPropertyValue(InSelf, InValue, Closure->Prop, Closure->GetSetName.GetData())
```

<a id="sym-316849"></a>

## InitializePyWrapperStructType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.cpp, строка 780 · function

```
PyTypeObject InitializePyWrapperStructType()
```

AST с фрагментами · строки 780–1362

```
782 Операция — struct FFuncs { static PyObject* New(PyTypeObject* InType, PyObject* InArgs, PyObject* InKwds) { return (PyObject*)FPyWrapperStruct::New(InType); } static void Dealloc(FPyWrapperStruct* InSelf) { FPyWrapperStruct::Free(InSelf); } static int Init(FPyWrapperStruct* InSelf, PyObject* InArgs, PyObject* InKwds) { return FPyWrapperStruct::Init(InSelf); } static PyObject* Str(FPyWrapperStruct* InSelf) { if (!FPyWrapperStruct::ValidateInternalState(InSelf)) { return nullptr; } const FString ExportedStruct = PyUtil::GetFriendlyStructValue(InSelf->ScriptStruct, InSelf->StructInstance, PPF_IncludeTransient); return PyUnicode_FromFormat("<Struct '%s' (%p) %s>", TCHAR_TO_UTF8(*InSelf->ScriptStruct->GetName()), InSelf->StructInstance, TCHAR_TO_UTF8(*ExportedStruct)); } static PyObject* RichCmp(FPyWrapperStruct* InSelf, PyObject* InOther, int InOp) { if (!FPyWrapperStruct::ValidateInternalState(InSelf)) { return nullptr; } auto PythonCmpOpToWrapperOp = [InOp]() -> PyGenUtil::EGeneratedWrappedOperatorType { switch (InOp) { case Py_EQ: return PyGenUtil::EGeneratedWrappedOperatorType::Equal; case Py_NE: return PyGenUtil::EGeneratedWrappedOperatorType::NotEqual; case Py_LT: return PyGenUtil::EGeneratedWrappedOperatorType::Less; case Py_LE: return PyGenUtil::EGeneratedWrappedOperatorType::LessEqual; case Py_GT: return PyGenUtil::EGeneratedWrappedOperatorType::Greater; case Py_GE: return PyGenUtil::EGeneratedWrappedOperatorType::GreaterEqual; default: checkf(false, TEXT("Unknown Python comparison type!")); break; } return PyGenUtil::EGeneratedWrappedOperatorType::Equal; }; return FPyWrapperStruct::CallOperator_Impl(InSelf, InOther, PythonCmpOpToWrapperOp()); } static PyUtil::FPyHashType Hash(FPyWrapperStruct* InSelf) { if (!FPyWrapperStruct::ValidateInternalState(InSelf)) { return -1; } // UserDefinedStruct overrides GetStructTypeHash to work without valid CppStructOps if (InSelf->ScriptStruct->IsA<UUserDefinedStruct>() || (InSelf->ScriptStruct->GetCppStructOps() && InSelf->ScriptStruct->GetCppStructOps()->HasGetTypeHash())) { const PyUtil::FPyHashType PyHash = (PyUtil::FPyHashType)InSelf->ScriptStruct->GetStructTypeHash(InSelf->StructInstance); return PyHash != -1 ? PyHash : 0; } PyUtil::SetPythonError(PyExc_Exception, InSelf, TEXT("Type cannot be hashed")); return -1; } }
862 Операция — #define DEFINE_INQUIRY_OPERATOR_FUNC(OP, NOT_IMPLEMENTED_VALUE) \ static int OP(FPyWrapperStruct* InLHS) \ { \ PyObject* PyResult = FPyWrapperStruct::CallOperator_Impl(InLHS, nullptr, PyGenUtil::EGeneratedWrappedOperatorType::OP); \ const int Result = PyObjectResultToInt(PyResult, (NOT_IMPLEMENTED_VALUE)); \ Py_XDECREF(PyResult); \ return Result; \ }
870 Операция — #define DEFINE_UNARY_OPERATOR_FUNC(OP) \ static PyObject* OP(FPyWrapperStruct* InLHS) \ { \ return FPyWrapperStruct::CallOperator_Impl(InLHS, nullptr, PyGenUtil::EGeneratedWrappedOperatorType::OP); \ }
875 Операция — #define DEFINE_BINARY_OPERATOR_FUNC(OP) \ static PyObject* OP(FPyWrapperStruct* InLHS, PyObject* InRHS) \ { \ return FPyWrapperStruct::CallOperator_Impl(InLHS, InRHS, PyGenUtil::EGeneratedWrappedOperatorType::OP); \ }
880 Операция — struct FNumberFuncs { static int PyObjectResultToInt(PyObject* PyResult, int NotImplementedValue) { int Result = -1; if (PyResult) { if (PyResult == Py_NotImplemented) { Result = NotImplementedValue; } else if (PyBool_Check(PyResult)) { Result = (PyResult == Py_True) ? 1 : 0; } else { PyConversion::Nativize(PyResult, Result); } } return Result; } DEFINE_INQUIRY_OPERATOR_FUNC(Bool, 1) DEFINE_BINARY_OPERATOR_FUNC(Add) DEFINE_BINARY_OPERATOR_FUNC(InlineAdd) DEFINE_BINARY_OPERATOR_FUNC(Subtract) DEFINE_BINARY_OPERATOR_FUNC(InlineSubtract) DEFINE_BINARY_OPERATOR_FUNC(Multiply) DEFINE_BINARY_OPERATOR_FUNC(InlineMultiply) DEFINE_BINARY_OPERATOR_FUNC(Divide) DEFINE_BINARY_OPERATOR_FUNC(InlineDivide) DEFINE_BINARY_OPERATOR_FUNC(Modulus) DEFINE_BINARY_OPERATOR_FUNC(InlineModulus) DEFINE_BINARY_OPERATOR_FUNC(And) DEFINE_BINARY_OPERATOR_FUNC(InlineAnd) DEFINE_BINARY_OPERATOR_FUNC(Or) DEFINE_BINARY_OPERATOR_FUNC(InlineOr) DEFINE_BINARY_OPERATOR_FUNC(Xor) DEFINE_BINARY_OPERATOR_FUNC(InlineXor) DEFINE_BINARY_OPERATOR_FUNC(RightShift) DEFINE_BINARY_OPERATOR_FUNC(InlineRightShift) DEFINE_BINARY_OPERATOR_FUNC(LeftShift) DEFINE_BINARY_OPERATOR_FUNC(InlineLeftShift) DEFINE_UNARY_OPERATOR_FUNC(Negated) }
926 Операция — #undef DEFINE_INQUIRY_OPERATOR_FUNC
927 Операция — #undef DEFINE_UNARY_OPERATOR_FUNC
928 Операция — #undef DEFINE_BINARY_OPERATOR_FUNC
930 Операция — struct FMethods { static PyObject* PostInit(FPyWrapperStruct* InSelf) { Py_RETURN_NONE; } static PyObject* Cast(PyTypeObject* InType, PyObject* InArgs) { PyObject* PyObj = nullptr; if (PyArg_ParseTuple(InArgs, "O:cast", &PyObj)) { PyObject* PyCastResult = (PyObject*)FPyWrapperStruct::CastPyObject(PyObj, InType); if (!PyCastResult) { PyUtil::SetPythonError(PyExc_TypeError, InType, *FString::Printf(TEXT("Cannot cast type '%s' to '%s'"), *PyUtil::GetFriendlyTypename(PyObj), *PyUtil::GetFriendlyTypename(InType))); } return PyCastResult; } return nullptr; } static PyObject* StaticStruct(PyTypeObject* InType) { UScriptStruct* Struct = FPyWrapperStructMetaData::GetStruct(InType); return PyConversion::Pythonize(Struct); } static PyObject* Copy(FPyWrapperStruct* InSelf) { if (!FPyWrapperStruct::ValidateInternalState(InSelf)) { return nullptr; } return (PyObject*)FPyWrapperStructFactory::Get().CreateInstance(InSelf->ScriptStruct, InSelf->StructInstance, FPyWrapperOwnerContext(), EPyConversionMethod::Copy); } static PyObject* Assign(FPyWrapperStruct* InSelf, PyObject* InArgs) { if (!FPyWrapperStruct::ValidateInternalState(InSelf)) { return nullptr; } PyObject* PyObj = nullptr; if (!PyArg_ParseTuple(InArgs, "O:assign", &PyObj)) { return nullptr; } check(PyObj); FPyWrapperStructPtr PyStruct = FPyWrapperStructPtr::StealReference(FPyWrapperStruct::CastPyObject(PyObj, Py_TYPE(InSelf))); if (!PyStruct) { PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Cannot cast type '%s' to '%s'"), *PyUtil::GetFriendlyTypename(PyObj), *PyUtil::GetFriendlyTypename(InSelf))); return nullptr; } if (PyStruct && ensureAlways(PyStruct->ScriptStruct->IsChildOf(InSelf->ScriptStruct))) { InSelf->ScriptStruct->CopyScriptStruct(InSelf->StructInstance, PyStruct->StructInstance); } Py_RETURN_NONE; } static PyObject* ToTuple(FPyWrapperStruct* InSelf) { FPyObjectPtr PyDict = FPyObjectPtr::StealReference(FPyWrapperStruct::BreakStruct(InSelf)); if (!PyDict || !PyDict_Check(PyDict)) { PyErr_SetString(PyExc_TypeError, "Expected a dictionary object"); return nullptr; } // Get the "values" from the object FPyObjectPtr Values = FPyObjectPtr::StealReference(PyDict_Values(PyDict)); if (!Values) { return nullptr; // Exception set internally } // Convert the values (which are iterable) into a new tuple return PyList_AsTuple(Values); } static PyObject* ToDict(FPyWrapperStruct* InSelf) { return FPyWrapperStruct::BreakStruct(InSelf); } static PyGenUtil::FGeneratedWrappedProperty FindEditorPropertyImpl(FPyWrapperStruct* InSelf, const FName InPythonPropName) { PyGenUtil::FGeneratedWrappedProperty WrappedPropDef; const FName ResolvedName = FPyWrapperStructMetaData::ResolvePropertyName(InSelf, InPythonPropName); const FProperty* ResolvedProp = InSelf->ScriptStruct->FindPropertyByName(ResolvedName); if (!ResolvedProp) { ResolvedProp = InSelf->ScriptStruct->CustomFindProperty(ResolvedName); } if (!ResolvedProp) { PyUtil::SetPythonError(PyExc_Exception, InSelf, *FString::Printf(TEXT("Failed to find property '%s' for attribute '%s' on '%s'"), *ResolvedName.ToString(), *InPythonPropName.ToString(), *InSelf->ScriptStruct->GetName())); return WrappedPropDef; } TOptional<FString> PropDeprecationMessage; { FString PropDeprecationMessageStr; if (FPyWrapperStructMetaData::IsPropertyDeprecated(InSelf, InPythonPropName, &PropDeprecationMessageStr)) { PropDeprecationMessage = MoveTemp(PropDeprecationMessageStr); } } if (PropDeprecationMessage.IsSet()) { WrappedPropDef.SetProperty(ResolvedProp, PyGenUtil::FGeneratedWrappedProperty::SPF_None); WrappedPropDef.DeprecationMessage = MoveTemp(PropDeprecationMessage); } else { WrappedPropDef.SetProperty(ResolvedProp); } return WrappedPropDef; } static PyObject* GetEditorProperty(FPyWrapperStruct* InSelf, PyObject* InArgs, PyObject* InKwds) { if (!FPyWrapperStruct::ValidateInternalState(InSelf)) { return nullptr; } PyObject* PyNameObj = nullptr; static const char *ArgsKwdList[] = { "name", nullptr }; if (!PyArg_ParseTupleAndKeywords(InArgs, InKwds, "O:get_editor_property", (char**)ArgsKwdList, &PyNameObj)) { return nullptr; } FName Name; if (!PyConversion::Nativize(PyNameObj, Name)) { PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Failed to convert 'name' (%s) to 'Name'"), *PyUtil::GetFriendlyTypename(InSelf))); return nullptr; } const PyGenUtil::FGeneratedWrappedProperty WrappedPropDef = FindEditorPropertyImpl(InSelf, Name); if (!WrappedPropDef.Prop) { return nullptr; } return FPyWrapperStruct::GetPropertyValue(InSelf, WrappedPropDef, TCHAR_TO_UTF8(*Name.ToString())); } static PyObject* SetEditorProperty(FPyWrapperStruct* InSelf, PyObject* InArgs, PyObject* InKwds) { if (!FPyWrapperStruct::ValidateInternalState(InSelf)) { return nullptr; } PyObject* PyNameObj = nullptr; PyObject* PyValueObj = nullptr; PyObject* PyNotifyModeObj = nullptr; static const char *ArgsKwdList[] = { "name", "value", "notify_mode", nullptr }; if (!PyArg_ParseTupleAndKeywords(InArgs, InKwds, "OO|O:set_editor_property", (char**)ArgsKwdList, &PyNameObj, &PyValueObj, &PyNotifyModeObj)) { return nullptr; } FName Name; if (!PyConversion::Nativize(PyNameObj, Name)) { PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Failed to convert 'name' (%s) to 'Name'"), *PyUtil::GetFriendlyTypename(InSelf))); return nullptr; } static const UEnum* PropertyAccessChangeNotifyModeEnum = FindObjectChecked<UEnum>(nullptr, TEXT("/Script/CoreUObject.EPropertyAccessChangeNotifyMode")); EPropertyAccessChangeNotifyMode NotifyMode = EPropertyAccessChangeNotifyMode::Default; if (PyNotifyModeObj && !PyConversion::NativizeEnumEntry(PyNotifyModeObj, PropertyAccessChangeNotifyModeEnum, NotifyMode)) { PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Failed to convert 'notify_mode' (%s) to 'PropertyAccessChangeNotifyMode'"), *PyUtil::GetFriendlyTypename(PyNotifyModeObj))); return nullptr; } const PyGenUtil::FGeneratedWrappedProperty WrappedPropDef = FindEditorPropertyImpl(InSelf, Name); if (!WrappedPropDef.Prop) { return nullptr; } const int Result = FPyWrapperStruct::SetPropertyValue(InSelf, PyValueObj, WrappedPropDef, TCHAR_TO_UTF8(*Name.ToString()), NotifyMode, PropertyAccessUtil::EditorReadOnlyFlags); if (Result != 0) { return nullptr; } Py_RETURN_NONE; } static PyObject* SetEditorProperties(FPyWrapperStruct* InSelf, PyObject* InArgs, PyObject* InKwds) { if (!FPyWrapperStruct::ValidateInternalState(InSelf)) { return nullptr; } PyObject* PyPropertyInfoDict = nullptr; if (!PyArg_ParseTuple(InArgs, "O:set_editor_properties", &PyPropertyInfoDict)) { return nullptr; } if (!PyUtil::IsMappingType(PyPropertyInfoDict)) { PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("'property_info' (%s) is expected to be a mapping type (eg, dict)"), *PyUtil::GetFriendlyTypename(PyPropertyInfoDict))); return nullptr; } // Build up the list of properties and their new values typedef TTuple<FName, PyGenUtil::FGeneratedWrappedProperty, FPyObjectPtr> FPropertyInfoPair; TArray<FPropertyInfoPair> PropertyInfos; { FPyObjectPtr PyPropertyInfoDictIter = FPyObjectPtr::StealReference(PyObject_GetIter(PyPropertyInfoDict)); if (PyPropertyInfoDictIter) { FPyObjectPtr PyKeyItem; while ((PyKeyItem = FPyObjectPtr::StealReference(PyIter_Next(PyPropertyInfoDictIter)))) { FName Name; if (!PyConversion::Nativize(PyKeyItem, Name)) { PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Failed to convert dict key (%s) to 'Name'"), *PyUtil::GetFriendlyTypename(PyKeyItem))); return nullptr; } PyGenUtil::FGeneratedWrappedProperty WrappedPropDef = FindEditorPropertyImpl(InSelf, Name); if (!WrappedPropDef.Prop) { return nullptr; } FPyObjectPtr PyValueItem = FPyObjectPtr::StealReference(PyObject_GetItem(PyPropertyInfoDict, PyKeyItem)); if (ensure(PyValueItem)) { PropertyInfos.Add(MakeTuple(Name, MoveTemp(WrappedPropDef), MoveTemp(PyValueItem))); } } // Iteration error? if (PyErr_Occurred()) { return nullptr; } } } // At this point we know that every property we were asked to set was found, but not that the values are going to be compatible // Checking value coercion is tricky without actually doing the conversion, so we'll assume that this point that we need to do the change notifies UObject* OwnerObjectInstance = InSelf->OwnerContext.FindChangeNotifyObject(); if (OwnerObjectInstance) { OwnerObjectInstance->PreEditChange(nullptr); } ON_SCOPE_EXIT { if (OwnerObjectInstance) { OwnerObjectInstance->PostEditChange(); } }; // Try and set the value of each property for (const FPropertyInfoPair& PropertyInfo : PropertyInfos) { const FName Name = PropertyInfo.Get<0>(); const PyGenUtil::FGeneratedWrappedProperty& WrappedPropDef = PropertyInfo.Get<1>(); PyObject* PyValueObj = PropertyInfo.Get<2>().GetPtr(); const int Result = FPyWrapperStruct::SetPropertyValue(InSelf, PyValueObj, WrappedPropDef, TCHAR_TO_UTF8(*Name.ToString()), EPropertyAccessChangeNotifyMode::Never, PropertyAccessUtil::EditorReadOnlyFlags); if (Result != 0) { return nullptr; } } Py_RETURN_NONE; } static PyObject* ExportToText(FPyWrapperStruct* InSelf) { if (!FPyWrapperStruct::ValidateInternalState(InSelf)) { return nullptr; } FString ExportedText; InSelf->ScriptStruct->ExportText(ExportedText, InSelf->StructInstance, InSelf->StructInstance, nullptr, PPF_None, nullptr); return PyConversion::Pythonize(ExportedText); } static PyObject* ImportFromText(FPyWrapperStruct* InSelf, PyObject* InArgs, PyObject* InKwds) { if (!FPyWrapperStruct::ValidateInternalState(InSelf)) { return nullptr; } PyObject* PyContentObj = nullptr; static const char *ArgsKwdList[] = { "content", nullptr }; if (!PyArg_ParseTupleAndKeywords(InArgs, InKwds, "O:import_text", (char**)ArgsKwdList, &PyContentObj)) { return nullptr; } FString TextToImport; if(PyConversion::Nativize(PyContentObj, TextToImport).Failed()) { return nullptr; } class FErrorPipe : public FOutputDevice { public: FPyWrapperStruct* Self; int32 NumErrors; FErrorPipe(FPyWrapperStruct* InSelf) : FOutputDevice() , Self(InSelf) , NumErrors(0) { } virtual void Serialize(const TCHAR* V, ELogVerbosity::Type Verbosity, const class FName& Category) override { if(Verbosity == ELogVerbosity::Fatal || Verbosity == ELogVerbosity::Error) { if(++NumErrors == 1) { PyUtil::SetPythonError(PyExc_RuntimeError, Self, V); } } else if(Verbosity == ELogVerbosity::Warning) { PyUtil::SetPythonWarning(PyExc_RuntimeWarning, Self, V); } } }; FErrorPipe ErrorPipe(InSelf); InSelf->ScriptStruct->ImportText(*TextToImport, InSelf->StructInstance, nullptr, PPF_None, &ErrorPipe, InSelf->ScriptStruct->GetName()); return PyConversion::Pythonize(ErrorPipe.NumErrors == 0); } }
1298 Объявляет — static PyMethodDef PyMethods[] = { { PyGenUtil::PostInitFuncName, PyCFunctionCast(&FMethods::PostInit), METH_NOARGS, "_post_init(self) -> None -- called during Unreal struct initialization (equivalent to PostInitProperties in C++)" }, { "cast", PyCFunctionCast(&FMethods::Cast), METH_VARARGS | METH_CLASS, "cast(cls: Type[_T], object: Union[object, Mapping[str, object], Iterable[object]]) -> _T -- cast the given object to this Unreal struct type. Can be partial Mapping[fieldName, fiedValue] or a sequence of field values" }, { "static_struct", PyCFunctionCast(&FMethods::StaticStruct), METH_NOARGS | METH_CLASS, "static_struct(cls) -> ScriptStruct -- get the Unreal struct of this type" }, { "__copy__", PyCFunctionCast(&FMethods::Copy), METH_NOARGS, "__copy__(self) -> Any -- copy this Unreal struct" }, { "copy", PyCFunctionCast(&FMethods::Copy), METH_NOARGS, "copy(self) -> Any -- copy this Unreal struct" }, { "assign", PyCFunctionCast(&FMethods::Assign), METH_VARARGS, "assign(self, other: object) -> None -- assign the value of this Unreal struct to value of the given object" }, { "to_tuple", PyCFunctionCast(&FMethods::ToTuple), METH_NOARGS, "to_tuple(self) -> Tuple[object, ...] -- break this Unreal struct into a tuple of its properties" }, { "to_dict", PyCFunctionCast(&FMethods::ToDict), METH_NOARGS, "to_dict(self) -> Dict[str, object] -- convert this Unreal struct into a dict of its properties" }, { "get_editor_property", PyCFunctionCast(&FMethods::GetEditorProperty), METH_VARARGS | METH_KEYWORDS, "get_editor_property(self, name: Union[Name, str]) -> object -- get the value of any property visible to the editor" }, { "set_editor_property", PyCFunctionCast(&FMethods::SetEditorProperty), METH_VARARGS | METH_KEYWORDS, "set_editor_property(self, name: Union[Name, str], value: object, notify_mode: PropertyAccessChangeNotifyMode=PropertyAccessChangeNotifyMode.DEFAULT) -> None -- set the value of any property visible to the editor, ensuring that the pre/post change notifications are called" }, { "set_editor_properties", PyCFunctionCast(&FMethods::SetEditorProperties), METH_VARARGS, "set_editor_properties(self, properties: Mapping[str, object]) -> None -- set the value of any properties visible to the editor (from a name->value dict), ensuring that the pre/post change notifications are called" }, { "export_text", PyCFunctionCast(&FMethods::ExportToText), METH_NOARGS, "export_text(self) -> str -- exports the content of the Unreal struct of this type" }, { "import_text", PyCFunctionCast(&FMethods::ImportFromText), METH_VARARGS | METH_KEYWORDS, "import_text(self, content: str) -> bool -- imports the provided string into the Unreal struct" }, { nullptr, nullptr, 0, nullptr } };
1315 Объявляет — PyTypeObject PyType = { PyVarObject_HEAD_INIT(nullptr, 0) "StructBase", /* tp_name */ sizeof(FPyWrapperStruct), /* tp_basicsize */ };
1321 Записывает в PyType.tp_base значение &PyWrapperBaseType
1322 Записывает в PyType.tp_new значение (newfunc)&FFuncs::New
1323 Записывает в PyType.tp_dealloc значение (destructor)&FFuncs::Dealloc
1324 Записывает в PyType.tp_init значение (initproc)&FFuncs::Init
1325 Записывает в PyType.tp_str значение (reprfunc)&FFuncs::Str
1326 Записывает в PyType.tp_repr значение (reprfunc)&FFuncs::Str
1327 Записывает в PyType.tp_richcompare значение (richcmpfunc)&FFuncs::RichCmp
1328 Записывает в PyType.tp_hash значение (hashfunc)&FFuncs::Hash
1330 Записывает в PyType.tp_methods значение PyMethods
1332 Записывает в PyType.tp_flags значение Py_TPFLAGS_DEFAULT | Py_TPFLAGS_BASETYPE
1333 Записывает в PyType.tp_doc значение "Type for all Unreal exposed struct instances"
1335 Объявляет — static PyNumberMethods PyNumber;
1336 Записывает в PyNumber.nb_bool значение (inquiry)&FNumberFuncs::Bool
1337 Записывает в PyNumber.nb_add значение (binaryfunc)&FNumberFuncs::Add
1338 Записывает в PyNumber.nb_inplace_add значение (binaryfunc)&FNumberFuncs::InlineAdd
1339 Записывает в PyNumber.nb_subtract значение (binaryfunc)&FNumberFuncs::Subtract
1340 Записывает в PyNumber.nb_inplace_subtract значение (binaryfunc)&FNumberFuncs::InlineSubtract
1341 Записывает в PyNumber.nb_multiply значение (binaryfunc)&FNumberFuncs::Multiply
1342 Записывает в PyNumber.nb_inplace_multiply значение (binaryfunc)&FNumberFuncs::InlineMultiply
1343 Записывает в PyNumber.nb_true_divide значение (binaryfunc)&FNumberFuncs::Divide
1344 Записывает в PyNumber.nb_inplace_true_divide значение (binaryfunc)&FNumberFuncs::InlineDivide
1345 Записывает в PyNumber.nb_remainder значение (binaryfunc)&FNumberFuncs::Modulus
1346 Записывает в PyNumber.nb_inplace_remainder значение (binaryfunc)&FNumberFuncs::InlineModulus
1347 Записывает в PyNumber.nb_and значение (binaryfunc)&FNumberFuncs::And
1348 Записывает в PyNumber.nb_inplace_and значение (binaryfunc)&FNumberFuncs::InlineAnd
1349 Записывает в PyNumber.nb_or значение (binaryfunc)&FNumberFuncs::Or
1350 Записывает в PyNumber.nb_inplace_or значение (binaryfunc)&FNumberFuncs::InlineOr
1351 Записывает в PyNumber.nb_xor значение (binaryfunc)&FNumberFuncs::Xor
1352 Записывает в PyNumber.nb_inplace_xor значение (binaryfunc)&FNumberFuncs::InlineXor
1353 Записывает в PyNumber.nb_rshift значение (binaryfunc)&FNumberFuncs::RightShift
1354 Записывает в PyNumber.nb_inplace_rshift значение (binaryfunc)&FNumberFuncs::InlineRightShift
1355 Записывает в PyNumber.nb_lshift значение (binaryfunc)&FNumberFuncs::LeftShift
1356 Записывает в PyNumber.nb_inplace_lshift значение (binaryfunc)&FNumberFuncs::InlineLeftShift
1357 Записывает в PyNumber.nb_negative значение (unaryfunc)&FNumberFuncs::Negated
1359 Записывает в PyType.tp_as_number значение &PyNumber
1361 Возвращает PyType
```

<a id="sym-316850"></a>

## InitializePyWrapperStructType::FFuncs::New

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.cpp, строка 784 · function

```
PyObject * InitializePyWrapperStructType::FFuncs::New(PyTypeObject * InType,PyObject * InArgs,PyObject * InKwds)
```

AST · строки 784–787

```
786 Возвращает (PyObject*)FPyWrapperStruct::New(InType)
```

<a id="sym-316851"></a>

## InitializePyWrapperStructType::FFuncs::Dealloc

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.cpp, строка 789 · function

```
void InitializePyWrapperStructType::FFuncs::Dealloc(FPyWrapperStruct * InSelf)
```

Передаёт управление FPyWrapperStruct::Free с аргументами InSelf. Сам вызов записан как отдельная инструкция.

AST · строки 789–792

```
791 Вызывает FPyWrapperStruct::Free(InSelf)
```

<a id="sym-316852"></a>

## InitializePyWrapperStructType::FFuncs::Init

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.cpp, строка 794 · function

```
int InitializePyWrapperStructType::FFuncs::Init(FPyWrapperStruct * InSelf,PyObject * InArgs,PyObject * InKwds)
```

Возвращает результат FPyWrapperStruct::Init с аргументами InSelf. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 794–797

```
796 Возвращает FPyWrapperStruct::Init(InSelf)
```

<a id="sym-316853"></a>

## InitializePyWrapperStructType::FFuncs::Str

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.cpp, строка 799 · function

```
PyObject * InitializePyWrapperStructType::FFuncs::Str(FPyWrapperStruct * InSelf)
```

AST · строки 799–808

```
801 Если (!FPyWrapperStruct::ValidateInternalState(InSelf))
803   Возвращает nullptr
806 Объявляет — const FString ExportedStruct = PyUtil::GetFriendlyStructValue(InSelf->ScriptStruct, InSelf->StructInstance, PPF_IncludeTransient);
807 Возвращает PyUnicode_FromFormat("<Struct '%s' (%p) %s>", TCHAR_TO_UTF8(*InSelf->ScriptStruct->GetName()), InSelf->StructInstance, TCHAR_TO_UTF8(*ExportedStruct))
```

<a id="sym-316854"></a>

## InitializePyWrapperStructType::FFuncs::RichCmp

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.cpp, строка 810 · function

```
PyObject * InitializePyWrapperStructType::FFuncs::RichCmp(FPyWrapperStruct * InSelf,PyObject * InOther,int InOp)
```

AST · строки 810–841

```
812 Если (!FPyWrapperStruct::ValidateInternalState(InSelf))
814   Возвращает nullptr
817 Объявляет — auto PythonCmpOpToWrapperOp = [InOp]() -> PyGenUtil::EGeneratedWrappedOperatorType { switch (InOp) { case Py_EQ: return PyGenUtil::EGeneratedWrappedOperatorType::Equal; case Py_NE: return PyGenUtil::EGeneratedWrappedOperatorType::NotEqual; case Py_LT: return PyGenUtil::EGeneratedWrappedOperatorType::Less; case Py_LE: return PyGenUtil::EGeneratedWrappedOperatorType::LessEqual; case Py_GT: return PyGenUtil::EGeneratedWrappedOperatorType::Greater; case Py_GE: return PyGenUtil::EGeneratedWrappedOperatorType::GreaterEqual; default: checkf(false, TEXT("Unknown Python comparison type!")); break; } return PyGenUtil::EGeneratedWrappedOperatorType::Equal; };
840 Возвращает FPyWrapperStruct::CallOperator_Impl(InSelf, InOther, PythonCmpOpToWrapperOp())
```

<a id="sym-316855"></a>

## InitializePyWrapperStructType::FFuncs::RichCmp::__anon9dbab1470102

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.cpp, строка 818 · function

```
PyGenUtil::EGeneratedWrappedOperatorType InitializePyWrapperStructType::FFuncs::RichCmp::__anon9dbab1470102()
```

Лямбда AST · строки 818–838

```
817 Захват лямбды — [InOp]
819 Выбор ветви — switch (InOp)
821   Ветка Py_EQ
822     Возвращает PyGenUtil::EGeneratedWrappedOperatorType::Equal
823   Ветка Py_NE
824     Возвращает PyGenUtil::EGeneratedWrappedOperatorType::NotEqual
825   Ветка Py_LT
826     Возвращает PyGenUtil::EGeneratedWrappedOperatorType::Less
827   Ветка Py_LE
828     Возвращает PyGenUtil::EGeneratedWrappedOperatorType::LessEqual
829   Ветка Py_GT
830     Возвращает PyGenUtil::EGeneratedWrappedOperatorType::Greater
831   Ветка Py_GE
832     Возвращает PyGenUtil::EGeneratedWrappedOperatorType::GreaterEqual
833   Ветка default
834     Вызывает checkf(false, TEXT("Unknown Python comparison type!"))
835     Выходит из ближайшего цикла или switch — break;
837 Возвращает PyGenUtil::EGeneratedWrappedOperatorType::Equal
```

<a id="sym-316856"></a>

## InitializePyWrapperStructType::FFuncs::Hash

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.cpp, строка 843 · function

```
PyUtil::FPyHashType InitializePyWrapperStructType::FFuncs::Hash(FPyWrapperStruct * InSelf)
```

AST · строки 843–859

```
845 Если (!FPyWrapperStruct::ValidateInternalState(InSelf))
847   Возвращает -1
851 Если (InSelf->ScriptStruct->IsA<UUserDefinedStruct>() || (InSelf->ScriptStruct->GetCppStructOps() && InSelf->ScriptStruct->GetCppStructOps()->HasGetTypeHash()))
853   Объявляет — const PyUtil::FPyHashType PyHash = (PyUtil::FPyHashType)InSelf->ScriptStruct->GetStructTypeHash(InSelf->StructInstance);
854   Возвращает PyHash != -1 ? PyHash : 0
857 Вызывает PyUtil::SetPythonError(PyExc_Exception, InSelf, TEXT("Type cannot be hashed"))
858 Возвращает -1
```

<a id="sym-316857"></a>

## InitializePyWrapperStructType::FNumberFuncs::PyObjectResultToInt

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.cpp, строка 882 · function

```
int InitializePyWrapperStructType::FNumberFuncs::PyObjectResultToInt(PyObject * PyResult,int NotImplementedValue)
```

AST · строки 882–901

```
884 Объявляет — int Result = -1;
885 Если (PyResult)
887   Если (PyResult == Py_NotImplemented)
889     Записывает в Result значение NotImplementedValue
891   Иначе
891     Если (PyBool_Check(PyResult))
893       Записывает в Result значение (PyResult == Py_True) ? 1 : 0
895     Иначе
897       Вызывает PyConversion::Nativize(PyResult, Result)
900 Возвращает Result
```

<a id="sym-316858"></a>

## InitializePyWrapperStructType::FMethods::PostInit

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.cpp, строка 932 · function

```
PyObject * InitializePyWrapperStructType::FMethods::PostInit(FPyWrapperStruct * InSelf)
```

AST · строки 932–935

```
934 Операция — Py_RETURN_NONE
```

<a id="sym-316859"></a>

## InitializePyWrapperStructType::FMethods::Cast

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.cpp, строка 937 · function

```
PyObject * InitializePyWrapperStructType::FMethods::Cast(PyTypeObject * InType,PyObject * InArgs)
```

AST · строки 937–951

```
939 Объявляет — PyObject* PyObj = nullptr;
940 Если (PyArg_ParseTuple(InArgs, "O:cast", &PyObj))
942   Объявляет — PyObject* PyCastResult = (PyObject*)FPyWrapperStruct::CastPyObject(PyObj, InType);
943   Если (!PyCastResult)
945     Вызывает PyUtil::SetPythonError(PyExc_TypeError, InType, *FString::Printf(TEXT("Cannot cast type '%s' to '%s'"), *PyUtil::GetFriendlyTypename(PyObj), *PyUtil::GetFriendlyTypename(InType)))
947   Возвращает PyCastResult
950 Возвращает nullptr
```

<a id="sym-316860"></a>

## InitializePyWrapperStructType::FMethods::StaticStruct

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.cpp, строка 953 · function

```
PyObject * InitializePyWrapperStructType::FMethods::StaticStruct(PyTypeObject * InType)
```

AST · строки 953–957

```
955 Объявляет — UScriptStruct* Struct = FPyWrapperStructMetaData::GetStruct(InType);
956 Возвращает PyConversion::Pythonize(Struct)
```

<a id="sym-316861"></a>

## InitializePyWrapperStructType::FMethods::Copy

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.cpp, строка 959 · function

```
PyObject * InitializePyWrapperStructType::FMethods::Copy(FPyWrapperStruct * InSelf)
```

AST · строки 959–967

```
961 Если (!FPyWrapperStruct::ValidateInternalState(InSelf))
963   Возвращает nullptr
966 Возвращает (PyObject*)FPyWrapperStructFactory::Get().CreateInstance(InSelf->ScriptStruct, InSelf->StructInstance, FPyWrapperOwnerContext(), EPyConversionMethod::Copy)
```

<a id="sym-316862"></a>

## InitializePyWrapperStructType::FMethods::Assign

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.cpp, строка 969 · function

```
PyObject * InitializePyWrapperStructType::FMethods::Assign(FPyWrapperStruct * InSelf,PyObject * InArgs)
```

AST · строки 969–996

```
971 Если (!FPyWrapperStruct::ValidateInternalState(InSelf))
973   Возвращает nullptr
976 Объявляет — PyObject* PyObj = nullptr;
977 Если (!PyArg_ParseTuple(InArgs, "O:assign", &PyObj))
979   Возвращает nullptr
981 Вызывает check(PyObj)
983 Объявляет — FPyWrapperStructPtr PyStruct = FPyWrapperStructPtr::StealReference(FPyWrapperStruct::CastPyObject(PyObj, Py_TYPE(InSelf)));
984 Если (!PyStruct)
986   Вызывает PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Cannot cast type '%s' to '%s'"), *PyUtil::GetFriendlyTypename(PyObj), *PyUtil::GetFriendlyTypename(InSelf)))
987   Возвращает nullptr
990 Если (PyStruct && ensureAlways(PyStruct->ScriptStruct->IsChildOf(InSelf->ScriptStruct)))
992   Вызывает InSelf->ScriptStruct->CopyScriptStruct(InSelf->StructInstance, PyStruct->StructInstance)
995 Операция — Py_RETURN_NONE
```

<a id="sym-316863"></a>

## InitializePyWrapperStructType::FMethods::ToTuple

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.cpp, строка 998 · function

```
PyObject * InitializePyWrapperStructType::FMethods::ToTuple(FPyWrapperStruct * InSelf)
```

AST · строки 998–1016

```
1000 Объявляет — FPyObjectPtr PyDict = FPyObjectPtr::StealReference(FPyWrapperStruct::BreakStruct(InSelf));
1001 Если (!PyDict || !PyDict_Check(PyDict))
1003   Вызывает PyErr_SetString(PyExc_TypeError, "Expected a dictionary object")
1004   Возвращает nullptr
1008 Объявляет — FPyObjectPtr Values = FPyObjectPtr::StealReference(PyDict_Values(PyDict));
1009 Если (!Values)
1011   Возвращает nullptr
1015 Возвращает PyList_AsTuple(Values)
```

<a id="sym-316864"></a>

## InitializePyWrapperStructType::FMethods::ToDict

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.cpp, строка 1018 · function

```
PyObject * InitializePyWrapperStructType::FMethods::ToDict(FPyWrapperStruct * InSelf)
```

Возвращает результат FPyWrapperStruct::BreakStruct с аргументами InSelf. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1018–1021

```
1020 Возвращает FPyWrapperStruct::BreakStruct(InSelf)
```

<a id="sym-316865"></a>

## InitializePyWrapperStructType::FMethods::FindEditorPropertyImpl

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.cpp, строка 1023 · function

```
PyGenUtil::FGeneratedWrappedProperty InitializePyWrapperStructType::FMethods::FindEditorPropertyImpl(FPyWrapperStruct * InSelf,const FName InPythonPropName)
```

AST · строки 1023–1059

```
1025 Объявляет — PyGenUtil::FGeneratedWrappedProperty WrappedPropDef;
1027 Объявляет — const FName ResolvedName = FPyWrapperStructMetaData::ResolvePropertyName(InSelf, InPythonPropName);
1028 Объявляет — const FProperty* ResolvedProp = InSelf->ScriptStruct->FindPropertyByName(ResolvedName);
1029 Если (!ResolvedProp)
1031   Записывает в ResolvedProp значение InSelf->ScriptStruct->CustomFindProperty(ResolvedName)
1033 Если (!ResolvedProp)
1035   Вызывает PyUtil::SetPythonError(PyExc_Exception, InSelf, *FString::Printf(TEXT("Failed to find property '%s' for attribute '%s' on '%s'"), *ResolvedName.ToString(), *InPythonPropName.ToString(), *InSelf->ScriptStruct->GetName()))
1036   Возвращает WrappedPropDef
1039 Объявляет — TOptional<FString> PropDeprecationMessage;
1041 Объявляет — FString PropDeprecationMessageStr;
1042 Если (FPyWrapperStructMetaData::IsPropertyDeprecated(InSelf, InPythonPropName, &PropDeprecationMessageStr))
1044   Записывает в PropDeprecationMessage значение MoveTemp(PropDeprecationMessageStr)
1048 Если (PropDeprecationMessage.IsSet())
1050   Вызывает WrappedPropDef.SetProperty(ResolvedProp, PyGenUtil::FGeneratedWrappedProperty::SPF_None)
1051   Записывает в WrappedPropDef.DeprecationMessage значение MoveTemp(PropDeprecationMessage)
1053 Иначе
1055   Вызывает WrappedPropDef.SetProperty(ResolvedProp)
1058 Возвращает WrappedPropDef
```

<a id="sym-316866"></a>

## InitializePyWrapperStructType::FMethods::GetEditorProperty

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.cpp, строка 1061 · function

```
PyObject * InitializePyWrapperStructType::FMethods::GetEditorProperty(FPyWrapperStruct * InSelf,PyObject * InArgs,PyObject * InKwds)
```

AST · строки 1061–1090

```
1063 Если (!FPyWrapperStruct::ValidateInternalState(InSelf))
1065   Возвращает nullptr
1068 Объявляет — PyObject* PyNameObj = nullptr;
1070 Объявляет — static const char *ArgsKwdList[] = { "name", nullptr };
1071 Если (!PyArg_ParseTupleAndKeywords(InArgs, InKwds, "O:get_editor_property", (char**)ArgsKwdList, &PyNameObj))
1073   Возвращает nullptr
1076 Объявляет — FName Name;
1077 Если (!PyConversion::Nativize(PyNameObj, Name))
1079   Вызывает PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Failed to convert 'name' (%s) to 'Name'"), *PyUtil::GetFriendlyTypename(InSelf)))
1080   Возвращает nullptr
1083 Объявляет — const PyGenUtil::FGeneratedWrappedProperty WrappedPropDef = FindEditorPropertyImpl(InSelf, Name);
1084 Если (!WrappedPropDef.Prop)
1086   Возвращает nullptr
1089 Возвращает FPyWrapperStruct::GetPropertyValue(InSelf, WrappedPropDef, TCHAR_TO_UTF8(*Name.ToString()))
```

<a id="sym-316867"></a>

## InitializePyWrapperStructType::FMethods::SetEditorProperty

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.cpp, строка 1092 · function

```
PyObject * InitializePyWrapperStructType::FMethods::SetEditorProperty(FPyWrapperStruct * InSelf,PyObject * InArgs,PyObject * InKwds)
```

AST · строки 1092–1138

```
1094 Если (!FPyWrapperStruct::ValidateInternalState(InSelf))
1096   Возвращает nullptr
1099 Объявляет — PyObject* PyNameObj = nullptr;
1100 Объявляет — PyObject* PyValueObj = nullptr;
1101 Объявляет — PyObject* PyNotifyModeObj = nullptr;
1103 Объявляет — static const char *ArgsKwdList[] = { "name", "value", "notify_mode", nullptr };
1104 Если (!PyArg_ParseTupleAndKeywords(InArgs, InKwds, "OO|O:set_editor_property", (char**)ArgsKwdList, &PyNameObj, &PyValueObj, &PyNotifyModeObj))
1106   Возвращает nullptr
1109 Объявляет — FName Name;
1110 Если (!PyConversion::Nativize(PyNameObj, Name))
1112   Вызывает PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Failed to convert 'name' (%s) to 'Name'"), *PyUtil::GetFriendlyTypename(InSelf)))
1113   Возвращает nullptr
1116 Объявляет — static const UEnum* PropertyAccessChangeNotifyModeEnum = FindObjectChecked<UEnum>(nullptr, TEXT("/Script/CoreUObject.EPropertyAccessChangeNotifyMode"));
1118 Объявляет — EPropertyAccessChangeNotifyMode NotifyMode = EPropertyAccessChangeNotifyMode::Default;
1119 Если (PyNotifyModeObj && !PyConversion::NativizeEnumEntry(PyNotifyModeObj, PropertyAccessChangeNotifyModeEnum, NotifyMode))
1121   Вызывает PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Failed to convert 'notify_mode' (%s) to 'PropertyAccessChangeNotifyMode'"), *PyUtil::GetFriendlyTypename(PyNotifyModeObj)))
1122   Возвращает nullptr
1125 Объявляет — const PyGenUtil::FGeneratedWrappedProperty WrappedPropDef = FindEditorPropertyImpl(InSelf, Name);
1126 Если (!WrappedPropDef.Prop)
1128   Возвращает nullptr
1131 Объявляет — const int Result = FPyWrapperStruct::SetPropertyValue(InSelf, PyValueObj, WrappedPropDef, TCHAR_TO_UTF8(*Name.ToString()), NotifyMode, PropertyAccessUtil::EditorReadOnlyFlags);
1132 Если (Result != 0)
1134   Возвращает nullptr
1137 Операция — Py_RETURN_NONE
```

<a id="sym-316868"></a>

## InitializePyWrapperStructType::FMethods::SetEditorProperties

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.cpp, строка 1140 · function

```
PyObject * InitializePyWrapperStructType::FMethods::SetEditorProperties(FPyWrapperStruct * InSelf,PyObject * InArgs,PyObject * InKwds)
```

AST с фрагментами · строки 1140–1227

```
1142 Если (!FPyWrapperStruct::ValidateInternalState(InSelf))
1144   Возвращает nullptr
1147 Объявляет — PyObject* PyPropertyInfoDict = nullptr;
1148 Если (!PyArg_ParseTuple(InArgs, "O:set_editor_properties", &PyPropertyInfoDict))
1150   Возвращает nullptr
1153 Если (!PyUtil::IsMappingType(PyPropertyInfoDict))
1155   Вызывает PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("'property_info' (%s) is expected to be a mapping type (eg, dict)"), *PyUtil::GetFriendlyTypename(PyPropertyInfoDict)))
1156   Возвращает nullptr
1160 Операция — typedef TTuple<FName, PyGenUtil::FGeneratedWrappedProperty, FPyObjectPtr> FPropertyInfoPair;
1161 Объявляет — TArray<FPropertyInfoPair> PropertyInfos;
1163 Объявляет — FPyObjectPtr PyPropertyInfoDictIter = FPyObjectPtr::StealReference(PyObject_GetIter(PyPropertyInfoDict));
1164 Если (PyPropertyInfoDictIter)
1166   Объявляет — FPyObjectPtr PyKeyItem;
1167   Цикл с условием — while ((PyKeyItem = FPyObjectPtr::StealReference(PyIter_Next(PyPropertyInfoDictIter))))
1169     Объявляет — FName Name;
1170     Если (!PyConversion::Nativize(PyKeyItem, Name))
1172       Вызывает PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Failed to convert dict key (%s) to 'Name'"), *PyUtil::GetFriendlyTypename(PyKeyItem)))
1173       Возвращает nullptr
1176     Объявляет — PyGenUtil::FGeneratedWrappedProperty WrappedPropDef = FindEditorPropertyImpl(InSelf, Name);
1177     Если (!WrappedPropDef.Prop)
1179       Возвращает nullptr
1182     Объявляет — FPyObjectPtr PyValueItem = FPyObjectPtr::StealReference(PyObject_GetItem(PyPropertyInfoDict, PyKeyItem));
1183     Если (ensure(PyValueItem))
1185       Вызывает PropertyInfos.Add(MakeTuple(Name, MoveTemp(WrappedPropDef), MoveTemp(PyValueItem)))
1190   Если (PyErr_Occurred())
1192     Возвращает nullptr
1199 Объявляет — UObject* OwnerObjectInstance = InSelf->OwnerContext.FindChangeNotifyObject();
1200 Если (OwnerObjectInstance)
1202   Вызывает OwnerObjectInstance->PreEditChange(nullptr)
1204 Операция — ON_SCOPE_EXIT { if (OwnerObjectInstance) { OwnerObjectInstance->PostEditChange(); } }
1213 Перебор — for (const FPropertyInfoPair& PropertyInfo : PropertyInfos)
1215   Объявляет — const FName Name = PropertyInfo.Get<0>();
1216   Объявляет — const PyGenUtil::FGeneratedWrappedProperty& WrappedPropDef = PropertyInfo.Get<1>();
1217   Объявляет — PyObject* PyValueObj = PropertyInfo.Get<2>().GetPtr();
1219   Объявляет — const int Result = FPyWrapperStruct::SetPropertyValue(InSelf, PyValueObj, WrappedPropDef, TCHAR_TO_UTF8(*Name.ToString()), EPropertyAccessChangeNotifyMode::Never, PropertyAccessUtil::EditorReadOnlyFlags);
1220   Если (Result != 0)
1222     Возвращает nullptr
1226 Операция — Py_RETURN_NONE
```

<a id="sym-316869"></a>

## InitializePyWrapperStructType::FMethods::ExportToText

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.cpp, строка 1229 · function

```
PyObject * InitializePyWrapperStructType::FMethods::ExportToText(FPyWrapperStruct * InSelf)
```

AST · строки 1229–1239

```
1231 Если (!FPyWrapperStruct::ValidateInternalState(InSelf))
1233   Возвращает nullptr
1236 Объявляет — FString ExportedText;
1237 Вызывает InSelf->ScriptStruct->ExportText(ExportedText, InSelf->StructInstance, InSelf->StructInstance, nullptr, PPF_None, nullptr)
1238 Возвращает PyConversion::Pythonize(ExportedText)
```

<a id="sym-316870"></a>

## InitializePyWrapperStructType::FMethods::ImportFromText

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.cpp, строка 1241 · function

```
PyObject * InitializePyWrapperStructType::FMethods::ImportFromText(FPyWrapperStruct * InSelf,PyObject * InArgs,PyObject * InKwds)
```

AST · строки 1241–1294

```
1243 Если (!FPyWrapperStruct::ValidateInternalState(InSelf))
1245   Возвращает nullptr
1248 Объявляет — PyObject* PyContentObj = nullptr;
1249 Объявляет — static const char *ArgsKwdList[] = { "content", nullptr };
1250 Если (!PyArg_ParseTupleAndKeywords(InArgs, InKwds, "O:import_text", (char**)ArgsKwdList, &PyContentObj))
1252   Возвращает nullptr
1255 Объявляет — FString TextToImport;
1256 Если (PyConversion::Nativize(PyContentObj, TextToImport).Failed())
1258   Возвращает nullptr
1261 Операция — class FErrorPipe : public FOutputDevice { public: FPyWrapperStruct* Self; int32 NumErrors; FErrorPipe(FPyWrapperStruct* InSelf) : FOutputDevice() , Self(InSelf) , NumErrors(0) { } virtual void Serialize(const TCHAR* V, ELogVerbosity::Type Verbosity, const class FName& Category) override { if(Verbosity == ELogVerbosity::Fatal || Verbosity == ELogVerbosity::Error) { if(++NumErrors == 1) { PyUtil::SetPythonError(PyExc_RuntimeError, Self, V); } } else if(Verbosity == ELogVerbosity::Warning) { PyUtil::SetPythonWarning(PyExc_RuntimeWarning, Self, V); } } }
1291 Объявляет — FErrorPipe ErrorPipe(InSelf);
1292 Вызывает InSelf->ScriptStruct->ImportText(*TextToImport, InSelf->StructInstance, nullptr, PPF_None, &ErrorPipe, InSelf->ScriptStruct->GetName())
1293 Возвращает PyConversion::Pythonize(ErrorPipe.NumErrors == 0)
```

<a id="sym-316871"></a>

## InitializePyWrapperStructType::FMethods::ImportFromText::FErrorPipe::FErrorPipe

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.cpp, строка 1268 · function

```
InitializePyWrapperStructType::FMethods::ImportFromText::FErrorPipe::FErrorPipe(FPyWrapperStruct * InSelf)
```

AST · строки 1268–1273

```
1269 Инициализирует — : FOutputDevice() , Self(InSelf) , NumErrors(0)
1272 Пустое тело функции.
```

<a id="sym-316872"></a>

## InitializePyWrapperStructType::FMethods::ImportFromText::FErrorPipe::Serialize

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.cpp, строка 1275 · function

```
void InitializePyWrapperStructType::FMethods::ImportFromText::FErrorPipe::Serialize(const TCHAR * V,ELogVerbosity::Type Verbosity,const class FName & Category)
```

AST · строки 1275–1288

```
1277 Если (Verbosity == ELogVerbosity::Fatal || Verbosity == ELogVerbosity::Error)
1279   Если (++NumErrors == 1)
1281     Вызывает PyUtil::SetPythonError(PyExc_RuntimeError, Self, V)
1284 Иначе
1284   Если (Verbosity == ELogVerbosity::Warning)
1286     Вызывает PyUtil::SetPythonWarning(PyExc_RuntimeWarning, Self, V)
```

<a id="sym-316873"></a>

## FPyWrapperStructMetaData::FPyWrapperStructMetaData

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.cpp, строка 1366 · function

```
FPyWrapperStructMetaData::FPyWrapperStructMetaData()
```

AST · строки 1366–1369

```
1367 Инициализирует — : Struct(nullptr)
1368 Пустое тело функции.
```

<a id="sym-316874"></a>

## FPyWrapperStructMetaData::AddTypeReferencedObjects

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.cpp, строка 1371 · function

```
void FPyWrapperStructMetaData::AddTypeReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами Struct. Сам вызов записан как отдельная инструкция.

AST · строки 1371–1374

```
1373 Вызывает Collector.AddReferencedObject(Struct)
```

<a id="sym-316875"></a>

## FPyWrapperStructMetaData::AddInstanceReferencedObjects

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.cpp, строка 1376 · function

```
void FPyWrapperStructMetaData::AddInstanceReferencedObjects(FPyWrapperBase * Instance,FReferenceCollector & Collector)
```

AST · строки 1376–1385

```
1378 Объявляет — FPyWrapperStruct* Self = static_cast<FPyWrapperStruct*>(Instance);
1380 Вызывает Collector.AddReferencedObject(Self->ScriptStruct)
1381 Если (Self->ScriptStruct && Self->StructInstance && !Self->OwnerContext.HasOwner())
1383   Вызывает FPyReferenceCollector::AddReferencedObjectsFromStruct(Collector, Self->ScriptStruct, Self->StructInstance)
```

<a id="sym-316876"></a>

## FPyWrapperStructMetaData::GetStruct

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.cpp, строка 1387 · function

```
UScriptStruct * FPyWrapperStructMetaData::GetStruct(PyTypeObject * PyType)
```

AST · строки 1387–1391

```
1389 Объявляет — FPyWrapperStructMetaData* PyWrapperMetaData = FPyWrapperStructMetaData::GetMetaData(PyType);
1390 Возвращает PyWrapperMetaData ? PyWrapperMetaData->Struct : nullptr
```

<a id="sym-316877"></a>

## FPyWrapperStructMetaData::GetStruct

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.cpp, строка 1393 · function

```
UScriptStruct * FPyWrapperStructMetaData::GetStruct(FPyWrapperStruct * Instance)
```

AST · строки 1393–1396

```
1395 Возвращает GetStruct(Py_TYPE(Instance))
```

<a id="sym-316878"></a>

## FPyWrapperStructMetaData::ResolvePropertyName

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.cpp, строка 1398 · function

```
FName FPyWrapperStructMetaData::ResolvePropertyName(PyTypeObject * PyType,const FName InPythonPropertyName)
```

AST · строки 1398–1415

```
1400 Если (FPyWrapperStructMetaData* PyWrapperMetaData = FPyWrapperStructMetaData::GetMetaData(PyType))
1402   Если (const FName* MappedPropName = PyWrapperMetaData->PythonProperties.Find(InPythonPropertyName))
1404     Возвращает *MappedPropName
1407   Если (const UScriptStruct* SuperStruct = PyWrapperMetaData->Struct ? Cast<UScriptStruct>(PyWrapperMetaData->Struct->GetSuperStruct()) : nullptr)
1409     Объявляет — PyTypeObject* SuperStructPyType = FPyWrapperTypeRegistry::Get().GetWrappedStructType(SuperStruct);
1410     Возвращает ResolvePropertyName(SuperStructPyType, InPythonPropertyName)
1414 Возвращает InPythonPropertyName
```

<a id="sym-316879"></a>

## FPyWrapperStructMetaData::ResolvePropertyName

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.cpp, строка 1417 · function

```
FName FPyWrapperStructMetaData::ResolvePropertyName(FPyWrapperStruct * Instance,const FName InPythonPropertyName)
```

AST · строки 1417–1420

```
1419 Возвращает ResolvePropertyName(Py_TYPE(Instance), InPythonPropertyName)
```

<a id="sym-316880"></a>

## FPyWrapperStructMetaData::IsPropertyDeprecated

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.cpp, строка 1422 · function

```
bool FPyWrapperStructMetaData::IsPropertyDeprecated(PyTypeObject * PyType,const FName InPythonPropertyName,FString * OutDeprecationMessage)
```

AST · строки 1422–1443

```
1424 Если (FPyWrapperStructMetaData* PyWrapperMetaData = FPyWrapperStructMetaData::GetMetaData(PyType))
1426   Если (const FString* DeprecationMessage = PyWrapperMetaData->PythonDeprecatedProperties.Find(InPythonPropertyName))
1428     Если (OutDeprecationMessage)
1430       Записывает в *OutDeprecationMessage значение *DeprecationMessage
1432     Возвращает true
1435   Если (const UScriptStruct* SuperStruct = PyWrapperMetaData->Struct ? Cast<UScriptStruct>(PyWrapperMetaData->Struct->GetSuperStruct()) : nullptr)
1437     Объявляет — PyTypeObject* SuperStructPyType = FPyWrapperTypeRegistry::Get().GetWrappedStructType(SuperStruct);
1438     Возвращает IsPropertyDeprecated(SuperStructPyType, InPythonPropertyName, OutDeprecationMessage)
1442 Возвращает false
```

<a id="sym-316881"></a>

## FPyWrapperStructMetaData::IsPropertyDeprecated

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.cpp, строка 1445 · function

```
bool FPyWrapperStructMetaData::IsPropertyDeprecated(FPyWrapperStruct * Instance,const FName InPythonPropertyName,FString * OutDeprecationMessage)
```

AST · строки 1445–1448

```
1447 Возвращает IsPropertyDeprecated(Py_TYPE(Instance), InPythonPropertyName, OutDeprecationMessage)
```

<a id="sym-316882"></a>

## FPyWrapperStructMetaData::IsStructDeprecated

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.cpp, строка 1450 · function

```
bool FPyWrapperStructMetaData::IsStructDeprecated(PyTypeObject * PyType,FString * OutDeprecationMessage)
```

AST · строки 1450–1465

```
1452 Если (FPyWrapperStructMetaData* PyWrapperMetaData = FPyWrapperStructMetaData::GetMetaData(PyType))
1454   Если (PyWrapperMetaData->DeprecationMessage.IsSet())
1456     Если (OutDeprecationMessage)
1458       Записывает в *OutDeprecationMessage значение PyWrapperMetaData->DeprecationMessage.GetValue()
1460     Возвращает true
1464 Возвращает false
```

<a id="sym-316883"></a>

## FPyWrapperStructMetaData::IsStructDeprecated

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.cpp, строка 1467 · function

```
bool FPyWrapperStructMetaData::IsStructDeprecated(FPyWrapperStruct * Instance,FString * OutDeprecationMessage)
```

AST · строки 1467–1470

```
1469 Возвращает IsStructDeprecated(Py_TYPE(Instance), OutDeprecationMessage)
```

<a id="sym-316884"></a>

## FPythonGeneratedStructBuilder::FPythonGeneratedStructBuilder

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.cpp, строка 1475 · function

```
FPythonGeneratedStructBuilder::FPythonGeneratedStructBuilder(UScriptStruct * InSuperStruct,PyTypeObject * InPyType)
```

AST · строки 1475–1493

```
1476 Инициализирует — : StructName() , PyType(InPyType) , OldStruct(nullptr) , NewStruct(nullptr)
1481 Объявляет — UObject* StructOuter = nullptr;
1482 Вызывает PyUtil::GetGeneratedTypeOuterAndName(PyType, StructOuter, StructName)
1485 Записывает в OldStruct значение FindObject<UPythonGeneratedStruct>(StructOuter, *StructName)
1488 Объявляет — const FString NewStructName = MakeUniqueObjectName(StructOuter, UPythonGeneratedStruct::StaticClass(), *FString::Printf(TEXT("%s_NEWINST"), *StructName)).ToString();
1489 Записывает в NewStruct значение NewObject<UPythonGeneratedStruct>(StructOuter, *NewStructName, RF_Public | RF_Transient)
1490 Вызывает NewStruct->SetMetaData(TEXT("DisplayName"), *PyUtil::GetGeneratedTypeDisplayName(PyType))
1491 Вызывает NewStruct->SetMetaData(TEXT("BlueprintType"), TEXT("true"))
1492 Вызывает NewStruct->SetSuperStruct(InSuperStruct)
```

<a id="sym-316885"></a>

## FPythonGeneratedStructBuilder::~FPythonGeneratedStructBuilder

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.cpp, строка 1495 · function

```
FPythonGeneratedStructBuilder::~FPythonGeneratedStructBuilder()
```

AST с фрагментами · строки 1495–1507

```
1498 Если (NewStruct)
1500   Вызывает NewStruct->ClearFlags(RF_Public | RF_Standalone)
1501   Записывает в NewStruct значение nullptr
1503   Объявляет — Py_BEGIN_ALLOW_THREADS CollectGarbage(GARBAGE_COLLECTION_KEEPFLAGS);
1505   Операция — Py_END_ALLOW_THREADS
```

<a id="sym-316886"></a>

## FPythonGeneratedStructBuilder::Finalize

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.cpp, строка 1509 · function

```
UPythonGeneratedStruct * FPythonGeneratedStructBuilder::Finalize(FPyObjectPtr InPyPostInitFunction)
```

AST · строки 1509–1580

```
1512 Записывает в NewStruct->PyPostInitFunction значение InPyPostInitFunction
1513 Если (!NewStruct->PyPostInitFunction)
1515   Возвращает nullptr
1519 Если (!RegisterDescriptors())
1521   Возвращает nullptr
1525 Вызывает PyType_Modified(PyType)
1528 Объявляет — TArray<PyGenUtil::FGeneratedWrappedMethodParameter> StructInitParams;
1529 Если (const FPyWrapperStructMetaData* SuperMetaData = FPyWrapperStructMetaData::GetMetaData(PyType->tp_base))
1531   Записывает в StructInitParams значение SuperMetaData->InitParams
1533 Перебор — for (const TSharedPtr<PyGenUtil::FPropertyDef>& PropDef : NewStruct->PropertyDefs)
1535   Если (!PropDef->GeneratedWrappedGetSet.Prop.DeprecationMessage.IsSet())
1537     Объявляет — PyGenUtil::FGeneratedWrappedMethodParameter& StructInitParam = StructInitParams.AddDefaulted_GetRef();
1538     Записывает в StructInitParam.ParamName значение PropDef->GeneratedWrappedGetSet.GetSetName
1539     Записывает в StructInitParam.ParamProp значение PropDef->GeneratedWrappedGetSet.Prop.Prop
1540     Записывает в StructInitParam.ParamDefaultValue значение FString()
1545 Если (OldStruct)
1547   Вызывает PrepareOldStructForReinstancing()
1550 Записывает в NewStruct->StructRedirector значение CreatePythonTypeLegacyRedirector(PyUtil::GetCleanTypename(PyType), FTopLevelAssetPath(NewStruct->GetOuter()->GetFName(), *StructName))
1551 Если (NewStruct->StructRedirector)
1553   Записывает в NewStruct->StructRedirector->DestinationObject значение NewStruct
1555 Вызывает NewStruct->Rename(*StructName, nullptr, REN_DontCreateRedirectors)
1558 Вызывает NewStruct->Bind()
1559 Вызывает NewStruct->StaticLink(true)
1562 Записывает в NewStruct->PyMetaData.Struct значение NewStruct
1563 Записывает в NewStruct->PyMetaData.InitParams значение MoveTemp(StructInitParams)
1564 Вызывает FPyWrapperStructMetaData::SetMetaData(PyType, &NewStruct->PyMetaData)
1567 Записывает в NewStruct->PyType значение FPyTypeObjectPtr::NewReference(PyType)
1568 Вызывает FPyWrapperTypeRegistry::Get().RegisterWrappedStructType(NewStruct, PyType, false)
1571 Если (OldStruct)
1573   Вызывает FPyWrapperTypeReinstancer::Get().AddPendingStruct(OldStruct, NewStruct)
1577 Объявляет — UPythonGeneratedStruct* FinalizedStruct = NewStruct;
1578 Записывает в NewStruct значение nullptr
1579 Возвращает FinalizedStruct
```

<a id="sym-316887"></a>

## FPythonGeneratedStructBuilder::CreatePropertyFromDefinition

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.cpp, строка 1582 · function

```
bool FPythonGeneratedStructBuilder::CreatePropertyFromDefinition(const FString & InFieldName,FPyFPropertyDef * InPyPropDef)
```

AST · строки 1582–1622

```
1584 Объявляет — UScriptStruct* SuperStruct = Cast<UScriptStruct>(NewStruct->GetSuperStruct());
1587 Объявляет — const FName PropName = FPyWrapperStructMetaData::ResolvePropertyName(PyType->tp_base, *InFieldName);
1588 Если (SuperStruct && SuperStruct->FindPropertyByName(PropName))
1590   Вызывает PyUtil::SetPythonError(PyExc_Exception, PyType, *FString::Printf(TEXT("Property '%s' (%s) cannot override a property from the base type"), *InFieldName, *PyUtil::GetFriendlyTypename(InPyPropDef->PropType)))
1591   Возвращает false
1595 Если (!InPyPropDef->GetterFuncName.IsEmpty() || !InPyPropDef->SetterFuncName.IsEmpty())
1597   Вызывает PyUtil::SetPythonError(PyExc_Exception, PyType, *FString::Printf(TEXT("Struct property '%s' (%s) has a getter or setter, which is not supported on structs"), *InFieldName, *PyUtil::GetFriendlyTypename(InPyPropDef->PropType)))
1598   Возвращает false
1602 Объявляет — FProperty* Prop = PyUtil::CreateProperty(InPyPropDef->PropType, 1, NewStruct, PropName);
1603 Если (!Prop)
1605   Вызывает PyUtil::SetPythonError(PyExc_Exception, PyType, *FString::Printf(TEXT("Failed to create property for '%s' (%s)"), *InFieldName, *PyUtil::GetFriendlyTypename(InPyPropDef->PropType)))
1606   Возвращает false
1608 Обновляет Prop->PropertyFlags операцией |= с (CPF_Edit | CPF_BlueprintVisible)
1609 Вызывает FPyFPropertyDef::ApplyMetaData(InPyPropDef, Prop)
1610 Вызывает NewStruct->AddCppProperty(Prop)
1613 Объявляет — PyGenUtil::FPropertyDef& PropDef = *NewStruct->PropertyDefs.Add_GetRef(MakeShared<PyGenUtil::FPropertyDef>());
1614 Записывает в PropDef.GeneratedWrappedGetSet.GetSetName значение PyGenUtil::TCHARToUTF8Buffer(*InFieldName)
1615 Записывает в PropDef.GeneratedWrappedGetSet.GetSetDoc значение PyGenUtil::TCHARToUTF8Buffer(*FString::Printf(TEXT("type: %s\n%s"), *PyGenUtil::GetPropertyPythonType(Prop), *PyGenUtil::GetFieldTooltip(Prop)))
1616 Вызывает PropDef.GeneratedWrappedGetSet.Prop.SetProperty(Prop)
1617 Записывает в PropDef.GeneratedWrappedGetSet.GetCallback значение (getter)&FPyWrapperStruct::Getter_Impl
1618 Записывает в PropDef.GeneratedWrappedGetSet.SetCallback значение (setter)&FPyWrapperStruct::Setter_Impl
1619 Вызывает PropDef.GeneratedWrappedGetSet.ToPython(PropDef.PyGetSet)
1621 Возвращает true
```

<a id="sym-316888"></a>

## FPythonGeneratedStructBuilder::RegisterDescriptors

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.cpp, строка 1625 · function

```
bool FPythonGeneratedStructBuilder::RegisterDescriptors()
```

AST · строки 1625–1643

```
1627 Перебор — for (const TSharedPtr<PyGenUtil::FPropertyDef>& PropDef : NewStruct->PropertyDefs)
1629   Объявляет — FPyObjectPtr GetSetDesc = FPyObjectPtr::StealReference(PyDescr_NewGetSet(PyType, &PropDef->PyGetSet));
1630   Если (!GetSetDesc)
1632     Вызывает PyUtil::SetPythonError(PyExc_Exception, PyType, *FString::Printf(TEXT("Failed to create descriptor for '%s'"), UTF8_TO_TCHAR(PropDef->PyGetSet.name)))
1633     Возвращает false
1635   Если (PyDict_SetItemString(PyType->tp_dict, PropDef->PyGetSet.name, GetSetDesc) != 0)
1637     Вызывает PyUtil::SetPythonError(PyExc_Exception, PyType, *FString::Printf(TEXT("Failed to assign descriptor for '%s'"), UTF8_TO_TCHAR(PropDef->PyGetSet.name)))
1638     Возвращает false
1642 Возвращает true
```

<a id="sym-316889"></a>

## FPythonGeneratedStructBuilder::PrepareOldStructForReinstancing

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.cpp, строка 1645 · function

```
void FPythonGeneratedStructBuilder::PrepareOldStructForReinstancing()
```

AST · строки 1645–1654

```
1647 Вызывает check(OldStruct)
1649 Объявляет — const FString OldStructName = MakeUniqueObjectName(OldStruct->GetOuter(), OldStruct->GetClass(), *FString::Printf(TEXT("%s_REINST"), *OldStruct->GetName())).ToString();
1650 Вызывает OldStruct->SetFlags(RF_NewerVersionExists)
1651 Вызывает OldStruct->ClearFlags(RF_Public | RF_Standalone)
1652 Вызывает OldStruct->Rename(*OldStructName, nullptr, REN_DontCreateRedirectors)
1653 Вызывает OldStruct->UnregisterGeneratedType()
```

<a id="sym-316890"></a>

## UPythonGeneratedStruct::AddReferencedObjects

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.cpp, строка 1662 · function

```
void UPythonGeneratedStruct::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

AST · строки 1662–1668

```
1664 Вызывает Super::AddReferencedObjects(InThis, Collector)
1666 Объявляет — UPythonGeneratedStruct* This = CastChecked<UPythonGeneratedStruct>(InThis);
1667 Вызывает Collector.AddReferencedObject(This->StructRedirector, This)
```

<a id="sym-316891"></a>

## UPythonGeneratedStruct::PostRename

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.cpp, строка 1670 · function

```
void UPythonGeneratedStruct::PostRename(UObject * OldOuter,const FName OldName)
```

AST · строки 1670–1679

```
1672 Вызывает Super::PostRename(OldOuter, OldName)
1674 Если (PyType)
1676   Вызывает FPyWrapperTypeRegistry::Get().UnregisterWrappedStructType(FSoftObjectPath::ConstructFromAssetPath(FTopLevelAssetPath(OldOuter->GetFName(), OldName)), PyType, false)
1677   Вызывает FPyWrapperTypeRegistry::Get().RegisterWrappedStructType(this, PyType, false)
```

<a id="sym-316892"></a>

## UPythonGeneratedStruct::InitializeStruct

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.cpp, строка 1681 · function

```
void UPythonGeneratedStruct::InitializeStruct(void * Dest,int32 ArrayDim) const
```

AST · строки 1681–1712

```
1683 Вызывает Super::InitializeStruct(Dest, ArrayDim)
1687 Объявляет — FPyScopedGIL GIL;
1689 Если (PyPostInitFunction)
1691   Объявляет — TGuardValue<bool> IsRunningUserScriptGuard(UE::Python::Private::GIsRunningUserScript, true);
1693   Объявляет — const int32 Stride = GetStructureSize();
1694   Цикл — for (int32 ArrIndex = 0; ArrIndex < ArrayDim; ++ArrIndex)
1696     Объявляет — void* StructInstance = static_cast<uint8*>(Dest) + (ArrIndex * Stride);
1697     Объявляет — FPyObjectPtr PySelf = FPyObjectPtr::StealReference((PyObject*)FPyWrapperStructFactory::Get().CreateInstance((UPythonGeneratedStruct*)this, StructInstance, FPyWrapperOwnerContext(Py_None), EPyConversionMethod::Reference));
1698     Если (PySelf && ensureAlwaysMsgf(PySelf->ob_type == PyType, TEXT("Struct instance (struct: %s) had an unexpected PyType when calling InitializeStruct! Self is '%s' but we expected '%s'"), *GetPathName(), *PyUtil::GetFriendlyTypename(PySelf), *PyUtil::GetFriendlyTypename(PyType)))
1700       Объявляет — FPyObjectPtr PyArgs = FPyObjectPtr::StealReference(PyTuple_New(1));
1701       Вызывает PyTuple_SetItem(PyArgs, 0, PySelf.Release())
1703       Объявляет — FPyObjectPtr Result = FPyObjectPtr::StealReference(PyObject_CallObject((PyObject*)PyPostInitFunction.GetPtr(), PyArgs));
1704       Если (!Result)
1706         Вызывает PyUtil::ReThrowPythonError()
```

<a id="sym-316893"></a>

## UPythonGeneratedStruct::BeginDestroy

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.cpp, строка 1714 · function

```
void UPythonGeneratedStruct::BeginDestroy()
```

AST · строки 1714–1718

```
1716 Вызывает ReleasePythonResources()
1717 Вызывает Super::BeginDestroy()
```

<a id="sym-316894"></a>

## UPythonGeneratedStruct::ReleasePythonResources

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.cpp, строка 1720 · function

```
void UPythonGeneratedStruct::ReleasePythonResources()
```

AST · строки 1720–1740

```
1723 Если (Py_IsInitialized())
1725   Объявляет — FPyScopedGIL GIL;
1726   Вызывает UnregisterGeneratedType()
1727   Вызывает FPyWrapperStructMetaData::SetMetaData(PyType.Get(), nullptr)
1728   Вызывает PyType.Reset()
1729   Вызывает PyPostInitFunction.Reset()
1731 Иначе
1734   Вызывает PyType.Release()
1735   Вызывает PyPostInitFunction.Release()
1738 Вызывает PropertyDefs.Reset()
1739 Записывает в PyMetaData значение FPyWrapperStructMetaData()
```

<a id="sym-316895"></a>

## UPythonGeneratedStruct::UnregisterGeneratedType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.cpp, строка 1742 · function

```
void UPythonGeneratedStruct::UnregisterGeneratedType()
```

AST · строки 1742–1748

```
1744 Если (PyType)
1746   Вызывает FPyWrapperTypeRegistry::Get().UnregisterWrappedStructType(this, PyType, false)
```

<a id="sym-316896"></a>

## UPythonGeneratedStruct::GenerateStruct

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.cpp, строка 1750 · function

```
UPythonGeneratedStruct * UPythonGeneratedStruct::GenerateStruct(PyTypeObject * InPyType)
```

AST · строки 1750–1803

```
1753 Объявляет — UScriptStruct* SuperStruct = nullptr;
1754 Если (InPyType->tp_base != &PyWrapperStructType)
1756   Записывает в SuperStruct значение FPyWrapperStructMetaData::GetStruct(InPyType->tp_base)
1757   Если (!SuperStruct)
1759     Вызывает PyUtil::SetPythonError(PyExc_Exception, InPyType, TEXT("No super struct could be found for this Python type"))
1760     Возвращает nullptr
1765 Объявляет — FPythonGeneratedStructBuilder PythonStructBuilder(SuperStruct, InPyType);
1769 Объявляет — PyObject* FieldKey = nullptr;
1770 Объявляет — PyObject* FieldValue = nullptr;
1771 Объявляет — Py_ssize_t FieldIndex = 0;
1772 Цикл с условием — while (PyDict_Next(InPyType->tp_dict, &FieldIndex, &FieldKey, &FieldValue))
1774   Объявляет — const FString FieldName = PyUtil::PyObjectToUEString(FieldKey);
1776   Если (PyObject_IsInstance(FieldValue, (PyObject*)&PyUValueDefType) == 1)
1779     Вызывает PyUtil::SetPythonError(PyExc_Exception, InPyType, TEXT("Structs do not support values"))
1780     Возвращает nullptr
1783   Если (PyObject_IsInstance(FieldValue, (PyObject*)&PyFPropertyDefType) == 1)
1785     Объявляет — FPyFPropertyDef* PyPropDef = (FPyFPropertyDef*)FieldValue;
1786     Если (!PythonStructBuilder.CreatePropertyFromDefinition(FieldName, PyPropDef))
1788       Возвращает nullptr
1792   Если (PyObject_IsInstance(FieldValue, (PyObject*)&PyUFunctionDefType) == 1)
1795     Вызывает PyUtil::SetPythonError(PyExc_Exception, InPyType, TEXT("Structs do not support methods"))
1796     Возвращает nullptr
1802 Возвращает PythonStructBuilder.Finalize(FPyObjectPtr::StealReference(PyGenUtil::GetPostInitFunc(InPyType)))
```

<a id="sym-316897"></a>

## InitializePyWrapperStruct

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.h, строка 22 · prototype

```
void InitializePyWrapperStruct(PyGenUtil::FNativePythonModule & ModuleInfo)
```

[Разбор связанной реализации](symbols-0317.md#sym-316824)

Комментарий исходника

```
Initialize the PyWrapperStruct types and add them to the given Python module
```

<a id="sym-316898"></a>

## FPyWrapperStruct::New

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.h, строка 37 · prototype

```
FPyWrapperStruct * FPyWrapperStruct::New(PyTypeObject * InType)
```

[Разбор связанной реализации](symbols-0317.md#sym-316828)

Комментарий исходника

```
New this wrapper instance (called via tp_new for Python, or directly in C++)
```

<a id="sym-316899"></a>

## FPyWrapperStruct::Free

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.h, строка 40 · prototype

```
void FPyWrapperStruct::Free(FPyWrapperStruct * InSelf)
```

[Разбор связанной реализации](symbols-0317.md#sym-316829)

Комментарий исходника

```
Free this wrapper instance (called via tp_dealloc for Python)
```

<a id="sym-316900"></a>

## FPyWrapperStruct::Init

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.h, строка 43 · prototype

```
int FPyWrapperStruct::Init(FPyWrapperStruct * InSelf)
```

[Разбор связанной реализации](symbols-0317.md#sym-316830)

Комментарий исходника

```
Initialize this wrapper instance (called via tp_init for Python, or directly in C++)
```

<a id="sym-316901"></a>

## FPyWrapperStruct::Init

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.h, строка 46 · prototype

```
int FPyWrapperStruct::Init(FPyWrapperStruct * InSelf,const FPyWrapperOwnerContext & InOwnerContext,UScriptStruct * InStruct,void * InValue,const EPyConversionMethod InConversionMethod)
```

[Разбор связанной реализации](symbols-0317.md#sym-316831)

Комментарий исходника

```
Initialize this wrapper instance to the given value (called via tp_init for Python, or directly in C++)
```

<a id="sym-316902"></a>

## FPyWrapperStruct::Deinit

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.h, строка 49 · prototype

```
void FPyWrapperStruct::Deinit(FPyWrapperStruct * InSelf)
```

[Разбор связанной реализации](symbols-0317.md#sym-316832)

Комментарий исходника

```
Deinitialize this wrapper instance (called via Init and Free to restore the instance to its New state)
```

<a id="sym-316903"></a>

## FPyWrapperStruct::ValidateInternalState

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.h, строка 52 · prototype

```
bool FPyWrapperStruct::ValidateInternalState(FPyWrapperStruct * InSelf)
```

[Разбор связанной реализации](symbols-0317.md#sym-316833)

Комментарий исходника

```
Called to validate the internal state of this wrapper instance prior to operating on it (should be called by all functions that expect to operate on an initialized type; will set an error state on failure)
```

<a id="sym-316904"></a>

## FPyWrapperStruct::CastPyObject

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.h, строка 55 · prototype

```
FPyWrapperStruct * FPyWrapperStruct::CastPyObject(PyObject * InPyObject,FPyConversionResult * OutCastResult=nullptr)
```

[Разбор связанной реализации](symbols-0317.md#sym-316834)

Комментарий исходника

```
Cast the given Python object to this wrapped type (returns a new reference)
```

<a id="sym-316905"></a>

## FPyWrapperStruct::CastPyObject

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.h, строка 58 · prototype

```
FPyWrapperStruct * FPyWrapperStruct::CastPyObject(PyObject * InPyObject,PyTypeObject * InType,FPyConversionResult * OutCastResult=nullptr)
```

[Разбор связанной реализации](symbols-0317.md#sym-316835)

Комментарий исходника

```
Cast the given Python object to this wrapped type, or attempt to convert the type into a new wrapped instance (returns a new reference)
```

<a id="sym-316906"></a>

## FPyWrapperStruct::MakeStruct

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.h, строка 61 · prototype

```
int FPyWrapperStruct::MakeStruct(FPyWrapperStruct * InSelf,PyObject * InArgs,PyObject * InKwds)
```

[Разбор связанной реализации](symbols-0317.md#sym-316836)

Комментарий исходника

```
"Make" this struct from the given arguments, either using a custom make function or by setting the named property values on this instance (called via generated code)
```

<a id="sym-316907"></a>

## FPyWrapperStruct::BreakStruct

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.h, строка 64 · prototype

```
PyObject * FPyWrapperStruct::BreakStruct(FPyWrapperStruct * InSelf)
```

[Разбор связанной реализации](symbols-0317.md#sym-316837)

Комментарий исходника

```
"Break" this struct into a tuple, either using a custom break function or by getting each property value on this instance (called via generated code)
```

<a id="sym-316908"></a>

## FPyWrapperStruct::GetPropertyValue

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.h, строка 67 · prototype

```
PyObject * FPyWrapperStruct::GetPropertyValue(FPyWrapperStruct * InSelf,const PyGenUtil::FGeneratedWrappedProperty & InPropDef,const char * InPythonAttrName)
```

[Разбор связанной реализации](symbols-0317.md#sym-316838)

Комментарий исходника

```
Get a property value from this instance (called via generated code)
```

<a id="sym-316909"></a>

## FPyWrapperStruct::SetPropertyValue

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.h, строка 70 · prototype

```
int FPyWrapperStruct::SetPropertyValue(FPyWrapperStruct * InSelf,PyObject * InValue,const PyGenUtil::FGeneratedWrappedProperty & InPropDef,const char * InPythonAttrName,const EPropertyAccessChangeNotifyMode InNotifyMode=EPropertyAccessChangeNotifyMode::Never,const uint64 InReadOnlyFlags=PropertyAccessUtil::RuntimeReadOnlyFlags)
```

[Разбор связанной реализации](symbols-0317.md#sym-316839)

Комментарий исходника

```
Set a property value on this instance (called via generated code)
```

<a id="sym-316910"></a>

## FPyWrapperStruct::CallMakeFunction_Impl

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.h, строка 73 · prototype

```
int FPyWrapperStruct::CallMakeFunction_Impl(FPyWrapperStruct * InSelf,PyObject * InArgs,PyObject * InKwds,const PyGenUtil::FGeneratedWrappedFunction & InFuncDef)
```

[Разбор связанной реализации](symbols-0317.md#sym-316840)

Комментарий исходника

```
Call a make function on this instance (MakeStruct internal use only)
```

<a id="sym-316911"></a>

## FPyWrapperStruct::CallBreakFunction_Impl

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.h, строка 76 · prototype

```
PyObject * FPyWrapperStruct::CallBreakFunction_Impl(FPyWrapperStruct * InSelf,const PyGenUtil::FGeneratedWrappedFunction & InFuncDef)
```

[Разбор связанной реализации](symbols-0317.md#sym-316841)

Комментарий исходника

```
Call a break function on this instance (BreakStruct internal use only)
```

<a id="sym-316912"></a>

## FPyWrapperStruct::CallDynamicFunction_Impl

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.h, строка 79 · prototype

```
PyObject * FPyWrapperStruct::CallDynamicFunction_Impl(FPyWrapperStruct * InSelf,PyObject * InArgs,PyObject * InKwds,const PyGenUtil::FGeneratedWrappedFunction & InFuncDef,const PyGenUtil::FGeneratedWrappedMethodParameter & InSelfParam,const PyGenUtil::FGeneratedWrappedMethodParameter & InSelfReturn,const char * InPythonFuncName)
```

[Разбор связанной реализации](symbols-0317.md#sym-316842)

Комментарий исходника

```
Call a dynamic function on this instance (CallFunction internal use only)
```

<a id="sym-316913"></a>

## FPyWrapperStruct::CallDynamicMethodNoArgs_Impl

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.h, строка 82 · prototype

```
PyObject * FPyWrapperStruct::CallDynamicMethodNoArgs_Impl(FPyWrapperStruct * InSelf,void * InClosure)
```

[Разбор связанной реализации](symbols-0317.md#sym-316843)

Комментарий исходника

```
Implementation of the "call" logic for a dynamic Python method with no arguments (internal Python bindings use only)
```

<a id="sym-316914"></a>

## FPyWrapperStruct::CallDynamicMethodWithArgs_Impl

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.h, строка 85 · prototype

```
PyObject * FPyWrapperStruct::CallDynamicMethodWithArgs_Impl(FPyWrapperStruct * InSelf,PyObject * InArgs,PyObject * InKwds,void * InClosure)
```

[Разбор связанной реализации](symbols-0317.md#sym-316844)

Комментарий исходника

```
Implementation of the "call" logic for a dynamic Python method with arguments (internal Python bindings use only)
```

<a id="sym-316915"></a>

## FPyWrapperStruct::CallOperatorFunction_Impl

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.h, строка 88 · prototype

```
PyObject * FPyWrapperStruct::CallOperatorFunction_Impl(FPyWrapperStruct * InSelf,PyObject * InRHS,const PyGenUtil::FGeneratedWrappedOperatorFunction & InOpFunc,const TOptional<EPyConversionResultState> InRequiredConversionResult=TOptional<EPyConversionResultState> (),FPyConversionResult * OutRHSConversionResult=nullptr)
```

[Разбор связанной реализации](symbols-0317.md#sym-316845)

Комментарий исходника

```
Implementation of the "call" logic for a Python operator function (internal CallOperator use only)
```

<a id="sym-316916"></a>

## FPyWrapperStruct::CallOperator_Impl

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.h, строка 91 · prototype

```
PyObject * FPyWrapperStruct::CallOperator_Impl(FPyWrapperStruct * InSelf,PyObject * InRHS,const PyGenUtil::EGeneratedWrappedOperatorType InOpType)
```

[Разбор связанной реализации](symbols-0317.md#sym-316846)

Комментарий исходника

```
Implementation of the "call" logic for a Python operator function (internal Python bindings use only)
```

<a id="sym-316917"></a>

## FPyWrapperStruct::Getter_Impl

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.h, строка 94 · prototype

```
PyObject * FPyWrapperStruct::Getter_Impl(FPyWrapperStruct * InSelf,void * InClosure)
```

[Разбор связанной реализации](symbols-0317.md#sym-316847)

Комментарий исходника

```
Implementation of the "getter" logic for a Python descriptor reading from an struct property (internal Python bindings use only)
```

<a id="sym-316918"></a>

## FPyWrapperStruct::Setter_Impl

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.h, строка 97 · prototype

```
int FPyWrapperStruct::Setter_Impl(FPyWrapperStruct * InSelf,PyObject * InValue,void * InClosure)
```

[Разбор связанной реализации](symbols-0317.md#sym-316848)

Комментарий исходника

```
Implementation of the "setter" logic for a Python descriptor writing to an struct property (internal Python bindings use only)
```

<a id="sym-316919"></a>

## FPyWrapperStruct::GetTypedStructPtr

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.h, строка 101 · function

```
StructType * FPyWrapperStruct::GetTypedStructPtr(FPyWrapperStruct * InSelf)
```

AST · строки 101–104

```
103 Возвращает (StructType*)InSelf->StructInstance
```

<a id="sym-316920"></a>

## FPyWrapperStruct::GetTypedStruct

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.h, строка 108 · function

```
StructType & FPyWrapperStruct::GetTypedStruct(FPyWrapperStruct * InSelf)
```

Границы Ctags · строки 108–111

```
110 Возвращает *GetTypedStructPtr<StructType>(InSelf)
```

<a id="sym-316921"></a>

## TPyWrapperInlineStruct::CastPyObject

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.h, строка 124 · function

```
TPyWrapperInlineStruct * TPyWrapperInlineStruct::CastPyObject(PyObject * InPyObject,FPyConversionResult * OutCastResult=nullptr)
```

AST · строки 124–127

```
126 Возвращает (TPyWrapperInlineStruct*)FPyWrapperStruct::CastPyObject(InPyObject, OutCastResult)
```

<a id="sym-316922"></a>

## TPyWrapperInlineStruct::CastPyObject

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.h, строка 130 · function

```
TPyWrapperInlineStruct * TPyWrapperInlineStruct::CastPyObject(PyObject * InPyObject,PyTypeObject * InType,FPyConversionResult * OutCastResult=nullptr)
```

AST · строки 130–133

```
132 Возвращает (TPyWrapperInlineStruct*)FPyWrapperStruct::CastPyObject(InPyObject, InType, OutCastResult)
```

<a id="sym-316923"></a>

## TPyWrapperInlineStruct::GetTypedStructPtr

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.h, строка 136 · function

```
WrappedType * TPyWrapperInlineStruct::GetTypedStructPtr(TPyWrapperInlineStruct * InSelf)
```

AST · строки 136–139

```
138 Возвращает FPyWrapperStruct::GetTypedStructPtr<WrappedType>(InSelf)
```

<a id="sym-316924"></a>

## TPyWrapperInlineStruct::GetTypedStruct

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.h, строка 142 · function

```
WrappedType & TPyWrapperInlineStruct::GetTypedStruct(TPyWrapperInlineStruct * InSelf)
```

Границы Ctags · строки 142–145

```
144 Возвращает FPyWrapperStruct::GetTypedStruct<WrappedType>(InSelf)
```

<a id="sym-316925"></a>

## TPyWrapperInlineStruct::IntrinsicFieldGetter

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.h, строка 149 · function

```
PyObject * TPyWrapperInlineStruct::IntrinsicFieldGetter(TPyWrapperInlineStruct * InSelf,void * InClosure)
```

AST · строки 149–152

```
151 Возвращает PyConversion::Pythonize(GetTypedStruct(InSelf).*FieldPtr)
```

<a id="sym-316926"></a>

## TPyWrapperInlineStruct::IntrinsicFieldSetter

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.h, строка 156 · function

```
int TPyWrapperInlineStruct::IntrinsicFieldSetter(TPyWrapperInlineStruct * InSelf,PyObject * InValue,void * InClosure)
```

AST · строки 156–170

```
158 Если (!InValue)
160   Вызывает PyUtil::SetPythonError(PyExc_TypeError, InSelf, TEXT("Cannot delete attribute from type"))
161   Возвращает -1
164 Если (!PyConversion::Nativize(InValue, GetTypedStruct(InSelf).*FieldPtr))
166   Возвращает -1
169 Возвращает 0
```

<a id="sym-316927"></a>

## TPyWrapperInlineStruct::StructFieldGetter

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.h, строка 174 · function

```
PyObject * TPyWrapperInlineStruct::StructFieldGetter(TPyWrapperInlineStruct * InSelf,void * InClosure)
```

AST · строки 174–177

```
176 Возвращает PyConversion::PythonizeStructInstance(GetTypedStruct(InSelf).*FieldPtr)
```

<a id="sym-316928"></a>

## TPyWrapperInlineStruct::StructFieldSetter

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.h, строка 181 · function

```
int TPyWrapperInlineStruct::StructFieldSetter(TPyWrapperInlineStruct * InSelf,PyObject * InValue,void * InClosure)
```

AST · строки 181–195

```
183 Если (!InValue)
185   Вызывает PyUtil::SetPythonError(PyExc_TypeError, InSelf, TEXT("Cannot delete attribute from type"))
186   Возвращает -1
189 Если (!PyConversion::NativizeStructInstance(InValue, GetTypedStruct(InSelf).*FieldPtr))
191   Возвращает -1
194 Возвращает 0
```

<a id="sym-316929"></a>

## TPyWrapperInlineStruct::CallFunc_NoParams_NoReturn

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.h, строка 199 · function

```
PyObject * TPyWrapperInlineStruct::CallFunc_NoParams_NoReturn(TPyWrapperInlineStruct * InSelf)
```

AST · строки 199–203

```
201 Вызывает (GetTypedStruct(InSelf).*FuncPtr)()
202 Операция — Py_RETURN_NONE
```

<a id="sym-316930"></a>

## TPyWrapperInlineStruct::CallConstFunc_NoParams_NoReturn

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.h, строка 207 · function

```
PyObject * TPyWrapperInlineStruct::CallConstFunc_NoParams_NoReturn(TPyWrapperInlineStruct * InSelf)
```

AST · строки 207–211

```
209 Вызывает (GetTypedStruct(InSelf).*FuncPtr)()
210 Операция — Py_RETURN_NONE
```

<a id="sym-316931"></a>

## TPyWrapperInlineStruct::CallFunc_NoParams_IntrinsicReturn

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.h, строка 215 · function

```
PyObject * TPyWrapperInlineStruct::CallFunc_NoParams_IntrinsicReturn(TPyWrapperInlineStruct * InSelf)
```

AST · строки 215–218

```
217 Возвращает PyConversion::Pythonize((GetTypedStruct(InSelf).*FuncPtr)())
```

<a id="sym-316932"></a>

## TPyWrapperInlineStruct::CallConstFunc_NoParams_IntrinsicReturn

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.h, строка 222 · function

```
PyObject * TPyWrapperInlineStruct::CallConstFunc_NoParams_IntrinsicReturn(TPyWrapperInlineStruct * InSelf)
```

AST · строки 222–225

```
224 Возвращает PyConversion::Pythonize((GetTypedStruct(InSelf).*FuncPtr)())
```

<a id="sym-316933"></a>

## TPyWrapperInlineStruct::CallFunc_NoParams_StructReturn

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.h, строка 229 · function

```
PyObject * TPyWrapperInlineStruct::CallFunc_NoParams_StructReturn(TPyWrapperInlineStruct * InSelf)
```

AST · строки 229–232

```
231 Возвращает PyConversion::PythonizeStructInstance((GetTypedStruct(InSelf).*FuncPtr)())
```

<a id="sym-316934"></a>

## TPyWrapperInlineStruct::CallConstFunc_NoParams_StructReturn

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.h, строка 236 · function

```
PyObject * TPyWrapperInlineStruct::CallConstFunc_NoParams_StructReturn(TPyWrapperInlineStruct * InSelf)
```

AST · строки 236–239

```
238 Возвращает PyConversion::PythonizeStructInstance((GetTypedStruct(InSelf).*FuncPtr)())
```

<a id="sym-316935"></a>

## IPyWrapperStructAllocationPolicy::AllocateStruct

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.h, строка 247 · prototype

```
void * IPyWrapperStructAllocationPolicy::AllocateStruct(const FPyWrapperStruct * InSelf,UScriptStruct * InStruct) const
```

Явное объявление · строки 247–247

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-316936"></a>

## IPyWrapperStructAllocationPolicy::FreeStruct

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.h, строка 250 · prototype

```
void IPyWrapperStructAllocationPolicy::FreeStruct(const FPyWrapperStruct * InSelf,void * InAlloc) const
```

Явное объявление · строки 250–250

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-316937"></a>

## IPyWrapperInlineStructFactory::GetStructName

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.h, строка 258 · prototype

```
FTopLevelAssetPath IPyWrapperInlineStructFactory::GetStructName() const
```

Явное объявление · строки 258–258

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-316938"></a>

## IPyWrapperInlineStructFactory::GetPythonObjectSizeBytes

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.h, строка 261 · prototype

```
int32 IPyWrapperInlineStructFactory::GetPythonObjectSizeBytes() const
```

Явное объявление · строки 261–261

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-316939"></a>

## IPyWrapperInlineStructFactory::GetPythonObjectAllocationPolicy

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.h, строка 264 · prototype

```
const IPyWrapperStructAllocationPolicy * IPyWrapperInlineStructFactory::GetPythonObjectAllocationPolicy() const
```

Явное объявление · строки 264–264

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-316940"></a>

## TPyWrapperInlineStructFactory::FPyWrapperStructAllocationPolicy_Inline::AllocateStruct

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.h, строка 275 · function

```
void * TPyWrapperInlineStructFactory::FPyWrapperStructAllocationPolicy_Inline::AllocateStruct(const FPyWrapperStruct * InSelf,UScriptStruct * InStruct) const
```

AST · строки 275–278

```
277 Возвращает (void*)&static_cast<const TPyWrapperInlineStruct<InlineType>*>(InSelf)->InlineStructInstance
```

<a id="sym-316941"></a>

## TPyWrapperInlineStructFactory::FPyWrapperStructAllocationPolicy_Inline::FreeStruct

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.h, строка 280 · function

```
void TPyWrapperInlineStructFactory::FPyWrapperStructAllocationPolicy_Inline::FreeStruct(const FPyWrapperStruct * InSelf,void * InAlloc) const
```

AST · строки 280–282

```
281 Пустое тело функции.
```

<a id="sym-316942"></a>

## TPyWrapperInlineStructFactory::GetStructName

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.h, строка 286 · function

```
FTopLevelAssetPath TPyWrapperInlineStructFactory::GetStructName() const
```

AST · строки 286–289

```
288 Возвращает TBaseStructure<InlineType>::Get()->GetStructPathName()
```

<a id="sym-316943"></a>

## TPyWrapperInlineStructFactory::GetPythonObjectSizeBytes

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.h, строка 291 · function

```
int32 TPyWrapperInlineStructFactory::GetPythonObjectSizeBytes() const
```

Возвращает результат sizeof с аргументами TPyWrapperInlineStruct<InlineType>. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 291–294

```
293 Возвращает sizeof(TPyWrapperInlineStruct<InlineType>)
```

<a id="sym-316944"></a>

## TPyWrapperInlineStructFactory::GetPythonObjectAllocationPolicy

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.h, строка 296 · function

```
const IPyWrapperStructAllocationPolicy * TPyWrapperInlineStructFactory::GetPythonObjectAllocationPolicy() const
```

AST · строки 296–300

```
298 Объявляет — static const FPyWrapperStructAllocationPolicy_Inline InlineAllocPolicy = FPyWrapperStructAllocationPolicy_Inline();
299 Возвращает &InlineAllocPolicy
```

<a id="sym-316945"></a>

## FPyWrapperStructMetaData::FPyWrapperStructMetaData

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.h, строка 308 · prototype

```
FPyWrapperStructMetaData,FGuid (0x03C9EA75,0x2C86448B,0xB53D1453,0x94AA6BAE) FPyWrapperStructMetaData::FPyWrapperStructMetaData()
```

Реализация для этой записи пока не установлена.

<a id="sym-316946"></a>

## FPyWrapperStructMetaData::GetStruct

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.h, строка 311 · prototype

```
UScriptStruct * FPyWrapperStructMetaData::GetStruct(PyTypeObject * PyType)
```

[Разбор связанной реализации](symbols-0317.md#sym-316876)

Комментарий исходника

```
Get the UScriptStruct from the given type
```

<a id="sym-316947"></a>

## FPyWrapperStructMetaData::GetStruct

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.h, строка 314 · prototype

```
UScriptStruct * FPyWrapperStructMetaData::GetStruct(FPyWrapperStruct * Instance)
```

[Разбор связанной реализации](symbols-0317.md#sym-316877)

Комментарий исходника

```
Get the UScriptStruct from the type of the given instance
```

<a id="sym-316948"></a>

## FPyWrapperStructMetaData::ResolvePropertyName

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.h, строка 317 · prototype

```
FName FPyWrapperStructMetaData::ResolvePropertyName(PyTypeObject * PyType,const FName InPythonPropertyName)
```

[Разбор связанной реализации](symbols-0317.md#sym-316878)

Комментарий исходника

```
Resolve the original property name of a Python property from the given type
```

<a id="sym-316949"></a>

## FPyWrapperStructMetaData::ResolvePropertyName

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.h, строка 320 · prototype

```
FName FPyWrapperStructMetaData::ResolvePropertyName(FPyWrapperStruct * Instance,const FName InPythonPropertyName)
```

[Разбор связанной реализации](symbols-0317.md#sym-316879)

Комментарий исходника

```
Resolve the original property name of a Python property of the given instance
```

<a id="sym-316950"></a>

## FPyWrapperStructMetaData::IsPropertyDeprecated

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.h, строка 323 · prototype

```
bool FPyWrapperStructMetaData::IsPropertyDeprecated(PyTypeObject * PyType,const FName InPythonPropertyName,FString * OutDeprecationMessage=nullptr)
```

[Разбор связанной реализации](symbols-0317.md#sym-316880)

Комментарий исходника

```
Check to see if the given Python property is deprecated, and optionally return its deprecation message
```

<a id="sym-316951"></a>

## FPyWrapperStructMetaData::IsPropertyDeprecated

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.h, строка 326 · prototype

```
bool FPyWrapperStructMetaData::IsPropertyDeprecated(FPyWrapperStruct * Instance,const FName InPythonPropertyName,FString * OutDeprecationMessage=nullptr)
```

[Разбор связанной реализации](symbols-0317.md#sym-316881)

Комментарий исходника

```
Check to see if the given Python property is deprecated, and optionally return its deprecation message
```

<a id="sym-316952"></a>

## FPyWrapperStructMetaData::IsStructDeprecated

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.h, строка 329 · prototype

```
bool FPyWrapperStructMetaData::IsStructDeprecated(PyTypeObject * PyType,FString * OutDeprecationMessage=nullptr)
```

[Разбор связанной реализации](symbols-0317.md#sym-316882)

Комментарий исходника

```
Check to see if the struct is deprecated, and optionally return its deprecation message
```

<a id="sym-316953"></a>

## FPyWrapperStructMetaData::IsStructDeprecated

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.h, строка 332 · prototype

```
bool FPyWrapperStructMetaData::IsStructDeprecated(FPyWrapperStruct * Instance,FString * OutDeprecationMessage=nullptr)
```

[Разбор связанной реализации](symbols-0317.md#sym-316883)

Комментарий исходника

```
Check to see if the struct is deprecated, and optionally return its deprecation message
```

<a id="sym-316954"></a>

## FPyWrapperStructMetaData::AddTypeReferencedObjects

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.h, строка 335 · prototype

```
void FPyWrapperStructMetaData::AddTypeReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0317.md#sym-316874)

Комментарий исходника

```
Add object references from this type meta-data to the given collector
```

<a id="sym-316955"></a>

## FPyWrapperStructMetaData::AddInstanceReferencedObjects

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.h, строка 338 · prototype

```
void FPyWrapperStructMetaData::AddInstanceReferencedObjects(FPyWrapperBase * Instance,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0317.md#sym-316875)

Комментарий исходника

```
Add object references from the given Python object to the given collector
```

<a id="sym-316956"></a>

## FPyWrapperStructMetaData::GetMetaType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.h, строка 341 · function

```
const UField * FPyWrapperStructMetaData::GetMetaType() const
```

AST · строки 341–344

```
343 Возвращает Struct
```

<a id="sym-316957"></a>

## UPythonGeneratedStruct::AddReferencedObjects

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.h, строка 385 · prototype

```
void UPythonGeneratedStruct::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0317.md#sym-316890)

Комментарий исходника

```
~ UObject interface
```

<a id="sym-316958"></a>

## UPythonGeneratedStruct::PostRename

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.h, строка 386 · prototype

```
void UPythonGeneratedStruct::PostRename(UObject * OldOuter,const FName OldName)
```

[Разбор связанной реализации](symbols-0317.md#sym-316891)

<a id="sym-316959"></a>

## UPythonGeneratedStruct::BeginDestroy

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.h, строка 387 · prototype

```
void UPythonGeneratedStruct::BeginDestroy()
```

[Разбор связанной реализации](symbols-0317.md#sym-316893)

<a id="sym-316960"></a>

## UPythonGeneratedStruct::IsAsset

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.h, строка 388 · function

```
bool UPythonGeneratedStruct::IsAsset() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 388–391

```
390 Возвращает false
```

<a id="sym-316961"></a>

## UPythonGeneratedStruct::InitializeStruct

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.h, строка 394 · prototype

```
void UPythonGeneratedStruct::InitializeStruct(void * Dest,int32 ArrayDim=1) const
```

[Разбор связанной реализации](symbols-0317.md#sym-316892)

Комментарий исходника

```
~ UStruct interface
```

<a id="sym-316962"></a>

## UPythonGeneratedStruct::ReleasePythonResources

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.h, строка 397 · prototype

```
void UPythonGeneratedStruct::ReleasePythonResources()
```

[Разбор связанной реализации](symbols-0317.md#sym-316894)

Комментарий исходника

```
~ IPythonResourceOwner interface
```

<a id="sym-316963"></a>

## UPythonGeneratedStruct::UnregisterGeneratedType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.h, строка 400 · prototype

```
void UPythonGeneratedStruct::UnregisterGeneratedType()
```

[Разбор связанной реализации](symbols-0317.md#sym-316895)

Комментарий исходника

```
Unregister this type from FPyWrapperTypeRegistry
```

<a id="sym-316964"></a>

## UPythonGeneratedStruct::GenerateStruct

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperStruct.h, строка 403 · prototype

```
UPythonGeneratedStruct * UPythonGeneratedStruct::GenerateStruct(PyTypeObject * InPyType)
```

[Разбор связанной реализации](symbols-0317.md#sym-316896)

Комментарий исходника

```
Generate an Unreal struct from the given Python type
```

<a id="sym-316965"></a>

## PyTextUtil::ExtractFormatArgumentKey

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperText.cpp, строка 14 · function

```
bool PyTextUtil::ExtractFormatArgumentKey(FPyWrapperText * InSelf,PyObject * InObj,FFormatArgumentData & OutFormatArg)
```

AST · строки 14–30

```
16 Если (PyConversion::Nativize(InObj, OutFormatArg.ArgumentName, PyConversion::ESetErrorState::No))
18   Возвращает true
21 Объявляет — int32 ArgumentIndex = 0;
22 Если (PyConversion::Nativize(InObj, ArgumentIndex, PyConversion::ESetErrorState::No))
24   Записывает в OutFormatArg.ArgumentName значение FString::FromInt(ArgumentIndex)
25   Возвращает true
28 Вызывает PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Cannot convert key (%s) to a valid key type (string or int)"), *PyUtil::GetFriendlyTypename(InObj)))
29 Возвращает false
```

<a id="sym-316966"></a>

## PyTextUtil::ExtractFormatArgumentValue

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperText.cpp, строка 32 · function

```
bool PyTextUtil::ExtractFormatArgumentValue(FPyWrapperText * InSelf,PyObject * InObj,FFormatArgumentData & OutFormatArg)
```

AST · строки 32–57

```
34 Если (PyConversion::Nativize(InObj, OutFormatArg.ArgumentValue, PyConversion::ESetErrorState::No))
36   Записывает в OutFormatArg.ArgumentValueType значение EFormatArgumentType::Text
37   Возвращает true
41 Если (PyLong_Check(InObj))
43   Записывает в OutFormatArg.ArgumentValueType значение EFormatArgumentType::Int
44   Записывает в OutFormatArg.ArgumentValueInt значение PyLong_AsLongLong(InObj)
45   Возвращает true
48 Если (PyFloat_Check(InObj))
50   Записывает в OutFormatArg.ArgumentValueType значение EFormatArgumentType::Float
51   Записывает в OutFormatArg.ArgumentValueFloat значение PyFloat_AsDouble(InObj)
52   Возвращает true
55 Вызывает PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Cannot convert value (%s) to a valid value type (text, int, or float)"), *PyUtil::GetFriendlyTypename(InObj)))
56 Возвращает false
```

<a id="sym-316967"></a>

## PyTextUtil::ExtractFormatArguments

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperText.cpp, строка 59 · function

```
bool PyTextUtil::ExtractFormatArguments(FPyWrapperText * InSelf,PyObject * InObj,const int32 InArgIndex,TArray<FFormatArgumentData> & InOutFormatArgs)
```

AST · строки 59–135

```
62 Объявляет — const bool bIsStringType = static_cast<bool>(PyUnicode_Check(InObj));
63 Если (!bIsStringType && PyUtil::HasLength(InObj))
65   Объявляет — const Py_ssize_t SequenceLen = PyObject_Length(InObj);
66   Вызывает check(SequenceLen != -1)
68   Объявляет — FPyObjectPtr PyObjIter = FPyObjectPtr::StealReference(PyObject_GetIter(InObj));
69   Если (PyObjIter)
71     Если (PyUtil::IsMappingType(InObj))
74       Цикл — for (Py_ssize_t SequenceIndex = 0; SequenceIndex < SequenceLen; ++SequenceIndex)
76         Объявляет — FPyObjectPtr KeyItem = FPyObjectPtr::StealReference(PyIter_Next(PyObjIter));
77         Если (!KeyItem)
79           Возвращает false
82         Объявляет — FPyObjectPtr ValueItem = FPyObjectPtr::StealReference(PyObject_GetItem(InObj, KeyItem));
83         Если (!ValueItem)
85           Возвращает false
88         Объявляет — FFormatArgumentData& FormatArg = InOutFormatArgs.AddDefaulted_GetRef();
89         Если (!ExtractFormatArgumentKey(InSelf, KeyItem, FormatArg))
91           Вызывает PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Cannot convert format argument %d (%s) at index %zd"), InArgIndex, *PyUtil::GetFriendlyTypename(InObj), SequenceIndex))
92           Возвращает false
94         Если (!ExtractFormatArgumentValue(InSelf, ValueItem, FormatArg))
96           Вызывает PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Cannot convert format argument %d (%s) with key '%s' at index %zd"), InArgIndex, *PyUtil::GetFriendlyTypename(InObj), *FormatArg.ArgumentName, SequenceIndex))
97           Возвращает false
101     Иначе
104       Цикл — for (Py_ssize_t SequenceIndex = 0; SequenceIndex < SequenceLen; ++SequenceIndex)
106         Объявляет — FPyObjectPtr ValueItem = FPyObjectPtr::StealReference(PyIter_Next(PyObjIter));
107         Если (!ValueItem)
109           Возвращает false
112         Объявляет — FFormatArgumentData& FormatArg = InOutFormatArgs.AddDefaulted_GetRef();
113         Записывает в FormatArg.ArgumentName значение FString::FromInt(InArgIndex)
114         Если (!ExtractFormatArgumentValue(InSelf, ValueItem, FormatArg))
116           Вызывает PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Cannot convert format argument %d (%s) at index %zd"), InArgIndex, *PyUtil::GetFriendlyTypename(InObj), SequenceIndex))
117           Возвращает false
123 Иначе
125   Объявляет — FFormatArgumentData& FormatArg = InOutFormatArgs.AddDefaulted_GetRef();
126   Записывает в FormatArg.ArgumentName значение FString::FromInt(InArgIndex)
127   Если (!ExtractFormatArgumentValue(InSelf, InObj, FormatArg))
129     Вызывает PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Cannot convert format argument %d (%s)"), InArgIndex, *PyUtil::GetFriendlyTypename(InObj)))
130     Возвращает false
134 Возвращает true
```

<a id="sym-316968"></a>

## InitializePyWrapperText

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperText.cpp, строка 139 · function

```
void InitializePyWrapperText(PyGenUtil::FNativePythonModule & ModuleInfo)
```

AST · строки 139–145

```
141 Если (PyType_Ready(&PyWrapperTextType) == 0)
143   Вызывает ModuleInfo.AddType(&PyWrapperTextType)
```

<a id="sym-316969"></a>

## FPyWrapperText::InitValue

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperText.cpp, строка 147 · function

```
void FPyWrapperText::InitValue(FPyWrapperText * InSelf,const FText InValue)
```

AST · строки 147–151

```
149 Вызывает Super::InitValue(InSelf, InValue)
150 Вызывает FPyWrapperTextFactory::Get().MapInstance(InSelf->Value, InSelf)
```

<a id="sym-316970"></a>

## FPyWrapperText::DeinitValue

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperText.cpp, строка 153 · function

```
void FPyWrapperText::DeinitValue(FPyWrapperText * InSelf)
```

AST · строки 153–157

```
155 Вызывает FPyWrapperTextFactory::Get().UnmapInstance(InSelf->Value, Py_TYPE(InSelf))
156 Вызывает Super::DeinitValue(InSelf)
```

<a id="sym-316971"></a>

## FPyWrapperText::CastPyObject

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperText.cpp, строка 159 · function

```
FPyWrapperText * FPyWrapperText::CastPyObject(PyObject * InPyObject,FPyConversionResult * OutCastResult)
```

AST · строки 159–172

```
161 Вызывает SetOptionalPyConversionResult(FPyConversionResult::Failure(), OutCastResult)
163 Если (PyObject_IsInstance(InPyObject, (PyObject*)&PyWrapperTextType) == 1)
165   Вызывает SetOptionalPyConversionResult(FPyConversionResult::Success(), OutCastResult)
167   Вызывает Py_INCREF(InPyObject)
168   Возвращает (FPyWrapperText*)InPyObject
171 Возвращает nullptr
```

<a id="sym-316972"></a>

## FPyWrapperText::CastPyObject

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperText.cpp, строка 174 · function

```
FPyWrapperText * FPyWrapperText::CastPyObject(PyObject * InPyObject,PyTypeObject * InType,FPyConversionResult * OutCastResult)
```

AST · строки 174–204

```
176 Вызывает SetOptionalPyConversionResult(FPyConversionResult::Failure(), OutCastResult)
178 Если (PyObject_IsInstance(InPyObject, (PyObject*)InType) == 1 && (InType == &PyWrapperTextType || PyObject_IsInstance(InPyObject, (PyObject*)&PyWrapperTextType) == 1))
180   Вызывает SetOptionalPyConversionResult(Py_TYPE(InPyObject) == InType ? FPyConversionResult::Success() : FPyConversionResult::SuccessWithCoercion(), OutCastResult)
182   Вызывает Py_INCREF(InPyObject)
183   Возвращает (FPyWrapperText*)InPyObject
187 Объявляет — FText InitValue;
188 Если (PyConversion::Nativize(InPyObject, InitValue))
190   Объявляет — FPyWrapperTextPtr NewText = FPyWrapperTextPtr::StealReference(FPyWrapperText::New(InType));
191   Если (NewText)
193     Если (FPyWrapperText::Init(NewText, InitValue) != 0)
195       Возвращает nullptr
198   Вызывает SetOptionalPyConversionResult(FPyConversionResult::SuccessWithCoercion(), OutCastResult)
199   Возвращает NewText.Release()
203 Возвращает nullptr
```

<a id="sym-316973"></a>

## InitializePyWrapperTextType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperText.cpp, строка 206 · function

```
PyTypeObject InitializePyWrapperTextType()
```

AST · строки 206–472

```
208 Операция — struct FFuncs { static int Init(FPyWrapperText* InSelf, PyObject* InArgs, PyObject* InKwds) { FText InitValue; PyObject* PyObj = nullptr; if (!PyArg_ParseTuple(InArgs, "|O:call", &PyObj)) { return -1; } if (PyObj && !PyConversion::Nativize(PyObj, InitValue)) { PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Failed to convert init argument '%s' to 'Text'"), *PyUtil::GetFriendlyTypename(PyObj))); return -1; } return FPyWrapperText::Init(InSelf, InitValue); } static PyObject* Str(FPyWrapperText* InSelf) { return PyUnicode_FromString(TCHAR_TO_UTF8(*InSelf->Value.ToString())); } static PyObject* Repr(FPyWrapperText* InSelf) { return PyUnicode_FromString(TCHAR_TO_UTF8(*FString::Printf(TEXT("Text(\"%s\")"), *InSelf->Value.ToString()))); } static PyObject* RichCmp(FPyWrapperText* InSelf, PyObject* InOther, int InOp) { FText Other; if (!PyConversion::Nativize(InOther, Other, PyConversion::ESetErrorState::No)) { Py_INCREF(Py_NotImplemented); return Py_NotImplemented; } return PyUtil::PyRichCmp(InSelf->Value.CompareTo(Other), 0, InOp); } static PyUtil::FPyHashType Hash(FPyWrapperText* InSelf) { PyUtil::SetPythonError(PyExc_Exception, InSelf, TEXT("Type cannot be hashed")); return -1; } }
258 Операция — struct FMethods { static PyObject* Cast(PyTypeObject* InType, PyObject* InArgs) { PyObject* PyObj = nullptr; if (PyArg_ParseTuple(InArgs, "O:call", &PyObj)) { PyObject* PyCastResult = (PyObject*)FPyWrapperText::CastPyObject(PyObj, InType); if (!PyCastResult) { PyUtil::SetPythonError(PyExc_TypeError, InType, *FString::Printf(TEXT("Cannot cast type '%s' to '%s'"), *PyUtil::GetFriendlyTypename(PyObj), *PyUtil::GetFriendlyTypename(InType))); } return PyCastResult; } return nullptr; } static PyObject* AsNumber(PyTypeObject* InType, PyObject* InArgs) { PyObject* PyObj = nullptr; if (!PyArg_ParseTuple(InArgs, "O:as_number", &PyObj)) { return nullptr; } check(PyObj); FText NumberText; if (PyFloat_Check(PyObj)) { double Number = 0.0; if (!PyConversion::Nativize(PyObj, Number)) { return nullptr; } NumberText = FText::AsNumber(Number); } else { int64 Number = 0.0; if (!PyConversion::Nativize(PyObj, Number)) { return nullptr; } NumberText = FText::AsNumber(Number); } return PyConversion::Pythonize(NumberText); } static PyObject* AsPercent(PyTypeObject* InType, PyObject* InArgs) { PyObject* PyObj = nullptr; if (!PyArg_ParseTuple(InArgs, "O:as_percent", &PyObj)) { return nullptr; } double Percentage = 0.0; if (!PyConversion::Nativize(PyObj, Percentage)) { return nullptr; } const FText PercentageText = FText::AsPercent(Percentage); return PyConversion::Pythonize(PercentageText); } static PyObject* AsCurrency(PyTypeObject* InType, PyObject* InArgs) { PyObject* PyBaseVal = nullptr; PyObject* PyCurrencyCode = nullptr; if (!PyArg_ParseTuple(InArgs, "OO:as_currency", &PyBaseVal, &PyCurrencyCode)) { return nullptr; } int32 BaseVal = 0; if (!PyConversion::Nativize(PyBaseVal, BaseVal)) { return nullptr; } FString CurrencyCode; if (!PyConversion::Nativize(PyCurrencyCode, CurrencyCode)) { return nullptr; } const FText CurrencyText = FText::AsCurrencyBase(BaseVal, CurrencyCode); return PyConversion::Pythonize(CurrencyText); } static PyObject* IsEmpty(FPyWrapperText* InSelf) { if (InSelf->Value.IsEmpty()) { Py_RETURN_TRUE; } Py_RETURN_FALSE; } static PyObject* IsEmptyOrWhitespace(FPyWrapperText* InSelf) { if (InSelf->Value.IsEmptyOrWhitespace()) { Py_RETURN_TRUE; } Py_RETURN_FALSE; } static PyObject* IsTransient(FPyWrapperText* InSelf) { if (InSelf->Value.IsTransient()) { Py_RETURN_TRUE; } Py_RETURN_FALSE; } static PyObject* IsCultureInvariant(FPyWrapperText* InSelf) { if (InSelf->Value.IsCultureInvariant()) { Py_RETURN_TRUE; } Py_RETURN_FALSE; } static PyObject* IsFromStringTable(FPyWrapperText* InSelf) { if (InSelf->Value.IsFromStringTable()) { Py_RETURN_TRUE; } Py_RETURN_FALSE; } static PyObject* ToLower(FPyWrapperText* InSelf) { const FText LowerText = InSelf->Value.ToLower(); return PyConversion::Pythonize(LowerText); } static PyObject* ToUpper(FPyWrapperText* InSelf) { const FText UpperText = InSelf->Value.ToUpper(); return PyConversion::Pythonize(UpperText); } static PyObject* Format(FPyWrapperText* InSelf, PyObject* InArgs, PyObject* InKwds) { TArray<FFormatArgumentData> FormatArgs; // Process each sequence argument if (InArgs) { const Py_ssize_t ArgsLen = PyTuple_Size(InArgs); for (Py_ssize_t ArgIndex = 0; ArgIndex < ArgsLen; ++ArgIndex) { PyObject* PyArg = PyTuple_GetItem(InArgs, ArgIndex); if (PyArg && !PyTextUtil::ExtractFormatArguments(InSelf, PyArg, ArgIndex, FormatArgs)) { return nullptr; } } } // Process each named argument if (InKwds && !PyTextUtil::ExtractFormatArguments(InSelf, InKwds, -1, FormatArgs)) { return nullptr; } const FText FormattedText = FTextFormatter::Format(InSelf->Value, MoveTemp(FormatArgs), false, false); return PyConversion::Pythonize(FormattedText); } }
444 Объявляет — static PyMethodDef PyMethods[] = { { "cast", PyCFunctionCast(&FMethods::Cast), METH_VARARGS | METH_CLASS, "cast(cls, object: object) -> Text -- cast the given object to this Unreal text type" }, { "as_number", PyCFunctionCast(&FMethods::AsNumber), METH_VARARGS | METH_CLASS, "as_number(cls, num: float) -> Text -- convert the given number to a culture correct Unreal text representation" }, { "as_percent", PyCFunctionCast(&FMethods::AsPercent), METH_VARARGS | METH_CLASS, "as_percent(cls, num: float) -> Text -- convert the given number to a culture correct Unreal text percentgage representation" }, { "as_currency", PyCFunctionCast(&FMethods::AsCurrency), METH_VARARGS | METH_CLASS, "as_currency(cls, val: int, code: str) -> Text -- convert the given number (specified in the smallest unit for the given currency i.e. 650 for $6.50) to a culture correct Unreal text currency representation" }, // todo: datetime? { "is_empty", PyCFunctionCast(&FMethods::IsEmpty), METH_NOARGS, "is_empty(self) -> bool -- is this Unreal text empty?" }, { "is_empty_or_whitespace", PyCFunctionCast(&FMethods::IsEmptyOrWhitespace), METH_NOARGS, "is_empty_or_whitespace(self) -> bool -- is this Unreal text empty or only whitespace?" }, { "is_transient", PyCFunctionCast(&FMethods::IsTransient), METH_NOARGS, "is_transient(self) -> bool -- is this Unreal text transient?" }, { "is_culture_invariant", PyCFunctionCast(&FMethods::IsEmptyOrWhitespace), METH_NOARGS, "is_culture_invariant(self) -> bool -- is this Unreal text culture invariant?" }, { "is_from_string_table", PyCFunctionCast(&FMethods::IsFromStringTable), METH_NOARGS, "is_from_string_table(self) -> bool -- is this Unreal text referencing a string table entry?" }, { "to_lower", PyCFunctionCast(&FMethods::ToLower), METH_NOARGS, "to_lower(self) -> Text -- convert this Unreal text to lowercase in a culture correct way" }, { "to_upper", PyCFunctionCast(&FMethods::ToUpper), METH_NOARGS, "to_upper(self) -> Text -- convert this Unreal text to uppercase in a culture correct way" }, { "format", PyCFunctionCast(&FMethods::Format), METH_VARARGS | METH_KEYWORDS, "format(self, *args: Union[Mapping[str, object], object], **named_args: object) -> Text -- use this Unreal text as a format pattern and generate a new text using the format arguments (may be a mapping[arg_name, arg] or comma separed (optionally named) arguments)" }, { nullptr, nullptr, 0, nullptr } };
461 Объявляет — PyTypeObject PyType = InitializePyWrapperBasicType<FPyWrapperText>("Text", "Type for all Unreal exposed text instances");
463 Записывает в PyType.tp_init значение (initproc)&FFuncs::Init
464 Записывает в PyType.tp_str значение (reprfunc)&FFuncs::Str
465 Записывает в PyType.tp_repr значение (reprfunc)&FFuncs::Repr
466 Записывает в PyType.tp_richcompare значение (richcmpfunc)&FFuncs::RichCmp
467 Записывает в PyType.tp_hash значение (hashfunc)&FFuncs::Hash
469 Записывает в PyType.tp_methods значение PyMethods
471 Возвращает PyType
```

<a id="sym-316974"></a>

## InitializePyWrapperTextType::FFuncs::Init

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperText.cpp, строка 210 · function

```
int InitializePyWrapperTextType::FFuncs::Init(FPyWrapperText * InSelf,PyObject * InArgs,PyObject * InKwds)
```

AST · строки 210–227

```
212 Объявляет — FText InitValue;
214 Объявляет — PyObject* PyObj = nullptr;
215 Если (!PyArg_ParseTuple(InArgs, "|O:call", &PyObj))
217   Возвращает -1
220 Если (PyObj && !PyConversion::Nativize(PyObj, InitValue))
222   Вызывает PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Failed to convert init argument '%s' to 'Text'"), *PyUtil::GetFriendlyTypename(PyObj)))
223   Возвращает -1
226 Возвращает FPyWrapperText::Init(InSelf, InitValue)
```

<a id="sym-316975"></a>

## InitializePyWrapperTextType::FFuncs::Str

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperText.cpp, строка 229 · function

```
PyObject * InitializePyWrapperTextType::FFuncs::Str(FPyWrapperText * InSelf)
```

AST · строки 229–232

```
231 Возвращает PyUnicode_FromString(TCHAR_TO_UTF8(*InSelf->Value.ToString()))
```

<a id="sym-316976"></a>

## InitializePyWrapperTextType::FFuncs::Repr

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperText.cpp, строка 234 · function

```
PyObject * InitializePyWrapperTextType::FFuncs::Repr(FPyWrapperText * InSelf)
```

AST · строки 234–237

```
236 Возвращает PyUnicode_FromString(TCHAR_TO_UTF8(*FString::Printf(TEXT("Text(\"%s\")"), *InSelf->Value.ToString())))
```

<a id="sym-316977"></a>

## InitializePyWrapperTextType::FFuncs::RichCmp

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperText.cpp, строка 239 · function

```
PyObject * InitializePyWrapperTextType::FFuncs::RichCmp(FPyWrapperText * InSelf,PyObject * InOther,int InOp)
```

AST · строки 239–249

```
241 Объявляет — FText Other;
242 Если (!PyConversion::Nativize(InOther, Other, PyConversion::ESetErrorState::No))
244   Вызывает Py_INCREF(Py_NotImplemented)
245   Возвращает Py_NotImplemented
248 Возвращает PyUtil::PyRichCmp(InSelf->Value.CompareTo(Other), 0, InOp)
```

<a id="sym-316978"></a>

## InitializePyWrapperTextType::FFuncs::Hash

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperText.cpp, строка 251 · function

```
PyUtil::FPyHashType InitializePyWrapperTextType::FFuncs::Hash(FPyWrapperText * InSelf)
```

AST · строки 251–255

```
253 Вызывает PyUtil::SetPythonError(PyExc_Exception, InSelf, TEXT("Type cannot be hashed"))
254 Возвращает -1
```

<a id="sym-316979"></a>

## InitializePyWrapperTextType::FMethods::Cast

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperText.cpp, строка 260 · function

```
PyObject * InitializePyWrapperTextType::FMethods::Cast(PyTypeObject * InType,PyObject * InArgs)
```

AST · строки 260–274

```
262 Объявляет — PyObject* PyObj = nullptr;
263 Если (PyArg_ParseTuple(InArgs, "O:call", &PyObj))
265   Объявляет — PyObject* PyCastResult = (PyObject*)FPyWrapperText::CastPyObject(PyObj, InType);
266   Если (!PyCastResult)
268     Вызывает PyUtil::SetPythonError(PyExc_TypeError, InType, *FString::Printf(TEXT("Cannot cast type '%s' to '%s'"), *PyUtil::GetFriendlyTypename(PyObj), *PyUtil::GetFriendlyTypename(InType)))
270   Возвращает PyCastResult
273 Возвращает nullptr
```

<a id="sym-316980"></a>

## InitializePyWrapperTextType::FMethods::AsNumber

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperText.cpp, строка 276 · function

```
PyObject * InitializePyWrapperTextType::FMethods::AsNumber(PyTypeObject * InType,PyObject * InArgs)
```

AST · строки 276–307

```
278 Объявляет — PyObject* PyObj = nullptr;
279 Если (!PyArg_ParseTuple(InArgs, "O:as_number", &PyObj))
281   Возвращает nullptr
283 Вызывает check(PyObj)
285 Объявляет — FText NumberText;
287 Если (PyFloat_Check(PyObj))
289   Объявляет — double Number = 0.0;
290   Если (!PyConversion::Nativize(PyObj, Number))
292     Возвращает nullptr
294   Записывает в NumberText значение FText::AsNumber(Number)
296 Иначе
298   Объявляет — int64 Number = 0.0;
299   Если (!PyConversion::Nativize(PyObj, Number))
301     Возвращает nullptr
303   Записывает в NumberText значение FText::AsNumber(Number)
306 Возвращает PyConversion::Pythonize(NumberText)
```

<a id="sym-316981"></a>

## InitializePyWrapperTextType::FMethods::AsPercent

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperText.cpp, строка 309 · function

```
PyObject * InitializePyWrapperTextType::FMethods::AsPercent(PyTypeObject * InType,PyObject * InArgs)
```

AST · строки 309–325

```
311 Объявляет — PyObject* PyObj = nullptr;
312 Если (!PyArg_ParseTuple(InArgs, "O:as_percent", &PyObj))
314   Возвращает nullptr
317 Объявляет — double Percentage = 0.0;
318 Если (!PyConversion::Nativize(PyObj, Percentage))
320   Возвращает nullptr
323 Объявляет — const FText PercentageText = FText::AsPercent(Percentage);
324 Возвращает PyConversion::Pythonize(PercentageText)
```

<a id="sym-316982"></a>

## InitializePyWrapperTextType::FMethods::AsCurrency

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperText.cpp, строка 327 · function

```
PyObject * InitializePyWrapperTextType::FMethods::AsCurrency(PyTypeObject * InType,PyObject * InArgs)
```

AST · строки 327–350

```
329 Объявляет — PyObject* PyBaseVal = nullptr;
330 Объявляет — PyObject* PyCurrencyCode = nullptr;
331 Если (!PyArg_ParseTuple(InArgs, "OO:as_currency", &PyBaseVal, &PyCurrencyCode))
333   Возвращает nullptr
336 Объявляет — int32 BaseVal = 0;
337 Если (!PyConversion::Nativize(PyBaseVal, BaseVal))
339   Возвращает nullptr
342 Объявляет — FString CurrencyCode;
343 Если (!PyConversion::Nativize(PyCurrencyCode, CurrencyCode))
345   Возвращает nullptr
348 Объявляет — const FText CurrencyText = FText::AsCurrencyBase(BaseVal, CurrencyCode);
349 Возвращает PyConversion::Pythonize(CurrencyText)
```

<a id="sym-316983"></a>

## InitializePyWrapperTextType::FMethods::IsEmpty

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperText.cpp, строка 352 · function

```
PyObject * InitializePyWrapperTextType::FMethods::IsEmpty(FPyWrapperText * InSelf)
```

AST · строки 352–360

```
354 Если (InSelf->Value.IsEmpty())
356   Операция — Py_RETURN_TRUE
359 Операция — Py_RETURN_FALSE
```

<a id="sym-316984"></a>

## InitializePyWrapperTextType::FMethods::IsEmptyOrWhitespace

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperText.cpp, строка 362 · function

```
PyObject * InitializePyWrapperTextType::FMethods::IsEmptyOrWhitespace(FPyWrapperText * InSelf)
```

AST · строки 362–370

```
364 Если (InSelf->Value.IsEmptyOrWhitespace())
366   Операция — Py_RETURN_TRUE
369 Операция — Py_RETURN_FALSE
```

<a id="sym-316985"></a>

## InitializePyWrapperTextType::FMethods::IsTransient

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperText.cpp, строка 372 · function

```
PyObject * InitializePyWrapperTextType::FMethods::IsTransient(FPyWrapperText * InSelf)
```

AST · строки 372–380

```
374 Если (InSelf->Value.IsTransient())
376   Операция — Py_RETURN_TRUE
379 Операция — Py_RETURN_FALSE
```

<a id="sym-316986"></a>

## InitializePyWrapperTextType::FMethods::IsCultureInvariant

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperText.cpp, строка 382 · function

```
PyObject * InitializePyWrapperTextType::FMethods::IsCultureInvariant(FPyWrapperText * InSelf)
```

AST · строки 382–390

```
384 Если (InSelf->Value.IsCultureInvariant())
386   Операция — Py_RETURN_TRUE
389 Операция — Py_RETURN_FALSE
```

<a id="sym-316987"></a>

## InitializePyWrapperTextType::FMethods::IsFromStringTable

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperText.cpp, строка 392 · function

```
PyObject * InitializePyWrapperTextType::FMethods::IsFromStringTable(FPyWrapperText * InSelf)
```

AST · строки 392–400

```
394 Если (InSelf->Value.IsFromStringTable())
396   Операция — Py_RETURN_TRUE
399 Операция — Py_RETURN_FALSE
```

<a id="sym-316988"></a>

## InitializePyWrapperTextType::FMethods::ToLower

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperText.cpp, строка 402 · function

```
PyObject * InitializePyWrapperTextType::FMethods::ToLower(FPyWrapperText * InSelf)
```

AST · строки 402–406

```
404 Объявляет — const FText LowerText = InSelf->Value.ToLower();
405 Возвращает PyConversion::Pythonize(LowerText)
```

<a id="sym-316989"></a>

## InitializePyWrapperTextType::FMethods::ToUpper

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperText.cpp, строка 408 · function

```
PyObject * InitializePyWrapperTextType::FMethods::ToUpper(FPyWrapperText * InSelf)
```

AST · строки 408–412

```
410 Объявляет — const FText UpperText = InSelf->Value.ToUpper();
411 Возвращает PyConversion::Pythonize(UpperText)
```

<a id="sym-316990"></a>

## InitializePyWrapperTextType::FMethods::Format

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperText.cpp, строка 414 · function

```
PyObject * InitializePyWrapperTextType::FMethods::Format(FPyWrapperText * InSelf,PyObject * InArgs,PyObject * InKwds)
```

AST · строки 414–440

```
416 Объявляет — TArray<FFormatArgumentData> FormatArgs;
419 Если (InArgs)
421   Объявляет — const Py_ssize_t ArgsLen = PyTuple_Size(InArgs);
422   Цикл — for (Py_ssize_t ArgIndex = 0; ArgIndex < ArgsLen; ++ArgIndex)
424     Объявляет — PyObject* PyArg = PyTuple_GetItem(InArgs, ArgIndex);
425     Если (PyArg && !PyTextUtil::ExtractFormatArguments(InSelf, PyArg, ArgIndex, FormatArgs))
427       Возвращает nullptr
433 Если (InKwds && !PyTextUtil::ExtractFormatArguments(InSelf, InKwds, -1, FormatArgs))
435   Возвращает nullptr
438 Объявляет — const FText FormattedText = FTextFormatter::Format(InSelf->Value, MoveTemp(FormatArgs), false, false);
439 Возвращает PyConversion::Pythonize(FormattedText)
```

<a id="sym-316991"></a>

## InitializePyWrapperText

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperText.h, строка 13 · prototype

```
void InitializePyWrapperText(PyGenUtil::FNativePythonModule & ModuleInfo)
```

[Разбор связанной реализации](symbols-0317.md#sym-316968)

Комментарий исходника

```
Initialize the FPyWrapperText types and add them to the given Python module
```

<a id="sym-316992"></a>

## FPyWrapperText::CastPyObject

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperText.h, строка 21 · prototype

```
FPyWrapperText * FPyWrapperText::CastPyObject(PyObject * InPyObject,FPyConversionResult * OutCastResult=nullptr)
```

[Разбор связанной реализации](symbols-0317.md#sym-316971)

Комментарий исходника

```
Cast the given Python object to this wrapped type (returns a new reference)
```

<a id="sym-316993"></a>

## FPyWrapperText::CastPyObject

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperText.h, строка 24 · prototype

```
FPyWrapperText * FPyWrapperText::CastPyObject(PyObject * InPyObject,PyTypeObject * InType,FPyConversionResult * OutCastResult=nullptr)
```

[Разбор связанной реализации](symbols-0317.md#sym-316972)

Комментарий исходника

```
Cast the given Python object to this wrapped type, or attempt to convert the type into a new wrapped instance (returns a new reference)
```

<a id="sym-316994"></a>

## FPyWrapperText::InitValue

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperText.h, строка 27 · prototype

```
void FPyWrapperText::InitValue(FPyWrapperText * InSelf,const FText InValue)
```

[Разбор связанной реализации](symbols-0317.md#sym-316969)

Комментарий исходника

```
Initialize the value of this wrapper instance (internal)
```

<a id="sym-316995"></a>

## FPyWrapperText::DeinitValue

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperText.h, строка 30 · prototype

```
void FPyWrapperText::DeinitValue(FPyWrapperText * InSelf)
```

[Разбор связанной реализации](symbols-0317.md#sym-316970)

Комментарий исходника

```
Deinitialize the value of this wrapper instance (internal)
```

<a id="sym-316996"></a>

## UE::Python::FindMakeBreakFunction

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 93 · function

```
UFunction * UE::Python::FindMakeBreakFunction(const UScriptStruct * InStruct,const FName & InNativeMetaDataKey,const FName & InScriptDefaultMetaDataKey,const NotFoundFuncT & NotFoundFn)
```

AST · строки 93–113

```
95 Вызывает check(InNativeMetaDataKey == PyGenUtil::HasNativeMakeMetaDataKey || InNativeMetaDataKey == PyGenUtil::HasNativeBreakMetaDataKey)
96 Вызывает check(InScriptDefaultMetaDataKey == PyGenUtil::ScriptDefaultMakeMetaDataKey || InScriptDefaultMetaDataKey == PyGenUtil::ScriptDefaultBreakMetaDataKey)
98 Объявляет — UFunction* MakeBreakFunc = nullptr;
99 Если (!InStruct->HasMetaData(InScriptDefaultMetaDataKey))
101   Объявляет — const FString MakeBreakFunctionName = InStruct->GetMetaData(InNativeMetaDataKey);
102   Если (!MakeBreakFunctionName.IsEmpty())
105     Записывает в MakeBreakFunc значение FindObject<UFunction>(/*Outer*/nullptr, *MakeBreakFunctionName, EFindObjectFlags::ExactClass)
106     Если (!MakeBreakFunc)
108       Вызывает NotFoundFn(MakeBreakFunctionName)
112 Возвращает MakeBreakFunc
```

<a id="sym-316997"></a>

## UE::Python::SetMakeFunction

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 115 · function

```
void UE::Python::SetMakeFunction(FPyWrapperStructMetaData & MetaData,UFunction * MakeFunc)
```

AST · строки 115–141

```
117 Вызывает check(MetaData.Struct != nullptr && MakeFunc != nullptr)
119 Вызывает MetaData.MakeFunc.SetFunction(MakeFunc)
121 Объявляет — const bool bHasValidReturn = MetaData.MakeFunc.OutputParams.Num() == 1 && MetaData.MakeFunc.OutputParams[0].ParamProp->IsA<FStructProperty>() && CastFieldChecked<const FStructProperty>(MetaData.MakeFunc.OutputParams[0].ParamProp)->Struct == MetaData.Struct;
126 Если (!bHasValidReturn)
128   Вызывает REPORT_PYTHON_GENERATION_ISSUE(Warning, TEXT("Struct '%s' is marked as 'HasNativeMake' but the function '%s' does not return the struct type. Python will use the generic make function to create a Python object of this type."), *MetaData.Struct->GetPathName(), *MetaData.MakeFunc.Func->GetPathName())
129   Вызывает MetaData.MakeFunc.SetFunction(nullptr)
130   Завершает вызов без значения
134 Перебор — for (PyGenUtil::FGeneratedWrappedMethodParameter& InputParam : MetaData.MakeFunc.InputParams)
136   Если (!InputParam.ParamDefaultValue.IsSet())
138     Записывает в InputParam.ParamDefaultValue значение FString()
```

<a id="sym-316998"></a>

## UE::Python::SetBreakFunction

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 143 · function

```
void UE::Python::SetBreakFunction(FPyWrapperStructMetaData & MetaData,UFunction * BreakFunc)
```

AST · строки 143–159

```
145 Вызывает check(MetaData.Struct != nullptr && BreakFunc != nullptr)
147 Вызывает MetaData.BreakFunc.SetFunction(BreakFunc)
149 Объявляет — const bool bHasValidInput = MetaData.BreakFunc.InputParams.Num() == 1 && MetaData.BreakFunc.InputParams[0].ParamProp->IsA<FStructProperty>() && CastFieldChecked<const FStructProperty>(MetaData.BreakFunc.InputParams[0].ParamProp)->Struct == MetaData.Struct;
154 Если (!bHasValidInput)
156   Вызывает REPORT_PYTHON_GENERATION_ISSUE(Warning, TEXT("Struct '%s' is marked as 'HasNativeBreak' but the function '%s' does not have the struct type as its only input argument. Python will use the generic break function to convert a Python object of this type into a tuple."), *MetaData.Struct->GetPathName(), *MetaData.BreakFunc.Func->GetPathName())
157   Вызывает MetaData.BreakFunc.SetFunction(nullptr)
```

<a id="sym-316999"></a>

## UE::Python::SetGeneratingOnlineDoc

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 164 · function

```
void UE::Python::SetGeneratingOnlineDoc(bool bGeneratingOnlineDoc)
```

Выполняет присваивание GGeneratingOnlineDoc из bGeneratingOnlineDoc. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 164–167

```
166 Записывает в GGeneratingOnlineDoc значение bGeneratingOnlineDoc
```

<a id="sym-317000"></a>

## UE::Python::IsGeneratingOnlineDoc

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 169 · function

```
bool UE::Python::IsGeneratingOnlineDoc()
```

AST · строки 169–172

```
171 Возвращает GGeneratingOnlineDoc
```

