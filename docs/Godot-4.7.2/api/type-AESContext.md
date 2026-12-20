# AESContext

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/AESContext.xml)

Предоставляет доступ к шифрованию/дешифрованию необработанных данных по алгоритму AES.

Этот класс содержит контекстную информацию, необходимую для операций шифрования и дешифрования с помощью AES (Advanced Encryption Standard). Поддерживаются режимы AES-ECB и AES-CBC.



```gdscript
extends Node

var aes = AESContext.new()

func _ready():
	var key = "My secret key!!!" # Ключ должен быть длиной 16 или 32 байта.
	var data = "My secret text!!" # Размер данных должен быть кратен 16 байтам, при необходимости используйте заполнение.
	# Зашифровать ECB
	aes.start(AESContext.MODE_ECB_ENCRYPT, key.to_utf8_buffer())
	var encrypted = aes.update(data.to_utf8_buffer())
	aes.finish()
	# Расшифровать ECB
	aes.start(AESContext.MODE_ECB_DECRYPT, key.to_utf8_buffer())
	var decrypted = aes.update(encrypted)
	aes.finish()
	# Проверить ECB
	assert(decrypted == data.to_utf8_buffer())

	var iv = "My secret iv!!!!" # IV должен состоять ровно из 16 байт.
	# Зашифровать CBC
	aes.start(AESContext.MODE_CBC_ENCRYPT, key.to_utf8_buffer(), iv.to_utf8_buffer())
	encrypted = aes.update(data.to_utf8_buffer())
	aes.finish()
	# Расшифровать CBC
	aes.start(AESContext.MODE_CBC_DECRYPT, key.to_utf8_buffer(), iv.to_utf8_buffer())
	decrypted = aes.update(encrypted)
	aes.finish()
	# Проверить CBC
	assert(decrypted == data.to_utf8_buffer())
```




```csharp
using Godot;
using System.Diagnostics;

public partial class MyNode : Node
{
	private AesContext _aes = new AesContext();

	public override void _Ready()
	{
		string key = "My secret key!!!"; // Ключ должен быть длиной 16 или 32 байта.
		string data = "My secret text!!"; // Размер данных должен быть кратен 16 байтам, при необходимости используйте заполнение.
		// Зашифровать ECB
		_aes.Start(AesContext.Mode.EcbEncrypt, key.ToUtf8Buffer());
		byte[] encrypted = _aes.Update(data.ToUtf8Buffer());
		_aes.Finish();
		// Расшифровать ECB
		_aes.Start(AesContext.Mode.EcbDecrypt, key.ToUtf8Buffer());
		byte[] decrypted = _aes.Update(encrypted);
		_aes.Finish();
		// Проверить ECB
		Debug.Assert(decrypted == data.ToUtf8Buffer());

		string iv = "My secret iv!!!!"; // IV должен состоять ровно из 16 байт.
		// Зашифровать CBC
		_aes.Start(AesContext.Mode.EcbEncrypt, key.ToUtf8Buffer(), iv.ToUtf8Buffer());
		encrypted = _aes.Update(data.ToUtf8Buffer());
		_aes.Finish();
		// Расшифровать CBC
		_aes.Start(AesContext.Mode.EcbDecrypt, key.ToUtf8Buffer(), iv.ToUtf8Buffer());
		decrypted = _aes.Update(encrypted);
		_aes.Finish();
		// Проверить CBC
		Debug.Assert(decrypted == data.ToUtf8Buffer());
	}
}
```

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-69f4fd04ac64b1"></a>

### `finish() → void`

[aes_context.cpp, строка 99](../source/core/4065fae8cb9896.html#f3)

Закрыть данный AES-контекст, чтобы его можно было запустить заново. См. раздел `start`.

<a id="entry-162ab387cdd2d0"></a>

### `get_iv_state() → PackedByteArray`

[aes_context.cpp, строка 92](../source/core/4065fae8cb9896.html#f2)

Получить текущее IV состояние для данного контекста (IV обновляется при вызове `update`). Обычно эта функция вам не нужна.
**Примечание:** Эта функция имеет смысл только тогда, когда контекст запущен с `MODE_CBC_ENCRYPT` или `MODE_CBC_DECRYPT`.

<a id="entry-a82899398023d1"></a>

### `start(mode: int, key: PackedByteArray, iv: PackedByteArray = PackedByteArray()) → int`

[aes_context.cpp, строка 35](../source/core/4065fae8cb9896.html#f0)

Перечисление результата `Error`

Аргумент `mode` · Перечисление `AESContext.Mode`

Запустите контекст AES в заданном `mode`. Всегда должен быть указан `key` из 16 или 32 байт, тогда как `iv` (вектор инициализации) из ровно 16 байт требуется только тогда, когда `mode` равен `MODE_CBC_ENCRYPT` или `MODE_CBC_DECRYPT`.

<a id="entry-a78311cd56c8c2"></a>

### `update(src: PackedByteArray) → PackedByteArray`

[aes_context.cpp, строка 57](../source/core/4065fae8cb9896.html#f1)

Выполнить нужную операцию для этого контекста AES. Вернет [PackedByteArray](type-PackedByteArray.md), содержащий результат шифрования (или расшифровки) указанного `src`. См. `start` для режима работы.
**Примечание:** Размер `src` должен быть кратен 16. При необходимости примените некоторое заполнение.

## Константы и перечисления

<a id="entry-25a70bc032272c"></a>

### `MODE_ECB_ENCRYPT`

Значение `0` · Перечисление `Mode`

AES режим шифрования электронной кодовой книги.

<a id="entry-9867e5a5d7ce69"></a>

### `MODE_ECB_DECRYPT`

Значение `1` · Перечисление `Mode`

AES режим дешифрования электронной кодовой книги.

<a id="entry-c801ceab6b8687"></a>

### `MODE_CBC_ENCRYPT`

Значение `2` · Перечисление `Mode`

Режим шифрования с использованием цепочки блоков AES.

<a id="entry-c8ec3f49b84501"></a>

### `MODE_CBC_DECRYPT`

Значение `3` · Перечисление `Mode`

Режим дешифрования с использованием цепочки блоков шифрования AES.

<a id="entry-153bf80cf993e6"></a>

### `MODE_MAX`

Значение `4` · Перечисление `Mode`

Максимальное значение для режима перечисления.

## Реализация в исходниках

- [core/crypto/aes_context.cpp](../source/core/4065fae8cb9896.html)
