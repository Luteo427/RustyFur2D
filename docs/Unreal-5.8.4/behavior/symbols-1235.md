# Записи 1234001–1235000

[По модулям](README.md) · [Предыдущий том](symbols-1234.md) · [Следующий том](symbols-1236.md)

<a id="sym-1234001"></a>

## InheritedContextTests::Wait

Source/Runtime/Core/Tests/Async/InheritedContextTest.cpp, строка 146 · prototype

```
EventA. InheritedContextTests::Wait()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234002"></a>

## InheritedContextTests::Wait

Source/Runtime/Core/Tests/Async/InheritedContextTest.cpp, строка 150 · prototype

```
TaskA. InheritedContextTests::Wait()
```

Комментарий исходника

```
Wait until the task is complete even after the event is triggered
otherwise the inherited scope might revert any value after we're out of scope
```

<a id="sym-1234003"></a>

## InheritedContextTests::SetAccessorFlag

Source/Runtime/Core/Tests/Async/InheritedContextTest.cpp, строка 160 · prototype

```
InheritedContextTests::SetAccessorFlag(true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234004"></a>

## InheritedContextTests::ActivateFlag

Source/Runtime/Core/Tests/Async/InheritedContextTest.cpp, строка 161 · prototype

```
UE::FInheritedContextExtensionScope InheritedContextTests::ActivateFlag(GAccessorFlagExt)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234005"></a>

## InheritedContextTests::__anon580605910902

Source/Runtime/Core/Tests/Async/InheritedContextTest.cpp, строка 165 · function

```
InheritedContextTests::__anon580605910902()
```

Лямбда AST · строки 165–181

```
164 Захват лямбды — [&EventA]
166 Вызывает CHECK(GetAccessorFlag())
168 Объявляет — FTaskEvent EventB(TEXT("EventB"));
169 Объявляет — auto TaskB = Launch(TEXT("TaskB"), [&EventB]() { CHECK(GetAccessorFlag()); EventB.Trigger(); });
175 Вызывает EventB.Wait()
179 Вызывает TaskB.Wait()
180 Вызывает EventA.Trigger()
```

<a id="sym-1234006"></a>

## InheritedContextTests::__anon580605910902::__anon580605910a02

Source/Runtime/Core/Tests/Async/InheritedContextTest.cpp, строка 170 · function

```
InheritedContextTests::__anon580605910902::__anon580605910a02()
```

Лямбда AST · строки 170–173

```
169 Захват лямбды — [&EventB]
171 Вызывает CHECK(GetAccessorFlag())
172 Вызывает EventB.Trigger()
```

<a id="sym-1234007"></a>

## InheritedContextTests::Wait

Source/Runtime/Core/Tests/Async/InheritedContextTest.cpp, строка 183 · prototype

```
EventA. InheritedContextTests::Wait()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234008"></a>

## InheritedContextTests::Wait

Source/Runtime/Core/Tests/Async/InheritedContextTest.cpp, строка 187 · prototype

```
TaskA. InheritedContextTests::Wait()
```

Комментарий исходника

```
Wait until the task is complete even after the event is triggered
otherwise the inherited scope might revert any value after we're out of scope
```

<a id="sym-1234009"></a>

## InheritedContextTests::SetAccessorFlag

Source/Runtime/Core/Tests/Async/InheritedContextTest.cpp, строка 189 · prototype

```
InheritedContextTests::SetAccessorFlag(false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234010"></a>

## InheritedContextTests::Guard

Source/Runtime/Core/Tests/Async/InheritedContextTest.cpp, строка 197 · prototype

```
TInheritedGuardValueAccessors<& GetAccessorFlag,& SetAccessorFlag> InheritedContextTests::Guard(true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234011"></a>

## InheritedContextTests::__anon580605910b02

Source/Runtime/Core/Tests/Async/InheritedContextTest.cpp, строка 201 · function

```
InheritedContextTests::__anon580605910b02()
```

Лямбда AST · строки 201–205

```
200 Захват лямбды — [&EventA]
202 Вызывает CHECK(GetAccessorFlag())
204 Вызывает EventA.Trigger()
```

<a id="sym-1234012"></a>

## InheritedContextTests::Wait

Source/Runtime/Core/Tests/Async/InheritedContextTest.cpp, строка 207 · prototype

```
EventA. InheritedContextTests::Wait()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234013"></a>

## InheritedContextTests::Wait

Source/Runtime/Core/Tests/Async/InheritedContextTest.cpp, строка 211 · prototype

```
TaskA. InheritedContextTests::Wait()
```

Комментарий исходника

```
Wait until the task is complete even after the event is triggered
otherwise the inherited scope might revert any value after we're out of scope
```

<a id="sym-1234014"></a>

## InheritedContextTests::__anon580605910c02

Source/Runtime/Core/Tests/Async/InheritedContextTest.cpp, строка 219 · function

```
bool & InheritedContextTests::__anon580605910c02()
```

Лямбда AST · строки 219–219

```
219 Захват лямбды — []
219 Возвращает GTestFlag
```

<a id="sym-1234015"></a>

## InheritedContextTests::Guard

Source/Runtime/Core/Tests/Async/InheritedContextTest.cpp, строка 221 · prototype

```
TGuardValue<bool> InheritedContextTests::Guard(GTestFlag,true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234016"></a>

## InheritedContextTests::ActivateFlag

Source/Runtime/Core/Tests/Async/InheritedContextTest.cpp, строка 222 · prototype

```
UE::FInheritedContextExtensionScope InheritedContextTests::ActivateFlag(GTestFlagExt)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234017"></a>

## InheritedContextTests::__anon580605910d02

Source/Runtime/Core/Tests/Async/InheritedContextTest.cpp, строка 228 · function

```
InheritedContextTests::__anon580605910d02(int32)
```

Лямбда AST · строки 228–233

```
227 Захват лямбды — [&SuccessCount]
229 Если (GTestFlag)
231   Вызывает SuccessCount.fetch_add(1, std::memory_order_relaxed)
```

<a id="sym-1234018"></a>

## InheritedContextTests::ActivateTiming

Source/Runtime/Core/Tests/Async/InheritedContextTest.cpp, строка 247 · prototype

```
UE::FInheritedContextExtensionScope InheritedContextTests::ActivateTiming(TaskTimingExtension)
```

Комментарий исходника

```
Activate the extension now
```

<a id="sym-1234019"></a>

## InheritedContextTests::__anon580605910e02

Source/Runtime/Core/Tests/Async/InheritedContextTest.cpp, строка 253 · function

```
InheritedContextTests::__anon580605910e02()
```

Лямбда AST · строки 253–270

```
252 Захват лямбды — [&EventA]
254 Вызывает FPlatformProcess::Sleep(0.1f)
256 Объявляет — FTaskEvent EventB(TEXT("EventB"));
257 Объявляет — auto TaskB = Launch(TEXT("TaskB"), [&EventB]() { FPlatformProcess::Sleep(0.1f); EventB.Trigger(); });
263 Вызывает EventB.Wait()
267 Вызывает TaskB.Wait()
269 Вызывает EventA.Trigger()
```

<a id="sym-1234020"></a>

## InheritedContextTests::__anon580605910e02::__anon580605910f02

Source/Runtime/Core/Tests/Async/InheritedContextTest.cpp, строка 258 · function

```
InheritedContextTests::__anon580605910e02::__anon580605910f02()
```

Лямбда AST · строки 258–261

```
257 Захват лямбды — [&EventB]
259 Вызывает FPlatformProcess::Sleep(0.1f)
260 Вызывает EventB.Trigger()
```

<a id="sym-1234021"></a>

## InheritedContextTests::Wait

Source/Runtime/Core/Tests/Async/InheritedContextTest.cpp, строка 272 · prototype

```
EventA. InheritedContextTests::Wait()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234022"></a>

## InheritedContextTests::Wait

Source/Runtime/Core/Tests/Async/InheritedContextTest.cpp, строка 276 · prototype

```
TaskA. InheritedContextTests::Wait()
```

Комментарий исходника

```
Wait until the task is complete even after the event is triggered
otherwise the inherited scope might revert any value after we're out of scope
```

<a id="sym-1234023"></a>

## InheritedContextTests::FPlatformTime::ToSeconds64

Source/Runtime/Core/Tests/Async/InheritedContextTest.cpp, строка 281 · prototype

```
CHECK (>=0.3) InheritedContextTests::FPlatformTime::ToSeconds64(TotalCycles)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234024"></a>

## InheritedContextTests::OnDedupApply

Source/Runtime/Core/Tests/Async/InheritedContextTest.cpp, строка 289 · function

```
int32 InheritedContextTests::OnDedupApply()
```

Возвращает результат GApplyCount.fetch_add с аргументами 1, std::memory_order_relaxed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 289–292

```
291 Возвращает GApplyCount.fetch_add(1, std::memory_order_relaxed)
```

<a id="sym-1234025"></a>

## InheritedContextTests::OnDedupRestore

Source/Runtime/Core/Tests/Async/InheritedContextTest.cpp, строка 294 · function

```
void InheritedContextTests::OnDedupRestore(const int32 &,FDedupTracker &)
```

Передаёт управление GApplyCount.fetch_add с аргументами -1, std::memory_order_relaxed. Сам вызов записан как отдельная инструкция.

AST · строки 294–297

```
296 Вызывает GApplyCount.fetch_add(-1, std::memory_order_relaxed)
```

<a id="sym-1234026"></a>

## InheritedContextTests::Scope

Source/Runtime/Core/Tests/Async/InheritedContextTest.cpp, строка 310 · prototype

```
UE::FInheritedContextExtensionScope InheritedContextTests::Scope(Ext)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234027"></a>

## InheritedContextTests::__anon580605911002

Source/Runtime/Core/Tests/Async/InheritedContextTest.cpp, строка 314 · function

```
InheritedContextTests::__anon580605911002()
```

Лямбда AST · строки 314–338

```
313 Захват лямбды — [&Ext, &EventA]
316 Вызывает CHECK(GApplyCount.load(std::memory_order_relaxed) == 1)
321 Объявляет — UE::FInheritedContextExtensionScope InnerScope(Ext);
323 Объявляет — FTaskEvent EventB(TEXT("EventB"));
324 Объявляет — auto TaskB = Launch(TEXT("TaskB"), [&EventB]() { // With correct dedup: TaskA(1) + TaskB(1) = 2 // Without dedup: TaskA(1) + TaskB(2) = 3 CHECK(GApplyCount.load(std::memory_order_relaxed) == 2); EventB.Trigger(); });
332 Вызывает EventB.Wait()
336 Вызывает TaskB.Wait()
337 Вызывает EventA.Trigger()
```

<a id="sym-1234028"></a>

## InheritedContextTests::__anon580605911002::__anon580605911102

Source/Runtime/Core/Tests/Async/InheritedContextTest.cpp, строка 325 · function

```
InheritedContextTests::__anon580605911002::__anon580605911102()
```

Лямбда AST · строки 325–330

```
324 Захват лямбды — [&EventB]
328 Вызывает CHECK(GApplyCount.load(std::memory_order_relaxed) == 2)
329 Вызывает EventB.Trigger()
```

<a id="sym-1234029"></a>

## InheritedContextTests::Wait

Source/Runtime/Core/Tests/Async/InheritedContextTest.cpp, строка 340 · prototype

```
EventA. InheritedContextTests::Wait()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234030"></a>

## InheritedContextTests::Wait

Source/Runtime/Core/Tests/Async/InheritedContextTest.cpp, строка 343 · prototype

```
TaskA. InheritedContextTests::Wait()
```

Комментарий исходника

```
Wait until the task is complete even after the event is triggered
otherwise the inherited scope might revert any value after we're out of scope
```

<a id="sym-1234031"></a>

## InheritedContextTests::__anon580605911202

Source/Runtime/Core/Tests/Async/InheritedContextTest.cpp, строка 357 · function

```
bool & InheritedContextTests::__anon580605911202()
```

Лямбда AST · строки 357–357

```
357 Захват лямбды — []
357 Возвращает GTestFlag
```

<a id="sym-1234032"></a>

## InheritedContextTests::Guard

Source/Runtime/Core/Tests/Async/InheritedContextTest.cpp, строка 359 · prototype

```
TGuardValue<bool> InheritedContextTests::Guard(GTestFlag,true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234033"></a>

## InheritedContextTests::__anon580605911302

Source/Runtime/Core/Tests/Async/InheritedContextTest.cpp, строка 364 · function

```
InheritedContextTests::__anon580605911302()
```

Лямбда AST · строки 364–381

```
363 Захват лямбды — [&EventA]
365 Вызывает CHECK(!GTestFlag)
367 Объявляет — FTaskEvent EventB(TEXT("EventB"));
368 Объявляет — auto TaskB = Launch(TEXT("TaskB"), [&EventB]() { CHECK(!GTestFlag); EventB.Trigger(); });
375 Вызывает EventB.Wait()
378 Вызывает TaskB.Wait()
380 Вызывает EventA.Trigger()
```

<a id="sym-1234034"></a>

## InheritedContextTests::__anon580605911302::__anon580605911402

Source/Runtime/Core/Tests/Async/InheritedContextTest.cpp, строка 369 · function

```
InheritedContextTests::__anon580605911302::__anon580605911402()
```

Лямбда AST · строки 369–373

```
368 Захват лямбды — [&EventB]
370 Вызывает CHECK(!GTestFlag)
372 Вызывает EventB.Trigger()
```

<a id="sym-1234035"></a>

## InheritedContextTests::Wait

Source/Runtime/Core/Tests/Async/InheritedContextTest.cpp, строка 383 · prototype

```
EventA. InheritedContextTests::Wait()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234036"></a>

## InheritedContextTests::Wait

Source/Runtime/Core/Tests/Async/InheritedContextTest.cpp, строка 386 · prototype

```
TaskA. InheritedContextTests::Wait()
```

Комментарий исходника

```
Wait until the task is complete even after the event is triggered
otherwise the inherited scope might revert any value after we're out of scope
```

<a id="sym-1234037"></a>

## InheritedContextTests::__anon580605911502

Source/Runtime/Core/Tests/Async/InheritedContextTest.cpp, строка 396 · function

```
bool & InheritedContextTests::__anon580605911502()
```

Лямбда AST · строки 396–396

```
396 Захват лямбды — []
396 Возвращает GTestFlags[0]
```

<a id="sym-1234038"></a>

## InheritedContextTests::__anon580605911602

Source/Runtime/Core/Tests/Async/InheritedContextTest.cpp, строка 397 · function

```
bool & InheritedContextTests::__anon580605911602()
```

Лямбда AST · строки 397–397

```
397 Захват лямбды — []
397 Возвращает GTestFlags[1]
```

<a id="sym-1234039"></a>

## InheritedContextTests::__anon580605911702

Source/Runtime/Core/Tests/Async/InheritedContextTest.cpp, строка 399 · function

```
bool & InheritedContextTests::__anon580605911702()
```

Лямбда AST · строки 399–399

```
399 Захват лямбды — []
399 Возвращает GTestFlags[3]
```

<a id="sym-1234040"></a>

## InheritedContextTests::__anon580605911802

Source/Runtime/Core/Tests/Async/InheritedContextTest.cpp, строка 400 · function

```
bool & InheritedContextTests::__anon580605911802()
```

Лямбда AST · строки 400–400

```
400 Захват лямбды — []
400 Возвращает GTestFlags[4]
```

<a id="sym-1234041"></a>

## InheritedContextTests::__anon580605911902

Source/Runtime/Core/Tests/Async/InheritedContextTest.cpp, строка 404 · function

```
InheritedContextTests::__anon580605911902()
```

Лямбда AST · строки 404–429

```
403 Захват лямбды — [&EventA]
405 Вызывает CHECK(GTestFlags[0])
406 Вызывает CHECK(GTestFlags[1])
407 Вызывает CHECK(!GTestFlags[2])
408 Вызывает CHECK(GTestFlags[3])
409 Вызывает CHECK(GTestFlags[4])
411 Объявляет — FTaskEvent EventB(TEXT("EventB"));
412 Объявляет — auto TaskB = Launch(TEXT("TaskB"), [&EventB]() { CHECK(GTestFlags[0]); CHECK(GTestFlags[1]); CHECK(!GTestFlags[2]); CHECK(GTestFlags[3]); CHECK(GTestFlags[4]); EventB.Trigger(); });
423 Вызывает EventB.Wait()
427 Вызывает TaskB.Wait()
428 Вызывает EventA.Trigger()
```

<a id="sym-1234042"></a>

## InheritedContextTests::__anon580605911902::__anon580605911a02

Source/Runtime/Core/Tests/Async/InheritedContextTest.cpp, строка 413 · function

```
InheritedContextTests::__anon580605911902::__anon580605911a02()
```

Лямбда AST · строки 413–421

```
412 Захват лямбды — [&EventB]
414 Вызывает CHECK(GTestFlags[0])
415 Вызывает CHECK(GTestFlags[1])
416 Вызывает CHECK(!GTestFlags[2])
417 Вызывает CHECK(GTestFlags[3])
418 Вызывает CHECK(GTestFlags[4])
420 Вызывает EventB.Trigger()
```

<a id="sym-1234043"></a>

## InheritedContextTests::Wait

Source/Runtime/Core/Tests/Async/InheritedContextTest.cpp, строка 431 · prototype

```
EventA. InheritedContextTests::Wait()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234044"></a>

## InheritedContextTests::Wait

Source/Runtime/Core/Tests/Async/InheritedContextTest.cpp, строка 435 · prototype

```
TaskA. InheritedContextTests::Wait()
```

Комментарий исходника

```
Wait until the task is complete even after the event is triggered
otherwise the inherited scope might revert any value after we're out of scope
```

<a id="sym-1234045"></a>

## InheritedContextTests::OnApplyOrdered

Source/Runtime/Core/Tests/Async/InheritedContextTest.cpp, строка 448 · function

```
int32 InheritedContextTests::OnApplyOrdered()
```

AST · строки 448–453

```
450 Объявляет — int32 Pos = GOrderApplyCounter.fetch_add(1, std::memory_order_seq_cst);
451 Записывает в GApplySequence[Pos] значение Id
452 Возвращает 0
```

<a id="sym-1234046"></a>

## InheritedContextTests::OnRestoreOrdered

Source/Runtime/Core/Tests/Async/InheritedContextTest.cpp, строка 456 · function

```
void InheritedContextTests::OnRestoreOrdered(const int32 &,FOrderState &)
```

AST · строки 456–460

```
458 Объявляет — int32 Pos = GOrderRestoreCounter.fetch_add(1, std::memory_order_seq_cst);
459 Записывает в GRestoreSequence[Pos] значение Id
```

<a id="sym-1234047"></a>

## InheritedContextTests::Scope0

Source/Runtime/Core/Tests/Async/InheritedContextTest.cpp, строка 489 · prototype

```
UE::FInheritedContextExtensionScope InheritedContextTests::Scope0(Ext0)
```

Комментарий исходника

```
Activate scopes in definition order 0, 1, 2.
The scope chain linked list will be 2 -> 1 -> 0 (LIFO), and entries are
captured in that order. Apply iterates backward to replay in definition order.
```

<a id="sym-1234048"></a>

## InheritedContextTests::Scope1

Source/Runtime/Core/Tests/Async/InheritedContextTest.cpp, строка 490 · prototype

```
UE::FInheritedContextExtensionScope InheritedContextTests::Scope1(Ext1)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234049"></a>

## InheritedContextTests::Scope2

Source/Runtime/Core/Tests/Async/InheritedContextTest.cpp, строка 491 · prototype

```
UE::FInheritedContextExtensionScope InheritedContextTests::Scope2(Ext2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234050"></a>

## InheritedContextTests::__anon580605911b02

Source/Runtime/Core/Tests/Async/InheritedContextTest.cpp, строка 497 · function

```
InheritedContextTests::__anon580605911b02()
```

Лямбда AST · строки 497–508

```
496 Захват лямбды — [&EventA]
502 Вызывает CHECK(GOrderApplyCounter.load(std::memory_order_seq_cst) == 3)
503 Вызывает CHECK(GApplySequence[0] == 0)
504 Вызывает CHECK(GApplySequence[1] == 1)
505 Вызывает CHECK(GApplySequence[2] == 2)
507 Вызывает EventA.Trigger()
```

<a id="sym-1234051"></a>

## InheritedContextTests::Wait

Source/Runtime/Core/Tests/Async/InheritedContextTest.cpp, строка 510 · prototype

```
EventA. InheritedContextTests::Wait()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234052"></a>

## InheritedContextTests::Wait

Source/Runtime/Core/Tests/Async/InheritedContextTest.cpp, строка 514 · prototype

```
TaskA. InheritedContextTests::Wait()
```

Комментарий исходника

```
Wait until the task is complete even after the event is triggered
otherwise the inherited scope might revert any value after we're out of scope
```

<a id="sym-1234053"></a>

## InheritedContextTests::__anon580605911c02

Source/Runtime/Core/Tests/Async/InheritedContextTest.cpp, строка 534 · function

```
int32 & InheritedContextTests::__anon580605911c02()
```

Лямбда AST · строки 534–534

```
534 Захват лямбды — []
534 Возвращает GValue
```

<a id="sym-1234054"></a>

## InheritedContextTests::Scope1

Source/Runtime/Core/Tests/Async/InheritedContextTest.cpp, строка 539 · prototype

```
UE::FInheritedContextExtensionScope InheritedContextTests::Scope1(GValueExt)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234055"></a>

## InheritedContextTests::Scope2

Source/Runtime/Core/Tests/Async/InheritedContextTest.cpp, строка 542 · prototype

```
UE::FInheritedContextExtensionScope InheritedContextTests::Scope2(GValueExt)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234056"></a>

## InheritedContextTests::Scope3

Source/Runtime/Core/Tests/Async/InheritedContextTest.cpp, строка 545 · prototype

```
UE::FInheritedContextExtensionScope InheritedContextTests::Scope3(GValueExt)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234057"></a>

## InheritedContextTests::__anon580605911d02

Source/Runtime/Core/Tests/Async/InheritedContextTest.cpp, строка 551 · function

```
InheritedContextTests::__anon580605911d02()
```

Лямбда AST · строки 551–557

```
550 Захват лямбды — [&EventA]
554 Вызывает CHECK(GValue == 30)
556 Вызывает EventA.Trigger()
```

<a id="sym-1234058"></a>

## InheritedContextTests::Wait

Source/Runtime/Core/Tests/Async/InheritedContextTest.cpp, строка 559 · prototype

```
EventA. InheritedContextTests::Wait()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234059"></a>

## InheritedContextTests::Wait

Source/Runtime/Core/Tests/Async/InheritedContextTest.cpp, строка 563 · prototype

```
TaskA. InheritedContextTests::Wait()
```

Комментарий исходника

```
Wait until the task is complete even after the event is triggered
otherwise the inherited scope might revert any value after we're out of scope
```

<a id="sym-1234060"></a>

## InheritedContextTests::__anon580605911e02

Source/Runtime/Core/Tests/Async/InheritedContextTest.cpp, строка 577 · function

```
bool & InheritedContextTests::__anon580605911e02()
```

Лямбда AST · строки 577–577

```
577 Захват лямбды — []
577 Возвращает GTestFlag
```

<a id="sym-1234061"></a>

## InheritedContextTests::Guard

Source/Runtime/Core/Tests/Async/InheritedContextTest.cpp, строка 579 · prototype

```
TGuardValue<bool> InheritedContextTests::Guard(GTestFlag,true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234062"></a>

## InheritedContextTests::ActivateFlag

Source/Runtime/Core/Tests/Async/InheritedContextTest.cpp, строка 580 · prototype

```
UE::FInheritedContextExtensionScope InheritedContextTests::ActivateFlag(GTestFlagExt)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234063"></a>

## InheritedContextTests::__anon580605911f02

Source/Runtime/Core/Tests/Async/InheritedContextTest.cpp, строка 583 · function

```
InheritedContextTests::__anon580605911f02()
```

Лямбда AST · строки 583–600

```
582 Захват лямбды — [&EventA]
584 Вызывает CHECK(GTestFlag)
586 Объявляет — TGuardValue<bool> Guard(GTestFlag, false);
588 Объявляет — FTaskEvent EventB(TEXT("EventB"));
589 Вызывает Launch(TEXT("TaskB"), [&EventB]() { CHECK(!GTestFlag); TGuardValue<bool> Guard(GTestFlag, true); EventB.Trigger(); })
597 Вызывает EventB.Wait()
599 Вызывает EventA.Trigger()
```

<a id="sym-1234064"></a>

## InheritedContextTests::__anon580605911f02::__anon580605912002

Source/Runtime/Core/Tests/Async/InheritedContextTest.cpp, строка 590 · function

```
InheritedContextTests::__anon580605911f02::__anon580605912002()
```

Лямбда AST · строки 590–595

```
589 Захват лямбды — [&EventB]
591 Вызывает CHECK(!GTestFlag)
592 Объявляет — TGuardValue<bool> Guard(GTestFlag, true);
594 Вызывает EventB.Trigger()
```

<a id="sym-1234065"></a>

## InheritedContextTests::Trigger

Source/Runtime/Core/Tests/Async/InheritedContextTest.cpp, строка 604 · prototype

```
StartEvent. InheritedContextTests::Trigger()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234066"></a>

## InheritedContextTests::Wait

Source/Runtime/Core/Tests/Async/InheritedContextTest.cpp, строка 605 · prototype

```
EventA. InheritedContextTests::Wait()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234067"></a>

## InheritedContextTests::Wait

Source/Runtime/Core/Tests/Async/InheritedContextTest.cpp, строка 609 · prototype

```
TaskA. InheritedContextTests::Wait()
```

Комментарий исходника

```
Wait until the task is complete even after the event is triggered
otherwise the inherited scope might revert any value after we're out of scope
```

<a id="sym-1234068"></a>

## UE::Notify

Source/Runtime/Core/Tests/Async/ManualResetEventTest.cpp, строка 21 · prototype

```
Event. UE::Notify()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234069"></a>

## UE::Wait

Source/Runtime/Core/Tests/Async/ManualResetEventTest.cpp, строка 22 · prototype

```
Event. UE::Wait()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 105](symbols-1235.md#sym-1234138) · [строка 158](symbols-1235.md#sym-1234139) · [строка 208](symbols-1235.md#sym-1234140) · [строка 254](symbols-1235.md#sym-1234141)

<a id="sym-1234070"></a>

## UE::Reset

Source/Runtime/Core/Tests/Async/ManualResetEventTest.cpp, строка 27 · prototype

```
Event. UE::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234071"></a>

## UE::__anon20f044d30102

Source/Runtime/Core/Tests/Async/ManualResetEventTest.cpp, строка 33 · function

```
UE::__anon20f044d30102
```

Лямбда AST · строки 33–33

```
33 Захват лямбды — [&Event]
33 Вызывает Event.Notify()
```

<a id="sym-1234072"></a>

## UE::Wait

Source/Runtime/Core/Tests/Async/ManualResetEventTest.cpp, строка 34 · prototype

```
Event. UE::Wait()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 105](symbols-1235.md#sym-1234138) · [строка 158](symbols-1235.md#sym-1234139) · [строка 208](symbols-1235.md#sym-1234140) · [строка 254](symbols-1235.md#sym-1234141)

<a id="sym-1234073"></a>

## UE::Notify

Source/Runtime/Core/Tests/Async/ManualResetEventTest.cpp, строка 36 · prototype

```
Event. UE::Notify()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234074"></a>

## UE::Reset

Source/Runtime/Core/Tests/Async/ManualResetEventTest.cpp, строка 38 · prototype

```
Event. UE::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234075"></a>

## UE::TestConcurrency

Source/Runtime/Core/Tests/Async/MutexLockRateTest.cpp, строка 27 · function

```
double UE::TestConcurrency(const int32 TaskCount,BodyType && Body)
```

AST · строки 27–75

```
29 Объявляет — constexpr int32 MaxTaskCount = 256;
30 Вызывает check(TaskCount <= MaxTaskCount)
32 Объявляет — LowLevelTasks::FTask Tasks[MaxTaskCount];
33 Объявляет — std::atomic<int32> StartCount = TaskCount;
34 Объявляет — std::atomic<int32> EndCount = TaskCount;
36 Объявляет — const auto TaskBody = [&Body, &StartCount, &EndCount](int32 TaskIndex) { StartCount.fetch_sub(1, std::memory_order_relaxed); while (StartCount.load(std::memory_order_relaxed) > 0) { } Invoke(Body, TaskIndex); EndCount.fetch_sub(1, std::memory_order_relaxed); };
46 Цикл — for (int32 TaskIndex = 1; TaskIndex < TaskCount; ++TaskIndex)
48   Вызывает Tasks[TaskIndex].Init(UE_SOURCE_LOCATION, LowLevelTasks::ETaskPriority::Normal, [&TaskBody, TaskIndex] { Invoke(TaskBody, TaskIndex); })
52   Вызывает verify(LowLevelTasks::TryLaunch(Tasks[TaskIndex]))
55 Цикл с условием — while (StartCount.load(std::memory_order_relaxed) > 1)
59 Объявляет — const double StartTime = FPlatformTime::Seconds();
60 Вызывает StartCount.fetch_sub(1, std::memory_order_relaxed)
61 Вызывает Invoke(Body, 0)
62 Цикл с условием — while (EndCount.load(std::memory_order_relaxed) > 1)
65 Объявляет — const double EndTime = FPlatformTime::Seconds();
67 Перебор — for (LowLevelTasks::FTask& Task : MakeArrayView(Tasks, TaskCount))
69   Цикл с условием — while (!Task.IsCompleted())
74 Возвращает EndTime - StartTime
```

<a id="sym-1234076"></a>

## UE::TestConcurrency::__anon77b4ddf80102

Source/Runtime/Core/Tests/Async/MutexLockRateTest.cpp, строка 37 · function

```
UE::TestConcurrency::__anon77b4ddf80102(int32 TaskIndex)
```

Лямбда AST · строки 37–44

```
36 Захват лямбды — [&Body, &StartCount, &EndCount]
38 Вызывает StartCount.fetch_sub(1, std::memory_order_relaxed)
39 Цикл с условием — while (StartCount.load(std::memory_order_relaxed) > 0)
42 Вызывает Invoke(Body, TaskIndex)
43 Вызывает EndCount.fetch_sub(1, std::memory_order_relaxed)
```

<a id="sym-1234077"></a>

## UE::TestConcurrency::__anon77b4ddf80202

Source/Runtime/Core/Tests/Async/MutexLockRateTest.cpp, строка 49 · function

```
UE::TestConcurrency::__anon77b4ddf80202
```

Лямбда AST · строки 49–51

```
48 Захват лямбды — [&TaskBody, TaskIndex]
50 Вызывает Invoke(TaskBody, TaskIndex)
```

<a id="sym-1234078"></a>

## UE::TestLockRate

Source/Runtime/Core/Tests/Async/MutexLockRateTest.cpp, строка 78 · function

```
void UE::TestLockRate(LockType & Mutex,int32 LockTarget,int32 IterationCount)
```

AST с фрагментами · строки 78–145

```
80 Объявляет — using namespace UE::Core::Private;
82 Вызывает UE_LOGF(LogCore, Display, "%-8ls %12ls %12ls %12ls", TEXT("Threads"), TEXT("LockRate"), TEXT("Mean"), TEXT("StdDev"))
84 Объявляет — static const int32 MinThreadCount = [] { int32 Value = 1; FParse::Value(FCommandLine::Get(), TEXT("-MinThreadCount="), Value); return Value; }();
90 Объявляет — static const int32 MaxThreadCount = [] { int32 Value = 1024; FParse::Value(FCommandLine::Get(), TEXT("-MaxThreadCount="), Value); return Value; }();
97 Операция — struct FIteration { int64 LockRate = 0; int64 LockCount = 0; TArray<int64> LockCountByThread; }
103 Объявляет — TArray<FIteration> Iterations;
105 Объявляет — const int32 ThreadLimit = FMath::Min((int32)LowLevelTasks::FScheduler::Get().GetNumWorkers(), FPlatformMisc::NumberOfCores());
106 Цикл — for (int32 ThreadCount = FPlatformMath::Min(MinThreadCount, ThreadLimit); ThreadCount <= FPlatformMath::Min(MaxThreadCount, ThreadLimit); ++ThreadCount)
108   Вызывает Iterations.Reset(IterationCount)
109   Цикл — for (int32 Iteration = 0; Iteration < IterationCount; ++Iteration)
111     Объявляет — TArray<int64> LockCountByThread;
112     Вызывает LockCountByThread.AddZeroed(ThreadCount)
113     Объявляет — std::atomic<bool> bStop = false;
114     Объявляет — std::atomic<int64> LockCount = 0;
115     Объявляет — const double Duration = TestConcurrency(ThreadCount, [&Mutex, &LockCount, &LockCountByThread, LockTarget, &bStop](int32 ThreadIndex) { int64 ThreadLockCount = 0; while (!bStop.load(std::memory_order_relaxed)) { Mutex.Lock(); Mutex.Unlock(); if (++ThreadLockCount >= LockTarget && ThreadIndex == 0) { bStop.store(true, std::memory_order_relaxed); } } LockCount.fetch_add(ThreadLockCount, std::memory_order_relaxed); LockCountByThread[ThreadIndex] = ThreadLockCount; });
130     Вызывает Iterations.Add({int64(LockCount / Duration), LockCount, MoveTemp(LockCountByThread)})
133   Вызывает Algo::SortBy(Iterations, &FIteration::LockRate)
134   Объявляет — const FIteration& Iteration = Iterations.Last();
135   Объявляет — const int64 LockRate = Iteration.LockRate;
136   Объявляет — const int64 LockCountMean = Iteration.LockCount / ThreadCount;
137   Объявляет — const int64 LockCountStdDev = int64(FMath::Sqrt(double(Algo::TransformAccumulate(Iteration.LockCountByThread, [LockCountMean](int64 ThreadLockRate) { return FMath::Square(FMath::Abs(ThreadLockRate - LockCountMean)); }, int64(0))) / ThreadCount));
143   Вызывает UE_LOG(LogCore, Display, TEXT("%-8d %12" INT64_FMT " %12" INT64_FMT " %12" INT64_FMT), ThreadCount, LockRate, LockCountMean, LockCountStdDev)
```

<a id="sym-1234079"></a>

## UE::TestLockRate::__anon77b4ddf80302

Source/Runtime/Core/Tests/Async/MutexLockRateTest.cpp, строка 85 · function

```
UE::TestLockRate::__anon77b4ddf80302
```

Лямбда AST · строки 85–89

```
84 Захват лямбды — []
86 Объявляет — int32 Value = 1;
87 Вызывает FParse::Value(FCommandLine::Get(), TEXT("-MinThreadCount="), Value)
88 Возвращает Value
```

<a id="sym-1234080"></a>

## UE::TestLockRate::__anon77b4ddf80402

Source/Runtime/Core/Tests/Async/MutexLockRateTest.cpp, строка 91 · function

```
UE::TestLockRate::__anon77b4ddf80402
```

Лямбда AST · строки 91–95

```
90 Захват лямбды — []
92 Объявляет — int32 Value = 1024;
93 Вызывает FParse::Value(FCommandLine::Get(), TEXT("-MaxThreadCount="), Value)
94 Возвращает Value
```

<a id="sym-1234081"></a>

## UE::TestLockRate::__anon77b4ddf80502

Source/Runtime/Core/Tests/Async/MutexLockRateTest.cpp, строка 116 · function

```
UE::TestLockRate::__anon77b4ddf80502(int32 ThreadIndex)
```

Лямбда AST · строки 116–129

```
115 Захват лямбды — [&Mutex, &LockCount, &LockCountByThread, LockTarget, &bStop]
117 Объявляет — int64 ThreadLockCount = 0;
118 Цикл с условием — while (!bStop.load(std::memory_order_relaxed))
120   Вызывает Mutex.Lock()
121   Вызывает Mutex.Unlock()
122   Если (++ThreadLockCount >= LockTarget && ThreadIndex == 0)
124     Вызывает bStop.store(true, std::memory_order_relaxed)
127 Вызывает LockCount.fetch_add(ThreadLockCount, std::memory_order_relaxed)
128 Записывает в LockCountByThread[ThreadIndex] значение ThreadLockCount
```

<a id="sym-1234082"></a>

## UE::TestLockRate::__anon77b4ddf80602

Source/Runtime/Core/Tests/Async/MutexLockRateTest.cpp, строка 139 · function

```
UE::TestLockRate::__anon77b4ddf80602(int64 ThreadLockRate)
```

Лямбда AST · строки 139–141

```
138 Захват лямбды — [LockCountMean]
140 Возвращает FMath::Square(FMath::Abs(ThreadLockRate - LockCountMean))
```

<a id="sym-1234083"></a>

## UE::LowLevelTasks::FScheduler::Get

Source/Runtime/Core/Tests/Async/MutexLockRateTest.cpp, строка 163 · prototype

```
UE::LowLevelTasks::FScheduler::Get()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234084"></a>

## UE::NoTime

Source/Runtime/Core/Tests/Async/MutexLockRateTest.cpp, строка 167 · prototype

```
TGuardValue UE::NoTime(GPrintLogTimes,ELogTimes::None)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234085"></a>

## UE::NoCategory

Source/Runtime/Core/Tests/Async/MutexLockRateTest.cpp, строка 168 · prototype

```
TGuardValue UE::NoCategory(GPrintLogCategory,false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234086"></a>

## UE::NoVerbosity

Source/Runtime/Core/Tests/Async/MutexLockRateTest.cpp, строка 169 · prototype

```
TGuardValue UE::NoVerbosity(GPrintLogVerbosity,false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234087"></a>

## UE::FCommandLine::Get

Source/Runtime/Core/Tests/Async/MutexLockRateTest.cpp, строка 172 · prototype

```
FParse::Value (,TEXT ("-LockTarget="),LockTarget) UE::FCommandLine::Get()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234088"></a>

## UE::FCommandLine::Get

Source/Runtime/Core/Tests/Async/MutexLockRateTest.cpp, строка 174 · prototype

```
FParse::Value (,TEXT ("-Iterations="),IterationCount) UE::FCommandLine::Get()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234089"></a>

## UE::FExternalMutexType::Lock

Source/Runtime/Core/Tests/Async/MutexLockRateTest.cpp, строка 214 · function

```
void UE::FExternalMutexType::Lock()
```

Передаёт управление Mutex.Lock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 214–214

```
214 Вызывает Mutex.Lock()
```

<a id="sym-1234090"></a>

## UE::FExternalMutexType::Unlock

Source/Runtime/Core/Tests/Async/MutexLockRateTest.cpp, строка 215 · function

```
void UE::FExternalMutexType::Unlock()
```

Передаёт управление Mutex.Unlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 215–215

```
215 Вызывает Mutex.Unlock()
```

<a id="sym-1234091"></a>

## UE::FIntrusiveMutexType::Lock

Source/Runtime/Core/Tests/Async/MutexLockRateTest.cpp, строка 227 · function

```
void UE::FIntrusiveMutexType::Lock()
```

AST · строки 227–227

```
227 Вызывает TIntrusiveMutex<FIntrusiveMutexRateTestParams>::Lock(State)
```

<a id="sym-1234092"></a>

## UE::FIntrusiveMutexType::Unlock

Source/Runtime/Core/Tests/Async/MutexLockRateTest.cpp, строка 228 · function

```
void UE::FIntrusiveMutexType::Unlock()
```

AST · строки 228–228

```
228 Вызывает TIntrusiveMutex<FIntrusiveMutexRateTestParams>::Unlock(State)
```

<a id="sym-1234093"></a>

## UE::__anone713e5430102

Source/Runtime/Core/Tests/Async/MutexTest.cpp, строка 32 · function

```
UE::__anone713e5430102
```

Лямбда AST · строки 32–41

```
31 Захват лямбды — [&Mutex, &TasksComplete]
33 Цикл с условием — while (!Mutex.TryLock()) // spin on attempting to acquire the lock
35   Вызывает FPlatformProcess::YieldThread()
37 Вызывает CHECK(Mutex.IsLocked())
38 Вызывает CHECK(!Mutex.TryLock())
39 Операция — TasksComplete++
40 Вызывает Mutex.Unlock()
```

<a id="sym-1234094"></a>

## UE::Unlock

Source/Runtime/Core/Tests/Async/MutexTest.cpp, строка 44 · prototype

```
Mutex. UE::Unlock()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234095"></a>

## UE::Join

Source/Runtime/Core/Tests/Async/MutexTest.cpp, строка 54 · prototype

```
Thread. UE::Join()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234096"></a>

## UE::Lock

Source/Runtime/Core/Tests/Async/MutexTest.cpp, строка 64 · prototype

```
Mutex. UE::Lock()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234097"></a>

## UE::__anone713e5430202

Source/Runtime/Core/Tests/Async/MutexTest.cpp, строка 72 · function

```
UE::__anone713e5430202
```

Лямбда AST · строки 72–76

```
71 Захват лямбды — [&Mutex, &TasksComplete]
73 Объявляет — TUniqueLock Lock(Mutex);
74 Вызывает CHECK(Mutex.IsLocked())
75 Операция — TasksComplete++
```

<a id="sym-1234098"></a>

## UE::Unlock

Source/Runtime/Core/Tests/Async/MutexTest.cpp, строка 79 · prototype

```
Mutex. UE::Unlock()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234099"></a>

## UE::Join

Source/Runtime/Core/Tests/Async/MutexTest.cpp, строка 89 · prototype

```
Thread. UE::Join()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234100"></a>

## UE::__anon7741ddab0102

Source/Runtime/Core/Tests/Async/ParkingLotTest.cpp, строка 28 · function

```
UE::__anon7741ddab0102
```

Лямбда AST · строки 28–37

```
27 Захват лямбды — [&WaitCount, OutState = &WaitStates[Index]]
29 Объявляет — int32 CanWaitCount = 0;
30 Объявляет — int32 BeforeWaitCount = 0;
31 Записывает в *OutState значение ParkingLot::Wait(&WaitCount, [&CanWaitCount] { ++CanWaitCount; return true; }, [&BeforeWaitCount, &WaitCount] { ++BeforeWaitCount; WaitCount.fetch_add(1); })
34 Вызывает WaitCount.fetch_sub(1)
35 Вызывает CHECK(CanWaitCount == 1)
36 Вызывает CHECK(BeforeWaitCount == 1)
```

<a id="sym-1234101"></a>

## UE::__anon7741ddab0102::__anon7741ddab0202

Source/Runtime/Core/Tests/Async/ParkingLotTest.cpp, строка 32 · function

```
UE::__anon7741ddab0102::__anon7741ddab0202
```

Лямбда AST · строки 32–32

```
32 Захват лямбды — [&CanWaitCount]
32 Операция — ++CanWaitCount
32 Возвращает true
```

<a id="sym-1234102"></a>

## UE::__anon7741ddab0102::__anon7741ddab0302

Source/Runtime/Core/Tests/Async/ParkingLotTest.cpp, строка 33 · function

```
UE::__anon7741ddab0102::__anon7741ddab0302
```

Лямбда AST · строки 33–33

```
33 Захват лямбды — [&BeforeWaitCount, &WaitCount]
33 Операция — ++BeforeWaitCount
33 Вызывает WaitCount.fetch_add(1)
```

<a id="sym-1234103"></a>

## UE::__anon7741ddab0402

Source/Runtime/Core/Tests/Async/ParkingLotTest.cpp, строка 53 · function

```
uint64 UE::__anon7741ddab0402(ParkingLot::FWakeState WakeState)
```

Лямбда AST · строки 53–58

```
52 Захват лямбды — [&]
54 Операция — ++WakeCount
55 Записывает в bDidWake значение WakeState.bDidWake
56 Записывает в bHasWaitingThreads значение WakeState.bHasWaitingThreads
57 Возвращает ++Sequence
```

<a id="sym-1234104"></a>

## UE::Join

Source/Runtime/Core/Tests/Async/ParkingLotTest.cpp, строка 82 · prototype

```
Thread. UE::Join()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234105"></a>

## UE::__anon7741ddab0502

Source/Runtime/Core/Tests/Async/ParkingLotTest.cpp, строка 92 · function

```
UE::__anon7741ddab0502
```

Лямбда AST · строки 92–92

```
92 Захват лямбды — [&CanWaitCount]
92 Операция — ++CanWaitCount
92 Возвращает false
```

<a id="sym-1234106"></a>

## UE::__anon7741ddab0602

Source/Runtime/Core/Tests/Async/ParkingLotTest.cpp, строка 93 · function

```
UE::__anon7741ddab0602
```

Лямбда AST · строки 93–93

```
93 Захват лямбды — [&BeforeWaitCount]
93 Операция — ++BeforeWaitCount
```

<a id="sym-1234107"></a>

## UE::__anon7741ddab0702

Source/Runtime/Core/Tests/Async/ParkingLotTest.cpp, строка 107 · function

```
UE::__anon7741ddab0702
```

Лямбда AST · строки 107–107

```
107 Захват лямбды — [&CanWaitCount]
107 Операция — ++CanWaitCount
107 Возвращает true
```

<a id="sym-1234108"></a>

## UE::__anon7741ddab0802

Source/Runtime/Core/Tests/Async/ParkingLotTest.cpp, строка 108 · function

```
UE::__anon7741ddab0802
```

Лямбда AST · строки 108–108

```
108 Захват лямбды — [&BeforeWaitCount]
108 Операция — ++BeforeWaitCount
```

<a id="sym-1234109"></a>

## UE::__anon7741ddab0902

Source/Runtime/Core/Tests/Async/ParkingLotTest.cpp, строка 123 · function

```
UE::__anon7741ddab0902
```

Лямбда AST · строки 123–123

```
123 Захват лямбды — [&CanWaitCount]
123 Операция — ++CanWaitCount
123 Возвращает true
```

<a id="sym-1234110"></a>

## UE::__anon7741ddab0a02

Source/Runtime/Core/Tests/Async/ParkingLotTest.cpp, строка 124 · function

```
UE::__anon7741ddab0a02
```

Лямбда AST · строки 124–124

```
124 Захват лямбды — [&BeforeWaitCount]
124 Операция — ++BeforeWaitCount
```

<a id="sym-1234111"></a>

## UE::__anon7741ddab0b02

Source/Runtime/Core/Tests/Async/ParkingLotTest.cpp, строка 137 · function

```
UE::__anon7741ddab0b02
```

Лямбда AST · строки 137–150

```
136 Захват лямбды — []
138 Объявляет — constexpr int32 Count = 512;
139 Объявляет — std::atomic<int32> Remaining = Count;
140 Вызывает ParallelFor(TEXT("WaitFor"), Count, 1, [&Remaining](int32) { int32 Value = 0; ParkingLot::WaitFor(&Value, [] { return true; }, [&Remaining] { Remaining.fetch_sub(1, std::memory_order_relaxed); }, FMonotonicTimeSpan::FromMilliseconds(1.0)); })
149 Вызывает CHECK(Remaining == 0)
```

<a id="sym-1234112"></a>

## UE::__anon7741ddab0b02::__anon7741ddab0c02

Source/Runtime/Core/Tests/Async/ParkingLotTest.cpp, строка 141 · function

```
UE::__anon7741ddab0b02::__anon7741ddab0c02(int32)
```

Лямбда AST · строки 141–148

```
140 Захват лямбды — [&Remaining]
142 Объявляет — int32 Value = 0;
143 Вызывает ParkingLot::WaitFor(&Value, [] { return true; }, [&Remaining] { Remaining.fetch_sub(1, std::memory_order_relaxed); }, FMonotonicTimeSpan::FromMilliseconds(1.0))
```

<a id="sym-1234113"></a>

## UE::__anon7741ddab0b02::__anon7741ddab0c02::__anon7741ddab0d02

Source/Runtime/Core/Tests/Async/ParkingLotTest.cpp, строка 143 · function

```
UE::__anon7741ddab0b02::__anon7741ddab0c02::__anon7741ddab0d02
```

Лямбда AST · строки 143–143

```
143 Захват лямбды — []
143 Возвращает true
```

<a id="sym-1234114"></a>

## UE::__anon7741ddab0b02::__anon7741ddab0c02::__anon7741ddab0e02

Source/Runtime/Core/Tests/Async/ParkingLotTest.cpp, строка 145 · function

```
UE::__anon7741ddab0b02::__anon7741ddab0c02::__anon7741ddab0e02
```

Лямбда AST · строки 145–147

```
144 Захват лямбды — [&Remaining]
146 Вызывает Remaining.fetch_sub(1, std::memory_order_relaxed)
```

<a id="sym-1234115"></a>

## UE::SemaphoreTests::TestSemaphoreWakeUpPerf

Source/Runtime/Core/Tests/Async/SemaphoreTest.cpp, строка 23 · function

```
void UE::SemaphoreTests::TestSemaphoreWakeUpPerf()
```

AST · строки 23–91

```
25 Объявляет — TArray<FThread> Threads;
26 Вызывает Threads.Reserve(NumThreads)
27 Объявляет — std::atomic<bool> bQuit{ false };
29 Объявляет — FSemaphore Semaphore{ 0, NumThreads };
30 Объявляет — std::atomic<uint32> Sync1{ 0 };
31 Объявляет — std::atomic<uint32> Sync2{ 0 };
33 Цикл — for (uint32 i = 0; i < NumThreads; ++i)
35   Вызывает Threads.Emplace(TEXT("SemaphoreWakeUpPerfTest"), [&Semaphore, &Sync1, &Sync2, &bQuit] { while (!bQuit) { Semaphore.Acquire(); --Sync1; while (Sync1 != 0) { } --Sync2; } } )
51 Объявляет — auto Iteration = [&Semaphore, &Sync1, &Sync2] { Sync2 = NumThreads; Sync1 = NumThreads; if constexpr (ReleaseAllAtOnce) { Semaphore.Release(NumThreads); } else { for (uint32 i = 0; i < NumThreads; ++i) { Semaphore.Release(); } } while (Sync2 != 0) { } FPlatformProcess::Sleep(0.0); };
74 Цикл — for (uint32 i = 0; i < NumLoops; ++i)
76   Вызывает Iteration()
79 Записывает в Sync1 значение NumThreads
80 Записывает в bQuit значение true
82 Вызывает Semaphore.Release(NumThreads)
83 Цикл с условием — while (Sync1 != 0)
87 Перебор — for (FThread& Thread : Threads)
89   Вызывает Thread.Join()
```

<a id="sym-1234116"></a>

## UE::SemaphoreTests::TestSemaphoreWakeUpPerf::__anon208096140102

Source/Runtime/Core/Tests/Async/SemaphoreTest.cpp, строка 37 · function

```
UE::SemaphoreTests::TestSemaphoreWakeUpPerf::__anon208096140102
```

Лямбда AST · строки 37–47

```
36 Захват лямбды — [&Semaphore, &Sync1, &Sync2, &bQuit]
38 Цикл с условием — while (!bQuit)
40   Вызывает Semaphore.Acquire()
41   Операция — --Sync1
42   Цикл с условием — while (Sync1 != 0)
45   Операция — --Sync2
```

<a id="sym-1234117"></a>

## UE::SemaphoreTests::TestSemaphoreWakeUpPerf::__anon208096140202

Source/Runtime/Core/Tests/Async/SemaphoreTest.cpp, строка 52 · function

```
UE::SemaphoreTests::TestSemaphoreWakeUpPerf::__anon208096140202
```

Лямбда AST · строки 52–72

```
51 Захват лямбды — [&Semaphore, &Sync1, &Sync2]
53 Записывает в Sync2 значение NumThreads
54 Записывает в Sync1 значение NumThreads
56 Если (ReleaseAllAtOnce)
58   Вызывает Semaphore.Release(NumThreads)
60 Иначе
62   Цикл — for (uint32 i = 0; i < NumThreads; ++i)
64     Вызывает Semaphore.Release()
68 Цикл с условием — while (Sync2 != 0)
71 Вызывает FPlatformProcess::Sleep(0.0)
```

<a id="sym-1234118"></a>

## UE::SemaphoreTests::TestMultiEventWakeUpPerf

Source/Runtime/Core/Tests/Async/SemaphoreTest.cpp, строка 94 · function

```
void UE::SemaphoreTests::TestMultiEventWakeUpPerf()
```

AST · строки 94–159

```
96 Объявляет — TArray<FThread> Threads;
97 Вызывает Threads.Reserve(NumThreads)
98 Объявляет — std::atomic<bool> bQuit{ false };
100 Объявляет — FEventRef Events[NumThreads];
102 Объявляет — std::atomic<uint32> Sync1{ 0 };
103 Объявляет — std::atomic<uint32> Sync2{ 0 };
105 Цикл — for (uint32 i = 0; i < NumThreads; ++i)
107   Вызывает Threads.Emplace(TEXT("MultiEventWakeUpPerfTest"), [Event = &Events[i], &Sync1, &Sync2, &bQuit]() { while (!bQuit) { Event->Get()->Wait(); --Sync1; while (Sync1 != 0) { } --Sync2; } } )
123 Объявляет — auto Iteration = [&Events, &Sync1, &Sync2] { Sync2 = NumThreads; Sync1 = NumThreads; for (uint32 i = 0; i < NumThreads; ++i) { Events[i]->Trigger(); } while (Sync2 != 0) { } FPlatformProcess::Sleep(0.0); };
139 Цикл — for (uint32 i = 0; i != NumLoops; ++i)
141   Вызывает Iteration()
144 Записывает в Sync1 значение NumThreads
145 Записывает в bQuit значение true
147 Цикл — for (int i = 0; i != NumThreads; ++i)
149   Вызывает Events[i]->Trigger()
151 Цикл с условием — while (Sync1 != 0)
155 Перебор — for (FThread& Thread : Threads)
157   Вызывает Thread.Join()
```

<a id="sym-1234119"></a>

## UE::SemaphoreTests::TestMultiEventWakeUpPerf::__anon208096140302

Source/Runtime/Core/Tests/Async/SemaphoreTest.cpp, строка 109 · function

```
UE::SemaphoreTests::TestMultiEventWakeUpPerf::__anon208096140302()
```

Лямбда AST · строки 109–119

```
108 Захват лямбды — [Event = &Events[i], &Sync1, &Sync2, &bQuit]
110 Цикл с условием — while (!bQuit)
112   Вызывает Event->Get()->Wait()
113   Операция — --Sync1
114   Цикл с условием — while (Sync1 != 0)
117   Операция — --Sync2
```

<a id="sym-1234120"></a>

## UE::SemaphoreTests::TestMultiEventWakeUpPerf::__anon208096140402

Source/Runtime/Core/Tests/Async/SemaphoreTest.cpp, строка 124 · function

```
UE::SemaphoreTests::TestMultiEventWakeUpPerf::__anon208096140402
```

Лямбда AST · строки 124–137

```
123 Захват лямбды — [&Events, &Sync1, &Sync2]
125 Записывает в Sync2 значение NumThreads
126 Записывает в Sync1 значение NumThreads
128 Цикл — for (uint32 i = 0; i < NumThreads; ++i)
130   Вызывает Events[i]->Trigger()
133 Цикл с условием — while (Sync2 != 0)
136 Вызывает FPlatformProcess::Sleep(0.0)
```

<a id="sym-1234121"></a>

## UE::Lock

Source/Runtime/Core/Tests/Async/SharedMutexTest.cpp, строка 23 · prototype

```
Mutex. UE::Lock()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234122"></a>

## UE::TDynamicSharedLock

Source/Runtime/Core/Tests/Async/SharedMutexTest.cpp, строка 24 · prototype

```
CHECK_FALSE (.TryLock ()) UE::TDynamicSharedLock(Mutex,DeferLock)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234123"></a>

## UE::Unlock

Source/Runtime/Core/Tests/Async/SharedMutexTest.cpp, строка 25 · prototype

```
Mutex. UE::Unlock()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234124"></a>

## UE::Unlock

Source/Runtime/Core/Tests/Async/SharedMutexTest.cpp, строка 28 · prototype

```
Mutex. UE::Unlock()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234125"></a>

## UE::Lock1

Source/Runtime/Core/Tests/Async/SharedMutexTest.cpp, строка 33 · prototype

```
TSharedLock UE::Lock1(Mutex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234126"></a>

## UE::Lock2

Source/Runtime/Core/Tests/Async/SharedMutexTest.cpp, строка 34 · prototype

```
TSharedLock UE::Lock2(Mutex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234127"></a>

## UE::Lock3

Source/Runtime/Core/Tests/Async/SharedMutexTest.cpp, строка 35 · prototype

```
TSharedLock UE::Lock3(Mutex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234128"></a>

## UE::Lock1

Source/Runtime/Core/Tests/Async/SharedMutexTest.cpp, строка 40 · prototype

```
TDynamicSharedLock UE::Lock1(Mutex,DeferLock)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234129"></a>

## UE::Lock2

Source/Runtime/Core/Tests/Async/SharedMutexTest.cpp, строка 41 · prototype

```
TDynamicSharedLock UE::Lock2(Mutex,DeferLock)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234130"></a>

## UE::Lock3

Source/Runtime/Core/Tests/Async/SharedMutexTest.cpp, строка 42 · prototype

```
TDynamicSharedLock UE::Lock3(Mutex,DeferLock)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234131"></a>

## UE::Unlock

Source/Runtime/Core/Tests/Async/SharedMutexTest.cpp, строка 50 · prototype

```
Mutex. UE::Unlock()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234132"></a>

## UE::__anon4f797d9a0102

Source/Runtime/Core/Tests/Async/SharedMutexTest.cpp, строка 59 · function

```
UE::__anon4f797d9a0102(int32 Index)
```

Лямбда AST · строки 59–65

```
58 Захват лямбды — [&Events]
60 Возвращает [&Events, Index] { Events[Index].Wait(); Events[Index].Reset(); }
```

<a id="sym-1234133"></a>

## UE::__anon4f797d9a0102::__anon4f797d9a0202

Source/Runtime/Core/Tests/Async/SharedMutexTest.cpp, строка 61 · function

```
UE::__anon4f797d9a0102::__anon4f797d9a0202
```

Лямбда AST · строки 61–64

```
60 Захват лямбды — [&Events, Index]
62 Вызывает Events[Index].Wait()
63 Вызывает Events[Index].Reset()
```

<a id="sym-1234134"></a>

## UE::__anon4f797d9a0302

Source/Runtime/Core/Tests/Async/SharedMutexTest.cpp, строка 67 · function

```
UE::__anon4f797d9a0302(int32 Index)
```

Лямбда AST · строки 67–70

```
66 Захват лямбды — [&Events]
68 Вызывает Events[Index].Notify()
69 Вызывает FPlatformProcess::YieldThread()
```

<a id="sym-1234135"></a>

## UE::FCountdownEvent::Reset

Source/Runtime/Core/Tests/Async/SharedMutexTest.cpp, строка 75 · function

```
void UE::FCountdownEvent::Reset(int32 Count)
```

AST · строки 75–79

```
77 Вызывает Counter.store(Count, std::memory_order_relaxed)
78 Вызывает Event.Reset()
```

<a id="sym-1234136"></a>

## UE::FCountdownEvent::Notify

Source/Runtime/Core/Tests/Async/SharedMutexTest.cpp, строка 81 · function

```
void UE::FCountdownEvent::Notify()
```

AST · строки 81–87

```
83 Если (Counter.fetch_sub(1, std::memory_order_release) == 1)
85   Вызывает Event.Notify()
```

<a id="sym-1234137"></a>

## UE::FCountdownEvent::Wait

Source/Runtime/Core/Tests/Async/SharedMutexTest.cpp, строка 89 · function

```
void UE::FCountdownEvent::Wait()
```

Передаёт управление Event.Wait без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 89–92

```
91 Вызывает Event.Wait()
```

<a id="sym-1234138"></a>

## UE::__anon4f797d9a0402

Source/Runtime/Core/Tests/Async/SharedMutexTest.cpp, строка 101 · function

```
UE::__anon4f797d9a0402
```

Лямбда AST · строки 101–153

```
100 Захват лямбды — [&Mutex, &Counter, &CountdownEvent, &Wake, Wait = MakeWait(0)]
103 Вызывает Mutex.Lock()
104 Вызывает Wake(1)
105 Вызывает Wait()
106 Записывает в Counter значение 1
107 Вызывает Mutex.Unlock()
110 Вызывает Wait()
111 Вызывает Wake(2)
112 Вызывает Mutex.LockShared()
113 Вызывает CHECK(Counter == 2)
116 Вызывает Wake(1)
117 Вызывает Wait()
118 Записывает в Counter значение 3
119 Вызывает Mutex.UnlockShared()
122 Вызывает Wait()
123 Вызывает Wake(1)
124 Вызывает Mutex.LockShared()
125 Вызывает CHECK(Counter == 4)
126 Вызывает Wait()
127 Вызывает Mutex.UnlockShared()
130 Вызывает CountdownEvent.Reset(3)
131 Вызывает Wake(1)
132 Вызывает Wake(2)
133 Вызывает Wake(3)
134 Цикл — for (int32 I = 0; I < 16384; ++I)
136   Вызывает Mutex.LockShared()
137   Вызывает FPlatformProcess::YieldThread()
138   Вызывает Mutex.UnlockShared()
140 Вызывает CountdownEvent.Wait()
142 Если (GIsBuildMachine)
144   Завершает вызов без значения
148 Вызывает Mutex.LockShared()
149 Записывает в Counter значение 5
150 Вызывает Wake(1)
151 Вызывает Wait()
152 Вызывает Mutex.UnlockShared()
```

<a id="sym-1234139"></a>

## UE::__anon4f797d9a0502

Source/Runtime/Core/Tests/Async/SharedMutexTest.cpp, строка 156 · function

```
UE::__anon4f797d9a0502
```

Лямбда AST · строки 156–203

```
155 Захват лямбды — [&Mutex, &Counter, &CountdownEvent, &Wake, Wait = MakeWait(1)]
158 Вызывает Wait()
159 Вызывает Wake(2)
160 Вызывает Mutex.Lock()
161 Вызывает CHECK(Counter == 1)
164 Вызывает Wake(0)
165 Вызывает Wait()
166 Записывает в Counter значение 2
167 Вызывает Mutex.Unlock()
170 Вызывает Wait()
171 Вызывает Wake(2)
172 Вызывает Mutex.Lock()
173 Вызывает CHECK(Counter == 3)
176 Вызывает Wake(2)
177 Вызывает Wait()
178 Записывает в Counter значение 4
179 Вызывает Mutex.Unlock()
182 Вызывает Wait()
183 Цикл — for (int32 I = 0; I < 16384; ++I)
185   Вызывает Mutex.LockShared()
186   Вызывает FPlatformProcess::YieldThread()
187   Вызывает Mutex.UnlockShared()
189 Вызывает CountdownEvent.Notify()
191 Если (GIsBuildMachine)
193   Завершает вызов без значения
197 Вызывает Wait()
198 Вызывает Wake(2)
199 Вызывает Mutex.Lock()
200 Вызывает CHECK(Counter == 5)
201 Записывает в Counter значение 6
202 Вызывает Mutex.Unlock()
```

<a id="sym-1234140"></a>

## UE::__anon4f797d9a0602

Source/Runtime/Core/Tests/Async/SharedMutexTest.cpp, строка 206 · function

```
UE::__anon4f797d9a0602
```

Лямбда AST · строки 206–249

```
205 Захват лямбды — [&Mutex, &Counter, &CountdownEvent, &Wake, Wait = MakeWait(2)]
208 Вызывает Wait()
209 Вызывает Wake(0)
212 Вызывает Wait()
213 Вызывает Wake(1)
216 Вызывает Wait()
217 Вызывает Wake(0)
220 Вызывает Wait()
221 Вызывает Wake(3)
222 Вызывает Mutex.LockShared()
223 Вызывает CHECK(Counter == 4)
224 Вызывает Wake(3)
225 Вызывает Mutex.UnlockShared()
228 Вызывает Wait()
229 Цикл — for (int32 I = 0; I < 16384; ++I)
231   Вызывает Mutex.LockShared()
232   Вызывает FPlatformProcess::YieldThread()
233   Вызывает Mutex.UnlockShared()
235 Вызывает CountdownEvent.Notify()
237 Если (GIsBuildMachine)
239   Завершает вызов без значения
243 Вызывает Wait()
244 Вызывает FPlatformProcess::Sleep(0.001f)
245 Вызывает Wake(0)
246 Вызывает Mutex.LockShared()
247 Вызывает CHECK(Counter == 6)
248 Вызывает Mutex.UnlockShared()
```

<a id="sym-1234141"></a>

## UE::__anon4f797d9a0702

Source/Runtime/Core/Tests/Async/SharedMutexTest.cpp, строка 252 · function

```
UE::__anon4f797d9a0702
```

Лямбда AST · строки 252–271

```
251 Захват лямбды — [&Mutex, &Counter, &CountdownEvent, &Wake, Wait = MakeWait(3)]
254 Вызывает Wait()
255 Вызывает Wake(0)
256 Вызывает Mutex.LockShared()
257 Вызывает CHECK(Counter == 4)
258 Вызывает Wait()
259 Вызывает Wake(0)
260 Вызывает Mutex.UnlockShared()
263 Вызывает Wait()
264 Цикл — for (int32 I = 0; I < 16384; ++I)
266   Вызывает Mutex.LockShared()
267   Вызывает FPlatformProcess::YieldThread()
268   Вызывает Mutex.UnlockShared()
270 Вызывает CountdownEvent.Notify()
```

<a id="sym-1234142"></a>

## UE::Join

Source/Runtime/Core/Tests/Async/SharedMutexTest.cpp, строка 273 · prototype

```
Thread0. UE::Join()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234143"></a>

## UE::Join

Source/Runtime/Core/Tests/Async/SharedMutexTest.cpp, строка 274 · prototype

```
Thread1. UE::Join()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234144"></a>

## UE::Join

Source/Runtime/Core/Tests/Async/SharedMutexTest.cpp, строка 275 · prototype

```
Thread2. UE::Join()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234145"></a>

## UE::Join

Source/Runtime/Core/Tests/Async/SharedMutexTest.cpp, строка 276 · prototype

```
Thread3. UE::Join()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234146"></a>

## UE::Lock

Source/Runtime/Core/Tests/Async/SharedRecursiveMutexTest.cpp, строка 23 · prototype

```
Mutex. UE::Lock()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234147"></a>

## UE::TDynamicSharedLock

Source/Runtime/Core/Tests/Async/SharedRecursiveMutexTest.cpp, строка 24 · prototype

```
CHECK_FALSE (.TryLock ()) UE::TDynamicSharedLock(Mutex,DeferLock)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234148"></a>

## UE::Unlock

Source/Runtime/Core/Tests/Async/SharedRecursiveMutexTest.cpp, строка 25 · prototype

```
Mutex. UE::Unlock()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234149"></a>

## UE::Unlock

Source/Runtime/Core/Tests/Async/SharedRecursiveMutexTest.cpp, строка 28 · prototype

```
Mutex. UE::Unlock()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234150"></a>

## UE::Lock1

Source/Runtime/Core/Tests/Async/SharedRecursiveMutexTest.cpp, строка 31 · prototype

```
TSharedLock UE::Lock1(Mutex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234151"></a>

## UE::Lock2

Source/Runtime/Core/Tests/Async/SharedRecursiveMutexTest.cpp, строка 32 · prototype

```
TSharedLock UE::Lock2(Mutex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234152"></a>

## UE::Lock3

Source/Runtime/Core/Tests/Async/SharedRecursiveMutexTest.cpp, строка 33 · prototype

```
TSharedLock UE::Lock3(Mutex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234153"></a>

## UE::Lock1

Source/Runtime/Core/Tests/Async/SharedRecursiveMutexTest.cpp, строка 38 · prototype

```
TDynamicSharedLock UE::Lock1(Mutex,DeferLock)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234154"></a>

## UE::Lock2

Source/Runtime/Core/Tests/Async/SharedRecursiveMutexTest.cpp, строка 39 · prototype

```
TDynamicSharedLock UE::Lock2(Mutex,DeferLock)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234155"></a>

## UE::Lock3

Source/Runtime/Core/Tests/Async/SharedRecursiveMutexTest.cpp, строка 40 · prototype

```
TDynamicSharedLock UE::Lock3(Mutex,DeferLock)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234156"></a>

## UE::Unlock

Source/Runtime/Core/Tests/Async/SharedRecursiveMutexTest.cpp, строка 49 · prototype

```
Mutex. UE::Unlock()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234157"></a>

## UE::Unlock

Source/Runtime/Core/Tests/Async/SharedRecursiveMutexTest.cpp, строка 50 · prototype

```
Mutex. UE::Unlock()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234158"></a>

## UE::Lock

Source/Runtime/Core/Tests/Async/SharedRecursiveMutexTest.cpp, строка 52 · prototype

```
Mutex. UE::Lock()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234159"></a>

## UE::Lock

Source/Runtime/Core/Tests/Async/SharedRecursiveMutexTest.cpp, строка 53 · prototype

```
Mutex. UE::Lock()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234160"></a>

## UE::Unlock

Source/Runtime/Core/Tests/Async/SharedRecursiveMutexTest.cpp, строка 54 · prototype

```
Mutex. UE::Unlock()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234161"></a>

## UE::Unlock

Source/Runtime/Core/Tests/Async/SharedRecursiveMutexTest.cpp, строка 55 · prototype

```
Mutex. UE::Unlock()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234162"></a>

## UE::__anon6a05fbf20102

Source/Runtime/Core/Tests/Async/SharedRecursiveMutexTest.cpp, строка 64 · function

```
UE::__anon6a05fbf20102(int32 Index)
```

Лямбда AST · строки 64–70

```
63 Захват лямбды — [&Events]
65 Возвращает [&Events, Index] { Events[Index].Wait(); Events[Index].Reset(); }
```

<a id="sym-1234163"></a>

## UE::__anon6a05fbf20102::__anon6a05fbf20202

Source/Runtime/Core/Tests/Async/SharedRecursiveMutexTest.cpp, строка 66 · function

```
UE::__anon6a05fbf20102::__anon6a05fbf20202
```

Лямбда AST · строки 66–69

```
65 Захват лямбды — [&Events, Index]
67 Вызывает Events[Index].Wait()
68 Вызывает Events[Index].Reset()
```

<a id="sym-1234164"></a>

## UE::__anon6a05fbf20302

Source/Runtime/Core/Tests/Async/SharedRecursiveMutexTest.cpp, строка 72 · function

```
UE::__anon6a05fbf20302(int32 Index)
```

Лямбда AST · строки 72–75

```
71 Захват лямбды — [&Events]
73 Вызывает Events[Index].Notify()
74 Вызывает FPlatformProcess::YieldThread()
```

<a id="sym-1234165"></a>

## UE::FCountdownEvent::Reset

Source/Runtime/Core/Tests/Async/SharedRecursiveMutexTest.cpp, строка 80 · function

```
void UE::FCountdownEvent::Reset(int32 Count)
```

AST · строки 80–84

```
82 Вызывает Counter.store(Count, std::memory_order_relaxed)
83 Вызывает Event.Reset()
```

<a id="sym-1234166"></a>

## UE::FCountdownEvent::Notify

Source/Runtime/Core/Tests/Async/SharedRecursiveMutexTest.cpp, строка 86 · function

```
void UE::FCountdownEvent::Notify()
```

AST · строки 86–92

```
88 Если (Counter.fetch_sub(1, std::memory_order_release) == 1)
90   Вызывает Event.Notify()
```

<a id="sym-1234167"></a>

## UE::FCountdownEvent::Wait

Source/Runtime/Core/Tests/Async/SharedRecursiveMutexTest.cpp, строка 94 · function

```
void UE::FCountdownEvent::Wait()
```

Передаёт управление Event.Wait без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 94–97

```
96 Вызывает Event.Wait()
```

<a id="sym-1234168"></a>

## UE::__anon6a05fbf20402

Source/Runtime/Core/Tests/Async/SharedRecursiveMutexTest.cpp, строка 106 · function

```
UE::__anon6a05fbf20402
```

Лямбда AST · строки 106–164

```
105 Захват лямбды — [&Mutex, &Counter, &CountdownEvent, &Wake, Wait = MakeWait(0)]
107 Объявляет — TDynamicSharedLock SharedLock1(Mutex, DeferLock);
108 Объявляет — TDynamicSharedLock SharedLock2(Mutex, DeferLock);
111 Вызывает Mutex.Lock()
112 Вызывает Wake(1)
113 Вызывает Wait()
114 Записывает в Counter значение 1
115 Вызывает Mutex.Unlock()
118 Вызывает Wait()
119 Вызывает Wake(2)
120 Вызывает SharedLock1.Lock()
121 Вызывает CHECK(Counter == 2)
124 Вызывает Wake(1)
125 Вызывает Wait()
126 Записывает в Counter значение 3
127 Вызывает CHECK(SharedLock2.TryLock())
128 Вызывает SharedLock2.Unlock()
129 Вызывает SharedLock1.Unlock()
132 Вызывает Wait()
133 Вызывает Wake(1)
134 Вызывает SharedLock1.Lock()
135 Вызывает CHECK(Counter == 4)
136 Вызывает Wait()
137 Вызывает SharedLock1.Unlock()
140 Вызывает CountdownEvent.Reset(3)
141 Вызывает Wake(1)
142 Вызывает Wake(2)
143 Вызывает Wake(3)
144 Цикл — for (int32 I = 0; I < 16384; ++I)
146   Объявляет — TSharedLock Lock(Mutex);
147   Вызывает FPlatformProcess::YieldThread()
149 Вызывает CountdownEvent.Wait()
151 Если (GIsBuildMachine)
153   Завершает вызов без значения
157 Вызывает SharedLock1.Lock()
158 Записывает в Counter значение 5
159 Вызывает Wake(1)
160 Вызывает Wait()
161 Вызывает SharedLock2.Lock()
162 Вызывает SharedLock1.Unlock()
163 Вызывает SharedLock2.Unlock()
```

<a id="sym-1234169"></a>

## UE::__anon6a05fbf20502

Source/Runtime/Core/Tests/Async/SharedRecursiveMutexTest.cpp, строка 167 · function

```
UE::__anon6a05fbf20502
```

Лямбда AST · строки 167–213

```
166 Захват лямбды — [&Mutex, &Counter, &CountdownEvent, &Wake, Wait = MakeWait(1)]
169 Вызывает Wait()
170 Вызывает Wake(2)
171 Вызывает Mutex.Lock()
172 Вызывает CHECK(Counter == 1)
175 Вызывает Wake(0)
176 Вызывает Wait()
177 Записывает в Counter значение 2
178 Вызывает Mutex.Unlock()
181 Вызывает Wait()
182 Вызывает Wake(2)
183 Вызывает Mutex.Lock()
184 Вызывает CHECK(Counter == 3)
187 Вызывает Wake(2)
188 Вызывает Wait()
189 Записывает в Counter значение 4
190 Вызывает Mutex.Unlock()
193 Вызывает Wait()
194 Цикл — for (int32 I = 0; I < 16384; ++I)
196   Объявляет — TSharedLock Lock(Mutex);
197   Вызывает FPlatformProcess::YieldThread()
199 Вызывает CountdownEvent.Notify()
201 Если (GIsBuildMachine)
203   Завершает вызов без значения
207 Вызывает Wait()
208 Вызывает Wake(2)
209 Вызывает Mutex.Lock()
210 Вызывает CHECK(Counter == 5)
211 Записывает в Counter значение 6
212 Вызывает Mutex.Unlock()
```

<a id="sym-1234170"></a>

## UE::__anon6a05fbf20602

Source/Runtime/Core/Tests/Async/SharedRecursiveMutexTest.cpp, строка 216 · function

```
UE::__anon6a05fbf20602
```

Лямбда AST · строки 216–260

```
215 Захват лямбды — [&Mutex, &Counter, &CountdownEvent, &Wake, Wait = MakeWait(2)]
217 Объявляет — TDynamicSharedLock SharedLock(Mutex, DeferLock);
220 Вызывает Wait()
221 Вызывает Wake(0)
224 Вызывает Wait()
225 Вызывает Wake(1)
228 Вызывает Wait()
229 Вызывает Wake(0)
232 Вызывает Wait()
233 Вызывает Wake(3)
234 Вызывает SharedLock.Lock()
235 Вызывает CHECK(Counter == 4)
236 Вызывает Wake(3)
237 Вызывает SharedLock.Unlock()
240 Вызывает Wait()
241 Цикл — for (int32 I = 0; I < 16384; ++I)
243   Объявляет — TSharedLock Lock(Mutex);
244   Вызывает FPlatformProcess::YieldThread()
246 Вызывает CountdownEvent.Notify()
248 Если (GIsBuildMachine)
250   Завершает вызов без значения
254 Вызывает Wait()
255 Вызывает FPlatformProcess::Sleep(0.001f)
256 Вызывает Wake(0)
257 Вызывает SharedLock.Lock()
258 Вызывает CHECK(Counter == 6)
259 Вызывает SharedLock.Unlock()
```

<a id="sym-1234171"></a>

## UE::__anon6a05fbf20702

Source/Runtime/Core/Tests/Async/SharedRecursiveMutexTest.cpp, строка 263 · function

```
UE::__anon6a05fbf20702
```

Лямбда AST · строки 263–283

```
262 Захват лямбды — [&Mutex, &Counter, &CountdownEvent, &Wake, Wait = MakeWait(3)]
264 Объявляет — TDynamicSharedLock SharedLock(Mutex, DeferLock);
267 Вызывает Wait()
268 Вызывает Wake(0)
269 Вызывает SharedLock.Lock()
270 Вызывает CHECK(Counter == 4)
271 Вызывает Wait()
272 Вызывает Wake(0)
273 Вызывает SharedLock.Unlock()
276 Вызывает Wait()
277 Цикл — for (int32 I = 0; I < 16384; ++I)
279   Объявляет — TSharedLock Lock(Mutex);
280   Вызывает FPlatformProcess::YieldThread()
282 Вызывает CountdownEvent.Notify()
```

<a id="sym-1234172"></a>

## UE::Join

Source/Runtime/Core/Tests/Async/SharedRecursiveMutexTest.cpp, строка 285 · prototype

```
Thread0. UE::Join()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234173"></a>

## UE::Join

Source/Runtime/Core/Tests/Async/SharedRecursiveMutexTest.cpp, строка 286 · prototype

```
Thread1. UE::Join()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234174"></a>

## UE::Join

Source/Runtime/Core/Tests/Async/SharedRecursiveMutexTest.cpp, строка 287 · prototype

```
Thread2. UE::Join()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234175"></a>

## UE::Join

Source/Runtime/Core/Tests/Async/SharedRecursiveMutexTest.cpp, строка 288 · prototype

```
Thread3. UE::Join()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234176"></a>

## OldTaskGraphTests::DoWork

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 27 · function

```
void OldTaskGraphTests::DoWork(const void * Hash,FThreadSafeCounter & Counter,FThreadSafeCounter & Cycles,int32 Work)
```

AST · строки 27–44

```
29 Если (Work > 0)
31   Объявляет — uint32 CyclesStart = FPlatformTime::Cycles();
32   Вызывает Counter.Increment()
33   Объявляет — int32 Sum = 0;
34   Цикл — for (int32 Index = 0; Index < Work; Index++)
36     Обновляет Sum операцией += с PointerHash(((const uint64*)Hash) + Index)
38   Вызывает Cycles.Add(FPlatformTime::Cycles() - CyclesStart + (Sum & 1))
40 Иначе
40   Если (Work == 0)
42     Вызывает Counter.Increment()
```

<a id="sym-1234177"></a>

## OldTaskGraphTests::PrintResult

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 46 · function

```
void OldTaskGraphTests::PrintResult(double & StartTime,double & QueueTime,double & EndTime,FThreadSafeCounter & Counter,FThreadSafeCounter & Cycles,const TCHAR * Message)
```

AST · строки 46–58

```
48 Вызывает UE_LOGF(LogConsoleResponse, Display, "Total %6.3fms   %6.3fms queue   %6.3fms wait   %6.3fms work   : %ls" , float(1000.0 * (EndTime - StartTime)), float(1000.0 * (QueueTime - StartTime)), float(1000.0 * (EndTime - QueueTime)), float(FPlatformTime::GetSecondsPerCycle() * double(Cycles.GetValue()) * 1000.0) , Message )
53 Вызывает Counter.Reset()
54 Вызывает Cycles.Reset()
55 Записывает в StartTime значение 0.0
56 Записывает в QueueTime значение 0.0
57 Записывает в EndTime значение 0.0
```

<a id="sym-1234178"></a>

## OldTaskGraphTests::TaskGraphBenchmark

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 60 · function

```
void OldTaskGraphTests::TaskGraphBenchmark(const TArray<FString> & Args)
```

AST · строки 60–328

```
62 Объявляет — FSlowHeartBeatScope SuspendHeartBeat;
64 Объявляет — double StartTime, QueueTime, EndTime;
65 Объявляет — FThreadSafeCounter Counter;
66 Объявляет — FThreadSafeCounter Cycles;
68 Если (!FTaskGraphInterface::IsMultithread())
70   Вызывает UE_LOGF(LogConsoleResponse, Display, "WARNING: TaskGraphBenchmark disabled for non multi-threading platforms")
71   Завершает вызов без значения
74 Если (Args.Num() == 1 && Args[0] == TEXT("infinite"))
76   Цикл с условием — while (true)
79     Записывает в StartTime значение FPlatformTime::Seconds()
81     Вызывает ParallelFor(1000, [&Counter, &Cycles](int32 Index) { FFunctionGraphTask::CreateAndDispatchWhenReady( [&Counter, &Cycles](ENamedThreads::Type CurrentThread, const FGraphEventRef& CompletionEvent) { DoWork(&CompletionEvent, Counter, Cycles, -1); }, TStatId{}, nullptr, ENamedThreads::GameThread_Local ); } )
93     Записывает в QueueTime значение FPlatformTime::Seconds()
94     Вызывает FTaskGraphInterface::Get().ProcessThreadUntilIdle(ENamedThreads::GameThread_Local)
95     Записывает в EndTime значение FPlatformTime::Seconds()
100 Записывает в StartTime значение FPlatformTime::Seconds()
101 Объявляет — FGraphEventArray Tasks;
102 Вызывает Tasks.Reserve(1000)
103 Цикл — for (int32 Index = 0; Index < 1000; Index++)
105   Вызывает Tasks.Add(FFunctionGraphTask::CreateAndDispatchWhenReady([] {}, TStatId{}, nullptr, ENamedThreads::GameThread_Local))
107 Записывает в QueueTime значение FPlatformTime::Seconds()
108 Вызывает FTaskGraphInterface::Get().WaitUntilTasksComplete(MoveTemp(Tasks), ENamedThreads::GameThread_Local)
109 Записывает в EndTime значение FPlatformTime::Seconds()
111 Вызывает PrintResult(StartTime, QueueTime, EndTime, Counter, Cycles, TEXT("1000 tasks, ordinary local GT start"))
113 Записывает в StartTime значение FPlatformTime::Seconds()
114 Объявляет — FGraphEventArray Tasks;
115 Вызывает Tasks.Reserve(1000)
116 Цикл — for (int32 Index = 0; Index < 1000; Index++)
118   Вызывает Tasks.Add(FFunctionGraphTask::CreateAndDispatchWhenReady( [&Counter, &Cycles](ENamedThreads::Type CurrentThread, const FGraphEventRef& CompletionEvent) { DoWork(&CompletionEvent, Counter, Cycles, 100); }, TStatId{}, nullptr, ENamedThreads::GameThread_Local ))
126 Записывает в QueueTime значение FPlatformTime::Seconds()
127 Вызывает FTaskGraphInterface::Get().WaitUntilTasksComplete(MoveTemp(Tasks), ENamedThreads::GameThread_Local)
128 Записывает в EndTime значение FPlatformTime::Seconds()
130 Вызывает PrintResult(StartTime, QueueTime, EndTime, Counter, Cycles, TEXT("1000 tasks, ordinary local GT start, with work"))
132 Записывает в StartTime значение FPlatformTime::Seconds()
133 Объявляет — FGraphEventArray Tasks;
134 Вызывает Tasks.AddZeroed(1000)
136 Вызывает ParallelFor(1000, [&Tasks](int32 Index) { Tasks[Index] = FFunctionGraphTask::CreateAndDispatchWhenReady([] {}); } )
142 Записывает в QueueTime значение FPlatformTime::Seconds()
143 Вызывает FTaskGraphInterface::Get().WaitUntilTasksComplete(MoveTemp(Tasks), ENamedThreads::GameThread)
144 Записывает в EndTime значение FPlatformTime::Seconds()
146 Вызывает PrintResult(StartTime, QueueTime, EndTime, Counter, Cycles, TEXT("1000 tasks, ParallelFor start"))
148 Записывает в StartTime значение FPlatformTime::Seconds()
149 Объявляет — FGraphEventArray Tasks;
150 Вызывает Tasks.AddZeroed(10)
152 Вызывает ParallelFor(10, [&Tasks](int32 Index) { FGraphEventArray InnerTasks; InnerTasks.AddZeroed(100); for (int32 InnerIndex = 0; InnerIndex < 100; InnerIndex++) { InnerTasks[InnerIndex] = FFunctionGraphTask::CreateAndDispatchWhenReady([] {}); } // join the above tasks Tasks[Index] = FFunctionGraphTask::CreateAndDispatchWhenReady([] {}, TStatId{}, &InnerTasks, ENamedThreads::AnyThread); } )
165 Записывает в QueueTime значение FPlatformTime::Seconds()
166 Вызывает FTaskGraphInterface::Get().WaitUntilTasksComplete(MoveTemp(Tasks), ENamedThreads::GameThread)
167 Записывает в EndTime значение FPlatformTime::Seconds()
168 Вызывает PrintResult(StartTime, QueueTime, EndTime, Counter, Cycles, TEXT("1000 tasks, ParallelFor start, batched completion 10x100"))
172 Записывает в StartTime значение FPlatformTime::Seconds()
173 Объявляет — FGraphEventArray Tasks;
174 Вызывает Tasks.AddZeroed(100)
176 Вызывает ParallelFor(100, [&Tasks](int32 Index) { FGraphEventArray InnerTasks; InnerTasks.AddZeroed(10); for (int32 InnerIndex = 0; InnerIndex < 10; InnerIndex++) { InnerTasks[InnerIndex] = FFunctionGraphTask::CreateAndDispatchWhenReady([] {}); } // join the above tasks Tasks[Index] = FFunctionGraphTask::CreateAndDispatchWhenReady([] {}, TStatId{}, &InnerTasks, ENamedThreads::AnyThread); } )
189 Записывает в QueueTime значение FPlatformTime::Seconds()
190 Вызывает FTaskGraphInterface::Get().WaitUntilTasksComplete(MoveTemp(Tasks), ENamedThreads::GameThread)
191 Записывает в EndTime значение FPlatformTime::Seconds()
193 Вызывает PrintResult(StartTime, QueueTime, EndTime, Counter, Cycles, TEXT("1000 tasks, ParallelFor start, batched completion 100x10"))
196 Записывает в StartTime значение FPlatformTime::Seconds()
198 Вызывает ParallelFor(1000, [&Counter, &Cycles](int32 Index) { FFunctionGraphTask::CreateAndDispatchWhenReady([&Counter, &Cycles](ENamedThreads::Type CurrentThread, const FGraphEventRef& CompletionEvent) { DoWork(&CompletionEvent, Counter, Cycles, 0); }); } )
204 Записывает в QueueTime значение FPlatformTime::Seconds()
205 Цикл с условием — while (Counter.GetValue() < 1000)
207   Вызывает FPlatformMisc::MemoryBarrier()
209 Записывает в EndTime значение FPlatformTime::Seconds()
211 Вызывает PrintResult(StartTime, QueueTime, EndTime, Counter, Cycles, TEXT("1000 tasks, ParallelFor, counter tracking"))
214 Записывает в StartTime значение FPlatformTime::Seconds()
216 Объявляет — static std::atomic<bool> Output[1000];
217 Вызывает FPlatformMemory::Memzero(Output, 1000)
219 Вызывает ParallelFor(1000, [](int32 Index) { std::atomic<bool>& Out = Output[Index]; FFunctionGraphTask::CreateAndDispatchWhenReady([&Out] { Out = true; }); } )
226 Записывает в QueueTime значение FPlatformTime::Seconds()
227 Цикл — for (int32 Index = 0; Index < 1000; Index++)
229   Цикл с условием — while (!Output[Index])
231     Вызывает FPlatformProcess::Yield()
234 Записывает в EndTime значение FPlatformTime::Seconds()
236 Вызывает PrintResult(StartTime, QueueTime, EndTime, Counter, Cycles, TEXT("1000 tasks, ParallelFor, bool* tracking"))
239 Записывает в StartTime значение FPlatformTime::Seconds()
241 Вызывает ParallelFor(1000, [&Counter, &Cycles](int32 Index) { FFunctionGraphTask::CreateAndDispatchWhenReady([&Counter, &Cycles](ENamedThreads::Type CurrentThread, const FGraphEventRef& CompletionEvent) { DoWork(&CompletionEvent, Counter, Cycles, 1000); }); } )
247 Записывает в QueueTime значение FPlatformTime::Seconds()
248 Цикл с условием — while (Counter.GetValue() < 1000)
250   Вызывает FPlatformProcess::Yield()
252 Записывает в EndTime значение FPlatformTime::Seconds()
254 Вызывает PrintResult(StartTime, QueueTime, EndTime, Counter, Cycles, TEXT("1000 tasks, ParallelFor, counter tracking, with work"))
256 Записывает в StartTime значение FPlatformTime::Seconds()
257 Цикл — for (int32 Index = 0; Index < 1000; Index++)
259   Вызывает FFunctionGraphTask::CreateAndDispatchWhenReady([&Counter, &Cycles](ENamedThreads::Type CurrentThread, const FGraphEventRef& CompletionEvent) { DoWork(&CompletionEvent, Counter, Cycles, 1000); })
261 Записывает в QueueTime значение FPlatformTime::Seconds()
262 Цикл с условием — while (Counter.GetValue() < 1000)
264   Вызывает FPlatformProcess::Yield()
266 Записывает в EndTime значение FPlatformTime::Seconds()
268 Вызывает PrintResult(StartTime, QueueTime, EndTime, Counter, Cycles, TEXT("1000 tasks, GT submit, counter tracking, with work"))
270 Записывает в StartTime значение FPlatformTime::Seconds()
272 Вызывает ParallelFor(1000, [&Counter, &Cycles](int32 Index) { FFunctionGraphTask::CreateAndDispatchWhenReady( [&Counter, &Cycles](ENamedThreads::Type CurrentThread, const FGraphEventRef& CompletionEvent) { DoWork(&CompletionEvent, Counter, Cycles, -1); }, TStatId{}, nullptr, ENamedThreads::GameThread_Local ); } )
284 Записывает в QueueTime значение FPlatformTime::Seconds()
285 Вызывает FTaskGraphInterface::Get().ProcessThreadUntilIdle(ENamedThreads::GameThread_Local)
286 Записывает в EndTime значение FPlatformTime::Seconds()
288 Вызывает PrintResult(StartTime, QueueTime, EndTime, Counter, Cycles, TEXT("1000 local GT tasks, ParallelFor, no tracking (none needed)"))
291 Записывает в StartTime значение FPlatformTime::Seconds()
292 Записывает в QueueTime значение StartTime
293 Вызывает ParallelFor(1000, [&Counter, &Cycles](int32 Index) { DoWork(&Counter, Counter, Cycles, -1); } )
299 Записывает в EndTime значение FPlatformTime::Seconds()
301 Вызывает PrintResult(StartTime, QueueTime, EndTime, Counter, Cycles, TEXT("1000 element do-nothing ParallelFor"))
303 Записывает в StartTime значение FPlatformTime::Seconds()
304 Записывает в QueueTime значение StartTime
305 Вызывает ParallelFor(1000, [&Counter, &Cycles](int32 Index) { DoWork(&Counter, Counter, Cycles, 1000); } )
311 Записывает в EndTime значение FPlatformTime::Seconds()
313 Вызывает PrintResult(StartTime, QueueTime, EndTime, Counter, Cycles, TEXT("1000 element ParallelFor, with work"))
316 Записывает в StartTime значение FPlatformTime::Seconds()
317 Записывает в QueueTime значение StartTime
318 Вызывает ParallelFor(1000, [&Counter, &Cycles](int32 Index) { DoWork(&Counter, Counter, Cycles, 1000); }, true )
325 Записывает в EndTime значение FPlatformTime::Seconds()
327 Вызывает PrintResult(StartTime, QueueTime, EndTime, Counter, Cycles, TEXT("1000 element ParallelFor, single threaded, with work"))
```

<a id="sym-1234179"></a>

## OldTaskGraphTests::TaskGraphBenchmark::__anone44c1ab50102

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 83 · function

```
OldTaskGraphTests::TaskGraphBenchmark::__anone44c1ab50102(int32 Index)
```

Лямбда AST · строки 83–91

```
82 Захват лямбды — [&Counter, &Cycles]
84 Вызывает FFunctionGraphTask::CreateAndDispatchWhenReady( [&Counter, &Cycles](ENamedThreads::Type CurrentThread, const FGraphEventRef& CompletionEvent) { DoWork(&CompletionEvent, Counter, Cycles, -1); }, TStatId{}, nullptr, ENamedThreads::GameThread_Local )
```

<a id="sym-1234180"></a>

## OldTaskGraphTests::TaskGraphBenchmark::__anone44c1ab50102::__anone44c1ab50202

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 86 · function

```
OldTaskGraphTests::TaskGraphBenchmark::__anone44c1ab50102::__anone44c1ab50202(ENamedThreads::Type CurrentThread, const FGraphEventRef& CompletionEvent)
```

Лямбда AST · строки 86–88

```
85 Захват лямбды — [&Counter, &Cycles]
87 Вызывает DoWork(&CompletionEvent, Counter, Cycles, -1)
```

<a id="sym-1234181"></a>

## OldTaskGraphTests::TaskGraphBenchmark::__anone44c1ab50102::__anone44c1ab50302

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 89 · function

```
OldTaskGraphTests::TaskGraphBenchmark::__anone44c1ab50102::__anone44c1ab50302(ENamedThreads::Type CurrentThread, const FGraphEventRef& CompletionEvent)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1234181)

<a id="sym-1234182"></a>

## OldTaskGraphTests::TaskGraphBenchmark::__anone44c1ab50402

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 105 · function

```
OldTaskGraphTests::TaskGraphBenchmark::__anone44c1ab50402
```

Лямбда AST · строки 105–105

```
105 Захват лямбды — []
105 Пустое тело функции.
```

<a id="sym-1234183"></a>

## OldTaskGraphTests::TaskGraphBenchmark::__anone44c1ab50502

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 120 · function

```
OldTaskGraphTests::TaskGraphBenchmark::__anone44c1ab50502(ENamedThreads::Type CurrentThread, const FGraphEventRef& CompletionEvent)
```

Лямбда AST · строки 120–122

```
119 Захват лямбды — [&Counter, &Cycles]
121 Вызывает DoWork(&CompletionEvent, Counter, Cycles, 100)
```

<a id="sym-1234184"></a>

## OldTaskGraphTests::TaskGraphBenchmark::__anone44c1ab50602

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 123 · function

```
OldTaskGraphTests::TaskGraphBenchmark::__anone44c1ab50602(ENamedThreads::Type CurrentThread, const FGraphEventRef& CompletionEvent)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1234184)

<a id="sym-1234185"></a>

## OldTaskGraphTests::TaskGraphBenchmark::__anone44c1ab50702

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 138 · function

```
OldTaskGraphTests::TaskGraphBenchmark::__anone44c1ab50702(int32 Index)
```

Лямбда AST · строки 138–140

```
137 Захват лямбды — [&Tasks]
139 Записывает в Tasks[Index] значение FFunctionGraphTask::CreateAndDispatchWhenReady([] {})
```

<a id="sym-1234186"></a>

## OldTaskGraphTests::TaskGraphBenchmark::__anone44c1ab50702::__anone44c1ab50802

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 139 · function

```
OldTaskGraphTests::TaskGraphBenchmark::__anone44c1ab50702::__anone44c1ab50802
```

Лямбда AST · строки 139–139

```
139 Захват лямбды — []
139 Пустое тело функции.
```

<a id="sym-1234187"></a>

## OldTaskGraphTests::TaskGraphBenchmark::__anone44c1ab50902

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 154 · function

```
OldTaskGraphTests::TaskGraphBenchmark::__anone44c1ab50902(int32 Index)
```

Лямбда AST · строки 154–163

```
153 Захват лямбды — [&Tasks]
155 Объявляет — FGraphEventArray InnerTasks;
156 Вызывает InnerTasks.AddZeroed(100)
157 Цикл — for (int32 InnerIndex = 0; InnerIndex < 100; InnerIndex++)
159   Записывает в InnerTasks[InnerIndex] значение FFunctionGraphTask::CreateAndDispatchWhenReady([] {})
162 Записывает в Tasks[Index] значение FFunctionGraphTask::CreateAndDispatchWhenReady([] {}, TStatId{}, &InnerTasks, ENamedThreads::AnyThread)
```

<a id="sym-1234188"></a>

## OldTaskGraphTests::TaskGraphBenchmark::__anone44c1ab50902::__anone44c1ab50a02

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 159 · function

```
OldTaskGraphTests::TaskGraphBenchmark::__anone44c1ab50902::__anone44c1ab50a02
```

Лямбда AST · строки 159–159

```
159 Захват лямбды — []
159 Пустое тело функции.
```

<a id="sym-1234189"></a>

## OldTaskGraphTests::TaskGraphBenchmark::__anone44c1ab50902::__anone44c1ab50b02

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 162 · function

```
OldTaskGraphTests::TaskGraphBenchmark::__anone44c1ab50902::__anone44c1ab50b02
```

Лямбда AST · строки 162–162

```
162 Захват лямбды — []
162 Пустое тело функции.
```

<a id="sym-1234190"></a>

## OldTaskGraphTests::TaskGraphBenchmark::__anone44c1ab50c02

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 178 · function

```
OldTaskGraphTests::TaskGraphBenchmark::__anone44c1ab50c02(int32 Index)
```

Лямбда AST · строки 178–187

```
177 Захват лямбды — [&Tasks]
179 Объявляет — FGraphEventArray InnerTasks;
180 Вызывает InnerTasks.AddZeroed(10)
181 Цикл — for (int32 InnerIndex = 0; InnerIndex < 10; InnerIndex++)
183   Записывает в InnerTasks[InnerIndex] значение FFunctionGraphTask::CreateAndDispatchWhenReady([] {})
186 Записывает в Tasks[Index] значение FFunctionGraphTask::CreateAndDispatchWhenReady([] {}, TStatId{}, &InnerTasks, ENamedThreads::AnyThread)
```

<a id="sym-1234191"></a>

## OldTaskGraphTests::TaskGraphBenchmark::__anone44c1ab50c02::__anone44c1ab50d02

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 183 · function

```
OldTaskGraphTests::TaskGraphBenchmark::__anone44c1ab50c02::__anone44c1ab50d02
```

Лямбда AST · строки 183–183

```
183 Захват лямбды — []
183 Пустое тело функции.
```

<a id="sym-1234192"></a>

## OldTaskGraphTests::TaskGraphBenchmark::__anone44c1ab50c02::__anone44c1ab50e02

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 186 · function

```
OldTaskGraphTests::TaskGraphBenchmark::__anone44c1ab50c02::__anone44c1ab50e02
```

Лямбда AST · строки 186–186

```
186 Захват лямбды — []
186 Пустое тело функции.
```

<a id="sym-1234193"></a>

## OldTaskGraphTests::TaskGraphBenchmark::__anone44c1ab50f02

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 200 · function

```
OldTaskGraphTests::TaskGraphBenchmark::__anone44c1ab50f02(int32 Index)
```

Лямбда AST · строки 200–202

```
199 Захват лямбды — [&Counter, &Cycles]
201 Вызывает FFunctionGraphTask::CreateAndDispatchWhenReady([&Counter, &Cycles](ENamedThreads::Type CurrentThread, const FGraphEventRef& CompletionEvent) { DoWork(&CompletionEvent, Counter, Cycles, 0); })
```

<a id="sym-1234194"></a>

## OldTaskGraphTests::TaskGraphBenchmark::__anone44c1ab50f02::__anone44c1ab51002

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 201 · function

```
OldTaskGraphTests::TaskGraphBenchmark::__anone44c1ab50f02::__anone44c1ab51002(ENamedThreads::Type CurrentThread, const FGraphEventRef& CompletionEvent)
```

Лямбда AST · строки 201–201

```
201 Захват лямбды — [&Counter, &Cycles]
201 Вызывает DoWork(&CompletionEvent, Counter, Cycles, 0)
```

<a id="sym-1234195"></a>

## OldTaskGraphTests::TaskGraphBenchmark::__anone44c1ab51102

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 221 · function

```
OldTaskGraphTests::TaskGraphBenchmark::__anone44c1ab51102(int32 Index)
```

Лямбда AST · строки 221–224

```
220 Захват лямбды — []
222 Объявляет — std::atomic<bool>& Out = Output[Index];
223 Вызывает FFunctionGraphTask::CreateAndDispatchWhenReady([&Out] { Out = true; })
```

<a id="sym-1234196"></a>

## OldTaskGraphTests::TaskGraphBenchmark::__anone44c1ab51102::__anone44c1ab51202

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 223 · function

```
OldTaskGraphTests::TaskGraphBenchmark::__anone44c1ab51102::__anone44c1ab51202
```

Лямбда AST · строки 223–223

```
223 Захват лямбды — [&Out]
223 Записывает в Out значение true
```

<a id="sym-1234197"></a>

## OldTaskGraphTests::TaskGraphBenchmark::__anone44c1ab51302

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 243 · function

```
OldTaskGraphTests::TaskGraphBenchmark::__anone44c1ab51302(int32 Index)
```

Лямбда AST · строки 243–245

```
242 Захват лямбды — [&Counter, &Cycles]
244 Вызывает FFunctionGraphTask::CreateAndDispatchWhenReady([&Counter, &Cycles](ENamedThreads::Type CurrentThread, const FGraphEventRef& CompletionEvent) { DoWork(&CompletionEvent, Counter, Cycles, 1000); })
```

<a id="sym-1234198"></a>

## OldTaskGraphTests::TaskGraphBenchmark::__anone44c1ab51302::__anone44c1ab51402

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 244 · function

```
OldTaskGraphTests::TaskGraphBenchmark::__anone44c1ab51302::__anone44c1ab51402(ENamedThreads::Type CurrentThread, const FGraphEventRef& CompletionEvent)
```

Лямбда AST · строки 244–244

```
244 Захват лямбды — [&Counter, &Cycles]
244 Вызывает DoWork(&CompletionEvent, Counter, Cycles, 1000)
```

<a id="sym-1234199"></a>

## OldTaskGraphTests::TaskGraphBenchmark::__anone44c1ab51502

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 259 · function

```
OldTaskGraphTests::TaskGraphBenchmark::__anone44c1ab51502(ENamedThreads::Type CurrentThread, const FGraphEventRef& CompletionEvent)
```

Лямбда AST · строки 259–259

```
259 Захват лямбды — [&Counter, &Cycles]
259 Вызывает DoWork(&CompletionEvent, Counter, Cycles, 1000)
```

<a id="sym-1234200"></a>

## OldTaskGraphTests::TaskGraphBenchmark::__anone44c1ab51602

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 274 · function

```
OldTaskGraphTests::TaskGraphBenchmark::__anone44c1ab51602(int32 Index)
```

Лямбда AST · строки 274–282

```
273 Захват лямбды — [&Counter, &Cycles]
275 Вызывает FFunctionGraphTask::CreateAndDispatchWhenReady( [&Counter, &Cycles](ENamedThreads::Type CurrentThread, const FGraphEventRef& CompletionEvent) { DoWork(&CompletionEvent, Counter, Cycles, -1); }, TStatId{}, nullptr, ENamedThreads::GameThread_Local )
```

<a id="sym-1234201"></a>

## OldTaskGraphTests::TaskGraphBenchmark::__anone44c1ab51602::__anone44c1ab51702

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 277 · function

```
OldTaskGraphTests::TaskGraphBenchmark::__anone44c1ab51602::__anone44c1ab51702(ENamedThreads::Type CurrentThread, const FGraphEventRef& CompletionEvent)
```

Лямбда AST · строки 277–279

```
276 Захват лямбды — [&Counter, &Cycles]
278 Вызывает DoWork(&CompletionEvent, Counter, Cycles, -1)
```

<a id="sym-1234202"></a>

## OldTaskGraphTests::TaskGraphBenchmark::__anone44c1ab51602::__anone44c1ab51802

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 280 · function

```
OldTaskGraphTests::TaskGraphBenchmark::__anone44c1ab51602::__anone44c1ab51802(ENamedThreads::Type CurrentThread, const FGraphEventRef& CompletionEvent)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1234202)

<a id="sym-1234203"></a>

## OldTaskGraphTests::TaskGraphBenchmark::__anone44c1ab51902

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 295 · function

```
OldTaskGraphTests::TaskGraphBenchmark::__anone44c1ab51902(int32 Index)
```

Лямбда AST · строки 295–297

```
294 Захват лямбды — [&Counter, &Cycles]
296 Вызывает DoWork(&Counter, Counter, Cycles, -1)
```

<a id="sym-1234204"></a>

## OldTaskGraphTests::TaskGraphBenchmark::__anone44c1ab51a02

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 307 · function

```
OldTaskGraphTests::TaskGraphBenchmark::__anone44c1ab51a02(int32 Index)
```

Лямбда AST · строки 307–309

```
306 Захват лямбды — [&Counter, &Cycles]
308 Вызывает DoWork(&Counter, Counter, Cycles, 1000)
```

<a id="sym-1234205"></a>

## OldTaskGraphTests::TaskGraphBenchmark::__anone44c1ab51b02

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 320 · function

```
OldTaskGraphTests::TaskGraphBenchmark::__anone44c1ab51b02(int32 Index)
```

Лямбда AST · строки 320–322

```
319 Захват лямбды — [&Counter, &Cycles]
321 Вызывает DoWork(&Counter, Counter, Cycles, 1000)
```

<a id="sym-1234206"></a>

## OldTaskGraphTests::FTestStruct::FTestStruct

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 340 · function

```
OldTaskGraphTests::FTestStruct::FTestStruct(int32 InIndex)
```

AST · строки 340–344

```
341 Инициализирует — : Index(InIndex) , Constant(0xfe05abcd)
343 Пустое тело функции.
```

<a id="sym-1234207"></a>

## OldTaskGraphTests::TestLockFree

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 361 · function

```
void OldTaskGraphTests::TestLockFree(int32 OuterIters=3)
```

AST · строки 361–636

```
363 Объявляет — FSlowHeartBeatScope SuspendHeartBeat;
366 Если (!FTaskGraphInterface::IsMultithread())
368   Вызывает UE_LOGF(LogConsoleResponse, Display, "WARNING: TestLockFree disabled for non multi-threading platforms")
369   Завершает вызов без значения
372 Объявляет — const int32 NumWorkers = FTaskGraphInterface::Get().GetNumWorkerThreads();
374 Объявляет — const int32 MaxWorkersForTest = 5;
375 Объявляет — const int32 MinWorkersForTest = 2;
376 Если (NumWorkers < MinWorkersForTest)
378   Вызывает UE_LOGF(LogConsoleResponse, Display, "WARNING: TestLockFree disabled for current machine because of not enough worker threads.  Need %d, have %d.", MinWorkersForTest, NumWorkers)
379   Завершает вызов без значения
382 Объявляет — FScopedDurationTimeLogger DurationLogger(TEXT("TestLockFree Runtime"));
383 Объявляет — const uint32 NumWorkersForTest = static_cast<uint32>(FMath::Clamp(NumWorkers, MinWorkersForTest, MaxWorkersForTest));
384 Объявляет — auto RunWorkersSynchronous = [NumWorkersForTest](const TFunction<void(uint32)>& WorkerTask) { FGraphEventArray Tasks; for (uint32 Index = 0; Index < NumWorkersForTest; Index++) { TUniqueFunction<void()> WorkerTaskWithIndex{ [Index, &WorkerTask] { WorkerTask(Index); } }; Tasks.Add(FFunctionGraphTask::CreateAndDispatchWhenReady(MoveTemp(WorkerTaskWithIndex), TStatId{}, nullptr, ENamedThreads::AnyNormalThreadHiPriTask)); } FTaskGraphInterface::Get().WaitUntilTasksComplete(MoveTemp(Tasks)); };
395 Цикл — for (int32 Iter = 0; Iter < OuterIters; Iter++)
398   Вызывает UE_LOGF(LogTemp, Display, "******************************* Iter FIFO %d", Iter)
399   Объявляет — FTestRigFIFO Rig;
400   Цикл — for (int32 Index = 0; Index < 1000; Index++)
402     Вызывает Rig.Test1.Push(new FTestStruct(Index))
404   Объявляет — TFunction<void(uint32)> Broadcast = [&Rig](uint32 WorkerIndex) { FRandomStream Stream(((int32)WorkerIndex) * 7 + 13); for (int32 Index = 0; Index < 1000000; Index++) { if (Index % 200000 == 1) { //UE_LOGF(LogTemp, Log, "%8d iters thread=%d", Index, int32(WorkerIndex)); } if (Stream.FRand() < .03f) { TArray<FTestStruct*> Items; { float r = Stream.FRand(); if (r < .33f) { Rig.Test1.PopAll(Items); } else if (r < .66f) { Rig.Test2.PopAll(Items); } else { Rig.Test3.PopAll(Items); } } for (FTestStruct* Item : Items) { float r = Stream.FRand(); if (r < .33f) { Rig.Test1.Push(Item); } else if (r < .66f) { Rig.Test2.Push(Item); } else { Rig.Test3.Push(Item); } } } else { FTestStruct* Item; { float r = Stream.FRand(); if (r < .33f) { Item = Rig.Test1.Pop(); } else if (r < .66f) { Item = Rig.Test2.Pop(); } else { Item = Rig.Test3.Pop(); } } if (Item) { float r = Stream.FRand(); if (r < .33f) { Rig.Test1.Push(Item); } else if (r < .66f) { Rig.Test2.Push(Item); } else { Rig.Test3.Push(Item); } } } } };
486   Вызывает RunWorkersSynchronous(Broadcast)
488   Объявляет — TArray<FTestStruct*> Items;
489   Вызывает Rig.Test1.PopAll(Items)
490   Вызывает Rig.Test2.PopAll(Items)
491   Вызывает Rig.Test3.PopAll(Items)
493   Вызывает checkf(Items.Num() == 1000, TEXT("Items %d"), Items.Num())
495   Цикл — for (int32 LookFor = 0; LookFor < 1000; LookFor++)
497     Объявляет — bool bFound = false;
498     Цикл — for (int32 Index = 0; Index < 1000; Index++)
500       Если (Items[Index]->Index == LookFor && Items[Index]->Constant == 0xfe05abcd)
502         Вызывает check(!bFound)
503         Записывает в bFound значение true
506     Вызывает check(bFound)
508   Перебор — for (FTestStruct* Item : Items)
510     Операция — delete Item
513   Вызывает UE_LOGF(LogTemp, Display, "******************************* Pass FTestRigFIFO")
517   Вызывает UE_LOGF(LogTemp, Display, "******************************* Iter LIFO %d", Iter)
518   Объявляет — FTestRigLIFO Rig;
519   Цикл — for (int32 Index = 0; Index < 1000; Index++)
521     Вызывает Rig.Test1.Push(new FTestStruct(Index))
523   Объявляет — TFunction<void(uint32)> Broadcast = [&Rig](uint32 WorkerIndex) { FRandomStream Stream(((int32)WorkerIndex) * 7 + 13); for (int32 Index = 0; Index < 1000000; Index++) { if (Index % 200000 == 1) { //UE_LOGF(LogTemp, Log, "%8d iters thread=%d", Index, int32(WorkerIndex)); } if (Stream.FRand() < .03f) { TArray<FTestStruct*> Items; { float r = Stream.FRand(); if (r < .33f) { Rig.Test1.PopAll(Items); } else if (r < .66f) { Rig.Test2.PopAll(Items); } else { Rig.Test3.PopAll(Items); } } for (FTestStruct* Item : Items) { float r = Stream.FRand(); if (r < .33f) { Rig.Test1.Push(Item); } else if (r < .66f) { Rig.Test2.Push(Item); } else { Rig.Test3.Push(Item); } } } else { FTestStruct* Item; { float r = Stream.FRand(); if (r < .33f) { Item = Rig.Test1.Pop(); } else if (r < .66f) { Item = Rig.Test2.Pop(); } else { Item = Rig.Test3.Pop(); } } if (Item) { float r = Stream.FRand(); if (r < .33f) { Rig.Test1.Push(Item); } else if (r < .66f) { Rig.Test2.Push(Item); } else { Rig.Test3.Push(Item); } } } } };
605   Вызывает RunWorkersSynchronous(Broadcast)
607   Объявляет — TArray<FTestStruct*> Items;
608   Вызывает Rig.Test1.PopAll(Items)
609   Вызывает Rig.Test2.PopAll(Items)
610   Вызывает Rig.Test3.PopAll(Items)
612   Вызывает checkf(Items.Num() == 1000, TEXT("Items %d"), Items.Num())
614   Цикл — for (int32 LookFor = 0; LookFor < 1000; LookFor++)
616     Объявляет — bool bFound = false;
617     Цикл — for (int32 Index = 0; Index < 1000; Index++)
619       Если (Items[Index]->Index == LookFor && Items[Index]->Constant == 0xfe05abcd)
621         Вызывает check(!bFound)
622         Записывает в bFound значение true
625     Вызывает check(bFound)
627   Перебор — for (FTestStruct* Item : Items)
629     Операция — delete Item
632   Вызывает UE_LOGF(LogTemp, Display, "******************************* Pass FTestRigLIFO")
```

<a id="sym-1234208"></a>

## OldTaskGraphTests::TestLockFree::__anone44c1ab51c02

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 385 · function

```
OldTaskGraphTests::TestLockFree::__anone44c1ab51c02(const TFunction<void(uint32)>& WorkerTask)
```

Лямбда AST · строки 385–393

```
384 Захват лямбды — [NumWorkersForTest]
386 Объявляет — FGraphEventArray Tasks;
387 Цикл — for (uint32 Index = 0; Index < NumWorkersForTest; Index++)
389   Объявляет — TUniqueFunction<void()> WorkerTaskWithIndex{ [Index, &WorkerTask] { WorkerTask(Index); } };
390   Вызывает Tasks.Add(FFunctionGraphTask::CreateAndDispatchWhenReady(MoveTemp(WorkerTaskWithIndex), TStatId{}, nullptr, ENamedThreads::AnyNormalThreadHiPriTask))
392 Вызывает FTaskGraphInterface::Get().WaitUntilTasksComplete(MoveTemp(Tasks))
```

<a id="sym-1234209"></a>

## OldTaskGraphTests::TestLockFree::__anone44c1ab51c02::__anone44c1ab51d02

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 389 · function

```
OldTaskGraphTests::TestLockFree::__anone44c1ab51c02::__anone44c1ab51d02
```

Лямбда AST · строки 389–389

```
389 Захват лямбды — [Index, &WorkerTask]
389 Вызывает WorkerTask(Index)
```

<a id="sym-1234210"></a>

## OldTaskGraphTests::TestLockFree::__anone44c1ab51e02

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 406 · function

```
OldTaskGraphTests::TestLockFree::__anone44c1ab51e02(uint32 WorkerIndex)
```

Лямбда AST · строки 406–485

```
405 Захват лямбды — [&Rig]
407 Объявляет — FRandomStream Stream(((int32)WorkerIndex) * 7 + 13);
408 Цикл — for (int32 Index = 0; Index < 1000000; Index++)
410   Если (Index % 200000 == 1)
414   Если (Stream.FRand() < .03f)
416     Объявляет — TArray<FTestStruct*> Items;
418     Объявляет — float r = Stream.FRand();
419     Если (r < .33f)
421       Вызывает Rig.Test1.PopAll(Items)
423     Иначе
423       Если (r < .66f)
425         Вызывает Rig.Test2.PopAll(Items)
427       Иначе
429         Вызывает Rig.Test3.PopAll(Items)
432     Перебор — for (FTestStruct* Item : Items)
434       Объявляет — float r = Stream.FRand();
435       Если (r < .33f)
437         Вызывает Rig.Test1.Push(Item)
439       Иначе
439         Если (r < .66f)
441           Вызывает Rig.Test2.Push(Item)
443         Иначе
445           Вызывает Rig.Test3.Push(Item)
449   Иначе
451     Объявляет — FTestStruct* Item;
453     Объявляет — float r = Stream.FRand();
454     Если (r < .33f)
456       Записывает в Item значение Rig.Test1.Pop()
458     Иначе
458       Если (r < .66f)
460         Записывает в Item значение Rig.Test2.Pop()
462       Иначе
464         Записывает в Item значение Rig.Test3.Pop()
467     Если (Item)
469       Объявляет — float r = Stream.FRand();
470       Если (r < .33f)
472         Вызывает Rig.Test1.Push(Item)
474       Иначе
474         Если (r < .66f)
476           Вызывает Rig.Test2.Push(Item)
478         Иначе
480           Вызывает Rig.Test3.Push(Item)
```

<a id="sym-1234211"></a>

## OldTaskGraphTests::TestLockFree::__anone44c1ab51f02

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 525 · function

```
OldTaskGraphTests::TestLockFree::__anone44c1ab51f02(uint32 WorkerIndex)
```

Лямбда AST · строки 525–604

```
524 Захват лямбды — [&Rig]
526 Объявляет — FRandomStream Stream(((int32)WorkerIndex) * 7 + 13);
527 Цикл — for (int32 Index = 0; Index < 1000000; Index++)
529   Если (Index % 200000 == 1)
533   Если (Stream.FRand() < .03f)
535     Объявляет — TArray<FTestStruct*> Items;
537     Объявляет — float r = Stream.FRand();
538     Если (r < .33f)
540       Вызывает Rig.Test1.PopAll(Items)
542     Иначе
542       Если (r < .66f)
544         Вызывает Rig.Test2.PopAll(Items)
546       Иначе
548         Вызывает Rig.Test3.PopAll(Items)
551     Перебор — for (FTestStruct* Item : Items)
553       Объявляет — float r = Stream.FRand();
554       Если (r < .33f)
556         Вызывает Rig.Test1.Push(Item)
558       Иначе
558         Если (r < .66f)
560           Вызывает Rig.Test2.Push(Item)
562         Иначе
564           Вызывает Rig.Test3.Push(Item)
568   Иначе
570     Объявляет — FTestStruct* Item;
572     Объявляет — float r = Stream.FRand();
573     Если (r < .33f)
575       Записывает в Item значение Rig.Test1.Pop()
577     Иначе
577       Если (r < .66f)
579         Записывает в Item значение Rig.Test2.Pop()
581       Иначе
583         Записывает в Item значение Rig.Test3.Pop()
586     Если (Item)
588       Объявляет — float r = Stream.FRand();
589       Если (r < .33f)
591         Вызывает Rig.Test1.Push(Item)
593       Иначе
593         Если (r < .66f)
595           Вызывает Rig.Test2.Push(Item)
597         Иначе
599           Вызывает Rig.Test3.Push(Item)
```

<a id="sym-1234212"></a>

## OldTaskGraphTests::TestLockFree

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 638 · function

```
void OldTaskGraphTests::TestLockFree(const TArray<FString> & Args)
```

Передаёт управление TestLockFree с аргументами 10. Сам вызов записан как отдельная инструкция.

AST · строки 638–641

```
640 Вызывает TestLockFree(10)
```

<a id="sym-1234213"></a>

## OldTaskGraphTests::TestLowToHighPri

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 649 · function

```
void OldTaskGraphTests::TestLowToHighPri(const TArray<FString> & Args)
```

AST · строки 649–692

```
651 Вызывает UE_LOGF(LogTemp, Display, "Starting latency test....")
653 Объявляет — auto ForegroundTask = [](uint64 StartCycles) { float Latency = float(double(FPlatformTime::Cycles64() - StartCycles) * FPlatformTime::GetSecondsPerCycle64() * 1000.0 * 1000.0); //UE_LOGF(LogTemp, Display, "Latency %6.2fus", Latency); FPlatformMisc::LowLevelOutputDebugStringf(TEXT("Latency %6.2fus\r\n"), Latency); };
660 Объявляет — auto BackgroundTask = [&ForegroundTask](ENamedThreads::Type CurrentThread, const FGraphEventRef& CompletionEvent) { while (true) { uint32 RunningCrc = 0; for (int32 Index = 0; Index < 1000000; Index++) { RunningCrc = FCrc::MemCrc32(CompletionEvent.GetReference(), sizeof(FGraphEvent), RunningCrc); } uint64 StartTime = FPlatformTime::Cycles64(); FFunctionGraphTask::CreateAndDispatchWhenReady([StartTime, &ForegroundTask] { ForegroundTask(StartTime); }, TStatId{}, nullptr, ENamedThreads::AnyHiPriThreadHiPriTask); } };
674 Ветка препроцессора — #if 0
675   Объявляет — const int NumBackgroundTasks = 32;
676   Объявляет — const int NumNormalTasks = 32;
677   Цикл — for (int32 Index = 0; Index < NumBackgroundTasks; Index++)
679     Вызывает FFunctionGraphTask::CreateAndDispatchWhenReady(BackgroundTask, TStatId{}, nullptr, ENamedThreads::AnyNormalThreadNormalTask)
681   Цикл — for (int32 Index = 0; Index < NumNormalTasks; Index++)
683     Вызывает FFunctionGraphTask::CreateAndDispatchWhenReady(BackgroundTask, TStatId{}, nullptr, ENamedThreads::AnyBackgroundThreadNormalTask)
685   Цикл с условием — while (true)
687     Вызывает FPlatformProcess::Sleep(25.0f)
689   Ветка препроцессора — #else
690     Вызывает FFunctionGraphTask::CreateAndDispatchWhenReady(MoveTemp(BackgroundTask), TStatId{}, nullptr, ENamedThreads::AnyBackgroundThreadNormalTask)
```

<a id="sym-1234214"></a>

## OldTaskGraphTests::TestLowToHighPri::__anone44c1ab52002

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 654 · function

```
OldTaskGraphTests::TestLowToHighPri::__anone44c1ab52002(uint64 StartCycles)
```

Лямбда AST · строки 654–658

```
653 Захват лямбды — []
655 Объявляет — float Latency = float(double(FPlatformTime::Cycles64() - StartCycles) * FPlatformTime::GetSecondsPerCycle64() * 1000.0 * 1000.0);
657 Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("Latency %6.2fus\r\n"), Latency)
```

<a id="sym-1234215"></a>

## OldTaskGraphTests::TestLowToHighPri::__anone44c1ab52102

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 661 · function

```
OldTaskGraphTests::TestLowToHighPri::__anone44c1ab52102(ENamedThreads::Type CurrentThread, const FGraphEventRef& CompletionEvent)
```

Лямбда AST · строки 661–672

```
660 Захват лямбды — [&ForegroundTask]
662 Цикл с условием — while (true)
664   Объявляет — uint32 RunningCrc = 0;
665   Цикл — for (int32 Index = 0; Index < 1000000; Index++)
667     Записывает в RunningCrc значение FCrc::MemCrc32(CompletionEvent.GetReference(), sizeof(FGraphEvent), RunningCrc)
669   Объявляет — uint64 StartTime = FPlatformTime::Cycles64();
670   Вызывает FFunctionGraphTask::CreateAndDispatchWhenReady([StartTime, &ForegroundTask] { ForegroundTask(StartTime); }, TStatId{}, nullptr, ENamedThreads::AnyHiPriThreadHiPriTask)
```

<a id="sym-1234216"></a>

## OldTaskGraphTests::TestLowToHighPri::__anone44c1ab52102::__anone44c1ab52202

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 670 · function

```
OldTaskGraphTests::TestLowToHighPri::__anone44c1ab52102::__anone44c1ab52202
```

Лямбда AST · строки 670–670

```
670 Захват лямбды — [StartTime, &ForegroundTask]
670 Вызывает ForegroundTask(StartTime)
```

<a id="sym-1234217"></a>

## OldTaskGraphTests::TaskGraphBenchmark

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 704 · prototype

```
OldTaskGraphTests::TaskGraphBenchmark(Args)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234218"></a>

## TaskGraphTests::__anone44c1ab52302

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 722 · function

```
TaskGraphTests::__anone44c1ab52302
```

Лямбда AST · строки 722–724

```
721 Захват лямбды — []
722 Пустое тело функции.
```

<a id="sym-1234219"></a>

## TaskGraphTests::__anone44c1ab52402

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 733 · function

```
TaskGraphTests::__anone44c1ab52402()
```

Лямбда AST · строки 733–736

```
732 Захват лямбды — []
735 Вызывает FPlatformProcess::Sleep(0.1f)
```

<a id="sym-1234220"></a>

## TaskGraphTests::__anone44c1ab52502

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 746 · function

```
TaskGraphTests::__anone44c1ab52502
```

Лямбда AST · строки 746–748

```
745 Захват лямбды — [&Event]
747 Вызывает Event->DispatchSubsequents()
```

<a id="sym-1234221"></a>

## TaskGraphTests::__anone44c1ab52602

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 758 · function

```
TaskGraphTests::__anone44c1ab52602
```

Лямбда AST · строки 758–761

```
757 Захват лямбды — [&Event]
759 Вызывает FPlatformProcess::Sleep(0.1f)
760 Вызывает Event->DispatchSubsequents()
```

<a id="sym-1234222"></a>

## TaskGraphTests::__anone44c1ab52702

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 771 · function

```
TaskGraphTests::__anone44c1ab52702(ENamedThreads::Type CurrentThread, const FGraphEventRef& MyCompletionGraphEvent)
```

Лямбда AST · строки 771–773

```
770 Захват лямбды — [&Blocker]
772 Вызывает MyCompletionGraphEvent->DontCompleteUntil(Blocker)
```

<a id="sym-1234223"></a>

## TaskGraphTests::__anone44c1ab52802

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 785 · function

```
TaskGraphTests::__anone44c1ab52802
```

Лямбда AST · строки 785–787

```
784 Захват лямбды — []
785 Пустое тело функции.
```

<a id="sym-1234224"></a>

## TaskGraphTests::__anone44c1ab52902

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 794 · function

```
TaskGraphTests::__anone44c1ab52902(ENamedThreads::Type CurrentThread, const FGraphEventRef& MyCompletionGraphEvent)
```

Лямбда AST · строки 794–797

```
793 Захват лямбды — [&Prereq]
795 Вызывает MyCompletionGraphEvent->DontCompleteUntil(Prereq)
```

<a id="sym-1234225"></a>

## TaskGraphTests::__anone44c1ab52a02

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 812 · function

```
TaskGraphTests::__anone44c1ab52a02
```

Лямбда AST · строки 812–812

```
812 Захват лямбды — [&bExecuted]
812 Записывает в bExecuted значение true
```

<a id="sym-1234226"></a>

## TaskGraphTests::check

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 813 · prototype

```
TaskGraphTests::check(bExecuted)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 958](symbols-1235.md#sym-1234257) · [строка 980](symbols-1235.md#sym-1234260) · [строка 1002](symbols-1235.md#sym-1234264) · [строка 1111](symbols-1235.md#sym-1234281)

<a id="sym-1234227"></a>

## TaskGraphTests::__anone44c1ab52b02

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 818 · function

```
TaskGraphTests::__anone44c1ab52b02
```

Лямбда AST · строки 818–818

```
818 Захват лямбды — [&bExecuted]
818 Записывает в bExecuted значение true
```

<a id="sym-1234228"></a>

## TaskGraphTests::check

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 819 · prototype

```
TaskGraphTests::check(bExecuted)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 958](symbols-1235.md#sym-1234257) · [строка 980](symbols-1235.md#sym-1234260) · [строка 1002](symbols-1235.md#sym-1234264) · [строка 1111](symbols-1235.md#sym-1234281)

<a id="sym-1234229"></a>

## TaskGraphTests::__anone44c1ab52c02

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 824 · function

```
TaskGraphTests::__anone44c1ab52c02
```

Лямбда AST · строки 824–824

```
824 Захват лямбды — [&bExecuted]
824 Записывает в bExecuted значение true
```

<a id="sym-1234230"></a>

## TaskGraphTests::check

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 825 · prototype

```
TaskGraphTests::check(bExecuted)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 958](symbols-1235.md#sym-1234257) · [строка 980](symbols-1235.md#sym-1234260) · [строка 1002](symbols-1235.md#sym-1234264) · [строка 1111](symbols-1235.md#sym-1234281)

<a id="sym-1234231"></a>

## TaskGraphTests::__anone44c1ab52d02

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 830 · function

```
TaskGraphTests::__anone44c1ab52d02
```

Лямбда AST · строки 830–830

```
830 Захват лямбды — [&bExecuted]
830 Записывает в bExecuted значение true
```

<a id="sym-1234232"></a>

## TaskGraphTests::check

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 831 · prototype

```
TaskGraphTests::check(bExecuted)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 958](symbols-1235.md#sym-1234257) · [строка 980](symbols-1235.md#sym-1234260) · [строка 1002](symbols-1235.md#sym-1234264) · [строка 1111](symbols-1235.md#sym-1234281)

<a id="sym-1234233"></a>

## TaskGraphTests::__anone44c1ab52e02

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 836 · function

```
TaskGraphTests::__anone44c1ab52e02
```

Лямбда AST · строки 836–836

```
836 Захват лямбды — [&bExecuted]
836 Записывает в bExecuted значение true
```

<a id="sym-1234234"></a>

## TaskGraphTests::check

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 837 · prototype

```
TaskGraphTests::check(bExecuted)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 958](symbols-1235.md#sym-1234257) · [строка 980](symbols-1235.md#sym-1234260) · [строка 1002](symbols-1235.md#sym-1234264) · [строка 1111](symbols-1235.md#sym-1234281)

<a id="sym-1234235"></a>

## TaskGraphTests::__anone44c1ab52f02

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 845 · function

```
TaskGraphTests::__anone44c1ab52f02
```

Лямбда AST · строки 845–845

```
845 Захват лямбды — [&bExecuted]
845 Записывает в bExecuted значение true
```

<a id="sym-1234236"></a>

## TaskGraphTests::check

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 846 · prototype

```
TaskGraphTests::check(bExecuted)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 958](symbols-1235.md#sym-1234257) · [строка 980](symbols-1235.md#sym-1234260) · [строка 1002](symbols-1235.md#sym-1234264) · [строка 1111](symbols-1235.md#sym-1234281)

<a id="sym-1234237"></a>

## TaskGraphTests::__anone44c1ab53002

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 851 · function

```
TaskGraphTests::__anone44c1ab53002
```

Лямбда AST · строки 851–851

```
851 Захват лямбды — [&bExecuted]
851 Записывает в bExecuted значение true
```

<a id="sym-1234238"></a>

## TaskGraphTests::FTaskGraphInterface::Get

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 853 · prototype

```
TaskGraphTests::FTaskGraphInterface::Get()
```

Комментарий исходника

```
GT must be executed explicitly
```

<a id="sym-1234239"></a>

## TaskGraphTests::check

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 854 · prototype

```
TaskGraphTests::check(bExecuted)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 958](symbols-1235.md#sym-1234257) · [строка 980](symbols-1235.md#sym-1234260) · [строка 1002](symbols-1235.md#sym-1234264) · [строка 1111](symbols-1235.md#sym-1234281)

<a id="sym-1234240"></a>

## TaskGraphTests::__anone44c1ab53102

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 862 · function

```
TaskGraphTests::__anone44c1ab53102
```

Лямбда AST · строки 862–862

```
862 Захват лямбды — [&bExecuted]
862 Записывает в bExecuted значение true
```

<a id="sym-1234241"></a>

## TaskGraphTests::__anone44c1ab53202

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 868 · function

```
TaskGraphTests::__anone44c1ab53202
```

Лямбда AST · строки 868–868

```
868 Захват лямбды — [&bExecuted]
868 Записывает в bExecuted значение true
```

<a id="sym-1234242"></a>

## TaskGraphTests::check

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 869 · prototype

```
TaskGraphTests::check(bExecuted)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 958](symbols-1235.md#sym-1234257) · [строка 980](symbols-1235.md#sym-1234260) · [строка 1002](symbols-1235.md#sym-1234264) · [строка 1111](symbols-1235.md#sym-1234281)

<a id="sym-1234243"></a>

## TaskGraphTests::__anone44c1ab53302

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 879 · function

```
TaskGraphTests::__anone44c1ab53302
```

Лямбда AST · строки 879–881

```
878 Захват лямбды — [&bExecuted]
880 Вызывает FFunctionGraphTask::CreateAndDispatchWhenReady([&bExecuted] { bExecuted = true; }, TStatId{}, nullptr, ENamedThreads::ActualRenderingThread_Local)->Wait(ENamedThreads::ActualRenderingThread_Local)
```

<a id="sym-1234244"></a>

## TaskGraphTests::__anone44c1ab53302::__anone44c1ab53402

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 880 · function

```
TaskGraphTests::__anone44c1ab53302::__anone44c1ab53402
```

Лямбда AST · строки 880–880

```
880 Захват лямбды — [&bExecuted]
880 Записывает в bExecuted значение true
```

<a id="sym-1234245"></a>

## TaskGraphTests::__anone44c1ab53502

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 891 · function

```
TaskGraphTests::__anone44c1ab53502
```

Лямбда AST · строки 891–891

```
891 Захват лямбды — [&bExecuted]
891 Записывает в bExecuted значение true
```

<a id="sym-1234246"></a>

## TaskGraphTests::__anone44c1ab53602

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 893 · function

```
TaskGraphTests::__anone44c1ab53602
```

Лямбда AST · строки 893–893

```
893 Захват лямбды — []
893 Пустое тело функции.
```

<a id="sym-1234247"></a>

## TaskGraphTests::check

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 897 · prototype

```
TaskGraphTests::check(bExecuted)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 958](symbols-1235.md#sym-1234257) · [строка 980](symbols-1235.md#sym-1234260) · [строка 1002](symbols-1235.md#sym-1234264) · [строка 1111](symbols-1235.md#sym-1234281)

<a id="sym-1234248"></a>

## TaskGraphTests::__anone44c1ab53702

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 903 · function

```
TaskGraphTests::__anone44c1ab53702
```

Лямбда AST · строки 903–903

```
903 Захват лямбды — [&bExecuted]
903 Записывает в bExecuted значение true
```

<a id="sym-1234249"></a>

## TaskGraphTests::__anone44c1ab53802

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 905 · function

```
TaskGraphTests::__anone44c1ab53802
```

Лямбда AST · строки 905–905

```
905 Захват лямбды — []
905 Пустое тело функции.
```

<a id="sym-1234250"></a>

## TaskGraphTests::__anone44c1ab53902

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 909 · function

```
TaskGraphTests::__anone44c1ab53902
```

Лямбда AST · строки 909–909

```
909 Захват лямбды — []
909 Пустое тело функции.
```

<a id="sym-1234251"></a>

## TaskGraphTests::check

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 914 · prototype

```
TaskGraphTests::check(bExecuted)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 958](symbols-1235.md#sym-1234257) · [строка 980](symbols-1235.md#sym-1234260) · [строка 1002](symbols-1235.md#sym-1234264) · [строка 1111](symbols-1235.md#sym-1234281)

<a id="sym-1234252"></a>

## TaskGraphTests::__anone44c1ab53a02

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 920 · function

```
TaskGraphTests::__anone44c1ab53a02(int32 i)
```

Лямбда AST · строки 920–920

```
920 Захват лямбды — [&Total]
920 Обновляет Total операцией += с i
```

<a id="sym-1234253"></a>

## TaskGraphTests::FTask::GetStatId

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 927 · function

```
TStatId TaskGraphTests::FTask::GetStatId() const
```

AST · строки 927–930

```
929 Возвращает TStatId{}
```

<a id="sym-1234254"></a>

## TaskGraphTests::FTask::GetDesiredThread

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 932 · function

```
ENamedThreads::Type TaskGraphTests::FTask::GetDesiredThread()
```

AST · строки 932–935

```
934 Возвращает ENamedThreads::AnyThread
```

<a id="sym-1234255"></a>

## TaskGraphTests::FTask::GetSubsequentsMode

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 937 · function

```
ESubsequentsMode::Type TaskGraphTests::FTask::GetSubsequentsMode()
```

AST · строки 937–940

```
939 Возвращает ESubsequentsMode::TrackSubsequents
```

<a id="sym-1234256"></a>

## TaskGraphTests::FTask::DoTask

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 942 · function

```
void TaskGraphTests::FTask::DoTask(ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

AST · строки 942–943

```
943 Пустое тело функции.
```

<a id="sym-1234257"></a>

## TaskGraphTests::__anone44c1ab53b02

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 957 · function

```
TaskGraphTests::__anone44c1ab53b02
```

Лямбда AST · строки 957–959

```
956 Захват лямбды — []
958 Вызывает check(IsInGameThread())
```

<a id="sym-1234258"></a>

## TaskGraphTests::FTaskGraphInterface::Get

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 966 · prototype

```
TaskGraphTests::FTaskGraphInterface::Get()
```

Комментарий исходника

```
Now that the wait above can perform retraction, it will not necessarily pump the game thread queue and will just leave an empty task with a refcount on it
so pump it ourself to verify that once the game thread queue is empty, the refcount should have been cleaned up as well.
```

<a id="sym-1234259"></a>

## TaskGraphTests::__anone44c1ab53c02

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 976 · function

```
TaskGraphTests::__anone44c1ab53c02
```

Лямбда AST · строки 976–976

```
976 Захват лямбды — [&bWorkerDone]
976 Записывает в bWorkerDone значение true
```

<a id="sym-1234260"></a>

## TaskGraphTests::__anone44c1ab53d02

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 979 · function

```
TaskGraphTests::__anone44c1ab53d02
```

Лямбда AST · строки 979–983

```
978 Захват лямбды — [&bHasRun]
980 Вызывает check(bHasRun == false)
981 Записывает в bHasRun значение true
982 Вызывает check(IsInGameThread())
```

<a id="sym-1234261"></a>

## TaskGraphTests::check

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 987 · prototype

```
TaskGraphTests::check(bWorkerDone)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 958](symbols-1235.md#sym-1234257) · [строка 980](symbols-1235.md#sym-1234260) · [строка 1002](symbols-1235.md#sym-1234264) · [строка 1111](symbols-1235.md#sym-1234281)

<a id="sym-1234262"></a>

## TaskGraphTests::check

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 988 · prototype

```
TaskGraphTests::check(bHasRun)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 958](symbols-1235.md#sym-1234257) · [строка 980](symbols-1235.md#sym-1234260) · [строка 1002](symbols-1235.md#sym-1234264) · [строка 1111](symbols-1235.md#sym-1234281)

<a id="sym-1234263"></a>

## TaskGraphTests::FTaskGraphInterface::Get

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 996 · prototype

```
TaskGraphTests::FTaskGraphInterface::Get()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234264"></a>

## TaskGraphTests::__anone44c1ab53e02

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 1002 · function

```
TaskGraphTests::__anone44c1ab53e02
```

Лямбда AST · строки 1002–1002

```
1002 Захват лямбды — []
1002 Вызывает check(IsInGameThread())
```

<a id="sym-1234265"></a>

## TaskGraphTests::__anone44c1ab53f02

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 1003 · function

```
TaskGraphTests::__anone44c1ab53f02
```

Лямбда AST · строки 1003–1003

```
1003 Захват лямбды — []
1003 Пустое тело функции.
```

<a id="sym-1234266"></a>

## TaskGraphTests::TestPerfBasic

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 1010 · function

```
void TaskGraphTests::TestPerfBasic()
```

AST · строки 1010–1021

```
1012 Объявляет — FGraphEventArray Tasks;
1013 Вызывает Tasks.Reserve(NumTasks)
1015 Цикл — for (int32 TaskIndex = 0; TaskIndex < NumTasks; ++TaskIndex)
1017   Вызывает Tasks.Emplace(FFunctionGraphTask::CreateAndDispatchWhenReady([] {}))
1020 Вызывает FTaskGraphInterface::Get().WaitUntilTasksComplete(Tasks)
```

<a id="sym-1234267"></a>

## TaskGraphTests::TestPerfBasic::__anone44c1ab54002

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 1017 · function

```
TaskGraphTests::TestPerfBasic::__anone44c1ab54002
```

Лямбда AST · строки 1017–1017

```
1017 Захват лямбды — []
1017 Пустое тело функции.
```

<a id="sym-1234268"></a>

## TaskGraphTests::TestPerfChaining

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 1024 · function

```
void TaskGraphTests::TestPerfChaining()
```

AST · строки 1024–1040

```
1026 Объявляет — FGraphEventRef Ref;
1027 Цикл — for (int32 TaskIndex = 0; TaskIndex < NumTasks; ++TaskIndex)
1029   Если (Ref.IsValid())
1031     Записывает в Ref значение FFunctionGraphTask::CreateAndDispatchWhenReady([&]() {}, TStatId{}, Ref)
1033   Иначе
1035     Записывает в Ref значение FFunctionGraphTask::CreateAndDispatchWhenReady([&]() {})
1039 Вызывает FTaskGraphInterface::Get().WaitUntilTaskCompletes(Ref)
```

<a id="sym-1234269"></a>

## TaskGraphTests::TestPerfChaining::__anone44c1ab54102

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 1031 · function

```
TaskGraphTests::TestPerfChaining::__anone44c1ab54102()
```

Лямбда AST · строки 1031–1031

```
1031 Захват лямбды — [&]
1031 Пустое тело функции.
```

<a id="sym-1234270"></a>

## TaskGraphTests::TestPerfChaining::__anone44c1ab54202

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 1031 · function

```
TaskGraphTests::TestPerfChaining::__anone44c1ab54202()
```

Лямбда AST · строки 1031–1031

```
1031 Захват лямбды — [&]
1031 Пустое тело функции.
```

<a id="sym-1234271"></a>

## TaskGraphTests::TestPerfChaining::__anone44c1ab54302

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 1035 · function

```
TaskGraphTests::TestPerfChaining::__anone44c1ab54302()
```

Лямбда AST · строки 1035–1035

```
1035 Захват лямбды — [&]
1035 Пустое тело функции.
```

<a id="sym-1234272"></a>

## TaskGraphTests::TestPerfBatch

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 1043 · function

```
void TaskGraphTests::TestPerfBatch()
```

AST · строки 1043–1068

```
1045 Операция — static_assert(NumTasks % BatchSize == 0, "`NumTasks` must be divisible by `BatchSize`");
1046 Объявляет — constexpr int32 NumBatches = NumTasks / BatchSize;
1048 Объявляет — FGraphEventArray Batches;
1049 Вызывает Batches.Reserve(NumBatches)
1050 Объявляет — FGraphEventArray Tasks;
1051 Вызывает Tasks.AddDefaulted(NumTasks)
1053 Цикл — for (int32 BatchIndex = 0; BatchIndex < NumBatches; ++BatchIndex)
1055   Вызывает Batches.Add(FFunctionGraphTask::CreateAndDispatchWhenReady( [&Tasks, BatchIndex] { for (int32 TaskIndex = 0; TaskIndex < BatchSize; ++TaskIndex) { Tasks[BatchIndex * BatchSize + TaskIndex] = FFunctionGraphTask::CreateAndDispatchWhenReady([] {}); } } ))
1066 Вызывает FTaskGraphInterface::Get().WaitUntilTasksComplete(Batches)
1067 Вызывает FTaskGraphInterface::Get().WaitUntilTasksComplete(Tasks)
```

<a id="sym-1234273"></a>

## TaskGraphTests::TestPerfBatch::__anone44c1ab54402

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 1057 · function

```
TaskGraphTests::TestPerfBatch::__anone44c1ab54402
```

Лямбда AST · строки 1057–1062

```
1056 Захват лямбды — [&Tasks, BatchIndex]
1058 Цикл — for (int32 TaskIndex = 0; TaskIndex < BatchSize; ++TaskIndex)
1060   Записывает в Tasks[BatchIndex * BatchSize + TaskIndex] значение FFunctionGraphTask::CreateAndDispatchWhenReady([] {})
```

<a id="sym-1234274"></a>

## TaskGraphTests::TestPerfBatch::__anone44c1ab54402::__anone44c1ab54502

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 1060 · function

```
TaskGraphTests::TestPerfBatch::__anone44c1ab54402::__anone44c1ab54502
```

Лямбда AST · строки 1060–1060

```
1060 Захват лямбды — []
1060 Пустое тело функции.
```

<a id="sym-1234275"></a>

## TaskGraphTests::TestPerfBatchOptimised

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 1071 · function

```
void TaskGraphTests::TestPerfBatchOptimised()
```

AST · строки 1071–1097

```
1073 Операция — static_assert(NumTasks % BatchSize == 0, "`NumTasks` must be divisible by `BatchSize`");
1074 Объявляет — constexpr int32 NumBatches = NumTasks / BatchSize;
1076 Объявляет — FGraphEventRef SpawnSignal = FGraphEvent::CreateGraphEvent();
1077 Объявляет — FGraphEventArray AllDone;
1079 Цикл — for (int32 BatchIndex = 0; BatchIndex < NumBatches; ++BatchIndex)
1081   Вызывает AllDone.Add(FFunctionGraphTask::CreateAndDispatchWhenReady( [](ENamedThreads::Type CurrentThread, const FGraphEventRef& CompletionEvent) { FGraphEventRef RunSignal = FGraphEvent::CreateGraphEvent(); for (int32 TaskIndex = 0; TaskIndex < BatchSize; ++TaskIndex) { CompletionEvent->DontCompleteUntil(FFunctionGraphTask::CreateAndDispatchWhenReady([] {}, TStatId{}, RunSignal, ENamedThreads::AnyThread)); } RunSignal->DispatchSubsequents(); }, TStatId{}, SpawnSignal ))
1095 Вызывает SpawnSignal->DispatchSubsequents()
1096 Вызывает FTaskGraphInterface::Get().WaitUntilTasksComplete(MoveTemp(AllDone))
```

<a id="sym-1234276"></a>

## TaskGraphTests::TestPerfBatchOptimised::__anone44c1ab54602

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 1083 · function

```
TaskGraphTests::TestPerfBatchOptimised::__anone44c1ab54602(ENamedThreads::Type CurrentThread, const FGraphEventRef& CompletionEvent)
```

Лямбда AST · строки 1083–1090

```
1082 Захват лямбды — []
1084 Объявляет — FGraphEventRef RunSignal = FGraphEvent::CreateGraphEvent();
1085 Цикл — for (int32 TaskIndex = 0; TaskIndex < BatchSize; ++TaskIndex)
1087   Вызывает CompletionEvent->DontCompleteUntil(FFunctionGraphTask::CreateAndDispatchWhenReady([] {}, TStatId{}, RunSignal, ENamedThreads::AnyThread))
1089 Вызывает RunSignal->DispatchSubsequents()
```

<a id="sym-1234277"></a>

## TaskGraphTests::TestPerfBatchOptimised::__anone44c1ab54602::__anone44c1ab54702

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 1087 · function

```
TaskGraphTests::TestPerfBatchOptimised::__anone44c1ab54602::__anone44c1ab54702
```

Лямбда AST · строки 1087–1087

```
1087 Захват лямбды — []
1087 Пустое тело функции.
```

<a id="sym-1234278"></a>

## TaskGraphTests::TestPerfBatchOptimised::__anone44c1ab54802

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 1091 · function

```
TaskGraphTests::TestPerfBatchOptimised::__anone44c1ab54802(ENamedThreads::Type CurrentThread, const FGraphEventRef& CompletionEvent)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1234278)

<a id="sym-1234279"></a>

## TaskGraphTests::TestLatency

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 1100 · function

```
void TaskGraphTests::TestLatency()
```

AST · строки 1100–1107

```
1102 Цикл — for (uint32 TaskIndex = 0; TaskIndex != NumTasks; ++TaskIndex)
1104   Объявляет — FGraphEventRef GraphEvent = FFunctionGraphTask::CreateAndDispatchWhenReady([] {});
1105   Вызывает GraphEvent->Wait(ENamedThreads::GameThread)
```

<a id="sym-1234280"></a>

## TaskGraphTests::TestLatency::__anone44c1ab54902

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 1104 · function

```
TaskGraphTests::TestLatency::__anone44c1ab54902
```

Лямбда AST · строки 1104–1104

```
1104 Захват лямбды — []
1104 Пустое тело функции.
```

<a id="sym-1234281"></a>

## TaskGraphTests::Fibonacci

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 1109 · function

```
int64 TaskGraphTests::Fibonacci(int64 N)
```

AST · строки 1109–1129

```
1111 Вызывает check(N > 0)
1112 Если (N <= 2)
1114   Возвращает 1
1116 Иначе
1118   Объявляет — std::atomic<int64> F1{ -1 };
1119   Объявляет — std::atomic<int64> F2{ -1 };
1120   Объявляет — FGraphEventArray GraphEvents;
1121   Вызывает GraphEvents.Add(FFunctionGraphTask::CreateAndDispatchWhenReady([&F1, N] { F1 = Fibonacci(N - 1); }))
1122   Вызывает GraphEvents.Add(FFunctionGraphTask::CreateAndDispatchWhenReady([&F2, N] { F2 = Fibonacci(N - 2); }))
1124   Вызывает FTaskGraphInterface::Get().WaitUntilTasksComplete(MoveTemp(GraphEvents))
1125   Вызывает check(F1 > 0 && F2 > 0)
1127   Возвращает F1 + F2
```

<a id="sym-1234282"></a>

## TaskGraphTests::Fibonacci::__anone44c1ab54a02

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 1121 · function

```
TaskGraphTests::Fibonacci::__anone44c1ab54a02
```

Лямбда AST · строки 1121–1121

```
1121 Захват лямбды — [&F1, N]
1121 Записывает в F1 значение Fibonacci(N - 1)
```

<a id="sym-1234283"></a>

## TaskGraphTests::Fibonacci::__anone44c1ab54b02

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 1122 · function

```
TaskGraphTests::Fibonacci::__anone44c1ab54b02
```

Лямбда AST · строки 1122–1122

```
1122 Захват лямбды — [&F2, N]
1122 Записывает в F2 значение Fibonacci(N - 2)
```

<a id="sym-1234284"></a>

## TaskGraphTests::Fib

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 1131 · function

```
FGraphEventRef TaskGraphTests::Fib(int64 N,int64 * Res)
```

AST · строки 1131–1174

```
1133 Если (N <= 2)
1135   Записывает в *Res значение 1
1136   Объявляет — FGraphEventRef ResEvent = FGraphEvent::CreateGraphEvent();
1137   Вызывает ResEvent->DispatchSubsequents()
1138   Возвращает ResEvent
1140 Иначе
1142   Объявляет — TUniquePtr<int64> F1 = MakeUnique<int64>();
1143   Объявляет — TUniquePtr<int64> F2 = MakeUnique<int64>();
1145   Объявляет — FGraphEventArray SubTasks;
1147   Объявляет — auto FibTask = [](int64 N, int64* Res) { return FFunctionGraphTask::CreateAndDispatchWhenReady ( [N, Res] (ENamedThreads::Type, const FGraphEventRef& CompletionEvent) { FGraphEventRef ResEvent = Fib(N, Res); CompletionEvent->DontCompleteUntil(ResEvent); } ); };
1160   Вызывает SubTasks.Add(FibTask(N - 1, F1.Get()))
1161   Вызывает SubTasks.Add(FibTask(N - 2, F2.Get()))
1163   Объявляет — FGraphEventRef ResEvent = FFunctionGraphTask::CreateAndDispatchWhenReady ( [F1 = MoveTemp(F1), F2 = MoveTemp(F2), Res] { *Res = *F1 + *F2; }, TStatId{}, &SubTasks );
1172   Возвращает ResEvent
```

<a id="sym-1234285"></a>

## TaskGraphTests::Fib::__anone44c1ab54c02

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 1148 · function

```
TaskGraphTests::Fib::__anone44c1ab54c02(int64 N, int64* Res)
```

Лямбда AST · строки 1148–1158

```
1147 Захват лямбды — []
1149 Возвращает FFunctionGraphTask::CreateAndDispatchWhenReady ( [N, Res] (ENamedThreads::Type, const FGraphEventRef& CompletionEvent) { FGraphEventRef ResEvent = Fib(N, Res); CompletionEvent->DontCompleteUntil(ResEvent); } )
```

<a id="sym-1234286"></a>

## TaskGraphTests::Fib::__anone44c1ab54c02::__anone44c1ab54d02

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 1153 · function

```
TaskGraphTests::Fib::__anone44c1ab54c02::__anone44c1ab54d02(ENamedThreads::Type, const FGraphEventRef& CompletionEvent)
```

Лямбда AST · строки 1153–1156

```
1151 Захват лямбды — [N, Res]
1154 Объявляет — FGraphEventRef ResEvent = Fib(N, Res);
1155 Вызывает CompletionEvent->DontCompleteUntil(ResEvent)
```

<a id="sym-1234287"></a>

## TaskGraphTests::Fib::__anone44c1ab54e02

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 1166 · function

```
TaskGraphTests::Fib::__anone44c1ab54e02
```

Лямбда AST · строки 1166–1168

```
1165 Захват лямбды — [F1 = MoveTemp(F1), F2 = MoveTemp(F2), Res]
1167 Записывает в *Res значение *F1 + *F2
```

<a id="sym-1234288"></a>

## TaskGraphTests::Fib

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 1177 · function

```
void TaskGraphTests::Fib()
```

AST · строки 1177–1183

```
1179 Объявляет — TUniquePtr<int64> Res = MakeUnique<int64>();
1180 Объявляет — FGraphEventRef ResEvent = Fib(N, Res.Get());
1181 Вызывает ResEvent->Wait()
1182 Вызывает UE_LOGF(LogTemp, Display, "Fibonacci(%d) = %d", N, *Res)
```

<a id="sym-1234289"></a>

## TaskGraphTests::TestFGraphEventPerf

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 1186 · function

```
void TaskGraphTests::TestFGraphEventPerf()
```

AST · строки 1186–1208

```
1188 Объявляет — FGraphEventRef Prereq = FGraphEvent::CreateGraphEvent();
1189 Объявляет — std::atomic<uint32> CompletedTasks{ 0 };
1191 Объявляет — FGraphEventArray Tasks;
1192 Цикл — for (int i = 0; i != NumTasks; ++i)
1194   Вызывает Tasks.Add(FFunctionGraphTask::CreateAndDispatchWhenReady( [&Prereq, &CompletedTasks](ENamedThreads::Type CurrentThread, const FGraphEventRef& MyCompletionGraphEvent) { MyCompletionGraphEvent->DontCompleteUntil(Prereq); ++CompletedTasks; } ))
1203 Вызывает Prereq->DispatchSubsequents(ENamedThreads::GameThread)
1205 Вызывает FTaskGraphInterface::Get().WaitUntilTasksComplete(Tasks, ENamedThreads::GameThread)
1207 Вызывает check(CompletedTasks == NumTasks)
```

<a id="sym-1234290"></a>

## TaskGraphTests::TestFGraphEventPerf::__anone44c1ab54f02

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 1196 · function

```
TaskGraphTests::TestFGraphEventPerf::__anone44c1ab54f02(ENamedThreads::Type CurrentThread, const FGraphEventRef& MyCompletionGraphEvent)
```

Лямбда AST · строки 1196–1199

```
1195 Захват лямбды — [&Prereq, &CompletedTasks]
1197 Вызывает MyCompletionGraphEvent->DontCompleteUntil(Prereq)
1198 Операция — ++CompletedTasks
```

<a id="sym-1234291"></a>

## TaskGraphTests::TestSpawning

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 1211 · function

```
void TaskGraphTests::TestSpawning()
```

AST · строки 1211–1237

```
1214 Объявляет — FGraphEventArray Tasks;
1215 Вызывает Tasks.Reserve(NumTasks)
1217 Цикл — for (uint32 TaskNo = 0; TaskNo != NumTasks; ++TaskNo)
1219   Вызывает Tasks.Add(FFunctionGraphTask::CreateAndDispatchWhenReady([] {}))
1225 Вызывает FTaskGraphInterface::Get().WaitUntilTasksComplete(MoveTemp(Tasks))
1228 Объявляет — double StartTime = FPlatformTime::Seconds();
1229 Цикл — for (uint32 TaskNo = 0; TaskNo != NumTasks; ++TaskNo)
1231   Вызывает FFunctionGraphTask::CreateAndDispatchWhenReady([] {})
```

<a id="sym-1234292"></a>

## TaskGraphTests::TestSpawning::__anone44c1ab55002

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 1219 · function

```
TaskGraphTests::TestSpawning::__anone44c1ab55002
```

Лямбда AST · строки 1219–1219

```
1219 Захват лямбды — []
1219 Пустое тело функции.
```

<a id="sym-1234293"></a>

## TaskGraphTests::TestSpawning::__anone44c1ab55102

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 1231 · function

```
TaskGraphTests::TestSpawning::__anone44c1ab55102
```

Лямбда AST · строки 1231–1231

```
1231 Захват лямбды — []
1231 Пустое тело функции.
```

<a id="sym-1234294"></a>

## TaskGraphTests::TestBatchSpawning

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 1240 · function

```
void TaskGraphTests::TestBatchSpawning()
```

AST · строки 1240–1256

```
1243 Объявляет — FGraphEventRef Trigger = FGraphEvent::CreateGraphEvent();
1244 Цикл — for (uint32 TaskNo = 0; TaskNo != NumTasks; ++TaskNo)
1246   Вызывает FFunctionGraphTask::CreateAndDispatchWhenReady([] {}, TStatId{}, Trigger)
1250 Вызывает Trigger->DispatchSubsequents()
```

<a id="sym-1234295"></a>

## TaskGraphTests::TestBatchSpawning::__anone44c1ab55202

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 1246 · function

```
TaskGraphTests::TestBatchSpawning::__anone44c1ab55202
```

Лямбда AST · строки 1246–1246

```
1246 Захват лямбды — []
1246 Пустое тело функции.
```

<a id="sym-1234296"></a>

## TaskGraphTests::TestWorkStealing

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 1259 · function

```
void TaskGraphTests::TestWorkStealing()
```

AST · строки 1259–1284

```
1261 Объявляет — FGraphEventArray Batches;
1262 Вызывает Batches.Reserve(NumBatches)
1264 Объявляет — FGraphEventArray Tasks[NumBatches];
1265 Цикл — for (int32 BatchIndex = 0; BatchIndex != NumBatches; ++BatchIndex)
1267   Вызывает Tasks[BatchIndex].Reserve(NumBatches * NumTasksPerBatch)
1268   Вызывает Batches.Add(FFunctionGraphTask::CreateAndDispatchWhenReady( [&Tasks, BatchIndex]() { for (int32 TaskIndex = 0; TaskIndex < NumTasksPerBatch; ++TaskIndex) { Tasks[BatchIndex].Add(FFunctionGraphTask::CreateAndDispatchWhenReady([] {})); } } ))
1279 Вызывает FTaskGraphInterface::Get().WaitUntilTasksComplete(Batches)
1280 Цикл — for (int32 BatchIndex = 0; BatchIndex != NumBatches; ++BatchIndex)
1282   Вызывает FTaskGraphInterface::Get().WaitUntilTasksComplete(Tasks[BatchIndex])
```

<a id="sym-1234297"></a>

## TaskGraphTests::TestWorkStealing::__anone44c1ab55302

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 1270 · function

```
TaskGraphTests::TestWorkStealing::__anone44c1ab55302()
```

Лямбда AST · строки 1270–1275

```
1269 Захват лямбды — [&Tasks, BatchIndex]
1271 Цикл — for (int32 TaskIndex = 0; TaskIndex < NumTasksPerBatch; ++TaskIndex)
1273   Вызывает Tasks[BatchIndex].Add(FFunctionGraphTask::CreateAndDispatchWhenReady([] {}))
```

<a id="sym-1234298"></a>

## TaskGraphTests::TestWorkStealing::__anone44c1ab55302::__anone44c1ab55402

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 1273 · function

```
TaskGraphTests::TestWorkStealing::__anone44c1ab55302::__anone44c1ab55402
```

Лямбда AST · строки 1273–1273

```
1273 Захват лямбды — []
1273 Пустое тело функции.
```

<a id="sym-1234299"></a>

## TaskGraphTests::TRACE_CPUPROFILER_EVENT_SCOPE

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 1288 · prototype

```
TaskGraphTests::TRACE_CPUPROFILER_EVENT_SCOPE(TaskGraphTests_PerfTest)
```

[Одноимённые определения макроса](macros.md#macro-1876)

Употребления имени в той же области · [строка 1409](symbols-1235.md#sym-1234316) · [строка 1410](symbols-1235.md#sym-1234317)

<a id="sym-1234300"></a>

## TaskGraphTests::OversubscriptionStressTest

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 1308 · function

```
void TaskGraphTests::OversubscriptionStressTest()
```

AST · строки 1308–1334

```
1316 Цикл — for (int i = 0; i != Num; ++i)
1318   Объявляет — FSharedEventRef Event;
1319   Вызывает FFunctionGraphTask::CreateAndDispatchWhenReady( [Event] { ParallelFor(200, [](int32) { FPlatformProcess::Sleep(0.01f); // simulate some work and let all workers to pick up ParallelFor tasks FFunctionGraphTask::CreateAndDispatchWhenReady([] {})->Wait(); } ); Event->Trigger(); } )
1332   Вызывает verify(Event->Wait(FTimespan::FromSeconds(5.f)))
```

<a id="sym-1234301"></a>

## TaskGraphTests::OversubscriptionStressTest::__anone44c1ab55502

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 1321 · function

```
TaskGraphTests::OversubscriptionStressTest::__anone44c1ab55502
```

Лямбда AST · строки 1321–1330

```
1320 Захват лямбды — [Event]
1322 Вызывает ParallelFor(200, [](int32) { FPlatformProcess::Sleep(0.01f); // simulate some work and let all workers to pick up ParallelFor tasks FFunctionGraphTask::CreateAndDispatchWhenReady([] {})->Wait(); } )
1329 Вызывает Event->Trigger()
```

<a id="sym-1234302"></a>

## TaskGraphTests::OversubscriptionStressTest::__anone44c1ab55502::__anone44c1ab55602

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 1324 · function

```
TaskGraphTests::OversubscriptionStressTest::__anone44c1ab55502::__anone44c1ab55602(int32)
```

Лямбда AST · строки 1324–1327

```
1323 Захват лямбды — []
1325 Вызывает FPlatformProcess::Sleep(0.01f)
1326 Вызывает FFunctionGraphTask::CreateAndDispatchWhenReady([] {})->Wait()
```

<a id="sym-1234303"></a>

## TaskGraphTests::OversubscriptionStressTest::__anone44c1ab55502::__anone44c1ab55602::__anone44c1ab55702

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 1326 · function

```
TaskGraphTests::OversubscriptionStressTest::__anone44c1ab55502::__anone44c1ab55602::__anone44c1ab55702
```

Лямбда AST · строки 1326–1326

```
1326 Захват лямбды — []
1326 Пустое тело функции.
```

<a id="sym-1234304"></a>

## TaskGraphTests::FDestructionTest::FDestructionTest

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 1345 · function

```
TaskGraphTests::FDestructionTest::FDestructionTest(bool * bDestroyedIn)
```

AST · строки 1345–1347

```
1346 Инициализирует — : bDestroyed(bDestroyedIn)
1347 Пустое тело функции.
```

<a id="sym-1234305"></a>

## TaskGraphTests::FDestructionTest::~FDestructionTest

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 1349 · function

```
TaskGraphTests::FDestructionTest::~FDestructionTest()
```

AST · строки 1349–1352

```
1351 Записывает в *bDestroyed значение true
```

<a id="sym-1234306"></a>

## TaskGraphTests::__anone44c1ab55802

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 1359 · function

```
TaskGraphTests::__anone44c1ab55802
```

Лямбда AST · строки 1359–1359

```
1359 Захват лямбды — [DestructionTest = FDestructionTest{ &bDestroyed }]
1359 Пустое тело функции.
```

<a id="sym-1234307"></a>

## TaskGraphTests::check

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 1361 · prototype

```
TaskGraphTests::check(bDestroyed)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 958](symbols-1235.md#sym-1234257) · [строка 980](symbols-1235.md#sym-1234260) · [строка 1002](symbols-1235.md#sym-1234264) · [строка 1111](symbols-1235.md#sym-1234281)

<a id="sym-1234308"></a>

## TaskGraphTests::__anone44c1ab55902

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 1371 · function

```
TaskGraphTests::__anone44c1ab55902
```

Лямбда AST · строки 1371–1371

```
1371 Захват лямбды — []
1371 Пустое тело функции.
```

<a id="sym-1234309"></a>

## TaskGraphTests::__anone44c1ab55a02

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 1372 · function

```
TaskGraphTests::__anone44c1ab55a02
```

Лямбда AST · строки 1372–1372

```
1372 Захват лямбды — []
1372 Пустое тело функции.
```

<a id="sym-1234310"></a>

## TaskGraphTests::WaitForAnyTaskCompleted

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 1379 · prototype

```
verify (!=INDEX_NONE) TaskGraphTests::WaitForAnyTaskCompleted(Tasks)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234311"></a>

## TaskGraphTests::__anone44c1ab55b02

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 1387 · function

```
TaskGraphTests::__anone44c1ab55b02
```

Лямбда AST · строки 1387–1387

```
1387 Захват лямбды — []
1387 Пустое тело функции.
```

<a id="sym-1234312"></a>

## TaskGraphTests::__anone44c1ab55c02

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 1388 · function

```
TaskGraphTests::__anone44c1ab55c02
```

Лямбда AST · строки 1388–1388

```
1388 Захват лямбды — []
1388 Пустое тело функции.
```

<a id="sym-1234313"></a>

## TaskGraphTests::WaitForAnyTaskCompleted

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 1391 · prototype

```
verify (==0) TaskGraphTests::WaitForAnyTaskCompleted(Tasks)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234314"></a>

## TaskGraphTests::TRACE_CPUPROFILER_EVENT_SCOPE

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 1402 · prototype

```
TaskGraphTests::TRACE_CPUPROFILER_EVENT_SCOPE(FTaskGraphConstrainedRetraction)
```

[Одноимённые определения макроса](macros.md#macro-1876)

Употребления имени в той же области · [строка 1409](symbols-1235.md#sym-1234316) · [строка 1410](symbols-1235.md#sym-1234317)

<a id="sym-1234315"></a>

## TaskGraphTests::LowLevelTasks::FScheduler::Get

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 1405 · prototype

```
TaskGraphTests::LowLevelTasks::FScheduler::Get()
```

Комментарий исходника

```
A lot easier to prove when we have a minimal amount of workers
```

<a id="sym-1234316"></a>

## TaskGraphTests::__anone44c1ab55d02

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 1409 · function

```
TaskGraphTests::__anone44c1ab55d02()
```

Лямбда AST · строки 1409–1409

```
1409 Захват лямбды — []
1409 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Task_Wait)
1409 Вызывает TRACE_CPUPROFILER_EVENT_FLUSH()
1409 Вызывает Task->Wait()
```

<a id="sym-1234317"></a>

## TaskGraphTests::__anone44c1ab55e02

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 1410 · function

```
TaskGraphTests::__anone44c1ab55e02()
```

Лямбда AST · строки 1410–1410

```
1410 Захват лямбды — []
1410 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Task_WaitUntilTaskCompletes)
1410 Вызывает TRACE_CPUPROFILER_EVENT_FLUSH()
1410 Вызывает FTaskGraphInterface::Get().WaitUntilTaskCompletes(Task)
```

<a id="sym-1234318"></a>

## TaskGraphTests::__anone44c1ab55f02

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 1423 · function

```
TaskGraphTests::__anone44c1ab55f02
```

Лямбда AST · строки 1423–1435

```
1422 Захват лямбды — [&]
1424 Вызывает FFunctionGraphTask::CreateAndDispatchWhenReady( [&] { TRACE_CPUPROFILER_EVENT_SCOPE(DispatchSubsequents); TRACE_CPUPROFILER_EVENT_FLUSH(); ExternalEvent->DispatchSubsequents(); }, TStatId{} )
1433 Вызывает WaitMethods[WaitMethodIndex](ExternalEvent)
```

<a id="sym-1234319"></a>

## TaskGraphTests::__anone44c1ab55f02::__anone44c1ab56002

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 1426 · function

```
TaskGraphTests::__anone44c1ab55f02::__anone44c1ab56002
```

Лямбда AST · строки 1426–1431

```
1425 Захват лямбды — [&]
1427 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(DispatchSubsequents)
1428 Вызывает TRACE_CPUPROFILER_EVENT_FLUSH()
1429 Вызывает ExternalEvent->DispatchSubsequents()
```

<a id="sym-1234320"></a>

## TaskGraphTests::LowLevelTasks::FScheduler::Get

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 1444 · prototype

```
TaskGraphTests::LowLevelTasks::FScheduler::Get()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234321"></a>

## TaskGraphTests::__anone44c1ab56102

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 1454 · function

```
TaskGraphTests::__anone44c1ab56102
```

Лямбда AST · строки 1454–1454

```
1454 Захват лямбды — []
1454 Пустое тело функции.
```

<a id="sym-1234322"></a>

## TaskGraphTests::__anone44c1ab56202

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 1455 · function

```
TaskGraphTests::__anone44c1ab56202
```

Лямбда AST · строки 1455–1455

```
1455 Захват лямбды — []
1455 Пустое тело функции.
```

<a id="sym-1234323"></a>

## TaskGraphTests::__anone44c1ab56302

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 1472 · function

```
TaskGraphTests::__anone44c1ab56302
```

Лямбда AST · строки 1472–1472

```
1472 Захват лямбды — []
1472 Пустое тело функции.
```

<a id="sym-1234324"></a>

## TaskGraphTests::__anone44c1ab56402

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 1473 · function

```
TaskGraphTests::__anone44c1ab56402
```

Лямбда AST · строки 1473–1473

```
1473 Захват лямбды — []
1473 Пустое тело функции.
```

<a id="sym-1234325"></a>

## TaskGraphTests::AnyTaskCompleted

Source/Runtime/Core/Tests/Async/TaskGraphTest.cpp, строка 1476 · prototype

```
TaskGraphTests::AnyTaskCompleted(Tasks)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234326"></a>

## __anon2f8b2c130102

Source/Runtime/Core/Tests/Compression/CompressedBufferTest.cpp, строка 22 · function

```
FCompressedBuffer __anon2f8b2c130102(const FCompressedBuffer& Buffer)
```

Лямбда AST · строки 22–37

```
21 Захват лямбды — []
23 Объявляет — FCompressedBuffer SerializedBuffer = Buffer;
24 Объявляет — TArray<uint8> Bytes;
26 Объявляет — FMemoryWriter Ar(Bytes, /*bIsPersistent*/ true);
27 Операция — Ar << SerializedBuffer
28 Вызывает CHECK_FALSE(Ar.IsError())
30 Вызывает SerializedBuffer.Reset()
32 Объявляет — FMemoryReader Ar(Bytes, /*bIsPersistent*/ true);
33 Операция — Ar << SerializedBuffer
34 Вызывает CHECK_FALSE(Ar.IsError())
36 Возвращает SerializedBuffer
```

<a id="sym-1234327"></a>

## CHECK_FALSE

Source/Runtime/Core/Tests/Compression/CompressedBufferTest.cpp, строка 43 · prototype

```
CHECK_FALSE(Buffer)
```

[Одноимённые определения макроса](macros.md#macro-177)

Употребления имени в той же области · [строка 96](symbols-1190.md#sym-1189541) · [строка 28](symbols-1235.md#sym-1234326) · [строка 122](symbols-1237.md#sym-1236965) · [строка 30](symbols-1237.md#sym-1236970)

<a id="sym-1234328"></a>

## CHECK

Source/Runtime/Core/Tests/Compression/CompressedBufferTest.cpp, строка 61 · prototype

```
CHECK(Buffer)
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 97](symbols-1190.md#sym-1189541) · [строка 108](symbols-1190.md#sym-1189542) · [строка 1431](symbols-1192.md#sym-1191621) · [строка 154](symbols-1235.md#sym-1234334)

<a id="sym-1234329"></a>

## CHECK

Source/Runtime/Core/Tests/Compression/CompressedBufferTest.cpp, строка 78 · prototype

```
CHECK(Buffer)
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 97](symbols-1190.md#sym-1189541) · [строка 108](symbols-1190.md#sym-1189542) · [строка 1431](symbols-1192.md#sym-1191621) · [строка 154](symbols-1235.md#sym-1234334)

<a id="sym-1234330"></a>

## CHECK

Source/Runtime/Core/Tests/Compression/CompressedBufferTest.cpp, строка 104 · prototype

```
CHECK(Buffer)
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 97](symbols-1190.md#sym-1189541) · [строка 108](symbols-1190.md#sym-1189542) · [строка 1431](symbols-1192.md#sym-1191621) · [строка 154](symbols-1235.md#sym-1234334)

<a id="sym-1234331"></a>

## CHECK

Source/Runtime/Core/Tests/Compression/CompressedBufferTest.cpp, строка 119 · prototype

```
CHECK(FMath::IsPowerOfTwo (BlockSize))
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 97](symbols-1190.md#sym-1189541) · [строка 108](symbols-1190.md#sym-1189542) · [строка 1431](symbols-1192.md#sym-1191621) · [строка 154](symbols-1235.md#sym-1234334)

<a id="sym-1234332"></a>

## __anon2f8b2c130202

Source/Runtime/Core/Tests/Compression/CompressedBufferTest.cpp, строка 126 · function

```
TArray<uint64> __anon2f8b2c130202(int32 N)
```

Лямбда AST · строки 126–134

```
125 Захват лямбды — []
127 Объявляет — TArray<uint64> Data;
128 Вызывает Data.SetNum(N)
129 Цикл — for (int32 Idx = 0; Idx < Data.Num(); ++Idx)
131   Записывает в Data[Idx] значение uint64(Idx)
133 Возвращает Data
```

<a id="sym-1234333"></a>

## __anon2f8b2c130302

Source/Runtime/Core/Tests/Compression/CompressedBufferTest.cpp, строка 137 · function

```
TConstArrayView<uint64> __anon2f8b2c130302(FMemoryView View)
```

Лямбда AST · строки 137–139

```
136 Захват лямбды — []
138 Возвращает MakeArrayView(static_cast<const uint64*>(View.GetData()), static_cast<int32>(View.GetSize() / sizeof(uint64)))
```

<a id="sym-1234334"></a>

## __anon2f8b2c130402

Source/Runtime/Core/Tests/Compression/CompressedBufferTest.cpp, строка 150 · function

```
__anon2f8b2c130402( const FCompressedBuffer& Compressed, const int32 OffsetCount, const int32 Count, const TConstArrayView<uint64> ExpectedValues)
```

Лямбда AST с фрагментами · строки 150–163

```
145 Захват лямбды — [&Reader, &CastToArrayView]
151 Вызывает Reader.SetSource(Compressed)
153 Объявляет — const FSharedBuffer Uncompressed = Reader.Decompress(OffsetCount * sizeof(uint64), Count * sizeof(uint64));
154 Вызывает CHECK(Algo::Compare(CastToArrayView(Uncompressed), ExpectedValues.Mid(OffsetCount, Count)))
157 Объявляет — FUniqueBuffer Uncompressed = FUniqueBuffer::Alloc(Count * sizeof(uint64));
158 Вызывает CHECKED_IF(Reader.TryDecompressTo(Uncompressed, OffsetCount * sizeof(uint64)))
160 Вызывает CHECK(Algo::Compare(CastToArrayView(Uncompressed), ExpectedValues.Mid(OffsetCount, Count)))
```

<a id="sym-1234335"></a>

## Ar

Source/Runtime/Core/Tests/Compression/CompressedBufferTest.cpp, строка 203 · prototype

```
FMemoryReaderView Ar(Buffer,true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234336"></a>

## Source

Source/Runtime/Core/Tests/Compression/CompressedBufferTest.cpp, строка 204 · prototype

```
FCompressedBufferReaderSourceScope Source(Reader,Ar)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234337"></a>

## Source

Source/Runtime/Core/Tests/Compression/CompressedBufferTest.cpp, строка 209 · prototype

```
FCompressedBufferReaderSourceScope Source(Reader,Compressed)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234338"></a>

## SetSource

Source/Runtime/Core/Tests/Compression/CompressedBufferTest.cpp, строка 218 · prototype

```
Reader. SetSource(CompressedShort)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234339"></a>

## Ar

Source/Runtime/Core/Tests/Compression/CompressedBufferTest.cpp, строка 240 · prototype

```
FMemoryReaderView Ar(Buffer,true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234340"></a>

## Source

Source/Runtime/Core/Tests/Compression/CompressedBufferTest.cpp, строка 241 · prototype

```
FCompressedBufferReaderSourceScope Source(Reader,Ar)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234341"></a>

## Source

Source/Runtime/Core/Tests/Compression/CompressedBufferTest.cpp, строка 246 · prototype

```
FCompressedBufferReaderSourceScope Source(Reader,Compressed)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234342"></a>

## SetSource

Source/Runtime/Core/Tests/Compression/CompressedBufferTest.cpp, строка 261 · prototype

```
Reader. SetSource(Compressed)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234343"></a>

## SetSource

Source/Runtime/Core/Tests/Compression/CompressedBufferTest.cpp, строка 281 · prototype

```
Reader. SetSource(CompressedShort)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234344"></a>

## UE::BitArrayTest::ConstructBitArray

Source/Runtime/Core/Tests/Containers/BitArrayTests.cpp, строка 18 · function

```
TBitArray<> UE::BitArrayTest::ConstructBitArray(const char * Bits,int32 MaxNum=TNumericLimits<int32>::Max ())
```

AST · строки 18–34

```
20 Объявляет — TBitArray<> Out;
22 Цикл — for ( ; MaxNum > 0 && *Bits != '\0'; ++Bits)
24   Вызывает check(*Bits == ' ' || *Bits == '0' || *Bits == '1')
27   Если (*Bits != ' ')
29     Вызывает Out.Add(*Bits == '1')
30     Операция — --MaxNum
33 Возвращает Out
```

<a id="sym-1234345"></a>

## UE::BitArrayTest::BitArrayToString

Source/Runtime/Core/Tests/Containers/BitArrayTests.cpp, строка 36 · function

```
FString UE::BitArrayTest::BitArrayToString(const TBitArray<> & BitArray)
```

AST · строки 36–49

```
38 Объявляет — FString Out;
39 Объявляет — int32 Index = 0;
40 Цикл — for (TBitArray<>::FConstIterator It(BitArray); It; ++It, ++Index)
42   Если (Index != 0 && Index % 8 == 0)
44     Вызывает Out.AppendChar(TEXT(' '))
46   Вызывает Out.AppendChar(It.GetValue() ? TEXT('1') : TEXT('0'))
48 Возвращает Out
```

<a id="sym-1234346"></a>

## UE::BitArrayTest::AreEqual

Source/Runtime/Core/Tests/Containers/BitArrayTests.cpp, строка 53 · function

```
bool UE::BitArrayTest::AreEqual(TBitArray<Allocator1> & A,TBitArray<Allocator2> & B)
```

AST · строки 53–68

```
55 Объявляет — int32 Num = A.Num();
56 Если (Num != B.Num())
58   Возвращает false
60 Цикл — for (int n = 0; n < Num; ++n)
62   Если (A[n] != B[n])
64     Возвращает false
67 Возвращает true
```

<a id="sym-1234347"></a>

## FBitArrayTest::FBitArrayTest

Source/Runtime/Core/Tests/Containers/BitArrayTests.cpp, строка 77 · function

```
FBitArrayTest::FBitArrayTest()
```

AST · строки 77–88

```
78 Инициализирует — : bGrowingTrue{ true, false, true, true, false, true, true, true, false, true } , GrowingTrueInt(0x1 | /*(0 * 0x2) |*/ 0x4 | 0x8 | /*(0 * 0x10) |*/ 0x20 | 0x40 | 0x80 | /*(0 * 0x100) |*/ 0x200) , NumGrowingTrue(sizeof(bGrowingTrue) / sizeof(bGrowingTrue[0])) , ArrGrowingTrue(true, NumGrowingTrue) , NumSquareWave(12) , ArrSquareWave(true, NumSquareWave) , ArrTrue(true, 10) , ArrFalse(false, 10) , ArrGrowingTrueTwice(true, NumGrowingTrue * 2)
87 Пустое тело функции.
```

<a id="sym-1234348"></a>

## FBitArrayTest::ConstructAndTestConstructors

Source/Runtime/Core/Tests/Containers/BitArrayTests.cpp, строка 101 · function

```
bool FBitArrayTest::ConstructAndTestConstructors()
```

AST · строки 101–135

```
103 Объявляет — bool bHasAnyErrors(false);
105 Вызывает ArrTrue.CheckInvariants()
106 Вызывает CHECK_AND_SET_ERROR_ON_FAIL(TEXT("ArrTrue Size"), ArrTrue.Num() == 10, bHasAnyErrors)
107 Вызывает ArrFalse.CheckInvariants()
108 Вызывает CHECK_AND_SET_ERROR_ON_FAIL(TEXT("ArrFalse Size"), ArrFalse.Num() == 10, bHasAnyErrors)
109 Цикл — for (int n = 0; n < 10; ++n)
111   Вызывает CHECK_AND_SET_ERROR_ON_FAIL(TEXT("ArrTrue elements"), ArrTrue[n] == true, bHasAnyErrors)
112   Вызывает CHECK_AND_SET_ERROR_ON_FAIL(TEXT("ArrFalse elements"), ArrFalse[n] == false, bHasAnyErrors)
115 Вызывает ArrGrowingTrue.CheckInvariants()
116 Вызывает CHECK_AND_SET_ERROR_ON_FAIL(TEXT("ArrGrowingTrue Size"), ArrGrowingTrue.Num() == NumGrowingTrue, bHasAnyErrors)
117 Цикл — for (int n = 0; n < NumGrowingTrue; ++n)
119   Записывает в ArrGrowingTrue[n] значение bGrowingTrue[n]
120   Вызывает CHECK_AND_SET_ERROR_ON_FAIL(TEXT("ArrGrowingTrue elements"), ArrGrowingTrue[n] == bGrowingTrue[n], bHasAnyErrors)
122 Вызывает ArrSquareWave.CheckInvariants()
123 Цикл — for (int n = 0; n < NumSquareWave; ++n)
125   Записывает в ArrSquareWave[n] значение n % 2 == 1
127 Вызывает ArrGrowingTrueTwice.CheckInvariants()
128 Цикл — for (int n = 0; n < NumGrowingTrue; ++n)
130   Записывает в ArrGrowingTrueTwice[n] значение bGrowingTrue[n]
131   Записывает в ArrGrowingTrueTwice[n + NumGrowingTrue] значение bGrowingTrue[n]
134 Возвращает !bHasAnyErrors
```

<a id="sym-1234349"></a>

## FBitArrayTest::TestEqualityOperator

Source/Runtime/Core/Tests/Containers/BitArrayTests.cpp, строка 137 · function

```
void FBitArrayTest::TestEqualityOperator()
```

AST · строки 137–159

```
140 Объявляет — TBitArray<> ArrGrowingTrue2(true, NumGrowingTrue);
141 Объявляет — TBitArray<> ArrAlmostGrowingTrue(true, NumGrowingTrue);
142 Объявляет — TBitArray<> ArrSubsetGrowingTrue(true, NumGrowingTrue - 1);
143 Цикл — for (int n = 0; n < NumGrowingTrue - 1; ++n)
145   Записывает в ArrGrowingTrue2[n] значение bGrowingTrue[n]
146   Записывает в ArrAlmostGrowingTrue[n] значение bGrowingTrue[n]
147   Записывает в ArrSubsetGrowingTrue[n] значение bGrowingTrue[n]
149 Записывает в ArrGrowingTrue2[NumGrowingTrue - 1] значение bGrowingTrue[NumGrowingTrue - 1]
150 Записывает в ArrAlmostGrowingTrue[NumGrowingTrue - 1] значение !bGrowingTrue[NumGrowingTrue - 1]
151 Вызывает CHECK_MESSAGE(TEXT("Equality operator on equal arrays"), ArrGrowingTrue == ArrGrowingTrue2)
152 Вызывает CHECK_MESSAGE(TEXT("Inequality operator on equal arrays"), !(ArrGrowingTrue != ArrGrowingTrue2))
153 Вызывает CHECK_MESSAGE(TEXT("Equality operator on nonequal arrays"), !(ArrGrowingTrue == ArrAlmostGrowingTrue))
154 Вызывает CHECK_MESSAGE(TEXT("Inequality operator on nonequal arrays"), ArrGrowingTrue != ArrAlmostGrowingTrue)
155 Вызывает CHECK_MESSAGE(TEXT("Equality operator when lhs is superset of rhs"), !(ArrGrowingTrue == ArrSubsetGrowingTrue))
156 Вызывает CHECK_MESSAGE(TEXT("Inequality operator when lhs is superset of rhs"), ArrGrowingTrue != ArrSubsetGrowingTrue)
157 Вызывает CHECK_MESSAGE(TEXT("Equality operator when lhs is subset of rhs"), !(ArrSubsetGrowingTrue == ArrGrowingTrue))
158 Вызывает CHECK_MESSAGE(TEXT("Inequality operator when lhs is subset of rhs"), ArrSubsetGrowingTrue != ArrGrowingTrue)
```

<a id="sym-1234350"></a>

## FBitArrayTest::TestOtherConstructorAndAssignment

Source/Runtime/Core/Tests/Containers/BitArrayTests.cpp, строка 161 · function

```
void FBitArrayTest::TestOtherConstructorAndAssignment()
```

AST · строки 161–218

```
165 Объявляет — TBitArray<TInlineAllocator<4>> Arr;
166 Вызывает Arr.CheckInvariants()
170 Объявляет — TBitArray<FDefaultAllocator> Arr;
171 Вызывает Arr.CheckInvariants()
175 Объявляет — TBitArray<TInlineAllocator<4>> Arr(true, NumBitsPerDWORD + NumBitsPerDWORD / 2);
176 Вызывает Arr.CheckInvariants()
180 Объявляет — TBitArray<FDefaultAllocator> Arr(true, NumBitsPerDWORD + NumBitsPerDWORD / 2);
181 Вызывает Arr.CheckInvariants()
186 Объявляет — TBitArray<> ArrVictim(ArrGrowingTrue);
187 Вызывает ArrVictim.CheckInvariants()
188 Объявляет — TBitArray<> Arr(MoveTemp(ArrVictim));
189 Вызывает Arr.CheckInvariants()
190 Вызывает CHECK_MESSAGE(TEXT("Copy Constructor"), Arr == ArrGrowingTrue)
195 Объявляет — TBitArray<> Arr(ArrGrowingTrue);
196 Вызывает Arr.CheckInvariants()
197 Вызывает CHECK_MESSAGE(TEXT("Copy Constructor"), Arr == ArrGrowingTrue)
202 Объявляет — TBitArray<> Arr;
203 Вызывает Arr.CheckInvariants()
204 Записывает в Arr значение ArrGrowingTrue
205 Вызывает Arr.CheckInvariants()
206 Вызывает CHECK_MESSAGE(TEXT("Assignment operator"), Arr == ArrGrowingTrue)
211 Объявляет — TBitArray<> ArrVictim(ArrGrowingTrue);
212 Вызывает ArrVictim.CheckInvariants()
213 Объявляет — TBitArray<> Arr;
214 Вызывает Arr.CheckInvariants()
215 Записывает в Arr значение MoveTemp(ArrVictim)
216 Вызывает CHECK_MESSAGE(TEXT("Move Assignment operator"), Arr == ArrGrowingTrue)
```

<a id="sym-1234351"></a>

## FBitArrayTest::TestLessThan

Source/Runtime/Core/Tests/Containers/BitArrayTests.cpp, строка 220 · function

```
void FBitArrayTest::TestLessThan()
```

AST с фрагментами · строки 220–244

```
223 Объявляет — TBitArray<> Short(true, 4);
224 Объявляет — TBitArray<> MediumFalse(false, 5);
225 Объявляет — TBitArray<> MediumTrue(true, 5);
226 Объявляет — TBitArray<> Long(false, 6);
227 Вызывает CHECK_MESSAGE(TEXT("! x < x"), !(Short.operator<(Short)))
228 Вызывает CHECK_MESSAGE(TEXT("Sorted by length first, so Short < MediumFalse"), Short < MediumFalse)
229 Вызывает CHECK_MESSAGE(TEXT("Sorted by length first, so !MediumFalse < Short"), !(MediumFalse < Short))
230 Вызывает CHECK_MESSAGE(TEXT("Sorted by length first, so Short < MediumTrue"), Short < MediumTrue)
231 Вызывает CHECK_MESSAGE(TEXT("Sorted by length first, so !MediumTrue < Short"), !(MediumTrue < Short))
232 Вызывает CHECK_MESSAGE(TEXT("Sorted by length first, so MediumTrue < Long"), MediumFalse < Long)
233 Вызывает CHECK_MESSAGE(TEXT("Sorted by length first, so !Long < MediumTrue"), !(Long < MediumFalse))
234 Вызывает CHECK_MESSAGE(TEXT("Sorted by length first, so MediumFalse < Long"), MediumTrue < Long)
235 Вызывает CHECK_MESSAGE(TEXT("Sorted by length first, so !Long < MediumFalse"), !(Long < MediumTrue))
237 Объявляет — TBitArray<> MediumTrueAtEnd(false, 5);
238 Записывает в MediumTrueAtEnd[4] значение true
239 Объявляет — TBitArray<> MediumTrueAtStart(false, 5);
240 Записывает в MediumTrueAtStart[0] значение true
241 Вызывает CHECK_MESSAGE(TEXT("Sorted lexigraphically second, so MediumFalse < MediumTrueAtEnd"), MediumFalse < MediumTrueAtEnd)
242 Вызывает CHECK_MESSAGE(TEXT("Sorted lexigraphically second, so MediumTrueAtEnd < MediumTrueAtStart"), MediumFalse < MediumTrueAtEnd)
243 Вызывает CHECK_MESSAGE(TEXT("Sorted lexigraphically second, so MediumTrueAtStart < MediumTrue"), MediumTrueAtEnd < MediumTrue)
```

<a id="sym-1234352"></a>

## FBitArrayTest::TestRemoveAt

Source/Runtime/Core/Tests/Containers/BitArrayTests.cpp, строка 246 · function

```
void FBitArrayTest::TestRemoveAt()
```

AST · строки 246–311

```
249 Объявляет — TBitArray<> Arr(ArrSquareWave);
250 Вызывает Arr.RemoveAt(Arr.Num() - 1, 1)
251 Вызывает Arr.CheckInvariants()
252 Вызывает CHECK_MESSAGE(TEXT("RemoveAt from end size"), Arr.Num() == (NumSquareWave - 1))
253 Цикл — for (int n = 0; n < NumSquareWave - 1; ++n)
255   Вызывает CHECK_MESSAGE(TEXT("RemoveAt from end elements"), Arr[n] == ArrSquareWave[n])
258 Записывает в Arr значение ArrSquareWave
259 Вызывает Arr.RemoveAt(0, 1)
260 Вызывает Arr.CheckInvariants()
261 Вызывает CHECK_MESSAGE(TEXT("RemoveAt from start size"), Arr.Num() == (NumSquareWave - 1))
262 Цикл — for (int n = 0; n < NumSquareWave - 1; ++n)
264   Вызывает CHECK_MESSAGE(TEXT("RemoveAt from start elements"), Arr[n] == ArrSquareWave[n + 1])
267 Записывает в Arr значение ArrSquareWave
268 Вызывает Arr.RemoveAt(5, 1)
269 Вызывает Arr.CheckInvariants()
270 Вызывает CHECK_MESSAGE(TEXT("RemoveAt from middle size"), Arr.Num() == (NumSquareWave - 1))
271 Цикл — for (int n = 0; n < 5; ++n)
273   Вызывает CHECK_MESSAGE(TEXT("RemoveAt from middle elements"), Arr[n] == ArrSquareWave[n])
275 Цикл — for (int n = 5; n < NumSquareWave - 1; ++n)
277   Вызывает CHECK_MESSAGE(TEXT("RemoveAt from middle elements"), Arr[n] == ArrSquareWave[n + 1])
280 Записывает в Arr значение TBitArray<>(true, 20)
281 Цикл — for (int n = 10; n < 20; ++n)
283   Записывает в Arr[n] значение false
285 Вызывает Arr.RemoveAt(5, 5)
286 Вызывает Arr.CheckInvariants()
287 Вызывает CHECK_MESSAGE(TEXT("RemoveAt multiple size"), Arr.Num() == 15)
288 Цикл — for (int n = 0; n < 5; ++n)
290   Вызывает CHECK_MESSAGE(TEXT("RemoveAt multiple elements"), Arr[n] == true)
292 Цикл — for (int n = 5; n < 15; ++n)
294   Вызывает CHECK_MESSAGE(TEXT("RemoveAt multiple elements"), Arr[n] == false)
300 Объявляет — TBitArray<FDefaultAllocator> Arr(true, 48);
301 Цикл — for (int n = 0; n < 48; ++n)
303   Вызывает Arr.RemoveAt(Arr.Num() - 1, 1)
304   Вызывает Arr.CheckInvariants()
307 Объявляет — TBitArray<FDefaultAllocator> Arr2(true, 48);
308 Вызывает Arr.RemoveAt(0, Arr.Num())
309 Вызывает Arr.CheckInvariants()
```

<a id="sym-1234353"></a>

## FBitArrayTest::TestRemoveAtSwap

Source/Runtime/Core/Tests/Containers/BitArrayTests.cpp, строка 313 · function

```
void FBitArrayTest::TestRemoveAtSwap()
```

AST · строки 313–385

```
317 Объявляет — TBitArray<> Arr(ArrSquareWave);
318 Вызывает Arr.RemoveAtSwap(Arr.Num() - 1, 1)
319 Вызывает Arr.CheckInvariants()
320 Вызывает CHECK_MESSAGE(TEXT("RemoveAtSwap from end size"), Arr.Num() == (NumSquareWave - 1))
321 Цикл — for (int n = 0; n < NumSquareWave - 1; ++n)
323   Вызывает CHECK_MESSAGE(TEXT("RemoveAtSwap from end elements"), Arr[n] == ArrSquareWave[n])
326 Записывает в Arr значение ArrSquareWave
327 Вызывает Arr.RemoveAtSwap(0, 1)
328 Вызывает Arr.CheckInvariants()
329 Вызывает CHECK_MESSAGE(TEXT("RemoveAtSwap from start size"), Arr.Num() == (NumSquareWave - 1))
330 Вызывает CHECK_MESSAGE(TEXT("RemoveAtSwap from start elements"), Arr[0] == (ArrSquareWave[NumSquareWave - 1]))
331 Цикл — for (int n = 1; n < NumSquareWave - 1; ++n)
333   Вызывает CHECK_MESSAGE(TEXT("RemoveAtSwap from start elements"), Arr[n] == ArrSquareWave[n])
336 Записывает в Arr значение ArrSquareWave
337 Вызывает Arr.RemoveAtSwap(5, 1)
338 Вызывает Arr.CheckInvariants()
339 Вызывает CHECK_MESSAGE(TEXT("RemoveAtSwap from middle size"), Arr.Num() == (NumSquareWave - 1))
340 Цикл — for (int n = 0; n < NumSquareWave - 1; ++n)
342   Вызывает CHECK_MESSAGE(TEXT("RemoveAtSwap from middle elements"), Arr[n] == (n != 5 ? ArrSquareWave[n] : ArrSquareWave[NumSquareWave - 1]))
346 Записывает в Arr значение TBitArray<>(true, 20)
347 Цикл — for (int n = 10; n < 20; ++n)
349   Записывает в Arr[n] значение false
351 Вызывает Arr.RemoveAtSwap(5, 2)
352 Вызывает Arr.CheckInvariants()
353 Вызывает CHECK_MESSAGE(TEXT("RemoveAtSwap, multiple, size"), Arr.Num() == 18)
354 Цикл — for (int n = 0; n < 5; ++n)
356   Вызывает CHECK_MESSAGE(TEXT("RemoveAtSwap, multiple, elements"), Arr[n] == true)
358 Цикл — for (int n = 5; n < 7; ++n)
360   Вызывает CHECK_MESSAGE(TEXT("RemoveAtSwap, multiple, elements"), Arr[n] == false)
362 Цикл — for (int n = 7; n < 10; ++n)
364   Вызывает CHECK_MESSAGE(TEXT("RemoveAtSwap, multiple, elements"), Arr[n] == true)
366 Цикл — for (int n = 10; n < 18; ++n)
368   Вызывает CHECK_MESSAGE(TEXT("RemoveAtSwap, multiple, elements"), Arr[n] == false)
374 Объявляет — TBitArray<FDefaultAllocator> Arr(true, 48);
375 Цикл — for (int n = 0; n < 48; ++n)
377   Вызывает Arr.RemoveAtSwap(0, 1)
378   Вызывает Arr.CheckInvariants()
381 Объявляет — TBitArray<FDefaultAllocator> Arr2(true, 48);
382 Вызывает Arr.RemoveAtSwap(0, Arr.Num())
383 Вызывает Arr.CheckInvariants()
```

<a id="sym-1234354"></a>

## FBitArrayTest::TestSerialize

Source/Runtime/Core/Tests/Containers/BitArrayTests.cpp, строка 387 · function

```
void FBitArrayTest::TestSerialize()
```

AST · строки 387–444

```
389 Объявляет — TBitArray<> ArrEmpty;
390 Объявляет — TBitArray<> ArrOnes(true, NumBitsPerDWORD + NumBitsPerDWORD / 2);
391 Объявляет — TBitArray<> ArrZeroes(false, NumBitsPerDWORD + NumBitsPerDWORD / 2);
392 Объявляет — TBitArray<> ArrEmptyOriginal;
393 Объявляет — TBitArray<> ArrOnesOriginal(ArrOnes);
394 Объявляет — TBitArray<> ArrZeroesOriginal(ArrZeroes);
395 Объявляет — uint32 Spacer = 0x12345678;
397 Объявляет — TArray<uint8> Bytes;
399 Объявляет — FMemoryWriter Writer(Bytes);
400 Операция — Writer << Spacer << ArrEmpty << Spacer << ArrOnes << Spacer << ArrZeroes << Spacer
403 Вызывает CHECK_MESSAGE(TEXT("Serialize Empty"), ArrEmpty == ArrEmptyOriginal)
404 Вызывает CHECK_MESSAGE(TEXT("Serialize Ones"), ArrOnes == ArrOnesOriginal)
405 Вызывает CHECK_MESSAGE(TEXT("Serialize Ones"), ArrZeroes == ArrZeroesOriginal)
407 Объявляет — TBitArray<> ArrEmptyCopy;
408 Объявляет — TBitArray<> ArrZeroesCopy(false, NumBitsPerDWORD + NumBitsPerDWORD / 2);
409 Объявляет — TBitArray<> ArrOnesCopy(true, NumBitsPerDWORD + NumBitsPerDWORD / 2);
410 Объявляет — uint32 SpacerCopies[4];
412 Объявляет — FMemoryReader Reader(Bytes);
413 Операция — Reader << SpacerCopies[0] << ArrEmptyCopy << SpacerCopies[1] << ArrOnesCopy << SpacerCopies[2] << ArrZeroesCopy << SpacerCopies[3]
415 Вызывает CHECK_MESSAGE(TEXT("Serialize Empty Underflow"), SpacerCopies[0] == Spacer)
416 Вызывает CHECK_MESSAGE(TEXT("Serialize Empty"), ArrEmpty == ArrEmptyCopy)
417 Вызывает ArrEmptyCopy.CheckInvariants()
418 Вызывает CHECK_MESSAGE(TEXT("Serialize Ones Underflow"), SpacerCopies[1] == Spacer)
419 Вызывает CHECK_MESSAGE(TEXT("Serialize Ones"), ArrOnes == ArrOnesCopy)
420 Вызывает ArrOnesCopy.CheckInvariants()
421 Вызывает CHECK_MESSAGE(TEXT("Serialize Zeroes Underflow"), SpacerCopies[2] == Spacer)
422 Вызывает CHECK_MESSAGE(TEXT("Serialize Ones"), ArrZeroes == ArrZeroesCopy)
423 Вызывает ArrZeroesCopy.CheckInvariants()
424 Вызывает CHECK_MESSAGE(TEXT("Serialize Zeroes Overflow"), SpacerCopies[3] == Spacer)
426 Объявляет — TArray<uint8> Bytes2;
427 Объявляет — TBitArray<> ArrSmall(true, 16);
429 Объявляет — FMemoryWriter Writer(Bytes2);
430 Операция — Writer << ArrSmall
432 Объявляет — TBitArray<TInlineAllocator<4>> Arr;
433 Объявляет — int32 InitialMax = Arr.Max();
434 Вызывает Arr.Add(true, NumBitsPerDWORD * 8)
435 Вызывает Arr.CheckInvariants()
437 Объявляет — FMemoryReader Reader(Bytes2);
438 Операция — Reader << Arr
440 Вызывает CHECK_MESSAGE(TEXT("Serialize from a dynamic allocation with an inline allocator sets num down to the size of the loaded array"), Arr.Num() == ArrSmall.Num())
442 Вызывает CHECK_MESSAGE(TEXT("Serialize from a dynamic allocation with an inline allocator sets max back to the size of the inline allocation"), Arr.Max() == InitialMax)
```

<a id="sym-1234355"></a>

## FBitArrayTest::TestAdd

Source/Runtime/Core/Tests/Containers/BitArrayTests.cpp, строка 446 · function

```
void FBitArrayTest::TestAdd()
```

AST · строки 446–554

```
448 Объявляет — using namespace UE::BitArrayTest;
451 Объявляет — TBitArray<FDefaultAllocator> Arr;
452 Вызывает CHECK_MESSAGE(TEXT("With DefaultAllocator MaxBits starts at 0"), Arr.Max() == 0)
453 Цикл — for (int n = 0; n < 10; ++n)
455   Вызывает Arr.Add(n % 3 == 0)
456   Вызывает Arr.CheckInvariants()
458 Вызывает CHECK_MESSAGE(TEXT("Add one bit size"), Arr.Num() == 10)
459 Цикл — for (int n = 0; n < 10; ++n)
461   Вызывает CHECK_MESSAGE(TEXT("Add one bit elements"), Arr[n] == (n % 3 == 0))
464 Вызывает Arr.RemoveAt(0, 10)
465 Вызывает Arr.CheckInvariants()
466 Вызывает CHECK_MESSAGE(TEXT("Removed all elements leaves size at 0"), Arr.Num() == 0)
467 Вызывает CHECK_MESSAGE(TEXT("Removed all elements keeps max at original"), Arr.Max() >= 10)
468 Цикл — for (int n = 0; n < 10; ++n)
470   Вызывает Arr.Add(n % 2 == 0)
471   Вызывает Arr.CheckInvariants()
473 Вызывает CHECK_MESSAGE(TEXT("Add one bit no resize size"), Arr.Num() == 10)
474 Цикл — for (int n = 0; n < 10; ++n)
476   Вызывает CHECK_MESSAGE(TEXT("Add one bit no resize elements"), Arr[n] == (n % 2 == 0))
482 Объявляет — TBitArray<FDefaultAllocator> ArrTrueCopy;
483 Объявляет — TBitArray<FDefaultAllocator> ArrFalseCopy;
484 Вызывает ArrTrueCopy.Add(true, ArrTrue.Num())
485 Вызывает ArrTrueCopy.CheckInvariants()
486 Вызывает ArrFalseCopy.Add(false, ArrFalse.Num())
487 Вызывает ArrFalseCopy.CheckInvariants()
488 Вызывает CHECK_MESSAGE(TEXT("Add multiple true bits from empty into unallocated space"), AreEqual(ArrTrueCopy, ArrTrue))
489 Вызывает CHECK_MESSAGE(TEXT("Add multiple false bits from empty into unallocated space"), AreEqual(ArrFalseCopy, ArrFalse))
491 Вызывает ArrTrueCopy.RemoveAt(0, ArrTrueCopy.Num())
492 Вызывает ArrTrueCopy.CheckInvariants()
493 Вызывает ArrTrueCopy.Add(true, ArrTrue.Num())
494 Вызывает ArrTrueCopy.CheckInvariants()
495 Вызывает ArrFalseCopy.RemoveAt(0, ArrFalseCopy.Num())
496 Вызывает ArrFalseCopy.CheckInvariants()
497 Вызывает ArrFalseCopy.Add(false, ArrFalse.Num())
498 Вызывает ArrFalseCopy.CheckInvariants()
499 Вызывает CHECK_MESSAGE(TEXT("Add multiple true bits from empty into previously-allocated space"), AreEqual(ArrTrueCopy, ArrTrue))
500 Вызывает CHECK_MESSAGE(TEXT("Add multiple false bits from empty into previously-allocated space"), AreEqual(ArrFalseCopy, ArrFalse))
502 Объявляет — TBitArray<> ArrTrue2(true, 5);
503 Объявляет — TBitArray<> ArrTrue3(true, 10);
504 Объявляет — TBitArray<> ArrFalse2(false, 5);
505 Объявляет — TBitArray<> ArrFalse3(false, 10);
507 Вызывает ArrTrue2.Add(true, 5)
508 Вызывает ArrTrue2.CheckInvariants()
509 Вызывает ArrFalse2.Add(false, 5)
510 Вызывает ArrFalse2.CheckInvariants()
511 Вызывает CHECK_MESSAGE(TEXT("Add multiple true bits on non-empty"), ArrTrue2 == ArrTrue3)
512 Вызывает CHECK_MESSAGE(TEXT("Add multiple false bits on non-empty"), ArrFalse2 == ArrFalse3)
517 Объявляет — TBitArray<FDefaultAllocator> ArrTrueCopy;
518 Объявляет — TBitArray<FDefaultAllocator> ArrFalseCopy;
519 Вызывает ArrTrueCopy.AddUninitialized(ArrTrue.Num())
520 Вызывает ArrTrueCopy.CheckInvariants()
521 Вызывает ArrFalseCopy.AddUninitialized(ArrFalse.Num())
522 Вызывает ArrFalseCopy.CheckInvariants()
523 Вызывает CHECK_MESSAGE(TEXT("AddUninitialized multiple true bits from empty into unallocated space"), ArrTrueCopy.Num() == ArrTrue.Num())
524 Вызывает CHECK_MESSAGE(TEXT("AddUninitialized multiple false bits from empty into unallocated space"), ArrFalseCopy.Num() == ArrFalse.Num())
526 Вызывает ArrTrueCopy.RemoveAt(0, ArrTrueCopy.Num())
527 Вызывает ArrTrueCopy.CheckInvariants()
528 Вызывает ArrTrueCopy.AddUninitialized(ArrTrue.Num())
529 Вызывает ArrTrueCopy.CheckInvariants()
530 Вызывает ArrFalseCopy.RemoveAt(0, ArrFalseCopy.Num())
531 Вызывает ArrFalseCopy.CheckInvariants()
532 Вызывает ArrFalseCopy.AddUninitialized(ArrFalse.Num())
533 Вызывает ArrFalseCopy.CheckInvariants()
534 Вызывает CHECK_MESSAGE(TEXT("AddUninitialized multiple true bits from empty into previously-allocated space"), ArrTrueCopy.Num() == ArrTrue.Num())
536 Вызывает CHECK_MESSAGE(TEXT("AddUninitialized multiple false bits from empty into previously-allocated space"), ArrFalseCopy.Num() == ArrFalse.Num())
539 Объявляет — TBitArray<> ArrTrue2(true, 5);
540 Объявляет — TBitArray<> ArrTrue3(true, 10);
541 Объявляет — TBitArray<> ArrFalse2(false, 5);
542 Объявляет — TBitArray<> ArrFalse3(false, 10);
544 Вызывает ArrTrue2.AddUninitialized(5)
545 Вызывает ArrTrue2.CheckInvariants()
546 Вызывает ArrFalse2.AddUninitialized(5)
547 Вызывает ArrFalse2.CheckInvariants()
548 Цикл — for (int n = 0; n < 5; ++n)
550   Вызывает CHECK_MESSAGE(TEXT("AddUninitialized multiple true bits on non-empty"), ArrTrue2[n])
551   Вызывает CHECK_MESSAGE(TEXT("AddUninitialized multiple false bits on non-empty"), !(ArrFalse2[n]))
```

<a id="sym-1234356"></a>

## FBitArrayTest::TestAddFromRange

Source/Runtime/Core/Tests/Containers/BitArrayTests.cpp, строка 556 · function

```
void FBitArrayTest::TestAddFromRange()
```

AST · строки 556–659

```
560 Объявляет — TBitArray<> Arr;
561 Вызывает Arr.AddRange(&GrowingTrueInt, NumGrowingTrue)
562 Вызывает Arr.CheckInvariants()
563 Вызывает CHECK_MESSAGE(TEXT("Add from uint32 with ReadOffset 0 from empty"), Arr == ArrGrowingTrue)
565 Вызывает Arr.AddRange(&GrowingTrueInt, NumGrowingTrue)
566 Вызывает Arr.CheckInvariants()
567 Вызывает CHECK_MESSAGE(TEXT("Add from uint32 with ReadOffset 0 to nonempty"), Arr == ArrGrowingTrueTwice)
569 Объявляет — TBitArray<> Arr2;
570 Объявляет — uint32 AllZeroes = 0;
571 Объявляет — uint32 AllOnes = 0xffffffff;
572 Вызывает Arr2.AddRange(&AllZeroes, 10)
573 Вызывает Arr2.CheckInvariants()
574 Вызывает Arr2.AddRange(&AllOnes, 10)
575 Вызывает Arr2.CheckInvariants()
576 Цикл — for (int n = 0; n < 20; ++n)
578   Вызывает CHECK_MESSAGE(TEXT("Add from uint32 with ReadOffset 0, Zeroes, Then Ones"), Arr2[n] == (n >= 10))
581 Объявляет — TBitArray<> Arr3;
582 Объявляет — uint32 MultipleInts[] = { 0xffff0000, 0x0f0f0f0f };
583 Вызывает Arr3.AddRange(MultipleInts, 64)
584 Вызывает Arr3.CheckInvariants()
585 Вызывает CHECK_MESSAGE(TEXT("Add from uint32 with ReadOffset 0, size"), Arr3.Num() == 64)
586 Цикл — for (int n = 0; n < 32; ++n)
588   Вызывает Label.Reset()
589   Вызывает CHECK_MESSAGE(Label.Appendf(TEXT("Add from uint32 with ReadOffset 0, MultipleInts, %d"), n).ToString(), Arr3[n] == (n >= 16))
591 Цикл — for (int n = 32; n < 64; ++n)
593   Вызывает Label.Reset()
594   Вызывает CHECK_MESSAGE(Label.Appendf(TEXT("Add from uint32 with ReadOffset 0, MultipleInts, %d"), n).ToString(), Arr3[n] == ((n / 4) % 2 == 0))
597 Объявляет — TBitArray<> Arr4;
598 Вызывает Arr4.AddRange(MultipleInts, 32, 16)
599 Вызывает Arr4.CheckInvariants()
600 Вызывает CHECK_MESSAGE(TEXT("Add from uint32 with ReadOffset 16, MultipleInts, size"), Arr4.Num() == 32)
601 Цикл — for (int n = 0; n < 16; ++n)
603   Вызывает Label.Reset()
604   Вызывает CHECK_MESSAGE(Label.Appendf(TEXT("Add from uint32 with ReadOffset 16, MultipleInts, %d"), n).ToString(), Arr4[n] == true)
606 Цикл — for (int n = 16; n < 32; ++n)
608   Вызывает Label.Reset()
609   Вызывает CHECK_MESSAGE(Label.Appendf(TEXT("Add from uint32 with ReadOffset 16, MultipleInts, %d"), n).ToString(), Arr4[n] == ((n / 4) % 2 == 0))
615 Объявляет — TBitArray<> Arr;
616 Вызывает Arr.AddRange(ArrGrowingTrue, NumGrowingTrue)
617 Вызывает Arr.CheckInvariants()
618 Вызывает CHECK_MESSAGE(TEXT("Add from BitArray with ReadOffset 0 from empty"), Arr == ArrGrowingTrue)
620 Вызывает Arr.AddRange(ArrGrowingTrue, NumGrowingTrue)
621 Вызывает Arr.CheckInvariants()
622 Вызывает CHECK_MESSAGE(TEXT("Add from BitArray with ReadOffset 0 to nonempty"), Arr == ArrGrowingTrueTwice)
624 Объявляет — TBitArray<> Arr2;
625 Вызывает Arr2.AddRange(ArrFalse, 10)
626 Вызывает Arr2.CheckInvariants()
627 Вызывает Arr2.AddRange(ArrTrue, 10)
628 Вызывает Arr2.CheckInvariants()
629 Цикл — for (int n = 0; n < 20; ++n)
631   Вызывает CHECK_MESSAGE(TEXT("Add from BitArray with ReadOffset 0, Zeroes, Then Ones"), Arr2[n] == (n >= 10))
634 Объявляет — TBitArray<> Arr3;
635 Объявляет — uint32 MultipleInts[] = { 0xffff0000, 0x0f0f0f0f };
636 Объявляет — TBitArray<> ArrMultipleInts;
637 Вызывает ArrMultipleInts.AddRange(MultipleInts, 64)
638 Вызывает ArrMultipleInts.CheckInvariants()
639 Вызывает Arr3.AddRange(ArrMultipleInts, 64)
640 Вызывает Arr3.CheckInvariants()
641 Вызывает CHECK_MESSAGE(TEXT("Add from BitArray with ReadOffset 0"), Arr3 == ArrMultipleInts)
643 Объявляет — TBitArray<> Arr4;
644 Вызывает Arr4.AddRange(ArrMultipleInts, 32, 16)
645 Вызывает Arr4.CheckInvariants()
646 Вызывает CHECK_MESSAGE(TEXT("Add from BitArray with ReadOffset 16, MultipleInts, size"), Arr4.Num() == 32)
647 Цикл — for (int n = 0; n < 16; ++n)
649   Вызывает Label.Reset()
650   Вызывает CHECK_MESSAGE(Label.Appendf(TEXT("Add from BitArray with ReadOffset 16, MultipleInts, %d"), n).ToString(), Arr4[n] == true)
652 Цикл — for (int n = 16; n < 32; ++n)
654   Вызывает Label.Reset()
655   Вызывает CHECK_MESSAGE(Label.Appendf(TEXT("Add from BitArray with ReadOffset 16, MultipleInts, %d"), n).ToString(), Arr4[n] == ((n / 4) % 2 == 0))
```

<a id="sym-1234357"></a>

## FBitArrayTest::TestInsert

Source/Runtime/Core/Tests/Containers/BitArrayTests.cpp, строка 661 · function

```
void FBitArrayTest::TestInsert()
```

AST · строки 661–898

```
663 Объявляет — using namespace UE::BitArrayTest;
666 Объявляет — TBitArray<FDefaultAllocator> Arr;
667 Вызывает CHECK_MESSAGE(TEXT("With DefaultAllocator MaxBits starts at 0"), Arr.Max() == 0)
668 Цикл — for (int n = 0; n < 10; ++n)
670   Вызывает Arr.Insert(n % 3 == 0, Arr.Num())
671   Вызывает Arr.CheckInvariants()
673 Вызывает CHECK_MESSAGE(TEXT("Insert one bit at end size"), Arr.Num() == 10)
674 Цикл — for (int n = 0; n < 10; ++n)
676   Вызывает CHECK_MESSAGE(TEXT("Insert one bit at end elements"), Arr[n] == (n % 3 == 0))
679 Вызывает Arr.Insert(false, 5)
680 Вызывает Arr.CheckInvariants()
681 Вызывает Arr.Insert(true, 5)
682 Вызывает Arr.CheckInvariants()
683 Вызывает CHECK_MESSAGE(TEXT("Insert one bit in middle size"), Arr.Num() == 12)
684 Цикл — for (int n = 0; n < 5; ++n)
686   Вызывает CHECK_MESSAGE(TEXT("Insert one bit in middle elements"), Arr[n] == (n % 3 == 0))
688 Вызывает CHECK_MESSAGE(TEXT("Insert one bit in middle elements"), Arr[5] == true)
689 Вызывает CHECK_MESSAGE(TEXT("Insert one bit in middle elements"), Arr[6] == false)
690 Цикл — for (int n = 7; n < 12; ++n)
692   Вызывает CHECK_MESSAGE(TEXT("Insert one bit in middle elements"), Arr[n] == ((n - 2) % 3 == 0))
695 Вызывает Arr.RemoveAt(0, 12)
696 Вызывает Arr.CheckInvariants()
697 Вызывает CHECK_MESSAGE(TEXT("Removed all elements leaves size at 0"), Arr.Num() == 0)
698 Вызывает CHECK_MESSAGE(TEXT("Removed all elements keeps max at original"), Arr.Max() >= 12)
699 Цикл — for (int n = 0; n < 10; ++n)
701   Вызывает Arr.Insert(n % 2 == 0, Arr.Num())
702   Вызывает Arr.CheckInvariants()
704 Вызывает CHECK_MESSAGE(TEXT("Insert one bit at end no resize size"), Arr.Num() == 10)
705 Цикл — for (int n = 0; n < 10; ++n)
707   Вызывает CHECK_MESSAGE(TEXT("Insert one bit at end no resize elements"), Arr[n] == (n % 2 == 0))
710 Вызывает Arr.Insert(false, 5)
711 Вызывает Arr.CheckInvariants()
712 Вызывает Arr.Insert(true, 5)
713 Вызывает Arr.CheckInvariants()
714 Вызывает CHECK_MESSAGE(TEXT("Insert one bit in middle no resize size"), Arr.Num() == 12)
715 Цикл — for (int n = 0; n < 5; ++n)
717   Вызывает CHECK_MESSAGE(TEXT("Insert one bit in middle elements"), Arr[n] == (n % 2 == 0))
719 Вызывает CHECK_MESSAGE(TEXT("Insert one bit in middle no resize elements"), Arr[5] == true)
720 Вызывает CHECK_MESSAGE(TEXT("Insert one bit in middle no resize elements"), Arr[6] == false)
721 Цикл — for (int n = 7; n < 12; ++n)
723   Вызывает CHECK_MESSAGE(TEXT("Insert one bit in middle no resize elements"), Arr[n] == ((n - 2) % 2 == 0))
729 Объявляет — TBitArray<FDefaultAllocator> ArrTrueCopy;
730 Объявляет — TBitArray<FDefaultAllocator> ArrFalseCopy;
731 Вызывает ArrTrueCopy.Insert(true, 0, ArrTrue.Num())
732 Вызывает ArrTrueCopy.CheckInvariants()
733 Вызывает ArrFalseCopy.Insert(false, 0, ArrFalse.Num())
734 Вызывает ArrFalseCopy.CheckInvariants()
735 Вызывает CHECK_MESSAGE(TEXT("Insert multiple true bits at end from empty into unallocated space"), AreEqual(ArrTrueCopy, ArrTrue))
736 Вызывает CHECK_MESSAGE(TEXT("Insert multiple false bits at end from empty into unallocated space"), AreEqual(ArrFalseCopy, ArrFalse))
738 Вызывает ArrTrueCopy.Insert(false, 5, 5)
739 Вызывает ArrTrueCopy.CheckInvariants()
740 Вызывает CHECK_MESSAGE(TEXT("Insert multiple bits in middle from empty into unallocated space size"), ArrTrueCopy.Num() == (ArrTrue.Num() + 5))
741 Цикл — for (int n = 0; n < 5; ++n)
743   Вызывает CHECK_MESSAGE(TEXT("Insert multiple bits in middle from empty into unallocated space elements"), ArrTrueCopy[n] == true)
745 Цикл — for (int n = 5; n < 10; ++n)
747   Вызывает CHECK_MESSAGE(TEXT("Insert multiple bits in middle from empty into unallocated space elements"), ArrTrueCopy[n] == false)
749 Цикл — for (int n = 10; n < 5 + ArrTrue.Num(); ++n)
751   Вызывает CHECK_MESSAGE(TEXT("Insert multiple bits in middle from empty into unallocated space elements"), ArrTrueCopy[n] == true)
754 Вызывает ArrTrueCopy.RemoveAt(0, ArrTrueCopy.Num())
755 Вызывает ArrTrueCopy.CheckInvariants()
756 Вызывает ArrTrueCopy.Insert(true, 0, ArrTrue.Num())
757 Вызывает ArrTrueCopy.CheckInvariants()
758 Вызывает ArrFalseCopy.RemoveAt(0, ArrFalseCopy.Num())
759 Вызывает ArrFalseCopy.CheckInvariants()
760 Вызывает ArrFalseCopy.Insert(false, 0, ArrFalse.Num())
761 Вызывает ArrFalseCopy.CheckInvariants()
762 Вызывает CHECK_MESSAGE(TEXT("Insert multiple true bits at end from empty into previously-allocated space"), AreEqual(ArrTrueCopy, ArrTrue))
763 Вызывает CHECK_MESSAGE(TEXT("Insert multiple false bits at end from empty into previously-allocated space"), AreEqual(ArrFalseCopy, ArrFalse))
764 Вызывает ArrTrueCopy.Insert(true, 5, 3)
765 Вызывает ArrTrueCopy.CheckInvariants()
766 Вызывает ArrTrueCopy.Insert(false, 5, 2)
767 Вызывает ArrTrueCopy.CheckInvariants()
768 Вызывает CHECK_MESSAGE(TEXT("Insert multiple bits in middle from empty into previously-allocated size"), ArrTrueCopy.Num() == (ArrTrue.Num() + 5))
769 Цикл — for (int n = 0; n < 5; ++n)
771   Вызывает CHECK_MESSAGE(TEXT("Insert multiple bits in middle from empty into previously-allocated elements"), ArrTrueCopy[n] == true)
773 Цикл — for (int n = 5; n < 7; ++n)
775   Вызывает CHECK_MESSAGE(TEXT("Insert multiple bits in middle from empty into previously-allocated elements"), ArrTrueCopy[n] == false)
777 Цикл — for (int n = 7; n < 5 + ArrTrue.Num(); ++n)
779   Вызывает CHECK_MESSAGE(TEXT("Insert multiple bits in middle from empty into previously-allocated elements"), ArrTrueCopy[n] == true)
782 Объявляет — TBitArray<> ArrTrue2(true, 5);
783 Объявляет — TBitArray<> ArrTrue3(true, 10);
784 Объявляет — TBitArray<> ArrFalse2(false, 5);
785 Объявляет — TBitArray<> ArrFalse3(false, 10);
787 Вызывает ArrTrue2.Insert(true, ArrTrue2.Num(), 5)
788 Вызывает ArrTrue2.CheckInvariants()
789 Вызывает ArrFalse2.Insert(false, ArrFalse2.Num(), 5)
790 Вызывает ArrFalse2.CheckInvariants()
791 Вызывает CHECK_MESSAGE(TEXT("Insert multiple true bits at end on non-empty"), ArrTrue2 == ArrTrue3)
792 Вызывает CHECK_MESSAGE(TEXT("Insert multiple false bits at end on non-empty"), ArrFalse2 == ArrFalse3)
794 Объявляет — TBitArray<> ArrTrue4(true, 5);
795 Объявляет — TBitArray<> ArrFalse4(false, 5);
797 Вызывает ArrTrue4.Insert(true, 1, 5)
798 Вызывает ArrTrue4.CheckInvariants()
799 Вызывает ArrFalse4.Insert(false, 1, 5)
800 Вызывает ArrFalse4.CheckInvariants()
801 Вызывает CHECK_MESSAGE(TEXT("Insert multiple true bits at middle on non-empty"), ArrTrue4 == ArrTrue3)
802 Вызывает CHECK_MESSAGE(TEXT("Insert multiple false bits at middle on non-empty"), ArrFalse4 == ArrFalse3)
807 Объявляет — TBitArray<FDefaultAllocator> Arr;
808 Вызывает Arr.InsertUninitialized(0, ArrTrue.Num())
809 Вызывает Arr.CheckInvariants()
810 Вызывает CHECK_MESSAGE(TEXT("InsertUninitialized multiple bits at end from empty into unallocated space"), Arr.Num() == ArrTrue.Num())
812 Объявляет — TBitArray<FDefaultAllocator> ArrTrueDefaultAlloc(true, ArrTrue.Num());
813 Объявляет — TBitArray<FDefaultAllocator> ArrFalseDefaultAlloc(false, ArrFalse.Num());
815 Объявляет — TBitArray<FDefaultAllocator> ArrTrueCopy(ArrTrueDefaultAlloc);
816 Объявляет — TBitArray<FDefaultAllocator> ArrFalseCopy(ArrFalseDefaultAlloc);
817 Вызывает check(ArrTrue.Num() == ArrFalse.Num())
818 Вызывает ArrTrueCopy.InsertUninitialized(5, 5)
819 Вызывает ArrTrueCopy.CheckInvariants()
820 Вызывает ArrFalseCopy.InsertUninitialized(5, 5)
821 Вызывает ArrFalseCopy.CheckInvariants()
822 Вызывает CHECK_MESSAGE(TEXT("InsertUninitialized multiple bits in middle from empty into unallocated space size"), ArrTrueCopy.Num() == (ArrTrue.Num() + 5))
823 Цикл — for (int n = 0; n < 5; ++n)
825   Вызывает CHECK_MESSAGE(TEXT("InsertUninitialized multiple bits in middle from empty into unallocated space elements"), ArrTrueCopy[n] == true)
827   Вызывает CHECK_MESSAGE(TEXT("InsertUninitialized multiple bits in middle from empty into unallocated space elements"), ArrFalseCopy[n] == false)
830 Цикл — for (int n = 10; n < 5 + ArrTrue.Num(); ++n)
832   Вызывает CHECK_MESSAGE(TEXT("InsertUninitialized multiple bits in middle from empty into unallocated space elements"), ArrTrueCopy[n] == true)
834   Вызывает CHECK_MESSAGE(TEXT("InsertUninitialized multiple bits in middle from empty into unallocated space elements"), ArrFalseCopy[n] == false)
838 Вызывает ArrTrueCopy.RemoveAt(0, ArrTrueCopy.Num())
839 Вызывает ArrTrueCopy.CheckInvariants()
840 Вызывает ArrTrueCopy.InsertUninitialized(0, ArrTrue.Num())
841 Вызывает ArrTrueCopy.CheckInvariants()
842 Вызывает ArrFalseCopy.RemoveAt(0, ArrFalseCopy.Num())
843 Вызывает ArrFalseCopy.CheckInvariants()
844 Вызывает ArrFalseCopy.InsertUninitialized(0, ArrFalse.Num())
845 Вызывает ArrFalseCopy.CheckInvariants()
846 Вызывает CHECK_MESSAGE(TEXT("InsertUninitialized multiple true bits at end from empty into previously-allocated space"), ArrTrueCopy.Num() == ArrTrue.Num())
848 Вызывает CHECK_MESSAGE(TEXT("InsertUninitialized multiple false bits at end from empty into previously-allocated space"), ArrFalseCopy.Num() == ArrFalse.Num())
850 Вызывает ArrTrueCopy.RemoveAt(0, ArrTrueCopy.Num())
851 Вызывает ArrTrueCopy.CheckInvariants()
852 Вызывает ArrTrueCopy.Insert(true, 0, ArrTrue.Num())
853 Вызывает ArrTrueCopy.CheckInvariants()
854 Вызывает ArrTrueCopy.InsertUninitialized(5, 5)
855 Вызывает ArrTrueCopy.CheckInvariants()
856 Вызывает CHECK_MESSAGE(TEXT("InsertUninitialized multiple bits in middle from empty into previously-allocated size"), ArrTrueCopy.Num() == (ArrTrue.Num() + 5))
858 Цикл — for (int n = 0; n < 5; ++n)
860   Вызывает CHECK_MESSAGE(TEXT("InsertUninitialized multiple bits in middle from empty into previously-allocated elements"), ArrTrueCopy[n] == true)
863 Цикл — for (int n = 10; n < 5 + ArrTrue.Num(); ++n)
865   Вызывает CHECK_MESSAGE(TEXT("InsertUninitialized multiple bits in middle from empty into previously-allocated elements"), ArrTrueCopy[n] == true)
869 Объявляет — TBitArray<> ArrTrue2(true, 5);
870 Объявляет — TBitArray<> ArrFalse2(false, 5);
872 Вызывает ArrTrue2.InsertUninitialized(ArrTrue2.Num(), 5)
873 Вызывает ArrTrue2.CheckInvariants()
874 Вызывает ArrFalse2.InsertUninitialized(ArrFalse2.Num(), 5)
875 Вызывает ArrFalse2.CheckInvariants()
876 Цикл — for (int n = 0; n < 5; ++n)
878   Вызывает CHECK_MESSAGE(TEXT("InsertUninitialized multiple true bits at end on non-empty"), ArrTrue2[n] == true)
879   Вызывает CHECK_MESSAGE(TEXT("InsertUninitialized multiple false bits at end on non-empty"), ArrFalse2[n] == false)
882 Объявляет — TBitArray<> ArrTrue4(true, 5);
883 Объявляет — TBitArray<> ArrFalse4(false, 5);
885 Вызывает ArrTrue4.InsertUninitialized(1, 5)
886 Вызывает ArrTrue4.CheckInvariants()
887 Вызывает ArrFalse4.InsertUninitialized(1, 5)
888 Вызывает ArrFalse4.CheckInvariants()
889 Цикл — for (int n = 0; n < 10; ++n)
891   Если (n < 1 || n >= 6)
893     Вызывает CHECK_MESSAGE(TEXT("InsertUninitialized multiple true bits at end on non-empty"), ArrTrue4[n] == true)
894     Вызывает CHECK_MESSAGE(TEXT("InsertUninitialized multiple false bits at end on non-empty"), ArrFalse4[n] == false)
```

<a id="sym-1234358"></a>

## FBitArrayTest::TestInsertFromRange

Source/Runtime/Core/Tests/Containers/BitArrayTests.cpp, строка 900 · function

```
void FBitArrayTest::TestInsertFromRange()
```

AST · строки 900–1181

```
904 Объявляет — TBitArray<> Arr;
905 Вызывает Arr.InsertRange(&GrowingTrueInt, 0, NumGrowingTrue)
906 Вызывает Arr.CheckInvariants()
907 Вызывает CHECK_MESSAGE(TEXT("Insert from uint32 with ReadOffset 0 at end from empty"), Arr == ArrGrowingTrue)
909 Вызывает Arr.InsertRange(&GrowingTrueInt, Arr.Num(), NumGrowingTrue)
910 Вызывает Arr.CheckInvariants()
911 Вызывает CHECK_MESSAGE(TEXT("Insert from uint32 with ReadOffset 0 at end to nonempty"), Arr == ArrGrowingTrueTwice)
913 Объявляет — TBitArray<> Arr1Insert2;
914 Вызывает Arr1Insert2.InsertRange(&GrowingTrueInt, 0, NumGrowingTrue)
915 Вызывает Arr1Insert2.CheckInvariants()
916 Вызывает Arr1Insert2.InsertRange(&GrowingTrueInt, 0, NumGrowingTrue)
917 Вызывает Arr1Insert2.CheckInvariants()
918 Вызывает CHECK_MESSAGE(TEXT("Insert from uint32 with ReadOffset 0 at beginning to nonempty"), Arr1Insert2 == ArrGrowingTrueTwice)
920 Объявляет — uint32 AllZeroes = 0;
921 Объявляет — uint32 AllOnes = 0xffffffff;
922 Объявляет — TBitArray<> Arr1Insert3;
923 Вызывает Arr1Insert3.InsertRange(&GrowingTrueInt, 0, NumGrowingTrue)
924 Вызывает Arr1Insert3.CheckInvariants()
925 Вызывает Arr1Insert3.InsertRange(&AllZeroes, 5, 5)
926 Вызывает Arr1Insert3.CheckInvariants()
927 Вызывает CHECK_MESSAGE(TEXT("Insert from uint32 with ReadOffset 0 at middle to nonempty size"), Arr1Insert3.Num() == (NumGrowingTrue + 5))
928 Цикл — for (int n = 0; n < 5; ++n)
930   Вызывает CHECK_MESSAGE(TEXT("Insert from uint32 with ReadOffset 0 at middle to nonempty"), Arr1Insert3[n] == ArrGrowingTrue[n])
932 Цикл — for (int n = 5; n < 10; ++n)
934   Вызывает CHECK_MESSAGE(TEXT("Insert from uint32 with ReadOffset 0 at middle to nonempty"), Arr1Insert3[n] == false)
936 Цикл — for (int n = 10; n < NumGrowingTrue + 5; ++n)
938   Вызывает CHECK_MESSAGE(TEXT("Insert from uint32 with ReadOffset 0 at middle to nonempty"), Arr1Insert3[n] == ArrGrowingTrue[n - 5])
941 Объявляет — TBitArray<> Arr2;
942 Вызывает Arr2.InsertRange(&AllZeroes, 0, 10)
943 Вызывает Arr2.CheckInvariants()
944 Вызывает Arr2.InsertRange(&AllOnes, Arr2.Num(), 10)
945 Вызывает Arr2.CheckInvariants()
946 Цикл — for (int n = 0; n < 20; ++n)
948   Вызывает CHECK_MESSAGE(TEXT("Insert from uint32 with ReadOffset 0 at end, Zeroes, Then Ones"), Arr2[n] == (n >= 10))
951 Объявляет — TBitArray<> Arr2Insert1;
952 Вызывает Arr2Insert1.InsertRange(&AllZeroes, 0, 10)
953 Вызывает Arr2Insert1.CheckInvariants()
954 Вызывает Arr2Insert1.InsertRange(&AllOnes, 0, 10)
955 Вызывает Arr2Insert1.CheckInvariants()
956 Цикл — for (int n = 0; n < 20; ++n)
958   Вызывает CHECK_MESSAGE(TEXT("Insert from uint32 with ReadOffset 0 at beginning, Zeroes, Then Ones"), Arr2Insert1[n] == (n < 10))
960 Объявляет — TBitArray<> Arr2Insert2;
961 Вызывает Arr2Insert2.InsertRange(&AllZeroes, 0, 10)
962 Вызывает Arr2Insert2.CheckInvariants()
963 Вызывает Arr2Insert2.InsertRange(&AllOnes, 5, 10)
964 Вызывает Arr2Insert2.CheckInvariants()
965 Цикл — for (int n = 0; n < 5; ++n)
967   Вызывает CHECK_MESSAGE(TEXT("Insert from uint32 with ReadOffset 0 at middle, Zeroes, Then Ones"), Arr2Insert2[n] == false)
969 Цикл — for (int n = 5; n < 15; ++n)
971   Вызывает CHECK_MESSAGE(TEXT("Insert from uint32 with ReadOffset 0 at middle, Zeroes, Then Ones"), Arr2Insert2[n] == true)
973 Цикл — for (int n = 15; n < 20; ++n)
975   Вызывает CHECK_MESSAGE(TEXT("Insert from uint32 with ReadOffset 0 at middle, Zeroes, Then Ones"), Arr2Insert2[n] == false)
978 Объявляет — TBitArray<> Arr3;
979 Объявляет — uint32 MultipleInts[] = { 0xffff0000, 0x0f0f0f0f };
980 Вызывает Arr3.InsertRange(MultipleInts, 0, 64)
981 Вызывает Arr3.CheckInvariants()
982 Вызывает CHECK_MESSAGE(TEXT("Insert from uint32 with ReadOffset 0 at end, MutlipleInts, size"), Arr3.Num() == 64)
983 Цикл — for (int n = 0; n < 32; ++n)
985   Вызывает Label.Reset()
986   Вызывает CHECK_MESSAGE(Label.Appendf(TEXT("Insert from uint32 with ReadOffset 0 at end, MultipleInts, %d"), n).ToString(), Arr3[n] == (n >= 16))
989 Цикл — for (int n = 32; n < 64; ++n)
991   Вызывает Label.Reset()
992   Вызывает CHECK_MESSAGE(Label.Appendf(TEXT("Insert from uint32 with ReadOffset 0 at end, MultipleInts, %d"), n).ToString(), Arr3[n] == ((n / 4) % 2 == 0))
996 Объявляет — TBitArray<> Arr4;
997 Вызывает Arr4.InsertRange(MultipleInts, 0, 32, 16)
998 Вызывает Arr4.CheckInvariants()
999 Вызывает CHECK_MESSAGE(TEXT("Insert from uint32 with ReadOffset 16 at end, MultipleInts, size"), Arr4.Num() == 32)
1000 Цикл — for (int n = 0; n < 16; ++n)
1002   Вызывает Label.Reset()
1003   Вызывает CHECK_MESSAGE(Label.Appendf(TEXT("Insert from uint32 with ReadOffset 16 at end, MultipleInts, %d"), n).ToString(), Arr4[n] == true)
1006 Цикл — for (int n = 16; n < 32; ++n)
1008   Вызывает Label.Reset()
1009   Вызывает CHECK_MESSAGE(Label.Appendf(TEXT("Insert from uint32 with ReadOffset 16 at end, MultipleInts, %d"), n).ToString(), Arr4[n] == ((n / 4) % 2 == 0))
1013 Объявляет — TBitArray<> Arr5;
1014 Объявляет — uint32 MultipleIntsBackwards[] = { 0x0f0f0f0f, 0xffff0000 };
1015 Вызывает Arr5.InsertRange(MultipleInts, 0, 32, 16)
1016 Вызывает Arr5.CheckInvariants()
1017 Вызывает Arr5.InsertRange(MultipleIntsBackwards, 0, 32, 16)
1018 Вызывает Arr5.CheckInvariants()
1019 Вызывает CHECK_MESSAGE(TEXT("Insert from uint32 with ReadOffset 16 at beginning, MultipleInts, size"), Arr5.Num() == 64)
1020 Цикл — for (int n = 0; n < 16; ++n)
1022   Вызывает Label.Reset()
1023   Вызывает CHECK_MESSAGE(Label.Appendf(TEXT("Insert from uint32 with ReadOffset 16 at beginning, MultipleInts, %d"), n).ToString(), Arr5[n] == ((n / 4) % 2 == 0))
1026 Цикл — for (int n = 16; n < 32; ++n)
1028   Вызывает Label.Reset()
1029   Вызывает CHECK_MESSAGE(Label.Appendf(TEXT("Insert from uint32 with ReadOffset 16 at beginning, MultipleInts, %d"), n).ToString(), Arr5[n] == false)
1032 Цикл — for (int n = 32; n < 48; ++n)
1034   Вызывает Label.Reset()
1035   Вызывает CHECK_MESSAGE(Label.Appendf(TEXT("Insert from uint32 with ReadOffset 16 at beginning, MultipleInts, %d"), n).ToString(), Arr5[n] == true)
1038 Цикл — for (int n = 48; n < 64; ++n)
1040   Вызывает Label.Reset()
1041   Вызывает CHECK_MESSAGE(Label.Appendf(TEXT("Insert from uint32 with ReadOffset 16 at beginning, MultipleInts, %d"), n).ToString(), Arr5[n] == ((n / 4) % 2 == 0))
1048 Объявляет — TBitArray<> Arr;
1049 Вызывает Arr.InsertRange(ArrGrowingTrue, 0, NumGrowingTrue)
1050 Вызывает Arr.CheckInvariants()
1051 Вызывает CHECK_MESSAGE(TEXT("Insert from uint32 with ReadOffset 0 at end from empty"), Arr == ArrGrowingTrue)
1053 Вызывает Arr.InsertRange(ArrGrowingTrue, Arr.Num(), NumGrowingTrue)
1054 Вызывает Arr.CheckInvariants()
1055 Вызывает CHECK_MESSAGE(TEXT("Insert from uint32 with ReadOffset 0 at end to nonempty"), Arr == ArrGrowingTrueTwice)
1057 Объявляет — TBitArray<> Arr1Insert2;
1058 Вызывает Arr1Insert2.InsertRange(ArrGrowingTrue, 0, NumGrowingTrue)
1059 Вызывает Arr1Insert2.CheckInvariants()
1060 Вызывает Arr1Insert2.InsertRange(ArrGrowingTrue, 0, NumGrowingTrue)
1061 Вызывает Arr1Insert2.CheckInvariants()
1062 Вызывает CHECK_MESSAGE(TEXT("Insert from uint32 with ReadOffset 0 at beginning to nonempty"), Arr1Insert2 == ArrGrowingTrueTwice)
1064 Объявляет — TBitArray<> Arr1Insert3;
1065 Вызывает Arr1Insert3.InsertRange(ArrGrowingTrue, 0, NumGrowingTrue)
1066 Вызывает Arr1Insert3.CheckInvariants()
1067 Вызывает Arr1Insert3.InsertRange(ArrFalse, 5, 5)
1068 Вызывает Arr1Insert3.CheckInvariants()
1069 Вызывает CHECK_MESSAGE(TEXT("Insert from uint32 with ReadOffset 0 at middle to nonempty size"), Arr1Insert3.Num() == (NumGrowingTrue + 5))
1070 Цикл — for (int n = 0; n < 5; ++n)
1072   Вызывает CHECK_MESSAGE(TEXT("Insert from uint32 with ReadOffset 0 at middle to nonempty"), Arr1Insert3[n] == ArrGrowingTrue[n])
1074 Цикл — for (int n = 5; n < 10; ++n)
1076   Вызывает CHECK_MESSAGE(TEXT("Insert from uint32 with ReadOffset 0 at middle to nonempty"), Arr1Insert3[n] == false)
1078 Цикл — for (int n = 10; n < NumGrowingTrue + 5; ++n)
1080   Вызывает CHECK_MESSAGE(TEXT("Insert from uint32 with ReadOffset 0 at middle to nonempty"), Arr1Insert3[n] == ArrGrowingTrue[n - 5])
1083 Объявляет — TBitArray<> Arr2;
1084 Вызывает Arr2.InsertRange(ArrFalse, 0, 10)
1085 Вызывает Arr2.CheckInvariants()
1086 Вызывает Arr2.InsertRange(ArrTrue, Arr2.Num(), 10)
1087 Вызывает Arr2.CheckInvariants()
1088 Цикл — for (int n = 0; n < 20; ++n)
1090   Вызывает CHECK_MESSAGE(TEXT("Insert from uint32 with ReadOffset 0 at end, Zeroes, Then Ones"), Arr2[n] == (n >= 10))
1093 Объявляет — TBitArray<> Arr2Insert1;
1094 Вызывает Arr2Insert1.InsertRange(ArrFalse, 0, 10)
1095 Вызывает Arr2Insert1.CheckInvariants()
1096 Вызывает Arr2Insert1.InsertRange(ArrTrue, 0, 10)
1097 Вызывает Arr2Insert1.CheckInvariants()
1098 Цикл — for (int n = 0; n < 20; ++n)
1100   Вызывает CHECK_MESSAGE(TEXT("Insert from uint32 with ReadOffset 0 at beginning, Zeroes, Then Ones"), Arr2Insert1[n] == (n < 10))
1102 Объявляет — TBitArray<> Arr2Insert2;
1103 Вызывает Arr2Insert2.InsertRange(ArrFalse, 0, 10)
1104 Вызывает Arr2Insert2.CheckInvariants()
1105 Вызывает Arr2Insert2.InsertRange(ArrTrue, 5, 10)
1106 Вызывает Arr2Insert2.CheckInvariants()
1107 Цикл — for (int n = 0; n < 5; ++n)
1109   Вызывает CHECK_MESSAGE(TEXT("Insert from uint32 with ReadOffset 0 at middle, Zeroes, Then Ones"), Arr2Insert2[n] == false)
1111 Цикл — for (int n = 5; n < 15; ++n)
1113   Вызывает CHECK_MESSAGE(TEXT("Insert from uint32 with ReadOffset 0 at middle, Zeroes, Then Ones"), Arr2Insert2[n] == true)
1115 Цикл — for (int n = 15; n < 20; ++n)
1117   Вызывает CHECK_MESSAGE(TEXT("Insert from uint32 with ReadOffset 0 at middle, Zeroes, Then Ones"), Arr2Insert2[n] == false)
1120 Объявляет — TBitArray<> Arr3;
1121 Объявляет — uint32 MultipleInts[] = { 0xffff0000, 0x0f0f0f0f };
1122 Объявляет — TBitArray<> ArrMultipleInts;
1123 Вызывает ArrMultipleInts.InsertRange(MultipleInts, 0, 64)
1124 Вызывает ArrMultipleInts.CheckInvariants()
1125 Вызывает Arr3.InsertRange(ArrMultipleInts, 0, 64)
1126 Вызывает Arr3.CheckInvariants()
1127 Вызывает CHECK_MESSAGE(TEXT("Insert from uint32 with ReadOffset 0 at end, MutlipleInts, size"), Arr3 == ArrMultipleInts)
1129 Объявляет — TBitArray<> Arr4;
1130 Вызывает Arr4.InsertRange(ArrMultipleInts, 0, 32, 16)
1131 Вызывает Arr4.CheckInvariants()
1132 Вызывает CHECK_MESSAGE(TEXT("Insert from uint32 with ReadOffset 16 at end, MultipleInts, size"), Arr4.Num() == 32)
1133 Цикл — for (int n = 0; n < 16; ++n)
1135   Вызывает Label.Reset()
1136   Вызывает CHECK_MESSAGE(Label.Appendf(TEXT("Insert from uint32 with ReadOffset 16 at end, MultipleInts, %d"), n).ToString(), Arr4[n] == true)
1139 Цикл — for (int n = 16; n < 32; ++n)
1141   Вызывает Label.Reset()
1142   Вызывает CHECK_MESSAGE(Label.Appendf(TEXT("Insert from uint32 with ReadOffset 16 at end, MultipleInts, %d"), n).ToString(), Arr4[n] == ((n / 4) % 2 == 0))
1146 Объявляет — TBitArray<> Arr5;
1147 Объявляет — uint32 MultipleIntsBackwards[] = { 0x0f0f0f0f, 0xffff0000 };
1148 Объявляет — TBitArray<> ArrMultipleIntsBackwards;
1149 Вызывает ArrMultipleIntsBackwards.InsertRange(MultipleIntsBackwards, 0, 64)
1150 Вызывает ArrMultipleIntsBackwards.CheckInvariants()
1151 Вызывает Arr5.InsertRange(ArrMultipleInts, 0, 32, 16)
1152 Вызывает Arr5.CheckInvariants()
1153 Вызывает Arr5.InsertRange(ArrMultipleIntsBackwards, 0, 32, 16)
1154 Вызывает Arr5.CheckInvariants()
1155 Вызывает CHECK_MESSAGE(TEXT("Insert from uint32 with ReadOffset 16 at beginning, MultipleInts, size"), Arr5.Num() == 64)
1156 Цикл — for (int n = 0; n < 16; ++n)
1158   Вызывает Label.Reset()
1159   Вызывает CHECK_MESSAGE(Label.Appendf(TEXT("Insert from uint32 with ReadOffset 16 at beginning, MultipleInts, %d"), n).ToString(), Arr5[n] == ((n / 4) % 2 == 0))
1162 Цикл — for (int n = 16; n < 32; ++n)
1164   Вызывает Label.Reset()
1165   Вызывает CHECK_MESSAGE(Label.Appendf(TEXT("Insert from uint32 with ReadOffset 16 at beginning, MultipleInts, %d"), n).ToString(), Arr5[n] == false)
1168 Цикл — for (int n = 32; n < 48; ++n)
1170   Вызывает Label.Reset()
1171   Вызывает CHECK_MESSAGE(Label.Appendf(TEXT("Insert from uint32 with ReadOffset 16 at beginning, MultipleInts, %d"), n).ToString(), Arr5[n] == true)
1174 Цикл — for (int n = 48; n < 64; ++n)
1176   Вызывает Label.Reset()
1177   Вызывает CHECK_MESSAGE(Label.Appendf(TEXT("Insert from uint32 with ReadOffset 16 at beginning, MultipleInts, %d"), n).ToString(), Arr5[n] == ((n / 4) % 2 == 0))
```

<a id="sym-1234359"></a>

## FBitArrayTest::TestSetRange

Source/Runtime/Core/Tests/Containers/BitArrayTests.cpp, строка 1183 · function

```
void FBitArrayTest::TestSetRange()
```

AST · строки 1183–1306

```
1187 Объявляет — constexpr int MaxDataLength = 20;
1188 Объявляет — TCHAR OnesExpectedText[MaxDataLength * NumBitsPerDWORD];
1189 Объявляет — TCHAR ZeroesExpectedText[MaxDataLength * NumBitsPerDWORD];
1190 Объявляет — TCHAR ZeroesText[MaxDataLength * NumBitsPerDWORD];
1191 Объявляет — TCHAR OnesText[MaxDataLength * NumBitsPerDWORD];
1192 Объявляет — constexpr int UnderflowTestBits = NumBitsPerDWORD;
1193 Объявляет — constexpr int OverflowTestBits = NumBitsPerDWORD;
1195 Объявляет — int32 BitWidths[] = { 1,2,3,4,15,16,17,31,32,33,63,64,5 * 32 - 1,5 * 32,5 * 32 + 1,5 * 32 + 3,5 * 32 + 4,5 * 32 + 5,5 * 32 + 15,5 * 32 + 16,5 * 32 + 17 };
1196 Перебор — for (int32 BitWidth : BitWidths)
1198   Объявляет — int32 WriteIndexes[] = { 0,1,2,3,4,7,8,9,15,16,17,23,24,25,31,32,33,47,48,49,63,64,65,5 * 32 - 1,5 * 32,5 * 32 + 1,5 * 32 + 15 };
1199   Перебор — for (int32 WriteOffset : WriteIndexes)
1201     Объявляет — TBitArray<> ArrZeroes(false, MaxDataLength * NumBitsPerDWORD);
1202     Объявляет — TBitArray<> ArrOnes(true, MaxDataLength * NumBitsPerDWORD);
1204     Вызывает ArrZeroes.SetRange(WriteOffset, BitWidth, true)
1205     Вызывает ArrZeroes.CheckInvariants()
1206     Вызывает ArrOnes.SetRange(WriteOffset, BitWidth, false)
1207     Вызывает ArrOnes.CheckInvariants()
1209     Объявляет — bool bOnesMatchesExpected = true;
1210     Объявляет — bool bZeroesMatchesExpected = true;
1212     Объявляет — int UnderflowTestStart = WriteOffset > UnderflowTestBits ? WriteOffset - UnderflowTestBits : 0;
1213     Объявляет — int VerifyEnd = WriteOffset + BitWidth + OverflowTestBits;
1214     Объявляет — int DisplayIndex = 0;
1215     Цикл — for (int ResultIndex = UnderflowTestStart; ResultIndex < VerifyEnd; ++ResultIndex, ++DisplayIndex)
1217       Объявляет — bool ZeroesExpectedValue, OnesExpectedValue;
1218       Если (ResultIndex < WriteOffset || WriteOffset + BitWidth <= ResultIndex)
1220         Записывает в ZeroesExpectedValue значение false
1221         Записывает в OnesExpectedValue значение true
1223       Иначе
1225         Записывает в ZeroesExpectedValue значение true
1226         Записывает в OnesExpectedValue значение false
1228       Объявляет — bool ZeroesValue = ArrZeroes[ResultIndex];
1229       Объявляет — bool OnesValue = ArrOnes[ResultIndex];
1230       Записывает в bOnesMatchesExpected значение bOnesMatchesExpected & (OnesValue == OnesExpectedValue)
1231       Записывает в bZeroesMatchesExpected значение bZeroesMatchesExpected & (ZeroesValue == ZeroesExpectedValue)
1232       Записывает в OnesExpectedText[DisplayIndex] значение OnesExpectedValue ? TEXT('1') : TEXT('0')
1233       Записывает в OnesText[DisplayIndex] значение OnesValue ? TEXT('1') : TEXT('0')
1234       Записывает в ZeroesExpectedText[DisplayIndex] значение ZeroesExpectedValue ? TEXT('1') : TEXT('0')
1235       Записывает в ZeroesText[DisplayIndex] значение ZeroesValue ? TEXT('1') : TEXT('0')
1237     Записывает в OnesExpectedText[DisplayIndex] значение TEXT('\0')
1238     Записывает в OnesText[DisplayIndex] значение TEXT('\0')
1239     Записывает в ZeroesExpectedText[DisplayIndex] значение TEXT('\0')
1240     Записывает в ZeroesText[DisplayIndex] значение TEXT('\0')
1241     Если (!bOnesMatchesExpected)
1243       Вызывает CHECK_MESSAGE(FString::Printf(TEXT("SetRange bool BitWidth=%d WriteOffset=%d, Ones\nExpected=%s\nActual  =%s"), BitWidth, WriteOffset, OnesExpectedText, OnesText), bOnesMatchesExpected)
1246     Иначе
1246       Если (!bZeroesMatchesExpected)
1248         Вызывает CHECK_MESSAGE(FString::Printf(TEXT("SetRange bool BitWidth=%d WriteOffset=%d, Zeroes\nExpected=%s\nActual  =%s"), BitWidth, WriteOffset, ZeroesExpectedText, ZeroesText), bZeroesMatchesExpected)
1258 Объявляет — uint32 ZeroesInt = 0;
1259 Объявляет — uint32 OnesInt = MAX_uint32;
1260 Объявляет — TBitArray<> ArrZeroes(false, NumBitsPerDWORD);
1261 Объявляет — TBitArray<> ArrOnes(true, NumBitsPerDWORD);
1262 Объявляет — TBitArray<> ArrRefZeroes(false, NumBitsPerDWORD);
1263 Объявляет — TBitArray<> ArrRefOnes(true, NumBitsPerDWORD);
1265 Вызывает ArrZeroes.SetRangeFromRange(0, 10, &OnesInt, 0)
1266 Вызывает ArrZeroes.CheckInvariants()
1267 Вызывает ArrZeroes.SetRangeFromRange(10, 10, &OnesInt, 10)
1268 Вызывает ArrZeroes.CheckInvariants()
1269 Вызывает ArrZeroes.SetRangeFromRange(20, 12, &OnesInt, 20)
1270 Вызывает ArrZeroes.CheckInvariants()
1271 Вызывает ArrOnes.SetRangeFromRange(0, 10, &ZeroesInt, 0)
1272 Вызывает ArrOnes.CheckInvariants()
1273 Вызывает ArrOnes.SetRangeFromRange(10, 10, &ZeroesInt, 10)
1274 Вызывает ArrOnes.CheckInvariants()
1275 Вызывает ArrOnes.SetRangeFromRange(20, 12, &ZeroesInt, 20)
1276 Вызывает ArrOnes.CheckInvariants()
1278 Вызывает CHECK_MESSAGE(TEXT("SetRangeFromRange Zeroes"), ArrZeroes == ArrRefOnes)
1279 Вызывает CHECK_MESSAGE(TEXT("SetRangeFromRange Ones"), ArrOnes == ArrRefZeroes)
1285 Объявляет — TBitArray<> ArrZeroes(false, NumBitsPerDWORD);
1286 Объявляет — TBitArray<> ArrOnes(true, NumBitsPerDWORD);
1287 Объявляет — TBitArray<> ArrRefZeroes(false, NumBitsPerDWORD);
1288 Объявляет — TBitArray<> ArrRefOnes(true, NumBitsPerDWORD);
1290 Вызывает ArrZeroes.SetRangeFromRange(0, 10, ArrRefOnes, 0)
1291 Вызывает ArrZeroes.CheckInvariants()
1292 Вызывает ArrZeroes.SetRangeFromRange(10, 10, ArrRefOnes, 10)
1293 Вызывает ArrZeroes.CheckInvariants()
1294 Вызывает ArrZeroes.SetRangeFromRange(20, 12, ArrRefOnes, 20)
1295 Вызывает ArrZeroes.CheckInvariants()
1296 Вызывает ArrOnes.SetRangeFromRange(0, 10, ArrRefZeroes, 0)
1297 Вызывает ArrOnes.CheckInvariants()
1298 Вызывает ArrOnes.SetRangeFromRange(10, 10, ArrRefZeroes, 10)
1299 Вызывает ArrOnes.CheckInvariants()
1300 Вызывает ArrOnes.SetRangeFromRange(20, 12, ArrRefZeroes, 20)
1301 Вызывает ArrOnes.CheckInvariants()
1303 Вызывает CHECK_MESSAGE(TEXT("SetRange bitarray Zeroes"), ArrZeroes == ArrRefOnes)
1304 Вызывает CHECK_MESSAGE(TEXT("SetRange bitarray Ones"), ArrOnes == ArrRefZeroes)
```

<a id="sym-1234360"></a>

## FBitArrayTest::TestGetRange

Source/Runtime/Core/Tests/Containers/BitArrayTests.cpp, строка 1308 · function

```
void FBitArrayTest::TestGetRange()
```

AST · строки 1308–1327

```
1311 Объявляет — uint32 ZeroesIntRef = 0;
1312 Объявляет — uint32 OnesIntRef = MAX_uint32;
1313 Объявляет — uint32 ZeroesInt = 0;
1314 Объявляет — uint32 OnesInt = MAX_uint32;
1315 Объявляет — TBitArray<> ArrZeroes(false, NumBitsPerDWORD);
1316 Объявляет — TBitArray<> ArrOnes(true, NumBitsPerDWORD);
1318 Вызывает ArrOnes.GetRange(0, 10, &ZeroesInt, 0)
1319 Вызывает ArrOnes.GetRange(10, 10, &ZeroesInt, 10)
1320 Вызывает ArrOnes.GetRange(20, 12, &ZeroesInt, 20)
1321 Вызывает ArrZeroes.GetRange(0, 10, &OnesInt, 0)
1322 Вызывает ArrZeroes.GetRange(10, 10, &OnesInt, 10)
1323 Вызывает ArrZeroes.GetRange(20, 12, &OnesInt, 20)
1325 Вызывает CHECK_MESSAGE(TEXT("GetRange Zeroes"), ZeroesInt == OnesIntRef)
1326 Вызывает CHECK_MESSAGE(TEXT("GetRange Ones"), OnesInt == ZeroesIntRef)
```

<a id="sym-1234361"></a>

## FBitArrayTest::TestEmpty

Source/Runtime/Core/Tests/Containers/BitArrayTests.cpp, строка 1329 · function

```
void FBitArrayTest::TestEmpty()
```

AST · строки 1329–1356

```
1331 Объявляет — TBitArray<FDefaultAllocator> Arr;
1332 Вызывает Arr.Add(true, 10)
1333 Вызывает Arr.CheckInvariants()
1334 Вызывает Arr.Empty()
1335 Вызывает Arr.CheckInvariants()
1336 Вызывает CHECK_MESSAGE(TEXT("Empty with no arguments sets num to 0"), Arr.Num() == 0)
1337 Вызывает CHECK_MESSAGE(TEXT("Empty with no arguments sets max to 0"), Arr.Max() == 0)
1339 Объявляет — TBitArray<FDefaultAllocator> Arr2;
1340 Вызывает Arr2.Add(true, 10)
1341 Вызывает Arr2.CheckInvariants()
1342 Вызывает Arr2.Empty(5)
1343 Вызывает Arr2.CheckInvariants()
1344 Вызывает CHECK_MESSAGE(TEXT("Empty with an arguments sets num to 0"), Arr2.Num() == 0)
1345 Вызывает CHECK_MESSAGE(TEXT("Empty with an argument sets max to rounded up input"), Arr2.Max() == NumBitsPerDWORD)
1347 Объявляет — TBitArray<TInlineAllocator<4>> Arr3;
1348 Объявляет — int32 InitialMax = Arr3.Max();
1349 Вызывает Arr3.Add(true, NumBitsPerDWORD * 8)
1350 Вызывает Arr3.CheckInvariants()
1351 Вызывает Arr3.Empty(0)
1352 Вызывает Arr3.CheckInvariants()
1353 Вызывает CHECK_MESSAGE(TEXT("Empty from a dynamic allocation with an inline allocator sets num to 0"), Arr3.Num() == 0)
1354 Вызывает CHECK_MESSAGE(TEXT("Empty from a dynamic allocation with an inline allocator sets max back to the size of the inline allocation"), Arr3.Max() == InitialMax)
```

<a id="sym-1234362"></a>

## FBitArrayTest::TestReserve

Source/Runtime/Core/Tests/Containers/BitArrayTests.cpp, строка 1358 · function

```
void FBitArrayTest::TestReserve()
```

AST · строки 1358–1372

```
1360 Объявляет — TBitArray<FDefaultAllocator> Arr;
1361 Вызывает Arr.Reserve(NumBitsPerDWORD + NumBitsPerDWORD / 2)
1362 Вызывает Arr.CheckInvariants()
1363 Вызывает CHECK_MESSAGE(TEXT("Reserve from empty does not change num"), Arr.Num() == 0)
1364 Вызывает CHECK_MESSAGE(TEXT("Reserve from empty sets max to rounded up request"), Arr.Max() >= (NumBitsPerDWORD * 2))
1366 Объявляет — TBitArray<FDefaultAllocator> Arr2Ref(true, NumBitsPerDWORD);
1367 Объявляет — TBitArray<FDefaultAllocator> Arr2(true, NumBitsPerDWORD);
1368 Вызывает Arr2.Reserve(NumBitsPerDWORD + NumBitsPerDWORD / 2)
1369 Вызывает Arr2.CheckInvariants()
1370 Вызывает CHECK_MESSAGE(TEXT("Reserve from filled does not size or elements"), Arr2 == Arr2Ref)
1371 Вызывает CHECK_MESSAGE(TEXT("Reserve from filled sets max to rounded up request"), Arr.Max() >= (NumBitsPerDWORD * 2))
```

<a id="sym-1234363"></a>

## FBitArrayTest::TestReset

Source/Runtime/Core/Tests/Containers/BitArrayTests.cpp, строка 1374 · function

```
void FBitArrayTest::TestReset()
```

AST · строки 1374–1387

```
1376 Объявляет — TBitArray<FDefaultAllocator> Arr;
1377 Вызывает Arr.Reset()
1378 Вызывает Arr.CheckInvariants()
1379 Вызывает CHECK_MESSAGE(TEXT("Reset from empty keeps num at 0"), Arr.Num() == 0)
1380 Вызывает CHECK_MESSAGE(TEXT("Reserve from empty keeps max at 0"), Arr.Max() == 0)
1382 Объявляет — TBitArray<FDefaultAllocator> Arr2(true, NumBitsPerDWORD);
1383 Вызывает Arr2.Reset()
1384 Вызывает Arr2.CheckInvariants()
1385 Вызывает CHECK_MESSAGE(TEXT("Reset from filled sets num to 0"), Arr2.Num() == 0)
1386 Вызывает CHECK_MESSAGE(TEXT("Reset from filled sets not change max"), Arr2.Max() == NumBitsPerDWORD)
```

<a id="sym-1234364"></a>

## FBitArrayTest::TestInitAndSetNumUninitialized

Source/Runtime/Core/Tests/Containers/BitArrayTests.cpp, строка 1389 · function

```
void FBitArrayTest::TestInitAndSetNumUninitialized()
```

AST · строки 1389–1521

```
1393 Объявляет — TBitArray<FDefaultAllocator> Arr;
1394 Вызывает Arr.SetNumUninitialized(0)
1395 Вызывает Arr.CheckInvariants()
1396 Вызывает CHECK_MESSAGE(TEXT("SetNumUninitialized 0 from empty keeps num at 0"), Arr.Num() == 0)
1397 Вызывает CHECK_MESSAGE(TEXT("SetNumUninitialized 0 from empty keeps max at 0"), Arr.Max() == 0)
1399 Объявляет — TBitArray<FDefaultAllocator> Arr2(true, NumBitsPerDWORD);
1400 Вызывает Arr2.SetNumUninitialized(0)
1401 Вызывает Arr2.CheckInvariants()
1402 Вызывает CHECK_MESSAGE(TEXT("SetNumUninitialized 0 from filled sets num to 0"), Arr2.Num() == 0)
1403 Вызывает CHECK_MESSAGE(TEXT("SetNumUninitialized 0 from filled does not change max"), Arr2.Max() == NumBitsPerDWORD)
1405 Объявляет — TBitArray<FDefaultAllocator> Arr3;
1406 Вызывает Arr3.SetNumUninitialized(20)
1407 Вызывает Arr3.CheckInvariants()
1408 Вызывает CHECK_MESSAGE(TEXT("SetNumUninitialized 20 from empty sets num at 20"), Arr3.Num() == 20)
1410 Вызывает CHECK_MESSAGE(TEXT("SetNumUninitialized 20 sets max at rounded up"), (Arr3.Max() >= NumBitsPerDWORD) && ((Arr3.Max() % NumBitsPerDWORD) == 0))
1412 Объявляет — TBitArray<FDefaultAllocator> Arr4Ones(true, NumBitsPerDWORD);
1413 Вызывает Arr4Ones.SetNumUninitialized(NumBitsPerDWORD + NumBitsPerDWORD / 2)
1414 Вызывает Arr4Ones.CheckInvariants()
1415 Вызывает CHECK_MESSAGE(TEXT("SetNumUninitialized to a higher number sets num to the higher number"), Arr4Ones.Num() == (NumBitsPerDWORD + NumBitsPerDWORD / 2))
1418 Вызывает CHECK_MESSAGE(TEXT("SetNumUninitialized to a higher number sets max to rounded up"), (Arr4Ones.Max() >= NumBitsPerDWORD * 2) && ((Arr4Ones.Max() % NumBitsPerDWORD) == 0))
1420 Цикл — for (int n = 0; n < NumBitsPerDWORD; ++n)
1422   Вызывает CHECK_MESSAGE(TEXT("SetNumUninitialized to a higher number keeps the old elements - ones"), Arr4Ones[n] == true)
1424 Объявляет — TBitArray<FDefaultAllocator> Arr4Zeroes(false, NumBitsPerDWORD);
1425 Вызывает Arr4Zeroes.SetNumUninitialized(NumBitsPerDWORD + NumBitsPerDWORD / 2)
1426 Вызывает Arr4Zeroes.CheckInvariants()
1427 Цикл — for (int n = 0; n < NumBitsPerDWORD; ++n)
1429   Вызывает CHECK_MESSAGE(TEXT("SetNumUninitialized to a higher number keeps the old elements - zeroes"), Arr4Zeroes[n] == false)
1432 Объявляет — TBitArray<FDefaultAllocator> Arr5Ones(true, NumBitsPerDWORD * 2);
1433 Вызывает Arr5Ones.SetNumUninitialized(NumBitsPerDWORD / 2)
1434 Вызывает Arr5Ones.CheckInvariants()
1435 Вызывает CHECK_MESSAGE(TEXT("SetNumUninitialized to a lower number sets num to the lowernumber"), Arr5Ones.Num() == NumBitsPerDWORD / 2)
1436 Вызывает CHECK_MESSAGE(TEXT("SetNumUninitialized to a lower number does not change max"), Arr5Ones.Max() == NumBitsPerDWORD * 2)
1437 Цикл — for (int n = 0; n < NumBitsPerDWORD / 2; ++n)
1439   Вызывает CHECK_MESSAGE(TEXT("SetNumUninitialized to a lower number keeps the old elements below the lower number - ones"), Arr5Ones[n] == true)
1442 Объявляет — TBitArray<FDefaultAllocator> Arr5Zeroes(false, NumBitsPerDWORD * 2);
1443 Вызывает Arr5Zeroes.SetNumUninitialized(NumBitsPerDWORD / 2)
1444 Вызывает Arr5Zeroes.CheckInvariants()
1445 Цикл — for (int n = 0; n < NumBitsPerDWORD / 2; ++n)
1447   Вызывает CHECK_MESSAGE(TEXT("SetNumUninitialized to a lower number keeps the old elements below the lower number - zeroes"), Arr5Zeroes[n] == false)
1454 Объявляет — TBitArray<FDefaultAllocator> Arr;
1455 Вызывает Arr.Init(true, 0)
1456 Вызывает Arr.CheckInvariants()
1457 Вызывает CHECK_MESSAGE(TEXT("Init 0 from empty keeps num at 0"), Arr.Num() == 0)
1458 Вызывает CHECK_MESSAGE(TEXT("Init 0 from empty keeps max at 0"), Arr.Max() == 0)
1460 Объявляет — TBitArray<FDefaultAllocator> Arr2(true, NumBitsPerDWORD);
1461 Вызывает Arr2.Init(true, 0)
1462 Вызывает Arr2.CheckInvariants()
1463 Вызывает CHECK_MESSAGE(TEXT("Init 0 from filled sets num to 0"), Arr2.Num() == 0)
1464 Вызывает CHECK_MESSAGE(TEXT("Init 0 from filled does not change max"), Arr2.Max() == NumBitsPerDWORD)
1466 Объявляет — TBitArray<FDefaultAllocator> Arr3True;
1467 Объявляет — TBitArray<FDefaultAllocator> Arr3False;
1468 Объявляет — TBitArray<FDefaultAllocator> Arr3TrueRef(true, 20);
1469 Объявляет — TBitArray<FDefaultAllocator> Arr3FalseRef(false, 20);
1470 Вызывает Arr3True.Init(true, 20)
1471 Вызывает Arr3True.CheckInvariants()
1472 Вызывает CHECK_MESSAGE(TEXT("Init true 20 from empty sets size and elements"), Arr3True == Arr3TrueRef)
1473 Вызывает CHECK_MESSAGE(TEXT("Init true 20 sets max at rounded up"), Arr3True.Max() == NumBitsPerDWORD)
1474 Вызывает Arr3False.Init(false, 20)
1475 Вызывает Arr3False.CheckInvariants()
1476 Вызывает CHECK_MESSAGE(TEXT("Init false 20 from empty sets size and elements"), Arr3False == Arr3FalseRef)
1477 Вызывает CHECK_MESSAGE(TEXT("Init false 20 sets max at rounded up"), Arr3False.Max() == NumBitsPerDWORD)
1479 Объявляет — TBitArray<FDefaultAllocator> Arr4Ones(true, NumBitsPerDWORD);
1480 Вызывает Arr4Ones.Init(false, NumBitsPerDWORD + NumBitsPerDWORD / 2)
1481 Вызывает Arr4Ones.CheckInvariants()
1482 Вызывает CHECK_MESSAGE(TEXT("Init false to a higher number sets num to the higher number"), Arr4Ones.Num() == (NumBitsPerDWORD + NumBitsPerDWORD / 2))
1484 Вызывает CHECK_MESSAGE(TEXT("Init false to a higher number sets max to rounded up"), Arr4Ones.Max() == NumBitsPerDWORD * 2)
1486 Цикл — for (int n = 0; n < Arr4Ones.Num(); ++n)
1488   Вызывает CHECK_MESSAGE(TEXT("Init false to a higher number overwrites all elements"), Arr4Ones[n] == false)
1490 Объявляет — TBitArray<FDefaultAllocator> Arr4Zeroes(false, NumBitsPerDWORD);
1491 Вызывает Arr4Zeroes.Init(true, NumBitsPerDWORD + NumBitsPerDWORD / 2)
1492 Вызывает Arr4Zeroes.CheckInvariants()
1493 Вызывает CHECK_MESSAGE(TEXT("Init true to a higher number sets num to the higher number"), Arr4Zeroes.Num() == NumBitsPerDWORD + NumBitsPerDWORD / 2)
1495 Вызывает CHECK_MESSAGE(TEXT("Init true to a higher number sets max to rounded up"), Arr4Zeroes.Max() == NumBitsPerDWORD * 2)
1497 Цикл — for (int n = 0; n < Arr4Zeroes.Num(); ++n)
1499   Вызывает CHECK_MESSAGE(TEXT("Init true to a higher number overwrites all elements"), Arr4Zeroes[n] == true)
1502 Объявляет — TBitArray<FDefaultAllocator> Arr5Ones(true, NumBitsPerDWORD * 2);
1503 Вызывает Arr5Ones.Init(false, NumBitsPerDWORD / 2)
1504 Вызывает Arr5Ones.CheckInvariants()
1505 Вызывает CHECK_MESSAGE(TEXT("Init false to a lower number sets num to the lowernumber"), Arr5Ones.Num() == NumBitsPerDWORD / 2)
1506 Вызывает CHECK_MESSAGE(TEXT("Init false to a lower number does not change max"), Arr5Ones.Max() == NumBitsPerDWORD * 2)
1507 Цикл — for (int n = 0; n < Arr5Ones.Num(); ++n)
1509   Вызывает CHECK_MESSAGE(TEXT("Init false to a lower number overwrites all elements"), Arr5Ones[n] == false)
1511 Объявляет — TBitArray<FDefaultAllocator> Arr5Zeroes(false, NumBitsPerDWORD * 2);
1512 Вызывает Arr5Zeroes.Init(true, NumBitsPerDWORD / 2)
1513 Вызывает Arr5Zeroes.CheckInvariants()
1514 Вызывает CHECK_MESSAGE(TEXT("Init true to a lower number sets num to the lowernumber"), Arr5Zeroes.Num() == NumBitsPerDWORD / 2)
1515 Вызывает CHECK_MESSAGE(TEXT("Init true to a lower number does not change max"), Arr5Zeroes.Max() == NumBitsPerDWORD * 2)
1516 Цикл — for (int n = 0; n < Arr5Zeroes.Num(); ++n)
1518   Вызывает CHECK_MESSAGE(TEXT("Init true to a lower number overwrites all elements"), Arr5Zeroes[n] == true)
```

<a id="sym-1234365"></a>

## REQUIRE

Source/Runtime/Core/Tests/Containers/BitArrayTests.cpp, строка 1540 · prototype

```
REQUIRE(bConstructed)
```

[Одноимённые определения макроса](macros.md#macro-1728)

Употребления имени в той же области · [строка 92](symbols-1236.md#sym-1235428) · [строка 353](symbols-1237.md#sym-1236106) · [строка 47](symbols-1237.md#sym-1236319) · [строка 518](symbols-1237.md#sym-1236498)

<a id="sym-1234366"></a>

## TestEqualityOperator

Source/Runtime/Core/Tests/Containers/BitArrayTests.cpp, строка 1542 · prototype

```
Instance. TestEqualityOperator()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234367"></a>

## TestOtherConstructorAndAssignment

Source/Runtime/Core/Tests/Containers/BitArrayTests.cpp, строка 1543 · prototype

```
Instance. TestOtherConstructorAndAssignment()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234368"></a>

## TestLessThan

Source/Runtime/Core/Tests/Containers/BitArrayTests.cpp, строка 1544 · prototype

```
Instance. TestLessThan()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234369"></a>

## TestRemoveAt

Source/Runtime/Core/Tests/Containers/BitArrayTests.cpp, строка 1545 · prototype

```
Instance. TestRemoveAt()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234370"></a>

## TestRemoveAtSwap

Source/Runtime/Core/Tests/Containers/BitArrayTests.cpp, строка 1546 · prototype

```
Instance. TestRemoveAtSwap()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234371"></a>

## TestSerialize

Source/Runtime/Core/Tests/Containers/BitArrayTests.cpp, строка 1547 · prototype

```
Instance. TestSerialize()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234372"></a>

## TestAdd

Source/Runtime/Core/Tests/Containers/BitArrayTests.cpp, строка 1548 · prototype

```
Instance. TestAdd()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234373"></a>

## TestAddFromRange

Source/Runtime/Core/Tests/Containers/BitArrayTests.cpp, строка 1549 · prototype

```
Instance. TestAddFromRange()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234374"></a>

## TestInsert

Source/Runtime/Core/Tests/Containers/BitArrayTests.cpp, строка 1550 · prototype

```
Instance. TestInsert()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234375"></a>

## TestInsertFromRange

Source/Runtime/Core/Tests/Containers/BitArrayTests.cpp, строка 1551 · prototype

```
Instance. TestInsertFromRange()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234376"></a>

## TestSetRange

Source/Runtime/Core/Tests/Containers/BitArrayTests.cpp, строка 1552 · prototype

```
Instance. TestSetRange()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234377"></a>

## TestGetRange

Source/Runtime/Core/Tests/Containers/BitArrayTests.cpp, строка 1553 · prototype

```
Instance. TestGetRange()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234378"></a>

## TestEmpty

Source/Runtime/Core/Tests/Containers/BitArrayTests.cpp, строка 1554 · prototype

```
Instance. TestEmpty()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234379"></a>

## TestReserve

Source/Runtime/Core/Tests/Containers/BitArrayTests.cpp, строка 1555 · prototype

```
Instance. TestReserve()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234380"></a>

## TestReset

Source/Runtime/Core/Tests/Containers/BitArrayTests.cpp, строка 1556 · prototype

```
Instance. TestReset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234381"></a>

## TestInitAndSetNumUninitialized

Source/Runtime/Core/Tests/Containers/BitArrayTests.cpp, строка 1557 · prototype

```
Instance. TestInitAndSetNumUninitialized()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234382"></a>

## Add

Source/Runtime/Core/Tests/Containers/BitArrayTests.cpp, строка 1567 · prototype

```
Bits. Add(bBit)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234383"></a>

## FBackwards::FBackwards

Source/Runtime/Core/Tests/Containers/BitArrayTests.cpp, строка 1583 · function

```
FBackwards::FBackwards(TBitArray<> & Obj)
```

AST · строки 1583–1583

```
1583 Инициализирует — : Obj(Obj)
1583 Пустое тело функции.
```

<a id="sym-1234384"></a>

## FBackwards::begin

Source/Runtime/Core/Tests/Containers/BitArrayTests.cpp, строка 1584 · function

```
auto FBackwards::begin()
```

Возвращает результат Obj.rbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1584–1584

```
1584 Возвращает Obj.rbegin()
```

<a id="sym-1234385"></a>

## FBackwards::end

Source/Runtime/Core/Tests/Containers/BitArrayTests.cpp, строка 1585 · function

```
auto FBackwards::end()
```

Возвращает результат Obj.rend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1585–1585

```
1585 Возвращает Obj.rend()
```

<a id="sym-1234386"></a>

## Add

Source/Runtime/Core/Tests/Containers/BitArrayTests.cpp, строка 1593 · prototype

```
Bits. Add(bBit)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234387"></a>

## CheckInvariants

Source/Runtime/Core/Tests/Containers/BitArrayTests.cpp, строка 1614 · prototype

```
Empty. CheckInvariants()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234388"></a>

## CheckInvariants

Source/Runtime/Core/Tests/Containers/BitArrayTests.cpp, строка 1617 · prototype

```
Partial. CheckInvariants()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234389"></a>

## CheckInvariants

Source/Runtime/Core/Tests/Containers/BitArrayTests.cpp, строка 1620 · prototype

```
Full. CheckInvariants()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234390"></a>

## CheckInvariants

Source/Runtime/Core/Tests/Containers/BitArrayTests.cpp, строка 1628 · prototype

```
Temp. CheckInvariants()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234391"></a>

## CheckInvariants

Source/Runtime/Core/Tests/Containers/BitArrayTests.cpp, строка 1631 · prototype

```
Temp. CheckInvariants()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234392"></a>

## CheckInvariants

Source/Runtime/Core/Tests/Containers/BitArrayTests.cpp, строка 1634 · prototype

```
Temp. CheckInvariants()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234393"></a>

## CheckInvariants

Source/Runtime/Core/Tests/Containers/BitArrayTests.cpp, строка 1637 · prototype

```
Temp. CheckInvariants()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234394"></a>

## CheckInvariants

Source/Runtime/Core/Tests/Containers/BitArrayTests.cpp, строка 1640 · prototype

```
Temp. CheckInvariants()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234395"></a>

## CheckInvariants

Source/Runtime/Core/Tests/Containers/BitArrayTests.cpp, строка 1649 · prototype

```
Temp. CheckInvariants()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234396"></a>

## CheckInvariants

Source/Runtime/Core/Tests/Containers/BitArrayTests.cpp, строка 1652 · prototype

```
Temp. CheckInvariants()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234397"></a>

## CheckInvariants

Source/Runtime/Core/Tests/Containers/BitArrayTests.cpp, строка 1655 · prototype

```
Temp. CheckInvariants()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234398"></a>

## CheckInvariants

Source/Runtime/Core/Tests/Containers/BitArrayTests.cpp, строка 1658 · prototype

```
Temp. CheckInvariants()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234399"></a>

## CheckInvariants

Source/Runtime/Core/Tests/Containers/BitArrayTests.cpp, строка 1667 · prototype

```
Temp. CheckInvariants()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234400"></a>

## CheckInvariants

Source/Runtime/Core/Tests/Containers/BitArrayTests.cpp, строка 1670 · prototype

```
Temp. CheckInvariants()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234401"></a>

## CheckInvariants

Source/Runtime/Core/Tests/Containers/BitArrayTests.cpp, строка 1673 · prototype

```
Temp. CheckInvariants()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234402"></a>

## CheckInvariants

Source/Runtime/Core/Tests/Containers/BitArrayTests.cpp, строка 1676 · prototype

```
Temp. CheckInvariants()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234403"></a>

## CheckInvariants

Source/Runtime/Core/Tests/Containers/BitArrayTests.cpp, строка 1683 · prototype

```
Temp. CheckInvariants()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234404"></a>

## CheckInvariants

Source/Runtime/Core/Tests/Containers/BitArrayTests.cpp, строка 1687 · prototype

```
Temp. CheckInvariants()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234405"></a>

## CheckInvariants

Source/Runtime/Core/Tests/Containers/BitArrayTests.cpp, строка 1691 · prototype

```
Temp. CheckInvariants()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234406"></a>

## BitwiseNOT

Source/Runtime/Core/Tests/Containers/BitArrayTests.cpp, строка 1788 · prototype

```
Result. BitwiseNOT()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234407"></a>

## __anon81f7b6990102

Source/Runtime/Core/Tests/Containers/BitArrayTests.cpp, строка 1819 · function

```
__anon81f7b6990102(const TCHAR* Description, TArrayView<const FTestInput> Tests, TArrayView<const FTestResult> Results, BinaryCallable BinaryOp)
```

Лямбда AST · строки 1819–1839

```
1818 Захват лямбды — []
1820 Вызывает check(Tests.Num() == Results.Num())
1821 Цикл — for (int32 Index = 0; Index < Tests.Num(); ++Index)
1823   Объявляет — FTestInput Test = Tests[Index];
1824   Объявляет — FTestResult TestResult = Results[Index];
1826   Объявляет — const TBitArray<> InputA = ConstructBitArray(Test.InputA);
1827   Объявляет — const TBitArray<> InputB = ConstructBitArray(Test.InputB);
1828   Объявляет — const TBitArray<> Expected = ConstructBitArray(TestResult.Expected);
1830   Объявляет — TBitArray<> Result = BinaryOp(InputA, InputB);
1832   Вызывает CHECK_MESSAGE(FString::Printf(TEXT("%s: Unexpected result for source %hs & %hs. Expected: %hs, Actual: %s"), Description, Test.InputA, Test.InputB, TestResult.Expected, *BitArrayToString(Result)), !(Result != Expected))
1835   Записывает в Result значение BinaryOp(InputB, InputA)
1836   Вызывает CHECK_MESSAGE(FString::Printf(TEXT("%s: Unexpected result for source %hs & %hs. Expected: %hs, Actual: %s"), Description, Test.InputB, Test.InputA, TestResult.Expected, *BitArrayToString(Result)), !(Result != Expected))
```

<a id="sym-1234408"></a>

## __anon81f7b6990202

Source/Runtime/Core/Tests/Containers/BitArrayTests.cpp, строка 1842 · function

```
__anon81f7b6990202(const TCHAR* Description, TArrayView<const FTestInput> Tests, TArrayView<const FTestResult> Results, MutatingCallable MutatingOp)
```

Лямбда AST · строки 1842–1857

```
1841 Захват лямбды — []
1843 Цикл — for (int32 Index = 0; Index < Tests.Num(); ++Index)
1845   Объявляет — FTestInput Test = Tests[Index];
1846   Объявляет — FTestResult TestResult = Results[Index];
1848   Объявляет — const TBitArray<> InputA = ConstructBitArray(Test.InputA);
1849   Объявляет — const TBitArray<> InputB = ConstructBitArray(Test.InputB);
1850   Объявляет — const TBitArray<> Expected = ConstructBitArray(TestResult.Expected);
1852   Объявляет — TBitArray<> Result = InputA;
1853   Вызывает MutatingOp(Result, InputB)
1854   Вызывает CHECK_MESSAGE(FString::Printf(TEXT("%s: Unexpected result for source %hs & %hs. Expected: %hs, Actual: %s"), Description, Test.InputA, Test.InputB, TestResult.Expected, *BitArrayToString(Result)), !(Result != Expected))
```

<a id="sym-1234409"></a>

## __anon81f7b6990302

Source/Runtime/Core/Tests/Containers/BitArrayTests.cpp, строка 1896 · function

```
__anon81f7b6990302(const TBitArray<>& InA, const TBitArray<>& InB)
```

Лямбда AST · строки 1896–1896

```
1896 Захват лямбды — []
1896 Возвращает TBitArray<>::BitwiseAND(InA, InB, EBitwiseOperatorFlags::MinSize)
```

<a id="sym-1234410"></a>

## __anon81f7b6990402

Source/Runtime/Core/Tests/Containers/BitArrayTests.cpp, строка 1897 · function

```
__anon81f7b6990402(TBitArray<>& Mutate, const TBitArray<>& InB)
```

Лямбда AST · строки 1897–1897

```
1897 Захват лямбды — []
1897 Вызывает Mutate.CombineWithBitwiseAND(InB, EBitwiseOperatorFlags::MinSize)
```

<a id="sym-1234411"></a>

## __anon81f7b6990502

Source/Runtime/Core/Tests/Containers/BitArrayTests.cpp, строка 1913 · function

```
__anon81f7b6990502(const TBitArray<>& InA, const TBitArray<>& InB)
```

Лямбда AST · строки 1913–1913

```
1913 Захват лямбды — []
1913 Возвращает TBitArray<>::BitwiseAND(InA, InB, EBitwiseOperatorFlags::MaxSize)
```

<a id="sym-1234412"></a>

## __anon81f7b6990602

Source/Runtime/Core/Tests/Containers/BitArrayTests.cpp, строка 1914 · function

```
__anon81f7b6990602(TBitArray<>& Mutate, const TBitArray<>& InB)
```

Лямбда AST · строки 1914–1914

```
1914 Захват лямбды — []
1914 Вызывает Mutate.CombineWithBitwiseAND(InB, EBitwiseOperatorFlags::MaxSize)
```

<a id="sym-1234413"></a>

## __anon81f7b6990702

Source/Runtime/Core/Tests/Containers/BitArrayTests.cpp, строка 1930 · function

```
__anon81f7b6990702(const TBitArray<>& InA, const TBitArray<>& InB)
```

Лямбда AST · строки 1930–1930

```
1930 Захват лямбды — []
1930 Возвращает TBitArray<>::BitwiseAND(InA, InB, EBitwiseOperatorFlags::MaxSize | EBitwiseOperatorFlags::OneFillMissingBits)
```

<a id="sym-1234414"></a>

## __anon81f7b6990802

Source/Runtime/Core/Tests/Containers/BitArrayTests.cpp, строка 1931 · function

```
__anon81f7b6990802(TBitArray<>& Mutate, const TBitArray<>& InB)
```

Лямбда AST · строки 1931–1931

```
1931 Захват лямбды — []
1931 Вызывает Mutate.CombineWithBitwiseAND(InB, EBitwiseOperatorFlags::MaxSize | EBitwiseOperatorFlags::OneFillMissingBits)
```

<a id="sym-1234415"></a>

## __anon81f7b6990902

Source/Runtime/Core/Tests/Containers/BitArrayTests.cpp, строка 1947 · function

```
__anon81f7b6990902(TBitArray<>& Mutate, const TBitArray<>& InB)
```

Лямбда AST · строки 1947–1947

```
1947 Захват лямбды — []
1947 Вызывает Mutate.CombineWithBitwiseAND(InB, EBitwiseOperatorFlags::MaintainSize)
```

<a id="sym-1234416"></a>

## __anon81f7b6990a02

Source/Runtime/Core/Tests/Containers/BitArrayTests.cpp, строка 1963 · function

```
__anon81f7b6990a02(TBitArray<>& Mutate, const TBitArray<>& InB)
```

Лямбда AST · строки 1963–1963

```
1963 Захват лямбды — []
1963 Вызывает Mutate.CombineWithBitwiseAND(InB, EBitwiseOperatorFlags::MaintainSize | EBitwiseOperatorFlags::OneFillMissingBits)
```

<a id="sym-1234417"></a>

## CombineWithBitwiseOR

Source/Runtime/Core/Tests/Containers/BitArrayTests.cpp, строка 2011 · prototype

```
Result. CombineWithBitwiseOR(InputB,EBitwiseOperatorFlags::MaxSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234418"></a>

## CombineWithBitwiseXOR

Source/Runtime/Core/Tests/Containers/BitArrayTests.cpp, строка 2064 · prototype

```
Result. CombineWithBitwiseXOR(InputB,EBitwiseOperatorFlags::MaxSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234419"></a>

## ArrTrue

Source/Runtime/Core/Tests/Containers/BitArrayTests.cpp, строка 2079 · prototype

```
TBitArray<> ArrTrue(true,NumBitsPerDWORD)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234420"></a>

## ArrFalse

Source/Runtime/Core/Tests/Containers/BitArrayTests.cpp, строка 2085 · prototype

```
TBitArray<> ArrFalse(false,NumBitsPerDWORD)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234421"></a>

## ArrFalseThenTrue

Source/Runtime/Core/Tests/Containers/BitArrayTests.cpp, строка 2091 · prototype

```
TBitArray<> ArrFalseThenTrue(false,NumBitsPerDWORD)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234422"></a>

## Add

Source/Runtime/Core/Tests/Containers/BitArrayTests.cpp, строка 2092 · prototype

```
ArrFalseThenTrue. Add(true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234423"></a>

## ArrTrueThenFalse

Source/Runtime/Core/Tests/Containers/BitArrayTests.cpp, строка 2097 · prototype

```
TBitArray<> ArrTrueThenFalse(true,NumBitsPerDWORD)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234424"></a>

## Add

Source/Runtime/Core/Tests/Containers/BitArrayTests.cpp, строка 2098 · prototype

```
ArrTrueThenFalse. Add(false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234425"></a>

## ArrTrue

Source/Runtime/Core/Tests/Containers/BitArrayTests.cpp, строка 2120 · prototype

```
TBitArray<> ArrTrue(true,NumBitsPerDWORD)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234426"></a>

## ArrFalse

Source/Runtime/Core/Tests/Containers/BitArrayTests.cpp, строка 2130 · prototype

```
TBitArray<> ArrFalse(false,NumBitsPerDWORD)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234427"></a>

## ArrFalseThenTrue

Source/Runtime/Core/Tests/Containers/BitArrayTests.cpp, строка 2140 · prototype

```
TBitArray<> ArrFalseThenTrue(false,NumBitsPerDWORD)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234428"></a>

## Add

Source/Runtime/Core/Tests/Containers/BitArrayTests.cpp, строка 2141 · prototype

```
ArrFalseThenTrue. Add(true,NumBitsPerDWORD)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234429"></a>

## ArrTrueThenFalse

Source/Runtime/Core/Tests/Containers/BitArrayTests.cpp, строка 2147 · prototype

```
TBitArray<> ArrTrueThenFalse(true,NumBitsPerDWORD)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234430"></a>

## Add

Source/Runtime/Core/Tests/Containers/BitArrayTests.cpp, строка 2148 · prototype

```
ArrTrueThenFalse. Add(false,NumBitsPerDWORD)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234431"></a>

## ArrTrue

Source/Runtime/Core/Tests/Containers/BitArrayTests.cpp, строка 2163 · prototype

```
TBitArray<> ArrTrue(true,NumBitsPerDWORD)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234432"></a>

## ArrFalse

Source/Runtime/Core/Tests/Containers/BitArrayTests.cpp, строка 2169 · prototype

```
TBitArray<> ArrFalse(false,NumBitsPerDWORD)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234433"></a>

## ArrFalseThenTrue

Source/Runtime/Core/Tests/Containers/BitArrayTests.cpp, строка 2175 · prototype

```
TBitArray<> ArrFalseThenTrue(false,NumBitsPerDWORD)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234434"></a>

## Add

Source/Runtime/Core/Tests/Containers/BitArrayTests.cpp, строка 2176 · prototype

```
ArrFalseThenTrue. Add(true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234435"></a>

## ArrTrueThenFalse

Source/Runtime/Core/Tests/Containers/BitArrayTests.cpp, строка 2182 · prototype

```
TBitArray<> ArrTrueThenFalse(true,NumBitsPerDWORD)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234436"></a>

## Add

Source/Runtime/Core/Tests/Containers/BitArrayTests.cpp, строка 2183 · prototype

```
ArrTrueThenFalse. Add(false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234437"></a>

## ArrTrue

Source/Runtime/Core/Tests/Containers/BitArrayTests.cpp, строка 2206 · prototype

```
TBitArray<> ArrTrue(true,NumBitsPerDWORD)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234438"></a>

## ArrFalse

Source/Runtime/Core/Tests/Containers/BitArrayTests.cpp, строка 2216 · prototype

```
TBitArray<> ArrFalse(false,NumBitsPerDWORD)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234439"></a>

## Add

Source/Runtime/Core/Tests/Containers/BitArrayTests.cpp, строка 2227 · prototype

```
ArrEndTrue. Add(false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234440"></a>

## Add

Source/Runtime/Core/Tests/Containers/BitArrayTests.cpp, строка 2228 · prototype

```
ArrEndTrue. Add(false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234441"></a>

## Add

Source/Runtime/Core/Tests/Containers/BitArrayTests.cpp, строка 2229 · prototype

```
ArrEndTrue. Add(true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234442"></a>

## Add

Source/Runtime/Core/Tests/Containers/BitArrayTests.cpp, строка 2230 · prototype

```
ArrEndTrue. Add(true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234443"></a>

## Arr

Source/Runtime/Core/Tests/Containers/BitArrayTests.cpp, строка 2242 · prototype

```
TBitArray<> Arr(false,std::size (InitialDWords)* NumBitsPerDWORD)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234444"></a>

## __anon81f7b6990b02

Source/Runtime/Core/Tests/Containers/BitArrayTests.cpp, строка 2246 · function

```
__anon81f7b6990b02(bool bInTestValue, const TCHAR* InTestValueStr)
```

Лямбда AST · строки 2246–2273

```
2245 Захват лямбды — [&Arr]
2247 Объявляет — auto TestFindLastFrom = [&Arr](bool bInTestValue, const TCHAR* InTestValueStr, int32 InStartIndex, int32 InExpectedValue) { CHECK_MESSAGE(FString::Printf(TEXT("Find last %s in an array starting from %i"), InTestValueStr, InStartIndex), Arr.FindLastFrom(bInTestValue, InStartIndex) == InExpectedValue); };
2253 Вызывает TestFindLastFrom(bInTestValue, InTestValueStr, 31, 28)
2254 Вызывает TestFindLastFrom(bInTestValue, InTestValueStr, 28, 28)
2255 Вызывает TestFindLastFrom(bInTestValue, InTestValueStr, 27, 7)
2256 Вызывает TestFindLastFrom(bInTestValue, InTestValueStr, 7, 7)
2257 Вызывает TestFindLastFrom(bInTestValue, InTestValueStr, 4, 4)
2258 Вызывает TestFindLastFrom(bInTestValue, InTestValueStr, 3, 2)
2259 Вызывает TestFindLastFrom(bInTestValue, InTestValueStr, 1, INDEX_NONE)
2260 Вызывает TestFindLastFrom(bInTestValue, InTestValueStr, 0, INDEX_NONE)
2262 Вызывает TestFindLastFrom(bInTestValue, InTestValueStr, 32, 32)
2263 Вызывает TestFindLastFrom(bInTestValue, InTestValueStr, 33, 32)
2264 Вызывает TestFindLastFrom(bInTestValue, InTestValueStr, 55, 32)
2265 Вызывает TestFindLastFrom(bInTestValue, InTestValueStr, 56, 56)
2266 Вызывает TestFindLastFrom(bInTestValue, InTestValueStr, 57, 56)
2267 Вызывает TestFindLastFrom(bInTestValue, InTestValueStr, 62, 56)
2268 Вызывает TestFindLastFrom(bInTestValue, InTestValueStr, 63, 63)
2270 Вызывает TestFindLastFrom(bInTestValue, InTestValueStr, 64, 63)
2271 Вызывает TestFindLastFrom(bInTestValue, InTestValueStr, 65, 65)
2272 Вызывает TestFindLastFrom(bInTestValue, InTestValueStr, 95, 65)
```

<a id="sym-1234445"></a>

## __anon81f7b6990b02::__anon81f7b6990c02

Source/Runtime/Core/Tests/Containers/BitArrayTests.cpp, строка 2248 · function

```
__anon81f7b6990b02::__anon81f7b6990c02(bool bInTestValue, const TCHAR* InTestValueStr, int32 InStartIndex, int32 InExpectedValue)
```

Лямбда AST · строки 2248–2250

```
2247 Захват лямбды — [&Arr]
2249 Вызывает CHECK_MESSAGE(FString::Printf(TEXT("Find last %s in an array starting from %i"), InTestValueStr, InStartIndex), Arr.FindLastFrom(bInTestValue, InStartIndex) == InExpectedValue)
```

<a id="sym-1234446"></a>

## BitwiseNOT

Source/Runtime/Core/Tests/Containers/BitArrayTests.cpp, строка 2276 · prototype

```
Arr. BitwiseNOT()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234447"></a>

## ArrTrue

Source/Runtime/Core/Tests/Containers/BitArrayTests.cpp, строка 2290 · prototype

```
TBitArray<> ArrTrue(true,NumBitsPerDWORD)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234448"></a>

## ArrFalse

Source/Runtime/Core/Tests/Containers/BitArrayTests.cpp, строка 2296 · prototype

```
TBitArray<> ArrFalse(false,NumBitsPerDWORD)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234449"></a>

## ArrTrue

Source/Runtime/Core/Tests/Containers/BitArrayTests.cpp, строка 2311 · prototype

```
TBitArray<> ArrTrue(true,NumBitsPerDWORD)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234450"></a>

## ArrFalse

Source/Runtime/Core/Tests/Containers/BitArrayTests.cpp, строка 2317 · prototype

```
TBitArray<> ArrFalse(false,NumBitsPerDWORD)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234451"></a>

## CheckInvariants

Source/Runtime/Core/Tests/Containers/BitArrayTests.cpp, строка 2330 · prototype

```
Array. CheckInvariants()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234452"></a>

## FBitArrayMemoryTest::FBitArrayMemoryTest

Source/Runtime/Core/Tests/Containers/BitArrayTests.cpp, строка 2336 · prototype

```
FBitArrayMemoryTest::FBitArrayMemoryTest()
```

Явное объявление · строки 2336–2336

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1234453"></a>

## FBitArrayMemoryTest::TestMemmoveBitsWordOrder

Source/Runtime/Core/Tests/Containers/BitArrayTests.cpp, строка 2338 · function

```
void FBitArrayMemoryTest::TestMemmoveBitsWordOrder()
```

AST · строки 2338–2564

```
2341 Объявляет — constexpr uint32 NumPatterns = 1;
2342 Объявляет — constexpr uint32 PatternLength = 10;
2343 Объявляет — int TemplatePatternIndex = 0;
2345 Объявляет — uint32 ThreeBitRingPattern[PatternLength];
2350 Объявляет — constexpr uint32 Base = 0x5 | (0x1 << 3) | (0x0 << 6) | (0x7 << 9) | (0x2 << 12) | (0x6 << 15) | (0x4 << 18) | (0x3 << 21) | (0x2 << 24);
2351 Объявляет — constexpr uint32 Period = 27;
2352 Цикл — for (int WordIndex = 0; WordIndex < PatternLength; ++WordIndex)
2354   Записывает в ThreeBitRingPattern[WordIndex] значение 0
2357 Объявляет — int WriteIndex, ReadIndex;
2358 Цикл — for (WriteIndex = 0; WriteIndex < PatternLength * NumBitsPerDWORD;)
2360   Объявляет — int ReadEnd = FMath::Min(Period, PatternLength * NumBitsPerDWORD - WriteIndex);
2361   Цикл — for (ReadIndex = 0; ReadIndex < ReadEnd; ++WriteIndex, ++ReadIndex)
2363     Обновляет ThreeBitRingPattern[WriteIndex / NumBitsPerDWORD] операцией |= с ((Base & (1 << ReadIndex)) != 0) << (WriteIndex % NumBitsPerDWORD)
2368 Объявляет — constexpr int MaxDataLength = 20;
2369 Объявляет — constexpr int MaxResultLength = 3 * MaxDataLength;
2370 Объявляет — uint32 Zeroes[MaxResultLength];
2371 Объявляет — uint32 Ones[MaxResultLength];
2372 Объявляет — uint32 SourceBits[MaxDataLength];
2373 Объявляет — uint32 OnesExpected[MaxDataLength];
2374 Объявляет — uint32 ZeroesExpected[MaxDataLength];
2375 Объявляет — TCHAR OnesExpectedText[MaxDataLength * NumBitsPerDWORD];
2376 Объявляет — TCHAR ZeroesExpectedText[MaxDataLength * NumBitsPerDWORD];
2377 Объявляет — TCHAR ZeroesText[MaxDataLength * NumBitsPerDWORD];
2378 Объявляет — TCHAR OnesText[MaxDataLength * NumBitsPerDWORD];
2379 Объявляет — constexpr int UnderflowTestBits = NumBitsPerDWORD;
2380 Объявляет — constexpr int OverflowTestBits = NumBitsPerDWORD;
2381 Объявляет — constexpr int UnderflowTestWords = (UnderflowTestBits + NumBitsPerDWORD - 1) / NumBitsPerDWORD;
2382 Объявляет — constexpr int UnderflowTestStart = UnderflowTestWords * NumBitsPerDWORD - UnderflowTestBits;
2384 Объявляет — uint32* Pattern = ThreeBitRingPattern;
2385 Объявляет — int32 BitWidths[] = { 1,2,3,4,15,16,17,31,32,33,63,64,5 * 32 - 1,5 * 32,5 * 32 + 1,5 * 32 + 3,5 * 32 + 4,5 * 32 + 5,5 * 32 + 15,5 * 32 + 16,5 * 32 + 17 };
2386 Перебор — for (int32 BitWidth : BitWidths)
2389   Объявляет — int32 ReadOffsets[] = { 0,1,2,3,4,7,8,9,15,16,17,23,24,25,31 };
2390   Перебор — for (int32 ReadOffset : ReadOffsets)
2394     Цикл — for (int WordIndex = 0; WordIndex < MaxDataLength; ++WordIndex)
2396       Записывает в SourceBits[WordIndex] значение 0
2398     Объявляет — int WriteIndex, ReadIndex;
2399     Объявляет — int WriteEnd = ReadOffset + BitWidth;
2400     Цикл — for (WriteIndex = ReadOffset, ReadIndex = 0; WriteIndex < WriteEnd; ++WriteIndex, ++ReadIndex)
2402       Объявляет — int32 ReadValue = (Pattern[ReadIndex / NumBitsPerDWORD] & (1 << (ReadIndex % NumBitsPerDWORD))) != 0;
2403       Обновляет SourceBits[WriteIndex / NumBitsPerDWORD] операцией |= с ReadValue << (WriteIndex % NumBitsPerDWORD)
2408     Объявляет — int32 WriteOffsets[] = { 0,1,2,3,4,7,8,9,15,16,17,23,24,25,31 };
2409     Перебор — for (int32 WriteOffset : WriteOffsets)
2411       Объявляет — int32 OverlapOffsets[] = { MaxDataLength * NumBitsPerDWORD,0,1,31,32,33,4 * 32 - 1,4 * 32,4 * 32 + 1,-1,-31,-32,-33,-4 * 32 + 1,-4 * 32,-4 * 32 - 1 };
2412       Перебор — for (int32 Overlap : OverlapOffsets)
2414         Цикл — for (int WordIndex = 0; WordIndex < MaxResultLength; ++WordIndex)
2416           Записывает в Ones[WordIndex] значение MAX_uint32
2417           Записывает в Zeroes[WordIndex] значение 0
2421         Объявляет — uint32* OnesResult = Ones + MaxDataLength;
2422         Объявляет — uint32* ZeroesResult = Zeroes + MaxDataLength;
2423         Объявляет — int ReadInDestWordOffsetFromDest;
2424         Если (Overlap >= 0)
2426           Записывает в ReadInDestWordOffsetFromDest значение Overlap / NumBitsPerDWORD
2428         Иначе
2430           Записывает в ReadInDestWordOffsetFromDest значение (Overlap - NumBitsPerDWORD - 1) / NumBitsPerDWORD
2432         Объявляет — int ReadInDestStartBit = Overlap - ReadInDestWordOffsetFromDest * NumBitsPerDWORD;
2433         Объявляет — uint32* OnesReadInDest = OnesResult + ReadInDestWordOffsetFromDest;
2434         Объявляет — uint32* ZeroesReadInDest = ZeroesResult + ReadInDestWordOffsetFromDest;
2436         Цикл — for (int32 ReadIndex = 0; ReadIndex < BitWidth + ReadOffset; ++ReadIndex)
2438           Объявляет — int ReadIndexFromStart = ReadInDestStartBit + ReadIndex;
2439           Объявляет — int ReadWordFromStart = ReadIndexFromStart / NumBitsPerDWORD;
2440           Объявляет — int ReadBitFromStart = ReadIndexFromStart % NumBitsPerDWORD;
2441           Объявляет — uint32 SourceBit = (SourceBits[ReadIndex / NumBitsPerDWORD] & (1 << (ReadIndex % NumBitsPerDWORD))) != 0;
2442           Записывает в OnesReadInDest[ReadWordFromStart] значение (OnesReadInDest[ReadWordFromStart] & ~(1 << ReadBitFromStart)) | (SourceBit << ReadBitFromStart)
2443           Записывает в ZeroesReadInDest[ReadWordFromStart] значение (ZeroesReadInDest[ReadWordFromStart] & ~(1 << ReadBitFromStart)) | (SourceBit << ReadBitFromStart)
2448         Объявляет — int VerifyBitEnd = UnderflowTestStart + UnderflowTestBits + WriteOffset + BitWidth + OverflowTestBits;
2449         Объявляет — int32 VerifyWordLength = (VerifyBitEnd + NumBitsPerDWORD - 1) / NumBitsPerDWORD;
2450         Объявляет — uint32* OnesVerify = OnesResult - UnderflowTestWords;
2451         Объявляет — uint32* ZeroesVerify = ZeroesResult - UnderflowTestWords;
2452         Вызывает FMemory::Memcpy(OnesExpected, OnesVerify, VerifyWordLength * sizeof(uint32))
2453         Вызывает FMemory::Memcpy(ZeroesExpected, ZeroesVerify, VerifyWordLength * sizeof(uint32))
2456         Объявляет — int32 ResultIndex;
2457         Цикл — for (ResultIndex = 0; ResultIndex < BitWidth; ++ResultIndex)
2459           Объявляет — int ResultTotalBitOffset = UnderflowTestWords * NumBitsPerDWORD + (ResultIndex + WriteOffset);
2460           Объявляет — int WriteWord = ResultTotalBitOffset / NumBitsPerDWORD;
2461           Объявляет — int WriteBitOffset = ResultTotalBitOffset % NumBitsPerDWORD;
2462           Объявляет — uint32 ExpectedValue = (Pattern[ResultIndex / NumBitsPerDWORD] & (1 << (ResultIndex % NumBitsPerDWORD))) != 0;
2463           Записывает в OnesExpected[WriteWord] значение (OnesExpected[WriteWord] & ~(1 << WriteBitOffset)) | (ExpectedValue << WriteBitOffset)
2464           Записывает в ZeroesExpected[WriteWord] значение (ZeroesExpected[WriteWord] & ~(1 << WriteBitOffset)) | (ExpectedValue << WriteBitOffset)
2471         Вызывает FBitArrayMemory::MemmoveBitsWordOrder(OnesResult, WriteOffset, OnesReadInDest, ReadInDestStartBit + ReadOffset, BitWidth)
2472         Вызывает FBitArrayMemory::MemmoveBitsWordOrder(ZeroesResult, WriteOffset, ZeroesReadInDest, ReadInDestStartBit + ReadOffset, BitWidth)
2476         Объявляет — bool bOnesMatchesExpected = true;
2477         Объявляет — bool bZeroesMatchesExpected = true;
2479         Объявляет — int DisplayIndex = 0;
2480         Цикл — for (ResultIndex = UnderflowTestStart; ResultIndex < VerifyBitEnd; ++ResultIndex, ++DisplayIndex)
2482           Объявляет — int ResultWord = ResultIndex / NumBitsPerDWORD;
2483           Объявляет — int ResultMask = 1 << (ResultIndex % NumBitsPerDWORD);
2484           Объявляет — bool OnesExpectedValue = (OnesExpected[ResultWord] & ResultMask) != 0;
2485           Объявляет — bool OnesValue = (OnesVerify[ResultWord] & ResultMask) != 0;
2486           Объявляет — bool ZeroesExpectedValue = (ZeroesExpected[ResultWord] & ResultMask) != 0;
2487           Объявляет — bool ZeroesValue = (ZeroesVerify[ResultWord] & ResultMask) != 0;
2488           Записывает в bOnesMatchesExpected значение bOnesMatchesExpected & (OnesValue == OnesExpectedValue)
2489           Записывает в bZeroesMatchesExpected значение bZeroesMatchesExpected & (ZeroesValue == ZeroesExpectedValue)
2490           Записывает в OnesExpectedText[DisplayIndex] значение OnesExpectedValue ? TEXT('1') : TEXT('0')
2491           Записывает в OnesText[DisplayIndex] значение OnesValue ? TEXT('1') : TEXT('0')
2492           Записывает в ZeroesExpectedText[DisplayIndex] значение ZeroesExpectedValue ? TEXT('1') : TEXT('0')
2493           Записывает в ZeroesText[DisplayIndex] значение ZeroesValue ? TEXT('1') : TEXT('0')
2495         Записывает в OnesExpectedText[DisplayIndex] значение TEXT('\0')
2496         Записывает в OnesText[DisplayIndex] значение TEXT('\0')
2497         Записывает в ZeroesExpectedText[DisplayIndex] значение TEXT('\0')
2498         Записывает в ZeroesText[DisplayIndex] значение TEXT('\0')
2499         Если (!bOnesMatchesExpected)
2501           Вызывает CHECK_MESSAGE(FString::Printf(TEXT("MemmoveBitsWordOrder BitWidth=%d ReadOffset=%d, WriteOffset=%d, Overlap=%d, Ones\nExpected=%s\nActual  =%s"), BitWidth, ReadOffset, WriteOffset, Overlap, OnesExpectedText, OnesText), bOnesMatchesExpected)
2504         Иначе
2504           Если (!bZeroesMatchesExpected)
2506             Вызывает CHECK_MESSAGE(FString::Printf(TEXT("MemmoveBitsWordOrder BitWidth=%d ReadOffset=%d, WriteOffset=%d, Overlap=%d, Zeroes\nExpected=%s\nActual  =%s"), BitWidth, ReadOffset, WriteOffset, Overlap, ZeroesExpectedText, ZeroesText), bZeroesMatchesExpected)
2516 Объявляет — uint32 ReadBuffer[MaxDataLength];
2517 Объявляет — uint32 WriteBuffer[MaxDataLength];
2518 Объявляет — char Expected[MaxDataLength * NumBitsPerDWORD];
2519 Объявляет — char Actual[MaxDataLength * NumBitsPerDWORD];
2520 Объявляет — int32 Offsets[] = { -5, NumBitsPerDWORD + 5 };
2521 Перебор — for (int32 Offset : Offsets)
2523   Объявляет — int32 BitWidth = NumBitsPerDWORD;
2524   Объявляет — int32 Index;
2525   Цикл — for (Index = 0; Index < MaxDataLength; ++Index)
2527     Записывает в ReadBuffer[Index] значение 0
2528     Записывает в WriteBuffer[Index] значение 0
2532   Объявляет — uint32* Read = ReadBuffer + 5;
2533   Цикл — for (Index = 0; Index < BitWidth; ++Index)
2535     Объявляет — int32 ReadOffset = Offset + Index;
2536     Объявляет — int32 ReadWord = (ReadOffset >= 0) ? ReadOffset / NumBitsPerDWORD : (ReadOffset - NumBitsPerDWORD - 1) / NumBitsPerDWORD;
2537     Объявляет — int32 ReadBitOffset = ReadOffset - ReadWord * NumBitsPerDWORD;
2538     Обновляет Read[ReadWord] операцией |= с 1 << ReadBitOffset
2541   Объявляет — uint32* Write = WriteBuffer + 5;
2543   Вызывает FBitArrayMemory::MemmoveBitsWordOrder(Write, Offset, Read, Offset, BitWidth)
2546   Объявляет — bool bMatch = true;
2547   Цикл — for (Index = 0; Index < BitWidth; ++Index)
2549     Объявляет — int32 ReadOffset = Offset + Index;
2550     Объявляет — int32 ReadWord = (ReadOffset >= 0) ? ReadOffset / NumBitsPerDWORD : (ReadOffset - NumBitsPerDWORD - 1) / NumBitsPerDWORD;
2551     Объявляет — int32 ReadBitOffset = ReadOffset - ReadWord * NumBitsPerDWORD;
2552     Объявляет — bool Value = (Write[ReadWord] & (1 << ReadBitOffset)) != 0;
2553     Записывает в Expected[Index] значение '1'
2554     Записывает в Actual[Index] значение Value ? '1' : '0'
2555     Записывает в bMatch значение bMatch & (Value == 1)
2557   Записывает в Expected[Index] значение '\0'
2558   Записывает в Actual[Index] значение '\0'
2560   Вызывает CHECK_MESSAGE(FString::Printf(TEXT("MemmoveBitsWordOrder ModularizeWordOffset Offset=%d\nExpected=%s\nActual  =%s"), Offset, ANSI_TO_TCHAR(Expected), ANSI_TO_TCHAR(Actual)), bMatch)
```

<a id="sym-1234454"></a>

## FBitArrayMemoryTest::TestModularizeWordOffset

Source/Runtime/Core/Tests/Containers/BitArrayTests.cpp, строка 2566 · function

```
void FBitArrayMemoryTest::TestModularizeWordOffset()
```

AST · строки 2566–2587

```
2568 Объявляет — constexpr int MaxDataLength = 20;
2569 Объявляет — uint32 Buffer[MaxDataLength];
2571 Объявляет — int32 WordLengths[] = { -5, -1, 0, 1, 5 };
2572 Перебор — for (int32 WordLength : WordLengths)
2574   Объявляет — int32 BitLengths[] = { 0, 5 };
2575   Перебор — for (uint32 BitLength : BitLengths)
2577     Объявляет — uint32* BaseData = Buffer + 10;
2578     Объявляет — uint32* Data = BaseData;
2579     Объявляет — int32 Offset = WordLength * NumBitsPerDWORD + BitLength;
2580     Вызывает FBitArrayMemory::ModularizeWordOffset(Data, Offset)
2581     Объявляет — uint32* ExpectedData = BaseData + WordLength;
2582     Объявляет — uint32 ExpectedOffset = BitLength;
2583     Вызывает CHECK_MESSAGE(FString::Printf(TEXT("ModularizeWordOffset WordLength=%d, BitLength=%d\nExpected: Data=%d, Offset=%d\nActual:  Data=%d, Offset=%d"), WordLength, BitLength, UE_PTRDIFF_TO_INT32(ExpectedData - BaseData), ExpectedOffset, UE_PTRDIFF_TO_INT32(Data - BaseData), Offset), !(Data != ExpectedData || Offset != ExpectedOffset))
```

<a id="sym-1234455"></a>

## TestMemmoveBitsWordOrder

Source/Runtime/Core/Tests/Containers/BitArrayTests.cpp, строка 2593 · prototype

```
Instance. TestMemmoveBitsWordOrder()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234456"></a>

## TestModularizeWordOffset

Source/Runtime/Core/Tests/Containers/BitArrayTests.cpp, строка 2594 · prototype

```
Instance. TestModularizeWordOffset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234457"></a>

## UE::Private::TChunkedArrayForAddTest::GetNumChunks

Source/Runtime/Core/Tests/Containers/ChunkedArrayTest.cpp, строка 16 · function

```
int32 UE::Private::TChunkedArrayForAddTest::GetNumChunks() const
```

Возвращает результат this->Chunks.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–19

```
18 Возвращает this->Chunks.Num()
```

<a id="sym-1234458"></a>

## UE::Private::Add

Source/Runtime/Core/Tests/Containers/ChunkedArrayTest.cpp, строка 31 · prototype

```
ChunkedArray. UE::Private::Add(NumElementsToAdd)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234459"></a>

## UE::Private::Add

Source/Runtime/Core/Tests/Containers/ChunkedArrayTest.cpp, строка 44 · prototype

```
ChunkedArray. UE::Private::Add(NumElementsToAdd)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234460"></a>

## UE::Private::Add

Source/Runtime/Core/Tests/Containers/ChunkedArrayTest.cpp, строка 61 · prototype

```
ChunkedArray. UE::Private::Add(NumElementsToStartWith)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234461"></a>

## UE::Private::Add

Source/Runtime/Core/Tests/Containers/ChunkedArrayTest.cpp, строка 64 · prototype

```
ChunkedArray. UE::Private::Add(NumElementsToAdd)
```

Комментарий исходника

```
Add additional elements
```

<a id="sym-1234462"></a>

## UE::Private::FDataTest::FDataTest

Source/Runtime/Core/Tests/Containers/ChunkedArrayTest.cpp, строка 80 · prototype

```
UE::Private::FDataTest::FDataTest()
```

Явное объявление · строки 80–80

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1234463"></a>

## UE::Private::FDataTest::~FDataTest

Source/Runtime/Core/Tests/Containers/ChunkedArrayTest.cpp, строка 81 · prototype

```
UE::Private::FDataTest::~FDataTest()
```

Явное объявление · строки 81–81

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1234464"></a>

## UE::Private::FDataTest::FDataTest

Source/Runtime/Core/Tests/Containers/ChunkedArrayTest.cpp, строка 83 · function

```
UE::Private::FDataTest::FDataTest(int32 InValue)
```

AST · строки 83–85

```
84 Инициализирует — :Data{ InValue, InValue, InValue, InValue }
85 Пустое тело функции.
```

<a id="sym-1234465"></a>

## UE::Private::FDataTest::GetValue

Source/Runtime/Core/Tests/Containers/ChunkedArrayTest.cpp, строка 87 · function

```
int32 UE::Private::FDataTest::GetValue() const
```

Возвращает результат индексирования Data значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа Data.

AST · строки 87–90

```
89 Возвращает Data[0]
```

<a id="sym-1234466"></a>

## UE::Private::__anond87658c90102

Source/Runtime/Core/Tests/Containers/ChunkedArrayTest.cpp, строка 97 · function

```
UE::Private::__anond87658c90102(int32 NumToTest)
```

Лямбда AST · строки 97–111

```
96 Захват лямбды — []
98 Объявляет — TChunkedArray<FDataTest, 16384> ChunkedData;
99 Цикл — for (int32 Index = 0; Index < NumToTest; ++Index)
101   Вызывает ChunkedData.AddElement(FDataTest(Index))
104 Объявляет — int32 Count = 0;
105 Перебор — for (FDataTest& Data : ChunkedData)
107   Вызывает REQUIRE(Count++ == Data.GetValue())
110 Вызывает REQUIRE(Count == ChunkedData.Num())
```

<a id="sym-1234467"></a>

## UE::Private::TestArray

Source/Runtime/Core/Tests/Containers/ChunkedArrayTest.cpp, строка 127 · prototype

```
UE::Private::TestArray(Index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234468"></a>

## FCommonCompactHashTableTests::TestFindExpectedIndex

Source/Runtime/Core/Tests/Containers/CompactHashTableTests.cpp, строка 11 · function

```
uint32 FCommonCompactHashTableTests::TestFindExpectedIndex(const HashTableType & HashTable,uint32 Key,uint32 Index,uint32 CurrentSize)
```

AST · строки 11–25

```
13 Объявляет — uint32 Steps = 0;
15 Объявляет — uint32 FindIndex = HashTable.GetFirst(Key);
16 Цикл с условием — while (FindIndex != Index && FindIndex != INDEX_NONE)
18   Операция — ++Steps
19   Записывает в FindIndex значение HashTable.GetNext(FindIndex, CurrentSize)
22 Вызывает CHECK(FindIndex == Index)
24 Возвращает Steps
```

<a id="sym-1234469"></a>

## FCommonCompactHashTableTests::TestAddRemove

Source/Runtime/Core/Tests/Containers/CompactHashTableTests.cpp, строка 28 · function

```
void FCommonCompactHashTableTests::TestAddRemove(HashTableType & HashTable)
```

AST · строки 28–59

```
30 Объявляет — uint32 Data[Size];
31 Цикл — for (uint32 Index = 0; Index < Size; ++Index)
33   Записывает в Data[Index] значение (Index + 1) * Size - 7
34   Вызывает HashTable.Add(Index, Data[Index])
37 Объявляет — uint32 CurrentSize = Size;
38 Объявляет — uint32 Collisions = 0;
39 Цикл — for (uint32 FullIndex = 0; FullIndex < Size; ++FullIndex)
42   Объявляет — const uint32 Index = Data[FullIndex % CurrentSize] % CurrentSize;
44   Обновляет Collisions операцией += с TestFindExpectedIndex(HashTable, Data[Index], Index, CurrentSize)
46   Объявляет — const uint32 LastElement = --CurrentSize;
47   Вызывает HashTable.Remove(Index, Data[Index], LastElement, Data[LastElement])
49   Если (Index != LastElement)
52     Записывает в Data[Index] значение Data[LastElement]
54     Обновляет Collisions операцией += с TestFindExpectedIndex(HashTable, Data[Index], Index, CurrentSize)
58 Вызывает CHECK(Collisions > 0)
```

<a id="sym-1234470"></a>

## FCommonCompactHashTableTests::TestSynchedTables

Source/Runtime/Core/Tests/Containers/CompactHashTableTests.cpp, строка 62 · function

```
void FCommonCompactHashTableTests::TestSynchedTables(HashTableType & HashTableKeys,HashTableType & HashTableValues)
```

AST · строки 62–103

```
64 Операция — struct Pair { uint32 Key; uint32 Value; }
70 Объявляет — Pair Data[Size];
72 Цикл — for (uint32 Index = 0; Index < Size; ++Index)
74   Записывает в Data[Index].Key значение (Index + 1) * Size - 7
75   Записывает в Data[Index].Value значение Data[Index].Key + 1
77   Вызывает HashTableKeys.Add(Index, Data[Index].Key)
78   Вызывает HashTableValues.Add(Index, Data[Index].Value)
81 Объявляет — uint32 CurrentSize = Size;
82 Объявляет — uint32 Collisions = 0;
84 Цикл — for (uint32 FullIndex = 0; FullIndex < Size; ++FullIndex)
87   Объявляет — const uint32 Index = Data[FullIndex % CurrentSize].Key % CurrentSize;
89   Вызывает CHECK(TestFindExpectedIndex(HashTableKeys, Data[Index].Key, Index, CurrentSize) == TestFindExpectedIndex(HashTableValues, Data[Index].Value, Index, CurrentSize))
91   Объявляет — const uint32 LastElement = --CurrentSize;
92   Вызывает HashTableKeys.Remove(Index, Data[Index].Key, LastElement, Data[LastElement].Key)
93   Вызывает HashTableValues.Remove(Index, Data[Index].Value, LastElement, Data[LastElement].Value)
95   Если (Index != LastElement)
98     Записывает в Data[Index] значение Data[LastElement]
100     Вызывает CHECK(TestFindExpectedIndex(HashTableKeys, Data[Index].Key, Index, CurrentSize) == TestFindExpectedIndex(HashTableValues, Data[Index].Value, Index, CurrentSize))
```

<a id="sym-1234471"></a>

## FMemory::Memset

Source/Runtime/Core/Tests/Containers/CompactHashTableTests.cpp, строка 131 · prototype

```
FMemory::Memset(TestMemory,Sentinel)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 391](symbols-1189.md#sym-1188190) · [строка 24](symbols-1190.md#sym-1189263) · [строка 169](symbols-1192.md#sym-1191081) · [строка 203](symbols-1192.md#sym-1191082)

<a id="sym-1234472"></a>

## TestType

Source/Runtime/Core/Tests/Containers/CompactHashTableTests.cpp, строка 133 · prototype

```
new (TestMemory) TestType(NoInit)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234473"></a>

## TestType

Source/Runtime/Core/Tests/Containers/CompactHashTableTests.cpp, строка 140 · prototype

```
new (TestMemory) TestType()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234474"></a>

## operator

Source/Runtime/Core/Tests/Containers/CompactHashTableTests.cpp, строка 155 · prototype

```
TestTableType. operator()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234475"></a>

## operator

Source/Runtime/Core/Tests/Containers/CompactHashTableTests.cpp, строка 156 · prototype

```
TestTableType. operator()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234476"></a>

## operator

Source/Runtime/Core/Tests/Containers/CompactHashTableTests.cpp, строка 157 · prototype

```
TestTableType. operator()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234477"></a>

## operator

Source/Runtime/Core/Tests/Containers/CompactHashTableTests.cpp, строка 158 · prototype

```
TestTableType. operator()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234478"></a>

## operator

Source/Runtime/Core/Tests/Containers/CompactHashTableTests.cpp, строка 169 · prototype

```
TestTableType. operator()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234479"></a>

## operator

Source/Runtime/Core/Tests/Containers/CompactHashTableTests.cpp, строка 170 · prototype

```
TestTableType. operator()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234480"></a>

## operator

Source/Runtime/Core/Tests/Containers/CompactHashTableTests.cpp, строка 171 · prototype

```
TestTableType. operator()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234481"></a>

## operator

Source/Runtime/Core/Tests/Containers/CompactHashTableTests.cpp, строка 172 · prototype

```
TestTableType. operator()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234482"></a>

## operator

Source/Runtime/Core/Tests/Containers/CompactHashTableTests.cpp, строка 184 · prototype

```
TestTableType. operator()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234483"></a>

## operator

Source/Runtime/Core/Tests/Containers/CompactHashTableTests.cpp, строка 185 · prototype

```
TestTableType. operator()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234484"></a>

## operator

Source/Runtime/Core/Tests/Containers/CompactHashTableTests.cpp, строка 186 · prototype

```
TestTableType. operator()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234485"></a>

## operator

Source/Runtime/Core/Tests/Containers/CompactHashTableTests.cpp, строка 187 · prototype

```
TestTableType. operator()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234486"></a>

## FMemory::Memset

Source/Runtime/Core/Tests/Containers/CompactHashTableTests.cpp, строка 208 · prototype

```
FMemory::Memset(TestMemory,Sentinel,RequiredSize)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 391](symbols-1189.md#sym-1188190) · [строка 24](symbols-1190.md#sym-1189263) · [строка 169](symbols-1192.md#sym-1191081) · [строка 203](symbols-1192.md#sym-1191082)

<a id="sym-1234487"></a>

## HashTable

Source/Runtime/Core/Tests/Containers/CompactHashTableTests.cpp, строка 210 · prototype

```
TestType HashTable(TestMemory,Size,HashSize,RequiredSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234488"></a>

## Reset

Source/Runtime/Core/Tests/Containers/CompactHashTableTests.cpp, строка 217 · prototype

```
HashTable. Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234489"></a>

## operator

Source/Runtime/Core/Tests/Containers/CompactHashTableTests.cpp, строка 232 · prototype

```
TestTableType. operator()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234490"></a>

## operator

Source/Runtime/Core/Tests/Containers/CompactHashTableTests.cpp, строка 233 · prototype

```
TestTableType. operator()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234491"></a>

## operator

Source/Runtime/Core/Tests/Containers/CompactHashTableTests.cpp, строка 234 · prototype

```
TestTableType. operator()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234492"></a>

## operator

Source/Runtime/Core/Tests/Containers/CompactHashTableTests.cpp, строка 235 · prototype

```
TestTableType. operator()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234493"></a>

## HashTable

Source/Runtime/Core/Tests/Containers/CompactHashTableTests.cpp, строка 248 · prototype

```
TestType HashTable(TestMemory,Size,HashSize,RequiredSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234494"></a>

## Reset

Source/Runtime/Core/Tests/Containers/CompactHashTableTests.cpp, строка 249 · prototype

```
HashTable. Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234495"></a>

## operator

Source/Runtime/Core/Tests/Containers/CompactHashTableTests.cpp, строка 254 · prototype

```
TestTableType. operator()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234496"></a>

## operator

Source/Runtime/Core/Tests/Containers/CompactHashTableTests.cpp, строка 255 · prototype

```
TestTableType. operator()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234497"></a>

## operator

Source/Runtime/Core/Tests/Containers/CompactHashTableTests.cpp, строка 256 · prototype

```
TestTableType. operator()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234498"></a>

## operator

Source/Runtime/Core/Tests/Containers/CompactHashTableTests.cpp, строка 257 · prototype

```
TestTableType. operator()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234499"></a>

## HashTableKeys

Source/Runtime/Core/Tests/Containers/CompactHashTableTests.cpp, строка 270 · prototype

```
TestType HashTableKeys(TestMemoryKeys,Size,HashSize,RequiredSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234500"></a>

## Reset

Source/Runtime/Core/Tests/Containers/CompactHashTableTests.cpp, строка 271 · prototype

```
HashTableKeys. Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234501"></a>

## HashTableValues

Source/Runtime/Core/Tests/Containers/CompactHashTableTests.cpp, строка 274 · prototype

```
TestType HashTableValues(TestMemoryValues,Size,HashSize,RequiredSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234502"></a>

## Reset

Source/Runtime/Core/Tests/Containers/CompactHashTableTests.cpp, строка 275 · prototype

```
HashTableValues. Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234503"></a>

## operator

Source/Runtime/Core/Tests/Containers/CompactHashTableTests.cpp, строка 280 · prototype

```
TestTableType. operator()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234504"></a>

## operator

Source/Runtime/Core/Tests/Containers/CompactHashTableTests.cpp, строка 281 · prototype

```
TestTableType. operator()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234505"></a>

## operator

Source/Runtime/Core/Tests/Containers/CompactHashTableTests.cpp, строка 282 · prototype

```
TestTableType. operator()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234506"></a>

## operator

Source/Runtime/Core/Tests/Containers/CompactHashTableTests.cpp, строка 283 · prototype

```
TestTableType. operator()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234507"></a>

## UE::ConcurrentQueuesTests::TQueueAdapter::TQueueAdapter

Source/Runtime/Core/Tests/Containers/ConcurrentQueuesTest.cpp, строка 28 · function

```
UE::ConcurrentQueuesTests::TQueueAdapter::TQueueAdapter(ArgTypes...Args)
```

AST · строки 28–31

```
29 Инициализирует — : QueueType(Forward<ArgTypes>(Args)...)
30 Пустое тело функции.
```

<a id="sym-1234508"></a>

## UE::ConcurrentQueuesTests::TQueueAdapter::Dequeue

Source/Runtime/Core/Tests/Containers/ConcurrentQueuesTest.cpp, строка 33 · function

```
TOptional<typename QueueType::FElementType> UE::ConcurrentQueuesTests::TQueueAdapter::Dequeue()
```

AST · строки 33–44

```
35 Объявляет — typename QueueType::FElementType Value;
36 Если (QueueType::Dequeue(Value))
38   Возвращает Value
40 Иначе
42   Возвращает {}
```

<a id="sym-1234509"></a>

## UE::ConcurrentQueuesTests::TestSpscQueueSingleThreadImp

Source/Runtime/Core/Tests/Containers/ConcurrentQueuesTest.cpp, строка 51 · function

```
void UE::ConcurrentQueuesTests::TestSpscQueueSingleThreadImp(QueueType & Queue)
```

AST · строки 51–68

```
53 Объявляет — const uint32 BatchSize = CircularQueueSize;
54 Объявляет — const uint32 BatchNum = Num / BatchSize;
55 Цикл — for (uint32 BatchIndex = 0; BatchIndex != BatchNum; ++BatchIndex)
57   Цикл — for (uint32 i = 0; i != BatchSize; ++i)
59     Вызывает Queue.Enqueue(i)
62   Цикл — for (uint32 i = 0; i != BatchSize; ++i)
64     Объявляет — TOptional<uint32> Consumed{ Queue.Dequeue() };
65     Вызывает checkSlow(Consumed.IsSet() && Consumed.GetValue() == i)
```

<a id="sym-1234510"></a>

## UE::ConcurrentQueuesTests::TestTCircularQueueSingleThread

Source/Runtime/Core/Tests/Containers/ConcurrentQueuesTest.cpp, строка 71 · function

```
void UE::ConcurrentQueuesTests::TestTCircularQueueSingleThread()
```

AST · строки 71–75

```
73 Объявляет — TQueueAdapter<TCircularQueue<uint32>> Queue{ CircularQueueSize + 1 };
74 Вызывает TestSpscQueueSingleThreadImp<Num>(Queue)
```

<a id="sym-1234511"></a>

## UE::ConcurrentQueuesTests::TestQueueSingleThread

Source/Runtime/Core/Tests/Containers/ConcurrentQueuesTest.cpp, строка 78 · function

```
void UE::ConcurrentQueuesTests::TestQueueSingleThread()
```

AST · строки 78–82

```
80 Объявляет — QueueType Queue;
81 Вызывает TestSpscQueueSingleThreadImp<Num>(Queue)
```

<a id="sym-1234512"></a>

## UE::ConcurrentQueuesTests::TestSpscQueue_Impl

Source/Runtime/Core/Tests/Containers/ConcurrentQueuesTest.cpp, строка 85 · function

```
void UE::ConcurrentQueuesTests::TestSpscQueue_Impl(QueueType & Queue)
```

AST · строки 85–112

```
87 Объявляет — std::atomic<bool> bStop{ false };
89 Объявляет — FGraphEventRef Producer = FFunctionGraphTask::CreateAndDispatchWhenReady( [&bStop, &Queue] { while (!bStop) { Queue.Enqueue(0); } } );
100 Объявляет — uint32 It = 0;
101 Цикл с условием — while (It != Num)
103   Если (Queue.Dequeue().IsSet())
105     Операция — ++It
109 Записывает в bStop значение true
111 Вызывает Producer->Wait(ENamedThreads::GameThread)
```

<a id="sym-1234513"></a>

## UE::ConcurrentQueuesTests::TestSpscQueue_Impl::__anona5fe4c830102

Source/Runtime/Core/Tests/Containers/ConcurrentQueuesTest.cpp, строка 91 · function

```
UE::ConcurrentQueuesTests::TestSpscQueue_Impl::__anona5fe4c830102
```

Лямбда AST · строки 91–96

```
90 Захват лямбды — [&bStop, &Queue]
92 Цикл с условием — while (!bStop)
94   Вызывает Queue.Enqueue(0)
```

<a id="sym-1234514"></a>

## UE::ConcurrentQueuesTests::TestTCircularQueue

Source/Runtime/Core/Tests/Containers/ConcurrentQueuesTest.cpp, строка 115 · function

```
void UE::ConcurrentQueuesTests::TestTCircularQueue()
```

AST · строки 115–119

```
117 Объявляет — TQueueAdapter<TCircularQueue<uint32>> Queue{ CircularQueueSize + 1 };
118 Вызывает TestSpscQueue_Impl<Num>(Queue)
```

<a id="sym-1234515"></a>

## UE::ConcurrentQueuesTests::TestSpscQueue

Source/Runtime/Core/Tests/Containers/ConcurrentQueuesTest.cpp, строка 122 · function

```
void UE::ConcurrentQueuesTests::TestSpscQueue()
```

AST · строки 122–126

```
124 Объявляет — QueueType Queue;
125 Вызывает TestSpscQueue_Impl<Num>(Queue)
```

<a id="sym-1234516"></a>

## UE::ConcurrentQueuesTests::TestSpscQueueCorrectness

Source/Runtime/Core/Tests/Containers/ConcurrentQueuesTest.cpp, строка 129 · function

```
void UE::ConcurrentQueuesTests::TestSpscQueueCorrectness()
```

AST · строки 129–163

```
131 Объявляет — QueueType Queue;
132 Объявляет — int32 NumProduced = 0;
135 Объявляет — FGraphEventRef Task = FFunctionGraphTask::CreateAndDispatchWhenReady( [&Queue, &NumProduced] { do { Queue.Enqueue(0); } while (++NumProduced != Num); } );
146 Объявляет — uint32 NumConcumed = 0;
147 Цикл с условием — while (NumConcumed != Num)
149   Если (Queue.Dequeue().IsSet())
151     Операция — ++NumConcumed
155 Цикл с условием — while (Queue.Dequeue().IsSet())
157   Операция — ++NumConcumed
160 Вызывает Task->Wait()
162 Вызывает check(NumProduced == NumConcumed)
```

<a id="sym-1234517"></a>

## UE::ConcurrentQueuesTests::TestSpscQueueCorrectness::__anona5fe4c830202

Source/Runtime/Core/Tests/Containers/ConcurrentQueuesTest.cpp, строка 137 · function

```
UE::ConcurrentQueuesTests::TestSpscQueueCorrectness::__anona5fe4c830202
```

Лямбда AST · строки 137–142

```
136 Захват лямбды — [&Queue, &NumProduced]
138 Тело цикла — do
140   Вызывает Queue.Enqueue(0)
138 Условие продолжения — (++NumProduced != Num)
```

<a id="sym-1234518"></a>

## UE::ConcurrentQueuesTests::TestMpscQueue

Source/Runtime/Core/Tests/Containers/ConcurrentQueuesTest.cpp, строка 166 · function

```
void UE::ConcurrentQueuesTests::TestMpscQueue()
```

AST · строки 166–198

```
168 Объявляет — QueueType Queue;
169 Объявляет — std::atomic<bool> bStop{ false };
171 Объявляет — int32 NumProducers = FTaskGraphInterface::Get().GetNumWorkerThreads();
172 Объявляет — FGraphEventArray Producers;
173 Цикл — for (int32 i = 0; i != NumProducers; ++i)
175   Вызывает Producers.Add(FFunctionGraphTask::CreateAndDispatchWhenReady( [&bStop, &Queue] { while (!bStop) { Queue.Enqueue(0); } } ))
186 Объявляет — uint32 It = 0;
187 Цикл с условием — while (It != Num)
189   Если (Queue.Dequeue().IsSet())
191     Операция — ++It
195 Записывает в bStop значение true
197 Вызывает FTaskGraphInterface::Get().WaitUntilTasksComplete(MoveTemp(Producers), ENamedThreads::GameThread)
```

<a id="sym-1234519"></a>

## UE::ConcurrentQueuesTests::TestMpscQueue::__anona5fe4c830302

Source/Runtime/Core/Tests/Containers/ConcurrentQueuesTest.cpp, строка 177 · function

```
UE::ConcurrentQueuesTests::TestMpscQueue::__anona5fe4c830302
```

Лямбда AST · строки 177–182

```
176 Захват лямбды — [&bStop, &Queue]
178 Цикл с условием — while (!bStop)
180   Вызывает Queue.Enqueue(0)
```

<a id="sym-1234520"></a>

## UE::ConcurrentQueuesTests::TestMpscQueueCorrectness

Source/Runtime/Core/Tests/Containers/ConcurrentQueuesTest.cpp, строка 201 · function

```
void UE::ConcurrentQueuesTests::TestMpscQueueCorrectness()
```

AST · строки 201–248

```
203 Операция — struct alignas(PLATFORM_CACHE_LINE_SIZE) FCounter { uint32 Count = 0; }
208 Объявляет — QueueType Queue;
210 Объявляет — const int32 NumProducers = FTaskGraphInterface::Get().GetNumWorkerThreads();
211 Объявляет — const uint32 NumPerProducer = Num / NumProducers;
212 Объявляет — TArray<FCounter, TAlignedHeapAllocator<PLATFORM_CACHE_LINE_SIZE>> NumsProduced;
213 Вызывает NumsProduced.AddDefaulted(NumProducers)
214 Цикл — for (int32 i = 0; i != NumProducers; ++i)
216   Вызывает FFunctionGraphTask::CreateAndDispatchWhenReady( [&Queue, &NumsProduced, i, NumPerProducer]() { do { Queue.Enqueue(0); } while (++NumsProduced[i].Count < NumPerProducer); } )
228 Объявляет — uint32 NumConcumed = 0;
229 Цикл с условием — while (NumConcumed != NumPerProducer * NumProducers)
231   Если (Queue.Dequeue().IsSet())
233     Операция — ++NumConcumed
237 Цикл с условием — while (Queue.Dequeue().IsSet())
239   Операция — ++NumConcumed
242 Объявляет — uint32 Produced = 0;
243 Цикл — for (int i = 0; i != NumProducers; ++i)
245   Обновляет Produced операцией += с NumsProduced[i].Count
247 Вызывает check(Produced == NumConcumed)
```

<a id="sym-1234521"></a>

## UE::ConcurrentQueuesTests::TestMpscQueueCorrectness::__anona5fe4c830402

Source/Runtime/Core/Tests/Containers/ConcurrentQueuesTest.cpp, строка 218 · function

```
UE::ConcurrentQueuesTests::TestMpscQueueCorrectness::__anona5fe4c830402()
```

Лямбда AST · строки 218–223

```
217 Захват лямбды — [&Queue, &NumsProduced, i, NumPerProducer]
219 Тело цикла — do
221   Вызывает Queue.Enqueue(0)
219 Условие продолжения — (++NumsProduced[i].Count < NumPerProducer)
```

<a id="sym-1234522"></a>

## UE::ConcurrentQueuesTests::FNonDefaultConstructable::FNonDefaultConstructable

Source/Runtime/Core/Tests/Containers/ConcurrentQueuesTest.cpp, строка 257 · function

```
UE::ConcurrentQueuesTests::FNonDefaultConstructable::FNonDefaultConstructable(int InValue)
```

AST · строки 257–261

```
258 Инициализирует — : Value(InValue)
260 Вызывает UE_LOGF(LogTemp, Display, "ctor")
```

<a id="sym-1234523"></a>

## UE::ConcurrentQueuesTests::FNonDefaultConstructable::~FNonDefaultConstructable

Source/Runtime/Core/Tests/Containers/ConcurrentQueuesTest.cpp, строка 263 · function

```
UE::ConcurrentQueuesTests::FNonDefaultConstructable::~FNonDefaultConstructable()
```

Передаёт управление UE_LOGF с аргументами LogTemp, Display, "dctor". Сам вызов записан как отдельная инструкция.

AST · строки 263–266

```
265 Вызывает UE_LOGF(LogTemp, Display, "dctor")
```

<a id="sym-1234524"></a>

## UE::ConcurrentQueuesTests::FNonDefaultConstructable::FNonDefaultConstructable

Source/Runtime/Core/Tests/Containers/ConcurrentQueuesTest.cpp, строка 268 · prototype

```
UE::ConcurrentQueuesTests::FNonDefaultConstructable::FNonDefaultConstructable(const FNonDefaultConstructable &)
```

Явное объявление · строки 268–268

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1234525"></a>

## UE::ConcurrentQueuesTests::FNonDefaultConstructable::operator =

Source/Runtime/Core/Tests/Containers/ConcurrentQueuesTest.cpp, строка 269 · prototype

```
FNonDefaultConstructable & UE::ConcurrentQueuesTests::FNonDefaultConstructable::operator =(const FNonDefaultConstructable &)
```

Явное объявление · строки 269–269

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1234526"></a>

## UE::ConcurrentQueuesTests::FNonDefaultConstructable::FNonDefaultConstructable

Source/Runtime/Core/Tests/Containers/ConcurrentQueuesTest.cpp, строка 271 · function

```
UE::ConcurrentQueuesTests::FNonDefaultConstructable::FNonDefaultConstructable(FNonDefaultConstructable && Other)
```

AST · строки 271–275

```
272 Инициализирует — : Value(Other.Value)
274 Вызывает UE_LOGF(LogTemp, Display, "move-ctor")
```

<a id="sym-1234527"></a>

## UE::ConcurrentQueuesTests::FNonDefaultConstructable::operator =

Source/Runtime/Core/Tests/Containers/ConcurrentQueuesTest.cpp, строка 277 · function

```
FNonDefaultConstructable & UE::ConcurrentQueuesTests::FNonDefaultConstructable::operator =(FNonDefaultConstructable && Other)
```

Границы Ctags · строки 277–282

```
279 Записывает в Value значение Other.Value
280 Вызывает UE_LOGF(LogTemp, Display, "move=")
281 Возвращает *this
```

<a id="sym-1234528"></a>

## UE::ConcurrentQueuesTests::FNonTrivial::FNonTrivial

Source/Runtime/Core/Tests/Containers/ConcurrentQueuesTest.cpp, строка 305 · function

```
UE::ConcurrentQueuesTests::FNonTrivial::FNonTrivial(TUniquePtr<int> InValue)
```

AST · строки 305–307

```
306 Инициализирует — : Value(InValue.Release())
307 Пустое тело функции.
```

<a id="sym-1234529"></a>

## UE::ConcurrentQueuesTests::FNonTrivial::~FNonTrivial

Source/Runtime/Core/Tests/Containers/ConcurrentQueuesTest.cpp, строка 309 · function

```
UE::ConcurrentQueuesTests::FNonTrivial::~FNonTrivial()
```

AST · строки 309–315

```
312 Вызывает check(Value != (int*)0xcdcdcdcdcdcdcdcd)
313 Операция — delete Value
314 Записывает в Value значение (int*)0xcdcdcdcdcdcdcdcd
```

<a id="sym-1234530"></a>

## UE::ConcurrentQueuesTests::FNonTrivial::FNonTrivial

Source/Runtime/Core/Tests/Containers/ConcurrentQueuesTest.cpp, строка 317 · prototype

```
UE::ConcurrentQueuesTests::FNonTrivial::FNonTrivial(const FNonTrivial &)
```

Явное объявление · строки 317–317

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1234531"></a>

## UE::ConcurrentQueuesTests::FNonTrivial::operator =

Source/Runtime/Core/Tests/Containers/ConcurrentQueuesTest.cpp, строка 318 · prototype

```
FNonTrivial & UE::ConcurrentQueuesTests::FNonTrivial::operator =(const FNonTrivial &)
```

Явное объявление · строки 318–318

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1234532"></a>

## UE::ConcurrentQueuesTests::FNonTrivial::FNonTrivial

Source/Runtime/Core/Tests/Containers/ConcurrentQueuesTest.cpp, строка 320 · function

```
UE::ConcurrentQueuesTests::FNonTrivial::FNonTrivial(FNonTrivial && Other)
```

AST · строки 320–324

```
322 Записывает в Value значение Other.Value
323 Записывает в Other.Value значение nullptr
```

<a id="sym-1234533"></a>

## UE::ConcurrentQueuesTests::FNonTrivial::operator =

Source/Runtime/Core/Tests/Containers/ConcurrentQueuesTest.cpp, строка 326 · function

```
FNonTrivial & UE::ConcurrentQueuesTests::FNonTrivial::operator =(FNonTrivial && Other)
```

Границы Ctags · строки 326–330

```
328 Вызывает Swap(Value, Other.Value)
329 Возвращает *this
```

<a id="sym-1234534"></a>

## UE::ConcurrentQueuesTests::Dequeue

Source/Runtime/Core/Tests/Containers/ConcurrentQueuesTest.cpp, строка 412 · prototype

```
Q. UE::ConcurrentQueuesTests::Dequeue()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234535"></a>

## UE::ConcurrentQueuesTests::Dequeue

Source/Runtime/Core/Tests/Containers/ConcurrentQueuesTest.cpp, строка 421 · prototype

```
Q. UE::ConcurrentQueuesTests::Dequeue()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234536"></a>

## UE::ConcurrentQueuesTests::FMovableOnly::FMovableOnly

Source/Runtime/Core/Tests/Containers/ConcurrentQueuesTest.cpp, строка 428 · function

```
UE::ConcurrentQueuesTests::FMovableOnly::FMovableOnly(int32 InId)
```

AST · строки 428–431

```
429 Инициализирует — : Id(InId)
430 Пустое тело функции.
```

<a id="sym-1234537"></a>

## UE::ConcurrentQueuesTests::FMovableOnly::FMovableOnly

Source/Runtime/Core/Tests/Containers/ConcurrentQueuesTest.cpp, строка 433 · prototype

```
UE::ConcurrentQueuesTests::FMovableOnly::FMovableOnly(FMovableOnly &&)
```

Явное объявление · строки 433–433

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1234538"></a>

## UE::ConcurrentQueuesTests::FMovableOnly::operator =

Source/Runtime/Core/Tests/Containers/ConcurrentQueuesTest.cpp, строка 434 · prototype

```
FMovableOnly & UE::ConcurrentQueuesTests::FMovableOnly::operator =(FMovableOnly &&)
```

Явное объявление · строки 434–434

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1234539"></a>

## UE::ConcurrentQueuesTests::check

Source/Runtime/Core/Tests/Containers/ConcurrentQueuesTest.cpp, строка 443 · prototype

```
UE::ConcurrentQueuesTests::check(Peeked)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 162](symbols-1235.md#sym-1234516) · [строка 247](symbols-1235.md#sym-1234520)

<a id="sym-1234540"></a>

## UE::ConcurrentQueuesTests::check

Source/Runtime/Core/Tests/Containers/ConcurrentQueuesTest.cpp, строка 446 · prototype

```
UE::ConcurrentQueuesTests::check(Dequeued)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 162](symbols-1235.md#sym-1234516) · [строка 247](symbols-1235.md#sym-1234520)

<a id="sym-1234541"></a>

## UE::ConcurrentQueuesTests::check

Source/Runtime/Core/Tests/Containers/ConcurrentQueuesTest.cpp, строка 454 · prototype

```
UE::ConcurrentQueuesTests::check(Peeked)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 162](symbols-1235.md#sym-1234516) · [строка 247](symbols-1235.md#sym-1234520)

<a id="sym-1234542"></a>

## UE::ConcurrentQueuesTests::check

Source/Runtime/Core/Tests/Containers/ConcurrentQueuesTest.cpp, строка 457 · prototype

```
UE::ConcurrentQueuesTests::check(Dequeued)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 162](symbols-1235.md#sym-1234516) · [строка 247](symbols-1235.md#sym-1234520)

<a id="sym-1234543"></a>

## UE::ClosableMpscQueueTests::TClosableMpscQueueOnTQueue::Enqueue

Source/Runtime/Core/Tests/Containers/ConcurrentQueuesTest.cpp, строка 494 · function

```
bool UE::ClosableMpscQueueTests::TClosableMpscQueueOnTQueue::Enqueue(T Value)
```

AST · строки 494–510

```
496 Объявляет — bool bRes = false;
499 Вызывает verify(SubscribingThreadsNum.fetch_add(1, std::memory_order_acq_rel) >= 0)
501 Если (!bIsComplete.load(std::memory_order_acquire))
503   Вызывает ensureAlways(Queue.Enqueue(MoveTemp(Value)))
504   Записывает в bRes значение true
507 Вызывает verify(SubscribingThreadsNum.fetch_sub(1, std::memory_order_release) >= 1)
509 Возвращает bRes
```

<a id="sym-1234544"></a>

## UE::ClosableMpscQueueTests::TClosableMpscQueueOnTQueue::Close

Source/Runtime/Core/Tests/Containers/ConcurrentQueuesTest.cpp, строка 513 · function

```
void UE::ClosableMpscQueueTests::TClosableMpscQueueOnTQueue::Close(F && Consumer)
```

AST · строки 513–529

```
516 Вызывает bIsComplete.store(true, std::memory_order_seq_cst)
519 Цикл с условием — while (SubscribingThreadsNum.load(std::memory_order_acquire) != 0)
521   Вызывает FPlatformProcess::Yield()
524 Объявляет — T Value;
525 Цикл с условием — while (Queue.Dequeue(Value))
527   Вызывает Consumer(MoveTemp(Value))
```

<a id="sym-1234545"></a>

## UE::ClosableMpscQueueTests::TClosableMpscQueueOnTMpscQueue::Enqueue

Source/Runtime/Core/Tests/Containers/ConcurrentQueuesTest.cpp, строка 542 · function

```
bool UE::ClosableMpscQueueTests::TClosableMpscQueueOnTMpscQueue::Enqueue(T Value)
```

AST · строки 542–558

```
544 Объявляет — bool bRes = false;
547 Вызывает verify(SubscribingThreadsNum.fetch_add(1, std::memory_order_acq_rel) >= 0)
549 Если (!bIsComplete.load(std::memory_order_acquire))
551   Вызывает Queue.Enqueue(MoveTemp(Value))
552   Записывает в bRes значение true
555 Вызывает verify(SubscribingThreadsNum.fetch_sub(1, std::memory_order_release) >= 1)
557 Возвращает bRes
```

<a id="sym-1234546"></a>

## UE::ClosableMpscQueueTests::TClosableMpscQueueOnTMpscQueue::Close

Source/Runtime/Core/Tests/Containers/ConcurrentQueuesTest.cpp, строка 561 · function

```
void UE::ClosableMpscQueueTests::TClosableMpscQueueOnTMpscQueue::Close(F && Consumer)
```

AST · строки 561–576

```
564 Вызывает bIsComplete.store(true, std::memory_order_seq_cst)
567 Цикл с условием — while (SubscribingThreadsNum.load(std::memory_order_acquire) != 0)
569   Вызывает FPlatformProcess::Yield()
572 Цикл с условием — while (TOptional<T> Value = Queue.Dequeue())
574   Вызывает Consumer(MoveTemp(Value.GetValue()))
```

<a id="sym-1234547"></a>

## UE::ClosableMpscQueueTests::TClosableLockFreePointerListUnorderedSingleConsumer_Adapter::Enqueue

Source/Runtime/Core/Tests/Containers/ConcurrentQueuesTest.cpp, строка 589 · function

```
bool UE::ClosableMpscQueueTests::TClosableLockFreePointerListUnorderedSingleConsumer_Adapter::Enqueue(T * Value)
```

AST · строки 589–592

```
591 Возвращает Queue.PushIfNotClosed(MoveTemp(Value))
```

<a id="sym-1234548"></a>

## UE::ClosableMpscQueueTests::TClosableLockFreePointerListUnorderedSingleConsumer_Adapter::Close

Source/Runtime/Core/Tests/Containers/ConcurrentQueuesTest.cpp, строка 595 · function

```
void UE::ClosableMpscQueueTests::TClosableLockFreePointerListUnorderedSingleConsumer_Adapter::Close(F && Consumer)
```

AST · строки 595–603

```
597 Объявляет — TArray<T*> Items;
598 Вызывает Queue.PopAllAndClose(Items)
599 Перебор — for (T* Item : Items)
601   Вызывает Consumer(MoveTemp(Item))
```

<a id="sym-1234549"></a>

## UE::ClosableMpscQueueTests::TestClosingEmptyQueue

Source/Runtime/Core/Tests/Containers/ConcurrentQueuesTest.cpp, строка 610 · function

```
void UE::ClosableMpscQueueTests::TestClosingEmptyQueue()
```

AST · строки 610–616

```
612 Цикл — for (uint32 i = 0; i != Num; ++i)
614   Вызывает QueueT{}.Close([](void*) {})
```

<a id="sym-1234550"></a>

## UE::ClosableMpscQueueTests::TestClosingEmptyQueue::__anona5fe4c830502

Source/Runtime/Core/Tests/Containers/ConcurrentQueuesTest.cpp, строка 614 · function

```
UE::ClosableMpscQueueTests::TestClosingEmptyQueue::__anona5fe4c830502(void*)
```

Лямбда AST · строки 614–614

```
614 Захват лямбды — []
614 Пустое тело функции.
```

<a id="sym-1234551"></a>

## UE::ClosableMpscQueueTests::TestCorrectness

Source/Runtime/Core/Tests/Containers/ConcurrentQueuesTest.cpp, строка 622 · function

```
void UE::ClosableMpscQueueTests::TestCorrectness()
```

AST с фрагментами · строки 622–672

```
624 Цикл — for (int32 Run = 0; Run != Num; ++Run)
626   Объявляет — QueueT Queue;
628   Объявляет — int32 ProducersNum = FPlatformMisc::NumberOfWorkerThreadsToSpawn();
630   Объявляет — FGraphEventArray Producers;
631   Вызывает Producers.Reserve(ProducersNum)
633   Объявляет — TArray<uint64> NumsProduced;
634   Вызывает NumsProduced.AddZeroed(ProducersNum)
636   Цикл — for (int32 i = 0; i != ProducersNum; ++i)
638     Вызывает Producers.Add(FFunctionGraphTask::CreateAndDispatchWhenReady( [&Queue, NumProduced = &NumsProduced[i]] { uint64 i = 0; while (Queue.Enqueue((void*)(intptr_t)(++i))) { } *NumProduced = i - 1; } ))
651   Вызывает FPlatformProcess::Yield()
653   Объявляет — uint64 Consumed = 0;
654   Вызывает Queue.Close([&Consumed](void* Value) { Consumed += (uint64)(intptr_t)Value; })
656   Вызывает FTaskGraphInterface::Get().WaitUntilTasksComplete(Producers)
658   Объявляет — uint64 Produced = 0;
659   Цикл — for (int32 i = 0; i != ProducersNum; ++i)
661     Объявляет — uint64 N = NumsProduced[i];
662     Обновляет Produced операцией += с N * (N + 1) / 2
665   Вызывает checkf(Produced == Consumed, TEXT("%" INT64_FMT " - %" INT64_FMT ", %d run"), Produced, Consumed, Run)
667   Если (Produced == 0)
669     Обновляет Run операцией -= с 1
```

<a id="sym-1234552"></a>

## UE::ClosableMpscQueueTests::TestCorrectness::__anona5fe4c830602

Source/Runtime/Core/Tests/Containers/ConcurrentQueuesTest.cpp, строка 640 · function

```
UE::ClosableMpscQueueTests::TestCorrectness::__anona5fe4c830602
```

Лямбда AST · строки 640–647

```
639 Захват лямбды — [&Queue, NumProduced = &NumsProduced[i]]
641 Объявляет — uint64 i = 0;
642 Цикл с условием — while (Queue.Enqueue((void*)(intptr_t)(++i)))
646 Записывает в *NumProduced значение i - 1
```

<a id="sym-1234553"></a>

## UE::ClosableMpscQueueTests::TestCorrectness::__anona5fe4c830702

Source/Runtime/Core/Tests/Containers/ConcurrentQueuesTest.cpp, строка 654 · function

```
UE::ClosableMpscQueueTests::TestCorrectness::__anona5fe4c830702(void* Value)
```

Лямбда AST · строки 654–654

```
654 Захват лямбды — [&Consumed]
654 Обновляет Consumed операцией += с (uint64)(intptr_t)Value
```

<a id="sym-1234554"></a>

## UE::ClosableMpscQueueTests::TestPerf

Source/Runtime/Core/Tests/Containers/ConcurrentQueuesTest.cpp, строка 675 · function

```
void UE::ClosableMpscQueueTests::TestPerf()
```

AST · строки 675–726

```
677 Объявляет — TArray<QueueType, TAlignedHeapAllocator<alignof(QueueType)>> Queues;
678 Вызывает Queues.AddDefaulted(Num)
679 Объявляет — std::atomic<int> Index{ 0 };
681 Объявляет — const int32 NumProducers = FPlatformMisc::NumberOfWorkerThreadsToSpawn();
682 Объявляет — TArray<int32> ProducersResults;
683 Вызывает ProducersResults.AddDefaulted(NumProducers)
685 Объявляет — FGraphEventArray Events;
686 Цикл — for (int ProducerIndex = 0; ProducerIndex != NumProducers; ++ProducerIndex)
688   Вызывает Events.Add(FFunctionGraphTask::CreateAndDispatchWhenReady( [&Queues, &Index, &ProducersResults, ProducerIndex] { int NumProduced = 0; int LocalIndex = Index.load(std::memory_order_acquire); while (LocalIndex != Num && Queues[LocalIndex].Enqueue((void*)((intptr_t)NumProduced + 1))) { ++NumProduced; LocalIndex = Index.load(std::memory_order_acquire); } ProducersResults[ProducerIndex] = NumProduced; } ))
703   Вызывает Events.Last()->SetDebugName(TEXT("ClosableMpscQueueTest.TestPerf.Producer"))
706 Объявляет — int32 NumConsumed = 0;
707 Цикл — for (int LocalIndex = 0; LocalIndex != Num; ++LocalIndex)
709   Вызывает Queues[LocalIndex].Close([&NumConsumed](void*) { ++NumConsumed; })
710   Вызывает Index.store(LocalIndex + 1, std::memory_order_release)
711   Вызывает FPlatformProcess::Yield()
712   Вызывает FPlatformProcess::Yield()
713   Вызывает FPlatformProcess::Yield()
716 Вызывает FTaskGraphInterface::Get().WaitUntilTasksComplete(Events)
718 Объявляет — int32 NumProduced = 0;
719 Цикл — for (int i = 0; i != NumProducers; ++i)
721   Обновляет NumProduced операцией += с ProducersResults[i]
724 Вызывает check(NumProduced == NumConsumed)
725 Вызывает UE_LOGF(LogTemp, Display, "items queued %d", NumProduced)
```

<a id="sym-1234555"></a>

## UE::ClosableMpscQueueTests::TestPerf::__anona5fe4c830802

Source/Runtime/Core/Tests/Containers/ConcurrentQueuesTest.cpp, строка 690 · function

```
UE::ClosableMpscQueueTests::TestPerf::__anona5fe4c830802
```

Лямбда AST · строки 690–701

```
689 Захват лямбды — [&Queues, &Index, &ProducersResults, ProducerIndex]
691 Объявляет — int NumProduced = 0;
692 Объявляет — int LocalIndex = Index.load(std::memory_order_acquire);
694 Цикл с условием — while (LocalIndex != Num && Queues[LocalIndex].Enqueue((void*)((intptr_t)NumProduced + 1)))
696   Операция — ++NumProduced
697   Записывает в LocalIndex значение Index.load(std::memory_order_acquire)
700 Записывает в ProducersResults[ProducerIndex] значение NumProduced
```

<a id="sym-1234556"></a>

## UE::ClosableMpscQueueTests::TestPerf::__anona5fe4c830902

Source/Runtime/Core/Tests/Containers/ConcurrentQueuesTest.cpp, строка 709 · function

```
UE::ClosableMpscQueueTests::TestPerf::__anona5fe4c830902(void*)
```

Лямбда AST · строки 709–709

```
709 Захват лямбды — [&NumConsumed]
709 Операция — ++NumConsumed
```

<a id="sym-1234557"></a>

## UE::ClosableMpscQueueTests::__anona5fe4c830a02

Source/Runtime/Core/Tests/Containers/ConcurrentQueuesTest.cpp, строка 732 · function

```
UE::ClosableMpscQueueTests::__anona5fe4c830a02(int)
```

Лямбда AST · строки 732–732

```
732 Захват лямбды — []
732 Вызывает check(false)
```

<a id="sym-1234558"></a>

## UE::ClosableMpscQueueTests::__anona5fe4c830b02

Source/Runtime/Core/Tests/Containers/ConcurrentQueuesTest.cpp, строка 738 · function

```
UE::ClosableMpscQueueTests::__anona5fe4c830b02(int Item)
```

Лямбда AST · строки 738–738

```
738 Захват лямбды — [&Done]
738 Вызывает check(!Done && Item == 1)
738 Записывает в Done значение true
```

<a id="sym-1234559"></a>

## UE::ClosableMpscQueueTests::__anona5fe4c830c02

Source/Runtime/Core/Tests/Containers/ConcurrentQueuesTest.cpp, строка 748 · function

```
UE::ClosableMpscQueueTests::__anona5fe4c830c02(int Item)
```

Лямбда AST · строки 748–762

```
747 Захват лямбды — [&Step]
749 Выбор ветви — switch (Step)
751   Ветка 0
752     Вызывает check(Item == 1)
753     Операция — ++Step
754     Выходит из ближайшего цикла или switch — break;
755   Ветка 1
756     Вызывает check(Item == 2)
757     Операция — ++Step
758     Выходит из ближайшего цикла или switch — break;
759   Ветка default
760     Вызывает check(false)
```

<a id="sym-1234560"></a>

## UE::ClosableMpscQueueTests::__anona5fe4c830d02

Source/Runtime/Core/Tests/Containers/ConcurrentQueuesTest.cpp, строка 769 · function

```
UE::ClosableMpscQueueTests::__anona5fe4c830d02(int)
```

Лямбда AST · строки 769–769

```
769 Захват лямбды — []
769 Вызывает check(false)
```

<a id="sym-1234561"></a>

## UE::ClosableMpscQueueTests::__anona5fe4c830e02

Source/Runtime/Core/Tests/Containers/ConcurrentQueuesTest.cpp, строка 770 · function

```
UE::ClosableMpscQueueTests::__anona5fe4c830e02(int)
```

Лямбда AST · строки 770–770

```
770 Захват лямбды — []
770 Вызывает check(false)
```

<a id="sym-1234562"></a>

## UE::ClosableMpscQueueTests::__anona5fe4c830f02

Source/Runtime/Core/Tests/Containers/ConcurrentQueuesTest.cpp, строка 777 · function

```
UE::ClosableMpscQueueTests::__anona5fe4c830f02(int)
```

Лямбда AST · строки 777–777

```
777 Захват лямбды — []
777 Вызывает check(false)
```

<a id="sym-1234563"></a>

## UE::ConsumeAllMpmcQueueTests::TConsumeAllMpmcQueueOnTQueue::~TConsumeAllMpmcQueueOnTQueue

Source/Runtime/Core/Tests/Containers/ConcurrentQueuesTest.cpp, строка 807 · function

```
UE::ConsumeAllMpmcQueueTests::TConsumeAllMpmcQueueOnTQueue::~TConsumeAllMpmcQueueOnTQueue()
```

AST · строки 807–811

```
809 Вызывает checkf(SubscribingThreadsNum.load(std::memory_order_relaxed) == 0, TEXT("No other threads can use the object during its destruction"))
810 Операция — delete Queue.load(std::memory_order_relaxed)
```

<a id="sym-1234564"></a>

## UE::ConsumeAllMpmcQueueTests::TConsumeAllMpmcQueueOnTQueue::ProduceItem

Source/Runtime/Core/Tests/Containers/ConcurrentQueuesTest.cpp, строка 813 · function

```
void UE::ConsumeAllMpmcQueueTests::TConsumeAllMpmcQueueOnTQueue::ProduceItem(T Value)
```

AST · строки 813–820

```
816 Вызывает verify(SubscribingThreadsNum.fetch_add(1, std::memory_order_acquire) >= 0)
817 Вызывает Queue.load(std::memory_order_relaxed)->Enqueue(MoveTemp(Value))
819 Вызывает verify(SubscribingThreadsNum.fetch_sub(1, std::memory_order_release) >= 1)
```

<a id="sym-1234565"></a>

## UE::ConsumeAllMpmcQueueTests::TConsumeAllMpmcQueueOnTQueue::ConsumeAllFifo

Source/Runtime/Core/Tests/Containers/ConcurrentQueuesTest.cpp, строка 823 · function

```
void UE::ConsumeAllMpmcQueueTests::TConsumeAllMpmcQueueOnTQueue::ConsumeAllFifo(const F & Consumer)
```

AST · строки 823–842

```
826 Объявляет — FQueue* LocalQueue = Queue.exchange(new FQueue, std::memory_order_acquire);
828 Объявляет — T Value;
829 Объявляет — bool bHasValue = false;
832 Тело цикла — do
834   Записывает в bHasValue значение LocalQueue->Dequeue(Value)
835   Если (bHasValue)
837     Вызывает Consumer(MoveTemp(Value))
832 Условие продолжения — (bHasValue || SubscribingThreadsNum.load(std::memory_order_relaxed) != 0)
841 Операция — delete LocalQueue
```

<a id="sym-1234566"></a>

## UE::ConsumeAllMpmcQueueTests::TConsumeAllMpmcQueueOnTMpscQueue::~TConsumeAllMpmcQueueOnTMpscQueue

Source/Runtime/Core/Tests/Containers/ConcurrentQueuesTest.cpp, строка 854 · function

```
UE::ConsumeAllMpmcQueueTests::TConsumeAllMpmcQueueOnTMpscQueue::~TConsumeAllMpmcQueueOnTMpscQueue()
```

AST · строки 854–858

```
856 Вызывает checkf(SubscribingThreadsNum.load(std::memory_order_relaxed) == 0, TEXT("No other threads can use the object during its destration"))
857 Операция — delete Queue.load(std::memory_order_relaxed)
```

<a id="sym-1234567"></a>

## UE::ConsumeAllMpmcQueueTests::TConsumeAllMpmcQueueOnTMpscQueue::ProduceItem

Source/Runtime/Core/Tests/Containers/ConcurrentQueuesTest.cpp, строка 860 · function

```
void UE::ConsumeAllMpmcQueueTests::TConsumeAllMpmcQueueOnTMpscQueue::ProduceItem(T Value)
```

AST · строки 860–867

```
863 Вызывает verify(SubscribingThreadsNum.fetch_add(1, std::memory_order_acquire) >= 0)
864 Вызывает Queue.load(std::memory_order_relaxed)->Enqueue(MoveTemp(Value))
866 Вызывает verify(SubscribingThreadsNum.fetch_sub(1, std::memory_order_release) >= 1)
```

<a id="sym-1234568"></a>

## UE::ConsumeAllMpmcQueueTests::TConsumeAllMpmcQueueOnTMpscQueue::ConsumeAllFifo

Source/Runtime/Core/Tests/Containers/ConcurrentQueuesTest.cpp, строка 870 · function

```
void UE::ConsumeAllMpmcQueueTests::TConsumeAllMpmcQueueOnTMpscQueue::ConsumeAllFifo(const F & Consumer)
```

AST · строки 870–888

```
873 Объявляет — TMpscQueue<T>* LocalQueue = Queue.exchange(new TMpscQueue<T>, std::memory_order_acquire);
875 Объявляет — TOptional<T> Value;
878 Тело цикла — do
880   Записывает в Value значение LocalQueue->Dequeue()
881   Если (Value.IsSet())
883     Вызывает Consumer(MoveTemp(Value.GetValue()))
878 Условие продолжения — (Value.IsSet() || SubscribingThreadsNum.load(std::memory_order_relaxed) != 0)
887 Операция — delete LocalQueue
```

<a id="sym-1234569"></a>

## UE::ConsumeAllMpmcQueueTests::TConsumeAllMpmcQueueOnTClosableLockFreePointerListUnorderedSingleConsumer::~TConsumeAllMpmcQueueOnTClosableLockFreePointerListUnorderedSingleConsumer

Source/Runtime/Core/Tests/Containers/ConcurrentQueuesTest.cpp, строка 902 · function

```
UE::ConsumeAllMpmcQueueTests::TConsumeAllMpmcQueueOnTClosableLockFreePointerListUnorderedSingleConsumer::~TConsumeAllMpmcQueueOnTClosableLockFreePointerListUnorderedSingleConsumer()
```

AST · строки 902–906

```
904 Вызывает checkf(SubscribingThreadsNum.load(std::memory_order_relaxed) == 0, TEXT("No other threads can use the object during its destration"))
905 Операция — delete Queue.load(std::memory_order_relaxed)
```

<a id="sym-1234570"></a>

## UE::ConsumeAllMpmcQueueTests::TConsumeAllMpmcQueueOnTClosableLockFreePointerListUnorderedSingleConsumer::ProduceItem

Source/Runtime/Core/Tests/Containers/ConcurrentQueuesTest.cpp, строка 908 · function

```
void UE::ConsumeAllMpmcQueueTests::TConsumeAllMpmcQueueOnTClosableLockFreePointerListUnorderedSingleConsumer::ProduceItem(T * Value)
```

AST · строки 908–915

```
911 Вызывает verify(SubscribingThreadsNum.fetch_add(1, std::memory_order_acquire) >= 0)
912 Вызывает ensureAlways(Queue.load(std::memory_order_relaxed)->PushIfNotClosed(MoveTemp(Value)))
914 Вызывает verify(SubscribingThreadsNum.fetch_sub(1, std::memory_order_release) >= 1)
```

<a id="sym-1234571"></a>

## UE::ConsumeAllMpmcQueueTests::TConsumeAllMpmcQueueOnTClosableLockFreePointerListUnorderedSingleConsumer::ConsumeAllFifo

Source/Runtime/Core/Tests/Containers/ConcurrentQueuesTest.cpp, строка 918 · function

```
void UE::ConsumeAllMpmcQueueTests::TConsumeAllMpmcQueueOnTClosableLockFreePointerListUnorderedSingleConsumer::ConsumeAllFifo(const F & Consumer)
```

AST · строки 918–938

```
921 Объявляет — FQueue* LocalQueue = Queue.exchange(new FQueue, std::memory_order_acquire);
925 Цикл с условием — while (SubscribingThreadsNum.load(std::memory_order_acquire) != 0)
927   Вызывает FPlatformProcess::Yield()
930 Объявляет — TArray<T*> Items;
931 Вызывает LocalQueue->PopAllAndClose(Items)
932 Перебор — for (T* Item : Items)
934   Вызывает Consumer(MoveTemp(Item))
937 Операция — delete LocalQueue
```

<a id="sym-1234572"></a>

## UE::ConsumeAllMpmcQueueTests::TConsumeAllMpmcQueueOnTClosableMpscQueue::~TConsumeAllMpmcQueueOnTClosableMpscQueue

Source/Runtime/Core/Tests/Containers/ConcurrentQueuesTest.cpp, строка 952 · function

```
UE::ConsumeAllMpmcQueueTests::TConsumeAllMpmcQueueOnTClosableMpscQueue::~TConsumeAllMpmcQueueOnTClosableMpscQueue()
```

AST · строки 952–956

```
954 Вызывает checkf(SubscribingThreadsNum.load(std::memory_order_relaxed) == 0, TEXT("No other threads can use the object during its destration"))
955 Операция — delete Queue.load(std::memory_order_relaxed)
```

<a id="sym-1234573"></a>

## UE::ConsumeAllMpmcQueueTests::TConsumeAllMpmcQueueOnTClosableMpscQueue::ProduceItem

Source/Runtime/Core/Tests/Containers/ConcurrentQueuesTest.cpp, строка 958 · function

```
void UE::ConsumeAllMpmcQueueTests::TConsumeAllMpmcQueueOnTClosableMpscQueue::ProduceItem(T Value)
```

AST · строки 958–965

```
961 Вызывает verify(SubscribingThreadsNum.fetch_add(1, std::memory_order_acquire) >= 0)
962 Вызывает ensureAlways(Queue.load(std::memory_order_relaxed)->Enqueue(MoveTemp(Value)))
964 Вызывает verify(SubscribingThreadsNum.fetch_sub(1, std::memory_order_release) >= 1)
```

<a id="sym-1234574"></a>

## UE::ConsumeAllMpmcQueueTests::TConsumeAllMpmcQueueOnTClosableMpscQueue::ConsumeAllFifo

Source/Runtime/Core/Tests/Containers/ConcurrentQueuesTest.cpp, строка 968 · function

```
void UE::ConsumeAllMpmcQueueTests::TConsumeAllMpmcQueueOnTClosableMpscQueue::ConsumeAllFifo(const F & Consumer)
```

AST · строки 968–983

```
971 Объявляет — FQueue* LocalQueue = Queue.exchange(new FQueue, std::memory_order_acquire);
975 Цикл с условием — while (SubscribingThreadsNum.load(std::memory_order_acquire) != 0)
977   Вызывает FPlatformProcess::Yield()
980 Вызывает LocalQueue->Close(Consumer)
982 Операция — delete LocalQueue
```

<a id="sym-1234575"></a>

## UE::ConsumeAllMpmcQueueTests::TestConsumingEmptyQueue

Source/Runtime/Core/Tests/Containers/ConcurrentQueuesTest.cpp, строка 991 · function

```
void UE::ConsumeAllMpmcQueueTests::TestConsumingEmptyQueue()
```

AST · строки 991–998

```
993 Объявляет — QueueT Q;
994 Цикл — for (uint32 i = 0; i != Num; ++i)
996   Вызывает Q.ConsumeAllFifo([](void*) { checkNoEntry(); })
```

<a id="sym-1234576"></a>

## UE::ConsumeAllMpmcQueueTests::TestConsumingEmptyQueue::__anona5fe4c831002

Source/Runtime/Core/Tests/Containers/ConcurrentQueuesTest.cpp, строка 996 · function

```
UE::ConsumeAllMpmcQueueTests::TestConsumingEmptyQueue::__anona5fe4c831002(void*)
```

Лямбда AST · строки 996–996

```
996 Захват лямбды — []
996 Вызывает checkNoEntry()
```

<a id="sym-1234577"></a>

## UE::ConsumeAllMpmcQueueTests::TestPerf

Source/Runtime/Core/Tests/Containers/ConcurrentQueuesTest.cpp, строка 1001 · function

```
void UE::ConsumeAllMpmcQueueTests::TestPerf()
```

AST · строки 1001–1049

```
1005 Объявляет — QueueT Queue;
1007 Объявляет — int32 ProducersNum = FPlatformMisc::NumberOfWorkerThreadsToSpawn();
1009 Объявляет — FGraphEventArray Producers;
1010 Вызывает Producers.Reserve(ProducersNum)
1012 Цикл — for (int32 i = 0; i != ProducersNum; ++i)
1014   Вызывает Producers.Add(FFunctionGraphTask::CreateAndDispatchWhenReady ( [&Queue] { uint64 Total = 0; for (uint64 Product = 1; Product != Num + 1; ++Product) { Queue.ProduceItem((void*)(intptr_t)Product); Total += Product; } check(Total == Num * (Num + 1) / 2); } ))
1029 Объявляет — uint64 Produced = Num * (Num + 1) / 2 * ProducersNum;
1030 Объявляет — uint64 Consumed = 0;
1031 Цикл с условием — while (Consumed != Produced)
1033   Вызывает Queue.ConsumeAllFifo ( [&Consumed](void* Value) { uint64 IntValue = (uint64)(intptr_t)Value; Consumed += IntValue; } )
1041   Вызывает checkf(Produced >= Consumed, TEXT("%llu - %llu"), Produced, Consumed)
1044 Вызывает checkf(Produced == Consumed, TEXT("%llu - %llu"), Produced, Consumed)
1046 Вызывает FTaskGraphInterface::Get().WaitUntilTasksComplete(Producers)
1048 Вызывает Queue.ConsumeAllFifo([](void*) { checkNoEntry(); })
```

<a id="sym-1234578"></a>

## UE::ConsumeAllMpmcQueueTests::TestPerf::__anona5fe4c831102

Source/Runtime/Core/Tests/Containers/ConcurrentQueuesTest.cpp, строка 1017 · function

```
UE::ConsumeAllMpmcQueueTests::TestPerf::__anona5fe4c831102
```

Лямбда AST · строки 1017–1025

```
1016 Захват лямбды — [&Queue]
1018 Объявляет — uint64 Total = 0;
1019 Цикл — for (uint64 Product = 1; Product != Num + 1; ++Product)
1021   Вызывает Queue.ProduceItem((void*)(intptr_t)Product)
1022   Обновляет Total операцией += с Product
1024 Вызывает check(Total == Num * (Num + 1) / 2)
```

<a id="sym-1234579"></a>

## UE::ConsumeAllMpmcQueueTests::TestPerf::__anona5fe4c831202

Source/Runtime/Core/Tests/Containers/ConcurrentQueuesTest.cpp, строка 1036 · function

```
UE::ConsumeAllMpmcQueueTests::TestPerf::__anona5fe4c831202(void* Value)
```

Лямбда AST · строки 1036–1039

```
1035 Захват лямбды — [&Consumed]
1037 Объявляет — uint64 IntValue = (uint64)(intptr_t)Value;
1038 Обновляет Consumed операцией += с IntValue
```

<a id="sym-1234580"></a>

## UE::ConsumeAllMpmcQueueTests::TestPerf::__anona5fe4c831302

Source/Runtime/Core/Tests/Containers/ConcurrentQueuesTest.cpp, строка 1048 · function

```
UE::ConsumeAllMpmcQueueTests::TestPerf::__anona5fe4c831302(void*)
```

Лямбда AST · строки 1048–1048

```
1048 Захват лямбды — []
1048 Вызывает checkNoEntry()
```

<a id="sym-1234581"></a>

## UE::ConsumeAllMpmcQueueTests::__anona5fe4c831402

Source/Runtime/Core/Tests/Containers/ConcurrentQueuesTest.cpp, строка 1057 · function

```
UE::ConsumeAllMpmcQueueTests::__anona5fe4c831402(int)
```

Лямбда AST · строки 1057–1057

```
1057 Захват лямбды — []
1057 Пустое тело функции.
```

<a id="sym-1234582"></a>

## UE::ConsumeAllMpmcQueueTests::__anona5fe4c831502

Source/Runtime/Core/Tests/Containers/ConcurrentQueuesTest.cpp, строка 1059 · function

```
UE::ConsumeAllMpmcQueueTests::__anona5fe4c831502(int)
```

Лямбда AST · строки 1059–1059

```
1059 Захват лямбды — []
1059 Пустое тело функции.
```

<a id="sym-1234583"></a>

## UE::ConsumeAllMpmcQueueTests::__anona5fe4c831602

Source/Runtime/Core/Tests/Containers/ConcurrentQueuesTest.cpp, строка 1060 · function

```
UE::ConsumeAllMpmcQueueTests::__anona5fe4c831602(int)
```

Лямбда AST · строки 1060–1060

```
1060 Захват лямбды — []
1060 Пустое тело функции.
```

<a id="sym-1234584"></a>

## UE::ConsumeAllMpmcQueueTests::__anona5fe4c831702

Source/Runtime/Core/Tests/Containers/ConcurrentQueuesTest.cpp, строка 1066 · function

```
UE::ConsumeAllMpmcQueueTests::__anona5fe4c831702(int)
```

Лямбда AST · строки 1066–1066

```
1066 Захват лямбды — []
1066 Вызывает check(false)
```

<a id="sym-1234585"></a>

## UE::ConsumeAllMpmcQueueTests::__anona5fe4c831802

Source/Runtime/Core/Tests/Containers/ConcurrentQueuesTest.cpp, строка 1072 · function

```
UE::ConsumeAllMpmcQueueTests::__anona5fe4c831802(int Item)
```

Лямбда AST · строки 1072–1072

```
1072 Захват лямбды — [&Done]
1072 Вызывает check(!Done && Item == 1)
1072 Записывает в Done значение true
```

<a id="sym-1234586"></a>

## UE::ConsumeAllMpmcQueueTests::__anona5fe4c831902

Source/Runtime/Core/Tests/Containers/ConcurrentQueuesTest.cpp, строка 1082 · function

```
UE::ConsumeAllMpmcQueueTests::__anona5fe4c831902(int Item)
```

Лямбда AST · строки 1082–1096

```
1081 Захват лямбды — [&Step]
1083 Выбор ветви — switch (Step)
1085   Ветка 0
1086     Вызывает check(Item == 1)
1087     Операция — ++Step
1088     Выходит из ближайшего цикла или switch — break;
1089   Ветка 1
1090     Вызывает check(Item == 2)
1091     Операция — ++Step
1092     Выходит из ближайшего цикла или switch — break;
1093   Ветка default
1094     Вызывает check(false)
```

<a id="sym-1234587"></a>

## UE::ConsumeAllMpmcQueueTests::__anona5fe4c831a02

Source/Runtime/Core/Tests/Containers/ConcurrentQueuesTest.cpp, строка 1103 · function

```
UE::ConsumeAllMpmcQueueTests::__anona5fe4c831a02(int)
```

Лямбда AST · строки 1103–1103

```
1103 Захват лямбды — []
1103 Вызывает check(false)
```

<a id="sym-1234588"></a>

## UE::ConsumeAllMpmcQueueTests::__anona5fe4c831b02

Source/Runtime/Core/Tests/Containers/ConcurrentQueuesTest.cpp, строка 1104 · function

```
UE::ConsumeAllMpmcQueueTests::__anona5fe4c831b02(int)
```

Лямбда AST · строки 1104–1104

```
1104 Захват лямбды — []
1104 Вызывает check(false)
```

<a id="sym-1234589"></a>

## UE::ConsumeAllMpmcQueueTests::__anona5fe4c831c02

Source/Runtime/Core/Tests/Containers/ConcurrentQueuesTest.cpp, строка 1112 · function

```
UE::ConsumeAllMpmcQueueTests::__anona5fe4c831c02(int i)
```

Лямбда AST · строки 1112–1112

```
1112 Захват лямбды — [&Res]
1112 Обновляет Res операцией += с i
```

<a id="sym-1234590"></a>

## UE::ConsumeAllMpmcQueueTests::__anona5fe4c831d02

Source/Runtime/Core/Tests/Containers/ConcurrentQueuesTest.cpp, строка 1114 · function

```
UE::ConsumeAllMpmcQueueTests::__anona5fe4c831d02(int i)
```

Лямбда AST · строки 1114–1114

```
1114 Захват лямбды — [&Res]
1114 Обновляет Res операцией += с i
```

<a id="sym-1234591"></a>

## UE::ConsumeAllMpmcQueueTests::__anona5fe4c831e02

Source/Runtime/Core/Tests/Containers/ConcurrentQueuesTest.cpp, строка 1122 · function

```
UE::ConsumeAllMpmcQueueTests::__anona5fe4c831e02(int)
```

Лямбда AST · строки 1122–1122

```
1122 Захват лямбды — []
1122 Пустое тело функции.
```

<a id="sym-1234592"></a>

## UE::ConsumeAllMpmcQueueTests::__anona5fe4c831f02

Source/Runtime/Core/Tests/Containers/ConcurrentQueuesTest.cpp, строка 1125 · function

```
UE::ConsumeAllMpmcQueueTests::__anona5fe4c831f02(int)
```

Лямбда AST · строки 1125–1125

```
1125 Захват лямбды — []
1125 Пустое тело функции.
```

<a id="sym-1234593"></a>

## Deque::Test::EmplaceLastPopFirst

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 22 · prototype

```
bool Deque::Test::EmplaceLastPopFirst(TDeque<int32Token> & Deque)
```

[Разбор связанной реализации](symbols-1235.md#sym-1234597)

Комментарий исходника

```
Emplaces the parameter Count elements into the parameter queue and pops them one by one validating FIFO ordering.
This method also verifies ther correctness of: Last() and First()
```

<a id="sym-1234594"></a>

## Deque::Test::EmplaceLastPopFirst

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 23 · prototype

```
bool Deque::Test::EmplaceLastPopFirst(TDeque<int32Token> & Deque,int32 Count)
```

[Разбор связанной реализации](symbols-1235.md#sym-1234598)

<a id="sym-1234595"></a>

## Deque::Test::EmplaceFirstPopLast

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 24 · prototype

```
bool Deque::Test::EmplaceFirstPopLast(TDeque<int32Token> & Deque)
```

[Разбор связанной реализации](symbols-1235.md#sym-1234599)

<a id="sym-1234596"></a>

## Deque::Test::EmplaceFirstPopLast

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 25 · prototype

```
bool Deque::Test::EmplaceFirstPopLast(TDeque<int32Token> & Deque,int32 Count)
```

[Разбор связанной реализации](symbols-1235.md#sym-1234600)

<a id="sym-1234597"></a>

## Deque::Test::EmplaceLastPopFirst

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 33 · function

```
bool Deque::Test::EmplaceLastPopFirst(TDeque<int32Token> & Deque)
```

AST · строки 33–37

```
35 Вызывает ensure(Deque.Max())
36 Возвращает EmplaceLastPopFirst(Deque, Deque.Max())
```

<a id="sym-1234598"></a>

## Deque::Test::EmplaceLastPopFirst

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 39 · function

```
bool Deque::Test::EmplaceLastPopFirst(TDeque<int32Token> & Deque,int32 Count)
```

AST · строки 39–57

```
41 Объявляет — const int32 SeedValue = FMath::RandRange(1, 999);
42 Цикл — for (int32 i = 0; i < Count; ++i)
44   Вызывает Deque.EmplaceLast(SeedValue + i)
45   Вызывает CHECK(Deque.Num() == i + 1)
46   Вызывает CHECK(Deque.First() == SeedValue)
47   Вызывает CHECK(Deque.Last() == SeedValue + i)
49 Цикл — for (int32 i = 0; i < Count; ++i)
51   Вызывает CHECK(Deque.First() == SeedValue + i)
52   Вызывает CHECK(Deque.Last() == SeedValue + Count - 1)
53   Вызывает Deque.PopFirst()
54   Вызывает CHECK(Deque.Num() == Count - (i + 1))
56 Возвращает true
```

<a id="sym-1234599"></a>

## Deque::Test::EmplaceFirstPopLast

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 59 · function

```
bool Deque::Test::EmplaceFirstPopLast(TDeque<int32Token> & Deque)
```

AST · строки 59–63

```
61 Вызывает ensure(Deque.Max())
62 Возвращает EmplaceFirstPopLast(Deque, Deque.Max())
```

<a id="sym-1234600"></a>

## Deque::Test::EmplaceFirstPopLast

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 65 · function

```
bool Deque::Test::EmplaceFirstPopLast(TDeque<int32Token> & Deque,int32 Count)
```

AST · строки 65–83

```
67 Объявляет — const int32 SeedValue = FMath::RandRange(1, 999);
68 Цикл — for (int32 i = 0; i < Count; ++i)
70   Вызывает Deque.EmplaceFirst(SeedValue + i)
71   Вызывает CHECK(Deque.Num() == i + 1)
72   Вызывает CHECK(Deque.First() == SeedValue + i)
73   Вызывает CHECK(Deque.Last() == SeedValue)
75 Цикл — for (int32 i = 0; i < Count; ++i)
77   Вызывает CHECK(Deque.First() == SeedValue + Count - 1)
78   Вызывает CHECK(Deque.Last() == SeedValue + i)
79   Вызывает Deque.PopLast()
80   Вызывает CHECK(Deque.Num() == Count - (i + 1))
82 Возвращает true
```

<a id="sym-1234601"></a>

## Deque::int32Token::Reset

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 91 · prototype

```
Deque::int32Token::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234602"></a>

## Deque::Reserve

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 96 · prototype

```
Deque. Deque::Reserve(Test::DefaultCapacity)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234603"></a>

## Deque::int32Token::Reset

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 105 · prototype

```
Deque::int32Token::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234604"></a>

## Deque::Reserve

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 110 · prototype

```
Deque. Deque::Reserve(Test::DefaultCapacity)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234605"></a>

## Deque::int32Token::Reset

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 126 · prototype

```
Deque::int32Token::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234606"></a>

## Deque::Reset

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 129 · prototype

```
Deque. Deque::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234607"></a>

## Deque::Reset

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 137 · prototype

```
Deque. Deque::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234608"></a>

## Deque::Reset

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 148 · prototype

```
Deque. Deque::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234609"></a>

## Deque::Reset

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 153 · prototype

```
Deque. Deque::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234610"></a>

## Deque::Reset

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 161 · prototype

```
Deque. Deque::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234611"></a>

## Deque::Reset

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 166 · prototype

```
Deque. Deque::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234612"></a>

## Deque::int32Token::Reset

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 176 · prototype

```
Deque::int32Token::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234613"></a>

## Deque::Empty

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 179 · prototype

```
Deque. Deque::Empty()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234614"></a>

## Deque::Empty

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 190 · prototype

```
Deque. Deque::Empty()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234615"></a>

## Deque::Empty

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 199 · prototype

```
Deque. Deque::Empty()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234616"></a>

## Deque::int32Token::Reset

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 208 · prototype

```
Deque::int32Token::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234617"></a>

## Deque::Empty

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 215 · prototype

```
Deque. Deque::Empty()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234618"></a>

## Deque::int32Token::Reset

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 225 · prototype

```
Deque::int32Token::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234619"></a>

## Deque::int32Token::Reset

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 241 · prototype

```
Deque::int32Token::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234620"></a>

## Deque::EmplaceLast

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 250 · prototype

```
Deque. Deque::EmplaceLast()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234621"></a>

## Deque::int32Token::Reset

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 260 · prototype

```
Deque::int32Token::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234622"></a>

## Deque::Reserve

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 265 · prototype

```
Deque. Deque::Reserve(Test::DefaultCapacity)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234623"></a>

## Deque::EmplaceLast

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 269 · prototype

```
Deque. Deque::EmplaceLast()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234624"></a>

## Deque::EmplaceLast

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 273 · prototype

```
Deque. Deque::EmplaceLast()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234625"></a>

## Deque::int32Token::Reset

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 282 · prototype

```
Deque::int32Token::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234626"></a>

## Deque::int32Token::Reset

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 298 · prototype

```
Deque::int32Token::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234627"></a>

## Deque::EmplaceFirst

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 307 · prototype

```
Deque. Deque::EmplaceFirst()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234628"></a>

## Deque::int32Token::Reset

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 317 · prototype

```
Deque::int32Token::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234629"></a>

## Deque::int32Token::NumConstructorCalls

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 329 · prototype

```
CHECK (==1) Deque::int32Token::NumConstructorCalls()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234630"></a>

## Deque::int32Token::NumCopyConstructorCalls

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 330 · prototype

```
CHECK (==0) Deque::int32Token::NumCopyConstructorCalls()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234631"></a>

## Deque::int32Token::NumMoveConstructorCalls

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 331 · prototype

```
CHECK (==1) Deque::int32Token::NumMoveConstructorCalls()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234632"></a>

## Deque::int32Token::Reset

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 336 · prototype

```
Deque::int32Token::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234633"></a>

## Deque::PushLast

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 343 · prototype

```
Deque. Deque::PushLast(MoveTemp (TempToken))
```

Реализация для этой записи пока не установлена.

<a id="sym-1234634"></a>

## Deque::int32Token::NumConstructorCalls

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 349 · prototype

```
CHECK (==1) Deque::int32Token::NumConstructorCalls()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234635"></a>

## Deque::int32Token::NumCopyConstructorCalls

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 350 · prototype

```
CHECK (==0) Deque::int32Token::NumCopyConstructorCalls()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234636"></a>

## Deque::int32Token::NumMoveConstructorCalls

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 351 · prototype

```
CHECK (==1) Deque::int32Token::NumMoveConstructorCalls()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234637"></a>

## Deque::int32Token::Reset

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 356 · prototype

```
Deque::int32Token::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234638"></a>

## Deque::PushLast

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 363 · prototype

```
Deque. Deque::PushLast(TempToken)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234639"></a>

## Deque::int32Token::NumConstructorCalls

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 369 · prototype

```
CHECK (==1) Deque::int32Token::NumConstructorCalls()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234640"></a>

## Deque::int32Token::NumCopyConstructorCalls

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 370 · prototype

```
CHECK (==1) Deque::int32Token::NumCopyConstructorCalls()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234641"></a>

## Deque::int32Token::NumMoveConstructorCalls

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 371 · prototype

```
CHECK (==0) Deque::int32Token::NumMoveConstructorCalls()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234642"></a>

## Deque::int32Token::Reset

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 376 · prototype

```
Deque::int32Token::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234643"></a>

## Deque::int32Token::NumConstructorCalls

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 388 · prototype

```
CHECK (==1) Deque::int32Token::NumConstructorCalls()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234644"></a>

## Deque::int32Token::NumCopyConstructorCalls

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 389 · prototype

```
CHECK (==0) Deque::int32Token::NumCopyConstructorCalls()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234645"></a>

## Deque::int32Token::NumMoveConstructorCalls

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 390 · prototype

```
CHECK (==1) Deque::int32Token::NumMoveConstructorCalls()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234646"></a>

## Deque::int32Token::Reset

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 395 · prototype

```
Deque::int32Token::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234647"></a>

## Deque::PushFirst

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 402 · prototype

```
Deque. Deque::PushFirst(MoveTemp (TempToken))
```

Реализация для этой записи пока не установлена.

<a id="sym-1234648"></a>

## Deque::int32Token::NumConstructorCalls

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 408 · prototype

```
CHECK (==1) Deque::int32Token::NumConstructorCalls()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234649"></a>

## Deque::int32Token::NumCopyConstructorCalls

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 409 · prototype

```
CHECK (==0) Deque::int32Token::NumCopyConstructorCalls()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234650"></a>

## Deque::int32Token::NumMoveConstructorCalls

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 410 · prototype

```
CHECK (==1) Deque::int32Token::NumMoveConstructorCalls()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234651"></a>

## Deque::int32Token::Reset

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 415 · prototype

```
Deque::int32Token::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234652"></a>

## Deque::PushFirst

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 422 · prototype

```
Deque. Deque::PushFirst(TempToken)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234653"></a>

## Deque::int32Token::NumConstructorCalls

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 428 · prototype

```
CHECK (==1) Deque::int32Token::NumConstructorCalls()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234654"></a>

## Deque::int32Token::NumCopyConstructorCalls

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 429 · prototype

```
CHECK (==1) Deque::int32Token::NumCopyConstructorCalls()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234655"></a>

## Deque::int32Token::NumMoveConstructorCalls

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 430 · prototype

```
CHECK (==0) Deque::int32Token::NumMoveConstructorCalls()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234656"></a>

## Deque::PopOne

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 433 · function

```
void Deque::PopOne(TDeque<int32Token> & Deque)
```

Передаёт управление Deque.PopFirst без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 433–436

```
435 Вызывает Deque.PopFirst()
```

<a id="sym-1234657"></a>

## Deque::int32Token::Reset

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 440 · prototype

```
Deque::int32Token::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234658"></a>

## Deque::PopOne

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 450 · prototype

```
Deque::PopOne(Deque)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234659"></a>

## Deque::int32Token::Reset

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 460 · prototype

```
Deque::int32Token::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234660"></a>

## Deque::Reserve

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 463 · prototype

```
Deque. Deque::Reserve(Test::DefaultCapacity)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234661"></a>

## Deque::int32Token::Reset

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 476 · prototype

```
Deque::int32Token::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234662"></a>

## Deque::Reserve

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 479 · prototype

```
Deque. Deque::Reserve(Test::DefaultCapacity)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234663"></a>

## Deque::CHECK

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 480 · prototype

```
Deque::CHECK(Test::EmplaceLastPopFirst (Deque))
```

[Одноимённые определения макроса](macros.md#macro-174)

<a id="sym-1234664"></a>

## Deque::CHECK

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 483 · prototype

```
Deque::CHECK(int32Token::EvenConstructionDestructionCalls (Test::DefaultCapacity))
```

[Одноимённые определения макроса](macros.md#macro-174)

<a id="sym-1234665"></a>

## Deque::int32Token::Reset

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 488 · prototype

```
Deque::int32Token::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234666"></a>

## Deque::Reserve

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 491 · prototype

```
Deque. Deque::Reserve(Test::DefaultCapacity)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234667"></a>

## Deque::int32Token::Reset

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 501 · prototype

```
Deque::int32Token::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234668"></a>

## Deque::Reserve

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 504 · prototype

```
Deque. Deque::Reserve(Test::DefaultCapacity)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234669"></a>

## Deque::CHECK

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 511 · prototype

```
Deque::CHECK(int32Token::EvenConstructionDestructionCalls (Test::DefaultCapacity * (Test::DefaultCapacity-1)))
```

[Одноимённые определения макроса](macros.md#macro-174)

<a id="sym-1234670"></a>

## Deque::int32Token::Reset

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 516 · prototype

```
Deque::int32Token::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234671"></a>

## Deque::PopLast

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 526 · prototype

```
Deque. Deque::PopLast()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234672"></a>

## Deque::int32Token::Reset

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 536 · prototype

```
Deque::int32Token::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234673"></a>

## Deque::Reserve

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 539 · prototype

```
Deque. Deque::Reserve(Test::DefaultCapacity)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234674"></a>

## Deque::CHECK

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 540 · prototype

```
Deque::CHECK(Test::EmplaceFirstPopLast (Deque))
```

[Одноимённые определения макроса](macros.md#macro-174)

<a id="sym-1234675"></a>

## Deque::CHECK

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 543 · prototype

```
Deque::CHECK(int32Token::EvenConstructionDestructionCalls (Test::DefaultCapacity))
```

[Одноимённые определения макроса](macros.md#macro-174)

<a id="sym-1234676"></a>

## Deque::int32Token::Reset

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 548 · prototype

```
Deque::int32Token::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234677"></a>

## Deque::Reserve

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 551 · prototype

```
Deque. Deque::Reserve(Test::DefaultCapacity)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234678"></a>

## Deque::int32Token::Reset

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 561 · prototype

```
Deque::int32Token::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234679"></a>

## Deque::Reserve

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 564 · prototype

```
Deque. Deque::Reserve(Test::DefaultCapacity)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234680"></a>

## Deque::EmplaceLast

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 568 · prototype

```
Deque. Deque::EmplaceLast(i)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234681"></a>

## Deque::int32Token::Reset

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 584 · prototype

```
Deque::int32Token::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234682"></a>

## Deque::Reserve

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 587 · prototype

```
Deque. Deque::Reserve(Test::DefaultCapacity)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234683"></a>

## Deque::EmplaceLast

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 591 · prototype

```
Deque. Deque::EmplaceLast(i)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234684"></a>

## Deque::EmplaceLast

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 594 · prototype

```
Deque. Deque::EmplaceLast(Test::DefaultCapacity)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234685"></a>

## Deque::int32Token::Reset

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 610 · prototype

```
Deque::int32Token::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234686"></a>

## Deque::Reserve

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 613 · prototype

```
Deque. Deque::Reserve(Test::DefaultCapacity)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234687"></a>

## Deque::EmplaceFirst

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 617 · prototype

```
Deque. Deque::EmplaceFirst(i)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234688"></a>

## Deque::int32Token::Reset

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 633 · prototype

```
Deque::int32Token::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234689"></a>

## Deque::Reserve

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 636 · prototype

```
Deque. Deque::Reserve(Test::DefaultCapacity)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234690"></a>

## Deque::EmplaceFirst

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 640 · prototype

```
Deque. Deque::EmplaceFirst(i)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234691"></a>

## Deque::EmplaceFirst

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 643 · prototype

```
Deque. Deque::EmplaceFirst(Test::DefaultCapacity)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234692"></a>

## Deque::int32Token::Reset

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 659 · prototype

```
Deque::int32Token::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234693"></a>

## Deque::Reserve

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 662 · prototype

```
Deque. Deque::Reserve(Test::DefaultCapacity)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234694"></a>

## Deque::Reserve

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 663 · prototype

```
DestQueue. Deque::Reserve(Test::DefaultCapacity)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234695"></a>

## Deque::EmplaceLast

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 667 · prototype

```
Deque. Deque::EmplaceLast(i)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234696"></a>

## Deque::EmplaceLast

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 668 · prototype

```
DestQueue. Deque::EmplaceLast(i)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234697"></a>

## Deque::int32Token::Reset

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 678 · prototype

```
Deque::int32Token::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234698"></a>

## Deque::Reserve

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 681 · prototype

```
Deque. Deque::Reserve(Test::DefaultCapacity)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234699"></a>

## Deque::Reserve

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 682 · prototype

```
DestQueue. Deque::Reserve(Test::DefaultCapacity)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234700"></a>

## Deque::EmplaceLast

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 686 · prototype

```
Deque. Deque::EmplaceLast(i)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234701"></a>

## Deque::EmplaceLast

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 694 · prototype

```
DestQueue. Deque::EmplaceLast(i)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234702"></a>

## Deque::Reset

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 698 · prototype

```
DestQueue. Deque::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234703"></a>

## Deque::int32Token::Reset

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 706 · prototype

```
Deque::int32Token::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234704"></a>

## Deque::Reserve

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 709 · prototype

```
Deque. Deque::Reserve(Test::DefaultCapacity)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234705"></a>

## Deque::EmplaceLast

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 713 · prototype

```
Deque. Deque::EmplaceLast(i)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234706"></a>

## Deque::DestQueue

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 716 · prototype

```
TDeque<int32Token> Deque::DestQueue(Deque)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234707"></a>

## Deque::int32Token::Reset

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 724 · prototype

```
Deque::int32Token::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234708"></a>

## Deque::Reserve

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 727 · prototype

```
Deque. Deque::Reserve(Test::DefaultCapacity)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234709"></a>

## Deque::EmplaceLast

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 734 · prototype

```
Deque. Deque::EmplaceLast(i)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234710"></a>

## Deque::DestQueue

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 737 · prototype

```
TDeque<int32Token> Deque::DestQueue(Deque)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234711"></a>

## Deque::Reset

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 739 · prototype

```
Deque. Deque::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234712"></a>

## Deque::int32Token::Reset

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 747 · prototype

```
Deque::int32Token::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234713"></a>

## Deque::Reserve

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 750 · prototype

```
Deque. Deque::Reserve(Test::DefaultCapacity)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234714"></a>

## Deque::DestQueue

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 763 · prototype

```
TDeque<int32Token> Deque::DestQueue(Deque)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234715"></a>

## Deque::Reset

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 766 · prototype

```
Deque. Deque::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234716"></a>

## Deque::CHECK

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 770 · prototype

```
Deque::CHECK(int32Token::EvenConstructionDestructionCalls ())
```

[Одноимённые определения макроса](macros.md#macro-174)

<a id="sym-1234717"></a>

## Deque::int32Token::Reset

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 775 · prototype

```
Deque::int32Token::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234718"></a>

## Deque::Reserve

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 778 · prototype

```
Deque. Deque::Reserve(Test::DefaultCapacity)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234719"></a>

## Deque::EmplaceLast

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 782 · prototype

```
Deque. Deque::EmplaceLast(Value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234720"></a>

## Deque::DestQueue

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 786 · prototype

```
TDeque<int32Token> Deque::DestQueue(Deque)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234721"></a>

## Deque::PopFirst

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 790 · prototype

```
DestQueue. Deque::PopFirst()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234722"></a>

## Deque::EmplaceLast

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 791 · prototype

```
DestQueue. Deque::EmplaceLast(Test::DefaultCapacity)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234723"></a>

## Deque::CHECK

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 798 · prototype

```
Deque::CHECK(int32Token::EvenConstructionDestructionCalls ())
```

[Одноимённые определения макроса](macros.md#macro-174)

<a id="sym-1234724"></a>

## Deque::int32Token::Reset

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 805 · prototype

```
Deque::int32Token::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234725"></a>

## Deque::DequeCopy

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 809 · prototype

```
TDeque<int32Token,TInlineAllocator<Test::DefaultCapacity>> Deque::DequeCopy(Deque)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234726"></a>

## Deque::int32Token::Reset

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 815 · prototype

```
Deque::int32Token::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234727"></a>

## Deque::DequeCopy

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 820 · prototype

```
TDeque<int32Token,TInlineAllocator<Test::DefaultCapacity>> Deque::DequeCopy(Deque)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234728"></a>

## Deque::int32Token::Reset

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 827 · prototype

```
Deque::int32Token::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234729"></a>

## Deque::DequeCopy

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 831 · prototype

```
TDeque<int32Token,TInlineAllocator<Test::DefaultCapacity>> Deque::DequeCopy(Deque)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234730"></a>

## Deque::int32Token::Reset

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 838 · prototype

```
Deque::int32Token::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234731"></a>

## Deque::PushLast

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 843 · prototype

```
Deque. Deque::PushLast(i)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234732"></a>

## Deque::DequeCopy

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 848 · prototype

```
TDeque<int32Token,TInlineAllocator<Test::DefaultCapacity>> Deque::DequeCopy(Deque)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234733"></a>

## Deque::int32Token::Reset

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 856 · prototype

```
Deque::int32Token::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234734"></a>

## Deque::Reserve

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 859 · prototype

```
Deque. Deque::Reserve(Test::DefaultCapacity)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234735"></a>

## Deque::EmplaceLast

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 863 · prototype

```
Deque. Deque::EmplaceLast(i)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234736"></a>

## Deque::DestQueue

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 866 · prototype

```
TDeque<int32Token> Deque::DestQueue(MoveTemp (Deque))
```

Реализация для этой записи пока не установлена.

<a id="sym-1234737"></a>

## Deque::int32Token::Reset

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 880 · prototype

```
Deque::int32Token::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234738"></a>

## Deque::Reserve

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 885 · prototype

```
Deque. Deque::Reserve(Test::DefaultCapacity)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234739"></a>

## Deque::EmplaceLast

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 890 · prototype

```
Deque. Deque::EmplaceLast(i)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234740"></a>

## Deque::DestQueue

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 893 · prototype

```
TDeque<int32Token> Deque::DestQueue(MoveTemp (Deque))
```

Реализация для этой записи пока не установлена.

<a id="sym-1234741"></a>

## Deque::int32Token::Reset

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 908 · prototype

```
Deque::int32Token::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234742"></a>

## Deque::Reserve

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 915 · prototype

```
Deque. Deque::Reserve(Test::DefaultCapacity)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234743"></a>

## Deque::DestQueue

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 924 · prototype

```
TDeque<int32Token> Deque::DestQueue(MoveTemp (Deque))
```

Реализация для этой записи пока не установлена.

<a id="sym-1234744"></a>

## Deque::CHECK

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 935 · prototype

```
Deque::CHECK(int32Token::EvenConstructionDestructionCalls ())
```

[Одноимённые определения макроса](macros.md#macro-174)

<a id="sym-1234745"></a>

## Deque::int32Token::Reset

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 942 · prototype

```
Deque::int32Token::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234746"></a>

## Deque::DequeCopy

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 946 · prototype

```
TDeque<int32Token,TInlineAllocator<Test::DefaultCapacity>> Deque::DequeCopy(MoveTemp (Deque))
```

Реализация для этой записи пока не установлена.

<a id="sym-1234747"></a>

## Deque::int32Token::Reset

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 952 · prototype

```
Deque::int32Token::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234748"></a>

## Deque::DequeCopy

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 957 · prototype

```
TDeque<int32Token,TInlineAllocator<Test::DefaultCapacity>> Deque::DequeCopy(MoveTemp (Deque))
```

Реализация для этой записи пока не установлена.

<a id="sym-1234749"></a>

## Deque::int32Token::Reset

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 964 · prototype

```
Deque::int32Token::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234750"></a>

## Deque::PushLast

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 969 · prototype

```
Deque. Deque::PushLast(i)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234751"></a>

## Deque::DequeCopy

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 974 · prototype

```
TDeque<int32Token,TInlineAllocator<Test::DefaultCapacity>> Deque::DequeCopy(MoveTemp (Deque))
```

Реализация для этой записи пока не установлена.

<a id="sym-1234752"></a>

## Deque::int32Token::Reset

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 982 · prototype

```
Deque::int32Token::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234753"></a>

## Deque::Reserve

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 985 · prototype

```
Deque. Deque::Reserve(Test::DefaultCapacity)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234754"></a>

## Deque::EmplaceLast

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 989 · prototype

```
Deque. Deque::EmplaceLast(i)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234755"></a>

## Deque::CHECK

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 1002 · prototype

```
Deque::CHECK(int32Token::EvenConstructionDestructionCalls (Test::DefaultCapacity))
```

[Одноимённые определения макроса](macros.md#macro-174)

<a id="sym-1234756"></a>

## Deque::int32Token::Reset

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 1007 · prototype

```
Deque::int32Token::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234757"></a>

## Deque::Reserve

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 1010 · prototype

```
Deque. Deque::Reserve(Test::DefaultCapacity)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234758"></a>

## Deque::EmplaceLast

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 1017 · prototype

```
Deque. Deque::EmplaceLast(i)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234759"></a>

## Deque::Reset

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 1029 · prototype

```
Deque. Deque::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234760"></a>

## Deque::CHECK

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 1032 · prototype

```
Deque::CHECK(int32Token::EvenConstructionDestructionCalls (Test::DefaultCapacity * (Test::DefaultCapacity+1)))
```

[Одноимённые определения макроса](macros.md#macro-174)

<a id="sym-1234761"></a>

## Deque::Reserve

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 1038 · prototype

```
Deque. Deque::Reserve(Test::DefaultCapacity)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234762"></a>

## Deque::Reset

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 1058 · prototype

```
Deque. Deque::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234763"></a>

## Deque::int32Token::Reset

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 1066 · prototype

```
Deque::int32Token::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234764"></a>

## Deque::int32Token::Reset

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 1099 · prototype

```
Deque::int32Token::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234765"></a>

## Deque::int32Token::Reset

Source/Runtime/Core/Tests/Containers/DequeTest.cpp, строка 1119 · prototype

```
Deque::int32Token::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234766"></a>

## __anone0e86f4d0102

Source/Runtime/Core/Tests/Containers/DirectoryTreeTest.cpp, строка 198 · function

```
__anone0e86f4d0102(FStringView InTestName, int32 PathType, int32 Permutation, int32 EditPermutationIndex, int32 OtherPermutationIndex)
```

Лямбда AST · строки 198–202

```
196 Захват лямбды — []
199 Возвращает FString::Printf(TEXT("%.*s(%d, %d, %d, %d)"), InTestName.Len(), InTestName.GetData(), PathType, Permutation, EditPermutationIndex, OtherPermutationIndex)
```

<a id="sym-1234767"></a>

## __anone0e86f4d0202

Source/Runtime/Core/Tests/Containers/DirectoryTreeTest.cpp, строка 207 · function

```
__anone0e86f4d0202(const TArray<FString>& A, TConstArrayView<const TCHAR*> B)
```

Лямбда AST · строки 207–238

```
206 Захват лямбды — [&ScratchA, &ScratchB]
208 Если (A.Num() != B.Num())
210   Возвращает false
212 Вызывает ScratchA.Reset(A.Num())
213 Вызывает ScratchB.Reset(B.Num())
214 Перебор — for (const FString& AStr : A)
216   Вызывает ScratchA.Add(*AStr)
218 Перебор — for (const TCHAR* BStr : B)
220   Вызывает ScratchB.Add(BStr)
222 Вызывает Algo::Sort(ScratchA, [](const TCHAR* StrA, const TCHAR* StrB) { return FCString::Stricmp(StrA, StrB) < 0; })
226 Вызывает Algo::Sort(ScratchB, [](const TCHAR* StrA, const TCHAR* StrB) { return FCString::Stricmp(StrA, StrB) < 0; })
230 Цикл — for (int32 Index = 0; Index < A.Num(); ++Index)
232   Если (FCString::Stricmp(ScratchA[Index], ScratchB[Index]) != 0)
234     Возвращает false
237 Возвращает true
```

<a id="sym-1234768"></a>

## __anone0e86f4d0202::__anone0e86f4d0302

Source/Runtime/Core/Tests/Containers/DirectoryTreeTest.cpp, строка 223 · function

```
__anone0e86f4d0202::__anone0e86f4d0302(const TCHAR* StrA, const TCHAR* StrB)
```

Лямбда AST · строки 223–225

```
222 Захват лямбды — []
224 Возвращает FCString::Stricmp(StrA, StrB) < 0
```

<a id="sym-1234769"></a>

## __anone0e86f4d0202::__anone0e86f4d0402

Source/Runtime/Core/Tests/Containers/DirectoryTreeTest.cpp, строка 227 · function

```
__anone0e86f4d0202::__anone0e86f4d0402(const TCHAR* StrA, const TCHAR* StrB)
```

Лямбда AST · строки 227–229

```
226 Захват лямбды — []
228 Возвращает FCString::Stricmp(StrA, StrB) < 0
```

<a id="sym-1234770"></a>

## FindOrAdd

Source/Runtime/Core/Tests/Containers/DirectoryTreeTest.cpp, строка 254 · prototype

```
Tree. FindOrAdd(AddPath)
```

Комментарий исходника

```
Add the path
```

<a id="sym-1234771"></a>

## FMoveConstructOnly::FMoveConstructOnly

Source/Runtime/Core/Tests/Containers/DirectoryTreeTest.cpp, строка 474 · function

```
FMoveConstructOnly::FMoveConstructOnly()
```

Выполняет присваивание Value из 437. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 474–474

```
474 Записывает в Value значение 437
```

<a id="sym-1234772"></a>

## FMoveConstructOnly::FMoveConstructOnly

Source/Runtime/Core/Tests/Containers/DirectoryTreeTest.cpp, строка 475 · function

```
FMoveConstructOnly::FMoveConstructOnly(FMoveConstructOnly && Other)
```

AST · строки 475–475

```
475 Записывает в Value значение Other.Value
475 Записывает в Other.Value значение -1
```

<a id="sym-1234773"></a>

## FMoveConstructOnly::FMoveConstructOnly

Source/Runtime/Core/Tests/Containers/DirectoryTreeTest.cpp, строка 476 · prototype

```
FMoveConstructOnly::FMoveConstructOnly(const FMoveConstructOnly & Other)
```

Явное объявление · строки 476–476

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1234774"></a>

## FMoveConstructOnly::operator =

Source/Runtime/Core/Tests/Containers/DirectoryTreeTest.cpp, строка 477 · prototype

```
FMoveConstructOnly & FMoveConstructOnly::operator =(FMoveConstructOnly && Other)
```

Явное объявление · строки 477–477

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1234775"></a>

## FMoveConstructOnly::operator =

Source/Runtime/Core/Tests/Containers/DirectoryTreeTest.cpp, строка 478 · prototype

```
FMoveConstructOnly & FMoveConstructOnly::operator =(const FMoveConstructOnly & Other)
```

Явное объявление · строки 478–478

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1234776"></a>

## __anone0e86f4d0502

Source/Runtime/Core/Tests/Containers/DirectoryTreeTest.cpp, строка 506 · function

```
__anone0e86f4d0502()
```

Лямбда AST · строки 506–510

```
505 Захват лямбды — [&FoundPath, &ChildNames, &FoundValue]
507 Вызывает FoundPath.Reset()
508 Вызывает ChildNames.Reset()
509 Записывает в FoundValue значение nullptr
```

<a id="sym-1234777"></a>

## Reset

Source/Runtime/Core/Tests/Containers/DirectoryTreeTest.cpp, строка 516 · prototype

```
Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234778"></a>

## Reset

Source/Runtime/Core/Tests/Containers/DirectoryTreeTest.cpp, строка 527 · prototype

```
Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234779"></a>

## Reset

Source/Runtime/Core/Tests/Containers/DirectoryTreeTest.cpp, строка 536 · prototype

```
Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234780"></a>

## Reset

Source/Runtime/Core/Tests/Containers/DirectoryTreeTest.cpp, строка 550 · prototype

```
Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234781"></a>

## Reset

Source/Runtime/Core/Tests/Containers/DirectoryTreeTest.cpp, строка 559 · prototype

```
Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234782"></a>

## Reset

Source/Runtime/Core/Tests/Containers/DirectoryTreeTest.cpp, строка 572 · prototype

```
Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234783"></a>

## Reset

Source/Runtime/Core/Tests/Containers/DirectoryTreeTest.cpp, строка 583 · prototype

```
Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234784"></a>

## Reset

Source/Runtime/Core/Tests/Containers/DirectoryTreeTest.cpp, строка 592 · prototype

```
Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234785"></a>

## __anone0e86f4d0602

Source/Runtime/Core/Tests/Containers/DirectoryTreeTest.cpp, строка 615 · function

```
__anone0e86f4d0602()
```

Лямбда AST · строки 615–630

```
614 Захват лямбды — [&Tree, &IterKeys, &IterValues, &PtrIterKeys, &PtrIterValues]
616 Вызывает IterKeys.Reset()
617 Вызывает IterValues.Reset()
618 Цикл — for (TDirectoryTree<FMoveConstructOnly>::FIterator Iter(Tree.CreateIterator()); Iter; ++Iter)
620   Вызывает IterKeys.Emplace(Iter->Key)
621   Вызывает IterValues.Add(&Iter->Value)
623 Вызывает PtrIterKeys.Reset()
624 Вызывает PtrIterValues.Reset()
625 Цикл — for (TDirectoryTree<FMoveConstructOnly>::FPointerIterator PtrIter(Tree.CreateIteratorForImplied()); PtrIter; ++PtrIter)
627   Вызывает PtrIterKeys.Emplace(PtrIter->Key)
628   Вызывает PtrIterValues.Add(PtrIter->Value)
```

<a id="sym-1234786"></a>

## Reset

Source/Runtime/Core/Tests/Containers/DirectoryTreeTest.cpp, строка 632 · prototype

```
Children. Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234787"></a>

## Reset

Source/Runtime/Core/Tests/Containers/DirectoryTreeTest.cpp, строка 641 · prototype

```
Children. Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234788"></a>

## Reset

Source/Runtime/Core/Tests/Containers/DirectoryTreeTest.cpp, строка 649 · prototype

```
Children. Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234789"></a>

## Reset

Source/Runtime/Core/Tests/Containers/DirectoryTreeTest.cpp, строка 658 · prototype

```
Children. Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234790"></a>

## ReadIterPairs

Source/Runtime/Core/Tests/Containers/DirectoryTreeTest.cpp, строка 664 · prototype

```
ReadIterPairs()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234791"></a>

## Empty

Source/Runtime/Core/Tests/Containers/DirectoryTreeTest.cpp, строка 670 · prototype

```
Tree. Empty()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234792"></a>

## Reset

Source/Runtime/Core/Tests/Containers/DirectoryTreeTest.cpp, строка 679 · prototype

```
Children. Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234793"></a>

## Reset

Source/Runtime/Core/Tests/Containers/DirectoryTreeTest.cpp, строка 694 · prototype

```
Children. Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234794"></a>

## ReadIterPairs

Source/Runtime/Core/Tests/Containers/DirectoryTreeTest.cpp, строка 701 · prototype

```
ReadIterPairs()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234795"></a>

## Empty

Source/Runtime/Core/Tests/Containers/DirectoryTreeTest.cpp, строка 707 · prototype

```
Tree. Empty()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234796"></a>

## Reset

Source/Runtime/Core/Tests/Containers/DirectoryTreeTest.cpp, строка 710 · prototype

```
Children. Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234797"></a>

## Reset

Source/Runtime/Core/Tests/Containers/DirectoryTreeTest.cpp, строка 716 · prototype

```
Children. Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234798"></a>

## Reset

Source/Runtime/Core/Tests/Containers/DirectoryTreeTest.cpp, строка 721 · prototype

```
Children. Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234799"></a>

## Reset

Source/Runtime/Core/Tests/Containers/DirectoryTreeTest.cpp, строка 728 · prototype

```
Children. Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234800"></a>

## ReadIterPairs

Source/Runtime/Core/Tests/Containers/DirectoryTreeTest.cpp, строка 735 · prototype

```
ReadIterPairs()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234801"></a>

## Empty

Source/Runtime/Core/Tests/Containers/DirectoryTreeTest.cpp, строка 745 · prototype

```
Tree. Empty()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234802"></a>

## ReadIterPairs

Source/Runtime/Core/Tests/Containers/DirectoryTreeTest.cpp, строка 812 · prototype

```
ReadIterPairs()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234803"></a>

## Reset

Source/Runtime/Core/Tests/Containers/DirectoryTreeTest.cpp, строка 857 · prototype

```
Children. Reset()
```

Комментарий исходника

```
Case: Requested path is an implied path that is a stored child in the tree.
```

<a id="sym-1234804"></a>

## Reset

Source/Runtime/Core/Tests/Containers/DirectoryTreeTest.cpp, строка 862 · prototype

```
Children. Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234805"></a>

## Reset

Source/Runtime/Core/Tests/Containers/DirectoryTreeTest.cpp, строка 867 · prototype

```
Children. Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234806"></a>

## Reset

Source/Runtime/Core/Tests/Containers/DirectoryTreeTest.cpp, строка 872 · prototype

```
Children. Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234807"></a>

## Reset

Source/Runtime/Core/Tests/Containers/DirectoryTreeTest.cpp, строка 878 · prototype

```
Children. Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234808"></a>

## Reset

Source/Runtime/Core/Tests/Containers/DirectoryTreeTest.cpp, строка 883 · prototype

```
Children. Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234809"></a>

## Reset

Source/Runtime/Core/Tests/Containers/DirectoryTreeTest.cpp, строка 891 · prototype

```
Children. Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234810"></a>

## Reset

Source/Runtime/Core/Tests/Containers/DirectoryTreeTest.cpp, строка 897 · prototype

```
Children. Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234811"></a>

## Reset

Source/Runtime/Core/Tests/Containers/DirectoryTreeTest.cpp, строка 909 · prototype

```
Children. Reset()
```

Комментарий исходника

```
Case: Requested path is an implied path that is not a stored child in the tree - it is an in-between dir in a
relpath - and it has an implied child
```

<a id="sym-1234812"></a>

## Reset

Source/Runtime/Core/Tests/Containers/DirectoryTreeTest.cpp, строка 914 · prototype

```
Children. Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234813"></a>

## Reset

Source/Runtime/Core/Tests/Containers/DirectoryTreeTest.cpp, строка 919 · prototype

```
Children. Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234814"></a>

## Reset

Source/Runtime/Core/Tests/Containers/DirectoryTreeTest.cpp, строка 924 · prototype

```
Children. Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234815"></a>

## Reset

Source/Runtime/Core/Tests/Containers/DirectoryTreeTest.cpp, строка 930 · prototype

```
Children. Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234816"></a>

## Reset

Source/Runtime/Core/Tests/Containers/DirectoryTreeTest.cpp, строка 935 · prototype

```
Children. Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234817"></a>

## Reset

Source/Runtime/Core/Tests/Containers/DirectoryTreeTest.cpp, строка 942 · prototype

```
Children. Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234818"></a>

## Reset

Source/Runtime/Core/Tests/Containers/DirectoryTreeTest.cpp, строка 948 · prototype

```
Children. Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234819"></a>

## Reset

Source/Runtime/Core/Tests/Containers/DirectoryTreeTest.cpp, строка 959 · prototype

```
Children. Reset()
```

Комментарий исходника

```
Case: Requested path is a non-existent sibling path of an implied path that is not a stored
path.
```

<a id="sym-1234820"></a>

## Reset

Source/Runtime/Core/Tests/Containers/DirectoryTreeTest.cpp, строка 969 · prototype

```
Children. Reset()
```

Комментарий исходника

```
Case: Requested path is an implied path that is not a stored child in the tree - it is an in-between dir in a
relpath - and it has an added child
```

<a id="sym-1234821"></a>

## Reset

Source/Runtime/Core/Tests/Containers/DirectoryTreeTest.cpp, строка 974 · prototype

```
Children. Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234822"></a>

## Reset

Source/Runtime/Core/Tests/Containers/DirectoryTreeTest.cpp, строка 979 · prototype

```
Children. Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234823"></a>

## Reset

Source/Runtime/Core/Tests/Containers/DirectoryTreeTest.cpp, строка 984 · prototype

```
Children. Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234824"></a>

## Reset

Source/Runtime/Core/Tests/Containers/DirectoryTreeTest.cpp, строка 990 · prototype

```
Children. Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234825"></a>

## Reset

Source/Runtime/Core/Tests/Containers/DirectoryTreeTest.cpp, строка 995 · prototype

```
Children. Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234826"></a>

## Reset

Source/Runtime/Core/Tests/Containers/DirectoryTreeTest.cpp, строка 1001 · prototype

```
Children. Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234827"></a>

## Reset

Source/Runtime/Core/Tests/Containers/DirectoryTreeTest.cpp, строка 1007 · prototype

```
Children. Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234828"></a>

## Reset

Source/Runtime/Core/Tests/Containers/DirectoryTreeTest.cpp, строка 1016 · prototype

```
Children. Reset()
```

Комментарий исходника

```
Case: Requested path is an added path and it has an added child and an implied child
```

<a id="sym-1234829"></a>

## Reset

Source/Runtime/Core/Tests/Containers/DirectoryTreeTest.cpp, строка 1021 · prototype

```
Children. Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234830"></a>

## Reset

Source/Runtime/Core/Tests/Containers/DirectoryTreeTest.cpp, строка 1027 · prototype

```
Children. Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234831"></a>

## Reset

Source/Runtime/Core/Tests/Containers/DirectoryTreeTest.cpp, строка 1032 · prototype

```
Children. Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234832"></a>

## Reset

Source/Runtime/Core/Tests/Containers/DirectoryTreeTest.cpp, строка 1042 · prototype

```
Children. Reset()
```

Комментарий исходника

```
Case: Requested path is an added path and it has only an implied child
```

<a id="sym-1234833"></a>

## Reset

Source/Runtime/Core/Tests/Containers/DirectoryTreeTest.cpp, строка 1047 · prototype

```
Children. Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234834"></a>

## Reset

Source/Runtime/Core/Tests/Containers/DirectoryTreeTest.cpp, строка 1052 · prototype

```
Children. Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234835"></a>

## Reset

Source/Runtime/Core/Tests/Containers/DirectoryTreeTest.cpp, строка 1057 · prototype

```
Children. Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234836"></a>

## Empty

Source/Runtime/Core/Tests/Containers/DirectoryTreeTest.cpp, строка 1067 · prototype

```
Tree. Empty()
```

Комментарий исходника

```
Case: Requesting !ImpliedChildren and !Recursive on a path with an implied child, should report
the added path children of the Implied child
```

<a id="sym-1234837"></a>

## Reset

Source/Runtime/Core/Tests/Containers/DirectoryTreeTest.cpp, строка 1072 · prototype

```
Children. Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234838"></a>

## Add

Source/Runtime/Core/Tests/Containers/HashTableTest.cpp, строка 15 · prototype

```
A. Add(GetTypeHash (& Values[i]),i)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234839"></a>

## __anon8c642ed40102

Source/Runtime/Core/Tests/Containers/HashTableTest.cpp, строка 25 · function

```
__anon8c642ed40102(const FHashTable& Table, int32 TargetIndex)
```

Лямбда AST · строки 25–34

```
24 Захват лямбды — [&Values]
26 Цикл — for (int32 Index = Table.First(GetTypeHash(&Values[TargetIndex])); Table.IsValid(Index); Index = Table.Next(Index))
28   Если (Index == TargetIndex)
30     Возвращает true
33 Возвращает false
```

<a id="sym-1234840"></a>

## CHECK_FALSE

Source/Runtime/Core/Tests/Containers/HashTableTest.cpp, строка 37 · prototype

```
CHECK_FALSE(Find (A,i))
```

[Одноимённые определения макроса](macros.md#macro-177)

Употребления имени в той же области · [строка 96](symbols-1190.md#sym-1189541) · [строка 28](symbols-1235.md#sym-1234326) · [строка 122](symbols-1237.md#sym-1236965) · [строка 30](symbols-1237.md#sym-1236970)

<a id="sym-1234841"></a>

## CHECK

Source/Runtime/Core/Tests/Containers/HashTableTest.cpp, строка 38 · prototype

```
CHECK(Find (B,i))
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 97](symbols-1190.md#sym-1189541) · [строка 108](symbols-1190.md#sym-1189542) · [строка 1431](symbols-1192.md#sym-1191621) · [строка 154](symbols-1235.md#sym-1234334)

<a id="sym-1234842"></a>

## Add

Source/Runtime/Core/Tests/Containers/HashTableTest.cpp, строка 49 · prototype

```
Table. Add(GetTypeHash (& Values[i]),i)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234843"></a>

## __anon8c642ed40202

Source/Runtime/Core/Tests/Containers/HashTableTest.cpp, строка 53 · function

```
__anon8c642ed40202(const FHashTable& Table, int32 TargetIndex)
```

Лямбда AST · строки 53–62

```
52 Захват лямбды — [&Values]
54 Цикл — for (int32 Index = Table.First(GetTypeHash(&Values[TargetIndex])); Table.IsValid(Index); Index = Table.Next(Index))
56   Если (Index == TargetIndex)
58     Возвращает true
61 Возвращает false
```

<a id="sym-1234844"></a>

## CHECK

Source/Runtime/Core/Tests/Containers/HashTableTest.cpp, строка 65 · prototype

```
CHECK(Find (Table,i))
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 97](symbols-1190.md#sym-1189541) · [строка 108](symbols-1190.md#sym-1189542) · [строка 1431](symbols-1192.md#sym-1191621) · [строка 154](symbols-1235.md#sym-1234334)

<a id="sym-1234845"></a>

## CHECK

Source/Runtime/Core/Tests/Containers/HashTableTest.cpp, строка 71 · prototype

```
CHECK(Find (Table,i))
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 97](symbols-1190.md#sym-1189541) · [строка 108](symbols-1190.md#sym-1189542) · [строка 1431](symbols-1192.md#sym-1191621) · [строка 154](symbols-1235.md#sym-1234334)

<a id="sym-1234846"></a>

## Test::TestCompareCache

Source/Runtime/Core/Tests/Containers/LruCacheTest.cpp, строка 11 · function

```
void Test::TestCompareCache(const TLruCache<KeyType,ValueType> & CacheA,const TLruCache<KeyType,ValueType> & CacheB)
```

AST · строки 11–29

```
13 Вызывает CHECK(CacheA.GetLeastRecentKey() == CacheB.GetLeastRecentKey())
15 Объявляет — TArray<KeyType> KeysA;
16 Вызывает CacheA.GetKeys(KeysA)
18 Объявляет — TArray<KeyType> KeysB;
19 Вызывает CacheB.GetKeys(KeysB)
20 Вызывает CHECK(KeysA == KeysB)
22 Перебор — for (auto Key : KeysA)
24   Объявляет — const ValueType* ValuePtr = CacheA.Find(Key);
25   Объявляет — const ValueType* ValueCopyPtr = CacheB.Find(Key);
26   Вызывает CHECK(ValuePtr != ValueCopyPtr)
27   Вызывает CHECK(*ValuePtr == *ValueCopyPtr)
```

<a id="sym-1234847"></a>

## RemoveLeastRecent

Source/Runtime/Core/Tests/Containers/LruCacheTest.cpp, строка 74 · prototype

```
Cache. RemoveLeastRecent()
```

Комментарий исходника

```
Remove LeastRecent entry(2)
```

<a id="sym-1234848"></a>

## CacheCopy

Source/Runtime/Core/Tests/Containers/LruCacheTest.cpp, строка 99 · prototype

```
TLruCache<int32,FString> CacheCopy(Cache)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234849"></a>

## Test::TestCompareCache

Source/Runtime/Core/Tests/Containers/LruCacheTest.cpp, строка 103 · prototype

```
Test::TestCompareCache(Cache,CacheCopy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234850"></a>

## Test::TestCompareCache

Source/Runtime/Core/Tests/Containers/LruCacheTest.cpp, строка 111 · prototype

```
Test::TestCompareCache(Cache,CacheCopy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234851"></a>

## CacheCopy

Source/Runtime/Core/Tests/Containers/LruCacheTest.cpp, строка 123 · prototype

```
TLruCache<int32,FString> CacheCopy(Cache)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234852"></a>

## Test::TestCompareCache

Source/Runtime/Core/Tests/Containers/LruCacheTest.cpp, строка 124 · prototype

```
Test::TestCompareCache(Cache,CacheCopy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234853"></a>

## Test::TestCompareCache

Source/Runtime/Core/Tests/Containers/LruCacheTest.cpp, строка 138 · prototype

```
Test::TestCompareCache(Cache,CacheCopy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234854"></a>

## CacheCopy

Source/Runtime/Core/Tests/Containers/LruCacheTest.cpp, строка 150 · prototype

```
TLruCache<int32,FString> CacheCopy(Cache)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234855"></a>

## MovedCache

Source/Runtime/Core/Tests/Containers/LruCacheTest.cpp, строка 151 · prototype

```
TLruCache<int32,FString> MovedCache(MoveTemp (Cache))
```

Реализация для этой записи пока не установлена.

<a id="sym-1234856"></a>

## Test::TestCompareCache

Source/Runtime/Core/Tests/Containers/LruCacheTest.cpp, строка 153 · prototype

```
Test::TestCompareCache(CacheCopy,MovedCache)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234857"></a>

## CacheCopy

Source/Runtime/Core/Tests/Containers/LruCacheTest.cpp, строка 165 · prototype

```
TLruCache<int32,FString> CacheCopy(Cache)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234858"></a>

## Test::TestCompareCache

Source/Runtime/Core/Tests/Containers/LruCacheTest.cpp, строка 169 · prototype

```
Test::TestCompareCache(CacheCopy,MovedCache)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234859"></a>

## TMapTestHelper::TMapTestHelper

Source/Runtime/Core/Tests/Containers/MapTest.cpp, строка 39 · function

```
TMapTestHelper::TMapTestHelper()
```

AST с фрагментами · строки 39–472

```
41 Вызывает SECTION("Default Constructor")
43 Объявляет — MapType<int, int> Map;
44 Вызывает CHECK(Map.Num() == 0)
46 Объявляет — MultiMapType<int, int> MultiMap;
47 Вызывает CHECK(MultiMap.Num() == 0)
50 Вызывает SECTION("Iterator Test")
52 Объявляет — MapType<int, int> MapUnderTest;
54 Вызывает MapUnderTest.Add(5, 55)
55 Вызывает MapUnderTest.Add(1, 11)
56 Вызывает MapUnderTest.Add(3, 33)
57 Вызывает MapUnderTest.Add(4, 44)
59 Объявляет — int VisitedItemsCount = 0;
60 Цикл — for (auto It = MapUnderTest.CreateIterator(); It; ++It)
62   Операция — ++VisitedItemsCount
63   Если (It->Key == 1)
65     Вызывает It.RemoveCurrent()
69 Вызывает CHECK(MapUnderTest.Num() == 3)
71 Вызывает CHECK(VisitedItemsCount == 4)
73 Вызывает CHECK(MapUnderTest.Find(5) != nullptr)
74 Вызывает CHECK(MapUnderTest.Find(1) == nullptr)
75 Вызывает CHECK(MapUnderTest.Find(3) != nullptr)
76 Вызывает CHECK(MapUnderTest.Find(4) != nullptr)
79 Вызывает SECTION("Multi Map Test")
81 Объявляет — const int32 Keys = 100;
82 Объявляет — const int32 Values = 10;
84 Объявляет — MultiMapType<int, int> MultiMap;
86 Цикл — for (int32 Value = 0; Value < Values; ++Value)
88   Цикл — for (int32 Key = 0; Key < Keys; ++Key)
90     Вызывает MultiMap.Add(Key, (Key << 16) + Value)
94 Вызывает CHECK(MultiMap.Num() == Keys * Values)
97 Объявляет — int32 ValueCount = 0;
98 Цикл — for (auto KeyIter = MultiMap.CreateKeyIterator(3); KeyIter; ++KeyIter)
100   Операция — ++ValueCount
103 Вызывает CHECK(ValueCount == Values)
106 Цикл — for (int32 Key = 0; Key < Keys; ++Key)
108   Вызывает CHECK(MultiMap.Remove(Key) == Values)
109   Вызывает CHECK(MultiMap.Num() == Values * (Keys - (Key + 1)))
113 Вызывает SECTION("Very Specific broken sequence for multi map remove")
115 Объявляет — MultiMapType<int, int> Map;
117 Вызывает Map.Add(70, 1)
118 Вызывает Map.Add(8, 3)
119 Вызывает Map.Add(88, 4)
120 Вызывает Map.Add(30, 6)
121 Вызывает Map.Add(103, 9)
122 Вызывает Map.Add(6, 10)
123 Вызывает Map.Add(0, 12)
124 Вызывает Map.Add(62, 15)
125 Вызывает Map.Add(78, 24)
126 Вызывает Map.Add(70, 30)
127 Вызывает Map.Add(53, 40)
128 Вызывает Map.Add(53, 41)
129 Вызывает Map.Add(72, 44)
130 Вызывает Map.Add(72, 47)
131 Вызывает Map.Add(8, 48)
132 Вызывает Map.Add(8, 49)
133 Вызывает Map.Add(70, 54)
134 Вызывает Map.Add(70, 55)
135 Вызывает Map.Add(53, 56)
136 Вызывает Map.Add(53, 57)
137 Вызывает Map.Add(78, 59)
138 Вызывает Map.Add(93, 64)
139 Вызывает Map.Add(93, 65)
140 Вызывает Map.Add(28, 67)
141 Вызывает Map.Add(28, 68)
142 Вызывает Map.Add(28, 72)
143 Вызывает Map.Add(28, 73)
144 Вызывает Map.Add(30, 74)
145 Вызывает Map.Add(30, 75)
146 Вызывает Map.Add(93, 76)
147 Вызывает Map.Add(93, 77)
148 Вызывает Map.Add(88, 78)
149 Вызывает Map.Add(88, 79)
150 Вызывает Map.Add(93, 80)
151 Вызывает Map.Add(93, 81)
152 Вызывает Map.Add(90, 82)
153 Вызывает Map.Add(90, 83)
154 Вызывает Map.Add(66, 84)
155 Вызывает Map.Add(2, 86)
156 Вызывает Map.Add(64, 91)
157 Вызывает Map.Add(2, 94)
158 Вызывает Map.Add(2, 106)
159 Вызывает Map.Add(2, 107)
160 Вызывает Map.Add(66, 108)
161 Вызывает Map.Add(64, 111)
162 Вызывает Map.Add(103, 117)
163 Вызывает Map.Add(104, 118)
164 Вызывает Map.Add(60, 120)
165 Вызывает Map.Add(60, 121)
166 Вызывает Map.Add(62, 123)
167 Вызывает Map.Add(93, 132)
168 Вызывает Map.Add(90, 134)
169 Вызывает Map.Add(52, 138)
170 Вызывает Map.Add(52, 139)
171 Вызывает Map.Add(52, 140)
172 Вызывает Map.Add(52, 141)
173 Вызывает Map.Add(52, 142)
174 Вызывает Map.Add(52, 143)
175 Вызывает Map.Add(52, 144)
176 Вызывает Map.Add(52, 145)
177 Вызывает Map.Add(52, 146)
178 Вызывает Map.Add(52, 147)
179 Вызывает Map.Add(52, 148)
180 Вызывает Map.Add(52, 149)
181 Вызывает Map.Add(52, 150)
182 Вызывает Map.Add(52, 151)
183 Вызывает Map.Add(52, 152)
184 Вызывает Map.Add(52, 153)
185 Вызывает Map.Add(52, 156)
186 Вызывает Map.Add(102, 158)
187 Вызывает Map.Add(8, 160)
188 Вызывает Map.Add(8, 162)
189 Вызывает Map.Add(68, 165)
190 Вызывает Map.Add(53, 172)
191 Вызывает Map.Add(54, 174)
192 Вызывает Map.Add(54, 175)
193 Вызывает Map.Add(54, 177)
194 Вызывает Map.Add(102, 178)
195 Вызывает Map.Add(102, 179)
196 Вызывает Map.Add(53, 181)
197 Вызывает Map.Add(53, 182)
198 Вызывает Map.Add(53, 183)
199 Вызывает Map.Add(52, 184)
200 Вызывает Map.Add(52, 185)
201 Вызывает Map.Add(68, 186)
202 Вызывает Map.Add(68, 187)
203 Вызывает Map.Add(54, 188)
204 Вызывает Map.Add(54, 189)
205 Вызывает Map.Add(54, 190)
206 Вызывает Map.Add(54, 191)
207 Вызывает Map.Add(53, 192)
208 Вызывает Map.Add(53, 193)
209 Вызывает Map.Add(53, 194)
210 Вызывает Map.Add(53, 195)
211 Вызывает Map.Add(8, 196)
212 Вызывает Map.Add(68, 198)
213 Вызывает Map.Add(30, 201)
214 Вызывает Map.Add(90, 203)
215 Вызывает Map.Add(6, 204)
216 Вызывает Map.Add(104, 207)
217 Вызывает Map.Add(60, 209)
218 Вызывает Map.Add(2, 210)
219 Вызывает Map.Add(52, 212)
220 Вызывает Map.Add(52, 213)
221 Вызывает Map.Add(52, 214)
222 Вызывает Map.Add(52, 215)
223 Вызывает Map.Add(52, 216)
224 Вызывает Map.Add(52, 217)
225 Вызывает Map.Add(52, 218)
226 Вызывает Map.Add(52, 219)
227 Вызывает Map.Add(52, 221)
228 Вызывает Map.Add(10, 222)
229 Вызывает Map.Add(10, 223)
230 Вызывает Map.Add(10, 224)
231 Вызывает Map.Add(10, 225)
232 Вызывает Map.Add(10, 227)
233 Вызывает Map.Add(54, 228)
234 Вызывает Map.Add(54, 229)
235 Вызывает Map.Add(53, 230)
236 Вызывает Map.Add(53, 231)
237 Вызывает Map.Add(53, 232)
238 Вызывает Map.Add(53, 233)
239 Вызывает Map.Add(54, 234)
240 Вызывает Map.Add(54, 235)
241 Вызывает Map.Add(10, 238)
242 Вызывает Map.Add(10, 239)
243 Вызывает Map.Add(53, 241)
244 Вызывает Map.Add(54, 242)
245 Вызывает Map.Add(54, 246)
246 Вызывает Map.Add(54, 247)
247 Вызывает Map.Add(54, 248)
248 Вызывает Map.Add(54, 249)
249 Вызывает Map.Add(53, 254)
250 Вызывает Map.Add(53, 256)
251 Вызывает Map.Add(53, 257)
252 Вызывает Map.Add(28, 258)
253 Вызывает Map.Add(28, 259)
254 Вызывает Map.Add(93, 262)
255 Вызывает Map.Add(88, 265)
256 Вызывает Map.Add(28, 266)
257 Вызывает Map.Add(28, 267)
258 Вызывает Map.Add(6, 281)
259 Вызывает Map.Add(60, 283)
260 Вызывает Map.Add(2, 284)
261 Вызывает Map.Add(2, 285)
262 Вызывает Map.Add(104, 288)
263 Вызывает Map.Add(104, 289)
264 Вызывает Map.Add(103, 291)
265 Вызывает Map.Add(5, 292)
266 Вызывает Map.Add(5, 293)
267 Вызывает Map.Add(6, 296)
268 Вызывает Map.Add(6, 297)
269 Вызывает Map.Add(0, 298)
270 Вызывает Map.Add(0, 299)
271 Вызывает Map.Add(5, 305)
272 Вызывает Map.Add(5, 306)
273 Вызывает Map.Add(103, 308)
274 Вызывает Map.Add(103, 309)
275 Вызывает Map.Add(104, 310)
276 Вызывает Map.Add(104, 311)
277 Вызывает Map.Add(3, 312)
278 Вызывает Map.Add(3, 315)
279 Вызывает Map.Add(2, 323)
280 Вызывает Map.Add(0, 324)
281 Вызывает Map.Add(0, 326)
282 Вызывает Map.Add(0, 327)
283 Вызывает Map.Add(0, 329)
284 Вызывает Map.Add(0, 331)
285 Вызывает Map.Add(2, 350)
286 Вызывает Map.Add(2, 351)
287 Вызывает Map.Add(60, 353)
288 Вызывает Map.Add(10, 355)
289 Вызывает Map.Add(102, 357)
290 Вызывает Map.Add(103, 359)
291 Вызывает Map.Add(6, 360)
292 Вызывает Map.Add(2, 362)
293 Вызывает Map.Add(2, 363)
294 Вызывает Map.Add(2, 364)
295 Вызывает Map.Add(2, 365)
296 Вызывает Map.Add(2, 366)
297 Вызывает Map.Add(2, 367)
298 Вызывает Map.Add(64, 369)
299 Вызывает Map.Add(64, 372)
300 Вызывает Map.Add(60, 376)
303 Вызывает Map.Remove(70)
304 Вызывает Map.Add(120, 54)
305 Вызывает Map.Add(120, 30)
306 Вызывает Map.Remove(2)
307 Вызывает Map.Add(123, 366)
308 Вызывает Map.Add(123, 365)
309 Вызывает Map.Add(123, 364)
310 Вызывает Map.Add(123, 363)
311 Вызывает Map.Add(123, 362)
312 Вызывает Map.Add(123, 351)
313 Вызывает Map.Add(123, 350)
314 Вызывает Map.Add(123, 323)
315 Вызывает Map.Add(2, 285)
316 Вызывает Map.Add(123, 210)
317 Вызывает Map.Add(123, 107)
318 Вызывает Map.Add(123, 106)
319 Вызывает Map.Add(2, 94)
320 Вызывает Map.Add(123, 86)
321 Вызывает Map.Remove(120)
322 Вызывает Map.Remove(2)
323 Вызывает Map.Remove(123)
324 Вызывает Map.Add(129, 323)
325 Вызывает Map.Add(129, 350)
326 Вызывает Map.Add(129, 351)
327 Вызывает Map.Add(129, 362)
328 Вызывает Map.Add(129, 363)
329 Вызывает Map.Add(129, 364)
330 Вызывает Map.Add(129, 365)
331 Вызывает Map.Add(129, 366)
332 Вызывает Map.Remove(0)
333 Вызывает Map.Add(131, 326)
334 Вызывает Map.Add(131, 329)
335 Вызывает Map.Add(131, 331)
336 Вызывает Map.Add(131, 299)
337 Вызывает Map.Add(131, 298)
338 Вызывает Map.Add(131, 12)
339 Вызывает Map.Remove(129)
340 Вызывает Map.Add(132, 323)
341 Вызывает Map.Add(132, 350)
342 Вызывает Map.Add(132, 351)
343 Вызывает Map.Add(132, 364)
344 Вызывает Map.Remove(131)
345 Вызывает Map.Add(135, 326)
346 Вызывает Map.Add(135, 329)
347 Вызывает Map.Remove(132)
348 Вызывает Map.Add(132, 323)
349 Вызывает Map.Add(132, 350)
350 Вызывает Map.Remove(104)
351 Вызывает Map.Add(139, 311)
352 Вызывает Map.Add(138, 288)
353 Вызывает Map.Add(139, 207)
354 Вызывает Map.Add(138, 118)
355 Вызывает Map.Remove(132)
356 Вызывает Map.Remove(139)
357 Вызывает Map.Remove(138)
358 Вызывает Map.Remove(135)
359 Вызывает Map.Remove(6)
360 Вызывает Map.Add(149, 204)
361 Вызывает Map.Add(149, 10)
362 Вызывает Map.Remove(5)
363 Вызывает Map.Remove(149)
364 Вызывает Map.Remove(28)
365 Вызывает Map.Add(155, 266)
366 Вызывает Map.Add(28, 259)
367 Вызывает Map.Add(155, 258)
368 Вызывает Map.Add(28, 67)
369 Вызывает Map.Remove(88)
370 Вызывает Map.Add(88, 78)
371 Вызывает Map.Add(88, 4)
372 Вызывает Map.Remove(28)
373 Вызывает Map.Remove(88)
374 Вызывает Map.Remove(54)
375 Вызывает Map.Add(163, 248)
376 Вызывает Map.Add(162, 247)
377 Вызывает Map.Add(163, 246)
378 Вызывает Map.Add(162, 242)
379 Вызывает Map.Add(163, 235)
380 Вызывает Map.Add(163, 234)
381 Вызывает Map.Add(162, 229)
382 Вызывает Map.Add(162, 228)
383 Вызывает Map.Add(162, 191)
384 Вызывает Map.Add(162, 190)
385 Вызывает Map.Add(162, 177)
386 Вызывает Map.Add(162, 174)
387 Вызывает Map.Remove(10)
388 Вызывает Map.Add(10, 225)
389 Вызывает Map.Add(164, 355)
390 Вызывает Map.Add(164, 224)
391 Вызывает Map.Add(10, 223)
392 Вызывает Map.Remove(162)
393 Вызывает Map.Add(166, 229)
394 Вызывает Map.Add(166, 228)
395 Вызывает Map.Add(166, 242)
396 Вызывает Map.Add(166, 247)
397 Вызывает Map.Remove(164)
398 Вызывает Map.Remove(166)
399 Вызывает Map.Remove(163)
400 Вызывает Map.Remove(52)
401 Вызывает Map.Add(174, 219)
402 Вызывает Map.Add(174, 217)
403 Вызывает Map.Add(174, 216)
404 Вызывает Map.Add(174, 213)
405 Вызывает Map.Add(174, 212)
406 Вызывает Map.Add(174, 185)
407 Вызывает Map.Add(174, 184)
408 Вызывает Map.Add(174, 156)
409 Вызывает Map.Add(174, 153)
410 Вызывает Map.Add(174, 152)
411 Вызывает Map.Add(174, 151)
412 Вызывает Map.Add(174, 150)
413 Вызывает Map.Add(174, 149)
414 Вызывает Map.Add(174, 148)
415 Вызывает Map.Add(174, 147)
416 Вызывает Map.Add(174, 146)
417 Вызывает Map.Add(174, 145)
418 Вызывает Map.Add(174, 144)
419 Вызывает Map.Add(174, 143)
420 Вызывает Map.Add(174, 142)
421 Вызывает Map.Add(174, 141)
422 Вызывает Map.Add(174, 140)
423 Вызывает Map.Add(174, 139)
424 Вызывает Map.Add(174, 138)
425 Вызывает Map.Remove(60)
426 Вызывает Map.Add(177, 209)
427 Вызывает Map.Add(177, 353)
428 Вызывает Map.Add(177, 376)
429 Вызывает Map.Add(177, 121)
430 Вызывает Map.Remove(174)
431 Вызывает Map.Add(179, 143)
432 Вызывает Map.Add(174, 142)
433 Вызывает Map.Add(174, 141)
434 Вызывает Map.Add(174, 140)
435 Вызывает Map.Add(174, 139)
436 Вызывает Map.Add(179, 144)
437 Вызывает Map.Add(179, 145)
438 Вызывает Map.Add(179, 146)
439 Вызывает Map.Add(179, 147)
440 Вызывает Map.Add(174, 148)
441 Вызывает Map.Add(174, 149)
442 Вызывает Map.Add(174, 152)
443 Вызывает Map.Add(174, 153)
444 Вызывает Map.Add(179, 156)
445 Вызывает Map.Add(179, 184)
446 Вызывает Map.Add(179, 185)
447 Вызывает Map.Add(178, 212)
448 Вызывает Map.Add(178, 213)
449 Вызывает Map.Add(178, 216)
450 Вызывает Map.Add(178, 219)
451 Вызывает Map.Remove(102)
452 Вызывает Map.Add(181, 178)
453 Вызывает Map.Add(181, 158)
454 Вызывает Map.Remove(178)
455 Вызывает Map.Remove(179)
456 Вызывает Map.Add(184, 147)
457 Вызывает Map.Add(184, 146)
458 Вызывает Map.Add(184, 144)
459 Вызывает Map.Add(184, 143)
460 Вызывает Map.Remove(174)
461 Вызывает Map.Add(187, 149)
462 Вызывает Map.Add(187, 148)
463 Вызывает Map.Add(187, 141)
464 Вызывает Map.Add(187, 142)
465 Вызывает Map.Remove(184)
466 Вызывает Map.Remove(187)
468 Вызывает CHECK(Map.Contains(53))
469 Вызывает Map.Remove(53)
470 Вызывает CHECK(!Map.Contains(53))
```

<a id="sym-1234860"></a>

## PagedArray::FDummyTestStruct::FDummyTestStruct

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 27 · prototype

```
PagedArray::FDummyTestStruct::FDummyTestStruct()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234861"></a>

## PagedArray::FDummyTestStruct::~FDummyTestStruct

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 28 · prototype

```
PagedArray::FDummyTestStruct::~FDummyTestStruct()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234862"></a>

## PagedArray::int32Token::Reset

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 38 · prototype

```
PagedArray::int32Token::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234863"></a>

## PagedArray::Reserve

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 46 · prototype

```
PagedArray. PagedArray::Reserve(ArrayType::MaxPerPage ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1234864"></a>

## PagedArray::int32Token::Reset

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 60 · prototype

```
PagedArray::int32Token::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234865"></a>

## PagedArray::Reserve

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 76 · prototype

```
PagedArray. PagedArray::Reserve(ArrayType::MaxPerPage ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1234866"></a>

## PagedArray::ArrayType::MaxPerPage

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 82 · prototype

```
PagedArray.Reserve (1+) PagedArray::ArrayType::MaxPerPage()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234867"></a>

## PagedArray::int32Token::Reset

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 96 · prototype

```
PagedArray::int32Token::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234868"></a>

## PagedArray::Reset

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 112 · prototype

```
PagedArray. PagedArray::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234869"></a>

## PagedArray::ArrayType::MaxPerPage

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 113 · prototype

```
PagedArray.Reserve (+1) PagedArray::ArrayType::MaxPerPage()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234870"></a>

## PagedArray::int32Token::Reset

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 126 · prototype

```
PagedArray::int32Token::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234871"></a>

## PagedArray::Add

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 134 · prototype

```
PagedArray. PagedArray::Add(Temp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234872"></a>

## PagedArray::int32Token::Reset

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 149 · prototype

```
PagedArray::int32Token::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234873"></a>

## PagedArray::int32Token::Reset

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 178 · prototype

```
PagedArray::int32Token::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234874"></a>

## PagedArray::int32Token::Reset

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 213 · prototype

```
PagedArray::int32Token::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234875"></a>

## PagedArray::Reset

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 217 · prototype

```
PagedArray. PagedArray::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234876"></a>

## PagedArray::Reset

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 228 · prototype

```
PagedArray. PagedArray::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234877"></a>

## PagedArray::ArrayType::MaxPerPage

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 233 · prototype

```
PagedArray.Reserve (* 6) PagedArray::ArrayType::MaxPerPage()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234878"></a>

## PagedArray::Reset

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 237 · prototype

```
PagedArray. PagedArray::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234879"></a>

## PagedArray::int32Token::Reset

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 248 · prototype

```
PagedArray::int32Token::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234880"></a>

## PagedArray::Reset

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 260 · prototype

```
PagedArray. PagedArray::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234881"></a>

## PagedArray::int32Token::Reset

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 278 · prototype

```
PagedArray::int32Token::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234882"></a>

## PagedArray::Empty

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 282 · prototype

```
PagedArray. PagedArray::Empty()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234883"></a>

## PagedArray::int32Token::Reset

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 295 · prototype

```
PagedArray::int32Token::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234884"></a>

## PagedArray::Empty

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 303 · prototype

```
PagedArray. PagedArray::Empty()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234885"></a>

## PagedArray::int32Token::Reset

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 318 · prototype

```
PagedArray::int32Token::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234886"></a>

## PagedArray::ArrayType::MaxPerPage

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 326 · prototype

```
PagedArray.Empty (+1) PagedArray::ArrayType::MaxPerPage()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234887"></a>

## PagedArray::ArrayType::MaxPerPage

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 333 · prototype

```
PagedArray.SetNum (* 3+1) PagedArray::ArrayType::MaxPerPage()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234888"></a>

## PagedArray::ArrayType::MaxPerPage

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 336 · prototype

```
PagedArray.Empty (+1) PagedArray::ArrayType::MaxPerPage()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234889"></a>

## PagedArray::Empty

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 341 · prototype

```
PagedArray. PagedArray::Empty(ArrayType::MaxPerPage ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1234890"></a>

## PagedArray::int32Token::Reset

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 361 · prototype

```
PagedArray::int32Token::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234891"></a>

## PagedArray::ArrayType::MaxPerPage

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 369 · prototype

```
PagedArray.Reset (+1) PagedArray::ArrayType::MaxPerPage()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234892"></a>

## PagedArray::ArrayType::MaxPerPage

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 374 · prototype

```
PagedArray.Empty (+1) PagedArray::ArrayType::MaxPerPage()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234893"></a>

## PagedArray::ArrayType::MaxPerPage

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 380 · prototype

```
PagedArray.SetNum (* 4) PagedArray::ArrayType::MaxPerPage()
```

Комментарий исходника

```
Requesting lower capacity through Reset or Empty DO NOT have the same effect: Empty shrinks
```

<a id="sym-1234894"></a>

## PagedArray::ArrayType::MaxPerPage

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 383 · prototype

```
PagedArray.Reset (+1) PagedArray::ArrayType::MaxPerPage()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234895"></a>

## PagedArray::ArrayType::MaxPerPage

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 388 · prototype

```
PagedArray.Empty (+1) PagedArray::ArrayType::MaxPerPage()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234896"></a>

## PagedArray::int32Token::Reset

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 399 · prototype

```
PagedArray::int32Token::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234897"></a>

## PagedArray::Reserve

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 404 · prototype

```
PagedArray. PagedArray::Reserve(ArrayType::MaxPerPage ())
```

Комментарий исходника

```
Single-page
```

<a id="sym-1234898"></a>

## PagedArray::Emplace

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 410 · prototype

```
PagedArray. PagedArray::Emplace(i)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234899"></a>

## PagedArray::ArrayType::MaxPerPage

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 420 · prototype

```
PagedArray.Reserve (* 2) PagedArray::ArrayType::MaxPerPage()
```

Комментарий исходника

```
Multi-page
```

<a id="sym-1234900"></a>

## PagedArray::int32Token::Reset

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 439 · prototype

```
PagedArray::int32Token::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234901"></a>

## PagedArray::Reserve

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 443 · prototype

```
PagedArray. PagedArray::Reserve(ArrayType::MaxPerPage ())
```

Комментарий исходника

```
Single-page
```

<a id="sym-1234902"></a>

## PagedArray::Emplace

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 447 · prototype

```
PagedArray. PagedArray::Emplace(i)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234903"></a>

## PagedArray::int32Token::Reset

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 471 · prototype

```
PagedArray::int32Token::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234904"></a>

## PagedArray::Reserve

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 475 · prototype

```
PagedArray. PagedArray::Reserve(ArrayType::MaxPerPage ())
```

Комментарий исходника

```
Single-page
```

<a id="sym-1234905"></a>

## PagedArray::Emplace

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 479 · prototype

```
PagedArray. PagedArray::Emplace(i)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234906"></a>

## PagedArray::int32Token::Reset

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 505 · prototype

```
PagedArray::int32Token::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234907"></a>

## PagedArray::Emplace

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 510 · prototype

```
PagedArray. PagedArray::Emplace(i)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234908"></a>

## PagedArray::int32Token::Reset

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 520 · prototype

```
PagedArray::int32Token::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234909"></a>

## PagedArray::ArrayType::MaxPerPage

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 530 · prototype

```
PagedArray.SetNum (-1) PagedArray::ArrayType::MaxPerPage()
```

Комментарий исходника

```
Single non-full page
```

<a id="sym-1234910"></a>

## PagedArray::SetNum

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 536 · prototype

```
PagedArray. PagedArray::SetNum(ArrayType::MaxPerPage ())
```

Комментарий исходника

```
Single full page
```

<a id="sym-1234911"></a>

## PagedArray::ArrayType::MaxPerPage

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 542 · prototype

```
PagedArray.SetNum (+1) PagedArray::ArrayType::MaxPerPage()
```

Комментарий исходника

```
Full page plus 1
```

<a id="sym-1234912"></a>

## PagedArray::SetNum

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 548 · prototype

```
PagedArray. PagedArray::SetNum(ArrayType::MaxPerPage ())
```

Комментарий исходника

```
Back to single full page
```

<a id="sym-1234913"></a>

## PagedArray::ArrayType::MaxPerPage

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 554 · prototype

```
PagedArray.SetNum (-1) PagedArray::ArrayType::MaxPerPage()
```

Комментарий исходника

```
Back to single non-full page
```

<a id="sym-1234914"></a>

## PagedArray::int32Token::Reset

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 565 · prototype

```
PagedArray::int32Token::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234915"></a>

## PagedArray::ArrayType::MaxPerPage

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 570 · prototype

```
PagedArray.SetNum (* 4-1) PagedArray::ArrayType::MaxPerPage()
```

Комментарий исходника

```
Add multiple pages in one go (non-full page)
```

<a id="sym-1234916"></a>

## PagedArray::ArrayType::MaxPerPage

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 576 · prototype

```
PagedArray.SetNum (* 6) PagedArray::ArrayType::MaxPerPage()
```

Комментарий исходника

```
Add multiple pages in one go (full page)
```

<a id="sym-1234917"></a>

## PagedArray::ArrayType::MaxPerPage

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 589 · prototype

```
PagedArray.SetNum (* 3-1) PagedArray::ArrayType::MaxPerPage()
```

Комментарий исходника

```
Remove multiple pages in one go (non-full page)
```

<a id="sym-1234918"></a>

## PagedArray::SetNum

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 600 · prototype

```
PagedArray. PagedArray::SetNum(ArrayType::MaxPerPage ())
```

Комментарий исходника

```
Remove multiple pages in one go (full page)
```

<a id="sym-1234919"></a>

## PagedArray::int32Token::Reset

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 616 · prototype

```
PagedArray::int32Token::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234920"></a>

## PagedArray::ArrayType::MaxPerPage

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 620 · prototype

```
PagedArray.SetNum (* 3) PagedArray::ArrayType::MaxPerPage()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234921"></a>

## PagedArray::Reset

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 625 · prototype

```
PagedArray. PagedArray::Reset()
```

Комментарий исходника

```
Reset and set same number of elements
```

<a id="sym-1234922"></a>

## PagedArray::ArrayType::MaxPerPage

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 628 · prototype

```
PagedArray.SetNum (* 3) PagedArray::ArrayType::MaxPerPage()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234923"></a>

## PagedArray::Reset

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 645 · prototype

```
PagedArray. PagedArray::Reset()
```

Комментарий исходника

```
Reset and set a greater number of elements
```

<a id="sym-1234924"></a>

## PagedArray::ArrayType::MaxPerPage

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 648 · prototype

```
PagedArray.SetNum (* 5) PagedArray::ArrayType::MaxPerPage()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234925"></a>

## PagedArray::CHECK

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 658 · prototype

```
PagedArray::CHECK(int32Token::EvenConstructionDestructionCalls (ArrayType::MaxPerPage ()* (3* 3+5)))
```

[Одноимённые определения макроса](macros.md#macro-174)

<a id="sym-1234926"></a>

## PagedArray::int32Token::Reset

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 667 · prototype

```
PagedArray::int32Token::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234927"></a>

## PagedArray::ArrayType::MaxPerPage

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 672 · prototype

```
PagedArray.SetNum (* 4-1) PagedArray::ArrayType::MaxPerPage()
```

Комментарий исходника

```
Add multiple pages in one go (non-full page)
```

<a id="sym-1234928"></a>

## PagedArray::ArrayType::MaxPerPage

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 685 · prototype

```
PagedArray.SetNum (* 6) PagedArray::ArrayType::MaxPerPage()
```

Комментарий исходника

```
Add multiple pages in one go (full page)
```

<a id="sym-1234929"></a>

## PagedArray::int32Token::Reset

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 702 · prototype

```
PagedArray::int32Token::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234930"></a>

## PagedArray::ArrayType::MaxPerPage

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 709 · prototype

```
PagedArray.SetNum (-1) PagedArray::ArrayType::MaxPerPage()
```

Комментарий исходника

```
Write content memory
```

<a id="sym-1234931"></a>

## PagedArray::SetZero

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 714 · prototype

```
PagedArray. PagedArray::SetZero()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234932"></a>

## PagedArray::ArrayType::MaxPerPage

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 726 · prototype

```
PagedArray.SetNum (* 3+1) PagedArray::ArrayType::MaxPerPage()
```

Комментарий исходника

```
Write content memory
```

<a id="sym-1234933"></a>

## PagedArray::SetZero

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 731 · prototype

```
PagedArray. PagedArray::SetZero()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234934"></a>

## PagedArray::int32Token::Reset

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 753 · prototype

```
PagedArray::int32Token::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234935"></a>

## PagedArray::SetNum

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 757 · prototype

```
PagedArray. PagedArray::SetNum(ArrayType::MaxPerPage ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1234936"></a>

## PagedArray::RemoveAtSwap

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 769 · prototype

```
PagedArray. PagedArray::RemoveAtSwap(Index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234937"></a>

## PagedArray::int32Token::Reset

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 786 · prototype

```
PagedArray::int32Token::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234938"></a>

## PagedArray::ArrayType::MaxPerPage

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 790 · prototype

```
PagedArray.SetNum (* 3+1) PagedArray::ArrayType::MaxPerPage()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234939"></a>

## PagedArray::RemoveAtSwap

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 802 · prototype

```
PagedArray. PagedArray::RemoveAtSwap(Index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234940"></a>

## PagedArray::int32Token::Reset

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 817 · prototype

```
PagedArray::int32Token::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234941"></a>

## PagedArray::Pop

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 822 · prototype

```
PagedArray. PagedArray::Pop()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234942"></a>

## PagedArray::SetNum

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 825 · prototype

```
PagedArray. PagedArray::SetNum(ArrayType::MaxPerPage ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1234943"></a>

## PagedArray::Pop

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 832 · prototype

```
PagedArray. PagedArray::Pop()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234944"></a>

## PagedArray::int32Token::Reset

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 847 · prototype

```
PagedArray::int32Token::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234945"></a>

## PagedArray::Reserve

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 852 · prototype

```
PagedArray. PagedArray::Reserve(ArrayType::MaxPerPage ())
```

Комментарий исходника

```
Single-page
```

<a id="sym-1234946"></a>

## PagedArray::Emplace

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 856 · prototype

```
PagedArray. PagedArray::Emplace(i)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234947"></a>

## PagedArray::OtherArray

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 858 · prototype

```
ArrayType PagedArray::OtherArray(PagedArray)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234948"></a>

## PagedArray::YetAnotherArray

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 879 · prototype

```
ArrayType PagedArray::YetAnotherArray(PagedArray)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234949"></a>

## PagedArray::int32Token::Reset

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 899 · prototype

```
PagedArray::int32Token::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234950"></a>

## PagedArray::Reserve

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 904 · prototype

```
PagedArray. PagedArray::Reserve(ArrayType::MaxPerPage ())
```

Комментарий исходника

```
Single-page
```

<a id="sym-1234951"></a>

## PagedArray::Emplace

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 908 · prototype

```
PagedArray. PagedArray::Emplace(i)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234952"></a>

## PagedArray::OtherArray

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 910 · prototype

```
ArrayType PagedArray::OtherArray(MoveTemp (PagedArray))
```

Реализация для этой записи пока не установлена.

<a id="sym-1234953"></a>

## PagedArray::Emplace

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 930 · prototype

```
PagedArray. PagedArray::Emplace(i)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234954"></a>

## PagedArray::YetAnotherArray

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 932 · prototype

```
ArrayType PagedArray::YetAnotherArray(MoveTemp (PagedArray))
```

Реализация для этой записи пока не установлена.

<a id="sym-1234955"></a>

## PagedArray::int32Token::Reset

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 957 · prototype

```
PagedArray::int32Token::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234956"></a>

## PagedArray::int32Token::Reset

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 994 · prototype

```
PagedArray::int32Token::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234957"></a>

## PagedArray::int32Token::Reset

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 1032 · prototype

```
PagedArray::int32Token::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234958"></a>

## PagedArray::Emplace

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 1039 · prototype

```
PagedArray. PagedArray::Emplace(i)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234959"></a>

## PagedArray::Emplace

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 1040 · prototype

```
OtherPagedArray. PagedArray::Emplace(i)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234960"></a>

## PagedArray::Pop

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 1051 · prototype

```
PagedArray. PagedArray::Pop()
```

Комментарий исходника

```
Verify same content with same page allocation
```

<a id="sym-1234961"></a>

## PagedArray::Pop

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 1058 · prototype

```
PagedArray. PagedArray::Pop(EAllowShrinking::No)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234962"></a>

## PagedArray::int32Token::Reset

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 1069 · prototype

```
PagedArray::int32Token::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234963"></a>

## PagedArray::Assign

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 1077 · prototype

```
PagedArray. PagedArray::Assign(TArray<int32Token>{})
```

Реализация для этой записи пока не установлена.

<a id="sym-1234964"></a>

## PagedArray::Assign

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 1078 · prototype

```
PagedArray. PagedArray::Assign(SourceArray)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234965"></a>

## PagedArray::Assign

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 1095 · prototype

```
PagedArray. PagedArray::Assign(SourceArray)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234966"></a>

## PagedArray::int32Token::Reset

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 1112 · prototype

```
PagedArray::int32Token::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234967"></a>

## PagedArray::ToArray

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 1118 · prototype

```
PagedArray. PagedArray::ToArray(DestinationArray)
```

Комментарий исходника

```
Empty copy
```

<a id="sym-1234968"></a>

## PagedArray::ToArray

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 1124 · prototype

```
PagedArray. PagedArray::ToArray(DestinationArray)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234969"></a>

## PagedArray::ToArray

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 1135 · prototype

```
PagedArray. PagedArray::ToArray(DestinationArray)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234970"></a>

## PagedArray::ToArray

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 1145 · prototype

```
PagedArray. PagedArray::ToArray(DestinationArray)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234971"></a>

## PagedArray::int32Token::Reset

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 1159 · prototype

```
PagedArray::int32Token::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234972"></a>

## PagedArray::MoveTemp

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 1165 · prototype

```
PagedArray::MoveTemp(PagedArray)
```

Комментарий исходника

```
Empty copy
```

<a id="sym-1234973"></a>

## PagedArray::MoveTemp

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 1171 · prototype

```
PagedArray::MoveTemp(PagedArray)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234974"></a>

## PagedArray::MoveTemp

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 1184 · prototype

```
PagedArray::MoveTemp(PagedArray)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234975"></a>

## PagedArray::MoveTemp

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 1195 · prototype

```
PagedArray::MoveTemp(PagedArray)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234976"></a>

## PagedArray::int32Token::Reset

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 1214 · prototype

```
PagedArray::int32Token::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234977"></a>

## PagedArray::Assign

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 1220 · prototype

```
OtherArray. PagedArray::Assign(PagedArray)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234978"></a>

## PagedArray::Assign

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 1236 · prototype

```
PagedArray. PagedArray::Assign(OtherArray)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234979"></a>

## PagedArray::Assign

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 1252 · prototype

```
OtherArray. PagedArray::Assign(PagedArray)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234980"></a>

## PagedArray::Assign

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 1268 · prototype

```
PagedArray. PagedArray::Assign(OtherArray)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234981"></a>

## PagedArray::int32Token::Reset

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 1291 · prototype

```
PagedArray::int32Token::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234982"></a>

## PagedArray::Append

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 1301 · prototype

```
PagedArray. PagedArray::Append(SourceArray)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234983"></a>

## PagedArray::Append

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 1305 · prototype

```
PagedArray. PagedArray::Append(OtherSourceArray)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234984"></a>

## PagedArray::Append

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 1325 · prototype

```
OtherArray. PagedArray::Append(SourceArray)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234985"></a>

## PagedArray::Append

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 1329 · prototype

```
OtherArray. PagedArray::Append(OtherSourceArray)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234986"></a>

## PagedArray::Append

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 1349 · prototype

```
PagedArray. PagedArray::Append(SourceArray)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234987"></a>

## PagedArray::Append

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 1353 · prototype

```
PagedArray. PagedArray::Append(OtherSourceArray)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234988"></a>

## PagedArray::Append

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 1373 · prototype

```
OtherArray. PagedArray::Append(SourceArray)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234989"></a>

## PagedArray::Append

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 1377 · prototype

```
OtherArray. PagedArray::Append(OtherSourceArray)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234990"></a>

## PagedArray::int32Token::Reset

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 1396 · prototype

```
PagedArray::int32Token::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234991"></a>

## PagedArray::int32Token::Reset

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 1428 · prototype

```
PagedArray::int32Token::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234992"></a>

## PagedArray::int32Token::Reset

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 1473 · prototype

```
PagedArray::int32Token::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234993"></a>

## PagedArray::MemoryWriter

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 1484 · prototype

```
FMemoryWriter PagedArray::MemoryWriter(Bytes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234994"></a>

## PagedArray::MemoryReader

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 1492 · prototype

```
FMemoryReader PagedArray::MemoryReader(Bytes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234995"></a>

## PagedArray::int32Token::Reset

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 1499 · prototype

```
PagedArray::int32Token::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1234996"></a>

## PagedArray::SetNum

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 1505 · prototype

```
SourcePagedArray. PagedArray::SetNum(ArrayType::MaxPerPage ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1234997"></a>

## PagedArray::MemoryWriter

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 1517 · prototype

```
FMemoryWriter PagedArray::MemoryWriter(Bytes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234998"></a>

## PagedArray::MemoryReader

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 1525 · prototype

```
FMemoryReader PagedArray::MemoryReader(Bytes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1234999"></a>

## PagedArray::int32Token::Reset

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 1533 · prototype

```
PagedArray::int32Token::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1235000"></a>

## PagedArray::ArrayType::MaxPerPage

Source/Runtime/Core/Tests/Containers/PagedArrayTest.cpp, строка 1539 · prototype

```
SourcePagedArray.SetNum (* 3) PagedArray::ArrayType::MaxPerPage()
```

Реализация для этой записи пока не установлена.

