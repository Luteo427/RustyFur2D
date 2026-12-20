# Crypto

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/Crypto.xml)

Предоставляет доступ к расширенным криптографическим функциям.

Класс Crypto обеспечивает доступ к расширенным криптографическим функциям.
В настоящее время сюда входят асимметричное шифрование/дешифрование ключей, подписание/проверка и генерация криптографически безопасных случайных байтов, ключей RSA, дайджестов HMAC и самоподписанных [X509Certificate](type-X509Certificate.md).



```gdscript
var crypto = Crypto.new()

# Сгенерируйте новый ключ RSA.
var key = crypto.generate_rsa(4096)

# Сгенерировать новый самоподписанный сертификат с указанным ключом.
var cert = crypto.generate_self_signed_certificate(key, "CN=mydomain.com,O=My Game Company,C=IT")

# Сохраните ключ и сертификат в папке пользователя.
key.save("user://generated.key")
cert.save("user://generated.crt")

# Шифрование
var data = "Some data"
var encrypted = crypto.encrypt(key, data.to_utf8_buffer())

# Расшифровка
var decrypted = crypto.decrypt(key, encrypted)

#Подписание
var signature = crypto.sign(HashingContext.HASH_SHA256, data.sha256_buffer(), key)

# Проверка
var verified = crypto.verify(HashingContext.HASH_SHA256, data.sha256_buffer(), signature, key)

# Проверки
assert(verified)
assert(data.to_utf8_buffer() == decrypted)
```




```csharp
using Godot;
using System.Diagnostics;

Crypto crypto = new Crypto();

// Сгенерируйте новый ключ RSA.
CryptoKey key = crypto.GenerateRsa(4096);

// Сгенерировать новый самоподписанный сертификат с указанным ключом.
X509Certificate cert = crypto.GenerateSelfSignedCertificate(key, "CN=mydomain.com,O=My Game Company,C=IT");

// Сохраните ключ и сертификат в папке пользователя.
key.Save("user://generated.key");
cert.Save("user://generated.crt");

// Шифрование
string data = "Some data";
byte[] encrypted = crypto.Encrypt(key, data.ToUtf8Buffer());

// Расшифровка
byte[] decrypted = crypto.Decrypt(key, encrypted);

// Подписание
byte[] signature = crypto.Sign(HashingContext.HashType.Sha256, Data.Sha256Buffer(), key);

// Проверка
bool verified = crypto.Verify(HashingContext.HashType.Sha256, Data.Sha256Buffer(), signature, key);

// Проверки
Debug.Assert(verified);
Debug.Assert(data.ToUtf8Buffer() == decrypted);
```

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-f4448a0e201445"></a>

### `constant_time_compare(trusted: PackedByteArray, received: PackedByteArray) → bool`

[crypto.cpp, строка 154](../source/core/47fa4652b6a567.html#f13)

Сравнивает два [PackedByteArray](type-PackedByteArray.md) на равенство без утечки информации о времени, чтобы предотвратить атаки по времени.
См. [эту запись в блоге](https://paragonie.com/blog/2015/11/preventing-timing-attacks-on-string-comparison-with-double-hmac-strategy) для получения дополнительной информации.

<a id="entry-fb1ea2943b9d10"></a>

### `decrypt(key: CryptoKey, ciphertext: PackedByteArray) → PackedByteArray`

Расшифруйте заданный `ciphertext` с помощью предоставленного закрытого `key`.
**Примечание:** Максимальный размер принятого шифротекста ограничен размером ключа.

<a id="entry-cea2f9a4474c95"></a>

### `encrypt(key: CryptoKey, plaintext: PackedByteArray) → PackedByteArray`

Зашифруйте указанный `plaintext` с помощью предоставленного открытого `key`.
**Примечание:** Максимальный размер принятого открытого текста ограничен размером ключа.

<a id="entry-3d33338e4a6073"></a>

### `generate_random_bytes(size: int) → PackedByteArray`

Генерирует [PackedByteArray](type-PackedByteArray.md) криптографически безопасных случайных байтов с заданным `size`.

<a id="entry-3c7d452ed67178"></a>

### `generate_rsa(size: int) → CryptoKey`

Генерирует RSA [CryptoKey](type-CryptoKey.md), который можно использовать для создания самоподписанных сертификатов и передавать в `StreamPeerTLS.accept_stream`.

<a id="entry-203802ca2559df"></a>

### `generate_self_signed_certificate(key: CryptoKey, issuer_name: String = "CN=myserver,O=myorganisation,C=IT", not_before: String = "20140101000000", not_after: String = "20340101000000") → X509Certificate`

Генерирует самоподписанный [X509Certificate](type-X509Certificate.md) из заданного [CryptoKey](type-CryptoKey.md) и `issuer_name`. Действительность сертификата будет определяться `not_before` и `not_after` (первая действительная дата и последняя действительная дата). `issuer_name` должен содержать как минимум "CN=" (общее имя, т. е. доменное имя), "O=" (организация, т. е. название вашей компании), "C=" (страна, т. е. двухбуквенный код ISO-3166 страны, в которой находится организация).
Небольшой пример генерации ключа RSA и самоподписанного сертификата X509.



```gdscript
var crypto = Crypto.new()
# Сгенерируйте 4096-битный ключ RSA.
var key = crypto.generate_rsa(4096)
# Сгенерировать самоподписанный сертификат, используя указанный ключ.
var cert = crypto.generate_self_signed_certificate(key, "CN=example.com,O=A Game Company,C=IT")
```




```csharp
var crypto = new Crypto();
// Сгенерируйте 4096-битный ключ RSA.
CryptoKey key = crypto.GenerateRsa(4096);
// Сгенерировать самоподписанный сертификат, используя указанный ключ.
X509Certificate cert = crypto.GenerateSelfSignedCertificate(key, "CN=mydomain.com,O=My Game Company,C=IT");
```

<a id="entry-b716c9ff2969a9"></a>

### `hmac_digest(hash_type: int, key: PackedByteArray, msg: PackedByteArray) → PackedByteArray`

[crypto.cpp, строка 142](../source/core/47fa4652b6a567.html#f12)

Аргумент `hash_type` · Перечисление `HashingContext.HashType`

Генерирует [HMAC](https://en.wikipedia.org/wiki/HMAC) дайджест `msg` с использованием `key`. Параметр `hash_type` — это алгоритм хеширования, который используется для внутренних и внешних хешей.
В настоящее время поддерживаются только `HashingContext.HASH_SHA256` и `HashingContext.HASH_SHA1`.

<a id="entry-106b9b686645b6"></a>

### `sign(hash_type: int, hash: PackedByteArray, key: CryptoKey) → PackedByteArray`

Аргумент `hash_type` · Перечисление `HashingContext.HashType`

Подписать заданный `hash` типа `hash_type` с помощью предоставленного закрытого `key`.

<a id="entry-81d18b1e789875"></a>

### `verify(hash_type: int, hash: PackedByteArray, signature: PackedByteArray, key: CryptoKey) → bool`

Аргумент `hash_type` · Перечисление `HashingContext.HashType`

Проверьте, что заданная `signature` для `hash` типа `hash_type` соответствует предоставленному открытому `key`.

## Реализация в исходниках

- [core/crypto/crypto.cpp](../source/core/47fa4652b6a567.html)
