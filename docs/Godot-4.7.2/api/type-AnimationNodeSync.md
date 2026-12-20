# AnimationNodeSync

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [AnimationNode](type-AnimationNode.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/AnimationNodeSync.xml)

Базовый класс для [AnimationNode](type-AnimationNode.md) с несколькими входными портами, которые необходимо синхронизировать.

Узел анимации, используемый для объединения, смешивания или комбинирования двух или более анимаций, сохраняя их синхронизированными в [AnimationTree](type-AnimationTree.md).

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [Using AnimationTree](../manual/tutorials/animation/animation_tree.html)

## Свойства

<a id="entry-340237c58fd01d"></a>

### `sync`

Тип `bool` · Запись `set_use_sync` · Чтение `is_using_sync` · По умолчанию `false`

Если `false`, кадр смешанной анимации останавливается, когда значение смешивания равно `0`. 
Если `true`, смешанная анимация принудительно переходит на следующий кадр.

## Дополнительные методы в дампе Windows

<a id="entry-437a9e20c45dab"></a>

### `set_use_sync(enable: bool) → void`

[animation_blend_tree.cpp, строка 444](../source/scene/5f60b407f682f6.html#f28)

Записывает значение свойства `sync`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-46d41f0d2f6a96"></a>

### `is_using_sync() → bool`

[animation_blend_tree.cpp, строка 448](../source/scene/5f60b407f682f6.html#f29)

Возвращает значение свойства `sync`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/animation/animation_blend_tree.cpp](../source/scene/5f60b407f682f6.html)
