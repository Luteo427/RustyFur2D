# Semaphore

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/Semaphore.xml)

Механизм синхронизации, используемый для управления доступом к общему ресурсу потоками [Thread](type-Thread.md).

Синхронизирующий семафор, который можно использовать для синхронизации нескольких [Thread](type-Thread.md). Инициализируется нулем при создании. Для двоичной версии см. [Mutex](type-Mutex.md).
**Предупреждение:** Семафоры следует использовать осторожно, чтобы избежать взаимоблокировок.
**Предупреждение:** Чтобы гарантировать, что операционная система сможет выполнить надлежащую очистку (без сбоев, без взаимоблокировок), должны быть соблюдены следующие условия:
- Когда счетчик ссылок [Semaphore](type-Semaphore.md) достигает нуля и, следовательно, он уничтожается, ни один поток не должен его ожидать.
- Когда счетчик ссылок [Thread](type-Thread.md) достигает нуля и, следовательно, он уничтожается, он не должен ожидать ни одного семафора.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [Using multiple threads](../manual/tutorials/performance/using_multiple_threads.html)
- [Thread-safe APIs](../manual/tutorials/performance/thread_safe_apis.html)

## Методы

<a id="entry-dbed709e243dba"></a>

### `post(count: int = 1) → void`

[semaphore.h, строка 62](../source/core/0b0fcf4380c6fd.html#f0) · [semaphore.h, строка 140](../source/core/0b0fcf4380c6fd.html#f4) · [core_bind.cpp, строка 1421](../source/core/4d5744a7510ae3.html#f167)

Понижает [Semaphore](type-Semaphore.md), разрешая вход одному потоку или нескольким, если указано `count`.

<a id="entry-7e5e1e3519ffef"></a>

### `try_wait() → bool`

[semaphore.h, строка 84](../source/core/0b0fcf4380c6fd.html#f2) · [semaphore.h, строка 142](../source/core/0b0fcf4380c6fd.html#f6) · [core_bind.cpp, строка 1417](../source/core/4d5744a7510ae3.html#f166)

Подобно `wait`, но не блокирует, поэтому если значение равно нулю, немедленно завершается ошибкой и возвращается `false`. Если не равно нулю, возвращается `true`, чтобы сообщить об успешном завершении.

<a id="entry-f0e99053e7fbb4"></a>

### `wait() → void`

[semaphore.h, строка 70](../source/core/0b0fcf4380c6fd.html#f1) · [semaphore.h, строка 141](../source/core/0b0fcf4380c6fd.html#f5) · [core_bind.cpp, строка 1413](../source/core/4d5744a7510ae3.html#f165)

Ожидает [Semaphore](type-Semaphore.md), если его значение равно нулю, блокирует до тех пор, пока не станет ненулевым.

## Реализация в исходниках

- [core/os/semaphore.h](../source/core/0b0fcf4380c6fd.html)
