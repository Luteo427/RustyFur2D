# Tweener

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/Tweener.xml)

Абстрактный класс для всех Tweener, используемых в [Tween](type-Tween.md).

Tweeners — это объекты, которые выполняют определенную анимационную задачу, например интерполируют свойство или вызывают метод в заданное время. [Tweener](type-Tweener.md) нельзя создать вручную, нужно использовать специальный метод из [Tween](type-Tween.md).

core · Создание экземпляра через ClassDB отключено · Объект со счётчиком ссылок

## Сигналы

<a id="entry-a96f4e23d371dd"></a>

### `finished()`

Генерируется, когда [Tweener](type-Tweener.md) только что завершил свою работу или стал недействительным (например, из-за освобожденного объекта).

## Реализация в исходниках

- [scene/animation/tween.cpp](../source/scene/7c39ede9e3a256.html)
