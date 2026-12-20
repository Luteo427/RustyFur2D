# RID

[Указатель типов](README.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/RID.xml)

Дескриптор уникального идентификатора [Resource](type-Resource.md).

Тип RID [Variant](type-Variant.md) используется для доступа к низкоуровневому ресурсу по его уникальному идентификатору. RID непрозрачны, то есть сами по себе не предоставляют доступ к ресурсу. Они используются низкоуровневыми серверными классами, такими как [DisplayServer](type-DisplayServer.md), [RenderingServer](type-RenderingServer.md), [TextServer](type-TextServer.md) и т. д.
Низкоуровневый ресурс может соответствовать высокоуровневому [Resource](type-Resource.md), такому как [Texture](type-Texture.md) или [Mesh](type-Mesh.md).
**Примечание:** RID полезны только во время текущего сеанса. Они не будут соответствовать похожему ресурсу, если будут отправлены по сети или загружены из файла позднее.
**Примечание:** В логическом контексте RID будет оцениваться как `false`, если он имеет недействительный идентификатор `0`. В противном случае RID всегда будет оцениваться как `true`. Это эквивалентно вызову `is_valid`.

## Методы

<a id="entry-ae57ce94d6a901"></a>

### `get_id() → int`

[rid.h, строка 71](../source/core/1eaac7ea00bbd5.html#f16)

Модификаторы `const`

Возвращает идентификатор указанного низкоуровневого ресурса.

<a id="entry-ebb3dc3bccb2fd"></a>

### `is_valid() → bool`

[rid.h, строка 61](../source/core/1eaac7ea00bbd5.html#f12)

Модификаторы `const`

Возвращает `true`, если [RID](type-RID.md) не равен `0`.

## Конструкторы

<a id="entry-2bc077fdcb9d00"></a>

### `RID() → RID`

Создает пустой [RID](type-RID.md) с недействительным идентификатором `0`.

<a id="entry-c315b1198b4789"></a>

### `RID(from: RID) → RID`

Создает [RID](type-RID.md) как копию заданного [RID](type-RID.md).

## Операторы

<a id="entry-22c65a8a5b08a0"></a>

### `operator !=(right: RID) → bool`

Возвращает `true`, если [RID](type-RID.md) не равны.

<a id="entry-5a6c6f718873b0"></a>

### `operator <(right: RID) → bool`

Возвращает `true`, если идентификатор [RID](type-RID.md) меньше идентификатора `right`.

<a id="entry-25b9820abf327a"></a>

### `operator <=(right: RID) → bool`

Возвращает `true`, если идентификатор [RID](type-RID.md) меньше или равен идентификатору `right`.

<a id="entry-3b2deb157a6d74"></a>

### `operator ==(right: RID) → bool`

Возвращает `true`, если оба [RID](type-RID.md) равны, что означает, что они оба ссылаются на один и тот же низкоуровневый ресурс.

<a id="entry-6634fedc375721"></a>

### `operator >(right: RID) → bool`

Возвращает `true`, если идентификатор [RID](type-RID.md) больше идентификатора `right`.

<a id="entry-9aedcee8de70d6"></a>

### `operator >=(right: RID) → bool`

Возвращает `true`, если идентификатор [RID](type-RID.md) больше или равен идентификатору `right`.

## Реализация в исходниках

- [drivers/metal/metal_objects_shared.h](../source/drivers/49b7189b26d84b.html)

## Операции бинарного интерфейса Variant

Отдельный деструктор · нет. Доступ по ключу · нет.

- `RID == Variant → bool`
- `RID != Variant → bool`
- `RID not  → bool`
- `RID == RID → bool`
- `RID != RID → bool`
- `RID < RID → bool`
- `RID <= RID → bool`
- `RID > RID → bool`
- `RID >= RID → bool`
- `RID in Dictionary → bool`
- `RID in Array → bool`
- Конструктор ABI №0 · `RID()`
- Конструктор ABI №1 · `RID(from: RID)`
