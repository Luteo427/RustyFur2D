# Записи 1513001–1514000

[По модулям](README.md) · [Предыдущий том](symbols-1513.md) · [Следующий том](symbols-1515.md)

<a id="sym-1513001"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/PropertyPath/Private/Tests/PropertyPathHelpersTest.cpp, строка 9 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogPropertyPathHelpersTest,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1513002"></a>

## FSetPrimitivesTest::RunTest

Source/Runtime/PropertyPath/Private/Tests/PropertyPathHelpersTest.cpp, строка 54 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FSetPrimitivesTest,"System.PropertyPath.SetPrimitivesTest",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::EngineFilter)bool FSetPrimitivesTest::RunTest(const FString & Parameters)
```

AST · строки 54–98

```
56 Объявляет — bool GPassing = true;
59 Объявляет — FPropertyPathTestBed Test = {};
60 Объявляет — FPropertyPathTestBed CppTest = {};
61 Записывает в CppTest.Object->Bool значение true
63 Вызывает PropertyPathHelpers::SetPropertyValue(Test.Object, FString("Bool"), true)
64 Обновляет GPassing операцией &= с TestEqual(TEXT("Primitive Bool Set"), Test.Object->Bool, true)
65 Обновляет GPassing операцией &= с TestEqual(TEXT("Primitive Bool Set Cpp Equivalent"), *Test.Object, *CppTest.Object)
66 Обновляет GPassing операцией &= с TestEqual(TEXT("Primitive Bool Setter Called"), Test.Object->IsSetterCalled(), false)
67 Обновляет GPassing операцией &= с TestEqual(TEXT("Primitive Bool Getter Called"), Test.Object->IsGetterCalled(), false)
68 Вызывает Test.Object->ResetGetterSetterFlags()
72 Объявляет — FPropertyPathTestBed Test = {};
73 Объявляет — FPropertyPathTestBed CppTest = {};
74 Записывает в CppTest.Object->Integer значение 1
76 Вызывает PropertyPathHelpers::SetPropertyValue(Test.Object, FString("Integer"), 1)
77 Обновляет GPassing операцией &= с TestEqual(TEXT("Primitive Integer Set"), Test.Object->Integer, 1)
78 Обновляет GPassing операцией &= с TestEqual(TEXT("Primitive Integer Set Cpp Equivalent"), *Test.Object, *CppTest.Object)
79 Обновляет GPassing операцией &= с TestEqual(TEXT("Primitive Integer Setter Called"), Test.Object->IsSetterCalled(), false)
80 Обновляет GPassing операцией &= с TestEqual(TEXT("Primitive Integer Getter Called"), Test.Object->IsGetterCalled(), false)
81 Вызывает Test.Object->ResetGetterSetterFlags()
85 Объявляет — FPropertyPathTestBed Test = {};
86 Объявляет — FPropertyPathTestBed CppTest = {};
87 Вызывает CppTest.Object->SetFloat(1.5f)
89 Вызывает PropertyPathHelpers::SetPropertyValue(Test.Object, FString("Float"), 1.5f)
90 Обновляет GPassing операцией &= с TestEqual(TEXT("Primitive Float Set"), Test.Object->Float, 1.5f)
91 Обновляет GPassing операцией &= с TestEqual(TEXT("Primitive Float Set Cpp Equivalent"), *Test.Object, *CppTest.Object)
92 Обновляет GPassing операцией &= с TestEqual(TEXT("Primitive Float Setter Called"), Test.Object->IsSetterCalled(), true)
93 Обновляет GPassing операцией &= с TestEqual(TEXT("Primitive Float Getter Called"), Test.Object->IsGetterCalled(), false)
94 Вызывает Test.Object->ResetGetterSetterFlags()
97 Возвращает GPassing
```

<a id="sym-1513003"></a>

## FSetInvalidInputIsNoOp::RunTest

Source/Runtime/PropertyPath/Private/Tests/PropertyPathHelpersTest.cpp, строка 101 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FSetInvalidInputIsNoOp,"System.PropertyPath.SetInvalidInputIsNoOp",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::EngineFilter)bool FSetInvalidInputIsNoOp::RunTest(const FString & Parameters)
```

AST · строки 101–148

```
103 Объявляет — bool GPassing = true;
108 Объявляет — FPropertyPathTestBed Test = {};
110 Вызывает PropertyPathHelpers::SetPropertyValue(Test.Object, FString("Bool"), Test.ModifiedStruct)
111 Обновляет GPassing операцией &= с TestEqual(TEXT("Bool Invalid Input Set No Op"), Test.Object->Bool, false)
112 Обновляет GPassing операцией &= с TestEqual(TEXT("Bool Setter Called"), Test.Object->IsSetterCalled(), false)
113 Обновляет GPassing операцией &= с TestEqual(TEXT("Bool Getter Called"), Test.Object->IsGetterCalled(), false)
114 Вызывает Test.Object->ResetGetterSetterFlags()
118 Объявляет — FPropertyPathTestBed Test = {};
120 Вызывает PropertyPathHelpers::SetPropertyValue(Test.Object, FString("Integer"), Test.ModifiedStruct)
121 Обновляет GPassing операцией &= с TestEqual(TEXT("Integer Invalid Input Set No Op"), Test.Object->Integer, 0)
122 Обновляет GPassing операцией &= с TestEqual(TEXT("Integer Setter Called"), Test.Object->IsSetterCalled(), false)
123 Обновляет GPassing операцией &= с TestEqual(TEXT("Integer Getter Called"), Test.Object->IsGetterCalled(), false)
124 Вызывает Test.Object->ResetGetterSetterFlags()
128 Объявляет — FPropertyPathTestBed Test = {};
130 Вызывает PropertyPathHelpers::SetPropertyValue(Test.Object, FString("Float"), Test.ModifiedStruct)
131 Обновляет GPassing операцией &= с TestEqual(TEXT("Float Invalid Input Set No Op"), Test.Object->Float, 0.0f)
132 Обновляет GPassing операцией &= с TestEqual(TEXT("Float Setter Called"), Test.Object->IsSetterCalled(), false)
133 Обновляет GPassing операцией &= с TestEqual(TEXT("Float Getter Called"), Test.Object->IsGetterCalled(), false)
134 Вызывает Test.Object->ResetGetterSetterFlags()
138 Объявляет — FPropertyPathTestBed Test = {};
140 Вызывает PropertyPathHelpers::SetPropertyValue(Test.Object, FString("Struct"), 1)
141 Обновляет GPassing операцией &= с TestEqual(TEXT("Struct Invalid Input Set No Op"), Test.Object->Struct, Test.DefaultStruct)
142 Обновляет GPassing операцией &= с TestEqual(TEXT("Struct Setter Called"), Test.Object->IsSetterCalled(), false)
143 Обновляет GPassing операцией &= с TestEqual(TEXT("Struct Getter Called"), Test.Object->IsGetterCalled(), false)
144 Вызывает Test.Object->ResetGetterSetterFlags()
147 Возвращает GPassing
```

<a id="sym-1513004"></a>

## FSetStringTest::RunTest

Source/Runtime/PropertyPath/Private/Tests/PropertyPathHelpersTest.cpp, строка 151 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FSetStringTest,"System.PropertyPath.SetStringTest",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::EngineFilter)bool FSetStringTest::RunTest(const FString & Parameters)
```

AST · строки 151–169

```
153 Объявляет — bool GPassing = true;
156 Объявляет — FPropertyPathTestBed Test = {};
157 Объявляет — FPropertyPathTestBed CppTest = {};
158 Записывает в CppTest.Object->String значение FString("NewValue")
160 Вызывает PropertyPathHelpers::SetPropertyValue(Test.Object, FString("String"), FString("NewValue"))
161 Обновляет GPassing операцией &= с TestEqual(TEXT("String Set"), Test.Object->String, FString("NewValue"))
162 Обновляет GPassing операцией &= с TestEqual(TEXT("String Set Cpp Equivalent"), *Test.Object, *CppTest.Object)
163 Обновляет GPassing операцией &= с TestEqual(TEXT("String Setter Called"), Test.Object->IsSetterCalled(), false)
164 Обновляет GPassing операцией &= с TestEqual(TEXT("String Getter Called"), Test.Object->IsGetterCalled(), false)
165 Вызывает Test.Object->ResetGetterSetterFlags()
168 Возвращает GPassing
```

<a id="sym-1513005"></a>

## FSetEnumTest::RunTest

Source/Runtime/PropertyPath/Private/Tests/PropertyPathHelpersTest.cpp, строка 172 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FSetEnumTest,"System.PropertyPath.SetEnumTest",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::EngineFilter)bool FSetEnumTest::RunTest(const FString & Parameters)
```

AST · строки 172–246

```
174 Объявляет — bool GPassing = true;
177 Объявляет — FPropertyPathTestBed Test = {};
178 Объявляет — FPropertyPathTestBed CppTest = {};
179 Записывает в CppTest.Object->EnumTwo значение Two
181 Вызывает PropertyPathHelpers::SetPropertyValue(Test.Object, FString("EnumTwo"), Two)
182 Обновляет GPassing операцией &= с TestEqual(TEXT("Enum Set"), Test.Object->EnumTwo, Two)
183 Обновляет GPassing операцией &= с TestEqual(TEXT("Enum Set Cpp Equivalent"), *Test.Object, *CppTest.Object)
184 Обновляет GPassing операцией &= с TestEqual(TEXT("Enum Setter Called"), Test.Object->IsSetterCalled(), false)
185 Обновляет GPassing операцией &= с TestEqual(TEXT("Enum Getter Called"), Test.Object->IsGetterCalled(), false)
186 Вызывает Test.Object->ResetGetterSetterFlags()
191 Объявляет — FPropertyPathTestBed Test = {};
192 Объявляет — FPropertyPathTestBed CppTest = {};
193 Записывает в CppTest.Object->EnumOne значение Four
194 Записывает в CppTest.Object->EnumTwo значение Three
195 Записывает в CppTest.Object->EnumThree значение Two
196 Записывает в CppTest.Object->EnumFour значение One
198 Вызывает PropertyPathHelpers::SetPropertyValue(Test.Object, FString("EnumOne"), Four)
199 Записывает в CppTest.Object->EnumOne значение Four
200 Обновляет GPassing операцией &= с TestEqual(TEXT("Enum Set Cpp Equivalent"), *Test.Object, *CppTest.Object)
202 Вызывает PropertyPathHelpers::SetPropertyValue(Test.Object, FString("EnumTwo"), Three)
203 Записывает в CppTest.Object->EnumTwo значение Three
204 Обновляет GPassing операцией &= с TestEqual(TEXT("Enum Set Cpp Equivalent"), *Test.Object, *CppTest.Object)
206 Вызывает PropertyPathHelpers::SetPropertyValue(Test.Object, FString("EnumThree"), Two)
207 Записывает в CppTest.Object->EnumThree значение Two
208 Обновляет GPassing операцией &= с TestEqual(TEXT("Enum Set Cpp Equivalent"), *Test.Object, *CppTest.Object)
210 Вызывает PropertyPathHelpers::SetPropertyValue(Test.Object, FString("EnumFour"), One)
211 Записывает в CppTest.Object->EnumFour значение One
212 Обновляет GPassing операцией &= с TestEqual(TEXT("Enum Set Cpp Equivalent"), *Test.Object, *CppTest.Object)
214 Обновляет GPassing операцией &= с TestEqual(TEXT("Enum Close No Overwrite Set"), Test.Object->EnumOne, Four)
215 Обновляет GPassing операцией &= с TestEqual(TEXT("Enum Close No Overwrite Set"), Test.Object->EnumTwo, Three)
216 Обновляет GPassing операцией &= с TestEqual(TEXT("Enum Close No Overwrite Set"), Test.Object->EnumThree, Two)
217 Обновляет GPassing операцией &= с TestEqual(TEXT("Enum Close No Overwrite Set"), Test.Object->EnumFour, One)
219 Вызывает PropertyPathHelpers::SetPropertyValue(Test.Object, FString("EnumFour"), Four)
220 Записывает в CppTest.Object->EnumFour значение Four
221 Обновляет GPassing операцией &= с TestEqual(TEXT("Enum Set Cpp Equivalent"), *Test.Object, *CppTest.Object)
223 Вызывает PropertyPathHelpers::SetPropertyValue(Test.Object, FString("EnumThree"), Three)
224 Записывает в CppTest.Object->EnumThree значение Three
225 Обновляет GPassing операцией &= с TestEqual(TEXT("Enum Set Cpp Equivalent"), *Test.Object, *CppTest.Object)
227 Вызывает PropertyPathHelpers::SetPropertyValue(Test.Object, FString("EnumTwo"), Two)
228 Записывает в CppTest.Object->EnumTwo значение Two
229 Обновляет GPassing операцией &= с TestEqual(TEXT("Enum Set Cpp Equivalent"), *Test.Object, *CppTest.Object)
231 Вызывает PropertyPathHelpers::SetPropertyValue(Test.Object, FString("EnumOne"), One)
232 Записывает в CppTest.Object->EnumOne значение One
233 Обновляет GPassing операцией &= с TestEqual(TEXT("Enum Set Cpp Equivalent"), *Test.Object, *CppTest.Object)
235 Обновляет GPassing операцией &= с TestEqual(TEXT("Enum Close No Overwrite Set"), Test.Object->EnumOne, One)
236 Обновляет GPassing операцией &= с TestEqual(TEXT("Enum Close No Overwrite Set"), Test.Object->EnumTwo, Two)
237 Обновляет GPassing операцией &= с TestEqual(TEXT("Enum Close No Overwrite Set"), Test.Object->EnumThree, Three)
238 Обновляет GPassing операцией &= с TestEqual(TEXT("Enum Close No Overwrite Set"), Test.Object->EnumFour, Four)
240 Обновляет GPassing операцией &= с TestEqual(TEXT("Enum Setter Called"), Test.Object->IsSetterCalled(), false)
241 Обновляет GPassing операцией &= с TestEqual(TEXT("Enum Getter Called"), Test.Object->IsGetterCalled(), false)
242 Вызывает Test.Object->ResetGetterSetterFlags()
245 Возвращает GPassing
```

<a id="sym-1513006"></a>

## FSetStructTest::RunTest

Source/Runtime/PropertyPath/Private/Tests/PropertyPathHelpersTest.cpp, строка 249 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FSetStructTest,"System.PropertyPath.SetStructTest",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::EngineFilter)bool FSetStructTest::RunTest(const FString & Parameters)
```

AST · строки 249–293

```
251 Объявляет — bool GPassing = true;
254 Объявляет — FPropertyPathTestBed Test = {};
255 Объявляет — FPropertyPathTestBed CppTest = {};
256 Вызывает CppTest.Object->SetStruct(Test.ModifiedStruct)
258 Вызывает PropertyPathHelpers::SetPropertyValue(Test.Object, FString("Struct"), Test.ModifiedStruct)
259 Обновляет GPassing операцией &= с TestEqual(TEXT("Struct Set"), Test.Object->Struct, Test.ModifiedStruct)
260 Обновляет GPassing операцией &= с TestEqual(TEXT("Struct Set Cpp Equivalent"), *Test.Object, *CppTest.Object)
261 Обновляет GPassing операцией &= с TestEqual(TEXT("Struct Setter Called"), Test.Object->IsSetterCalled(), true)
262 Обновляет GPassing операцией &= с TestEqual(TEXT("Struct Getter Called"), Test.Object->IsGetterCalled(), false)
263 Вызывает Test.Object->ResetGetterSetterFlags()
267 Объявляет — FPropertyPathTestBed Test = {};
268 Объявляет — FPropertyPathTestBed CppTest = {};
269 Вызывает CppTest.Object->SetStructRef(Test.ModifiedStruct)
271 Вызывает PropertyPathHelpers::SetPropertyValue(Test.Object, FString("StructRef"), Test.ModifiedStruct)
272 Обновляет GPassing операцией &= с TestEqual(TEXT("Struct Ref Set"), Test.Object->StructRef, Test.ModifiedStruct)
273 Обновляет GPassing операцией &= с TestEqual(TEXT("Struct Ref Set Cpp Equivalent"), *Test.Object, *CppTest.Object)
274 Обновляет GPassing операцией &= с TestEqual(TEXT("Struct Setter Called"), Test.Object->IsSetterCalled(), true)
275 Обновляет GPassing операцией &= с TestEqual(TEXT("Struct Getter Called"), Test.Object->IsGetterCalled(), false)
276 Вызывает Test.Object->ResetGetterSetterFlags()
280 Объявляет — FPropertyPathTestBed Test = {};
281 Объявляет — FPropertyPathTestBed CppTest = {};
282 Вызывает CppTest.Object->SetStructConstRef(Test.ModifiedStruct)
284 Вызывает PropertyPathHelpers::SetPropertyValue(Test.Object, FString("StructConstRef"), Test.ModifiedStruct)
285 Обновляет GPassing операцией &= с TestEqual(TEXT("Struct Const Ref Set"), Test.Object->StructConstRef, Test.ModifiedStruct)
286 Обновляет GPassing операцией &= с TestEqual(TEXT("Struct Const Ref Set Cpp Equivalent"), *Test.Object, *CppTest.Object)
287 Обновляет GPassing операцией &= с TestEqual(TEXT("Struct Setter Called"), Test.Object->IsSetterCalled(), true)
288 Обновляет GPassing операцией &= с TestEqual(TEXT("Struct Getter Called"), Test.Object->IsGetterCalled(), false)
289 Вызывает Test.Object->ResetGetterSetterFlags()
292 Возвращает GPassing
```

<a id="sym-1513007"></a>

## FSetInnerObjectTest::RunTest

Source/Runtime/PropertyPath/Private/Tests/PropertyPathHelpersTest.cpp, строка 296 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FSetInnerObjectTest,"System.PropertyPath.SetInnerObjectTest",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::EngineFilter)bool FSetInnerObjectTest::RunTest(const FString & Parameters)
```

AST · строки 296–314

```
298 Объявляет — bool GPassing = true;
301 Объявляет — FPropertyPathTestBed Test = {};
302 Объявляет — FPropertyPathTestBed CppTest = {};
303 Записывает в CppTest.Object->InnerObject значение CppTest.ModifiedObject
305 Вызывает PropertyPathHelpers::SetPropertyValue(Test.Object, FString("InnerObject"), Test.ModifiedObject)
306 Обновляет GPassing операцией &= с TestEqual(TEXT("Inner Object Set"), Test.Object->InnerObject, Test.ModifiedObject)
307 Обновляет GPassing операцией &= с TestEqual(TEXT("Inner Object Set Cpp Equivalent"), *Test.Object, *CppTest.Object)
308 Обновляет GPassing операцией &= с TestEqual(TEXT("Inner Object Setter Called"), Test.Object->IsSetterCalled(), false)
309 Обновляет GPassing операцией &= с TestEqual(TEXT("Inner Object Getter Called"), Test.Object->IsGetterCalled(), false)
310 Вызывает Test.Object->ResetGetterSetterFlags()
313 Возвращает GPassing
```

<a id="sym-1513008"></a>

## FSetStructDataTest::RunTest

Source/Runtime/PropertyPath/Private/Tests/PropertyPathHelpersTest.cpp, строка 317 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FSetStructDataTest,"System.PropertyPath.SetStructDataTest",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::EngineFilter)bool FSetStructDataTest::RunTest(const FString & Parameters)
```

AST · строки 317–364

```
319 Объявляет — bool GPassing = true;
322 Объявляет — FPropertyPathTestBed Test = {};
323 Объявляет — FPropertyPathTestBed CppTest = {};
324 Вызывает CppTest.Object->SetStruct(Test.ModifiedStruct)
326 Объявляет — UScriptStruct* ScriptStruct = TBaseStructure<FPropertyPathTestStruct>::Get();
327 Вызывает PropertyPathHelpers::SetPropertyValue(Test.Object, FString("Struct"), ScriptStruct, (const uint8*)&Test.ModifiedStruct)
328 Обновляет GPassing операцией &= с TestEqual(TEXT("Struct Data Set"), Test.Object->Struct, Test.ModifiedStruct)
329 Обновляет GPassing операцией &= с TestEqual(TEXT("Struct Data Set Cpp Equivalent"), *Test.Object, *CppTest.Object)
330 Обновляет GPassing операцией &= с TestEqual(TEXT("Struct Setter Called"), Test.Object->IsSetterCalled(), true)
331 Обновляет GPassing операцией &= с TestEqual(TEXT("Struct Getter Called"), Test.Object->IsGetterCalled(), false)
332 Вызывает Test.Object->ResetGetterSetterFlags()
336 Объявляет — FPropertyPathTestBed Test = {};
337 Объявляет — FPropertyPathTestBed CppTest = {};
338 Вызывает CppTest.Object->SetStructRef(Test.ModifiedStruct)
340 Объявляет — UScriptStruct* ScriptStruct = TBaseStructure<FPropertyPathTestStruct>::Get();
341 Вызывает PropertyPathHelpers::SetPropertyValue(Test.Object, FString("StructRef"), ScriptStruct, (const uint8*)&Test.ModifiedStruct)
342 Обновляет GPassing операцией &= с TestEqual(TEXT("Struct Ref Data Set"), Test.Object->StructRef, Test.ModifiedStruct)
343 Обновляет GPassing операцией &= с TestEqual(TEXT("Struct Ref Data Set Cpp Equivalent"), *Test.Object, *CppTest.Object)
344 Обновляет GPassing операцией &= с TestEqual(TEXT("Struct Setter Called"), Test.Object->IsSetterCalled(), true)
345 Обновляет GPassing операцией &= с TestEqual(TEXT("Struct Getter Called"), Test.Object->IsGetterCalled(), false)
346 Вызывает Test.Object->ResetGetterSetterFlags()
350 Объявляет — FPropertyPathTestBed Test = {};
351 Объявляет — FPropertyPathTestBed CppTest = {};
352 Вызывает CppTest.Object->SetStructConstRef(Test.ModifiedStruct)
354 Объявляет — UScriptStruct* ScriptStruct = TBaseStructure<FPropertyPathTestStruct>::Get();
355 Вызывает PropertyPathHelpers::SetPropertyValue(Test.Object, FString("StructConstRef"), ScriptStruct, (const uint8*)&Test.ModifiedStruct)
356 Обновляет GPassing операцией &= с TestEqual(TEXT("Struct Const Ref Data Set"), Test.Object->StructConstRef, Test.ModifiedStruct)
357 Обновляет GPassing операцией &= с TestEqual(TEXT("Struct Const Ref Data Set Cpp Equivalent"), *Test.Object, *CppTest.Object)
358 Обновляет GPassing операцией &= с TestEqual(TEXT("Struct Setter Called"), Test.Object->IsSetterCalled(), true)
359 Обновляет GPassing операцией &= с TestEqual(TEXT("Struct Getter Called"), Test.Object->IsGetterCalled(), false)
360 Вызывает Test.Object->ResetGetterSetterFlags()
363 Возвращает GPassing
```

<a id="sym-1513009"></a>

## FSetStructMemberTest::RunTest

Source/Runtime/PropertyPath/Private/Tests/PropertyPathHelpersTest.cpp, строка 367 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FSetStructMemberTest,"System.PropertyPath.SetStructMemberTest",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::EngineFilter)bool FSetStructMemberTest::RunTest(const FString & Parameters)
```

AST · строки 367–423

```
369 Объявляет — bool GPassing = true;
372 Объявляет — FPropertyPathTestBed Test = {};
373 Объявляет — FPropertyPathTestBed CppTest = {};
374 Записывает в CppTest.Object->Struct.Float значение 1.5f
375 Вызывает CppTest.Object->SetStruct(CppTest.Object->Struct)
377 Вызывает PropertyPathHelpers::SetPropertyValue(Test.Object, FString("Struct.Float"), 1.5f)
378 Обновляет GPassing операцией &= с TestEqual(TEXT("Struct Member Set"), Test.Object->Struct.Float, 1.5f)
379 Обновляет GPassing операцией &= с TestEqual(TEXT("Struct Member Set Cpp Equivalent"), *Test.Object, *CppTest.Object)
380 Обновляет GPassing операцией &= с TestEqual(TEXT("Struct Setter Called"), Test.Object->IsSetterCalled(), true)
383 Обновляет GPassing операцией &= с TestEqual(TEXT("Struct Getter Called"), Test.Object->IsGetterCalled(), true)
385 Вызывает Test.Object->ResetGetterSetterFlags()
389 Объявляет — FPropertyPathTestBed Test = {};
390 Объявляет — FPropertyPathTestBed CppTest = {};
391 Записывает в CppTest.Object->StructRef.Float значение 1.5f
392 Вызывает CppTest.Object->SetStructRef(CppTest.Object->StructRef)
394 Вызывает PropertyPathHelpers::SetPropertyValue(Test.Object, FString("StructRef.Float"), 1.5f)
395 Обновляет GPassing операцией &= с TestEqual(TEXT("Struct Ref Member Set"), Test.Object->StructRef.Float, 1.5f)
396 Обновляет GPassing операцией &= с TestEqual(TEXT("Struct Ref Member Set Cpp Equivalent"), *Test.Object, *CppTest.Object)
397 Обновляет GPassing операцией &= с TestEqual(TEXT("Struct Setter Called"), Test.Object->IsSetterCalled(), true)
400 Обновляет GPassing операцией &= с TestEqual(TEXT("Struct Getter Called"), Test.Object->IsGetterCalled(), true)
402 Вызывает Test.Object->ResetGetterSetterFlags()
406 Объявляет — FPropertyPathTestBed Test = {};
407 Объявляет — FPropertyPathTestBed CppTest = {};
408 Записывает в CppTest.Object->StructConstRef.Float значение 1.5f
409 Вызывает CppTest.Object->SetStructConstRef(CppTest.Object->StructConstRef)
411 Вызывает PropertyPathHelpers::SetPropertyValue(Test.Object, FString("StructConstRef.Float"), 1.5f)
412 Обновляет GPassing операцией &= с TestEqual(TEXT("Struct Const Ref Member Set"), Test.Object->StructConstRef.Float, 1.5f)
413 Обновляет GPassing операцией &= с TestEqual(TEXT("Struct Const Ref Member Set Cpp Equivalent"), *Test.Object, *CppTest.Object)
414 Обновляет GPassing операцией &= с TestEqual(TEXT("Struct Setter Called"), Test.Object->IsSetterCalled(), true)
417 Обновляет GPassing операцией &= с TestEqual(TEXT("Struct Getter Called"), Test.Object->IsGetterCalled(), true)
419 Вызывает Test.Object->ResetGetterSetterFlags()
422 Возвращает GPassing
```

<a id="sym-1513010"></a>

## FSetStructInnerObjectMemberTest::RunTest

Source/Runtime/PropertyPath/Private/Tests/PropertyPathHelpersTest.cpp, строка 426 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FSetStructInnerObjectMemberTest,"System.PropertyPath.SetStructInnerObjectMemberTest",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::EngineFilter)bool FSetStructInnerObjectMemberTest::RunTest(const FString & Parameters)
```

AST · строки 426–482

```
428 Объявляет — bool GPassing = true;
431 Объявляет — FPropertyPathTestBed Test = {};
432 Объявляет — FPropertyPathTestBed CppTest = {};
433 Записывает в CppTest.Object->Struct.InnerObject значение CppTest.ModifiedObject
434 Вызывает CppTest.Object->SetStruct(CppTest.Object->Struct)
436 Вызывает PropertyPathHelpers::SetPropertyValue(Test.Object, FString("Struct.InnerObject"), Test.ModifiedObject)
437 Обновляет GPassing операцией &= с TestEqual(TEXT("Struct Inner Object Member Set"), Test.Object->Struct.InnerObject, Test.ModifiedObject)
438 Обновляет GPassing операцией &= с TestEqual(TEXT("Struct Inner Object Member Set Cpp Equivalent"), *Test.Object, *CppTest.Object)
439 Обновляет GPassing операцией &= с TestEqual(TEXT("Struct Setter Called"), Test.Object->IsSetterCalled(), true)
442 Обновляет GPassing операцией &= с TestEqual(TEXT("Struct Getter Called"), Test.Object->IsGetterCalled(), true)
444 Вызывает Test.Object->ResetGetterSetterFlags()
448 Объявляет — FPropertyPathTestBed Test = {};
449 Объявляет — FPropertyPathTestBed CppTest = {};
450 Записывает в CppTest.Object->StructRef.InnerObject значение CppTest.ModifiedObject
451 Вызывает CppTest.Object->SetStructRef(CppTest.Object->StructRef)
453 Вызывает PropertyPathHelpers::SetPropertyValue(Test.Object, FString("StructRef.InnerObject"), Test.ModifiedObject)
454 Обновляет GPassing операцией &= с TestEqual(TEXT("Struct Ref Inner Object Member Set"), Test.Object->StructRef.InnerObject, Test.ModifiedObject)
455 Обновляет GPassing операцией &= с TestEqual(TEXT("Struct Ref Inner Object Member Set Cpp Equivalent"), *Test.Object, *CppTest.Object)
456 Обновляет GPassing операцией &= с TestEqual(TEXT("Struct Setter Called"), Test.Object->IsSetterCalled(), true)
459 Обновляет GPassing операцией &= с TestEqual(TEXT("Struct Getter Called"), Test.Object->IsGetterCalled(), true)
461 Вызывает Test.Object->ResetGetterSetterFlags()
465 Объявляет — FPropertyPathTestBed Test = {};
466 Объявляет — FPropertyPathTestBed CppTest = {};
467 Записывает в CppTest.Object->StructConstRef.InnerObject значение CppTest.ModifiedObject
468 Вызывает CppTest.Object->SetStructConstRef(CppTest.Object->StructConstRef)
470 Вызывает PropertyPathHelpers::SetPropertyValue(Test.Object, FString("StructConstRef.InnerObject"), Test.ModifiedObject)
471 Обновляет GPassing операцией &= с TestEqual(TEXT("Struct Const Ref Inner Object Member Set"), Test.Object->StructConstRef.InnerObject, Test.ModifiedObject)
472 Обновляет GPassing операцией &= с TestEqual(TEXT("Struct Const Ref Inner Object Member Set Cpp Equivalent"), *Test.Object, *CppTest.Object)
473 Обновляет GPassing операцией &= с TestEqual(TEXT("Struct Setter Called"), Test.Object->IsSetterCalled(), true)
476 Обновляет GPassing операцией &= с TestEqual(TEXT("Struct Getter Called"), Test.Object->IsGetterCalled(), true)
478 Вызывает Test.Object->ResetGetterSetterFlags()
481 Возвращает GPassing
```

<a id="sym-1513011"></a>

## FSetInnerStructMemberTest::RunTest

Source/Runtime/PropertyPath/Private/Tests/PropertyPathHelpersTest.cpp, строка 485 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FSetInnerStructMemberTest,"System.PropertyPath.SetInnerStructMemberTest",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::EngineFilter)bool FSetInnerStructMemberTest::RunTest(const FString & Parameters)
```

AST · строки 485–507

```
487 Объявляет — bool GPassing = true;
490 Объявляет — FPropertyPathTestBed Test = {};
491 Объявляет — FPropertyPathTestBed CppTest = {};
492 Записывает в CppTest.Object->Struct.InnerStruct.Float значение 1.5f
493 Вызывает CppTest.Object->SetStruct(CppTest.Object->Struct)
495 Вызывает PropertyPathHelpers::SetPropertyValue(Test.Object, FString("Struct.InnerStruct.Float"), 1.5f)
496 Обновляет GPassing операцией &= с TestEqual(TEXT("Inner Struct Member Set"), Test.Object->Struct.InnerStruct.Float, 1.5f)
497 Обновляет GPassing операцией &= с TestEqual(TEXT("Inner Struct Member Set Cpp Equivalent"), *Test.Object, *CppTest.Object)
498 Обновляет GPassing операцией &= с TestEqual(TEXT("Struct Setter Called"), Test.Object->IsSetterCalled(), true)
501 Обновляет GPassing операцией &= с TestEqual(TEXT("Struct Getter Called"), Test.Object->IsGetterCalled(), true)
503 Вызывает Test.Object->ResetGetterSetterFlags()
506 Возвращает GPassing
```

<a id="sym-1513012"></a>

## FSetPrimitivesInnerObjectTest::RunTest

Source/Runtime/PropertyPath/Private/Tests/PropertyPathHelpersTest.cpp, строка 510 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FSetPrimitivesInnerObjectTest,"System.PropertyPath.SetPrimitivesInnerObjectTest",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::EngineFilter)bool FSetPrimitivesInnerObjectTest::RunTest(const FString & Parameters)
```

AST · строки 510–563

```
512 Объявляет — bool GPassing = true;
515 Объявляет — FPropertyPathTestBed Test = {};
516 Объявляет — FPropertyPathTestBed CppTest = {};
517 Записывает в CppTest.Object->InnerObject->Bool значение true
519 Вызывает PropertyPathHelpers::SetPropertyValue(Test.Object, FString("InnerObject.Bool"), true)
520 Обновляет GPassing операцией &= с TestEqual(TEXT("Primitive Inner Object Bool Set"), Test.Object->InnerObject->Bool, true)
521 Обновляет GPassing операцией &= с TestEqual(TEXT("Primitive Inner Object Bool Set Cpp Equivalent"), *Test.Object, *CppTest.Object)
522 Обновляет GPassing операцией &= с TestEqual(TEXT("Primitive Inner Object Bool Setter Called"), Test.Object->InnerObject->IsSetterCalled(), false)
523 Обновляет GPassing операцией &= с TestEqual(TEXT("Primitive Inner Object Bool Getter Called"), Test.Object->InnerObject->IsGetterCalled(), false)
524 Обновляет GPassing операцией &= с TestEqual(TEXT("Primitive Bool Setter Called"), Test.Object->IsSetterCalled(), false)
525 Обновляет GPassing операцией &= с TestEqual(TEXT("Primitive Bool Getter Called"), Test.Object->IsGetterCalled(), false)
526 Вызывает Test.Object->InnerObject->ResetGetterSetterFlags()
527 Вызывает Test.Object->ResetGetterSetterFlags()
531 Объявляет — FPropertyPathTestBed Test = {};
532 Объявляет — FPropertyPathTestBed CppTest = {};
533 Записывает в CppTest.Object->InnerObject->Integer значение 1
535 Вызывает PropertyPathHelpers::SetPropertyValue(Test.Object, FString("InnerObject.Integer"), 1)
536 Обновляет GPassing операцией &= с TestEqual(TEXT("Primitive Inner Object Integer Set"), Test.Object->InnerObject->Integer, 1)
537 Обновляет GPassing операцией &= с TestEqual(TEXT("Primitive Inner Object Integer Set Cpp Equivalent"), *Test.Object, *CppTest.Object)
538 Обновляет GPassing операцией &= с TestEqual(TEXT("Primitive Inner Object Integer Setter Called"), Test.Object->InnerObject->IsSetterCalled(), false)
539 Обновляет GPassing операцией &= с TestEqual(TEXT("Primitive Inner Object Integer Getter Called"), Test.Object->InnerObject->IsGetterCalled(), false)
540 Обновляет GPassing операцией &= с TestEqual(TEXT("Primitive Bool Setter Called"), Test.Object->IsSetterCalled(), false)
541 Обновляет GPassing операцией &= с TestEqual(TEXT("Primitive Bool Getter Called"), Test.Object->IsGetterCalled(), false)
542 Вызывает Test.Object->InnerObject->ResetGetterSetterFlags()
543 Вызывает Test.Object->ResetGetterSetterFlags()
547 Объявляет — FPropertyPathTestBed Test = {};
548 Объявляет — FPropertyPathTestBed CppTest = {};
549 Вызывает CppTest.Object->InnerObject->SetFloat(1.5f)
551 Вызывает PropertyPathHelpers::SetPropertyValue(Test.Object, FString("InnerObject.Float"), 1.5f)
552 Обновляет GPassing операцией &= с TestEqual(TEXT("Primitive Inner Object Float Set"), Test.Object->InnerObject->Float, 1.5f)
553 Обновляет GPassing операцией &= с TestEqual(TEXT("Primitive Inner Object Float Set Cpp Equivalent"), *Test.Object, *CppTest.Object)
554 Обновляет GPassing операцией &= с TestEqual(TEXT("Primitive Inner Object Float Setter Called"), Test.Object->InnerObject->IsSetterCalled(), true)
555 Обновляет GPassing операцией &= с TestEqual(TEXT("Primitive Inner Object Float Getter Called"), Test.Object->InnerObject->IsGetterCalled(), false)
556 Обновляет GPassing операцией &= с TestEqual(TEXT("Primitive Float Setter Called"), Test.Object->IsSetterCalled(), false)
557 Обновляет GPassing операцией &= с TestEqual(TEXT("Primitive Float Getter Called"), Test.Object->IsGetterCalled(), false)
558 Вызывает Test.Object->InnerObject->ResetGetterSetterFlags()
559 Вызывает Test.Object->ResetGetterSetterFlags()
562 Возвращает GPassing
```

<a id="sym-1513013"></a>

## FSetStringInnerObjectTest::RunTest

Source/Runtime/PropertyPath/Private/Tests/PropertyPathHelpersTest.cpp, строка 566 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FSetStringInnerObjectTest,"System.PropertyPath.SetStringInnerObjectTest",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::EngineFilter)bool FSetStringInnerObjectTest::RunTest(const FString & Parameters)
```

AST · строки 566–587

```
568 Объявляет — bool GPassing = true;
571 Объявляет — FPropertyPathTestBed Test = {};
572 Объявляет — FPropertyPathTestBed CppTest = {};
573 Записывает в CppTest.Object->InnerObject->String значение FString("NewValue")
575 Вызывает PropertyPathHelpers::SetPropertyValue(Test.Object, FString("InnerObject.String"), FString("NewValue"))
576 Обновляет GPassing операцией &= с TestEqual(TEXT("Inner Object String Set"), Test.Object->InnerObject->String, FString("NewValue"))
577 Обновляет GPassing операцией &= с TestEqual(TEXT("Inner Object String Set Cpp Equivalent"), *Test.Object, *CppTest.Object)
578 Обновляет GPassing операцией &= с TestEqual(TEXT("Inner Object String Setter Called"), Test.Object->InnerObject->IsSetterCalled(), false)
579 Обновляет GPassing операцией &= с TestEqual(TEXT("Inner Object String Getter Called"), Test.Object->InnerObject->IsGetterCalled(), false)
580 Обновляет GPassing операцией &= с TestEqual(TEXT("String Setter Called"), Test.Object->IsSetterCalled(), false)
581 Обновляет GPassing операцией &= с TestEqual(TEXT("String Getter Called"), Test.Object->IsGetterCalled(), false)
582 Вызывает Test.Object->InnerObject->ResetGetterSetterFlags()
583 Вызывает Test.Object->ResetGetterSetterFlags()
586 Возвращает GPassing
```

<a id="sym-1513014"></a>

## FSetStructInnerObjectTest::RunTest

Source/Runtime/PropertyPath/Private/Tests/PropertyPathHelpersTest.cpp, строка 590 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FSetStructInnerObjectTest,"System.PropertyPath.SetStructInnerObjectTest",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::EngineFilter)bool FSetStructInnerObjectTest::RunTest(const FString & Parameters)
```

AST · строки 590–610

```
592 Объявляет — bool GPassing = true;
595 Объявляет — FPropertyPathTestBed Test = {};
596 Объявляет — FPropertyPathTestBed CppTest = {};
597 Вызывает CppTest.Object->InnerObject->SetStruct(Test.ModifiedStruct)
599 Вызывает PropertyPathHelpers::SetPropertyValue(Test.Object, FString("InnerObject.Struct"), Test.ModifiedStruct)
600 Обновляет GPassing операцией &= с TestEqual(TEXT("Inner Object Struct Set"), Test.Object->InnerObject->Struct, Test.ModifiedStruct)
601 Обновляет GPassing операцией &= с TestEqual(TEXT("Inner Object Struct Set Cpp Equivalent"), *Test.Object, *CppTest.Object)
602 Обновляет GPassing операцией &= с TestEqual(TEXT("Inner Object Struct Setter Called"), Test.Object->InnerObject->IsSetterCalled(), true)
603 Обновляет GPassing операцией &= с TestEqual(TEXT("Inner Object Struct Getter Called"), Test.Object->InnerObject->IsGetterCalled(), false)
604 Обновляет GPassing операцией &= с TestEqual(TEXT("Struct Setter Called"), Test.Object->IsSetterCalled(), false)
605 Обновляет GPassing операцией &= с TestEqual(TEXT("Struct Getter Called"), Test.Object->IsGetterCalled(), false)
606 Вызывает Test.Object->InnerObject->ResetGetterSetterFlags()
607 Вызывает Test.Object->ResetGetterSetterFlags()
609 Возвращает GPassing
```

<a id="sym-1513015"></a>

## FSetStructMemberInnerObjectTest::RunTest

Source/Runtime/PropertyPath/Private/Tests/PropertyPathHelpersTest.cpp, строка 613 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FSetStructMemberInnerObjectTest,"System.PropertyPath.SetStructMemberInnerObjectTest",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::EngineFilter)bool FSetStructMemberInnerObjectTest::RunTest(const FString & Parameters)
```

AST · строки 613–637

```
615 Объявляет — bool GPassing = true;
618 Объявляет — FPropertyPathTestBed Test = {};
619 Объявляет — FPropertyPathTestBed CppTest = {};
620 Записывает в CppTest.Object->InnerObject->Struct.Float значение 1.5f
621 Вызывает CppTest.Object->InnerObject->SetStruct(CppTest.Object->InnerObject->Struct)
623 Вызывает PropertyPathHelpers::SetPropertyValue(Test.Object, FString("InnerObject.Struct.Float"), 1.5f)
624 Обновляет GPassing операцией &= с TestEqual(TEXT("Inner Object Struct Member Set"), Test.Object->InnerObject->Struct.Float, 1.5f)
625 Обновляет GPassing операцией &= с TestEqual(TEXT("Inner Object Struct Member Set Cpp Equivalent"), *Test.Object, *CppTest.Object)
626 Обновляет GPassing операцией &= с TestEqual(TEXT("Inner Object Struct Setter Called"), Test.Object->InnerObject->IsSetterCalled(), true)
629 Обновляет GPassing операцией &= с TestEqual(TEXT("Inner Object Struct Getter Called"), Test.Object->InnerObject->IsGetterCalled(), true)
631 Обновляет GPassing операцией &= с TestEqual(TEXT("Struct Setter Called"), Test.Object->IsSetterCalled(), false)
632 Обновляет GPassing операцией &= с TestEqual(TEXT("Struct Getter Called"), Test.Object->IsGetterCalled(), false)
633 Вызывает Test.Object->ResetGetterSetterFlags()
636 Возвращает GPassing
```

<a id="sym-1513016"></a>

## FSetInnerStructMemberInnerObjectTest::RunTest

Source/Runtime/PropertyPath/Private/Tests/PropertyPathHelpersTest.cpp, строка 640 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FSetInnerStructMemberInnerObjectTest,"System.PropertyPath.SetInnerStructMemberInnerObjectTest",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::EngineFilter)bool FSetInnerStructMemberInnerObjectTest::RunTest(const FString & Parameters)
```

AST · строки 640–664

```
642 Объявляет — bool GPassing = true;
645 Объявляет — FPropertyPathTestBed Test = {};
646 Объявляет — FPropertyPathTestBed CppTest = {};
647 Записывает в CppTest.Object->InnerObject->Struct.InnerStruct.Float значение 1.5f
648 Вызывает CppTest.Object->InnerObject->SetStruct(CppTest.Object->InnerObject->Struct)
650 Вызывает PropertyPathHelpers::SetPropertyValue(Test.Object, FString("InnerObject.Struct.InnerStruct.Float"), 1.5f)
651 Обновляет GPassing операцией &= с TestEqual(TEXT("Inner Object Inner Struct Member Set"), Test.Object->InnerObject->Struct.InnerStruct.Float, 1.5f)
652 Обновляет GPassing операцией &= с TestEqual(TEXT("Inner Object Inner Struct Member Set Cpp Equivalent"), *Test.Object, *CppTest.Object)
653 Обновляет GPassing операцией &= с TestEqual(TEXT("Inner Object Inner Struct Setter Called"), Test.Object->InnerObject->IsSetterCalled(), true)
656 Обновляет GPassing операцией &= с TestEqual(TEXT("Inner Object Inner Struct Getter Called"), Test.Object->InnerObject->IsGetterCalled(), true)
658 Обновляет GPassing операцией &= с TestEqual(TEXT("Inner Struct Setter Called"), Test.Object->IsSetterCalled(), false)
659 Обновляет GPassing операцией &= с TestEqual(TEXT("Inner Struct Getter Called"), Test.Object->IsGetterCalled(), false)
660 Вызывает Test.Object->ResetGetterSetterFlags()
663 Возвращает GPassing
```

<a id="sym-1513017"></a>

## FSetInnerStructMemberEnumInnerObjectTest::RunTest

Source/Runtime/PropertyPath/Private/Tests/PropertyPathHelpersTest.cpp, строка 667 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FSetInnerStructMemberEnumInnerObjectTest,"System.PropertyPath.SetInnerStructMemberEnumInnerObjectTest",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::EngineFilter)bool FSetInnerStructMemberEnumInnerObjectTest::RunTest(const FString & Parameters)
```

AST · строки 667–691

```
669 Объявляет — bool GPassing = true;
672 Объявляет — FPropertyPathTestBed Test = {};
673 Объявляет — FPropertyPathTestBed CppTest = {};
674 Записывает в CppTest.Object->InnerObject->Struct.InnerStruct.EnumTwo значение Two
675 Вызывает CppTest.Object->InnerObject->SetStruct(CppTest.Object->InnerObject->Struct)
677 Вызывает PropertyPathHelpers::SetPropertyValue(Test.Object, FString("InnerObject.Struct.InnerStruct.EnumTwo"), Two)
678 Обновляет GPassing операцией &= с TestEqual(TEXT("Inner Object Inner Struct Member Enum Set"), Test.Object->InnerObject->Struct.InnerStruct.EnumTwo, Two)
679 Обновляет GPassing операцией &= с TestEqual(TEXT("Inner Object Inner Struct Member Enum Set Cpp Equivalent"), *Test.Object, *CppTest.Object)
680 Обновляет GPassing операцией &= с TestEqual(TEXT("Inner Object Inner Struct Setter Called"), Test.Object->InnerObject->IsSetterCalled(), true)
683 Обновляет GPassing операцией &= с TestEqual(TEXT("Inner Object Inner Struct Getter Called"), Test.Object->InnerObject->IsGetterCalled(), true)
685 Обновляет GPassing операцией &= с TestEqual(TEXT("Inner Struct Setter Called"), Test.Object->IsSetterCalled(), false)
686 Обновляет GPassing операцией &= с TestEqual(TEXT("Inner Struct Getter Called"), Test.Object->IsGetterCalled(), false)
687 Вызывает Test.Object->ResetGetterSetterFlags()
690 Возвращает GPassing
```

<a id="sym-1513018"></a>

## FGetPrimitivesTest::RunTest

Source/Runtime/PropertyPath/Private/Tests/PropertyPathHelpersTest.cpp, строка 694 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FGetPrimitivesTest,"System.PropertyPath.GetPrimitivesTest",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::EngineFilter)bool FGetPrimitivesTest::RunTest(const FString & Parameters)
```

AST · строки 694–738

```
696 Объявляет — bool GPassing = true;
699 Объявляет — FPropertyPathTestBed Test = {};
700 Объявляет — FPropertyPathTestBed CppTest = {};
701 Записывает в CppTest.ModifiedStruct.Bool значение CppTest.Object->Bool
703 Вызывает PropertyPathHelpers::GetPropertyValue(Test.Object, FString("Bool"), Test.ModifiedStruct.Bool)
704 Обновляет GPassing операцией &= с TestEqual(TEXT("Primitive Bool Get"), Test.DefaultStruct.Bool, Test.ModifiedStruct.Bool)
705 Обновляет GPassing операцией &= с TestEqual(TEXT("Primitive Bool Get Cpp Equivalent"), CppTest.ModifiedStruct, Test.ModifiedStruct)
706 Обновляет GPassing операцией &= с TestEqual(TEXT("Primitive Bool Setter Called"), Test.Object->IsSetterCalled(), false)
707 Обновляет GPassing операцией &= с TestEqual(TEXT("Primitive Bool Getter Called"), Test.Object->IsGetterCalled(), false)
708 Вызывает Test.Object->ResetGetterSetterFlags()
712 Объявляет — FPropertyPathTestBed Test = {};
713 Объявляет — FPropertyPathTestBed CppTest = {};
714 Записывает в CppTest.ModifiedStruct.Integer значение CppTest.Object->Integer
716 Вызывает PropertyPathHelpers::GetPropertyValue(Test.Object, FString("Integer"), Test.ModifiedStruct.Integer)
717 Обновляет GPassing операцией &= с TestEqual(TEXT("Primitive Integer Get"), Test.DefaultStruct.Integer, Test.ModifiedStruct.Integer)
718 Обновляет GPassing операцией &= с TestEqual(TEXT("Primitive Integer Get Cpp Equivalent"), CppTest.ModifiedStruct, Test.ModifiedStruct)
719 Обновляет GPassing операцией &= с TestEqual(TEXT("Primitive Integer Setter Called"), Test.Object->IsSetterCalled(), false)
720 Обновляет GPassing операцией &= с TestEqual(TEXT("Primitive Integer Getter Called"), Test.Object->IsGetterCalled(), false)
721 Вызывает Test.Object->ResetGetterSetterFlags()
725 Объявляет — FPropertyPathTestBed Test = {};
726 Объявляет — FPropertyPathTestBed CppTest = {};
727 Записывает в CppTest.ModifiedStruct.Float значение CppTest.Object->GetFloat()
729 Вызывает PropertyPathHelpers::GetPropertyValue(Test.Object, FString("Float"), Test.ModifiedStruct.Float)
730 Обновляет GPassing операцией &= с TestEqual(TEXT("Primitive Float Get"), Test.DefaultStruct.Float, Test.ModifiedStruct.Float)
731 Обновляет GPassing операцией &= с TestEqual(TEXT("Primitive Float Get Cpp Equivalent"), CppTest.ModifiedStruct, Test.ModifiedStruct)
732 Обновляет GPassing операцией &= с TestEqual(TEXT("Primitive Float Setter Called"), Test.Object->IsSetterCalled(), false)
733 Обновляет GPassing операцией &= с TestEqual(TEXT("Primitive Float Getter Called"), Test.Object->IsGetterCalled(), true)
734 Вызывает Test.Object->ResetGetterSetterFlags()
737 Возвращает GPassing
```

<a id="sym-1513019"></a>

## FGetStringTest::RunTest

Source/Runtime/PropertyPath/Private/Tests/PropertyPathHelpersTest.cpp, строка 742 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FGetStringTest,"System.PropertyPath.GetStringTest",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::EngineFilter)bool FGetStringTest::RunTest(const FString & Parameters)
```

AST · строки 742–760

```
744 Объявляет — bool GPassing = true;
747 Объявляет — FPropertyPathTestBed Test = {};
748 Объявляет — FPropertyPathTestBed CppTest = {};
749 Записывает в CppTest.ModifiedStruct.String значение CppTest.Object->String
751 Вызывает PropertyPathHelpers::GetPropertyValue(Test.Object, FString("String"), Test.ModifiedStruct.String)
752 Обновляет GPassing операцией &= с TestEqual(TEXT("String Get"), Test.DefaultStruct.String, Test.ModifiedStruct.String)
753 Обновляет GPassing операцией &= с TestEqual(TEXT("String Get Cpp Equivalent"), CppTest.ModifiedStruct, Test.ModifiedStruct)
754 Обновляет GPassing операцией &= с TestEqual(TEXT("String Setter Called"), Test.Object->IsSetterCalled(), false)
755 Обновляет GPassing операцией &= с TestEqual(TEXT("String Getter Called"), Test.Object->IsGetterCalled(), false)
756 Вызывает Test.Object->ResetGetterSetterFlags()
759 Возвращает GPassing
```

<a id="sym-1513020"></a>

## FGetEnumTest::RunTest

Source/Runtime/PropertyPath/Private/Tests/PropertyPathHelpersTest.cpp, строка 763 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FGetEnumTest,"System.PropertyPath.GetEnumTest",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::EngineFilter)bool FGetEnumTest::RunTest(const FString & Parameters)
```

AST · строки 763–781

```
765 Объявляет — bool GPassing = true;
768 Объявляет — FPropertyPathTestBed Test = {};
769 Объявляет — FPropertyPathTestBed CppTest = {};
770 Записывает в CppTest.ModifiedStruct.EnumTwo значение CppTest.Object->EnumTwo
772 Вызывает PropertyPathHelpers::GetPropertyValue(Test.Object, FString("EnumTwo"), Test.ModifiedStruct.EnumTwo)
773 Обновляет GPassing операцией &= с TestEqual(TEXT("Enum Get"), Test.DefaultStruct.EnumTwo, Test.ModifiedStruct.EnumTwo)
774 Обновляет GPassing операцией &= с TestEqual(TEXT("Enum Get Cpp Equivalent"), CppTest.ModifiedStruct, Test.ModifiedStruct)
775 Обновляет GPassing операцией &= с TestEqual(TEXT("Enum Setter Called"), Test.Object->IsSetterCalled(), false)
776 Обновляет GPassing операцией &= с TestEqual(TEXT("Enum Getter Called"), Test.Object->IsGetterCalled(), false)
777 Вызывает Test.Object->ResetGetterSetterFlags()
780 Возвращает GPassing
```

<a id="sym-1513021"></a>

## FGetStructTest::RunTest

Source/Runtime/PropertyPath/Private/Tests/PropertyPathHelpersTest.cpp, строка 784 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FGetStructTest,"System.PropertyPath.GetStructTest",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::EngineFilter)bool FGetStructTest::RunTest(const FString & Parameters)
```

AST · строки 784–828

```
786 Объявляет — bool GPassing = true;
789 Объявляет — FPropertyPathTestBed Test = {};
790 Объявляет — FPropertyPathTestBed CppTest = {};
791 Записывает в CppTest.ModifiedStruct значение CppTest.Object->GetStruct()
793 Вызывает PropertyPathHelpers::GetPropertyValue(Test.Object, FString("Struct"), Test.ModifiedStruct)
794 Обновляет GPassing операцией &= с TestEqual(TEXT("Struct Get"), Test.DefaultStruct, Test.ModifiedStruct)
795 Обновляет GPassing операцией &= с TestEqual(TEXT("Struct Get Cpp Equivalent"), CppTest.ModifiedStruct, Test.ModifiedStruct)
796 Обновляет GPassing операцией &= с TestEqual(TEXT("Struct Setter Called"), Test.Object->IsSetterCalled(), false)
797 Обновляет GPassing операцией &= с TestEqual(TEXT("Struct Getter Called"), Test.Object->IsGetterCalled(), true)
798 Вызывает Test.Object->ResetGetterSetterFlags()
802 Объявляет — FPropertyPathTestBed Test = {};
803 Объявляет — FPropertyPathTestBed CppTest = {};
804 Записывает в CppTest.ModifiedStruct значение CppTest.Object->GetStructRef()
806 Вызывает PropertyPathHelpers::GetPropertyValue(Test.Object, FString("StructRef"), Test.ModifiedStruct)
807 Обновляет GPassing операцией &= с TestEqual(TEXT("Struct Ref Get"), Test.DefaultStruct, Test.ModifiedStruct)
808 Обновляет GPassing операцией &= с TestEqual(TEXT("Struct Ref Get Cpp Equivalent"), CppTest.ModifiedStruct, Test.ModifiedStruct)
809 Обновляет GPassing операцией &= с TestEqual(TEXT("Struct Setter Called"), Test.Object->IsSetterCalled(), false)
810 Обновляет GPassing операцией &= с TestEqual(TEXT("Struct Getter Called"), Test.Object->IsGetterCalled(), true)
811 Вызывает Test.Object->ResetGetterSetterFlags()
815 Объявляет — FPropertyPathTestBed Test = {};
816 Объявляет — FPropertyPathTestBed CppTest = {};
817 Записывает в CppTest.ModifiedStruct значение CppTest.Object->GetStructConstRef()
819 Вызывает PropertyPathHelpers::GetPropertyValue(Test.Object, FString("StructConstRef"), Test.ModifiedStruct)
820 Обновляет GPassing операцией &= с TestEqual(TEXT("Struct Const Ref Get"), Test.DefaultStruct, Test.ModifiedStruct)
821 Обновляет GPassing операцией &= с TestEqual(TEXT("Struct Const Ref Get Cpp Equivalent"), CppTest.ModifiedStruct, Test.ModifiedStruct)
822 Обновляет GPassing операцией &= с TestEqual(TEXT("Struct Setter Called"), Test.Object->IsSetterCalled(), false)
823 Обновляет GPassing операцией &= с TestEqual(TEXT("Struct Getter Called"), Test.Object->IsGetterCalled(), true)
824 Вызывает Test.Object->ResetGetterSetterFlags()
827 Возвращает GPassing
```

<a id="sym-1513022"></a>

## FGetInnerObjectTest::RunTest

Source/Runtime/PropertyPath/Private/Tests/PropertyPathHelpersTest.cpp, строка 831 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FGetInnerObjectTest,"System.PropertyPath.GetInnerObjectTest",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::EngineFilter)bool FGetInnerObjectTest::RunTest(const FString & Parameters)
```

AST · строки 831–849

```
833 Объявляет — bool GPassing = true;
836 Объявляет — FPropertyPathTestBed Test = {};
837 Объявляет — FPropertyPathTestBed CppTest = {};
838 Записывает в CppTest.ModifiedObject значение CppTest.Object->InnerObject
840 Вызывает PropertyPathHelpers::GetPropertyValue(Test.Object, FString("InnerObject"), Test.ModifiedObject)
841 Обновляет GPassing операцией &= с TestEqual(TEXT("Inner Object Get"), Test.Object->InnerObject, Test.ModifiedObject)
842 Обновляет GPassing операцией &= с TestEqual(TEXT("Inner Object Get Cpp Equivalent"), *CppTest.ModifiedObject, *Test.ModifiedObject)
843 Обновляет GPassing операцией &= с TestEqual(TEXT("Inner Object Setter Called"), Test.Object->IsSetterCalled(), false)
844 Обновляет GPassing операцией &= с TestEqual(TEXT("Inner Object Getter Called"), Test.Object->IsGetterCalled(), false)
845 Вызывает Test.Object->ResetGetterSetterFlags()
848 Возвращает GPassing
```

<a id="sym-1513023"></a>

## FGetStructMemberTest::RunTest

Source/Runtime/PropertyPath/Private/Tests/PropertyPathHelpersTest.cpp, строка 852 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FGetStructMemberTest,"System.PropertyPath.GetStructMemberTest",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::EngineFilter)bool FGetStructMemberTest::RunTest(const FString & Parameters)
```

AST · строки 852–899

```
854 Объявляет — bool GPassing = true;
857 Объявляет — FPropertyPathTestBed Test = {};
858 Объявляет — FPropertyPathTestBed CppTest = {};
859 Записывает в CppTest.ModifiedStruct.Float значение CppTest.Object->GetStruct().Float
861 Вызывает PropertyPathHelpers::GetPropertyValue(Test.Object, FString("Struct.Float"), Test.ModifiedStruct.Float)
862 Обновляет GPassing операцией &= с TestEqual(TEXT("Struct Member Get"), Test.DefaultStruct.Float, Test.ModifiedStruct.Float)
863 Обновляет GPassing операцией &= с TestEqual(TEXT("Struct Member Get Cpp Equivalent"), CppTest.ModifiedStruct, Test.ModifiedStruct)
864 Обновляет GPassing операцией &= с TestEqual(TEXT("Struct Setter Called"), Test.Object->IsSetterCalled(), false)
865 Обновляет GPassing операцией &= с TestEqual(TEXT("Struct Getter Called"), Test.Object->IsGetterCalled(), true)
867 Вызывает Test.Object->ResetGetterSetterFlags()
871 Объявляет — FPropertyPathTestBed Test = {};
872 Объявляет — FPropertyPathTestBed CppTest = {};
873 Записывает в CppTest.ModifiedStruct.Float значение CppTest.Object->GetStructRef().Float
875 Вызывает PropertyPathHelpers::GetPropertyValue(Test.Object, FString("StructRef.Float"), Test.ModifiedStruct.Float)
876 Обновляет GPassing операцией &= с TestEqual(TEXT("Struct Ref Member Get"), Test.DefaultStruct.Float, Test.ModifiedStruct.Float)
877 Обновляет GPassing операцией &= с TestEqual(TEXT("Struct Ref Member Get Cpp Equivalent"), CppTest.ModifiedStruct, Test.ModifiedStruct)
878 Обновляет GPassing операцией &= с TestEqual(TEXT("Struct Setter Called"), Test.Object->IsSetterCalled(), false)
879 Обновляет GPassing операцией &= с TestEqual(TEXT("Struct Getter Called"), Test.Object->IsGetterCalled(), true)
881 Вызывает Test.Object->ResetGetterSetterFlags()
885 Объявляет — FPropertyPathTestBed Test = {};
886 Объявляет — FPropertyPathTestBed CppTest = {};
887 Записывает в CppTest.ModifiedStruct.Float значение CppTest.Object->GetStructConstRef().Float
889 Вызывает PropertyPathHelpers::GetPropertyValue(Test.Object, FString("StructConstRef.Float"), Test.ModifiedStruct.Float)
890 Обновляет GPassing операцией &= с TestEqual(TEXT("Struct Const Ref Member Get"), Test.DefaultStruct.Float, Test.ModifiedStruct.Float)
891 Обновляет GPassing операцией &= с TestEqual(TEXT("Struct Const Ref Member Get Cpp Equivalent"), CppTest.ModifiedStruct, Test.ModifiedStruct)
892 Обновляет GPassing операцией &= с TestEqual(TEXT("Struct Setter Called"), Test.Object->IsSetterCalled(), false)
893 Обновляет GPassing операцией &= с TestEqual(TEXT("Struct Getter Called"), Test.Object->IsGetterCalled(), true)
895 Вызывает Test.Object->ResetGetterSetterFlags()
898 Возвращает GPassing
```

<a id="sym-1513024"></a>

## FGetStructInnerObjectMemberTest::RunTest

Source/Runtime/PropertyPath/Private/Tests/PropertyPathHelpersTest.cpp, строка 902 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FGetStructInnerObjectMemberTest,"System.PropertyPath.GetStructInnerObjectMemberTest",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::EngineFilter)bool FGetStructInnerObjectMemberTest::RunTest(const FString & Parameters)
```

AST · строки 902–949

```
904 Объявляет — bool GPassing = true;
907 Объявляет — FPropertyPathTestBed Test = {};
908 Объявляет — FPropertyPathTestBed CppTest = {};
909 Записывает в CppTest.ModifiedObject значение CppTest.Object->GetStruct().InnerObject
911 Вызывает PropertyPathHelpers::GetPropertyValue(Test.Object, FString("Struct.InnerObject"), Test.ModifiedObject)
912 Обновляет GPassing операцией &= с TestEqual(TEXT("Struct Member Get"), *Test.ModifiedObject, *Test.Object->Struct.InnerObject)
913 Обновляет GPassing операцией &= с TestEqual(TEXT("Struct Member Get Cpp Equivalent"), *CppTest.ModifiedObject, *Test.ModifiedObject)
914 Обновляет GPassing операцией &= с TestEqual(TEXT("Struct Setter Called"), Test.Object->IsSetterCalled(), false)
915 Обновляет GPassing операцией &= с TestEqual(TEXT("Struct Getter Called"), Test.Object->IsGetterCalled(), true)
917 Вызывает Test.Object->ResetGetterSetterFlags()
921 Объявляет — FPropertyPathTestBed Test = {};
922 Объявляет — FPropertyPathTestBed CppTest = {};
923 Записывает в CppTest.ModifiedObject значение CppTest.Object->GetStructRef().InnerObject
925 Вызывает PropertyPathHelpers::GetPropertyValue(Test.Object, FString("StructRef.InnerObject"), Test.ModifiedObject)
926 Обновляет GPassing операцией &= с TestEqual(TEXT("Struct Ref Member Get"), *Test.ModifiedObject, *Test.Object->StructRef.InnerObject)
927 Обновляет GPassing операцией &= с TestEqual(TEXT("Struct Ref Member Get Cpp Equivalent"), *CppTest.ModifiedObject, *Test.ModifiedObject)
928 Обновляет GPassing операцией &= с TestEqual(TEXT("Struct Setter Called"), Test.Object->IsSetterCalled(), false)
929 Обновляет GPassing операцией &= с TestEqual(TEXT("Struct Getter Called"), Test.Object->IsGetterCalled(), true)
931 Вызывает Test.Object->ResetGetterSetterFlags()
935 Объявляет — FPropertyPathTestBed Test = {};
936 Объявляет — FPropertyPathTestBed CppTest = {};
937 Записывает в CppTest.ModifiedObject значение CppTest.Object->GetStructConstRef().InnerObject
939 Вызывает PropertyPathHelpers::GetPropertyValue(Test.Object, FString("StructConstRef.InnerObject"), Test.ModifiedObject)
940 Обновляет GPassing операцией &= с TestEqual(TEXT("Struct Const Ref Member Get"), *Test.ModifiedObject, *Test.Object->StructConstRef.InnerObject)
941 Обновляет GPassing операцией &= с TestEqual(TEXT("Struct Const Ref Member Get Cpp Equivalent"), *CppTest.ModifiedObject, *Test.ModifiedObject)
942 Обновляет GPassing операцией &= с TestEqual(TEXT("Struct Setter Called"), Test.Object->IsSetterCalled(), false)
943 Обновляет GPassing операцией &= с TestEqual(TEXT("Struct Getter Called"), Test.Object->IsGetterCalled(), true)
945 Вызывает Test.Object->ResetGetterSetterFlags()
948 Возвращает GPassing
```

<a id="sym-1513025"></a>

## FGetInnerStructMemberTest::RunTest

Source/Runtime/PropertyPath/Private/Tests/PropertyPathHelpersTest.cpp, строка 952 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FGetInnerStructMemberTest,"System.PropertyPath.GetInnerStructMemberTest",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::EngineFilter)bool FGetInnerStructMemberTest::RunTest(const FString & Parameters)
```

AST · строки 952–971

```
954 Объявляет — bool GPassing = true;
957 Объявляет — FPropertyPathTestBed Test = {};
958 Объявляет — FPropertyPathTestBed CppTest = {};
959 Записывает в CppTest.ModifiedStruct.Float значение CppTest.Object->GetStruct().InnerStruct.Float
961 Вызывает PropertyPathHelpers::GetPropertyValue(Test.Object, FString("Struct.InnerStruct.Float"), Test.ModifiedStruct.Float)
962 Обновляет GPassing операцией &= с TestEqual(TEXT("Inner Struct Member Get"), Test.DefaultStruct.InnerStruct.Float, Test.ModifiedStruct.Float)
963 Обновляет GPassing операцией &= с TestEqual(TEXT("Inner Struct Member Get Cpp Equivalent"), CppTest.ModifiedStruct, Test.ModifiedStruct)
964 Обновляет GPassing операцией &= с TestEqual(TEXT("Inner Struct Setter Called"), Test.Object->IsSetterCalled(), false)
965 Обновляет GPassing операцией &= с TestEqual(TEXT("Inner Struct Getter Called"), Test.Object->IsGetterCalled(), true)
967 Вызывает Test.Object->ResetGetterSetterFlags()
970 Возвращает GPassing
```

<a id="sym-1513026"></a>

## FGetPrimitivesInnerObjectTest::RunTest

Source/Runtime/PropertyPath/Private/Tests/PropertyPathHelpersTest.cpp, строка 974 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FGetPrimitivesInnerObjectTest,"System.PropertyPath.GetPrimitivesInnerObjectTest",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::EngineFilter)bool FGetPrimitivesInnerObjectTest::RunTest(const FString & Parameters)
```

AST · строки 974–1027

```
976 Объявляет — bool GPassing = true;
979 Объявляет — FPropertyPathTestBed Test = {};
980 Объявляет — FPropertyPathTestBed CppTest = {};
981 Записывает в CppTest.ModifiedStruct.Bool значение CppTest.Object->InnerObject->Bool
983 Вызывает PropertyPathHelpers::GetPropertyValue(Test.Object, FString("InnerObject.Bool"), Test.ModifiedStruct.Bool)
984 Обновляет GPassing операцией &= с TestEqual(TEXT("Primitive Inner Object Bool Get"), Test.DefaultStruct.Bool, Test.ModifiedStruct.Bool)
985 Обновляет GPassing операцией &= с TestEqual(TEXT("Primitive Inner Object Bool Get Cpp Equivalent"), CppTest.ModifiedStruct, Test.ModifiedStruct)
986 Обновляет GPassing операцией &= с TestEqual(TEXT("Primitive Inner Object Bool Setter Called"), Test.Object->InnerObject->IsSetterCalled(), false)
987 Обновляет GPassing операцией &= с TestEqual(TEXT("Primitive Inner Object Bool Getter Called"), Test.Object->InnerObject->IsGetterCalled(), false)
988 Обновляет GPassing операцией &= с TestEqual(TEXT("Primitive Bool Setter Called"), Test.Object->IsSetterCalled(), false)
989 Обновляет GPassing операцией &= с TestEqual(TEXT("Primitive Bool Getter Called"), Test.Object->IsGetterCalled(), false)
990 Вызывает Test.Object->InnerObject->ResetGetterSetterFlags()
991 Вызывает Test.Object->ResetGetterSetterFlags()
995 Объявляет — FPropertyPathTestBed Test = {};
996 Объявляет — FPropertyPathTestBed CppTest = {};
997 Записывает в CppTest.ModifiedStruct.Integer значение CppTest.Object->InnerObject->Integer
999 Вызывает PropertyPathHelpers::GetPropertyValue(Test.Object, FString("InnerObject.Integer"), Test.ModifiedStruct.Integer)
1000 Обновляет GPassing операцией &= с TestEqual(TEXT("Primitive Inner Object Integer Get"), Test.DefaultStruct.Integer, Test.ModifiedStruct.Integer)
1001 Обновляет GPassing операцией &= с TestEqual(TEXT("Primitive Inner Object Integer Get Cpp Equivalent"), CppTest.ModifiedStruct, Test.ModifiedStruct)
1002 Обновляет GPassing операцией &= с TestEqual(TEXT("Primitive Inner Object Integer Setter Called"), Test.Object->InnerObject->IsSetterCalled(), false)
1003 Обновляет GPassing операцией &= с TestEqual(TEXT("Primitive Inner Object Integer Getter Called"), Test.Object->InnerObject->IsGetterCalled(), false)
1004 Обновляет GPassing операцией &= с TestEqual(TEXT("Primitive Bool Setter Called"), Test.Object->IsSetterCalled(), false)
1005 Обновляет GPassing операцией &= с TestEqual(TEXT("Primitive Bool Getter Called"), Test.Object->IsGetterCalled(), false)
1006 Вызывает Test.Object->InnerObject->ResetGetterSetterFlags()
1007 Вызывает Test.Object->ResetGetterSetterFlags()
1011 Объявляет — FPropertyPathTestBed Test = {};
1012 Объявляет — FPropertyPathTestBed CppTest = {};
1013 Записывает в CppTest.ModifiedStruct.Float значение CppTest.Object->InnerObject->GetFloat()
1015 Вызывает PropertyPathHelpers::GetPropertyValue(Test.Object, FString("InnerObject.Float"), Test.ModifiedStruct.Float)
1016 Обновляет GPassing операцией &= с TestEqual(TEXT("Primitive Inner Object Float Get"), Test.DefaultStruct.Float, Test.ModifiedStruct.Float)
1017 Обновляет GPassing операцией &= с TestEqual(TEXT("Primitive Inner Object Float Get Cpp Equivalent"), CppTest.ModifiedStruct, Test.ModifiedStruct)
1018 Обновляет GPassing операцией &= с TestEqual(TEXT("Primitive Inner Object Float Setter Called"), Test.Object->InnerObject->IsSetterCalled(), false)
1019 Обновляет GPassing операцией &= с TestEqual(TEXT("Primitive Inner Object Float Getter Called"), Test.Object->InnerObject->IsGetterCalled(), true)
1020 Обновляет GPassing операцией &= с TestEqual(TEXT("Primitive Float Setter Called"), Test.Object->IsSetterCalled(), false)
1021 Обновляет GPassing операцией &= с TestEqual(TEXT("Primitive Float Getter Called"), Test.Object->IsGetterCalled(), false)
1022 Вызывает Test.Object->InnerObject->ResetGetterSetterFlags()
1023 Вызывает Test.Object->ResetGetterSetterFlags()
1026 Возвращает GPassing
```

<a id="sym-1513027"></a>

## FGetStringInnerObjectTest::RunTest

Source/Runtime/PropertyPath/Private/Tests/PropertyPathHelpersTest.cpp, строка 1030 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FGetStringInnerObjectTest,"System.PropertyPath.GetStringInnerObjectTest",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::EngineFilter)bool FGetStringInnerObjectTest::RunTest(const FString & Parameters)
```

AST · строки 1030–1051

```
1032 Объявляет — bool GPassing = true;
1035 Объявляет — FPropertyPathTestBed Test = {};
1036 Объявляет — FPropertyPathTestBed CppTest = {};
1037 Записывает в CppTest.ModifiedStruct.String значение CppTest.Object->InnerObject->String
1039 Вызывает PropertyPathHelpers::GetPropertyValue(Test.Object, FString("InnerObject.String"), Test.ModifiedStruct.String)
1040 Обновляет GPassing операцией &= с TestEqual(TEXT("Inner Object String Get"), Test.DefaultStruct.String, Test.ModifiedStruct.String)
1041 Обновляет GPassing операцией &= с TestEqual(TEXT("Inner Object String Get Cpp Equivalent"), CppTest.ModifiedStruct, Test.ModifiedStruct)
1042 Обновляет GPassing операцией &= с TestEqual(TEXT("Inner Object String Setter Called"), Test.Object->InnerObject->IsSetterCalled(), false)
1043 Обновляет GPassing операцией &= с TestEqual(TEXT("Inner Object String Getter Called"), Test.Object->InnerObject->IsGetterCalled(), false)
1044 Обновляет GPassing операцией &= с TestEqual(TEXT("String Setter Called"), Test.Object->IsSetterCalled(), false)
1045 Обновляет GPassing операцией &= с TestEqual(TEXT("String Getter Called"), Test.Object->IsGetterCalled(), false)
1046 Вызывает Test.Object->InnerObject->ResetGetterSetterFlags()
1047 Вызывает Test.Object->ResetGetterSetterFlags()
1050 Возвращает GPassing
```

<a id="sym-1513028"></a>

## FGetStructInnerObjectTest::RunTest

Source/Runtime/PropertyPath/Private/Tests/PropertyPathHelpersTest.cpp, строка 1054 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FGetStructInnerObjectTest,"System.PropertyPath.GetStructInnerObjectTest",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::EngineFilter)bool FGetStructInnerObjectTest::RunTest(const FString & Parameters)
```

AST · строки 1054–1074

```
1056 Объявляет — bool GPassing = true;
1059 Объявляет — FPropertyPathTestBed Test = {};
1060 Объявляет — FPropertyPathTestBed CppTest = {};
1061 Записывает в CppTest.ModifiedStruct значение CppTest.Object->InnerObject->GetStruct()
1063 Вызывает PropertyPathHelpers::GetPropertyValue(Test.Object, FString("InnerObject.Struct"), Test.ModifiedStruct)
1064 Обновляет GPassing операцией &= с TestEqual(TEXT("Inner Object Struct Get"), Test.DefaultStruct, Test.ModifiedStruct)
1065 Обновляет GPassing операцией &= с TestEqual(TEXT("Inner Object Struct Get Cpp Equivalent"), CppTest.ModifiedStruct, Test.ModifiedStruct)
1066 Обновляет GPassing операцией &= с TestEqual(TEXT("Inner Object Struct Setter Called"), Test.Object->InnerObject->IsSetterCalled(), false)
1067 Обновляет GPassing операцией &= с TestEqual(TEXT("Inner Object Struct Getter Called"), Test.Object->InnerObject->IsGetterCalled(), true)
1068 Обновляет GPassing операцией &= с TestEqual(TEXT("Struct Setter Called"), Test.Object->IsSetterCalled(), false)
1069 Обновляет GPassing операцией &= с TestEqual(TEXT("Struct Getter Called"), Test.Object->IsGetterCalled(), false)
1070 Вызывает Test.Object->InnerObject->ResetGetterSetterFlags()
1071 Вызывает Test.Object->ResetGetterSetterFlags()
1073 Возвращает GPassing
```

<a id="sym-1513029"></a>

## FGetStructMemberInnerObjectTest::RunTest

Source/Runtime/PropertyPath/Private/Tests/PropertyPathHelpersTest.cpp, строка 1077 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FGetStructMemberInnerObjectTest,"System.PropertyPath.GetStructMemberInnerObjectTest",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::EngineFilter)bool FGetStructMemberInnerObjectTest::RunTest(const FString & Parameters)
```

AST · строки 1077–1097

```
1079 Объявляет — bool GPassing = true;
1082 Объявляет — FPropertyPathTestBed Test = {};
1083 Объявляет — FPropertyPathTestBed CppTest = {};
1084 Записывает в CppTest.ModifiedStruct.Float значение CppTest.Object->InnerObject->GetStruct().Float
1086 Вызывает PropertyPathHelpers::GetPropertyValue(Test.Object, FString("InnerObject.Struct.Float"), Test.ModifiedStruct.Float)
1087 Обновляет GPassing операцией &= с TestEqual(TEXT("Inner Object Struct Member Get"), Test.DefaultStruct.Float, Test.ModifiedStruct.Float)
1088 Обновляет GPassing операцией &= с TestEqual(TEXT("Inner Object Struct Member Get Cpp Equivalent"), CppTest.ModifiedStruct, Test.ModifiedStruct)
1089 Обновляет GPassing операцией &= с TestEqual(TEXT("Inner Object Struct Setter Called"), Test.Object->InnerObject->IsSetterCalled(), false)
1090 Обновляет GPassing операцией &= с TestEqual(TEXT("Inner Object Struct Getter Called"), Test.Object->InnerObject->IsGetterCalled(), true)
1091 Обновляет GPassing операцией &= с TestEqual(TEXT("Struct Setter Called"), Test.Object->IsSetterCalled(), false)
1092 Обновляет GPassing операцией &= с TestEqual(TEXT("Struct Getter Called"), Test.Object->IsGetterCalled(), false)
1093 Вызывает Test.Object->ResetGetterSetterFlags()
1096 Возвращает GPassing
```

<a id="sym-1513030"></a>

## FGetInnerStructMemberInnerObjectTest::RunTest

Source/Runtime/PropertyPath/Private/Tests/PropertyPathHelpersTest.cpp, строка 1100 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FGetInnerStructMemberInnerObjectTest,"System.PropertyPath.GetInnerStructMemberInnerObjectTest",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::EngineFilter)bool FGetInnerStructMemberInnerObjectTest::RunTest(const FString & Parameters)
```

AST · строки 1100–1120

```
1102 Объявляет — bool GPassing = true;
1105 Объявляет — FPropertyPathTestBed Test = {};
1106 Объявляет — FPropertyPathTestBed CppTest = {};
1107 Записывает в CppTest.ModifiedStruct.Float значение CppTest.Object->InnerObject->GetStruct().InnerStruct.Float
1109 Вызывает PropertyPathHelpers::GetPropertyValue(Test.Object, FString("InnerObject.Struct.InnerStruct.Float"), Test.ModifiedStruct.Float)
1110 Обновляет GPassing операцией &= с TestEqual(TEXT("Inner Object Inner Struct Member Get"), Test.DefaultStruct.InnerStruct.Float, Test.ModifiedStruct.Float)
1111 Обновляет GPassing операцией &= с TestEqual(TEXT("Inner Object Inner Struct Member Get Cpp Equivalent"), CppTest.ModifiedStruct, Test.ModifiedStruct)
1112 Обновляет GPassing операцией &= с TestEqual(TEXT("Inner Object Inner Struct Setter Called"), Test.Object->InnerObject->IsSetterCalled(), false)
1113 Обновляет GPassing операцией &= с TestEqual(TEXT("Inner Object Inner Struct Getter Called"), Test.Object->InnerObject->IsGetterCalled(), true)
1114 Обновляет GPassing операцией &= с TestEqual(TEXT("Inner Struct Setter Called"), Test.Object->IsSetterCalled(), false)
1115 Обновляет GPassing операцией &= с TestEqual(TEXT("Inner Struct Getter Called"), Test.Object->IsGetterCalled(), false)
1116 Вызывает Test.Object->ResetGetterSetterFlags()
1119 Возвращает GPassing
```

<a id="sym-1513031"></a>

## FGetInnerStructMemberEnumInnerObjectTest::RunTest

Source/Runtime/PropertyPath/Private/Tests/PropertyPathHelpersTest.cpp, строка 1123 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FGetInnerStructMemberEnumInnerObjectTest,"System.PropertyPath.GetInnerStructMemberEnumInnerObjectTest",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::EngineFilter)bool FGetInnerStructMemberEnumInnerObjectTest::RunTest(const FString & Parameters)
```

AST · строки 1123–1142

```
1125 Объявляет — bool GPassing = true;
1128 Объявляет — FPropertyPathTestBed Test = {};
1129 Объявляет — FPropertyPathTestBed CppTest = {};
1130 Записывает в CppTest.ModifiedStruct.EnumTwo значение CppTest.Object->InnerObject->GetStruct().InnerStruct.EnumTwo
1131 Вызывает PropertyPathHelpers::GetPropertyValue(Test.Object, FString("InnerObject.Struct.InnerStruct.EnumTwo"), Test.ModifiedStruct.EnumTwo)
1132 Обновляет GPassing операцией &= с TestEqual(TEXT("Inner Object Inner Struct Member Enum Get"), Test.DefaultStruct.InnerStruct.EnumTwo, Test.ModifiedStruct.EnumTwo)
1133 Обновляет GPassing операцией &= с TestEqual(TEXT("Inner Object Inner Struct Member Enum Get Cpp Equivalent"), CppTest.ModifiedStruct, Test.ModifiedStruct)
1134 Обновляет GPassing операцией &= с TestEqual(TEXT("Inner Object Inner Struct Setter Called"), Test.Object->InnerObject->IsSetterCalled(), false)
1135 Обновляет GPassing операцией &= с TestEqual(TEXT("Inner Object Inner Struct Getter Called"), Test.Object->InnerObject->IsGetterCalled(), true)
1136 Обновляет GPassing операцией &= с TestEqual(TEXT("Inner Struct Setter Called"), Test.Object->IsSetterCalled(), false)
1137 Обновляет GPassing операцией &= с TestEqual(TEXT("Inner Struct Getter Called"), Test.Object->IsGetterCalled(), false)
1138 Вызывает Test.Object->ResetGetterSetterFlags()
1141 Возвращает GPassing
```

<a id="sym-1513032"></a>

## FPropertyPathTestBaseStruct::~FPropertyPathTestBaseStruct

Source/Runtime/PropertyPath/Private/Tests/PropertyPathHelpersTest.h, строка 28 · prototype

```
FPropertyPathTestBaseStruct::~FPropertyPathTestBaseStruct()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1513033"></a>

## FPropertyPathTestInnerStruct::~FPropertyPathTestInnerStruct

Source/Runtime/PropertyPath/Private/Tests/PropertyPathHelpersTest.h, строка 36 · function

```
FPropertyPathTestInnerStruct::~FPropertyPathTestInnerStruct()
```

AST · строки 36–46

```
38 Записывает в Float значение -1.5f
39 Записывает в Bool значение true
40 Записывает в EnumOne значение Four
41 Записывает в EnumTwo значение Four
42 Записывает в EnumThree значение Four
43 Записывает в EnumFour значение Four
44 Записывает в Integer значение -1
45 Записывает в String значение "Destructed"
```

<a id="sym-1513034"></a>

## FPropertyPathTestInnerStruct::operator ==

Source/Runtime/PropertyPath/Private/Tests/PropertyPathHelpersTest.h, строка 72 · function

```
bool FPropertyPathTestInnerStruct::operator ==(const FPropertyPathTestInnerStruct & Other) const
```

AST · строки 72–82

```
74 Возвращает Bool == Other.Bool && Integer == Other.Integer && EnumOne == Other.EnumOne && EnumTwo == Other.EnumTwo && EnumThree == Other.EnumThree && EnumFour == Other.EnumFour && String == Other.String && Float == Other.Float
```

<a id="sym-1513035"></a>

## FPropertyPathTestInnerStruct::operator !=

Source/Runtime/PropertyPath/Private/Tests/PropertyPathHelpersTest.h, строка 84 · function

```
bool FPropertyPathTestInnerStruct::operator !=(const FPropertyPathTestInnerStruct & Other) const
```

AST · строки 84–87

```
86 Возвращает !(*this == Other)
```

<a id="sym-1513036"></a>

## FPropertyPathTestStruct::~FPropertyPathTestStruct

Source/Runtime/PropertyPath/Private/Tests/PropertyPathHelpersTest.h, строка 95 · function

```
FPropertyPathTestStruct::~FPropertyPathTestStruct()
```

AST · строки 95–105

```
97 Записывает в Float значение -1.5f
98 Записывает в Bool значение true
99 Записывает в EnumOne значение Two
100 Записывает в EnumTwo значение Two
101 Записывает в EnumThree значение Two
102 Записывает в EnumFour значение Two
103 Записывает в Integer значение -1
104 Записывает в String значение "Destructed"
```

<a id="sym-1513037"></a>

## FPropertyPathTestStruct::operator ==

Source/Runtime/PropertyPath/Private/Tests/PropertyPathHelpersTest.h, строка 137 · function

```
bool FPropertyPathTestStruct::operator ==(const FPropertyPathTestStruct & Other) const
```

AST · строки 137–148

```
139 Возвращает Bool == Other.Bool && Integer == Other.Integer && EnumOne == Other.EnumOne && EnumTwo == Other.EnumTwo && EnumThree == Other.EnumThree && EnumFour == Other.EnumFour && String == Other.String && Float == Other.Float && InnerStruct == Other.InnerStruct
```

<a id="sym-1513038"></a>

## FPropertyPathTestStruct::operator !=

Source/Runtime/PropertyPath/Private/Tests/PropertyPathHelpersTest.h, строка 150 · function

```
bool FPropertyPathTestStruct::operator !=(const FPropertyPathTestStruct & Other) const
```

AST · строки 150–153

```
152 Возвращает !(*this == Other)
```

<a id="sym-1513039"></a>

## UPropertyPathTestObject::~UPropertyPathTestObject

Source/Runtime/PropertyPath/Private/Tests/PropertyPathHelpersTest.h, строка 163 · function

```
UPropertyPathTestObject::~UPropertyPathTestObject()
```

AST · строки 163–173

```
165 Записывает в Float значение -1.5f
166 Записывает в Bool значение true
167 Записывает в EnumOne значение Two
168 Записывает в EnumTwo значение Two
169 Записывает в EnumThree значение Two
170 Записывает в EnumFour значение Two
171 Записывает в Integer значение -1
172 Записывает в String значение "Destructed"
```

<a id="sym-1513040"></a>

## UPropertyPathTestObject::SetFloat

Source/Runtime/PropertyPath/Private/Tests/PropertyPathHelpersTest.h, строка 214 · function

```
void UPropertyPathTestObject::SetFloat(float InFloat)
```

AST · строки 214–218

```
216 Записывает в bSetterCalled значение true
217 Записывает в Float значение InFloat
```

<a id="sym-1513041"></a>

## UPropertyPathTestObject::GetFloat

Source/Runtime/PropertyPath/Private/Tests/PropertyPathHelpersTest.h, строка 221 · function

```
float UPropertyPathTestObject::GetFloat() const
```

AST · строки 221–225

```
223 Записывает в bGetterCalled значение true
224 Возвращает Float
```

<a id="sym-1513042"></a>

## UPropertyPathTestObject::SetStruct

Source/Runtime/PropertyPath/Private/Tests/PropertyPathHelpersTest.h, строка 228 · function

```
void UPropertyPathTestObject::SetStruct(FPropertyPathTestStruct InStruct)
```

AST · строки 228–232

```
230 Записывает в bSetterCalled значение true
231 Записывает в Struct значение InStruct
```

<a id="sym-1513043"></a>

## UPropertyPathTestObject::GetStruct

Source/Runtime/PropertyPath/Private/Tests/PropertyPathHelpersTest.h, строка 235 · function

```
FPropertyPathTestStruct UPropertyPathTestObject::GetStruct() const
```

AST · строки 235–239

```
237 Записывает в bGetterCalled значение true
238 Возвращает Struct
```

<a id="sym-1513044"></a>

## UPropertyPathTestObject::SetStructRef

Source/Runtime/PropertyPath/Private/Tests/PropertyPathHelpersTest.h, строка 242 · function

```
void UPropertyPathTestObject::SetStructRef(FPropertyPathTestStruct InStruct)
```

AST · строки 242–246

```
244 Записывает в bSetterCalled значение true
245 Записывает в StructRef значение InStruct
```

<a id="sym-1513045"></a>

## UPropertyPathTestObject::GetStructRef

Source/Runtime/PropertyPath/Private/Tests/PropertyPathHelpersTest.h, строка 249 · function

```
FPropertyPathTestStruct & UPropertyPathTestObject::GetStructRef() const
```

Границы Ctags · строки 249–253

```
251 Записывает в bGetterCalled значение true
252 Возвращает StructRef
```

<a id="sym-1513046"></a>

## UPropertyPathTestObject::SetStructConstRef

Source/Runtime/PropertyPath/Private/Tests/PropertyPathHelpersTest.h, строка 256 · function

```
void UPropertyPathTestObject::SetStructConstRef(FPropertyPathTestStruct InStruct)
```

AST · строки 256–260

```
258 Записывает в bSetterCalled значение true
259 Записывает в StructConstRef значение InStruct
```

<a id="sym-1513047"></a>

## UPropertyPathTestObject::GetStructConstRef

Source/Runtime/PropertyPath/Private/Tests/PropertyPathHelpersTest.h, строка 263 · function

```
const FPropertyPathTestStruct & UPropertyPathTestObject::GetStructConstRef() const
```

Границы Ctags · строки 263–267

```
265 Записывает в bGetterCalled значение true
266 Возвращает StructConstRef
```

<a id="sym-1513048"></a>

## UPropertyPathTestObject::operator ==

Source/Runtime/PropertyPath/Private/Tests/PropertyPathHelpersTest.h, строка 271 · function

```
bool UPropertyPathTestObject::operator ==(const UPropertyPathTestObject & Other) const
```

AST · строки 271–287

```
273 Возвращает Bool == Other.Bool && Integer == Other.Integer && EnumOne == Other.EnumOne && EnumTwo == Other.EnumTwo && EnumThree == Other.EnumThree && EnumFour == Other.EnumFour && String == Other.String && Float == Other.Float && Struct == Other.Struct && StructRef == Other.StructRef && StructConstRef == Other.StructConstRef && bSetterCalled == Other.bSetterCalled && bGetterCalled == Other.bGetterCalled && InnerObject ? (*InnerObject == *Other.InnerObject) : true
```

<a id="sym-1513049"></a>

## UPropertyPathTestObject::operator !=

Source/Runtime/PropertyPath/Private/Tests/PropertyPathHelpersTest.h, строка 289 · function

```
bool UPropertyPathTestObject::operator !=(const UPropertyPathTestObject & Other) const
```

AST · строки 289–292

```
291 Возвращает !(*this == Other)
```

<a id="sym-1513050"></a>

## UPropertyPathTestObject::IsSetterCalled

Source/Runtime/PropertyPath/Private/Tests/PropertyPathHelpersTest.h, строка 294 · function

```
bool UPropertyPathTestObject::IsSetterCalled() const
```

AST · строки 294–297

```
296 Возвращает bSetterCalled
```

<a id="sym-1513051"></a>

## UPropertyPathTestObject::IsGetterCalled

Source/Runtime/PropertyPath/Private/Tests/PropertyPathHelpersTest.h, строка 299 · function

```
bool UPropertyPathTestObject::IsGetterCalled() const
```

AST · строки 299–302

```
301 Возвращает bGetterCalled
```

<a id="sym-1513052"></a>

## UPropertyPathTestObject::ResetGetterSetterFlags

Source/Runtime/PropertyPath/Private/Tests/PropertyPathHelpersTest.h, строка 304 · function

```
void UPropertyPathTestObject::ResetGetterSetterFlags() const
```

AST · строки 304–308

```
306 Записывает в bSetterCalled значение false
307 Записывает в bGetterCalled значение false
```

<a id="sym-1513053"></a>

## FPropertyPathTestBed::FPropertyPathTestBed

Source/Runtime/PropertyPath/Private/Tests/PropertyPathHelpersTest.h, строка 321 · function

```
FPropertyPathTestBed::FPropertyPathTestBed()
```

AST · строки 321–361

```
323 Записывает в Object значение NewObject<UPropertyPathTestObject>()
324 Записывает в Object->InnerObject значение NewObject<UPropertyPathTestObject>()
325 Записывает в Object->Struct.InnerObject значение NewObject<UPropertyPathTestObject>()
326 Записывает в Object->StructRef.InnerObject значение NewObject<UPropertyPathTestObject>()
327 Записывает в Object->StructConstRef.InnerObject значение NewObject<UPropertyPathTestObject>()
329 Записывает в ModifiedStruct значение {}
331 Записывает в ModifiedStruct.Bool значение true
332 Записывает в ModifiedStruct.Integer значение 1
333 Записывает в ModifiedStruct.EnumOne значение Two
334 Записывает в ModifiedStruct.EnumTwo значение Two
335 Записывает в ModifiedStruct.EnumThree значение Two
336 Записывает в ModifiedStruct.EnumFour значение Two
337 Записывает в ModifiedStruct.String значение "NewValue"
338 Записывает в ModifiedStruct.Float значение 1.5f
340 Записывает в ModifiedStruct.InnerStruct.Bool значение true
341 Записывает в ModifiedStruct.InnerStruct.Integer значение 1
342 Записывает в ModifiedStruct.EnumOne значение Four
343 Записывает в ModifiedStruct.EnumTwo значение Four
344 Записывает в ModifiedStruct.EnumThree значение Four
345 Записывает в ModifiedStruct.EnumFour значение Four
346 Записывает в ModifiedStruct.InnerStruct.String значение "NewValue"
347 Записывает в ModifiedStruct.InnerStruct.Float значение 1.5f
349 Записывает в DefaultStruct значение {}
351 Записывает в ModifiedObject значение NewObject<UPropertyPathTestObject>()
353 Записывает в ModifiedObject->Bool значение true
354 Записывает в ModifiedObject->Integer значение 1
355 Записывает в ModifiedObject->EnumOne значение Two
356 Записывает в ModifiedObject->EnumTwo значение Two
357 Записывает в ModifiedObject->EnumThree значение Two
358 Записывает в ModifiedObject->EnumFour значение Two
359 Записывает в ModifiedObject->String значение "NewValue"
360 Записывает в ModifiedObject->Float значение 1.5f
```

<a id="sym-1513054"></a>

## FPropertyPathSegment::FPropertyPathSegment

Source/Runtime/PropertyPath/Public/PropertyPathHelpers.h, строка 34 · prototype

```
FPropertyPathSegment::FPropertyPathSegment()
```

[Разбор связанной реализации](symbols-1513.md#sym-1512930)

Комментарий исходника

```
UStruct boilerplate constructor - do not use
```

<a id="sym-1513055"></a>

## FPropertyPathSegment::FPropertyPathSegment

Source/Runtime/PropertyPath/Public/PropertyPathHelpers.h, строка 37 · prototype

```
FPropertyPathSegment::FPropertyPathSegment(int32 InCount,const TCHAR * InString)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512931)

Комментарий исходника

```
Construct from char count and storage
```

<a id="sym-1513056"></a>

## FPropertyPathSegment::PostSerialize

Source/Runtime/PropertyPath/Public/PropertyPathHelpers.h, строка 42 · prototype

```
void FPropertyPathSegment::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512932)

Комментарий исходника

```
Called after this event has been serialized in order to cache the field pointer if necessary
```

<a id="sym-1513057"></a>

## FPropertyPathSegment::MakeUnresolvedCopy

Source/Runtime/PropertyPath/Public/PropertyPathHelpers.h, строка 45 · prototype

```
FPropertyPathSegment FPropertyPathSegment::MakeUnresolvedCopy(const FPropertyPathSegment & ToCopy)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512933)

Комментарий исходника

```
Make a copy which is unresolved
```

<a id="sym-1513058"></a>

## FPropertyPathSegment::Resolve

Source/Runtime/PropertyPath/Public/PropertyPathHelpers.h, строка 51 · prototype

```
FFieldVariant FPropertyPathSegment::Resolve(UStruct * InStruct) const
```

[Разбор связанной реализации](symbols-1513.md#sym-1512934)

Комментарий исходника

```
Resolves the name on the given Struct.  Can be used to cache the resulting property so that future calls can be processed quickly.
@param InStruct the ScriptStruct or Class to look for the property on.
```

<a id="sym-1513059"></a>

## FPropertyPathSegment::GetName

Source/Runtime/PropertyPath/Public/PropertyPathHelpers.h, строка 54 · prototype

```
FName FPropertyPathSegment::GetName() const
```

[Разбор связанной реализации](symbols-1513.md#sym-1512935)

Комментарий исходника

```
@return the name of this segment
```

<a id="sym-1513060"></a>

## FPropertyPathSegment::GetArrayIndex

Source/Runtime/PropertyPath/Public/PropertyPathHelpers.h, строка 57 · prototype

```
int32 FPropertyPathSegment::GetArrayIndex() const
```

[Разбор связанной реализации](symbols-1513.md#sym-1512936)

Комментарий исходника

```
@return the array index of this segment
```

<a id="sym-1513061"></a>

## FPropertyPathSegment::GetField

Source/Runtime/PropertyPath/Public/PropertyPathHelpers.h, строка 60 · prototype

```
FFieldVariant FPropertyPathSegment::GetField() const
```

[Разбор связанной реализации](symbols-1513.md#sym-1512937)

Комментарий исходника

```
@return the resolved field
```

<a id="sym-1513062"></a>

## FPropertyPathSegment::GetStruct

Source/Runtime/PropertyPath/Public/PropertyPathHelpers.h, строка 63 · prototype

```
UStruct * FPropertyPathSegment::GetStruct() const
```

[Разбор связанной реализации](symbols-1513.md#sym-1512938)

Комментарий исходника

```
@return the resolved struct
```

<a id="sym-1513063"></a>

## FCachedPropertyPath::FCachedPropertyPath

Source/Runtime/PropertyPath/Public/PropertyPathHelpers.h, строка 101 · prototype

```
FCachedPropertyPath::FCachedPropertyPath()
```

[Разбор связанной реализации](symbols-1513.md#sym-1512939)

Комментарий исходника

```
UStruct boilerplate constructor - do not use
```

<a id="sym-1513064"></a>

## FCachedPropertyPath::FCachedPropertyPath

Source/Runtime/PropertyPath/Public/PropertyPathHelpers.h, строка 104 · prototype

```
FCachedPropertyPath::FCachedPropertyPath(const FString & Path)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512940)

<a id="sym-1513065"></a>

## FCachedPropertyPath::FCachedPropertyPath

Source/Runtime/PropertyPath/Public/PropertyPathHelpers.h, строка 107 · prototype

```
FCachedPropertyPath::FCachedPropertyPath(const FPropertyPathSegment & Segment)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512942)

<a id="sym-1513066"></a>

## FCachedPropertyPath::FCachedPropertyPath

Source/Runtime/PropertyPath/Public/PropertyPathHelpers.h, строка 110 · prototype

```
FCachedPropertyPath::FCachedPropertyPath(const TArray<FString> & PathSegments)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512941)

<a id="sym-1513067"></a>

## FCachedPropertyPath::FCachedPropertyPath

Source/Runtime/PropertyPath/Public/PropertyPathHelpers.h, строка 113 · prototype

```
FCachedPropertyPath::FCachedPropertyPath(const FPropertyChangedChainEvent & PropertyChangedChainEvent)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512943)

Комментарий исходника

```
Allows constructing a cached property path from the standard events of a PostEditChange Notify or Callback
```

<a id="sym-1513068"></a>

## FCachedPropertyPath::FCachedPropertyPath

Source/Runtime/PropertyPath/Public/PropertyPathHelpers.h, строка 114 · prototype

```
FCachedPropertyPath::FCachedPropertyPath(const FPropertyChangedEvent & PropertyChangedEvent,const FEditPropertyChain & PropertyChain)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512944)

<a id="sym-1513069"></a>

## FCachedPropertyPath::~FCachedPropertyPath

Source/Runtime/PropertyPath/Public/PropertyPathHelpers.h, строка 117 · prototype

```
FCachedPropertyPath::~FCachedPropertyPath()
```

[Разбор связанной реализации](symbols-1513.md#sym-1512945)

<a id="sym-1513070"></a>

## FCachedPropertyPath::IsValid

Source/Runtime/PropertyPath/Public/PropertyPathHelpers.h, строка 120 · function

```
bool FCachedPropertyPath::IsValid() const
```

AST · строки 120–120

```
120 Возвращает Segments.Num() > 0
```

<a id="sym-1513071"></a>

## FCachedPropertyPath::MakeFromString

Source/Runtime/PropertyPath/Public/PropertyPathHelpers.h, строка 123 · prototype

```
void FCachedPropertyPath::MakeFromString(const FString & InPropertyPath)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512946)

Комментарий исходника

```
Make a new property path from a string
```

<a id="sym-1513072"></a>

## FCachedPropertyPath::MakeFromChangeEvent

Source/Runtime/PropertyPath/Public/PropertyPathHelpers.h, строка 126 · prototype

```
void FCachedPropertyPath::MakeFromChangeEvent(const FPropertyChangedChainEvent & PropertyChangedChainEvent)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512947)

Комментарий исходника

```
Make a new property path from the chain of properties that come standard in PostEditPropertyChain events
```

<a id="sym-1513073"></a>

## FCachedPropertyPath::MakeFromChangeEvent

Source/Runtime/PropertyPath/Public/PropertyPathHelpers.h, строка 127 · prototype

```
void FCachedPropertyPath::MakeFromChangeEvent(const FPropertyChangedEvent & PropertyChangedEvent,const FEditPropertyChain & PropertyChain)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512948)

<a id="sym-1513074"></a>

## FCachedPropertyPath::MakeUnresolvedCopy

Source/Runtime/PropertyPath/Public/PropertyPathHelpers.h, строка 130 · prototype

```
FCachedPropertyPath FCachedPropertyPath::MakeUnresolvedCopy(const FCachedPropertyPath & ToCopy)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512949)

Комментарий исходника

```
Make a copy which is unresolved
```

<a id="sym-1513075"></a>

## FCachedPropertyPath::MakeParentPath

Source/Runtime/PropertyPath/Public/PropertyPathHelpers.h, строка 133 · prototype

```
FCachedPropertyPath FCachedPropertyPath::MakeParentPath() const
```

[Разбор связанной реализации](symbols-1513.md#sym-1512950)

Комментарий исходника

```
Make a copy without the last segment, if the path is resolved, the new path is also resolved.
```

<a id="sym-1513076"></a>

## FCachedPropertyPath::GetNumSegments

Source/Runtime/PropertyPath/Public/PropertyPathHelpers.h, строка 136 · prototype

```
int32 FCachedPropertyPath::GetNumSegments() const
```

[Разбор связанной реализации](symbols-1513.md#sym-1512951)

Комментарий исходника

```
@return Get the number of segments in this path
```

<a id="sym-1513077"></a>

## FCachedPropertyPath::GetSegment

Source/Runtime/PropertyPath/Public/PropertyPathHelpers.h, строка 143 · prototype

```
const FPropertyPathSegment & FCachedPropertyPath::GetSegment(int32 InSegmentIndex) const
```

[Разбор связанной реализации](symbols-1513.md#sym-1512952)

Комментарий исходника

```
Get the path segment at the specified index
@param	InSegmentIndex	The index of the segment
@return the segment at the specified index
```

<a id="sym-1513078"></a>

## FCachedPropertyPath::GetLastSegment

Source/Runtime/PropertyPath/Public/PropertyPathHelpers.h, строка 149 · prototype

```
const FPropertyPathSegment & FCachedPropertyPath::GetLastSegment() const
```

[Разбор связанной реализации](symbols-1513.md#sym-1512953)

Комментарий исходника

```
Get the path segment at the end of the path
@return the segment at the specified index
```

<a id="sym-1513079"></a>

## FCachedPropertyPath::Resolve

Source/Runtime/PropertyPath/Public/PropertyPathHelpers.h, строка 155 · prototype

```
bool FCachedPropertyPath::Resolve(UObject * InContainer) const
```

[Разбор связанной реализации](symbols-1513.md#sym-1512955)

Комментарий исходника

```
Resolve this property path against the specified object.
@return true if the path could be resolved
```

<a id="sym-1513080"></a>

## FCachedPropertyPath::SetCanSafelyUsedCachedAddress

Source/Runtime/PropertyPath/Public/PropertyPathHelpers.h, строка 158 · prototype

```
void FCachedPropertyPath::SetCanSafelyUsedCachedAddress(bool bInCanSafelyUsedCachedAddress) const
```

[Разбор связанной реализации](symbols-1513.md#sym-1512958)

Комментарий исходника

```
Set whether this path resolves over object or dynamic array boundaries, making it unsafe for general direct cached access
```

<a id="sym-1513081"></a>

## FCachedPropertyPath::SetCachedLastContainer

Source/Runtime/PropertyPath/Public/PropertyPathHelpers.h, строка 161 · prototype

```
void FCachedPropertyPath::SetCachedLastContainer(void * InContainer,int32 InIndex) const
```

[Разбор связанной реализации](symbols-1513.md#sym-1512959)

Комментарий исходника

```
Update cached last container property in path & correspondng index, invalidates 'bCanSafelyUsedCachedAddress'
```

<a id="sym-1513082"></a>

## FCachedPropertyPath::GetCachedLastContainerInPath

Source/Runtime/PropertyPath/Public/PropertyPathHelpers.h, строка 164 · prototype

```
void * FCachedPropertyPath::GetCachedLastContainerInPath() const
```

[Разбор связанной реализации](symbols-1513.md#sym-1512960)

Комментарий исходника

```
Get cached last container property in path
```

<a id="sym-1513083"></a>

## FCachedPropertyPath::GetCachedLastContainerInPathIndex

Source/Runtime/PropertyPath/Public/PropertyPathHelpers.h, строка 167 · prototype

```
int32 FCachedPropertyPath::GetCachedLastContainerInPathIndex() const
```

[Разбор связанной реализации](symbols-1513.md#sym-1512961)

Комментарий исходника

```
Get cached index of last container property in path, INDEX_NONE if last container is not in path
```

<a id="sym-1513084"></a>

## FCachedPropertyPath::ResolveLeaf

Source/Runtime/PropertyPath/Public/PropertyPathHelpers.h, строка 170 · prototype

```
void FCachedPropertyPath::ResolveLeaf(void * InAddress) const
```

[Разбор связанной реализации](symbols-1513.md#sym-1512956)

Комментарий исходника

```
Cache a resolved address for faster subsequent access
```

<a id="sym-1513085"></a>

## FCachedPropertyPath::ResolveLeaf

Source/Runtime/PropertyPath/Public/PropertyPathHelpers.h, строка 173 · prototype

```
void FCachedPropertyPath::ResolveLeaf(UFunction * InFunction) const
```

[Разбор связанной реализации](symbols-1513.md#sym-1512957)

Комментарий исходника

```
Cache a resolved function for faster subsequent access
```

<a id="sym-1513086"></a>

## FCachedPropertyPath::IsResolved

Source/Runtime/PropertyPath/Public/PropertyPathHelpers.h, строка 180 · prototype

```
bool FCachedPropertyPath::IsResolved() const
```

[Разбор связанной реализации](symbols-1513.md#sym-1512962)

Комментарий исходника

```
Check whether a path is resolved. This means that it has a cached address, but may
resolve over an object boundary or a dynamic array.
@return true if the path is resolved
```

<a id="sym-1513087"></a>

## FCachedPropertyPath::IsFullyResolved

Source/Runtime/PropertyPath/Public/PropertyPathHelpers.h, строка 187 · prototype

```
bool FCachedPropertyPath::IsFullyResolved() const
```

[Разбор связанной реализации](symbols-1513.md#sym-1512963)

Комментарий исходника

```
Check whether a path is fully resolved. This means that it has a cached address and
does not resolve over an object boundary or a dynamic array.
@return true if the path is fully resolved
```

<a id="sym-1513088"></a>

## FCachedPropertyPath::GetCachedAddress

Source/Runtime/PropertyPath/Public/PropertyPathHelpers.h, строка 190 · prototype

```
void * FCachedPropertyPath::GetCachedAddress() const
```

[Разбор связанной реализации](symbols-1513.md#sym-1512964)

Комментарий исходника

```
Get the cached address for this property path, if any
```

<a id="sym-1513089"></a>

## FCachedPropertyPath::GetCachedFunction

Source/Runtime/PropertyPath/Public/PropertyPathHelpers.h, строка 193 · prototype

```
UFunction * FCachedPropertyPath::GetCachedFunction() const
```

[Разбор связанной реализации](symbols-1513.md#sym-1512965)

Комментарий исходника

```
Get the cached function for this property path, if any
```

<a id="sym-1513090"></a>

## FCachedPropertyPath::ToPropertyChangedEvent

Source/Runtime/PropertyPath/Public/PropertyPathHelpers.h, строка 196 · prototype

```
FPropertyChangedEvent FCachedPropertyPath::ToPropertyChangedEvent(EPropertyChangeType::Type InChangeType) const
```

[Разбор связанной реализации](symbols-1513.md#sym-1512966)

Комментарий исходника

```
Convert this property path to a FPropertyChangedEvent. Note that the path must be resolved.
```

<a id="sym-1513091"></a>

## FCachedPropertyPath::ToEditPropertyChain

Source/Runtime/PropertyPath/Public/PropertyPathHelpers.h, строка 199 · prototype

```
void FCachedPropertyPath::ToEditPropertyChain(FEditPropertyChain & OutPropertyChain) const
```

[Разбор связанной реализации](symbols-1513.md#sym-1512967)

Комментарий исходника

```
Convert this property path to a FEditPropertyChain. Note that the path must be resolved.
```

<a id="sym-1513092"></a>

## FCachedPropertyPath::ToString

Source/Runtime/PropertyPath/Public/PropertyPathHelpers.h, строка 202 · prototype

```
FString FCachedPropertyPath::ToString() const
```

[Разбор связанной реализации](symbols-1513.md#sym-1512968)

Комментарий исходника

```
Make a string representation of this property path
```

<a id="sym-1513093"></a>

## FCachedPropertyPath::operator ==

Source/Runtime/PropertyPath/Public/PropertyPathHelpers.h, строка 205 · prototype

```
bool FCachedPropertyPath::operator ==(const FString & Other) const
```

[Разбор связанной реализации](symbols-1513.md#sym-1512969)

Комментарий исходника

```
Compares this property path to a string
```

<a id="sym-1513094"></a>

## FCachedPropertyPath::Equals

Source/Runtime/PropertyPath/Public/PropertyPathHelpers.h, строка 208 · prototype

```
bool FCachedPropertyPath::Equals(const FString & Other) const
```

[Разбор связанной реализации](symbols-1513.md#sym-1512970)

Комментарий исходника

```
Compares this property path to a string
```

<a id="sym-1513095"></a>

## FCachedPropertyPath::GetCachedContainer

Source/Runtime/PropertyPath/Public/PropertyPathHelpers.h, строка 211 · prototype

```
void * FCachedPropertyPath::GetCachedContainer() const
```

[Разбор связанной реализации](symbols-1513.md#sym-1512971)

Комментарий исходника

```
Get the cached container for this property path, for checking purposes
```

<a id="sym-1513096"></a>

## FCachedPropertyPath::SetCachedContainer

Source/Runtime/PropertyPath/Public/PropertyPathHelpers.h, строка 214 · prototype

```
void FCachedPropertyPath::SetCachedContainer(void * InContainer) const
```

[Разбор связанной реализации](symbols-1513.md#sym-1512972)

Комментарий исходника

```
Set the cached container for this property path, for checking purposes
```

<a id="sym-1513097"></a>

## FCachedPropertyPath::RemoveFromEnd

Source/Runtime/PropertyPath/Public/PropertyPathHelpers.h, строка 217 · prototype

```
void FCachedPropertyPath::RemoveFromEnd(int32 InNumSegments=1)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512973)

Комментарий исходника

```
Trims this property path at the end
```

<a id="sym-1513098"></a>

## FCachedPropertyPath::RemoveFromStart

Source/Runtime/PropertyPath/Public/PropertyPathHelpers.h, строка 220 · prototype

```
void FCachedPropertyPath::RemoveFromStart(int32 InNumSegments=1)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512974)

Комментарий исходника

```
Trims this property path at the start
```

<a id="sym-1513099"></a>

## FCachedPropertyPath::GetFProperty

Source/Runtime/PropertyPath/Public/PropertyPathHelpers.h, строка 223 · prototype

```
FProperty * FCachedPropertyPath::GetFProperty() const
```

[Разбор связанной реализации](symbols-1513.md#sym-1512975)

Комментарий исходника

```
Returns FProperty if valid. This can be UFunction
```

<a id="sym-1513100"></a>

## PropertyPathHelpersInternal::ResolvePropertyPath

Source/Runtime/PropertyPath/Public/PropertyPathHelpers.h, строка 257 · prototype

```
bool PropertyPathHelpersInternal::ResolvePropertyPath(UObject * InContainer,const FString & InPropertyPath,FPropertyPathResolver & InResolver)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512922)

<a id="sym-1513101"></a>

## PropertyPathHelpersInternal::ResolvePropertyPath

Source/Runtime/PropertyPath/Public/PropertyPathHelpers.h, строка 258 · prototype

```
bool PropertyPathHelpersInternal::ResolvePropertyPath(UObject * InContainer,const FCachedPropertyPath & InPropertyPath,FPropertyPathResolver & InResolver)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512923)

<a id="sym-1513102"></a>

## PropertyPathHelpersInternal::ResolvePropertyPath

Source/Runtime/PropertyPath/Public/PropertyPathHelpers.h, строка 259 · prototype

```
bool PropertyPathHelpersInternal::ResolvePropertyPath(void * InContainer,UStruct * InStruct,const FString & InPropertyPath,FPropertyPathResolver & InResolver)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512924)

<a id="sym-1513103"></a>

## PropertyPathHelpersInternal::ResolvePropertyPath

Source/Runtime/PropertyPath/Public/PropertyPathHelpers.h, строка 260 · prototype

```
bool PropertyPathHelpersInternal::ResolvePropertyPath(void * InContainer,UStruct * InStruct,const FCachedPropertyPath & InPropertyPath,FPropertyPathResolver & InResolver)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512925)

<a id="sym-1513104"></a>

## PropertyPathHelpersInternal::GetValueFast

Source/Runtime/PropertyPath/Public/PropertyPathHelpers.h, строка 261 · prototype

```
bool PropertyPathHelpersInternal::GetValueFast(ContainerType * InContainer,const FCachedPropertyPath & InPropertyPath,T & OutValue,FProperty * & OutProperty)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513163)

<a id="sym-1513105"></a>

## PropertyPathHelpersInternal::SetValueFast

Source/Runtime/PropertyPath/Public/PropertyPathHelpers.h, строка 262 · prototype

```
bool PropertyPathHelpersInternal::SetValueFast(ContainerType * InContainer,const FCachedPropertyPath & InPropertyPath,const T & InValue)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513168)

<a id="sym-1513106"></a>

## PropertyPathHelpers::GetPropertyValueAsString

Source/Runtime/PropertyPath/Public/PropertyPathHelpers.h, строка 275 · prototype

```
bool PropertyPathHelpers::GetPropertyValueAsString(UObject * InContainer,const FString & InPropertyPath,FString & OutValue,uint32 PPF_Flags=PPF_None)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512977)

Комментарий исходника

```
Get the value represented by this property path as a string 
@param	InContainer		The container object to resolve the property path against
@param	InPropertyPath	The property path string
@param	OutValue		The string to write the properties value to
@return true if the property value was successfully copied
```

<a id="sym-1513107"></a>

## PropertyPathHelpers::GetPropertyValueAsString

Source/Runtime/PropertyPath/Public/PropertyPathHelpers.h, строка 285 · prototype

```
bool PropertyPathHelpers::GetPropertyValueAsString(UObject * InContainer,const FString & InPropertyPath,FString & OutValue,FProperty * & OutProperty,uint32 PPF_Flags=PPF_None)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512980)

Комментарий исходника

```
Get the value represented by this property path as a string 
@param	InContainer		The container object to resolve the property path against
@param	InPropertyPath	The property path string
@param	OutValue		The string to write the properties value to
@param	OutProperty		The leaf property that the path resolved to
@return true if the property value was successfully copied
```

<a id="sym-1513108"></a>

## PropertyPathHelpers::GetPropertyValueAsString

Source/Runtime/PropertyPath/Public/PropertyPathHelpers.h, строка 295 · prototype

```
bool PropertyPathHelpers::GetPropertyValueAsString(void * InContainer,UStruct * InStruct,const FString & InPropertyPath,FString & OutValue,uint32 PPF_Flags=PPF_None)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512981)

Комментарий исходника

```
Get the value represented by this property path as a string 
@param	InContainer		A pointer to the container structure to resolve the property path against
@param	InStruct		The struct type that InContainer points to
@param	InPropertyPath	The property path string
@param	OutValue		The string to write the properties value to
@return true if the property value was successfully copied
```

<a id="sym-1513109"></a>

## PropertyPathHelpers::GetPropertyValueAsString

Source/Runtime/PropertyPath/Public/PropertyPathHelpers.h, строка 306 · prototype

```
bool PropertyPathHelpers::GetPropertyValueAsString(void * InContainer,UStruct * InStruct,const FString & InPropertyPath,FString & OutValue,FProperty * & OutProperty,uint32 PPF_Flags=PPF_None)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512982)

Комментарий исходника

```
Get the value represented by this property path as a string 
@param	InContainer		A pointer to the container structure to resolve the property path against
@param	InStruct		The struct type that InContainer points to
@param	InPropertyPath	The property path string
@param	OutValue		The string to write the properties value to
@param	OutProperty		The leaf property that the path resolved to
@return true if the property value was successfully copied
```

<a id="sym-1513110"></a>

## PropertyPathHelpers::GetPropertyValueAsString

Source/Runtime/PropertyPath/Public/PropertyPathHelpers.h, строка 315 · prototype

```
bool PropertyPathHelpers::GetPropertyValueAsString(UObject * InContainer,const FCachedPropertyPath & InPropertyPath,FString & OutValue,uint32 PPF_Flags=PPF_None)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512983)

Комментарий исходника

```
Get the value represented by this property path as a string 
@param	InContainer		The container object to resolve the property path against
@param	InPropertyPath	The property path
@param	OutValue		The string to write the properties value to
@return true if the property value was successfully copied
```

<a id="sym-1513111"></a>

## PropertyPathHelpers::GetPropertyValueAsString

Source/Runtime/PropertyPath/Public/PropertyPathHelpers.h, строка 325 · prototype

```
bool PropertyPathHelpers::GetPropertyValueAsString(void * InContainer,UStruct * InStruct,const FCachedPropertyPath & InPropertyPath,FString & OutValue,uint32 PPF_Flags=PPF_None)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512984)

Комментарий исходника

```
Get the value represented by this property path as a string 
@param	InContainer		A pointer to the container structure to resolve the property path against
@param	InStruct		The struct type that InContainer points to
@param	InPropertyPath	The property path
@param	OutValue		The string to write the properties value to
@return true if the property value was successfully copied
```

<a id="sym-1513112"></a>

## PropertyPathHelpers::SetPropertyValueFromString

Source/Runtime/PropertyPath/Public/PropertyPathHelpers.h, строка 334 · prototype

```
bool PropertyPathHelpers::SetPropertyValueFromString(UObject * InContainer,const FString & InPropertyPath,const FString & InValue,uint32 PPF_Flags=PPF_None)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512987)

Комментарий исходника

```
Set the value represented by this property path from a string 
@param	InContainer		The container object to resolve the property path against
@param	InPropertyPath	The property path string
@param	InValue			The string to read the properties value from
@return true if the property value was successfully copied
```

<a id="sym-1513113"></a>

## PropertyPathHelpers::SetPropertyValueFromString

Source/Runtime/PropertyPath/Public/PropertyPathHelpers.h, строка 343 · prototype

```
bool PropertyPathHelpers::SetPropertyValueFromString(UObject * InContainer,const FCachedPropertyPath & InPropertyPath,const FString & InValue,uint32 PPF_Flags=PPF_None)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512988)

Комментарий исходника

```
Set the value represented by this property path from a string 
@param	InContainer		The container object to resolve the property path against
@param	InPropertyPath	The property path
@param	InValue			The string to read the properties value from
@return true if the property value was successfully copied
```

<a id="sym-1513114"></a>

## PropertyPathHelpers::SetPropertyValueFromString

Source/Runtime/PropertyPath/Public/PropertyPathHelpers.h, строка 353 · prototype

```
bool PropertyPathHelpers::SetPropertyValueFromString(void * InContainer,UStruct * InStruct,const FString & InPropertyPath,const FString & InValue,uint32 PPF_Flags=PPF_None)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512989)

Комментарий исходника

```
Set the value represented by this property path from a string 
@param	InContainer		A pointer to the container structure to resolve the property path against
@param	InStruct		The struct type that InContainer points to
@param	InPropertyPath	The property path string
@param	InValue			The string to read the properties value from
@return true if the property value was successfully copied
```

<a id="sym-1513115"></a>

## PropertyPathHelpers::SetPropertyValueFromString

Source/Runtime/PropertyPath/Public/PropertyPathHelpers.h, строка 363 · prototype

```
bool PropertyPathHelpers::SetPropertyValueFromString(void * InContainer,UStruct * InStruct,const FCachedPropertyPath & InPropertyPath,const FString & InValue,uint32 PPF_Flags=PPF_None)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512990)

Комментарий исходника

```
Set the value represented by this property path from a string 
@param	InContainer		A pointer to the container structure to resolve the property path against
@param	InStruct		The struct type that InContainer points to
@param	InPropertyPath	The property path
@param	InValue			The string to read the properties value from
@return true if the property value was successfully copied
```

<a id="sym-1513116"></a>

## PropertyPathHelpers::GetPropertyValueFast

Source/Runtime/PropertyPath/Public/PropertyPathHelpers.h, строка 375 · function

```
bool PropertyPathHelpers::GetPropertyValueFast(UObject * InContainer,const FCachedPropertyPath & InPropertyPath,T & OutValue)
```

AST · строки 375–379

```
377 Объявляет — FProperty* OutProperty;
378 Возвращает GetPropertyValueFast<T>(InContainer, InPropertyPath, OutValue, OutProperty)
```

<a id="sym-1513117"></a>

## PropertyPathHelpers::GetPropertyValueFast

Source/Runtime/PropertyPath/Public/PropertyPathHelpers.h, строка 392 · function

```
bool PropertyPathHelpers::GetPropertyValueFast(UObject * InContainer,const FCachedPropertyPath & InPropertyPath,T & OutValue,FProperty * & OutProperty)
```

AST · строки 392–399

```
394 Вызывает check(InContainer)
395 Вызывает check(InContainer == InPropertyPath.GetCachedContainer())
396 Вызывает check(InPropertyPath.IsResolved())
398 Возвращает PropertyPathHelpersInternal::GetValueFast<T>(InContainer, InPropertyPath, OutValue, OutProperty)
```

<a id="sym-1513118"></a>

## PropertyPathHelpers::GetPropertyValue

Source/Runtime/PropertyPath/Public/PropertyPathHelpers.h, строка 414 · function

```
bool PropertyPathHelpers::GetPropertyValue(UObject * InContainer,const FCachedPropertyPath & InPropertyPath,T & OutValue,FProperty * & OutProperty)
```

AST · строки 414–427

```
416 Вызывает check(InContainer)
418 Если (InPropertyPath.IsFullyResolved())
420   Возвращает GetPropertyValueFast<T>(InContainer, InPropertyPath, OutValue, OutProperty)
422 Иначе
424   Объявляет — PropertyPathHelpersInternal::FInternalGetterResolver<T> Resolver(OutValue, OutProperty);
425   Возвращает PropertyPathHelpersInternal::ResolvePropertyPath(InContainer, InPropertyPath, Resolver)
```

<a id="sym-1513119"></a>

## PropertyPathHelpers::GetPropertyValue

Source/Runtime/PropertyPath/Public/PropertyPathHelpers.h, строка 441 · function

```
bool PropertyPathHelpers::GetPropertyValue(UObject * InContainer,const FString & InPropertyPath,T & OutValue)
```

AST · строки 441–446

```
443 Объявляет — FProperty* OutProperty;
444 Объявляет — FCachedPropertyPath CachedPath(InPropertyPath);
445 Возвращает GetPropertyValue<T>(InContainer, CachedPath, OutValue, OutProperty)
```

<a id="sym-1513120"></a>

## PropertyPathHelpers::GetPropertyValue

Source/Runtime/PropertyPath/Public/PropertyPathHelpers.h, строка 461 · function

```
bool PropertyPathHelpers::GetPropertyValue(UObject * InContainer,const FString & InPropertyPath,T & OutValue,FProperty * & OutProperty)
```

AST · строки 461–465

```
463 Объявляет — FCachedPropertyPath CachedPath(InPropertyPath);
464 Возвращает GetPropertyValue<T>(InContainer, CachedPath, OutValue, OutProperty)
```

<a id="sym-1513121"></a>

## PropertyPathHelpers::GetPropertyValue

Source/Runtime/PropertyPath/Public/PropertyPathHelpers.h, строка 479 · function

```
bool PropertyPathHelpers::GetPropertyValue(UObject * InContainer,const FCachedPropertyPath & InPropertyPath,T & OutValue)
```

AST · строки 479–483

```
481 Объявляет — FProperty* OutProperty;
482 Возвращает GetPropertyValue<T>(InContainer, InPropertyPath, OutValue, OutProperty)
```

<a id="sym-1513122"></a>

## PropertyPathHelpers::SetPropertyValueFast

Source/Runtime/PropertyPath/Public/PropertyPathHelpers.h, строка 494 · function

```
bool PropertyPathHelpers::SetPropertyValueFast(UObject * InContainer,const FCachedPropertyPath & InPropertyPath,const T & InValue)
```

AST · строки 494–501

```
496 Вызывает check(InContainer)
497 Вызывает check(InContainer == InPropertyPath.GetCachedContainer())
498 Вызывает check(InPropertyPath.IsResolved())
500 Возвращает PropertyPathHelpersInternal::SetValueFast<T>(InContainer, InPropertyPath, InValue)
```

<a id="sym-1513123"></a>

## PropertyPathHelpers::SetPropertyValue

Source/Runtime/PropertyPath/Public/PropertyPathHelpers.h, строка 515 · function

```
bool PropertyPathHelpers::SetPropertyValue(UObject * InContainer,const FCachedPropertyPath & InPropertyPath,const T & InValue)
```

AST · строки 515–528

```
517 Вызывает check(InContainer)
519 Если (InPropertyPath.IsFullyResolved())
521   Возвращает SetPropertyValueFast<T>(InContainer, InPropertyPath, InValue)
523 Иначе
525   Объявляет — PropertyPathHelpersInternal::FInternalSetterResolver<T> Resolver(InValue);
526   Возвращает PropertyPathHelpersInternal::ResolvePropertyPath(InContainer, InPropertyPath, Resolver)
```

<a id="sym-1513124"></a>

## PropertyPathHelpers::SetPropertyValue

Source/Runtime/PropertyPath/Public/PropertyPathHelpers.h, строка 542 · function

```
bool PropertyPathHelpers::SetPropertyValue(UObject * InContainer,const FString & InPropertyPath,const T & InValue)
```

AST · строки 542–546

```
544 Объявляет — FCachedPropertyPath CachedPath(InPropertyPath);
545 Возвращает SetPropertyValue(InContainer, CachedPath, InValue)
```

<a id="sym-1513125"></a>

## PropertyPathHelpers::SetPropertyValue

Source/Runtime/PropertyPath/Public/PropertyPathHelpers.h, строка 560 · prototype

```
bool PropertyPathHelpers::SetPropertyValue(UObject * InContainer,const FCachedPropertyPath & InPropertyPath,const UScriptStruct * InScriptStruct,const uint8 * InValue)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512991)

Комментарий исходника

```
Set the value and the leaf property represented by this property path 
If the cached property path has a cached address it will use that as a 'fast path' instead 
of iterating the path. This has safety implications depending on the form of the path, so 
paths that are resolved over object boundaries or dynamic arrays will always use the slow 
path for safety.
@param	InContainer		The container object to resolve the property path against
@param	InPropertyPath	The property path
@param	InScriptStruct	The struct type to set
@param	InValue			A pointer to the desired value for the given struct type
@return true if the property value was successfully copied
```

<a id="sym-1513126"></a>

## PropertyPathHelpers::SetPropertyValue

Source/Runtime/PropertyPath/Public/PropertyPathHelpers.h, строка 574 · prototype

```
bool PropertyPathHelpers::SetPropertyValue(UObject * InContainer,const FString & InPropertyPath,const UScriptStruct * InScriptStruct,const uint8 * InValue)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512992)

Комментарий исходника

```
Set the value and the leaf property represented by this property path 
If the cached property path has a cached address it will use that as a 'fast path' instead 
of iterating the path. This has safety implications depending on the form of the path, so 
paths that are resolved over object boundaries or dynamic arrays will always use the slow 
path for safety.
@param	InContainer		The container object to resolve the property path against
@param	InPropertyPath	The property path string
@param	InScriptStruct	The struct type to set
@param	InValue			A pointer to the desired value for the given struct type
@return true if the property value was successfully copied
```

<a id="sym-1513127"></a>

## PropertyPathHelpers::CopyPropertyValue

Source/Runtime/PropertyPath/Public/PropertyPathHelpers.h, строка 583 · prototype

```
bool PropertyPathHelpers::CopyPropertyValue(UObject * InContainer,const FCachedPropertyPath & InDestPropertyPath,const FCachedPropertyPath & InSrcPropertyPath)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512993)

Комментарий исходника

```
Copy values between two property paths in the same container.
@param	InContainer			The container object to resolve the property path against
@param	InDestPropertyPath	The property path to copy to
@param	InSrcPropertyPath	The property path to copy from
@return true if the copy was successful
```

<a id="sym-1513128"></a>

## PropertyPathHelpers::CopyPropertyValueFast

Source/Runtime/PropertyPath/Public/PropertyPathHelpers.h, строка 595 · prototype

```
bool PropertyPathHelpers::CopyPropertyValueFast(UObject * InContainer,const FCachedPropertyPath & InDestPropertyPath,const FCachedPropertyPath & InSrcPropertyPath)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512994)

Комментарий исходника

```
Copy values between two property paths in the same container. Fast, unsafe version.
Using this requires that the two paths are pre-resolved from either a previous call
to CopyPropertyValue (or GetPropertyValue/SetPropertyValue) or 
FCachedPropertyPath::Resolve().
@param	InContainer			The container object to resolve the property path against
@param	InDestPropertyPath	The property path to copy to
@param	InSrcPropertyPath	The property path to copy from
@return true if the copy was successful
```

<a id="sym-1513129"></a>

## PropertyPathHelpers::FindFieldNameAndArrayIndex

Source/Runtime/PropertyPath/Public/PropertyPathHelpers.h, строка 605 · prototype

```
void PropertyPathHelpers::FindFieldNameAndArrayIndex(int32 InCount,const TCHAR * InString,int32 & OutCount,const TCHAR ** OutPropertyName,int32 & OutArrayIndex)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512976)

Комментарий исходника

```
Parses a property path segment name of the form PropertyName[OptionalArrayIndex]
@param	InCount			The length of the input string
@param	InString        The Input string to parse
@param	OutCount		The length of the resulting property name string
@param   OutPropertyName The string storing the name of the property
@param	OutArrayIndex	The resulting array index, if any
```

<a id="sym-1513130"></a>

## PropertyPathHelpers::PerformArrayOperation

Source/Runtime/PropertyPath/Public/PropertyPathHelpers.h, строка 614 · prototype

```
bool PropertyPathHelpers::PerformArrayOperation(UObject * InContainer,const FString & InPropertyPath,TFunctionRef<bool (FScriptArrayHelper &,int32)> InOperation)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512997)

Комментарий исходника

```
Perform the specified operation on the array referenced by the property path
@param	InContainer		The container object to resolve the property path against
@param	InPropertyPath	The property path string
@param	InOperation		The operation to perform. The function will receive a script array helper and an index (if the path specified one).
@return true if the operation was successful
```

<a id="sym-1513131"></a>

## PropertyPathHelpers::PerformArrayOperation

Source/Runtime/PropertyPath/Public/PropertyPathHelpers.h, строка 623 · prototype

```
bool PropertyPathHelpers::PerformArrayOperation(UObject * InContainer,const FCachedPropertyPath & InPropertyPath,TFunctionRef<bool (FScriptArrayHelper &,int32)> InOperation)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512998)

Комментарий исходника

```
Perform the specified operation on the array referenced by the property path
@param	InContainer		The container object to resolve the property path against
@param	InPropertyPath	The property path
@param	InOperation		The operation to perform. The function will receive a script array helper and an index (if the path specified one).
@return true if the operation was successful
```

<a id="sym-1513132"></a>

## PropertyPathHelpersInternal::FPropertyPathResolver::~FPropertyPathResolver

Source/Runtime/PropertyPath/Public/PropertyPathHelpers.h, строка 633 · prototype

```
PropertyPathHelpersInternal::FPropertyPathResolver::~FPropertyPathResolver()
```

Явное объявление · строки 633–633

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1513133"></a>

## PropertyPathHelpersInternal::FPropertyPathResolver::Resolve

Source/Runtime/PropertyPath/Public/PropertyPathHelpers.h, строка 641 · prototype

```
bool PropertyPathHelpersInternal::FPropertyPathResolver::Resolve(void * InContainer,const FCachedPropertyPath & InPropertyPath)
```

Явное объявление · строки 641–641

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1513134"></a>

## PropertyPathHelpersInternal::FPropertyPathResolver::Resolve

Source/Runtime/PropertyPath/Public/PropertyPathHelpers.h, строка 642 · prototype

```
bool PropertyPathHelpersInternal::FPropertyPathResolver::Resolve(UObject * InContainer,const FCachedPropertyPath & InPropertyPath)
```

Явное объявление · строки 642–642

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1513135"></a>

## PropertyPathHelpersInternal::FPropertyStructView::FPropertyStructView

Source/Runtime/PropertyPath/Public/PropertyPathHelpers.h, строка 648 · function

```
PropertyPathHelpersInternal::FPropertyStructView::FPropertyStructView(const UScriptStruct * InScriptStruct,const uint8 * InMemory)
```

AST · строки 648–652

```
649 Инициализирует — : ScriptStruct(InScriptStruct) , Memory(InMemory)
651 Пустое тело функции.
```

<a id="sym-1513136"></a>

## PropertyPathHelpersInternal::TPropertyPathResolver::Resolve

Source/Runtime/PropertyPath/Public/PropertyPathHelpers.h, строка 662 · function

```
bool PropertyPathHelpersInternal::TPropertyPathResolver::Resolve(void * InContainer,const FCachedPropertyPath & InPropertyPath)
```

AST · строки 662–665

```
664 Возвращает static_cast<DerivedType*>(this)->template Resolve_Impl<void>(InContainer, InPropertyPath)
```

<a id="sym-1513137"></a>

## PropertyPathHelpersInternal::TPropertyPathResolver::Resolve

Source/Runtime/PropertyPath/Public/PropertyPathHelpers.h, строка 667 · function

```
bool PropertyPathHelpersInternal::TPropertyPathResolver::Resolve(UObject * InContainer,const FCachedPropertyPath & InPropertyPath)
```

AST · строки 667–670

```
669 Возвращает static_cast<DerivedType*>(this)->template Resolve_Impl<UObject>(InContainer, InPropertyPath)
```

<a id="sym-1513138"></a>

## PropertyPathHelpersInternal::GetFirstParamProperty

Source/Runtime/PropertyPath/Public/PropertyPathHelpers.h, строка 674 · prototype

```
FProperty * PropertyPathHelpersInternal::GetFirstParamProperty(UFunction * InFunction)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512926)

Комментарий исходника

```
Find the first param that isnt a return property for the specified function
```

<a id="sym-1513139"></a>

## PropertyPathHelpersInternal::CallParentSetters

Source/Runtime/PropertyPath/Public/PropertyPathHelpers.h, строка 677 · prototype

```
void PropertyPathHelpersInternal::CallParentSetters(const FCachedPropertyPath & InPropertyPath)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512927)

Комментарий исходника

```
Helper function used to call parent setters, used when modifying elements without setters in a struct that has one
```

<a id="sym-1513140"></a>

## PropertyPathHelpersInternal::CallParentGetters

Source/Runtime/PropertyPath/Public/PropertyPathHelpers.h, строка 684 · prototype

```
void PropertyPathHelpersInternal::CallParentGetters(void * OutValue,const FCachedPropertyPath & InPropertyPath,const void * InPropertyAddress)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512928)

Комментарий исходника

```
Helper function used to call parent getters, used when modifying elements without getters in a struct that has one 

@return True if a parent getter was called.
```

<a id="sym-1513141"></a>

## PropertyPathHelpersInternal::FCallGetterFunctionHelper::CallGetterFunction

Source/Runtime/PropertyPath/Public/PropertyPathHelpers.h, строка 690 · function

```
bool PropertyPathHelpersInternal::FCallGetterFunctionHelper::CallGetterFunction(ContainerType * InContainer,UFunction * InFunction,T & OutValue)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 690–694

```
693 Возвращает false
```

<a id="sym-1513142"></a>

## PropertyPathHelpersInternal::FCallGetterFunctionHelper::CallGetterFunction

Source/Runtime/PropertyPath/Public/PropertyPathHelpers.h, строка 701 · function

```
bool PropertyPathHelpersInternal::FCallGetterFunctionHelper::CallGetterFunction(UObject * InContainer,UFunction * InFunction,T & OutValue)
```

AST · строки 701–734

```
704 Если ( InFunction->NumParms == 1 )
707   Объявляет — FProperty* ReturnProperty = nullptr;
708   Цикл — for (TFieldIterator<FProperty> It(InFunction); It; ++It)
710     Если (It->PropertyFlags & CPF_Parm)
712       Записывает в ReturnProperty значение *It
713       Выходит из ближайшего цикла или switch — break;
718   Если ( ReturnProperty && ReturnProperty->PropertyFlags & (CPF_ReturnParm | CPF_OutParm) )
721     Если ( IsConcreteTypeCompatibleWithReflectedType<T>(ReturnProperty) )
724       Если ( PropertySizesMatch<T>(ReturnProperty) && !InContainer->IsUnreachable() )
726         Вызывает InContainer->ProcessEvent(InFunction, &OutValue)
727         Возвращает true
733 Возвращает false
```

<a id="sym-1513143"></a>

## PropertyPathHelpersInternal::FGetValueHelper::GetValue

Source/Runtime/PropertyPath/Public/PropertyPathHelpers.h, строка 741 · function

```
bool PropertyPathHelpersInternal::FGetValueHelper::GetValue(ContainerType * InContainer,const FCachedPropertyPath & InPropertyPath,T & OutValue,FProperty * & OutProperty)
```

AST · строки 741–768

```
743 Объявляет — const FPropertyPathSegment& LastSegment = InPropertyPath.GetLastSegment();
744 Объявляет — int32 ArrayIndex = LastSegment.GetArrayIndex();
745 Объявляет — FProperty* Property = CastFieldChecked<FProperty>(LastSegment.GetField().ToField());
748 Если ( IsConcreteTypeCompatibleWithReflectedType<T>(Property) )
750   Записывает в ArrayIndex значение ArrayIndex == INDEX_NONE ? 0 : ArrayIndex
751   Если (PropertySizesMatch<T>(Property) && ArrayIndex < Property->ArrayDim)
753     Если (Property->HasGetter())
755       Вызывает Property->CallGetter(InContainer, &OutValue)
757     Иначе
757       Если (void* Address = Property->ContainerPtrToValuePtr<T>(InContainer, ArrayIndex))
759         Вызывает InPropertyPath.ResolveLeaf(Address)
760         Вызывает CallParentGetters(&OutValue, InPropertyPath, Address)
762     Записывает в OutProperty значение Property
763     Возвращает true
767 Возвращает false
```

<a id="sym-1513144"></a>

## PropertyPathHelpersInternal::FGetValueHelper::GetValue

Source/Runtime/PropertyPath/Public/PropertyPathHelpers.h, строка 775 · function

```
bool PropertyPathHelpersInternal::FGetValueHelper::GetValue(ContainerType * InContainer,const FCachedPropertyPath & InPropertyPath,T (& OutValue)[N],FProperty * & OutProperty)
```

AST · строки 775–796

```
777 Объявляет — const FPropertyPathSegment& LastSegment = InPropertyPath.GetLastSegment();
778 Объявляет — FProperty* Property = CastFieldChecked<FProperty>(LastSegment.GetField().ToField());
781 Если ( IsConcreteTypeCompatibleWithReflectedType<T>(Property) )
783   Если ( PropertySizesMatch<T>(Property) && Property->ArrayDim == N )
785     Если (void* Address = Property->ContainerPtrToValuePtr<T>(InContainer))
787       Вызывает InPropertyPath.ResolveLeaf(Address)
788       Вызывает Property->CopyCompleteValue(&OutValue, Address)
789       Записывает в OutProperty значение Property
790       Возвращает true
795 Возвращает true
```

<a id="sym-1513145"></a>

## PropertyPathHelpersInternal::FGetValueHelper::GetValue

Source/Runtime/PropertyPath/Public/PropertyPathHelpers.h, строка 803 · function

```
bool PropertyPathHelpersInternal::FGetValueHelper::GetValue(ContainerType * InContainer,const FCachedPropertyPath & InPropertyPath,bool & OutValue,FProperty * & OutProperty)
```

AST · строки 803–827

```
805 Объявляет — const FPropertyPathSegment& LastSegment = InPropertyPath.GetLastSegment();
806 Объявляет — int32 ArrayIndex = LastSegment.GetArrayIndex();
807 Объявляет — FProperty* Property = CastFieldChecked<FProperty>(LastSegment.GetField().ToField());
810 Если ( IsConcreteTypeCompatibleWithReflectedType<bool>(Property) )
812   Записывает в ArrayIndex значение ArrayIndex == INDEX_NONE ? 0 : ArrayIndex
813   Если ( PropertySizesMatch<bool>(Property) && ArrayIndex < Property->ArrayDim )
815     Если (void* Address = Property->ContainerPtrToValuePtr<bool>(InContainer, ArrayIndex))
817       Вызывает InPropertyPath.ResolveLeaf(Address)
818       Объявляет — FBoolProperty* BoolProperty = CastFieldChecked<FBoolProperty>(LastSegment.GetField().ToField());
819       Записывает в OutValue значение BoolProperty->GetPropertyValue(Address)
820       Записывает в OutProperty значение Property
821       Возвращает true
826 Возвращает false
```

<a id="sym-1513146"></a>

## PropertyPathHelpersInternal::GetValue

Source/Runtime/PropertyPath/Public/PropertyPathHelpers.h, строка 839 · function

```
bool PropertyPathHelpersInternal::GetValue(ContainerType * InContainer,const FCachedPropertyPath & InPropertyPath,FProperty * & OutProperty,T & OutValue)
```

AST · строки 839–902

```
841 Объявляет — const FPropertyPathSegment& LastSegment = InPropertyPath.GetLastSegment();
842 Объявляет — int32 ArrayIndex = LastSegment.GetArrayIndex();
843 Объявляет — FFieldVariant Field = LastSegment.GetField();
846 Если ( FArrayProperty* ArrayProp = Field.Get<FArrayProperty>() )
850   Если (ArrayIndex != INDEX_NONE)
853     Объявляет — FScriptArrayHelper_InContainer ArrayHelper(ArrayProp, InContainer);
854     Если ( ArrayHelper.IsValidIndex(ArrayIndex) )
857       Если ( IsConcreteTypeCompatibleWithReflectedType<T>(ArrayProp->Inner) )
860         Если ( PropertySizesMatch<T>(ArrayProp->Inner) )
862           Если (void* Address = static_cast<void*>(ArrayHelper.GetRawPtr(ArrayIndex)))
864             Вызывает InPropertyPath.ResolveLeaf(Address)
865             Вызывает ArrayProp->Inner->CopySingleValue(&OutValue, Address)
866             Записывает в OutProperty значение ArrayProp->Inner
867             Возвращает true
873   Иначе
876     Если ( IsConcreteTypeCompatibleWithReflectedType<T>(ArrayProp) )
878       Если ( PropertySizesMatch<T>(ArrayProp) )
880         Если (void* Address = ArrayProp->ContainerPtrToValuePtr<T>(InContainer))
882           Вызывает InPropertyPath.ResolveLeaf(Address)
883           Вызывает ArrayProp->CopySingleValue(&OutValue, Address)
884           Записывает в OutProperty значение ArrayProp
885           Возвращает true
891 Иначе
891   Если (UFunction* Function = Field.Get<UFunction>())
893     Вызывает InPropertyPath.ResolveLeaf(Function)
894     Возвращает FCallGetterFunctionHelper<T, ContainerType>::CallGetterFunction(InContainer, Function, OutValue)
896   Иначе
896     Если (FProperty* Property = Field.Get<FProperty>())
898       Возвращает FGetValueHelper<T, ContainerType>::GetValue(InContainer, InPropertyPath, OutValue, OutProperty)
901 Возвращает false
```

<a id="sym-1513147"></a>

## PropertyPathHelpersInternal::FInternalGetterResolver::FInternalGetterResolver

Source/Runtime/PropertyPath/Public/PropertyPathHelpers.h, строка 907 · function

```
PropertyPathHelpersInternal::FInternalGetterResolver::FInternalGetterResolver(T & InValue,FProperty * & InOutProperty)
```

AST · строки 907–911

```
908 Инициализирует — : Value(InValue) , Property(InOutProperty)
910 Пустое тело функции.
```

<a id="sym-1513148"></a>

## PropertyPathHelpersInternal::FInternalGetterResolver::Resolve_Impl

Source/Runtime/PropertyPath/Public/PropertyPathHelpers.h, строка 914 · function

```
bool PropertyPathHelpersInternal::FInternalGetterResolver::Resolve_Impl(ContainerType * InContainer,const FCachedPropertyPath & InPropertyPath)
```

AST · строки 914–917

```
916 Возвращает GetValue<T>(InContainer, InPropertyPath, Property, Value)
```

<a id="sym-1513149"></a>

## PropertyPathHelpersInternal::FCallSetterFunctionHelper::CallSetterFunction

Source/Runtime/PropertyPath/Public/PropertyPathHelpers.h, строка 927 · function

```
bool PropertyPathHelpersInternal::FCallSetterFunctionHelper::CallSetterFunction(ContainerType * InContainer,UFunction * InFunction,const T & InValue)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 927–931

```
930 Возвращает false
```

<a id="sym-1513150"></a>

## PropertyPathHelpersInternal::FCallSetterFunctionHelper::CallSetterFunction

Source/Runtime/PropertyPath/Public/PropertyPathHelpers.h, строка 938 · function

```
bool PropertyPathHelpersInternal::FCallSetterFunctionHelper::CallSetterFunction(UObject * InContainer,UFunction * InFunction,const T & InValue)
```

AST · строки 938–975

```
941 Если ( InFunction->NumParms == 1 && InFunction->GetReturnProperty() == nullptr )
944   Если ( FProperty* ParamProperty = GetFirstParamProperty(InFunction) )
946     Если (std::is_same<FPropertyStructView, T>::value)
948       Объявляет — const FPropertyStructView& InStuctView = static_cast<const FPropertyStructView&>(InValue);
951       Если (ParamProperty->GetElementSize() == InStuctView.ScriptStruct->GetStructureSize() && !InContainer->IsUnreachable())
953         Вызывает InContainer->ProcessEvent(InFunction, const_cast<uint8*>(InStuctView.Memory))
954         Возвращает true
958     Иначе
958       Если ( IsConcreteTypeCompatibleWithReflectedType<T>(ParamProperty) )
961         Если ( PropertySizesMatch<T>(ParamProperty) && !InContainer->IsUnreachable() )
963           Вызывает InContainer->ProcessEvent(InFunction, const_cast<T*>(&InValue))
964           Возвращает true
969 Иначе
974 Возвращает false
```

<a id="sym-1513151"></a>

## PropertyPathHelpersInternal::FSetValueHelper::SetValue

Source/Runtime/PropertyPath/Public/PropertyPathHelpers.h, строка 982 · function

```
bool PropertyPathHelpersInternal::FSetValueHelper::SetValue(ContainerType * InContainer,const FCachedPropertyPath & InPropertyPath,const T & InValue)
```

AST · строки 982–1031

```
984 Объявляет — const FPropertyPathSegment& LastSegment = InPropertyPath.GetLastSegment();
985 Объявляет — int32 ArrayIndex = LastSegment.GetArrayIndex();
986 Объявляет — FProperty* Property = CastFieldChecked<FProperty>(LastSegment.GetField().ToField());
988 Если (std::is_same<FPropertyStructView, T>::value)
990   Объявляет — const FPropertyStructView& InStuctView = static_cast<const FPropertyStructView&>(InValue);
993   Записывает в ArrayIndex значение ArrayIndex == INDEX_NONE ? 0 : ArrayIndex
994   Если ( Property->GetElementSize() == InStuctView.ScriptStruct->GetStructureSize() && ArrayIndex < Property->ArrayDim)
996     Если (Property->HasSetter())
998       Вызывает Property->CallSetter(InContainer, InStuctView.Memory)
1000     Иначе
1000       Если (void* Address = Property->ContainerPtrToValuePtr<void>(InContainer, ArrayIndex))
1002         Вызывает InPropertyPath.ResolveLeaf(Address)
1003         Вызывает Property->CopySingleValue(Address, InStuctView.Memory)
1004         Вызывает CallParentSetters(InPropertyPath)
1006     Возвращает true
1010 Иначе
1010   Если ( IsConcreteTypeCompatibleWithReflectedType<T>(Property) )
1013     Записывает в ArrayIndex значение ArrayIndex == INDEX_NONE ? 0 : ArrayIndex
1014     Если ( PropertySizesMatch<T>(Property) && ArrayIndex < Property->ArrayDim )
1016       Если (Property->HasSetter())
1018         Вызывает Property->CallSetter(InContainer, &InValue)
1020       Иначе
1020         Если (void* Address = Property->ContainerPtrToValuePtr<T>(InContainer, ArrayIndex))
1022           Вызывает InPropertyPath.ResolveLeaf(Address)
1023           Вызывает Property->CopySingleValue(Address, &InValue)
1024           Вызывает CallParentSetters(InPropertyPath)
1026       Возвращает true
1030 Возвращает false
```

<a id="sym-1513152"></a>

## PropertyPathHelpersInternal::FSetValueHelper::SetValue

Source/Runtime/PropertyPath/Public/PropertyPathHelpers.h, строка 1038 · function

```
bool PropertyPathHelpersInternal::FSetValueHelper::SetValue(ContainerType * InContainer,const FCachedPropertyPath & InPropertyPath,const T (& InValue)[N])
```

AST · строки 1038–1059

```
1040 Объявляет — const FPropertyPathSegment& LastSegment = InPropertyPath.GetLastSegment();
1041 Объявляет — FProperty* Property = CastFieldChecked<FProperty>(LastSegment.GetField().ToField());
1044 Если ( IsConcreteTypeCompatibleWithReflectedType<T>(Property) )
1047   Если ( PropertySizesMatch<T>(Property) && Property->ArrayDim == N )
1049     Если (void* Address = Property->ContainerPtrToValuePtr<T>(InContainer))
1051       Вызывает InPropertyPath.ResolveLeaf(Address)
1052       Вызывает Property->CopyCompleteValue(Address, &InValue)
1053       Возвращает true
1058 Возвращает false
```

<a id="sym-1513153"></a>

## PropertyPathHelpersInternal::FSetValueHelper::SetValue

Source/Runtime/PropertyPath/Public/PropertyPathHelpers.h, строка 1066 · function

```
bool PropertyPathHelpersInternal::FSetValueHelper::SetValue(ContainerType * InContainer,const FCachedPropertyPath & InPropertyPath,const bool & InValue)
```

AST · строки 1066–1100

```
1068 Объявляет — const FPropertyPathSegment& LastSegment = InPropertyPath.GetLastSegment();
1069 Объявляет — int32 ArrayIndex = LastSegment.GetArrayIndex();
1070 Объявляет — FProperty* Property = CastFieldChecked<FProperty>(LastSegment.GetField().ToField());
1073 Если ( IsConcreteTypeCompatibleWithReflectedType<bool>(Property) )
1076   Записывает в ArrayIndex значение ArrayIndex == INDEX_NONE ? 0 : ArrayIndex
1077   Если ( PropertySizesMatch<bool>(Property) && ArrayIndex < Property->ArrayDim )
1079     Если (void* Address = Property->ContainerPtrToValuePtr<bool>(InContainer, ArrayIndex))
1081       Вызывает InPropertyPath.ResolveLeaf(Address)
1083       Если (Property->HasSetter())
1086         Вызывает Property->CallSetter(InContainer, &InValue)
1088       Иначе
1090         Объявляет — FBoolProperty* BoolProperty = CastFieldChecked<FBoolProperty>(Property);
1091         Вызывает BoolProperty->SetPropertyValue(InPropertyPath.GetCachedAddress(), InValue)
1092         Вызывает CallParentSetters(InPropertyPath)
1094       Возвращает true
1099 Возвращает false
```

<a id="sym-1513154"></a>

## PropertyPathHelpersInternal::SetValue

Source/Runtime/PropertyPath/Public/PropertyPathHelpers.h, строка 1112 · function

```
bool PropertyPathHelpersInternal::SetValue(ContainerType * InContainer,const FCachedPropertyPath & InPropertyPath,const T & InValue)
```

AST · строки 1112–1196

```
1114 Объявляет — const FPropertyPathSegment& LastSegment = InPropertyPath.GetLastSegment();
1115 Объявляет — int32 ArrayIndex = LastSegment.GetArrayIndex();
1116 Объявляет — FFieldVariant Field = LastSegment.GetField();
1119 Если ( FArrayProperty* ArrayProp = Field.Get<FArrayProperty>() )
1123   Если (ArrayIndex != INDEX_NONE)
1126     Объявляет — FScriptArrayHelper_InContainer ArrayHelper(ArrayProp, InContainer);
1127     Если ( ArrayHelper.IsValidIndex(ArrayIndex) )
1129       Если (std::is_same<FPropertyStructView, T>::value)
1131         Объявляет — const FPropertyStructView& InStuctView = static_cast<const FPropertyStructView&>(InValue);
1134         Если (ArrayProp->Inner->GetElementSize() == InStuctView.ScriptStruct->GetStructureSize())
1136           Если (void* Address = static_cast<void*>(ArrayHelper.GetRawPtr(ArrayIndex)))
1138             Вызывает InPropertyPath.ResolveLeaf(Address)
1139             Вызывает ArrayProp->Inner->CopySingleValue(Address, InStuctView.Memory)
1140             Возвращает true
1144       Иначе
1147         Если (IsConcreteTypeCompatibleWithReflectedType<T>(ArrayProp->Inner))
1150           Если (PropertySizesMatch<T>(ArrayProp->Inner))
1152             Если (void* Address = static_cast<void*>(ArrayHelper.GetRawPtr(ArrayIndex)))
1154               Вызывает InPropertyPath.ResolveLeaf(Address)
1155               Вызывает ArrayProp->Inner->CopySingleValue(Address, &InValue)
1156               Возвращает true
1163   Иначе
1167     Если (!std::is_same<FPropertyStructView, T>::value)
1169       Если (IsConcreteTypeCompatibleWithReflectedType<T>(ArrayProp))
1172         Если (PropertySizesMatch<T>(ArrayProp))
1174           Если (void* Address = ArrayProp->ContainerPtrToValuePtr<T>(InContainer))
1176             Вызывает InPropertyPath.ResolveLeaf(Address)
1177             Вызывает ArrayProp->CopySingleValue(Address, &InValue)
1178             Возвращает true
1185 Иначе
1185   Если (UFunction* Function = Field.Get<UFunction>())
1187     Вызывает InPropertyPath.ResolveLeaf(Function)
1188     Возвращает FCallSetterFunctionHelper<T, ContainerType>::CallSetterFunction(InContainer, Function, InValue)
1190   Иначе
1190     Если (FProperty* Property = Field.Get<FProperty>())
1192       Возвращает FSetValueHelper<T, ContainerType>::SetValue(InContainer, InPropertyPath, InValue)
1195 Возвращает false
```

<a id="sym-1513155"></a>

## PropertyPathHelpersInternal::FInternalSetterResolver::FInternalSetterResolver

Source/Runtime/PropertyPath/Public/PropertyPathHelpers.h, строка 1201 · function

```
PropertyPathHelpersInternal::FInternalSetterResolver::FInternalSetterResolver(const T & InValueToSet)
```

AST · строки 1201–1204

```
1202 Инициализирует — : Value(InValueToSet)
1203 Пустое тело функции.
```

<a id="sym-1513156"></a>

## PropertyPathHelpersInternal::FInternalSetterResolver::Resolve_Impl

Source/Runtime/PropertyPath/Public/PropertyPathHelpers.h, строка 1207 · function

```
bool PropertyPathHelpersInternal::FInternalSetterResolver::Resolve_Impl(ContainerType * InContainer,const FCachedPropertyPath & InPropertyPath)
```

AST · строки 1207–1210

```
1209 Возвращает SetValue<T>(InContainer, InPropertyPath, Value)
```

<a id="sym-1513157"></a>

## PropertyPathHelpersInternal::ResolvePropertyPath

Source/Runtime/PropertyPath/Public/PropertyPathHelpers.h, строка 1222 · prototype

```
bool PropertyPathHelpersInternal::ResolvePropertyPath(UObject * InContainer,const FCachedPropertyPath & InPropertyPath,FPropertyPathResolver & InResolver)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512923)

Комментарий исходника

```
Resolve a property path using the specified resolver 
@param	InContainer		The containing object to iterate against
@param	InPropertyPath	The property path to iterate
@param	InResolver		The visitor to use
@return true if the iteration completed successfully
```

<a id="sym-1513158"></a>

## PropertyPathHelpersInternal::ResolvePropertyPath

Source/Runtime/PropertyPath/Public/PropertyPathHelpers.h, строка 1232 · prototype

```
bool PropertyPathHelpersInternal::ResolvePropertyPath(void * InContainer,UStruct * InStruct,const FCachedPropertyPath & InPropertyPath,FPropertyPathResolver & InResolver)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512925)

Комментарий исходника

```
Resolve a property path using the specified resolver 
@param	InContainer		The containing object/structure to iterate against
@param	InStruct		The structure type that InContainer points to
@param	InPropertyPath	The property path to iterate
@param	InResolver		The visitor to use
@return true if the iteration completed successfully
```

<a id="sym-1513159"></a>

## PropertyPathHelpersInternal::ResolvePropertyPath

Source/Runtime/PropertyPath/Public/PropertyPathHelpers.h, строка 1241 · prototype

```
bool PropertyPathHelpersInternal::ResolvePropertyPath(UObject * InContainer,const FString & InPropertyPath,FPropertyPathResolver & InResolver)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512922)

Комментарий исходника

```
Resolve a property path using the specified resolver 
@param	InContainer		The containing object to iterate against
@param	InPropertyPath	The property path to iterate
@param	InResolver		The resolver to use
@return true if the iteration completed successfully
```

<a id="sym-1513160"></a>

## PropertyPathHelpersInternal::ResolvePropertyPath

Source/Runtime/PropertyPath/Public/PropertyPathHelpers.h, строка 1251 · prototype

```
bool PropertyPathHelpersInternal::ResolvePropertyPath(void * InContainer,UStruct * InStruct,const FString & InPropertyPath,FPropertyPathResolver & InResolver)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512924)

Комментарий исходника

```
Resolve a property path using the specified resolver 
@param	InContainer		The containing object/structure to iterate against
@param	InStruct		The structure type that InContainer points to
@param	InPropertyPath	The property path to iterate
@param	InResolver		The resolver to use
@return true if the iteration completed successfully
```

<a id="sym-1513161"></a>

## PropertyPathHelpersInternal::FGetValueFastHelper::GetValue

Source/Runtime/PropertyPath/Public/PropertyPathHelpers.h, строка 1257 · function

```
bool PropertyPathHelpersInternal::FGetValueFastHelper::GetValue(const FCachedPropertyPath & InPropertyPath,T & OutValue,FProperty * & OutProperty)
```

AST · строки 1257–1283

```
1259 Объявляет — const FPropertyPathSegment& LastSegment = InPropertyPath.GetLastSegment();
1260 Записывает в OutProperty значение CastFieldChecked<FProperty>(LastSegment.GetField().ToField())
1261 Объявляет — FArrayProperty* ArrayProp = CastField<FArrayProperty>(OutProperty);
1262 Если ( ArrayProp && LastSegment.GetArrayIndex() != INDEX_NONE )
1264   Если (IsConcreteTypeCompatibleWithReflectedType<T>(ArrayProp->Inner))
1266     Вызывает ArrayProp->Inner->CopySingleValue(&OutValue, InPropertyPath.GetCachedAddress())
1267     Возвращает true
1270 Иначе
1270   Если (IsConcreteTypeCompatibleWithReflectedType<T>(OutProperty))
1272     Если (OutProperty->HasGetter())
1274       Вызывает OutProperty->CallGetter(InPropertyPath.GetCachedContainer(), &OutValue)
1276     Иначе
1278       Вызывает CallParentGetters(&OutValue, InPropertyPath, InPropertyPath.GetCachedAddress())
1280     Возвращает true
1282 Возвращает false
```

<a id="sym-1513162"></a>

## PropertyPathHelpersInternal::FGetValueFastHelper::GetValue

Source/Runtime/PropertyPath/Public/PropertyPathHelpers.h, строка 1290 · function

```
bool PropertyPathHelpersInternal::FGetValueFastHelper::GetValue(const FCachedPropertyPath & InPropertyPath,T (& OutValue)[N],FProperty * & OutProperty)
```

AST · строки 1290–1300

```
1292 Объявляет — const FPropertyPathSegment& LastSegment = InPropertyPath.GetLastSegment();
1293 Записывает в OutProperty значение CastFieldChecked<FProperty>(LastSegment.GetField().ToField())
1294 Если (IsConcreteTypeCompatibleWithReflectedType<T>(OutProperty))
1296   Вызывает OutProperty->CopyCompleteValue(&OutValue, InPropertyPath.GetCachedAddress())
1297   Возвращает true
1299 Возвращает false
```

<a id="sym-1513163"></a>

## PropertyPathHelpersInternal::GetValueFast

Source/Runtime/PropertyPath/Public/PropertyPathHelpers.h, строка 1312 · function

```
bool PropertyPathHelpersInternal::GetValueFast(ContainerType * InContainer,const FCachedPropertyPath & InPropertyPath,T & OutValue,FProperty * & OutProperty)
```

AST · строки 1312–1324

```
1314 Если (InPropertyPath.GetCachedFunction())
1316   Возвращает FCallGetterFunctionHelper<T, ContainerType>::CallGetterFunction(InContainer, InPropertyPath.GetCachedFunction(), OutValue)
1318 Иначе
1318   Если (InPropertyPath.GetCachedAddress())
1320     Возвращает FGetValueFastHelper<T>::GetValue(InPropertyPath, OutValue, OutProperty)
1323 Возвращает false
```

<a id="sym-1513164"></a>

## PropertyPathHelpersInternal::FSetValueFastHelper::SetValue

Source/Runtime/PropertyPath/Public/PropertyPathHelpers.h, строка 1330 · function

```
bool PropertyPathHelpersInternal::FSetValueFastHelper::SetValue(const FCachedPropertyPath & InPropertyPath,const T & InValue)
```

AST · строки 1330–1388

```
1332 Объявляет — const FPropertyPathSegment& LastSegment = InPropertyPath.GetLastSegment();
1333 Объявляет — FProperty* Property = CastFieldChecked<FProperty>(LastSegment.GetField().ToField());
1334 Объявляет — FArrayProperty* ArrayProp = CastField<FArrayProperty>(Property);
1336 Объявляет — const void* Value = nullptr;
1337 Если (std::is_same<FPropertyStructView, T>::value)
1339   Объявляет — const FPropertyStructView& InStuctView = static_cast<const FPropertyStructView&>(InValue);
1340   Записывает в Value значение static_cast<const void*>(InStuctView.Memory)
1342 Иначе
1344   Записывает в Value значение &InValue
1347 Объявляет — auto IsPropertyCompatible = [](FProperty* InProperty) { if constexpr (!std::is_same<FPropertyStructView, T>::value) { if (!IsConcreteTypeCompatibleWithReflectedType<T>(InProperty)) { return false; } } return true; };
1360 Если ( ArrayProp && LastSegment.GetArrayIndex() != INDEX_NONE )
1362   Если (!IsPropertyCompatible(ArrayProp->Inner))
1364     Возвращает false
1367   Вызывает ArrayProp->Inner->CopySingleValue(InPropertyPath.GetCachedAddress(), Value)
1368   Возвращает true
1370 Иначе
1372   Если (!IsPropertyCompatible(Property))
1374     Возвращает false
1377   Если (Property->HasSetter())
1379     Вызывает Property->CallSetter(InPropertyPath.GetCachedContainer(), Value)
1381   Иначе
1383     Вызывает Property->CopySingleValue(InPropertyPath.GetCachedAddress(), Value)
1384     Вызывает CallParentSetters(InPropertyPath)
1386   Возвращает true
```

<a id="sym-1513165"></a>

## PropertyPathHelpersInternal::FSetValueFastHelper::SetValue::__anon4de514020202

Source/Runtime/PropertyPath/Public/PropertyPathHelpers.h, строка 1348 · function

```
PropertyPathHelpersInternal::FSetValueFastHelper::SetValue::__anon4de514020202(FProperty* InProperty)
```

Лямбда AST · строки 1348–1358

```
1347 Захват лямбды — []
1349 Если (!std::is_same<FPropertyStructView, T>::value)
1351   Если (!IsConcreteTypeCompatibleWithReflectedType<T>(InProperty))
1353     Возвращает false
1357 Возвращает true
```

<a id="sym-1513166"></a>

## PropertyPathHelpersInternal::FSetValueFastHelper::SetValue

Source/Runtime/PropertyPath/Public/PropertyPathHelpers.h, строка 1395 · function

```
bool PropertyPathHelpersInternal::FSetValueFastHelper::SetValue(const FCachedPropertyPath & InPropertyPath,const T (& InValue)[N])
```

AST · строки 1395–1405

```
1397 Объявляет — const FPropertyPathSegment& LastSegment = InPropertyPath.GetLastSegment();
1398 Объявляет — FProperty* Property = CastFieldChecked<FProperty>(LastSegment.GetField().ToField());
1399 Если (IsConcreteTypeCompatibleWithReflectedType<T>(Property))
1401   Вызывает Property->CopyCompleteValue(InPropertyPath.GetCachedAddress(), &InValue)
1402   Возвращает true
1404 Возвращает false
```

<a id="sym-1513167"></a>

## PropertyPathHelpersInternal::FSetValueFastHelper::SetValue

Source/Runtime/PropertyPath/Public/PropertyPathHelpers.h, строка 1412 · function

```
bool PropertyPathHelpersInternal::FSetValueFastHelper::SetValue(const FCachedPropertyPath & InPropertyPath,const bool & InValue)
```

AST · строки 1412–1441

```
1414 Объявляет — const FPropertyPathSegment& LastSegment = InPropertyPath.GetLastSegment();
1415 Объявляет — FProperty* Property = CastFieldChecked<FProperty>(LastSegment.GetField().ToField());
1416 Объявляет — FArrayProperty* ArrayProp = CastField<FArrayProperty>(Property);
1417 Если ( ArrayProp && LastSegment.GetArrayIndex() != INDEX_NONE )
1419   Если (IsConcreteTypeCompatibleWithReflectedType<bool>(ArrayProp->Inner))
1421     Вызывает ArrayProp->Inner->CopySingleValue(InPropertyPath.GetCachedAddress(), &InValue)
1422     Возвращает true
1425 Иначе
1425   Если (IsConcreteTypeCompatibleWithReflectedType<bool>(Property))
1427     Если (Property->HasSetter())
1430       Вызывает Property->CallSetter(InPropertyPath.GetCachedContainer(), &InValue)
1432     Иначе
1434       Объявляет — FBoolProperty* BoolProperty = CastFieldChecked<FBoolProperty>(Property);
1435       Вызывает BoolProperty->SetPropertyValue(InPropertyPath.GetCachedAddress(), InValue)
1436       Вызывает CallParentSetters(InPropertyPath)
1438     Возвращает true
1440 Возвращает false
```

<a id="sym-1513168"></a>

## PropertyPathHelpersInternal::SetValueFast

Source/Runtime/PropertyPath/Public/PropertyPathHelpers.h, строка 1452 · function

```
bool PropertyPathHelpersInternal::SetValueFast(ContainerType * InContainer,const FCachedPropertyPath & InPropertyPath,const T & InValue)
```

AST · строки 1452–1464

```
1454 Если (InPropertyPath.GetCachedFunction())
1456   Возвращает FCallSetterFunctionHelper<T, ContainerType>::CallSetterFunction(InContainer, InPropertyPath.GetCachedFunction(), InValue)
1458 Иначе
1458   Если (InPropertyPath.GetCachedAddress())
1460     Возвращает FSetValueFastHelper<T>::SetValue(InPropertyPath, InValue)
1463 Возвращает false
```

<a id="sym-1513169"></a>

## IsConcreteTypeCompatibleWithReflectedType_Impl

Source/Runtime/PropertyPath/Public/PropertyTypeCompatibility.h, строка 17 · function

```
bool IsConcreteTypeCompatibleWithReflectedType_Impl(FProperty * Property)
```

AST · строки 17–25

```
19 Если ( FStructProperty* StructProperty = CastField<FStructProperty>(Property) )
21   Возвращает StructProperty->Struct == T::StaticStruct()
24 Возвращает false
```

<a id="sym-1513170"></a>

## IsConcreteTypeCompatibleWithReflectedType_Impl

Source/Runtime/PropertyPath/Public/PropertyTypeCompatibility.h, строка 28 · function

```
bool IsConcreteTypeCompatibleWithReflectedType_Impl(FProperty * Property)
```

AST · строки 28–31

```
30 Возвращает Property->GetClass() == FBoolProperty::StaticClass()
```

<a id="sym-1513171"></a>

## IsConcreteTypeCompatibleWithReflectedType_Impl

Source/Runtime/PropertyPath/Public/PropertyTypeCompatibility.h, строка 34 · function

```
bool IsConcreteTypeCompatibleWithReflectedType_Impl(FProperty * Property)
```

AST · строки 34–42

```
36 Если (FEnumProperty* EnumProperty = CastField<FEnumProperty>(Property))
38   Записывает в Property значение EnumProperty->GetUnderlyingProperty()
41 Возвращает Property->GetClass() == FInt8Property::StaticClass()
```

<a id="sym-1513172"></a>

## IsConcreteTypeCompatibleWithReflectedType_Impl

Source/Runtime/PropertyPath/Public/PropertyTypeCompatibility.h, строка 45 · function

```
bool IsConcreteTypeCompatibleWithReflectedType_Impl(FProperty * Property)
```

AST · строки 45–57

```
47 Если (FEnumProperty* EnumProperty = CastField<FEnumProperty>(Property))
49   Записывает в Property значение EnumProperty->GetUnderlyingProperty()
51 Иначе
51   Если (FBoolProperty* BoolProperty = CastField<FBoolProperty>(Property))
53     Возвращает !BoolProperty->IsNativeBool()
56 Возвращает Property->GetClass() == FByteProperty::StaticClass()
```

<a id="sym-1513173"></a>

## IsConcreteTypeCompatibleWithReflectedType_Impl

Source/Runtime/PropertyPath/Public/PropertyTypeCompatibility.h, строка 60 · function

```
bool IsConcreteTypeCompatibleWithReflectedType_Impl(FProperty * Property)
```

AST · строки 60–68

```
62 Если (FEnumProperty* EnumProperty = CastField<FEnumProperty>(Property))
64   Записывает в Property значение EnumProperty->GetUnderlyingProperty()
67 Возвращает Property->GetClass() == FInt16Property::StaticClass()
```

<a id="sym-1513174"></a>

## IsConcreteTypeCompatibleWithReflectedType_Impl

Source/Runtime/PropertyPath/Public/PropertyTypeCompatibility.h, строка 71 · function

```
bool IsConcreteTypeCompatibleWithReflectedType_Impl(FProperty * Property)
```

AST · строки 71–83

```
73 Если (FEnumProperty* EnumProperty = CastField<FEnumProperty>(Property))
75   Записывает в Property значение EnumProperty->GetUnderlyingProperty()
77 Иначе
77   Если (FBoolProperty* BoolProperty = CastField<FBoolProperty>(Property))
79     Возвращает !BoolProperty->IsNativeBool()
82 Возвращает Property->GetClass() == FUInt16Property::StaticClass()
```

<a id="sym-1513175"></a>

## IsConcreteTypeCompatibleWithReflectedType_Impl

Source/Runtime/PropertyPath/Public/PropertyTypeCompatibility.h, строка 86 · function

```
bool IsConcreteTypeCompatibleWithReflectedType_Impl(FProperty * Property)
```

AST · строки 86–94

```
88 Если (FEnumProperty* EnumProperty = CastField<FEnumProperty>(Property))
90   Записывает в Property значение EnumProperty->GetUnderlyingProperty()
93 Возвращает Property->GetClass() == FIntProperty::StaticClass()
```

<a id="sym-1513176"></a>

## IsConcreteTypeCompatibleWithReflectedType_Impl

Source/Runtime/PropertyPath/Public/PropertyTypeCompatibility.h, строка 97 · function

```
bool IsConcreteTypeCompatibleWithReflectedType_Impl(FProperty * Property)
```

AST · строки 97–109

```
99 Если (FEnumProperty* EnumProperty = CastField<FEnumProperty>(Property))
101   Записывает в Property значение EnumProperty->GetUnderlyingProperty()
103 Иначе
103   Если (FBoolProperty* BoolProperty = CastField<FBoolProperty>(Property))
105     Возвращает !BoolProperty->IsNativeBool()
108 Возвращает Property->GetClass() == FUInt32Property::StaticClass()
```

<a id="sym-1513177"></a>

## IsConcreteTypeCompatibleWithReflectedType_Impl

Source/Runtime/PropertyPath/Public/PropertyTypeCompatibility.h, строка 112 · function

```
bool IsConcreteTypeCompatibleWithReflectedType_Impl(FProperty * Property)
```

AST · строки 112–120

```
114 Если (FEnumProperty* EnumProperty = CastField<FEnumProperty>(Property))
116   Записывает в Property значение EnumProperty->GetUnderlyingProperty()
119 Возвращает Property->GetClass() == FInt64Property::StaticClass()
```

<a id="sym-1513178"></a>

## IsConcreteTypeCompatibleWithReflectedType_Impl

Source/Runtime/PropertyPath/Public/PropertyTypeCompatibility.h, строка 123 · function

```
bool IsConcreteTypeCompatibleWithReflectedType_Impl(FProperty * Property)
```

AST · строки 123–135

```
125 Если (FEnumProperty* EnumProperty = CastField<FEnumProperty>(Property))
127   Записывает в Property значение EnumProperty->GetUnderlyingProperty()
129 Иначе
129   Если (FBoolProperty* BoolProperty = CastField<FBoolProperty>(Property))
131     Возвращает !BoolProperty->IsNativeBool()
134 Возвращает Property->GetClass() == FUInt64Property::StaticClass()
```

<a id="sym-1513179"></a>

## IsConcreteTypeCompatibleWithReflectedType_Impl

Source/Runtime/PropertyPath/Public/PropertyTypeCompatibility.h, строка 138 · function

```
bool IsConcreteTypeCompatibleWithReflectedType_Impl(FProperty * Property)
```

AST · строки 138–141

```
140 Возвращает Property->GetClass() == FFloatProperty::StaticClass()
```

<a id="sym-1513180"></a>

## IsConcreteTypeCompatibleWithReflectedType_Impl

Source/Runtime/PropertyPath/Public/PropertyTypeCompatibility.h, строка 144 · function

```
bool IsConcreteTypeCompatibleWithReflectedType_Impl(FProperty * Property)
```

AST · строки 144–147

```
146 Возвращает Property->GetClass() == FDoubleProperty::StaticClass()
```

<a id="sym-1513181"></a>

## IsConcreteTypeCompatibleWithReflectedType_Impl

Source/Runtime/PropertyPath/Public/PropertyTypeCompatibility.h, строка 150 · function

```
bool IsConcreteTypeCompatibleWithReflectedType_Impl(FProperty * Property)
```

AST · строки 150–153

```
152 Возвращает Property->GetClass() == FTextProperty::StaticClass()
```

<a id="sym-1513182"></a>

## IsConcreteTypeCompatibleWithReflectedType_Impl

Source/Runtime/PropertyPath/Public/PropertyTypeCompatibility.h, строка 156 · function

```
bool IsConcreteTypeCompatibleWithReflectedType_Impl(FProperty * Property)
```

AST · строки 156–159

```
158 Возвращает Property->GetClass() == FStrProperty::StaticClass()
```

<a id="sym-1513183"></a>

## IsConcreteTypeCompatibleWithReflectedType_Impl

Source/Runtime/PropertyPath/Public/PropertyTypeCompatibility.h, строка 162 · function

```
bool IsConcreteTypeCompatibleWithReflectedType_Impl(FProperty * Property)
```

AST · строки 162–165

```
164 Возвращает Property->GetClass() == FNameProperty::StaticClass()
```

<a id="sym-1513184"></a>

## IsConcreteTypeCompatibleWithReflectedType_BuiltInStruct

Source/Runtime/PropertyPath/Public/PropertyTypeCompatibility.h, строка 168 · function

```
bool IsConcreteTypeCompatibleWithReflectedType_BuiltInStruct(FProperty * Property)
```

AST · строки 168–178

```
170 Объявляет — static const UScriptStruct* BuiltInStruct = TBaseStructure<T>::Get();
172 Если ( FStructProperty* StructProperty = CastField<FStructProperty>(Property) )
174   Возвращает StructProperty->Struct == BuiltInStruct
177 Возвращает false
```

<a id="sym-1513185"></a>

## IsConcreteTypeCompatibleWithReflectedType_Impl

Source/Runtime/PropertyPath/Public/PropertyTypeCompatibility.h, строка 181 · function

```
bool IsConcreteTypeCompatibleWithReflectedType_Impl(FProperty * Property)
```

AST · строки 181–184

```
183 Возвращает IsConcreteTypeCompatibleWithReflectedType_BuiltInStruct<FColor>(Property)
```

<a id="sym-1513186"></a>

## IsConcreteTypeCompatibleWithReflectedType_Impl

Source/Runtime/PropertyPath/Public/PropertyTypeCompatibility.h, строка 187 · function

```
bool IsConcreteTypeCompatibleWithReflectedType_Impl(FProperty * Property)
```

AST · строки 187–190

```
189 Возвращает IsConcreteTypeCompatibleWithReflectedType_BuiltInStruct<FLinearColor>(Property)
```

<a id="sym-1513187"></a>

## IsConcreteTypeCompatibleWithReflectedType_Impl

Source/Runtime/PropertyPath/Public/PropertyTypeCompatibility.h, строка 193 · function

```
bool IsConcreteTypeCompatibleWithReflectedType_Impl(FProperty * Property)
```

AST · строки 193–196

```
195 Возвращает IsConcreteTypeCompatibleWithReflectedType_BuiltInStruct<FVector2D>(Property)
```

<a id="sym-1513188"></a>

## IsConcreteTypeCompatibleWithReflectedType_Impl

Source/Runtime/PropertyPath/Public/PropertyTypeCompatibility.h, строка 199 · function

```
bool IsConcreteTypeCompatibleWithReflectedType_Impl(FProperty * Property)
```

AST · строки 199–202

```
201 Возвращает IsConcreteTypeCompatibleWithReflectedType_BuiltInStruct<FVector>(Property)
```

<a id="sym-1513189"></a>

## IsConcreteTypeCompatibleWithReflectedType_Impl

Source/Runtime/PropertyPath/Public/PropertyTypeCompatibility.h, строка 205 · function

```
bool IsConcreteTypeCompatibleWithReflectedType_Impl(FProperty * Property)
```

AST · строки 205–208

```
207 Возвращает IsConcreteTypeCompatibleWithReflectedType_BuiltInStruct<FRotator>(Property)
```

<a id="sym-1513190"></a>

## IsConcreteTypeCompatibleWithReflectedType_Impl

Source/Runtime/PropertyPath/Public/PropertyTypeCompatibility.h, строка 211 · function

```
bool IsConcreteTypeCompatibleWithReflectedType_Impl(FProperty * Property)
```

AST · строки 211–214

```
213 Возвращает IsConcreteTypeCompatibleWithReflectedType_BuiltInStruct<FQuat>(Property)
```

<a id="sym-1513191"></a>

## IsConcreteTypeCompatibleWithReflectedType_Impl

Source/Runtime/PropertyPath/Public/PropertyTypeCompatibility.h, строка 217 · function

```
bool IsConcreteTypeCompatibleWithReflectedType_Impl(FProperty * Property)
```

AST · строки 217–220

```
219 Возвращает IsConcreteTypeCompatibleWithReflectedType_BuiltInStruct<FTransform>(Property)
```

<a id="sym-1513192"></a>

## IsConcreteTypeCompatibleWithReflectedType_Impl

Source/Runtime/PropertyPath/Public/PropertyTypeCompatibility.h, строка 223 · function

```
bool IsConcreteTypeCompatibleWithReflectedType_Impl(FProperty * Property)
```

AST · строки 223–226

```
225 Возвращает IsConcreteTypeCompatibleWithReflectedType_BuiltInStruct<FBox2D>(Property)
```

<a id="sym-1513193"></a>

## IsConcreteTypeCompatibleWithReflectedType_Impl

Source/Runtime/PropertyPath/Public/PropertyTypeCompatibility.h, строка 229 · function

```
bool IsConcreteTypeCompatibleWithReflectedType_Impl(FProperty * Property)
```

AST · строки 229–232

```
231 Возвращает IsConcreteTypeCompatibleWithReflectedType_BuiltInStruct<FGuid>(Property)
```

<a id="sym-1513194"></a>

## IsConcreteTypeCompatibleWithReflectedType_Impl

Source/Runtime/PropertyPath/Public/PropertyTypeCompatibility.h, строка 235 · function

```
bool IsConcreteTypeCompatibleWithReflectedType_Impl(FProperty * Property)
```

AST · строки 235–238

```
237 Возвращает IsConcreteTypeCompatibleWithReflectedType_BuiltInStruct<FInterpCurvePointFloat>(Property)
```

<a id="sym-1513195"></a>

## IsConcreteTypeCompatibleWithReflectedType_Impl

Source/Runtime/PropertyPath/Public/PropertyTypeCompatibility.h, строка 241 · function

```
bool IsConcreteTypeCompatibleWithReflectedType_Impl(FProperty * Property)
```

AST · строки 241–244

```
243 Возвращает IsConcreteTypeCompatibleWithReflectedType_BuiltInStruct<FInterpCurvePointVector>(Property)
```

<a id="sym-1513196"></a>

## IsConcreteTypeCompatibleWithReflectedType_Impl

Source/Runtime/PropertyPath/Public/PropertyTypeCompatibility.h, строка 247 · function

```
bool IsConcreteTypeCompatibleWithReflectedType_Impl(FProperty * Property)
```

AST · строки 247–250

```
249 Возвращает IsConcreteTypeCompatibleWithReflectedType_BuiltInStruct<FInterpCurvePointVector2D>(Property)
```

<a id="sym-1513197"></a>

## IsConcreteTypeCompatibleWithReflectedType_Impl

Source/Runtime/PropertyPath/Public/PropertyTypeCompatibility.h, строка 253 · function

```
bool IsConcreteTypeCompatibleWithReflectedType_Impl(FProperty * Property)
```

AST · строки 253–256

```
255 Возвращает IsConcreteTypeCompatibleWithReflectedType_BuiltInStruct<FInterpCurvePointQuat>(Property)
```

<a id="sym-1513198"></a>

## IsConcreteTypeCompatibleWithReflectedType_Impl

Source/Runtime/PropertyPath/Public/PropertyTypeCompatibility.h, строка 259 · function

```
bool IsConcreteTypeCompatibleWithReflectedType_Impl(FProperty * Property)
```

AST · строки 259–262

```
261 Возвращает IsConcreteTypeCompatibleWithReflectedType_BuiltInStruct<FInterpCurvePointTwoVectors>(Property)
```

<a id="sym-1513199"></a>

## IsConcreteTypeCompatibleWithReflectedType_Impl

Source/Runtime/PropertyPath/Public/PropertyTypeCompatibility.h, строка 265 · function

```
bool IsConcreteTypeCompatibleWithReflectedType_Impl(FProperty * Property)
```

AST · строки 265–268

```
267 Возвращает IsConcreteTypeCompatibleWithReflectedType_BuiltInStruct<FInterpCurvePointLinearColor>(Property)
```

<a id="sym-1513200"></a>

## IsConcreteTypeCompatibleWithReflectedType_Impl

Source/Runtime/PropertyPath/Public/PropertyTypeCompatibility.h, строка 271 · function

```
bool IsConcreteTypeCompatibleWithReflectedType_Impl(FProperty * Property)
```

AST · строки 271–274

```
273 Возвращает IsConcreteTypeCompatibleWithReflectedType_BuiltInStruct<FFloatRangeBound>(Property)
```

<a id="sym-1513201"></a>

## IsConcreteTypeCompatibleWithReflectedType_Impl

Source/Runtime/PropertyPath/Public/PropertyTypeCompatibility.h, строка 277 · function

```
bool IsConcreteTypeCompatibleWithReflectedType_Impl(FProperty * Property)
```

AST · строки 277–280

```
279 Возвращает IsConcreteTypeCompatibleWithReflectedType_BuiltInStruct<FFloatRange>(Property)
```

<a id="sym-1513202"></a>

## IsConcreteTypeCompatibleWithReflectedType_Impl

Source/Runtime/PropertyPath/Public/PropertyTypeCompatibility.h, строка 283 · function

```
bool IsConcreteTypeCompatibleWithReflectedType_Impl(FProperty * Property)
```

AST · строки 283–286

```
285 Возвращает IsConcreteTypeCompatibleWithReflectedType_BuiltInStruct<FDoubleInterval>(Property)
```

<a id="sym-1513203"></a>

## IsConcreteTypeCompatibleWithReflectedType_Impl

Source/Runtime/PropertyPath/Public/PropertyTypeCompatibility.h, строка 289 · function

```
bool IsConcreteTypeCompatibleWithReflectedType_Impl(FProperty * Property)
```

AST · строки 289–292

```
291 Возвращает IsConcreteTypeCompatibleWithReflectedType_BuiltInStruct<FInt32RangeBound>(Property)
```

<a id="sym-1513204"></a>

## IsConcreteTypeCompatibleWithReflectedType_Impl

Source/Runtime/PropertyPath/Public/PropertyTypeCompatibility.h, строка 295 · function

```
bool IsConcreteTypeCompatibleWithReflectedType_Impl(FProperty * Property)
```

AST · строки 295–298

```
297 Возвращает IsConcreteTypeCompatibleWithReflectedType_BuiltInStruct<FInt32Range>(Property)
```

<a id="sym-1513205"></a>

## IsConcreteTypeCompatibleWithReflectedType_Impl

Source/Runtime/PropertyPath/Public/PropertyTypeCompatibility.h, строка 301 · function

```
bool IsConcreteTypeCompatibleWithReflectedType_Impl(FProperty * Property)
```

AST · строки 301–304

```
303 Возвращает IsConcreteTypeCompatibleWithReflectedType_BuiltInStruct<FFloatInterval>(Property)
```

<a id="sym-1513206"></a>

## IsConcreteTypeCompatibleWithReflectedType_Impl

Source/Runtime/PropertyPath/Public/PropertyTypeCompatibility.h, строка 307 · function

```
bool IsConcreteTypeCompatibleWithReflectedType_Impl(FProperty * Property)
```

AST · строки 307–310

```
309 Возвращает IsConcreteTypeCompatibleWithReflectedType_BuiltInStruct<FInt32Interval>(Property)
```

<a id="sym-1513207"></a>

## IsConcreteTypeCompatibleWithReflectedType_Impl

Source/Runtime/PropertyPath/Public/PropertyTypeCompatibility.h, строка 313 · function

```
bool IsConcreteTypeCompatibleWithReflectedType_Impl(FProperty * Property)
```

AST · строки 313–316

```
315 Возвращает IsConcreteTypeCompatibleWithReflectedType_BuiltInStruct<FSoftObjectPath>(Property)
```

<a id="sym-1513208"></a>

## IsConcreteTypeCompatibleWithReflectedType_Impl

Source/Runtime/PropertyPath/Public/PropertyTypeCompatibility.h, строка 319 · function

```
bool IsConcreteTypeCompatibleWithReflectedType_Impl(FProperty * Property)
```

AST · строки 319–322

```
321 Возвращает IsConcreteTypeCompatibleWithReflectedType_BuiltInStruct<FSoftClassPath>(Property)
```

<a id="sym-1513209"></a>

## FConcreteTypeCompatibleWithReflectedTypeHelper::IsConcreteTypeCompatibleWithReflectedType

Source/Runtime/PropertyPath/Public/PropertyTypeCompatibility.h, строка 328 · function

```
bool FConcreteTypeCompatibleWithReflectedTypeHelper::IsConcreteTypeCompatibleWithReflectedType(FProperty * Property)
```

AST · строки 328–344

```
330 Если (TIsPointerOrObjectPtrToBaseOf<T, UObject>::Value)
332   Если (FObjectProperty* ObjectProperty = CastField<FObjectProperty>(Property))
334     Возвращает true
338   Возвращает false
340 Иначе
342   Возвращает IsConcreteTypeCompatibleWithReflectedType_Impl<T>(Property)
```

<a id="sym-1513210"></a>

## FConcreteTypeCompatibleWithReflectedTypeHelper::IsConcreteTypeCompatibleWithReflectedType

Source/Runtime/PropertyPath/Public/PropertyTypeCompatibility.h, строка 351 · function

```
bool FConcreteTypeCompatibleWithReflectedTypeHelper::IsConcreteTypeCompatibleWithReflectedType(FProperty * Property)
```

AST · строки 351–359

```
353 Если ( FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Property) )
355   Возвращает IsConcreteTypeCompatibleWithReflectedType_Impl<T>(ArrayProperty->Inner)
358 Возвращает false
```

<a id="sym-1513211"></a>

## FConcreteTypeCompatibleWithReflectedTypeHelper::IsConcreteTypeCompatibleWithReflectedType

Source/Runtime/PropertyPath/Public/PropertyTypeCompatibility.h, строка 366 · function

```
bool FConcreteTypeCompatibleWithReflectedTypeHelper::IsConcreteTypeCompatibleWithReflectedType(FProperty * Property)
```

AST · строки 366–369

```
368 Возвращает Property->ArrayDim == N && IsConcreteTypeCompatibleWithReflectedType_Impl<T>(Property)
```

<a id="sym-1513212"></a>

## FConcreteTypeCompatibleWithReflectedTypeHelper::IsConcreteTypeCompatibleWithReflectedType

Source/Runtime/PropertyPath/Public/PropertyTypeCompatibility.h, строка 376 · function

```
bool FConcreteTypeCompatibleWithReflectedTypeHelper::IsConcreteTypeCompatibleWithReflectedType(FProperty * Property)
```

AST · строки 376–379

```
378 Возвращает Property->GetClass() == FWeakObjectProperty::StaticClass()
```

<a id="sym-1513213"></a>

## FConcreteTypeCompatibleWithReflectedTypeHelper::IsConcreteTypeCompatibleWithReflectedType

Source/Runtime/PropertyPath/Public/PropertyTypeCompatibility.h, строка 386 · function

```
bool FConcreteTypeCompatibleWithReflectedTypeHelper::IsConcreteTypeCompatibleWithReflectedType(FProperty * Property)
```

AST · строки 386–389

```
388 Возвращает Property->GetClass() == FLazyObjectProperty::StaticClass()
```

<a id="sym-1513214"></a>

## IsConcreteTypeCompatibleWithReflectedType

Source/Runtime/PropertyPath/Public/PropertyTypeCompatibility.h, строка 397 · function

```
bool IsConcreteTypeCompatibleWithReflectedType(FProperty * Property)
```

AST · строки 397–407

```
399 Если (TIsEnum<T>::Value || TIsTEnumAsByte_V<T>)
401   Возвращает FConcreteTypeCompatibleWithReflectedTypeHelper<uint8>::IsConcreteTypeCompatibleWithReflectedType(Property)
403 Иначе
405   Возвращает FConcreteTypeCompatibleWithReflectedTypeHelper<T>::IsConcreteTypeCompatibleWithReflectedType(Property)
```

<a id="sym-1513215"></a>

## PropertySizesMatch_Impl

Source/Runtime/PropertyPath/Public/PropertyTypeCompatibility.h, строка 410 · function

```
bool PropertySizesMatch_Impl(FProperty * InProperty)
```

AST · строки 410–418

```
412 Если (FByteProperty* ByteProperty = CastField<FByteProperty>(InProperty))
414   Возвращает InProperty->GetElementSize() == sizeof(uint8)
417 Возвращает InProperty->GetElementSize() == sizeof(T)
```

<a id="sym-1513216"></a>

## PropertySizesMatch_Impl

Source/Runtime/PropertyPath/Public/PropertyTypeCompatibility.h, строка 421 · function

```
bool PropertySizesMatch_Impl(FProperty * InProperty)
```

AST · строки 421–429

```
423 Если (FBoolProperty* BoolProperty = CastField<FBoolProperty>(InProperty))
425   Возвращает !BoolProperty->IsNativeBool()
428 Возвращает InProperty->GetElementSize() == sizeof(uint8)
```

<a id="sym-1513217"></a>

## PropertySizesMatch_Impl

Source/Runtime/PropertyPath/Public/PropertyTypeCompatibility.h, строка 432 · function

```
bool PropertySizesMatch_Impl(FProperty * InProperty)
```

AST · строки 432–440

```
434 Если (FBoolProperty* BoolProperty = CastField<FBoolProperty>(InProperty))
436   Возвращает !BoolProperty->IsNativeBool()
439 Возвращает InProperty->GetElementSize() == sizeof(uint16)
```

<a id="sym-1513218"></a>

## PropertySizesMatch_Impl

Source/Runtime/PropertyPath/Public/PropertyTypeCompatibility.h, строка 443 · function

```
bool PropertySizesMatch_Impl(FProperty * InProperty)
```

AST · строки 443–451

```
445 Если (FBoolProperty* BoolProperty = CastField<FBoolProperty>(InProperty))
447   Возвращает !BoolProperty->IsNativeBool()
450 Возвращает InProperty->GetElementSize() == sizeof(uint32)
```

<a id="sym-1513219"></a>

## PropertySizesMatch_Impl

Source/Runtime/PropertyPath/Public/PropertyTypeCompatibility.h, строка 454 · function

```
bool PropertySizesMatch_Impl(FProperty * InProperty)
```

AST · строки 454–462

```
456 Если (FBoolProperty* BoolProperty = CastField<FBoolProperty>(InProperty))
458   Возвращает !BoolProperty->IsNativeBool()
461 Возвращает InProperty->GetElementSize() == sizeof(uint64)
```

<a id="sym-1513220"></a>

## FPropertySizesMatchHelper::PropertySizesMatch

Source/Runtime/PropertyPath/Public/PropertyTypeCompatibility.h, строка 467 · function

```
bool FPropertySizesMatchHelper::PropertySizesMatch(FProperty * InProperty)
```

AST · строки 467–470

```
469 Возвращает PropertySizesMatch_Impl<T>(InProperty)
```

<a id="sym-1513221"></a>

## FPropertySizesMatchHelper::PropertySizesMatch

Source/Runtime/PropertyPath/Public/PropertyTypeCompatibility.h, строка 476 · function

```
bool FPropertySizesMatchHelper::PropertySizesMatch(FProperty * InProperty)
```

AST · строки 476–479

```
478 Возвращает PropertySizesMatch_Impl<T>(InProperty)
```

<a id="sym-1513222"></a>

## PropertySizesMatch

Source/Runtime/PropertyPath/Public/PropertyTypeCompatibility.h, строка 483 · function

```
bool PropertySizesMatch(FProperty * InProperty)
```

AST · строки 483–486

```
485 Возвращает FPropertySizesMatchHelper<T>::PropertySizesMatch(InProperty)
```

<a id="sym-1513223"></a>

## UE::RHIShaderPlatformConfig::GetShaderFormatConfigCacheIni

Source/Runtime/RHI/Internal/RHIShaderPlatformConfig.h, строка 16 · prototype

```
FConfigCacheIni * UE::RHIShaderPlatformConfig::GetShaderFormatConfigCacheIni(FName ShaderFormat)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514180)

<a id="sym-1513224"></a>

## UE::RHIShaderPlatformConfig::GetConfigSectionNameForShaderPlatform

Source/Runtime/RHI/Internal/RHIShaderPlatformConfig.h, строка 18 · prototype

```
void UE::RHIShaderPlatformConfig::GetConfigSectionNameForShaderPlatform(FStringBuilderBase & OutSectionName,EShaderPlatform ShaderPlatform)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514181)

<a id="sym-1513225"></a>

## UE::RHIShaderPlatformConfig::GetConfigSectionForShaderPlatform

Source/Runtime/RHI/Internal/RHIShaderPlatformConfig.h, строка 20 · prototype

```
const FConfigSection * UE::RHIShaderPlatformConfig::GetConfigSectionForShaderPlatform(FConfigCacheIni * Config,EShaderPlatform ShaderPlatform,FStringBuilderBase & OutSectionName)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514182)

<a id="sym-1513226"></a>

## UE::RHIShaderPlatformConfig::GetConfigSectionForShaderPlatform

Source/Runtime/RHI/Internal/RHIShaderPlatformConfig.h, строка 21 · prototype

```
const FConfigSection * UE::RHIShaderPlatformConfig::GetConfigSectionForShaderPlatform(EShaderPlatform ShaderPlatform,FStringBuilderBase & OutSectionName)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514183)

<a id="sym-1513227"></a>

## UE::RHIShaderPlatformConfig::GetConfigSectionForShaderPlatform

Source/Runtime/RHI/Internal/RHIShaderPlatformConfig.h, строка 23 · prototype

```
const FConfigSection * UE::RHIShaderPlatformConfig::GetConfigSectionForShaderPlatform(FConfigCacheIni * Config,EShaderPlatform ShaderPlatform)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514184)

<a id="sym-1513228"></a>

## UE::RHIShaderPlatformConfig::GetConfigSectionForShaderPlatform

Source/Runtime/RHI/Internal/RHIShaderPlatformConfig.h, строка 24 · prototype

```
const FConfigSection * UE::RHIShaderPlatformConfig::GetConfigSectionForShaderPlatform(EShaderPlatform ShaderPlatform)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514185)

<a id="sym-1513229"></a>

## UE::RHIShaderPlatformConfig::GetConfigValueForShaderPlatform

Source/Runtime/RHI/Internal/RHIShaderPlatformConfig.h, строка 26 · prototype

```
const FConfigValue * UE::RHIShaderPlatformConfig::GetConfigValueForShaderPlatform(FConfigCacheIni * Config,EShaderPlatform ShaderPlatform,FStringView SettingName)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514186)

<a id="sym-1513230"></a>

## UE::RHIShaderPlatformConfig::GetConfigValueForShaderPlatform

Source/Runtime/RHI/Internal/RHIShaderPlatformConfig.h, строка 27 · prototype

```
const FConfigValue * UE::RHIShaderPlatformConfig::GetConfigValueForShaderPlatform(EShaderPlatform ShaderPlatform,FStringView SettingName)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514187)

<a id="sym-1513231"></a>

## UE::RHI::Private::EnumerateUniformBufferResources

Source/Runtime/RHI/Internal/RHIUniformBufferUtilities.h, строка 24 · function

```
void UE::RHI::Private::EnumerateUniformBufferResources(const FRHIUniformBuffer * RESTRICT Buffer,int32 BufferIndex,const uint32 * RESTRICT ResourceMap,TCallback && Callback)
```

AST с фрагментами · строки 24–54

```
26 Объявляет — const TRefCountPtr<FRHIResource>* RESTRICT Resources = Buffer->GetResourceTable().GetData();
28 Объявляет — uint32 BufferOffset = ResourceMap[BufferIndex];
29 Если (BufferOffset > 0)
31   Объявляет — const uint32* RESTRICT ResourceInfos = &ResourceMap[BufferOffset];
32   Объявляет — uint32 ResourceInfo = *ResourceInfos++;
33   Тело цикла — do
35     Вызывает checkSlow(FRHIResourceTableEntry::GetUniformBufferIndex(ResourceInfo) == BufferIndex)
37     Объявляет — const uint16 ResourceIndex = FRHIResourceTableEntry::GetResourceIndex(ResourceInfo);
38     Объявляет — const uint8 BindIndex = FRHIResourceTableEntry::GetBindIndex (ResourceInfo);
40     Объявляет — TResourceType* Resource = static_cast<TResourceType*>(Resources[ResourceIndex].GetReference());
41     Вызывает checkf(Resource , TEXT("Null %s (resource %d bind %d) on UB Layout %s") , TResourceTypeStr<TResourceType>::String , ResourceIndex , BindIndex , *Buffer->GetLayout().GetDebugName() )
49     Вызывает Callback(Resource, BindIndex)
51     Записывает в ResourceInfo значение *ResourceInfos++
33   Условие продолжения — (FRHIResourceTableEntry::GetUniformBufferIndex(ResourceInfo) == BufferIndex)
```

<a id="sym-1513232"></a>

## UE::RHI::Private::SetAllUniformBufferResourcesForBindless

Source/Runtime/RHI/Internal/RHIUniformBufferUtilities.h, строка 59 · function

```
void UE::RHI::Private::SetAllUniformBufferResourcesForBindless(TBinder && Binder,const FRHIUniformBuffer * Buffer)
```

AST · строки 59–93

```
61 Объявляет — double CurrentTimeForTextureTimes = FAppTime::GetApproximateCurrentTime();
63 Перебор — for (const TRefCountPtr<FRHIResource>& Resource : Buffer->GetResourceTable())
65   Если (Resource)
67     Объявляет — const ERHIResourceType ResourceType = Resource->GetType();
68     Выбор ветви — switch (ResourceType)
70       Ветка RRT_Texture
71         Вызывает static_cast<FRHITexture*>(Resource.GetReference())->SetLastRenderTime(CurrentTimeForTextureTimes)
72         Вызывает Binder.SetTexture(static_cast<FRHITexture*>(Resource.GetReference()), 0)
73         Выходит из ближайшего цикла или switch — break;
74       Ветка RRT_TextureReference
75         Вызывает static_cast<FRHITextureReference*>(Resource.GetReference())->SetLastRenderTime(CurrentTimeForTextureTimes)
76         Вызывает Binder.SetTexture(static_cast<FRHITextureReference*>(Resource.GetReference()), 0)
77         Выходит из ближайшего цикла или switch — break;
78       Ветка RRT_ShaderResourceView
79         Вызывает Binder.SetSRV(static_cast<FRHIShaderResourceView*>(Resource.GetReference()), 0)
80         Выходит из ближайшего цикла или switch — break;
81       Ветка RRT_UnorderedAccessView
82         Вызывает Binder.SetUAV(static_cast<FRHIUnorderedAccessView*>(Resource.GetReference()), 0)
83         Выходит из ближайшего цикла или switch — break;
84       Ветка RRT_ResourceCollection
85         Вызывает Binder.SetResourceCollection(static_cast<FRHIResourceCollection*>(Resource.GetReference()), 0)
86         Выходит из ближайшего цикла или switch — break;
87       Ветка RRT_SamplerState
88         Вызывает Binder.SetSampler(static_cast<FRHISamplerState*>(Resource.GetReference()), 0)
89         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1513233"></a>

## UE::RHI::Private::SetUniformBufferResourcesFromTables

Source/Runtime/RHI/Internal/RHIUniformBufferUtilities.h, строка 97 · function

```
void UE::RHI::Private::SetUniformBufferResourcesFromTables(TBinder && Binder,FRHIShader const & Shader,TBitMaskType & DirtyUniformBuffers,TUniformBufferArrayType const & BoundUniformBuffers,RHIValidation::FTracker * Tracker)
```

AST · строки 97–263

```
103 Объявляет — double CurrentTimeForTextureTimes = FAppTime::GetApproximateCurrentTime();
104 Объявляет — FShaderResourceTable const& SRT = Shader.GetShaderResourceTable();
107 Объявляет — uint32 DirtyBits = SRT.ResourceTableBits & DirtyUniformBuffers;
109 Ветка препроцессора — #if PLATFORM_SUPPORTS_BINDLESS_RENDERING && !ENABLE_RHI_VALIDATION
110   Если (bFullyBindless)
112     Цикл с условием — while (DirtyBits)
115       Объявляет — const uint32 LowestBitMask = (DirtyBits) & (-(int32)DirtyBits);
116       Объявляет — const int32 BufferIndex = FMath::CountTrailingZeros(LowestBitMask);
117       Обновляет DirtyBits операцией ^= с LowestBitMask
119       Вызывает EnumerateUniformBufferResources<FRHITexture>(BoundUniformBuffers[BufferIndex], BufferIndex, SRT.TextureMap.GetData(), [&](FRHITexture* Texture, uint8 Index) { Texture->SetLastRenderTime(CurrentTimeForTextureTimes); })
126     Записывает в DirtyUniformBuffers значение TBitMaskType(0)
128     Завершает вызов без значения
132 Цикл с условием — while (DirtyBits)
135   Объявляет — const uint32 LowestBitMask = (DirtyBits) & (-(int32)DirtyBits);
136   Объявляет — const int32 BufferIndex = FMath::CountTrailingZeros(LowestBitMask);
137   Обновляет DirtyBits операцией ^= с LowestBitMask
139   Вызывает check(BufferIndex < SRT.ResourceTableLayoutHashes.Num())
141   Объявляет — FRHIUniformBuffer* Buffer = BoundUniformBuffers[BufferIndex];
143   Ветка препроцессора — #if DO_CHECK
145     Если (!Buffer)
147       Вызывает UE_LOGF(LogRHI, Fatal, "Shader expected a uniform buffer at slot %u but got null instead (Shader='%ls' UB='%ls'). Rendering code needs to set a valid uniform buffer for this slot." , BufferIndex , Shader.GetShaderName() , *Shader.GetUniformBufferName(BufferIndex) )
153     Иначе
153       Если (Buffer->GetLayout().GetHash() != SRT.ResourceTableLayoutHashes[BufferIndex])
155         Объявляет — FRHIUniformBufferLayout const& BufferLayout = Buffer->GetLayout();
157         Объявляет — FString ResourcesString;
158         Перебор — for (FRHIUniformBufferResource const& Resource : BufferLayout.Resources)
160           Обновляет ResourcesString операцией += с FString::Printf(TEXT("%s%d") , ResourcesString.Len() ? TEXT(" ") : TEXT("") , Resource.MemberType )
167         Вызывает UE_LOGF(LogRHI, Fatal, "Uniform buffer bound to slot %u is not what the shader expected:\n" "\tBound                : Uniform Buffer[%ls] with Hash[0x%08x]\n" "\tExpected             : Uniform Buffer[%ls] with Hash[0x%08x]\n" "\tShader Name          : %ls\n" "\tLayout CB Size       : %d\n" "\tLayout Num Resources : %d\n" "\tResource Types       : %ls\n" , BufferIndex , *BufferLayout.GetDebugName(), BufferLayout.GetHash() , *Shader.GetUniformBufferName(BufferIndex), SRT.ResourceTableLayoutHashes[BufferIndex] , Shader.GetShaderName() , BufferLayout.ConstantBufferSize , BufferLayout.Resources.Num() , *ResourcesString )
182   Вызывает EnumerateUniformBufferResources<FRHITexture>(Buffer, BufferIndex, SRT.TextureMap.GetData(), [&](FRHITexture* Texture, uint8 Index) { #if ENABLE_RHI_VALIDATION if (Tracker) { ERHIAccess Access = IsComputeShaderFrequency(Shader.GetFrequency()) ? ERHIAccess::SRVCompute : Shader.GetFrequency() == SF_Pixel ? ERHIAccess::SRVGraphicsPixel : ERHIAccess::SRVGraphicsNonPixel; // Textures bound here only have their "common" plane accessible. Stencil etc is ignored. // (i.e. only access the color plane of a color texture, or depth plane of a depth texture) Tracker->Assert(Texture->GetViewIdentity(0, 0, 0, 0, uint32(RHIValidation::EResourcePlane::Common), 1), Access); } #endif Texture->SetLastRenderTime(CurrentTimeForTextureTimes); Binder.SetTexture(Texture, Index); })
204   Вызывает EnumerateUniformBufferResources<FRHIShaderResourceView>(Buffer, BufferIndex, SRT.ShaderResourceViewMap.GetData(), [&](FRHIShaderResourceView* SRV, uint8 Index) { #if ENABLE_RHI_VALIDATION if (Tracker) { ERHIAccess Access = IsComputeShaderFrequency(Shader.GetFrequency()) ? ERHIAccess::SRVCompute : Shader.GetFrequency() == SF_Pixel ? ERHIAccess::SRVGraphicsPixel : ERHIAccess::SRVGraphicsNonPixel; Tracker->Assert(SRV->GetViewIdentity(), Access); } if (GRHIValidationEnabled) { RHIValidation::ValidateShaderResourceView(&Shader, Index, SRV); } #endif Binder.SetSRV(SRV, Index); })
226   Ветка препроцессора — #if PLATFORM_SUPPORTS_BINDLESS_RENDERING
227     Вызывает EnumerateUniformBufferResources<FRHIResourceCollection>(Buffer, BufferIndex, SRT.ResourceCollectionMap.GetData(), [&](FRHIResourceCollection* ResourceCollection, uint8 Index) { #if ENABLE_RHI_VALIDATION // todo: christopher.waters - ResourceCollection validation #endif Binder.SetResourceCollection(ResourceCollection, Index); })
238   Вызывает EnumerateUniformBufferResources<FRHISamplerState>(Buffer, BufferIndex, SRT.SamplerMap.GetData(), [&](FRHISamplerState* Sampler, uint8 Index) { Binder.SetSampler(Sampler, Index); })
245   Вызывает EnumerateUniformBufferResources<FRHIUnorderedAccessView>(Buffer, BufferIndex, SRT.UnorderedAccessViewMap.GetData(), [&](FRHIUnorderedAccessView* UAV, uint8 Index) { #if ENABLE_RHI_VALIDATION if (Tracker) { ERHIAccess Access = IsComputeShaderFrequency(Shader.GetFrequency()) ? ERHIAccess::UAVCompute : ERHIAccess::UAVGraphics; Tracker->AssertUAV(UAV, Access, Index); } #endif Binder.SetUAV(UAV, Index); })
262 Записывает в DirtyUniformBuffers значение TBitMaskType(0)
```

<a id="sym-1513234"></a>

## UE::RHI::Private::SetUniformBufferResourcesFromTables::__anon92d031850102

Source/Runtime/RHI/Internal/RHIUniformBufferUtilities.h, строка 121 · function

```
UE::RHI::Private::SetUniformBufferResourcesFromTables::__anon92d031850102(FRHITexture* Texture, uint8 Index)
```

Лямбда AST · строки 121–123

```
120 Захват лямбды — [&]
122 Вызывает Texture->SetLastRenderTime(CurrentTimeForTextureTimes)
```

<a id="sym-1513235"></a>

## UE::RHI::Private::SetUniformBufferResourcesFromTables::__anon92d031850202

Source/Runtime/RHI/Internal/RHIUniformBufferUtilities.h, строка 184 · function

```
UE::RHI::Private::SetUniformBufferResourcesFromTables::__anon92d031850202(FRHITexture* Texture, uint8 Index)
```

Лямбда AST · строки 184–201

```
183 Захват лямбды — [&]
185 Ветка препроцессора — #if ENABLE_RHI_VALIDATION
186   Если (Tracker)
188     Объявляет — ERHIAccess Access = IsComputeShaderFrequency(Shader.GetFrequency()) ? ERHIAccess::SRVCompute : Shader.GetFrequency() == SF_Pixel ? ERHIAccess::SRVGraphicsPixel : ERHIAccess::SRVGraphicsNonPixel;
196     Вызывает Tracker->Assert(Texture->GetViewIdentity(0, 0, 0, 0, uint32(RHIValidation::EResourcePlane::Common), 1), Access)
199 Вызывает Texture->SetLastRenderTime(CurrentTimeForTextureTimes)
200 Вызывает Binder.SetTexture(Texture, Index)
```

<a id="sym-1513236"></a>

## UE::RHI::Private::SetUniformBufferResourcesFromTables::__anon92d031850302

Source/Runtime/RHI/Internal/RHIUniformBufferUtilities.h, строка 206 · function

```
UE::RHI::Private::SetUniformBufferResourcesFromTables::__anon92d031850302(FRHIShaderResourceView* SRV, uint8 Index)
```

Лямбда AST · строки 206–224

```
205 Захват лямбды — [&]
207 Ветка препроцессора — #if ENABLE_RHI_VALIDATION
208   Если (Tracker)
210     Объявляет — ERHIAccess Access = IsComputeShaderFrequency(Shader.GetFrequency()) ? ERHIAccess::SRVCompute : Shader.GetFrequency() == SF_Pixel ? ERHIAccess::SRVGraphicsPixel : ERHIAccess::SRVGraphicsNonPixel;
216     Вызывает Tracker->Assert(SRV->GetViewIdentity(), Access)
218   Если (GRHIValidationEnabled)
220     Вызывает RHIValidation::ValidateShaderResourceView(&Shader, Index, SRV)
223 Вызывает Binder.SetSRV(SRV, Index)
```

<a id="sym-1513237"></a>

## UE::RHI::Private::SetUniformBufferResourcesFromTables::__anon92d031850402

Source/Runtime/RHI/Internal/RHIUniformBufferUtilities.h, строка 229 · function

```
UE::RHI::Private::SetUniformBufferResourcesFromTables::__anon92d031850402(FRHIResourceCollection* ResourceCollection, uint8 Index)
```

Лямбда AST · строки 229–234

```
228 Захват лямбды — [&]
230 Ветка препроцессора — #if ENABLE_RHI_VALIDATION
233 Вызывает Binder.SetResourceCollection(ResourceCollection, Index)
```

<a id="sym-1513238"></a>

## UE::RHI::Private::SetUniformBufferResourcesFromTables::__anon92d031850502

Source/Runtime/RHI/Internal/RHIUniformBufferUtilities.h, строка 240 · function

```
UE::RHI::Private::SetUniformBufferResourcesFromTables::__anon92d031850502(FRHISamplerState* Sampler, uint8 Index)
```

Лямбда AST · строки 240–242

```
239 Захват лямбды — [&]
241 Вызывает Binder.SetSampler(Sampler, Index)
```

<a id="sym-1513239"></a>

## UE::RHI::Private::SetUniformBufferResourcesFromTables::__anon92d031850602

Source/Runtime/RHI/Internal/RHIUniformBufferUtilities.h, строка 247 · function

```
UE::RHI::Private::SetUniformBufferResourcesFromTables::__anon92d031850602(FRHIUnorderedAccessView* UAV, uint8 Index)
```

Лямбда AST · строки 247–259

```
246 Захват лямбды — [&]
248 Ветка препроцессора — #if ENABLE_RHI_VALIDATION
249   Если (Tracker)
251     Объявляет — ERHIAccess Access = IsComputeShaderFrequency(Shader.GetFrequency()) ? ERHIAccess::UAVCompute : ERHIAccess::UAVGraphics;
255     Вызывает Tracker->AssertUAV(UAV, Access, Index)
258 Вызывает Binder.SetUAV(UAV, Index)
```

<a id="sym-1513240"></a>

## UE::RHI::Private::SetFullyBindlessUniformBufferResourcesFromTables

Source/Runtime/RHI/Internal/RHIUniformBufferUtilities.h, строка 267 · function

```
void UE::RHI::Private::SetFullyBindlessUniformBufferResourcesFromTables(TBinder && Binder,const FRHIShader & Shader,TBitMaskType & DirtyUniformBuffers,const TUniformBufferArrayType & BoundUniformBuffers,RHIValidation::FTracker * Tracker)
```

AST с фрагментами · строки 267–282

```
273 Вызывает SetUniformBufferResourcesFromTables < TBinder, TUniformBufferArrayType, TBitMaskType, true > ( MoveTemp(Binder) , Shader , DirtyUniformBuffers , BoundUniformBuffers #if ENABLE_RHI_VALIDATION , Tracker #endif )
```

<a id="sym-1513241"></a>

## UE::FAndroidPlatformDynamicRHI::ArePSOPrecacheAffinitiesSet

Source/Runtime/RHI/Private/Android/AndroidDynamicRHI.cpp, строка 64 · function

```
bool UE::FAndroidPlatformDynamicRHI::ArePSOPrecacheAffinitiesSet()
```

AST · строки 64–69

```
66 Возвращает PSOPrecacheAffinity[(int)EPSOPrecacheCompileType::MinPri] != 0 || PSOPrecacheAffinity[(int)EPSOPrecacheCompileType::NormalPri] != 0 || PSOPrecacheAffinity[(int)EPSOPrecacheCompileType::MaxPri] != 0
```

<a id="sym-1513242"></a>

## UE::FAndroidPlatformDynamicRHI::FPSOServicePriInfo::FPSOServicePriInfo

Source/Runtime/RHI/Private/Android/AndroidDynamicRHI.cpp, строка 71 · function

```
UE::FAndroidPlatformDynamicRHI::FPSOServicePriInfo::FPSOServicePriInfo(EPSOPrecacheCompileType PSOCompileType)
```

AST · строки 71–89

```
73 Если (ArePSOPrecacheAffinitiesSet() && ensure(PSOCompileType >= EPSOPrecacheCompileType::MinPri && PSOCompileType <= EPSOPrecacheCompileType::MaxPri))
75   Объявляет — const uint32 CVarValue = PSOPrecacheAffinity[(int)PSOCompileType];
76   Объявляет — const uint32 Affinity = CVarValue ? CVarValue : 0xFFFFFFFF;
78   Вызывает SetAffinity(Affinity)
80   Если (bEnablePSOSchedulingParams)
82     Объявляет — static const int32 NiceValuesPerPri[(int)EPSOPrecacheCompileType::NumTypes] = { 0,-19,0,10 };
83     Вызывает SetNice(NiceValuesPerPri[(int)PSOCompileType])
85     Объявляет — static const char SchedPolicy[(int)EPSOPrecacheCompileType::NumTypes] = { SCHED_IDLE, SCHED_IDLE, SCHED_NORMAL, SCHED_NORMAL };
86     Вызывает SetSchedPolicy(SchedPolicy[(int)PSOCompileType], 0)
```

<a id="sym-1513243"></a>

## UE::FAndroidPlatformDynamicRHI::GetPSOServiceFailureThreshold

Source/Runtime/RHI/Private/Android/AndroidDynamicRHI.cpp, строка 91 · function

```
int32 UE::FAndroidPlatformDynamicRHI::GetPSOServiceFailureThreshold()
```

AST · строки 91–94

```
93 Возвращает GExternalCompilerFailureThreshold
```

<a id="sym-1513244"></a>

## UE::FAndroidPlatformDynamicRHI::GetRHIOnReInitWindowCallback

Source/Runtime/RHI/Private/Android/AndroidDynamicRHI.cpp, строка 98 · function

```
FRHIReInitWindowCallbackType & UE::FAndroidPlatformDynamicRHI::GetRHIOnReInitWindowCallback()
```

Границы Ctags · строки 98–101

```
100 Возвращает OnRHIReleaseWindowCallback
```

<a id="sym-1513245"></a>

## UE::FAndroidPlatformDynamicRHI::SetRHIOnReInitWindowCallback

Source/Runtime/RHI/Private/Android/AndroidDynamicRHI.cpp, строка 103 · function

```
void UE::FAndroidPlatformDynamicRHI::SetRHIOnReInitWindowCallback(FRHIReInitWindowCallbackType && InRHIOnReInitWindowCallback)
```

AST · строки 103–106

```
105 Записывает в OnRHIReleaseWindowCallback значение MoveTemp(InRHIOnReInitWindowCallback)
```

<a id="sym-1513246"></a>

## UE::FAndroidPlatformDynamicRHI::GetRHIOnReleaseWindowCallback

Source/Runtime/RHI/Private/Android/AndroidDynamicRHI.cpp, строка 110 · function

```
FRHIReleaseWindowCallbackType & UE::FAndroidPlatformDynamicRHI::GetRHIOnReleaseWindowCallback()
```

Границы Ctags · строки 110–113

```
112 Возвращает OnRHIReleaseWindowCallbackType
```

<a id="sym-1513247"></a>

## UE::FAndroidPlatformDynamicRHI::SetRHIOnReleaseWindowCallback

Source/Runtime/RHI/Private/Android/AndroidDynamicRHI.cpp, строка 115 · function

```
void UE::FAndroidPlatformDynamicRHI::SetRHIOnReleaseWindowCallback(FRHIReleaseWindowCallbackType && InRHIOnReleaseWindowCallback)
```

AST · строки 115–118

```
117 Записывает в OnRHIReleaseWindowCallbackType значение MoveTemp(InRHIOnReleaseWindowCallback)
```

<a id="sym-1513248"></a>

## UE::FAndroidPlatformDynamicRHI::GetRHIOnWindowCreatedCallback

Source/Runtime/RHI/Private/Android/AndroidDynamicRHI.cpp, строка 122 · function

```
FRHIOnWindowCreatedCallbackType & UE::FAndroidPlatformDynamicRHI::GetRHIOnWindowCreatedCallback()
```

Границы Ctags · строки 122–125

```
124 Возвращает OnRHIWindowCreatedCallback
```

<a id="sym-1513249"></a>

## UE::FAndroidPlatformDynamicRHI::SetRHIOnWindowCreatedCallback

Source/Runtime/RHI/Private/Android/AndroidDynamicRHI.cpp, строка 127 · function

```
void UE::FAndroidPlatformDynamicRHI::SetRHIOnWindowCreatedCallback(FRHIOnWindowCreatedCallbackType && InOnWindowCreatedCallback)
```

AST · строки 127–130

```
129 Записывает в OnRHIWindowCreatedCallback значение MoveTemp(InOnWindowCreatedCallback)
```

<a id="sym-1513250"></a>

## PlatformCreateDynamicRHI

Source/Runtime/RHI/Private/Android/AndroidDynamicRHI.cpp, строка 135 · function

```
FDynamicRHI * PlatformCreateDynamicRHI()
```

AST · строки 135–183

```
137 Объявляет — FDynamicRHI* DynamicRHI = NULL;
140 Объявляет — IDynamicRHIModule* DynamicRHIModule = NULL;
141 Объявляет — ERHIFeatureLevel::Type RequestedFeatureLevel = ERHIFeatureLevel::Num;
142 Объявляет — FString GraphicsRHI;
144 Если (FPlatformMisc::ShouldUseVulkan() || FPlatformMisc::ShouldUseDesktopVulkan())
147   Вызывает FAndroidAppEntry::ReleaseEGL()
149   Записывает в DynamicRHIModule значение &FModuleManager::LoadModuleChecked<IDynamicRHIModule>(TEXT("VulkanRHI"))
150   Если (!DynamicRHIModule->IsSupported())
152     Записывает в DynamicRHIModule значение &FModuleManager::LoadModuleChecked<IDynamicRHIModule>(TEXT("OpenGLDrv"))
153     Записывает в GraphicsRHI значение TEXT("OpenGL")
155   Иначе
157     Записывает в RequestedFeatureLevel значение FPlatformMisc::ShouldUseDesktopVulkan() ? ERHIFeatureLevel::SM5 : ERHIFeatureLevel::ES3_1
158     Записывает в GraphicsRHI значение TEXT("Vulkan")
161 Иначе
163   Записывает в DynamicRHIModule значение &FModuleManager::LoadModuleChecked<IDynamicRHIModule>(TEXT("OpenGLDrv"))
164   Записывает в GraphicsRHI значение TEXT("OpenGL")
167 Если (!DynamicRHIModule->IsSupported())
171   Вызывает FPlatformMisc::RequestExit(true, TEXT("PlatformCreateDynamicRHI"))
172   Записывает в DynamicRHIModule значение NULL
175 Если (DynamicRHIModule)
177   Вызывает FApp::SetGraphicsRHI(GraphicsRHI)
179   Записывает в DynamicRHI значение DynamicRHIModule->CreateRHI(RequestedFeatureLevel)
182 Возвращает DynamicRHI
```

<a id="sym-1513251"></a>

## ValidateAppleDynamicRHIOptions

Source/Runtime/RHI/Private/Apple/AppleDynamicRHI.cpp, строка 38 · function

```
bool ValidateAppleDynamicRHIOptions(FAppleDynamicRHIOptions * Options)
```

AST с фрагментами · строки 38–68

```
40 Если (0 != (Options->ForceSM5 & Options->ForceSM6))
42   Вызывает UE_LOGF(LogRHI, Fatal, "-sm5 and -sm6 are mutually exclusive options but more than one was specified on the command line.")
43   Возвращает false
45 Если (0 != (Options->ForceMTL & Options->ForceSM6))
47   Вызывает UE_LOGF(LogRHI, Warning, "-mtl and -sm6 are incompatible options, using MetalRHI with SM5.")
48   Записывает в Options->ForceSM5 значение 1
49   Записывает в Options->ForceSM6 значение 0
50   Записывает в Options->ForceMTL значение 1
52 Если (Options->ForceSM6)
54   Объявляет — bool bSupportsSM6 = false;
55   Если (@available(macOS 15.0, *))
57     Записывает в bSupportsSM6 значение true
60   Если (!bSupportsSM6)
62     Вызывает FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("MetalRHIOptionsError", "-sm6 is selected but Mac requires OS 15 to support SM6"))
63     Вызывает UE_LOGF(LogRHI, Fatal, "-sm6 is selected but Mac requires OS 15 to support SM6")
64     Возвращает false
67 Возвращает true
```

<a id="sym-1513252"></a>

## InitAppleDynamicRHIOptions

Source/Runtime/RHI/Private/Apple/AppleDynamicRHI.cpp, строка 70 · function

```
bool InitAppleDynamicRHIOptions(FAppleDynamicRHIOptions * Options)
```

AST · строки 70–78

```
72 Записывает в Options->ForceSM5 значение FParse::Param(FCommandLine::Get(), TEXT("sm5"))
73 Записывает в Options->ForceSM6 значение FParse::Param(FCommandLine::Get(), TEXT("sm6"))
74 Записывает в Options->PreferES31 значение FPlatformDynamicRHI::ShouldPreferFeatureLevelES31() && !(Options->ForceSM5 || Options->ForceSM6)
75 Записывает в Options->ForceMTL значение FParse::Param(FCommandLine::Get(), TEXT("mtl"))
77 Возвращает ValidateAppleDynamicRHIOptions(Options)
```

<a id="sym-1513253"></a>

## ShouldUseShaderModelPreference

Source/Runtime/RHI/Private/Apple/AppleDynamicRHI.cpp, строка 80 · function

```
bool ShouldUseShaderModelPreference(const FAppleDynamicRHIOptions & Options)
```

AST · строки 80–83

```
82 Возвращает (0 != (Options.ForceSM5 | Options.ForceSM6 | Options.PreferES31))
```

<a id="sym-1513254"></a>

## ComputeRequestedFeatureLevel

Source/Runtime/RHI/Private/Apple/AppleDynamicRHI.cpp, строка 85 · function

```
void ComputeRequestedFeatureLevel(const FAppleDynamicRHIOptions & Options,ERHIFeatureLevel::Type & RequestedFeatureLevel)
```

AST · строки 85–132

```
87 Если (!ShouldUseShaderModelPreference(Options))
89   Объявляет — TArray<FString> TargetedShaderFormats;
91   Вызывает FPlatformDynamicRHI::AddTargetedShaderFormats(TargetedShaderFormats)
93   Если (TargetedShaderFormats.Num() > 0)
96     Перебор — for(const FString& Format : TargetedShaderFormats)
98       Объявляет — FName ShaderFormatName(*Format);
99       Объявляет — EShaderPlatform TargetedPlatform = ShaderFormatToLegacyShaderPlatform(ShaderFormatName);
100       Объявляет — ERHIFeatureLevel::Type FeatureLevel = GetMaxSupportedFeatureLevel(TargetedPlatform);
102       Если (FeatureLevel > RequestedFeatureLevel || RequestedFeatureLevel == ERHIFeatureLevel::Num)
104         Записывает в RequestedFeatureLevel значение FeatureLevel
108   Иначе
110     Вызывает FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("MetalMissingTargetError", "No Targeted RHI is set for this project, defaulting to SM5"))
111     Записывает в RequestedFeatureLevel значение ERHIFeatureLevel::SM5
114 Иначе
116   Если (Options.ForceSM6)
118     Записывает в RequestedFeatureLevel значение ERHIFeatureLevel::SM6
120   Иначе
120     Если (Options.ForceSM5)
122       Записывает в RequestedFeatureLevel значение ERHIFeatureLevel::SM5
124     Иначе
126       Вызывает check(Options.PreferES31 != 0)
127       Записывает в RequestedFeatureLevel значение ERHIFeatureLevel::ES3_1
131 Вызывает check(RequestedFeatureLevel != ERHIFeatureLevel::Num)
```

<a id="sym-1513255"></a>

## LoadDynamicRHIModule

Source/Runtime/RHI/Private/Apple/AppleDynamicRHI.cpp, строка 134 · function

```
IDynamicRHIModule * LoadDynamicRHIModule(ERHIFeatureLevel::Type & RequestedFeatureLevel)
```

AST · строки 134–149

```
136 Объявляет — IDynamicRHIModule* DynamicRHIModule = nullptr;
137 Объявляет — FAppleDynamicRHIOptions Options = { .All = 0 };
139 Если (!InitAppleDynamicRHIOptions(&Options))
141   Возвращает nullptr
144 Вызывает ComputeRequestedFeatureLevel(Options, RequestedFeatureLevel)
146 Записывает в DynamicRHIModule значение &FModuleManager::LoadModuleChecked<IDynamicRHIModule>(TEXT("MetalRHI"))
148 Возвращает DynamicRHIModule
```

<a id="sym-1513256"></a>

## PlatformCreateDynamicRHI

Source/Runtime/RHI/Private/Apple/AppleDynamicRHI.cpp, строка 156 · function

```
FDynamicRHI * PlatformCreateDynamicRHI()
```

AST · строки 156–177

```
158 Объявляет — FDynamicRHI* DynamicRHI = nullptr;
159 Объявляет — IDynamicRHIModule* DynamicRHIModule = nullptr;
160 Объявляет — ERHIFeatureLevel::Type RequestedFeatureLevel = ERHIFeatureLevel::Num;
162 Если (nullptr != (DynamicRHIModule = LoadDynamicRHIModule(RequestedFeatureLevel)))
164   Записывает в DynamicRHI значение DynamicRHIModule->CreateRHI(RequestedFeatureLevel)
167   Объявляет — FString FeatureLevelName;
168   Вызывает GetFeatureLevelName(GMaxRHIFeatureLevel, FeatureLevelName)
169   Объявляет — FString BindlessStatus = " ";
170   Ветка препроцессора — #if PLATFORM_SUPPORTS_BINDLESS_RENDERING
171     Записывает в BindlessStatus значение GRHIGlobals.bSupportsBindless ? TEXT(" Bindless ") : TEXT(" Bindful ")
173   Вызывает FApp::SetGraphicsRHI(FString::Printf(TEXT("Metal%s(%s)"), *BindlessStatus, *FeatureLevelName))
176 Возвращает DynamicRHI
```

<a id="sym-1513257"></a>

## UE::FIOSPlatformDynamicRHI::ShouldPreferFeatureLevelES31

Source/Runtime/RHI/Private/Apple/Platform/IOS/IOSPlatformDynamicRHI.h, строка 40 · function

```
bool UE::FIOSPlatformDynamicRHI::ShouldPreferFeatureLevelES31()
```

AST · строки 40–43

```
42 Возвращает FParse::Param(FCommandLine::Get(), TEXT("metal"))
```

<a id="sym-1513258"></a>

## UE::FIOSPlatformDynamicRHI::ShouldSupportMetalMobileSM5

Source/Runtime/RHI/Private/Apple/Platform/IOS/IOSPlatformDynamicRHI.h, строка 45 · function

```
bool UE::FIOSPlatformDynamicRHI::ShouldSupportMetalMobileSM5()
```

AST · строки 45–50

```
47 Объявляет — bool bSupportsMetalMobileSM5 = false;
48 Вызывает GConfig->GetBool(TEXT("/Script/IOSRuntimeSettings.IOSRuntimeSettings"), TEXT("bSupportsMetalMobileSM5"), bSupportsMetalMobileSM5, GEngineIni)
49 Возвращает (bSupportsMetalMobileSM5 || FParse::Param(FCommandLine::Get(), TEXT("metalmobilesm5"))) && !ShouldPreferFeatureLevelES31()
```

<a id="sym-1513259"></a>

## UE::FIOSPlatformDynamicRHI::ShouldSupportMetalMobileSM6

Source/Runtime/RHI/Private/Apple/Platform/IOS/IOSPlatformDynamicRHI.h, строка 52 · function

```
bool UE::FIOSPlatformDynamicRHI::ShouldSupportMetalMobileSM6()
```

AST · строки 52–57

```
54 Объявляет — bool bSupportsMetalMobileSM6 = false;
55 Вызывает GConfig->GetBool(TEXT("/Script/IOSRuntimeSettings.IOSRuntimeSettings"), TEXT("bSupportsMetalMobileSM6"), bSupportsMetalMobileSM6, GEngineIni)
56 Возвращает (bSupportsMetalMobileSM6 || FParse::Param(FCommandLine::Get(), TEXT("metalmobilesm6"))) && !ShouldPreferFeatureLevelES31()
```

<a id="sym-1513260"></a>

## UE::FIOSPlatformDynamicRHI::AddTargetedShaderFormats

Source/Runtime/RHI/Private/Apple/Platform/IOS/IOSPlatformDynamicRHI.h, строка 59 · function

```
void UE::FIOSPlatformDynamicRHI::AddTargetedShaderFormats(TArray<FString> & TargetedShaderFormats)
```

AST · строки 59–70

```
61 Если (ShouldSupportMetalMobileSM6())
63   Вызывает TargetedShaderFormats.Add(LegacyShaderPlatformToShaderFormat(SHADER_PLATFORM_METAL_SM6).ToString())
65 Если (ShouldSupportMetalMobileSM5())
67   Вызывает TargetedShaderFormats.Add(LegacyShaderPlatformToShaderFormat(SHADER_PLATFORM_METAL_SM5).ToString())
69 Вызывает TargetedShaderFormats.Add(LegacyShaderPlatformToShaderFormat(SHADER_PLATFORM_METAL_ES3_1).ToString())
```

<a id="sym-1513261"></a>

## UE::FMacPlatformDynamicRHI::ShouldPreferFeatureLevelES31

Source/Runtime/RHI/Private/Apple/Platform/Mac/MacPlatformDynamicRHI.h, строка 15 · function

```
bool UE::FMacPlatformDynamicRHI::ShouldPreferFeatureLevelES31()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 15–19

```
18 Возвращает false
```

<a id="sym-1513262"></a>

## UE::FMacPlatformDynamicRHI::AddTargetedShaderFormats

Source/Runtime/RHI/Private/Apple/Platform/Mac/MacPlatformDynamicRHI.h, строка 21 · function

```
void UE::FMacPlatformDynamicRHI::AddTargetedShaderFormats(TArray<FString> & TargetedShaderFormats)
```

AST · строки 21–24

```
23 Вызывает GConfig->GetArray(TEXT("/Script/MacTargetPlatform.MacTargetSettings"), TEXT("TargetedRHIs"), TargetedShaderFormats, GEngineIni)
```

<a id="sym-1513263"></a>

## GetBoundShaderStateCache

Source/Runtime/RHI/Private/BoundShaderStateCache.cpp, строка 18 · function

```
FBoundShaderStateCache & GetBoundShaderStateCache()
```

Границы Ctags · строки 18–21

```
20 Возвращает GBoundShaderStateCache
```

<a id="sym-1513264"></a>

## GetBoundShaderStateCache_Threadsafe

Source/Runtime/RHI/Private/BoundShaderStateCache.cpp, строка 24 · function

```
FBoundShaderStateCache_Threadsafe & GetBoundShaderStateCache_Threadsafe()
```

Границы Ctags · строки 24–27

```
26 Возвращает GBoundShaderStateCache_ThreadSafe
```

<a id="sym-1513265"></a>

## FCachedBoundShaderStateLink::FCachedBoundShaderStateLink

Source/Runtime/RHI/Private/BoundShaderStateCache.cpp, строка 32 · function

```
FCachedBoundShaderStateLink::FCachedBoundShaderStateLink(FRHIVertexDeclaration * VertexDeclaration,FRHIVertexShader * VertexShader,FRHIPixelShader * PixelShader,FRHIBoundShaderState * InBoundShaderState,bool bAddToSingleThreadedCache)
```

AST · строки 32–46

```
38 Инициализирует — : BoundShaderState(InBoundShaderState) , Key(VertexDeclaration,VertexShader,PixelShader) , bAddedToSingleThreadedCache(bAddToSingleThreadedCache)
42 Если (bAddToSingleThreadedCache)
44   Вызывает GetBoundShaderStateCache().Add(Key,this)
```

<a id="sym-1513266"></a>

## FCachedBoundShaderStateLink::FCachedBoundShaderStateLink

Source/Runtime/RHI/Private/BoundShaderStateCache.cpp, строка 48 · function

```
FCachedBoundShaderStateLink::FCachedBoundShaderStateLink(FRHIVertexDeclaration * VertexDeclaration,FRHIVertexShader * VertexShader,FRHIPixelShader * PixelShader,FRHIGeometryShader * GeometryShader,FRHIBoundShaderState * InBoundShaderState,bool bAddToSingleThreadedCache)
```

AST · строки 48–63

```
55 Инициализирует — : BoundShaderState(InBoundShaderState) , Key(VertexDeclaration, VertexShader, PixelShader, GeometryShader) , bAddedToSingleThreadedCache(bAddToSingleThreadedCache)
59 Если (bAddToSingleThreadedCache)
61   Вызывает GetBoundShaderStateCache().Add(Key, this)
```

<a id="sym-1513267"></a>

## FCachedBoundShaderStateLink::FCachedBoundShaderStateLink

Source/Runtime/RHI/Private/BoundShaderStateCache.cpp, строка 65 · function

```
FCachedBoundShaderStateLink::FCachedBoundShaderStateLink(FRHIMeshShader * MeshShader,FRHIAmplificationShader * AmplificationShader,FRHIPixelShader * PixelShader,FRHIBoundShaderState * InBoundShaderState,bool bAddToSingleThreadedCache)
```

AST · строки 65–79

```
71 Инициализирует — : BoundShaderState(InBoundShaderState) , Key(MeshShader, AmplificationShader, PixelShader) , bAddedToSingleThreadedCache(bAddToSingleThreadedCache)
75 Если (bAddToSingleThreadedCache)
77   Вызывает GetBoundShaderStateCache().Add(Key, this)
```

<a id="sym-1513268"></a>

## FCachedBoundShaderStateLink::~FCachedBoundShaderStateLink

Source/Runtime/RHI/Private/BoundShaderStateCache.cpp, строка 81 · function

```
FCachedBoundShaderStateLink::~FCachedBoundShaderStateLink()
```

AST · строки 81–88

```
83 Если (bAddedToSingleThreadedCache)
85   Вызывает GetBoundShaderStateCache().Remove(Key)
86   Записывает в bAddedToSingleThreadedCache значение false
```

<a id="sym-1513269"></a>

## GetCachedBoundShaderState

Source/Runtime/RHI/Private/BoundShaderStateCache.cpp, строка 90 · function

```
FCachedBoundShaderStateLink * GetCachedBoundShaderState(FRHIVertexDeclaration * VertexDeclaration,FRHIVertexShader * VertexShader,FRHIPixelShader * PixelShader,FRHIGeometryShader * GeometryShader,FRHIMeshShader * MeshShader,FRHIAmplificationShader * AmplificationShader)
```

AST · строки 90–113

```
99 Если (MeshShader)
102   Возвращает GetBoundShaderStateCache().FindRef( FBoundShaderStateLookupKey(MeshShader, AmplificationShader, PixelShader) )
106 Иначе
109   Возвращает GetBoundShaderStateCache().FindRef( FBoundShaderStateLookupKey(VertexDeclaration, VertexShader, PixelShader, GeometryShader) )
```

<a id="sym-1513270"></a>

## FCachedBoundShaderStateLink_Threadsafe::AddToCache

Source/Runtime/RHI/Private/BoundShaderStateCache.cpp, строка 116 · function

```
void FCachedBoundShaderStateLink_Threadsafe::AddToCache()
```

AST · строки 116–120

```
118 Объявляет — FScopeLock Lock(&BoundShaderStateCacheLock);
119 Вызывает GetBoundShaderStateCache_Threadsafe().Add(Key,this)
```

<a id="sym-1513271"></a>

## FCachedBoundShaderStateLink_Threadsafe::RemoveFromCache

Source/Runtime/RHI/Private/BoundShaderStateCache.cpp, строка 121 · function

```
void FCachedBoundShaderStateLink_Threadsafe::RemoveFromCache()
```

AST · строки 121–125

```
123 Объявляет — FScopeLock Lock(&BoundShaderStateCacheLock);
124 Вызывает GetBoundShaderStateCache_Threadsafe().Remove(Key)
```

<a id="sym-1513272"></a>

## GetCachedBoundShaderState_Threadsafe

Source/Runtime/RHI/Private/BoundShaderStateCache.cpp, строка 128 · function

```
FBoundShaderStateRHIRef GetCachedBoundShaderState_Threadsafe(FRHIVertexDeclaration * VertexDeclaration,FRHIVertexShader * VertexShader,FRHIPixelShader * PixelShader,FRHIGeometryShader * GeometryShader,FRHIMeshShader * MeshShader,FRHIAmplificationShader * AmplificationShader)
```

AST · строки 128–160

```
137 Объявляет — FScopeLock Lock(&BoundShaderStateCacheLock);
140 Объявляет — FCachedBoundShaderStateLink_Threadsafe* CachedBoundShaderStateLink;
141 Если (MeshShader)
143   Записывает в CachedBoundShaderStateLink значение GetBoundShaderStateCache_Threadsafe().FindRef( FBoundShaderStateLookupKey(MeshShader, AmplificationShader, PixelShader) )
147 Иначе
149   Записывает в CachedBoundShaderStateLink значение GetBoundShaderStateCache_Threadsafe().FindRef( FBoundShaderStateLookupKey(VertexDeclaration, VertexShader, PixelShader, GeometryShader) )
154 Если (CachedBoundShaderStateLink && CachedBoundShaderStateLink->BoundShaderState->IsValid())
157   Возвращает CachedBoundShaderStateLink->BoundShaderState
159 Возвращает FBoundShaderStateRHIRef()
```

<a id="sym-1513273"></a>

## EmptyCachedBoundShaderStates

Source/Runtime/RHI/Private/BoundShaderStateCache.cpp, строка 162 · function

```
void EmptyCachedBoundShaderStates()
```

AST · строки 162–166

```
164 Вызывает GetBoundShaderStateCache().Empty(0)
165 Вызывает GetBoundShaderStateCache_Threadsafe().Empty(0)
```

<a id="sym-1513274"></a>

## ParseShaderPlatform

Source/Runtime/RHI/Private/DataDrivenShaderPlatformInfo.cpp, строка 37 · function

```
EShaderPlatform ParseShaderPlatform(const TCHAR * String)
```

AST · строки 37–48

```
39 Цикл — for (int i = 0; i < (int)EShaderPlatform::SP_NumPlatforms; ++i)
41   Если (LexToString((EShaderPlatform)i, false).Equals(String, ESearchCase::IgnoreCase))
43     Возвращает (EShaderPlatform)i
47 Возвращает SP_NumPlatforms
```

<a id="sym-1513275"></a>

## GetSectionString

Source/Runtime/RHI/Private/DataDrivenShaderPlatformInfo.cpp, строка 51 · function

```
FString GetSectionString(const FConfigSection & Section,FName Key)
```

AST · строки 51–55

```
53 Объявляет — const FConfigValue* Value = Section.Find(Key);
54 Возвращает Value ? Value->GetValue() : FString()
```

<a id="sym-1513276"></a>

## GetSectionString

Source/Runtime/RHI/Private/DataDrivenShaderPlatformInfo.cpp, строка 58 · function

```
FName GetSectionString(const FConfigSection & Section,FName Key,FName DefaultValue)
```

AST · строки 58–62

```
60 Объявляет — const FConfigValue* Value = Section.Find(Key);
61 Возвращает Value ? *Value->GetValue() : DefaultValue
```

<a id="sym-1513277"></a>

## GetSectionBool

Source/Runtime/RHI/Private/DataDrivenShaderPlatformInfo.cpp, строка 65 · function

```
bool GetSectionBool(const FConfigSection & Section,FName Key,bool OriginalValue)
```

AST · строки 65–76

```
67 Объявляет — const FConfigValue* ConfigValue = Section.Find(Key);
68 Если (ConfigValue != nullptr)
70   Возвращает FCString::ToBool(*ConfigValue->GetValue())
72 Иначе
74   Возвращает OriginalValue
```

<a id="sym-1513278"></a>

## GetSectionUint

Source/Runtime/RHI/Private/DataDrivenShaderPlatformInfo.cpp, строка 79 · function

```
uint32 GetSectionUint(const FConfigSection & Section,FName Key,uint32 OriginalValue)
```

AST · строки 79–90

```
81 Объявляет — const FConfigValue* ConfigValue = Section.Find(Key);
82 Если (ConfigValue != nullptr)
84   Возвращает (uint32)FCString::Atoi(*ConfigValue->GetValue())
86 Иначе
88   Возвращает OriginalValue
```

<a id="sym-1513279"></a>

## GetSectionFeatureSupport

Source/Runtime/RHI/Private/DataDrivenShaderPlatformInfo.cpp, строка 93 · function

```
uint32 GetSectionFeatureSupport(const FConfigSection & Section,FName Key,uint32 OriginalValue)
```

AST · строки 93–118

```
95 Объявляет — const FConfigValue* ConfigValue = Section.Find(Key);
96 Если (ConfigValue != nullptr)
98   Объявляет — FString Value = ConfigValue->GetValue();
99   Если (Value == TEXT("Unsupported"))
101     Возвращает uint32(ERHIFeatureSupport::Unsupported)
103   Если (Value == TEXT("RuntimeDependent"))
105     Возвращает uint32(ERHIFeatureSupport::RuntimeDependent)
107   Иначе
107     Если (Value == TEXT("RuntimeGuaranteed"))
109       Возвращает uint32(ERHIFeatureSupport::RuntimeGuaranteed)
111     Иначе
113       Вызывает checkf(false, TEXT("Unknown ERHIFeatureSupport value \"%s\" for %s"), *Value, *Key.ToString())
117 Возвращает OriginalValue
```

<a id="sym-1513280"></a>

## GetSectionStaticShaderBindingLayoutSupport

Source/Runtime/RHI/Private/DataDrivenShaderPlatformInfo.cpp, строка 120 · function

```
uint32 GetSectionStaticShaderBindingLayoutSupport(const FConfigSection & Section,FName Key,uint32 OriginalValue)
```

AST · строки 120–145

```
122 Объявляет — const FConfigValue* ConfigValue = Section.Find(Key);
123 Если (ConfigValue != nullptr)
125   Объявляет — FString Value = ConfigValue->GetValue();
126   Если (Value == TEXT("Unsupported"))
128     Возвращает uint32(ERHIStaticShaderBindingLayoutSupport::Unsupported)
130   Если (Value == TEXT("RayTracingOnly"))
132     Возвращает uint32(ERHIStaticShaderBindingLayoutSupport::RayTracingOnly)
134   Иначе
134     Если (Value == TEXT("AllShaderTypes"))
136       Возвращает uint32(ERHIStaticShaderBindingLayoutSupport::AllShaderTypes)
138     Иначе
140       Вызывает checkf(false, TEXT("Unknown ERHIStaticShaderBindingLayoutSupport value \"%s\" for %s"), *Value, *Key.ToString())
144 Возвращает OriginalValue
```

<a id="sym-1513281"></a>

## FGenericDataDrivenShaderPlatformInfo::SetDefaultValues

Source/Runtime/RHI/Private/DataDrivenShaderPlatformInfo.cpp, строка 147 · function

```
void FGenericDataDrivenShaderPlatformInfo::SetDefaultValues()
```

AST · строки 147–164

```
149 Записывает в MaxFeatureLevel значение ERHIFeatureLevel::Num
150 Записывает в bSupportsMSAA значение true
151 Записывает в bSupportsUnrestrictedHalfFloatBuffers значение true
152 Записывает в bSupportsDOFHybridScattering значение true
153 Записывает в bSupportsHZBOcclusion значение true
154 Записывает в bSupportsWaterIndirectDraw значение true
155 Записывает в bSupportsAsyncPipelineCompilation значение true
156 Записывает в bSupportsVertexShaderSRVs значение true
157 Записывает в bSupportsVertexShaderUAVs значение uint32(ERHIFeatureSupport::Unsupported)
158 Записывает в bSupportsTypedBufferSRVs значение true
159 Записывает в bSupportsManualVertexFetch значение true
160 Записывает в bSupportsVolumeTextureAtomics значение true
161 Записывает в bSupportsClipDistance значение true
162 Записывает в bSupportsShaderPipelines значение true
163 Записывает в MaxSamplers значение 16
```

<a id="sym-1513282"></a>

## FGenericDataDrivenShaderPlatformInfo::ParseDataDrivenShaderInfo

Source/Runtime/RHI/Private/DataDrivenShaderPlatformInfo.cpp, строка 166 · function

```
void FGenericDataDrivenShaderPlatformInfo::ParseDataDrivenShaderInfo(const FConfigSection & Section,uint32 Index)
```

AST с фрагментами · строки 166–343

```
168 Объявляет — FGenericDataDrivenShaderPlatformInfo& Info = Infos[Index];
170 Записывает в Info.Language значение GetSectionString(Section, "Language", Info.Language)
171 Записывает в Info.ShaderFormat значение GetSectionString(Section, "ShaderFormat", Info.ShaderFormat)
172 Вызывает checkf(!Info.ShaderFormat.IsNone(), TEXT("Missing ShaderFormat for ShaderPlatform %s  ShaderFormat %s"), *Info.Name.ToString(), *Info.ShaderFormat.ToString())
174 Объявляет — const FConfigValue* MaxFeatureLevelValue = Section.Find("MaxFeatureLevel");
175 Если (MaxFeatureLevelValue)
177   Вызывает GetFeatureLevelFromName(MaxFeatureLevelValue->GetValue(), Info.MaxFeatureLevel)
180 Записывает в Info.ShaderPropertiesHash значение 0
181 Объявляет — FString ShaderPropertiesString = Info.Name.GetPlainNameString();
183 Операция — #define ADD_TO_PROPERTIES_STRING(SettingName, SettingValue) \ ShaderPropertiesString += TEXT(#SettingName); \ ShaderPropertiesString += FString::Printf(TEXT("_%d"), SettingValue);
187 Ветка препроцессора — #if WITH_EDITOR
188   Операция — #define ADD_PROPERTY_TO_SHADERPLATFORM_FUNCTIONMAP(SettingName, FunctionName) \ FGenericDataDrivenShaderPlatformInfo::PropertyToShaderPlatformFunctionMap.FindOrAdd(#SettingName) = &FunctionName;
190   Ветка препроцессора — #else
191     Операция — #define ADD_PROPERTY_TO_SHADERPLATFORM_FUNCTIONMAP(SettingName, FunctionName)
194 Операция — #define GET_SECTION_BOOL_HELPER(SettingName) \ Info.SettingName = GetSectionBool(Section, #SettingName, Info.SettingName); \ ADD_TO_PROPERTIES_STRING(SettingName, Info.SettingName)
198 Операция — #define GET_SECTION_INT_HELPER(SettingName) \ Info.SettingName = GetSectionUint(Section, #SettingName, Info.SettingName); \ ADD_TO_PROPERTIES_STRING(SettingName, Info.SettingName)
202 Операция — #define GET_SECTION_SUPPORT_HELPER(SettingName) \ Info.SettingName = GetSectionFeatureSupport(Section, #SettingName, Info.SettingName); \ ADD_TO_PROPERTIES_STRING(SettingName, Info.SettingName)
206 Операция — #define GET_SECTION_STATIC_SHADER_BINDING_LAYOUT_SUPPORT_HELPER(SettingName) \ Info.SettingName = GetSectionStaticShaderBindingLayoutSupport(Section, #SettingName, Info.SettingName); \ ADD_TO_PROPERTIES_STRING(SettingName, Info.SettingName)
213 Вызывает ADD_PROPERTY_TO_SHADERPLATFORM_FUNCTIONMAP(IsMobile, GetIsMobile)
214 Вызывает ADD_PROPERTY_TO_SHADERPLATFORM_FUNCTIONMAP(IsPC, GetIsPC)
215 Вызывает ADD_PROPERTY_TO_SHADERPLATFORM_FUNCTIONMAP(IsConsole, GetIsConsole)
217 Вызывает GET_SECTION_BOOL_HELPER(bIsMobile)
218 Вызывает GET_SECTION_BOOL_HELPER(bIsPC)
219 Вызывает GET_SECTION_BOOL_HELPER(bIsConsole)
220 Вызывает GET_SECTION_BOOL_HELPER(bIsAndroidOpenGLES)
221 Вызывает GET_SECTION_BOOL_HELPER(bSupportsDebugViewShaders)
222 Вызывает GET_SECTION_BOOL_HELPER(bSupportsMobileMultiView)
223 Вызывает GET_SECTION_BOOL_HELPER(bSupportsArrayTextureCompression)
224 Вызывает GET_SECTION_BOOL_HELPER(bSupportsDistanceFields)
225 Вызывает GET_SECTION_BOOL_HELPER(bSupportsDiaphragmDOF)
226 Вызывает GET_SECTION_BOOL_HELPER(bSupportsRGBColorBuffer)
227 Вызывает GET_SECTION_BOOL_HELPER(bSupportsPercentageCloserShadows)
228 Вызывает GET_SECTION_BOOL_HELPER(bSupportsIndexBufferUAVs)
229 Вызывает GET_SECTION_BOOL_HELPER(bSupportsInstancedStereo)
230 Вызывает GET_SECTION_SUPPORT_HELPER(SupportsMultiViewport)
231 Вызывает GET_SECTION_BOOL_HELPER(bSupportsMSAA)
232 Вызывает GET_SECTION_BOOL_HELPER(bSupports4ComponentUAVReadWrite)
233 Вызывает GET_SECTION_BOOL_HELPER(bSupportsShaderRootConstants)
234 Вызывает GET_SECTION_BOOL_HELPER(bSupportsShaderBundleDispatch)
235 Вызывает GET_SECTION_BOOL_HELPER(bSupportsRenderTargetWriteMask)
236 Вызывает GET_SECTION_BOOL_HELPER(bSupportsRayTracing)
237 Вызывает GET_SECTION_BOOL_HELPER(bSupportsRayTracingShaders)
238 Вызывает GET_SECTION_BOOL_HELPER(bSupportsInlineRayTracing)
239 Вызывает GET_SECTION_BOOL_HELPER(bInlineRayTracingRequiresBindless)
240 Вызывает GET_SECTION_BOOL_HELPER(bSupportsRayTracingCallableShaders)
241 Вызывает GET_SECTION_BOOL_HELPER(bSupportsRayTracingProceduralPrimitive)
242 Вызывает GET_SECTION_BOOL_HELPER(bSupportsRayTracingLinearSweptSpheres)
243 Вызывает GET_SECTION_BOOL_HELPER(bSupportsRayTracingTraversalStatistics)
244 Вызывает GET_SECTION_BOOL_HELPER(bSupportsRayTracingIndirectInstanceData)
245 Вызывает GET_SECTION_BOOL_HELPER(bSupportsRayTracingClusterOps)
246 Вызывает GET_SECTION_BOOL_HELPER(bSupportsPathTracing)
247 Вызывает GET_SECTION_BOOL_HELPER(bSupportsShaderExecutionReordering)
248 Вызывает GET_SECTION_BOOL_HELPER(bSupportsUnrestrictedHalfFloatBuffers)
249 Вызывает GET_SECTION_BOOL_HELPER(bSupportsGPUScene)
250 Вызывает GET_SECTION_BOOL_HELPER(bSupportsPrimitiveShaders)
251 Вызывает GET_SECTION_BOOL_HELPER(bSupportsUInt64ImageAtomics)
252 Вызывает GET_SECTION_BOOL_HELPER(bRequiresVendorExtensionsForAtomics)
253 Вызывает GET_SECTION_BOOL_HELPER(bSupportsNanite)
254 Вызывает GET_SECTION_BOOL_HELPER(bSupportsLumenGI)
255 Вызывает GET_SECTION_BOOL_HELPER(bSupportsSSDIndirect)
256 Вызывает GET_SECTION_BOOL_HELPER(bSupportsTemporalHistoryUpscale)
257 Вызывает GET_SECTION_BOOL_HELPER(bSupportsRTIndexFromVS)
258 Вызывает GET_SECTION_BOOL_HELPER(bSupportsIntrinsicWaveOnce)
259 Вызывает GET_SECTION_BOOL_HELPER(bSupportsConservativeRasterization)
260 Вызывает GET_SECTION_SUPPORT_HELPER(bSupportsWaveOperations)
261 Вызывает GET_SECTION_BOOL_HELPER(bSupportsWavePermute)
262 Вызывает GET_SECTION_INT_HELPER(MinimumWaveSize)
263 Вызывает GET_SECTION_INT_HELPER(MaximumWaveSize)
264 Вызывает GET_SECTION_BOOL_HELPER(bRequiresExplicit128bitRT)
265 Вызывает GET_SECTION_BOOL_HELPER(bSupportsGen5TemporalAA)
266 Вызывает GET_SECTION_BOOL_HELPER(bTargetsTiledGPU)
267 Вызывает GET_SECTION_BOOL_HELPER(bNeedsOfflineCompiler)
268 Вызывает GET_SECTION_BOOL_HELPER(bSupportsComputeFramework)
269 Вызывает GET_SECTION_BOOL_HELPER(bSupportsAnisotropicMaterials)
270 Вызывает GET_SECTION_BOOL_HELPER(bSupportsDualSourceBlending)
271 Вызывает GET_SECTION_BOOL_HELPER(bRequiresGeneratePrevTransformBuffer)
272 Вызывает GET_SECTION_BOOL_HELPER(bRequiresRenderTargetDuringRaster)
273 Вызывает GET_SECTION_BOOL_HELPER(bRequiresDisableForwardLocalLights)
274 Вызывает GET_SECTION_BOOL_HELPER(bCompileSignalProcessingPipeline)
275 Вызывает GET_SECTION_BOOL_HELPER(bSupportsMeshShadersTier0)
276 Вызывает GET_SECTION_BOOL_HELPER(bSupportsMeshShadersTier1)
277 Вызывает GET_SECTION_BOOL_HELPER(bSupportsMeshShadersWithClipDistance)
278 Вызывает GET_SECTION_INT_HELPER(MaxMeshShaderThreadGroupSize)
279 Вызывает GET_SECTION_BOOL_HELPER(bStripNaniteVertexShaders)
280 Вызывает GET_SECTION_BOOL_HELPER(bRequiresUnwrappedMeshShaderArgs)
281 Вызывает GET_SECTION_BOOL_HELPER(bSupportsPerPixelDBufferMask)
282 Вызывает GET_SECTION_BOOL_HELPER(bSupportsDxc)
283 Вызывает GET_SECTION_BOOL_HELPER(bSupportsVariableRateShading)
284 Вызывает GET_SECTION_BOOL_HELPER(bIsSPIRV)
285 Вызывает GET_SECTION_INT_HELPER(NumberOfComputeThreads)
287 Вызывает GET_SECTION_BOOL_HELPER(bWaterUsesSimpleForwardShading)
288 Вызывает GET_SECTION_BOOL_HELPER(bSupportsHairStrandGeometry)
289 Вызывает GET_SECTION_BOOL_HELPER(bSupportsDOFHybridScattering)
290 Вызывает GET_SECTION_BOOL_HELPER(bNeedsExtraMobileFrames)
291 Вызывает GET_SECTION_BOOL_HELPER(bSupportsHZBOcclusion)
292 Вызывает GET_SECTION_BOOL_HELPER(bSupportsWaterIndirectDraw)
293 Вызывает GET_SECTION_BOOL_HELPER(bSupportsAsyncPipelineCompilation)
294 Вызывает GET_SECTION_BOOL_HELPER(bSupportsVertexShaderSRVs)
295 Вызывает GET_SECTION_SUPPORT_HELPER(bSupportsVertexShaderUAVs)
296 Вызывает GET_SECTION_BOOL_HELPER(bSupportsTypedBufferSRVs)
297 Вызывает GET_SECTION_BOOL_HELPER(bSupportsManualVertexFetch)
298 Вызывает GET_SECTION_BOOL_HELPER(bRequiresReverseCullingOnMobile)
299 Вызывает GET_SECTION_BOOL_HELPER(bOverrideFMaterial_NeedsGBufferEnabled)
300 Вызывает GET_SECTION_BOOL_HELPER(bSupportsFFTBloom)
301 Вызывает GET_SECTION_BOOL_HELPER(bSupportsVertexShaderLayer)
302 Вызывает GET_SECTION_BOOL_HELPER(bSupportsBindless)
303 Вызывает GET_SECTION_BOOL_HELPER(bSupportsDescriptorRange)
304 Вызывает GET_SECTION_STATIC_SHADER_BINDING_LAYOUT_SUPPORT_HELPER(StaticShaderBindingLayoutSupport)
305 Вызывает GET_SECTION_BOOL_HELPER(bSupportsVolumeTextureAtomics)
306 Вызывает GET_SECTION_BOOL_HELPER(bSupportsROV)
307 Вызывает GET_SECTION_BOOL_HELPER(bSupportsOIT)
308 Вызывает GET_SECTION_SUPPORT_HELPER(bSupportsRealTypes)
309 Вызывает GET_SECTION_INT_HELPER(EnablesHLSL2021ByDefault)
310 Вызывает GET_SECTION_BOOL_HELPER(bSupportsSceneDataCompressedTransforms)
311 Вызывает GET_SECTION_BOOL_HELPER(bSupportsSwapchainUAVs)
312 Вызывает GET_SECTION_BOOL_HELPER(bSupportsClipDistance)
313 Вызывает GET_SECTION_BOOL_HELPER(bSupportsNNEShaders)
314 Вызывает GET_SECTION_BOOL_HELPER(bSupportsShaderPipelines)
315 Вызывает GET_SECTION_BOOL_HELPER(bSupportsUniformBufferObjects)
316 Вызывает GET_SECTION_BOOL_HELPER(bRequiresBindfulUtilityShaders)
317 Вызывает GET_SECTION_INT_HELPER(MaxSamplers)
318 Вызывает GET_SECTION_BOOL_HELPER(SupportsBarycentricsIntrinsics)
319 Вызывает GET_SECTION_SUPPORT_HELPER(SupportsBarycentricsSemantic)
320 Вызывает GET_SECTION_BOOL_HELPER(bSupportsWave64)
321 Вызывает GET_SECTION_BOOL_HELPER(bSupportsIndependentSamplers)
322 Вызывает GET_SECTION_BOOL_HELPER(bSupportsWorkGraphs)
323 Вызывает GET_SECTION_BOOL_HELPER(bSupportsWorkGraphsTier1_1)
324 Вызывает GET_SECTION_BOOL_HELPER(bSupportsDLSSShaders)
325 Вызывает GET_SECTION_BOOL_HELPER(bSupportsAdaptiveGBuffer)
326 Вызывает GET_SECTION_BOOL_HELPER(bSupportsSpecializationConstants)
327 Операция — #undef GET_SECTION_BOOL_HELPER
328 Операция — #undef GET_SECTION_INT_HELPER
329 Операция — #undef GET_SECTION_SUPPORT_HELPER
330 Операция — #undef ADD_TO_PROPERTIES_STRING
331 Операция — #undef ADD_PROPERTY_TO_SHADERPLATFORM_FUNCTIONMAP
333 Записывает в Info.ShaderPropertiesHash значение GetTypeHash(ShaderPropertiesString)
335 Ветка препроцессора — #if WITH_EDITOR
336   Объявляет — FDataDrivenShaderPlatformInfoEditorOnly& EditorInfo = DataDrivenShaderPlatformInfoEditorOnlyInfos[Index];
337   Объявляет — FText FriendlyName;
338   Вызывает FTextStringHelper::ReadFromBuffer(*GetSectionString(Section, FName("FriendlyName")), FriendlyName)
339   Записывает в EditorInfo.DeviceProfileToFriendlyName.FindOrAdd(NAME_None) значение FriendlyName
341   Записывает в EditorInfo.bCanUsePreviewPlatformForMaterialValidation значение GetSectionBool(Section, "bCanUsePreviewPlatformForMaterialValidation", false)
```

<a id="sym-1513283"></a>

## FGenericDataDrivenShaderPlatformInfo::Initialize

Source/Runtime/RHI/Private/DataDrivenShaderPlatformInfo.cpp, строка 345 · function

```
void FGenericDataDrivenShaderPlatformInfo::Initialize()
```

AST с фрагментами · строки 345–505

```
347 Объявляет — static bool bInitialized = false;
348 Если (bInitialized)
350   Завершает вызов без значения
352 Вызывает PlatformNameToShaderPlatformMap.Empty()
355 Объявляет — int32 NumDDInfoFiles = FDataDrivenPlatformInfoRegistry::GetNumDataDrivenIniFiles();
356 Объявляет — int32 CustomShaderPlatform = EShaderPlatform::SP_CUSTOM_PLATFORM_FIRST;
358 Операция — struct PlatformInfoAndPlatformEnum { FGenericDataDrivenShaderPlatformInfo Info; EShaderPlatform ShaderPlatform; }
364 Цикл — for (int32 Index = 0; Index < NumDDInfoFiles; Index++)
366   Объявляет — FConfigFile IniFile;
367   Объявляет — FString PlatformName;
369   Вызывает FDataDrivenPlatformInfoRegistry::LoadDataDrivenIniFile(Index, IniFile, PlatformName)
372   Перебор — for (const TPair<FString, FConfigSection>& Section : AsConst(IniFile))
374     Если (Section.Key.StartsWith(TEXT("ShaderPlatform ")))
376       Объявляет — const FString& SectionName = Section.Key;
377       Объявляет — const FConfigSection& SectionSettings = Section.Value;
380       Объявляет — const EShaderPlatform ShaderPlatform = ParseShaderPlatform(*SectionName.Mid(15));
381       Если (ShaderPlatform == SP_NumPlatforms)
383         Ветка препроцессора — #if DDPI_HAS_EXTENDED_PLATFORMINFO_DATA
384           Объявляет — const bool bIsEnabled = FDataDrivenPlatformInfoRegistry::GetPlatformInfo(PlatformName).bEnabledForUse;
385           Ветка препроцессора — #else
386             Объявляет — const bool bIsEnabled = true;
388         Вызывает UE_CLOGF(bIsEnabled, LogRHI, Warning, "Found an unknown shader platform %ls in a DataDriven ini file", *SectionName.Mid(15))
389         Переходит к следующей итерации — continue;
393       Записывает в Infos[ShaderPlatform].Name значение *SectionName.Mid(15)
394       Записывает в Infos[ShaderPlatform].PlatformName значение FName(*PlatformName)
395       Записывает в PlatformNameToShaderPlatformMap.FindOrAdd(Infos[ShaderPlatform].Name) значение ShaderPlatform
396       Вызывает ParseDataDrivenShaderInfo(SectionSettings, ShaderPlatform)
397       Записывает в Infos[ShaderPlatform].bContainsValidPlatformInfo значение true
399       Ветка препроцессора — #if WITH_EDITOR
400         Если (!FParse::Param(FCommandLine::Get(), TEXT("NoPreviewPlatforms")))
402           Объявляет — const TArray<FPreviewPlatformMenuItem>* Items = FDataDrivenPlatformInfoRegistry::GetMenuItemForShaderPlatformName(Infos[ShaderPlatform].Name);
403           Если (!Items)
405             Переходит к следующей итерации — continue;
408           Объявляет — const EShaderPlatform PreviewShaderPlatform = EShaderPlatform(CustomShaderPlatform++);
409           Вызывает ParseDataDrivenShaderInfo(SectionSettings, PreviewShaderPlatform)
410           Объявляет — FGenericDataDrivenShaderPlatformInfo& PreviewInfo = Infos[PreviewShaderPlatform];
411           Объявляет — FDataDrivenShaderPlatformInfoEditorOnly& PreviewEditorInfo = DataDrivenShaderPlatformInfoEditorOnlyInfos[PreviewShaderPlatform];
412           Записывает в PreviewEditorInfo.PreviewShaderPlatformParent значение ShaderPlatform
414           Перебор — for (bool bFirst = true; const FPreviewPlatformMenuItem& Item : *Items)
416             Если (bFirst)
418               Записывает в PreviewInfo.Name значение Item.PreviewShaderPlatformName
419               Записывает в PreviewInfo.PlatformName значение Infos[ShaderPlatform].PlatformName
420               Записывает в PreviewInfo.bIsPreviewPlatform значение true
421               Записывает в PreviewInfo.bContainsValidPlatformInfo значение true
422               Объявляет — ERHIFeatureLevel::Type PreviewFeatureLevel = ERHIFeatureLevel::Num;
423               Если (GetFeatureLevelFromName(Item.PreviewFeatureLevelName, PreviewFeatureLevel))
425                 Записывает в PreviewInfo.MaxFeatureLevel значение PreviewFeatureLevel
428               Записывает в PlatformNameToShaderPlatformMap.FindOrAdd(PreviewInfo.Name) значение PreviewShaderPlatform
429               Записывает в bFirst значение false
432             Если (!Item.OptionalFriendlyNameOverride.IsEmpty())
434               Записывает в PreviewEditorInfo.DeviceProfileToFriendlyName.FindOrAdd(Item.DeviceProfileName) значение Item.OptionalFriendlyNameOverride
436             Иначе
438               Записывает в PreviewEditorInfo.DeviceProfileToFriendlyName.FindOrAdd(Item.DeviceProfileName) значение GetFriendlyName(PreviewShaderPlatform)
444     Ветка препроцессора — #if WITH_EDITOR
445       Объявляет — else if (Section.Key.StartsWith(TEXT("PreviewShaderPlatform ")))
447       Объявляет — const FString& SectionName = Section.Key;
448       Объявляет — const FConfigSection& SectionSettings = Section.Value;
451       Объявляет — const EShaderPlatform ShaderPlatform = EShaderPlatform(CustomShaderPlatform++);
452       Объявляет — FGenericDataDrivenShaderPlatformInfo& Info = Infos[ShaderPlatform];
454       Объявляет — const FString ParentShaderPlatformName = GetSectionString(SectionSettings, "ParentShaderPlatform");
455       Если (!ParentShaderPlatformName.IsEmpty())
457         Объявляет — const EShaderPlatform ParentShaderPlatform = ParseShaderPlatform(*ParentShaderPlatformName);
459         Если (IsValid(ParentShaderPlatform))
461           Объявляет — const FGenericDataDrivenShaderPlatformInfo& ParentInfo = Infos[ParentShaderPlatform];
462           Записывает в Info значение ParentInfo
466       Записывает в Info.Name значение *SectionName.Mid(22)
468       Вызывает ParseDataDrivenShaderInfo(SectionSettings, ShaderPlatform)
469       Записывает в Info.bContainsValidPlatformInfo значение true
470       Записывает в Info.bIsPreviewPlatform значение true
472       Объявляет — ERHIFeatureLevel::Type PreviewFeatureLevel = ERHIFeatureLevel::Num;
473       Если (GetFeatureLevelFromName(GetSectionString(SectionSettings, "PreviewFeatureLevel"), PreviewFeatureLevel))
475         Записывает в Info.MaxFeatureLevel значение PreviewFeatureLevel
478       Записывает в PlatformNameToShaderPlatformMap.FindOrAdd(Info.Name) значение ShaderPlatform
480       Записывает в DataDrivenShaderPlatformInfoEditorOnlyInfos[ShaderPlatform].PreviewShaderPlatformParent значение ShaderPlatform
482       Объявляет — const TArray<FPreviewPlatformMenuItem>* Items = FDataDrivenPlatformInfoRegistry::GetMenuItemForShaderPlatformName(Info.Name);
483       Если (!Items)
485         Переходит к следующей итерации — continue;
488       Перебор — for (const FPreviewPlatformMenuItem & Item : *Items)
490         Объявляет — FDataDrivenShaderPlatformInfoEditorOnly& PreviewEditorInfo = DataDrivenShaderPlatformInfoEditorOnlyInfos[ShaderPlatform];
491         Если (!Item.OptionalFriendlyNameOverride.IsEmpty())
493           Записывает в PreviewEditorInfo.DeviceProfileToFriendlyName.FindOrAdd(Item.DeviceProfileName) значение Item.OptionalFriendlyNameOverride
495         Иначе
497           Записывает в PreviewEditorInfo.DeviceProfileToFriendlyName.FindOrAdd(Item.DeviceProfileName) значение GetFriendlyName(ShaderPlatform)
504 Записывает в bInitialized значение true
```

<a id="sym-1513284"></a>

## FGenericDataDrivenShaderPlatformInfo::UpdatePreviewPlatforms

Source/Runtime/RHI/Private/DataDrivenShaderPlatformInfo.cpp, строка 508 · function

```
void FGenericDataDrivenShaderPlatformInfo::UpdatePreviewPlatforms()
```

AST · строки 508–628

```
510 Цикл — for (int32 PlatformIndex=0; PlatformIndex < SP_NumPlatforms; PlatformIndex++)
512   Объявляет — const EShaderPlatform PreviewPlatform = EShaderPlatform(PlatformIndex);
513   Если (IsValid(PreviewPlatform) && GetIsPreviewPlatform(PreviewPlatform))
515     Объявляет — const ERHIFeatureLevel::Type PreviewFeatureLevel = Infos[PreviewPlatform].MaxFeatureLevel;
516     Объявляет — const EShaderPlatform RuntimePlatform = GRHIGlobals.ShaderPlatformForFeatureLevel[PreviewFeatureLevel];
518     Если (RuntimePlatform < SP_NumPlatforms)
520       Объявляет — FGenericDataDrivenShaderPlatformInfo& PreviewInfo = Infos[PreviewPlatform];
521       Объявляет — const FGenericDataDrivenShaderPlatformInfo& RuntimeInfo = Infos[RuntimePlatform];
523       Объявляет — FDataDrivenShaderPlatformInfoEditorOnly& PreviewEditorInfo = DataDrivenShaderPlatformInfoEditorOnlyInfos[PreviewPlatform];
524       Записывает в PreviewEditorInfo.RuntimePlatform значение RuntimePlatform
526       Операция — #define PREVIEW_USE_RUNTIME_VALUE(SettingName) \ PreviewInfo.SettingName = RuntimeInfo.SettingName
529       Операция — #define PREVIEW_DISABLE_IF_RUNTIME_UNSUPPORTED(SettingName) \ PreviewInfo.SettingName &= RuntimeInfo.SettingName
532       Операция — #define PREVIEW_FORCE_SETTING(SettingName, Value) \ PreviewInfo.SettingName = (Value)
535       Операция — #define PREVIEW_FORCE_DISABLE(SettingName) \ PREVIEW_FORCE_SETTING(SettingName, false)
539       Вызывает PREVIEW_USE_RUNTIME_VALUE(ShaderFormat)
540       Вызывает PREVIEW_USE_RUNTIME_VALUE(Language)
541       Вызывает PREVIEW_USE_RUNTIME_VALUE(bSupportsDxc)
542       Вызывает PREVIEW_USE_RUNTIME_VALUE(bIsSPIRV)
545       Вызывает PREVIEW_FORCE_SETTING(bIsPC, true)
546       Вызывает PREVIEW_FORCE_SETTING(bSupportsDebugViewShaders, true)
547       Вызывает PREVIEW_FORCE_SETTING(bIsConsole, false)
552       Если (PreviewInfo.bSupportsMobileMultiView && !RuntimeInfo.bSupportsMobileMultiView)
554         Вызывает PREVIEW_USE_RUNTIME_VALUE(bSupportsInstancedStereo)
555         Вызывает PREVIEW_USE_RUNTIME_VALUE(bSupportsVertexShaderLayer)
557       Иначе
559         Вызывает PREVIEW_DISABLE_IF_RUNTIME_UNSUPPORTED(bSupportsInstancedStereo)
560         Вызывает PREVIEW_DISABLE_IF_RUNTIME_UNSUPPORTED(bSupportsVertexShaderLayer)
564       Вызывает PREVIEW_DISABLE_IF_RUNTIME_UNSUPPORTED(bSupportsNanite)
565       Вызывает PREVIEW_DISABLE_IF_RUNTIME_UNSUPPORTED(bSupportsLumenGI)
566       Вызывает PREVIEW_DISABLE_IF_RUNTIME_UNSUPPORTED(bSupportsPrimitiveShaders)
567       Вызывает PREVIEW_DISABLE_IF_RUNTIME_UNSUPPORTED(bSupportsUInt64ImageAtomics)
568       Вызывает PREVIEW_DISABLE_IF_RUNTIME_UNSUPPORTED(bSupportsGen5TemporalAA)
569       Вызывает PREVIEW_DISABLE_IF_RUNTIME_UNSUPPORTED(bSupportsMeshShadersTier0)
570       Вызывает PREVIEW_DISABLE_IF_RUNTIME_UNSUPPORTED(bSupportsMeshShadersTier1)
571       Вызывает PREVIEW_DISABLE_IF_RUNTIME_UNSUPPORTED(bStripNaniteVertexShaders)
572       Вызывает PREVIEW_DISABLE_IF_RUNTIME_UNSUPPORTED(bSupportsMobileMultiView)
573       Вызывает PREVIEW_DISABLE_IF_RUNTIME_UNSUPPORTED(SupportsBarycentricsIntrinsics)
574       Вызывает PREVIEW_DISABLE_IF_RUNTIME_UNSUPPORTED(SupportsBarycentricsSemantic)
577       Вызывает PREVIEW_USE_RUNTIME_VALUE(bSupportsSpecializationConstants)
578       Вызывает PREVIEW_USE_RUNTIME_VALUE(bSupportsGPUScene)
579       Вызывает PREVIEW_USE_RUNTIME_VALUE(MaxMeshShaderThreadGroupSize)
580       Вызывает PREVIEW_USE_RUNTIME_VALUE(bSupportsSceneDataCompressedTransforms)
581       Вызывает PREVIEW_USE_RUNTIME_VALUE(bSupportsVertexShaderSRVs)
582       Вызывает PREVIEW_USE_RUNTIME_VALUE(bSupportsVertexShaderUAVs)
583       Вызывает PREVIEW_USE_RUNTIME_VALUE(bSupportsTypedBufferSRVs)
584       Вызывает PREVIEW_USE_RUNTIME_VALUE(bSupportsManualVertexFetch)
585       Вызывает PREVIEW_USE_RUNTIME_VALUE(bSupportsRealTypes)
586       Вызывает PREVIEW_USE_RUNTIME_VALUE(bSupportsUniformBufferObjects)
587       Вызывает PREVIEW_USE_RUNTIME_VALUE(bRequiresBindfulUtilityShaders)
588       Вызывает PREVIEW_USE_RUNTIME_VALUE(EnablesHLSL2021ByDefault)
590       Вызывает PREVIEW_USE_RUNTIME_VALUE(bSupportsInlineRayTracing)
591       Вызывает PREVIEW_USE_RUNTIME_VALUE(bInlineRayTracingRequiresBindless)
592       Вызывает PREVIEW_USE_RUNTIME_VALUE(bSupportsRayTracingShaders)
593       Вызывает PREVIEW_USE_RUNTIME_VALUE(bSupportsBindless)
594       Вызывает PREVIEW_USE_RUNTIME_VALUE(bSupportsDescriptorRange)
595       Вызывает PREVIEW_USE_RUNTIME_VALUE(StaticShaderBindingLayoutSupport)
597       Вызывает PREVIEW_USE_RUNTIME_VALUE(bSupportsRayTracingClusterOps)
600       Вызывает PREVIEW_FORCE_DISABLE(bSupportsShaderRootConstants)
601       Вызывает PREVIEW_FORCE_DISABLE(bSupportsShaderBundleDispatch)
602       Вызывает PREVIEW_FORCE_DISABLE(bSupportsRenderTargetWriteMask)
603       Вызывает PREVIEW_FORCE_DISABLE(bSupportsIntrinsicWaveOnce)
604       Вызывает PREVIEW_FORCE_DISABLE(bSupportsDOFHybridScattering)
605       Вызывает PREVIEW_FORCE_DISABLE(bSupports4ComponentUAVReadWrite)
608       Если (IsMetalPlatform(GMaxRHIShaderPlatform))
610         Вызывает PREVIEW_FORCE_SETTING(bSupportsBindless, Infos[GMaxRHIShaderPlatform].bSupportsBindless)
611         Вызывает PREVIEW_FORCE_SETTING(bSupportsSceneDataCompressedTransforms, Infos[GMaxRHIShaderPlatform].bSupportsSceneDataCompressedTransforms)
615       Записывает в PreviewInfo.bContainsValidPlatformInfo значение true
619       Записывает в PreviewInfo.ShaderPropertiesHash значение HashCombine(PreviewInfo.ShaderPropertiesHash, RuntimeInfo.ShaderPropertiesHash)
621       Операция — #undef PREVIEW_FORCE_DISABLE
622       Операция — #undef PREVIEW_FORCE_SETTING
623       Операция — #undef PREVIEW_DISABLE_IF_RUNTIME_UNSUPPORTED
624       Операция — #undef PREVIEW_USE_RUNTIME_VALUE
```

<a id="sym-1513285"></a>

## FGenericDataDrivenShaderPlatformInfo::GetFriendlyName

Source/Runtime/RHI/Private/DataDrivenShaderPlatformInfo.cpp, строка 630 · function

```
FText FGenericDataDrivenShaderPlatformInfo::GetFriendlyName(EShaderPlatform Platform,FName DeviceProfileName)
```

AST · строки 630–645

```
632 Если (IsRunningCommandlet() || GUsingNullRHI)
634   Возвращает FText()
636 Вызывает check(IsValid(Platform))
638 Объявляет — TMap<FName, FText>& DeviceProfileToFriendlyName = DataDrivenShaderPlatformInfoEditorOnlyInfos[Platform].DeviceProfileToFriendlyName;
639 Если (FText* FriendlyName = DeviceProfileToFriendlyName.Find(DeviceProfileName))
641   Возвращает *FriendlyName
644 Возвращает FText::FromName(DeviceProfileName)
```

<a id="sym-1513286"></a>

## FGenericDataDrivenShaderPlatformInfo::GetPreviewShaderPlatformParent

Source/Runtime/RHI/Private/DataDrivenShaderPlatformInfo.cpp, строка 647 · function

```
const EShaderPlatform FGenericDataDrivenShaderPlatformInfo::GetPreviewShaderPlatformParent(EShaderPlatform Platform)
```

AST · строки 647–651

```
649 Вызывает check(IsValid(Platform))
650 Возвращает DataDrivenShaderPlatformInfoEditorOnlyInfos[Platform].PreviewShaderPlatformParent
```

<a id="sym-1513287"></a>

## FGenericDataDrivenShaderPlatformInfo::GetPreviewRuntimePlatform

Source/Runtime/RHI/Private/DataDrivenShaderPlatformInfo.cpp, строка 653 · function

```
const EShaderPlatform FGenericDataDrivenShaderPlatformInfo::GetPreviewRuntimePlatform(EShaderPlatform Platform)
```

AST · строки 653–658

```
655 Вызывает check(IsValid(Platform))
656 Вызывает check(GetIsPreviewPlatform(Platform))
657 Возвращает DataDrivenShaderPlatformInfoEditorOnlyInfos[Platform].RuntimePlatform
```

<a id="sym-1513288"></a>

## FGenericDataDrivenShaderPlatformInfo::CanUseForMaterialValidation

Source/Runtime/RHI/Private/DataDrivenShaderPlatformInfo.cpp, строка 660 · function

```
const bool FGenericDataDrivenShaderPlatformInfo::CanUseForMaterialValidation(EShaderPlatform Platform)
```

AST · строки 660–664

```
662 Вызывает check(IsValid(Platform))
663 Возвращает DataDrivenShaderPlatformInfoEditorOnlyInfos[Platform].bCanUsePreviewPlatformForMaterialValidation || !Infos[Platform].bIsPreviewPlatform
```

<a id="sym-1513289"></a>

## FGenericDataDrivenShaderPlatformInfo::GetPreferredShaderCodeFormat

Source/Runtime/RHI/Private/DataDrivenShaderPlatformInfo.cpp, строка 666 · function

```
FName FGenericDataDrivenShaderPlatformInfo::GetPreferredShaderCodeFormat(EShaderPlatform Platform)
```

AST · строки 666–669

```
668 Возвращает FDataDrivenShaderPlatformInfo::GetIsPreviewPlatform(Platform) ? GRHIGlobals.PreferredPreviewShaderCodeFormat : NAME_None
```

<a id="sym-1513290"></a>

## FGenericDataDrivenShaderPlatformInfo::GetShaderPlatformFromName

Source/Runtime/RHI/Private/DataDrivenShaderPlatformInfo.cpp, строка 673 · function

```
const EShaderPlatform FGenericDataDrivenShaderPlatformInfo::GetShaderPlatformFromName(const FName ShaderPlatformName)
```

AST · строки 673–680

```
675 Если (EShaderPlatform* ShaderPlatform = PlatformNameToShaderPlatformMap.Find(ShaderPlatformName))
677   Возвращает *ShaderPlatform
679 Возвращает SP_NumPlatforms
```

<a id="sym-1513291"></a>

## InitNullRHI

Source/Runtime/RHI/Private/DynamicRHI.cpp, строка 60 · function

```
void InitNullRHI()
```

AST · строки 60–79

```
63 Объявляет — IDynamicRHIModule* DynamicRHIModule = &FModuleManager::LoadModuleChecked<IDynamicRHIModule>(TEXT("NullDrv"));
65 Если ((DynamicRHIModule == 0) || !DynamicRHIModule->IsSupported())
67   Вызывает FMessageDialog::Open( EAppMsgType::Ok, NSLOCTEXT("DynamicRHI", "NullDrvFailure", "NullDrv failure?"))
68   Вызывает FPlatformMisc::RequestExit(true, TEXT("InitNullRHI"))
71 Записывает в GDynamicRHI значение DynamicRHIModule->CreateRHI()
72 Вызывает GDynamicRHI->Init()
74 Записывает в GUsingNullRHI значение true
75 Записывает в GRHISupportsTextureStreaming значение false
78 Вызывает FGenericCrashContext::SetEngineData(TEXT("RHI.RHIName"), TEXT("NullRHI"))
```

<a id="sym-1513292"></a>

## RHIDetectAndWarnOfBadDrivers

Source/Runtime/RHI/Private/DynamicRHI.cpp, строка 82 · function

```
void RHIDetectAndWarnOfBadDrivers(bool bHasEditorToken)
```

AST · строки 82–256

```
85 Если (bDriverDenylistMessageShown)
87   Завершает вызов без значения
90 Если (GRHIVendorId == 0)
92   Вызывает UE_LOGF(LogRHI, Log, "Skipping driver check, no vendor ID set.")
93   Завершает вызов без значения
96 Вызывает UE_LOGF(LogRHI, Log, "Performing driver check for denylisted drivers.")
98 Объявляет — FGPUDriverInfo DriverInfo;
99 Записывает в DriverInfo.VendorId значение GRHIVendorId
100 Записывает в DriverInfo.AdapterGeneration значение GRHIGlobals.GpuInfo.AdapterGeneration
101 Записывает в DriverInfo.DeviceDescription значение GRHIAdapterName
102 Записывает в DriverInfo.ProviderName значение TEXT("Unknown")
103 Записывает в DriverInfo.InternalDriverVersion значение GRHIAdapterInternalDriverVersion
104 Записывает в DriverInfo.UserDriverVersion значение GRHIAdapterUserDriverVersion
105 Записывает в DriverInfo.DriverDate значение GRHIAdapterDriverDate
106 Записывает в DriverInfo.RHIName значение GDynamicRHI ? GDynamicRHI->GetName() : FString()
111 Если (DriverInfo.IsValid() && !GRHIDeviceIsAMDPreGCNArchitecture)
113   Объявляет — TArray<FString> DeviceCanUpdateDriverList;
114   Вызывает GConfig->GetArray(TEXT("Devices"), TEXT("DeviceCanUpdateDriverList"), DeviceCanUpdateDriverList, GHardwareIni)
116   Объявляет — bool bVendorHasEntries = false;
117   Объявляет — bool bDeviceCanUpdateDriver = false;
118   Перебор — for (const FString& DeviceCanUpdateDriverString : DeviceCanUpdateDriverList)
120     Объявляет — const TCHAR* Line = *DeviceCanUpdateDriverString;
122     Объявляет — FString VendorId;
123     Вызывает FParse::Value(Line + 1, TEXT("VendorId="), VendorId)
124     Объявляет — uint32 VendorIdInt = FParse::HexNumber(*VendorId);
126     Объявляет — FString DeviceId;
127     Вызывает FParse::Value(Line + 1, TEXT("DeviceId="), DeviceId)
128     Объявляет — uint32 DeviceIdInt = FParse::HexNumber(*DeviceId);
130     Обновляет bVendorHasEntries операцией |= с DriverInfo.VendorId && DriverInfo.VendorId == VendorIdInt
132     Если (DriverInfo.VendorId && GRHIDeviceId && DriverInfo.VendorId == VendorIdInt && GRHIDeviceId == DeviceIdInt)
135       Объявляет — int32 DriverGeneration = 0;
136       Если (FParse::Value(Line + 1, TEXT("DriverGeneration="), DriverGeneration) && (DriverGeneration > 0))
139         Записывает в DriverInfo.AdapterGeneration значение DriverGeneration
140         Вызывает UE_LOGF(LogRHI, Log, "Overriding AdapterGeneration %u with DriverGeneration %d", GRHIGlobals.GpuInfo.AdapterGeneration, DriverGeneration)
141         Записывает в GRHIGlobals.GpuInfo.AdapterGeneration значение DriverGeneration
144       Записывает в bDeviceCanUpdateDriver значение true
145       Выходит из ближайшего цикла или switch — break;
149   Объявляет — FGPUDriverHelper DetectedGPUHardware(DriverInfo);
150   Объявляет — TOptional<FDriverDenyListEntry> DenyListEntry = DetectedGPUHardware.FindDriverDenyListEntry();
152   Записывает в GRHIAdapterDriverOnDenyList значение DenyListEntry.IsSet() && DenyListEntry->IsValid()
153   Вызывает FGenericCrashContext::SetEngineData(TEXT("RHI.DriverDenylisted"), GRHIAdapterDriverOnDenyList ? TEXT("true") : TEXT("false"))
155   Если (!GRHIAdapterDriverOnDenyList)
157     Завершает вызов без значения
160   Объявляет — const FString SuggestedDriverString = DetectedGPUHardware.FindSuggestedDriverVersion();
161   Вызывает UE_LOGF(LogRHI, Warning, "Out of date driver found. Using: '%ls' Suggested: '%ls'", *DriverInfo.UserDriverVersion, (SuggestedDriverString.IsEmpty() ? TEXT("Unknown") : *SuggestedDriverString))
165   Объявляет — bool bShowPrompt = bDeviceCanUpdateDriver || !bVendorHasEntries;
166   Записывает в bShowPrompt значение bShowPrompt && !FApp::IsUnattended() && GWarnOfBadDrivers != 0
168   Если (bShowPrompt)
170     Вызывает UE_LOGF(LogRHI, Log, "Current driver is denylisted.")
173     Объявляет — FString VendorString = DriverInfo.ProviderName;
174     Объявляет — FText HyperlinkText;
175     Если (DriverInfo.IsNVIDIA())
177       Записывает в VendorString значение TEXT("NVIDIA")
178       Записывает в HyperlinkText значение NSLOCTEXT("MessageDialog", "DriverDownloadLinkNVIDIA", "https://www.nvidia.com/download/index.aspx")
180     Иначе
180       Если (DriverInfo.IsAMD())
182         Записывает в VendorString значение TEXT("AMD")
183         Записывает в HyperlinkText значение NSLOCTEXT("MessageDialog", "DriverDownloadLinkAMD", "https://www.amd.com/en/support")
185       Иначе
185         Если (DriverInfo.IsIntel())
187           Записывает в VendorString значение TEXT("Intel")
188           Записывает в HyperlinkText значение NSLOCTEXT("MessageDialog", "DriverDownloadLinkIntel", "https://downloadcenter.intel.com/product/80939/Graphics")
190         Иначе
190           Если (DriverInfo.IsQualcomm())
192             Записывает в VendorString значение TEXT("Qualcomm")
193             Записывает в HyperlinkText значение NSLOCTEXT("MessageDialog", "DriverDownloadLinkQualcomm", "https://softwarecenter.qualcomm.com/catalog/item/Windows_Graphics_Driver")
196     Объявляет — FFormatNamedArguments Args;
197     Вызывает Args.Add(TEXT("AdapterName"), FText::FromString(DriverInfo.DeviceDescription))
198     Вызывает Args.Add(TEXT("Vendor"), FText::FromString(VendorString))
199     Вызывает Args.Add(TEXT("Hyperlink"), HyperlinkText)
200     Вызывает Args.Add(TEXT("InstalledVer"), FText::FromString(DriverInfo.UserDriverVersion))
203     Если (!SuggestedDriverString.IsEmpty())
206       Если (!DenyListEntry->AppliesToLatestDrivers())
208         Вызывает Args.Add(TEXT("RecommendedVer"), FText::Format(NSLOCTEXT("MessageDialog", "SuggestedDriverOrLatest", "{0} or latest driver available"), FText::FromString(SuggestedDriverString)))
210       Иначе
212         Вызывает Args.Add(TEXT("RecommendedVer"), FText::FromString(SuggestedDriverString))
215     Иначе
217       Вызывает ensureMsgf(!DenyListEntry->AppliesToLatestDrivers(), TEXT("Latest drivers are denylisted but no recommended driver driver has been provided"))
218       Вызывает Args.Add(TEXT("RecommendedVer"), NSLOCTEXT("MessageDialog", "LatestDriver", "latest driver available"))
221     Объявляет — FText LocalizedMsg;
222     Если (DenyListEntry->RHINameConstraint)
224       Вызывает Args.Add(TEXT("RHI"), FText::FromString(*DenyListEntry->RHINameConstraint))
225       Записывает в LocalizedMsg значение FText::Format(NSLOCTEXT("MessageDialog", "VideoCardDriverRHIIssueReport", "The installed version of the {Vendor} graphics driver has known issues in {RHI}.\nPlease install the recommended driver version or switch to a different rendering API.\n\nWould you like to visit the following URL to download the driver?\n\n{Hyperlink}\n\n{AdapterName}\nInstalled: {InstalledVer}\nRecommended: {RecommendedVer}"), Args)
227     Иначе
229       Записывает в LocalizedMsg значение FText::Format(NSLOCTEXT("MessageDialog", "VideoCardDriverIssueReport", "The installed version of the {Vendor} graphics driver has known issues.\nPlease install the recommended driver version.\n\nWould you like to visit the following URL to download the driver?\n\n{Hyperlink}\n\n{AdapterName}\nInstalled: {InstalledVer}\nRecommended: {RecommendedVer}"), Args)
233     Объявляет — FText Title = NSLOCTEXT("MessageDialog", "TitleVideoCardDriverIssue", "WARNING: Known issues with graphics driver");
234     Объявляет — const double DialogStartTime = FPlatformTime::Seconds();
235     Объявляет — EAppReturnType::Type Response = FMessageDialog::Open(EAppMsgType::YesNo, LocalizedMsg, Title);
236     Вызывает FBootProfiling::AddBlockingDialogDuration(FPlatformTime::Seconds() - DialogStartTime)
237     Если (Response == EAppReturnType::Yes)
239       Вызывает FPlatformProcess::LaunchURL(*HyperlinkText.ToString(), nullptr, nullptr)
241     Ветка препроцессора — #if !UE_BUILD_SHIPPING
242       Если (GBadDriverWarningIsFatal)
245         Вызывает UE_LOGF(LogRHI, Fatal, "Fatal crash requested when graphics drivers are out of date.\n" "To prevent this crash, please update drivers.")
249     Записывает в bDriverDenylistMessageShown значение true
251   Иначе
253     Вызывает UE_LOGF(LogRHI, Warning, "Running with bad GPU drivers but warning dialog will not be shown: bDeviceCanUpdateDriver=%d, VendorHasEntries=%d, IsUnattended=%d, r.WarnOfBadDrivers=%d", bDeviceCanUpdateDriver, bVendorHasEntries, FApp::IsUnattended(), GWarnOfBadDrivers)
```

<a id="sym-1513293"></a>

## RHIDetectAndWarnOfBadDrivers

Source/Runtime/RHI/Private/DynamicRHI.cpp, строка 258 · function

```
void RHIDetectAndWarnOfBadDrivers(bool bHasEditorToken)
```

AST · строки 258–288

```
261 Если (bDriverDenylistMessageShown)
263   Завершает вызов без значения
266 Если (!GWarnOfBadDrivers || GRHIVendorId == 0 || bHasEditorToken || FApp::IsUnattended())
268   Завершает вызов без значения
271 Если (FPlatformMisc::MacOSXVersionCompare(12, 0, 0) < 0)
274   Вызывает FPlatformMisc::MessageBoxExt(EAppMsgType::Ok, *NSLOCTEXT("MessageDialog", "UpdateMacOSX_Body", "Please update to the latest version of macOS for best performance and stability.").ToString(), *NSLOCTEXT("MessageDialog", "UpdateMacOSX_Title", "Update macOS").ToString())
278   Ветка препроцессора — #if !UE_BUILD_SHIPPING
279     Если (GBadDriverWarningIsFatal)
282       Вызывает UE_LOGF(LogRHI, Fatal, "Fatal crash requested when graphics drivers are out of date.\n" "To prevent this crash, please update macOS.")
286   Записывает в bDriverDenylistMessageShown значение true
```

<a id="sym-1513294"></a>

## RHIInit

Source/Runtime/RHI/Private/DynamicRHI.cpp, строка 291 · function

```
void RHIInit(bool bHasEditorToken)
```

AST с фрагментами · строки 291–434

```
293 Если (!GDynamicRHI)
295   Ветка препроцессора — #if RHI_ENABLE_RESOURCE_INFO
296     Вызывает FRHIResource::StartTrackingAllResources()
300   Вызывает FGenericDataDrivenShaderPlatformInfo::Initialize()
302   Вызывает GRHICommandList.LatchBypass()
304   Если (!FApp::CanEverRender())
306     Вызывает InitNullRHI()
308   Иначе
310     Вызывает LLM_SCOPE(ELLMTag::RHIMisc)
312     Записывает в GDynamicRHI значение PlatformCreateDynamicRHI()
313     Если (GDynamicRHI)
315       Ветка препроцессора — #if PLATFORM_WINDOWS || PLATFORM_MAC || PLATFORM_UNIX
317         Объявляет — FGPUDriverInfo GPUDriverInfo = FPlatformMisc::GetGPUDriverInfo(GRHIAdapterName);
318         Если (GPUDriverInfo.IsValid())
322           Записывает в GRHIAdapterUserDriverVersion значение GPUDriverInfo.UserDriverVersion
323           Записывает в GRHIAdapterInternalDriverVersion значение GPUDriverInfo.InternalDriverVersion
324           Записывает в GRHIAdapterDriverDate значение GPUDriverInfo.DriverDate
327         Вызывает UE_LOGF(LogRHI, Log, "RHI Adapter Info:")
328         Вызывает UE_LOGF(LogRHI, Log, "            Name: %ls", *GRHIAdapterName)
329         Вызывает UE_LOGF(LogRHI, Log, "  Driver Version: %ls (internal:%ls, unified:%ls)", *GRHIAdapterUserDriverVersion, *GRHIAdapterInternalDriverVersion, *GPUDriverInfo.GetUnifiedDriverVersion())
330         Вызывает UE_LOGF(LogRHI, Log, "     Driver Date: %ls", *GRHIAdapterDriverDate)
332         Вызывает RHIDetectAndWarnOfBadDrivers(bHasEditorToken)
335       Вызывает GDynamicRHI->Init()
338       Вызывает FRHICommandListImmediate::Get().GetContext()
339       Вызывает check(GIsRHIInitialized)
344       Вызывает FRHICommandListImmediate::Get().SetGPUMask(FRHIGPUMask::All())
346       Объявляет — FString FeatureLevelString;
347       Вызывает GetFeatureLevelName(GMaxRHIFeatureLevel, FeatureLevelString)
349       Если (bHasEditorToken && GMaxRHIFeatureLevel < ERHIFeatureLevel::SM5)
351         Объявляет — FString ShaderPlatformString = LegacyShaderPlatformToShaderFormat(GetFeatureLevelShaderPlatform(GMaxRHIFeatureLevel)).ToString();
352         Объявляет — FString Error = FString::Printf(TEXT("A Feature Level 5 video card is required to run the editor.\nAvailableFeatureLevel = %s, ShaderPlatform = %s"), *FeatureLevelString, *ShaderPlatformString);
353         Вызывает FMessageDialog::Open(EAppMsgType::Ok, FText::FromString(Error))
354         Вызывает FPlatformMisc::RequestExit(true, TEXT("RHIInit"))
358       Вызывает FGenericCrashContext::SetEngineData(TEXT("RHI.RHIName"), GDynamicRHI ? (GMaxRHIFeatureLevel == ERHIFeatureLevel::ES3_1 ? FString(GDynamicRHI->GetName()) + TEXT("_ES31") : GDynamicRHI->GetName()) : TEXT("Unknown"))
359       Вызывает FGenericCrashContext::SetEngineData(TEXT("RHI.AdapterName"), GRHIAdapterName)
360       Вызывает FGenericCrashContext::SetEngineData(TEXT("RHI.UserDriverVersion"), GRHIAdapterUserDriverVersion)
361       Вызывает FGenericCrashContext::SetEngineData(TEXT("RHI.InternalDriverVersion"), GRHIAdapterInternalDriverVersion)
362       Вызывает FGenericCrashContext::SetEngineData(TEXT("RHI.DriverDate"), GRHIAdapterDriverDate)
363       Вызывает FGenericCrashContext::SetEngineData(TEXT("RHI.FeatureLevel"), FeatureLevelString)
364       Вызывает FGenericCrashContext::SetEngineData(TEXT("RHI.IgnoredSM5Preference"), GDynamicRHIIgnoredSM5Preference ? TEXT("True") : TEXT("False"))
365       Вызывает FGenericCrashContext::SetEngineData(TEXT("RHI.IgnoredPreferredRHI"), GDynamicRHIIgnoredPreferredRHI)
366       Вызывает FGenericCrashContext::SetEngineData(TEXT("RHI.GPUVendor"), RHIVendorIdToString())
367       Вызывает FGenericCrashContext::SetEngineData(TEXT("RHI.DeviceId"), FString::Printf(TEXT("%04X"), GRHIDeviceId))
369     Ветка препроцессора — #if PLATFORM_ALLOW_NULL_RHI
370       Операция — else { // If the platform supports doing so, fall back to the NULL RHI on failure InitNullRHI(); }
378   Вызывает check(GDynamicRHI)
379   Вызывает IF_RENDER_TRACING_ENABLED(RenderTracing::Initialize())
382 Ветка препроцессора — #if WITH_EDITOR
383   Вызывает FGenericDataDrivenShaderPlatformInfo::UpdatePreviewPlatforms()
386   Объявляет — FString ShaderPlatformName;
387   Если (FParse::Value(FCommandLine::Get(), TEXT("OverrideSP="), ShaderPlatformName) && !ShaderPlatformName.IsEmpty())
389     Объявляет — EShaderPlatform OverrideShaderPlatform = FDataDrivenShaderPlatformInfo::GetShaderPlatformFromName(*ShaderPlatformName);
390     Если (OverrideShaderPlatform != SP_NumPlatforms)
393       Если (FDataDrivenShaderPlatformInfo::GetIsPreviewPlatform(OverrideShaderPlatform))
395         Если (GetMaxSupportedFeatureLevel(OverrideShaderPlatform) == GMaxRHIFeatureLevel)
397           Вызывает UE_LOGF(LogRHI, Log, "Overriding shader platform to use from %ls to %ls", *LexToString(GMaxRHIShaderPlatform, false), *LexToString(OverrideShaderPlatform, false))
401           Записывает в GShaderPlatformForFeatureLevel[GMaxRHIFeatureLevel] значение OverrideShaderPlatform
402           Записывает в GMaxRHIShaderPlatform значение OverrideShaderPlatform
404         Иначе
406           Вызывает UE_LOGF(LogRHI, Log, "Cannot override to use shaderplatform %ls, its max feature level %ls does not match current max feature level %ls", *LexToString(OverrideShaderPlatform, false), *LexToString(GetMaxSupportedFeatureLevel(OverrideShaderPlatform)), *LexToString(GMaxRHIFeatureLevel) )
413       Иначе
415         Вызывает UE_LOGF(LogRHI, Log, "Cannot override to use shader platform %ls, it is not a preview platform", *LexToString(OverrideShaderPlatform, false))
418     Иначе
420       Вызывает UE_LOGF(LogRHI, Log, "Shader platform %ls is not a valid platform, cannot use it.", *LexToString(OverrideShaderPlatform, false))
427 Вызывает CSV_METADATA(TEXT("VerbatimRHIName"), GDynamicRHI->GetName())
429 Вызывает CSV_METADATA(TEXT("RHIName"), GMaxRHIFeatureLevel == ERHIFeatureLevel::ES3_1 ? *(FString(GDynamicRHI->GetName()) + TEXT("_ES31")) : GDynamicRHI->GetName())
430 Вызывает CSV_METADATA(TEXT("RHIFeatureLevel"), *LexToString(GMaxRHIFeatureLevel))
431 Вызывает CSV_METADATA(TEXT("ShaderPlatform"), *LexToString(GetFeatureLevelShaderPlatform(GMaxRHIFeatureLevel)))
432 Вызывает CSV_METADATA(TEXT("GPU"), *GRHIGlobals.GpuInfo.AdapterName.TrimStartAndEnd())
433 Вызывает CSV_METADATA(TEXT("GPUDriver"), *GRHIGlobals.GpuInfo.AdapterUserDriverVersion.TrimStartAndEnd())
```

<a id="sym-1513295"></a>

## RHIPostInit

Source/Runtime/RHI/Private/DynamicRHI.cpp, строка 436 · function

```
void RHIPostInit(const TArray<uint32> & InPixelFormatByteWidth)
```

AST · строки 436–447

```
438 Вызывает check(GDynamicRHI)
439 Вызывает GDynamicRHI->InitPixelFormatInfo(InPixelFormatByteWidth)
440 Вызывает GDynamicRHI->PostInit()
442 Ветка препроцессора — #if PLATFORM_ANDROID
445   Вызывает FAndroidMisc::UnlockAndroidWindow()
```

<a id="sym-1513296"></a>

## RHIExit

Source/Runtime/RHI/Private/DynamicRHI.cpp, строка 449 · function

```
void RHIExit()
```

AST · строки 449–476

```
451 Если (!GUsingNullRHI && GDynamicRHI != NULL)
454   Вызывает PipelineStateCache::Shutdown()
457   Вызывает FRHICommandListImmediate::Get().ImmediateFlush(EImmediateFlushType::FlushRHIThread)
460   Вызывает GDynamicRHI->Shutdown()
461   Операция — delete GDynamicRHI
462   Записывает в GDynamicRHI значение NULL
464   Ветка препроцессора — #if RHI_ENABLE_RESOURCE_INFO
465     Вызывает FRHIResource::StopTrackingAllResources()
468 Иначе
468   Если (GUsingNullRHI)
471     Вызывает FRHICommandListImmediate::Get().ImmediateFlush(EImmediateFlushType::FlushRHIThreadFlushResources)
472     Вызывает FRHICommandListImmediate::Get().ImmediateFlush(EImmediateFlushType::FlushRHIThread)
475 Вызывает GRHICommandList.CleanupGraphEvents()
```

<a id="sym-1513297"></a>

## FDynamicRHI::~FDynamicRHI

Source/Runtime/RHI/Private/DynamicRHI.cpp, строка 478 · prototype

```
FDynamicRHI::~FDynamicRHI()
```

Явное объявление · строки 478–478

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1513298"></a>

## FDynamicRHI::RHIEndFrame_RenderThread

Source/Runtime/RHI/Private/DynamicRHI.cpp, строка 480 · function

```
void FDynamicRHI::RHIEndFrame_RenderThread(FRHICommandListImmediate & RHICmdList)
```

AST · строки 480–490

```
482 Объявляет — ERHISubmitFlags Flags = ERHISubmitFlags::EndFrame;
484 Если (UE::RHI::GPUProfiler::ShouldProfileNextFrame())
486   Вызывает EnumAddFlags(Flags, ERHISubmitFlags::ProfileNextFrame)
489 Вызывает RHICmdList.ImmediateFlush(EImmediateFlushType::DispatchToRHIThread, Flags)
```

<a id="sym-1513299"></a>

## FDynamicRHI::RHIReadSurfaceData

Source/Runtime/RHI/Private/DynamicRHI.cpp, строка 493 · function

```
void FDynamicRHI::RHIReadSurfaceData(FRHITexture * Texture,FIntRect Rect,TArray<FLinearColor> & OutData,FReadSurfaceDataFlags InFlags)
```

AST · строки 493–502

```
495 Объявляет — TArray<FColor> TempData;
496 Вызывает RHIReadSurfaceData(Texture, Rect, TempData, InFlags)
497 Вызывает OutData.SetNumUninitialized(TempData.Num())
498 Цикл — for (int32 Index = 0; Index < TempData.Num(); ++Index)
500   Записывает в OutData[Index] значение TempData[Index].ReinterpretAsLinear()
```

<a id="sym-1513300"></a>

## FDynamicRHI::RHIReadSurfaceFloatData

Source/Runtime/RHI/Private/DynamicRHI.cpp, строка 504 · function

```
void FDynamicRHI::RHIReadSurfaceFloatData(FRHITexture * Texture,FIntRect Rect,TArray<FFloat16Color> & OutData,FReadSurfaceDataFlags InFlags)
```

AST с фрагментами · строки 504–516

```
506 Ветка препроцессора — #if WITH_MGPU
507   Если (InFlags.GetGPUIndex() != 0)
509     Вызывает unimplemented()
511   Фрагмент с неоднозначным синтаксисом — else
514 Вызывает RHIReadSurfaceFloatData(Texture, Rect, OutData, InFlags.GetCubeFace(), InFlags.GetArrayIndex(), InFlags.GetMip())
```

<a id="sym-1513301"></a>

## FDynamicRHI::RHIRead3DSurfaceFloatData

Source/Runtime/RHI/Private/DynamicRHI.cpp, строка 518 · function

```
void FDynamicRHI::RHIRead3DSurfaceFloatData(FRHITexture * Texture,FIntRect Rect,FIntPoint ZMinMax,TArray<FFloat16Color> & OutData,FReadSurfaceDataFlags InFlags)
```

AST с фрагментами · строки 518–530

```
520 Ветка препроцессора — #if WITH_MGPU
521   Если (InFlags.GetGPUIndex() != 0)
523     Вызывает unimplemented()
525   Фрагмент с неоднозначным синтаксисом — else
528 Вызывает RHIRead3DSurfaceFloatData(Texture, Rect, ZMinMax, OutData)
```

<a id="sym-1513302"></a>

## FDynamicRHI::EnableIdealGPUCaptureOptions

Source/Runtime/RHI/Private/DynamicRHI.cpp, строка 532 · function

```
void FDynamicRHI::EnableIdealGPUCaptureOptions(bool bEnabled)
```

AST · строки 532–569

```
534 Вызывает UE_LOGF(LogRHI, Display, "Setting GPU Capture Options: %i", bEnabled ? 1 : 0)
537 Если (bEnabled != (GetEmitDrawEvents() != 0))
539   Вызывает UE_LOGF(LogRHI, Display, "Toggling draw events: %i", bEnabled ? 1 : 0)
540   Вызывает SetEmitDrawEvents(bEnabled)
544 Объявляет — static IConsoleVariable* ShowMaterialDrawEventVar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.ShowMaterialDrawEvents"));
545 Если (ShowMaterialDrawEventVar)
547   Если (bEnabled != (ShowMaterialDrawEventVar->GetInt() != 0))
549     Вызывает UE_LOGF(LogRHI, Display, "Toggling showmaterialdrawevents: %i", bEnabled ? 1 : 0)
550     Вызывает ShowMaterialDrawEventVar->Set(bEnabled ? -1 : 0)
555 Объявляет — static IConsoleVariable* RDGEvents = IConsoleManager::Get().FindConsoleVariable(TEXT("r.RDG.Events"));
556 Если (RDGEvents)
558   Если (bEnabled)
560     Вызывает UE_LOGF(LogRHI, Display, "Enabling full RDG events (r.RDG.Events 3)")
561     Вызывает RDGEvents->Set(3, ECVF_SetByCode)
563   Иначе
565     Вызывает UE_LOGF(LogRHI, Display, "Resetting RDG events to default (r.RDG.Events)")
566     Вызывает RDGEvents->Unset(ECVF_SetByCode)
```

<a id="sym-1513303"></a>

## FDynamicRHI::RHICreateTextureReference

Source/Runtime/RHI/Private/DynamicRHI.cpp, строка 571 · function

```
FTextureReferenceRHIRef FDynamicRHI::RHICreateTextureReference(FRHICommandListBase & RHICmdList,FRHITexture * InReferencedTexture)
```

AST · строки 571–575

```
573 Объявляет — FRHITexture* ReferencedTexture = InReferencedTexture ? InReferencedTexture : FRHITextureReference::GetDefaultTexture();
574 Возвращает new FRHITextureReference(ReferencedTexture)
```

<a id="sym-1513304"></a>

## FDynamicRHI::RHIUpdateTextureReference

Source/Runtime/RHI/Private/DynamicRHI.cpp, строка 577 · function

```
void FDynamicRHI::RHIUpdateTextureReference(FRHICommandListBase & RHICmdList,FRHITextureReference * TextureRef,FRHITexture * InReferencedTexture)
```

AST · строки 577–591

```
582 Объявляет — TRefCountPtr<FRHITextureReference> Ref = TextureRef;
584 Вызывает RHICmdList.EnqueueLambda(TEXT("FDynamicRHI::RHIUpdateTextureReference"), [TextureRef = MoveTemp(Ref), InReferencedTexture](FRHICommandListBase&) { FRHITexture* ReferencedTexture = InReferencedTexture ? InReferencedTexture : FRHITextureReference::GetDefaultTexture(); TextureRef->SetReferencedTexture(ReferencedTexture); })
590 Вызывает RHICmdList.RHIThreadFence(true)
```

<a id="sym-1513305"></a>

## FDynamicRHI::RHIUpdateTextureReference::__anon450c37cd0102

Source/Runtime/RHI/Private/DynamicRHI.cpp, строка 585 · function

```
FDynamicRHI::RHIUpdateTextureReference::__anon450c37cd0102(FRHICommandListBase&)
```

Лямбда AST · строки 585–588

```
584 Захват лямбды — [TextureRef = MoveTemp(Ref), InReferencedTexture]
586 Объявляет — FRHITexture* ReferencedTexture = InReferencedTexture ? InReferencedTexture : FRHITextureReference::GetDefaultTexture();
587 Вызывает TextureRef->SetReferencedTexture(ReferencedTexture)
```

<a id="sym-1513306"></a>

## FDynamicRHI::RHIVirtualTextureSetFirstMipInMemory

Source/Runtime/RHI/Private/DynamicRHI.cpp, строка 593 · function

```
void FDynamicRHI::RHIVirtualTextureSetFirstMipInMemory(FRHICommandListImmediate & RHICmdList,FRHITexture * TextureRHI,uint32 FirstMip)
```

Передаёт управление UE_LOGF с аргументами LogRHI, Fatal, "The current RHI does not implement support for virtually allocated textures.". Сам вызов записан как отдельная инструкция.

AST · строки 593–596

```
595 Вызывает UE_LOGF(LogRHI, Fatal, "The current RHI does not implement support for virtually allocated textures.")
```

<a id="sym-1513307"></a>

## FDynamicRHI::RHIVirtualTextureSetFirstMipVisible

Source/Runtime/RHI/Private/DynamicRHI.cpp, строка 598 · function

```
void FDynamicRHI::RHIVirtualTextureSetFirstMipVisible(FRHICommandListImmediate & RHICmdList,FRHITexture * TextureRHI,uint32 FirstMip)
```

Передаёт управление UE_LOGF с аргументами LogRHI, Fatal, "The current RHI does not implement support for virtually allocated textures.". Сам вызов записан как отдельная инструкция.

AST · строки 598–601

```
600 Вызывает UE_LOGF(LogRHI, Fatal, "The current RHI does not implement support for virtually allocated textures.")
```

<a id="sym-1513308"></a>

## FDynamicRHI::RHIGetMinimumAlignmentForBufferBackedSRV

Source/Runtime/RHI/Private/DynamicRHI.cpp, строка 603 · function

```
uint64 FDynamicRHI::RHIGetMinimumAlignmentForBufferBackedSRV(EPixelFormat Format)
```

AST · строки 603–606

```
605 Возвращает GPixelFormats[Format].BlockBytes
```

<a id="sym-1513309"></a>

## FDynamicRHI::RHIComputeStatePrecachePSOHash

Source/Runtime/RHI/Private/DynamicRHI.cpp, строка 608 · function

```
uint64 FDynamicRHI::RHIComputeStatePrecachePSOHash(const FGraphicsPipelineStateInitializer & Initializer)
```

AST · строки 608–674

```
610 Объявляет — struct FHashKey { uint32 VertexDeclaration; uint32 VertexShader; uint32 VertexShaderSpecConsts; uint32 PixelShader; uint32 PixelShaderSpecConsts; #if PLATFORM_SUPPORTS_GEOMETRY_SHADERS uint32 GeometryShader; uint32 GeometryShaderSpecConsts; #endif // PLATFORM_SUPPORTS_GEOMETRY_SHADERS #if PLATFORM_SUPPORTS_MESH_SHADERS uint32 MeshShader; uint32 MeshShaderSpecConsts; #endif // PLATFORM_SUPPORTS_MESH_SHADERS uint32 BlendState; uint32 RasterizerState; uint32 DepthStencilState; uint32 DrawShadingRate : 8; uint32 PrimitiveType : 8; uint32 bDepthBounds : 1; uint32 Unused : 15; } HashKey;
635 Вызывает FMemory::Memzero(&HashKey, sizeof(FHashKey))
637 Записывает в HashKey.VertexDeclaration значение Initializer.BoundShaderState.VertexDeclarationRHI ? Initializer.BoundShaderState.VertexDeclarationRHI->GetPrecachePSOHash() : 0
638 Записывает в HashKey.VertexShader значение Initializer.BoundShaderState.GetVertexShader() ? GetTypeHash(Initializer.BoundShaderState.GetVertexShader()->GetHash()) : 0
639 Записывает в HashKey.VertexShaderSpecConsts значение Initializer.BoundShaderState.VertexShaderSpecializationConstants.Num() ? GetArrayHash(Initializer.BoundShaderState.VertexShaderSpecializationConstants.GetData(), Initializer.BoundShaderState.VertexShaderSpecializationConstants.NumBytes()) : 0
640 Записывает в HashKey.PixelShader значение Initializer.BoundShaderState.GetPixelShader() ? GetTypeHash(Initializer.BoundShaderState.GetPixelShader()->GetHash()) : 0
641 Записывает в HashKey.PixelShaderSpecConsts значение Initializer.BoundShaderState.PixelShaderSpecializationConstants.Num() ? GetArrayHash(Initializer.BoundShaderState.PixelShaderSpecializationConstants.GetData(), Initializer.BoundShaderState.PixelShaderSpecializationConstants.NumBytes()) : 0
642 Ветка препроцессора — #if PLATFORM_SUPPORTS_GEOMETRY_SHADERS
643   Записывает в HashKey.GeometryShader значение Initializer.BoundShaderState.GetGeometryShader() ? GetTypeHash(Initializer.BoundShaderState.GetGeometryShader()->GetHash()) : 0
644   Записывает в HashKey.GeometryShaderSpecConsts значение Initializer.BoundShaderState.GeometryShaderSpecializationConstants.Num() ? GetArrayHash(Initializer.BoundShaderState.GeometryShaderSpecializationConstants.GetData(), Initializer.BoundShaderState.GeometryShaderSpecializationConstants.NumBytes()) : 0
646 Ветка препроцессора — #if PLATFORM_SUPPORTS_MESH_SHADERS
647   Записывает в HashKey.MeshShader значение Initializer.BoundShaderState.GetMeshShader() ? GetTypeHash(Initializer.BoundShaderState.GetMeshShader()->GetHash()) : 0
648   Записывает в HashKey.MeshShaderSpecConsts значение Initializer.BoundShaderState.MeshShaderSpecializationConstants.Num() ? GetArrayHash(Initializer.BoundShaderState.MeshShaderSpecializationConstants.GetData(), Initializer.BoundShaderState.MeshShaderSpecializationConstants.NumBytes()) : 0
651 Объявляет — FBlendStateInitializerRHI BlendStateInitializerRHI;
652 Если (Initializer.BlendState && Initializer.BlendState->GetInitializer(BlendStateInitializerRHI))
654   Записывает в HashKey.BlendState значение GetTypeHash(BlendStateInitializerRHI)
656 Объявляет — FRasterizerStateInitializerRHI RasterizerStateInitializerRHI;
657 Если (Initializer.RasterizerState && Initializer.RasterizerState->GetInitializer(RasterizerStateInitializerRHI))
659   Записывает в HashKey.RasterizerState значение GetTypeHash(RasterizerStateInitializerRHI)
661 Объявляет — FDepthStencilStateInitializerRHI DepthStencilStateInitializerRHI;
662 Если (Initializer.DepthStencilState && Initializer.DepthStencilState->GetInitializer(DepthStencilStateInitializerRHI))
664   Записывает в HashKey.DepthStencilState значение GetTypeHash(DepthStencilStateInitializerRHI)
667 Записывает в HashKey.DrawShadingRate значение Initializer.ShadingRate
668 Записывает в HashKey.PrimitiveType значение Initializer.PrimitiveType
669 Записывает в HashKey.bDepthBounds значение Initializer.bDepthBounds
671 Объявляет — uint64 PrecachePSOHash = CityHash64((const char*)&HashKey, sizeof(FHashKey));
673 Возвращает PrecachePSOHash
```

<a id="sym-1513310"></a>

## FDynamicRHI::RHIComputePrecachePSOHash

Source/Runtime/RHI/Private/DynamicRHI.cpp, строка 676 · function

```
uint64 FDynamicRHI::RHIComputePrecachePSOHash(const FGraphicsPipelineStateInitializer & Initializer)
```

AST · строки 676–742

```
678 Объявляет — uint64 StatePrecachePSOHash = Initializer.StatePrecachePSOHash;
679 Если (StatePrecachePSOHash == 0)
681   Записывает в StatePrecachePSOHash значение RHIComputeStatePrecachePSOHash(Initializer)
684 Вызывает checkf(StatePrecachePSOHash != 0, TEXT("Initializer should have a valid state precache PSO hash set when computing the full initializer PSO hash"))
687 Объявляет — struct FNonStateHashKey { uint64 StatePrecachePSOHash; EPrimitiveType PrimitiveType; uint32 RenderTargetsEnabled; FGraphicsPipelineStateInitializer::TRenderTargetFormats RenderTargetFormats; FGraphicsPipelineStateInitializer::TRenderTargetFlags RenderTargetFlags; EPixelFormat DepthStencilTargetFormat; ETextureCreateFlags DepthStencilTargetFlag; ERenderTargetLoadAction DepthTargetLoadAction; ERenderTargetStoreAction DepthTargetStoreAction; ERenderTargetLoadAction StencilTargetLoadAction; ERenderTargetStoreAction StencilTargetStoreAction; FExclusiveDepthStencil DepthStencilAccess; uint16 NumSamples; ESubpassHint SubpassHint; uint8 SubpassIndex; EConservativeRasterization ConservativeRasterization; bool bDepthBounds; uint8 MultiViewCount; bool bHasFragmentDensityAttachment; EVRSShadingRate ShadingRate; } HashKey;
712 Вызывает FMemory::Memzero(&HashKey, sizeof(FNonStateHashKey))
714 Записывает в HashKey.StatePrecachePSOHash значение StatePrecachePSOHash
716 Записывает в HashKey.PrimitiveType значение Initializer.PrimitiveType
717 Записывает в HashKey.RenderTargetsEnabled значение Initializer.RenderTargetsEnabled
718 Записывает в HashKey.RenderTargetFormats значение Initializer.RenderTargetFormats
719 Записывает в HashKey.RenderTargetFlags значение Initializer.RenderTargetFlags
720 Записывает в HashKey.DepthStencilTargetFormat значение Initializer.DepthStencilTargetFormat
721 Записывает в HashKey.DepthStencilTargetFlag значение Initializer.DepthStencilTargetFlag
722 Записывает в HashKey.DepthTargetLoadAction значение Initializer.DepthTargetLoadAction
723 Записывает в HashKey.DepthTargetStoreAction значение Initializer.DepthTargetStoreAction
724 Записывает в HashKey.StencilTargetLoadAction значение Initializer.StencilTargetLoadAction
725 Записывает в HashKey.StencilTargetStoreAction значение Initializer.StencilTargetStoreAction
726 Записывает в HashKey.DepthStencilAccess значение Initializer.DepthStencilAccess
727 Записывает в HashKey.NumSamples значение Initializer.NumSamples
728 Записывает в HashKey.SubpassHint значение Initializer.SubpassHint
729 Записывает в HashKey.SubpassIndex значение Initializer.SubpassIndex
730 Записывает в HashKey.ConservativeRasterization значение Initializer.ConservativeRasterization
731 Записывает в HashKey.bDepthBounds значение Initializer.bDepthBounds
732 Записывает в HashKey.MultiViewCount значение Initializer.MultiViewCount
733 Записывает в HashKey.bHasFragmentDensityAttachment значение Initializer.bHasFragmentDensityAttachment
734 Записывает в HashKey.ShadingRate значение Initializer.ShadingRate
736 Перебор — for (ETextureCreateFlags& Flags : HashKey.RenderTargetFlags)
738   Записывает в Flags значение Flags & FGraphicsPipelineStateInitializer::RelevantRenderTargetFlagMask
741 Возвращает CityHash64((const char*)&HashKey, sizeof(FNonStateHashKey))
```

<a id="sym-1513311"></a>

## FDynamicRHI::RHIMatchPrecachePSOInitializers

Source/Runtime/RHI/Private/DynamicRHI.cpp, строка 744 · function

```
bool FDynamicRHI::RHIMatchPrecachePSOInitializers(const FGraphicsPipelineStateInitializer & LHS,const FGraphicsPipelineStateInitializer & RHS)
```

AST с фрагментами · строки 744–810

```
747 Если (LHS.PrimitiveType != RHS.PrimitiveType || LHS.bDepthBounds != RHS.bDepthBounds || LHS.MultiViewCount != RHS.MultiViewCount || LHS.ShadingRate != RHS.ShadingRate || LHS.bHasFragmentDensityAttachment != RHS.bHasFragmentDensityAttachment || LHS.RenderTargetsEnabled != RHS.RenderTargetsEnabled || LHS.RenderTargetFormats != RHS.RenderTargetFormats || !FGraphicsPipelineStateInitializer::RelevantRenderTargetFlagsEqual(LHS.RenderTargetFlags, RHS.RenderTargetFlags) || LHS.DepthStencilTargetFormat != RHS.DepthStencilTargetFormat || !FGraphicsPipelineStateInitializer::RelevantDepthStencilFlagsEqual(LHS.DepthStencilTargetFlag, RHS.DepthStencilTargetFlag) || LHS.DepthTargetLoadAction != RHS.DepthTargetLoadAction || LHS.DepthTargetStoreAction != RHS.DepthTargetStoreAction || LHS.StencilTargetLoadAction != RHS.StencilTargetLoadAction || LHS.StencilTargetStoreAction != RHS.StencilTargetStoreAction || LHS.DepthStencilAccess != RHS.DepthStencilAccess || LHS.NumSamples != RHS.NumSamples || LHS.SubpassHint != RHS.SubpassHint || LHS.SubpassIndex != RHS.SubpassIndex || LHS.ConservativeRasterization != RHS.ConservativeRasterization)
767   Возвращает false
771 Если (LHS.BoundShaderState.VertexShaderRHI != RHS.BoundShaderState.VertexShaderRHI || LHS.BoundShaderState.PixelShaderRHI != RHS.BoundShaderState.PixelShaderRHI || LHS.BoundShaderState.GetMeshShader() != RHS.BoundShaderState.GetMeshShader() || LHS.BoundShaderState.GetAmplificationShader() != RHS.BoundShaderState.GetAmplificationShader() || LHS.BoundShaderState.GetGeometryShader() != RHS.BoundShaderState.GetGeometryShader())
777   Возвращает false
781 Если (LHS.BoundShaderState.VertexShaderSpecializationConstants != RHS.BoundShaderState.VertexShaderSpecializationConstants || LHS.BoundShaderState.PixelShaderSpecializationConstants != RHS.BoundShaderState.PixelShaderSpecializationConstants #if PLATFORM_SUPPORTS_MESH_SHADERS || LHS.BoundShaderState.MeshShaderSpecializationConstants != RHS.BoundShaderState.MeshShaderSpecializationConstants || LHS.BoundShaderState.AmplificationShaderSpecializationConstants != RHS.BoundShaderState.AmplificationShaderSpecializationConstants #endif #if PLATFORM_SUPPORTS_GEOMETRY_SHADERS || LHS.BoundShaderState.GeometryShaderSpecializationConstants != RHS.BoundShaderState.GeometryShaderSpecializationConstants #endif )
792   Возвращает false
796 Если (!MatchRHIState<FRHIVertexDeclaration, FVertexDeclarationElementList>(LHS.BoundShaderState.VertexDeclarationRHI, RHS.BoundShaderState.VertexDeclarationRHI))
798   Возвращает false
802 Если (!MatchRHIState<FRHIBlendState, FBlendStateInitializerRHI>(LHS.BlendState, RHS.BlendState) || !MatchRHIState<FRHIRasterizerState, FRasterizerStateInitializerRHI>(LHS.RasterizerState, RHS.RasterizerState) || !MatchRHIState<FRHIDepthStencilState, FDepthStencilStateInitializerRHI>(LHS.DepthStencilState, RHS.DepthStencilState))
806   Возвращает false
809 Возвращает true
```

<a id="sym-1513312"></a>

## FDefaultRHIRenderQueryPool::~FDefaultRHIRenderQueryPool

Source/Runtime/RHI/Private/DynamicRHI.cpp, строка 812 · function

```
FDefaultRHIRenderQueryPool::~FDefaultRHIRenderQueryPool()
```

AST · строки 812–816

```
814 Вызывает check(IsInRHIThread() || IsInRenderingThread())
815 Вызывает checkf(AllocatedQueries == Queries.Num(), TEXT("Querypool deleted before all Queries have been released"))
```

<a id="sym-1513313"></a>

## FDefaultRHIRenderQueryPool::AllocateQuery

Source/Runtime/RHI/Private/DynamicRHI.cpp, строка 818 · function

```
FRHIPooledRenderQuery FDefaultRHIRenderQueryPool::AllocateQuery()
```

AST · строки 818–836

```
820 Вызывает check(IsInParallelRenderingThread())
821 Объявляет — UE::TScopeLock Lock(QueriesMutex);
822 Если (Queries.Num() > 0)
824   Возвращает FRHIPooledRenderQuery(this, Queries.Pop())
826 Иначе
828   Объявляет — FRHIPooledRenderQuery Query = FRHIPooledRenderQuery(this, RHICreateRenderQuery(QueryType));
829   Если (Query.IsValid())
831     Операция — ++AllocatedQueries
834   Возвращает Query
```

<a id="sym-1513314"></a>

## FDefaultRHIRenderQueryPool::ReleaseQuery

Source/Runtime/RHI/Private/DynamicRHI.cpp, строка 838 · function

```
void FDefaultRHIRenderQueryPool::ReleaseQuery(TRefCountPtr<FRHIRenderQuery> && Query)
```

AST · строки 838–846

```
840 Вызывает check(IsInParallelRenderingThread())
841 Вызывает checkf(Query.IsValid(), TEXT("Only release valid queries"))
843 Объявляет — UE::TScopeLock Lock(QueriesMutex);
844 Вызывает Queries.Push(MoveTemp(Query))
845 Вызывает check(!Query.IsValid())
```

<a id="sym-1513315"></a>

## RHICreateRenderQueryPool

Source/Runtime/RHI/Private/DynamicRHI.cpp, строка 848 · function

```
FRenderQueryPoolRHIRef RHICreateRenderQueryPool(ERenderQueryType QueryType,uint32)
```

AST · строки 848–851

```
850 Возвращает new FDefaultRHIRenderQueryPool(QueryType)
```

<a id="sym-1513316"></a>

## RHICreateTransition

Source/Runtime/RHI/Private/DynamicRHI.cpp, строка 853 · function

```
FRHITransition * RHICreateTransition(const FRHITransitionCreateInfo & CreateInfo)
```

AST · строки 853–859

```
856 Объявляет — FRHITransition* Transition = new (FRHICmdListBaseLinearAllocator::Malloc(FRHITransition::GetTotalAllocationSize(), (uint32)FRHITransition::GetAlignment())) FRHITransition(CreateInfo.SrcPipelines, CreateInfo.DstPipelines, CreateInfo.Flags);
857 Вызывает GDynamicRHI->RHICreateTransition(Transition, CreateInfo)
858 Возвращает Transition
```

<a id="sym-1513317"></a>

## FDynamicRHI::RHILockBufferMGPU

Source/Runtime/RHI/Private/DynamicRHI.cpp, строка 861 · function

```
void * FDynamicRHI::RHILockBufferMGPU(FRHICommandListBase & RHICmdList,FRHIBuffer * Buffer,uint32 GPUIndex,uint32 Offset,uint32 Size,EResourceLockMode LockMode)
```

AST · строки 861–866

```
864 Вызывает check(GPUIndex == 0)
865 Возвращает RHILockBuffer(RHICmdList, Buffer, Offset, Size, LockMode)
```

<a id="sym-1513318"></a>

## FDynamicRHI::RHIUnlockBufferMGPU

Source/Runtime/RHI/Private/DynamicRHI.cpp, строка 868 · function

```
void FDynamicRHI::RHIUnlockBufferMGPU(FRHICommandListBase & RHICmdList,FRHIBuffer * Buffer,uint32 GPUIndex)
```

AST · строки 868–873

```
871 Вызывает check(GPUIndex == 0)
872 Вызывает RHIUnlockBuffer(RHICmdList, Buffer)
```

<a id="sym-1513319"></a>

## FShaderResourceViewInitializer::FShaderResourceViewInitializer

Source/Runtime/RHI/Private/DynamicRHI.cpp, строка 876 · function

```
FShaderResourceViewInitializer::FShaderResourceViewInitializer(FRHIBuffer * InBuffer,EPixelFormat InFormat,uint32 InStartOffsetBytes,uint32 InNumElements)
```

Границы Ctags · строки 876–892

```
880 Если (EnumHasAnyFlags(Buffer->GetUsage(), BUF_ByteAddressBuffer))
882   Вызывает SetType(FRHIViewDesc::EBufferType::Raw)
884 Иначе
886   Вызывает SetType(FRHIViewDesc::EBufferType::Typed)
887   Вызывает SetFormat(InFormat)
890 Вызывает SetOffsetInBytes(InStartOffsetBytes)
891 Вызывает SetNumElements(InNumElements)
```

<a id="sym-1513320"></a>

## FShaderResourceViewInitializer::FShaderResourceViewInitializer

Source/Runtime/RHI/Private/DynamicRHI.cpp, строка 895 · function

```
FShaderResourceViewInitializer::FShaderResourceViewInitializer(FRHIBuffer * InBuffer,EPixelFormat InFormat)
```

Границы Ctags · строки 895–908

```
899 Если (EnumHasAnyFlags(Buffer->GetUsage(), BUF_ByteAddressBuffer))
901   Вызывает SetType(FRHIViewDesc::EBufferType::Raw)
903 Иначе
905   Вызывает SetType(FRHIViewDesc::EBufferType::Typed)
906   Вызывает SetFormat(InFormat)
```

<a id="sym-1513321"></a>

## FShaderResourceViewInitializer::FShaderResourceViewInitializer

Source/Runtime/RHI/Private/DynamicRHI.cpp, строка 911 · function

```
FShaderResourceViewInitializer::FShaderResourceViewInitializer(FRHIBuffer * InBuffer,uint32 InStartOffsetBytes,uint32 InNumElements)
```

Границы Ctags · строки 911–918

```
915 Вызывает SetTypeFromBuffer(Buffer)
916 Вызывает SetOffsetInBytes(InStartOffsetBytes)
917 Вызывает SetNumElements(InNumElements)
```

<a id="sym-1513322"></a>

## FShaderResourceViewInitializer::FShaderResourceViewInitializer

Source/Runtime/RHI/Private/DynamicRHI.cpp, строка 921 · function

```
FShaderResourceViewInitializer::FShaderResourceViewInitializer(FRHIBuffer * InBuffer,FRHIRayTracingScene * InRayTracingScene,uint32 InStartOffsetBytes)
```

Границы Ctags · строки 921–928

```
925 Вызывает SetTypeFromBuffer(Buffer)
926 Вызывает SetRayTracingScene(InRayTracingScene)
927 Вызывает SetOffsetInBytes(InStartOffsetBytes)
```

<a id="sym-1513323"></a>

## FShaderResourceViewInitializer::FShaderResourceViewInitializer

Source/Runtime/RHI/Private/DynamicRHI.cpp, строка 931 · function

```
FShaderResourceViewInitializer::FShaderResourceViewInitializer(FRHIBuffer * InBuffer)
```

Передаёт управление SetTypeFromBuffer с аргументами InBuffer. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 931–936

```
935 Вызывает SetTypeFromBuffer(InBuffer)
```

<a id="sym-1513324"></a>

## FDynamicRHI::RHIBindDebugLabelName

Source/Runtime/RHI/Private/DynamicRHI.cpp, строка 938 · function

```
void FDynamicRHI::RHIBindDebugLabelName(FRHICommandListBase & RHICmdList,FRHITexture * Texture,const TCHAR * Name)
```

AST · строки 938–943

```
940 Ветка препроцессора — #if RHI_USE_RESOURCE_DEBUG_NAME
941   Вызывает Texture->SetName(Name)
```

<a id="sym-1513325"></a>

## FDynamicRHI::RHIBindDebugLabelName

Source/Runtime/RHI/Private/DynamicRHI.cpp, строка 945 · function

```
void FDynamicRHI::RHIBindDebugLabelName(FRHICommandListBase & RHICmdList,FRHIBuffer * Buffer,const TCHAR * Name)
```

AST · строки 945–950

```
947 Ветка препроцессора — #if RHI_USE_RESOURCE_DEBUG_NAME
948   Вызывает Buffer->SetName(Name)
```

<a id="sym-1513326"></a>

## FDynamicRHI::RHIBindDebugLabelName

Source/Runtime/RHI/Private/DynamicRHI.cpp, строка 952 · function

```
void FDynamicRHI::RHIBindDebugLabelName(FRHICommandListBase & RHICmdList,FRHIUnorderedAccessView * UnorderedAccessViewRHI,const TCHAR * Name)
```

AST · строки 952–964

```
954 Ветка препроцессора — #if RHI_USE_RESOURCE_DEBUG_NAME
955   Если (UnorderedAccessViewRHI->IsTexture())
957     Вызывает RHICmdList.BindDebugLabelName(UnorderedAccessViewRHI->GetTexture(), Name)
959   Иначе
961     Вызывает RHICmdList.BindDebugLabelName(UnorderedAccessViewRHI->GetBuffer(), Name)
```

<a id="sym-1513327"></a>

## FGPUDefragAllocator::FRelocationEntry::FRelocationEntry

Source/Runtime/RHI/Private/GPUDefragAllocator.cpp, строка 48 · function

```
FGPUDefragAllocator::FRelocationEntry::FRelocationEntry(const uint8 * InOldBase,const uint8 * InNewBase,uint64 InSize,uint64 InSyncIndex)
```

Границы Ctags · строки 48–58

```
54 Если (GGPUDefragDumpRelocationsToTTY)
56   Вызывает printf("Relocation: 0x%p to 0x%p, %i, %i\n", OldBase, NewBase, (int32)Size, (int32)SyncIndex)
```

<a id="sym-1513328"></a>

## FGPUDefragAllocator::FMemoryChunk::LinkFree

Source/Runtime/RHI/Private/GPUDefragAllocator.cpp, строка 71 · function

```
void FGPUDefragAllocator::FMemoryChunk::LinkFree(FMemoryChunk * FirstFreeChunkToSearch)
```

Границы Ctags · строки 71–124

```
73 Вызывает check(!bIsAvailable)
74 Записывает в bIsAvailable значение true
75 Записывает в DefragCounter значение 0
76 Записывает в UserPayload значение 0
77 Записывает в bTail значение false
79 Ветка препроцессора — #if !FGPUDEFRAGALLOCATOR_FMEMORYCHUNK_MAINTAIN_SORT_ORDER
81   Если (BestFitAllocator.FirstFreeChunk)
83     Записывает в NextFreeChunk значение BestFitAllocator.FirstFreeChunk
84     Записывает в PreviousFreeChunk значение nullptr
85     Записывает в BestFitAllocator.FirstFreeChunk->PreviousFreeChunk значение this
86     Записывает в BestFitAllocator.FirstFreeChunk значение this
88   Иначе
90     Записывает в PreviousFreeChunk значение nullptr
91     Записывает в NextFreeChunk значение nullptr
92     Записывает в BestFitAllocator.FirstFreeChunk значение this
95   Ветка препроцессора — #else
97     Если (BestFitAllocator.FirstFreeChunk)
99       Объявляет — FMemoryChunk* InsertBefore = (FirstFreeChunkToSearch && FirstFreeChunkToSearch->bIsAvailable) ? FirstFreeChunkToSearch : BestFitAllocator.FirstFreeChunk;
100       Цикл с условием — while (Base > InsertBefore->Base && InsertBefore->NextFreeChunk)
102         Записывает в InsertBefore значение InsertBefore->NextFreeChunk
104       Записывает в NextFreeChunk значение InsertBefore
105       Записывает в PreviousFreeChunk значение InsertBefore->PreviousFreeChunk
106       Если (InsertBefore->PreviousFreeChunk)
108         Записывает в InsertBefore->PreviousFreeChunk->NextFreeChunk значение this
110       Иначе
112         Записывает в BestFitAllocator.FirstFreeChunk значение this
114       Записывает в InsertBefore->PreviousFreeChunk значение this
116     Иначе
118       Записывает в PreviousFreeChunk значение nullptr
119       Записывает в NextFreeChunk значение nullptr
120       Записывает в BestFitAllocator.FirstFreeChunk значение this
```

<a id="sym-1513329"></a>

## FGPUDefragAllocator::Allocate

Source/Runtime/RHI/Private/GPUDefragAllocator.cpp, строка 138 · function

```
void * FGPUDefragAllocator::Allocate(int64 AllocationSize,int32 Alignment,TStatId InStat,bool bAllowFailure)
```

AST с фрагментами · строки 138–228

```
140 Вызывает SCOPE_SECONDS_COUNTER(TimeSpentInAllocator)
141 Объявляет — FScopeLock Lock(&SynchronizationObject);
142 Вызывает check(FirstChunk)
143 Вызывает check(Alignment <= AllocationAlignment)
144 Объявляет — const int64 OrigSize = AllocationSize;
146 Записывает в AllocationSize значение Align(AllocationSize, AllocationAlignment)
149 Объявляет — FMemoryChunk* CurrentChunk = FirstFreeChunk;
150 Объявляет — FMemoryChunk* BestChunk = nullptr;
151 Объявляет — int64 BestSize = MAX_int64;
152 Объявляет — int32 Iteration = 0;
153 Тело цикла — do
155   Цикл с условием — while (CurrentChunk)
158     Вызывает check(CurrentChunk->bIsAvailable)
159     Объявляет — int64 AvailableSize = CurrentChunk->GetAvailableSize();
160     Если (AvailableSize >= AllocationSize)
163       Если (AvailableSize < BestSize)
165         Записывает в BestSize значение AvailableSize
166         Записывает в BestChunk значение CurrentChunk
170       Если (AvailableSize == AllocationSize)
172         Выходит из ближайшего цикла или switch — break;
175     Записывает в CurrentChunk значение CurrentChunk->NextFreeChunk
179   Если (!BestChunk && NumRelocationsInProgress > 0 && !bAllowFailure)
182     Вызывает FinishAllRelocations()
183     Записывает в CurrentChunk значение FirstFreeChunk
153 Условие продолжения — (!BestChunk && CurrentChunk)
188 Если (!BestChunk)
190   Если (!bAllowFailure)
192     Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
193       Вызывает DumpAllocs()
194       Вызывает UE_LOG(LogRHI, Fatal, TEXT("Ran out of memory for allocation in best-fit allocator of size %" INT64_FMT " KByte"), AllocationSize / 1024)
197   Возвращает nullptr
200 Ветка препроцессора — #if GPU_DEFRAG_SANITYCHECK
201   Цикл — for (auto Iter = PointerToChunkMap.CreateConstIterator(); Iter; ++Iter)
203     Объявляет — const uint8* UsedMemAddr = (uint8*)Iter.Key();
204     Объявляет — const FMemoryChunk* UsedMemChunk = Iter.Value();
205     Вызывает check(UsedMemAddr == UsedMemChunk->Base)
206     Объявляет — bool bBefore = (BestChunk->Base + BestChunk->Size) <= UsedMemAddr;
207     Объявляет — bool bAfter = BestChunk->Base >= (UsedMemAddr + UsedMemChunk->Size);
209     Вызывает checkf(bBefore || bAfter, TEXT("%i, %i"), (int32)bBefore, (int32)bAfter)
210     Вызывает check(UsedMemAddr != BestChunk->Base)
214 Объявляет — FMemoryChunk* AllocatedChunk = AllocateChunk(BestChunk, AllocationSize, false);
216 Записывает в AllocatedChunk->OrigSize значение OrigSize
217 Вызывает FPlatformAtomics::InterlockedAdd(&PaddingWasteSize, AllocatedChunk->Size - OrigSize)
220 Записывает в AllocatedChunk->Stat значение InStat
222 Вызывает check(IsAligned(AllocatedChunk->Base, Alignment))
224 Вызывает MemoryTrace_Alloc((uint64)AllocatedChunk->Base, AllocationSize, Alignment)
225 Вызывает LLM_IF_ENABLED(FLowLevelMemTracker::Get().OnLowLevelAlloc(ELLMTracker::Default, AllocatedChunk->Base, AllocationSize))
227 Возвращает AllocatedChunk->Base
```

<a id="sym-1513330"></a>

## FGPUDefragAllocator::AllocateChunk

Source/Runtime/RHI/Private/GPUDefragAllocator.cpp, строка 239 · function

```
FGPUDefragAllocator::FMemoryChunk * FGPUDefragAllocator::AllocateChunk(FMemoryChunk * FreeChunk,int64 AllocationSize,bool bAsync,bool bDoValidation)
```

AST · строки 239–310

```
241 Вызывает check(FreeChunk)
242 Вызывает check(FreeChunk->GetAvailableSize() >= AllocationSize)
243 Вызывает check(!FreeChunk->IsLocked())
245 Ветка препроцессора — #if TRACK_RELOCATIONS
246   Если (GGPUDefragDumpRelocationsToTTY)
248     Вызывает printf("allocate before splits: 0x%p, %i, %i, %i, SyncSize: %i\n", FreeChunk->Base, (int32)FreeChunk->Size, (int32)AllocationSize, (int32)GetCurrentSyncIndex(), (int32)FreeChunk->SyncSize)
254 Если (!bAsync && FreeChunk->IsRelocating() && FreeChunk->SyncSize > 0 && FreeChunk->SyncSize < FreeChunk->Size)
256   Ветка препроцессора — #if TRACK_RELOCATIONS
257     Если (GGPUDefragDumpRelocationsToTTY)
259       Вызывает printf("splitting:\n")
262   Вызывает Split(FreeChunk, FreeChunk->SyncSize)
263   Записывает в FreeChunk значение FreeChunk->NextChunk
267 Вызывает FreeChunk->UnlinkFree()
270 Если (FreeChunk->Size > AllocationSize)
272   Ветка препроцессора — #if TRACK_RELOCATIONS
273     Если (GGPUDefragDumpRelocationsToTTY)
275       Вызывает printf("splitting again:\n")
278   Вызывает Split(FreeChunk, AllocationSize)
282 Вызывает check((FreeChunk->Base + FreeChunk->Size) <= (MemoryBase + MemorySize))
283 Вызывает check(FreeChunk->Base >= MemoryBase)
286 Вызывает FPlatformAtomics::InterlockedAdd(&AllocatedMemorySize, FreeChunk->Size)
287 Вызывает FPlatformAtomics::InterlockedAdd(&AvailableMemorySize, -FreeChunk->Size)
289 Ветка препроцессора — #if TRACK_RELOCATIONS
290   Если (GGPUDefragDumpRelocationsToTTY)
292     Вызывает printf("allocate: 0x%p, %i, %i\n", FreeChunk->Base, (int32)AllocationSize, (int32)GetCurrentSyncIndex())
296 Ветка препроцессора — #if VALIDATE_SYNC_SIZE
297   Если (bDoValidation)
299     Вызывает ValidateRelocations(FreeChunk->Base, AllocationSize)
303 Ветка препроцессора — #if VALIDATE_MEMORY_PROTECTION
304   Вызывает PlatformSetStandardMemoryPrivileges(FMemProtectTracker(FreeChunk->Base, nullptr, FreeChunk->Size, 0))
308 Вызывает PointerToChunkMap.Add(FreeChunk->Base, FreeChunk)
309 Возвращает FreeChunk
```

<a id="sym-1513331"></a>

## FGPUDefragAllocator::FreeChunk

Source/Runtime/RHI/Private/GPUDefragAllocator.cpp, строка 319 · function

```
void FGPUDefragAllocator::FreeChunk(FMemoryChunk * Chunk)
```

AST · строки 319–342

```
321 Ветка препроцессора — #if TRACK_RELOCATIONS
322   Если (GGPUDefragDumpRelocationsToTTY)
324     Вызывает printf("FreeChunk: 0x%p, %i, %i, %i\n", Chunk->Base, (int32)Chunk->Size, (int32)Chunk->SyncSize, (int32)Chunk->SyncIndex)
329 Вызывает PointerToChunkMap.Remove(Chunk->Base)
330 Записывает в Chunk->Stat значение TStatId()
333 Вызывает FPlatformAtomics::InterlockedAdd(&AllocatedMemorySize, -Chunk->Size)
334 Вызывает FPlatformAtomics::InterlockedAdd(&AvailableMemorySize, Chunk->Size)
336 Ветка препроцессора — #if VALIDATE_MEMORY_PROTECTION
337   Вызывает PlatformSetNoMemoryPrivileges(FMemProtectTracker(Chunk->Base, nullptr, Chunk->Size, 0))
341 Вызывает LinkFreeChunk(Chunk)
```

<a id="sym-1513332"></a>

## FGPUDefragAllocator::Free

Source/Runtime/RHI/Private/GPUDefragAllocator.cpp, строка 354 · function

```
void FGPUDefragAllocator::Free(void * Pointer)
```

AST · строки 354–390

```
356 Вызывает MemoryTrace_Free((uint64)Pointer)
357 Ветка препроцессора — #if ENABLE_LOW_LEVEL_MEM_TRACKER
358   Если (Pointer)
360     Вызывает FLowLevelMemTracker::Get().OnLowLevelFree(ELLMTracker::Default, Pointer)
364 Вызывает SCOPE_SECONDS_COUNTER(TimeSpentInAllocator)
365 Объявляет — FScopeLock Lock(&SynchronizationObject);
367 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
368   Записывает в GBestFitAllocatorFreePointer значение Pointer
372 Объявляет — FMemoryChunk* MatchingChunk = PointerToChunkMap.FindRef(Pointer);
373 Вызывает check(MatchingChunk)
374 Вызывает check(MatchingChunk->Base == Pointer)
375 Вызывает checkf(MatchingChunk->LockCount == 0, TEXT("Chunk with base address: 0x%p is being freed with %i outstanding locks.  This is a data corruption hazard."), Pointer, MatchingChunk->LockCount)
377 Объявляет — int64 PaddingWaste = MatchingChunk->Size - MatchingChunk->OrigSize;
378 Вызывает FPlatformAtomics::InterlockedAdd(&PaddingWasteSize, -PaddingWaste)
381 Если (MatchingChunk->IsRelocating())
383   Вызывает PendingFreeChunks.AddTail(MatchingChunk)
385 Иначе
388   Вызывает FreeChunk(MatchingChunk)
```

<a id="sym-1513333"></a>

## FGPUDefragAllocator::Lock

Source/Runtime/RHI/Private/GPUDefragAllocator.cpp, строка 397 · function

```
void FGPUDefragAllocator::Lock(const void * Pointer)
```

AST · строки 397–413

```
399 Объявляет — FScopeLock Lock(&SynchronizationObject);
400 Объявляет — FMemoryChunk* MatchingChunk = PointerToChunkMap.FindRef(Pointer);
401 Вызывает checkf(MatchingChunk, TEXT("Couldn't find chunk for address: 0x%p"), Pointer)
404 Если (MatchingChunk->IsRelocating())
407   Вызывает FinishAllRelocations()
410 Вызывает check(MatchingChunk->LockCount >= 0)
411 Операция — ++MatchingChunk->LockCount
412 Операция — ++NumLockedChunks
```

<a id="sym-1513334"></a>

## FGPUDefragAllocator::Unlock

Source/Runtime/RHI/Private/GPUDefragAllocator.cpp, строка 420 · function

```
void FGPUDefragAllocator::Unlock(const void * Pointer)
```

AST · строки 420–428

```
422 Объявляет — FScopeLock Lock(&SynchronizationObject);
423 Объявляет — FMemoryChunk* MatchingChunk = PointerToChunkMap.FindRef(Pointer);
424 Вызывает check(MatchingChunk && MatchingChunk->IsRelocating() == false)
425 Вызывает checkf(MatchingChunk->LockCount > 0, TEXT("Chunk: 0x%p has bad lockcount: %i"), Pointer, MatchingChunk->LockCount)
426 Операция — --MatchingChunk->LockCount
427 Операция — --NumLockedChunks
```

<a id="sym-1513335"></a>

## FGPUDefragAllocator::SetUserPayload

Source/Runtime/RHI/Private/GPUDefragAllocator.cpp, строка 436 · function

```
void FGPUDefragAllocator::SetUserPayload(const void * Pointer,void * UserPayload)
```

AST · строки 436–449

```
438 Объявляет — FScopeLock Lock(&SynchronizationObject);
439 Объявляет — FMemoryChunk* MatchingChunk = PointerToChunkMap.FindRef(Pointer);
440 Вызывает checkf(MatchingChunk, TEXT("Couldn't find matching chunk for %p"), Pointer)
441 Если (MatchingChunk)
443   Записывает в MatchingChunk->UserPayload значение UserPayload
446 Ветка препроцессора — #if VALIDATE_MEMORY_PROTECTION
447   Вызывает PlatformSetStaticMemoryPrivileges(FMemProtectTracker(MatchingChunk->Base, UserPayload, MatchingChunk->Size, 0))
```

<a id="sym-1513336"></a>

## FGPUDefragAllocator::GetUserPayload

Source/Runtime/RHI/Private/GPUDefragAllocator.cpp, строка 457 · function

```
void * FGPUDefragAllocator::GetUserPayload(const void * Pointer)
```

AST · строки 457–467

```
459 Объявляет — FScopeLock Lock(&SynchronizationObject);
460 Объявляет — FMemoryChunk* MatchingChunk = PointerToChunkMap.FindRef(Pointer);
461 Вызывает check(MatchingChunk)
462 Если (MatchingChunk)
464   Возвращает MatchingChunk->UserPayload
466 Возвращает 0
```

<a id="sym-1513337"></a>

## FGPUDefragAllocator::GetAllocatedSize

Source/Runtime/RHI/Private/GPUDefragAllocator.cpp, строка 475 · function

```
int64 FGPUDefragAllocator::GetAllocatedSize(void * Pointer)
```

AST · строки 475–480

```
477 Объявляет — FScopeLock Lock(&SynchronizationObject);
478 Объявляет — FMemoryChunk* MatchingChunk = PointerToChunkMap.FindRef(Pointer);
479 Возвращает MatchingChunk ? MatchingChunk->Size : 0
```

<a id="sym-1513338"></a>

## FGPUDefragAllocator::Reallocate

Source/Runtime/RHI/Private/GPUDefragAllocator.cpp, строка 489 · function

```
void * FGPUDefragAllocator::Reallocate(void * OldBaseAddress,int64 NewSize)
```

AST · строки 489–519

```
491 Объявляет — FScopeLock Lock(&SynchronizationObject);
492 Вызывает SCOPE_SECONDS_COUNTER(TimeSpentInAllocator)
495 Объявляет — FMemoryChunk* MatchingChunk = PointerToChunkMap.FindRef(OldBaseAddress);
496 Вызывает check(MatchingChunk && (OldBaseAddress == MatchingChunk->Base))
505 Объявляет — int64 AlignedNewSize = Align(NewSize, AllocationAlignment);
506 Объявляет — FMemoryChunk* NewChunk = nullptr;
507 Объявляет — int64 MemoryAdjustment = FMath::Abs(AlignedNewSize - MatchingChunk->Size);
510 Если (AlignedNewSize > MatchingChunk->Size)
512   Записывает в NewChunk значение Grow(MatchingChunk, MemoryAdjustment)
514 Иначе
516   Записывает в NewChunk значение Shrink(MatchingChunk, MemoryAdjustment)
518 Возвращает NewChunk ? NewChunk->Base : nullptr
```

<a id="sym-1513339"></a>

## FGPUDefragAllocator::Grow

Source/Runtime/RHI/Private/GPUDefragAllocator.cpp, строка 528 · function

```
FGPUDefragAllocator::FMemoryChunk * FGPUDefragAllocator::Grow(FMemoryChunk * Chunk,int64 GrowAmount)
```

AST · строки 528–558

```
531 Объявляет — FMemoryChunk* PrevChunk = Chunk->PreviousChunk;
532 Если (PrevChunk && PrevChunk->bIsAvailable && PrevChunk->Size >= GrowAmount)
534   Объявляет — void* OldBaseAddress = Chunk->Base;
535   Объявляет — void* UserPayload = Chunk->UserPayload;
536   Вызывает PointerToChunkMap.Remove(OldBaseAddress)
539   Обновляет PrevChunk->Size операцией -= с GrowAmount
540   Обновляет Chunk->Base операцией -= с GrowAmount
541   Обновляет Chunk->Size операцией += с GrowAmount
543   Вызывает PointerToChunkMap.Add(Chunk->Base, Chunk)
545   Если (PrevChunk->Size == 0)
547     Операция — delete PrevChunk
550   Записывает в Chunk->UserPayload значение UserPayload
553   Вызывает FPlatformAtomics::InterlockedAdd(&AllocatedMemorySize, GrowAmount)
554   Вызывает FPlatformAtomics::InterlockedAdd(&AvailableMemorySize, -GrowAmount)
555   Возвращает Chunk
557 Возвращает nullptr
```

<a id="sym-1513340"></a>

## FGPUDefragAllocator::Shrink

Source/Runtime/RHI/Private/GPUDefragAllocator.cpp, строка 568 · function

```
FGPUDefragAllocator::FMemoryChunk * FGPUDefragAllocator::Shrink(FMemoryChunk * Chunk,int64 ShrinkAmount)
```

AST · строки 568–625

```
571 Вызывает check(ShrinkAmount <= Chunk->Size)
572 Объявляет — void* OldBaseAddress = Chunk->Base;
573 Объявляет — void* UserPayload = Chunk->UserPayload;
575 Объявляет — FMemoryChunk* NewFreeChunk = Chunk->PreviousChunk;
576 Если (NewFreeChunk)
579   Обновляет Chunk->Base операцией += с ShrinkAmount
580   Обновляет Chunk->Size операцией -= с ShrinkAmount
583   Объявляет — int64 OriginalPrevSize = NewFreeChunk->Size;
584   Обновляет NewFreeChunk->Size операцией += с ShrinkAmount
587   Если (!NewFreeChunk->bIsAvailable)
589     Вызывает Split(NewFreeChunk, OriginalPrevSize)
590     Записывает в NewFreeChunk значение NewFreeChunk->NextChunk
593 Иначе
596   Вызывает Split(Chunk, ShrinkAmount)
599   Записывает в Chunk значение Chunk->NextChunk
600   Вызывает Chunk->UnlinkFree()
603   Записывает в NewFreeChunk значение Chunk->PreviousChunk
604   Ветка препроцессора — #if TRACK_RELOCATIONS
605     Если (GGPUDefragDumpRelocationsToTTY)
607       Вызывает printf("shrink free chunk\n")
610   Вызывает LinkFreeChunk(NewFreeChunk)
615 Вызывает NewFreeChunk->SetSyncIndex(GetCurrentSyncIndex(), NewFreeChunk->Size)
617 Вызывает PointerToChunkMap.Remove(OldBaseAddress)
618 Вызывает PointerToChunkMap.Add(Chunk->Base, Chunk)
619 Записывает в Chunk->UserPayload значение UserPayload
622 Вызывает FPlatformAtomics::InterlockedAdd(&AllocatedMemorySize, -ShrinkAmount)
623 Вызывает FPlatformAtomics::InterlockedAdd(&AvailableMemorySize, ShrinkAmount)
624 Возвращает Chunk
```

<a id="sym-1513341"></a>

## FGPUDefragAllocator::SortFreeList

Source/Runtime/RHI/Private/GPUDefragAllocator.cpp, строка 706 · function

```
void FGPUDefragAllocator::SortFreeList(int32 & NumFreeChunks,int64 & LargestFreeChunk)
```

AST · строки 706–751

```
708 Записывает в NumFreeChunks значение 0
709 Записывает в LargestFreeChunk значение 0
711 Если (FirstFreeChunk)
713   Операция — NumFreeChunks++
714   Записывает в LargestFreeChunk значение FirstFreeChunk->Size
715   Объявляет — FMemoryChunk* LastSortedChunk = FirstFreeChunk;
716   Объявляет — FMemoryChunk* ChunkToSort = FirstFreeChunk->NextFreeChunk;
717   Цикл с условием — while (ChunkToSort)
721     Объявляет — FMemoryChunk* NextChunkToSort = ChunkToSort->NextFreeChunk;
722     Записывает в LargestFreeChunk значение FMath::Max(LargestFreeChunk, ChunkToSort->Size)
725     Если (ChunkToSort->Base < LastSortedChunk->Base)
727       Объявляет — FMemoryChunk* InsertBefore = FirstFreeChunk;
728       Цикл с условием — while (ChunkToSort->Base > InsertBefore->Base)
730         Записывает в InsertBefore значение InsertBefore->NextFreeChunk
732       Вызывает ChunkToSort->UnlinkFree()
733       Записывает в ChunkToSort->bIsAvailable значение true
734       Записывает в ChunkToSort->PreviousFreeChunk значение InsertBefore->PreviousFreeChunk
735       Записывает в ChunkToSort->NextFreeChunk значение InsertBefore
736       Если (InsertBefore->PreviousFreeChunk)
738         Записывает в InsertBefore->PreviousFreeChunk->NextFreeChunk значение ChunkToSort
740       Записывает в InsertBefore->PreviousFreeChunk значение ChunkToSort
741       Если (InsertBefore == FirstFreeChunk)
743         Записывает в FirstFreeChunk значение ChunkToSort
746     Записывает в LastSortedChunk значение ChunkToSort
747     Записывает в ChunkToSort значение NextChunkToSort
748     Операция — NumFreeChunks++
```

<a id="sym-1513342"></a>

## FGPUDefragAllocator::FindAdjacent

Source/Runtime/RHI/Private/GPUDefragAllocator.cpp, строка 753 · function

```
FGPUDefragAllocator::FMemoryChunk * FGPUDefragAllocator::FindAdjacent(FMemoryChunk * UsedChunk,bool bAnyChunkType)
```

AST · строки 753–778

```
755 Если (UsedChunk && (bAnyChunkType))
757   Объявляет — FMemoryChunk* FreeChunkLeft = UsedChunk->PreviousChunk;
758   Объявляет — FMemoryChunk* FreeChunkRight = UsedChunk->NextChunk;
760   Объявляет — int64 AvailableSize = UsedChunk->Size;
761   Если (FreeChunkLeft && FreeChunkLeft->bIsAvailable)
763     Обновляет AvailableSize операцией += с FreeChunkLeft->Size
765   Если (FreeChunkRight && FreeChunkRight->bIsAvailable)
767     Обновляет AvailableSize операцией += с FreeChunkRight->Size
771   Объявляет — int64 FinalSize = UsedChunk->GetFinalSize();
772   Если (FinalSize <= AvailableSize && CanRelocate(UsedChunk))
774     Возвращает UsedChunk
777 Возвращает nullptr
```

<a id="sym-1513343"></a>

## FGPUDefragAllocator::FindAdjacentToHole

Source/Runtime/RHI/Private/GPUDefragAllocator.cpp, строка 789 · function

```
FGPUDefragAllocator::FMemoryChunk * FGPUDefragAllocator::FindAdjacentToHole(FMemoryChunk * FreeChunk)
```

AST · строки 789–816

```
792 Объявляет — FMemoryChunk* LastFreeChunk = LastChunk;
793 Цикл с условием — while (LastFreeChunk && !LastFreeChunk->bIsAvailable)
795   Записывает в LastFreeChunk значение LastFreeChunk->PreviousChunk
798 Объявляет — FMemoryChunk* Chunk = LastFreeChunk;
799 Цикл с условием — while (Chunk && Chunk->Base > FreeChunk->Base)
802   Объявляет — const FMemoryChunk* Right = Chunk->NextChunk;
803   Если (Right && !Right->bIsAvailable && Right->GetFinalSize() < FreeChunk->Size && CanRelocate(Right))
805     Возвращает Chunk->NextChunk
808   Объявляет — const FMemoryChunk* Left = Chunk->PreviousChunk;
809   Если (Left && !Left->bIsAvailable && Left->GetFinalSize() < FreeChunk->Size && CanRelocate(Left))
811     Возвращает Chunk->PreviousChunk
813   Записывает в Chunk значение Chunk->PreviousFreeChunk
815 Возвращает nullptr
```

<a id="sym-1513344"></a>

## FGPUDefragAllocator::FindAny

Source/Runtime/RHI/Private/GPUDefragAllocator.cpp, строка 826 · function

```
FGPUDefragAllocator::FMemoryChunk * FGPUDefragAllocator::FindAny(FMemoryChunk * FreeChunk)
```

AST · строки 826–858

```
829 Объявляет — FMemoryChunk* BestChunk = nullptr;
830 Объявляет — int64 BestFit = MAX_int64;
831 Объявляет — FMemoryChunk* CurrentChunk = LastChunk;
832 Цикл с условием — while (CurrentChunk && CurrentChunk->Base > FreeChunk->Base)
834   Если (!CurrentChunk->bIsAvailable)
836     Объявляет — int64 CurrentFit = FreeChunk->Size - CurrentChunk->GetFinalSize();
839     Если (CurrentFit >= 0 && CurrentFit < BestFit && CanRelocate(CurrentChunk))
841       Если (RelocateAllowed(FreeChunk, CurrentChunk))
843         Записывает в BestFit значение CurrentFit
844         Записывает в BestChunk значение CurrentChunk
847         Если (CurrentFit == 0)
849           Выходит из ближайшего цикла или switch — break;
854   Записывает в CurrentChunk значение CurrentChunk->PreviousChunk
857 Возвращает BestChunk
```

<a id="sym-1513345"></a>

## FGPUDefragAllocator::CheckForErrors

Source/Runtime/RHI/Private/GPUDefragAllocator.cpp, строка 865 · function

```
void FGPUDefragAllocator::CheckForErrors(bool bCheckSortedFreeList)
```

AST · строки 865–905

```
867 Если (FirstFreeChunk == nullptr)
869   Завершает вызов без значения
872 Если (bCheckSortedFreeList)
874   Объявляет — FMemoryChunk* Chunk = FirstFreeChunk;
875   Объявляет — int64 TotalFreeMem = Chunk->Size;
876   Цикл с условием — while (Chunk->NextFreeChunk)
878     Вызывает check(Chunk->bIsAvailable)
879     Вызывает check(Chunk->Base < Chunk->NextFreeChunk->Base)
880     Вызывает check(!Chunk->NextChunk->bIsAvailable)
881     Вызывает check(Chunk->PreviousChunk == nullptr || !Chunk->PreviousChunk->bIsAvailable)
882     Записывает в Chunk значение Chunk->NextFreeChunk
883     Обновляет TotalFreeMem операцией += с Chunk->Size
885   Вызывает check(TotalFreeMem == AvailableMemorySize)
888 Объявляет — int64 TotalUsedMem = 0;
889 Объявляет — int64 TotalFreeMem = 0;
890 Объявляет — FMemoryChunk* Chunk = FirstChunk;
891 Цикл с условием — while (Chunk)
893   Если (Chunk->bIsAvailable)
895     Обновляет TotalFreeMem операцией += с Chunk->Size
897   Иначе
899     Обновляет TotalUsedMem операцией += с Chunk->Size
901   Записывает в Chunk значение Chunk->NextChunk
903 Вызывает check(TotalUsedMem == AllocatedMemorySize)
904 Вызывает check(TotalFreeMem == AvailableMemorySize)
```

<a id="sym-1513346"></a>

## FGPUDefragAllocator::ValidateRelocations

Source/Runtime/RHI/Private/GPUDefragAllocator.cpp, строка 908 · function

```
void FGPUDefragAllocator::ValidateRelocations(uint8 * UsedBaseAddress,uint64 Size)
```

AST · строки 908–924

```
910 Объявляет — FScopeLock SyncLock(&SynchronizationObject);
911 Цикл — for (int32 i = 0; i < Relocations.Num(); ++i)
913   Объявляет — const FRelocationEntry& Relocation = Relocations[i];
915   Объявляет — bool bBeforeOrig = (UsedBaseAddress + Size) <= Relocation.OldBase;
916   Объявляет — bool bAfterOrig = (UsedBaseAddress) >= (Relocation.OldBase + Relocation.Size);
918   Объявляет — bool bBeforeNew = (UsedBaseAddress + Size) <= Relocation.NewBase;
919   Объявляет — bool bAfterNew = (UsedBaseAddress) >= (Relocation.NewBase + Relocation.Size);
921   Объявляет — bool bAfterSync = Relocation.SyncIndex <= CompletedSyncIndex;
922   Вызывает checkf(((bBeforeOrig || bAfterOrig) && (bBeforeNew || bAfterNew)) || bAfterSync, TEXT("Corruption Hazard, Allocation not protected by sync size."))
```

<a id="sym-1513347"></a>

## FGPUDefragAllocator::RelocateIntoFreeChunk

Source/Runtime/RHI/Private/GPUDefragAllocator.cpp, строка 936 · function

```
FGPUDefragAllocator::FMemoryChunk * FGPUDefragAllocator::RelocateIntoFreeChunk(FRelocationStats & Stats,FMemoryChunk * FreeChunk,FMemoryChunk * SourceChunk)
```

AST · строки 936–1147

```
938 Вызывает check(!FreeChunk->IsLocked())
939 Вызывает check(!SourceChunk->IsLocked())
940 Вызывает check(FreeChunk->bIsAvailable)
941 Вызывает check(!SourceChunk->bIsAvailable)
944 Объявляет — void* UserPayload = SourceChunk->UserPayload;
945 Объявляет — const int64 OrigSize = SourceChunk->OrigSize;
946 Объявляет — const int64 OldSize = SourceChunk->Size;
947 Объявляет — const uint8* SourceOldBase = SourceChunk->Base;
948 Объявляет — const uint8* DestNewBase = FreeChunk->Base;
949 Объявляет — const int64 NewSize = SourceChunk->GetFinalSize();
950 Объявляет — const int64 UsedSize = FMath::Min(NewSize, OldSize);
951 Объявляет — TStatId SourceStat = SourceChunk->Stat;
954 Объявляет — const bool bFreeChunkPreviousAdjacent = SourceChunk->PreviousChunk == FreeChunk;
955 Объявляет — const bool bFreeChunkNextAdjacent = SourceChunk->NextChunk == FreeChunk;
956 Объявляет — const bool bAdjacentRelocation = bFreeChunkPreviousAdjacent || bFreeChunkNextAdjacent;
962 Ветка препроцессора — #if TRACK_RELOCATIONS
963   Если (GGPUDefragDumpRelocationsToTTY)
965     Вызывает printf("relocate link free chunk\n")
968 Вызывает LinkFreeChunk(SourceChunk)
970 Объявляет — FMemoryChunk* DestinationChunk;
971 Если (bAdjacentRelocation)
973   Записывает в DestinationChunk значение SourceChunk
975 Иначе
977   Записывает в DestinationChunk значение FreeChunk
980 Записывает в FreeChunk значение nullptr
983 Объявляет — int64 DestinationOffset = FMath::Max((NewSize - OldSize), (int64)0);
986 Объявляет — bool bRelocated = false;
987 Объявляет — uint8* NewBaseAddress = DestinationChunk->Base;
988 Если (SourceOldBase != (NewBaseAddress + DestinationOffset))
990   Вызывает Relocate(Stats, DestinationChunk, DestinationOffset, SourceOldBase, UsedSize, UserPayload)
991   Записывает в bRelocated значение true
994 Записывает в DestinationChunk->UserPayload значение UserPayload
996 Записывает в SourceChunk->OrigSize значение 0
997 Записывает в DestinationChunk->OrigSize значение OrigSize
1000 Вызывает PointerToChunkMap.Remove(SourceOldBase)
1001 Вызывает PointerToChunkMap.Add(NewBaseAddress, DestinationChunk)
1002 Записывает в SourceChunk->Stat значение TStatId()
1003 Записывает в DestinationChunk->Stat значение SourceStat
1006 Объявляет — FMemoryChunk* NextFreeChunk;
1007 Если (DestinationChunk->Size > NewSize)
1010   Вызывает Split(DestinationChunk, NewSize)
1011   Записывает в NextFreeChunk значение DestinationChunk->NextChunk
1012   Записывает в NextFreeChunk->bTail значение bAdjacentRelocation
1014   Если (bAdjacentRelocation)
1017     Если (bFreeChunkNextAdjacent)
1019       Вызывает ensureMsgf(!bRelocated, TEXT("free chunk was on the right, why did we relocate?"))
1021     Иначе
1039       Объявляет — int64 LeftShiftSize = (SourceOldBase - SourceChunk->Base);
1040       Объявляет — int64 RightAddSize = (NextFreeChunk->Size - LeftShiftSize);
1041       Объявляет — int64 RelocatableSize = FMath::Max((int64)((NextFreeChunk->Size - NewSize - RightAddSize)), (int64)0);
1042       Если ((RelocatableSize > 0) && NextFreeChunk->GetAvailableSize())
1044         Вызывает Split(NextFreeChunk, RelocatableSize)
1045         Объявляет — FMemoryChunk* InFlightTailChunk = NextFreeChunk->NextFreeChunk;
1048         Если (InFlightTailChunk->Size > OldSize)
1050           Вызывает Split(InFlightTailChunk, OldSize)
1055         Вызывает InFlightTailChunk->SetSyncIndex(CompletedSyncIndex, 0)
1056         Вызывает AllocateChunk(InFlightTailChunk, InFlightTailChunk->Size, false, false)
1057         Вызывает InFlightTailChunk->SetSyncIndex(GetCurrentSyncIndex(), InFlightTailChunk->Size)
1058         Операция — ++InFlightTailChunk->LockCount
1059         Вызывает PendingFreeChunks.AddTail(InFlightTailChunk)
1061       Иначе
1068         Вызывает NextFreeChunk->SetSyncIndex(GetCurrentSyncIndex(), FMath::Max(NextFreeChunk->SyncSize, OldSize))
1073 Иначе
1076   Вызывает check(DestinationChunk->Size == NewSize)
1077   Записывает в NextFreeChunk значение DestinationChunk->NextFreeChunk
1079 Вызывает DestinationChunk->UnlinkFree()
1083 Объявляет — int64 SourceChunkSyncSize = OldSize;
1085 Объявляет — const bool bSourceCoalescedOnLeft = SourceChunk->Base < SourceOldBase;
1086 Если (bSourceCoalescedOnLeft)
1092   Обновляет SourceChunkSyncSize операцией += с (SourceOldBase - SourceChunk->Base)
1097 Записывает в SourceChunkSyncSize значение FMath::Max(SourceChunkSyncSize, SourceChunk->SyncSize)
1101 Вызывает SourceChunk->SetSyncIndex(GetCurrentSyncIndex(), SourceChunkSyncSize)
1104 Объявляет — int64 DestinationSyncSize = NewSize;
1105 Если (DestinationChunk->IsRelocating())
1107   Записывает в DestinationSyncSize значение FMath::Max(DestinationChunk->SyncSize, NewSize)
1109 Вызывает DestinationChunk->SetSyncIndex(GetCurrentSyncIndex(), DestinationSyncSize)
1111 Если (NewSize != OldSize)
1113   Объявляет — int64 MemoryAdjustment = NewSize - OldSize;
1114   Вызывает FPlatformAtomics::InterlockedAdd(&AllocatedMemorySize, +MemoryAdjustment)
1115   Вызывает FPlatformAtomics::InterlockedAdd(&AvailableMemorySize, -MemoryAdjustment)
1116   Вызывает FPlatformAtomics::InterlockedAdd(&PendingMemoryAdjustment, -MemoryAdjustment)
1119 Ветка препроцессора — #if VALIDATE_MOVES
1120   Перебор — for (const auto& Relocation : Relocations)
1122     Объявляет — bool bBeforeReloc = (DestNewBase + OldSize) <= Relocation.NewBase;
1123     Объявляет — bool bAfterReloc = (DestNewBase) >= (Relocation.NewBase + Relocation.Size);
1125     Вызывает checkf((bBeforeReloc || bAfterReloc), TEXT("Corruption Hazard, Destinations overlap within same frame."))
1128 Ветка препроцессора — #if TRACK_RELOCATIONS
1129   Вызывает Relocations.Add(FRelocationEntry(SourceOldBase, DestNewBase, OldSize, GetCurrentSyncIndex()))
1131   Если (GGPUDefragDumpRelocationsToTTY)
1133     Вызывает printf("bFreeAdjOnLeft %i, bFreeAdjOnRight %i\n", bFreeChunkPreviousAdjacent, bFreeChunkNextAdjacent)
1141 Если (!bAdjacentRelocation && SourceOldBase < NewBaseAddress)
1144   Возвращает SourceChunk
1146 Возвращает NextFreeChunk
```

<a id="sym-1513348"></a>

## FGPUDefragAllocator::FinishAllRelocations

Source/Runtime/RHI/Private/GPUDefragAllocator.cpp, строка 1154 · function

```
bool FGPUDefragAllocator::FinishAllRelocations()
```

AST · строки 1154–1176

```
1156 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_DEFRAG_FinishRelocations)
1157 Объявляет — bool bWasAnyRelocationsInProgress = NumRelocationsInProgress > 0;
1159 Если (bWasAnyRelocationsInProgress)
1161   Вызывает BlockOnFence()
1165 Цикл — for (TDoubleLinkedList<FMemoryChunk*>::TIterator It(PendingFreeChunks.GetHead()); It; ++It)
1167   Объявляет — FMemoryChunk* Chunk = *It;
1168   Операция — --Chunk->LockCount
1169   Вызывает FreeChunk(Chunk)
1171 Вызывает PendingFreeChunks.Empty()
1173 Записывает в NumRelocationsInProgress значение 0
1175 Возвращает bWasAnyRelocationsInProgress
```

<a id="sym-1513349"></a>

## FGPUDefragAllocator::InsertFence

Source/Runtime/RHI/Private/GPUDefragAllocator.cpp, строка 1181 · function

```
void FGPUDefragAllocator::InsertFence()
```

AST · строки 1181–1188

```
1183 Если (!bBenchmarkMode)
1185   Записывает в PlatformSyncFence значение PlatformInsertFence()
1187 Операция — CurrentSyncIndex++
```

<a id="sym-1513350"></a>

## FGPUDefragAllocator::SetStaticMemoryPrivileges

Source/Runtime/RHI/Private/GPUDefragAllocator.cpp, строка 1191 · function

```
void FGPUDefragAllocator::SetStaticMemoryPrivileges()
```

AST · строки 1191–1204

```
1193 Объявляет — FScopedDurationTimer Timer(TimeInMemProtect);
1194 Объявляет — const int32 Count = BlocksToUnProtect.Num();
1195 Цикл — for (int32 i = Count - 1; i >= 0; --i)
1197   Объявляет — const FMemProtectTracker& Block = BlocksToUnProtect[i];
1198   Если (Block.SyncIndex >= CompletedSyncIndex)
1200     Вызывает PlatformSetStaticMemoryPrivileges(Block)
1201     Вызывает BlocksToUnProtect.RemoveAtSwap(i, EAllowShrinking::No)
```

<a id="sym-1513351"></a>

## FGPUDefragAllocator::BlockOnFence

Source/Runtime/RHI/Private/GPUDefragAllocator.cpp, строка 1210 · function

```
void FGPUDefragAllocator::BlockOnFence()
```

AST · строки 1210–1227

```
1212 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_DEFRAG_BlockOnFence)
1213 Если (CompletedSyncIndex < (CurrentSyncIndex - 1))
1215   Объявляет — uint32 StartTime = FPlatformTime::Cycles();
1216   Если (!bBenchmarkMode)
1218     Вызывает PlatformBlockOnFence(PlatformSyncFence)
1220   Записывает в CompletedSyncIndex значение CurrentSyncIndex - 1
1221   Обновляет BlockedCycles операцией += с FPlatformTime::Cycles() - StartTime
1223   Ветка препроцессора — #if VALIDATE_MEMORY_PROTECTION
1224     Вызывает SetStaticMemoryPrivileges()
```

<a id="sym-1513352"></a>

## FGPUDefragAllocator::BlockOnSyncIndex

Source/Runtime/RHI/Private/GPUDefragAllocator.cpp, строка 1234 · function

```
void FGPUDefragAllocator::BlockOnSyncIndex(uint32 SyncIndex)
```

AST · строки 1234–1249

```
1237 Если (SyncIndex > CompletedSyncIndex)
1239   Вызывает FinishAllRelocations()
1242   Если (SyncIndex > CompletedSyncIndex)
1244     Вызывает InsertFence()
1245     Вызывает BlockOnFence()
1246     Вызывает FinishAllRelocations()
```

<a id="sym-1513353"></a>

## FGPUDefragAllocator::RelocateAllowed

Source/Runtime/RHI/Private/GPUDefragAllocator.cpp, строка 1282 · function

```
FGPUDefragAllocator::FMemoryChunk * FGPUDefragAllocator::RelocateAllowed(FMemoryChunk * FreeChunk,FMemoryChunk * UsedChunk)
```

AST · строки 1282–1295

```
1284 Объявляет — FMemoryChunk* AllowedChunk = nullptr;
1285 Объявляет — int64 MemDist = 0;
1286 Если (UsedChunk)
1288   Записывает в MemDist значение FMath::Abs(FreeChunk->Base - UsedChunk->Base)
1290 Если (UsedChunk && (GGPUDefragAllowOverlappedMoves != 0 || (MemDist >= UsedChunk->Size)))
1292   Записывает в AllowedChunk значение UsedChunk
1294 Возвращает AllowedChunk
```

<a id="sym-1513354"></a>

## FGPUDefragAllocator::PartialDefragmentationFast

Source/Runtime/RHI/Private/GPUDefragAllocator.cpp, строка 1297 · function

```
void FGPUDefragAllocator::PartialDefragmentationFast(FRelocationStats & Stats,double StartTime)
```

AST · строки 1297–1354

```
1299 Объявляет — FMemoryChunk* FreeChunk = FirstFreeChunk;
1300 Цикл с условием — while (FreeChunk /*&& ReallocationRequests.Num() > 0*/ && Stats.NumBytesRelocated < Settings.MaxDefragRelocations && Stats.NumRelocations < GGPUDefragMaxRelocations)
1302   Объявляет — FRequestNode* BestRequestNode = nullptr;
1303   Объявляет — FMemoryChunk* BestChunk = nullptr;
1305   Если (FreeChunk->DefragCounter)
1307     Операция — FreeChunk->DefragCounter--
1309   Иначе
1315     Записывает в BestChunk значение RelocateAllowed(FreeChunk, FindAdjacent(FreeChunk->NextChunk, true))
1317     Если (!BestChunk)
1320       Записывает в BestChunk значение RelocateAllowed(FreeChunk, FindAdjacentToHole(FreeChunk))
1324   Если (BestChunk)
1326     Записывает в FreeChunk значение RelocateIntoFreeChunk(Stats, FreeChunk, BestChunk)
1328   Иначе
1331     Если (FreeChunk->DefragCounter == 0 && (FreeChunk->NextFreeChunk))
1334       Если (FreeChunk->Size < DEFRAG_SMALL_CHUNK_SIZE)
1336         Записывает в FreeChunk->DefragCounter значение DEFRAG_SMALL_CHUNK_COUNTER_MIN + FMath::RandHelper(DEFRAG_SMALL_CHUNK_COUNTER_MAX - DEFRAG_SMALL_CHUNK_COUNTER_MIN)
1338       Иначе
1340         Записывает в FreeChunk->DefragCounter значение DEFRAG_CHUNK_COUNTER_MIN + FMath::RandHelper(DEFRAG_CHUNK_COUNTER_MAX - DEFRAG_CHUNK_COUNTER_MIN)
1344     Записывает в FreeChunk значение FreeChunk->NextFreeChunk
1348   Объявляет — double TimeSpent = FPlatformTime::Seconds() - StartTime;
1349   Если ((GGPUDefragEnableTimeLimits != 0) && (TimeSpent > PARTIALDEFRAG_TIMELIMIT))
1351     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1513355"></a>

## FGPUDefragAllocator::PartialDefragmentationSlow

Source/Runtime/RHI/Private/GPUDefragAllocator.cpp, строка 1356 · function

```
void FGPUDefragAllocator::PartialDefragmentationSlow(FRelocationStats & Stats,double StartTime)
```

AST · строки 1356–1409

```
1358 Если (Stats.NumBytesRelocated > 0)
1360   Завершает вызов без значения
1363 Объявляет — FMemoryChunk* FreeChunk = FirstFreeChunk;
1364 Цикл с условием — while (FreeChunk /*&& ReallocationRequests.Num() > 0*/ && Stats.NumBytesRelocated < Settings.MaxDefragRelocations && Stats.NumRelocations < GGPUDefragMaxRelocations)
1366   Объявляет — FRequestNode* BestRequestNode = nullptr;
1367   Объявляет — FMemoryChunk* BestChunk = nullptr;
1369   Если (FreeChunk->DefragCounter)
1371     Операция — FreeChunk->DefragCounter--
1373   Иначе
1376     Записывает в BestChunk значение FindAny(FreeChunk)
1379   Если (BestChunk)
1381     Записывает в FreeChunk значение RelocateIntoFreeChunk(Stats, FreeChunk, BestChunk)
1383   Иначе
1386     Если (FreeChunk->DefragCounter == 0 && (FreeChunk->NextFreeChunk))
1389       Если (FreeChunk->Size < DEFRAG_SMALL_CHUNK_SIZE)
1391         Записывает в FreeChunk->DefragCounter значение DEFRAG_SMALL_CHUNK_COUNTER_MIN + FMath::RandHelper(DEFRAG_SMALL_CHUNK_COUNTER_MAX - DEFRAG_SMALL_CHUNK_COUNTER_MIN)
1393       Иначе
1395         Записывает в FreeChunk->DefragCounter значение DEFRAG_CHUNK_COUNTER_MIN + FMath::RandHelper(DEFRAG_CHUNK_COUNTER_MAX - DEFRAG_CHUNK_COUNTER_MIN)
1399     Записывает в FreeChunk значение FreeChunk->NextFreeChunk
1403   Объявляет — double TimeSpent = FPlatformTime::Seconds() - StartTime;
1404   Если ((GGPUDefragEnableTimeLimits != 0) && (TimeSpent > PARTIALDEFRAG_TIMELIMIT))
1406     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1513356"></a>

## FGPUDefragAllocator::PartialDefragmentationDownshift

Source/Runtime/RHI/Private/GPUDefragAllocator.cpp, строка 1418 · function

```
void FGPUDefragAllocator::PartialDefragmentationDownshift(FRelocationStats & Stats,double StartTime)
```

AST · строки 1418–1451

```
1420 Объявляет — FMemoryChunk* FreeChunk = FirstFreeChunk;
1421 Цикл с условием — while (FreeChunk && Stats.NumBytesRelocated < Settings.MaxDefragRelocations && Stats.NumBytesDownShifted < Settings.MaxDefragDownShift && Stats.NumRelocations < GGPUDefragMaxRelocations)
1423   Объявляет — FMemoryChunk* BestChunk = nullptr;
1426   Записывает в BestChunk значение FindAdjacent(FreeChunk->NextChunk, true)
1428   Объявляет — int64 MemDist = 0;
1429   Если (BestChunk)
1431     Записывает в MemDist значение FMath::Abs(FreeChunk->Base - BestChunk->Base)
1434   Если (BestChunk && (GGPUDefragAllowOverlappedMoves != 0 || (MemDist >= BestChunk->Size)))
1436     Обновляет Stats.NumBytesDownShifted операцией += с BestChunk->Size
1437     Записывает в FreeChunk значение RelocateIntoFreeChunk(Stats, FreeChunk, BestChunk)
1439   Иначе
1441     Записывает в FreeChunk значение FreeChunk->NextFreeChunk
1445   Объявляет — double TimeSpent = FPlatformTime::Seconds() - StartTime;
1446   Если ((GGPUDefragEnableTimeLimits != 0) && (TimeSpent > PARTIALDEFRAG_TIMELIMIT))
1448     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1513357"></a>

## FGPUDefragAllocator::FullDefragmentation

Source/Runtime/RHI/Private/GPUDefragAllocator.cpp, строка 1458 · function

```
void FGPUDefragAllocator::FullDefragmentation(FRelocationStats & Stats)
```

AST · строки 1458–1490

```
1460 Объявляет — FMemoryChunk* FreeChunk = FirstFreeChunk;
1461 Цикл с условием — while (FreeChunk)
1464   Объявляет — FMemoryChunk* BestChunk = FindAdjacentToHole(FreeChunk);
1466   Если (!BestChunk)
1469     Записывает в BestChunk значение FindAny(FreeChunk)
1471     Если (!BestChunk)
1474       Записывает в BestChunk значение FindAdjacent(FreeChunk->NextChunk, true)
1475       Если (BestChunk)
1477         Обновляет Stats.NumBytesDownShifted операцией += с BestChunk->Size
1481   Если (BestChunk)
1483     Записывает в FreeChunk значение RelocateIntoFreeChunk(Stats, FreeChunk, BestChunk)
1485   Иначе
1487     Записывает в FreeChunk значение FreeChunk->NextFreeChunk
```

<a id="sym-1513358"></a>

## FGPUDefragAllocator::Tick

Source/Runtime/RHI/Private/GPUDefragAllocator.cpp, строка 1500 · function

```
int32 FGPUDefragAllocator::Tick(FRelocationStats & Stats,bool bPanicDefrag)
```

AST · строки 1500–1580

```
1502 Объявляет — FScopeLock SyncLock(&SynchronizationObject);
1504 Ветка препроцессора — #if VALIDATE_MEMORY_PROTECTION
1505   Записывает в TimeInMemProtect значение 0
1508 Вызывает SET_CYCLE_COUNTER(STAT_TexturePool_Blocked, BlockedCycles)
1509 Объявляет — double StartTime = FPlatformTime::Seconds();
1510 Записывает в BlockedCycles значение 0
1514 Вызывает FinishAllRelocations()
1516 Ветка препроцессора — #if VALIDATE_SYNC_SIZE || VALIDATE_MOVES
1517   Вызывает Relocations.Empty()
1521 Вызывает SortFreeList(Stats.NumHoles, Stats.LargestHoleSize)
1525 Если (!bPanicDefrag)
1528   Вызывает PartialDefragmentationFast(Stats, StartTime)
1530   Вызывает PartialDefragmentationSlow(Stats, StartTime)
1535 Иначе
1537   Вызывает FullDefragmentation(Stats)
1541 Ветка препроцессора — #if VALIDATE_MEMORY_PROTECTION
1543   Объявляет — FScopedDurationTimer MemProtectTimer(TimeInMemProtect);
1544   Вызывает PlatformSetRelocationMemoryPrivileges(BlocksToProtect)
1545   Вызывает BlocksToUnProtect.Append(BlocksToProtect)
1546   Вызывает BlocksToProtect.Reset()
1549 Записывает в NumRelocationsInProgress значение Stats.NumRelocations
1552 Вызывает InsertFence()
1554 Обновляет TotalNumRelocations операцией += с Stats.NumRelocations
1555 Обновляет TotalNumBytesRelocated операцией += с Stats.NumBytesRelocated
1556 Записывает в MaxNumHoles значение FMath::Max(MaxNumHoles, Stats.NumHoles)
1557 Записывает в MinLargestHole значение FMath::Min(MinLargestHole, Stats.LargestHoleSize)
1558 Записывает в CurrentLargestHole значение Stats.LargestHoleSize
1559 Записывает в CurrentNumHoles значение Stats.NumHoles
1561 Ветка препроцессора — #if GPU_DEFRAG_SANITYCHECK
1562   Объявляет — FMemoryChunk* TestChunk = FirstChunk;
1563   Цикл с условием — while (TestChunk)
1565     Объявляет — FMemoryChunk* TestAgainstChunk = TestChunk->NextChunk;
1566     Цикл с условием — while (TestAgainstChunk)
1568       Объявляет — bool bBefore = (TestChunk->Base + TestChunk->Size) <= TestAgainstChunk->Base;
1569       Объявляет — bool bAfter = TestChunk->Base >= (TestAgainstChunk->Base + TestAgainstChunk->Size);
1571       Вызывает checkf(bBefore || bAfter, TEXT("%i, %i"), (int32)bBefore, (int32)bAfter)
1572       Вызывает check(TestChunk->Base != TestAgainstChunk->Base)
1573       Записывает в TestAgainstChunk значение TestAgainstChunk->NextChunk
1575     Записывает в TestChunk значение TestChunk->NextChunk
1579 Возвращает Stats.NumBytesRelocated
```

<a id="sym-1513359"></a>

## FGPUDefragAllocator::DumpAllocs

Source/Runtime/RHI/Private/GPUDefragAllocator.cpp, строка 1585 · function

```
void FGPUDefragAllocator::DumpAllocs(FOutputDevice & Ar)
```

AST · строки 1585–1644

```
1588 Объявляет — int64 UsedSize = 0;
1589 Объявляет — int64 FreeSize = 0;
1590 Объявляет — int64 NumUsedChunks = 0;
1591 Объявляет — int64 NumFreeChunks = 0;
1594 Объявляет — int64 NumBlocks = MemorySize / AllocationAlignment;
1595 Объявляет — int64 Dimension = 1 + NumBlocks / FMath::TruncToInt(FMath::Sqrt(static_cast<float>(NumBlocks)));
1596 Объявляет — TArray<FColor> AllocationVisualization;
1597 Вызывает AllocationVisualization.AddZeroed(Dimension * Dimension)
1598 Объявляет — int64 VisIndex = 0;
1601 Объявляет — FMemoryChunk* CurrentChunk = FirstChunk;
1602 Цикл с условием — while (CurrentChunk)
1604   Объявляет — FColor VisColor;
1606   Если (CurrentChunk->bIsAvailable)
1608     Операция — NumFreeChunks++
1609     Обновляет FreeSize операцией += с CurrentChunk->Size
1610     Записывает в VisColor значение FColor(0, 255, 0)
1613   Иначе
1615     Операция — NumUsedChunks++
1616     Обновляет UsedSize операцией += с CurrentChunk->Size
1619     Если (NumUsedChunks % 2 == 0)
1621       Записывает в VisColor значение FColor(255, 0, 0)
1623     Иначе
1625       Записывает в VisColor значение FColor(192, 0, 0)
1629   Цикл — for (int32 i = 0; i < (CurrentChunk->Size / AllocationAlignment); i++)
1631     Записывает в AllocationVisualization[VisIndex++] значение VisColor
1634   Записывает в CurrentChunk значение CurrentChunk->NextChunk
1637 Вызывает check(UsedSize == AllocatedMemorySize)
1638 Вызывает check(FreeSize == AvailableMemorySize)
1642 Вызывает Ar.Logf(TEXT("BestFitAllocator: Allocated %i KByte in %i chunks, leaving %i KByte in %i chunks."), UsedSize / 1024, NumUsedChunks, FreeSize / 1024, NumFreeChunks)
1643 Вызывает Ar.Logf(TEXT("BestFitAllocator: %5.2f ms in allocator"), TimeSpentInAllocator * 1000)
```

<a id="sym-1513360"></a>

## FillVizualizeData

Source/Runtime/RHI/Private/GPUDefragAllocator.cpp, строка 1650 · function

```
void FillVizualizeData(FColor * TextureData,int32 & X,int32 & Y,int32 & NumBytes,const FColor & Color1,const FColor & Color2,const int32 SizeX,const int32 SizeY,const int32 Pitch,const int32 PixelSize)
```

AST · строки 1650–1673

```
1653 Объявляет — int32 MaxPixelIndex = FMath::Max((NumBytes - 1) / PixelSize, 1);
1654 Объявляет — int32 PixelIndex = 0;
1655 Цикл с условием — while (NumBytes > 0)
1657   Объявляет — FColor& PixelColor = TextureData[Y*Pitch + X];
1658   Записывает в PixelColor.R значение (int32(Color1.R) * PixelIndex + int32(Color2.R) * (MaxPixelIndex - PixelIndex)) / MaxPixelIndex
1659   Записывает в PixelColor.G значение (int32(Color1.G) * PixelIndex + int32(Color2.G) * (MaxPixelIndex - PixelIndex)) / MaxPixelIndex
1660   Записывает в PixelColor.B значение (int32(Color1.B) * PixelIndex + int32(Color2.B) * (MaxPixelIndex - PixelIndex)) / MaxPixelIndex
1661   Записывает в PixelColor.A значение 255
1662   Если (++X >= SizeX)
1664     Записывает в X значение 0
1665     Если (++Y >= SizeY)
1667       Выходит из ближайшего цикла или switch — break;
1670   Операция — PixelIndex++
1671   Обновляет NumBytes операцией -= с PixelSize
```

<a id="sym-1513361"></a>

## FGPUDefragAllocator::GetTextureMemoryVisualizeData

Source/Runtime/RHI/Private/GPUDefragAllocator.cpp, строка 1686 · function

```
bool FGPUDefragAllocator::GetTextureMemoryVisualizeData(FColor * TextureData,int32 SizeX,int32 SizeY,int32 Pitch,const int32 PixelSize)
```

AST · строки 1686–1739

```
1688 Вызывает check(Align(Pitch, sizeof(FColor)) == Pitch)
1689 Обновляет Pitch операцией /= с sizeof(FColor)
1690 Объявляет — FColor TypeColor[2][6] = // Allocated: Free: Locked: Relocating: Resizing: Resized: { { FColor(220, 220, 220), FColor(50, 50, 50), FColor(220, 0, 0), FColor(220, 220, 0), FColor(0, 220, 0), FColor(0, 140, 0) }, { FColor(180, 180, 180), FColor(50, 50, 50), FColor(180, 0, 0), FColor(180, 180, 0), FColor(0, 180, 0), FColor(0, 50, 0) } };
1694 Объявляет — int32 X = 0;
1695 Объявляет — int32 Y = 0;
1696 Объявляет — int32 NumBytes = 0;
1697 Объявляет — EMemoryElementType CurrentType = MET_Allocated;
1698 Объявляет — FMemoryChunk* Chunk = FirstChunk;
1699 Объявляет — FMemoryChunk* CurrentChunk = nullptr;
1700 Объявляет — bool bIsColoringUsableRelocatingMemory = false;
1701 Цикл с условием — while (Chunk && Y < SizeY)
1703   Объявляет — EMemoryElementType ChunkType = GetChunkType(Chunk);
1706   Объявляет — FColor Color1 = TypeColor[0][CurrentType];
1707   Объявляет — FColor Color2 = TypeColor[1][CurrentType];
1710   Если (CurrentType == MET_Relocating)
1713     Объявляет — int32 UsableMemorySize = CurrentChunk->Size - CurrentChunk->SyncSize;
1714     Обновляет NumBytes операцией -= с UsableMemorySize
1715     Вызывает FillVizualizeData(TextureData, X, Y, NumBytes, Color1, Color2, SizeX, SizeY, Pitch, PixelSize)
1718     Обновляет NumBytes операцией += с UsableMemorySize
1719     Записывает в Color1 значение TypeColor[0][MET_Relocating]
1720     Записывает в Color2 значение TypeColor[1][MET_Resized]
1723   Вызывает FillVizualizeData(TextureData, X, Y, NumBytes, Color1, Color2, SizeX, SizeY, Pitch, PixelSize)
1725   Записывает в CurrentType значение ChunkType
1726   Записывает в CurrentChunk значение Chunk
1727   Обновляет NumBytes операцией += с Chunk->Size
1728   Записывает в Chunk значение Chunk->NextChunk
1732 Объявляет — int32 NumRemainingPixels = SizeY * Pitch - (Y*Pitch + X);
1733 Если (NumRemainingPixels > 0)
1735   Вызывает FMemory::Memzero(&TextureData[Y*Pitch + X], NumRemainingPixels * sizeof(FColor))
1738 Возвращает true
```

<a id="sym-1513362"></a>

## FGPUDefragAllocator::GetMemoryLayout

Source/Runtime/RHI/Private/GPUDefragAllocator.cpp, строка 1741 · function

```
void FGPUDefragAllocator::GetMemoryLayout(TArray<FMemoryLayoutElement> & MemoryLayout)
```

AST · строки 1741–1751

```
1743 Объявляет — FMemoryChunk* Chunk = FirstChunk;
1744 Вызывает MemoryLayout.Empty(512)
1745 Цикл с условием — while (Chunk)
1747   Объявляет — EMemoryElementType ChunkType = GetChunkType(Chunk);
1748   Вызывает MemoryLayout.Emplace(Chunk->Size, ChunkType)
1749   Записывает в Chunk значение Chunk->NextChunk
```

<a id="sym-1513363"></a>

## FGPUDefragAllocator::GetChunkType

Source/Runtime/RHI/Private/GPUDefragAllocator.cpp, строка 1753 · function

```
FGPUDefragAllocator::EMemoryElementType FGPUDefragAllocator::GetChunkType(FMemoryChunk * Chunk) const
```

AST · строки 1753–1777

```
1755 Объявляет — EMemoryElementType ChunkType;
1756 Если (Chunk == nullptr)
1758   Записывает в ChunkType значение MET_Max
1760 Иначе
1760   Если (Chunk->IsRelocating())
1762     Записывает в ChunkType значение MET_Relocating
1764   Иначе
1764     Если (Chunk->bIsAvailable)
1766       Записывает в ChunkType значение MET_Free
1768     Иначе
1768       Если (CanRelocate(Chunk) == false)
1770         Записывает в ChunkType значение MET_Locked
1772       Иначе
1774         Записывает в ChunkType значение MET_Allocated
1776 Возвращает ChunkType
```

<a id="sym-1513364"></a>

## FGPUDefragAllocator::GetLargestAvailableAllocation

Source/Runtime/RHI/Private/GPUDefragAllocator.cpp, строка 1785 · function

```
int32 FGPUDefragAllocator::GetLargestAvailableAllocation(int32 * OutNumFreeChunks)
```

AST · строки 1785–1802

```
1787 Объявляет — FScopeLock SyncLock(&SynchronizationObject);
1788 Объявляет — int32 NumFreeChunks = 0;
1789 Объявляет — int64 LargestChunkSize = 0;
1790 Объявляет — FMemoryChunk* FreeChunk = FirstFreeChunk;
1791 Цикл с условием — while (FreeChunk)
1793   Операция — NumFreeChunks++
1794   Записывает в LargestChunkSize значение FMath::Max(LargestChunkSize, FreeChunk->Size)
1795   Записывает в FreeChunk значение FreeChunk->NextFreeChunk
1797 Если (OutNumFreeChunks)
1799   Записывает в *OutNumFreeChunks значение NumFreeChunks
1801 Возвращает LargestChunkSize
```

<a id="sym-1513365"></a>

## FGPUDefragAllocator::DefragmentMemory

Source/Runtime/RHI/Private/GPUDefragAllocator.cpp, строка 1809 · function

```
void FGPUDefragAllocator::DefragmentMemory(FRelocationStats & Stats)
```

AST · строки 1809–1834

```
1811 Объявляет — double StartTime = FPlatformTime::Seconds();
1813 Вызывает Tick(Stats, true)
1815 Объявляет — double MidTime = FPlatformTime::Seconds();
1817 Если (Stats.NumRelocations > 0)
1819   Вызывает BlockOnFence()
1822 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
1823   Объявляет — int32 NumHolesBefore = Stats.NumHoles;
1824   Объявляет — int32 NumHolesAfter = 0;
1825   Объявляет — int64 LargestHoleBefore = Stats.LargestHoleSize;
1826   Объявляет — int64 LargestHoleAfter = GetLargestAvailableAllocation(&NumHolesAfter);
1827   Объявляет — double EndTime = FPlatformTime::Seconds();
1828   Объявляет — double TotalDuration = EndTime - StartTime;
1829   Объявляет — double GPUDuration = EndTime - MidTime;
1830   Записывает в LargestHoleAfter значение GetLargestAvailableAllocation(&NumHolesAfter)
1831   Вызывает UE_LOGF(LogRHI, Warning, "DEFRAG: %.1f ms (GPU %.1f ms), Available: %.3f MB, NumRelocations: %d, Relocated: %.3f MB, NumHolesBefore: %d, NumHolesAfter: %d, LargestHoleBefore: %.3f MB, LargestHoleAfter: %.3f MB", TotalDuration*1000.0, GPUDuration*1000.0, AvailableMemorySize / 1024.0f / 1024.0f, Stats.NumRelocations, float(Stats.NumBytesRelocated) / 1024.0f / 1024.0f, NumHolesBefore, NumHolesAfter, float(LargestHoleBefore) / 1024.f / 1024.0f, float(LargestHoleAfter) / 1024.0f / 1024.0f)
```

<a id="sym-1513366"></a>

## FGPUDefragAllocator::Coalesce

Source/Runtime/RHI/Private/GPUDefragAllocator.cpp, строка 1842 · function

```
void FGPUDefragAllocator::Coalesce(FMemoryChunk * FreedChunk)
```

AST с фрагментами · строки 1842–1913

```
1844 Вызывает check(FreedChunk)
1845 Вызывает check(!FreedChunk->IsLocked())
1847 Объявляет — uint32 LatestSyncIndex = 0;
1848 Объявляет — int64 LatestSyncSize = 0;
1849 Объявляет — int64 LeftSize = 0;
1850 Объявляет — int64 RightSize = 0;
1853 Объявляет — FMemoryChunk* LeftChunk = FreedChunk->PreviousChunk;
1854 Если (LeftChunk && LeftChunk->bIsAvailable)
1856   Вызывает check(!LeftChunk->IsLocked())
1857   Записывает в LeftSize значение LeftChunk->Size
1860   Если (LeftChunk->IsRelocating())
1862     Записывает в LatestSyncIndex значение LeftChunk->SyncIndex
1863     Записывает в LatestSyncSize значение LeftChunk->SyncSize
1867   Операция — delete LeftChunk
1871 Если (FreedChunk->IsRelocating())
1873   Записывает в LatestSyncIndex значение FMath::Max(LatestSyncIndex, FreedChunk->SyncIndex)
1874   Записывает в LatestSyncSize значение LeftSize + FreedChunk->SyncSize
1878 Объявляет — FMemoryChunk* RightChunk = FreedChunk->NextChunk;
1879 Если (RightChunk && RightChunk->bIsAvailable)
1881   Вызывает check(!RightChunk->IsLocked())
1882   Записывает в RightSize значение RightChunk->Size
1885   Если (RightChunk->IsRelocating())
1887     Записывает в LatestSyncIndex значение FMath::Max(LatestSyncIndex, RightChunk->SyncIndex)
1888     Записывает в LatestSyncSize значение LeftSize + FreedChunk->Size + RightChunk->SyncSize
1892   Операция — delete RightChunk
1895 Ветка препроцессора — #if TRACK_RELOCATIONS
1896   Если (GGPUDefragDumpRelocationsToTTY)
1898     Вызывает printf("FreeChunk Before Coalesce: 0x%p, %i, %i, %i\n", FreedChunk->Base, (int32)FreedChunk->Size, (int32)FreedChunk->SyncSize, (int32)FreedChunk->SyncIndex)
1903 Обновляет FreedChunk->Base операцией -= с LeftSize
1904 Обновляет FreedChunk->Size операцией += с LeftSize + RightSize
1905 Вызывает FreedChunk->SetSyncIndex(LatestSyncIndex, LatestSyncSize)
1907 Ветка препроцессора — #if TRACK_RELOCATIONS
1908   Если (GGPUDefragDumpRelocationsToTTY)
1910     Вызывает printf("FreeChunk AFter Coalesce: 0x%p, %i, %i, %i\n", FreedChunk->Base, (int32)FreedChunk->Size, (int32)FreedChunk->SyncSize, (int32)FreedChunk->SyncIndex)
```

<a id="sym-1513367"></a>

## FGPUDefragAllocator::Benchmark

Source/Runtime/RHI/Private/GPUDefragAllocator.cpp, строка 1926 · function

```
void FGPUDefragAllocator::Benchmark(int32 MinChunkSize,int32 MaxChunkSize,float FreeRatio,float LockRatio,bool bFullDefrag,bool bSaveImages,const TCHAR * Filename)
```

AST · строки 1926–2156

```
1929 Ветка препроцессора — #if 0
1930   Ветка препроцессора — #if !(UE_BUILD_SHIPPING ||UE_BUILD_TEST)
1931     Объявляет — int64 OriginalAllocatedMemorySize = AllocatedMemorySize;
1932     Объявляет — int64 OriginalAvailableMemorySize = AvailableMemorySize;
1933     Объявляет — FRandomStream Rand(0x1ee7c0de);
1934     Объявляет — TArray<void*> Chunks;
1935     Объявляет — TArray<FMemoryChunk*> OriginalChunks;
1936     Объявляет — TArray<FMemoryChunk*> TempLockedChunks;
1937     Вызывает Chunks.Reserve(512)
1938     Вызывает OriginalChunks.Reserve(512)
1939     Вызывает TempLockedChunks.Reserve(512)
1942     Объявляет — FMemoryChunk* OriginalChunk = FirstChunk;
1943     Цикл с условием — while (OriginalChunk)
1945       Если (!OriginalChunk->bIsAvailable && !OriginalChunk->IsLocked())
1947         Операция — OriginalChunk->LockCount++
1948         Вызывает OriginalChunks.Add(OriginalChunk)
1950       Записывает в OriginalChunk значение OriginalChunk->NextChunk
1953     Объявляет — TArray<FMemoryLayoutElement> MemoryLayout;
1954     Если (Filename)
1956       Объявляет — FArchive* Ar = IFileManager::Get().CreateFileReader(Filename);
1957       Если (Ar)
1959         Операция — *Ar << MemoryLayout
1960         Операция — delete Ar
1964     Если (MemoryLayout.Num() > 0)
1967       Цикл — for (int32 LayoutIndex = 0; LayoutIndex < MemoryLayout.Num(); ++LayoutIndex)
1969         Объявляет — FMemoryLayoutElement& LayoutElement = MemoryLayout[LayoutIndex];
1970         Объявляет — void* Ptr = Allocate(LayoutElement.Size, 1, true);
1971         Если (Ptr)
1973           Вызывает Chunks.Add(Ptr)
1975         Иначе
1977           Выходит из ближайшего цикла или switch — break;
1982       Цикл — for (int32 LayoutIndex = 0; LayoutIndex < Chunks.Num(); ++LayoutIndex)
1984         Объявляет — FMemoryLayoutElement& LayoutElement = MemoryLayout[LayoutIndex];
1985         Выбор ветви — switch (LayoutElement.Type)
1987           Ветка MET_Free
1989             Вызывает Free(Chunks[LayoutIndex])
1990             Выходит из ближайшего цикла или switch — break;
1992           Ветка MET_Relocating
1993           Ветка MET_Resized
1994           Ветка MET_Locked
1996             Объявляет — FMemoryChunk* Chunk = PointerToChunkMap.FindRef(Chunks[LayoutIndex]);
1997             Операция — Chunk->LockCount++
1998             Вызывает TempLockedChunks.Add(Chunk)
1999             Выходит из ближайшего цикла или switch — break;
2004     Иначе
2007       Объявляет — void* Ptr = nullptr;
2008       Тело цикла — do
2010         Объявляет — int32 ChunkSize = Align((FMath::TruncToInt((MaxChunkSize - MinChunkSize)*Rand.GetFraction()) + MinChunkSize), 4096);
2011         Записывает в Ptr значение Allocate(ChunkSize, 1, true)
2012         Если (Ptr)
2014           Вызывает Chunks.Add(Ptr)
2008       Условие продолжения — (Ptr)
2019       Объявляет — int32 SizeToFree = FMath::TruncToInt(FreeRatio * MemorySize);
2020       Цикл с условием — while (SizeToFree > 0 && Chunks.Num() > 0)
2022         Объявляет — int32 ChunkIndex = FMath::TruncToInt(Chunks.Num() * Rand.GetFraction());
2023         Объявляет — void* FreePtr = Chunks[ChunkIndex];
2024         Объявляет — int32 ChunkSize = GetAllocatedSize(FreePtr);
2025         Вызывает Free(FreePtr)
2026         Вызывает Chunks.RemoveAtSwap(ChunkIndex)
2027         Обновляет SizeToFree операцией -= с ChunkSize
2031       Объявляет — int32 SizeToLock = FMath::TruncToInt(LockRatio * MemorySize);
2032       Цикл с условием — while (SizeToLock > 0 && Chunks.Num() > 0)
2034         Объявляет — int32 ChunkIndex = FMath::TruncToInt(Chunks.Num() * Rand.GetFraction());
2035         Объявляет — void* ChunkPtr = Chunks[ChunkIndex];
2036         Объявляет — FMemoryChunk* Chunk = PointerToChunkMap.FindRef(ChunkPtr);
2037         Операция — Chunk->LockCount++
2038         Вызывает TempLockedChunks.Add(Chunk)
2039         Обновляет SizeToLock операцией -= с Chunk->Size
2043     Записывает в bBenchmarkMode значение true
2046     Объявляет — TArray<FColor> Bitmap;
2047     Если (bSaveImages)
2049       Вызывает Bitmap.AddZeroed(256 * 256)
2050       Вызывает GetTextureMemoryVisualizeData(Bitmap.GetData(), 256, 256, 256 * sizeof(FColor), 4096)
2055     Объявляет — int32 NumTicks = 0;
2056     Объявляет — int32 NumBytesRelocated = 0;
2057     Объявляет — TArray<int32> LargestHole;
2058     Объявляет — TArray<double> Timers;
2059     Вызывает LargestHole.Reserve(4096)
2060     Вызывает Timers.Reserve(4096)
2061     Объявляет — int32 Result = 1;
2062     Объявляет — double StartTime = FPlatformTime::Seconds();
2063     Цикл с условием — while (Result && FirstFreeChunk && FirstFreeChunk->NextFreeChunk != nullptr)
2065       Объявляет — FGPUDefragAllocator::FRelocationStats Stats;
2066       Записывает в Result значение Tick(Stats, bFullDefrag)
2067       Вызывает LargestHole.Add(Stats.LargestHoleSize)
2068       Вызывает Timers.Add(FPlatformTime::Seconds())
2069       Обновляет NumBytesRelocated операцией += с Stats.NumBytesRelocated
2070       Операция — NumTicks++
2073       Если (Filename)
2075         Записывает в Result значение 0
2078     Объявляет — double Duration = FPlatformTime::Seconds() - StartTime;
2079     Вызывает FinishAllRelocations()
2082     Объявляет — double StartTime2 = FPlatformTime::Seconds();
2083     Цикл — for (int32 ExtraTiming = 0; ExtraTiming < 2; ++ExtraTiming)
2085       Объявляет — FGPUDefragAllocator::FRelocationStats Stats;
2086       Записывает в Result значение Tick(Stats, false)
2088     Объявляет — double Duration2 = (FPlatformTime::Seconds() - StartTime2) / 2;
2091     Если (bSaveImages)
2093       Вызывает GetTextureMemoryVisualizeData(Bitmap.GetData(), 256, 256, 256 * sizeof(FColor), 4096)
2097     Записывает в bBenchmarkMode значение false
2100     Объявляет — float DefragmentationRatios[5];
2101     Записывает в DefragmentationRatios[0] значение LargestHole[FMath::TruncToInt(LargestHole.Num() * 0.00f)] / float(AvailableMemorySize)
2102     Записывает в DefragmentationRatios[1] значение LargestHole[FMath::TruncToInt(LargestHole.Num() * 0.25f)] / float(AvailableMemorySize)
2103     Записывает в DefragmentationRatios[2] значение LargestHole[FMath::TruncToInt(LargestHole.Num() * 0.50f)] / float(AvailableMemorySize)
2104     Записывает в DefragmentationRatios[3] значение LargestHole[FMath::TruncToInt(LargestHole.Num() * 0.75f)] / float(AvailableMemorySize)
2105     Записывает в DefragmentationRatios[4] значение LargestHole[FMath::TruncToInt(LargestHole.Num() - 1)] / float(AvailableMemorySize)
2106     Объявляет — float Durations[5];
2107     Записывает в Durations[0] значение Timers[FMath::TruncToInt(Timers.Num() * 0.00f)] - StartTime
2108     Записывает в Durations[1] значение Timers[FMath::TruncToInt(Timers.Num() * 0.25f)] - StartTime
2109     Записывает в Durations[2] значение Timers[FMath::TruncToInt(Timers.Num() * 0.50f)] - StartTime
2110     Записывает в Durations[3] значение Timers[FMath::TruncToInt(Timers.Num() * 0.75f)] - StartTime
2111     Записывает в Durations[4] значение Timers[FMath::TruncToInt(Timers.Num() - 1)] - StartTime
2114     Цикл — for (int32 ChunkIndex = 0; ChunkIndex < TempLockedChunks.Num(); ++ChunkIndex)
2116       Объявляет — FMemoryChunk* TempChunk = TempLockedChunks[ChunkIndex];
2117       Операция — TempChunk->LockCount--
2120     Объявляет — FMemoryChunk* Chunk = FirstChunk;
2121     Цикл с условием — while (Chunk)
2123       Если (!Chunk->bIsAvailable && !Chunk->IsLocked())
2125         Вызывает FreeChunk(Chunk, false)
2127       Записывает в Chunk значение Chunk->NextChunk
2130     Цикл — for (int32 ChunkIndex = 0; ChunkIndex < OriginalChunks.Num(); ++ChunkIndex)
2132       Объявляет — FMemoryChunk* OriginalChunkUnlock = OriginalChunks[ChunkIndex];
2133       Операция — OriginalChunkUnlock->LockCount--
2136     Вызывает UE_LOGF(LogRHI, Warning, "Defrag benchmark: %.1f ms, %d ticks, additional %.1f ms/tick, %.1f MB relocated, defragmentation: %.1f%% (%.1f ms), %.1f%% (%.1f ms), %.1f%% (%.1f ms), %.1f%% (%.1f ms), %.1f%% (%.1f ms)", Duration*1000.0, NumTicks, Duration2*1000.0, NumBytesRelocated / 1024.0f / 1024.0f, DefragmentationRatios[0] * 100.0f, Durations[0] * 1000.0, DefragmentationRatios[1] * 100.0f, Durations[1] * 1000.0, DefragmentationRatios[2] * 100.0f, Durations[2] * 1000.0, DefragmentationRatios[3] * 100.0f, Durations[3] * 1000.0, DefragmentationRatios[4] * 100.0f, Durations[4] * 1000.0)
2152     Вызывает GLog->Flush()
2153     Вызывает check(OriginalAllocatedMemorySize == AllocatedMemorySize && OriginalAvailableMemorySize == AvailableMemorySize)
```

<a id="sym-1513368"></a>

## CSV_DEFINE_CATEGORY

Source/Runtime/RHI/Private/GPUProfiler.cpp, строка 123 · prototype

```
CSV_DEFINE_CATEGORY(RHI,true)
```

[Одноимённые определения макроса](macros.md#macro-200)

<a id="sym-1513369"></a>

## CSV_DEFINE_CATEGORY

Source/Runtime/RHI/Private/GPUProfiler.cpp, строка 126 · prototype

```
CSV_DEFINE_CATEGORY(DrawCall,false)
```

[Одноимённые определения макроса](macros.md#macro-200)

<a id="sym-1513370"></a>

## CSV_DEFINE_CATEGORY

Source/Runtime/RHI/Private/GPUProfiler.cpp, строка 128 · prototype

```
CSV_DEFINE_CATEGORY(DrawCall,true)
```

[Одноимённые определения макроса](macros.md#macro-200)

<a id="sym-1513371"></a>

## UE::RHI::GPUProfiler::FEvent::FFrameBoundary::FFrameBoundary

Source/Runtime/RHI/Private/GPUProfiler.cpp, строка 133 · function

```
UE::RHI::GPUProfiler::FEvent::FFrameBoundary::FFrameBoundary(ERHIPipeline Pipeline,FRHIEndFrameArgs const & Args,uint64 CPUTimestamp)
```

Границы Ctags · строки 133–144

```
144 Пустое тело функции.
```

<a id="sym-1513372"></a>

## UE::RHI::GPUProfiler::FEventStream::Peek

Source/Runtime/RHI/Private/GPUProfiler.cpp, строка 148 · function

```
FEvent const * UE::RHI::GPUProfiler::FEventStream::Peek() const
```

AST · строки 148–156

```
150 Если (!First)
152   Возвращает nullptr
155 Возвращает First->GetElement(First->Header.Iter)
```

<a id="sym-1513373"></a>

## UE::RHI::GPUProfiler::FEventStream::Pop

Source/Runtime/RHI/Private/GPUProfiler.cpp, строка 158 · function

```
void UE::RHI::GPUProfiler::FEventStream::Pop()
```

AST · строки 158–180

```
160 Операция — ++First->Header.Iter
162 Если (First->Header.Iter == First->Header.Num)
164   Объявляет — FChunk* Next = First->Header.Next;
165   Если (!Next)
167     Вызывает check(First == Current)
168     Записывает в Current значение nullptr
171   Операция — delete First
172   Записывает в First значение Next
174   Вызывает check(!First || (First->Header.Iter == 0 && First->Header.Num > 0))
176 Иначе
178   Вызывает check(First->Header.Iter < First->Header.Num)
```

<a id="sym-1513374"></a>

## UE::RHI::GPUProfiler::TUnicodeHorizontalBar::TUnicodeHorizontalBar

Source/Runtime/RHI/Private/GPUProfiler.cpp, строка 189 · function

```
UE::RHI::GPUProfiler::TUnicodeHorizontalBar::TUnicodeHorizontalBar(double Value)
```

AST · строки 189–223

```
191 Объявляет — TCHAR* Output = Text;
192 Объявляет — int32 Solid, Partial, Blank;
194 Объявляет — double Integer;
195 Объявляет — double Remainder = FMath::Modf(FMath::Clamp(Value, 0.0, 1.0) * Width, &Integer);
197 Записывает в Solid значение (int32)Integer
198 Записывает в Partial значение (int32)FMath::Floor(Remainder * 8)
199 Записывает в Blank значение (Width - Solid - (Partial > 0 ? 1 : 0))
203 Цикл — for (int32 Index = 0; Index < Solid; ++Index)
205   Записывает в *Output++ значение TEXT('█')
209 Если (Partial > 0)
211   Объявляет — static constexpr TCHAR const Data[] = TEXT("▏▎▍▌▋▊▉");
212   Записывает в *Output++ значение Data[Partial - 1]
216 Цикл — for (int32 Index = 0; Index < Blank; ++Index)
218   Записывает в *Output++ значение TEXT(' ')
221 Записывает в *Output++ значение 0
222 Вызывает check(uintptr_t(Output) == (uintptr_t(Text) + sizeof(Text)))
```

<a id="sym-1513375"></a>

## UE::RHI::GPUProfiler::FNode::FStats::GetBusyMilliseconds

Source/Runtime/RHI/Private/GPUProfiler.cpp, строка 246 · function

```
double UE::RHI::GPUProfiler::FNode::FStats::GetBusyMilliseconds() const
```

Возвращает результат FPlatformTime::ToMilliseconds64 с аргументами BusyCycles. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 246–249

```
248 Возвращает FPlatformTime::ToMilliseconds64(BusyCycles)
```

<a id="sym-1513376"></a>

## UE::RHI::GPUProfiler::FNode::FStats::GetWaitMilliseconds

Source/Runtime/RHI/Private/GPUProfiler.cpp, строка 251 · function

```
double UE::RHI::GPUProfiler::FNode::FStats::GetWaitMilliseconds() const
```

Возвращает результат FPlatformTime::ToMilliseconds64 с аргументами WaitCycles. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 251–254

```
253 Возвращает FPlatformTime::ToMilliseconds64(WaitCycles)
```

<a id="sym-1513377"></a>

## UE::RHI::GPUProfiler::FNode::FStats::HasWork

Source/Runtime/RHI/Private/GPUProfiler.cpp, строка 256 · function

```
bool UE::RHI::GPUProfiler::FNode::FStats::HasWork() const
```

AST · строки 256–259

```
258 Возвращает NumDraws > 0 || NumDispatches > 0
```

<a id="sym-1513378"></a>

## UE::RHI::GPUProfiler::FNode::FStats::operator +=

Source/Runtime/RHI/Private/GPUProfiler.cpp, строка 261 · function

```
FStats & UE::RHI::GPUProfiler::FNode::FStats::operator +=(FStats const & Stats)
```

Границы Ctags · строки 261–271

```
263 Обновляет NumDraws операцией += с Stats.NumDraws
264 Обновляет NumDispatches операцией += с Stats.NumDispatches
265 Обновляет NumPrimitives операцией += с Stats.NumPrimitives
266 Обновляет NumVertices операцией += с Stats.NumVertices
267 Обновляет BusyCycles операцией += с Stats.BusyCycles
268 Обновляет IdleCycles операцией += с Stats.IdleCycles
269 Обновляет WaitCycles операцией += с Stats.WaitCycles
270 Возвращает *this
```

<a id="sym-1513379"></a>

## UE::RHI::GPUProfiler::FNode::FStats::operator +=

Source/Runtime/RHI/Private/GPUProfiler.cpp, строка 273 · function

```
FStats & UE::RHI::GPUProfiler::FNode::FStats::operator +=(FEvent::FStats const & Stats)
```

Границы Ctags · строки 273–281

```
275 Обновляет NumDraws операцией += с Stats.NumDraws
276 Обновляет NumDispatches операцией += с Stats.NumDispatches
277 Обновляет NumPrimitives операцией += с Stats.NumPrimitives
278 Обновляет NumVertices операцией += с Stats.NumVertices
280 Возвращает *this
```

<a id="sym-1513380"></a>

## UE::RHI::GPUProfiler::FNode::FStats::Accumulate

Source/Runtime/RHI/Private/GPUProfiler.cpp, строка 283 · function

```
void UE::RHI::GPUProfiler::FNode::FStats::Accumulate(uint64 Busy,uint64 Wait,uint64 Idle)
```

AST · строки 283–288

```
285 Обновляет BusyCycles операцией += с Busy
286 Обновляет IdleCycles операцией += с Idle
287 Обновляет WaitCycles операцией += с Wait
```

<a id="sym-1513381"></a>

## UE::RHI::GPUProfiler::FNode::FNode

Source/Runtime/RHI/Private/GPUProfiler.cpp, строка 297 · function

```
UE::RHI::GPUProfiler::FNode::FNode(FString && Name)
```

AST · строки 297–299

```
298 Инициализирует — : Name(MoveTemp(Name))
299 Пустое тело функции.
```

<a id="sym-1513382"></a>

## UE::RHI::GPUProfiler::FTable::FTable

Source/Runtime/RHI/Private/GPUProfiler.cpp, строка 310 · function

```
UE::RHI::GPUProfiler::FTable::FTable()
```

AST · строки 310–316

```
311 Инициализирует — : bUnicodeOutput (GCVarProfileGPU_UnicodeOutput .GetValueOnAnyThread()) , bShowStats (GCVarProfileGPU_ShowStats .GetValueOnAnyThread()) , bShowPercent (GCVarProfileGPU_ShowPercentColumn.GetValueOnAnyThread()) , bShowInclusive (GCVarProfileGPU_ShowInclusive .GetValueOnAnyThread()) , bShowExclusive (GCVarProfileGPU_ShowExclusive .GetValueOnAnyThread())
316 Пустое тело функции.
```

<a id="sym-1513383"></a>

## UE::RHI::GPUProfiler::FTable::GetColumnMinimumWidth

Source/Runtime/RHI/Private/GPUProfiler.cpp, строка 339 · function

```
uint32 UE::RHI::GPUProfiler::FTable::GetColumnMinimumWidth(EColumn Column) const
```

AST · строки 339–348

```
341 Выбор ветви — switch (Column)
343   Ветка EColumn::Events
344     Возвращает 6
347 Возвращает 0
```

<a id="sym-1513384"></a>

## UE::RHI::GPUProfiler::FTable::GetColumnHeader

Source/Runtime/RHI/Private/GPUProfiler.cpp, строка 350 · function

```
TCHAR const * UE::RHI::GPUProfiler::FTable::GetColumnHeader(EColumn Column) const
```

AST · строки 350–380

```
352 Выбор ветви — switch (Column)
354   Ветка EColumn::Exclusive_NumDraws
355   Ветка EColumn::Inclusive_NumDraws
356     Возвращает TEXT("Draws")
358   Ветка EColumn::Exclusive_NumDispatches
359   Ветка EColumn::Inclusive_NumDispatches
360     Возвращает TEXT("Dsptch")
362   Ветка EColumn::Exclusive_NumPrimitives
363   Ветка EColumn::Inclusive_NumPrimitives
364     Возвращает TEXT("Prim")
366   Ветка EColumn::Exclusive_NumVertices
367   Ветка EColumn::Inclusive_NumVertices
368     Возвращает TEXT("Vert")
370   Ветка EColumn::Exclusive_Percent
371   Ветка EColumn::Inclusive_Percent
372     Возвращает TEXT("Percent")
374   Ветка EColumn::Exclusive_Time
375   Ветка EColumn::Inclusive_Time
376     Возвращает TEXT("Time")
379 Возвращает TEXT("")
```

<a id="sym-1513385"></a>

## UE::RHI::GPUProfiler::FTable::GetColumnGroup

Source/Runtime/RHI/Private/GPUProfiler.cpp, строка 382 · function

```
uint32 UE::RHI::GPUProfiler::FTable::GetColumnGroup(EColumn Column) const
```

AST · строки 382–406

```
384 Выбор ветви — switch (Column)
386   Ветка EColumn::Exclusive_NumDraws
387   Ветка EColumn::Exclusive_NumDispatches
388   Ветка EColumn::Exclusive_NumPrimitives
389   Ветка EColumn::Exclusive_NumVertices
390   Ветка EColumn::Exclusive_Percent
391   Ветка EColumn::Exclusive_Time
392     Возвращает 0
394   Ветка EColumn::Inclusive_NumDraws
395   Ветка EColumn::Inclusive_NumDispatches
396   Ветка EColumn::Inclusive_NumPrimitives
397   Ветка EColumn::Inclusive_NumVertices
398   Ветка EColumn::Inclusive_Percent
399   Ветка EColumn::Inclusive_Time
400     Возвращает 1
402   Ветка default
403   Ветка EColumn::Events
404     Возвращает 2
```

<a id="sym-1513386"></a>

## UE::RHI::GPUProfiler::FTable::GetGroupName

Source/Runtime/RHI/Private/GPUProfiler.cpp, строка 408 · function

```
TCHAR const * UE::RHI::GPUProfiler::FTable::GetGroupName(uint32 GroupIndex) const
```

AST · строки 408–417

```
410 Выбор ветви — switch (GroupIndex)
412   Ветка 0
412     Возвращает TEXT("Exclusive")
413   Ветка 1
413     Возвращает TEXT("Inclusive")
414   Ветка 2
414     Возвращает TEXT("Events")
416 Возвращает TEXT("")
```

<a id="sym-1513387"></a>

## UE::RHI::GPUProfiler::FTable::Col

Source/Runtime/RHI/Private/GPUProfiler.cpp, строка 423 · function

```
FString & UE::RHI::GPUProfiler::FTable::Col(EColumn Column)
```

Границы Ctags · строки 423–426

```
425 Возвращает Columns[uint32(Column)].Emplace_GetRef()
```

<a id="sym-1513388"></a>

## UE::RHI::GPUProfiler::FTable::HasRows

Source/Runtime/RHI/Private/GPUProfiler.cpp, строка 428 · function

```
bool UE::RHI::GPUProfiler::FTable::HasRows() const
```

Результат определяет оператор > для левого операнда NumRows и правого операнда 0.

AST · строки 428–431

```
430 Возвращает NumRows > 0
```

<a id="sym-1513389"></a>

## UE::RHI::GPUProfiler::FTable::AddRow

Source/Runtime/RHI/Private/GPUProfiler.cpp, строка 433 · function

```
void UE::RHI::GPUProfiler::FTable::AddRow(FNode * Root,FNode::FStats const & Inclusive,FNode::FStats const & Exclusive,FString const & Name,uint32 Level)
```

AST · строки 433–487

```
435 Объявляет — double ExclusivePercent = double(Exclusive.BusyCycles) / Root->Inclusive.BusyCycles;
436 Объявляет — double InclusivePercent = double(Inclusive.BusyCycles) / Root->Inclusive.BusyCycles;
438 Объявляет — static constexpr uint32 BarWidth = 8;
439 Объявляет — TUnicodeHorizontalBar<BarWidth> ExclusiveBar = ExclusivePercent;
440 Объявляет — TUnicodeHorizontalBar<BarWidth> InclusiveBar = InclusivePercent;
442 Объявляет — static constexpr TCHAR const BarSeparator[] = TEXT(" ┊ ");
444 Если (bShowExclusive)
446   Если (bShowStats)
448     Записывает в Col(EColumn::Exclusive_NumDraws ) значение FString::Printf(TEXT("%d"), Exclusive.NumDraws)
449     Записывает в Col(EColumn::Exclusive_NumDispatches) значение FString::Printf(TEXT("%d"), Exclusive.NumDispatches)
450     Записывает в Col(EColumn::Exclusive_NumPrimitives) значение FString::Printf(TEXT("%d"), Exclusive.NumPrimitives)
451     Записывает в Col(EColumn::Exclusive_NumVertices ) значение FString::Printf(TEXT("%d"), Exclusive.NumVertices)
454   Если (bShowPercent)
456     Записывает в Col(EColumn::Exclusive_Percent) значение FString::Printf(TEXT("%.1f%%%s%s"), ExclusivePercent * 100.0, bUnicodeOutput ? BarSeparator : TEXT(""), bUnicodeOutput ? ExclusiveBar.Text : TEXT(""))
459   Записывает в Col(EColumn::Exclusive_Time) значение FString::Printf(TEXT("%.3f ms"), FPlatformTime::ToMilliseconds64(Exclusive.BusyCycles))
462 Если (bShowInclusive)
464   Если (bShowStats)
466     Записывает в Col(EColumn::Inclusive_NumDraws ) значение FString::Printf(TEXT("%d"), Inclusive.NumDraws)
467     Записывает в Col(EColumn::Inclusive_NumDispatches) значение FString::Printf(TEXT("%d"), Inclusive.NumDispatches)
468     Записывает в Col(EColumn::Inclusive_NumPrimitives) значение FString::Printf(TEXT("%d"), Inclusive.NumPrimitives)
469     Записывает в Col(EColumn::Inclusive_NumVertices ) значение FString::Printf(TEXT("%d"), Inclusive.NumVertices)
472   Если (bShowPercent)
474     Записывает в Col(EColumn::Inclusive_Percent) значение FString::Printf(TEXT("%.1f%%%s%s"), InclusivePercent * 100.0, bUnicodeOutput ? BarSeparator : TEXT(""), bUnicodeOutput ? InclusiveBar.Text : TEXT(""))
477   Записывает в Col(EColumn::Inclusive_Time) значение FString::Printf(TEXT("%.3f ms"), FPlatformTime::ToMilliseconds64(Inclusive.BusyCycles))
480 Объявляет — static constexpr uint32 SpacesPerIndent = 3;
481 Записывает в Col(EColumn::Events) значение FString::Printf(TEXT("%*s"), Name.Len() + (Level * SpacesPerIndent), *Name)
484 Вызывает RowBreaks.Add(Level == 0)
486 Операция — NumRows++
```

<a id="sym-1513390"></a>

## UE::RHI::GPUProfiler::FTable::ToString

Source/Runtime/RHI/Private/GPUProfiler.cpp, строка 512 · function

```
FString UE::RHI::GPUProfiler::FTable::ToString() const
```

AST с фрагментами · строки 512–552

```
514 Если (bUnicodeOutput)
516   Объявляет — static constexpr FFormat Unicode = { .LineMajor = TEXT("━"), .LineMinor = TEXT("─"), .Indent = TEXT("    "), // Left GrpSep LastGrp Right CellSep .TopRow { TEXT("┏"), TEXT("┳"), TEXT("┳"), TEXT("┓"), TEXT(" ") }, .GroupNameRow { TEXT("┃"), TEXT("┃"), TEXT("┃"), TEXT("┃"), TEXT(" ") }, .GroupBorderRow{ TEXT("┠"), TEXT("╂"), TEXT("┨"), TEXT("┃"), TEXT("┬") }, .ValueRow { TEXT("┃"), TEXT("┃"), TEXT("┃"), TEXT("┃"), TEXT("│") }, .DividorRow { TEXT("┠"), TEXT("╂"), TEXT("╂"), TEXT("┨"), TEXT("┼") }, .BottomRow { TEXT("┗"), TEXT("┻"), TEXT("┻"), TEXT("┛"), TEXT("┷") }, };
531   Возвращает ToStringInner(Unicode)
533 Иначе
535   Объявляет — static constexpr FFormat Ascii = { .LineMajor = TEXT("-"), .LineMinor = TEXT("-"), .Indent = TEXT("    "), // Left GrpSep LastGrp Right CellSep .TopRow { TEXT("+"), TEXT("+"), TEXT("+"), TEXT("+"), TEXT(" ") }, .GroupNameRow { TEXT("|"), TEXT("|"), TEXT("|"), TEXT("|"), TEXT(" ") }, .GroupBorderRow{ TEXT("+"), TEXT("+"), TEXT("+"), TEXT("|"), TEXT("+") }, .ValueRow { TEXT("|"), TEXT("|"), TEXT("|"), TEXT("|"), TEXT("|") }, .DividorRow { TEXT("+"), TEXT("+"), TEXT("+"), TEXT("+"), TEXT("+") }, .BottomRow { TEXT("+"), TEXT("+"), TEXT("+"), TEXT("+"), TEXT("+") }, };
550   Возвращает ToStringInner(Ascii)
```

<a id="sym-1513391"></a>

## UE::RHI::GPUProfiler::FTable::ToStringInner

Source/Runtime/RHI/Private/GPUProfiler.cpp, строка 554 · function

```
FString UE::RHI::GPUProfiler::FTable::ToStringInner(FFormat const & Format) const
```

AST · строки 554–792

```
556 Операция — struct FGroup { uint32 Index, Width; }
557 Операция — struct FColumn { uint32 Index, Width; }
559 Объявляет — static constexpr uint32 NumGroups = 3;
560 Объявляет — static constexpr uint32 CellPadding = 1;
563 Объявляет — TStaticArray<int32, uint32(EColumn::Num)> ColumnWidths{ InPlace, 0 };
564 Цикл — for (uint32 ColumnIndex = 0; ColumnIndex < uint32(EColumn::Num); ++ColumnIndex)
566   Если (Columns[ColumnIndex].Num() == 0)
567     Переходит к следующей итерации — continue;
569   Вызывает check(Columns[ColumnIndex].Num() == NumRows)
571   Объявляет — int32& Width = ColumnWidths[ColumnIndex];
574   Записывает в Width значение GetColumnMinimumWidth(EColumn(ColumnIndex))
575   Записывает в Width значение FMath::Max(Width, FCString::Strlen(GetColumnHeader(EColumn(ColumnIndex))))
577   Перебор — for (FString const& Cell : Columns[ColumnIndex])
579     Записывает в Width значение FMath::Max(Width, Cell.Len())
583 Объявляет — FString Result;
585 Объявляет — auto EmitGroupRow = [&](FChars const& Chars, TUniqueFunction<void(FGroup)> GroupCallback) { uint32 const CellSeparatorLength = FCString::Strlen(Chars.CellSeparator); Result += Format.Indent; Result += Chars.Left; uint32 GroupWidth = 0; uint32 GroupIndex = 0; for (uint32 ColumnIndex = 0; ColumnIndex < uint32(EColumn::Num); ++ColumnIndex) { if (Columns[ColumnIndex].Num() == 0) continue; GroupWidth += ColumnWidths[ColumnIndex] + CellPadding * 2; GroupIndex = GetColumnGroup(EColumn(ColumnIndex)); if (GroupIndex != GetColumnGroup(EColumn(ColumnIndex + 1))) { // Group Change GroupCallback({ GroupIndex, GroupWidth }); // Add the group separator character Result += GroupIndex < NumGroups - 2 ? Chars.GroupSeparator : Chars.LastGroupSeparator; GroupWidth = 0; } else if (ColumnIndex < uint32(EColumn::Num) - 1) { // Same group. Count the (missing) cell division GroupWidth += CellSeparatorLength; } } // Emit final group GroupCallback({ GroupIndex, GroupWidth }); // Close the row Result += Chars.Right; Result += TEXT("\n"); };
630 Объявляет — auto EmitValueRow = [&](bool bGroupBorderRow, FChars const& Chars, TUniqueFunction<void(FColumn)> CellCallback) { Result += Format.Indent; uint32 FirstColumnIndex = 0; if (bGroupBorderRow) { // Find first visible column while (FirstColumnIndex < uint32(EColumn::Num) && Columns[FirstColumnIndex].Num() == 0) { ++FirstColumnIndex; } Result += FirstColumnIndex < uint32(EColumn::Events) ? Chars.Left : Chars.Right; } else { Result += Chars.Left; } for (uint32 ColumnIndex = FirstColumnIndex; ColumnIndex < uint32(EColumn::Num); ++ColumnIndex) { if (Columns[ColumnIndex].Num() == 0) continue; CellCallback({ ColumnIndex, ColumnWidths[ColumnIndex] + (CellPadding * 2) }); if (ColumnIndex < uint32(EColumn::Num) - 1) { // Find next visible column uint32 NextColumnIndex = ColumnIndex + 1; while (NextColumnIndex < uint32(EColumn::Num) && Columns[NextColumnIndex].Num() == 0) { ++NextColumnIndex; } uint32 CurrentGroupIndex = GetColumnGroup(EColumn(ColumnIndex)); uint32 NextGroupIndex = GetColumnGroup(EColumn(NextColumnIndex)); if (CurrentGroupIndex != NextGroupIndex) { // Group change, add the group separator Result += NextGroupIndex < NumGroups - 1 ? Chars.GroupSeparator : Chars.LastGroupSeparator; } else { // Same group, add the cell separator Result += Chars.CellSeparator; } } } // Close the row Result += Chars.Right; Result += TEXT("\n"); };
692 Объявляет — auto AlignCenter = [&](TCHAR const* Str, uint32 Width) { int32 PaddingLeft = FMath::Max(0, int32(Width) - FCString::Strlen(Str)); int32 PaddingRight = (PaddingLeft / 2) + (PaddingLeft & 1); PaddingLeft /= 2; Result += FString::Printf(TEXT("%*s%s%*s"), PaddingLeft, TEXT(""), Str, PaddingRight, TEXT("")); };
702 Вызывает EmitGroupRow(Format.TopRow, [&](FGroup Group) { while (Group.Width--) { Result += Format.LineMajor; } })
711 Вызывает EmitGroupRow(Format.GroupNameRow, [&](FGroup Group) { TCHAR const* Str = Group.Index != GetColumnGroup(EColumn::Events) ? GetGroupName(Group.Index) : TEXT(""); AlignCenter(Str, Group.Width); })
721 Вызывает EmitValueRow(true, Format.GroupBorderRow, [&](FColumn Column) { if (Column.Index == uint32(EColumn::Events)) { AlignCenter(GetGroupName(GetColumnGroup(EColumn::Events)), Column.Width); } else { while (Column.Width--) { Result += Format.LineMinor; } } })
737 Вызывает EmitValueRow(false, Format.ValueRow, [&](FColumn Column) { AlignCenter(GetColumnHeader(EColumn(Column.Index)), Column.Width); })
743 Вызывает EmitValueRow(false, Format.DividorRow, [&](FColumn Column) { while (Column.Width--) { Result += Format.LineMinor; } })
752 Цикл — for (uint32 RowIndex = 0; RowIndex < NumRows; ++RowIndex)
754   Если (RowIndex > 0 && RowBreaks[RowIndex])
757     Вызывает EmitValueRow(false, Format.DividorRow, [&](FColumn Column) { while (Column.Width--) { Result += Format.LineMinor; } })
766   Вызывает EmitValueRow(false, Format.ValueRow, [&](FColumn Column) { int32 Width = Column.Width - (CellPadding * 2); if (EColumn(Column.Index) == EColumn::Events) { Width = -Width; // Align left } FString const& Cell = Columns[Column.Index][RowIndex]; Result += FString::Printf(TEXT("%*s%*s%*s") , CellPadding, TEXT("") , Width, *Cell , CellPadding, TEXT("")); })
783 Вызывает EmitValueRow(false, Format.BottomRow, [&](FColumn Column) { while (Column.Width--) { Result += Format.LineMajor; } })
791 Возвращает Result
```

<a id="sym-1513392"></a>

## UE::RHI::GPUProfiler::FTable::ToStringInner::__anonb64fbb340102

Source/Runtime/RHI/Private/GPUProfiler.cpp, строка 586 · function

```
UE::RHI::GPUProfiler::FTable::ToStringInner::__anonb64fbb340102(FChars const& Chars, TUniqueFunction<void(FGroup)> GroupCallback)
```

Лямбда AST · строки 586–628

```
585 Захват лямбды — [&]
587 Объявляет — uint32 const CellSeparatorLength = FCString::Strlen(Chars.CellSeparator);
589 Обновляет Result операцией += с Format.Indent
590 Обновляет Result операцией += с Chars.Left
592 Объявляет — uint32 GroupWidth = 0;
593 Объявляет — uint32 GroupIndex = 0;
595 Цикл — for (uint32 ColumnIndex = 0; ColumnIndex < uint32(EColumn::Num); ++ColumnIndex)
597   Если (Columns[ColumnIndex].Num() == 0)
598     Переходит к следующей итерации — continue;
600   Обновляет GroupWidth операцией += с ColumnWidths[ColumnIndex] + CellPadding * 2
601   Записывает в GroupIndex значение GetColumnGroup(EColumn(ColumnIndex))
603   Если (GroupIndex != GetColumnGroup(EColumn(ColumnIndex + 1)))
606     Вызывает GroupCallback({ GroupIndex, GroupWidth })
609     Обновляет Result операцией += с GroupIndex < NumGroups - 2 ? Chars.GroupSeparator : Chars.LastGroupSeparator
613     Записывает в GroupWidth значение 0
615   Иначе
615     Если (ColumnIndex < uint32(EColumn::Num) - 1)
618       Обновляет GroupWidth операцией += с CellSeparatorLength
623 Вызывает GroupCallback({ GroupIndex, GroupWidth })
626 Обновляет Result операцией += с Chars.Right
627 Обновляет Result операцией += с TEXT("\n")
```

<a id="sym-1513393"></a>

## UE::RHI::GPUProfiler::FTable::ToStringInner::__anonb64fbb340202

Source/Runtime/RHI/Private/GPUProfiler.cpp, строка 631 · function

```
UE::RHI::GPUProfiler::FTable::ToStringInner::__anonb64fbb340202(bool bGroupBorderRow, FChars const& Chars, TUniqueFunction<void(FColumn)> CellCallback)
```

Лямбда AST · строки 631–690

```
630 Захват лямбды — [&]
632 Обновляет Result операцией += с Format.Indent
634 Объявляет — uint32 FirstColumnIndex = 0;
636 Если (bGroupBorderRow)
639   Цикл с условием — while (FirstColumnIndex < uint32(EColumn::Num) && Columns[FirstColumnIndex].Num() == 0)
641     Операция — ++FirstColumnIndex
644   Обновляет Result операцией += с FirstColumnIndex < uint32(EColumn::Events) ? Chars.Left : Chars.Right
648 Иначе
650   Обновляет Result операцией += с Chars.Left
653 Цикл — for (uint32 ColumnIndex = FirstColumnIndex; ColumnIndex < uint32(EColumn::Num); ++ColumnIndex)
655   Если (Columns[ColumnIndex].Num() == 0)
656     Переходит к следующей итерации — continue;
658   Вызывает CellCallback({ ColumnIndex, ColumnWidths[ColumnIndex] + (CellPadding * 2) })
660   Если (ColumnIndex < uint32(EColumn::Num) - 1)
663     Объявляет — uint32 NextColumnIndex = ColumnIndex + 1;
664     Цикл с условием — while (NextColumnIndex < uint32(EColumn::Num) && Columns[NextColumnIndex].Num() == 0)
666       Операция — ++NextColumnIndex
669     Объявляет — uint32 CurrentGroupIndex = GetColumnGroup(EColumn(ColumnIndex));
670     Объявляет — uint32 NextGroupIndex = GetColumnGroup(EColumn(NextColumnIndex));
672     Если (CurrentGroupIndex != NextGroupIndex)
675       Обновляет Result операцией += с NextGroupIndex < NumGroups - 1 ? Chars.GroupSeparator : Chars.LastGroupSeparator
679     Иначе
682       Обновляет Result операцией += с Chars.CellSeparator
688 Обновляет Result операцией += с Chars.Right
689 Обновляет Result операцией += с TEXT("\n")
```

<a id="sym-1513394"></a>

## UE::RHI::GPUProfiler::FTable::ToStringInner::__anonb64fbb340302

Source/Runtime/RHI/Private/GPUProfiler.cpp, строка 693 · function

```
UE::RHI::GPUProfiler::FTable::ToStringInner::__anonb64fbb340302(TCHAR const* Str, uint32 Width)
```

Лямбда AST · строки 693–699

```
692 Захват лямбды — [&]
694 Объявляет — int32 PaddingLeft = FMath::Max(0, int32(Width) - FCString::Strlen(Str));
695 Объявляет — int32 PaddingRight = (PaddingLeft / 2) + (PaddingLeft & 1);
696 Обновляет PaddingLeft операцией /= с 2
698 Обновляет Result операцией += с FString::Printf(TEXT("%*s%s%*s"), PaddingLeft, TEXT(""), Str, PaddingRight, TEXT(""))
```

<a id="sym-1513395"></a>

## UE::RHI::GPUProfiler::FTable::ToStringInner::__anonb64fbb340402

Source/Runtime/RHI/Private/GPUProfiler.cpp, строка 703 · function

```
UE::RHI::GPUProfiler::FTable::ToStringInner::__anonb64fbb340402(FGroup Group)
```

Лямбда AST · строки 703–708

```
702 Захват лямбды — [&]
704 Цикл с условием — while (Group.Width--)
706   Обновляет Result операцией += с Format.LineMajor
```

<a id="sym-1513396"></a>

## UE::RHI::GPUProfiler::FTable::ToStringInner::__anonb64fbb340502

Source/Runtime/RHI/Private/GPUProfiler.cpp, строка 712 · function

```
UE::RHI::GPUProfiler::FTable::ToStringInner::__anonb64fbb340502(FGroup Group)
```

Лямбда AST · строки 712–718

```
711 Захват лямбды — [&]
713 Объявляет — TCHAR const* Str = Group.Index != GetColumnGroup(EColumn::Events) ? GetGroupName(Group.Index) : TEXT("");
717 Вызывает AlignCenter(Str, Group.Width)
```

<a id="sym-1513397"></a>

## UE::RHI::GPUProfiler::FTable::ToStringInner::__anonb64fbb340602

Source/Runtime/RHI/Private/GPUProfiler.cpp, строка 722 · function

```
UE::RHI::GPUProfiler::FTable::ToStringInner::__anonb64fbb340602(FColumn Column)
```

Лямбда AST · строки 722–734

```
721 Захват лямбды — [&]
723 Если (Column.Index == uint32(EColumn::Events))
725   Вызывает AlignCenter(GetGroupName(GetColumnGroup(EColumn::Events)), Column.Width)
727 Иначе
729   Цикл с условием — while (Column.Width--)
731     Обновляет Result операцией += с Format.LineMinor
```

<a id="sym-1513398"></a>

## UE::RHI::GPUProfiler::FTable::ToStringInner::__anonb64fbb340702

Source/Runtime/RHI/Private/GPUProfiler.cpp, строка 738 · function

```
UE::RHI::GPUProfiler::FTable::ToStringInner::__anonb64fbb340702(FColumn Column)
```

Лямбда AST · строки 738–740

```
737 Захват лямбды — [&]
739 Вызывает AlignCenter(GetColumnHeader(EColumn(Column.Index)), Column.Width)
```

<a id="sym-1513399"></a>

## UE::RHI::GPUProfiler::FTable::ToStringInner::__anonb64fbb340802

Source/Runtime/RHI/Private/GPUProfiler.cpp, строка 744 · function

```
UE::RHI::GPUProfiler::FTable::ToStringInner::__anonb64fbb340802(FColumn Column)
```

Лямбда AST · строки 744–749

```
743 Захват лямбды — [&]
745 Цикл с условием — while (Column.Width--)
747   Обновляет Result операцией += с Format.LineMinor
```

<a id="sym-1513400"></a>

## UE::RHI::GPUProfiler::FTable::ToStringInner::__anonb64fbb340902

Source/Runtime/RHI/Private/GPUProfiler.cpp, строка 758 · function

```
UE::RHI::GPUProfiler::FTable::ToStringInner::__anonb64fbb340902(FColumn Column)
```

Лямбда AST · строки 758–763

```
757 Захват лямбды — [&]
759 Цикл с условием — while (Column.Width--)
761   Обновляет Result операцией += с Format.LineMinor
```

<a id="sym-1513401"></a>

## UE::RHI::GPUProfiler::FTable::ToStringInner::__anonb64fbb340a02

Source/Runtime/RHI/Private/GPUProfiler.cpp, строка 767 · function

```
UE::RHI::GPUProfiler::FTable::ToStringInner::__anonb64fbb340a02(FColumn Column)
```

Лямбда AST · строки 767–779

```
766 Захват лямбды — [&]
768 Объявляет — int32 Width = Column.Width - (CellPadding * 2);
769 Если (EColumn(Column.Index) == EColumn::Events)
771   Записывает в Width значение -Width
774 Объявляет — FString const& Cell = Columns[Column.Index][RowIndex];
775 Обновляет Result операцией += с FString::Printf(TEXT("%*s%*s%*s") , CellPadding, TEXT("") , Width, *Cell , CellPadding, TEXT(""))
```

<a id="sym-1513402"></a>

## UE::RHI::GPUProfiler::FTable::ToStringInner::__anonb64fbb340b02

Source/Runtime/RHI/Private/GPUProfiler.cpp, строка 784 · function

```
UE::RHI::GPUProfiler::FTable::ToStringInner::__anonb64fbb340b02(FColumn Column)
```

Лямбда AST · строки 784–789

```
783 Захват лямбды — [&]
785 Цикл с условием — while (Column.Width--)
787   Обновляет Result операцией += с Format.LineMajor
```

<a id="sym-1513403"></a>

## UE::RHI::GPUProfiler::FGPUStat::GetTypeString

Source/Runtime/RHI/Private/GPUProfiler.cpp, строка 804 · function

```
TCHAR const * UE::RHI::GPUProfiler::FGPUStat::GetTypeString(EType Type)
```

AST · строки 804–813

```
806 Выбор ветви — switch (Type)
808   Ветка default
808     Вызывает checkNoEntry()
808     Операция — [[fallthrough]];
809   Ветка EType::Busy
809     Возвращает TEXT("Busy")
810   Ветка EType::Wait
810     Возвращает TEXT("Wait")
811   Ветка EType::Idle
811     Возвращает TEXT("Idle")
```

<a id="sym-1513404"></a>

## UE::RHI::GPUProfiler::FGPUStat::GetIDString

Source/Runtime/RHI/Private/GPUProfiler.cpp, строка 815 · function

```
FString UE::RHI::GPUProfiler::FGPUStat::GetIDString(FQueue Queue,bool bFriendly)
```

AST · строки 815–833

```
817 Если (bFriendly)
819   Возвращает FString::Printf(TEXT("GPU %d %s Queue %d") , Queue.GPU , Queue.GetTypeString() , Queue.Index )
825 Иначе
827   Возвращает FString::Printf(TEXT("GPU%d_%s%d") , Queue.GPU , Queue.GetTypeString() , Queue.Index )
```

<a id="sym-1513405"></a>

## UE::RHI::GPUProfiler::FGPUStat::GetStatInstance

Source/Runtime/RHI/Private/GPUProfiler.cpp, строка 835 · function

```
FGPUStat::FStatInstance::FInner & UE::RHI::GPUProfiler::FGPUStat::GetStatInstance(FQueue Queue,EType Type)
```

Границы Ctags · строки 835–846

```
837 Объявляет — FStatInstance& Instance = Instances.FindOrAdd(Queue);
839 Выбор ветви — switch (Type)
841   Ветка default
841     Вызывает checkNoEntry()
841     Операция — [[fallthrough]];
842   Ветка EType::Busy
842     Возвращает Instance.Busy
843   Ветка EType::Wait
843     Возвращает Instance.Wait
844   Ветка EType::Idle
844     Возвращает Instance.Idle
```

<a id="sym-1513406"></a>

## UE::RHI::GPUProfiler::FGPUStat::FStatCategory::FStatCategory

Source/Runtime/RHI/Private/GPUProfiler.cpp, строка 850 · function

```
UE::RHI::GPUProfiler::FGPUStat::FStatCategory::FStatCategory(FQueue Queue)
```

Границы Ctags · строки 850–853

```
853 Пустое тело функции.
```

<a id="sym-1513407"></a>

## UE::RHI::GPUProfiler::FGPUStat::GetStatId

Source/Runtime/RHI/Private/GPUProfiler.cpp, строка 855 · function

```
TStatId UE::RHI::GPUProfiler::FGPUStat::GetStatId(FQueue Queue,EType Type)
```

AST · строки 855–886

```
857 Объявляет — FStatInstance::FInner& Instance = GetStatInstance(Queue, Type);
859 Если (!Instance.Stat)
861   Объявляет — TUniquePtr<FStatCategory>& Category = FStatCategory::Categories.FindOrAdd(Queue);
862   Если (!Category)
864     Записывает в Category значение MakeUnique<FStatCategory>(Queue)
868   Записывает в Instance.StatName значение FName(*FString::Printf(TEXT("STAT_%s_%s"), *GetIDString(Queue, false), DisplayName), int32(Type))
870   Записывает в Instance.Stat значение MakeUnique<FDynamicStat>( Instance.StatName, DisplayName, *Category->GroupName, FStatNameAndInfo::GpuStatCategory, *Category->GroupDesc, true, // IsDefaultEnabled true, // IsClearEveryFrame EStatDataType::ST_double, false, // IsCycleStat false, // SortByName FPlatformMemory::MCR_Invalid )
885 Возвращает Instance.Stat->GetStatId()
```

<a id="sym-1513408"></a>

## UE::RHI::GPUProfiler::FGPUProfiler::FTimestampStream::FState::FState

Source/Runtime/RHI/Private/GPUProfiler.cpp, строка 904 · function

```
UE::RHI::GPUProfiler::FGPUProfiler::FTimestampStream::FState::FState(FTimestampStream const & Stream)
```

AST · строки 904–906

```
905 Инициализирует — : Stream(Stream)
906 Пустое тело функции.
```

<a id="sym-1513409"></a>

## UE::RHI::GPUProfiler::FGPUProfiler::FTimestampStream::FState::GetCurrentTimestamp

Source/Runtime/RHI/Private/GPUProfiler.cpp, строка 908 · function

```
uint64 UE::RHI::GPUProfiler::FGPUProfiler::FTimestampStream::FState::GetCurrentTimestamp(uint64 Anchor) const
```

AST · строки 908–908

```
908 Возвращает Stream.Values[TimestampIndex] - Anchor
```

<a id="sym-1513410"></a>

## UE::RHI::GPUProfiler::FGPUProfiler::FTimestampStream::FState::GetPreviousTimestamp

Source/Runtime/RHI/Private/GPUProfiler.cpp, строка 909 · function

```
uint64 UE::RHI::GPUProfiler::FGPUProfiler::FTimestampStream::FState::GetPreviousTimestamp(uint64 Anchor) const
```

AST · строки 909–909

```
909 Возвращает Stream.Values[TimestampIndex - 1] - Anchor
```

<a id="sym-1513411"></a>

## UE::RHI::GPUProfiler::FGPUProfiler::FTimestampStream::FState::HasMoreTimestamps

Source/Runtime/RHI/Private/GPUProfiler.cpp, строка 911 · function

```
bool UE::RHI::GPUProfiler::FGPUProfiler::FTimestampStream::FState::HasMoreTimestamps() const
```

AST · строки 911–911

```
911 Возвращает TimestampIndex < Stream.Values.Num()
```

<a id="sym-1513412"></a>

## UE::RHI::GPUProfiler::FGPUProfiler::FTimestampStream::FState::IsStartingWork

Source/Runtime/RHI/Private/GPUProfiler.cpp, строка 912 · function

```
bool UE::RHI::GPUProfiler::FGPUProfiler::FTimestampStream::FState::IsStartingWork() const
```

AST · строки 912–912

```
912 Возвращает (TimestampIndex & 0x01) == 0x00
```

<a id="sym-1513413"></a>

## UE::RHI::GPUProfiler::FGPUProfiler::FTimestampStream::FState::AdvanceTimestamp

Source/Runtime/RHI/Private/GPUProfiler.cpp, строка 913 · function

```
void UE::RHI::GPUProfiler::FGPUProfiler::FTimestampStream::FState::AdvanceTimestamp()
```

AST · строки 913–913

```
913 Операция — TimestampIndex++
```

<a id="sym-1513414"></a>

## UE::RHI::GPUProfiler::FGPUProfiler::FTimestampStream::AddTimestamp

Source/Runtime/RHI/Private/GPUProfiler.cpp, строка 916 · function

```
void UE::RHI::GPUProfiler::FGPUProfiler::FTimestampStream::AddTimestamp(uint64 Value,bool bBegin)
```

AST · строки 916–940

```
918 Если (bBegin)
920   Если (!Values.IsEmpty() && Value <= Values.Last())
928     Вызывает Values.RemoveAt(Values.Num() - 1, EAllowShrinking::No)
930   Иначе
933     Вызывает Values.Add(Value)
936 Иначе
938   Вызывает Values.Add(Value)
```

<a id="sym-1513415"></a>

## UE::RHI::GPUProfiler::FGPUProfiler::FTimestampStream::ComputeUnion

Source/Runtime/RHI/Private/GPUProfiler.cpp, строка 942 · function

```
uint64 UE::RHI::GPUProfiler::FGPUProfiler::FTimestampStream::ComputeUnion(TArrayView<FTimestampStream::FState> Streams)
```

AST · строки 942–996

```
945 Объявляет — uint64 UnionBusyCycles = 0;
947 Объявляет — uint64 LastMinCycles = 0;
948 Объявляет — int32 BusyPipes = 0;
949 Объявляет — bool bFirst = true;
951 Объявляет — uint64 Anchor = 0;
954 Цикл с условием — while (true)
957   Объявляет — FTimestampStream::FState* NextMin = nullptr;
958   Перебор — for (auto& Current : Streams)
960     Если (Current.HasMoreTimestamps() && (!NextMin || Current.GetCurrentTimestamp(Anchor) < NextMin->GetCurrentTimestamp(Anchor)))
962       Записывает в NextMin значение &Current
966   Если (!NextMin)
967     Выходит из ближайшего цикла или switch — break;
969   Если (!bFirst)
971     Если (BusyPipes > 0 && NextMin->GetCurrentTimestamp(Anchor) > LastMinCycles)
974       Обновляет UnionBusyCycles операцией += с NextMin->GetCurrentTimestamp(Anchor) - LastMinCycles
977     Если (!NextMin->IsStartingWork())
980       Обновляет NextMin->BusyCycles операцией += с NextMin->GetCurrentTimestamp(Anchor) - NextMin->GetPreviousTimestamp(Anchor)
984   Записывает в LastMinCycles значение NextMin->GetCurrentTimestamp(Anchor)
986   Обновляет BusyPipes операцией += с NextMin->IsStartingWork() ? 1 : -1
987   Вызывает check(BusyPipes >= 0)
989   Вызывает NextMin->AdvanceTimestamp()
990   Записывает в bFirst значение false
993 Вызывает check(BusyPipes == 0)
995 Возвращает UnionBusyCycles
```

<a id="sym-1513416"></a>

## UE::RHI::GPUProfiler::FGPUProfiler::FStatState::__anonb64fbb340c08::Accumulate

Source/Runtime/RHI/Private/GPUProfiler.cpp, строка 1007 · function

```
void UE::RHI::GPUProfiler::FGPUProfiler::FStatState::__anonb64fbb340c08::Accumulate(uint64 Busy,uint64 Wait,uint64 Idle)
```

AST · строки 1007–1012

```
1009 Обновляет BusyCycles операцией += с Busy
1010 Обновляет IdleCycles операцией += с Idle
1011 Обновляет WaitCycles операцией += с Wait
```

<a id="sym-1513417"></a>

## UE::RHI::GPUProfiler::FGPUProfiler::FStatState::FStatState

Source/Runtime/RHI/Private/GPUProfiler.cpp, строка 1015 · prototype

```
UE::RHI::GPUProfiler::FGPUProfiler::FStatState::FStatState()
```

Явное объявление · строки 1015–1015

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1513418"></a>

## UE::RHI::GPUProfiler::FGPUProfiler::FStatState::FStatState

Source/Runtime/RHI/Private/GPUProfiler.cpp, строка 1016 · prototype

```
UE::RHI::GPUProfiler::FGPUProfiler::FStatState::FStatState(FStatState const &)
```

Явное объявление · строки 1016–1016

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1513419"></a>

## UE::RHI::GPUProfiler::FGPUProfiler::FStatState::FStatState

Source/Runtime/RHI/Private/GPUProfiler.cpp, строка 1018 · function

```
UE::RHI::GPUProfiler::FGPUProfiler::FStatState::FStatState(FStatState && Other)
```

AST · строки 1018–1023

```
1019 Инициализирует — : FStatState(Other)
1021 Записывает в Other.Exclusive значение {}
1022 Записывает в Other.Inclusive значение {}
```

<a id="sym-1513420"></a>

## UE::RHI::GPUProfiler::FGPUProfiler::FStatState::EmitResults

Source/Runtime/RHI/Private/GPUProfiler.cpp, строка 1026 · function

```
void UE::RHI::GPUProfiler::FGPUProfiler::FStatState::EmitResults(FQueue Queue,FGPUStat & GPUStat,TSet<FGPUStat * > & OutStatsToDelete,FEndOfPipeStats * Stats,FCsvProfiler * CsvProfiler) const
```

AST · строки 1026–1075

```
1035 Ветка препроцессора — #if STATS
1036   Если (GPUStat.bEmitToEngineStats)
1038     Вызывает Stats->AddMessage(GPUStat.GetStatId(Queue, FGPUStat::EType::Busy).GetName(), EStatOperation::Set, FPlatformTime::ToMilliseconds64(Inclusive.BusyCycles))
1039     Вызывает Stats->AddMessage(GPUStat.GetStatId(Queue, FGPUStat::EType::Idle).GetName(), EStatOperation::Set, FPlatformTime::ToMilliseconds64(Inclusive.IdleCycles))
1040     Вызывает Stats->AddMessage(GPUStat.GetStatId(Queue, FGPUStat::EType::Wait).GetName(), EStatOperation::Set, FPlatformTime::ToMilliseconds64(Inclusive.WaitCycles))
1044 Ветка препроцессора — #if CSV_PROFILER_STATS
1045   Если (GPUStat.bEmitToEngineStats && CsvProfiler && Queue.Type == FQueue::EType::Graphics && Queue.Index == 0)
1047     Если (!GPUStat.CsvStat.IsSet())
1049       Объявляет — static TArray<TUniquePtr<FCsvCategory>> CsvGPUCategories;
1050       Если (!CsvGPUCategories.IsValidIndex(Queue.GPU))
1052         Вызывает CsvGPUCategories.SetNum(Queue.GPU + 1)
1055       Объявляет — TUniquePtr<FCsvCategory>& Category = CsvGPUCategories[Queue.GPU];
1056       Если (!Category)
1058         Записывает в Category значение Queue.GPU > 0 ? MakeUnique<FCsvCategory>(*FString::Printf(TEXT("GPU%d"), Queue.GPU + 1), true) : MakeUnique<FCsvCategory>(TEXT("GPU"), true)
1063       Вызывает GPUStat.CsvStat.Emplace(GPUStat.StatName, Category->Index)
1066     Объявляет — uint64 TotalCycles = Exclusive.BusyCycles + Exclusive.WaitCycles;
1067     Вызывает CsvProfiler->RecordEndOfPipeCustomStat(GPUStat.CsvStat->Name, GPUStat.CsvStat->CategoryIndex, FPlatformTime::ToMilliseconds64(TotalCycles), ECsvCustomStatOp::Set)
1071 Если (GPUStat.OnTimingResults(Queue, FPlatformTime::ToMilliseconds64(Inclusive.BusyCycles), FPlatformTime::ToMilliseconds64(Inclusive.IdleCycles), FPlatformTime::ToMilliseconds64(Inclusive.WaitCycles)) == FGPUStat::EOnTimingResultsAction::Delete)
1073   Вызывает OutStatsToDelete.Add(&GPUStat)
```

<a id="sym-1513421"></a>

## UE::RHI::GPUProfiler::FGPUProfiler::FQueueDrawStats::AddStats

Source/Runtime/RHI/Private/GPUProfiler.cpp, строка 1091 · function

```
void UE::RHI::GPUProfiler::FGPUProfiler::FQueueDrawStats::AddStats(FEvent::FStats const & Event,FRHIDrawStatsCategory const * Category)
```

AST · строки 1091–1095

```
1093 Объявляет — uint32 CategoryIndex = Category ? Category->Index : NoCategory;
1094 Обновляет Categories[CategoryIndex] операцией += с Event
```

<a id="sym-1513422"></a>

## UE::RHI::GPUProfiler::FGPUProfiler::FQueueDrawStats::FQueueDrawStats

Source/Runtime/RHI/Private/GPUProfiler.cpp, строка 1097 · prototype

```
UE::RHI::GPUProfiler::FGPUProfiler::FQueueDrawStats::FQueueDrawStats()
```

Явное объявление · строки 1097–1097

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1513423"></a>

## UE::RHI::GPUProfiler::FGPUProfiler::FQueueDrawStats::FQueueDrawStats

Source/Runtime/RHI/Private/GPUProfiler.cpp, строка 1098 · function

```
UE::RHI::GPUProfiler::FGPUProfiler::FQueueDrawStats::FQueueDrawStats(FQueueDrawStats && Other)
```

AST · строки 1098–1102

```
1100 Вызывает FMemory::Memcpy(Categories, Other.Categories, sizeof(Categories))
1101 Вызывает FMemory::Memzero(Other.Categories, sizeof(Categories))
```

<a id="sym-1513424"></a>

## UE::RHI::GPUProfiler::FGPUProfiler::FQueueDrawStats::operator +=

Source/Runtime/RHI/Private/GPUProfiler.cpp, строка 1104 · function

```
FQueueDrawStats & UE::RHI::GPUProfiler::FGPUProfiler::FQueueDrawStats::operator +=(FQueueDrawStats const & RHS)
```

Границы Ctags · строки 1104–1112

```
1106 Цикл — for (int32 Index = 0; Index < NumCategories; ++Index)
1108   Обновляет Categories[Index] операцией += с RHS.Categories[Index]
1111 Возвращает *this
```

<a id="sym-1513425"></a>

## UE::RHI::GPUProfiler::FGPUProfiler::FQueueState::__anonb64fbb340d08::PushNode

Source/Runtime/RHI/Private/GPUProfiler.cpp, строка 1187 · function

```
void UE::RHI::GPUProfiler::FGPUProfiler::FQueueState::__anonb64fbb340d08::PushNode(FString && Name)
```

AST · строки 1187–1208

```
1189 Объявляет — FNode* Parent = Current;
1190 Записывает в Current значение Nodes.Emplace_GetRef(MakeUnique<FNode>(MoveTemp(Name))).Get()
1191 Записывает в Current->Parent значение Parent
1193 Если (!First)
1195   Записывает в First значение Current
1198 Если (Parent)
1200   Вызывает Parent->Children.Add(Current)
1203 Если (Prev)
1205   Записывает в Prev->Next значение Current
1207 Записывает в Prev значение Current
```

<a id="sym-1513426"></a>

## UE::RHI::GPUProfiler::FGPUProfiler::FQueueState::__anonb64fbb340d08::PopNode

Source/Runtime/RHI/Private/GPUProfiler.cpp, строка 1210 · function

```
void UE::RHI::GPUProfiler::FGPUProfiler::FQueueState::__anonb64fbb340d08::PopNode()
```

AST · строки 1210–1214

```
1212 Вызывает check(Current && Current->Parent)
1213 Записывает в Current значение Current->Parent
```

<a id="sym-1513427"></a>

## UE::RHI::GPUProfiler::FGPUProfiler::FQueueState::__anonb64fbb340d08::LogTree

Source/Runtime/RHI/Private/GPUProfiler.cpp, строка 1216 · function

```
void UE::RHI::GPUProfiler::FGPUProfiler::FQueueState::__anonb64fbb340d08::LogTree(FQueueState const & QueueState,uint32 FrameNumber) const
```

AST с фрагментами · строки 1216–1480

```
1218 Объявляет — EGPUProfileSortMode SortMode = (EGPUProfileSortMode)FMath::Clamp(GCVarProfileGPU_Sort.GetValueOnAnyThread(), 0, ((int32)EGPUProfileSortMode::Max - 1));
1219 Объявляет — FWildcardString RootWildcard(GCVarProfileGPU_Root.GetValueOnAnyThread());
1220 Объявляет — const bool bShowEmptyNodes = GCVarProfileGPU_ShowLeafEvents.GetValueOnAnyThread();
1221 Объявляет — const double PercentThreshold = FMath::Clamp(GCVarProfileGPU_ThresholdPercent.GetValueOnAnyThread(), 0.0f, 100.0f);
1222 Объявляет — const bool bGraphicsPipeline = QueueState.Queue.Type == FQueue::EType::Graphics;
1224 Если (SortMode != EGPUProfileSortMode::Chronological)
1226   Цикл — for (FNode* Node = First; Node; Node = Node->Next)
1228     Вызывает Node->Children.Sort([SortMode](FNode const& A, FNode const& B) { switch (SortMode) { default: case EGPUProfileSortMode::TimeElapsed: return B.Inclusive.BusyCycles < A.Inclusive.BusyCycles; case EGPUProfileSortMode::NumPrims : return B.Inclusive.NumPrimitives < A.Inclusive.NumPrimitives; case EGPUProfileSortMode::NumVerts : return B.Inclusive.NumVertices < A.Inclusive.NumVertices; } })
1241 Объявляет — bool bHasRows = false;
1242 Объявляет — const bool bTableFormatting = GCVarProfileGPU_TableFormatting.GetValueOnAnyThread() != 0;
1244 Объявляет — FTable Table;
1245 Объявляет — FString NodeOutput;
1246 Объявляет — double FrameInclusiveTime = 0.0;
1248 Если (First)
1250   Записывает в FrameInclusiveTime значение First->Inclusive.GetBusyMilliseconds()
1252   Если (bGraphicsPipeline)
1254     Обновляет FrameInclusiveTime операцией += с First->Inclusive.GetWaitMilliseconds()
1258 Объявляет — auto Recurse = [&](auto& Recurse, FNode* Root, FNode* CurrentNode, bool bParentMatchedFilter, int32 Level) -> bool { // Percent that this node was of the total frame time const double WaitMilliseconds = bGraphicsPipeline ? CurrentNode->Inclusive.GetWaitMilliseconds() : 0.0; const double Percent = ((CurrentNode->Inclusive.GetBusyMilliseconds() + WaitMilliseconds) / FrameInclusiveTime) * 100.0; // Filter nodes according to cvar settings const bool bAboveThreshold = Percent >= PercentThreshold; const bool bNameMatches = bParentMatchedFilter || RootWildcard.IsMatch(CurrentNode->Name); const bool bHasWork = bShowEmptyNodes || CurrentNode->Inclusive.HasWork(); const bool bDisplayEvent = bNameMatches && bHasWork && bAboveThreshold; if (bDisplayEvent) { if (Root == nullptr) { Root = CurrentNode; } if (bTableFormatting) { Table.AddRow( Root, CurrentNode->Inclusive, CurrentNode->Exclusive, CurrentNode->Name, Level); } else { NodeOutput += FString::Printf(TEXT("%s%4.1f%% %5.2fms%s   %s\n"), *FString().LeftPad(Level * 3), Percent, CurrentNode->Inclusive.GetBusyMilliseconds(), WaitMilliseconds > 0 && (CurrentNode->Children.Num() == 0 || CurrentNode == First) ? *FString::Printf(TEXT(" + %2.2f Wait"), WaitMilliseconds) : TEXT(""), *CurrentNode->Name); } } FNode::FStats OtherChildrenInclusive; FNode::FStats OtherChildrenExclusive; uint32 NumHiddenChildren = 0; for (FNode* Child : CurrentNode->Children) { bool bChildShown = Recurse(Recurse, Root, Child, bDisplayEvent, bDisplayEvent ? Level + 1 : Level); if (!bChildShown) { OtherChildrenInclusive += Child->Inclusive; OtherChildrenExclusive += Child->Exclusive; NumHiddenChildren++; } } if (bDisplayEvent && NumHiddenChildren > 0) { const double OtherChildrenInclusiveWaitMs = bGraphicsPipeline ? FPlatformTime::ToMilliseconds64(OtherChildrenInclusive.WaitCycles) : 0.0; const double OtherChildrenInclusiveMs = FPlatformTime::ToMilliseconds64(OtherChildrenInclusive.BusyCycles) + OtherChildrenInclusiveWaitMs; const double OtherChildrenPercent = (OtherChildrenInclusiveMs / FrameInclusiveTime) * 100.0; // Show the "other children" node if their total inclusive time is above the threshold if (OtherChildrenPercent >= PercentThreshold) { if (bTableFormatting) { Table.AddRow( Root, OtherChildrenInclusive, OtherChildrenExclusive, FString::Printf(TEXT("%d Other %s"), NumHiddenChildren, NumHiddenChildren >= 2 ? TEXT("Children") : TEXT("Child")), Level + 1 ); } else { NodeOutput += FString::Printf(TEXT("%s%4.1f%% %5.2fms%s   %d Other Children\n"), *FString().LeftPad(Level * 3), OtherChildrenPercent, OtherChildrenInclusiveMs, OtherChildrenInclusiveWaitMs > 0 ? *FString::Printf(TEXT(" + %2.2f Wait"), OtherChildrenInclusiveWaitMs) : TEXT(""), NumHiddenChildren); } } } return bDisplayEvent; };
1348 Если (First && First->Inclusive.BusyCycles > 0)
1350   Вызывает Recurse(Recurse, nullptr, First, false, 0)
1353 Объявляет — FString Header;
1354 Если (GCVarProfileGPU_ShowHeader.GetValueOnAnyThread() != 0)
1356   Записывает в Header значение FString::Printf( TEXT("    - %-30s: %.2fms\n") TEXT("    - %-30s: \"%s\"\n") TEXT("    - %-30s: %.2f%%\n") TEXT("    - %-30s: %s\n") TEXT("\n") , TEXT("Frame Time") , First ? (First->Inclusive.GetBusyMilliseconds() + (bGraphicsPipeline ? First->Inclusive.GetWaitMilliseconds() : 0.0)) : 0.0 , *IConsoleManager::Get().FindConsoleObjectName(GCVarProfileGPU_Root.AsVariable()) , *RootWildcard , *IConsoleManager::Get().FindConsoleObjectName(GCVarProfileGPU_ThresholdPercent.AsVariable()) , PercentThreshold , *IConsoleManager::Get().FindConsoleObjectName(GCVarProfileGPU_ShowLeafEvents.AsVariable()) , bShowEmptyNodes ? TEXT("true") : TEXT("false") )
1373 Объявляет — FString PipelineString = FString::Printf(TEXT("%s pipeline %d - GPU %d") , QueueState.Queue.GetTypeString() , QueueState.Queue.Index , QueueState.Queue.GPU );
1379 Объявляет — bool bShowQueue = false;
1381 Если (bTableFormatting)
1383   Записывает в NodeOutput значение Table.HasRows() ? *Table.ToString() : TEXT("    No recorded work for this queue.\n")
1384   Записывает в bShowQueue значение Table.HasRows() || GCVarProfileGPU_ShowEmptyQueues.GetValueOnAnyThread() != 0
1386 Иначе
1388   Записывает в bShowQueue значение NodeOutput.Len() > 0
1391 Объявляет — FString Final;
1393 Если (bGraphicsPipeline)
1395   Записывает в Final значение FString::Printf( TEXT("\n") TEXT("GPU Profile for Frame %d - %s\n") TEXT("\n") TEXT("%s") TEXT("%s") , FrameNumber , *PipelineString , *Header , *NodeOutput )
1407 Иначе
1409   Записывает в Final значение FString::Printf(TEXT("%s\n\n%s"), *PipelineString, *NodeOutput)
1412 Если (bShowQueue)
1414   Объявляет — TArray<FString> Lines;
1415   Вызывает Final.ParseIntoArrayLines(Lines, false)
1417   Перебор — for (FString const& Line : Lines)
1419     Вызывает UE_LOGF(LogRHI, Display, "%ls", *Line)
1423 Ветка препроцессора — #if !UE_BUILD_SHIPPING
1425   Если (GCVarProfileGPU_ShowUI.GetValueOnAnyThread() && bGraphicsPipeline && bShowQueue)
1428     Объявляет — uint64 TotalBusyCycles = 0;
1430     Объявляет — auto CountCycles = [&TotalBusyCycles](auto& CountCycles, FNode* CurrentNode) -> void { TotalBusyCycles += CurrentNode->Exclusive.BusyCycles; for (FNode* Child : CurrentNode->Children) { CountCycles(CountCycles, Child); } };
1438     Вызывает CountCycles(CountCycles, First)
1442     Объявляет — uint64 StartCycles = 0;
1443     Объявляет — auto BuildData = [&](auto& BuildData, FNode* CurrentNode, TSharedPtr<FVisualizerEvent> const& Parent) -> TSharedPtr<FVisualizerEvent> { TSharedPtr<FVisualizerEvent> VisualizerEvent = MakeShared<FVisualizerEvent>( double(StartCycles) / TotalBusyCycles, double(CurrentNode->Inclusive.BusyCycles) / TotalBusyCycles, CurrentNode->Inclusive.GetBusyMilliseconds(), 0, CurrentNode->Name ); VisualizerEvent->ParentEvent = Parent; StartCycles += CurrentNode->Exclusive.BusyCycles; for (FNode* ChildNode : CurrentNode->Children) { VisualizerEvent->Children.Add(BuildData(BuildData, ChildNode, VisualizerEvent)); } return VisualizerEvent; };
1465     Вызывает FFunctionGraphTask::CreateAndDispatchWhenReady([ Title = PipelineString, VisualizerData = BuildData(BuildData, First, nullptr) ] { static FName ProfileVisualizerModule("ProfileVisualizer"); if (FModuleManager::Get().IsModuleLoaded(ProfileVisualizerModule)) { IProfileVisualizerModule& ProfileVisualizer = FModuleManager::GetModuleChecked<IProfileVisualizerModule>(ProfileVisualizerModule); // Display a warning if this is a GPU profile and the GPU was profiled with v-sync enabled (otherwise InVsyncEnabledWarningText is empty) ProfileVisualizer.DisplayProfileVisualizer(VisualizerData, *Title); } }, TStatId(), nullptr, ENamedThreads::GameThread)
```

<a id="sym-1513428"></a>

## UE::RHI::GPUProfiler::FGPUProfiler::FQueueState::__anonb64fbb340d08::LogTree::__anonb64fbb340e02

Source/Runtime/RHI/Private/GPUProfiler.cpp, строка 1229 · function

```
UE::RHI::GPUProfiler::FGPUProfiler::FQueueState::__anonb64fbb340d08::LogTree::__anonb64fbb340e02(FNode const& A, FNode const& B)
```

Лямбда AST · строки 1229–1237

```
1228 Захват лямбды — [SortMode]
1230 Выбор ветви — switch (SortMode)
1232   Ветка default
1233   Ветка EGPUProfileSortMode::TimeElapsed
1233     Возвращает B.Inclusive.BusyCycles < A.Inclusive.BusyCycles
1234   Ветка EGPUProfileSortMode::NumPrims
1234     Возвращает B.Inclusive.NumPrimitives < A.Inclusive.NumPrimitives
1235   Ветка EGPUProfileSortMode::NumVerts
1235     Возвращает B.Inclusive.NumVertices < A.Inclusive.NumVertices
```

<a id="sym-1513429"></a>

## UE::RHI::GPUProfiler::FGPUProfiler::FQueueState::__anonb64fbb340d08::LogTree::__anonb64fbb340f02

Source/Runtime/RHI/Private/GPUProfiler.cpp, строка 1259 · function

```
bool UE::RHI::GPUProfiler::FGPUProfiler::FQueueState::__anonb64fbb340d08::LogTree::__anonb64fbb340f02(auto& Recurse, FNode* Root, FNode* CurrentNode, bool bParentMatchedFilter, int32 Level)
```

Лямбда AST · строки 1259–1345

```
1258 Захват лямбды — [&]
1261 Объявляет — const double WaitMilliseconds = bGraphicsPipeline ? CurrentNode->Inclusive.GetWaitMilliseconds() : 0.0;
1262 Объявляет — const double Percent = ((CurrentNode->Inclusive.GetBusyMilliseconds() + WaitMilliseconds) / FrameInclusiveTime) * 100.0;
1265 Объявляет — const bool bAboveThreshold = Percent >= PercentThreshold;
1266 Объявляет — const bool bNameMatches = bParentMatchedFilter || RootWildcard.IsMatch(CurrentNode->Name);
1267 Объявляет — const bool bHasWork = bShowEmptyNodes || CurrentNode->Inclusive.HasWork();
1269 Объявляет — const bool bDisplayEvent = bNameMatches && bHasWork && bAboveThreshold;
1271 Если (bDisplayEvent)
1273   Если (Root == nullptr)
1275     Записывает в Root значение CurrentNode
1278   Если (bTableFormatting)
1280     Вызывает Table.AddRow( Root, CurrentNode->Inclusive, CurrentNode->Exclusive, CurrentNode->Name, Level)
1287   Иначе
1289     Обновляет NodeOutput операцией += с FString::Printf(TEXT("%s%4.1f%% %5.2fms%s   %s\n"), *FString().LeftPad(Level * 3), Percent, CurrentNode->Inclusive.GetBusyMilliseconds(), WaitMilliseconds > 0 && (CurrentNode->Children.Num() == 0 || CurrentNode == First) ? *FString::Printf(TEXT(" + %2.2f Wait"), WaitMilliseconds) : TEXT(""), *CurrentNode->Name)
1298 Объявляет — FNode::FStats OtherChildrenInclusive;
1299 Объявляет — FNode::FStats OtherChildrenExclusive;
1300 Объявляет — uint32 NumHiddenChildren = 0;
1302 Перебор — for (FNode* Child : CurrentNode->Children)
1304   Объявляет — bool bChildShown = Recurse(Recurse, Root, Child, bDisplayEvent, bDisplayEvent ? Level + 1 : Level);
1305   Если (!bChildShown)
1307     Обновляет OtherChildrenInclusive операцией += с Child->Inclusive
1308     Обновляет OtherChildrenExclusive операцией += с Child->Exclusive
1310     Операция — NumHiddenChildren++
1314 Если (bDisplayEvent && NumHiddenChildren > 0)
1316   Объявляет — const double OtherChildrenInclusiveWaitMs = bGraphicsPipeline ? FPlatformTime::ToMilliseconds64(OtherChildrenInclusive.WaitCycles) : 0.0;
1317   Объявляет — const double OtherChildrenInclusiveMs = FPlatformTime::ToMilliseconds64(OtherChildrenInclusive.BusyCycles) + OtherChildrenInclusiveWaitMs;
1318   Объявляет — const double OtherChildrenPercent = (OtherChildrenInclusiveMs / FrameInclusiveTime) * 100.0;
1320   Если (OtherChildrenPercent >= PercentThreshold)
1322     Если (bTableFormatting)
1324       Вызывает Table.AddRow( Root, OtherChildrenInclusive, OtherChildrenExclusive, FString::Printf(TEXT("%d Other %s"), NumHiddenChildren, NumHiddenChildren >= 2 ? TEXT("Children") : TEXT("Child")), Level + 1 )
1332     Иначе
1334       Обновляет NodeOutput операцией += с FString::Printf(TEXT("%s%4.1f%% %5.2fms%s   %d Other Children\n"), *FString().LeftPad(Level * 3), OtherChildrenPercent, OtherChildrenInclusiveMs, OtherChildrenInclusiveWaitMs > 0 ? *FString::Printf(TEXT(" + %2.2f Wait"), OtherChildrenInclusiveWaitMs) : TEXT(""), NumHiddenChildren)
1344 Возвращает bDisplayEvent
```

<a id="sym-1513430"></a>

## UE::RHI::GPUProfiler::FGPUProfiler::FQueueState::__anonb64fbb340d08::LogTree::__anonb64fbb341002

Source/Runtime/RHI/Private/GPUProfiler.cpp, строка 1431 · function

```
void UE::RHI::GPUProfiler::FGPUProfiler::FQueueState::__anonb64fbb340d08::LogTree::__anonb64fbb341002(auto& CountCycles, FNode* CurrentNode)
```

Лямбда AST · строки 1431–1437

```
1430 Захват лямбды — [&TotalBusyCycles]
1432 Обновляет TotalBusyCycles операцией += с CurrentNode->Exclusive.BusyCycles
1433 Перебор — for (FNode* Child : CurrentNode->Children)
1435   Вызывает CountCycles(CountCycles, Child)
```

<a id="sym-1513431"></a>

## UE::RHI::GPUProfiler::FGPUProfiler::FQueueState::__anonb64fbb340d08::LogTree::__anonb64fbb341102

Source/Runtime/RHI/Private/GPUProfiler.cpp, строка 1444 · function

```
TSharedPtr<FVisualizerEvent> UE::RHI::GPUProfiler::FGPUProfiler::FQueueState::__anonb64fbb340d08::LogTree::__anonb64fbb341102(auto& BuildData, FNode* CurrentNode, TSharedPtr<FVisualizerEvent> const& Parent)
```

Лямбда AST · строки 1444–1462

```
1443 Захват лямбды — [&]
1445 Объявляет — TSharedPtr<FVisualizerEvent> VisualizerEvent = MakeShared<FVisualizerEvent>( double(StartCycles) / TotalBusyCycles, double(CurrentNode->Inclusive.BusyCycles) / TotalBusyCycles, CurrentNode->Inclusive.GetBusyMilliseconds(), 0, CurrentNode->Name );
1452 Записывает в VisualizerEvent->ParentEvent значение Parent
1454 Обновляет StartCycles операцией += с CurrentNode->Exclusive.BusyCycles
1456 Перебор — for (FNode* ChildNode : CurrentNode->Children)
1458   Вызывает VisualizerEvent->Children.Add(BuildData(BuildData, ChildNode, VisualizerEvent))
1461 Возвращает VisualizerEvent
```

<a id="sym-1513432"></a>

## UE::RHI::GPUProfiler::FGPUProfiler::FQueueState::__anonb64fbb340d08::LogTree::__anonb64fbb341202

Source/Runtime/RHI/Private/GPUProfiler.cpp, строка 1469 · function

```
UE::RHI::GPUProfiler::FGPUProfiler::FQueueState::__anonb64fbb340d08::LogTree::__anonb64fbb341202
```

Лямбда AST · строки 1469–1477

```
1465 Захват лямбды — [ Title = PipelineString, VisualizerData = BuildData(BuildData, First, nullptr) ]
1470 Объявляет — static FName ProfileVisualizerModule("ProfileVisualizer");
1471 Если (FModuleManager::Get().IsModuleLoaded(ProfileVisualizerModule))
1473   Объявляет — IProfileVisualizerModule& ProfileVisualizer = FModuleManager::GetModuleChecked<IProfileVisualizerModule>(ProfileVisualizerModule);
1475   Вызывает ProfileVisualizer.DisplayProfileVisualizer(VisualizerData, *Title)
```

<a id="sym-1513433"></a>

## UE::RHI::GPUProfiler::FGPUProfiler::FQueueState::FQueueState

Source/Runtime/RHI/Private/GPUProfiler.cpp, строка 1484 · function

```
UE::RHI::GPUProfiler::FGPUProfiler::FQueueState::FQueueState(FQueue const & Queue)
```

AST · строки 1484–1487

```
1485 Инициализирует — : Queue(Queue) , EventStream(Queue)
1487 Пустое тело функции.
```

<a id="sym-1513434"></a>

## UE::RHI::GPUProfiler::FGPUProfiler::FQueueState::ResolveSignal

Source/Runtime/RHI/Private/GPUProfiler.cpp, строка 1489 · function

```
void UE::RHI::GPUProfiler::FGPUProfiler::FQueueState::ResolveSignal(FEvent::FSignalFence const & Event)
```

AST · строки 1489–1537

```
1491 Объявляет — FResolvedSignal& Result = Signals.Emplace_GetRef();
1500 Записывает в Result.GPUTimestampBOP значение FMath::Max(LastGPUCycles, Event.CPUTimestamp)
1501 Записывает в Result.Value значение Event.Value
1503 Вызывает FGpuProfilerTrace::SignalFence(Queue.Value, Result.GPUTimestampBOP, Event.Value)
1531 Вызывает checkf(Result.Value == MaxSignal.Value + 1, TEXT("Fence signals must be sequential. Result.Value: %llu, MaxSignal.Value + 1: %llu"), Result.Value, (MaxSignal.Value + 1))
1534 Вызывает checkf(Result.GPUTimestampBOP >= MaxSignal.GPUTimestampBOP, TEXT("Signals should always advance in time. Result.GPUTimestampBOP: %llu, MaxSignal.GPUTimestampBOP: %llu"), Result.GPUTimestampBOP, MaxSignal.GPUTimestampBOP)
1536 Записывает в MaxSignal значение Result
```

<a id="sym-1513435"></a>

## UE::RHI::GPUProfiler::FGPUProfiler::FQueueState::AccumulateTime

Source/Runtime/RHI/Private/GPUProfiler.cpp, строка 1539 · function

```
void UE::RHI::GPUProfiler::FGPUProfiler::FQueueState::AccumulateTime(uint64 Busy,uint64 Wait,uint64 Idle)
```

AST с фрагментами · строки 1539–1573

```
1541 Ветка препроцессора — #if WITH_RHI_BREADCRUMBS
1543   Перебор — for (auto const& [Stat, RefCount] : ActiveStats)
1545     Объявляет — FStatState& State = QueueFrameState.Stats.FindChecked(Stat);
1546     Вызывает State.Inclusive.Accumulate(Busy, Wait, Idle)
1548     Если (ActiveStatsStack.Num() > 0 && ActiveStatsStack.Last() == Stat)
1550       Вызывает State.Exclusive.Accumulate(Busy, Wait, Idle)
1554   Если (ActiveStatsStack.Num() == 0)
1554     Операция — 
1557 Вызывает QueueFrameState.WholeQueueStat.Exclusive.Accumulate(Busy, Wait, Idle)
1560 Вызывает QueueFrameState.WholeQueueStat.Inclusive.Accumulate(Busy, Wait, Idle)
1562 Ветка препроцессора — #if WITH_PROFILEGPU
1563   Цикл — for (FNode* Node = Profile.Current; Node; Node = Node->Parent)
1565     Вызывает Node->Inclusive.Accumulate(Busy, Wait, Idle)
1567     Если (Node == Profile.Current)
1569       Вызывает Node->Exclusive.Accumulate(Busy, Wait, Idle)
```

<a id="sym-1513436"></a>

## UE::RHI::GPUProfiler::FGPUProfiler::FQueueState::BeginWork

Source/Runtime/RHI/Private/GPUProfiler.cpp, строка 1575 · function

```
void UE::RHI::GPUProfiler::FGPUProfiler::FQueueState::BeginWork(FEvent::FBeginWork const & Event)
```

AST · строки 1575–1588

```
1577 Вызывает QueueFrameState.Timestamps.AddTimestamp(Event.GPUTimestampTOP, true)
1579 Объявляет — uint64 Idle = Event.CPUTimestamp > LastGPUCycles ? Event.CPUTimestamp - LastGPUCycles : 0;
1583 Вызывает AccumulateTime(0, 0, Idle)
1585 Вызывает FGpuProfilerTrace::BeginWork(Queue.Value, Event.GPUTimestampTOP, Event.CPUTimestamp)
1587 Записывает в LastGPUCycles значение FMath::Max(LastGPUCycles, Event.GPUTimestampTOP)
```

<a id="sym-1513437"></a>

## UE::RHI::GPUProfiler::FGPUProfiler::FQueueState::EndWork

Source/Runtime/RHI/Private/GPUProfiler.cpp, строка 1590 · function

```
void UE::RHI::GPUProfiler::FGPUProfiler::FQueueState::EndWork(FEvent::FEndWork const & Event)
```

AST · строки 1590–1603

```
1592 Вызывает QueueFrameState.Timestamps.AddTimestamp(Event.GPUTimestampBOP, false)
1594 Объявляет — uint64 Busy = Event.GPUTimestampBOP > LastGPUCycles ? Event.GPUTimestampBOP - LastGPUCycles : 0;
1598 Вызывает AccumulateTime(Busy, 0, 0)
1600 Вызывает FGpuProfilerTrace::EndWork(Queue.Value, Event.GPUTimestampBOP)
1602 Записывает в LastGPUCycles значение FMath::Max(LastGPUCycles, Event.GPUTimestampBOP)
```

<a id="sym-1513438"></a>

## UE::RHI::GPUProfiler::FGPUProfiler::FQueueState::BeginBreadcrumb

Source/Runtime/RHI/Private/GPUProfiler.cpp, строка 1606 · function

```
void UE::RHI::GPUProfiler::FGPUProfiler::FQueueState::BeginBreadcrumb(FEvent::FBeginBreadcrumb const & Event)
```

AST · строки 1606–1648

```
1608 Объявляет — uint64 Busy = Event.GPUTimestampTOP > LastGPUCycles ? Event.GPUTimestampTOP - LastGPUCycles : 0;
1612 Вызывает AccumulateTime(Busy, 0, 0)
1613 Записывает в LastGPUCycles значение FMath::Max(LastGPUCycles, Event.GPUTimestampTOP)
1615 Ветка препроцессора — #if HAS_GPU_STATS
1616   Объявляет — UE::RHI::GPUProfiler::FGPUStat* GPUStat = Event.Breadcrumb->GPUStat;
1617   Если (GPUStat != nullptr)
1621     Объявляет — int32 RefCount = ActiveStats.FindOrAdd(GPUStat)++;
1622     Если (RefCount == 0)
1624       Вызывает QueueFrameState.Stats.FindOrAdd(GPUStat)
1627     Вызывает ActiveStatsStack.Add(GPUStat)
1629     Если (GPUStat->DrawStatsCategory)
1631       Вызывает DrawStatsStack.Add(GPUStat->DrawStatsCategory)
1636 Вызывает Event.Breadcrumb->TraceBeginGPU(Queue.Value, Event.GPUTimestampTOP)
1638 Ветка препроцессора — #if WITH_PROFILEGPU
1639   Если (Profile.bProfileFrame)
1641     Объявляет — FRHIBreadcrumb::FBuffer Buffer;
1642     Объявляет — const TCHAR* Name = Event.Breadcrumb->GetTCHAR(Buffer);
1645     Вызывает Profile.PushNode(Name)
```

<a id="sym-1513439"></a>

## UE::RHI::GPUProfiler::FGPUProfiler::FQueueState::EndBreadcrumb

Source/Runtime/RHI/Private/GPUProfiler.cpp, строка 1650 · function

```
void UE::RHI::GPUProfiler::FGPUProfiler::FQueueState::EndBreadcrumb(FEvent::FEndBreadcrumb const & Event)
```

AST · строки 1650–1689

```
1652 Объявляет — uint64 Busy = Event.GPUTimestampBOP > LastGPUCycles ? Event.GPUTimestampBOP - LastGPUCycles : 0;
1656 Вызывает AccumulateTime(Busy, 0, 0)
1657 Записывает в LastGPUCycles значение FMath::Max(LastGPUCycles, Event.GPUTimestampBOP)
1659 Ветка препроцессора — #if HAS_GPU_STATS
1660   Объявляет — UE::RHI::GPUProfiler::FGPUStat* GPUStat = Event.Breadcrumb->GPUStat;
1661   Если (GPUStat != nullptr)
1664     Объявляет — int32 RefCount = --ActiveStats.FindChecked(GPUStat);
1665     Если (RefCount == 0)
1667       Вызывает ActiveStats.FindAndRemoveChecked(GPUStat)
1670     Вызывает check(ActiveStatsStack.Last() == GPUStat)
1671     Вызывает ActiveStatsStack.RemoveAt(ActiveStatsStack.Num() - 1, EAllowShrinking::No)
1673     Если (GPUStat->DrawStatsCategory)
1675       Вызывает check(DrawStatsStack.Last() == GPUStat->DrawStatsCategory)
1676       Вызывает DrawStatsStack.RemoveAt(DrawStatsStack.Num() - 1, EAllowShrinking::No)
1681 Вызывает Event.Breadcrumb->TraceEndGPU(Queue.Value, Event.GPUTimestampBOP)
1683 Ветка препроцессора — #if WITH_PROFILEGPU
1684   Если (Profile.bProfileFrame)
1686     Вызывает Profile.PopNode()
```

<a id="sym-1513440"></a>

## UE::RHI::GPUProfiler::FGPUProfiler::FQueueState::Stats

Source/Runtime/RHI/Private/GPUProfiler.cpp, строка 1692 · function

```
void UE::RHI::GPUProfiler::FGPUProfiler::FQueueState::Stats(FEvent::FStats const & Event)
```

AST · строки 1692–1709

```
1694 Ветка препроцессора — #if WITH_PROFILEGPU
1695   Если (Profile.Current)
1697     Обновляет Profile.Current->Exclusive операцией += с Event
1699     Цикл — for (FNode* Node = Profile.Current; Node; Node = Node->Parent)
1701       Обновляет Node->Inclusive операцией += с Event
1706 Вызывает QueueFrameState.DrawStats.AddStats(Event, DrawStatsStack.Last())
1708 Вызывает FGpuProfilerTrace::Stats(Queue.Value, Event.NumDraws, Event.NumPrimitives)
```

<a id="sym-1513441"></a>

## UE::RHI::GPUProfiler::FGPUProfiler::FQueueState::Wait

Source/Runtime/RHI/Private/GPUProfiler.cpp, строка 1711 · function

```
void UE::RHI::GPUProfiler::FGPUProfiler::FQueueState::Wait(FResolvedWait const & ResolvedWait,const FEvent::FWaitFence & WaitFence)
```

AST · строки 1711–1734

```
1714 Объявляет — uint64 Idle = ResolvedWait.CPUTimestamp > LastGPUCycles ? ResolvedWait.CPUTimestamp - LastGPUCycles : 0;
1718 Объявляет — uint64 WaitStart = FMath::Max(ResolvedWait.CPUTimestamp, LastGPUCycles);
1720 Вызывает FGpuProfilerTrace::WaitFence(Queue.Value, ResolvedWait.GPUTimestampTOP, WaitFence.Queue.Value, WaitFence.Value)
1723 Объявляет — uint64 Wait = 0;
1724 Если (ResolvedWait.GPUTimestampTOP > WaitStart)
1726   Записывает в Wait значение ResolvedWait.GPUTimestampTOP - WaitStart
1727   Вызывает FGpuProfilerTrace::TraceWait(Queue.Value, WaitStart, ResolvedWait.GPUTimestampTOP)
1731 Записывает в LastGPUCycles значение ResolvedWait.GPUTimestampTOP
1733 Вызывает AccumulateTime(0, Wait, Idle)
```

<a id="sym-1513442"></a>

## UE::RHI::GPUProfiler::FGPUProfiler::FQueueState::TrimSignals

Source/Runtime/RHI/Private/GPUProfiler.cpp, строка 1736 · function

```
void UE::RHI::GPUProfiler::FGPUProfiler::FQueueState::TrimSignals(uint64 CPUTimestamp)
```

AST · строки 1736–1744

```
1739 Объявляет — int32 Index = Algo::LowerBoundBy(Signals, CPUTimestamp, [](FResolvedSignal const& Signal) { return Signal.GPUTimestampBOP; });
1740 Если (Index >= 0)
1742   Вызывает Signals.RemoveAt(0, Index, EAllowShrinking::No)
```

<a id="sym-1513443"></a>

## UE::RHI::GPUProfiler::FGPUProfiler::FQueueState::TrimSignals::__anonb64fbb341302

Source/Runtime/RHI/Private/GPUProfiler.cpp, строка 1739 · function

```
UE::RHI::GPUProfiler::FGPUProfiler::FQueueState::TrimSignals::__anonb64fbb341302(FResolvedSignal const& Signal)
```

Лямбда AST · строки 1739–1739

```
1739 Захват лямбды — []
1739 Возвращает Signal.GPUTimestampBOP
```

<a id="sym-1513444"></a>

## UE::RHI::GPUProfiler::FGPUProfiler::FQueueState::FrameTime

Source/Runtime/RHI/Private/GPUProfiler.cpp, строка 1746 · function

```
void UE::RHI::GPUProfiler::FGPUProfiler::FQueueState::FrameTime(uint64 TotalGPUTime)
```

Выполняет присваивание QueueFrameState.TotalBusyCycles из TotalGPUTime. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1746–1749

```
1748 Записывает в QueueFrameState.TotalBusyCycles значение TotalGPUTime
```

<a id="sym-1513445"></a>

## UE::RHI::GPUProfiler::FGPUProfiler::FQueueState::FrameBoundary

Source/Runtime/RHI/Private/GPUProfiler.cpp, строка 1751 · function

```
void UE::RHI::GPUProfiler::FGPUProfiler::FQueueState::FrameBoundary(FEvent::FFrameBoundary const & Event,FFrameState & FrameState)
```

AST · строки 1751–1802

```
1753 Вызывает check(!bBusy)
1754 Записывает в QueueFrameState.CPUFrameBoundary значение Event.CPUTimestamp
1756 Вызывает FGpuProfilerTrace::FrameBoundary(Queue.Value, Event.FrameNumber)
1758 Ветка препроцессора — #if WITH_PROFILEGPU
1759   Если (Profile.bProfileFrame)
1761     Вызывает Profile.LogTree(*this, Event.FrameNumber)
1762     Записывает в Profile значение {}
1766 Вызывает FrameState.Emplace(Queue, MoveTemp(QueueFrameState))
1768 Ветка препроцессора — #if WITH_RHI_BREADCRUMBS
1771   Перебор — for (auto& [GPUStat, RefCount] : ActiveStats)
1773     Вызывает QueueFrameState.Stats.FindOrAdd(GPUStat)
1777 Ветка препроцессора — #if WITH_PROFILEGPU
1778   Если (Event.bProfileNextFrame)
1780     Записывает в Profile.bProfileFrame значение true
1783     Вызывает Profile.PushNode(TEXT("<root>"))
1785     Ветка препроцессора — #if WITH_RHI_BREADCRUMBS
1786       Объявляет — auto Recurse = [&](auto& Recurse, FRHIBreadcrumbNode* Current) -> void { if (!Current) { return; } Recurse(Recurse, Current->GetParent()); FRHIBreadcrumb::FBuffer Buffer; Profile.PushNode(Current->GetTCHAR(Buffer)); };
1798       Вызывает Recurse(Recurse, Event.Breadcrumb)
```

<a id="sym-1513446"></a>

## UE::RHI::GPUProfiler::FGPUProfiler::FQueueState::FrameBoundary::__anonb64fbb341402

Source/Runtime/RHI/Private/GPUProfiler.cpp, строка 1787 · function

```
void UE::RHI::GPUProfiler::FGPUProfiler::FQueueState::FrameBoundary::__anonb64fbb341402(auto& Recurse, FRHIBreadcrumbNode* Current)
```

Лямбда AST · строки 1787–1797

```
1786 Захват лямбды — [&]
1788 Если (!Current)
1790   Завершает вызов без значения
1793 Вызывает Recurse(Recurse, Current->GetParent())
1795 Объявляет — FRHIBreadcrumb::FBuffer Buffer;
1796 Вызывает Profile.PushNode(Current->GetTCHAR(Buffer))
```

<a id="sym-1513447"></a>

## UE::RHI::GPUProfiler::FGPUProfiler::ResolveWait

Source/Runtime/RHI/Private/GPUProfiler.cpp, строка 1812 · function

```
TOptional<FResolvedWait> UE::RHI::GPUProfiler::FGPUProfiler::ResolveWait(FQueueState & LocalQueue,FEvent::FWaitFence const & WaitFenceEvent)
```

AST · строки 1812–1855

```
1814 Объявляет — FQueueState const& RemoteQueue = static_cast<FQueueState const&>(*QueueStates.FindChecked(WaitFenceEvent.Queue));
1816 Если (RemoteQueue.MaxSignal.Value < WaitFenceEvent.Value)
1819   Возвращает {}
1821 Иначе
1825   Объявляет — FResolvedWait Result;
1826   Записывает в Result.CPUTimestamp значение WaitFenceEvent.CPUTimestamp
1834   Записывает в Result.GPUTimestampTOP значение FMath::Max(WaitFenceEvent.CPUTimestamp, LocalQueue.LastGPUCycles)
1838   Объявляет — int32 Index = Algo::LowerBoundBy(RemoteQueue.Signals, WaitFenceEvent.Value, [](FResolvedSignal const& Signal) { return Signal.Value; });
1839   Если (RemoteQueue.Signals.IsValidIndex(Index))
1841     Объявляет — FResolvedSignal const& Signal = RemoteQueue.Signals[Index];
1847     Если (!(Index == 0 && WaitFenceEvent.Value < Signal.Value))
1849       Записывает в Result.GPUTimestampTOP значение FMath::Max(Result.GPUTimestampTOP, Signal.GPUTimestampBOP)
1853   Возвращает Result
```

<a id="sym-1513448"></a>

## UE::RHI::GPUProfiler::FGPUProfiler::ResolveWait::__anonb64fbb341502

Source/Runtime/RHI/Private/GPUProfiler.cpp, строка 1838 · function

```
UE::RHI::GPUProfiler::FGPUProfiler::ResolveWait::__anonb64fbb341502(FResolvedSignal const& Signal)
```

Лямбда AST · строки 1838–1838

```
1838 Захват лямбды — []
1838 Возвращает Signal.Value
```

<a id="sym-1513449"></a>

## UE::RHI::GPUProfiler::FGPUProfiler::InitializeQueues

Source/Runtime/RHI/Private/GPUProfiler.cpp, строка 1857 · function

```
void UE::RHI::GPUProfiler::FGPUProfiler::InitializeQueues(TConstArrayView<FQueue> Queues)
```

AST · строки 1857–1869

```
1859 Вызывает FGpuProfilerTrace::Initialize()
1861 Перебор — for (FQueue Queue : Queues)
1863   Объявляет — TUniquePtr<FQueueState>& Ptr = QueueStates.FindOrAdd(Queue);
1864   Если (!Ptr.IsValid())
1866     Записывает в Ptr значение MakeUnique<FQueueState>(Queue)
```

<a id="sym-1513450"></a>

## UE::RHI::GPUProfiler::FGPUProfiler::ProcessQueue

Source/Runtime/RHI/Private/GPUProfiler.cpp, строка 1871 · function

```
bool UE::RHI::GPUProfiler::FGPUProfiler::ProcessQueue(FQueueState & QueueState)
```

AST · строки 1871–2005

```
1873 Объявляет — bool bProgress = false;
1875 Если (FGpuProfilerTrace::IsAvailable() && !QueueState.bWasTraced)
1877   Вызывает FGpuProfilerTrace::InitializeQueue(QueueState.Queue.Value, QueueState.Queue.GetTypeString())
1878   Записывает в QueueState.bWasTraced значение true
1881 Цикл с условием — while (FEvent const* Event = QueueState.EventStream.Peek())
1883   Выбор ветви — switch (Event->GetType())
1885     Ветка FEvent::EType::BeginWork
1887       Вызывает check(!QueueState.bBusy)
1888       Записывает в QueueState.bBusy значение true
1889       Вызывает QueueState.BeginWork(Event->Value.Get<FEvent::FBeginWork>())
1891       Выходит из ближайшего цикла или switch — break;
1893     Ветка FEvent::EType::EndWork
1895       Вызывает check(QueueState.bBusy)
1896       Записывает в QueueState.bBusy значение false
1897       Вызывает QueueState.EndWork(Event->Value.Get<FEvent::FEndWork>())
1899       Выходит из ближайшего цикла или switch — break;
1901     Ветка препроцессора — #if WITH_RHI_BREADCRUMBS
1902       Ветка FEvent::EType::BeginBreadcrumb
1904         Вызывает check(QueueState.bBusy)
1905         Вызывает QueueState.BeginBreadcrumb(Event->Value.Get<FEvent::FBeginBreadcrumb>())
1907         Выходит из ближайшего цикла или switch — break;
1909       Ветка FEvent::EType::EndBreadcrumb
1911         Вызывает check(QueueState.bBusy)
1912         Вызывает QueueState.EndBreadcrumb(Event->Value.Get<FEvent::FEndBreadcrumb>())
1914         Выходит из ближайшего цикла или switch — break;
1917     Ветка FEvent::EType::Stats
1919       Вызывает check(QueueState.bBusy)
1920       Вызывает QueueState.Stats(Event->Value.Get<FEvent::FStats>())
1922       Выходит из ближайшего цикла или switch — break;
1924     Ветка FEvent::EType::SignalFence
1926       Вызывает check(!QueueState.bBusy)
1927       Вызывает QueueState.ResolveSignal(Event->Value.Get<FEvent::FSignalFence>())
1929       Выходит из ближайшего цикла или switch — break;
1931     Ветка FEvent::EType::WaitFence
1933       Вызывает check(!QueueState.bBusy)
1934       Объявляет — const FEvent::FWaitFence& WaitFence= Event->Value.Get<FEvent::FWaitFence>();
1935       Объявляет — TOptional<FResolvedWait> ResolvedWait = ResolveWait(QueueState, Event->Value.Get<FEvent::FWaitFence>());
1937       Если (!ResolvedWait.IsSet())
1940         Возвращает bProgress
1943       Вызывает QueueState.Wait(*ResolvedWait, WaitFence)
1945       Выходит из ближайшего цикла или switch — break;
1947     Ветка FEvent::EType::FrameTime
1949       Объявляет — const FEvent::FFrameTime& FrameTime = Event->Value.Get<FEvent::FFrameTime>();
1950       Вызывает QueueState.FrameTime(FrameTime.TotalGPUTime)
1952       Выходит из ближайшего цикла или switch — break;
1954     Ветка FEvent::EType::FrameBoundary
1956       Объявляет — FEvent::FFrameBoundary const& FrameBoundary = Event->Value.Get<FEvent::FFrameBoundary>();
1957       Объявляет — FFrameState& FrameState = Frames.FindOrAdd(FrameBoundary.FrameNumber);
1959       Ветка препроцессора — #if STATS
1960         Записывает в FrameState.StatsFrame значение FrameBoundary.bStatsFrameSet ? FrameBoundary.StatsFrame : TOptional<int64>()
1965       Ветка препроцессора — #if WITH_PROFILEGPU
1966         Если (QueueState.Profile.bProfileFrame)
1968           Операция — IsProfilingRefCount--
1972       Вызывает QueueState.FrameBoundary(FrameBoundary, FrameState)
1974       Если (FrameState.Num() == QueueStates.Num())
1978         Объявляет — uint64 MinFrameBoundary = TNumericLimits<uint64>::Max();
1979         Перебор — for (auto& [Queue, QueueFrameState] : FrameState)
1981           Записывает в MinFrameBoundary значение FMath::Min(MinFrameBoundary, QueueFrameState.CPUFrameBoundary)
1984         Перебор — for (auto& [Queue, LocalQueueState] : QueueStates)
1986           Вызывает LocalQueueState.Get()->TrimSignals(MinFrameBoundary)
1992         Вызывает ProcessFrame(FrameState)
1994         Вызывает Frames.Remove(FrameBoundary.FrameNumber)
1997       Выходит из ближайшего цикла или switch — break;
2000   Вызывает QueueState.EventStream.Pop()
2001   Записывает в bProgress значение true
2004 Возвращает bProgress
```

<a id="sym-1513451"></a>

## UE::RHI::GPUProfiler::FGPUProfiler::ProcessFrame

Source/Runtime/RHI/Private/GPUProfiler.cpp, строка 2007 · function

```
void UE::RHI::GPUProfiler::FGPUProfiler::ProcessFrame(FFrameState & FrameState)
```

AST с фрагментами · строки 2007–2154

```
2009 Ветка препроцессора — #if STATS
2010   Объявляет — FEndOfPipeStats* Stats = FEndOfPipeStats::Get();
2011   Если (FrameState.StatsFrame.IsSet())
2013     Вызывает Stats->AddMessage(FStatConstants::AdvanceFrame.GetEncodedName(), EStatOperation::AdvanceFrameEventEndOfPipe, *FrameState.StatsFrame)
2017 Ветка препроцессора — #if CSV_PROFILER_STATS
2018   Объявляет — const bool bCsvStatsEnabled = !!CVarGPUCsvStatsEnabled.GetValueOnAnyThread();
2019   Объявляет — FCsvProfiler* CsvProfiler = FCsvProfiler::Get();
2020   Вызывает CsvProfiler->BeginFrameEOP()
2023 Ветка препроцессора — #if HAS_GPU_STATS
2024   Объявляет — FRHIDrawStatsCategory::FManager::FDrawCounts DrawCounts;
2028 Объявляет — FEvent::FStats Total = {};
2029 Объявляет — TStaticArray<FEvent::FStats, FQueueDrawStats::NumCategories> TotalPerCategory { InPlace };
2030 Объявляет — TStaticArray<FEvent::FStats, MAX_NUM_GPUS> TotalPerGPU { InPlace };
2032 Объявляет — TOptional<uint64> MaxQueueBusyCycles;
2034 Ветка препроцессора — #if WITH_RHI_BREADCRUMBS && HAS_GPU_STATS
2037   Объявляет — TSet<FGPUStat*> StatsToDelete;
2040 Перебор — for (auto const& [Queue, QueueFrameState] : FrameState)
2042   Ветка препроцессора — #if WITH_RHI_BREADCRUMBS && HAS_GPU_STATS
2044     Перебор — for (auto const& [GPUStat, StatState] : QueueFrameState.Stats)
2046       Вызывает StatState.EmitResults(Queue, *GPUStat, StatsToDelete #if STATS , Stats #endif #if CSV_PROFILER_STATS , bCsvStatsEnabled ? CsvProfiler : nullptr #endif )
2058   Ветка препроцессора — #if HAS_GPU_STATS
2059     Вызывает QueueFrameState.WholeQueueStat.EmitResults(Queue, GPUStat_Total, StatsToDelete #if STATS , Stats #endif #if CSV_PROFILER_STATS , bCsvStatsEnabled ? CsvProfiler : nullptr #endif )
2069   Если (QueueFrameState.TotalBusyCycles.IsSet())
2071     Объявляет — uint64 CurrentMax = MaxQueueBusyCycles ? *MaxQueueBusyCycles : 0;
2072     Записывает в MaxQueueBusyCycles значение FMath::Max(CurrentMax, *QueueFrameState.TotalBusyCycles)
2075   Цикл — for (int32 CategoryIndex = 0; CategoryIndex < FQueueDrawStats::NumCategories; ++CategoryIndex)
2077     Объявляет — FEvent::FStats const& Category = QueueFrameState.DrawStats.Categories[CategoryIndex];
2078     Обновляет TotalPerCategory[CategoryIndex] операцией += с Category
2079     Обновляет TotalPerGPU[Queue.GPU] операцией += с Category
2080     Обновляет Total операцией += с Category
2082     Ветка препроцессора — #if HAS_GPU_STATS
2083       Если (CategoryIndex < DrawCounts.Num())
2085         Обновляет DrawCounts[CategoryIndex][Queue.GPU] операцией += с Category.NumDraws
2091 Ветка препроцессора — #if WITH_RHI_BREADCRUMBS && HAS_GPU_STATS
2092   Перебор — for (FGPUStat* Stat : StatsToDelete)
2094     Операция — delete Stat
2096   Вызывает StatsToDelete.Reset()
2099 Цикл — for (uint32 GPUIndex = 0; GPUIndex < GNumExplicitGPUsForRendering; ++GPUIndex)
2101   Записывает в GNumDrawCallsRHI [GPUIndex] значение TotalPerGPU[GPUIndex].NumDraws
2102   Записывает в GNumPrimitivesDrawnRHI[GPUIndex] значение TotalPerGPU[GPUIndex].NumPrimitives
2105 Ветка препроцессора — #if CSV_PROFILER_STATS
2107   Вызывает CsvProfiler->RecordEndOfPipeCustomStat("DrawCalls" , CSV_CATEGORY_INDEX(RHI), Total.NumDraws , ECsvCustomStatOp::Set)
2108   Вызывает CsvProfiler->RecordEndOfPipeCustomStat("PrimitivesDrawn", CSV_CATEGORY_INDEX(RHI), Total.NumPrimitives, ECsvCustomStatOp::Set)
2111 Ветка препроцессора — #if HAS_GPU_STATS
2113   Объявляет — FRHIDrawStatsCategory::FManager& Manager = FRHIDrawStatsCategory::GetManager();
2114   Вызывает Manager.AccumulateFrameStats(DrawCounts)
2116   Ветка препроцессора — #if STATS
2117     Вызывает Stats->AddMessage(GET_STATFNAME(STAT_RHIDraws ), EStatOperation::Set, int64(Total.NumDraws ))
2118     Вызывает Stats->AddMessage(GET_STATFNAME(STAT_RHIDispatches), EStatOperation::Set, int64(Total.NumDispatches))
2119     Вызывает Stats->AddMessage(GET_STATFNAME(STAT_RHIPrimitives), EStatOperation::Set, int64(Total.NumPrimitives))
2120     Вызывает Stats->AddMessage(GET_STATFNAME(STAT_RHIVertices ), EStatOperation::Set, int64(Total.NumVertices ))
2123   Ветка препроцессора — #if CSV_PROFILER_STATS
2124     Цикл — for (int32 CategoryIndex = 0; CategoryIndex < Manager.NumCategory; ++CategoryIndex)
2126       Вызывает FCsvProfiler::RecordCustomStat(Manager.Array[CategoryIndex]->Name, CSV_CATEGORY_INDEX(DrawCall), int32(TotalPerCategory[CategoryIndex].NumDraws), ECsvCustomStatOp::Set)
2132 Если (MaxQueueBusyCycles.IsSet())
2135   Вызывает GRHIGPUFrameTimeHistory.PushFrameCycles(1.0 / FPlatformTime::GetSecondsPerCycle64(), *MaxQueueBusyCycles)
2137 Иначе
2140   Объявляет — TArray<FTimestampStream::FState, TInlineAllocator<GetRHIPipelineCount() * MAX_NUM_GPUS>> StreamPointers;
2141   Перебор — for (auto const& [Queue, QueueFrameState] : FrameState)
2143     Вызывает StreamPointers.Emplace(QueueFrameState.Timestamps)
2145   Объявляет — uint64 WholeFrameUnion = FTimestampStream::ComputeUnion(StreamPointers);
2148   Вызывает GRHIGPUFrameTimeHistory.PushFrameCycles(1.0 / FPlatformTime::GetSecondsPerCycle64(), WholeFrameUnion)
2151 Ветка препроцессора — #if STATS
2152   Вызывает Stats->Flush()
```

<a id="sym-1513452"></a>

## UE::RHI::GPUProfiler::FGPUProfiler::ProcessAllQueues

Source/Runtime/RHI/Private/GPUProfiler.cpp, строка 2156 · function

```
void UE::RHI::GPUProfiler::FGPUProfiler::ProcessAllQueues()
```

AST · строки 2156–2168

```
2159 Объявляет — bool bProgress;
2160 Тело цикла — do
2162   Записывает в bProgress значение false
2163   Перебор — for (auto& [Queue, QueueState] : QueueStates)
2165     Обновляет bProgress операцией |= с ProcessQueue(*QueueState.Get())
2160 Условие продолжения — (bProgress)
```

<a id="sym-1513453"></a>

## UE::RHI::GPUProfiler::FGPUProfiler::ProcessEvents

Source/Runtime/RHI/Private/GPUProfiler.cpp, строка 2170 · function

```
void UE::RHI::GPUProfiler::FGPUProfiler::ProcessEvents(TArrayView<FEventStream> EventStreams)
```

AST · строки 2170–2182

```
2172 Перебор — for (FEventStream& Stream : EventStreams)
2174   Если (!Stream.IsEmpty())
2176     Объявляет — FQueueState& QueueState = *QueueStates.FindChecked(Stream.Queue);
2177     Вызывает QueueState.EventStream.Append(MoveTemp(Stream))
2181 Вызывает ProcessAllQueues()
```

<a id="sym-1513454"></a>

## UE::RHI::GPUProfiler::ProcessEvents

Source/Runtime/RHI/Private/GPUProfiler.cpp, строка 2186 · function

```
void UE::RHI::GPUProfiler::ProcessEvents(TArrayView<FEventStream> EventStreams)
```

AST · строки 2186–2190

```
2188 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UE::RHI::GPUProfiler::ProcessEvents)
2189 Вызывает GGPUProfiler.ProcessEvents(EventStreams)
```

<a id="sym-1513455"></a>

## UE::RHI::GPUProfiler::InitializeQueues

Source/Runtime/RHI/Private/GPUProfiler.cpp, строка 2192 · function

```
void UE::RHI::GPUProfiler::InitializeQueues(TConstArrayView<FQueue> Queues)
```

Передаёт управление GGPUProfiler.InitializeQueues с аргументами Queues. Сам вызов записан как отдельная инструкция.

AST · строки 2192–2195

```
2194 Вызывает GGPUProfiler.InitializeQueues(Queues)
```

<a id="sym-1513456"></a>

## UE::RHI::GPUProfiler::__anonb64fbb341602

Source/Runtime/RHI/Private/GPUProfiler.cpp, строка 2202 · function

```
UE::RHI::GPUProfiler::__anonb64fbb341602(const TArray<FString>& Args)
```

Лямбда AST · строки 2202–2205

```
2201 Захват лямбды — []
2203 Обновляет GGPUProfiler.IsProfilingRefCount операцией += с GGPUProfiler.QueueStates.Num()
2204 Операция — GGPUProfiler.TriggerProfileRefCount++
```

<a id="sym-1513457"></a>

## UE::RHI::GPUProfiler::IsProfiling

Source/Runtime/RHI/Private/GPUProfiler.cpp, строка 2208 · function

```
bool UE::RHI::GPUProfiler::IsProfiling()
```

AST · строки 2208–2215

```
2210 Ветка препроцессора — #if WITH_PROFILEGPU
2211   Возвращает GGPUProfiler.IsProfilingRefCount > 0
2212   Ветка препроцессора — #else
2213     Возвращает false
```

<a id="sym-1513458"></a>

## UE::RHI::GPUProfiler::ShouldProfileNextFrame

Source/Runtime/RHI/Private/GPUProfiler.cpp, строка 2217 · function

```
bool UE::RHI::GPUProfiler::ShouldProfileNextFrame()
```

AST · строки 2217–2228

```
2219 Ветка препроцессора — #if WITH_PROFILEGPU
2220   Если (GGPUProfiler.TriggerProfileRefCount > 0)
2222     Операция — GGPUProfiler.TriggerProfileRefCount--
2223     Возвращает true
2227 Возвращает false
```

<a id="sym-1513459"></a>

## FRHIGPUFrameTimeHistory::FState::PopFrameCycles

Source/Runtime/RHI/Private/GPUProfiler.cpp, строка 2233 · function

```
FRHIGPUFrameTimeHistory::EResult FRHIGPUFrameTimeHistory::FState::PopFrameCycles(uint64 & OutCycles64)
```

Возвращает результат GRHIGPUFrameTimeHistory.PopFrameCycles с аргументами *this, OutCycles64. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2233–2236

```
2235 Возвращает GRHIGPUFrameTimeHistory.PopFrameCycles(*this, OutCycles64)
```

<a id="sym-1513460"></a>

## FRHIGPUFrameTimeHistory::PopFrameCycles

Source/Runtime/RHI/Private/GPUProfiler.cpp, строка 2238 · function

```
FRHIGPUFrameTimeHistory::EResult FRHIGPUFrameTimeHistory::PopFrameCycles(FState & State,uint64 & OutCycles64)
```

AST · строки 2238–2263

```
2240 Объявляет — FScopeLock Lock(&CS);
2242 Если (State.NextIndex == NextIndex)
2244   Записывает в OutCycles64 значение 0
2245   Возвращает EResult::Empty
2247 Иначе
2249   Объявляет — uint64 MinHistoryIndex = NextIndex >= MaxLength ? NextIndex - MaxLength : 0;
2251   Если (State.NextIndex < MinHistoryIndex)
2253     Записывает в State.NextIndex значение MinHistoryIndex
2254     Записывает в OutCycles64 значение History[State.NextIndex++ % MaxLength]
2255     Возвращает EResult::Disjoint
2257   Иначе
2259     Записывает в OutCycles64 значение History[State.NextIndex++ % MaxLength]
2260     Возвращает EResult::Ok
```

<a id="sym-1513461"></a>

## FRHIGPUFrameTimeHistory::PushFrameCycles

Source/Runtime/RHI/Private/GPUProfiler.cpp, строка 2267 · function

```
void FRHIGPUFrameTimeHistory::PushFrameCycles(double GPUFrequency,uint64 GPUCycles)
```

AST · строки 2267–2279

```
2269 Объявляет — double Seconds = double(GPUCycles) / GPUFrequency;
2270 Объявляет — double Cycles32 = Seconds / FPlatformTime::GetSecondsPerCycle();
2271 Объявляет — double Cycles64 = Seconds / FPlatformTime::GetSecondsPerCycle64();
2274 Объявляет — FScopeLock Lock(&CS);
2275 Записывает в History[NextIndex++ % MaxLength] значение uint64(Cycles64)
2278 Вызывает FPlatformAtomics::InterlockedExchange(reinterpret_cast<volatile int32*>(&GGPUFrameTime), int32(Cycles32))
```

<a id="sym-1513462"></a>

## RHIGetGPUFrameCycles

Source/Runtime/RHI/Private/GPUProfiler.cpp, строка 2281 · function

```
uint32 RHIGetGPUFrameCycles(uint32 GPUIndex)
```

AST · строки 2281–2284

```
2283 Возвращает (uint32)FPlatformAtomics::AtomicRead(reinterpret_cast<volatile int32*>(&GGPUFrameTime))
```

<a id="sym-1513463"></a>

## UE::RHI::GPUProfiler::UE_TRACE_EVENT_FIELD

Source/Runtime/RHI/Private/GpuProfilerTrace.cpp, строка 27 · function

```
GpuProfiler,Init,NoSync|Important UE::RHI::GPUProfiler::UE_TRACE_EVENT_FIELD(uint8,Version)
```

Возвращает результат UE_TRACE_CHANNELEXPR_IS_ENABLED с аргументами GpuChannel. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 27–104

```
103 Возвращает UE_TRACE_CHANNELEXPR_IS_ENABLED(GpuChannel)
```

<a id="sym-1513464"></a>

## UE::RHI::GPUProfiler::FGpuProfilerTrace::Initialize

Source/Runtime/RHI/Private/GpuProfilerTrace.cpp, строка 106 · function

```
void UE::RHI::GPUProfiler::FGpuProfilerTrace::Initialize()
```

AST · строки 106–117

```
108 Объявляет — static bool bInitialized = false;
109 Вызывает ensure(!bInitialized)
111 Объявляет — constexpr uint8 Version = 2;
113 Операция — UE_TRACE_LOG(GpuProfiler, Init, GpuChannel) << Init.Version(Version)
116 Записывает в bInitialized значение true
```

<a id="sym-1513465"></a>

## UE::RHI::GPUProfiler::FGpuProfilerTrace::InitializeQueue

Source/Runtime/RHI/Private/GpuProfilerTrace.cpp, строка 119 · function

```
void UE::RHI::GPUProfiler::FGpuProfilerTrace::InitializeQueue(uint32 QueueId,const TCHAR * Name)
```

AST · строки 119–125

```
121 Объявляет — FStringView TypeString(Name);
122 Операция — UE_TRACE_LOG(GpuProfiler, QueueSpec, GpuChannel, TypeString.Len() * sizeof(TCHAR)) << QueueSpec.QueueId(QueueId) << QueueSpec.TypeString(TypeString.GetData(), TypeString.Len())
```

<a id="sym-1513466"></a>

## UE::RHI::GPUProfiler::FGpuProfilerTrace::FrameBoundary

Source/Runtime/RHI/Private/GpuProfilerTrace.cpp, строка 127 · function

```
void UE::RHI::GPUProfiler::FGpuProfilerTrace::FrameBoundary(uint32 QueueId,uint32 FrameId)
```

AST · строки 127–132

```
129 Операция — UE_TRACE_LOG(GpuProfiler, EventFrameBoundary, GpuChannel) << EventFrameBoundary.QueueId(QueueId) << EventFrameBoundary.FrameNumber(FrameId)
```

<a id="sym-1513467"></a>

## UE::RHI::GPUProfiler::FGpuProfilerTrace::BeginWork

Source/Runtime/RHI/Private/GpuProfilerTrace.cpp, строка 134 · function

```
void UE::RHI::GPUProfiler::FGpuProfilerTrace::BeginWork(uint32 QueueId,uint64 GPUTimestampTOP,uint64 CPUTimestamp)
```

AST · строки 134–140

```
136 Операция — UE_TRACE_LOG(GpuProfiler, EventBeginWork, GpuChannel) << EventBeginWork.QueueId(QueueId) << EventBeginWork.GPUTimestampTOP(GPUTimestampTOP) << EventBeginWork.CPUTimestamp(CPUTimestamp)
```

<a id="sym-1513468"></a>

## UE::RHI::GPUProfiler::FGpuProfilerTrace::EndWork

Source/Runtime/RHI/Private/GpuProfilerTrace.cpp, строка 142 · function

```
void UE::RHI::GPUProfiler::FGpuProfilerTrace::EndWork(uint32 QueueId,uint64 GPUTimestampBOP)
```

AST · строки 142–147

```
144 Операция — UE_TRACE_LOG(GpuProfiler, EventEndWork, GpuChannel) << EventEndWork.QueueId(QueueId) << EventEndWork.GPUTimestampBOP(GPUTimestampBOP)
```

<a id="sym-1513469"></a>

## UE::RHI::GPUProfiler::FGpuProfilerTrace::TraceWait

Source/Runtime/RHI/Private/GpuProfilerTrace.cpp, строка 149 · function

```
void UE::RHI::GPUProfiler::FGpuProfilerTrace::TraceWait(uint32 QueueId,uint64 StartTime,uint64 EndTime)
```

AST · строки 149–155

```
151 Операция — UE_TRACE_LOG(GpuProfiler, EventWait, GpuChannel) << EventWait.QueueId(QueueId) << EventWait.StartTime(StartTime) << EventWait.EndTime(EndTime)
```

<a id="sym-1513470"></a>

## UE::RHI::GPUProfiler::FGpuProfilerTrace::Stats

Source/Runtime/RHI/Private/GpuProfilerTrace.cpp, строка 157 · function

```
void UE::RHI::GPUProfiler::FGpuProfilerTrace::Stats(uint32 QueueId,uint32 NumDraws,uint32 NumPrimitives)
```

AST · строки 157–163

```
159 Операция — UE_TRACE_LOG(GpuProfiler, EventStats, GpuChannel) << EventStats.QueueId(QueueId) << EventStats.NumDraws(NumDraws) << EventStats.NumPrimitives(NumPrimitives)
```

<a id="sym-1513471"></a>

## UE::RHI::GPUProfiler::FGpuProfilerTrace::SignalFence

Source/Runtime/RHI/Private/GpuProfilerTrace.cpp, строка 165 · function

```
void UE::RHI::GPUProfiler::FGpuProfilerTrace::SignalFence(uint32 QueueId,uint64 ResolvedTimestamp,uint64 Value)
```

AST · строки 165–171

```
167 Операция — UE_TRACE_LOG(GpuProfiler, SignalFence, GpuChannel) << SignalFence.QueueId(QueueId) << SignalFence.CPUTimestamp(ResolvedTimestamp) << SignalFence.Value(Value)
```

<a id="sym-1513472"></a>

## UE::RHI::GPUProfiler::FGpuProfilerTrace::WaitFence

Source/Runtime/RHI/Private/GpuProfilerTrace.cpp, строка 173 · function

```
void UE::RHI::GPUProfiler::FGpuProfilerTrace::WaitFence(uint32 QueueId,uint64 ResolvedTimestamp,uint32 QueueToWaitForId,uint64 Value)
```

AST · строки 173–180

```
175 Операция — UE_TRACE_LOG(GpuProfiler, WaitFence, GpuChannel) << WaitFence.QueueId(QueueId) << WaitFence.CPUTimestamp(ResolvedTimestamp) << WaitFence.QueueToWaitForId(QueueToWaitForId) << WaitFence.Value(Value)
```

<a id="sym-1513473"></a>

## UE::RHI::GPUProfiler::FGpuProfilerTrace::InternalBreadcrumbSpec

Source/Runtime/RHI/Private/GpuProfilerTrace.cpp, строка 184 · function

```
uint32 UE::RHI::GPUProfiler::FGpuProfilerTrace::InternalBreadcrumbSpec(const TCHAR * StaticName,const TCHAR * NameFormat,const TArray<uint8> & FieldNames)
```

AST · строки 184–205

```
186 Если (!FGpuProfilerTrace::IsAvailable())
188   Возвращает 0
191 Объявляет — uint32 SpecId = NextSpecId.fetch_add(1);
193 Объявляет — uint32 DataSize = FCString::Strlen(StaticName) * sizeof(TCHAR);
194 Обновляет DataSize операцией += с FCString::Strlen(NameFormat) * sizeof(TCHAR)
195 Обновляет DataSize операцией += с FieldNames.Num() * sizeof(uint8)
197 Ветка препроцессора — #if WITH_RHI_BREADCRUMBS
198   Операция — UE_TRACE_LOG(GpuProfiler, EventBreadcrumbSpec, GpuChannel, DataSize) << EventBreadcrumbSpec.SpecId(SpecId) << EventBreadcrumbSpec.StaticName(StaticName) << EventBreadcrumbSpec.NameFormat(NameFormat) << EventBreadcrumbSpec.FieldNames(FieldNames.GetData(), FieldNames.Num())
204 Возвращает SpecId
```

<a id="sym-1513474"></a>

## UE::RHI::GPUProfiler::FGpuProfilerTrace::BeginBreadcrumb

Source/Runtime/RHI/Private/GpuProfilerTrace.cpp, строка 207 · function

```
void UE::RHI::GPUProfiler::FGpuProfilerTrace::BeginBreadcrumb(uint32 SpecId,uint32 QueueId,uint64 GPUTimestampTOP,const TArray<uint8> & CborData)
```

AST · строки 207–216

```
209 Ветка препроцессора — #if WITH_RHI_BREADCRUMBS
210   Операция — UE_TRACE_LOG(GpuProfiler, EventBeginBreadcrumb, GpuChannel) << EventBeginBreadcrumb.SpecId(SpecId) << EventBeginBreadcrumb.QueueId(QueueId) << EventBeginBreadcrumb.GPUTimestampTOP(GPUTimestampTOP) << EventBeginBreadcrumb.Metadata(CborData.GetData(), CborData.Num())
```

<a id="sym-1513475"></a>

## UE::RHI::GPUProfiler::FGpuProfilerTrace::EndBreadcrumb

Source/Runtime/RHI/Private/GpuProfilerTrace.cpp, строка 218 · function

```
void UE::RHI::GPUProfiler::FGpuProfilerTrace::EndBreadcrumb(uint32 QueueId,uint64 GPUTimestampTOP)
```

AST · строки 218–225

```
220 Ветка препроцессора — #if WITH_RHI_BREADCRUMBS
221   Операция — UE_TRACE_LOG(GpuProfiler, EventEndBreadcrumb, GpuChannel) << EventEndBreadcrumb.QueueId(QueueId) << EventEndBreadcrumb.GPUTimestampBOP(GPUTimestampTOP)
```

<a id="sym-1513476"></a>

## UE::RHI::GPUProfiler::FMetadataSerializer::FMetadataSerializer

Source/Runtime/RHI/Private/GpuProfilerTrace.cpp, строка 229 · function

```
UE::RHI::GPUProfiler::FMetadataSerializer::FMetadataSerializer()
```

AST · строки 229–234

```
231 Вызывает CborData.Reserve(128)
232 Записывает в MemoryWriter значение new FMemoryWriter(CborData, false, true)
233 Записывает в CborWriter значение new FCborWriter(MemoryWriter, ECborEndianness::StandardCompliant)
```

<a id="sym-1513477"></a>

## UE::RHI::GPUProfiler::FMetadataSerializer::~FMetadataSerializer

Source/Runtime/RHI/Private/GpuProfilerTrace.cpp, строка 236 · function

```
UE::RHI::GPUProfiler::FMetadataSerializer::~FMetadataSerializer()
```

AST · строки 236–240

```
238 Операция — delete CborWriter
239 Операция — delete MemoryWriter
```

<a id="sym-1513478"></a>

## UE::RHI::GPUProfiler::FMetadataSerializer::AppendValue

Source/Runtime/RHI/Private/GpuProfilerTrace.cpp, строка 242 · function

```
void UE::RHI::GPUProfiler::FMetadataSerializer::AppendValue(const ANSICHAR * Value)
```

AST · строки 242–245

```
244 Вызывает CborWriter->WriteValue(Value, FCStringAnsi::Strlen(Value))
```

<a id="sym-1513479"></a>

## UE::RHI::GPUProfiler::FMetadataSerializer::AppendValue

Source/Runtime/RHI/Private/GpuProfilerTrace.cpp, строка 247 · function

```
void UE::RHI::GPUProfiler::FMetadataSerializer::AppendValue(const WIDECHAR * Value)
```

AST · строки 247–250

```
249 Вызывает CborWriter->WriteValue(FWideStringView(Value))
```

<a id="sym-1513480"></a>

## UE::RHI::GPUProfiler::FMetadataSerializer::AppendValue

Source/Runtime/RHI/Private/GpuProfilerTrace.cpp, строка 252 · function

```
void UE::RHI::GPUProfiler::FMetadataSerializer::AppendValue(const UTF8CHAR * Value)
```

AST · строки 252–255

```
254 Вызывает CborWriter->WriteValue((FUtf8StringView)Value)
```

<a id="sym-1513481"></a>

## UE::RHI::GPUProfiler::FMetadataSerializer::AppendValue

Source/Runtime/RHI/Private/GpuProfilerTrace.cpp, строка 257 · function

```
void UE::RHI::GPUProfiler::FMetadataSerializer::AppendValue(uint64 Value)
```

Передаёт управление CborWriter->WriteValue с аргументами Value. Сам вызов записан как отдельная инструкция.

AST · строки 257–260

```
259 Вызывает CborWriter->WriteValue(Value)
```

<a id="sym-1513482"></a>

## UE::RHI::GPUProfiler::FMetadataSerializer::AppendValue

Source/Runtime/RHI/Private/GpuProfilerTrace.cpp, строка 262 · function

```
void UE::RHI::GPUProfiler::FMetadataSerializer::AppendValue(int64 Value)
```

Передаёт управление CborWriter->WriteValue с аргументами Value. Сам вызов записан как отдельная инструкция.

AST · строки 262–265

```
264 Вызывает CborWriter->WriteValue(Value)
```

<a id="sym-1513483"></a>

## UE::RHI::GPUProfiler::FMetadataSerializer::AppendValue

Source/Runtime/RHI/Private/GpuProfilerTrace.cpp, строка 267 · function

```
void UE::RHI::GPUProfiler::FMetadataSerializer::AppendValue(double Value)
```

Передаёт управление CborWriter->WriteValue с аргументами Value. Сам вызов записан как отдельная инструкция.

AST · строки 267–270

```
269 Вызывает CborWriter->WriteValue(Value)
```

<a id="sym-1513484"></a>

## UE::RHI::GPUProfiler::FMetadataSerializer::AppendValue

Source/Runtime/RHI/Private/GpuProfilerTrace.cpp, строка 272 · function

```
void UE::RHI::GPUProfiler::FMetadataSerializer::AppendValue(bool Value)
```

Передаёт управление CborWriter->WriteValue с аргументами Value. Сам вызов записан как отдельная инструкция.

AST · строки 272–275

```
274 Вызывает CborWriter->WriteValue(Value)
```

<a id="sym-1513485"></a>

## UE::RHI::GPUProfiler::FMetadataSerializer::AppendValue

Source/Runtime/RHI/Private/GpuProfilerTrace.cpp, строка 277 · function

```
void UE::RHI::GPUProfiler::FMetadataSerializer::AppendValue(const FName & Value)
```

AST · строки 277–280

```
279 Вызывает CborWriter->WriteValue(Value.ToString())
```

<a id="sym-1513486"></a>

## UE::RHI::GPUProfiler::FMetadataSerializer::AppendValue

Source/Runtime/RHI/Private/GpuProfilerTrace.cpp, строка 282 · function

```
void UE::RHI::GPUProfiler::FMetadataSerializer::AppendValue(const FDebugName & Value)
```

AST · строки 282–285

```
284 Вызывает CborWriter->WriteValue(Value.ToString())
```

<a id="sym-1513487"></a>

## UE::RHI::GPUProfiler::FMetadataSerializer::AppendValue

Source/Runtime/RHI/Private/GpuProfilerTrace.cpp, строка 287 · function

```
void UE::RHI::GPUProfiler::FMetadataSerializer::AppendValue(const FString & Value)
```

Передаёт управление CborWriter->WriteValue с аргументами Value. Сам вызов записан как отдельная инструкция.

AST · строки 287–290

```
289 Вызывает CborWriter->WriteValue(Value)
```

<a id="sym-1513488"></a>

## GetForcedFeatureLevel

Source/Runtime/RHI/Private/Linux/LinuxDynamicRHI.cpp, строка 14 · function

```
TOptional<ERHIFeatureLevel::Type> GetForcedFeatureLevel()
```

AST · строки 14–41

```
16 Объявляет — TOptional<ERHIFeatureLevel::Type> ForcedFeatureLevel{};
18 Если (FParse::Param(FCommandLine::Get(), TEXT("es31")) || FParse::Param(FCommandLine::Get(), TEXT("FeatureLevelES31")) || FParse::Param(FCommandLine::Get(), TEXT("FeatureLevelES3_1")))
20   Записывает в ForcedFeatureLevel значение ERHIFeatureLevel::ES3_1
23 Если (FParse::Param(FCommandLine::Get(), TEXT("sm5")))
25   Записывает в ForcedFeatureLevel значение ERHIFeatureLevel::SM5
28 Если (FParse::Param(FCommandLine::Get(), TEXT("sm6")))
30   Записывает в ForcedFeatureLevel значение ERHIFeatureLevel::SM6
33 Ветка препроцессора — #if WITH_EDITOR
34   Если (TOptional<ERHIBindlessConfiguration> ForcedConfig = RHIGetForcedBindlessConfiguration(); ForcedConfig && ForcedConfig != ERHIBindlessConfiguration::Disabled)
36     Записывает в ForcedFeatureLevel значение ERHIFeatureLevel::SM6
40 Возвращает ForcedFeatureLevel
```

<a id="sym-1513489"></a>

## PlatformCreateDynamicRHI

Source/Runtime/RHI/Private/Linux/LinuxDynamicRHI.cpp, строка 43 · function

```
FDynamicRHI * PlatformCreateDynamicRHI()
```

AST · строки 43–252

```
45 Объявляет — ERHIFeatureLevel::Type RequestedFeatureLevel = ERHIFeatureLevel::SM5;
46 Объявляет — FDynamicRHI* DynamicRHI = nullptr;
48 Объявляет — const bool bForceVulkan = FParse::Param(FCommandLine::Get(), TEXT("vulkan"));
49 Объявляет — bool bForceOpenGL = false;
50 Если (!bForceVulkan)
53   Записывает в bForceOpenGL значение FParse::Param(FCommandLine::Get(), TEXT("opengl"))
54   Объявляет — ERHIFeatureLevel::Type PreviewFeatureLevel;
55   Объявляет — const bool bUsePreviewFeatureLevel = RHIGetPreviewFeatureLevel(PreviewFeatureLevel);
56   Если (bForceOpenGL && !bUsePreviewFeatureLevel)
58     Вызывает FMessageDialog::Open(EAppMsgType::Ok, NSLOCTEXT("LinuxDynamicRHI", "OpenGLRemoved", "Warning: OpenGL is no longer supported for desktop platforms. Vulkan will be used instead."))
59     Записывает в bForceOpenGL значение false
63 Объявляет — bool bVulkanFailed = false;
64 Объявляет — bool bVulkanSMFailed = false;
65 Объявляет — bool bOpenGLFailed = false;
67 Объявляет — IDynamicRHIModule* DynamicRHIModule = nullptr;
70 Объявляет — const TOptional<ERHIFeatureLevel::Type> ForcedFeatureLevel = GetForcedFeatureLevel();
71 Если (ForcedFeatureLevel.IsSet())
73   Записывает в RequestedFeatureLevel значение ForcedFeatureLevel.GetValue()
74   Записывает в DynamicRHIModule значение &FModuleManager::LoadModuleChecked<IDynamicRHIModule>(TEXT("VulkanRHI"))
75   Если (DynamicRHIModule->IsSupported(RequestedFeatureLevel))
77     Объявляет — const FString RHIName = FString::Printf(TEXT("Vulkan (%s)"), *LexToString(RequestedFeatureLevel));
78     Вызывает FApp::SetGraphicsRHI(RHIName)
79     Вызывает FPlatformApplicationMisc::UsingVulkan()
81   Иначе
83     Записывает в DynamicRHIModule значение nullptr
86 Иначе
88   Объявляет — TArray<FString> TargetedShaderFormats;
89   Вызывает GConfig->GetArray(TEXT("/Script/LinuxTargetPlatform.LinuxTargetSettings"), TEXT("TargetedRHIs"), TargetedShaderFormats, GEngineIni)
91   Если (!bForceOpenGL)
93     Объявляет — TArray<FString> VulkanTargetedShaderFormats = TargetedShaderFormats.FilterByPredicate([](const FString& ShaderFormatName) { return ShaderFormatName.StartsWith(TEXT("SF_VULKAN_")); });
95     Если (VulkanTargetedShaderFormats.Num())
97       Записывает в DynamicRHIModule значение &FModuleManager::LoadModuleChecked<IDynamicRHIModule>(TEXT("VulkanRHI"))
98       Если (DynamicRHIModule->IsSupported())
101         Вызывает VulkanTargetedShaderFormats.Sort()
102         Цикл — for (int32 ShaderFormatIndex = VulkanTargetedShaderFormats.Num() - 1; ShaderFormatIndex >= 0; --ShaderFormatIndex)
104           Объявляет — const FName ShaderFormatName(*VulkanTargetedShaderFormats[ShaderFormatIndex]);
105           Объявляет — const EShaderPlatform TargetedPlatform = ShaderFormatToLegacyShaderPlatform(ShaderFormatName);
106           Объявляет — const ERHIFeatureLevel::Type MaxFeatureLevel = GetMaxSupportedFeatureLevel(TargetedPlatform);
107           Если (DynamicRHIModule->IsSupported(MaxFeatureLevel))
109             Записывает в bVulkanFailed значение false
110             Записывает в RequestedFeatureLevel значение MaxFeatureLevel
112             Объявляет — FString FeatureLevelName;
113             Вызывает GetFeatureLevelName(RequestedFeatureLevel, FeatureLevelName)
114             Вызывает FApp::SetGraphicsRHI(FString::Printf(TEXT("Vulkan (%s)"), *FeatureLevelName))
115             Вызывает FPlatformApplicationMisc::UsingVulkan()
117             Выходит из ближайшего цикла или switch — break;
119           Иначе
121             Вызывает UE_LOGF(LogRHI, Display, "Skipping %ls...", *ShaderFormatName.ToString())
123             Записывает в bVulkanFailed значение true
124             Записывает в bVulkanSMFailed значение true
128         Если (bVulkanFailed)
130           Записывает в DynamicRHIModule значение nullptr
133       Иначе
135         Записывает в DynamicRHIModule значение nullptr
136         Записывает в bVulkanFailed значение true
141   Если (!bForceVulkan && (DynamicRHIModule == nullptr))
143     Объявляет — TArray<FString> OGLTargetedShaderFormats = TargetedShaderFormats.FilterByPredicate([](const FString& ShaderFormatName) { return ShaderFormatName.StartsWith(TEXT("GLSL_")); });
144     Если (OGLTargetedShaderFormats.Num())
146       Записывает в DynamicRHIModule значение &FModuleManager::LoadModuleChecked<IDynamicRHIModule>(TEXT("OpenGLDrv"))
147       Если (DynamicRHIModule->IsSupported())
149         Вызывает FApp::SetGraphicsRHI(TEXT("OpenGL"))
150         Вызывает FPlatformApplicationMisc::UsingOpenGL()
152         Объявляет — FName ShaderFormatName(*TargetedShaderFormats[0]);
153         Объявляет — EShaderPlatform TargetedPlatform = ShaderFormatToLegacyShaderPlatform(ShaderFormatName);
154         Записывает в RequestedFeatureLevel значение GetMaxSupportedFeatureLevel(TargetedPlatform)
156       Иначе
158         Записывает в DynamicRHIModule значение nullptr
159         Записывает в bOpenGLFailed значение true
166 Если (DynamicRHIModule)
168   Записывает в DynamicRHI значение DynamicRHIModule->CreateRHI(RequestedFeatureLevel)
170 Иначе
172   Если (ForcedFeatureLevel.IsSet())
174     Вызывает FMessageDialog::Open(EAppMsgType::Ok, NSLOCTEXT("LinuxDynamicRHI", "UnsupportedVulkanTargetedRHI", "Trying to force specific Vulkan feature level but it is not supported."))
175     Вызывает FPlatformMisc::RequestExitWithStatus(true, 1)
177     Возвращает nullptr
179   Иначе
179     Если (bForceVulkan)
181       Если (bVulkanFailed)
183         Если (bVulkanSMFailed)
185           Вызывает FMessageDialog::Open(EAppMsgType::Ok, NSLOCTEXT("LinuxDynamicRHI", "ForcedVulkanSM", "Forced Vulkan device could not be created at the project's supported feature levels (see log for details)."))
187         Иначе
189           Вызывает FMessageDialog::Open(EAppMsgType::Ok, NSLOCTEXT("LinuxDynamicRHI", "RequiredVulkan", "Vulkan Driver is required to run the engine."))
192       Иначе
194         Вызывает FMessageDialog::Open(EAppMsgType::Ok, NSLOCTEXT("LinuxDynamicRHI", "NoVulkanTargetedRHI", "Trying to force Vulkan RHI but the project does not have it in TargetedRHIs list."))
197       Вызывает FPlatformMisc::RequestExitWithStatus(true, 1)
199       Возвращает nullptr
201     Иначе
201       Если (bForceOpenGL)
203         Если (bOpenGLFailed)
205           Вызывает FMessageDialog::Open(EAppMsgType::Ok, NSLOCTEXT("LinuxDynamicRHI", "RequiredOpenGL", "OpenGL 4.3 is required to run the engine."))
207         Иначе
209           Вызывает FMessageDialog::Open(EAppMsgType::Ok, NSLOCTEXT("LinuxDynamicRHI", "NoOpenGLTargetedRHI", "Trying to force OpenGL RHI but the project does not have it in TargetedRHIs list."))
212         Вызывает FPlatformMisc::RequestExitWithStatus(true, 1)
214         Возвращает nullptr
216       Иначе
218         Если (bVulkanFailed && bOpenGLFailed)
220           Вызывает FMessageDialog::Open(EAppMsgType::Ok, NSLOCTEXT("LinuxDynamicRHI", "NoVulkanNoGL", "Vulkan or OpenGL (4.3) support is required to run the engine."))
222         Иначе
224           Если (bVulkanFailed)
226             Если (bVulkanSMFailed)
228               Вызывает FMessageDialog::Open(EAppMsgType::Ok, NSLOCTEXT("LinuxDynamicRHI", "SupportedVulkanSM", "Vulkan device could not be created at the project's supported feature levels (see log for details)."))
230             Иначе
232               Вызывает FMessageDialog::Open(EAppMsgType::Ok, NSLOCTEXT("LinuxDynamicRHI", "NoVulkanDriver", "Failed to load Vulkan Driver which is required to run the engine.\nThe engine no longer fallbacks to OpenGL4 which has been deprecated."))
235           Иначе
235             Если (bOpenGLFailed)
237               Вызывает FMessageDialog::Open(EAppMsgType::Ok, NSLOCTEXT("LinuxDynamicRHI", "NoOpenGLDriver", "Failed to load OpenGL Driver which is required to run the engine.\nOpenGL4 has been deprecated and should use Vulkan."))
239             Иначе
241               Вызывает FMessageDialog::Open(EAppMsgType::Ok, NSLOCTEXT("LinuxDynamicRHI", "NoTargetedRHI", "The project does not target Vulkan or OpenGL RHIs, check project settings or pass -nullrhi."))
245         Вызывает FPlatformMisc::RequestExitWithStatus(true, 1)
247         Возвращает nullptr
251 Возвращает DynamicRHI
```

<a id="sym-1513490"></a>

## PlatformCreateDynamicRHI::__anon32731a3c0102

Source/Runtime/RHI/Private/Linux/LinuxDynamicRHI.cpp, строка 93 · function

```
PlatformCreateDynamicRHI::__anon32731a3c0102(const FString& ShaderFormatName)
```

Лямбда AST · строки 93–93

```
93 Захват лямбды — []
93 Возвращает ShaderFormatName.StartsWith(TEXT("SF_VULKAN_"))
```

<a id="sym-1513491"></a>

## PlatformCreateDynamicRHI::__anon32731a3c0202

Source/Runtime/RHI/Private/Linux/LinuxDynamicRHI.cpp, строка 143 · function

```
PlatformCreateDynamicRHI::__anon32731a3c0202(const FString& ShaderFormatName)
```

Лямбда AST · строки 143–143

```
143 Захват лямбды — []
143 Возвращает ShaderFormatName.StartsWith(TEXT("GLSL_"))
```

<a id="sym-1513492"></a>

## DEFINE_STAT

Source/Runtime/RHI/Private/PipelineFileCache.cpp, строка 44 · prototype

```
DEFINE_STAT(STAT_TotalGraphicsPipelineStateCount)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1513493"></a>

## DEFINE_STAT

Source/Runtime/RHI/Private/PipelineFileCache.cpp, строка 45 · prototype

```
DEFINE_STAT(STAT_TotalComputePipelineStateCount)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1513494"></a>

## DEFINE_STAT

Source/Runtime/RHI/Private/PipelineFileCache.cpp, строка 46 · prototype

```
DEFINE_STAT(STAT_TotalRayTracingPipelineStateCount)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1513495"></a>

## CSV_DEFINE_CATEGORY

Source/Runtime/RHI/Private/PipelineFileCache.cpp, строка 50 · prototype

```
CSV_DEFINE_CATEGORY(PSO,true)
```

[Одноимённые определения макроса](macros.md#macro-200)

Комментарий исходника

```
CSV category for PSO encounter and save events
```

<a id="sym-1513496"></a>

## LexFromString

Source/Runtime/RHI/Private/PipelineFileCache.cpp, строка 67 · function

```
void LexFromString(ETextureCreateFlags & OutValue,const FStringView & InString)
```

AST с фрагментами · строки 67–72

```
69 Обновляет __underlying_type(ETextureCreateFlags) операцией TmpFlags = с static_cast<__underlying_type(ETextureCreateFlags)>(OutValue)
70 Вызывает LexFromString(TmpFlags, InString)
71 Записывает в OutValue значение static_cast<ETextureCreateFlags>(TmpFlags)
```

<a id="sym-1513497"></a>

## GetCurrentUnixTime

Source/Runtime/RHI/Private/PipelineFileCache.cpp, строка 218 · function

```
int64 GetCurrentUnixTime()
```

AST · строки 218–221

```
220 Возвращает FDateTime::UtcNow().ToUnixTimestamp()
```

<a id="sym-1513498"></a>

## DefaultPSOMaskComparisonFunction

Source/Runtime/RHI/Private/PipelineFileCache.cpp, строка 223 · function

```
bool DefaultPSOMaskComparisonFunction(uint64 ReferenceMask,uint64 PSOMask)
```

AST · строки 223–226

```
225 Возвращает (ReferenceMask & PSOMask) == ReferenceMask
```

<a id="sym-1513499"></a>

## IsReferenceMaskSet

Source/Runtime/RHI/Private/PipelineFileCache.cpp, строка 229 · function

```
bool IsReferenceMaskSet(uint64 ReferenceMask,uint64 PSOMask)
```

AST · строки 229–232

```
231 Возвращает (ReferenceMask & PSOMask) == ReferenceMask
```

<a id="sym-1513500"></a>

## FRHIShader::~FRHIShader

Source/Runtime/RHI/Private/PipelineFileCache.cpp, строка 236 · function

```
FRHIShader::~FRHIShader()
```

AST · строки 236–242

```
238 Если (InUseByPSOCompilation > 0)
240   Вызывает UE_LOGF(LogRHI, Fatal, "FRHIShader with hash: %ls and Frequency: %d still in use by PSO compilation when being destroyed", *Hash.ToString(), Frequency)
```

<a id="sym-1513501"></a>

## FRHIShader::SetInUseByPSOCompilation

Source/Runtime/RHI/Private/PipelineFileCache.cpp, строка 244 · function

```
void FRHIShader::SetInUseByPSOCompilation(bool bInUse)
```

AST · строки 244–255

```
246 Если (bInUse)
248   Вызывает FPlatformAtomics::InterlockedIncrement(&InUseByPSOCompilation)
250 Иначе
252   Вызывает check(InUseByPSOCompilation > 0)
253   Вызывает FPlatformAtomics::InterlockedDecrement(&InUseByPSOCompilation)
```

<a id="sym-1513502"></a>

## FRHIComputeShader::UpdateStats

Source/Runtime/RHI/Private/PipelineFileCache.cpp, строка 259 · function

```
void FRHIComputeShader::UpdateStats()
```

Передаёт управление FPipelineStateStats::UpdateStats с аргументами Stats. Сам вызов записан как отдельная инструкция.

AST · строки 259–262

```
261 Вызывает FPipelineStateStats::UpdateStats(Stats)
```

<a id="sym-1513503"></a>

## FPipelineStateStats::UpdateStats

Source/Runtime/RHI/Private/PipelineFileCache.cpp, строка 264 · function

```
void FPipelineStateStats::UpdateStats(FPipelineStateStats * Stats)
```

AST · строки 264–272

```
266 Если (Stats)
268   Вызывает FPlatformAtomics::InterlockedExchange(&Stats->LastFrameUsed, GFrameCounter)
269   Вызывает FPlatformAtomics::InterlockedIncrement(&Stats->TotalBindCount)
270   Вызывает FPlatformAtomics::InterlockedCompareExchange(&Stats->FirstFrameUsed, GFrameCounter, -1)
```

<a id="sym-1513504"></a>

## operator <<

Source/Runtime/RHI/Private/PipelineFileCache.cpp, строка 284 · function

```
FArchive & operator <<(FArchive & Ar,FPipelineCacheFileFormatHeader & Info)
```

Границы Ctags · строки 284–299

```
286 Операция — Ar << Info.Magic
287 Операция — Ar << Info.Version
288 Операция — Ar << Info.GameVersion
289 Операция — Ar << Info.Platform
290 Операция — Ar << Info.Guid
291 Операция — Ar << Info.TableOffset
293 Если (Info.Version >= (uint32)EPipelineCacheFileFormatVersions::LastUsedTime)
295   Операция — Ar << Info.LastGCUnixTime
298 Возвращает Ar
```

<a id="sym-1513505"></a>

## operator <<

Source/Runtime/RHI/Private/PipelineFileCache.cpp, строка 302 · function

```
FArchive & operator <<(FArchive & Ar,FPipelineStateStats & Info)
```

Границы Ctags · строки 302–311

```
304 Операция — Ar << Info.FirstFrameUsed
305 Операция — Ar << Info.LastFrameUsed
306 Операция — Ar << Info.CreateCount
307 Операция — Ar << Info.TotalBindCount
308 Операция — Ar << Info.PSOHash
310 Возвращает Ar
```

<a id="sym-1513506"></a>

## FPipelineCacheFileFormatPSOMetaData::FPipelineCacheFileFormatPSOMetaData

Source/Runtime/RHI/Private/PipelineFileCache.cpp, строка 320 · function

```
FPipelineCacheFileFormatPSOMetaData::FPipelineCacheFileFormatPSOMetaData()
```

AST · строки 320–326

```
321 Инициализирует — : FileOffset(0) , UsageMask(0) , LastUsedUnixTime(0) , EngineFlags(0)
325 Пустое тело функции.
```

<a id="sym-1513507"></a>

## FPipelineCacheFileFormatPSOMetaData::~FPipelineCacheFileFormatPSOMetaData

Source/Runtime/RHI/Private/PipelineFileCache.cpp, строка 328 · function

```
FPipelineCacheFileFormatPSOMetaData::~FPipelineCacheFileFormatPSOMetaData()
```

AST · строки 328–330

```
329 Пустое тело функции.
```

<a id="sym-1513508"></a>

## FPipelineCacheFileFormatPSOMetaData::AddShaders

Source/Runtime/RHI/Private/PipelineFileCache.cpp, строка 341 · function

```
void FPipelineCacheFileFormatPSOMetaData::AddShaders(const FPipelineCacheFileFormatPSO & NewEntry)
```

AST · строки 341–384

```
343 Выбор ветви — switch (NewEntry.Type)
345   Ветка FPipelineCacheFileFormatPSO::DescriptorType::Compute
347     Вызывает INC_DWORD_STAT(STAT_SerializedComputePipelineStateCount)
348     Вызывает Shaders.Add(NewEntry.ComputeDesc.ComputeShader)
349     Выходит из ближайшего цикла или switch — break;
351   Ветка FPipelineCacheFileFormatPSO::DescriptorType::Graphics
353     Вызывает INC_DWORD_STAT(STAT_SerializedGraphicsPipelineStateCount)
355     Если (NewEntry.GraphicsDesc.VertexShader != FShaderHash())
356       Вызывает Shaders.Add(NewEntry.GraphicsDesc.VertexShader)
358     Если (NewEntry.GraphicsDesc.FragmentShader != FShaderHash())
359       Вызывает Shaders.Add(NewEntry.GraphicsDesc.FragmentShader)
361     Если (NewEntry.GraphicsDesc.GeometryShader != FShaderHash())
362       Вызывает Shaders.Add(NewEntry.GraphicsDesc.GeometryShader)
364     Если (NewEntry.GraphicsDesc.MeshShader != FShaderHash())
365       Вызывает Shaders.Add(NewEntry.GraphicsDesc.MeshShader)
367     Если (NewEntry.GraphicsDesc.AmplificationShader != FShaderHash())
368       Вызывает Shaders.Add(NewEntry.GraphicsDesc.AmplificationShader)
370     Выходит из ближайшего цикла или switch — break;
372   Ветка FPipelineCacheFileFormatPSO::DescriptorType::RayTracing
374     Вызывает INC_DWORD_STAT(STAT_SerializedRayTracingPipelineStateCount)
375     Вызывает Shaders.Add(NewEntry.RayTracingDesc.ShaderHash)
376     Выходит из ближайшего цикла или switch — break;
378   Ветка default
380     Вызывает check(false)
381     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1513509"></a>

## operator <<

Source/Runtime/RHI/Private/PipelineFileCache.cpp, строка 386 · function

```
FArchive & operator <<(FArchive & Ar,FPipelineCacheFileFormatPSOMetaData & Info)
```

Границы Ctags · строки 386–431

```
388 Операция — Ar << Info.FileOffset
389 Операция — Ar << Info.FileSize
391 Объявляет — uint8 ArchiveFullGuid = 1;
392 Если (Ar.GameNetVer() == (uint32)EPipelineCacheFileFormatVersions::PatchSizeReduction_NoDuplicatedGuid)
394   Если (Ar.IsSaving())
396     Записывает в ArchiveFullGuid значение (Info.FileGuid != FGuid()) ? 1 : 0
398   Операция — Ar << ArchiveFullGuid
400 Если (ArchiveFullGuid != 0)
402   Операция — Ar << Info.FileGuid
404 Операция — Ar << Info.Stats
405 Если (Ar.GameNetVer() == (uint32)EPipelineCacheFileFormatVersions::LibraryID)
407   Объявляет — TSet<uint32> IDs;
408   Операция — Ar << IDs
410 Иначе
410   Если (Ar.GameNetVer() >= (uint32)EPipelineCacheFileFormatVersions::ShaderMetaData)
412     Операция — Ar << Info.Shaders
415 Если (Ar.GameNetVer() >= (uint32)EPipelineCacheFileFormatVersions::PSOUsageMask)
417   Операция — Ar << Info.UsageMask
420 Если (Ar.GameNetVer() >= (uint32)EPipelineCacheFileFormatVersions::EngineFlags)
422   Операция — Ar << Info.EngineFlags
425 Если (Ar.GameNetVer() >= (uint32)EPipelineCacheFileFormatVersions::LastUsedTime)
427   Операция — Ar << Info.LastUsedUnixTime
430 Возвращает Ar
```

<a id="sym-1513510"></a>

## operator <<

Source/Runtime/RHI/Private/PipelineFileCache.cpp, строка 434 · function

```
FArchive & operator <<(FArchive & Ar,FPipelineFileCacheRasterizerState & RasterizerStateInitializer)
```

Границы Ctags · строки 434–449

```
436 Операция — Ar << RasterizerStateInitializer.DepthBias
437 Операция — Ar << RasterizerStateInitializer.SlopeScaleDepthBias
438 Операция — Ar << RasterizerStateInitializer.FillMode
439 Операция — Ar << RasterizerStateInitializer.CullMode
440 Операция — Ar << RasterizerStateInitializer.DepthClipMode
441 Операция — Ar << RasterizerStateInitializer.bAllowMSAA
443 Если (Ar.GameNetVer() < (uint32)EPipelineCacheFileFormatVersions::RemovingLineAA)
445   Объявляет — bool bEnableLineAA = false;
446   Операция — Ar << bEnableLineAA
448 Возвращает Ar
```

<a id="sym-1513511"></a>

## FPipelineFileCacheRasterizerState::ToString

Source/Runtime/RHI/Private/PipelineFileCache.cpp, строка 451 · function

```
FString FPipelineFileCacheRasterizerState::ToString() const
```

AST · строки 451–461

```
453 Возвращает FString::Printf(TEXT("<%f %f %u %u %u %u>") , DepthBias , SlopeScaleDepthBias , uint32(FillMode) , uint32(CullMode) , uint32(DepthClipMode) , uint32(!!bAllowMSAA) )
```

<a id="sym-1513512"></a>

## FPipelineFileCacheRasterizerState::FromString

Source/Runtime/RHI/Private/PipelineFileCache.cpp, строка 463 · function

```
void FPipelineFileCacheRasterizerState::FromString(const FStringView & Src)
```

AST · строки 463–482

```
465 Объявляет — constexpr int32 PartCount = 6;
467 Объявляет — TArray<FStringView, TInlineAllocator<PartCount>> Parts;
468 Вызывает UE::String::ParseTokensMultiple(Src.TrimStartAndEnd(), {TEXT('\r'), TEXT('\n'), TEXT('\t'), TEXT('<'), TEXT('>'), TEXT(' ')}, [&Parts](FStringView Part) { if (!Part.IsEmpty()) { Parts.Add(Part); } })
471 Вызывает check(Parts.Num() == PartCount && sizeof(FillMode) == 1 && sizeof(CullMode) == 1 && sizeof(DepthClipMode) == 1 && sizeof(bAllowMSAA) == 1)
472 Объявляет — const FStringView* PartIt = Parts.GetData();
474 Вызывает LexFromString(DepthBias, *PartIt++)
475 Вызывает LexFromString(SlopeScaleDepthBias, *PartIt++)
476 Вызывает LexFromString((uint8&)FillMode, *PartIt++)
477 Вызывает LexFromString((uint8&)CullMode, *PartIt++)
478 Вызывает LexFromString((uint8&)DepthClipMode, *PartIt++)
479 Вызывает LexFromString((uint8&)bAllowMSAA, *PartIt++)
481 Вызывает check(Parts.GetData() + PartCount == PartIt)
```

<a id="sym-1513513"></a>

## FPipelineFileCacheRasterizerState::FromString::__anon3149fb8f0102

Source/Runtime/RHI/Private/PipelineFileCache.cpp, строка 469 · function

```
FPipelineFileCacheRasterizerState::FromString::__anon3149fb8f0102(FStringView Part)
```

Лямбда AST · строки 469–469

```
469 Захват лямбды — [&Parts]
469 Если (!Part.IsEmpty())
469   Вызывает Parts.Add(Part)
```

<a id="sym-1513514"></a>

## FPipelineCacheFileFormatPSO::ComputeDescriptor::ToString

Source/Runtime/RHI/Private/PipelineFileCache.cpp, строка 484 · function

```
FString FPipelineCacheFileFormatPSO::ComputeDescriptor::ToString() const
```

Возвращает результат ComputeShader.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 484–487

```
486 Возвращает ComputeShader.ToString()
```

<a id="sym-1513515"></a>

## FPipelineCacheFileFormatPSO::ComputeDescriptor::AddToReadableString

Source/Runtime/RHI/Private/PipelineFileCache.cpp, строка 489 · function

```
void FPipelineCacheFileFormatPSO::ComputeDescriptor::AddToReadableString(TReadableStringBuilder & OutBuilder) const
```

Границы Ctags · строки 489–493

```
491 Операция — OutBuilder << TEXT(" CS:")
492 Операция — OutBuilder << ComputeShader.ToString()
```

<a id="sym-1513516"></a>

## FPipelineCacheFileFormatPSO::ComputeDescriptor::FromString

Source/Runtime/RHI/Private/PipelineFileCache.cpp, строка 495 · function

```
void FPipelineCacheFileFormatPSO::ComputeDescriptor::FromString(const FStringView & Src)
```

Границы Ctags · строки 495–498

```
497 Вызывает ComputeShader.FromString(Src.TrimStartAndEnd())
```

<a id="sym-1513517"></a>

## FPipelineCacheFileFormatPSO::ComputeDescriptor::HeaderLine

Source/Runtime/RHI/Private/PipelineFileCache.cpp, строка 500 · function

```
FString FPipelineCacheFileFormatPSO::ComputeDescriptor::HeaderLine()
```

Возвращает результат FString с аргументами "ComputeShader". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 500–503

```
502 Возвращает FString("ComputeShader")
```

<a id="sym-1513518"></a>

## FPipelineCacheFileFormatPSO::GraphicsDescriptor::ShadersToString

Source/Runtime/RHI/Private/PipelineFileCache.cpp, строка 505 · function

```
FString FPipelineCacheFileFormatPSO::GraphicsDescriptor::ShadersToString() const
```

Границы Ctags · строки 505–518

```
507 Объявляет — FString Result;
509 Обновляет Result операцией += с FString::Printf(TEXT("%s,%s,%s,%s,%s") , *VertexShader.ToString() , *FragmentShader.ToString() , *GeometryShader.ToString() , *MeshShader.ToString() , *AmplificationShader.ToString() )
517 Возвращает Result
```

<a id="sym-1513519"></a>

## FPipelineCacheFileFormatPSO::GraphicsDescriptor::AddShadersToReadableString

Source/Runtime/RHI/Private/PipelineFileCache.cpp, строка 520 · function

```
void FPipelineCacheFileFormatPSO::GraphicsDescriptor::AddShadersToReadableString(TReadableStringBuilder & OutBuilder) const
```

Границы Ctags · строки 520–547

```
522 Если (VertexShader != FShaderHash())
524   Операция — OutBuilder << TEXT(" VS:")
525   Операция — OutBuilder << VertexShader
527 Если (MeshShader != FShaderHash())
529   Операция — OutBuilder << TEXT(" MS:")
530   Операция — OutBuilder << MeshShader
532 Если (GeometryShader != FShaderHash())
534   Операция — OutBuilder << TEXT(" GS:")
535   Операция — OutBuilder << GeometryShader
537 Если (AmplificationShader != FShaderHash())
539   Операция — OutBuilder << TEXT(" AS:")
540   Операция — OutBuilder << AmplificationShader
542 Если (FragmentShader != FShaderHash())
544   Операция — OutBuilder << TEXT(" PS:")
545   Операция — OutBuilder << FragmentShader
```

<a id="sym-1513520"></a>

## FPipelineCacheFileFormatPSO::GraphicsDescriptor::ShadersFromString

Source/Runtime/RHI/Private/PipelineFileCache.cpp, строка 549 · function

```
void FPipelineCacheFileFormatPSO::GraphicsDescriptor::ShadersFromString(const FStringView & Src)
```

Границы Ctags · строки 549–566

```
551 Объявляет — constexpr int32 PartCount = 5;
553 Объявляет — TArray<FStringView, TInlineAllocator<PartCount>> Parts;
554 Вызывает UE::String::ParseTokens(Src.TrimStartAndEnd(), TEXT(','), [&Parts](FStringView Part) { Parts.Add(Part); })
556 Вызывает check(Parts.Num() == PartCount)
557 Объявляет — const FStringView* PartIt = Parts.GetData();
559 Вызывает VertexShader.FromString(*PartIt++)
560 Вызывает FragmentShader.FromString(*PartIt++)
561 Вызывает GeometryShader.FromString(*PartIt++)
562 Вызывает MeshShader.FromString(*PartIt++)
563 Вызывает AmplificationShader.FromString(*PartIt++)
565 Вызывает check(Parts.GetData() + PartCount == PartIt)
```

<a id="sym-1513521"></a>

## FPipelineCacheFileFormatPSO::GraphicsDescriptor::ShadersFromString::__anon3149fb8f0202

Source/Runtime/RHI/Private/PipelineFileCache.cpp, строка 554 · function

```
FPipelineCacheFileFormatPSO::GraphicsDescriptor::ShadersFromString::__anon3149fb8f0202(FStringView Part)
```

Лямбда AST · строки 554–554

```
554 Захват лямбды — [&Parts]
554 Вызывает Parts.Add(Part)
```

<a id="sym-1513522"></a>

## FPipelineCacheFileFormatPSO::GraphicsDescriptor::ShaderHeaderLine

Source/Runtime/RHI/Private/PipelineFileCache.cpp, строка 568 · function

```
FString FPipelineCacheFileFormatPSO::GraphicsDescriptor::ShaderHeaderLine()
```

Возвращает результат FString с аргументами "VertexShader,FragmentShader,GeometryShader,MeshShader,AmplificationShader". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 568–571

```
570 Возвращает FString("VertexShader,FragmentShader,GeometryShader,MeshShader,AmplificationShader")
```

<a id="sym-1513523"></a>

## FPipelineCacheFileFormatPSO::GraphicsDescriptor::StateToString

Source/Runtime/RHI/Private/PipelineFileCache.cpp, строка 573 · function

```
FString FPipelineCacheFileFormatPSO::GraphicsDescriptor::StateToString() const
```

Границы Ctags · строки 573–648

```
575 Объявляет — FString Result;
577 Обновляет Result операцией += с FString::Printf(TEXT("%s,%s,%s,") , *BlendState.ToString() , *RasterizerState.ToString() , *DepthStencilState.ToString() )
582 Обновляет Result операцией += с FString::Printf(TEXT("%d,%d,%lld,") , MSAASamples , uint32(DepthStencilFormat) , uint64{EnumToUnderlyingType(DepthStencilFlags)} )
587 Обновляет Result операцией += с FString::Printf(TEXT("%d,%d,%d,%d,%d,") , uint32(DepthLoad) , uint32(StencilLoad) , uint32(DepthStore) , uint32(StencilStore) , uint32(PrimitiveType) )
595 Обновляет Result операцией += с FString::Printf(TEXT("%d,") , RenderTargetsActive )
598 Цикл — for (int32 Index = 0; Index < MaxSimultaneousRenderTargets; Index++)
600   Обновляет Result операцией += с FString::Printf(TEXT("%d,%lld,%d,%d,") , uint32(RenderTargetFormats[Index]) , uint64{EnumToUnderlyingType(RenderTargetFlags[Index])} , 0/*Load*/ , 0/*Store*/ )
608 Обновляет Result операцией += с FString::Printf(TEXT("%d,%d,") , uint32(SubpassHint) , uint32(SubpassIndex) )
613 Обновляет Result операцией += с FString::Printf(TEXT("%d,%d,") , uint32(MultiViewCount) , uint32(bHasFragmentDensityAttachment) )
618 Обновляет Result операцией += с FString::Printf(TEXT("%d,%d,") , uint32(bAllowVariableRateShading) , uint32(ShadingRate) )
623 Обновляет Result операцией += с FString::Printf(TEXT("%d,") , uint32(bDepthBounds) )
627 Объявляет — FVertexElement NullVE;
628 Вызывает FMemory::Memzero(NullVE)
629 Обновляет Result операцией += с FString::Printf(TEXT("%d,") , VertexDescriptor.Num() )
632 Цикл — for (int32 Index = 0; Index < MaxVertexElementCount; Index++)
634   Если (Index < VertexDescriptor.Num())
636     Обновляет Result операцией += с FString::Printf(TEXT("%s,") , *VertexDescriptor[Index].ToString() )
640   Иначе
642     Обновляет Result операцией += с FString::Printf(TEXT("%s,") , *NullVE.ToString() )
647 Возвращает Result.Left(Result.Len() - 1)
```

<a id="sym-1513524"></a>

## FPipelineCacheFileFormatPSO::GraphicsDescriptor::AddStateToReadableString

Source/Runtime/RHI/Private/PipelineFileCache.cpp, строка 650 · function

```
void FPipelineCacheFileFormatPSO::GraphicsDescriptor::AddStateToReadableString(TReadableStringBuilder & OutBuilder) const
```

Границы Ctags · строки 650–732

```
652 Операция — OutBuilder << TEXT(" BS:")
653 Операция — OutBuilder << BlendState.ToString()
654 Операция — OutBuilder << TEXT(" RS:")
655 Операция — OutBuilder << RasterizerState.ToString()
656 Операция — OutBuilder << TEXT(" DSS:")
657 Операция — OutBuilder << DepthStencilState.ToString()
658 Операция — OutBuilder << TEXT("\n")
660 Операция — OutBuilder << TEXT(" NumMSAA:")
661 Операция — OutBuilder << MSAASamples
662 Операция — OutBuilder << TEXT(" DSfmt:")
663 Операция — OutBuilder << uint32(DepthStencilFormat)
664 Операция — OutBuilder << TEXT(" DSflags:")
665 Операция — OutBuilder << uint64(DepthStencilFlags)
666 Операция — OutBuilder << TEXT("\n")
668 Операция — OutBuilder << TEXT(" DL:")
669 Операция — OutBuilder << uint32(DepthLoad)
670 Операция — OutBuilder << TEXT(" SL:")
671 Операция — OutBuilder << uint32(StencilLoad)
672 Операция — OutBuilder << TEXT(" DS:")
673 Операция — OutBuilder << uint32(DepthStore)
674 Операция — OutBuilder << TEXT(" SS:")
675 Операция — OutBuilder << uint32(StencilStore)
676 Операция — OutBuilder << TEXT(" PT:")
677 Операция — OutBuilder << uint32(PrimitiveType)
678 Операция — OutBuilder << TEXT("\n")
680 Операция — OutBuilder << TEXT(" RTA ")
681 Операция — OutBuilder << RenderTargetsActive
682 Операция — OutBuilder << TEXT("\n")
684 Если (RenderTargetsActive)
686   Операция — OutBuilder << TEXT("    ")
687   Цикл — for (uint32 Index = 0; Index < RenderTargetsActive; Index++)
689     Операция — OutBuilder << TEXT(" RT")
690     Операция — OutBuilder << Index, OutBuilder << TEXT(":fmt=")
692     Операция — OutBuilder << uint32(RenderTargetFormats[Index])
693     Операция — OutBuilder << TEXT(" flg=")
694     Операция — OutBuilder << uint64(RenderTargetFlags[Index])
696   Операция — OutBuilder << TEXT("\n")
699 Операция — OutBuilder << TEXT(" SuH:")
700 Операция — OutBuilder << uint32(SubpassHint)
701 Операция — OutBuilder << TEXT(" SuI:")
702 Операция — OutBuilder << uint32(SubpassIndex)
703 Операция — OutBuilder << TEXT("\n")
705 Операция — OutBuilder << TEXT(" MVC:")
706 Операция — OutBuilder << MultiViewCount
707 Операция — OutBuilder << TEXT(" HasFDM:")
708 Операция — OutBuilder << bHasFragmentDensityAttachment
709 Операция — OutBuilder << TEXT("\n")
711 Операция — OutBuilder << TEXT(" AllowVRS:")
712 Операция — OutBuilder << bAllowVariableRateShading
713 Операция — OutBuilder << TEXT(" SR:")
714 Операция — OutBuilder << uint32(ShadingRate)
715 Операция — OutBuilder << TEXT("\n")
717 Операция — OutBuilder << TEXT(" DB:")
718 Операция — OutBuilder << bDepthBounds
719 Операция — OutBuilder << TEXT("\n")
721 Операция — OutBuilder << TEXT(" NumVE ")
722 Операция — OutBuilder << VertexDescriptor.Num()
723 Операция — OutBuilder << TEXT("\n")
725 Цикл — for (int32 Index = 0; Index < VertexDescriptor.Num(); Index++)
727   Операция — OutBuilder << TEXT(" ")
728   Операция — OutBuilder << Index
729   Операция — OutBuilder << TEXT(":")
730   Операция — OutBuilder << VertexDescriptor[Index].ToString()
```

<a id="sym-1513525"></a>

## FPipelineCacheFileFormatPSO::GraphicsDescriptor::StateFromString

Source/Runtime/RHI/Private/PipelineFileCache.cpp, строка 734 · function

```
bool FPipelineCacheFileFormatPSO::GraphicsDescriptor::StateFromString(const FStringView & Src)
```

Границы Ctags · строки 734–855

```
736 Операция — static_assert(sizeof(EPixelFormat) == 1);
737 Операция — static_assert(sizeof(ERenderTargetLoadAction) == 1);
738 Операция — static_assert(sizeof(ERenderTargetStoreAction) == 1);
739 Операция — static_assert(sizeof(DepthLoad) == 1);
740 Операция — static_assert(sizeof(DepthStore) == 1);
741 Операция — static_assert(sizeof(StencilLoad) == 1);
742 Операция — static_assert(sizeof(StencilStore) == 1);
743 Операция — static_assert(sizeof(PrimitiveType) == 4);
745 Объявляет — constexpr int32 PartCount = FPipelineCacheGraphicsDescPartsNum;
747 Объявляет — TArray<FStringView, TInlineAllocator<PartCount>> Parts;
748 Вызывает UE::String::ParseTokens(Src.TrimStartAndEnd(), TEXT(','), [&Parts](FStringView Part) { Parts.Add(Part); })
751 Если (Parts.Num() != PartCount)
754   Возвращает false
757 Объявляет — const FStringView* PartIt = Parts.GetData();
758 Объявляет — const FStringView* PartEnd = PartIt + PartCount;
760 Вызывает check(PartEnd - PartIt >= 3)
761 Вызывает BlendState.FromString(*PartIt++)
762 Вызывает RasterizerState.FromString(*PartIt++)
763 Вызывает DepthStencilState.FromString(*PartIt++)
765 Вызывает check(PartEnd - PartIt >= 3)
766 Вызывает LexFromString(MSAASamples, *PartIt++)
767 Вызывает LexFromString((uint32&)DepthStencilFormat, *PartIt++)
768 Объявляет — ETextureCreateFlags DSFlags;
769 Вызывает LexFromString(DSFlags, *PartIt++)
770 Записывает в DepthStencilFlags значение ReduceDSFlags(DSFlags)
772 Вызывает check(PartEnd - PartIt >= 5)
773 Вызывает LexFromString((uint32&)DepthLoad, *PartIt++)
774 Вызывает LexFromString((uint32&)StencilLoad, *PartIt++)
775 Вызывает LexFromString((uint32&)DepthStore, *PartIt++)
776 Вызывает LexFromString((uint32&)StencilStore, *PartIt++)
777 Вызывает LexFromString((uint32&)PrimitiveType, *PartIt++)
779 Вызывает check(PartEnd - PartIt >= 1)
780 Вызывает LexFromString(RenderTargetsActive, *PartIt++)
782 Цикл — for (int32 Index = 0; Index < MaxSimultaneousRenderTargets; Index++)
784   Вызывает check(PartEnd - PartIt >= 4)
785   Вызывает LexFromString((uint8&)(RenderTargetFormats[Index]), *PartIt++)
786   Объявляет — ETextureCreateFlags RTFlags;
787   Вызывает LexFromString(RTFlags, *PartIt++)
789   Записывает в RenderTargetFlags[Index] значение ReduceRTFlags(RTFlags)
790   Объявляет — uint8 Load, Store;
791   Вызывает LexFromString(Load, *PartIt++)
792   Вызывает LexFromString(Store, *PartIt++)
797 Объявляет — uint32 LocalSubpassHint = 0;
798 Объявляет — uint32 LocalSubpassIndex = 0;
799 Вызывает check(PartEnd - PartIt >= 2)
800 Вызывает LexFromString(LocalSubpassHint, *PartIt++)
801 Вызывает LexFromString(LocalSubpassIndex, *PartIt++)
802 Записывает в SubpassHint значение LocalSubpassHint
803 Записывает в SubpassIndex значение LocalSubpassIndex
808 Объявляет — uint32 LocalMultiViewCount = 0;
809 Объявляет — uint32 LocalHasFDM = 0;
810 Вызывает check(PartEnd - PartIt >= 2)
811 Вызывает LexFromString(LocalMultiViewCount, *PartIt++)
812 Вызывает LexFromString(LocalHasFDM, *PartIt++)
813 Записывает в MultiViewCount значение (uint8)LocalMultiViewCount
814 Записывает в bHasFragmentDensityAttachment значение (bool)LocalHasFDM
819 Объявляет — uint32 LocalAllowVariableRateShading = 0;
820 Объявляет — uint32 LocalShadingRate = 0;
821 Вызывает check(PartEnd - PartIt >= 2)
822 Вызывает LexFromString(LocalAllowVariableRateShading, *PartIt++)
823 Вызывает LexFromString(LocalShadingRate, *PartIt++)
824 Записывает в bAllowVariableRateShading значение (bool)LocalAllowVariableRateShading
825 Записывает в ShadingRate значение (EVRSShadingRate)LocalShadingRate
830 Объявляет — uint32 DepthBounds = 0;
831 Вызывает check(PartEnd - PartIt >= 1)
832 Вызывает LexFromString(DepthBounds, *PartIt++)
833 Записывает в bDepthBounds значение (bool)DepthBounds
836 Вызывает check(PartEnd - PartIt >= 1)
837 Объявляет — int32 VertDescNum = 0;
838 Вызывает LexFromString(VertDescNum, *PartIt++)
839 Вызывает check(VertDescNum >= 0 && VertDescNum <= MaxVertexElementCount)
841 Вызывает VertexDescriptor.Empty(VertDescNum)
842 Вызывает VertexDescriptor.AddZeroed(VertDescNum)
844 Вызывает check(PartEnd - PartIt == MaxVertexElementCount)
845 Цикл — for (int32 Index = 0; Index < VertDescNum; Index++)
847   Вызывает VertexDescriptor[Index].FromString(*PartIt++)
850 Вызывает check(PartIt + MaxVertexElementCount == PartEnd + VertDescNum)
852 Вызывает SortVertexElements(VertexDescriptor)
854 Возвращает true
```

<a id="sym-1513526"></a>

## FPipelineCacheFileFormatPSO::GraphicsDescriptor::StateFromString::__anon3149fb8f0302

Source/Runtime/RHI/Private/PipelineFileCache.cpp, строка 748 · function

```
FPipelineCacheFileFormatPSO::GraphicsDescriptor::StateFromString::__anon3149fb8f0302(FStringView Part)
```

Лямбда AST · строки 748–748

```
748 Захват лямбды — [&Parts]
748 Вызывает Parts.Add(Part)
```

<a id="sym-1513527"></a>

## FPipelineCacheFileFormatPSO::GraphicsDescriptor::ReduceRTFlags

Source/Runtime/RHI/Private/PipelineFileCache.cpp, строка 857 · function

```
ETextureCreateFlags FPipelineCacheFileFormatPSO::GraphicsDescriptor::ReduceRTFlags(ETextureCreateFlags InFlags)
```

Границы Ctags · строки 857–862

```
861 Возвращает (InFlags & FGraphicsPipelineStateInitializer::RelevantRenderTargetFlagMask)
```

<a id="sym-1513528"></a>

## FPipelineCacheFileFormatPSO::GraphicsDescriptor::ReduceDSFlags

Source/Runtime/RHI/Private/PipelineFileCache.cpp, строка 864 · function

```
ETextureCreateFlags FPipelineCacheFileFormatPSO::GraphicsDescriptor::ReduceDSFlags(ETextureCreateFlags InFlags)
```

Границы Ctags · строки 864–867

```
866 Возвращает (InFlags & FGraphicsPipelineStateInitializer::RelevantDepthStencilFlagMask)
```

<a id="sym-1513529"></a>

## FPipelineCacheFileFormatPSO::GraphicsDescriptor::StateHeaderLine

Source/Runtime/RHI/Private/PipelineFileCache.cpp, строка 869 · function

```
FString FPipelineCacheFileFormatPSO::GraphicsDescriptor::StateHeaderLine()
```

Границы Ctags · строки 869–924

```
871 Объявляет — FString Result;
873 Обновляет Result операцией += с FString::Printf(TEXT("%s,%s,%s,") , TEXT("BlendState") , TEXT("RasterizerState") , TEXT("DepthStencilState") )
878 Обновляет Result операцией += с FString::Printf(TEXT("%s,%s,%s,") , TEXT("MSAASamples") , TEXT("DepthStencilFormat") , TEXT("DepthStencilFlags") )
883 Обновляет Result операцией += с FString::Printf(TEXT("%s,%s,%s,%s,%s,") , TEXT("DepthLoad") , TEXT("StencilLoad") , TEXT("DepthStore") , TEXT("StencilStore") , TEXT("PrimitiveType") )
891 Обновляет Result операцией += с FString::Printf(TEXT("%s,") , TEXT("RenderTargetsActive") )
894 Цикл — for (int32 Index = 0; Index < MaxSimultaneousRenderTargets; Index++)
896   Обновляет Result операцией += с FString::Printf(TEXT("%s%d,%s%d,%s%d,%s%d,") , TEXT("RenderTargetFormats"), Index , TEXT("RenderTargetFlags"), Index , TEXT("RenderTargetsLoad"), Index , TEXT("RenderTargetsStore"), Index )
904 Обновляет Result операцией += с FString::Printf(TEXT("%s,%s,") , TEXT("SubpassHint") , TEXT("SubpassIndex") )
909 Обновляет Result операцией += с FString::Printf(TEXT("%s,%s,") , TEXT("MultiViewCount") , TEXT("bHasFDMAttachment") )
914 Обновляет Result операцией += с FString::Printf(TEXT("%s,") , TEXT("VertexDescriptorNum") )
917 Цикл — for (int32 Index = 0; Index < MaxVertexElementCount; Index++)
919   Обновляет Result операцией += с FString::Printf(TEXT("%s%d,") , TEXT("VertexDescriptor"), Index )
923 Возвращает Result.Left(Result.Len() - 1)
```

<a id="sym-1513530"></a>

## FPipelineCacheFileFormatPSO::GraphicsDescriptor::ToString

Source/Runtime/RHI/Private/PipelineFileCache.cpp, строка 926 · function

```
FString FPipelineCacheFileFormatPSO::GraphicsDescriptor::ToString() const
```

Границы Ctags · строки 926–929

```
928 Возвращает FString::Printf(TEXT("%s,%s"), *ShadersToString(), *StateToString())
```

<a id="sym-1513531"></a>

## FPipelineCacheFileFormatPSO::GraphicsDescriptor::AddToReadableString

Source/Runtime/RHI/Private/PipelineFileCache.cpp, строка 931 · function

```
void FPipelineCacheFileFormatPSO::GraphicsDescriptor::AddToReadableString(TReadableStringBuilder & OutBuilder) const
```

Границы Ctags · строки 931–937

```
933 Вызывает AddShadersToReadableString(OutBuilder)
934 Операция — OutBuilder << TEXT("\n")
935 Вызывает AddStateToReadableString(OutBuilder)
936 Операция — OutBuilder << TEXT("\n")
```

<a id="sym-1513532"></a>

## FPipelineCacheFileFormatPSO::GraphicsDescriptor::FromString

Source/Runtime/RHI/Private/PipelineFileCache.cpp, строка 939 · function

```
bool FPipelineCacheFileFormatPSO::GraphicsDescriptor::FromString(const FStringView & Src)
```

Границы Ctags · строки 939–954

```
941 Объявляет — constexpr int32 NumShaderParts = 5;
943 Объявляет — int32 StateOffset = 0;
944 Цикл — for (int32 CommaCount = 0; CommaCount < NumShaderParts; ++CommaCount)
946   Объявляет — int32 CommaOffset = 0;
947   Объявляет — bool FoundComma = Src.RightChop(StateOffset).FindChar(TEXT(','), CommaOffset);
948   Вызывает check(FoundComma)
949   Обновляет StateOffset операцией += с CommaOffset + 1
952 Вызывает ShadersFromString(Src.Left(StateOffset - 1))
953 Возвращает StateFromString(Src.RightChop(StateOffset))
```

<a id="sym-1513533"></a>

## FPipelineCacheFileFormatPSO::GraphicsDescriptor::HeaderLine

Source/Runtime/RHI/Private/PipelineFileCache.cpp, строка 956 · function

```
FString FPipelineCacheFileFormatPSO::GraphicsDescriptor::HeaderLine()
```

Границы Ctags · строки 956–959

```
958 Возвращает FString::Printf(TEXT("%s,%s"), *ShaderHeaderLine(), *StateHeaderLine())
```

<a id="sym-1513534"></a>

## FPipelineCacheFileFormatPSO::CommonHeaderLine

Source/Runtime/RHI/Private/PipelineFileCache.cpp, строка 962 · function

```
FString FPipelineCacheFileFormatPSO::CommonHeaderLine()
```

Возвращает результат TEXT с аргументами "BindCount,UsageMask". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 962–965

```
964 Возвращает TEXT("BindCount,UsageMask")
```

<a id="sym-1513535"></a>

## FPipelineCacheFileFormatPSO::CommonToString

Source/Runtime/RHI/Private/PipelineFileCache.cpp, строка 967 · function

```
FString FPipelineCacheFileFormatPSO::CommonToString() const
```

AST с фрагментами · строки 967–976

```
969 Объявляет — uint64 Mask = 0;
970 Объявляет — int64 Count = 0;
971 Ветка препроцессора — #if PSO_COOKONLY_DATA
972   Записывает в Mask значение UsageMask
973   Записывает в Count значение BindCount
975 Возвращает FString::Printf(TEXT("\"%" INT64_FMT ",%" UINT64_FMT "\""), Count, Mask)
```

<a id="sym-1513536"></a>

## FPipelineCacheFileFormatPSO::ToStringReadable

Source/Runtime/RHI/Private/PipelineFileCache.cpp, строка 978 · function

```
FString FPipelineCacheFileFormatPSO::ToStringReadable() const
```

AST · строки 978–1013

```
980 Объявляет — TReadableStringBuilder Builder;
982 Операция — Builder << TEXT("PSO hash ")
983 Операция — Builder << GetTypeHash(*this)
984 Операция — Builder << TEXT(" PSOPrecacheResult ")
985 Операция — Builder << LexToString(PSOPrecacheResult)
986 Ветка препроцессора — #if PSO_COOKONLY_DATA
987   Операция — Builder << TEXT(" mask ")
988   Операция — Builder << UsageMask
989   Операция — Builder << TEXT(" bindc ")
990   Операция — Builder << BindCount
992 Операция — Builder << TEXT("\n")
994 Если (Type == DescriptorType::Graphics)
996   Вызывает GraphicsDesc.AddToReadableString(Builder)
998 Иначе
998   Если (Type == DescriptorType::Compute)
1000     Вызывает ComputeDesc.AddToReadableString(Builder)
1002   Иначе
1002     Если (Type == DescriptorType::RayTracing)
1004       Вызывает RayTracingDesc.AddToReadableString(Builder)
1006     Иначе
1008       Операция — Builder << TEXT(" Unknown PSO type ")
1009       Операция — Builder << static_cast<int32>(Type)
1012 Возвращает FString(FStringView(Builder))
```

<a id="sym-1513537"></a>

## FPipelineCacheFileFormatPSO::CommonFromString

Source/Runtime/RHI/Private/PipelineFileCache.cpp, строка 1016 · function

```
void FPipelineCacheFileFormatPSO::CommonFromString(const FStringView & Src)
```

AST · строки 1016–1032

```
1018 Ветка препроцессора — #if PSO_COOKONLY_DATA
1019   Объявляет — TArray<FStringView, TInlineAllocator<2>> Parts;
1020   Вызывает UE::String::ParseTokens(Src.TrimStartAndEnd(), TEXT(','), [&Parts](FStringView Part) { Parts.Add(Part); })
1022   Если (Parts.Num() == 1)
1024     Вызывает LexFromString(UsageMask, Parts[0])
1026   Иначе
1026     Если (Parts.Num() > 1)
1028       Вызывает LexFromString(BindCount, Parts[0])
1029       Вызывает LexFromString(UsageMask, Parts[1])
```

<a id="sym-1513538"></a>

## FPipelineCacheFileFormatPSO::CommonFromString::__anon3149fb8f0402

Source/Runtime/RHI/Private/PipelineFileCache.cpp, строка 1020 · function

```
FPipelineCacheFileFormatPSO::CommonFromString::__anon3149fb8f0402(FStringView Part)
```

Лямбда AST · строки 1020–1020

```
1020 Захват лямбды — [&Parts]
1020 Вызывает Parts.Add(Part)
```

<a id="sym-1513539"></a>

## FPipelineCacheFileFormatPSO::Verify

Source/Runtime/RHI/Private/PipelineFileCache.cpp, строка 1034 · function

```
bool FPipelineCacheFileFormatPSO::Verify() const
```

AST · строки 1034–1149

```
1036 Если (Type == DescriptorType::Compute)
1038   Возвращает ComputeDesc.ComputeShader != FShaderHash()
1040 Иначе
1040   Если (Type == DescriptorType::Graphics)
1042     Если (GraphicsDesc.VertexShader == FShaderHash() && GraphicsDesc.MeshShader == FShaderHash())
1045       Возвращает false
1048     Ветка препроцессора — #if PLATFORM_SUPPORTS_MESH_SHADERS
1049       Если (GraphicsDesc.MeshShader != FShaderHash())
1052         Если (!IsRunningCommandlet() && !GRHISupportsMeshShadersTier0)
1055           Возвращает false
1058         Если (GraphicsDesc.VertexShader != FShaderHash())
1061           Возвращает false
1064         Если (GraphicsDesc.VertexDescriptor.Num() > 0)
1067           Возвращает false
1072     Ветка препроцессора — #if PLATFORM_SUPPORTS_GEOMETRY_SHADERS
1076     Если ( GraphicsDesc.RenderTargetsActive > MaxSimultaneousRenderTargets || GraphicsDesc.MSAASamples > 16 || (uint32)GraphicsDesc.PrimitiveType >= (uint32)EPrimitiveType::PT_Num || (uint32)GraphicsDesc.DepthStencilFormat >= (uint32)EPixelFormat::PF_MAX || (uint8)GraphicsDesc.DepthLoad >= (uint8)ERenderTargetLoadAction::Num || (uint8)GraphicsDesc.StencilLoad >= (uint8)ERenderTargetLoadAction::Num || (uint8)GraphicsDesc.DepthStore >= (uint8)ERenderTargetStoreAction::Num || (uint8)GraphicsDesc.StencilStore >= (uint8)ERenderTargetStoreAction::Num )
1085       Возвращает false
1088     Цикл — for(uint32 rt = 0;rt < GraphicsDesc.RenderTargetsActive;++rt)
1090       Если ((uint32)GraphicsDesc.RenderTargetFormats[rt] >= (uint32)EPixelFormat::PF_MAX)
1092         Возвращает false
1095       Если ( GraphicsDesc.BlendState.RenderTargets[rt].ColorBlendOp >= EBlendOperation::EBlendOperation_Num || GraphicsDesc.BlendState.RenderTargets[rt].AlphaBlendOp >= EBlendOperation::EBlendOperation_Num || GraphicsDesc.BlendState.RenderTargets[rt].ColorSrcBlend >= EBlendFactor::EBlendFactor_Num || GraphicsDesc.BlendState.RenderTargets[rt].ColorDestBlend >= EBlendFactor::EBlendFactor_Num || GraphicsDesc.BlendState.RenderTargets[rt].AlphaSrcBlend >= EBlendFactor::EBlendFactor_Num || GraphicsDesc.BlendState.RenderTargets[rt].AlphaDestBlend >= EBlendFactor::EBlendFactor_Num || GraphicsDesc.BlendState.RenderTargets[rt].ColorWriteMask > 0xf)
1103         Возвращает false
1107     Если ( (uint8)GraphicsDesc.RasterizerState.FillMode >= (uint8)ERasterizerFillMode::ERasterizerFillMode_Num || (uint8)GraphicsDesc.RasterizerState.CullMode >= (uint8)ERasterizerCullMode_Num)
1110       Возвращает false
1113     Если ( (uint8)GraphicsDesc.DepthStencilState.DepthTest >= (uint8)ECompareFunction::ECompareFunction_Num || (uint8)GraphicsDesc.DepthStencilState.FrontFaceStencilTest >= (uint8)ECompareFunction::ECompareFunction_Num || (uint8)GraphicsDesc.DepthStencilState.BackFaceStencilTest >= (uint8)ECompareFunction::ECompareFunction_Num || (uint8)GraphicsDesc.DepthStencilState.FrontFaceStencilFailStencilOp >= (uint8)EStencilOp::EStencilOp_Num || (uint8)GraphicsDesc.DepthStencilState.FrontFaceDepthFailStencilOp >= (uint8)EStencilOp::EStencilOp_Num || (uint8)GraphicsDesc.DepthStencilState.FrontFacePassStencilOp >= (uint8)EStencilOp::EStencilOp_Num || (uint8)GraphicsDesc.DepthStencilState.BackFaceStencilFailStencilOp >= (uint8)EStencilOp::EStencilOp_Num || (uint8)GraphicsDesc.DepthStencilState.BackFaceDepthFailStencilOp >= (uint8)EStencilOp::EStencilOp_Num || (uint8)GraphicsDesc.DepthStencilState.BackFacePassStencilOp >= (uint8)EStencilOp::EStencilOp_Num)
1123       Возвращает false
1126     Объявляет — uint32 ElementCount = (uint32)GraphicsDesc.VertexDescriptor.Num();
1127     Цикл — for (uint32 i = 0; i < ElementCount;++i)
1129       Если (GraphicsDesc.VertexDescriptor[i].Type >= EVertexElementType::VET_MAX)
1131         Возвращает false
1135     Возвращает true
1137   Иначе
1137     Если (Type == DescriptorType::RayTracing)
1139       Возвращает RayTracingDesc.ShaderHash != FShaderHash() && RayTracingDesc.Frequency >= SF_RayGen && RayTracingDesc.Frequency <= SF_RayCallable
1143     Иначе
1145       Вызывает checkNoEntry()
1148 Возвращает false
```

<a id="sym-1513540"></a>

## GetTypeHash

Source/Runtime/RHI/Private/PipelineFileCache.cpp, строка 1155 · function

```
uint32 GetTypeHash(const FPipelineCacheFileFormatPSO & Key)
```

AST · строки 1155–1251

```
1157 Объявляет — uint32 KeyHash = GetTypeHash(Key.Type);
1158 Выбор ветви — switch(Key.Type)
1160   Ветка FPipelineCacheFileFormatPSO::DescriptorType::Compute
1162     Обновляет KeyHash операцией ^= с GetTypeHash(Key.ComputeDesc.ComputeShader)
1163     Выходит из ближайшего цикла или switch — break;
1165   Ветка FPipelineCacheFileFormatPSO::DescriptorType::Graphics
1167     Записывает в KeyHash значение FCrc::MemCrc32(&Key.GraphicsDesc.RenderTargetsActive, sizeof(Key.GraphicsDesc.RenderTargetsActive), KeyHash)
1168     Записывает в KeyHash значение FCrc::MemCrc32(&Key.GraphicsDesc.MSAASamples, sizeof(Key.GraphicsDesc.MSAASamples), KeyHash)
1169     Записывает в KeyHash значение FCrc::MemCrc32(&Key.GraphicsDesc.PrimitiveType, sizeof(Key.GraphicsDesc.PrimitiveType), KeyHash)
1171     Записывает в KeyHash значение FCrc::MemCrc32(&Key.GraphicsDesc.VertexShader.Hash, sizeof(Key.GraphicsDesc.VertexShader.Hash), KeyHash)
1172     Записывает в KeyHash значение FCrc::MemCrc32(&Key.GraphicsDesc.FragmentShader.Hash, sizeof(Key.GraphicsDesc.FragmentShader.Hash), KeyHash)
1173     Записывает в KeyHash значение FCrc::MemCrc32(&Key.GraphicsDesc.GeometryShader.Hash, sizeof(Key.GraphicsDesc.GeometryShader.Hash), KeyHash)
1174     Записывает в KeyHash значение FCrc::MemCrc32(&Key.GraphicsDesc.MeshShader.Hash, sizeof(Key.GraphicsDesc.MeshShader.Hash), KeyHash)
1175     Записывает в KeyHash значение FCrc::MemCrc32(&Key.GraphicsDesc.AmplificationShader.Hash, sizeof(Key.GraphicsDesc.AmplificationShader.Hash), KeyHash)
1177     Записывает в KeyHash значение FCrc::MemCrc32(&Key.GraphicsDesc.DepthStencilFormat, sizeof(Key.GraphicsDesc.DepthStencilFormat), KeyHash)
1178     Записывает в KeyHash значение FCrc::MemCrc32(&Key.GraphicsDesc.DepthStencilFlags, sizeof(Key.GraphicsDesc.DepthStencilFlags), KeyHash)
1179     Записывает в KeyHash значение FCrc::MemCrc32(&Key.GraphicsDesc.DepthLoad, sizeof(Key.GraphicsDesc.DepthLoad), KeyHash)
1180     Записывает в KeyHash значение FCrc::MemCrc32(&Key.GraphicsDesc.StencilLoad, sizeof(Key.GraphicsDesc.StencilLoad), KeyHash)
1181     Записывает в KeyHash значение FCrc::MemCrc32(&Key.GraphicsDesc.DepthStore, sizeof(Key.GraphicsDesc.DepthStore), KeyHash)
1182     Записывает в KeyHash значение FCrc::MemCrc32(&Key.GraphicsDesc.StencilStore, sizeof(Key.GraphicsDesc.StencilStore), KeyHash)
1184     Записывает в KeyHash значение FCrc::MemCrc32(&Key.GraphicsDesc.BlendState.bUseIndependentRenderTargetBlendStates, sizeof(Key.GraphicsDesc.BlendState.bUseIndependentRenderTargetBlendStates), KeyHash)
1185     Записывает в KeyHash значение FCrc::MemCrc32(&Key.GraphicsDesc.BlendState.bUseAlphaToCoverage, sizeof(Key.GraphicsDesc.BlendState.bUseAlphaToCoverage), KeyHash)
1186     Цикл — for( uint32 i = 0; i < MaxSimultaneousRenderTargets; i++ )
1188       Записывает в KeyHash значение FCrc::MemCrc32(&Key.GraphicsDesc.BlendState.RenderTargets[i].ColorBlendOp, sizeof(Key.GraphicsDesc.BlendState.RenderTargets[i].ColorBlendOp), KeyHash)
1189       Записывает в KeyHash значение FCrc::MemCrc32(&Key.GraphicsDesc.BlendState.RenderTargets[i].ColorSrcBlend, sizeof(Key.GraphicsDesc.BlendState.RenderTargets[i].ColorSrcBlend), KeyHash)
1190       Записывает в KeyHash значение FCrc::MemCrc32(&Key.GraphicsDesc.BlendState.RenderTargets[i].ColorDestBlend, sizeof(Key.GraphicsDesc.BlendState.RenderTargets[i].ColorDestBlend), KeyHash)
1191       Записывает в KeyHash значение FCrc::MemCrc32(&Key.GraphicsDesc.BlendState.RenderTargets[i].ColorWriteMask, sizeof(Key.GraphicsDesc.BlendState.RenderTargets[i].ColorWriteMask), KeyHash)
1192       Записывает в KeyHash значение FCrc::MemCrc32(&Key.GraphicsDesc.BlendState.RenderTargets[i].AlphaBlendOp, sizeof(Key.GraphicsDesc.BlendState.RenderTargets[i].AlphaBlendOp), KeyHash)
1193       Записывает в KeyHash значение FCrc::MemCrc32(&Key.GraphicsDesc.BlendState.RenderTargets[i].AlphaSrcBlend, sizeof(Key.GraphicsDesc.BlendState.RenderTargets[i].AlphaSrcBlend), KeyHash)
1194       Записывает в KeyHash значение FCrc::MemCrc32(&Key.GraphicsDesc.BlendState.RenderTargets[i].AlphaDestBlend, sizeof(Key.GraphicsDesc.BlendState.RenderTargets[i].AlphaDestBlend), KeyHash)
1197     Записывает в KeyHash значение FCrc::MemCrc32(&Key.GraphicsDesc.RenderTargetFormats, sizeof(Key.GraphicsDesc.RenderTargetFormats), KeyHash)
1198     Записывает в KeyHash значение FCrc::MemCrc32(&Key.GraphicsDesc.RenderTargetFlags, sizeof(Key.GraphicsDesc.RenderTargetFlags), KeyHash)
1200     Записывает в KeyHash значение FCrc::MemCrc32(&Key.GraphicsDesc.SubpassHint, sizeof(Key.GraphicsDesc.SubpassHint), KeyHash)
1201     Записывает в KeyHash значение FCrc::MemCrc32(&Key.GraphicsDesc.SubpassIndex, sizeof(Key.GraphicsDesc.SubpassIndex), KeyHash)
1203     Записывает в KeyHash значение FCrc::MemCrc32(&Key.GraphicsDesc.MultiViewCount, sizeof(Key.GraphicsDesc.MultiViewCount), KeyHash)
1204     Записывает в KeyHash значение FCrc::MemCrc32(&Key.GraphicsDesc.bHasFragmentDensityAttachment, sizeof(Key.GraphicsDesc.bHasFragmentDensityAttachment), KeyHash)
1206     Записывает в KeyHash значение FCrc::MemCrc32(&Key.GraphicsDesc.bAllowVariableRateShading, sizeof(Key.GraphicsDesc.bAllowVariableRateShading), KeyHash)
1207     Записывает в KeyHash значение FCrc::MemCrc32(&Key.GraphicsDesc.ShadingRate, sizeof(Key.GraphicsDesc.ShadingRate), KeyHash)
1209     Записывает в KeyHash значение FCrc::MemCrc32(&Key.GraphicsDesc.bDepthBounds, sizeof(Key.GraphicsDesc.bDepthBounds), KeyHash)
1211     Перебор — for(auto const& Element : Key.GraphicsDesc.VertexDescriptor)
1213       Записывает в KeyHash значение FCrc::MemCrc32(&Element, sizeof(FVertexElement), KeyHash)
1216     Записывает в KeyHash значение FCrc::MemCrc32(&Key.GraphicsDesc.RasterizerState.DepthBias, sizeof(Key.GraphicsDesc.RasterizerState.DepthBias), KeyHash)
1217     Записывает в KeyHash значение FCrc::MemCrc32(&Key.GraphicsDesc.RasterizerState.SlopeScaleDepthBias, sizeof(Key.GraphicsDesc.RasterizerState.SlopeScaleDepthBias), KeyHash)
1218     Записывает в KeyHash значение FCrc::MemCrc32(&Key.GraphicsDesc.RasterizerState.FillMode, sizeof(Key.GraphicsDesc.RasterizerState.FillMode), KeyHash)
1219     Записывает в KeyHash значение FCrc::MemCrc32(&Key.GraphicsDesc.RasterizerState.CullMode, sizeof(Key.GraphicsDesc.RasterizerState.CullMode), KeyHash)
1220     Записывает в KeyHash значение FCrc::MemCrc32(&Key.GraphicsDesc.RasterizerState.bAllowMSAA, sizeof(Key.GraphicsDesc.RasterizerState.bAllowMSAA), KeyHash)
1222     Записывает в KeyHash значение FCrc::MemCrc32(&Key.GraphicsDesc.DepthStencilState.bEnableDepthWrite, sizeof(Key.GraphicsDesc.DepthStencilState.bEnableDepthWrite), KeyHash)
1223     Записывает в KeyHash значение FCrc::MemCrc32(&Key.GraphicsDesc.DepthStencilState.DepthTest, sizeof(Key.GraphicsDesc.DepthStencilState.DepthTest), KeyHash)
1224     Записывает в KeyHash значение FCrc::MemCrc32(&Key.GraphicsDesc.DepthStencilState.bEnableFrontFaceStencil, sizeof(Key.GraphicsDesc.DepthStencilState.bEnableFrontFaceStencil), KeyHash)
1225     Записывает в KeyHash значение FCrc::MemCrc32(&Key.GraphicsDesc.DepthStencilState.FrontFaceStencilTest, sizeof(Key.GraphicsDesc.DepthStencilState.FrontFaceStencilTest), KeyHash)
1226     Записывает в KeyHash значение FCrc::MemCrc32(&Key.GraphicsDesc.DepthStencilState.FrontFaceStencilFailStencilOp, sizeof(Key.GraphicsDesc.DepthStencilState.FrontFaceStencilFailStencilOp), KeyHash)
1227     Записывает в KeyHash значение FCrc::MemCrc32(&Key.GraphicsDesc.DepthStencilState.FrontFaceDepthFailStencilOp, sizeof(Key.GraphicsDesc.DepthStencilState.FrontFaceDepthFailStencilOp), KeyHash)
1228     Записывает в KeyHash значение FCrc::MemCrc32(&Key.GraphicsDesc.DepthStencilState.FrontFacePassStencilOp, sizeof(Key.GraphicsDesc.DepthStencilState.FrontFacePassStencilOp), KeyHash)
1229     Записывает в KeyHash значение FCrc::MemCrc32(&Key.GraphicsDesc.DepthStencilState.bEnableBackFaceStencil, sizeof(Key.GraphicsDesc.DepthStencilState.bEnableBackFaceStencil), KeyHash)
1230     Записывает в KeyHash значение FCrc::MemCrc32(&Key.GraphicsDesc.DepthStencilState.BackFaceStencilTest, sizeof(Key.GraphicsDesc.DepthStencilState.BackFaceStencilTest), KeyHash)
1231     Записывает в KeyHash значение FCrc::MemCrc32(&Key.GraphicsDesc.DepthStencilState.BackFaceStencilFailStencilOp, sizeof(Key.GraphicsDesc.DepthStencilState.BackFaceStencilFailStencilOp), KeyHash)
1232     Записывает в KeyHash значение FCrc::MemCrc32(&Key.GraphicsDesc.DepthStencilState.BackFaceDepthFailStencilOp, sizeof(Key.GraphicsDesc.DepthStencilState.BackFaceDepthFailStencilOp), KeyHash)
1233     Записывает в KeyHash значение FCrc::MemCrc32(&Key.GraphicsDesc.DepthStencilState.BackFacePassStencilOp, sizeof(Key.GraphicsDesc.DepthStencilState.BackFacePassStencilOp), KeyHash)
1234     Записывает в KeyHash значение FCrc::MemCrc32(&Key.GraphicsDesc.DepthStencilState.StencilReadMask, sizeof(Key.GraphicsDesc.DepthStencilState.StencilReadMask), KeyHash)
1235     Записывает в KeyHash значение FCrc::MemCrc32(&Key.GraphicsDesc.DepthStencilState.StencilWriteMask, sizeof(Key.GraphicsDesc.DepthStencilState.StencilWriteMask), KeyHash)
1237     Выходит из ближайшего цикла или switch — break;
1239   Ветка FPipelineCacheFileFormatPSO::DescriptorType::RayTracing
1241     Обновляет KeyHash операцией ^= с GetTypeHash(Key.RayTracingDesc)
1242     Выходит из ближайшего цикла или switch — break;
1244   Ветка default
1246     Вызывает checkNoEntry()
1250 Возвращает KeyHash
```

<a id="sym-1513541"></a>

## operator <<

Source/Runtime/RHI/Private/PipelineFileCache.cpp, строка 1253 · function

```
FArchive & operator <<(FArchive & Ar,FPipelineCacheFileFormatPSO & Info)
```

Границы Ctags · строки 1253–1428

```
1255 Операция — Ar << Info.Type
1256 Если (Ar.GameNetVer() >= (uint32)EPipelineCacheFileFormatVersions::PSOPrecacheResult)
1258   Операция — Ar << Info.PSOPrecacheResult
1260 Ветка препроцессора — #if PSO_COOKONLY_DATA
1265 Выбор ветви — switch (Info.Type)
1267   Ветка FPipelineCacheFileFormatPSO::DescriptorType::Compute
1269     Операция — Ar << Info.ComputeDesc.ComputeShader
1270     Если (Ar.GameNetVer() == (uint32)EPipelineCacheFileFormatVersions::LibraryID)
1272       Объявляет — uint32 ID = 0;
1273       Операция — Ar << ID
1275     Выходит из ближайшего цикла или switch — break;
1277   Ветка FPipelineCacheFileFormatPSO::DescriptorType::Graphics
1279     Операция — Ar << Info.GraphicsDesc.VertexShader
1280     Операция — Ar << Info.GraphicsDesc.FragmentShader
1281     Операция — Ar << Info.GraphicsDesc.GeometryShader
1283     Если (Ar.GameNetVer() < (uint32)EPipelineCacheFileFormatVersions::RemovingTessellationShaders)
1285       Объявляет — FShaderHash HullShader;
1286       Операция — Ar << HullShader
1287       Объявляет — FShaderHash DomainShader;
1288       Операция — Ar << DomainShader
1290     Если (Ar.GameNetVer() >= (uint32)EPipelineCacheFileFormatVersions::AddingMeshShaders)
1292       Операция — Ar << Info.GraphicsDesc.MeshShader
1293       Операция — Ar << Info.GraphicsDesc.AmplificationShader
1295     Если (Ar.GameNetVer() == (uint32)EPipelineCacheFileFormatVersions::LibraryID)
1297       Цикл — for (uint32 i = 0; i < SF_Compute; i++)
1299         Объявляет — uint32 ID = 0;
1300         Операция — Ar << ID
1303     Если (Ar.GameNetVer() < (uint32)EPipelineCacheFileFormatVersions::SortedVertexDesc)
1305       Вызывает check(Ar.IsLoading())
1307       Объявляет — FVertexDeclarationElementList Elements;
1308       Операция — Ar << Elements
1309       Вызывает FPipelineCacheFileFormatPSO::SortVertexElements(Elements)
1311       Вызывает Info.GraphicsDesc.VertexDescriptor.AddZeroed(Elements.Num())
1312       Цикл — for (uint32 i = 0; i < (uint32)Elements.Num(); i++)
1314         Записывает в Info.GraphicsDesc.VertexDescriptor[i].StreamIndex значение Elements[i].StreamIndex
1315         Записывает в Info.GraphicsDesc.VertexDescriptor[i].Offset значение Elements[i].Offset
1316         Записывает в Info.GraphicsDesc.VertexDescriptor[i].Type значение Elements[i].Type
1317         Записывает в Info.GraphicsDesc.VertexDescriptor[i].AttributeIndex значение Elements[i].AttributeIndex
1318         Записывает в Info.GraphicsDesc.VertexDescriptor[i].Stride значение Elements[i].Stride
1319         Записывает в Info.GraphicsDesc.VertexDescriptor[i].bUseInstanceIndex значение Elements[i].bUseInstanceIndex
1322     Иначе
1324       Операция — Ar << Info.GraphicsDesc.VertexDescriptor
1326     Операция — Ar << Info.GraphicsDesc.BlendState
1327     Операция — Ar << Info.GraphicsDesc.RasterizerState
1328     Операция — Ar << Info.GraphicsDesc.DepthStencilState
1329     Цикл — for ( uint32 i = 0; i < MaxSimultaneousRenderTargets; i++ )
1331       Объявляет — uint32 Format = (uint32)Info.GraphicsDesc.RenderTargetFormats[i];
1332       Операция — Ar << Format
1333       Записывает в Info.GraphicsDesc.RenderTargetFormats[i] значение (EPixelFormat)Format
1335       Если (Ar.GameNetVer() < (uint32)EPipelineCacheFileFormatVersions::MoreRenderTargetFlags)
1337         Объявляет — uint32 RTFlags = 0;
1338         Операция — Ar << RTFlags
1340         Записывает в Info.GraphicsDesc.RenderTargetFlags[i] значение FPipelineCacheFileFormatPSO::GraphicsDescriptor::ReduceRTFlags(static_cast<ETextureCreateFlags>(RTFlags))
1342       Иначе
1344         Операция — static_assert(sizeof(uint64) == sizeof(Info.GraphicsDesc.RenderTargetFlags[i]), "ETextureCreateFlags size changed, please change serialization");
1345         Объявляет — uint64 RTFlags = static_cast<uint64>(FPipelineCacheFileFormatPSO::GraphicsDescriptor::ReduceRTFlags(Info.GraphicsDesc.RenderTargetFlags[i]));
1346         Операция — Ar << RTFlags
1347         Записывает в Info.GraphicsDesc.RenderTargetFlags[i] значение FPipelineCacheFileFormatPSO::GraphicsDescriptor::ReduceRTFlags(static_cast<ETextureCreateFlags>(RTFlags))
1349       Объявляет — uint8 LoadStore = 0;
1350       Операция — Ar << LoadStore
1351       Операция — Ar << LoadStore
1353     Операция — Ar << Info.GraphicsDesc.RenderTargetsActive
1354     Операция — Ar << Info.GraphicsDesc.MSAASamples
1355     Объявляет — uint32 PrimType = (uint32)Info.GraphicsDesc.PrimitiveType;
1356     Операция — Ar << PrimType
1357     Записывает в Info.GraphicsDesc.PrimitiveType значение (EPrimitiveType)PrimType
1358     Объявляет — uint32 Format = (uint32)Info.GraphicsDesc.DepthStencilFormat;
1359     Операция — Ar << Format
1360     Записывает в Info.GraphicsDesc.DepthStencilFormat значение (EPixelFormat)Format
1361     Если (Ar.GameNetVer() < (uint32)EPipelineCacheFileFormatVersions::MoreRenderTargetFlags)
1363       Объявляет — uint32 DepthStencilFlags = 0;
1364       Операция — Ar << DepthStencilFlags
1365       Записывает в Info.GraphicsDesc.DepthStencilFlags значение FPipelineCacheFileFormatPSO::GraphicsDescriptor::ReduceDSFlags(static_cast<ETextureCreateFlags>(DepthStencilFlags))
1367     Иначе
1369       Операция — static_assert(sizeof(uint64) == sizeof(Info.GraphicsDesc.DepthStencilFlags), "ETextureCreateFlags size changed, please change serialization");
1370       Объявляет — uint64 DepthStencilFlags = static_cast<uint64>(FPipelineCacheFileFormatPSO::GraphicsDescriptor::ReduceDSFlags(Info.GraphicsDesc.DepthStencilFlags));
1371       Операция — Ar << DepthStencilFlags
1372       Записывает в Info.GraphicsDesc.DepthStencilFlags значение FPipelineCacheFileFormatPSO::GraphicsDescriptor::ReduceDSFlags(static_cast<ETextureCreateFlags>(DepthStencilFlags))
1374     Операция — Ar << Info.GraphicsDesc.DepthLoad
1375     Операция — Ar << Info.GraphicsDesc.StencilLoad
1376     Операция — Ar << Info.GraphicsDesc.DepthStore
1377     Операция — Ar << Info.GraphicsDesc.StencilStore
1379     Операция — Ar << Info.GraphicsDesc.SubpassHint
1380     Операция — Ar << Info.GraphicsDesc.SubpassIndex
1382     Если (Ar.GameNetVer() >= (uint32)EPipelineCacheFileFormatVersions::FragmentDensityAttachment)
1384       Операция — Ar << Info.GraphicsDesc.MultiViewCount
1385       Операция — Ar << Info.GraphicsDesc.bHasFragmentDensityAttachment
1388     Если (Ar.GameNetVer() >= (uint32)EPipelineCacheFileFormatVersions::VariableRateShading)
1390       Операция — Ar << Info.GraphicsDesc.bAllowVariableRateShading
1391       Объявляет — uint32 ShadingRate = (uint32)Info.GraphicsDesc.ShadingRate;
1392       Операция — Ar << ShadingRate
1393       Записывает в Info.GraphicsDesc.ShadingRate значение (EVRSShadingRate)ShadingRate
1396     Если (Ar.GameNetVer() >= (uint32)EPipelineCacheFileFormatVersions::AddingDepthBounds)
1398       Операция — Ar << Info.GraphicsDesc.bDepthBounds
1401     Выходит из ближайшего цикла или switch — break;
1403   Ветка FPipelineCacheFileFormatPSO::DescriptorType::RayTracing
1405     Операция — Ar << Info.RayTracingDesc.ShaderHash
1408     Операция — Ar << Info.RayTracingDesc.DeprecatedMaxPayloadSizeInBytes
1410     Объявляет — uint32 Frequency = uint32(Info.RayTracingDesc.Frequency);
1411     Операция — Ar << Frequency
1412     Записывает в Info.RayTracingDesc.Frequency значение EShaderFrequency(Frequency)
1414     Если (Ar.GameNetVer() >= (uint32)EPipelineCacheFileFormatVersions::AddRTPSOShaderBindingLayout)
1417       Операция — Ar << Info.RayTracingDesc.ShaderBindingLayout
1420     Выходит из ближайшего цикла или switch — break;
1422   Ветка default
1424     Вызывает checkNoEntry()
1427 Возвращает Ar
```

<a id="sym-1513542"></a>

## FPipelineCacheFileFormatPSO::FPipelineCacheFileFormatPSO

Source/Runtime/RHI/Private/PipelineFileCache.cpp, строка 1430 · function

```
FPipelineCacheFileFormatPSO::FPipelineCacheFileFormatPSO()
```

Границы Ctags · строки 1430–1436

```
1435 Пустое тело функции.
```

<a id="sym-1513543"></a>

## FPipelineCacheFileFormatPSO::Init

Source/Runtime/RHI/Private/PipelineFileCache.cpp, строка 1438 · function

```
bool FPipelineCacheFileFormatPSO::Init(FPipelineCacheFileFormatPSO & PSO,FComputePipelineStateInitializer const & Init,EPSOPrecacheResult PSOPrecacheResult)
```

AST · строки 1438–1462

```
1440 Вызывает check(Init.ComputeShader != nullptr)
1442 Записывает в PSO.Type значение DescriptorType::Compute
1443 Записывает в PSO.PSOPrecacheResult значение PSOPrecacheResult
1445 Ветка препроцессора — #if PSO_COOKONLY_DATA
1446   Записывает в PSO.UsageMask значение 0
1447   Записывает в PSO.BindCount значение 0
1451 Вызывает FMemory::Memset(&PSO.ComputeDesc, 0, sizeof(ComputeDescriptor))
1453 Записывает в PSO.ComputeDesc.ComputeShader значение Init.ComputeShader->GetHash()
1455 Объявляет — bool bOK = true;
1457 Ветка препроцессора — #if !UE_BUILD_SHIPPING
1458   Записывает в bOK значение PSO.Verify()
1461 Возвращает bOK
```

<a id="sym-1513544"></a>

## FPipelineCacheFileFormatPSO::Init

Source/Runtime/RHI/Private/PipelineFileCache.cpp, строка 1464 · function

```
bool FPipelineCacheFileFormatPSO::Init(FPipelineCacheFileFormatPSO & PSO,FGraphicsPipelineStateInitializer const & Init,EPSOPrecacheResult PSOPrecacheResult)
```

AST с фрагментами · строки 1464–1572

```
1466 Объявляет — bool bOK = true;
1468 Записывает в PSO.Type значение DescriptorType::Graphics
1469 Записывает в PSO.PSOPrecacheResult значение PSOPrecacheResult
1471 Ветка препроцессора — #if PSO_COOKONLY_DATA
1472   Записывает в PSO.UsageMask значение 0
1473   Записывает в PSO.BindCount значение 0
1477 Вызывает FMemory::Memset(&PSO.GraphicsDesc, 0, sizeof(GraphicsDescriptor))
1479 Ветка препроцессора — #if PLATFORM_SUPPORTS_MESH_SHADERS
1480   Вызывает checkf(Init.BoundShaderState.GetVertexShader() || Init.BoundShaderState.GetMeshShader(), TEXT("A graphics pipeline must always have either a vertex or a mesh shader"))
1481   Если (Init.BoundShaderState.GetVertexShader())
1483     Вызывает checkf(Init.BoundShaderState.GetVertexShader(), TEXT("A graphics pipeline must always have a vertex shader"))
1486 Вызывает check (Init.BoundShaderState.VertexDeclarationRHI)
1487 Вызывает check (Init.BoundShaderState.VertexDeclarationRHI->IsValid())
1489 Обновляет bOK операцией &= с Init.BoundShaderState.VertexDeclarationRHI->GetInitializer(PSO.GraphicsDesc.VertexDescriptor)
1490 Вызывает check(bOK)
1492 Вызывает SortVertexElements(PSO.GraphicsDesc.VertexDescriptor)
1495 Записывает в PSO.GraphicsDesc.VertexShader значение Init.BoundShaderState.VertexShaderRHI->GetHash()
1498 Если (Init.BoundShaderState.GetMeshShader())
1500   Записывает в PSO.GraphicsDesc.MeshShader значение Init.BoundShaderState.GetMeshShader()->GetHash()
1502 Если (Init.BoundShaderState.GetAmplificationShader())
1504   Записывает в PSO.GraphicsDesc.AmplificationShader значение Init.BoundShaderState.GetAmplificationShader()->GetHash()
1507 Если (Init.BoundShaderState.PixelShaderRHI)
1509   Записывает в PSO.GraphicsDesc.FragmentShader значение Init.BoundShaderState.PixelShaderRHI->GetHash()
1512 Если (Init.BoundShaderState.GetGeometryShader())
1514   Записывает в PSO.GraphicsDesc.GeometryShader значение Init.BoundShaderState.GetGeometryShader()->GetHash()
1517 Вызывает check (Init.BlendState)
1519 Обновляет bOK операцией &= с Init.BlendState->GetInitializer(PSO.GraphicsDesc.BlendState)
1520 Вызывает check(bOK)
1523 Вызывает check (Init.RasterizerState)
1525 Объявляет — FRasterizerStateInitializerRHI Temp;
1526 Обновляет bOK операцией &= с Init.RasterizerState->GetInitializer(Temp)
1527 Вызывает check(bOK)
1529 Записывает в PSO.GraphicsDesc.RasterizerState значение Temp
1532 Вызывает check (Init.DepthStencilState)
1534 Обновляет bOK операцией &= с Init.DepthStencilState->GetInitializer(PSO.GraphicsDesc.DepthStencilState)
1535 Вызывает check(bOK)
1538 Цикл — for (uint32 i = 0; i < MaxSimultaneousRenderTargets; i++)
1540   Записывает в PSO.GraphicsDesc.RenderTargetFormats[i] значение (EPixelFormat)Init.RenderTargetFormats[i]
1541   Записывает в PSO.GraphicsDesc.RenderTargetFlags[i] значение FPipelineCacheFileFormatPSO::GraphicsDescriptor::ReduceRTFlags(Init.RenderTargetFlags[i])
1544 Записывает в PSO.GraphicsDesc.RenderTargetsActive значение Init.RenderTargetsEnabled
1545 Записывает в PSO.GraphicsDesc.MSAASamples значение Init.NumSamples
1547 Записывает в PSO.GraphicsDesc.DepthStencilFormat значение Init.DepthStencilTargetFormat
1548 Записывает в PSO.GraphicsDesc.DepthStencilFlags значение FPipelineCacheFileFormatPSO::GraphicsDescriptor::ReduceDSFlags(Init.DepthStencilTargetFlag)
1549 Записывает в PSO.GraphicsDesc.DepthLoad значение Init.DepthTargetLoadAction
1550 Записывает в PSO.GraphicsDesc.StencilLoad значение Init.StencilTargetLoadAction
1551 Записывает в PSO.GraphicsDesc.DepthStore значение Init.DepthTargetStoreAction
1552 Записывает в PSO.GraphicsDesc.StencilStore значение Init.StencilTargetStoreAction
1554 Записывает в PSO.GraphicsDesc.PrimitiveType значение Init.PrimitiveType
1556 Записывает в PSO.GraphicsDesc.SubpassHint значение (uint8)Init.SubpassHint
1557 Записывает в PSO.GraphicsDesc.SubpassIndex значение Init.SubpassIndex
1559 Записывает в PSO.GraphicsDesc.MultiViewCount значение (uint8)Init.MultiViewCount
1560 Записывает в PSO.GraphicsDesc.bHasFragmentDensityAttachment значение Init.bHasFragmentDensityAttachment
1562 Записывает в PSO.GraphicsDesc.bAllowVariableRateShading значение Init.bAllowVariableRateShading
1563 Записывает в PSO.GraphicsDesc.ShadingRate значение Init.ShadingRate
1565 Записывает в PSO.GraphicsDesc.bDepthBounds значение Init.bDepthBounds
1567 Ветка препроцессора — #if !UE_BUILD_SHIPPING
1568   Записывает в bOK значение bOK && PSO.Verify()
1571 Возвращает bOK
```

<a id="sym-1513545"></a>

## FPipelineCacheFileFormatPSO::SortVertexElements

Source/Runtime/RHI/Private/PipelineFileCache.cpp, строка 1574 · function

```
void FPipelineCacheFileFormatPSO::SortVertexElements(FVertexDeclarationElementList & VertexElements)
```

AST · строки 1574–1604

```
1576 Вызывает VertexElements.Sort([](FVertexElement const& A, FVertexElement const& B) { if (A.StreamIndex < B.StreamIndex) { return true; } if (A.StreamIndex > B.StreamIndex) { return false; } if (A.Offset < B.Offset) { return true; } if (A.Offset > B.Offset) { return false; } if (A.AttributeIndex < B.AttributeIndex) { return true; } if (A.AttributeIndex > B.AttributeIndex) { return false; } return false; })
```

<a id="sym-1513546"></a>

## FPipelineCacheFileFormatPSO::SortVertexElements::__anon3149fb8f0502

Source/Runtime/RHI/Private/PipelineFileCache.cpp, строка 1577 · function

```
FPipelineCacheFileFormatPSO::SortVertexElements::__anon3149fb8f0502(FVertexElement const& A, FVertexElement const& B)
```

Лямбда AST · строки 1577–1603

```
1576 Захват лямбды — []
1578 Если (A.StreamIndex < B.StreamIndex)
1580   Возвращает true
1582 Если (A.StreamIndex > B.StreamIndex)
1584   Возвращает false
1586 Если (A.Offset < B.Offset)
1588   Возвращает true
1590 Если (A.Offset > B.Offset)
1592   Возвращает false
1594 Если (A.AttributeIndex < B.AttributeIndex)
1596   Возвращает true
1598 Если (A.AttributeIndex > B.AttributeIndex)
1600   Возвращает false
1602 Возвращает false
```

<a id="sym-1513547"></a>

## FPipelineCacheFileFormatPSO::~FPipelineCacheFileFormatPSO

Source/Runtime/RHI/Private/PipelineFileCache.cpp, строка 1606 · function

```
FPipelineCacheFileFormatPSO::~FPipelineCacheFileFormatPSO()
```

AST · строки 1606–1609

```
1607 Пустое тело функции.
```

<a id="sym-1513548"></a>

## FPipelineCacheFileFormatPSO::operator ==

Source/Runtime/RHI/Private/PipelineFileCache.cpp, строка 1611 · function

```
bool FPipelineCacheFileFormatPSO::operator ==(const FPipelineCacheFileFormatPSO & Other) const
```

AST · строки 1611–1679

```
1613 Объявляет — bool bSame = true;
1614 Если (this != &Other)
1616   Записывает в bSame значение Type == Other.Type
1620   Ветка препроцессора — #if PSO_COOKONLY_DATA
1624   Если (Type == Other.Type)
1626     Выбор ветви — switch(Type)
1628       Ветка FPipelineCacheFileFormatPSO::DescriptorType::Compute
1631         Записывает в bSame значение (FMemory::Memcmp(&ComputeDesc, &Other.ComputeDesc, sizeof(ComputeDescriptor)) == 0)
1632         Выходит из ближайшего цикла или switch — break;
1634       Ветка FPipelineCacheFileFormatPSO::DescriptorType::Graphics
1638         Записывает в bSame значение GraphicsDesc.VertexDescriptor.Num() == Other.GraphicsDesc.VertexDescriptor.Num()
1639         Цикл — for (uint32 i = 0; i < (uint32)FMath::Min(GraphicsDesc.VertexDescriptor.Num(), Other.GraphicsDesc.VertexDescriptor.Num()); i++)
1641           Обновляет bSame операцией &= с (FMemory::Memcmp(&GraphicsDesc.VertexDescriptor[i], &Other.GraphicsDesc.VertexDescriptor[i], sizeof(FVertexElement)) == 0)
1643         Обновляет bSame операцией &= с GraphicsDesc.PrimitiveType == Other.GraphicsDesc.PrimitiveType && GraphicsDesc.VertexShader == Other.GraphicsDesc.VertexShader && GraphicsDesc.FragmentShader == Other.GraphicsDesc.FragmentShader && GraphicsDesc.GeometryShader == Other.GraphicsDesc.GeometryShader && GraphicsDesc.MeshShader == Other.GraphicsDesc.MeshShader && GraphicsDesc.AmplificationShader == Other.GraphicsDesc.AmplificationShader && GraphicsDesc.RenderTargetsActive == Other.GraphicsDesc.RenderTargetsActive && GraphicsDesc.MSAASamples == Other.GraphicsDesc.MSAASamples && GraphicsDesc.DepthStencilFormat == Other.GraphicsDesc.DepthStencilFormat && GraphicsDesc.DepthStencilFlags == Other.GraphicsDesc.DepthStencilFlags && GraphicsDesc.DepthLoad == Other.GraphicsDesc.DepthLoad && GraphicsDesc.DepthStore == Other.GraphicsDesc.DepthStore && GraphicsDesc.StencilLoad == Other.GraphicsDesc.StencilLoad && GraphicsDesc.StencilStore == Other.GraphicsDesc.StencilStore && GraphicsDesc.SubpassHint == Other.GraphicsDesc.SubpassHint && GraphicsDesc.SubpassIndex == Other.GraphicsDesc.SubpassIndex && GraphicsDesc.MultiViewCount == Other.GraphicsDesc.MultiViewCount && GraphicsDesc.bHasFragmentDensityAttachment == Other.GraphicsDesc.bHasFragmentDensityAttachment && GraphicsDesc.bAllowVariableRateShading == Other.GraphicsDesc.bAllowVariableRateShading && GraphicsDesc.ShadingRate == Other.GraphicsDesc.ShadingRate && GraphicsDesc.bDepthBounds == Other.GraphicsDesc.bDepthBounds && FMemory::Memcmp(&GraphicsDesc.BlendState, &Other.GraphicsDesc.BlendState, sizeof(FBlendStateInitializerRHI)) == 0 && FMemory::Memcmp(&GraphicsDesc.RasterizerState, &Other.GraphicsDesc.RasterizerState, sizeof(FPipelineFileCacheRasterizerState)) == 0 && FMemory::Memcmp(&GraphicsDesc.DepthStencilState, &Other.GraphicsDesc.DepthStencilState, sizeof(FDepthStencilStateInitializerRHI)) == 0 && FMemory::Memcmp(&GraphicsDesc.RenderTargetFormats, &Other.GraphicsDesc.RenderTargetFormats, sizeof(GraphicsDesc.RenderTargetFormats)) == 0 && FMemory::Memcmp(&GraphicsDesc.RenderTargetFlags, &Other.GraphicsDesc.RenderTargetFlags, sizeof(GraphicsDesc.RenderTargetFlags)) == 0
1663         Выходит из ближайшего цикла или switch — break;
1665       Ветка FPipelineCacheFileFormatPSO::DescriptorType::RayTracing
1667         Обновляет bSame операцией &= с RayTracingDesc == Other.RayTracingDesc
1668         Выходит из ближайшего цикла или switch — break;
1670       Ветка default
1672         Вызывает check(false)
1673         Выходит из ближайшего цикла или switch — break;
1678 Возвращает bSame
```

<a id="sym-1513549"></a>

## FPipelineCacheFileFormatPSO::FPipelineCacheFileFormatPSO

Source/Runtime/RHI/Private/PipelineFileCache.cpp, строка 1681 · function

```
FPipelineCacheFileFormatPSO::FPipelineCacheFileFormatPSO(const FPipelineCacheFileFormatPSO & Other)
```

AST · строки 1681–1713

```
1682 Инициализирует — : Type(Other.Type), PSOPrecacheResult(Other.PSOPrecacheResult) #if PSO_COOKONLY_DATA , UsageMask(Other.UsageMask) , BindCount(Other.BindCount)
1688 Выбор ветви — switch(Type)
1690   Ветка FPipelineCacheFileFormatPSO::DescriptorType::Compute
1693     Вызывает FMemory::Memcpy(&ComputeDesc, &Other.ComputeDesc, sizeof(ComputeDescriptor))
1694     Выходит из ближайшего цикла или switch — break;
1696   Ветка FPipelineCacheFileFormatPSO::DescriptorType::Graphics
1699     Вызывает FMemory::Memcpy(&GraphicsDesc, &Other.GraphicsDesc, sizeof(GraphicsDescriptor))
1700     Выходит из ближайшего цикла или switch — break;
1702   Ветка FPipelineCacheFileFormatPSO::DescriptorType::RayTracing
1704     Записывает в RayTracingDesc значение Other.RayTracingDesc
1705     Выходит из ближайшего цикла или switch — break;
1707   Ветка default
1709     Вызывает check(false)
1710     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1513550"></a>

## FPipelineCacheFileFormatPSO::operator =

Source/Runtime/RHI/Private/PipelineFileCache.cpp, строка 1715 · function

```
FPipelineCacheFileFormatPSO & FPipelineCacheFileFormatPSO::operator =(const FPipelineCacheFileFormatPSO & Other)
```

Границы Ctags · строки 1715–1752

```
1717 Если (this != &Other)
1719   Записывает в Type значение Other.Type
1720   Записывает в PSOPrecacheResult значение Other.PSOPrecacheResult
1721   Ветка препроцессора — #if PSO_COOKONLY_DATA
1722     Записывает в UsageMask значение Other.UsageMask
1723     Записывает в BindCount значение Other.BindCount
1725   Выбор ветви — switch(Type)
1727     Ветка FPipelineCacheFileFormatPSO::DescriptorType::Compute
1730       Вызывает FMemory::Memcpy(&ComputeDesc, &Other.ComputeDesc, sizeof(ComputeDescriptor))
1731       Выходит из ближайшего цикла или switch — break;
1733     Ветка FPipelineCacheFileFormatPSO::DescriptorType::Graphics
1736       Вызывает FMemory::Memcpy(&GraphicsDesc, &Other.GraphicsDesc, sizeof(GraphicsDescriptor))
1737       Выходит из ближайшего цикла или switch — break;
1739     Ветка FPipelineCacheFileFormatPSO::DescriptorType::RayTracing
1741       Записывает в RayTracingDesc значение Other.RayTracingDesc
1742       Выходит из ближайшего цикла или switch — break;
1744     Ветка default
1746       Вызывает check(false)
1747       Выходит из ближайшего цикла или switch — break;
1751 Возвращает *this
```

<a id="sym-1513551"></a>

## FPipelineCacheFileFormatTOC::FPipelineCacheFileFormatTOC

Source/Runtime/RHI/Private/PipelineFileCache.cpp, строка 1756 · function

```
FPipelineCacheFileFormatTOC::FPipelineCacheFileFormatTOC()
```

AST · строки 1756–1758

```
1757 Инициализирует — : SortedOrder(FPipelineFileCacheManager::PSOOrder::MostToLeastUsed)
1758 Пустое тело функции.
```

<a id="sym-1513552"></a>

## FPipelineCacheFileFormatTOC::DumpToLog

Source/Runtime/RHI/Private/PipelineFileCache.cpp, строка 1762 · function

```
void FPipelineCacheFileFormatTOC::DumpToLog() const
```

AST с фрагментами · строки 1762–1770

```
1764 Цикл — for (TMap<uint32, FPipelineCacheFileFormatPSOMetaData>::TConstIterator It(MetaData); It; ++It)
1766   Объявляет — const FPipelineCacheFileFormatPSOMetaData& dat = It.Value();
1767   Вызывает UE_LOG(LogRHI, VeryVerbose, TEXT("PSO hash %u - guid (%s), stats(FF %" INT64_FMT ", LF %" INT64_FMT ", bind %" INT64_FMT ")"), It.Key(), *dat.FileGuid.ToString(), dat.Stats.FirstFrameUsed, dat.Stats.LastFrameUsed, dat.Stats.TotalBindCount)
1769 Вызывает UE_LOGF(LogRHI, VeryVerbose, "Total PSOs %d", MetaData.Num())
```

<a id="sym-1513553"></a>

## operator <<

Source/Runtime/RHI/Private/PipelineFileCache.cpp, строка 1772 · function

```
FArchive & operator <<(FArchive & Ar,FPipelineCacheFileFormatTOC & Info)
```

Границы Ctags · строки 1772–1870

```
1779 Объявляет — bool bAllEntriesUseSameGuid = true;
1780 Объявляет — FGuid FirstEntryGuid;
1782 Если (Ar.IsLoading())
1784   Объявляет — uint64 TOCMagic = 0;
1785   Операция — Ar << TOCMagic
1786   Если (FPipelineCacheTOCFileFormatMagic != TOCMagic)
1788     Вызывает Ar.SetError()
1789     Возвращает Ar
1792   Объявляет — uint64 EOFMagic = 0;
1793   Объявляет — const int64 FileSize = Ar.TotalSize();
1794   Объявляет — const int64 FilePosition = Ar.Tell();
1795   Вызывает Ar.Seek(FileSize - sizeof(FPipelineCacheEOFFileFormatMagic))
1796   Операция — Ar << EOFMagic
1797   Вызывает Ar.Seek(FilePosition)
1799   Если (FPipelineCacheEOFFileFormatMagic != EOFMagic)
1801     Вызывает Ar.SetError()
1802     Возвращает Ar
1805 Иначе
1807   Объявляет — uint64 TOCMagic = FPipelineCacheTOCFileFormatMagic;
1808   Операция — Ar << TOCMagic
1811   Объявляет — bool bGuidSet = false;
1812   Цикл — for (TMap<uint32, FPipelineCacheFileFormatPSOMetaData>::TConstIterator It(Info.MetaData); It; ++It)
1814     Если (bGuidSet)
1816       Если (It.Value().FileGuid != FirstEntryGuid)
1818         Записывает в bAllEntriesUseSameGuid значение false
1819         Выходит из ближайшего цикла или switch — break;
1822     Иначе
1824       Записывает в FirstEntryGuid значение It.Value().FileGuid
1825       Записывает в bGuidSet значение true
1829   Если (!bGuidSet)
1831     Записывает в bAllEntriesUseSameGuid значение false
1835   Если (bAllEntriesUseSameGuid)
1837     Цикл — for (TMap<uint32, FPipelineCacheFileFormatPSOMetaData>::TIterator It(Info.MetaData); It; ++It)
1839       Записывает в It.Value().FileGuid значение FGuid()
1844 Объявляет — uint8 AllEntriesUseSameGuid = bAllEntriesUseSameGuid ? 1 : 0;
1845 Операция — Ar << AllEntriesUseSameGuid
1846 Записывает в bAllEntriesUseSameGuid значение AllEntriesUseSameGuid != 0
1848 Если (bAllEntriesUseSameGuid)
1850   Операция — Ar << FirstEntryGuid
1853 Операция — Ar << Info.SortedOrder
1854 Операция — Ar << Info.MetaData
1856 Если (Ar.IsSaving())
1858   Объявляет — uint64 EOFMagic = FPipelineCacheEOFFileFormatMagic;
1859   Операция — Ar << EOFMagic
1861 Иначе
1861   Если (bAllEntriesUseSameGuid)
1863     Цикл — for (TMap<uint32, FPipelineCacheFileFormatPSOMetaData>::TIterator It(Info.MetaData); It; ++It)
1865       Записывает в It.Value().FileGuid значение FirstEntryGuid
1869 Возвращает Ar
```

<a id="sym-1513554"></a>

## ShouldDeleteExistingUserCache

Source/Runtime/RHI/Private/PipelineFileCache.cpp, строка 1873 · function

```
bool ShouldDeleteExistingUserCache()
```

AST · строки 1873–1884

```
1875 Объявляет — static bool bOnce = false;
1876 Объявляет — static bool bCmdLineForce = false;
1877 Если (!bOnce)
1879   Записывает в bOnce значение true
1880   Записывает в bCmdLineForce значение FParse::Param(FCommandLine::Get(), TEXT("deleteuserpsocache")) || FParse::Param(FCommandLine::Get(), TEXT("logPSO"))
1881   Вызывает UE_CLOGF(bCmdLineForce, LogRHI, Warning, "****************************** Deleting user-writable PSO cache as requested on command line")
1883 Возвращает bCmdLineForce
```

<a id="sym-1513555"></a>

## FPipelineCacheFile::FPipelineCacheFile

Source/Runtime/RHI/Private/PipelineFileCache.cpp, строка 1911 · function

```
FPipelineCacheFile::FPipelineCacheFile()
```

AST · строки 1911–1915

```
1912 Инициализирует — : TOCOffset(0) , AsyncFileHandle(nullptr)
1914 Пустое тело функции.
```

<a id="sym-1513556"></a>

## FPipelineCacheFile::~FPipelineCacheFile

Source/Runtime/RHI/Private/PipelineFileCache.cpp, строка 1916 · function

```
FPipelineCacheFile::~FPipelineCacheFile()
```

AST · строки 1916–1919

```
1918 Вызывает DEC_MEMORY_STAT_BY(STAT_FileCacheMemory, TOC.MetaData.GetAllocatedSize())
```

<a id="sym-1513557"></a>

## FPipelineCacheFile::OpenPipelineFileCache

Source/Runtime/RHI/Private/PipelineFileCache.cpp, строка 1921 · function

```
bool FPipelineCacheFile::OpenPipelineFileCache(const FString & FilePath,EShaderPlatform ShaderPlatform,FGuid & Guid,TSharedPtr<IAsyncReadFileHandle,ESPMode::ThreadSafe> & Handle,FPipelineCacheFileFormatTOC & Content,uint64 & TOCOffsetOUT)
```

AST · строки 1921–2000

```
1923 Объявляет — bool bSuccess = false;
1925 Объявляет — FArchive* FileReader = IFileManager::Get().CreateFileReader(*FilePath);
1926 Если (FileReader)
1928   Вызывает FileReader->SetGameNetVer(FPipelineCacheFileFormatCurrentVersion)
1929   Объявляет — FPipelineCacheFileFormatHeader Header = {};
1930   Операция — *FileReader << Header
1931   Если (Header.Magic == FPipelineCacheFileFormatMagic && Header.Version == FPipelineCacheFileFormatCurrentVersion && Header.GameVersion == GameVersion && Header.Platform == ShaderPlatform)
1933     Вызывает check(Header.TableOffset > 0)
1934     Вызывает check(FileReader->TotalSize() > 0)
1936     Вызывает UE_LOGF(LogRHI, Log, "FPipelineCacheFile Header Game Version: %d", Header.GameVersion)
1937     Вызывает UE_LOGF(LogRHI, Log, "FPipelineCacheFile Header Engine Data Version: %d", Header.Version)
1938     Вызывает UE_LOGF(LogRHI, Log, "FPipelineCacheFile Header TOC Offset: %llu", Header.TableOffset)
1939     Вызывает UE_LOGF(LogRHI, Log, "FPipelineCacheFile File Size: %lld Bytes", FileReader->TotalSize())
1941     Если (Header.TableOffset < (uint64)FileReader->TotalSize())
1943       Вызывает FileReader->Seek(Header.TableOffset)
1944       Операция — *FileReader << Content
1947       Записывает в bSuccess значение !FileReader->IsError()
1950     Если (!bSuccess)
1952       Вызывает UE_LOGF(LogRHI, Log, "FPipelineCacheFile: %ls is corrupt reading TOC", *FilePath)
1955   Иначе
1957     Объявляет — bool bMagicMatch = (Header.Magic == FPipelineCacheFileFormatMagic);
1958     Объявляет — bool bVersionMatch = (Header.Version == FPipelineCacheFileFormatCurrentVersion);
1959     Объявляет — bool bGameVersionMatch = (Header.GameVersion == GameVersion);
1960     Объявляет — bool bSPMatch = (Header.Platform == ShaderPlatform);
1961     Вызывает UE_LOGF(LogRHI, Log, "FPipelineCacheFile: skipping %ls (different %ls%ls%ls%ls)", *FilePath, bMagicMatch ? TEXT("") : TEXT(" magic"), bVersionMatch ? TEXT("") : TEXT(" version"), bGameVersionMatch ? TEXT("") : TEXT(" gameversion"), bSPMatch ? TEXT("") : TEXT(" shaderplatform") )
1969   Если (!FileReader->Close())
1971     Записывает в bSuccess значение false
1974   Операция — delete FileReader
1975   Записывает в FileReader значение nullptr
1977   Если (bSuccess)
1979     Записывает в Handle значение MakeShareable(FPlatformFileManager::Get().GetPlatformFile().OpenAsyncRead(*FilePath))
1980     Если (Handle.IsValid())
1982       Вызывает UE_LOGF(LogRHI, Log, "Opened FPipelineCacheFile: %ls (GUID: %ls) with %d entries.", *FilePath, *Header.Guid.ToString(), Content.MetaData.Num())
1984       Записывает в Guid значение Header.Guid
1985       Записывает в TOCOffsetOUT значение Header.TableOffset
1987     Иначе
1989       Вызывает UE_LOGF(LogRHI, Log, "Failed to create async read file handle to FPipelineCacheFile: %ls (GUID: %ls)", *FilePath, *Header.Guid.ToString())
1990       Записывает в bSuccess значение false
1994 Иначе
1996   Вызывает UE_LOGF(LogRHI, Log, "Could not open FPipelineCacheFile: %ls", *FilePath)
1999 Возвращает bSuccess
```

<a id="sym-1513558"></a>

## FPipelineCacheFile::GarbageCollectUserCache

Source/Runtime/RHI/Private/PipelineFileCache.cpp, строка 2002 · function

```
void FPipelineCacheFile::GarbageCollectUserCache(FString const & UserCacheFilePath,const TSet<FGuid> & KnownGuids)
```

AST с фрагментами · строки 2002–2181

```
2004 Вызывает UE_LOGF(LogRHI, Log, "FPipelineCacheFile: GarbageCollectUserCache() Begin")
2005 Операция — ON_SCOPE_EXIT{ UE_LOGF(LogRHI, Log, "FPipelineCacheFile: GarbageCollectUserCache() End"); }
2007 Объявляет — int32 GCPeriodInDays = CVarPSOFileCacheUserCacheUnusedElementCheckPeriod.GetValueOnAnyThread();
2008 Если (GCPeriodInDays < 0)
2010   Вызывает UE_LOGF(LogRHI, Log, "User cache GC is disabled")
2011   Завершает вызов без значения
2014 Объявляет — FArchive* FileReader = IFileManager::Get().CreateFileReader(*UserCacheFilePath);
2015 Если (!FileReader)
2017   Вызывает UE_LOGF(LogRHI, Log, "No user cache file found")
2018   Завершает вызов без значения
2021 Операция — ON_SCOPE_EXIT { if (FileReader) { FileReader->Close(); delete FileReader; } }
2030 Вызывает FileReader->SetGameNetVer(FPipelineCacheFileFormatCurrentVersion)
2031 Объявляет — FPipelineCacheFileFormatHeader Header;
2032 Операция — *FileReader << Header
2034 Если (!(Header.Magic == FPipelineCacheFileFormatMagic && Header.Version == FPipelineCacheFileFormatCurrentVersion && Header.GameVersion == GameVersion && Header.Platform == ShaderPlatform))
2036   Вызывает UE_LOGF(LogRHI, Error, "File has invalid or out of date header")
2037   Завершает вызов без значения
2040 Объявляет — FTimespan GCPeriod = FTimespan::FromDays(GCPeriodInDays);
2041 Объявляет — int64 NextGCTime = Header.LastGCUnixTime + GCPeriod.GetTotalSeconds();
2042 Объявляет — const int64 UnixTime = GetCurrentUnixTime();
2043 Если (UnixTime < NextGCTime)
2045   Объявляет — const FTimespan TimespanToNextGC = FTimespan::FromSeconds(NextGCTime - UnixTime);
2046   Объявляет — const double DaysToNextGC = TimespanToNextGC.GetTotalDays();
2047   Вызывает UE_LOGF(LogRHI, Log, "Next GC on user cache is in %0.3f days.", DaysToNextGC)
2048   Завершает вызов без значения
2051 Объявляет — FPipelineCacheFileFormatTOC Content;
2052 Если (Header.TableOffset < (uint64)FileReader->TotalSize())
2054   Вызывает FileReader->Seek(Header.TableOffset)
2055   Операция — *FileReader << Content
2058   Если (FileReader->IsError())
2060     Вызывает UE_LOGF(LogRHI, Log, "Failed to read TOC")
2061     Завершает вызов без значения
2065 Объявляет — int64 StaleDays = CVarPSOFileCacheUserCacheUnusedElementRetainDays.GetValueOnAnyThread();
2066 Объявляет — FTimespan StaleTimespan = FTimespan::FromDays(StaleDays);
2067 Объявляет — int64 EvictionTime = UnixTime - (int64)StaleTimespan.GetTotalSeconds();
2069 Объявляет — auto EntryShouldBeRemovedFromUserCache = [&Header, FileGuid=this->FileGuid, EvictionTime,&KnownGuids](const FPipelineCacheFileFormatPSOMetaData& MetaData) { // Remove the element if it is in the user cache and the time has elapsed, or if it was in a cache that no longer exists. if (MetaData.FileGuid == Header.Guid) { return EvictionTime >= MetaData.LastUsedUnixTime; } else { // TODO: right now we do not have a way to supply known guids. // we use only the expired date check for now. // return !KnownGuids.Contains(MetaData.FileGuid); return EvictionTime >= MetaData.LastUsedUnixTime; } };
2085 Объявляет — int32 NumOutOfDateEntries = 0;
2086 Перебор — for (auto const& Entry : Content.MetaData)
2088   Если (EntryShouldBeRemovedFromUserCache(Entry.Value))
2090     Операция — NumOutOfDateEntries++
2094 Если (NumOutOfDateEntries == 0)
2096   Вызывает UE_LOGF(LogRHI, Log, "No out of date entries.")
2097   Завершает вызов без значения
2100 Если (NumOutOfDateEntries == Content.MetaData.Num())
2102   Вызывает FileReader->Close()
2103   Операция — delete FileReader
2104   Записывает в FileReader значение nullptr
2105   Если (IFileManager::Get().FileExists(*UserCacheFilePath))
2107     Вызывает IFileManager::Get().Delete(*UserCacheFilePath)
2109   Вызывает UE_LOGF(LogRHI, Log, "All entries are out of date, recreating cache.")
2110   Завершает вызов без значения
2113 Вызывает UE_LOGF(LogRHI, Log, "%d/%d elements are out of date, performing GC.", NumOutOfDateEntries, Content.MetaData.Num())
2115 Объявляет — TArray<uint8> Buffer;
2116 Объявляет — FMemoryWriter MemoryWriter(Buffer);
2117 Вызывает MemoryWriter.SetGameNetVer(FPipelineCacheFileFormatCurrentVersion)
2119 Объявляет — FPipelineCacheFileFormatHeader NewHeader = Header;
2120 Вызывает check(NewHeader.Magic == FPipelineCacheFileFormatMagic)
2121 Вызывает check(NewHeader.Platform == ShaderPlatform)
2122 Записывает в NewHeader.Version значение FPipelineCacheFileFormatCurrentVersion
2123 Записывает в NewHeader.LastGCUnixTime значение UnixTime
2124 Записывает в NewHeader.TableOffset значение 0
2125 Операция — MemoryWriter << NewHeader
2127 Объявляет — FPipelineCacheFileFormatTOC NewTOC;
2128 Записывает в NewTOC.SortedOrder значение Content.SortedOrder
2130 Перебор — for (auto const& Entry : Content.MetaData)
2132   Если (!EntryShouldBeRemovedFromUserCache(Entry.Value))
2135     Объявляет — FPipelineCacheFileFormatPSOMetaData NewEntry = Entry.Value;
2136     Если (Entry.Value.FileGuid == Header.Guid && Entry.Value.FileSize > 0)
2138       Записывает в NewEntry.FileSize значение Entry.Value.FileSize
2139       Записывает в NewEntry.FileOffset значение MemoryWriter.Tell()
2142       Объявляет — FPipelineCacheFileFormatPSO ExistingPSO;
2144       Вызывает FileReader->Seek(Entry.Value.FileOffset)
2145       Операция — *FileReader << ExistingPSO
2146       Операция — MemoryWriter << ExistingPSO
2148     Вызывает check(NewEntry.FileGuid != FGuid())
2149     Вызывает NewTOC.MetaData.Add(Entry.Key, NewEntry)
2153 Записывает в NewHeader.TableOffset значение MemoryWriter.Tell()
2154 Операция — MemoryWriter << NewTOC
2155 Вызывает MemoryWriter.Seek(0)
2156 Операция — MemoryWriter << NewHeader
2158 Вызывает UE_LOGF(LogRHI, Log, "Deleting existing cache file")
2160 Объявляет — int64 OriginalSize = FileReader->TotalSize();
2161 Вызывает FileReader->Close()
2162 Операция — delete FileReader
2163 Записывает в FileReader значение nullptr
2164 Если (IFileManager::Get().FileExists(*UserCacheFilePath))
2166   Вызывает IFileManager::Get().Delete(*UserCacheFilePath)
2169 Объявляет — FArchive* FileWriter = IFileManager::Get().CreateFileWriter(*UserCacheFilePath);
2170 Если (!FileWriter)
2172   Вызывает UE_LOGF(LogRHI, Log, "Unable to open new cache file for writing")
2173   Завершает вызов без значения
2176 Объявляет — int64 NewSize = MemoryWriter.TotalSize();
2177 Вызывает FileWriter->Serialize(Buffer.GetData(), MemoryWriter.TotalSize())
2178 Вызывает FileWriter->Close()
2179 Операция — delete FileWriter
2180 Вызывает UE_LOGF(LogRHI, Log, "Rewrote cache file. Old Size %lld, new size %lld (%lld byte reduction)", OriginalSize, NewSize, OriginalSize - NewSize)
```

<a id="sym-1513559"></a>

## FPipelineCacheFile::GarbageCollectUserCache::__anon3149fb8f0602

Source/Runtime/RHI/Private/PipelineFileCache.cpp, строка 2070 · function

```
FPipelineCacheFile::GarbageCollectUserCache::__anon3149fb8f0602(const FPipelineCacheFileFormatPSOMetaData& MetaData)
```

Лямбда AST · строки 2070–2083

```
2069 Захват лямбды — [&Header, FileGuid=this->FileGuid, EvictionTime,&KnownGuids]
2072 Если (MetaData.FileGuid == Header.Guid)
2074   Возвращает EvictionTime >= MetaData.LastUsedUnixTime
2076 Иначе
2081   Возвращает EvictionTime >= MetaData.LastUsedUnixTime
```

<a id="sym-1513560"></a>

## FPipelineCacheFile::OpenPipelineFileCache

Source/Runtime/RHI/Private/PipelineFileCache.cpp, строка 2183 · function

```
bool FPipelineCacheFile::OpenPipelineFileCache(FString const & NameIn,EShaderPlatform Platform,FGuid & OutGameFileGuid)
```

AST · строки 2183–2257

```
2185 Вызывает check(CacheStatus == EStatus::Unknown)
2187 Записывает в OutGameFileGuid значение FGuid()
2188 Записывает в TOC.SortedOrder значение FPipelineFileCacheManager::PSOOrder::Default
2189 Вызывает TOC.MetaData.Empty()
2191 Записывает в Name значение NameIn
2193 Записывает в ShaderPlatform значение Platform
2194 Записывает в PlatformName значение LegacyShaderPlatformToShaderFormat(Platform)
2196 Объявляет — FString GamePath = FPaths::ProjectContentDir() / TEXT("PipelineCaches") / ANSI_TO_TCHAR(FPlatformProperties::IniPlatformName()) / FString::Printf(TEXT("%s_%s.stable.upipelinecache"), *Name, *PlatformName.ToString());
2197 Объявляет — static bool bCommandLineNotStable = FParse::Param(FCommandLine::Get(), TEXT("nostablepipelinecache"));
2198 Если (bCommandLineNotStable)
2200   Вызывает GamePath.Empty()
2203 Объявляет — const bool bGameFileOk = OpenPipelineFileCache(GamePath, ShaderPlatform, FileGuid, AsyncFileHandle, TOC, TOCOffset);
2205 Если (bGameFileOk)
2207   Записывает в FilePath значение GamePath
2208   Записывает в OutGameFileGuid значение FileGuid
2209   Записывает в CacheStatus значение EStatus::BundledCache
2212 Если (bGameFileOk && GRHISupportsLazyShaderCodeLoading && CVarLazyLoadShadersWhenPSOCacheIsPresent.GetValueOnAnyThread())
2214   Вызывает UE_LOGF(LogRHI, Log, "Lazy loading from the shader code library is enabled.")
2215   Записывает в GRHILazyShaderCodeLoading значение true
2218 Ветка препроцессора — #if !UE_BUILD_SHIPPING
2219   Объявляет — uint32 InvalidEntryCount = 0;
2222 Перебор — for (auto const& Entry : TOC.MetaData)
2224   Объявляет — FPipelineStateStats* Stat = FPipelineFileCacheManager::Stats.FindRef(Entry.Key);
2225   Если (!Stat)
2227     Записывает в Stat значение new FPipelineStateStats
2228     Записывает в Stat->PSOHash значение Entry.Key
2229     Записывает в Stat->TotalBindCount значение -1
2230     Вызывает FPipelineFileCacheManager::Stats.Add(Entry.Key, Stat)
2233   Вызывает UE_CLOGF(!!FPipelineFileCacheManager::NewPSOUsage.Find(Entry.Key), LogRHI, Warning, "loaded PSOFC %ls contains entry (%u) previously marked as new ", *Name, (Entry.Key))
2235   Ветка препроцессора — #if !UE_BUILD_SHIPPING
2236     Если ((Entry.Value.EngineFlags & FPipelineCacheFlagInvalidPSO) != 0)
2238       Операция — ++InvalidEntryCount
2243 Ветка препроцессора — #if !UE_BUILD_SHIPPING
2244   Если (InvalidEntryCount > 0)
2246     Вызывает UE_LOGF(LogRHI, Warning, "Found %d / %d PSO entries marked as invalid.", InvalidEntryCount, TOC.MetaData.Num())
2250 Вызывает INC_MEMORY_STAT_BY(STAT_FileCacheMemory, TOC.MetaData.GetAllocatedSize())
2252 Вызывает UE_LOGF(LogRHI, VeryVerbose, "-- opened bundled %ls cache:", *NameIn)
2253 Вызывает TOC.DumpToLog()
2254 Вызывает UE_LOGF(LogRHI, VeryVerbose, "-- end of dump (%ls)", *NameIn)
2256 Возвращает bGameFileOk
```

<a id="sym-1513561"></a>

## FPipelineCacheFile::OpenUserPipelineFileCache

Source/Runtime/RHI/Private/PipelineFileCache.cpp, строка 2260 · function

```
bool FPipelineCacheFile::OpenUserPipelineFileCache(FString const & CacheNameIn,EShaderPlatform Platform)
```

AST · строки 2260–2368

```
2262 Объявляет — bool bUserFileOk = false;
2264 Если (CacheStatus == EStatus::Unknown)
2266   Вызывает SET_DWORD_STAT(STAT_TotalGraphicsPipelineStateCount, 0)
2267   Вызывает SET_DWORD_STAT(STAT_TotalComputePipelineStateCount, 0)
2268   Вызывает SET_DWORD_STAT(STAT_TotalRayTracingPipelineStateCount, 0)
2269   Вызывает SET_DWORD_STAT(STAT_SerializedGraphicsPipelineStateCount, 0)
2270   Вызывает SET_DWORD_STAT(STAT_SerializedComputePipelineStateCount, 0)
2271   Вызывает SET_DWORD_STAT(STAT_NewGraphicsPipelineStateCount, 0)
2272   Вызывает SET_DWORD_STAT(STAT_NewComputePipelineStateCount, 0)
2273   Вызывает SET_DWORD_STAT(STAT_NewRayTracingPipelineStateCount, 0)
2276   Записывает в TOC.SortedOrder значение FPipelineFileCacheManager::PSOOrder::Default
2277   Вызывает TOC.MetaData.Empty()
2279   Записывает в Name значение CacheNameIn
2281   Записывает в ShaderPlatform значение Platform
2282   Записывает в PlatformName значение LegacyShaderPlatformToShaderFormat(Platform)
2285   Объявляет — FGuid UniqueFileGuid;
2286   Вызывает FPlatformMisc::CreateGuid(UniqueFileGuid)
2288   Записывает в RecordingFilename значение FString::Printf(TEXT("%s-CL-%u-"), *FEngineVersion::Current().GetBranchDescriptor(), FEngineVersion::Current().GetChangelist())
2289   Обновляет RecordingFilename операцией += с FString::Printf(TEXT("%s_%s_%s.rec.upipelinecache"), *Name, *PlatformName.ToString(), *UniqueFileGuid.ToString())
2290   Записывает в RecordingFilename значение FPaths::ProjectSavedDir() / TEXT("CollectedPSOs") / RecordingFilename
2292   Вызывает UE_LOGF(LogRHI, Log, "Base name for record PSOs is %ls", *RecordingFilename)
2293   Записывает в FilePath значение FPaths::ProjectSavedDir() / FString::Printf(TEXT("%s_%s.upipelinecache"), *Name, *PlatformName.ToString())
2295   Если (ShouldDeleteExistingUserCache())
2297     Вызывает UE_LOGF(LogRHI, Log, "Deleting FPipelineCacheFile: %ls", *FilePath)
2298     Если (IFileManager::Get().FileExists(*FilePath))
2300       Вызывает IFileManager::Get().Delete(*FilePath)
2304   Объявляет — FString JournalPath = FilePath + JOURNAL_FILE_EXTENSION;
2305   Объявляет — bool const bJournalFileExists = IFileManager::Get().FileExists(*JournalPath);
2306   Если (bJournalFileExists || ShouldDeleteExistingUserCache())
2308     Вызывает UE_LOGF(LogRHI, Log, "Deleting FPipelineCacheFile: %ls", *FilePath)
2310     Если (IFileManager::Get().FileExists(*FilePath))
2312       Вызывает IFileManager::Get().Delete(*FilePath)
2314     Если (bJournalFileExists)
2316       Вызывает IFileManager::Get().Delete(*JournalPath)
2322   Объявляет — TSet<FGuid> KnownGuids;
2323   Вызывает GarbageCollectUserCache(FilePath, KnownGuids)
2325   Объявляет — FPipelineCacheFileFormatTOC UserTOC;
2326   Записывает в bUserFileOk значение OpenPipelineFileCache(FilePath, ShaderPlatform, FileGuid, AsyncFileHandle, TOC, TOCOffset)
2327   Записывает в CacheStatus значение bUserFileOk ? EStatus::UserCacheOpened : EStatus::NewUserCache
2329   Если (!bUserFileOk)
2331     Записывает в FileGuid значение FGuid::NewGuid()
2333     Вызывает IFileManager::Get().Delete(*FilePath)
2334     Записывает в TOCOffset значение 0
2337   Ветка препроцессора — #if !UE_BUILD_SHIPPING
2338     Объявляет — uint32 InvalidEntryCount = 0;
2341   Перебор — for (auto const& Entry : TOC.MetaData)
2343     Объявляет — FPipelineStateStats* Stat = FPipelineFileCacheManager::Stats.FindRef(Entry.Key);
2344     Если (!Stat)
2346       Записывает в Stat значение new FPipelineStateStats
2347       Записывает в Stat->PSOHash значение Entry.Key
2348       Записывает в Stat->TotalBindCount значение -1
2349       Вызывает FPipelineFileCacheManager::Stats.Add(Entry.Key, Stat)
2351     Ветка препроцессора — #if !UE_BUILD_SHIPPING
2352       Если ((Entry.Value.EngineFlags & FPipelineCacheFlagInvalidPSO) != 0)
2354         Операция — ++InvalidEntryCount
2359   Ветка препроцессора — #if !UE_BUILD_SHIPPING
2360     Если (InvalidEntryCount > 0)
2362       Вызывает UE_LOGF(LogRHI, Warning, "Found %d / %d PSO entries marked as invalid.", InvalidEntryCount, TOC.MetaData.Num())
2366 Вызывает INC_MEMORY_STAT_BY(STAT_FileCacheMemory, TOC.MetaData.GetAllocatedSize())
2367 Возвращает bUserFileOk
```

<a id="sym-1513562"></a>

## FPipelineCacheFile::MergePSOUsageToMetaData

Source/Runtime/RHI/Private/PipelineFileCache.cpp, строка 2370 · function

```
void FPipelineCacheFile::MergePSOUsageToMetaData(TMap<uint32,FPSOUsageData> & NewPSOUsage,TMap<uint32,FPipelineCacheFileFormatPSOMetaData> & MetaData,int64 CurrentUnixTime,bool bRemoveUpdatedentries=false)
```

AST · строки 2370–2390

```
2372 Цикл — for(auto It = NewPSOUsage.CreateIterator(); It; ++It)
2374   Объявляет — auto& MaskEntry = *It;
2377   Объявляет — auto* PSOMetaData = MetaData.Find(MaskEntry.Key);
2378   Если (PSOMetaData != nullptr)
2380     Обновляет PSOMetaData->UsageMask операцией |= с MaskEntry.Value.UsageMask
2381     Обновляет PSOMetaData->EngineFlags операцией |= с MaskEntry.Value.EngineFlags
2382     Записывает в PSOMetaData->LastUsedUnixTime значение CurrentUnixTime
2384     Если (bRemoveUpdatedentries)
2386       Вызывает It.RemoveCurrent()
```

<a id="sym-1513563"></a>

## FPipelineCacheFile::SavePipelineFileCache

Source/Runtime/RHI/Private/PipelineFileCache.cpp, строка 2392 · function

```
bool FPipelineCacheFile::SavePipelineFileCache(FPipelineFileCacheManager::SaveMode Mode,TMap<uint32,FPipelineStateStats * > const & Stats,TMap<uint32,FPipelineCacheFileFormatPSO> & NewEntries,FPipelineFileCacheManager::PSOOrder Order,TMap<uint32,FPSOUsageData> & NewPSOUsage)
```

AST с фрагментами · строки 2392–2853

```
2394 Вызывает check(CacheStatus == EStatus::NewUserCache || CacheStatus == EStatus::UserCacheOpened)
2396 Вызывает DEC_MEMORY_STAT_BY(STAT_FileCacheMemory, TOC.MetaData.GetAllocatedSize())
2397 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_SavePipelineFileCache)
2398 Объявляет — double StartTime = FPlatformTime::Seconds();
2399 Объявляет — FString SaveFilePath = FilePath;
2401 Если (FPipelineFileCacheManager::SaveMode::BoundPSOsOnly == Mode)
2403   Записывает в SaveFilePath значение GetRecordingFilename()
2406 Объявляет — bool bFileWriteSuccess = false;
2407 Объявляет — bool bPerformWrite = true;
2408 Если (FPipelineFileCacheManager::SaveMode::Incremental == Mode)
2410   Записывает в bPerformWrite значение NewEntries.Num() || Order != TOC.SortedOrder || NewPSOUsage.Num()
2411   Записывает в bFileWriteSuccess значение !bPerformWrite
2414 Если (bPerformWrite)
2416   Объявляет — uint32 NumNewEntries = 0;
2418   Объявляет — int64 UnixTime = GetCurrentUnixTime();
2419   Объявляет — FString JournalPath;
2420   Если (Mode != FPipelineFileCacheManager::SaveMode::BoundPSOsOnly)
2422     Записывает в JournalPath значение SaveFilePath + JOURNAL_FILE_EXTENSION
2423     Объявляет — FArchive* JournalWriter = IFileManager::Get().CreateFileWriter(*JournalPath);
2424     Вызывает check(JournalWriter)
2428     Объявляет — FPipelineCacheFileFormatHeader Header;
2430     Записывает в Header.Magic значение FPipelineCacheFileFormatMagic
2431     Записывает в Header.Version значение FPipelineCacheFileFormatCurrentVersion
2432     Записывает в Header.GameVersion значение GameVersion
2433     Записывает в Header.Platform значение ShaderPlatform
2434     Записывает в Header.Guid значение FileGuid
2435     Записывает в Header.TableOffset значение 0
2436     Записывает в Header.LastGCUnixTime значение UnixTime
2438     Операция — *JournalWriter << Header
2441     Вызывает check(!JournalWriter->IsError())
2442     Вызывает JournalWriter->Close()
2443     Операция — delete JournalWriter
2444     Записывает в bPerformWrite значение IFileManager::Get().FileExists(*JournalPath)
2446   Если (bPerformWrite)
2448     Операция — struct FMemoryReaderAndMemory { // Non-copyable FMemoryReaderAndMemory(const FMemoryReaderAndMemory&) = delete; FMemoryReaderAndMemory& operator=(const FMemoryReaderAndMemory&) = delete; TArray<uint8> Bytes; TUniquePtr<FMemoryReader> Reader; explicit FMemoryReaderAndMemory(FPipelineCacheFile* PipelineFile) { if(PipelineFile) { int64 FileSize = IFileManager::Get().FileSize(*PipelineFile->FilePath); if (FileSize > 0) { Bytes.SetNumUninitialized(FileSize); if (PipelineFile->AsyncFileHandle.IsValid()) { IAsyncReadRequest* Request = PipelineFile->AsyncFileHandle->ReadRequest(0, FileSize, AIOP_Normal, nullptr, Bytes.GetData()); Request->WaitCompletion(); delete Request; UE_LOG(LogRHI, VeryVerbose, TEXT("1 Opening %s as guid %s, size %" INT64_FMT), *PipelineFile->FilePath, *PipelineFile->GetFileGuid().ToString(), FileSize); } else { bool bReadOK = FFileHelper::LoadFileToArray(Bytes, *PipelineFile->FilePath); UE_LOG(LogRHI, VeryVerbose, TEXT("2 Opening %s as guid %s, size %" INT64_FMT), *PipelineFile->FilePath, *PipelineFile->GetFileGuid().ToString(), FileSize); UE_CLOGF(!bReadOK, LogRHI, Warning, "Failed to read %lld bytes from %ls while re-saving the PipelineFileCache!", FileSize, *PipelineFile->FilePath); } Reader = MakeUnique<FMemoryReader>(Bytes); Reader->SetGameNetVer(FPipelineCacheFileFormatCurrentVersion); } } } FMemoryReader* GetReader() { return Reader.Get(); } }
2485     Объявляет — TMap<FGuid, TUniquePtr<FMemoryReaderAndMemory>> GuidToFileCacheReader;
2487     Объявляет — auto GetFileCacheReaderFromGuid = [&GuidToFileCacheReader](const FGuid& guid) { check(guid != FGuid()); if(!GuidToFileCacheReader.Contains(guid)) { const FString& FoundKey = FPipelineFileCacheManager::GameGuidToCacheKey.FindRef(guid); FPipelineCacheFile* FoundPipelineFile = FPipelineFileCacheManager::GetPipelineCacheFileFromKey(FoundKey); GuidToFileCacheReader.Add(guid, MakeUnique<FMemoryReaderAndMemory>(FoundPipelineFile)); } if (TUniquePtr<FMemoryReaderAndMemory>* Found = GuidToFileCacheReader.Find(guid)) { return (*Found)->GetReader(); } checkNoEntry(); return static_cast<FMemoryReader*>(nullptr); };
2508     Объявляет — TArray<uint8> SaveBytes;
2509     Объявляет — FArchive* FileWriter;
2510     Объявляет — bool bUseMemoryWriter = (Mode == FPipelineFileCacheManager::SaveMode::BoundPSOsOnly);
2511     Объявляет — FString TempPath = SaveFilePath;
2515     Если ((PLATFORM_APPLE || PLATFORM_ANDROID) && Mode != FPipelineFileCacheManager::SaveMode::Incremental)
2517       Обновляет TempPath операцией += с TEXT(".tmp")
2519     Если (bUseMemoryWriter)
2521       Записывает в FileWriter значение new FMemoryWriter(SaveBytes, true, false, FName(*SaveFilePath))
2523     Иначе
2527       Вызывает IFileManager::Get().MakeDirectory(*FPaths::GetPath(TempPath), true)
2528       Записывает в FileWriter значение IFileManager::Get().CreateFileWriter(*TempPath, FILEWRITE_Append)
2530     Если (FileWriter)
2532       Вызывает FileWriter->SetGameNetVer(FPipelineCacheFileFormatCurrentVersion)
2533       Вызывает FileWriter->Seek(0)
2536       Объявляет — FPipelineCacheFileFormatHeader Header;
2538       Записывает в Header.Magic значение FPipelineCacheFileFormatMagic
2539       Записывает в Header.Version значение FPipelineCacheFileFormatCurrentVersion
2540       Записывает в Header.GameVersion значение GameVersion
2541       Записывает в Header.Platform значение ShaderPlatform
2542       Записывает в Header.Guid значение FileGuid
2543       Записывает в Header.TableOffset значение 0
2544       Записывает в Header.LastGCUnixTime значение UnixTime
2546       Операция — *FileWriter << Header
2548       Записывает в TOCOffset значение FMath::Max(TOCOffset, (uint64)FileWriter->Tell())
2551       Объявляет — uint32 TotalEntries = 0;
2552       Объявляет — uint32 ConsolidatedEntries = 0;
2553       Объявляет — uint32 RemovedEntries = 0;
2554       Выбор ветви — switch (Mode)
2558         Ветка FPipelineFileCacheManager::SaveMode::Incremental
2561           Объявляет — uint64 PSOOffset = TOCOffset;
2563           Вызывает FileWriter->Seek(PSOOffset)
2566           Цикл — for(auto It = NewEntries.CreateIterator(); It; ++It)
2568             Объявляет — FPipelineCacheFileFormatPSO& NewEntry = It->Value;
2570             Объявляет — uint32 PSOHash = It->Key;
2572             Объявляет — bool bFound = FPipelineFileCacheManager::IsPSOEntryCached(NewEntry, nullptr);
2573             Если (bFound)
2576               Вызывает UE_LOGF(LogRHI, Display, "Incrementally saving new PSOs but entry (%u), is already cached..", PSOHash)
2579             Объявляет — FPipelineStateStats const* Stat = Stats.FindRef(PSOHash);
2580             Если (Stat && Stat->TotalBindCount > 0)
2582               Объявляет — FPipelineCacheFileFormatPSOMetaData Meta;
2583               Записывает в Meta.Stats.PSOHash значение PSOHash
2584               Записывает в Meta.FileOffset значение PSOOffset
2585               Записывает в Meta.FileGuid значение FileGuid
2586               Вызывает Meta.AddShaders(NewEntry)
2588               Объявляет — TArray<uint8> Bytes;
2589               Объявляет — FMemoryWriter Wr(Bytes);
2590               Вызывает Wr.SetGameNetVer(FPipelineCacheFileFormatCurrentVersion)
2591               Операция — Wr << NewEntry
2593               Вызывает FileWriter->Serialize(Bytes.GetData(), Wr.TotalSize())
2595               Записывает в Meta.FileSize значение Wr.TotalSize()
2597               Вызывает check(Meta.FileGuid != FGuid())
2598               Вызывает TOC.MetaData.Add(PSOHash, Meta)
2599               Обновляет PSOOffset операцией += с Meta.FileSize
2601               Вызывает check(PSOOffset == FileWriter->Tell())
2603               Операция — NumNewEntries++
2605               Вызывает It.RemoveCurrent()
2606               Вызывает UE_LOGF(LogRHI, VeryVerbose, "Incremental save is appending new PSOs (%u)", PSOHash)
2610           Записывает в TotalEntries значение TOC.MetaData.Num()
2612           Если (Order != FPipelineFileCacheManager::PSOOrder::Default)
2614             Вызывает SortMetaData(TOC.MetaData, Order)
2615             Записывает в TOC.SortedOrder значение Order
2617           Иначе
2620             Записывает в TOC.SortedOrder значение FPipelineFileCacheManager::PSOOrder::Default
2624           Вызывает MergePSOUsageToMetaData(NewPSOUsage, TOC.MetaData, UnixTime, true)
2626           Записывает в Header.TableOffset значение PSOOffset
2627           Записывает в TOCOffset значение PSOOffset
2629           Вызывает FileWriter->Seek(Header.TableOffset)
2631           Объявляет — FPipelineCacheFileFormatTOC TempTOC = TOC;
2632           Операция — *FileWriter << TempTOC
2633           Выходит из ближайшего цикла или switch — break;
2637         Ветка FPipelineFileCacheManager::SaveMode::BoundPSOsOnly
2639           Объявляет — FPipelineCacheFileFormatTOC TempTOC;
2641           Перебор — for (TPair<FString, TUniquePtr<class FPipelineCacheFile>>& PipelineCachePair : FPipelineFileCacheManager::FileCacheMap)
2643             Вызывает TempTOC.MetaData.Append(PipelineCachePair.Value->TOC.MetaData)
2646           Объявляет — TMap<uint32, FPipelineCacheFileFormatPSO> PSOs;
2648           Записывает в Header.Guid значение FGuid::NewGuid()
2650           Перебор — for (auto& Entry : NewEntries)
2652             Объявляет — FPipelineCacheFileFormatPSOMetaData Meta;
2653             Записывает в Meta.Stats.PSOHash значение Entry.Key
2654             Записывает в Meta.FileOffset значение 0
2655             Записывает в Meta.FileSize значение 0
2656             Записывает в Meta.FileGuid значение Header.Guid
2657             Вызывает Meta.AddShaders(Entry.Value)
2658             Вызывает check(Meta.FileGuid != FGuid())
2660             Вызывает TempTOC.MetaData.Add(Meta.Stats.PSOHash, Meta)
2661             Вызывает PSOs.Add(Entry.Key, Entry.Value)
2665           Вызывает MergePSOUsageToMetaData(NewPSOUsage, TempTOC.MetaData, UnixTime)
2667           Перебор — for (auto& Pair : Stats)
2669             Объявляет — auto* MetaPtr = TempTOC.MetaData.Find(Pair.Key);
2670             Если (MetaPtr)
2672               Объявляет — auto& Meta = *MetaPtr;
2673               Вызывает check(Meta.Stats.PSOHash == Pair.Value->PSOHash)
2674               Обновляет Meta.Stats.CreateCount операцией += с Pair.Value->CreateCount
2675               Если (Pair.Value->FirstFrameUsed > Meta.Stats.FirstFrameUsed)
2677                 Записывает в Meta.Stats.FirstFrameUsed значение Pair.Value->FirstFrameUsed
2679               Если (Pair.Value->LastFrameUsed > Meta.Stats.LastFrameUsed)
2681                 Записывает в Meta.Stats.LastFrameUsed значение Pair.Value->LastFrameUsed
2683               Записывает в Meta.Stats.TotalBindCount значение (int64)FMath::Min((uint64)INT64_MAX, (uint64)FMath::Max(Meta.Stats.TotalBindCount, 0ll) + (uint64)FMath::Max(Pair.Value->TotalBindCount, 0ll))
2687           Цикл — for (auto It = TempTOC.MetaData.CreateIterator(); It; ++It)
2689             Объявляет — FPipelineStateStats const* Stat = Stats.FindRef(It->Key);
2691             Объявляет — bool bUsed = (Stat && (Stat->TotalBindCount > 0));
2692             Если (bUsed)
2694               Если (!PSOs.Contains(It->Key))
2696                 Вызывает check(It->Value.FileSize > 0)
2697                 Объявляет — FMemoryReader* Reader = GetFileCacheReaderFromGuid(It->Value.FileGuid);
2698                 Если (Reader)
2700                   Вызывает UE_LOG(LogRHI, VeryVerbose, TEXT("reading PSO (%u) from guid %s, Off %" UINT64_FMT " // %" INT64_FMT), It->Key, *It->Value.FileGuid.ToString(), (It->Value.FileOffset), Reader->TotalSize())
2701                   Вызывает check(It->Value.FileOffset < (uint32)Reader->TotalSize())
2702                   Вызывает Reader->Seek(It->Value.FileOffset)
2704                   Объявляет — FPipelineCacheFileFormatPSO PSO;
2705                   Операция — (*Reader) << PSO
2707                   Вызывает PSOs.Add(It->Key, PSO)
2709                 Иначе
2711                   Объявляет — FString GameGuids;
2712                   Вызывает Algo::ForEach(FPipelineFileCacheManager::FileCacheMap, [&GameGuids](auto& MapPair) { GameGuids += FString::Printf(TEXT("[%s - %s]"), *MapPair.Value->Name, *MapPair.Value->FileGuid.ToString()); })
2713                   Вызывает UE_LOG(LogRHI, Display, \ TEXT("Trying to reconcile from unknown file GUID: %s but bound log file is: %s user file is: %s and the currently known game files are: %s - this means you have stale entries in a local cache file or the relevant game content file is yet to be mounted."), \ *(It->Value.FileGuid.ToString()), *(Header.Guid.ToString()), *(FileGuid.ToString()), *(GameGuids))
2717                   Операция — RemovedEntries++
2718                   Вызывает It.RemoveCurrent()
2722             Иначе
2724               Операция — RemovedEntries++
2725               Вызывает It.RemoveCurrent()
2728           Записывает в TotalEntries значение TempTOC.MetaData.Num()
2730           Вызывает SortMetaData(TempTOC.MetaData, Order)
2731           Записывает в TempTOC.SortedOrder значение Order
2733           Объявляет — uint64 TempTOCOffset = (uint64)FileWriter->Tell();
2735           Объявляет — uint64 PSOOffset = TempTOCOffset;
2737           Перебор — for (auto& Entry : TempTOC.MetaData)
2739             Объявляет — FPipelineCacheFileFormatPSO& PSO = PSOs.FindChecked(Entry.Key);
2741             Вызывает FileWriter->Seek(PSOOffset)
2743             Записывает в Entry.Value.FileGuid значение Header.Guid
2744             Записывает в Entry.Value.FileOffset значение PSOOffset
2746             Объявляет — int64 At = FileWriter->Tell();
2748             Операция — (*FileWriter) << PSO
2750             Записывает в Entry.Value.FileSize значение FileWriter->Tell() - At
2752             Обновляет PSOOffset операцией += с Entry.Value.FileSize
2753             Вызывает check(PSOOffset == FileWriter->Tell())
2755             Операция — NumNewEntries++
2758           Записывает в Header.TableOffset значение PSOOffset
2759           Записывает в TempTOCOffset значение PSOOffset
2761           Вызывает FileWriter->Seek(Header.TableOffset)
2762           Операция — *FileWriter << TempTOC
2764           Выходит из ближайшего цикла или switch — break;
2766         Ветка default
2768           Вызывает check(false)
2769           Выходит из ближайшего цикла или switch — break;
2774       Вызывает FileWriter->Seek(0)
2775       Операция — *FileWriter << Header
2777       Вызывает FileWriter->Flush()
2779       Записывает в bFileWriteSuccess значение !FileWriter->IsError()
2781       Если (!FileWriter->Close())
2783         Записывает в bFileWriteSuccess значение false
2785       Если (bFileWriteSuccess && bUseMemoryWriter)
2787         Если (TotalEntries > 0)
2789           Записывает в bFileWriteSuccess значение FFileHelper::SaveArrayToFile(SaveBytes, *TempPath)
2791         Иначе
2793           Операция — delete FileWriter
2794           Объявляет — float ThisTimeMS = float(FPlatformTime::Seconds() - StartTime) * 1000.0f;
2795           Вызывает UE_LOGF(LogRHI, Log, "FPipelineFileCacheManager skipping saving empty .upipelinecache (took %6.2fms): %ls.", ThisTimeMS, *SaveFilePath)
2796           Возвращает false
2800       Если (bFileWriteSuccess)
2802         Операция — delete FileWriter
2805         Если ((SaveFilePath == TempPath) || IFileManager::Get().Move(*SaveFilePath, *TempPath, true, true, true, true))
2807           Объявляет — float ThisTimeMS = float(FPlatformTime::Seconds() - StartTime) * 1000.0f;
2809           Объявляет — TCHAR const* ModeName = nullptr;
2810           Выбор ветви — switch (Mode)
2812             Ветка default
2813               Вызывает checkNoEntry()
2814             Ветка FPipelineFileCacheManager::SaveMode::Incremental
2815               Записывает в ModeName значение TEXT("Incremental")
2816               Выходит из ближайшего цикла или switch — break;
2817             Ветка FPipelineFileCacheManager::SaveMode::BoundPSOsOnly
2818               Записывает в ModeName значение TEXT("BoundPSOsOnly")
2819               Выходит из ближайшего цикла или switch — break;
2821           Вызывает UE_LOGF(LogRHI, Log, "FPipelineFileCacheManager %ls saved %u total, %u new, %u removed, %u cons .upipelinecache (took %6.2fms): %ls.", ModeName, TotalEntries, NumNewEntries, RemovedEntries, ConsolidatedEntries, ThisTimeMS, *SaveFilePath)
2823           Если (JournalPath.Len())
2825             Вызывает IFileManager::Get().Delete(*JournalPath)
2828         Иначе
2830           Объявляет — float ThisTimeMS = float(FPlatformTime::Seconds() - StartTime) * 1000.0f;
2831           Вызывает UE_LOGF(LogRHI, Error, "Failed to move .upipelinecache from %ls to %ls (took %6.2fms).", *TempPath, *SaveFilePath, ThisTimeMS)
2834       Иначе
2836         Операция — delete FileWriter
2837         Вызывает IFileManager::Get().Delete(*TempPath)
2838         Объявляет — float ThisTimeMS = float(FPlatformTime::Seconds() - StartTime) * 1000.0f;
2839         Вызывает UE_LOGF(LogRHI, Error, "Failed to write .upipelinecache, (took %6.2fms): %ls.", ThisTimeMS, *SaveFilePath)
2843     Иначе
2845       Вызывает UE_LOGF(LogRHI, Error, "Failed to open .upipelinecache for write: %ls.", *SaveFilePath)
2850 Вызывает INC_MEMORY_STAT_BY(STAT_FileCacheMemory, TOC.MetaData.GetAllocatedSize())
2852 Возвращает bFileWriteSuccess
```

<a id="sym-1513564"></a>

## FPipelineCacheFile::SavePipelineFileCache::FMemoryReaderAndMemory::FMemoryReaderAndMemory

Source/Runtime/RHI/Private/PipelineFileCache.cpp, строка 2451 · prototype

```
FPipelineCacheFile::SavePipelineFileCache::FMemoryReaderAndMemory::FMemoryReaderAndMemory(const FMemoryReaderAndMemory &)
```

Явное объявление · строки 2451–2451

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1513565"></a>

## FPipelineCacheFile::SavePipelineFileCache::FMemoryReaderAndMemory::operator =

Source/Runtime/RHI/Private/PipelineFileCache.cpp, строка 2452 · prototype

```
FMemoryReaderAndMemory & FPipelineCacheFile::SavePipelineFileCache::FMemoryReaderAndMemory::operator =(const FMemoryReaderAndMemory &)
```

Явное объявление · строки 2452–2452

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1513566"></a>

## FPipelineCacheFile::SavePipelineFileCache::FMemoryReaderAndMemory::FMemoryReaderAndMemory

Source/Runtime/RHI/Private/PipelineFileCache.cpp, строка 2456 · function

```
FPipelineCacheFile::SavePipelineFileCache::FMemoryReaderAndMemory::FMemoryReaderAndMemory(FPipelineCacheFile * PipelineFile)
```

AST с фрагментами · строки 2456–2481

```
2458 Если (PipelineFile)
2460   Объявляет — int64 FileSize = IFileManager::Get().FileSize(*PipelineFile->FilePath);
2461   Если (FileSize > 0)
2463     Вызывает Bytes.SetNumUninitialized(FileSize)
2464     Если (PipelineFile->AsyncFileHandle.IsValid())
2466       Объявляет — IAsyncReadRequest* Request = PipelineFile->AsyncFileHandle->ReadRequest(0, FileSize, AIOP_Normal, nullptr, Bytes.GetData());
2467       Вызывает Request->WaitCompletion()
2468       Операция — delete Request
2469       Вызывает UE_LOG(LogRHI, VeryVerbose, TEXT("1 Opening %s as guid %s, size %" INT64_FMT), *PipelineFile->FilePath, *PipelineFile->GetFileGuid().ToString(), FileSize)
2471     Иначе
2473       Объявляет — bool bReadOK = FFileHelper::LoadFileToArray(Bytes, *PipelineFile->FilePath);
2474       Вызывает UE_LOG(LogRHI, VeryVerbose, TEXT("2 Opening %s as guid %s, size %" INT64_FMT), *PipelineFile->FilePath, *PipelineFile->GetFileGuid().ToString(), FileSize)
2475       Вызывает UE_CLOGF(!bReadOK, LogRHI, Warning, "Failed to read %lld bytes from %ls while re-saving the PipelineFileCache!", FileSize, *PipelineFile->FilePath)
2477     Записывает в Reader значение MakeUnique<FMemoryReader>(Bytes)
2478     Вызывает Reader->SetGameNetVer(FPipelineCacheFileFormatCurrentVersion)
```

<a id="sym-1513567"></a>

## FPipelineCacheFile::SavePipelineFileCache::FMemoryReaderAndMemory::GetReader

Source/Runtime/RHI/Private/PipelineFileCache.cpp, строка 2482 · function

```
FMemoryReader * FPipelineCacheFile::SavePipelineFileCache::FMemoryReaderAndMemory::GetReader()
```

Возвращает результат Reader.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2482–2482

```
2482 Возвращает Reader.Get()
```

<a id="sym-1513568"></a>

## FPipelineCacheFile::SavePipelineFileCache::__anon3149fb8f0702

Source/Runtime/RHI/Private/PipelineFileCache.cpp, строка 2488 · function

```
FPipelineCacheFile::SavePipelineFileCache::__anon3149fb8f0702(const FGuid& guid)
```

Лямбда AST · строки 2488–2505

```
2487 Захват лямбды — [&GuidToFileCacheReader]
2489 Вызывает check(guid != FGuid())
2490 Если (!GuidToFileCacheReader.Contains(guid))
2492   Объявляет — const FString& FoundKey = FPipelineFileCacheManager::GameGuidToCacheKey.FindRef(guid);
2494   Объявляет — FPipelineCacheFile* FoundPipelineFile = FPipelineFileCacheManager::GetPipelineCacheFileFromKey(FoundKey);
2496   Вызывает GuidToFileCacheReader.Add(guid, MakeUnique<FMemoryReaderAndMemory>(FoundPipelineFile))
2499 Если (TUniquePtr<FMemoryReaderAndMemory>* Found = GuidToFileCacheReader.Find(guid))
2501   Возвращает (*Found)->GetReader()
2503 Вызывает checkNoEntry()
2504 Возвращает static_cast<FMemoryReader*>(nullptr)
```

<a id="sym-1513569"></a>

## FPipelineCacheFile::SavePipelineFileCache::__anon3149fb8f0802

Source/Runtime/RHI/Private/PipelineFileCache.cpp, строка 2712 · function

```
FPipelineCacheFile::SavePipelineFileCache::__anon3149fb8f0802(auto& MapPair)
```

Лямбда AST · строки 2712–2712

```
2712 Захват лямбды — [&GameGuids]
2712 Обновляет GameGuids операцией += с FString::Printf(TEXT("[%s - %s]"), *MapPair.Value->Name, *MapPair.Value->FileGuid.ToString())
```

<a id="sym-1513570"></a>

## FPipelineCacheFile::IsPSOEntryCachedInternal

Source/Runtime/RHI/Private/PipelineFileCache.cpp, строка 2855 · function

```
bool FPipelineCacheFile::IsPSOEntryCachedInternal(FPipelineCacheFileFormatPSO const & NewEntry,FPSOUsageData * EntryData=nullptr) const
```

AST · строки 2855–2868

```
2857 Объявляет — uint32 PSOHash = GetTypeHash(NewEntry);
2858 Вызывает check(!EntryData || EntryData->PSOHash == PSOHash)
2859 Объявляет — FPipelineCacheFileFormatPSOMetaData const * const Existing = TOC.MetaData.Find(PSOHash);
2861 Если (Existing != nullptr && EntryData != nullptr)
2863   Записывает в EntryData->UsageMask значение Existing->UsageMask
2864   Записывает в EntryData->EngineFlags значение Existing->EngineFlags
2867 Возвращает Existing != nullptr
```

<a id="sym-1513571"></a>

## FPipelineCacheFile::IsBSSEquivalentPSOEntryCachedInternal

Source/Runtime/RHI/Private/PipelineFileCache.cpp, строка 2870 · function

```
bool FPipelineCacheFile::IsBSSEquivalentPSOEntryCachedInternal(FPipelineCacheFileFormatPSO const & NewEntry) const
```

AST · строки 2870–2907

```
2872 Вызывает check(!IsPSOEntryCachedInternal(NewEntry))
2873 Объявляет — bool bResult = false;
2874 Если (NewEntry.Type == FPipelineCacheFileFormatPSO::DescriptorType::Graphics)
2877   Объявляет — TSet<FShaderHash> TempShaders;
2878   Вызывает TempShaders.Add(NewEntry.GraphicsDesc.VertexShader)
2879   Если (NewEntry.GraphicsDesc.FragmentShader != FShaderHash())
2881     Вызывает TempShaders.Add(NewEntry.GraphicsDesc.FragmentShader)
2883   Если (NewEntry.GraphicsDesc.GeometryShader != FShaderHash())
2885     Вызывает TempShaders.Add(NewEntry.GraphicsDesc.GeometryShader)
2887   Если (NewEntry.GraphicsDesc.MeshShader != FShaderHash())
2889     Вызывает TempShaders.Add(NewEntry.GraphicsDesc.MeshShader)
2891   Если (NewEntry.GraphicsDesc.AmplificationShader != FShaderHash())
2893     Вызывает TempShaders.Add(NewEntry.GraphicsDesc.AmplificationShader)
2896   Перебор — for (auto const& Hash : TOC.MetaData)
2898     Если (LegacyCompareEqual(TempShaders, Hash.Value.Shaders))
2900       Записывает в bResult значение true
2901       Выходит из ближайшего цикла или switch — break;
2906 Возвращает bResult
```

<a id="sym-1513572"></a>

## FPipelineCacheFile::SortMetaData

Source/Runtime/RHI/Private/PipelineFileCache.cpp, строка 2909 · function

```
void FPipelineCacheFile::SortMetaData(TMap<uint32,FPipelineCacheFileFormatPSOMetaData> & MetaData,FPipelineFileCacheManager::PSOOrder Order)
```

AST · строки 2909–2931

```
2912 Выбор ветви — switch(Order)
2914   Ветка FPipelineFileCacheManager::PSOOrder::FirstToLatestUsed
2916     Вызывает MetaData.ValueSort([](const FPipelineCacheFileFormatPSOMetaData& A, const FPipelineCacheFileFormatPSOMetaData& B) {return A.Stats.FirstFrameUsed > B.Stats.FirstFrameUsed;})
2917     Выходит из ближайшего цикла или switch — break;
2919   Ветка FPipelineFileCacheManager::PSOOrder::MostToLeastUsed
2921     Вызывает MetaData.ValueSort([](const FPipelineCacheFileFormatPSOMetaData& A, const FPipelineCacheFileFormatPSOMetaData& B) {return A.Stats.TotalBindCount > B.Stats.TotalBindCount;})
2922     Выходит из ближайшего цикла или switch — break;
2924   Ветка FPipelineFileCacheManager::PSOOrder::Default
2925   Ветка default
2928     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1513573"></a>

## FPipelineCacheFile::SortMetaData::__anon3149fb8f0902

Source/Runtime/RHI/Private/PipelineFileCache.cpp, строка 2916 · function

```
FPipelineCacheFile::SortMetaData::__anon3149fb8f0902(const FPipelineCacheFileFormatPSOMetaData& A, const FPipelineCacheFileFormatPSOMetaData& B)
```

Лямбда AST · строки 2916–2916

```
2916 Захват лямбды — []
2916 Возвращает A.Stats.FirstFrameUsed > B.Stats.FirstFrameUsed
```

<a id="sym-1513574"></a>

## FPipelineCacheFile::SortMetaData::__anon3149fb8f0a02

Source/Runtime/RHI/Private/PipelineFileCache.cpp, строка 2921 · function

```
FPipelineCacheFile::SortMetaData::__anon3149fb8f0a02(const FPipelineCacheFileFormatPSOMetaData& A, const FPipelineCacheFileFormatPSOMetaData& B)
```

Лямбда AST · строки 2921–2921

```
2921 Захват лямбды — []
2921 Возвращает A.Stats.TotalBindCount > B.Stats.TotalBindCount
```

<a id="sym-1513575"></a>

## FPipelineCacheFile::GetOrderedPSOHashes

Source/Runtime/RHI/Private/PipelineFileCache.cpp, строка 2933 · function

```
void FPipelineCacheFile::GetOrderedPSOHashes(TArray<FPipelineCachePSOHeader> & PSOHashes,FPipelineFileCacheManager::PSOOrder Order,int64 MinBindCount,TSet<uint32> const & AlreadyCompiledHashes)
```

AST · строки 2933–2954

```
2935 Если (Order != TOC.SortedOrder)
2937   Вызывает SortMetaData(TOC.MetaData, Order)
2938   Записывает в TOC.SortedOrder значение Order
2941 Перебор — for (auto const& Hash : TOC.MetaData)
2943   Если ( (Hash.Value.EngineFlags & FPipelineCacheFlagInvalidPSO) == 0 && FPipelineFileCacheManager::MaskComparisonFn(FPipelineFileCacheManager::GameUsageMask, Hash.Value.UsageMask) && Hash.Value.Stats.TotalBindCount >= MinBindCount && !AlreadyCompiledHashes.Contains(Hash.Key))
2948     Объявляет — FPipelineCachePSOHeader Header;
2949     Записывает в Header.Hash значение Hash.Key
2950     Записывает в Header.Shaders значение Hash.Value.Shaders
2951     Вызывает PSOHashes.Add(Header)
```

<a id="sym-1513576"></a>

## FPipelineCacheFile::OnExternalReadCallback

Source/Runtime/RHI/Private/PipelineFileCache.cpp, строка 2956 · function

```
bool FPipelineCacheFile::OnExternalReadCallback(FPipelineCacheFileFormatPSORead * Entry,double RemainingTime)
```

AST · строки 2956–2974

```
2958 Объявляет — TSharedPtr<IAsyncReadRequest, ESPMode::ThreadSafe> LocalReadRequest = Entry->ReadRequest;
2960 Вызывает check(LocalReadRequest.IsValid())
2962 Если (RemainingTime < 0.0 && !LocalReadRequest->PollCompletion())
2964   Возвращает false
2966 Иначе
2966   Если (RemainingTime >= 0.0 && !LocalReadRequest->WaitCompletion(RemainingTime))
2968     Возвращает false
2971 Записывает в Entry->bReadCompleted значение 1
2973 Возвращает true
```

<a id="sym-1513577"></a>

## FPipelineCacheFile::FetchPSODescriptors

Source/Runtime/RHI/Private/PipelineFileCache.cpp, строка 2976 · function

```
void FPipelineCacheFile::FetchPSODescriptors(TDoubleLinkedList<FPipelineCacheFileFormatPSORead * > & Batch)
```

AST · строки 2976–3027

```
2978 Цикл — for (TDoubleLinkedList<FPipelineCacheFileFormatPSORead*>::TIterator It(Batch.GetHead()); It; ++It)
2980   Объявляет — FPipelineCacheFileFormatPSORead* Entry = *It;
2981   Объявляет — FPipelineCacheFileFormatPSOMetaData const& Meta = TOC.MetaData.FindChecked(Entry->Hash);
2983   Если ((Meta.EngineFlags & FPipelineCacheFlagInvalidPSO) != 0)
2986     Вызывает UE_LOGF(LogRHI, Verbose, "Encountered a PSO entry %u marked invalid - ignoring", Entry->Hash)
2987     Записывает в Entry->bValid значение false
2988     Переходит к следующей итерации — continue;
2991   Если (Meta.FileGuid == FileGuid)
2993     Объявляет — FPipelineCacheFileFormatPSOMetaData const* GameMeta = TOC.MetaData.Find(Entry->Hash);
2995     Если (GameMeta && ensure(AsyncFileHandle.IsValid()))
2997       Вызывает Entry->Data.SetNum(GameMeta->FileSize)
2998       Записывает в Entry->ParentFileHandle значение AsyncFileHandle
2999       Записывает в Entry->ReadRequest значение MakeShareable(AsyncFileHandle->ReadRequest(GameMeta->FileOffset, GameMeta->FileSize, AIOP_Normal, nullptr, Entry->Data.GetData()))
3001     Иначе
3003       Вызывает UE_LOGF(LogRHI, Verbose, "Encountered a PSO entry %u that has been removed from the cache file: %ls ", Entry->Hash, *Meta.FileGuid.ToString())
3004       Записывает в Entry->bValid значение false
3005       Переходит к следующей итерации — continue;
3008   Иначе
3010     Вызывает UE_LOGF(LogRHI, Warning, "Encountered a PSO entry %u that references unknown file ID: %ls", Entry->Hash, *Meta.FileGuid.ToString())
3011     Записывает в Entry->bValid значение false
3012     Переходит к следующей итерации — continue;
3015   Записывает в Entry->bValid значение true
3016   Объявляет — FExternalReadCallback ExternalReadCallback = [this, Entry](double ReaminingTime) { return this->OnExternalReadCallback(Entry, ReaminingTime); };
3021   Если (!Entry->Ar || !Entry->Ar->AttachExternalReadDependency(ExternalReadCallback))
3023     Вызывает ExternalReadCallback(0.0)
3024     Вызывает check(Entry->bReadCompleted)
```

<a id="sym-1513578"></a>

## FPipelineCacheFile::FetchPSODescriptors::__anon3149fb8f0b02

Source/Runtime/RHI/Private/PipelineFileCache.cpp, строка 3017 · function

```
FPipelineCacheFile::FetchPSODescriptors::__anon3149fb8f0b02(double ReaminingTime)
```

Лямбда AST · строки 3017–3019

```
3016 Захват лямбды — [this, Entry]
3018 Возвращает this->OnExternalReadCallback(Entry, ReaminingTime)
```

<a id="sym-1513579"></a>

## FPipelineCacheFile::GetPlatformName

Source/Runtime/RHI/Private/PipelineFileCache.cpp, строка 3029 · function

```
FName FPipelineCacheFile::GetPlatformName() const
```

AST · строки 3029–3032

```
3031 Возвращает PlatformName
```

<a id="sym-1513580"></a>

## FPipelineCacheFile::GetRecordingFilename

Source/Runtime/RHI/Private/PipelineFileCache.cpp, строка 3034 · function

```
const FString & FPipelineCacheFile::GetRecordingFilename() const
```

Границы Ctags · строки 3034–3037

```
3036 Возвращает RecordingFilename
```

<a id="sym-1513581"></a>

## FPipelineCacheFile::GetCacheFilename

Source/Runtime/RHI/Private/PipelineFileCache.cpp, строка 3039 · function

```
const FString & FPipelineCacheFile::GetCacheFilename() const
```

Границы Ctags · строки 3039–3042

```
3041 Возвращает Name
```

<a id="sym-1513582"></a>

## FPipelineCacheFile::GetFileGuid

Source/Runtime/RHI/Private/PipelineFileCache.cpp, строка 3044 · function

```
const FGuid & FPipelineCacheFile::GetFileGuid() const
```

Границы Ctags · строки 3044–3047

```
3046 Возвращает FileGuid
```

<a id="sym-1513583"></a>

## FPipelineCacheFile::GetTOCMetaDataSize

Source/Runtime/RHI/Private/PipelineFileCache.cpp, строка 3049 · function

```
const int32 FPipelineCacheFile::GetTOCMetaDataSize() const
```

Возвращает результат TOC.MetaData.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3049–3052

```
3051 Возвращает TOC.MetaData.Num()
```

<a id="sym-1513584"></a>

## FPipelineFileCacheManager::IsBSSEquivalentPSOEntryCached

Source/Runtime/RHI/Private/PipelineFileCache.cpp, строка 3070 · function

```
bool FPipelineFileCacheManager::IsBSSEquivalentPSOEntryCached(FPipelineCacheFileFormatPSO const & NewEntry)
```

AST · строки 3070–3082

```
3072 Вызывает check(!IsPSOEntryCached(NewEntry))
3074 Объявляет — bool bFound = false;
3076 Цикл — for (auto MapIt = FileCacheMap.CreateIterator(); !bFound && MapIt; ++MapIt)
3078   Записывает в bFound значение MapIt->Value->IsBSSEquivalentPSOEntryCachedInternal(NewEntry)
3081 Возвращает bFound
```

<a id="sym-1513585"></a>

## FPipelineFileCacheManager::IsPSOEntryCached

Source/Runtime/RHI/Private/PipelineFileCache.cpp, строка 3085 · function

```
bool FPipelineFileCacheManager::IsPSOEntryCached(FPipelineCacheFileFormatPSO const & NewEntry,FPSOUsageData * EntryData)
```

AST · строки 3085–3094

```
3087 Объявляет — bool bFound = false;
3089 Цикл — for (auto MapIt = FileCacheMap.CreateIterator(); !bFound && MapIt; ++MapIt)
3091   Записывает в bFound значение MapIt->Value->IsPSOEntryCachedInternal(NewEntry, EntryData)
3093 Возвращает bFound
```

<a id="sym-1513586"></a>

## FPipelineFileCacheManager::IsPipelineFileCacheEnabled

Source/Runtime/RHI/Private/PipelineFileCache.cpp, строка 3096 · function

```
bool FPipelineFileCacheManager::IsPipelineFileCacheEnabled()
```

AST · строки 3096–3107

```
3098 Объявляет — static bool bOnce = false;
3099 Объявляет — static bool bCmdLineForce = false;
3100 Если (!bOnce)
3102   Записывает в bOnce значение true
3103   Записывает в bCmdLineForce значение FParse::Param(FCommandLine::Get(), TEXT("psocache"))
3104   Вызывает UE_CLOGF(bCmdLineForce, LogRHI, Warning, "****************************** Forcing PSO cache from command line")
3106 Возвращает FileCacheEnabled && (bCmdLineForce || CVarPSOFileCacheEnabled.GetValueOnAnyThread() == 1)
```

<a id="sym-1513587"></a>

## FPipelineFileCacheManager::LogPSOtoFileCache

Source/Runtime/RHI/Private/PipelineFileCache.cpp, строка 3109 · function

```
bool FPipelineFileCacheManager::LogPSOtoFileCache()
```

AST · строки 3109–3120

```
3111 Объявляет — static bool bOnce = false;
3112 Объявляет — static bool bCmdLineForce = false;
3113 Если (!bOnce)
3115   Записывает в bOnce значение true
3116   Записывает в bCmdLineForce значение FParse::Param(FCommandLine::Get(), TEXT("logpso"))
3117   Вызывает UE_CLOGF(bCmdLineForce, LogRHI, Warning, "****************************** Forcing logging of PSOs from command line")
3119 Возвращает (bCmdLineForce || CVarPSOFileCacheLogPSO.GetValueOnAnyThread() == 1)
```

<a id="sym-1513588"></a>

## FPipelineFileCacheManager::ReportNewPSOs

Source/Runtime/RHI/Private/PipelineFileCache.cpp, строка 3122 · function

```
bool FPipelineFileCacheManager::ReportNewPSOs()
```

AST · строки 3122–3133

```
3124 Объявляет — static bool bOnce = false;
3125 Объявляет — static bool bCmdLineForce = false;
3126 Если (!bOnce)
3128   Записывает в bOnce значение true
3129   Записывает в bCmdLineForce значение FParse::Param(FCommandLine::Get(), TEXT("reportpso"))
3130   Вызывает UE_CLOGF(bCmdLineForce, LogRHI, Warning, "****************************** Forcing reporting of new PSOs from command line")
3132 Возвращает (bCmdLineForce || CVarPSOFileCacheReportPSO.GetValueOnAnyThread() == 1)
```

<a id="sym-1513589"></a>

## FPipelineFileCacheManager::LogPSODetails

Source/Runtime/RHI/Private/PipelineFileCache.cpp, строка 3135 · function

```
bool FPipelineFileCacheManager::LogPSODetails()
```

AST · строки 3135–3147

```
3137 Объявляет — static bool bOnce = false;
3138 Объявляет — static bool bCmdLineOption = false;
3139 Ветка препроцессора — #if !UE_BUILD_SHIPPING
3140   Если (!bOnce)
3142     Записывает в bOnce значение true
3143     Записывает в bCmdLineOption значение FParse::Param(FCommandLine::Get(), TEXT("logpsodetails"))
3146 Возвращает bCmdLineOption
```

<a id="sym-1513590"></a>

## FPipelineFileCacheManager::Initialize

Source/Runtime/RHI/Private/PipelineFileCache.cpp, строка 3149 · function

```
void FPipelineFileCacheManager::Initialize(uint32 InGameVersion)
```

AST · строки 3149–3164

```
3151 Вызывает ClearOSPipelineCache()
3154 Записывает в FileCacheEnabled значение ShouldEnableFileCache()
3155 Записывает в FPipelineCacheFile::GameVersion значение InGameVersion
3156 Если (FPipelineCacheFile::GameVersion == 0)
3159   Записывает в FPipelineCacheFile::GameVersion значение (uint32)FEngineVersion::Current().GetChangelist()
3162 Вызывает SET_MEMORY_STAT(STAT_NewCachedPSOMemory, 0)
3163 Вызывает SET_MEMORY_STAT(STAT_PSOStatMemory, 0)
```

<a id="sym-1513591"></a>

## FPipelineFileCacheManager::ShouldEnableFileCache

Source/Runtime/RHI/Private/PipelineFileCache.cpp, строка 3166 · function

```
bool FPipelineFileCacheManager::ShouldEnableFileCache()
```

AST с фрагментами · строки 3166–3188

```
3168 Если (!GRHISupportsPipelineFileCache)
3170   Возвращает false
3173 Ветка препроцессора — #if PLATFORM_IOS
3174   Если (CVarAlwaysGeneratePOSSOFileCache.GetValueOnAnyThread() == 0)
3176     Объявляет — struct stat FileInfo;
3177     Объявляет — static FString PrivateWritePathBase = FString([NSSearchPathForDirectoriesInDomains(NSLibraryDirectory, NSUserDomainMask, YES) objectAtIndex:0]) + TEXT("/");
3178     Объявляет — FString Result = PrivateWritePathBase + FString([NSString stringWithFormat:@"/Caches/%@/com.apple.metal/functions.data", [NSBundle mainBundle].bundleIdentifier]);
3179     Объявляет — FString Result2 = PrivateWritePathBase + FString([NSString stringWithFormat:@"/Caches/%@/com.apple.metal/usecache.txt", [NSBundle mainBundle].bundleIdentifier]);
3180     Если (stat(TCHAR_TO_UTF8(*Result), &FileInfo) != -1 && stat(TCHAR_TO_UTF8(*Result2), &FileInfo) != -1)
3182       Возвращает false
3187 Возвращает true
```

<a id="sym-1513592"></a>

## FPipelineFileCacheManager::PreCompileComplete

Source/Runtime/RHI/Private/PipelineFileCache.cpp, строка 3190 · function

```
void FPipelineFileCacheManager::PreCompileComplete()
```

AST с фрагментами · строки 3190–3201

```
3192 Ветка препроцессора — #if PLATFORM_IOS
3194   Объявляет — static FString PrivateWritePathBase = FString([NSSearchPathForDirectoriesInDomains(NSLibraryDirectory, NSUserDomainMask, YES) objectAtIndex:0]) + TEXT("/");
3195   Объявляет — FString Result = PrivateWritePathBase + FString([NSString stringWithFormat:@"/Caches/%@/com.apple.metal/usecache.txt", [NSBundle mainBundle].bundleIdentifier]);
3196   Объявляет — int32 Handle = open(TCHAR_TO_UTF8(*Result), O_CREAT, S_IRUSR | S_IWUSR | S_IRGRP | S_IWGRP | S_IROTH | S_IWOTH);
3197   Объявляет — FString Version = FEngineVersion::Current().ToString();
3198   Вызывает write(Handle, TCHAR_TO_ANSI(*Version), Version.Len())
3199   Вызывает close(Handle)
```

<a id="sym-1513593"></a>

## FPipelineFileCacheManager::ClearOSPipelineCache

Source/Runtime/RHI/Private/PipelineFileCache.cpp, строка 3203 · function

```
void FPipelineFileCacheManager::ClearOSPipelineCache()
```

AST с фрагментами · строки 3203–3278

```
3205 Вызывает UE_LOGF(LogTemp, Display, "Clearing the OS Cache")
3207 Объявляет — bool bCmdLineSkip = FParse::Param(FCommandLine::Get(), TEXT("skippsoclear"));
3208 Если (CVarClearOSPSOFileCache.GetValueOnAnyThread() > 0 && !bCmdLineSkip)
3211   Ветка препроцессора — #if PLATFORM_IOS
3212     Операция — SCOPED_AUTORELEASE_POOL
3214     Объявляет — static FString ExecutablePath = FString([[NSBundle mainBundle] bundlePath]) + TEXT("/") + FPlatformProcess::ExecutableName();
3215     Объявляет — struct stat FileInfo;
3216     Если (stat(TCHAR_TO_UTF8(*ExecutablePath), &FileInfo) != -1)
3219       Объявляет — FTimespan ExecutableTime(0, 0, FileInfo.st_atime);
3220       Объявляет — static FString PrivateWritePathBase = FString([NSSearchPathForDirectoriesInDomains(NSLibraryDirectory, NSUserDomainMask, YES) objectAtIndex:0]) + TEXT("/");
3221       Объявляет — FString Result = PrivateWritePathBase + FString([NSString stringWithFormat:@"/Caches/%@/com.apple.metal/functions.data", [NSBundle mainBundle].bundleIdentifier]);
3222       Если (stat(TCHAR_TO_UTF8(*Result), &FileInfo) != -1)
3224         Объявляет — FTimespan DataTime(0, 0, FileInfo.st_atime);
3225         Если (ExecutableTime > DataTime)
3227           Вызывает UE_LOGF(LogTemp, Display, "Clearing functions.data")
3228           Вызывает unlink(TCHAR_TO_UTF8(*Result))
3231       Записывает в Result значение PrivateWritePathBase + FString([NSString stringWithFormat:@"/Caches/%@/com.apple.metal/functions.maps", [NSBundle mainBundle].bundleIdentifier])
3232       Если (stat(TCHAR_TO_UTF8(*Result), &FileInfo) != -1)
3234         Объявляет — FTimespan MapsTime(0, 0, FileInfo.st_atime);
3235         Если (ExecutableTime > MapsTime)
3237           Вызывает UE_LOGF(LogTemp, Display, "Clearing functions.maps")
3238           Вызывает unlink(TCHAR_TO_UTF8(*Result))
3242     Ветка препроцессора — #elif PLATFORM_MAC && (UE_BUILD_TEST || UE_BUILD_SHIPPING)
3243       Если (!FPlatformProcess::IsSandboxedApplication())
3245         Операция — SCOPED_AUTORELEASE_POOL
3247         Объявляет — static FString ExecutablePath = FString([[NSBundle mainBundle] executablePath]);
3248         Объявляет — struct stat FileInfo;
3249         Если (stat(TCHAR_TO_UTF8(*ExecutablePath), &FileInfo) != -1)
3251           Объявляет — FTimespan ExecutableTime(0, 0, FileInfo.st_atime);
3252           Объявляет — FString CacheDir = FString([NSString stringWithFormat:@"%@/../C/%@/com.apple.metal", NSTemporaryDirectory(), [NSBundle mainBundle].bundleIdentifier]);
3253           Объявляет — TArray<FString> FoundFiles;
3254           Вызывает IPlatformFile::GetPlatformPhysical().FindFilesRecursively(FoundFiles, *CacheDir, TEXT(".data"))
3257           Объявляет — bool bIsCacheOutdated = false;
3258           Перебор — for (FString& DataFile : FoundFiles)
3260             Если (FPaths::GetCleanFilename(DataFile) == TEXT("functions.data") && stat(TCHAR_TO_UTF8(*DataFile), &FileInfo) != -1)
3262               Объявляет — FTimespan DataTime(0, 0, FileInfo.st_atime);
3263               Если (ExecutableTime > DataTime)
3265                 Записывает в bIsCacheOutdated значение true
3270           Если (bIsCacheOutdated)
3272             Вызывает IPlatformFile::GetPlatformPhysical().DeleteDirectoryRecursively(*CacheDir)
```

<a id="sym-1513594"></a>

## FPipelineFileCacheManager::GetTotalPSOCount

Source/Runtime/RHI/Private/PipelineFileCache.cpp, строка 3280 · function

```
int32 FPipelineFileCacheManager::GetTotalPSOCount(const FString & PSOCacheKey)
```

AST · строки 3280–3290

```
3282 Объявляет — int32 TotalPSOs = 0;
3283 Если (IsPipelineFileCacheEnabled())
3285   Объявляет — FRWScopeLock Lock(FileCacheLock, SLT_ReadOnly);
3286   Объявляет — FPipelineCacheFile* Found = GetPipelineCacheFileFromKey(PSOCacheKey);
3287   Записывает в TotalPSOs значение Found ? Found->GetTOCMetaDataSize() : 0
3289 Возвращает TotalPSOs
```

<a id="sym-1513595"></a>

## FPipelineFileCacheManager::SetGameUsageMaskWithComparison

Source/Runtime/RHI/Private/PipelineFileCache.cpp, строка 3292 · function

```
uint64 FPipelineFileCacheManager::SetGameUsageMaskWithComparison(uint64 InGameUsageMask,FPSOMaskComparisonFn InComparisonFnPtr)
```

AST · строки 3292–3312

```
3294 Объявляет — uint64 OldMask = 0;
3295 Если (IsPipelineFileCacheEnabled())
3297   Объявляет — FRWScopeLock Lock(FileCacheLock, SLT_Write);
3299   Записывает в OldMask значение FPipelineFileCacheManager::GameUsageMask
3300   Записывает в FPipelineFileCacheManager::GameUsageMask значение InGameUsageMask
3302   Если (InComparisonFnPtr == nullptr)
3304     Записывает в InComparisonFnPtr значение DefaultPSOMaskComparisonFunction
3307   Записывает в FPipelineFileCacheManager::MaskComparisonFn значение InComparisonFnPtr
3308   Записывает в FPipelineFileCacheManager::GameUsageMaskSet значение true
3311 Возвращает OldMask
```

<a id="sym-1513596"></a>

## FPipelineFileCacheManager::Shutdown

Source/Runtime/RHI/Private/PipelineFileCache.cpp, строка 3314 · function

```
void FPipelineFileCacheManager::Shutdown()
```

AST · строки 3314–3333

```
3316 Если (IsPipelineFileCacheEnabled())
3318   Объявляет — FRWScopeLock Lock(FileCacheLock, SLT_Write);
3319   Перебор — for (auto const& Pair : Stats)
3321     Операция — delete Pair.Value
3323   Вызывает Stats.Empty()
3324   Вызывает NewPSOs.Empty()
3325   Записывает в NumNewPSOs значение 0
3327   Вызывает FileCacheMap.Empty()
3328   Записывает в FileCacheEnabled значение false
3330   Вызывает SET_MEMORY_STAT(STAT_NewCachedPSOMemory, 0)
3331   Вызывает SET_MEMORY_STAT(STAT_PSOStatMemory, 0)
```

<a id="sym-1513597"></a>

## FPipelineFileCacheManager::HasPipelineFileCache

Source/Runtime/RHI/Private/PipelineFileCache.cpp, строка 3335 · function

```
bool FPipelineFileCacheManager::HasPipelineFileCache(const FString & Key)
```

AST · строки 3335–3339

```
3337 Объявляет — FRWScopeLock Lock(FileCacheLock, SLT_ReadOnly);
3338 Возвращает FileCacheMap.Contains(Key)
```

<a id="sym-1513598"></a>

## FPipelineFileCacheManager::OpenPipelineFileCache

Source/Runtime/RHI/Private/PipelineFileCache.cpp, строка 3341 · function

```
bool FPipelineFileCacheManager::OpenPipelineFileCache(const FString & Key,const FString & CacheName,EShaderPlatform Platform,FGuid & OutGameFileGuid)
```

AST · строки 3341–3373

```
3343 Объявляет — bool bOk = false;
3344 Записывает в OutGameFileGuid значение FGuid()
3346 Если (IsPipelineFileCacheEnabled())
3348   Объявляет — FRWScopeLock Lock(FileCacheLock, SLT_Write);
3350   Объявляет — bool bFound = FileCacheMap.Contains(Key);
3352   Если (!bFound)
3354     Объявляет — TUniquePtr<FPipelineCacheFile> NewFileCache = MakeUnique<FPipelineCacheFile>();
3356     Записывает в bOk значение NewFileCache->OpenPipelineFileCache(CacheName, Platform, OutGameFileGuid)
3358     Если (!bOk)
3360       Записывает в NewFileCache значение nullptr
3362     Иначе
3364       Вызывает UE_LOGF(LogRHI, Display, "FPipelineCacheFile[%ls] opened %ls, filename %ls, guid %ls. ", *Key, *CacheName, *NewFileCache->GetCacheFilename(), *NewFileCache->GetFileGuid().ToString())
3365       Вызывает FileCacheMap.Add(Key, MoveTemp(NewFileCache))
3366       Вызывает check(!GameGuidToCacheKey.Contains(OutGameFileGuid))
3367       Вызывает GameGuidToCacheKey.Add(OutGameFileGuid, Key)
3372 Возвращает bOk
```

<a id="sym-1513599"></a>

## FPipelineFileCacheManager::OpenUserPipelineFileCache

Source/Runtime/RHI/Private/PipelineFileCache.cpp, строка 3375 · function

```
bool FPipelineFileCacheManager::OpenUserPipelineFileCache(const FString & Key,const FString & CacheName,EShaderPlatform Platform,FGuid & OutGameFileGuid)
```

AST · строки 3375–3406

```
3378 Вызывает CloseUserPipelineFileCache()
3380 Объявляет — bool bUserFileOpened = false;
3381 Если (IsPipelineFileCacheEnabled())
3383   Объявляет — FRWScopeLock Lock(FileCacheLock, SLT_Write);
3385   Записывает в UserCacheKey значение Key
3386   Объявляет — FPipelineCacheFile* FileCache = GetPipelineCacheFileFromKey(UserCacheKey);
3387   Если (ensure(!FileCache))
3389     Объявляет — TUniquePtr<FPipelineCacheFile> NewFileCache = MakeUnique<FPipelineCacheFile>();
3390     Записывает в FileCache значение NewFileCache.Get()
3391     Записывает в bUserFileOpened значение NewFileCache->OpenUserPipelineFileCache(CacheName, Platform)
3394     Вызывает FileCacheMap.Add(UserCacheKey, MoveTemp(NewFileCache))
3395     Вызывает check(!GameGuidToCacheKey.Contains(FileCache->GetFileGuid()))
3396     Вызывает GameGuidToCacheKey.Add(FileCache->GetFileGuid(), UserCacheKey)
3398   Записывает в OutGameFileGuid значение FileCache->GetFileGuid()
3399   Вызывает UE_LOGF(LogRHI, Display, "FPipelineCacheFile User cache [key:%ls] opened '%ls'=%d, filename %ls, guid %ls. ", *UserCacheKey, *CacheName, (int)bUserFileOpened, *FileCache->GetCacheFilename(), *FileCache->GetFileGuid().ToString())
3402   Вызывает check(NewPSOs.Num() == 0)
3403   Вызывает check(RunTimeToPSOUsage.Num() == 0)
3405 Возвращает bUserFileOpened
```

<a id="sym-1513600"></a>

## FPipelineFileCacheManager::CloseUserPipelineFileCache

Source/Runtime/RHI/Private/PipelineFileCache.cpp, строка 3408 · function

```
void FPipelineFileCacheManager::CloseUserPipelineFileCache()
```

AST · строки 3408–3448

```
3410 Если (IsPipelineFileCacheEnabled())
3412   Объявляет — FRWScopeLock Lock(FileCacheLock, SLT_Write);
3413   Если (GetPipelineCacheFileFromKey(UserCacheKey))
3415     Объявляет — const FGuid& UserGuid = GetPipelineCacheFileFromKey(UserCacheKey)->GetFileGuid();
3416     Вызывает GameGuidToCacheKey.Remove(UserGuid)
3417     Вызывает FileCacheMap.Remove(UserCacheKey)
3421   Перебор — for (auto const& Pair : Stats)
3423     Вызывает FPlatformAtomics::InterlockedExchange((int64*)&Pair.Value->TotalBindCount, -1)
3424     Вызывает FPlatformAtomics::InterlockedExchange((int64*)&Pair.Value->FirstFrameUsed, -1)
3425     Вызывает FPlatformAtomics::InterlockedExchange((int64*)&Pair.Value->LastFrameUsed, -1)
3429   Вызывает SET_DWORD_STAT(STAT_SerializedGraphicsPipelineStateCount, 0)
3430   Вызывает SET_DWORD_STAT(STAT_SerializedComputePipelineStateCount, 0)
3433   Вызывает SET_DWORD_STAT(STAT_TotalGraphicsPipelineStateCount, 0)
3434   Вызывает SET_DWORD_STAT(STAT_TotalComputePipelineStateCount, 0)
3435   Вызывает SET_DWORD_STAT(STAT_TotalRayTracingPipelineStateCount, 0)
3436   Вызывает SET_DWORD_STAT(STAT_NewGraphicsPipelineStateCount, 0)
3437   Вызывает SET_DWORD_STAT(STAT_NewComputePipelineStateCount, 0)
3438   Вызывает SET_DWORD_STAT(STAT_NewRayTracingPipelineStateCount, 0)
3441   Вызывает RunTimeToPSOUsage.Empty()
3442   Вызывает NewPSOUsage.Empty()
3443   Вызывает NewPSOs.Empty()
3444   Записывает в NumNewPSOs значение 0
3446   Вызывает SET_MEMORY_STAT(STAT_NewCachedPSOMemory, 0)
```

<a id="sym-1513601"></a>

## FPipelineFileCacheManager::SavePipelineFileCache

Source/Runtime/RHI/Private/PipelineFileCache.cpp, строка 3450 · function

```
bool FPipelineFileCacheManager::SavePipelineFileCache(SaveMode Mode)
```

AST · строки 3450–3470

```
3452 Объявляет — bool bOk = false;
3454 Если (IsPipelineFileCacheEnabled() && LogPSOtoFileCache())
3456   Вызывает CSV_EVENT(PSO, TEXT("Saving PSO cache"))
3457   Объявляет — FRWScopeLock Lock(FileCacheLock, SLT_Write);
3459   Объявляет — FPipelineCacheFile* UserCache = GetPipelineCacheFileFromKey(UserCacheKey);
3460   Записывает в bOk значение (UserCache != nullptr) && UserCache->SavePipelineFileCache(Mode, Stats, NewPSOs, RequestedOrder, NewPSOUsage)
3463   Если (bOk)
3465     Записывает в NumNewPSOs значение NewPSOs.Num()
3466     Вызывает SET_MEMORY_STAT(STAT_NewCachedPSOMemory, (NumNewPSOs * (sizeof(FPipelineCacheFileFormatPSO) + sizeof(uint32) + sizeof(uint32))))
3469 Возвращает bOk
```

<a id="sym-1513602"></a>

## FPipelineFileCacheManager::RegisterPSOUsageDataUpdateForNextSave

Source/Runtime/RHI/Private/PipelineFileCache.cpp, строка 3472 · function

```
void FPipelineFileCacheManager::RegisterPSOUsageDataUpdateForNextSave(FPSOUsageData & UsageData)
```

AST · строки 3472–3478

```
3474 Объявляет — FPSOUsageData& CurrentEntry = NewPSOUsage.FindOrAdd(UsageData.PSOHash);
3475 Записывает в CurrentEntry.PSOHash значение UsageData.PSOHash
3476 Обновляет CurrentEntry.UsageMask операцией |= с UsageData.UsageMask
3477 Обновляет CurrentEntry.EngineFlags операцией |= с UsageData.EngineFlags
```

<a id="sym-1513603"></a>

## FPipelineFileCacheManager::LogNewGraphicsPSOToConsoleAndCSV

Source/Runtime/RHI/Private/PipelineFileCache.cpp, строка 3480 · function

```
void FPipelineFileCacheManager::LogNewGraphicsPSOToConsoleAndCSV(FPipelineCacheFileFormatPSO & PSO,uint32 PSOHash,EPSOPrecacheResult PSOPrecacheResult)
```

AST · строки 3480–3507

```
3482 Если (!LogNewPSOsToConsoleAndCSV)
3484   Завершает вызов без значения
3488 Если (PSOPrecacheResult != EPSOPrecacheResult::Complete)
3490   Вызывает CSV_EVENT(PSO, TEXT("Encountered new graphics PSO"))
3491   Вызывает UE_LOGF(LogRHI, Display, "Encountered a new graphics PSO: %u (PSOPrecacheState: %ls)", PSOHash, LexToString(PSOPrecacheResult))
3492   Объявляет — int32 LogDetailLevel = LogPSODetails() ? 2 : GPSOFileCachePrintNewPSODescriptors;
3493   Если (LogDetailLevel > 0)
3495     Вызывает UE_LOGF(LogRHI, Display, "New Graphics PSO (%u)", PSOHash)
3496     Если (LogDetailLevel > 1)
3498       Вызывает UE_LOGF(LogRHI, Display, "%ls", *PSO.ToStringReadable())
3503 Иначе
3505   Вызывает UE_LOGF(LogRHI, Verbose, "Encountered a new graphics PSO for the file cache but it was already precached at runtime: %u", PSOHash)
```

<a id="sym-1513604"></a>

## FPipelineFileCacheManager::LogNewComputePSOToConsoleAndCSV

Source/Runtime/RHI/Private/PipelineFileCache.cpp, строка 3509 · function

```
void FPipelineFileCacheManager::LogNewComputePSOToConsoleAndCSV(FPipelineCacheFileFormatPSO & PSO,uint32 PSOHash,EPSOPrecacheResult PSOPrecacheResult)
```

AST · строки 3509–3529

```
3511 Если (!LogNewPSOsToConsoleAndCSV)
3513   Завершает вызов без значения
3516 Если (PSOPrecacheResult != EPSOPrecacheResult::Complete)
3518   Вызывает CSV_EVENT(PSO, TEXT("Encountered new compute PSO"))
3519   Вызывает UE_LOGF(LogRHI, Display, "Encountered a new compute PSO: %u (PSOPrecacheState: %ls)", PSOHash, LexToString(PSOPrecacheResult))
3520   Если (GPSOFileCachePrintNewPSODescriptors > 0)
3522     Вызывает UE_LOGF(LogRHI, Display, "New compute PSO (%u) Description: %ls", PSOHash, *PSO.ComputeDesc.ComputeShader.ToString())
3525 Иначе
3527   Вызывает UE_LOGF(LogRHI, Verbose, "Encountered a new compute PSO for the file cache but it was already precached at runtime: %u", PSOHash)
```

<a id="sym-1513605"></a>

## FPipelineFileCacheManager::LogNewRaytracingPSOToConsole

Source/Runtime/RHI/Private/PipelineFileCache.cpp, строка 3531 · function

```
void FPipelineFileCacheManager::LogNewRaytracingPSOToConsole(FPipelineCacheFileFormatPSO & PSO,uint32 PSOHash,bool bIsNonBlockingPSO)
```

AST · строки 3531–3544

```
3534 Если (!LogNewPSOsToConsoleAndCSV || bIsNonBlockingPSO)
3536   Завершает вызов без значения
3539 Вызывает UE_LOGF(LogRHI, Display, "Encountered a new ray tracing PSO: %u", PSOHash)
3540 Если (GPSOFileCachePrintNewPSODescriptors > 0)
3542   Вызывает UE_LOGF(LogRHI, Display, "New ray tracing PSO (%u) Description: %ls", PSOHash, *PSO.RayTracingDesc.ToString())
```

<a id="sym-1513606"></a>

## FPipelineFileCacheManager::BroadcastNewPSOsDelegate

Source/Runtime/RHI/Private/PipelineFileCache.cpp, строка 3546 · function

```
void FPipelineFileCacheManager::BroadcastNewPSOsDelegate()
```

AST · строки 3546–3571

```
3548 Объявляет — TArray<FPipelineCacheFileFormatPSO> PSOs;
3550 Объявляет — FPipelineCacheFileFormatPSO PSO;
3551 Цикл с условием — while (NewPSOsToReport.Dequeue(PSO))
3553   Вызывает PSOs.Emplace(MoveTemp(PSO))
3557 Если (!PSOs.IsEmpty() && ReportNewPSOs())
3560   Вызывает ExecuteOnGameThread(TEXT("OnPipelineStateLoggedBroadcastGT"), [InPSOs = MoveTemp(PSOs)]() { if (PSOLoggedEvent.IsBound()) { for (const FPipelineCacheFileFormatPSO& PSO : InPSOs) { PSOLoggedEvent.Broadcast(PSO); } } })
```

<a id="sym-1513607"></a>

## FPipelineFileCacheManager::BroadcastNewPSOsDelegate::__anon3149fb8f0c02

Source/Runtime/RHI/Private/PipelineFileCache.cpp, строка 3561 · function

```
FPipelineFileCacheManager::BroadcastNewPSOsDelegate::__anon3149fb8f0c02()
```

Лямбда AST · строки 3561–3569

```
3560 Захват лямбды — [InPSOs = MoveTemp(PSOs)]
3562 Если (PSOLoggedEvent.IsBound())
3564   Перебор — for (const FPipelineCacheFileFormatPSO& PSO : InPSOs)
3566     Вызывает PSOLoggedEvent.Broadcast(PSO)
```

<a id="sym-1513608"></a>

## FPipelineFileCacheManager::CacheGraphicsPSO

Source/Runtime/RHI/Private/PipelineFileCache.cpp, строка 3573 · function

```
void FPipelineFileCacheManager::CacheGraphicsPSO(uint32 RunTimeHash,FGraphicsPipelineStateInitializer const & Initializer,EPSOPrecacheResult PSOPrecacheResult,FPipelineStateStats ** OutStats)
```

AST · строки 3573–3675

```
3575 Если (IsPipelineFileCacheEnabled() && (LogPSOtoFileCache() || ReportNewPSOs()))
3577   Объявляет — FRWScopeLock Lock(FileCacheLock, SLT_ReadOnly);
3579   Объявляет — FPSOUsageData* PSOUsage = RunTimeToPSOUsage.Find(RunTimeHash);
3580   Если (PSOUsage == nullptr || !IsReferenceMaskSet(FPipelineFileCacheManager::GameUsageMask, PSOUsage->UsageMask))
3582     Вызывает Lock.ReleaseReadOnlyLockAndAcquireWriteLock_USE_WITH_CAUTION()
3583     Записывает в PSOUsage значение RunTimeToPSOUsage.Find(RunTimeHash)
3585     Если (PSOUsage == nullptr)
3587       Объявляет — FPipelineCacheFileFormatPSO NewEntry;
3588       Объявляет — bool bOK = FPipelineCacheFileFormatPSO::Init(NewEntry, Initializer, PSOPrecacheResult);
3589       Вызывает check(bOK)
3591       Объявляет — uint32 PSOHash = GetTypeHash(NewEntry);
3592       Объявляет — FPSOUsageData CurrentUsageData(PSOHash, 0, 0);
3594       Если (!FPipelineFileCacheManager::IsPSOEntryCached(NewEntry, &CurrentUsageData))
3596         Объявляет — bool bActuallyNewPSO = !NewPSOs.Contains(PSOHash);
3597         Если (Initializer.bFromPSOFileCache)
3600           Вызывает UE_LOGF(LogRHI, Warning, "PSO from the cache was not found in the cache! PSOHash: %u", PSOHash)
3601           Записывает в bActuallyNewPSO значение false
3604         Если (bActuallyNewPSO && IsOpenGLPlatform(GMaxRHIShaderPlatform))
3606           Записывает в bActuallyNewPSO значение !FPipelineFileCacheManager::IsBSSEquivalentPSOEntryCached(NewEntry)
3609         Если (bActuallyNewPSO)
3612           Если (PSOPrecacheResult == EPSOPrecacheResult::Complete)
3614             Записывает в bActuallyNewPSO значение !GPSOExcludePrecachePSOsInFileCache
3617           Если (PSOPrecacheResult == EPSOPrecacheResult::Active)
3619             Записывает в bActuallyNewPSO значение GPSOIncludeAllPrecachedPSOsInFileCache != 0
3623         Если (bActuallyNewPSO)
3625           Вызывает LogNewGraphicsPSOToConsoleAndCSV(NewEntry, PSOHash, PSOPrecacheResult)
3627           Если (LogPSOtoFileCache())
3629             Вызывает NewPSOs.Add(PSOHash, NewEntry)
3630             Вызывает INC_MEMORY_STAT_BY(STAT_NewCachedPSOMemory, sizeof(FPipelineCacheFileFormatPSO) + sizeof(uint32) + sizeof(uint32))
3633           Операция — NumNewPSOs++
3634           Вызывает INC_DWORD_STAT(STAT_NewGraphicsPipelineStateCount)
3635           Вызывает INC_DWORD_STAT(STAT_TotalGraphicsPipelineStateCount)
3637           Если (ReportNewPSOs())
3639             Вызывает NewPSOsToReport.Enqueue(MoveTemp(NewEntry))
3645       Если (!IsReferenceMaskSet(FPipelineFileCacheManager::GameUsageMask, CurrentUsageData.UsageMask))
3647         Обновляет CurrentUsageData.UsageMask операцией |= с FPipelineFileCacheManager::GameUsageMask
3648         Вызывает RegisterPSOUsageDataUpdateForNextSave(CurrentUsageData)
3652       Вызывает RunTimeToPSOUsage.Add(RunTimeHash, CurrentUsageData)
3654     Иначе
3654       Если (!IsReferenceMaskSet(FPipelineFileCacheManager::GameUsageMask, PSOUsage->UsageMask))
3656         Обновляет PSOUsage->UsageMask операцией |= с FPipelineFileCacheManager::GameUsageMask
3657         Вызывает RegisterPSOUsageDataUpdateForNextSave(*PSOUsage)
3661         Объявляет — FPipelineCacheFileFormatPSO* Entry = NewPSOs.Find(PSOUsage->PSOHash);
3662         Если (Entry && Entry->PSOPrecacheResult == EPSOPrecacheResult::Active)
3664           Записывает в Entry->PSOPrecacheResult значение PSOPrecacheResult
3670   Если (OutStats)
3672     Записывает в *OutStats значение RegisterPSOStatsInternal(Lock, RunTimeHash)
```

<a id="sym-1513609"></a>

## FPipelineFileCacheManager::CacheComputePSO

Source/Runtime/RHI/Private/PipelineFileCache.cpp, строка 3677 · function

```
void FPipelineFileCacheManager::CacheComputePSO(uint32 RunTimeHash,FComputePipelineStateInitializer const & Initializer,EPSOPrecacheResult PSOPrecacheResult,FPipelineStateStats ** OutStats)
```

AST · строки 3677–3769

```
3679 Если (IsPipelineFileCacheEnabled() && (LogPSOtoFileCache() || ReportNewPSOs()))
3681   Объявляет — FRWScopeLock Lock(FileCacheLock, SLT_ReadOnly);
3684   Объявляет — FPSOUsageData* PSOUsage = RunTimeToPSOUsage.Find(RunTimeHash);
3685   Если (PSOUsage == nullptr || !IsReferenceMaskSet(FPipelineFileCacheManager::GameUsageMask, PSOUsage->UsageMask))
3687     Вызывает Lock.ReleaseReadOnlyLockAndAcquireWriteLock_USE_WITH_CAUTION()
3688     Записывает в PSOUsage значение RunTimeToPSOUsage.Find(RunTimeHash)
3690     Если (PSOUsage == nullptr)
3692       Объявляет — FPipelineCacheFileFormatPSO NewEntry;
3693       Объявляет — bool bOK = FPipelineCacheFileFormatPSO::Init(NewEntry, Initializer, PSOPrecacheResult);
3694       Вызывает check(bOK)
3696       Объявляет — uint32 PSOHash = GetTypeHash(NewEntry);
3697       Объявляет — FPSOUsageData CurrentUsageData(PSOHash, 0, 0);
3699       Если (!FPipelineFileCacheManager::IsPSOEntryCached(NewEntry, &CurrentUsageData))
3701         Объявляет — bool bActuallyNewPSO = !NewPSOs.Contains(PSOHash);
3702         Если (bActuallyNewPSO)
3705           Если (PSOPrecacheResult == EPSOPrecacheResult::Complete)
3707             Записывает в bActuallyNewPSO значение !GPSOExcludePrecachePSOsInFileCache
3710           Если (PSOPrecacheResult == EPSOPrecacheResult::Active)
3712             Записывает в bActuallyNewPSO значение GPSOIncludeAllPrecachedPSOsInFileCache != 0
3716         Если (bActuallyNewPSO)
3718           Вызывает LogNewComputePSOToConsoleAndCSV(NewEntry, PSOHash, PSOPrecacheResult)
3720           Если (LogPSOtoFileCache())
3722             Вызывает NewPSOs.Add(PSOHash, NewEntry)
3723             Вызывает INC_MEMORY_STAT_BY(STAT_NewCachedPSOMemory, sizeof(FPipelineCacheFileFormatPSO) + sizeof(uint32) + sizeof(uint32))
3726           Операция — NumNewPSOs++
3727           Вызывает INC_DWORD_STAT(STAT_NewComputePipelineStateCount)
3728           Вызывает INC_DWORD_STAT(STAT_TotalComputePipelineStateCount)
3730           Если (ReportNewPSOs())
3732             Вызывает NewPSOsToReport.Enqueue(MoveTemp(NewEntry))
3738       Если (!IsReferenceMaskSet(FPipelineFileCacheManager::GameUsageMask, CurrentUsageData.UsageMask))
3740         Обновляет CurrentUsageData.UsageMask операцией |= с FPipelineFileCacheManager::GameUsageMask
3741         Вызывает RegisterPSOUsageDataUpdateForNextSave(CurrentUsageData)
3745       Вызывает RunTimeToPSOUsage.Add(RunTimeHash, CurrentUsageData)
3747     Иначе
3747       Если (!IsReferenceMaskSet(FPipelineFileCacheManager::GameUsageMask, PSOUsage->UsageMask))
3749         Обновляет PSOUsage->UsageMask операцией |= с FPipelineFileCacheManager::GameUsageMask
3750         Вызывает RegisterPSOUsageDataUpdateForNextSave(*PSOUsage)
3754         Объявляет — FPipelineCacheFileFormatPSO* Entry = NewPSOs.Find(PSOUsage->PSOHash);
3755         Если (Entry && Entry->PSOPrecacheResult == EPSOPrecacheResult::Active)
3757           Записывает в Entry->PSOPrecacheResult значение PSOPrecacheResult
3764   Если (OutStats)
3766     Записывает в *OutStats значение RegisterPSOStatsInternal(Lock, RunTimeHash)
```

<a id="sym-1513610"></a>

## FPipelineFileCacheManager::CacheRayTracingPSO

Source/Runtime/RHI/Private/PipelineFileCache.cpp, строка 3771 · function

```
void FPipelineFileCacheManager::CacheRayTracingPSO(const FRayTracingPipelineStateInitializer & Initializer,ERayTracingPipelineCacheFlags Flags)
```

AST · строки 3771–3863

```
3773 Если (!IsPipelineFileCacheEnabled() || !(LogPSOtoFileCache() || ReportNewPSOs()))
3775   Завершает вызов без значения
3778 Объявляет — TArrayView<FRHIRayTracingShader*> ShaderTables[] = { Initializer.GetRayGenTable(), Initializer.GetMissTable(), Initializer.GetHitGroupTable(), Initializer.GetCallableTable() };
3786 Объявляет — const bool bIsNonBlocking = !EnumHasAnyFlags(Flags, ERayTracingPipelineCacheFlags::NonBlocking);
3788 Объявляет — FRWScopeLock Lock(FileCacheLock, SLT_ReadOnly);
3790 Перебор — for (TArrayView<FRHIRayTracingShader*>& Table : ShaderTables)
3792   Перебор — for (FRHIRayTracingShader* Shader : Table)
3794     Объявляет — FPipelineCacheFileFormatPSO::FPipelineFileCacheRayTracingDesc Desc(Initializer, Shader);
3795     Объявляет — uint32 RunTimeHash = GetTypeHash(Desc);
3797     Объявляет — FPSOUsageData* PSOUsage = RunTimeToPSOUsage.Find(RunTimeHash);
3798     Если (PSOUsage == nullptr || !IsReferenceMaskSet(FPipelineFileCacheManager::GameUsageMask, PSOUsage->UsageMask))
3800       Вызывает Lock.ReleaseReadOnlyLockAndAcquireWriteLock_USE_WITH_CAUTION()
3801       Записывает в PSOUsage значение RunTimeToPSOUsage.Find(RunTimeHash)
3802       Если (PSOUsage == nullptr)
3804         Объявляет — FPipelineCacheFileFormatPSO NewEntry;
3805         Объявляет — bool bOK = FPipelineCacheFileFormatPSO::Init(NewEntry, Desc);
3806         Вызывает check(bOK)
3808         Объявляет — uint32 PSOHash = GetTypeHash(NewEntry);
3809         Объявляет — FPSOUsageData CurrentUsageData(PSOHash, 0, 0);
3811         Если (!FPipelineFileCacheManager::IsPSOEntryCached(NewEntry, &CurrentUsageData))
3813           Вызывает LogNewRaytracingPSOToConsole(NewEntry, PSOHash, bIsNonBlocking)
3815           Если (LogPSOtoFileCache())
3817             Вызывает NewPSOs.Add(PSOHash, NewEntry)
3818             Вызывает INC_MEMORY_STAT_BY(STAT_NewCachedPSOMemory, sizeof(FPipelineCacheFileFormatPSO) + sizeof(uint32) + sizeof(uint32))
3821           Операция — NumNewPSOs++
3822           Вызывает INC_DWORD_STAT(STAT_NewRayTracingPipelineStateCount)
3823           Вызывает INC_DWORD_STAT(STAT_TotalRayTracingPipelineStateCount)
3825           Если (ReportNewPSOs())
3827             Вызывает NewPSOsToReport.Enqueue(MoveTemp(NewEntry))
3832         Если (!IsReferenceMaskSet(FPipelineFileCacheManager::GameUsageMask, CurrentUsageData.UsageMask))
3834           Обновляет CurrentUsageData.UsageMask операцией |= с FPipelineFileCacheManager::GameUsageMask
3835           Вызывает RegisterPSOUsageDataUpdateForNextSave(CurrentUsageData)
3839         Вызывает RunTimeToPSOUsage.Add(RunTimeHash, CurrentUsageData)
3842         Объявляет — FPipelineStateStats* Stat = Stats.FindRef(PSOHash);
3843         Если (Stat == nullptr)
3845           Записывает в Stat значение new FPipelineStateStats
3846           Записывает в Stat->FirstFrameUsed значение 0
3847           Записывает в Stat->LastFrameUsed значение 0
3848           Записывает в Stat->CreateCount значение 1
3849           Записывает в Stat->TotalBindCount значение 1
3850           Записывает в Stat->PSOHash значение PSOHash
3851           Вызывает Stats.Add(PSOHash, Stat)
3852           Вызывает INC_MEMORY_STAT_BY(STAT_PSOStatMemory, sizeof(FPipelineStateStats) + sizeof(uint32))
3856     Иначе
3856       Если (!IsReferenceMaskSet(FPipelineFileCacheManager::GameUsageMask, PSOUsage->UsageMask))
3858         Обновляет PSOUsage->UsageMask операцией |= с FPipelineFileCacheManager::GameUsageMask
3859         Вызывает RegisterPSOUsageDataUpdateForNextSave(*PSOUsage)
```

<a id="sym-1513611"></a>

## FPipelineFileCacheManager::RegisterPSOCompileFailure

Source/Runtime/RHI/Private/PipelineFileCache.cpp, строка 3865 · function

```
void FPipelineFileCacheManager::RegisterPSOCompileFailure(uint32 RunTimeHash,FGraphicsPipelineStateInitializer const & Initializer)
```

AST · строки 3865–3906

```
3867 Если (IsPipelineFileCacheEnabled() && (LogPSOtoFileCache() || ReportNewPSOs()) && Initializer.bFromPSOFileCache)
3869   Объявляет — FRWScopeLock Lock(FileCacheLock, SLT_ReadOnly);
3871   Объявляет — FPSOUsageData* PSOUsage = RunTimeToPSOUsage.Find(RunTimeHash);
3872   Если (PSOUsage == nullptr || !IsReferenceMaskSet(FPipelineCacheFlagInvalidPSO, PSOUsage->EngineFlags))
3874     Вызывает Lock.ReleaseReadOnlyLockAndAcquireWriteLock_USE_WITH_CAUTION()
3875     Записывает в PSOUsage значение RunTimeToPSOUsage.Find(RunTimeHash)
3877     Если (PSOUsage == nullptr)
3879       Объявляет — FPipelineCacheFileFormatPSO ShouldBeExistingEntry;
3880       Объявляет — bool bOK = FPipelineCacheFileFormatPSO::Init(ShouldBeExistingEntry, Initializer, EPSOPrecacheResult::Untracked);
3881       Вызывает check(bOK)
3883       Объявляет — uint32 PSOHash = GetTypeHash(ShouldBeExistingEntry);
3884       Объявляет — FPSOUsageData CurrentUsageData(PSOHash, 0, 0);
3886       Объявляет — bool bCached = FPipelineFileCacheManager::IsPSOEntryCached(ShouldBeExistingEntry, &CurrentUsageData);
3887       Вызывает check(bCached)
3889       Обновляет CurrentUsageData.EngineFlags операцией |= с FPipelineCacheFlagInvalidPSO
3891       Вызывает RegisterPSOUsageDataUpdateForNextSave(CurrentUsageData)
3892       Вызывает RunTimeToPSOUsage.Add(RunTimeHash, CurrentUsageData)
3894       Вызывает UE_LOGF(LogRHI, Warning, "Graphics PSO (%u) compile failure registering to File Cache", PSOHash)
3897     Иначе
3897       Если (!IsReferenceMaskSet(FPipelineCacheFlagInvalidPSO, PSOUsage->EngineFlags))
3899         Обновляет PSOUsage->EngineFlags операцией |= с FPipelineCacheFlagInvalidPSO
3900         Вызывает RegisterPSOUsageDataUpdateForNextSave(*PSOUsage)
3902         Вызывает UE_LOGF(LogRHI, Warning, "Graphics PSO (%u) compile failure registering to File Cache", PSOUsage->PSOHash)
```

<a id="sym-1513612"></a>

## FPipelineFileCacheManager::RegisterPSOStatsInternal

Source/Runtime/RHI/Private/PipelineFileCache.cpp, строка 3908 · function

```
FPipelineStateStats * FPipelineFileCacheManager::RegisterPSOStatsInternal(FRWScopeLock & Lock,uint32 RunTimeHash)
```

AST · строки 3908–3936

```
3911 Объявляет — FPSOUsageData* PSOUsage = RunTimeToPSOUsage.Find(RunTimeHash);
3912 Если (!PSOUsage)
3914   Вызывает UE_LOGF(LogRHI, Display, "PSO (%u) missing from cache, please instead use the OutStats parameter in CacheGraphicsPSO/CacheComputePSO", RunTimeHash)
3915   Возвращает nullptr
3918 Объявляет — uint32 PSOHash = PSOUsage->PSOHash;
3919 Объявляет — FPipelineStateStats* Stat = Stats.FindRef(PSOHash);
3920 Если (!Stat)
3922   Вызывает Lock.ReleaseReadOnlyLockAndAcquireWriteLock_USE_WITH_CAUTION()
3923   Записывает в Stat значение Stats.FindRef(PSOHash)
3924   Если (!Stat)
3926     Записывает в Stat значение new FPipelineStateStats
3927     Записывает в Stat->PSOHash значение PSOHash
3928     Вызывает Stats.Add(PSOHash, Stat)
3930     Вызывает INC_MEMORY_STAT_BY(STAT_PSOStatMemory, sizeof(FPipelineStateStats) + sizeof(uint32))
3933 Операция — Stat->CreateCount++
3935 Возвращает Stat
```

<a id="sym-1513613"></a>

## FPipelineFileCacheManager::GetOrderedPSOHashes

Source/Runtime/RHI/Private/PipelineFileCache.cpp, строка 3938 · function

```
void FPipelineFileCacheManager::GetOrderedPSOHashes(const FString & PSOCacheKey,TArray<FPipelineCachePSOHeader> & PSOHashes,PSOOrder Order,int64 MinBindCount,TSet<uint32> const & AlreadyCompiledHashes)
```

AST · строки 3938–3953

```
3940 Если (IsPipelineFileCacheEnabled())
3942   Объявляет — FRWScopeLock Lock(FileCacheLock, SLT_Write);
3944   Записывает в RequestedOrder значение Order
3946   Объявляет — FPipelineCacheFile* FileCache = GetPipelineCacheFileFromKey(PSOCacheKey);
3948   Если (FileCache)
3950     Вызывает FileCache->GetOrderedPSOHashes(PSOHashes, Order, MinBindCount, AlreadyCompiledHashes)
```

<a id="sym-1513614"></a>

## FPipelineFileCacheManager::FetchPSODescriptors

Source/Runtime/RHI/Private/PipelineFileCache.cpp, строка 3955 · function

```
void FPipelineFileCacheManager::FetchPSODescriptors(const FString & PSOCacheKey,TDoubleLinkedList<FPipelineCacheFileFormatPSORead * > & Batch)
```

AST · строки 3955–3966

```
3957 Если (IsPipelineFileCacheEnabled())
3959   Объявляет — FRWScopeLock Lock(FileCacheLock, SLT_ReadOnly);
3960   Объявляет — FPipelineCacheFile* FileCache = GetPipelineCacheFileFromKey(PSOCacheKey);
3961   Если (FileCache)
3963     Вызывает FileCache->FetchPSODescriptors(Batch)
```

<a id="sym-1513615"></a>

## FPipelineCacheFileData::Open

Source/Runtime/RHI/Private/PipelineFileCache.cpp, строка 3974 · function

```
FPipelineCacheFileData FPipelineCacheFileData::Open(FString const & FilePath)
```

AST · строки 3974–4097

```
3976 Объявляет — FPipelineCacheFileData Data;
3977 Записывает в Data.Header.Magic значение 0
3978 Объявляет — FArchive* FileAReader = IFileManager::Get().CreateFileReader(*FilePath);
3979 Если (FileAReader)
3981   Операция — *FileAReader << Data.Header
3982   Если (Data.Header.Magic == FPipelineCacheFileFormatMagic && Data.Header.Version >= (uint32)EPipelineCacheFileFormatVersions::FirstWorking)
3984     Вызывает FileAReader->SetGameNetVer(Data.Header.Version)
3985     Вызывает check(Data.Header.TableOffset > 0)
3986     Вызывает FileAReader->Seek(Data.Header.TableOffset)
3988     Операция — *FileAReader << Data.TOC
3989     Если (!FileAReader->IsError())
3991       Перебор — for (auto& Entry : Data.TOC.MetaData)
3993         Если ( (Entry.Value.EngineFlags & FPipelineCacheFlagInvalidPSO) == 0 && Entry.Value.FileGuid == Data.Header.Guid && Entry.Value.FileSize > sizeof(FPipelineCacheFileFormatPSO::DescriptorType))
3997           Объявляет — FPipelineCacheFileFormatPSO PSO;
3998           Вызывает FileAReader->Seek(Entry.Value.FileOffset)
3999           Операция — *FileAReader << PSO
4001           Ветка препроцессора — #if PSO_COOKONLY_DATA
4003             Если (Data.Header.Version >= (uint32)EPipelineCacheFileFormatVersions::PSOUsageMask)
4005               Записывает в PSO.UsageMask значение Entry.Value.UsageMask
4007             Если (Data.Header.Version >= (uint32)EPipelineCacheFileFormatVersions::PSOBindCount)
4009               Записывает в PSO.BindCount значение Entry.Value.Stats.TotalBindCount
4012           Вызывает Data.PSOs.Add(Entry.Key, PSO)
4017     Если (FileAReader->IsError())
4019       Вызывает UE_LOGF(LogRHI, Error, "Failed to read: %ls.", *FilePath)
4020       Записывает в Data.Header.Magic значение 0
4022     Иначе
4024       Если (Data.Header.Version < (uint32)EPipelineCacheFileFormatVersions::ShaderMetaData)
4026         Перебор — for (auto& Entry : Data.TOC.MetaData)
4028           Объявляет — FPipelineCacheFileFormatPSO& PSO = Data.PSOs.FindChecked(Entry.Key);
4029           Выбор ветви — switch(PSO.Type)
4031             Ветка FPipelineCacheFileFormatPSO::DescriptorType::Compute
4032               Вызывает Entry.Value.Shaders.Add(PSO.ComputeDesc.ComputeShader)
4033               Выходит из ближайшего цикла или switch — break;
4034             Ветка FPipelineCacheFileFormatPSO::DescriptorType::Graphics
4035               Вызывает Entry.Value.Shaders.Add(PSO.GraphicsDesc.VertexShader)
4037               Если (PSO.GraphicsDesc.FragmentShader != FShaderHash())
4039                 Вызывает Entry.Value.Shaders.Add(PSO.GraphicsDesc.FragmentShader)
4042               Если (PSO.GraphicsDesc.GeometryShader != FShaderHash())
4044                 Вызывает Entry.Value.Shaders.Add(PSO.GraphicsDesc.GeometryShader)
4047               Если (PSO.GraphicsDesc.MeshShader != FShaderHash())
4049                 Вызывает Entry.Value.Shaders.Add(PSO.GraphicsDesc.MeshShader)
4052               Если (PSO.GraphicsDesc.AmplificationShader != FShaderHash())
4054                 Вызывает Entry.Value.Shaders.Add(PSO.GraphicsDesc.AmplificationShader)
4056               Выходит из ближайшего цикла или switch — break;
4057             Ветка FPipelineCacheFileFormatPSO::DescriptorType::RayTracing
4058               Вызывает Entry.Value.Shaders.Add(PSO.RayTracingDesc.ShaderHash)
4059               Выходит из ближайшего цикла или switch — break;
4060             Ветка default
4061               Вызывает check(false)
4062               Выходит из ближайшего цикла или switch — break;
4067       Если (Data.Header.Version < (uint32)EPipelineCacheFileFormatVersions::SortedVertexDesc)
4069         Объявляет — TMap<uint32, FPipelineCacheFileFormatPSOMetaData> MetaData;
4070         Объявляет — TMap<uint32, FPipelineCacheFileFormatPSO> PSOs;
4071         Перебор — for (auto& Entry : Data.TOC.MetaData)
4073           Объявляет — FPipelineCacheFileFormatPSO& PSO = Data.PSOs.FindChecked(Entry.Key);
4074           Вызывает PSOs.Add(GetTypeHash(PSO), PSO)
4075           Вызывает check(Entry.Value.FileGuid != FGuid())
4077           Вызывает MetaData.Add(GetTypeHash(PSO), Entry.Value)
4080         Записывает в Data.TOC.MetaData значение MetaData
4081         Записывает в Data.PSOs значение PSOs
4084       Записывает в Data.Header.Version значение FPipelineCacheFileFormatCurrentVersion
4088   Вызывает FileAReader->Close()
4090   Операция — delete FileAReader
4092 Иначе
4094   Вызывает UE_LOGF(LogRHI, Error, "Failed to open: %ls.", *FilePath)
4096 Возвращает Data
```

<a id="sym-1513616"></a>

## FPipelineFileCacheManager::NumPSOsLogged

Source/Runtime/RHI/Private/PipelineFileCache.cpp, строка 4100 · function

```
uint32 FPipelineFileCacheManager::NumPSOsLogged()
```

AST · строки 4100–4136

```
4102 Объявляет — uint32 Result = 0;
4103 Если (IsPipelineFileCacheEnabled() && LogPSOtoFileCache())
4106   Объявляет — FRWScopeLock Lock(FileCacheLock, SLT_ReadOnly);
4109   Если (NewPSOUsage.Num() > 0)
4111     Перебор — for(auto& MaskEntry : NewPSOUsage)
4113       Объявляет — FPipelineStateStats const* Stat = Stats.FindRef(MaskEntry.Key);
4114       Если ((Stat && Stat->TotalBindCount > 0) || (MaskEntry.Value.EngineFlags & FPipelineCacheFlagInvalidPSO) != 0)
4116         Операция — Result++
4121   Если (Result == 0 && NumNewPSOs > 0)
4125     Перебор — for (auto& PSOPair : NewPSOs)
4127       Объявляет — FPipelineStateStats const* Stat = Stats.FindRef(PSOPair.Key);
4128       Если (Stat && Stat->TotalBindCount > 0)
4130         Операция — Result++
4135 Возвращает Result
```

<a id="sym-1513617"></a>

## FPipelineFileCacheManager::OnPipelineStateLogged

Source/Runtime/RHI/Private/PipelineFileCache.cpp, строка 4138 · function

```
FPipelineFileCacheManager::FPipelineStateLoggedEvent & FPipelineFileCacheManager::OnPipelineStateLogged()
```

Границы Ctags · строки 4138–4141

```
4140 Возвращает PSOLoggedEvent
```

<a id="sym-1513618"></a>

## FPipelineFileCacheManager::LoadPipelineFileCacheInto

Source/Runtime/RHI/Private/PipelineFileCache.cpp, строка 4143 · function

```
bool FPipelineFileCacheManager::LoadPipelineFileCacheInto(FString const & Path,TSet<FPipelineCacheFileFormatPSO> & PSOs)
```

AST · строки 4143–4153

```
4145 Объявляет — FPipelineCacheFileData A = FPipelineCacheFileData::Open(Path);
4146 Объявляет — bool bAny = false;
4147 Перебор — for (const auto& Pair : A.PSOs)
4149   Вызывает PSOs.Add(Pair.Value)
4150   Записывает в bAny значение true
4152 Возвращает bAny
```

<a id="sym-1513619"></a>

## FPipelineFileCacheManager::SavePipelineFileCacheFrom

Source/Runtime/RHI/Private/PipelineFileCache.cpp, строка 4155 · function

```
bool FPipelineFileCacheManager::SavePipelineFileCacheFrom(uint32 GameVersion,EShaderPlatform Platform,FString const & Path,const TSet<FPipelineCacheFileFormatPSO> & PSOs)
```

AST · строки 4155–4270

```
4157 Объявляет — FPipelineCacheFileData Output;
4158 Записывает в Output.Header.Magic значение FPipelineCacheFileFormatMagic
4159 Записывает в Output.Header.Version значение FPipelineCacheFileFormatCurrentVersion
4160 Записывает в Output.Header.GameVersion значение GameVersion
4161 Записывает в Output.Header.Platform значение Platform
4162 Записывает в Output.Header.TableOffset значение 0
4163 Записывает в Output.Header.Guid значение FGuid::NewGuid()
4165 Вызывает Output.TOC.MetaData.Reserve(PSOs.Num())
4167 Перебор — for (const FPipelineCacheFileFormatPSO& Item : PSOs)
4169   Объявляет — FPipelineCacheFileFormatPSOMetaData Meta;
4170   Записывает в Meta.Stats.PSOHash значение GetTypeHash(Item)
4171   Записывает в Meta.FileGuid значение Output.Header.Guid
4172   Записывает в Meta.FileSize значение 0
4173   Ветка препроцессора — #if PSO_COOKONLY_DATA
4174     Записывает в Meta.UsageMask значение Item.UsageMask
4175     Записывает в Meta.Stats.TotalBindCount значение Item.BindCount
4177   Выбор ветви — switch (Item.Type)
4179     Ветка FPipelineCacheFileFormatPSO::DescriptorType::Compute
4181       Вызывает INC_DWORD_STAT(STAT_SerializedComputePipelineStateCount)
4182       Вызывает Meta.Shaders.Add(Item.ComputeDesc.ComputeShader)
4183       Выходит из ближайшего цикла или switch — break;
4185     Ветка FPipelineCacheFileFormatPSO::DescriptorType::Graphics
4187       Вызывает INC_DWORD_STAT(STAT_SerializedGraphicsPipelineStateCount)
4189       Если (Item.GraphicsDesc.VertexShader != FShaderHash())
4190         Вызывает Meta.Shaders.Add(Item.GraphicsDesc.VertexShader)
4192       Если (Item.GraphicsDesc.FragmentShader != FShaderHash())
4193         Вызывает Meta.Shaders.Add(Item.GraphicsDesc.FragmentShader)
4195       Если (Item.GraphicsDesc.GeometryShader != FShaderHash())
4196         Вызывает Meta.Shaders.Add(Item.GraphicsDesc.GeometryShader)
4198       Если (Item.GraphicsDesc.MeshShader != FShaderHash())
4199         Вызывает Meta.Shaders.Add(Item.GraphicsDesc.MeshShader)
4201       Если (Item.GraphicsDesc.AmplificationShader != FShaderHash())
4202         Вызывает Meta.Shaders.Add(Item.GraphicsDesc.AmplificationShader)
4204       Выходит из ближайшего цикла или switch — break;
4206     Ветка FPipelineCacheFileFormatPSO::DescriptorType::RayTracing
4208       Вызывает INC_DWORD_STAT(STAT_SerializedRayTracingPipelineStateCount)
4209       Вызывает Meta.Shaders.Add(Item.RayTracingDesc.ShaderHash)
4210       Выходит из ближайшего цикла или switch — break;
4212     Ветка default
4214       Вызывает check(false)
4215       Выходит из ближайшего цикла или switch — break;
4219   Вызывает check(Meta.FileGuid != FGuid())
4220   Вызывает Output.TOC.MetaData.Add(Meta.Stats.PSOHash, Meta)
4221   Вызывает Output.PSOs.Add(Meta.Stats.PSOHash, Item)
4224 Объявляет — FArchive* FileWriter = IFileManager::Get().CreateFileWriter(*Path);
4225 Если (!FileWriter)
4227   Возвращает false
4229 Вызывает FileWriter->SetGameNetVer(FPipelineCacheFileFormatCurrentVersion)
4230 Операция — *FileWriter << Output.Header
4232 Объявляет — uint64 PSOOffset = (uint64)FileWriter->Tell();
4234 Перебор — for (auto& Entry : Output.TOC.MetaData)
4236   Объявляет — FPipelineCacheFileFormatPSO& PSO = Output.PSOs.FindChecked(Entry.Key);
4238   Объявляет — uint32 PSOHash = Entry.Key;
4240   Записывает в Entry.Value.FileOffset значение PSOOffset
4241   Записывает в Entry.Value.FileGuid значение Output.Header.Guid
4243   Объявляет — TArray<uint8> Bytes;
4244   Объявляет — FMemoryWriter Wr(Bytes);
4245   Вызывает Wr.SetGameNetVer(FPipelineCacheFileFormatCurrentVersion)
4246   Операция — Wr << PSO
4248   Вызывает FileWriter->Serialize(Bytes.GetData(), Wr.TotalSize())
4250   Записывает в Entry.Value.FileSize значение Wr.TotalSize()
4251   Обновляет PSOOffset операцией += с Entry.Value.FileSize
4254 Вызывает FileWriter->Seek(0)
4256 Записывает в Output.Header.TableOffset значение PSOOffset
4257 Операция — *FileWriter << Output.Header
4259 Вызывает FileWriter->Seek(PSOOffset)
4260 Операция — *FileWriter << Output.TOC
4262 Вызывает FileWriter->Flush()
4264 Объявляет — bool bOK = !FileWriter->IsError();
4266 Вызывает FileWriter->Close()
4268 Операция — delete FileWriter
4269 Возвращает bOK
```

<a id="sym-1513620"></a>

## FPipelineFileCacheManager::MergePipelineFileCaches

Source/Runtime/RHI/Private/PipelineFileCache.cpp, строка 4273 · function

```
bool FPipelineFileCacheManager::MergePipelineFileCaches(FString const & PathA,FString const & PathB,FPipelineFileCacheManager::PSOOrder Order,FString const & OutputPath)
```

AST с фрагментами · строки 4273–4415

```
4275 Объявляет — bool bOK = false;
4277 Объявляет — FPipelineCacheFileData A = FPipelineCacheFileData::Open(PathA);
4278 Объявляет — FPipelineCacheFileData B = FPipelineCacheFileData::Open(PathB);
4280 Если (A.Header.Magic == FPipelineCacheFileFormatMagic && B.Header.Magic == FPipelineCacheFileFormatMagic && A.Header.GameVersion == B.Header.GameVersion && A.Header.Platform == B.Header.Platform && A.Header.Version == FPipelineCacheFileFormatCurrentVersion && B.Header.Version == FPipelineCacheFileFormatCurrentVersion)
4282   Объявляет — FPipelineCacheFileData Output;
4283   Записывает в Output.Header.Magic значение FPipelineCacheFileFormatMagic
4284   Записывает в Output.Header.Version значение FPipelineCacheFileFormatCurrentVersion
4285   Записывает в Output.Header.GameVersion значение A.Header.GameVersion
4286   Записывает в Output.Header.Platform значение A.Header.Platform
4287   Записывает в Output.Header.TableOffset значение 0
4288   Записывает в Output.Header.Guid значение FGuid::NewGuid()
4290   Объявляет — uint32 MergeCount = 0;
4291   Перебор — for (auto const& Entry : A.TOC.MetaData)
4294     Если ((Entry.Value.EngineFlags & FPipelineCacheFlagInvalidPSO) != 0)
4296       Переходит к следующей итерации — continue;
4299     Вызывает Output.TOC.MetaData.Add(Entry.Key, Entry.Value)
4301   Перебор — for (auto const& Entry : B.TOC.MetaData)
4304     Если ((Entry.Value.EngineFlags & FPipelineCacheFlagInvalidPSO) != 0)
4306       Переходит к следующей итерации — continue;
4310     Объявляет — auto* ExistingMetaEntry = Output.TOC.MetaData.Find(Entry.Key);
4311     Если (ExistingMetaEntry != nullptr)
4313       Обновляет ExistingMetaEntry->UsageMask операцией |= с Entry.Value.UsageMask
4314       Обновляет ExistingMetaEntry->EngineFlags операцией |= с Entry.Value.EngineFlags
4315       Операция — ++MergeCount
4317     Иначе
4319       Вызывает Output.TOC.MetaData.Add(Entry.Key, Entry.Value)
4323   Вызывает FPipelineCacheFile::SortMetaData(Output.TOC.MetaData, Order)
4324   Записывает в Output.TOC.SortedOrder значение Order
4326   Объявляет — FArchive* FileWriter = IFileManager::Get().CreateFileWriter(*OutputPath);
4327   Если (FileWriter)
4329     Вызывает FileWriter->SetGameNetVer(FPipelineCacheFileFormatCurrentVersion)
4330     Вызывает FileWriter->Seek(0)
4331     Операция — *FileWriter << Output.Header
4333     Объявляет — uint64 PSOOffset = (uint64)FileWriter->Tell();
4335     Объявляет — TSet<uint32> HashesToRemove;
4337     Перебор — for (auto& Entry : Output.TOC.MetaData)
4339       Объявляет — FPipelineCacheFileFormatPSO PSO;
4340       Если (Entry.Value.FileGuid == A.Header.Guid)
4342         Записывает в PSO значение A.PSOs.FindChecked(Entry.Key)
4344       Иначе
4344         Если (Entry.Value.FileGuid == B.Header.Guid)
4346           Записывает в PSO значение B.PSOs.FindChecked(Entry.Key)
4348         Иначе
4350           Вызывает HashesToRemove.Add(Entry.Key)
4351           Переходит к следующей итерации — continue;
4354       Объявляет — uint32 PSOHash = Entry.Key;
4356       Записывает в Entry.Value.FileOffset значение PSOOffset
4357       Записывает в Entry.Value.FileGuid значение Output.Header.Guid
4359       Объявляет — TArray<uint8> Bytes;
4360       Объявляет — FMemoryWriter Wr(Bytes);
4361       Вызывает Wr.SetGameNetVer(FPipelineCacheFileFormatCurrentVersion)
4362       Операция — Wr << PSO
4364       Вызывает FileWriter->Serialize(Bytes.GetData(), Wr.TotalSize())
4366       Записывает в Entry.Value.FileSize значение Wr.TotalSize()
4367       Обновляет PSOOffset операцией += с Entry.Value.FileSize
4370     Перебор — for (uint32 Key : HashesToRemove)
4372       Вызывает Output.TOC.MetaData.Remove(Key)
4375     Вызывает FileWriter->Seek(0)
4377     Записывает в Output.Header.TableOffset значение PSOOffset
4378     Операция — *FileWriter << Output.Header
4380     Вызывает FileWriter->Seek(PSOOffset)
4381     Операция — *FileWriter << Output.TOC
4383     Вызывает FileWriter->Flush()
4385     Записывает в bOK значение !FileWriter->IsError()
4387     Вызывает UE_CLOGF(!bOK, LogRHI, Error, "Failed to write output file: %ls.", *OutputPath)
4389     Вызывает FileWriter->Close()
4391     Операция — delete FileWriter
4393   Иначе
4395     Вызывает UE_LOGF(LogRHI, Error, "Failed to open output file: %ls.", *OutputPath)
4398 Иначе
4398   Если (A.Header.GameVersion != B.Header.GameVersion)
4400     Вызывает UE_LOGF(LogRHI, Error, "Incompatible game versions: %u vs. %u.", A.Header.GameVersion, B.Header.GameVersion)
4402   Иначе
4402     Если (A.Header.Platform != B.Header.Platform)
4404       Вызывает UE_LOGF(LogRHI, Error, "Incompatible shader platforms: %ls vs. %ls.", *LegacyShaderPlatformToShaderFormat(A.Header.Platform).ToString(), *LegacyShaderPlatformToShaderFormat(B.Header.Platform).ToString())
4406     Иначе
4406       Если (A.Header.Version != B.Header.Version)
4408         Вызывает UE_LOGF(LogRHI, Error, "Incompatible file versions: %u vs. %u.", A.Header.Version, B.Header.Version)
4410       Иначе
4412         Вызывает UE_LOG(LogRHI, Error, TEXT("Incompatible file headers: %" UINT64_FMT " vs. %" UINT64_FMT ": expected %" UINT64_FMT "."), A.Header.Magic, B.Header.Magic, FPipelineCacheFileFormatMagic)
4414 Возвращает bOK
```

<a id="sym-1513621"></a>

## FPipelineCacheFileFormatPSO::FPipelineFileCacheRayTracingDesc::FPipelineFileCacheRayTracingDesc

Source/Runtime/RHI/Private/PipelineFileCache.cpp, строка 4417 · function

```
FPipelineCacheFileFormatPSO::FPipelineFileCacheRayTracingDesc::FPipelineFileCacheRayTracingDesc(const FRayTracingPipelineStateInitializer & Initializer,const FRHIRayTracingShader * ShaderRHI)
```

Границы Ctags · строки 4417–4422

```
4421 Пустое тело функции.
```

<a id="sym-1513622"></a>

## FPipelineCacheFileFormatPSO::FPipelineFileCacheRayTracingDesc::HeaderLine

Source/Runtime/RHI/Private/PipelineFileCache.cpp, строка 4424 · function

```
FString FPipelineCacheFileFormatPSO::FPipelineFileCacheRayTracingDesc::HeaderLine() const
```

Границы Ctags · строки 4424–4440

```
4426 Объявляет — FString Result("RayTracingShader,DeprecatedMaxPayloadSizeInBytes,Frequency,ShaderBindingLayout-Hash,ShaderBindingLayout-Flags,ShaderBindingLayout-NumUBEntries");
4427 Цикл — for (int32 Index = 0; Index < FRHIShaderBindingLayout::MaxUniformBufferEntries; Index++)
4429   Обновляет Result операцией += с FString::Printf(TEXT(",%s%d,%s%d,%s%d,%s%d,%s%d,%s%d") , TEXT("ShaderBindingLayout-UBEntry-Name"), Index , TEXT("ShaderBindingLayout-UBEntry-RegisterSpace"), Index , TEXT("ShaderBindingLayout-UBEntry-CBVResourceIndex"), Index , TEXT("ShaderBindingLayout-UBEntry-BaseSRVResourceIndex"), Index , TEXT("ShaderBindingLayout-UBEntry-BaseUAVResourceIndex"), Index , TEXT("ShaderBindingLayout-UBEntry-BaseSamplerResourceIndex"), Index )
4439 Возвращает Result
```

<a id="sym-1513623"></a>

## FPipelineCacheFileFormatPSO::FPipelineFileCacheRayTracingDesc::ToString

Source/Runtime/RHI/Private/PipelineFileCache.cpp, строка 4442 · function

```
FString FPipelineCacheFileFormatPSO::FPipelineFileCacheRayTracingDesc::ToString() const
```

Границы Ctags · строки 4442–4466

```
4444 Объявляет — FString Result = FString::Printf(TEXT("%s,%d,%d,%d,%d,%d") , *ShaderHash.ToString() , DeprecatedMaxPayloadSizeInBytes , uint32(Frequency) , ShaderBindingLayout.GetHash() , uint32{EnumToUnderlyingType(ShaderBindingLayout.GetFlags())} , ShaderBindingLayout.GetNumUniformBufferEntries() );
4453 Цикл — for (uint32 Index = 0; Index < FRHIShaderBindingLayout::MaxUniformBufferEntries; Index++)
4455   Объявляет — FRHIUniformBufferShaderBindingLayout Entry = Index < ShaderBindingLayout.GetNumUniformBufferEntries() ? ShaderBindingLayout.GetUniformBufferEntry(Index) : FRHIUniformBufferShaderBindingLayout();
4456   Обновляет Result операцией += с FString::Printf(TEXT(",%s,%d,%d,%d,%d,%d") , Entry.LayoutName.Len() > 0 ? *Entry.LayoutName : TEXT("None") , Entry.RegisterSpace , Entry.CBVResourceIndex , Entry.BaseSRVResourceIndex , Entry.BaseUAVResourceIndex , Entry.BaseSamplerResourceIndex )
4465 Возвращает Result
```

<a id="sym-1513624"></a>

## FPipelineCacheFileFormatPSO::FPipelineFileCacheRayTracingDesc::AddToReadableString

Source/Runtime/RHI/Private/PipelineFileCache.cpp, строка 4468 · function

```
void FPipelineCacheFileFormatPSO::FPipelineFileCacheRayTracingDesc::AddToReadableString(TReadableStringBuilder & OutBuilder) const
```

Границы Ctags · строки 4468–4488

```
4471 Выбор ветви — switch (Frequency)
4473   Ветка SF_RayGen
4474     Операция — OutBuilder << TEXT(" RGS:")
4475     Выходит из ближайшего цикла или switch — break;
4476   Ветка SF_RayCallable
4477     Операция — OutBuilder << TEXT(" RCS:")
4478     Выходит из ближайшего цикла или switch — break;
4479   Ветка SF_RayHitGroup
4480     Операция — OutBuilder << TEXT(" RHGS:")
4481     Выходит из ближайшего цикла или switch — break;
4482   Ветка SF_RayMiss
4483     Операция — OutBuilder << TEXT(" RMS:")
4484     Выходит из ближайшего цикла или switch — break;
4486 Операция — OutBuilder << ShaderHash.ToString()
4487 Операция — OutBuilder << TEXT(" AHGI ")
```

<a id="sym-1513625"></a>

## FPipelineCacheFileFormatPSO::FPipelineFileCacheRayTracingDesc::FromString

Source/Runtime/RHI/Private/PipelineFileCache.cpp, строка 4490 · function

```
void FPipelineCacheFileFormatPSO::FPipelineFileCacheRayTracingDesc::FromString(const FString & Src)
```

Границы Ctags · строки 4490–4540

```
4492 Объявляет — TArray<FString> Parts;
4493 Вызывает Src.TrimStartAndEnd().ParseIntoArray(Parts, TEXT(","))
4496 Если (Parts.Num() != (6 + 6 * FRHIShaderBindingLayout::MaxUniformBufferEntries))
4498   Завершает вызов без значения
4501 Вызывает ShaderHash.FromString(Parts[0])
4504 Вызывает LexFromString(DeprecatedMaxPayloadSizeInBytes, Parts[1])
4506 Объявляет — uint32 Temp = 0;
4507 Вызывает LexFromString(Temp, Parts[2])
4508 Записывает в Frequency значение EShaderFrequency(Temp)
4510 Объявляет — uint32 ShaderBiningLayoutHash;
4511 Вызывает LexFromString(ShaderBiningLayoutHash, Parts[3])
4513 Вызывает LexFromString(Temp, Parts[4])
4514 Объявляет — EShaderBindingLayoutFlags ShaderBindingLayoutFlags = (EShaderBindingLayoutFlags) Temp;
4516 Объявляет — uint32 ShaderBindingLayoutNumUniformBuffers;
4517 Вызывает LexFromString(ShaderBindingLayoutNumUniformBuffers, Parts[5])
4519 Объявляет — uint32 CurrentPartIndex = 6;
4520 Объявляет — TArray<FRHIUniformBufferShaderBindingLayout> ShaderBindingLayoutUBEntries;
4521 Вызывает ShaderBindingLayoutUBEntries.SetNum(ShaderBindingLayoutNumUniformBuffers)
4522 Цикл — for (uint32 UBEntryIndex = 0; UBEntryIndex < ShaderBindingLayoutNumUniformBuffers; ++UBEntryIndex)
4524   Объявляет — FRHIUniformBufferShaderBindingLayout& UBEntry = ShaderBindingLayoutUBEntries[UBEntryIndex];
4525   Записывает в UBEntry.LayoutName значение Parts[CurrentPartIndex++]
4526   Вызывает LexFromString(Temp, Parts[CurrentPartIndex++])
4527   Записывает в UBEntry.RegisterSpace значение Temp
4528   Вызывает LexFromString(Temp, Parts[CurrentPartIndex++])
4529   Записывает в UBEntry.CBVResourceIndex значение Temp
4530   Вызывает LexFromString(Temp, Parts[CurrentPartIndex++])
4531   Записывает в UBEntry.BaseSRVResourceIndex значение Temp
4532   Вызывает LexFromString(Temp, Parts[CurrentPartIndex++])
4533   Записывает в UBEntry.BaseUAVResourceIndex значение Temp
4534   Вызывает LexFromString(Temp, Parts[CurrentPartIndex++])
4535   Записывает в UBEntry.BaseSamplerResourceIndex значение Temp
4538 Записывает в ShaderBindingLayout значение FRHIShaderBindingLayout(ShaderBindingLayoutFlags, ShaderBindingLayoutUBEntries)
4539 Вызывает check(ShaderBindingLayout.GetHash() == ShaderBiningLayoutHash)
```

<a id="sym-1513626"></a>

## FPipelineCacheFileFormatPSO::Init

Source/Runtime/RHI/Private/PipelineFileCache.cpp, строка 4542 · function

```
bool FPipelineCacheFileFormatPSO::Init(FPipelineCacheFileFormatPSO & PSO,FPipelineCacheFileFormatPSO::FPipelineFileCacheRayTracingDesc const & Desc)
```

AST · строки 4542–4554

```
4544 Записывает в PSO.Type значение DescriptorType::RayTracing
4546 Ветка препроцессора — #if PSO_COOKONLY_DATA
4547   Записывает в PSO.UsageMask значение 0
4548   Записывает в PSO.BindCount значение 0
4551 Записывает в PSO.RayTracingDesc значение Desc
4553 Возвращает true
```

<a id="sym-1513627"></a>

## PipelineStateCache::WaitForAllTasks

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 28 · prototype

```
void PipelineStateCache::WaitForAllTasks()
```

[Разбор связанной реализации](symbols-1514.md#sym-1513903)

Комментарий исходника

```
Waits for any pending tasks to complete.
```

<a id="sym-1513628"></a>

## CSV_DECLARE_CATEGORY_EXTERN

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 43 · prototype

```
CSV_DECLARE_CATEGORY_EXTERN(PSO)
```

[Одноимённые определения макроса](macros.md#macro-198)

<a id="sym-1513629"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 46 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogPSOHitching,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1513630"></a>

## GetTypeHash

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 77 · function

```
uint32 GetTypeHash(const FBoundShaderStateInput & Input)
```

AST · строки 77–98

```
79 Объявляет — uint32 Hash = GetTypeHash(Input.VertexDeclarationRHI);
80 Записывает в Hash значение HashCombineFast(Hash, GetTypeHash(Input.VertexShaderRHI))
81 Записывает в Hash значение HashCombineFast(Hash, GetTypeHash(Input.VertexShaderSpecializationConstants))
82 Записывает в Hash значение HashCombineFast(Hash, GetTypeHash(Input.PixelShaderRHI))
83 Записывает в Hash значение HashCombineFast(Hash, GetTypeHash(Input.PixelShaderSpecializationConstants))
84 Ветка препроцессора — #if PLATFORM_SUPPORTS_MESH_SHADERS
85   Записывает в Hash значение HashCombineFast(Hash, GetTypeHash(Input.GetMeshShader()))
86   Записывает в Hash значение HashCombineFast(Hash, GetTypeHash(Input.MeshShaderSpecializationConstants))
87   Записывает в Hash значение HashCombineFast(Hash, GetTypeHash(Input.GetAmplificationShader()))
88   Записывает в Hash значение HashCombineFast(Hash, GetTypeHash(Input.AmplificationShaderSpecializationConstants))
90 Ветка препроцессора — #if PLATFORM_SUPPORTS_WORKGRAPH_SHADERS
91   Записывает в Hash значение HashCombineFast(Hash, GetTypeHash(Input.GetWorkGraphShader()))
93 Ветка препроцессора — #if PLATFORM_SUPPORTS_GEOMETRY_SHADERS
94   Записывает в Hash значение HashCombineFast(Hash, GetTypeHash(Input.GetGeometryShader()))
95   Записывает в Hash значение HashCombineFast(Hash, GetTypeHash(Input.GeometryShaderSpecializationConstants))
97 Возвращает Hash
```

<a id="sym-1513631"></a>

## GetTypeHash

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 100 · function

```
uint32 GetTypeHash(const FExclusiveDepthStencil & Ds)
```

Возвращает результат GetTypeHash с аргументами Ds.Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 100–103

```
102 Возвращает GetTypeHash(Ds.Value)
```

<a id="sym-1513632"></a>

## GetTypeHash

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 105 · function

```
uint32 GetTypeHash(const FComputePipelineStateInitializer & Initializer)
```

AST · строки 105–110

```
107 Объявляет — uint32 Hash = GetTypeHash(Initializer.ComputeShader);
108 Записывает в Hash значение HashCombineFast(Hash, GetTypeHash(Initializer.SpecializationConstants))
109 Возвращает Hash
```

<a id="sym-1513633"></a>

## GetTypeHash

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 112 · function

```
uint32 GetTypeHash(const FGraphicsPipelineStateInitializer & Initializer)
```

AST · строки 112–142

```
114 Объявляет — uint32 Hash = GetTypeHash(Initializer.BoundShaderState);
115 Записывает в Hash значение HashCombineFast(Hash, GetTypeHash(Initializer.BlendState))
116 Записывает в Hash значение HashCombineFast(Hash, GetTypeHash(Initializer.RasterizerState))
117 Записывает в Hash значение HashCombineFast(Hash, GetTypeHash(Initializer.DepthStencilState))
118 Записывает в Hash значение HashCombineFast(Hash, GetTypeHash(Initializer.PrimitiveType))
119 Записывает в Hash значение HashCombineFast(Hash, GetTypeHash(Initializer.RenderTargetsEnabled))
120 Записывает в Hash значение HashCombineFast(Hash, GetTypeHash(Initializer.RenderTargetFormats))
121 Цикл — for (int32 Index = 0; Index < Initializer.RenderTargetFlags.Num(); ++Index)
123   Записывает в Hash значение HashCombineFast(Hash, GetTypeHash(Initializer.RenderTargetFlags[Index] & FGraphicsPipelineStateInitializer::RelevantRenderTargetFlagMask))
125 Записывает в Hash значение HashCombineFast(Hash, GetTypeHash(Initializer.DepthStencilTargetFormat))
126 Записывает в Hash значение HashCombineFast(Hash, GetTypeHash(Initializer.DepthStencilTargetFlag & FGraphicsPipelineStateInitializer::RelevantDepthStencilFlagMask))
127 Записывает в Hash значение HashCombineFast(Hash, GetTypeHash(Initializer.DepthTargetLoadAction))
128 Записывает в Hash значение HashCombineFast(Hash, GetTypeHash(Initializer.DepthTargetStoreAction))
129 Записывает в Hash значение HashCombineFast(Hash, GetTypeHash(Initializer.StencilTargetLoadAction))
130 Записывает в Hash значение HashCombineFast(Hash, GetTypeHash(Initializer.StencilTargetStoreAction))
131 Записывает в Hash значение HashCombineFast(Hash, GetTypeHash(Initializer.DepthStencilAccess))
132 Записывает в Hash значение HashCombineFast(Hash, GetTypeHash(Initializer.NumSamples))
133 Записывает в Hash значение HashCombineFast(Hash, GetTypeHash(Initializer.SubpassHint))
134 Записывает в Hash значение HashCombineFast(Hash, GetTypeHash(Initializer.SubpassIndex))
135 Записывает в Hash значение HashCombineFast(Hash, GetTypeHash(Initializer.ConservativeRasterization))
136 Записывает в Hash значение HashCombineFast(Hash, GetTypeHash(Initializer.bDepthBounds))
137 Записывает в Hash значение HashCombineFast(Hash, GetTypeHash(Initializer.MultiViewCount))
138 Записывает в Hash значение HashCombineFast(Hash, GetTypeHash(Initializer.bHasFragmentDensityAttachment))
139 Записывает в Hash значение HashCombineFast(Hash, GetTypeHash(Initializer.bAllowVariableRateShading))
140 Записывает в Hash значение HashCombineFast(Hash, GetTypeHash(Initializer.ShadingRate))
141 Возвращает Hash
```

<a id="sym-1513634"></a>

## DumpPipelineCacheStats

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 242 · prototype

```
void DumpPipelineCacheStats()
```

[Разбор связанной реализации](symbols-1514.md#sym-1513902)

<a id="sym-1513635"></a>

## CheckAndUpdateHitchCountStat

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 300 · function

```
uint64 CheckAndUpdateHitchCountStat(FPSOPrecacheRequestID::EType PSOType,bool bIsRuntimePSO,const FPSOCompilationDebugData & PSOCompilationDebugData,uint64 StartTime,EPSOPrecacheResult PSOPrecacheResult)
```

AST · строки 300–371

```
302 Объявляет — uint64 PSOCompilationTime = FPlatformTime::Cycles64() - StartTime;
303 Если (!bIsRuntimePSO)
305   Возвращает PSOCompilationTime
308 Вызывает RuntimePSOCreationCount.fetch_add(1, std::memory_order_relaxed)
310 Объявляет — int32 RuntimePSOCreationHitchThreshold = CVarPSORuntimeCreationHitchThreshold.GetValueOnAnyThread();
311 Объявляет — double PSOCreationTimeMs = FPlatformTime::ToMilliseconds64(PSOCompilationTime);
312 Если (PSOCreationTimeMs > RuntimePSOCreationHitchThreshold)
314   Если (PSOType == FPSOPrecacheRequestID::EType::Graphics)
316     Ветка препроцессора — #if WITH_RHI_BREADCRUMBS
317       Вызывает UE_LOGF(LogPSOHitching, Verbose, "Runtime graphics PSO creation hitch (%.2f msec) for Resource %ls in Pass %ls (precache status: %ls) - Breadcrumbs: %ls", PSOCreationTimeMs, *PSOCompilationDebugData.ResourceName, PSOCompilationDebugData.PassName ? PSOCompilationDebugData.PassName : TEXT("Unknown"), LexToString(PSOPrecacheResult), PSOCompilationDebugData.BreadcrumbNode ? *PSOCompilationDebugData.BreadcrumbNode->GetFullPath() : TEXT("Unknown"))
319       Ветка препроцессора — #else
320         Вызывает UE_LOGF(LogPSOHitching, Verbose, "Runtime graphics PSO creation hitch (%.2f msec) for Resource %ls in Pass %ls (precache status: %ls)", PSOCreationTimeMs, *PSOCompilationDebugData.ResourceName, PSOCompilationDebugData.PassName ? PSOCompilationDebugData.PassName : TEXT("Unknown"), LexToString(PSOPrecacheResult))
323     Вызывает INC_DWORD_STAT(STAT_RuntimeGraphicsPSOHitchCount)
324     Вызывает CSV_CUSTOM_STAT(PSO, GraphicsPSOHitch, 1, ECsvCustomStatOp::Accumulate)
325     Вызывает CSV_CUSTOM_STAT(PSO, GraphicsPSOHitchTime, PSOCreationTimeMs, ECsvCustomStatOp::Accumulate)
326     Вызывает GraphicsPSOCreationHitchCount.fetch_add(1, std::memory_order_relaxed)
328   Иначе
328     Если (PSOType == FPSOPrecacheRequestID::EType::Compute)
330       Ветка препроцессора — #if WITH_RHI_BREADCRUMBS
331         Вызывает UE_LOGF(LogPSOHitching, Verbose, "Runtime compute PSO creation hitch (%.2f msec) for Resource %ls in Pass %ls (precache status: %ls) - Breadcrumbs: %ls", PSOCreationTimeMs, *PSOCompilationDebugData.ResourceName, PSOCompilationDebugData.PassName ? PSOCompilationDebugData.PassName : TEXT("Unknown"), LexToString(PSOPrecacheResult), PSOCompilationDebugData.BreadcrumbNode ? *PSOCompilationDebugData.BreadcrumbNode->GetFullPath() : TEXT("Unknown"))
333         Ветка препроцессора — #else
334           Вызывает UE_LOGF(LogPSOHitching, Verbose, "Runtime compute PSO creation hitch (%.2f msec) for Resource %ls in Pass %ls (precache status: %ls)", PSOCreationTimeMs, *PSOCompilationDebugData.ResourceName, PSOCompilationDebugData.PassName ? PSOCompilationDebugData.PassName : TEXT("Unknown"), LexToString(PSOPrecacheResult))
337       Вызывает INC_DWORD_STAT(STAT_RuntimeComputePSOHitchCount)
338       Вызывает CSV_CUSTOM_STAT(PSO, ComputePSOHitch, 1, ECsvCustomStatOp::Accumulate)
339       Вызывает CSV_CUSTOM_STAT(PSO, ComputePSOHitchTime, PSOCreationTimeMs, ECsvCustomStatOp::Accumulate)
340       Вызывает ComputePSOCreationHitchCount.fetch_add(1, std::memory_order_relaxed)
345   Если (PSOPrecacheResult == EPSOPrecacheResult::Complete)
347     Вызывает PrecachedPSOCreationHitchCount.fetch_add(1, std::memory_order_relaxed)
349     Если (PSOCreationTimeMs > GPSOPrecacheUnhealthyCacheHitchThresholdMs)
351       Объявляет — int32 CurrentDriverCacheHitchCount = UnhealthyDriverCachePSOCreationHitchCount.fetch_add(1, std::memory_order_relaxed) + 1;
353       Если (CurrentDriverCacheHitchCount == GPSOPrecacheUnhealthyCacheMaxHitches)
355         Вызывает UE_LOGF(LogPSOHitching, Warning, "Encountered %d PSO creation hitches (threshold: %dms) from PSOs that were precached. This could be an indication of an unhealthy driver cache.", CurrentDriverCacheHitchCount, GPSOPrecacheUnhealthyCacheHitchThresholdMs)
356         Вызывает bDriverCacheSuspectedUnhealthy.store(true, std::memory_order_relaxed)
361   Объявляет — uint32 TotalHitches = TotalPSOCreationHitchCount.fetch_add(1, std::memory_order_relaxed) + 1;
362   Если (TotalHitches > 0 && TotalHitches % 50 == 0)
365     Вызывает UE_LOGF(LogPSOHitching, Log, "Encountered %d PSO creation hitches so far (%d graphics, %d compute). %d of them were precached.", TotalHitches, GraphicsPSOCreationHitchCount.load(std::memory_order_relaxed), ComputePSOCreationHitchCount.load(std::memory_order_relaxed), PrecachedPSOCreationHitchCount.load(std::memory_order_relaxed))
370 Возвращает PSOCompilationTime
```

<a id="sym-1513636"></a>

## ShouldKeepPrecachedPSOsForIHV

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 459 · function

```
bool ShouldKeepPrecachedPSOsForIHV()
```

AST · строки 459–462

```
461 Возвращает (IsRHIDeviceNVIDIA() || IsRHIDeviceQualcomm())
```

<a id="sym-1513637"></a>

## ShouldKeepPrecachedPSOsInMemory

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 464 · function

```
bool ShouldKeepPrecachedPSOsInMemory()
```

AST · строки 464–467

```
466 Возвращает GPSOPrecacheKeepInMemoryUntilUsed && ShouldKeepPrecachedPSOsForIHV()
```

<a id="sym-1513638"></a>

## ShouldTrackUsedPrecachedPSOs

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 469 · function

```
bool ShouldTrackUsedPrecachedPSOs()
```

AST · строки 469–472

```
471 Возвращает ShouldKeepPrecachedPSOsInMemory() && GPSOPrecacheKeepInMemoryUntilUsed == 2
```

<a id="sym-1513639"></a>

## LexToString

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 474 · function

```
const TCHAR * LexToString(EPSOPrecacheResult Result)
```

AST · строки 474–488

```
476 Выбор ветви — switch (Result)
478   Ветка EPSOPrecacheResult::Active
478     Возвращает TEXT("Precaching")
479   Ветка EPSOPrecacheResult::Complete
479     Возвращает TEXT("Precached")
480   Ветка EPSOPrecacheResult::Missed
480     Возвращает TEXT("Missed")
481   Ветка EPSOPrecacheResult::TooLate
481     Возвращает TEXT("Too Late")
482   Ветка EPSOPrecacheResult::NotSupported
482     Возвращает TEXT("Not Supported")
483   Ветка EPSOPrecacheResult::Untracked
483     Возвращает TEXT("Untracked")
484   Ветка EPSOPrecacheResult::Unknown
485     Операция — [[fallthrough]];
486   Ветка default
486     Возвращает TEXT("Unknown")
```

<a id="sym-1513640"></a>

## GetPSOCompileTypeFromPrecachePriority

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 490 · function

```
FGraphicsPipelineStateInitializer::EPSOPrecacheCompileType GetPSOCompileTypeFromPrecachePriority(EPSOPrecachePriority PrecachePriority)
```

AST · строки 490–503

```
492 Выбор ветви — switch (PrecachePriority)
494   Ветка EPSOPrecachePriority::Highest
495     Возвращает FGraphicsPipelineStateInitializer::EPSOPrecacheCompileType::MaxPri
496   Ветка EPSOPrecachePriority::High
497   Ветка EPSOPrecachePriority::Medium
498     Возвращает FGraphicsPipelineStateInitializer::EPSOPrecacheCompileType::NormalPri
499   Ветка default
499     Вызывает checkNoEntry()
499     Операция — [[fallthrough]];
500   Ветка EPSOPrecachePriority::Low
501     Возвращает FGraphicsPipelineStateInitializer::EPSOPrecacheCompileType::MinPri
```

<a id="sym-1513641"></a>

## GetQueuedWorkPriorityFromPSOPrecachePriority

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 505 · function

```
EQueuedWorkPriority GetQueuedWorkPriorityFromPSOPrecachePriority(EPSOPrecachePriority PrecachePriority)
```

AST · строки 505–519

```
507 Выбор ветви — switch (PrecachePriority)
509   Ветка EPSOPrecachePriority::Highest
510     Возвращает EQueuedWorkPriority::Highest
511   Ветка EPSOPrecachePriority::High
512     Возвращает EQueuedWorkPriority::High
513   Ветка EPSOPrecachePriority::Low
514     Возвращает EQueuedWorkPriority::Low
515   Ветка default
515     Вызывает checkNoEntry()
515     Операция — [[fallthrough]];
516   Ветка EPSOPrecachePriority::Medium
517     Возвращает EQueuedWorkPriority::Normal
```

<a id="sym-1513642"></a>

## GetPSOPrecachePriorityFromQueuePri

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 521 · function

```
EPSOPrecachePriority GetPSOPrecachePriorityFromQueuePri(EQueuedWorkPriority QueuePri)
```

AST · строки 521–537

```
523 Выбор ветви — switch (QueuePri)
525   Ветка EQueuedWorkPriority::Blocking
526   Ветка EQueuedWorkPriority::Highest
527     Возвращает EPSOPrecachePriority::Highest
528   Ветка EQueuedWorkPriority::High
529     Возвращает EPSOPrecachePriority::High
530   Ветка EQueuedWorkPriority::Low
531   Ветка EQueuedWorkPriority::Lowest
532     Возвращает EPSOPrecachePriority::Low
533   Ветка default
533     Вызывает checkNoEntry()
533     Операция — [[fallthrough]];
534   Ветка EQueuedWorkPriority::Normal
535     Возвращает EPSOPrecachePriority::Medium
```

<a id="sym-1513643"></a>

## FPSOQueuedThreadPoolWrapper::FPSOQueuedThreadPoolWrapper

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 545 · function

```
FPSOQueuedThreadPoolWrapper::FPSOQueuedThreadPoolWrapper(FQueuedThreadPool * InWrappedQueuedThreadPool)
```

AST · строки 545–547

```
546 Инициализирует — : FQueuedThreadPoolWrapper(InWrappedQueuedThreadPool)
547 Пустое тело функции.
```

<a id="sym-1513644"></a>

## FPSOQueuedThreadPoolWrapper::CanSchedule

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 550 · function

```
bool FPSOQueuedThreadPoolWrapper::CanSchedule(EQueuedWorkPriority QueuePriority) const
```

AST · строки 550–558

```
552 Если (FQueuedThreadPoolWrapper::CanSchedule(QueuePriority))
554   Объявляет — const EPSOPrecachePriority PrecachePriority = GetPSOPrecachePriorityFromQueuePri(QueuePriority);
555   Возвращает ((int32)PrecachePriority >= GPSOPrecacheProcessPriorityThreshold)
557 Возвращает false
```

<a id="sym-1513645"></a>

## FPSOPrecacheThreadPool::~FPSOPrecacheThreadPool

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 564 · function

```
FPSOPrecacheThreadPool::~FPSOPrecacheThreadPool()
```

AST · строки 564–568

```
567 Вызывает check(PSOPrecompileCompileThreadPool.load() == nullptr)
```

<a id="sym-1513646"></a>

## FPSOPrecacheThreadPool::Get

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 570 · function

```
FQueuedThreadPool & FPSOPrecacheThreadPool::Get()
```

Границы Ctags · строки 570–585

```
572 Если (PSOPrecompileCompileThreadPool.load() == nullptr)
574   Объявляет — FScopeLock lock(&LockCS);
575   Если (PSOPrecompileCompileThreadPool.load() == nullptr)
577     Вызывает check(UsePool())
579     Объявляет — FQueuedThreadPool* PSOPrecompileCompileThreadPoolLocal = FPSOQueuedThreadPoolWrapper::Allocate();
580     Вызывает PSOPrecompileCompileThreadPoolLocal->Create(GetDesiredPoolSize(), 512 * 1024, (EThreadPriority)GPSOPrecompileThreadPoolThreadPriority, TEXT("PSOPrecompilePool"))
581     Записывает в PSOPrecompileCompileThreadPool значение new FPSOQueuedThreadPoolWrapper(PSOPrecompileCompileThreadPoolLocal)
584 Возвращает *PSOPrecompileCompileThreadPool
```

<a id="sym-1513647"></a>

## FPSOPrecacheThreadPool::ShutdownThreadPool

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 587 · function

```
void FPSOPrecacheThreadPool::ShutdownThreadPool()
```

AST · строки 587–594

```
589 Объявляет — FQueuedThreadPool* LocalPool = PSOPrecompileCompileThreadPool.exchange(nullptr);
590 Если (LocalPool != nullptr)
592   Операция — delete LocalPool
```

<a id="sym-1513648"></a>

## FPSOPrecacheThreadPool::GetDesiredPoolSize

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 596 · function

```
int32 FPSOPrecacheThreadPool::GetDesiredPoolSize()
```

AST · строки 596–609

```
598 Если (GPSOPrecompileThreadPoolSize > 0)
600   Вызывает ensure(GPSOPrecompileThreadPoolPercentOfHardwareThreads == 0)
601   Возвращает GPSOPrecompileThreadPoolSize
603 Если (GPSOPrecompileThreadPoolPercentOfHardwareThreads > 0)
605   Объявляет — int32 NumThreads = FMath::CeilToInt((float)FPlatformMisc::NumberOfCoresIncludingHyperthreads() * (float)GPSOPrecompileThreadPoolPercentOfHardwareThreads / 100.0f);
606   Возвращает FMath::Clamp(NumThreads, GPSOPrecompileThreadPoolSizeMin, GPSOPrecompileThreadPoolSizeMax)
608 Возвращает 0
```

<a id="sym-1513649"></a>

## FPSOPrecacheThreadPool::UsePool

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 611 · function

```
bool FPSOPrecacheThreadPool::UsePool()
```

AST · строки 611–614

```
613 Возвращает GetDesiredPoolSize() > 0
```

<a id="sym-1513650"></a>

## PipelineStateCache::PreCompileComplete

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 623 · function

```
void PipelineStateCache::PreCompileComplete()
```

AST · строки 623–630

```
626 Если (!PipelineStateCache::IsPSOPrecachingEnabled())
628   Вызывает GPSOPrecacheThreadPool.ShutdownThreadPool()
```

<a id="sym-1513651"></a>

## FindComputePipelineState

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 632 · prototype

```
FComputePipelineState * FindComputePipelineState(const FComputePipelineStateInitializer & Initializer,bool bVerifyUse)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513734)

<a id="sym-1513652"></a>

## GetComputePipelineState

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 633 · prototype

```
FComputePipelineState * GetComputePipelineState(FRHIComputeCommandList & RHICmdList,const FComputePipelineStateInitializer & Initializer,bool bVerifyUse)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513735)

<a id="sym-1513653"></a>

## ExecuteSetComputePipelineState

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 634 · prototype

```
FRHIComputePipelineState * ExecuteSetComputePipelineState(FComputePipelineState * ComputePipelineState)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513874)

<a id="sym-1513654"></a>

## ExecuteSetGraphicsPipelineState

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 635 · prototype

```
FRHIGraphicsPipelineState * ExecuteSetGraphicsPipelineState(FGraphicsPipelineState * GraphicsPipelineState)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513901)

<a id="sym-1513655"></a>

## HandlePipelineCreationFailure

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 639 · function

```
void HandlePipelineCreationFailure(const FGraphicsPipelineStateInitializer & Init)
```

AST · строки 639–714

```
641 Объявляет — uint64 CombinedHash = 0;
642 Объявляет — FString ShaderHashList;
644 Объявляет — const auto AddShaderHash = [&CombinedHash, &ShaderHashList](const FRHIShader* Shader) { FShaderHash ShaderHash; if (Shader) { ShaderHash = Shader->GetHash(); ShaderHashList.Appendf(TEXT("%s: %s, "), GetShaderFrequencyString(Shader->GetFrequency(), false), *ShaderHash.ToString()); } CombinedHash += ShaderHash.Hash; };
660 Вызывает AddShaderHash(Init.BoundShaderState.GetVertexShader())
661 Вызывает AddShaderHash(Init.BoundShaderState.GetMeshShader())
662 Вызывает AddShaderHash(Init.BoundShaderState.GetAmplificationShader())
663 Вызывает AddShaderHash(Init.BoundShaderState.GetPixelShader())
664 Вызывает AddShaderHash(Init.BoundShaderState.GetGeometryShader())
666 Объявляет — FShaderHash PipelineHash;
667 Записывает в PipelineHash.Hash значение CombinedHash
669 Вызывает UE_LOGF(LogRHI, Error, "Failed to create graphics pipeline, hashes: %lsPipeline: %ls.", *ShaderHashList, *PipelineHash.ToString())
671 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
672   Если (Init.BoundShaderState.VertexShaderRHI)
674     Вызывает UE_LOGF(LogRHI, Error, "Vertex: %ls", Init.BoundShaderState.VertexShaderRHI->GetShaderName())
676   Если (Init.BoundShaderState.GetMeshShader())
678     Вызывает UE_LOGF(LogRHI, Error, "Mesh: %ls", Init.BoundShaderState.GetMeshShader()->GetShaderName())
680   Если (Init.BoundShaderState.GetAmplificationShader())
682     Вызывает UE_LOGF(LogRHI, Error, "Amplification: %ls", Init.BoundShaderState.GetAmplificationShader()->GetShaderName())
684   Если (Init.BoundShaderState.GetGeometryShader())
686     Вызывает UE_LOGF(LogRHI, Error, "Geometry: %ls", Init.BoundShaderState.GetGeometryShader()->GetShaderName())
688   Если (Init.BoundShaderState.PixelShaderRHI)
690     Вызывает UE_LOGF(LogRHI, Error, "Pixel: %ls", Init.BoundShaderState.PixelShaderRHI->GetShaderName())
693   Вызывает UE_LOGF(LogRHI, Error, "Render Targets: (%u)", Init.RenderTargetFormats.Num())
694   Цикл — for(int32 i = 0; i < Init.RenderTargetFormats.Num(); ++i)
697     Вызывает UE_LOGF(LogRHI, Error, "0x%x", (uint32)Init.RenderTargetFormats[i])
700   Вызывает UE_LOGF(LogRHI, Error, "Depth Stencil Format:")
701   Вызывает UE_LOGF(LogRHI, Error, "0x%x", Init.DepthStencilTargetFormat)
704 Если (Init.bFromPSOFileCache)
707   Вызывает FPipelineFileCacheManager::RegisterPSOCompileFailure(GetTypeHash(Init), Init)
709 Иначе
709   Если (!Init.bPSOPrecache)
712     Вызывает UE_LOGF(LogRHI, Fatal, "Shader compilation failures are Fatal.")
```

<a id="sym-1513656"></a>

## HandlePipelineCreationFailure::__anon100c04300102

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 645 · function

```
HandlePipelineCreationFailure::__anon100c04300102(const FRHIShader* Shader)
```

Лямбда AST · строки 645–653

```
644 Захват лямбды — [&CombinedHash, &ShaderHashList]
646 Объявляет — FShaderHash ShaderHash;
647 Если (Shader)
649   Записывает в ShaderHash значение Shader->GetHash()
650   Вызывает ShaderHashList.Appendf(TEXT("%s: %s, "), GetShaderFrequencyString(Shader->GetFrequency(), false), *ShaderHash.ToString())
652 Обновляет CombinedHash операцией += с ShaderHash.Hash
```

<a id="sym-1513657"></a>

## HandlePipelineCreationFailure

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 718 · function

```
void HandlePipelineCreationFailure(const FComputePipelineStateInitializer & Init)
```

AST · строки 718–732

```
721 Вызывает UE_LOGF(LogRHI, Error, "Failed to create compute pipeline with hash %ls.", *Init.ComputeShader->GetHash().ToString())
723 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
724   Вызывает UE_LOGF(LogRHI, Error, "Shader: %ls", Init.ComputeShader->GetShaderName())
727 Если (!Init.bPSOPrecache && !Init.bFromPSOFileCache)
730   Вызывает UE_LOGF(LogRHI, Fatal, "Shader compilation failures are Fatal.")
```

<a id="sym-1513658"></a>

## ResetPrecompileStats

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 747 · function

```
void ResetPrecompileStats()
```

AST · строки 747–762

```
749 Цикл — for (int i = 0; i < (int)EPSOPrecachePriority::Num; i++)
751   Записывает в TotalPrecompileCompleteTime[i] значение 0
752   Записывает в TotalPrecompileCompileTime[i] значение 0
753   Записывает в TotalPrecompileTimeToBegin[i] значение 0
755   Записывает в TotalNumPrecompileJobs[i] значение 0
756   Записывает в TotalNumPrecompileJobsCompleted[i] значение 0
758   Записывает в MaxPrecompileJobTime[i] значение 0
759   Записывает в MaxPrecompileTimeToCompile[i] значение 0
760   Записывает в MaxPrecompileTimeToBegin[i] значение 0
```

<a id="sym-1513659"></a>

## StatsEndPrecompile

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 764 · function

```
void StatsEndPrecompile(uint64 CreateTime,uint64 RescheduleTime,uint64 TaskBeginTime,uint64 EndTime,EPSOPrecachePriority PrecachePriority)
```

AST · строки 764–781

```
766 Объявляет — uint64 TaskIssueTime = FMath::Max(CreateTime, RescheduleTime);
767 Объявляет — uint64 TimeToComplete = EndTime - TaskIssueTime;
768 Объявляет — uint64 TimeToCompile = EndTime - TaskBeginTime;
769 Объявляет — uint64 TimeToBegin = TaskBeginTime - TaskIssueTime;
770 Вызывает check (TaskBeginTime > TaskIssueTime)
772 Обновляет TotalPrecompileCompleteTime[(int)PrecachePriority] операцией += с TimeToComplete
773 Обновляет TotalPrecompileCompileTime[(int)PrecachePriority] операцией += с TimeToCompile
774 Обновляет TotalPrecompileTimeToBegin[(int)PrecachePriority] операцией += с TimeToBegin
776 Записывает в MaxPrecompileJobTime[(int)PrecachePriority] значение FMath::Max((uint64)MaxPrecompileJobTime[(int)TaskPri].load(), (uint64)TimeToComplete)
777 Записывает в MaxPrecompileTimeToCompile[(int)PrecachePriority] значение FMath::Max((uint64)MaxPrecompileTimeToCompile[(int)TaskPri].load(), (uint64)TimeToCompile)
778 Записывает в MaxPrecompileTimeToBegin[(int)PrecachePriority] значение FMath::Max((uint64)MaxPrecompileTimeToBegin[(int)TaskPri].load(), (uint64)TimeToBegin)
780 Операция — TotalNumPrecompileJobsCompleted[(int)PrecachePriority]++
```

<a id="sym-1513660"></a>

## FPSOPrecacheAsyncTask::FPSOPrecacheAsyncTask

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 790 · function

```
FPSOPrecacheAsyncTask::FPSOPrecacheAsyncTask(TUniqueFunction<void (const FPSOPrecacheAsyncTask *)> InFunc)
```

AST · строки 790–797

```
790 Инициализирует — : AsyncTaskFunc(MoveTemp(InFunc))
792 Ветка препроцессора — #if PSO_TRACK_CACHE_STATS
793   Записывает в CreateTime значение FPlatformTime::Cycles64()
796 Вызывает Init(GetStatId())
```

<a id="sym-1513661"></a>

## FPSOPrecacheAsyncTask::TryAbandonTask

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 798 · function

```
bool FPSOPrecacheAsyncTask::TryAbandonTask()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 798–798

```
798 Возвращает false
```

<a id="sym-1513662"></a>

## FPSOPrecacheAsyncTask::Reschedule

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 800 · function

```
bool FPSOPrecacheAsyncTask::Reschedule(FQueuedThreadPool * InQueuedPool,EQueuedWorkPriority InQueuedWorkPriority)
```

AST · строки 800–811

```
802 Объявляет — uint64 RescheduleAttemptTime = FPlatformTime::Cycles64();
803 Объявляет — bool bSuccess = FAsyncTaskBase::Reschedule(InQueuedPool, InQueuedWorkPriority);
804 Ветка препроцессора — #if PSO_TRACK_CACHE_STATS
805   Если (bSuccess)
807     Записывает в RescheduleTime значение RescheduleAttemptTime
810 Возвращает bSuccess
```

<a id="sym-1513663"></a>

## FPSOPrecacheAsyncTask::DoTaskWork

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 813 · function

```
void FPSOPrecacheAsyncTask::DoTaskWork()
```

AST · строки 813–822

```
815 Ветка препроцессора — #if PSO_TRACK_CACHE_STATS
816   Записывает в TaskBeginTime значение FPlatformTime::Cycles64()
818 Вызывает AsyncTaskFunc(this)
819 Ветка препроцессора — #if PSO_TRACK_CACHE_STATS
820   Вызывает StatsEndPrecompile(CreateTime, RescheduleTime, TaskBeginTime, FPlatformTime::Cycles64(), GetPriority())
```

<a id="sym-1513664"></a>

## FPSOPrecacheAsyncTask::GetStatId

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 824 · function

```
TStatId FPSOPrecacheAsyncTask::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FPSOPrecacheAsyncTask, STATGROUP_ThreadPoolAsyncTasks. Сам вызов записан как отдельная инструкция.

AST · строки 824–827

```
826 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FPSOPrecacheAsyncTask, STATGROUP_ThreadPoolAsyncTasks)
```

<a id="sym-1513665"></a>

## FPipelineState::FPipelineState

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 843 · function

```
FPipelineState::FPipelineState()
```

AST · строки 843–847

```
844 Инициализирует — : Stats(nullptr)
846 Вызывает InitStats()
```

<a id="sym-1513666"></a>

## FPipelineState::~FPipelineState

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 849 · prototype

```
FPipelineState::~FPipelineState()
```

Явное объявление · строки 849–849

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1513667"></a>

## FPipelineState::IsCompute

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 851 · prototype

```
bool FPipelineState::IsCompute() const
```

Явное объявление · строки 851–851

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1513668"></a>

## FPipelineState::AddUse

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 853 · function

```
void FPipelineState::AddUse()
```

Передаёт управление FPipelineStateStats::UpdateStats с аргументами Stats. Сам вызов записан как отдельная инструкция.

AST · строки 853–856

```
855 Вызывает FPipelineStateStats::UpdateStats(Stats)
```

<a id="sym-1513669"></a>

## FPipelineState::InitStats

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 860 · function

```
void FPipelineState::InitStats()
```

AST · строки 860–865

```
862 Записывает в FirstUsedTime значение LastUsedTime = FPlatformTime::Seconds()
863 Записывает в FirstFrameUsed значение LastFrameUsed = 0
864 Записывает в Hits значение HitsAcrossFrames = 0
```

<a id="sym-1513670"></a>

## FPipelineState::AddHit

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 867 · function

```
void FPipelineState::AddHit()
```

AST · строки 867–877

```
869 Записывает в LastUsedTime значение FPlatformTime::Seconds()
870 Операция — Hits++
872 Если (LastFrameUsed != GFrameCounter)
874   Записывает в LastFrameUsed значение GFrameCounter
875   Операция — HitsAcrossFrames++
```

<a id="sym-1513671"></a>

## FPipelineState::InitStats

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 887 · function

```
void FPipelineState::InitStats()
```

AST · строки 887–887

```
887 Пустое тело функции.
```

<a id="sym-1513672"></a>

## FPipelineState::AddHit

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 888 · function

```
void FPipelineState::AddHit()
```

AST · строки 888–888

```
888 Пустое тело функции.
```

<a id="sym-1513673"></a>

## PipelineStateCache::GetCacheIndexForCurrentThread

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 899 · function

```
int32 PipelineStateCache::GetCacheIndexForCurrentThread()
```

AST · строки 899–902

```
901 Возвращает IsInParallelRHIThread() || !GEnablePSOAsyncCacheConsolidation
```

<a id="sym-1513674"></a>

## FPSOCSVStatTracker::GetPersistentStats

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 929 · function

```
FPersistentStats & FPSOCSVStatTracker::GetPersistentStats()
```

Границы Ctags · строки 929–933

```
931 Объявляет — static FPersistentStats PersistentStats;
932 Возвращает PersistentStats
```

<a id="sym-1513675"></a>

## FPSOCSVStatTracker::AreStatsEnabled

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 934 · function

```
bool FPSOCSVStatTracker::AreStatsEnabled()
```

AST · строки 934–937

```
936 Возвращает bEnableStatTracker && FCsvProfiler::Get()->IsCategoryEnabled(CSV_CATEGORY_INDEX(PSOPrecacheCompiling))
```

<a id="sym-1513676"></a>

## FPSOCSVStatTracker::~FPSOCSVStatTracker

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 955 · function

```
FPSOCSVStatTracker::~FPSOCSVStatTracker()
```

AST · строки 955–958

```
957 Вызывает check(!AreStatsEnabled() || bProcessedFinished || !bPrecache)
```

<a id="sym-1513677"></a>

## FPSOCSVStatTracker::SetState

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 960 · function

```
void FPSOCSVStatTracker::SetState(bool bInPrecache,bool bInCompute,EPSOPrecachePriority InPriority)
```

AST · строки 960–986

```
962 Если (!AreStatsEnabled())
964   Завершает вызов без значения
967 Записывает в bPrecache значение bInPrecache
968 Записывает в bCompute значение bInCompute
970 Если (bPrecache)
972   Объявляет — FPersistentStats& PersistentStats = GetPersistentStats();
973   Вызывает PersistentStats.PSOPrecompileQueueLength->Add(1)
975   Если (bCompute)
977     Вызывает PersistentStats.PSOComputePrecompilesInProgress->Add(1)
979   Иначе
981     Вызывает PersistentStats.PSOGraphicsPrecompilesInProgress->Add(1)
984   Вызывает SetQueuedPriority(InPriority)
```

<a id="sym-1513678"></a>

## FPSOCSVStatTracker::SetQueuedPriority

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 988 · function

```
void FPSOCSVStatTracker::SetQueuedPriority(EPSOPrecachePriority InNewPriority)
```

AST · строки 988–1005

```
990 Если (!AreStatsEnabled())
992   Завершает вызов без значения
995 Объявляет — EPSOPrecachePriority PriorValue = (EPSOPrecachePriority)PSOPrecachePriority.exchange((int)InNewPriority);
996 Если (bPrecache && PriorValue != InNewPriority)
999   Если (PriorValue != EPSOPrecachePriority::NotSet)
1001     Вызывает GetPriorityStat(PriorValue, EStatType::Queued)->Add(-1)
1003   Вызывает GetPriorityStat(InNewPriority, EStatType::Queued)->Add(1)
```

<a id="sym-1513679"></a>

## FPSOCSVStatTracker::SetInFlightPriority

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 1007 · function

```
void FPSOCSVStatTracker::SetInFlightPriority(EPSOPrecachePriority InFlightPriority)
```

AST · строки 1007–1021

```
1009 Если (!AreStatsEnabled())
1011   Завершает вызов без значения
1014 Вызывает check(bPrecache)
1018 Вызывает check(InFlightPriority != EPSOPrecachePriority::NotSet)
1019 Вызывает SetQueuedPriority(InFlightPriority)
1020 Вызывает GetPriorityStat(InFlightPriority, EStatType::InFlight)->Add(1)
```

<a id="sym-1513680"></a>

## FPSOCSVStatTracker::PrecacheFinished

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 1023 · function

```
void FPSOCSVStatTracker::PrecacheFinished()
```

AST с фрагментами · строки 1023–1054

```
1025 Если (!AreStatsEnabled())
1027   Завершает вызов без значения
1030 Вызывает check(bPrecache)
1032 Объявляет — FPersistentStats& PersistentStats = GetPersistentStats();
1034 Вызывает PersistentStats.TotalCompletedPSOPrecompiles->Add(1)
1035 Вызывает PersistentStats.PSOPrecompileQueueLength->Add(-1)
1037 Если (bCompute)
1039   Вызывает PersistentStats.PSOComputePrecompilesInProgress->Add(-1)
1041 Иначе
1043   Вызывает PersistentStats.PSOGraphicsPrecompilesInProgress->Add(-1)
1046 Объявляет — EPSOPrecachePriority CurrentPriority = (EPSOPrecachePriority)PSOPrecachePriority.load();
1047 Если (ensure(CurrentPriority != EPSOPrecachePriority::NotSet))
1049   Вызывает GetPriorityStat(CurrentPriority, EStatType::Queued)->Add(-1)
1050   Вызывает GetPriorityStat(CurrentPriority, EStatType::InFlight)->Add(-1)
1053 Записывает в bProcessedFinished значение true
```

<a id="sym-1513681"></a>

## FPSOCSVStatTracker::GetPriorityStat

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 1058 · function

```
TCsvPersistentCustomStat<int> * FPSOCSVStatTracker::GetPriorityStat(EPSOPrecachePriority InPriority,EStatType StatType) const
```

AST · строки 1058–1076

```
1060 Объявляет — FPersistentStats& PersistentStats = GetPersistentStats();
1062 Выбор ветви — switch (InPriority)
1064   Ветка EPSOPrecachePriority::Low
1065     Возвращает StatType == EStatType::InFlight ? PersistentStats.LowPriorityPrecacheInFlight : PersistentStats.LowPriorityPSOPrecompileQueueLength
1066   Ветка EPSOPrecachePriority::Medium
1067     Возвращает StatType == EStatType::InFlight ? PersistentStats.MediumPriorityPrecacheInFlight : PersistentStats.MediumPriorityPSOPrecompileQueueLength
1068   Ветка EPSOPrecachePriority::High
1069     Возвращает StatType == EStatType::InFlight ? PersistentStats.HighPriorityPrecacheInFlight : PersistentStats.HighPriorityPSOPrecompileQueueLength
1070   Ветка EPSOPrecachePriority::Highest
1071     Возвращает StatType == EStatType::InFlight ? PersistentStats.HighestPriorityPrecacheInFlight : PersistentStats.HighestPriorityPSOPrecompileQueueLength
1072   Ветка default
1073     Вызывает checkNoEntry()
1074     Возвращает nullptr
```

<a id="sym-1513682"></a>

## FPSOCSVStatTracker::FPSOCSVStatTracker

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 1090 · function

```
FPSOCSVStatTracker::FPSOCSVStatTracker()
```

AST · строки 1090–1090

```
1090 Пустое тело функции.
```

<a id="sym-1513683"></a>

## FPSOCSVStatTracker::SetState

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 1091 · function

```
void FPSOCSVStatTracker::SetState(bool bInPrecache,bool bInCompute,EPSOPrecachePriority InPriority)
```

AST · строки 1091–1091

```
1091 Пустое тело функции.
```

<a id="sym-1513684"></a>

## FPSOCSVStatTracker::SetQueuedPriority

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 1092 · function

```
void FPSOCSVStatTracker::SetQueuedPriority(EPSOPrecachePriority InPriority)
```

AST · строки 1092–1092

```
1092 Пустое тело функции.
```

<a id="sym-1513685"></a>

## FPSOCSVStatTracker::SetInFlightPriority

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 1093 · function

```
void FPSOCSVStatTracker::SetInFlightPriority(EPSOPrecachePriority InPriority)
```

AST · строки 1093–1093

```
1093 Пустое тело функции.
```

<a id="sym-1513686"></a>

## FPSOCSVStatTracker::PrecacheFinished

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 1094 · function

```
void FPSOCSVStatTracker::PrecacheFinished()
```

AST · строки 1094–1094

```
1094 Пустое тело функции.
```

<a id="sym-1513687"></a>

## FPipelineStateAsync::GetCompletionState

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 1115 · function

```
const TSharedPtr<FCompletionState> & FPipelineStateAsync::GetCompletionState() const
```

Границы Ctags · строки 1115–1118

```
1117 Возвращает CompletionStates[PipelineStateCache::GetCacheIndexForCurrentThread()]
```

<a id="sym-1513688"></a>

## FPipelineStateAsync::MakeCompletionState

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 1121 · function

```
const TSharedPtr<FCompletionState> & FPipelineStateAsync::MakeCompletionState()
```

Границы Ctags · строки 1121–1129

```
1123 Объявляет — const TSharedPtr<FCompletionState>& CompletionState = GetCompletionState();
1124 Если (!CompletionState)
1126   Записывает в CompletionStates[1] значение CompletionStates[0] = MakeShared<FCompletionState>()
1128 Возвращает CompletionState
```

<a id="sym-1513689"></a>

## FPipelineStateAsync::ClearCompletionState

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 1132 · function

```
void FPipelineStateAsync::ClearCompletionState()
```

AST · строки 1132–1146

```
1134 Объявляет — int32 CacheIndex = PipelineStateCache::GetCacheIndexForCurrentThread();
1135 Записывает в CompletionStates[CacheIndex] значение nullptr
1138 Если (!IsInParallelRHIThread())
1141   Если (!GEnablePSOAsyncCacheConsolidation)
1143     Записывает в CompletionStates[!CacheIndex] значение nullptr
```

<a id="sym-1513690"></a>

## FPipelineStateAsync::~FPipelineStateAsync

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 1152 · function

```
FPipelineStateAsync::~FPipelineStateAsync()
```

AST · строки 1152–1156

```
1154 Вызывает check(IsComplete())
1155 Вызывает verify(!WaitCompletion())
```

<a id="sym-1513691"></a>

## FPipelineStateAsync::GetCompletionEvent

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 1159 · function

```
FGraphEvent * FPipelineStateAsync::GetCompletionEvent() const
```

AST · строки 1159–1163

```
1161 Объявляет — const TSharedPtr<FCompletionState>& CompletionState = GetCompletionState();
1162 Возвращает CompletionState ? GetCompletionState()->CompletionEvent.GetReference() : nullptr
```

<a id="sym-1513692"></a>

## FPipelineStateAsync::SetCompletionEvent

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 1166 · function

```
void FPipelineStateAsync::SetCompletionEvent(FGraphEventRef InCompletionEvent)
```

AST · строки 1166–1169

```
1168 Записывает в MakeCompletionState()->CompletionEvent значение MoveTemp(InCompletionEvent)
```

<a id="sym-1513693"></a>

## FPipelineStateAsync::GetPrecompileTask

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 1172 · function

```
FPSOPrecacheAsyncTask * FPipelineStateAsync::GetPrecompileTask() const
```

AST · строки 1172–1176

```
1174 Объявляет — const TSharedPtr<FCompletionState>& CompletionState = GetCompletionState();
1175 Возвращает CompletionState ? CompletionState->PrecompileTask.Get() : nullptr
```

<a id="sym-1513694"></a>

## FPipelineStateAsync::SetPrecompileTask

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 1179 · function

```
void FPipelineStateAsync::SetPrecompileTask(TUniquePtr<FPSOPrecacheAsyncTask> InPrecompileTask)
```

AST · строки 1179–1182

```
1181 Записывает в MakeCompletionState()->PrecompileTask значение MoveTemp(InPrecompileTask)
```

<a id="sym-1513695"></a>

## FPipelineStateAsync::IsComplete

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 1185 · function

```
bool FPipelineStateAsync::IsComplete()
```

AST · строки 1185–1189

```
1187 Объявляет — const TSharedPtr<FCompletionState>& CompletionState = GetCompletionState();
1188 Возвращает CompletionState == nullptr || ((!CompletionState->CompletionEvent.IsValid() || CompletionState->CompletionEvent->IsComplete()) && (!CompletionState->PrecompileTask.IsValid() || CompletionState->PrecompileTask->IsDone()))
```

<a id="sym-1513696"></a>

## FPipelineStateAsync::WaitCompletion

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 1193 · function

```
bool FPipelineStateAsync::WaitCompletion()
```

AST · строки 1193–1217

```
1195 Объявляет — bool bNeedsToWait = false;
1197 Объявляет — FPSOPrecacheAsyncTask* PrecompileTask = GetPrecompileTask();
1198 Если (PrecompileTask)
1200   Записывает в bNeedsToWait значение bNeedsToWait || !PrecompileTask->IsDone()
1201   Вызывает PrecompileTask->EnsureCompletion()
1204 Объявляет — FGraphEvent* CompletionEvent = GetCompletionEvent();
1205 Если (CompletionEvent && !CompletionEvent->IsComplete())
1207   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FPipelineState_WaitCompletion)
1208   Ветка препроцессора — #if PSO_TRACK_CACHE_STATS
1209     Вызывает UE_LOGF(LogRHI, Log, "FTaskGraphInterface Waiting on FPipelineState completionEvent")
1211   Записывает в bNeedsToWait значение true
1212   Вызывает FTaskGraphInterface::Get().WaitUntilTaskCompletes(CompletionEvent)
1215 Вызывает ClearCompletionState()
1216 Возвращает bNeedsToWait
```

<a id="sym-1513697"></a>

## FPipelineStateSync::~FPipelineStateSync

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 1227 · function

```
FPipelineStateSync::~FPipelineStateSync()
```

AST · строки 1227–1232

```
1229 Вызывает check(IsComplete())
1230 Вызывает verify(!WaitCompletion())
1231 Вызывает check(!PrecompileTask.IsValid())
```

<a id="sym-1513698"></a>

## FPipelineStateSync::IsCompute

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 1234 · prototype

```
bool FPipelineStateSync::IsCompute() const
```

Явное объявление · строки 1234–1234

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1513699"></a>

## FPipelineStateSync::IsComplete

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 1239 · function

```
bool FPipelineStateSync::IsComplete()
```

AST · строки 1239–1242

```
1241 Возвращает (!CompletionEvent.IsValid() || CompletionEvent->IsComplete()) && (!PrecompileTask.IsValid() || PrecompileTask->IsDone())
```

<a id="sym-1513700"></a>

## FPipelineStateSync::WaitCompletion

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 1245 · function

```
bool FPipelineStateSync::WaitCompletion()
```

AST · строки 1245–1268

```
1247 Объявляет — bool bNeedsToWait = false;
1249 Если (PrecompileTask.IsValid())
1251   Записывает в bNeedsToWait значение bNeedsToWait || !PrecompileTask->IsDone()
1252   Вызывает PrecompileTask->EnsureCompletion()
1253   Записывает в PrecompileTask значение nullptr
1256 Если (CompletionEvent.IsValid() && !CompletionEvent->IsComplete())
1258   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FPipelineState_WaitCompletion)
1259   Ветка препроцессора — #if PSO_TRACK_CACHE_STATS
1260     Вызывает UE_LOGF(LogRHI, Log, "FTaskGraphInterface Waiting on FPipelineState completionEvent")
1262   Записывает в bNeedsToWait значение true
1263   Вызывает FTaskGraphInterface::Get().WaitUntilTaskCompletes( CompletionEvent )
1265 Записывает в CompletionEvent значение nullptr
1267 Возвращает bNeedsToWait
```

<a id="sym-1513701"></a>

## FComputePipelineState::FComputePipelineState

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 1276 · function

```
FComputePipelineState::FComputePipelineState(FRHIComputeShader * InComputeShader,bool bInRuntimePSO,bool bInFromInMemoryPSOCache)
```

AST · строки 1276–1292

```
1277 Инициализирует — : ComputeShader(InComputeShader)
1279 Вызывает ComputeShader->AddRef()
1280 Ветка препроцессора — #if STATS
1281   Записывает в bRuntimePSO значение bInRuntimePSO
1282   Записывает в bFromInMemoryPSOCache значение bInFromInMemoryPSOCache
1283   Если (bRuntimePSO)
1285     Вызывает INC_DWORD_STAT(STAT_ActiveRuntimeComputePSOs)
1286     Если (bFromInMemoryPSOCache)
1288       Вызывает INC_DWORD_STAT(STAT_RuntimeComputePSOsFromInMemoryPSOCache)
```

<a id="sym-1513702"></a>

## FComputePipelineState::~FComputePipelineState

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 1294 · function

```
FComputePipelineState::~FComputePipelineState()
```

AST · строки 1294–1307

```
1296 Вызывает ComputeShader->Release()
1297 Ветка препроцессора — #if STATS
1298   Если (bRuntimePSO)
1300     Вызывает DEC_DWORD_STAT(STAT_ActiveRuntimeComputePSOs)
1301     Если (bFromInMemoryPSOCache)
1303       Вызывает DEC_DWORD_STAT(STAT_RuntimeComputePSOsFromInMemoryPSOCache)
```

<a id="sym-1513703"></a>

## FComputePipelineState::IsCompute

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 1309 · function

```
bool FComputePipelineState::IsCompute() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1309–1312

```
1311 Возвращает true
```

<a id="sym-1513704"></a>

## FComputePipelineState::Verify_IncUse

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 1314 · function

```
void FComputePipelineState::Verify_IncUse()
```

AST · строки 1314–1320

```
1316 Ветка препроцессора — #if PIPELINESTATECACHE_VERIFYTHREADSAFE
1317   Объявляет — int32 Result = InUseCount.Increment();
1318   Вызывает check(Result >= 1)
```

<a id="sym-1513705"></a>

## FComputePipelineState::Verify_DecUse

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 1322 · function

```
void FComputePipelineState::Verify_DecUse()
```

AST · строки 1322–1328

```
1324 Ветка препроцессора — #if PIPELINESTATECACHE_VERIFYTHREADSAFE
1325   Объявляет — int32 Result = InUseCount.Decrement();
1326   Вызывает check(Result >= 0)
```

<a id="sym-1513706"></a>

## FComputePipelineState::Verify_NoUse

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 1330 · function

```
void FComputePipelineState::Verify_NoUse()
```

AST · строки 1330–1335

```
1332 Ветка препроцессора — #if PIPELINESTATECACHE_VERIFYTHREADSAFE
1333   Вызывает check(InUseCount.GetValue() == 0)
```

<a id="sym-1513707"></a>

## FWorkGraphPipelineState::FWorkGraphPipelineState

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 1352 · function

```
FWorkGraphPipelineState::FWorkGraphPipelineState(FRHIWorkGraphShader * InWorkGraphShader)
```

AST · строки 1352–1356

```
1353 Инициализирует — : WorkGraphShader(InWorkGraphShader)
1355 Вызывает WorkGraphShader->AddRef()
```

<a id="sym-1513708"></a>

## FWorkGraphPipelineState::~FWorkGraphPipelineState

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 1358 · function

```
FWorkGraphPipelineState::~FWorkGraphPipelineState()
```

Передаёт управление WorkGraphShader->Release без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1358–1361

```
1360 Вызывает WorkGraphShader->Release()
```

<a id="sym-1513709"></a>

## FWorkGraphPipelineState::IsCompute

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 1363 · function

```
bool FWorkGraphPipelineState::IsCompute() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1363–1366

```
1365 Возвращает true
```

<a id="sym-1513710"></a>

## FWorkGraphPipelineState::IsCompilationComplete

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 1368 · function

```
bool FWorkGraphPipelineState::IsCompilationComplete() const
```

AST · строки 1368–1372

```
1370 Объявляет — FGraphEvent* CompletionEvent = GetCompletionEvent();
1371 Возвращает !CompletionEvent || CompletionEvent->IsComplete()
```

<a id="sym-1513711"></a>

## FWorkGraphPipelineState::Verify_IncUse

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 1374 · function

```
void FWorkGraphPipelineState::Verify_IncUse()
```

AST · строки 1374–1380

```
1376 Ветка препроцессора — #if PIPELINESTATECACHE_VERIFYTHREADSAFE
1377   Объявляет — int32 Result = InUseCount.Increment();
1378   Вызывает check(Result >= 1)
```

<a id="sym-1513712"></a>

## FWorkGraphPipelineState::Verify_DecUse

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 1382 · function

```
void FWorkGraphPipelineState::Verify_DecUse()
```

AST · строки 1382–1388

```
1384 Ветка препроцессора — #if PIPELINESTATECACHE_VERIFYTHREADSAFE
1385   Объявляет — int32 Result = InUseCount.Decrement();
1386   Вызывает check(Result >= 0)
```

<a id="sym-1513713"></a>

## FWorkGraphPipelineState::Verify_NoUse

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 1390 · function

```
void FWorkGraphPipelineState::Verify_NoUse()
```

AST · строки 1390–1395

```
1392 Ветка препроцессора — #if PIPELINESTATECACHE_VERIFYTHREADSAFE
1393   Вызывает check(InUseCount.GetValue() == 0)
```

<a id="sym-1513714"></a>

## FGraphicsPipelineState::FGraphicsPipelineState

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 1409 · function

```
FGraphicsPipelineState::FGraphicsPipelineState(bool bInRuntimePSO,bool bInFromInMemoryPSOCache)
```

AST · строки 1409–1423

```
1411 Ветка препроцессора — #if STATS
1412   Записывает в bRuntimePSO значение bInRuntimePSO
1413   Записывает в bFromInMemoryPSOCache значение bInFromInMemoryPSOCache
1414   Если (bRuntimePSO)
1416     Вызывает INC_DWORD_STAT(STAT_ActiveRuntimeGraphicsPSOs)
1417     Если (bFromInMemoryPSOCache)
1419       Вызывает INC_DWORD_STAT(STAT_RuntimeGraphicsPSOsFromInMemoryPSOCache)
```

<a id="sym-1513715"></a>

## FGraphicsPipelineState::~FGraphicsPipelineState

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 1425 · function

```
FGraphicsPipelineState::~FGraphicsPipelineState()
```

AST · строки 1425–1437

```
1427 Ветка препроцессора — #if STATS
1428   Если (bRuntimePSO)
1430     Вызывает DEC_DWORD_STAT(STAT_ActiveRuntimeGraphicsPSOs)
1431     Если (bFromInMemoryPSOCache)
1433       Вызывает DEC_DWORD_STAT(STAT_RuntimeGraphicsPSOsFromInMemoryPSOCache)
```

<a id="sym-1513716"></a>

## FGraphicsPipelineState::IsCompute

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 1439 · function

```
bool FGraphicsPipelineState::IsCompute() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1439–1442

```
1441 Возвращает false
```

<a id="sym-1513717"></a>

## FGraphicsPipelineState::Verify_IncUse

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 1444 · function

```
void FGraphicsPipelineState::Verify_IncUse()
```

AST · строки 1444–1450

```
1446 Ветка препроцессора — #if PIPELINESTATECACHE_VERIFYTHREADSAFE
1447   Объявляет — int32 Result = InUseCount.Increment();
1448   Вызывает check(Result >= 1)
```

<a id="sym-1513718"></a>

## FGraphicsPipelineState::Verify_DecUse

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 1452 · function

```
void FGraphicsPipelineState::Verify_DecUse()
```

AST · строки 1452–1458

```
1454 Ветка препроцессора — #if PIPELINESTATECACHE_VERIFYTHREADSAFE
1455   Объявляет — int32 Result = InUseCount.Decrement();
1456   Вызывает check(Result >= 0)
```

<a id="sym-1513719"></a>

## FGraphicsPipelineState::Verify_NoUse

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 1460 · function

```
void FGraphicsPipelineState::Verify_NoUse()
```

AST · строки 1460–1465

```
1462 Ветка препроцессора — #if PIPELINESTATECACHE_VERIFYTHREADSAFE
1463   Вызывает check(InUseCount.GetValue() == 0)
```

<a id="sym-1513720"></a>

## GetRHIComputePipelineState

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 1478 · function

```
FRHIComputePipelineState * GetRHIComputePipelineState(FComputePipelineState * PipelineState)
```

AST · строки 1478–1482

```
1480 Вызывает ensure(PipelineState->RHIPipeline)
1481 Возвращает PipelineState->RHIPipeline
```

<a id="sym-1513721"></a>

## GetRHIWorkGraphPipelineState

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 1484 · function

```
FRHIWorkGraphPipelineState * GetRHIWorkGraphPipelineState(FWorkGraphPipelineState * PipelineState)
```

AST · строки 1484–1488

```
1486 Вызывает ensure(PipelineState->RHIPipeline)
1487 Возвращает PipelineState->RHIPipeline
```

<a id="sym-1513722"></a>

## FRayTracingPipelineState::FRayTracingPipelineState

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 1494 · function

```
FRayTracingPipelineState::FRayTracingPipelineState(const FRayTracingPipelineStateInitializer & Initializer)
```

AST · строки 1494–1519

```
1497 Объявляет — int32 Index = 0;
1498 Перебор — for (FRHIRayTracingShader* Shader : Initializer.GetHitGroupTable())
1500   Вызывает HitGroupShaderMap.Add(Shader->GetHash(), Index++)
1505 Объявляет — int32 Index = 0;
1506 Перебор — for (FRHIRayTracingShader* Shader : Initializer.GetCallableTable())
1508   Вызывает CallableShaderMap.Add(Shader->GetHash(), Index++)
1513 Объявляет — int32 Index = 0;
1514 Перебор — for (FRHIRayTracingShader* Shader : Initializer.GetMissTable())
1516   Вызывает MissShaderMap.Add(Shader->GetHash(), Index++)
```

<a id="sym-1513723"></a>

## FRayTracingPipelineState::IsCompute

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 1521 · function

```
bool FRayTracingPipelineState::IsCompute() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1521–1524

```
1523 Возвращает false
```

<a id="sym-1513724"></a>

## FRayTracingPipelineState::AddHit

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 1526 · function

```
void FRayTracingPipelineState::AddHit()
```

AST · строки 1526–1535

```
1528 Если (LastFrameHit != GFrameCounter)
1530   Записывает в LastFrameHit значение GFrameCounter
1531   Операция — HitsAcrossFrames++
1534 Вызывает FPipelineStateSync::AddHit()
```

<a id="sym-1513725"></a>

## FRayTracingPipelineState::operator <

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 1537 · function

```
bool FRayTracingPipelineState::operator <(const FRayTracingPipelineState & Other)
```

AST · строки 1537–1544

```
1539 Если (LastFrameHit != Other.LastFrameHit)
1541   Возвращает LastFrameHit < Other.LastFrameHit
1543 Возвращает HitsAcrossFrames < Other.HitsAcrossFrames
```

<a id="sym-1513726"></a>

## FRayTracingPipelineState::IsCompilationComplete

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 1546 · function

```
bool FRayTracingPipelineState::IsCompilationComplete() const
```

AST · строки 1546–1549

```
1548 Возвращает !CompletionEvent.IsValid() || CompletionEvent->IsComplete()
```

<a id="sym-1513727"></a>

## FRayTracingPipelineState::Verify_NoUse

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 1551 · function

```
void FRayTracingPipelineState::Verify_NoUse()
```

AST · строки 1551–1556

```
1553 Ветка препроцессора — #if PIPELINESTATECACHE_VERIFYTHREADSAFE
1554   Вызывает check(InUseCount.GetValue() == 0)
```

<a id="sym-1513728"></a>

## GetRHIRayTracingPipelineState

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 1574 · function

```
FRHIRayTracingPipelineState * GetRHIRayTracingPipelineState(FRayTracingPipelineState * PipelineState)
```

AST · строки 1574–1583

```
1576 Если (PipelineState)
1578   Вызывает ensure(PipelineState->RHIPipeline)
1579   Записывает в PipelineState->CompletionEvent значение nullptr
1580   Возвращает PipelineState->RHIPipeline
1582 Возвращает nullptr
```

<a id="sym-1513729"></a>

## GetRHIRayTracingPipelineStateMaxLocalBindingDataSize

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 1585 · function

```
uint32 GetRHIRayTracingPipelineStateMaxLocalBindingDataSize(FRayTracingPipelineState * PipelineState)
```

AST · строки 1585–1592

```
1587 Если (PipelineState)
1589   Возвращает PipelineState->MaxLocalBindingSize
1591 Возвращает 0
```

<a id="sym-1513730"></a>

## FindRayTracingHitGroupIndex

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 1594 · function

```
int32 FindRayTracingHitGroupIndex(FRayTracingPipelineState * Pipeline,FRHIRayTracingShader * HitGroupShader,bool bRequired)
```

AST · строки 1594–1605

```
1596 Ветка препроцессора — #if RHI_RAYTRACING
1597   Если (int32* FoundIndex = Pipeline->HitGroupShaderMap.Find(HitGroupShader->GetHash()))
1599     Возвращает *FoundIndex
1601   Вызывает checkf(!bRequired, TEXT("Required hit group shader was not found in the ray tracing pipeline."))
1604 Возвращает INDEX_NONE
```

<a id="sym-1513731"></a>

## FindRayTracingCallableShaderIndex

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 1607 · function

```
int32 FindRayTracingCallableShaderIndex(FRayTracingPipelineState * Pipeline,FRHIRayTracingShader * CallableShader,bool bRequired)
```

AST · строки 1607–1618

```
1609 Ветка препроцессора — #if RHI_RAYTRACING
1610   Если (int32* FoundIndex = Pipeline->CallableShaderMap.Find(CallableShader->GetHash()))
1612     Возвращает *FoundIndex
1614   Вызывает checkf(!bRequired, TEXT("Required callable shader was not found in the ray tracing pipeline."))
1617 Возвращает INDEX_NONE
```

<a id="sym-1513732"></a>

## FindRayTracingMissShaderIndex

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 1620 · function

```
int32 FindRayTracingMissShaderIndex(FRayTracingPipelineState * Pipeline,FRHIRayTracingShader * MissShader,bool bRequired)
```

AST · строки 1620–1631

```
1622 Ветка препроцессора — #if RHI_RAYTRACING
1623   Если (int32* FoundIndex = Pipeline->MissShaderMap.Find(MissShader->GetHash()))
1625     Возвращает *FoundIndex
1627   Вызывает checkf(!bRequired, TEXT("Required miss shader was not found in the ray tracing pipeline."))
1630 Возвращает INDEX_NONE
```

<a id="sym-1513733"></a>

## IsPrecachedPSO

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 1634 · function

```
bool IsPrecachedPSO(const TPipelineInitializer & Initializer)
```

AST · строки 1634–1637

```
1636 Возвращает Initializer.bFromPSOFileCache || Initializer.bPSOPrecache
```

<a id="sym-1513734"></a>

## FindComputePipelineState

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 1639 · function

```
FComputePipelineState * FindComputePipelineState(const FComputePipelineStateInitializer & Initializer,bool bVerifyUse)
```

Возвращает результат PipelineStateCache::FindComputePipelineState с аргументами Initializer, bVerifyUse. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1639–1642

```
1641 Возвращает PipelineStateCache::FindComputePipelineState(Initializer, bVerifyUse)
```

<a id="sym-1513735"></a>

## GetComputePipelineState

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 1644 · function

```
FComputePipelineState * GetComputePipelineState(FRHIComputeCommandList & RHICmdList,const FComputePipelineStateInitializer & Initializer,bool bVerifyUse)
```

AST · строки 1644–1652

```
1646 Объявляет — FComputePipelineState* PipelineState = PipelineStateCache::GetAndOrCreateComputePipelineState(RHICmdList, Initializer);
1647 Если (PipelineState && bVerifyUse)
1649   Вызывает PipelineState->Verify_IncUse()
1651 Возвращает PipelineState
```

<a id="sym-1513736"></a>

## SetComputePipelineState

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 1654 · function

```
void SetComputePipelineState(FRHIComputeCommandList & RHICmdList,const FComputePipelineStateInitializer & Initializer)
```

AST · строки 1654–1658

```
1656 Объявляет — FComputePipelineState* PipelineState = GetComputePipelineState(RHICmdList, Initializer);
1657 Вызывает RHICmdList.SetComputePipelineState(PipelineState, Initializer.ComputeShader)
```

<a id="sym-1513737"></a>

## FindGraphicsPipelineState

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 1660 · function

```
FGraphicsPipelineState * FindGraphicsPipelineState(const FGraphicsPipelineStateInitializer & Initializer,bool bVerifyUse)
```

Возвращает результат PipelineStateCache::FindGraphicsPipelineState с аргументами Initializer, bVerifyUse. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1660–1663

```
1662 Возвращает PipelineStateCache::FindGraphicsPipelineState(Initializer, bVerifyUse)
```

<a id="sym-1513738"></a>

## GetGraphicsPipelineState

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 1665 · function

```
FGraphicsPipelineState * GetGraphicsPipelineState(FRHICommandList & RHICmdList,const FGraphicsPipelineStateInitializer & Initializer,EApplyRendertargetOption ApplyFlags,bool bVerifyUse)
```

AST · строки 1665–1678

```
1667 Ветка препроцессора — #if PLATFORM_USE_FALLBACK_PSO
1668   Вызывает checkNoEntry()
1669   Возвращает nullptr
1670   Ветка препроцессора — #else
1671     Объявляет — FGraphicsPipelineState* PipelineState = PipelineStateCache::GetAndOrCreateGraphicsPipelineState(RHICmdList, Initializer, ApplyFlags);
1672     Если (PipelineState && bVerifyUse && !Initializer.bFromPSOFileCache)
1674       Вызывает PipelineState->Verify_IncUse()
1676     Возвращает PipelineState
```

<a id="sym-1513739"></a>

## GetGraphicsPipelineState

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 1680 · function

```
FGraphicsPipelineState * GetGraphicsPipelineState(FRHICommandList & RHICmdList,const FGraphicsPipelineStateInitializer & Initializer,bool bVerifyUse)
```

Возвращает результат GetGraphicsPipelineState с аргументами RHICmdList, Initializer, EApplyRendertargetOption::CheckApply, bVerifyUse. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1680–1683

```
1682 Возвращает GetGraphicsPipelineState(RHICmdList, Initializer, EApplyRendertargetOption::CheckApply, bVerifyUse)
```

<a id="sym-1513740"></a>

## SetGraphicsPipelineState

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 1685 · function

```
void SetGraphicsPipelineState(FRHICommandList & RHICmdList,const FGraphicsPipelineStateInitializer & Initializer,uint32 StencilRef,EApplyRendertargetOption ApplyFlags,bool bApplyAdditionalState)
```

AST · строки 1685–1697

```
1687 Ветка препроцессора — #if PLATFORM_USE_FALLBACK_PSO
1688   Вызывает RHICmdList.SetGraphicsPipelineState(Initializer, StencilRef, bApplyAdditionalState)
1689   Ветка препроцессора — #else
1690     Объявляет — FGraphicsPipelineState* PipelineState = GetGraphicsPipelineState(RHICmdList, Initializer, ApplyFlags, true /* bVerifyUse */);
1691     Если (PipelineState && !Initializer.bFromPSOFileCache)
1693       Вызывает check(IsInRenderingThread() || IsInParallelRenderingThread())
1694       Вызывает RHICmdList.SetGraphicsPipelineState(PipelineState, Initializer.BoundShaderState, StencilRef, bApplyAdditionalState)
```

<a id="sym-1513741"></a>

## SetGraphicsPipelineStateCheckApply

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 1699 · function

```
void SetGraphicsPipelineStateCheckApply(FRHICommandList & RHICmdList,const FGraphicsPipelineStateInitializer & Initializer,uint32 StencilRef,bool bApplyAdditionalState)
```

AST · строки 1699–1711

```
1701 Ветка препроцессора — #if PLATFORM_USE_FALLBACK_PSO
1702   Вызывает RHICmdList.SetGraphicsPipelineState(Initializer, StencilRef, bApplyAdditionalState)
1703   Ветка препроцессора — #else
1704     Объявляет — FGraphicsPipelineState* PipelineState = GetGraphicsPipelineState(RHICmdList, Initializer, true /* bVerifyUse */);
1705     Если (PipelineState && !Initializer.bFromPSOFileCache)
1707       Вызывает check(IsInRenderingThread() || IsInParallelRenderingThread())
1708       Вызывает RHICmdList.SetGraphicsPipelineState(PipelineState, Initializer.BoundShaderState, StencilRef, bApplyAdditionalState)
```

<a id="sym-1513742"></a>

## TSharedPipelineStateCache::GetLocalCache

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 1723 · function

```
TMap<TMyKey,TMyValue> & TSharedPipelineStateCache::GetLocalCache()
```

Границы Ctags · строки 1723–1755

```
1726 Объявляет — TOptional<FPipelineStateCacheType>* PipelineStateCaches = static_cast<TOptional<FPipelineStateCacheType>*>(FPlatformTLS::GetTlsValue(TLSSlot));
1727 Если (!PipelineStateCaches)
1729   Записывает в PipelineStateCaches значение new TOptional<FPipelineStateCacheType>[2]
1730   Вызывает FPlatformTLS::SetTlsValue(TLSSlot, PipelineStateCaches)
1734 Объявляет — int32 CacheIndex = PipelineStateCache::GetCacheIndexForCurrentThread();
1735 Объявляет — TOptional<FPipelineStateCacheType>& PipelineStateCache = PipelineStateCaches[CacheIndex];
1736 Если (!PipelineStateCache)
1739   Вызывает PipelineStateCache.Emplace()
1741   Объявляет — FScopeLock S(&AllThreadsLock);
1742   Вызывает AllThreadsPipelineStateCache.Add(&PipelineStateCache.GetValue())
1743   Если (CacheIndex == PipelineStateCache::RHIThreadIndex)
1745     Вызывает RHIThreadsPipelineStateCache.Add(&PipelineStateCache.GetValue())
1747   Иначе
1749     Вызывает RenderThreadsPipelineStateCache.Add(&PipelineStateCache.GetValue())
1754 Возвращает PipelineStateCache.GetValue()
```

<a id="sym-1513743"></a>

## TSharedPipelineStateCache::FScopeVerifyIncrement::FScopeVerifyIncrement

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 1761 · function

```
TSharedPipelineStateCache::FScopeVerifyIncrement::FScopeVerifyIncrement(volatile int32 (& InVerifyMutex)[2])
```

AST · строки 1761–1768

```
1761 Инициализирует — : VerifyMutex(InVerifyMutex[PipelineStateCache::GetCacheIndexForCurrentThread()])
1763 Объявляет — int32 Result = FPlatformAtomics::InterlockedIncrement(&VerifyMutex);
1764 Если (Result <= 0)
1766   Вызывает UE_LOGF(LogRHI, Fatal, "Find was hit while Consolidate was running")
```

<a id="sym-1513744"></a>

## TSharedPipelineStateCache::FScopeVerifyIncrement::~FScopeVerifyIncrement

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 1770 · function

```
TSharedPipelineStateCache::FScopeVerifyIncrement::~FScopeVerifyIncrement()
```

AST · строки 1770–1777

```
1772 Объявляет — int32 Result = FPlatformAtomics::InterlockedDecrement(&VerifyMutex);
1773 Если (Result < 0)
1775   Вызывает UE_LOGF(LogRHI, Fatal, "Find was hit while Consolidate was running")
```

<a id="sym-1513745"></a>

## TSharedPipelineStateCache::FScopeVerifyDecrement::FScopeVerifyDecrement

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 1783 · function

```
TSharedPipelineStateCache::FScopeVerifyDecrement::FScopeVerifyDecrement(volatile int32 (& InVerifyMutex)[2])
```

AST · строки 1783–1790

```
1783 Инициализирует — : VerifyMutex(InVerifyMutex[PipelineStateCache::GetCacheIndexForCurrentThread()])
1785 Объявляет — int32 Result = FPlatformAtomics::InterlockedDecrement(&VerifyMutex);
1786 Если (Result >= 0)
1788   Вызывает UE_LOGF(LogRHI, Fatal, "Consolidate was hit while Get/SetPSO was running")
```

<a id="sym-1513746"></a>

## TSharedPipelineStateCache::FScopeVerifyDecrement::~FScopeVerifyDecrement

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 1792 · function

```
TSharedPipelineStateCache::FScopeVerifyDecrement::~FScopeVerifyDecrement()
```

AST · строки 1792–1799

```
1794 Объявляет — int32 Result = FPlatformAtomics::InterlockedIncrement(&VerifyMutex);
1795 Если (Result != 0)
1797   Вызывает UE_LOGF(LogRHI, Fatal, "Consolidate was hit while Get/SetPSO was running")
```

<a id="sym-1513747"></a>

## TSharedPipelineStateCache::TSharedPipelineStateCache

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 1806 · prototype

```
TSharedPipelineStateCache::TSharedPipelineStateCache()
```

Явное объявление · строки 1806–1806

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1513748"></a>

## TSharedPipelineStateCache::Find

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 1808 · function

```
bool TSharedPipelineStateCache::Find(const TMyKey & InKey,TMyValue & OutResult)
```

AST · строки 1808–1858

```
1810 Ветка препроцессора — #if PIPELINESTATECACHE_VERIFYTHREADSAFE
1811   Объявляет — FScopeVerifyIncrement S(VerifyMutex);
1814 Объявляет — FRWScopeLock InterruptGuard(InterruptLock, SLT_ReadOnly);
1817 Объявляет — FPipelineStateCacheType* LocalCurrentMap = CurrentMap;
1818 Объявляет — FPipelineStateCacheType* LocalBackfillMap = BackfillMap;
1819 Если (!IsInParallelRHIThread() && !IsInRHIThread())
1821   Если (GEnablePSOAsyncCacheConsolidation)
1823     Записывает в LocalCurrentMap значение CurrentMap_RenderThread
1824     Записывает в LocalBackfillMap значение BackfillMap_RenderThread
1829 Объявляет — TMyValue* Result = LocalCurrentMap->Find(InKey);
1831 Если (Result)
1833   Записывает в OutResult значение *Result
1834   Возвращает true
1838 Объявляет — TMap<TMyKey, TMyValue>& LocalCache = GetLocalCache();
1840 Записывает в Result значение LocalCache.Find(InKey)
1841 Если (Result)
1843   Записывает в OutResult значение *Result
1844   Возвращает true
1847 Записывает в Result значение LocalBackfillMap->Find(InKey)
1849 Если (Result)
1851   Вызывает LocalCache.Add(InKey, *Result)
1852   Записывает в OutResult значение *Result
1853   Возвращает true
1857 Возвращает false
```

<a id="sym-1513749"></a>

## TSharedPipelineStateCache::Add

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 1860 · function

```
bool TSharedPipelineStateCache::Add(const TMyKey & InKey,const TMyValue & InValue)
```

AST · строки 1860–1875

```
1862 Ветка препроцессора — #if PIPELINESTATECACHE_VERIFYTHREADSAFE
1863   Объявляет — FScopeVerifyIncrement S(VerifyMutex);
1866 Объявляет — FRWScopeLock InterruptGuard(InterruptLock, SLT_ReadOnly);
1869 Объявляет — TMap<TMyKey, TMyValue>& LocalCache = GetLocalCache();
1871 Вызывает check(LocalCache.Contains(InKey) == false)
1872 Вызывает LocalCache.Add(InKey, InValue)
1873 Вызывает checkfSlow(LocalCache.Contains(InKey), TEXT("PSO not found immediately after adding.  Likely cause is an uninitialized field in a constructor or copy constructor"))
1874 Возвращает true
```

<a id="sym-1513750"></a>

## TSharedPipelineStateCache::GetResources

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 1877 · function

```
void TSharedPipelineStateCache::GetResources(TArray<TRefCountPtr<FRHIResource>> & OutResources,bool bConsolidateWithInterrupt,UE::FTimeout ConsolidationTimeout)
```

AST · строки 1877–1898

```
1879 Объявляет — FRWScopeLock InterruptGuard(InterruptLock, SLT_Write);
1883 Если (bConsolidateWithInterrupt && WaitAndFinishAsyncCacheConsolidation(ConsolidationTimeout))
1885   Записывает в bIsInterrupt значение true
1888   Вызывает FlushResources(false)
1889   Вызывает WaitAndFinishAsyncCacheConsolidation(ConsolidationTimeout)
1891   Записывает в bIsInterrupt значение false
1894 Перебор — for (auto&& [Desc, State] : *CurrentMap)
1896   Вызывает OutResources.Add(TRefCountPtr<FRHIResource>(State->RHIPipeline))
```

<a id="sym-1513751"></a>

## TSharedPipelineStateCache::FlushResources

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 1901 · function

```
void TSharedPipelineStateCache::FlushResources(bool bInDiscardAndSwap)
```

AST с фрагментами · строки 1901–1970

```
1903 Вызывает SCOPED_NAMED_EVENT(ConsolidateThreadedCaches, FColor::Turquoise)
1905 Если (!bIsInterrupt)
1907   Вызывает InterruptLock.ReadLock()
1910 Операция — ON_SCOPE_EXIT { if (!bIsInterrupt) { InterruptLock.ReadUnlock(); } }
1918 Обновляет bPendingDiscardAndSwap операцией |= с bInDiscardAndSwap
1920 Ветка препроцессора — #if PIPELINESTATECACHE_VERIFYTHREADSAFE
1921   Объявляет — FScopeVerifyDecrement S(VerifyMutex);
1925 Если (RHICompletionEvent)
1927   Если (!RHICompletionEvent->IsComplete())
1929     Завершает вызов без значения
1931   Записывает в RHICompletionEvent значение nullptr
1934   Вызывает FinishAsyncCacheConsolidation()
1937 Записывает в bDiscardAndSwap значение bPendingDiscardAndSwap
1938 Записывает в bPendingDiscardAndSwap значение false
1940 Если (GEnablePSOAsyncCacheConsolidation)
1943   Если (CurrentMap_RenderThread->IsEmpty() && BackfillMap_RenderThread->IsEmpty())
1946     Вызывает OnAsyncConsolidationEnabled()
1950   Вызывает StartAsyncCacheConsolidation()
1952 Иначе
1955   Если (!CurrentMap_RenderThread->IsEmpty() || !BackfillMap_RenderThread->IsEmpty())
1957     Вызывает OnAsyncConsolidationDisabled()
1961   Вызывает ConsolidateThreadedCaches()
1962   Вызывает ProcessDelayedCleanup()
1963   Записывает в ReleasedEntries значение 0
1964   Если (bDiscardAndSwap)
1966     Записывает в ReleasedEntries значение DiscardAndSwap(CurrentMap, BackfillMap)
1967     Записывает в bDiscardAndSwap значение false
```

<a id="sym-1513752"></a>

## TSharedPipelineStateCache::Shutdown

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 1972 · function

```
void TSharedPipelineStateCache::Shutdown()
```

AST · строки 1972–2002

```
1974 Ветка препроцессора — #if PIPELINESTATECACHE_VERIFYTHREADSAFE
1975   Объявляет — FScopeVerifyDecrement S(VerifyMutex);
1978 Если (RHICompletionEvent)
1980   Вызывает RHICompletionEvent->Wait()
1981   Записывает в RHICompletionEvent значение nullptr
1984   Вызывает FinishAsyncCacheConsolidation()
1988 Если (!CurrentMap_RenderThread->IsEmpty() || !BackfillMap_RenderThread->IsEmpty())
1990   Вызывает OnAsyncConsolidationDisabled()
1994 Вызывает ConsolidateThreadedCaches()
1995 Вызывает ProcessDelayedCleanup()
1998 Записывает в ReleasedEntries значение DiscardAndSwap(CurrentMap, BackfillMap)
1999 Обновляет ReleasedEntries операцией += с DiscardAndSwap(CurrentMap, BackfillMap)
2001 Записывает в bDiscardAndSwap значение false
```

<a id="sym-1513753"></a>

## TSharedPipelineStateCache::WaitTasksComplete

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 2004 · function

```
void TSharedPipelineStateCache::WaitTasksComplete()
```

AST · строки 2004–2018

```
2006 Объявляет — FScopeLock S(&AllThreadsLock);
2008 Перебор — for (FPipelineStateCacheType* PipelineStateCache : AllThreadsPipelineStateCache)
2010   Вызывает WaitTasksComplete(PipelineStateCache)
2013 Вызывает WaitTasksComplete(BackfillMap)
2014 Вызывает WaitTasksComplete(CurrentMap)
2016 Вызывает WaitTasksComplete(BackfillMap_RenderThread)
2017 Вызывает WaitTasksComplete(CurrentMap_RenderThread)
```

<a id="sym-1513754"></a>

## TSharedPipelineStateCache::NumReleasedEntries

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 2020 · function

```
int32 TSharedPipelineStateCache::NumReleasedEntries() const
```

AST · строки 2020–2023

```
2022 Возвращает ReleasedEntries
```

<a id="sym-1513755"></a>

## TSharedPipelineStateCache::WaitAndFinishAsyncCacheConsolidation

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 2026 · function

```
bool TSharedPipelineStateCache::WaitAndFinishAsyncCacheConsolidation(UE::FTimeout Timeout)
```

AST · строки 2026–2041

```
2028 Если (!RHICompletionEvent)
2030   Возвращает true
2033 Если (!RHICompletionEvent->FTaskBase::Wait(Timeout))
2035   Возвращает false
2038 Записывает в RHICompletionEvent значение nullptr
2039 Вызывает FinishAsyncCacheConsolidation()
2040 Возвращает true
```

<a id="sym-1513756"></a>

## TSharedPipelineStateCache::WaitTasksComplete

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 2043 · function

```
void TSharedPipelineStateCache::WaitTasksComplete(FPipelineStateCacheType * PipelineStateCache)
```

AST · строки 2043–2054

```
2045 Объявляет — FScopeLock S(&AllThreadsLock);
2046 Цикл — for (auto PipelineStateCacheIterator = PipelineStateCache->CreateIterator(); PipelineStateCacheIterator; ++PipelineStateCacheIterator)
2048   Объявляет — auto PipelineState = PipelineStateCacheIterator->Value;
2049   Если (PipelineState != nullptr)
2051     Вызывает PipelineState->WaitCompletion()
```

<a id="sym-1513757"></a>

## TSharedPipelineStateCache::OnAsyncConsolidationEnabled

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 2056 · function

```
void TSharedPipelineStateCache::OnAsyncConsolidationEnabled()
```

AST · строки 2056–2060

```
2058 Записывает в *CurrentMap_RenderThread значение *CurrentMap
2059 Записывает в *BackfillMap_RenderThread значение *BackfillMap
```

<a id="sym-1513758"></a>

## TSharedPipelineStateCache::OnAsyncConsolidationDisabled

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 2062 · function

```
void TSharedPipelineStateCache::OnAsyncConsolidationDisabled()
```

AST · строки 2062–2073

```
2065 Вызывает Swap(CurrentMap, CurrentMap_RenderThread)
2066 Вызывает Swap(BackfillMap, BackfillMap_RenderThread)
2067 Вызывает CurrentMap_RenderThread->Reset()
2068 Вызывает BackfillMap_RenderThread->Reset()
2072 Вызывает NewRenderThreadPipelineStates.Reset()
```

<a id="sym-1513759"></a>

## TSharedPipelineStateCache::ConsolidateThreadedCaches

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 2075 · function

```
void TSharedPipelineStateCache::ConsolidateThreadedCaches()
```

AST · строки 2075–2127

```
2077 Вызывает SCOPE_TIME_GUARD_MS(TEXT("ConsolidatePipelineCache"), 0.1)
2078 Вызывает check(IsInRenderingThread())
2083 Перебор — for (FPipelineStateCacheType* PipelineStateCache : AllThreadsPipelineStateCache)
2085   Цикл — for (auto PipelineStateCacheIterator = PipelineStateCache->CreateIterator(); PipelineStateCacheIterator; ++PipelineStateCacheIterator)
2087     Объявляет — const TMyKey& ThreadKey = PipelineStateCacheIterator->Key;
2088     Объявляет — const TMyValue& ThreadValue = PipelineStateCacheIterator->Value;
2091     Объявляет — TMyValue* CurrentValue = CurrentMap->Find(ThreadKey);
2092     Если (CurrentValue)
2094       Вызывает check(!BackfillMap->Contains(ThreadKey))
2097       Если (*CurrentValue != ThreadValue)
2100         Операция — ++DuplicateStateGenerated
2101         Вызывает DeleteArray.Add(ThreadValue)
2104     Иначе
2106       Вызывает check(!BackfillMap->Contains(ThreadKey) || *BackfillMap->Find(ThreadKey) == ThreadValue)
2108       Вызывает BackfillMap->Remove(ThreadKey)
2109       Вызывает CurrentMap->Add(ThreadKey, ThreadValue)
2110       Вызывает Uncompleted.Add(TTuple<TMyKey, TMyValue>(ThreadKey, ThreadValue))
2112     Вызывает PipelineStateCacheIterator.RemoveCurrent()
2118 Цикл — for (int32 i = Uncompleted.Num() - 1; i >= 0; i--)
2120   Вызывает checkSlow(CurrentMap->Find(Uncompleted[i].Key))
2121   Если (Uncompleted[i].Value->IsComplete())
2123     Вызывает Uncompleted[i].Value->WaitCompletion()
2124     Вызывает Uncompleted.RemoveAtSwap(i, EAllowShrinking::No)
```

<a id="sym-1513760"></a>

## TSharedPipelineStateCache::StartAsyncCacheConsolidation

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 2129 · function

```
void TSharedPipelineStateCache::StartAsyncCacheConsolidation()
```

AST · строки 2129–2162

```
2131 Вызывает SCOPED_NAMED_EVENT(StartAsyncCacheConsolidation, FColor::Magenta)
2134 Записывает в RHICompletionEvent значение FGraphEvent::CreateGraphEvent()
2135 Вызывает RHICompletionEvent->SetDebugName(TEXT("AsyncCacheConsolidation"))
2137 Объявляет — FGraphEventArray Prerequisites;
2138 Если (!bIsInterrupt)
2141   Вызывает GRHICommandList.AddNextDispatchPrerequisite(RHICompletionEvent)
2142   Вызывает Prerequisites.Add(GRHICommandList.GetCompletionEvent())
2146 Вызывает ConsolidatePipelineStates(NewRenderThreadPipelineStates, RenderThreadsPipelineStateCache)
2149 Вызывает ConsolidateThreadCache(*CurrentMap_RenderThread, *BackfillMap_RenderThread, NewRenderThreadPipelineStates, true)
2152 Вызывает FFunctionGraphTask::CreateAndDispatchWhenReady( [this]() { FTaskTagScope TaskTagScope(ETaskTag::EParallelRhiThread); RHIAsyncCacheConsolidation(); }, TStatId(), &Prerequisites, ENamedThreads::AnyHiPriThreadHiPriTask)
```

<a id="sym-1513761"></a>

## TSharedPipelineStateCache::StartAsyncCacheConsolidation::__anon100c04300202

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 2154 · function

```
TSharedPipelineStateCache::StartAsyncCacheConsolidation::__anon100c04300202()
```

Лямбда AST · строки 2154–2158

```
2153 Захват лямбды — [this]
2155 Объявляет — FTaskTagScope TaskTagScope(ETaskTag::EParallelRhiThread);
2157 Вызывает RHIAsyncCacheConsolidation()
```

<a id="sym-1513762"></a>

## TSharedPipelineStateCache::RHIAsyncCacheConsolidation

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 2164 · function

```
void TSharedPipelineStateCache::RHIAsyncCacheConsolidation()
```

AST · строки 2164–2198

```
2166 Вызывает SCOPED_NAMED_EVENT(RHIAsyncCacheConsolidation, FColor::Purple)
2168 Ветка препроцессора — #if PIPELINESTATECACHE_VERIFYTHREADSAFE
2169   Объявляет — FScopeVerifyDecrement S(VerifyMutex);
2173 Вызывает ConsolidateThreadCache(*CurrentMap, *BackfillMap, NewRenderThreadPipelineStates, false)
2176 Вызывает NewRenderThreadPipelineStates.Reset()
2179 Вызывает ConsolidatePipelineStates(NewRHIThreadPipelineStates, RHIThreadsPipelineStateCache)
2182 Вызывает ConsolidateThreadCache(*CurrentMap, *BackfillMap, NewRHIThreadPipelineStates, true)
2185 Вызывает ManageIncompleteTasks()
2187 Если (bDiscardAndSwap)
2190   Вызывает BackfillMap->Reset()
2192   Вызывает DiscardAndSwap(CurrentMap, BackfillMap)
2197 Вызывает RHICompletionEvent->DispatchSubsequents()
```

<a id="sym-1513763"></a>

## TSharedPipelineStateCache::FinishAsyncCacheConsolidation

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 2200 · function

```
void TSharedPipelineStateCache::FinishAsyncCacheConsolidation()
```

AST · строки 2200–2229

```
2202 Вызывает SCOPED_NAMED_EVENT(FinishAsyncCacheConsolidation, FColor::Orange)
2205 Вызывает ConsolidateThreadCache(*CurrentMap_RenderThread, *BackfillMap_RenderThread, NewRHIThreadPipelineStates, false)
2208 Вызывает NewRHIThreadPipelineStates.Reset()
2211 Вызывает ConsolidatePipelineStates(NewRenderThreadPipelineStates, RenderThreadsPipelineStateCache)
2214 Вызывает ConsolidateThreadCache(*CurrentMap_RenderThread, *BackfillMap_RenderThread, NewRenderThreadPipelineStates, true)
2217 Вызывает ManageCompleteTasks()
2220 Вызывает ProcessDelayedCleanup()
2222 Записывает в ReleasedEntries значение 0
2223 Если (bDiscardAndSwap)
2225   Записывает в ReleasedEntries значение DiscardAndSwap(CurrentMap_RenderThread, BackfillMap_RenderThread)
2227   Записывает в bDiscardAndSwap значение false
```

<a id="sym-1513764"></a>

## TSharedPipelineStateCache::ConsolidatePipelineStates

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 2231 · function

```
void TSharedPipelineStateCache::ConsolidatePipelineStates(FPipelineStateCacheType & PipelineStates,TArray<FPipelineStateCacheType * > & ThreadsPipelineStateCache)
```

AST · строки 2231–2267

```
2233 Вызывает SCOPE_TIME_GUARD_MS(TEXT("ConsolidatePipelineStateCache"), 0.1)
2238 Перебор — for (FPipelineStateCacheType* PipelineStateCache : ThreadsPipelineStateCache)
2240   Цикл — for (auto PipelineStateCacheIterator = PipelineStateCache->CreateIterator(); PipelineStateCacheIterator; ++PipelineStateCacheIterator)
2242     Объявляет — const TMyKey& ThreadKey = PipelineStateCacheIterator->Key;
2243     Объявляет — const TMyValue& ThreadValue = PipelineStateCacheIterator->Value;
2246     Объявляет — TMyValue* CurrentValue = PipelineStates.Find(ThreadKey);
2247     Если (CurrentValue)
2251       Если (*CurrentValue != ThreadValue)
2254         Операция — ++DuplicateStateGenerated
2255         Вызывает DeleteArray.Add(ThreadValue)
2258     Иначе
2260       Вызывает PipelineStates.Add(ThreadKey, ThreadValue)
2263     Вызывает PipelineStateCacheIterator.RemoveCurrent()
```

<a id="sym-1513765"></a>

## TSharedPipelineStateCache::ConsolidateThreadCache

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 2269 · function

```
void TSharedPipelineStateCache::ConsolidateThreadCache(FPipelineStateCacheType & CurrentPipelineStateMap,FPipelineStateCacheType & BackfillPipelineStateMap,FPipelineStateCacheType & NewPipelineStates,bool bCacheNewTasks)
```

AST · строки 2269–2311

```
2271 Вызывает SCOPE_TIME_GUARD_MS(TEXT("ConsolidateThreadCache"), 0.1)
2277 Цикл — for (auto PipelineStateCacheIterator = NewPipelineStates.CreateIterator(); PipelineStateCacheIterator; ++PipelineStateCacheIterator)
2279   Объявляет — const TMyKey& ThreadKey = PipelineStateCacheIterator->Key;
2280   Объявляет — const TMyValue& ThreadValue = PipelineStateCacheIterator->Value;
2283   Объявляет — TMyValue* CurrentValue = CurrentPipelineStateMap.Find(ThreadKey);
2284   Если (CurrentValue)
2286     Вызывает check(!BackfillPipelineStateMap.Contains(ThreadKey))
2289     Если (*CurrentValue != ThreadValue)
2292       Операция — ++DuplicateStateGenerated
2293       Вызывает DeleteArray.Add(ThreadValue)
2294       Вызывает PipelineStateCacheIterator.RemoveCurrent()
2297   Иначе
2299     Вызывает check(!BackfillPipelineStateMap.Contains(ThreadKey) || *BackfillPipelineStateMap.Find(ThreadKey) == ThreadValue)
2301     Вызывает CurrentPipelineStateMap.Add(ThreadKey, ThreadValue)
2302     Объявляет — int32 Removed = BackfillPipelineStateMap.Remove(ThreadKey);
2303     Если (Removed == 0 && bCacheNewTasks)
2305       Вызывает Uncompleted.Add(*PipelineStateCacheIterator)
```

<a id="sym-1513766"></a>

## TSharedPipelineStateCache::ManageIncompleteTasks

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 2313 · function

```
void TSharedPipelineStateCache::ManageIncompleteTasks()
```

AST · строки 2313–2326

```
2316 Цикл — for (int32 i = Uncompleted.Num() - 1; i >= 0; i--)
2318   Вызывает checkSlow(CurrentMap->Find(Uncompleted[i].Key))
2319   Если (Uncompleted[i].Value->IsComplete())
2321     Вызывает Uncompleted[i].Value->WaitCompletion()
2322     Вызывает Completed.Add(Uncompleted[i])
2323     Вызывает Uncompleted.RemoveAtSwap(i, EAllowShrinking::No)
```

<a id="sym-1513767"></a>

## TSharedPipelineStateCache::ManageCompleteTasks

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 2328 · function

```
void TSharedPipelineStateCache::ManageCompleteTasks()
```

AST · строки 2328–2338

```
2331 Цикл — for (int32 i = Completed.Num() - 1; i >= 0; i--)
2333   Вызывает checkSlow(CurrentMap_RenderThread->Find(Completed[i].Key))
2334   Вызывает checkSlow(Completed[i].Value->IsComplete())
2335   Вызывает Completed[i].Value->WaitCompletion()
2337 Вызывает Completed.Reset()
```

<a id="sym-1513768"></a>

## TSharedPipelineStateCache::ExecuteImmediateCommand

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 2341 · function

```
void TSharedPipelineStateCache::ExecuteImmediateCommand(F && Functor)
```

AST · строки 2341–2360

```
2343 Если (IsInRenderingThread())
2345   Вызывает FRHICommandListImmediate::Get().EnqueueLambda([Functor](FRHICommandListImmediate& RHICmdList) mutable { Functor(RHICmdList); })
2350 Иначе
2352   Вызывает FFunctionGraphTask::CreateAndDispatchWhenReady([Functor]() mutable { FRHICommandListImmediate::Get().EnqueueLambda([Functor = MoveTemp(Functor)](FRHICommandListImmediate& RHICmdList) mutable { Functor(RHICmdList); }); }, TStatId{}, nullptr, ENamedThreads::ActualRenderingThread)
```

<a id="sym-1513769"></a>

## TSharedPipelineStateCache::ExecuteImmediateCommand::__anon100c04300302

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 2346 · function

```
TSharedPipelineStateCache::ExecuteImmediateCommand::__anon100c04300302(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 2346–2348

```
2345 Захват лямбды — [Functor]
2347 Вызывает Functor(RHICmdList)
```

<a id="sym-1513770"></a>

## TSharedPipelineStateCache::ExecuteImmediateCommand::__anon100c04300402

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 2353 · function

```
TSharedPipelineStateCache::ExecuteImmediateCommand::__anon100c04300402()
```

Лямбда AST · строки 2353–2358

```
2352 Захват лямбды — [Functor]
2354 Вызывает FRHICommandListImmediate::Get().EnqueueLambda([Functor = MoveTemp(Functor)](FRHICommandListImmediate& RHICmdList) mutable { Functor(RHICmdList); })
```

<a id="sym-1513771"></a>

## TSharedPipelineStateCache::ExecuteImmediateCommand::__anon100c04300402::__anon100c04300502

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 2355 · function

```
TSharedPipelineStateCache::ExecuteImmediateCommand::__anon100c04300402::__anon100c04300502(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 2355–2357

```
2354 Захват лямбды — [Functor = MoveTemp(Functor)]
2356 Вызывает Functor(RHICmdList)
```

<a id="sym-1513772"></a>

## TSharedPipelineStateCache::ExecuteImmediateCommand::__anon100c04300602

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 2358 · function

```
TSharedPipelineStateCache::ExecuteImmediateCommand::__anon100c04300602()
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1513772)

<a id="sym-1513773"></a>

## TSharedPipelineStateCache::ProcessDelayedCleanup

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 2362 · function

```
void TSharedPipelineStateCache::ProcessDelayedCleanup()
```

AST · строки 2362–2383

```
2364 Если (DeleteArray.IsEmpty())
2366   Завершает вызов без значения
2369 Вызывает ExecuteImmediateCommand([DeleteArray = MoveTemp(DeleteArray)](FRHICommandListImmediate& RHICmdList) mutable { for (TMyValue& OldPipelineState : DeleteArray) { // Once in the delayed list this object should not be findable anymore, so the 0 should remain, making this safe OldPipelineState->Verify_NoUse(); // Duplicate entries must wait for in progress compiles to complete. // inprogress tasks could also remain in this container and deferred for the next tick. bool bWaited = OldPipelineState->WaitCompletion(); UE_CLOGF(bWaited, LogRHI, Log, "Waited on a pipeline compile task while discarding duplicate."); delete OldPipelineState; } })
```

<a id="sym-1513774"></a>

## TSharedPipelineStateCache::ProcessDelayedCleanup::__anon100c04300702

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 2370 · function

```
TSharedPipelineStateCache::ProcessDelayedCleanup::__anon100c04300702(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 2370–2382

```
2369 Захват лямбды — [DeleteArray = MoveTemp(DeleteArray)]
2371 Перебор — for (TMyValue& OldPipelineState : DeleteArray)
2374   Вызывает OldPipelineState->Verify_NoUse()
2378   Объявляет — bool bWaited = OldPipelineState->WaitCompletion();
2379   Вызывает UE_CLOGF(bWaited, LogRHI, Log, "Waited on a pipeline compile task while discarding duplicate.")
2380   Операция — delete OldPipelineState
```

<a id="sym-1513775"></a>

## TSharedPipelineStateCache::DiscardAndSwap

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 2385 · function

```
int32 TSharedPipelineStateCache::DiscardAndSwap(FPipelineStateCacheType * & InOutCurrentMap,FPipelineStateCacheType * & InOutBackfillMap)
```

AST · строки 2385–2424

```
2389 Вызывает SCOPE_TIME_GUARD_MS(TEXT("TrimPiplelineCache"), 0.1)
2393 Объявляет — int32 Discarded = InOutBackfillMap->Num();
2394 Если (Discarded > 0)
2396   Вызывает ExecuteImmediateCommand([DiscardMap = MoveTemp(*InOutBackfillMap)](FRHICommandListImmediate& RHICmdList) mutable { for (const auto& DiscardIterator : DiscardMap) { DiscardIterator.Value->Verify_NoUse(); // Incomplete tasks should be put back to the current map. There should be no incomplete tasks encountered here. bool bWaited = DiscardIterator.Value->WaitCompletion(); UE_CLOGF(bWaited, LogRHI, Error, "Waited on a pipeline compile task while discarding retired PSOs."); delete DiscardIterator.Value; } })
2410 Вызывает Swap(InOutBackfillMap, InOutCurrentMap)
2413 Цикл — for (int32 i = Uncompleted.Num() - 1; i >= 0; i--)
2415   Объявляет — int32 Removed = InOutBackfillMap->Remove(Uncompleted[i].Key);
2416   Вызывает checkSlow(Removed)
2417   Если (Removed)
2419     Вызывает InOutCurrentMap->Add(Uncompleted[i].Key, Uncompleted[i].Value)
2423 Возвращает Discarded
```

<a id="sym-1513776"></a>

## TSharedPipelineStateCache::DiscardAndSwap::__anon100c04300802

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 2397 · function

```
TSharedPipelineStateCache::DiscardAndSwap::__anon100c04300802(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 2397–2407

```
2396 Захват лямбды — [DiscardMap = MoveTemp(*InOutBackfillMap)]
2398 Перебор — for (const auto& DiscardIterator : DiscardMap)
2400   Вызывает DiscardIterator.Value->Verify_NoUse()
2403   Объявляет — bool bWaited = DiscardIterator.Value->WaitCompletion();
2404   Вызывает UE_CLOGF(bWaited, LogRHI, Error, "Waited on a pipeline compile task while discarding retired PSOs.")
2405   Операция — delete DiscardIterator.Value
```

<a id="sym-1513777"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 2487 · prototype

```
ENUM_CLASS_FLAGS(EPSOPrecacheStateMask)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1513778"></a>

## TPrecachePipelineCacheBase::TPrecachePipelineCacheBase

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 2494 · function

```
TPrecachePipelineCacheBase::TPrecachePipelineCacheBase(FPSOPrecacheRequestID::EType InType,uint32 InMaxInMemoryPSOs)
```

AST · строки 2494–2503

```
2495 Инициализирует — : PSOType(InType), MaxInMemoryPSOs(InMaxInMemoryPSOs)
2498 Если (ShouldKeepPrecachedPSOsInMemory() && InMaxInMemoryPSOs > 0)
2500   Вызывает InMemoryPSOIndices.Reserve(InMaxInMemoryPSOs)
2502 Вызывает PrecachedPSOsToCleanup.Reserve(100)
```

<a id="sym-1513779"></a>

## TPrecachePipelineCacheBase::~TPrecachePipelineCacheBase

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 2505 · function

```
TPrecachePipelineCacheBase::~TPrecachePipelineCacheBase()
```

Передаёт управление WaitTasksComplete без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2505–2509

```
2508 Вызывает WaitTasksComplete()
```

<a id="sym-1513780"></a>

## TPrecachePipelineCacheBase::SetMaxInMemoryPSOs

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 2513 · function

```
void TPrecachePipelineCacheBase::SetMaxInMemoryPSOs(uint32 NewMaxInMemoryPSOs)
```

AST · строки 2513–2533

```
2515 Если (!ShouldKeepPrecachedPSOsInMemory() || MaxInMemoryPSOs == NewMaxInMemoryPSOs)
2517   Завершает вызов без значения
2520 Объявляет — FRWScopeLock WriteLock(PrecachePSOsRWLock, SLT_Write);
2521 Записывает в MaxInMemoryPSOs значение NewMaxInMemoryPSOs
2522 Вызывает InMemoryPSOIndices.Reserve(MaxInMemoryPSOs)
2525 Цикл с условием — while (static_cast<uint32>(InMemoryPSOIndices.Num()) > MaxInMemoryPSOs)
2527   Объявляет — uint32 PSOIndex = InMemoryPSOIndices.First();
2528   Вызывает InMemoryPSOIndices.PopFirst()
2531   Вызывает PrecachedPSOsToCleanup.Add(PrecachedPSOInitializers[PSOIndex])
```

<a id="sym-1513781"></a>

## TPrecachePipelineCacheBase::RescheduleTaskToNewPriority

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 2537 · function

```
void TPrecachePipelineCacheBase::RescheduleTaskToNewPriority(EPSOPrecacheStateMask CurrentState,EPSOPrecachePriority NewPriority,EPSOPrecachePriority PrevPriority,TPipelineState * PipelineState)
```

AST · строки 2537–2557

```
2539 Вызывает check(PrevPriority != EPSOPrecachePriority::Highest)
2540 Вызывает check((int32)NewPriority > (int32)PrevPriority)
2542 Объявляет — bool bCompleted = EnumHasAnyFlags(CurrentState, EPSOPrecacheStateMask::Failed | EPSOPrecacheStateMask::Cached);
2543 Вызывает UE_CLOGF(bCompleted, LogRHI, Error, "pso request has completed? prev %x, new %x", (uint32)PrevPriority, (uint32)NewPriority)
2545 Если (FPSOPrecacheThreadPool::UsePool())
2547   Вызывает check(PipelineState->GetPrecompileTask())
2548   Если (PipelineState->GetPrecompileTask())
2550     Объявляет — EQueuedWorkPriority NewQueuePriority = GetQueuedWorkPriorityFromPSOPrecachePriority(NewPriority);
2551     Если ( PipelineState->GetPrecompileTask()->Reschedule(&GPSOPrecacheThreadPool.Get(), NewQueuePriority) )
2553       Вызывает PipelineState->CSVStat.SetQueuedPriority(NewPriority)
```

<a id="sym-1513782"></a>

## TPrecachePipelineCacheBase::TryAddNewState

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 2559 · function

```
FPSOPrecacheRequestResult TPrecachePipelineCacheBase::TryAddNewState(const TPrecachedPSOInitializer & Initializer,const FPSOPrecacheRequestParams & RequestParams,bool bDoAsyncCompile)
```

AST · строки 2559–2737

```
2562 Объявляет — EPSOPrecacheInMemoryMode InMemoryMode = ShouldKeepPrecachedPSOsInMemory() ? EPSOPrecacheInMemoryMode::Uncached : RequestParams.InMemoryMode;
2563 Если (!ShouldKeepPrecachedPSOsForIHV())
2565   Записывает в InMemoryMode значение EPSOPrecacheInMemoryMode::Uncached
2568 Объявляет — FPSOPrecacheRequestResult Result;
2569 Объявляет — uint64 InitializerHash = TPrecachePipelineCacheDerived::PipelineStateInitializerHash(Initializer);
2573 Объявляет — FRWScopeLock ReadLock(PrecachePSOsRWLock, SLT_ReadOnly);
2574 Если (IsCachedOrCompiling(Initializer, InitializerHash, InMemoryMode, Result))
2576   Возвращает Result
2581 Объявляет — TPipelineState* NewPipelineState = nullptr;
2583 Объявляет — FRWScopeLock WriteLock(PrecachePSOsRWLock, SLT_Write);
2584 Если (IsCachedOrCompiling(Initializer, InitializerHash, InMemoryMode, Result))
2586   Возвращает Result
2590 Объявляет — FPrecacheTask* FindResult = PrecachedPSOInitializerData.Find(InitializerHash);
2591 Если (FindResult)
2593   Вызывает check(!ShouldKeepPrecachedPSOsInMemory())
2594   Вызывает check(InMemoryMode == EPSOPrecacheInMemoryMode::Cached)
2598   Объявляет — bool bInCleanupListWhenNotCached = FindResult->RefCount == 0;
2599   Если (bInCleanupListWhenNotCached)
2601     Вызывает FPlatformAtomics::InterlockedIncrement(&FindResult->RefCount)
2603   Иначе
2605     Вызывает check(FindResult->InMemoryMode == EPSOPrecacheInMemoryMode::Uncached)
2608   Записывает в FindResult->InMemoryMode значение EPSOPrecacheInMemoryMode::Cached
2610   Вызывает check(FindResult->RefCount == 1)
2611   Записывает в Result.RequestID значение FindResult->RequestID
2612   Вызывает check(Result.RequestID.IsValid())
2616   Объявляет — EPSOPrecacheStateMask CurrentState = FindResult->ReadPSOPrecacheState();
2617   Если (!EnumHasAnyFlags(CurrentState, EPSOPrecacheStateMask::Uncached))
2619     Если (bInCleanupListWhenNotCached)
2621       Вызывает verify(PrecachedPSOsToCleanup.Remove(InitializerHash) == 1)
2623     Иначе
2625       Вызывает check(!PrecachedPSOsToCleanup.Contains(InitializerHash))
2629     Если (!IsCompilationDone(CurrentState))
2631       Записывает в Result.AsyncCompileEvent значение FindResult->PipelineState->GetCompletionEvent()
2633     Возвращает Result
2637   Вызывает FindResult->ResetStateMask()
2638   Вызывает FindResult->ResetPrecachePriority()
2640   Вызывает check(!PrecachedPSOsToCleanup.Contains(InitializerHash))
2642 Иначе
2645   Записывает в Result.RequestID.Type значение (uint32)PSOType
2646   Записывает в Result.RequestID.RequestID значение PrecachedPSOInitializers.Add(InitializerHash)
2649   Объявляет — FPrecacheTask PrecacheTask;
2650   Записывает в PrecacheTask.RequestID значение Result.RequestID
2651   Записывает в PrecacheTask.RefCount значение ShouldKeepPrecachedPSOsInMemory() ? 0 : 1
2652   Вызывает PrecachedPSOInitializerData.Add(InitializerHash, PrecacheTask)
2654   Записывает в FindResult значение PrecachedPSOInitializerData.Find(InitializerHash)
2655   Вызывает check(FindResult)
2658   Если (PSOType == FPSOPrecacheRequestID::EType::Graphics)
2660     Вызывает INC_DWORD_STAT(STAT_TotalGraphicsPrecachedPSOs)
2662   Иначе
2664     Вызывает INC_DWORD_STAT(STAT_TotalComputePrecachedPSOs)
2669 Записывает в NewPipelineState значение TPrecachePipelineCacheDerived::CreateNewPSO(Initializer)
2670 Вызывает check(FindResult->PipelineState == nullptr)
2671 Записывает в FindResult->PipelineState значение NewPipelineState
2672 Записывает в FindResult->InMemoryMode значение InMemoryMode
2673 Вызывает verify(FindResult->AddPrecachePriority(RequestParams.PrecachePriority) == EPSOPrecachePriority::NotSet)
2675 Если (bDoAsyncCompile)
2680   Вызывает NewPipelineState->SetCompletionEvent(FGraphEvent::CreateGraphEvent())
2681   Записывает в Result.AsyncCompileEvent значение NewPipelineState->GetCompletionEvent()
2683   Вызывает UpdateActiveCompileCount(true /*Increment*/)
2684   Вызывает UpdatePerPriorityCompileCount(RequestParams.PrecachePriority, true /*Increment*/)
2687 Если (ShouldKeepPrecachedPSOsInMemory())
2689   Если (MaxInMemoryPSOs > 0)
2691     Вызывает check(static_cast<uint32>(InMemoryPSOIndices.Num()) <= MaxInMemoryPSOs)
2694     Если (InMemoryPSOIndices.Num() == MaxInMemoryPSOs)
2696       Объявляет — uint32 PSOIndex = InMemoryPSOIndices.First();
2697       Вызывает InMemoryPSOIndices.PopFirst()
2700       Вызывает PrecachedPSOsToCleanup.Add(PrecachedPSOInitializers[PSOIndex])
2703     Вызывает InMemoryPSOIndices.PushLast(Result.RequestID.RequestID)
2708 Вызывает TPrecachePipelineCacheDerived::OnNewPipelineStateCreated(Initializer, RequestParams, NewPipelineState, bDoAsyncCompile)
2712 Объявляет — FRWScopeLock ReadLock(PrecachePSOsRWLock, SLT_ReadOnly);
2713 Объявляет — FPrecacheTask* FindResult = PrecachedPSOInitializerData.Find(InitializerHash);
2714 Вызывает check(FindResult != nullptr)
2715 Если (FindResult != nullptr)
2717   Объявляет — EPSOPrecacheStateMask PreviousStateMask = FindResult->AddPSOPrecacheState(EPSOPrecacheStateMask::Compiling);
2723   Объявляет — EPSOPrecachePriority CurrentPriority = FindResult->GetPrecachePriority();
2726   Если (!IsCompilationDone(PreviousStateMask) && CurrentPriority != RequestParams.PrecachePriority)
2728     Вызывает RescheduleTaskToNewPriority(PreviousStateMask, CurrentPriority, RequestParams.PrecachePriority, FindResult->PipelineState)
2736 Возвращает Result
```

<a id="sym-1513783"></a>

## TPrecachePipelineCacheBase::WaitTasksComplete

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 2740 · function

```
void TPrecachePipelineCacheBase::WaitTasksComplete()
```

AST · строки 2740–2794

```
2745 Объявляет — bool bTasksWaiting = true;
2746 Объявляет — bool bFirstPass = true;
2747 Цикл с условием — while(bTasksWaiting)
2749   Записывает в bTasksWaiting значение false
2751   Объявляет — FRWScopeLock WriteLock(PrecachePSOsRWLock, SLT_Write);
2752   Цикл — for (auto Iterator = PrecachedPSOInitializerData.CreateIterator(); Iterator; ++Iterator)
2754     Объявляет — FPrecacheTask& PrecacheTask = Iterator->Value;
2755     Если (PrecacheTask.PipelineState && !PrecacheTask.PipelineState->IsComplete())
2757       Записывает в bTasksWaiting значение true
2758       Если (bFirstPass)
2763         Если (PrecacheTask.GetPrecachePriority() != EPSOPrecachePriority::Highest)
2765           Вызывает SetPrecachePriorityInternal(PrecacheTask, EPSOPrecachePriority::Highest)
2768       Иначе
2771         Вызывает check(PrecacheTask.GetPrecachePriority() == EPSOPrecachePriority::Highest)
2772         Выходит из ближайшего цикла или switch — break;
2775     Иначе
2775       Если (PrecacheTask.PipelineState)
2777         Вызывает check(EnumHasAnyFlags(PrecacheTask.ReadPSOPrecacheState(), (EPSOPrecacheStateMask::Cached | EPSOPrecacheStateMask::Failed)))
2778         Операция — delete PrecacheTask.PipelineState
2779         Записывает в PrecacheTask.PipelineState значение nullptr
2782   Записывает в bFirstPass значение false
2783   Если (!bTasksWaiting)
2785     Вызывает PrecachedPSOsToCleanup.Empty()
2788   Если (bTasksWaiting)
2791     Вызывает FPlatformProcess::Sleep(0.01f)
```

<a id="sym-1513784"></a>

## TPrecachePipelineCacheBase::ReleasePrecachedPSO

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 2796 · function

```
bool TPrecachePipelineCacheBase::ReleasePrecachedPSO(const FPSOPrecacheRequestID & RequestID)
```

AST · строки 2796–2830

```
2798 Вызывает check(RequestID.GetType() == PSOType)
2799 Вызывает check(!ShouldKeepPrecachedPSOsInMemory())
2801 Объявляет — FRWScopeLock WriteLock(PrecachePSOsRWLock, SLT_Write);
2802 Если ((int32)RequestID.RequestID >= PrecachedPSOInitializers.Num())
2804   Возвращает false
2807 Объявляет — uint64 InitializerHash = PrecachedPSOInitializers[RequestID.RequestID];
2808 Объявляет — FPrecacheTask* FindResult = PrecachedPSOInitializerData.Find(InitializerHash);
2809 Вызывает check(FindResult)
2810 Если (FindResult->InMemoryMode == EPSOPrecacheInMemoryMode::Cached)
2812   Объявляет — EPSOPrecacheStateMask CurrentState = FindResult->ReadPSOPrecacheState();
2813   Если (!EnumHasAnyFlags(CurrentState, EPSOPrecacheStateMask::Uncached))
2815     Вызывает check(FindResult->RefCount > 0)
2816     Объявляет — int32 NewRefCount = FPlatformAtomics::InterlockedDecrement(&FindResult->RefCount);
2817     Если (NewRefCount == 0)
2819       Вызывает PrecachedPSOsToCleanup.Add(InitializerHash)
2820       Возвращает true
2823   Иначе
2825     Вызывает check(FindResult->RefCount == 0)
2829 Возвращает false
```

<a id="sym-1513785"></a>

## TPrecachePipelineCacheBase::GetPrecachingState

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 2832 · function

```
EPSOPrecacheResult TPrecachePipelineCacheBase::GetPrecachingState(const FPSOPrecacheRequestID & RequestID)
```

AST · строки 2832–2847

```
2834 Вызывает check(RequestID.GetType() == PSOType)
2836 Объявляет — uint64 InitializerHash = 0u;
2838 Объявляет — FRWScopeLock ReadLock(PrecachePSOsRWLock, SLT_ReadOnly);
2839 Записывает в InitializerHash значение PrecachedPSOInitializers[RequestID.RequestID]
2841 Объявляет — bool bMarkUsed = false;
2842 Объявляет — bool bOutMarkedUsed = false;
2843 Объявляет — FGraphEventRef CompletionEvent;
2844 Объявляет — FPSOPrecacheRequestID PSOPrecacheRequestID;
2845 Объявляет — EPSOPrecacheInMemoryMode InMemoryMode = EPSOPrecacheInMemoryMode::Uncached;
2846 Возвращает GetPrecachingStateInternal(InitializerHash, bMarkUsed, bOutMarkedUsed, CompletionEvent, PSOPrecacheRequestID, InMemoryMode)
```

<a id="sym-1513786"></a>

## TPrecachePipelineCacheBase::GetPrecachingState

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 2849 · function

```
EPSOPrecacheResult TPrecachePipelineCacheBase::GetPrecachingState(const TPrecachedPSOInitializer & Initializer,FGraphEventRef & OutCompletionEvent,FPSOPrecacheRequestID & OutPSOPrecacheRequestID)
```

AST · строки 2849–2856

```
2851 Объявляет — uint64 InitializerHash = TPrecachePipelineCacheDerived::PipelineStateInitializerHash(Initializer);
2852 Объявляет — bool bMarkUsed = false;
2853 Объявляет — bool bOutMarkedUsed = false;
2854 Объявляет — EPSOPrecacheInMemoryMode InMemoryMode = EPSOPrecacheInMemoryMode::Uncached;
2855 Возвращает GetPrecachingStateInternal(InitializerHash, bMarkUsed, bOutMarkedUsed, OutCompletionEvent, OutPSOPrecacheRequestID, InMemoryMode)
```

<a id="sym-1513787"></a>

## TPrecachePipelineCacheBase::GetPSOCompilationTime

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 2858 · function

```
uint64 TPrecachePipelineCacheBase::GetPSOCompilationTime(uint64 PSOPrecacheHash)
```

AST · строки 2858–2867

```
2860 Ветка препроцессора — #if !UE_BUILD_SHIPPING
2861   Объявляет — FRWScopeLock ReadLock(PrecachePSOsRWLock, SLT_ReadOnly);
2862   Объявляет — FPrecacheTask* FindResult = PrecachedPSOInitializerData.Find(PSOPrecacheHash);
2863   Возвращает FindResult ? FindResult->PSOCompilationTime : 0
2864   Ветка препроцессора — #else
2865     Возвращает 0
```

<a id="sym-1513788"></a>

## TPrecachePipelineCacheBase::GetPrecachingStateAndMarkUsed

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 2870 · function

```
EPSOPrecacheResult TPrecachePipelineCacheBase::GetPrecachingStateAndMarkUsed(const TPrecachedPSOInitializer & Initializer,bool & bOutMarkedUsed)
```

AST · строки 2870–2878

```
2872 Объявляет — uint64 InitializerHash = TPrecachePipelineCacheDerived::PipelineStateInitializerHash(Initializer);
2873 Объявляет — bool bMarkUsed = true;
2874 Объявляет — FGraphEventRef CompletionEvent;
2875 Объявляет — FPSOPrecacheRequestID PSOPrecacheRequestID;
2876 Объявляет — EPSOPrecacheInMemoryMode InMemoryMode = EPSOPrecacheInMemoryMode::Uncached;
2877 Возвращает GetPrecachingStateInternal(InitializerHash, bMarkUsed, bOutMarkedUsed, CompletionEvent, PSOPrecacheRequestID, InMemoryMode)
```

<a id="sym-1513789"></a>

## TPrecachePipelineCacheBase::GetPrecachingStateAndInMemoryMode

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 2880 · function

```
EPSOPrecacheResult TPrecachePipelineCacheBase::GetPrecachingStateAndInMemoryMode(const TPrecachedPSOInitializer & Initializer,EPSOPrecacheInMemoryMode & OutInMemoryMode)
```

AST · строки 2880–2888

```
2882 Объявляет — uint64 InitializerHash = TPrecachePipelineCacheDerived::PipelineStateInitializerHash(Initializer);
2883 Объявляет — bool bMarkUsed = false;
2884 Объявляет — bool bOutMarkedUsed = false;
2885 Объявляет — FGraphEventRef CompletionEvent;
2886 Объявляет — FPSOPrecacheRequestID PSOPrecacheRequestID;
2887 Возвращает GetPrecachingStateInternal(InitializerHash, bMarkUsed, bOutMarkedUsed, CompletionEvent, PSOPrecacheRequestID, OutInMemoryMode)
```

<a id="sym-1513790"></a>

## TPrecachePipelineCacheBase::IsPrecaching

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 2890 · function

```
bool TPrecachePipelineCacheBase::IsPrecaching()
```

AST · строки 2890–2894

```
2892 Объявляет — FRWScopeLock ReadLock(PrecachePSOsRWLock, SLT_ReadOnly);
2893 Возвращает ActiveCompileCount != 0
```

<a id="sym-1513791"></a>

## TPrecachePipelineCacheBase::BoostPriority

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 2896 · function

```
void TPrecachePipelineCacheBase::BoostPriority(EPSOPrecachePriority PSOPrecachePriority,const FPSOPrecacheRequestID & RequestID)
```

AST · строки 2896–2907

```
2898 Вызывает check(RequestID.GetType() == PSOType)
2901 Объявляет — FRWScopeLock ReadLock(PrecachePSOsRWLock, SLT_ReadOnly);
2902 Объявляет — uint64 InitializerHash = PrecachedPSOInitializers[RequestID.RequestID];
2903 Объявляет — FPrecacheTask* FindResult = PrecachedPSOInitializerData.Find(InitializerHash);
2904 Вызывает check(FindResult)
2906 Вызывает SetPrecachePriorityInternal(*FindResult, PSOPrecachePriority)
```

<a id="sym-1513792"></a>

## TPrecachePipelineCacheBase::NumActivePrecacheRequests

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 2909 · function

```
uint32 TPrecachePipelineCacheBase::NumActivePrecacheRequests()
```

AST · строки 2909–2925

```
2913 Объявляет — int32 MinPriorityForActivePrecacheRequests = FMath::Max(GPSOPrecacheProcessPriorityThreshold, GPSOPrecacheMinPriorityForActivePrecacheRequests);
2914 Если (MinPriorityForActivePrecacheRequests <= 0)
2916   Возвращает FPlatformAtomics::AtomicRead(&ActiveCompileCount)
2919 Объявляет — uint32 ActivePrecacheRequests = 0;
2920 Цикл — for (int32 Priority = MinPriorityForActivePrecacheRequests; Priority < (int32)EPSOPrecachePriority::Num; ++Priority)
2922   Обновляет ActivePrecacheRequests операцией += с FPlatformAtomics::AtomicRead(&PerPriorityCompileCount[Priority])
2924 Возвращает ActivePrecacheRequests
```

<a id="sym-1513793"></a>

## TPrecachePipelineCacheBase::PrecacheFinished

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 2927 · function

```
void TPrecachePipelineCacheBase::PrecacheFinished(const TPrecachedPSOInitializer & Initializer,bool bValid,uint64 PSOCompilationTime)
```

AST · строки 2927–2989

```
2929 Объявляет — uint64 InitializerHash = TPrecachePipelineCacheDerived::PipelineStateInitializerHash(Initializer);
2931 Объявляет — EPSOPrecacheStateMask PreviousStateMask = EPSOPrecacheStateMask::None;
2932 Объявляет — EPSOPrecachePriority StatePriority = EPSOPrecachePriority::Medium;
2935 Объявляет — FRWScopeLock WriteLock(PrecachePSOsRWLock, SLT_Write);
2938 Объявляет — FPrecacheTask* FindResult = PrecachedPSOInitializerData.Find(InitializerHash);
2939 Вызывает check(FindResult)
2941 Ветка препроцессора — #if !UE_BUILD_SHIPPING
2943   Если (FindResult->PSOCompilationTime == 0)
2945     Записывает в FindResult->PSOCompilationTime значение PSOCompilationTime
2949 Вызывает FindResult->PipelineState->CSVStat.PrecacheFinished()
2952 Объявляет — const EPSOPrecacheStateMask CompleteStateMask = bValid ? (EPSOPrecacheStateMask::Cached | EPSOPrecacheStateMask::Compiling) : (EPSOPrecacheStateMask::Failed | EPSOPrecacheStateMask::Compiling);
2953 Записывает в PreviousStateMask значение FindResult->AddPSOPrecacheState(CompleteStateMask)
2955 Записывает в StatePriority значение FindResult->GetPrecachePriority()
2958 Если (FindResult->InMemoryMode != EPSOPrecacheInMemoryMode::Cached && !ShouldKeepPrecachedPSOsInMemory())
2960   Если (!ShouldKeepPrecachedPSOsInMemory())
2962     Вызывает check(FindResult->RefCount == 1)
2963     Вызывает FPlatformAtomics::InterlockedDecrement(&FindResult->RefCount)
2965   Вызывает PrecachedPSOsToCleanup.Add(InitializerHash)
2968 Вызывает UpdateActiveCompileCount(false /*Increment*/)
2969 Вызывает UpdatePerPriorityCompileCount(StatePriority, false /*Increment*/)
2975 Если (bValid)
2977   Вызывает TPrecachePipelineCacheDerived::CacheToFileCache(Initializer)
2981 Если (PSOType == FPSOPrecacheRequestID::EType::Graphics)
2983   Вызывает INC_DWORD_STAT(STAT_PrecachedGraphicsPrecachedPSOsInMemory)
2985 Иначе
2987   Вызывает INC_DWORD_STAT(STAT_PrecachedComputePrecachedPSOsInMemory)
```

<a id="sym-1513794"></a>

## TPrecachePipelineCacheBase::IsCompilationDone

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 2991 · function

```
bool TPrecachePipelineCacheBase::IsCompilationDone(EPSOPrecacheStateMask StateMask)
```

Возвращает результат EnumHasAnyFlags с аргументами StateMask, EPSOPrecacheStateMask::Cached | EPSOPrecacheStateMask::Uncached | EPSOPrecacheStateMask::Failed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2991–2995

```
2994 Возвращает EnumHasAnyFlags(StateMask, EPSOPrecacheStateMask::Cached | EPSOPrecacheStateMask::Uncached | EPSOPrecacheStateMask::Failed)
```

<a id="sym-1513795"></a>

## TPrecachePipelineCacheBase::ProcessDelayedCleanup

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 2997 · function

```
void TPrecachePipelineCacheBase::ProcessDelayedCleanup()
```

AST · строки 2997–3047

```
2999 Вызывает SET_DWORD_STAT_FName(TPrecachePipelineCacheDerived::GetActiveCompileStatName(), ActiveCompileCount)
3000 Цикл — for (int32 PrecachePriority = 0; PrecachePriority < (int32)EPSOPrecachePriority::Num; ++PrecachePriority)
3002   Вызывает SET_DWORD_STAT_FName(TPrecachePipelineCacheDerived::GetPerPriorityCompileStatName((EPSOPrecachePriority)PrecachePriority), PerPriorityCompileCount[PrecachePriority])
3005 Объявляет — FRWScopeLock WriteLock(PrecachePSOsRWLock, SLT_Write);
3006 Цикл — for (int32 Index = 0; Index < PrecachedPSOsToCleanup.Num(); ++Index)
3008   Объявляет — uint64 InitializerHash = PrecachedPSOsToCleanup[Index];
3010   Объявляет — FPrecacheTask* FindResult = PrecachedPSOInitializerData.Find(InitializerHash);
3011   Вызывает check(FindResult && FindResult->RefCount == 0)
3012   Если (!FindResult || !FindResult->PipelineState)
3015     Вызывает PrecachedPSOsToCleanup.RemoveAtSwap(Index)
3016     Операция — Index--
3018   Иначе
3018     Если (FindResult->PipelineState->IsComplete())
3021       Вызывает verify(!FindResult->PipelineState->WaitCompletion())
3022       Операция — delete FindResult->PipelineState
3023       Записывает в FindResult->PipelineState значение nullptr
3026       Вызывает FindResult->AddPSOPrecacheState(EPSOPrecacheStateMask::Uncached)
3027       Вызывает FindResult->RemovePSOPrecacheState(EPSOPrecacheStateMask::Cached)
3030       Если (PSOType == FPSOPrecacheRequestID::EType::Graphics)
3032         Вызывает DEC_DWORD_STAT(STAT_PrecachedGraphicsPrecachedPSOsInMemory)
3034       Иначе
3036         Вызывает DEC_DWORD_STAT(STAT_PrecachedComputePrecachedPSOsInMemory)
3039       Вызывает PrecachedPSOsToCleanup.RemoveAtSwap(Index)
3040       Операция — Index--
3042     Иначе
```

<a id="sym-1513796"></a>

## TPrecachePipelineCacheBase::MarkPSOAsUsed

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 3051 · function

```
void TPrecachePipelineCacheBase::MarkPSOAsUsed(const TPrecachedPSOInitializer & Initializer)
```

AST · строки 3051–3064

```
3053 Если (!ShouldTrackUsedPrecachedPSOs())
3055   Завершает вызов без значения
3058 Объявляет — uint64 InitializerHash = TPrecachePipelineCacheDerived::PipelineStateInitializerHash(Initializer);
3060 Объявляет — FRWScopeLock WriteLock(PrecachePSOsRWLock, SLT_Write);
3061 Вызывает PrecachedPSOsToCleanup.Add(InitializerHash)
```

<a id="sym-1513797"></a>

## TPrecachePipelineCacheBase::IsCachedOrCompiling

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 3067 · function

```
bool TPrecachePipelineCacheBase::IsCachedOrCompiling(const TPrecachedPSOInitializer & Initializer,uint64 InitializerHash,EPSOPrecacheInMemoryMode InMemoryMode,FPSOPrecacheRequestResult & Result)
```

AST · строки 3067–3117

```
3069 Объявляет — FPrecacheTask* FindResult = PrecachedPSOInitializerData.Find(InitializerHash);
3072 Если (FindResult)
3074   Если (!ShouldKeepPrecachedPSOsInMemory())
3077     Если (FindResult->InMemoryMode != InMemoryMode && FindResult->InMemoryMode == EPSOPrecacheInMemoryMode::Uncached)
3079       Возвращает false
3083     Если (InMemoryMode == EPSOPrecacheInMemoryMode::Cached)
3086       Если (EnumHasAnyFlags(FindResult->ReadPSOPrecacheState(), EPSOPrecacheStateMask::Uncached))
3088         Возвращает false
3093       Если (FindResult->RefCount == 0)
3095         Возвращает false
3099       Вызывает FPlatformAtomics::InterlockedIncrement(&FindResult->RefCount)
3100       Вызывает check(!PrecachedPSOsToCleanup.Contains(InitializerHash))
3105   Если (!IsCompilationDone(FindResult->ReadPSOPrecacheState()))
3107     Записывает в Result.AsyncCompileEvent значение FindResult->PipelineState->GetCompletionEvent()
3110   Записывает в Result.RequestID значение FindResult->RequestID
3111   Вызывает check(Result.RequestID.IsValid())
3113   Возвращает true
3116 Возвращает false
```

<a id="sym-1513798"></a>

## TPrecachePipelineCacheBase::GetPrecachingStateInternal

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 3119 · function

```
EPSOPrecacheResult TPrecachePipelineCacheBase::GetPrecachingStateInternal(uint64 InitializerHash,bool bTryMarkUsed,bool & bOutMarkedUsed,FGraphEventRef & OutCompletionEvent,FPSOPrecacheRequestID & OutPSOPrecacheRequestID,EPSOPrecacheInMemoryMode & OutInMemoryMode)
```

AST · строки 3119–3162

```
3121 Объявляет — EPSOPrecacheStateMask CompilationState = EPSOPrecacheStateMask::None;
3122 Объявляет — FGraphEventRef AsyncCompileEvent;
3123 Записывает в OutInMemoryMode значение EPSOPrecacheInMemoryMode::Uncached
3126 Объявляет — FRWScopeLock ReadLock(PrecachePSOsRWLock, SLT_ReadOnly);
3127 Объявляет — FPrecacheTask* FindResult = PrecachedPSOInitializerData.Find(InitializerHash);
3128 Если (FindResult == nullptr)
3130   Возвращает EPSOPrecacheResult::Missed
3133 Записывает в AsyncCompileEvent значение FindResult->PipelineState ? FindResult->PipelineState->GetCompletionEvent() : nullptr
3134 Записывает в OutPSOPrecacheRequestID значение FindResult->RequestID
3136 Если (bTryMarkUsed)
3138   Записывает в CompilationState значение FindResult->AddPSOPrecacheState(EPSOPrecacheStateMask::UsedForRendering)
3140 Иначе
3142   Записывает в CompilationState значение FindResult->ReadPSOPrecacheState()
3145 Записывает в OutInMemoryMode значение FindResult->InMemoryMode
3149 Записывает в bOutMarkedUsed значение bTryMarkUsed && !EnumHasAnyFlags(CompilationState, EPSOPrecacheStateMask::UsedForRendering)
3151 Если (!IsCompilationDone(CompilationState))
3153   Записывает в OutCompletionEvent значение AsyncCompileEvent
3154   Возвращает EPSOPrecacheResult::Active
3158 Объявляет — const EPSOPrecacheStateMask CompletionMask = EPSOPrecacheStateMask::Cached | EPSOPrecacheStateMask::Failed | EPSOPrecacheStateMask::Uncached;
3159 Вызывает check(EnumHasAnyFlags(CompilationState, CompletionMask) && !EnumHasAllFlags(CompilationState, CompletionMask))
3161 Возвращает (EnumHasAnyFlags(CompilationState, EPSOPrecacheStateMask::Failed)) ? EPSOPrecacheResult::NotSupported : EPSOPrecacheResult::Complete
```

<a id="sym-1513799"></a>

## TPrecachePipelineCacheBase::UpdateActiveCompileCount

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 3164 · function

```
void TPrecachePipelineCacheBase::UpdateActiveCompileCount(bool bIncrement)
```

AST · строки 3164–3174

```
3166 Если (bIncrement)
3168   Вызывает FPlatformAtomics::InterlockedIncrement(&ActiveCompileCount)
3170 Иначе
3172   Вызывает FPlatformAtomics::InterlockedDecrement(&ActiveCompileCount)
```

<a id="sym-1513800"></a>

## TPrecachePipelineCacheBase::UpdatePerPriorityCompileCount

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 3176 · function

```
void TPrecachePipelineCacheBase::UpdatePerPriorityCompileCount(EPSOPrecachePriority PrecachePriority,bool bIncrement)
```

AST · строки 3176–3187

```
3178 Если (bIncrement)
3180   Вызывает FPlatformAtomics::InterlockedIncrement(&PerPriorityCompileCount[(int32)PrecachePriority])
3182 Иначе
3184   Вызывает FPlatformAtomics::InterlockedDecrement(&PerPriorityCompileCount[(int32)PrecachePriority])
3185   Вызывает ensure(PerPriorityCompileCount[(int32)PrecachePriority] >= 0)
```

<a id="sym-1513801"></a>

## TPrecachePipelineCacheBase::FPrecacheTask::AddPSOPrecacheState

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 3209 · function

```
EPSOPrecacheStateMask TPrecachePipelineCacheBase::FPrecacheTask::AddPSOPrecacheState(EPSOPrecacheStateMask DesiredState)
```

AST · строки 3209–3213

```
3211 Операция — static_assert(sizeof(EPSOPrecacheStateMask) == sizeof(int8), "Fix the cast below");
3212 Возвращает (EPSOPrecacheStateMask)FPlatformAtomics::InterlockedOr((volatile int8*)&StateMask, (int8)DesiredState)
```

<a id="sym-1513802"></a>

## TPrecachePipelineCacheBase::FPrecacheTask::RemovePSOPrecacheState

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 3215 · function

```
EPSOPrecacheStateMask TPrecachePipelineCacheBase::FPrecacheTask::RemovePSOPrecacheState(EPSOPrecacheStateMask StateToRemove)
```

AST · строки 3215–3219

```
3217 Операция — static_assert(sizeof(EPSOPrecacheStateMask) == sizeof(int8), "Fix the cast below");
3218 Возвращает (EPSOPrecacheStateMask)FPlatformAtomics::InterlockedAnd((volatile int8*)&StateMask, (int8)~StateToRemove)
```

<a id="sym-1513803"></a>

## TPrecachePipelineCacheBase::FPrecacheTask::ResetStateMask

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 3221 · function

```
EPSOPrecacheStateMask TPrecachePipelineCacheBase::FPrecacheTask::ResetStateMask()
```

AST · строки 3221–3225

```
3223 Операция — static_assert(sizeof(EPSOPrecacheStateMask) == sizeof(int8), "Fix the cast below");
3224 Возвращает (EPSOPrecacheStateMask)FPlatformAtomics::InterlockedExchange((volatile int8*)&StateMask, (int8)EPSOPrecacheStateMask::None)
```

<a id="sym-1513804"></a>

## TPrecachePipelineCacheBase::FPrecacheTask::ResetPrecachePriority

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 3227 · function

```
void TPrecachePipelineCacheBase::FPrecacheTask::ResetPrecachePriority()
```

AST · строки 3227–3230

```
3229 Вызывает FPlatformAtomics::InterlockedExchange((volatile int8*)&PrecachePriorityBitSet, 0)
```

<a id="sym-1513805"></a>

## TPrecachePipelineCacheBase::FPrecacheTask::ReadPSOPrecacheState

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 3232 · function

```
EPSOPrecacheStateMask TPrecachePipelineCacheBase::FPrecacheTask::ReadPSOPrecacheState()
```

AST · строки 3232–3236

```
3234 Операция — static_assert(sizeof(EPSOPrecacheStateMask) == sizeof(int8), "Fix the cast below");
3235 Возвращает (EPSOPrecacheStateMask)FPlatformAtomics::AtomicRead((volatile int8*)&StateMask)
```

<a id="sym-1513806"></a>

## TPrecachePipelineCacheBase::FPrecacheTask::GetPrecachePriority

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 3238 · function

```
EPSOPrecachePriority TPrecachePipelineCacheBase::FPrecacheTask::GetPrecachePriority()
```

AST · строки 3238–3243

```
3240 Объявляет — int8 BitSet = FPlatformAtomics::AtomicRead((volatile int8*)&PrecachePriorityBitSet);
3241 Вызывает check(BitSet != 0)
3242 Возвращает (EPSOPrecachePriority)FMath::FloorLog2(BitSet)
```

<a id="sym-1513807"></a>

## TPrecachePipelineCacheBase::FPrecacheTask::AddPrecachePriority

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 3245 · function

```
EPSOPrecachePriority TPrecachePipelineCacheBase::FPrecacheTask::AddPrecachePriority(EPSOPrecachePriority NewPriority)
```

AST · строки 3245–3256

```
3247 Объявляет — int8 PreviousBitSet = FPlatformAtomics::InterlockedOr((volatile int8*)&PrecachePriorityBitSet, (1<<(int8)NewPriority));
3248 Если (PreviousBitSet == 0)
3250   Возвращает EPSOPrecachePriority::NotSet
3252 Иначе
3254   Возвращает (EPSOPrecachePriority)FMath::FloorLog2(PreviousBitSet)
```

<a id="sym-1513808"></a>

## TPrecachePipelineCacheBase::SetPrecachePriorityInternal

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 3278 · function

```
void TPrecachePipelineCacheBase::SetPrecachePriorityInternal(FPrecacheTask & FindResult,EPSOPrecachePriority NewPSOPrecachePriority)
```

AST · строки 3278–3305

```
3281 Объявляет — EPSOPrecacheStateMask CurrentState = FindResult.ReadPSOPrecacheState();
3282 Если (!IsCompilationDone(CurrentState))
3286   Объявляет — EPSOPrecachePriority PreviousPriority = FindResult.AddPrecachePriority(NewPSOPrecachePriority);
3287   Если ((int32)PreviousPriority >= (int32)NewPSOPrecachePriority)
3289     Завершает вызов без значения
3295   Вызывает UpdatePerPriorityCompileCount(PreviousPriority, false)
3296   Вызывает UpdatePerPriorityCompileCount(NewPSOPrecachePriority, true)
3300   Если (EnumHasAnyFlags(CurrentState, EPSOPrecacheStateMask::Compiling))
3302     Вызывает RescheduleTaskToNewPriority(CurrentState, NewPSOPrecachePriority, PreviousPriority, FindResult.PipelineState)
```

<a id="sym-1513809"></a>

## FPrecacheComputePipelineCache::CreateNewPSO

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 3311 · function

```
FComputePipelineState * FPrecacheComputePipelineCache::CreateNewPSO(const FComputePipelineStateInitializer & ComputeShaderInitializer)
```

AST · строки 3311–3316

```
3313 Объявляет — bool bRuntimePSO = false;
3314 Объявляет — bool bFromInMemoryPSOCache = false;
3315 Возвращает new FComputePipelineState(ComputeShaderInitializer.ComputeShader, bRuntimePSO, bFromInMemoryPSOCache)
```

<a id="sym-1513810"></a>

## FPrecacheComputePipelineCache::FPrecacheComputePipelineCache

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 3318 · function

```
FPrecacheComputePipelineCache::FPrecacheComputePipelineCache(uint32 InMemoryPSOsMaxNum)
```

AST · строки 3318–3318

```
3318 Инициализирует — : TPrecachePipelineCacheBase(FPSOPrecacheRequestID::EType::Compute, InMemoryPSOsMaxNum)
3318 Пустое тело функции.
```

<a id="sym-1513811"></a>

## FPrecacheComputePipelineCache::PrecacheComputePipelineState

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 3319 · prototype

```
FPSOPrecacheRequestResult FPrecacheComputePipelineCache::PrecacheComputePipelineState(const FComputePipelineStateInitializer & ComputeInitializer,const FPSOPrecacheRequestParams & RequestParams)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513882)

<a id="sym-1513812"></a>

## FPrecacheComputePipelineCache::OnNewPipelineStateCreated

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 3320 · prototype

```
void FPrecacheComputePipelineCache::OnNewPipelineStateCreated(const FComputePipelineStateInitializer & ComputeInitializer,const FPSOPrecacheRequestParams & RequestParams,FComputePipelineState * NewComputePipelineState,bool bDoAsyncCompile)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513883)

<a id="sym-1513813"></a>

## FPrecacheComputePipelineCache::GetActiveCompileStatName

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 3322 · function

```
const FName FPrecacheComputePipelineCache::GetActiveCompileStatName()
```

Возвращает результат GET_STATFNAME с аргументами STAT_ActiveComputePSOPrecacheRequests. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3322–3325

```
3324 Возвращает GET_STATFNAME(STAT_ActiveComputePSOPrecacheRequests)
```

<a id="sym-1513814"></a>

## FPrecacheComputePipelineCache::GetPerPriorityCompileStatName

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 3326 · function

```
const FName FPrecacheComputePipelineCache::GetPerPriorityCompileStatName(EPSOPrecachePriority PrecachePriority)
```

AST · строки 3326–3338

```
3328 Выбор ветви — switch (PrecachePriority)
3330   Ветка EPSOPrecachePriority::Highest
3330     Возвращает GET_STATFNAME(STAT_HighestPriorityComputePSOPrecacheRequests)
3331   Ветка EPSOPrecachePriority::High
3331     Возвращает GET_STATFNAME(STAT_HighPriorityComputePSOPrecacheRequests)
3332   Ветка EPSOPrecachePriority::Medium
3332     Возвращает GET_STATFNAME(STAT_MediumPriorityComputePSOPrecacheRequests)
3333   Ветка default
3333     Вызывает checkNoEntry()
3333     Операция — [[fallthrough]];
3334   Ветка EPSOPrecachePriority::Low
3334     Возвращает GET_STATFNAME(STAT_LowPriorityComputePSOPrecacheRequests)
3337 Вызывает checkNoEntry()
```

<a id="sym-1513815"></a>

## FPrecacheComputePipelineCache::PipelineStateInitializerHash

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 3340 · function

```
uint64 FPrecacheComputePipelineCache::PipelineStateInitializerHash(const FComputePipelineStateInitializer & Key)
```

AST · строки 3340–3343

```
3342 Возвращает HashCombineFast(GetTypeHash(Key.ComputeShader->GetHash()), GetTypeHash(Key.SpecializationConstants))
```

<a id="sym-1513816"></a>

## FPrecacheComputePipelineCache::CacheToFileCache

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 3345 · function

```
void FPrecacheComputePipelineCache::CacheToFileCache(const FComputePipelineStateInitializer & Initializer)
```

AST · строки 3345–3348

```
3347 Вызывает FPipelineFileCacheManager::CacheComputePSO(GetTypeHash(Initializer), Initializer, EPSOPrecacheResult::Active, nullptr)
```

<a id="sym-1513817"></a>

## FPrecacheGraphicsPipelineCache::CreateNewPSO

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 3355 · function

```
FGraphicsPipelineState * FPrecacheGraphicsPipelineCache::CreateNewPSO(const FGraphicsPipelineStateInitializer & Initializer)
```

AST · строки 3355–3360

```
3357 Объявляет — bool bRuntimePSO = false;
3358 Объявляет — bool bFromInMemoryPSOCache = false;
3359 Возвращает new FGraphicsPipelineState(bRuntimePSO, bFromInMemoryPSOCache)
```

<a id="sym-1513818"></a>

## FPrecacheGraphicsPipelineCache::PipelineStateInitializerHash

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 3362 · function

```
uint64 FPrecacheGraphicsPipelineCache::PipelineStateInitializerHash(const FGraphicsPipelineStateInitializer & Key)
```

Возвращает результат RHIComputePrecachePSOHash с аргументами Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3362–3365

```
3364 Возвращает RHIComputePrecachePSOHash(Key)
```

<a id="sym-1513819"></a>

## FPrecacheGraphicsPipelineCache::CacheToFileCache

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 3367 · function

```
void FPrecacheGraphicsPipelineCache::CacheToFileCache(const FGraphicsPipelineStateInitializer & Initializer)
```

AST · строки 3367–3370

```
3369 Вызывает FPipelineFileCacheManager::CacheGraphicsPSO(GetTypeHash(Initializer), Initializer, EPSOPrecacheResult::Active, nullptr)
```

<a id="sym-1513820"></a>

## FPrecacheGraphicsPipelineCache::GetActiveCompileStatName

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 3372 · function

```
const FName FPrecacheGraphicsPipelineCache::GetActiveCompileStatName()
```

Возвращает результат GET_STATFNAME с аргументами STAT_ActiveGraphicsPSOPrecacheRequests. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3372–3375

```
3374 Возвращает GET_STATFNAME(STAT_ActiveGraphicsPSOPrecacheRequests)
```

<a id="sym-1513821"></a>

## FPrecacheGraphicsPipelineCache::GetPerPriorityCompileStatName

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 3376 · function

```
const FName FPrecacheGraphicsPipelineCache::GetPerPriorityCompileStatName(EPSOPrecachePriority PrecachePriority)
```

AST · строки 3376–3388

```
3378 Выбор ветви — switch (PrecachePriority)
3380   Ветка EPSOPrecachePriority::Highest
3380     Возвращает GET_STATFNAME(STAT_HighestPriorityGraphicsPSOPrecacheRequests)
3381   Ветка EPSOPrecachePriority::High
3381     Возвращает GET_STATFNAME(STAT_HighPriorityGraphicsPSOPrecacheRequests)
3382   Ветка EPSOPrecachePriority::Medium
3382     Возвращает GET_STATFNAME(STAT_MediumPriorityGraphicsPSOPrecacheRequests)
3383   Ветка default
3383     Вызывает checkNoEntry()
3383     Операция — [[fallthrough]];
3384   Ветка EPSOPrecachePriority::Low
3384     Возвращает GET_STATFNAME(STAT_LowPriorityGraphicsPSOPrecacheRequests)
3387 Вызывает checkNoEntry()
```

<a id="sym-1513822"></a>

## FPrecacheGraphicsPipelineCache::FPrecacheGraphicsPipelineCache

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 3389 · function

```
FPrecacheGraphicsPipelineCache::FPrecacheGraphicsPipelineCache(uint32 InMemoryPSOsMaxNum)
```

AST · строки 3389–3389

```
3389 Инициализирует — : TPrecachePipelineCacheBase(FPSOPrecacheRequestID::EType::Graphics, InMemoryPSOsMaxNum)
3389 Пустое тело функции.
```

<a id="sym-1513823"></a>

## FPrecacheGraphicsPipelineCache::PrecacheGraphicsPipelineState

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 3390 · prototype

```
FPSOPrecacheRequestResult FPrecacheGraphicsPipelineCache::PrecacheGraphicsPipelineState(const FGraphicsPipelineStateInitializer & Initializer,const FPSOPrecacheRequestParams & RequestParams)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513885)

<a id="sym-1513824"></a>

## FPrecacheGraphicsPipelineCache::OnNewPipelineStateCreated

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 3392 · prototype

```
void FPrecacheGraphicsPipelineCache::OnNewPipelineStateCreated(const FGraphicsPipelineStateInitializer & Initializer,const FPSOPrecacheRequestParams & RequestParams,FGraphicsPipelineState * NewGraphicsPipelineState,bool bDoAsyncCompile)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513886)

<a id="sym-1513825"></a>

## FRayTracingPipelineCache::FRayTracingPipelineCache

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 3424 · function

```
FRayTracingPipelineCache::FRayTracingPipelineCache()
```

AST · строки 3424–3425

```
3425 Пустое тело функции.
```

<a id="sym-1513826"></a>

## FRayTracingPipelineCache::~FRayTracingPipelineCache

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 3427 · function

```
FRayTracingPipelineCache::~FRayTracingPipelineCache()
```

AST · строки 3427–3428

```
3428 Пустое тело функции.
```

<a id="sym-1513827"></a>

## FRayTracingPipelineCache::FindBase

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 3430 · function

```
bool FRayTracingPipelineCache::FindBase(const FRayTracingPipelineStateInitializer & Initializer,FRayTracingPipelineState * & OutPipeline) const
```

AST · строки 3430–3467

```
3432 Объявляет — FScopeLock ScopeLock(&CriticalSection);
3436 Объявляет — FRayTracingPipelineState* BestPipeline = nullptr;
3438 Перебор — for (const auto& It : FullPipelines)
3440   Объявляет — const FRayTracingPipelineStateSignature& CandidateInitializer = It.Key;
3441   Объявляет — FRayTracingPipelineState* CandidatePipeline = It.Value;
3443   Если (!CandidatePipeline->RHIPipeline.IsValid() || CandidateInitializer.MaxPayloadSizeInBytes != Initializer.MaxPayloadSizeInBytes || CandidateInitializer.GetRayGenHash() != Initializer.GetRayGenHash() || CandidateInitializer.GetRayMissHash() != Initializer.GetRayMissHash() || CandidateInitializer.GetCallableHash() != Initializer.GetCallableHash())
3449     Переходит к следующей итерации — continue;
3452   Если (BestPipeline == nullptr || *BestPipeline < *CandidatePipeline)
3454     Записывает в BestPipeline значение CandidatePipeline
3458 Если (BestPipeline)
3460   Записывает в OutPipeline значение BestPipeline
3461   Возвращает true
3463 Иначе
3465   Возвращает false
```

<a id="sym-1513828"></a>

## FRayTracingPipelineCache::FindBySignature

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 3469 · function

```
bool FRayTracingPipelineCache::FindBySignature(const FRayTracingPipelineStateSignature & Signature,FRayTracingPipelineState * & OutCachedState) const
```

AST · строки 3469–3483

```
3471 Объявляет — FScopeLock ScopeLock(&CriticalSection);
3473 Объявляет — FRayTracingPipelineState* const* FoundState = FullPipelines.Find(Signature);
3474 Если (FoundState)
3476   Записывает в OutCachedState значение *FoundState
3477   Возвращает true
3479 Иначе
3481   Возвращает false
```

<a id="sym-1513829"></a>

## FRayTracingPipelineCache::Find

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 3485 · function

```
bool FRayTracingPipelineCache::Find(const FRayTracingPipelineStateInitializer & Initializer,FRayTracingPipelineState * & OutCachedState) const
```

AST · строки 3485–3501

```
3487 Объявляет — FScopeLock ScopeLock(&CriticalSection);
3489 Объявляет — const FPipelineMap& Cache = Initializer.bPartial ? PartialPipelines : FullPipelines;
3491 Объявляет — FRayTracingPipelineState* const* FoundState = Cache.Find(Initializer);
3492 Если (FoundState)
3494   Записывает в OutCachedState значение *FoundState
3495   Возвращает true
3497 Иначе
3499   Возвращает false
```

<a id="sym-1513830"></a>

## FRayTracingPipelineCache::Add

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 3505 · function

```
FRayTracingPipelineState * FRayTracingPipelineCache::Add(const FRayTracingPipelineStateInitializer & Initializer)
```

AST · строки 3505–3518

```
3507 Объявляет — FRayTracingPipelineState* Result = new FRayTracingPipelineState(Initializer);
3508 Записывает в Result->MaxLocalBindingSize значение Initializer.GetMaxLocalBindingDataSize()
3510 Объявляет — FScopeLock ScopeLock(&CriticalSection);
3512 Объявляет — FPipelineMap& Cache = Initializer.bPartial ? PartialPipelines : FullPipelines;
3514 Вызывает Cache.Add(Initializer, Result)
3515 Вызывает Result->AddHit()
3517 Возвращает Result
```

<a id="sym-1513831"></a>

## FRayTracingPipelineCache::GetResources

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 3520 · function

```
void FRayTracingPipelineCache::GetResources(TArray<TRefCountPtr<FRHIResource>> & OutResources)
```

AST · строки 3520–3539

```
3522 Объявляет — FScopeLock ScopeLock(&CriticalSection);
3524 Перебор — for (auto&& [Desc, State] : FullPipelines)
3526   Если (State)
3528     Вызывает OutResources.Add(TRefCountPtr<FRHIResource>(State->RHIPipeline))
3532 Перебор — for (auto&& [Desc, State] : PartialPipelines)
3534   Если (State)
3536     Вызывает OutResources.Add(TRefCountPtr<FRHIResource>(State->RHIPipeline))
```

<a id="sym-1513832"></a>

## FRayTracingPipelineCache::Shutdown

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 3541 · function

```
void FRayTracingPipelineCache::Shutdown()
```

AST · строки 3541–3564

```
3543 Объявляет — FScopeLock ScopeLock(&CriticalSection);
3544 Перебор — for (auto& It : FullPipelines)
3546   Если (It.Value)
3548     Вызывает It.Value->WaitCompletion()
3549     Операция — delete It.Value
3550     Записывает в It.Value значение nullptr
3553 Перебор — for (auto& It : PartialPipelines)
3555   Если (It.Value)
3557     Вызывает It.Value->WaitCompletion()
3558     Операция — delete It.Value
3559     Записывает в It.Value значение nullptr
3562 Вызывает FullPipelines.Reset()
3563 Вызывает PartialPipelines.Reset()
```

<a id="sym-1513833"></a>

## FRayTracingPipelineCache::Trim

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 3566 · function

```
void FRayTracingPipelineCache::Trim(int32 TargetNumEntries)
```

AST · строки 3566–3632

```
3568 Объявляет — FScopeLock ScopeLock(&CriticalSection);
3571 Объявляет — FPipelineMap& Cache = FullPipelines;
3573 Если (Cache.Num() < TargetNumEntries)
3575   Завершает вызов без значения
3578 Операция — struct FEntry { FRayTracingPipelineStateSignature Key; uint64 LastFrameHit; uint64 HitsAcrossFrames; FRayTracingPipelineState* Pipeline; }
3585 Объявляет — TArray<FEntry, FConcurrentLinearArrayAllocator> Entries;
3586 Вызывает Entries.Reserve(Cache.Num())
3588 Объявляет — const uint64 CurrentFrame = GFrameCounter;
3589 Объявляет — const uint32 NumLatencyFrames = 10;
3593 Перебор — for (const auto& It : Cache)
3595   Если (It.Value->LastFrameHit + NumLatencyFrames <= CurrentFrame && It.Value->IsCompilationComplete())
3598     Объявляет — FEntry Entry;
3599     Записывает в Entry.Key значение It.Key
3600     Записывает в Entry.HitsAcrossFrames значение It.Value->HitsAcrossFrames
3601     Записывает в Entry.LastFrameHit значение It.Value->LastFrameHit
3602     Записывает в Entry.Pipeline значение It.Value
3603     Вызывает Entries.Add(Entry)
3607 Вызывает Entries.Sort([](const FEntry& A, const FEntry& B) { if (A.LastFrameHit == B.LastFrameHit) { return B.HitsAcrossFrames < A.HitsAcrossFrames; } else { return B.LastFrameHit < A.LastFrameHit; } })
3621 Цикл с условием — while (Cache.Num() > TargetNumEntries && Entries.Num())
3623   Объявляет — FEntry& LastEntry = Entries.Last();
3624   Вызывает check(LastEntry.Pipeline->RHIPipeline)
3625   Вызывает check(LastEntry.Pipeline->IsCompilationComplete())
3626   Операция — delete LastEntry.Pipeline
3627   Вызывает Cache.Remove(LastEntry.Key)
3628   Вызывает Entries.Pop(EAllowShrinking::No)
3631 Записывает в LastTrimFrame значение CurrentFrame
```

<a id="sym-1513834"></a>

## FRayTracingPipelineCache::Trim::__anon100c04300902

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 3608 · function

```
FRayTracingPipelineCache::Trim::__anon100c04300902(const FEntry& A, const FEntry& B)
```

Лямбда AST · строки 3608–3617

```
3607 Захват лямбды — []
3609 Если (A.LastFrameHit == B.LastFrameHit)
3611   Возвращает B.HitsAcrossFrames < A.HitsAcrossFrames
3613 Иначе
3615   Возвращает B.LastFrameHit < A.LastFrameHit
```

<a id="sym-1513835"></a>

## FRayTracingPipelineCache::GetLastTrimFrame

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 3634 · function

```
uint64 FRayTracingPipelineCache::GetLastTrimFrame() const
```

AST · строки 3634–3634

```
3634 Возвращает LastTrimFrame
```

<a id="sym-1513836"></a>

## PipelineStateCache::GetNumActivePipelinePrecompileTasks

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 3653 · function

```
int32 PipelineStateCache::GetNumActivePipelinePrecompileTasks()
```

Возвращает результат GPipelinePrecompileTasksInFlight.load без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3653–3656

```
3655 Возвращает GPipelinePrecompileTasksInFlight.load()
```

<a id="sym-1513837"></a>

## TCompilePipelineStateTaskBase::TCompilePipelineStateTaskBase

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 3671 · function

```
TCompilePipelineStateTaskBase::TCompilePipelineStateTaskBase(FPipelineStateAsync * InPipeline,const TPipelineInitializer & InInitializer,EPSOPrecacheResult InPSOPrecacheResult,bool InbPrecachedPSOMarkedUsed,bool InbInImmediateCmdList,const FPSOCompilationDebugData & InPSOCompilationDebugData)
```

AST · строки 3671–3690

```
3678 Инициализирует — : Pipeline(InPipeline) , Initializer(InInitializer) , PSOPrecacheResult(InPSOPrecacheResult) , bPrecachedPSOMarkedUsed(InbPrecachedPSOMarkedUsed) , bInImmediateCmdList(InbInImmediateCmdList) , PSOCompilationDebugData(InPSOCompilationDebugData)
3685 Вызывает ensure(Pipeline->GetCompletionEvent() != nullptr)
3686 Если (Initializer.bFromPSOFileCache)
3688   Операция — GPipelinePrecompileTasksInFlight++
```

<a id="sym-1513838"></a>

## TCompilePipelineStateTaskBase::~TCompilePipelineStateTaskBase

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 3692 · function

```
TCompilePipelineStateTaskBase::~TCompilePipelineStateTaskBase()
```

AST · строки 3692–3698

```
3694 Если (Initializer.bFromPSOFileCache)
3696   Операция — GPipelinePrecompileTasksInFlight--
```

<a id="sym-1513839"></a>

## TCompilePipelineStateTaskBase::GetSubsequentsMode

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 3700 · function

```
ESubsequentsMode::Type TCompilePipelineStateTaskBase::GetSubsequentsMode()
```

AST · строки 3700–3700

```
3700 Возвращает ESubsequentsMode::TrackSubsequents
```

<a id="sym-1513840"></a>

## TCompilePipelineStateTaskBase::SetPSOPrecachePriority

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 3702 · function

```
void TCompilePipelineStateTaskBase::SetPSOPrecachePriority(EPSOPrecachePriority TaskPriority)
```

AST · строки 3702–3706

```
3704 Вызывает check(PSOPrecachePriority == EPSOPrecachePriority::NotSet)
3705 Записывает в PSOPrecachePriority значение TaskPriority
```

<a id="sym-1513841"></a>

## TCompilePipelineStateTaskBase::DoTask

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 3708 · function

```
void TCompilePipelineStateTaskBase::DoTask(ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

Передаёт управление CompilePSO без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 3708–3711

```
3710 Вызывает CompilePSO()
```

<a id="sym-1513842"></a>

## TCompilePipelineStateTaskBase::CompilePSO

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 3713 · function

```
void TCompilePipelineStateTaskBase::CompilePSO()
```

AST · строки 3713–3798

```
3715 Вызывает LLM_SCOPE(ELLMTag::PSO)
3716 Объявляет — FTaskTagScope Scope(GetDesiredThread() == ENamedThreads::RHIThread ? ETaskTag::EParallelRhiThread : ETaskTag::EParallelRenderingThread);
3718 Ветка препроцессора — #if WITH_RHI_BREADCRUMBS
3719   Если (PSOCompilationDebugData.BreadcrumbNode)
3721     Вызывает FRHIBreadcrumbNode::WalkInRange( PSOCompilationDebugData.BreadcrumbNode, PSOCompilationDebugData.BreadcrumbRoot )
3728 Объявляет — bool bRestoreThreadPriority = false;
3729 Если (Initializer.bPSOPrecache)
3732   Записывает в PSOPrecachePriority значение PSOPrecachePriority != EPSOPrecachePriority::NotSet ? PSOPrecachePriority : EPSOPrecachePriority::Medium
3733   Вызывает Pipeline->CSVStat.SetInFlightPriority(PSOPrecachePriority)
3735   Если (GPSOPrecacheBoostThreadPriorityForHighestPriorityRequests > 0 && PSOPrecachePriority == EPSOPrecachePriority::Highest)
3737     Вызывает FPlatformProcess::SetThreadPriority(TPri_AboveNormal)
3738     Записывает в bRestoreThreadPriority значение true
3742 Объявляет — const TCHAR* PSOPrecacheResultScopeString = nullptr;
3743 Выбор ветви — switch (PSOPrecacheResult)
3745   Ветка EPSOPrecacheResult::Unknown
3745     Записывает в PSOPrecacheResultScopeString значение TEXT("PSOPrecache: Unknown")
3745     Выходит из ближайшего цикла или switch — break;
3746   Ветка EPSOPrecacheResult::Active
3746     Записывает в PSOPrecacheResultScopeString значение TEXT("PSOPrecache: Precaching")
3746     Выходит из ближайшего цикла или switch — break;
3747   Ветка EPSOPrecacheResult::Complete
3747     Записывает в PSOPrecacheResultScopeString значение TEXT("PSOPrecache: Precached")
3747     Выходит из ближайшего цикла или switch — break;
3748   Ветка EPSOPrecacheResult::Missed
3748     Записывает в PSOPrecacheResultScopeString значение TEXT("PSOPrecache: Missed")
3748     Выходит из ближайшего цикла или switch — break;
3749   Ветка EPSOPrecacheResult::TooLate
3749     Записывает в PSOPrecacheResultScopeString значение TEXT("PSOPrecache: Too Late")
3749     Выходит из ближайшего цикла или switch — break;
3750   Ветка EPSOPrecacheResult::NotSupported
3750     Записывает в PSOPrecacheResultScopeString значение TEXT("PSOPrecache: Not Supported")
3750     Выходит из ближайшего цикла или switch — break;
3751   Ветка EPSOPrecacheResult::Untracked
3751     Записывает в PSOPrecacheResultScopeString значение TEXT("PSOPrecache: Untracked")
3751     Выходит из ближайшего цикла или switch — break;
3754 Объявляет — const TCHAR* PSOPrecachePriorityScopeString = nullptr;
3755 Если (Initializer.bPSOPrecache)
3757   Выбор ветви — switch (PSOPrecachePriority)
3759     Ветка EPSOPrecachePriority::Low
3759       Записывает в PSOPrecachePriorityScopeString значение TEXT("Priority: Low")
3759       Выходит из ближайшего цикла или switch — break;
3760     Ветка EPSOPrecachePriority::Medium
3760       Записывает в PSOPrecachePriorityScopeString значение TEXT("Priority: Medium")
3760       Выходит из ближайшего цикла или switch — break;
3761     Ветка EPSOPrecachePriority::High
3761       Записывает в PSOPrecachePriorityScopeString значение TEXT("Priority: High")
3761       Выходит из ближайшего цикла или switch — break;
3762     Ветка EPSOPrecachePriority::Highest
3762       Записывает в PSOPrecachePriorityScopeString значение TEXT("Priority: Highest")
3762       Выходит из ближайшего цикла или switch — break;
3763     Ветка default
3763       Вызывает checkNoEntry()
3763       Записывает в PSOPrecachePriorityScopeString значение TEXT("Priority: Unknown")
3763       Выходит из ближайшего цикла или switch — break;
3767 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(PSOPrecacheResultScopeString)
3768 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT_CONDITIONAL(PSOPrecachePriorityScopeString, PSOPrecachePriorityScopeString != nullptr)
3770 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT_CONDITIONAL(PSOCompilationDebugData.PassName, PSOCompilationDebugData.PassName != nullptr)
3771 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT_CONDITIONAL(*PSOCompilationDebugData.ResourceName, !PSOCompilationDebugData.ResourceName.IsEmpty())
3773 Вызывает static_cast<TCompilePipelineStateTaskDerived*>(this)->CompilePSOInternal()
3776 Ветка препроцессора — #if WITH_RHI_BREADCRUMBS
3777   Если (PSOCompilationDebugData.BreadcrumbNode)
3779     Вызывает FRHIBreadcrumbNode::WalkOutRange( PSOCompilationDebugData.BreadcrumbNode, PSOCompilationDebugData.BreadcrumbRoot )
3787 Если (ensure(Pipeline->GetCompletionEvent()))
3789   Вызывает Pipeline->GetCompletionEvent()->DispatchSubsequents()
3791   Записывает в Pipeline значение nullptr
3794 Если (bRestoreThreadPriority)
3796   Вызывает FPlatformProcess::SetThreadPriority((EThreadPriority)GPSOPrecompileThreadPoolThreadPriority)
```

<a id="sym-1513843"></a>

## TCompilePipelineStateTaskBase::GetStatId

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 3800 · function

```
TStatId TCompilePipelineStateTaskBase::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FCompilePipelineStateTask, STATGROUP_TaskGraphTasks. Сам вызов записан как отдельная инструкция.

AST · строки 3800–3803

```
3802 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FCompilePipelineStateTask, STATGROUP_TaskGraphTasks)
```

<a id="sym-1513844"></a>

## TCompilePipelineStateTaskBase::GetDesiredThread

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 3805 · function

```
ENamedThreads::Type TCompilePipelineStateTaskBase::GetDesiredThread()
```

AST · строки 3805–3814

```
3807 Объявляет — ENamedThreads::Type DesiredThread = GRunPSOCreateTasksOnRHIT && IsRunningRHIInSeparateThread() && bInImmediateCmdList ? ENamedThreads::RHIThread : CPrio_FCompilePipelineStateTask.Get();
3813 Возвращает (PLATFORM_MAC || PSOPrecacheResult == EPSOPrecacheResult::Active || (Pipeline && Pipeline->IsCompute() && Initializer.bFromPSOFileCache)) ? ENamedThreads::AnyBackgroundThreadNormalTask : DesiredThread
```

<a id="sym-1513845"></a>

## FCompileGraphicsPipelineStateTask::FCompileGraphicsPipelineStateTask

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 3820 · function

```
FCompileGraphicsPipelineStateTask::FCompileGraphicsPipelineStateTask(FPipelineStateAsync * InPipeline,const FGraphicsPipelineStateInitializer & InInitializer,EPSOPrecacheResult InPSOPrecacheResult,bool InbPrecachedPSOMarkedUsed,bool InbInImmediateCmdList,const FPSOCompilationDebugData & InPSOCompilationDebugData)
```

AST · строки 3820–3881

```
3827 Инициализирует — : TCompilePipelineStateTaskBase(InPipeline, InInitializer, InPSOPrecacheResult, InbPrecachedPSOMarkedUsed, InbInImmediateCmdList, InPSOCompilationDebugData)
3829 Ветка препроцессора — #if PLATFORM_WINDOWS
3830   Объявляет — auto MarkInUseByPSOCompilation = [](FRHIShader* Shader) { if (Shader) { Shader->SetInUseByPSOCompilation(true); } };
3837   Вызывает MarkInUseByPSOCompilation(Initializer.BoundShaderState.GetMeshShader())
3838   Вызывает MarkInUseByPSOCompilation(Initializer.BoundShaderState.GetAmplificationShader())
3839   Вызывает MarkInUseByPSOCompilation(Initializer.BoundShaderState.VertexShaderRHI)
3840   Вызывает MarkInUseByPSOCompilation(Initializer.BoundShaderState.PixelShaderRHI)
3841   Вызывает MarkInUseByPSOCompilation(Initializer.BoundShaderState.GetGeometryShader())
3842   Вызывает MarkInUseByPSOCompilation(Initializer.BoundShaderState.GetMeshShader())
3845 Если (Initializer.BoundShaderState.GetMeshShader())
3847   Вызывает Initializer.BoundShaderState.GetMeshShader()->AddRef()
3849 Если (Initializer.BoundShaderState.GetAmplificationShader())
3851   Вызывает Initializer.BoundShaderState.GetAmplificationShader()->AddRef()
3853 Если (Initializer.BoundShaderState.VertexDeclarationRHI)
3855   Вызывает Initializer.BoundShaderState.VertexDeclarationRHI->AddRef()
3857 Если (Initializer.BoundShaderState.VertexShaderRHI)
3859   Вызывает Initializer.BoundShaderState.VertexShaderRHI->AddRef()
3861 Если (Initializer.BoundShaderState.PixelShaderRHI)
3863   Вызывает Initializer.BoundShaderState.PixelShaderRHI->AddRef()
3865 Если (Initializer.BoundShaderState.GetGeometryShader())
3867   Вызывает Initializer.BoundShaderState.GetGeometryShader()->AddRef()
3869 Если (Initializer.BlendState)
3871   Вызывает Initializer.BlendState->AddRef()
3873 Если (Initializer.RasterizerState)
3875   Вызывает Initializer.RasterizerState->AddRef()
3877 Если (Initializer.DepthStencilState)
3879   Вызывает Initializer.DepthStencilState->AddRef()
```

<a id="sym-1513846"></a>

## FCompileGraphicsPipelineStateTask::FCompileGraphicsPipelineStateTask::__anon100c04300a02

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 3831 · function

```
FCompileGraphicsPipelineStateTask::FCompileGraphicsPipelineStateTask::__anon100c04300a02(FRHIShader* Shader)
```

Лямбда AST · строки 3831–3836

```
3830 Захват лямбды — []
3832 Если (Shader)
3834   Вызывает Shader->SetInUseByPSOCompilation(true)
```

<a id="sym-1513847"></a>

## FCompileGraphicsPipelineStateTask::CompilePSOInternal

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 3883 · function

```
void FCompileGraphicsPipelineStateTask::CompilePSOInternal()
```

AST · строки 3883–4002

```
3885 Объявляет — bool bSkipCreation = false;
3886 Если (GRHISupportsMeshShadersTier0)
3888   Если (!Initializer.BoundShaderState.VertexShaderRHI && !Initializer.BoundShaderState.GetMeshShader())
3890     Вызывает UE_LOGF(LogRHI, Error, "Tried to create a Gfx Pipeline State without Vertex or Mesh Shader")
3891     Записывает в bSkipCreation значение true
3894 Иначе
3896   Если (Initializer.BoundShaderState.GetMeshShader())
3898     Вызывает UE_LOGF(LogRHI, Error, "Tried to create a Gfx Pipeline State with Mesh Shader on hardware without mesh shader support.")
3899     Записывает в bSkipCreation значение true
3902   Если (!Initializer.BoundShaderState.VertexShaderRHI)
3904     Вызывает UE_LOGF(LogRHI, Error, "Tried to create a Gfx Pipeline State without Vertex Shader")
3905     Записывает в bSkipCreation значение true
3909 Объявляет — const bool bAbortPSOCompileDueToShutdown = IsEngineExitRequested() && Initializer.bPSOPrecache;
3910 Если (bAbortPSOCompileDueToShutdown)
3912   Вызывает UE_LOGF(LogRHI, Verbose, "Skipping a precache compile due to engine shutdown.")
3913   Записывает в bSkipCreation значение true
3916 Если (Initializer.bPSOPrecache)
3918   Записывает в Initializer.PrecacheCompileType значение (uint32)GetPSOCompileTypeFromPrecachePriority(PSOPrecachePriority)
3921 Объявляет — FGraphicsPipelineState* GfxPipeline = static_cast<FGraphicsPipelineState*>(Pipeline);
3923 Объявляет — uint64 StartTime = FPlatformTime::Cycles64();
3924 Записывает в GfxPipeline->RHIPipeline значение bSkipCreation ? nullptr : RHICreateGraphicsPipelineState(Initializer)
3925 Объявляет — uint64 PSOCompilationTime = CheckAndUpdateHitchCountStat(FPSOPrecacheRequestID::EType::Graphics, !IsPrecachedPSO(Initializer), PSOCompilationDebugData, StartTime, PSOPrecacheResult);
3927 Если (GfxPipeline->RHIPipeline)
3929   Записывает в GfxPipeline->SortKey значение GfxPipeline->RHIPipeline->GetSortKey()
3931 Иначе
3931   Если (!bAbortPSOCompileDueToShutdown)
3933     Вызывает HandlePipelineCreationFailure(Initializer)
3937 Если (Initializer.bPSOPrecache)
3939   Вызывает GPrecacheGraphicsPipelineCache->PrecacheFinished(Initializer, GfxPipeline->RHIPipeline != nullptr, PSOCompilationTime)
3941 Иначе
3941   Если (bPrecachedPSOMarkedUsed)
3943     Если (Initializer.StatePrecachePSOHash == 0)
3945       Записывает в Initializer.StatePrecachePSOHash значение RHIComputeStatePrecachePSOHash(Initializer)
3947     Вызывает GPrecacheGraphicsPipelineCache->MarkPSOAsUsed(Initializer)
3950 Ветка препроцессора — #if PLATFORM_WINDOWS
3951   Объявляет — auto MarkUnusedByPSOCompilation = [](FRHIShader* Shader) { if (Shader) { Shader->SetInUseByPSOCompilation(false); } };
3958   Вызывает MarkUnusedByPSOCompilation(Initializer.BoundShaderState.GetMeshShader())
3959   Вызывает MarkUnusedByPSOCompilation(Initializer.BoundShaderState.GetAmplificationShader())
3960   Вызывает MarkUnusedByPSOCompilation(Initializer.BoundShaderState.VertexShaderRHI)
3961   Вызывает MarkUnusedByPSOCompilation(Initializer.BoundShaderState.PixelShaderRHI)
3962   Вызывает MarkUnusedByPSOCompilation(Initializer.BoundShaderState.GetGeometryShader())
3963   Вызывает MarkUnusedByPSOCompilation(Initializer.BoundShaderState.GetMeshShader())
3966 Если (Initializer.BoundShaderState.GetMeshShader())
3968   Вызывает Initializer.BoundShaderState.GetMeshShader()->Release()
3970 Если (Initializer.BoundShaderState.GetAmplificationShader())
3972   Вызывает Initializer.BoundShaderState.GetAmplificationShader()->Release()
3974 Если (Initializer.BoundShaderState.VertexDeclarationRHI)
3976   Вызывает Initializer.BoundShaderState.VertexDeclarationRHI->Release()
3978 Если (Initializer.BoundShaderState.VertexShaderRHI)
3980   Вызывает Initializer.BoundShaderState.VertexShaderRHI->Release()
3982 Если (Initializer.BoundShaderState.PixelShaderRHI)
3984   Вызывает Initializer.BoundShaderState.PixelShaderRHI->Release()
3986 Если (Initializer.BoundShaderState.GetGeometryShader())
3988   Вызывает Initializer.BoundShaderState.GetGeometryShader()->Release()
3990 Если (Initializer.BlendState)
3992   Вызывает Initializer.BlendState->Release()
3994 Если (Initializer.RasterizerState)
3996   Вызывает Initializer.RasterizerState->Release()
3998 Если (Initializer.DepthStencilState)
4000   Вызывает Initializer.DepthStencilState->Release()
```

<a id="sym-1513848"></a>

## FCompileGraphicsPipelineStateTask::CompilePSOInternal::__anon100c04300b02

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 3952 · function

```
FCompileGraphicsPipelineStateTask::CompilePSOInternal::__anon100c04300b02(FRHIShader* Shader)
```

Лямбда AST · строки 3952–3957

```
3951 Захват лямбды — []
3953 Если (Shader)
3955   Вызывает Shader->SetInUseByPSOCompilation(false)
```

<a id="sym-1513849"></a>

## FCompileComputePipelineStateTask::FCompileComputePipelineStateTask

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 4008 · function

```
FCompileComputePipelineStateTask::FCompileComputePipelineStateTask(FPipelineStateAsync * InPipeline,const FComputePipelineStateInitializer & InInitializer,EPSOPrecacheResult InPSOPrecacheResult,bool InbPrecachedPSOMarkedUsed,bool InbInImmediateCmdList,const FPSOCompilationDebugData & InPSOCompilationDebugData)
```

AST · строки 4008–4020

```
4015 Инициализирует — : TCompilePipelineStateTaskBase(InPipeline, InInitializer, InPSOPrecacheResult, InbPrecachedPSOMarkedUsed, InbInImmediateCmdList, InPSOCompilationDebugData)
4017 Ветка препроцессора — #if PLATFORM_WINDOWS
4018   Вызывает InInitializer.ComputeShader->SetInUseByPSOCompilation(true)
```

<a id="sym-1513850"></a>

## FCompileComputePipelineStateTask::CompilePSOInternal

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 4022 · function

```
void FCompileComputePipelineStateTask::CompilePSOInternal()
```

AST · строки 4022–4050

```
4024 Объявляет — FComputePipelineState* ComputePipeline = static_cast<FComputePipelineState*>(Pipeline);
4026 Объявляет — uint64 StartTime = FPlatformTime::Cycles64();
4029 Записывает в ComputePipeline->RHIPipeline значение RHICreateComputePipelineState(Initializer)
4030 Объявляет — uint64 PSOCompilationTime = CheckAndUpdateHitchCountStat(FPSOPrecacheRequestID::EType::Compute, !IsPrecachedPSO(Initializer), PSOCompilationDebugData, StartTime, PSOPrecacheResult);
4032 Если (!ComputePipeline->RHIPipeline)
4034   Вызывает HandlePipelineCreationFailure(Initializer)
4037 Если (Initializer.bPSOPrecache)
4039   Объявляет — bool bCSValid = ComputePipeline->RHIPipeline != nullptr && ComputePipeline->RHIPipeline->IsValid();
4040   Вызывает GPrecacheComputePipelineCache->PrecacheFinished(Initializer, bCSValid, PSOCompilationTime)
4042 Иначе
4042   Если (bPrecachedPSOMarkedUsed)
4044     Вызывает GPrecacheComputePipelineCache->MarkPSOAsUsed(Initializer)
4047 Ветка препроцессора — #if PLATFORM_WINDOWS
4048   Вызывает Initializer.ComputeShader->SetInUseByPSOCompilation(false)
```

<a id="sym-1513851"></a>

## PipelineStateCache::ReportFrameHitchToCSV

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 4053 · function

```
void PipelineStateCache::ReportFrameHitchToCSV()
```

Выполняет присваивание ReportFrameHitchThisFrame из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 4053–4056

```
4055 Записывает в ReportFrameHitchThisFrame значение true
```

<a id="sym-1513852"></a>

## PipelineStateCache::FlushResources

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 4061 · function

```
void PipelineStateCache::FlushResources()
```

AST · строки 4061–4145

```
4063 Вызывает check(IsInRenderingThread())
4065 Объявляет — static double LastEvictionTime = FPlatformTime::Seconds();
4066 Объявляет — double CurrentTime = FPlatformTime::Seconds();
4068 Ветка препроцессора — #if PSO_DO_CACHE_EVICT_EACH_FRAME
4069   Записывает в LastEvictionTime значение 0
4074 Объявляет — int32 EvictionPeriod = CVarPSOEvictionTime.GetValueOnAnyThread();
4075 Объявляет — bool bDiscardAndSwap = !(EvictionPeriod == 0 || CurrentTime - LastEvictionTime < EvictionPeriod);
4076 Если (bDiscardAndSwap)
4078   Записывает в LastEvictionTime значение CurrentTime
4081 Вызывает GComputePipelineCache.FlushResources(bDiscardAndSwap)
4082 Вызывает GWorkGraphPipelineCache.FlushResources(bDiscardAndSwap)
4083 Вызывает GGraphicsPipelineCache.FlushResources(bDiscardAndSwap)
4085 Вызывает check(GPrecacheGraphicsPipelineCache && GPrecacheComputePipelineCache)
4086 Вызывает GPrecacheGraphicsPipelineCache->SetMaxInMemoryPSOs(GPSOPrecacheKeepInMemoryGraphicsMaxNum)
4087 Вызывает GPrecacheComputePipelineCache->SetMaxInMemoryPSOs(GPSOPrecacheKeepInMemoryComputeMaxNum)
4088 Вызывает GPrecacheGraphicsPipelineCache->ProcessDelayedCleanup()
4089 Вызывает GPrecacheComputePipelineCache->ProcessDelayedCleanup()
4091 Вызывает FPipelineFileCacheManager::BroadcastNewPSOsDelegate()
4094 Объявляет — int32 NumMissesThisFrame = GraphicsPipelineCacheMisses.Load(EMemoryOrder::Relaxed);
4095 Объявляет — int32 NumMissesLastFrame = GraphicsPipelineCacheMissesHistory.Num() >= 2 ? GraphicsPipelineCacheMissesHistory[1] : 0;
4096 Вызывает CSV_CUSTOM_STAT(PSO, PSOMisses, NumMissesThisFrame, ECsvCustomStatOp::Set)
4099 Если (!ReportFrameHitchThisFrame)
4101   Записывает в NumMissesThisFrame значение -1
4102   Записывает в NumMissesLastFrame значение -1
4104 Вызывает CSV_CUSTOM_STAT(PSO, PSOMissesOnHitch, NumMissesThisFrame, ECsvCustomStatOp::Set)
4105 Вызывает CSV_CUSTOM_STAT(PSO, PSOPrevFrameMissesOnHitch, NumMissesLastFrame, ECsvCustomStatOp::Set)
4109 Объявляет — int32 NumMissesThisFrame = ComputePipelineCacheMisses.Load(EMemoryOrder::Relaxed);
4110 Объявляет — int32 NumMissesLastFrame = ComputePipelineCacheMissesHistory.Num() >= 2 ? ComputePipelineCacheMissesHistory[1] : 0;
4111 Вызывает CSV_CUSTOM_STAT(PSO, PSOComputeMisses, NumMissesThisFrame, ECsvCustomStatOp::Set)
4114 Если (!ReportFrameHitchThisFrame)
4116   Записывает в NumMissesThisFrame значение -1
4117   Записывает в NumMissesLastFrame значение -1
4119 Вызывает CSV_CUSTOM_STAT(PSO, PSOComputeMissesOnHitch, NumMissesThisFrame, ECsvCustomStatOp::Set)
4120 Вызывает CSV_CUSTOM_STAT(PSO, PSOComputePrevFrameMissesOnHitch, NumMissesLastFrame, ECsvCustomStatOp::Set)
4122 Записывает в ReportFrameHitchThisFrame значение false
4124 Вызывает GraphicsPipelineCacheMissesHistory.Insert(GraphicsPipelineCacheMisses, 0)
4125 Вызывает GraphicsPipelineCacheMissesHistory.SetNum(PSO_MISS_FRAME_HISTORY_SIZE)
4126 Вызывает ComputePipelineCacheMissesHistory.Insert(ComputePipelineCacheMisses, 0)
4127 Вызывает ComputePipelineCacheMissesHistory.SetNum(PSO_MISS_FRAME_HISTORY_SIZE)
4128 Записывает в GraphicsPipelineCacheMisses значение 0
4129 Записывает в ComputePipelineCacheMisses значение 0
4131 Ветка препроцессора — #if PSO_TRACK_CACHE_STATS
4132   Вызывает DumpPipelineCacheStats()
4134   Объявляет — int32 ReleasedComputeEntries = GComputePipelineCache.NumReleasedEntries();
4135   Объявляет — int32 ReleasedGraphicsEntries = GGraphicsPipelineCache.NumReleasedEntries();
4136   Объявляет — int32 ReleasedWorkGraphEntries = GWorkGraphPipelineCache.NumReleasedEntries();
4138   Если (ReleasedComputeEntries > 0 || ReleasedGraphicsEntries > 0 || ReleasedWorkGraphEntries > 0)
4140     Вызывает UE_LOGF(LogRHI, Log, "Cleared state cache in %.02f ms. %d ComputeEntries, %d GraphicsEntries, %d WorkGraphEntries" , (FPlatformTime::Seconds() - CurrentTime) / 1000 , ReleasedComputeEntries, ReleasedGraphicsEntries, ReleasedWorkGraphEntries)
```

<a id="sym-1513853"></a>

## IsAsyncCompilationAllowed

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 4147 · function

```
bool IsAsyncCompilationAllowed(FRHIComputeCommandList & RHICmdList,bool bIsPrecompileRequest)
```

AST · строки 4147–4158

```
4149 Объявляет — const EPSOCompileAsyncMode PSOCompileAsyncMode = (EPSOCompileAsyncMode)GCVarAsyncPipelineCompile.GetValueOnAnyThread();
4151 Объявляет — const bool bCVarAllowsAsyncCreate = PSOCompileAsyncMode == EPSOCompileAsyncMode::All || (PSOCompileAsyncMode == EPSOCompileAsyncMode::Precompile && bIsPrecompileRequest) || (PSOCompileAsyncMode == EPSOCompileAsyncMode::NonPrecompiled && !bIsPrecompileRequest);
4155 Возвращает GRHISupportsAsyncPipelinePrecompile && FDataDrivenShaderPlatformInfo::GetSupportsAsyncPipelineCompilation(GMaxRHIShaderPlatform) && bCVarAllowsAsyncCreate && !RHICmdList.Bypass() && (IsRunningRHIInSeparateThread() && !IsInRHIThread()) && !RHICmdList.IsRecursive()
```

<a id="sym-1513854"></a>

## PipelineStateCache::RetrieveGraphicsPipelineStateSortKey

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 4160 · function

```
uint64 PipelineStateCache::RetrieveGraphicsPipelineStateSortKey(const FGraphicsPipelineState * GraphicsPipelineState)
```

AST · строки 4160–4163

```
4162 Возвращает GraphicsPipelineState != nullptr ? GraphicsPipelineState->SortKey : 0
```

<a id="sym-1513855"></a>

## InternalAsyncCompilePipelineState

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 4166 · function

```
void InternalAsyncCompilePipelineState(const TPipelineInitializer & Initializer,EPSOPrecacheResult PSOPrecacheResult,EPSOPrecachePriority PSOPrecachePriority,bool bPrecachedPSOMarkedUsed,FPipelineStateAsync * CachedState,const FPSOCompilationDebugData & PSOCompilationDebugData,bool bInImmediateCmdList)
```

AST · строки 4166–4193

```
4168 Если (!Initializer.bPSOPrecache || !FPSOPrecacheThreadPool::UsePool())
4170   Вызывает TGraphTask<TCompilePipelineTask>::CreateTask().ConstructAndDispatchWhenReady(CachedState, Initializer, PSOPrecacheResult, bPrecachedPSOMarkedUsed, bInImmediateCmdList, PSOCompilationDebugData)
4172 Иначе
4176   Объявляет — TUniquePtr<TCompilePipelineTask> ThreadPoolTask = MakeUnique<TCompilePipelineTask>(CachedState, Initializer, PSOPrecacheResult, bPrecachedPSOMarkedUsed, bInImmediateCmdList, PSOCompilationDebugData);
4177   Вызывает CachedState->SetPrecompileTask(MakeUnique<FPSOPrecacheAsyncTask>( [ThreadPoolTask = MoveTemp(ThreadPoolTask)](const FPSOPrecacheAsyncTask* ThisTask) { // Convert the task priority to PSO precompile priority. // Update here as the task's priority may have changed since creation. EPSOPrecachePriority TaskPrecachePriority = GetPSOPrecachePriorityFromQueuePri(ThisTask->GetPriority()); ThreadPoolTask->SetPSOPrecachePriority(TaskPrecachePriority); ThreadPoolTask->CompilePSO(); } ))
4188   Вызывает CachedState->CSVStat.SetState(Initializer.bPSOPrecache, CachedState->IsCompute(), PSOPrecachePriority)
4190   Объявляет — EQueuedWorkPriority QueuedWorkPriority = GetQueuedWorkPriorityFromPSOPrecachePriority(PSOPrecachePriority);
4191   Вызывает CachedState->GetPrecompileTask()->StartBackgroundTask(&GPSOPrecacheThreadPool.Get(), QueuedWorkPriority)
```

<a id="sym-1513856"></a>

## InternalAsyncCompilePipelineState::__anon100c04300c02

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 4179 · function

```
InternalAsyncCompilePipelineState::__anon100c04300c02(const FPSOPrecacheAsyncTask* ThisTask)
```

Лямбда AST · строки 4179–4185

```
4178 Захват лямбды — [ThreadPoolTask = MoveTemp(ThreadPoolTask)]
4182 Объявляет — EPSOPrecachePriority TaskPrecachePriority = GetPSOPrecachePriorityFromQueuePri(ThisTask->GetPriority());
4183 Вызывает ThreadPoolTask->SetPSOPrecachePriority(TaskPrecachePriority)
4184 Вызывает ThreadPoolTask->CompilePSO()
```

<a id="sym-1513857"></a>

## InternalCreateComputePipelineState

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 4195 · function

```
void InternalCreateComputePipelineState(const FComputePipelineStateInitializer & Initializer,bool bDoAsyncCompile,EPSOPrecacheResult PSOPrecacheResult,EPSOPrecachePriority PrecachePriority,bool bPrecachedPSOMarkedUsed,FComputePipelineState * CachedState,const FPSOCompilationDebugData & PSOCompilationDebugData,bool bInImmediateCmdList)
```

AST · строки 4195–4226

```
4197 Вызывает check(!Initializer.ComputeShader->HasSpecializationConstants() || !Initializer.SpecializationConstants.IsEmpty())
4198 Объявляет — FGraphEventRef GraphEvent = CachedState->GetCompletionEvent();
4201 Если (bDoAsyncCompile)
4203   Вызывает check(GraphEvent != nullptr)
4204   Вызывает InternalAsyncCompilePipelineState<FCompileComputePipelineStateTask, FComputePipelineStateInitializer>(Initializer, PSOPrecacheResult, PrecachePriority, bPrecachedPSOMarkedUsed, CachedState, PSOCompilationDebugData, bInImmediateCmdList)
4206 Иначе
4208   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT_CONDITIONAL(PSOCompilationDebugData.PassName, PSOCompilationDebugData.PassName != nullptr)
4209   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT_CONDITIONAL(*PSOCompilationDebugData.ResourceName, !PSOCompilationDebugData.ResourceName.IsEmpty())
4211   Вызывает check(GraphEvent == nullptr)
4212   Объявляет — uint64 StartTime = FPlatformTime::Cycles64();
4213   Записывает в CachedState->RHIPipeline значение RHICreateComputePipelineState(Initializer)
4214   Объявляет — uint64 PSOCompilationTime = CheckAndUpdateHitchCountStat(FPSOPrecacheRequestID::EType::Compute, !IsPrecachedPSO(Initializer), PSOCompilationDebugData, StartTime, PSOPrecacheResult);
4216   Если (Initializer.bPSOPrecache)
4218     Вызывает GPrecacheComputePipelineCache->PrecacheFinished(Initializer, CachedState->RHIPipeline != nullptr, PSOCompilationTime)
4221   Если (!CachedState->RHIPipeline)
4223     Вызывает HandlePipelineCreationFailure(Initializer)
```

<a id="sym-1513858"></a>

## PipelineStateCache::GetAndOrCreateComputePipelineState

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 4228 · function

```
FComputePipelineState * PipelineStateCache::GetAndOrCreateComputePipelineState(FRHIComputeCommandList & RHICmdList,const FComputePipelineStateInitializer & ComputeInitializer)
```

AST · строки 4228–4323

```
4230 Вызывает LLM_SCOPE(ELLMTag::PSO)
4232 Объявляет — FComputePipelineState* OutCachedState = nullptr;
4234 Объявляет — bool bWasFound = GComputePipelineCache.Find(ComputeInitializer, OutCachedState);
4235 Объявляет — bool DoAsyncCompile = IsAsyncCompilationAllowed(RHICmdList, ComputeInitializer.bFromPSOFileCache);
4237 Если (bWasFound == false)
4239   Объявляет — EPSOPrecacheResult PSOPrecacheResult = EPSOPrecacheResult::Unknown;
4240   Объявляет — bool bFromInMemoryPSOCache = false;
4241   Объявляет — bool bPrecachedPSOMarkedUsed = false;
4242   Если (IsPSOPrecachingEnabled())
4244     Если (ShouldTrackUsedPrecachedPSOs())
4246       Записывает в PSOPrecacheResult значение GPrecacheComputePipelineCache->GetPrecachingStateAndMarkUsed(ComputeInitializer, bPrecachedPSOMarkedUsed)
4248     Иначе
4250       Объявляет — EPSOPrecacheInMemoryMode InMemoryMode = EPSOPrecacheInMemoryMode::Uncached;
4251       Записывает в PSOPrecacheResult значение GPrecacheComputePipelineCache->GetPrecachingStateAndInMemoryMode(ComputeInitializer, InMemoryMode)
4252       Записывает в bFromInMemoryPSOCache значение InMemoryMode == EPSOPrecacheInMemoryMode::Cached
4257   Объявляет — FPipelineStateStats* Stats = nullptr;
4258   Вызывает FPipelineFileCacheManager::CacheComputePSO(GetTypeHash(ComputeInitializer), ComputeInitializer, PSOPrecacheResult, &Stats)
4261   Объявляет — bool bRuntimePSO = true;
4262   Записывает в OutCachedState значение new FComputePipelineState(ComputeInitializer.ComputeShader, bRuntimePSO, bFromInMemoryPSOCache)
4263   Записывает в OutCachedState->Stats значение Stats
4264   Если (DoAsyncCompile)
4266     Вызывает OutCachedState->SetCompletionEvent(FGraphEvent::CreateGraphEvent())
4269   Если (!ComputeInitializer.bFromPSOFileCache)
4271     Операция — ++ComputePipelineCacheMisses
4275   Если (PSOPrecacheResult == EPSOPrecacheResult::Active)
4277     Записывает в PSOPrecacheResult значение EPSOPrecacheResult::TooLate
4280   Объявляет — FPSOCompilationDebugData PSOCompilationDebugData;
4281   Ветка препроцессора — #if WITH_RHI_BREADCRUMBS
4282     Если (DoAsyncCompile && !ComputeInitializer.bFromPSOFileCache)
4284       Записывает в PSOCompilationDebugData.BreadcrumbRoot значение FRHIBreadcrumbNode::GetNonNullRoot(RHICmdList.GetCurrentBreadcrumbRef())
4285       Записывает в PSOCompilationDebugData.BreadcrumbNode значение PSOCompilationDebugData.BreadcrumbRoot ? RHICmdList.GetCurrentBreadcrumbRef() : nullptr
4290       Если (PSOCompilationDebugData.BreadcrumbNode)
4292         Записывает в PSOCompilationDebugData.BreadcrumbNodeAllocator значение PSOCompilationDebugData.BreadcrumbNode->Allocator->AsShared()
4297   Объявляет — FGraphEventRef GraphEvent = OutCachedState->GetCompletionEvent();
4298   Вызывает InternalCreateComputePipelineState(ComputeInitializer, DoAsyncCompile, PSOPrecacheResult, EPSOPrecachePriority::Medium, bPrecachedPSOMarkedUsed, OutCachedState, PSOCompilationDebugData, RHICmdList.IsImmediate())
4301   Если (GraphEvent.IsValid() && !ComputeInitializer.bFromPSOFileCache)
4303     Вызывает check(DoAsyncCompile)
4304     Вызывает RHICmdList.AddDispatchPrerequisite(GraphEvent)
4307   Вызывает GComputePipelineCache.Add(ComputeInitializer, OutCachedState)
4309 Иначе
4311   Если (!ComputeInitializer.bFromPSOFileCache && !OutCachedState->IsComplete())
4313     Вызывает RHICmdList.AddDispatchPrerequisite(OutCachedState->GetCompletionEvent())
4316   Ветка препроцессора — #if PSO_TRACK_CACHE_STATS
4317     Вызывает OutCachedState->AddHit()
4322 Возвращает OutCachedState
```

<a id="sym-1513859"></a>

## ValidateWorkGraphPipelineStateInitializer

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 4325 · function

```
void ValidateWorkGraphPipelineStateInitializer(const FWorkGraphPipelineStateInitializer & Initializer)
```

AST · строки 4325–4328

```
4327 Вызывает check(Initializer.GetShaderTable().Num() > 0)
```

<a id="sym-1513860"></a>

## FWorkGraphPipelineStateInitializer::ComputeGraphicsPSOTableHash

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 4330 · function

```
uint64 FWorkGraphPipelineStateInitializer::ComputeGraphicsPSOTableHash(const TArrayView<FGraphicsPipelineStateInitializer const * > & InGraphicsPSOTable,uint64 InitialHash)
```

AST · строки 4330–4351

```
4332 Объявляет — uint64 CombinedHash = InitialHash;
4333 Перебор — for (FGraphicsPipelineStateInitializer const* GraphicsPSO : InGraphicsPSOTable)
4335   Объявляет — uint32 GraphicsPSOHash = 0;
4336   Если (GraphicsPSO != nullptr)
4338     Записывает в GraphicsPSOHash значение GetTypeHash(GraphicsPSO->BoundShaderState)
4339     Записывает в GraphicsPSOHash значение HashCombineFast(GraphicsPSOHash, GetTypeHash(GraphicsPSO->RasterizerState))
4340     Записывает в GraphicsPSOHash значение HashCombineFast(GraphicsPSOHash, GetTypeHash(GraphicsPSO->DepthStencilState))
4341     Записывает в GraphicsPSOHash значение HashCombineFast(GraphicsPSOHash, GetTypeHash(GraphicsPSO->PrimitiveType))
4342     Записывает в GraphicsPSOHash значение HashCombineFast(GraphicsPSOHash, GetTypeHash(GraphicsPSO->RenderTargetsEnabled))
4343     Записывает в GraphicsPSOHash значение HashCombineFast(GraphicsPSOHash, GetTypeHash(GraphicsPSO->RenderTargetFormats))
4344     Записывает в GraphicsPSOHash значение HashCombineFast(GraphicsPSOHash, GetTypeHash(GraphicsPSO->DepthStencilTargetFormat))
4348   Обновляет CombinedHash операцией ^= с (uint64)GraphicsPSOHash + 0x9e3779b97f4a7c15ull + (CombinedHash << 12) + (CombinedHash >> 4)
4350 Возвращает CombinedHash
```

<a id="sym-1513861"></a>

## PipelineStateCache::GetAndOrCreateWorkGraphPipelineState

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 4353 · function

```
FWorkGraphPipelineState * PipelineStateCache::GetAndOrCreateWorkGraphPipelineState(FRHIComputeCommandList & RHICmdList,const FWorkGraphPipelineStateInitializer & Initializer)
```

AST · строки 4353–4375

```
4355 Вызывает LLM_SCOPE(ELLMTag::PSO)
4356 Вызывает ValidateWorkGraphPipelineStateInitializer(Initializer)
4358 Объявляет — FWorkGraphPipelineState* OutCachedState = nullptr;
4359 Объявляет — bool bWasFound = GWorkGraphPipelineCache.Find(Initializer, OutCachedState);
4361 Если (!bWasFound)
4363   Записывает в OutCachedState значение new FWorkGraphPipelineState(Initializer.GetShaderTable()[0])
4364   Записывает в OutCachedState->RHIPipeline значение RHICreateWorkGraphPipelineState(Initializer)
4365   Вызывает GWorkGraphPipelineCache.Add(Initializer, OutCachedState)
4367 Иначе
4369   Ветка препроцессора — #if PSO_TRACK_CACHE_STATS
4370     Вызывает OutCachedState->AddHit()
4374 Возвращает OutCachedState
```

<a id="sym-1513862"></a>

## FCompileRayTracingPipelineStateTask::UE_NONCOPYABLE

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 4383 · prototype

```
FCompileRayTracingPipelineStateTask::UE_NONCOPYABLE(FCompileRayTracingPipelineStateTask)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-1513863"></a>

## FCompileRayTracingPipelineStateTask::FCompileRayTracingPipelineStateTask

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 4390 · function

```
FCompileRayTracingPipelineStateTask::FCompileRayTracingPipelineStateTask(FPipelineStateSync * InPipeline,const FRayTracingPipelineStateInitializer & InInitializer,bool bInBackgroundTask)
```

AST · строки 4390–4417

```
4391 Инициализирует — : Pipeline(InPipeline) , Initializer(InInitializer) , bBackgroundTask(bInBackgroundTask)
4395 Записывает в Initializer.bBackgroundCompilation значение bBackgroundTask
4399 Записывает в RayGenTable значение CopyShaderTable(InInitializer.GetRayGenTable())
4400 Записывает в MissTable значение CopyShaderTable(InInitializer.GetMissTable())
4401 Записывает в HitGroupTable значение CopyShaderTable(InInitializer.GetHitGroupTable())
4402 Записывает в CallableTable значение CopyShaderTable(InInitializer.GetCallableTable())
4406 Вызывает Initializer.SetRayGenShaderTable(RayGenTable, InInitializer.GetRayGenHash())
4407 Вызывает Initializer.SetMissShaderTable(MissTable, InInitializer.GetRayMissHash())
4408 Вызывает Initializer.SetHitGroupTable(HitGroupTable, InInitializer.GetHitGroupHash())
4409 Вызывает Initializer.SetCallableTable(CallableTable, InInitializer.GetCallableHash())
4412 Если (InInitializer.ShaderBindingLayout)
4414   Записывает в ShaderBindingLayout значение *InInitializer.ShaderBindingLayout
4415   Записывает в Initializer.ShaderBindingLayout значение &ShaderBindingLayout
```

<a id="sym-1513864"></a>

## FCompileRayTracingPipelineStateTask::GetSubsequentsMode

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 4419 · function

```
ESubsequentsMode::Type FCompileRayTracingPipelineStateTask::GetSubsequentsMode()
```

AST · строки 4419–4419

```
4419 Возвращает ESubsequentsMode::TrackSubsequents
```

<a id="sym-1513865"></a>

## FCompileRayTracingPipelineStateTask::DoTask

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 4421 · function

```
void FCompileRayTracingPipelineStateTask::DoTask(ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

AST · строки 4421–4435

```
4423 Объявляет — FRayTracingPipelineState* RayTracingPipeline = static_cast<FRayTracingPipelineState*>(Pipeline);
4424 Вызывает check(!RayTracingPipeline->RHIPipeline.IsValid())
4425 Записывает в RayTracingPipeline->RHIPipeline значение RHICreateRayTracingPipelineState(Initializer)
4429 Вызывает ReleaseShaders(CallableTable)
4430 Вызывает ReleaseShaders(HitGroupTable)
4431 Вызывает ReleaseShaders(MissTable)
4432 Вызывает ReleaseShaders(RayGenTable)
4434 Записывает в Initializer значение FRayTracingPipelineStateInitializer()
```

<a id="sym-1513866"></a>

## FCompileRayTracingPipelineStateTask::GetStatId

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 4437 · function

```
TStatId FCompileRayTracingPipelineStateTask::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FCompileRayTracingPipelineStateTask, STATGROUP_TaskGraphTasks. Сам вызов записан как отдельная инструкция.

AST · строки 4437–4440

```
4439 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FCompileRayTracingPipelineStateTask, STATGROUP_TaskGraphTasks)
```

<a id="sym-1513867"></a>

## FCompileRayTracingPipelineStateTask::GetDesiredThread

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 4442 · function

```
ENamedThreads::Type FCompileRayTracingPipelineStateTask::GetDesiredThread()
```

Выбирает возвращаемое выражение по условию bBackgroundTask. При истинном условии вычисляется ENamedThreads::AnyBackgroundThreadNormalTask, при ложном — ENamedThreads::AnyNormalThreadNormalTask.

AST · строки 4442–4448

```
4447 Возвращает bBackgroundTask ? ENamedThreads::AnyBackgroundThreadNormalTask : ENamedThreads::AnyNormalThreadNormalTask
```

<a id="sym-1513868"></a>

## FCompileRayTracingPipelineStateTask::AddRefShaders

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 4452 · function

```
void FCompileRayTracingPipelineStateTask::AddRefShaders(TArray<FRHIRayTracingShader * > & ShaderTable)
```

AST · строки 4452–4458

```
4454 Перебор — for (FRHIRayTracingShader* Ptr : ShaderTable)
4456   Вызывает Ptr->AddRef()
```

<a id="sym-1513869"></a>

## FCompileRayTracingPipelineStateTask::ReleaseShaders

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 4460 · function

```
void FCompileRayTracingPipelineStateTask::ReleaseShaders(TArray<FRHIRayTracingShader * > & ShaderTable)
```

AST · строки 4460–4466

```
4462 Перебор — for (FRHIRayTracingShader* Ptr : ShaderTable)
4464   Вызывает Ptr->Release()
```

<a id="sym-1513870"></a>

## FCompileRayTracingPipelineStateTask::CopyShaderTable

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 4468 · function

```
TArray<FRHIRayTracingShader * > FCompileRayTracingPipelineStateTask::CopyShaderTable(const TArrayView<FRHIRayTracingShader * > & Source)
```

AST · строки 4468–4473

```
4470 Объявляет — TArray<FRHIRayTracingShader*> Result(Source.GetData(), Source.Num());
4471 Вызывает AddRefShaders(Result)
4472 Возвращает Result
```

<a id="sym-1513871"></a>

## ValidateRayTracingPipelinePayloadMask

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 4483 · function

```
bool ValidateRayTracingPipelinePayloadMask(const FRayTracingPipelineStateInitializer & InInitializer)
```

AST · строки 4483–4538

```
4485 Если (InInitializer.GetRayGenTable().IsEmpty())
4488   Возвращает true
4490 Объявляет — uint32 BaseRayTracingPayloadType = 0;
4491 Перебор — for (FRHIRayTracingShader* Shader : InInitializer.GetRayGenTable())
4493   Вызывает checkf(Shader != nullptr, TEXT("RayGen shader table should not contain any NULL entries."))
4494   Обновляет BaseRayTracingPayloadType операцией |= с Shader->RayTracingPayloadType
4495   Вызывает checkf(Shader->RayTracingPayloadSize <= InInitializer.MaxPayloadSizeInBytes, TEXT("Raytracing shader has a %u byte payload, but RTPSO has max set to %u"), Shader->RayTracingPayloadSize, InInitializer.MaxPayloadSizeInBytes)
4500 Перебор — for (FRHIRayTracingShader* Shader : InInitializer.GetMissTable())
4502   Вызывает checkf(Shader != nullptr, TEXT("Miss shader table should not contain any NULL entries"))
4503   Вызывает checkf((Shader->RayTracingPayloadType & BaseRayTracingPayloadType) == Shader->RayTracingPayloadType, TEXT("Mismatched Ray Tracing Payload type among miss shaders! Found payload type %d but expecting %d"), Shader->RayTracingPayloadType, BaseRayTracingPayloadType)
4507   Вызывает checkf(Shader->RayTracingPayloadSize <= InInitializer.MaxPayloadSizeInBytes, TEXT("Raytracing shader has a %u byte payload, but RTPSO has max set to %u"), Shader->RayTracingPayloadSize, InInitializer.MaxPayloadSizeInBytes)
4512 Перебор — for (FRHIRayTracingShader* Shader : InInitializer.GetHitGroupTable())
4514   Вызывает checkf(Shader != nullptr, TEXT("Hit group shader table should not contain any NULL entries"))
4515   Вызывает checkf((Shader->RayTracingPayloadType & BaseRayTracingPayloadType) == Shader->RayTracingPayloadType, TEXT("Mismatched Ray Tracing Payload type among hitgroup shaders! Found payload type %d but expecting %d"), Shader->RayTracingPayloadType, BaseRayTracingPayloadType)
4519   Вызывает checkf(Shader->RayTracingPayloadSize <= InInitializer.MaxPayloadSizeInBytes, TEXT("Raytracing shader has a %u byte payload, but RTPSO has max set to %u"), Shader->RayTracingPayloadSize, InInitializer.MaxPayloadSizeInBytes)
4524 Перебор — for (FRHIRayTracingShader* Shader : InInitializer.GetCallableTable())
4526   Вызывает checkf(Shader != nullptr, TEXT("Callable shader table should not contain any NULL entries"))
4527   Вызывает checkf((Shader->RayTracingPayloadType & BaseRayTracingPayloadType) == Shader->RayTracingPayloadType, TEXT("Mismatched Ray Tracing Payload type among callable shaders! Found payload type %d but expecting %d"), Shader->RayTracingPayloadType, BaseRayTracingPayloadType)
4531   Вызывает checkf(Shader->RayTracingPayloadSize <= InInitializer.MaxPayloadSizeInBytes, TEXT("Raytracing shader has a %u byte payload, but RTPSO has max set to %u"), Shader->RayTracingPayloadSize, InInitializer.MaxPayloadSizeInBytes)
4537 Возвращает true
```

<a id="sym-1513872"></a>

## PipelineStateCache::GetAndOrCreateRayTracingPipelineState

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 4542 · function

```
FRayTracingPipelineState * PipelineStateCache::GetAndOrCreateRayTracingPipelineState(FRHICommandList & RHICmdList,const FRayTracingPipelineStateInitializer & InInitializer,ERayTracingPipelineCacheFlags Flags)
```

AST · строки 4542–4648

```
4547 Ветка препроцессора — #if RHI_RAYTRACING
4548   Вызывает LLM_SCOPE(ELLMTag::PSO)
4550   Вызывает check(IsInRenderingThread() || IsInParallelRenderingThread())
4551   Вызывает check(ValidateRayTracingPipelinePayloadMask(InInitializer))
4553   Объявляет — const bool bDoAsyncCompile = IsAsyncCompilationAllowed(RHICmdList, false);
4554   Объявляет — const bool bNonBlocking = !!(Flags & ERayTracingPipelineCacheFlags::NonBlocking);
4556   Объявляет — FRayTracingPipelineState* Result = nullptr;
4558   Объявляет — bool bWasFound = GRayTracingPipelineCache.Find(InInitializer, Result);
4560   Если (bWasFound)
4562     Если (!Result->IsCompilationComplete())
4564       Если (!bDoAsyncCompile)
4567         Вызывает Result->WaitCompletion()
4569       Иначе
4569         Если (bNonBlocking)
4573           Записывает в Result значение nullptr
4575         Иначе
4579           Вызывает RHICmdList.AddDispatchPrerequisite(Result->CompletionEvent)
4582     Иначе
4584       Вызывает checkf(Result->RHIPipeline.IsValid(), TEXT("If pipeline is in cache and it doesn't have a completion event, then RHI pipeline is expected to be ready"))
4587   Иначе
4589     Вызывает FPipelineFileCacheManager::CacheRayTracingPSO(InInitializer, Flags)
4592     Объявляет — FRayTracingPipelineStateInitializer Initializer = InInitializer;
4595     Если (GRHISupportsRayTracingPSOAdditions && InInitializer.BasePipeline == nullptr)
4597       Объявляет — FRayTracingPipelineState* BasePipeline = nullptr;
4598       Объявляет — bool bBasePipelineFound = GRayTracingPipelineCache.FindBase(Initializer, BasePipeline);
4599       Если (bBasePipelineFound)
4601         Записывает в Initializer.BasePipeline значение BasePipeline->RHIPipeline
4606     Объявляет — const int32 TargetCacheSize = CVarRTPSOCacheSize.GetValueOnAnyThread();
4607     Если (TargetCacheSize > 0 && GRayTracingPipelineCache.GetLastTrimFrame() != GFrameCounter)
4609       Вызывает GRayTracingPipelineCache.Trim(TargetCacheSize)
4612     Записывает в Result значение GRayTracingPipelineCache.Add(Initializer)
4614     Если (bDoAsyncCompile)
4616       Записывает в Result->CompletionEvent значение TGraphTask<FCompileRayTracingPipelineStateTask>::CreateTask().ConstructAndDispatchWhenReady( Result, Initializer, bNonBlocking)
4623       Если (bNonBlocking)
4625         Записывает в Result значение nullptr
4627       Иначе
4627         Если (!Initializer.bPartial)
4629           Вызывает RHICmdList.AddDispatchPrerequisite(Result->CompletionEvent)
4632     Иначе
4634       Записывает в Result->RHIPipeline значение RHICreateRayTracingPipelineState(Initializer)
4638   Если (Result)
4640     Вызывает Result->AddHit()
4643   Возвращает Result
4645   Ветка препроцессора — #else // RHI_RAYTRACING
4646     Возвращает nullptr
```

<a id="sym-1513873"></a>

## PipelineStateCache::GetRayTracingPipelineState

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 4650 · function

```
FRayTracingPipelineState * PipelineStateCache::GetRayTracingPipelineState(const FRayTracingPipelineStateSignature & Signature)
```

AST · строки 4650–4663

```
4652 Ветка препроцессора — #if RHI_RAYTRACING
4653   Объявляет — FRayTracingPipelineState* Result = nullptr;
4654   Объявляет — bool bWasFound = GRayTracingPipelineCache.FindBySignature(Signature, Result);
4655   Если (bWasFound)
4657     Вызывает Result->AddHit()
4659   Возвращает Result
4660   Ветка препроцессора — #else // RHI_RAYTRACING
4661     Возвращает nullptr
```

<a id="sym-1513874"></a>

## ExecuteSetComputePipelineState

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 4665 · function

```
FRHIComputePipelineState * ExecuteSetComputePipelineState(FComputePipelineState * PipelineState)
```

AST · строки 4665–4671

```
4667 Вызывает ensure(PipelineState->RHIPipeline)
4668 Вызывает PipelineState->AddUse()
4669 Вызывает PipelineState->Verify_DecUse()
4670 Возвращает PipelineState->RHIPipeline
```

<a id="sym-1513875"></a>

## ValidateGraphicsPipelineStateInitializer

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 4674 · function

```
void ValidateGraphicsPipelineStateInitializer(const FGraphicsPipelineStateInitializer & Initializer)
```

AST · строки 4674–4692

```
4676 Если (GRHISupportsMeshShadersTier0)
4678   Если (!Initializer.BoundShaderState.VertexShaderRHI && !Initializer.BoundShaderState.GetMeshShader())
4680     Вызывает UE_LOG(LogRHI, Warning, TEXT("GraphicsPipelineState must include a vertex or mesh shader"))
4683 Иначе
4685   Если (!Initializer.BoundShaderState.VertexShaderRHI)
4687     Вызывает UE_LOG(LogRHI, Warning, TEXT("GraphicsPipelineState must include a vertex shader"))
4691 Вызывает check(Initializer.DepthStencilState && Initializer.BlendState && Initializer.RasterizerState)
```

<a id="sym-1513876"></a>

## InternalCreateGraphicsPipelineState

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 4694 · function

```
void InternalCreateGraphicsPipelineState(const FGraphicsPipelineStateInitializer & Initializer,EPSOPrecacheResult PSOPrecacheResult,EPSOPrecachePriority PSOPrecachePriority,bool bPrecachedPSOMarkedUsed,bool bDoAsyncCompile,FGraphicsPipelineState * CachedState,const FPSOCompilationDebugData & PSOCompilationDebugData,bool bInImmediateCmdList)
```

AST · строки 4694–4728

```
4696 Объявляет — FGraphEventRef GraphEvent = CachedState->GetCompletionEvent();
4699 Если (bDoAsyncCompile)
4701   Вызывает check(GraphEvent != nullptr)
4702   Вызывает InternalAsyncCompilePipelineState<FCompileGraphicsPipelineStateTask, FGraphicsPipelineStateInitializer>(Initializer, PSOPrecacheResult, PSOPrecachePriority, bPrecachedPSOMarkedUsed, CachedState, PSOCompilationDebugData, bInImmediateCmdList)
4704 Иначе
4706   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT_CONDITIONAL(PSOCompilationDebugData.PassName, PSOCompilationDebugData.PassName != nullptr)
4707   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT_CONDITIONAL(*PSOCompilationDebugData.ResourceName, !PSOCompilationDebugData.ResourceName.IsEmpty())
4709   Вызывает check(GraphEvent == nullptr)
4710   Объявляет — uint64 StartTime = FPlatformTime::Cycles64();
4711   Записывает в CachedState->RHIPipeline значение RHICreateGraphicsPipelineState(Initializer)
4712   Объявляет — uint64 PSOCompilationTime = CheckAndUpdateHitchCountStat(FPSOPrecacheRequestID::EType::Graphics, !IsPrecachedPSO(Initializer), PSOCompilationDebugData, StartTime, PSOPrecacheResult);
4714   Если (Initializer.bPSOPrecache)
4716     Вызывает GPrecacheGraphicsPipelineCache->PrecacheFinished(Initializer, CachedState->RHIPipeline != nullptr, PSOCompilationTime)
4719   Если (CachedState->RHIPipeline)
4721     Записывает в CachedState->SortKey значение CachedState->RHIPipeline->GetSortKey()
4723   Иначе
4725     Вызывает HandlePipelineCreationFailure(Initializer)
```

<a id="sym-1513877"></a>

## PipelineStateCache::GetAndOrCreateGraphicsPipelineState

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 4730 · function

```
FGraphicsPipelineState * PipelineStateCache::GetAndOrCreateGraphicsPipelineState(FRHICommandList & RHICmdList,const FGraphicsPipelineStateInitializer & Initializer,EApplyRendertargetOption ApplyFlags)
```

AST · строки 4730–4880

```
4732 Вызывает LLM_SCOPE(ELLMTag::PSO)
4733 Вызывает ValidateGraphicsPipelineStateInitializer(Initializer)
4735 Ветка препроцессора — #if !UE_BUILD_SHIPPING && !UE_BUILD_TEST
4736   Если (ApplyFlags == EApplyRendertargetOption::CheckApply)
4739     Объявляет — FGraphicsPipelineStateInitializer NewInitializer = Initializer;
4740     Вызывает RHICmdList.ApplyCachedRenderTargets(NewInitializer)
4742     Объявляет — int32 AnyFailed = 0;
4743     Обновляет AnyFailed операцией |= с (NewInitializer.RenderTargetsEnabled != Initializer.RenderTargetsEnabled) << 0
4745     Если (AnyFailed == 0)
4747       Цикл — for (int32 i = 0; i < (int32)NewInitializer.RenderTargetsEnabled; i++)
4749         Обновляет AnyFailed операцией |= с (NewInitializer.RenderTargetFormats[i] != Initializer.RenderTargetFormats[i]) << 1
4752         Если (AnyFailed)
4754           Обновляет AnyFailed операцией |= с i << 24
4755           Выходит из ближайшего цикла или switch — break;
4760     Обновляет AnyFailed операцией |= с (NewInitializer.DepthStencilTargetFormat != Initializer.DepthStencilTargetFormat) << 3
4761     Обновляет AnyFailed операцией |= с (NewInitializer.DepthStencilTargetFlag != Initializer.DepthStencilTargetFlag) << 4
4762     Обновляет AnyFailed операцией |= с (NewInitializer.DepthTargetLoadAction != Initializer.DepthTargetLoadAction) << 5
4763     Обновляет AnyFailed операцией |= с (NewInitializer.DepthTargetStoreAction != Initializer.DepthTargetStoreAction) << 6
4764     Обновляет AnyFailed операцией |= с (NewInitializer.StencilTargetLoadAction != Initializer.StencilTargetLoadAction) << 7
4765     Обновляет AnyFailed операцией |= с (NewInitializer.StencilTargetStoreAction != Initializer.StencilTargetStoreAction) << 8
4767     Вызывает checkf(!AnyFailed, TEXT("GetAndOrCreateGraphicsPipelineState RenderTarget check failed with: %i !"), AnyFailed)
4772 Вызывает ensure(!Initializer.bPSOPrecache)
4774 Объявляет — FGraphicsPipelineState* OutCachedState = nullptr;
4776 Объявляет — bool bWasFound = GGraphicsPipelineCache.Find(Initializer, OutCachedState);
4777 Если (bWasFound == false)
4779   Объявляет — EPSOPrecacheResult PSOPrecacheResult = EPSOPrecacheResult::Unknown;
4780   Объявляет — bool bFromInMemoryPSOCache = false;
4781   Объявляет — bool bPrecachedPSOMarkedUsed = false;
4782   Если (IsPSOPrecachingEnabled())
4784     Объявляет — FGraphicsPipelineStateInitializer PSOPrecacheInitializer = Initializer;
4785     Если (PSOPrecacheInitializer.StatePrecachePSOHash == 0)
4787       Записывает в PSOPrecacheInitializer.StatePrecachePSOHash значение RHIComputeStatePrecachePSOHash(PSOPrecacheInitializer)
4790     Если (ShouldTrackUsedPrecachedPSOs())
4792       Записывает в PSOPrecacheResult значение GPrecacheGraphicsPipelineCache->GetPrecachingStateAndMarkUsed(PSOPrecacheInitializer, bPrecachedPSOMarkedUsed)
4794     Иначе
4796       Объявляет — EPSOPrecacheInMemoryMode InMemoryMode = EPSOPrecacheInMemoryMode::Uncached;
4797       Записывает в PSOPrecacheResult значение GPrecacheGraphicsPipelineCache->GetPrecachingStateAndInMemoryMode(PSOPrecacheInitializer, InMemoryMode)
4798       Записывает в bFromInMemoryPSOCache значение InMemoryMode == EPSOPrecacheInMemoryMode::Cached
4802   Объявляет — bool DoAsyncCompile = IsAsyncCompilationAllowed(RHICmdList, Initializer.bFromPSOFileCache);
4804   Объявляет — FPipelineStateStats* Stats = nullptr;
4805   Вызывает FPipelineFileCacheManager::CacheGraphicsPSO(GetTypeHash(Initializer), Initializer, PSOPrecacheResult, &Stats)
4808   Объявляет — bool bRuntimePSO = true;
4809   Записывает в OutCachedState значение new FGraphicsPipelineState(bRuntimePSO, bFromInMemoryPSOCache)
4810   Записывает в OutCachedState->Stats значение Stats
4811   Если (DoAsyncCompile)
4813     Вызывает OutCachedState->SetCompletionEvent(FGraphEvent::CreateGraphEvent())
4816   Если (!Initializer.bFromPSOFileCache)
4818     Операция — GraphicsPipelineCacheMisses++
4822   Если (PSOPrecacheResult == EPSOPrecacheResult::Active)
4824     Записывает в PSOPrecacheResult значение EPSOPrecacheResult::TooLate
4827   Объявляет — FPSOCompilationDebugData PSOCompilationDebugData;
4828   Ветка препроцессора — #if WITH_RHI_BREADCRUMBS
4829     Если (DoAsyncCompile && !Initializer.bFromPSOFileCache)
4831       Записывает в PSOCompilationDebugData.BreadcrumbRoot значение FRHIBreadcrumbNode::GetNonNullRoot(RHICmdList.GetCurrentBreadcrumbRef())
4832       Записывает в PSOCompilationDebugData.BreadcrumbNode значение PSOCompilationDebugData.BreadcrumbRoot ? RHICmdList.GetCurrentBreadcrumbRef() : nullptr
4837       Если (PSOCompilationDebugData.BreadcrumbNode)
4839         Записывает в PSOCompilationDebugData.BreadcrumbNodeAllocator значение PSOCompilationDebugData.BreadcrumbNode->Allocator->AsShared()
4844   Объявляет — FGraphEventRef GraphEvent = OutCachedState->GetCompletionEvent();
4845   Вызывает InternalCreateGraphicsPipelineState(Initializer, PSOPrecacheResult, EPSOPrecachePriority::Medium, bPrecachedPSOMarkedUsed, DoAsyncCompile, OutCachedState, PSOCompilationDebugData, RHICmdList.IsImmediate())
4849   Если (GraphEvent.IsValid() && !Initializer.bFromPSOFileCache)
4851     Вызывает check(DoAsyncCompile)
4852     Вызывает RHICmdList.AddDispatchPrerequisite(GraphEvent)
4855   Вызывает GGraphicsPipelineCache.Add(Initializer, OutCachedState)
4857 Иначе
4859   Если (!Initializer.bFromPSOFileCache && !OutCachedState->IsComplete())
4861     Если (OutCachedState->GetPrecompileTask())
4865       Вызывает OutCachedState->GetPrecompileTask()->Reschedule(&GPSOPrecacheThreadPool.Get(), EQueuedWorkPriority::Highest)
4866       Ветка препроцессора — #if PSO_TRACK_CACHE_STATS
4867         Вызывает UE_LOGF(LogRHI, Log, "An incomplete precompile task was required for rendering!")
4870     Вызывает RHICmdList.AddDispatchPrerequisite(OutCachedState->GetCompletionEvent())
4873   Ветка препроцессора — #if PSO_TRACK_CACHE_STATS
4874     Вызывает OutCachedState->AddHit()
4879 Возвращает OutCachedState
```

<a id="sym-1513878"></a>

## PipelineStateCache::FindComputePipelineState

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 4882 · function

```
FComputePipelineState * PipelineStateCache::FindComputePipelineState(const FComputePipelineStateInitializer & Initializer,bool bVerifyUse)
```

AST · строки 4882–4903

```
4884 Вызывает LLM_SCOPE(ELLMTag::PSO)
4885 Вызывает check(Initializer.ComputeShader != nullptr)
4887 Объявляет — FComputePipelineState* PipelineState = nullptr;
4888 Вызывает GComputePipelineCache.Find(Initializer, PipelineState)
4890 Если (PipelineState && PipelineState->IsComplete())
4892   Если (bVerifyUse)
4894     Вызывает PipelineState->Verify_IncUse()
4897   Возвращает PipelineState
4899 Иначе
4901   Возвращает nullptr
```

<a id="sym-1513879"></a>

## PipelineStateCache::FindWorkGraphPipelineState

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 4905 · function

```
FWorkGraphPipelineState * PipelineStateCache::FindWorkGraphPipelineState(const FWorkGraphPipelineStateInitializer & Initializer,bool bVerifyUse)
```

AST · строки 4905–4926

```
4907 Вызывает LLM_SCOPE(ELLMTag::PSO)
4908 Вызывает ValidateWorkGraphPipelineStateInitializer(Initializer)
4910 Объявляет — FWorkGraphPipelineState* PipelineState = nullptr;
4911 Вызывает GWorkGraphPipelineCache.Find(Initializer, PipelineState)
4913 Если (PipelineState && PipelineState->IsComplete())
4915   Если (bVerifyUse)
4917     Вызывает PipelineState->Verify_IncUse()
4920   Возвращает PipelineState
4922 Иначе
4924   Возвращает nullptr
```

<a id="sym-1513880"></a>

## PipelineStateCache::FindGraphicsPipelineState

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 4928 · function

```
FGraphicsPipelineState * PipelineStateCache::FindGraphicsPipelineState(const FGraphicsPipelineStateInitializer & Initializer,bool bVerifyUse)
```

AST · строки 4928–4949

```
4930 Вызывает LLM_SCOPE(ELLMTag::PSO)
4931 Вызывает ValidateGraphicsPipelineStateInitializer(Initializer)
4933 Объявляет — FGraphicsPipelineState* PipelineState = nullptr;
4934 Вызывает GGraphicsPipelineCache.Find(Initializer, PipelineState)
4936 Если (PipelineState && PipelineState->IsComplete())
4938   Если (bVerifyUse)
4940     Вызывает PipelineState->Verify_IncUse()
4943   Возвращает PipelineState
4945 Иначе
4947   Возвращает nullptr
```

<a id="sym-1513881"></a>

## PipelineStateCache::IsPSOPrecachingEnabled

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 4951 · function

```
bool PipelineStateCache::IsPSOPrecachingEnabled()
```

AST · строки 4951–4959

```
4953 Ветка препроцессора — #if WITH_EDITOR
4955   Возвращает false
4956   Ветка препроцессора — #else
4957     Возвращает GPSOPrecaching != 0 && GRHISupportsPSOPrecaching
```

<a id="sym-1513882"></a>

## FPrecacheComputePipelineCache::PrecacheComputePipelineState

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 4961 · function

```
FPSOPrecacheRequestResult FPrecacheComputePipelineCache::PrecacheComputePipelineState(const FComputePipelineStateInitializer & ComputeInitializer,const FPSOPrecacheRequestParams & RequestParams)
```

AST · строки 4961–4980

```
4963 Объявляет — FPSOPrecacheRequestResult Result;
4964 Если (!PipelineStateCache::IsPSOPrecachingEnabled() && !RequestParams.bForcePrecache)
4966   Возвращает Result
4968 Если (ComputeInitializer.ComputeShader == nullptr)
4970   Возвращает Result
4973 Объявляет — static bool bDoAsyncCompile = FApp::ShouldUseThreadingForPerformance();
4976 Объявляет — FComputePipelineStateInitializer PrecacheComputeInitializer(ComputeInitializer);
4977 Записывает в PrecacheComputeInitializer.bPSOPrecache значение true
4979 Возвращает TryAddNewState(PrecacheComputeInitializer, RequestParams, bDoAsyncCompile)
```

<a id="sym-1513883"></a>

## FPrecacheComputePipelineCache::OnNewPipelineStateCreated

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 4982 · function

```
void FPrecacheComputePipelineCache::OnNewPipelineStateCreated(const FComputePipelineStateInitializer & ComputeInitializer,const FPSOPrecacheRequestParams & RequestParams,FComputePipelineState * CachedState,bool bDoAsyncCompile)
```

AST · строки 4982–4992

```
4984 Вызывает check(ComputeInitializer.ComputeShader)
4985 Вызывает check(ComputeInitializer.bPSOPrecache)
4987 Объявляет — FPSOCompilationDebugData PSOCompilationDebugData;
4988 Записывает в PSOCompilationDebugData.PassName значение RequestParams.CollectorName
4989 Записывает в PSOCompilationDebugData.ResourceName значение RequestParams.ResourceName
4991 Вызывает InternalCreateComputePipelineState(ComputeInitializer, bDoAsyncCompile, EPSOPrecacheResult::Active, RequestParams.PrecachePriority, false, CachedState, PSOCompilationDebugData, false)
```

<a id="sym-1513884"></a>

## PipelineStateCache::PrecacheComputePipelineState

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 4994 · function

```
FPSOPrecacheRequestResult PipelineStateCache::PrecacheComputePipelineState(const FComputePipelineStateInitializer & ComputeInitializer,const FPSOPrecacheRequestParams & RequestParams)
```

Возвращает результат GPrecacheComputePipelineCache->PrecacheComputePipelineState с аргументами ComputeInitializer, RequestParams. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4994–4997

```
4996 Возвращает GPrecacheComputePipelineCache->PrecacheComputePipelineState(ComputeInitializer, RequestParams)
```

<a id="sym-1513885"></a>

## FPrecacheGraphicsPipelineCache::PrecacheGraphicsPipelineState

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 4999 · function

```
FPSOPrecacheRequestResult FPrecacheGraphicsPipelineCache::PrecacheGraphicsPipelineState(const FGraphicsPipelineStateInitializer & Initializer,const FPSOPrecacheRequestParams & RequestParams)
```

AST · строки 4999–5013

```
5001 Объявляет — FPSOPrecacheRequestResult Result;
5002 Если (!PipelineStateCache::IsPSOPrecachingEnabled())
5004   Возвращает Result
5007 Вызывает LLM_SCOPE(ELLMTag::PSO)
5010 Объявляет — static bool bDoAsyncCompile = FApp::ShouldUseThreadingForPerformance();
5012 Возвращает TryAddNewState(Initializer, RequestParams, bDoAsyncCompile)
```

<a id="sym-1513886"></a>

## FPrecacheGraphicsPipelineCache::OnNewPipelineStateCreated

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 5015 · function

```
void FPrecacheGraphicsPipelineCache::OnNewPipelineStateCreated(const FGraphicsPipelineStateInitializer & Initializer,const FPSOPrecacheRequestParams & RequestParams,FGraphicsPipelineState * NewGraphicsPipelineState,bool bDoAsyncCompile)
```

AST · строки 5015–5030

```
5017 Вызывает ValidateGraphicsPipelineStateInitializer(Initializer)
5018 Вызывает check((NewGraphicsPipelineState->GetCompletionEvent() != nullptr) == bDoAsyncCompile)
5021 Объявляет — FGraphicsPipelineStateInitializer InitializerCopy(Initializer);
5022 Записывает в InitializerCopy.bPSOPrecache значение true
5024 Объявляет — FPSOCompilationDebugData PSOCompilationDebugData;
5025 Записывает в PSOCompilationDebugData.PassName значение RequestParams.CollectorName
5026 Записывает в PSOCompilationDebugData.ResourceName значение RequestParams.ResourceName
5029 Вызывает InternalCreateGraphicsPipelineState(InitializerCopy, EPSOPrecacheResult::Active, RequestParams.PrecachePriority, false, bDoAsyncCompile, NewGraphicsPipelineState, PSOCompilationDebugData, false)
```

<a id="sym-1513887"></a>

## PipelineStateCache::PrecacheGraphicsPipelineState

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 5032 · function

```
FPSOPrecacheRequestResult PipelineStateCache::PrecacheGraphicsPipelineState(const FGraphicsPipelineStateInitializer & Initializer,const FPSOPrecacheRequestParams & RequestParams)
```

Возвращает результат GPrecacheGraphicsPipelineCache->PrecacheGraphicsPipelineState с аргументами Initializer, RequestParams. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5032–5035

```
5034 Возвращает GPrecacheGraphicsPipelineCache->PrecacheGraphicsPipelineState(Initializer, RequestParams)
```

<a id="sym-1513888"></a>

## PipelineStateCache::CheckPipelineStateInCache

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 5037 · function

```
EPSOPrecacheResult PipelineStateCache::CheckPipelineStateInCache(const FGraphicsPipelineStateInitializer & PipelineStateInitializer,FGraphEventRef & OutCompletionEvent,FPSOPrecacheRequestID & OutPSOPrecacheRequestID)
```

AST · строки 5037–5045

```
5039 Если (!IsPSOPrecachingEnabled())
5041   Возвращает EPSOPrecacheResult::Unknown
5044 Возвращает GPrecacheGraphicsPipelineCache->GetPrecachingState(PipelineStateInitializer, OutCompletionEvent, OutPSOPrecacheRequestID)
```

<a id="sym-1513889"></a>

## PipelineStateCache::CheckPipelineStateInCache

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 5047 · function

```
EPSOPrecacheResult PipelineStateCache::CheckPipelineStateInCache(FRHIComputeShader * ComputeShader,FGraphEventRef & OutCompletionEvent,FPSOPrecacheRequestID & OutPSOPrecacheRequestID)
```

AST · строки 5047–5055

```
5049 Если (!IsPSOPrecachingEnabled() || ComputeShader == nullptr)
5051   Возвращает EPSOPrecacheResult::Unknown
5054 Возвращает GPrecacheComputePipelineCache->GetPrecachingState(FComputePipelineStateInitializer(ComputeShader), OutCompletionEvent, OutPSOPrecacheRequestID)
```

<a id="sym-1513890"></a>

## PipelineStateCache::GetPrecachePSOCompilationTime

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 5057 · function

```
uint64 PipelineStateCache::GetPrecachePSOCompilationTime(bool bGraphics,uint64 PSOPrecacheHash)
```

AST · строки 5057–5065

```
5059 Если (!IsPSOPrecachingEnabled())
5061   Возвращает 0
5064 Возвращает bGraphics ? GPrecacheGraphicsPipelineCache->GetPSOCompilationTime(PSOPrecacheHash) : GPrecacheComputePipelineCache->GetPSOCompilationTime(PSOPrecacheHash)
```

<a id="sym-1513891"></a>

## PipelineStateCache::ReleasePrecachedPSO

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 5067 · function

```
bool PipelineStateCache::ReleasePrecachedPSO(const FPSOPrecacheRequestID & PSOPrecacheRequestID)
```

AST · строки 5067–5084

```
5069 Если (!IsPSOPrecachingEnabled())
5071   Возвращает false
5074 Объявляет — bool bReleased = false;
5075 Если (PSOPrecacheRequestID.GetType() == FPSOPrecacheRequestID::EType::Graphics)
5077   Записывает в bReleased значение GPrecacheGraphicsPipelineCache->ReleasePrecachedPSO(PSOPrecacheRequestID)
5079 Иначе
5081   Записывает в bReleased значение GPrecacheComputePipelineCache->ReleasePrecachedPSO(PSOPrecacheRequestID)
5083 Возвращает bReleased
```

<a id="sym-1513892"></a>

## PipelineStateCache::IsPrecaching

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 5086 · function

```
bool PipelineStateCache::IsPrecaching(const FPSOPrecacheRequestID & PSOPrecacheRequestID)
```

AST · строки 5086–5103

```
5088 Если (!IsPSOPrecachingEnabled())
5090   Возвращает false
5093 Объявляет — EPSOPrecacheResult PrecacheResult = EPSOPrecacheResult::Unknown;
5094 Если (PSOPrecacheRequestID.GetType() == FPSOPrecacheRequestID::EType::Graphics)
5096   Записывает в PrecacheResult значение GPrecacheGraphicsPipelineCache->GetPrecachingState(PSOPrecacheRequestID)
5098 Иначе
5100   Записывает в PrecacheResult значение GPrecacheComputePipelineCache->GetPrecachingState(PSOPrecacheRequestID)
5102 Возвращает PrecacheResult == EPSOPrecacheResult::Active
```

<a id="sym-1513893"></a>

## PipelineStateCache::IsPrecaching

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 5105 · function

```
bool PipelineStateCache::IsPrecaching(const FGraphicsPipelineStateInitializer & PipelineStateInitializer)
```

AST · строки 5105–5115

```
5107 Если (!IsPSOPrecachingEnabled())
5109   Возвращает false
5112 Объявляет — FGraphEventRef CompletionEvent;
5113 Объявляет — FPSOPrecacheRequestID PSOPrecacheRequestID;
5114 Возвращает GPrecacheGraphicsPipelineCache->GetPrecachingState(PipelineStateInitializer, CompletionEvent, PSOPrecacheRequestID) == EPSOPrecacheResult::Active
```

<a id="sym-1513894"></a>

## PipelineStateCache::IsPrecaching

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 5117 · function

```
bool PipelineStateCache::IsPrecaching(FRHIComputeShader * ComputeShader)
```

AST · строки 5117–5127

```
5119 Если (!IsPSOPrecachingEnabled())
5121   Возвращает false
5124 Объявляет — FGraphEventRef CompletionEvent;
5125 Объявляет — FPSOPrecacheRequestID PSOPrecacheRequestID;
5126 Возвращает GPrecacheComputePipelineCache->GetPrecachingState(FComputePipelineStateInitializer(ComputeShader), CompletionEvent, PSOPrecacheRequestID) == EPSOPrecacheResult::Active
```

<a id="sym-1513895"></a>

## PipelineStateCache::IsPrecaching

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 5129 · function

```
bool PipelineStateCache::IsPrecaching()
```

AST · строки 5129–5137

```
5131 Если (!IsPSOPrecachingEnabled())
5133   Возвращает false
5136 Возвращает GPrecacheGraphicsPipelineCache->IsPrecaching() || GPrecacheComputePipelineCache->IsPrecaching()
```

<a id="sym-1513896"></a>

## PipelineStateCache::BoostPrecachePriority

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 5139 · function

```
void PipelineStateCache::BoostPrecachePriority(EPSOPrecachePriority PSOPrecachePriority,const FPSOPrecacheRequestID & PSOPrecacheRequestID)
```

AST · строки 5139–5154

```
5141 Если (IsPSOPrecachingEnabled())
5143   Записывает в PSOPrecachePriority значение GForceHighToHighestPri && PSOPrecachePriority == EPSOPrecachePriority::High ? EPSOPrecachePriority::Highest : PSOPrecachePriority
5145   Если (PSOPrecacheRequestID.GetType() == FPSOPrecacheRequestID::EType::Graphics)
5147     Вызывает GPrecacheGraphicsPipelineCache->BoostPriority(PSOPrecachePriority, PSOPrecacheRequestID)
5149   Иначе
5151     Вызывает GPrecacheComputePipelineCache->BoostPriority(PSOPrecachePriority, PSOPrecacheRequestID)
```

<a id="sym-1513897"></a>

## PipelineStateCache::PrecachePSOsBoostToHighestPriority

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 5157 · function

```
void PipelineStateCache::PrecachePSOsBoostToHighestPriority(bool bForceHighest)
```

AST · строки 5157–5165

```
5159 Записывает в bForceHighest значение bForceHighest && GPSOPrecachePermitPriorityEscalation
5160 Вызывает UE_CLOGF(GForceHighToHighestPri != bForceHighest, LogRHI, Log, "PipelineStateCache: PSO precaching %ls highest priority boost", bForceHighest ? TEXT("enabling") : TEXT("disabling"))
5161 Записывает в GForceHighToHighestPri значение bForceHighest
5162 Ветка препроцессора — #if PSO_TRACK_CACHE_STATS
5163   Вызывает DumpPipelineCacheStats()
```

<a id="sym-1513898"></a>

## PipelineStateCache::NumActivePrecacheRequests

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 5167 · function

```
uint32 PipelineStateCache::NumActivePrecacheRequests()
```

AST · строки 5167–5175

```
5169 Если (!IsPSOPrecachingEnabled())
5171   Возвращает 0
5174 Возвращает GPrecacheGraphicsPipelineCache->NumActivePrecacheRequests() + GPrecacheComputePipelineCache->NumActivePrecacheRequests()
```

<a id="sym-1513899"></a>

## PipelineStateCache::GetPSORuntimeCreationStats

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 5177 · function

```
FPSORuntimeCreationStats PipelineStateCache::GetPSORuntimeCreationStats()
```

AST · строки 5177–5187

```
5179 Объявляет — FPSORuntimeCreationStats Stats;
5180 Записывает в Stats.TotalPSOCreations значение RuntimePSOCreationCount.load(std::memory_order_relaxed)
5181 Записывает в Stats.ComputePSOHitches значение ComputePSOCreationHitchCount.load(std::memory_order_relaxed)
5182 Записывает в Stats.GraphicsPSOHitches значение GraphicsPSOCreationHitchCount.load(std::memory_order_relaxed)
5183 Записывает в Stats.PreviouslyPrecachedPSOHitches значение PrecachedPSOCreationHitchCount.load(std::memory_order_relaxed)
5184 Записывает в Stats.SuspectedUnhealthyDriverCachePSOHitches значение UnhealthyDriverCachePSOCreationHitchCount.load(std::memory_order_relaxed)
5185 Записывает в Stats.bDriverCacheSuspectedUnhealthy значение bDriverCacheSuspectedUnhealthy.load(std::memory_order_relaxed)
5186 Возвращает Stats
```

<a id="sym-1513900"></a>

## PipelineStateCache::ResetPSOHitchTrackingStats

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 5189 · function

```
void PipelineStateCache::ResetPSOHitchTrackingStats()
```

AST · строки 5189–5200

```
5191 Вызывает SET_DWORD_STAT(STAT_RuntimeGraphicsPSOHitchCount, 0)
5192 Вызывает GraphicsPSOCreationHitchCount.store(0, std::memory_order_relaxed)
5194 Вызывает SET_DWORD_STAT(STAT_RuntimeComputePSOHitchCount, 0)
5195 Вызывает ComputePSOCreationHitchCount.store(0, std::memory_order_relaxed)
5197 Вызывает PrecachedPSOCreationHitchCount.store(0, std::memory_order_relaxed)
5198 Вызывает UnhealthyDriverCachePSOCreationHitchCount.store(0, std::memory_order_relaxed)
5199 Вызывает bDriverCacheSuspectedUnhealthy.store(false, std::memory_order_relaxed)
```

<a id="sym-1513901"></a>

## ExecuteSetGraphicsPipelineState

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 5202 · function

```
FRHIGraphicsPipelineState * ExecuteSetGraphicsPipelineState(FGraphicsPipelineState * GraphicsPipelineState)
```

AST · строки 5202–5208

```
5204 Объявляет — FRHIGraphicsPipelineState* RHIPipeline = GraphicsPipelineState->RHIPipeline;
5205 Вызывает GraphicsPipelineState->AddUse()
5206 Вызывает GraphicsPipelineState->Verify_DecUse()
5207 Возвращает RHIPipeline
```

<a id="sym-1513902"></a>

## DumpPipelineCacheStats

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 5210 · function

```
void DumpPipelineCacheStats()
```

AST · строки 5210–5291

```
5212 Ветка препроцессора — #if PSO_TRACK_CACHE_STATS
5213   Объявляет — double TotalTime = 0.0;
5214   Объявляет — double MinTime = FLT_MAX;
5215   Объявляет — double MaxTime = FLT_MIN;
5217   Объявляет — int MinFrames = INT_MAX;
5218   Объявляет — int MaxFrames = INT_MIN;
5219   Объявляет — int TotalFrames = 0;
5221   Объявляет — int NumUsedLastMin = 0;
5222   Объявляет — int NumHits = 0;
5223   Объявляет — int NumHitsAcrossFrames = 0;
5224   Объявляет — int NumItemsMultipleFrameHits = 0;
5226   Объявляет — int NumCachedItems = GGraphicsPipelineCache.CurrentMap->Num();
5228   Если (NumCachedItems == 0)
5230     Завершает вызов без значения
5233   Перебор — for (auto GraphicsPipeLine : *GGraphicsPipelineCache.CurrentMap)
5235     Объявляет — FGraphicsPipelineState* State = GraphicsPipeLine.Value;
5238     Объявляет — double SinceUse = FPlatformTime::Seconds() - State->FirstUsedTime;
5240     Обновляет TotalTime операцией += с SinceUse
5242     Если (SinceUse <= 30.0)
5244       Операция — NumUsedLastMin++
5247     Записывает в MinTime значение FMath::Min(MinTime, SinceUse)
5248     Записывает в MaxTime значение FMath::Max(MaxTime, SinceUse)
5251     Объявляет — int FramesUsed = State->LastFrameUsed - State->FirstFrameUsed;
5252     Обновляет TotalFrames операцией += с FramesUsed
5253     Записывает в MinFrames значение FMath::Min(MinFrames, FramesUsed)
5254     Записывает в MaxFrames значение FMath::Max(MaxFrames, FramesUsed)
5256     Обновляет NumHits операцией += с State->Hits
5258     Если (State->HitsAcrossFrames > 0)
5260       Обновляет NumHitsAcrossFrames операцией += с State->HitsAcrossFrames
5261       Операция — NumItemsMultipleFrameHits++
5265   Вызывает UE_LOGF(LogRHI, Log, "Have %d GraphicsPipeline entries", NumCachedItems)
5266   Цикл — for (int i = 0; i < (int)EPSOPrecachePriority::Num; i++)
5268     Если (TotalPrecompileCompleteTime[i].load() > 0)
5270       Вызывает UE_LOGF(LogRHI, Log, "Threadpool precompile: pri %d: %d GraphicsPipeline in flight, %d Jobs started, %d completed", i, GPipelinePrecompileTasksInFlight.load(), TotalNumPrecompileJobs[i].load(), TotalNumPrecompileJobsCompleted[i].load())
5271       Вызывает UE_LOGF(LogRHI, Log, "Threadpool precompile: pri %d: %f s avg precompile time", i, FPlatformTime::GetSecondsPerCycle64() * (TotalPrecompileCompleteTime[i].load() / FMath::Max((int64_t)1, TotalNumPrecompileJobsCompleted[i].load())))
5272       Вызывает UE_LOGF(LogRHI, Log, "Threadpool precompile: pri %d: %f s max precompile time", i, FPlatformTime::GetSecondsPerCycle64() * (MaxPrecompileJobTime[i].load()))
5274       Вызывает UE_LOGF(LogRHI, Log, "Threadpool precompile: pri %d: %f s avg precompile compile time", i, FPlatformTime::GetSecondsPerCycle64() * (TotalPrecompileCompileTime[i].load() / FMath::Max((int64_t)1, TotalNumPrecompileJobsCompleted[i].load())))
5275       Вызывает UE_LOGF(LogRHI, Log, "Threadpool precompile: pri %d: %f s max precompile compile time", i, FPlatformTime::GetSecondsPerCycle64() * (MaxPrecompileTimeToCompile[i].load()))
5277       Вызывает UE_LOGF(LogRHI, Log, "Threadpool precompile: pri %d: %f s avg precompile latency time", i, FPlatformTime::GetSecondsPerCycle64() * (TotalPrecompileTimeToBegin[i].load() / FMath::Max((int64_t)1, TotalNumPrecompileJobsCompleted[i].load())))
5278       Вызывает UE_LOGF(LogRHI, Log, "Threadpool precompile: pri %d: %f s max precompile latency time", i, FPlatformTime::GetSecondsPerCycle64() * (MaxPrecompileTimeToBegin[i].load()))
5282   Вызывает UE_LOGF(LogRHI, Log, "Secs Used: Min=%.02f, Max=%.02f, Avg=%.02f. %d used in last 30 secs", MinTime, MaxTime, TotalTime / NumCachedItems, NumUsedLastMin)
5283   Вызывает UE_LOGF(LogRHI, Log, "Frames Used: Min=%d, Max=%d, Avg=%d", MinFrames, MaxFrames, TotalFrames / NumCachedItems)
5284   Вызывает UE_LOGF(LogRHI, Log, "Hits: Avg=%d, Items with hits across frames=%d, Avg Hits across Frames=%d", NumHits / NumCachedItems, NumItemsMultipleFrameHits, NumHitsAcrossFrames / NumCachedItems)
5286   Объявляет — size_t TrackingMem = sizeof(FGraphicsPipelineStateInitializer) * GGraphicsPipelineCache.CurrentMap->Num();
5287   Вызывает UE_LOGF(LogRHI, Log, "Tracking Mem: %d kb", TrackingMem / 1024)
5288   Ветка препроцессора — #else
5289     Вызывает UE_LOGF(LogRHI, Error, "DEfine PSO_TRACK_CACHE_STATS for state and stats!")
```

<a id="sym-1513903"></a>

## PipelineStateCache::WaitForAllTasks

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 5297 · function

```
void PipelineStateCache::WaitForAllTasks()
```

AST · строки 5297–5311

```
5299 Вызывает GComputePipelineCache.WaitTasksComplete()
5300 Вызывает GWorkGraphPipelineCache.WaitTasksComplete()
5301 Вызывает GGraphicsPipelineCache.WaitTasksComplete()
5303 Если (GPrecacheGraphicsPipelineCache)
5305   Вызывает GPrecacheGraphicsPipelineCache->WaitTasksComplete()
5307 Если (GPrecacheComputePipelineCache)
5309   Вызывает GPrecacheComputePipelineCache->WaitTasksComplete()
```

<a id="sym-1513904"></a>

## PipelineStateCache::Init

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 5313 · function

```
void PipelineStateCache::Init()
```

AST · строки 5313–5317

```
5315 Записывает в GPrecacheGraphicsPipelineCache значение MakeUnique<FPrecacheGraphicsPipelineCache>(GPSOPrecacheKeepInMemoryGraphicsMaxNum)
5316 Записывает в GPrecacheComputePipelineCache значение MakeUnique<FPrecacheComputePipelineCache>(GPSOPrecacheKeepInMemoryComputeMaxNum)
```

<a id="sym-1513905"></a>

## PipelineStateCache::Shutdown

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 5319 · function

```
void PipelineStateCache::Shutdown()
```

AST · строки 5319–5343

```
5321 Вызывает WaitForAllTasks()
5323 Ветка препроцессора — #if RHI_RAYTRACING
5324   Вызывает GRayTracingPipelineCache.Shutdown()
5327 Вызывает GComputePipelineCache.Shutdown()
5328 Вызывает GWorkGraphPipelineCache.Shutdown()
5329 Вызывает GGraphicsPipelineCache.Shutdown()
5331 Вызывает FPipelineFileCacheManager::Shutdown()
5333 Перебор — for (auto Pair : GVertexDeclarationCache)
5335   Вызывает Pair.Value->Release()
5337 Вызывает GVertexDeclarationCache.Empty()
5339 Вызывает GPSOPrecacheThreadPool.ShutdownThreadPool()
5341 Вызывает GPrecacheGraphicsPipelineCache.Reset()
5342 Вызывает GPrecacheComputePipelineCache.Reset()
```

<a id="sym-1513906"></a>

## PipelineStateCache::GetOrCreateVertexDeclaration

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 5345 · function

```
FRHIVertexDeclaration * PipelineStateCache::GetOrCreateVertexDeclaration(const FVertexDeclarationElementList & Elements)
```

AST · строки 5345–5362

```
5347 Объявляет — uint32 Key = FCrc::MemCrc_DEPRECATED(Elements.GetData(), Elements.Num() * sizeof(FVertexElement));
5349 Объявляет — FScopeLock ScopeLock(&GVertexDeclarationLock);
5350 Объявляет — FRHIVertexDeclaration** Found = GVertexDeclarationCache.Find(Key);
5351 Если (Found)
5353   Возвращает *Found
5356 Объявляет — FVertexDeclarationRHIRef NewDeclaration = RHICreateVertexDeclaration(Elements);
5359 Вызывает NewDeclaration->AddRef()
5360 Вызывает GVertexDeclarationCache.Add(Key, NewDeclaration)
5361 Возвращает NewDeclaration
```

<a id="sym-1513907"></a>

## PipelineStateCache::GetPipelineStates

Source/Runtime/RHI/Private/PipelineStateCache.cpp, строка 5364 · function

```
void PipelineStateCache::GetPipelineStates(TArray<TRefCountPtr<FRHIResource>> & Out,bool bConsolidateCaches,UE::FTimeout ConsolidationTimeout)
```

AST · строки 5364–5372

```
5366 Вызывает GComputePipelineCache.GetResources(Out, bConsolidateCaches, ConsolidationTimeout)
5367 Вызывает GGraphicsPipelineCache.GetResources(Out, bConsolidateCaches, ConsolidationTimeout)
5368 Вызывает GWorkGraphPipelineCache.GetResources(Out, bConsolidateCaches, ConsolidationTimeout)
5369 Ветка препроцессора — #if RHI_RAYTRACING
5370   Вызывает GRayTracingPipelineCache.GetResources(Out)
```

<a id="sym-1513908"></a>

## IMPLEMENT_MODULE

Source/Runtime/RHI/Private/RHI.cpp, строка 35 · prototype

```
IMPLEMENT_MODULE(FDefaultModuleImpl,RHI)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1513909"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/RHI/Private/RHI.cpp, строка 38 · prototype

```
DEFINE_LOG_CATEGORY(LogRHI)
```

[Одноимённые определения макроса](macros.md#macro-422)

Комментарий исходника

```
RHI Logging.
```

<a id="sym-1513910"></a>

## IMPLEMENT_TYPE_LAYOUT

Source/Runtime/RHI/Private/RHI.cpp, строка 40 · prototype

```
IMPLEMENT_TYPE_LAYOUT(FRHIUniformBufferLayoutInitializer)
```

[Одноимённые определения макроса](macros.md#macro-678)

<a id="sym-1513911"></a>

## IMPLEMENT_TYPE_LAYOUT

Source/Runtime/RHI/Private/RHI.cpp, строка 41 · prototype

```
IMPLEMENT_TYPE_LAYOUT(FRHIUniformBufferResourceInitializer)
```

[Одноимённые определения макроса](macros.md#macro-678)

<a id="sym-1513912"></a>

## __anon177410c80102

Source/Runtime/RHI/Private/RHI.cpp, строка 71 · function

```
__anon177410c80102(const TArray<FString>& Args, UWorld* World)
```

Лямбда AST · строки 71–81

```
70 Захват лямбды — []
72 Если (Args.Num() > 0)
74   Объявляет — const bool bEnabled = Args[0].ToBool();
75   Вызывает FDynamicRHI::EnableIdealGPUCaptureOptions(bEnabled)
77 Иначе
79   Вызывает UE_LOGF(LogRHI, Display, "Usage: r.RHISetGPUCaptureOptions 0 or r.RHISetGPUCaptureOptions 1")
```

<a id="sym-1513913"></a>

## DumpRHIMemory

Source/Runtime/RHI/Private/RHI.cpp, строка 87 · function

```
void DumpRHIMemory(FOutputDevice & OutputDevice)
```

AST · строки 87–106

```
89 Объявляет — TArray<FStatMessage> Stats;
90 Вызывает GetPermanentStats(Stats)
92 Объявляет — FName NAME_STATGROUP_RHI(FStatGroup_STATGROUP_RHI::GetGroupName());
93 Вызывает OutputDevice.Logf(TEXT("RHI resource memory (not tracked by our allocator)"))
94 Объявляет — int64 TotalMemory = 0;
95 Цикл — for (int32 Index = 0; Index < Stats.Num(); Index++)
97   Объявляет — FStatMessage const& Meta = Stats[Index];
98   Объявляет — FName LastGroup = Meta.NameAndInfo.GetGroupName();
99   Если (LastGroup == NAME_STATGROUP_RHI && Meta.NameAndInfo.GetFlag(EStatMetaFlags::IsMemory))
101     Вызывает OutputDevice.Logf(TEXT("%s"), *FStatsUtils::DebugPrint(Meta))
102     Обновляет TotalMemory операцией += с Meta.GetValue_int64()
105 Вызывает OutputDevice.Logf(TEXT("%.3fMB total"), TotalMemory / 1024.f / 1024.f)
```

<a id="sym-1513914"></a>

## FClearValueBinding::None

Source/Runtime/RHI/Private/RHI.cpp, строка 117 · prototype

```
const FClearValueBinding FClearValueBinding::None(EClearBinding::ENoneBound)
```

Комментарий исходника

```
DO NOT USE THE STATIC FLINEARCOLORS TO INITIALIZE THIS STUFF.
Static init order is undefined and you will likely end up with bad values on some platforms.
```

<a id="sym-1513915"></a>

## FRHIDrawStatsCategory::FRHIDrawStatsCategory

Source/Runtime/RHI/Private/RHI.cpp, строка 132 · function

```
FRHIDrawStatsCategory::FRHIDrawStatsCategory(FName InName)
```

AST · строки 132–141

```
133 Инициализирует — : Name(InName) , Index(GetManager().NumCategory++)
136 Вызывает check(Index < MAX_DRAWCALL_CATEGORY)
137 Если (Index < MAX_DRAWCALL_CATEGORY)
139   Записывает в GetManager().Array[Index] значение this
```

<a id="sym-1513916"></a>

## FRHIDrawStatsCategory::FManager::FManager

Source/Runtime/RHI/Private/RHI.cpp, строка 143 · function

```
FRHIDrawStatsCategory::FManager::FManager()
```

Границы Ctags · строки 143–148

```
146 Вызывает FMemory::Memzero(Array)
147 Вызывает FMemory::Memzero(DisplayCounts)
```

<a id="sym-1513917"></a>

## FRHIDrawStatsCategory::GetManager

Source/Runtime/RHI/Private/RHI.cpp, строка 150 · function

```
FRHIDrawStatsCategory::FManager & FRHIDrawStatsCategory::GetManager()
```

Границы Ctags · строки 150–156

```
154 Объявляет — static FManager Manager;
155 Возвращает Manager
```

<a id="sym-1513918"></a>

## FRHIDrawStatsCategory::FManager::AccumulateFrameStats

Source/Runtime/RHI/Private/RHI.cpp, строка 158 · function

```
void FRHIDrawStatsCategory::FManager::AccumulateFrameStats(FDrawCounts const & NewCounts)
```

Границы Ctags · строки 158–189

```
161 Цикл — for (int32 GPUIndex = 0; GPUIndex < CurrentCounts.Num(); ++GPUIndex)
163   Объявляет — FDrawCountsPerGPU & Dst = CurrentCounts[GPUIndex];
164   Объявляет — FDrawCountsPerGPU const& Src = NewCounts[GPUIndex];
166   Цикл — for (int32 CategoryIndex = 0; CategoryIndex < Src.Num(); ++CategoryIndex)
168     Записывает в Dst[CategoryIndex] значение FMath::Max(Dst[CategoryIndex], Src[CategoryIndex])
173 Объявляет — constexpr float TimeoutSeconds = 0.5;
174 Объявляет — static double LastTime = 0.0;
175 Объявляет — double CurrentTime = FPlatformTime::Seconds();
177 Если (CurrentTime - LastTime > TimeoutSeconds)
179   Записывает в LastTime значение CurrentTime
182   Объявляет — FScopeLock Lock(&DisplayCountsCS);
183   Записывает в DisplayCounts значение CurrentCounts
187   Записывает в CurrentCounts значение {}
```

<a id="sym-1513919"></a>

## FVertexElement::ToString

Source/Runtime/RHI/Private/RHI.cpp, строка 201 · function

```
FString FVertexElement::ToString() const
```

AST · строки 201–211

```
203 Возвращает FString::Printf(TEXT("<%u %u %u %u %u %u>") , uint32(StreamIndex) , uint32(Offset) , uint32(Type) , uint32(AttributeIndex) , uint32(Stride) , uint32(bUseInstanceIndex) )
```

<a id="sym-1513920"></a>

## FVertexElement::FromString

Source/Runtime/RHI/Private/RHI.cpp, строка 213 · function

```
void FVertexElement::FromString(const FString & InSrc)
```

AST · строки 213–216

```
215 Вызывает FromString(FStringView(InSrc))
```

<a id="sym-1513921"></a>

## FVertexElement::FromString

Source/Runtime/RHI/Private/RHI.cpp, строка 218 · function

```
void FVertexElement::FromString(const FStringView & InSrc)
```

AST · строки 218–235

```
220 Объявляет — constexpr int32 PartCount = 6;
222 Объявляет — TArray<FStringView, TInlineAllocator<PartCount>> Parts;
223 Вызывает UE::String::ParseTokensMultiple(InSrc.TrimStartAndEnd(), {TEXT('\r'), TEXT('\n'), TEXT('\t'), TEXT('<'), TEXT('>'), TEXT(' ')}, [&Parts](FStringView Part) { if (!Part.IsEmpty()) { Parts.Add(Part); } })
226 Вызывает check(Parts.Num() == PartCount && sizeof(Type) == 1)
227 Объявляет — const FStringView* PartIt = Parts.GetData();
228 Вызывает LexFromString(StreamIndex, *PartIt++)
229 Вызывает LexFromString(Offset, *PartIt++)
230 Вызывает LexFromString((uint8&)Type, *PartIt++)
231 Вызывает LexFromString(AttributeIndex, *PartIt++)
232 Вызывает LexFromString(Stride, *PartIt++)
233 Вызывает LexFromString(bUseInstanceIndex, *PartIt++)
234 Вызывает check(Parts.GetData() + PartCount == PartIt)
```

<a id="sym-1513922"></a>

## FVertexElement::FromString::__anon177410c80202

Source/Runtime/RHI/Private/RHI.cpp, строка 224 · function

```
FVertexElement::FromString::__anon177410c80202(FStringView Part)
```

Лямбда AST · строки 224–224

```
224 Захват лямбды — [&Parts]
224 Если (!Part.IsEmpty())
224   Вызывает Parts.Add(Part)
```

<a id="sym-1513923"></a>

## GetTypeHash

Source/Runtime/RHI/Private/RHI.cpp, строка 237 · function

```
uint32 GetTypeHash(const FSamplerStateInitializerRHI & Initializer)
```

AST · строки 237–250

```
239 Объявляет — uint32 Hash = GetTypeHash(Initializer.Filter);
240 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Initializer.AddressU))
241 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Initializer.AddressV))
242 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Initializer.AddressW))
243 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Initializer.MipBias))
244 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Initializer.MinMipLevel))
245 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Initializer.MaxMipLevel))
246 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Initializer.MaxAnisotropy))
247 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Initializer.BorderColor))
248 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Initializer.SamplerComparisonFunction))
249 Возвращает Hash
```

<a id="sym-1513924"></a>

## operator ==

Source/Runtime/RHI/Private/RHI.cpp, строка 252 · function

```
bool operator ==(const FSamplerStateInitializerRHI & A,const FSamplerStateInitializerRHI & B)
```

AST · строки 252–266

```
254 Объявляет — bool bSame = A.Filter == B.Filter && A.AddressU == B.AddressU && A.AddressV == B.AddressV && A.AddressW == B.AddressW && A.MipBias == B.MipBias && A.MinMipLevel == B.MinMipLevel && A.MaxMipLevel == B.MaxMipLevel && A.MaxAnisotropy == B.MaxAnisotropy && A.BorderColor == B.BorderColor && A.SamplerComparisonFunction == B.SamplerComparisonFunction;
265 Возвращает bSame
```

<a id="sym-1513925"></a>

## GetTypeHash

Source/Runtime/RHI/Private/RHI.cpp, строка 268 · function

```
uint32 GetTypeHash(const FRasterizerStateInitializerRHI & Initializer)
```

AST · строки 268–277

```
270 Объявляет — uint32 Hash = GetTypeHash(Initializer.FillMode);
271 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Initializer.CullMode))
272 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Initializer.DepthBias))
273 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Initializer.SlopeScaleDepthBias))
274 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Initializer.DepthClipMode))
275 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Initializer.bAllowMSAA))
276 Возвращает Hash
```

<a id="sym-1513926"></a>

## operator ==

Source/Runtime/RHI/Private/RHI.cpp, строка 279 · function

```
bool operator ==(const FRasterizerStateInitializerRHI & A,const FRasterizerStateInitializerRHI & B)
```

AST · строки 279–289

```
281 Объявляет — bool bSame = A.FillMode == B.FillMode && A.CullMode == B.CullMode && A.DepthBias == B.DepthBias && A.SlopeScaleDepthBias == B.SlopeScaleDepthBias && A.DepthClipMode == B.DepthClipMode && A.bAllowMSAA == B.bAllowMSAA;
288 Возвращает bSame
```

<a id="sym-1513927"></a>

## GetTypeHash

Source/Runtime/RHI/Private/RHI.cpp, строка 291 · function

```
uint32 GetTypeHash(const FDepthStencilStateInitializerRHI & Initializer)
```

AST · строки 291–308

```
293 Объявляет — uint32 Hash = GetTypeHash(Initializer.bEnableDepthWrite);
294 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Initializer.DepthTest))
295 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Initializer.bEnableFrontFaceStencil))
296 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Initializer.FrontFaceStencilTest))
297 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Initializer.FrontFaceStencilFailStencilOp))
298 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Initializer.FrontFaceDepthFailStencilOp))
299 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Initializer.FrontFacePassStencilOp))
300 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Initializer.bEnableBackFaceStencil))
301 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Initializer.BackFaceStencilTest))
302 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Initializer.BackFaceStencilFailStencilOp))
303 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Initializer.BackFaceDepthFailStencilOp))
304 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Initializer.BackFacePassStencilOp))
305 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Initializer.StencilReadMask))
306 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Initializer.StencilWriteMask))
307 Возвращает Hash
```

<a id="sym-1513928"></a>

## operator ==

Source/Runtime/RHI/Private/RHI.cpp, строка 310 · function

```
bool operator ==(const FDepthStencilStateInitializerRHI & A,const FDepthStencilStateInitializerRHI & B)
```

AST · строки 310–328

```
312 Объявляет — bool bSame = A.bEnableDepthWrite == B.bEnableDepthWrite && A.DepthTest == B.DepthTest && A.bEnableFrontFaceStencil == B.bEnableFrontFaceStencil && A.FrontFaceStencilTest == B.FrontFaceStencilTest && A.FrontFaceStencilFailStencilOp == B.FrontFaceStencilFailStencilOp && A.FrontFaceDepthFailStencilOp == B.FrontFaceDepthFailStencilOp && A.FrontFacePassStencilOp == B.FrontFacePassStencilOp && A.bEnableBackFaceStencil == B.bEnableBackFaceStencil && A.BackFaceStencilTest == B.BackFaceStencilTest && A.BackFaceStencilFailStencilOp == B.BackFaceStencilFailStencilOp && A.BackFaceDepthFailStencilOp == B.BackFaceDepthFailStencilOp && A.BackFacePassStencilOp == B.BackFacePassStencilOp && A.StencilReadMask == B.StencilReadMask && A.StencilWriteMask == B.StencilWriteMask;
327 Возвращает bSame
```

<a id="sym-1513929"></a>

## FDepthStencilStateInitializerRHI::ToString

Source/Runtime/RHI/Private/RHI.cpp, строка 330 · function

```
FString FDepthStencilStateInitializerRHI::ToString() const
```

AST · строки 330–355

```
332 Возвращает FString::Printf(TEXT("<%u %u ") , uint32(!!bEnableDepthWrite) , uint32(DepthTest) ) + FString::Printf(TEXT("%u %u %u %u %u ") , uint32(!!bEnableFrontFaceStencil) , uint32(FrontFaceStencilTest) , uint32(FrontFaceStencilFailStencilOp) , uint32(FrontFaceDepthFailStencilOp) , uint32(FrontFacePassStencilOp) ) + FString::Printf(TEXT("%u %u %u %u %u ") , uint32(!!bEnableBackFaceStencil) , uint32(BackFaceStencilTest) , uint32(BackFaceStencilFailStencilOp) , uint32(BackFaceDepthFailStencilOp) , uint32(BackFacePassStencilOp) ) + FString::Printf(TEXT("%u %u>") , uint32(StencilReadMask) , uint32(StencilWriteMask) )
```

<a id="sym-1513930"></a>

## FDepthStencilStateInitializerRHI::FromString

Source/Runtime/RHI/Private/RHI.cpp, строка 357 · function

```
void FDepthStencilStateInitializerRHI::FromString(const FString & InSrc)
```

AST · строки 357–360

```
359 Вызывает FromString(FStringView(InSrc))
```

<a id="sym-1513931"></a>

## FDepthStencilStateInitializerRHI::FromString

Source/Runtime/RHI/Private/RHI.cpp, строка 362 · function

```
void FDepthStencilStateInitializerRHI::FromString(const FStringView & InSrc)
```

AST · строки 362–393

```
364 Объявляет — constexpr int32 PartCount = 14;
366 Объявляет — TArray<FStringView, TInlineAllocator<PartCount>> Parts;
367 Вызывает UE::String::ParseTokensMultiple(InSrc.TrimStartAndEnd(), {TEXT('\r'), TEXT('\n'), TEXT('\t'), TEXT('<'), TEXT('>'), TEXT(' ')}, [&Parts](FStringView Part) { if (!Part.IsEmpty()) { Parts.Add(Part); } })
370 Вызывает check(Parts.Num() == PartCount && sizeof(bool) == 1 && sizeof(FrontFaceStencilFailStencilOp) == 1 && sizeof(BackFaceStencilTest) == 1 && sizeof(BackFaceDepthFailStencilOp) == 1)
372 Объявляет — const FStringView* PartIt = Parts.GetData();
374 Вызывает LexFromString((uint8&)bEnableDepthWrite, *PartIt++)
375 Вызывает LexFromString((uint8&)DepthTest, *PartIt++)
377 Вызывает LexFromString((uint8&)bEnableFrontFaceStencil, *PartIt++)
378 Вызывает LexFromString((uint8&)FrontFaceStencilTest, *PartIt++)
379 Вызывает LexFromString((uint8&)FrontFaceStencilFailStencilOp, *PartIt++)
380 Вызывает LexFromString((uint8&)FrontFaceDepthFailStencilOp, *PartIt++)
381 Вызывает LexFromString((uint8&)FrontFacePassStencilOp, *PartIt++)
383 Вызывает LexFromString((uint8&)bEnableBackFaceStencil, *PartIt++)
384 Вызывает LexFromString((uint8&)BackFaceStencilTest, *PartIt++)
385 Вызывает LexFromString((uint8&)BackFaceStencilFailStencilOp, *PartIt++)
386 Вызывает LexFromString((uint8&)BackFaceDepthFailStencilOp, *PartIt++)
387 Вызывает LexFromString((uint8&)BackFacePassStencilOp, *PartIt++)
389 Вызывает LexFromString(StencilReadMask, *PartIt++)
390 Вызывает LexFromString(StencilWriteMask, *PartIt++)
392 Вызывает check(Parts.GetData() + PartCount == PartIt)
```

<a id="sym-1513932"></a>

## FDepthStencilStateInitializerRHI::FromString::__anon177410c80302

Source/Runtime/RHI/Private/RHI.cpp, строка 368 · function

```
FDepthStencilStateInitializerRHI::FromString::__anon177410c80302(FStringView Part)
```

Лямбда AST · строки 368–368

```
368 Захват лямбды — [&Parts]
368 Если (!Part.IsEmpty())
368   Вызывает Parts.Add(Part)
```

<a id="sym-1513933"></a>

## FBlendStateInitializerRHI::ToString

Source/Runtime/RHI/Private/RHI.cpp, строка 395 · function

```
FString FBlendStateInitializerRHI::ToString() const
```

AST · строки 395–404

```
397 Объявляет — FString Result = "<";
398 Цикл — for (int32 Index = 0; Index < MaxSimultaneousRenderTargets; Index++)
400   Обновляет Result операцией += с RenderTargets[Index].ToString()
402 Обновляет Result операцией += с FString::Printf(TEXT("%d %d>"), uint32(!!bUseIndependentRenderTargetBlendStates), uint32(!!bUseAlphaToCoverage))
403 Возвращает Result
```

<a id="sym-1513934"></a>

## FBlendStateInitializerRHI::FromString

Source/Runtime/RHI/Private/RHI.cpp, строка 406 · function

```
void FBlendStateInitializerRHI::FromString(const FString & InSrc)
```

AST · строки 406–409

```
408 Вызывает FromString(FStringView(InSrc))
```

<a id="sym-1513935"></a>

## FBlendStateInitializerRHI::FromString

Source/Runtime/RHI/Private/RHI.cpp, строка 411 · function

```
void FBlendStateInitializerRHI::FromString(const FStringView & InSrc)
```

AST · строки 411–442

```
414 Объявляет — constexpr int32 BackwardCompatiblePartCount = MaxSimultaneousRenderTargets * FRenderTarget::NUM_STRING_FIELDS + 1;
415 Объявляет — constexpr int32 PartCount = BackwardCompatiblePartCount + 1;
417 Объявляет — TArray<FStringView, TInlineAllocator<PartCount>> Parts;
418 Вызывает UE::String::ParseTokensMultiple(InSrc.TrimStartAndEnd(), {TEXT('\r'), TEXT('\n'), TEXT('\t'), TEXT('<'), TEXT('>'), TEXT(' ')}, [&Parts](FStringView Part) { if (!Part.IsEmpty()) { Parts.Add(Part); } })
421 Вызывает checkf((Parts.Num() == PartCount || Parts.Num() == BackwardCompatiblePartCount) && sizeof(bool) == 1, TEXT("Expecting %d (or %d, for an older format) parts in the blendstate string, got %d"), PartCount, BackwardCompatiblePartCount, Parts.Num())
423 Объявляет — bool bHasAlphaToCoverageField = Parts.Num() == PartCount;
425 Объявляет — const FStringView* PartIt = Parts.GetData();
426 Цикл — for (int32 Index = 0; Index < MaxSimultaneousRenderTargets; Index++)
428   Вызывает RenderTargets[Index].FromString(MakeArrayView(PartIt, FRenderTarget::NUM_STRING_FIELDS))
429   Обновляет PartIt операцией += с FRenderTarget::NUM_STRING_FIELDS
431 Вызывает LexFromString((int8&)bUseIndependentRenderTargetBlendStates, *PartIt++)
432 Если (bHasAlphaToCoverageField)
434   Вызывает LexFromString((int8&)bUseAlphaToCoverage, *PartIt++)
435   Вызывает check(Parts.GetData() + PartCount == PartIt)
437 Иначе
439   Записывает в bUseAlphaToCoverage значение false
440   Вызывает check(Parts.GetData() + BackwardCompatiblePartCount == PartIt)
```

<a id="sym-1513936"></a>

## FBlendStateInitializerRHI::FromString::__anon177410c80402

Source/Runtime/RHI/Private/RHI.cpp, строка 419 · function

```
FBlendStateInitializerRHI::FromString::__anon177410c80402(FStringView Part)
```

Лямбда AST · строки 419–419

```
419 Захват лямбды — [&Parts]
419 Если (!Part.IsEmpty())
419   Вызывает Parts.Add(Part)
```

<a id="sym-1513937"></a>

## GetTypeHash

Source/Runtime/RHI/Private/RHI.cpp, строка 444 · function

```
uint32 GetTypeHash(const FBlendStateInitializerRHI & Initializer)
```

AST · строки 444–454

```
446 Объявляет — uint32 Hash = GetTypeHash(Initializer.bUseIndependentRenderTargetBlendStates);
447 Записывает в Hash значение HashCombine(Hash, Initializer.bUseAlphaToCoverage)
448 Цикл — for (int32 i = 0; i < MaxSimultaneousRenderTargets; ++i)
450   Записывает в Hash значение HashCombine(Hash, GetTypeHash(Initializer.RenderTargets[i]))
453 Возвращает Hash
```

<a id="sym-1513938"></a>

## operator ==

Source/Runtime/RHI/Private/RHI.cpp, строка 456 · function

```
bool operator ==(const FBlendStateInitializerRHI & A,const FBlendStateInitializerRHI & B)
```

AST · строки 456–465

```
458 Объявляет — bool bSame = A.bUseIndependentRenderTargetBlendStates == B.bUseIndependentRenderTargetBlendStates;
459 Записывает в bSame значение bSame && A.bUseAlphaToCoverage == B.bUseAlphaToCoverage
460 Цикл — for (int32 i = 0; i < MaxSimultaneousRenderTargets && bSame; ++i)
462   Записывает в bSame значение bSame && A.RenderTargets[i] == B.RenderTargets[i]
464 Возвращает bSame
```

<a id="sym-1513939"></a>

## FBlendStateInitializerRHI::FRenderTarget::ToString

Source/Runtime/RHI/Private/RHI.cpp, строка 468 · function

```
FString FBlendStateInitializerRHI::FRenderTarget::ToString() const
```

Границы Ctags · строки 468–479

```
470 Возвращает FString::Printf(TEXT("%u %u %u %u %u %u %u ") , uint32(ColorBlendOp) , uint32(ColorSrcBlend) , uint32(ColorDestBlend) , uint32(AlphaBlendOp) , uint32(AlphaSrcBlend) , uint32(AlphaDestBlend) , uint32(ColorWriteMask) )
```

<a id="sym-1513940"></a>

## FBlendStateInitializerRHI::FRenderTarget::FromString

Source/Runtime/RHI/Private/RHI.cpp, строка 481 · function

```
void FBlendStateInitializerRHI::FRenderTarget::FromString(const TArray<FString> & Parts,int32 Index)
```

Границы Ctags · строки 481–491

```
483 Вызывает check(Index + NUM_STRING_FIELDS <= Parts.Num())
484 Вызывает LexFromString((uint8&)ColorBlendOp, *Parts[Index++])
485 Вызывает LexFromString((uint8&)ColorSrcBlend, *Parts[Index++])
486 Вызывает LexFromString((uint8&)ColorDestBlend, *Parts[Index++])
487 Вызывает LexFromString((uint8&)AlphaBlendOp, *Parts[Index++])
488 Вызывает LexFromString((uint8&)AlphaSrcBlend, *Parts[Index++])
489 Вызывает LexFromString((uint8&)AlphaDestBlend, *Parts[Index++])
490 Вызывает LexFromString((uint8&)ColorWriteMask, *Parts[Index++])
```

<a id="sym-1513941"></a>

## FBlendStateInitializerRHI::FRenderTarget::FromString

Source/Runtime/RHI/Private/RHI.cpp, строка 493 · function

```
void FBlendStateInitializerRHI::FRenderTarget::FromString(TArrayView<const FStringView> Parts)
```

Границы Ctags · строки 493–504

```
495 Вызывает check(Parts.Num() == NUM_STRING_FIELDS)
496 Объявляет — const FStringView* PartIt = Parts.GetData();
497 Вызывает LexFromString((uint8&)ColorBlendOp, *PartIt++)
498 Вызывает LexFromString((uint8&)ColorSrcBlend, *PartIt++)
499 Вызывает LexFromString((uint8&)ColorDestBlend, *PartIt++)
500 Вызывает LexFromString((uint8&)AlphaBlendOp, *PartIt++)
501 Вызывает LexFromString((uint8&)AlphaSrcBlend, *PartIt++)
502 Вызывает LexFromString((uint8&)AlphaDestBlend, *PartIt++)
503 Вызывает LexFromString((uint8&)ColorWriteMask, *PartIt++)
```

<a id="sym-1513942"></a>

## GetTypeHash

Source/Runtime/RHI/Private/RHI.cpp, строка 506 · function

```
uint32 GetTypeHash(const FBlendStateInitializerRHI::FRenderTarget & Initializer)
```

AST · строки 506–516

```
508 Объявляет — uint32 Hash = GetTypeHash(Initializer.ColorBlendOp);
509 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Initializer.ColorDestBlend))
510 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Initializer.ColorSrcBlend))
511 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Initializer.AlphaBlendOp))
512 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Initializer.AlphaDestBlend))
513 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Initializer.AlphaSrcBlend))
514 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Initializer.ColorWriteMask))
515 Возвращает Hash
```

<a id="sym-1513943"></a>

## operator ==

Source/Runtime/RHI/Private/RHI.cpp, строка 518 · function

```
bool operator ==(const FBlendStateInitializerRHI::FRenderTarget & A,const FBlendStateInitializerRHI::FRenderTarget & B)
```

AST · строки 518–529

```
520 Объявляет — bool bSame = A.ColorBlendOp == B.ColorBlendOp && A.ColorDestBlend == B.ColorDestBlend && A.ColorSrcBlend == B.ColorSrcBlend && A.AlphaBlendOp == B.AlphaBlendOp && A.AlphaDestBlend == B.AlphaDestBlend && A.AlphaSrcBlend == B.AlphaSrcBlend && A.ColorWriteMask == B.ColorWriteMask;
528 Возвращает bSame
```

<a id="sym-1513944"></a>

## FRHIResource::GetResourceInfo

Source/Runtime/RHI/Private/RHI.cpp, строка 537 · function

```
bool FRHIResource::GetResourceInfo(FRHIResourceInfo & OutResourceInfo) const
```

AST · строки 537–541

```
539 Записывает в OutResourceInfo значение FRHIResourceInfo{}
540 Возвращает false
```

<a id="sym-1513945"></a>

## FRHIResource::BeginTrackingResource

Source/Runtime/RHI/Private/RHI.cpp, строка 543 · function

```
void FRHIResource::BeginTrackingResource(FRHIResource * InResource)
```

AST · строки 543–558

```
545 Если (GRHITrackingResources)
547   Вызывает LLM_SCOPE_BYNAME(TEXT("RHIMisc/ResourceTracking"))
548   Вызывает LLM_TAGSET_SCOPE_CLEAR(ELLMTagSet::Assets)
549   Вызывает LLM_TAGSET_SCOPE_CLEAR(ELLMTagSet::AssetClasses)
550   Вызывает UE_TRACE_METADATA_CLEAR_SCOPE()
552   Объявляет — FScopeLock Lock(&GRHIResourceTrackingCriticalSection);
554   Записывает в InResource->bBeingTracked значение true
556   Вызывает GRHITrackedResources.Add(InResource)
```

<a id="sym-1513946"></a>

## FRHIResource::EndTrackingResource

Source/Runtime/RHI/Private/RHI.cpp, строка 560 · function

```
void FRHIResource::EndTrackingResource(FRHIResource * InResource)
```

AST · строки 560–572

```
562 Если (InResource->bBeingTracked)
564   Вызывает LLM_SCOPE_BYNAME(TEXT("RHIMisc/ResourceTracking"))
565   Вызывает LLM_TAGSET_SCOPE_CLEAR(ELLMTagSet::Assets)
566   Вызывает LLM_TAGSET_SCOPE_CLEAR(ELLMTagSet::AssetClasses)
567   Вызывает UE_TRACE_METADATA_CLEAR_SCOPE()
568   Объявляет — FScopeLock Lock(&GRHIResourceTrackingCriticalSection);
569   Вызывает GRHITrackedResources.Remove(InResource)
570   Записывает в InResource->bBeingTracked значение false
```

<a id="sym-1513947"></a>

## FRHIResource::StartTrackingAllResources

Source/Runtime/RHI/Private/RHI.cpp, строка 574 · function

```
void FRHIResource::StartTrackingAllResources()
```

Выполняет присваивание GRHITrackingResources из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 574–577

```
576 Записывает в GRHITrackingResources значение true
```

<a id="sym-1513948"></a>

## FRHIResource::StopTrackingAllResources

Source/Runtime/RHI/Private/RHI.cpp, строка 579 · function

```
void FRHIResource::StopTrackingAllResources()
```

AST · строки 579–595

```
581 Вызывает LLM_SCOPE_BYNAME(TEXT("RHIMisc/ResourceTracking"))
582 Вызывает LLM_TAGSET_SCOPE_CLEAR(ELLMTagSet::Assets)
583 Вызывает LLM_TAGSET_SCOPE_CLEAR(ELLMTagSet::AssetClasses)
584 Вызывает UE_TRACE_METADATA_CLEAR_SCOPE()
585 Объявляет — FScopeLock Lock(&GRHIResourceTrackingCriticalSection);
586 Перебор — for (FRHIResource* Resource : GRHITrackedResources)
588   Если (Resource)
590     Записывает в Resource->bBeingTracked значение false
593 Вызывает GRHITrackedResources.Empty()
594 Записывает в GRHITrackingResources значение false
```

<a id="sym-1513949"></a>

## ParseBooleanFilter

Source/Runtime/RHI/Private/RHI.cpp, строка 604 · function

```
EBooleanFilter ParseBooleanFilter(const FString & InText)
```

AST · строки 604–619

```
606 Если (InText.Equals(TEXT("No"), ESearchCase::IgnoreCase))
608   Возвращает EBooleanFilter::No
610 Если (InText.Equals(TEXT("Yes"), ESearchCase::IgnoreCase))
612   Возвращает EBooleanFilter::Yes
614 Если (InText.Equals(TEXT("All"), ESearchCase::IgnoreCase))
616   Возвращает EBooleanFilter::All
618 Возвращает EBooleanFilter::No
```

<a id="sym-1513950"></a>

## __anon177410c80502

Source/Runtime/RHI/Private/RHI.cpp, строка 625 · function

```
__anon177410c80502(const TArray<FString>& Args, UWorld*, FOutputDevice& OutputDevice)
```

Лямбда AST · строки 625–667

```
624 Захват лямбды — []
626 Объявляет — int32 ResourceCounts[RRT_Num]{};
627 Объявляет — int32 TotalResources{};
629 Объявляет — FRHIResourceInfo ResourceInfo;
632 Объявляет — FScopeLock Lock(&GRHIResourceTrackingCriticalSection);
634 Записывает в TotalResources значение GRHITrackedResources.Num()
636 Перебор — for (const FRHIResource* Resource : GRHITrackedResources)
638   Если (Resource)
640     Объявляет — ERHIResourceType ResourceType = Resource->GetType();
641     Если (ResourceType > 0 && ResourceType < RRT_Num)
643       Операция — ResourceCounts[ResourceType]++
649 Объявляет — FBufferedOutputDevice BufferedOutput;
650 Объявляет — FName CategoryName("RHIResources");
652 Вызывает BufferedOutput.CategorizedLogf(CategoryName, ELogVerbosity::Log, TEXT("RHIResource Counts"))
654 Цикл — for (int32 Index = 0; Index < RRT_Num; Index++)
656   Объявляет — const int32 CurrentCount = ResourceCounts[Index];
657   Если (CurrentCount > 0)
659     Вызывает BufferedOutput.CategorizedLogf(CategoryName, ELogVerbosity::Log, TEXT("%s: %d"), StringFromRHIResourceType((ERHIResourceType)Index), CurrentCount)
664 Вызывает BufferedOutput.CategorizedLogf(CategoryName, ELogVerbosity::Log, TEXT("Total: %d"), TotalResources)
666 Вызывает BufferedOutput.RedirectTo(OutputDevice)
```

<a id="sym-1513951"></a>

## RHIInternal::FResourceFlags::GetString

Source/Runtime/RHI/Private/RHI.cpp, строка 691 · function

```
FString RHIInternal::FResourceFlags::GetString()
```

AST · строки 691–741

```
693 Объявляет — FString FlagsString;
694 Объявляет — bool bHasFlag = false;
695 Если (bResident)
697   Обновляет FlagsString операцией += с "Resident"
698   Записывает в bHasFlag значение true
700 Если (bMarkedForDelete)
702   Обновляет FlagsString операцией += с bHasFlag ? " | MarkedForDelete" : "MarkedForDelete"
703   Записывает в bHasFlag значение true
705 Если (bTransient)
707   Обновляет FlagsString операцией += с bHasFlag ? " | Transient" : "Transient"
708   Записывает в bHasFlag значение true
710 Если (bStreaming)
712   Обновляет FlagsString операцией += с bHasFlag ? " | Streaming" : "Streaming"
713   Записывает в bHasFlag значение true
715 Если (bRT)
717   Обновляет FlagsString операцией += с bHasFlag ? " | RT" : "RT"
718   Записывает в bHasFlag значение true
720 Иначе
720   Если (bDS)
722     Обновляет FlagsString операцией += с bHasFlag ? " | DS" : "DS"
723     Записывает в bHasFlag значение true
725 Если (bUAV)
727   Обновляет FlagsString операцией += с bHasFlag ? " | UAV" : "UAV"
728   Записывает в bHasFlag значение true
730 Если (bRTAS)
732   Обновляет FlagsString операцией += с bHasFlag ? " | RTAS" : "RTAS"
733   Записывает в bHasFlag значение true
735 Если (bReserved)
737   Обновляет FlagsString операцией += с bHasFlag ? " | Reserved" : "Reserved"
738   Записывает в bHasFlag значение true
740 Возвращает FlagsString
```

<a id="sym-1513952"></a>

## RHIInternal::GetTrackedResourcesInternal

Source/Runtime/RHI/Private/RHI.cpp, строка 744 · function

```
void RHIInternal::GetTrackedResourcesInternal(const FString & NameFilter,ERHIResourceType TypeFilter,EBooleanFilter TransientFilter,TArray<FResourceEntry> & OutResources,int32 & OutNumberOfResourcesToShow,int32 & OutTotalResourcesWithInfo,int32 & OutTotalTrackedResources,int64 & OutTotalTrackedResourceSize,int64 & OutTotalTrackedTransientResourceSize)
```

AST · строки 744–821

```
747 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(RHIInternal_GetTrackedResourcesInternal)
749 Объявляет — TCHAR ResourceNameBuffer[FName::StringBufferSize];
751 Объявляет — auto ShouldIncludeResource = [&](const FRHIResource* Resource, const FRHIResourceInfo& ResourceInfo) -> bool { if (!NameFilter.IsEmpty()) { if (ResourceInfo.Name.ToString(ResourceNameBuffer) == 0 || UE::String::FindFirst(ResourceNameBuffer, *NameFilter, ESearchCase::IgnoreCase) == INDEX_NONE) { return false; } } if (TypeFilter != RRT_None) { if (TypeFilter == RRT_Texture) { return false; } else if (TypeFilter != ResourceInfo.Type) { return false; } } if (TransientFilter != EBooleanFilter::All) { const bool bAllowedFlag = TransientFilter == EBooleanFilter::Yes ? true : false; if (ResourceInfo.IsTransient != bAllowedFlag) { return false; } } return true; };
782 Вызывает OutResources.Reset()
785 Объявляет — FRHIResourceInfo ResourceInfo;
786 Записывает в OutTotalTrackedResources значение GRHITrackedResources.Num()
788 Перебор — for (const FRHIResource* Resource : GRHITrackedResources)
790   Если (Resource && Resource->GetResourceInfo(ResourceInfo))
792     Записывает в ResourceInfo.bValid значение Resource->IsValid()
794     Если (ShouldIncludeResource(Resource, ResourceInfo))
796       Вызывает OutResources.Emplace(FResourceEntry{ Resource, ResourceInfo })
799     Операция — OutTotalResourcesWithInfo++
800     Если (ResourceInfo.IsTransient)
802       Обновляет OutTotalTrackedTransientResourceSize операцией += с ResourceInfo.VRamAllocation.AllocationSize
804     Иначе
806       Обновляет OutTotalTrackedResourceSize операцией += с ResourceInfo.VRamAllocation.AllocationSize
812 Если (OutNumberOfResourcesToShow < 0 || OutNumberOfResourcesToShow > OutResources.Num())
814   Записывает в OutNumberOfResourcesToShow значение OutResources.Num()
817 Вызывает OutResources.Sort([](const FResourceEntry& EntryA, const FResourceEntry& EntryB) { return EntryA.ResourceInfo.VRamAllocation.AllocationSize > EntryB.ResourceInfo.VRamAllocation.AllocationSize; })
```

<a id="sym-1513953"></a>

## RHIInternal::GetTrackedResourcesInternal::__anon177410c80602

Source/Runtime/RHI/Private/RHI.cpp, строка 752 · function

```
bool RHIInternal::GetTrackedResourcesInternal::__anon177410c80602(const FRHIResource* Resource, const FRHIResourceInfo& ResourceInfo)
```

Лямбда AST · строки 752–780

```
751 Захват лямбды — [&]
753 Если (!NameFilter.IsEmpty())
755   Если (ResourceInfo.Name.ToString(ResourceNameBuffer) == 0 || UE::String::FindFirst(ResourceNameBuffer, *NameFilter, ESearchCase::IgnoreCase) == INDEX_NONE)
757     Возвращает false
760 Если (TypeFilter != RRT_None)
762   Если (TypeFilter == RRT_Texture)
764     Возвращает false
766   Иначе
766     Если (TypeFilter != ResourceInfo.Type)
768       Возвращает false
771 Если (TransientFilter != EBooleanFilter::All)
773   Объявляет — const bool bAllowedFlag = TransientFilter == EBooleanFilter::Yes ? true : false;
774   Если (ResourceInfo.IsTransient != bAllowedFlag)
776     Возвращает false
779 Возвращает true
```

<a id="sym-1513954"></a>

## RHIInternal::GetTrackedResourcesInternal::__anon177410c80702

Source/Runtime/RHI/Private/RHI.cpp, строка 818 · function

```
RHIInternal::GetTrackedResourcesInternal::__anon177410c80702(const FResourceEntry& EntryA, const FResourceEntry& EntryB)
```

Лямбда AST · строки 818–820

```
817 Захват лямбды — []
819 Возвращает EntryA.ResourceInfo.VRamAllocation.AllocationSize > EntryB.ResourceInfo.VRamAllocation.AllocationSize
```

<a id="sym-1513955"></a>

## RHIInternal::GetResourceFlagsInternal

Source/Runtime/RHI/Private/RHI.cpp, строка 823 · function

```
FResourceFlags RHIInternal::GetResourceFlagsInternal(const FResourceEntry & Resource)
```

AST · строки 823–849

```
825 Объявляет — FResourceFlags Flags;
826 Записывает в Flags.bResident значение Resource.ResourceInfo.bResident
827 Записывает в Flags.bMarkedForDelete значение !Resource.ResourceInfo.bValid
828 Записывает в Flags.bTransient значение Resource.ResourceInfo.IsTransient
830 Если (Resource.ResourceInfo.Type == RRT_Texture)
832   Объявляет — FRHITexture* Texture = (FRHITexture*)Resource.Resource;
833   Записывает в Flags.bRT значение EnumHasAnyFlags(Texture->GetFlags(), TexCreate_RenderTargetable)
834   Записывает в Flags.bDS значение EnumHasAnyFlags(Texture->GetFlags(), TexCreate_DepthStencilTargetable)
835   Записывает в Flags.bUAV значение EnumHasAnyFlags(Texture->GetFlags(), TexCreate_UAV)
836   Записывает в Flags.bStreaming значение EnumHasAnyFlags(Texture->GetFlags(), TexCreate_Streamable)
837   Записывает в Flags.bReserved значение EnumHasAnyFlags(Texture->GetFlags(), TexCreate_ReservedResource)
839 Иначе
839   Если (Resource.ResourceInfo.Type == RRT_Buffer)
841     Объявляет — FRHIBuffer* Buffer = (FRHIBuffer*)Resource.Resource;
842     Записывает в Flags.bUAV значение EnumHasAnyFlags((EBufferUsageFlags)Buffer->GetUsage(), BUF_UnorderedAccess)
843     Записывает в Flags.bRTAS значение EnumHasAnyFlags((EBufferUsageFlags)Buffer->GetUsage(), BUF_AccelerationStructure)
844     Записывает в Flags.bReserved значение EnumHasAnyFlags((EBufferUsageFlags)Buffer->GetUsage(), BUF_ReservedResource)
847 Записывает в Flags.bHasFlags значение Flags.bResident || Flags.bMarkedForDelete || Flags.bTransient || Flags.bStreaming || Flags.bRT || Flags.bDS || Flags.bUAV || Flags.bRTAS || Flags.bReserved
848 Возвращает Flags
```

<a id="sym-1513956"></a>

## RHIGetTrackedResourceStats

Source/Runtime/RHI/Private/RHI.cpp, строка 852 · function

```
void RHIGetTrackedResourceStats(TArray<TSharedPtr<FRHIResourceStats>> & OutResourceStats)
```

AST · строки 852–877

```
854 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(RHIGetTrackedResourceStats)
855 Объявляет — FScopeLock Lock(&GRHIResourceTrackingCriticalSection);
857 Объявляет — TArray<RHIInternal::FResourceEntry> Resources;
858 Объявляет — int32 TotalResourcesWithInfo = 0;
859 Объявляет — int32 TotalTrackedResources = 0;
860 Объявляет — int64 TotalTrackedResourceSize = 0;
861 Объявляет — int64 TotalTrackedTransientResourceSize = 0;
862 Объявляет — int32 NumberOfResourcesToShow = -1;
864 Вызывает RHIInternal::GetTrackedResourcesInternal(TEXT(""), ERHIResourceType::RRT_None, EBooleanFilter::All, Resources, NumberOfResourcesToShow, TotalResourcesWithInfo, TotalTrackedResources, TotalTrackedResourceSize, TotalTrackedTransientResourceSize)
866 Вызывает OutResourceStats.SetNum(Resources.Num())
867 Вызывает ParallelFor(Resources.Num(), [&](int32 Index) { const FRHIResource* Resource = Resources[Index].Resource; const FRHIResourceInfo& ResourceInfo = Resources[Index].ResourceInfo; const TCHAR* ResourceType = StringFromRHIResourceType(ResourceInfo.Type); const int64 SizeInBytes = ResourceInfo.VRamAllocation.AllocationSize; RHIInternal::FResourceFlags Flags = GetResourceFlagsInternal(Resources[Index]); OutResourceStats[Index] = MakeShared<FRHIResourceStats>(ResourceInfo.Name, Resource->GetOwnerName(), ResourceType, Flags.GetString(), SizeInBytes, Flags.bResident, Flags.bMarkedForDelete, Flags.bTransient, Flags.bStreaming, Flags.bRT, Flags.bDS, Flags.bUAV, Flags.bRTAS, Flags.bHasFlags); })
```

<a id="sym-1513957"></a>

## RHIGetTrackedResourceStats::__anon177410c80802

Source/Runtime/RHI/Private/RHI.cpp, строка 868 · function

```
RHIGetTrackedResourceStats::__anon177410c80802(int32 Index)
```

Лямбда AST · строки 868–876

```
867 Захват лямбды — [&]
869 Объявляет — const FRHIResource* Resource = Resources[Index].Resource;
870 Объявляет — const FRHIResourceInfo& ResourceInfo = Resources[Index].ResourceInfo;
871 Объявляет — const TCHAR* ResourceType = StringFromRHIResourceType(ResourceInfo.Type);
872 Объявляет — const int64 SizeInBytes = ResourceInfo.VRamAllocation.AllocationSize;
873 Объявляет — RHIInternal::FResourceFlags Flags = GetResourceFlagsInternal(Resources[Index]);
874 Записывает в OutResourceStats[Index] значение MakeShared<FRHIResourceStats>(ResourceInfo.Name, Resource->GetOwnerName(), ResourceType, Flags.GetString(), SizeInBytes, Flags.bResident, Flags.bMarkedForDelete, Flags.bTransient, Flags.bStreaming, Flags.bRT, Flags.bDS, Flags.bUAV, Flags.bRTAS, Flags.bHasFlags)
```

<a id="sym-1513958"></a>

## RHIDumpResourceMemory

Source/Runtime/RHI/Private/RHI.cpp, строка 879 · function

```
void RHIDumpResourceMemory(const FString & NameFilter,ERHIResourceType TypeFilter,EBooleanFilter TransientFilter,int32 NumberOfResourcesToShow,bool bUseCSVOutput,bool bSummaryOutput,bool bOutputToCSVFile,FBufferedOutputDevice & BufferedOutput)
```

AST · строки 879–1034

```
881 Объявляет — FArchive* CSVFile{ nullptr };
882 Если (bOutputToCSVFile)
884   Объявляет — const FString Filename = FString::Printf(TEXT("%srhiDumpResourceMemory-%s.csv"), *FPaths::ProfilingDir(), *FDateTime::Now().ToString());
885   Записывает в CSVFile значение IFileManager::Get().CreateFileWriter(*Filename, FILEWRITE_AllowRead)
888 Объявляет — FScopeLock Lock(&GRHIResourceTrackingCriticalSection);
890 Объявляет — TArray<RHIInternal::FResourceEntry> Resources;
891 Объявляет — int32 TotalResourcesWithInfo = 0;
892 Объявляет — int32 TotalTrackedResources = 0;
893 Объявляет — int64 TotalTrackedResourceSize = 0;
894 Объявляет — int64 TotalTrackedTransientResourceSize = 0;
896 Вызывает RHIInternal::GetTrackedResourcesInternal(NameFilter, TypeFilter, TransientFilter, Resources, NumberOfResourcesToShow, TotalResourcesWithInfo, TotalTrackedResources, TotalTrackedResourceSize, TotalTrackedTransientResourceSize)
897 Объявляет — const int32 NumberOfResourcesBeforeNumberFilter = Resources.Num();
899 Объявляет — FName CategoryName("RHIResources");
901 Если (bOutputToCSVFile)
903   Объявляет — const TCHAR* Header = TEXT("Name,Type,Size,Resident,MarkedForDelete,Transient,Streaming,RenderTarget,UAV,\"Raytracing Acceleration Structure\",Owner\n");
904   Вызывает CSVFile->Serialize(TCHAR_TO_ANSI(Header), FPlatformString::Strlen(Header))
906 Иначе
906   Если (bUseCSVOutput)
908     Вызывает BufferedOutput.CategorizedLogf(CategoryName, ELogVerbosity::Log, TEXT("Name,Type,Size,Resident,MarkedForDelete,Transient,Streaming,RenderTarget,UAV,\"Raytracing Acceleration Structure\",Owner"))
910   Иначе
912     Если (bSummaryOutput == false)
914       Вызывает BufferedOutput.CategorizedLogf(CategoryName, ELogVerbosity::Log, TEXT("Tracked RHIResources (%d total with info, %d total tracked)"), TotalResourcesWithInfo, TotalTrackedResources)
917     Если (NumberOfResourcesToShow != NumberOfResourcesBeforeNumberFilter)
919       Вызывает BufferedOutput.CategorizedLogf(CategoryName, ELogVerbosity::Log, TEXT("Showing %d of %d matched resources"), NumberOfResourcesToShow, NumberOfResourcesBeforeNumberFilter)
923 Объявляет — TCHAR ResourceNameBuffer[FName::StringBufferSize];
924 Объявляет — TCHAR ResourceOwnerBuffer[FName::StringBufferSize];
925 Объявляет — int64 TotalShownResourceSize = 0;
927 Цикл — for (int32 Index = 0; Index < Resources.Num(); Index++)
929   Если (Index < NumberOfResourcesToShow)
931     Объявляет — const FRHIResourceInfo& ResourceInfo = Resources[Index].ResourceInfo;
933     Вызывает ResourceInfo.Name.ToString(ResourceNameBuffer)
934     Объявляет — const TCHAR* ResourceType = StringFromRHIResourceType(ResourceInfo.Type);
935     Объявляет — const int64 SizeInBytes = ResourceInfo.VRamAllocation.AllocationSize;
936     Вызывает Resources[Index].Resource->GetOwnerName().ToString(ResourceOwnerBuffer)
938     Объявляет — RHIInternal::FResourceFlags Flags = GetResourceFlagsInternal(Resources[Index]);
940     Если (bSummaryOutput == false)
942       Если (bOutputToCSVFile || bUseCSVOutput)
944         Объявляет — const FString Row = FString::Printf(TEXT("%s,%s,%.9f,%s,%s,%s,%s,%s,%s,%s,%s\n"), ResourceNameBuffer, ResourceType, SizeInBytes / double(1 << 20), Flags.bResident ? TEXT("Yes") : TEXT("No"), Flags.bMarkedForDelete ? TEXT("Yes") : TEXT("No"), Flags.bTransient ? TEXT("Yes") : TEXT("No"), Flags.bStreaming ? TEXT("Yes") : TEXT("No"), (Flags.bRT || Flags.bDS) ? TEXT("Yes") : TEXT("No"), Flags.bUAV ? TEXT("Yes") : TEXT("No"), Flags.bRTAS ? TEXT("Yes") : TEXT("No"), ResourceOwnerBuffer);
957         Если (bOutputToCSVFile)
959           Вызывает CSVFile->Serialize(TCHAR_TO_ANSI(*Row), Row.Len())
961         Иначе
963           Вызывает BufferedOutput.CategorizedLogf(CategoryName, ELogVerbosity::Log, TEXT("%s"), *Row)
966       Иначе
968         Объявляет — FString ResoureFlags = Flags.GetString();
969         Вызывает BufferedOutput.CategorizedLogf(CategoryName, ELogVerbosity::Log, TEXT("Name: %s - Type: %s - Size: %.9f MB - Flags: %s - Owner: %s"), ResourceNameBuffer, ResourceType, SizeInBytes / double(1 << 20), ResoureFlags.IsEmpty() ? TEXT("None") : *ResoureFlags, ResourceOwnerBuffer)
978     Обновляет TotalShownResourceSize операцией += с SizeInBytes
982 Если (bOutputToCSVFile)
984   Операция — delete CSVFile
985   Записывает в CSVFile значение nullptr
987 Иначе
987   Если (!bUseCSVOutput)
989     Объявляет — const double TotalNonTransientSizeF = TotalTrackedResourceSize / double(1 << 20);
990     Объявляет — const double TotalTransientSizeF = TotalTrackedTransientResourceSize / double(1 << 20);
991     Объявляет — const double TotalSizeF = (TotalTrackedResourceSize + TotalTrackedTransientResourceSize) / double(1 << 20);
992     Объявляет — const double ShownSizeF = TotalShownResourceSize / double(1 << 20);
994     Если (NumberOfResourcesToShow != TotalResourcesWithInfo)
996       Объявляет — double TotalSizeToUse = 0.0;
997       Объявляет — const TCHAR* ExtraText = TEXT("");
999       Если (TransientFilter == EBooleanFilter::No)
1001         Записывает в TotalSizeToUse значение TotalNonTransientSizeF
1002         Записывает в ExtraText значение TEXT(" non-transient")
1004       Иначе
1004         Если (TransientFilter == EBooleanFilter::Yes)
1006           Записывает в TotalSizeToUse значение TotalTransientSizeF
1007           Записывает в ExtraText значение TEXT(" transient")
1009         Иначе
1011           Записывает в TotalSizeToUse значение TotalSizeF
1012           Записывает в ExtraText значение TEXT("")
1015       Если (TotalSizeToUse == 0.0)
1017         Записывает в TotalSizeToUse значение TotalSizeF
1020       Вызывает BufferedOutput.CategorizedLogf(CategoryName, ELogVerbosity::Log, TEXT("Shown %d entries%s. Size: %.2f/%.2f MB (%.2f%% of total%s)"), NumberOfResourcesToShow, !NameFilter.IsEmpty() ? *FString::Printf(TEXT(" with name %s"), *NameFilter) : TEXT(""), ShownSizeF, TotalSizeToUse, 100.0 * ShownSizeF / TotalSizeToUse, ExtraText)
1024     Если (bSummaryOutput == false)
1026       Вызывает BufferedOutput.CategorizedLogf(CategoryName, ELogVerbosity::Log, TEXT("Total tracked resource size: %.9f MB"), TotalSizeF)
1027       Если (TotalTrackedTransientResourceSize > 0)
1029         Вызывает BufferedOutput.CategorizedLogf(CategoryName, ELogVerbosity::Log, TEXT("    Non-Transient: %.9f MB"), TotalNonTransientSizeF)
1030         Вызывает BufferedOutput.CategorizedLogf(CategoryName, ELogVerbosity::Log, TEXT("    Transient: %.9f MB"), TotalTransientSizeF)
```

<a id="sym-1513959"></a>

## __anon177410c80902

Source/Runtime/RHI/Private/RHI.cpp, строка 1041 · function

```
__anon177410c80902(const TArray<FString>& Args, UWorld*, FOutputDevice& OutputDevice)
```

Лямбда AST · строки 1041–1096

```
1040 Захват лямбды — []
1042 Объявляет — FString NameFilter;
1043 Объявляет — ERHIResourceType TypeFilter = RRT_None;
1044 Объявляет — EBooleanFilter TransientFilter = EBooleanFilter::No;
1045 Объявляет — int32 NumberOfResourcesToShow = 50;
1046 Объявляет — bool bUseCSVOutput = false;
1047 Объявляет — bool bSummaryOutput = false;
1048 Объявляет — bool bOutputToCSVFile = false;
1050 Перебор — for (const FString& Argument : Args)
1052   Если (Argument.Equals(TEXT("all"), ESearchCase::IgnoreCase))
1054     Записывает в NumberOfResourcesToShow значение -1
1056   Иначе
1056     Если (Argument.Equals(TEXT("-csv"), ESearchCase::IgnoreCase))
1058       Записывает в bUseCSVOutput значение true
1060     Иначе
1060       Если (Argument.Equals(TEXT("-csvfile"), ESearchCase::IgnoreCase))
1062         Записывает в bOutputToCSVFile значение true
1064       Иначе
1064         Если (Argument.StartsWith(TEXT("Name="), ESearchCase::IgnoreCase))
1066           Записывает в NameFilter значение Argument.RightChop(5)
1068         Иначе
1068           Если (Argument.StartsWith(TEXT("Type="), ESearchCase::IgnoreCase))
1070             Записывает в TypeFilter значение RHIResourceTypeFromString(Argument.RightChop(5))
1072           Иначе
1072             Если (Argument.StartsWith(TEXT("Transient="), ESearchCase::IgnoreCase))
1074               Записывает в TransientFilter значение ParseBooleanFilter(Argument.RightChop(10))
1076             Иначе
1076               Если (FCString::IsNumeric(*Argument))
1078                 Вызывает LexFromString(NumberOfResourcesToShow, *Argument)
1080               Иначе
1080                 Если (Argument.Equals(TEXT("summary"), ESearchCase::IgnoreCase))
1084                   Записывает в bSummaryOutput значение true
1085                   Записывает в NumberOfResourcesToShow значение -1
1087                 Иначе
1089                   Записывает в NameFilter значение Argument
1093 Объявляет — FBufferedOutputDevice BufferedOutput;
1094 Вызывает RHIDumpResourceMemory(NameFilter, TypeFilter, TransientFilter, NumberOfResourcesToShow, bUseCSVOutput, bSummaryOutput, bOutputToCSVFile, BufferedOutput)
1095 Вызывает BufferedOutput.RedirectTo(OutputDevice)
```

<a id="sym-1513960"></a>

## RHIDumpResourceMemoryToCSV

Source/Runtime/RHI/Private/RHI.cpp, строка 1098 · function

```
void RHIDumpResourceMemoryToCSV()
```

AST · строки 1098–1110

```
1100 Объявляет — FString NameFilter;
1101 Объявляет — ERHIResourceType TypeFilter = RRT_None;
1102 Объявляет — EBooleanFilter TransientFilter = EBooleanFilter::No;
1103 Объявляет — int32 NumberOfResourcesToShow = -1;
1104 Объявляет — bool bUseCSVOutput = false;
1105 Объявляет — bool bSummaryOutput = false;
1106 Объявляет — bool bOutputToCSVFile = true;
1108 Объявляет — FBufferedOutputDevice BufferedOutput;
1109 Вызывает RHIDumpResourceMemory(NameFilter, TypeFilter, TransientFilter, NumberOfResourcesToShow, bUseCSVOutput, bSummaryOutput, bOutputToCSVFile, BufferedOutput)
```

<a id="sym-1513961"></a>

## RHIGetForcedBindlessConfiguration

Source/Runtime/RHI/Private/RHI.cpp, строка 1130 · function

```
TOptional<ERHIBindlessConfiguration> RHIGetForcedBindlessConfiguration()
```

AST · строки 1130–1166

```
1132 Ветка препроцессора — #if WITH_EDITOR
1133   Объявляет — static const bool bCachedOff = FParse::Param(FCommandLine::Get(), TEXT("BindlessOff"));
1134   Если (bCachedOff)
1136     Возвращает ERHIBindlessConfiguration::Disabled
1139   Объявляет — static const bool bCachedRayTracing = FParse::Param(FCommandLine::Get(), TEXT("BindlessRT"));
1140   Если (bCachedRayTracing)
1142     Возвращает ERHIBindlessConfiguration::RayTracing
1145   Объявляет — static const bool bCachedMinimal = FParse::Param(FCommandLine::Get(), TEXT("BindlessMinimal"));
1146   Если (bCachedMinimal)
1148     Возвращает ERHIBindlessConfiguration::Minimal
1151   Объявляет — static const bool bCachedAll = FParse::Param(FCommandLine::Get(), TEXT("BindlessAll"));
1152   Если (bCachedAll)
1154     Возвращает ERHIBindlessConfiguration::All
1158   Объявляет — static const bool bCachedBindless = FParse::Param(FCommandLine::Get(), TEXT("Bindless"));
1159   Если (bCachedBindless)
1161     Возвращает ERHIBindlessConfiguration::Minimal
1165 Возвращает TOptional<ERHIBindlessConfiguration>()
```

<a id="sym-1513962"></a>

## IsRHIDeviceAMD

Source/Runtime/RHI/Private/RHI.cpp, строка 1185 · function

```
bool IsRHIDeviceAMD()
```

AST · строки 1185–1189

```
1187 Вызывает check(GRHIVendorId != 0)
1188 Возвращает GRHIVendorId == 0x1002
```

<a id="sym-1513963"></a>

## IsRHIDeviceIntel

Source/Runtime/RHI/Private/RHI.cpp, строка 1191 · function

```
bool IsRHIDeviceIntel()
```

AST · строки 1191–1195

```
1193 Вызывает check(GRHIVendorId != 0)
1194 Возвращает GRHIVendorId == 0x8086
```

<a id="sym-1513964"></a>

## IsRHIDeviceNVIDIA

Source/Runtime/RHI/Private/RHI.cpp, строка 1197 · function

```
bool IsRHIDeviceNVIDIA()
```

AST · строки 1197–1201

```
1199 Вызывает check(GRHIVendorId != 0)
1200 Возвращает GRHIVendorId == 0x10DE
```

<a id="sym-1513965"></a>

## IsRHIDeviceQualcomm

Source/Runtime/RHI/Private/RHI.cpp, строка 1203 · function

```
bool IsRHIDeviceQualcomm()
```

AST · строки 1203–1209

```
1205 Вызывает check(GRHIVendorId != 0)
1208 Возвращает GRHIVendorId == 0x5143 || GRHIVendorId == 0x4D4F4351
```

<a id="sym-1513966"></a>

## IsRHIDeviceApple

Source/Runtime/RHI/Private/RHI.cpp, строка 1211 · function

```
bool IsRHIDeviceApple()
```

AST · строки 1211–1215

```
1213 Вызывает check(GRHIVendorId != 0)
1214 Возвращает GRHIVendorId == (uint32) EGpuVendorId::Apple
```

<a id="sym-1513967"></a>

## GetRHIDeviceVendorId

Source/Runtime/RHI/Private/RHI.cpp, строка 1217 · function

```
EGpuVendorId GetRHIDeviceVendorId()
```

AST · строки 1217–1241

```
1219 Если (IsRHIDeviceAMD())
1221   Возвращает EGpuVendorId::Amd
1223 Если (IsRHIDeviceIntel())
1225   Возвращает EGpuVendorId::Intel
1227 Если (IsRHIDeviceNVIDIA())
1229   Возвращает EGpuVendorId::Nvidia
1231 Если (IsRHIDeviceQualcomm())
1233   Возвращает EGpuVendorId::Qualcomm
1235 Если (IsRHIDeviceApple())
1237   Возвращает EGpuVendorId::Apple
1240 Возвращает EGpuVendorId::Unknown
```

<a id="sym-1513968"></a>

## RHIGetMetalShaderLanguageVersion

Source/Runtime/RHI/Private/RHI.cpp, строка 1243 · function

```
uint32 RHIGetMetalShaderLanguageVersion(const FStaticShaderPlatform Platform)
```

AST · строки 1243–1273

```
1245 Если (IsMetalPlatform(Platform))
1247   Если (IsPCPlatform(Platform))
1249     Объявляет — static int32 MacMetalShaderLanguageVersion = -1;
1250     Если (MacMetalShaderLanguageVersion == -1)
1252       Если (!GConfig->GetInt(TEXT("/Script/MacTargetPlatform.MacTargetSettings"), TEXT("MetalLanguageVersion"), MacMetalShaderLanguageVersion, GEngineIni))
1254         Записывает в MacMetalShaderLanguageVersion значение 0
1257     Возвращает MacMetalShaderLanguageVersion
1259   Иначе
1261     Объявляет — static int32 IOSMetalShaderLanguageVersion = -1;
1262     Если (IOSMetalShaderLanguageVersion == -1)
1264       Если (!GConfig->GetInt(TEXT("/Script/IOSRuntimeSettings.IOSRuntimeSettings"), TEXT("MetalLanguageVersion"), IOSMetalShaderLanguageVersion, GEngineIni))
1266         Записывает в IOSMetalShaderLanguageVersion значение 0
1269     Возвращает IOSMetalShaderLanguageVersion
1272 Возвращает 0
```

<a id="sym-1513969"></a>

## RHISetMobilePreviewFeatureLevel

Source/Runtime/RHI/Private/RHI.cpp, строка 1277 · function

```
void RHISetMobilePreviewFeatureLevel(ERHIFeatureLevel::Type MobilePreviewFeatureLevel)
```

AST · строки 1277–1282

```
1279 Вызывает check(GRHIMobilePreviewFeatureLevel == ERHIFeatureLevel::Num)
1280 Вызывает check(!GIsEditor)
1281 Записывает в GRHIMobilePreviewFeatureLevel значение MobilePreviewFeatureLevel
```

<a id="sym-1513970"></a>

## RHIGetPreviewFeatureLevel

Source/Runtime/RHI/Private/RHI.cpp, строка 1284 · function

```
bool RHIGetPreviewFeatureLevel(ERHIFeatureLevel::Type & PreviewFeatureLevelOUT)
```

AST · строки 1284–1301

```
1286 Объявляет — static bool bForceFeatureLevelES3_1 = !GIsEditor && (FParse::Param(FCommandLine::Get(), TEXT("FeatureLevelES31")) || FParse::Param(FCommandLine::Get(), TEXT("FeatureLevelES3_1")));
1288 Если (bForceFeatureLevelES3_1)
1290   Записывает в PreviewFeatureLevelOUT значение ERHIFeatureLevel::ES3_1
1292 Иначе
1292   Если (!GIsEditor && GRHIMobilePreviewFeatureLevel != ERHIFeatureLevel::Num)
1294     Записывает в PreviewFeatureLevelOUT значение GRHIMobilePreviewFeatureLevel
1296   Иначе
1298     Возвращает false
1300 Возвращает true
```

<a id="sym-1513971"></a>

## RHIGetPreferredClearUAVRectPSResourceType

Source/Runtime/RHI/Private/RHI.cpp, строка 1303 · function

```
int32 RHIGetPreferredClearUAVRectPSResourceType(const FStaticShaderPlatform Platform)
```

AST · строки 1303–1315

```
1306 Если (IsMetalPlatform(Platform) && !FDataDrivenShaderPlatformInfo::GetSupportsNanite(Platform))
1308   Объявляет — static constexpr uint32 METAL_TEXTUREBUFFER_SHADER_LANGUAGE_VERSION = 4;
1309   Если (METAL_TEXTUREBUFFER_SHADER_LANGUAGE_VERSION <= RHIGetMetalShaderLanguageVersion(Platform))
1311     Возвращает 0
1314 Возвращает 1
```

<a id="sym-1513972"></a>

## RHISupportsVolumeTextureRendering

Source/Runtime/RHI/Private/RHI.cpp, строка 1317 · function

```
bool RHISupportsVolumeTextureRendering(const FStaticShaderPlatform Platform)
```

AST · строки 1317–1326

```
1319 Ветка препроцессора — #if WITH_EDITOR
1322   Возвращает GSupportsVolumeTextureRendering && (RHISupportsGeometryShaders(Platform) || RHISupportsVertexShaderLayer(Platform))
1323   Ветка препроцессора — #else
1324     Возвращает GSupportsVolumeTextureRendering
```

<a id="sym-1513973"></a>

## FRHIRenderPassInfo::ConvertToRenderTargetsInfo

Source/Runtime/RHI/Private/RHI.cpp, строка 1328 · function

```
void FRHIRenderPassInfo::ConvertToRenderTargetsInfo(FRHISetRenderTargetsInfo & OutRTInfo) const
```

AST · строки 1328–1380

```
1330 Цикл — for (int32 Index = 0; Index < MaxSimultaneousRenderTargets; ++Index)
1332   Если (!ColorRenderTargets[Index].RenderTarget)
1334     Выходит из ближайшего цикла или switch — break;
1337   Записывает в OutRTInfo.ColorRenderTarget[Index].Texture значение ColorRenderTargets[Index].RenderTarget
1338   Объявляет — ERenderTargetLoadAction LoadAction = GetLoadAction(ColorRenderTargets[Index].Action);
1339   Записывает в OutRTInfo.ColorRenderTarget[Index].LoadAction значение LoadAction
1340   Записывает в OutRTInfo.ColorRenderTarget[Index].StoreAction значение GetStoreAction(ColorRenderTargets[Index].Action)
1341   Записывает в OutRTInfo.ColorRenderTarget[Index].ArraySliceIndex значение ColorRenderTargets[Index].ArraySlice
1342   Записывает в OutRTInfo.ColorRenderTarget[Index].MipIndex значение ColorRenderTargets[Index].MipIndex
1343   Операция — ++OutRTInfo.NumColorRenderTargets
1345   Обновляет OutRTInfo.bClearColor операцией |= с (LoadAction == ERenderTargetLoadAction::EClear)
1347   Если (ColorRenderTargets[Index].ResolveTarget)
1349     Записывает в OutRTInfo.bHasResolveAttachments значение true
1350     Записывает в OutRTInfo.ColorResolveRenderTarget[Index] значение OutRTInfo.ColorRenderTarget[Index]
1351     Записывает в OutRTInfo.ColorResolveRenderTarget[Index].Texture значение ColorRenderTargets[Index].ResolveTarget
1355 Объявляет — ERenderTargetActions DepthActions = GetDepthActions(DepthStencilRenderTarget.Action);
1356 Объявляет — ERenderTargetActions StencilActions = GetStencilActions(DepthStencilRenderTarget.Action);
1357 Объявляет — ERenderTargetLoadAction DepthLoadAction = GetLoadAction(DepthActions);
1358 Объявляет — ERenderTargetStoreAction DepthStoreAction = GetStoreAction(DepthActions);
1359 Объявляет — ERenderTargetLoadAction StencilLoadAction = GetLoadAction(StencilActions);
1360 Объявляет — ERenderTargetStoreAction StencilStoreAction = GetStoreAction(StencilActions);
1362 Записывает в OutRTInfo.DepthStencilRenderTarget значение FRHIDepthRenderTargetView(DepthStencilRenderTarget.DepthStencilTarget, DepthLoadAction, GetStoreAction(DepthActions), StencilLoadAction, GetStoreAction(StencilActions), DepthStencilRenderTarget.ExclusiveDepthStencil)
1368 Записывает в OutRTInfo.bClearDepth значение (DepthLoadAction == ERenderTargetLoadAction::EClear)
1369 Записывает в OutRTInfo.bClearStencil значение (StencilLoadAction == ERenderTargetLoadAction::EClear)
1371 Если (DepthStencilRenderTarget.ResolveTarget && DepthStencilRenderTarget.ResolveTarget != DepthStencilRenderTarget.DepthStencilTarget)
1373   Записывает в OutRTInfo.DepthStencilResolveRenderTarget значение OutRTInfo.DepthStencilRenderTarget
1374   Записывает в OutRTInfo.DepthStencilResolveRenderTarget.Texture значение DepthStencilRenderTarget.ResolveTarget
1377 Записывает в OutRTInfo.ShadingRateTexture значение ShadingRateTexture
1378 Записывает в OutRTInfo.ShadingRateTextureCombiner значение ShadingRateTextureCombiner
1379 Записывает в OutRTInfo.MultiViewCount значение MultiViewCount
```

<a id="sym-1513974"></a>

## FRHIRenderPassInfo::Validate

Source/Runtime/RHI/Private/RHI.cpp, строка 1383 · function

```
void FRHIRenderPassInfo::Validate() const
```

Внешние ветви препроцессора по исходному тексту

```
#if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
```

AST · строки 1383–1496

```
1385 Объявляет — int32 NumSamples = -1;
1386 Объявляет — int32 ColorIndex = 0;
1387 Цикл — for (; ColorIndex < MaxSimultaneousRenderTargets; ++ColorIndex)
1389   Объявляет — const FColorEntry& Entry = ColorRenderTargets[ColorIndex];
1390   Если (Entry.RenderTarget)
1393     Если (NumSamples == -1)
1395       Записывает в NumSamples значение Entry.RenderTarget->GetNumSamples()
1397     Иначе
1400       Вызывает ensureMsgf(Entry.RenderTarget->GetNumSamples() == NumSamples || SubpassHint == ESubpassHint::CustomResolveSubpass, TEXT("RenderTarget have inconsistent NumSamples: first %d, then %d"), NumSamples, Entry.RenderTarget->GetNumSamples())
1403     Объявляет — ERenderTargetStoreAction Store = GetStoreAction(Entry.Action);
1405     Вызывает ensure(Store != ERenderTargetStoreAction::EMultisampleResolve || Entry.RenderTarget->GetNumSamples() > 1)
1407     Вызывает ensure(Store != ERenderTargetStoreAction::EMultisampleResolve || Entry.ResolveTarget)
1409     Если (Entry.ResolveTarget)
1414   Иначе
1416     Выходит из ближайшего цикла или switch — break;
1420 Объявляет — int32 NumColorRenderTargets = ColorIndex;
1421 Цикл — for (; ColorIndex < MaxSimultaneousRenderTargets; ++ColorIndex)
1424   Вызывает ensureMsgf(!ColorRenderTargets[ColorIndex].RenderTarget, TEXT("Missing color render target on slot %d"), ColorIndex - 1)
1427 Если (DepthStencilRenderTarget.DepthStencilTarget)
1430   Если (NumSamples != -1)
1432     Вызывает ensure(DepthStencilRenderTarget.DepthStencilTarget->GetNumSamples() == NumSamples)
1434   Объявляет — ERenderTargetStoreAction DepthStore = GetStoreAction(GetDepthActions(DepthStencilRenderTarget.Action));
1435   Объявляет — ERenderTargetStoreAction StencilStore = GetStoreAction(GetStencilActions(DepthStencilRenderTarget.Action));
1436   Объявляет — bool bIsMSAAResolve = (DepthStore == ERenderTargetStoreAction::EMultisampleResolve) || (StencilStore == ERenderTargetStoreAction::EMultisampleResolve);
1438   Вызывает ensure(!bIsMSAAResolve || DepthStencilRenderTarget.DepthStencilTarget->GetNumSamples() > 1)
1448   Если (DepthStencilRenderTarget.DepthStencilTarget->GetFormat() != PF_D24)
1455   Если (DepthStencilRenderTarget.ExclusiveDepthStencil.IsDepthWrite())
1461   Если (DepthStencilRenderTarget.ExclusiveDepthStencil.IsStencilWrite())
1467   Если (SubpassHint == ESubpassHint::DepthReadSubpass || SubpassHint == ESubpassHint::CustomResolveSubpass)
1472     Вызывает ensure(EnumHasAnyFlags(DepthStencilRenderTarget.DepthStencilTarget->GetFlags(), TexCreate_InputAttachmentRead))
1475   Если (DepthStencilRenderTarget.ResolveTarget && DepthStencilRenderTarget.ResolveTarget != DepthStencilRenderTarget.DepthStencilTarget)
1482     Вызывает ensureMsgf(GRHISupportsDepthStencilResolve, TEXT("Attempted to resolve depth/stencil target but feature is not supported."))
1483     Вызывает ensureMsgf(bIsMSAAResolve, TEXT("Depth/stencil resolve target is bound but resolve was not requested."))
1484     Вызывает ensureMsgf(DepthStencilRenderTarget.ResolveTarget->GetNumSamples() == 1, TEXT("Depth/stencil resolve targets must have a sample count of 1."))
1485     Вызывает ensureMsgf(DepthStencilRenderTarget.ResolveTarget->GetFormat() == DepthStencilRenderTarget.DepthStencilTarget->GetFormat(), TEXT("Depth/stencil resolve targets must have the same format as the MSAA target."))
1489 Иначе
1491   Вызывает ensure(DepthStencilRenderTarget.Action == EDepthStencilTargetActions::DontLoad_DontStore)
1492   Вызывает ensure(DepthStencilRenderTarget.ExclusiveDepthStencil == FExclusiveDepthStencil::DepthNop_StencilNop)
1493   Вызывает ensure(SubpassHint != ESubpassHint::DepthReadSubpass)
1494   Вызывает ensure(SubpassHint != ESubpassHint::CustomResolveSubpass)
```

<a id="sym-1513975"></a>

## FRHITextureDesc::Validate

Source/Runtime/RHI/Private/RHI.cpp, строка 1510 · function

```
bool FRHITextureDesc::Validate(const FRHITextureCreateInfo & Desc,const TCHAR * Name,bool bFatal)
```

AST · строки 1510–1614

```
1514 Вызывает ValidateResourceDesc(Desc.Format != PF_Unknown, TEXT("Illegal to create texture %s with an invalid pixel format."), Name)
1515 Вызывает ValidateResourceDesc(Desc.Format < PF_MAX, TEXT("Illegal to create texture %s with an invalid pixel format."), Name)
1516 Вызывает ValidateResourceDesc(GPixelFormats[Desc.Format].Supported, TEXT("Failed to create texture %s with pixel format %s because it is not supported."), Name, GPixelFormats[Desc.Format].Name)
1524 Объявляет — int32 MaxDimension = (Desc.Dimension == ETextureDimension::TextureCube || Desc.Dimension == ETextureDimension::TextureCubeArray) ? GMaxCubeTextureDimensions : GMaxTextureDimensions;
1526 Вызывает ValidateResourceDesc(Desc.Extent.X > 0, TEXT("Texture %s's Extent.X=%d is invalid."), Name, Desc.Extent.X)
1527 Вызывает ValidateResourceDesc(Desc.Extent.X <= MaxDimension, TEXT("Texture %s's Extent.X=%d is too large."), Name, Desc.Extent.X)
1529 Вызывает ValidateResourceDesc(Desc.Extent.Y > 0, TEXT("Texture %s's Extent.Y=%d is invalid."), Name, Desc.Extent.Y)
1530 Вызывает ValidateResourceDesc(Desc.Extent.Y <= MaxDimension, TEXT("Texture %s's Extent.Y=%d is too large."), Name, Desc.Extent.Y)
1534 Если (Desc.Dimension == ETextureDimension::Texture3D)
1536   Вызывает ValidateResourceDesc(Desc.Depth > 0, TEXT("Texture %s's Depth=%d is invalid."), Name, int32(Desc.Depth))
1537   Вызывает ValidateResourceDesc(Desc.Depth <= GMaxTextureDimensions, TEXT("Texture %s's Extent.Depth=%d is too large."), Name, Desc.Depth)
1539 Иначе
1541   Вызывает ValidateResourceDesc(Desc.Depth == 1, TEXT("Texture %s's Depth=%d is invalid for Dimension=%s."), Name, int32(Desc.Depth), GetTextureDimensionString(Desc.Dimension))
1545 Если (Desc.Dimension == ETextureDimension::Texture2DArray || Desc.Dimension == ETextureDimension::TextureCubeArray)
1547   Вызывает ValidateResourceDesc(Desc.ArraySize > 0, TEXT("Texture %s's ArraySize=%d is invalid."), Name, Desc.ArraySize)
1548   Вызывает ValidateResourceDesc(Desc.ArraySize <= GMaxTextureArrayLayers, TEXT("Texture %s's Extent.ArraySize=%d is too large."), Name, int32(Desc.ArraySize))
1550 Иначе
1552   Вызывает ValidateResourceDesc(Desc.ArraySize == 1, TEXT("Texture %s's ArraySize=%d is invalid for Dimension=%s."), Name, Desc.ArraySize, GetTextureDimensionString(Desc.Dimension))
1556 Если (Desc.Dimension == ETextureDimension::Texture2D || Desc.Dimension == ETextureDimension::Texture2DArray)
1558   Вызывает ValidateResourceDesc(Desc.NumSamples > 0, TEXT("Texture %s's NumSamples=%d is invalid."), Name, Desc.NumSamples)
1560 Иначе
1562   Вызывает ValidateResourceDesc(Desc.NumSamples == 1, TEXT("Texture %s's NumSamples=%d is invalid for Dimension=%s."), Name, Desc.NumSamples, GetTextureDimensionString(Desc.Dimension))
1566 Если (Desc.IsMultisample())
1568   Вызывает ValidateResourceDesc(Desc.NumMips == 1, TEXT("MSAA Texture %s's can only have one mip."), Name)
1570 Иначе
1572   Вызывает ValidateResourceDesc(Desc.NumMips > 0, TEXT("Texture %s's NumMips=%d is invalid."), Name, Desc.NumMips)
1573   Вызывает ValidateResourceDesc(Desc.NumMips <= GMaxTextureMipCount, TEXT("Texture %s's NumMips=%d is too large."), Name, Desc.NumMips)
1577 Если (EnumHasAnyFlags(Desc.Flags, TexCreate_ReservedResource))
1579   Вызывает ValidateResourceDesc(GRHIGlobals.ReservedResources.Supported, TEXT("Reserved Texture %s's can't be created because current RHI does not support reserved resources."), Name)
1583   Если (Desc.IsTexture3D())
1585     Вызывает ValidateResourceDesc(GRHIGlobals.ReservedResources.SupportsVolumeTextures, TEXT("Reserved Texture %s's can't be created because current RHI does not support reserved volume textures."), Name)
1589   Иначе
1591     Вызывает ValidateResourceDesc( Desc.Dimension == ETextureDimension::Texture2D || Desc.Dimension == ETextureDimension::Texture2DArray, TEXT("Reserved Texture %s's Desc.Dimension=%s is invalid. Expected Texture2D, Texture2DArray or Texture3D."), Name, GetTextureDimensionString(Desc.Dimension))
1598   Если (Desc.Dimension == ETextureDimension::Texture2DArray)
1600     Объявляет — const uint32 MipShift = FMath::Max<uint32>(1u, Desc.NumMips) - 1;
1601     Объявляет — const FIntPoint SmallestMipExtent = Desc.Extent / (1 << MipShift);
1603     Вызывает ValidateResourceDesc(SmallestMipExtent.X >= GRHIGlobals.ReservedResources.TextureArrayMinimumMipDimension, TEXT("Reserved Texture array %s's SmallestMipExtent.X=%d is invalid. It is required to be be no less than %d."), Name, SmallestMipExtent.X, GRHIGlobals.ReservedResources.TextureArrayMinimumMipDimension)
1607     Вызывает ValidateResourceDesc(SmallestMipExtent.Y >= GRHIGlobals.ReservedResources.TextureArrayMinimumMipDimension, TEXT("Reserved Texture array %s's SmallestMipExtent.Y=%d is invalid. It is required to be be no less than %d."), Name, SmallestMipExtent.Y, GRHIGlobals.ReservedResources.TextureArrayMinimumMipDimension)
1613 Возвращает true
```

<a id="sym-1513976"></a>

## FRHITextureSRVCreateInfo::Validate

Source/Runtime/RHI/Private/RHI.cpp, строка 1617 · function

```
bool FRHITextureSRVCreateInfo::Validate(const FRHITextureDesc & TextureDesc,const FRHITextureSRVCreateInfo & TextureSRVDesc,const TCHAR * TextureName,bool bFatal)
```

AST · строки 1617–1700

```
1619 Если (TextureName == nullptr)
1621   Записывает в TextureName значение TEXT("UnnamedTexture")
1624 Вызывает ValidateResourceDesc(TextureDesc.Flags & TexCreate_ShaderResource, TEXT("Attempted to create SRV from texture %s which was not created with TexCreate_ShaderResource"), TextureName)
1629 Если (TextureSRVDesc.Format == PF_X24_G8)
1632   Вызывает ValidateResourceDesc(TextureDesc.Format == PF_DepthStencil, TEXT("PF_X24_G8 is only to read stencil from a PF_DepthStencil texture"))
1635 Иначе
1635   Если (TextureSRVDesc.Format != PF_Unknown)
1637     Вызывает ValidateResourceDesc(TextureSRVDesc.Format < PF_MAX, TEXT("Illegal to create SRV for texture %s with invalid FPooledRenderTargetDesc::Format."), TextureName)
1640     Вызывает ValidateResourceDesc(GPixelFormats[TextureSRVDesc.Format].Supported, TEXT("Failed to create SRV for texture %s with pixel format %s because it is not supported."), TextureName, GPixelFormats[TextureSRVDesc.Format].Name)
1644     Объявляет — EPixelFormat ResourcePixelFormat = TextureDesc.Format;
1646     Вызывает ValidateResourceDesc( GPixelFormats[TextureSRVDesc.Format].BlockBytes == GPixelFormats[ResourcePixelFormat].BlockBytes && GPixelFormats[TextureSRVDesc.Format].BlockSizeX == GPixelFormats[ResourcePixelFormat].BlockSizeX && GPixelFormats[TextureSRVDesc.Format].BlockSizeY == GPixelFormats[ResourcePixelFormat].BlockSizeY && GPixelFormats[TextureSRVDesc.Format].BlockSizeZ == GPixelFormats[ResourcePixelFormat].BlockSizeZ, TEXT("Failed to create SRV for texture %s with pixel format %s because it does not match the byte size of the texture's pixel format %s."), TextureName, GPixelFormats[TextureSRVDesc.Format].Name, GPixelFormats[ResourcePixelFormat].Name)
1655 Вызывает ValidateResourceDesc((TextureSRVDesc.MipLevel + TextureSRVDesc.NumMipLevels) <= TextureDesc.NumMips, TEXT("Failed to create SRV at mips %d-%d: the texture %s has only %d mip levels."), TextureSRVDesc.MipLevel, (TextureSRVDesc.MipLevel + TextureSRVDesc.NumMipLevels), TextureName, TextureDesc.NumMips)
1660 Если (TextureDesc.IsTextureCube() && TextureSRVDesc.DimensionOverride == ETextureDimension::Texture2DArray)
1663   Объявляет — int32 CubeArraySize = TextureDesc.Dimension == ETextureDimension::TextureCube ? ECubeFace::CubeFace_MAX : ECubeFace::CubeFace_MAX * TextureDesc.ArraySize;
1665   Вызывает ValidateResourceDesc((TextureSRVDesc.FirstArraySlice + TextureSRVDesc.NumArraySlices) <= CubeArraySize, TEXT("Failed to create SRV at array slices %d-%d: the cube map texture %s has only %d slices."), TextureSRVDesc.FirstArraySlice, (TextureSRVDesc.FirstArraySlice + TextureSRVDesc.NumArraySlices), TextureName, CubeArraySize)
1672 Иначе
1672   Если (TextureDesc.IsTextureArray())
1674     Вызывает ValidateResourceDesc((TextureSRVDesc.FirstArraySlice + TextureSRVDesc.NumArraySlices) <= TextureDesc.ArraySize, TEXT("Failed to create SRV at array slices %d-%d: the texture array %s has only %d slices."), TextureSRVDesc.FirstArraySlice, (TextureSRVDesc.FirstArraySlice + TextureSRVDesc.NumArraySlices), TextureName, TextureDesc.ArraySize)
1681   Иначе
1683     Вызывает ValidateResourceDesc(TextureSRVDesc.FirstArraySlice == 0, TEXT("Failed to create SRV with FirstArraySlice=%d: the texture %s is not a texture array."), TextureSRVDesc.FirstArraySlice, TextureName)
1686     Вызывает ValidateResourceDesc(TextureSRVDesc.NumArraySlices == 0, TEXT("Failed to create SRV with NumArraySlices=%d: the texture %s is not a texture array."), TextureSRVDesc.NumArraySlices, TextureName)
1691 Вызывает ValidateResourceDesc(TextureSRVDesc.MetaData != ERHITextureMetaDataAccess::FMask || GRHISupportsExplicitFMask, TEXT("Failed to create FMask SRV for texture %s because the current RHI doesn't support it. Be sure to gate the call with GRHISupportsExplicitFMask."), TextureName)
1695 Вызывает ValidateResourceDesc(TextureSRVDesc.MetaData != ERHITextureMetaDataAccess::HTile || GRHISupportsExplicitHTile, TEXT("Failed to create HTile SRV for texture %s because the current RHI doesn't support it. Be sure to gate the call with GRHISupportsExplicitHTile."), TextureName)
1699 Возвращает true
```

<a id="sym-1513977"></a>

## FRHITextureDesc::CalcMemorySizeEstimate

Source/Runtime/RHI/Private/RHI.cpp, строка 1704 · function

```
uint64 FRHITextureDesc::CalcMemorySizeEstimate(uint32 FirstMipIndex,uint32 LastMipIndex) const
```

AST · строки 1704–1733

```
1706 Ветка препроцессора — #if DO_CHECK
1707   Вызывает Validate(*this, TEXT("CalcMemorySizeEstimate"), /* bFatal = */true)
1709 Вызывает check(FirstMipIndex < NumMips && FirstMipIndex <= LastMipIndex && LastMipIndex < NumMips)
1711 Объявляет — uint64 MemorySize = 0;
1712 Цикл — for (uint32 MipIndex = FirstMipIndex; MipIndex <= LastMipIndex; ++MipIndex)
1714   Объявляет — FIntVector MipSizeInBlocks = FIntVector( FMath::DivideAndRoundUp(FMath::Max(Extent.X >> MipIndex, 1), GPixelFormats[Format].BlockSizeX), FMath::DivideAndRoundUp(FMath::Max(Extent.Y >> MipIndex, 1), GPixelFormats[Format].BlockSizeY), FMath::DivideAndRoundUp(FMath::Max(Depth >> MipIndex, 1), GPixelFormats[Format].BlockSizeZ) );
1720   Объявляет — uint32 NumBlocksInMip = MipSizeInBlocks.X * MipSizeInBlocks.Y * MipSizeInBlocks.Z;
1721   Обновляет MemorySize операцией += с NumBlocksInMip * GPixelFormats[Format].BlockBytes
1724 Обновляет MemorySize операцией *= с ArraySize
1725 Обновляет MemorySize операцией *= с NumSamples
1727 Если (IsTextureCube())
1729   Обновляет MemorySize операцией *= с 6
1732 Возвращает MemorySize
```

<a id="sym-1513978"></a>

## RHIGetPanicDelegate

Source/Runtime/RHI/Private/RHI.cpp, строка 1736 · function

```
FRHIPanicEvent & RHIGetPanicDelegate()
```

Границы Ctags · строки 1736–1739

```
1738 Возвращает RHIPanicEvent
```

<a id="sym-1513979"></a>

## CalculateMSAASampleArrayIndex

Source/Runtime/RHI/Private/RHI.cpp, строка 1743 · function

```
int32 CalculateMSAASampleArrayIndex(int32 NumSamples,int32 SampleIndex)
```

AST · строки 1743–1750

```
1745 Вызывает check(NumSamples > 0 && NumSamples <= 16)
1746 Вызывает check(FMath::IsPowerOfTwo(NumSamples))
1747 Вызывает check(SampleIndex < NumSamples)
1749 Возвращает NumSamples - 1 + SampleIndex
```

<a id="sym-1513980"></a>

## RHIInitDefaultPixelFormatCapabilities

Source/Runtime/RHI/Private/RHI.cpp, строка 1752 · function

```
void RHIInitDefaultPixelFormatCapabilities()
```

AST · строки 1752–1774

```
1754 Перебор — for (FPixelFormatInfo& Info : GPixelFormats)
1756   Если (Info.Supported)
1758     Объявляет — const EPixelFormat PixelFormat = Info.UnrealFormat;
1759     Если (IsBlockCompressedFormat(PixelFormat))
1762       Вызывает EnumAddFlags(Info.Capabilities, EPixelFormatCapabilities::AnyTexture | EPixelFormatCapabilities::TextureMipmaps | EPixelFormatCapabilities::TextureLoad | EPixelFormatCapabilities::TextureSample | EPixelFormatCapabilities::TextureGather | EPixelFormatCapabilities::TextureFilterable)
1764     Иначе
1766       Вызывает EnumAddFlags(Info.Capabilities, EPixelFormatCapabilities::AllTextureFlags | EPixelFormatCapabilities::AllBufferFlags | EPixelFormatCapabilities::UAV)
1767       Если (!IsDepthOrStencilFormat(PixelFormat))
1769         Вызывает EnumRemoveFlags(Info.Capabilities, EPixelFormatCapabilities::DepthStencil)
```

<a id="sym-1513981"></a>

## CalculateImageBytes

Source/Runtime/RHI/Private/RHI.cpp, строка 1780 · function

```
SIZE_T CalculateImageBytes(uint32 SizeX,uint32 SizeY,uint32 SizeZ,uint8 Format)
```

AST · строки 1780–1797

```
1782 Если ( Format == PF_A1 )
1785   Объявляет — uint32 BytesPerLine = (SizeX + 7) / 8;
1787   Возвращает sizeof(uint8) * BytesPerLine * SizeY
1789 Иначе
1789   Если ( SizeZ > 0 )
1791     Возвращает GPixelFormats[Format].Get3DImageSizeInBytes(SizeX, SizeY, SizeZ)
1793   Иначе
1795     Возвращает GPixelFormats[Format].Get2DImageSizeInBytes(SizeX, SizeY)
```

<a id="sym-1513982"></a>

## FRHITextureViewCache::GetOrCreateSRV

Source/Runtime/RHI/Private/RHI.cpp, строка 1799 · function

```
FRHIShaderResourceView * FRHITextureViewCache::GetOrCreateSRV(FRHICommandListBase & RHICmdList,FRHITexture * Texture,const FRHITextureSRVCreateInfo & SRVCreateInfo)
```

AST · строки 1799–1829

```
1801 Перебор — for (const auto& KeyValue : SRVs)
1803   Если (KeyValue.Key == SRVCreateInfo)
1805     Возвращает KeyValue.Value.GetReference()
1809 Вызывает check(Texture)
1810 Объявляет — ETextureDimension Dimension = Texture->GetDesc().Dimension;
1811 Если (SRVCreateInfo.DimensionOverride.IsSet())
1813   Записывает в Dimension значение *SRVCreateInfo.DimensionOverride
1816 Объявляет — FShaderResourceViewRHIRef RHIShaderResourceView = RHICmdList.CreateShaderResourceView(Texture, FRHIViewDesc::CreateTextureSRV() .SetDimension (Dimension) .SetFormat (SRVCreateInfo.Format) .SetMipRange (SRVCreateInfo.MipLevel, SRVCreateInfo.NumMipLevels) .SetDisableSRGB (SRVCreateInfo.SRGBOverride == SRGBO_ForceDisable) .SetArrayRange (SRVCreateInfo.FirstArraySlice, SRVCreateInfo.NumArraySlices) .SetPlane (SRVCreateInfo.MetaData) );
1825 Вызывает check(RHIShaderResourceView)
1826 Объявляет — FRHIShaderResourceView* View = RHIShaderResourceView.GetReference();
1827 Вызывает SRVs.Emplace(SRVCreateInfo, MoveTemp(RHIShaderResourceView))
1828 Возвращает View
```

<a id="sym-1513983"></a>

## FRHITextureViewCache::GetOrCreateUAV

Source/Runtime/RHI/Private/RHI.cpp, строка 1831 · function

```
FRHIUnorderedAccessView * FRHITextureViewCache::GetOrCreateUAV(FRHICommandListBase & RHICmdList,FRHITexture * Texture,const FRHITextureUAVCreateInfo & UAVCreateInfo)
```

AST · строки 1831–1860

```
1833 Перебор — for (const auto& KeyValue : UAVs)
1835   Если (KeyValue.Key == UAVCreateInfo)
1837     Возвращает KeyValue.Value.GetReference()
1841 Вызывает check(Texture)
1842 Объявляет — ETextureDimension Dimension = Texture->GetDesc().Dimension;
1843 Если (UAVCreateInfo.DimensionOverride.IsSet())
1845   Записывает в Dimension значение *UAVCreateInfo.DimensionOverride
1848 Объявляет — FUnorderedAccessViewRHIRef RHIUnorderedAccessView = RHICmdList.CreateUnorderedAccessView(Texture, FRHIViewDesc::CreateTextureUAV() .SetDimension (Dimension) .SetFormat (UAVCreateInfo.Format) .SetMipLevel (UAVCreateInfo.MipLevel) .SetArrayRange(UAVCreateInfo.FirstArraySlice, UAVCreateInfo.NumArraySlices) .SetPlane (UAVCreateInfo.MetaData) );
1856 Вызывает check(RHIUnorderedAccessView)
1857 Объявляет — FRHIUnorderedAccessView* View = RHIUnorderedAccessView.GetReference();
1858 Вызывает UAVs.Emplace(UAVCreateInfo, MoveTemp(RHIUnorderedAccessView))
1859 Возвращает View
```

<a id="sym-1513984"></a>

## FRHIBufferViewCache::GetOrCreateSRV

Source/Runtime/RHI/Private/RHI.cpp, строка 1862 · function

```
FRHIShaderResourceView * FRHIBufferViewCache::GetOrCreateSRV(FRHICommandListBase & RHICmdList,FRHIBuffer * Buffer,const FRHIBufferSRVCreateInfo & SRVCreateInfo)
```

AST · строки 1862–1914

```
1865 Если (!SRVCreateInfo.RayTracingScene)
1867   Перебор — for (const auto& KeyValue : SRVs)
1869     Если (KeyValue.Key == SRVCreateInfo)
1871       Возвращает KeyValue.Value.GetReference()
1876 Объявляет — auto CreateDesc = FRHIViewDesc::CreateBufferSRV();
1878 Если (EnumHasAnyFlags(Buffer->GetUsage(), BUF_ByteAddressBuffer))
1880   Вызывает CreateDesc.SetType(FRHIViewDesc::EBufferType::Raw)
1882 Иначе
1882   Если (EnumHasAnyFlags(Buffer->GetUsage(), BUF_StructuredBuffer))
1884     Вызывает CreateDesc.SetType(FRHIViewDesc::EBufferType::Structured)
1886   Иначе
1886     Если (EnumHasAnyFlags(Buffer->GetUsage(), BUF_AccelerationStructure))
1888       Вызывает CreateDesc.SetType(FRHIViewDesc::EBufferType::AccelerationStructure)
1889       Вызывает CreateDesc.SetRayTracingScene(SRVCreateInfo.RayTracingScene)
1891     Иначе
1893       Вызывает CreateDesc.SetType(FRHIViewDesc::EBufferType::Typed)
1894       Вызывает CreateDesc.SetFormat(SRVCreateInfo.Format)
1897 Вызывает CreateDesc.SetOffsetInBytes(SRVCreateInfo.StartOffsetBytes)
1899 Если (SRVCreateInfo.NumElements != UINT32_MAX)
1901   Вызывает CreateDesc.SetNumElements(SRVCreateInfo.NumElements)
1904 Объявляет — FShaderResourceViewRHIRef RHIShaderResourceView = RHICmdList.CreateShaderResourceView(Buffer, CreateDesc);
1906 Объявляет — FRHIShaderResourceView* View = RHIShaderResourceView.GetReference();
1908 Если (!SRVCreateInfo.RayTracingScene)
1910   Вызывает SRVs.Emplace(SRVCreateInfo, MoveTemp(RHIShaderResourceView))
1913 Возвращает View
```

<a id="sym-1513985"></a>

## FRHIBufferViewCache::GetOrCreateUAV

Source/Runtime/RHI/Private/RHI.cpp, строка 1916 · function

```
FRHIUnorderedAccessView * FRHIBufferViewCache::GetOrCreateUAV(FRHICommandListBase & RHICmdList,FRHIBuffer * Buffer,const FRHIBufferUAVCreateInfo & UAVCreateInfo)
```

AST · строки 1916–1953

```
1918 Перебор — for (const auto& KeyValue : UAVs)
1920   Если (KeyValue.Key == UAVCreateInfo)
1922     Возвращает KeyValue.Value.GetReference()
1926 Объявляет — auto CreateDesc = FRHIViewDesc::CreateBufferUAV();
1927 Вызывает CreateDesc.SetAtomicCounter(UAVCreateInfo.bSupportsAtomicCounter)
1928 Вызывает CreateDesc.SetAppendBuffer(UAVCreateInfo.bSupportsAppendBuffer)
1930 Если (EnumHasAnyFlags(Buffer->GetUsage(), BUF_ByteAddressBuffer))
1932   Вызывает CreateDesc.SetType(FRHIViewDesc::EBufferType::Raw)
1934 Иначе
1934   Если (EnumHasAnyFlags(Buffer->GetUsage(), BUF_StructuredBuffer))
1936     Вызывает CreateDesc.SetType(FRHIViewDesc::EBufferType::Structured)
1938   Иначе
1938     Если (EnumHasAnyFlags(Buffer->GetUsage(), BUF_AccelerationStructure))
1940       Вызывает CreateDesc.SetType(FRHIViewDesc::EBufferType::AccelerationStructure)
1942     Иначе
1944       Вызывает CreateDesc.SetType(FRHIViewDesc::EBufferType::Typed)
1945       Вызывает CreateDesc.SetFormat(UAVCreateInfo.Format)
1948 Объявляет — FUnorderedAccessViewRHIRef RHIUnorderedAccessView = RHICmdList.CreateUnorderedAccessView(Buffer, CreateDesc);
1950 Объявляет — FRHIUnorderedAccessView* View = RHIUnorderedAccessView.GetReference();
1951 Вызывает UAVs.Emplace(UAVCreateInfo, MoveTemp(RHIUnorderedAccessView))
1952 Возвращает View
```

<a id="sym-1513986"></a>

## FRHITextureViewCache::SetDebugName

Source/Runtime/RHI/Private/RHI.cpp, строка 1957 · function

```
void FRHITextureViewCache::SetDebugName(FRHICommandListBase & RHICmdList,const TCHAR * DebugName)
```

Внешние ветви препроцессора по исходному тексту

```
#if RHI_USE_RESOURCE_DEBUG_NAME
```

AST · строки 1957–1963

```
1959 Перебор — for (const auto& KeyValue : UAVs)
1961   Вызывает RHICmdList.BindDebugLabelName(KeyValue.Value, DebugName)
```

<a id="sym-1513987"></a>

## FRHIBufferViewCache::SetDebugName

Source/Runtime/RHI/Private/RHI.cpp, строка 1965 · function

```
void FRHIBufferViewCache::SetDebugName(FRHICommandListBase & RHICmdList,const TCHAR * DebugName)
```

Внешние ветви препроцессора по исходному тексту

```
#if RHI_USE_RESOURCE_DEBUG_NAME
```

AST · строки 1965–1971

```
1967 Перебор — for (const auto& KeyValue : UAVs)
1969   Вызывает RHICmdList.BindDebugLabelName(KeyValue.Value, DebugName)
```

<a id="sym-1513988"></a>

## FRHITransientTexture::BindDebugLabelName

Source/Runtime/RHI/Private/RHI.cpp, строка 1975 · function

```
void FRHITransientTexture::BindDebugLabelName(FRHICommandListBase & RHICmdList)
```

AST · строки 1975–1982

```
1977 Вызывает ViewCache.SetDebugName(RHICmdList, GetName())
1979 Ветка препроцессора — #if RHI_USE_RESOURCE_DEBUG_NAME
1980   Вызывает RHICmdList.BindDebugLabelName(GetRHI(), GetName())
```

<a id="sym-1513989"></a>

## FRHITransientBuffer::BindDebugLabelName

Source/Runtime/RHI/Private/RHI.cpp, строка 1984 · function

```
void FRHITransientBuffer::BindDebugLabelName(FRHICommandListBase & RHICmdList)
```

AST · строки 1984–1989

```
1986 Вызывает ViewCache.SetDebugName(RHICmdList, GetName())
```

<a id="sym-1513990"></a>

## FDebugName::FDebugName

Source/Runtime/RHI/Private/RHI.cpp, строка 1991 · function

```
FDebugName::FDebugName()
```

AST · строки 1991–1995

```
1992 Инициализирует — : Name() , Number(NAME_NO_NUMBER_INTERNAL)
1994 Пустое тело функции.
```

<a id="sym-1513991"></a>

## FDebugName::FDebugName

Source/Runtime/RHI/Private/RHI.cpp, строка 1997 · function

```
FDebugName::FDebugName(FName InName)
```

AST · строки 1997–2001

```
1998 Инициализирует — : Name(InName) , Number(NAME_NO_NUMBER_INTERNAL)
2000 Пустое тело функции.
```

<a id="sym-1513992"></a>

## FDebugName::FDebugName

Source/Runtime/RHI/Private/RHI.cpp, строка 2003 · function

```
FDebugName::FDebugName(FName InName,int32 InNumber)
```

AST · строки 2003–2007

```
2004 Инициализирует — : Name(InName) , Number(InNumber)
2006 Пустое тело функции.
```

<a id="sym-1513993"></a>

## FDebugName::operator =

Source/Runtime/RHI/Private/RHI.cpp, строка 2009 · function

```
FDebugName & FDebugName::operator =(FName Other)
```

Границы Ctags · строки 2009–2014

```
2011 Записывает в Name значение Other
2012 Записывает в Number значение NAME_NO_NUMBER_INTERNAL
2013 Возвращает *this
```

<a id="sym-1513994"></a>

## FDebugName::ToString

Source/Runtime/RHI/Private/RHI.cpp, строка 2016 · function

```
FString FDebugName::ToString() const
```

AST · строки 2016–2025

```
2018 Объявляет — FString Out;
2019 Вызывает Name.AppendString(Out)
2020 Если (Number != NAME_NO_NUMBER_INTERNAL)
2022   Вызывает Out.Appendf(TEXT("_%u"), Number)
2024 Возвращает Out
```

<a id="sym-1513995"></a>

## FDebugName::ToStringInternal

Source/Runtime/RHI/Private/RHI.cpp, строка 2027 · function

```
uint32 FDebugName::ToStringInternal(TCHAR * Out,const uint32 OutSize) const
```

AST · строки 2027–2052

```
2029 Вызывает check(OutSize > 0)
2030 Объявляет — const uint32 OutLen = OutSize - 1;
2032 Объявляет — uint32 NameLen = Name.ToStringTruncate(Out, OutSize);
2033 Если (Number != NAME_NO_NUMBER_INTERNAL && OutLen > NameLen)
2035   Объявляет — int32 SuffixLen = FCString::Snprintf(Out + NameLen, OutSize - NameLen, TEXT("_%d"), Number);
2036   Если (SuffixLen < 0)
2039     Возвращает OutLen
2041   Иначе
2044     Возвращает NameLen + SuffixLen
2047 Иначе
2050   Возвращает FMath::Min<uint32>(OutLen, NameLen)
```

<a id="sym-1513996"></a>

## FDebugName::AppendString

Source/Runtime/RHI/Private/RHI.cpp, строка 2054 · function

```
void FDebugName::AppendString(FStringBuilderBase & Builder) const
```

AST · строки 2054–2061

```
2056 Вызывает Name.AppendString(Builder)
2057 Если (Number != NAME_NO_NUMBER_INTERNAL)
2059   Операция — Builder << '_' << Number
```

<a id="sym-1513997"></a>

## UE::RHI::UseGPUCrashDebugging

Source/Runtime/RHI/Private/RHI.cpp, строка 2072 · function

```
bool UE::RHI::UseGPUCrashDebugging()
```

AST · строки 2072–2090

```
2074 Объявляет — static const bool bNoGpuCrashDebugging = FParse::Param(FCommandLine::Get(), TEXT("nogpucrashdebugging"));
2075 Объявляет — static const bool bGpuCrashDebugging = FParse::Param(FCommandLine::Get(), TEXT("gpucrashdebugging"));
2078 Если (bNoGpuCrashDebugging)
2080   Возвращает false
2082 Иначе
2082   Если (bGpuCrashDebugging)
2084     Возвращает true
2086   Иначе
2088     Возвращает CVarGPUCrashDebugging.GetValueOnAnyThread() != 0
```

<a id="sym-1513998"></a>

## UE::RHI::ShouldEnableGPUCrashFeature

Source/Runtime/RHI/Private/RHI.cpp, строка 2092 · function

```
bool UE::RHI::ShouldEnableGPUCrashFeature(IConsoleVariable & CVar,TCHAR const * CommandLineSwitch)
```

AST · строки 2092–2131

```
2094 Объявляет — static const bool bNoGpuCrashDebugging = FParse::Param(FCommandLine::Get(), TEXT("nogpucrashdebugging"));
2095 Объявляет — static const bool bGpuCrashDebugging = FParse::Param(FCommandLine::Get(), TEXT("gpucrashdebugging"));
2097 Объявляет — bool bEnabled;
2098 Если (bNoGpuCrashDebugging)
2101   Записывает в bEnabled значение false
2103 Иначе
2103   Если (bGpuCrashDebugging)
2106     Записывает в bEnabled значение true
2108   Иначе
2108     Если (CVarGPUCrashDebugging->GetInt() > 0)
2111       Записывает в bEnabled значение true
2113     Иначе
2116       Записывает в bEnabled значение CVar.GetInt() > 0
2120 Объявляет — int32 Value = 0;
2121 Если (FParse::Value(FCommandLine::Get(), *FString::Printf(TEXT("%s="), CommandLineSwitch), Value))
2123   Записывает в bEnabled значение Value > 0
2125 Иначе
2125   Если (FParse::Param(FCommandLine::Get(), CommandLineSwitch))
2127     Записывает в bEnabled значение true
2130 Возвращает bEnabled
```

<a id="sym-1513999"></a>

## UE::RHI::UseGPUCrashBreadcrumbs

Source/Runtime/RHI/Private/RHI.cpp, строка 2140 · function

```
bool UE::RHI::UseGPUCrashBreadcrumbs()
```

AST · строки 2140–2144

```
2142 Объявляет — static bool bEnabled = ShouldEnableGPUCrashFeature(*CVarGPUCrashDebuggingBreadcrumbs, TEXT("gpubreadcrumbs"));
2143 Возвращает bEnabled
```

<a id="sym-1514000"></a>

## UE::RHI::CopySharedMips

Source/Runtime/RHI/Private/RHI.cpp, строка 2146 · function

```
void UE::RHI::CopySharedMips(FRHICommandList & RHICmdList,FRHITexture * SrcTexture,FRHITexture * DstTexture)
```

AST · строки 2146–2162

```
2148 Объявляет — FRHITextureDesc const& Desc = DstTexture->GetNumMips() < SrcTexture->GetNumMips() ? DstTexture->GetDesc() : SrcTexture->GetDesc();
2152 Объявляет — FRHICopyTextureInfo CopyInfo;
2153 Записывает в CopyInfo.Size.X значение Desc.Extent.X
2154 Записывает в CopyInfo.Size.Y значение Desc.Extent.Y
2155 Записывает в CopyInfo.Size.Z значение Desc.Depth
2156 Записывает в CopyInfo.NumSlices значение Desc.ArraySize
2157 Записывает в CopyInfo.NumMips значение Desc.NumMips
2158 Записывает в CopyInfo.SourceMipIndex значение SrcTexture->GetNumMips() - CopyInfo.NumMips
2159 Записывает в CopyInfo.DestMipIndex значение DstTexture->GetNumMips() - CopyInfo.NumMips
2161 Вызывает RHICmdList.CopyTexture(SrcTexture, DstTexture, CopyInfo)
```

