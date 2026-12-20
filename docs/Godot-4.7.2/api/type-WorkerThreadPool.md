# WorkerThreadPool

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/WorkerThreadPool.xml)

Синглтон, который выделяет некоторые [Thread](type-Thread.md) при запуске, используемый для разгрузки задач в эти потоки.

Синглтон [WorkerThreadPool](type-WorkerThreadPool.md) выделяет набор [Thread](type-Thread.md) (называемых рабочими потоками) при запуске проекта и предоставляет методы для выгрузки задач в них. Это можно использовать для простой многопоточности без необходимости создания [Thread](type-Thread.md).
Задачи содержат [Callable](type-Callable.md) для запуска потоками. [WorkerThreadPool](type-WorkerThreadPool.md) можно использовать для создания обычных задач, которые будут приниматься одним рабочим потоком, или групповых задач, которые могут быть распределены между несколькими рабочими потоками. Групповые задачи выполняют [Callable](type-Callable.md) несколько раз, что делает их полезными для итерации по множеству элементов, таких как враги на арене.
Вот пример того, как выгрузить дорогостоящую функцию в рабочие потоки:



```gdscript
var enemies = [] # Массив, который нужно заполнить врагами.

func process_enemy_ai(enemy_index):
	var processed_enemy = enemies[enemy_index]
	# Дорогая логика...

func _process(delta):
	var task_id = WorkerThreadPool.add_group_task(process_enemy_ai, enemies.size())
	# Другой код...
	WorkerThreadPool.wait_for_group_task_completion(task_id)
	# Другой код, зависящий от уже обрабатываемого ИИ врага.
```




```csharp
private List<Node> _enemies = new List<Node>(); // Массив, который нужно заполнить врагами.

private void ProcessEnemyAI(int enemyIndex)
{
	Node processedEnemy = _enemies[enemyIndex];
	// Дорогая логика...
}

public override void _Process(double delta)
{
	long taskId = WorkerThreadPool.AddGroupTask(Callable.From<int>(ProcessEnemyAI), _enemies.Count);
	// Другой код...
	WorkerThreadPool.WaitForGroupTaskCompletion(taskId);
	// Другой код, зависящий от уже обрабатываемого ИИ врага.
}
```



Приведенный выше код полагается на то, что количество элементов в массиве `enemies` остается постоянным во время многопоточной части.
**Примечание:** Использование этого синглтона может отрицательно повлиять на производительность, если задача, распределяемая между потоками, не является вычислительно затратной.

core · Создание экземпляра через ClassDB отключено

## Руководства

- [Using multiple threads](../manual/tutorials/performance/using_multiple_threads.html)
- [Thread-safe APIs](../manual/tutorials/performance/thread_safe_apis.html)

## Методы

<a id="entry-656b912bfedaa3"></a>

### `add_group_task(action: Callable, elements: int, tasks_needed: int = -1, high_priority: bool = false, description: String = "") → int`

[worker_thread_pool.cpp, строка 706](../source/core/63ffe8a2a76ddb.html#f21)

Добавляет `action` в качестве групповой задачи для выполнения рабочими потоками. [Callable](type-Callable.md) будет вызываться несколько раз на основе `elements`, при этом первый поток вызывает его со значением `0` в качестве параметра, а каждое последующее выполнение увеличивает это значение на 1, пока не достигнет `element - 1`.
Количество потоков, на которые распределяется задача, определяется `tasks_needed`, где значение по умолчанию `-1` означает, что она распределяется на все рабочие потоки. `high_priority` определяет, имеет ли задача высокий или низкий приоритет (по умолчанию). Вы можете дополнительно указать `description` для помощи в отладке.
Возвращает идентификатор групповой задачи, который может использоваться другими методами.
**Предупреждение:** В какой-то момент необходимо дождаться завершения каждой задачи с помощью `wait_for_task_completion` или `wait_for_group_task_completion`, чтобы можно было освободить все выделенные внутри задачи ресурсы.

<a id="entry-1d4e69b4d62fa0"></a>

### `add_task(action: Callable, high_priority: bool = false, description: String = "") → int`

[worker_thread_pool.cpp, строка 385](../source/core/63ffe8a2a76ddb.html#f8)

Добавляет `action` в качестве задачи для выполнения рабочим потоком. `high_priority` определяет, имеет ли задача высокий или низкий приоритет (по умолчанию). При желании вы можете указать `description` для помощи в отладке.
Возвращает идентификатор задачи, который может использоваться другими методами.
**Предупреждение:** Каждая задача должна быть дожидаться завершения с помощью `wait_for_task_completion` или `wait_for_group_task_completion` в какой-то момент, чтобы можно было очистить любые выделенные ресурсы внутри задачи.

<a id="entry-9fa9fdcaf79ab5"></a>

### `get_caller_group_id() → int`

[worker_thread_pool.cpp, строка 776](../source/core/63ffe8a2a76ddb.html#f27)

Модификаторы `const`

Возвращает ID идентификатор группы задач текущего потока, вызывающего этот метод, или `-1`, если недопустимо или текущий поток не является частью группы задач.

<a id="entry-9d39275ffdc1c8"></a>

### `get_caller_task_id() → int`

[worker_thread_pool.cpp, строка 767](../source/core/63ffe8a2a76ddb.html#f26)

Модификаторы `const`

Возвращает ID идентификатор задачи текущего потока, вызывающего этот метод, или `-1`, если задача является групповой задачей, недопустимой или текущий поток не является частью пула потоков (например, основного потока).
Может использоваться задачей для получения собственного идентификатора задачи или для определения того, выполняется ли текущий код внутри пула рабочих потоков.
**Примечание:** Групповые задачи имеют собственные ID идентификаторы, поэтому этот метод вернет `-1` для групповых задач.

<a id="entry-2e22bb66fd8a35"></a>

### `get_group_processed_element_count(group_id: int) → int`

[worker_thread_pool.cpp, строка 710](../source/core/63ffe8a2a76ddb.html#f22)

Модификаторы `const`

Возвращает, сколько раз [Callable](type-Callable.md) групповой задачи с указанным идентификатором уже был выполнен рабочими потоками.
**Примечание:** Если поток начал выполнение [Callable](type-Callable.md), но еще не завершил его, он не будет засчитан.

<a id="entry-1ef6e06bbc5194"></a>

### `is_group_task_completed(group_id: int) → bool`

[worker_thread_pool.cpp, строка 718](../source/core/63ffe8a2a76ddb.html#f23)

Модификаторы `const`

Возвращает `true`, если групповая задача с указанным идентификатором завершена.
**Примечание:** Вызвать этот метод следует только между добавлением групповой задачи и ожиданием ее завершения.

<a id="entry-dc22f3d933311e"></a>

### `is_task_completed(task_id: int) → bool`

[worker_thread_pool.cpp, строка 393](../source/core/63ffe8a2a76ddb.html#f10)

Модификаторы `const`

Возвращает `true`, если задача с указанным идентификатором завершена.
**Примечание:** Вызвать этот метод следует только между добавлением задачи и ожиданием ее завершения.

<a id="entry-2b29ab64c5a4fa"></a>

### `wait_for_group_task_completion(group_id: int) → void`

[worker_thread_pool.cpp, строка 727](../source/core/63ffe8a2a76ddb.html#f24)

Приостанавливает поток, вызывающий этот метод, до тех пор, пока не будет завершена групповая задача с указанным идентификатором.

<a id="entry-317b56cc03049b"></a>

### `wait_for_task_completion(task_id: int) → int`

[worker_thread_pool.cpp, строка 403](../source/core/63ffe8a2a76ddb.html#f11)

Перечисление результата `Error`

Приостанавливает поток, вызывающий этот метод, до тех пор, пока задача с указанным идентификатором не будет завершена.
Возвращает `@GlobalScope.OK`, если задача может быть успешно ожидана.
Возвращает `@GlobalScope.ERR_INVALID_PARAMETER`, если задача с переданным идентификатором не существует (возможно, потому что она уже была ожидаема и удалена).
Возвращает `@GlobalScope.ERR_BUSY`, если вызов выполняется из другой запущенной задачи и из-за планирования задач существует вероятность взаимоблокировки (например, задача для ожидания может находиться на более низком уровне в стеке вызовов и, следовательно, не может выполняться). Это сложная ситуация, которая должна иметь значение только тогда, когда некоторые задачи зависят от других (в текущей реализации сложный случай — это задача, пытающаяся ждать более старую).

## Реализация в исходниках

- [core/object/worker_thread_pool.cpp](../source/core/63ffe8a2a76ddb.html)
- [core/object/worker_thread_pool.h](../source/core/a8c8c4a40c56fb.html)
