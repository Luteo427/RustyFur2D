# WeakRef

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/WeakRef.xml)

Содержит [Object](type-Object.md). Если объект имеет значение [RefCounted](type-RefCounted.md), он не обновляет счетчик ссылок.

Weakref может содержать [RefCounted](type-RefCounted.md), не внося вклад в счетчик ссылок. Weakref может быть создана из [Object](type-Object.md) с помощью `@GlobalScope.weakref`. Если этот объект не является ссылкой, weakref все равно работает, однако она не оказывает никакого влияния на объект. Weakref полезны в случаях, когда несколько классов имеют переменные, ссылающиеся друг на друга. Без weakref использование этих классов может привести к утечкам памяти, поскольку обе ссылки не дают друг другу освободиться. Превращение части переменных в weakref может предотвратить эту циклическую зависимость и позволяет освободить ссылки.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-b41b310a8b4bea"></a>

### `get_ref() → Variant`

[ref_counted.cpp, строка 137](../source/core/6087a4c0f67d56.html#f7)

Модификаторы `const`

Возвращает [Object](type-Object.md), на который ссылается этот weakref. Возвращает `null`, если этот объект больше не существует.

## Реализация в исходниках

- [core/object/ref_counted.cpp](../source/core/6087a4c0f67d56.html)
