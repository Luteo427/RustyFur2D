# HMACContext

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/HMACContext.xml)

Используется для создания HMAC для сообщения с использованием ключа.

Класс HMACContext полезен для расширенных вариантов использования HMAC, таких как потоковая передача сообщений, поскольку он поддерживает создание сообщений с течением времени, а не предоставляет их все сразу.



```gdscript
extends Node
var ctx = HMACContext.new()

func _ready():
	var key = "supersecret".to_utf8_buffer()
	var err = ctx.start(HashingContext.HASH_SHA256, key)
	assert(err == OK)
	var msg1 = "this is ".to_utf8_buffer()
	var msg2 = "super duper secret".to_utf8_buffer()
	err = ctx.update(msg1)
	assert(err == OK)
	err = ctx.update(msg2)
	assert(err == OK)
	var hmac = ctx.finish()
	print(hmac.hex_encode())
```




```csharp
using Godot;
using System.Diagnostics;

public partial class MyNode : Node
{
	private HmacContext _ctx = new HmacContext();

	public override void _Ready()
	{
		byte[] key = "supersecret".ToUtf8Buffer();
		Error err = _ctx.Start(HashingContext.HashType.Sha256, key);
		Debug.Assert(err == Error.Ok);
		byte[] msg1 = "this is ".ToUtf8Buffer();
		byte[] msg2 = "super duper secret".ToUtf8Buffer();
		err = _ctx.Update(msg1);
		Debug.Assert(err == Error.Ok);
		err = _ctx.Update(msg2);
		Debug.Assert(err == Error.Ok);
		byte[] hmac = _ctx.Finish();
		GD.Print(hmac.HexEncode());
	}
}
```

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-d113d768ae6f82"></a>

### `finish() → PackedByteArray`

Возвращает полученный HMAC. Если HMAC не удалось, возвращается пустой [PackedByteArray](type-PackedByteArray.md).

<a id="entry-8cf05ac257ebfa"></a>

### `start(hash_type: int, key: PackedByteArray) → int`

Перечисление результата `Error`

Аргумент `hash_type` · Перечисление `HashingContext.HashType`

Инициализирует HMACContext. Этот метод не может быть вызван снова для того же HMACContext, пока не будет вызван `finish`.

<a id="entry-4a2ff6ec9c7809"></a>

### `update(data: PackedByteArray) → int`

Перечисление результата `Error`

Обновляет сообщение, чтобы оно было HMACed. Это может быть вызвано несколько раз до вызова `finish` для добавления `data` к сообщению, но не может быть вызвано до вызова `start`.

## Реализация в исходниках

- [core/crypto/crypto.cpp](../source/core/47fa4652b6a567.html)
- [core/crypto/crypto.h](../source/core/b6d849cefad836.html)
