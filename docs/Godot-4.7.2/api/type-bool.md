# bool

[Указатель типов](README.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/bool.xml)

Встроенный логический тип.

[bool](type-bool.md) — это встроенный тип [Variant](type-Variant.md), который может хранить только одно из двух значений: `true` или `false`. Вы можете представить его как переключатель, который может быть включен или выключен, или как двоичную цифру, которая может быть 1 или 0.
Булевы значения можно напрямую использовать в `if` и других условных операторах:



```gdscript
var can_shoot = true
if can_shoot:
	launch_bullet()
```




```csharp
bool canShoot = true;
if (canShoot)
{
	LaunchBullet();
}
```



Все операторы сравнения возвращают логические значения (`==`, `>`, `<=` и т. д.). Таким образом, нет необходимости сравнивать сами логические значения. Вам не нужно добавлять `== true` или `== false`.
Логические значения можно комбинировать с логическими операторами `and`, `or`, `not` для создания сложных условий:



```gdscript
if bullets > 0 and not is_reloading():
	launch_bullet()

if bullets == 0 or is_reloading():
	play_clack_sound()
```




```csharp
if (bullets > 0 && !IsReloading())
{
	LaunchBullet();
}

if (bullets == 0 || IsReloading())
{
	PlayClackSound();
}
```



**Примечание:** В современных языках программирования логические операторы оцениваются по порядку. Все оставшиеся условия пропускаются, если их результат не повлияет на конечное значение. Эта концепция известна как [оценка короткого замыкания](https://en.wikipedia.org/wiki/Short-circuit_evaluation) и может быть полезна для избежания оценки дорогостоящих условий в некоторых критических для производительности случаях.
**Примечание:** По соглашению встроенные методы и свойства, возвращающие логические значения, обычно определяются как вопросы типа «да-нет», отдельные прилагательные или тому подобное (`String.is_empty`, `Node.can_process`, `Camera2D.enabled` и т. д.).

## Конструкторы

<a id="entry-87a7a409b9e531"></a>

### `bool() → bool`

Создает [bool](type-bool.md) со значением `false`.

<a id="entry-350d148f11ba11"></a>

### `bool(from: bool) → bool`

Создает [bool](type-bool.md) как копию заданного [bool](type-bool.md).

<a id="entry-9dbad098c8305b"></a>

### `bool(from: float) → bool`

Преобразует значение типа [float](type-float.md) в тип [bool](type-bool.md). Возвращает `false`, если `from` равно `0.0` (включая `-0.0`), и `true` для всех остальных значений (включая `@GDScript.INF` и `@GDScript.NAN`).

<a id="entry-739fe6be28560a"></a>

### `bool(from: int) → bool`

Преобразует значение типа [int](type-int.md) в тип [bool](type-bool.md). Возвращает `false`, если `from` равно `0`, и `true` для всех остальных значений.

## Операторы

<a id="entry-f5cd15ce520912"></a>

### `operator !=(right: bool) → bool`

Возвращает `true`, если один [bool](type-bool.md) равен `true`, а другой [bool](type-bool.md) равен `false`. Эквивалентно логическому XOR (NEQ).

<a id="entry-cf112087534fff"></a>

### `operator <(right: bool) → bool`

Возвращает `true`, если левый [bool](type-bool.md) равен `false`, а `right` равен `true`.

<a id="entry-72f5da5c8cd533"></a>

### `operator ==(right: bool) → bool`

Возвращает `true`, если оба [bool](type-bool.md) равны `true` или если оба [bool](type-bool.md) равны `false`. Эквивалентно логическому XNOR (EQ).

<a id="entry-2f98b87987f12a"></a>

### `operator >(right: bool) → bool`

Возвращает `true`, если левый [bool](type-bool.md) равен `true`, а `right` равен `false`.

## Операции бинарного интерфейса Variant

Отдельный деструктор · нет. Доступ по ключу · нет.

- `bool == Variant → bool`
- `bool != Variant → bool`
- `bool and Variant → bool`
- `bool or Variant → bool`
- `bool xor Variant → bool`
- `bool not  → bool`
- `bool == bool → bool`
- `bool != bool → bool`
- `bool < bool → bool`
- `bool > bool → bool`
- `bool and bool → bool`
- `bool or bool → bool`
- `bool xor bool → bool`
- `bool and int → bool`
- `bool or int → bool`
- `bool xor int → bool`
- `bool and float → bool`
- `bool or float → bool`
- `bool xor float → bool`
- `bool and Object → bool`
- `bool or Object → bool`
- `bool xor Object → bool`
- `bool in Dictionary → bool`
- `bool in Array → bool`
- Конструктор ABI №0 · `bool()`
- Конструктор ABI №1 · `bool(from: bool)`
- Конструктор ABI №2 · `bool(from: int)`
- Конструктор ABI №3 · `bool(from: float)`
