# SkeletonModification2D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/SkeletonModification2D.xml)

Базовый класс для ресурсов, работающих с [Bone2D](type-Bone2D.md)-ами в [Skeleton2D](type-Skeleton2D.md).

Этот ресурс предоставляет интерфейс, который можно расширить, чтобы код, работающий с узлами [Bone2D](type-Bone2D.md) в [Skeleton2D](type-Skeleton2D.md), можно было смешивать и сопоставлять для создания сложных взаимодействий. 
Это используется для предоставления Godot гибкого и мощного решения обратной кинематики, которое можно адаптировать для множества различных применений.

**experimental** 

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-062dec4aba765a"></a>

### `_draw_editor_gizmo() → void`

[skeleton_modification_2d.cpp, строка 64](../source/scene/88d91246268832.html#f2)

Модификаторы `virtual`

Используется для рисования **только редакторских** гизмо модификации. Эта функция будет вызываться только в редакторе Godot и может быть переопределена для рисования пользовательских гизмо.
**Примечание:** Вам нужно будет использовать Skeleton2D из `SkeletonModificationStack2D.get_skeleton` и его функции рисования, так как ресурс [SkeletonModification2D](type-SkeletonModification2D.md) не может рисовать сам по себе.

<a id="entry-8058ddfd2d5678"></a>

### `_execute(delta: float) → void`

[skeleton_modification_2d.cpp, строка 45](../source/scene/88d91246268832.html#f0)

Модификаторы `virtual`

Выполняет указанную модификацию. Здесь модификация выполняет ту функцию, для которой она предназначена.

<a id="entry-a518aeff746b8c"></a>

### `_setup_modification(modification_stack: SkeletonModificationStack2D) → void`

[skeleton_modification_2d.cpp, строка 53](../source/scene/88d91246268832.html#f1)

Модификаторы `virtual`

Вызывается при настройке модификации. Здесь модификация выполняет инициализацию.

<a id="entry-f4440b97742cde"></a>

### `clamp_angle(angle: float, min: float, max: float, invert: bool) → float`

[skeleton_modification_2d.cpp, строка 84](../source/scene/88d91246268832.html#f5)

Берет угол и ограничивает его так, чтобы он находился в пределах переданного диапазона `min` и `max`. `invert` будет обратно ограничивать угол, ограничивая его диапазоном за пределами заданных границ.

<a id="entry-6c72437eebf7fa"></a>

### `get_editor_draw_gizmo() → bool`

[skeleton_modification_2d.cpp, строка 211](../source/scene/88d91246268832.html#f13)

Модификаторы `const`

Возвращает, будет ли эта модификация вызывать `_draw_editor_gizmo` в редакторе Godot для рисования специфичных для модификации gizmos.

<a id="entry-355764cccccbf7"></a>

### `get_is_setup() → bool`

[skeleton_modification_2d.cpp, строка 188](../source/scene/88d91246268832.html#f9)

Модификаторы `const`

Возвращает информацию о том, была ли данная модификация успешно установлена или нет.

<a id="entry-04a378dd02df8a"></a>

### `get_modification_stack() → SkeletonModificationStack2D`

[skeleton_modification_2d.cpp, строка 180](../source/scene/88d91246268832.html#f7)

Возвращает [SkeletonModificationStack2D](type-SkeletonModificationStack2D.md), к которому привязана эта модификация. Через стек модификации можно получить доступ к Skeleton2D, над которым работает модификация.

<a id="entry-ff29fe967ffb4e"></a>

### `set_editor_draw_gizmo(draw_gizmo: bool) → void`

[skeleton_modification_2d.cpp, строка 200](../source/scene/88d91246268832.html#f12)

Устанавливает, будет ли эта модификация вызывать `_draw_editor_gizmo` в редакторе Godot для рисования специфичных для модификации гизмо.

<a id="entry-ab0e0609d91d97"></a>

### `set_is_setup(is_setup: bool) → void`

[skeleton_modification_2d.cpp, строка 184](../source/scene/88d91246268832.html#f8)

Вручную позволяет вам установить состояние настройки модификации. Эту функцию следует использовать только в редких случаях, так как [SkeletonModificationStack2D](type-SkeletonModificationStack2D.md), к которому привязана модификация, должен обрабатывать настройку модификации.

## Свойства

<a id="entry-deabdbe1f96d83"></a>

### `enabled`

Тип `bool` · Запись `set_enabled` · Чтение `get_enabled` · По умолчанию `true`

Если `true`, функция модификации `_execute` будет вызвана [SkeletonModificationStack2D](type-SkeletonModificationStack2D.md).

<a id="entry-e00e32d0b6a4f3"></a>

### `execution_mode`

Тип `int` · Запись `set_execution_mode` · Чтение `get_execution_mode` · По умолчанию `0`

Режим выполнения для модификации. Это сообщает стеку модификации, когда выполнять модификацию. Некоторые модификации имеют настройки, которые доступны только в определенных режимах выполнения.

## Дополнительные методы в дампе Windows

<a id="entry-79adac1f00b6c8"></a>

### `set_enabled(enabled: bool) → void`

[skeleton_modification_2d.cpp, строка 68](../source/scene/88d91246268832.html#f3)

Записывает значение свойства `enabled`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-4c0b0d1ea170c2"></a>

### `get_enabled() → bool`

[skeleton_modification_2d.cpp, строка 80](../source/scene/88d91246268832.html#f4)

Возвращает значение свойства `enabled`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-0a662eb2b47582"></a>

### `set_execution_mode(execution_mode: int) → void`

[skeleton_modification_2d.cpp, строка 192](../source/scene/88d91246268832.html#f10)

Записывает значение свойства `execution_mode`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-27d48214f5b213"></a>

### `get_execution_mode() → int`

[skeleton_modification_2d.cpp, строка 196](../source/scene/88d91246268832.html#f11)

Возвращает значение свойства `execution_mode`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/resources/2d/skeleton/skeleton_modification_2d.cpp](../source/scene/88d91246268832.html)
