# AwaitTweener

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Tweener](type-Tweener.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/AwaitTweener.xml)

Ожидает получения указанного сигнала.

[AwaitTweener](type-AwaitTweener.md) используется для ожидания указанного сигнала, что позволяет выполнять асинхронные шаги в анимации [Tween](type-Tween.md). Дополнительную информацию об использовании см. в методе `Tween.tween_await`.
Сигнал `Tweener.finished` испускается при получении ожидаемого сигнала, по истечении времени ожидания или при освобождении целевого объекта.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-5aa323fc137313"></a>

### `set_timeout(timeout: float) → AwaitTweener`

[tween.cpp, строка 948](../source/scene/7c39ede9e3a256.html#f87)

Устанавливает максимальное время ожидания сигнала для объекта [AwaitTweener](type-AwaitTweener.md). Может использоваться в качестве защиты от сигналов, которые могут никогда не быть испущены. Если не указано иное, объект будет ожидать бесконечно.

## Реализация в исходниках

- [scene/animation/tween.cpp](../source/scene/7c39ede9e3a256.html)
