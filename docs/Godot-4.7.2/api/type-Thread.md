# Thread

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/Thread.xml)

Единица выполнения в процессе.

Единица выполнения в процессе. Может одновременно выполнять методы объектов [Object](type-Object.md). При работе с разделяемыми объектами рекомендуется использовать синхронизацию через [Mutex](type-Mutex.md) или [Semaphore](type-Semaphore.md).
**Предупреждение:** Для обеспечения надлежащей очистки без сбоев или взаимоблокировок, когда счетчик ссылок [Thread](type-Thread.md) достигает нуля и, следовательно, уничтожается, должны быть выполнены следующие условия:
- В нем не должно быть заблокированных объектов [Mutex](type-Mutex.md).
- Он не должен ожидать завершения от каких-либо объектов [Semaphore](type-Semaphore.md).
- На нем должен быть вызван метод `wait_to_finish`.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [Using multiple threads](../manual/tutorials/performance/using_multiple_threads.html)
- [Thread-safe APIs](../manual/tutorials/performance/thread_safe_apis.html)
- [3D Voxel Demo](https://godotengine.org/asset-library/asset/2755)

## Методы

<a id="entry-e440b6be707fd6"></a>

### `get_id() → String`

[thread.h, строка 122](../source/core/4261575a043265.html#f2) · [thread.h, строка 188](../source/core/4261575a043265.html#f7) · [core_bind.cpp, строка 1516](../source/core/4d5744a7510ae3.html#f175) · [thread_apple.h, строка 88](../source/drivers/9b81cf49113499.html#f2)

Модификаторы `const`

Возвращает ID текущего [Thread](type-Thread.md), уникально идентифицируя его среди всех потоков. Если [Thread](type-Thread.md) не начал работу или был вызван `wait_to_finish`, возвращается пустая строка.

<a id="entry-05d329994f2edf"></a>

### `is_alive() → bool`

[core_bind.cpp, строка 1524](../source/core/4d5744a7510ae3.html#f177)

Модификаторы `const`

Возвращает `true`, если этот [Thread](type-Thread.md) в данный момент выполняет предоставленную функцию. Это полезно для определения того, можно ли вызвать `wait_to_finish` без блокировки вызывающего потока.
Чтобы проверить, можно ли присоединиться к [Thread](type-Thread.md), используйте `is_started`.

<a id="entry-005d5f76b789ec"></a>

### `is_main_thread() → bool`

[thread.h, строка 130](../source/core/4261575a043265.html#f5) · [thread.h, строка 192](../source/core/4261575a043265.html#f10) · [core_bind.cpp, строка 1542](../source/core/4d5744a7510ae3.html#f180) · [thread_apple.h, строка 96](../source/drivers/9b81cf49113499.html#f5)

Модификаторы `static`

Возвращает `true`, если поток, из которого был вызван этот метод, является основным потоком.
**Примечание:** Это статический метод, не связанный с конкретным объектом [Thread](type-Thread.md).

<a id="entry-320ab68c191b72"></a>

### `is_started() → bool`

[thread.h, строка 199](../source/core/4261575a043265.html#f15) · [core_bind.cpp, строка 1520](../source/core/4d5744a7510ae3.html#f176) · [thread.cpp, строка 79](../source/core/c3d2fe80d266ef.html#f3) · [thread_apple.h, строка 103](../source/drivers/9b81cf49113499.html#f6)

Модификаторы `const`

Возвращает `true`, если этот [Thread](type-Thread.md) был запущен. После запуска он будет возвращать `true`, пока не будет присоединен с помощью `wait_to_finish`. Для проверки того, выполняет ли [Thread](type-Thread.md) свою задачу, используйте `is_alive`.

<a id="entry-8628cb4c4c62cc"></a>

### `set_thread_safety_checks_enabled(enabled: bool) → void`

[core_bind.cpp, строка 1537](../source/core/4d5744a7510ae3.html#f179)

Модификаторы `static`

Устанавливает, должны ли проверки безопасности потока, которые движок обычно выполняет в методах определенных классов (например, [Node](type-Node.md)), происходить **в текущем потоке**.
По умолчанию для каждого потока они включены (как если бы они были вызваны с `enabled`, равным `true`).
Эти проверки консервативны. Это означает, что они будут успешно считать вызов потокобезопасным (и, следовательно, позволят ему произойти), только если движок может гарантировать такую безопасность.
Из-за этого могут быть случаи, когда пользователь может захотеть отключить их (`enabled`, равным `false`), чтобы снова разрешить определенные операции. При этом на пользователя ложится ответственность за обеспечение безопасности потока (например, с помощью [Mutex](type-Mutex.md)) для тех объектов, которые в противном случае защищены движком.
**Примечание:** Это расширенное использование движка. Вам рекомендуется использовать его, только если вы знаете, что делаете, и нет более безопасного способа.
**Примечание:** Это полезно для скриптов, работающих либо на произвольных объектах [Thread](type-Thread.md), либо на задачах, отправленных в [WorkerThreadPool](type-WorkerThreadPool.md). Это не относится к коду, работающему во время групповой обработки [Node](type-Node.md), где проверки будут выполняться всегда.
**Примечание:** Даже в случае отключения проверок в задаче [WorkerThreadPool](type-WorkerThreadPool.md) нет необходимости включать их снова в конце. Движок сделает это.

<a id="entry-f87681467b77ff"></a>

### `start(callable: Callable, priority: int = 1) → int`

[thread.h, строка 198](../source/core/4261575a043265.html#f14) · [core_bind.cpp, строка 1498](../source/core/4d5744a7510ae3.html#f174) · [thread.cpp, строка 72](../source/core/c3d2fe80d266ef.html#f2) · [thread_apple.cpp, строка 84](../source/drivers/25f815af1d1b4f.html#f4)

Перечисление результата `Error`

Аргумент `priority` · Перечисление `Thread.Priority`

Запускает новый [Thread](type-Thread.md), который вызывает `callable`.
Если метод принимает некоторые аргументы, вы можете передать их с помощью `Callable.bind`.
`priority` [Thread](type-Thread.md) можно изменить, передав значение из перечисления `Priority`.
Возвращает `OK` в случае успеха или `ERR_CANT_CREATE` в случае неудачи.

<a id="entry-d2e986c41ef9ec"></a>

### `wait_to_finish() → Variant`

[thread.h, строка 200](../source/core/4261575a043265.html#f16) · [core_bind.cpp, строка 1528](../source/core/4d5744a7510ae3.html#f178) · [thread.cpp, строка 83](../source/core/c3d2fe80d266ef.html#f4) · [thread_apple.cpp, строка 133](../source/drivers/25f815af1d1b4f.html#f5)

Присоединяется к [Thread](type-Thread.md) и ждет его завершения. Возвращает вывод [Callable](type-Callable.md), переданный в `start`.
Следует использовать либо когда вы хотите получить значение, возвращаемое из метода, вызванного [Thread](type-Thread.md), либо перед освобождением экземпляра, содержащего [Thread](type-Thread.md).
Чтобы определить, можно ли вызвать это без блокировки вызывающего потока, проверьте, является ли `is_alive` `false`.

## Константы и перечисления

<a id="entry-a1bb6ab96441e8"></a>

### `PRIORITY_LOW`

Значение `0` · Перечисление `Priority`

Поток, работающий с более низким приоритетом, чем обычно.

<a id="entry-86bf9f60bbbdc0"></a>

### `PRIORITY_NORMAL`

Значение `1` · Перечисление `Priority`

Поток со стандартным приоритетом.

<a id="entry-cb4b555c3fbcee"></a>

### `PRIORITY_HIGH`

Значение `2` · Перечисление `Priority`

Поток, работающий с более высоким приоритетом, чем обычно.

## Реализация в исходниках

- [core/os/thread.cpp](../source/core/c3d2fe80d266ef.html)
- [core/os/thread.h](../source/core/4261575a043265.html)
- [drivers/apple/thread_apple.cpp](../source/drivers/25f815af1d1b4f.html)
- [drivers/apple/thread_apple.h](../source/drivers/9b81cf49113499.html)
