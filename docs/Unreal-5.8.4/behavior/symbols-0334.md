# Записи 333001–334000

[По модулям](README.md) · [Предыдущий том](symbols-0333.md) · [Следующий том](symbols-0335.md)

<a id="sym-333001"></a>

## END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3135202

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 1239 · function

```
END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3135202()
```

Лямбда AST · строки 1239–1251

```
1238 Захват лямбды — [this, ArrayJson]
1240 Объявляет — UToolsetContainerTestObject* Obj = NewObject<UToolsetContainerTestObject>();
1241 Записывает в Obj->IntArray значение {1, 2, 3}
1243 Объявляет — TArray<FName> SetNames;
1244 Вызывает TestTrue(TEXT("Set succeeded"), UToolsetLibrary::SetObjectProperties( Obj, ArrayJson(TEXT("intArray"), {1, 2, 3, 4}), SetNames, EBypassContainerCheck::Yes))
1247 Вызывает TestEqual(TEXT("Array value"), Obj->IntArray, TArray<int32>{1, 2, 3, 4})
1248 Если (!TestEqual(TEXT("One notification"), Obj->RecordedNotifications.Num(), 1))
1248   Завершает вызов без значения
1249 Вызывает TestEqual(TEXT("ChangeType"), Obj->RecordedNotifications[0].ChangeType, EPropertyChangeType::ValueSet)
```

<a id="sym-333002"></a>

## END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3135302

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 1255 · function

```
END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3135302()
```

Лямбда AST · строки 1255–1267

```
1254 Захват лямбды — [this, ArrayJson]
1256 Объявляет — UToolsetContainerTestObject* Obj = NewObject<UToolsetContainerTestObject>();
1257 Записывает в Obj->IntArray значение {1, 2, 3}
1259 Объявляет — TArray<FName> SetNames;
1260 Вызывает TestTrue(TEXT("Set succeeded"), UToolsetLibrary::SetObjectProperties( Obj, ArrayJson(TEXT("intArray"), {1}), SetNames, EBypassContainerCheck::Yes))
1263 Вызывает TestEqual(TEXT("Array value"), Obj->IntArray, TArray<int32>{1})
1264 Если (!TestEqual(TEXT("One notification"), Obj->RecordedNotifications.Num(), 1))
1264   Завершает вызов без значения
1265 Вызывает TestEqual(TEXT("ChangeType"), Obj->RecordedNotifications[0].ChangeType, EPropertyChangeType::ValueSet)
```

<a id="sym-333003"></a>

## END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3135402

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 1271 · function

```
END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3135402()
```

Лямбда AST · строки 1271–1283

```
1270 Захват лямбды — [this, ArrayJson]
1272 Объявляет — UToolsetContainerTestObject* Obj = NewObject<UToolsetContainerTestObject>();
1273 Записывает в Obj->IntArray значение {1, 2, 3}
1275 Объявляет — TArray<FName> SetNames;
1276 Вызывает TestTrue(TEXT("Set succeeded"), UToolsetLibrary::SetObjectProperties( Obj, ArrayJson(TEXT("intArray"), {1, 2, 3, 4}), SetNames, EBypassContainerCheck::No))
1279 Вызывает TestEqual(TEXT("Array value"), Obj->IntArray, TArray<int32>{1, 2, 3, 4})
1280 Если (!TestEqual(TEXT("One notification"), Obj->RecordedNotifications.Num(), 1))
1280   Завершает вызов без значения
1281 Вызывает TestEqual(TEXT("ChangeType"), Obj->RecordedNotifications[0].ChangeType, EPropertyChangeType::ArrayAdd)
```

<a id="sym-333004"></a>

## END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3135502

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 1295 · function

```
TSharedPtr<FJsonObject> END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3135502(double X, double Y, double Z)
```

Лямбда AST · строки 1295–1303

```
1294 Захват лямбды — []
1296 Объявляет — TSharedPtr<FJsonObject> Loc = MakeShared<FJsonObject>();
1297 Вызывает Loc->SetNumberField(TEXT("x"), X)
1298 Вызывает Loc->SetNumberField(TEXT("y"), Y)
1299 Вызывает Loc->SetNumberField(TEXT("z"), Z)
1300 Объявляет — TSharedPtr<FJsonObject> Xform = MakeShared<FJsonObject>();
1301 Вызывает Xform->SetObjectField(TEXT("location"), Loc)
1302 Возвращает Xform
```

<a id="sym-333005"></a>

## END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3135602

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 1307 · function

```
END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3135602()
```

Лямбда AST · строки 1307–1322

```
1306 Захват лямбды — [this, TransformLocationJson]
1308 Объявляет — UToolsetContainerTestObject* Obj = NewObject<UToolsetContainerTestObject>();
1310 Объявляет — TSharedPtr<FJsonObject> Root = MakeShared<FJsonObject>();
1311 Вызывает Root->SetObjectField(TEXT("transformProp"), TransformLocationJson(10.0, 20.0, 30.0))
1313 Вызывает TestTrue(TEXT("Set succeeded"), UToolsetLibrary::SetObjectProperties( Obj, UE::ToolsetRegistry::Internal::JsonToString(Root.ToSharedRef())))
1316 Вызывает TestEqual(TEXT("Translation"), Obj->TransformProp.GetTranslation(), FVector(10.0, 20.0, 30.0))
1317 Если (!TestEqual(TEXT("One notification"), Obj->RecordedNotifications.Num(), 1))
1317   Завершает вызов без значения
1318 Вызывает TestEqual(TEXT("ChangeType"), Obj->RecordedNotifications[0].ChangeType, EPropertyChangeType::ValueSet)
1320 Вызывает TestEqual(TEXT("ActiveProperty"), Obj->RecordedNotifications[0].ActivePropertyName, FString(TEXT("TransformProp")))
```

<a id="sym-333006"></a>

## END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3135702

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 1331 · function

```
END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3135702()
```

Лямбда AST · строки 1331–1353

```
1330 Захват лямбды — [this, TransformLocationJson]
1332 Объявляет — UToolsetContainerTestObject* Obj = NewObject<UToolsetContainerTestObject>();
1333 Вызывает Obj->TransformArray.AddDefaulted()
1335 Объявляет — TSharedPtr<FJsonObject> Root = MakeShared<FJsonObject>();
1336 Вызывает Root->SetArrayField(TEXT("transformArray"), TArray<TSharedPtr<FJsonValue>>{ MakeShared<FJsonValueObject>(TransformLocationJson(1.0, 2.0, 3.0)) })
1340 Вызывает TestTrue(TEXT("Set succeeded"), UToolsetLibrary::SetObjectProperties( Obj, UE::ToolsetRegistry::Internal::JsonToString(Root.ToSharedRef())))
1343 Если (!TestEqual(TEXT("Array size"), Obj->TransformArray.Num(), 1))
1343   Завершает вызов без значения
1344 Вызывает TestEqual(TEXT("Element translation"), Obj->TransformArray[0].GetTranslation(), FVector(1.0, 2.0, 3.0))
1347 Если (!TestEqual(TEXT("One notification"), Obj->RecordedNotifications.Num(), 1))
1347   Завершает вызов без значения
1348 Объявляет — const FRecordedChangeEvent& Evt = Obj->RecordedNotifications[0];
1349 Вызывает TestEqual(TEXT("ChangeType"), Evt.ChangeType, EPropertyChangeType::ValueSet)
1350 Вызывает TestEqual(TEXT("MemberProperty"), Evt.MemberPropertyName, FString(TEXT("TransformArray")))
1351 Вызывает TestEqual(TEXT("TransformArray index"), Evt.ElementIndices.FindRef(TEXT("TransformArray")), 0)
```

<a id="sym-333007"></a>

## END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3135802

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 1363 · function

```
END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3135802()
```

Лямбда AST · строки 1363–1387

```
1362 Захват лямбды — [this]
1364 Объявляет — UToolsetContainerTestObject* Obj = NewObject<UToolsetContainerTestObject>();
1365 Вызывает Obj->OuterArray.AddDefaulted()
1366 Записывает в Obj->OuterArray[0].InnerItems значение {1, 2, 3}
1369 Объявляет — TSharedPtr<FJsonObject> ElemJson = MakeShared<FJsonObject>();
1370 Вызывает ElemJson->SetNumberField(TEXT("unknownField"), 42)
1371 Объявляет — TSharedPtr<FJsonObject> Root = MakeShared<FJsonObject>();
1372 Вызывает Root->SetArrayField(TEXT("outerArray"), TArray<TSharedPtr<FJsonValue>>{ MakeShared<FJsonValueObject>(ElemJson) })
1375 Вызывает TestTrue(TEXT("Set succeeded"), UToolsetLibrary::SetObjectProperties( Obj, UE::ToolsetRegistry::Internal::JsonToString(Root.ToSharedRef())))
1381 Если (!TestEqual(TEXT("One notification"), Obj->RecordedNotifications.Num(), 1))
1381   Завершает вызов без значения
1382 Объявляет — const FRecordedChangeEvent& Evt = Obj->RecordedNotifications[0];
1383 Вызывает TestEqual(TEXT("ChangeType"), Evt.ChangeType, EPropertyChangeType::ValueSet)
1384 Вызывает TestEqual(TEXT("MemberProperty"), Evt.MemberPropertyName, FString(TEXT("OuterArray")))
1385 Вызывает TestTrue(TEXT("OuterArray index present"), Evt.ElementIndices.Contains(TEXT("OuterArray")))
```

<a id="sym-333008"></a>

## END_DEFINE_SPEC::__anon43a3d3135902

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 1391 · function

```
END_DEFINE_SPEC::__anon43a3d3135902()
```

Лямбда AST · строки 1391–1519

```
1390 Захват лямбды — [this]
1394 Операция — struct FScopedBlockLists { TArray<FString> SavedClasses; TArray<FString> SavedProperties; FScopedBlockLists(TArray<FString> Classes, TArray<FString> Properties) { UToolsetRegistrySettings* Mutable = GetMutableDefault<UToolsetRegistrySettings>(); SavedClasses = MoveTemp(Mutable->SetObjectPropertiesBlockedClasses); SavedProperties = MoveTemp(Mutable->SetObjectPropertiesBlockedProperties); Mutable->SetObjectPropertiesBlockedClasses = MoveTemp(Classes); Mutable->SetObjectPropertiesBlockedProperties = MoveTemp(Properties); } ~FScopedBlockLists() { UToolsetRegistrySettings* Mutable = GetMutableDefault<UToolsetRegistrySettings>(); Mutable->SetObjectPropertiesBlockedClasses = MoveTemp(SavedClasses); Mutable->SetObjectPropertiesBlockedProperties = MoveTemp(SavedProperties); } }
1416 Вызывает It(TEXT("rejects the call when the leaf class is on the block list."), [this]() { FScopedBlockLists Guard({TEXT("ToolsetJsonTestObject")}, {}); UToolsetJsonTestObject* TestObject = NewObject<UToolsetJsonTestObject>(); TSharedPtr<FJsonObject> JsonObject = MakeShared<FJsonObject>(); JsonObject->SetBoolField(TEXT("visibleProperty"), true); FToolCallExceptionHandler ExceptionHandler; ExceptionHandler.CaptureErrorsIn( [&]() { TestFalse(TEXT("SetProp returns false"), UToolsetLibrary::SetObjectProperties( TestObject, JsonToString(JsonObject.ToSharedRef()))); }); TestFalse(TEXT("Property not modified"), TestObject->VisibleProperty); TestNotEqual(TEXT("Raised error"), *ExceptionHandler.GetException(), TEXT("")); })
1436 Вызывает It(TEXT("rejects the call when a parent class is on the block list."), [this]() { // Anchored regex matches UObject's GetName() ("Object") but not the leaf // class name "ToolsetJsonTestObject" — proves the inheritance walk runs. FScopedBlockLists Guard({TEXT("/^Object$/")}, {}); UToolsetJsonTestObject* TestObject = NewObject<UToolsetJsonTestObject>(); TSharedPtr<FJsonObject> JsonObject = MakeShared<FJsonObject>(); JsonObject->SetBoolField(TEXT("visibleProperty"), true); FToolCallExceptionHandler ExceptionHandler; ExceptionHandler.CaptureErrorsIn( [&]() { TestFalse(TEXT("SetProp returns false"), UToolsetLibrary::SetObjectProperties( TestObject, JsonToString(JsonObject.ToSharedRef()))); }); TestFalse(TEXT("Property not modified"), TestObject->VisibleProperty); })
1457 Вызывает It(TEXT("skips a single property when ClassName.PropertyName is blocked."), [this]() { FScopedBlockLists Guard({}, {TEXT("ToolsetContainerTestObject.IntArray")}); UToolsetContainerTestObject* Obj = NewObject<UToolsetContainerTestObject>(); Obj->IntArray = {1, 2, 3}; Obj->IntMap = {}; TArray<TSharedPtr<FJsonValue>> ArrayItems; ArrayItems.Add(MakeShared<FJsonValueNumber>(9)); TSharedPtr<FJsonObject> MapJson = MakeShared<FJsonObject>(); MapJson->SetNumberField(TEXT("a"), 1); TSharedPtr<FJsonObject> Root = MakeShared<FJsonObject>(); Root->SetArrayField(TEXT("intArray"), ArrayItems); Root->SetObjectField(TEXT("intMap"), MapJson); FToolCallExceptionHandler ExceptionHandler; ExceptionHandler.CaptureErrorsIn( [&]() { TestFalse(TEXT("SetProp returns false (partial failure)"), UToolsetLibrary::SetObjectProperties( Obj, JsonToString(Root.ToSharedRef()))); }); TestEqual(TEXT("Blocked property unchanged"), Obj->IntArray, TArray<int32>{1, 2, 3}); TestEqual(TEXT("Unblocked property written"), Obj->IntMap.FindRef(TEXT("a")), 1); })
1486 Вызывает It(TEXT("matches property patterns as case-insensitive substrings."), [this]() { // Bare pattern is matched as a case-insensitive substring against // "ClassName.PropertyName" — confirms the composed-string match path. FScopedBlockLists Guard({}, {TEXT(".visibleproperty")}); UToolsetJsonTestObject* TestObject = NewObject<UToolsetJsonTestObject>(); TSharedPtr<FJsonObject> JsonObject = MakeShared<FJsonObject>(); JsonObject->SetBoolField(TEXT("visibleProperty"), true); FToolCallExceptionHandler ExceptionHandler; ExceptionHandler.CaptureErrorsIn( [&]() { TestFalse(TEXT("SetProp returns false"), UToolsetLibrary::SetObjectProperties( TestObject, JsonToString(JsonObject.ToSharedRef()))); }); TestFalse(TEXT("Property not modified"), TestObject->VisibleProperty); })
1507 Вызывает It(TEXT("allows writes when block lists are empty."), [this]() { FScopedBlockLists Guard({}, {}); UToolsetJsonTestObject* TestObject = NewObject<UToolsetJsonTestObject>(); TSharedPtr<FJsonObject> JsonObject = MakeShared<FJsonObject>(); JsonObject->SetBoolField(TEXT("visibleProperty"), true); TestTrue(TEXT("SetProp"), UToolsetLibrary::SetObjectProperties( TestObject, JsonToString(JsonObject.ToSharedRef()))); TestTrue(TEXT("Property written"), TestObject->VisibleProperty); })
```

<a id="sym-333009"></a>

## END_DEFINE_SPEC::__anon43a3d3135902::FScopedBlockLists::FScopedBlockLists

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 1399 · function

```
END_DEFINE_SPEC::__anon43a3d3135902::FScopedBlockLists::FScopedBlockLists(TArray<FString> Classes,TArray<FString> Properties)
```

AST · строки 1399–1406

```
1401 Объявляет — UToolsetRegistrySettings* Mutable = GetMutableDefault<UToolsetRegistrySettings>();
1402 Записывает в SavedClasses значение MoveTemp(Mutable->SetObjectPropertiesBlockedClasses)
1403 Записывает в SavedProperties значение MoveTemp(Mutable->SetObjectPropertiesBlockedProperties)
1404 Записывает в Mutable->SetObjectPropertiesBlockedClasses значение MoveTemp(Classes)
1405 Записывает в Mutable->SetObjectPropertiesBlockedProperties значение MoveTemp(Properties)
```

<a id="sym-333010"></a>

## END_DEFINE_SPEC::__anon43a3d3135902::FScopedBlockLists::~FScopedBlockLists

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 1408 · function

```
END_DEFINE_SPEC::__anon43a3d3135902::FScopedBlockLists::~FScopedBlockLists()
```

AST · строки 1408–1413

```
1410 Объявляет — UToolsetRegistrySettings* Mutable = GetMutableDefault<UToolsetRegistrySettings>();
1411 Записывает в Mutable->SetObjectPropertiesBlockedClasses значение MoveTemp(SavedClasses)
1412 Записывает в Mutable->SetObjectPropertiesBlockedProperties значение MoveTemp(SavedProperties)
```

<a id="sym-333011"></a>

## END_DEFINE_SPEC::__anon43a3d3135902::__anon43a3d3135a02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 1417 · function

```
END_DEFINE_SPEC::__anon43a3d3135902::__anon43a3d3135a02()
```

Лямбда AST · строки 1417–1434

```
1416 Захват лямбды — [this]
1418 Объявляет — FScopedBlockLists Guard({TEXT("ToolsetJsonTestObject")}, {});
1420 Объявляет — UToolsetJsonTestObject* TestObject = NewObject<UToolsetJsonTestObject>();
1421 Объявляет — TSharedPtr<FJsonObject> JsonObject = MakeShared<FJsonObject>();
1422 Вызывает JsonObject->SetBoolField(TEXT("visibleProperty"), true)
1424 Объявляет — FToolCallExceptionHandler ExceptionHandler;
1425 Вызывает ExceptionHandler.CaptureErrorsIn( [&]() { TestFalse(TEXT("SetProp returns false"), UToolsetLibrary::SetObjectProperties( TestObject, JsonToString(JsonObject.ToSharedRef()))); })
1432 Вызывает TestFalse(TEXT("Property not modified"), TestObject->VisibleProperty)
1433 Вызывает TestNotEqual(TEXT("Raised error"), *ExceptionHandler.GetException(), TEXT(""))
```

<a id="sym-333012"></a>

## END_DEFINE_SPEC::__anon43a3d3135902::__anon43a3d3135a02::__anon43a3d3135b02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 1427 · function

```
END_DEFINE_SPEC::__anon43a3d3135902::__anon43a3d3135a02::__anon43a3d3135b02()
```

Лямбда AST · строки 1427–1431

```
1426 Захват лямбды — [&]
1428 Вызывает TestFalse(TEXT("SetProp returns false"), UToolsetLibrary::SetObjectProperties( TestObject, JsonToString(JsonObject.ToSharedRef())))
```

<a id="sym-333013"></a>

## END_DEFINE_SPEC::__anon43a3d3135902::__anon43a3d3135c02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 1437 · function

```
END_DEFINE_SPEC::__anon43a3d3135902::__anon43a3d3135c02()
```

Лямбда AST · строки 1437–1455

```
1436 Захват лямбды — [this]
1440 Объявляет — FScopedBlockLists Guard({TEXT("/^Object$/")}, {});
1442 Объявляет — UToolsetJsonTestObject* TestObject = NewObject<UToolsetJsonTestObject>();
1443 Объявляет — TSharedPtr<FJsonObject> JsonObject = MakeShared<FJsonObject>();
1444 Вызывает JsonObject->SetBoolField(TEXT("visibleProperty"), true)
1446 Объявляет — FToolCallExceptionHandler ExceptionHandler;
1447 Вызывает ExceptionHandler.CaptureErrorsIn( [&]() { TestFalse(TEXT("SetProp returns false"), UToolsetLibrary::SetObjectProperties( TestObject, JsonToString(JsonObject.ToSharedRef()))); })
1454 Вызывает TestFalse(TEXT("Property not modified"), TestObject->VisibleProperty)
```

<a id="sym-333014"></a>

## END_DEFINE_SPEC::__anon43a3d3135902::__anon43a3d3135c02::__anon43a3d3135d02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 1449 · function

```
END_DEFINE_SPEC::__anon43a3d3135902::__anon43a3d3135c02::__anon43a3d3135d02()
```

Лямбда AST · строки 1449–1453

```
1448 Захват лямбды — [&]
1450 Вызывает TestFalse(TEXT("SetProp returns false"), UToolsetLibrary::SetObjectProperties( TestObject, JsonToString(JsonObject.ToSharedRef())))
```

<a id="sym-333015"></a>

## END_DEFINE_SPEC::__anon43a3d3135902::__anon43a3d3135e02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 1458 · function

```
END_DEFINE_SPEC::__anon43a3d3135902::__anon43a3d3135e02()
```

Лямбда AST · строки 1458–1484

```
1457 Захват лямбды — [this]
1459 Объявляет — FScopedBlockLists Guard({}, {TEXT("ToolsetContainerTestObject.IntArray")});
1461 Объявляет — UToolsetContainerTestObject* Obj = NewObject<UToolsetContainerTestObject>();
1462 Записывает в Obj->IntArray значение {1, 2, 3}
1463 Записывает в Obj->IntMap значение {}
1465 Объявляет — TArray<TSharedPtr<FJsonValue>> ArrayItems;
1466 Вызывает ArrayItems.Add(MakeShared<FJsonValueNumber>(9))
1467 Объявляет — TSharedPtr<FJsonObject> MapJson = MakeShared<FJsonObject>();
1468 Вызывает MapJson->SetNumberField(TEXT("a"), 1)
1470 Объявляет — TSharedPtr<FJsonObject> Root = MakeShared<FJsonObject>();
1471 Вызывает Root->SetArrayField(TEXT("intArray"), ArrayItems)
1472 Вызывает Root->SetObjectField(TEXT("intMap"), MapJson)
1474 Объявляет — FToolCallExceptionHandler ExceptionHandler;
1475 Вызывает ExceptionHandler.CaptureErrorsIn( [&]() { TestFalse(TEXT("SetProp returns false (partial failure)"), UToolsetLibrary::SetObjectProperties( Obj, JsonToString(Root.ToSharedRef()))); })
1482 Вызывает TestEqual(TEXT("Blocked property unchanged"), Obj->IntArray, TArray<int32>{1, 2, 3})
1483 Вызывает TestEqual(TEXT("Unblocked property written"), Obj->IntMap.FindRef(TEXT("a")), 1)
```

<a id="sym-333016"></a>

## END_DEFINE_SPEC::__anon43a3d3135902::__anon43a3d3135e02::__anon43a3d3135f02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 1477 · function

```
END_DEFINE_SPEC::__anon43a3d3135902::__anon43a3d3135e02::__anon43a3d3135f02()
```

Лямбда AST · строки 1477–1481

```
1476 Захват лямбды — [&]
1478 Вызывает TestFalse(TEXT("SetProp returns false (partial failure)"), UToolsetLibrary::SetObjectProperties( Obj, JsonToString(Root.ToSharedRef())))
```

<a id="sym-333017"></a>

## END_DEFINE_SPEC::__anon43a3d3135902::__anon43a3d3136002

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 1487 · function

```
END_DEFINE_SPEC::__anon43a3d3135902::__anon43a3d3136002()
```

Лямбда AST · строки 1487–1505

```
1486 Захват лямбды — [this]
1490 Объявляет — FScopedBlockLists Guard({}, {TEXT(".visibleproperty")});
1492 Объявляет — UToolsetJsonTestObject* TestObject = NewObject<UToolsetJsonTestObject>();
1493 Объявляет — TSharedPtr<FJsonObject> JsonObject = MakeShared<FJsonObject>();
1494 Вызывает JsonObject->SetBoolField(TEXT("visibleProperty"), true)
1496 Объявляет — FToolCallExceptionHandler ExceptionHandler;
1497 Вызывает ExceptionHandler.CaptureErrorsIn( [&]() { TestFalse(TEXT("SetProp returns false"), UToolsetLibrary::SetObjectProperties( TestObject, JsonToString(JsonObject.ToSharedRef()))); })
1504 Вызывает TestFalse(TEXT("Property not modified"), TestObject->VisibleProperty)
```

<a id="sym-333018"></a>

## END_DEFINE_SPEC::__anon43a3d3135902::__anon43a3d3136002::__anon43a3d3136102

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 1499 · function

```
END_DEFINE_SPEC::__anon43a3d3135902::__anon43a3d3136002::__anon43a3d3136102()
```

Лямбда AST · строки 1499–1503

```
1498 Захват лямбды — [&]
1500 Вызывает TestFalse(TEXT("SetProp returns false"), UToolsetLibrary::SetObjectProperties( TestObject, JsonToString(JsonObject.ToSharedRef())))
```

<a id="sym-333019"></a>

## END_DEFINE_SPEC::__anon43a3d3135902::__anon43a3d3136202

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 1508 · function

```
END_DEFINE_SPEC::__anon43a3d3135902::__anon43a3d3136202()
```

Лямбда AST · строки 1508–1518

```
1507 Захват лямбды — [this]
1509 Объявляет — FScopedBlockLists Guard({}, {});
1511 Объявляет — UToolsetJsonTestObject* TestObject = NewObject<UToolsetJsonTestObject>();
1512 Объявляет — TSharedPtr<FJsonObject> JsonObject = MakeShared<FJsonObject>();
1513 Вызывает JsonObject->SetBoolField(TEXT("visibleProperty"), true)
1515 Вызывает TestTrue(TEXT("SetProp"), UToolsetLibrary::SetObjectProperties( TestObject, JsonToString(JsonObject.ToSharedRef())))
1517 Вызывает TestTrue(TEXT("Property written"), TestObject->VisibleProperty)
```

<a id="sym-333020"></a>

## END_DEFINE_SPEC::__anon43a3d3136302

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 1522 · function

```
END_DEFINE_SPEC::__anon43a3d3136302()
```

Лямбда AST · строки 1522–1665

```
1521 Захват лямбды — [this]
1525 Операция — struct FScopedPerInstanceChildActorCVar { IConsoleVariable* Variable = nullptr; int32 SavedValue = 0; explicit FScopedPerInstanceChildActorCVar(int32 NewValue) { Variable = IConsoleManager::Get().FindConsoleVariable( TEXT("cac.ExperimentalAllowPerInstanceChildActorProperties")); if (Variable) { SavedValue = Variable->GetInt(); Variable->Set(NewValue, ECVF_SetByCode); } } ~FScopedPerInstanceChildActorCVar() { if (Variable) { Variable->Set(SavedValue, ECVF_SetByCode); } } }
1553 Операция — struct FChildActorFixture { UWorld* World = nullptr; AActor* Holder = nullptr; UChildActorComponent* ParentComponent = nullptr; AActor* ChildActor = nullptr; FChildActorFixture() { World = UWorld::CreateWorld(EWorldType::Editor, false); Holder = World->SpawnActor<AActor>(); ParentComponent = NewObject<UChildActorComponent>(Holder); Holder->AddInstanceComponent(ParentComponent); FActorSpawnParameters SpawnParameters; SpawnParameters.OverrideParentComponent = ParentComponent; ChildActor = World->SpawnActor<AActor>( AActor::StaticClass(), FTransform::Identity, SpawnParameters); } ~FChildActorFixture() { World->DestroyWorld(false); World->RemoveFromRoot(); } }
1580 Вызывает It(TEXT("blocks a child actor instance when per-instance editing is disabled."), [this]() { const FScopedPerInstanceChildActorCVar CVar(0); FChildActorFixture Fixture; TestTrue(TEXT("Child actor recognised"), Fixture.ChildActor->IsChildActor()); TestTrue(TEXT("Blocked"), IsPerInstanceChildActorEditingBlocked(Fixture.ChildActor)); })
1590 Вызывает It(TEXT("allows a child actor instance when per-instance editing is enabled."), [this]() { const FScopedPerInstanceChildActorCVar CVar(1); FChildActorFixture Fixture; TestFalse(TEXT("Not blocked"), IsPerInstanceChildActorEditingBlocked(Fixture.ChildActor)); })
1599 Вызывает It(TEXT("blocks a component owned by a child actor when per-instance editing is disabled."), [this]() { const FScopedPerInstanceChildActorCVar CVar(0); FChildActorFixture Fixture; // USceneComponent rather than UActorComponent, which is abstract. USceneComponent* OwnedComponent = NewObject<USceneComponent>(Fixture.ChildActor); Fixture.ChildActor->AddInstanceComponent(OwnedComponent); TestTrue(TEXT("Blocked through the owning actor"), IsPerInstanceChildActorEditingBlocked(OwnedComponent)); })
1612 Вызывает It(TEXT("allows an actor that is not a child actor."), [this]() { const FScopedPerInstanceChildActorCVar CVar(0); FChildActorFixture Fixture; TestFalse(TEXT("Holder is not a child actor"), Fixture.Holder->IsChildActor()); TestFalse(TEXT("Not blocked"), IsPerInstanceChildActorEditingBlocked(Fixture.Holder)); })
1622 Вызывает It(TEXT("allows an object that is not an actor or component."), [this]() { const FScopedPerInstanceChildActorCVar CVar(0); TestFalse(TEXT("Not blocked"), IsPerInstanceChildActorEditingBlocked(NewObject<UToolsetJsonTestObject>())); })
1632 Вызывает It(TEXT("rejects SetObjectProperties on a child actor instance and writes nothing."), [this]() { const FScopedPerInstanceChildActorCVar CVar(0); FChildActorFixture Fixture; const FString ChildActorPath = Fixture.ChildActor->GetPathName(); TSharedPtr<FJsonObject> JsonObject = MakeShared<FJsonObject>(); JsonObject->SetBoolField(TEXT("bCanBeDamaged"), false); const FString PropertiesJson = JsonToString(JsonObject.ToSharedRef()); // Same payload on the non-child Holder first: without it, the unchanged-value check // below would also pass for a payload that never writes anything. TestTrue(TEXT("Payload writes on a non-child actor"), UToolsetLibrary::SetObjectProperties(Fixture.Holder, PropertiesJson)); TestFalse(TEXT("Holder was written"), Fixture.Holder->CanBeDamaged()); FToolCallExceptionHandler ExceptionHandler; ExceptionHandler.CaptureErrorsIn( [this, &Fixture, &PropertiesJson]() { TestFalse(TEXT("SetProp returns false"), UToolsetLibrary::SetObjectProperties(Fixture.ChildActor, PropertiesJson)); }); TestTrue(TEXT("Child actor was not written"), Fixture.ChildActor->CanBeDamaged()); const FString Exception = ExceptionHandler.GetException(); TestTrue(TEXT("Names the CVar that gates the write"), Exception.Contains(TEXT("cac.ExperimentalAllowPerInstanceChildActorProperties"))); TestTrue(TEXT("Points at the ChildActorTemplate"), Exception.Contains(TEXT("ChildActorTemplate"))); TestTrue(TEXT("Names the object"), Exception.Contains(ChildActorPath)); })
```

<a id="sym-333021"></a>

## END_DEFINE_SPEC::__anon43a3d3136302::FScopedPerInstanceChildActorCVar::FScopedPerInstanceChildActorCVar

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 1530 · function

```
END_DEFINE_SPEC::__anon43a3d3136302::FScopedPerInstanceChildActorCVar::FScopedPerInstanceChildActorCVar(int32 NewValue)
```

AST · строки 1530–1539

```
1532 Записывает в Variable значение IConsoleManager::Get().FindConsoleVariable( TEXT("cac.ExperimentalAllowPerInstanceChildActorProperties"))
1534 Если (Variable)
1536   Записывает в SavedValue значение Variable->GetInt()
1537   Вызывает Variable->Set(NewValue, ECVF_SetByCode)
```

<a id="sym-333022"></a>

## END_DEFINE_SPEC::__anon43a3d3136302::FScopedPerInstanceChildActorCVar::~FScopedPerInstanceChildActorCVar

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 1541 · function

```
END_DEFINE_SPEC::__anon43a3d3136302::FScopedPerInstanceChildActorCVar::~FScopedPerInstanceChildActorCVar()
```

AST · строки 1541–1547

```
1543 Если (Variable)
1545   Вызывает Variable->Set(SavedValue, ECVF_SetByCode)
```

<a id="sym-333023"></a>

## END_DEFINE_SPEC::__anon43a3d3136302::FChildActorFixture::FChildActorFixture

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 1560 · function

```
END_DEFINE_SPEC::__anon43a3d3136302::FChildActorFixture::FChildActorFixture()
```

AST · строки 1560–1571

```
1562 Записывает в World значение UWorld::CreateWorld(EWorldType::Editor, false)
1563 Записывает в Holder значение World->SpawnActor<AActor>()
1564 Записывает в ParentComponent значение NewObject<UChildActorComponent>(Holder)
1565 Вызывает Holder->AddInstanceComponent(ParentComponent)
1567 Объявляет — FActorSpawnParameters SpawnParameters;
1568 Записывает в SpawnParameters.OverrideParentComponent значение ParentComponent
1569 Записывает в ChildActor значение World->SpawnActor<AActor>( AActor::StaticClass(), FTransform::Identity, SpawnParameters)
```

<a id="sym-333024"></a>

## END_DEFINE_SPEC::__anon43a3d3136302::FChildActorFixture::~FChildActorFixture

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 1573 · function

```
END_DEFINE_SPEC::__anon43a3d3136302::FChildActorFixture::~FChildActorFixture()
```

AST · строки 1573–1577

```
1575 Вызывает World->DestroyWorld(false)
1576 Вызывает World->RemoveFromRoot()
```

<a id="sym-333025"></a>

## END_DEFINE_SPEC::__anon43a3d3136302::__anon43a3d3136402

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 1581 · function

```
END_DEFINE_SPEC::__anon43a3d3136302::__anon43a3d3136402()
```

Лямбда AST · строки 1581–1588

```
1580 Захват лямбды — [this]
1582 Объявляет — const FScopedPerInstanceChildActorCVar CVar(0);
1583 Объявляет — FChildActorFixture Fixture;
1585 Вызывает TestTrue(TEXT("Child actor recognised"), Fixture.ChildActor->IsChildActor())
1586 Вызывает TestTrue(TEXT("Blocked"), IsPerInstanceChildActorEditingBlocked(Fixture.ChildActor))
```

<a id="sym-333026"></a>

## END_DEFINE_SPEC::__anon43a3d3136302::__anon43a3d3136502

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 1591 · function

```
END_DEFINE_SPEC::__anon43a3d3136302::__anon43a3d3136502()
```

Лямбда AST · строки 1591–1597

```
1590 Захват лямбды — [this]
1592 Объявляет — const FScopedPerInstanceChildActorCVar CVar(1);
1593 Объявляет — FChildActorFixture Fixture;
1595 Вызывает TestFalse(TEXT("Not blocked"), IsPerInstanceChildActorEditingBlocked(Fixture.ChildActor))
```

<a id="sym-333027"></a>

## END_DEFINE_SPEC::__anon43a3d3136302::__anon43a3d3136602

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 1600 · function

```
END_DEFINE_SPEC::__anon43a3d3136302::__anon43a3d3136602()
```

Лямбда AST · строки 1600–1610

```
1599 Захват лямбды — [this]
1601 Объявляет — const FScopedPerInstanceChildActorCVar CVar(0);
1602 Объявляет — FChildActorFixture Fixture;
1605 Объявляет — USceneComponent* OwnedComponent = NewObject<USceneComponent>(Fixture.ChildActor);
1606 Вызывает Fixture.ChildActor->AddInstanceComponent(OwnedComponent)
1608 Вызывает TestTrue(TEXT("Blocked through the owning actor"), IsPerInstanceChildActorEditingBlocked(OwnedComponent))
```

<a id="sym-333028"></a>

## END_DEFINE_SPEC::__anon43a3d3136302::__anon43a3d3136702

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 1613 · function

```
END_DEFINE_SPEC::__anon43a3d3136302::__anon43a3d3136702()
```

Лямбда AST · строки 1613–1620

```
1612 Захват лямбды — [this]
1614 Объявляет — const FScopedPerInstanceChildActorCVar CVar(0);
1615 Объявляет — FChildActorFixture Fixture;
1617 Вызывает TestFalse(TEXT("Holder is not a child actor"), Fixture.Holder->IsChildActor())
1618 Вызывает TestFalse(TEXT("Not blocked"), IsPerInstanceChildActorEditingBlocked(Fixture.Holder))
```

<a id="sym-333029"></a>

## END_DEFINE_SPEC::__anon43a3d3136302::__anon43a3d3136802

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 1623 · function

```
END_DEFINE_SPEC::__anon43a3d3136302::__anon43a3d3136802()
```

Лямбда AST · строки 1623–1628

```
1622 Захват лямбды — [this]
1624 Объявляет — const FScopedPerInstanceChildActorCVar CVar(0);
1626 Вызывает TestFalse(TEXT("Not blocked"), IsPerInstanceChildActorEditingBlocked(NewObject<UToolsetJsonTestObject>()))
```

<a id="sym-333030"></a>

## END_DEFINE_SPEC::__anon43a3d3136302::__anon43a3d3136902

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 1633 · function

```
END_DEFINE_SPEC::__anon43a3d3136302::__anon43a3d3136902()
```

Лямбда AST · строки 1633–1664

```
1632 Захват лямбды — [this]
1634 Объявляет — const FScopedPerInstanceChildActorCVar CVar(0);
1635 Объявляет — FChildActorFixture Fixture;
1636 Объявляет — const FString ChildActorPath = Fixture.ChildActor->GetPathName();
1638 Объявляет — TSharedPtr<FJsonObject> JsonObject = MakeShared<FJsonObject>();
1639 Вызывает JsonObject->SetBoolField(TEXT("bCanBeDamaged"), false)
1640 Объявляет — const FString PropertiesJson = JsonToString(JsonObject.ToSharedRef());
1644 Вызывает TestTrue(TEXT("Payload writes on a non-child actor"), UToolsetLibrary::SetObjectProperties(Fixture.Holder, PropertiesJson))
1646 Вызывает TestFalse(TEXT("Holder was written"), Fixture.Holder->CanBeDamaged())
1648 Объявляет — FToolCallExceptionHandler ExceptionHandler;
1649 Вызывает ExceptionHandler.CaptureErrorsIn( [this, &Fixture, &PropertiesJson]() { TestFalse(TEXT("SetProp returns false"), UToolsetLibrary::SetObjectProperties(Fixture.ChildActor, PropertiesJson)); })
1656 Вызывает TestTrue(TEXT("Child actor was not written"), Fixture.ChildActor->CanBeDamaged())
1658 Объявляет — const FString Exception = ExceptionHandler.GetException();
1659 Вызывает TestTrue(TEXT("Names the CVar that gates the write"), Exception.Contains(TEXT("cac.ExperimentalAllowPerInstanceChildActorProperties")))
1661 Вызывает TestTrue(TEXT("Points at the ChildActorTemplate"), Exception.Contains(TEXT("ChildActorTemplate")))
1663 Вызывает TestTrue(TEXT("Names the object"), Exception.Contains(ChildActorPath))
```

<a id="sym-333031"></a>

## END_DEFINE_SPEC::__anon43a3d3136302::__anon43a3d3136902::__anon43a3d3136a02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 1651 · function

```
END_DEFINE_SPEC::__anon43a3d3136302::__anon43a3d3136902::__anon43a3d3136a02()
```

Лямбда AST · строки 1651–1654

```
1650 Захват лямбды — [this, &Fixture, &PropertiesJson]
1652 Вызывает TestFalse(TEXT("SetProp returns false"), UToolsetLibrary::SetObjectProperties(Fixture.ChildActor, PropertiesJson))
```

<a id="sym-333032"></a>

## END_DEFINE_SPEC::__anon43a3d3136b02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 1668 · function

```
END_DEFINE_SPEC::__anon43a3d3136b02()
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-333032)

<a id="sym-333033"></a>

## END_DEFINE_SPEC::__anon43a3d3136b02::__anon43a3d3136c02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 1670 · function

```
END_DEFINE_SPEC::__anon43a3d3136b02::__anon43a3d3136c02()
```

Лямбда AST · строки 1670–1674

```
1669 Захват лямбды — [this]
1671 Объявляет — TArray<FSoftClassPath> Subclasses = UToolsetLibrary::GetDerivedClasses( UToolsetDefinition::StaticClass());
1673 Вызывает TestTrue("Subclass", Subclasses.Contains(FSoftClassPath(UFakeToolset::StaticClass())))
```

<a id="sym-333034"></a>

## END_DEFINE_SPEC::__anon43a3d3136b02::__anon43a3d3136d02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 1677 · function

```
END_DEFINE_SPEC::__anon43a3d3136b02::__anon43a3d3136d02()
```

Лямбда AST · строки 1677–1686

```
1676 Захват лямбды — [this]
1678 Объявляет — FToolCallExceptionHandler ExceptionHandler;
1679 Вызывает ExceptionHandler.CaptureErrorsIn( [this]() { TArray<FSoftClassPath> DerivedClasses = UToolsetLibrary::GetDerivedClasses(nullptr); TestTrue(TEXT("No classes"), DerivedClasses.IsEmpty()); })
1685 Вызывает TestNotEqual(TEXT("Raised error"), *ExceptionHandler.GetException(), TEXT(""))
```

<a id="sym-333035"></a>

## END_DEFINE_SPEC::__anon43a3d3136b02::__anon43a3d3136d02::__anon43a3d3136e02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 1681 · function

```
END_DEFINE_SPEC::__anon43a3d3136b02::__anon43a3d3136d02::__anon43a3d3136e02()
```

Лямбда AST · строки 1681–1684

```
1680 Захват лямбды — [this]
1682 Объявляет — TArray<FSoftClassPath> DerivedClasses = UToolsetLibrary::GetDerivedClasses(nullptr);
1683 Вызывает TestTrue(TEXT("No classes"), DerivedClasses.IsEmpty())
```

<a id="sym-333036"></a>

## END_DEFINE_SPEC::__anon43a3d3136b02::__anon43a3d3136f02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 1689 · function

```
END_DEFINE_SPEC::__anon43a3d3136b02::__anon43a3d3136f02()
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-333036)

<a id="sym-333037"></a>

## END_DEFINE_SPEC::__anon43a3d3136b02::__anon43a3d3136f02::__anon43a3d3137002

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 1710 · function

```
END_DEFINE_SPEC::__anon43a3d3136b02::__anon43a3d3136f02::__anon43a3d3137002()
```

Лямбда AST · строки 1710–1714

```
1709 Захват лямбды — [this, GeneratedClass]
1711 Объявляет — TArray<FSoftClassPath> DerivedClasses = UToolsetLibrary::GetDerivedClasses(GeneratedClass);
1713 Вызывает TestTrue(TEXT("No classes"), DerivedClasses.IsEmpty())
```

<a id="sym-333038"></a>

## END_DEFINE_SPEC::__anon43a3d3137102

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 1722 · function

```
END_DEFINE_SPEC::__anon43a3d3137102()
```

Лямбда AST · строки 1722–1760

```
1721 Захват лямбды — [this]
1723 Вызывает It(TEXT("gets substructs of a struct."), [this]() { TArray<UScriptStruct*> Substructs = UToolsetLibrary::GetDerivedStructs( FAnimNode_Base::StaticStruct()); TestTrue("Subclass", Substructs.Contains(FAnimNode_Root::StaticStruct())); })
1730 Вызывает It(TEXT("raises error with null object."), [this]() { FToolCallExceptionHandler ExceptionHandler; ExceptionHandler.CaptureErrorsIn( [this]() { TArray<UScriptStruct*> DerivedStructs = UToolsetLibrary::GetDerivedStructs(nullptr); TestTrue(TEXT("No structs"), DerivedStructs.IsEmpty()); }); TestNotEqual(TEXT("Raised error"), *ExceptionHandler.GetException(), TEXT("")); })
1743 Вызывает It(TEXT("raises error with destroyed struct."), [this]() { UUserDefinedStruct* Struct = NewObject<UUserDefinedStruct>(GetTransientPackage()); const FString StructPath = Struct->GetPathName(); Struct->MarkAsGarbage(); FToolCallExceptionHandler ExceptionHandler; ExceptionHandler.CaptureErrorsIn( [this, Struct]() { TArray<UScriptStruct*> DerivedStructs = UToolsetLibrary::GetDerivedStructs(Struct); TestTrue(TEXT("No structs"), DerivedStructs.IsEmpty()); }); const FString Exception = ExceptionHandler.GetException(); TestTrue(TEXT("Reports the struct as destroyed"), Exception.Contains(TEXT("has been destroyed"))); TestTrue(TEXT("Names the struct"), Exception.Contains(StructPath)); })
```

<a id="sym-333039"></a>

## END_DEFINE_SPEC::__anon43a3d3137102::__anon43a3d3137202

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 1724 · function

```
END_DEFINE_SPEC::__anon43a3d3137102::__anon43a3d3137202()
```

Лямбда AST · строки 1724–1728

```
1723 Захват лямбды — [this]
1725 Объявляет — TArray<UScriptStruct*> Substructs = UToolsetLibrary::GetDerivedStructs( FAnimNode_Base::StaticStruct());
1727 Вызывает TestTrue("Subclass", Substructs.Contains(FAnimNode_Root::StaticStruct()))
```

<a id="sym-333040"></a>

## END_DEFINE_SPEC::__anon43a3d3137102::__anon43a3d3137302

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 1731 · function

```
END_DEFINE_SPEC::__anon43a3d3137102::__anon43a3d3137302()
```

Лямбда AST · строки 1731–1741

```
1730 Захват лямбды — [this]
1732 Объявляет — FToolCallExceptionHandler ExceptionHandler;
1733 Вызывает ExceptionHandler.CaptureErrorsIn( [this]() { TArray<UScriptStruct*> DerivedStructs = UToolsetLibrary::GetDerivedStructs(nullptr); TestTrue(TEXT("No structs"), DerivedStructs.IsEmpty()); })
1740 Вызывает TestNotEqual(TEXT("Raised error"), *ExceptionHandler.GetException(), TEXT(""))
```

<a id="sym-333041"></a>

## END_DEFINE_SPEC::__anon43a3d3137102::__anon43a3d3137302::__anon43a3d3137402

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 1735 · function

```
END_DEFINE_SPEC::__anon43a3d3137102::__anon43a3d3137302::__anon43a3d3137402()
```

Лямбда AST · строки 1735–1739

```
1734 Захват лямбды — [this]
1736 Объявляет — TArray<UScriptStruct*> DerivedStructs = UToolsetLibrary::GetDerivedStructs(nullptr);
1738 Вызывает TestTrue(TEXT("No structs"), DerivedStructs.IsEmpty())
```

<a id="sym-333042"></a>

## END_DEFINE_SPEC::__anon43a3d3137102::__anon43a3d3137502

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 1744 · function

```
END_DEFINE_SPEC::__anon43a3d3137102::__anon43a3d3137502()
```

Лямбда AST · строки 1744–1759

```
1743 Захват лямбды — [this]
1745 Объявляет — UUserDefinedStruct* Struct = NewObject<UUserDefinedStruct>(GetTransientPackage());
1746 Объявляет — const FString StructPath = Struct->GetPathName();
1747 Вызывает Struct->MarkAsGarbage()
1748 Объявляет — FToolCallExceptionHandler ExceptionHandler;
1749 Вызывает ExceptionHandler.CaptureErrorsIn( [this, Struct]() { TArray<UScriptStruct*> DerivedStructs = UToolsetLibrary::GetDerivedStructs(Struct); TestTrue(TEXT("No structs"), DerivedStructs.IsEmpty()); })
1756 Объявляет — const FString Exception = ExceptionHandler.GetException();
1757 Вызывает TestTrue(TEXT("Reports the struct as destroyed"), Exception.Contains(TEXT("has been destroyed")))
1758 Вызывает TestTrue(TEXT("Names the struct"), Exception.Contains(StructPath))
```

<a id="sym-333043"></a>

## END_DEFINE_SPEC::__anon43a3d3137102::__anon43a3d3137502::__anon43a3d3137602

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 1751 · function

```
END_DEFINE_SPEC::__anon43a3d3137102::__anon43a3d3137502::__anon43a3d3137602()
```

Лямбда AST · строки 1751–1755

```
1750 Захват лямбды — [this, Struct]
1752 Объявляет — TArray<UScriptStruct*> DerivedStructs = UToolsetLibrary::GetDerivedStructs(Struct);
1754 Вызывает TestTrue(TEXT("No structs"), DerivedStructs.IsEmpty())
```

<a id="sym-333044"></a>

## ResetTransactions

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 1773 · function

```
void ResetTransactions()
```

AST · строки 1773–1783

```
1775 Если (GEditor && GEditor->Trans)
1777   Вызывает GEditor->Trans->Reset( NSLOCTEXT( "FToolsetLibraryUndoTransactionSpec", "ResetReason", "Test setup"))
```

<a id="sym-333045"></a>

## RecordToggleTransaction

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 1787 · function

```
void RecordToggleTransaction()
```

AST · строки 1787–1799

```
1789 Вызывает GEditor->BeginTransaction( TEXT("FToolsetLibraryUndoTransactionSpec"), NSLOCTEXT( "FToolsetLibraryUndoTransactionSpec", "ToggleTransactionTitle", "Toggle VisibleProperty"), TestObject)
1796 Вызывает TestObject->Modify()
1797 Записывает в TestObject->VisibleProperty значение true
1798 Вызывает GEditor->EndTransaction()
```

<a id="sym-333046"></a>

## END_DEFINE_SPEC

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 1801 · function

```
END_DEFINE_SPEC(FToolsetLibraryUndoTransactionSpec)
```

Границы Ctags · строки 1801–1943

```
1805 Если (!GEditor)
1807   Вызывает AddInfo(TEXT("Test skipped: No GEditor available."))
1808   Завершает вызов без значения
1811 Вызывает BeforeEach([this] { ResetTransactions(); TestObject = NewObject<UToolsetJsonTestObject>( GetTransientPackage(), NAME_None, RF_Transient | RF_Transactional); TestObject->AddToRoot(); })
1821 Вызывает AfterEach([this] { if (TestObject) { TestObject->RemoveFromRoot(); TestObject = nullptr; } ResetTransactions(); })
1831 Вызывает Describe("with no committed transaction on the stack", [this] { It("returns false and leaves the object unchanged", [this] { TestObject->VisibleProperty = true; const bool bUndone = UToolsetLibrary::UndoTransaction(); TestFalse(TEXT("UndoTransaction return value"), bUndone); TestTrue(TEXT("VisibleProperty unchanged"), TestObject->VisibleProperty); }); })
1842 Вызывает Describe("with a committed transaction modifying an object", [this] { It("reverts the modification and returns true", [this] { RecordToggleTransaction(); TestTrue(TEXT("VisibleProperty after transaction"), TestObject->VisibleProperty); const bool bUndone = UToolsetLibrary::UndoTransaction(); TestTrue(TEXT("UndoTransaction return value"), bUndone); TestFalse(TEXT("VisibleProperty reverted"), TestObject->VisibleProperty); }); It("with bCanRedo=false removes the transaction from the buffer", [this] { RecordToggleTransaction(); const int32 QueueLengthBefore = GEditor->Trans->GetQueueLength(); TestEqual(TEXT("Transaction is on the queue"), QueueLengthBefore, 1); UToolsetLibrary::UndoTransaction(/*bCanRedo=*/false); // With bCanRedo=false the transaction is popped off the queue // entirely so the user has no zombie redo entry to deal with. TestEqual( TEXT("Queue length after rollback"), GEditor->Trans->GetQueueLength(), 0); }); It("with bCanRedo=true keeps the transaction available for redo", [this] { RecordToggleTransaction(); UToolsetLibrary::UndoTransaction(/*bCanRedo=*/true); TestFalse(TEXT("VisibleProperty reverted"), TestObject->VisibleProperty); TestEqual( TEXT("Queue length unchanged"), GEditor->Trans->GetQueueLength(), 1); TestEqual( TEXT("Undo count incremented"), GEditor->Trans->GetUndoCount(), 1); }); })
1886 Вызывает Describe("GetActiveUndoCount", [this] { It("returns zero on an empty stack", [this] { TestEqual( TEXT("Active undo count when stack is empty"), UToolsetLibrary::GetActiveUndoCount(), 0); }); It("returns the count of committed entries above the redo split", [this] { RecordToggleTransaction(); TestEqual( TEXT("After one commit"), UToolsetLibrary::GetActiveUndoCount(), 1); RecordToggleTransaction(); TestEqual( TEXT("After two commits"), UToolsetLibrary::GetActiveUndoCount(), 2); }); It("excludes entries that have been moved into the redo half", [this] { RecordToggleTransaction(); UToolsetLibrary::UndoTransaction(/*bCanRedo=*/true); // The entry is still on the queue (length 1) but sits in the // redo half (undo count 1); active count is the difference. TestEqual( TEXT("Active undo count after one undo with redo retained"), UToolsetLibrary::GetActiveUndoCount(), 0); }); It("does not change when a begin/end pair makes no modifications", [this] { RecordToggleTransaction(); const int32 Before = UToolsetLibrary::GetActiveUndoCount(); // Open and close a transaction without modifying any UObjects. // UTransBuffer::End drops the transient record from the buffer, // so the active count must stay put. GEditor->BeginTransaction( TEXT("FToolsetLibraryUndoTransactionSpec"), NSLOCTEXT( "FToolsetLibraryUndoTransactionSpec", "EmptyTransactionTitle", "Empty transaction"), nullptr); GEditor->EndTransaction(); TestEqual( TEXT("Active undo count unchanged after empty begin/end"), UToolsetLibrary::GetActiveUndoCount(), Before); }); })
```

<a id="sym-333047"></a>

## END_DEFINE_SPEC::__anon43a3d3137702

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 1812 · function

```
END_DEFINE_SPEC::__anon43a3d3137702
```

Лямбда AST · строки 1812–1819

```
1811 Захват лямбды — [this]
1813 Вызывает ResetTransactions()
1814 Записывает в TestObject значение NewObject<UToolsetJsonTestObject>( GetTransientPackage(), NAME_None, RF_Transient | RF_Transactional)
1818 Вызывает TestObject->AddToRoot()
```

<a id="sym-333048"></a>

## END_DEFINE_SPEC::__anon43a3d3137802

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 1822 · function

```
END_DEFINE_SPEC::__anon43a3d3137802
```

Лямбда AST · строки 1822–1829

```
1821 Захват лямбды — [this]
1823 Если (TestObject)
1825   Вызывает TestObject->RemoveFromRoot()
1826   Записывает в TestObject значение nullptr
1828 Вызывает ResetTransactions()
```

<a id="sym-333049"></a>

## END_DEFINE_SPEC::__anon43a3d3137902

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 1832 · function

```
END_DEFINE_SPEC::__anon43a3d3137902
```

Лямбда AST · строки 1832–1840

```
1831 Захват лямбды — [this]
1833 Вызывает It("returns false and leaves the object unchanged", [this] { TestObject->VisibleProperty = true; const bool bUndone = UToolsetLibrary::UndoTransaction(); TestFalse(TEXT("UndoTransaction return value"), bUndone); TestTrue(TEXT("VisibleProperty unchanged"), TestObject->VisibleProperty); })
```

<a id="sym-333050"></a>

## END_DEFINE_SPEC::__anon43a3d3137902::__anon43a3d3137a02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 1834 · function

```
END_DEFINE_SPEC::__anon43a3d3137902::__anon43a3d3137a02
```

Лямбда AST · строки 1834–1839

```
1833 Захват лямбды — [this]
1835 Записывает в TestObject->VisibleProperty значение true
1836 Объявляет — const bool bUndone = UToolsetLibrary::UndoTransaction();
1837 Вызывает TestFalse(TEXT("UndoTransaction return value"), bUndone)
1838 Вызывает TestTrue(TEXT("VisibleProperty unchanged"), TestObject->VisibleProperty)
```

<a id="sym-333051"></a>

## END_DEFINE_SPEC::__anon43a3d3137b02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 1843 · function

```
END_DEFINE_SPEC::__anon43a3d3137b02
```

Лямбда AST · строки 1843–1884

```
1842 Захват лямбды — [this]
1844 Вызывает It("reverts the modification and returns true", [this] { RecordToggleTransaction(); TestTrue(TEXT("VisibleProperty after transaction"), TestObject->VisibleProperty); const bool bUndone = UToolsetLibrary::UndoTransaction(); TestTrue(TEXT("UndoTransaction return value"), bUndone); TestFalse(TEXT("VisibleProperty reverted"), TestObject->VisibleProperty); })
1855 Вызывает It("with bCanRedo=false removes the transaction from the buffer", [this] { RecordToggleTransaction(); const int32 QueueLengthBefore = GEditor->Trans->GetQueueLength(); TestEqual(TEXT("Transaction is on the queue"), QueueLengthBefore, 1); UToolsetLibrary::UndoTransaction(/*bCanRedo=*/false); // With bCanRedo=false the transaction is popped off the queue // entirely so the user has no zombie redo entry to deal with. TestEqual( TEXT("Queue length after rollback"), GEditor->Trans->GetQueueLength(), 0); })
1870 Вызывает It("with bCanRedo=true keeps the transaction available for redo", [this] { RecordToggleTransaction(); UToolsetLibrary::UndoTransaction(/*bCanRedo=*/true); TestFalse(TEXT("VisibleProperty reverted"), TestObject->VisibleProperty); TestEqual( TEXT("Queue length unchanged"), GEditor->Trans->GetQueueLength(), 1); TestEqual( TEXT("Undo count incremented"), GEditor->Trans->GetUndoCount(), 1); })
```

<a id="sym-333052"></a>

## END_DEFINE_SPEC::__anon43a3d3137b02::__anon43a3d3137c02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 1845 · function

```
END_DEFINE_SPEC::__anon43a3d3137b02::__anon43a3d3137c02
```

Лямбда AST · строки 1845–1853

```
1844 Захват лямбды — [this]
1846 Вызывает RecordToggleTransaction()
1847 Вызывает TestTrue(TEXT("VisibleProperty after transaction"), TestObject->VisibleProperty)
1849 Объявляет — const bool bUndone = UToolsetLibrary::UndoTransaction();
1851 Вызывает TestTrue(TEXT("UndoTransaction return value"), bUndone)
1852 Вызывает TestFalse(TEXT("VisibleProperty reverted"), TestObject->VisibleProperty)
```

<a id="sym-333053"></a>

## END_DEFINE_SPEC::__anon43a3d3137b02::__anon43a3d3137d02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 1856 · function

```
END_DEFINE_SPEC::__anon43a3d3137b02::__anon43a3d3137d02
```

Лямбда AST · строки 1856–1868

```
1855 Захват лямбды — [this]
1857 Вызывает RecordToggleTransaction()
1858 Объявляет — const int32 QueueLengthBefore = GEditor->Trans->GetQueueLength();
1859 Вызывает TestEqual(TEXT("Transaction is on the queue"), QueueLengthBefore, 1)
1861 Вызывает UToolsetLibrary::UndoTransaction(/*bCanRedo=*/false)
1865 Вызывает TestEqual( TEXT("Queue length after rollback"), GEditor->Trans->GetQueueLength(), 0)
```

<a id="sym-333054"></a>

## END_DEFINE_SPEC::__anon43a3d3137b02::__anon43a3d3137e02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 1871 · function

```
END_DEFINE_SPEC::__anon43a3d3137b02::__anon43a3d3137e02
```

Лямбда AST · строки 1871–1883

```
1870 Захват лямбды — [this]
1872 Вызывает RecordToggleTransaction()
1874 Вызывает UToolsetLibrary::UndoTransaction(/*bCanRedo=*/true)
1876 Вызывает TestFalse(TEXT("VisibleProperty reverted"), TestObject->VisibleProperty)
1877 Вызывает TestEqual( TEXT("Queue length unchanged"), GEditor->Trans->GetQueueLength(), 1)
1880 Вызывает TestEqual( TEXT("Undo count incremented"), GEditor->Trans->GetUndoCount(), 1)
```

<a id="sym-333055"></a>

## END_DEFINE_SPEC::__anon43a3d3137f02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 1887 · function

```
END_DEFINE_SPEC::__anon43a3d3137f02
```

Лямбда AST · строки 1887–1941

```
1886 Захват лямбды — [this]
1888 Вызывает It("returns zero on an empty stack", [this] { TestEqual( TEXT("Active undo count when stack is empty"), UToolsetLibrary::GetActiveUndoCount(), 0); })
1895 Вызывает It("returns the count of committed entries above the redo split", [this] { RecordToggleTransaction(); TestEqual( TEXT("After one commit"), UToolsetLibrary::GetActiveUndoCount(), 1); RecordToggleTransaction(); TestEqual( TEXT("After two commits"), UToolsetLibrary::GetActiveUndoCount(), 2); })
1908 Вызывает It("excludes entries that have been moved into the redo half", [this] { RecordToggleTransaction(); UToolsetLibrary::UndoTransaction(/*bCanRedo=*/true); // The entry is still on the queue (length 1) but sits in the // redo half (undo count 1); active count is the difference. TestEqual( TEXT("Active undo count after one undo with redo retained"), UToolsetLibrary::GetActiveUndoCount(), 0); })
1920 Вызывает It("does not change when a begin/end pair makes no modifications", [this] { RecordToggleTransaction(); const int32 Before = UToolsetLibrary::GetActiveUndoCount(); // Open and close a transaction without modifying any UObjects. // UTransBuffer::End drops the transient record from the buffer, // so the active count must stay put. GEditor->BeginTransaction( TEXT("FToolsetLibraryUndoTransactionSpec"), NSLOCTEXT( "FToolsetLibraryUndoTransactionSpec", "EmptyTransactionTitle", "Empty transaction"), nullptr); GEditor->EndTransaction(); TestEqual( TEXT("Active undo count unchanged after empty begin/end"), UToolsetLibrary::GetActiveUndoCount(), Before); })
```

<a id="sym-333056"></a>

## END_DEFINE_SPEC::__anon43a3d3137f02::__anon43a3d3138002

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 1889 · function

```
END_DEFINE_SPEC::__anon43a3d3137f02::__anon43a3d3138002
```

Лямбда AST · строки 1889–1893

```
1888 Захват лямбды — [this]
1890 Вызывает TestEqual( TEXT("Active undo count when stack is empty"), UToolsetLibrary::GetActiveUndoCount(), 0)
```

<a id="sym-333057"></a>

## END_DEFINE_SPEC::__anon43a3d3137f02::__anon43a3d3138102

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 1896 · function

```
END_DEFINE_SPEC::__anon43a3d3137f02::__anon43a3d3138102
```

Лямбда AST · строки 1896–1906

```
1895 Захват лямбды — [this]
1897 Вызывает RecordToggleTransaction()
1898 Вызывает TestEqual( TEXT("After one commit"), UToolsetLibrary::GetActiveUndoCount(), 1)
1902 Вызывает RecordToggleTransaction()
1903 Вызывает TestEqual( TEXT("After two commits"), UToolsetLibrary::GetActiveUndoCount(), 2)
```

<a id="sym-333058"></a>

## END_DEFINE_SPEC::__anon43a3d3137f02::__anon43a3d3138202

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 1909 · function

```
END_DEFINE_SPEC::__anon43a3d3137f02::__anon43a3d3138202
```

Лямбда AST · строки 1909–1918

```
1908 Захват лямбды — [this]
1910 Вызывает RecordToggleTransaction()
1911 Вызывает UToolsetLibrary::UndoTransaction(/*bCanRedo=*/true)
1915 Вызывает TestEqual( TEXT("Active undo count after one undo with redo retained"), UToolsetLibrary::GetActiveUndoCount(), 0)
```

<a id="sym-333059"></a>

## END_DEFINE_SPEC::__anon43a3d3137f02::__anon43a3d3138302

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 1921 · function

```
END_DEFINE_SPEC::__anon43a3d3137f02::__anon43a3d3138302
```

Лямбда AST · строки 1921–1940

```
1920 Захват лямбды — [this]
1922 Вызывает RecordToggleTransaction()
1923 Объявляет — const int32 Before = UToolsetLibrary::GetActiveUndoCount();
1928 Вызывает GEditor->BeginTransaction( TEXT("FToolsetLibraryUndoTransactionSpec"), NSLOCTEXT( "FToolsetLibraryUndoTransactionSpec", "EmptyTransactionTitle", "Empty transaction"), nullptr)
1935 Вызывает GEditor->EndTransaction()
1937 Вызывает TestEqual( TEXT("Active undo count unchanged after empty begin/end"), UToolsetLibrary::GetActiveUndoCount(), Before)
```

<a id="sym-333060"></a>

## UE::ToolsetRegistry::FToolsetRegistryToolsetDescriptorTestFromStringValidName::RunTest

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetRegistryTest.cpp, строка 23 · function

```
bool UE::ToolsetRegistry::FToolsetRegistryToolsetDescriptorTestFromStringValidName::RunTest(const FString & UnusedParameters)
```

AST · строки 23–38

```
27 Объявляет — TValueOrError<FToolDescriptor, FString> Descriptor = FToolDescriptor::FromString(TEXT("ToolsetName.ToolName"));
29 Операция — (void)TestTrue(TEXT("FromString_Valid"), Descriptor.HasValue())
30 Объявляет — FToolDescriptor* Value = Descriptor.TryGetValue();
31 Если (TestNotNull(TEXT("FromString_Valid_FoundValue"), Value))
33   Операция — (void)TestEqual(TEXT("FromString_Valid_ToolsetName"), Value->ToolsetName, TEXT("ToolsetName"))
35   Операция — (void)TestEqual(TEXT("FromString_Valid_ToolName"), Value->ToolName, TEXT("ToolName"))
37 Возвращает true
```

<a id="sym-333061"></a>

## UE::ToolsetRegistry::FToolsetRegistryToolsetDescriptorTestFromStringInvalidToolsetName::RunTest

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetRegistryTest.cpp, строка 45 · function

```
bool UE::ToolsetRegistry::FToolsetRegistryToolsetDescriptorTestFromStringInvalidToolsetName::RunTest(const FString & UnusedParameters)
```

AST с фрагментами · строки 45–59

```
49 Объявляет — TValueOrError<FToolDescriptor, FString> Descriptor = FToolDescriptor::FromString(TEXT("InvalidToolNameWithoutDot"));
51 Операция — (void)TestTrue(TEXT("FromString_Invalid_MissingDot"), Descriptor.HasError())
52 Операция — (void)TestEqual( TEXT("FromString_Invalid_MissingDot_String"), Descriptor.GetError(), TEXT("Invalid tool name format. Expected format: ") TEXT("ToolsetName.ToolName, got InvalidToolNameWithoutDot"))
58 Возвращает true
```

<a id="sym-333062"></a>

## UE::ToolsetRegistry::FToolsetRegistryToolsetDescriptorTestFromStringMissingToolsetName::RunTest

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetRegistryTest.cpp, строка 66 · function

```
bool UE::ToolsetRegistry::FToolsetRegistryToolsetDescriptorTestFromStringMissingToolsetName::RunTest(const FString & UnusedParameters)
```

AST с фрагментами · строки 66–80

```
70 Объявляет — TValueOrError<FToolDescriptor, FString> Descriptor = FToolDescriptor::FromString(TEXT(".ToolNameWithoutToolset"));
72 Операция — (void)TestTrue(TEXT("FromString_Invalid_MissingToolsetName"), Descriptor.HasError())
73 Операция — (void)TestEqual( TEXT("FromString_Invalid_MissingToolsetName_String"), Descriptor.GetError(), TEXT("Invalid tool name format. Expected format: ") TEXT("ToolsetName.ToolName, got .ToolNameWithoutToolset"))
79 Возвращает true
```

<a id="sym-333063"></a>

## UE::ToolsetRegistry::FToolsetRegistryToolsetDescriptorTestFromStringMissingToolName::RunTest

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetRegistryTest.cpp, строка 87 · function

```
bool UE::ToolsetRegistry::FToolsetRegistryToolsetDescriptorTestFromStringMissingToolName::RunTest(const FString & UnusedParameters)
```

AST с фрагментами · строки 87–101

```
91 Объявляет — TValueOrError<FToolDescriptor, FString> Descriptor = FToolDescriptor::FromString(TEXT("ToolsetWithoutToolname."));
93 Операция — (void)TestTrue(TEXT("FromString_Invalid_MissingToolName"), Descriptor.HasError())
94 Операция — (void)TestEqual( TEXT("FromString_Invalid_MissingToolName_String"), Descriptor.GetError(), TEXT("Invalid tool name format. Expected format: ") TEXT("ToolsetName.ToolName, got ToolsetWithoutToolname."))
100 Возвращает true
```

<a id="sym-333064"></a>

## UE::ToolsetRegistry::FToolsetRegistryToolsetDescriptorTestFromStringMultipleDots::RunTest

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetRegistryTest.cpp, строка 108 · function

```
bool UE::ToolsetRegistry::FToolsetRegistryToolsetDescriptorTestFromStringMultipleDots::RunTest(const FString & UnusedParameters)
```

AST · строки 108–130

```
112 Объявляет — TValueOrError<FToolDescriptor, FString> Descriptor = FToolDescriptor::FromString(TEXT("Complex.Toolset.Name.ToolName"));
114 Операция — (void)TestTrue(TEXT("FromString_Valid_MultipleDots"), Descriptor.HasValue())
115 Объявляет — FToolDescriptor* Value = Descriptor.TryGetValue();
116 Если (!Value)
118   Возвращает false
120 Операция — (void)TestEqual( TEXT("FromString_Valid_MultipleDots_ToolsetName"), Descriptor.TryGetValue()->ToolsetName, TEXT("Complex.Toolset.Name"))
124 Операция — (void)TestEqual( TEXT("FromString_Valid_MultipleDots_ToolName"), Descriptor.TryGetValue()->ToolName, TEXT("ToolName"))
129 Возвращает true
```

<a id="sym-333065"></a>

## UE::ToolsetRegistry::FToolsetRegistryTestRegistrationSuccess::RunTest

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetRegistryTest.cpp, строка 137 · function

```
bool UE::ToolsetRegistry::FToolsetRegistryTestRegistrationSuccess::RunTest(const FString & UnusedParameters)
```

AST · строки 137–149

```
140 Объявляет — TUniquePtr<FToolsetRegistry> Registry = MakeUnique<FToolsetRegistry>();
143 Объявляет — TSharedPtr<FToolset> ValidToolsetHandler = MakeShared<FFakeToolset>(TEXT("Fake"));
144 Операция — (void)TestTrue( TEXT("RegisterToolsetHandler_Valid"), Registry->RegisterToolset(ValidToolsetHandler))
148 Возвращает true
```

<a id="sym-333066"></a>

## UE::ToolsetRegistry::FToolsetRegistryTestRegistrationDoubleRegistration::RunTest

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetRegistryTest.cpp, строка 156 · function

```
bool UE::ToolsetRegistry::FToolsetRegistryTestRegistrationDoubleRegistration::RunTest(const FString & UnusedParameters)
```

AST · строки 156–171

```
159 Объявляет — TUniquePtr<FToolsetRegistry> Registry = MakeUnique<FToolsetRegistry>();
160 Объявляет — TSharedPtr<FToolset> ValidToolsetHandler = MakeShared<FFakeToolset>(TEXT("Fake"));
161 Вызывает Registry->RegisterToolset(ValidToolsetHandler)
164 Вызывает AddExpectedError(TEXT("Toolset 'Fake' already registered.*"), EAutomationExpectedMessageFlags::Contains, 1, true)
166 Операция — (void)TestFalse( TEXT("RegisterToolsetHandler_Duplicate"), Registry->RegisterToolset(ValidToolsetHandler))
170 Возвращает true
```

<a id="sym-333067"></a>

## UE::ToolsetRegistry::FToolsetRegistryTestUnregistrationSuccess::RunTest

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetRegistryTest.cpp, строка 178 · function

```
bool UE::ToolsetRegistry::FToolsetRegistryTestUnregistrationSuccess::RunTest(const FString & UnusedParameters)
```

AST · строки 178–191

```
181 Объявляет — TUniquePtr<FToolsetRegistry> Registry = MakeUnique<FToolsetRegistry>();
182 Объявляет — TSharedPtr<FToolset> ValidToolsetHandler = MakeShared<FFakeToolset>(TEXT("Fake"));
183 Вызывает Registry->RegisterToolset(ValidToolsetHandler)
186 Операция — (void)TestTrue( TEXT("UnregisterToolsetHandler_Valid"), Registry->UnregisterToolset(ValidToolsetHandler))
190 Возвращает true
```

<a id="sym-333068"></a>

## UE::ToolsetRegistry::FToolsetRegistryTestUnregistrationUnregisteredToolset::RunTest

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetRegistryTest.cpp, строка 198 · function

```
bool UE::ToolsetRegistry::FToolsetRegistryTestUnregistrationUnregisteredToolset::RunTest(const FString & UnusedParameters)
```

AST · строки 198–213

```
201 Объявляет — TUniquePtr<FToolsetRegistry> Registry = MakeUnique<FToolsetRegistry>();
202 Вызывает Registry->RegisterToolset(MakeShared<FFakeToolset>(TEXT("Fake")))
205 Объявляет — TSharedPtr<FToolset> UnregisteredToolsetHandler = MakeShared<FFakeToolset>(TEXT("AnotherFake"));
207 Вызывает AddExpectedError(TEXT("Toolset 'AnotherFake' not registered"))
208 Операция — (void)TestFalse( TEXT("UnregisterToolsetHandler_NotRegistered"), Registry->UnregisterToolset(UnregisteredToolsetHandler))
212 Возвращает true
```

<a id="sym-333069"></a>

## UE::ToolsetRegistry::FToolsetRegistryTestUnregistrationDoubleUnregistration::RunTest

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetRegistryTest.cpp, строка 220 · function

```
bool UE::ToolsetRegistry::FToolsetRegistryTestUnregistrationDoubleUnregistration::RunTest(const FString & UnusedParameters)
```

AST · строки 220–235

```
223 Объявляет — TUniquePtr<FToolsetRegistry> Registry = MakeUnique<FToolsetRegistry>();
224 Объявляет — TSharedPtr<FToolset> ValidToolsetHandler = MakeShared<FFakeToolset>(TEXT("Fake"));
225 Вызывает Registry->RegisterToolset(ValidToolsetHandler)
226 Вызывает Registry->UnregisterToolset(ValidToolsetHandler)
229 Вызывает AddExpectedError(TEXT("Toolset 'Fake' not registered"))
230 Операция — (void)TestFalse( TEXT("UnregisterToolsetHandler_AlreadyUnregistered"), Registry->UnregisterToolset(ValidToolsetHandler))
234 Возвращает true
```

<a id="sym-333070"></a>

## UE::ToolsetRegistry::FToolsetRegistryTestFindSuccess::RunTest

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetRegistryTest.cpp, строка 242 · function

```
bool UE::ToolsetRegistry::FToolsetRegistryTestFindSuccess::RunTest(const FString & UnusedParameters)
```

AST · строки 242–272

```
244 Объявляет — TUniquePtr<FToolsetRegistry> Registry = MakeUnique<FToolsetRegistry>();
245 Объявляет — TSharedPtr<FToolset> Fake = MakeShared<FFakeToolset>(TEXT("Fake"));
246 Объявляет — TSharedPtr<FToolset> AnotherFake = MakeShared<FFakeToolset>(TEXT("AnotherFake"));
247 Вызывает Registry->RegisterToolset(Fake)
248 Вызывает Registry->RegisterToolset(AnotherFake)
251 Объявляет — TSharedPtr<FToolset> FoundToolsetHandler = Registry->Find(TEXT("Fake"));
252 Операция — (void)TestTrue( TEXT("FindToolsetHandler_Registered_NotNull"), FoundToolsetHandler.IsValid())
254 Если (!FoundToolsetHandler)
256   Возвращает false
258 Операция — (void)TestEqual(TEXT("FindToolsetHandler_Registered_Correct"), FoundToolsetHandler, Fake)
260 Записывает в FoundToolsetHandler значение Registry->Find(TEXT("AnotherFake"))
261 Операция — (void)TestTrue(TEXT("FindToolsetHandler_AnotherRegistered_NotNull"), FoundToolsetHandler.IsValid())
263 Если (!FoundToolsetHandler)
265   Возвращает false
267 Операция — (void)TestEqual( TEXT("FindToolsetHandler_AnotherRegistered_Correct"), FoundToolsetHandler, AnotherFake)
271 Возвращает true
```

<a id="sym-333071"></a>

## UE::ToolsetRegistry::FToolsetRegistryTestFindNonexistentToolsetLogError::RunTest

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetRegistryTest.cpp, строка 279 · function

```
bool UE::ToolsetRegistry::FToolsetRegistryTestFindNonexistentToolsetLogError::RunTest(const FString & UnusedParameters)
```

AST · строки 279–293

```
282 Объявляет — TUniquePtr<FToolsetRegistry> Registry = MakeUnique<FToolsetRegistry>();
283 Объявляет — TSharedPtr<FToolset> Fake = MakeShared<FFakeToolset>(TEXT("Fake"));
284 Вызывает Registry->RegisterToolset(Fake)
287 Вызывает AddExpectedError(TEXT("Toolset 'NonExistentToolset' not found"))
288 Объявляет — TSharedPtr<FToolset> FoundToolsetHandler = Registry->Find(TEXT("NonExistentToolset"), true);
290 Операция — (void)TestFalse(TEXT("FindToolsetHandler_Unregistered"), FoundToolsetHandler.IsValid())
292 Возвращает true
```

<a id="sym-333072"></a>

## UE::ToolsetRegistry::FToolsetRegistryTestFindNonexistentToolsetReturnErrorMessage::RunTest

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetRegistryTest.cpp, строка 300 · function

```
bool UE::ToolsetRegistry::FToolsetRegistryTestFindNonexistentToolsetReturnErrorMessage::RunTest(const FString & UnusedParameters)
```

AST · строки 300–320

```
303 Объявляет — TUniquePtr<FToolsetRegistry> Registry = MakeUnique<FToolsetRegistry>();
304 Объявляет — TSharedPtr<FToolset> Fake = MakeShared<FFakeToolset>(TEXT("Fake"));
305 Вызывает Registry->RegisterToolset(Fake)
308 Объявляет — FString ErrorMessage;
309 Объявляет — TSharedPtr<FToolset> FoundToolsetHandler = Registry->Find(TEXT("NonExistentToolset"), false, &ErrorMessage);
311 Операция — (void)TestFalse( TEXT("FindToolsetHandler_UnregisteredWithErrorMessage_Found"), FoundToolsetHandler.IsValid())
314 Операция — (void)TestEqual( TEXT("FindToolsetHandler_UnregisteredWithErrorMessage_ErrorMessage"), ErrorMessage, TEXT("Toolset 'NonExistentToolset' not found"))
319 Возвращает true
```

<a id="sym-333073"></a>

## UE::ToolsetRegistry::FToolsetRegistryTestForEachToolsetSuccess::RunTest

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetRegistryTest.cpp, строка 327 · function

```
bool UE::ToolsetRegistry::FToolsetRegistryTestForEachToolsetSuccess::RunTest(const FString & UnusedParameters)
```

AST · строки 327–351

```
329 Объявляет — TUniquePtr<FToolsetRegistry> Registry = MakeUnique<FToolsetRegistry>();
330 Объявляет — TSharedPtr<FToolset> Fake = MakeShared<FFakeToolset>(TEXT("Fake"));
331 Объявляет — TSharedPtr<FToolset> AnotherFake = MakeShared<FFakeToolset>(TEXT("AnotherFake"));
332 Вызывает Registry->RegisterToolset(Fake)
333 Вызывает Registry->RegisterToolset(AnotherFake)
335 Объявляет — TArray<FString> VisitedNames;
336 Вызывает Registry->ForEachToolset([&VisitedNames](const FString& Name, const FToolset&) { VisitedNames.Add(Name); })
341 Объявляет — FString VisitedNamesString = FString::Join(VisitedNames, TEXT(", "));
342 Перебор — for (const auto& Toolset : TArray<TSharedPtr<FToolset>>({ Fake, AnotherFake }))
344   Операция — (void)TestTrue( FString::Printf( TEXT("VisitedNames (%s) contains %s"), *VisitedNamesString, *Toolset->GetToolsetName()), VisitedNames.Contains(Toolset->GetToolsetName()))
350 Возвращает true
```

<a id="sym-333074"></a>

## UE::ToolsetRegistry::FToolsetRegistryTestForEachToolsetSuccess::RunTest::__anon242353170102

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetRegistryTest.cpp, строка 337 · function

```
UE::ToolsetRegistry::FToolsetRegistryTestForEachToolsetSuccess::RunTest::__anon242353170102(const FString& Name, const FToolset&)
```

Лямбда AST · строки 337–339

```
336 Захват лямбды — [&VisitedNames]
338 Вызывает VisitedNames.Add(Name)
```

<a id="sym-333075"></a>

## UE::ToolsetRegistry::FToolsetRegistryTestExecuteToolSuccess::RunTest

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetRegistryTest.cpp, строка 358 · function

```
bool UE::ToolsetRegistry::FToolsetRegistryTestExecuteToolSuccess::RunTest(const FString & UnusedParameters)
```

AST · строки 358–384

```
361 Объявляет — TUniquePtr<FToolsetRegistry> Registry = MakeUnique<FToolsetRegistry>();
364 Объявляет — TSharedPtr<FToolset> ValidToolsetHandler = MakeShared<FFakeToolset>(TEXT("Fake"));
365 Операция — (void)TestTrue( TEXT("RegisterToolsetHandler_Valid"), Registry->RegisterToolset(ValidToolsetHandler))
369 Объявляет — FString InputArguments(TEXT(R"({\"input\": \"value\"})"));
372 Вызывает Registry->ExecuteTool(TEXT("Fake.SomeTool"), InputArguments) .Next([this](TValueOrError<FString, FString> Result) { (void)TestTrue(TEXT("ExecuteTool_SuccessValue"), Result.HasValue()); (void)TestEqual( TEXT("ExecuteTool_ResultJson"), Result.StealValue(), FFakeToolset::SUCCESSFUL_RESULT); }) .Wait()
383 Возвращает true
```

<a id="sym-333076"></a>

## UE::ToolsetRegistry::FToolsetRegistryTestExecuteToolSuccess::RunTest::__anon242353170202

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetRegistryTest.cpp, строка 374 · function

```
UE::ToolsetRegistry::FToolsetRegistryTestExecuteToolSuccess::RunTest::__anon242353170202(TValueOrError<FString, FString> Result)
```

Лямбда AST · строки 374–380

```
373 Захват лямбды — [this]
375 Операция — (void)TestTrue(TEXT("ExecuteTool_SuccessValue"), Result.HasValue())
376 Операция — (void)TestEqual( TEXT("ExecuteTool_ResultJson"), Result.StealValue(), FFakeToolset::SUCCESSFUL_RESULT)
```

<a id="sym-333077"></a>

## UE::ToolsetRegistry::FToolsetRegistryTestExecuteToolNonexistantTool::RunTest

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetRegistryTest.cpp, строка 391 · function

```
bool UE::ToolsetRegistry::FToolsetRegistryTestExecuteToolNonexistantTool::RunTest(const FString & UnusedParameters)
```

AST · строки 391–415

```
394 Объявляет — TUniquePtr<FToolsetRegistry> Registry = MakeUnique<FToolsetRegistry>();
397 Объявляет — TSharedPtr<FToolset> ValidToolsetHandler = MakeShared<FFakeToolset>(TEXT("Fake"));
398 Операция — (void)TestTrue( TEXT("RegisterToolsetHandler_Valid"), Registry->RegisterToolset(ValidToolsetHandler))
403 Вызывает Registry->ExecuteTool(TEXT("Fake.SomeNonexistantTool"), FString()) .Next([this](TValueOrError<FString, FString> Result) { (void)TestTrue(TEXT("NonexistantToolset_HasError"), Result.HasError()); (void)TestEqual( TEXT("ExecuteTool_InvalidTool_Message"), *Result.GetError(), TEXT("Tool not found")); }) .Wait()
414 Возвращает true
```

<a id="sym-333078"></a>

## UE::ToolsetRegistry::FToolsetRegistryTestExecuteToolNonexistantTool::RunTest::__anon242353170302

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetRegistryTest.cpp, строка 405 · function

```
UE::ToolsetRegistry::FToolsetRegistryTestExecuteToolNonexistantTool::RunTest::__anon242353170302(TValueOrError<FString, FString> Result)
```

Лямбда AST · строки 405–411

```
404 Захват лямбды — [this]
406 Операция — (void)TestTrue(TEXT("NonexistantToolset_HasError"), Result.HasError())
407 Операция — (void)TestEqual( TEXT("ExecuteTool_InvalidTool_Message"), *Result.GetError(), TEXT("Tool not found"))
```

<a id="sym-333079"></a>

## UE::ToolsetRegistry::FToolsetRegistryTestExecuteToolNonexistantToolset::RunTest

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetRegistryTest.cpp, строка 422 · function

```
bool UE::ToolsetRegistry::FToolsetRegistryTestExecuteToolNonexistantToolset::RunTest(const FString & UnusedParameters)
```

AST · строки 422–447

```
425 Объявляет — TUniquePtr<FToolsetRegistry> Registry = MakeUnique<FToolsetRegistry>();
428 Объявляет — TSharedPtr<FToolset> ValidToolsetHandler = MakeShared<FFakeToolset>(TEXT("Fake"));
429 Операция — (void)TestTrue( TEXT("RegisterToolsetHandler_Valid"), Registry->RegisterToolset(ValidToolsetHandler))
434 Вызывает AddExpectedError(TEXT("Toolset 'InvalidTool' not found"))
435 Вызывает Registry->ExecuteTool(TEXT("InvalidTool.SolveHaltingProblem"), FString()) .Next([this](TValueOrError<FString, FString> Result) { (void)TestTrue(TEXT("ExecuteTool_InvalidToolset_HasError"), Result.HasError()); (void)TestEqual( TEXT("ExecuteTool_InvalidToolset_Message"), *Result.GetError(), TEXT("Toolset 'InvalidTool' not found")); }) .Wait()
446 Возвращает true
```

<a id="sym-333080"></a>

## UE::ToolsetRegistry::FToolsetRegistryTestExecuteToolNonexistantToolset::RunTest::__anon242353170402

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetRegistryTest.cpp, строка 437 · function

```
UE::ToolsetRegistry::FToolsetRegistryTestExecuteToolNonexistantToolset::RunTest::__anon242353170402(TValueOrError<FString, FString> Result)
```

Лямбда AST · строки 437–443

```
436 Захват лямбды — [this]
438 Операция — (void)TestTrue(TEXT("ExecuteTool_InvalidToolset_HasError"), Result.HasError())
439 Операция — (void)TestEqual( TEXT("ExecuteTool_InvalidToolset_Message"), *Result.GetError(), TEXT("Toolset 'InvalidTool' not found"))
```

<a id="sym-333081"></a>

## UE::ToolsetRegistry::FToolsetRegistryTestExecuteToolBadToolnameFormat::RunTest

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetRegistryTest.cpp, строка 454 · function

```
bool UE::ToolsetRegistry::FToolsetRegistryTestExecuteToolBadToolnameFormat::RunTest(const FString & UnusedParameters)
```

AST · строки 454–482

```
457 Объявляет — TUniquePtr<FToolsetRegistry> Registry = MakeUnique<FToolsetRegistry>();
460 Объявляет — TSharedPtr<FToolset> ValidToolsetHandler = MakeShared<FFakeToolset>(TEXT("Fake"));
461 Операция — (void)TestTrue( TEXT("RegisterToolsetHandler_Valid"), Registry->RegisterToolset(ValidToolsetHandler))
466 Вызывает AddExpectedError(TEXT("Invalid tool name format. Expected format: ToolsetName.ToolName.*"), EAutomationExpectedMessageFlags::Contains, 1, true)
468 Вызывает Registry->ExecuteTool(TEXT("ToolCallThatDoesNotHaveADot"), FString()) .Next([this](TValueOrError<FString, FString> Result) { (void)TestTrue( TEXT("ExecuteTool_InvalidToolName_HasError"), Result.HasError()); (void)TestEqual( TEXT("ExecuteTool_InvalidToolName_ResultJson"), *Result.GetError(), TEXT("Invalid tool name format. Expected format: ToolsetName.ToolName")); }) .Wait()
481 Возвращает true
```

<a id="sym-333082"></a>

## UE::ToolsetRegistry::FToolsetRegistryTestExecuteToolBadToolnameFormat::RunTest::__anon242353170502

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetRegistryTest.cpp, строка 470 · function

```
UE::ToolsetRegistry::FToolsetRegistryTestExecuteToolBadToolnameFormat::RunTest::__anon242353170502(TValueOrError<FString, FString> Result)
```

Лямбда AST · строки 470–477

```
469 Захват лямбды — [this]
471 Операция — (void)TestTrue( TEXT("ExecuteTool_InvalidToolName_HasError"), Result.HasError())
473 Операция — (void)TestEqual( TEXT("ExecuteTool_InvalidToolName_ResultJson"), *Result.GetError(), TEXT("Invalid tool name format. Expected format: ToolsetName.ToolName"))
```

<a id="sym-333083"></a>

## UE::ToolsetRegistry::FToolsetRegistryTestGetToolsetJsonSchemasEmpty::RunTest

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetRegistryTest.cpp, строка 488 · function

```
bool UE::ToolsetRegistry::FToolsetRegistryTestGetToolsetJsonSchemasEmpty::RunTest(const FString & UnusedParameters)
```

AST · строки 488–496

```
491 Объявляет — TUniquePtr<FToolsetRegistry> Registry = MakeUnique<FToolsetRegistry>();
493 Объявляет — FString Schemas = Registry->GetToolsetJsonSchemas();
494 Вызывает TestEqual(TEXT("GetToolsetJsonSchemas_Empty"), Schemas, TEXT("[]"))
495 Возвращает true
```

<a id="sym-333084"></a>

## UE::ToolsetRegistry::FToolsetRegistryTestGetToolsetJsonSchemasSingleTool::RunTest

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetRegistryTest.cpp, строка 502 · function

```
bool UE::ToolsetRegistry::FToolsetRegistryTestGetToolsetJsonSchemasSingleTool::RunTest(const FString & UnusedParameters)
```

AST · строки 502–516

```
505 Объявляет — auto Registry = MakeUnique<FToolsetRegistry>();
506 Объявляет — auto ToolsetHandler = MakeShared<FFakeToolset>(TEXT("Fake"));
507 Вызывает TestTrue( TEXT("RegisterToolsetHandler_Valid"), Registry->RegisterToolset(ToolsetHandler))
511 Вызывает TestEqual( TEXT("GetToolsetJsonSchemas_Single_ToolsetName"), Registry->GetToolsetJsonSchemas(), FString(TEXT(R"json([{"name":"Fake","tools":[{"name":"Fake.SomeTool"}]}])json")))
515 Возвращает true
```

<a id="sym-333085"></a>

## UE::ToolsetRegistry::FToolsetRegistryTestGetToolsetJsonSchemasMultipleTools::RunTest

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetRegistryTest.cpp, строка 522 · function

```
bool UE::ToolsetRegistry::FToolsetRegistryTestGetToolsetJsonSchemasMultipleTools::RunTest(const FString & UnusedParameters)
```

AST · строки 522–569

```
525 Объявляет — TUniquePtr<FToolsetRegistry> Registry = MakeUnique<FToolsetRegistry>();
527 Объявляет — auto ToolsetHandler1 = MakeShared<FFakeToolset>(TEXT("Fake"));
528 Операция — (void)TestTrue( TEXT("RegisterToolsetHandler1_Valid"), Registry->RegisterToolset(ToolsetHandler1))
531 Вызывает ToolsetHandler1->AddFakeToolCall( TEXT("AnotherTool"), MakeFulfilledPromise<TValueOrError<FString, FString>>( MakeValue(FFakeToolset::SUCCESSFUL_RESULT)))
535 Объявляет — auto ToolsetHandler2 = MakeShared<FFakeToolset>(TEXT("AnotherFake"));
536 Операция — (void)TestTrue( TEXT("RegisterToolsetHandler2_Valid"), Registry->RegisterToolset(ToolsetHandler2))
539 Вызывает ToolsetHandler2->AddFakeToolCall( TEXT("AnotherTool"), MakeFulfilledPromise<TValueOrError<FString, FString>>( MakeValue(FFakeToolset::SUCCESSFUL_RESULT)))
544 Вызывает TestTrue( TEXT("GetToolsetJsonSchemas_FakeToolset"), Registry->GetToolsetJsonSchemas().Contains( TEXT(R"json({"name":"Fake","tools":)json")))
548 Вызывает TestTrue( TEXT("GetToolsetJsonSchemas_AnotherFakeToolset"), Registry->GetToolsetJsonSchemas().Contains( TEXT(R"json({"name":"AnotherFake","tools":)json")))
552 Вызывает TestTrue( TEXT("GetToolsetJsonSchemas_Fake_SomeTool"), Registry->GetToolsetJsonSchemas().Contains( TEXT(R"json("Fake.SomeTool")json")))
556 Вызывает TestTrue( TEXT("GetToolsetJsonSchemas_Fake_SomeTool"), Registry->GetToolsetJsonSchemas().Contains( TEXT(R"json("Fake.AnotherTool")json")))
560 Вызывает TestTrue( TEXT("GetToolsetJsonSchemas_Fake_SomeTool"), Registry->GetToolsetJsonSchemas().Contains( TEXT(R"json("AnotherFake.SomeTool")json")))
564 Вызывает TestTrue( TEXT("GetToolsetJsonSchemas_Fake_SomeTool"), Registry->GetToolsetJsonSchemas().Contains( TEXT(R"json("AnotherFake.AnotherTool")json")))
568 Возвращает true
```

<a id="sym-333086"></a>

## UE::ToolsetRegistry::FToolsetRegistryTestConverterRegistrationSuccess::RunTest

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetRegistryTest.cpp, строка 576 · function

```
bool UE::ToolsetRegistry::FToolsetRegistryTestConverterRegistrationSuccess::RunTest(const FString & UnusedParameters)
```

AST · строки 576–588

```
579 Объявляет — TUniquePtr<FToolsetRegistry> Registry = MakeUnique<FToolsetRegistry>();
582 Объявляет — TSharedPtr<FFakeConverter> ValidConverter = MakeShared<FFakeConverter>();
583 Операция — (void)TestTrue( TEXT("RegisterConverter_Valid"), Registry->RegisterConverter(ValidConverter))
587 Возвращает true
```

<a id="sym-333087"></a>

## UE::ToolsetRegistry::FToolsetRegistryTestConverterUnregistrationSuccess::RunTest

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetRegistryTest.cpp, строка 595 · function

```
bool UE::ToolsetRegistry::FToolsetRegistryTestConverterUnregistrationSuccess::RunTest(const FString & UnusedParameters)
```

AST · строки 595–608

```
598 Объявляет — TUniquePtr<FToolsetRegistry> Registry = MakeUnique<FToolsetRegistry>();
599 Объявляет — TSharedPtr<FFakeConverter> ValidConverter = MakeShared<FFakeConverter>();
600 Вызывает Registry->RegisterConverter(ValidConverter)
603 Операция — (void)TestTrue( TEXT("UnregisterConverter_Valid"), Registry->UnregisterConverter(ValidConverter))
607 Возвращает true
```

<a id="sym-333088"></a>

## UE::ToolsetRegistry::FToolsetRegistryTestConverterGetConverterSuccess::RunTest

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetRegistryTest.cpp, строка 615 · function

```
bool UE::ToolsetRegistry::FToolsetRegistryTestConverterGetConverterSuccess::RunTest(const FString & UnusedParameters)
```

AST · строки 615–632

```
618 Объявляет — TUniquePtr<FToolsetRegistry> Registry = MakeUnique<FToolsetRegistry>();
621 Объявляет — TSharedPtr<FToolsetJsonConverter> ValidConverter = MakeShared<FFakeConverter>();
622 Вызывает Registry->RegisterConverter(ValidConverter)
624 Объявляет — UStruct* Struct = FFakeConverterTest::StaticStruct();
625 Объявляет — FProperty* Prop = Struct->FindPropertyByName("TestFloat");
627 Операция — (void)TestEqual( TEXT("GetConverter_Success"), Registry->GetConverterForProperty(Prop), ValidConverter)
631 Возвращает true
```

<a id="sym-333089"></a>

## UE::ToolsetRegistry::FToolsetRegistryTestConverterGetConverterFailure::RunTest

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetRegistryTest.cpp, строка 639 · function

```
bool UE::ToolsetRegistry::FToolsetRegistryTestConverterGetConverterFailure::RunTest(const FString & UnusedParameters)
```

AST · строки 639–656

```
642 Объявляет — TUniquePtr<FToolsetRegistry> Registry = MakeUnique<FToolsetRegistry>();
645 Объявляет — TSharedPtr<FToolsetJsonConverter> ValidConverter = MakeShared<FFakeConverter>();
646 Вызывает Registry->RegisterConverter(ValidConverter)
648 Объявляет — UStruct* Struct = FFakeConverterTest::StaticStruct();
649 Объявляет — FProperty* Prop = Struct->FindPropertyByName("TestString");
651 Операция — (void)TestEqual( TEXT("GetConverter_Failed"), Registry->GetConverterForProperty(Prop), TSharedPtr<FToolsetJsonConverter>())
655 Возвращает true
```

<a id="sym-333090"></a>

## UE::ToolsetRegistry::ExpectToolSucceeds

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetRegistryTest.cpp, строка 666 · function

```
void UE::ToolsetRegistry::ExpectToolSucceeds(const FString & FullToolName)
```

AST · строки 666–674

```
668 Вызывает Registry->ExecuteTool(FullToolName, FString()) .Next([this, FullToolName](TValueOrError<FString, FString> Result) { TestTrue(FString::Printf(TEXT("%s HasValue"), *FullToolName), Result.HasValue()); }) .Wait()
```

<a id="sym-333091"></a>

## UE::ToolsetRegistry::ExpectToolSucceeds::__anon242353170602

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetRegistryTest.cpp, строка 670 · function

```
UE::ToolsetRegistry::ExpectToolSucceeds::__anon242353170602(TValueOrError<FString, FString> Result)
```

Лямбда AST · строки 670–672

```
669 Захват лямбды — [this, FullToolName]
671 Вызывает TestTrue(FString::Printf(TEXT("%s HasValue"), *FullToolName), Result.HasValue())
```

<a id="sym-333092"></a>

## UE::ToolsetRegistry::ExpectToolFails

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetRegistryTest.cpp, строка 676 · function

```
void UE::ToolsetRegistry::ExpectToolFails(const FString & FullToolName)
```

AST · строки 676–684

```
678 Вызывает Registry->ExecuteTool(FullToolName, FString()) .Next([this, FullToolName](TValueOrError<FString, FString> Result) { TestTrue(FString::Printf(TEXT("%s HasError"), *FullToolName), Result.HasError()); }) .Wait()
```

<a id="sym-333093"></a>

## UE::ToolsetRegistry::ExpectToolFails::__anon242353170702

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetRegistryTest.cpp, строка 680 · function

```
UE::ToolsetRegistry::ExpectToolFails::__anon242353170702(TValueOrError<FString, FString> Result)
```

Лямбда AST · строки 680–682

```
679 Захват лямбды — [this, FullToolName]
681 Вызывает TestTrue(FString::Printf(TEXT("%s HasError"), *FullToolName), Result.HasError())
```

<a id="sym-333094"></a>

## UE::ToolsetRegistry::END_DEFINE_SPEC

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetRegistryTest.cpp, строка 685 · function

```
UE::ToolsetRegistry::END_DEFINE_SPEC(FToolsetRegistryFilterSpec)
```

Границы Ctags · строки 685–834

```
689 Вызывает BeforeEach([this]() { Registry = MakeUnique<FToolsetRegistry>(); Fake = MakeShared<FFakeToolset>(TEXT("Fake")); Other = MakeShared<FFakeToolset>(TEXT("Other")); Registry->RegisterToolset(Fake); Registry->RegisterToolset(Other); })
698 Вызывает Describe("BlockList", [this]() { for (const FString& Pattern : TArray<FString>{TEXT("Fake"), TEXT("/^Fake$/")}) { Describe(Pattern, [this, Pattern]() { BeforeEach([this, Pattern]() { Registry->AddBlockedName(Pattern); }); It("GetBlockedNames contains the blocked pattern", [this, Pattern]() { const TArray<FString>& BlockedNames = Registry->GetBlockedNames(); TestTrue( FString::Printf(TEXT("GetBlockedNames (%s) contains %s"), *FString::Join(BlockedNames, TEXT(", ")), *Pattern), BlockedNames.Contains(Pattern)); }); Describe("Remove", [this, Pattern]() { BeforeEach([this, Pattern]() { Registry->RemoveBlockedName(Pattern); }); It("GetBlockedNames no longer contains the removed pattern", [this, Pattern]() { TestFalse( FString::Printf(TEXT("GetBlockedNames_NotContains_%s"), *Pattern), Registry->GetBlockedNames().Contains(Pattern)); }); It("Find works again after block is removed", [this]() { TestTrue(TEXT("Find_Unblocked"), Registry->Find(TEXT("Fake")).IsValid()); }); }); }); } })
742 Вызывает Describe("BlockList - per tool", [this]() { BeforeEach([this]() { Fake->AddFakeToolCall( TEXT("OtherTool"), MakeFulfilledPromise<TValueOrError<FString, FString>>( MakeValue(FFakeToolset::SUCCESSFUL_RESULT))); Registry->AddBlockedName(TEXT("Fake.SomeTool")); }); It("Find still works when only a tool is blocked", [this]() { TestTrue(TEXT("Find_ToolBlocked_Valid"), Registry->Find(TEXT("Fake")).IsValid()); }); It("ExecuteTool returns error for blocked tool and succeeds for unblocked tool", [this]() { ExpectToolFails(TEXT("Fake.SomeTool")); ExpectToolSucceeds(TEXT("Fake.OtherTool")); }); })
765 Вызывает Describe("AllowList - per tool", [this]() { BeforeEach([this]() { Fake->AddFakeToolCall( TEXT("OtherTool"), MakeFulfilledPromise<TValueOrError<FString, FString>>( MakeValue(FFakeToolset::SUCCESSFUL_RESULT))); Registry->AddAllowedName(TEXT("/^Fake$/")); Registry->AddAllowedName(TEXT("Fake.SomeTool")); }); It("Find still works when only a tool is allowed", [this]() { TestTrue(TEXT("Find_ToolAllowed_Valid"), Registry->Find(TEXT("Fake")).IsValid()); }); It("ExecuteTool succeeds for allowed tool and returns error for non-allowed tool", [this]() { ExpectToolSucceeds(TEXT("Fake.SomeTool")); ExpectToolFails(TEXT("Fake.OtherTool")); }); })
790 Вызывает Describe("AllowList", [this]() { for (const FString& Pattern : TArray<FString>{TEXT("Fake"), TEXT("/^Fake$/")}) { Describe(Pattern, [this, Pattern]() { BeforeEach([this, Pattern]() { Registry->AddAllowedName(Pattern); }); It("GetAllowedNames contains the allowed pattern", [this, Pattern]() { const TArray<FString>& AllowedNames = Registry->GetAllowedNames(); TestTrue( FString::Printf(TEXT("GetAllowedNames (%s) contains %s"), *FString::Join(AllowedNames, TEXT(", ")), *Pattern), AllowedNames.Contains(Pattern)); }); Describe("Remove", [this, Pattern]() { BeforeEach([this, Pattern]() { Registry->RemoveAllowedName(Pattern); }); It("GetAllowedNames no longer contains the removed pattern", [this, Pattern]() { TestFalse( FString::Printf(TEXT("GetAllowedNames_NotContains_%s"), *Pattern), Registry->GetAllowedNames().Contains(Pattern)); }); It("All toolsets re-enabled when allow list is cleared", [this]() { TestTrue(TEXT("Find_Fake_Reenabled"), Registry->Find(TEXT("Fake")).IsValid()); TestTrue(TEXT("Find_Other_Reenabled"), Registry->Find(TEXT("Other")).IsValid()); }); }); }); } })
```

<a id="sym-333095"></a>

## UE::ToolsetRegistry::END_DEFINE_SPEC::__anon242353170802

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetRegistryTest.cpp, строка 690 · function

```
UE::ToolsetRegistry::END_DEFINE_SPEC::__anon242353170802()
```

Лямбда AST · строки 690–696

```
689 Захват лямбды — [this]
691 Записывает в Registry значение MakeUnique<FToolsetRegistry>()
692 Записывает в Fake значение MakeShared<FFakeToolset>(TEXT("Fake"))
693 Записывает в Other значение MakeShared<FFakeToolset>(TEXT("Other"))
694 Вызывает Registry->RegisterToolset(Fake)
695 Вызывает Registry->RegisterToolset(Other)
```

<a id="sym-333096"></a>

## UE::ToolsetRegistry::END_DEFINE_SPEC::__anon242353170902

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetRegistryTest.cpp, строка 699 · function

```
UE::ToolsetRegistry::END_DEFINE_SPEC::__anon242353170902()
```

Лямбда AST · строки 699–740

```
698 Захват лямбды — [this]
700 Перебор — for (const FString& Pattern : TArray<FString>{TEXT("Fake"), TEXT("/^Fake$/")})
702   Вызывает Describe(Pattern, [this, Pattern]() { BeforeEach([this, Pattern]() { Registry->AddBlockedName(Pattern); }); It("GetBlockedNames contains the blocked pattern", [this, Pattern]() { const TArray<FString>& BlockedNames = Registry->GetBlockedNames(); TestTrue( FString::Printf(TEXT("GetBlockedNames (%s) contains %s"), *FString::Join(BlockedNames, TEXT(", ")), *Pattern), BlockedNames.Contains(Pattern)); }); Describe("Remove", [this, Pattern]() { BeforeEach([this, Pattern]() { Registry->RemoveBlockedName(Pattern); }); It("GetBlockedNames no longer contains the removed pattern", [this, Pattern]() { TestFalse( FString::Printf(TEXT("GetBlockedNames_NotContains_%s"), *Pattern), Registry->GetBlockedNames().Contains(Pattern)); }); It("Find works again after block is removed", [this]() { TestTrue(TEXT("Find_Unblocked"), Registry->Find(TEXT("Fake")).IsValid()); }); }); })
```

<a id="sym-333097"></a>

## UE::ToolsetRegistry::END_DEFINE_SPEC::__anon242353170902::__anon242353170a02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetRegistryTest.cpp, строка 703 · function

```
UE::ToolsetRegistry::END_DEFINE_SPEC::__anon242353170902::__anon242353170a02()
```

Лямбда AST · строки 703–738

```
702 Захват лямбды — [this, Pattern]
704 Вызывает BeforeEach([this, Pattern]() { Registry->AddBlockedName(Pattern); })
709 Вызывает It("GetBlockedNames contains the blocked pattern", [this, Pattern]() { const TArray<FString>& BlockedNames = Registry->GetBlockedNames(); TestTrue( FString::Printf(TEXT("GetBlockedNames (%s) contains %s"), *FString::Join(BlockedNames, TEXT(", ")), *Pattern), BlockedNames.Contains(Pattern)); })
718 Вызывает Describe("Remove", [this, Pattern]() { BeforeEach([this, Pattern]() { Registry->RemoveBlockedName(Pattern); }); It("GetBlockedNames no longer contains the removed pattern", [this, Pattern]() { TestFalse( FString::Printf(TEXT("GetBlockedNames_NotContains_%s"), *Pattern), Registry->GetBlockedNames().Contains(Pattern)); }); It("Find works again after block is removed", [this]() { TestTrue(TEXT("Find_Unblocked"), Registry->Find(TEXT("Fake")).IsValid()); }); })
```

<a id="sym-333098"></a>

## UE::ToolsetRegistry::END_DEFINE_SPEC::__anon242353170902::__anon242353170a02::__anon242353170b02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetRegistryTest.cpp, строка 705 · function

```
UE::ToolsetRegistry::END_DEFINE_SPEC::__anon242353170902::__anon242353170a02::__anon242353170b02()
```

Лямбда AST · строки 705–707

```
704 Захват лямбды — [this, Pattern]
706 Вызывает Registry->AddBlockedName(Pattern)
```

<a id="sym-333099"></a>

## UE::ToolsetRegistry::END_DEFINE_SPEC::__anon242353170902::__anon242353170a02::__anon242353170c02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetRegistryTest.cpp, строка 710 · function

```
UE::ToolsetRegistry::END_DEFINE_SPEC::__anon242353170902::__anon242353170a02::__anon242353170c02()
```

Лямбда AST · строки 710–716

```
709 Захват лямбды — [this, Pattern]
711 Объявляет — const TArray<FString>& BlockedNames = Registry->GetBlockedNames();
712 Вызывает TestTrue( FString::Printf(TEXT("GetBlockedNames (%s) contains %s"), *FString::Join(BlockedNames, TEXT(", ")), *Pattern), BlockedNames.Contains(Pattern))
```

<a id="sym-333100"></a>

## UE::ToolsetRegistry::END_DEFINE_SPEC::__anon242353170902::__anon242353170a02::__anon242353170d02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetRegistryTest.cpp, строка 719 · function

```
UE::ToolsetRegistry::END_DEFINE_SPEC::__anon242353170902::__anon242353170a02::__anon242353170d02()
```

Лямбда AST · строки 719–737

```
718 Захват лямбды — [this, Pattern]
720 Вызывает BeforeEach([this, Pattern]() { Registry->RemoveBlockedName(Pattern); })
725 Вызывает It("GetBlockedNames no longer contains the removed pattern", [this, Pattern]() { TestFalse( FString::Printf(TEXT("GetBlockedNames_NotContains_%s"), *Pattern), Registry->GetBlockedNames().Contains(Pattern)); })
733 Вызывает It("Find works again after block is removed", [this]() { TestTrue(TEXT("Find_Unblocked"), Registry->Find(TEXT("Fake")).IsValid()); })
```

<a id="sym-333101"></a>

## UE::ToolsetRegistry::END_DEFINE_SPEC::__anon242353170902::__anon242353170a02::__anon242353170d02::__anon242353170e02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetRegistryTest.cpp, строка 721 · function

```
UE::ToolsetRegistry::END_DEFINE_SPEC::__anon242353170902::__anon242353170a02::__anon242353170d02::__anon242353170e02()
```

Лямбда AST · строки 721–723

```
720 Захват лямбды — [this, Pattern]
722 Вызывает Registry->RemoveBlockedName(Pattern)
```

<a id="sym-333102"></a>

## UE::ToolsetRegistry::END_DEFINE_SPEC::__anon242353170902::__anon242353170a02::__anon242353170d02::__anon242353170f02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetRegistryTest.cpp, строка 727 · function

```
UE::ToolsetRegistry::END_DEFINE_SPEC::__anon242353170902::__anon242353170a02::__anon242353170d02::__anon242353170f02()
```

Лямбда AST · строки 727–731

```
726 Захват лямбды — [this, Pattern]
728 Вызывает TestFalse( FString::Printf(TEXT("GetBlockedNames_NotContains_%s"), *Pattern), Registry->GetBlockedNames().Contains(Pattern))
```

<a id="sym-333103"></a>

## UE::ToolsetRegistry::END_DEFINE_SPEC::__anon242353170902::__anon242353170a02::__anon242353170d02::__anon242353171002

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetRegistryTest.cpp, строка 734 · function

```
UE::ToolsetRegistry::END_DEFINE_SPEC::__anon242353170902::__anon242353170a02::__anon242353170d02::__anon242353171002()
```

Лямбда AST · строки 734–736

```
733 Захват лямбды — [this]
735 Вызывает TestTrue(TEXT("Find_Unblocked"), Registry->Find(TEXT("Fake")).IsValid())
```

<a id="sym-333104"></a>

## UE::ToolsetRegistry::END_DEFINE_SPEC::__anon242353171102

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetRegistryTest.cpp, строка 743 · function

```
UE::ToolsetRegistry::END_DEFINE_SPEC::__anon242353171102()
```

Лямбда AST · строки 743–763

```
742 Захват лямбды — [this]
744 Вызывает BeforeEach([this]() { Fake->AddFakeToolCall( TEXT("OtherTool"), MakeFulfilledPromise<TValueOrError<FString, FString>>( MakeValue(FFakeToolset::SUCCESSFUL_RESULT))); Registry->AddBlockedName(TEXT("Fake.SomeTool")); })
753 Вызывает It("Find still works when only a tool is blocked", [this]() { TestTrue(TEXT("Find_ToolBlocked_Valid"), Registry->Find(TEXT("Fake")).IsValid()); })
758 Вызывает It("ExecuteTool returns error for blocked tool and succeeds for unblocked tool", [this]() { ExpectToolFails(TEXT("Fake.SomeTool")); ExpectToolSucceeds(TEXT("Fake.OtherTool")); })
```

<a id="sym-333105"></a>

## UE::ToolsetRegistry::END_DEFINE_SPEC::__anon242353171102::__anon242353171202

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetRegistryTest.cpp, строка 745 · function

```
UE::ToolsetRegistry::END_DEFINE_SPEC::__anon242353171102::__anon242353171202()
```

Лямбда AST · строки 745–751

```
744 Захват лямбды — [this]
746 Вызывает Fake->AddFakeToolCall( TEXT("OtherTool"), MakeFulfilledPromise<TValueOrError<FString, FString>>( MakeValue(FFakeToolset::SUCCESSFUL_RESULT)))
750 Вызывает Registry->AddBlockedName(TEXT("Fake.SomeTool"))
```

<a id="sym-333106"></a>

## UE::ToolsetRegistry::END_DEFINE_SPEC::__anon242353171102::__anon242353171302

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetRegistryTest.cpp, строка 754 · function

```
UE::ToolsetRegistry::END_DEFINE_SPEC::__anon242353171102::__anon242353171302()
```

Лямбда AST · строки 754–756

```
753 Захват лямбды — [this]
755 Вызывает TestTrue(TEXT("Find_ToolBlocked_Valid"), Registry->Find(TEXT("Fake")).IsValid())
```

<a id="sym-333107"></a>

## UE::ToolsetRegistry::END_DEFINE_SPEC::__anon242353171102::__anon242353171402

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetRegistryTest.cpp, строка 759 · function

```
UE::ToolsetRegistry::END_DEFINE_SPEC::__anon242353171102::__anon242353171402()
```

Лямбда AST · строки 759–762

```
758 Захват лямбды — [this]
760 Вызывает ExpectToolFails(TEXT("Fake.SomeTool"))
761 Вызывает ExpectToolSucceeds(TEXT("Fake.OtherTool"))
```

<a id="sym-333108"></a>

## UE::ToolsetRegistry::END_DEFINE_SPEC::__anon242353171502

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetRegistryTest.cpp, строка 766 · function

```
UE::ToolsetRegistry::END_DEFINE_SPEC::__anon242353171502()
```

Лямбда AST · строки 766–788

```
765 Захват лямбды — [this]
767 Вызывает BeforeEach([this]() { Fake->AddFakeToolCall( TEXT("OtherTool"), MakeFulfilledPromise<TValueOrError<FString, FString>>( MakeValue(FFakeToolset::SUCCESSFUL_RESULT))); Registry->AddAllowedName(TEXT("/^Fake$/")); Registry->AddAllowedName(TEXT("Fake.SomeTool")); })
777 Вызывает It("Find still works when only a tool is allowed", [this]() { TestTrue(TEXT("Find_ToolAllowed_Valid"), Registry->Find(TEXT("Fake")).IsValid()); })
782 Вызывает It("ExecuteTool succeeds for allowed tool and returns error for non-allowed tool", [this]() { ExpectToolSucceeds(TEXT("Fake.SomeTool")); ExpectToolFails(TEXT("Fake.OtherTool")); })
```

<a id="sym-333109"></a>

## UE::ToolsetRegistry::END_DEFINE_SPEC::__anon242353171502::__anon242353171602

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetRegistryTest.cpp, строка 768 · function

```
UE::ToolsetRegistry::END_DEFINE_SPEC::__anon242353171502::__anon242353171602()
```

Лямбда AST · строки 768–775

```
767 Захват лямбды — [this]
769 Вызывает Fake->AddFakeToolCall( TEXT("OtherTool"), MakeFulfilledPromise<TValueOrError<FString, FString>>( MakeValue(FFakeToolset::SUCCESSFUL_RESULT)))
773 Вызывает Registry->AddAllowedName(TEXT("/^Fake$/"))
774 Вызывает Registry->AddAllowedName(TEXT("Fake.SomeTool"))
```

<a id="sym-333110"></a>

## UE::ToolsetRegistry::END_DEFINE_SPEC::__anon242353171502::__anon242353171702

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetRegistryTest.cpp, строка 778 · function

```
UE::ToolsetRegistry::END_DEFINE_SPEC::__anon242353171502::__anon242353171702()
```

Лямбда AST · строки 778–780

```
777 Захват лямбды — [this]
779 Вызывает TestTrue(TEXT("Find_ToolAllowed_Valid"), Registry->Find(TEXT("Fake")).IsValid())
```

<a id="sym-333111"></a>

## UE::ToolsetRegistry::END_DEFINE_SPEC::__anon242353171502::__anon242353171802

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetRegistryTest.cpp, строка 784 · function

```
UE::ToolsetRegistry::END_DEFINE_SPEC::__anon242353171502::__anon242353171802()
```

Лямбда AST · строки 784–787

```
783 Захват лямбды — [this]
785 Вызывает ExpectToolSucceeds(TEXT("Fake.SomeTool"))
786 Вызывает ExpectToolFails(TEXT("Fake.OtherTool"))
```

<a id="sym-333112"></a>

## UE::ToolsetRegistry::END_DEFINE_SPEC::__anon242353171902

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetRegistryTest.cpp, строка 791 · function

```
UE::ToolsetRegistry::END_DEFINE_SPEC::__anon242353171902()
```

Лямбда AST · строки 791–833

```
790 Захват лямбды — [this]
792 Перебор — for (const FString& Pattern : TArray<FString>{TEXT("Fake"), TEXT("/^Fake$/")})
794   Вызывает Describe(Pattern, [this, Pattern]() { BeforeEach([this, Pattern]() { Registry->AddAllowedName(Pattern); }); It("GetAllowedNames contains the allowed pattern", [this, Pattern]() { const TArray<FString>& AllowedNames = Registry->GetAllowedNames(); TestTrue( FString::Printf(TEXT("GetAllowedNames (%s) contains %s"), *FString::Join(AllowedNames, TEXT(", ")), *Pattern), AllowedNames.Contains(Pattern)); }); Describe("Remove", [this, Pattern]() { BeforeEach([this, Pattern]() { Registry->RemoveAllowedName(Pattern); }); It("GetAllowedNames no longer contains the removed pattern", [this, Pattern]() { TestFalse( FString::Printf(TEXT("GetAllowedNames_NotContains_%s"), *Pattern), Registry->GetAllowedNames().Contains(Pattern)); }); It("All toolsets re-enabled when allow list is cleared", [this]() { TestTrue(TEXT("Find_Fake_Reenabled"), Registry->Find(TEXT("Fake")).IsValid()); TestTrue(TEXT("Find_Other_Reenabled"), Registry->Find(TEXT("Other")).IsValid()); }); }); })
```

<a id="sym-333113"></a>

## UE::ToolsetRegistry::END_DEFINE_SPEC::__anon242353171902::__anon242353171a02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetRegistryTest.cpp, строка 795 · function

```
UE::ToolsetRegistry::END_DEFINE_SPEC::__anon242353171902::__anon242353171a02()
```

Лямбда AST · строки 795–831

```
794 Захват лямбды — [this, Pattern]
796 Вызывает BeforeEach([this, Pattern]() { Registry->AddAllowedName(Pattern); })
801 Вызывает It("GetAllowedNames contains the allowed pattern", [this, Pattern]() { const TArray<FString>& AllowedNames = Registry->GetAllowedNames(); TestTrue( FString::Printf(TEXT("GetAllowedNames (%s) contains %s"), *FString::Join(AllowedNames, TEXT(", ")), *Pattern), AllowedNames.Contains(Pattern)); })
810 Вызывает Describe("Remove", [this, Pattern]() { BeforeEach([this, Pattern]() { Registry->RemoveAllowedName(Pattern); }); It("GetAllowedNames no longer contains the removed pattern", [this, Pattern]() { TestFalse( FString::Printf(TEXT("GetAllowedNames_NotContains_%s"), *Pattern), Registry->GetAllowedNames().Contains(Pattern)); }); It("All toolsets re-enabled when allow list is cleared", [this]() { TestTrue(TEXT("Find_Fake_Reenabled"), Registry->Find(TEXT("Fake")).IsValid()); TestTrue(TEXT("Find_Other_Reenabled"), Registry->Find(TEXT("Other")).IsValid()); }); })
```

<a id="sym-333114"></a>

## UE::ToolsetRegistry::END_DEFINE_SPEC::__anon242353171902::__anon242353171a02::__anon242353171b02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetRegistryTest.cpp, строка 797 · function

```
UE::ToolsetRegistry::END_DEFINE_SPEC::__anon242353171902::__anon242353171a02::__anon242353171b02()
```

Лямбда AST · строки 797–799

```
796 Захват лямбды — [this, Pattern]
798 Вызывает Registry->AddAllowedName(Pattern)
```

<a id="sym-333115"></a>

## UE::ToolsetRegistry::END_DEFINE_SPEC::__anon242353171902::__anon242353171a02::__anon242353171c02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetRegistryTest.cpp, строка 802 · function

```
UE::ToolsetRegistry::END_DEFINE_SPEC::__anon242353171902::__anon242353171a02::__anon242353171c02()
```

Лямбда AST · строки 802–808

```
801 Захват лямбды — [this, Pattern]
803 Объявляет — const TArray<FString>& AllowedNames = Registry->GetAllowedNames();
804 Вызывает TestTrue( FString::Printf(TEXT("GetAllowedNames (%s) contains %s"), *FString::Join(AllowedNames, TEXT(", ")), *Pattern), AllowedNames.Contains(Pattern))
```

<a id="sym-333116"></a>

## UE::ToolsetRegistry::END_DEFINE_SPEC::__anon242353171902::__anon242353171a02::__anon242353171d02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetRegistryTest.cpp, строка 811 · function

```
UE::ToolsetRegistry::END_DEFINE_SPEC::__anon242353171902::__anon242353171a02::__anon242353171d02()
```

Лямбда AST · строки 811–830

```
810 Захват лямбды — [this, Pattern]
812 Вызывает BeforeEach([this, Pattern]() { Registry->RemoveAllowedName(Pattern); })
817 Вызывает It("GetAllowedNames no longer contains the removed pattern", [this, Pattern]() { TestFalse( FString::Printf(TEXT("GetAllowedNames_NotContains_%s"), *Pattern), Registry->GetAllowedNames().Contains(Pattern)); })
825 Вызывает It("All toolsets re-enabled when allow list is cleared", [this]() { TestTrue(TEXT("Find_Fake_Reenabled"), Registry->Find(TEXT("Fake")).IsValid()); TestTrue(TEXT("Find_Other_Reenabled"), Registry->Find(TEXT("Other")).IsValid()); })
```

<a id="sym-333117"></a>

## UE::ToolsetRegistry::END_DEFINE_SPEC::__anon242353171902::__anon242353171a02::__anon242353171d02::__anon242353171e02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetRegistryTest.cpp, строка 813 · function

```
UE::ToolsetRegistry::END_DEFINE_SPEC::__anon242353171902::__anon242353171a02::__anon242353171d02::__anon242353171e02()
```

Лямбда AST · строки 813–815

```
812 Захват лямбды — [this, Pattern]
814 Вызывает Registry->RemoveAllowedName(Pattern)
```

<a id="sym-333118"></a>

## UE::ToolsetRegistry::END_DEFINE_SPEC::__anon242353171902::__anon242353171a02::__anon242353171d02::__anon242353171f02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetRegistryTest.cpp, строка 819 · function

```
UE::ToolsetRegistry::END_DEFINE_SPEC::__anon242353171902::__anon242353171a02::__anon242353171d02::__anon242353171f02()
```

Лямбда AST · строки 819–823

```
818 Захват лямбды — [this, Pattern]
820 Вызывает TestFalse( FString::Printf(TEXT("GetAllowedNames_NotContains_%s"), *Pattern), Registry->GetAllowedNames().Contains(Pattern))
```

<a id="sym-333119"></a>

## UE::ToolsetRegistry::END_DEFINE_SPEC::__anon242353171902::__anon242353171a02::__anon242353171d02::__anon242353172002

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetRegistryTest.cpp, строка 826 · function

```
UE::ToolsetRegistry::END_DEFINE_SPEC::__anon242353171902::__anon242353171a02::__anon242353171d02::__anon242353172002()
```

Лямбда AST · строки 826–829

```
825 Захват лямбды — [this]
827 Вызывает TestTrue(TEXT("Find_Fake_Reenabled"), Registry->Find(TEXT("Fake")).IsValid())
828 Вызывает TestTrue(TEXT("Find_Other_Reenabled"), Registry->Find(TEXT("Other")).IsValid())
```

<a id="sym-333120"></a>

## UE::ToolsetRegistry::END_DEFINE_SPEC

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetRegistryTest.cpp, строка 841 · function

```
UE::ToolsetRegistry::END_DEFINE_SPEC(FToolsetRegistryOnToolsetRegisteredCallbackSpec)
```

Границы Ctags · строки 841–887

```
845 Вызывает BeforeEach([this]() { Registry = MakeUnique<FToolsetRegistry>(); })
850 Вызывает AfterEach([this]() { Registry.Reset(); })
855 Вызывает Describe("RegisterOnToolsetRegisteredCallback", [this]() { It("calls registered callbacks when a toolset is registered", [this]() { int32 CallCount = 0; auto RaiiHandle = FDelegateHandleRaii::Create( Registry->OnToolsetRegistered(), Registry->OnToolsetRegistered().AddLambda([&]() { ++CallCount; })); TestEqual(TEXT("CallCount_Initial"), CallCount, 0); (void)Registry->RegisterToolset(MakeShared<FFakeToolset>(TEXT("Fake"))); TestEqual(TEXT("CallCount_AfterRegisterToolset"), CallCount, 1); }); It("calls registered callbacks when a toolset is unregistered", [this]() { int32 CallCount = 0; auto RaiiHandle = FDelegateHandleRaii::Create( Registry->OnToolsetRegistered(), Registry->OnToolsetRegistered().AddLambda([&]() { ++CallCount; })); TSharedPtr<FToolset> Toolset = MakeShared<FFakeToolset>(TEXT("Fake")); (void)Registry->RegisterToolset(Toolset); TestEqual(TEXT("CallCount_AfterRegisterToolset"), CallCount, 1); (void)Registry->UnregisterToolset(Toolset); TestEqual(TEXT("CallCount_AfterUnregisterToolset"), CallCount, 2); }); })
```

<a id="sym-333121"></a>

## UE::ToolsetRegistry::END_DEFINE_SPEC::__anon242353172102

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetRegistryTest.cpp, строка 846 · function

```
UE::ToolsetRegistry::END_DEFINE_SPEC::__anon242353172102()
```

Лямбда AST · строки 846–848

```
845 Захват лямбды — [this]
847 Записывает в Registry значение MakeUnique<FToolsetRegistry>()
```

<a id="sym-333122"></a>

## UE::ToolsetRegistry::END_DEFINE_SPEC::__anon242353172202

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetRegistryTest.cpp, строка 851 · function

```
UE::ToolsetRegistry::END_DEFINE_SPEC::__anon242353172202()
```

Лямбда AST · строки 851–853

```
850 Захват лямбды — [this]
852 Вызывает Registry.Reset()
```

<a id="sym-333123"></a>

## UE::ToolsetRegistry::END_DEFINE_SPEC::__anon242353172302

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetRegistryTest.cpp, строка 856 · function

```
UE::ToolsetRegistry::END_DEFINE_SPEC::__anon242353172302()
```

Лямбда AST · строки 856–886

```
855 Захват лямбды — [this]
857 Вызывает It("calls registered callbacks when a toolset is registered", [this]() { int32 CallCount = 0; auto RaiiHandle = FDelegateHandleRaii::Create( Registry->OnToolsetRegistered(), Registry->OnToolsetRegistered().AddLambda([&]() { ++CallCount; })); TestEqual(TEXT("CallCount_Initial"), CallCount, 0); (void)Registry->RegisterToolset(MakeShared<FFakeToolset>(TEXT("Fake"))); TestEqual(TEXT("CallCount_AfterRegisterToolset"), CallCount, 1); })
871 Вызывает It("calls registered callbacks when a toolset is unregistered", [this]() { int32 CallCount = 0; auto RaiiHandle = FDelegateHandleRaii::Create( Registry->OnToolsetRegistered(), Registry->OnToolsetRegistered().AddLambda([&]() { ++CallCount; })); TSharedPtr<FToolset> Toolset = MakeShared<FFakeToolset>(TEXT("Fake")); (void)Registry->RegisterToolset(Toolset); TestEqual(TEXT("CallCount_AfterRegisterToolset"), CallCount, 1); (void)Registry->UnregisterToolset(Toolset); TestEqual(TEXT("CallCount_AfterUnregisterToolset"), CallCount, 2); })
```

<a id="sym-333124"></a>

## UE::ToolsetRegistry::END_DEFINE_SPEC::__anon242353172302::__anon242353172402

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetRegistryTest.cpp, строка 858 · function

```
UE::ToolsetRegistry::END_DEFINE_SPEC::__anon242353172302::__anon242353172402()
```

Лямбда AST · строки 858–869

```
857 Захват лямбды — [this]
859 Объявляет — int32 CallCount = 0;
860 Объявляет — auto RaiiHandle = FDelegateHandleRaii::Create( Registry->OnToolsetRegistered(), Registry->OnToolsetRegistered().AddLambda([&]() { ++CallCount; }));
864 Вызывает TestEqual(TEXT("CallCount_Initial"), CallCount, 0)
866 Операция — (void)Registry->RegisterToolset(MakeShared<FFakeToolset>(TEXT("Fake")))
868 Вызывает TestEqual(TEXT("CallCount_AfterRegisterToolset"), CallCount, 1)
```

<a id="sym-333125"></a>

## UE::ToolsetRegistry::END_DEFINE_SPEC::__anon242353172302::__anon242353172402::__anon242353172502

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetRegistryTest.cpp, строка 862 · function

```
UE::ToolsetRegistry::END_DEFINE_SPEC::__anon242353172302::__anon242353172402::__anon242353172502()
```

Лямбда AST · строки 862–862

```
862 Захват лямбды — [&]
862 Операция — ++CallCount
```

<a id="sym-333126"></a>

## UE::ToolsetRegistry::END_DEFINE_SPEC::__anon242353172302::__anon242353172602

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetRegistryTest.cpp, строка 872 · function

```
UE::ToolsetRegistry::END_DEFINE_SPEC::__anon242353172302::__anon242353172602()
```

Лямбда AST · строки 872–885

```
871 Захват лямбды — [this]
873 Объявляет — int32 CallCount = 0;
874 Объявляет — auto RaiiHandle = FDelegateHandleRaii::Create( Registry->OnToolsetRegistered(), Registry->OnToolsetRegistered().AddLambda([&]() { ++CallCount; }));
878 Объявляет — TSharedPtr<FToolset> Toolset = MakeShared<FFakeToolset>(TEXT("Fake"));
880 Операция — (void)Registry->RegisterToolset(Toolset)
881 Вызывает TestEqual(TEXT("CallCount_AfterRegisterToolset"), CallCount, 1)
883 Операция — (void)Registry->UnregisterToolset(Toolset)
884 Вызывает TestEqual(TEXT("CallCount_AfterUnregisterToolset"), CallCount, 2)
```

<a id="sym-333127"></a>

## UE::ToolsetRegistry::END_DEFINE_SPEC::__anon242353172302::__anon242353172602::__anon242353172702

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetRegistryTest.cpp, строка 876 · function

```
UE::ToolsetRegistry::END_DEFINE_SPEC::__anon242353172302::__anon242353172602::__anon242353172702()
```

Лямбда AST · строки 876–876

```
876 Захват лямбды — [&]
876 Операция — ++CallCount
```

<a id="sym-333128"></a>

## MakeSchemaBuilder

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetRegistryTestSchemaBuilder.cpp, строка 8 · function

```
FJsonDomBuilder::FObject MakeSchemaBuilder(const FString & Name,const FString & Version,const FString & Description)
```

AST · строки 8–16

```
11 Объявляет — FJsonDomBuilder::FObject SchemaBuilder;
12 Вызывает SchemaBuilder.Set(TEXT("name"), Name)
13 Вызывает SchemaBuilder.Set(TEXT("version"), Version)
14 Вызывает SchemaBuilder.Set(TEXT("description"), Description)
15 Возвращает SchemaBuilder
```

<a id="sym-333129"></a>

## AddToolSchema

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetRegistryTestSchemaBuilder.cpp, строка 18 · function

```
FJsonDomBuilder::FArray AddToolSchema(FJsonDomBuilder::FObject & Builder,FJsonDomBuilder::FArray & ToolsArray,FJsonDomBuilder::FObject & ToolEntry)
```

AST · строки 18–25

```
22 Вызывает ToolsArray.Add(ToolEntry)
23 Вызывает Builder.Set(TEXT("tools"), ToolsArray)
24 Возвращает ToolsArray
```

<a id="sym-333130"></a>

## MakeToolSchemaEntry

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetRegistryTestSchemaBuilder.cpp, строка 27 · function

```
FJsonDomBuilder::FObject MakeToolSchemaEntry(const FString & Name,const FString & Description,FJsonDomBuilder::FObject & InputSchema,FJsonDomBuilder::FObject & OutputSchema)
```

AST · строки 27–37

```
31 Объявляет — FJsonDomBuilder::FObject ToolSchema;
32 Вызывает ToolSchema.Set(TEXT("description"), Description)
33 Вызывает ToolSchema.Set(TEXT("name"), Name)
34 Вызывает ToolSchema.Set(TEXT("inputSchema"), InputSchema)
35 Вызывает ToolSchema.Set(TEXT("outputSchema"), OutputSchema)
36 Возвращает ToolSchema
```

<a id="sym-333131"></a>

## MakeSchema

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetRegistryTestSchemaBuilder.cpp, строка 39 · function

```
FJsonDomBuilder::FObject MakeSchema()
```

AST · строки 39–44

```
41 Объявляет — FJsonDomBuilder::FObject Schema;
42 Вызывает Schema.Set(TEXT("type"), TEXT("object"))
43 Возвращает Schema
```

<a id="sym-333132"></a>

## MakeProperty

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetRegistryTestSchemaBuilder.cpp, строка 46 · function

```
FJsonDomBuilder::FObject MakeProperty(const FString & Type,TSharedPtr<FJsonValue> DefaultValue)
```

AST · строки 46–55

```
48 Объявляет — FJsonDomBuilder::FObject PropertyType;
49 Вызывает PropertyType.Set(TEXT("type"), Type)
50 Если (DefaultValue)
52   Вызывает PropertyType.Set(TEXT("default"), DefaultValue)
54 Возвращает PropertyType
```

<a id="sym-333133"></a>

## MakeArrayProperty

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetRegistryTestSchemaBuilder.cpp, строка 57 · function

```
FJsonDomBuilder::FObject MakeArrayProperty(const FString & Type)
```

AST · строки 57–65

```
59 Объявляет — FJsonDomBuilder::FObject PropertyType;
60 Вызывает PropertyType.Set(TEXT("type"), TEXT("array"))
61 Объявляет — FJsonDomBuilder::FObject ItemType;
62 Вызывает ItemType.Set(TEXT("type"), Type)
63 Вызывает PropertyType.Set(TEXT("items"), ItemType)
64 Возвращает PropertyType
```

<a id="sym-333134"></a>

## MakeSetProperty

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetRegistryTestSchemaBuilder.cpp, строка 67 · function

```
FJsonDomBuilder::FObject MakeSetProperty(const FString & Type)
```

AST · строки 67–76

```
69 Объявляет — FJsonDomBuilder::FObject PropertyType;
70 Вызывает PropertyType.Set(TEXT("type"), TEXT("array"))
71 Вызывает PropertyType.Set(TEXT("uniqueItems"), true)
72 Объявляет — FJsonDomBuilder::FObject ItemType;
73 Вызывает ItemType.Set(TEXT("type"), Type)
74 Вызывает PropertyType.Set(TEXT("items"), ItemType)
75 Возвращает PropertyType
```

<a id="sym-333135"></a>

## MakeMapProperty

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetRegistryTestSchemaBuilder.cpp, строка 78 · function

```
FJsonDomBuilder::FObject MakeMapProperty(const FString & Type)
```

AST · строки 78–86

```
80 Объявляет — FJsonDomBuilder::FObject PropertyType;
81 Вызывает PropertyType.Set(TEXT("type"), TEXT("object"))
82 Объявляет — FJsonDomBuilder::FObject ItemType;
83 Вызывает ItemType.Set(TEXT("type"), Type)
84 Вызывает PropertyType.Set(TEXT("additionalProperties"), ItemType)
85 Возвращает PropertyType
```

<a id="sym-333136"></a>

## MakeNamedProperty

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetRegistryTestSchemaBuilder.cpp, строка 88 · function

```
FJsonDomBuilder::FObject MakeNamedProperty(const FString & Name,const FString & Type,TSharedPtr<FJsonValue> DefaultValue)
```

AST · строки 88–95

```
91 Объявляет — FJsonDomBuilder::FObject Property;
92 Объявляет — FJsonDomBuilder::FObject PropertyType = MakeProperty(Type, DefaultValue);
93 Вызывает Property.Set(Name, PropertyType)
94 Возвращает Property
```

<a id="sym-333137"></a>

## AddPropertiesToSchema

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetRegistryTestSchemaBuilder.cpp, строка 97 · function

```
void AddPropertiesToSchema(FJsonDomBuilder::FObject & Schema,FJsonDomBuilder::FObject Properties)
```

AST · строки 97–100

```
99 Вызывает Schema.Set(TEXT("properties"), Properties)
```

<a id="sym-333138"></a>

## AddRequiredListToSchema

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetRegistryTestSchemaBuilder.cpp, строка 102 · function

```
void AddRequiredListToSchema(FJsonDomBuilder::FObject & Schema,const TArray<FString> & RequiredList)
```

AST · строки 102–110

```
104 Объявляет — FJsonDomBuilder::FArray RequiredArray;
105 Перебор — for (FString Item : RequiredList)
107   Вызывает RequiredArray.Add(Item)
109 Вызывает Schema.Set(TEXT("required"), RequiredArray)
```

<a id="sym-333139"></a>

## MakeSchemaBuilder

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetRegistryTestSchemaBuilder.h, строка 12 · prototype

```
FJsonDomBuilder::FObject MakeSchemaBuilder(const FString & Name,const FString & Version,const FString & Description)
```

[Разбор связанной реализации](symbols-0334.md#sym-333128)

Комментарий исходника

```
Call this first to create a base toolset schema object with the toolset's name, version, and description.
Call AsJsonObject on it when you are done to generate a TSharedRef<FJsonObject> from it.
```

<a id="sym-333140"></a>

## AddToolSchema

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetRegistryTestSchemaBuilder.h, строка 17 · prototype

```
FJsonDomBuilder::FArray AddToolSchema(FJsonDomBuilder::FObject & Builder,FJsonDomBuilder::FArray & ToolsArray,FJsonDomBuilder::FObject & ToolEntry)
```

[Разбор связанной реализации](symbols-0334.md#sym-333129)

Комментарий исходника

```
Add a tool schema to the tools array and add the tools array to the schema builder.  Returns the tools
array if you want to add more tool entries to it.
```

<a id="sym-333141"></a>

## MakeToolSchemaEntry

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetRegistryTestSchemaBuilder.h, строка 22 · prototype

```
FJsonDomBuilder::FObject MakeToolSchemaEntry(const FString & Name,const FString & Description,FJsonDomBuilder::FObject & InputSchema,FJsonDomBuilder::FObject & OutputSchema)
```

[Разбор связанной реализации](symbols-0334.md#sym-333130)

Комментарий исходника

```
Make a tool schema with the tool's name and description, input schema, and output schema.
```

<a id="sym-333142"></a>

## MakeSchema

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetRegistryTestSchemaBuilder.h, строка 27 · prototype

```
FJsonDomBuilder::FObject MakeSchema()
```

[Разбор связанной реализации](symbols-0334.md#sym-333131)

Комментарий исходника

```
Make a schema object that you can use for either an input or output schema.
```

<a id="sym-333143"></a>

## MakeProperty

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetRegistryTestSchemaBuilder.h, строка 31 · prototype

```
FJsonDomBuilder::FObject MakeProperty(const FString & Type,TSharedPtr<FJsonValue> DefaultValue=nullptr)
```

[Разбор связанной реализации](symbols-0334.md#sym-333132)

Комментарий исходника

```
Make a property object for putting in an input or output schema, specifying its type and an optional
default value.
```

<a id="sym-333144"></a>

## MakeArrayProperty

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetRegistryTestSchemaBuilder.h, строка 35 · prototype

```
FJsonDomBuilder::FObject MakeArrayProperty(const FString & Type)
```

[Разбор связанной реализации](symbols-0334.md#sym-333133)

Комментарий исходника

```
Make an array property object for putting in an input or output schema, specifying the type of its items.
```

<a id="sym-333145"></a>

## MakeSetProperty

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetRegistryTestSchemaBuilder.h, строка 38 · prototype

```
FJsonDomBuilder::FObject MakeSetProperty(const FString & Type)
```

[Разбор связанной реализации](symbols-0334.md#sym-333134)

Комментарий исходника

```
Make a set property object for putting in an input or output schema, specifying the type of its items.
```

<a id="sym-333146"></a>

## MakeMapProperty

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetRegistryTestSchemaBuilder.h, строка 41 · prototype

```
FJsonDomBuilder::FObject MakeMapProperty(const FString & Type)
```

[Разбор связанной реализации](symbols-0334.md#sym-333135)

Комментарий исходника

```
Make a map property object for putting in an input or output schema, specifying the type of its items.
```

<a id="sym-333147"></a>

## MakeNamedProperty

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetRegistryTestSchemaBuilder.h, строка 45 · prototype

```
FJsonDomBuilder::FObject MakeNamedProperty(const FString & Name,const FString & Type,TSharedPtr<FJsonValue> DefaultValue=nullptr)
```

[Разбор связанной реализации](symbols-0334.md#sym-333136)

Комментарий исходника

```
Make a property object for putting in an input or output schema, specifying its name, type and an optional
default value.
```

<a id="sym-333148"></a>

## AddPropertiesToSchema

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetRegistryTestSchemaBuilder.h, строка 49 · prototype

```
void AddPropertiesToSchema(FJsonDomBuilder::FObject & Schema,FJsonDomBuilder::FObject Properties)
```

[Разбор связанной реализации](symbols-0334.md#sym-333137)

Комментарий исходника

```
Add a property object to an input or output schema.
```

<a id="sym-333149"></a>

## AddRequiredListToSchema

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetRegistryTestSchemaBuilder.h, строка 52 · prototype

```
void AddRequiredListToSchema(FJsonDomBuilder::FObject & Schema,const TArray<FString> & RequiredList)
```

[Разбор связанной реализации](symbols-0334.md#sym-333138)

Комментарий исходника

```
Add a required list of names to an input or output schema.
```

<a id="sym-333150"></a>

## UE::ToolsetRegistry::END_DEFINE_SPEC

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetTest.cpp, строка 21 · function

```
UE::ToolsetRegistry::END_DEFINE_SPEC(FToolsetSpec)
```

Границы Ctags · строки 21–307

```
25 Вызывает Describe("IsEnabled", [this]() { BeforeEach([this]() { Toolset = MakeShared<FFakeToolset>(TEXT("Fake")); }); It("can be disabled and enabled", [this]() { TestTrue(TEXT("IsEnabled_Default"), Toolset->IsEnabled()); Toolset->SetEnabled(false); TestFalse(TEXT("IsEnabled_False"), Toolset->IsEnabled()); Toolset->SetEnabled(true); TestTrue(TEXT("IsEnabled_True"), Toolset->IsEnabled()); }); It("returns empty schema when disabled", [this]() { Toolset->SetEnabled(false); TestTrue(TEXT("Schema_Empty"), Toolset->GetJsonSchema().IsEmpty()); }); })
48 Вызывает Describe("ToolsetLevelFilter", [this]() { BeforeEach([this]() { Toolset = MakeShared<FFakeToolset>(TEXT("Fake")); }); for (const FString& Pattern : TArray<FString>{TEXT("Fake"), TEXT("/^Fake$/")}) { Describe(FString::Printf(TEXT("BlockList/%s"), *Pattern), [this, Pattern]() { BeforeEach([this, Pattern]() { Toolset->SetNameFilters({Pattern}, {}); }); It("disables the toolset", [this]() { TestFalse(TEXT("Blocked_IsEnabled"), Toolset->IsEnabled()); }); It("returns empty schema", [this]() { TestTrue(TEXT("Blocked_SchemaEmpty"), Toolset->GetJsonSchema().IsEmpty()); }); It("returns error when tool is executed", [this]() { TValueOrError<FString, FString> Result = Toolset->ExecuteTool(TEXT("SomeTool"), FString()).Get(); TestTrue(TEXT("Blocked_ExecuteError"), Result.HasError()); }); }); Describe(FString::Printf(TEXT("AllowList/%s"), *Pattern), [this, Pattern]() { It("disables a toolset whose name doesn't match", [this, Pattern]() { TSharedPtr<FFakeToolset> Other = MakeShared<FFakeToolset>(TEXT("Other")); Other->SetNameFilters({}, {Pattern}); TestFalse(TEXT("NonAllowed_IsDisabled"), Other->IsEnabled()); }); }); } Describe("AllowList", [this]() { It("keeps the toolset enabled when its name matches", [this]() { Toolset->SetNameFilters({}, {TEXT("Fake")}); TestTrue(TEXT("Allowed_IsEnabled"), Toolset->IsEnabled()); }); }); Describe("BlockWinsOverAllow", [this]() { BeforeEach([this]() { Toolset->SetNameFilters({TEXT("Fake")}, {TEXT("Fake")}); }); It("disables the toolset when both blocked and allowed", [this]() { TestFalse(TEXT("BlockedAndAllowed_IsDisabled"), Toolset->IsEnabled()); }); }); })
116 Вызывает Describe("PerToolFilter", [this]() { BeforeEach([this]() { Toolset = MakeShared<FFakeToolset>(TEXT("Fake")); Toolset->AddFakeToolCall( TEXT("AnotherTool"), MakeFulfilledPromise<TValueOrError<FString, FString>>( MakeValue(FFakeToolset::SUCCESSFUL_RESULT))); }); Describe("BlockList", [this]() { BeforeEach([this]() { Toolset->SetNameFilters({TEXT("Fake.SomeTool")}, {}); }); It("excludes blocked tool from schema", [this]() { FString Schema = Toolset->GetJsonSchema(); TestFalse(TEXT("BlockedTool_Absent"), Schema.Contains(TEXT("\"name\":\"Fake.SomeTool\""))); TestTrue(TEXT("NonBlockedTool_Present"), Schema.Contains(TEXT("\"name\":\"Fake.AnotherTool\""))); TestFalse(TEXT("BlockedTool_IsToolEnabled"), Toolset->IsToolEnabled(TEXT("Fake.SomeTool"))); TestTrue(TEXT("NonBlockedTool_IsToolEnabled"), Toolset->IsToolEnabled(TEXT("Fake.AnotherTool"))); }); It("returns error when blocked tool is executed", [this]() { TValueOrError<FString, FString> Result = Toolset->ExecuteTool(TEXT("SomeTool"), FString()).Get(); TestTrue(TEXT("BlockedTool_Error"), Result.HasError()); }); It("executes non-blocked tool successfully", [this]() { TValueOrError<FString, FString> Result = Toolset->ExecuteTool(TEXT("AnotherTool"), FString()).Get(); TestTrue(TEXT("NonBlockedTool_Success"), Result.HasValue()); }); It("returns empty schema when all tools are blocked", [this]() { Toolset->SetNameFilters({TEXT("Fake.SomeTool"), TEXT("Fake.AnotherTool")}, {}); TestTrue(TEXT("AllBlocked_SchemaEmpty"), Toolset->GetJsonSchema().IsEmpty()); }); }); Describe("AllowList", [this]() { BeforeEach([this]() { Toolset->SetNameFilters({}, {TEXT("/^Fake$/"), TEXT("Fake.SomeTool")}); }); It("excludes non-allowed tools from schema", [this]() { FString Schema = Toolset->GetJsonSchema(); TestTrue(TEXT("AllowedTool_Present"), Schema.Contains(TEXT("\"name\":\"Fake.SomeTool\""))); TestFalse(TEXT("NonAllowedTool_Absent"), Schema.Contains(TEXT("\"name\":\"Fake.AnotherTool\""))); TestTrue(TEXT("AllowedTool_IsToolEnabled"), Toolset->IsToolEnabled(TEXT("Fake.SomeTool"))); TestFalse(TEXT("NonAllowedTool_IsToolEnabled"), Toolset->IsToolEnabled(TEXT("Fake.AnotherTool"))); }); It("executes allowed tool successfully", [this]() { TValueOrError<FString, FString> Result = Toolset->ExecuteTool(TEXT("SomeTool"), FString()).Get(); TestTrue(TEXT("AllowedTool_Success"), Result.HasValue()); }); It("returns error when non-allowed tool is executed", [this]() { TValueOrError<FString, FString> Result = Toolset->ExecuteTool(TEXT("AnotherTool"), FString()).Get(); TestTrue(TEXT("NonAllowedTool_Error"), Result.HasError()); }); }); Describe("BlockWinsOverAllow", [this]() { BeforeEach([this]() { Toolset->SetNameFilters({TEXT("Fake.SomeTool")}, {TEXT("/^Fake$/"), TEXT("Fake.SomeTool")}); }); It("excludes tool from schema when both blocked and allowed", [this]() { TestFalse(TEXT("BlockedAndAllowed_Absent"), Toolset->GetJsonSchema().Contains(TEXT("\"name\":\"Fake.SomeTool\""))); TestFalse(TEXT("BlockedAndAllowed_IsToolEnabled"), Toolset->IsToolEnabled(TEXT("Fake.SomeTool"))); }); It("returns error when executing tool that is both blocked and allowed", [this]() { TValueOrError<FString, FString> Result = Toolset->ExecuteTool(TEXT("SomeTool"), FString()).Get(); TestTrue(TEXT("BlockedAndAllowed_Error"), Result.HasError()); }); }); Describe("BlockList - regex", [this]() { BeforeEach([this]() { Toolset->SetNameFilters({TEXT("/SomeTool/")}, {}); }); It("excludes regex-matched tool from schema", [this]() { FString Schema = Toolset->GetJsonSchema(); TestFalse(TEXT("RegexBlocked_Absent"), Schema.Contains(TEXT("\"name\":\"Fake.SomeTool\""))); TestTrue(TEXT("RegexNonBlocked_Present"), Schema.Contains(TEXT("\"name\":\"Fake.AnotherTool\""))); TestFalse(TEXT("RegexBlocked_IsToolEnabled"), Toolset->IsToolEnabled(TEXT("Fake.SomeTool"))); TestTrue(TEXT("RegexNonBlocked_IsToolEnabled"), Toolset->IsToolEnabled(TEXT("Fake.AnotherTool"))); }); It("returns error when regex-blocked tool is executed", [this]() { TValueOrError<FString, FString> Result = Toolset->ExecuteTool(TEXT("SomeTool"), FString()).Get(); TestTrue(TEXT("RegexBlocked_Error"), Result.HasError()); }); It("executes non-matched tool successfully", [this]() { TValueOrError<FString, FString> Result = Toolset->ExecuteTool(TEXT("AnotherTool"), FString()).Get(); TestTrue(TEXT("RegexNonBlocked_Success"), Result.HasValue()); }); }); Describe("AllowList - regex", [this]() { BeforeEach([this]() { Toolset->SetNameFilters({}, {TEXT("/^Fake$/"), TEXT("/SomeTool/")}); }); It("excludes non-matched tools from schema", [this]() { FString Schema = Toolset->GetJsonSchema(); TestTrue(TEXT("RegexAllowed_Present"), Schema.Contains(TEXT("\"name\":\"Fake.SomeTool\""))); TestFalse(TEXT("RegexNonAllowed_Absent"), Schema.Contains(TEXT("\"name\":\"Fake.AnotherTool\""))); TestTrue(TEXT("RegexAllowed_IsToolEnabled"), Toolset->IsToolEnabled(TEXT("Fake.SomeTool"))); TestFalse(TEXT("RegexNonAllowed_IsToolEnabled"), Toolset->IsToolEnabled(TEXT("Fake.AnotherTool"))); }); It("executes regex-allowed tool successfully", [this]() { TValueOrError<FString, FString> Result = Toolset->ExecuteTool(TEXT("SomeTool"), FString()).Get(); TestTrue(TEXT("RegexAllowed_Success"), Result.HasValue()); }); It("returns error when non-matched tool is executed", [this]() { TValueOrError<FString, FString> Result = Toolset->ExecuteTool(TEXT("AnotherTool"), FString()).Get(); TestTrue(TEXT("RegexNonAllowed_Error"), Result.HasError()); }); }); It("ListTools returns all tools regardless of filters and enabled state", [this]() { Toolset->SetNameFilters({TEXT("Fake.SomeTool")}, {}); Toolset->SetEnabled(false); TArray<FString> Tools = Toolset->ListToolNames(); Tools.Sort(); TArray<FString> Expected = {TEXT("Fake.AnotherTool"), TEXT("Fake.SomeTool")}; TestEqual(TEXT("ListTools_ExactMatch"), Tools, Expected); }); })
```

<a id="sym-333151"></a>

## UE::ToolsetRegistry::END_DEFINE_SPEC::__anon120332fe0102

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetTest.cpp, строка 26 · function

```
UE::ToolsetRegistry::END_DEFINE_SPEC::__anon120332fe0102()
```

Лямбда AST · строки 26–46

```
25 Захват лямбды — [this]
27 Вызывает BeforeEach([this]() { Toolset = MakeShared<FFakeToolset>(TEXT("Fake")); })
32 Вызывает It("can be disabled and enabled", [this]() { TestTrue(TEXT("IsEnabled_Default"), Toolset->IsEnabled()); Toolset->SetEnabled(false); TestFalse(TEXT("IsEnabled_False"), Toolset->IsEnabled()); Toolset->SetEnabled(true); TestTrue(TEXT("IsEnabled_True"), Toolset->IsEnabled()); })
41 Вызывает It("returns empty schema when disabled", [this]() { Toolset->SetEnabled(false); TestTrue(TEXT("Schema_Empty"), Toolset->GetJsonSchema().IsEmpty()); })
```

<a id="sym-333152"></a>

## UE::ToolsetRegistry::END_DEFINE_SPEC::__anon120332fe0102::__anon120332fe0202

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetTest.cpp, строка 28 · function

```
UE::ToolsetRegistry::END_DEFINE_SPEC::__anon120332fe0102::__anon120332fe0202()
```

Лямбда AST · строки 28–30

```
27 Захват лямбды — [this]
29 Записывает в Toolset значение MakeShared<FFakeToolset>(TEXT("Fake"))
```

<a id="sym-333153"></a>

## UE::ToolsetRegistry::END_DEFINE_SPEC::__anon120332fe0102::__anon120332fe0302

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetTest.cpp, строка 33 · function

```
UE::ToolsetRegistry::END_DEFINE_SPEC::__anon120332fe0102::__anon120332fe0302()
```

Лямбда AST · строки 33–39

```
32 Захват лямбды — [this]
34 Вызывает TestTrue(TEXT("IsEnabled_Default"), Toolset->IsEnabled())
35 Вызывает Toolset->SetEnabled(false)
36 Вызывает TestFalse(TEXT("IsEnabled_False"), Toolset->IsEnabled())
37 Вызывает Toolset->SetEnabled(true)
38 Вызывает TestTrue(TEXT("IsEnabled_True"), Toolset->IsEnabled())
```

<a id="sym-333154"></a>

## UE::ToolsetRegistry::END_DEFINE_SPEC::__anon120332fe0102::__anon120332fe0402

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetTest.cpp, строка 42 · function

```
UE::ToolsetRegistry::END_DEFINE_SPEC::__anon120332fe0102::__anon120332fe0402()
```

Лямбда AST · строки 42–45

```
41 Захват лямбды — [this]
43 Вызывает Toolset->SetEnabled(false)
44 Вызывает TestTrue(TEXT("Schema_Empty"), Toolset->GetJsonSchema().IsEmpty())
```

<a id="sym-333155"></a>

## UE::ToolsetRegistry::END_DEFINE_SPEC::__anon120332fe0502

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetTest.cpp, строка 49 · function

```
UE::ToolsetRegistry::END_DEFINE_SPEC::__anon120332fe0502()
```

Лямбда AST · строки 49–114

```
48 Захват лямбды — [this]
50 Вызывает BeforeEach([this]() { Toolset = MakeShared<FFakeToolset>(TEXT("Fake")); })
55 Перебор — for (const FString& Pattern : TArray<FString>{TEXT("Fake"), TEXT("/^Fake$/")})
57   Вызывает Describe(FString::Printf(TEXT("BlockList/%s"), *Pattern), [this, Pattern]() { BeforeEach([this, Pattern]() { Toolset->SetNameFilters({Pattern}, {}); }); It("disables the toolset", [this]() { TestFalse(TEXT("Blocked_IsEnabled"), Toolset->IsEnabled()); }); It("returns empty schema", [this]() { TestTrue(TEXT("Blocked_SchemaEmpty"), Toolset->GetJsonSchema().IsEmpty()); }); It("returns error when tool is executed", [this]() { TValueOrError<FString, FString> Result = Toolset->ExecuteTool(TEXT("SomeTool"), FString()).Get(); TestTrue(TEXT("Blocked_ExecuteError"), Result.HasError()); }); })
82   Вызывает Describe(FString::Printf(TEXT("AllowList/%s"), *Pattern), [this, Pattern]() { It("disables a toolset whose name doesn't match", [this, Pattern]() { TSharedPtr<FFakeToolset> Other = MakeShared<FFakeToolset>(TEXT("Other")); Other->SetNameFilters({}, {Pattern}); TestFalse(TEXT("NonAllowed_IsDisabled"), Other->IsEnabled()); }); })
93 Вызывает Describe("AllowList", [this]() { It("keeps the toolset enabled when its name matches", [this]() { Toolset->SetNameFilters({}, {TEXT("Fake")}); TestTrue(TEXT("Allowed_IsEnabled"), Toolset->IsEnabled()); }); })
102 Вызывает Describe("BlockWinsOverAllow", [this]() { BeforeEach([this]() { Toolset->SetNameFilters({TEXT("Fake")}, {TEXT("Fake")}); }); It("disables the toolset when both blocked and allowed", [this]() { TestFalse(TEXT("BlockedAndAllowed_IsDisabled"), Toolset->IsEnabled()); }); })
```

<a id="sym-333156"></a>

## UE::ToolsetRegistry::END_DEFINE_SPEC::__anon120332fe0502::__anon120332fe0602

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetTest.cpp, строка 51 · function

```
UE::ToolsetRegistry::END_DEFINE_SPEC::__anon120332fe0502::__anon120332fe0602()
```

Лямбда AST · строки 51–53

```
50 Захват лямбды — [this]
52 Записывает в Toolset значение MakeShared<FFakeToolset>(TEXT("Fake"))
```

<a id="sym-333157"></a>

## UE::ToolsetRegistry::END_DEFINE_SPEC::__anon120332fe0502::__anon120332fe0702

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetTest.cpp, строка 58 · function

```
UE::ToolsetRegistry::END_DEFINE_SPEC::__anon120332fe0502::__anon120332fe0702()
```

Лямбда AST · строки 58–80

```
57 Захват лямбды — [this, Pattern]
59 Вызывает BeforeEach([this, Pattern]() { Toolset->SetNameFilters({Pattern}, {}); })
64 Вызывает It("disables the toolset", [this]() { TestFalse(TEXT("Blocked_IsEnabled"), Toolset->IsEnabled()); })
69 Вызывает It("returns empty schema", [this]() { TestTrue(TEXT("Blocked_SchemaEmpty"), Toolset->GetJsonSchema().IsEmpty()); })
74 Вызывает It("returns error when tool is executed", [this]() { TValueOrError<FString, FString> Result = Toolset->ExecuteTool(TEXT("SomeTool"), FString()).Get(); TestTrue(TEXT("Blocked_ExecuteError"), Result.HasError()); })
```

<a id="sym-333158"></a>

## UE::ToolsetRegistry::END_DEFINE_SPEC::__anon120332fe0502::__anon120332fe0702::__anon120332fe0802

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetTest.cpp, строка 60 · function

```
UE::ToolsetRegistry::END_DEFINE_SPEC::__anon120332fe0502::__anon120332fe0702::__anon120332fe0802()
```

Лямбда AST · строки 60–62

```
59 Захват лямбды — [this, Pattern]
61 Вызывает Toolset->SetNameFilters({Pattern}, {})
```

<a id="sym-333159"></a>

## UE::ToolsetRegistry::END_DEFINE_SPEC::__anon120332fe0502::__anon120332fe0702::__anon120332fe0902

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetTest.cpp, строка 65 · function

```
UE::ToolsetRegistry::END_DEFINE_SPEC::__anon120332fe0502::__anon120332fe0702::__anon120332fe0902()
```

Лямбда AST · строки 65–67

```
64 Захват лямбды — [this]
66 Вызывает TestFalse(TEXT("Blocked_IsEnabled"), Toolset->IsEnabled())
```

<a id="sym-333160"></a>

## UE::ToolsetRegistry::END_DEFINE_SPEC::__anon120332fe0502::__anon120332fe0702::__anon120332fe0a02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetTest.cpp, строка 70 · function

```
UE::ToolsetRegistry::END_DEFINE_SPEC::__anon120332fe0502::__anon120332fe0702::__anon120332fe0a02()
```

Лямбда AST · строки 70–72

```
69 Захват лямбды — [this]
71 Вызывает TestTrue(TEXT("Blocked_SchemaEmpty"), Toolset->GetJsonSchema().IsEmpty())
```

<a id="sym-333161"></a>

## UE::ToolsetRegistry::END_DEFINE_SPEC::__anon120332fe0502::__anon120332fe0702::__anon120332fe0b02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetTest.cpp, строка 75 · function

```
UE::ToolsetRegistry::END_DEFINE_SPEC::__anon120332fe0502::__anon120332fe0702::__anon120332fe0b02()
```

Лямбда AST · строки 75–79

```
74 Захват лямбды — [this]
76 Объявляет — TValueOrError<FString, FString> Result = Toolset->ExecuteTool(TEXT("SomeTool"), FString()).Get();
78 Вызывает TestTrue(TEXT("Blocked_ExecuteError"), Result.HasError())
```

<a id="sym-333162"></a>

## UE::ToolsetRegistry::END_DEFINE_SPEC::__anon120332fe0502::__anon120332fe0c02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetTest.cpp, строка 83 · function

```
UE::ToolsetRegistry::END_DEFINE_SPEC::__anon120332fe0502::__anon120332fe0c02()
```

Лямбда AST · строки 83–90

```
82 Захват лямбды — [this, Pattern]
84 Вызывает It("disables a toolset whose name doesn't match", [this, Pattern]() { TSharedPtr<FFakeToolset> Other = MakeShared<FFakeToolset>(TEXT("Other")); Other->SetNameFilters({}, {Pattern}); TestFalse(TEXT("NonAllowed_IsDisabled"), Other->IsEnabled()); })
```

<a id="sym-333163"></a>

## UE::ToolsetRegistry::END_DEFINE_SPEC::__anon120332fe0502::__anon120332fe0c02::__anon120332fe0d02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetTest.cpp, строка 85 · function

```
UE::ToolsetRegistry::END_DEFINE_SPEC::__anon120332fe0502::__anon120332fe0c02::__anon120332fe0d02()
```

Лямбда AST · строки 85–89

```
84 Захват лямбды — [this, Pattern]
86 Объявляет — TSharedPtr<FFakeToolset> Other = MakeShared<FFakeToolset>(TEXT("Other"));
87 Вызывает Other->SetNameFilters({}, {Pattern})
88 Вызывает TestFalse(TEXT("NonAllowed_IsDisabled"), Other->IsEnabled())
```

<a id="sym-333164"></a>

## UE::ToolsetRegistry::END_DEFINE_SPEC::__anon120332fe0502::__anon120332fe0e02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetTest.cpp, строка 94 · function

```
UE::ToolsetRegistry::END_DEFINE_SPEC::__anon120332fe0502::__anon120332fe0e02()
```

Лямбда AST · строки 94–100

```
93 Захват лямбды — [this]
95 Вызывает It("keeps the toolset enabled when its name matches", [this]() { Toolset->SetNameFilters({}, {TEXT("Fake")}); TestTrue(TEXT("Allowed_IsEnabled"), Toolset->IsEnabled()); })
```

<a id="sym-333165"></a>

## UE::ToolsetRegistry::END_DEFINE_SPEC::__anon120332fe0502::__anon120332fe0e02::__anon120332fe0f02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetTest.cpp, строка 96 · function

```
UE::ToolsetRegistry::END_DEFINE_SPEC::__anon120332fe0502::__anon120332fe0e02::__anon120332fe0f02()
```

Лямбда AST · строки 96–99

```
95 Захват лямбды — [this]
97 Вызывает Toolset->SetNameFilters({}, {TEXT("Fake")})
98 Вызывает TestTrue(TEXT("Allowed_IsEnabled"), Toolset->IsEnabled())
```

<a id="sym-333166"></a>

## UE::ToolsetRegistry::END_DEFINE_SPEC::__anon120332fe0502::__anon120332fe1002

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetTest.cpp, строка 103 · function

```
UE::ToolsetRegistry::END_DEFINE_SPEC::__anon120332fe0502::__anon120332fe1002()
```

Лямбда AST · строки 103–113

```
102 Захват лямбды — [this]
104 Вызывает BeforeEach([this]() { Toolset->SetNameFilters({TEXT("Fake")}, {TEXT("Fake")}); })
109 Вызывает It("disables the toolset when both blocked and allowed", [this]() { TestFalse(TEXT("BlockedAndAllowed_IsDisabled"), Toolset->IsEnabled()); })
```

<a id="sym-333167"></a>

## UE::ToolsetRegistry::END_DEFINE_SPEC::__anon120332fe0502::__anon120332fe1002::__anon120332fe1102

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetTest.cpp, строка 105 · function

```
UE::ToolsetRegistry::END_DEFINE_SPEC::__anon120332fe0502::__anon120332fe1002::__anon120332fe1102()
```

Лямбда AST · строки 105–107

```
104 Захват лямбды — [this]
106 Вызывает Toolset->SetNameFilters({TEXT("Fake")}, {TEXT("Fake")})
```

<a id="sym-333168"></a>

## UE::ToolsetRegistry::END_DEFINE_SPEC::__anon120332fe0502::__anon120332fe1002::__anon120332fe1202

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetTest.cpp, строка 110 · function

```
UE::ToolsetRegistry::END_DEFINE_SPEC::__anon120332fe0502::__anon120332fe1002::__anon120332fe1202()
```

Лямбда AST · строки 110–112

```
109 Захват лямбды — [this]
111 Вызывает TestFalse(TEXT("BlockedAndAllowed_IsDisabled"), Toolset->IsEnabled())
```

<a id="sym-333169"></a>

## UE::ToolsetRegistry::END_DEFINE_SPEC::__anon120332fe1302

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetTest.cpp, строка 117 · function

```
UE::ToolsetRegistry::END_DEFINE_SPEC::__anon120332fe1302()
```

Лямбда AST · строки 117–306

```
116 Захват лямбды — [this]
118 Вызывает BeforeEach([this]() { Toolset = MakeShared<FFakeToolset>(TEXT("Fake")); Toolset->AddFakeToolCall( TEXT("AnotherTool"), MakeFulfilledPromise<TValueOrError<FString, FString>>( MakeValue(FFakeToolset::SUCCESSFUL_RESULT))); })
127 Вызывает Describe("BlockList", [this]() { BeforeEach([this]() { Toolset->SetNameFilters({TEXT("Fake.SomeTool")}, {}); }); It("excludes blocked tool from schema", [this]() { FString Schema = Toolset->GetJsonSchema(); TestFalse(TEXT("BlockedTool_Absent"), Schema.Contains(TEXT("\"name\":\"Fake.SomeTool\""))); TestTrue(TEXT("NonBlockedTool_Present"), Schema.Contains(TEXT("\"name\":\"Fake.AnotherTool\""))); TestFalse(TEXT("BlockedTool_IsToolEnabled"), Toolset->IsToolEnabled(TEXT("Fake.SomeTool"))); TestTrue(TEXT("NonBlockedTool_IsToolEnabled"), Toolset->IsToolEnabled(TEXT("Fake.AnotherTool"))); }); It("returns error when blocked tool is executed", [this]() { TValueOrError<FString, FString> Result = Toolset->ExecuteTool(TEXT("SomeTool"), FString()).Get(); TestTrue(TEXT("BlockedTool_Error"), Result.HasError()); }); It("executes non-blocked tool successfully", [this]() { TValueOrError<FString, FString> Result = Toolset->ExecuteTool(TEXT("AnotherTool"), FString()).Get(); TestTrue(TEXT("NonBlockedTool_Success"), Result.HasValue()); }); It("returns empty schema when all tools are blocked", [this]() { Toolset->SetNameFilters({TEXT("Fake.SomeTool"), TEXT("Fake.AnotherTool")}, {}); TestTrue(TEXT("AllBlocked_SchemaEmpty"), Toolset->GetJsonSchema().IsEmpty()); }); })
169 Вызывает Describe("AllowList", [this]() { BeforeEach([this]() { Toolset->SetNameFilters({}, {TEXT("/^Fake$/"), TEXT("Fake.SomeTool")}); }); It("excludes non-allowed tools from schema", [this]() { FString Schema = Toolset->GetJsonSchema(); TestTrue(TEXT("AllowedTool_Present"), Schema.Contains(TEXT("\"name\":\"Fake.SomeTool\""))); TestFalse(TEXT("NonAllowedTool_Absent"), Schema.Contains(TEXT("\"name\":\"Fake.AnotherTool\""))); TestTrue(TEXT("AllowedTool_IsToolEnabled"), Toolset->IsToolEnabled(TEXT("Fake.SomeTool"))); TestFalse(TEXT("NonAllowedTool_IsToolEnabled"), Toolset->IsToolEnabled(TEXT("Fake.AnotherTool"))); }); It("executes allowed tool successfully", [this]() { TValueOrError<FString, FString> Result = Toolset->ExecuteTool(TEXT("SomeTool"), FString()).Get(); TestTrue(TEXT("AllowedTool_Success"), Result.HasValue()); }); It("returns error when non-allowed tool is executed", [this]() { TValueOrError<FString, FString> Result = Toolset->ExecuteTool(TEXT("AnotherTool"), FString()).Get(); TestTrue(TEXT("NonAllowedTool_Error"), Result.HasError()); }); })
204 Вызывает Describe("BlockWinsOverAllow", [this]() { BeforeEach([this]() { Toolset->SetNameFilters({TEXT("Fake.SomeTool")}, {TEXT("/^Fake$/"), TEXT("Fake.SomeTool")}); }); It("excludes tool from schema when both blocked and allowed", [this]() { TestFalse(TEXT("BlockedAndAllowed_Absent"), Toolset->GetJsonSchema().Contains(TEXT("\"name\":\"Fake.SomeTool\""))); TestFalse(TEXT("BlockedAndAllowed_IsToolEnabled"), Toolset->IsToolEnabled(TEXT("Fake.SomeTool"))); }); It("returns error when executing tool that is both blocked and allowed", [this]() { TValueOrError<FString, FString> Result = Toolset->ExecuteTool(TEXT("SomeTool"), FString()).Get(); TestTrue(TEXT("BlockedAndAllowed_Error"), Result.HasError()); }); })
227 Вызывает Describe("BlockList - regex", [this]() { BeforeEach([this]() { Toolset->SetNameFilters({TEXT("/SomeTool/")}, {}); }); It("excludes regex-matched tool from schema", [this]() { FString Schema = Toolset->GetJsonSchema(); TestFalse(TEXT("RegexBlocked_Absent"), Schema.Contains(TEXT("\"name\":\"Fake.SomeTool\""))); TestTrue(TEXT("RegexNonBlocked_Present"), Schema.Contains(TEXT("\"name\":\"Fake.AnotherTool\""))); TestFalse(TEXT("RegexBlocked_IsToolEnabled"), Toolset->IsToolEnabled(TEXT("Fake.SomeTool"))); TestTrue(TEXT("RegexNonBlocked_IsToolEnabled"), Toolset->IsToolEnabled(TEXT("Fake.AnotherTool"))); }); It("returns error when regex-blocked tool is executed", [this]() { TValueOrError<FString, FString> Result = Toolset->ExecuteTool(TEXT("SomeTool"), FString()).Get(); TestTrue(TEXT("RegexBlocked_Error"), Result.HasError()); }); It("executes non-matched tool successfully", [this]() { TValueOrError<FString, FString> Result = Toolset->ExecuteTool(TEXT("AnotherTool"), FString()).Get(); TestTrue(TEXT("RegexNonBlocked_Success"), Result.HasValue()); }); })
262 Вызывает Describe("AllowList - regex", [this]() { BeforeEach([this]() { Toolset->SetNameFilters({}, {TEXT("/^Fake$/"), TEXT("/SomeTool/")}); }); It("excludes non-matched tools from schema", [this]() { FString Schema = Toolset->GetJsonSchema(); TestTrue(TEXT("RegexAllowed_Present"), Schema.Contains(TEXT("\"name\":\"Fake.SomeTool\""))); TestFalse(TEXT("RegexNonAllowed_Absent"), Schema.Contains(TEXT("\"name\":\"Fake.AnotherTool\""))); TestTrue(TEXT("RegexAllowed_IsToolEnabled"), Toolset->IsToolEnabled(TEXT("Fake.SomeTool"))); TestFalse(TEXT("RegexNonAllowed_IsToolEnabled"), Toolset->IsToolEnabled(TEXT("Fake.AnotherTool"))); }); It("executes regex-allowed tool successfully", [this]() { TValueOrError<FString, FString> Result = Toolset->ExecuteTool(TEXT("SomeTool"), FString()).Get(); TestTrue(TEXT("RegexAllowed_Success"), Result.HasValue()); }); It("returns error when non-matched tool is executed", [this]() { TValueOrError<FString, FString> Result = Toolset->ExecuteTool(TEXT("AnotherTool"), FString()).Get(); TestTrue(TEXT("RegexNonAllowed_Error"), Result.HasError()); }); })
297 Вызывает It("ListTools returns all tools regardless of filters and enabled state", [this]() { Toolset->SetNameFilters({TEXT("Fake.SomeTool")}, {}); Toolset->SetEnabled(false); TArray<FString> Tools = Toolset->ListToolNames(); Tools.Sort(); TArray<FString> Expected = {TEXT("Fake.AnotherTool"), TEXT("Fake.SomeTool")}; TestEqual(TEXT("ListTools_ExactMatch"), Tools, Expected); })
```

<a id="sym-333170"></a>

## UE::ToolsetRegistry::END_DEFINE_SPEC::__anon120332fe1302::__anon120332fe1402

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetTest.cpp, строка 119 · function

```
UE::ToolsetRegistry::END_DEFINE_SPEC::__anon120332fe1302::__anon120332fe1402()
```

Лямбда AST · строки 119–125

```
118 Захват лямбды — [this]
120 Записывает в Toolset значение MakeShared<FFakeToolset>(TEXT("Fake"))
121 Вызывает Toolset->AddFakeToolCall( TEXT("AnotherTool"), MakeFulfilledPromise<TValueOrError<FString, FString>>( MakeValue(FFakeToolset::SUCCESSFUL_RESULT)))
```

<a id="sym-333171"></a>

## UE::ToolsetRegistry::END_DEFINE_SPEC::__anon120332fe1302::__anon120332fe1502

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetTest.cpp, строка 128 · function

```
UE::ToolsetRegistry::END_DEFINE_SPEC::__anon120332fe1302::__anon120332fe1502()
```

Лямбда AST · строки 128–167

```
127 Захват лямбды — [this]
129 Вызывает BeforeEach([this]() { Toolset->SetNameFilters({TEXT("Fake.SomeTool")}, {}); })
134 Вызывает It("excludes blocked tool from schema", [this]() { FString Schema = Toolset->GetJsonSchema(); TestFalse(TEXT("BlockedTool_Absent"), Schema.Contains(TEXT("\"name\":\"Fake.SomeTool\""))); TestTrue(TEXT("NonBlockedTool_Present"), Schema.Contains(TEXT("\"name\":\"Fake.AnotherTool\""))); TestFalse(TEXT("BlockedTool_IsToolEnabled"), Toolset->IsToolEnabled(TEXT("Fake.SomeTool"))); TestTrue(TEXT("NonBlockedTool_IsToolEnabled"), Toolset->IsToolEnabled(TEXT("Fake.AnotherTool"))); })
147 Вызывает It("returns error when blocked tool is executed", [this]() { TValueOrError<FString, FString> Result = Toolset->ExecuteTool(TEXT("SomeTool"), FString()).Get(); TestTrue(TEXT("BlockedTool_Error"), Result.HasError()); })
154 Вызывает It("executes non-blocked tool successfully", [this]() { TValueOrError<FString, FString> Result = Toolset->ExecuteTool(TEXT("AnotherTool"), FString()).Get(); TestTrue(TEXT("NonBlockedTool_Success"), Result.HasValue()); })
161 Вызывает It("returns empty schema when all tools are blocked", [this]() { Toolset->SetNameFilters({TEXT("Fake.SomeTool"), TEXT("Fake.AnotherTool")}, {}); TestTrue(TEXT("AllBlocked_SchemaEmpty"), Toolset->GetJsonSchema().IsEmpty()); })
```

<a id="sym-333172"></a>

## UE::ToolsetRegistry::END_DEFINE_SPEC::__anon120332fe1302::__anon120332fe1502::__anon120332fe1602

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetTest.cpp, строка 130 · function

```
UE::ToolsetRegistry::END_DEFINE_SPEC::__anon120332fe1302::__anon120332fe1502::__anon120332fe1602()
```

Лямбда AST · строки 130–132

```
129 Захват лямбды — [this]
131 Вызывает Toolset->SetNameFilters({TEXT("Fake.SomeTool")}, {})
```

<a id="sym-333173"></a>

## UE::ToolsetRegistry::END_DEFINE_SPEC::__anon120332fe1302::__anon120332fe1502::__anon120332fe1702

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetTest.cpp, строка 135 · function

```
UE::ToolsetRegistry::END_DEFINE_SPEC::__anon120332fe1302::__anon120332fe1502::__anon120332fe1702()
```

Лямбда AST · строки 135–145

```
134 Захват лямбды — [this]
136 Объявляет — FString Schema = Toolset->GetJsonSchema();
137 Вызывает TestFalse(TEXT("BlockedTool_Absent"), Schema.Contains(TEXT("\"name\":\"Fake.SomeTool\"")))
139 Вызывает TestTrue(TEXT("NonBlockedTool_Present"), Schema.Contains(TEXT("\"name\":\"Fake.AnotherTool\"")))
141 Вызывает TestFalse(TEXT("BlockedTool_IsToolEnabled"), Toolset->IsToolEnabled(TEXT("Fake.SomeTool")))
143 Вызывает TestTrue(TEXT("NonBlockedTool_IsToolEnabled"), Toolset->IsToolEnabled(TEXT("Fake.AnotherTool")))
```

<a id="sym-333174"></a>

## UE::ToolsetRegistry::END_DEFINE_SPEC::__anon120332fe1302::__anon120332fe1502::__anon120332fe1802

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetTest.cpp, строка 148 · function

```
UE::ToolsetRegistry::END_DEFINE_SPEC::__anon120332fe1302::__anon120332fe1502::__anon120332fe1802()
```

Лямбда AST · строки 148–152

```
147 Захват лямбды — [this]
149 Объявляет — TValueOrError<FString, FString> Result = Toolset->ExecuteTool(TEXT("SomeTool"), FString()).Get();
151 Вызывает TestTrue(TEXT("BlockedTool_Error"), Result.HasError())
```

<a id="sym-333175"></a>

## UE::ToolsetRegistry::END_DEFINE_SPEC::__anon120332fe1302::__anon120332fe1502::__anon120332fe1902

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetTest.cpp, строка 155 · function

```
UE::ToolsetRegistry::END_DEFINE_SPEC::__anon120332fe1302::__anon120332fe1502::__anon120332fe1902()
```

Лямбда AST · строки 155–159

```
154 Захват лямбды — [this]
156 Объявляет — TValueOrError<FString, FString> Result = Toolset->ExecuteTool(TEXT("AnotherTool"), FString()).Get();
158 Вызывает TestTrue(TEXT("NonBlockedTool_Success"), Result.HasValue())
```

<a id="sym-333176"></a>

## UE::ToolsetRegistry::END_DEFINE_SPEC::__anon120332fe1302::__anon120332fe1502::__anon120332fe1a02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetTest.cpp, строка 162 · function

```
UE::ToolsetRegistry::END_DEFINE_SPEC::__anon120332fe1302::__anon120332fe1502::__anon120332fe1a02()
```

Лямбда AST · строки 162–166

```
161 Захват лямбды — [this]
163 Вызывает Toolset->SetNameFilters({TEXT("Fake.SomeTool"), TEXT("Fake.AnotherTool")}, {})
164 Вызывает TestTrue(TEXT("AllBlocked_SchemaEmpty"), Toolset->GetJsonSchema().IsEmpty())
```

<a id="sym-333177"></a>

## UE::ToolsetRegistry::END_DEFINE_SPEC::__anon120332fe1302::__anon120332fe1b02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetTest.cpp, строка 170 · function

```
UE::ToolsetRegistry::END_DEFINE_SPEC::__anon120332fe1302::__anon120332fe1b02()
```

Лямбда AST · строки 170–202

```
169 Захват лямбды — [this]
171 Вызывает BeforeEach([this]() { Toolset->SetNameFilters({}, {TEXT("/^Fake$/"), TEXT("Fake.SomeTool")}); })
176 Вызывает It("excludes non-allowed tools from schema", [this]() { FString Schema = Toolset->GetJsonSchema(); TestTrue(TEXT("AllowedTool_Present"), Schema.Contains(TEXT("\"name\":\"Fake.SomeTool\""))); TestFalse(TEXT("NonAllowedTool_Absent"), Schema.Contains(TEXT("\"name\":\"Fake.AnotherTool\""))); TestTrue(TEXT("AllowedTool_IsToolEnabled"), Toolset->IsToolEnabled(TEXT("Fake.SomeTool"))); TestFalse(TEXT("NonAllowedTool_IsToolEnabled"), Toolset->IsToolEnabled(TEXT("Fake.AnotherTool"))); })
189 Вызывает It("executes allowed tool successfully", [this]() { TValueOrError<FString, FString> Result = Toolset->ExecuteTool(TEXT("SomeTool"), FString()).Get(); TestTrue(TEXT("AllowedTool_Success"), Result.HasValue()); })
196 Вызывает It("returns error when non-allowed tool is executed", [this]() { TValueOrError<FString, FString> Result = Toolset->ExecuteTool(TEXT("AnotherTool"), FString()).Get(); TestTrue(TEXT("NonAllowedTool_Error"), Result.HasError()); })
```

<a id="sym-333178"></a>

## UE::ToolsetRegistry::END_DEFINE_SPEC::__anon120332fe1302::__anon120332fe1b02::__anon120332fe1c02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetTest.cpp, строка 172 · function

```
UE::ToolsetRegistry::END_DEFINE_SPEC::__anon120332fe1302::__anon120332fe1b02::__anon120332fe1c02()
```

Лямбда AST · строки 172–174

```
171 Захват лямбды — [this]
173 Вызывает Toolset->SetNameFilters({}, {TEXT("/^Fake$/"), TEXT("Fake.SomeTool")})
```

<a id="sym-333179"></a>

## UE::ToolsetRegistry::END_DEFINE_SPEC::__anon120332fe1302::__anon120332fe1b02::__anon120332fe1d02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetTest.cpp, строка 177 · function

```
UE::ToolsetRegistry::END_DEFINE_SPEC::__anon120332fe1302::__anon120332fe1b02::__anon120332fe1d02()
```

Лямбда AST · строки 177–187

```
176 Захват лямбды — [this]
178 Объявляет — FString Schema = Toolset->GetJsonSchema();
179 Вызывает TestTrue(TEXT("AllowedTool_Present"), Schema.Contains(TEXT("\"name\":\"Fake.SomeTool\"")))
181 Вызывает TestFalse(TEXT("NonAllowedTool_Absent"), Schema.Contains(TEXT("\"name\":\"Fake.AnotherTool\"")))
183 Вызывает TestTrue(TEXT("AllowedTool_IsToolEnabled"), Toolset->IsToolEnabled(TEXT("Fake.SomeTool")))
185 Вызывает TestFalse(TEXT("NonAllowedTool_IsToolEnabled"), Toolset->IsToolEnabled(TEXT("Fake.AnotherTool")))
```

<a id="sym-333180"></a>

## UE::ToolsetRegistry::END_DEFINE_SPEC::__anon120332fe1302::__anon120332fe1b02::__anon120332fe1e02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetTest.cpp, строка 190 · function

```
UE::ToolsetRegistry::END_DEFINE_SPEC::__anon120332fe1302::__anon120332fe1b02::__anon120332fe1e02()
```

Лямбда AST · строки 190–194

```
189 Захват лямбды — [this]
191 Объявляет — TValueOrError<FString, FString> Result = Toolset->ExecuteTool(TEXT("SomeTool"), FString()).Get();
193 Вызывает TestTrue(TEXT("AllowedTool_Success"), Result.HasValue())
```

<a id="sym-333181"></a>

## UE::ToolsetRegistry::END_DEFINE_SPEC::__anon120332fe1302::__anon120332fe1b02::__anon120332fe1f02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetTest.cpp, строка 197 · function

```
UE::ToolsetRegistry::END_DEFINE_SPEC::__anon120332fe1302::__anon120332fe1b02::__anon120332fe1f02()
```

Лямбда AST · строки 197–201

```
196 Захват лямбды — [this]
198 Объявляет — TValueOrError<FString, FString> Result = Toolset->ExecuteTool(TEXT("AnotherTool"), FString()).Get();
200 Вызывает TestTrue(TEXT("NonAllowedTool_Error"), Result.HasError())
```

<a id="sym-333182"></a>

## UE::ToolsetRegistry::END_DEFINE_SPEC::__anon120332fe1302::__anon120332fe2002

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetTest.cpp, строка 205 · function

```
UE::ToolsetRegistry::END_DEFINE_SPEC::__anon120332fe1302::__anon120332fe2002()
```

Лямбда AST · строки 205–225

```
204 Захват лямбды — [this]
206 Вызывает BeforeEach([this]() { Toolset->SetNameFilters({TEXT("Fake.SomeTool")}, {TEXT("/^Fake$/"), TEXT("Fake.SomeTool")}); })
211 Вызывает It("excludes tool from schema when both blocked and allowed", [this]() { TestFalse(TEXT("BlockedAndAllowed_Absent"), Toolset->GetJsonSchema().Contains(TEXT("\"name\":\"Fake.SomeTool\""))); TestFalse(TEXT("BlockedAndAllowed_IsToolEnabled"), Toolset->IsToolEnabled(TEXT("Fake.SomeTool"))); })
219 Вызывает It("returns error when executing tool that is both blocked and allowed", [this]() { TValueOrError<FString, FString> Result = Toolset->ExecuteTool(TEXT("SomeTool"), FString()).Get(); TestTrue(TEXT("BlockedAndAllowed_Error"), Result.HasError()); })
```

<a id="sym-333183"></a>

## UE::ToolsetRegistry::END_DEFINE_SPEC::__anon120332fe1302::__anon120332fe2002::__anon120332fe2102

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetTest.cpp, строка 207 · function

```
UE::ToolsetRegistry::END_DEFINE_SPEC::__anon120332fe1302::__anon120332fe2002::__anon120332fe2102()
```

Лямбда AST · строки 207–209

```
206 Захват лямбды — [this]
208 Вызывает Toolset->SetNameFilters({TEXT("Fake.SomeTool")}, {TEXT("/^Fake$/"), TEXT("Fake.SomeTool")})
```

<a id="sym-333184"></a>

## UE::ToolsetRegistry::END_DEFINE_SPEC::__anon120332fe1302::__anon120332fe2002::__anon120332fe2202

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetTest.cpp, строка 212 · function

```
UE::ToolsetRegistry::END_DEFINE_SPEC::__anon120332fe1302::__anon120332fe2002::__anon120332fe2202()
```

Лямбда AST · строки 212–217

```
211 Захват лямбды — [this]
213 Вызывает TestFalse(TEXT("BlockedAndAllowed_Absent"), Toolset->GetJsonSchema().Contains(TEXT("\"name\":\"Fake.SomeTool\"")))
215 Вызывает TestFalse(TEXT("BlockedAndAllowed_IsToolEnabled"), Toolset->IsToolEnabled(TEXT("Fake.SomeTool")))
```

<a id="sym-333185"></a>

## UE::ToolsetRegistry::END_DEFINE_SPEC::__anon120332fe1302::__anon120332fe2002::__anon120332fe2302

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetTest.cpp, строка 220 · function

```
UE::ToolsetRegistry::END_DEFINE_SPEC::__anon120332fe1302::__anon120332fe2002::__anon120332fe2302()
```

Лямбда AST · строки 220–224

```
219 Захват лямбды — [this]
221 Объявляет — TValueOrError<FString, FString> Result = Toolset->ExecuteTool(TEXT("SomeTool"), FString()).Get();
223 Вызывает TestTrue(TEXT("BlockedAndAllowed_Error"), Result.HasError())
```

<a id="sym-333186"></a>

## UE::ToolsetRegistry::END_DEFINE_SPEC::__anon120332fe1302::__anon120332fe2402

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetTest.cpp, строка 228 · function

```
UE::ToolsetRegistry::END_DEFINE_SPEC::__anon120332fe1302::__anon120332fe2402()
```

Лямбда AST · строки 228–260

```
227 Захват лямбды — [this]
229 Вызывает BeforeEach([this]() { Toolset->SetNameFilters({TEXT("/SomeTool/")}, {}); })
234 Вызывает It("excludes regex-matched tool from schema", [this]() { FString Schema = Toolset->GetJsonSchema(); TestFalse(TEXT("RegexBlocked_Absent"), Schema.Contains(TEXT("\"name\":\"Fake.SomeTool\""))); TestTrue(TEXT("RegexNonBlocked_Present"), Schema.Contains(TEXT("\"name\":\"Fake.AnotherTool\""))); TestFalse(TEXT("RegexBlocked_IsToolEnabled"), Toolset->IsToolEnabled(TEXT("Fake.SomeTool"))); TestTrue(TEXT("RegexNonBlocked_IsToolEnabled"), Toolset->IsToolEnabled(TEXT("Fake.AnotherTool"))); })
247 Вызывает It("returns error when regex-blocked tool is executed", [this]() { TValueOrError<FString, FString> Result = Toolset->ExecuteTool(TEXT("SomeTool"), FString()).Get(); TestTrue(TEXT("RegexBlocked_Error"), Result.HasError()); })
254 Вызывает It("executes non-matched tool successfully", [this]() { TValueOrError<FString, FString> Result = Toolset->ExecuteTool(TEXT("AnotherTool"), FString()).Get(); TestTrue(TEXT("RegexNonBlocked_Success"), Result.HasValue()); })
```

<a id="sym-333187"></a>

## UE::ToolsetRegistry::END_DEFINE_SPEC::__anon120332fe1302::__anon120332fe2402::__anon120332fe2502

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetTest.cpp, строка 230 · function

```
UE::ToolsetRegistry::END_DEFINE_SPEC::__anon120332fe1302::__anon120332fe2402::__anon120332fe2502()
```

Лямбда AST · строки 230–232

```
229 Захват лямбды — [this]
231 Вызывает Toolset->SetNameFilters({TEXT("/SomeTool/")}, {})
```

<a id="sym-333188"></a>

## UE::ToolsetRegistry::END_DEFINE_SPEC::__anon120332fe1302::__anon120332fe2402::__anon120332fe2602

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetTest.cpp, строка 235 · function

```
UE::ToolsetRegistry::END_DEFINE_SPEC::__anon120332fe1302::__anon120332fe2402::__anon120332fe2602()
```

Лямбда AST · строки 235–245

```
234 Захват лямбды — [this]
236 Объявляет — FString Schema = Toolset->GetJsonSchema();
237 Вызывает TestFalse(TEXT("RegexBlocked_Absent"), Schema.Contains(TEXT("\"name\":\"Fake.SomeTool\"")))
239 Вызывает TestTrue(TEXT("RegexNonBlocked_Present"), Schema.Contains(TEXT("\"name\":\"Fake.AnotherTool\"")))
241 Вызывает TestFalse(TEXT("RegexBlocked_IsToolEnabled"), Toolset->IsToolEnabled(TEXT("Fake.SomeTool")))
243 Вызывает TestTrue(TEXT("RegexNonBlocked_IsToolEnabled"), Toolset->IsToolEnabled(TEXT("Fake.AnotherTool")))
```

<a id="sym-333189"></a>

## UE::ToolsetRegistry::END_DEFINE_SPEC::__anon120332fe1302::__anon120332fe2402::__anon120332fe2702

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetTest.cpp, строка 248 · function

```
UE::ToolsetRegistry::END_DEFINE_SPEC::__anon120332fe1302::__anon120332fe2402::__anon120332fe2702()
```

Лямбда AST · строки 248–252

```
247 Захват лямбды — [this]
249 Объявляет — TValueOrError<FString, FString> Result = Toolset->ExecuteTool(TEXT("SomeTool"), FString()).Get();
251 Вызывает TestTrue(TEXT("RegexBlocked_Error"), Result.HasError())
```

<a id="sym-333190"></a>

## UE::ToolsetRegistry::END_DEFINE_SPEC::__anon120332fe1302::__anon120332fe2402::__anon120332fe2802

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetTest.cpp, строка 255 · function

```
UE::ToolsetRegistry::END_DEFINE_SPEC::__anon120332fe1302::__anon120332fe2402::__anon120332fe2802()
```

Лямбда AST · строки 255–259

```
254 Захват лямбды — [this]
256 Объявляет — TValueOrError<FString, FString> Result = Toolset->ExecuteTool(TEXT("AnotherTool"), FString()).Get();
258 Вызывает TestTrue(TEXT("RegexNonBlocked_Success"), Result.HasValue())
```

<a id="sym-333191"></a>

## UE::ToolsetRegistry::END_DEFINE_SPEC::__anon120332fe1302::__anon120332fe2902

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetTest.cpp, строка 263 · function

```
UE::ToolsetRegistry::END_DEFINE_SPEC::__anon120332fe1302::__anon120332fe2902()
```

Лямбда AST · строки 263–295

```
262 Захват лямбды — [this]
264 Вызывает BeforeEach([this]() { Toolset->SetNameFilters({}, {TEXT("/^Fake$/"), TEXT("/SomeTool/")}); })
269 Вызывает It("excludes non-matched tools from schema", [this]() { FString Schema = Toolset->GetJsonSchema(); TestTrue(TEXT("RegexAllowed_Present"), Schema.Contains(TEXT("\"name\":\"Fake.SomeTool\""))); TestFalse(TEXT("RegexNonAllowed_Absent"), Schema.Contains(TEXT("\"name\":\"Fake.AnotherTool\""))); TestTrue(TEXT("RegexAllowed_IsToolEnabled"), Toolset->IsToolEnabled(TEXT("Fake.SomeTool"))); TestFalse(TEXT("RegexNonAllowed_IsToolEnabled"), Toolset->IsToolEnabled(TEXT("Fake.AnotherTool"))); })
282 Вызывает It("executes regex-allowed tool successfully", [this]() { TValueOrError<FString, FString> Result = Toolset->ExecuteTool(TEXT("SomeTool"), FString()).Get(); TestTrue(TEXT("RegexAllowed_Success"), Result.HasValue()); })
289 Вызывает It("returns error when non-matched tool is executed", [this]() { TValueOrError<FString, FString> Result = Toolset->ExecuteTool(TEXT("AnotherTool"), FString()).Get(); TestTrue(TEXT("RegexNonAllowed_Error"), Result.HasError()); })
```

<a id="sym-333192"></a>

## UE::ToolsetRegistry::END_DEFINE_SPEC::__anon120332fe1302::__anon120332fe2902::__anon120332fe2a02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetTest.cpp, строка 265 · function

```
UE::ToolsetRegistry::END_DEFINE_SPEC::__anon120332fe1302::__anon120332fe2902::__anon120332fe2a02()
```

Лямбда AST · строки 265–267

```
264 Захват лямбды — [this]
266 Вызывает Toolset->SetNameFilters({}, {TEXT("/^Fake$/"), TEXT("/SomeTool/")})
```

<a id="sym-333193"></a>

## UE::ToolsetRegistry::END_DEFINE_SPEC::__anon120332fe1302::__anon120332fe2902::__anon120332fe2b02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetTest.cpp, строка 270 · function

```
UE::ToolsetRegistry::END_DEFINE_SPEC::__anon120332fe1302::__anon120332fe2902::__anon120332fe2b02()
```

Лямбда AST · строки 270–280

```
269 Захват лямбды — [this]
271 Объявляет — FString Schema = Toolset->GetJsonSchema();
272 Вызывает TestTrue(TEXT("RegexAllowed_Present"), Schema.Contains(TEXT("\"name\":\"Fake.SomeTool\"")))
274 Вызывает TestFalse(TEXT("RegexNonAllowed_Absent"), Schema.Contains(TEXT("\"name\":\"Fake.AnotherTool\"")))
276 Вызывает TestTrue(TEXT("RegexAllowed_IsToolEnabled"), Toolset->IsToolEnabled(TEXT("Fake.SomeTool")))
278 Вызывает TestFalse(TEXT("RegexNonAllowed_IsToolEnabled"), Toolset->IsToolEnabled(TEXT("Fake.AnotherTool")))
```

<a id="sym-333194"></a>

## UE::ToolsetRegistry::END_DEFINE_SPEC::__anon120332fe1302::__anon120332fe2902::__anon120332fe2c02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetTest.cpp, строка 283 · function

```
UE::ToolsetRegistry::END_DEFINE_SPEC::__anon120332fe1302::__anon120332fe2902::__anon120332fe2c02()
```

Лямбда AST · строки 283–287

```
282 Захват лямбды — [this]
284 Объявляет — TValueOrError<FString, FString> Result = Toolset->ExecuteTool(TEXT("SomeTool"), FString()).Get();
286 Вызывает TestTrue(TEXT("RegexAllowed_Success"), Result.HasValue())
```

<a id="sym-333195"></a>

## UE::ToolsetRegistry::END_DEFINE_SPEC::__anon120332fe1302::__anon120332fe2902::__anon120332fe2d02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetTest.cpp, строка 290 · function

```
UE::ToolsetRegistry::END_DEFINE_SPEC::__anon120332fe1302::__anon120332fe2902::__anon120332fe2d02()
```

Лямбда AST · строки 290–294

```
289 Захват лямбды — [this]
291 Объявляет — TValueOrError<FString, FString> Result = Toolset->ExecuteTool(TEXT("AnotherTool"), FString()).Get();
293 Вызывает TestTrue(TEXT("RegexNonAllowed_Error"), Result.HasError())
```

<a id="sym-333196"></a>

## UE::ToolsetRegistry::END_DEFINE_SPEC::__anon120332fe1302::__anon120332fe2e02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetTest.cpp, строка 298 · function

```
UE::ToolsetRegistry::END_DEFINE_SPEC::__anon120332fe1302::__anon120332fe2e02()
```

Лямбда AST · строки 298–305

```
297 Захват лямбды — [this]
299 Вызывает Toolset->SetNameFilters({TEXT("Fake.SomeTool")}, {})
300 Вызывает Toolset->SetEnabled(false)
301 Объявляет — TArray<FString> Tools = Toolset->ListToolNames();
302 Вызывает Tools.Sort()
303 Объявляет — TArray<FString> Expected = {TEXT("Fake.AnotherTool"), TEXT("Fake.SomeTool")};
304 Вызывает TestEqual(TEXT("ListTools_ExactMatch"), Tools, Expected)
```

<a id="sym-333197"></a>

## TestTransformSchema

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/TransformConverterTest.cpp, строка 15 · prototype

```
BEGIN_DEFINE_SPEC (FToolsetTransformConverterSpec,"AI.ToolsetRegistry.TransformConverterSpec",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)void TestTransformSchema(const TSharedPtr<FJsonObject> & Schema)
```

Реализация для этой записи пока не установлена.

<a id="sym-333198"></a>

## END_DEFINE_SPEC

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/TransformConverterTest.cpp, строка 16 · function

```
END_DEFINE_SPEC(FToolsetTransformConverterSpec)
```

Границы Ctags · строки 16–39

```
20 Если (!TestTrue("Schema", Schema.IsValid()))
20   Завершает вызов без значения
22 Объявляет — FString Type;
23 Вызывает TestTrue("Type", Schema->TryGetStringField(TEXT("type"), Type))
24 Вызывает TestEqual("Type", Type, FString(TEXT("object")))
26 Вызывает TestFalse("No required", Schema->HasField(TEXT("required")))
28 Объявляет — const TSharedPtr<FJsonObject>* Properties = nullptr;
29 Если (!(TestTrue("Properties", Schema->TryGetObjectField(TEXT("properties"), Properties)) && Properties))
32   Завершает вызов без значения
34 Перебор — for (const FString& Field : TArray<FString>{ TEXT("location"), TEXT("rotation"), TEXT("scale") })
36   Объявляет — const TSharedPtr<FJsonObject>* SubSchema = nullptr;
37   Вызывает TestTrue(*Field, Properties->Get()->TryGetObjectField(Field, SubSchema))
```

<a id="sym-333199"></a>

## FToolsetTransformConverterSpec::Define

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/TransformConverterTest.cpp, строка 41 · function

```
void FToolsetTransformConverterSpec::Define()
```

AST · строки 41–114

```
43 Объявляет — using namespace UE::ToolsetRegistry::Internal;
44 Объявляет — using namespace UE::ToolsetRegistry::Internal::ToolsetJson;
46 Вызывает It("Converts FTransform property to transform schema", [this]() { UStruct* Struct = FTransformConverterTest::StaticStruct(); FProperty* Prop = Struct->FindPropertyByName("TestTransform"); const TSharedPtr<FJsonObject> Schema = PropertyToJsonSchema(Prop); TestTransformSchema(Schema); })
54 Вызывает It("Converts FTransform property to and from JSON", [this]() { FTransformConverterTest TestIn; TestIn.TestTransform = FTransform( FRotator(10.f, 20.f, 30.f).Quaternion(), FVector(100.f, 200.f, 300.f), FVector(2.f, 3.f, 4.f)); UStruct* Struct = FTransformConverterTest::StaticStruct(); FProperty* Property = Struct->FindPropertyByName("TestTransform"); TSharedPtr<FJsonValue> OutJson = PropertyToJsonData(Property, &TestIn.TestTransform); if (!TestTrue("Json", OutJson.IsValid())) return; TSharedPtr<FJsonObject> JsonObject = OutJson->AsObject(); if (!TestTrue("Json object", JsonObject.IsValid())) return; TestTrue("location", JsonObject->HasField(TEXT("location"))); TestTrue("rotation", JsonObject->HasField(TEXT("rotation"))); TestTrue("scale", JsonObject->HasField(TEXT("scale"))); FTransformConverterTest TestOut; TestTrue("Output", JsonDataToProperty(OutJson, Property, &TestOut.TestTransform)); TestEqual("Location", TestOut.TestTransform.GetTranslation(), TestIn.TestTransform.GetTranslation()); TestEqual("Rotation", TestOut.TestTransform.GetRotation().Rotator(), TestIn.TestTransform.GetRotation().Rotator()); TestEqual("Scale", TestOut.TestTransform.GetScale3D(), TestIn.TestTransform.GetScale3D()); })
85 Вызывает It("Partial FTransform JSON preserves unset fields", [this]() { // Verify JsonDataToProperty with a partial JSON object (only location) leaves // the existing rotation and scale unchanged — matching to_ue semantics. const FRotator OriginalRotation(45.f, 90.f, 0.f); const FVector OriginalScale(2.f, 2.f, 2.f); FTransformConverterTest Test; Test.TestTransform = FTransform( OriginalRotation.Quaternion(), FVector::ZeroVector, OriginalScale); UStruct* Struct = FTransformConverterTest::StaticStruct(); FProperty* Property = Struct->FindPropertyByName("TestTransform"); const FVector NewLocation(1.f, 2.f, 3.f); TSharedPtr<FJsonObject> LocationJson = MakeShared<FJsonObject>(); LocationJson->SetNumberField(TEXT("x"), NewLocation.X); LocationJson->SetNumberField(TEXT("y"), NewLocation.Y); LocationJson->SetNumberField(TEXT("z"), NewLocation.Z); TSharedPtr<FJsonObject> PartialJson = MakeShared<FJsonObject>(); PartialJson->SetObjectField(TEXT("location"), LocationJson); TestTrue("Output", JsonDataToProperty( MakeShared<FJsonValueObject>(PartialJson), Property, &Test.TestTransform)); TestEqual("Location updated", Test.TestTransform.GetTranslation(), NewLocation); TestEqual("Rotation preserved", Test.TestTransform.GetRotation().Rotator(), OriginalRotation); TestEqual("Scale preserved", Test.TestTransform.GetScale3D(), OriginalScale); })
```

<a id="sym-333200"></a>

## FToolsetTransformConverterSpec::Define::__anon0f6029a80102

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/TransformConverterTest.cpp, строка 47 · function

```
FToolsetTransformConverterSpec::Define::__anon0f6029a80102()
```

Лямбда AST · строки 47–52

```
46 Захват лямбды — [this]
48 Объявляет — UStruct* Struct = FTransformConverterTest::StaticStruct();
49 Объявляет — FProperty* Prop = Struct->FindPropertyByName("TestTransform");
50 Объявляет — const TSharedPtr<FJsonObject> Schema = PropertyToJsonSchema(Prop);
51 Вызывает TestTransformSchema(Schema)
```

<a id="sym-333201"></a>

## FToolsetTransformConverterSpec::Define::__anon0f6029a80202

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/TransformConverterTest.cpp, строка 55 · function

```
FToolsetTransformConverterSpec::Define::__anon0f6029a80202()
```

Лямбда AST · строки 55–83

```
54 Захват лямбды — [this]
56 Объявляет — FTransformConverterTest TestIn;
57 Записывает в TestIn.TestTransform значение FTransform( FRotator(10.f, 20.f, 30.f).Quaternion(), FVector(100.f, 200.f, 300.f), FVector(2.f, 3.f, 4.f))
62 Объявляет — UStruct* Struct = FTransformConverterTest::StaticStruct();
63 Объявляет — FProperty* Property = Struct->FindPropertyByName("TestTransform");
65 Объявляет — TSharedPtr<FJsonValue> OutJson = PropertyToJsonData(Property, &TestIn.TestTransform);
66 Если (!TestTrue("Json", OutJson.IsValid()))
66   Завершает вызов без значения
68 Объявляет — TSharedPtr<FJsonObject> JsonObject = OutJson->AsObject();
69 Если (!TestTrue("Json object", JsonObject.IsValid()))
69   Завершает вызов без значения
71 Вызывает TestTrue("location", JsonObject->HasField(TEXT("location")))
72 Вызывает TestTrue("rotation", JsonObject->HasField(TEXT("rotation")))
73 Вызывает TestTrue("scale", JsonObject->HasField(TEXT("scale")))
75 Объявляет — FTransformConverterTest TestOut;
76 Вызывает TestTrue("Output", JsonDataToProperty(OutJson, Property, &TestOut.TestTransform))
77 Вызывает TestEqual("Location", TestOut.TestTransform.GetTranslation(), TestIn.TestTransform.GetTranslation())
79 Вызывает TestEqual("Rotation", TestOut.TestTransform.GetRotation().Rotator(), TestIn.TestTransform.GetRotation().Rotator())
81 Вызывает TestEqual("Scale", TestOut.TestTransform.GetScale3D(), TestIn.TestTransform.GetScale3D())
```

<a id="sym-333202"></a>

## FToolsetTransformConverterSpec::Define::__anon0f6029a80302

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/TransformConverterTest.cpp, строка 86 · function

```
FToolsetTransformConverterSpec::Define::__anon0f6029a80302()
```

Лямбда AST · строки 86–113

```
85 Захват лямбды — [this]
89 Объявляет — const FRotator OriginalRotation(45.f, 90.f, 0.f);
90 Объявляет — const FVector OriginalScale(2.f, 2.f, 2.f);
92 Объявляет — FTransformConverterTest Test;
93 Записывает в Test.TestTransform значение FTransform( OriginalRotation.Quaternion(), FVector::ZeroVector, OriginalScale)
96 Объявляет — UStruct* Struct = FTransformConverterTest::StaticStruct();
97 Объявляет — FProperty* Property = Struct->FindPropertyByName("TestTransform");
99 Объявляет — const FVector NewLocation(1.f, 2.f, 3.f);
100 Объявляет — TSharedPtr<FJsonObject> LocationJson = MakeShared<FJsonObject>();
101 Вызывает LocationJson->SetNumberField(TEXT("x"), NewLocation.X)
102 Вызывает LocationJson->SetNumberField(TEXT("y"), NewLocation.Y)
103 Вызывает LocationJson->SetNumberField(TEXT("z"), NewLocation.Z)
105 Объявляет — TSharedPtr<FJsonObject> PartialJson = MakeShared<FJsonObject>();
106 Вызывает PartialJson->SetObjectField(TEXT("location"), LocationJson)
108 Вызывает TestTrue("Output", JsonDataToProperty( MakeShared<FJsonValueObject>(PartialJson), Property, &Test.TestTransform))
110 Вызывает TestEqual("Location updated", Test.TestTransform.GetTranslation(), NewLocation)
111 Вызывает TestEqual("Rotation preserved", Test.TestTransform.GetRotation().Rotator(), OriginalRotation)
112 Вызывает TestEqual("Scale preserved", Test.TestTransform.GetScale3D(), OriginalScale)
```

<a id="sym-333203"></a>

## UE::ToolsetRegistry::Internal::FUntilFutureCommand::Create

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/UntilFutureCommand.h, строка 22 · function

```
requires (!std::is_void_v<ResultT>)FUntilCommand * UE::ToolsetRegistry::Internal::FUntilFutureCommand::Create(TFuture<ResultT> && InWaitOnFuture,TFunction<void (ResultT &&)> && InFutureCompletion,float InTimeout=DefaultTimeoutInSeconds)
```

AST · строки 22–46

```
27 Операция — struct FState { TFuture<ResultT> WaitOnFuture; TFunction<void(ResultT&&)> OnFutureCompletion; }
32 Объявляет — auto State = MakeShared<FState>();
33 Записывает в State->WaitOnFuture значение MoveTemp(InWaitOnFuture)
34 Записывает в State->OnFutureCompletion значение MoveTemp(InFutureCompletion)
35 Возвращает new FUntilCommand( [State]() -> bool { bool bIsReady = State->WaitOnFuture.IsReady(); if (bIsReady) { State->OnFutureCompletion(State->WaitOnFuture.Consume()); } return bIsReady; }, InTimeout)
```

<a id="sym-333204"></a>

## UE::ToolsetRegistry::Internal::FUntilFutureCommand::Create::__anondb369e5f0102

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/UntilFutureCommand.h, строка 37 · function

```
bool UE::ToolsetRegistry::Internal::FUntilFutureCommand::Create::__anondb369e5f0102()
```

Лямбда AST · строки 37–44

```
36 Захват лямбды — [State]
38 Объявляет — bool bIsReady = State->WaitOnFuture.IsReady();
39 Если (bIsReady)
41   Вызывает State->OnFutureCompletion(State->WaitOnFuture.Consume())
43 Возвращает bIsReady
```

<a id="sym-333205"></a>

## UE::ToolsetRegistry::Internal::FUntilFutureCommand::Create

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/UntilFutureCommand.h, строка 49 · function

```
requires std::is_void_v<ResultT> FUntilCommand * UE::ToolsetRegistry::Internal::FUntilFutureCommand::Create(TFuture<void> && InWaitOnFuture,TFunction<void ()> && InFutureCompletion,float InTimeout=DefaultTimeoutInSeconds)
```

AST · строки 49–73

```
54 Операция — struct FState { TFuture<void> WaitOnFuture; TFunction<void()> OnFutureCompletion; }
59 Объявляет — auto State = MakeShared<FState>();
60 Записывает в State->WaitOnFuture значение MoveTemp(InWaitOnFuture)
61 Записывает в State->OnFutureCompletion значение MoveTemp(InFutureCompletion)
62 Возвращает new FUntilCommand( [State]() -> bool { bool bIsReady = State->WaitOnFuture.IsReady(); if (bIsReady) { State->OnFutureCompletion(); } return bIsReady; }, InTimeout)
```

<a id="sym-333206"></a>

## UE::ToolsetRegistry::Internal::FUntilFutureCommand::Create::__anondb369e5f0202

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/UntilFutureCommand.h, строка 64 · function

```
bool UE::ToolsetRegistry::Internal::FUntilFutureCommand::Create::__anondb369e5f0202()
```

Лямбда AST · строки 64–71

```
63 Захват лямбды — [State]
65 Объявляет — bool bIsReady = State->WaitOnFuture.IsReady();
66 Если (bIsReady)
68   Вызывает State->OnFutureCompletion()
70 Возвращает bIsReady
```

<a id="sym-333207"></a>

## END_DEFINE_SPEC

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/UntilFutureCommandTest.cpp, строка 17 · function

```
FUnitFutureCommandSpec,"AI.ToolsetRegistry.UntilFutureCommand",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter END_DEFINE_SPEC(FUnitFutureCommandSpec)
```

Границы Ctags · строки 17–74

```
21 Объявляет — using namespace UE::ToolsetRegistry::Internal;
23 Вызывает Describe(TEXT("FUntilFutureCommand"), [this]() { It(TEXT("should complete with a value when a future completes"), [this]() { TSharedPtr<FString> ExpectedResult = MakeShared<FString>(TEXT("yo")); auto Promise = MakeShared<TPromise<FString>>(); AddCommand( new FDelayedFunctionLatentCommand( [Promise, ExpectedResult]() -> void { Promise->SetValue(*ExpectedResult); }, 0.1f /* wait 100ms */)); AddCommand( FUntilFutureCommand::Create<FString>( Promise->GetFuture(), [this, ExpectedResult](FString&& Result) -> void { TestEqual(TEXT("result"), Result, *ExpectedResult); })); }); It(TEXT("should complete with no value when a future completes"), [this]() { auto Promise = MakeShared<TPromise<void>>(); auto Completed = MakeShared<bool>(false); AddCommand( new FDelayedFunctionLatentCommand( [Promise]() -> void { Promise->EmplaceValue(); }, 0.1f /* wait 100ms */)); AddCommand( FUntilFutureCommand::Create<void>( Promise->GetFuture(), [this, Completed]() -> void { *Completed = true; })); AddCommand( new FFunctionLatentCommand( [this, Completed]() -> bool { TestTrue(TEXT("Completed"), *Completed); return true; })); }); })
```

<a id="sym-333208"></a>

## END_DEFINE_SPEC::__anon2d77d4fa0102

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/UntilFutureCommandTest.cpp, строка 24 · function

```
END_DEFINE_SPEC::__anon2d77d4fa0102()
```

Лямбда AST · строки 24–73

```
23 Захват лямбды — [this]
25 Вызывает It(TEXT("should complete with a value when a future completes"), [this]() { TSharedPtr<FString> ExpectedResult = MakeShared<FString>(TEXT("yo")); auto Promise = MakeShared<TPromise<FString>>(); AddCommand( new FDelayedFunctionLatentCommand( [Promise, ExpectedResult]() -> void { Promise->SetValue(*ExpectedResult); }, 0.1f /* wait 100ms */)); AddCommand( FUntilFutureCommand::Create<FString>( Promise->GetFuture(), [this, ExpectedResult](FString&& Result) -> void { TestEqual(TEXT("result"), Result, *ExpectedResult); })); })
46 Вызывает It(TEXT("should complete with no value when a future completes"), [this]() { auto Promise = MakeShared<TPromise<void>>(); auto Completed = MakeShared<bool>(false); AddCommand( new FDelayedFunctionLatentCommand( [Promise]() -> void { Promise->EmplaceValue(); }, 0.1f /* wait 100ms */)); AddCommand( FUntilFutureCommand::Create<void>( Promise->GetFuture(), [this, Completed]() -> void { *Completed = true; })); AddCommand( new FFunctionLatentCommand( [this, Completed]() -> bool { TestTrue(TEXT("Completed"), *Completed); return true; })); })
```

<a id="sym-333209"></a>

## END_DEFINE_SPEC::__anon2d77d4fa0102::__anon2d77d4fa0202

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/UntilFutureCommandTest.cpp, строка 26 · function

```
END_DEFINE_SPEC::__anon2d77d4fa0102::__anon2d77d4fa0202()
```

Лямбда AST · строки 26–44

```
25 Захват лямбды — [this]
27 Объявляет — TSharedPtr<FString> ExpectedResult = MakeShared<FString>(TEXT("yo"));
28 Объявляет — auto Promise = MakeShared<TPromise<FString>>();
30 Вызывает AddCommand( new FDelayedFunctionLatentCommand( [Promise, ExpectedResult]() -> void { Promise->SetValue(*ExpectedResult); }, 0.1f /* wait 100ms */))
37 Вызывает AddCommand( FUntilFutureCommand::Create<FString>( Promise->GetFuture(), [this, ExpectedResult](FString&& Result) -> void { TestEqual(TEXT("result"), Result, *ExpectedResult); }))
```

<a id="sym-333210"></a>

## END_DEFINE_SPEC::__anon2d77d4fa0102::__anon2d77d4fa0202::__anon2d77d4fa0302

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/UntilFutureCommandTest.cpp, строка 33 · function

```
void END_DEFINE_SPEC::__anon2d77d4fa0102::__anon2d77d4fa0202::__anon2d77d4fa0302()
```

Лямбда AST · строки 33–35

```
32 Захват лямбды — [Promise, ExpectedResult]
34 Вызывает Promise->SetValue(*ExpectedResult)
```

<a id="sym-333211"></a>

## END_DEFINE_SPEC::__anon2d77d4fa0102::__anon2d77d4fa0202::__anon2d77d4fa0402

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/UntilFutureCommandTest.cpp, строка 41 · function

```
void END_DEFINE_SPEC::__anon2d77d4fa0102::__anon2d77d4fa0202::__anon2d77d4fa0402(FString&& Result)
```

Лямбда AST · строки 41–43

```
40 Захват лямбды — [this, ExpectedResult]
42 Вызывает TestEqual(TEXT("result"), Result, *ExpectedResult)
```

<a id="sym-333212"></a>

## END_DEFINE_SPEC::__anon2d77d4fa0102::__anon2d77d4fa0502

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/UntilFutureCommandTest.cpp, строка 47 · function

```
END_DEFINE_SPEC::__anon2d77d4fa0102::__anon2d77d4fa0502()
```

Лямбда AST · строки 47–72

```
46 Захват лямбды — [this]
48 Объявляет — auto Promise = MakeShared<TPromise<void>>();
49 Объявляет — auto Completed = MakeShared<bool>(false);
51 Вызывает AddCommand( new FDelayedFunctionLatentCommand( [Promise]() -> void { Promise->EmplaceValue(); }, 0.1f /* wait 100ms */))
58 Вызывает AddCommand( FUntilFutureCommand::Create<void>( Promise->GetFuture(), [this, Completed]() -> void { *Completed = true; }))
65 Вызывает AddCommand( new FFunctionLatentCommand( [this, Completed]() -> bool { TestTrue(TEXT("Completed"), *Completed); return true; }))
```

<a id="sym-333213"></a>

## END_DEFINE_SPEC::__anon2d77d4fa0102::__anon2d77d4fa0502::__anon2d77d4fa0602

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/UntilFutureCommandTest.cpp, строка 54 · function

```
void END_DEFINE_SPEC::__anon2d77d4fa0102::__anon2d77d4fa0502::__anon2d77d4fa0602()
```

Лямбда AST · строки 54–56

```
53 Захват лямбды — [Promise]
55 Вызывает Promise->EmplaceValue()
```

<a id="sym-333214"></a>

## END_DEFINE_SPEC::__anon2d77d4fa0102::__anon2d77d4fa0502::__anon2d77d4fa0702

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/UntilFutureCommandTest.cpp, строка 62 · function

```
void END_DEFINE_SPEC::__anon2d77d4fa0102::__anon2d77d4fa0502::__anon2d77d4fa0702()
```

Лямбда AST · строки 62–64

```
61 Захват лямбды — [this, Completed]
63 Записывает в *Completed значение true
```

<a id="sym-333215"></a>

## END_DEFINE_SPEC::__anon2d77d4fa0102::__anon2d77d4fa0502::__anon2d77d4fa0802

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/UntilFutureCommandTest.cpp, строка 68 · function

```
bool END_DEFINE_SPEC::__anon2d77d4fa0102::__anon2d77d4fa0502::__anon2d77d4fa0802()
```

Лямбда AST · строки 68–71

```
67 Захват лямбды — [this, Completed]
69 Вызывает TestTrue(TEXT("Completed"), *Completed)
70 Возвращает true
```

<a id="sym-333216"></a>

## END_DEFINE_SPEC

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ValueOrErrorFutureTest.cpp, строка 14 · function

```
FToolsetRegistryValueOrErrorFutureSpec,"AI.ToolsetRegistry.ValueOrErrorFuture",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter END_DEFINE_SPEC(FToolsetRegistryValueOrErrorFutureSpec)
```

Границы Ctags · строки 14–80

```
18 Объявляет — using namespace UE::ToolsetRegistry::Internal;
20 Вызывает Describe(TEXT("Make"), [this]() { It(TEXT("should return a value"), [this]() { FString ExpectedValue = TEXT("Yo"); TFuture<TValueOrError<FString, FString>> Future = FStringValueOrErrorFuture::Make(MakeValue(ExpectedValue)); if (!TestTrue(TEXT("is ready"), Future.IsReady())) return; auto ValueOrValue = Future.Get(); if (!TestTrue(TEXT("has value"), ValueOrValue.HasValue())) return; TestEqual(TEXT("value"), ValueOrValue.GetValue(), ExpectedValue); }); It(TEXT("should return an error"), [this]() { FString ExpectedError = TEXT("Failed"); TFuture<TValueOrError<FString, FString>> Future = FStringValueOrErrorFuture::Make(MakeError(FString(ExpectedError))); if (!TestTrue(TEXT("is ready"), Future.IsReady())) return; auto ValueOrError = Future.Get(); if (!TestTrue(TEXT("has error"), ValueOrError.HasError())) return; TestEqual(TEXT("error"), ValueOrError.GetError(), ExpectedError); }); })
49 Вызывает Describe(TEXT("MakeError"), [this]() { It(TEXT("should return an error"), [this]() { FString ExpectedError = TEXT("Failed"); TFuture<TValueOrError<FString, FString>> Future = FStringValueOrErrorFuture::MakeError(FString(ExpectedError)); if (!TestTrue(TEXT("is ready"), Future.IsReady())) return; auto ValueOrError = Future.Get(); if (!TestTrue(TEXT("has error"), ValueOrError.HasError())) return; TestEqual(TEXT("error"), ValueOrError.GetError(), ExpectedError); }); })
65 Вызывает Describe(TEXT("MakeValue"), [this]() { It(TEXT("should return a value"), [this]() { FString ExpectedValue = TEXT("Yo"); TFuture<TValueOrError<FString, FString>> Future = FStringValueOrErrorFuture::MakeValue(FString(ExpectedValue)); if (!TestTrue(TEXT("is ready"), Future.IsReady())) return; auto ValueOrValue = Future.Get(); if (!TestTrue(TEXT("has value"), ValueOrValue.HasValue())) return; TestEqual(TEXT("value"), ValueOrValue.GetValue(), ExpectedValue); }); })
```

<a id="sym-333217"></a>

## END_DEFINE_SPEC::__anon52f036770102

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ValueOrErrorFutureTest.cpp, строка 21 · function

```
END_DEFINE_SPEC::__anon52f036770102()
```

Лямбда AST · строки 21–47

```
20 Захват лямбды — [this]
22 Вызывает It(TEXT("should return a value"), [this]() { FString ExpectedValue = TEXT("Yo"); TFuture<TValueOrError<FString, FString>> Future = FStringValueOrErrorFuture::Make(MakeValue(ExpectedValue)); if (!TestTrue(TEXT("is ready"), Future.IsReady())) return; auto ValueOrValue = Future.Get(); if (!TestTrue(TEXT("has value"), ValueOrValue.HasValue())) return; TestEqual(TEXT("value"), ValueOrValue.GetValue(), ExpectedValue); })
35 Вызывает It(TEXT("should return an error"), [this]() { FString ExpectedError = TEXT("Failed"); TFuture<TValueOrError<FString, FString>> Future = FStringValueOrErrorFuture::Make(MakeError(FString(ExpectedError))); if (!TestTrue(TEXT("is ready"), Future.IsReady())) return; auto ValueOrError = Future.Get(); if (!TestTrue(TEXT("has error"), ValueOrError.HasError())) return; TestEqual(TEXT("error"), ValueOrError.GetError(), ExpectedError); })
```

<a id="sym-333218"></a>

## END_DEFINE_SPEC::__anon52f036770102::__anon52f036770202

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ValueOrErrorFutureTest.cpp, строка 23 · function

```
END_DEFINE_SPEC::__anon52f036770102::__anon52f036770202()
```

Лямбда AST · строки 23–33

```
22 Захват лямбды — [this]
24 Объявляет — FString ExpectedValue = TEXT("Yo");
25 Объявляет — TFuture<TValueOrError<FString, FString>> Future = FStringValueOrErrorFuture::Make(MakeValue(ExpectedValue));
27 Если (!TestTrue(TEXT("is ready"), Future.IsReady()))
27   Завершает вызов без значения
29 Объявляет — auto ValueOrValue = Future.Get();
30 Если (!TestTrue(TEXT("has value"), ValueOrValue.HasValue()))
30   Завершает вызов без значения
32 Вызывает TestEqual(TEXT("value"), ValueOrValue.GetValue(), ExpectedValue)
```

<a id="sym-333219"></a>

## END_DEFINE_SPEC::__anon52f036770102::__anon52f036770302

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ValueOrErrorFutureTest.cpp, строка 36 · function

```
END_DEFINE_SPEC::__anon52f036770102::__anon52f036770302()
```

Лямбда AST · строки 36–46

```
35 Захват лямбды — [this]
37 Объявляет — FString ExpectedError = TEXT("Failed");
38 Объявляет — TFuture<TValueOrError<FString, FString>> Future = FStringValueOrErrorFuture::Make(MakeError(FString(ExpectedError)));
40 Если (!TestTrue(TEXT("is ready"), Future.IsReady()))
40   Завершает вызов без значения
42 Объявляет — auto ValueOrError = Future.Get();
43 Если (!TestTrue(TEXT("has error"), ValueOrError.HasError()))
43   Завершает вызов без значения
45 Вызывает TestEqual(TEXT("error"), ValueOrError.GetError(), ExpectedError)
```

<a id="sym-333220"></a>

## END_DEFINE_SPEC::__anon52f036770402

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ValueOrErrorFutureTest.cpp, строка 50 · function

```
END_DEFINE_SPEC::__anon52f036770402()
```

Лямбда AST · строки 50–63

```
49 Захват лямбды — [this]
51 Вызывает It(TEXT("should return an error"), [this]() { FString ExpectedError = TEXT("Failed"); TFuture<TValueOrError<FString, FString>> Future = FStringValueOrErrorFuture::MakeError(FString(ExpectedError)); if (!TestTrue(TEXT("is ready"), Future.IsReady())) return; auto ValueOrError = Future.Get(); if (!TestTrue(TEXT("has error"), ValueOrError.HasError())) return; TestEqual(TEXT("error"), ValueOrError.GetError(), ExpectedError); })
```

<a id="sym-333221"></a>

## END_DEFINE_SPEC::__anon52f036770402::__anon52f036770502

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ValueOrErrorFutureTest.cpp, строка 52 · function

```
END_DEFINE_SPEC::__anon52f036770402::__anon52f036770502()
```

Лямбда AST · строки 52–62

```
51 Захват лямбды — [this]
53 Объявляет — FString ExpectedError = TEXT("Failed");
54 Объявляет — TFuture<TValueOrError<FString, FString>> Future = FStringValueOrErrorFuture::MakeError(FString(ExpectedError));
56 Если (!TestTrue(TEXT("is ready"), Future.IsReady()))
56   Завершает вызов без значения
58 Объявляет — auto ValueOrError = Future.Get();
59 Если (!TestTrue(TEXT("has error"), ValueOrError.HasError()))
59   Завершает вызов без значения
61 Вызывает TestEqual(TEXT("error"), ValueOrError.GetError(), ExpectedError)
```

<a id="sym-333222"></a>

## END_DEFINE_SPEC::__anon52f036770602

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ValueOrErrorFutureTest.cpp, строка 66 · function

```
END_DEFINE_SPEC::__anon52f036770602()
```

Лямбда AST · строки 66–79

```
65 Захват лямбды — [this]
67 Вызывает It(TEXT("should return a value"), [this]() { FString ExpectedValue = TEXT("Yo"); TFuture<TValueOrError<FString, FString>> Future = FStringValueOrErrorFuture::MakeValue(FString(ExpectedValue)); if (!TestTrue(TEXT("is ready"), Future.IsReady())) return; auto ValueOrValue = Future.Get(); if (!TestTrue(TEXT("has value"), ValueOrValue.HasValue())) return; TestEqual(TEXT("value"), ValueOrValue.GetValue(), ExpectedValue); })
```

<a id="sym-333223"></a>

## END_DEFINE_SPEC::__anon52f036770602::__anon52f036770702

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ValueOrErrorFutureTest.cpp, строка 68 · function

```
END_DEFINE_SPEC::__anon52f036770602::__anon52f036770702()
```

Лямбда AST · строки 68–78

```
67 Захват лямбды — [this]
69 Объявляет — FString ExpectedValue = TEXT("Yo");
70 Объявляет — TFuture<TValueOrError<FString, FString>> Future = FStringValueOrErrorFuture::MakeValue(FString(ExpectedValue));
72 Если (!TestTrue(TEXT("is ready"), Future.IsReady()))
72   Завершает вызов без значения
74 Объявляет — auto ValueOrValue = Future.Get();
75 Если (!TestTrue(TEXT("has value"), ValueOrValue.HasValue()))
75   Завершает вызов без значения
77 Вызывает TestEqual(TEXT("value"), ValueOrValue.GetValue(), ExpectedValue)
```

<a id="sym-333224"></a>

## UAgentSkill::GetDetails

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/AgentSkill.cpp, строка 19 · function

```
FAgentSkillDetails UAgentSkill::GetDetails() const
```

AST · строки 19–24

```
21 Объявляет — FAgentSkillDetails SkillDetails;
22 Записывает в SkillDetails.Instructions значение GeneratePrompt(Instructions)
23 Возвращает SkillDetails
```

<a id="sym-333225"></a>

## UAgentSkillToolset::ListSkills

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/AgentSkill.cpp, строка 26 · function

```
TMap<FString,FString> UAgentSkillToolset::ListSkills()
```

AST · строки 26–58

```
28 Объявляет — const UToolsetRegistrySettings* Settings = GetDefault<UToolsetRegistrySettings>();
29 Объявляет — const TArray<FRegexPattern> BlockPatterns = UE::ToolsetRegistry::Internal::CompilePatterns(Settings->AgentSkillBlockedNames);
31 Объявляет — const TArray<FRegexPattern> AllowPatterns = UE::ToolsetRegistry::Internal::CompilePatterns(Settings->AgentSkillAllowedNames);
34 Объявляет — TMap<FString, FString> Summaries;
35 Объявляет — TArray<FSoftClassPath> DerivedClasses = UToolsetLibrary::GetDerivedClasses(UAgentSkill::StaticClass());
36 Перебор — for (const auto& DerivedClass : DerivedClasses)
38   Объявляет — UClass* AgentSkillClass = DerivedClass.TryLoadClass<UAgentSkill>();
39   Если (!AgentSkillClass)
41     Вызывает UE_LOGF(LogToolsetRegistry, Warning, "Unable to load agent skill: %ls", *DerivedClass.ToString())
43     Переходит к следующей итерации — continue;
45   Объявляет — const FString SkillPath = AgentSkillClass->GetPathName();
46   Если (!UE::ToolsetRegistry::Internal::IsNameAllowed(SkillPath, BlockPatterns, AllowPatterns))
48     Переходит к следующей итерации — continue;
50   Объявляет — UAgentSkill* AgentSkill = Cast<UAgentSkill>(AgentSkillClass->GetDefaultObject());
51   Если (AgentSkill && !AgentSkill->Description.IsEmpty())
53     Вызывает Summaries.Add(SkillPath, AgentSkill->Description)
57 Возвращает Summaries
```

<a id="sym-333226"></a>

## UAgentSkillToolset::GetSkills

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/AgentSkill.cpp, строка 60 · function

```
TMap<FString,FAgentSkillDetails> UAgentSkillToolset::GetSkills(const TArray<FString> & SkillPaths)
```

AST · строки 60–86

```
62 Объявляет — const UToolsetRegistrySettings* Settings = GetDefault<UToolsetRegistrySettings>();
63 Объявляет — const TArray<FRegexPattern> BlockPatterns = UE::ToolsetRegistry::Internal::CompilePatterns(Settings->AgentSkillBlockedNames);
65 Объявляет — const TArray<FRegexPattern> AllowPatterns = UE::ToolsetRegistry::Internal::CompilePatterns(Settings->AgentSkillAllowedNames);
68 Объявляет — TMap<FString, FAgentSkillDetails> Skills;
69 Перебор — for (const auto& SkillPath : SkillPaths)
71   Если (!UE::ToolsetRegistry::Internal::IsNameAllowed(SkillPath, BlockPatterns, AllowPatterns))
73     Переходит к следующей итерации — continue;
75   Объявляет — UClass* AgentSkillClass = LoadObject<UClass>(nullptr, SkillPath);
76   Если (AgentSkillClass)
78     Объявляет — UAgentSkill* AgentSkill = Cast<UAgentSkill>(AgentSkillClass->GetDefaultObject());
79     Если (AgentSkill)
81       Вызывает Skills.Add(SkillPath, AgentSkill->GetDetails())
85 Возвращает Skills
```

<a id="sym-333227"></a>

## UAgentSkillToolset::CreateSkill

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/AgentSkill.cpp, строка 88 · function

```
FString UAgentSkillToolset::CreateSkill(const FString & FolderPath,const FString & AssetName,const FString & Description,const FAgentSkillDetails & Details)
```

AST · строки 88–131

```
92 Если (AssetName.IsEmpty())
94   Вызывает UKismetSystemLibrary::RaiseScriptError( FString(TEXT("Cannot create a skill with no name.")))
96   Возвращает FString()
99 Если (FolderPath.IsEmpty() || FolderPath[0] != '/')
101   Вызывает UKismetSystemLibrary::RaiseScriptError( FString::Printf(TEXT("%s is not a valid folder path."), *FolderPath))
103   Возвращает FString()
106 Объявляет — UBlueprintFactory* BlueprintFactory = NewObject<UBlueprintFactory>();
107 Записывает в BlueprintFactory->ParentClass значение UAgentSkill::StaticClass()
109 Объявляет — IAssetTools& AssetTools = FAssetToolsModule::GetModule().Get();
110 Объявляет — UBlueprint* SkillBlueprint = Cast<UBlueprint>(AssetTools.CreateAsset( AssetName, FolderPath, UBlueprint::StaticClass(), BlueprintFactory));
113 Если (!SkillBlueprint)
115   Вызывает UKismetSystemLibrary::RaiseScriptError( FString::Printf(TEXT("Unable to create AgentSkill Blueprint %s in %s."), *AssetName, *FolderPath))
118   Возвращает FString()
121 Объявляет — UClass* AgentSkillClass = SkillBlueprint->GeneratedClass;
122 Объявляет — FString AgentClassPath = AgentSkillClass->GetPathName();
123 Если (!UpdateSkill(AgentClassPath, Description, Details))
125   Вызывает UEditorAssetLibrary::DeleteLoadedAssets({ SkillBlueprint })
127   Возвращает FString()
130 Возвращает AgentClassPath
```

<a id="sym-333228"></a>

## UAgentSkillToolset::UpdateSkill

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/AgentSkill.cpp, строка 133 · function

```
bool UAgentSkillToolset::UpdateSkill(const FString & SkillPath,const FString & Description,const FAgentSkillDetails & Details)
```

AST · строки 133–169

```
136 Объявляет — UClass* AgentSkillClass = LoadObject<UClass>(nullptr, SkillPath);
137 Если (!AgentSkillClass)
139   Вызывает UKismetSystemLibrary::RaiseScriptError( FString::Printf(TEXT("%s is not an AgentSkill asset."), *SkillPath))
141   Возвращает false
144 Объявляет — UAgentSkill* AgentSkill = Cast<UAgentSkill>(AgentSkillClass->GetDefaultObject());
145 Если (!AgentSkill)
147   Вызывает UKismetSystemLibrary::RaiseScriptError( FString::Printf(TEXT("%s is not an AgentSkill asset."), *SkillPath))
149   Возвращает false
156 Если (AgentSkillClass->HasAnyClassFlags(CLASS_Native) || AgentSkillClass->HasAnyFlags(RF_Transient))
159   Вызывает UKismetSystemLibrary::RaiseScriptError( FString::Printf(TEXT("%s cannot be updated through this tool because it is not backed by a saveable asset. Edit the source script or code that defines it."), *SkillPath))
161   Возвращает false
164 Записывает в AgentSkill->Description значение Description
165 Записывает в AgentSkill->Instructions значение Details.Instructions
166 Вызывает AgentSkill->Modify()
167 Вызывает AgentSkillClass->GetPackage()->MarkPackageDirty()
168 Возвращает true
```

<a id="sym-333229"></a>

## __anon91799adb0111::AsColorProperty

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ColorConverter.cpp, строка 13 · function

```
const FStructProperty * __anon91799adb0111::AsColorProperty(TNotNull<const FProperty * > Property)
```

AST · строки 13–24

```
15 Если (const FStructProperty* StructProperty = CastField<FStructProperty>(Property))
17   Объявляет — const FName StructName = StructProperty->Struct->GetFName();
18   Если (StructName == NAME_Color || StructName == NAME_LinearColor)
20     Возвращает StructProperty
23 Возвращает nullptr
```

<a id="sym-333230"></a>

## __anon91799adb0111::IsLinear

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ColorConverter.cpp, строка 26 · function

```
bool __anon91799adb0111::IsLinear(const FProperty * Property)
```

AST · строки 26–31

```
28 Объявляет — const FStructProperty* ColorProperty = AsColorProperty(Property);
29 Вызывает check(ColorProperty)
30 Возвращает ColorProperty->Struct->GetFName() == NAME_LinearColor
```

<a id="sym-333231"></a>

## UE::ToolsetRegistry::FToolsetColorConverter::GetName

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ColorConverter.cpp, строка 36 · function

```
FString UE::ToolsetRegistry::FToolsetColorConverter::GetName() const
```

AST · строки 36–40

```
38 Объявляет — static FString Name(TEXT("ColorConverter"));
39 Возвращает Name
```

<a id="sym-333232"></a>

## UE::ToolsetRegistry::FToolsetColorConverter::CanConvertProperty

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ColorConverter.cpp, строка 42 · function

```
bool UE::ToolsetRegistry::FToolsetColorConverter::CanConvertProperty(TNotNull<const FProperty * > Property)
```

AST · строки 42–45

```
44 Возвращает AsColorProperty(Property) != nullptr
```

<a id="sym-333233"></a>

## UE::ToolsetRegistry::FToolsetColorConverter::PropertyToJsonSchema

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ColorConverter.cpp, строка 47 · function

```
TSharedPtr<FJsonObject> UE::ToolsetRegistry::FToolsetColorConverter::PropertyToJsonSchema(TNotNull<const FProperty * > Property)
```

AST · строки 47–68

```
50 Объявляет — bool IsLinearProperty = IsLinear(Property);
51 Объявляет — TSharedPtr<FJsonObject> Schema = FJsonSchemaGenerator::UStructToJsonSchemaObject( TBaseStructure<FLinearColor>::Get());
53 Объявляет — TSharedPtr<FJsonObject> Properties = Schema->GetObjectField(TEXT("properties"));
54 Объявляет — TArray<FString> PropertyNames({ "r", "g", "b", "a" });
55 Перебор — for (const auto& Name : PropertyNames)
57   Объявляет — TSharedPtr<FJsonObject> Component = Properties->GetObjectField(Name);
58   Вызывает Component->SetNumberField(FString(TEXT("minimum")), 0.f)
59   Если (!IsLinearProperty)
61     Вызывает Component->SetNumberField(FString(TEXT("maximum")), 1.f)
66 Вызывает Schema->RemoveField(FString(TEXT("description")))
67 Возвращает Schema
```

<a id="sym-333234"></a>

## UE::ToolsetRegistry::FToolsetColorConverter::PropertyToDefault

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ColorConverter.cpp, строка 70 · function

```
TSharedPtr<FJsonValue> UE::ToolsetRegistry::FToolsetColorConverter::PropertyToDefault(TNotNull<const FProperty * > Property,const FString & DefaultString)
```

AST · строки 70–88

```
73 Объявляет — FLinearColor DefaultLinearColor = FLinearColor::Black;
74 Если (IsLinear(Property))
76   Вызывает Property->ImportText_Direct(*DefaultString, &DefaultLinearColor, nullptr, PPF_None)
78 Иначе
80   Объявляет — FColor DefaultColor = FColor::Black;
81   Вызывает Property->ImportText_Direct(*DefaultString, &DefaultColor, nullptr, PPF_None)
82   Записывает в DefaultLinearColor значение DefaultColor.ReinterpretAsLinear()
84 Объявляет — TSharedPtr<FJsonObject> DefaultObject = MakeShared<FJsonObject>();
85 Вызывает FJsonObjectConverter::UStructToJsonObject( TBaseStructure<FLinearColor>::Get(), &DefaultLinearColor, DefaultObject.ToSharedRef())
87 Возвращает MakeShared<FJsonValueObject>(DefaultObject)
```

<a id="sym-333235"></a>

## UE::ToolsetRegistry::FToolsetColorConverter::PropertyToJsonData

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ColorConverter.cpp, строка 90 · function

```
TSharedPtr<FJsonValue> UE::ToolsetRegistry::FToolsetColorConverter::PropertyToJsonData(TNotNull<FProperty * > Property,const void * Value)
```

AST · строки 90–107

```
93 Объявляет — FLinearColor OutColor;
94 Если (IsLinear(Property))
96   Записывает в OutColor значение *(static_cast<const FLinearColor*>(Value))
98 Иначе
100   Объявляет — const FColor& InColor = *(static_cast<const FColor*>(Value));
101   Записывает в OutColor значение InColor.ReinterpretAsLinear()
103 Объявляет — TSharedPtr<FJsonObject> OutJson = MakeShared<FJsonObject>();
104 Вызывает FJsonObjectConverter::UStructToJsonObject( TBaseStructure<FLinearColor>::Get(), &OutColor, OutJson.ToSharedRef())
106 Возвращает MakeShared<FJsonValueObject>(OutJson)
```

<a id="sym-333236"></a>

## UE::ToolsetRegistry::FToolsetColorConverter::JsonDataToProperty

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ColorConverter.cpp, строка 109 · function

```
bool UE::ToolsetRegistry::FToolsetColorConverter::JsonDataToProperty(const TSharedPtr<FJsonValue> & JsonValue,TNotNull<FProperty * > Property,void * OutValue,UObject * Outer)
```

AST · строки 109–137

```
113 Объявляет — TSharedPtr<FJsonObject> JsonObject = JsonValue->AsObject();
115 Объявляет — FLinearColor LinearColor;
116 Если (FJsonObjectConverter::JsonObjectToUStruct( JsonObject.ToSharedRef(), TBaseStructure<FLinearColor>::Get(), &LinearColor))
119   Если (IsLinear(Property))
121     Объявляет — FLinearColor& LinearColorOut = *(static_cast<FLinearColor*>(OutValue));
122     Записывает в LinearColorOut значение LinearColor
124   Иначе
126     Объявляет — FColor& ColorOut = *(static_cast<FColor*>(OutValue));
127     Записывает в ColorOut значение LinearColor.ToFColor(false)
130 Иначе
132   Вызывает UKismetSystemLibrary::RaiseScriptError(FString::Printf( TEXT("%s is not valid JSON for Property %s"), *Internal::JsonToString(JsonValue.ToSharedRef()), *Property->GetName()))
136 Возвращает true
```

<a id="sym-333237"></a>

## UE::ToolsetRegistry::FToolsetColorConverter::GetName

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ColorConverter.h, строка 13 · prototype

```
FString UE::ToolsetRegistry::FToolsetColorConverter::GetName() const
```

[Разбор связанной реализации](symbols-0334.md#sym-333231)

<a id="sym-333238"></a>

## UE::ToolsetRegistry::FToolsetColorConverter::CanConvertProperty

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ColorConverter.h, строка 15 · prototype

```
bool UE::ToolsetRegistry::FToolsetColorConverter::CanConvertProperty(TNotNull<const FProperty * > Property)
```

[Разбор связанной реализации](symbols-0334.md#sym-333232)

<a id="sym-333239"></a>

## UE::ToolsetRegistry::FToolsetColorConverter::PropertyToJsonSchema

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ColorConverter.h, строка 17 · prototype

```
TSharedPtr<FJsonObject> UE::ToolsetRegistry::FToolsetColorConverter::PropertyToJsonSchema(TNotNull<const FProperty * > Property)
```

[Разбор связанной реализации](symbols-0334.md#sym-333233)

<a id="sym-333240"></a>

## UE::ToolsetRegistry::FToolsetColorConverter::PropertyToDefault

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ColorConverter.h, строка 20 · prototype

```
TSharedPtr<FJsonValue> UE::ToolsetRegistry::FToolsetColorConverter::PropertyToDefault(TNotNull<const FProperty * > Property,const FString & DefaultString)
```

[Разбор связанной реализации](symbols-0334.md#sym-333234)

<a id="sym-333241"></a>

## UE::ToolsetRegistry::FToolsetColorConverter::PropertyToJsonData

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ColorConverter.h, строка 23 · prototype

```
TSharedPtr<FJsonValue> UE::ToolsetRegistry::FToolsetColorConverter::PropertyToJsonData(TNotNull<FProperty * > Property,const void * Value)
```

[Разбор связанной реализации](symbols-0334.md#sym-333235)

<a id="sym-333242"></a>

## UE::ToolsetRegistry::FToolsetColorConverter::JsonDataToProperty

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ColorConverter.h, строка 26 · prototype

```
bool UE::ToolsetRegistry::FToolsetColorConverter::JsonDataToProperty(const TSharedPtr<FJsonValue> & JsonValue,TNotNull<FProperty * > Property,void * OutValue,UObject * Outer)
```

[Разбор связанной реализации](symbols-0334.md#sym-333236)

<a id="sym-333243"></a>

## FOnPostEngineInit::Get

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/EngineDelegatesCompatibility.h, строка 12 · function

```
FSimpleMulticastDelegate & FOnPostEngineInit::Get()
```

Границы Ctags · строки 12–22

```
14 Если (requires { T::GetOnPostEngineInit(); })
16   Возвращает T::GetOnPostEngineInit()
18 Иначе
20   Возвращает T::OnPostEngineInit
```

<a id="sym-333244"></a>

## UE::ToolsetRegistry::FFunctionLibraryToolset::FFunctionLibraryToolset

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/FunctionLibraryToolset.cpp, строка 20 · function

```
UE::ToolsetRegistry::FFunctionLibraryToolset::FFunctionLibraryToolset(TSubclassOf<UToolsetDefinition> LibraryClass)
```

AST · строки 20–26

```
20 Инициализирует — : ToolsetClass(LibraryClass)
23 Вызывает GenerateToolCallObjects()
24 Записывает в ToolsetName значение ToolsetClass.Pin() ? FFunctionLibraryToolset::GetToolsetClassName(LibraryClass) : FString()
```

<a id="sym-333245"></a>

## UE::ToolsetRegistry::FFunctionLibraryToolset::GetJsonSchemaInternal

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/FunctionLibraryToolset.cpp, строка 28 · function

```
FString UE::ToolsetRegistry::FFunctionLibraryToolset::GetJsonSchemaInternal() const
```

AST · строки 28–32

```
30 Объявляет — TSharedPtr<FJsonObject> Schema = GenerateSchema();
31 Возвращает UE::ToolsetRegistry::Internal::JsonToString(Schema.ToSharedRef())
```

<a id="sym-333246"></a>

## UE::ToolsetRegistry::FFunctionLibraryToolset::GetToolsetVersion

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/FunctionLibraryToolset.cpp, строка 34 · function

```
FString UE::ToolsetRegistry::FFunctionLibraryToolset::GetToolsetVersion() const
```

AST · строки 34–50

```
36 Объявляет — static const FString UnknownVersion(TEXT("Unknown"));
37 Объявляет — TStrongObjectPtr<UClass> Toolset = ToolsetClass.Pin();
38 Если (!Toolset)
40   Возвращает UnknownVersion
43 Объявляет — const UToolsetDefinition* ToolsetInterface = Cast<UToolsetDefinition>(Toolset.Get()->GetDefaultObject());
44 Если (!ensure(ToolsetInterface))
46   Возвращает UnknownVersion
49 Возвращает ToolsetInterface->GetToolsetVersion()
```

<a id="sym-333247"></a>

## UE::ToolsetRegistry::FFunctionLibraryToolset::GenerateSchema

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/FunctionLibraryToolset.cpp, строка 52 · function

```
TSharedPtr<FJsonObject> UE::ToolsetRegistry::FFunctionLibraryToolset::GenerateSchema() const
```

AST · строки 52–94

```
54 Объявляет — TSharedPtr<FJsonObject> Schema = MakeShared<FJsonObject>();
55 Вызывает check(Schema)
56 Вызывает Schema->SetStringField(FString(TEXT("name")), GetToolsetName())
57 Вызывает Schema->SetStringField(FString(TEXT("version")), GetToolsetVersion())
58 Вызывает Schema->SetStringField(FString(TEXT("description")), GetToolsetDescription())
60 Объявляет — TArray<TSharedPtr<FJsonValue>> ToolsArray;
61 Цикл — for (TMap<FString, TSharedPtr<FObjectFunctionToolCall>>::TConstIterator ToolsIter = Tools.CreateConstIterator(); ToolsIter; ++ToolsIter)
64   Если (const FObjectFunctionToolCall* const ToolCall = ToolsIter.Value().Get())
66     Объявляет — const UFunction* const Function = ToolCall->GetFunction();
67     Если (!Function)
69       Вызывает UE_LOG(LogToolsetRegistry, Verbose, TEXT("Skipping schema for '%s' in toolset '%s': UFunction no longer valid."), *ToolsIter.Key(), *ToolsetName)
72       Переходит к следующей итерации — continue;
75     Объявляет — const TSharedPtr<FJsonObject> ToolEntry = UE::ToolsetRegistry::Internal::ToolsetJson::StructToJsonSchema(Function);
79     Объявляет — const FString ToolName = ToolEntry->GetStringField(TEXT("name"));
80     Объявляет — int32 LastDotIndex;
82     Если (ensure(ToolName.FindLastChar('.', LastDotIndex)))
84       Объявляет — const FString FunctionName = ToolName.RightChop(LastDotIndex + 1);
85       Объявляет — const FString NewToolName = GetToolsetName() + TEXT(".") + FunctionName;
86       Вызывает ToolEntry->SetStringField(TEXT("name"), *NewToolName)
89     Вызывает ToolsArray.Add(MakeShared<FJsonValueObject>(ToolEntry))
92 Вызывает Schema->SetArrayField(FString(TEXT("tools")), ToolsArray)
93 Возвращает Schema
```

<a id="sym-333248"></a>

## UE::ToolsetRegistry::FFunctionLibraryToolset::GenerateToolCallObjects

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/FunctionLibraryToolset.cpp, строка 96 · function

```
void UE::ToolsetRegistry::FFunctionLibraryToolset::GenerateToolCallObjects()
```

AST · строки 96–132

```
98 Если (!Tools.IsEmpty())
100   Вызывает Tools.Empty()
103 Объявляет — TStrongObjectPtr<UClass> Toolset = ToolsetClass.Pin();
104 Если (!Toolset)
106   Завершает вызов без значения
109 Цикл — for (TFieldIterator<UFunction> FuncIt(Toolset.Get(), EFieldIterationFlags::None); FuncIt; ++FuncIt)
111   Объявляет — TObjectPtr<UFunction> Function = *FuncIt;
112   Если (Function)
114     Объявляет — const TValueOrError<bool, FString> IsCallableOrError = UToolsetDefinition::IsFunctionAICallable(Function);
115     Если (IsCallableOrError.HasValue())
117       Если (IsCallableOrError.GetValue())
119         Вызывает Tools.Add( Function->GetName(), FObjectFunctionToolCall::Create( TNotNull<UObject*>(Toolset.Get()), TNotNull<UFunction*>(Function)))
125     Иначе
127       Вызывает UE_LOG(LogToolsetRegistry, Error, TEXT("UFunction '%ls' %ls and will not be added as a Tool."), *Function->GetPathName(), IsCallableOrError.HasError() ? *IsCallableOrError.GetError() : TEXT("has an unknown error"))
```

<a id="sym-333249"></a>

## UE::ToolsetRegistry::FFunctionLibraryToolset::ExecuteToolInternal

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/FunctionLibraryToolset.cpp, строка 134 · function

```
TFuture<TValueOrError<FString,FString>> UE::ToolsetRegistry::FFunctionLibraryToolset::ExecuteToolInternal(const FString & ToolName,const FString & JsonInput)
```

AST · строки 134–197

```
137 Объявляет — using namespace UE::ToolsetRegistry::Internal;
139 Объявляет — const TStrongObjectPtr<UClass> Toolset = ToolsetClass.Pin();
140 Если (!Toolset)
142   Возвращает FStringValueOrErrorFuture::MakeError(TEXT("Invalid Toolset Class"))
145 Объявляет — const TSharedPtr<FObjectFunctionToolCall>* ToolCallPtr = Tools.Find(ToolName);
146 Если (!ToolCallPtr)
148   Возвращает FStringValueOrErrorFuture::MakeError( FString::Printf(TEXT("Unknown tool %s"), *ToolName))
152 Объявляет — TSharedPtr<FObjectFunctionToolCall> ToolCall = *ToolCallPtr;
153 Вызывает check(ToolCall)
155 Объявляет — FObjectFunctionToolCall::FFunctionInputParamsJson JsonParams;
156 Вызывает JsonParams.Set<FString>(JsonInput)
160 Объявляет — TSharedPtr<FToolCallExceptionHandler> ExceptionHandler = MakeShared<FToolCallExceptionHandler>();
161 Вызывает ensureAlways(IsInGameThread())
163 Объявляет — const FString ToolNameCopy = ToolName;
164 Возвращает ToolCall->Execute(JsonParams, ExceptionHandler).Next( [ Toolset, // Capture to keep alive. ToolCall = ToolCall, ExceptionHandler = ExceptionHandler, ToolNameCopy = ToolNameCopy ](FJsonValueOrError&& ToolCallResult) -> TValueOrError<FString, FString> { ensureAlways(IsInGameThread()); if (ToolCallResult.HasError()) { return MakeError(ToolCallResult.StealError()); } else if ( FString ScriptException = ExceptionHandler->GetException(); !ScriptException.IsEmpty()) { // If the tool raised an error, return that. return MakeError(MoveTemp(ScriptException)); } check(ToolCallResult.HasValue()); TSharedPtr<FJsonValue> ResultValue = ToolCallResult.StealValue(); if (!ResultValue.IsValid()) { return MakeError( FString::Printf( TEXT("Unable to serialize result from executing tool %s"), *ToolNameCopy)); } return MakeValue( UE::ToolsetRegistry::Internal::JsonToString(ResultValue.ToSharedRef())); })
```

<a id="sym-333250"></a>

## UE::ToolsetRegistry::FFunctionLibraryToolset::ExecuteToolInternal::__anonc2c844690102

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/FunctionLibraryToolset.cpp, строка 171 · function

```
TValueOrError<FString,FString> UE::ToolsetRegistry::FFunctionLibraryToolset::ExecuteToolInternal::__anonc2c844690102(FJsonValueOrError&& ToolCallResult)
```

Лямбда AST · строки 171–195

```
165 Захват лямбды — [ Toolset, // Capture to keep alive. ToolCall = ToolCall, ExceptionHandler = ExceptionHandler, ToolNameCopy = ToolNameCopy ]
172 Вызывает ensureAlways(IsInGameThread())
173 Если (ToolCallResult.HasError())
175   Возвращает MakeError(ToolCallResult.StealError())
177 Иначе
177   Если ( FString ScriptException = ExceptionHandler->GetException(); !ScriptException.IsEmpty())
182     Возвращает MakeError(MoveTemp(ScriptException))
184 Вызывает check(ToolCallResult.HasValue())
185 Объявляет — TSharedPtr<FJsonValue> ResultValue = ToolCallResult.StealValue();
186 Если (!ResultValue.IsValid())
188   Возвращает MakeError( FString::Printf( TEXT("Unable to serialize result from executing tool %s"), *ToolNameCopy))
193 Возвращает MakeValue( UE::ToolsetRegistry::Internal::JsonToString(ResultValue.ToSharedRef()))
```

<a id="sym-333251"></a>

## UE::ToolsetRegistry::FFunctionLibraryToolset::GetToolNames

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/FunctionLibraryToolset.cpp, строка 199 · function

```
TArray<FString> UE::ToolsetRegistry::FFunctionLibraryToolset::GetToolNames() const
```

AST · строки 199–204

```
201 Объявляет — TArray<FString> ToolNames;
202 Вызывает Tools.GenerateKeyArray(ToolNames)
203 Возвращает ToolNames
```

<a id="sym-333252"></a>

## UE::ToolsetRegistry::FFunctionLibraryToolset::HasValidTools

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/FunctionLibraryToolset.cpp, строка 206 · function

```
bool UE::ToolsetRegistry::FFunctionLibraryToolset::HasValidTools() const
```

AST · строки 206–209

```
208 Возвращает !Tools.IsEmpty()
```

<a id="sym-333253"></a>

## UE::ToolsetRegistry::FFunctionLibraryToolset::GetToolsetClassName

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/FunctionLibraryToolset.cpp, строка 211 · function

```
FString UE::ToolsetRegistry::FFunctionLibraryToolset::GetToolsetClassName(const UClass * InClass)
```

AST · строки 211–251

```
213 Объявляет — FString Name;
214 Если (InClass == nullptr)
216   Возвращает Name
218 Объявляет — const FString ClassName = InClass->GetName();
219 Записывает в Name значение ClassName
220 Вызывает check(InClass->GetOuter())
221 Объявляет — const FString PackageName = InClass->GetOuter()->GetName();
222 Объявляет — int32 LastSlashIndex;
223 Объявляет — FString QualifierName;
224 Если (ensure(PackageName.FindLastChar('/', LastSlashIndex)))
228   Записывает в QualifierName значение PackageName.RightChop(LastSlashIndex + 1)
229   Если (QualifierName.EndsWith(FString("_PY")))
234     Объявляет — TArray<FString> PackageParts;
235     Вызывает PackageName.ParseIntoArray(PackageParts, TEXT("/"))
236     Объявляет — int32 PythonPartIndex;
237     Если (PackageParts.FindLast(TEXT("Python"), PythonPartIndex))
239       Вызывает PackageParts.RemoveAt(0, PythonPartIndex + 1)
241     Если (int32 ChopIndex = PackageParts.Last().Find(TEXT("_PY")); ChopIndex != INDEX_NONE)
243       Записывает в PackageParts.Last() значение PackageParts.Last().Left(ChopIndex)
245     Записывает в QualifierName значение FString::Join(PackageParts, TEXT("."))
248   Записывает в Name значение QualifierName + TEXT(".") + ClassName
250 Возвращает Name
```

<a id="sym-333254"></a>

## UE::ToolsetRegistry::FFunctionLibraryToolset::FFunctionLibraryToolset

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/FunctionLibraryToolset.h, строка 26 · prototype

```
UE::ToolsetRegistry::FFunctionLibraryToolset::FFunctionLibraryToolset(TSubclassOf<UToolsetDefinition> LibraryClass)
```

[Разбор связанной реализации](symbols-0334.md#sym-333244)

<a id="sym-333255"></a>

## UE::ToolsetRegistry::FFunctionLibraryToolset::GetToolsetName

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/FunctionLibraryToolset.h, строка 30 · function

```
FString UE::ToolsetRegistry::FFunctionLibraryToolset::GetToolsetName() const
```

AST · строки 30–33

```
32 Возвращает ToolsetName
```

<a id="sym-333256"></a>

## UE::ToolsetRegistry::FFunctionLibraryToolset::GetToolsetVersion

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/FunctionLibraryToolset.h, строка 36 · prototype

```
FString UE::ToolsetRegistry::FFunctionLibraryToolset::GetToolsetVersion() const
```

[Разбор связанной реализации](symbols-0334.md#sym-333246)

Комментарий исходника

```
Returns the version of the toolset
```

<a id="sym-333257"></a>

## UE::ToolsetRegistry::FFunctionLibraryToolset::GetToolsetClass

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/FunctionLibraryToolset.h, строка 39 · function

```
UClass * UE::ToolsetRegistry::FFunctionLibraryToolset::GetToolsetClass() const
```

Возвращает результат ToolsetClass.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–39

```
39 Возвращает ToolsetClass.Get()
```

<a id="sym-333258"></a>

## UE::ToolsetRegistry::FFunctionLibraryToolset::GetToolsetDescription

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/FunctionLibraryToolset.h, строка 43 · function

```
FString UE::ToolsetRegistry::FFunctionLibraryToolset::GetToolsetDescription() const
```

AST · строки 43–51

```
45 Объявляет — const TStrongObjectPtr<UClass> Pinned = ToolsetClass.Pin();
46 Если (Pinned)
48   Возвращает Pinned->GetToolTipText().ToString()
50 Возвращает FString()
```

<a id="sym-333259"></a>

## UE::ToolsetRegistry::FFunctionLibraryToolset::GetToolNames

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/FunctionLibraryToolset.h, строка 53 · prototype

```
TArray<FString> UE::ToolsetRegistry::FFunctionLibraryToolset::GetToolNames() const
```

[Разбор связанной реализации](symbols-0334.md#sym-333251)

<a id="sym-333260"></a>

## UE::ToolsetRegistry::FFunctionLibraryToolset::HasValidTools

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/FunctionLibraryToolset.h, строка 56 · prototype

```
bool UE::ToolsetRegistry::FFunctionLibraryToolset::HasValidTools() const
```

[Разбор связанной реализации](symbols-0334.md#sym-333252)

Комментарий исходника

```
Whether the toolset has a valid set of tools.
```

<a id="sym-333261"></a>

## UE::ToolsetRegistry::FFunctionLibraryToolset::GetToolsetClassName

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/FunctionLibraryToolset.h, строка 59 · prototype

```
FString UE::ToolsetRegistry::FFunctionLibraryToolset::GetToolsetClassName(const UClass * InClass)
```

[Разбор связанной реализации](symbols-0334.md#sym-333253)

Комментарий исходника

```
Get qualified name for toolset class.
```

<a id="sym-333262"></a>

## UE::ToolsetRegistry::FFunctionLibraryToolset::ExecuteToolInternal

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/FunctionLibraryToolset.h, строка 64 · prototype

```
TFuture<TValueOrError<FString,FString>> UE::ToolsetRegistry::FFunctionLibraryToolset::ExecuteToolInternal(const FString & ToolName,const FString & JsonInput)
```

[Разбор связанной реализации](symbols-0334.md#sym-333249)

Комментарий исходника

```
Executes a tool with the given name and JSON input, returning a future with the JSON
output.
```

<a id="sym-333263"></a>

## UE::ToolsetRegistry::FFunctionLibraryToolset::GetJsonSchemaInternal

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/FunctionLibraryToolset.h, строка 68 · prototype

```
FString UE::ToolsetRegistry::FFunctionLibraryToolset::GetJsonSchemaInternal() const
```

[Разбор связанной реализации](symbols-0334.md#sym-333245)

Комментарий исходника

```
Returns the JSON schema for the toolset
```

<a id="sym-333264"></a>

## UE::ToolsetRegistry::FFunctionLibraryToolset::GenerateSchema

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/FunctionLibraryToolset.h, строка 82 · prototype

```
TSharedPtr<FJsonObject> UE::ToolsetRegistry::FFunctionLibraryToolset::GenerateSchema() const
```

[Разбор связанной реализации](symbols-0334.md#sym-333247)

Комментарий исходника

```
Generate schema from reflection data.
```

<a id="sym-333265"></a>

## UE::ToolsetRegistry::FFunctionLibraryToolset::GenerateToolCallObjects

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/FunctionLibraryToolset.h, строка 85 · prototype

```
void UE::ToolsetRegistry::FFunctionLibraryToolset::GenerateToolCallObjects()
```

[Разбор связанной реализации](symbols-0334.md#sym-333248)

Комментарий исходника

```
Generate Tools list.
```

<a id="sym-333266"></a>

## UE::ToolsetRegistry::__anon586381450111::IsGuidProperty

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/GuidConverter.cpp, строка 18 · function

```
bool UE::ToolsetRegistry::__anon586381450111::IsGuidProperty(TNotNull<const FProperty * > Property)
```

AST · строки 18–22

```
20 Объявляет — const FStructProperty* StructProperty = CastField<FStructProperty>(Property);
21 Возвращает StructProperty && StructProperty->Struct == TBaseStructure<FGuid>::Get()
```

<a id="sym-333267"></a>

## UE::ToolsetRegistry::FToolsetGuidConverter::GetName

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/GuidConverter.cpp, строка 25 · function

```
FString UE::ToolsetRegistry::FToolsetGuidConverter::GetName() const
```

AST · строки 25–29

```
27 Объявляет — static FString Name(TEXT("GuidConverter"));
28 Возвращает Name
```

<a id="sym-333268"></a>

## UE::ToolsetRegistry::FToolsetGuidConverter::CanConvertProperty

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/GuidConverter.cpp, строка 31 · function

```
bool UE::ToolsetRegistry::FToolsetGuidConverter::CanConvertProperty(TNotNull<const FProperty * > Property)
```

Возвращает результат IsGuidProperty с аргументами Property. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–34

```
33 Возвращает IsGuidProperty(Property)
```

<a id="sym-333269"></a>

## UE::ToolsetRegistry::FToolsetGuidConverter::PropertyToJsonSchema

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/GuidConverter.cpp, строка 36 · function

```
TSharedPtr<FJsonObject> UE::ToolsetRegistry::FToolsetGuidConverter::PropertyToJsonSchema(TNotNull<const FProperty * > Property)
```

AST · строки 36–44

```
38 Объявляет — TSharedPtr<FJsonObject> Schema = MakeShared<FJsonObject>();
39 Вызывает Schema->SetStringField(TEXT("type"), TEXT("string"))
40 Вызывает Schema->SetStringField(TEXT("description"), TEXT("Globally unique identifier in 8-4-4-4-12 hyphenated form, e.g. \"E05FCC13-4D37-9D7A-E238-83859F29AD74\"."))
42 Вызывает Schema->SetStringField(TEXT("pattern"), TEXT("^[0-9A-Fa-f]{8}-[0-9A-Fa-f]{4}-[0-9A-Fa-f]{4}-[0-9A-Fa-f]{4}-[0-9A-Fa-f]{12}$"))
43 Возвращает Schema
```

<a id="sym-333270"></a>

## UE::ToolsetRegistry::FToolsetGuidConverter::PropertyToDefault

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/GuidConverter.cpp, строка 46 · function

```
TSharedPtr<FJsonValue> UE::ToolsetRegistry::FToolsetGuidConverter::PropertyToDefault(TNotNull<const FProperty * > Property,const FString & DefaultString)
```

AST · строки 46–59

```
48 Объявляет — FGuid DefaultGuid;
49 Если (!DefaultString.IsEmpty())
51   Если (Property->ImportText_Direct(*DefaultString, &DefaultGuid, nullptr, PPF_None) == nullptr)
53     Вызывает UE_LOGF(LogToolsetRegistry, Warning, "Failed to parse default GUID '%ls' for property '%ls'; using zero GUID.", *DefaultString, *Property->GetName())
58 Возвращает MakeShared<FJsonValueString>(DefaultGuid.ToString(EGuidFormats::DigitsWithHyphens))
```

<a id="sym-333271"></a>

## UE::ToolsetRegistry::FToolsetGuidConverter::PropertyToJsonData

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/GuidConverter.cpp, строка 61 · function

```
TSharedPtr<FJsonValue> UE::ToolsetRegistry::FToolsetGuidConverter::PropertyToJsonData(TNotNull<FProperty * > Property,const void * Value)
```

AST · строки 61–65

```
63 Объявляет — const FGuid& Guid = *static_cast<const FGuid*>(Value);
64 Возвращает MakeShared<FJsonValueString>(Guid.ToString(EGuidFormats::DigitsWithHyphens))
```

<a id="sym-333272"></a>

## UE::ToolsetRegistry::FToolsetGuidConverter::JsonDataToProperty

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/GuidConverter.cpp, строка 67 · function

```
bool UE::ToolsetRegistry::FToolsetGuidConverter::JsonDataToProperty(const TSharedPtr<FJsonValue> & JsonValue,TNotNull<FProperty * > Property,void * OutValue,UObject * Outer)
```

AST · строки 67–92

```
69 Если (!JsonValue.IsValid())
71   Вызывает UKismetSystemLibrary::RaiseScriptError(FString::Printf( TEXT("null JSON value for property '%s'"), *Property->GetName()))
73   Возвращает true
76 Если (JsonValue->Type == EJson::String)
78   Объявляет — FGuid ParsedGuid;
79   Если (FGuid::ParseExact(JsonValue->AsString(), EGuidFormats::DigitsWithHyphens, ParsedGuid))
81     Записывает в *static_cast<FGuid*>(OutValue) значение ParsedGuid
82     Возвращает true
86 Вызывает UKismetSystemLibrary::RaiseScriptError(FString::Printf( TEXT("'%s' is not a valid 8-4-4-4-12 hyphenated GUID for property '%s'"), *Internal::JsonToString(JsonValue.ToSharedRef()), *Property->GetName()))
91 Возвращает true
```

<a id="sym-333273"></a>

## UE::ToolsetRegistry::FToolsetGuidConverter::GetName

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/GuidConverter.h, строка 21 · prototype

```
FString UE::ToolsetRegistry::FToolsetGuidConverter::GetName() const
```

[Разбор связанной реализации](symbols-0334.md#sym-333267)

<a id="sym-333274"></a>

## UE::ToolsetRegistry::FToolsetGuidConverter::CanConvertProperty

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/GuidConverter.h, строка 23 · prototype

```
bool UE::ToolsetRegistry::FToolsetGuidConverter::CanConvertProperty(TNotNull<const FProperty * > Property)
```

[Разбор связанной реализации](symbols-0334.md#sym-333268)

<a id="sym-333275"></a>

## UE::ToolsetRegistry::FToolsetGuidConverter::PropertyToJsonSchema

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/GuidConverter.h, строка 25 · prototype

```
TSharedPtr<FJsonObject> UE::ToolsetRegistry::FToolsetGuidConverter::PropertyToJsonSchema(TNotNull<const FProperty * > Property)
```

[Разбор связанной реализации](symbols-0334.md#sym-333269)

<a id="sym-333276"></a>

## UE::ToolsetRegistry::FToolsetGuidConverter::PropertyToDefault

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/GuidConverter.h, строка 28 · prototype

```
TSharedPtr<FJsonValue> UE::ToolsetRegistry::FToolsetGuidConverter::PropertyToDefault(TNotNull<const FProperty * > Property,const FString & DefaultString)
```

[Разбор связанной реализации](symbols-0334.md#sym-333270)

<a id="sym-333277"></a>

## UE::ToolsetRegistry::FToolsetGuidConverter::PropertyToJsonData

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/GuidConverter.h, строка 31 · prototype

```
TSharedPtr<FJsonValue> UE::ToolsetRegistry::FToolsetGuidConverter::PropertyToJsonData(TNotNull<FProperty * > Property,const void * Value)
```

[Разбор связанной реализации](symbols-0334.md#sym-333271)

<a id="sym-333278"></a>

## UE::ToolsetRegistry::FToolsetGuidConverter::JsonDataToProperty

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/GuidConverter.h, строка 34 · prototype

```
bool UE::ToolsetRegistry::FToolsetGuidConverter::JsonDataToProperty(const TSharedPtr<FJsonValue> & JsonValue,TNotNull<FProperty * > Property,void * OutValue,UObject * Outer)
```

[Разбор связанной реализации](symbols-0334.md#sym-333272)

<a id="sym-333279"></a>

## UE::ToolsetRegistry::Internal::JsonStringToJsonObject

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/JsonConversion.cpp, строка 14 · function

```
TSharedPtr<FJsonObject> UE::ToolsetRegistry::Internal::JsonStringToJsonObject(const FString & JsonString)
```

AST · строки 14–28

```
16 Объявляет — TSharedPtr<FJsonObject> ReturnJsonObject;
17 Если (!JsonString.IsEmpty())
19   Объявляет — const TSharedRef<TJsonReader<>> JsonReader = TJsonReaderFactory<>::Create(JsonString);
21   Объявляет — TSharedPtr<FJsonObject> JsonObject;
22   Если (FJsonSerializer::Deserialize(JsonReader, JsonObject))
24     Записывает в ReturnJsonObject значение JsonObject
27 Возвращает ReturnJsonObject
```

<a id="sym-333280"></a>

## UE::ToolsetRegistry::Internal::JsonObjectOrEmpty

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/JsonConversion.cpp, строка 30 · function

```
TSharedRef<FJsonObject> UE::ToolsetRegistry::Internal::JsonObjectOrEmpty(TSharedPtr<FJsonObject> JsonObject)
```

AST · строки 30–33

```
32 Возвращает JsonObject ? JsonObject.ToSharedRef() : MakeShared<FJsonObject>()
```

<a id="sym-333281"></a>

## UE::ToolsetRegistry::Internal::JsonStringToJsonValue

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/JsonConversion.cpp, строка 35 · function

```
TSharedPtr<FJsonValue> UE::ToolsetRegistry::Internal::JsonStringToJsonValue(const FString & JsonString)
```

AST · строки 35–52

```
39 Объявляет — TSharedPtr<FJsonValue> ReturnJsonValue;
40 Если (!JsonString.IsEmpty())
42   Объявляет — static const FString Key = TEXT("__key");
43   Объявляет — TSharedPtr<FJsonObject> JsonObject = JsonStringToJsonObject( FString::Printf(TEXT(R"json({"%s": %s})json"), *Key, *JsonString));
46   Если (JsonObject)
48     Записывает в ReturnJsonValue значение JsonObject->Values.FindAndRemoveChecked(*Key)
51 Возвращает ReturnJsonValue
```

<a id="sym-333282"></a>

## UE::ToolsetRegistry::Internal::__anonf87bf6a40111::WithJsonWriter

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/JsonConversion.cpp, строка 60 · function

```
FString UE::ToolsetRegistry::Internal::__anonf87bf6a40111::WithJsonWriter(TFunction<void (TSharedRef<FJsonWriter>)> Apply)
```

AST · строки 60–66

```
62 Объявляет — FString JsonString;
63 Объявляет — TSharedRef<FJsonWriter> JsonWriter = FJsonWriterFactory::Create(&JsonString);
64 Вызывает Apply(JsonWriter)
65 Возвращает JsonString
```

<a id="sym-333283"></a>

## UE::ToolsetRegistry::Internal::JsonToString

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/JsonConversion.cpp, строка 69 · function

```
FString UE::ToolsetRegistry::Internal::JsonToString(const TSharedRef<FJsonObject> JsonObject)
```

AST · строки 69–76

```
71 Возвращает WithJsonWriter( [JsonObject](auto JsonWriter) -> void { FJsonSerializer::Serialize(JsonObject, JsonWriter); })
```

<a id="sym-333284"></a>

## UE::ToolsetRegistry::Internal::JsonToString::__anonf87bf6a40202

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/JsonConversion.cpp, строка 73 · function

```
void UE::ToolsetRegistry::Internal::JsonToString::__anonf87bf6a40202(auto JsonWriter)
```

Лямбда AST · строки 73–75

```
72 Захват лямбды — [JsonObject]
74 Вызывает FJsonSerializer::Serialize(JsonObject, JsonWriter)
```

<a id="sym-333285"></a>

## UE::ToolsetRegistry::Internal::JsonToString

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/JsonConversion.cpp, строка 78 · function

```
FString UE::ToolsetRegistry::Internal::JsonToString(const TSharedRef<FJsonValue> JsonValue)
```

AST · строки 78–86

```
80 Объявляет — FString JsonString = WithJsonWriter( [JsonValue](auto JsonWriter) -> void { FJsonSerializer::Serialize(JsonValue, TEXT(""), JsonWriter); });
85 Возвращает JsonString
```

<a id="sym-333286"></a>

## UE::ToolsetRegistry::Internal::JsonToString::__anonf87bf6a40302

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/JsonConversion.cpp, строка 82 · function

```
void UE::ToolsetRegistry::Internal::JsonToString::__anonf87bf6a40302(auto JsonWriter)
```

Лямбда AST · строки 82–84

```
81 Захват лямбды — [JsonValue]
83 Вызывает FJsonSerializer::Serialize(JsonValue, TEXT(""), JsonWriter)
```

<a id="sym-333287"></a>

## UE::ToolsetRegistry::Internal::JsonStringToJsonObject

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/JsonConversion.h, строка 13 · prototype

```
TSharedPtr<FJsonObject> UE::ToolsetRegistry::Internal::JsonStringToJsonObject(const FString & JsonString)
```

[Разбор связанной реализации](symbols-0334.md#sym-333279)

Комментарий исходника

```
Convert a JSON string to a JSON object or return a null pointer if the string cannot be
parsed or isn't an object.
```

<a id="sym-333288"></a>

## UE::ToolsetRegistry::Internal::JsonObjectOrEmpty

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/JsonConversion.h, строка 16 · prototype

```
TSharedRef<FJsonObject> UE::ToolsetRegistry::Internal::JsonObjectOrEmpty(TSharedPtr<FJsonObject> JsonObject)
```

[Разбор связанной реализации](symbols-0334.md#sym-333280)

Комментарий исходника

```
Return either the provided JSON object or return an empty object.
```

<a id="sym-333289"></a>

## UE::ToolsetRegistry::Internal::JsonStringToJsonValue

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/JsonConversion.h, строка 20 · prototype

```
TSharedPtr<FJsonValue> UE::ToolsetRegistry::Internal::JsonStringToJsonValue(const FString & JsonString)
```

[Разбор связанной реализации](symbols-0334.md#sym-333281)

Комментарий исходника

```
Convert a JSON string to a JSON value or return a null pointer if the string cannot be
parsed.
```

<a id="sym-333290"></a>

## UE::ToolsetRegistry::Internal::JsonToString

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/JsonConversion.h, строка 23 · prototype

```
FString UE::ToolsetRegistry::Internal::JsonToString(const TSharedRef<FJsonObject> JsonObject)
```

[Разбор связанной реализации](symbols-0334.md#sym-333283)

Комментарий исходника

```
Convert a JSON object to a string.
```

<a id="sym-333291"></a>

## UE::ToolsetRegistry::Internal::JsonToString

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/JsonConversion.h, строка 26 · prototype

```
FString UE::ToolsetRegistry::Internal::JsonToString(const TSharedRef<FJsonValue> JsonValue)
```

[Разбор связанной реализации](symbols-0334.md#sym-333285)

Комментарий исходника

```
Convert a JSON value to a string.
```

<a id="sym-333292"></a>

## UE::ToolsetRegistry::Internal::__anon9ad8dc8f0111::FindJsonSchemaTypeName

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/JsonSchema.cpp, строка 31 · function

```
FString UE::ToolsetRegistry::Internal::__anon9ad8dc8f0111::FindJsonSchemaTypeName(EJson Type)
```

AST · строки 31–45

```
33 Вызывает check(Type != EJson::None)
34 Объявляет — FString Name;
35 Цикл — for (int I = 0; I < UE_ARRAY_COUNT(JsonSchemaTypeNames); ++I)
37   Объявляет — const auto& JsonSchemaTypeName = JsonSchemaTypeNames[I];
38   Если (Type == JsonSchemaTypeName.Type)
40     Записывает в Name значение JsonSchemaTypeName.Name
41     Выходит из ближайшего цикла или switch — break;
44 Возвращает Name
```

<a id="sym-333293"></a>

## UE::ToolsetRegistry::Internal::CreateJsonSchema

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/JsonSchema.cpp, строка 48 · function

```
TSharedRef<FJsonObject> UE::ToolsetRegistry::Internal::CreateJsonSchema(const FString & Description,EJson Type,const TSharedPtr<FJsonObject> Properties)
```

AST · строки 48–63

```
52 Объявляет — FString TypeName = FindJsonSchemaTypeName(Type);
53 Вызывает check(!TypeName.IsEmpty())
54 Вызывает check(!Properties || Type == EJson::Object)
55 Объявляет — TSharedRef<FJsonObject> Schema = MakeShared<FJsonObject>();
56 Вызывает Schema->SetStringField(JsonSchemaDescriptionFieldName, Description)
57 Вызывает Schema->SetStringField(JsonSchemaTypeFieldName, TypeName)
58 Если (Properties)
60   Вызывает Schema->SetObjectField(JsonSchemaPropertiesFieldName, Properties)
62 Возвращает Schema
```

<a id="sym-333294"></a>

## UE::ToolsetRegistry::Internal::CreateJsonSchema

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/JsonSchema.h, строка 29 · prototype

```
TSharedRef<FJsonObject> UE::ToolsetRegistry::Internal::CreateJsonSchema(const FString & Description,EJson Type,const TSharedPtr<FJsonObject> Properties=TSharedPtr<FJsonObject> ())
```

[Разбор связанной реализации](symbols-0334.md#sym-333293)

Комментарий исходника

```
Create a minimal JSON schema.

See https://json-schema.org/

This is intended to be used to create very simple schemas, if we need something that
supports building arbitrary schemas we should probably turn this into a object that
implements a builder pattern.

Users still need to create constraints like:
* Set the "items" or "prefixItems" field for arrays.
* Manually create the properties object to define object fields.

@param Description is the description of the schema.
@param Type is the schema's type.
@param Properties specifies the schemas for object fields when Type is EJson::Object.

@returns JSON schema object.
```

<a id="sym-333295"></a>

## UE::ToolsetRegistry::FJsonValueOrError::ToJsonObject

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/JsonValueOrError.cpp, строка 23 · function

```
TSharedRef<FJsonObject> UE::ToolsetRegistry::FJsonValueOrError::ToJsonObject(const FJsonValueOrErrorSchemaDescriptor & Descriptor) const
```

AST · строки 23–42

```
26 Объявляет — TSharedRef<FJsonObject> JsonObject = MakeShared<FJsonObject>();
27 Если (HasError())
29   Вызывает JsonObject->SetStringField(Descriptor.ErrorFieldName, GetError())
31 Иначе
34   Вызывает check(HasValue())
35   Объявляет — TSharedPtr<FJsonValue> JsonValue = GetValue();
37   Вызывает JsonObject->SetField( Descriptor.ValueFieldName, JsonValue ? JsonValue : MakeShared<FJsonValueNull>())
41 Возвращает JsonObject
```

<a id="sym-333296"></a>

## UE::ToolsetRegistry::FJsonValueOrError::ToJsonString

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/JsonValueOrError.cpp, строка 44 · function

```
FString UE::ToolsetRegistry::FJsonValueOrError::ToJsonString(const FJsonValueOrErrorSchemaDescriptor & Descriptor) const
```

AST · строки 44–48

```
47 Возвращает UE::ToolsetRegistry::Internal::JsonToString(ToJsonObject(Descriptor))
```

<a id="sym-333297"></a>

## UE::ToolsetRegistry::FJsonValueOrError::GetJsonSchema

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/JsonValueOrError.cpp, строка 50 · function

```
TSharedRef<FJsonObject> UE::ToolsetRegistry::FJsonValueOrError::GetJsonSchema(TSharedPtr<FJsonObject> ValueSchema,const FJsonValueOrErrorSchemaDescriptor & Descriptor)
```

AST · строки 50–72

```
55 Объявляет — TSharedRef<FJsonObject> Properties = MakeShared<FJsonObject>();
56 Вызывает Properties->SetObjectField( Descriptor.ValueFieldName, // Use "null" as the value's type if it has no schema. ValueSchema ? ValueSchema : Internal::CreateJsonSchema(Descriptor.NullValueFieldDescription, EJson::Null))
62 Вызывает Properties->SetObjectField( Descriptor.ErrorFieldName, Internal::CreateJsonSchema( Descriptor.ErrorFieldDescription, EJson::String))
68 Объявляет — TSharedRef<FJsonObject> Schema = Internal::CreateJsonSchema( Descriptor.ObjectDescription, EJson::Object, Properties);
71 Возвращает Schema
```

<a id="sym-333298"></a>

## UE::ToolsetRegistry::FJsonValueOrError::FromJsonStringOrError

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/JsonValueOrError.cpp, строка 74 · function

```
FJsonValueOrError UE::ToolsetRegistry::FJsonValueOrError::FromJsonStringOrError(const TValueOrError<FString,FString> & JsonStringOrError)
```

AST · строки 74–91

```
77 Если (JsonStringOrError.HasError())
79   Возвращает MakeError(JsonStringOrError.GetError())
81 Вызывает check(JsonStringOrError.HasValue())
82 Объявляет — const FString& JsonValueString = JsonStringOrError.GetValue();
83 Объявляет — TSharedPtr<FJsonValue> JsonValue = UE::ToolsetRegistry::Internal::JsonStringToJsonValue(JsonValueString);
85 Если (!JsonValue)
87   Возвращает MakeError( FString::Printf(TEXT("Failed to parse JSON result '%s'"), *JsonValueString))
90 Возвращает MakeValue(JsonValue)
```

<a id="sym-333299"></a>

## FToolsetRegistryModule::StartupModule

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/Module.cpp, строка 16 · function

```
void FToolsetRegistryModule::StartupModule()
```

AST · строки 16–18

```
17 Пустое тело функции.
```

<a id="sym-333300"></a>

## FToolsetRegistryModule::ShutdownModule

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/Module.cpp, строка 21 · function

```
void FToolsetRegistryModule::ShutdownModule()
```

AST · строки 21–24

```
22 Пустое тело функции.
```

<a id="sym-333301"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/Module.cpp, строка 28 · prototype

```
IMPLEMENT_MODULE(FToolsetRegistryModule,ToolsetRegistry)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-333302"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/Module.cpp, строка 29 · prototype

```
DEFINE_LOG_CATEGORY(LogToolsetRegistry)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-333303"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/Module.h, строка 12 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogToolsetRegistry,Log,Log)
```

[Одноимённые определения макроса](macros.md#macro-328)

Комментарий исходника

```

FToolsetRegistryModule
```

<a id="sym-333304"></a>

## FToolsetRegistryModule::StartupModule

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/Module.h, строка 19 · prototype

```
void FToolsetRegistryModule::StartupModule()
```

[Разбор связанной реализации](symbols-0334.md#sym-333299)

Комментарий исходника

```
IModuleInterface interface
```

<a id="sym-333305"></a>

## FToolsetRegistryModule::ShutdownModule

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/Module.h, строка 20 · prototype

```
void FToolsetRegistryModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0334.md#sym-333300)

<a id="sym-333306"></a>

## UE::ToolsetRegistry::Internal::MakeNamePattern

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/NamePatternFilter.cpp, строка 7 · function

```
FRegexPattern UE::ToolsetRegistry::Internal::MakeNamePattern(const FString & Pattern)
```

AST · строки 7–14

```
9 Если (Pattern.Len() > 2 && Pattern.StartsWith(TEXT("/")) && Pattern.EndsWith(TEXT("/")))
11   Возвращает FRegexPattern(Pattern.Mid(1, Pattern.Len() - 2))
13 Возвращает FRegexPattern(TEXT("(?i)\\Q") + Pattern + TEXT("\\E"))
```

<a id="sym-333307"></a>

## UE::ToolsetRegistry::Internal::CompilePatterns

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/NamePatternFilter.cpp, строка 16 · function

```
TArray<FRegexPattern> UE::ToolsetRegistry::Internal::CompilePatterns(const TArray<FString> & PatternStrings)
```

AST · строки 16–25

```
18 Объявляет — TArray<FRegexPattern> Compiled;
19 Вызывает Compiled.Reserve(PatternStrings.Num())
20 Перебор — for (const FString& P : PatternStrings)
22   Вызывает Compiled.Add(MakeNamePattern(P))
24 Возвращает Compiled
```

<a id="sym-333308"></a>

## UE::ToolsetRegistry::Internal::IsNameAllowed

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/NamePatternFilter.cpp, строка 27 · function

```
bool UE::ToolsetRegistry::Internal::IsNameAllowed(const FString & Name,const TArray<FRegexPattern> & BlockPatterns,const TArray<FRegexPattern> & AllowPatterns)
```

AST · строки 27–51

```
33 Перебор — for (const FRegexPattern& Pattern : BlockPatterns)
35   Объявляет — FRegexMatcher Matcher(Pattern, Name);
36   Если (Matcher.FindNext())
38     Возвращает false
42 Перебор — for (const FRegexPattern& Pattern : AllowPatterns)
44   Объявляет — FRegexMatcher Matcher(Pattern, Name);
45   Если (Matcher.FindNext())
47     Возвращает true
50 Возвращает AllowPatterns.IsEmpty()
```

<a id="sym-333309"></a>

## UE::ToolsetRegistry::Internal::MakeNamePattern

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/NamePatternFilter.h, строка 14 · prototype

```
FRegexPattern UE::ToolsetRegistry::Internal::MakeNamePattern(const FString & Pattern)
```

[Разбор связанной реализации](symbols-0334.md#sym-333306)

Комментарий исходника

```
Compile a name-matching pattern. Patterns enclosed in forward slashes
(e.g., /^Foo.*/) are treated as regular expressions; all other patterns are
matched as case-insensitive substrings.
```

<a id="sym-333310"></a>

## UE::ToolsetRegistry::Internal::CompilePatterns

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/NamePatternFilter.h, строка 17 · prototype

```
TArray<FRegexPattern> UE::ToolsetRegistry::Internal::CompilePatterns(const TArray<FString> & PatternStrings)
```

[Разбор связанной реализации](symbols-0334.md#sym-333307)

Комментарий исходника

```
Compile a list of pattern strings into FRegexPattern objects.
```

<a id="sym-333311"></a>

## UE::ToolsetRegistry::Internal::IsNameAllowed

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/NamePatternFilter.h, строка 22 · prototype

```
bool UE::ToolsetRegistry::Internal::IsNameAllowed(const FString & Name,const TArray<FRegexPattern> & BlockPatterns,const TArray<FRegexPattern> & AllowPatterns)
```

[Разбор связанной реализации](symbols-0334.md#sym-333308)

Комментарий исходника

```
Returns true if Name passes the given block/allow filters. Block always wins.
An empty allow-list permits any name that isn't blocked; a non-empty allow-list
requires the name to match at least one allow pattern.
```

<a id="sym-333312"></a>

## UE::ToolsetRegistry::__anonb7a3485b0111::FunctionInputParamsJsonToValidJsonObject

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ObjectFunctionToolCall.cpp, строка 28 · function

```
TSharedRef<FJsonObject> UE::ToolsetRegistry::__anonb7a3485b0111::FunctionInputParamsJsonToValidJsonObject(const TOptional<FObjectFunctionToolCall::FFunctionInputParamsJson> & FunctionInputParamsJson)
```

AST · строки 28–52

```
32 Если (FunctionInputParamsJson.IsSet())
34   Если (FunctionInputParamsJson->IsType<TSharedPtr<FJsonObject>>())
38     Объявляет — const TSharedPtr<FJsonObject> OriginalJsonObject = FunctionInputParamsJson->Get<TSharedPtr<FJsonObject>>();
40     Возвращает OriginalJsonObject ? MakeShared<FJsonObject>(*OriginalJsonObject) : MakeShared<FJsonObject>()
44   Иначе
46     Возвращает JsonObjectOrEmpty( JsonStringToJsonObject(FunctionInputParamsJson->Get<FString>()))
51 Возвращает MakeShared<FJsonObject>()
```

<a id="sym-333313"></a>

## UE::ToolsetRegistry::__anonb7a3485b0111::GetWorld

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ObjectFunctionToolCall.cpp, строка 54 · function

```
UWorld * UE::ToolsetRegistry::__anonb7a3485b0111::GetWorld()
```

AST · строки 54–69

```
56 Если (GEngine)
58   Перебор — for (const FWorldContext& WorldContext : GEngine->GetWorldContexts())
60     Если (WorldContext.WorldType == EWorldType::Game || WorldContext.WorldType == EWorldType::PIE)
63       Возвращает WorldContext.World()
68 Возвращает nullptr
```

<a id="sym-333314"></a>

## UE::ToolsetRegistry::__anonb7a3485b0111::MaybeSetWorldContextPropertyInFrameMemory

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ObjectFunctionToolCall.cpp, строка 71 · function

```
void UE::ToolsetRegistry::__anonb7a3485b0111::MaybeSetWorldContextPropertyInFrameMemory(const UFunction * Function,uint8 * FrameMemory)
```

AST · строки 71–91

```
74 Объявляет — const FName WorldContextKey(TEXT("WorldContext"));
75 Объявляет — const FName WorldContextParamName = Function->HasMetaData(WorldContextKey) ? FName(*Function->GetMetaData(WorldContextKey)) : FName(TEXT("WorldContextObject"));
80 Если (FProperty* WorldContextProperty = Function->FindPropertyByName(WorldContextParamName))
83   Объявляет — UWorld* World = GetWorld();
84   Объявляет — FObjectPropertyBase* ObjectProperty = CastField<FObjectPropertyBase>(WorldContextProperty);
86   Если (ObjectProperty && World)
88     Вызывает ObjectProperty->SetObjectPropertyValue_InContainer(FrameMemory, World)
```

<a id="sym-333315"></a>

## UE::ToolsetRegistry::__anonb7a3485b0111::AreAllRequiredFunctionInputParamsProvided

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ObjectFunctionToolCall.cpp, строка 105 · function

```
bool UE::ToolsetRegistry::__anonb7a3485b0111::AreAllRequiredFunctionInputParamsProvided(const FString & FunctionDebugName,const TSharedRef<FJsonObject> & FunctionInputParamsJsonObject,const TSharedRef<FJsonObject> & FunctionSchemaInputSchemaJsonObject,FString * OutErrorString=nullptr)
```

AST · строки 105–167

```
114 Объявляет — TArray<FString> RequiredParamNames;
115 Вызывает FunctionSchemaInputSchemaJsonObject->TryGetStringArrayField( TEXT("required"), RequiredParamNames)
118 Если (!RequiredParamNames.IsEmpty() && FunctionInputParamsJsonObject->Values.IsEmpty())
123   Если (OutErrorString)
125     Записывает в *OutErrorString значение FString::Printf(TEXT( "Function \"%s\", " "input params are required by the function input schema Json, " "but incoming function input params Json is empty.\n" "Function schema Json -\n" "%s"), *FunctionDebugName, *JsonToString(FunctionSchemaInputSchemaJsonObject))
135   Возвращает false
138 Перебор — for (const FString& RequiredParamName : RequiredParamNames)
140   Если (!FunctionInputParamsJsonObject->HasField(*RequiredParamName))
144     Если (OutErrorString)
146       Записывает в *OutErrorString значение FString::Printf(TEXT( "Function \"%s\", " "input param \"%s\" is required by the function input schema " "Json, but is missing from the incoming function input params " "Json.\n" "Function schema Json -\n" "%s\n" "Function input params Json -\n" "%s"), *FunctionDebugName, *RequiredParamName, *JsonToString(FunctionSchemaInputSchemaJsonObject), *JsonToString(FunctionInputParamsJsonObject))
161     Возвращает false
166 Возвращает true
```

<a id="sym-333316"></a>

## UE::ToolsetRegistry::__anonb7a3485b0111::ProvideDefaultsForMissingFunctionInputParams

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ObjectFunctionToolCall.cpp, строка 187 · function

```
bool UE::ToolsetRegistry::__anonb7a3485b0111::ProvideDefaultsForMissingFunctionInputParams(const FString & FunctionDebugName,const TSharedRef<FJsonObject> & FunctionInputParamsJsonObject,const TSharedRef<FJsonObject> & FunctionSchemaInputSchemaJsonObject,FString * OutErrorString=nullptr)
```

AST · строки 187–253

```
193 Если (const TSharedPtr<FJsonObject>* InputPropertiesJsonObject; FunctionSchemaInputSchemaJsonObject->TryGetObjectField( TEXT("properties"), InputPropertiesJsonObject))
197   Перебор — for (const auto& Pair : (*InputPropertiesJsonObject)->Values)
199     Объявляет — const auto& InputParamPropertyName = Pair.Key;
201     Объявляет — const TSharedPtr<FJsonObject>& InputPropertyJsonObject = Pair.Value->AsObject();
203     Если (!InputPropertyJsonObject)
207       Если (OutErrorString)
209         Записывает в *OutErrorString значение FString::Printf(TEXT( "Function \"%s\", " "input param \"%s\" has no Json object field in input params.\n" "Function input params Json -\n" "%s"), *FunctionDebugName, *InputParamPropertyName, *JsonToString(FunctionInputParamsJsonObject))
219       Возвращает false
222     Если (!FunctionInputParamsJsonObject->HasField(*InputParamPropertyName))
224       Объявляет — const TSharedPtr<FJsonValue> InputPropertyDefaultJsonValue = InputPropertyJsonObject->TryGetField(TEXT("default"));
227       Если (!InputPropertyDefaultJsonValue)
231         Если (OutErrorString)
233           Записывает в *OutErrorString значение FString::Printf(TEXT( "Function \"%s\", " "input param \"%s\" needs a default value." "Function input params Json -\n" "%s"), *FunctionDebugName, *InputParamPropertyName, *JsonToString(FunctionInputParamsJsonObject))
243         Возвращает false
246       Вызывает FunctionInputParamsJsonObject->SetField(*InputParamPropertyName, InputPropertyDefaultJsonValue)
252 Возвращает true
```

<a id="sym-333317"></a>

## UE::ToolsetRegistry::__anonb7a3485b0211::IsLiveAndCurrent

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ObjectFunctionToolCall.cpp, строка 266 · function

```
bool UE::ToolsetRegistry::__anonb7a3485b0211::IsLiveAndCurrent(const UObject * Obj)
```

AST · строки 266–286

```
268 Если (!Obj || Obj->HasAnyFlags(RF_NewerVersionExists))
270   Возвращает false
272 Объявляет — const UClass* RelevantClass = nullptr;
273 Если (const UFunction* AsFunc = Cast<UFunction>(Obj))
275   Записывает в RelevantClass значение AsFunc->GetOwnerClass()
277 Иначе
277   Если (const UClass* AsClass = Cast<UClass>(Obj))
279     Записывает в RelevantClass значение AsClass
281   Иначе
283     Записывает в RelevantClass значение Obj->GetClass()
285 Возвращает !RelevantClass || !RelevantClass->HasAnyClassFlags(CLASS_NewerVersionExists)
```

<a id="sym-333318"></a>

## UE::ToolsetRegistry::FObjectFunctionToolCall::FObjectFunctionToolCall

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ObjectFunctionToolCall.cpp, строка 289 · function

```
UE::ToolsetRegistry::FObjectFunctionToolCall::FObjectFunctionToolCall(TNotNull<UObject * > InInstanceObject,TNotNull<UFunction * > InFunction)
```

AST · строки 289–297

```
290 Инициализирует — : InstanceObject(InInstanceObject), Function(InFunction), FunctionName(InFunction->GetName())
295 Записывает в FunctionSchemaJsonObject значение ToolsetJson::StructToJsonSchema(InFunction)
296 Вызывает check(FunctionSchemaJsonObject)
```

<a id="sym-333319"></a>

## UE::ToolsetRegistry::FObjectFunctionToolCall::GetFunction

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ObjectFunctionToolCall.cpp, строка 299 · function

```
const UFunction * UE::ToolsetRegistry::FObjectFunctionToolCall::GetFunction() const
```

AST · строки 299–303

```
301 Объявляет — UFunction* F = Function.Get();
302 Возвращает IsLiveAndCurrent(F) ? F : nullptr
```

<a id="sym-333320"></a>

## UE::ToolsetRegistry::FObjectFunctionToolCall::Create

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ObjectFunctionToolCall.cpp, строка 305 · function

```
TSharedPtr<FObjectFunctionToolCall> UE::ToolsetRegistry::FObjectFunctionToolCall::Create(TNotNull<UObject * > InInstanceObject,TNotNull<UFunction * > InFunction)
```

AST · строки 305–309

```
308 Возвращает MakeShared<FObjectFunctionToolCall>(InInstanceObject, InFunction)
```

<a id="sym-333321"></a>

## UE::ToolsetRegistry::FObjectFunctionToolCall::Create

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ObjectFunctionToolCall.cpp, строка 311 · function

```
TSharedPtr<FObjectFunctionToolCall> UE::ToolsetRegistry::FObjectFunctionToolCall::Create(TNotNull<UObject * > InInstanceObject,const FName & InFunctionName)
```

AST · строки 311–318

```
314 Вызывает check(!InFunctionName.IsNone())
315 Объявляет — UFunction* Function = InInstanceObject->GetClass()->FindFunctionByName(InFunctionName);
316 Вызывает check(Function)
317 Возвращает Create(InInstanceObject, Function)
```

<a id="sym-333322"></a>

## UE::ToolsetRegistry::FObjectFunctionToolCall::Execute

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ObjectFunctionToolCall.cpp, строка 320 · function

```
TFuture<FJsonValueOrError> UE::ToolsetRegistry::FObjectFunctionToolCall::Execute(const TOptional<FFunctionInputParamsJson> & FunctionInputParamsJson,TSharedPtr<FToolCallExceptionHandler> ExceptionHandler) const
```

AST с фрагментами · строки 320–500

```
324 Объявляет — UFunction* LiveFunction = Function.Get();
325 Объявляет — UObject* LiveInstance = InstanceObject.Get();
326 Если (!IsLiveAndCurrent(LiveFunction) || !IsLiveAndCurrent(LiveInstance))
328   Возвращает FJsonValueOrErrorFuture::MakeError(FString::Printf( TEXT("Function \"%s\" is no longer available."), *FunctionName))
333 Объявляет — TSharedPtr<FJsonObject> FunctionInputParamsJsonObject;
334 Объявляет — FJsonValueOrError JsonValueOrError = BuildValidFunctionInputParamsJsonObject(FunctionInputParamsJson);
336 Если (JsonValueOrError.HasError())
338   Возвращает FJsonValueOrErrorFuture::Make(MoveTemp(JsonValueOrError))
340 Записывает в FunctionInputParamsJsonObject значение JsonValueOrError.GetValue()->AsObject()
343 Объявляет — uint8* FrameMemory;
347 Объявляет — const int32 FrameSize = LiveFunction->PropertiesSize;
348 Записывает в FrameMemory значение static_cast<uint8*>(FMemory_Alloca_Aligned(FrameSize, LiveFunction->GetMinAlignment()))
350 Вызывает FMemory::Memzero(FrameMemory, FrameSize)
354 Цикл — for (TFieldIterator<FProperty> It(LiveFunction); It && It->HasAnyPropertyFlags(CPF_Parm); ++It)
356   Если (const FProperty* ParameterProp = *It; !ParameterProp->HasAnyPropertyFlags(CPF_ZeroConstructor))
359     Вызывает ParameterProp->InitializeValue_InContainer(FrameMemory)
364 Операция — ON_SCOPE_EXIT { // Invoke will destroy locals, but caller owns parameters. This should also // destroy the result parameter. for (TFieldIterator<FProperty> It(LiveFunction); It && It->HasAnyPropertyFlags(CPF_Parm); ++It) { It->DestroyValue_InContainer(FrameMemory); } }
381 Объявляет — FFrame StackFrame(LiveInstance, LiveFunction, FrameMemory, nullptr, LiveFunction->ChildProperties);
386 Объявляет — const bool bJsonConversionOk = !FrameMemory || ToolsetJson::JsonDataToStruct( FunctionInputParamsJsonObject.ToSharedRef(), LiveFunction, FrameMemory);
394 Если (ExceptionHandler && !ExceptionHandler->GetException().IsEmpty())
396   Объявляет — FString ErrorMessage = ExceptionHandler->GetException();
397   Возвращает FJsonValueOrErrorFuture::MakeError( FString::Printf(TEXT("Parameter error: %s."), *ErrorMessage))
401 Если (!bJsonConversionOk)
404   Возвращает FJsonValueOrErrorFuture::MakeError(FString::Printf(TEXT( "Function \"%s\", " "could not convert incoming function input params Json to a UStruct. " "Incoming function input params Json may be incorrect or contain unsupported " "types.\n" "Function input params Json -\n" "%s"), *FunctionName, *JsonToString(FunctionInputParamsJsonObject.ToSharedRef())))
417 Вызывает MaybeSetWorldContextPropertyInFrameMemory(LiveFunction, FrameMemory)
421 Если (LiveFunction->HasAnyFunctionFlags(FUNC_HasOutParms))
423   Объявляет — FOutParmRec** LastOut = &StackFrame.OutParms;
424   Цикл — for (FProperty* Property = (FProperty*)(LiveFunction->ChildProperties); Property && (Property->PropertyFlags & (CPF_Parm)) == CPF_Parm; Property = (FProperty*)Property->Next)
432     Если (Property->HasAnyPropertyFlags(CPF_OutParm))
434       Вызывает CA_SUPPRESS(6263)
435       Объявляет — FOutParmRec* Out = (FOutParmRec*)FMemory_Alloca(sizeof(FOutParmRec));
438       Записывает в Out->PropAddr значение Property->ContainerPtrToValuePtr<uint8>(FrameMemory)
439       Записывает в Out->Property значение Property
442       Если (*LastOut)
444         Записывает в (*LastOut)->NextOutParm значение Out
445         Записывает в LastOut значение &(*LastOut)->NextOutParm
447       Иначе
449         Записывает в *LastOut значение Out
455   Если (*LastOut)
457     Записывает в (*LastOut)->NextOutParm значение NULL
461 Объявляет — const bool bHasReturnParam = (LiveFunction->ReturnValueOffset != MAX_uint16);
462 Объявляет — uint8* ReturnValueAddress = (bHasReturnParam ? (FrameMemory + LiveFunction->ReturnValueOffset) : nullptr);
464 Вызывает LiveFunction->Invoke(LiveInstance, StackFrame, ReturnValueAddress)
466 Объявляет — FProperty* ReturnProperty = LiveFunction->GetReturnProperty();
468 Объявляет — auto MaybeToolCallAsyncResult = ReturnProperty ? PropertyValueAsObject<UToolCallAsyncResult>(ReturnProperty, ReturnValueAddress) : TOptional<TObjectPtr<UToolCallAsyncResult>>();
474 Если (MaybeToolCallAsyncResult.IsSet())
476   Если (!MaybeToolCallAsyncResult.GetValue())
478     Возвращает FJsonValueOrErrorFuture::MakeError( FString::Printf( TEXT("%s failed to return a UToolCallAsyncResult instance."), *FunctionName))
483   Объявляет — TStrongObjectPtr<UToolCallAsyncResultFutureHandler> ToolCallAsyncResultFutureHandler = UToolCallAsyncResultFutureHandler::Create(*MaybeToolCallAsyncResult);
486   Возвращает ToolCallAsyncResultFutureHandler->GetValueAsJson().Next( [This = SharedThis(this), ToolCallAsyncResultFutureHandler]( UE::ToolsetRegistry::FJsonValueOrError&& ValueOrError) -> FJsonValueOrError { return This->MakeResult(MoveTemp(ValueOrError)); })
495 Объявляет — TSharedPtr<FJsonValue> ReturnJsonValue = ReturnProperty ? ToolsetJson::PropertyToJsonData(ReturnProperty, ReturnValueAddress) : MakeShared<FJsonValueNull>();
499 Возвращает FJsonValueOrErrorFuture::Make(MakeResult(MakeValue(ReturnJsonValue)))
```

<a id="sym-333323"></a>

## UE::ToolsetRegistry::FObjectFunctionToolCall::Execute::__anonb7a3485b0302

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ObjectFunctionToolCall.cpp, строка 489 · function

```
FJsonValueOrError UE::ToolsetRegistry::FObjectFunctionToolCall::Execute::__anonb7a3485b0302( UE::ToolsetRegistry::FJsonValueOrError&& ValueOrError)
```

Лямбда AST · строки 489–491

```
487 Захват лямбды — [This = SharedThis(this), ToolCallAsyncResultFutureHandler]
490 Возвращает This->MakeResult(MoveTemp(ValueOrError))
```

<a id="sym-333324"></a>

## UE::ToolsetRegistry::FObjectFunctionToolCall::MakeResult

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ObjectFunctionToolCall.cpp, строка 502 · function

```
FJsonValueOrError UE::ToolsetRegistry::FObjectFunctionToolCall::MakeResult(FJsonValueOrError && ValueOrError) const
```

AST · строки 502–521

```
504 Если (ValueOrError.HasError())
504   Возвращает MoveTemp(ValueOrError)
507 Объявляет — TSharedPtr<FJsonValue> JsonValue = ValueOrError.GetValue();
508 Если (!JsonValue.IsValid())
510   Возвращает MakeError( FString::Printf( TEXT("Function \"%s\": could not convert return value to JSON."), *FunctionName))
518 Объявляет — TSharedPtr<FJsonObject> ReturnJsonObject = MakeShared<FJsonObject>();
519 Вызывает ReturnJsonObject->SetField(TEXT("returnValue"), JsonValue)
520 Возвращает MakeValue(MakeShared<FJsonValueObject>(ReturnJsonObject))
```

<a id="sym-333325"></a>

## UE::ToolsetRegistry::FObjectFunctionToolCall::BuildValidFunctionInputParamsJsonObject

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ObjectFunctionToolCall.cpp, строка 523 · function

```
FJsonValueOrError UE::ToolsetRegistry::FObjectFunctionToolCall::BuildValidFunctionInputParamsJsonObject(const TOptional<FFunctionInputParamsJson> & FunctionInputParamsJson) const
```

AST · строки 523–563

```
527 Объявляет — const TSharedRef<FJsonObject> FunctionInputParamsJsonObject = FunctionInputParamsJsonToValidJsonObject(FunctionInputParamsJson);
534 Если (const TSharedPtr<FJsonObject>* FunctionSchemaInputSchemaJsonObjectPtr; FunctionSchemaJsonObject->TryGetObjectField( TEXT("inputSchema"), FunctionSchemaInputSchemaJsonObjectPtr))
541   Если (FString ErrorString; !AreAllRequiredFunctionInputParamsProvided( FunctionName, FunctionInputParamsJsonObject, FunctionSchemaInputSchemaJsonObjectPtr->ToSharedRef(), &ErrorString))
548     Возвращает MakeError(ErrorString)
551   Если (FString ErrorString; !ProvideDefaultsForMissingFunctionInputParams( FunctionName, FunctionInputParamsJsonObject, FunctionSchemaInputSchemaJsonObjectPtr->ToSharedRef(), &ErrorString))
558     Возвращает MakeError(ErrorString)
562 Возвращает MakeValue(MakeShared<FJsonValueObject>(FunctionInputParamsJsonObject))
```

<a id="sym-333326"></a>

## UE::ToolsetRegistry::FObjectFunctionToolCall::FObjectFunctionToolCall

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ObjectFunctionToolCall.h, строка 27 · prototype

```
UE::ToolsetRegistry::FObjectFunctionToolCall::FObjectFunctionToolCall(TNotNull<UObject * > InInstanceObject,TNotNull<UFunction * > InFunction)
```

[Разбор связанной реализации](symbols-0334.md#sym-333318)

Комментарий исходника

```
Use Create() instead of constructing directly.
```

<a id="sym-333327"></a>

## UE::ToolsetRegistry::FObjectFunctionToolCall::Create

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ObjectFunctionToolCall.h, строка 41 · prototype

```
TSharedPtr<FObjectFunctionToolCall> UE::ToolsetRegistry::FObjectFunctionToolCall::Create(TNotNull<UObject * > InInstanceObject,TNotNull<UFunction * > InFunction)
```

[Разбор связанной реализации](symbols-0334.md#sym-333320)

Комментарий исходника

```
Create with a UFunction on a UObject instance. 
@param InInstanceObject UObject containing the function.
@param InFunction UFunction contained in the UObject.
```

<a id="sym-333328"></a>

## UE::ToolsetRegistry::FObjectFunctionToolCall::Create

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ObjectFunctionToolCall.h, строка 51 · prototype

```
TSharedPtr<FObjectFunctionToolCall> UE::ToolsetRegistry::FObjectFunctionToolCall::Create(TNotNull<UObject * > InInstanceObject,const FName & InFunctionName)
```

[Разбор связанной реализации](symbols-0334.md#sym-333321)

Комментарий исходника

```
Create with a UFunction on a UObject instance, but using the UObject's UClass 
where the function can be found by name.
@param InInstanceObject UObject containing the function.
@param InFunctionName UFunction name contained in the UObject.
@return A function call object.
```

<a id="sym-333329"></a>

## UE::ToolsetRegistry::FObjectFunctionToolCall::Execute

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ObjectFunctionToolCall.h, строка 68 · prototype

```
TFuture<FJsonValueOrError> UE::ToolsetRegistry::FObjectFunctionToolCall::Execute(const TOptional<FFunctionInputParamsJson> & FunctionInputParamsJson=TOptional<FFunctionInputParamsJson> (),TSharedPtr<FToolCallExceptionHandler> ExceptionHandler=nullptr) const
```

[Разбор связанной реализации](symbols-0334.md#sym-333322)

Комментарий исходника

```
Given a JSON containing input parameters for a tool call, execute the function with those 
input parameters.
@param FunctionInputParamsJson The optional JSON object or string containing the
  function parameters. If the function this class was initialized with has required
  params, then this must be supplied with JSON that provides those required params.
  Otherwise, an error will result. If the function this class was initialized with has
  no required params, then this does not need to be supplied.
@return Tool call result future. (See above). When tool result does not have an error -
  Returned objects will either be (1) the object itself, or (2) a value named 
  'returnValue' inside an object. And this may be null JSON value if (1) function 
  does not return a value, or (2) if function does return a value and that return
  value is null.
```

<a id="sym-333330"></a>

## UE::ToolsetRegistry::FObjectFunctionToolCall::GetFunction

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ObjectFunctionToolCall.h, строка 77 · prototype

```
const UFunction * UE::ToolsetRegistry::FObjectFunctionToolCall::GetFunction() const
```

[Разбор связанной реализации](symbols-0334.md#sym-333319)

Комментарий исходника

```
Returns the wrapped UFunction, or nullptr if it has been destroyed or
superseded by a newer version (reinstanced class, reloaded package).
```

<a id="sym-333331"></a>

## UE::ToolsetRegistry::FObjectFunctionToolCall::BuildValidFunctionInputParamsJsonObject

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ObjectFunctionToolCall.h, строка 80 · prototype

```
FJsonValueOrError UE::ToolsetRegistry::FObjectFunctionToolCall::BuildValidFunctionInputParamsJsonObject(const TOptional<FFunctionInputParamsJson> & FunctionInputParamsJson) const
```

[Разбор связанной реализации](symbols-0334.md#sym-333325)

<a id="sym-333332"></a>

## UE::ToolsetRegistry::FObjectFunctionToolCall::MakeResult

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ObjectFunctionToolCall.h, строка 83 · prototype

```
FJsonValueOrError UE::ToolsetRegistry::FObjectFunctionToolCall::MakeResult(FJsonValueOrError && ValueOrError) const
```

[Разбор связанной реализации](symbols-0334.md#sym-333324)

<a id="sym-333333"></a>

## UE::ToolsetRegistry::Internal::PropertyValueAsObject

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/PropertyAccessors.cpp, строка 12 · function

```
TOptional<TObjectPtr<UObject>> UE::ToolsetRegistry::Internal::PropertyValueAsObject(TNotNull<UClass * > Class,TNotNull<FProperty * > Property,TNotNull<const void * > ValueAddress)
```

AST · строки 12–23

```
15 Объявляет — TOptional<TObjectPtr<UObject>> Object;
16 Если (FObjectPropertyBase* ObjectProperty = CastField<FObjectPropertyBase>(Property); ObjectProperty && ObjectProperty->PropertyClass && ObjectProperty->PropertyClass->IsChildOf(Class))
20   Вызывает Object.Emplace(ObjectProperty->GetObjectPropertyValue(ValueAddress))
22 Возвращает Object
```

<a id="sym-333334"></a>

## UE::ToolsetRegistry::Internal::PropertyValueAsObject

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/PropertyAccessors.h, строка 15 · prototype

```
TOptional<TObjectPtr<UObject>> UE::ToolsetRegistry::Internal::PropertyValueAsObject(TNotNull<UClass * > Class,TNotNull<FProperty * > Property,TNotNull<const void * > ValueAddress)
```

[Разбор связанной реализации](symbols-0334.md#sym-333333)

Комментарий исходника

```
Get a property value as an object of a specific type.
The returned optional is populated if the property matches the specified UClass.
```

<a id="sym-333335"></a>

## UE::ToolsetRegistry::Internal::PropertyValueAsObject

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/PropertyAccessors.h, строка 22 · function

```
TOptional<TObjectPtr<ObjectT>> UE::ToolsetRegistry::Internal::PropertyValueAsObject(TNotNull<FProperty * > Property,TNotNull<const void * > ValueAddress)
```

AST · строки 22–30

```
25 Объявляет — TOptional<TObjectPtr<ObjectT>> Object;
26 Объявляет — auto MaybeObjectBase = PropertyValueAsObject( TNotNull<UClass*>(ObjectT::StaticClass()), Property, ValueAddress);
28 Если (MaybeObjectBase.IsSet())
28   Вызывает Object.Emplace(Cast<ObjectT>(*MaybeObjectBase))
29 Возвращает Object
```

<a id="sym-333336"></a>

## __anon942cbb800111::GetPythonScriptPlugin

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/PythonTestRunner.cpp, строка 26 · function

```
IPythonScriptPlugin * __anon942cbb800111::GetPythonScriptPlugin()
```

AST · строки 26–34

```
28 Объявляет — IPythonScriptPlugin* Python = IPythonScriptPlugin::Get();
29 Если (!(Python && Python->IsPythonInitialized()))
31   Возвращает nullptr
33 Возвращает Python
```

<a id="sym-333337"></a>

## ValidatePythonString

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/PythonTestRunner.cpp, строка 37 · function

```
TValueOrError<void,FString> ValidatePythonString(const FString & StringToValidate,const FString & ErrorContext)
```

AST · строки 37–49

```
40 Объявляет — static const TCHAR InvalidSubstring[] = TEXT("'");
41 Если (StringToValidate.Contains(InvalidSubstring))
43   Возвращает MakeError( FString::Printf( TEXT("%s failed, invalid substring `%s` found in `%s`"), *ErrorContext, InvalidSubstring, *StringToValidate))
48 Возвращает MakeValue()
```

<a id="sym-333338"></a>

## ValidatePythonStrings

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/PythonTestRunner.cpp, строка 51 · function

```
TValueOrError<void,FString> ValidatePythonStrings(const TArray<FString> & StringsToValidate,const FString & ErrorContext)
```

AST · строки 51–61

```
54 Перебор — for (const FString& StringToValidate : StringsToValidate)
56   Объявляет — TValueOrError<void, FString> MaybeError = ValidatePythonString(StringToValidate, ErrorContext);
58   Если (MaybeError.HasError())
58     Возвращает MaybeError
60 Возвращает MakeValue()
```

<a id="sym-333339"></a>

## FPythonTestRunnerSearchOptions::BuildPythonCode

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/PythonTestRunner.cpp, строка 63 · function

```
TValueOrError<FString,FString> FPythonTestRunnerSearchOptions::BuildPythonCode() const
```

AST · строки 63–113

```
66 Объявляет — TFunction<TValueOrError<void, FString>()> Validators[] = { [this]() -> auto { return ValidatePythonString( RootModule, TEXT("Validating search option RootModule")); }, [this]() -> auto { return ValidatePythonString( TestModuleGlob, TEXT("Validating search option TestModuleGlob")); }, [this]() -> auto { return ValidatePythonStrings( TestNameGlobs, TEXT("Validating search option TestNameGlobs")); }, };
83 Цикл — for (int i = 0; i < UE_ARRAY_COUNT(Validators); ++i)
85   Объявляет — TValueOrError<void, FString> MaybeError = Validators[i]();
86   Если (MaybeError.HasError())
86     Возвращает MakeError(MaybeError.StealError())
89 Объявляет — TArray<FString> Arguments;
90 Если (!RootModule.IsEmpty())
92   Вызывает Arguments.Push(FString::Printf(TEXT("root_module='%s'"), *RootModule))
94 Если (!TestModuleGlob.IsEmpty())
96   Вызывает Arguments.Push( FString::Printf(TEXT("test_module_glob='%s'"), *TestModuleGlob))
99 Если (!TestNameGlobs.IsEmpty())
101   Объявляет — TArray<FString> QuotedTestNameGlobs;
102   Вызывает Algo::Transform( TestNameGlobs, QuotedTestNameGlobs, [](const FString& Item) -> FString { return FString::Printf(TEXT("'%s'"), *Item); })
105   Объявляет — FString Items = FString::Join(QuotedTestNameGlobs, TEXT(", "));
106   Вызывает Arguments.Push( FString::Printf(TEXT("test_name_globs=set([%s])"), *Items))
109 Возвращает MakeValue( FString::Printf( TEXT("unittest_runner.TestSearchOptions(%s)"), *FString::Join(Arguments, TEXT(", "))))
```

<a id="sym-333340"></a>

## FPythonTestRunnerSearchOptions::BuildPythonCode::__anon942cbb800202

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/PythonTestRunner.cpp, строка 68 · function

```
auto FPythonTestRunnerSearchOptions::BuildPythonCode::__anon942cbb800202()
```

Лямбда AST · строки 68–71

```
67 Захват лямбды — [this]
69 Возвращает ValidatePythonString( RootModule, TEXT("Validating search option RootModule"))
```

<a id="sym-333341"></a>

## FPythonTestRunnerSearchOptions::BuildPythonCode::__anon942cbb800302

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/PythonTestRunner.cpp, строка 73 · function

```
auto FPythonTestRunnerSearchOptions::BuildPythonCode::__anon942cbb800302()
```

Лямбда AST · строки 73–76

```
72 Захват лямбды — [this]
74 Возвращает ValidatePythonString( TestModuleGlob, TEXT("Validating search option TestModuleGlob"))
```

<a id="sym-333342"></a>

## FPythonTestRunnerSearchOptions::BuildPythonCode::__anon942cbb800402

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/PythonTestRunner.cpp, строка 78 · function

```
auto FPythonTestRunnerSearchOptions::BuildPythonCode::__anon942cbb800402()
```

Лямбда AST · строки 78–81

```
77 Захват лямбды — [this]
79 Возвращает ValidatePythonStrings( TestNameGlobs, TEXT("Validating search option TestNameGlobs"))
```

<a id="sym-333343"></a>

## FPythonTestRunnerSearchOptions::BuildPythonCode::__anon942cbb800502

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/PythonTestRunner.cpp, строка 104 · function

```
FString FPythonTestRunnerSearchOptions::BuildPythonCode::__anon942cbb800502(const FString& Item)
```

Лямбда AST · строки 104–104

```
104 Захват лямбды — []
104 Возвращает FString::Printf(TEXT("'%s'"), *Item)
```

<a id="sym-333344"></a>

## UE::ToolsetRegistry::FPythonAutomationTest::FPythonAutomationTest

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/PythonTestRunner.cpp, строка 117 · function

```
UE::ToolsetRegistry::FPythonAutomationTest::FPythonAutomationTest(const FString & Name,const FPythonTestRunnerSearchOptions & InSearchOptions,float InTimeoutInSeconds)
```

AST · строки 117–122

```
119 Инициализирует — : FAutomationTestBase(Name, false), SearchOptions(InSearchOptions), TimeoutInSeconds(InTimeoutInSeconds)
122 Пустое тело функции.
```

<a id="sym-333345"></a>

## UE::ToolsetRegistry::FPythonAutomationTest::~FPythonAutomationTest

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/PythonTestRunner.cpp, строка 123 · function

```
UE::ToolsetRegistry::FPythonAutomationTest::~FPythonAutomationTest()
```

AST · строки 123–123

```
123 Пустое тело функции.
```

<a id="sym-333346"></a>

## UE::ToolsetRegistry::FPythonAutomationTest::GetTestFlags

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/PythonTestRunner.cpp, строка 125 · function

```
EAutomationTestFlags UE::ToolsetRegistry::FPythonAutomationTest::GetTestFlags() const
```

AST · строки 125–130

```
127 Возвращает EAutomationTestFlags::EditorContext | EAutomationTestFlags::ProductFilter | EAutomationTestFlags::CriticalPriority
```

<a id="sym-333347"></a>

## UE::ToolsetRegistry::FPythonAutomationTest::GetBeautifiedTestName

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/PythonTestRunner.cpp, строка 132 · function

```
FString UE::ToolsetRegistry::FPythonAutomationTest::GetBeautifiedTestName() const
```

Возвращает результат GetTestName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 132–132

```
132 Возвращает GetTestName()
```

<a id="sym-333348"></a>

## UE::ToolsetRegistry::FPythonAutomationTest::GetRequiredDeviceNum

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/PythonTestRunner.cpp, строка 134 · function

```
uint32 UE::ToolsetRegistry::FPythonAutomationTest::GetRequiredDeviceNum() const
```

AST · строки 134–134

```
134 Возвращает 1
```

<a id="sym-333349"></a>

## UE::ToolsetRegistry::FPythonAutomationTest::GetTests

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/PythonTestRunner.cpp, строка 136 · function

```
void UE::ToolsetRegistry::FPythonAutomationTest::GetTests(TArray<FString> & OutBeautifiedNames,TArray<FString> & OutTestCommands) const
```

AST · строки 136–171

```
140 Объявляет — FString ErrorContext = FString::Printf(TEXT("Discovering %s tests"), *GetTestName());
142 Объявляет — TValueOrError<FString, FString> MaybeSearchOptionsCode = SearchOptions.BuildPythonCode();
143 Если (MaybeSearchOptionsCode.HasError())
145   Вызывает UE_LOGF(LogToolsetRegistry, Error, "%ls", *MaybeSearchOptionsCode.GetError())
146   Завершает вызов без значения
148 Объявляет — TValueOrError<TArray<FString>, FString> MaybeTestIds = RunAndParseTestCaseIds( FString::Printf( TEXT("unittest_runner.discover_tests(search_options=%s)"), *MaybeSearchOptionsCode.GetValue()), ErrorContext);
153 Если (MaybeTestIds.HasError())
155   Вызывает UE_LOGF(LogToolsetRegistry, Error, "%ls", *MaybeTestIds.GetError())
156   Завершает вызов без значения
158 Объявляет — TArray<FString> TestIds = MaybeTestIds.StealValue();
159 Если (TestIds.Num() == 0)
161   Вызывает UE_LOGF( LogToolsetRegistry, Error, "%ls failed, no tests found for search %ls", *ErrorContext, *MaybeSearchOptionsCode.GetValue())
164   Завершает вызов без значения
166 Перебор — for (const FString& TestId : TestIds)
168   Вызывает OutBeautifiedNames.Add(TestId)
169   Вызывает OutTestCommands.Add(TestId)
```

<a id="sym-333350"></a>

## UE::ToolsetRegistry::FPythonAutomationTest::RunTest

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/PythonTestRunner.cpp, строка 173 · function

```
bool UE::ToolsetRegistry::FPythonAutomationTest::RunTest(const FString & Parameters)
```

AST · строки 173–193

```
175 Объявляет — auto MaybeTestId = StartTestExecution(Parameters);
176 Если (MaybeTestId.HasError())
178   Вызывает UE_LOGF(LogToolsetRegistry, Error, "%ls", *MaybeTestId.GetError())
179   Возвращает false
182 Если (!PollForTestCompletion(MaybeTestId.GetValue()))
184   Вызывает AddCommand( new FUntilCommand( [This = AsShared(), TestId = MaybeTestId.StealValue()]() -> bool { return This->PollForTestCompletion(TestId); }, TimeoutInSeconds))
192 Возвращает true
```

<a id="sym-333351"></a>

## UE::ToolsetRegistry::FPythonAutomationTest::RunTest::__anon942cbb800602

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/PythonTestRunner.cpp, строка 187 · function

```
bool UE::ToolsetRegistry::FPythonAutomationTest::RunTest::__anon942cbb800602()
```

Лямбда AST · строки 187–189

```
186 Захват лямбды — [This = AsShared(), TestId = MaybeTestId.StealValue()]
188 Возвращает This->PollForTestCompletion(TestId)
```

<a id="sym-333352"></a>

## UE::ToolsetRegistry::FPythonAutomationTest::StartTestExecution

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/PythonTestRunner.cpp, строка 195 · function

```
TValueOrError<FString,FString> UE::ToolsetRegistry::FPythonAutomationTest::StartTestExecution(const FString & TestId)
```

AST · строки 195–227

```
198 Объявляет — FPythonTestRunnerSearchOptions SingleTestSearchOptions = SearchOptions;
199 Вызывает SingleTestSearchOptions.TestNameGlobs.Empty()
200 Вызывает SingleTestSearchOptions.TestNameGlobs.Add(TestId)
202 Объявляет — FString ErrorContext = FString::Printf(TEXT("Running %s test %s"), *GetTestName(), *TestId);
204 Объявляет — TValueOrError<FString, FString> MaybeSearchOptionsCode = SingleTestSearchOptions.BuildPythonCode();
206 Если (MaybeSearchOptionsCode.HasError())
208   Возвращает MakeError(MaybeSearchOptionsCode.StealError())
210 Объявляет — TValueOrError<TArray<FString>, FString> MaybeTestIds = RunAndParseTestCaseIds( FString::Printf( TEXT("unittest_runner.discover_and_run_tests(search_options=%s)[0]"), *MaybeSearchOptionsCode.GetValue()), ErrorContext);
216 Если (MaybeTestIds.HasError())
216   Возвращает MakeError(MaybeTestIds.StealError())
218 Объявляет — TArray<FString> TestIds = MaybeTestIds.StealValue();
219 Если (TestIds.Num() != 1)
221   Возвращает MakeError( FString::Printf( TEXT("%s failed. Unexpected number of tests %d when searching with %s."), *ErrorContext, TestIds.Num(), *MaybeSearchOptionsCode.GetValue()))
226 Возвращает MakeValue(TestIds[0])
```

<a id="sym-333353"></a>

## UE::ToolsetRegistry::FPythonAutomationTest::PollForTestCompletion

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/PythonTestRunner.cpp, строка 229 · function

```
bool UE::ToolsetRegistry::FPythonAutomationTest::PollForTestCompletion(const FString & TestId)
```

AST · строки 229–247

```
233 Объявляет — TValueOrError<TOptional<bool>, FString> MaybeResult = GetLastTestResult(TestId);
234 Если (MaybeResult.HasError())
236   Вызывает UE_LOGF(LogToolsetRegistry, Error, "%ls", *MaybeResult.GetError())
237   Возвращает true /* stop polling */
239 Вызывает check(MaybeResult.HasValue())
240 Объявляет — TOptional<bool> Result = MaybeResult.StealValue();
241 Если (Result.IsSet())
243   Вызывает TestTrue(TEXT("Test succeeded"), Result.GetValue())
244   Возвращает true /* stop polling */
246 Возвращает false
246 Операция — ;
```

<a id="sym-333354"></a>

## UE::ToolsetRegistry::FPythonAutomationTest::GetLastTestResult

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/PythonTestRunner.cpp, строка 249 · function

```
TValueOrError<TOptional<bool>,FString> UE::ToolsetRegistry::FPythonAutomationTest::GetLastTestResult(const FString & TestId) const
```

AST · строки 249–270

```
252 Объявляет — const FString ErrorContext = FString::Printf(TEXT("Getting %s test %s result"), *GetTestName(), *TestId);
254 Объявляет — TValueOrError<void, FString> MaybeTestIdError = ValidatePythonString(TestId, TEXT("Validating test ID"));
256 Если (MaybeTestIdError.HasError())
256   Возвращает MakeError(MaybeTestIdError.StealError())
258 Объявляет — TValueOrError<FString, FString> StringResult = RunTestRunnerPythonCode( FString::Printf( TEXT("unittest_runner.get_last_test_result('%s')"), *TestId), ErrorContext);
263 Если (StringResult.HasError())
263   Возвращает MakeError(StringResult.StealError())
265 Объявляет — TOptional<bool> Result;
266 Объявляет — FString StringResultValue = StringResult.StealValue();
268 Если (StringResultValue != TEXT("None"))
268   Вызывает Result.Emplace(StringResultValue.ToBool())
269 Возвращает MakeValue(Result)
```

<a id="sym-333355"></a>

## UE::ToolsetRegistry::FPythonAutomationTest::ParseJsonStringArray

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/PythonTestRunner.cpp, строка 272 · function

```
TValueOrError<TArray<FString>,FString> UE::ToolsetRegistry::FPythonAutomationTest::ParseJsonStringArray(const FString & StringArrayJson)
```

AST · строки 272–295

```
275 Объявляет — TArray<TSharedPtr<FJsonValue>> JsonParsed;
276 Объявляет — TSharedRef<TJsonReader<>> Reader = TJsonReaderFactory<>::Create(StringArrayJson);
277 Если (!FJsonSerializer::Deserialize(Reader, JsonParsed))
279   Возвращает MakeError( FString::Printf(TEXT("Failed to parse JSON list '%s'"), *StringArrayJson))
282 Объявляет — TArray<FString> Result;
283 Перебор — for (const auto& Value : JsonParsed)
285   Если (Value->Type != EJson::String)
287     Возвращает MakeError( FString::Printf( TEXT("Unexpected non-string value found in JSON array '%s'"), *StringArrayJson))
292   Вызывает Result.Add(Value->AsString())
294 Возвращает MakeValue(MoveTemp(Result))
```

<a id="sym-333356"></a>

## UE::ToolsetRegistry::FPythonAutomationTest::RunTestRunnerPythonCode

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/PythonTestRunner.cpp, строка 297 · function

```
TValueOrError<FString,FString> UE::ToolsetRegistry::FPythonAutomationTest::RunTestRunnerPythonCode(const FString & CodeToRun,const FString & ErrorContext)
```

AST · строки 297–327

```
300 Объявляет — IPythonScriptPlugin* PythonScriptPlugin = GetPythonScriptPlugin();
301 Если (!PythonScriptPlugin)
303   Возвращает MakeError( FString::Printf(TEXT("%s failed, Python not initialized"), *ErrorContext))
307 Объявляет — FPythonCommandEx Command;
308 Записывает в Command.Command значение FString::Printf( TEXT( "(exec('import json; from toolset_registry.tests import unittest_runner') " "or %s)"), *CodeToRun)
314 Записывает в Command.ExecutionMode значение EPythonCommandExecutionMode::EvaluateStatement
315 Если (!PythonScriptPlugin->ExecPythonCommandEx(Command))
317   Возвращает MakeError( FString::Printf( TEXT("%s failed, Python failed to execute '%s'"), *ErrorContext, *Command.Command))
324 Объявляет — bool bIgnoredCharRemoved;
325 Вызывает Command.CommandResult.TrimCharInline(FString::ElementType('\''), &bIgnoredCharRemoved)
326 Возвращает MakeValue(Command.CommandResult)
```

<a id="sym-333357"></a>

## UE::ToolsetRegistry::FPythonAutomationTest::RunAndParseTestCaseIds

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/PythonTestRunner.cpp, строка 329 · function

```
TValueOrError<TArray<FString>,FString> UE::ToolsetRegistry::FPythonAutomationTest::RunAndParseTestCaseIds(const FString & FunctionThatReturnsTestCaseSequence,const FString & ErrorContext)
```

AST · строки 329–341

```
333 Объявляет — TValueOrError<FString, FString> Result = RunTestRunnerPythonCode( FString::Printf( TEXT("json.dumps([test.id() for test in %s])"), *FunctionThatReturnsTestCaseSequence), ErrorContext);
339 Если (Result.HasError())
339   Возвращает MakeError(Result.StealError())
340 Возвращает ParseJsonStringArray(Result.StealValue())
```

<a id="sym-333358"></a>

## UPythonTestRunner::~UPythonTestRunner

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/PythonTestRunner.cpp, строка 344 · function

```
UPythonTestRunner::~UPythonTestRunner()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 344–347

```
346 Вызывает Reset()
```

<a id="sym-333359"></a>

## UPythonTestRunner::GetTests

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/PythonTestRunner.cpp, строка 349 · function

```
TArray<FString> UPythonTestRunner::GetTests() const
```

AST · строки 349–355

```
351 Объявляет — TArray<FString> IgnoredNames;
352 Объявляет — TArray<FString> TestIds;
353 Если (CheckInitialized())
353   Вызывает Test->GetTests(IgnoredNames, TestIds)
354 Возвращает TestIds
```

<a id="sym-333360"></a>

## UPythonTestRunner::RunTest

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/PythonTestRunner.cpp, строка 357 · function

```
void UPythonTestRunner::RunTest(const FString & TestId)
```

AST · строки 357–364

```
359 Если (CheckInitialized())
361   Вызывает check(RunTestDelegate.IsSet())
362   Вызывает RunTestDelegate(FString::Printf(TEXT("%s.%s"), *Test->GetTestName(), *TestId))
```

<a id="sym-333361"></a>

## UPythonTestRunner::GetLastTestResult

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/PythonTestRunner.cpp, строка 366 · function

```
FPythonTestRunnerResult UPythonTestRunner::GetLastTestResult(const FString & TestId) const
```

AST · строки 366–383

```
368 Объявляет — FPythonTestRunnerResult TestResult = { false, false };
369 Если (!CheckInitialized())
369   Возвращает TestResult
371 Объявляет — TValueOrError<TOptional<bool>, FString> MaybeResult = Test->GetLastTestResult(TestId);
372 Если (MaybeResult.HasError())
374   Вызывает UE_LOGF(LogToolsetRegistry, Error, "%ls", *MaybeResult.GetError())
375   Возвращает TestResult
378 Объявляет — TOptional<bool> Result = MaybeResult.StealValue();
379 Если (!Result.IsSet())
379   Возвращает TestResult
380 Записывает в TestResult.bIsComplete значение true
381 Записывает в TestResult.bIsSuccessful значение Result.GetValue()
382 Возвращает TestResult
```

<a id="sym-333362"></a>

## UPythonTestRunner::CheckInitialized

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/PythonTestRunner.cpp, строка 385 · function

```
bool UPythonTestRunner::CheckInitialized() const
```

AST · строки 385–393

```
387 Если (!Test.IsValid())
389   Вызывает UE_LOGF(LogToolsetRegistry, Error, "PythonTestRunner must be instanced using create()")
390   Возвращает false
392 Возвращает true
```

<a id="sym-333363"></a>

## UPythonTestRunner::Initialize

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/PythonTestRunner.cpp, строка 395 · function

```
void UPythonTestRunner::Initialize(const FString & BaseName,const FPythonTestRunnerSearchOptions & SearchOptions,float TimeoutInSeconds)
```

AST · строки 395–423

```
400 Вызывает Reset()
401 Записывает в Test значение MakeShared<UE::ToolsetRegistry::FPythonAutomationTest>( BaseName, SearchOptions, TimeoutInSeconds)
403 Вызывает FAutomationTestFramework::Get().RegisterAutomationTest(Test->GetTestName(), Test.Get())
404 Записывает в RunTestDelegate значение [](const FString& TestName) -> void { if (GEngine) { GEngine->Exec( GEngine->GetWorld(), *FString::Printf(TEXT("Automation RunTests %s"), *TestName)); } else { UE_LOGF( LogToolsetRegistry, Error, "Unable to run test %ls, engine not available", *TestName); } }
420 Записывает в OnExitDelegateHandle значение UE::ToolsetRegistry::FDelegateHandleRaii::Create( FCoreDelegates::OnEnginePreExit, FCoreDelegates::OnEnginePreExit.AddUObject(this, &UPythonTestRunner::Reset))
```

<a id="sym-333364"></a>

## UPythonTestRunner::Initialize::__anon942cbb800702

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/PythonTestRunner.cpp, строка 406 · function

```
void UPythonTestRunner::Initialize::__anon942cbb800702(const FString& TestName)
```

Лямбда AST · строки 406–419

```
405 Захват лямбды — []
407 Если (GEngine)
409   Вызывает GEngine->Exec( GEngine->GetWorld(), *FString::Printf(TEXT("Automation RunTests %s"), *TestName))
413 Иначе
415   Вызывает UE_LOGF( LogToolsetRegistry, Error, "Unable to run test %ls, engine not available", *TestName)
```

<a id="sym-333365"></a>

## UPythonTestRunner::Reset

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/PythonTestRunner.cpp, строка 425 · function

```
void UPythonTestRunner::Reset()
```

AST · строки 425–434

```
427 Если (Test.IsValid())
429   Вызывает FAutomationTestFramework::Get().UnregisterAutomationTest(Test->GetTestName())
430   Вызывает Test.Reset()
432 Вызывает RunTestDelegate.Reset()
433 Вызывает OnExitDelegateHandle.Reset()
```

<a id="sym-333366"></a>

## UPythonTestRunner::Create

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/PythonTestRunner.cpp, строка 436 · function

```
UPythonTestRunner * UPythonTestRunner::Create(const FString & BaseName,const FPythonTestRunnerSearchOptions & SearchOptions,float TimeoutInSeconds)
```

AST · строки 436–444

```
441 Объявляет — TObjectPtr<UPythonTestRunner> NewInstance = NewObject<UPythonTestRunner>();
442 Вызывает NewInstance->Initialize(BaseName, SearchOptions, TimeoutInSeconds)
443 Возвращает NewInstance.Get()
```

<a id="sym-333367"></a>

## FPythonTestRunnerSearchOptions::BuildPythonCode

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/PythonTestRunner.h, строка 40 · prototype

```
TValueOrError<FString,FString> FPythonTestRunnerSearchOptions::BuildPythonCode() const
```

[Разбор связанной реализации](symbols-0334.md#sym-333339)

Комментарий исходника

```
Generate code to construct toolset_registry.tests.unittest_runner.TestSearchOptions
assuming test_runner is imported in the current scope.
```

<a id="sym-333368"></a>

## UE::ToolsetRegistry::FPythonAutomationTest::FPythonAutomationTest

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/PythonTestRunner.h, строка 66 · prototype

```
UE::ToolsetRegistry::FPythonAutomationTest::FPythonAutomationTest(const FString & Name,const FPythonTestRunnerSearchOptions & SearchOptions,float TimeoutInSeconds=5.0f)
```

[Разбор связанной реализации](symbols-0334.md#sym-333344)

Комментарий исходника

```
Construct a Python automation test.

@param Name Base name of the test case (e.g My.Tests) which will be prefixed
to all Python test case names in test automation view.
@param SearchOptions Options used to discover Python test cases.
@param TimeoutInSeconds Time to wait for each test case to execute.
```

<a id="sym-333369"></a>

## UE::ToolsetRegistry::FPythonAutomationTest::GetTestFlags

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/PythonTestRunner.h, строка 72 · prototype

```
EAutomationTestFlags UE::ToolsetRegistry::FPythonAutomationTest::GetTestFlags() const
```

[Разбор связанной реализации](symbols-0334.md#sym-333346)

<a id="sym-333370"></a>

## UE::ToolsetRegistry::FPythonAutomationTest::GetBeautifiedTestName

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/PythonTestRunner.h, строка 73 · prototype

```
FString UE::ToolsetRegistry::FPythonAutomationTest::GetBeautifiedTestName() const
```

[Разбор связанной реализации](symbols-0334.md#sym-333347)

<a id="sym-333371"></a>

## UE::ToolsetRegistry::FPythonAutomationTest::GetRequiredDeviceNum

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/PythonTestRunner.h, строка 74 · prototype

```
uint32 UE::ToolsetRegistry::FPythonAutomationTest::GetRequiredDeviceNum() const
```

[Разбор связанной реализации](symbols-0334.md#sym-333348)

<a id="sym-333372"></a>

## UE::ToolsetRegistry::FPythonAutomationTest::GetTests

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/PythonTestRunner.h, строка 81 · prototype

```
void UE::ToolsetRegistry::FPythonAutomationTest::GetTests(TArray<FString> & OutBeautifiedNames,TArray<FString> & OutTestCommands) const
```

[Разбор связанной реализации](symbols-0334.md#sym-333349)

Комментарий исходника

```
Discover Python tests.

@param OutBeautifiedNames Same as OutTestCommands.
@param OutTestCommands Fully qualified names of Python tests discovered by this
class.
```

<a id="sym-333373"></a>

## UE::ToolsetRegistry::FPythonAutomationTest::RunTest

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/PythonTestRunner.h, строка 90 · prototype

```
bool UE::ToolsetRegistry::FPythonAutomationTest::RunTest(const FString & Parameters)
```

[Разбор связанной реализации](symbols-0334.md#sym-333350)

Комментарий исходника

```
Run requested Python test.

@param Parameters Test command to execute (see GetTests()).

@returns true if the test started, false otherwise.
```

<a id="sym-333374"></a>

## UE::ToolsetRegistry::FPythonAutomationTest::GetLastTestResult

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/PythonTestRunner.h, строка 98 · prototype

```
TValueOrError<TOptional<bool>,FString> UE::ToolsetRegistry::FPythonAutomationTest::GetLastTestResult(const FString & TestId) const
```

[Разбор связанной реализации](symbols-0334.md#sym-333354)

Комментарий исходника

```
Determine whether a test has finished executing after running it.

@param TestId ID of the test to query.

@returns If successful, returns an optional bool value that indicates whether the test
is not started or running (not set), succeeded or failed.
```

<a id="sym-333375"></a>

## UE::ToolsetRegistry::FPythonAutomationTest::StartTestExecution

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/PythonTestRunner.h, строка 103 · prototype

```
TValueOrError<FString,FString> UE::ToolsetRegistry::FPythonAutomationTest::StartTestExecution(const FString & TestId)
```

[Разбор связанной реализации](symbols-0334.md#sym-333352)

Комментарий исходника

```
Run a test without waiting for it to complete returning the ID of the test being
executed.
```

<a id="sym-333376"></a>

## UE::ToolsetRegistry::FPythonAutomationTest::PollForTestCompletion

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/PythonTestRunner.h, строка 107 · prototype

```
bool UE::ToolsetRegistry::FPythonAutomationTest::PollForTestCompletion(const FString & TestId)
```

[Разбор связанной реализации](symbols-0334.md#sym-333353)

Комментарий исходника

```
Poll to determine whether a test is complete returning false to continue polling, true
to stop polling.
```

<a id="sym-333377"></a>

## UE::ToolsetRegistry::FPythonAutomationTest::ParseJsonStringArray

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/PythonTestRunner.h, строка 115 · prototype

```
TValueOrError<TArray<FString>,FString> UE::ToolsetRegistry::FPythonAutomationTest::ParseJsonStringArray(const FString & StringArrayJson)
```

[Разбор связанной реализации](symbols-0334.md#sym-333355)

Комментарий исходника

```
Parse a JSON string list into a string array.
```

<a id="sym-333378"></a>

## UE::ToolsetRegistry::FPythonAutomationTest::RunTestRunnerPythonCode

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/PythonTestRunner.h, строка 119 · prototype

```
TValueOrError<FString,FString> UE::ToolsetRegistry::FPythonAutomationTest::RunTestRunnerPythonCode(const FString & CodeToRun,const FString & ErrorContext)
```

[Разбор связанной реализации](symbols-0334.md#sym-333356)

Комментарий исходника

```
Run Python code in a context where json and unittest_runner modules are imported.
```

<a id="sym-333379"></a>

## UE::ToolsetRegistry::FPythonAutomationTest::RunAndParseTestCaseIds

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/PythonTestRunner.h, строка 124 · prototype

```
TValueOrError<TArray<FString>,FString> UE::ToolsetRegistry::FPythonAutomationTest::RunAndParseTestCaseIds(const FString & FunctionThatReturnsTestCaseSequence,const FString & ErrorContext)
```

[Разбор связанной реализации](symbols-0334.md#sym-333357)

Комментарий исходника

```
Run a function that returns unittest.TestCases returning IDs of the test cases.
In this context json and unittest_runner modules are imported.
```

<a id="sym-333380"></a>

## UPythonTestRunner::GetTests

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/PythonTestRunner.h, строка 161 · prototype

```
TArray<FString> UPythonTestRunner::GetTests() const
```

[Разбор связанной реализации](symbols-0334.md#sym-333359)

Комментарий исходника

```
Discover tests.

@returns Test IDs discovered by this runner.
```

<a id="sym-333381"></a>

## UPythonTestRunner::RunTest

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/PythonTestRunner.h, строка 168 · prototype

```
void UPythonTestRunner::RunTest(const FString & TestId)
```

[Разбор связанной реализации](symbols-0334.md#sym-333360)

Комментарий исходника

```
Run a test.

@param TestId Python test ID to run. This must be a test ID returned by
GetTests().
```

<a id="sym-333382"></a>

## UPythonTestRunner::GetLastTestResult

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/PythonTestRunner.h, строка 176 · prototype

```
FPythonTestRunnerResult UPythonTestRunner::GetLastTestResult(const FString & TestId) const
```

[Разбор связанной реализации](symbols-0334.md#sym-333361)

Комментарий исходника

```
Get the result of a test.

@param TestId Python test ID to query.

@return Last result of the test.
```

<a id="sym-333383"></a>

## UPythonTestRunner::CheckInitialized

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/PythonTestRunner.h, строка 180 · prototype

```
bool UPythonTestRunner::CheckInitialized() const
```

[Разбор связанной реализации](symbols-0334.md#sym-333362)

Комментарий исходника

```
Ensure the instance is initialize otherwise log an error and return false.
```

<a id="sym-333384"></a>

## UPythonTestRunner::Initialize

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/PythonTestRunner.h, строка 183 · prototype

```
void UPythonTestRunner::Initialize(const FString & BaseName,const FPythonTestRunnerSearchOptions & SearchOptions,float TimeoutInSeconds)
```

[Разбор связанной реализации](symbols-0334.md#sym-333363)

Комментарий исходника

```
Initialize the instance.
```

<a id="sym-333385"></a>

## UPythonTestRunner::Reset

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/PythonTestRunner.h, строка 189 · prototype

```
void UPythonTestRunner::Reset()
```

[Разбор связанной реализации](symbols-0334.md#sym-333365)

Комментарий исходника

```
Clear the instance.
```

<a id="sym-333386"></a>

## UPythonTestRunner::Create

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/PythonTestRunner.h, строка 228 · prototype

```
UPythonTestRunner * UPythonTestRunner::Create(const FString & BaseName,const FPythonTestRunnerSearchOptions & SearchOptions,float TimeoutInSeconds=5.0f)
```

[Разбор связанной реализации](symbols-0334.md#sym-333366)

Комментарий исходника

```
Create a test runner.

@param BaseName Base name of the test case (e.g My.Tests) which will be prefixed
to all Python test case names in test automation view.
@param SearchOptions Options used to discover Python test cases.
@param TimeoutInSeconds Time to wait for each test case to execute.

@returns Instance of this object that holds a reference to a FPythonAutomationTest.

This is intended to be used from Python to register a set of Python unittest tests with the
Unreal test runner.

For example, the following when called from a plugin's `init_unreal.py` script, will register
tests under the package `foo.bar.tests` as tests underneath `MyPackage.Magic`:

@code{.py}
import unreal
from foo.bar import tests

# It is important to reference the runner in a global to prevent it from being garbage
# collected when instanced from an init_unreal.py script.
tests._test_runner = unreal.PythonTestRunner.create(
'MyPackage.Magic',
unreal.PythonTestRunnerSearchOptions(root_module=tests.__package__))
@endcode
```

<a id="sym-333387"></a>

## __anond727a4ab0111::StringMeansNull

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ReferenceConverter.cpp, строка 21 · function

```
bool __anond727a4ab0111::StringMeansNull(const FString & String)
```

AST · строки 21–24

```
23 Возвращает String.IsEmpty() || String.Equals("None", ESearchCase::IgnoreCase) || String.Equals("null", ESearchCase::IgnoreCase)
```

<a id="sym-333388"></a>

## __anond727a4ab0111::GetPropertyDisplayName

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ReferenceConverter.cpp, строка 30 · function

```
FString __anond727a4ab0111::GetPropertyDisplayName(const FProperty * Property)
```

AST · строки 30–40

```
32 Если (const FField* OwnerField = Property->Owner.ToField())
34   Если (CastField<const FOptionalProperty>(OwnerField))
36     Возвращает OwnerField->GetName()
39 Возвращает Property->GetName()
```

<a id="sym-333389"></a>

## __anond727a4ab0111::RejectWith

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ReferenceConverter.cpp, строка 47 · function

```
bool __anond727a4ab0111::RejectWith(const FString & Message)
```

AST · строки 47–51

```
49 Вызывает UKismetSystemLibrary::RaiseScriptError(Message)
50 Возвращает false
```

<a id="sym-333390"></a>

## __anond727a4ab0111::RejectDestroyed

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ReferenceConverter.cpp, строка 55 · function

```
bool __anond727a4ab0111::RejectDestroyed(const FString & RefPath,const FProperty * Property)
```

AST с фрагментами · строки 55–61

```
57 Возвращает RejectWith(FString::Printf( TEXT("%s has been destroyed and cannot be used for property '%s'; query for a current ") TEXT("object instead of reusing this path."), *RefPath, *GetPropertyDisplayName(Property)))
```

<a id="sym-333391"></a>

## __anond727a4ab0111::ValidateSoftReferenceType

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ReferenceConverter.cpp, строка 64 · function

```
bool __anond727a4ab0111::ValidateSoftReferenceType(const FString & RefPath,const UClass * ExpectedClass,FString & OutErrorMessage)
```

AST · строки 64–107

```
70 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
72 Объявляет — IAssetRegistry& AssetRegistry = AssetRegistryModule.Get();
74 Объявляет — FSoftObjectPath SoftPath(RefPath);
75 Объявляет — FAssetData AssetData = AssetRegistry.GetAssetByObjectPath(SoftPath);
77 Если (!AssetData.IsValid())
84   Возвращает true
88 Объявляет — UClass* AssetClass = AssetData.GetClass();
89 Если (!AssetClass)
92   Возвращает true
96 Если (!AssetClass->IsChildOf(ExpectedClass))
98   Записывает в OutErrorMessage значение FString::Printf( TEXT("%s is not valid %s (asset is %s) for property"), *RefPath, *ExpectedClass->GetName(), *AssetClass->GetName())
103   Возвращает false
106 Возвращает true
```

<a id="sym-333392"></a>

## UE::ToolsetRegistry::FToolsetReferenceConverter::GetName

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ReferenceConverter.cpp, строка 112 · function

```
FString UE::ToolsetRegistry::FToolsetReferenceConverter::GetName() const
```

AST · строки 112–116

```
114 Объявляет — static FString Name(TEXT("ReferenceConverter"));
115 Возвращает Name
```

<a id="sym-333393"></a>

## UE::ToolsetRegistry::FToolsetReferenceConverter::CanConvertProperty

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ReferenceConverter.cpp, строка 118 · function

```
bool UE::ToolsetRegistry::FToolsetReferenceConverter::CanConvertProperty(TNotNull<const FProperty * > Property)
```

AST · строки 118–141

```
120 Если (CastField<FObjectProperty>(Property))
122   Возвращает true
124 Иначе
124   Если ( CastField<FSoftObjectProperty>(Property) || CastField<FWeakObjectProperty>(Property))
128     Возвращает true
130   Иначе
130     Если (const FStructProperty* StructProperty = CastField<FStructProperty>(Property))
132       Объявляет — const UScriptStruct* ScriptStruct = StructProperty->Struct;
133       Если (ScriptStruct == FSoftObjectPath::StaticStruct() || ScriptStruct == FSoftClassPath::StaticStruct())
136         Возвращает true
140 Возвращает false
```

<a id="sym-333394"></a>

## UE::ToolsetRegistry::FToolsetReferenceConverter::PropertyToJsonSchema

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ReferenceConverter.cpp, строка 143 · function

```
TSharedPtr<FJsonObject> UE::ToolsetRegistry::FToolsetReferenceConverter::PropertyToJsonSchema(TNotNull<const FProperty * > Property)
```

AST · строки 143–182

```
146 Объявляет — TSharedPtr<FJsonObject> Schema = MakeShared< FJsonObject>();
147 Вызывает FJsonObject::Duplicate( FJsonSchemaGenerator::UStructToJsonSchemaObject<FToolsetReference>(), Schema)
149 Объявляет — UClass* ClassType = nullptr;
150 Объявляет — bool IsClass = false;
151 Если (const FClassProperty* ClassProperty = CastField<FClassProperty>(Property))
153   Записывает в ClassType значение ClassProperty->MetaClass
154   Записывает в IsClass значение true
156 Иначе
156   Если (const FObjectPropertyBase* ObjectProperty = CastField<FObjectPropertyBase>(Property))
158     Записывает в ClassType значение ObjectProperty->PropertyClass
160   Иначе
160     Если (const FStructProperty* StructProperty = CastField<FStructProperty>(Property))
162       Объявляет — const UScriptStruct* ScriptStruct = StructProperty->Struct;
163       Если (ScriptStruct == FSoftObjectPath::StaticStruct())
165         Записывает в ClassType значение UObject::StaticClass()
167       Иначе
167         Если (ScriptStruct == FSoftClassPath::StaticStruct())
169           Записывает в ClassType значение UObject::StaticClass()
170           Записывает в IsClass значение true
173     Иначе
175       Вызывает check(false)
177 Вызывает check(ClassType)
178 Объявляет — FString TypeInfo = IsClass ? FString(TEXT("Class@")) : FString();
179 Обновляет TypeInfo операцией += с ClassType->GetPathName()
180 Вызывает Schema->SetStringField(TEXT("title"), TypeInfo)
181 Возвращает Schema
```

<a id="sym-333395"></a>

## UE::ToolsetRegistry::FToolsetReferenceConverter::PropertyToDefault

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ReferenceConverter.cpp, строка 184 · function

```
TSharedPtr<FJsonValue> UE::ToolsetRegistry::FToolsetReferenceConverter::PropertyToDefault(TNotNull<const FProperty * > Property,const FString & DefaultString)
```

AST · строки 184–199

```
187 Если (StringMeansNull(DefaultString))
189   Возвращает MakeShared<FJsonValueNull>()
191 Иначе
193   Объявляет — FToolsetReference Reference;
194   Записывает в Reference.RefPath значение DefaultString
195   Объявляет — TSharedPtr<FJsonObject> DefaultObject = MakeShared<FJsonObject>();
196   Записывает в DefaultObject значение FJsonObjectConverter::UStructToJsonObject(Reference)
197   Возвращает MakeShared<FJsonValueObject>(DefaultObject)
```

<a id="sym-333396"></a>

## UE::ToolsetRegistry::FToolsetReferenceConverter::PropertyToJsonData

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ReferenceConverter.cpp, строка 201 · function

```
TSharedPtr<FJsonValue> UE::ToolsetRegistry::FToolsetReferenceConverter::PropertyToJsonData(TNotNull<FProperty * > Property,const void * Value)
```

AST · строки 201–240

```
204 Объявляет — FToolsetReference Reference;
205 Если (auto MaybeObject = Internal::PropertyValueAsObject<UObject>(Property, Value); MaybeObject.IsSet())
208   Если (*MaybeObject)
210     Записывает в Reference.RefPath значение (*MaybeObject)->GetPathName()
212   Иначе
214     Возвращает nullptr
217 Иначе
217   Если (const FStructProperty* StructProperty = CastField<FStructProperty>(Property))
219     Объявляет — const UScriptStruct* ScriptStruct = StructProperty->Struct;
220     Если (ScriptStruct == FSoftObjectPath::StaticStruct())
222       Объявляет — const FSoftObjectPath* SoftObjectPath = reinterpret_cast<const FSoftObjectPath*>(Value);
223       Записывает в Reference.RefPath значение SoftObjectPath->ToString()
225     Иначе
225       Если (ScriptStruct == FSoftClassPath::StaticStruct())
227         Объявляет — const FSoftClassPath* SoftClassPath = reinterpret_cast<const FSoftClassPath*>(Value);
228         Записывает в Reference.RefPath значение SoftClassPath->ToString()
230       Иначе
232         Вызывает check(false)
235   Иначе
237     Вызывает check(false)
239 Возвращает MakeShared<FJsonValueObject>(FJsonObjectConverter::UStructToJsonObject(Reference))
```

<a id="sym-333397"></a>

## UE::ToolsetRegistry::FToolsetReferenceConverter::JsonDataToProperty

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ReferenceConverter.cpp, строка 242 · function

```
bool UE::ToolsetRegistry::FToolsetReferenceConverter::JsonDataToProperty(const TSharedPtr<FJsonValue> & JsonValue,TNotNull<FProperty * > Property,void * OutValue,UObject * Outer)
```

AST · строки 242–519

```
246 Объявляет — FString RefPath;
247 Если (JsonValue->Type == EJson::Object)
249   Вызывает JsonValue->AsObject()->TryGetStringField(TEXT("refPath"), RefPath)
251 Иначе
251   Если (JsonValue->Type == EJson::String)
253     Записывает в RefPath значение JsonValue->AsString()
256 Объявляет — bool IsNull = false;
257 Если (JsonValue->Type == EJson::Null || StringMeansNull(RefPath))
259   Записывает в RefPath значение "None"
260   Записывает в IsNull значение true
263 Вызывает check(!RefPath.IsEmpty())
265 Если (IsNull)
272   Объявляет — const FOptionalProperty* OptionalProperty = CastField<const FOptionalProperty>(Property);
273   Если (!OptionalProperty)
275     Записывает в OptionalProperty значение CastField<const FOptionalProperty>(Property->Owner.ToField())
278   Если (!OptionalProperty)
280     Если (const UFunction* OwningFunction = Cast<const UFunction>(Property->Owner.ToUObject()))
282       Объявляет — bool HasNullDefault = false;
283       Объявляет — FString MetadataKey = FString::Printf(TEXT("CPP_Default_%s"), *GetPropertyDisplayName(Property));
284       Если (OwningFunction->HasMetaData(*MetadataKey))
286         Объявляет — FString DefaultValue = OwningFunction->GetMetaData(*MetadataKey);
287         Записывает в HasNullDefault значение StringMeansNull(DefaultValue)
290       Если (!HasNullDefault)
292         Возвращает RejectWith(FString::Printf(TEXT("%s is not valid value for property '%s'"), *RefPath, *GetPropertyDisplayName(Property)))
298 Иначе
303   Если (FPackageName::ObjectPathToPathWithinPackage(RefPath).IsEmpty())
305     Возвращает RejectWith(FString::Printf(TEXT("%s is not a valid object path for property '%s'"), *RefPath, *GetPropertyDisplayName(Property)))
309   Объявляет — FObjectProperty* ObjectProperty = CastField<FObjectProperty>(Property);
310   Объявляет — const FClassProperty* ClassProperty = CastField<const FClassProperty>(Property);
311   Объявляет — const FSoftClassProperty* SoftClassProperty = CastField<const FSoftClassProperty>(Property);
313   Если (ClassProperty || SoftClassProperty || (ObjectProperty && ObjectProperty->PropertyClass == UClass::StaticClass()))
316     Объявляет — const UClass* MetaClass = ClassProperty ? ClassProperty->MetaClass : (SoftClassProperty ? SoftClassProperty->MetaClass : nullptr);
318     Объявляет — UObject* Object = FSoftObjectPath(RefPath).ResolveObject();
319     Если (!Object)
321       Записывает в Object значение FSoftObjectPath(RefPath).TryLoad()
323     Если (Object && !IsValid(Object))
325       Возвращает RejectDestroyed(RefPath, Property)
327     Если (!Object || !Object->IsA(UClass::StaticClass()))
329       Возвращает RejectWith(FString::Printf(TEXT("%s is not valid %s for property '%s'"), *RefPath, *UClass::StaticClass()->GetName(), *GetPropertyDisplayName(Property)))
332     Иначе
332       Если (MetaClass && !Cast<UClass>(Object)->IsChildOf(MetaClass))
334         Возвращает RejectWith(FString::Printf(TEXT("%s is not valid %s for property '%s'"), *RefPath, *MetaClass->GetName(), *GetPropertyDisplayName(Property)))
341     Если (ClassProperty)
343       Вызывает ClassProperty->SetObjectPropertyValue(OutValue, Cast<UClass>(Object))
345     Иначе
345       Если (ObjectProperty)
347         Вызывает ObjectProperty->SetObjectPropertyValue(OutValue, Object)
349       Иначе
352         Объявляет — FStringOutputDevice ImportError;
353         Вызывает Property->ImportText_Direct(*RefPath, OutValue, nullptr, 0, &ImportError)
354         Если (!ImportError.IsEmpty())
356           Возвращает RejectWith(ImportError)
359     Возвращает true
361   Иначе
361     Если (ObjectProperty)
363       Если (ObjectProperty->HasAnyPropertyFlags(CPF_PersistentInstance))
367         Объявляет — UClass* SubClass = FSoftClassPath(RefPath).TryLoadClass<UObject>();
369         Если (SubClass && !IsValid(SubClass))
371           Возвращает RejectDestroyed(RefPath, Property)
373         Объявляет — UObject* ResolvedObj = nullptr;
374         Если (!SubClass)
376           Записывает в ResolvedObj значение FSoftObjectPath(RefPath).ResolveObject()
377           Если (ResolvedObj)
379             Если (!IsValid(ResolvedObj))
381               Возвращает RejectDestroyed(RefPath, Property)
383             Записывает в SubClass значение ResolvedObj->GetClass()
386         Если (!SubClass || !SubClass->IsChildOf(ObjectProperty->PropertyClass))
388           Возвращает RejectWith(FString::Printf(TEXT("%s is not a valid subclass of %s for property '%s'"), *RefPath, *ObjectProperty->PropertyClass->GetName(), *GetPropertyDisplayName(Property)))
394         Объявляет — UObject* ImportOuter = Outer;
395         Если (ResolvedObj)
400           Если (!ImportOuter || !ResolvedObj->IsIn(ImportOuter))
402             Возвращает RejectWith(FString::Printf( TEXT("%s is not a subobject of the property owner for instanced property '%s'"), *RefPath, *GetPropertyDisplayName(Property)))
406           Вызывает ObjectProperty->SetObjectPropertyValue(OutValue, ResolvedObj)
407           Возвращает true
410         Если (!ImportOuter)
412           Возвращает RejectWith(FString::Printf( TEXT("no outer provided for instanced property '%s' — cannot create new object"), *GetPropertyDisplayName(Property)))
416         Объявляет — UObject* Existing = ObjectProperty->GetObjectPropertyValue(OutValue);
417         Если (!Existing || Existing->GetClass() != SubClass)
419           Записывает в Existing значение NewObject<UObject>(ImportOuter, SubClass)
420           Вызывает ObjectProperty->SetObjectPropertyValue(OutValue, Existing)
422         Возвращает true
424       Иначе
426         Объявляет — UObject* Object = FSoftObjectPath(RefPath).ResolveObject();
427         Если (!Object)
429           Записывает в Object значение FSoftObjectPath(RefPath).TryLoad()
431         Если (Object && !IsValid(Object))
433           Возвращает RejectDestroyed(RefPath, Property)
435         Если (!Object || !Object->IsA(ObjectProperty->PropertyClass))
437           Возвращает RejectWith(FString::Printf(TEXT("%s is not valid %s for property '%s'"), *RefPath, *ObjectProperty->PropertyClass->GetName(), *GetPropertyDisplayName(Property)))
444         Вызывает ObjectProperty->SetObjectPropertyValue(OutValue, Object)
445         Возвращает true
449     Иначе
449       Если (FSoftObjectProperty* SoftObjectProperty = CastField<FSoftObjectProperty>(Property))
451         Объявляет — FString ErrorMessage;
452         Если (!ValidateSoftReferenceType(RefPath, SoftObjectProperty->PropertyClass, ErrorMessage))
454           Возвращает RejectWith(FString::Printf(TEXT("%s '%s'"), *ErrorMessage, *GetPropertyDisplayName(Property)))
458       Иначе
458         Если (FWeakObjectProperty* WeakObjectProperty = CastField<FWeakObjectProperty>(Property))
462           Объявляет — FString ErrorMessage;
463           Если (!ValidateSoftReferenceType(RefPath, WeakObjectProperty->PropertyClass, ErrorMessage))
465             Возвращает RejectWith(FString::Printf(TEXT("%s '%s'"), *ErrorMessage, *GetPropertyDisplayName(Property)))
469         Иначе
469           Если (const FStructProperty* StructProperty = CastField<FStructProperty>(Property))
471             Объявляет — const UScriptStruct* ScriptStruct = StructProperty->Struct;
473             Если (ScriptStruct == FSoftObjectPath::StaticStruct())
477               Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
479               Объявляет — FAssetData AssetData = AssetRegistryModule.Get().GetAssetByObjectPath(FSoftObjectPath(RefPath));
482               Если (!AssetData.IsValid())
484                 Вызывает UE_LOGF(LogToolsetRegistry, Warning, "Soft reference path '%ls' not found in Asset Registry for property '%ls'", *RefPath, *GetPropertyDisplayName(Property))
489             Иначе
489               Если (ScriptStruct == FSoftClassPath::StaticStruct())
492                 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
494                 Объявляет — FAssetData AssetData = AssetRegistryModule.Get().GetAssetByObjectPath(FSoftObjectPath(RefPath));
496                 Если (AssetData.IsValid())
498                   Объявляет — UClass* AssetClass = AssetData.GetClass();
499                   Если (AssetClass && !AssetClass->IsChildOf(UClass::StaticClass()) && !AssetClass->IsChildOf(UBlueprint::StaticClass()))
503                     Возвращает RejectWith(FString::Printf(TEXT("%s is not a valid class for property '%s'"), *RefPath, *GetPropertyDisplayName(Property)))
512 Объявляет — FStringOutputDevice ImportError;
513 Вызывает Property->ImportText_Direct(*RefPath, OutValue, nullptr, 0, &ImportError)
514 Если (!ImportError.IsEmpty())
516   Возвращает RejectWith(ImportError)
518 Возвращает true
```

<a id="sym-333398"></a>

## UE::ToolsetRegistry::FToolsetReferenceConverter::GetName

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ReferenceConverter.h, строка 26 · prototype

```
FString UE::ToolsetRegistry::FToolsetReferenceConverter::GetName() const
```

[Разбор связанной реализации](symbols-0334.md#sym-333392)

<a id="sym-333399"></a>

## UE::ToolsetRegistry::FToolsetReferenceConverter::CanConvertProperty

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ReferenceConverter.h, строка 28 · prototype

```
bool UE::ToolsetRegistry::FToolsetReferenceConverter::CanConvertProperty(TNotNull<const FProperty * > Property)
```

[Разбор связанной реализации](symbols-0334.md#sym-333393)

<a id="sym-333400"></a>

## UE::ToolsetRegistry::FToolsetReferenceConverter::PropertyToJsonSchema

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ReferenceConverter.h, строка 30 · prototype

```
TSharedPtr<FJsonObject> UE::ToolsetRegistry::FToolsetReferenceConverter::PropertyToJsonSchema(TNotNull<const FProperty * > Property)
```

[Разбор связанной реализации](symbols-0334.md#sym-333394)

<a id="sym-333401"></a>

## UE::ToolsetRegistry::FToolsetReferenceConverter::PropertyToDefault

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ReferenceConverter.h, строка 33 · prototype

```
TSharedPtr<FJsonValue> UE::ToolsetRegistry::FToolsetReferenceConverter::PropertyToDefault(TNotNull<const FProperty * > Property,const FString & DefaultString)
```

[Разбор связанной реализации](symbols-0334.md#sym-333395)

<a id="sym-333402"></a>

## UE::ToolsetRegistry::FToolsetReferenceConverter::PropertyToJsonData

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ReferenceConverter.h, строка 36 · prototype

```
TSharedPtr<FJsonValue> UE::ToolsetRegistry::FToolsetReferenceConverter::PropertyToJsonData(TNotNull<FProperty * > Property,const void * Value)
```

[Разбор связанной реализации](symbols-0334.md#sym-333396)

<a id="sym-333403"></a>

## UE::ToolsetRegistry::FToolsetReferenceConverter::JsonDataToProperty

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ReferenceConverter.h, строка 39 · prototype

```
bool UE::ToolsetRegistry::FToolsetReferenceConverter::JsonDataToProperty(const TSharedPtr<FJsonValue> & JsonValue,TNotNull<FProperty * > Property,void * OutValue,UObject * Outer)
```

[Разбор связанной реализации](symbols-0334.md#sym-333397)

<a id="sym-333404"></a>

## UE::ToolsetRegistry::Internal::RunOnMainThread

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/RunOnMainThread.h, строка 16 · function

```
TFuture<decltype(Forward<CallableT> (Callable)()) > UE::ToolsetRegistry::Internal::RunOnMainThread(CallableT && Callable)
```

AST · строки 16–36

```
19 Если (IsInGameThread())
21   Операция — using ReturnT = decltype(Forward<CallableT>(Callable)());
22   Если (std::is_void_v<ReturnT>)
24     Вызывает Callable()
25     Возвращает MakeFulfilledPromise<void>().GetFuture()
27   Иначе
29     Возвращает MakeFulfilledPromise<ReturnT>(Callable()).GetFuture()
32 Иначе
34   Возвращает Async(EAsyncExecution::TaskGraphMainThread, Forward<CallableT>(Callable))
```

<a id="sym-333405"></a>

## __anon481abae80111::GetSandboxAccess

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/SandboxLibrary.cpp, строка 24 · function

```
FSandboxAccess __anon481abae80111::GetSandboxAccess(bool bLogErrorIfNoManager=false)
```

AST · строки 24–39

```
26 Объявляет — using namespace UE::FileSandboxCore;
28 Если (!IFileSandboxCoreModule::IsAvailable())
30   Если (bLogErrorIfNoManager)
32     Вызывает UE_LOGF(LogToolsetRegistry, Error, "FileSandbox module is not available")
34   Возвращает {}
37 Объявляет — ISandboxManager* Manager = &IFileSandboxCoreModule::Get().GetSandboxManager();
38 Возвращает { Manager, Manager->GetActiveSandboxInstance() }
```

<a id="sym-333406"></a>

## UE::ToolsetRegistry::FGlobalSandbox::IsActive

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/SandboxLibrary.cpp, строка 44 · function

```
bool UE::ToolsetRegistry::FGlobalSandbox::IsActive()
```

AST · строки 44–47

```
46 Возвращает GetSandboxAccess().ActiveInstance != nullptr
```

<a id="sym-333407"></a>

## UE::ToolsetRegistry::FGlobalSandbox::GetActiveName

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/SandboxLibrary.cpp, строка 49 · function

```
FString UE::ToolsetRegistry::FGlobalSandbox::GetActiveName()
```

AST · строки 49–53

```
51 Объявляет — FSandboxAccess Access = GetSandboxAccess();
52 Возвращает Access.ActiveInstance ? Access.ActiveInstance->GetInitialMetaData().Name : FString()
```

<a id="sym-333408"></a>

## UE::ToolsetRegistry::FGlobalSandbox::Enter

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/SandboxLibrary.cpp, строка 55 · function

```
bool UE::ToolsetRegistry::FGlobalSandbox::Enter(const FString & Name,const FString & Description)
```

AST · строки 55–103

```
57 Объявляет — using namespace UE::FileSandboxCore;
59 Объявляет — FSandboxAccess Access = GetSandboxAccess(/*bLogErrorIfNoManager=*/true);
60 Если (!Access.Manager)
62   Возвращает false
65 Объявляет — ISandboxManager* Manager = Access.Manager;
68 Если (Access.ActiveInstance)
70   Если (Access.ActiveInstance->GetInitialMetaData().Name == Name)
72     Возвращает true
76   Объявляет — FLeaveSandboxResult LeaveResult = Manager->LeaveSandbox();
77   Если (LeaveResult.ErrorCode != ELeaveSandboxErrorCode::Success)
79     Вызывает UE_LOGF(LogToolsetRegistry, Error, "Failed to leave active sandbox before entering '%ls'", *Name)
80     Возвращает false
85 Объявляет — FLoadSandboxResult LoadResult = Manager->LoadNamedSandbox(FLoadSandboxByNameArgs(Name));
86 Если (LoadResult.HasValue())
88   Вызывает UE_LOGF(LogToolsetRegistry, Display, "Resumed existing sandbox: %ls", *Name)
89   Возвращает true
93 Объявляет — FNewSandboxArgs CreateArgs(Name, Description);
94 Объявляет — FNewSandboxResult CreateResult = Manager->CreateNewSandbox(CreateArgs);
95 Если (CreateResult.HasValue())
97   Вызывает UE_LOGF(LogToolsetRegistry, Display, "Created new sandbox: %ls", *Name)
98   Возвращает true
101 Вызывает UE_LOGF(LogToolsetRegistry, Error, "Failed to enter sandbox: %ls", *Name)
102 Возвращает false
```

<a id="sym-333409"></a>

## UE::ToolsetRegistry::FGlobalSandbox::Leave

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/SandboxLibrary.cpp, строка 105 · function

```
bool UE::ToolsetRegistry::FGlobalSandbox::Leave()
```

AST · строки 105–117

```
107 Объявляет — using namespace UE::FileSandboxCore;
109 Объявляет — FSandboxAccess Access = GetSandboxAccess();
110 Если (!Access.Manager || !Access.ActiveInstance)
112   Возвращает true
115 Объявляет — FLeaveSandboxResult Result = Access.Manager->LeaveSandbox();
116 Возвращает Result.ErrorCode == ELeaveSandboxErrorCode::Success
```

<a id="sym-333410"></a>

## UE::ToolsetRegistry::FGlobalSandbox::GetChanges

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/SandboxLibrary.cpp, строка 119 · function

```
TArray<UE::FileSandboxCore::FSandboxedFileChangeInfo> UE::ToolsetRegistry::FGlobalSandbox::GetChanges()
```

AST · строки 119–139

```
121 Объявляет — using namespace UE::FileSandboxCore;
123 Объявляет — TArray<FSandboxedFileChangeInfo> Changes;
124 Объявляет — ISandboxInstance* Instance = GetSandboxAccess().ActiveInstance;
125 Если (!Instance)
127   Возвращает {}
130 Вызывает Instance->EnumerateFileChanges( [&Changes](const FSandboxedFileChangeInfo& Info) -> EBreakBehavior { Changes.Add(Info); return EBreakBehavior::Continue; }, EFileEnumerationFlags::All)
138 Возвращает Changes
```

<a id="sym-333411"></a>

## UE::ToolsetRegistry::FGlobalSandbox::GetChanges::__anon481abae80202

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/SandboxLibrary.cpp, строка 132 · function

```
EBreakBehavior UE::ToolsetRegistry::FGlobalSandbox::GetChanges::__anon481abae80202(const FSandboxedFileChangeInfo& Info)
```

Лямбда AST · строки 132–135

```
131 Захват лямбды — [&Changes]
133 Вызывает Changes.Add(Info)
134 Возвращает EBreakBehavior::Continue
```

<a id="sym-333412"></a>

## UE::ToolsetRegistry::FGlobalSandbox::Persist

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/SandboxLibrary.cpp, строка 141 · function

```
bool UE::ToolsetRegistry::FGlobalSandbox::Persist(const TArray<FString> & Files)
```

AST · строки 141–161

```
143 Объявляет — using namespace UE::FileSandboxCore;
145 Объявляет — ISandboxInstance* Instance = GetSandboxAccess().ActiveInstance;
146 Если (!Instance)
148   Вызывает UE_LOGF(LogToolsetRegistry, Error, "No active sandbox to persist")
149   Возвращает false
152 Если (Files.IsEmpty())
154   Возвращает Instance->PersistAll()
157 Объявляет — FPersistArgs Args;
158 Записывает в Args.Files значение Files
159 Объявляет — FPersistResult Result = Instance->PersistSandbox(Args);
160 Возвращает Result.PersistStatus == EPersistStatus::Success
```

<a id="sym-333413"></a>

## UE::ToolsetRegistry::FGlobalSandbox::Discard

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/SandboxLibrary.cpp, строка 163 · function

```
bool UE::ToolsetRegistry::FGlobalSandbox::Discard()
```

AST · строки 163–176

```
165 Объявляет — using namespace UE::FileSandboxCore;
167 Объявляет — ISandboxInstance* Instance = GetSandboxAccess().ActiveInstance;
168 Если (!Instance)
170   Вызывает UE_LOGF(LogToolsetRegistry, Error, "No active sandbox to discard")
171   Возвращает false
174 Вызывает Instance->RevertAll()
175 Возвращает true
```

<a id="sym-333414"></a>

## UE::ToolsetRegistry::FGlobalSandbox::DiscardFiles

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/SandboxLibrary.cpp, строка 178 · function

```
bool UE::ToolsetRegistry::FGlobalSandbox::DiscardFiles(const TArray<FString> & Files)
```

AST · строки 178–204

```
180 Если (Files.IsEmpty())
182   Вызывает UE_LOGF(LogToolsetRegistry, Error, "DiscardFiles called with empty file list; ignoring to avoid discarding all sandbox changes")
184   Возвращает false
187 Объявляет — using namespace UE::FileSandboxCore;
189 Объявляет — ISandboxInstance* Instance = GetSandboxAccess().ActiveInstance;
190 Если (!Instance)
192   Вызывает UE_LOGF(LogToolsetRegistry, Error, "No active sandbox to discard files from")
193   Возвращает false
196 Объявляет — FRevertResult Result = Instance->RevertSandbox(FRevertArgs(Files));
200 Вызывает UE_LOGF(LogToolsetRegistry, Verbose, "RevertSandbox: %d package(s) pending hot-reload, %d package(s) pending purge", Result.PackagesPendingHotReload.Num(), Result.PackagesPendingPurge.Num())
203 Возвращает true
```

<a id="sym-333415"></a>

## UToolCallAsyncResult::GetValueAsJson

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ToolCallAsyncResult.cpp, строка 20 · function

```
TSharedPtr<FJsonValue> UToolCallAsyncResult::GetValueAsJson() const
```

AST · строки 20–42

```
22 Если (!bIsComplete || !Error.IsEmpty())
22   Возвращает TSharedPtr<FJsonValue>()
24 Объявляет — UClass* Class = GetClass();
25 Вызывает check(Class)
26 Объявляет — FProperty* Property = Class->FindPropertyByName(*ValuePropertyName);
27 Если (!Property)
29   Вызывает UE_LOGF( LogToolsetRegistry, Error, "Unable to get Value property from class '%ls'", *Class->GetName())
32   Возвращает TSharedPtr<FJsonValue>()
38 Объявляет — const uint8* PropertyValuePointer = reinterpret_cast<const uint8*>(this) + Property->GetOffset_ForInternal();
40 Возвращает UE::ToolsetRegistry::Internal::ToolsetJson::PropertyToJsonData( Property, PropertyValuePointer)
```

<a id="sym-333416"></a>

## UToolCallAsyncResult::GetValueAsJsonString

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ToolCallAsyncResult.cpp, строка 44 · function

```
FString UToolCallAsyncResult::GetValueAsJsonString() const
```

AST · строки 44–55

```
46 Если (Error.IsEmpty())
48   Объявляет — TSharedPtr<FJsonValue> JsonValue = GetValueAsJson();
49   Если (JsonValue)
51     Возвращает UE::ToolsetRegistry::Internal::JsonToString(JsonValue.ToSharedRef())
54 Возвращает TEXT("")
```

<a id="sym-333417"></a>

## UToolCallAsyncResult::SetError

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ToolCallAsyncResult.cpp, строка 57 · function

```
bool UToolCallAsyncResult::SetError(const FString & InError)
```

AST · строки 57–72

```
59 Если (InError.Len() == 0)
61   Вызывает UE_LOGF( LogToolsetRegistry, Error, "Attempted to complete '%ls' with an empty error!", *GetClass()->GetName())
65   Возвращает false
67 Возвращает MaybeBroadcastCompletion( [this, CopiedError = InError]() mutable -> void { this->Error = MoveTemp(CopiedError); })
```

<a id="sym-333418"></a>

## UToolCallAsyncResult::SetError::__anon4a74eefb0102

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ToolCallAsyncResult.cpp, строка 69 · function

```
UToolCallAsyncResult::SetError::__anon4a74eefb0102()
```

Лямбда AST · строки 69–71

```
68 Захват лямбды — [this, CopiedError = InError]
70 Записывает в this->Error значение MoveTemp(CopiedError)
```

<a id="sym-333419"></a>

## UToolCallAsyncResult::BroadcastOnCompletedIfComplete

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ToolCallAsyncResult.cpp, строка 74 · function

```
bool UToolCallAsyncResult::BroadcastOnCompletedIfComplete()
```

AST · строки 74–84

```
76 Объявляет — bool bAlreadyComplete = GetIsComplete();
77 Если (bAlreadyComplete)
79   Объявляет — TStrongObjectPtr<UToolCallAsyncResult> Result(this);
80   Вызывает UE::ToolsetRegistry::Internal::RunOnMainThread( [Result = MoveTemp(Result)]() -> void { Result->BroadcastOnCompleted(); })
83 Возвращает bAlreadyComplete
```

<a id="sym-333420"></a>

## UToolCallAsyncResult::BroadcastOnCompletedIfComplete::__anon4a74eefb0202

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ToolCallAsyncResult.cpp, строка 81 · function

```
void UToolCallAsyncResult::BroadcastOnCompletedIfComplete::__anon4a74eefb0202()
```

Лямбда AST · строки 81–81

```
81 Захват лямбды — [Result = MoveTemp(Result)]
81 Вызывает Result->BroadcastOnCompleted()
```

<a id="sym-333421"></a>

## UToolCallAsyncResult::MaybeBroadcastCompletion

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ToolCallAsyncResult.cpp, строка 86 · function

```
bool UToolCallAsyncResult::MaybeBroadcastCompletion(TFunction<void ()> && SetFinalState)
```

AST · строки 86–104

```
89 Если (GetIsComplete())
91   Вызывает UE_LOGF( LogToolsetRegistry, Error, "Unable to complete '%ls' more than once", *GetClass()->GetName())
94   Возвращает false
96 Объявляет — TStrongObjectPtr<UToolCallAsyncResult> Result(this);
97 Вызывает UE::ToolsetRegistry::Internal::RunOnMainThread( [Result = MoveTemp(Result), SetFinalState = MoveTemp(SetFinalState)]() -> void { SetFinalState(); Result->BroadcastOnCompleted(); })
103 Возвращает true
```

<a id="sym-333422"></a>

## UToolCallAsyncResult::MaybeBroadcastCompletion::__anon4a74eefb0302

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ToolCallAsyncResult.cpp, строка 99 · function

```
void UToolCallAsyncResult::MaybeBroadcastCompletion::__anon4a74eefb0302()
```

Лямбда AST · строки 99–102

```
98 Захват лямбды — [Result = MoveTemp(Result), SetFinalState = MoveTemp(SetFinalState)]
100 Вызывает SetFinalState()
101 Вызывает Result->BroadcastOnCompleted()
```

<a id="sym-333423"></a>

## UToolCallAsyncResult::SetIsComplete

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ToolCallAsyncResult.cpp, строка 106 · function

```
void UToolCallAsyncResult::SetIsComplete()
```

AST · строки 106–110

```
108 Объявляет — UE::TUniqueLock Lock(CompletedLock);
109 Записывает в bIsComplete значение true
```

<a id="sym-333424"></a>

## UToolCallAsyncResult::GetIsComplete

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ToolCallAsyncResult.cpp, строка 112 · function

```
bool UToolCallAsyncResult::GetIsComplete() const
```

AST · строки 112–116

```
114 Объявляет — UE::TUniqueLock Lock(CompletedLock);
115 Возвращает bIsComplete
```

<a id="sym-333425"></a>

## UToolCallAsyncResult::BroadcastOnCompleted

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ToolCallAsyncResult.cpp, строка 118 · function

```
void UToolCallAsyncResult::BroadcastOnCompleted()
```

AST · строки 118–124

```
120 Вызывает ensureAlways(IsInGameThread())
121 Вызывает SetIsComplete()
122 Вызывает OnCompleted.Broadcast(this)
123 Вызывает OnCompleted.Clear()
```

<a id="sym-333426"></a>

## UToolCallAsyncResult::GetValueJsonSchema

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ToolCallAsyncResult.cpp, строка 126 · function

```
TSharedRef<FJsonObject> UToolCallAsyncResult::GetValueJsonSchema(TSubclassOf<UToolCallAsyncResult> Class)
```

AST · строки 126–138

```
129 Объявляет — using namespace UE::ToolsetRegistry::Internal;
130 Вызывает check(Class)
131 Объявляет — FProperty* Property = Class->FindPropertyByName(*ValuePropertyName);
132 Объявляет — TSharedPtr<FJsonObject> Schema = Property ? ToolsetJson::PropertyToJsonSchema(Property) : UToolCallAsyncResultVoid::GetValueJsonSchema();
136 Вызывает check(Schema.IsValid())
137 Возвращает Schema.ToSharedRef()
```

<a id="sym-333427"></a>

## UToolCallAsyncResult::MatchesProperty

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ToolCallAsyncResult.cpp, строка 140 · function

```
UClass * UToolCallAsyncResult::MatchesProperty(TNotNull<const FProperty * > Property)
```

AST · строки 140–150

```
142 Объявляет — TObjectPtr<UClass> Class;
143 Объявляет — const FObjectProperty* ObjectProperty = CastField<FObjectProperty>(Property);
144 Если (ObjectProperty)
146   Записывает в Class значение ObjectProperty->PropertyClass
147   Если (!Class->IsChildOf<UToolCallAsyncResult>())
147     Записывает в Class значение nullptr
149 Возвращает Class
```

<a id="sym-333428"></a>

## UToolCallAsyncResultFutureHandler::~UToolCallAsyncResultFutureHandler

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ToolCallAsyncResultFutureHandler.cpp, строка 12 · function

```
UToolCallAsyncResultFutureHandler::~UToolCallAsyncResultFutureHandler()
```

Передаёт управление Unsubscribe с аргументами true. Сам вызов записан как отдельная инструкция.

AST · строки 12–15

```
14 Вызывает Unsubscribe(true)
```

<a id="sym-333429"></a>

## UToolCallAsyncResultFutureHandler::GetValueAsJson

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ToolCallAsyncResultFutureHandler.cpp, строка 18 · function

```
TFuture<UE::ToolsetRegistry::FJsonValueOrError> UToolCallAsyncResultFutureHandler::GetValueAsJson()
```

AST · строки 18–31

```
20 Вызывает check(!bRetrievedFuture)
21 Записывает в bRetrievedFuture значение true
24 Объявляет — TStrongObjectPtr<UToolCallAsyncResultFutureHandler> This(this);
25 Возвращает ResultPromise.GetFuture().Next( [This](UE::ToolsetRegistry::FJsonValueOrError&& Result) -> UE::ToolsetRegistry::FJsonValueOrError { return Result; })
```

<a id="sym-333430"></a>

## UToolCallAsyncResultFutureHandler::GetValueAsJson::__anon40f720940102

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ToolCallAsyncResultFutureHandler.cpp, строка 28 · function

```
UE::ToolsetRegistry::FJsonValueOrError UToolCallAsyncResultFutureHandler::GetValueAsJson::__anon40f720940102(UE::ToolsetRegistry::FJsonValueOrError&& Result)
```

Лямбда AST · строки 28–30

```
26 Захват лямбды — [This]
29 Возвращает Result
```

<a id="sym-333431"></a>

## UToolCallAsyncResultFutureHandler::Subscribe

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ToolCallAsyncResultFutureHandler.cpp, строка 33 · function

```
void UToolCallAsyncResultFutureHandler::Subscribe(UToolCallAsyncResult * ResultIn)
```

AST · строки 33–41

```
35 Вызывает check(IsInGameThread())
36 Вызывает check(ResultIn)
37 Вызывает check(!Result)
38 Записывает в Result значение ResultIn
39 Вызывает Result->OnCompleted.AddUniqueDynamic(this, &ThisClass::OnCompleted)
40 Вызывает Result->BroadcastOnCompletedIfComplete()
```

<a id="sym-333432"></a>

## UToolCallAsyncResultFutureHandler::Unsubscribe

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ToolCallAsyncResultFutureHandler.cpp, строка 43 · function

```
void UToolCallAsyncResultFutureHandler::Unsubscribe()
```

Передаёт управление Unsubscribe с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 43–46

```
45 Вызывает Unsubscribe(false)
```

<a id="sym-333433"></a>

## UToolCallAsyncResultFutureHandler::Unsubscribe

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ToolCallAsyncResultFutureHandler.cpp, строка 48 · function

```
void UToolCallAsyncResultFutureHandler::Unsubscribe(bool bIsDestructing)
```

AST · строки 48–62

```
50 Вызывает check(IsInGameThread())
52 Если (!bOnCompletedHandled)
54   Вызывает ResultPromise.SetValue(MakeError(CanceledError))
55   Если (!bIsDestructing && Result)
57     Вызывает Result->OnCompleted.RemoveDynamic(this, &ThisClass::OnCompleted)
60 Записывает в bOnCompletedHandled значение true
61 Записывает в Result значение nullptr
```

<a id="sym-333434"></a>

## UToolCallAsyncResultFutureHandler::OnCompleted

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ToolCallAsyncResultFutureHandler.cpp, строка 64 · function

```
void UToolCallAsyncResultFutureHandler::OnCompleted(UToolCallAsyncResult * ResultIn)
```

AST · строки 64–81

```
66 Вызывает check(IsInGameThread())
67 Вызывает check(Result == ResultIn)
68 Вызывает check(Result->bIsComplete)
69 Вызывает check(!bOnCompletedHandled)
70 Объявляет — const FString& Error = Result->Error;
71 Если (Error.IsEmpty())
73   Вызывает ResultPromise.SetValue(MakeValue(Result->GetValueAsJson()))
75 Иначе
77   Вызывает ResultPromise.SetValue(MakeError(Error))
79 Записывает в bOnCompletedHandled значение true
80 Вызывает Unsubscribe()
```

<a id="sym-333435"></a>

## UToolCallAsyncResultFutureHandler::Create

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ToolCallAsyncResultFutureHandler.cpp, строка 84 · function

```
TStrongObjectPtr<UToolCallAsyncResultFutureHandler> UToolCallAsyncResultFutureHandler::Create(TObjectPtr<UToolCallAsyncResult> Result)
```

AST · строки 84–90

```
86 Объявляет — UToolCallAsyncResultFutureHandler* OnCompletedHandler = NewObject<UToolCallAsyncResultFutureHandler>();
88 Вызывает OnCompletedHandler->Subscribe(Result)
89 Возвращает TStrongObjectPtr<UToolCallAsyncResultFutureHandler>(OnCompletedHandler)
```

<a id="sym-333436"></a>

## UToolCallAsyncResultVoid::GetValueAsJson

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ToolCallAsyncResultVoid.cpp, строка 11 · function

```
TSharedPtr<FJsonValue> UToolCallAsyncResultVoid::GetValueAsJson() const
```

AST · строки 11–14

```
13 Возвращает bIsComplete ? MakeShared<FJsonValueNull>() : TSharedPtr<FJsonValue>()
```

<a id="sym-333437"></a>

## UToolCallAsyncResultVoid::GetValueJsonSchema

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ToolCallAsyncResultVoid.cpp, строка 16 · function

```
TSharedRef<FJsonObject> UToolCallAsyncResultVoid::GetValueJsonSchema()
```

AST · строки 16–19

```
18 Возвращает UE::ToolsetRegistry::Internal::CreateJsonSchema(TEXT("Always null"), EJson::Null)
```

<a id="sym-333438"></a>

## UE::ToolsetRegistry::FToolCallExceptionHandler::FToolCallExceptionHandler

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ToolCallExceptionHandler.cpp, строка 14 · function

```
UE::ToolsetRegistry::FToolCallExceptionHandler::FToolCallExceptionHandler()
```

AST · строки 14–20

```
15 Инициализирует — : ScriptExceptionHandle( FDelegateHandleRaii::Create( FBlueprintCoreDelegates::OnScriptException, FBlueprintCoreDelegates::OnScriptException.AddRaw( this, &FToolCallExceptionHandler::OnScriptException)))
20 Пустое тело функции.
```

<a id="sym-333439"></a>

## UE::ToolsetRegistry::FToolCallExceptionHandler::OnScriptException

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ToolCallExceptionHandler.cpp, строка 22 · function

```
void UE::ToolsetRegistry::FToolCallExceptionHandler::OnScriptException(const UObject * ActiveObject,const FFrame & StackFrame,const FBlueprintExceptionInfo & Info)
```

AST · строки 22–30

```
25 Объявляет — TOptional<FString> ErrorMessage = GetBlueprintExceptionMessage(Info, StackFrame);
26 Если (ErrorMessage.IsSet())
28   Вызывает AddToExceptionMessage(ErrorMessage.GetValue())
```

<a id="sym-333440"></a>

## UE::ToolsetRegistry::FToolCallExceptionHandler::GetBackupExceptionMessage

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ToolCallExceptionHandler.cpp, строка 32 · function

```
FString UE::ToolsetRegistry::FToolCallExceptionHandler::GetBackupExceptionMessage(const FString & ExceptionTypeName,const FFrame & StackFrame)
```

AST · строки 32–58

```
36 Объявляет — FString FallbackExceptionMessage;
37 Если (StackFrame.PreviousTrackingFrame && StackFrame.PreviousTrackingFrame->Object && StackFrame.PreviousTrackingFrame->Node)
41   Записывает в FallbackExceptionMessage значение FString::Printf( TEXT("%s in %s.%s"), *ExceptionTypeName, *StackFrame.PreviousTrackingFrame->Object->GetName(), *StackFrame.PreviousTrackingFrame->Node->GetName())
46 Иначе
46   Если (StackFrame.Object && StackFrame.Node)
48     Записывает в FallbackExceptionMessage значение FString::Printf( TEXT("%s in %s.%s"), *ExceptionTypeName, *StackFrame.Object->GetName(), *StackFrame.Node->GetName())
53   Иначе
55     Записывает в FallbackExceptionMessage значение ExceptionTypeName
57 Возвращает FallbackExceptionMessage
```

<a id="sym-333441"></a>

## UE::ToolsetRegistry::FToolCallExceptionHandler::GetBlueprintExceptionMessage

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ToolCallExceptionHandler.cpp, строка 60 · function

```
TOptional<FString> UE::ToolsetRegistry::FToolCallExceptionHandler::GetBlueprintExceptionMessage(const FBlueprintExceptionInfo & Info,const FFrame & StackFrame)
```

AST · строки 60–76

```
63 Объявляет — const FText& Description = Info.GetDescription();
64 Если (!Description.IsEmpty())
64   Возвращает Description.ToString()
66 Объявляет — EBlueprintExceptionType::Type ExceptionType = Info.GetType();
67 Объявляет — const FString* ErrorString = UE::ToolsetRegistry::Internal::HandledBlueprintExceptionTypeToErrorStrings.Find( ExceptionType);
70 Если (ErrorString)
70   Возвращает GetBackupExceptionMessage(*ErrorString, StackFrame)
72 Вызывает checkfSlow( UE::ToolsetRegistry::Internal::IgnoredBlueprintExceptionTypes.Contains(ExceptionType), TEXT("Unhandled exception type %d"), ExceptionType)
75 Возвращает TOptional<FString>()
```

<a id="sym-333442"></a>

## UE::ToolsetRegistry::FToolCallExceptionHandler::AddToExceptionMessage

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ToolCallExceptionHandler.cpp, строка 78 · function

```
void UE::ToolsetRegistry::FToolCallExceptionHandler::AddToExceptionMessage(const FString & NewMessage)
```

AST · строки 78–92

```
80 Если (NewMessage.IsEmpty())
82   Завершает вызов без значения
84 Иначе
84   Если (ScriptException.IsEmpty())
86     Записывает в ScriptException значение NewMessage
88   Иначе
90     Обновляет ScriptException операцией += с FString::Printf(TEXT("\n%s"), *NewMessage)
```

<a id="sym-333443"></a>

## UE::ToolsetRegistry::FToolCallExceptionHandler::CaptureErrorsIn

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ToolCallExceptionHandler.cpp, строка 94 · function

```
void UE::ToolsetRegistry::FToolCallExceptionHandler::CaptureErrorsIn(TFunction<void ()> && Func)
```

AST · строки 94–97

```
96 Вызывает UE::ToolsetRegistry::Internal::CallWithinBlueprintScript(MoveTemp(Func))
```

<a id="sym-333444"></a>

## UE::ToolsetRegistry::Internal::CallWithinBlueprintScript

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ToolCallExceptionHandlerInternal.cpp, строка 30 · function

```
void UE::ToolsetRegistry::Internal::CallWithinBlueprintScript(TFunction<void ()> && Func)
```

AST · строки 30–33

```
32 Вызывает NewObject<UToolCallExceptionHandlerTestScope>()->CallFunction(MoveTemp(Func))
```

<a id="sym-333445"></a>

## UE::ToolsetRegistry::Internal::CallWithinBlueprintScript

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ToolCallExceptionHandlerInternal.h, строка 21 · prototype

```
void UE::ToolsetRegistry::Internal::CallWithinBlueprintScript(TFunction<void ()> && Func)
```

[Разбор связанной реализации](symbols-0334.md#sym-333444)

Комментарий исходника

```
Call a function within the scope of a blueprint script.
```

<a id="sym-333446"></a>

## UToolCallExceptionHandlerTestScope::CallFunction

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ToolCallExceptionHandlerTestScope.cpp, строка 8 · function

```
void UToolCallExceptionHandlerTestScope::CallFunction(TFunction<void ()> && Func)
```

AST · строки 8–17

```
10 Записывает в FunctionToCall значение MoveTemp(Func)
12 Объявляет — UFunction* CallFunctionInternalObject = FindFunctionChecked(FName(TEXT("CallFunctionInternal")));
14 Вызывает ProcessEvent(CallFunctionInternalObject, nullptr)
16 Вызывает FunctionToCall.Reset()
```

<a id="sym-333447"></a>

## UToolCallExceptionHandlerTestScope::CallFunctionInternal

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ToolCallExceptionHandlerTestScope.cpp, строка 19 · function

```
void UToolCallExceptionHandlerTestScope::CallFunctionInternal()
```

AST · строки 19–22

```
21 Если (FunctionToCall.IsSet())
21   Вызывает FunctionToCall()
```

<a id="sym-333448"></a>

## UToolCallExceptionHandlerTestScope::CallFunction

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ToolCallExceptionHandlerTestScope.h, строка 23 · prototype

```
void UToolCallExceptionHandlerTestScope::CallFunction(TFunction<void ()> && Func)
```

[Разбор связанной реализации](symbols-0334.md#sym-333446)

Комментарий исходника

```
Call the specified function within a blueprint execution context.
```

<a id="sym-333449"></a>

## UToolCallExceptionHandlerTestScope::CallFunctionInternal

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ToolCallExceptionHandlerTestScope.h, строка 28 · prototype

```
void UToolCallExceptionHandlerTestScope::CallFunctionInternal()
```

[Разбор связанной реализации](symbols-0334.md#sym-333447)

Комментарий исходника

```
Calls FunctionToCall if set.
```

<a id="sym-333450"></a>

## UE::ToolsetRegistry::TryGetToolName

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/Toolset.cpp, строка 16 · function

```
TOptional<FString> UE::ToolsetRegistry::TryGetToolName(const TSharedPtr<FJsonValue> & ToolValue)
```

AST · строки 16–26

```
18 Объявляет — const TSharedPtr<FJsonObject>* ToolObject;
19 Объявляет — FString Name;
20 Если (ToolValue->TryGetObject(ToolObject) && (*ToolObject)->TryGetStringField(TEXT("name"), Name))
23   Возвращает Name
25 Возвращает {}
```

<a id="sym-333451"></a>

## UE::ToolsetRegistry::FToolset::FToolset

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/Toolset.cpp, строка 28 · prototype

```
UE::ToolsetRegistry::FToolset::FToolset()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-333452"></a>

## UE::ToolsetRegistry::FToolset::~FToolset

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/Toolset.cpp, строка 30 · prototype

```
UE::ToolsetRegistry::FToolset::~FToolset()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-333453"></a>

## UE::ToolsetRegistry::FToolset::ExecuteTool

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/Toolset.cpp, строка 32 · function

```
TFuture<TValueOrError<FString,FString>> UE::ToolsetRegistry::FToolset::ExecuteTool(const FString & ToolName,const FString & JsonInput)
```

AST · строки 32–47

```
35 Если (!IsEnabled())
37   Возвращает MakeFulfilledPromise<TValueOrError<FString, FString>>( MakeError(FString(TEXT("Toolset not found")))).GetFuture()
40 Объявляет — const FString FullToolName = GetToolsetName() + TEXT(".") + ToolName;
41 Если (!IsToolEnabled(FullToolName))
43   Возвращает MakeFulfilledPromise<TValueOrError<FString, FString>>( MakeError(FString(TEXT("Tool not found")))).GetFuture()
46 Возвращает ExecuteToolInternal(ToolName, JsonInput)
```

<a id="sym-333454"></a>

## UE::ToolsetRegistry::FToolset::IsEnabled

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/Toolset.cpp, строка 49 · function

```
bool UE::ToolsetRegistry::FToolset::IsEnabled() const
```

AST · строки 49–52

```
51 Возвращает bEnabled
```

<a id="sym-333455"></a>

## UE::ToolsetRegistry::FToolset::SetEnabled

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/Toolset.cpp, строка 54 · function

```
void UE::ToolsetRegistry::FToolset::SetEnabled(bool bInEnabled)
```

Выполняет присваивание bEnabled из bInEnabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 54–57

```
56 Записывает в bEnabled значение bInEnabled
```

<a id="sym-333456"></a>

## UE::ToolsetRegistry::FToolset::SetNameFilters

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/Toolset.cpp, строка 59 · function

```
void UE::ToolsetRegistry::FToolset::SetNameFilters(const TArray<FString> & BlockPatterns,const TArray<FString> & AllowPatterns)
```

AST · строки 59–88

```
63 Объявляет — TArray<FRegexPattern> CompiledBlock = Internal::CompilePatterns(BlockPatterns);
64 Объявляет — TArray<FRegexPattern> CompiledAllow = Internal::CompilePatterns(AllowPatterns);
67 Вызывает SetEnabled(Internal::IsNameAllowed(GetToolsetName(), CompiledBlock, CompiledAllow))
70 Вызывает DisabledTools.Empty()
71 Если (BlockPatterns.IsEmpty() && AllowPatterns.IsEmpty())
73   Завершает вызов без значения
76 Объявляет — TArray<FString> ToolNames = ListToolNames();
77 Перебор — for (const FString& ToolName : ToolNames)
79   Если (!Internal::IsNameAllowed(ToolName, CompiledBlock, CompiledAllow))
81     Вызывает DisabledTools.Add(ToolName)
84 Если (!ToolNames.IsEmpty() && DisabledTools.Num() == ToolNames.Num())
86   Вызывает SetEnabled(false)
```

<a id="sym-333457"></a>

## UE::ToolsetRegistry::FToolset::IsToolEnabled

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/Toolset.cpp, строка 90 · function

```
bool UE::ToolsetRegistry::FToolset::IsToolEnabled(const FString & FullToolName) const
```

AST · строки 90–93

```
92 Возвращает IsEnabled() && !DisabledTools.Contains(FullToolName)
```

<a id="sym-333458"></a>

## UE::ToolsetRegistry::FToolset::ListToolNames

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/Toolset.cpp, строка 95 · function

```
TArray<FString> UE::ToolsetRegistry::FToolset::ListToolNames() const
```

AST · строки 95–113

```
97 Объявляет — TSharedPtr<FJsonObject> Object = Internal::JsonStringToJsonObject(GetJsonSchemaInternal());
98 Объявляет — const TArray<TSharedPtr<FJsonValue>>* Tools = nullptr;
99 Если (!Object.IsValid() || !Object->TryGetArrayField(TEXT("tools"), Tools))
101   Возвращает {}
104 Объявляет — TArray<FString> ToolNames;
105 Перебор — for (const TSharedPtr<FJsonValue>& ToolValue : *Tools)
107   Если (TOptional<FString> Name = TryGetToolName(ToolValue))
109     Вызывает ToolNames.Add(Name.GetValue())
112 Возвращает ToolNames
```

<a id="sym-333459"></a>

## UE::ToolsetRegistry::FToolset::GetJsonSchema

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/Toolset.cpp, строка 115 · function

```
FString UE::ToolsetRegistry::FToolset::GetJsonSchema() const
```

AST · строки 115–158

```
117 Если (!IsEnabled())
119   Возвращает FString()
122 Объявляет — FString Schema = GetJsonSchemaInternal();
124 Если (DisabledTools.IsEmpty())
126   Возвращает Schema
129 Объявляет — TSharedPtr<FJsonObject> Object = Internal::JsonStringToJsonObject(Schema);
130 Объявляет — const TArray<TSharedPtr<FJsonValue>>* Tools = nullptr;
131 Если (!Object.IsValid() || !Object->TryGetArrayField(TEXT("tools"), Tools))
133   Возвращает Schema
136 Объявляет — TArray<TSharedPtr<FJsonValue>> FilteredTools;
137 Перебор — for (const TSharedPtr<FJsonValue>& ToolValue : *Tools)
139   Объявляет — TOptional<FString> ToolName = TryGetToolName(ToolValue);
140   Если (!ToolName.IsSet() || IsToolEnabled(ToolName.GetValue()))
142     Вызывает FilteredTools.Add(ToolValue)
146 Если (FilteredTools.Num() == Tools->Num())
148   Возвращает Schema
151 Если (FilteredTools.IsEmpty())
153   Возвращает FString()
156 Вызывает Object->SetArrayField(TEXT("tools"), FilteredTools)
157 Возвращает Internal::JsonToString(Object.ToSharedRef())
```

<a id="sym-333460"></a>

## UToolsetDefinition::IsFunctionAICallable

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ToolsetDefinition.cpp, строка 7 · function

```
TValueOrError<bool,FString> UToolsetDefinition::IsFunctionAICallable(const TObjectPtr<const UFunction> & Function)
```

AST · строки 7–28

```
9 Вызывает check(Function)
11 Объявляет — static const FName AIIgnoreName(TEXT("AIIgnore"));
12 Если (Function->HasMetaData(AIIgnoreName))
14   Возвращает MakeValue<bool>(false)
17 Если (!Function->HasAllFunctionFlags(FUNC_Static))
19   Возвращает MakeError<FString>(TEXT("is not static"))
22 Объявляет — static const FName AICallableName(TEXT("AICallable"));
23 Если (!Function->HasMetaData(AICallableName))
25   Возвращает MakeError<FString>(TEXT("is not AICallable"))
27 Возвращает MakeValue<bool>(true)
```

<a id="sym-333461"></a>

## EncodeImage

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ToolsetImage.cpp, строка 13 · function

```
void EncodeImage(const TSharedPtr<IImageWrapper> & ImageWrapper,FString & OutData)
```

AST · строки 13–17

```
15 Объявляет — const TArray64<uint8>& CompressedData = ImageWrapper->GetCompressed();
16 Записывает в OutData значение FBase64::Encode(CompressedData.GetData(), CompressedData.Num())
```

<a id="sym-333462"></a>

## FToolsetImage::SetFromBitmap

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ToolsetImage.cpp, строка 19 · function

```
bool FToolsetImage::SetFromBitmap(const TArray<FColor> & Bitmap,FIntPoint Dimensions,ERGBFormat Format)
```

AST · строки 19–33

```
21 Объявляет — IImageWrapperModule& ImageWrapperModule = FModuleManager::LoadModuleChecked<IImageWrapperModule>("ImageWrapper");
22 Объявляет — TSharedPtr<IImageWrapper> ImageWrapper = ImageWrapperModule.CreateImageWrapper(EImageFormat::PNG);
24 Если (ImageWrapper.IsValid() && ImageWrapper->SetRaw(Bitmap.GetData(), Bitmap.Num() * sizeof(FColor), Dimensions.X, Dimensions.Y, Format, 8))
27   Вызывает EncodeImage(ImageWrapper, Data)
28   Записывает в MimeType значение TEXT("image/png")
29   Возвращает true
32 Возвращает false
```

<a id="sym-333463"></a>

## FToolsetImage::SetFromFile

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ToolsetImage.cpp, строка 35 · function

```
bool FToolsetImage::SetFromFile(const FString & Path)
```

AST · строки 35–60

```
37 Объявляет — TArray<uint8> ImageData;
38 Если (!FFileHelper::LoadFileToArray(ImageData, *Path))
40   Возвращает false
43 Объявляет — IImageWrapperModule& ImageWrapperModule = FModuleManager::LoadModuleChecked<IImageWrapperModule>("ImageWrapper");
45 Объявляет — EImageFormat ImageFormat = ImageWrapperModule.DetectImageFormat(ImageData.GetData(), ImageData.Num());
46 Если (ImageFormat != EImageFormat::PNG)
48   Возвращает false
51 Объявляет — TSharedPtr<IImageWrapper> ImageWrapper = ImageWrapperModule.CreateImageWrapper(ImageFormat);
52 Если (!ImageWrapper.IsValid() || !ImageWrapper->SetCompressed(ImageData.GetData(), ImageData.Num()))
54   Возвращает false
57 Вызывает EncodeImage(ImageWrapper, Data)
58 Записывает в MimeType значение TEXT("image/png")
59 Возвращает true
```

<a id="sym-333464"></a>

## __anon395538080111::RequiredModules::RequiredModules

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ToolsetJson.cpp, строка 24 · function

```
__anon395538080111::RequiredModules::RequiredModules()
```

AST · строки 24–27

```
26 Вызывает FModuleManager::Get().LoadModuleChecked(TEXT("JsonUtilitiesEditor"))
```

<a id="sym-333465"></a>

## __anon395538080111::RequiredModules::EnsureLoaded

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ToolsetJson.cpp, строка 30 · function

```
void __anon395538080111::RequiredModules::EnsureLoaded()
```

AST · строки 30–35

```
34 Объявляет — static RequiredModules Load;
```

<a id="sym-333466"></a>

## __anon395538080111::GetCheckFlags

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ToolsetJson.cpp, строка 38 · function

```
EPropertyFlags __anon395538080111::GetCheckFlags(bool UserVisiblePropertiesOnly)
```

AST · строки 38–50

```
40 Объявляет — EPropertyFlags CheckFlags = CPF_None;
41 Если (UserVisiblePropertiesOnly)
43   Записывает в CheckFlags значение CPF_BlueprintVisible | CPF_BlueprintAssignable
44   Если (GEditor)
46     Обновляет CheckFlags операцией |= с CPF_Edit
49 Возвращает CheckFlags
```

<a id="sym-333467"></a>

## UE::ToolsetRegistry::Internal::ToolsetJson::CustomJsonSchema

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ToolsetJson.cpp, строка 59 · function

```
bool UE::ToolsetRegistry::Internal::ToolsetJson::CustomJsonSchema(const FProperty * Property,const FString & ParameterDefaultString,const TSharedRef<FJsonObject> & OutputSchema)
```

AST · строки 59–91

```
62 Вызывает RequiredModules::EnsureLoaded()
64 Если (UClass* Class = UToolCallAsyncResult::MatchesProperty(Property))
66   Вызывает FJsonObject::Duplicate(UToolCallAsyncResult::GetValueJsonSchema(Class), OutputSchema)
67   Возвращает true
70 Объявляет — auto ToolsetRegistrySubsystem = UToolsetRegistrySubsystem::Get(TEXT("CustomJsonSchema"));
71 Если (ToolsetRegistrySubsystem.HasValue())
73   Объявляет — auto Converter = ToolsetRegistrySubsystem.GetValue()->ToolsetRegistry.GetConverterForProperty(Property);
74   Если (Converter)
76     Если (ParameterDefaultString.IsEmpty())
78       Объявляет — TSharedPtr<FJsonObject> PropertyJson = Converter->PropertyToJsonSchema(Property);
79       Вызывает FJsonObject::Duplicate(PropertyJson, OutputSchema)
81     Иначе
83       Вызывает OutputSchema->SetField( TEXT("default"), Converter->PropertyToDefault(Property, ParameterDefaultString))
86     Возвращает true
90 Возвращает false
```

<a id="sym-333468"></a>

## UE::ToolsetRegistry::Internal::ToolsetJson::CustomImport

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ToolsetJson.cpp, строка 102 · function

```
bool UE::ToolsetRegistry::Internal::ToolsetJson::CustomImport(const TSharedPtr<FJsonValue> & JsonValue,FProperty * Property,void * Value,UObject * Outer,bool & bRejected)
```

AST · строки 102–123

```
106 Вызывает ensureAlways(JsonValue.IsValid())
107 Вызывает RequiredModules::EnsureLoaded()
109 Объявляет — auto ToolsetRegistrySubsystem = UToolsetRegistrySubsystem::Get(TEXT("CustomJsonImport"));
110 Если (ToolsetRegistrySubsystem.HasValue())
112   Объявляет — auto Converter = ToolsetRegistrySubsystem.GetValue()->ToolsetRegistry.GetConverterForProperty(Property);
113   Если (Converter)
115     Если (!Converter->JsonDataToProperty(JsonValue, Property, Value, Outer))
117       Записывает в bRejected значение true
119     Возвращает true
122 Возвращает false
```

<a id="sym-333469"></a>

## UE::ToolsetRegistry::Internal::ToolsetJson::CustomExport

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ToolsetJson.cpp, строка 127 · function

```
TSharedPtr<FJsonValue> UE::ToolsetRegistry::Internal::ToolsetJson::CustomExport(FProperty * Property,const void * Value)
```

AST · строки 127–148

```
129 Вызывает RequiredModules::EnsureLoaded()
131 Если (auto Result = PropertyValueAsObject<UToolCallAsyncResult>(Property, Value); Result.IsSet())
134   Возвращает *Result ? (*Result)->GetValueAsJson() : nullptr
137 Объявляет — auto ToolsetRegistrySubsystem = UToolsetRegistrySubsystem::Get(TEXT("CustomJsonExport"));
138 Если (ToolsetRegistrySubsystem.HasValue())
140   Объявляет — auto Converter = ToolsetRegistrySubsystem.GetValue()->ToolsetRegistry.GetConverterForProperty(Property);
141   Если (Converter)
143     Возвращает Converter->PropertyToJsonData(Property, Value)
147 Возвращает nullptr
```

<a id="sym-333470"></a>

## UE::ToolsetRegistry::Internal::ToolsetJson::HasCustomImporter

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ToolsetJson.cpp, строка 150 · function

```
bool UE::ToolsetRegistry::Internal::ToolsetJson::HasCustomImporter(TNotNull<const FProperty * > Property)
```

AST · строки 150–156

```
152 Вызывает RequiredModules::EnsureLoaded()
153 Объявляет — auto ToolsetRegistrySubsystem = UToolsetRegistrySubsystem::Get(TEXT("HasCustomImporter"));
154 Возвращает ToolsetRegistrySubsystem.HasValue() && ToolsetRegistrySubsystem.GetValue()->ToolsetRegistry.GetConverterForProperty(Property) != nullptr
```

<a id="sym-333471"></a>

## UE::ToolsetRegistry::Internal::ToolsetJson::PropertyToJsonSchema

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ToolsetJson.cpp, строка 158 · function

```
TSharedPtr<FJsonObject> UE::ToolsetRegistry::Internal::ToolsetJson::PropertyToJsonSchema(TNotNull<const FProperty * > Property)
```

AST · строки 158–166

```
160 Вызывает RequiredModules::EnsureLoaded()
161 Объявляет — FJsonSchemaPropertyFilter::CustomCallback CustomCallback;
162 Вызывает CustomCallback.BindStatic(CustomJsonSchema)
163 Объявляет — FJsonSchemaPropertyFilter PropertyFilter;
164 Записывает в PropertyFilter.CustomCb значение &CustomCallback
165 Возвращает FJsonSchemaGenerator::FPropertyToJsonSchemaObject(Property, PropertyFilter)
```

<a id="sym-333472"></a>

## UE::ToolsetRegistry::Internal::ToolsetJson::PropertyToJsonData

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ToolsetJson.cpp, строка 168 · function

```
TSharedPtr<FJsonValue> UE::ToolsetRegistry::Internal::ToolsetJson::PropertyToJsonData(TNotNull<FProperty * > Property,TNotNull<const void * > Value)
```

AST · строки 168–175

```
171 Вызывает RequiredModules::EnsureLoaded()
172 Объявляет — FJsonObjectConverter::CustomExportCallback CustomExportCallback;
173 Вызывает CustomExportCallback.BindStatic(CustomExport)
174 Возвращает FJsonObjectConverter::UPropertyToJsonValue(Property, Value, 0, 0, &CustomExportCallback)
```

<a id="sym-333473"></a>

## UE::ToolsetRegistry::Internal::ToolsetJson::JsonDataToProperty

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ToolsetJson.cpp, строка 177 · function

```
bool UE::ToolsetRegistry::Internal::ToolsetJson::JsonDataToProperty(const TSharedPtr<FJsonValue> & JsonValue,TNotNull<FProperty * > Property,TNotNull<void * > OutValue,UObject * Outer)
```

AST · строки 177–200

```
181 Вызывает RequiredModules::EnsureLoaded()
182 Объявляет — bool bRejected = false;
183 Объявляет — FJsonObjectConverter::CustomImportCallback CustomImportCallback;
188 Вызывает CustomImportCallback.BindLambda( [Outer, &bRejected](const TSharedPtr<FJsonValue>& JsonValue, FProperty* Property, void* Value) { return CustomImport(JsonValue, Property, Value, Outer, bRejected); })
196 Вызывает LOG_SCOPE_VERBOSITY_OVERRIDE(LogJson, ELogVerbosity::Fatal)
197 Объявляет — const bool bOk = FJsonObjectConverter::JsonValueToUProperty( JsonValue, Property, OutValue, 0, 0, false, nullptr, &CustomImportCallback);
199 Возвращает bOk && !bRejected
```

<a id="sym-333474"></a>

## UE::ToolsetRegistry::Internal::ToolsetJson::JsonDataToProperty::__anon395538080202

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ToolsetJson.cpp, строка 190 · function

```
UE::ToolsetRegistry::Internal::ToolsetJson::JsonDataToProperty::__anon395538080202(const TSharedPtr<FJsonValue>& JsonValue, FProperty* Property, void* Value)
```

Лямбда AST · строки 190–192

```
189 Захват лямбды — [Outer, &bRejected]
191 Возвращает CustomImport(JsonValue, Property, Value, Outer, bRejected)
```

<a id="sym-333475"></a>

## UE::ToolsetRegistry::Internal::ToolsetJson::StructToJsonSchema

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ToolsetJson.cpp, строка 202 · function

```
TSharedPtr<FJsonObject> UE::ToolsetRegistry::Internal::ToolsetJson::StructToJsonSchema(TNotNull<const UStruct * > StructDefinition,bool UserVisiblePropertiesOnly)
```

AST · строки 202–213

```
205 Вызывает RequiredModules::EnsureLoaded()
206 Объявляет — FJsonSchemaPropertyFilter::CustomCallback CustomCallback;
207 Вызывает CustomCallback.BindStatic(CustomJsonSchema)
208 Объявляет — FJsonSchemaPropertyFilter PropertyFilter;
209 Записывает в PropertyFilter.CustomCb значение &CustomCallback
210 Записывает в PropertyFilter.CheckFlags значение GetCheckFlags(UserVisiblePropertiesOnly)
211 Записывает в PropertyFilter.SkipFlags значение CPF_Deprecated
212 Возвращает FJsonSchemaGenerator::UStructToJsonSchemaObject(StructDefinition, PropertyFilter)
```

<a id="sym-333476"></a>

## UE::ToolsetRegistry::Internal::ToolsetJson::StructToJsonData

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ToolsetJson.cpp, строка 215 · function

```
TSharedPtr<FJsonObject> UE::ToolsetRegistry::Internal::ToolsetJson::StructToJsonData(TNotNull<const UStruct * > StructDefinition,TNotNull<const void * > Struct,bool UserVisiblePropertiesOnly)
```

AST · строки 215–230

```
218 Вызывает RequiredModules::EnsureLoaded()
219 Объявляет — FJsonObjectConverter::CustomExportCallback CustomExportCallback;
220 Вызывает CustomExportCallback.BindStatic(CustomExport)
221 Объявляет — TSharedPtr<FJsonObject> JsonObject = MakeShared<FJsonObject>();
222 Объявляет — EPropertyFlags CheckFlags = GetCheckFlags(UserVisiblePropertiesOnly);
223 Объявляет — EPropertyFlags SkipFlags = CPF_Deprecated;
224 Если (FJsonObjectConverter::UStructToJsonObject( StructDefinition, Struct, JsonObject.ToSharedRef(), CheckFlags, SkipFlags, &CustomExportCallback))
227   Возвращает JsonObject
229 Возвращает nullptr
```

<a id="sym-333477"></a>

## UE::ToolsetRegistry::Internal::ToolsetJson::JsonDataToStruct

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ToolsetJson.cpp, строка 232 · function

```
bool UE::ToolsetRegistry::Internal::ToolsetJson::JsonDataToStruct(const TSharedRef<FJsonObject> & JsonObject,TNotNull<const UStruct * > StructDefinition,TNotNull<void * > OutStruct)
```

AST · строки 232–248

```
235 Вызывает RequiredModules::EnsureLoaded()
236 Объявляет — bool bRejected = false;
237 Объявляет — FJsonObjectConverter::CustomImportCallback CustomImportCallback;
238 Вызывает CustomImportCallback.BindLambda( [&bRejected](const TSharedPtr<FJsonValue>& JsonValue, FProperty* Property, void* Value) { return CustomImport(JsonValue, Property, Value, nullptr, bRejected); })
244 Вызывает LOG_SCOPE_VERBOSITY_OVERRIDE(LogJson, ELogVerbosity::Fatal)
245 Объявляет — const bool bOk = FJsonObjectConverter::JsonObjectToUStruct( JsonObject, StructDefinition, OutStruct, 0, 0, false, nullptr, &CustomImportCallback);
247 Возвращает bOk && !bRejected
```

<a id="sym-333478"></a>

## UE::ToolsetRegistry::Internal::ToolsetJson::JsonDataToStruct::__anon395538080302

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ToolsetJson.cpp, строка 240 · function

```
UE::ToolsetRegistry::Internal::ToolsetJson::JsonDataToStruct::__anon395538080302(const TSharedPtr<FJsonValue>& JsonValue, FProperty* Property, void* Value)
```

Лямбда AST · строки 240–242

```
239 Захват лямбды — [&bRejected]
241 Возвращает CustomImport(JsonValue, Property, Value, nullptr, bRejected)
```

<a id="sym-333479"></a>

## UE::ToolsetRegistry::Internal::ToolsetJson::PropertyToJsonSchema

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ToolsetJson.h, строка 23 · prototype

```
TSharedPtr<FJsonObject> UE::ToolsetRegistry::Internal::ToolsetJson::PropertyToJsonSchema(TNotNull<const FProperty * > Property)
```

[Разбор связанной реализации](symbols-0334.md#sym-333471)

Комментарий исходника

```
Converts an FProperty to JSON schema.
@param Property The FProperty to convert.
@return JSON schema that represents the FProperty.
```

<a id="sym-333480"></a>

## UE::ToolsetRegistry::Internal::ToolsetJson::PropertyToJsonData

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ToolsetJson.h, строка 30 · prototype

```
TSharedPtr<FJsonValue> UE::ToolsetRegistry::Internal::ToolsetJson::PropertyToJsonData(TNotNull<FProperty * > Property,TNotNull<const void * > Value)
```

[Разбор связанной реализации](symbols-0334.md#sym-333472)

Комментарий исходника

```
Gets an FProperty on an instance to JSON data.
@param Property The FProperty to convert.
@param Value The object or struct to get the value from. 
@return JSON data that represents the value of the FProperty.
```

<a id="sym-333481"></a>

## UE::ToolsetRegistry::Internal::ToolsetJson::JsonDataToProperty

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ToolsetJson.h, строка 39 · prototype

```
bool UE::ToolsetRegistry::Internal::ToolsetJson::JsonDataToProperty(const TSharedPtr<FJsonValue> & JsonValue,TNotNull<FProperty * > Property,TNotNull<void * > OutValue,UObject * Outer=nullptr)
```

[Разбор связанной реализации](symbols-0334.md#sym-333473)

Комментарий исходника

```
Set an FProperty on an instance from JSON data.
@param JsonValue The JSON data to convert.
@param Property The FProperty to apply the data to.
@param OutValue The object or struct to modify.
@return True if the data was converted successfully.
```

<a id="sym-333482"></a>

## UE::ToolsetRegistry::Internal::ToolsetJson::HasCustomImporter

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ToolsetJson.h, строка 45 · prototype

```
bool UE::ToolsetRegistry::Internal::ToolsetJson::HasCustomImporter(TNotNull<const FProperty * > Property)
```

[Разбор связанной реализации](symbols-0334.md#sym-333470)

Комментарий исходника

```
Returns true if the ToolsetJson converter registry would handle this property,
meaning callers must not bypass it by recursing field-by-field.
```

<a id="sym-333483"></a>

## UE::ToolsetRegistry::Internal::ToolsetJson::StructToJsonSchema

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ToolsetJson.h, строка 53 · prototype

```
TSharedPtr<FJsonObject> UE::ToolsetRegistry::Internal::ToolsetJson::StructToJsonSchema(TNotNull<const UStruct * > StructDefinition,bool UserVisiblePropertiesOnly=false)
```

[Разбор связанной реализации](symbols-0334.md#sym-333475)

Комментарий исходника

```
Converts a UStruct to JSON schema.
@param StructDefinition The UStruct type to convert.
@param UserVisiblePropertiesOnly Whether to export all properties or only the ones that appear in editor.
@return JSON schema that represents the UStruct.
```

<a id="sym-333484"></a>

## UE::ToolsetRegistry::Internal::ToolsetJson::StructToJsonData

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ToolsetJson.h, строка 62 · prototype

```
TSharedPtr<FJsonObject> UE::ToolsetRegistry::Internal::ToolsetJson::StructToJsonData(TNotNull<const UStruct * > StructDefinition,TNotNull<const void * > Struct,bool UserVisiblePropertiesOnly=false)
```

[Разбор связанной реализации](symbols-0334.md#sym-333476)

Комментарий исходника

```
Converts a UStruct instance to JSON data.
@param StructDefinition The UStruct type to convert.
@param Struct The UStruct instance to convert.
@param UserVisiblePropertiesOnly Whether to export all properties or only the ones that appear in editor.
@return JSON data that represents the UStruct instance.
```

<a id="sym-333485"></a>

## UE::ToolsetRegistry::Internal::ToolsetJson::JsonDataToStruct

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ToolsetJson.h, строка 72 · prototype

```
bool UE::ToolsetRegistry::Internal::ToolsetJson::JsonDataToStruct(const TSharedRef<FJsonObject> & JsonObject,TNotNull<const UStruct * > StructDefinition,TNotNull<void * > OutStruct)
```

[Разбор связанной реализации](symbols-0334.md#sym-333477)

Комментарий исходника

```
Updates a UStruct instance from JSON data.
@param JsonObject The JSON data to convert.
@param StructDefinition The UStruct type.
@param OutStruct The UStruct instance to modify.
@return True if the data was applied successfully.
```

<a id="sym-333486"></a>

## UE::ToolsetRegistry::FToolsetJsonConverter::FToolsetJsonConverter

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ToolsetJsonConverter.cpp, строка 8 · prototype

```
UE::ToolsetRegistry::FToolsetJsonConverter::FToolsetJsonConverter()
```

Явное объявление · строки 8–8

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-333487"></a>

## UE::ToolsetRegistry::FToolsetJsonConverter::~FToolsetJsonConverter

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ToolsetJsonConverter.cpp, строка 10 · prototype

```
UE::ToolsetRegistry::FToolsetJsonConverter::~FToolsetJsonConverter()
```

Явное объявление · строки 10–10

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-333488"></a>

## UE::ToolsetRegistry::FToolsetJsonConverter::ToolsetPropertyToJsonSchema

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ToolsetJsonConverter.cpp, строка 12 · function

```
TSharedPtr<FJsonObject> UE::ToolsetRegistry::FToolsetJsonConverter::ToolsetPropertyToJsonSchema(TNotNull<const FProperty * > Property)
```

Возвращает результат Internal::ToolsetJson::PropertyToJsonSchema с аргументами Property. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 12–16

```
15 Возвращает Internal::ToolsetJson::PropertyToJsonSchema(Property)
```

<a id="sym-333489"></a>

## UE::ToolsetRegistry::FToolsetJsonConverter::ToolsetPropertyToJsonData

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ToolsetJsonConverter.cpp, строка 18 · function

```
TSharedPtr<FJsonValue> UE::ToolsetRegistry::FToolsetJsonConverter::ToolsetPropertyToJsonData(TNotNull<FProperty * > Property,TNotNull<const void * > Value)
```

Возвращает результат Internal::ToolsetJson::PropertyToJsonData с аргументами Property, Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–22

```
21 Возвращает Internal::ToolsetJson::PropertyToJsonData(Property, Value)
```

<a id="sym-333490"></a>

## UE::ToolsetRegistry::FToolsetJsonConverter::ToolsetJsonDataToProperty

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ToolsetJsonConverter.cpp, строка 24 · function

```
bool UE::ToolsetRegistry::FToolsetJsonConverter::ToolsetJsonDataToProperty(const TSharedPtr<FJsonValue> & JsonValue,TNotNull<FProperty * > Property,TNotNull<void * > OutValue)
```

Возвращает результат Internal::ToolsetJson::JsonDataToProperty с аргументами JsonValue, Property, OutValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–28

```
27 Возвращает Internal::ToolsetJson::JsonDataToProperty(JsonValue, Property, OutValue)
```

<a id="sym-333491"></a>

## UE::ToolsetRegistry::FToolsetJsonConverter::ToolsetStructToJsonSchema

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ToolsetJsonConverter.cpp, строка 31 · function

```
TSharedPtr<FJsonObject> UE::ToolsetRegistry::FToolsetJsonConverter::ToolsetStructToJsonSchema(TNotNull<const UStruct * > StructDefinition,bool UserVisiblePropertiesOnly)
```

Возвращает результат Internal::ToolsetJson::StructToJsonSchema с аргументами StructDefinition, UserVisiblePropertiesOnly. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–35

```
34 Возвращает Internal::ToolsetJson::StructToJsonSchema(StructDefinition, UserVisiblePropertiesOnly)
```

<a id="sym-333492"></a>

## UE::ToolsetRegistry::FToolsetJsonConverter::ToolsetStructToJsonData

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ToolsetJsonConverter.cpp, строка 37 · function

```
TSharedPtr<FJsonObject> UE::ToolsetRegistry::FToolsetJsonConverter::ToolsetStructToJsonData(TNotNull<const UStruct * > StructDefinition,TNotNull<const void * > Struct,bool UserVisiblePropertiesOnly)
```

Возвращает результат Internal::ToolsetJson::StructToJsonData с аргументами StructDefinition, Struct, UserVisiblePropertiesOnly. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–42

```
41 Возвращает Internal::ToolsetJson::StructToJsonData(StructDefinition, Struct, UserVisiblePropertiesOnly)
```

<a id="sym-333493"></a>

## UE::ToolsetRegistry::FToolsetJsonConverter::ToolsetJsonDataToStruct

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ToolsetJsonConverter.cpp, строка 44 · function

```
bool UE::ToolsetRegistry::FToolsetJsonConverter::ToolsetJsonDataToStruct(const TSharedRef<FJsonObject> & JsonObject,TNotNull<const UStruct * > StructDefinition,TNotNull<void * > OutStruct)
```

Возвращает результат Internal::ToolsetJson::JsonDataToStruct с аргументами JsonObject, StructDefinition, OutStruct. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–49

```
48 Возвращает Internal::ToolsetJson::JsonDataToStruct(JsonObject, StructDefinition, OutStruct)
```

<a id="sym-333494"></a>

## __anon764bcc230111::RaiseDestroyedError

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ToolsetLibrary.cpp, строка 31 · function

```
void __anon764bcc230111::RaiseDestroyedError(const TCHAR * ToolName,const UObject * Object)
```

AST · строки 31–36

```
33 Вызывает UKismetSystemLibrary::RaiseScriptError(FString::Printf( TEXT("%s: '%s' has been destroyed; query for a current one instead of reusing this reference."), ToolName, *Object->GetPathName()))
```

<a id="sym-333495"></a>

## __anon764bcc230111::RaiseChildActorError

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ToolsetLibrary.cpp, строка 39 · function

```
void __anon764bcc230111::RaiseChildActorError(const TCHAR * ToolName,const UObject * Object)
```

AST с фрагментами · строки 39–46

```
41 Вызывает UKismetSystemLibrary::RaiseScriptError(FString::Printf( TEXT("%s: '%s' belongs to a child actor; per-instance edits are disabled by ") TEXT("cac.ExperimentalAllowPerInstanceChildActorProperties and would not persist. Set the ") TEXT("property on the owning ChildActorComponent's ChildActorTemplate instead."), ToolName, *Object->GetPathName()))
```

<a id="sym-333496"></a>

## UToolsetLibrary::ListStructProperties

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ToolsetLibrary.cpp, строка 49 · function

```
FString UToolsetLibrary::ListStructProperties(const UStruct * Struct,bool bUserVisiblePropertiesOnly)
```

AST · строки 49–72

```
52 Если (!Struct)
54   Возвращает FString()
56 Если (!IsValid(Struct))
58   Вызывает RaiseDestroyedError(TEXT("ListStructProperties"), Struct)
59   Возвращает FString()
61 Объявляет — FString JsonProperties;
62 Объявляет — TSharedPtr<FJsonObject> ClassSchema = UE::ToolsetRegistry::Internal::ToolsetJson::StructToJsonSchema(Struct, bUserVisiblePropertiesOnly);
64 Объявляет — const TSharedPtr<FJsonObject>* ClassProperties = nullptr;
65 Если (ClassSchema->TryGetObjectField(TEXT("properties"), ClassProperties))
67   Вызывает check(ClassProperties)
68   Записывает в JsonProperties значение UE::ToolsetRegistry::Internal::JsonToString( ClassProperties->ToSharedRef())
71 Возвращает JsonProperties
```

<a id="sym-333497"></a>

## UToolsetLibrary::GetObjectProperties

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ToolsetLibrary.cpp, строка 74 · function

```
FString UToolsetLibrary::GetObjectProperties(const UObject * Object,const TArray<FName> & PropertyNames)
```

AST · строки 74–115

```
76 Если (!Object)
78   Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("Null object provided"))
79   Возвращает FString()
81 Если (!IsValid(Object))
83   Вызывает RaiseDestroyedError(TEXT("GetObjectProperties"), Object)
84   Возвращает FString()
86 Объявляет — TSharedPtr<FJsonObject> PropertyData = MakeShared<FJsonObject>();
87 Объявляет — TArray<FString> InaccessibleProperties;
88 Перебор — for (const FName& PropertyName : PropertyNames)
90   Объявляет — FProperty* Property = PropertyAccessUtil::FindPropertyByName(PropertyName, Object->GetClass());
91   Если (!Property)
93     Вызывает InaccessibleProperties.Add(PropertyName.ToString())
94     Переходит к следующей итерации — continue;
96   Объявляет — const EPropertyAccessResultFlags AccessResult = PropertyAccessUtil::CanGetPropertyValue(Property);
97   Если (EnumHasAnyFlags(AccessResult, EPropertyAccessResultFlags::PermissionDenied))
99     Вызывает InaccessibleProperties.Add(PropertyName.ToString())
100     Переходит к следующей итерации — continue;
102   Вызывает PropertyData->SetField( PropertyName.ToString(), UE::ToolsetRegistry::Internal::ToolsetJson::PropertyToJsonData( Property, Property->ContainerPtrToValuePtr<void>(Object)))
107 Если (!InaccessibleProperties.IsEmpty())
109   Вызывает UKismetSystemLibrary::RaiseScriptError(FString::Printf( TEXT("GetObjectProperties on '%s' (%s): the following properties could not be read: %s"), *Object->GetPathName(), *Object->GetClass()->GetName(), *FString::Join(InaccessibleProperties, TEXT(", "))))
114 Возвращает UE::ToolsetRegistry::Internal::JsonToString(PropertyData.ToSharedRef())
```

<a id="sym-333498"></a>

## UToolsetLibrary::SetObjectProperties

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ToolsetLibrary.cpp, строка 117 · function

```
bool UToolsetLibrary::SetObjectProperties(UObject * Object,const FString & PropertiesJson,EBypassContainerCheck BypassContainerCheck)
```

AST · строки 117–122

```
120 Объявляет — TArray<FName> Ignored;
121 Возвращает SetObjectProperties(Object, PropertiesJson, Ignored, BypassContainerCheck)
```

<a id="sym-333499"></a>

## UToolsetLibrary::SetObjectProperties

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ToolsetLibrary.cpp, строка 124 · function

```
bool UToolsetLibrary::SetObjectProperties(UObject * Object,const FString & PropertiesJson,TArray<FName> & OutSetPropertyNames,EBypassContainerCheck BypassContainerCheck)
```

AST · строки 124–280

```
127 Объявляет — using namespace UE::ToolsetRegistry::Internal;
129 Если (!Object)
131   Возвращает false
133 Если (!IsValid(Object))
135   Вызывает RaiseDestroyedError(TEXT("SetObjectProperties"), Object)
136   Возвращает false
139 Если (IsPerInstanceChildActorEditingBlocked(Object))
141   Вызывает RaiseChildActorError(TEXT("SetObjectProperties"), Object)
142   Возвращает false
145 Объявляет — TSharedPtr<FJsonObject> PropertyData = JsonStringToJsonObject(PropertiesJson);
147 Если (!PropertyData.IsValid())
149   Возвращает false
152 Объявляет — const UClass* ObjectClass = Object->GetClass();
156 Объявляет — const UToolsetRegistrySettings* BlockListSettings = GetDefault<UToolsetRegistrySettings>();
157 Объявляет — const TArray<FRegexPattern> ClassBlockPatterns = CompilePatterns(BlockListSettings->SetObjectPropertiesBlockedClasses);
159 Объявляет — const TArray<FRegexPattern> PropertyBlockPatterns = CompilePatterns(BlockListSettings->SetObjectPropertiesBlockedProperties);
162 Если (!ClassBlockPatterns.IsEmpty())
164   Цикл — for (const UClass* Class = ObjectClass; Class; Class = Class->GetSuperClass())
166     Объявляет — const FString ClassName = Class->GetName();
167     Перебор — for (const FRegexPattern& Pattern : ClassBlockPatterns)
169       Объявляет — FRegexMatcher Matcher(Pattern, ClassName);
170       Если (Matcher.FindNext())
172         Вызывает UKismetSystemLibrary::RaiseScriptError(FString::Printf( TEXT("SetObjectProperties on '%s' (%s): class '%s' is on the list " "UToolsetRegistrySettings::SetObjectPropertiesBlockedClasses and cannot be set"), *Object->GetPathName(), *ObjectClass->GetName(), *ClassName))
176         Возвращает false
188 Объявляет — const bool bObjectIsTemplate = PropertyAccessUtil::IsObjectTemplate(Object);
189 Объявляет — TArray<UE::FSharedString> InaccessibleProperties;
190 Перебор — for (const TPair<UE::FSharedString, TSharedPtr<FJsonValue>>& Pair : PropertyData->Values)
192   Объявляет — const UE::FSharedString& Key = Pair.Key;
193   Объявляет — FProperty* Property = PropertyAccessUtil::FindPropertyByName(FName(Key), ObjectClass);
194   Если (!Property)
196     Вызывает InaccessibleProperties.Add(Key)
197     Переходит к следующей итерации — continue;
199   Объявляет — const EPropertyAccessResultFlags AccessResult = PropertyAccessUtil::CanSetPropertyValue( Property, PropertyAccessUtil::EditorReadOnlyFlags, bObjectIsTemplate);
201   Если (EnumHasAnyFlags(AccessResult, EPropertyAccessResultFlags::PermissionDenied))
203     Вызывает InaccessibleProperties.Add(Key)
204     Переходит к следующей итерации — continue;
209   Если (!PropertyBlockPatterns.IsEmpty())
211     Объявляет — bool bBlockedThisKey = false;
212     Цикл — for (const UClass* Class = ObjectClass; Class && !bBlockedThisKey; Class = Class->GetSuperClass())
214       Объявляет — const FString Composed = FString::Printf(TEXT("%s.%s"), *Class->GetName(), *Key);
215       Перебор — for (const FRegexPattern& Pattern : PropertyBlockPatterns)
217         Объявляет — FRegexMatcher Matcher(Pattern, Composed);
218         Если (Matcher.FindNext())
220           Записывает в bBlockedThisKey значение true
221           Выходит из ближайшего цикла или switch — break;
225     Если (bBlockedThisKey)
227       Вызывает InaccessibleProperties.Add(Key)
228       Переходит к следующей итерации — continue;
232   Объявляет — void* SettingsPropPtr = Property->ContainerPtrToValuePtr<void>(Object);
234   Объявляет — TArray<FString> NestedUnmatchedKeys;
235   Объявляет — FPropertyImportContext Ctx;
236   Записывает в Ctx.Object значение Object
237   Вызывает Ctx.Chain.Add(Property)
241   Записывает в Ctx.PropertyPath значение Property->GetName()
242   Записывает в Ctx.bBypassContainerChecking значение (BypassContainerCheck == EBypassContainerCheck::Yes)
243   Записывает в Ctx.OutUnmatchedKeys значение &NestedUnmatchedKeys
245   Объявляет — const bool bWriteSucceeded = ImportPropertyWithNotify(PropertyData->TryGetField(Key), Property, SettingsPropPtr, Ctx);
248   Перебор — for (const FString& UnmatchedPath : NestedUnmatchedKeys)
250     Вызывает InaccessibleProperties.Add(UE::FSharedString(UnmatchedPath))
253   Если (!bWriteSucceeded)
256     Если (NestedUnmatchedKeys.IsEmpty())
258       Вызывает InaccessibleProperties.Add(Key)
266   Иначе
268     Вызывает OutSetPropertyNames.Add(FName(*Key))
271 Если (!InaccessibleProperties.IsEmpty())
273   Вызывает UKismetSystemLibrary::RaiseScriptError(FString::Printf( TEXT("SetObjectProperties on '%s' (%s): the following properties could not be set: %s"), *Object->GetPathName(), *Object->GetClass()->GetName(), *FString::Join(InaccessibleProperties, TEXT(", "))))
277   Возвращает false
279 Возвращает true
```

<a id="sym-333500"></a>

## UToolsetLibrary::GetDerivedClasses

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ToolsetLibrary.cpp, строка 282 · function

```
TArray<FSoftClassPath> UToolsetLibrary::GetDerivedClasses(UClass * BaseClass)
```

AST · строки 282–313

```
284 Объявляет — TArray<FSoftClassPath> DerivedClasses;
285 Если (!BaseClass)
287   Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("Null base class provided"))
288   Возвращает DerivedClasses
290 Если (!IsValid(BaseClass))
292   Вызывает RaiseDestroyedError(TEXT("GetDerivedClasses"), BaseClass)
293   Возвращает DerivedClasses
296 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
298 Объявляет — IAssetRegistry& AssetRegistry = AssetRegistryModule.Get();
300 Объявляет — TSet<FTopLevelAssetPath> DerivedNames;
301 Вызывает AssetRegistry.GetDerivedClassNames({ BaseClass->GetClassPathName() }, {}, DerivedNames)
303 Перебор — for (const FTopLevelAssetPath& DerivedName : DerivedNames)
306   Если (!DerivedName.GetAssetName().ToString().StartsWith(TEXT("SKEL_")))
308     Объявляет — FString PathName = DerivedName.ToString();
309     Вызывает DerivedClasses.Add(FSoftClassPath(PathName))
312 Возвращает DerivedClasses
```

<a id="sym-333501"></a>

## UToolsetLibrary::GetDerivedStructs

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ToolsetLibrary.cpp, строка 315 · function

```
TArray<UScriptStruct * > UToolsetLibrary::GetDerivedStructs(UScriptStruct * BaseStruct)
```

AST · строки 315–338

```
317 Объявляет — TArray<UScriptStruct*> DerivedStructs;
318 Если (!BaseStruct)
320   Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("Null base struct provided"))
321   Возвращает DerivedStructs
323 Если (!IsValid(BaseStruct))
325   Вызывает RaiseDestroyedError(TEXT("GetDerivedStructs"), BaseStruct)
326   Возвращает DerivedStructs
329 Цикл — for (TObjectIterator<UScriptStruct> It; It; ++It)
331   Объявляет — UScriptStruct* Struct = *It;
332   Если (Struct != BaseStruct && Struct->IsChildOf(BaseStruct))
334     Вызывает DerivedStructs.Add(Struct)
337 Возвращает DerivedStructs
```

<a id="sym-333502"></a>

## UToolsetLibrary::UndoTransaction

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ToolsetLibrary.cpp, строка 340 · function

```
bool UToolsetLibrary::UndoTransaction(bool bCanRedo)
```

AST · строки 340–347

```
342 Если (!GEditor)
344   Возвращает false
346 Возвращает GEditor->UndoTransaction(bCanRedo)
```

<a id="sym-333503"></a>

## UToolsetLibrary::GetActiveUndoCount

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ToolsetLibrary.cpp, строка 349 · function

```
int32 UToolsetLibrary::GetActiveUndoCount()
```

AST · строки 349–358

```
351 Если (!GEditor || !GEditor->Trans)
353   Возвращает 0
357 Возвращает GEditor->Trans->GetQueueLength() - GEditor->Trans->GetUndoCount()
```

<a id="sym-333504"></a>

## UE::ToolsetRegistry::Internal::ImportPropertyWithNotify

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ToolsetLibraryImpl.cpp, строка 23 · prototype

```
bool UE::ToolsetRegistry::Internal::ImportPropertyWithNotify(const TSharedPtr<FJsonValue> & NewJson,FProperty * Property,void * PropertyMemory,FPropertyImportContext Ctx)
```

[Разбор связанной реализации](symbols-0334.md#sym-333527)

Комментарий исходника

```
Forward declarations — ImportPropertyWithNotify and ImportStructFieldsWithNotify are mutually recursive.
```

<a id="sym-333505"></a>

## UE::ToolsetRegistry::Internal::ImportStructFieldsWithNotify

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ToolsetLibraryImpl.cpp, строка 29 · prototype

```
bool UE::ToolsetRegistry::Internal::ImportStructFieldsWithNotify(const TSharedPtr<FJsonObject> & NewJsonObj,const UStruct * Struct,void * StructMemory,FPropertyImportContext Ctx)
```

[Разбор связанной реализации](symbols-0334.md#sym-333526)

<a id="sym-333506"></a>

## UE::ToolsetRegistry::Internal::BuildNotify

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ToolsetLibraryImpl.cpp, строка 39 · function

```
TUniquePtr<FPropertyAccessChangeNotify> UE::ToolsetRegistry::Internal::BuildNotify(const FPropertyImportContext & Ctx,EPropertyChangeType::Type ChangeType,const TMap<FString,int32> & ElementIndices)
```

AST · строки 39–64

```
44 Вызывает check(!Ctx.Chain.IsEmpty() && Ctx.Object)
45 Ветка препроцессора — #if WITH_EDITOR
46   Объявляет — TUniquePtr<FPropertyAccessChangeNotify> Notify = MakeUnique<FPropertyAccessChangeNotify>();
47   Записывает в Notify->ChangeType значение ChangeType
48   Записывает в Notify->ChangedObject значение Ctx.Object
49   Записывает в Notify->NotifyMode значение EPropertyAccessChangeNotifyMode::Always
50   Записывает в Notify->ElementIndicesMap значение ElementIndices
52   Перебор — for (FProperty* P : Ctx.Chain)
54     Вызывает Notify->ChangedPropertyChain.AddTail(P)
58   Вызывает Notify->ChangedPropertyChain.SetActiveMemberPropertyNode(Ctx.Chain[0])
59   Вызывает Notify->ChangedPropertyChain.SetActivePropertyNode(Ctx.Chain.Last())
60   Возвращает Notify
61   Ветка препроцессора — #else
62     Возвращает nullptr
```

<a id="sym-333507"></a>

## UE::ToolsetRegistry::Internal::DiffArray

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ToolsetLibraryImpl.cpp, строка 84 · function

```
FContainerDiff UE::ToolsetRegistry::Internal::DiffArray(const TArray<TSharedPtr<FJsonValue>> & OldArray,const TArray<TSharedPtr<FJsonValue>> & NewArray)
```

AST · строки 84–139

```
88 Объявляет — FContainerDiff Result;
89 Объявляет — const int32 Delta = NewArray.Num() - OldArray.Num();
91 Если (Delta >= 0)
94   Объявляет — TArray<int32> Inserted;
95   Объявляет — int32 OldIdx = 0;
96   Цикл — for (int32 NewIdx = 0; NewIdx < NewArray.Num(); ++NewIdx)
98     Если (OldIdx < OldArray.Num() && NewArray[NewIdx].IsValid() && OldArray[OldIdx].IsValid() && FJsonValue::CompareEqual(*NewArray[NewIdx], *OldArray[OldIdx]))
102       Операция — ++OldIdx
104     Иначе
106       Вызывает Inserted.Add(NewIdx)
109   Если (OldIdx == OldArray.Num() && Inserted.Num() == Delta)
111     Записывает в Result.Kind значение FContainerDiff::EKind::Pure
112     Записывает в Result.Indices значение MoveTemp(Inserted)
114   Возвращает Result
118 Объявляет — TArray<int32> Removed;
119 Объявляет — int32 NewIdx = 0;
120 Цикл — for (int32 OldIdx = 0; OldIdx < OldArray.Num(); ++OldIdx)
122   Если (NewIdx < NewArray.Num() && OldArray[OldIdx].IsValid() && NewArray[NewIdx].IsValid() && FJsonValue::CompareEqual(*OldArray[OldIdx], *NewArray[NewIdx]))
126     Операция — ++NewIdx
128   Иначе
130     Вызывает Removed.Add(OldIdx)
133 Если (NewIdx == NewArray.Num() && Removed.Num() == -Delta)
135   Записывает в Result.Kind значение FContainerDiff::EKind::Pure
136   Записывает в Result.Indices значение MoveTemp(Removed)
138 Возвращает Result
```

<a id="sym-333508"></a>

## UE::ToolsetRegistry::Internal::DiffMap

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ToolsetLibraryImpl.cpp, строка 145 · function

```
FContainerDiff UE::ToolsetRegistry::Internal::DiffMap(const FJsonObject & OldObj,const FJsonObject & NewObj)
```

AST · строки 145–182

```
147 Объявляет — FContainerDiff Result;
149 Объявляет — TArray<FString> Added;
150 Перебор — for (const TPair<UE::FSharedString, TSharedPtr<FJsonValue>>& Pair : NewObj.Values)
152   Если (!OldObj.HasField(Pair.Key.ToView()))
154     Вызывает Added.Add(FString(Pair.Key.ToView()))
157 Объявляет — TArray<FString> Removed;
158 Перебор — for (const TPair<UE::FSharedString, TSharedPtr<FJsonValue>>& Pair : OldObj.Values)
160   Если (!NewObj.HasField(Pair.Key.ToView()))
162     Вызывает Removed.Add(FString(Pair.Key.ToView()))
166 Объявляет — const int32 Delta = NewObj.Values.Num() - OldObj.Values.Num();
167 Если (Delta > 0 && Removed.IsEmpty())
169   Записывает в Result.Kind значение FContainerDiff::EKind::Pure
170   Записывает в Result.Keys значение MoveTemp(Added)
172 Иначе
172   Если (Delta < 0 && Added.IsEmpty())
174     Записывает в Result.Kind значение FContainerDiff::EKind::Pure
175     Записывает в Result.Keys значение MoveTemp(Removed)
177   Иначе
177     Если (Delta == 0 && Added.IsEmpty() && Removed.IsEmpty())
179       Записывает в Result.Kind значение FContainerDiff::EKind::Pure
181 Возвращает Result
```

<a id="sym-333509"></a>

## UE::ToolsetRegistry::Internal::FindMapLogicalIndexByKeyString

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ToolsetLibraryImpl.cpp, строка 186 · function

```
int32 UE::ToolsetRegistry::Internal::FindMapLogicalIndexByKeyString(const FMapProperty * MapProp,void * MapMemory,const FString & KeyString)
```

AST · строки 186–201

```
189 Объявляет — FScriptMapHelper Helper(MapProp, MapMemory);
190 Цикл — for (FScriptMapHelper::FIterator It(Helper); It; ++It)
192   Объявляет — FString ThisKey;
193   Вызывает MapProp->KeyProp->ExportTextItem_Direct( ThisKey, Helper.GetKeyPtr(It), nullptr, nullptr, PPF_None)
195   Если (ThisKey == KeyString)
197     Возвращает It.GetLogicalIndex()
200 Возвращает INDEX_NONE
```

<a id="sym-333510"></a>

## UE::ToolsetRegistry::Internal::ShouldRecurseIntoStruct

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ToolsetLibraryImpl.cpp, строка 204 · function

```
bool UE::ToolsetRegistry::Internal::ShouldRecurseIntoStruct(const FStructProperty * StructProp)
```

AST · строки 204–225

```
206 Объявляет — const UScriptStruct* Struct = StructProp->Struct;
208 Если (FJsonObjectStructInterfaceRegistry::HasStructConverterRegistered(Struct))
210   Возвращает false
213 Объявляет — const FName StructName = Struct->GetFName();
214 Если (StructName == FName(TEXT("InstancedStruct")) || StructName == FName(TEXT("InstancedPropertyBag")))
216   Возвращает false
220 Если (ToolsetJson::HasCustomImporter(StructProp))
222   Возвращает false
224 Возвращает true
```

<a id="sym-333511"></a>

## UE::ToolsetRegistry::Internal::JsonHasMatchingStructField

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ToolsetLibraryImpl.cpp, строка 231 · function

```
bool UE::ToolsetRegistry::Internal::JsonHasMatchingStructField(const TSharedPtr<FJsonObject> & JsonObj,const UScriptStruct * Struct)
```

AST · строки 231–243

```
235 Перебор — for (const TPair<FSharedString, TSharedPtr<FJsonValue>>& Pair : JsonObj->Values)
237   Если (FindFProperty<FProperty>(Struct, FName(*Pair.Key)))
239     Возвращает true
242 Возвращает false
```

<a id="sym-333512"></a>

## UE::ToolsetRegistry::Internal::GetContainerElementPtr

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ToolsetLibraryImpl.cpp, строка 246 · function

```
void * UE::ToolsetRegistry::Internal::GetContainerElementPtr(FProperty * ContainerProp,void * ContainerMemory,int32 LogicalIndex)
```

AST · строки 246–258

```
248 Если (const FArrayProperty* ArrayProp = CastField<FArrayProperty>(ContainerProp))
250   Возвращает FScriptArrayHelper(ArrayProp, ContainerMemory).GetRawPtr(LogicalIndex)
252 Если (const FSetProperty* SetProp = CastField<FSetProperty>(ContainerProp))
254   Возвращает FScriptSetHelper(SetProp, ContainerMemory).FindNthElementPtr(LogicalIndex)
256 Вызывает checkNoEntry()
257 Возвращает nullptr
```

<a id="sym-333513"></a>

## UE::ToolsetRegistry::Internal::EmitNotifyAndApplyJson

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ToolsetLibraryImpl.cpp, строка 265 · function

```
bool UE::ToolsetRegistry::Internal::EmitNotifyAndApplyJson(const FPropertyImportContext & Ctx,EPropertyChangeType::Type ChangeType,const TMap<FString,int32> & Indices,const TSharedPtr<FJsonValue> & NewJson,FProperty * Property,void * PropertyMemory)
```

AST · строки 265–279

```
273 Объявляет — using namespace UE::ToolsetRegistry::Internal::ToolsetJson;
274 Объявляет — TUniquePtr<FPropertyAccessChangeNotify> Notify = BuildNotify(Ctx, ChangeType, Indices);
275 Вызывает PropertyAccessUtil::EmitPreChangeNotify(Notify.Get(), false)
276 Объявляет — const bool bOk = JsonDataToProperty(NewJson, Property, PropertyMemory, Ctx.Object);
277 Вызывает PropertyAccessUtil::EmitPostChangeNotify(Notify.Get(), false)
278 Возвращает bOk
```

<a id="sym-333514"></a>

## UE::ToolsetRegistry::Internal::EmitValueSet

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ToolsetLibraryImpl.cpp, строка 282 · function

```
bool UE::ToolsetRegistry::Internal::EmitValueSet(const TSharedPtr<FJsonValue> & NewJson,FProperty * Property,void * PropertyMemory,const FPropertyImportContext & Ctx)
```

Возвращает результат EmitNotifyAndApplyJson с аргументами  Ctx, EPropertyChangeType::ValueSet, Ctx.ElementIndices, NewJson, Property, PropertyMemory. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 282–291

```
288 Возвращает EmitNotifyAndApplyJson( Ctx, EPropertyChangeType::ValueSet, Ctx.ElementIndices, NewJson, Property, PropertyMemory)
```

<a id="sym-333515"></a>

## UE::ToolsetRegistry::Internal::HandleContainerElement

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ToolsetLibraryImpl.cpp, строка 300 · function

```
bool UE::ToolsetRegistry::Internal::HandleContainerElement(const TSharedPtr<FJsonValue> & NewElem,const TSharedPtr<FJsonValue> & OldElem,FProperty * ContainerProp,FProperty * ElemProp,void * ElemMem,int32 LogicalIndex,const FString & MapKeyString,const FPropertyImportContext & Ctx)
```

AST · строки 300–337

```
310 Если (OldElem.IsValid() && NewElem.IsValid() && FJsonValue::CompareEqual(*OldElem, *NewElem))
312   Возвращает true
315 Если (const FStructProperty* ElemStructProp = CastField<FStructProperty>(ElemProp))
317   Объявляет — const TSharedPtr<FJsonObject>* ElemJsonObj = nullptr;
318   Если (NewElem.IsValid() && NewElem->TryGetObject(ElemJsonObj) && ShouldRecurseIntoStruct(ElemStructProp) && JsonHasMatchingStructField(*ElemJsonObj, ElemStructProp->Struct))
321     Объявляет — FPropertyImportContext ElemCtx = Ctx;
322     Вызывает ElemCtx.ElementIndices.Add(ContainerProp->GetName(), LogicalIndex)
323     Обновляет ElemCtx.PropertyPath операцией += с MapKeyString.IsEmpty() ? FString::Printf(TEXT("[%d]"), LogicalIndex) : FString::Printf(TEXT("[%s]"), *MapKeyString)
326     Возвращает ImportStructFieldsWithNotify(*ElemJsonObj, ElemStructProp->Struct, ElemMem, ElemCtx)
332 Объявляет — TMap<FString, int32> Indices = Ctx.ElementIndices;
333 Вызывает Indices.Add(ContainerProp->GetName(), LogicalIndex)
334 Возвращает EmitNotifyAndApplyJson( Ctx, EPropertyChangeType::ValueSet, Indices, NewElem, ElemProp, ElemMem)
```

<a id="sym-333516"></a>

## UE::ToolsetRegistry::Internal::HandleArrayElementRecursion

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ToolsetLibraryImpl.cpp, строка 341 · function

```
bool UE::ToolsetRegistry::Internal::HandleArrayElementRecursion(const TArray<TSharedPtr<FJsonValue>> & NewArray,const TArray<TSharedPtr<FJsonValue>> & OldArray,FProperty * ContainerProp,void * ContainerMemory,const FPropertyImportContext & Ctx)
```

AST · строки 341–363

```
348 Объявляет — FProperty* ElemProp = ContainerProp->IsA<FArrayProperty>() ? CastField<FArrayProperty>(ContainerProp)->Inner : CastField<FSetProperty>(ContainerProp)->ElementProp;
352 Объявляет — bool bAllOk = true;
353 Цикл — for (int32 i = 0; i < OldArray.Num(); ++i)
355   Объявляет — void* ElemMem = GetContainerElementPtr(ContainerProp, ContainerMemory, i);
356   Если (!HandleContainerElement(NewArray[i], OldArray[i], ContainerProp, ElemProp, ElemMem, i, FString(), Ctx))
359     Записывает в bAllOk значение false
362 Возвращает bAllOk
```

<a id="sym-333517"></a>

## UE::ToolsetRegistry::Internal::HandleContainerClear

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ToolsetLibraryImpl.cpp, строка 367 · function

```
bool UE::ToolsetRegistry::Internal::HandleContainerClear(const TSharedPtr<FJsonValue> & NewJson,FProperty * Property,void * PropertyMemory,const FPropertyImportContext & Ctx)
```

Возвращает результат EmitNotifyAndApplyJson с аргументами  Ctx, EPropertyChangeType::ArrayClear, Ctx.ElementIndices, NewJson, Property, PropertyMemory. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 367–376

```
373 Возвращает EmitNotifyAndApplyJson( Ctx, EPropertyChangeType::ArrayClear, Ctx.ElementIndices, NewJson, Property, PropertyMemory)
```

<a id="sym-333518"></a>

## UE::ToolsetRegistry::Internal::HandleArrayAdds

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ToolsetLibraryImpl.cpp, строка 381 · function

```
bool UE::ToolsetRegistry::Internal::HandleArrayAdds(const TArray<TSharedPtr<FJsonValue>> & NewArray,const TArray<TSharedPtr<FJsonValue>> & OldArray,const TArray<int32> & InsertedIndices,FProperty * Property,void * PropertyMemory,const FPropertyImportContext & Ctx)
```

AST · строки 381–403

```
389 Объявляет — TArray<TSharedPtr<FJsonValue>> Working = OldArray;
390 Перебор — for (const int32 Idx : InsertedIndices)
392   Вызывает Working.Insert(NewArray[Idx], Idx)
393   Объявляет — TMap<FString, int32> Indices = Ctx.ElementIndices;
394   Вызывает Indices.Add(Property->GetName(), Idx)
395   Если (!EmitNotifyAndApplyJson( Ctx, EPropertyChangeType::ArrayAdd, Indices, MakeShared<FJsonValueArray>(Working), Property, PropertyMemory))
399     Возвращает false
402 Возвращает true
```

<a id="sym-333519"></a>

## UE::ToolsetRegistry::Internal::HandleArrayRemoves

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ToolsetLibraryImpl.cpp, строка 407 · function

```
bool UE::ToolsetRegistry::Internal::HandleArrayRemoves(const TArray<TSharedPtr<FJsonValue>> & OldArray,const TArray<int32> & RemovedIndices,FProperty * Property,void * PropertyMemory,const FPropertyImportContext & Ctx)
```

AST · строки 407–429

```
414 Объявляет — TArray<TSharedPtr<FJsonValue>> Working = OldArray;
415 Цикл — for (int32 k = RemovedIndices.Num() - 1; k >= 0; --k)
417   Объявляет — const int32 Idx = RemovedIndices[k];
418   Вызывает Working.RemoveAt(Idx)
419   Объявляет — TMap<FString, int32> Indices = Ctx.ElementIndices;
420   Вызывает Indices.Add(Property->GetName(), Idx)
421   Если (!EmitNotifyAndApplyJson( Ctx, EPropertyChangeType::ArrayRemove, Indices, MakeShared<FJsonValueArray>(Working), Property, PropertyMemory))
425     Возвращает false
428 Возвращает true
```

<a id="sym-333520"></a>

## UE::ToolsetRegistry::Internal::HandleArraySizeChange

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ToolsetLibraryImpl.cpp, строка 438 · function

```
bool UE::ToolsetRegistry::Internal::HandleArraySizeChange(const TSharedPtr<FJsonValue> & NewJson,const TArray<TSharedPtr<FJsonValue>> & NewArray,const TArray<TSharedPtr<FJsonValue>> & OldArray,FProperty * Property,void * PropertyMemory,const FPropertyImportContext & Ctx)
```

AST · строки 438–467

```
446 Если (NewArray.Num() == 0)
448   Возвращает HandleContainerClear(NewJson, Property, PropertyMemory, Ctx)
451 Объявляет — const FContainerDiff Diff = DiffArray(OldArray, NewArray);
452 Объявляет — const bool bGrowing = NewArray.Num() > OldArray.Num();
453 Если (Diff.Kind != FContainerDiff::EKind::Pure)
455   Вызывает UKismetSystemLibrary::RaiseScriptError(FString::Printf( TEXT("SetObjectProperties: property '%s' — Array%s: elements changed alongside " "the size change; %s are ambiguous."), *Property->GetName(), bGrowing ? TEXT("Add") : TEXT("Remove"), bGrowing ? TEXT("insertion points") : TEXT("removed elements")))
461   Возвращает false
464 Возвращает bGrowing ? HandleArrayAdds(NewArray, OldArray, Diff.Indices, Property, PropertyMemory, Ctx) : HandleArrayRemoves(OldArray, Diff.Indices, Property, PropertyMemory, Ctx)
```

<a id="sym-333521"></a>

## UE::ToolsetRegistry::Internal::HandleMapElementRecursion

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ToolsetLibraryImpl.cpp, строка 472 · function

```
bool UE::ToolsetRegistry::Internal::HandleMapElementRecursion(const FJsonObject & NewJsonObj,const FJsonObject & OldJsonObj,FMapProperty * MapProp,void * PropertyMemory,const FPropertyImportContext & Ctx)
```

AST · строки 472–504

```
479 Объявляет — FProperty* ValueProp = MapProp->ValueProp;
480 Объявляет — FScriptMapHelper Helper(MapProp, PropertyMemory);
482 Объявляет — bool bAllOk = true;
483 Цикл — for (FScriptMapHelper::FIterator It(Helper); It; ++It)
485   Объявляет — FString ThisKey;
486   Вызывает MapProp->KeyProp->ExportTextItem_Direct( ThisKey, Helper.GetKeyPtr(It), nullptr, nullptr, PPF_None)
489   Объявляет — const TSharedPtr<FJsonValue> NewValue = NewJsonObj.TryGetField(ThisKey);
490   Объявляет — const TSharedPtr<FJsonValue> OldValue = OldJsonObj.TryGetField(ThisKey);
491   Если (!NewValue || !OldValue)
494     Переходит к следующей итерации — continue;
497   Если (!HandleContainerElement(NewValue, OldValue, MapProp, ValueProp, Helper.GetValuePtr(It), It.GetLogicalIndex(), ThisKey, Ctx))
500     Записывает в bAllOk значение false
503 Возвращает bAllOk
```

<a id="sym-333522"></a>

## UE::ToolsetRegistry::Internal::HandleMapAdds

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ToolsetLibraryImpl.cpp, строка 511 · function

```
bool UE::ToolsetRegistry::Internal::HandleMapAdds(const FJsonObject & NewJsonObj,const FJsonObject & OldJsonObj,const TArray<FString> & AddedKeys,FMapProperty * MapProp,void * PropertyMemory,const FPropertyImportContext & Ctx)
```

AST · строки 511–563

```
519 Объявляет — using namespace UE::ToolsetRegistry::Internal::ToolsetJson;
521 Объявляет — bool bAllOk = HandleMapElementRecursion(NewJsonObj, OldJsonObj, MapProp, PropertyMemory, Ctx);
525 Объявляет — TSharedPtr<FJsonObject> Working = MakeShared<FJsonObject>();
526 Перебор — for (const TPair<UE::FSharedString, TSharedPtr<FJsonValue>>& Pair : NewJsonObj.Values)
528   Если (OldJsonObj.HasField(Pair.Key.ToView()))
530     Вызывает Working->SetField(Pair.Key, Pair.Value)
534 Перебор — for (const FString& AddedKey : AddedKeys)
536   Вызывает Working->SetField(AddedKey, NewJsonObj.TryGetField(AddedKey))
538   Объявляет — TUniquePtr<FPropertyAccessChangeNotify> PreNotify = BuildNotify(Ctx, EPropertyChangeType::ArrayAdd, Ctx.ElementIndices);
540   Вызывает PropertyAccessUtil::EmitPreChangeNotify(PreNotify.Get(), false)
541   Объявляет — const bool bOk = JsonDataToProperty( MakeShared<FJsonValueObject>(Working), MapProp, PropertyMemory, Ctx.Object);
544   Объявляет — const int32 LogicalIdx = FindMapLogicalIndexByKeyString(MapProp, PropertyMemory, AddedKey);
546   Вызывает ensureMsgf(LogicalIdx != INDEX_NONE, TEXT("SetObjectProperties: added key '%s' not found in map '%s' after import."), *AddedKey, *MapProp->GetName())
549   Объявляет — TMap<FString, int32> PostIndices = Ctx.ElementIndices;
550   Если (LogicalIdx != INDEX_NONE)
552     Вызывает PostIndices.Add(MapProp->GetName(), LogicalIdx)
554   Объявляет — TUniquePtr<FPropertyAccessChangeNotify> PostNotify = BuildNotify(Ctx, EPropertyChangeType::ArrayAdd, PostIndices);
556   Вызывает PropertyAccessUtil::EmitPostChangeNotify(PostNotify.Get(), false)
557   Если (!bOk)
559     Возвращает false
562 Возвращает bAllOk
```

<a id="sym-333523"></a>

## UE::ToolsetRegistry::Internal::HandleMapRemoves

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ToolsetLibraryImpl.cpp, строка 567 · function

```
bool UE::ToolsetRegistry::Internal::HandleMapRemoves(const FJsonObject & NewJsonObj,const FJsonObject & OldJsonObj,const TArray<FString> & RemovedKeys,FMapProperty * MapProp,void * PropertyMemory,const FPropertyImportContext & Ctx)
```

AST · строки 567–598

```
575 Объявляет — TSharedPtr<FJsonObject> Working = MakeShared<FJsonObject>();
576 Записывает в Working->Values значение OldJsonObj.Values
577 Перебор — for (const FString& RemovedKey : RemovedKeys)
580   Объявляет — const int32 LogicalIdx = FindMapLogicalIndexByKeyString(MapProp, PropertyMemory, RemovedKey);
582   Объявляет — TMap<FString, int32> Indices = Ctx.ElementIndices;
583   Если (LogicalIdx != INDEX_NONE)
585     Вызывает Indices.Add(MapProp->GetName(), LogicalIdx)
587   Вызывает Working->RemoveField(RemovedKey)
588   Если (!EmitNotifyAndApplyJson( Ctx, EPropertyChangeType::ArrayRemove, Indices, MakeShared<FJsonValueObject>(Working), MapProp, PropertyMemory))
592     Возвращает false
597 Возвращает HandleMapElementRecursion(NewJsonObj, OldJsonObj, MapProp, PropertyMemory, Ctx)
```

<a id="sym-333524"></a>

## UE::ToolsetRegistry::Internal::HandleMapChange

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ToolsetLibraryImpl.cpp, строка 603 · function

```
bool UE::ToolsetRegistry::Internal::HandleMapChange(const TSharedPtr<FJsonValue> & NewJson,const FJsonObject & NewJsonObj,const FJsonObject & OldJsonObj,FMapProperty * MapProp,void * PropertyMemory,const FPropertyImportContext & Ctx)
```

AST · строки 603–654

```
611 Объявляет — const int32 Delta = NewJsonObj.Values.Num() - OldJsonObj.Values.Num();
612 Объявляет — const FContainerDiff Diff = DiffMap(OldJsonObj, NewJsonObj);
614 Если (Delta == 0)
616   Если (Diff.Kind != FContainerDiff::EKind::Pure)
618     Вызывает UKismetSystemLibrary::RaiseScriptError(FString::Printf( TEXT("SetObjectProperties: property '%s' — keys swapped without size change; " "changes are ambiguous."), *MapProp->GetName()))
622     Возвращает false
624   Возвращает HandleMapElementRecursion(NewJsonObj, OldJsonObj, MapProp, PropertyMemory, Ctx)
627 Если (Delta > 0)
629   Если (Diff.Kind != FContainerDiff::EKind::Pure)
631     Вызывает UKismetSystemLibrary::RaiseScriptError(FString::Printf( TEXT("SetObjectProperties: property '%s' — MapAdd: keys removed alongside " "the size increase; changes are ambiguous."), *MapProp->GetName()))
635     Возвращает false
637   Возвращает HandleMapAdds(NewJsonObj, OldJsonObj, Diff.Keys, MapProp, PropertyMemory, Ctx)
641 Если (NewJsonObj.Values.Num() == 0)
643   Возвращает HandleContainerClear(NewJson, MapProp, PropertyMemory, Ctx)
645 Если (Diff.Kind != FContainerDiff::EKind::Pure)
647   Вызывает UKismetSystemLibrary::RaiseScriptError(FString::Printf( TEXT("SetObjectProperties: property '%s' — MapRemove: keys added alongside " "the size decrease; changes are ambiguous."), *MapProp->GetName()))
651   Возвращает false
653 Возвращает HandleMapRemoves(NewJsonObj, OldJsonObj, Diff.Keys, MapProp, PropertyMemory, Ctx)
```

<a id="sym-333525"></a>

## UE::ToolsetRegistry::Internal::BuildUnmatchedKeyPath

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ToolsetLibraryImpl.cpp, строка 661 · function

```
FString UE::ToolsetRegistry::Internal::BuildUnmatchedKeyPath(const FPropertyImportContext & Ctx,FStringView LeafKey)
```

AST · строки 661–668

```
663 Если (Ctx.PropertyPath.IsEmpty())
665   Возвращает FString(LeafKey)
667 Возвращает Ctx.PropertyPath + TEXT(".") + FString(LeafKey)
```

<a id="sym-333526"></a>

## UE::ToolsetRegistry::Internal::ImportStructFieldsWithNotify

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ToolsetLibraryImpl.cpp, строка 676 · function

```
bool UE::ToolsetRegistry::Internal::ImportStructFieldsWithNotify(const TSharedPtr<FJsonObject> & NewJsonObj,const UStruct * Struct,void * StructMemory,FPropertyImportContext Ctx)
```

AST · строки 676–713

```
682 Объявляет — bool bAllOk = true;
683 Перебор — for (const TPair<UE::FSharedString, TSharedPtr<FJsonValue>>& Pair : NewJsonObj->Values)
685   Объявляет — FProperty* FieldProp = FindFProperty<FProperty>(Struct, FName(*Pair.Key));
686   Если (!FieldProp)
688     Если (Ctx.OutUnmatchedKeys)
690       Вызывает Ctx.OutUnmatchedKeys->Add(BuildUnmatchedKeyPath(Ctx, Pair.Key.ToView()))
692     Записывает в bAllOk значение false
693     Переходит к следующей итерации — continue;
696   Объявляет — void* FieldMem = FieldProp->ContainerPtrToValuePtr<void>(StructMemory);
697   Объявляет — FPropertyImportContext FieldCtx = Ctx;
698   Вызывает FieldCtx.Chain.Add(FieldProp)
701   Если (!FieldCtx.PropertyPath.IsEmpty())
703     Обновляет FieldCtx.PropertyPath операцией += с TEXT(".")
705   Обновляет FieldCtx.PropertyPath операцией += с FieldProp->GetName()
707   Если (!ImportPropertyWithNotify(Pair.Value, FieldProp, FieldMem, FieldCtx))
709     Записывает в bAllOk значение false
712 Возвращает bAllOk
```

<a id="sym-333527"></a>

## UE::ToolsetRegistry::Internal::ImportPropertyWithNotify

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ToolsetLibraryImpl.cpp, строка 719 · function

```
bool UE::ToolsetRegistry::Internal::ImportPropertyWithNotify(const TSharedPtr<FJsonValue> & NewJson,FProperty * Property,void * PropertyMemory,FPropertyImportContext Ctx)
```

AST · строки 719–784

```
725 Объявляет — using namespace UE::ToolsetRegistry::Internal::ToolsetJson;
727 Если (!NewJson.IsValid())
729   Возвращает false
732 Если (Ctx.bBypassContainerChecking)
734   Возвращает EmitValueSet(NewJson, Property, PropertyMemory, Ctx)
737 Если (const FStructProperty* StructProp = CastField<FStructProperty>(Property))
739   Объявляет — const TSharedPtr<FJsonObject>* JsonObj = nullptr;
740   Если (NewJson->TryGetObject(JsonObj) && ShouldRecurseIntoStruct(StructProp) && JsonHasMatchingStructField(*JsonObj, StructProp->Struct))
743     Возвращает ImportStructFieldsWithNotify(*JsonObj, StructProp->Struct, PropertyMemory, Ctx)
747 Иначе
747   Если (Property->IsA<FArrayProperty>() || Property->IsA<FSetProperty>())
749     Объявляет — const TArray<TSharedPtr<FJsonValue>>* NewArray = nullptr;
750     Если (NewJson->TryGetArray(NewArray))
752       Объявляет — TSharedPtr<FJsonValue> OldJsonValue = PropertyToJsonData(Property, PropertyMemory);
753       Объявляет — const TArray<TSharedPtr<FJsonValue>>* OldArray = nullptr;
754       Если (OldJsonValue.IsValid() && OldJsonValue->TryGetArray(OldArray))
756         Объявляет — const int32 Delta = NewArray->Num() - OldArray->Num();
757         Если (Delta == 0)
759           Возвращает HandleArrayElementRecursion(*NewArray, *OldArray, Property, PropertyMemory, Ctx)
761         Возвращает HandleArraySizeChange(NewJson, *NewArray, *OldArray, Property, PropertyMemory, Ctx)
767   Иначе
767     Если (FMapProperty* MapProp = CastField<FMapProperty>(Property))
769       Объявляет — const TSharedPtr<FJsonObject>* NewJsonObj = nullptr;
770       Если (NewJson->TryGetObject(NewJsonObj))
772         Объявляет — TSharedPtr<FJsonValue> OldJsonValue = PropertyToJsonData(Property, PropertyMemory);
773         Объявляет — const TSharedPtr<FJsonObject>* OldJsonObj = nullptr;
774         Если (OldJsonValue.IsValid() && OldJsonValue->TryGetObject(OldJsonObj))
776           Возвращает HandleMapChange(NewJson, **NewJsonObj, **OldJsonObj, MapProp, PropertyMemory, Ctx)
783 Возвращает EmitValueSet(NewJson, Property, PropertyMemory, Ctx)
```

<a id="sym-333528"></a>

## UE::ToolsetRegistry::Internal::IsPerInstanceChildActorEditingBlocked

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ToolsetLibraryImpl.cpp, строка 786 · function

```
bool UE::ToolsetRegistry::Internal::IsPerInstanceChildActorEditingBlocked(const UObject * Object)
```

AST · строки 786–803

```
788 Если (UChildActorComponent::ExperimentalAllowPerInstanceChildActorProperties())
790   Возвращает false
793 Объявляет — const AActor* Actor = Cast<AActor>(Object);
794 Если (!Actor)
796   Если (const UActorComponent* Component = Cast<UActorComponent>(Object))
798     Записывает в Actor значение Component->GetOwner()
802 Возвращает Actor && Actor->IsChildActor()
```

<a id="sym-333529"></a>

## UE::ToolsetRegistry::Internal::ImportPropertyWithNotify

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ToolsetLibraryImpl.h, строка 63 · prototype

```
bool UE::ToolsetRegistry::Internal::ImportPropertyWithNotify(const TSharedPtr<FJsonValue> & NewJson,FProperty * Property,void * PropertyMemory,FPropertyImportContext Ctx)
```

[Разбор связанной реализации](symbols-0334.md#sym-333527)

Комментарий исходника

```
Imports NewJson into the property at PropertyMemory, emitting the correct Pre/Post change
notifications (ArrayAdd/ArrayRemove/ArrayClear/ValueSet) based on the detected change type.
Recurses into structs and same-size containers to find nested container changes.
FObjectProperty and special struct types (FInstancedStruct, IJsonObjectStructConverter
implementors) fall through to ValueSet.
TODO: Update JsonObjectConverter to track property and subobject chains and pass
this information to its ImportCb. We can then move this logic to the JsonObjectConverter
and our ImportCb overrides, making it more tractable to handle notifies within FObjectProperty, 
for example (UE-379502)
```

<a id="sym-333530"></a>

## UE::ToolsetRegistry::Internal::IsPerInstanceChildActorEditingBlocked

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ToolsetLibraryImpl.h, строка 74 · prototype

```
bool UE::ToolsetRegistry::Internal::IsPerInstanceChildActorEditingBlocked(const UObject * Object)
```

[Разбор связанной реализации](symbols-0334.md#sym-333528)

Комментарий исходника

```
True when Object is a child actor instance, or a component owned by one, while per-instance
child actor editing is disabled. Such a write does not survive the child's next
reconstruction, so callers should refuse rather than write.
```

<a id="sym-333531"></a>

## UE::ToolsetRegistry::FToolsetRegistry::FToolsetRegistry

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ToolsetRegistry.cpp, строка 23 · function

```
UE::ToolsetRegistry::FToolsetRegistry::FToolsetRegistry(const TArray<FString> & InBlockedNames,const TArray<FString> & InAllowedNames)
```

AST · строки 23–40

```
26 Инициализирует — : BlockedNames(InBlockedNames), AllowedNames(InAllowedNames)
29 Объявляет — TSharedPtr<FToolsetColorConverter> ColorConverter = MakeShared<FToolsetColorConverter>();
30 Вызывает RegisterConverter(ColorConverter)
32 Объявляет — TSharedPtr<FToolsetReferenceConverter> ReferenceConverter = MakeShared<FToolsetReferenceConverter>();
33 Вызывает RegisterConverter(ReferenceConverter)
35 Объявляет — TSharedPtr<FToolsetTransformConverter> TransformConverter = MakeShared<FToolsetTransformConverter>();
36 Вызывает RegisterConverter(TransformConverter)
38 Объявляет — TSharedPtr<FToolsetGuidConverter> GuidConverter = MakeShared<FToolsetGuidConverter>();
39 Вызывает RegisterConverter(GuidConverter)
```

<a id="sym-333532"></a>

## UE::ToolsetRegistry::FToolsetRegistry::~FToolsetRegistry

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ToolsetRegistry.cpp, строка 42 · prototype

```
UE::ToolsetRegistry::FToolsetRegistry::~FToolsetRegistry()
```

Явное объявление · строки 42–42

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-333533"></a>

## UE::ToolsetRegistry::FToolDescriptor::FromString

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ToolsetRegistry.cpp, строка 44 · function

```
TValueOrError<FToolDescriptor,FString> UE::ToolsetRegistry::FToolDescriptor::FromString(const FString & ToolsetAndToolName,bool LogErrors)
```

AST · строки 44–63

```
47 Объявляет — FToolDescriptor Descriptor;
48 Если (!ToolsetAndToolName.Split( TEXT("."), &Descriptor.ToolsetName, &Descriptor.ToolName, ESearchCase::IgnoreCase, ESearchDir::FromEnd) || Descriptor.ToolsetName.IsEmpty() || Descriptor.ToolName.IsEmpty())
53   Объявляет — FString Message = FString::Printf( TEXT("Invalid tool name format. Expected format: ToolsetName.ToolName, got %s"), *ToolsetAndToolName);
56   Если (LogErrors)
58     Вызывает UE_LOGF(LogToolsetRegistry, Error, "%ls", *Message)
60   Возвращает MakeError(Message)
62 Возвращает MakeValue(Descriptor)
```

<a id="sym-333534"></a>

## UE::ToolsetRegistry::FToolsetRegistry::ApplyFiltersToAllToolsets

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ToolsetRegistry.cpp, строка 65 · function

```
void UE::ToolsetRegistry::FToolsetRegistry::ApplyFiltersToAllToolsets()
```

AST · строки 65–72

```
67 Перебор — for (const auto& [ToolsetName, Toolset] : ToolsetHandlers)
69   Вызывает Toolset->SetNameFilters(BlockedNames, AllowedNames)
71 Вызывает OnToolsetRegistryChanged.Broadcast()
```

<a id="sym-333535"></a>

## UE::ToolsetRegistry::FToolsetRegistry::AddBlockedName

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ToolsetRegistry.cpp, строка 74 · function

```
void UE::ToolsetRegistry::FToolsetRegistry::AddBlockedName(const FString & Name)
```

AST · строки 74–82

```
76 Если (Name.IsEmpty() || BlockedNames.Contains(Name))
78   Завершает вызов без значения
80 Вызывает BlockedNames.Add(Name)
81 Вызывает ApplyFiltersToAllToolsets()
```

<a id="sym-333536"></a>

## UE::ToolsetRegistry::FToolsetRegistry::RemoveBlockedName

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ToolsetRegistry.cpp, строка 84 · function

```
void UE::ToolsetRegistry::FToolsetRegistry::RemoveBlockedName(const FString & Name)
```

AST · строки 84–91

```
86 Если (BlockedNames.Remove(Name) == 0)
88   Завершает вызов без значения
90 Вызывает ApplyFiltersToAllToolsets()
```

<a id="sym-333537"></a>

## UE::ToolsetRegistry::FToolsetRegistry::GetBlockedNames

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ToolsetRegistry.cpp, строка 93 · function

```
const TArray<FString> & UE::ToolsetRegistry::FToolsetRegistry::GetBlockedNames() const
```

Границы Ctags · строки 93–96

```
95 Возвращает BlockedNames
```

<a id="sym-333538"></a>

## UE::ToolsetRegistry::FToolsetRegistry::AddAllowedName

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ToolsetRegistry.cpp, строка 98 · function

```
void UE::ToolsetRegistry::FToolsetRegistry::AddAllowedName(const FString & Name)
```

AST · строки 98–106

```
100 Если (Name.IsEmpty() || AllowedNames.Contains(Name))
102   Завершает вызов без значения
104 Вызывает AllowedNames.Add(Name)
105 Вызывает ApplyFiltersToAllToolsets()
```

<a id="sym-333539"></a>

## UE::ToolsetRegistry::FToolsetRegistry::RemoveAllowedName

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ToolsetRegistry.cpp, строка 108 · function

```
void UE::ToolsetRegistry::FToolsetRegistry::RemoveAllowedName(const FString & Name)
```

AST · строки 108–115

```
110 Если (AllowedNames.Remove(Name) == 0)
112   Завершает вызов без значения
114 Вызывает ApplyFiltersToAllToolsets()
```

<a id="sym-333540"></a>

## UE::ToolsetRegistry::FToolsetRegistry::GetAllowedNames

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ToolsetRegistry.cpp, строка 117 · function

```
const TArray<FString> & UE::ToolsetRegistry::FToolsetRegistry::GetAllowedNames() const
```

Границы Ctags · строки 117–120

```
119 Возвращает AllowedNames
```

<a id="sym-333541"></a>

## UE::ToolsetRegistry::FToolsetRegistry::RegisterToolset

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ToolsetRegistry.cpp, строка 122 · function

```
bool UE::ToolsetRegistry::FToolsetRegistry::RegisterToolset(TSharedPtr<FToolset> ToolsetHandler)
```

AST · строки 122–142

```
124 Если (!ToolsetHandler.IsValid())
126   Вызывает UE_LOGF(LogToolsetRegistry, Warning, "Toolset must not be null")
127   Возвращает false
129 Если (ToolsetHandlers.Contains(ToolsetHandler->GetToolsetName()))
131   Вызывает UE_LOGF( LogToolsetRegistry, Warning, "Toolset '%ls' already registered.", *ToolsetHandler->GetToolsetName())
134   Возвращает false
136 Вызывает ToolsetHandlers.Add(ToolsetHandler->GetToolsetName(), ToolsetHandler)
138 Вызывает ToolsetHandler->SetNameFilters(BlockedNames, AllowedNames)
140 Вызывает OnToolsetRegistryChanged.Broadcast()
141 Возвращает true
```

<a id="sym-333542"></a>

## UE::ToolsetRegistry::FToolsetRegistry::UnregisterToolset

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ToolsetRegistry.cpp, строка 144 · function

```
bool UE::ToolsetRegistry::FToolsetRegistry::UnregisterToolset(TSharedPtr<FToolset> ToolsetHandler)
```

AST · строки 144–160

```
146 Если (!ToolsetHandler.IsValid())
148   Вызывает UE_LOGF(LogToolsetRegistry, Warning, "Toolset must not be null")
149   Возвращает false
151 Если (ToolsetHandlers.Remove(ToolsetHandler->GetToolsetName()) == 0)
153   Вызывает UE_LOGF( LogToolsetRegistry, Warning, "Toolset '%ls' not registered", *ToolsetHandler->GetToolsetName())
156   Возвращает false
158 Вызывает OnToolsetRegistryChanged.Broadcast()
159 Возвращает true
```

<a id="sym-333543"></a>

## UE::ToolsetRegistry::FToolsetRegistry::Find

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ToolsetRegistry.cpp, строка 162 · function

```
TSharedPtr<FToolset> UE::ToolsetRegistry::FToolsetRegistry::Find(const FString & ToolsetName,bool LogErrors,FString * ErrorMessage)
```

AST · строки 162–184

```
165 Объявляет — TSharedPtr<FToolset>* FoundToolsetHandler = ToolsetHandlers.Find(ToolsetName);
166 Если (FoundToolsetHandler != nullptr && (*FoundToolsetHandler)->IsEnabled())
168   Возвращает *FoundToolsetHandler
171 Если (LogErrors || ErrorMessage)
173   Объявляет — FString Message = FString::Printf(TEXT("Toolset '%s' not found"), *ToolsetName);
174   Если (LogErrors)
176     Вызывает UE_LOGF(LogToolsetRegistry, Error, "%ls", *Message)
178   Если (ErrorMessage != nullptr)
180     Записывает в *ErrorMessage значение Message
183 Возвращает nullptr
```

<a id="sym-333544"></a>

## UE::ToolsetRegistry::FToolsetRegistry::ExecuteTool

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ToolsetRegistry.cpp, строка 186 · function

```
TFuture<TValueOrError<FString,FString>> UE::ToolsetRegistry::FToolsetRegistry::ExecuteTool(const FString & ToolsetAndToolName,const FString & JsonInput)
```

AST · строки 186–200

```
190 Объявляет — TValueOrError<FToolDescriptor, FString> ToolDescriptor = FToolDescriptor::FromString(ToolsetAndToolName);
192 Если (ToolDescriptor.HasError())
194   Возвращает MakeFulfilledPromise<TValueOrError<FString, FString>>( MakeError(ToolDescriptor.StealError())).GetFuture()
199 Возвращает ExecuteTool(ToolDescriptor.StealValue(), JsonInput)
```

<a id="sym-333545"></a>

## UE::ToolsetRegistry::FToolsetRegistry::ExecuteTool

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ToolsetRegistry.cpp, строка 202 · function

```
TFuture<TValueOrError<FString,FString>> UE::ToolsetRegistry::FToolsetRegistry::ExecuteTool(const FToolDescriptor & ToolDescriptor,const FString & JsonInput)
```

AST · строки 202–217

```
205 Объявляет — TSharedPtr<FToolset>* FoundToolsetHandler = ToolsetHandlers.Find(ToolDescriptor.ToolsetName);
206 Если (!FoundToolsetHandler)
208   Объявляет — FString Message = FString::Printf( TEXT("Toolset '%s' not found"), *ToolDescriptor.ToolsetName);
210   Вызывает UE_LOGF(LogToolsetRegistry, Error, "%ls", *Message)
211   Возвращает MakeFulfilledPromise<TValueOrError<FString, FString>>( MakeError(Message)).GetFuture()
216 Возвращает (*FoundToolsetHandler)->ExecuteTool(ToolDescriptor.ToolName, JsonInput)
```

<a id="sym-333546"></a>

## UE::ToolsetRegistry::FToolsetRegistry::ForEachToolset

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ToolsetRegistry.cpp, строка 219 · function

```
void UE::ToolsetRegistry::FToolsetRegistry::ForEachToolset(TFunctionRef<void (const FString & Name,const FToolset & Toolset)> Callback) const
```

AST · строки 219–229

```
222 Перебор — for (const TPair<FString, TSharedPtr<FToolset>>& Pair : ToolsetHandlers)
224   Если (Pair.Value.IsValid() && Pair.Value->IsEnabled())
226     Вызывает Callback(Pair.Key, *Pair.Value)
```

<a id="sym-333547"></a>

## UE::ToolsetRegistry::FToolsetRegistry::GetToolsetJsonSchemas

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ToolsetRegistry.cpp, строка 231 · function

```
FString UE::ToolsetRegistry::FToolsetRegistry::GetToolsetJsonSchemas() const
```

AST · строки 231–246

```
233 Объявляет — FString Result = TEXT("[");
234 Объявляет — bool bFirst = true;
235 Перебор — for (const auto& [Name, Toolset]: ToolsetHandlers)
237   Объявляет — FString Schema = Toolset->GetJsonSchema();
238   Если (Schema.IsEmpty())
238     Переходит к следующей итерации — continue;
240   Если (!bFirst)
240     Обновляет Result операцией += с TEXT(",")
241   Записывает в bFirst значение false
242   Обновляет Result операцией += с Schema
244 Обновляет Result операцией += с TEXT("]")
245 Возвращает Result
```

<a id="sym-333548"></a>

## UE::ToolsetRegistry::FToolsetRegistry::RegisterConverter

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ToolsetRegistry.cpp, строка 248 · function

```
bool UE::ToolsetRegistry::FToolsetRegistry::RegisterConverter(TSharedPtr<FToolsetJsonConverter> JsonConverter)
```

AST · строки 248–254

```
250 Вызывает verify(JsonConverter.IsValid())
251 Вызывает verify(!JsonConverters.Contains(JsonConverter->GetName()))
252 Вызывает JsonConverters.Add(JsonConverter->GetName(), JsonConverter)
253 Возвращает true
```

<a id="sym-333549"></a>

## UE::ToolsetRegistry::FToolsetRegistry::UnregisterConverter

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ToolsetRegistry.cpp, строка 256 · function

```
bool UE::ToolsetRegistry::FToolsetRegistry::UnregisterConverter(TSharedPtr<FToolsetJsonConverter> JsonConverter)
```

AST · строки 256–261

```
258 Вызывает verify(JsonConverter.IsValid())
259 Вызывает verify(JsonConverters.Remove(JsonConverter->GetName()))
260 Возвращает true
```

<a id="sym-333550"></a>

## UE::ToolsetRegistry::FToolsetRegistry::GetConverterForProperty

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ToolsetRegistry.cpp, строка 263 · function

```
TSharedPtr<FToolsetJsonConverter> UE::ToolsetRegistry::FToolsetRegistry::GetConverterForProperty(TNotNull<const FProperty * > Property)
```

AST · строки 263–274

```
266 Перебор — for (const auto& Converter : JsonConverters)
268   Если (Converter.Value->CanConvertProperty(Property))
270     Возвращает Converter.Value
273 Возвращает nullptr
```

<a id="sym-333551"></a>

## UToolsetRegistrySubsystem::Get

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ToolsetRegistrySubsystem.cpp, строка 13 · function

```
TValueOrError<TObjectPtr<UToolsetRegistrySubsystem>,FString> UToolsetRegistrySubsystem::Get(const FString & WarningMessage)
```

AST · строки 13–40

```
17 Объявляет — auto MaybeWarnOnError = [&WarningMessage](const FString& ErrorMessage) { if (!WarningMessage.IsEmpty()) { UE_LOGF(LogToolsetRegistry, Warning, "%ls: %ls", *WarningMessage, *ErrorMessage); } return MakeError(ErrorMessage); };
26 Если (!GEditor)
28   Возвращает MaybeWarnOnError(TEXT("Editor is not available"))
31 Объявляет — TObjectPtr<UToolsetRegistrySubsystem> ToolsetRegistrySubsystem( GEditor->GetEditorSubsystem<UToolsetRegistrySubsystem>());
34 Если (!ToolsetRegistrySubsystem)
36   Возвращает MaybeWarnOnError(TEXT("ToolsetRegistrySubsystem subsystem is not available"))
39 Возвращает MakeValue(ToolsetRegistrySubsystem)
```

<a id="sym-333552"></a>

## UToolsetRegistrySubsystem::Get::__anond19c10360102

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ToolsetRegistrySubsystem.cpp, строка 18 · function

```
UToolsetRegistrySubsystem::Get::__anond19c10360102(const FString& ErrorMessage)
```

Лямбда AST · строки 18–24

```
17 Захват лямбды — [&WarningMessage]
19 Если (!WarningMessage.IsEmpty())
21   Вызывает UE_LOGF(LogToolsetRegistry, Warning, "%ls: %ls", *WarningMessage, *ErrorMessage)
23 Возвращает MakeError(ErrorMessage)
```

<a id="sym-333553"></a>

## UToolsetRegistrySubsystem::Initialize

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ToolsetRegistrySubsystem.cpp, строка 42 · function

```
void UToolsetRegistrySubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 42–50

```
44 Вызывает Super::Initialize(Collection)
45 Объявляет — const UToolsetRegistrySettings* Settings = GetDefault<UToolsetRegistrySettings>();
46 Записывает в ToolsetRegistry значение UE::ToolsetRegistry::FToolsetRegistry( Settings->BlockedNames, Settings->AllowedNames)
49 Вызывает UToolsetRegistry::RegisterToolsetClass(UAgentSkillToolset::StaticClass())
```

<a id="sym-333554"></a>

## UToolsetRegistrySubsystem::Deinitialize

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ToolsetRegistrySubsystem.cpp, строка 52 · function

```
void UToolsetRegistrySubsystem::Deinitialize()
```

AST · строки 52–56

```
54 Вызывает UToolsetRegistry::UnregisterToolsetClass(UAgentSkillToolset::StaticClass())
55 Вызывает Super::Deinitialize()
```

<a id="sym-333555"></a>

## UE::ToolsetRegistry::FToolsetTransformConverter::GetName

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/TransformConverter.cpp, строка 11 · function

```
FString UE::ToolsetRegistry::FToolsetTransformConverter::GetName() const
```

AST · строки 11–15

```
13 Объявляет — static FString Name(TEXT("TransformConverter"));
14 Возвращает Name
```

<a id="sym-333556"></a>

## UE::ToolsetRegistry::FToolsetTransformConverter::CanConvertProperty

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/TransformConverter.cpp, строка 17 · function

```
bool UE::ToolsetRegistry::FToolsetTransformConverter::CanConvertProperty(TNotNull<const FProperty * > Property)
```

AST · строки 17–27

```
19 Если (const FStructProperty* StructProperty = CastField<FStructProperty>(Property))
21   Если (StructProperty->Struct == TBaseStructure<FTransform>::Get())
23     Возвращает true
26 Возвращает false
```

<a id="sym-333557"></a>

## UE::ToolsetRegistry::FToolsetTransformConverter::PropertyToJsonSchema

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/TransformConverter.cpp, строка 29 · function

```
TSharedPtr<FJsonObject> UE::ToolsetRegistry::FToolsetTransformConverter::PropertyToJsonSchema(TNotNull<const FProperty * > Property)
```

AST · строки 29–33

```
32 Возвращает ToolsetStructToJsonSchema(FToolsetTransform::StaticStruct())
```

<a id="sym-333558"></a>

## UE::ToolsetRegistry::FToolsetTransformConverter::PropertyToDefault

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/TransformConverter.cpp, строка 35 · function

```
TSharedPtr<FJsonValue> UE::ToolsetRegistry::FToolsetTransformConverter::PropertyToDefault(TNotNull<const FProperty * > Property,const FString & DefaultString)
```

AST · строки 35–46

```
38 Объявляет — FTransform DefaultTransform = FTransform::Identity;
39 Если (!DefaultString.IsEmpty())
41   Вызывает Property->ImportText_Direct(*DefaultString, &DefaultTransform, nullptr, PPF_None)
43 Объявляет — FToolsetTransform ToolsetTransform = FromUE(DefaultTransform);
44 Возвращает MakeShared<FJsonValueObject>( ToolsetStructToJsonData(FToolsetTransform::StaticStruct(), &ToolsetTransform))
```

<a id="sym-333559"></a>

## UE::ToolsetRegistry::FToolsetTransformConverter::PropertyToJsonData

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/TransformConverter.cpp, строка 48 · function

```
TSharedPtr<FJsonValue> UE::ToolsetRegistry::FToolsetTransformConverter::PropertyToJsonData(TNotNull<FProperty * > Property,const void * Value)
```

AST · строки 48–55

```
51 Объявляет — const FTransform& Transform = *static_cast<const FTransform*>(Value);
52 Объявляет — FToolsetTransform ToolsetTransform = FromUE(Transform);
53 Возвращает MakeShared<FJsonValueObject>( ToolsetStructToJsonData(FToolsetTransform::StaticStruct(), &ToolsetTransform))
```

<a id="sym-333560"></a>

## UE::ToolsetRegistry::FToolsetTransformConverter::JsonDataToProperty

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/TransformConverter.cpp, строка 57 · function

```
bool UE::ToolsetRegistry::FToolsetTransformConverter::JsonDataToProperty(const TSharedPtr<FJsonValue> & JsonValue,TNotNull<FProperty * > Property,void * OutValue,UObject * Outer)
```

AST · строки 57–75

```
61 Объявляет — TSharedPtr<FJsonObject> JsonObject = JsonValue->AsObject();
62 Если (!JsonObject.IsValid())
64   Возвращает false
66 Объявляет — FTransform& OutTransform = *static_cast<FTransform*>(OutValue);
67 Объявляет — FToolsetTransform ToolsetTransform;
68 Если (!ToolsetJsonDataToStruct( JsonObject.ToSharedRef(), FToolsetTransform::StaticStruct(), &ToolsetTransform))
71   Возвращает false
73 Записывает в OutTransform значение ToUE(ToolsetTransform, OutTransform)
74 Возвращает true
```

<a id="sym-333561"></a>

## UE::ToolsetRegistry::FToolsetTransformConverter::ToUE

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/TransformConverter.cpp, строка 77 · function

```
FTransform UE::ToolsetRegistry::FToolsetTransformConverter::ToUE(const FToolsetTransform & Transform,const FTransform & Base)
```

AST · строки 77–94

```
80 Объявляет — FTransform Result = Base;
81 Если (Transform.Location.IsSet())
83   Вызывает Result.SetTranslation(Transform.Location.GetValue())
85 Если (Transform.Rotation.IsSet())
87   Вызывает Result.SetRotation(Transform.Rotation.GetValue().Quaternion())
89 Если (Transform.Scale.IsSet())
91   Вызывает Result.SetScale3D(Transform.Scale.GetValue())
93 Возвращает Result
```

<a id="sym-333562"></a>

## UE::ToolsetRegistry::FToolsetTransformConverter::FromUE

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/TransformConverter.cpp, строка 96 · function

```
FToolsetTransform UE::ToolsetRegistry::FToolsetTransformConverter::FromUE(const FTransform & Transform)
```

AST · строки 96–103

```
98 Объявляет — FToolsetTransform Result;
99 Записывает в Result.Location значение Transform.GetTranslation()
100 Записывает в Result.Rotation значение Transform.GetRotation().Rotator()
101 Записывает в Result.Scale значение Transform.GetScale3D()
102 Возвращает Result
```

<a id="sym-333563"></a>

## UE::ToolsetRegistry::FToolsetTransformConverter::GetName

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/TransformConverter.h, строка 37 · prototype

```
FString UE::ToolsetRegistry::FToolsetTransformConverter::GetName() const
```

[Разбор связанной реализации](symbols-0334.md#sym-333555)

<a id="sym-333564"></a>

## UE::ToolsetRegistry::FToolsetTransformConverter::CanConvertProperty

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/TransformConverter.h, строка 39 · prototype

```
bool UE::ToolsetRegistry::FToolsetTransformConverter::CanConvertProperty(TNotNull<const FProperty * > Property)
```

[Разбор связанной реализации](symbols-0334.md#sym-333556)

<a id="sym-333565"></a>

## UE::ToolsetRegistry::FToolsetTransformConverter::PropertyToJsonSchema

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/TransformConverter.h, строка 41 · prototype

```
TSharedPtr<FJsonObject> UE::ToolsetRegistry::FToolsetTransformConverter::PropertyToJsonSchema(TNotNull<const FProperty * > Property)
```

[Разбор связанной реализации](symbols-0334.md#sym-333557)

<a id="sym-333566"></a>

## UE::ToolsetRegistry::FToolsetTransformConverter::PropertyToDefault

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/TransformConverter.h, строка 44 · prototype

```
TSharedPtr<FJsonValue> UE::ToolsetRegistry::FToolsetTransformConverter::PropertyToDefault(TNotNull<const FProperty * > Property,const FString & DefaultString)
```

[Разбор связанной реализации](symbols-0334.md#sym-333558)

<a id="sym-333567"></a>

## UE::ToolsetRegistry::FToolsetTransformConverter::PropertyToJsonData

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/TransformConverter.h, строка 47 · prototype

```
TSharedPtr<FJsonValue> UE::ToolsetRegistry::FToolsetTransformConverter::PropertyToJsonData(TNotNull<FProperty * > Property,const void * Value)
```

[Разбор связанной реализации](symbols-0334.md#sym-333559)

<a id="sym-333568"></a>

## UE::ToolsetRegistry::FToolsetTransformConverter::JsonDataToProperty

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/TransformConverter.h, строка 50 · prototype

```
bool UE::ToolsetRegistry::FToolsetTransformConverter::JsonDataToProperty(const TSharedPtr<FJsonValue> & JsonValue,TNotNull<FProperty * > Property,void * OutValue,UObject * Outer)
```

[Разбор связанной реализации](symbols-0334.md#sym-333560)

<a id="sym-333569"></a>

## UE::ToolsetRegistry::FToolsetTransformConverter::ToUE

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/TransformConverter.h, строка 57 · prototype

```
FTransform UE::ToolsetRegistry::FToolsetTransformConverter::ToUE(const FToolsetTransform & Transform,const FTransform & Base=FTransform::Identity)
```

[Разбор связанной реализации](symbols-0334.md#sym-333561)

Комментарий исходника

```
Equivalent to Python's to_ue: applies set fields on top of Base, leaves unset fields
at their Base values.
```

<a id="sym-333570"></a>

## UE::ToolsetRegistry::FToolsetTransformConverter::FromUE

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/TransformConverter.h, строка 61 · prototype

```
FToolsetTransform UE::ToolsetRegistry::FToolsetTransformConverter::FromUE(const FTransform & Transform)
```

[Разбор связанной реализации](symbols-0334.md#sym-333562)

Комментарий исходника

```
Equivalent to Python's from_ue: always populates all three fields from the transform.
```

<a id="sym-333571"></a>

## UToolsetRegistry::IsAvailable

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/UToolsetRegistry.cpp, строка 17 · function

```
bool UToolsetRegistry::IsAvailable()
```

AST · строки 17–20

```
19 Возвращает UToolsetRegistrySubsystem::Get(TEXT("IsAvailable")).HasValue()
```

<a id="sym-333572"></a>

## UToolsetRegistry::RegisterToolsetClass

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/UToolsetRegistry.cpp, строка 22 · function

```
void UToolsetRegistry::RegisterToolsetClass(TSubclassOf<UToolsetDefinition> InToolsetClass)
```

AST · строки 22–61

```
24 Если (!InToolsetClass)
26   Вызывает UE_LOGF(LogToolsetRegistry, Error, "Cannot register null toolset class")
27   Завершает вызов без значения
30 Если (auto ToolsetRegistrySubsystem = UToolsetRegistrySubsystem::Get(TEXT("IsToolsetClassRegistered")); ToolsetRegistrySubsystem.HasValue())
34   Объявляет — using UE::ToolsetRegistry::FFunctionLibraryToolset;
35   Объявляет — TSharedPtr<FFunctionLibraryToolset> Toolset = MakeShared<FFunctionLibraryToolset>(InToolsetClass);
38   Объявляет — FString ToolsetName = FFunctionLibraryToolset::GetToolsetClassName(InToolsetClass);
39   Если (!Toolset->HasValidTools())
41     Вызывает UE_LOGF(LogToolsetRegistry, Warning, "Unable to register Toolset %ls: invalid tool list", *ToolsetName)
43     Завершает вызов без значения
46   Если (ToolsetRegistrySubsystem.GetValue()->ToolsetRegistry.RegisterToolset(Toolset))
48     Вызывает UE_LOGF(LogToolsetRegistry, Display, "Registering Toolset %ls", *ToolsetName)
51   Иначе
53     Вызывает UE_LOGF(LogToolsetRegistry, Warning, "Unable to register Toolset %ls", *ToolsetName)
57 Иначе
59   Вызывает UE_LOGF(LogToolsetRegistry, Error, "AIToolsetRegistrySubsystem unavailable")
```

<a id="sym-333573"></a>

## UToolsetRegistry::UnregisterToolsetClass

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/UToolsetRegistry.cpp, строка 63 · function

```
void UToolsetRegistry::UnregisterToolsetClass(TSubclassOf<UToolsetDefinition> InToolsetClass)
```

AST · строки 63–89

```
65 Если (!UObjectInitialized())
67   Завершает вызов без значения
70 Если (!InToolsetClass)
72   Вызывает UE_LOGF(LogToolsetRegistry, Warning, "Attempting to unregister null toolset class")
73   Завершает вызов без значения
76 Если (auto ToolsetRegistrySubsystem = UToolsetRegistrySubsystem::Get(); ToolsetRegistrySubsystem.HasValue())
79   Объявляет — FString ToolsetName = UE::ToolsetRegistry::FFunctionLibraryToolset::GetToolsetClassName(InToolsetClass);
81   Объявляет — TSharedPtr<UE::ToolsetRegistry::FToolset> Handler = ToolsetRegistrySubsystem.GetValue()->ToolsetRegistry.Find(ToolsetName);
83   Если (Handler)
85     Вызывает UE_LOGF(LogToolsetRegistry, Display, "Unregistering Toolset %ls", *ToolsetName)
86     Вызывает ToolsetRegistrySubsystem.GetValue()->ToolsetRegistry.UnregisterToolset(Handler)
```

<a id="sym-333574"></a>

## UToolsetRegistry::IsToolsetClassRegistered

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/UToolsetRegistry.cpp, строка 91 · function

```
bool UToolsetRegistry::IsToolsetClassRegistered(TSubclassOf<UToolsetDefinition> InToolsetClass)
```

AST · строки 91–106

```
93 Если (!InToolsetClass)
95   Возвращает false
98 Если (auto ToolsetRegistrySubsystem = UToolsetRegistrySubsystem::Get(TEXT("IsToolsetClassRegistered")); ToolsetRegistrySubsystem.HasValue())
101   Объявляет — FString ToolsetName = UE::ToolsetRegistry::FFunctionLibraryToolset::GetToolsetClassName(InToolsetClass);
103   Возвращает ToolsetRegistrySubsystem.GetValue()->ToolsetRegistry.Find(ToolsetName) != nullptr
105 Возвращает false
```

<a id="sym-333575"></a>

## UToolsetRegistry::IsToolsetRegistered

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/UToolsetRegistry.cpp, строка 108 · function

```
bool UToolsetRegistry::IsToolsetRegistered(const FString & InToolsetName)
```

AST · строки 108–116

```
110 Если (auto ToolsetRegistrySubsystem = UToolsetRegistrySubsystem::Get(TEXT("IsToolsetClassRegistered")); ToolsetRegistrySubsystem.HasValue())
113   Возвращает ToolsetRegistrySubsystem.GetValue()->ToolsetRegistry.Find(InToolsetName) != nullptr
115 Возвращает false
```

<a id="sym-333576"></a>

## UToolsetRegistry::ExecuteTool

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/UToolsetRegistry.cpp, строка 118 · function

```
UToolCallAsyncResultString * UToolsetRegistry::ExecuteTool(const FString & ToolsetName,const FString & ToolName,const FString & JsonInput)
```

AST · строки 118–148

```
121 Объявляет — TStrongObjectPtr<UToolCallAsyncResultString> AsyncResult = TStrongObjectPtr(NewObject<UToolCallAsyncResultString>());
124 Объявляет — auto ToolsetRegistrySubsystem = UToolsetRegistrySubsystem::Get(TEXT("ExecuteTool"));
125 Если (ToolsetRegistrySubsystem.HasError())
127   Вызывает AsyncResult->SetError(ToolsetRegistrySubsystem.StealError())
128   Возвращает AsyncResult.Get()
130 Вызывает check(ToolsetRegistrySubsystem.HasValue())
131 Объявляет — UE::ToolsetRegistry::FToolDescriptor ToolDescriptor;
132 Записывает в ToolDescriptor.ToolsetName значение ToolsetName
133 Записывает в ToolDescriptor.ToolName значение ToolName
134 Объявляет — auto& ToolsetRegistry = ToolsetRegistrySubsystem.GetValue()->ToolsetRegistry;
135 Вызывает ToolsetRegistry.ExecuteTool(ToolDescriptor, JsonInput).Next( [AsyncResult](TValueOrError<FString, FString>&& ToolResult) -> void { if (ToolResult.HasError()) { AsyncResult->SetError(ToolResult.StealError()); } else { AsyncResult->SetValue(ToolResult.StealValue()); } })
147 Возвращает AsyncResult.Get()
```

<a id="sym-333577"></a>

## UToolsetRegistry::ExecuteTool::__anon49b4b8bc0102

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/UToolsetRegistry.cpp, строка 137 · function

```
void UToolsetRegistry::ExecuteTool::__anon49b4b8bc0102(TValueOrError<FString, FString>&& ToolResult)
```

Лямбда AST · строки 137–146

```
136 Захват лямбды — [AsyncResult]
138 Если (ToolResult.HasError())
140   Вызывает AsyncResult->SetError(ToolResult.StealError())
142 Иначе
144   Вызывает AsyncResult->SetValue(ToolResult.StealValue())
```

<a id="sym-333578"></a>

## UToolsetRegistry::GetToolsetJsonSchema

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/UToolsetRegistry.cpp, строка 150 · function

```
FString UToolsetRegistry::GetToolsetJsonSchema(TSubclassOf<UToolsetDefinition> InToolsetClass)
```

AST · строки 150–161

```
152 Если (!InToolsetClass)
154   Вызывает UE_LOGF(LogToolsetRegistry, Warning, "Attempting to get schema of null toolset class")
155   Возвращает FString()
158 Объявляет — TUniquePtr<UE::ToolsetRegistry::FFunctionLibraryToolset> Toolset = MakeUnique<UE::ToolsetRegistry::FFunctionLibraryToolset>(InToolsetClass);
160 Возвращает Toolset ? Toolset->GetJsonSchema() : FString()
```

<a id="sym-333579"></a>

## UToolsetRegistry::GetAllToolsetJsonSchemas

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/UToolsetRegistry.cpp, строка 163 · function

```
FString UToolsetRegistry::GetAllToolsetJsonSchemas()
```

AST · строки 163–172

```
165 Объявляет — auto ToolsetRegistrySubsystem = UToolsetRegistrySubsystem::Get(TEXT("GetAllToolsetJsonSchemas"));
166 Объявляет — FString SchemaString;
167 Если (ToolsetRegistrySubsystem.HasValue())
169   Записывает в SchemaString значение ToolsetRegistrySubsystem.GetValue()->ToolsetRegistry.GetToolsetJsonSchemas()
171 Возвращает SchemaString
```

<a id="sym-333580"></a>

## UE::ToolsetRegistry::Internal::TValueOrErrorFutureBase::Make

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ValueOrErrorFuture.h, строка 24 · function

```
FFuture UE::ToolsetRegistry::Internal::TValueOrErrorFutureBase::Make(FValueOrError && ValueOrError)
```

AST · строки 24–27

```
26 Возвращает MakeFulfilledPromise<FValueOrError>(MoveTemp(ValueOrError)).GetFuture()
```

<a id="sym-333581"></a>

## UE::ToolsetRegistry::Internal::TValueOrErrorFutureBase::MakeValue

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ValueOrErrorFuture.h, строка 29 · function

```
FFuture UE::ToolsetRegistry::Internal::TValueOrErrorFutureBase::MakeValue(ValueT && Value)
```

AST · строки 29–32

```
31 Возвращает Make(::MakeValue(MoveTemp(Value)))
```

<a id="sym-333582"></a>

## UE::ToolsetRegistry::Internal::TValueOrErrorFutureBase::MakeError

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/ToolsetRegistry/ValueOrErrorFuture.h, строка 34 · function

```
FFuture UE::ToolsetRegistry::Internal::TValueOrErrorFutureBase::MakeError(FString && Error)
```

AST · строки 34–37

```
36 Возвращает Make(::MakeError(MoveTemp(Error)))
```

<a id="sym-333583"></a>

## FAgentSkillDetails::GENERATED_USTRUCT_BODY

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/AgentSkill.h, строка 20 · prototype

```
FAgentSkillDetails::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-333584"></a>

## UAgentSkill::GetDetails

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/AgentSkill.h, строка 39 · prototype

```
UE_API FAgentSkillDetails UAgentSkill::GetDetails() const
```

[Разбор связанной реализации](symbols-0334.md#sym-333224)

Комментарий исходника

```
Returns detailed information about how to use this skill.
```

<a id="sym-333585"></a>

## UAgentSkill::GeneratePrompt

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/AgentSkill.h, строка 44 · prototype

```
FString UAgentSkill::GeneratePrompt(const FString & InitialInstructions) const
```

Явное объявление · строки 44–44

```
44 Событие UAgentSkill::GeneratePrompt допускает переопределение в Blueprint. Нативная точка реализации — GeneratePrompt_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0334.md#sym-333586)

<a id="sym-333586"></a>

## UAgentSkill::GeneratePrompt_Implementation

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/AgentSkill.h, строка 45 · function

```
FString UAgentSkill::GeneratePrompt_Implementation(const FString & InitialInstructions) const
```

AST · строки 45–48

```
47 Возвращает InitialInstructions
```

<a id="sym-333587"></a>

## UAgentSkillToolset::ListSkills

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/AgentSkill.h, строка 70 · prototype

```
TMap<FString,FString> UAgentSkillToolset::ListSkills()
```

[Разбор связанной реализации](symbols-0334.md#sym-333225)

Комментарий исходника

```
Gets a summary of all AgentSkills in the project.
@return A dictionary where the key is the Skill path and the value is a description.
```

<a id="sym-333588"></a>

## UAgentSkillToolset::GetSkills

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/AgentSkill.h, строка 78 · prototype

```
TMap<FString,FAgentSkillDetails> UAgentSkillToolset::GetSkills(const TArray<FString> & SkillPaths)
```

[Разбор связанной реализации](symbols-0334.md#sym-333226)

Комментарий исходника

```
Returns detailed information about a specific set of AgentSkills.
@param SkillPaths A list of paths to the AgentSkills to retrieve.
@return A dictionary where the key is the Skill path and the value is detailed info.
```

<a id="sym-333589"></a>

## UAgentSkillToolset::CreateSkill

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/AgentSkill.h, строка 90 · prototype

```
FString UAgentSkillToolset::CreateSkill(const FString & FolderPath,const FString & AssetName,const FString & Description,const FAgentSkillDetails & Details)
```

[Разбор связанной реализации](symbols-0334.md#sym-333227)

Комментарий исходника

```
Creates a new AgentSkill.
This should ONLY be called after getting explicit direction or permission from the user.
@param FolderPath The folder in which to create the skill. i.e. /Game/Skills/.
@param AssetName The name of the skill to create i.e. MySkill.
@param Description The brief description of the skill.
@param Details Detailed information about how to use the skill.
@return The path for the created Skill class. Empty if unsuccessful.
```

<a id="sym-333590"></a>

## UAgentSkillToolset::UpdateSkill

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/AgentSkill.h, строка 102 · prototype

```
bool UAgentSkillToolset::UpdateSkill(const FString & SkillPath,const FString & Description,const FAgentSkillDetails & Details)
```

[Разбор связанной реализации](symbols-0334.md#sym-333228)

Комментарий исходника

```
Updates an existing AgentSkill.
This should ONLY be called after getting explicit direction or permission from the user.
@param SkillPath The full path to the skill to modify i.e. /Game/Skills/MySkill.MySkill_C.
@param Description The brief description of the skill.
@param Details Detailed information about how to use the skill.
@return True if the skill was updated.
```

<a id="sym-333591"></a>

## UE::ToolsetRegistry::FDelegateHandleRaiiBase::~FDelegateHandleRaiiBase

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/DelegateHandle.h, строка 14 · function

```
UE::ToolsetRegistry::FDelegateHandleRaiiBase::~FDelegateHandleRaiiBase()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 14–14

```
14 Вызывает Reset()
```

<a id="sym-333592"></a>

## UE::ToolsetRegistry::FDelegateHandleRaiiBase::FDelegateHandleRaiiBase

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/DelegateHandle.h, строка 16 · prototype

```
UE::ToolsetRegistry::FDelegateHandleRaiiBase::FDelegateHandleRaiiBase(const FDelegateHandleRaiiBase &)
```

Явное объявление · строки 16–16

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-333593"></a>

## UE::ToolsetRegistry::FDelegateHandleRaiiBase::operator =

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/DelegateHandle.h, строка 17 · prototype

```
FDelegateHandleRaiiBase & UE::ToolsetRegistry::FDelegateHandleRaiiBase::operator =(const FDelegateHandleRaiiBase &)
```

Явное объявление · строки 17–17

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-333594"></a>

## UE::ToolsetRegistry::FDelegateHandleRaiiBase::Reset

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/DelegateHandle.h, строка 20 · function

```
void UE::ToolsetRegistry::FDelegateHandleRaiiBase::Reset()
```

Передаёт управление DelegateHandle.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 20–20

```
20 Вызывает DelegateHandle.Reset()
```

<a id="sym-333595"></a>

## UE::ToolsetRegistry::FDelegateHandleRaiiBase::Get

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/DelegateHandle.h, строка 23 · function

```
const FDelegateHandle & UE::ToolsetRegistry::FDelegateHandleRaiiBase::Get() const
```

Границы Ctags · строки 23–23

```
23 Возвращает DelegateHandle
```

<a id="sym-333596"></a>

## UE::ToolsetRegistry::FDelegateHandleRaiiBase::FDelegateHandleRaiiBase

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/DelegateHandle.h, строка 26 · function

```
UE::ToolsetRegistry::FDelegateHandleRaiiBase::FDelegateHandleRaiiBase(FDelegateHandle && Handle)
```

AST · строки 26–26

```
26 Инициализирует — : DelegateHandle(MoveTemp(Handle))
26 Пустое тело функции.
```

<a id="sym-333597"></a>

## UE::ToolsetRegistry::TDelegateHandleRaii::TDelegateHandleRaii

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/DelegateHandle.h, строка 38 · function

```
UE::ToolsetRegistry::TDelegateHandleRaii::TDelegateHandleRaii(DelegateRegistrationT & Registration,FDelegateHandle && Handle)
```

AST · строки 38–42

```
38 Инициализирует — : FDelegateHandleRaiiBase(MoveTemp(Handle)), DelegateRegistration(Registration)
41 Пустое тело функции.
```

<a id="sym-333598"></a>

## UE::ToolsetRegistry::TDelegateHandleRaii::~TDelegateHandleRaii

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/DelegateHandle.h, строка 45 · function

```
UE::ToolsetRegistry::TDelegateHandleRaii::~TDelegateHandleRaii()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 45–45

```
45 Вызывает Reset()
```

<a id="sym-333599"></a>

## UE::ToolsetRegistry::TDelegateHandleRaii::Reset

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/DelegateHandle.h, строка 48 · function

```
void UE::ToolsetRegistry::TDelegateHandleRaii::Reset()
```

AST · строки 48–56

```
50 Объявляет — const auto& Handle = Get();
51 Если (Handle.IsValid())
53   Вызывает DelegateRegistration.Remove(Handle)
54   Вызывает FDelegateHandleRaiiBase::Reset()
```

<a id="sym-333600"></a>

## UE::ToolsetRegistry::FDelegateHandleRaii::IsValid

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/DelegateHandle.h, строка 68 · function

```
bool UE::ToolsetRegistry::FDelegateHandleRaii::IsValid() const
```

AST · строки 68–71

```
70 Возвращает TUniquePtr::IsValid() && Get()->Get().IsValid()
```

<a id="sym-333601"></a>

## UE::ToolsetRegistry::FDelegateHandleRaii::Create

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/DelegateHandle.h, строка 81 · function

```
FDelegateHandleRaii UE::ToolsetRegistry::FDelegateHandleRaii::Create(DelegateRegistrationT & Registration,FDelegateHandle && Handle)
```

AST · строки 81–86

```
84 Возвращает MakeUnique<TDelegateHandleRaii<DelegateRegistrationT>>( Registration, MoveTemp(Handle))
```

<a id="sym-333602"></a>

## UE::ToolsetRegistry::FJsonValueOrError::ToJsonObject

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/JsonValueOrError.h, строка 49 · prototype

```
UE_API TSharedRef<FJsonObject> UE::ToolsetRegistry::FJsonValueOrError::ToJsonObject(const FJsonValueOrErrorSchemaDescriptor & Descriptor=DefaultDescriptor) const
```

[Разбор связанной реализации](symbols-0334.md#sym-333295)

Комментарий исходника

```
Convert to a value / error JSON object.

@param Descriptor Describes how to map value and error fields to the returned object.

@returns JSON object that contains the value or error.
```

<a id="sym-333603"></a>

## UE::ToolsetRegistry::FJsonValueOrError::ToJsonString

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/JsonValueOrError.h, строка 57 · prototype

```
UE_API FString UE::ToolsetRegistry::FJsonValueOrError::ToJsonString(const FJsonValueOrErrorSchemaDescriptor & Descriptor=DefaultDescriptor) const
```

[Разбор связанной реализации](symbols-0334.md#sym-333296)

Комментарий исходника

```
Convert to a JSON string.

@param Descriptor Describes how to map value and error fields to the returned object.

@returns JSON string that contains the value or error.
```

<a id="sym-333604"></a>

## UE::ToolsetRegistry::FJsonValueOrError::GetJsonSchema

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/JsonValueOrError.h, строка 71 · prototype

```
UE_API TSharedRef<FJsonObject> UE::ToolsetRegistry::FJsonValueOrError::GetJsonSchema(TSharedPtr<FJsonObject> ValueSchema,const FJsonValueOrErrorSchemaDescriptor & Descriptor=DefaultDescriptor)
```

[Разбор связанной реализации](symbols-0334.md#sym-333297)

Комментарий исходника

```
Convert JSON schema for a JSON value / object into one that is wrapped
by an object of this type (i.e a value or error).

@param ValueSchema Schema of the value stored by an instance of this object.
@param Descriptor Describes how to map value and error fields to the returned object.

@returns JSON schema for a FJsonValueOrError that has ValueSchema as the value type.
```

<a id="sym-333605"></a>

## UE::ToolsetRegistry::FJsonValueOrError::FromJsonStringOrError

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/JsonValueOrError.h, строка 82 · prototype

```
UE_API FJsonValueOrError UE::ToolsetRegistry::FJsonValueOrError::FromJsonStringOrError(const TValueOrError<FString,FString> & JsonStringOrError)
```

[Разбор связанной реализации](symbols-0334.md#sym-333298)

Комментарий исходника

```
Construct from JSON string or error. If a JSON string cannot be parsed this returns
an error.

@param JsonStringOrError JSON string or error to convert to an instance of this object.

@returns Instance of FJsonValueOrError that contains either the JSON value or error
from JsonStringOrError.
```

<a id="sym-333606"></a>

## UE::ToolsetRegistry::FGlobalSandbox::IsActive

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/SandboxLibrary.h, строка 17 · prototype

```
UE_API bool UE::ToolsetRegistry::FGlobalSandbox::IsActive()
```

[Разбор связанной реализации](symbols-0334.md#sym-333406)

Комментарий исходника

```
Returns whether a sandbox is currently active.
```

<a id="sym-333607"></a>

## UE::ToolsetRegistry::FGlobalSandbox::GetActiveName

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/SandboxLibrary.h, строка 20 · prototype

```
UE_API FString UE::ToolsetRegistry::FGlobalSandbox::GetActiveName()
```

[Разбор связанной реализации](symbols-0334.md#sym-333407)

Комментарий исходника

```
Returns the name of the active sandbox, or an empty string if none is active.
```

<a id="sym-333608"></a>

## UE::ToolsetRegistry::FGlobalSandbox::Enter

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/SandboxLibrary.h, строка 32 · prototype

```
UE_API bool UE::ToolsetRegistry::FGlobalSandbox::Enter(const FString & Name,const FString & Description)
```

[Разбор связанной реализации](symbols-0334.md#sym-333408)

Комментарий исходника

```
Creates a new sandbox or resumes an existing one by name.
If a different sandbox is already active, it is left before entering the new one.

@param Name        The name of the sandbox to enter or create.
@param Description Used only when creating a new sandbox; ignored if a sandbox
                   with the given name already exists.
@return True if the named sandbox is now active; false if leaving the current
        sandbox or entering the requested sandbox failed.
```

<a id="sym-333609"></a>

## UE::ToolsetRegistry::FGlobalSandbox::Leave

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/SandboxLibrary.h, строка 39 · prototype

```
UE_API bool UE::ToolsetRegistry::FGlobalSandbox::Leave()
```

[Разбор связанной реализации](symbols-0334.md#sym-333409)

Комментарий исходника

```
Leaves the active sandbox without deleting it. The sandbox's files are preserved.

@return True if no sandbox is active after the call.
```

<a id="sym-333610"></a>

## UE::ToolsetRegistry::FGlobalSandbox::GetChanges

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/SandboxLibrary.h, строка 45 · prototype

```
UE_API TArray<UE::FileSandboxCore::FSandboxedFileChangeInfo> UE::ToolsetRegistry::FGlobalSandbox::GetChanges()
```

[Разбор связанной реализации](symbols-0334.md#sym-333410)

Комментарий исходника

```
Returns the list of files changed in the active sandbox.
Returns an empty array if no sandbox is active.
```

<a id="sym-333611"></a>

## UE::ToolsetRegistry::FGlobalSandbox::Persist

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/SandboxLibrary.h, строка 53 · prototype

```
UE_API bool UE::ToolsetRegistry::FGlobalSandbox::Persist(const TArray<FString> & Files)
```

[Разбор связанной реализации](symbols-0334.md#sym-333412)

Комментарий исходника

```
Persists sandbox changes to the real filesystem.

@param Files Files to persist. If empty, all changes are persisted.
@return True on success.
```

<a id="sym-333612"></a>

## UE::ToolsetRegistry::FGlobalSandbox::Discard

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/SandboxLibrary.h, строка 61 · prototype

```
UE_API bool UE::ToolsetRegistry::FGlobalSandbox::Discard()
```

[Разбор связанной реализации](symbols-0334.md#sym-333413)

Комментарий исходника

```
Discards all changes in the active sandbox.
The sandbox remains active after the call; call Leave() to exit it.

@return True on success.
```

<a id="sym-333613"></a>

## UE::ToolsetRegistry::FGlobalSandbox::DiscardFiles

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/SandboxLibrary.h, строка 73 · prototype

```
UE_API bool UE::ToolsetRegistry::FGlobalSandbox::DiscardFiles(const TArray<FString> & Files)
```

[Разбор связанной реализации](symbols-0334.md#sym-333414)

Комментарий исходника

```
Discards only the specified files in the active sandbox.
To discard all changes, call Discard() instead.

@param Files The files to discard. Must be non-empty; passing an empty list
             is treated as a caller error and returns false to avoid silently
             discarding all sandbox changes.
@return True if the files were reverted; false if no sandbox is active or
        Files is empty.
```

<a id="sym-333614"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/ToolCallAsyncResult.h, строка 24 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FToolCallAsyncResultCompleted,UToolCallAsyncResult *,Result)
```

Явное объявление · строки 24–24

```
Объявляет многоадресный делегат. Аргументы объявления — (FToolCallAsyncResultCompleted,UToolCallAsyncResult *,Result). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-333615"></a>

## UToolCallAsyncResult::GetValueAsJsonString

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/ToolCallAsyncResult.h, строка 71 · prototype

```
UE_API FString UToolCallAsyncResult::GetValueAsJsonString() const
```

[Разбор связанной реализации](symbols-0334.md#sym-333416)

Комментарий исходника

```
Get the JSON representation of the Value. If the associated tool call is not complete or an
error occurred, this returns an empty string.
```

<a id="sym-333616"></a>

## UToolCallAsyncResult::GetValueAsJson

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/ToolCallAsyncResult.h, строка 75 · prototype

```
UE_API TSharedPtr<FJsonValue> UToolCallAsyncResult::GetValueAsJson() const
```

[Разбор связанной реализации](symbols-0334.md#sym-333415)

Комментарий исходника

```
Get the JSON representation of the Value. If the associated tool call is not complete or an
error occurred, this returns an empty (null) shared pointer.
```

<a id="sym-333617"></a>

## UToolCallAsyncResult::SetError

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/ToolCallAsyncResult.h, строка 84 · prototype

```
UE_API bool UToolCallAsyncResult::SetError(const FString & InError)
```

[Разбор связанной реализации](symbols-0334.md#sym-333417)

Комментарий исходника

```
Complete this result with an error and notify listeners of OnCompleted.

@returns true the result was completed with the error, false otherwise.

@note This is thread safe, the Error property will always be updated and OnCompleted
will be signaled on the main thread.
```

<a id="sym-333618"></a>

## UToolCallAsyncResult::BroadcastOnCompletedIfComplete

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/ToolCallAsyncResult.h, строка 98 · prototype

```
UE_API bool UToolCallAsyncResult::BroadcastOnCompletedIfComplete()
```

[Разбор связанной реализации](symbols-0334.md#sym-333419)

Комментарий исходника

```
Broadcast to subscribers of the OnCompleted delegate if the result is already complete.

This *must* be called after subscribing to OnCompleted to ensure an event receives a
notification when the result is already complete.

@returns true if the result was complete, false otherwise.

@note This is thread safe, OnCompleted will always be signaled on the main thread.

@remark Ideally we would override subscription methods for the OnCompleted delegate
and notify subscribers there but unfortunately that isn't possible.
```

<a id="sym-333619"></a>

## UToolCallAsyncResult::MaybeBroadcastCompletion

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/ToolCallAsyncResult.h, строка 108 · prototype

```
UE_API bool UToolCallAsyncResult::MaybeBroadcastCompletion(TFunction<void ()> && SetFinalState)
```

[Разбор связанной реализации](symbols-0334.md#sym-333421)

Комментарий исходника

```
Broadcast that the result is complete if it hasn't already been completed.

@returns true if the broadcast was executed or scheduled, false otherwise.

@note To make this thread safe, if this isn't called on the main thread, SetFinalState
will not be called until the next main thread update so be careful that SetFinalState does
not reference any data on the stack.
```

<a id="sym-333620"></a>

## UToolCallAsyncResult::MaybeBroadcastSuccessfulCompletion

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/ToolCallAsyncResult.h, строка 116 · function

```
bool UToolCallAsyncResult::MaybeBroadcastSuccessfulCompletion(ValueT && InValue,ValueT & ValueToSet)
```

AST · строки 116–123

```
118 Возвращает MaybeBroadcastCompletion( [InValue = MoveTemp(InValue), &ValueToSet]() mutable -> void { ValueToSet = MoveTemp(InValue); })
```

<a id="sym-333621"></a>

## UToolCallAsyncResult::MaybeBroadcastSuccessfulCompletion::__anonc50367a40102

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/ToolCallAsyncResult.h, строка 120 · function

```
UToolCallAsyncResult::MaybeBroadcastSuccessfulCompletion::__anonc50367a40102()
```

Лямбда AST · строки 120–122

```
119 Захват лямбды — [InValue = MoveTemp(InValue), &ValueToSet]
121 Записывает в ValueToSet значение MoveTemp(InValue)
```

<a id="sym-333622"></a>

## UToolCallAsyncResult::MaybeBroadcastSuccessfulCompletion

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/ToolCallAsyncResult.h, строка 128 · function

```
bool UToolCallAsyncResult::MaybeBroadcastSuccessfulCompletion()
```

AST · строки 128–131

```
130 Возвращает MaybeBroadcastCompletion([]() -> void {})
```

<a id="sym-333623"></a>

## UToolCallAsyncResult::MaybeBroadcastSuccessfulCompletion::__anonc50367a40202

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/ToolCallAsyncResult.h, строка 130 · function

```
void UToolCallAsyncResult::MaybeBroadcastSuccessfulCompletion::__anonc50367a40202()
```

Лямбда AST · строки 130–130

```
130 Захват лямбды — []
130 Пустое тело функции.
```

<a id="sym-333624"></a>

## UToolCallAsyncResult::SetIsComplete

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/ToolCallAsyncResult.h, строка 135 · prototype

```
void UToolCallAsyncResult::SetIsComplete()
```

[Разбор связанной реализации](symbols-0334.md#sym-333423)

Комментарий исходника

```
Thread safe access of bIsComplete.
```

<a id="sym-333625"></a>

## UToolCallAsyncResult::GetIsComplete

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/ToolCallAsyncResult.h, строка 136 · prototype

```
bool UToolCallAsyncResult::GetIsComplete() const
```

[Разбор связанной реализации](symbols-0334.md#sym-333424)

<a id="sym-333626"></a>

## UToolCallAsyncResult::BroadcastOnCompleted

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/ToolCallAsyncResult.h, строка 139 · prototype

```
void UToolCallAsyncResult::BroadcastOnCompleted()
```

[Разбор связанной реализации](symbols-0334.md#sym-333425)

Комментарий исходника

```
Broadcast OnCompleted and clear all listeners from the delegate.
```

<a id="sym-333627"></a>

## UToolCallAsyncResult::GetValueJsonSchema

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/ToolCallAsyncResult.h, строка 147 · prototype

```
TSharedRef<FJsonObject> UToolCallAsyncResult::GetValueJsonSchema(TSubclassOf<UToolCallAsyncResult> Class)
```

[Разбор связанной реализации](symbols-0334.md#sym-333426)

Комментарий исходника

```
Get the JSON schema for an async result class' value.
```

<a id="sym-333628"></a>

## UToolCallAsyncResult::MatchesProperty

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/ToolCallAsyncResult.h, строка 152 · prototype

```
UClass * UToolCallAsyncResult::MatchesProperty(TNotNull<const FProperty * > Property)
```

[Разбор связанной реализации](symbols-0334.md#sym-333427)

Комментарий исходника

```
Check whether a property references an async result class.
Returns the async result UClass if the property is an FObjectProperty whose class
derives from UToolCallAsyncResult, nullptr otherwise.
```

<a id="sym-333629"></a>

## UToolCallAsyncResultFutureHandler::~UToolCallAsyncResultFutureHandler

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/ToolCallAsyncResultFutureHandler.h, строка 29 · prototype

```
UE_API UToolCallAsyncResultFutureHandler::~UToolCallAsyncResultFutureHandler()
```

[Разбор связанной реализации](symbols-0334.md#sym-333428)

<a id="sym-333630"></a>

## UToolCallAsyncResultFutureHandler::GetValueAsJson

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/ToolCallAsyncResultFutureHandler.h, строка 33 · prototype

```
UE_API TFuture<UE::ToolsetRegistry::FJsonValueOrError> UToolCallAsyncResultFutureHandler::GetValueAsJson()
```

[Разбор связанной реализации](symbols-0334.md#sym-333429)

Комментарий исходника

```
Resolves with the JSON result of UToolCallAsyncResult object passed to Create().
NOTE: The future can only be retrieved once.
```

<a id="sym-333631"></a>

## UToolCallAsyncResultFutureHandler::Unsubscribe

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/ToolCallAsyncResultFutureHandler.h, строка 36 · prototype

```
UE_API void UToolCallAsyncResultFutureHandler::Unsubscribe()
```

[Разбор связанной реализации](symbols-0334.md#sym-333432)

Комментарий исходника

```
Unsubscribe from the result and cancel the pending future returned from GetValueAsJson().
```

<a id="sym-333632"></a>

## UToolCallAsyncResultFutureHandler::OnCompleted

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/ToolCallAsyncResultFutureHandler.h, строка 41 · prototype

```
void UToolCallAsyncResultFutureHandler::OnCompleted(UToolCallAsyncResult * Result)
```

[Разбор связанной реализации](symbols-0334.md#sym-333434)

Комментарий исходника

```
Handles a result completion.
```

<a id="sym-333633"></a>

## UToolCallAsyncResultFutureHandler::Subscribe

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/ToolCallAsyncResultFutureHandler.h, строка 44 · prototype

```
void UToolCallAsyncResultFutureHandler::Subscribe(UToolCallAsyncResult * Result)
```

[Разбор связанной реализации](symbols-0334.md#sym-333431)

Комментарий исходника

```
Subscribes to result completion.
```

<a id="sym-333634"></a>

## UToolCallAsyncResultFutureHandler::Unsubscribe

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/ToolCallAsyncResultFutureHandler.h, строка 47 · prototype

```
void UToolCallAsyncResultFutureHandler::Unsubscribe(bool bIsDestructing)
```

[Разбор связанной реализации](symbols-0334.md#sym-333433)

Комментарий исходника

```
Unsubscribe, optionally without touching the Result as it may already be garbage collected.
```

<a id="sym-333635"></a>

## UToolCallAsyncResultFutureHandler::Create

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/ToolCallAsyncResultFutureHandler.h, строка 58 · prototype

```
UE_API TStrongObjectPtr<UToolCallAsyncResultFutureHandler> UToolCallAsyncResultFutureHandler::Create(TObjectPtr<UToolCallAsyncResult> Result)
```

[Разбор связанной реализации](symbols-0334.md#sym-333435)

Комментарий исходника

```
Create a handler and bind the OnCompleted method to the specified result instance's
OnCompleted delegate.
```

<a id="sym-333636"></a>

## UToolCallAsyncResultImage::SetValue

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/ToolCallAsyncResultImage.h, строка 19 · function

```
bool UToolCallAsyncResultImage::SetValue(const FToolsetImage & InValue)
```

AST · строки 19–22

```
21 Возвращает MaybeBroadcastSuccessfulCompletion(FToolsetImage(InValue), Value)
```

<a id="sym-333637"></a>

## UToolCallAsyncResultString::SetValue

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/ToolCallAsyncResultString.h, строка 20 · function

```
bool UToolCallAsyncResultString::SetValue(const FString & InValue)
```

AST · строки 20–23

```
22 Возвращает MaybeBroadcastSuccessfulCompletion(FString(InValue), Value)
```

<a id="sym-333638"></a>

## UToolCallAsyncResultVoid::SetCompleted

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/ToolCallAsyncResultVoid.h, строка 25 · function

```
bool UToolCallAsyncResultVoid::SetCompleted()
```

Возвращает результат MaybeBroadcastSuccessfulCompletion без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает MaybeBroadcastSuccessfulCompletion()
```

<a id="sym-333639"></a>

## UToolCallAsyncResultVoid::GetValueAsJson

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/ToolCallAsyncResultVoid.h, строка 30 · prototype

```
UE_API TSharedPtr<FJsonValue> UToolCallAsyncResultVoid::GetValueAsJson() const
```

[Разбор связанной реализации](symbols-0334.md#sym-333436)

<a id="sym-333640"></a>

## UToolCallAsyncResultVoid::GetValueJsonSchema

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/ToolCallAsyncResultVoid.h, строка 34 · prototype

```
TSharedRef<FJsonObject> UToolCallAsyncResultVoid::GetValueJsonSchema()
```

[Разбор связанной реализации](symbols-0334.md#sym-333437)

Комментарий исходника

```
Get the JSON schema for this class's value.
```

<a id="sym-333641"></a>

## UE::ToolsetRegistry::FToolCallExceptionHandler::FToolCallExceptionHandler

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/ToolCallExceptionHandler.h, строка 21 · prototype

```
UE_API UE::ToolsetRegistry::FToolCallExceptionHandler::FToolCallExceptionHandler()
```

[Разбор связанной реализации](symbols-0334.md#sym-333438)

<a id="sym-333642"></a>

## UE::ToolsetRegistry::FToolCallExceptionHandler::~FToolCallExceptionHandler

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/ToolCallExceptionHandler.h, строка 22 · prototype

```
UE::ToolsetRegistry::FToolCallExceptionHandler::~FToolCallExceptionHandler()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-333643"></a>

## UE::ToolsetRegistry::FToolCallExceptionHandler::FToolCallExceptionHandler

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/ToolCallExceptionHandler.h, строка 25 · prototype

```
UE::ToolsetRegistry::FToolCallExceptionHandler::FToolCallExceptionHandler(const FToolCallExceptionHandler &)
```

Явное объявление · строки 25–25

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-333644"></a>

## UE::ToolsetRegistry::FToolCallExceptionHandler::operator =

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/ToolCallExceptionHandler.h, строка 26 · prototype

```
FToolCallExceptionHandler & UE::ToolsetRegistry::FToolCallExceptionHandler::operator =(const FToolCallExceptionHandler &)
```

Явное объявление · строки 26–26

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-333645"></a>

## UE::ToolsetRegistry::FToolCallExceptionHandler::FToolCallExceptionHandler

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/ToolCallExceptionHandler.h, строка 27 · prototype

```
UE::ToolsetRegistry::FToolCallExceptionHandler::FToolCallExceptionHandler(FToolCallExceptionHandler &&)
```

Явное объявление · строки 27–27

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-333646"></a>

## UE::ToolsetRegistry::FToolCallExceptionHandler::operator =

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/ToolCallExceptionHandler.h, строка 28 · prototype

```
FToolCallExceptionHandler & UE::ToolsetRegistry::FToolCallExceptionHandler::operator =(FToolCallExceptionHandler &&)
```

Явное объявление · строки 28–28

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-333647"></a>

## UE::ToolsetRegistry::FToolCallExceptionHandler::GetException

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/ToolCallExceptionHandler.h, строка 33 · function

```
FString UE::ToolsetRegistry::FToolCallExceptionHandler::GetException() const
```

AST · строки 33–36

```
35 Возвращает ScriptException
```

<a id="sym-333648"></a>

## UE::ToolsetRegistry::FToolCallExceptionHandler::CaptureErrorsIn

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/ToolCallExceptionHandler.h, строка 57 · prototype

```
UE_API void UE::ToolsetRegistry::FToolCallExceptionHandler::CaptureErrorsIn(TFunction<void ()> && Func)
```

[Разбор связанной реализации](symbols-0334.md#sym-333443)

Комментарий исходника

```
Call a function within a scope where it's possible to call
UKismetSystemLibrary::RaiseScriptError() without dynamically calling a UFunction.

When tools are executed via FBlueprintLibraryToolset, a stack frame is configured and
the appropriate method of a class derived from UToolsetDefinition is called.
In test cases it is convenient to be able to call a toolset method directly from C++
but this does not result in the configuration of a Blueprints stack frame (FFrame)
which results in UKismetSystemLibrary::RaiseScriptError() silently doing nothing.

This method calls the specified function within a scope that has a stack frame
constructed on the calling thread such that calls to
UKismetSystemLibrary::RaiseScriptError() within Func will notify this class of the
errors.

@warning This is intended to be only used for testing tools derived from
UToolsetDefinition.

@param Func Function to call within a test scope.
```

<a id="sym-333649"></a>

## UE::ToolsetRegistry::FToolCallExceptionHandler::OnScriptException

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/ToolCallExceptionHandler.h, строка 63 · prototype

```
void UE::ToolsetRegistry::FToolCallExceptionHandler::OnScriptException(const UObject * ActiveObject,const FFrame & StackFrame,const FBlueprintExceptionInfo & Info)
```

[Разбор связанной реализации](symbols-0334.md#sym-333439)

Комментарий исходника

```
Track script exceptions raised by UKismetSystemLibrary::RaiseScriptError or
FBlueprintCoreDelegates::ThrowScriptException via FBlueprintCoreDelegates::OnScriptException
and copy into local storage.
```

<a id="sym-333650"></a>

## UE::ToolsetRegistry::FToolCallExceptionHandler::GetBackupExceptionMessage

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/ToolCallExceptionHandler.h, строка 67 · prototype

```
FString UE::ToolsetRegistry::FToolCallExceptionHandler::GetBackupExceptionMessage(const FString & ExceptionTypeName,const FFrame & StackFrame)
```

[Разбор связанной реализации](symbols-0334.md#sym-333440)

Комментарий исходника

```
Build an exception message for the stack frame with the specified ExceptionTypeName.
```

<a id="sym-333651"></a>

## UE::ToolsetRegistry::FToolCallExceptionHandler::GetBlueprintExceptionMessage

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/ToolCallExceptionHandler.h, строка 70 · prototype

```
TOptional<FString> UE::ToolsetRegistry::FToolCallExceptionHandler::GetBlueprintExceptionMessage(const FBlueprintExceptionInfo & Info,const FFrame & StackFrame)
```

[Разбор связанной реализации](symbols-0334.md#sym-333441)

Комментарий исходника

```
Try to build an exception message from exception info and stack frame.
```

<a id="sym-333652"></a>

## UE::ToolsetRegistry::FToolCallExceptionHandler::AddToExceptionMessage

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/ToolCallExceptionHandler.h, строка 74 · prototype

```
void UE::ToolsetRegistry::FToolCallExceptionHandler::AddToExceptionMessage(const FString & NewMessage)
```

[Разбор связанной реализации](symbols-0334.md#sym-333442)

Комментарий исходника

```
Append an message to the current exception message.
```

<a id="sym-333653"></a>

## UE::ToolsetRegistry::FToolset::FToolset

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/Toolset.h, строка 19 · prototype

```
UE_API UE::ToolsetRegistry::FToolset::FToolset()
```

[Разбор связанной реализации](symbols-0334.md#sym-333451)

<a id="sym-333654"></a>

## UE::ToolsetRegistry::FToolset::~FToolset

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/Toolset.h, строка 20 · prototype

```
UE_API UE::ToolsetRegistry::FToolset::~FToolset()
```

[Разбор связанной реализации](symbols-0334.md#sym-333452)

<a id="sym-333655"></a>

## UE::ToolsetRegistry::FToolset::ExecuteTool

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/Toolset.h, строка 28 · prototype

```
UE_API TFuture<TValueOrError<FString,FString>> UE::ToolsetRegistry::FToolset::ExecuteTool(const FString & ToolName,const FString & JsonInput)
```

[Разбор связанной реализации](symbols-0334.md#sym-333453)

Комментарий исходника

```
Executes a tool with the given name and JSON input.

@param ToolName Name of the tool to execute.
@param JsonInput JSON argument(s) for the tool.

@returns A future with the JSON output or an error string if it failed.
```

<a id="sym-333656"></a>

## UE::ToolsetRegistry::FToolset::GetJsonSchema

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/Toolset.h, строка 33 · prototype

```
UE_API FString UE::ToolsetRegistry::FToolset::GetJsonSchema() const
```

[Разбор связанной реализации](symbols-0334.md#sym-333459)

Комментарий исходника

```
Get the JSON schema the enabled tools in this toolset.
Returns an empty string if the toolset is disabled or has no enabled tools.
```

<a id="sym-333657"></a>

## UE::ToolsetRegistry::FToolset::GetToolsetName

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/Toolset.h, строка 36 · prototype

```
FString UE::ToolsetRegistry::FToolset::GetToolsetName() const
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-333658"></a>

## UE::ToolsetRegistry::FToolset::GetToolsetVersion

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/Toolset.h, строка 39 · prototype

```
FString UE::ToolsetRegistry::FToolset::GetToolsetVersion() const
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-333659"></a>

## UE::ToolsetRegistry::FToolset::GetToolsetDescription

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/Toolset.h, строка 42 · prototype

```
FString UE::ToolsetRegistry::FToolset::GetToolsetDescription() const
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-333660"></a>

## UE::ToolsetRegistry::FToolset::GetToolsetClass

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/Toolset.h, строка 45 · function

```
UClass * UE::ToolsetRegistry::FToolset::GetToolsetClass() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 45–45

```
45 Возвращает nullptr
```

<a id="sym-333661"></a>

## UE::ToolsetRegistry::FToolset::IsEnabled

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/Toolset.h, строка 48 · prototype

```
UE_API bool UE::ToolsetRegistry::FToolset::IsEnabled() const
```

[Разбор связанной реализации](symbols-0334.md#sym-333454)

Комментарий исходника

```
Returns true if the toolset is enabled.
```

<a id="sym-333662"></a>

## UE::ToolsetRegistry::FToolset::SetEnabled

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/Toolset.h, строка 51 · prototype

```
UE_API void UE::ToolsetRegistry::FToolset::SetEnabled(bool bInEnabled)
```

[Разбор связанной реализации](symbols-0334.md#sym-333455)

Комментарий исходника

```
Enable or disable the toolset.
```

<a id="sym-333663"></a>

## UE::ToolsetRegistry::FToolset::SetNameFilters

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/Toolset.h, строка 59 · prototype

```
UE_API void UE::ToolsetRegistry::FToolset::SetNameFilters(const TArray<FString> & BlockPatterns,const TArray<FString> & AllowPatterns)
```

[Разбор связанной реализации](symbols-0334.md#sym-333456)

Комментарий исходника

```
Set the block and allow filter patterns. Patterns enclosed in forward slashes
(e.g., /^Fake.*/) are treated as regular expressions. All other patterns are matched
as case-insensitive substrings. Block always takes precedence over the allow-list.
Patterns that match the toolset name control whether the toolset itself is enabled.
Patterns that don't match the toolset name are applied as per-tool filters.
Passing empty arrays for both clears all filters.
```

<a id="sym-333664"></a>

## UE::ToolsetRegistry::FToolset::IsToolEnabled

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/Toolset.h, строка 64 · prototype

```
UE_API bool UE::ToolsetRegistry::FToolset::IsToolEnabled(const FString & FullToolName) const
```

[Разбор связанной реализации](symbols-0334.md#sym-333457)

Комментарий исходника

```
Returns true if the given tool passes the per-tool block/allow filters.
Tool name should be the fully-qualified tool name (e.g., "ToolsetName.ToolName").
```

<a id="sym-333665"></a>

## UE::ToolsetRegistry::FToolset::ListToolNames

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/Toolset.h, строка 68 · prototype

```
UE_API TArray<FString> UE::ToolsetRegistry::FToolset::ListToolNames() const
```

[Разбор связанной реализации](symbols-0334.md#sym-333458)

Комментарий исходника

```
Returns the full names of all tools in this toolset, ignoring per-tool filters
and the enabled state of the toolset.
```

<a id="sym-333666"></a>

## UE::ToolsetRegistry::FToolset::ExecuteToolInternal

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/Toolset.h, строка 72 · prototype

```
TFuture<TValueOrError<FString,FString>> UE::ToolsetRegistry::FToolset::ExecuteToolInternal(const FString & ToolName,const FString & JsonInput)
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-333667"></a>

## UE::ToolsetRegistry::FToolset::GetJsonSchemaInternal

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/Toolset.h, строка 76 · prototype

```
FString UE::ToolsetRegistry::FToolset::GetJsonSchemaInternal() const
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-333668"></a>

## UToolsetDefinition::GetToolsetVersion

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/ToolsetDefinition.h, строка 25 · function

```
FString UToolsetDefinition::GetToolsetVersion() const
```

AST · строки 25–28

```
27 Возвращает FString(TEXT("1.0"))
```

<a id="sym-333669"></a>

## UToolsetDefinition::IsFunctionAICallable

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/ToolsetDefinition.h, строка 32 · prototype

```
UE_API TValueOrError<bool,FString> UToolsetDefinition::IsFunctionAICallable(const TObjectPtr<const UFunction> & Function)
```

[Разбор связанной реализации](symbols-0334.md#sym-333460)

Комментарий исходника

```
Returns an Error if the function cannot be added to the tool and lacks the AIIgnore metadata.
Otherwise, returns a Value of whether or not the function can be added to the tool.
```

<a id="sym-333670"></a>

## FToolsetImage::SetFromBitmap

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/ToolsetImage.h, строка 28 · prototype

```
UE_API bool FToolsetImage::SetFromBitmap(const TArray<FColor> & Bitmap,FIntPoint Dimensions,ERGBFormat Format=ERGBFormat::BGRA)
```

[Разбор связанной реализации](symbols-0334.md#sym-333462)

Комментарий исходника

```
Populates the ToolsetImage based on a raw color image.
Format controls the channel layout of Bitmap in memory (default BGRA matches FColor on LE).
```

<a id="sym-333671"></a>

## FToolsetImage::SetFromFile

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/ToolsetImage.h, строка 32 · prototype

```
UE_API bool FToolsetImage::SetFromFile(const FString & Path)
```

[Разбор связанной реализации](symbols-0334.md#sym-333463)

Комментарий исходника

```
Populates the ToolsetImage from a file saved on disk.
```

<a id="sym-333672"></a>

## UE::ToolsetRegistry::FToolsetJsonConverter::FToolsetJsonConverter

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/ToolsetJsonConverter.h, строка 20 · prototype

```
UE_API UE::ToolsetRegistry::FToolsetJsonConverter::FToolsetJsonConverter()
```

[Разбор связанной реализации](symbols-0334.md#sym-333486)

<a id="sym-333673"></a>

## UE::ToolsetRegistry::FToolsetJsonConverter::~FToolsetJsonConverter

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/ToolsetJsonConverter.h, строка 21 · prototype

```
UE_API UE::ToolsetRegistry::FToolsetJsonConverter::~FToolsetJsonConverter()
```

[Разбор связанной реализации](symbols-0334.md#sym-333487)

<a id="sym-333674"></a>

## UE::ToolsetRegistry::FToolsetJsonConverter::GetName

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/ToolsetJsonConverter.h, строка 24 · prototype

```
FString UE::ToolsetRegistry::FToolsetJsonConverter::GetName() const
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-333675"></a>

## UE::ToolsetRegistry::FToolsetJsonConverter::CanConvertProperty

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/ToolsetJsonConverter.h, строка 27 · prototype

```
bool UE::ToolsetRegistry::FToolsetJsonConverter::CanConvertProperty(TNotNull<const FProperty * > Property)
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-333676"></a>

## UE::ToolsetRegistry::FToolsetJsonConverter::PropertyToJsonSchema

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/ToolsetJsonConverter.h, строка 34 · prototype

```
TSharedPtr<FJsonObject> UE::ToolsetRegistry::FToolsetJsonConverter::PropertyToJsonSchema(TNotNull<const FProperty * > Property)
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-333677"></a>

## UE::ToolsetRegistry::FToolsetJsonConverter::PropertyToDefault

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/ToolsetJsonConverter.h, строка 43 · prototype

```
TSharedPtr<FJsonValue> UE::ToolsetRegistry::FToolsetJsonConverter::PropertyToDefault(TNotNull<const FProperty * > Property,const FString & DefaultString)
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-333678"></a>

## UE::ToolsetRegistry::FToolsetJsonConverter::PropertyToJsonData

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/ToolsetJsonConverter.h, строка 52 · prototype

```
TSharedPtr<FJsonValue> UE::ToolsetRegistry::FToolsetJsonConverter::PropertyToJsonData(TNotNull<FProperty * > Property,const void * Value)
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-333679"></a>

## UE::ToolsetRegistry::FToolsetJsonConverter::JsonDataToProperty

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/ToolsetJsonConverter.h, строка 63 · prototype

```
bool UE::ToolsetRegistry::FToolsetJsonConverter::JsonDataToProperty(const TSharedPtr<FJsonValue> & JsonValue,TNotNull<FProperty * > Property,void * OutValue,UObject * Outer)
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-333680"></a>

## UE::ToolsetRegistry::FToolsetJsonConverter::ToolsetPropertyToJsonSchema

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/ToolsetJsonConverter.h, строка 69 · prototype

```
UE_API TSharedPtr<FJsonObject> UE::ToolsetRegistry::FToolsetJsonConverter::ToolsetPropertyToJsonSchema(TNotNull<const FProperty * > Property)
```

[Разбор связанной реализации](symbols-0334.md#sym-333488)

Комментарий исходника

```
Converts a property to JSON schema via the full ToolsetJson pipeline.
```

<a id="sym-333681"></a>

## UE::ToolsetRegistry::FToolsetJsonConverter::ToolsetPropertyToJsonData

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/ToolsetJsonConverter.h, строка 73 · prototype

```
UE_API TSharedPtr<FJsonValue> UE::ToolsetRegistry::FToolsetJsonConverter::ToolsetPropertyToJsonData(TNotNull<FProperty * > Property,TNotNull<const void * > Value)
```

[Разбор связанной реализации](symbols-0334.md#sym-333489)

Комментарий исходника

```
Converts a property value to JSON data via the full ToolsetJson pipeline.
```

<a id="sym-333682"></a>

## UE::ToolsetRegistry::FToolsetJsonConverter::ToolsetJsonDataToProperty

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/ToolsetJsonConverter.h, строка 77 · prototype

```
UE_API bool UE::ToolsetRegistry::FToolsetJsonConverter::ToolsetJsonDataToProperty(const TSharedPtr<FJsonValue> & JsonValue,TNotNull<FProperty * > Property,TNotNull<void * > OutValue)
```

[Разбор связанной реализации](symbols-0334.md#sym-333490)

Комментарий исходника

```
Sets a property on an instance from JSON data via the full ToolsetJson pipeline.
```

<a id="sym-333683"></a>

## UE::ToolsetRegistry::FToolsetJsonConverter::ToolsetStructToJsonSchema

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/ToolsetJsonConverter.h, строка 82 · prototype

```
UE_API TSharedPtr<FJsonObject> UE::ToolsetRegistry::FToolsetJsonConverter::ToolsetStructToJsonSchema(TNotNull<const UStruct * > StructDefinition,bool UserVisiblePropertiesOnly=false)
```

[Разбор связанной реализации](symbols-0334.md#sym-333491)

Комментарий исходника

```
Converts a UStruct to JSON schema via the full ToolsetJson pipeline.
```

<a id="sym-333684"></a>

## UE::ToolsetRegistry::FToolsetJsonConverter::ToolsetStructToJsonData

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/ToolsetJsonConverter.h, строка 86 · prototype

```
UE_API TSharedPtr<FJsonObject> UE::ToolsetRegistry::FToolsetJsonConverter::ToolsetStructToJsonData(TNotNull<const UStruct * > StructDefinition,TNotNull<const void * > Struct,bool UserVisiblePropertiesOnly=false)
```

[Разбор связанной реализации](symbols-0334.md#sym-333492)

Комментарий исходника

```
Converts a UStruct instance to JSON data via the full ToolsetJson pipeline.
```

<a id="sym-333685"></a>

## UE::ToolsetRegistry::FToolsetJsonConverter::ToolsetJsonDataToStruct

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/ToolsetJsonConverter.h, строка 91 · prototype

```
UE_API bool UE::ToolsetRegistry::FToolsetJsonConverter::ToolsetJsonDataToStruct(const TSharedRef<FJsonObject> & JsonObject,TNotNull<const UStruct * > StructDefinition,TNotNull<void * > OutStruct)
```

[Разбор связанной реализации](symbols-0334.md#sym-333493)

Комментарий исходника

```
Updates a UStruct instance from JSON data via the full ToolsetJson pipeline.
```

<a id="sym-333686"></a>

## UToolsetLibrary::ListStructProperties

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/ToolsetLibrary.h, строка 49 · prototype

```
UE_API FString UToolsetLibrary::ListStructProperties(const UStruct * Struct,bool bUserVisiblePropertiesOnly=true)
```

[Разбор связанной реализации](symbols-0334.md#sym-333496)

Комментарий исходника

```
Returns the properties of a struct as JSON Schema.
By default only returns user-visible (Blueprint-accessible) properties.

WARNING: bUserVisiblePropertiesOnly=false bypasses all visibility filtering and returns
every non-deprecated property on the struct. Only use this when you know that all struct
properties should be exposed. For example, DataTable row structs where every field is a
data column regardless of its Blueprint visibility flags.

@param Struct The struct to extract properties from.
@param bUserVisiblePropertiesOnly When true (default), only Blueprint-accessible properties
       are included. When false, all non-deprecated properties are returned.
@return A JSON Schema formatted string that describes the properties.
```

<a id="sym-333687"></a>

## UToolsetLibrary::GetObjectProperties

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/ToolsetLibrary.h, строка 59 · prototype

```
UE_API FString UToolsetLibrary::GetObjectProperties(const UObject * Object,const TArray<FName> & PropertyNames)
```

[Разбор связанной реализации](symbols-0334.md#sym-333497)

Комментарий исходника

```
Returns the values of the requested properties.
@param Object The object from which to extract properties.
@param PropertyNames The names of the properties to extract.
@return A JSON formatted string that contains the values of the requested properties.
```

<a id="sym-333688"></a>

## UToolsetLibrary::SetObjectProperties

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/ToolsetLibrary.h, строка 84 · prototype

```
UE_API bool UToolsetLibrary::SetObjectProperties(UObject * Object,const FString & PropertiesJson,EBypassContainerCheck BypassContainerCheck=EBypassContainerCheck::No)
```

[Разбор связанной реализации](symbols-0334.md#sym-333498)

Комментарий исходника

```
Sets the values of specific properties in an Object.

Partial-write semantics: writes are NOT transactional. Sibling properties whose JSON
resolves cleanly are committed even when other properties (or other JSON keys within
a nested struct) fail. A false return value means at least one property could not be
set; it does not mean the object is unchanged. Callers that need all-or-nothing
semantics should wrap the call in a transaction and roll back on failure.

Example: passing {"name": "ok", "doesNotExist": 0} into a struct returns false, raises
a script error naming "doesNotExist", AND leaves "name" set to "ok". Same applies to
unknown keys inside nested structs, which surface via the same error path.

@param Object The object to modify.
@param PropertiesJson The property names and values in a JSON formatted string.
@param BypassContainerCheck When Yes, container-size change detection is skipped and
       every property emits a plain ValueSet. Only use this when you know your object
       can handle top-level ValueSet changes instead of expecting individual
       ArrayAdd/ArrayRemove/ArrayClear change events when resizing containers.
@return True if every property was set successfully. False indicates at least one
        failure; the object may already contain partial writes from sibling properties.
```

<a id="sym-333689"></a>

## UToolsetLibrary::SetObjectProperties

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/ToolsetLibrary.h, строка 88 · prototype

```
UE_API bool UToolsetLibrary::SetObjectProperties(UObject * Object,const FString & PropertiesJson,TArray<FName> & OutSetPropertyNames,EBypassContainerCheck BypassContainerCheck=EBypassContainerCheck::No)
```

[Разбор связанной реализации](symbols-0334.md#sym-333499)

Комментарий исходника

```
C++-only overload that also reports which property names were successfully set.
```

<a id="sym-333690"></a>

## UToolsetLibrary::GetDerivedClasses

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/ToolsetLibrary.h, строка 99 · prototype

```
UE_API TArray<FSoftClassPath> UToolsetLibrary::GetDerivedClasses(UClass * BaseClass)
```

[Разбор связанной реализации](symbols-0334.md#sym-333500)

Комментарий исходника

```
Returns the list of subclasses that derive from a class.
Uses the Asset Registry to find native and BP subclasses.
@param BaseClass The class to get subclasses from.
@return The list of native and BP classes that derive from the base class.
```

<a id="sym-333691"></a>

## UToolsetLibrary::GetDerivedStructs

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/ToolsetLibrary.h, строка 108 · prototype

```
UE_API TArray<UScriptStruct * > UToolsetLibrary::GetDerivedStructs(UScriptStruct * BaseStruct)
```

[Разбор связанной реализации](symbols-0334.md#sym-333501)

Комментарий исходника

```
Returns the list of substructs that derive from a struct.
Iterates all loaded UScriptStruct objects to find matching substructs.
@param BaseStruct The struct to get substructs from.
@return The list of loaded structs that derive from the base struct.
```

<a id="sym-333692"></a>

## UToolsetLibrary::UndoTransaction

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/ToolsetLibrary.h, строка 129 · prototype

```
UE_API bool UToolsetLibrary::UndoTransaction(bool bCanRedo=false)
```

[Разбор связанной реализации](symbols-0334.md#sym-333502)

Комментарий исходника

```
Undo the most recent transaction on the global undo stack.

Companion to UKismetSystemLibrary's BeginTransaction / EndTransaction /
CancelTransaction, which cover starting and finalizing transactions but
stop short of actually reverting them: CancelTransaction only discards
the undo-stack entry without applying the inverse, so any modifications
a partial transaction made to UObjects survive. Used by
programmatic.execute_tool_script to roll back scripts that error out
partway through.

@param bCanRedo If true, the undone transaction stays on the redo stack.
       If false (default), it is removed entirely so a rolled-back
       script leaves no trace on the undo history.
@return True if a transaction was undone; false if there was nothing to
        undo or the editor is in a state that prevents undo (e.g. saving
        a package, GC running, or no GEditor).
```

<a id="sym-333693"></a>

## UToolsetLibrary::GetActiveUndoCount

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/ToolsetLibrary.h, строка 144 · prototype

```
UE_API int32 UToolsetLibrary::GetActiveUndoCount()
```

[Разбор связанной реализации](symbols-0334.md#sym-333503)

Комментарий исходника

```
Returns the number of entries currently undoable on the global undo stack
(queue length minus undo count, i.e. entries above the redo split).

Snapshotting this around a BeginTransaction / EndTransaction pair lets
a caller tell whether the pair actually committed a record: a transient
transaction (no UObject changes) is silently dropped by UTransBuffer::End,
leaving the count unchanged.

@return The active undo count, or 0 when there is no editor transaction
        buffer available (e.g. no GEditor).
```

<a id="sym-333694"></a>

## UE::ToolsetRegistry::FToolDescriptor::FromString

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/ToolsetRegistry.h, строка 26 · prototype

```
UE_API TValueOrError<FToolDescriptor,FString> UE::ToolsetRegistry::FToolDescriptor::FromString(const FString & ToolsetAndToolName,bool LogErrors=false)
```

[Разбор связанной реализации](symbols-0334.md#sym-333533)

<a id="sym-333695"></a>

## UE::ToolsetRegistry::FToolsetRegistry::FToolsetRegistry

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/ToolsetRegistry.h, строка 34 · prototype

```
UE_API UE::ToolsetRegistry::FToolsetRegistry::FToolsetRegistry(const TArray<FString> & InBlockedNames={},const TArray<FString> & InAllowedNames={})
```

[Разбор связанной реализации](symbols-0334.md#sym-333531)

<a id="sym-333696"></a>

## UE::ToolsetRegistry::FToolsetRegistry::~FToolsetRegistry

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/ToolsetRegistry.h, строка 37 · prototype

```
UE_API UE::ToolsetRegistry::FToolsetRegistry::~FToolsetRegistry()
```

[Разбор связанной реализации](symbols-0334.md#sym-333532)

<a id="sym-333697"></a>

## UE::ToolsetRegistry::FToolsetRegistry::AddBlockedName

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/ToolsetRegistry.h, строка 44 · prototype

```
UE_API void UE::ToolsetRegistry::FToolsetRegistry::AddBlockedName(const FString & Name)
```

[Разбор связанной реализации](symbols-0334.md#sym-333535)

Комментарий исходника

```
Add a pattern to the block-list. Any toolset or tool whose name matches the pattern
will be treated as non-existent. Patterns enclosed in forward slashes
(e.g., /^Fake.*/) are treated as regular expressions. All other patterns are matched
as case-insensitive substrings.
Block always takes precedence over the allow-list.
```

<a id="sym-333698"></a>

## UE::ToolsetRegistry::FToolsetRegistry::RemoveBlockedName

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/ToolsetRegistry.h, строка 47 · prototype

```
UE_API void UE::ToolsetRegistry::FToolsetRegistry::RemoveBlockedName(const FString & Name)
```

[Разбор связанной реализации](symbols-0334.md#sym-333536)

Комментарий исходника

```
Remove a pattern from the block-list. No-op if the pattern is not present.
```

<a id="sym-333699"></a>

## UE::ToolsetRegistry::FToolsetRegistry::GetBlockedNames

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/ToolsetRegistry.h, строка 50 · prototype

```
UE_API const TArray<FString> & UE::ToolsetRegistry::FToolsetRegistry::GetBlockedNames() const
```

[Разбор связанной реализации](symbols-0334.md#sym-333537)

Комментарий исходника

```
Returns the current block-list patterns.
```

<a id="sym-333700"></a>

## UE::ToolsetRegistry::FToolsetRegistry::AddAllowedName

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/ToolsetRegistry.h, строка 57 · prototype

```
UE_API void UE::ToolsetRegistry::FToolsetRegistry::AddAllowedName(const FString & Name)
```

[Разбор связанной реализации](symbols-0334.md#sym-333538)

Комментарий исходника

```
Add a pattern to the allow-list. Any toolset or tool whose name does not match these
patterns will be treated as non-existent. Patterns enclosed in forward slashes
(e.g., /^Fake.*/) are treated as regular expressions. All other patterns are matched
as case-insensitive substrings.
Block always takes precedence over the allow-list.
```

<a id="sym-333701"></a>

## UE::ToolsetRegistry::FToolsetRegistry::RemoveAllowedName

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/ToolsetRegistry.h, строка 60 · prototype

```
UE_API void UE::ToolsetRegistry::FToolsetRegistry::RemoveAllowedName(const FString & Name)
```

[Разбор связанной реализации](symbols-0334.md#sym-333539)

Комментарий исходника

```
Remove a pattern from the allow-list. No-op if the pattern is not present.
```

<a id="sym-333702"></a>

## UE::ToolsetRegistry::FToolsetRegistry::GetAllowedNames

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/ToolsetRegistry.h, строка 63 · prototype

```
UE_API const TArray<FString> & UE::ToolsetRegistry::FToolsetRegistry::GetAllowedNames() const
```

[Разбор связанной реализации](symbols-0334.md#sym-333540)

Комментарий исходника

```
Returns the current allow-list patterns.
```

<a id="sym-333703"></a>

## UE::ToolsetRegistry::FToolsetRegistry::RegisterToolset

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/ToolsetRegistry.h, строка 66 · prototype

```
UE_API bool UE::ToolsetRegistry::FToolsetRegistry::RegisterToolset(TSharedPtr<FToolset> ToolsetHandler)
```

[Разбор связанной реализации](symbols-0334.md#sym-333541)

Комментарий исходника

```
Register a toolset handler. Returns true if registration was successful.
```

<a id="sym-333704"></a>

## UE::ToolsetRegistry::FToolsetRegistry::UnregisterToolset

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/ToolsetRegistry.h, строка 69 · prototype

```
UE_API bool UE::ToolsetRegistry::FToolsetRegistry::UnregisterToolset(TSharedPtr<FToolset> ToolsetHandler)
```

[Разбор связанной реализации](symbols-0334.md#sym-333542)

Комментарий исходника

```
Unregister a toolset handler. Returns true if unregistration was successful.
```

<a id="sym-333705"></a>

## UE::ToolsetRegistry::FToolsetRegistry::Find

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/ToolsetRegistry.h, строка 72 · prototype

```
UE_API TSharedPtr<FToolset> UE::ToolsetRegistry::FToolsetRegistry::Find(const FString & ToolsetName,bool LogErrors=false,FString * ErrorMessage=nullptr)
```

[Разбор связанной реализации](symbols-0334.md#sym-333543)

Комментарий исходника

```
Find a registered toolset handler by name, and optionally log errors.
```

<a id="sym-333706"></a>

## UE::ToolsetRegistry::FToolsetRegistry::ExecuteTool

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/ToolsetRegistry.h, строка 79 · prototype

```
UE_API TFuture<TValueOrError<FString,FString>> UE::ToolsetRegistry::FToolsetRegistry::ExecuteTool(const FString & ToolName,const FString & JsonInput)
```

[Разбор связанной реализации](symbols-0334.md#sym-333544)

Комментарий исходника

```
Execute a tool from a registered toolset handler.

If there is an error in attempting to execute a tool, such as a tool not existing,
the future will contain an error string.
```

<a id="sym-333707"></a>

## UE::ToolsetRegistry::FToolsetRegistry::ExecuteTool

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/ToolsetRegistry.h, строка 86 · prototype

```
UE_API TFuture<TValueOrError<FString,FString>> UE::ToolsetRegistry::FToolsetRegistry::ExecuteTool(const FToolDescriptor & ToolDescriptor,const FString & JsonInput)
```

[Разбор связанной реализации](symbols-0334.md#sym-333545)

Комментарий исходника

```
Execute a tool from a registered toolset handler.

If there is an error in attempting to execute a tool, such as a tool not existing,
the future will contain an error string.
```

<a id="sym-333708"></a>

## UE::ToolsetRegistry::FToolsetRegistry::ForEachToolset

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/ToolsetRegistry.h, строка 90 · prototype

```
UE_API void UE::ToolsetRegistry::FToolsetRegistry::ForEachToolset(TFunctionRef<void (const FString & Name,const FToolset & Toolset)> Callback) const
```

[Разбор связанной реализации](symbols-0334.md#sym-333546)

Комментарий исходника

```
Iterate all registered toolsets.
```

<a id="sym-333709"></a>

## UE::ToolsetRegistry::FToolsetRegistry::GetToolsetJsonSchemas

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/ToolsetRegistry.h, строка 95 · prototype

```
UE_API FString UE::ToolsetRegistry::FToolsetRegistry::GetToolsetJsonSchemas() const
```

[Разбор связанной реализации](symbols-0334.md#sym-333547)

Комментарий исходника

```
Get the JSON schemas for all registered toolsets.
Returns a JSON list concatenating all registered Toolset schemas.
```

<a id="sym-333710"></a>

## UE::ToolsetRegistry::FToolsetRegistry::DECLARE_MULTICAST_DELEGATE

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/ToolsetRegistry.h, строка 98 · prototype

```
UE::ToolsetRegistry::FToolsetRegistry::DECLARE_MULTICAST_DELEGATE(FOnToolsetRegistryChanged)
```

Явное объявление · строки 98–98

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnToolsetRegistryChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-333711"></a>

## UE::ToolsetRegistry::FToolsetRegistry::OnToolsetRegistered

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/ToolsetRegistry.h, строка 101 · function

```
FOnToolsetRegistryChanged & UE::ToolsetRegistry::FToolsetRegistry::OnToolsetRegistered()
```

Границы Ctags · строки 101–104

```
103 Возвращает OnToolsetRegistryChanged
```

<a id="sym-333712"></a>

## UE::ToolsetRegistry::FToolsetRegistry::RegisterConverter

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/ToolsetRegistry.h, строка 107 · prototype

```
UE_API bool UE::ToolsetRegistry::FToolsetRegistry::RegisterConverter(TSharedPtr<FToolsetJsonConverter> JsonConverter)
```

[Разбор связанной реализации](symbols-0334.md#sym-333548)

Комментарий исходника

```
Register a custom JSON converter. Returns true if registration was successful.
```

<a id="sym-333713"></a>

## UE::ToolsetRegistry::FToolsetRegistry::UnregisterConverter

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/ToolsetRegistry.h, строка 110 · prototype

```
UE_API bool UE::ToolsetRegistry::FToolsetRegistry::UnregisterConverter(TSharedPtr<FToolsetJsonConverter> JsonConverter)
```

[Разбор связанной реализации](symbols-0334.md#sym-333549)

Комментарий исходника

```
Unregister a custom JSON converter. Returns true if unregistration was successful.
```

<a id="sym-333714"></a>

## UE::ToolsetRegistry::FToolsetRegistry::GetConverterForProperty

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/ToolsetRegistry.h, строка 113 · prototype

```
UE_API TSharedPtr<FToolsetJsonConverter> UE::ToolsetRegistry::FToolsetRegistry::GetConverterForProperty(TNotNull<const FProperty * > Property)
```

[Разбор связанной реализации](symbols-0334.md#sym-333550)

Комментарий исходника

```
Returns the converter that can handle the specified property, if any.
```

<a id="sym-333715"></a>

## UE::ToolsetRegistry::FToolsetRegistry::ApplyFiltersToAllToolsets

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/ToolsetRegistry.h, строка 119 · prototype

```
void UE::ToolsetRegistry::FToolsetRegistry::ApplyFiltersToAllToolsets()
```

[Разбор связанной реализации](symbols-0334.md#sym-333534)

Комментарий исходника

```
Calls SetNameFilters on every registered toolset, then broadcasts
OnToolsetRegistryChanged. Called after any change to BlockedNames or AllowedNames.
```

<a id="sym-333716"></a>

## UToolsetRegistrySettings::GetCategoryName

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/ToolsetRegistrySubsystem.h, строка 27 · function

```
FName UToolsetRegistrySettings::GetCategoryName() const
```

Возвращает результат TEXT с аргументами "Plugins". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–27

```
27 Возвращает TEXT("Plugins")
```

<a id="sym-333717"></a>

## UToolsetRegistrySubsystem::Get

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/ToolsetRegistrySubsystem.h, строка 79 · prototype

```
UE_API TValueOrError<TObjectPtr<UToolsetRegistrySubsystem>,FString> UToolsetRegistrySubsystem::Get(const FString & WarningMessage=FString ())
```

[Разбор связанной реализации](symbols-0334.md#sym-333551)

Комментарий исходника

```
Get the toolset registry subsystem.  Optionally log a warning if passed a non-empty string
(the warning message will start with the passed-in string).
```

<a id="sym-333718"></a>

## UToolsetRegistrySubsystem::Initialize

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/ToolsetRegistrySubsystem.h, строка 82 · prototype

```
void UToolsetRegistrySubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-0334.md#sym-333553)

<a id="sym-333719"></a>

## UToolsetRegistrySubsystem::Deinitialize

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/ToolsetRegistrySubsystem.h, строка 83 · prototype

```
void UToolsetRegistrySubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-0334.md#sym-333554)

<a id="sym-333720"></a>

## UToolsetRegistry::IsAvailable

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/UToolsetRegistry.h, строка 24 · prototype

```
UE_API bool UToolsetRegistry::IsAvailable()
```

[Разбор связанной реализации](symbols-0334.md#sym-333571)

Комментарий исходника

```
Whether the toolset registry is available.
For example, this will return false if the editor is not available.
```

<a id="sym-333721"></a>

## UToolsetRegistry::RegisterToolsetClass

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/UToolsetRegistry.h, строка 28 · prototype

```
UE_API void UToolsetRegistry::RegisterToolsetClass(TSubclassOf<UToolsetDefinition> InToolsetClass)
```

[Разбор связанной реализации](symbols-0334.md#sym-333572)

Комментарий исходника

```
Register a Blueprint function library class as a toolset.
```

<a id="sym-333722"></a>

## UToolsetRegistry::UnregisterToolsetClass

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/UToolsetRegistry.h, строка 32 · prototype

```
UE_API void UToolsetRegistry::UnregisterToolsetClass(TSubclassOf<UToolsetDefinition> InToolsetClass)
```

[Разбор связанной реализации](symbols-0334.md#sym-333573)

Комментарий исходника

```
Unregister a Blueprint function library class as a toolset.
```

<a id="sym-333723"></a>

## UToolsetRegistry::IsToolsetClassRegistered

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/UToolsetRegistry.h, строка 36 · prototype

```
UE_API bool UToolsetRegistry::IsToolsetClassRegistered(TSubclassOf<UToolsetDefinition> InToolsetClass)
```

[Разбор связанной реализации](symbols-0334.md#sym-333574)

Комментарий исходника

```
Return whether a toolset class is already registered.
```

<a id="sym-333724"></a>

## UToolsetRegistry::IsToolsetRegistered

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/UToolsetRegistry.h, строка 40 · prototype

```
UE_API bool UToolsetRegistry::IsToolsetRegistered(const FString & InToolsetName)
```

[Разбор связанной реализации](symbols-0334.md#sym-333575)

Комментарий исходника

```
Return whether a toolset is already registered by name.
```

<a id="sym-333725"></a>

## UToolsetRegistry::ExecuteTool

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/UToolsetRegistry.h, строка 46 · prototype

```
UE_API UToolCallAsyncResultString * UToolsetRegistry::ExecuteTool(const FString & ToolsetName,const FString & ToolName,const FString & JsonInput)
```

[Разбор связанной реализации](symbols-0334.md#sym-333576)

Комментарий исходника

```
Execute a registered tool given a toolset and tool name as if it was being executed by an
AI assistant. If successful, the result's value is a JSON string containing the tool's
return value. If a failure occurs, the result will contain an error.
```

<a id="sym-333726"></a>

## UToolsetRegistry::GetToolsetJsonSchema

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/UToolsetRegistry.h, строка 52 · prototype

```
UE_API FString UToolsetRegistry::GetToolsetJsonSchema(TSubclassOf<UToolsetDefinition> InToolsetClass)
```

[Разбор связанной реализации](symbols-0334.md#sym-333578)

Комментарий исходника

```
Get toolset JSON schema for a toolset class.
Meant for use while testing.
```

<a id="sym-333727"></a>

## UToolsetRegistry::GetAllToolsetJsonSchemas

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/UToolsetRegistry.h, строка 56 · prototype

```
UE_API FString UToolsetRegistry::GetAllToolsetJsonSchemas()
```

[Разбор связанной реализации](symbols-0334.md#sym-333579)

Комментарий исходника

```
Get JSON schemas for all registered toolsets.
```

<a id="sym-333728"></a>

## FAIModuleToolsetModule::StartupModule

Plugins/Experimental/Toolsets/AIModuleToolset/Source/AIModuleToolset/Private/AIModuleToolset.cpp, строка 7 · function

```
void FAIModuleToolsetModule::StartupModule()
```

AST · строки 7–9

```
8 Пустое тело функции.
```

<a id="sym-333729"></a>

## FAIModuleToolsetModule::ShutdownModule

Plugins/Experimental/Toolsets/AIModuleToolset/Source/AIModuleToolset/Private/AIModuleToolset.cpp, строка 11 · function

```
void FAIModuleToolsetModule::ShutdownModule()
```

AST · строки 11–13

```
12 Пустое тело функции.
```

<a id="sym-333730"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/Toolsets/AIModuleToolset/Source/AIModuleToolset/Private/AIModuleToolset.cpp, строка 15 · prototype

```
IMPLEMENT_MODULE(FAIModuleToolsetModule,AIModuleToolset)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-333731"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/Toolsets/AIModuleToolset/Source/AIModuleToolset/Private/AIModuleToolset.cpp, строка 16 · prototype

```
DEFINE_LOG_CATEGORY(LogAIModuleToolset)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-333732"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/Toolsets/AIModuleToolset/Source/AIModuleToolset/Public/AIModuleToolset.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAIModuleToolset,Log,Log)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-333733"></a>

## FAIModuleToolsetModule::StartupModule

Plugins/Experimental/Toolsets/AIModuleToolset/Source/AIModuleToolset/Public/AIModuleToolset.h, строка 13 · prototype

```
void FAIModuleToolsetModule::StartupModule()
```

[Разбор связанной реализации](symbols-0334.md#sym-333728)

<a id="sym-333734"></a>

## FAIModuleToolsetModule::ShutdownModule

Plugins/Experimental/Toolsets/AIModuleToolset/Source/AIModuleToolset/Public/AIModuleToolset.h, строка 14 · prototype

```
void FAIModuleToolsetModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0334.md#sym-333729)

<a id="sym-333735"></a>

## FAnimationAssistantToolsetModule::StartupModule

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Source/AnimationAssistantToolset/Private/AnimationAssistantToolset.cpp, строка 7 · function

```
void FAnimationAssistantToolsetModule::StartupModule()
```

AST · строки 7–10

```
8 Пустое тело функции.
```

<a id="sym-333736"></a>

## FAnimationAssistantToolsetModule::ShutdownModule

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Source/AnimationAssistantToolset/Private/AnimationAssistantToolset.cpp, строка 12 · function

```
void FAnimationAssistantToolsetModule::ShutdownModule()
```

AST · строки 12–16

```
13 Пустое тело функции.
```

<a id="sym-333737"></a>

## FAnimationAssistantToolsetModule::StartupModule

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Source/AnimationAssistantToolset/Public/AnimationAssistantToolset.h, строка 12 · prototype

```
void FAnimationAssistantToolsetModule::StartupModule()
```

[Разбор связанной реализации](symbols-0334.md#sym-333735)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-333738"></a>

## FAnimationAssistantToolsetModule::ShutdownModule

Plugins/Experimental/Toolsets/AnimationAssistantToolset/Source/AnimationAssistantToolset/Public/AnimationAssistantToolset.h, строка 13 · prototype

```
void FAnimationAssistantToolsetModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0334.md#sym-333736)

<a id="sym-333739"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Experimental/Toolsets/AutomationTestToolset/Source/AutomationTestToolset/Private/AutomationTestToolset.cpp, строка 19 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogAutomationTestToolsetTools,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-333740"></a>

## GetSubsystem

Plugins/Experimental/Toolsets/AutomationTestToolset/Source/AutomationTestToolset/Private/AutomationTestToolset.cpp, строка 24 · function

```
UAutomationTestToolsetSubsystem * GetSubsystem()
```

AST · строки 24–36

```
26 Если (GEditor == nullptr)
28   Возвращает nullptr
30 Объявляет — UAutomationTestToolsetSubsystem* Subsystem = GEditor->GetEditorSubsystem<UAutomationTestToolsetSubsystem>();
31 Если (Subsystem == nullptr || !Subsystem->GetAutomationController().IsValid())
33   Возвращает nullptr
35 Возвращает Subsystem
```

<a id="sym-333741"></a>

## JsonObjectToString

Plugins/Experimental/Toolsets/AutomationTestToolset/Source/AutomationTestToolset/Private/AutomationTestToolset.cpp, строка 38 · function

```
FString JsonObjectToString(const TSharedRef<FJsonObject> & JsonObject)
```

AST · строки 38–44

```
40 Объявляет — FString OutputString;
41 Объявляет — TSharedRef<TJsonWriter<TCHAR, TPrettyJsonPrintPolicy<TCHAR>>> Writer = TJsonWriterFactory<TCHAR, TPrettyJsonPrintPolicy<TCHAR>>::Create(&OutputString);
42 Вызывает FJsonSerializer::Serialize(JsonObject, Writer)
43 Возвращает OutputString
```

<a id="sym-333742"></a>

## UAutomationTestToolset::DiscoverTests

Plugins/Experimental/Toolsets/AutomationTestToolset/Source/AutomationTestToolset/Private/AutomationTestToolset.cpp, строка 55 · function

```
UToolCallAsyncResultString * UAutomationTestToolset::DiscoverTests(bool bForceRediscover)
```

AST · строки 55–80

```
57 Объявляет — UAutomationTestToolsetSubsystem* Subsystem = GEditor ? GEditor->GetEditorSubsystem<UAutomationTestToolsetSubsystem>() : nullptr;
58 Если (Subsystem == nullptr)
60   Объявляет — UToolCallAsyncResultString* ErrorResult = NewObject<UToolCallAsyncResultString>();
61   Вызывает ErrorResult->SetError(TEXT("AutomationTestToolsetSubsystem is not available"))
62   Возвращает ErrorResult
65 Объявляет — IAutomationControllerManagerPtr Controller = Subsystem->GetAutomationController();
66 Если (!bForceRediscover && Controller.IsValid() && Controller->GetFilteredReports().Num() > 0)
68   Объявляет — UToolCallAsyncResultString* Result = NewObject<UToolCallAsyncResultString>();
69   Вызывает Result->SetValue(TEXT("{\"status\": \"ready\"}"))
70   Возвращает Result
76 Объявляет — UToolCallAsyncResultString* Result = NewObject<UToolCallAsyncResultString>();
77 Вызывает Subsystem->SetPendingDiscoveryResult(Result)
78 Вызывает Subsystem->RequestWorkerDiscovery()
79 Возвращает Result
```

<a id="sym-333743"></a>

## UAutomationTestToolset::ListTests

Plugins/Experimental/Toolsets/AutomationTestToolset/Source/AutomationTestToolset/Private/AutomationTestToolset.cpp, строка 82 · function

```
FString UAutomationTestToolset::ListTests(const FString & NameFilter,const FString & TagFilter,int32 Limit)
```

AST · строки 82–133

```
84 Объявляет — UAutomationTestToolsetSubsystem* Subsystem = GetSubsystem();
85 Если (Subsystem == nullptr)
87   Возвращает TEXT("{\"tests\": [], \"total\": 0, \"returned\": 0}")
90 Объявляет — IAutomationControllerManagerPtr Controller = Subsystem->GetAutomationController();
91 Объявляет — TArray<TSharedPtr<IAutomationReport>>& TopLevelReports = Controller->GetFilteredReports();
93 Объявляет — TArray<TSharedPtr<IAutomationReport>> LeafReports;
94 Вызывает UAutomationTestToolsetSubsystem::CollectLeafReports(TopLevelReports, LeafReports)
96 Объявляет — TArray<TSharedPtr<FJsonValue>> TestArray;
97 Объявляет — int32 MatchCount = 0;
99 Перебор — for (const TSharedPtr<IAutomationReport>& Report : LeafReports)
101   Если (!Report.IsValid())
103     Переходит к следующей итерации — continue;
106   Объявляет — const FString& FullPath = Report->GetFullTestPath();
108   Если (!NameFilter.IsEmpty() && !FullPath.Contains(NameFilter))
110     Переходит к следующей итерации — continue;
112   Если (!TagFilter.IsEmpty() && !Report->GetTags().Contains(TagFilter))
114     Переходит к следующей итерации — continue;
117   Операция — MatchCount++
119   Если (Limit > 0 && TestArray.Num() >= Limit)
121     Переходит к следующей итерации — continue;
124   Вызывает TestArray.Add(MakeShared<FJsonValueString>(FullPath))
127 Объявляет — TSharedRef<FJsonObject> Root = MakeShared<FJsonObject>();
128 Вызывает Root->SetArrayField(TEXT("tests"), TestArray)
129 Вызывает Root->SetNumberField(TEXT("total"), MatchCount)
130 Вызывает Root->SetNumberField(TEXT("returned"), TestArray.Num())
132 Возвращает JsonObjectToString(Root)
```

<a id="sym-333744"></a>

## UAutomationTestToolset::RunTests

Plugins/Experimental/Toolsets/AutomationTestToolset/Source/AutomationTestToolset/Private/AutomationTestToolset.cpp, строка 135 · function

```
UToolCallAsyncResultString * UAutomationTestToolset::RunTests(const TArray<FString> & TestNames)
```

AST · строки 135–166

```
137 Объявляет — UAutomationTestToolsetSubsystem* Subsystem = GetSubsystem();
138 Если (Subsystem == nullptr)
140   Объявляет — UToolCallAsyncResultString* ErrorResult = NewObject<UToolCallAsyncResultString>();
141   Вызывает ErrorResult->SetError(TEXT("AutomationTestToolsetSubsystem is not available"))
142   Возвращает ErrorResult
145 Если (TestNames.IsEmpty())
147   Объявляет — UToolCallAsyncResultString* ErrorResult = NewObject<UToolCallAsyncResultString>();
148   Вызывает ErrorResult->SetError(TEXT("No test names provided"))
149   Возвращает ErrorResult
152 Объявляет — IAutomationControllerManagerPtr Controller = Subsystem->GetAutomationController();
154 Вызывает Controller->StopTests()
155 Вызывает Controller->SetEnabledTests(TestNames)
157 Объявляет — UToolCallAsyncResultString* Result = NewObject<UToolCallAsyncResultString>();
158 Вызывает Subsystem->SetPendingRunResult(Result, TestNames)
160 Вызывает Controller->RunTests(true)
163 Вызывает Subsystem->EnableRunResultPolling()
165 Возвращает Result
```

<a id="sym-333745"></a>

## UAutomationTestToolset::RunTestsByFilter

Plugins/Experimental/Toolsets/AutomationTestToolset/Source/AutomationTestToolset/Private/AutomationTestToolset.cpp, строка 168 · function

```
UToolCallAsyncResultString * UAutomationTestToolset::RunTestsByFilter(const FString & FilterExpression)
```

AST · строки 168–305

```
170 Объявляет — UAutomationTestToolsetSubsystem* Subsystem = GetSubsystem();
171 Если (Subsystem == nullptr)
173   Объявляет — UToolCallAsyncResultString* ErrorResult = NewObject<UToolCallAsyncResultString>();
174   Вызывает ErrorResult->SetError(TEXT("AutomationTestToolsetSubsystem is not available"))
175   Возвращает ErrorResult
178 Если (FilterExpression.IsEmpty())
180   Объявляет — UToolCallAsyncResultString* ErrorResult = NewObject<UToolCallAsyncResultString>();
181   Вызывает ErrorResult->SetError(TEXT("Filter expression is empty"))
182   Возвращает ErrorResult
188 Объявляет — TArray<FString> ArgumentNames;
189 Вызывает FilterExpression.ParseIntoArray(ArgumentNames, TEXT("+"), true)
191 Объявляет — UAutomationControllerSettings* Settings = UAutomationControllerSettings::StaticClass()->GetDefaultObject<UAutomationControllerSettings>();
194 Объявляет — TArray<FAutomatedTestFilter> FiltersList;
195 Перебор — for (FString ArgumentName : ArgumentNames)
197   Вызывает ArgumentName.TrimStartAndEndInline()
198   Если (ArgumentName.IsEmpty())
200     Переходит к следующей итерации — continue;
203   Объявляет — const FString FilterPrefix = TEXT("StartsWith:");
204   Объявляет — const FString GroupPrefix = TEXT("Group:");
206   Если (ArgumentName.StartsWith(FilterPrefix))
208     Объявляет — FString FilterName = ArgumentName.RightChop(FilterPrefix.Len()).TrimStart();
209     Если (!FilterName.EndsWith(TEXT(".")))
211       Обновляет FilterName операцией += с TEXT(".")
213     Вызывает FiltersList.Add(FAutomatedTestFilter(FilterName, true, false))
215   Иначе
215     Если (ArgumentName.StartsWith(GroupPrefix))
217       Объявляет — FString GroupName = ArgumentName.RightChop(GroupPrefix.Len()).TrimStart();
218       Объявляет — bool bFoundGroup = false;
219       Перебор — for (const FAutomatedTestGroup& GroupEntry : Settings->Groups)
221         Если (GroupEntry.Name == GroupName)
223           Записывает в bFoundGroup значение true
224           Вызывает FiltersList.Append(GroupEntry.Filters)
225           Выходит из ближайшего цикла или switch — break;
228       Если (!bFoundGroup)
230         Объявляет — UToolCallAsyncResultString* ErrorResult = NewObject<UToolCallAsyncResultString>();
231         Вызывает ErrorResult->SetError(FString::Printf(TEXT("No matching automation test group named '%s'"), *GroupName))
232         Возвращает ErrorResult
235     Иначе
237       Объявляет — bool bMatchFromStart = false;
238       Объявляет — bool bMatchFromEnd = false;
239       Если (ArgumentName.StartsWith(TEXT("^")))
241         Записывает в bMatchFromStart значение true
242         Вызывает ArgumentName.RightChopInline(1)
244       Если (ArgumentName.EndsWith(TEXT("$")))
246         Записывает в bMatchFromEnd значение true
247         Вызывает ArgumentName.LeftChopInline(1)
249       Вызывает FiltersList.Add(FAutomatedTestFilter(ArgumentName, bMatchFromStart, bMatchFromEnd))
253 Если (FiltersList.IsEmpty())
255   Объявляет — UToolCallAsyncResultString* ErrorResult = NewObject<UToolCallAsyncResultString>();
256   Вызывает ErrorResult->SetError(TEXT("Filter expression yielded no filters"))
257   Возвращает ErrorResult
260 Объявляет — IAutomationControllerManagerPtr Controller = Subsystem->GetAutomationController();
261 Вызывает Controller->StopTests()
273 Объявляет — TSharedPtr<AutomationFilterCollection> EmptyFilters = MakeShared<AutomationFilterCollection>();
274 Вызывает Controller->SetFilter(EmptyFilters)
275 Вызывает Controller->SetVisibleTestsEnabled(false)
277 Объявляет — TSharedPtr<AutomationFilterCollection> FilterCollection = MakeShared<AutomationFilterCollection>();
278 Объявляет — TSharedPtr<FAutomationGroupFilter> GroupFilter = MakeShared<FAutomationGroupFilter>(FiltersList);
279 Вызывает FilterCollection->Add(GroupFilter)
280 Вызывает Controller->SetFilter(FilterCollection)
281 Вызывает Controller->SetVisibleTestsEnabled(true)
283 Объявляет — TArray<FString> EnabledNames;
284 Вызывает Controller->GetEnabledTestNames(EnabledNames)
286 Если (EnabledNames.IsEmpty())
289   Вызывает Controller->SetFilter(EmptyFilters)
290   Вызывает Controller->SetVisibleTestsEnabled(true)
292   Объявляет — UToolCallAsyncResultString* ErrorResult = NewObject<UToolCallAsyncResultString>();
293   Вызывает ErrorResult->SetError(FString::Printf(TEXT("No automation tests matched filter '%s'"), *FilterExpression))
294   Возвращает ErrorResult
297 Объявляет — UToolCallAsyncResultString* Result = NewObject<UToolCallAsyncResultString>();
298 Вызывает Subsystem->SetPendingRunResult(Result, EnabledNames)
299 Вызывает Subsystem->SetRestoreFilterOnComplete(true)
301 Вызывает Controller->RunTests(true)
302 Вызывает Subsystem->EnableRunResultPolling()
304 Возвращает Result
```

<a id="sym-333746"></a>

## UAutomationTestToolset::GetTestResults

Plugins/Experimental/Toolsets/AutomationTestToolset/Source/AutomationTestToolset/Private/AutomationTestToolset.cpp, строка 307 · function

```
FString UAutomationTestToolset::GetTestResults()
```

AST · строки 307–316

```
309 Объявляет — UAutomationTestToolsetSubsystem* Subsystem = GetSubsystem();
310 Если (Subsystem == nullptr)
312   Возвращает TEXT("{\"tests\": [], \"passed\": 0, \"failed\": 0, \"skipped\": 0, \"total\": 0, \"duration\": 0.0}")
315 Возвращает UAutomationTestToolsetSubsystem::FormatResultsJson(Subsystem->GetAutomationController(), Subsystem->GetRunningTestNames())
```

<a id="sym-333747"></a>

## UAutomationTestToolset::GetTestStatus

Plugins/Experimental/Toolsets/AutomationTestToolset/Source/AutomationTestToolset/Private/AutomationTestToolset.cpp, строка 318 · function

```
FString UAutomationTestToolset::GetTestStatus()
```

AST · строки 318–374

```
320 Объявляет — UAutomationTestToolsetSubsystem* Subsystem = GetSubsystem();
321 Если (Subsystem == nullptr)
323   Возвращает TEXT("{\"state\": \"Disabled\", \"numEnabled\": 0, \"numComplete\": 0, \"numPassed\": 0, \"numFailed\": 0}")
326 Объявляет — IAutomationControllerManagerPtr Controller = Subsystem->GetAutomationController();
328 Объявляет — FString StateString = TEXT("Disabled");
329 Выбор ветви — switch (Controller->GetTestState())
331   Ветка EAutomationControllerModuleState::Ready
331     Записывает в StateString значение TEXT("Ready")
331     Выходит из ближайшего цикла или switch — break;
332   Ветка EAutomationControllerModuleState::Running
332     Записывает в StateString значение TEXT("Running")
332     Выходит из ближайшего цикла или switch — break;
333   Ветка EAutomationControllerModuleState::Disabled
333     Записывает в StateString значение TEXT("Disabled")
333     Выходит из ближайшего цикла или switch — break;
336 Объявляет — TArray<TSharedPtr<IAutomationReport>> EnabledReports = Controller->GetEnabledReports();
337 Объявляет — TArray<TSharedPtr<IAutomationReport>> LeafReports;
338 Вызывает UAutomationTestToolsetSubsystem::CollectLeafReports(EnabledReports, LeafReports)
340 Объявляет — int32 NumComplete = 0;
341 Объявляет — int32 NumPassed = 0;
342 Объявляет — int32 NumFailed = 0;
343 Перебор — for (const TSharedPtr<IAutomationReport>& Report : LeafReports)
345   Если (!Report.IsValid())
347     Переходит к следующей итерации — continue;
349   Объявляет — EAutomationState State = Report->GetState(0, 0);
350   Если (State == EAutomationState::Success)
352     Операция — NumComplete++
353     Операция — NumPassed++
355   Иначе
355     Если (State == EAutomationState::Fail)
357       Операция — NumComplete++
358       Операция — NumFailed++
360     Иначе
360       Если (State == EAutomationState::Skipped)
362         Операция — NumComplete++
366 Объявляет — TSharedRef<FJsonObject> Root = MakeShared<FJsonObject>();
367 Вызывает Root->SetStringField(TEXT("state"), StateString)
368 Вызывает Root->SetNumberField(TEXT("numEnabled"), Controller->GetEnabledTestsNum())
369 Вызывает Root->SetNumberField(TEXT("numComplete"), NumComplete)
370 Вызывает Root->SetNumberField(TEXT("numPassed"), NumPassed)
371 Вызывает Root->SetNumberField(TEXT("numFailed"), NumFailed)
373 Возвращает JsonObjectToString(Root)
```

<a id="sym-333748"></a>

## UAutomationTestToolset::StopTests

Plugins/Experimental/Toolsets/AutomationTestToolset/Source/AutomationTestToolset/Private/AutomationTestToolset.cpp, строка 376 · function

```
bool UAutomationTestToolset::StopTests()
```

AST · строки 376–393

```
378 Объявляет — UAutomationTestToolsetSubsystem* Subsystem = GetSubsystem();
379 Если (Subsystem == nullptr)
381   Возвращает false
384 Вызывает Subsystem->GetAutomationController()->StopTests()
386 Объявляет — UToolCallAsyncResultString* PendingResult = Subsystem->GetPendingRunResult();
387 Если (PendingResult != nullptr && !PendingResult->bIsComplete)
389   Вызывает PendingResult->SetError(TEXT("Tests stopped by user"))
392 Возвращает true
```

<a id="sym-333749"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/Toolsets/AutomationTestToolset/Source/AutomationTestToolset/Private/AutomationTestToolsetModule.cpp, строка 7 · function

```
IMPLEMENT_MODULE(FAutomationTestToolsetModule,AutomationTestToolset)
```

Границы Ctags · строки 7–11

```
10 Пустое тело функции.
```

<a id="sym-333750"></a>

## FAutomationTestToolsetModule::ShutdownModule

Plugins/Experimental/Toolsets/AutomationTestToolset/Source/AutomationTestToolset/Private/AutomationTestToolsetModule.cpp, строка 13 · function

```
void FAutomationTestToolsetModule::ShutdownModule()
```

AST · строки 13–15

```
14 Пустое тело функции.
```

<a id="sym-333751"></a>

## OnEnableAutomationTestToolsetChanged

Plugins/Experimental/Toolsets/AutomationTestToolset/Source/AutomationTestToolset/Private/AutomationTestToolsetSubsystem.cpp, строка 25 · function

```
void OnEnableAutomationTestToolsetChanged(IConsoleVariable * Variable)
```

AST · строки 25–36

```
27 Если (GEditor == nullptr)
29   Завершает вызов без значения
32 Если (UAutomationTestToolsetSubsystem* Subsystem = GEditor->GetEditorSubsystem<UAutomationTestToolsetSubsystem>())
34   Вызывает Subsystem->SetToolsetEnabled(Variable->GetBool())
```

<a id="sym-333752"></a>

## UAutomationTestToolsetSubsystem::Initialize

Plugins/Experimental/Toolsets/AutomationTestToolset/Source/AutomationTestToolset/Private/AutomationTestToolsetSubsystem.cpp, строка 45 · function

```
void UAutomationTestToolsetSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 45–58

```
47 Вызывает Super::Initialize(Collection)
49 Объявляет — IAutomationControllerModule& ControllerModule = FModuleManager::LoadModuleChecked<IAutomationControllerModule>("AutomationController");
50 Записывает в AutomationController значение ControllerModule.GetAutomationController()
52 Записывает в TestsAvailableHandle значение AutomationController->OnTestsAvailable().AddUObject(this, &UAutomationTestToolsetSubsystem::HandleTestsAvailable)
53 Записывает в TestsRefreshedHandle значение AutomationController->OnTestsRefreshed().AddUObject(this, &UAutomationTestToolsetSubsystem::HandleTestsRefreshed)
55 Записывает в TickerHandle значение FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateUObject(this, &UAutomationTestToolsetSubsystem::OnTick))
57 Вызывает SetToolsetEnabled(bEnableAutomationTestToolset)
```

<a id="sym-333753"></a>

## UAutomationTestToolsetSubsystem::Deinitialize

Plugins/Experimental/Toolsets/AutomationTestToolset/Source/AutomationTestToolset/Private/AutomationTestToolsetSubsystem.cpp, строка 60 · function

```
void UAutomationTestToolsetSubsystem::Deinitialize()
```

AST · строки 60–84

```
62 Вызывает FTSTicker::RemoveTicker(TickerHandle)
64 Если (AutomationController.IsValid())
66   Вызывает AutomationController->OnTestsAvailable().Remove(TestsAvailableHandle)
67   Вызывает AutomationController->OnTestsRefreshed().Remove(TestsRefreshedHandle)
70 Если (PendingDiscoveryResult.IsValid() && !PendingDiscoveryResult->bIsComplete)
72   Вызывает PendingDiscoveryResult->SetError(TEXT("Subsystem shutting down"))
74 Вызывает PendingDiscoveryResult.Reset()
76 Если (PendingRunResult.IsValid() && !PendingRunResult->bIsComplete)
78   Вызывает PendingRunResult->SetError(TEXT("Subsystem shutting down"))
80 Вызывает PendingRunResult.Reset()
82 Вызывает SetToolsetEnabled(false)
83 Вызывает Super::Deinitialize()
```

<a id="sym-333754"></a>

## UAutomationTestToolsetSubsystem::SetToolsetEnabled

Plugins/Experimental/Toolsets/AutomationTestToolset/Source/AutomationTestToolset/Private/AutomationTestToolsetSubsystem.cpp, строка 86 · function

```
void UAutomationTestToolsetSubsystem::SetToolsetEnabled(bool bEnabled)
```

AST · строки 86–98

```
88 Если (bEnabled && !bToolsetRegistered)
90   Вызывает UToolsetRegistry::RegisterToolsetClass(UAutomationTestToolset::StaticClass())
91   Записывает в bToolsetRegistered значение true
93 Иначе
93   Если (!bEnabled && bToolsetRegistered)
95     Вызывает UToolsetRegistry::UnregisterToolsetClass(UAutomationTestToolset::StaticClass())
96     Записывает в bToolsetRegistered значение false
```

<a id="sym-333755"></a>

## UAutomationTestToolsetSubsystem::RequestWorkerDiscovery

Plugins/Experimental/Toolsets/AutomationTestToolset/Source/AutomationTestToolset/Private/AutomationTestToolsetSubsystem.cpp, строка 100 · function

```
void UAutomationTestToolsetSubsystem::RequestWorkerDiscovery()
```

AST · строки 100–110

```
102 Если (!SessionManager.IsValid())
104   Объявляет — ISessionServicesModule& SessionServicesModule = FModuleManager::LoadModuleChecked<ISessionServicesModule>("SessionServices");
105   Записывает в SessionManager значение SessionServicesModule.GetSessionManager()
107 Записывает в DiscoveryElapsedSeconds значение 0.0f
108 Записывает в bDiscoveryRequested значение true
109 Записывает в bWorkersRequested значение false
```

<a id="sym-333756"></a>

## UAutomationTestToolsetSubsystem::SetPendingDiscoveryResult

Plugins/Experimental/Toolsets/AutomationTestToolset/Source/AutomationTestToolset/Private/AutomationTestToolsetSubsystem.cpp, строка 112 · function

```
void UAutomationTestToolsetSubsystem::SetPendingDiscoveryResult(UToolCallAsyncResultString * InResult)
```

AST · строки 112–119

```
114 Если (PendingDiscoveryResult.IsValid() && !PendingDiscoveryResult->bIsComplete)
116   Вызывает PendingDiscoveryResult->SetError(TEXT("Superseded by new discovery request"))
118 Записывает в PendingDiscoveryResult значение TStrongObjectPtr<UToolCallAsyncResultString>(InResult)
```

<a id="sym-333757"></a>

## UAutomationTestToolsetSubsystem::SetPendingRunResult

Plugins/Experimental/Toolsets/AutomationTestToolset/Source/AutomationTestToolset/Private/AutomationTestToolsetSubsystem.cpp, строка 121 · function

```
void UAutomationTestToolsetSubsystem::SetPendingRunResult(UToolCallAsyncResultString * InResult,const TArray<FString> & InTestNames)
```

AST · строки 121–129

```
123 Если (PendingRunResult.IsValid() && !PendingRunResult->bIsComplete)
125   Вызывает PendingRunResult->SetError(TEXT("Superseded by new test run"))
127 Записывает в PendingRunResult значение TStrongObjectPtr<UToolCallAsyncResultString>(InResult)
128 Записывает в RunningTestNames значение TSet<FString>(InTestNames)
```

<a id="sym-333758"></a>

## UAutomationTestToolsetSubsystem::GetPendingRunResult

Plugins/Experimental/Toolsets/AutomationTestToolset/Source/AutomationTestToolset/Private/AutomationTestToolsetSubsystem.cpp, строка 131 · function

```
UToolCallAsyncResultString * UAutomationTestToolsetSubsystem::GetPendingRunResult() const
```

Возвращает результат PendingRunResult.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 131–134

```
133 Возвращает PendingRunResult.Get()
```

<a id="sym-333759"></a>

## UAutomationTestToolsetSubsystem::EnableRunResultPolling

Plugins/Experimental/Toolsets/AutomationTestToolset/Source/AutomationTestToolset/Private/AutomationTestToolsetSubsystem.cpp, строка 136 · function

```
void UAutomationTestToolsetSubsystem::EnableRunResultPolling()
```

Выполняет присваивание bWaitingForResults из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 136–139

```
138 Записывает в bWaitingForResults значение true
```

<a id="sym-333760"></a>

## UAutomationTestToolsetSubsystem::OnTick

Plugins/Experimental/Toolsets/AutomationTestToolset/Source/AutomationTestToolset/Private/AutomationTestToolsetSubsystem.cpp, строка 141 · function

```
bool UAutomationTestToolsetSubsystem::OnTick(float DeltaTime)
```

AST · строки 141–200

```
143 Если (!AutomationController.IsValid())
145   Возвращает true
148 Вызывает IAutomationControllerModule::Get().Tick()
149 Вызывает AutomationController->Tick()
154 Если (bDiscoveryRequested)
156   Обновляет DiscoveryElapsedSeconds операцией += с DeltaTime
158   Если (DiscoveryElapsedSeconds > DiscoveryTimeoutSeconds)
160     Записывает в bDiscoveryRequested значение false
161     Если (PendingDiscoveryResult.IsValid() && !PendingDiscoveryResult->bIsComplete)
163       Вызывает PendingDiscoveryResult->SetError(TEXT("Discovery timed out"))
164       Вызывает PendingDiscoveryResult.Reset()
167   Иначе
167     Если (SessionManager.IsValid())
169       Объявляет — TSharedPtr<ISessionInfo> SelectedSession = SessionManager->GetSelectedSession();
170       Если (!SelectedSession.IsValid())
172         Объявляет — TArray<TSharedPtr<ISessionInfo>> Sessions;
173         Вызывает SessionManager->GetSessions(Sessions)
174         Перебор — for (const TSharedPtr<ISessionInfo>& Session : Sessions)
176           Если (Session->GetSessionId() == FApp::GetSessionId())
178             Вызывает SessionManager->SelectSession(Session)
179             Записывает в SelectedSession значение Session
180             Выходит из ближайшего цикла или switch — break;
185       Если (SelectedSession.IsValid() && !bWorkersRequested)
187         Вызывает AutomationController->RequestAvailableWorkers(SelectedSession->GetSessionId())
188         Записывает в bWorkersRequested значение true
194 Если (bWaitingForResults && AutomationController->GetTestState() != EAutomationControllerModuleState::Running)
196   Вызывает CompleteTestRun()
199 Возвращает true
```

<a id="sym-333761"></a>

## UAutomationTestToolsetSubsystem::HandleTestsAvailable

Plugins/Experimental/Toolsets/AutomationTestToolset/Source/AutomationTestToolset/Private/AutomationTestToolsetSubsystem.cpp, строка 202 · function

```
void UAutomationTestToolsetSubsystem::HandleTestsAvailable(EAutomationControllerModuleState::Type State)
```

AST · строки 202–212

```
204 Если (State == EAutomationControllerModuleState::Ready)
206   Записывает в bControllerReady значение true
208 Иначе
208   Если (State == EAutomationControllerModuleState::Disabled)
210     Записывает в bControllerReady значение false
```

<a id="sym-333762"></a>

## UAutomationTestToolsetSubsystem::HandleTestsRefreshed

Plugins/Experimental/Toolsets/AutomationTestToolset/Source/AutomationTestToolset/Private/AutomationTestToolsetSubsystem.cpp, строка 214 · function

```
void UAutomationTestToolsetSubsystem::HandleTestsRefreshed()
```

AST · строки 214–232

```
216 Записывает в bControllerReady значение true
218 Если (bDiscoveryRequested)
220   Записывает в bDiscoveryRequested значение false
222   Объявляет — TSharedPtr<AutomationFilterCollection> Filters = MakeShared<AutomationFilterCollection>();
223   Вызывает AutomationController->SetFilter(Filters)
224   Вызывает AutomationController->SetVisibleTestsEnabled(true)
226   Если (PendingDiscoveryResult.IsValid() && !PendingDiscoveryResult->bIsComplete)
228     Вызывает PendingDiscoveryResult->SetValue(TEXT("{\"status\": \"ready\"}"))
229     Вызывает PendingDiscoveryResult.Reset()
```

<a id="sym-333763"></a>

## UAutomationTestToolsetSubsystem::CompleteTestRun

Plugins/Experimental/Toolsets/AutomationTestToolset/Source/AutomationTestToolset/Private/AutomationTestToolsetSubsystem.cpp, строка 234 · function

```
void UAutomationTestToolsetSubsystem::CompleteTestRun()
```

AST · строки 234–254

```
236 Записывает в bWaitingForResults значение false
238 Если (PendingRunResult.IsValid() && !PendingRunResult->bIsComplete)
240   Вызывает PendingRunResult->SetValue(FormatResultsJson(AutomationController, RunningTestNames))
242 Вызывает PendingRunResult.Reset()
247 Если (bRestoreFilterOnComplete && AutomationController.IsValid())
249   Объявляет — TSharedPtr<AutomationFilterCollection> EmptyFilters = MakeShared<AutomationFilterCollection>();
250   Вызывает AutomationController->SetFilter(EmptyFilters)
251   Вызывает AutomationController->SetVisibleTestsEnabled(true)
253 Записывает в bRestoreFilterOnComplete значение false
```

<a id="sym-333764"></a>

## UAutomationTestToolsetSubsystem::CollectLeafReports

Plugins/Experimental/Toolsets/AutomationTestToolset/Source/AutomationTestToolset/Private/AutomationTestToolsetSubsystem.cpp, строка 256 · function

```
void UAutomationTestToolsetSubsystem::CollectLeafReports(const TArray<TSharedPtr<IAutomationReport>> & Reports,TArray<TSharedPtr<IAutomationReport>> & OutLeaves)
```

AST · строки 256–273

```
258 Перебор — for (const TSharedPtr<IAutomationReport>& Report : Reports)
260   Если (!Report.IsValid())
262     Переходит к следующей итерации — continue;
264   Если (!Report->IsParent())
266     Вызывает OutLeaves.Add(Report)
268   Иначе
270     Вызывает CollectLeafReports(Report->GetFilteredChildren(), OutLeaves)
```

<a id="sym-333765"></a>

## UAutomationTestToolsetSubsystem::FormatResultsJson

Plugins/Experimental/Toolsets/AutomationTestToolset/Source/AutomationTestToolset/Private/AutomationTestToolsetSubsystem.cpp, строка 275 · function

```
FString UAutomationTestToolsetSubsystem::FormatResultsJson(const IAutomationControllerManagerPtr & Controller,const TSet<FString> & TestNames)
```

AST · строки 275–345

```
277 Объявляет — const TArray<TSharedPtr<IAutomationReport>>& AllReports = Controller->GetFilteredReports();
279 Объявляет — int32 Passed = 0;
280 Объявляет — int32 Failed = 0;
281 Объявляет — int32 Skipped = 0;
282 Объявляет — float TotalDuration = 0.0f;
284 Объявляет — TArray<TSharedPtr<IAutomationReport>> LeafReports;
285 Вызывает CollectLeafReports(AllReports, LeafReports)
287 Объявляет — TArray<TSharedPtr<FJsonValue>> TestArray;
289 Перебор — for (const TSharedPtr<IAutomationReport>& Report : LeafReports)
291   Если (!Report.IsValid() || !TestNames.Contains(Report->GetFullTestPath()))
293     Переходит к следующей итерации — continue;
296   Объявляет — EAutomationState State = Report->GetState(0, 0);
297   Объявляет — const FAutomationTestResults& Results = Report->GetResults(0, 0);
299   Выбор ветви — switch (State)
301     Ветка EAutomationState::Success
301       Операция — Passed++
301       Выходит из ближайшего цикла или switch — break;
302     Ветка EAutomationState::Fail
302       Операция — Failed++
302       Выходит из ближайшего цикла или switch — break;
303     Ветка EAutomationState::Skipped
303       Операция — Skipped++
303       Выходит из ближайшего цикла или switch — break;
304     Ветка default
304       Выходит из ближайшего цикла или switch — break;
307   Обновляет TotalDuration операцией += с Results.Duration
309   Объявляет — TSharedRef<FJsonObject> TestObject = MakeShared<FJsonObject>();
310   Вызывает TestObject->SetStringField(TEXT("name"), Report->GetFullTestPath())
311   Вызывает TestObject->SetStringField(TEXT("state"), AutomationStateToString(State))
312   Вызывает TestObject->SetNumberField(TEXT("duration"), Results.Duration)
314   Объявляет — TArray<TSharedPtr<FJsonValue>> Errors;
315   Объявляет — TArray<TSharedPtr<FJsonValue>> Warnings;
316   Перебор — for (const FAutomationExecutionEntry& Entry : Results.GetEntries())
318     Если (Entry.Event.Type == EAutomationEventType::Error)
320       Вызывает Errors.Add(MakeShared<FJsonValueString>(Entry.Event.Message))
322     Иначе
322       Если (Entry.Event.Type == EAutomationEventType::Warning)
324         Вызывает Warnings.Add(MakeShared<FJsonValueString>(Entry.Event.Message))
327   Вызывает TestObject->SetArrayField(TEXT("errors"), Errors)
328   Вызывает TestObject->SetArrayField(TEXT("warnings"), Warnings)
330   Вызывает TestArray.Add(MakeShared<FJsonValueObject>(TestObject))
333 Объявляет — TSharedRef<FJsonObject> Root = MakeShared<FJsonObject>();
334 Вызывает Root->SetArrayField(TEXT("tests"), TestArray)
335 Вызывает Root->SetNumberField(TEXT("passed"), Passed)
336 Вызывает Root->SetNumberField(TEXT("failed"), Failed)
337 Вызывает Root->SetNumberField(TEXT("skipped"), Skipped)
338 Вызывает Root->SetNumberField(TEXT("total"), TestArray.Num())
339 Вызывает Root->SetNumberField(TEXT("duration"), TotalDuration)
341 Объявляет — FString OutputString;
342 Объявляет — TSharedRef<TJsonWriter<TCHAR, TPrettyJsonPrintPolicy<TCHAR>>> Writer = TJsonWriterFactory<TCHAR, TPrettyJsonPrintPolicy<TCHAR>>::Create(&OutputString);
343 Вызывает FJsonSerializer::Serialize(Root, Writer)
344 Возвращает OutputString
```

<a id="sym-333766"></a>

## UAutomationTestToolset::DiscoverTests

Plugins/Experimental/Toolsets/AutomationTestToolset/Source/AutomationTestToolset/Public/AutomationTestToolset.h, строка 40 · prototype

```
UToolCallAsyncResultString * UAutomationTestToolset::DiscoverTests(bool bForceRediscover=false)
```

[Разбор связанной реализации](symbols-0334.md#sym-333742)

Комментарий исходника

```
Initialize automation worker discovery and load the test list.
Must be called once before ListTests or RunTests. Takes several seconds
as it discovers the local automation worker and enumerates all registered
tests. Returns an async result that completes with a JSON status object
when tests are available, or an error if discovery fails.
@param bForceRediscover  When true, bypass the cached report tree and re-poll
  workers. Used after reloading Python test modules mid-session.
```

<a id="sym-333767"></a>

## UAutomationTestToolset::ListTests

Plugins/Experimental/Toolsets/AutomationTestToolset/Source/AutomationTestToolset/Public/AutomationTestToolset.h, строка 48 · prototype

```
FString UAutomationTestToolset::ListTests(const FString & NameFilter=TEXT (""),const FString & TagFilter=TEXT (""),int32 Limit=200)
```

[Разбор связанной реализации](symbols-0334.md#sym-333743)

Комментарий исходника

```
List available automation tests. Requires DiscoverTests() to have completed.
Returns a JSON object: {"tests": ["path1", ...], "total": N, "returned": N}.
@param NameFilter  Optional substring filter applied to the test's full path.
@param TagFilter   Optional substring filter applied to the test's tags.
@param Limit       Maximum number of tests to return (0 = unlimited, default 200).
```

<a id="sym-333768"></a>

## UAutomationTestToolset::RunTests

Plugins/Experimental/Toolsets/AutomationTestToolset/Source/AutomationTestToolset/Public/AutomationTestToolset.h, строка 55 · prototype

```
UToolCallAsyncResultString * UAutomationTestToolset::RunTests(const TArray<FString> & TestNames)
```

[Разбор связанной реализации](symbols-0334.md#sym-333744)

Комментарий исходника

```
Run a set of automation tests by name. Requires DiscoverTests() to have completed.
Starts executing the specified tests and returns an async result that
completes with a JSON summary when all tests finish.
@param TestNames  Array of full test paths as returned by ListTests.
```

<a id="sym-333769"></a>

## UAutomationTestToolset::RunTestsByFilter

Plugins/Experimental/Toolsets/AutomationTestToolset/Source/AutomationTestToolset/Public/AutomationTestToolset.h, строка 73 · prototype

```
UToolCallAsyncResultString * UAutomationTestToolset::RunTestsByFilter(const FString & FilterExpression)
```

[Разбор связанной реализации](symbols-0334.md#sym-333745)

Комментарий исходника

```
Run automation tests selected by a filter expression. Requires DiscoverTests()
to have completed. Much faster than RunTests when targeting a large batch
because the engine narrows the report tree in a single pass instead of
running a per-leaf membership check against the requested name list.

Filter syntax (multiple expressions joined by '+'):
  "StartsWith:System.Engine"  prefix match against the full test path
  "^Foo"                       prefix anchor (equivalent to StartsWith:)
  "Bar$"                       suffix anchor
  "Substring"                  bare token matches anywhere in the path
  "Group:Smoke"                expand a named group from
                               AutomationControllerSettings ini Groups

Returns an async result that completes with the same JSON summary as RunTests.
@param FilterExpression  Filter expression as described above.
```

<a id="sym-333770"></a>

## UAutomationTestToolset::GetTestResults

Plugins/Experimental/Toolsets/AutomationTestToolset/Source/AutomationTestToolset/Public/AutomationTestToolset.h, строка 79 · prototype

```
FString UAutomationTestToolset::GetTestResults()
```

[Разбор связанной реализации](symbols-0334.md#sym-333746)

Комментарий исходника

```
Get detailed results for the current or most recent test run.
Requires DiscoverTests() to have completed.
Returns a JSON object with per-test state, duration, errors, and warnings.
```

<a id="sym-333771"></a>

## UAutomationTestToolset::GetTestStatus

Plugins/Experimental/Toolsets/AutomationTestToolset/Source/AutomationTestToolset/Public/AutomationTestToolset.h, строка 86 · prototype

```
FString UAutomationTestToolset::GetTestStatus()
```

[Разбор связанной реализации](symbols-0334.md#sym-333747)

Комментарий исходника

```
Get a lightweight status snapshot of the automation controller.
Requires DiscoverTests() to have completed.
Returns a JSON object with the controller state, enabled test count,
and completion/pass/fail counts.
```

<a id="sym-333772"></a>

## UAutomationTestToolset::StopTests

Plugins/Experimental/Toolsets/AutomationTestToolset/Source/AutomationTestToolset/Public/AutomationTestToolset.h, строка 92 · prototype

```
bool UAutomationTestToolset::StopTests()
```

[Разбор связанной реализации](symbols-0334.md#sym-333748)

Комментарий исходника

```
Stop all currently running tests. Requires DiscoverTests() to have completed.
If a RunTests async result is pending, it will be completed with an error.
@return True if the stop request was issued successfully.
```

<a id="sym-333773"></a>

## FAutomationTestToolsetModule::StartupModule

Plugins/Experimental/Toolsets/AutomationTestToolset/Source/AutomationTestToolset/Public/AutomationTestToolsetModule.h, строка 11 · prototype

```
void FAutomationTestToolsetModule::StartupModule()
```

Реализация для этой записи пока не установлена.

<a id="sym-333774"></a>

## FAutomationTestToolsetModule::ShutdownModule

Plugins/Experimental/Toolsets/AutomationTestToolset/Source/AutomationTestToolset/Public/AutomationTestToolsetModule.h, строка 13 · prototype

```
void FAutomationTestToolsetModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0334.md#sym-333750)

<a id="sym-333775"></a>

## UAutomationTestToolsetSubsystem::Initialize

Plugins/Experimental/Toolsets/AutomationTestToolset/Source/AutomationTestToolset/Public/AutomationTestToolsetSubsystem.h, строка 28 · prototype

```
void UAutomationTestToolsetSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-0334.md#sym-333752)

<a id="sym-333776"></a>

## UAutomationTestToolsetSubsystem::Deinitialize

Plugins/Experimental/Toolsets/AutomationTestToolset/Source/AutomationTestToolset/Public/AutomationTestToolsetSubsystem.h, строка 30 · prototype

```
void UAutomationTestToolsetSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-0334.md#sym-333753)

<a id="sym-333777"></a>

## UAutomationTestToolsetSubsystem::SetToolsetEnabled

Plugins/Experimental/Toolsets/AutomationTestToolset/Source/AutomationTestToolset/Public/AutomationTestToolsetSubsystem.h, строка 33 · prototype

```
void UAutomationTestToolsetSubsystem::SetToolsetEnabled(bool bEnabled)
```

[Разбор связанной реализации](symbols-0334.md#sym-333754)

Комментарий исходника

```
Register or unregister the toolset with UToolsetRegistry at runtime.
```

<a id="sym-333778"></a>

## UAutomationTestToolsetSubsystem::GetAutomationController

Plugins/Experimental/Toolsets/AutomationTestToolset/Source/AutomationTestToolset/Public/AutomationTestToolsetSubsystem.h, строка 36 · function

```
IAutomationControllerManagerPtr UAutomationTestToolsetSubsystem::GetAutomationController() const
```

AST · строки 36–36

```
36 Возвращает AutomationController
```

<a id="sym-333779"></a>

## UAutomationTestToolsetSubsystem::IsControllerReady

Plugins/Experimental/Toolsets/AutomationTestToolset/Source/AutomationTestToolset/Public/AutomationTestToolsetSubsystem.h, строка 39 · function

```
bool UAutomationTestToolsetSubsystem::IsControllerReady() const
```

AST · строки 39–39

```
39 Возвращает bControllerReady
```

<a id="sym-333780"></a>

## UAutomationTestToolsetSubsystem::RequestWorkerDiscovery

Plugins/Experimental/Toolsets/AutomationTestToolset/Source/AutomationTestToolset/Public/AutomationTestToolsetSubsystem.h, строка 43 · prototype

```
void UAutomationTestToolsetSubsystem::RequestWorkerDiscovery()
```

[Разбор связанной реализации](symbols-0334.md#sym-333755)

Комментарий исходника

```
Load SessionServices and begin polling for the local session.
Once found, requests available automation workers.
```

<a id="sym-333781"></a>

## UAutomationTestToolsetSubsystem::SetPendingDiscoveryResult

Plugins/Experimental/Toolsets/AutomationTestToolset/Source/AutomationTestToolset/Public/AutomationTestToolsetSubsystem.h, строка 46 · prototype

```
void UAutomationTestToolsetSubsystem::SetPendingDiscoveryResult(UToolCallAsyncResultString * InResult)
```

[Разбор связанной реализации](symbols-0334.md#sym-333756)

Комментарий исходника

```
Store a pending async result that will resolve when test discovery completes.
```

<a id="sym-333782"></a>

## UAutomationTestToolsetSubsystem::SetPendingRunResult

Plugins/Experimental/Toolsets/AutomationTestToolset/Source/AutomationTestToolset/Public/AutomationTestToolsetSubsystem.h, строка 50 · prototype

```
void UAutomationTestToolsetSubsystem::SetPendingRunResult(UToolCallAsyncResultString * InResult,const TArray<FString> & InTestNames)
```

[Разбор связанной реализации](symbols-0334.md#sym-333757)

Комментарий исходника

```
Store a pending async result for the current test run.
Resolves with results JSON when tests finish.
```

<a id="sym-333783"></a>

## UAutomationTestToolsetSubsystem::GetPendingRunResult

Plugins/Experimental/Toolsets/AutomationTestToolset/Source/AutomationTestToolset/Public/AutomationTestToolsetSubsystem.h, строка 53 · prototype

```
UToolCallAsyncResultString * UAutomationTestToolsetSubsystem::GetPendingRunResult() const
```

[Разбор связанной реализации](symbols-0334.md#sym-333758)

Комментарий исходника

```
Get the pending run result, if any.
```

<a id="sym-333784"></a>

## UAutomationTestToolsetSubsystem::EnableRunResultPolling

Plugins/Experimental/Toolsets/AutomationTestToolset/Source/AutomationTestToolset/Public/AutomationTestToolsetSubsystem.h, строка 56 · prototype

```
void UAutomationTestToolsetSubsystem::EnableRunResultPolling()
```

[Разбор связанной реализации](symbols-0334.md#sym-333759)

Комментарий исходника

```
Start polling for test completion. Call after RunTests() has started execution.
```

<a id="sym-333785"></a>

## UAutomationTestToolsetSubsystem::SetRestoreFilterOnComplete

Plugins/Experimental/Toolsets/AutomationTestToolset/Source/AutomationTestToolset/Public/AutomationTestToolsetSubsystem.h, строка 62 · function

```
void UAutomationTestToolsetSubsystem::SetRestoreFilterOnComplete(bool bRestore)
```

Выполняет присваивание bRestoreFilterOnComplete из bRestore. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 62–62

```
62 Записывает в bRestoreFilterOnComplete значение bRestore
```

<a id="sym-333786"></a>

## UAutomationTestToolsetSubsystem::GetRunningTestNames

Plugins/Experimental/Toolsets/AutomationTestToolset/Source/AutomationTestToolset/Public/AutomationTestToolsetSubsystem.h, строка 65 · function

```
const TSet<FString> & UAutomationTestToolsetSubsystem::GetRunningTestNames() const
```

Границы Ctags · строки 65–65

```
65 Возвращает RunningTestNames
```

<a id="sym-333787"></a>

## UAutomationTestToolsetSubsystem::FormatResultsJson

Plugins/Experimental/Toolsets/AutomationTestToolset/Source/AutomationTestToolset/Public/AutomationTestToolsetSubsystem.h, строка 68 · prototype

```
FString UAutomationTestToolsetSubsystem::FormatResultsJson(const IAutomationControllerManagerPtr & Controller,const TSet<FString> & TestNames)
```

[Разбор связанной реализации](symbols-0334.md#sym-333765)

Комментарий исходника

```
Build a JSON results string for the given test names from the controller's report tree.
```

<a id="sym-333788"></a>

## UAutomationTestToolsetSubsystem::CollectLeafReports

Plugins/Experimental/Toolsets/AutomationTestToolset/Source/AutomationTestToolset/Public/AutomationTestToolsetSubsystem.h, строка 71 · prototype

```
void UAutomationTestToolsetSubsystem::CollectLeafReports(const TArray<TSharedPtr<IAutomationReport>> & Reports,TArray<TSharedPtr<IAutomationReport>> & OutLeaves)
```

[Разбор связанной реализации](symbols-0334.md#sym-333764)

Комментарий исходника

```
Recursively collect leaf (runnable) reports from a report tree.
```

<a id="sym-333789"></a>

## UAutomationTestToolsetSubsystem::OnTick

Plugins/Experimental/Toolsets/AutomationTestToolset/Source/AutomationTestToolset/Public/AutomationTestToolsetSubsystem.h, строка 77 · prototype

```
bool UAutomationTestToolsetSubsystem::OnTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0334.md#sym-333760)

<a id="sym-333790"></a>

## UAutomationTestToolsetSubsystem::HandleTestsAvailable

Plugins/Experimental/Toolsets/AutomationTestToolset/Source/AutomationTestToolset/Public/AutomationTestToolsetSubsystem.h, строка 79 · prototype

```
void UAutomationTestToolsetSubsystem::HandleTestsAvailable(EAutomationControllerModuleState::Type State)
```

[Разбор связанной реализации](symbols-0334.md#sym-333761)

<a id="sym-333791"></a>

## UAutomationTestToolsetSubsystem::HandleTestsRefreshed

Plugins/Experimental/Toolsets/AutomationTestToolset/Source/AutomationTestToolset/Public/AutomationTestToolsetSubsystem.h, строка 81 · prototype

```
void UAutomationTestToolsetSubsystem::HandleTestsRefreshed()
```

[Разбор связанной реализации](symbols-0334.md#sym-333762)

<a id="sym-333792"></a>

## UAutomationTestToolsetSubsystem::CompleteTestRun

Plugins/Experimental/Toolsets/AutomationTestToolset/Source/AutomationTestToolset/Public/AutomationTestToolsetSubsystem.h, строка 83 · prototype

```
void UAutomationTestToolsetSubsystem::CompleteTestRun()
```

[Разбор связанной реализации](symbols-0334.md#sym-333763)

<a id="sym-333793"></a>

## TEST_METHOD

Plugins/Experimental/Toolsets/AutomationTestToolset/Source/AutomationTestToolsetTests/Private/AutomationTestToolsetTests.cpp, строка 14 · function

```
TEST_METHOD(DiscoverTests_ReturnsAsyncResult)
```

AST · строки 14–18

```
16 Объявляет — UToolCallAsyncResultString* Result = UAutomationTestToolset::DiscoverTests();
17 Вызывает ASSERT_THAT(IsNotNull(Result))
```

<a id="sym-333794"></a>

## TEST_METHOD

Plugins/Experimental/Toolsets/AutomationTestToolset/Source/AutomationTestToolsetTests/Private/AutomationTestToolsetTests.cpp, строка 20 · function

```
TEST_METHOD(DiscoverTests_SecondCallReturnsReadyImmediately)
```

AST · строки 20–34

```
23 Объявляет — UToolCallAsyncResultString* First = UAutomationTestToolset::DiscoverTests();
24 Вызывает ASSERT_THAT(IsNotNull(First))
27 Если (First->bIsComplete && First->Error.IsEmpty())
29   Объявляет — UToolCallAsyncResultString* Second = UAutomationTestToolset::DiscoverTests();
30   Вызывает ASSERT_THAT(IsNotNull(Second))
31   Вызывает ASSERT_THAT(IsTrue(Second->bIsComplete))
32   Вызывает ASSERT_THAT(IsTrue(Second->Error.IsEmpty()))
```

<a id="sym-333795"></a>

## TEST_METHOD

Plugins/Experimental/Toolsets/AutomationTestToolset/Source/AutomationTestToolsetTests/Private/AutomationTestToolsetTests.cpp, строка 38 · function

```
TEST_METHOD(ListTests_ReturnsJsonWithTestsArray)
```

AST · строки 38–44

```
40 Объявляет — const FString Result = UAutomationTestToolset::ListTests();
41 Вызывает ASSERT_THAT(IsTrue(Result.Contains(TEXT("\"tests\""))))
42 Вызывает ASSERT_THAT(IsTrue(Result.Contains(TEXT("\"total\""))))
43 Вызывает ASSERT_THAT(IsTrue(Result.Contains(TEXT("\"returned\""))))
```

<a id="sym-333796"></a>

## TEST_METHOD

Plugins/Experimental/Toolsets/AutomationTestToolset/Source/AutomationTestToolsetTests/Private/AutomationTestToolsetTests.cpp, строка 46 · function

```
TEST_METHOD(ListTests_NameFilterReducesResults)
```

AST · строки 46–53

```
48 Объявляет — const FString AllTests = UAutomationTestToolset::ListTests(TEXT(""), TEXT(""), 0);
49 Объявляет — const FString Filtered = UAutomationTestToolset::ListTests(TEXT("AutomationTestToolset"), TEXT(""), 0);
52 Вызывает ASSERT_THAT(IsTrue(Filtered.Len() <= AllTests.Len()))
```

<a id="sym-333797"></a>

## TEST_METHOD

Plugins/Experimental/Toolsets/AutomationTestToolset/Source/AutomationTestToolsetTests/Private/AutomationTestToolsetTests.cpp, строка 55 · function

```
TEST_METHOD(ListTests_LimitCapsResults)
```

AST · строки 55–60

```
57 Объявляет — const FString Result = UAutomationTestToolset::ListTests(TEXT(""), TEXT(""), 2);
59 Вызывает ASSERT_THAT(IsTrue(Result.Contains(TEXT("\"returned\": 2")) || Result.Contains(TEXT("\"returned\": 1")) || Result.Contains(TEXT("\"returned\": 0"))))
```

<a id="sym-333798"></a>

## TEST_METHOD

Plugins/Experimental/Toolsets/AutomationTestToolset/Source/AutomationTestToolsetTests/Private/AutomationTestToolsetTests.cpp, строка 64 · function

```
TEST_METHOD(GetTestStatus_ReturnsJsonWithState)
```

AST · строки 64–72

```
66 Объявляет — const FString Result = UAutomationTestToolset::GetTestStatus();
67 Вызывает ASSERT_THAT(IsTrue(Result.Contains(TEXT("\"state\""))))
68 Вызывает ASSERT_THAT(IsTrue(Result.Contains(TEXT("\"numEnabled\""))))
69 Вызывает ASSERT_THAT(IsTrue(Result.Contains(TEXT("\"numComplete\""))))
70 Вызывает ASSERT_THAT(IsTrue(Result.Contains(TEXT("\"numPassed\""))))
71 Вызывает ASSERT_THAT(IsTrue(Result.Contains(TEXT("\"numFailed\""))))
```

<a id="sym-333799"></a>

## TEST_METHOD

Plugins/Experimental/Toolsets/AutomationTestToolset/Source/AutomationTestToolsetTests/Private/AutomationTestToolsetTests.cpp, строка 76 · function

```
TEST_METHOD(GetTestResults_ReturnsJsonWithTestsArray)
```

AST · строки 76–83

```
78 Объявляет — const FString Result = UAutomationTestToolset::GetTestResults();
79 Вызывает ASSERT_THAT(IsTrue(Result.Contains(TEXT("\"tests\""))))
80 Вызывает ASSERT_THAT(IsTrue(Result.Contains(TEXT("\"passed\""))))
81 Вызывает ASSERT_THAT(IsTrue(Result.Contains(TEXT("\"failed\""))))
82 Вызывает ASSERT_THAT(IsTrue(Result.Contains(TEXT("\"total\""))))
```

<a id="sym-333800"></a>

## TEST_METHOD

Plugins/Experimental/Toolsets/AutomationTestToolset/Source/AutomationTestToolsetTests/Private/AutomationTestToolsetTests.cpp, строка 87 · function

```
TEST_METHOD(RunTests_EmptyArrayReturnsError)
```

AST · строки 87–93

```
89 Объявляет — UToolCallAsyncResultString* Result = UAutomationTestToolset::RunTests({});
90 Вызывает ASSERT_THAT(IsNotNull(Result))
91 Вызывает ASSERT_THAT(IsTrue(Result->bIsComplete))
92 Вызывает ASSERT_THAT(IsTrue(!Result->Error.IsEmpty()))
```

<a id="sym-333801"></a>

## TEST_METHOD

Plugins/Experimental/Toolsets/AutomationTestToolset/Source/AutomationTestToolsetTests/Private/AutomationTestToolsetTests.cpp, строка 97 · function

```
TEST_METHOD(Subsystem_IsAvailable)
```

AST · строки 97–102

```
99 Объявляет — UAutomationTestToolsetSubsystem* Subsystem = GEditor->GetEditorSubsystem<UAutomationTestToolsetSubsystem>();
100 Вызывает ASSERT_THAT(IsNotNull(Subsystem))
101 Вызывает ASSERT_THAT(IsTrue(Subsystem->GetAutomationController().IsValid()))
```

<a id="sym-333802"></a>

## UChaosClothAssetConversionSkill::UChaosClothAssetConversionSkill

Plugins/Experimental/Toolsets/ChaosClothAssetToolset/Source/ChaosClothAssetToolset/Private/ChaosClothAsset/ChaosClothAssetConversionSkill.h, строка 20 · function

```
UChaosClothAssetConversionSkill::UChaosClothAssetConversionSkill()
```

AST · строки 20–42

```
22 Записывает в Description значение TEXT("Convert a legacy UClothingAssetCommon on a SkeletalMesh into a new UChaosClothAsset, then bind it to skeletal mesh sections.")
23 Записывает в Instructions значение TEXT( "Workflow to convert legacy Chaos cloth to the new ChaosClothAsset format:\n" "1. Call ListClothingAssets(SkeletalMeshPath) and locate entries where " "bRequiresMatchingLodIndex == false (those are legacy UClothingAssetCommon).\n" "2. For each legacy asset, call ConvertClothingAssetCommonToChaosClothAsset(" "SkeletalMeshPath, ClothingAssetName, OutputPackagePath, AssetName). " "Pass OutputPackagePath as a content folder like \"/Game/Cloth/\" and AssetName " "as an empty string to use the default \"CA_Converted_<source>\" name.\n" "3. The returned path points to a new UChaosClothAsset. Its embedded Dataflow graph " "has been baked from the legacy config; the source UClothingAssetCommon is referenced " "by the ClothingAssetImport node. Use that node's Reimport button to refresh the " "geometry after edits to the legacy asset.\n" "4. To bind the new asset to skeletal mesh sections, call CreateClothingAsset(" "SkeletalMeshPath, NewClothAssetPath) to attach it, then AssignClothingToSection(...) " "for each desired LOD/section. Pass ClothingLodIndex equal to LodIndex because " "UChaosClothAsset-derived assets have bRequiresMatchingLodIndex == true.\n" "5. Optionally call RemoveClothingFromSection(...) to unbind the legacy clothing " "once the new binding has been validated." )
```

<a id="sym-333803"></a>

## FChaosClothAssetToolsetModule::StartupModule

Plugins/Experimental/Toolsets/ChaosClothAssetToolset/Source/ChaosClothAssetToolset/Private/ChaosClothAsset/ChaosClothAssetToolsetModule.cpp, строка 12 · function

```
void FChaosClothAssetToolsetModule::StartupModule()
```

AST · строки 12–15

```
14 Вызывает UToolsetRegistry::RegisterToolsetClass(UChaosClothAssetToolset::StaticClass())
```

<a id="sym-333804"></a>

## FChaosClothAssetToolsetModule::ShutdownModule

Plugins/Experimental/Toolsets/ChaosClothAssetToolset/Source/ChaosClothAssetToolset/Private/ChaosClothAsset/ChaosClothAssetToolsetModule.cpp, строка 17 · function

```
void FChaosClothAssetToolsetModule::ShutdownModule()
```

AST · строки 17–20

```
19 Вызывает UToolsetRegistry::UnregisterToolsetClass(UChaosClothAssetToolset::StaticClass())
```

<a id="sym-333805"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/Toolsets/ChaosClothAssetToolset/Source/ChaosClothAssetToolset/Private/ChaosClothAsset/ChaosClothAssetToolsetModule.cpp, строка 23 · prototype

```
IMPLEMENT_MODULE(FChaosClothAssetToolsetModule,ChaosClothAssetToolset)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-333806"></a>

## UE::ClothAssetToolset::Private::RaiseError

Plugins/Experimental/Toolsets/ChaosClothAssetToolset/Source/ChaosClothAssetToolset/Private/ChaosClothAsset/ClothAssetToolset.cpp, строка 25 · function

```
void UE::ClothAssetToolset::Private::RaiseError(const FString & Message)
```

AST · строки 25–28

```
27 Вызывает UKismetSystemLibrary::RaiseScriptError(FString::Printf(TEXT("ClothAssetToolset: %s"), *Message))
```

<a id="sym-333807"></a>

## UChaosClothAssetToolset::CreateClothingAsset

Plugins/Experimental/Toolsets/ChaosClothAssetToolset/Source/ChaosClothAssetToolset/Private/ChaosClothAsset/ClothAssetToolset.cpp, строка 32 · function

```
TArray<FString> UChaosClothAssetToolset::CreateClothingAsset(const FString & SkeletalMeshPath,const FString & ChaosClothAssetPath)
```

AST · строки 32–94

```
35 Объявляет — using namespace UE::ClothAssetToolset::Private;
37 Объявляет — TArray<FString> Result;
39 Объявляет — USkeletalMesh* Mesh = Cast<USkeletalMesh>(FSoftObjectPath(SkeletalMeshPath).TryLoad());
40 Если (!Mesh)
42   Вызывает RaiseError(FString::Printf(TEXT("Failed to load skeletal mesh '%s'"), *SkeletalMeshPath))
43   Возвращает Result
46 Объявляет — UChaosClothAssetBase* ClothAsset = Cast<UChaosClothAssetBase>(FSoftObjectPath(ChaosClothAssetPath).TryLoad());
47 Если (!ClothAsset)
49   Вызывает RaiseError(FString::Printf(TEXT("Failed to load ChaosClothAsset '%s'"), *ChaosClothAssetPath))
50   Возвращает Result
53 Объявляет — FClothingSystemEditorInterfaceModule& ClothingEditorModule = FModuleManager::LoadModuleChecked<FClothingSystemEditorInterfaceModule>("ClothingSystemEditorInterface");
56 Объявляет — UClothingAssetFactoryBase* Factory = nullptr;
57 Перебор — for (UClothingAssetFactoryBase* Candidate : ClothingEditorModule.GetClothingAssetFactories())
59   Если (Candidate && Candidate->GetSupportedSourceAssetType() == UChaosClothAssetBase::StaticClass())
61     Записывает в Factory значение Candidate
62     Выходит из ближайшего цикла или switch — break;
66 Если (!Factory)
68   Вызывает RaiseError(TEXT("No clothing asset factory found that supports UChaosClothAssetBase."))
69   Возвращает Result
72 Объявляет — FScopedTransaction Transaction( NSLOCTEXT("ChaosClothAssetToolset", "CreateClothingAsset", "Create ChaosCloth Asset"));
74 Вызывает Mesh->Modify()
76 Объявляет — TArray<UClothingAssetBase*> CreatedAssets = Factory->CreateFromSourceAsset(Mesh, ClothAsset);
77 Если (CreatedAssets.IsEmpty())
79   Вызывает RaiseError(TEXT("Factory returned no clothing assets."))
80   Возвращает Result
83 Вызывает Result.Reserve(CreatedAssets.Num())
84 Перебор — for (UClothingAssetBase* Asset : CreatedAssets)
86   Если (Asset)
88     Вызывает Mesh->AddClothingAsset(Asset)
89     Вызывает Result.Add(Asset->GetName())
93 Возвращает Result
```

<a id="sym-333808"></a>

## UChaosClothAssetToolset::AssignClothingToSection

Plugins/Experimental/Toolsets/ChaosClothAssetToolset/Source/ChaosClothAssetToolset/Private/ChaosClothAsset/ClothAssetToolset.cpp, строка 96 · function

```
bool UChaosClothAssetToolset::AssignClothingToSection(const FString & SkeletalMeshPath,const FString & ClothingAssetName,int32 LodIndex,int32 SectionIndex,int32 ClothingLodIndex)
```

AST · строки 96–129

```
99 Объявляет — using namespace UE::ClothAssetToolset::Private;
100 Объявляет — USkeletalMesh* Mesh = Cast<USkeletalMesh>(FSoftObjectPath(SkeletalMeshPath).TryLoad());
101 Если (!Mesh)
103   Вызывает RaiseError(FString::Printf(TEXT("Failed to load skeletal mesh '%s'"), *SkeletalMeshPath))
104   Возвращает false
107 Объявляет — UClothingAssetBase* Asset = nullptr;
108 Перебор — for (UClothingAssetBase* Candidate : Mesh->GetMeshClothingAssets())
110   Если (Candidate && Candidate->GetName() == ClothingAssetName)
112     Записывает в Asset значение Candidate
113     Выходит из ближайшего цикла или switch — break;
117 Если (!Asset)
119   Вызывает RaiseError(FString::Printf(TEXT("No clothing asset found with name '%s'"), *ClothingAssetName))
120   Возвращает false
122 Объявляет — FString ErrorMessage;
123 Объявляет — const bool bSuccess = FSkeletalMeshClothingSystemUtilities::AssignClothingToSection(Mesh, Asset, LodIndex, SectionIndex, ClothingLodIndex, &ErrorMessage);
124 Если (!bSuccess && !ErrorMessage.IsEmpty())
126   Вызывает RaiseError(ErrorMessage)
128 Возвращает bSuccess
```

<a id="sym-333809"></a>

## UChaosClothAssetToolset::RemoveClothingFromSection

Plugins/Experimental/Toolsets/ChaosClothAssetToolset/Source/ChaosClothAssetToolset/Private/ChaosClothAsset/ClothAssetToolset.cpp, строка 131 · function

```
bool UChaosClothAssetToolset::RemoveClothingFromSection(const FString & SkeletalMeshPath,int32 LodIndex,int32 SectionIndex)
```

AST · строки 131–143

```
134 Объявляет — using namespace UE::ClothAssetToolset::Private;
135 Объявляет — USkeletalMesh* Mesh = Cast<USkeletalMesh>(FSoftObjectPath(SkeletalMeshPath).TryLoad());
136 Объявляет — FString ErrorMessage;
137 Объявляет — const bool bSuccess = FSkeletalMeshClothingSystemUtilities::RemoveClothingFromSection(Mesh, LodIndex, SectionIndex, &ErrorMessage);
138 Если (!bSuccess && !ErrorMessage.IsEmpty())
140   Вызывает RaiseError(ErrorMessage)
142 Возвращает bSuccess
```

<a id="sym-333810"></a>

## UChaosClothAssetToolset::ListClothingAssets

Plugins/Experimental/Toolsets/ChaosClothAssetToolset/Source/ChaosClothAssetToolset/Private/ChaosClothAsset/ClothAssetToolset.cpp, строка 145 · function

```
TArray<FClothingAssetInfo> UChaosClothAssetToolset::ListClothingAssets(const FString & SkeletalMeshPath)
```

AST · строки 145–170

```
147 Объявляет — TArray<FClothingAssetInfo> Result;
149 Объявляет — const USkeletalMesh* Mesh = Cast<USkeletalMesh>(FSoftObjectPath(SkeletalMeshPath).TryLoad());
150 Если (!Mesh)
152   Возвращает Result
155 Перебор — for (const UClothingAssetBase* Asset : Mesh->GetMeshClothingAssets())
157   Если (Asset)
159     Объявляет — FClothingAssetInfo& Info = Result.AddDefaulted_GetRef();
160     Записывает в Info.AssetName значение Asset->GetName()
161     Если (const UClothingAssetCommon* AssetCommon = Cast<UClothingAssetCommon>(Asset))
163       Записывает в Info.bRequiresMatchingLodIndex значение false
164       Записывает в Info.NumClothingLods значение AssetCommon->GetNumLods()
169 Возвращает Result
```

<a id="sym-333811"></a>

## UChaosClothAssetToolset::GetSectionClothing

Plugins/Experimental/Toolsets/ChaosClothAssetToolset/Source/ChaosClothAssetToolset/Private/ChaosClothAsset/ClothAssetToolset.cpp, строка 172 · function

```
FString UChaosClothAssetToolset::GetSectionClothing(const FString & SkeletalMeshPath,int32 LodIndex,int32 SectionIndex)
```

AST · строки 172–190

```
175 Объявляет — using namespace UE::ClothAssetToolset::Private;
177 Объявляет — FString Result;
178 Объявляет — const USkeletalMesh* Mesh = Cast<USkeletalMesh>(FSoftObjectPath(SkeletalMeshPath).TryLoad());
179 Если (!Mesh)
181   Вызывает RaiseError(FString::Printf(TEXT("Failed to load skeletal mesh '%s'"), *SkeletalMeshPath))
182   Возвращает Result
185 Если (const UClothingAssetBase* Asset = Mesh->GetSectionClothingAsset(LodIndex, SectionIndex))
187   Записывает в Result значение Asset->GetName()
189 Возвращает Result
```

<a id="sym-333812"></a>

## UChaosClothAssetToolset::ConvertClothingAssetCommonToChaosClothAsset

Plugins/Experimental/Toolsets/ChaosClothAssetToolset/Source/ChaosClothAssetToolset/Private/ChaosClothAsset/ClothAssetToolset.cpp, строка 192 · function

```
FString UChaosClothAssetToolset::ConvertClothingAssetCommonToChaosClothAsset(const FString & SkeletalMeshPath,const FString & ClothingAssetName,const FString & OutputPackagePath,const FString & AssetName)
```

AST · строки 192–250

```
198 Объявляет — using namespace UE::ClothAssetToolset::Private;
200 Объявляет — const USkeletalMesh* const Mesh = Cast<USkeletalMesh>(FSoftObjectPath(SkeletalMeshPath).TryLoad());
201 Если (!Mesh)
203   Вызывает RaiseError(FString::Printf(TEXT("Failed to load skeletal mesh '%s'"), *SkeletalMeshPath))
204   Возвращает FString()
207 Объявляет — const UClothingAssetCommon* SourceAsset = nullptr;
208 Перебор — for (const UClothingAssetBase* Candidate : Mesh->GetMeshClothingAssets())
210   Если (Candidate && Candidate->GetName() == ClothingAssetName)
212     Если (Candidate->IsA<UChaosClothAssetBase>())
214       Вызывает RaiseError(FString::Printf( TEXT("Clothing asset '%s' is already a UChaosClothAsset-derived type; nothing to convert."), *ClothingAssetName))
217       Возвращает FString()
219     Записывает в SourceAsset значение Cast<UClothingAssetCommon>(Candidate)
220     Выходит из ближайшего цикла или switch — break;
224 Если (!SourceAsset)
226   Вызывает RaiseError(FString::Printf( TEXT("No legacy UClothingAssetCommon named '%s' found on '%s'."), *ClothingAssetName, *SkeletalMeshPath))
229   Возвращает FString()
232 Если (OutputPackagePath.IsEmpty())
234   Вызывает RaiseError(TEXT("OutputPackagePath must not be empty."))
235   Возвращает FString()
238 Объявляет — const UE::Chaos::ClothAsset::FLegacyClothingConverterResult Result = UE::Chaos::ClothAsset::FLegacyClothingConverter::Convert(SourceAsset, OutputPackagePath, AssetName);
241 Если (!Result.CreatedAsset)
243   Вызывает RaiseError(Result.ErrorText.IsEmpty() ? TEXT("Conversion failed for unknown reasons.") : Result.ErrorText.ToString())
246   Возвращает FString()
249 Возвращает Result.CreatedAssetPath
```

<a id="sym-333813"></a>

## UChaosClothAssetToolset::CreateClothingAsset

Plugins/Experimental/Toolsets/ChaosClothAssetToolset/Source/ChaosClothAssetToolset/Private/ChaosClothAsset/ClothAssetToolset.h, строка 56 · prototype

```
TArray<FString> UChaosClothAssetToolset::CreateClothingAsset(const FString & SkeletalMeshPath,const FString & ChaosClothAssetPath)
```

[Разбор связанной реализации](symbols-0334.md#sym-333807)

Комментарий исходника

```
Creates a UChaosClothAssetSKMClothingAsset from a Chaos Cloth/Outfit Asset and adds it
to the skeletal mesh's clothing asset array, making it available to assign to sections.
@param SkeletalMeshPath Object path to the target USkeletalMesh asset.
@param ChaosClothAssetPath Object path to the source UChaosClothAssetBase (cloth or outfit asset).
@return List of created clothing assets, or empty if failed.
```

<a id="sym-333814"></a>

## UChaosClothAssetToolset::AssignClothingToSection

Plugins/Experimental/Toolsets/ChaosClothAssetToolset/Source/ChaosClothAssetToolset/Private/ChaosClothAsset/ClothAssetToolset.h, строка 76 · prototype

```
bool UChaosClothAssetToolset::AssignClothingToSection(const FString & SkeletalMeshPath,const FString & ClothingAssetName,int32 LodIndex,int32 SectionIndex,int32 ClothingLodIndex)
```

[Разбор связанной реализации](symbols-0334.md#sym-333808)

Комментарий исходника

```
Binds a clothing asset to a specific LOD and section on the skeletal mesh.
Mirrors the SkeletalMesh Editor's "Apply Clothing Data" action.
Any clothing already bound to the section is unbound first.
@param SkeletalMeshPath Object path to the target USkeletalMesh asset.
@param ClothingAssetName Name of the Clothing Asset on the mesh
   (e.g., from CreateClothingAsset or ListClothingAssets).
@param LodIndex Skeletal mesh LOD index to bind to.
@param SectionIndex Section index within the LOD to bind to.
@param ClothingLodIndex LOD index within the clothing asset to bind.
   For ChaosClothAsset-derived types (bRequiresMatchingLodIndex == true in ListClothingAssets),
   pass the same value as LodIndex. For UClothingAssetCommon, pass the desired clothing LOD
   (0 to NumClothingLods-1 as reported by ListClothingAssets).
@return True if the binding succeeded.
```

<a id="sym-333815"></a>

## UChaosClothAssetToolset::RemoveClothingFromSection

Plugins/Experimental/Toolsets/ChaosClothAssetToolset/Source/ChaosClothAssetToolset/Private/ChaosClothAsset/ClothAssetToolset.h, строка 92 · prototype

```
bool UChaosClothAssetToolset::RemoveClothingFromSection(const FString & SkeletalMeshPath,int32 LodIndex,int32 SectionIndex)
```

[Разбор связанной реализации](symbols-0334.md#sym-333809)

Комментарий исходника

```
Removes the clothing binding from a specific LOD section on the skeletal mesh.
Mirrors the SkeletalMesh Editor's "Remove Clothing Data" action.
@param SkeletalMeshPath Object path to the target USkeletalMesh asset.
@param LodIndex Skeletal mesh LOD index.
@param SectionIndex Section index within the LOD.
@return True if a binding was found and removed.
```

<a id="sym-333816"></a>

## UChaosClothAssetToolset::ListClothingAssets

Plugins/Experimental/Toolsets/ChaosClothAssetToolset/Source/ChaosClothAssetToolset/Private/ChaosClothAsset/ClothAssetToolset.h, строка 107 · prototype

```
TArray<FClothingAssetInfo> UChaosClothAssetToolset::ListClothingAssets(const FString & SkeletalMeshPath)
```

[Разбор связанной реализации](symbols-0334.md#sym-333810)

Комментарий исходника

```
Returns information about all Clothing Assets on a skeletal mesh.
Use AssetName with AssignClothingToSection.
Check bRequiresMatchingLodIndex to determine how to supply ClothingLodIndex:
  - true  (ChaosClothAsset): pass the same value as LodIndex
  - false (UClothingAssetCommon): pass any value in [0, NumClothingLods-1]
@param SkeletalMeshPath Object path to the target USkeletalMesh asset.
@return Array of clothing asset info structs.
```

<a id="sym-333817"></a>

## UChaosClothAssetToolset::GetSectionClothing

Plugins/Experimental/Toolsets/ChaosClothAssetToolset/Source/ChaosClothAssetToolset/Private/ChaosClothAsset/ClothAssetToolset.h, строка 117 · prototype

```
FString UChaosClothAssetToolset::GetSectionClothing(const FString & SkeletalMeshPath,int32 LodIndex,int32 SectionIndex)
```

[Разбор связанной реализации](symbols-0334.md#sym-333811)

Комментарий исходника

```
Returns the name of clothing bound for a specific LOD section (if any).
@param SkeletalMeshPath Object path to the target USkeletalMesh asset.
@param LodIndex Skeletal mesh LOD index.
@param SectionIndex Section index within the LOD.
@return The name of the clothing asset, or empty if none bound.
```

<a id="sym-333818"></a>

## UChaosClothAssetToolset::ConvertClothingAssetCommonToChaosClothAsset

Plugins/Experimental/Toolsets/ChaosClothAssetToolset/Source/ChaosClothAssetToolset/Private/ChaosClothAsset/ClothAssetToolset.h, строка 133 · prototype

```
FString UChaosClothAssetToolset::ConvertClothingAssetCommonToChaosClothAsset(const FString & SkeletalMeshPath,const FString & ClothingAssetName,const FString & OutputPackagePath,const FString & AssetName)
```

[Разбор связанной реализации](symbols-0334.md#sym-333812)

Комментарий исходника

```
Converts a legacy UClothingAssetCommon (the cloth asset created via UChaosClothingSimulationFactory)
into a new UChaosClothAsset whose embedded Dataflow graph mirrors the legacy UChaosClothConfig and
UChaosClothSharedSimConfig values, with one WeightMap node per legacy weight map.
@param SkeletalMeshPath  Object path to the USkeletalMesh that owns the legacy clothing asset.
@param ClothingAssetName Name of the UClothingAssetCommon on the mesh (from ListClothingAssets).
@param OutputPackagePath Folder where the new asset should be created (e.g. "/Game/Cloth/").
@param AssetName         Name of the new asset; empty for default ("CA_Converted_<source>").
@return Object path of the new UChaosClothAsset; empty on failure.
```

<a id="sym-333819"></a>

## UE::ConfigSettingsToolset::Private::RaiseError

Plugins/Experimental/Toolsets/ConfigSettingsToolset/Source/ConfigSettingsToolset/Private/ConfigSettingsToolset.cpp, строка 24 · function

```
void UE::ConfigSettingsToolset::Private::RaiseError(const FString & Message)
```

AST · строки 24–27

```
26 Вызывает UKismetSystemLibrary::RaiseScriptError(FString::Printf(TEXT("ConfigSettingsToolset: %s"), *Message))
```

<a id="sym-333820"></a>

## UE::ConfigSettingsToolset::Private::GetSettingsModule

Plugins/Experimental/Toolsets/ConfigSettingsToolset/Source/ConfigSettingsToolset/Private/ConfigSettingsToolset.cpp, строка 29 · function

```
ISettingsModule * UE::ConfigSettingsToolset::Private::GetSettingsModule()
```

AST · строки 29–32

```
31 Возвращает FModuleManager::GetModulePtr<ISettingsModule>("Settings")
```

<a id="sym-333821"></a>

## UE::ConfigSettingsToolset::Private::CheckDefaultConfigWritable

Plugins/Experimental/Toolsets/ConfigSettingsToolset/Source/ConfigSettingsToolset/Private/ConfigSettingsToolset.cpp, строка 37 · function

```
bool UE::ConfigSettingsToolset::Private::CheckDefaultConfigWritable(const UObject * SettingsObject)
```

AST · строки 37–71

```
39 Если (!SettingsObject->GetClass()->HasAnyClassFlags(CLASS_DefaultConfig))
41   Возвращает true
44 Объявляет — const FString ConfigPath = FPaths::ConvertRelativePathToFull( SettingsObject->GetDefaultConfigFilename());
47 Объявляет — ISourceControlModule& SCModule = ISourceControlModule::Get();
48 Если (SCModule.IsEnabled())
50   Объявляет — ISourceControlProvider& Provider = SCModule.GetProvider();
51   Объявляет — FSourceControlStatePtr State = Provider.GetState(ConfigPath, EStateCacheUsage::ForceUpdate);
52   Если (State.IsValid() && State->IsSourceControlled() && !State->IsCheckedOut() && !State->IsAdded())
54     Вызывает RaiseError(FString::Printf( TEXT("'%s' is stored in a default config file that is not checked out in source control. " "Check out '%s' before editing this setting."), *FPaths::GetCleanFilename(ConfigPath), *ConfigPath))
58     Возвращает false
61 Иначе
61   Если (IFileManager::Get().IsReadOnly(*ConfigPath))
63     Вызывает RaiseError(FString::Printf( TEXT("'%s' is stored in a read-only default config file. " "Make '%s' writable before editing this setting."), *FPaths::GetCleanFilename(ConfigPath), *ConfigPath))
67     Возвращает false
70 Возвращает true
```

<a id="sym-333822"></a>

## UConfigSettingsToolset::FindSection

Plugins/Experimental/Toolsets/ConfigSettingsToolset/Source/ConfigSettingsToolset/Private/ConfigSettingsToolset.cpp, строка 78 · function

```
TSharedPtr<ISettingsSection> UConfigSettingsToolset::FindSection(const FString & ContainerName,const FString & CategoryName,const FString & SectionName)
```

AST · строки 78–99

```
83 Объявляет — ISettingsModule* SettingsModule = UE::ConfigSettingsToolset::Private::GetSettingsModule();
84 Если (!SettingsModule)
86   Возвращает nullptr
88 Объявляет — TSharedPtr<ISettingsContainer> Container = SettingsModule->GetContainer(FName(*ContainerName));
89 Если (!Container.IsValid())
91   Возвращает nullptr
93 Объявляет — TSharedPtr<ISettingsCategory> Category = Container->GetCategory(FName(*CategoryName));
94 Если (!Category.IsValid())
96   Возвращает nullptr
98 Возвращает Category->GetSection(FName(*SectionName))
```

<a id="sym-333823"></a>

## UConfigSettingsToolset::ListContainers

Plugins/Experimental/Toolsets/ConfigSettingsToolset/Source/ConfigSettingsToolset/Private/ConfigSettingsToolset.cpp, строка 104 · function

```
TArray<FString> UConfigSettingsToolset::ListContainers()
```

AST · строки 104–119

```
106 Объявляет — TArray<FName> Names;
107 Если (ISettingsModule* SettingsModule = UE::ConfigSettingsToolset::Private::GetSettingsModule())
109   Вызывает SettingsModule->GetContainerNames(Names)
111 Объявляет — TArray<FString> Result;
112 Вызывает Result.Reserve(Names.Num())
113 Перебор — for (const FName& Name : Names)
115   Вызывает Result.Add(Name.ToString())
117 Вызывает Result.Sort()
118 Возвращает Result
```

<a id="sym-333824"></a>

## UConfigSettingsToolset::ListCategories

Plugins/Experimental/Toolsets/ConfigSettingsToolset/Source/ConfigSettingsToolset/Private/ConfigSettingsToolset.cpp, строка 121 · function

```
TArray<FString> UConfigSettingsToolset::ListCategories(const FString & ContainerName)
```

AST · строки 121–149

```
123 Объявляет — ISettingsModule* SettingsModule = UE::ConfigSettingsToolset::Private::GetSettingsModule();
124 Если (!SettingsModule)
126   Вызывает UE::ConfigSettingsToolset::Private::RaiseError(TEXT("Settings module is not available."))
127   Возвращает {}
129 Объявляет — TSharedPtr<ISettingsContainer> Container = SettingsModule->GetContainer(FName(*ContainerName));
130 Если (!Container.IsValid())
132   Вызывает UE::ConfigSettingsToolset::Private::RaiseError( FString::Printf(TEXT("Container not found: %s"), *ContainerName))
134   Возвращает {}
136 Объявляет — TArray<TSharedPtr<ISettingsCategory>> Categories;
137 Вызывает Container->GetCategories(Categories)
138 Объявляет — TArray<FString> Result;
139 Вызывает Result.Reserve(Categories.Num())
140 Перебор — for (const TSharedPtr<ISettingsCategory>& Category : Categories)
142   Если (Category.IsValid())
144     Вызывает Result.Add(Category->GetName().ToString())
147 Вызывает Result.Sort()
148 Возвращает Result
```

<a id="sym-333825"></a>

## UConfigSettingsToolset::ListSections

Plugins/Experimental/Toolsets/ConfigSettingsToolset/Source/ConfigSettingsToolset/Private/ConfigSettingsToolset.cpp, строка 151 · function

```
TArray<FString> UConfigSettingsToolset::ListSections(const FString & ContainerName,const FString & CategoryName)
```

AST · строки 151–188

```
155 Объявляет — ISettingsModule* SettingsModule = UE::ConfigSettingsToolset::Private::GetSettingsModule();
156 Если (!SettingsModule)
158   Вызывает UE::ConfigSettingsToolset::Private::RaiseError(TEXT("Settings module is not available."))
159   Возвращает {}
161 Объявляет — TSharedPtr<ISettingsContainer> Container = SettingsModule->GetContainer(FName(*ContainerName));
162 Если (!Container.IsValid())
164   Вызывает UE::ConfigSettingsToolset::Private::RaiseError( FString::Printf(TEXT("Container not found: %s"), *ContainerName))
166   Возвращает {}
168 Объявляет — TSharedPtr<ISettingsCategory> Category = Container->GetCategory(FName(*CategoryName));
169 Если (!Category.IsValid())
171   Вызывает UE::ConfigSettingsToolset::Private::RaiseError( FString::Printf(TEXT("Category not found: %s/%s"), *ContainerName, *CategoryName))
173   Возвращает {}
175 Объявляет — TArray<TSharedPtr<ISettingsSection>> Sections;
176 Вызывает Category->GetSections(Sections)
177 Объявляет — TArray<FString> Result;
178 Вызывает Result.Reserve(Sections.Num())
179 Перебор — for (const TSharedPtr<ISettingsSection>& Section : Sections)
181   Если (Section.IsValid())
183     Вызывает Result.Add(Section->GetName().ToString())
186 Вызывает Result.Sort()
187 Возвращает Result
```

<a id="sym-333826"></a>

## UConfigSettingsToolset::GetSectionSchema

Plugins/Experimental/Toolsets/ConfigSettingsToolset/Source/ConfigSettingsToolset/Private/ConfigSettingsToolset.cpp, строка 193 · function

```
FString UConfigSettingsToolset::GetSectionSchema(const FString & ContainerName,const FString & CategoryName,const FString & SectionName)
```

AST · строки 193–214

```
198 Объявляет — TSharedPtr<ISettingsSection> Section = FindSection(ContainerName, CategoryName, SectionName);
199 Если (!Section.IsValid())
201   Вызывает UE::ConfigSettingsToolset::Private::RaiseError( FString::Printf(TEXT("Section not found: %s/%s/%s"), *ContainerName, *CategoryName, *SectionName))
203   Возвращает FString()
205 Объявляет — UObject* SettingsObject = Section->GetSettingsObject().Get();
206 Если (!SettingsObject)
208   Вызывает UE::ConfigSettingsToolset::Private::RaiseError( FString::Printf(TEXT("Section has no settings object (may use a custom widget): %s/%s/%s"), *ContainerName, *CategoryName, *SectionName))
211   Возвращает FString()
213 Возвращает UToolsetLibrary::ListStructProperties(SettingsObject->GetClass())
```

<a id="sym-333827"></a>

## UConfigSettingsToolset::GetSectionPropertyValues

Plugins/Experimental/Toolsets/ConfigSettingsToolset/Source/ConfigSettingsToolset/Private/ConfigSettingsToolset.cpp, строка 216 · function

```
FString UConfigSettingsToolset::GetSectionPropertyValues(const FString & ContainerName,const FString & CategoryName,const FString & SectionName,const TArray<FString> & PropertyNames)
```

AST · строки 216–244

```
222 Объявляет — TSharedPtr<ISettingsSection> Section = FindSection(ContainerName, CategoryName, SectionName);
223 Если (!Section.IsValid())
225   Вызывает UE::ConfigSettingsToolset::Private::RaiseError( FString::Printf(TEXT("Section not found: %s/%s/%s"), *ContainerName, *CategoryName, *SectionName))
227   Возвращает FString()
229 Объявляет — UObject* SettingsObject = Section->GetSettingsObject().Get();
230 Если (!SettingsObject)
232   Вызывает UE::ConfigSettingsToolset::Private::RaiseError( FString::Printf(TEXT("Section has no settings object (may use a custom widget): %s/%s/%s"), *ContainerName, *CategoryName, *SectionName))
235   Возвращает FString()
237 Объявляет — TArray<FName> Names;
238 Вызывает Names.Reserve(PropertyNames.Num())
239 Перебор — for (const FString& Name : PropertyNames)
241   Вызывает Names.Add(FName(*Name))
243 Возвращает UToolsetLibrary::GetObjectProperties(SettingsObject, Names)
```

<a id="sym-333828"></a>

## UConfigSettingsToolset::SetSectionProperties

Plugins/Experimental/Toolsets/ConfigSettingsToolset/Source/ConfigSettingsToolset/Private/ConfigSettingsToolset.cpp, строка 249 · function

```
bool UConfigSettingsToolset::SetSectionProperties(const FString & ContainerName,const FString & CategoryName,const FString & SectionName,const FString & PropertiesJson)
```

AST · строки 249–339

```
255 Объявляет — TSharedPtr<ISettingsSection> Section = FindSection(ContainerName, CategoryName, SectionName);
256 Если (!Section.IsValid())
258   Вызывает UE::ConfigSettingsToolset::Private::RaiseError( FString::Printf(TEXT("Section not found: %s/%s/%s"), *ContainerName, *CategoryName, *SectionName))
260   Возвращает false
262 Если (!Section->CanEdit())
264   Вызывает UE::ConfigSettingsToolset::Private::RaiseError( FString::Printf(TEXT("Section cannot be edited: %s/%s/%s"), *ContainerName, *CategoryName, *SectionName))
266   Возвращает false
268 Объявляет — UObject* SettingsObject = Section->GetSettingsObject().Get();
269 Если (!SettingsObject)
271   Вызывает UE::ConfigSettingsToolset::Private::RaiseError( FString::Printf(TEXT("Section has no settings object: %s/%s/%s"), *ContainerName, *CategoryName, *SectionName))
273   Возвращает false
275 Если (!UE::ConfigSettingsToolset::Private::CheckDefaultConfigWritable(SettingsObject))
277   Возвращает false
279 Объявляет — TArray<FName> SetPropertyNames;
280 Объявляет — const bool bSetSuccess = UToolsetLibrary::SetObjectProperties(SettingsObject, PropertiesJson, SetPropertyNames, EBypassContainerCheck::No);
281 Если (SetPropertyNames.IsEmpty())
286   Возвращает bSetSuccess
292 Объявляет — const UClass* ObjectClass = SettingsObject->GetClass();
293 Объявляет — const bool bIsDefaultConfig = ObjectClass->HasAnyClassFlags(CLASS_DefaultConfig);
294 Если (!bIsDefaultConfig)
296   Если (!Section->Save())
298     Вызывает UE::ConfigSettingsToolset::Private::RaiseError( FString::Printf(TEXT("Failed to save section: %s/%s/%s"), *ContainerName, *CategoryName, *SectionName))
300     Возвращает false
302   Возвращает bSetSuccess
305 Если (!Section->NotifySectionOnPropertyModified())
307   Вызывает UE::ConfigSettingsToolset::Private::RaiseError( FString::Printf(TEXT("Failed to notify section property modified: %s/%s/%s"), *ContainerName, *CategoryName, *SectionName))
309   Возвращает false
312 Объявляет — IConsoleVariable* NewPropertySavingCVar = IConsoleManager::Get().FindConsoleVariable(TEXT("ini.UseNewPropertySaving"));
313 Объявляет — const bool bCanUsePerPropertySaveForContainers = NewPropertySavingCVar && NewPropertySavingCVar->GetInt() != 0;
315 Перебор — for (const FName& PropertyName : SetPropertyNames)
317   Объявляет — FProperty* Prop = FindFProperty<FProperty>(ObjectClass, PropertyName);
318   Если (ensureAlways(Prop))
320     Если (bCanUsePerPropertySaveForContainers || !(Prop->IsA<FArrayProperty>() || Prop->IsA<FSetProperty>() || Prop->IsA<FMapProperty>()))
323       Вызывает SettingsObject->UpdateSinglePropertyInConfigFile(Prop, SettingsObject->GetDefaultConfigFilename())
325     Иначе
328       Если (!Section->Save())
330         Вызывает UE::ConfigSettingsToolset::Private::RaiseError( FString::Printf(TEXT("Failed to save section: %s/%s/%s"), *ContainerName, *CategoryName, *SectionName))
332         Возвращает false
334       Возвращает bSetSuccess
338 Возвращает bSetSuccess
```

<a id="sym-333829"></a>

## UConfigSettingsToolset::SaveSection

Plugins/Experimental/Toolsets/ConfigSettingsToolset/Source/ConfigSettingsToolset/Private/ConfigSettingsToolset.cpp, строка 341 · function

```
bool UConfigSettingsToolset::SaveSection(const FString & ContainerName,const FString & CategoryName,const FString & SectionName)
```

AST · строки 341–360

```
346 Объявляет — TSharedPtr<ISettingsSection> Section = FindSection(ContainerName, CategoryName, SectionName);
347 Если (!Section.IsValid())
349   Вызывает UE::ConfigSettingsToolset::Private::RaiseError( FString::Printf(TEXT("Section not found: %s/%s/%s"), *ContainerName, *CategoryName, *SectionName))
351   Возвращает false
353 Если (!Section->CanSave())
355   Вызывает UE::ConfigSettingsToolset::Private::RaiseError( FString::Printf(TEXT("Section does not support saving: %s/%s/%s"), *ContainerName, *CategoryName, *SectionName))
357   Возвращает false
359 Возвращает Section->Save()
```

<a id="sym-333830"></a>

## UConfigSettingsToolset::ResetSectionToDefaults

Plugins/Experimental/Toolsets/ConfigSettingsToolset/Source/ConfigSettingsToolset/Private/ConfigSettingsToolset.cpp, строка 362 · function

```
bool UConfigSettingsToolset::ResetSectionToDefaults(const FString & ContainerName,const FString & CategoryName,const FString & SectionName)
```

AST · строки 362–381

```
367 Объявляет — TSharedPtr<ISettingsSection> Section = FindSection(ContainerName, CategoryName, SectionName);
368 Если (!Section.IsValid())
370   Вызывает UE::ConfigSettingsToolset::Private::RaiseError( FString::Printf(TEXT("Section not found: %s/%s/%s"), *ContainerName, *CategoryName, *SectionName))
372   Возвращает false
374 Если (!Section->CanResetDefaults())
376   Вызывает UE::ConfigSettingsToolset::Private::RaiseError( FString::Printf(TEXT("Section does not support reset to defaults: %s/%s/%s"), *ContainerName, *CategoryName, *SectionName))
378   Возвращает false
380 Возвращает Section->ResetDefaults()
```

<a id="sym-333831"></a>

## UConfigSettingsToolset::ListContainers

Plugins/Experimental/Toolsets/ConfigSettingsToolset/Source/ConfigSettingsToolset/Private/ConfigSettingsToolset.h, строка 25 · prototype

```
TArray<FString> UConfigSettingsToolset::ListContainers()
```

[Разбор связанной реализации](symbols-0334.md#sym-333823)

Комментарий исходника

```
Lists the names of all known settings containers, sorted alphabetically.
Common containers are "Editor" and "Project".
@return Sorted array of container names.
```

<a id="sym-333832"></a>

## UConfigSettingsToolset::ListCategories

Plugins/Experimental/Toolsets/ConfigSettingsToolset/Source/ConfigSettingsToolset/Private/ConfigSettingsToolset.h, строка 34 · prototype

```
TArray<FString> UConfigSettingsToolset::ListCategories(const FString & ContainerName)
```

[Разбор связанной реализации](symbols-0334.md#sym-333824)

Комментарий исходника

```
Lists the names of all categories within a settings container, sorted alphabetically.
Raises an error if the container does not exist.
@param ContainerName The name of the container (e.g. "Project").
@return Sorted array of category names.
```

<a id="sym-333833"></a>

## UConfigSettingsToolset::ListSections

Plugins/Experimental/Toolsets/ConfigSettingsToolset/Source/ConfigSettingsToolset/Private/ConfigSettingsToolset.h, строка 44 · prototype

```
TArray<FString> UConfigSettingsToolset::ListSections(const FString & ContainerName,const FString & CategoryName)
```

[Разбор связанной реализации](symbols-0334.md#sym-333825)

Комментарий исходника

```
Lists the names of all sections within a settings category, sorted alphabetically.
Raises an error if the container or category does not exist.
@param ContainerName The name of the container (e.g. "Project").
@param CategoryName The name of the category (e.g. "Engine").
@return Sorted array of section names.
```

<a id="sym-333834"></a>

## UConfigSettingsToolset::GetSectionSchema

Plugins/Experimental/Toolsets/ConfigSettingsToolset/Source/ConfigSettingsToolset/Private/ConfigSettingsToolset.h, строка 59 · prototype

```
FString UConfigSettingsToolset::GetSectionSchema(const FString & ContainerName,const FString & CategoryName,const FString & SectionName)
```

[Разбор связанной реализации](symbols-0334.md#sym-333826)

Комментарий исходника

```
Returns a JSON Schema describing the user-visible properties of a settings section.
The schema maps each property name to its type, description, and constraints.
Raises an error if the section does not exist or has no backing settings object
(e.g. uses a custom widget instead).
@param ContainerName The name of the container (e.g. "Project").
@param CategoryName The name of the category (e.g. "Engine").
@param SectionName The name of the section (e.g. "General").
@return JSON Schema string describing the section's properties, or empty string on failure.
```

<a id="sym-333835"></a>

## UConfigSettingsToolset::GetSectionPropertyValues

Plugins/Experimental/Toolsets/ConfigSettingsToolset/Source/ConfigSettingsToolset/Private/ConfigSettingsToolset.h, строка 75 · prototype

```
FString UConfigSettingsToolset::GetSectionPropertyValues(const FString & ContainerName,const FString & CategoryName,const FString & SectionName,const TArray<FString> & PropertyNames)
```

[Разбор связанной реализации](symbols-0334.md#sym-333827)

Комментарий исходника

```
Returns the current values of the specified properties as a JSON object.
Raises an error if the section does not exist, has no settings object, or any
requested property cannot be read.
@param ContainerName The name of the container (e.g. "Project").
@param CategoryName The name of the category (e.g. "Engine").
@param SectionName The name of the section (e.g. "General").
@param PropertyNames The names of the properties to read.
@return JSON object mapping property names to their current values, or empty string on failure.
```

<a id="sym-333836"></a>

## UConfigSettingsToolset::SetSectionProperties

Plugins/Experimental/Toolsets/ConfigSettingsToolset/Source/ConfigSettingsToolset/Private/ConfigSettingsToolset.h, строка 96 · prototype

```
bool UConfigSettingsToolset::SetSectionProperties(const FString & ContainerName,const FString & CategoryName,const FString & SectionName,const FString & PropertiesJson)
```

[Разбор связанной реализации](symbols-0334.md#sym-333828)

Комментарий исходника

```
Sets one or more properties on a settings section from a JSON object and saves.
PropertiesJson must be a JSON object mapping property names to new values,
in the same format returned by GetSectionPropertyValues.
Raises an error if the section does not exist, cannot be edited, has no settings
object, the default config file is not writable, or any property cannot be set.
@param ContainerName The name of the container (e.g. "Project").
@param CategoryName The name of the category (e.g. "Engine").
@param SectionName The name of the section (e.g. "General").
@param PropertiesJson JSON object with property name to new value pairs.
@return True if all properties successfully set.
```

<a id="sym-333837"></a>

## UConfigSettingsToolset::SaveSection

Plugins/Experimental/Toolsets/ConfigSettingsToolset/Source/ConfigSettingsToolset/Private/ConfigSettingsToolset.h, строка 111 · prototype

```
bool UConfigSettingsToolset::SaveSection(const FString & ContainerName,const FString & CategoryName,const FString & SectionName)
```

[Разбор связанной реализации](symbols-0334.md#sym-333829)

Комментарий исходника

```
Saves the settings in a section.
Raises an error if the section does not exist or saving is not supported.
@param ContainerName The name of the container (e.g. "Project").
@param CategoryName The name of the category (e.g. "Engine").
@param SectionName The name of the section (e.g. "General").
@return True on success.
```

<a id="sym-333838"></a>

## UConfigSettingsToolset::ResetSectionToDefaults

Plugins/Experimental/Toolsets/ConfigSettingsToolset/Source/ConfigSettingsToolset/Private/ConfigSettingsToolset.h, строка 125 · prototype

```
bool UConfigSettingsToolset::ResetSectionToDefaults(const FString & ContainerName,const FString & CategoryName,const FString & SectionName)
```

[Разбор связанной реализации](symbols-0334.md#sym-333830)

Комментарий исходника

```
Resets the settings in a section to their default values.
Raises an error if the section does not exist or reset is not supported.
@param ContainerName The name of the container (e.g. "Project").
@param CategoryName The name of the category (e.g. "Engine").
@param SectionName The name of the section (e.g. "General").
@return True on success.
```

<a id="sym-333839"></a>

## UConfigSettingsToolset::FindSection

Plugins/Experimental/Toolsets/ConfigSettingsToolset/Source/ConfigSettingsToolset/Private/ConfigSettingsToolset.h, строка 133 · prototype

```
TSharedPtr<ISettingsSection> UConfigSettingsToolset::FindSection(const FString & ContainerName,const FString & CategoryName,const FString & SectionName)
```

[Разбор связанной реализации](symbols-0334.md#sym-333822)

<a id="sym-333840"></a>

## FConfigSettingsToolsetModule::StartupModule

Plugins/Experimental/Toolsets/ConfigSettingsToolset/Source/ConfigSettingsToolset/Private/ConfigSettingsToolsetModule.cpp, строка 11 · function

```
void FConfigSettingsToolsetModule::StartupModule()
```

AST · строки 11–14

```
13 Вызывает UToolsetRegistry::RegisterToolsetClass(UConfigSettingsToolset::StaticClass())
```

<a id="sym-333841"></a>

## FConfigSettingsToolsetModule::ShutdownModule

Plugins/Experimental/Toolsets/ConfigSettingsToolset/Source/ConfigSettingsToolset/Private/ConfigSettingsToolsetModule.cpp, строка 16 · function

```
void FConfigSettingsToolsetModule::ShutdownModule()
```

AST · строки 16–19

```
18 Вызывает UToolsetRegistry::UnregisterToolsetClass(UConfigSettingsToolset::StaticClass())
```

<a id="sym-333842"></a>

## FindSectionWhere

Plugins/Experimental/Toolsets/ConfigSettingsToolset/Source/ConfigSettingsToolset/Private/Tests/ConfigSettingsToolsetTest.cpp, строка 44 · function

```
BEGIN_DEFINE_SPEC (FConfigSettingsToolsetSpec,TEXT ("AI.Toolsets.ConfigSettingsToolset"),TestFlags)bool FindSectionWhere(TFunctionRef<bool (ISettingsSection &)> Predicate,FString & OutContainer,FString & OutCategory,FString & OutSection)
```

AST · строки 44–85

```
48 Объявляет — ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings");
49 Если (!SettingsModule)
51   Возвращает false
53 Объявляет — TArray<FName> ContainerNames;
54 Вызывает SettingsModule->GetContainerNames(ContainerNames)
55 Перебор — for (const FName& ContainerName : ContainerNames)
57   Объявляет — TSharedPtr<ISettingsContainer> Container = SettingsModule->GetContainer(ContainerName);
58   Если (!Container.IsValid())
60     Переходит к следующей итерации — continue;
62   Объявляет — TArray<TSharedPtr<ISettingsCategory>> Categories;
63   Вызывает Container->GetCategories(Categories)
64   Перебор — for (const TSharedPtr<ISettingsCategory>& Category : Categories)
66     Если (!Category.IsValid())
68       Переходит к следующей итерации — continue;
70     Объявляет — TArray<TSharedPtr<ISettingsSection>> Sections;
71     Вызывает Category->GetSections(Sections)
72     Перебор — for (const TSharedPtr<ISettingsSection>& Section : Sections)
74       Если (Section.IsValid() && Predicate(*Section))
76         Записывает в OutContainer значение ContainerName.ToString()
77         Записывает в OutCategory значение Category->GetName().ToString()
78         Записывает в OutSection значение Section->GetName().ToString()
79         Возвращает true
84 Возвращает false
```

<a id="sym-333843"></a>

## ExpectNoException

Plugins/Experimental/Toolsets/ConfigSettingsToolset/Source/ConfigSettingsToolset/Private/Tests/ConfigSettingsToolsetTest.cpp, строка 87 · function

```
void ExpectNoException()
```

AST · строки 87–92

```
89 Вызывает check(ExceptionHandler.IsValid())
90 Вызывает TestEqual(TEXT("Error"), *ExceptionHandler->GetException(), TEXT(""))
91 Вызывает ExceptionHandler.Reset()
```

<a id="sym-333844"></a>

## ExpectExceptionContains

Plugins/Experimental/Toolsets/ConfigSettingsToolset/Source/ConfigSettingsToolset/Private/Tests/ConfigSettingsToolsetTest.cpp, строка 94 · function

```
void ExpectExceptionContains(const FString & ErrorMessage)
```

AST · строки 94–100

```
96 Вызывает check(ExceptionHandler.IsValid())
97 Вызывает TestTrue(*FString::Printf(TEXT("Error contains '%s'"), *ErrorMessage), ExceptionHandler->GetException().Contains(ErrorMessage))
99 Вызывает ExceptionHandler.Reset()
```

<a id="sym-333845"></a>

## FConversationToolsetModule::StartupModule

Plugins/Experimental/Toolsets/ConversationToolset/Source/ConversationToolset/Private/ConversationToolset.cpp, строка 7 · function

```
void FConversationToolsetModule::StartupModule()
```

AST · строки 7–9

```
8 Пустое тело функции.
```

<a id="sym-333846"></a>

## FConversationToolsetModule::ShutdownModule

Plugins/Experimental/Toolsets/ConversationToolset/Source/ConversationToolset/Private/ConversationToolset.cpp, строка 11 · function

```
void FConversationToolsetModule::ShutdownModule()
```

AST · строки 11–13

```
12 Пустое тело функции.
```

<a id="sym-333847"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/Toolsets/ConversationToolset/Source/ConversationToolset/Private/ConversationToolset.cpp, строка 15 · prototype

```
IMPLEMENT_MODULE(FConversationToolsetModule,ConversationToolset)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-333848"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/Toolsets/ConversationToolset/Source/ConversationToolset/Private/ConversationToolset.cpp, строка 16 · prototype

```
DEFINE_LOG_CATEGORY(LogConversationToolset)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-333849"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/Toolsets/ConversationToolset/Source/ConversationToolset/Public/ConversationToolset.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogConversationToolset,Log,Log)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-333850"></a>

## FConversationToolsetModule::StartupModule

Plugins/Experimental/Toolsets/ConversationToolset/Source/ConversationToolset/Public/ConversationToolset.h, строка 13 · prototype

```
void FConversationToolsetModule::StartupModule()
```

[Разбор связанной реализации](symbols-0334.md#sym-333845)

<a id="sym-333851"></a>

## FConversationToolsetModule::ShutdownModule

Plugins/Experimental/Toolsets/ConversationToolset/Source/ConversationToolset/Public/ConversationToolset.h, строка 14 · prototype

```
void FConversationToolsetModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0334.md#sym-333846)

<a id="sym-333852"></a>

## __anonbf33e3b60111::GetSubsystemChecked

Plugins/Experimental/Toolsets/DataRegistryToolset/Source/DataRegistryToolset/Private/DataRegistryTools.cpp, строка 17 · function

```
const UDataRegistrySubsystem & __anonbf33e3b60111::GetSubsystemChecked()
```

Границы Ctags · строки 17–22

```
19 Объявляет — const UDataRegistrySubsystem* Subsystem = UDataRegistrySubsystem::Get();
20 Вызывает checkf(Subsystem, TEXT("DataRegistrySubsystem is not available."))
21 Возвращает *Subsystem
```

<a id="sym-333853"></a>

## __anonbf33e3b60111::FindRegistryOrRaise

Plugins/Experimental/Toolsets/DataRegistryToolset/Source/DataRegistryToolset/Private/DataRegistryTools.cpp, строка 25 · function

```
const UDataRegistry * __anonbf33e3b60111::FindRegistryOrRaise(const FString & RegistryName)
```

AST · строки 25–51

```
27 Объявляет — const UDataRegistrySubsystem& Subsystem = GetSubsystemChecked();
28 Если (const UDataRegistry* Registry = Subsystem.GetRegistryForType(FName(*RegistryName)))
30   Возвращает Registry
33 Объявляет — TArray<UDataRegistry*> AllRegistries;
34 Вызывает Subsystem.GetAllRegistries(AllRegistries)
36 Объявляет — TArray<FString> AvailableNames;
37 Вызывает AvailableNames.Reserve(AllRegistries.Num())
38 Перебор — for (const UDataRegistry* Candidate : AllRegistries)
40   Если (Candidate != nullptr)
42     Вызывает AvailableNames.Add(Candidate->GetRegistryType().ToString())
46 Объявляет — const FString Available = AvailableNames.IsEmpty() ? TEXT("(none)") : FString::Join(AvailableNames, TEXT(", "));
48 Вызывает UKismetSystemLibrary::RaiseScriptError(FString::Printf( TEXT("Registry '%s' not found. Available: %s"), *RegistryName, *Available))
50 Возвращает nullptr
```

<a id="sym-333854"></a>

## __anonbf33e3b60111::BuildRegistryInfo

Plugins/Experimental/Toolsets/DataRegistryToolset/Source/DataRegistryToolset/Private/DataRegistryTools.cpp, строка 54 · function

```
FDataRegistryInfo __anonbf33e3b60111::BuildRegistryInfo(const UDataRegistry & Registry)
```

AST · строки 54–65

```
56 Объявляет — FDataRegistryInfo Info;
57 Записывает в Info.RegistryName значение Registry.GetRegistryType().ToString()
58 Записывает в Info.ItemStruct значение Registry.GetItemStruct()
60 Объявляет — TArray<FDataRegistryId> Ids;
61 Вызывает Registry.GetPossibleRegistryIds(Ids)
62 Записывает в Info.ItemCount значение Ids.Num()
63 Записывает в Info.Availability значение Registry.GetLowestAvailability()
64 Возвращает Info
```

<a id="sym-333855"></a>

## __anonbf33e3b60111::BuildSourceSummary

Plugins/Experimental/Toolsets/DataRegistryToolset/Source/DataRegistryToolset/Private/DataRegistryTools.cpp, строка 68 · function

```
FDataRegistrySourceSummary __anonbf33e3b60111::BuildSourceSummary(UDataRegistrySource * Source)
```

AST · строки 68–91

```
70 Объявляет — FDataRegistrySourceSummary Summary;
71 Если (Source == nullptr)
73   Возвращает Summary
76 Записывает в Summary.SourceClass значение Source->GetClass()
77 Записывает в Summary.DebugString значение Source->GetDebugString()
78 Записывает в Summary.SourceAssetPath значение Source->GetSourceAssetPath()
79 Записывает в Summary.Availability значение Source->GetSourceAvailability()
80 Записывает в Summary.bIsInitialized значение Source->IsInitialized()
81 Записывает в Summary.bIsTransient значение Source->IsTransientSource()
83 Если (const UDataRegistrySource* Original = Source->GetOriginalSource())
85   Если (Original != Source)
87     Записывает в Summary.ParentSourceDebugString значение Original->GetDebugString()
90 Возвращает Summary
```

<a id="sym-333856"></a>

## __anonbf33e3b60111::BuildSourceSummaries

Plugins/Experimental/Toolsets/DataRegistryToolset/Source/DataRegistryToolset/Private/DataRegistryTools.cpp, строка 93 · function

```
TArray<FDataRegistrySourceSummary> __anonbf33e3b60111::BuildSourceSummaries(const TArray<TObjectPtr<UDataRegistrySource>> & Sources)
```

AST · строки 93–103

```
96 Объявляет — TArray<FDataRegistrySourceSummary> Result;
97 Вызывает Result.Reserve(Sources.Num())
98 Перебор — for (const TObjectPtr<UDataRegistrySource>& Source : Sources)
100   Вызывает Result.Add(BuildSourceSummary(Source.Get()))
102 Возвращает Result
```

<a id="sym-333857"></a>

## UDataRegistryTools::ListRegistries

Plugins/Experimental/Toolsets/DataRegistryToolset/Source/DataRegistryToolset/Private/DataRegistryTools.cpp, строка 106 · function

```
TArray<FString> UDataRegistryTools::ListRegistries(const UScriptStruct * StructFilter)
```

AST · строки 106–132

```
108 Объявляет — TArray<UDataRegistry*> AllRegistries;
109 Вызывает GetSubsystemChecked().GetAllRegistries(AllRegistries)
111 Объявляет — TArray<FString> Results;
112 Вызывает Results.Reserve(AllRegistries.Num())
114 Перебор — for (const UDataRegistry* Registry : AllRegistries)
116   Если (Registry == nullptr)
118     Переходит к следующей итерации — continue;
120   Если (StructFilter != nullptr)
122     Объявляет — const UScriptStruct* ItemStruct = Registry->GetItemStruct();
123     Если (ItemStruct == nullptr || !ItemStruct->IsChildOf(StructFilter))
125       Переходит к следующей итерации — continue;
128   Вызывает Results.Add(Registry->GetRegistryType().ToString())
131 Возвращает Results
```

<a id="sym-333858"></a>

## UDataRegistryTools::GetRegistryInfo

Plugins/Experimental/Toolsets/DataRegistryToolset/Source/DataRegistryToolset/Private/DataRegistryTools.cpp, строка 134 · function

```
FDataRegistryInfo UDataRegistryTools::GetRegistryInfo(const FString & RegistryName)
```

AST · строки 134–151

```
136 Объявляет — const UDataRegistry* Registry = FindRegistryOrRaise(RegistryName);
137 Если (Registry == nullptr)
139   Возвращает FDataRegistryInfo()
142 Объявляет — FDataRegistryInfo Info = BuildRegistryInfo(*Registry);
143 Записывает в Info.Description значение Registry->GetRegistryDescription().ToString()
145 Объявляет — const FDataRegistryIdFormat& IdFormat = Registry->GetIdFormat();
146 Если (IdFormat.BaseGameplayTag.IsValid())
148   Записывает в Info.IdFormat значение IdFormat.BaseGameplayTag.GetTagName().ToString()
150 Возвращает Info
```

<a id="sym-333859"></a>

## UDataRegistryTools::GetSchema

Plugins/Experimental/Toolsets/DataRegistryToolset/Source/DataRegistryToolset/Private/DataRegistryTools.cpp, строка 153 · function

```
FString UDataRegistryTools::GetSchema(const FString & RegistryName)
```

AST · строки 153–170

```
155 Объявляет — const UDataRegistry* Registry = FindRegistryOrRaise(RegistryName);
156 Если (Registry == nullptr)
158   Возвращает FString()
161 Объявляет — const UScriptStruct* ItemStruct = Registry->GetItemStruct();
162 Если (ItemStruct == nullptr)
164   Вызывает UKismetSystemLibrary::RaiseScriptError(FString::Printf( TEXT("Registry '%s' has no item struct."), *RegistryName))
166   Возвращает FString()
169 Возвращает UToolsetLibrary::ListStructProperties(ItemStruct, false)
```

<a id="sym-333860"></a>

## UDataRegistryTools::ListItems

Plugins/Experimental/Toolsets/DataRegistryToolset/Source/DataRegistryToolset/Private/DataRegistryTools.cpp, строка 172 · function

```
TArray<FString> UDataRegistryTools::ListItems(const FString & RegistryName)
```

AST · строки 172–190

```
174 Объявляет — const UDataRegistry* Registry = FindRegistryOrRaise(RegistryName);
175 Если (Registry == nullptr)
177   Возвращает TArray<FString>()
180 Объявляет — TArray<FDataRegistryId> AllIds;
181 Вызывает Registry->GetPossibleRegistryIds(AllIds)
183 Объявляет — TArray<FString> Result;
184 Вызывает Result.Reserve(AllIds.Num())
185 Перебор — for (const FDataRegistryId& Id : AllIds)
187   Вызывает Result.Add(Id.ItemName.ToString())
189 Возвращает Result
```

<a id="sym-333861"></a>

## UDataRegistryTools::ListDataSources

Plugins/Experimental/Toolsets/DataRegistryToolset/Source/DataRegistryToolset/Private/DataRegistryTools.cpp, строка 192 · function

```
TArray<FDataRegistrySourceSummary> UDataRegistryTools::ListDataSources(const FString & RegistryName)
```

AST · строки 192–201

```
195 Объявляет — const UDataRegistry* Registry = FindRegistryOrRaise(RegistryName);
196 Если (Registry == nullptr)
198   Возвращает TArray<FDataRegistrySourceSummary>()
200 Возвращает BuildSourceSummaries(Registry->GetDataSources())
```

<a id="sym-333862"></a>

## UDataRegistryTools::ListRuntimeSources

Plugins/Experimental/Toolsets/DataRegistryToolset/Source/DataRegistryToolset/Private/DataRegistryTools.cpp, строка 203 · function

```
TArray<FDataRegistrySourceSummary> UDataRegistryTools::ListRuntimeSources(const FString & RegistryName)
```

AST · строки 203–212

```
206 Объявляет — const UDataRegistry* Registry = FindRegistryOrRaise(RegistryName);
207 Если (Registry == nullptr)
209   Возвращает TArray<FDataRegistrySourceSummary>()
211 Возвращает BuildSourceSummaries(Registry->GetRuntimeSources())
```

<a id="sym-333863"></a>

## UDataRegistryTools::GetItems

Plugins/Experimental/Toolsets/DataRegistryToolset/Source/DataRegistryToolset/Private/DataRegistryTools.cpp, строка 214 · function

```
TMap<FString,FInstancedStruct> UDataRegistryTools::GetItems(const FString & RegistryName,const TArray<FString> & ItemNames)
```

AST · строки 214–247

```
217 Объявляет — TMap<FString, FInstancedStruct> Result;
219 Объявляет — const UDataRegistry* Registry = FindRegistryOrRaise(RegistryName);
220 Если (Registry == nullptr)
222   Возвращает Result
225 Объявляет — const UDataRegistrySubsystem& Subsystem = GetSubsystemChecked();
226 Объявляет — const FName RegistryTypeName = Registry->GetRegistryType();
228 Перебор — for (const FString& Name : ItemNames)
230   Объявляет — const FDataRegistryId ItemId(RegistryTypeName, FName(*Name));
231   Объявляет — const uint8* ItemMemory = nullptr;
232   Объявляет — const UScriptStruct* ItemStruct = nullptr;
233   Объявляет — const FDataRegistryCacheGetResult CacheResult = Subsystem.GetCachedItemRaw(ItemMemory, ItemStruct, ItemId);
236   Если (!CacheResult.WasFound() || ItemMemory == nullptr || ItemStruct == nullptr)
238     Переходит к следующей итерации — continue;
241   Объявляет — FInstancedStruct Instance;
242   Вызывает Instance.InitializeAs(ItemStruct, ItemMemory)
243   Вызывает Result.Add(Name, MoveTemp(Instance))
246 Возвращает Result
```

<a id="sym-333864"></a>

## UDataRegistryTools::ListRegistries

Plugins/Experimental/Toolsets/DataRegistryToolset/Source/DataRegistryToolset/Private/DataRegistryTools.h, строка 97 · prototype

```
TArray<FString> UDataRegistryTools::ListRegistries(const UScriptStruct * StructFilter=nullptr)
```

[Разбор связанной реализации](symbols-0334.md#sym-333857)

Комментарий исходника

```
Returns the names of all registered Data Registries.
@param StructFilter If non-null, only registries whose item struct inherits from this
  struct are returned.
@return A list of registry names.
```

<a id="sym-333865"></a>

## UDataRegistryTools::GetRegistryInfo

Plugins/Experimental/Toolsets/DataRegistryToolset/Source/DataRegistryToolset/Private/DataRegistryTools.h, строка 105 · prototype

```
FDataRegistryInfo UDataRegistryTools::GetRegistryInfo(const FString & RegistryName)
```

[Разбор связанной реализации](symbols-0334.md#sym-333858)

Комментарий исходника

```
Returns detailed information about a specific registry.
@param RegistryName The registry name.
@return Detailed info including description and id format.
```

<a id="sym-333866"></a>

## UDataRegistryTools::GetSchema

Plugins/Experimental/Toolsets/DataRegistryToolset/Source/DataRegistryToolset/Private/DataRegistryTools.h, строка 113 · prototype

```
FString UDataRegistryTools::GetSchema(const FString & RegistryName)
```

[Разбор связанной реализации](symbols-0334.md#sym-333859)

Комментарий исходника

```
Returns the item struct schema as JSON.
@param RegistryName The registry name.
@return A JSON string describing the struct's fields and types.
```

<a id="sym-333867"></a>

## UDataRegistryTools::ListItems

Plugins/Experimental/Toolsets/DataRegistryToolset/Source/DataRegistryToolset/Private/DataRegistryTools.h, строка 121 · prototype

```
TArray<FString> UDataRegistryTools::ListItems(const FString & RegistryName)
```

[Разбор связанной реализации](symbols-0334.md#sym-333860)

Комментарий исходника

```
Returns all item names in a Data Registry.
@param RegistryName The registry name.
@return All item names defined on the registry, in registry order.
```

<a id="sym-333868"></a>

## UDataRegistryTools::ListDataSources

Plugins/Experimental/Toolsets/DataRegistryToolset/Source/DataRegistryToolset/Private/DataRegistryTools.h, строка 131 · prototype

```
TArray<FDataRegistrySourceSummary> UDataRegistryTools::ListDataSources(const FString & RegistryName)
```

[Разбор связанной реализации](symbols-0334.md#sym-333861)

Комментарий исходника

```
Returns the editor-defined sources configured on a Data Registry.
These are the sources as authored on the registry asset, before any runtime expansion
of meta sources.
@param RegistryName The registry name.
@return A list of source summaries, in definition order.
```

<a id="sym-333869"></a>

## UDataRegistryTools::ListRuntimeSources

Plugins/Experimental/Toolsets/DataRegistryToolset/Source/DataRegistryToolset/Private/DataRegistryTools.h, строка 141 · prototype

```
TArray<FDataRegistrySourceSummary> UDataRegistryTools::ListRuntimeSources(const FString & RegistryName)
```

[Разбор связанной реализации](symbols-0334.md#sym-333862)

Комментарий исходника

```
Returns the runtime sources for a Data Registry.
This is the expanded list including transient child sources generated from meta sources.
Will equal ListDataSources when the registry has no meta sources.
@param RegistryName The registry name.
@return A list of source summaries, in runtime order.
```

<a id="sym-333870"></a>

## UDataRegistryTools::GetItems

Plugins/Experimental/Toolsets/DataRegistryToolset/Source/DataRegistryToolset/Private/DataRegistryTools.h, строка 152 · prototype

```
TMap<FString,FInstancedStruct> UDataRegistryTools::GetItems(const FString & RegistryName,const TArray<FString> & ItemNames)
```

[Разбор связанной реализации](symbols-0334.md#sym-333863)

Комментарий исходника

```
Returns cached item data.
Items must be loaded in the registry cache to be returned.
@param RegistryName The registry name.
@param ItemNames Item names to retrieve.
@return A map from item name to its struct data. Names that were not found in the cache
  are simply omitted from the result.
```

<a id="sym-333871"></a>

## FDataRegistryToolsetModule::StartupModule

Plugins/Experimental/Toolsets/DataRegistryToolset/Source/DataRegistryToolset/Private/Module.cpp, строка 12 · function

```
void FDataRegistryToolsetModule::StartupModule()
```

AST · строки 12–15

```
14 Вызывает UToolsetRegistry::RegisterToolsetClass(UDataRegistryTools::StaticClass())
```

<a id="sym-333872"></a>

## FDataRegistryToolsetModule::ShutdownModule

Plugins/Experimental/Toolsets/DataRegistryToolset/Source/DataRegistryToolset/Private/Module.cpp, строка 17 · function

```
void FDataRegistryToolsetModule::ShutdownModule()
```

AST · строки 17–23

```
19 Если (UObjectInitialized())
21   Вызывает UToolsetRegistry::UnregisterToolsetClass(UDataRegistryTools::StaticClass())
```

<a id="sym-333873"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/Toolsets/DataRegistryToolset/Source/DataRegistryToolset/Private/Module.cpp, строка 26 · prototype

```
IMPLEMENT_MODULE(FDataRegistryToolsetModule,DataRegistryToolset)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-333874"></a>

## TryGetFirstRegistryName

Plugins/Experimental/Toolsets/DataRegistryToolset/Source/DataRegistryToolset/Private/Tests/DataRegistryToolsTest.cpp, строка 20 · prototype

```
bool TryGetFirstRegistryName(FString & OutRegistryName)
```

Реализация для этой записи пока не установлена.

<a id="sym-333875"></a>

## TryGetFirstRegistryNameWithItems

Plugins/Experimental/Toolsets/DataRegistryToolset/Source/DataRegistryToolset/Private/Tests/DataRegistryToolsTest.cpp, строка 21 · prototype

```
bool TryGetFirstRegistryNameWithItems(FString & OutRegistryName)
```

Реализация для этой записи пока не установлена.

<a id="sym-333876"></a>

## ParseJson

Plugins/Experimental/Toolsets/DataRegistryToolset/Source/DataRegistryToolset/Private/Tests/DataRegistryToolsTest.cpp, строка 22 · prototype

```
TSharedPtr<FJsonObject> ParseJson(const FString & JsonString)
```

Реализация для этой записи пока не установлена.

<a id="sym-333877"></a>

## ExpectExceptionContains

Plugins/Experimental/Toolsets/DataRegistryToolset/Source/DataRegistryToolset/Private/Tests/DataRegistryToolsTest.cpp, строка 23 · prototype

```
void ExpectExceptionContains(const FString & Fragment)
```

Реализация для этой записи пока не установлена.

<a id="sym-333878"></a>

## END_DEFINE_SPEC

Plugins/Experimental/Toolsets/DataRegistryToolset/Source/DataRegistryToolset/Private/Tests/DataRegistryToolsTest.cpp, строка 25 · function

```
END_DEFINE_SPEC(FDataRegistryToolsSpec)
```

Границы Ctags · строки 25–36

```
29 Объявляет — TArray<FString> Registries = UDataRegistryTools::ListRegistries(nullptr);
30 Если (Registries.IsEmpty())
32   Возвращает false
34 Записывает в OutRegistryName значение Registries[0]
35 Возвращает true
```

<a id="sym-333879"></a>

## FDataRegistryToolsSpec::TryGetFirstRegistryNameWithItems

Plugins/Experimental/Toolsets/DataRegistryToolset/Source/DataRegistryToolset/Private/Tests/DataRegistryToolsTest.cpp, строка 38 · function

```
bool FDataRegistryToolsSpec::TryGetFirstRegistryNameWithItems(FString & OutRegistryName)
```

AST · строки 38–51

```
40 Объявляет — TArray<FString> Registries = UDataRegistryTools::ListRegistries(nullptr);
41 Перебор — for (const FString& Name : Registries)
43   Объявляет — const FDataRegistryInfo Info = UDataRegistryTools::GetRegistryInfo(Name);
44   Если (Info.ItemCount > 0)
46     Записывает в OutRegistryName значение Name
47     Возвращает true
50 Возвращает false
```

<a id="sym-333880"></a>

## FDataRegistryToolsSpec::ParseJson

Plugins/Experimental/Toolsets/DataRegistryToolset/Source/DataRegistryToolset/Private/Tests/DataRegistryToolsTest.cpp, строка 53 · function

```
TSharedPtr<FJsonObject> FDataRegistryToolsSpec::ParseJson(const FString & JsonString)
```

AST · строки 53–59

```
55 Объявляет — TSharedPtr<FJsonObject> Root;
56 Объявляет — const TSharedRef<TJsonReader<>> Reader = TJsonReaderFactory<>::Create(JsonString);
57 Вызывает FJsonSerializer::Deserialize(Reader, Root)
58 Возвращает Root
```

<a id="sym-333881"></a>

## FDataRegistryToolsSpec::ExpectExceptionContains

Plugins/Experimental/Toolsets/DataRegistryToolset/Source/DataRegistryToolset/Private/Tests/DataRegistryToolsTest.cpp, строка 61 · function

```
void FDataRegistryToolsSpec::ExpectExceptionContains(const FString & Fragment)
```

AST · строки 61–70

```
63 Если (!TestTrue(TEXT("ExceptionHandler is valid"), ExceptionHandler.IsValid()))
65   Завершает вызов без значения
67 Вызывает TestTrue( *FString::Printf(TEXT("Error contains '%s'"), *Fragment), ExceptionHandler->GetException().Contains(Fragment))
```

<a id="sym-333882"></a>

## FDataRegistryToolsSpec::Define

Plugins/Experimental/Toolsets/DataRegistryToolset/Source/DataRegistryToolset/Private/Tests/DataRegistryToolsTest.cpp, строка 72 · function

```
void FDataRegistryToolsSpec::Define()
```

AST · строки 72–332

```
74 Вызывает BeforeEach([this]() { ExceptionHandler = MakeUnique<UE::ToolsetRegistry::FToolCallExceptionHandler>(); })
79 Вызывает AfterEach([this]() { ExceptionHandler.Reset(); })
84 Вызывает Describe(TEXT("ListRegistries"), [this]() { It(TEXT("Returns an array"), [this]() { TArray<FString> Registries = UDataRegistryTools::ListRegistries(nullptr); TestTrue(TEXT("Is an array (possibly empty)"), Registries.Num() >= 0); }); It(TEXT("Each entry is a non-empty name"), [this]() { TArray<FString> Registries = UDataRegistryTools::ListRegistries(nullptr); if (Registries.IsEmpty()) { AddInfo(TEXT("Skipped: No data registries are loaded in this context.")); return; } for (const FString& Name : Registries) { TestFalse(TEXT("name is not empty"), Name.IsEmpty()); } }); It(TEXT("Filter narrows results to matching item_struct"), [this]() { TArray<FString> AllNames = UDataRegistryTools::ListRegistries(nullptr); const UScriptStruct* SeedStruct = nullptr; for (const FString& Name : AllNames) { const FDataRegistryInfo Info = UDataRegistryTools::GetRegistryInfo(Name); if (Info.ItemStruct != nullptr) { SeedStruct = Info.ItemStruct.Get(); break; } } if (SeedStruct == nullptr) { return; } TArray<FString> Filtered = UDataRegistryTools::ListRegistries(SeedStruct); TestTrue(TEXT("Filtered count is <= total"), Filtered.Num() <= AllNames.Num()); for (const FString& Name : Filtered) { const FDataRegistryInfo Info = UDataRegistryTools::GetRegistryInfo(Name); if (TestNotNull(TEXT("Filtered entry has non-null item_struct"), Info.ItemStruct.Get())) { TestTrue(TEXT("Filtered item_struct matches filter"), Info.ItemStruct->IsChildOf(SeedStruct)); } } }); })
138 Вызывает Describe(TEXT("GetRegistryInfo"), [this]() { It(TEXT("Returns matching registry name"), [this]() { FString RegName; if (!TryGetFirstRegistryName(RegName)) { return; } FDataRegistryInfo Info = UDataRegistryTools::GetRegistryInfo(RegName); TestEqual(TEXT("registry_name matches"), Info.RegistryName, RegName); TestTrue(TEXT("item_count >= 0"), Info.ItemCount >= 0); }); It(TEXT("Invalid registry raises script error"), [this]() { ExceptionHandler->CaptureErrorsIn([]() { UDataRegistryTools::GetRegistryInfo(TEXT("NonExistentRegistryType_XYZ")); }); ExpectExceptionContains(TEXT("Registry 'NonExistentRegistryType_XYZ' not found")); }); })
162 Вызывает Describe(TEXT("GetSchema"), [this]() { It(TEXT("Returns valid JSON"), [this]() { FString RegName; if (!TryGetFirstRegistryName(RegName)) { return; } const FString Schema = UDataRegistryTools::GetSchema(RegName); TestFalse(TEXT("Schema not empty"), Schema.IsEmpty()); TestNotNull(TEXT("Schema parses as JSON"), ParseJson(Schema).Get()); }); It(TEXT("Invalid registry raises script error"), [this]() { ExceptionHandler->CaptureErrorsIn([]() { UDataRegistryTools::GetSchema(TEXT("NonExistentRegistryType_XYZ")); }); ExpectExceptionContains(TEXT("Registry 'NonExistentRegistryType_XYZ' not found")); }); })
186 Вызывает Describe(TEXT("ListItems"), [this]() { It(TEXT("Returns an array"), [this]() { FString RegName; if (!TryGetFirstRegistryName(RegName)) { return; } TArray<FString> Items = UDataRegistryTools::ListItems(RegName); TestTrue(TEXT("Array is valid (possibly empty)"), Items.Num() >= 0); }); It(TEXT("Returns one entry per registry item"), [this]() { FString RegName; if (!TryGetFirstRegistryNameWithItems(RegName)) { return; } const FDataRegistryInfo Info = UDataRegistryTools::GetRegistryInfo(RegName); TArray<FString> Items = UDataRegistryTools::ListItems(RegName); TestEqual(TEXT("count matches item_count"), Items.Num(), Info.ItemCount); for (const FString& Name : Items) { TestFalse(TEXT("item name is non-empty"), Name.IsEmpty()); } }); It(TEXT("Invalid registry raises script error"), [this]() { ExceptionHandler->CaptureErrorsIn([]() { UDataRegistryTools::ListItems(TEXT("NonExistentRegistryType_XYZ")); }); ExpectExceptionContains(TEXT("Registry 'NonExistentRegistryType_XYZ' not found")); }); })
225 Вызывает Describe(TEXT("GetItems"), [this]() { It(TEXT("Returns map keyed by item name"), [this]() { FString RegName; if (!TryGetFirstRegistryNameWithItems(RegName)) { return; } TArray<FString> AllItems = UDataRegistryTools::ListItems(RegName); if (AllItems.IsEmpty()) { return; } const TArray<FString> Probe({ AllItems[0] }); const TMap<FString, FInstancedStruct> Items = UDataRegistryTools::GetItems(RegName, Probe); TestTrue(TEXT("Map contains requested item name"), Items.Contains(Probe[0])); if (const FInstancedStruct* Found = Items.Find(Probe[0])) { TestNotNull(TEXT("Item has a script struct"), Found->GetScriptStruct()); } }); It(TEXT("Missing items are omitted from result"), [this]() { FString RegName; if (!TryGetFirstRegistryName(RegName)) { return; } const TMap<FString, FInstancedStruct> Items = UDataRegistryTools::GetItems( RegName, TArray<FString>({ TEXT("NonExistentItem_XYZ_12345") })); TestEqual(TEXT("Missing name is absent from result"), Items.Num(), 0); }); It(TEXT("Empty names returns empty map"), [this]() { FString RegName; if (!TryGetFirstRegistryName(RegName)) { return; } const TMap<FString, FInstancedStruct> Items = UDataRegistryTools::GetItems(RegName, TArray<FString>()); TestEqual(TEXT("Map is empty"), Items.Num(), 0); }); It(TEXT("Invalid registry raises script error"), [this]() { ExceptionHandler->CaptureErrorsIn([]() { UDataRegistryTools::GetItems( TEXT("NonExistentRegistryType_XYZ"), TArray<FString>({ TEXT("SomeItem") })); }); ExpectExceptionContains(TEXT("Registry 'NonExistentRegistryType_XYZ' not found")); }); })
285 Вызывает Describe(TEXT("ListDataSources"), [this]() { It(TEXT("Returns an array"), [this]() { FString RegName; if (!TryGetFirstRegistryName(RegName)) { return; } TArray<FDataRegistrySourceSummary> Sources = UDataRegistryTools::ListDataSources(RegName); TestTrue(TEXT("Array is valid (possibly empty)"), Sources.Num() >= 0); }); It(TEXT("Invalid registry raises script error"), [this]() { ExceptionHandler->CaptureErrorsIn([]() { UDataRegistryTools::ListDataSources(TEXT("NonExistentRegistryType_XYZ")); }); ExpectExceptionContains(TEXT("Registry 'NonExistentRegistryType_XYZ' not found")); }); })
309 Вызывает Describe(TEXT("ListRuntimeSources"), [this]() { It(TEXT("Returns an array"), [this]() { FString RegName; if (!TryGetFirstRegistryName(RegName)) { return; } TArray<FDataRegistrySourceSummary> Sources = UDataRegistryTools::ListRuntimeSources(RegName); TestTrue(TEXT("Array is valid (possibly empty)"), Sources.Num() >= 0); }); It(TEXT("Invalid registry raises script error"), [this]() { ExceptionHandler->CaptureErrorsIn([]() { UDataRegistryTools::ListRuntimeSources(TEXT("NonExistentRegistryType_XYZ")); }); ExpectExceptionContains(TEXT("Registry 'NonExistentRegistryType_XYZ' not found")); }); })
```

<a id="sym-333883"></a>

## FDataRegistryToolsSpec::Define::__anon06cfa9b80102

Plugins/Experimental/Toolsets/DataRegistryToolset/Source/DataRegistryToolset/Private/Tests/DataRegistryToolsTest.cpp, строка 75 · function

```
FDataRegistryToolsSpec::Define::__anon06cfa9b80102()
```

Лямбда AST · строки 75–77

```
74 Захват лямбды — [this]
76 Записывает в ExceptionHandler значение MakeUnique<UE::ToolsetRegistry::FToolCallExceptionHandler>()
```

<a id="sym-333884"></a>

## FDataRegistryToolsSpec::Define::__anon06cfa9b80202

Plugins/Experimental/Toolsets/DataRegistryToolset/Source/DataRegistryToolset/Private/Tests/DataRegistryToolsTest.cpp, строка 80 · function

```
FDataRegistryToolsSpec::Define::__anon06cfa9b80202()
```

Лямбда AST · строки 80–82

```
79 Захват лямбды — [this]
81 Вызывает ExceptionHandler.Reset()
```

<a id="sym-333885"></a>

## FDataRegistryToolsSpec::Define::__anon06cfa9b80302

Plugins/Experimental/Toolsets/DataRegistryToolset/Source/DataRegistryToolset/Private/Tests/DataRegistryToolsTest.cpp, строка 85 · function

```
FDataRegistryToolsSpec::Define::__anon06cfa9b80302()
```

Лямбда AST · строки 85–136

```
84 Захват лямбды — [this]
86 Вызывает It(TEXT("Returns an array"), [this]() { TArray<FString> Registries = UDataRegistryTools::ListRegistries(nullptr); TestTrue(TEXT("Is an array (possibly empty)"), Registries.Num() >= 0); })
92 Вызывает It(TEXT("Each entry is a non-empty name"), [this]() { TArray<FString> Registries = UDataRegistryTools::ListRegistries(nullptr); if (Registries.IsEmpty()) { AddInfo(TEXT("Skipped: No data registries are loaded in this context.")); return; } for (const FString& Name : Registries) { TestFalse(TEXT("name is not empty"), Name.IsEmpty()); } })
106 Вызывает It(TEXT("Filter narrows results to matching item_struct"), [this]() { TArray<FString> AllNames = UDataRegistryTools::ListRegistries(nullptr); const UScriptStruct* SeedStruct = nullptr; for (const FString& Name : AllNames) { const FDataRegistryInfo Info = UDataRegistryTools::GetRegistryInfo(Name); if (Info.ItemStruct != nullptr) { SeedStruct = Info.ItemStruct.Get(); break; } } if (SeedStruct == nullptr) { return; } TArray<FString> Filtered = UDataRegistryTools::ListRegistries(SeedStruct); TestTrue(TEXT("Filtered count is <= total"), Filtered.Num() <= AllNames.Num()); for (const FString& Name : Filtered) { const FDataRegistryInfo Info = UDataRegistryTools::GetRegistryInfo(Name); if (TestNotNull(TEXT("Filtered entry has non-null item_struct"), Info.ItemStruct.Get())) { TestTrue(TEXT("Filtered item_struct matches filter"), Info.ItemStruct->IsChildOf(SeedStruct)); } } })
```

<a id="sym-333886"></a>

## FDataRegistryToolsSpec::Define::__anon06cfa9b80302::__anon06cfa9b80402

Plugins/Experimental/Toolsets/DataRegistryToolset/Source/DataRegistryToolset/Private/Tests/DataRegistryToolsTest.cpp, строка 87 · function

```
FDataRegistryToolsSpec::Define::__anon06cfa9b80302::__anon06cfa9b80402()
```

Лямбда AST · строки 87–90

```
86 Захват лямбды — [this]
88 Объявляет — TArray<FString> Registries = UDataRegistryTools::ListRegistries(nullptr);
89 Вызывает TestTrue(TEXT("Is an array (possibly empty)"), Registries.Num() >= 0)
```

<a id="sym-333887"></a>

## FDataRegistryToolsSpec::Define::__anon06cfa9b80302::__anon06cfa9b80502

Plugins/Experimental/Toolsets/DataRegistryToolset/Source/DataRegistryToolset/Private/Tests/DataRegistryToolsTest.cpp, строка 93 · function

```
FDataRegistryToolsSpec::Define::__anon06cfa9b80302::__anon06cfa9b80502()
```

Лямбда AST · строки 93–104

```
92 Захват лямбды — [this]
94 Объявляет — TArray<FString> Registries = UDataRegistryTools::ListRegistries(nullptr);
95 Если (Registries.IsEmpty())
97   Вызывает AddInfo(TEXT("Skipped: No data registries are loaded in this context."))
98   Завершает вызов без значения
100 Перебор — for (const FString& Name : Registries)
102   Вызывает TestFalse(TEXT("name is not empty"), Name.IsEmpty())
```

<a id="sym-333888"></a>

## FDataRegistryToolsSpec::Define::__anon06cfa9b80302::__anon06cfa9b80602

Plugins/Experimental/Toolsets/DataRegistryToolset/Source/DataRegistryToolset/Private/Tests/DataRegistryToolsTest.cpp, строка 107 · function

```
FDataRegistryToolsSpec::Define::__anon06cfa9b80302::__anon06cfa9b80602()
```

Лямбда AST · строки 107–135

```
106 Захват лямбды — [this]
108 Объявляет — TArray<FString> AllNames = UDataRegistryTools::ListRegistries(nullptr);
109 Объявляет — const UScriptStruct* SeedStruct = nullptr;
110 Перебор — for (const FString& Name : AllNames)
112   Объявляет — const FDataRegistryInfo Info = UDataRegistryTools::GetRegistryInfo(Name);
113   Если (Info.ItemStruct != nullptr)
115     Записывает в SeedStruct значение Info.ItemStruct.Get()
116     Выходит из ближайшего цикла или switch — break;
119 Если (SeedStruct == nullptr)
121   Завершает вызов без значения
124 Объявляет — TArray<FString> Filtered = UDataRegistryTools::ListRegistries(SeedStruct);
125 Вызывает TestTrue(TEXT("Filtered count is <= total"), Filtered.Num() <= AllNames.Num())
126 Перебор — for (const FString& Name : Filtered)
128   Объявляет — const FDataRegistryInfo Info = UDataRegistryTools::GetRegistryInfo(Name);
129   Если (TestNotNull(TEXT("Filtered entry has non-null item_struct"), Info.ItemStruct.Get()))
131     Вызывает TestTrue(TEXT("Filtered item_struct matches filter"), Info.ItemStruct->IsChildOf(SeedStruct))
```

<a id="sym-333889"></a>

## FDataRegistryToolsSpec::Define::__anon06cfa9b80702

Plugins/Experimental/Toolsets/DataRegistryToolset/Source/DataRegistryToolset/Private/Tests/DataRegistryToolsTest.cpp, строка 139 · function

```
FDataRegistryToolsSpec::Define::__anon06cfa9b80702()
```

Лямбда AST · строки 139–160

```
138 Захват лямбды — [this]
140 Вызывает It(TEXT("Returns matching registry name"), [this]() { FString RegName; if (!TryGetFirstRegistryName(RegName)) { return; } FDataRegistryInfo Info = UDataRegistryTools::GetRegistryInfo(RegName); TestEqual(TEXT("registry_name matches"), Info.RegistryName, RegName); TestTrue(TEXT("item_count >= 0"), Info.ItemCount >= 0); })
152 Вызывает It(TEXT("Invalid registry raises script error"), [this]() { ExceptionHandler->CaptureErrorsIn([]() { UDataRegistryTools::GetRegistryInfo(TEXT("NonExistentRegistryType_XYZ")); }); ExpectExceptionContains(TEXT("Registry 'NonExistentRegistryType_XYZ' not found")); })
```

<a id="sym-333890"></a>

## FDataRegistryToolsSpec::Define::__anon06cfa9b80702::__anon06cfa9b80802

Plugins/Experimental/Toolsets/DataRegistryToolset/Source/DataRegistryToolset/Private/Tests/DataRegistryToolsTest.cpp, строка 141 · function

```
FDataRegistryToolsSpec::Define::__anon06cfa9b80702::__anon06cfa9b80802()
```

Лямбда AST · строки 141–150

```
140 Захват лямбды — [this]
142 Объявляет — FString RegName;
143 Если (!TryGetFirstRegistryName(RegName))
145   Завершает вызов без значения
147 Объявляет — FDataRegistryInfo Info = UDataRegistryTools::GetRegistryInfo(RegName);
148 Вызывает TestEqual(TEXT("registry_name matches"), Info.RegistryName, RegName)
149 Вызывает TestTrue(TEXT("item_count >= 0"), Info.ItemCount >= 0)
```

<a id="sym-333891"></a>

## FDataRegistryToolsSpec::Define::__anon06cfa9b80702::__anon06cfa9b80902

Plugins/Experimental/Toolsets/DataRegistryToolset/Source/DataRegistryToolset/Private/Tests/DataRegistryToolsTest.cpp, строка 153 · function

```
FDataRegistryToolsSpec::Define::__anon06cfa9b80702::__anon06cfa9b80902()
```

Лямбда AST · строки 153–159

```
152 Захват лямбды — [this]
154 Вызывает ExceptionHandler->CaptureErrorsIn([]() { UDataRegistryTools::GetRegistryInfo(TEXT("NonExistentRegistryType_XYZ")); })
158 Вызывает ExpectExceptionContains(TEXT("Registry 'NonExistentRegistryType_XYZ' not found"))
```

<a id="sym-333892"></a>

## FDataRegistryToolsSpec::Define::__anon06cfa9b80702::__anon06cfa9b80902::__anon06cfa9b80a02

Plugins/Experimental/Toolsets/DataRegistryToolset/Source/DataRegistryToolset/Private/Tests/DataRegistryToolsTest.cpp, строка 155 · function

```
FDataRegistryToolsSpec::Define::__anon06cfa9b80702::__anon06cfa9b80902::__anon06cfa9b80a02()
```

Лямбда AST · строки 155–157

```
154 Захват лямбды — []
156 Вызывает UDataRegistryTools::GetRegistryInfo(TEXT("NonExistentRegistryType_XYZ"))
```

<a id="sym-333893"></a>

## FDataRegistryToolsSpec::Define::__anon06cfa9b80b02

Plugins/Experimental/Toolsets/DataRegistryToolset/Source/DataRegistryToolset/Private/Tests/DataRegistryToolsTest.cpp, строка 163 · function

```
FDataRegistryToolsSpec::Define::__anon06cfa9b80b02()
```

Лямбда AST · строки 163–184

```
162 Захват лямбды — [this]
164 Вызывает It(TEXT("Returns valid JSON"), [this]() { FString RegName; if (!TryGetFirstRegistryName(RegName)) { return; } const FString Schema = UDataRegistryTools::GetSchema(RegName); TestFalse(TEXT("Schema not empty"), Schema.IsEmpty()); TestNotNull(TEXT("Schema parses as JSON"), ParseJson(Schema).Get()); })
176 Вызывает It(TEXT("Invalid registry raises script error"), [this]() { ExceptionHandler->CaptureErrorsIn([]() { UDataRegistryTools::GetSchema(TEXT("NonExistentRegistryType_XYZ")); }); ExpectExceptionContains(TEXT("Registry 'NonExistentRegistryType_XYZ' not found")); })
```

<a id="sym-333894"></a>

## FDataRegistryToolsSpec::Define::__anon06cfa9b80b02::__anon06cfa9b80c02

Plugins/Experimental/Toolsets/DataRegistryToolset/Source/DataRegistryToolset/Private/Tests/DataRegistryToolsTest.cpp, строка 165 · function

```
FDataRegistryToolsSpec::Define::__anon06cfa9b80b02::__anon06cfa9b80c02()
```

Лямбда AST · строки 165–174

```
164 Захват лямбды — [this]
166 Объявляет — FString RegName;
167 Если (!TryGetFirstRegistryName(RegName))
169   Завершает вызов без значения
171 Объявляет — const FString Schema = UDataRegistryTools::GetSchema(RegName);
172 Вызывает TestFalse(TEXT("Schema not empty"), Schema.IsEmpty())
173 Вызывает TestNotNull(TEXT("Schema parses as JSON"), ParseJson(Schema).Get())
```

<a id="sym-333895"></a>

## FDataRegistryToolsSpec::Define::__anon06cfa9b80b02::__anon06cfa9b80d02

Plugins/Experimental/Toolsets/DataRegistryToolset/Source/DataRegistryToolset/Private/Tests/DataRegistryToolsTest.cpp, строка 177 · function

```
FDataRegistryToolsSpec::Define::__anon06cfa9b80b02::__anon06cfa9b80d02()
```

Лямбда AST · строки 177–183

```
176 Захват лямбды — [this]
178 Вызывает ExceptionHandler->CaptureErrorsIn([]() { UDataRegistryTools::GetSchema(TEXT("NonExistentRegistryType_XYZ")); })
182 Вызывает ExpectExceptionContains(TEXT("Registry 'NonExistentRegistryType_XYZ' not found"))
```

<a id="sym-333896"></a>

## FDataRegistryToolsSpec::Define::__anon06cfa9b80b02::__anon06cfa9b80d02::__anon06cfa9b80e02

Plugins/Experimental/Toolsets/DataRegistryToolset/Source/DataRegistryToolset/Private/Tests/DataRegistryToolsTest.cpp, строка 179 · function

```
FDataRegistryToolsSpec::Define::__anon06cfa9b80b02::__anon06cfa9b80d02::__anon06cfa9b80e02()
```

Лямбда AST · строки 179–181

```
178 Захват лямбды — []
180 Вызывает UDataRegistryTools::GetSchema(TEXT("NonExistentRegistryType_XYZ"))
```

<a id="sym-333897"></a>

## FDataRegistryToolsSpec::Define::__anon06cfa9b80f02

Plugins/Experimental/Toolsets/DataRegistryToolset/Source/DataRegistryToolset/Private/Tests/DataRegistryToolsTest.cpp, строка 187 · function

```
FDataRegistryToolsSpec::Define::__anon06cfa9b80f02()
```

Лямбда AST · строки 187–223

```
186 Захват лямбды — [this]
188 Вызывает It(TEXT("Returns an array"), [this]() { FString RegName; if (!TryGetFirstRegistryName(RegName)) { return; } TArray<FString> Items = UDataRegistryTools::ListItems(RegName); TestTrue(TEXT("Array is valid (possibly empty)"), Items.Num() >= 0); })
199 Вызывает It(TEXT("Returns one entry per registry item"), [this]() { FString RegName; if (!TryGetFirstRegistryNameWithItems(RegName)) { return; } const FDataRegistryInfo Info = UDataRegistryTools::GetRegistryInfo(RegName); TArray<FString> Items = UDataRegistryTools::ListItems(RegName); TestEqual(TEXT("count matches item_count"), Items.Num(), Info.ItemCount); for (const FString& Name : Items) { TestFalse(TEXT("item name is non-empty"), Name.IsEmpty()); } })
215 Вызывает It(TEXT("Invalid registry raises script error"), [this]() { ExceptionHandler->CaptureErrorsIn([]() { UDataRegistryTools::ListItems(TEXT("NonExistentRegistryType_XYZ")); }); ExpectExceptionContains(TEXT("Registry 'NonExistentRegistryType_XYZ' not found")); })
```

<a id="sym-333898"></a>

## FDataRegistryToolsSpec::Define::__anon06cfa9b80f02::__anon06cfa9b81002

Plugins/Experimental/Toolsets/DataRegistryToolset/Source/DataRegistryToolset/Private/Tests/DataRegistryToolsTest.cpp, строка 189 · function

```
FDataRegistryToolsSpec::Define::__anon06cfa9b80f02::__anon06cfa9b81002()
```

Лямбда AST · строки 189–197

```
188 Захват лямбды — [this]
190 Объявляет — FString RegName;
191 Если (!TryGetFirstRegistryName(RegName))
193   Завершает вызов без значения
195 Объявляет — TArray<FString> Items = UDataRegistryTools::ListItems(RegName);
196 Вызывает TestTrue(TEXT("Array is valid (possibly empty)"), Items.Num() >= 0)
```

<a id="sym-333899"></a>

## FDataRegistryToolsSpec::Define::__anon06cfa9b80f02::__anon06cfa9b81102

Plugins/Experimental/Toolsets/DataRegistryToolset/Source/DataRegistryToolset/Private/Tests/DataRegistryToolsTest.cpp, строка 200 · function

```
FDataRegistryToolsSpec::Define::__anon06cfa9b80f02::__anon06cfa9b81102()
```

Лямбда AST · строки 200–213

```
199 Захват лямбды — [this]
201 Объявляет — FString RegName;
202 Если (!TryGetFirstRegistryNameWithItems(RegName))
204   Завершает вызов без значения
206 Объявляет — const FDataRegistryInfo Info = UDataRegistryTools::GetRegistryInfo(RegName);
207 Объявляет — TArray<FString> Items = UDataRegistryTools::ListItems(RegName);
208 Вызывает TestEqual(TEXT("count matches item_count"), Items.Num(), Info.ItemCount)
209 Перебор — for (const FString& Name : Items)
211   Вызывает TestFalse(TEXT("item name is non-empty"), Name.IsEmpty())
```

<a id="sym-333900"></a>

## FDataRegistryToolsSpec::Define::__anon06cfa9b80f02::__anon06cfa9b81202

Plugins/Experimental/Toolsets/DataRegistryToolset/Source/DataRegistryToolset/Private/Tests/DataRegistryToolsTest.cpp, строка 216 · function

```
FDataRegistryToolsSpec::Define::__anon06cfa9b80f02::__anon06cfa9b81202()
```

Лямбда AST · строки 216–222

```
215 Захват лямбды — [this]
217 Вызывает ExceptionHandler->CaptureErrorsIn([]() { UDataRegistryTools::ListItems(TEXT("NonExistentRegistryType_XYZ")); })
221 Вызывает ExpectExceptionContains(TEXT("Registry 'NonExistentRegistryType_XYZ' not found"))
```

<a id="sym-333901"></a>

## FDataRegistryToolsSpec::Define::__anon06cfa9b80f02::__anon06cfa9b81202::__anon06cfa9b81302

Plugins/Experimental/Toolsets/DataRegistryToolset/Source/DataRegistryToolset/Private/Tests/DataRegistryToolsTest.cpp, строка 218 · function

```
FDataRegistryToolsSpec::Define::__anon06cfa9b80f02::__anon06cfa9b81202::__anon06cfa9b81302()
```

Лямбда AST · строки 218–220

```
217 Захват лямбды — []
219 Вызывает UDataRegistryTools::ListItems(TEXT("NonExistentRegistryType_XYZ"))
```

<a id="sym-333902"></a>

## FDataRegistryToolsSpec::Define::__anon06cfa9b81402

Plugins/Experimental/Toolsets/DataRegistryToolset/Source/DataRegistryToolset/Private/Tests/DataRegistryToolsTest.cpp, строка 226 · function

```
FDataRegistryToolsSpec::Define::__anon06cfa9b81402()
```

Лямбда AST · строки 226–283

```
225 Захват лямбды — [this]
227 Вызывает It(TEXT("Returns map keyed by item name"), [this]() { FString RegName; if (!TryGetFirstRegistryNameWithItems(RegName)) { return; } TArray<FString> AllItems = UDataRegistryTools::ListItems(RegName); if (AllItems.IsEmpty()) { return; } const TArray<FString> Probe({ AllItems[0] }); const TMap<FString, FInstancedStruct> Items = UDataRegistryTools::GetItems(RegName, Probe); TestTrue(TEXT("Map contains requested item name"), Items.Contains(Probe[0])); if (const FInstancedStruct* Found = Items.Find(Probe[0])) { TestNotNull(TEXT("Item has a script struct"), Found->GetScriptStruct()); } })
249 Вызывает It(TEXT("Missing items are omitted from result"), [this]() { FString RegName; if (!TryGetFirstRegistryName(RegName)) { return; } const TMap<FString, FInstancedStruct> Items = UDataRegistryTools::GetItems( RegName, TArray<FString>({ TEXT("NonExistentItem_XYZ_12345") })); TestEqual(TEXT("Missing name is absent from result"), Items.Num(), 0); })
261 Вызывает It(TEXT("Empty names returns empty map"), [this]() { FString RegName; if (!TryGetFirstRegistryName(RegName)) { return; } const TMap<FString, FInstancedStruct> Items = UDataRegistryTools::GetItems(RegName, TArray<FString>()); TestEqual(TEXT("Map is empty"), Items.Num(), 0); })
273 Вызывает It(TEXT("Invalid registry raises script error"), [this]() { ExceptionHandler->CaptureErrorsIn([]() { UDataRegistryTools::GetItems( TEXT("NonExistentRegistryType_XYZ"), TArray<FString>({ TEXT("SomeItem") })); }); ExpectExceptionContains(TEXT("Registry 'NonExistentRegistryType_XYZ' not found")); })
```

<a id="sym-333903"></a>

## FDataRegistryToolsSpec::Define::__anon06cfa9b81402::__anon06cfa9b81502

Plugins/Experimental/Toolsets/DataRegistryToolset/Source/DataRegistryToolset/Private/Tests/DataRegistryToolsTest.cpp, строка 228 · function

```
FDataRegistryToolsSpec::Define::__anon06cfa9b81402::__anon06cfa9b81502()
```

Лямбда AST · строки 228–247

```
227 Захват лямбды — [this]
229 Объявляет — FString RegName;
230 Если (!TryGetFirstRegistryNameWithItems(RegName))
232   Завершает вызов без значения
234 Объявляет — TArray<FString> AllItems = UDataRegistryTools::ListItems(RegName);
235 Если (AllItems.IsEmpty())
237   Завершает вызов без значения
239 Объявляет — const TArray<FString> Probe({ AllItems[0] });
240 Объявляет — const TMap<FString, FInstancedStruct> Items = UDataRegistryTools::GetItems(RegName, Probe);
242 Вызывает TestTrue(TEXT("Map contains requested item name"), Items.Contains(Probe[0]))
243 Если (const FInstancedStruct* Found = Items.Find(Probe[0]))
245   Вызывает TestNotNull(TEXT("Item has a script struct"), Found->GetScriptStruct())
```

<a id="sym-333904"></a>

## FDataRegistryToolsSpec::Define::__anon06cfa9b81402::__anon06cfa9b81602

Plugins/Experimental/Toolsets/DataRegistryToolset/Source/DataRegistryToolset/Private/Tests/DataRegistryToolsTest.cpp, строка 250 · function

```
FDataRegistryToolsSpec::Define::__anon06cfa9b81402::__anon06cfa9b81602()
```

Лямбда AST · строки 250–259

```
249 Захват лямбды — [this]
251 Объявляет — FString RegName;
252 Если (!TryGetFirstRegistryName(RegName))
254   Завершает вызов без значения
256 Объявляет — const TMap<FString, FInstancedStruct> Items = UDataRegistryTools::GetItems( RegName, TArray<FString>({ TEXT("NonExistentItem_XYZ_12345") }));
258 Вызывает TestEqual(TEXT("Missing name is absent from result"), Items.Num(), 0)
```

<a id="sym-333905"></a>

## FDataRegistryToolsSpec::Define::__anon06cfa9b81402::__anon06cfa9b81702

Plugins/Experimental/Toolsets/DataRegistryToolset/Source/DataRegistryToolset/Private/Tests/DataRegistryToolsTest.cpp, строка 262 · function

```
FDataRegistryToolsSpec::Define::__anon06cfa9b81402::__anon06cfa9b81702()
```

Лямбда AST · строки 262–271

```
261 Захват лямбды — [this]
263 Объявляет — FString RegName;
264 Если (!TryGetFirstRegistryName(RegName))
266   Завершает вызов без значения
268 Объявляет — const TMap<FString, FInstancedStruct> Items = UDataRegistryTools::GetItems(RegName, TArray<FString>());
270 Вызывает TestEqual(TEXT("Map is empty"), Items.Num(), 0)
```

<a id="sym-333906"></a>

## FDataRegistryToolsSpec::Define::__anon06cfa9b81402::__anon06cfa9b81802

Plugins/Experimental/Toolsets/DataRegistryToolset/Source/DataRegistryToolset/Private/Tests/DataRegistryToolsTest.cpp, строка 274 · function

```
FDataRegistryToolsSpec::Define::__anon06cfa9b81402::__anon06cfa9b81802()
```

Лямбда AST · строки 274–282

```
273 Захват лямбды — [this]
275 Вызывает ExceptionHandler->CaptureErrorsIn([]() { UDataRegistryTools::GetItems( TEXT("NonExistentRegistryType_XYZ"), TArray<FString>({ TEXT("SomeItem") })); })
281 Вызывает ExpectExceptionContains(TEXT("Registry 'NonExistentRegistryType_XYZ' not found"))
```

<a id="sym-333907"></a>

## FDataRegistryToolsSpec::Define::__anon06cfa9b81402::__anon06cfa9b81802::__anon06cfa9b81902

Plugins/Experimental/Toolsets/DataRegistryToolset/Source/DataRegistryToolset/Private/Tests/DataRegistryToolsTest.cpp, строка 276 · function

```
FDataRegistryToolsSpec::Define::__anon06cfa9b81402::__anon06cfa9b81802::__anon06cfa9b81902()
```

Лямбда AST · строки 276–280

```
275 Захват лямбды — []
277 Вызывает UDataRegistryTools::GetItems( TEXT("NonExistentRegistryType_XYZ"), TArray<FString>({ TEXT("SomeItem") }))
```

<a id="sym-333908"></a>

## FDataRegistryToolsSpec::Define::__anon06cfa9b81a02

Plugins/Experimental/Toolsets/DataRegistryToolset/Source/DataRegistryToolset/Private/Tests/DataRegistryToolsTest.cpp, строка 286 · function

```
FDataRegistryToolsSpec::Define::__anon06cfa9b81a02()
```

Лямбда AST · строки 286–307

```
285 Захват лямбды — [this]
287 Вызывает It(TEXT("Returns an array"), [this]() { FString RegName; if (!TryGetFirstRegistryName(RegName)) { return; } TArray<FDataRegistrySourceSummary> Sources = UDataRegistryTools::ListDataSources(RegName); TestTrue(TEXT("Array is valid (possibly empty)"), Sources.Num() >= 0); })
299 Вызывает It(TEXT("Invalid registry raises script error"), [this]() { ExceptionHandler->CaptureErrorsIn([]() { UDataRegistryTools::ListDataSources(TEXT("NonExistentRegistryType_XYZ")); }); ExpectExceptionContains(TEXT("Registry 'NonExistentRegistryType_XYZ' not found")); })
```

<a id="sym-333909"></a>

## FDataRegistryToolsSpec::Define::__anon06cfa9b81a02::__anon06cfa9b81b02

Plugins/Experimental/Toolsets/DataRegistryToolset/Source/DataRegistryToolset/Private/Tests/DataRegistryToolsTest.cpp, строка 288 · function

```
FDataRegistryToolsSpec::Define::__anon06cfa9b81a02::__anon06cfa9b81b02()
```

Лямбда AST · строки 288–297

```
287 Захват лямбды — [this]
289 Объявляет — FString RegName;
290 Если (!TryGetFirstRegistryName(RegName))
292   Завершает вызов без значения
294 Объявляет — TArray<FDataRegistrySourceSummary> Sources = UDataRegistryTools::ListDataSources(RegName);
296 Вызывает TestTrue(TEXT("Array is valid (possibly empty)"), Sources.Num() >= 0)
```

<a id="sym-333910"></a>

## FDataRegistryToolsSpec::Define::__anon06cfa9b81a02::__anon06cfa9b81c02

Plugins/Experimental/Toolsets/DataRegistryToolset/Source/DataRegistryToolset/Private/Tests/DataRegistryToolsTest.cpp, строка 300 · function

```
FDataRegistryToolsSpec::Define::__anon06cfa9b81a02::__anon06cfa9b81c02()
```

Лямбда AST · строки 300–306

```
299 Захват лямбды — [this]
301 Вызывает ExceptionHandler->CaptureErrorsIn([]() { UDataRegistryTools::ListDataSources(TEXT("NonExistentRegistryType_XYZ")); })
305 Вызывает ExpectExceptionContains(TEXT("Registry 'NonExistentRegistryType_XYZ' not found"))
```

<a id="sym-333911"></a>

## FDataRegistryToolsSpec::Define::__anon06cfa9b81a02::__anon06cfa9b81c02::__anon06cfa9b81d02

Plugins/Experimental/Toolsets/DataRegistryToolset/Source/DataRegistryToolset/Private/Tests/DataRegistryToolsTest.cpp, строка 302 · function

```
FDataRegistryToolsSpec::Define::__anon06cfa9b81a02::__anon06cfa9b81c02::__anon06cfa9b81d02()
```

Лямбда AST · строки 302–304

```
301 Захват лямбды — []
303 Вызывает UDataRegistryTools::ListDataSources(TEXT("NonExistentRegistryType_XYZ"))
```

<a id="sym-333912"></a>

## FDataRegistryToolsSpec::Define::__anon06cfa9b81e02

Plugins/Experimental/Toolsets/DataRegistryToolset/Source/DataRegistryToolset/Private/Tests/DataRegistryToolsTest.cpp, строка 310 · function

```
FDataRegistryToolsSpec::Define::__anon06cfa9b81e02()
```

Лямбда AST · строки 310–331

```
309 Захват лямбды — [this]
311 Вызывает It(TEXT("Returns an array"), [this]() { FString RegName; if (!TryGetFirstRegistryName(RegName)) { return; } TArray<FDataRegistrySourceSummary> Sources = UDataRegistryTools::ListRuntimeSources(RegName); TestTrue(TEXT("Array is valid (possibly empty)"), Sources.Num() >= 0); })
323 Вызывает It(TEXT("Invalid registry raises script error"), [this]() { ExceptionHandler->CaptureErrorsIn([]() { UDataRegistryTools::ListRuntimeSources(TEXT("NonExistentRegistryType_XYZ")); }); ExpectExceptionContains(TEXT("Registry 'NonExistentRegistryType_XYZ' not found")); })
```

<a id="sym-333913"></a>

## FDataRegistryToolsSpec::Define::__anon06cfa9b81e02::__anon06cfa9b81f02

Plugins/Experimental/Toolsets/DataRegistryToolset/Source/DataRegistryToolset/Private/Tests/DataRegistryToolsTest.cpp, строка 312 · function

```
FDataRegistryToolsSpec::Define::__anon06cfa9b81e02::__anon06cfa9b81f02()
```

Лямбда AST · строки 312–321

```
311 Захват лямбды — [this]
313 Объявляет — FString RegName;
314 Если (!TryGetFirstRegistryName(RegName))
316   Завершает вызов без значения
318 Объявляет — TArray<FDataRegistrySourceSummary> Sources = UDataRegistryTools::ListRuntimeSources(RegName);
320 Вызывает TestTrue(TEXT("Array is valid (possibly empty)"), Sources.Num() >= 0)
```

<a id="sym-333914"></a>

## FDataRegistryToolsSpec::Define::__anon06cfa9b81e02::__anon06cfa9b82002

Plugins/Experimental/Toolsets/DataRegistryToolset/Source/DataRegistryToolset/Private/Tests/DataRegistryToolsTest.cpp, строка 324 · function

```
FDataRegistryToolsSpec::Define::__anon06cfa9b81e02::__anon06cfa9b82002()
```

Лямбда AST · строки 324–330

```
323 Захват лямбды — [this]
325 Вызывает ExceptionHandler->CaptureErrorsIn([]() { UDataRegistryTools::ListRuntimeSources(TEXT("NonExistentRegistryType_XYZ")); })
329 Вызывает ExpectExceptionContains(TEXT("Registry 'NonExistentRegistryType_XYZ' not found"))
```

<a id="sym-333915"></a>

## FDataRegistryToolsSpec::Define::__anon06cfa9b81e02::__anon06cfa9b82002::__anon06cfa9b82102

Plugins/Experimental/Toolsets/DataRegistryToolset/Source/DataRegistryToolset/Private/Tests/DataRegistryToolsTest.cpp, строка 326 · function

```
FDataRegistryToolsSpec::Define::__anon06cfa9b81e02::__anon06cfa9b82002::__anon06cfa9b82102()
```

Лямбда AST · строки 326–328

```
325 Захват лямбды — []
327 Вызывает UDataRegistryTools::ListRuntimeSources(TEXT("NonExistentRegistryType_XYZ"))
```

<a id="sym-333916"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/Toolsets/DataflowAgent/Source/DataflowAgent/Private/DataflowAgentModule.cpp, строка 9 · prototype

```
DEFINE_LOG_CATEGORY(LogDataflowAgent)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-333917"></a>

## FDataflowAgentModule::StartupModule

Plugins/Experimental/Toolsets/DataflowAgent/Source/DataflowAgent/Private/DataflowAgentModule.cpp, строка 13 · function

```
void FDataflowAgentModule::StartupModule()
```

AST · строки 13–16

```
15 Вызывает UToolsetRegistry::RegisterToolsetClass(UDataflowAgentToolset::StaticClass())
```

<a id="sym-333918"></a>

## FDataflowAgentModule::ShutdownModule

Plugins/Experimental/Toolsets/DataflowAgent/Source/DataflowAgent/Private/DataflowAgentModule.cpp, строка 18 · function

```
void FDataflowAgentModule::ShutdownModule()
```

AST · строки 18–21

```
20 Вызывает UToolsetRegistry::UnregisterToolsetClass(UDataflowAgentToolset::StaticClass())
```

<a id="sym-333919"></a>

## DataflowAgentToolset::JsonArrayToString

Plugins/Experimental/Toolsets/DataflowAgent/Source/DataflowAgent/Private/DataflowAgentToolset.cpp, строка 46 · function

```
FString DataflowAgentToolset::JsonArrayToString(const TArray<TSharedPtr<FJsonValue>> & Array)
```

AST · строки 46–53

```
48 Объявляет — FString Out;
49 Объявляет — TSharedRef<TJsonWriter<TCHAR, TCondensedJsonPrintPolicy<TCHAR>>> Writer = TJsonWriterFactory<TCHAR, TCondensedJsonPrintPolicy<TCHAR>>::Create(&Out);
51 Вызывает FJsonSerializer::Serialize(Array, Writer)
52 Возвращает Out
```

<a id="sym-333920"></a>

## DataflowAgentToolset::JsonObjectToString

Plugins/Experimental/Toolsets/DataflowAgent/Source/DataflowAgent/Private/DataflowAgentToolset.cpp, строка 56 · function

```
FString DataflowAgentToolset::JsonObjectToString(const TSharedPtr<FJsonObject> & Obj)
```

AST · строки 56–63

```
58 Объявляет — FString Out;
59 Объявляет — TSharedRef<TJsonWriter<TCHAR, TCondensedJsonPrintPolicy<TCHAR>>> Writer = TJsonWriterFactory<TCHAR, TCondensedJsonPrintPolicy<TCHAR>>::Create(&Out);
61 Вызывает FJsonSerializer::Serialize(Obj.ToSharedRef(), Writer)
62 Возвращает Out
```

<a id="sym-333921"></a>

## DataflowAgentToolset::ParseJsonObject

Plugins/Experimental/Toolsets/DataflowAgent/Source/DataflowAgent/Private/DataflowAgentToolset.cpp, строка 66 · function

```
TSharedPtr<FJsonObject> DataflowAgentToolset::ParseJsonObject(const FString & JsonStr)
```

AST · строки 66–72

```
68 Объявляет — TSharedPtr<FJsonObject> Obj;
69 Объявляет — TSharedRef<TJsonReader<>> Reader = TJsonReaderFactory<>::Create(JsonStr);
70 Вызывает FJsonSerializer::Deserialize(Reader, Obj)
71 Возвращает Obj
```

<a id="sym-333922"></a>

## DataflowAgentToolset::FindNodeStruct

Plugins/Experimental/Toolsets/DataflowAgent/Source/DataflowAgent/Private/DataflowAgentToolset.cpp, строка 78 · function

```
UScriptStruct * DataflowAgentToolset::FindNodeStruct(FName TypeName)
```

AST · строки 78–94

```
80 Объявляет — FString StructName = TypeName.ToString();
82 Если (StructName.Len() > 1 && StructName[0] == TEXT('F'))
84   Записывает в StructName значение StructName.RightChop(1)
86 Цикл — for (TObjectIterator<UScriptStruct> It; It; ++It)
88   Если ((*It)->GetName() == StructName)
90     Возвращает *It
93 Возвращает nullptr
```

<a id="sym-333923"></a>

## DataflowAgentToolset::GetNodePinsJson

Plugins/Experimental/Toolsets/DataflowAgent/Source/DataflowAgent/Private/DataflowAgentToolset.cpp, строка 97 · function

```
TArray<TSharedPtr<FJsonValue>> DataflowAgentToolset::GetNodePinsJson(const FDataflowNode * Node,UE::Dataflow::FPin::EDirection Direction)
```

AST · строки 97–111

```
99 Объявляет — TArray<TSharedPtr<FJsonValue>> Result;
100 Если (!Node)
100   Возвращает Result
102 Перебор — for (const UE::Dataflow::FPin& Pin : Node->GetPins())
104   Если (Pin.Direction != Direction)
104     Переходит к следующей итерации — continue;
105   Объявляет — TSharedPtr<FJsonObject> PinObj = MakeShared<FJsonObject>();
106   Вызывает PinObj->SetStringField(TEXT("name"), Pin.Name.ToString())
107   Вызывает PinObj->SetStringField(TEXT("type"), Pin.Type.ToString())
108   Вызывает Result.Add(MakeShared<FJsonValueObject>(PinObj))
110 Возвращает Result
```

<a id="sym-333924"></a>

## DataflowAgentToolset::GetNodePropertiesJson

Plugins/Experimental/Toolsets/DataflowAgent/Source/DataflowAgent/Private/DataflowAgentToolset.cpp, строка 114 · function

```
TArray<TSharedPtr<FJsonValue>> DataflowAgentToolset::GetNodePropertiesJson(const FDataflowNode * Node,UScriptStruct * NodeStruct)
```

AST · строки 114–139

```
116 Объявляет — TArray<TSharedPtr<FJsonValue>> Result;
117 Если (!Node || !NodeStruct)
117   Возвращает Result
120 Цикл — for (TFieldIterator<FProperty> PropIt(NodeStruct, EFieldIteratorFlags::IncludeSuper); PropIt; ++PropIt)
122   Объявляет — const FProperty* Prop = *PropIt;
123   Если (!Prop->HasAnyPropertyFlags(CPF_Edit))
123     Переходит к следующей итерации — continue;
126   Если (Prop->GetOwnerStruct() == FDataflowNode::StaticStruct())
126     Переходит к следующей итерации — continue;
128   Объявляет — TSharedPtr<FJsonObject> PropObj = MakeShared<FJsonObject>();
129   Вызывает PropObj->SetStringField(TEXT("name"), Prop->GetName())
130   Вызывает PropObj->SetStringField(TEXT("type"), Prop->GetCPPType())
132   Объявляет — FString DefaultValue;
133   Вызывает Prop->ExportTextItem_Direct(DefaultValue, Prop->ContainerPtrToValuePtr<void>(Node), nullptr, nullptr, PPF_None)
134   Вызывает PropObj->SetStringField(TEXT("default"), DefaultValue)
136   Вызывает Result.Add(MakeShared<FJsonValueObject>(PropObj))
138 Возвращает Result
```

<a id="sym-333925"></a>

## DataflowAgentToolset::ApplyJsonToNode

Plugins/Experimental/Toolsets/DataflowAgent/Source/DataflowAgent/Private/DataflowAgentToolset.cpp, строка 145 · function

```
bool DataflowAgentToolset::ApplyJsonToNode(FDataflowNode * Node,UScriptStruct * NodeStruct,const TSharedPtr<FJsonObject> & JsonParams)
```

AST · строки 145–195

```
147 Если (!Node || !NodeStruct || !JsonParams.IsValid())
147   Возвращает false
149 Объявляет — bool bAllSucceeded = true;
150 Перебор — for (const auto& Pair : JsonParams->Values)
152   Объявляет — FProperty* Property = NodeStruct->FindPropertyByName(FName(*Pair.Key));
153   Если (!Property)
156     Цикл — for (TFieldIterator<FProperty> PropIt(NodeStruct, EFieldIteratorFlags::IncludeSuper); PropIt; ++PropIt)
158       Если ((*PropIt)->GetName().Equals(*Pair.Key, ESearchCase::IgnoreCase))
160         Записывает в Property значение *PropIt
161         Выходит из ближайшего цикла или switch — break;
166   Если (!Property)
168     Вызывает UE_LOGF(LogTemp, Warning, "DataflowAgentToolset: Property '%ls' not found on node type", *Pair.Key)
169     Записывает в bAllSucceeded значение false
170     Переходит к следующей итерации — continue;
173   Объявляет — void* PropertyValue = Property->ContainerPtrToValuePtr<void>(Node);
174   Если (!FJsonObjectConverter::JsonValueToUProperty(Pair.Value, Property, PropertyValue, 0, 0, false, nullptr))
176     Вызывает UE_LOGF(LogTemp, Error, "DataflowAgentToolset : Failed to convert Json to property: %ls", *Pair.Key)
177     Возвращает false
194 Возвращает bAllSucceeded
```

<a id="sym-333926"></a>

## DataflowAgentToolset::FindClass

Plugins/Experimental/Toolsets/DataflowAgent/Source/DataflowAgent/Private/DataflowAgentToolset.cpp, строка 201 · function

```
UClass * DataflowAgentToolset::FindClass(FName ClassName)
```

AST · строки 201–217

```
203 Объявляет — FString Name = ClassName.ToString();
205 Если (Name.Len() > 1 && (Name[0] == TEXT('U') || Name[0] == TEXT('A')))
207   Записывает в Name значение Name.RightChop(1)
209 Цикл — for (TObjectIterator<UClass> It; It; ++It)
211   Если ((*It)->GetName() == Name)
213     Возвращает *It
216 Возвращает nullptr
```

<a id="sym-333927"></a>

## DataflowAgentToolset::GetDataflowFromEdNode

Plugins/Experimental/Toolsets/DataflowAgent/Source/DataflowAgent/Private/DataflowAgentToolset.cpp, строка 220 · function

```
UDataflow * DataflowAgentToolset::GetDataflowFromEdNode(const UDataflowEdNode * EdNode)
```

AST · строки 220–224

```
222 Если (!EdNode)
222   Возвращает nullptr
223 Возвращает UDataflow::GetDataflowAssetFromEdGraph(EdNode->GetGraph())
```

<a id="sym-333928"></a>

## DataflowAgentToolset::ResolveDataflowCompatibleClass

Plugins/Experimental/Toolsets/DataflowAgent/Source/DataflowAgent/Private/DataflowAgentToolset.cpp, строка 233 · function

```
UClass * DataflowAgentToolset::ResolveDataflowCompatibleClass(const FString & ClassName)
```

AST · строки 233–272

```
235 Если (ClassName.IsEmpty())
237   Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("ClassName must be provided"))
238   Возвращает nullptr
244 Объявляет — UClass* Class = UClass::TryFindTypeSlow<UClass>(ClassName);
245 Если (!Class)
247   Записывает в Class значение FindClass(FName(*ClassName))
249 Если (!Class)
251   Вызывает UKismetSystemLibrary::RaiseScriptError(FString::Printf( TEXT("Unknown class '%s'"), *ClassName))
253   Возвращает nullptr
256 Если (Class->HasAnyClassFlags(CLASS_Abstract | CLASS_Deprecated | CLASS_NewerVersionExists))
258   Вызывает UKismetSystemLibrary::RaiseScriptError(FString::Printf( TEXT("Class '%s' is abstract or deprecated"), *ClassName))
260   Возвращает nullptr
263 Если (!Class->ImplementsInterface(UDataflowInstanceInterface::StaticClass()))
265   Вызывает UKismetSystemLibrary::RaiseScriptError(FString::Printf( TEXT("Class '%s' is not Dataflow-compatible (does not implement IDataflowInstanceInterface)"), *ClassName))
268   Возвращает nullptr
271 Возвращает Class
```

<a id="sym-333929"></a>

## UDataflowAgentToolset::CreateGraph

Plugins/Experimental/Toolsets/DataflowAgent/Source/DataflowAgent/Private/DataflowAgentToolset.cpp, строка 279 · function

```
FString UDataflowAgentToolset::CreateGraph(const FString & Name,const FString & Path)
```

AST · строки 279–306

```
281 Если (Name.IsEmpty())
283   Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("Name parameter must be provided"))
284   Возвращает {}
287 Объявляет — const FString TargetPath = Path.IsEmpty() ? TEXT("/Game") : Path;
288 Объявляет — const FString FullPath = TargetPath / Name;
290 Объявляет — FAssetToolsModule& AssetToolsModule = FAssetToolsModule::GetModule();
291 Объявляет — FString UniqueAssetName;
292 Объявляет — FString PackageNameToUse;
293 Вызывает AssetToolsModule.Get().CreateUniqueAssetName(FullPath, FString(), PackageNameToUse, UniqueAssetName)
294 Объявляет — const FString PackagePath = FPackageName::GetLongPackagePath(PackageNameToUse);
296 Объявляет — UObject* NewAsset = AssetToolsModule.Get().CreateAsset(UniqueAssetName, PackagePath, UDataflow::StaticClass(), nullptr);
297 Объявляет — UDataflow* Graph = Cast<UDataflow>(NewAsset);
298 Если (!Graph)
300   Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("Could not create Dataflow asset"))
301   Возвращает {}
304 Вызывает Graph->MarkPackageDirty()
305 Возвращает Graph->GetPathName()
```

<a id="sym-333930"></a>

## UDataflowAgentToolset::GetGraphStructure

Plugins/Experimental/Toolsets/DataflowAgent/Source/DataflowAgent/Private/DataflowAgentToolset.cpp, строка 308 · function

```
FString UDataflowAgentToolset::GetGraphStructure(const UDataflow * Graph)
```

AST · строки 308–401

```
310 Если (!Graph)
312   Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("Error: No Dataflow asset provided"))
313   Возвращает {}
316 Объявляет — TSharedPtr<const UE::Dataflow::FGraph> DataflowGraph = Graph->GetDataflow();
317 Если (!DataflowGraph.IsValid())
319   Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("Error: Dataflow asset has no internal graph"))
320   Возвращает {}
323 Объявляет — TSharedPtr<FJsonObject> Root = MakeShared<FJsonObject>();
324 Вызывает Root->SetStringField(TEXT("name"), Graph->GetFName().ToString())
327 Объявляет — TArray<TSharedPtr<FJsonValue>> NodesJson;
328 Перебор — for (const TSharedPtr<FDataflowNode>& Node : DataflowGraph->GetNodes())
330   Если (!Node.IsValid())
330     Переходит к следующей итерации — continue;
331   Объявляет — TSharedPtr<FJsonObject> NodeObj = MakeShared<FJsonObject>();
332   Вызывает NodeObj->SetStringField(TEXT("name"), Node->GetName().ToString())
333   Вызывает NodeObj->SetStringField(TEXT("type"), Node->GetType().ToString())
334   Вызывает NodeObj->SetStringField(TEXT("guid"), Node->GetGuid().ToString())
337   Если (TObjectPtr<const UDataflowEdNode> EdNode = Graph->FindEdNodeByDataflowNodeGuid(Node->GetGuid()))
339     Вызывает NodeObj->SetNumberField(TEXT("posX"), EdNode->NodePosX)
340     Вызывает NodeObj->SetNumberField(TEXT("posY"), EdNode->NodePosY)
344   Вызывает NodeObj->SetArrayField(TEXT("inputPins"), DataflowAgentToolset::GetNodePinsJson(Node.Get(), UE::Dataflow::FPin::EDirection::INPUT))
346   Вызывает NodeObj->SetArrayField(TEXT("outputPins"), DataflowAgentToolset::GetNodePinsJson(Node.Get(), UE::Dataflow::FPin::EDirection::OUTPUT))
349   Вызывает NodesJson.Add(MakeShared<FJsonValueObject>(NodeObj))
351 Вызывает Root->SetArrayField(TEXT("nodes"), NodesJson)
354 Объявляет — TArray<TSharedPtr<FJsonValue>> ConnectionsJson;
355 Перебор — for (const UE::Dataflow::FLink& Link : DataflowGraph->GetConnections())
357   Объявляет — TSharedPtr<FJsonObject> LinkObj = MakeShared<FJsonObject>();
360   Если (TSharedPtr<const FDataflowNode> FromNode = DataflowGraph->FindBaseNode(Link.OutputNode))
362     Вызывает LinkObj->SetStringField(TEXT("fromNode"), FromNode->GetName().ToString())
364   Иначе
366     Вызывает LinkObj->SetStringField(TEXT("fromNodeGuid"), Link.OutputNode.ToString())
368   Вызывает LinkObj->SetStringField(TEXT("fromPinGuid"), Link.Output.ToString())
370   Если (TSharedPtr<const FDataflowNode> ToNode = DataflowGraph->FindBaseNode(Link.InputNode))
372     Вызывает LinkObj->SetStringField(TEXT("toNode"), ToNode->GetName().ToString())
374   Иначе
376     Вызывает LinkObj->SetStringField(TEXT("toNodeGuid"), Link.InputNode.ToString())
378   Вызывает LinkObj->SetStringField(TEXT("toPinGuid"), Link.Input.ToString())
381   Если (TSharedPtr<const FDataflowNode> FromNode = DataflowGraph->FindBaseNode(Link.OutputNode))
383     Если (const FDataflowOutput* Output = FromNode->FindOutput(Link.Output))
385       Вызывает LinkObj->SetStringField(TEXT("fromPin"), Output->GetName().ToString())
388   Если (TSharedPtr<const FDataflowNode> ToNode = DataflowGraph->FindBaseNode(Link.InputNode))
390     Если (const FDataflowInput* Input = ToNode->FindInput(Link.Input))
392       Вызывает LinkObj->SetStringField(TEXT("toPin"), Input->GetName().ToString())
396   Вызывает ConnectionsJson.Add(MakeShared<FJsonValueObject>(LinkObj))
398 Вызывает Root->SetArrayField(TEXT("connections"), ConnectionsJson)
400 Возвращает DataflowAgentToolset::JsonObjectToString(Root)
```

<a id="sym-333931"></a>

## UDataflowAgentToolset::ListNodeTypes

Plugins/Experimental/Toolsets/DataflowAgent/Source/DataflowAgent/Private/DataflowAgentToolset.cpp, строка 407 · function

```
FString UDataflowAgentToolset::ListNodeTypes(const bool bCommonOnly)
```

AST · строки 407–437

```
409 Объявляет — UE::Dataflow::FNodeFactory* Factory = UE::Dataflow::FNodeFactory::GetInstance();
410 Если (!Factory)
412   Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("Error: Dataflow NodeFactory not available"))
413   Возвращает {}
416 Объявляет — TArray<TSharedPtr<FJsonValue>> Result;
417 Перебор — for (const UE::Dataflow::FFactoryParameters& Params : Factory->RegisteredParameters())
419   Если (!Params.IsValid())
419     Переходит к следующей итерации — continue;
420   Если (bCommonOnly && (Params.IsDeprecated() || Params.IsExperimental()))
420     Переходит к следующей итерации — continue;
422   Объявляет — TSharedPtr<FJsonObject> NodeObj = MakeShared<FJsonObject>();
423   Вызывает NodeObj->SetStringField(TEXT("typeName"), Params.TypeName.ToString())
424   Вызывает NodeObj->SetStringField(TEXT("displayName"), Params.DisplayName.ToString())
425   Вызывает NodeObj->SetStringField(TEXT("category"), Params.Category.ToString())
426   Если (!Params.ToolTip.IsEmpty())
428     Вызывает NodeObj->SetStringField(TEXT("tooltip"), Params.ToolTip)
430   Вызывает NodeObj->SetBoolField(TEXT("isDeprecated"), Params.bIsDeprecated)
431   Вызывает NodeObj->SetBoolField(TEXT("isExperimental"), Params.bIsExperimental)
433   Вызывает Result.Add(MakeShared<FJsonValueObject>(NodeObj))
436 Возвращает DataflowAgentToolset::JsonArrayToString(Result)
```

<a id="sym-333932"></a>

## UDataflowAgentToolset::GetNodeTypeSchema

Plugins/Experimental/Toolsets/DataflowAgent/Source/DataflowAgent/Private/DataflowAgentToolset.cpp, строка 439 · function

```
FString UDataflowAgentToolset::GetNodeTypeSchema(const FString & TypeName)
```

AST · строки 439–484

```
441 Если (TypeName.IsEmpty())
443   Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("Error: TypeName must be provided"))
444   Возвращает {}
447 Объявляет — UE::Dataflow::FNodeFactory* Factory = UE::Dataflow::FNodeFactory::GetInstance();
448 Если (!Factory)
450   Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("Error: Dataflow NodeFactory not available"))
451   Возвращает {}
454 Объявляет — const UE::Dataflow::FFactoryParameters& Params = Factory->GetParameters(FName(*TypeName));
455 Если (!Params.IsValid())
457   Вызывает UKismetSystemLibrary::RaiseScriptError(FString::Printf(TEXT("Error: Node type '%s' not found"), *TypeName))
458   Возвращает {}
461 Объявляет — TSharedPtr<FJsonObject> Schema = MakeShared<FJsonObject>();
462 Вызывает Schema->SetStringField(TEXT("typeName"), Params.TypeName.ToString())
463 Вызывает Schema->SetStringField(TEXT("displayName"), Params.DisplayName.ToString())
464 Вызывает Schema->SetStringField(TEXT("category"), Params.Category.ToString())
465 Вызывает Schema->SetStringField(TEXT("tooltip"), Params.ToolTip)
466 Вызывает Schema->SetBoolField(TEXT("isDeprecated"), Params.bIsDeprecated)
467 Вызывает Schema->SetBoolField(TEXT("isExperimental"), Params.bIsExperimental)
469 Объявляет — const FDataflowNode* DefaultNode = Params.DefaultNodeObject.Get();
470 Вызывает Schema->SetArrayField(TEXT("inputPins"), DataflowAgentToolset::GetNodePinsJson(DefaultNode, UE::Dataflow::FPin::EDirection::INPUT))
472 Вызывает Schema->SetArrayField(TEXT("outputPins"), DataflowAgentToolset::GetNodePinsJson(DefaultNode, UE::Dataflow::FPin::EDirection::OUTPUT))
476 Объявляет — UScriptStruct* NodeStruct = DataflowAgentToolset::FindNodeStruct(Params.TypeName);
477 Если (NodeStruct && DefaultNode)
479   Вызывает Schema->SetArrayField(TEXT("properties"), DataflowAgentToolset::GetNodePropertiesJson(DefaultNode, NodeStruct))
483 Возвращает DataflowAgentToolset::JsonObjectToString(Schema)
```

<a id="sym-333933"></a>

## UDataflowAgentToolset::AddNode

Plugins/Experimental/Toolsets/DataflowAgent/Source/DataflowAgent/Private/DataflowAgentToolset.cpp, строка 490 · function

```
UDataflowEdNode * UDataflowAgentToolset::AddNode(UDataflow * Graph,const FString & TypeName,const FString & NodeName,const FString & JsonParams,const int32 X,const int32 Y)
```

AST · строки 490–570

```
498 Если (!Graph)
500   Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("Error: No Dataflow asset provided"))
501   Возвращает nullptr
503 Если (TypeName.IsEmpty())
505   Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("Error: TypeName must be provided"))
506   Возвращает nullptr
508 Если (NodeName.IsEmpty())
510   Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("Error: NodeName must be provided"))
511   Возвращает nullptr
514 Объявляет — UE::Dataflow::FNodeFactory* Factory = UE::Dataflow::FNodeFactory::GetInstance();
515 Если (!Factory)
517   Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("Error: Dataflow NodeFactory not available"))
518   Возвращает nullptr
521 Если (!Factory->GetParameters(FName(*TypeName)).IsValid())
523   Вызывает UKismetSystemLibrary::RaiseScriptError(FString::Printf(TEXT("Error: Node type '%s' not found"), *TypeName))
524   Возвращает nullptr
527 Объявляет — FScopedTransaction Transaction(INVTEXT("AddDataflowNodeToolCall"));
529 Объявляет — UDataflowEdNode* NewEdNode = UE::Dataflow::FEditAssetUtils::AddNewNode( Graph, FVector2D(X, Y), FName(*NodeName), FName(*TypeName), /*FromPin=*/nullptr);
532 Если (!NewEdNode)
534   Вызывает Transaction.Cancel()
535   Вызывает UKismetSystemLibrary::RaiseScriptError(FString::Printf( TEXT("Error: Failed to create node of type '%s'"), *TypeName))
537   Возвращает nullptr
541 Если (!JsonParams.IsEmpty())
543   Объявляет — TSharedPtr<FJsonObject> ParamsObj = DataflowAgentToolset::ParseJsonObject(JsonParams);
544   Если (!ParamsObj.IsValid())
546     Вызывает Transaction.Cancel()
547     Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("Error: Failed to parse JsonParams"))
548     Возвращает nullptr
551   Объявляет — TSharedPtr<FDataflowNode> DataflowNode = NewEdNode->GetDataflowNode();
552   Объявляет — UScriptStruct* NodeStruct = DataflowAgentToolset::FindNodeStruct(FName(*TypeName));
553   Если (NodeStruct && DataflowNode.IsValid())
555     Вызывает DataflowAgentToolset::ApplyJsonToNode(DataflowNode.Get(), NodeStruct, ParamsObj)
560 Если (TSharedPtr<FDataflowNode> DataflowNode = NewEdNode->GetDataflowNode())
562   Если (FGetDataflowVariableNode* VariableNode = DataflowNode->AsType<FGetDataflowVariableNode>())
564     Вызывает VariableNode->SetVariable(Graph, VariableNode->GetVariableName())
568 Вызывает Graph->MarkPackageDirty()
569 Возвращает NewEdNode
```

<a id="sym-333934"></a>

## UDataflowAgentToolset::UpdateNode

Plugins/Experimental/Toolsets/DataflowAgent/Source/DataflowAgent/Private/DataflowAgentToolset.cpp, строка 572 · function

```
void UDataflowAgentToolset::UpdateNode(UDataflowEdNode * Node,const FString & JsonParams)
```

AST · строки 572–623

```
574 Если (!Node)
576   Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("Error: No EdNode provided"))
577   Завершает вызов без значения
579 Если (JsonParams.IsEmpty())
581   Завершает вызов без значения
584 Объявляет — TSharedPtr<FDataflowNode> DataflowNode = Node->GetDataflowNode();
585 Если (!DataflowNode.IsValid())
587   Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("Error: EdNode has no associated Dataflow node"))
588   Завершает вызов без значения
591 Объявляет — TSharedPtr<FJsonObject> ParamsObj = DataflowAgentToolset::ParseJsonObject(JsonParams);
592 Если (!ParamsObj.IsValid())
594   Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("Error: Failed to parse JsonParams"))
595   Завершает вызов без значения
598 Объявляет — UScriptStruct* NodeStruct = DataflowAgentToolset::FindNodeStruct(DataflowNode->GetType());
599 Если (!NodeStruct)
601   Вызывает UKismetSystemLibrary::RaiseScriptError(FString::Printf( TEXT("Error: Could not find UScriptStruct for node type '%s'"), *DataflowNode->GetType().ToString()))
604   Завершает вызов без значения
607 Объявляет — FScopedTransaction Transaction(INVTEXT("UpdateDataflowNodeToolCall"));
608 Вызывает Node->Modify()
610 Если (!DataflowAgentToolset::ApplyJsonToNode(DataflowNode.Get(), NodeStruct, ParamsObj))
612   Вызывает Transaction.Cancel()
613   Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("Error: One or more properties could not be set"))
614   Завершает вызов без значения
617 Объявляет — UDataflow* DataflowAsset = DataflowAgentToolset::GetDataflowFromEdNode(Node);
618 Если (DataflowAsset)
620   Вызывает DataflowAsset->RefreshEdNode(Node)
621   Вызывает DataflowAsset->MarkPackageDirty()
```

<a id="sym-333935"></a>

## UDataflowAgentToolset::GetNodeInfo

Plugins/Experimental/Toolsets/DataflowAgent/Source/DataflowAgent/Private/DataflowAgentToolset.cpp, строка 625 · function

```
FString UDataflowAgentToolset::GetNodeInfo(UDataflowEdNode * Node)
```

AST · строки 625–672

```
627 Если (!Node)
629   Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("Error: No EdNode provided"))
630   Возвращает {}
633 Объявляет — TSharedPtr<const FDataflowNode> DataflowNode = Node->GetDataflowNode();
635 Объявляет — TSharedPtr<FJsonObject> Info = MakeShared<FJsonObject>();
636 Вызывает Info->SetStringField(TEXT("name"), Node->GetName())
637 Вызывает Info->SetStringField(TEXT("guid"), Node->GetDataflowNodeGuid().ToString())
638 Вызывает Info->SetNumberField(TEXT("posX"), Node->NodePosX)
639 Вызывает Info->SetNumberField(TEXT("posY"), Node->NodePosY)
641 Если (DataflowNode.IsValid())
643   Вызывает Info->SetStringField(TEXT("type"), DataflowNode->GetType().ToString())
644   Вызывает Info->SetStringField(TEXT("displayName"), DataflowNode->GetDisplayName().ToString())
645   Вызывает Info->SetStringField(TEXT("category"), DataflowNode->GetCategory().ToString())
647   Вызывает Info->SetArrayField(TEXT("inputPins"), DataflowAgentToolset::GetNodePinsJson(DataflowNode.Get(), UE::Dataflow::FPin::EDirection::INPUT))
649   Вызывает Info->SetArrayField(TEXT("outputPins"), DataflowAgentToolset::GetNodePinsJson(DataflowNode.Get(), UE::Dataflow::FPin::EDirection::OUTPUT))
653   Объявляет — UScriptStruct* NodeStruct = DataflowAgentToolset::FindNodeStruct(DataflowNode->GetType());
654   Если (NodeStruct)
656     Объявляет — TSharedPtr<FJsonObject> Props = MakeShared<FJsonObject>();
657     Цикл — for (TFieldIterator<FProperty> PropIt(NodeStruct, EFieldIteratorFlags::IncludeSuper); PropIt; ++PropIt)
659       Объявляет — const FProperty* Prop = *PropIt;
660       Если (!Prop->HasAnyPropertyFlags(CPF_Edit))
660         Переходит к следующей итерации — continue;
661       Если (Prop->GetOwnerStruct() == FDataflowNode::StaticStruct())
661         Переходит к следующей итерации — continue;
663       Объявляет — FString Value;
664       Вызывает Prop->ExportTextItem_Direct(Value, Prop->ContainerPtrToValuePtr<void>(DataflowNode.Get()), nullptr, nullptr, PPF_None)
665       Вызывает Props->SetStringField(Prop->GetName(), Value)
667     Вызывает Info->SetObjectField(TEXT("properties"), Props)
671 Возвращает DataflowAgentToolset::JsonObjectToString(Info)
```

<a id="sym-333936"></a>

## UDataflowAgentToolset::RepositionNode

Plugins/Experimental/Toolsets/DataflowAgent/Source/DataflowAgent/Private/DataflowAgentToolset.cpp, строка 674 · function

```
void UDataflowAgentToolset::RepositionNode(UDataflowEdNode * Node,const int32 X,const int32 Y)
```

AST · строки 674–692

```
676 Если (!Node)
678   Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("Error: No EdNode provided"))
679   Завершает вызов без значения
682 Объявляет — FScopedTransaction Transaction(INVTEXT("RepositionDataflowNodeToolCall"));
683 Вызывает Node->Modify()
684 Записывает в Node->NodePosX значение X
685 Записывает в Node->NodePosY значение Y
687 Объявляет — UDataflow* DataflowAsset = DataflowAgentToolset::GetDataflowFromEdNode(Node);
688 Если (DataflowAsset)
690   Вызывает DataflowAsset->MarkPackageDirty()
```

<a id="sym-333937"></a>

## UDataflowAgentToolset::RemoveNode

Plugins/Experimental/Toolsets/DataflowAgent/Source/DataflowAgent/Private/DataflowAgentToolset.cpp, строка 694 · function

```
void UDataflowAgentToolset::RemoveNode(UDataflow * Graph,UDataflowEdNode * Node)
```

AST · строки 694–716

```
696 Если (!Graph)
698   Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("Error: No Dataflow asset provided"))
699   Завершает вызов без значения
701 Если (!Node)
703   Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("Error: No EdNode provided"))
704   Завершает вызов без значения
708 Если (UDataflow::GetDataflowAssetFromEdGraph(Node->GetGraph()) != Graph)
710   Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("Error: Node does not belong to the provided graph"))
711   Завершает вызов без значения
714 Объявляет — TArray<UEdGraphNode*> NodesToDelete = { Node };
715 Вызывает UE::Dataflow::FEditAssetUtils::DeleteNodes(Graph, NodesToDelete)
```

<a id="sym-333938"></a>

## UDataflowAgentToolset::ConnectNodePins

Plugins/Experimental/Toolsets/DataflowAgent/Source/DataflowAgent/Private/DataflowAgentToolset.cpp, строка 722 · function

```
bool UDataflowAgentToolset::ConnectNodePins(UDataflowEdNode * FromNode,const FString & FromPin,UDataflowEdNode * ToNode,const FString & ToPin)
```

AST · строки 722–805

```
726 Если (!FromNode)
728   Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("Error: FromNode is null"))
729   Возвращает false
731 Если (!ToNode)
733   Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("Error: ToNode is null"))
734   Возвращает false
737 Объявляет — UDataflow* FromAsset = DataflowAgentToolset::GetDataflowFromEdNode(FromNode);
738 Объявляет — UDataflow* ToAsset = DataflowAgentToolset::GetDataflowFromEdNode(ToNode);
739 Если (!FromAsset || FromAsset != ToAsset)
741   Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("Error: Both nodes must belong to the same Dataflow graph"))
742   Возвращает false
745 Объявляет — TSharedPtr<FDataflowNode> SourceDFNode = FromNode->GetDataflowNode();
746 Объявляет — TSharedPtr<FDataflowNode> TargetDFNode = ToNode->GetDataflowNode();
747 Если (!SourceDFNode.IsValid() || !TargetDFNode.IsValid())
749   Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("Error: Could not retrieve internal Dataflow nodes"))
750   Возвращает false
753 Объявляет — FDataflowOutput* Output = SourceDFNode->FindOutput(FName(*FromPin));
754 Если (!Output)
756   Вызывает UKismetSystemLibrary::RaiseScriptError(FString::Printf( TEXT("Error: Node '%s' has no output pin named '%s'"), *FromNode->GetName(), *FromPin))
759   Возвращает false
762 Объявляет — FDataflowInput* Input = TargetDFNode->FindInput(FName(*ToPin));
763 Если (!Input)
765   Вызывает UKismetSystemLibrary::RaiseScriptError(FString::Printf( TEXT("Error: Node '%s' has no input pin named '%s'"), *ToNode->GetName(), *ToPin))
768   Возвращает false
771 Объявляет — TSharedPtr<UE::Dataflow::FGraph> DataflowGraph = FromAsset->GetDataflow();
772 Если (!DataflowGraph.IsValid())
774   Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("Error: Dataflow graph is invalid"))
775   Возвращает false
778 Если (!DataflowGraph->CanConnect(*Output, *Input))
780   Вызывает UKismetSystemLibrary::RaiseScriptError(FString::Printf( TEXT("Error: Cannot connect pin '%s' on '%s' to pin '%s' on '%s' (type incompatibility)"), *FromPin, *FromNode->GetName(), *ToPin, *ToNode->GetName()))
783   Возвращает false
786 Объявляет — FScopedTransaction Transaction(INVTEXT("ConnectDataflowPinsToolCall"));
787 Вызывает FromAsset->Modify()
789 Объявляет — const bool bConnected = DataflowGraph->Connect(*Output, *Input);
790 Если (!bConnected)
792   Вызывает Transaction.Cancel()
793   Вызывает UKismetSystemLibrary::RaiseScriptError(FString::Printf( TEXT("Error: Failed to connect '%s'.'%s' -> '%s'.'%s'"), *FromNode->GetName(), *FromPin, *ToNode->GetName(), *ToPin))
796   Возвращает false
800 Вызывает FromAsset->RefreshEdNode(FromNode)
801 Вызывает FromAsset->RefreshEdNode(ToNode)
802 Вызывает FromAsset->MarkPackageDirty()
804 Возвращает true
```

<a id="sym-333939"></a>

## UDataflowAgentToolset::DisconnectNodePins

Plugins/Experimental/Toolsets/DataflowAgent/Source/DataflowAgent/Private/DataflowAgentToolset.cpp, строка 807 · function

```
void UDataflowAgentToolset::DisconnectNodePins(UDataflowEdNode * FromNode,const FString & FromPin,UDataflowEdNode * ToNode,const FString & ToPin)
```

AST · строки 807–871

```
811 Если (!FromNode)
813   Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("Error: FromNode is null"))
814   Завершает вызов без значения
816 Если (!ToNode)
818   Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("Error: ToNode is null"))
819   Завершает вызов без значения
822 Объявляет — UDataflow* FromAsset = DataflowAgentToolset::GetDataflowFromEdNode(FromNode);
823 Объявляет — UDataflow* ToAsset = DataflowAgentToolset::GetDataflowFromEdNode(ToNode);
824 Если (!FromAsset || FromAsset != ToAsset)
826   Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("Error: Both nodes must belong to the same Dataflow graph"))
827   Завершает вызов без значения
830 Объявляет — TSharedPtr<FDataflowNode> SourceDFNode = FromNode->GetDataflowNode();
831 Объявляет — TSharedPtr<FDataflowNode> TargetDFNode = ToNode->GetDataflowNode();
832 Если (!SourceDFNode.IsValid() || !TargetDFNode.IsValid())
834   Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("Error: Could not retrieve internal Dataflow nodes"))
835   Завершает вызов без значения
838 Объявляет — FDataflowOutput* Output = SourceDFNode->FindOutput(FName(*FromPin));
839 Если (!Output)
841   Вызывает UKismetSystemLibrary::RaiseScriptError(FString::Printf( TEXT("Error: Node '%s' has no output pin named '%s'"), *FromNode->GetName(), *FromPin))
844   Завершает вызов без значения
847 Объявляет — FDataflowInput* Input = TargetDFNode->FindInput(FName(*ToPin));
848 Если (!Input)
850   Вызывает UKismetSystemLibrary::RaiseScriptError(FString::Printf( TEXT("Error: Node '%s' has no input pin named '%s'"), *ToNode->GetName(), *ToPin))
853   Завершает вызов без значения
856 Объявляет — TSharedPtr<UE::Dataflow::FGraph> DataflowGraph = FromAsset->GetDataflow();
857 Если (!DataflowGraph.IsValid())
859   Завершает вызов без значения
862 Объявляет — FScopedTransaction Transaction(INVTEXT("DisconnectDataflowPinsToolCall"));
863 Вызывает FromAsset->Modify()
865 Вызывает DataflowGraph->Disconnect(Output, Input)
868 Вызывает FromAsset->RefreshEdNode(FromNode)
869 Вызывает FromAsset->RefreshEdNode(ToNode)
870 Вызывает FromAsset->MarkPackageDirty()
```

<a id="sym-333940"></a>

## UDataflowAgentToolset::ListVariables

Plugins/Experimental/Toolsets/DataflowAgent/Source/DataflowAgent/Private/DataflowAgentToolset.cpp, строка 877 · function

```
FString UDataflowAgentToolset::ListVariables(const UDataflow * Graph)
```

AST · строки 877–915

```
879 Если (!Graph)
881   Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("Error: No Dataflow asset provided"))
882   Возвращает {}
885 Объявляет — const UPropertyBag* BagStruct = Graph->Variables.GetPropertyBagStruct();
886 Если (!BagStruct)
888   Возвращает DataflowAgentToolset::JsonArrayToString({})
891 Объявляет — TArray<TSharedPtr<FJsonValue>> Result;
892 Перебор — for (const FPropertyBagPropertyDesc& Desc : BagStruct->GetPropertyDescs())
894   Объявляет — TSharedPtr<FJsonObject> VarObj = MakeShared<FJsonObject>();
895   Вызывает VarObj->SetStringField(TEXT("name"), Desc.Name.ToString())
897   Объявляет — const UEnum* TypeEnum = StaticEnum<EPropertyBagPropertyType>();
898   Вызывает VarObj->SetStringField(TEXT("type"), TypeEnum ? TypeEnum->GetNameStringByValue(static_cast<int64>(Desc.ValueType)) : FString::FromInt(static_cast<int32>(Desc.ValueType)))
900   Если (Desc.ValueTypeObject)
902     Вызывает VarObj->SetStringField(TEXT("valueTypeName"), Desc.ValueTypeObject->GetName())
905   Объявляет — TValueOrError<FString, EPropertyBagResult> ValueResult = Graph->Variables.GetValueSerializedString(Desc.Name);
906   Если (ValueResult.HasValue())
908     Вызывает VarObj->SetStringField(TEXT("value"), ValueResult.GetValue())
911   Вызывает Result.Add(MakeShared<FJsonValueObject>(VarObj))
914 Возвращает DataflowAgentToolset::JsonArrayToString(Result)
```

<a id="sym-333941"></a>

## UDataflowAgentToolset::AddVariable

Plugins/Experimental/Toolsets/DataflowAgent/Source/DataflowAgent/Private/DataflowAgentToolset.cpp, строка 917 · function

```
bool UDataflowAgentToolset::AddVariable(UDataflow * Graph,const FString & Name,const FString & Type)
```

AST с фрагментами · строки 917–997

```
919 Если (!Graph)
921   Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("Error: No Dataflow asset provided"))
922   Возвращает false
924 Если (Name.IsEmpty())
926   Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("Error: Name must be provided"))
927   Возвращает false
929 Если (Type.IsEmpty())
931   Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("Error: Type must be provided"))
932   Возвращает false
935 Объявляет — static const TMap<FString, EPropertyBagPropertyType> PrimitiveTypeMap = { { TEXT("Bool"), EPropertyBagPropertyType::Bool }, { TEXT("Int32"), EPropertyBagPropertyType::Int32 }, { TEXT("Int64"), EPropertyBagPropertyType::Int64 }, { TEXT("Float"), EPropertyBagPropertyType::Float }, { TEXT("Double"), EPropertyBagPropertyType::Double }, { TEXT("Name"), EPropertyBagPropertyType::Name }, { TEXT("String"), EPropertyBagPropertyType::String }, };
946 Объявляет — EPropertyBagPropertyType BagType = EPropertyBagPropertyType::None;
947 Объявляет — const UObject* TypeObj = nullptr;
949 Если (const EPropertyBagPropertyType* Primitive = PrimitiveTypeMap.Find(Type))
951   Записывает в BagType значение *Primitive
953 Иначе
953   Если (Type.StartsWith(TEXT("Object:")))
956     Объявляет — const FString ClassName = Type.RightChop(7);
957     Объявляет — UClass* FoundClass = DataflowAgentToolset::FindClass(FName(*ClassName));
958     Если (!FoundClass)
960       Вызывает UKismetSystemLibrary::RaiseScriptError(FString::Printf( TEXT("Error: Could not find UClass '%s'"), *ClassName))
962       Возвращает false
964     Записывает в BagType значение EPropertyBagPropertyType::Object
965     Записывает в TypeObj значение FoundClass
967   Иначе
970     Объявляет — UScriptStruct* FoundStruct = DataflowAgentToolset::FindNodeStruct(FName(*Type));
971     Если (!FoundStruct)
973       Вызывает UKismetSystemLibrary::RaiseScriptError(FString::Printf( TEXT("Error: Unknown type '%s'. For primitives use: Bool, Int32, Int64, Float, Double, Name, String. ") TEXT("For structs pass the struct name (e.g. Vector, Transform, Rotator). ") TEXT("For objects use 'Object:ClassName'."), *Type))
977       Возвращает false
979     Записывает в BagType значение EPropertyBagPropertyType::Struct
980     Записывает в TypeObj значение FoundStruct
983 Объявляет — const FName VarName(*Name);
984 Если (Graph->Variables.FindPropertyDescByName(VarName) != nullptr)
986   Вызывает UKismetSystemLibrary::RaiseScriptError(FString::Printf( TEXT("Error: Variable '%s' already exists on this graph"), *Name))
988   Возвращает false
991 Объявляет — FScopedTransaction Transaction(INVTEXT("AddDataflowVariableToolCall"));
992 Вызывает Graph->Modify()
994 Вызывает Graph->Variables.AddProperties({ FPropertyBagPropertyDesc(VarName, BagType, TypeObj) })
995 Вызывает Graph->MarkPackageDirty()
996 Возвращает true
```

<a id="sym-333942"></a>

## UDataflowAgentToolset::RemoveVariable

Plugins/Experimental/Toolsets/DataflowAgent/Source/DataflowAgent/Private/DataflowAgentToolset.cpp, строка 999 · function

```
void UDataflowAgentToolset::RemoveVariable(UDataflow * Graph,const FString & Name)
```

AST · строки 999–1025

```
1001 Если (!Graph)
1003   Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("Error: No Dataflow asset provided"))
1004   Завершает вызов без значения
1006 Если (Name.IsEmpty())
1008   Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("Error: Name must be provided"))
1009   Завершает вызов без значения
1012 Объявляет — const FName VarName(*Name);
1013 Если (Graph->Variables.FindPropertyDescByName(VarName) == nullptr)
1015   Вызывает UKismetSystemLibrary::RaiseScriptError(FString::Printf( TEXT("Error: Variable '%s' not found on this graph"), *Name))
1017   Завершает вызов без значения
1020 Объявляет — FScopedTransaction Transaction(INVTEXT("RemoveDataflowVariableToolCall"));
1021 Вызывает Graph->Modify()
1023 Вызывает Graph->Variables.RemovePropertyByName(VarName)
1024 Вызывает Graph->MarkPackageDirty()
```

<a id="sym-333943"></a>

## UDataflowAgentToolset::SetVariable

Plugins/Experimental/Toolsets/DataflowAgent/Source/DataflowAgent/Private/DataflowAgentToolset.cpp, строка 1027 · function

```
bool UDataflowAgentToolset::SetVariable(UDataflow * Graph,const FString & Name,const FString & Value)
```

AST · строки 1027–1062

```
1029 Если (!Graph)
1031   Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("Error: No Dataflow asset provided"))
1032   Возвращает false
1034 Если (Name.IsEmpty())
1036   Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("Error: Name must be provided"))
1037   Возвращает false
1040 Объявляет — const FName VarName(*Name);
1041 Если (Graph->Variables.FindPropertyDescByName(VarName) == nullptr)
1043   Вызывает UKismetSystemLibrary::RaiseScriptError(FString::Printf( TEXT("Error: Variable '%s' not found on this graph"), *Name))
1045   Возвращает false
1048 Объявляет — FScopedTransaction Transaction(INVTEXT("SetDataflowVariableToolCall"));
1049 Вызывает Graph->Modify()
1051 Объявляет — const EPropertyBagResult SetResult = Graph->Variables.SetValueSerializedString(VarName, Value);
1052 Если (SetResult != EPropertyBagResult::Success)
1054   Вызывает Transaction.Cancel()
1055   Вызывает UKismetSystemLibrary::RaiseScriptError(FString::Printf( TEXT("Error: Failed to set variable '%s' to '%s'"), *Name, *Value))
1057   Возвращает false
1060 Вызывает Graph->MarkPackageDirty()
1061 Возвращает true
```

<a id="sym-333944"></a>

## UDataflowAgentToolset::AddCommentBox

Plugins/Experimental/Toolsets/DataflowAgent/Source/DataflowAgent/Private/DataflowAgentToolset.cpp, строка 1068 · function

```
FString UDataflowAgentToolset::AddCommentBox(UDataflow * Graph,const TArray<UDataflowEdNode * > & Nodes,const FString & Comment,FLinearColor Color)
```

AST · строки 1068–1124

```
1074 Если (!Graph)
1076   Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("Error: No Dataflow asset provided"))
1077   Возвращает {}
1079 Если (Nodes.IsEmpty())
1081   Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("Error: Nodes array must not be empty"))
1082   Возвращает {}
1086 Объявляет — int32 MinX = INT_MAX, MinY = INT_MAX, MaxX = INT_MIN, MaxY = INT_MIN;
1087 Перебор — for (const UDataflowEdNode* Node : Nodes)
1089   Если (!Node)
1089     Переходит к следующей итерации — continue;
1090   Объявляет — const int32 NodeW = 200;
1091   Объявляет — const int32 NodeH = 100;
1092   Записывает в MinX значение FMath::Min(MinX, Node->NodePosX)
1093   Записывает в MinY значение FMath::Min(MinY, Node->NodePosY)
1094   Записывает в MaxX значение FMath::Max(MaxX, Node->NodePosX + NodeW)
1095   Записывает в MaxY значение FMath::Max(MaxY, Node->NodePosY + NodeH)
1097 Если (MinX > MaxX || MinY > MaxY)
1099   Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("Error: Invalid bounds for nodes"))
1100   Возвращает {}
1103 Объявляет — const int32 Padding = 50;
1104 Обновляет MinX операцией -= с Padding
1104 Обновляет MinY операцией -= с Padding
1105 Обновляет MaxX операцией += с Padding
1105 Обновляет MaxY операцией += с Padding
1107 Объявляет — FScopedTransaction Transaction(INVTEXT("AddDataflowCommentBoxToolCall"));
1109 Объявляет — UEdGraphNode* CommentBase = UE::Dataflow::FEditAssetUtils::AddNewComment( Graph, FVector2D(MinX, MinY), FVector2D(MaxX - MinX, MaxY - MinY));
1112 Если (UEdGraphNode_Comment* CommentNode = Cast<UEdGraphNode_Comment>(CommentBase))
1114   Вызывает CommentNode->Modify()
1115   Записывает в CommentNode->NodeComment значение Comment
1116   Записывает в CommentNode->CommentColor значение Color
1117   Вызывает Graph->MarkPackageDirty()
1118   Возвращает CommentNode->NodeGuid.ToString()
1121 Вызывает Transaction.Cancel()
1122 Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("Error: Failed to create comment node"))
1123 Возвращает {}
```

<a id="sym-333945"></a>

## UDataflowAgentToolset::RemoveCommentBox

Plugins/Experimental/Toolsets/DataflowAgent/Source/DataflowAgent/Private/DataflowAgentToolset.cpp, строка 1126 · function

```
void UDataflowAgentToolset::RemoveCommentBox(UDataflow * Graph,const FString & CommentId)
```

AST · строки 1126–1164

```
1128 Если (!Graph)
1130   Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("Error: No Dataflow asset provided"))
1131   Завершает вызов без значения
1133 Если (CommentId.IsEmpty())
1135   Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("Error: CommentId must be provided"))
1136   Завершает вызов без значения
1140 Объявляет — UEdGraphNode_Comment* FoundComment = nullptr;
1141 Перебор — for (UEdGraphNode* Node : Graph->Nodes)
1143   Если (UEdGraphNode_Comment* Comment = Cast<UEdGraphNode_Comment>(Node))
1145     Если (Comment->NodeGuid.ToString() == CommentId)
1147       Записывает в FoundComment значение Comment
1148       Выходит из ближайшего цикла или switch — break;
1153 Если (!FoundComment)
1155   Вызывает UKismetSystemLibrary::RaiseScriptError(FString::Printf( TEXT("Error: No comment node found with ID '%s'"), *CommentId))
1157   Завершает вызов без значения
1160 Объявляет — FScopedTransaction Transaction(INVTEXT("RemoveDataflowCommentBoxToolCall"));
1161 Вызывает Graph->Modify()
1162 Вызывает Graph->RemoveNode(FoundComment, /*bBreakLinks=*/false)
1163 Вызывает Graph->MarkPackageDirty()
```

<a id="sym-333946"></a>

## UDataflowAgentToolset::ListDataflowCompatibleAssetTypes

Plugins/Experimental/Toolsets/DataflowAgent/Source/DataflowAgent/Private/DataflowAgentToolset.cpp, строка 1170 · function

```
FString UDataflowAgentToolset::ListDataflowCompatibleAssetTypes()
```

AST · строки 1170–1190

```
1172 Объявляет — TArray<TSharedPtr<FJsonValue>> Result;
1173 Объявляет — const UClass* const Interface = UDataflowInstanceInterface::StaticClass();
1175 Цикл — for (TObjectIterator<UClass> It; It; ++It)
1177   Объявляет — UClass* const Class = *It;
1178   Если (Class == Interface)
1178     Переходит к следующей итерации — continue;
1179   Если (Class->HasAnyClassFlags(CLASS_Abstract | CLASS_Deprecated | CLASS_NewerVersionExists | CLASS_Interface))
1179     Переходит к следующей итерации — continue;
1180   Если (!Class->ImplementsInterface(Interface))
1180     Переходит к следующей итерации — continue;
1182   Объявляет — TSharedPtr<FJsonObject> Entry = MakeShared<FJsonObject>();
1183   Вызывает Entry->SetStringField(TEXT("className"), Class->GetName())
1184   Вызывает Entry->SetStringField(TEXT("displayName"), Class->GetDisplayNameText().ToString())
1185   Вызывает Entry->SetStringField(TEXT("modulePath"), Class->GetPathName())
1186   Вызывает Result.Add(MakeShared<FJsonValueObject>(Entry))
1189 Возвращает DataflowAgentToolset::JsonArrayToString(Result)
```

<a id="sym-333947"></a>

## DataflowAgentToolset::CreateDataflowCompatibleAssetImpl

Plugins/Experimental/Toolsets/DataflowAgent/Source/DataflowAgent/Private/DataflowAgentToolset.cpp, строка 1199 · function

```
FString DataflowAgentToolset::CreateDataflowCompatibleAssetImpl(const FString & ClassName,const FString & Name,const FString & Path,const FString * TemplatePath)
```

AST · строки 1199–1260

```
1205 Если (Name.IsEmpty())
1207   Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("Name parameter must be provided"))
1208   Возвращает {}
1211 Объявляет — UClass* const Class = ResolveDataflowCompatibleClass(ClassName);
1212 Если (!Class)
1214   Возвращает {}
1217 Объявляет — const FString TargetPath = Path.IsEmpty() ? TEXT("/Game") : Path;
1218 Объявляет — const FString FullPath = TargetPath / Name;
1220 Объявляет — FAssetToolsModule& AssetToolsModule = FAssetToolsModule::GetModule();
1221 Объявляет — FString UniquePackageName;
1222 Объявляет — FString UniqueAssetName;
1223 Вызывает AssetToolsModule.Get().CreateUniqueAssetName(FullPath, FString(), UniquePackageName, UniqueAssetName)
1225 Объявляет — UPackage* const Package = CreatePackage(*UniquePackageName);
1226 Если (!Package)
1228   Вызывает UKismetSystemLibrary::RaiseScriptError(FString::Printf( TEXT("Could not create package '%s'"), *UniquePackageName))
1230   Возвращает {}
1237 Объявляет — const FString EmptyTemplatePath;
1238 Объявляет — const FString* const PathToUse = TemplatePath ? TemplatePath : &EmptyTemplatePath;
1239 Объявляет — constexpr EObjectFlags Flags = RF_Public | RF_Standalone | RF_Transactional;
1241 Объявляет — UObject* const NewAsset = UE::DataflowAssetDefinitionHelpers::FactoryCreateNew( Class, Package, FName(*UniqueAssetName), Flags, PathToUse, /*bEmbedDataflow=*/true, /*AssetPrefix=*/nullptr);
1250 Если (!NewAsset)
1252   Вызывает UKismetSystemLibrary::RaiseScriptError(FString::Printf( TEXT("Could not create asset '%s' of class '%s'"), *UniqueAssetName, *ClassName))
1254   Возвращает {}
1257 Вызывает FAssetRegistryModule::AssetCreated(NewAsset)
1258 Вызывает NewAsset->MarkPackageDirty()
1259 Возвращает NewAsset->GetPathName()
```

<a id="sym-333948"></a>

## UDataflowAgentToolset::CreateDataflowCompatibleAsset

Plugins/Experimental/Toolsets/DataflowAgent/Source/DataflowAgent/Private/DataflowAgentToolset.cpp, строка 1263 · function

```
FString UDataflowAgentToolset::CreateDataflowCompatibleAsset(const FString & ClassName,const FString & Name,const FString & Path)
```

Возвращает результат DataflowAgentToolset::CreateDataflowCompatibleAssetImpl с аргументами ClassName, Name, Path, /*TemplatePath=*/nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1263–1269

```
1268 Возвращает DataflowAgentToolset::CreateDataflowCompatibleAssetImpl(ClassName, Name, Path, /*TemplatePath=*/nullptr)
```

<a id="sym-333949"></a>

## UDataflowAgentToolset::CreateDataflowCompatibleAssetFromTemplate

Plugins/Experimental/Toolsets/DataflowAgent/Source/DataflowAgent/Private/DataflowAgentToolset.cpp, строка 1271 · function

```
FString UDataflowAgentToolset::CreateDataflowCompatibleAssetFromTemplate(const FString & ClassName,const FString & Name,const FString & Path,const FString & TemplateId)
```

Возвращает результат DataflowAgentToolset::CreateDataflowCompatibleAssetImpl с аргументами ClassName, Name, Path, &TemplateId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1271–1278

```
1277 Возвращает DataflowAgentToolset::CreateDataflowCompatibleAssetImpl(ClassName, Name, Path, &TemplateId)
```

<a id="sym-333950"></a>

## UDataflowAgentToolset::ListDataflowTemplatesForAssetClass

Plugins/Experimental/Toolsets/DataflowAgent/Source/DataflowAgent/Private/DataflowAgentToolset.cpp, строка 1284 · function

```
FString UDataflowAgentToolset::ListDataflowTemplatesForAssetClass(const FString & ClassName,const bool bIncludeBlank)
```

AST · строки 1284–1309

```
1288 Объявляет — UClass* const Class = DataflowAgentToolset::ResolveDataflowCompatibleClass(ClassName);
1289 Если (!Class)
1291   Возвращает {}
1294 Объявляет — const TArray<FDataflowTemplateOption> Options = FDataflowTemplateRegistry::Get().GetTemplateOptions(Class, bIncludeBlank);
1297 Объявляет — TArray<TSharedPtr<FJsonValue>> Result;
1298 Вызывает Result.Reserve(Options.Num())
1299 Перебор — for (const FDataflowTemplateOption& Option : Options)
1301   Объявляет — TSharedPtr<FJsonObject> Entry = MakeShared<FJsonObject>();
1302   Вызывает Entry->SetStringField(TEXT("templateId"), Option.TemplateId.ToString())
1303   Вызывает Entry->SetStringField(TEXT("displayName"), Option.DisplayName.ToString())
1304   Вызывает Entry->SetStringField(TEXT("tooltip"), Option.Tooltip.ToString())
1305   Вызывает Result.Add(MakeShared<FJsonValueObject>(Entry))
1308 Возвращает DataflowAgentToolset::JsonArrayToString(Result)
```

<a id="sym-333951"></a>

## UDataflowAgentToolset::AssignDataflowTemplate

Plugins/Experimental/Toolsets/DataflowAgent/Source/DataflowAgent/Private/DataflowAgentToolset.cpp, строка 1311 · function

```
bool UDataflowAgentToolset::AssignDataflowTemplate(UObject * Asset,const FString & TemplateId)
```

AST · строки 1311–1371

```
1313 Если (!Asset)
1315   Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("Asset parameter must be provided"))
1316   Возвращает false
1319 Если (!Asset->GetClass()->ImplementsInterface(UDataflowInstanceInterface::StaticClass()))
1321   Вызывает UKismetSystemLibrary::RaiseScriptError(FString::Printf( TEXT("Asset '%s' is not Dataflow-compatible (does not implement IDataflowInstanceInterface)"), *Asset->GetName()))
1324   Возвращает false
1329 Объявляет — UDataflow* Source = nullptr;
1330 Если (!TemplateId.IsEmpty())
1332   Записывает в Source значение LoadObject<UDataflow>(nullptr, *TemplateId)
1333   Если (!Source)
1335     Вызывает UKismetSystemLibrary::RaiseScriptError(FString::Printf( TEXT("Could not load Dataflow template '%s'"), *TemplateId))
1337     Возвращает false
1341 Объявляет — FScopedTransaction Transaction(INVTEXT("AssignDataflowTemplateToolCall"));
1342 Вызывает Asset->Modify()
1347 Объявляет — UDataflow* const Embedded = Source ? DuplicateObject<UDataflow>(Source, Asset, TEXT("EmbeddedDataflow")) : NewObject<UDataflow>(Asset, UDataflow::StaticClass(), TEXT("EmbeddedDataflow"), RF_Transactional);
1351 Если (!Embedded)
1353   Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("Failed to create embedded Dataflow"))
1354   Возвращает false
1357 Если (Source)
1359   Вызывает Embedded->ClearFlags(RF_Public | RF_Standalone)
1360   Вызывает Embedded->SetFlags(RF_Transactional)
1363 Если (!UE::Dataflow::InstanceUtils::SetDataflowAssetOnObject(Embedded, Asset))
1365   Вызывает UKismetSystemLibrary::RaiseScriptError(TEXT("Failed to assign embedded Dataflow to asset"))
1366   Возвращает false
1369 Вызывает Asset->MarkPackageDirty()
1370 Возвращает true
```

<a id="sym-333952"></a>

## UDataflowAgentToolset::CreateGraph

Plugins/Experimental/Toolsets/DataflowAgent/Source/DataflowAgent/Private/DataflowAgentToolset.h, строка 33 · prototype

```
FString UDataflowAgentToolset::CreateGraph(const FString & Name,const FString & Path)
```

[Разбор связанной реализации](symbols-0334.md#sym-333929)

Комментарий исходника

```
Creates a new saved Dataflow graph asset.

@param Name - Name for the new Dataflow asset (e.g., "DF_Simulation")
@param Path - Content folder path where the asset should be created. Defaults to "/Game/Dataflow"
@return The full asset path of the created graph, or empty string on failure
```

<a id="sym-333953"></a>

## UDataflowAgentToolset::GetGraphStructure

Plugins/Experimental/Toolsets/DataflowAgent/Source/DataflowAgent/Private/DataflowAgentToolset.h, строка 44 · prototype

```
FString UDataflowAgentToolset::GetGraphStructure(const UDataflow * Graph)
```

[Разбор связанной реализации](symbols-0334.md#sym-333930)

Комментарий исходника

```
Returns the complete structure of a Dataflow graph including all nodes and connections.

@param Graph - The Dataflow asset to inspect
@return JSON string with graph structure (nodes + connections), or error message on failure
```

<a id="sym-333954"></a>

## UDataflowAgentToolset::ListNodeTypes

Plugins/Experimental/Toolsets/DataflowAgent/Source/DataflowAgent/Private/DataflowAgentToolset.h, строка 55 · prototype

```
FString UDataflowAgentToolset::ListNodeTypes(const bool bCommonOnly=true)
```

[Разбор связанной реализации](symbols-0334.md#sym-333931)

Комментарий исходника

```
Returns a JSON list of all registered Dataflow node types.

@param bCommonOnly - When true, only return non-deprecated non-experimental nodes. Default is true.
@return JSON array of node type names
```

<a id="sym-333955"></a>

## UDataflowAgentToolset::GetNodeTypeSchema

Plugins/Experimental/Toolsets/DataflowAgent/Source/DataflowAgent/Private/DataflowAgentToolset.h, строка 65 · prototype

```
FString UDataflowAgentToolset::GetNodeTypeSchema(const FString & TypeName)
```

[Разбор связанной реализации](symbols-0334.md#sym-333932)

Комментарий исходника

```
Returns the schema for a Dataflow node type including its input/output pins
and editable UPROPERTY parameters.

@param TypeName - The node type name (e.g., "FAddFloatsDataflowNode")
@return JSON object with name, category, tooltip, inputPins, outputPins, and properties
```

<a id="sym-333956"></a>

## UDataflowAgentToolset::AddNode

Plugins/Experimental/Toolsets/DataflowAgent/Source/DataflowAgent/Private/DataflowAgentToolset.h, строка 81 · prototype

```
UDataflowEdNode * UDataflowAgentToolset::AddNode(UDataflow * Graph,const FString & TypeName,const FString & NodeName,const FString & JsonParams=TEXT (""),const int32 X=0,const int32 Y=0)
```

[Разбор связанной реализации](symbols-0334.md#sym-333933)

Комментарий исходника

```
Adds a node of the given type to the Dataflow graph.

@param Graph      - The Dataflow asset to add the node to
@param TypeName   - The node type name (e.g., "FAddFloatsDataflowNode")
@param NodeName   - Unique name for the node within this graph
@param JsonParams - Optional JSON object of property overrides (e.g., {"Value": 3.14})
@param X          - X position in the graph editor (default 0, typical node width ~200)
@param Y          - Y position in the graph editor (default 0, typical node height ~100)
@return The newly created UDataflowEdNode, or nullptr on failure
```

<a id="sym-333957"></a>

## UDataflowAgentToolset::UpdateNode

Plugins/Experimental/Toolsets/DataflowAgent/Source/DataflowAgent/Private/DataflowAgentToolset.h, строка 96 · prototype

```
void UDataflowAgentToolset::UpdateNode(UDataflowEdNode * Node,const FString & JsonParams)
```

[Разбор связанной реализации](symbols-0334.md#sym-333934)

Комментарий исходника

```
Updates an existing node's editable properties via JSON.

@param Node       - The EdNode to modify
@param JsonParams - JSON object of property overrides (e.g., {"Value": 3.14})
```

<a id="sym-333958"></a>

## UDataflowAgentToolset::GetNodeInfo

Plugins/Experimental/Toolsets/DataflowAgent/Source/DataflowAgent/Private/DataflowAgentToolset.h, строка 105 · prototype

```
FString UDataflowAgentToolset::GetNodeInfo(UDataflowEdNode * Node)
```

[Разбор связанной реализации](symbols-0334.md#sym-333935)

Комментарий исходника

```
Returns information about a node as a JSON object (name, type, position, pins).

@param Node - The EdNode to query
@return JSON string with node info, or error message on failure
```

<a id="sym-333959"></a>

## UDataflowAgentToolset::RepositionNode

Plugins/Experimental/Toolsets/DataflowAgent/Source/DataflowAgent/Private/DataflowAgentToolset.h, строка 115 · prototype

```
void UDataflowAgentToolset::RepositionNode(UDataflowEdNode * Node,const int32 X,const int32 Y)
```

[Разбор связанной реализации](symbols-0334.md#sym-333936)

Комментарий исходника

```
Moves a node to a new position in the graph editor.

@param Node - The EdNode to reposition
@param X    - New X position
@param Y    - New Y position
```

<a id="sym-333960"></a>

## UDataflowAgentToolset::RemoveNode

Plugins/Experimental/Toolsets/DataflowAgent/Source/DataflowAgent/Private/DataflowAgentToolset.h, строка 124 · prototype

```
void UDataflowAgentToolset::RemoveNode(UDataflow * Graph,UDataflowEdNode * Node)
```

[Разбор связанной реализации](symbols-0334.md#sym-333937)

Комментарий исходника

```
Removes a node and all its connections from the Dataflow graph.

@param Graph - The Dataflow asset containing the node
@param Node  - The EdNode to remove
```

<a id="sym-333961"></a>

## UDataflowAgentToolset::ConnectNodePins

Plugins/Experimental/Toolsets/DataflowAgent/Source/DataflowAgent/Private/DataflowAgentToolset.h, строка 138 · prototype

```
bool UDataflowAgentToolset::ConnectNodePins(UDataflowEdNode * FromNode,const FString & FromPin,UDataflowEdNode * ToNode,const FString & ToPin)
```

[Разбор связанной реализации](symbols-0334.md#sym-333938)

Комментарий исходника

```
Connects an output pin of one node to an input pin of another.

@param FromNode - The source EdNode
@param FromPin  - Name of the output pin on the source node
@param ToNode   - The destination EdNode
@param ToPin    - Name of the input pin on the destination node
@return true on success, false on failure
```

<a id="sym-333962"></a>

## UDataflowAgentToolset::DisconnectNodePins

Plugins/Experimental/Toolsets/DataflowAgent/Source/DataflowAgent/Private/DataflowAgentToolset.h, строка 151 · prototype

```
void UDataflowAgentToolset::DisconnectNodePins(UDataflowEdNode * FromNode,const FString & FromPin,UDataflowEdNode * ToNode,const FString & ToPin)
```

[Разбор связанной реализации](symbols-0334.md#sym-333939)

Комментарий исходника

```
Removes the connection between two node pins.

@param FromNode - The source EdNode
@param FromPin  - Name of the output pin on the source node
@param ToNode   - The destination EdNode
@param ToPin    - Name of the input pin on the destination node
```

<a id="sym-333963"></a>

## UDataflowAgentToolset::ListVariables

Plugins/Experimental/Toolsets/DataflowAgent/Source/DataflowAgent/Private/DataflowAgentToolset.h, строка 165 · prototype

```
FString UDataflowAgentToolset::ListVariables(const UDataflow * Graph)
```

[Разбор связанной реализации](symbols-0334.md#sym-333940)

Комментарий исходника

```
Returns all variables defined on the Dataflow graph as a JSON array.
Each entry contains "name", "type", and "value" fields.

@param Graph - The Dataflow asset to inspect
@return JSON array of variable descriptors, or empty string on failure
```

<a id="sym-333964"></a>

## UDataflowAgentToolset::AddVariable

Plugins/Experimental/Toolsets/DataflowAgent/Source/DataflowAgent/Private/DataflowAgentToolset.h, строка 183 · prototype

```
bool UDataflowAgentToolset::AddVariable(UDataflow * Graph,const FString & Name,const FString & Type)
```

[Разбор связанной реализации](symbols-0334.md#sym-333941)

Комментарий исходника

```
Adds a new variable to the Dataflow graph.

Supported type strings:
  Primitives : "Bool", "Int32", "Int64", "Float", "Double", "Name", "String"
  Structs    : UScriptStruct name with or without the "F" prefix
               e.g. "Vector", "FVector", "Transform", "FTransform", "Rotator", "LinearColor"
  Objects    : "Object:<ClassName>" where ClassName is with or without the "U"/"A" prefix
               e.g. "Object:StaticMesh", "Object:USkeletalMesh"

@param Graph - The Dataflow asset to modify
@param Name  - Unique name for the new variable
@param Type  - Type string as described above
@return true on success, false if the variable already exists or the type cannot be resolved
```

<a id="sym-333965"></a>

## UDataflowAgentToolset::RemoveVariable

Plugins/Experimental/Toolsets/DataflowAgent/Source/DataflowAgent/Private/DataflowAgentToolset.h, строка 192 · prototype

```
void UDataflowAgentToolset::RemoveVariable(UDataflow * Graph,const FString & Name)
```

[Разбор связанной реализации](symbols-0334.md#sym-333942)

Комментарий исходника

```
Removes a variable from the Dataflow graph.

@param Graph - The Dataflow asset to modify
@param Name  - Name of the variable to remove
```

<a id="sym-333966"></a>

## UDataflowAgentToolset::SetVariable

Plugins/Experimental/Toolsets/DataflowAgent/Source/DataflowAgent/Private/DataflowAgentToolset.h, строка 205 · prototype

```
bool UDataflowAgentToolset::SetVariable(UDataflow * Graph,const FString & Name,const FString & Value)
```

[Разбор связанной реализации](symbols-0334.md#sym-333943)

Комментарий исходника

```
Sets the value of an existing variable using its serialized string representation.
The format depends on the variable's type (e.g., "3.14" for float, "true" for bool,
"42" for int, "MyName" for FName).

@param Graph - The Dataflow asset to modify
@param Name  - Name of the variable to set
@param Value - Serialized string value to assign
@return true on success, false if the variable is not found or the value cannot be parsed
```

<a id="sym-333967"></a>

## UDataflowAgentToolset::AddCommentBox

Plugins/Experimental/Toolsets/DataflowAgent/Source/DataflowAgent/Private/DataflowAgentToolset.h, строка 219 · prototype

```
FString UDataflowAgentToolset::AddCommentBox(UDataflow * Graph,const TArray<UDataflowEdNode * > & Nodes,const FString & Comment,FLinearColor Color=FLinearColor::White)
```

[Разбор связанной реализации](symbols-0334.md#sym-333944)

Комментарий исходника

```
Adds a comment box around the given nodes.

@param Graph   - The Dataflow asset to add the comment to
@param Nodes   - List of EdNodes to surround with the comment box
@param Comment - Text to display on the comment box
@param Color   - Background color of the comment box (defaults to White)
@return Node ID string of the created comment node, or empty string on failure
```

<a id="sym-333968"></a>

## UDataflowAgentToolset::RemoveCommentBox

Plugins/Experimental/Toolsets/DataflowAgent/Source/DataflowAgent/Private/DataflowAgentToolset.h, строка 232 · prototype

```
void UDataflowAgentToolset::RemoveCommentBox(UDataflow * Graph,const FString & CommentId)
```

[Разбор связанной реализации](symbols-0334.md#sym-333945)

Комментарий исходника

```
Removes a comment box node from the graph.

@param Graph     - The Dataflow asset containing the comment
@param CommentId - The node GUID string returned by AddCommentBox
```

<a id="sym-333969"></a>

## UDataflowAgentToolset::ListDataflowCompatibleAssetTypes

Plugins/Experimental/Toolsets/DataflowAgent/Source/DataflowAgent/Private/DataflowAgentToolset.h, строка 247 · prototype

```
FString UDataflowAgentToolset::ListDataflowCompatibleAssetTypes()
```

[Разбор связанной реализации](symbols-0334.md#sym-333946)

Комментарий исходника

```
Returns a JSON list of every UClass that can host an embedded Dataflow graph
(i.e. implements IDataflowInstanceInterface). Each entry has "className",
"displayName", and "modulePath" fields.

Use the "className" value as input to CreateDataflowCompatibleAsset or
ListDataflowTemplatesForAssetClass.

@return JSON array of compatible asset type descriptors
```

<a id="sym-333970"></a>

## UDataflowAgentToolset::CreateDataflowCompatibleAsset

Plugins/Experimental/Toolsets/DataflowAgent/Source/DataflowAgent/Private/DataflowAgentToolset.h, строка 260 · prototype

```
FString UDataflowAgentToolset::CreateDataflowCompatibleAsset(const FString & ClassName,const FString & Name,const FString & Path=TEXT ("/Game/Dataflow"))
```

[Разбор связанной реализации](symbols-0334.md#sym-333948)

Комментарий исходника

```
Creates a new Dataflow-compatible asset (e.g. ChaosClothAsset, GeometryCollection,
FleshAsset, GroomAsset) with an empty embedded Dataflow graph.

@param ClassName - Asset class name with or without the "U"/"A" prefix
                   (e.g. "ChaosClothAsset" or "UChaosClothAsset")
@param Name      - Name for the new asset
@param Path      - Content folder path where the asset should be created. Defaults to "/Game/Dataflow"
@return The full asset path of the created asset, or empty string on failure
```

<a id="sym-333971"></a>

## UDataflowAgentToolset::CreateDataflowCompatibleAssetFromTemplate

Plugins/Experimental/Toolsets/DataflowAgent/Source/DataflowAgent/Private/DataflowAgentToolset.h, строка 278 · prototype

```
FString UDataflowAgentToolset::CreateDataflowCompatibleAssetFromTemplate(const FString & ClassName,const FString & Name,const FString & Path,const FString & TemplateId)
```

[Разбор связанной реализации](symbols-0334.md#sym-333949)

Комментарий исходника

```
Creates a new Dataflow-compatible asset and initialises its embedded Dataflow graph
from a registered template in one step.

@param ClassName  - Asset class name with or without the "U"/"A" prefix
@param Name       - Name for the new asset
@param Path       - Content folder path
@param TemplateId - Template identifier returned by ListDataflowTemplatesForAssetClass.
                    Pass an empty string to create with an empty embedded graph
                    (equivalent to CreateDataflowCompatibleAsset).
@return The full asset path of the created asset, or empty string on failure
```

<a id="sym-333972"></a>

## UDataflowAgentToolset::ListDataflowTemplatesForAssetClass

Plugins/Experimental/Toolsets/DataflowAgent/Source/DataflowAgent/Private/DataflowAgentToolset.h, строка 297 · prototype

```
FString UDataflowAgentToolset::ListDataflowTemplatesForAssetClass(const FString & ClassName,const bool bIncludeBlank=true)
```

[Разбор связанной реализации](symbols-0334.md#sym-333950)

Комментарий исходника

```
Returns a JSON list of Dataflow templates registered for the given asset class.
Templates registered for parent classes are included (class hierarchy walk).

@param ClassName     - Asset class name with or without the "U"/"A" prefix
@param bIncludeBlank - When true, include a "Blank" option (empty graph) at the start
@return JSON array of `{ "templateId", "displayName", "tooltip" }` objects.
        "templateId" is opaque - pass it back to AssignDataflowTemplate or
        CreateDataflowCompatibleAssetFromTemplate.
```

<a id="sym-333973"></a>

## UDataflowAgentToolset::AssignDataflowTemplate

Plugins/Experimental/Toolsets/DataflowAgent/Source/DataflowAgent/Private/DataflowAgentToolset.h, строка 311 · prototype

```
bool UDataflowAgentToolset::AssignDataflowTemplate(UObject * Asset,const FString & TemplateId)
```

[Разбор связанной реализации](symbols-0334.md#sym-333951)

Комментарий исходника

```
Assigns a Dataflow template to an existing Dataflow-compatible asset by duplicating
the template graph and embedding it. Replaces any existing embedded graph.

@param Asset      - The target asset (must implement IDataflowInstanceInterface)
@param TemplateId - Template identifier returned by ListDataflowTemplatesForAssetClass.
                    Pass an empty string to assign a fresh empty graph.
@return true on success, false on failure
```

<a id="sym-333974"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/Toolsets/DataflowAgent/Source/DataflowAgent/Public/DataflowAgentModule.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogDataflowAgent,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-333975"></a>

## FDataflowAgentModule::StartupModule

Plugins/Experimental/Toolsets/DataflowAgent/Source/DataflowAgent/Public/DataflowAgentModule.h, строка 13 · prototype

```
void FDataflowAgentModule::StartupModule()
```

[Разбор связанной реализации](symbols-0334.md#sym-333917)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-333976"></a>

## FDataflowAgentModule::ShutdownModule

Plugins/Experimental/Toolsets/DataflowAgent/Source/DataflowAgent/Public/DataflowAgentModule.h, строка 14 · prototype

```
void FDataflowAgentModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0334.md#sym-333918)

<a id="sym-333977"></a>

## UDataflowGraphEditingSkill::UDataflowGraphEditingSkill

Plugins/Experimental/Toolsets/DataflowAgent/Source/DataflowAgent/Public/DataflowAgentSkills.h, строка 17 · function

```
UDataflowGraphEditingSkill::UDataflowGraphEditingSkill()
```

AST · строки 17–20

```
19 Записывает в Description значение TEXT("Skill for generating and editing Dataflow graphs (simulation / deformation nodes)")
```

<a id="sym-333978"></a>

## UDataflowGraphEditingSkill::GeneratePrompt_Implementation

Plugins/Experimental/Toolsets/DataflowAgent/Source/DataflowAgent/Public/DataflowAgentSkills.h, строка 23 · function

```
FString UDataflowGraphEditingSkill::GeneratePrompt_Implementation(const FString & InitialInstructions) const
```

AST · строки 23–43

```
26 Объявляет — FString NodeList = UDataflowAgentToolset::ListNodeTypes(true);
28 Объявляет — FString Prompt;
29 Обновляет Prompt операцией += с TEXT("You are an AI assistant helping the user build and edit Unreal Engine Dataflow graphs.\n\n")
30 Обновляет Prompt операцией += с TEXT("You can also create Dataflow-compatible assets (e.g. ChaosClothAsset, GeometryCollection, ")
31 Обновляет Prompt операцией += с TEXT("FleshAsset, GroomAsset) and assign Dataflow templates to them:\n")
32 Обновляет Prompt операцией += с TEXT("  - ListDataflowCompatibleAssetTypes()         : enumerate asset classes that can host a Dataflow graph\n")
33 Обновляет Prompt операцией += с TEXT("  - ListDataflowTemplatesForAssetClass(Class)  : list registered templates compatible with an asset class\n")
34 Обновляет Prompt операцией += с TEXT("  - CreateDataflowCompatibleAsset(...)         : create a new asset with an empty embedded Dataflow\n")
35 Обновляет Prompt операцией += с TEXT("  - CreateDataflowCompatibleAssetFromTemplate(...) : create an asset preloaded with a template\n")
36 Обновляет Prompt операцией += с TEXT("  - AssignDataflowTemplate(Asset, TemplateId)  : (re)assign a template to an existing asset\n")
37 Обновляет Prompt операцией += с TEXT("Template ids are opaque strings returned by ListDataflowTemplatesForAssetClass - pass them back verbatim.\n\n")
38 Обновляет Prompt операцией += с TEXT("Available node types:\n")
39 Обновляет Prompt операцией += с NodeList
40 Обновляет Prompt операцией += с TEXT("\n\n")
41 Обновляет Prompt операцией += с InitialInstructions
42 Возвращает Prompt
```

<a id="sym-333979"></a>

## UE::ToolsetRegistry::BitmapAnnotation::__anone9f668720111::GetGlyphIndex

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/BitmapAnnotation.cpp, строка 90 · function

```
int32 UE::ToolsetRegistry::BitmapAnnotation::__anone9f668720111::GetGlyphIndex(TCHAR Ch)
```

AST · строки 90–101

```
92 Если (Ch >= TEXT(' ') && Ch <= TEXT('_'))
94   Возвращает Ch - TEXT(' ')
96 Если (Ch >= TEXT('a') && Ch <= TEXT('z'))
98   Возвращает Ch - TEXT('a') + (TEXT('A') - TEXT(' '))
100 Возвращает 0
```

<a id="sym-333980"></a>

## UE::ToolsetRegistry::BitmapAnnotation::FBitmapCanvas::SetPixel

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/BitmapAnnotation.cpp, строка 106 · function

```
void UE::ToolsetRegistry::BitmapAnnotation::FBitmapCanvas::SetPixel(int32 X,int32 Y,const FColor & Color)
```

AST · строки 106–112

```
108 Если (X >= 0 && X < Size.X && Y >= 0 && Y < Size.Y)
110   Записывает в Pixels[Y * Size.X + X] значение Color
```

<a id="sym-333981"></a>

## UE::ToolsetRegistry::BitmapAnnotation::FBitmapCanvas::BlendPixel

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/BitmapAnnotation.cpp, строка 114 · function

```
void UE::ToolsetRegistry::BitmapAnnotation::FBitmapCanvas::BlendPixel(int32 X,int32 Y,const FColor & Color,float Alpha)
```

AST · строки 114–126

```
116 Если (X < 0 || X >= Size.X || Y < 0 || Y >= Size.Y)
118   Завершает вызов без значения
120 Объявляет — FColor& Dst = Pixels[Y * Size.X + X];
121 Объявляет — const uint8 A = static_cast<uint8>(FMath::Clamp(Alpha, 0.f, 1.f) * 255.f);
122 Записывает в Dst.R значение static_cast<uint8>((Color.R * A + Dst.R * (255 - A)) / 255)
123 Записывает в Dst.G значение static_cast<uint8>((Color.G * A + Dst.G * (255 - A)) / 255)
124 Записывает в Dst.B значение static_cast<uint8>((Color.B * A + Dst.B * (255 - A)) / 255)
125 Записывает в Dst.A значение 255
```

<a id="sym-333982"></a>

## UE::ToolsetRegistry::BitmapAnnotation::FBitmapCanvas::DrawLine

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/BitmapAnnotation.cpp, строка 130 · function

```
void UE::ToolsetRegistry::BitmapAnnotation::FBitmapCanvas::DrawLine(int32 X0,int32 Y0,int32 X1,int32 Y1,const FColor & Color,float Alpha)
```

AST · строки 130–156

```
132 Объявляет — const int32 DX = FMath::Abs(X1 - X0);
133 Объявляет — const int32 DY = FMath::Abs(Y1 - Y0);
134 Объявляет — const int32 SX = X0 < X1 ? 1 : -1;
135 Объявляет — const int32 SY = Y0 < Y1 ? 1 : -1;
136 Объявляет — int32 Err = DX - DY;
143 Объявляет — const int32 MaxIter = DX + DY + 1;
145 Цикл — for (int32 i = 0; i < MaxIter; ++i)
147   Вызывает BlendPixel(X0, Y0, Color, Alpha)
148   Если (X0 == X1 && Y0 == Y1)
150     Выходит из ближайшего цикла или switch — break;
152   Объявляет — const int32 E2 = 2 * Err;
153   Если (E2 > -DY)
153     Обновляет Err операцией -= с DY
153     Обновляет X0 операцией += с SX
154   Если (E2 < DX)
154     Обновляет Err операцией += с DX
154     Обновляет Y0 операцией += с SY
```

<a id="sym-333983"></a>

## UE::ToolsetRegistry::BitmapAnnotation::FBitmapCanvas::DrawLineThick

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/BitmapAnnotation.cpp, строка 158 · function

```
void UE::ToolsetRegistry::BitmapAnnotation::FBitmapCanvas::DrawLineThick(int32 X0,int32 Y0,int32 X1,int32 Y1,const FColor & Color,int32 Thickness,float Alpha)
```

AST · строки 158–168

```
160 Объявляет — const int32 Half = Thickness / 2;
161 Цикл — for (int32 DX = -Half; DX <= Half; ++DX)
163   Цикл — for (int32 DY = -Half; DY <= Half; ++DY)
165     Вызывает DrawLine(X0 + DX, Y0 + DY, X1 + DX, Y1 + DY, Color, Alpha)
```

<a id="sym-333984"></a>

## UE::ToolsetRegistry::BitmapAnnotation::FBitmapCanvas::DrawDot

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/BitmapAnnotation.cpp, строка 170 · function

```
void UE::ToolsetRegistry::BitmapAnnotation::FBitmapCanvas::DrawDot(int32 CX,int32 CY,int32 Radius,const FColor & Color)
```

AST · строки 170–183

```
172 Объявляет — const int32 R2 = Radius * Radius;
173 Цикл — for (int32 DY = -Radius; DY <= Radius; ++DY)
175   Цикл — for (int32 DX = -Radius; DX <= Radius; ++DX)
177     Если (DX * DX + DY * DY <= R2)
179       Вызывает SetPixel(CX + DX, CY + DY, Color)
```

<a id="sym-333985"></a>

## UE::ToolsetRegistry::BitmapAnnotation::GetGlyphWidth

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/BitmapAnnotation.cpp, строка 187 · function

```
int32 UE::ToolsetRegistry::BitmapAnnotation::GetGlyphWidth()
```

AST · строки 187–190

```
189 Возвращает GLYPH_WIDTH
```

<a id="sym-333986"></a>

## UE::ToolsetRegistry::BitmapAnnotation::GetGlyphHeight

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/BitmapAnnotation.cpp, строка 192 · function

```
int32 UE::ToolsetRegistry::BitmapAnnotation::GetGlyphHeight()
```

AST · строки 192–195

```
194 Возвращает GLYPH_HEIGHT
```

<a id="sym-333987"></a>

## UE::ToolsetRegistry::BitmapAnnotation::GetGlyphAdvance

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/BitmapAnnotation.cpp, строка 197 · function

```
int32 UE::ToolsetRegistry::BitmapAnnotation::GetGlyphAdvance(int32 Scale)
```

AST · строки 197–201

```
200 Возвращает GLYPH_WIDTH * Scale + Scale
```

<a id="sym-333988"></a>

## UE::ToolsetRegistry::BitmapAnnotation::MeasureString

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/BitmapAnnotation.cpp, строка 203 · function

```
int32 UE::ToolsetRegistry::BitmapAnnotation::MeasureString(const FString & Text,int32 Scale)
```

AST · строки 203–206

```
205 Возвращает Text.Len() * GetGlyphAdvance(Scale)
```

<a id="sym-333989"></a>

## UE::ToolsetRegistry::BitmapAnnotation::FBitmapCanvas::DrawChar

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/BitmapAnnotation.cpp, строка 208 · function

```
void UE::ToolsetRegistry::BitmapAnnotation::FBitmapCanvas::DrawChar(int32 X,int32 Y,TCHAR Ch,const FColor & Color,int32 Scale)
```

AST · строки 208–233

```
210 Объявляет — const int32 Idx = GetGlyphIndex(Ch);
211 Если (Idx < 0 || Idx >= static_cast<int32>(UE_ARRAY_COUNT(GlyphData)))
213   Завершает вызов без значения
216 Цикл — for (int32 Row = 0; Row < GLYPH_HEIGHT; ++Row)
218   Объявляет — const uint8 Bits = GlyphData[Idx][Row];
219   Цикл — for (int32 Col = 0; Col < GLYPH_WIDTH; ++Col)
221     Если (Bits & (1 << (GLYPH_WIDTH - 1 - Col)))
223       Цикл — for (int32 SY = 0; SY < Scale; ++SY)
225         Цикл — for (int32 SX = 0; SX < Scale; ++SX)
227           Вызывает SetPixel(X + Col * Scale + SX, Y + Row * Scale + SY, Color)
```

<a id="sym-333990"></a>

## UE::ToolsetRegistry::BitmapAnnotation::FBitmapCanvas::DrawString

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/BitmapAnnotation.cpp, строка 235 · function

```
void UE::ToolsetRegistry::BitmapAnnotation::FBitmapCanvas::DrawString(int32 X,int32 Y,const FString & Text,const FColor & Color,int32 Scale,bool bDrawBackground)
```

AST · строки 235–258

```
237 Объявляет — const int32 CharW = GetGlyphAdvance(Scale);
238 Объявляет — const int32 CharH = GLYPH_HEIGHT * Scale;
239 Объявляет — const int32 TextW = Text.Len() * CharW;
240 Объявляет — const int32 Padding = Scale;
242 Если (bDrawBackground)
244   Объявляет — const FColor BgColor(0, 0, 0, 200);
245   Цикл — for (int32 BY = Y - Padding; BY < Y + CharH + Padding; ++BY)
247     Цикл — for (int32 BX = X - Padding; BX < X + TextW + Padding; ++BX)
249       Вызывает BlendPixel(BX, BY, BgColor, 0.7f)
254 Цикл — for (int32 i = 0; i < Text.Len(); ++i)
256   Вызывает DrawChar(X + i * CharW, Y, Text[i], Color, Scale)
```

<a id="sym-333991"></a>

## UE::ToolsetRegistry::BitmapAnnotation::ProjectWorldToScreen

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/BitmapAnnotation.cpp, строка 262 · function

```
bool UE::ToolsetRegistry::BitmapAnnotation::ProjectWorldToScreen(const FVector & WorldPos,const FMatrix & ViewProjectionMatrix,FIntPoint Size,int32 & OutX,int32 & OutY)
```

AST · строки 262–277

```
264 Объявляет — const FVector4 Projected = ViewProjectionMatrix.TransformFVector4(FVector4(WorldPos, 1.0));
265 Если (Projected.W <= 0.0)
267   Возвращает false
270 Объявляет — const double InvW = 1.0 / Projected.W;
271 Объявляет — const double NdcX = Projected.X * InvW;
272 Объявляет — const double NdcY = Projected.Y * InvW;
274 Записывает в OutX значение FMath::RoundToInt((NdcX * 0.5 + 0.5) * Size.X)
275 Записывает в OutY значение FMath::RoundToInt((1.0 - (NdcY * 0.5 + 0.5)) * Size.Y)
276 Возвращает true
```

<a id="sym-333992"></a>

## UE::ToolsetRegistry::BitmapAnnotation::ProjectLineClipped

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/BitmapAnnotation.cpp, строка 279 · function

```
bool UE::ToolsetRegistry::BitmapAnnotation::ProjectLineClipped(const FVector & A,const FVector & B,const FMatrix & ViewProjectionMatrix,FIntPoint Size,int32 & OutX0,int32 & OutY0,int32 & OutX1,int32 & OutY1,const FVector & CamPos,const FVector & CamFwd)
```

AST · строки 279–326

```
286 Объявляет — constexpr double NearOffset = 10.0;
287 Объявляет — const FVector PlanePoint = CamPos + CamFwd * NearOffset;
289 Объявляет — const double DistA = FVector::DotProduct(A - PlanePoint, CamFwd);
290 Объявляет — const double DistB = FVector::DotProduct(B - PlanePoint, CamFwd);
292 Если (DistA <= 0.0 && DistB <= 0.0)
294   Возвращает false
297 Объявляет — FVector ClipA = A;
298 Объявляет — FVector ClipB = B;
300 Если (DistA <= 0.0)
302   Объявляет — const double T = DistA / (DistA - DistB);
303   Записывает в ClipA значение A + (B - A) * T
305 Иначе
305   Если (DistB <= 0.0)
307     Объявляет — const double T = DistB / (DistB - DistA);
308     Записывает в ClipB значение B + (A - B) * T
311 Если (!ProjectWorldToScreen(ClipA, ViewProjectionMatrix, Size, OutX0, OutY0) || !ProjectWorldToScreen(ClipB, ViewProjectionMatrix, Size, OutX1, OutY1))
314   Возвращает false
319 Объявляет — constexpr int32 Limit = 10000;
320 Записывает в OutX0 значение FMath::Clamp(OutX0, -Limit, Limit)
321 Записывает в OutY0 значение FMath::Clamp(OutY0, -Limit, Limit)
322 Записывает в OutX1 значение FMath::Clamp(OutX1, -Limit, Limit)
323 Записывает в OutY1 значение FMath::Clamp(OutY1, -Limit, Limit)
325 Возвращает true
```

<a id="sym-333993"></a>

## UE::ToolsetRegistry::BitmapAnnotation::DrawWorldGrid

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/BitmapAnnotation.cpp, строка 330 · function

```
void UE::ToolsetRegistry::BitmapAnnotation::DrawWorldGrid(FBitmapCanvas & Canvas,const FMatrix & ViewProjectionMatrix,const FVector & CamLoc,const FVector & CamFwd,double GridSpacing,double GridExtent,double GridHeight,double MaxLabelDistance)
```

AST · строки 330–532

```
340 Объявляет — const FIntPoint Size = Canvas.Size;
342 Объявляет — const FColor AxisXColor(255, 80, 80, 255);
343 Объявляет — const FColor AxisYColor(80, 255, 80, 255);
344 Объявляет — const FColor GridLabelColor(200, 230, 255, 255);
345 Объявляет — const FColor LabelDotColor(100, 200, 255, 255);
347 Объявляет — const double MinCoord = -GridExtent;
348 Объявляет — const double MaxCoord = GridExtent;
353 Операция — struct FGridLOD { double Spacing; double MaxDrawDist; FColor Color; float Alpha; int32 Thickness; }
367 Объявляет — const FColor GridColorFine (0, 60, 120, 255);
368 Объявляет — const FColor GridColorMid (0, 80, 160, 255);
369 Объявляет — const FColor GridColorBright (0, 100, 200, 255);
370 Объявляет — const FColor GridColorCoarse (20, 120, 220, 255);
372 Объявляет — const TArray<FGridLOD> GridLODs = { { GridSpacing / 5.0, 1500.0, GridColorFine, 0.50f, 1 }, { GridSpacing, 5000.0, GridColorMid, 0.65f, 1 }, { GridSpacing * 2.0, 10000.0, GridColorBright, 0.75f, 1 }, { GridSpacing * 4.0, GridExtent * 2.0, GridColorCoarse, 0.85f, 1 }, };
379 Цикл — for (int32 LODIdx = GridLODs.Num() - 1; LODIdx >= 0; --LODIdx)
381   Объявляет — const FGridLOD& LOD = GridLODs[LODIdx];
383   Объявляет — double LODMinX = FMath::Max(MinCoord, CamLoc.X - LOD.MaxDrawDist);
384   Объявляет — double LODMaxX = FMath::Min(MaxCoord, CamLoc.X + LOD.MaxDrawDist);
385   Объявляет — double LODMinY = FMath::Max(MinCoord, CamLoc.Y - LOD.MaxDrawDist);
386   Объявляет — double LODMaxY = FMath::Min(MaxCoord, CamLoc.Y + LOD.MaxDrawDist);
387   Записывает в LODMinX значение FMath::FloorToDouble(LODMinX / LOD.Spacing) * LOD.Spacing
388   Записывает в LODMaxX значение FMath::CeilToDouble (LODMaxX / LOD.Spacing) * LOD.Spacing
389   Записывает в LODMinY значение FMath::FloorToDouble(LODMinY / LOD.Spacing) * LOD.Spacing
390   Записывает в LODMaxY значение FMath::CeilToDouble (LODMaxY / LOD.Spacing) * LOD.Spacing
394   Объявляет — auto IsDrawnByCoarser = [&](int64 Units) -> bool { for (int32 C = LODIdx + 1; C < GridLODs.Num(); ++C) { const int64 CS = FMath::RoundToInt64(GridLODs[C].Spacing); if (CS > 0 && (Units % CS) == 0) { return true; } } return false; };
408   Цикл — for (double Y = LODMinY; Y <= LODMaxY; Y += LOD.Spacing)
411     Если (FMath::IsNearlyZero(Y))
411       Переходит к следующей итерации — continue;
412     Если (LODIdx < GridLODs.Num() - 1 && IsDrawnByCoarser(FMath::RoundToInt64(Y)))
412       Переходит к следующей итерации — continue;
414     Цикл — for (double X = LODMinX; X < LODMaxX; X += LOD.Spacing)
416       Объявляет — const FVector A(X, Y, GridHeight);
417       Объявляет — const FVector B(X + LOD.Spacing, Y, GridHeight);
418       Объявляет — int32 SX0, SY0, SX1, SY1;
419       Если (ProjectLineClipped(A, B, ViewProjectionMatrix, Size, SX0, SY0, SX1, SY1, CamLoc, CamFwd))
421         Вызывает Canvas.DrawLineThick(SX0, SY0, SX1, SY1, LOD.Color, LOD.Thickness, LOD.Alpha)
427   Цикл — for (double X = LODMinX; X <= LODMaxX; X += LOD.Spacing)
429     Если (FMath::IsNearlyZero(X))
429       Переходит к следующей итерации — continue;
430     Если (LODIdx < GridLODs.Num() - 1 && IsDrawnByCoarser(FMath::RoundToInt64(X)))
430       Переходит к следующей итерации — continue;
432     Цикл — for (double Y = LODMinY; Y < LODMaxY; Y += LOD.Spacing)
434       Объявляет — const FVector A(X, Y, GridHeight);
435       Объявляет — const FVector B(X, Y + LOD.Spacing, GridHeight);
436       Объявляет — int32 SX0, SY0, SX1, SY1;
437       Если (ProjectLineClipped(A, B, ViewProjectionMatrix, Size, SX0, SY0, SX1, SY1, CamLoc, CamFwd))
439         Вызывает Canvas.DrawLineThick(SX0, SY0, SX1, SY1, LOD.Color, LOD.Thickness, LOD.Alpha)
447 Объявляет — double AxisSegLen = GridSpacing / 5.0;
448 Если (AxisSegLen < 10.0)
448   Записывает в AxisSegLen значение 100.0
450 Цикл — for (double X = MinCoord; X < MaxCoord; X += AxisSegLen)
452   Объявляет — const FVector A(X, 0.0, GridHeight);
453   Объявляет — const FVector B(X + AxisSegLen, 0.0, GridHeight);
454   Объявляет — int32 SX0, SY0, SX1, SY1;
455   Если (ProjectLineClipped(A, B, ViewProjectionMatrix, Size, SX0, SY0, SX1, SY1, CamLoc, CamFwd))
457     Вызывает Canvas.DrawLineThick(SX0, SY0, SX1, SY1, AxisXColor, 2, 0.95f)
460 Цикл — for (double Y = MinCoord; Y < MaxCoord; Y += AxisSegLen)
462   Объявляет — const FVector A(0.0, Y, GridHeight);
463   Объявляет — const FVector B(0.0, Y + AxisSegLen, GridHeight);
464   Объявляет — int32 SX0, SY0, SX1, SY1;
465   Если (ProjectLineClipped(A, B, ViewProjectionMatrix, Size, SX0, SY0, SX1, SY1, CamLoc, CamFwd))
467     Вызывает Canvas.DrawLineThick(SX0, SY0, SX1, SY1, AxisYColor, 2, 0.95f)
473 Объявляет — int32 TotalLabelsDrawn = 0;
474 Объявляет — constexpr int32 MaxTotalLabels = 400;
475 Объявляет — const double LabelSpacing = GridSpacing;
476 Объявляет — const double LabelRange = FMath::Min<double>(GridExtent, MaxLabelDistance);
477 Объявляет — const double LabelMinX = FMath::FloorToDouble((CamLoc.X - LabelRange) / LabelSpacing) * LabelSpacing;
478 Объявляет — const double LabelMaxX = FMath::CeilToDouble ((CamLoc.X + LabelRange) / LabelSpacing) * LabelSpacing;
479 Объявляет — const double LabelMinY = FMath::FloorToDouble((CamLoc.Y - LabelRange) / LabelSpacing) * LabelSpacing;
480 Объявляет — const double LabelMaxY = FMath::CeilToDouble ((CamLoc.Y + LabelRange) / LabelSpacing) * LabelSpacing;
482 Цикл — for (double X = LabelMinX; X <= LabelMaxX && TotalLabelsDrawn < MaxTotalLabels; X += LabelSpacing)
484   Цикл — for (double Y = LabelMinY; Y <= LabelMaxY && TotalLabelsDrawn < MaxTotalLabels; Y += LabelSpacing)
486     Объявляет — const FVector WorldPos(X, Y, GridHeight);
487     Объявляет — const float Dist = FVector::Dist(CamLoc, WorldPos);
488     Объявляет — const int32 XIdx = FMath::RoundToInt(X / LabelSpacing);
489     Объявляет — const int32 YIdx = FMath::RoundToInt(Y / LabelSpacing);
492     Если (Dist >= 4000.f)
494       Если ((XIdx % 4) != 0 || (YIdx % 4) != 0)
494         Переходит к следующей итерации — continue;
496     Иначе
496       Если (Dist >= 1500.f)
498         Если ((XIdx % 2) != 0 || (YIdx % 2) != 0)
498           Переходит к следующей итерации — continue;
501     Если (Dist > MaxLabelDistance)
501       Переходит к следующей итерации — continue;
503     Объявляет — int32 ScreenX, ScreenY;
504     Если (!ProjectWorldToScreen(WorldPos, ViewProjectionMatrix, Size, ScreenX, ScreenY))
504       Переходит к следующей итерации — continue;
505     Если (ScreenX < 0 || ScreenX >= Size.X || ScreenY < 0 || ScreenY >= Size.Y)
505       Переходит к следующей итерации — continue;
507     Объявляет — const FString Label = FString::Printf(TEXT("(%d,%d)"), FMath::RoundToInt32(X / 100.0), FMath::RoundToInt32(Y / 100.0));
511     Вызывает Canvas.DrawDot(ScreenX, ScreenY, 3, LabelDotColor)
512     Вызывает Canvas.DrawString(ScreenX + 5, ScreenY - 4, Label, GridLabelColor, 2, /*bDrawBackground=*/true)
513     Операция — ++TotalLabelsDrawn
519 Объявляет — int32 OX, OY;
520 Если (ProjectWorldToScreen(FVector(0.0, 0.0, GridHeight), ViewProjectionMatrix, Size, OX, OY) && OX >= 0 && OX < Size.X && OY >= 0 && OY < Size.Y)
523   Вызывает Canvas.DrawDot(OX, OY, 5, FColor(255, 255, 0, 255))
524   Вызывает Canvas.DrawString(OX + 8, OY - 8, TEXT("ORIGIN(0,0)"), FColor(255, 255, 0, 255), 2, true)
527 Объявляет — const int32 LegendX = Size.X - 120;
528 Объявляет — const int32 LegendY = Size.Y - 50;
529 Вызывает Canvas.DrawString(LegendX, LegendY, TEXT("X->"), AxisXColor, 2, true)
530 Вызывает Canvas.DrawString(LegendX + 55, LegendY, TEXT("Y->"), AxisYColor, 2, true)
```

<a id="sym-333994"></a>

## UE::ToolsetRegistry::BitmapAnnotation::DrawWorldGrid::__anone9f668720202

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/BitmapAnnotation.cpp, строка 395 · function

```
bool UE::ToolsetRegistry::BitmapAnnotation::DrawWorldGrid::__anone9f668720202(int64 Units)
```

Лямбда AST · строки 395–405

```
394 Захват лямбды — [&]
396 Цикл — for (int32 C = LODIdx + 1; C < GridLODs.Num(); ++C)
398   Объявляет — const int64 CS = FMath::RoundToInt64(GridLODs[C].Spacing);
399   Если (CS > 0 && (Units % CS) == 0)
401     Возвращает true
404 Возвращает false
```

<a id="sym-333995"></a>

## UE::ToolsetRegistry::BitmapAnnotation::DrawActorLabels

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/BitmapAnnotation.cpp, строка 534 · function

```
void UE::ToolsetRegistry::BitmapAnnotation::DrawActorLabels(FBitmapCanvas & Canvas,TArrayView<const FActorLabelCandidate> Candidates)
```

AST · строки 534–623

```
536 Объявляет — const FIntPoint Size = Canvas.Size;
538 Объявляет — const FColor LabelColor(255, 255, 255, 255);
539 Объявляет — const FColor BoxColor (255, 200, 50, 255);
540 Объявляет — const FColor LeaderColor(255, 200, 50, 180);
543 Операция — struct FRect { int32 X = 0, Y = 0, W = 0, H = 0; bool Overlaps(int32 OX, int32 OY, int32 OW, int32 OH) const { return !(OX + OW < X || OX > X + W || OY + OH < Y || OY > Y + H); } }
551 Объявляет — TArray<FRect> OccupiedRects;
552 Вызывает OccupiedRects.Reserve(Candidates.Num())
554 Перебор — for (const FActorLabelCandidate& Cand : Candidates)
557   Вызывает Canvas.DrawLine(Cand.ScreenX - 6, Cand.ScreenY, Cand.ScreenX + 6, Cand.ScreenY, BoxColor, 0.9f)
558   Вызывает Canvas.DrawLine(Cand.ScreenX, Cand.ScreenY - 6, Cand.ScreenX, Cand.ScreenY + 6, BoxColor, 0.9f)
560   Объявляет — const int32 LabelW = MeasureString(Cand.DisplayLabel, Cand.TextScale);
561   Объявляет — const int32 CharH = GetGlyphHeight() * Cand.TextScale;
562   Объявляет — const int32 Padding = Cand.TextScale;
563   Объявляет — const int32 RectH = CharH + Padding * 2;
564   Объявляет — const int32 RectW = LabelW + Padding * 2;
568   Объявляет — const int32 BaseX = Cand.ScreenX - LabelW / 2;
569   Объявляет — const int32 BaseY = Cand.ScreenY - RectH - 8;
570   Объявляет — int32 FinalX = BaseX;
571   Объявляет — int32 FinalY = BaseY;
573   Объявляет — const int32 OffsetStep = RectH + 4;
574   Объявляет — const int32 Offsets[] = { 0, OffsetStep, -OffsetStep, OffsetStep * 2, -OffsetStep * 2 };
575   Объявляет — bool bPlaced = false;
576   Перебор — for (int32 Off : Offsets)
578     Объявляет — const int32 TestY = BaseY + Off;
579     Объявляет — bool bOverlap = false;
580     Перебор — for (const FRect& Rect : OccupiedRects)
582       Если (Rect.Overlaps(BaseX - Padding, TestY - Padding, RectW, RectH))
584         Записывает в bOverlap значение true
585         Выходит из ближайшего цикла или switch — break;
588     Если (!bOverlap)
590       Записывает в FinalY значение TestY
591       Записывает в bPlaced значение true
592       Выходит из ближайшего цикла или switch — break;
595   Если (!bPlaced)
597     Записывает в FinalY значение BaseY
601   Записывает в FinalX значение FMath::Clamp(FinalX, 0, FMath::Max(0, Size.X - RectW))
602   Записывает в FinalY значение FMath::Clamp(FinalY, 0, FMath::Max(0, Size.Y - RectH))
609   Объявляет — const bool bLabelWasMoved = (FinalX != BaseX) || (FinalY != BaseY);
610   Если (bLabelWasMoved)
612     Объявляет — const int32 LabelCenterX = FinalX + LabelW / 2;
613     Объявляет — const int32 LabelBottomY = FinalY + CharH + Padding;
614     Объявляет — const int32 LabelTopY = FinalY - Padding;
615     Объявляет — const int32 LineEndY = (Cand.ScreenY > LabelBottomY) ? LabelBottomY : LabelTopY;
616     Вызывает Canvas.DrawLine(LabelCenterX, LineEndY, Cand.ScreenX, Cand.ScreenY, LeaderColor, 0.5f)
619   Вызывает Canvas.DrawString(FinalX, FinalY, Cand.DisplayLabel, LabelColor, Cand.TextScale, /*bDrawBackground=*/true)
621   Вызывает OccupiedRects.Add({ FinalX - Padding, FinalY - Padding, RectW, RectH })
```

<a id="sym-333996"></a>

## UE::ToolsetRegistry::BitmapAnnotation::DrawActorLabels::FRect::Overlaps

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/BitmapAnnotation.cpp, строка 546 · function

```
bool UE::ToolsetRegistry::BitmapAnnotation::DrawActorLabels::FRect::Overlaps(int32 OX,int32 OY,int32 OW,int32 OH) const
```

AST · строки 546–549

```
548 Возвращает !(OX + OW < X || OX > X + W || OY + OH < Y || OY > Y + H)
```

<a id="sym-333997"></a>

## UE::ToolsetRegistry::BitmapAnnotation::FBitmapCanvas::FBitmapCanvas

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/BitmapAnnotation.h, строка 29 · function

```
UE::ToolsetRegistry::BitmapAnnotation::FBitmapCanvas::FBitmapCanvas(TArray<FColor> & InPixels,FIntPoint InSize)
```

AST · строки 29–33

```
30 Инициализирует — : Pixels(InPixels) , Size(InSize)
32 Пустое тело функции.
```

<a id="sym-333998"></a>

## UE::ToolsetRegistry::BitmapAnnotation::FBitmapCanvas::SetPixel

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/BitmapAnnotation.h, строка 38 · prototype

```
void UE::ToolsetRegistry::BitmapAnnotation::FBitmapCanvas::SetPixel(int32 X,int32 Y,const FColor & Color)
```

[Разбор связанной реализации](symbols-0334.md#sym-333980)

Комментарий исходника

```
Write a single pixel, clipped to the bitmap bounds.
```

<a id="sym-333999"></a>

## UE::ToolsetRegistry::BitmapAnnotation::FBitmapCanvas::BlendPixel

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/BitmapAnnotation.h, строка 41 · prototype

```
void UE::ToolsetRegistry::BitmapAnnotation::FBitmapCanvas::BlendPixel(int32 X,int32 Y,const FColor & Color,float Alpha=1.0f)
```

[Разбор связанной реализации](symbols-0334.md#sym-333981)

Комментарий исходника

```
Alpha-blend a single pixel over the existing contents.
```

<a id="sym-334000"></a>

## UE::ToolsetRegistry::BitmapAnnotation::FBitmapCanvas::DrawLine

Plugins/Experimental/Toolsets/EditorToolset/Source/EditorToolset/Private/BitmapAnnotation.h, строка 46 · prototype

```
void UE::ToolsetRegistry::BitmapAnnotation::FBitmapCanvas::DrawLine(int32 X0,int32 Y0,int32 X1,int32 Y1,const FColor & Color,float Alpha=0.6f)
```

[Разбор связанной реализации](symbols-0334.md#sym-333982)

Комментарий исходника

```
Bresenham line with alpha blending and a runaway-iteration cap.
```

