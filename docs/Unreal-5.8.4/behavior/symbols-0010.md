# Записи 9001–10000

[По модулям](README.md) · [Предыдущий том](symbols-0009.md) · [Следующий том](symbols-0011.md)

<a id="sym-9001"></a>

## UploadGameFileResponse

Source/Programs/AutomationTool/XLocLocalization/XLocService/TransferService.cs, строка 185 · method

```
UploadGameFileResponse()
```

Границы Ctags · строки 185–187

```
186 Пустое тело функции.
```

<a id="sym-9002"></a>

## TransferServiceClient

Source/Programs/AutomationTool/XLocLocalization/XLocService/TransferService.cs, строка 200 · method

```
TransferServiceClient()
```

Границы Ctags · строки 200–202

```
201 Пустое тело функции.
```

<a id="sym-9003"></a>

## TransferServiceClient

Source/Programs/AutomationTool/XLocLocalization/XLocService/TransferService.cs, строка 204 · method

```
TransferServiceClient(string endpointConfigurationName)
```

Границы Ctags · строки 204–207

```
206 Пустое тело функции.
```

<a id="sym-9004"></a>

## TransferServiceClient

Source/Programs/AutomationTool/XLocLocalization/XLocService/TransferService.cs, строка 209 · method

```
TransferServiceClient(string endpointConfigurationName, string remoteAddress)
```

Границы Ctags · строки 209–212

```
211 Пустое тело функции.
```

<a id="sym-9005"></a>

## TransferServiceClient

Source/Programs/AutomationTool/XLocLocalization/XLocService/TransferService.cs, строка 214 · method

```
TransferServiceClient(string endpointConfigurationName, System.ServiceModel.EndpointAddress remoteAddress)
```

Границы Ctags · строки 214–217

```
216 Пустое тело функции.
```

<a id="sym-9006"></a>

## TransferServiceClient

Source/Programs/AutomationTool/XLocLocalization/XLocService/TransferService.cs, строка 219 · method

```
TransferServiceClient(System.ServiceModel.Channels.Binding binding, System.ServiceModel.EndpointAddress remoteAddress)
```

Границы Ctags · строки 219–222

```
221 Пустое тело функции.
```

<a id="sym-9007"></a>

## ITransferService.UploadGameFile

Source/Programs/AutomationTool/XLocLocalization/XLocService/TransferService.cs, строка 225 · method

```
ITransferService.UploadGameFile(GameFileUploadMessage request)
```

Границы Ctags · строки 225–228

```
227 Возвращает base.Channel.UploadGameFile(request)
```

<a id="sym-9008"></a>

## UploadGameFile

Source/Programs/AutomationTool/XLocLocalization/XLocService/TransferService.cs, строка 230 · method

```
UploadGameFile(string ApiKey, string AuthToken, XLoc.Contracts.GameFileUploadInfo FileMetaData, long Length, System.IO.Stream FileByteStream)
```

AST · строки 230–239

```
232 Объявляет — GameFileUploadMessage inValue = new GameFileUploadMessage();
233 Записывает в inValue.ApiKey значение ApiKey
234 Записывает в inValue.AuthToken значение AuthToken
235 Записывает в inValue.FileMetaData значение FileMetaData
236 Записывает в inValue.Length значение Length
237 Записывает в inValue.FileByteStream значение FileByteStream
238 Вызывает ((ITransferService)(this)).UploadGameFile(inValue)
```

<a id="sym-9009"></a>

## ITransferService.UploadGameFileAsync

Source/Programs/AutomationTool/XLocLocalization/XLocService/TransferService.cs, строка 242 · method

```
ITransferService.UploadGameFileAsync(GameFileUploadMessage request)
```

Границы Ctags · строки 242–245

```
244 Возвращает base.Channel.UploadGameFileAsync(request)
```

<a id="sym-9010"></a>

## UploadGameFileAsync

Source/Programs/AutomationTool/XLocLocalization/XLocService/TransferService.cs, строка 247 · method

```
UploadGameFileAsync(string ApiKey, string AuthToken, XLoc.Contracts.GameFileUploadInfo FileMetaData, long Length, System.IO.Stream FileByteStream)
```

AST · строки 247–256

```
249 Объявляет — GameFileUploadMessage inValue = new GameFileUploadMessage();
250 Записывает в inValue.ApiKey значение ApiKey
251 Записывает в inValue.AuthToken значение AuthToken
252 Записывает в inValue.FileMetaData значение FileMetaData
253 Записывает в inValue.Length значение Length
254 Записывает в inValue.FileByteStream значение FileByteStream
255 Возвращает ((ITransferService)(this)).UploadGameFileAsync(inValue)
```

<a id="sym-9011"></a>

## GetTopVersionedBuilds

Source/Programs/AutomationTool/XLocLocalization/XLocService/XLocApiService.cs, строка 1909 · method

```
GetTopVersionedBuilds(string api_key, string auth_token, string api_sig, string localization_id, string language_id, string version_id, string max_records)
```

Явное объявление · строки 1909–1909

```
1909 Объявляет член интерфейса IXLocApi. Метод завершается точкой с запятой. Для вызова используется реализация соответствующего типа.
```

<a id="sym-9012"></a>

## GetTopVersionedBuildsAsync

Source/Programs/AutomationTool/XLocLocalization/XLocService/XLocApiService.cs, строка 1912 · method

```
GetTopVersionedBuildsAsync(string api_key, string auth_token, string api_sig, string localization_id, string language_id, string version_id, string max_records)
```

Явное объявление · строки 1912–1912

```
1912 Объявляет член интерфейса IXLocApi. Метод завершается точкой с запятой. Для вызова используется реализация соответствующего типа.
```

<a id="sym-9013"></a>

## GetVersionedBuilds

Source/Programs/AutomationTool/XLocLocalization/XLocService/XLocApiService.cs, строка 1915 · method

```
GetVersionedBuilds(string api_key, string auth_token, string api_sig, string localization_id, string language_id, string version_id)
```

Явное объявление · строки 1915–1915

```
1915 Объявляет член интерфейса IXLocApi. Метод завершается точкой с запятой. Для вызова используется реализация соответствующего типа.
```

<a id="sym-9014"></a>

## GetVersionedBuildsAsync

Source/Programs/AutomationTool/XLocLocalization/XLocService/XLocApiService.cs, строка 1918 · method

```
GetVersionedBuildsAsync(string api_key, string auth_token, string api_sig, string localization_id, string language_id, string version_id)
```

Явное объявление · строки 1918–1918

```
1918 Объявляет член интерфейса IXLocApi. Метод завершается точкой с запятой. Для вызова используется реализация соответствующего типа.
```

<a id="sym-9015"></a>

## GetLatestVersionedBuild

Source/Programs/AutomationTool/XLocLocalization/XLocService/XLocApiService.cs, строка 1921 · method

```
GetLatestVersionedBuild(string api_key, string auth_token, string api_sig, string localization_id, string language_id, string version_id)
```

Явное объявление · строки 1921–1921

```
1921 Объявляет член интерфейса IXLocApi. Метод завершается точкой с запятой. Для вызова используется реализация соответствующего типа.
```

<a id="sym-9016"></a>

## GetLatestVersionedBuildAsync

Source/Programs/AutomationTool/XLocLocalization/XLocService/XLocApiService.cs, строка 1924 · method

```
GetLatestVersionedBuildAsync(string api_key, string auth_token, string api_sig, string localization_id, string language_id, string version_id)
```

Явное объявление · строки 1924–1924

```
1924 Объявляет член интерфейса IXLocApi. Метод завершается точкой с запятой. Для вызова используется реализация соответствующего типа.
```

<a id="sym-9017"></a>

## GetVersionsByLocalization

Source/Programs/AutomationTool/XLocLocalization/XLocService/XLocApiService.cs, строка 1928 · method

```
GetVersionsByLocalization(string api_key, string auth_token, string api_sig, string localization_id)
```

Явное объявление · строки 1928–1928

```
1928 Объявляет член интерфейса IXLocApi. Метод завершается точкой с запятой. Для вызова используется реализация соответствующего типа.
```

<a id="sym-9018"></a>

## GetVersionsByLocalizationAsync

Source/Programs/AutomationTool/XLocLocalization/XLocService/XLocApiService.cs, строка 1931 · method

```
GetVersionsByLocalizationAsync(string api_key, string auth_token, string api_sig, string localization_id)
```

Явное объявление · строки 1931–1931

```
1931 Объявляет член интерфейса IXLocApi. Метод завершается точкой с запятой. Для вызова используется реализация соответствующего типа.
```

<a id="sym-9019"></a>

## GetLanguagesByLocalization

Source/Programs/AutomationTool/XLocLocalization/XLocService/XLocApiService.cs, строка 1935 · method

```
GetLanguagesByLocalization(string api_key, string auth_token, string api_sig, string localization_id)
```

Явное объявление · строки 1935–1935

```
1935 Объявляет член интерфейса IXLocApi. Метод завершается точкой с запятой. Для вызова используется реализация соответствующего типа.
```

<a id="sym-9020"></a>

## GetLanguagesByLocalizationAsync

Source/Programs/AutomationTool/XLocLocalization/XLocService/XLocApiService.cs, строка 1938 · method

```
GetLanguagesByLocalizationAsync(string api_key, string auth_token, string api_sig, string localization_id)
```

Явное объявление · строки 1938–1938

```
1938 Объявляет член интерфейса IXLocApi. Метод завершается точкой с запятой. Для вызова используется реализация соответствующего типа.
```

<a id="sym-9021"></a>

## GetLastUploadedGameFile

Source/Programs/AutomationTool/XLocLocalization/XLocService/XLocApiService.cs, строка 1941 · method

```
GetLastUploadedGameFile(string api_key, string auth_token, string api_sig)
```

Явное объявление · строки 1941–1941

```
1941 Объявляет член интерфейса IXLocApi. Метод завершается точкой с запятой. Для вызова используется реализация соответствующего типа.
```

<a id="sym-9022"></a>

## GetLastUploadedGameFileAsync

Source/Programs/AutomationTool/XLocLocalization/XLocService/XLocApiService.cs, строка 1944 · method

```
GetLastUploadedGameFileAsync(string api_key, string auth_token, string api_sig)
```

Явное объявление · строки 1944–1944

```
1944 Объявляет член интерфейса IXLocApi. Метод завершается точкой с запятой. Для вызова используется реализация соответствующего типа.
```

<a id="sym-9023"></a>

## GetBuild

Source/Programs/AutomationTool/XLocLocalization/XLocService/XLocApiService.cs, строка 1947 · method

```
GetBuild(string api_key, string auth_token, string api_sig, string build_id)
```

Явное объявление · строки 1947–1947

```
1947 Объявляет член интерфейса IXLocApi. Метод завершается точкой с запятой. Для вызова используется реализация соответствующего типа.
```

<a id="sym-9024"></a>

## GetBuildAsync

Source/Programs/AutomationTool/XLocLocalization/XLocService/XLocApiService.cs, строка 1950 · method

```
GetBuildAsync(string api_key, string auth_token, string api_sig, string build_id)
```

Явное объявление · строки 1950–1950

```
1950 Объявляет член интерфейса IXLocApi. Метод завершается точкой с запятой. Для вызова используется реализация соответствующего типа.
```

<a id="sym-9025"></a>

## GetBuilds

Source/Programs/AutomationTool/XLocLocalization/XLocService/XLocApiService.cs, строка 1953 · method

```
GetBuilds(string api_key, string auth_token, string api_sig, string localization_id, string language_id)
```

Явное объявление · строки 1953–1953

```
1953 Объявляет член интерфейса IXLocApi. Метод завершается точкой с запятой. Для вызова используется реализация соответствующего типа.
```

<a id="sym-9026"></a>

## GetBuildsAsync

Source/Programs/AutomationTool/XLocLocalization/XLocService/XLocApiService.cs, строка 1956 · method

```
GetBuildsAsync(string api_key, string auth_token, string api_sig, string localization_id, string language_id)
```

Явное объявление · строки 1956–1956

```
1956 Объявляет член интерфейса IXLocApi. Метод завершается точкой с запятой. Для вызова используется реализация соответствующего типа.
```

<a id="sym-9027"></a>

## DownloadBuild

Source/Programs/AutomationTool/XLocLocalization/XLocService/XLocApiService.cs, строка 1959 · method

```
DownloadBuild(string api_key, string auth_token, string api_sig, string build_id)
```

Явное объявление · строки 1959–1959

```
1959 Объявляет член интерфейса IXLocApi. Метод завершается точкой с запятой. Для вызова используется реализация соответствующего типа.
```

<a id="sym-9028"></a>

## DownloadBuildAsync

Source/Programs/AutomationTool/XLocLocalization/XLocService/XLocApiService.cs, строка 1962 · method

```
DownloadBuildAsync(string api_key, string auth_token, string api_sig, string build_id)
```

Явное объявление · строки 1962–1962

```
1962 Объявляет член интерфейса IXLocApi. Метод завершается точкой с запятой. Для вызова используется реализация соответствующего типа.
```

<a id="sym-9029"></a>

## GetLatestBuild

Source/Programs/AutomationTool/XLocLocalization/XLocService/XLocApiService.cs, строка 1965 · method

```
GetLatestBuild(string api_key, string auth_token, string api_sig, string localization_id, string language_id)
```

Явное объявление · строки 1965–1965

```
1965 Объявляет член интерфейса IXLocApi. Метод завершается точкой с запятой. Для вызова используется реализация соответствующего типа.
```

<a id="sym-9030"></a>

## GetLatestBuildAsync

Source/Programs/AutomationTool/XLocLocalization/XLocService/XLocApiService.cs, строка 1968 · method

```
GetLatestBuildAsync(string api_key, string auth_token, string api_sig, string localization_id, string language_id)
```

Явное объявление · строки 1968–1968

```
1968 Объявляет член интерфейса IXLocApi. Метод завершается точкой с запятой. Для вызова используется реализация соответствующего типа.
```

<a id="sym-9031"></a>

## GetLatestBuildByFile

Source/Programs/AutomationTool/XLocLocalization/XLocService/XLocApiService.cs, строка 1971 · method

```
GetLatestBuildByFile(string api_key, string auth_token, string api_sig, string localization_id, string language_id, string filename)
```

Явное объявление · строки 1971–1971

```
1971 Объявляет член интерфейса IXLocApi. Метод завершается точкой с запятой. Для вызова используется реализация соответствующего типа.
```

<a id="sym-9032"></a>

## GetLatestBuildByFileAsync

Source/Programs/AutomationTool/XLocLocalization/XLocService/XLocApiService.cs, строка 1974 · method

```
GetLatestBuildByFileAsync(string api_key, string auth_token, string api_sig, string localization_id, string language_id, string filename)
```

Явное объявление · строки 1974–1974

```
1974 Объявляет член интерфейса IXLocApi. Метод завершается точкой с запятой. Для вызова используется реализация соответствующего типа.
```

<a id="sym-9033"></a>

## Build

Source/Programs/AutomationTool/XLocLocalization/XLocService/XLocApiService.cs, строка 1977 · method

```
Build(string api_key, string auth_token, string api_sig, string localization_id, string language_id, string platform_id)
```

Явное объявление · строки 1977–1977

```
1977 Объявляет член интерфейса IXLocApi. Метод завершается точкой с запятой. Для вызова используется реализация соответствующего типа.
```

<a id="sym-9034"></a>

## BuildAsync

Source/Programs/AutomationTool/XLocLocalization/XLocService/XLocApiService.cs, строка 1980 · method

```
BuildAsync(string api_key, string auth_token, string api_sig, string localization_id, string language_id, string platform_id)
```

Явное объявление · строки 1980–1980

```
1980 Объявляет член интерфейса IXLocApi. Метод завершается точкой с запятой. Для вызова используется реализация соответствующего типа.
```

<a id="sym-9035"></a>

## IsSessionActive

Source/Programs/AutomationTool/XLocLocalization/XLocService/XLocApiService.cs, строка 1983 · method

```
IsSessionActive(string api_key, string auth_token, string api_sig)
```

Явное объявление · строки 1983–1983

```
1983 Объявляет член интерфейса IXLocApi. Метод завершается точкой с запятой. Для вызова используется реализация соответствующего типа.
```

<a id="sym-9036"></a>

## IsSessionActiveAsync

Source/Programs/AutomationTool/XLocLocalization/XLocService/XLocApiService.cs, строка 1986 · method

```
IsSessionActiveAsync(string api_key, string auth_token, string api_sig)
```

Явное объявление · строки 1986–1986

```
1986 Объявляет член интерфейса IXLocApi. Метод завершается точкой с запятой. Для вызова используется реализация соответствующего типа.
```

<a id="sym-9037"></a>

## GetAuthToken

Source/Programs/AutomationTool/XLocLocalization/XLocService/XLocApiService.cs, строка 1990 · method

```
GetAuthToken(string api_key, string api_sig)
```

Явное объявление · строки 1990–1990

```
1990 Объявляет член интерфейса IXLocApi. Метод завершается точкой с запятой. Для вызова используется реализация соответствующего типа.
```

<a id="sym-9038"></a>

## GetAuthTokenAsync

Source/Programs/AutomationTool/XLocLocalization/XLocService/XLocApiService.cs, строка 1993 · method

```
GetAuthTokenAsync(string api_key, string api_sig)
```

Явное объявление · строки 1993–1993

```
1993 Объявляет член интерфейса IXLocApi. Метод завершается точкой с запятой. Для вызова используется реализация соответствующего типа.
```

<a id="sym-9039"></a>

## GetAuthTokenByUser

Source/Programs/AutomationTool/XLocLocalization/XLocService/XLocApiService.cs, строка 1997 · method

```
GetAuthTokenByUser(string api_key, string user_name, string pwd, string api_sig)
```

Явное объявление · строки 1997–1997

```
1997 Объявляет член интерфейса IXLocApi. Метод завершается точкой с запятой. Для вызова используется реализация соответствующего типа.
```

<a id="sym-9040"></a>

## GetAuthTokenByUserAsync

Source/Programs/AutomationTool/XLocLocalization/XLocService/XLocApiService.cs, строка 2000 · method

```
GetAuthTokenByUserAsync(string api_key, string user_name, string pwd, string api_sig)
```

Явное объявление · строки 2000–2000

```
2000 Объявляет член интерфейса IXLocApi. Метод завершается точкой с запятой. Для вызова используется реализация соответствующего типа.
```

<a id="sym-9041"></a>

## GetLocalizations

Source/Programs/AutomationTool/XLocLocalization/XLocService/XLocApiService.cs, строка 2004 · method

```
GetLocalizations(string api_key, string auth_token, string api_sig)
```

Явное объявление · строки 2004–2004

```
2004 Объявляет член интерфейса IXLocApi. Метод завершается точкой с запятой. Для вызова используется реализация соответствующего типа.
```

<a id="sym-9042"></a>

## GetLocalizationsAsync

Source/Programs/AutomationTool/XLocLocalization/XLocService/XLocApiService.cs, строка 2007 · method

```
GetLocalizationsAsync(string api_key, string auth_token, string api_sig)
```

Явное объявление · строки 2007–2007

```
2007 Объявляет член интерфейса IXLocApi. Метод завершается точкой с запятой. Для вызова используется реализация соответствующего типа.
```

<a id="sym-9043"></a>

## GetLocalizationsWithContext

Source/Programs/AutomationTool/XLocLocalization/XLocService/XLocApiService.cs, строка 2011 · method

```
GetLocalizationsWithContext(string api_key, string auth_token, string api_sig)
```

Явное объявление · строки 2011–2011

```
2011 Объявляет член интерфейса IXLocApi. Метод завершается точкой с запятой. Для вызова используется реализация соответствующего типа.
```

<a id="sym-9044"></a>

## GetLocalizationsWithContextAsync

Source/Programs/AutomationTool/XLocLocalization/XLocService/XLocApiService.cs, строка 2014 · method

```
GetLocalizationsWithContextAsync(string api_key, string auth_token, string api_sig)
```

Явное объявление · строки 2014–2014

```
2014 Объявляет член интерфейса IXLocApi. Метод завершается точкой с запятой. Для вызова используется реализация соответствующего типа.
```

<a id="sym-9045"></a>

## GetLanguages

Source/Programs/AutomationTool/XLocLocalization/XLocService/XLocApiService.cs, строка 2018 · method

```
GetLanguages(string api_key, string auth_token, string api_sig)
```

Явное объявление · строки 2018–2018

```
2018 Объявляет член интерфейса IXLocApi. Метод завершается точкой с запятой. Для вызова используется реализация соответствующего типа.
```

<a id="sym-9046"></a>

## GetLanguagesAsync

Source/Programs/AutomationTool/XLocLocalization/XLocService/XLocApiService.cs, строка 2021 · method

```
GetLanguagesAsync(string api_key, string auth_token, string api_sig)
```

Явное объявление · строки 2021–2021

```
2021 Объявляет член интерфейса IXLocApi. Метод завершается точкой с запятой. Для вызова используется реализация соответствующего типа.
```

<a id="sym-9047"></a>

## GetGameFiles

Source/Programs/AutomationTool/XLocLocalization/XLocService/XLocApiService.cs, строка 2025 · method

```
GetGameFiles(string api_key, string auth_token, string api_sig, string localization_id)
```

Явное объявление · строки 2025–2025

```
2025 Объявляет член интерфейса IXLocApi. Метод завершается точкой с запятой. Для вызова используется реализация соответствующего типа.
```

<a id="sym-9048"></a>

## GetGameFilesAsync

Source/Programs/AutomationTool/XLocLocalization/XLocService/XLocApiService.cs, строка 2028 · method

```
GetGameFilesAsync(string api_key, string auth_token, string api_sig, string localization_id)
```

Явное объявление · строки 2028–2028

```
2028 Объявляет член интерфейса IXLocApi. Метод завершается точкой с запятой. Для вызова используется реализация соответствующего типа.
```

<a id="sym-9049"></a>

## GetPlatforms

Source/Programs/AutomationTool/XLocLocalization/XLocService/XLocApiService.cs, строка 2032 · method

```
GetPlatforms(string api_key, string auth_token, string api_sig, string localization_id)
```

Явное объявление · строки 2032–2032

```
2032 Объявляет член интерфейса IXLocApi. Метод завершается точкой с запятой. Для вызова используется реализация соответствующего типа.
```

<a id="sym-9050"></a>

## GetPlatformsAsync

Source/Programs/AutomationTool/XLocLocalization/XLocService/XLocApiService.cs, строка 2035 · method

```
GetPlatformsAsync(string api_key, string auth_token, string api_sig, string localization_id)
```

Явное объявление · строки 2035–2035

```
2035 Объявляет член интерфейса IXLocApi. Метод завершается точкой с запятой. Для вызова используется реализация соответствующего типа.
```

<a id="sym-9051"></a>

## GetFileGroups

Source/Programs/AutomationTool/XLocLocalization/XLocService/XLocApiService.cs, строка 2039 · method

```
GetFileGroups(string api_key, string auth_token, string api_sig, string localization_id)
```

Явное объявление · строки 2039–2039

```
2039 Объявляет член интерфейса IXLocApi. Метод завершается точкой с запятой. Для вызова используется реализация соответствующего типа.
```

<a id="sym-9052"></a>

## GetFileGroupsAsync

Source/Programs/AutomationTool/XLocLocalization/XLocService/XLocApiService.cs, строка 2042 · method

```
GetFileGroupsAsync(string api_key, string auth_token, string api_sig, string localization_id)
```

Явное объявление · строки 2042–2042

```
2042 Объявляет член интерфейса IXLocApi. Метод завершается точкой с запятой. Для вызова используется реализация соответствующего типа.
```

<a id="sym-9053"></a>

## GetStrings

Source/Programs/AutomationTool/XLocLocalization/XLocService/XLocApiService.cs, строка 2046 · method

```
GetStrings(string api_key, string auth_token, string api_sig, XLoc.Xml.Types.SearchRequest oSearchRequest)
```

Явное объявление · строки 2046–2046

```
2046 Объявляет член интерфейса IXLocApi. Метод завершается точкой с запятой. Для вызова используется реализация соответствующего типа.
```

<a id="sym-9054"></a>

## GetStringsAsync

Source/Programs/AutomationTool/XLocLocalization/XLocService/XLocApiService.cs, строка 2049 · method

```
GetStringsAsync(string api_key, string auth_token, string api_sig, XLoc.Xml.Types.SearchRequest oSearchRequest)
```

Явное объявление · строки 2049–2049

```
2049 Объявляет член интерфейса IXLocApi. Метод завершается точкой с запятой. Для вызова используется реализация соответствующего типа.
```

<a id="sym-9055"></a>

## GetSearchCriteria

Source/Programs/AutomationTool/XLocLocalization/XLocService/XLocApiService.cs, строка 2053 · method

```
GetSearchCriteria(string api_key, string auth_token, string api_sig, string localization_id)
```

Явное объявление · строки 2053–2053

```
2053 Объявляет член интерфейса IXLocApi. Метод завершается точкой с запятой. Для вызова используется реализация соответствующего типа.
```

<a id="sym-9056"></a>

## GetSearchCriteriaAsync

Source/Programs/AutomationTool/XLocLocalization/XLocService/XLocApiService.cs, строка 2056 · method

```
GetSearchCriteriaAsync(string api_key, string auth_token, string api_sig, string localization_id)
```

Явное объявление · строки 2056–2056

```
2056 Объявляет член интерфейса IXLocApi. Метод завершается точкой с запятой. Для вызова используется реализация соответствующего типа.
```

<a id="sym-9057"></a>

## XLocApiClient

Source/Programs/AutomationTool/XLocLocalization/XLocService/XLocApiService.cs, строка 2069 · method

```
XLocApiClient()
```

Границы Ctags · строки 2069–2071

```
2070 Пустое тело функции.
```

<a id="sym-9058"></a>

## XLocApiClient

Source/Programs/AutomationTool/XLocLocalization/XLocService/XLocApiService.cs, строка 2073 · method

```
XLocApiClient(string endpointConfigurationName)
```

Границы Ctags · строки 2073–2076

```
2075 Пустое тело функции.
```

<a id="sym-9059"></a>

## XLocApiClient

Source/Programs/AutomationTool/XLocLocalization/XLocService/XLocApiService.cs, строка 2078 · method

```
XLocApiClient(string endpointConfigurationName, string remoteAddress)
```

Границы Ctags · строки 2078–2081

```
2080 Пустое тело функции.
```

<a id="sym-9060"></a>

## XLocApiClient

Source/Programs/AutomationTool/XLocLocalization/XLocService/XLocApiService.cs, строка 2083 · method

```
XLocApiClient(string endpointConfigurationName, System.ServiceModel.EndpointAddress remoteAddress)
```

Границы Ctags · строки 2083–2086

```
2085 Пустое тело функции.
```

<a id="sym-9061"></a>

## XLocApiClient

Source/Programs/AutomationTool/XLocLocalization/XLocService/XLocApiService.cs, строка 2088 · method

```
XLocApiClient(System.ServiceModel.Channels.Binding binding, System.ServiceModel.EndpointAddress remoteAddress)
```

Границы Ctags · строки 2088–2091

```
2090 Пустое тело функции.
```

<a id="sym-9062"></a>

## GetTopVersionedBuilds

Source/Programs/AutomationTool/XLocLocalization/XLocService/XLocApiService.cs, строка 2093 · method

```
GetTopVersionedBuilds(string api_key, string auth_token, string api_sig, string localization_id, string language_id, string version_id, string max_records)
```

AST · строки 2093–2096

```
2095 Возвращает base.Channel.GetTopVersionedBuilds(api_key, auth_token, api_sig, localization_id, language_id, version_id, max_records)
```

<a id="sym-9063"></a>

## GetTopVersionedBuildsAsync

Source/Programs/AutomationTool/XLocLocalization/XLocService/XLocApiService.cs, строка 2098 · method

```
GetTopVersionedBuildsAsync(string api_key, string auth_token, string api_sig, string localization_id, string language_id, string version_id, string max_records)
```

AST · строки 2098–2101

```
2100 Возвращает base.Channel.GetTopVersionedBuildsAsync(api_key, auth_token, api_sig, localization_id, language_id, version_id, max_records)
```

<a id="sym-9064"></a>

## GetVersionedBuilds

Source/Programs/AutomationTool/XLocLocalization/XLocService/XLocApiService.cs, строка 2103 · method

```
GetVersionedBuilds(string api_key, string auth_token, string api_sig, string localization_id, string language_id, string version_id)
```

AST · строки 2103–2106

```
2105 Возвращает base.Channel.GetVersionedBuilds(api_key, auth_token, api_sig, localization_id, language_id, version_id)
```

<a id="sym-9065"></a>

## GetVersionedBuildsAsync

Source/Programs/AutomationTool/XLocLocalization/XLocService/XLocApiService.cs, строка 2108 · method

```
GetVersionedBuildsAsync(string api_key, string auth_token, string api_sig, string localization_id, string language_id, string version_id)
```

AST · строки 2108–2111

```
2110 Возвращает base.Channel.GetVersionedBuildsAsync(api_key, auth_token, api_sig, localization_id, language_id, version_id)
```

<a id="sym-9066"></a>

## GetLatestVersionedBuild

Source/Programs/AutomationTool/XLocLocalization/XLocService/XLocApiService.cs, строка 2113 · method

```
GetLatestVersionedBuild(string api_key, string auth_token, string api_sig, string localization_id, string language_id, string version_id)
```

AST · строки 2113–2116

```
2115 Возвращает base.Channel.GetLatestVersionedBuild(api_key, auth_token, api_sig, localization_id, language_id, version_id)
```

<a id="sym-9067"></a>

## GetLatestVersionedBuildAsync

Source/Programs/AutomationTool/XLocLocalization/XLocService/XLocApiService.cs, строка 2118 · method

```
GetLatestVersionedBuildAsync(string api_key, string auth_token, string api_sig, string localization_id, string language_id, string version_id)
```

AST · строки 2118–2121

```
2120 Возвращает base.Channel.GetLatestVersionedBuildAsync(api_key, auth_token, api_sig, localization_id, language_id, version_id)
```

<a id="sym-9068"></a>

## GetVersionsByLocalization

Source/Programs/AutomationTool/XLocLocalization/XLocService/XLocApiService.cs, строка 2123 · method

```
GetVersionsByLocalization(string api_key, string auth_token, string api_sig, string localization_id)
```

AST · строки 2123–2126

```
2125 Возвращает base.Channel.GetVersionsByLocalization(api_key, auth_token, api_sig, localization_id)
```

<a id="sym-9069"></a>

## GetVersionsByLocalizationAsync

Source/Programs/AutomationTool/XLocLocalization/XLocService/XLocApiService.cs, строка 2128 · method

```
GetVersionsByLocalizationAsync(string api_key, string auth_token, string api_sig, string localization_id)
```

AST · строки 2128–2131

```
2130 Возвращает base.Channel.GetVersionsByLocalizationAsync(api_key, auth_token, api_sig, localization_id)
```

<a id="sym-9070"></a>

## GetLanguagesByLocalization

Source/Programs/AutomationTool/XLocLocalization/XLocService/XLocApiService.cs, строка 2133 · method

```
GetLanguagesByLocalization(string api_key, string auth_token, string api_sig, string localization_id)
```

AST · строки 2133–2136

```
2135 Возвращает base.Channel.GetLanguagesByLocalization(api_key, auth_token, api_sig, localization_id)
```

<a id="sym-9071"></a>

## GetLanguagesByLocalizationAsync

Source/Programs/AutomationTool/XLocLocalization/XLocService/XLocApiService.cs, строка 2138 · method

```
GetLanguagesByLocalizationAsync(string api_key, string auth_token, string api_sig, string localization_id)
```

AST · строки 2138–2141

```
2140 Возвращает base.Channel.GetLanguagesByLocalizationAsync(api_key, auth_token, api_sig, localization_id)
```

<a id="sym-9072"></a>

## GetLastUploadedGameFile

Source/Programs/AutomationTool/XLocLocalization/XLocService/XLocApiService.cs, строка 2143 · method

```
GetLastUploadedGameFile(string api_key, string auth_token, string api_sig)
```

AST · строки 2143–2146

```
2145 Возвращает base.Channel.GetLastUploadedGameFile(api_key, auth_token, api_sig)
```

<a id="sym-9073"></a>

## GetLastUploadedGameFileAsync

Source/Programs/AutomationTool/XLocLocalization/XLocService/XLocApiService.cs, строка 2148 · method

```
GetLastUploadedGameFileAsync(string api_key, string auth_token, string api_sig)
```

AST · строки 2148–2151

```
2150 Возвращает base.Channel.GetLastUploadedGameFileAsync(api_key, auth_token, api_sig)
```

<a id="sym-9074"></a>

## GetBuild

Source/Programs/AutomationTool/XLocLocalization/XLocService/XLocApiService.cs, строка 2153 · method

```
GetBuild(string api_key, string auth_token, string api_sig, string build_id)
```

AST · строки 2153–2156

```
2155 Возвращает base.Channel.GetBuild(api_key, auth_token, api_sig, build_id)
```

<a id="sym-9075"></a>

## GetBuildAsync

Source/Programs/AutomationTool/XLocLocalization/XLocService/XLocApiService.cs, строка 2158 · method

```
GetBuildAsync(string api_key, string auth_token, string api_sig, string build_id)
```

AST · строки 2158–2161

```
2160 Возвращает base.Channel.GetBuildAsync(api_key, auth_token, api_sig, build_id)
```

<a id="sym-9076"></a>

## GetBuilds

Source/Programs/AutomationTool/XLocLocalization/XLocService/XLocApiService.cs, строка 2163 · method

```
GetBuilds(string api_key, string auth_token, string api_sig, string localization_id, string language_id)
```

AST · строки 2163–2166

```
2165 Возвращает base.Channel.GetBuilds(api_key, auth_token, api_sig, localization_id, language_id)
```

<a id="sym-9077"></a>

## GetBuildsAsync

Source/Programs/AutomationTool/XLocLocalization/XLocService/XLocApiService.cs, строка 2168 · method

```
GetBuildsAsync(string api_key, string auth_token, string api_sig, string localization_id, string language_id)
```

AST · строки 2168–2171

```
2170 Возвращает base.Channel.GetBuildsAsync(api_key, auth_token, api_sig, localization_id, language_id)
```

<a id="sym-9078"></a>

## DownloadBuild

Source/Programs/AutomationTool/XLocLocalization/XLocService/XLocApiService.cs, строка 2173 · method

```
DownloadBuild(string api_key, string auth_token, string api_sig, string build_id)
```

AST · строки 2173–2176

```
2175 Возвращает base.Channel.DownloadBuild(api_key, auth_token, api_sig, build_id)
```

<a id="sym-9079"></a>

## DownloadBuildAsync

Source/Programs/AutomationTool/XLocLocalization/XLocService/XLocApiService.cs, строка 2178 · method

```
DownloadBuildAsync(string api_key, string auth_token, string api_sig, string build_id)
```

AST · строки 2178–2181

```
2180 Возвращает base.Channel.DownloadBuildAsync(api_key, auth_token, api_sig, build_id)
```

<a id="sym-9080"></a>

## GetLatestBuild

Source/Programs/AutomationTool/XLocLocalization/XLocService/XLocApiService.cs, строка 2183 · method

```
GetLatestBuild(string api_key, string auth_token, string api_sig, string localization_id, string language_id)
```

AST · строки 2183–2186

```
2185 Возвращает base.Channel.GetLatestBuild(api_key, auth_token, api_sig, localization_id, language_id)
```

<a id="sym-9081"></a>

## GetLatestBuildAsync

Source/Programs/AutomationTool/XLocLocalization/XLocService/XLocApiService.cs, строка 2188 · method

```
GetLatestBuildAsync(string api_key, string auth_token, string api_sig, string localization_id, string language_id)
```

AST · строки 2188–2191

```
2190 Возвращает base.Channel.GetLatestBuildAsync(api_key, auth_token, api_sig, localization_id, language_id)
```

<a id="sym-9082"></a>

## GetLatestBuildByFile

Source/Programs/AutomationTool/XLocLocalization/XLocService/XLocApiService.cs, строка 2193 · method

```
GetLatestBuildByFile(string api_key, string auth_token, string api_sig, string localization_id, string language_id, string filename)
```

AST · строки 2193–2196

```
2195 Возвращает base.Channel.GetLatestBuildByFile(api_key, auth_token, api_sig, localization_id, language_id, filename)
```

<a id="sym-9083"></a>

## GetLatestBuildByFileAsync

Source/Programs/AutomationTool/XLocLocalization/XLocService/XLocApiService.cs, строка 2198 · method

```
GetLatestBuildByFileAsync(string api_key, string auth_token, string api_sig, string localization_id, string language_id, string filename)
```

AST · строки 2198–2201

```
2200 Возвращает base.Channel.GetLatestBuildByFileAsync(api_key, auth_token, api_sig, localization_id, language_id, filename)
```

<a id="sym-9084"></a>

## Build

Source/Programs/AutomationTool/XLocLocalization/XLocService/XLocApiService.cs, строка 2203 · method

```
Build(string api_key, string auth_token, string api_sig, string localization_id, string language_id, string platform_id)
```

AST · строки 2203–2206

```
2205 Возвращает base.Channel.Build(api_key, auth_token, api_sig, localization_id, language_id, platform_id)
```

<a id="sym-9085"></a>

## BuildAsync

Source/Programs/AutomationTool/XLocLocalization/XLocService/XLocApiService.cs, строка 2208 · method

```
BuildAsync(string api_key, string auth_token, string api_sig, string localization_id, string language_id, string platform_id)
```

AST · строки 2208–2211

```
2210 Возвращает base.Channel.BuildAsync(api_key, auth_token, api_sig, localization_id, language_id, platform_id)
```

<a id="sym-9086"></a>

## IsSessionActive

Source/Programs/AutomationTool/XLocLocalization/XLocService/XLocApiService.cs, строка 2213 · method

```
IsSessionActive(string api_key, string auth_token, string api_sig)
```

AST · строки 2213–2216

```
2215 Возвращает base.Channel.IsSessionActive(api_key, auth_token, api_sig)
```

<a id="sym-9087"></a>

## IsSessionActiveAsync

Source/Programs/AutomationTool/XLocLocalization/XLocService/XLocApiService.cs, строка 2218 · method

```
IsSessionActiveAsync(string api_key, string auth_token, string api_sig)
```

AST · строки 2218–2221

```
2220 Возвращает base.Channel.IsSessionActiveAsync(api_key, auth_token, api_sig)
```

<a id="sym-9088"></a>

## GetAuthToken

Source/Programs/AutomationTool/XLocLocalization/XLocService/XLocApiService.cs, строка 2223 · method

```
GetAuthToken(string api_key, string api_sig)
```

AST · строки 2223–2226

```
2225 Возвращает base.Channel.GetAuthToken(api_key, api_sig)
```

<a id="sym-9089"></a>

## GetAuthTokenAsync

Source/Programs/AutomationTool/XLocLocalization/XLocService/XLocApiService.cs, строка 2228 · method

```
GetAuthTokenAsync(string api_key, string api_sig)
```

AST · строки 2228–2231

```
2230 Возвращает base.Channel.GetAuthTokenAsync(api_key, api_sig)
```

<a id="sym-9090"></a>

## GetAuthTokenByUser

Source/Programs/AutomationTool/XLocLocalization/XLocService/XLocApiService.cs, строка 2233 · method

```
GetAuthTokenByUser(string api_key, string user_name, string pwd, string api_sig)
```

AST · строки 2233–2236

```
2235 Возвращает base.Channel.GetAuthTokenByUser(api_key, user_name, pwd, api_sig)
```

<a id="sym-9091"></a>

## GetAuthTokenByUserAsync

Source/Programs/AutomationTool/XLocLocalization/XLocService/XLocApiService.cs, строка 2238 · method

```
GetAuthTokenByUserAsync(string api_key, string user_name, string pwd, string api_sig)
```

AST · строки 2238–2241

```
2240 Возвращает base.Channel.GetAuthTokenByUserAsync(api_key, user_name, pwd, api_sig)
```

<a id="sym-9092"></a>

## GetLocalizations

Source/Programs/AutomationTool/XLocLocalization/XLocService/XLocApiService.cs, строка 2243 · method

```
GetLocalizations(string api_key, string auth_token, string api_sig)
```

AST · строки 2243–2246

```
2245 Возвращает base.Channel.GetLocalizations(api_key, auth_token, api_sig)
```

<a id="sym-9093"></a>

## GetLocalizationsAsync

Source/Programs/AutomationTool/XLocLocalization/XLocService/XLocApiService.cs, строка 2248 · method

```
GetLocalizationsAsync(string api_key, string auth_token, string api_sig)
```

AST · строки 2248–2251

```
2250 Возвращает base.Channel.GetLocalizationsAsync(api_key, auth_token, api_sig)
```

<a id="sym-9094"></a>

## GetLocalizationsWithContext

Source/Programs/AutomationTool/XLocLocalization/XLocService/XLocApiService.cs, строка 2253 · method

```
GetLocalizationsWithContext(string api_key, string auth_token, string api_sig)
```

AST · строки 2253–2256

```
2255 Возвращает base.Channel.GetLocalizationsWithContext(api_key, auth_token, api_sig)
```

<a id="sym-9095"></a>

## GetLocalizationsWithContextAsync

Source/Programs/AutomationTool/XLocLocalization/XLocService/XLocApiService.cs, строка 2258 · method

```
GetLocalizationsWithContextAsync(string api_key, string auth_token, string api_sig)
```

AST · строки 2258–2261

```
2260 Возвращает base.Channel.GetLocalizationsWithContextAsync(api_key, auth_token, api_sig)
```

<a id="sym-9096"></a>

## GetLanguages

Source/Programs/AutomationTool/XLocLocalization/XLocService/XLocApiService.cs, строка 2263 · method

```
GetLanguages(string api_key, string auth_token, string api_sig)
```

AST · строки 2263–2266

```
2265 Возвращает base.Channel.GetLanguages(api_key, auth_token, api_sig)
```

<a id="sym-9097"></a>

## GetLanguagesAsync

Source/Programs/AutomationTool/XLocLocalization/XLocService/XLocApiService.cs, строка 2268 · method

```
GetLanguagesAsync(string api_key, string auth_token, string api_sig)
```

AST · строки 2268–2271

```
2270 Возвращает base.Channel.GetLanguagesAsync(api_key, auth_token, api_sig)
```

<a id="sym-9098"></a>

## GetGameFiles

Source/Programs/AutomationTool/XLocLocalization/XLocService/XLocApiService.cs, строка 2273 · method

```
GetGameFiles(string api_key, string auth_token, string api_sig, string localization_id)
```

AST · строки 2273–2276

```
2275 Возвращает base.Channel.GetGameFiles(api_key, auth_token, api_sig, localization_id)
```

<a id="sym-9099"></a>

## GetGameFilesAsync

Source/Programs/AutomationTool/XLocLocalization/XLocService/XLocApiService.cs, строка 2278 · method

```
GetGameFilesAsync(string api_key, string auth_token, string api_sig, string localization_id)
```

AST · строки 2278–2281

```
2280 Возвращает base.Channel.GetGameFilesAsync(api_key, auth_token, api_sig, localization_id)
```

<a id="sym-9100"></a>

## GetPlatforms

Source/Programs/AutomationTool/XLocLocalization/XLocService/XLocApiService.cs, строка 2283 · method

```
GetPlatforms(string api_key, string auth_token, string api_sig, string localization_id)
```

AST · строки 2283–2286

```
2285 Возвращает base.Channel.GetPlatforms(api_key, auth_token, api_sig, localization_id)
```

<a id="sym-9101"></a>

## GetPlatformsAsync

Source/Programs/AutomationTool/XLocLocalization/XLocService/XLocApiService.cs, строка 2288 · method

```
GetPlatformsAsync(string api_key, string auth_token, string api_sig, string localization_id)
```

AST · строки 2288–2291

```
2290 Возвращает base.Channel.GetPlatformsAsync(api_key, auth_token, api_sig, localization_id)
```

<a id="sym-9102"></a>

## GetFileGroups

Source/Programs/AutomationTool/XLocLocalization/XLocService/XLocApiService.cs, строка 2293 · method

```
GetFileGroups(string api_key, string auth_token, string api_sig, string localization_id)
```

AST · строки 2293–2296

```
2295 Возвращает base.Channel.GetFileGroups(api_key, auth_token, api_sig, localization_id)
```

<a id="sym-9103"></a>

## GetFileGroupsAsync

Source/Programs/AutomationTool/XLocLocalization/XLocService/XLocApiService.cs, строка 2298 · method

```
GetFileGroupsAsync(string api_key, string auth_token, string api_sig, string localization_id)
```

AST · строки 2298–2301

```
2300 Возвращает base.Channel.GetFileGroupsAsync(api_key, auth_token, api_sig, localization_id)
```

<a id="sym-9104"></a>

## GetStrings

Source/Programs/AutomationTool/XLocLocalization/XLocService/XLocApiService.cs, строка 2303 · method

```
GetStrings(string api_key, string auth_token, string api_sig, XLoc.Xml.Types.SearchRequest oSearchRequest)
```

AST · строки 2303–2306

```
2305 Возвращает base.Channel.GetStrings(api_key, auth_token, api_sig, oSearchRequest)
```

<a id="sym-9105"></a>

## GetStringsAsync

Source/Programs/AutomationTool/XLocLocalization/XLocService/XLocApiService.cs, строка 2308 · method

```
GetStringsAsync(string api_key, string auth_token, string api_sig, XLoc.Xml.Types.SearchRequest oSearchRequest)
```

AST · строки 2308–2311

```
2310 Возвращает base.Channel.GetStringsAsync(api_key, auth_token, api_sig, oSearchRequest)
```

<a id="sym-9106"></a>

## GetSearchCriteria

Source/Programs/AutomationTool/XLocLocalization/XLocService/XLocApiService.cs, строка 2313 · method

```
GetSearchCriteria(string api_key, string auth_token, string api_sig, string localization_id)
```

AST · строки 2313–2316

```
2315 Возвращает base.Channel.GetSearchCriteria(api_key, auth_token, api_sig, localization_id)
```

<a id="sym-9107"></a>

## GetSearchCriteriaAsync

Source/Programs/AutomationTool/XLocLocalization/XLocService/XLocApiService.cs, строка 2318 · method

```
GetSearchCriteriaAsync(string api_key, string auth_token, string api_sig, string localization_id)
```

AST · строки 2318–2321

```
2320 Возвращает base.Channel.GetSearchCriteriaAsync(api_key, auth_token, api_sig, localization_id)
```

<a id="sym-9108"></a>

## Main

Source/Programs/AutomationToolLauncher/Launcher.cs, строка 12 · method

```
Main(string[] arguments)
```

AST · строки 12–41

```
14 Объявляет — FileReference uatPath = GetUatPath();
16 Если !FileReference.Exists(uatPath)
18   Вызывает Console.WriteLine($"AutomationTool does not exist at: {uatPath}")
19   Возвращает -1
22 Защищённый блок — try
24   Объявляет — ProcessStartInfo psi = new(Unreal.DotnetPath.FullName);
25   Вызывает psi.ArgumentList.Add(uatPath.FullName)
26   Перебор — foreach (string arg in arguments)
28     Вызывает psi.ArgumentList.Add(arg)
30   Объявляет — using Process uatProcess = Process.Start(psi) ?? throw new InvalidOperationException("Failed to start AutomationTool process.");
31   Операция — await uatProcess.WaitForExitAsync()
32   Возвращает uatProcess.ExitCode
34   Обработчик исключения — catch (Exception ex)
36     Вызывает Console.WriteLine(ex.Message)
37     Вызывает Console.WriteLine(ex.StackTrace)
40 Возвращает -1
```

<a id="sym-9109"></a>

## GetUatPath

Source/Programs/AutomationToolLauncher/Launcher.cs, строка 43 · method

```
GetUatPath()
```

AST · строки 43–47

```
45 Объявляет — DirectoryReference applicationBase = new DirectoryReference(AppContext.BaseDirectory);
46 Возвращает FileReference.Combine(applicationBase, "..", "AutomationTool", "AutomationTool.dll")
```

<a id="sym-9110"></a>

## LiveLinkHubTarget

Source/Programs/LiveLinkHub/Source/LiveLinkHub.Target.cs, строка 21 · method

```
LiveLinkHubTarget(TargetInfo Target)
```

Границы Ctags · строки 21–136

```
23 Записывает в Type значение TargetType.Editor
24 Записывает в bExplicitTargetForType значение true
25 Записывает в bGenerateProgramProject значение true
27 Записывает в SolutionDirectory значение "Programs/LiveLink"
28 Записывает в LaunchModuleName значение "LiveLinkHubLauncher"
30 Записывает в DefaultBuildSettings значение BuildSettingsVersion.Latest
31 Записывает в IncludeOrderVersion значение EngineIncludeOrderVersion.Latest
33 Записывает в MacPlatform.bForceTargetNameAsExeName значение true
37 Вызывает EnablePlugins.AddRange(new string[] { "ACLPlugin", "AudioCaptureTimecodeProvider", "LiveLink", "LiveLinkHub", "PluginBrowser", "LiveLinkCamera", "LiveLinkLens", "LensComponent", "LiveLinkInputDevice", "ContentBrowserAssetDataSource", "ProceduralMeshComponent", "PropertyAccessEditor", "PythonScriptPlugin", "UdpMessaging", "MessageBusTester", "CameraCalibrationCore", "AppleARKitFaceSupport", "XInputDevice", // Live Link Hub Default Devices "LiveLinkDevice", "LiveLinkUnrealDevice", "LiveLinkKiProDevice", "LiveLinkSoundDevice", "LiveLinkOBSDevice", "LiveLinkOpenVR", "LiveLinkOpenTrackIO", "CaptureManagerApp", "CaptureManagerDevices", "MediaIOFramework", "MediaFrameworkUtilities", "AjaMedia", "BlackmagicMedia", "NDIMedia", })
78 Если bEnableMetaHumanLiveLinkPlugin
80   Вызывает EnablePlugins.AddRange(new string[] { "MetaHumanLiveLink", "WmfMedia", "AvfMedia", "StreamingADA" })
89 Если bSingleModulePlatform
93   Записывает в OptedInModulePlatforms значение new UnrealTargetPlatform[] { Target.Platform }
96 Записывает в bAllowEnginePluginsEnabledByDefault значение false
97 Записывает в bBuildAdditionalConsoleApp значение false
100 Объявляет — string BaseExeName = "LiveLinkHub";
101 Записывает в OutputFile значение "Binaries/" + Platform.ToString() + "/" + BaseExeName
102 Если Configuration != UndecoratedConfiguration
104   Обновляет OutputFile операцией += с "-" + Platform.ToString() + "-" + Configuration.ToString()
106 Если Platform == UnrealTargetPlatform.Win64
108   Обновляет OutputFile операцией += с ".exe"
118 Объявляет — DirectoryReference ReceiptSrcDir = Unreal.EngineDirectory;
119 Объявляет — DirectoryReference ReceiptDestDir = DirectoryReference.Combine( Unreal.EngineDirectory, "Source", "Programs", "LiveLinkHub");
122 Объявляет — FileReference ReceiptSrcPath = TargetReceipt.GetDefaultPath(ReceiptSrcDir, BaseExeName, Platform, Configuration, Architectures);
123 Объявляет — FileReference ReceiptDestPath = TargetReceipt.GetDefaultPath(ReceiptDestDir, BaseExeName, Platform, Configuration, Architectures);
124 Вызывает DirectoryReference.CreateDirectory(ReceiptDestPath.Directory)
126 Вызывает PostBuildSteps.Add($"echo Copying \"{ReceiptSrcPath}\" to \"{ReceiptDestPath}\"")
128 Если Platform == UnrealTargetPlatform.Win64
130   Вызывает PostBuildSteps.Add($"copy /Y \"{ReceiptSrcPath}\" \"{ReceiptDestPath}\"")
133 Иначе
134   Вызывает PostBuildSteps.Add($"cp -a \"{ReceiptSrcPath}\" \"{ReceiptDestPath}\"")
```

<a id="sym-9111"></a>

## LiveLinkHubLauncher

Source/Programs/LiveLinkHub/Source/LiveLinkHubLauncher/LiveLinkHubLauncher.Build.cs, строка 15 · method

```
LiveLinkHubLauncher(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 15–103

```
17 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "LiveLinkHub", "PluginBrowser", })
24 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ApplicationCore", "AssetRegistry", "Core", "CoreUObject", "DesktopPlatform", "Engine", "InputCore", "InstallBundleManager", "MediaUtils", "Messaging", "MoviePlayer", "MoviePlayerProxy", "ProfileVisualizer", "Projects", "PreLoadScreen", "RenderCore", "RHI", "Slate", "SlateCore", "StandaloneRenderer", "TraceLog", } )
51 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "Launch", "AutomationWorker", "AutomationController", "AutomationTest", "DerivedDataCache", "HeadMountedDisplay", "MRMesh", "SlateRHIRenderer", "SlateNullRenderer", } )
66 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "PropertyEditor", "DerivedDataCache", "ToolWidgets", "UnrealEd" })
75 Если Target.Configuration != UnrealTargetConfiguration.Shipping
77   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AutomationController", "AutomationTest", "AutomationWorker", })
85 Если Target.IsInPlatformGroup(UnrealPlatformGroup.Linux)
87   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "UnixCommonStartup" } )
94 Если Target.Platform.IsInGroup(UnrealPlatformGroup.Windows)
96   Вызывает PrivateDependencyModuleNames.Add("AgilitySDK")
99 Записывает в ShortName значение "LLHub"
100 Записывает в bRequiresPlatformSDK значение true
102 Вызывает AddRuntimeDependencies()
```

<a id="sym-9112"></a>

## AddRuntimeDependencies

Source/Programs/LiveLinkHub/Source/LiveLinkHubLauncher/LiveLinkHubLauncher.Build.cs, строка 105 · method

```
AddRuntimeDependencies()
```

AST · строки 105–142

```
107 Объявляет — DirectoryReference ModuleDirectoryRef = new DirectoryReference(ModuleDirectory);
108 Объявляет — FileReference ConfigLocation = FileReference.Combine(ModuleDirectoryRef, "RuntimeDependencies.ini");
109 Объявляет — ConfigHierarchy Config = new ConfigHierarchy(new List<ConfigFile>{ new ConfigFile(ConfigLocation) });
111 Если !Config.TryGetValues("LiveLinkHubLauncher", "RuntimeDependencies", out IReadOnlyList<string>? ConfigDependencies)
113   Объявляет — string Err = "Error reading runtime dependencies from config";
114   Вызывает Console.WriteLine(Err)
115   Выбрасывает исключение — throw new BuildException(Err);
118 Объявляет — FileFilter Filter = new FileFilter();
119 Перебор — foreach (string Rule in ConfigDependencies)
121   Вызывает Filter.AddRule(Rule)
125 Объявляет — HashSet<string> RestrictedFolderNames = new HashSet<string>(StringComparer.OrdinalIgnoreCase);
126 Вызывает RestrictedFolderNames.UnionWith(PlatformExports.GetPlatformFolderNames())
127 Вызывает RestrictedFolderNames.UnionWith(RestrictedFolder.GetNames())
128 Вызывает RestrictedFolderNames.ExceptWith(PlatformExports.GetIncludedFolderNames(Target.Platform))
129 Перебор — foreach (string RestrictedFolderName in RestrictedFolderNames)
131   Объявляет — string Rule = String.Format(".../{0}/...", RestrictedFolderName);
132   Вызывает Filter.AddRule(Rule, FileFilterType.Exclude)
136 Объявляет — List<FileReference> AbsFiles = Filter.ApplyToDirectory(new DirectoryReference(EngineDirectory), true);
137 Объявляет — IEnumerable<string> RelFiles = AbsFiles.Select(x => x.FullName.Replace(EngineDirectory, "$(EngineDir)"));
138 Перебор — foreach (string RelFile in RelFiles)
140   Вызывает RuntimeDependencies.Add(RelFile, StagedFileType.UFS)
```

<a id="sym-9113"></a>

## GenerateAnalyticsTableGenVersionFile

Source/Programs/Shared/EpicGames.Analytics.Generators/AnalyticsSourceGenHelper.cs, строка 32 · method

```
GenerateAnalyticsTableGenVersionFile()
```

AST · строки 32–52

```
34 Объявляет — StringBuilder sb = new();
35 Вызывает sb.Append($$"""
				namespace {{AnalyticsTableGenNamespace}}
				{
					/// <summary>
					/// Descriptor class for generated metadata.
					/// </summary>
					public static class AnalyticsTableGen
					{
						/// <summary>
						/// The version of the table gen.
						/// </summary>
						public const int Version=1;
					}
				}
				""")
51 Возвращает sb.ToString()
```

<a id="sym-9114"></a>

## GenerateAnalyticsTable

Source/Programs/Shared/EpicGames.Analytics.Generators/AnalyticsSourceGenHelper.cs, строка 59 · method

```
GenerateAnalyticsTable(AnalyticsTableToGenerate analyticstableToGenerate)
```

AST · строки 59–97

```
62 Объявляет — StringBuilder sb = new();
63 Вызывает sb.Append($$"""
				namespace {{AnalyticsTableGenNamespace}}
				{
					/// <summary>
					/// Generated Table Descriptor for {{analyticstableToGenerate.Name}}.
					/// </summary>
					public static class {{analyticstableToGenerate.Name}}Gen
					{

				""")
74 Вызывает sb.AppendLine($"\t\t/// <summary>")
75 Вызывает sb.AppendLine($"\t\t///Table name.")
76 Вызывает sb.AppendLine($"\t\t/// </summary>")
77 Вызывает sb.AppendLine($"\t\tpublic const string TableName= \"{analyticstableToGenerate.TableName}\";")
79 Вызывает sb.AppendLine($"\t\t/// <summary>")
80 Вызывает sb.AppendLine($"\t\t///Schema name.")
81 Вызывает sb.AppendLine($"\t\t/// </summary>")
82 Вызывает sb.AppendLine($"\t\tpublic const string SchemaName= \"{analyticstableToGenerate.Schema}\";")
84 Перебор — foreach (Tuple<string, string> member in analyticstableToGenerate.ColumnsNames)
86   Вызывает sb.AppendLine($"\t\t/// <summary>")
87   Вызывает sb.AppendLine($"\t\t/// Column descriptor for {member.Item1}.")
88   Вызывает sb.AppendLine($"\t\t/// </summary>")
89   Вызывает sb.AppendLine($"\t\tpublic const string {member.Item1} = \"{member.Item2}\";")
92 Вызывает sb.AppendLine("	}")
93 Вызывает sb.AppendLine("}")
95 Возвращает sb.ToString()
```

<a id="sym-9115"></a>

## AnalyticsTableToGenerate

Source/Programs/Shared/EpicGames.Analytics.Generators/AnalyticsTableGenerator.cs, строка 46 · method

```
AnalyticsTableToGenerate(string name, string schema, string tableName, List<Tuple<string, string>> propsValues)
```

Границы Ctags · строки 46–52

```
48 Записывает в Name значение name
49 Записывает в Schema значение schema
50 Записывает в TableName значение tableName
51 Записывает в ColumnsNames значение propsValues
```

<a id="sym-9116"></a>

## Initialize

Source/Programs/Shared/EpicGames.Analytics.Generators/AnalyticsTableGenerator.cs, строка 66 · method

```
Initialize(GeneratorInitializationContext context)
```

AST · строки 66–69

```
68 Вызывает context.RegisterForSyntaxNotifications(() => new SyntaxReceiver())
```

<a id="sym-9117"></a>

## Execute

Source/Programs/Shared/EpicGames.Analytics.Generators/AnalyticsTableGenerator.cs, строка 72 · method

```
Execute(GeneratorExecutionContext context)
```

AST · строки 72–126

```
74 Если context.SyntaxReceiver is not SyntaxReceiver
76   Завершает вызов без значения
79 Вызывает context.AddSource(AnalyticsSourceGenHelper.AnalyticsTableGenPrefix + ".g.cs", SourceText.From(AnalyticsSourceGenHelper.GenerateAnalyticsTableGenVersionFile(), Encoding.UTF8))
82 Объявляет — IEnumerable<INamedTypeSymbol> allTypes = GetAllNamedTypes(context.Compilation.GlobalNamespace);
90 Объявляет — HashSet<string> emittedHintNames = [];
92 Перебор — foreach (INamedTypeSymbol typeSymbol in allTypes)
94   Объявляет — ImmutableArray<AttributeData> attributes = typeSymbol.GetAttributes();
95   Если attributes.Length == 0
97     Переходит к следующей итерации — continue;
100   Если !attributes.Any(x => x.AttributeClass?.ToDisplayString() == "EpicGames.Analytics.Telemetry.AnalyticsTableGenAttribute")
102     Переходит к следующей итерации — continue;
105   Объявляет — AnalyticsTableToGenerate? attg = BuildAnalyticsTable(typeSymbol);
107   Если attg == null
109     Вызывает context.ReportDiagnostic(Diagnostic.Create(s_descriptor, Location.None, $"Failed to produce table for type: {typeSymbol.ToDisplayString()}"))
110     Переходит к следующей итерации — continue;
113   Объявляет — string result = AnalyticsSourceGenHelper.GenerateAnalyticsTable(attg.Value);
115   Объявляет — string hintBase = AnalyticsSourceGenHelper.AnalyticsTableGenSourcePrefix + "." + typeSymbol.Name;
116   Объявляет — string hintName = hintBase + ".g.cs";
117   Объявляет — int dedupeSuffix = 2;
118   Цикл с условием — while (!emittedHintNames.Add(hintName))
120     Записывает в hintName значение $"{hintBase}_{dedupeSuffix}.g.cs"
121     Операция — dedupeSuffix++
124   Вызывает context.AddSource(hintName, SourceText.From(result, Encoding.UTF8))
```

<a id="sym-9118"></a>

## OnVisitSyntaxNode

Source/Programs/Shared/EpicGames.Analytics.Generators/AnalyticsTableGenerator.cs, строка 132 · method

```
OnVisitSyntaxNode(SyntaxNode syntaxNode)
```

AST · строки 132–138

```
134 Если syntaxNode is TypeDeclarationSyntax tds && tds.AttributeLists.Count > 0
136   Вызывает CandidateTypes.Add(tds)
```

<a id="sym-9119"></a>

## BuildAnalyticsTable

Source/Programs/Shared/EpicGames.Analytics.Generators/AnalyticsTableGenerator.cs, строка 154 · method

```
BuildAnalyticsTable(INamedTypeSymbol telemetrySymbol)
```

AST · строки 154–213

```
156 Операция — #nullable enable
157 Объявляет — string? fullNamepsace = BuildFullNamespace(telemetrySymbol.ContainingNamespace);
158 Объявляет — string telemetryName = !String.IsNullOrEmpty(fullNamepsace) ? $"{fullNamepsace}_{telemetrySymbol.Name}" : telemetrySymbol.Name;
159 Объявляет — string? tableName = null;
160 Объявляет — string? schema = null;
162 Объявляет — List<Tuple<string, string>> columns = [];
164 Перебор — foreach (AttributeData attr in telemetrySymbol.GetAttributes())
166   Если attr.AttributeClass?.ToDisplayString() == "System.ComponentModel.DataAnnotations.Schema.TableAttribute"
168     Если attr.ConstructorArguments.Length > 0
170       Записывает в tableName значение attr.ConstructorArguments[0].Value as string
173     Перебор — foreach (KeyValuePair<string, TypedConstant> namedArg in attr.NamedArguments)
175       Если namedArg.Key == "Schema"
177         Записывает в schema значение namedArg.Value.Value as string
183 Объявляет — ITypeSymbol? current = telemetrySymbol;
184 Цикл с условием — while (current != null)
186   Перебор — foreach (IPropertySymbol prop in current.GetMembers().OfType<IPropertySymbol>())
188     Объявляет — string propertyName = prop.Name;
189     Объявляет — string? columnName = null;
191     Перебор — foreach (AttributeData attr in prop.GetAttributes())
193       Если attr.AttributeClass?.ToDisplayString() == "System.ComponentModel.DataAnnotations.Schema.ColumnAttribute"
195         Если attr.ConstructorArguments.Length > 0
197           Записывает в columnName значение attr.ConstructorArguments[0].Value as string
202     Если columnName != null
204       Вызывает columns.Add(new Tuple<string, string>(propertyName, columnName))
208   Записывает в current значение current.BaseType
211 Возвращает String.IsNullOrEmpty(tableName) ? null : new AnalyticsTableToGenerate(telemetryName, schema ?? String.Empty, tableName!, columns)
212 Операция — #nullable disable
```

<a id="sym-9120"></a>

## GetAllNamedTypes

Source/Programs/Shared/EpicGames.Analytics.Generators/AnalyticsTableGenerator.cs, строка 215 · method

```
GetAllNamedTypes(INamespaceSymbol ns)
```

AST · строки 215–234

```
217 Перебор — foreach (INamedTypeSymbol type in ns.GetTypeMembers())
219   Передаёт управление итератору — yield return type;
221   Перебор — foreach (INamedTypeSymbol nested in GetAllNestedTypes(type))
223     Передаёт управление итератору — yield return nested;
227 Перебор — foreach (INamespaceSymbol childNs in ns.GetNamespaceMembers())
229   Перебор — foreach (INamedTypeSymbol type in GetAllNamedTypes(childNs))
231     Передаёт управление итератору — yield return type;
```

<a id="sym-9121"></a>

## GetAllNestedTypes

Source/Programs/Shared/EpicGames.Analytics.Generators/AnalyticsTableGenerator.cs, строка 236 · method

```
GetAllNestedTypes(INamedTypeSymbol type)
```

AST · строки 236–247

```
238 Перебор — foreach (INamedTypeSymbol nested in type.GetTypeMembers())
240   Передаёт управление итератору — yield return nested;
242   Перебор — foreach (INamedTypeSymbol deeper in GetAllNestedTypes(nested))
244     Передаёт управление итератору — yield return deeper;
```

<a id="sym-9122"></a>

## SanitizeHashtable

Source/Programs/Shared/EpicGames.Analytics.PerformanceTrends/PerformanceTrendTelemetry.cs, строка 47 · method

```
SanitizeHashtable(Hashtable source)
```

AST · строки 47–88

```
49 Если source == null
51   Возвращает null
54 Объявляет — Hashtable sanitized = new(source.Count);
56 Перебор — foreach (DictionaryEntry entry in source)
58   Если entry.Key is string sourceKey
60     Объявляет — string sanitizedKey = sourceKey.Trim().Replace("/", "_", StringComparison.Ordinal) .Replace(" ", "_", StringComparison.Ordinal) .Replace("<", "_lt_", StringComparison.Ordinal) .Replace(">", "_gt_", StringComparison.Ordinal);
66     Объявляет — string finalKey = sanitizedKey;
67     Объявляет — bool wasSanitized = sourceKey != finalKey;
68     Объявляет — int suffix = 1;
73     Цикл с условием — while (wasSanitized && (source.ContainsKey(finalKey) || sanitized.ContainsKey(finalKey)))
75       Операция — suffix++
76       Записывает в finalKey значение $"{sanitizedKey}_{suffix}"
79     Записывает в sanitized[finalKey] значение entry.Value
82   Иначе
83     Записывает в sanitized[entry.Key] значение entry.Value
87 Возвращает sanitized
```

<a id="sym-9123"></a>

## CreateFilteredHashtable

Source/Programs/Shared/EpicGames.Analytics.PerformanceTrends/PerformanceTrendTelemetry.cs, строка 121 · method

```
CreateFilteredHashtable(Hashtable sourceTable)
```

AST · строки 121–135

```
123 Объявляет — Hashtable returnTable = [];
125 Цикл — for (int i = 0; i < StandardMetadataKeys.Length; i++)
127   Объявляет — string key = StandardMetadataKeys[i];
128   Если sourceTable.ContainsKey(key)
130     Записывает в returnTable[key] значение sourceTable[key]
134 Возвращает returnTable
```

<a id="sym-9124"></a>

## MergeLeftCopy

Source/Programs/Shared/EpicGames.Analytics.Telemetry/AnalyticsTelemetryHelpers.cs, строка 19 · method

```
MergeLeftCopy(Hashtable left, Hashtable right, bool overrideTarget = true)
```

AST · строки 19–26

```
21 Объявляет — Hashtable result = new(left);
23 Вызывает MergeLeft(result, right, overrideTarget)
25 Возвращает result
```

<a id="sym-9125"></a>

## MergeLeft

Source/Programs/Shared/EpicGames.Analytics.Telemetry/AnalyticsTelemetryHelpers.cs, строка 35 · method

```
MergeLeft(Hashtable left, Hashtable right, bool overrideTarget = true)
```

AST · строки 35–53

```
37 Если left == right
39   Возвращает left
42 Перебор — foreach (DictionaryEntry entry in right)
44   Если !overrideTarget && left.ContainsKey(entry.Key)
46     Переходит к следующей итерации — continue;
49   Записывает в left[entry.Key] значение entry.Value
52 Возвращает left
```

<a id="sym-9126"></a>

## InitializeKeys

Source/Programs/Shared/EpicGames.Analytics.Telemetry/ColumnValidator.cs, строка 22 · method

```
InitializeKeys()
```

AST · строки 22–62

```
24 Если s_columnKeys != null && s_propertyKeys != null
26   Завершает вызов без значения
29 Под блокировкой — lock (s_initLock)
31   Объявляет — HashSet<string> columnKeys = new(16, StringComparer.OrdinalIgnoreCase);
32   Объявляет — HashSet<string> propertyKeys = new(16, StringComparer.OrdinalIgnoreCase);
34   Объявляет — PropertyInfo[] props = typeof(T).GetProperties( BindingFlags.Instance | BindingFlags.Public | BindingFlags.NonPublic | BindingFlags.DeclaredOnly);
40   Перебор — foreach (PropertyInfo prop in props)
42     Объявляет — ColumnAttribute? columnAttr = prop.GetCustomAttribute<ColumnAttribute>();
44     Если columnAttr != null
47       Если String.IsNullOrEmpty(columnAttr.Name)
49         Вызывает columnKeys.Add(prop.Name.ToUpperInvariant())
52       Иначе
53         Вызывает columnKeys.Add(columnAttr.Name.ToUpperInvariant())
55       Вызывает propertyKeys.Add(prop.Name.ToUpperInvariant())
59   Записывает в s_columnKeys значение columnKeys
60   Записывает в s_propertyKeys значение propertyKeys
```

<a id="sym-9127"></a>

## ReplicateAsHashSet

Source/Programs/Shared/EpicGames.Analytics.Telemetry/ColumnValidator.cs, строка 66 · method

```
ReplicateAsHashSet(Hashtable source, bool fuzzyReplication)
```

AST · строки 66–86

```
68 Объявляет — HashSet<string> sourceKeys = new(source.Count, StringComparer.OrdinalIgnoreCase);
69 Перебор — foreach (object key in source.Keys)
71   Если key is string s
74     Если fuzzyReplication
76       Записывает в s значение s.Trim() .Replace("_", "", StringComparison.Ordinal) .Replace(" ", "", StringComparison.Ordinal)
81     Вызывает sourceKeys.Add(s)
85 Возвращает sourceKeys
```

<a id="sym-9128"></a>

## HasCompleteKeySet

Source/Programs/Shared/EpicGames.Analytics.Telemetry/ColumnValidator.cs, строка 88 · method

```
HasCompleteKeySet(Hashtable source, HashSet<string> comparisonKeys, bool fuzzyMatch, List<string>? missingColumns)
```

AST · строки 88–103

```
90 Объявляет — HashSet<string> sourceKeys = ReplicateAsHashSet(source, fuzzyMatch);
92 Объявляет — bool allPresent = true;
93 Перебор — foreach (string requiredKey in comparisonKeys!)
95   Если !sourceKeys.Contains(requiredKey)
97     Вызывает missingColumns?.Add(requiredKey)
98     Записывает в allPresent значение false
102 Возвращает allPresent
```

<a id="sym-9129"></a>

## HasCompleteColumnSet

Source/Programs/Shared/EpicGames.Analytics.Telemetry/ColumnValidator.cs, строка 116 · method

```
HasCompleteColumnSet(Hashtable source, List<string>? missingColumns)
```

AST · строки 116–126

```
119 Если s_columnKeys == null
121   Вызывает InitializeKeys()
125 Возвращает HasCompleteKeySet(source, s_columnKeys!, false, missingColumns)
```

<a id="sym-9130"></a>

## HasCompletePropertySet

Source/Programs/Shared/EpicGames.Analytics.Telemetry/ColumnValidator.cs, строка 138 · method

```
HasCompletePropertySet(Hashtable source, bool fuzzyMatch, List<string>? missingColumns)
```

AST · строки 138–147

```
141 Если s_propertyKeys == null
143   Вызывает InitializeKeys()
146 Возвращает HasCompleteKeySet(source, s_propertyKeys!, fuzzyMatch, missingColumns)
```

<a id="sym-9131"></a>

## TelemetryEventAttribute

Source/Programs/Shared/EpicGames.Analytics.Telemetry/TelemetryEventAttribute.cs, строка 24 · method

```
TelemetryEventAttribute(string eventName)
```

Границы Ctags · строки 24–27

```
26 Записывает в EventName значение eventName
```

<a id="sym-9132"></a>

## AddAspnetConverters

Source/Programs/Shared/EpicGames.AspNet/CbConvertersAspnet.cs, строка 19 · method

```
AddAspnetConverters()
```

AST · строки 19–23

```
21 Вызывает CbConverter.AddConverter(typeof(ProblemDetails), new CbProblemDetailsConverter())
22 Вызывает CbConverter.AddConverter(typeof(ValidationProblemDetails), new CbValidationProblemDetailsConverter())
```

<a id="sym-9133"></a>

## Read

Source/Programs/Shared/EpicGames.AspNet/CbConvertersAspnet.cs, строка 32 · method

```
Read(CbField field)
```

AST · строки 32–48

```
34 Если !field.IsObject()
36   Выбрасывает исключение — throw new CbException($"Error converting field \"{field.Name}\" to ProblemDetails. Expected CbObject.");
39 Объявляет — ProblemDetails result = new() { Title = field[new Utf8String("title")].AsString(), Detail = field[new Utf8String("detail")].AsString(), Type = field[new Utf8String("type")].AsString(), Instance = field[new Utf8String("instance")].AsString(), Status = field[new Utf8String("status")].AsInt32() };
47 Возвращает result
```

<a id="sym-9134"></a>

## Write

Source/Programs/Shared/EpicGames.AspNet/CbConvertersAspnet.cs, строка 51 · method

```
Write(CbWriter writer, ProblemDetails problemDetails)
```

AST · строки 51–54

```
53 Вызывает writer.WriteObject(ToCbObject(problemDetails))
```

<a id="sym-9135"></a>

## WriteNamed

Source/Programs/Shared/EpicGames.AspNet/CbConvertersAspnet.cs, строка 57 · method

```
WriteNamed(CbWriter writer, CbFieldName name, ProblemDetails problemDetails)
```

AST · строки 57–60

```
59 Вызывает writer.WriteField(name, ToCbObject(problemDetails).AsField())
```

<a id="sym-9136"></a>

## ToCbObject

Source/Programs/Shared/EpicGames.AspNet/CbConvertersAspnet.cs, строка 67 · method

```
ToCbObject(ProblemDetails problemDetails)
```

AST · строки 67–96

```
69 Объявляет — CbWriter objectWriter = new();
70 Вызывает objectWriter.BeginObject()
72 Вызывает objectWriter.WriteString(new Utf8String("title"), problemDetails.Title)
73 Если !String.IsNullOrEmpty(problemDetails.Detail)
75   Вызывает objectWriter.WriteString(new Utf8String("detail"), problemDetails.Detail)
78 Если !String.IsNullOrEmpty(problemDetails.Type)
80   Вызывает objectWriter.WriteString(new Utf8String("type"), problemDetails.Type)
83 Если !String.IsNullOrEmpty(problemDetails.Instance)
85   Вызывает objectWriter.WriteString(new Utf8String("instance"), problemDetails.Instance)
88 Если problemDetails.Status.HasValue
90   Вызывает objectWriter.WriteInteger(new Utf8String("status"), problemDetails.Status.Value)
93 Вызывает objectWriter.EndObject()
95 Возвращает objectWriter.ToObject()
```

<a id="sym-9137"></a>

## Read

Source/Programs/Shared/EpicGames.AspNet/CbConvertersAspnet.cs, строка 105 · method

```
Read(CbField field)
```

AST · строки 105–136

```
107 Если !field.IsObject()
109   Выбрасывает исключение — throw new CbException($"Error converting field \"{field.Name}\" to ValidationProblemDetails. Expected CbObject.");
112 Объявляет — Dictionary<string, string[]> errors = [];
114 Перебор — foreach (CbField error in field[new Utf8String("errors")].AsObject())
116   Объявляет — List<string> errorValuesList = [];
118   Перебор — foreach (CbField errorValue in error.AsArray())
120     Вызывает errorValuesList.Add(errorValue.AsString())
123   Записывает в errors[error.Name.ToString()] значение [.. errorValuesList]
126 Объявляет — ValidationProblemDetails result = new() { Title = field[new Utf8String("title")].AsString(), Detail = field[new Utf8String("detail")].AsString(), Type = field[new Utf8String("type")].AsString(), Instance = field[new Utf8String("instance")].AsString(), Status = field[new Utf8String("status")].AsInt32(), Errors = errors };
135 Возвращает result
```

<a id="sym-9138"></a>

## Write

Source/Programs/Shared/EpicGames.AspNet/CbConvertersAspnet.cs, строка 139 · method

```
Write(CbWriter writer, ValidationProblemDetails validationProblemDetails)
```

AST · строки 139–142

```
141 Вызывает writer.WriteObject(ToCbObject(validationProblemDetails))
```

<a id="sym-9139"></a>

## WriteNamed

Source/Programs/Shared/EpicGames.AspNet/CbConvertersAspnet.cs, строка 145 · method

```
WriteNamed(CbWriter writer, CbFieldName name, ValidationProblemDetails validationProblemDetails)
```

AST · строки 145–148

```
147 Вызывает writer.WriteField(name, ToCbObject(validationProblemDetails).AsField())
```

<a id="sym-9140"></a>

## ToCbObject

Source/Programs/Shared/EpicGames.AspNet/CbConvertersAspnet.cs, строка 155 · method

```
ToCbObject(ValidationProblemDetails validationProblemDetails)
```

AST · строки 155–203

```
157 Объявляет — CbWriter objectWriter = new();
158 Вызывает objectWriter.BeginObject()
160 Вызывает objectWriter.WriteString(new Utf8String("title"), validationProblemDetails.Title)
161 Если !String.IsNullOrEmpty(validationProblemDetails.Detail)
163   Вызывает objectWriter.WriteString(new Utf8String("detail"), validationProblemDetails.Detail)
166 Если !String.IsNullOrEmpty(validationProblemDetails.Type)
168   Вызывает objectWriter.WriteString(new Utf8String("type"), validationProblemDetails.Type)
171 Если !String.IsNullOrEmpty(validationProblemDetails.Instance)
173   Вызывает objectWriter.WriteString(new Utf8String("instance"), validationProblemDetails.Instance)
176 Если validationProblemDetails.Status.HasValue
178   Вызывает objectWriter.WriteInteger(new Utf8String("status"), validationProblemDetails.Status.Value)
181 Если validationProblemDetails.Errors.Count > 0
183   Вызывает objectWriter.BeginObject("errors")
185   Перебор — foreach (KeyValuePair<string, string[]> error in validationProblemDetails.Errors)
187     Вызывает objectWriter.BeginArray(error.Key, CbFieldType.String)
189     Перебор — foreach (string errorValue in error.Value)
191       Вызывает objectWriter.WriteStringValue(errorValue)
194     Вызывает objectWriter.EndArray()
197   Вызывает objectWriter.EndObject()
200 Вызывает objectWriter.EndObject()
202 Возвращает objectWriter.ToObject()
```

<a id="sym-9141"></a>

## MaybeThrowSlowSendException

Source/Programs/Shared/EpicGames.AspNet/ClientSendSlowException.cs, строка 18 · method

```
MaybeThrowSlowSendException(BadHttpRequestException e)
```

AST · строки 18–37

```
24 Если e.Message.Contains("MinRequestBodyDataRate", StringComparison.Ordinal)
26   Выбрасывает исключение — throw new ClientSendSlowException(e);
31 Если e.Message.Contains("Unexpected end of request content", StringComparison.Ordinal)
33   Выбрасывает исключение — throw new ClientSendSlowException(e);
36 Возвращает true
```

<a id="sym-9142"></a>

## CbInputFormatter

Source/Programs/Shared/EpicGames.AspNet/CompactBinaryFormatter.cs, строка 51 · method

```
CbInputFormatter()
```

Границы Ctags · строки 51–54

```
53 Вызывает SupportedMediaTypes.Add(MediaTypeHeaderValue.Parse(CustomMediaTypeNames.UnrealCompactBinary))
```

<a id="sym-9143"></a>

## CanReadType

Source/Programs/Shared/EpicGames.AspNet/CompactBinaryFormatter.cs, строка 57 · method

```
CanReadType(Type type)
```

AST · строки 57–60

```
59 Возвращает true
```

<a id="sym-9144"></a>

## ReadRequestBodyAsync

Source/Programs/Shared/EpicGames.AspNet/CompactBinaryFormatter.cs, строка 63 · method

```
ReadRequestBodyAsync(InputFormatterContext context)
```

AST · строки 63–99

```
66 Объявляет — byte[] data;
67 Защищённый блок — try
69   Объявляет — using MemoryStream stream = new();
70   Операция — await context.HttpContext.Request.Body.CopyToAsync(stream)
71   Записывает в data значение stream.ToArray()
73   Обработчик исключения — catch (BadHttpRequestException e)
75     Вызывает ClientSendSlowExceptionUtil.MaybeThrowSlowSendException(e)
76     Выбрасывает исключение — throw;
80 Объявляет — CbField field;
81 Защищённый блок — try
83   Записывает в field значение new CbField(data)
85   Обработчик исключения — catch (Exception ex)
87     Объявляет — ILogger<CbInputFormatter> logger = context.HttpContext.RequestServices.GetRequiredService<ILogger<CbInputFormatter>>();
88     Вызывает logger.LogError(ex, "Unable to parse compact binary: {Dump}", FormatHexDump(data, 256))
89     Перебор — foreach ((string name, StringValues values) in context.HttpContext.Request.Headers)
91       Перебор — foreach (string? value in values)
93         Вызывает logger.LogInformation("Header {Name}: {Value}", name, value)
96     Выбрасывает исключение — throw new Exception($"Unable to parse compact binary request: {FormatHexDump(data, 256)}", ex);
98 Возвращает await InputFormatterResult.SuccessAsync(CbSerializer.Deserialize(new CbField(data), context.ModelType)!)
```

<a id="sym-9145"></a>

## FormatHexDump

Source/Programs/Shared/EpicGames.AspNet/CompactBinaryFormatter.cs, строка 107 · method

```
FormatHexDump(byte[] data, int maxLength)
```

AST · строки 107–120

```
109 Объявляет — ReadOnlySpan<byte> span = data.AsSpan(0, Math.Min(data.Length, maxLength));
110 Объявляет — string hexString = StringUtils.FormatHexString(span);
112 Объявляет — char[] hexDump = new char[span.Length * 3];
113 Цикл — for (int idx = 0; idx < span.Length; idx++)
115   Записывает в hexDump[(idx * 3) + 0] значение ((idx & 15) == 0) ? '\n' : ' '
116   Записывает в hexDump[(idx * 3) + 1] значение hexString[(idx * 2) + 0]
117   Записывает в hexDump[(idx * 3) + 2] значение hexString[(idx * 2) + 1]
119 Возвращает new string(hexDump)
```

<a id="sym-9146"></a>

## CbOutputFormatter

Source/Programs/Shared/EpicGames.AspNet/CompactBinaryFormatter.cs, строка 131 · method

```
CbOutputFormatter()
```

Границы Ctags · строки 131–134

```
133 Вызывает SupportedMediaTypes.Add(MediaTypeHeaderValue.Parse(CustomMediaTypeNames.UnrealCompactBinary))
```

<a id="sym-9147"></a>

## WriteResponseBodyAsync

Source/Programs/Shared/EpicGames.AspNet/CompactBinaryFormatter.cs, строка 143 · method

```
WriteResponseBodyAsync(OutputFormatterWriteContext context)
```

AST · строки 143–155

```
145 Объявляет — ReadOnlyMemory<byte> data;
146 Если context.Object is CbObject obj
148   Записывает в data значение obj.GetView()
151 Иначе
152   Записывает в data значение CbSerializer.Serialize(context.ObjectType!, context.Object!).GetView()
154 Операция — await context.HttpContext.Response.BodyWriter.WriteAsync(data)
```

<a id="sym-9148"></a>

## ServerTimingMetric

Source/Programs/Shared/EpicGames.AspNet/ServerTimings.cs, строка 46 · method

```
ServerTimingMetric(string metricName, double? duration, string? description)
```

Границы Ctags · строки 46–53

```
48 Записывает в _metricName значение metricName
49 Записывает в _duration значение duration
50 Записывает в _description значение description
52 Записывает в _serverTimingMetric значение null
```

<a id="sym-9149"></a>

## ToString

Source/Programs/Shared/EpicGames.AspNet/ServerTimings.cs, строка 59 · method

```
ToString()
```

AST · строки 59–83

```
61 Если _serverTimingMetric != null
63   Возвращает _serverTimingMetric
66 Объявляет — StringBuilder sb = new(_metricName);
67 Если _duration != null
69   Вызывает sb.Append(";dur=")
70   Вызывает sb.Append(_duration.Value.ToString(CultureInfo.InvariantCulture))
73 Если !String.IsNullOrEmpty(_description)
75   Вызывает sb.Append(";desc=\"")
76   Вызывает sb.Append(_description)
77   Вызывает sb.Append('"')
80 Записывает в _serverTimingMetric значение sb.ToString()
82 Возвращает _serverTimingMetric
```

<a id="sym-9150"></a>

## AddServerTimingMetric

Source/Programs/Shared/EpicGames.AspNet/ServerTimings.cs, строка 97 · method

```
AddServerTimingMetric(string metricName, double? duration, string? description)
```

Комментарий исходника

```
<summary>
Adds a server timing metric
</summary>
<param name="metricName">The name of the metric</param>
<param name="duration">The duration in milliseconds</param>
<param name="description">Optional description</param>
```

<a id="sym-9151"></a>

## CreateServerTimingMetricScope

Source/Programs/Shared/EpicGames.AspNet/ServerTimings.cs, строка 105 · method

```
CreateServerTimingMetricScope(string metricName, string? description)
```

Комментарий исходника

```
<summary>
Creates a scoped metric that measures duration automatically
</summary>
<param name="metricName">The name of the metric</param>
<param name="description">Optional description</param>
<returns>A disposable scoped metric</returns>
```

<a id="sym-9152"></a>

## ServerTimingMetricScoped

Source/Programs/Shared/EpicGames.AspNet/ServerTimings.cs, строка 144 · method

```
ServerTimingMetricScoped(IServerTiming timingManager, string metricName, string? description)
```

Границы Ctags · строки 144–150

```
146 Записывает в _timingManager значение timingManager
147 Записывает в _metricName значение metricName
148 Записывает в _description значение description
149 Записывает в _startTime значение DateTime.Now
```

<a id="sym-9153"></a>

## Dispose

Source/Programs/Shared/EpicGames.AspNet/ServerTimings.cs, строка 155 · method

```
Dispose()
```

AST · строки 155–159

```
157 Объявляет — TimeSpan duration = DateTime.Now - _startTime;
158 Вызывает _timingManager.AddServerTimingMetric(_metricName, duration.TotalMilliseconds, _description)
```

<a id="sym-9154"></a>

## AddServerTimingMetric

Source/Programs/Shared/EpicGames.AspNet/ServerTimings.cs, строка 173 · method

```
AddServerTimingMetric(string metricName, double? duration, string? description)
```

AST · строки 173–176

```
175 Вызывает _metrics.Add(new ServerTimingMetric(metricName, duration, description))
```

<a id="sym-9155"></a>

## CreateServerTimingMetricScope

Source/Programs/Shared/EpicGames.AspNet/ServerTimings.cs, строка 179 · method

```
CreateServerTimingMetricScope(string metricName, string? description)
```

AST · строки 179–182

```
181 Возвращает new ServerTimingMetricScoped(this, metricName, description)
```

<a id="sym-9156"></a>

## ServerTimingMiddleware

Source/Programs/Shared/EpicGames.AspNet/ServerTimings.cs, строка 202 · method

```
ServerTimingMiddleware(RequestDelegate next)
```

Границы Ctags · строки 202–205

```
204 Записывает в _next значение next ?? throw new ArgumentNullException(nameof(next))
```

<a id="sym-9157"></a>

## InvokeAsync

Source/Programs/Shared/EpicGames.AspNet/ServerTimings.cs, строка 212 · method

```
InvokeAsync(HttpContext context)
```

AST · строки 212–223

```
214 Объявляет — IServerTiming serverTiming = context.RequestServices.GetRequiredService<IServerTiming>();
215 Если AllowsTrailers(context.Request) && context.Response.SupportsTrailers()
217   Операция — await HandleServerTimingAsTrailerHeaderAsync(context, serverTiming)
220 Иначе
221   Операция — await HandleServerTimingAsResponseHeadersAsync(context, serverTiming)
```

<a id="sym-9158"></a>

## AllowsTrailers

Source/Programs/Shared/EpicGames.AspNet/ServerTimings.cs, строка 230 · method

```
AllowsTrailers(HttpRequest request)
```

AST · строки 230–233

```
232 Возвращает request.Headers.ContainsKey("TE") && request.Headers["TE"].Contains("trailers")
```

<a id="sym-9159"></a>

## HandleServerTimingAsTrailerHeaderAsync

Source/Programs/Shared/EpicGames.AspNet/ServerTimings.cs, строка 241 · method

```
HandleServerTimingAsTrailerHeaderAsync(HttpContext context, IServerTiming serverTiming)
```

AST · строки 241–252

```
243 Вызывает context.Response.DeclareTrailer("Server-Timing")
245 Операция — await _next(context)
248 Объявляет — string serverTimingValue = serverTiming.Metrics.Count != 0 ? String.Join(",", serverTiming.Metrics.Take(10)) : "";
249 Вызывает context.Response.AppendTrailer( "Server-Timing", serverTimingValue)
```

<a id="sym-9160"></a>

## HandleServerTimingAsResponseHeadersAsync

Source/Programs/Shared/EpicGames.AspNet/ServerTimings.cs, строка 260 · method

```
HandleServerTimingAsResponseHeadersAsync(HttpContext context, IServerTiming serverTiming)
```

AST · строки 260–274

```
262 Вызывает context.Response.OnStarting(() => { if (serverTiming.Metrics.Count != 0) { string serverTimingValue = String.Join(",", serverTiming.Metrics.Take(10)); context.Response.Headers.Append("Server-Timing", serverTimingValue); } return Task.CompletedTask; })
273 Возвращает _next(context)
```

<a id="sym-9161"></a>

## AddServerTiming

Source/Programs/Shared/EpicGames.AspNet/ServerTimings.cs, строка 287 · method

```
AddServerTiming(this IServiceCollection services)
```

AST · строки 287–292

```
289 Вызывает services.AddScoped<IServerTiming, ServerTiming>()
291 Возвращает services
```

<a id="sym-9162"></a>

## Setup

Source/Programs/Shared/EpicGames.Benchmarks/HashBenchmarks.cs, строка 23 · method

```
Setup()
```

AST · строки 23–27

```
25 Записывает в _data значение new byte[DataLength]
26 Вызывает new Random(0).NextBytes(_data)
```

<a id="sym-9163"></a>

## IOHash

Source/Programs/Shared/EpicGames.Benchmarks/HashBenchmarks.cs, строка 30 · method

```
IOHash()
```

AST · строки 30–33

```
32 Возвращает IoHash.Compute(_data)
```

<a id="sym-9164"></a>

## ContentHashSHA1

Source/Programs/Shared/EpicGames.Benchmarks/HashBenchmarks.cs, строка 36 · method

```
ContentHashSHA1()
```

AST · строки 36–39

```
38 Возвращает ContentHash.SHA1(_data!)
```

<a id="sym-9165"></a>

## ContentHashMD5

Source/Programs/Shared/EpicGames.Benchmarks/HashBenchmarks.cs, строка 42 · method

```
ContentHashMD5()
```

AST · строки 42–45

```
44 Возвращает ContentHash.MD5(_data!)
```

<a id="sym-9166"></a>

## MD5Hash

Source/Programs/Shared/EpicGames.Benchmarks/HashBenchmarks.cs, строка 48 · method

```
MD5Hash()
```

AST · строки 48–51

```
50 Возвращает Md5Hash.Compute(_data!)
```

<a id="sym-9167"></a>

## Main

Source/Programs/Shared/EpicGames.Benchmarks/Program.cs, строка 9 · method

```
Main(string[] args)
```

AST · строки 9–12

```
11 Записывает в _ значение BenchmarkRunner.Run(typeof(Program).Assembly, args: args)
```

<a id="sym-9168"></a>

## TestParseOwnProject

Source/Programs/Shared/EpicGames.Build.Tests/DotnetProjectInfoTests.cs, строка 18 · method

```
TestParseOwnProject()
```

AST · строки 18–35

```
20 Объявляет — FileReference ownProjectPath = GetOwnProjectPath();
21 Объявляет — DotnetProjectInfo projectInfo;
22 Защищённый блок — try
24   Записывает в projectInfo значение DotnetProjectInfo.Read(ownProjectPath, new Dictionary<string, string>())
26   Обработчик исключения — catch (FileNotFoundException ex) when (ex.Message.Contains("System.Runtime", StringComparison.Ordinal))
28     Вызывает Assert.Inconclusive("MSBuild SDK version mismatch - test requires matching .NET SDK version")
29     Завершает вызов без значения
33 Вызывает CollectionAssert.Contains(projectInfo.Properties.Keys.ToList(), "IsPackable")
34 Вызывает Assert.AreEqual("false", projectInfo.Properties["IsPackable"])
```

<a id="sym-9169"></a>

## TestCanParseSameProjectRepeatedly

Source/Programs/Shared/EpicGames.Build.Tests/DotnetProjectInfoTests.cs, строка 38 · method

```
TestCanParseSameProjectRepeatedly()
```

AST · строки 38–51

```
40 Объявляет — FileReference ownProjectPath = GetOwnProjectPath();
41 Защищённый блок — try
43   Записывает в _ значение DotnetProjectInfo.Read(ownProjectPath, new Dictionary<string, string>())
44   Записывает в _ значение DotnetProjectInfo.Read(ownProjectPath, new Dictionary<string, string>())
45   Записывает в _ значение DotnetProjectInfo.Read(ownProjectPath, new Dictionary<string, string>())
47   Обработчик исключения — catch (FileNotFoundException ex) when (ex.Message.Contains("System.Runtime", StringComparison.Ordinal))
49     Вызывает Assert.Inconclusive("MSBuild SDK version mismatch - test requires matching .NET SDK version")
```

<a id="sym-9170"></a>

## GetOwnProjectPath

Source/Programs/Shared/EpicGames.Build.Tests/DotnetProjectInfoTests.cs, строка 53 · method

```
GetOwnProjectPath()
```

AST · строки 53–75

```
55 Объявляет — DirectoryReference? searchDirectory = new(Assembly.GetExecutingAssembly().Location);
56 Объявляет — FileReference? maybeOwnProjectPath = null;
57 Цикл с условием — while (searchDirectory is not null)
59   Записывает в maybeOwnProjectPath значение FileReference.Combine(searchDirectory, "EpicGames.Build.Tests.csproj")
60   Если FileReference.Exists(maybeOwnProjectPath)
62     Выходит из ближайшего цикла или switch — break;
65   Записывает в searchDirectory значение searchDirectory.ParentDirectory
66   Записывает в maybeOwnProjectPath значение null
69 Если maybeOwnProjectPath is null
71   Вызывает Assert.Inconclusive("Could not find own project file to test")
74 Возвращает maybeOwnProjectPath
```

<a id="sym-9171"></a>

## CommandInfo

Source/Programs/Shared/EpicGames.Build/Automation/CommandLine.cs, строка 11 · method

```
CommandInfo(string CommandNameIn)
```

Комментарий исходника

```
<summary>
Command to execute info.
</summary>
```

<a id="sym-9172"></a>

## ParsedCommandLine

Source/Programs/Shared/EpicGames.Build/Automation/CommandLine.cs, строка 34 · method

```
ParsedCommandLine(Dictionary<string, string> GlobalParameters, HashSet<string> IgnoredGlobalParameters)
```

Границы Ctags с фрагментами · строки 34–121

```
39 Объявляет — public Dictionary<string, string> GlobalParameters
41 Фрагмент с неоднозначным синтаксисом — get
41 Операция — ;
42 Объявляет — private set;
43 Фрагмент с неоднозначным синтаксисом — =
43 Операция — new Dictionary<string, string>(GlobalParameters, StringComparer.InvariantCultureIgnoreCase)
45 Объявляет — public HashSet<string> IgnoredGlobalParameters
47 Фрагмент с неоднозначным синтаксисом — get
47 Операция — ;
48 Объявляет — private set;
49 Фрагмент с неоднозначным синтаксисом — =
49 Операция — new HashSet<string>(IgnoredGlobalParameters, StringComparer.InvariantCultureIgnoreCase)
51 Объявляет — readonly HashSet<string> GlobalParameterValues = new(StringComparer.InvariantCultureIgnoreCase);
53 Вложенное определение — public void SetGlobal(string Parameter)
68 Вложенное определение — public bool TrySetGlobal(string Parameter)
84 Вложенное определение — public bool IsSetGlobal(string Parameter)
99 Объявляет — Dictionary<string, object?> UncheckedParameters = new(StringComparer.InvariantCultureIgnoreCase);
100 Вложенное определение — public void SetUnchecked(string Name, object? Value = null)
105 Вложенное определение — public bool IsSetUnchecked(string Name)
110 Вложенное определение — public object? GetValueUnchecked(string Name)
115 Вложенное определение — public bool IsParameterIgnored(string Parameter)
120 Объявляет — public List<CommandInfo> CommandsToExecute = [];
```

<a id="sym-9173"></a>

## FormatCommandLine

Source/Programs/Shared/EpicGames.Build/Automation/FormatCommandLine.cs, строка 16 · method

```
FormatCommandLine(IEnumerable<string> arguments)
```

AST · строки 16–28

```
18 Объявляет — StringBuilder result = new();
19 Перебор — foreach (string argument in arguments)
21   Если result.Length > 0
23     Вызывает result.Append(' ')
25   Вызывает result.Append(FormatArgumentForCommandLine(argument))
27 Возвращает result.ToString()
```

<a id="sym-9174"></a>

## FormatArgumentForCommandLine

Source/Programs/Shared/EpicGames.Build/Automation/FormatCommandLine.cs, строка 35 · method

```
FormatArgumentForCommandLine(string argument)
```

AST · строки 35–55

```
38 Объявляет — int spaceIdx = argument.IndexOf(' ', StringComparison.Ordinal);
39 Если spaceIdx == -1
41   Возвращает argument
45 Если argument.Contains('"', StringComparison.Ordinal) && !argument.Contains("\\\"", StringComparison.Ordinal)
47   Записывает в argument значение argument.Replace("\"", "\\\"", StringComparison.Ordinal)
51 Объявляет — int equalsIdx = argument.IndexOf('=', StringComparison.Ordinal);
52 Возвращает argument.StartsWith('-') && equalsIdx != -1 && equalsIdx < spaceIdx ? $"{argument.Substring(0, equalsIdx)}=\"{argument.Substring(equalsIdx + 1)}\"" : $"\"{argument}\""
```

<a id="sym-9175"></a>

## RunSingleInstanceAsync

Source/Programs/Shared/EpicGames.Build/Automation/ProcessSingleton.cs, строка 26 · method

```
RunSingleInstanceAsync(Func<Task<ExitCode>> main, bool bWaitForUATMutex, ILogger logger)
```

AST · строки 26–34

```
30 Объявляет — TaskCompletionSource<ExitCode> result = new();
31 Объявляет — Thread thread = new(() => RunSingleInstanceThread(main, result, bWaitForUATMutex, logger));
32 Вызывает thread.Start()
33 Возвращает await result.Task
```

<a id="sym-9176"></a>

## RunSingleInstanceThread

Source/Programs/Shared/EpicGames.Build/Automation/ProcessSingleton.cs, строка 36 · method

```
RunSingleInstanceThread(Func<Task<ExitCode>> main, TaskCompletionSource<ExitCode> result, bool bWaitForUATMutex, ILogger logger)
```

AST · строки 36–82

```
38 Защищённый блок — try
40   Объявляет — bool allowMultipleInsances = (Environment.GetEnvironmentVariable("uebp_UATMutexNoWait") == "1");
42   Объявляет — FileReference entryAssemblyLocation = FileReference.FromString(Assembly.GetEntryAssembly()?.GetOriginalLocation()) ?? Unreal.DotnetPath;
45   Объявляет — string mutexName = GlobalSingleInstanceMutex.GetUniqueMutexForPath(entryAssemblyLocation.GetFileNameWithoutExtension(), entryAssemblyLocation);
46   Область использования — using (Mutex singleInstanceMutex = new(true, mutexName, out bool bCreatedMutex))
48     Записывает в IsSoleInstance значение bCreatedMutex
50     Если !IsSoleInstance && allowMultipleInsances == false
52       Если bWaitForUATMutex
54         Вызывает logger.LogWarning("Another instance of UAT at '{File}' is running, and the -WaitForUATMutex parameter has been used. Waiting for other UAT to finish...", entryAssemblyLocation)
55         Объявляет — int seconds = 0;
56         Цикл с условием — while (WaitMutexNoExceptions(singleInstanceMutex, 15 * 1000) == false)
58           Обновляет seconds операцией += с 15
59           Вызывает logger.LogInformation("Still waiting for Mutex. {TimeSeconds} seconds has passed...", seconds)
63       Иначе
64         Выбрасывает исключение — throw new Exception($"A conflicting instance of AutomationTool is already running. Current location: {entryAssemblyLocation}. A process manager may be used to determine the conflicting process and what tool may have launched it");
68     Объявляет — ExitCode exitCode = Task.Run(() => main()).Result;
70     Если IsSoleInstance
72       Вызывает singleInstanceMutex.ReleaseMutex()
75     Вызывает result.SetResult(exitCode)
78   Обработчик исключения — catch (Exception ex)
80     Вызывает result.TrySetException(ex)
```

<a id="sym-9177"></a>

## WaitMutexNoExceptions

Source/Programs/Shared/EpicGames.Build/Automation/ProcessSingleton.cs, строка 84 · method

```
WaitMutexNoExceptions(Mutex mutex, int timeoutMs = 15 * 1000)
```

AST · строки 84–94

```
86 Защищённый блок — try
88   Возвращает mutex.WaitOne(timeoutMs)
90   Обработчик исключения — catch (AbandonedMutexException)
92     Возвращает true
```

<a id="sym-9178"></a>

## DotnetProjectInfo

Source/Programs/Shared/EpicGames.Build/DotnetProjectInfo.cs, строка 55 · method

```
DotnetProjectInfo()
```

Границы Ctags · строки 55–57

```
56 Пустое тело функции.
```

<a id="sym-9179"></a>

## Read

Source/Programs/Shared/EpicGames.Build/DotnetProjectInfo.cs, строка 84 · method

```
Read(FileReference file, IReadOnlyDictionary<string, string> globalProperties)
```

AST · строки 84–92

```
89 Вызывает MsBuildSupport.RegisterMsBuildPath(MsBuildRegistration.Instance)
91 Возвращает ReadImpl(file, globalProperties)
```

<a id="sym-9180"></a>

## TryRead

Source/Programs/Shared/EpicGames.Build/DotnetProjectInfo.cs, строка 101 · method

```
TryRead( FileReference file, IReadOnlyDictionary<string, string> globalProperties, [NotNullWhen(true)] out DotnetProjectInfo? outProjectInfo)
```

AST · строки 101–116

```
106 Защищённый блок — try
108   Записывает в outProjectInfo значение Read(file, globalProperties)
109   Возвращает true
111   Обработчик исключения — catch
113     Записывает в outProjectInfo значение null
114     Возвращает false
```

<a id="sym-9181"></a>

## ReadImpl

Source/Programs/Shared/EpicGames.Build/DotnetProjectInfo.cs, строка 119 · method

```
ReadImpl(FileReference file, IReadOnlyDictionary<string, string> globalProperties)
```

AST · строки 119–236

```
121 Объявляет — using ProjectCollection projectCollection = new();
124 Объявляет — const string includeGauntletPluginsKey = "EpicGamesIncludeGauntletPlugins";
125 Объявляет — Dictionary<string, string> globalPropertiesWithDefaults = new(globalProperties);
126 Если !globalProperties.ContainsKey(includeGauntletPluginsKey)
128   Записывает в globalPropertiesWithDefaults[includeGauntletPluginsKey] значение "false"
131 Объявляет — ProjectOptions projectOptions = new() { GlobalProperties = globalPropertiesWithDefaults, LoadSettings = ProjectLoadSettings.DoNotEvaluateElementsWithFalseCondition, ProjectCollection = projectCollection, };
137 Объявляет — Project project = Project.FromFile(file.FullName, projectOptions);
139 Объявляет — HashSet<string> targetFrameworks = [.. (project.GetProperty("TargetFrameworks")?.EvaluatedValue ?? String.Empty) .Split(';', StringSplitOptions.TrimEntries | StringSplitOptions.RemoveEmptyEntries)];
141 Если targetFrameworks.Count > 0
143   Объявляет — Dictionary<string, string> innerProps = project.GlobalProperties.ToDictionary(kvp => kvp.Key, kvp => kvp.Value);
144   Ветка препроцессора — #if NET10_0_OR_GREATER
145     Если !innerProps.ContainsKey("TargetFramework") && targetFrameworks.Contains("net10.0")
147       Записывает в innerProps["TargetFramework"] значение "net10.0"
150   Ветка препроцессора — #if NET9_0_OR_GREATER
151     Если !innerProps.ContainsKey("TargetFramework") && targetFrameworks.Contains("net9.0")
153       Записывает в innerProps["TargetFramework"] значение "net9.0"
156   Ветка препроцессора — #if NET8_0_OR_GREATER
157     Если !innerProps.ContainsKey("TargetFramework") && targetFrameworks.Contains("net8.0")
159       Записывает в innerProps["TargetFramework"] значение "net8.0"
162   Если !innerProps.ContainsKey("TargetFramework")
164     Записывает в innerProps["TargetFramework"] значение targetFrameworks.Order().Last()
166   Записывает в project значение new Project(project.FullPath, innerProps, project.ToolsVersion, project.ProjectCollection)
169 Объявляет — Dictionary<string, string> properties = project.Properties.ToDictionary(p => p.Name, p => p.EvaluatedValue);
171 Объявляет — DirectoryReference projectDirectory = file.Directory;
172 Вложенное определение — FileReference GetFullPath(string path) =>
175 Вложенное определение — bool IsPrivate(ProjectItem item) => !item.HasMetadata("Private") || Boolean.Parse(item.GetMetadataValue("Private"));
180 Объявляет — IEnumerable<string> unparseableReferences = project.GetItems("Reference") .Where(r => !r.HasMetadata("EmbedInteropTypes") || !Boolean.Parse(r.GetMetadataValue("EmbedInteropTypes"))) .Where(r => r.HasMetadata("HintPath")) .GroupBy(r => r.EvaluatedInclude) .Where(grp => grp.DistinctBy(r => (hintPath: r.GetMetadataValue("HintPath"), isPrivate: IsPrivate(r))).Count() > 1) .Select(grp => grp.Key);
186 Объявляет — string unparseableReferencesString = string.Join(", ", unparseableReferences);
187 Если unparseableReferencesString.Length != 0
189   Выбрасывает исключение — throw new Exception($"Project '{file}' has multiple <Reference>s for the same Include but with different HintPath / Private values ({unparseableReferencesString}) - please fix.");
192 Объявляет — IEnumerable<ProjectItem> validReferences = project.GetItems("Reference") .Where(r => !r.HasMetadata("EmbedInteropTypes") || !Boolean.Parse(r.GetMetadataValue("EmbedInteropTypes"))) .Where(r => r.HasMetadata("HintPath")) .Reverse() .DistinctBy(r => r.EvaluatedInclude);
197 Объявляет — Dictionary<FileReference, bool> references = validReferences .ToDictionary(r => GetFullPath(r.GetMetadataValue("HintPath")), IsPrivate);
203 Объявляет — IEnumerable<ProjectItem> dedupedProjectReferences = project.GetItems("ProjectReference") .Reverse() .DistinctBy(pr => pr.EvaluatedInclude);
206 Объявляет — Dictionary<FileReference, bool> projectReferences = dedupedProjectReferences .ToDictionary(pr => GetFullPath(pr.EvaluatedInclude), IsPrivate);
209 Объявляет — List<FileReference> compileReferences = [.. project.GetItems("Compile").Select(c => GetFullPath(c.EvaluatedInclude)).Distinct()];
211 Вложенное определение — bool ShouldCopy(ProjectItem item)
220 Объявляет — IEnumerable<(ProjectItem item, bool shouldCopy)> contentAndNoneRefs = project.GetItems("Content") .Concat(project.GetItems("None")) .GroupBy(cr => cr.EvaluatedInclude) .Select(grp => (item: grp.Last(), shouldCopy: grp.Any(ShouldCopy)));
224 Объявляет — Dictionary<FileReference, bool> contentReferences = contentAndNoneRefs .ToDictionary(tup => GetFullPath(tup.item.EvaluatedInclude), tup => tup.shouldCopy);
227 Возвращает new() { Properties = properties, References = references, ProjectReferences = projectReferences, CompileReferences = compileReferences, ContentReferences = contentReferences, ProjectPath = file, }
```

<a id="sym-9182"></a>

## IsDotnetCoreOrDotnet5Plus

Source/Programs/Shared/EpicGames.Build/DotnetProjectInfo.cs, строка 253 · method

```
IsDotnetCoreOrDotnet5Plus(this IDotnetProjectInfo self)
```

AST · строки 253–283

```
255 Вложенное определение — static bool IsDotnetCoreOrDotnet5Plus(string targetFramework)
272 Если self.Properties.TryGetValue("TargetFramework", out string? targetFramework)
274   Возвращает IsDotnetCoreOrDotnet5Plus(targetFramework)
277 Если self.Properties.TryGetValue("TargetFrameworks", out string? targetFrameworks)
279   Возвращает targetFramework?.Split(';', StringSplitOptions.RemoveEmptyEntries).Any(x => IsDotnetCoreOrDotnet5Plus(x.Trim())) ?? false
282 Возвращает false
```

<a id="sym-9183"></a>

## TryGetAssemblyName

Source/Programs/Shared/EpicGames.Build/DotnetProjectInfo.cs, строка 289 · method

```
TryGetAssemblyName(this IDotnetProjectInfo self, [NotNullWhen(true)] out string? assemblyName)
```

AST · строки 289–301

```
291 Если self.Properties.TryGetValue("AssemblyName", out assemblyName)
293   Возвращает true
295 Иначе
295   Если self.IsDotnetCoreOrDotnet5Plus()
297     Записывает в assemblyName значение self.ProjectPath.GetFileNameWithoutExtension()
298     Возвращает true
300 Возвращает false
```

<a id="sym-9184"></a>

## FindCompiledBuildProducts

Source/Programs/Shared/EpicGames.Build/DotnetProjectInfo.cs, строка 309 · method

```
FindCompiledBuildProducts(this IDotnetProjectInfo self, DirectoryReference outputDir, HashSet<FileReference> buildProducts)
```

AST · строки 309–342

```
311 Вложенное определение — static void AddOptionalBuildProduct(FileReference buildProduct, HashSet<FileReference> buildProducts)
319 Объявляет — string? outputType, assemblyName;
320 Если self.Properties.TryGetValue("OutputType", out outputType) && self.TryGetAssemblyName(out assemblyName)
322   Выбор ветви — switch (outputType)
323     Операция — { case "Exe": case "WinExe": string executableExtension = RuntimeInformation.IsOSPlatform(OSPlatform.Windows) ? ".exe" : ""; buildProducts.Add(FileReference.Combine(outputDir, assemblyName + executableExtension)); // dotnet outputs a apphost executable and a dll with the actual assembly AddOptionalBuildProduct(FileReference.Combine(outputDir, assemblyName + ".dll"), buildProducts); AddOptionalBuildProduct(FileReference.Combine(outputDir, assemblyName + ".pdb"), buildProducts); AddOptionalBuildProduct(FileReference.Combine(outputDir, assemblyName + ".exe.config"), buildProducts); AddOptionalBuildProduct(FileReference.Combine(outputDir, assemblyName + ".exe.mdb"), buildProducts); break; case "Library": buildProducts.Add(FileReference.Combine(outputDir, assemblyName + ".dll")); AddOptionalBuildProduct(FileReference.Combine(outputDir, assemblyName + ".pdb"), buildProducts); AddOptionalBuildProduct(FileReference.Combine(outputDir, assemblyName + ".dll.config"), buildProducts); AddOptionalBuildProduct(FileReference.Combine(outputDir, assemblyName + ".dll.mdb"), buildProducts); break; }
```

<a id="sym-9185"></a>

## TryGetOutputDir

Source/Programs/Shared/EpicGames.Build/DotnetProjectInfo.cs, строка 350 · method

```
TryGetOutputDir(this IDotnetProjectInfo self, [NotNullWhen(true)] out DirectoryReference? outputDir)
```

AST · строки 350–369

```
352 Объявляет — string? outputPath;
353 Если self.Properties.TryGetValue("OutputPath", out outputPath)
355   Записывает в outputDir значение DirectoryReference.Combine(self.ProjectPath.Directory, outputPath)
356   Возвращает true
358 Иначе
358   Если self.IsDotnetCoreOrDotnet5Plus()
360     Объявляет — string configuration = self.Properties.ContainsKey("Configuration") ? self.Properties["Configuration"] : "Development";
361     Записывает в outputDir значение DirectoryReference.Combine(self.ProjectPath.Directory, "bin", configuration, self.Properties["TargetFramework"])
362     Возвращает true
365   Иначе
366     Записывает в outputDir значение null
367     Возвращает false
```

<a id="sym-9186"></a>

## TryGetOutputFile

Source/Programs/Shared/EpicGames.Build/DotnetProjectInfo.cs, строка 377 · method

```
TryGetOutputFile(this IDotnetProjectInfo self, [NotNullWhen(true)] out FileReference? file)
```

AST · строки 377–395

```
379 Объявляет — DirectoryReference? outputDir;
380 Если !self.TryGetOutputDir(out outputDir)
382   Записывает в file значение null
383   Возвращает false
386 Объявляет — string? assemblyName;
387 Если !self.TryGetAssemblyName(out assemblyName)
389   Записывает в file значение null
390   Возвращает false
393 Записывает в file значение FileReference.Combine(outputDir, assemblyName + ".dll")
394 Возвращает true
```

<a id="sym-9187"></a>

## GetOutputDir

Source/Programs/Shared/EpicGames.Build/DotnetProjectInfo.cs, строка 403 · method

```
GetOutputDir(this IDotnetProjectInfo self, DirectoryReference baseDirectory)
```

AST · строки 403–421

```
405 Объявляет — string? outputPath;
406 Если self.Properties.TryGetValue("OutputPath", out outputPath)
408   Возвращает DirectoryReference.Combine(baseDirectory, outputPath)
410 Иначе
410   Если self.IsDotnetCoreOrDotnet5Plus()
412     Объявляет — string configuration = self.Properties.TryGetValue("Configuration", out string? value) ? value : "Development";
413     Возвращает !self.Properties.TryGetValue("AppendTargetFrameworkToOutputPath", out string? appendFrameworkStr) || appendFrameworkStr.Equals("true", StringComparison.OrdinalIgnoreCase) ? DirectoryReference.Combine(baseDirectory, "bin", configuration, self.Properties["TargetFramework"]) : DirectoryReference.Combine(baseDirectory, "bin", configuration)
418   Иначе
419     Возвращает baseDirectory
```

<a id="sym-9188"></a>

## AddReferencedAssemblyAndSupportFiles

Source/Programs/Shared/EpicGames.Build/DotnetProjectInfo.cs, строка 429 · method

```
AddReferencedAssemblyAndSupportFiles(this IDotnetProjectInfo self, FileReference outputFile, HashSet<FileReference> outputFiles)
```

AST · строки 429–444

```
431 Вызывает outputFiles.Add(outputFile)
433 Объявляет — FileReference symbolFile = outputFile.ChangeExtension(".pdb");
434 Если FileReference.Exists(symbolFile)
436   Вызывает outputFiles.Add(symbolFile)
439 Объявляет — FileReference documentationFile = outputFile.ChangeExtension(".xml");
440 Если FileReference.Exists(documentationFile)
442   Вызывает outputFiles.Add(documentationFile)
```

<a id="sym-9189"></a>

## FindBuildProducts

Source/Programs/Shared/EpicGames.Build/DotnetProjectInfo.cs, строка 453 · method

```
FindBuildProducts( this IDotnetProjectInfo self, DirectoryReference outputDir, HashSet<FileReference> buildProducts, Dictionary<FileReference, IDotnetProjectInfo> projectFileToInfo)
```

AST · строки 453–484

```
460 Вызывает self.FindCompiledBuildProducts(outputDir, buildProducts)
463 Перебор — foreach (KeyValuePair<FileReference, bool> reference in self.References)
465   Если reference.Value
467     Объявляет — FileReference outputFile = FileReference.Combine(outputDir, reference.Key.GetFileName());
468     Вызывает self.AddReferencedAssemblyAndSupportFiles(outputFile, buildProducts)
473 Перебор — foreach (KeyValuePair<FileReference, bool> projectReference in self.ProjectReferences)
475   Объявляет — IDotnetProjectInfo? otherProjectInfo;
476   Если projectFileToInfo.TryGetValue(projectReference.Key, out otherProjectInfo)
478     Вызывает otherProjectInfo.FindCompiledBuildProducts(outputDir, buildProducts)
483 Вызывает self.FindCopiedContent(outputDir, buildProducts, projectFileToInfo)
```

<a id="sym-9190"></a>

## FindCopiedContent

Source/Programs/Shared/EpicGames.Build/DotnetProjectInfo.cs, строка 493 · method

```
FindCopiedContent( this IDotnetProjectInfo self, DirectoryReference outputDir, HashSet<FileReference> outputFiles, Dictionary<FileReference, IDotnetProjectInfo> projectFileToInfo)
```

AST · строки 493–518

```
500 Перебор — foreach (KeyValuePair<FileReference, bool> projectReference in self.ProjectReferences)
502   Объявляет — IDotnetProjectInfo? otherProjectInfo;
503   Если projectFileToInfo.TryGetValue(projectReference.Key, out otherProjectInfo)
505     Вызывает otherProjectInfo.FindCopiedContent(outputDir, outputFiles, projectFileToInfo)
510 Перебор — foreach (KeyValuePair<FileReference, bool> contentReference in self.ContentReferences)
512   Объявляет — FileReference contentFile = contentReference.Key;
513   Если contentReference.Value
515     Вызывает outputFiles.Add(FileReference.Combine(outputDir, contentFile.GetFileName()))
```

<a id="sym-9191"></a>

## BuildException

Source/Programs/Shared/EpicGames.Build/Exceptions/BuildException.cs, строка 22 · method

```
BuildException(string Message)
```

Границы Ctags · строки 22–25

```
24 Пустое тело функции.
```

<a id="sym-9192"></a>

## base

Source/Programs/Shared/EpicGames.Build/Exceptions/BuildException.cs, строка 33 · method

```
base(Message, InnerException)
```

Границы Ctags · строки 33–35

```
34 Пустое тело функции.
```

<a id="sym-9193"></a>

## BuildException

Source/Programs/Shared/EpicGames.Build/Exceptions/BuildException.cs, строка 42 · method

```
BuildException(string Format, params object?[] Arguments)
```

Границы Ctags · строки 42–45

```
44 Пустое тело функции.
```

<a id="sym-9194"></a>

## BuildException

Source/Programs/Shared/EpicGames.Build/Exceptions/BuildException.cs, строка 53 · method

```
BuildException(Exception InnerException, string Format, params object?[] Arguments)
```

Границы Ctags · строки 53–56

```
55 Пустое тело функции.
```

<a id="sym-9195"></a>

## LogException

Source/Programs/Shared/EpicGames.Build/Exceptions/BuildException.cs, строка 62 · method

```
LogException(ILogger Logger)
```

AST · строки 62–66

```
64 Вызывает Logger.LogError(this, "{Ex}", ExceptionUtils.FormatException(this))
65 Вызывает Logger.LogDebug(this, "{Ex}", ExceptionUtils.FormatExceptionDetails(this))
```

<a id="sym-9196"></a>

## ToString

Source/Programs/Shared/EpicGames.Build/Exceptions/BuildException.cs, строка 72 · method

```
ToString()
```

AST · строки 72–75

```
74 Возвращает Message
```

<a id="sym-9197"></a>

## LogException

Source/Programs/Shared/EpicGames.Build/Exceptions/BuildExceptionExtensions.cs, строка 20 · method

```
LogException(this Exception ex, ILogger logger)
```

AST · строки 20–46

```
22 Если ex is UnrealBuildTool.BuildException buildException
24   Вызывает buildException.LogException(logger)
26 Иначе
26   Если ex is JsonException jsonException
28     Объявляет — FileReference source = new(jsonException.Path ?? jsonException.Source ?? "unknown");
29     Объявляет — LogValue fileValue = LogValue.SourceFile(source, source.GetFileName());
30     Объявляет — long line = jsonException.LineNumber ?? 0;
31     Вызывает logger.LogError(KnownLogEvents.Compiler, "{File}({Line}): error: {Message}", fileValue, line, ExceptionUtils.FormatExceptionDetails(ex))
33   Иначе
33     Если ex is AggregateException aggregateException
35       Вызывает logger.LogInformation(ex, "Unhandled {Count} aggregate exceptions", aggregateException.InnerExceptions.Count)
37       Перебор — foreach (Exception innerException in aggregateException.InnerExceptions)
39         Вызывает innerException.LogException(logger)
43     Иначе
44       Вызывает logger.LogError(ex, "Unhandled exception: {Ex}", ExceptionUtils.FormatExceptionDetails(ex))
```

<a id="sym-9198"></a>

## GetCompilationResult

Source/Programs/Shared/EpicGames.Build/Exceptions/BuildExceptionExtensions.cs, строка 53 · method

```
GetCompilationResult(this Exception ex)
```

AST · строки 53–75

```
55 Если ex is CompilationResultException compilationResultsException
57   Возвращает compilationResultsException.Result
59 Иначе
59   Если ex is AggregateException aggregateException
61     Перебор — foreach (Exception innerException in aggregateException.InnerExceptions)
63       Объявляет — CompilationResult result = GetCompilationResult(innerException);
64       Если result != CompilationResult.OtherCompilationError
66         Возвращает result
70   Иначе
70     Если ex.InnerException != null
72       Возвращает GetCompilationResult(ex.InnerException)
74 Возвращает CompilationResult.OtherCompilationError
```

<a id="sym-9199"></a>

## UnrealBuildTool.BuildException

Source/Programs/Shared/EpicGames.Build/Exceptions/BuildLogEventException.cs, строка 14 · method

```
UnrealBuildTool.BuildException(InnerException, Event.ToString())
```

Границы Ctags с фрагментами · строки 14–60

```
19 Объявляет — public LogEvent Event
19 Фрагмент с неоднозначным синтаксисом — { get; } = Event;
25 Объявляет — public BuildLogEventException(LogEvent Event) : this(null, Event)
31 Фрагмент с неоднозначным синтаксисом — public BuildLogEventException(string Format, params object[] Arguments) :
32 Вызывает this(LogEvent.Create(LogLevel.Error, Format, Arguments))
37 Фрагмент с неоднозначным синтаксисом — public BuildLogEventException(Exception? InnerException, string Format, params object[] Arguments) :
38 Вызывает this(InnerException, LogEvent.Create(LogLevel.Error, default, InnerException, Format, Arguments))
49 Фрагмент с неоднозначным синтаксисом — public BuildLogEventException(Exception? InnerException, EventId EventId, string Format, params object[] Arguments) :
50 Вызывает this(InnerException, LogEvent.Create(LogLevel.Error, EventId, InnerException, Format, Arguments))
55 Вложенное определение — public override void LogException(ILogger Logger)
```

<a id="sym-9200"></a>

## CompilationResultException

Source/Programs/Shared/EpicGames.Build/Exceptions/CompilationResultException.cs, строка 25 · method

```
CompilationResultException(CompilationResult Result)
```

Границы Ctags · строки 25–30

```
28 Записывает в HasMessage значение false
29 Записывает в this.Result значение Result
```

<a id="sym-9201"></a>

## CompilationResultException

Source/Programs/Shared/EpicGames.Build/Exceptions/CompilationResultException.cs, строка 37 · method

```
CompilationResultException(CompilationResult Result, LogEvent Event)
```

Границы Ctags · строки 37–41

```
40 Записывает в this.Result значение Result
```

<a id="sym-9202"></a>

## CompilationResultException

Source/Programs/Shared/EpicGames.Build/Exceptions/CompilationResultException.cs, строка 49 · method

```
CompilationResultException(CompilationResult Result, Exception? InnerException, LogEvent Event)
```

Границы Ctags · строки 49–53

```
52 Записывает в this.Result значение Result
```

<a id="sym-9203"></a>

## CompilationResultException

Source/Programs/Shared/EpicGames.Build/Exceptions/CompilationResultException.cs, строка 62 · method

```
CompilationResultException(CompilationResult Result, EventId EventId, string Format, params object[] Arguments)
```

Границы Ctags · строки 62–66

```
65 Записывает в this.Result значение Result
```

<a id="sym-9204"></a>

## CompilationResultException

Source/Programs/Shared/EpicGames.Build/Exceptions/CompilationResultException.cs, строка 74 · method

```
CompilationResultException(CompilationResult Result, string Format, params object[] Arguments)
```

Границы Ctags · строки 74–78

```
77 Записывает в this.Result значение Result
```

<a id="sym-9205"></a>

## CompilationResultException

Source/Programs/Shared/EpicGames.Build/Exceptions/CompilationResultException.cs, строка 87 · method

```
CompilationResultException(CompilationResult Result, Exception? InnerException, string Format, params object[] Arguments)
```

Границы Ctags · строки 87–91

```
90 Записывает в this.Result значение Result
```

<a id="sym-9206"></a>

## CompilationResultException

Source/Programs/Shared/EpicGames.Build/Exceptions/CompilationResultException.cs, строка 101 · method

```
CompilationResultException(CompilationResult Result, Exception? InnerException, EventId EventId, string Format, params object[] Arguments)
```

Границы Ctags · строки 101–105

```
104 Записывает в this.Result значение Result
```

<a id="sym-9207"></a>

## LogException

Source/Programs/Shared/EpicGames.Build/Exceptions/CompilationResultException.cs, строка 108 · method

```
LogException(ILogger Logger)
```

AST · строки 108–115

```
110 Если HasMessage
112   Вызывает Logger.Log(Event.Level, Event.Id, Event, this, (s, e) => s.ToString())
114 Вызывает Logger.LogDebug(Event.Id, this, "{Ex}", ExceptionUtils.FormatExceptionDetails(this))
```

<a id="sym-9208"></a>

## SDKCollection

Source/Programs/Shared/EpicGames.Build/Platform/SDKCollection.cs, строка 9 · method

```
SDKCollection(UEBuildPlatformSDK inPlatformSDK)
```

AST · строки 9–134

```
23 Инициализирует — : this(platformSDK)
25 Перебор — foreach (SDKDescriptor desc in other.Sdks)
27   Вызывает SetupSDK(desc.Name, desc.Min, desc.Max, desc.Current, desc.GroupName)
```

<a id="sym-9209"></a>

## SDKDescriptor

Source/Programs/Shared/EpicGames.Build/Platform/SDKDescriptor.cs, строка 29 · method

```
SDKDescriptor(string inName, string? inMin, string? inMax, string? inCurrent, string? inGroupName, SDKCollection? collection)
```

Границы Ctags · строки 29–45

```
31 Записывает в Name значение inName
32 Записывает в Min значение inMin
33 Записывает в Max значение inMax
34 Записывает в Current значение inCurrent
35 Записывает в GroupName значение inGroupName
37 Если collection != null
39   Записывает в MinInt значение collection.PlatformSDK.ConvertVersionToInt(Min, Name)
41   Записывает в MaxInt значение Max == null ? UInt64.MaxValue : collection.PlatformSDK.ConvertVersionToInt(Max, Name)
42   Записывает в CurrentInt значение collection.PlatformSDK.ConvertVersionToInt(Current, Name)
43   Вызывает UpdateValidity(collection)
```

<a id="sym-9210"></a>

## SDKDescriptor

Source/Programs/Shared/EpicGames.Build/Platform/SDKDescriptor.cs, строка 48 · method

```
SDKDescriptor(string inName, string? inMin, string? inMax)
```

Границы Ctags · строки 48–51

```
50 Пустое тело функции.
```

<a id="sym-9211"></a>

## SDKDescriptor

Source/Programs/Shared/EpicGames.Build/Platform/SDKDescriptor.cs, строка 54 · method

```
SDKDescriptor(string inName, string? inCurrent)
```

Границы Ctags · строки 54–57

```
56 Пустое тело функции.
```

<a id="sym-9212"></a>

## UpdateCurrent

Source/Programs/Shared/EpicGames.Build/Platform/SDKDescriptor.cs, строка 59 · method

```
UpdateCurrent(string inCurrent, string? hint, SDKCollection? collection)
```

AST · строки 59–67

```
61 Записывает в Current значение inCurrent
62 Если collection != null
64   Записывает в CurrentInt значение collection.PlatformSDK.ConvertVersionToInt(Current, hint)
65   Вызывает UpdateValidity(collection)
```

<a id="sym-9213"></a>

## UpdateValidity

Source/Programs/Shared/EpicGames.Build/Platform/SDKDescriptor.cs, строка 69 · method

```
UpdateValidity(SDKCollection collection)
```

AST · строки 69–74

```
73 Записывает в Validity значение (Current != null && collection.IsValid(Current, this)) ? SDKStatus.Valid : SDKStatus.Invalid
```

<a id="sym-9214"></a>

## ToString

Source/Programs/Shared/EpicGames.Build/Platform/SDKDescriptor.cs, строка 76 · method

```
ToString(bool bIncludeCurrent = true)
```

AST · строки 76–79

```
78 Возвращает $"MinVersion={Min ?? ""}, MaxVersion={Max ?? ""}" + (bIncludeCurrent ? $", Current={Current ?? ""}" : "")
```

<a id="sym-9215"></a>

## ToString

Source/Programs/Shared/EpicGames.Build/Platform/SDKDescriptor.cs, строка 80 · method

```
ToString(string descriptor, string? currentDescriptor, bool bIncludeName)
```

AST · строки 80–93

```
82 Объявляет — string displayName = bIncludeName ? "_" + Name : "";
86 Если Min != Max
88   Возвращает $"Min{descriptor}{displayName}={Min ?? ""}, Max{descriptor}{displayName}={Max ?? ""}" + (currentDescriptor != null ? $", Current{currentDescriptor}{displayName}={Current ?? ""}" : "")
92 Возвращает $"{descriptor}{displayName}={Min}" + (currentDescriptor != null ? $", Current{currentDescriptor}{displayName}={Current ?? ""}" : "")
```

<a id="sym-9216"></a>

## SoftwareCollection

Source/Programs/Shared/EpicGames.Build/Platform/SoftwareCollection.cs, строка 7 · method

```
SoftwareCollection(UEBuildPlatformSDK platformSDK)
```

Границы Ctags · строки 7–10

```
9 Пустое тело функции.
```

<a id="sym-9217"></a>

## SoftwareCollection

Source/Programs/Shared/EpicGames.Build/Platform/SoftwareCollection.cs, строка 11 · method

```
SoftwareCollection(string? min, string? max, UEBuildPlatformSDK platformSDK)
```

Границы Ctags · строки 11–14

```
13 Пустое тело функции.
```

<a id="sym-9218"></a>

## SoftwareCollection

Source/Programs/Shared/EpicGames.Build/Platform/SoftwareCollection.cs, строка 15 · method

```
SoftwareCollection(string? current, UEBuildPlatformSDK platformSDK)
```

Границы Ctags · строки 15–18

```
17 Пустое тело функции.
```

<a id="sym-9219"></a>

## IsValid

Source/Programs/Shared/EpicGames.Build/Platform/SoftwareCollection.cs, строка 22 · method

```
IsValid(string version, SDKDescriptor info)
```

AST · строки 22–25

```
24 Возвращает PlatformSDK.IsSoftwareVersionValid(version, info)
```

<a id="sym-9220"></a>

## UEBuildPlatformSDK

Source/Programs/Shared/EpicGames.Build/Platform/UEBuildPlatformSDK.cs, строка 19 · method

```
UEBuildPlatformSDK(ILogger inLogger)
```

Границы Ctags с фрагментами · строки 19–2044

```
23 Объявляет — protected readonly ILogger Logger = inLogger;
25 Объявляет — protected readonly HashSet<FileReference> LoadedConfigFiles = [];
27 Операция — #region Global SDK Registration
35 Вложенное определение — public static void RegisterSDKForPlatform(UEBuildPlatformSDK sdk, string platformName, bool bIsSdkAllowedOnHost)
48 Вложенное определение — private void Init(string inPlatformName, bool bInIsSdkAllowedOnHost)
99 Операция — #endregion
101 Операция — #region Main Public Interface/Utilties
108 Вложенное определение — public static UEBuildPlatformSDK? GetSDKForPlatform(string platformName)
116 Вложенное определение — public static T? GetSDKForPlatformOrMakeTemp<T>(string platformName) where T : UEBuildPlatformSDK
141 Объявляет — public static UEBuildPlatformSDK[] AllPlatformSDKObjects => [.. SDKRegistry.Values];
144 Объявляет — public static bool bHasAnySDKOverride = false;
147 Объявляет — public bool bHasSDKOverride = false;
150 Объявляет — public List<FileReference> ProjectsThatOverrodeSDK = [];
153 Объявляет — public string? PlatformName;
156 Объявляет — public bool bIsSdkAllowedOnHost;
159 Объявляет — public IEnumerable<FileItem> ExternalDependencies => LoadedConfigFiles.Select(FileItem.GetItemByFileReference);
161 Вложенное определение — public SDKCollection GetAllSDKInfo()
192 Вложенное определение — public SDKDescriptor? GetSDKInfo(string sdkName)
197 Вложенное определение — public SDKDescriptor? GetSoftwareInfo(string? sdkName = null)
204 Вложенное определение — public SDKCollection GetAllSoftwareInfo(string? deviceType = null, string? current = null)
235 Вложенное определение — public string? GetInstalledVersion(out bool bIsAutoSDK)
241 Вложенное определение — public string? GetInstalledVersion()
246 Вложенное определение — public string? GetInstalledVersion(string sdkName)
271 Вложенное определение — public virtual bool IsVersionValid(string? version, string sdkType) => IsVersionValidInternal(version, sdkType, null);
273 Вложенное определение — public virtual bool IsVersionValid(string? version, SDKDescriptor info) => IsVersionValidInternal(version, null, info);
275 Вложенное определение — public virtual bool IsSoftwareVersionValid(string version, string deviceType) => IsSoftwareVersionValidInternal(version, deviceType, null);
277 Вложенное определение — public virtual bool IsSoftwareVersionValid(string version, SDKDescriptor info) => IsSoftwareVersionValidInternal(version, null, info);
279 Вложенное определение — public void ReactivateAutoSDK()
285 Операция — #endregion
287 Операция — #region Platform Overrides
289 Объявляет — protected virtual string MainVersionKey => "MainVersion";
290 Объявляет — protected virtual string MinVersionKey => "MinVersion";
291 Объявляет — protected virtual string MaxVersionKey => "MaxVersion";
293 Объявляет — protected virtual string BannedSdkVersionsKey => "BannedSdkVersions";
299 Вложенное определение — public virtual string GetMainVersion()
310 Вложенное определение — protected virtual void GetValidVersionRange(out string? minVersion, out string? maxVersion)
317 Вложенное определение — protected virtual SDKCollection GetValidVersions()
329 Вложенное определение — protected virtual void GetValidSoftwareVersionRange(out string? minVersion, out string? maxVersion)
335 Вложенное определение — protected virtual SoftwareCollection GetValidSoftwareVersions()
346 Вложенное определение — protected virtual string? GetInstalledSDKVersion()
355 Вложенное определение — protected virtual SDKCollection GetInstalledSDKVersions()
376 Вложенное определение — public virtual string GetPlatformSpecificVersion(string versionType)
385 Вложенное определение — public virtual string[] GetAllInstalledSDKVersions()
394 Вложенное определение — protected virtual string? FindBestInstalledSDKVersion()
450 Вложенное определение — public virtual bool SwitchToAlternateSDK(string version, bool bSwitchForThisProcessOnly)
460 Объявляет — public virtual bool ManualSDKAutoSwitchRequiresAutoSDK => true;
466 Вложенное определение — protected virtual bool TryGetEnvironmentForManualSDK(string selectedSDKVersion, out Dictionary<string, string>? envVarValues, out List<string>? pathAdds, out List<string>? pathRemoves)
480 Вложенное определение — public virtual string GetAutoSDKDirectoryForMainVersion()
520 Вложенное определение — protected virtual bool IsVersionValidInternal(string? version, string? sdkType, SDKDescriptor? versionInfo)
560 Вложенное определение — protected virtual bool IsSoftwareVersionValidInternal(string? version, string? deviceType, SDKDescriptor? versionInfo)
594 Вложенное определение — public abstract bool TryConvertVersionToInt(string? stringValue, out ulong outValue, string? hint = null);
602 Вложенное определение — public ulong ConvertVersionToInt(string? stringValue, string? hint = null)
626 Вложенное определение — public int SdkVersionsCompare(string? stringValueA, string? stringValueB, string? hint = null)
648 Вложенное определение — public virtual string GetAutoSDKPlatformName()
653 Операция — #endregion
655 Операция — #region Per-project SDK support
657 Объявляет — private static List<FileReference> ProjectsToCheckForSDKOverrides = [];
658 Вложенное определение — public static void InitializePerProjectSDKVersions(IEnumerable<FileReference> projectsToCheckForOverrides)
663 Операция — #endregion
665 Операция — #region Print SDK Info
666 Объявляет — private static bool bHasShownTurnkey = false;
667 Объявляет — private SDKStatus? SDKInfoValidity = null;
668 Объявляет — public static bool bSuppressSDKWarnings = false;
670 Вложенное определение — public virtual SDKStatus PrintSDKInfoAndReturnValidity(LogEventType verbosity = LogEventType.Console, LogFormatOptions options = LogFormatOptions.None,
746 Операция — #endregion
748 Операция — #region Private/Protected general functionality
751 Объявляет — protected Dictionary<string, string> CachedManualSDKVersions = [];
752 Объявляет — private static Dictionary<string, UEBuildPlatformSDK> SDKRegistry = [];
756 Объявляет — private static Dictionary<string, UEBuildPlatformSDK> TempSDKRegistry = [];
758 Вложенное определение — private static SDKDescriptor? GetSDKVersionForHint(SDKCollection collection, string? hint)
781 Объявляет — private Dictionary<string, string> ConfigSDKVersions = new(StringComparer.OrdinalIgnoreCase);
782 Объявляет — private Dictionary<string, string[]> ConfigSDKVersionArrays = new(StringComparer.OrdinalIgnoreCase);
784 Вложенное определение — private void LoadJsonFile(string platform)
863 Вложенное определение — private void ProcessJsonFile(FileReference sdkConfigFile, Dictionary<string, string> versionMap, Dictionary<string, string[]> versionArrayMap)
902 Вложенное определение — private static string GetHostSpecificVersionName(string versionName)
915 Вложенное определение — public string GetRequiredVersionFromConfig(string versionName)
921 Вложенное определение — public string? GetVersionFromConfig(string versionName, bool bIsRequired = false)
937 Вложенное определение — protected VersionNumber GetRequiredVersionNumberFromConfig(string versionName)
943 Вложенное определение — public VersionNumber? GetVersionNumberFromConfig(string versionName, bool bIsRequired = false)
955 Вложенное определение — private static VersionNumberRange? ParseVersionNumberRange(string range)
966 Вложенное определение — public VersionNumberRange? GetRequiredVersionNumberRangeFromConfig(string versionName, bool bIsRequired = false)
972 Вложенное определение — public VersionNumberRange? GetVersionNumberRangeFromConfig(string versionName, bool bIsRequired = false)
992 Вложенное определение — public VersionNumberRange[] GetVersionNumberRangeArrayFromConfig(string versionName)
1011 Вложенное определение — public string[] GetStringArrayFromConfig(string name)
1022 Операция — #endregion
1026 Операция — #region protected AutoSDKs Utility
1031 Объявляет — protected const string CurrentlyInstalledSDKStringManifest = "CurrentlyInstalled.txt";
1036 Объявляет — protected const string LastRunScriptVersionManifest = "CurrentlyInstalled.Version.txt";
1041 Объявляет — private const string ScriptVersionFilename = "Version.txt";
1046 Объявляет — protected const string SDKEnvironmentVarsFile = "OutputEnvVars.txt";
1048 Объявляет — protected const string ManualSDKEnvironmentVarsFile = "ManualSDKEnvVars.txt";
1050 Объявляет — protected const string SDKRootEnvVar = "UE_SDKS_ROOT";
1052 Объявляет — protected const string AutoSetupEnvVar = "AutoSDKSetup";
1053 Объявляет — protected const string ManualSetupEnvVar = "ManualSDKSetup";
1055 Вложенное определение — private static string GetAutoSDKHostPlatform()
1076 Вложенное определение — protected virtual bool PlatformSupportsAutoSDKs()
1081 Объявляет — private static bool bCheckedAutoSDKRootEnvVar = false;
1082 Объявляет — private static bool bAutoSDKSystemEnabled = false;
1083 Вложенное определение — private static bool HasAutoSDKSystemEnabled()
1098 Вложенное определение — protected bool IsAutoSDKSafe()
1108 Вложенное определение — private string GetRequiredScriptVersionString()
1122 Вложенное определение — protected string GetPathToPlatformAutoSDKs()
1140 Вложенное определение — public static bool TryGetHostPlatformAutoSDKDir([NotNullWhen(true)] out DirectoryReference? outPlatformDir)
1161 Вложенное определение — protected string GetPlatformAutoSDKSetupEnvVar()
1165 Вложенное определение — protected string GetPlatformManualSDKSetupEnvVar()
1177 Вложенное определение — protected static bool GetCurrentlyInstalledSDKString(string platformSDKRoot, out string outInstalledSDKVersionString, out string outInstalledSDKLevel)
1219 Вложенное определение — protected static bool GetLastRunScriptVersionString(string platformSDKRoot, out string outLastRunScriptVersion)
1248 Вложенное определение — protected bool SetCurrentlyInstalledAutoSDKString(string installedSDKVersionString, string installedSDKLevelString)
1271 Вложенное определение — protected void SetupManualSDK()
1305 Вложенное определение — public static void ClearManualSDKEnvVarCache()
1314 Вложенное определение — private bool TrySelectBestManualSDK(out string? selectedSDKVersion)
1398 Вложенное определение — protected bool SetLastRunAutoSDKScriptVersion(string lastRunScriptVersion)
1423 Вложенное определение — protected virtual string GetHookExecutableName(SDKHookType hook)
1435 Вложенное определение — protected virtual bool DoesHookRequireAdmin(SDKHookType hook)
1440 Вложенное определение — private void LogAutoSDKHook(object sender, DataReceivedEventArgs args)
1449 Объявляет — private static string[] AutoSDKLevels = [ "NONE", "BUILD", "PACKAGE", "RUN", "FULL", ];
1458 Вложенное определение — private static bool IsSDKLevelAtLeast(string value, string comparedTo)
1469 Вложенное определение — private static string GetAutoSDKLevelForPlatform(string platformSDKRoot)
1516 Вложенное определение — protected virtual bool RunAutoSDKHooks(string platformSDKRoot, string sdkVersionString, string autoSDKLevel, SDKHookType hook, bool bHookCanBeNonExistent = true)
1604 Вложенное определение — protected bool SetupEnvironmentFromAutoSDK(string platformSDKRoot)
1754 Вложенное определение — protected void InvalidateCurrentlyInstalledAutoSDK()
1783 Вложенное определение — public SDKStatus HasRequiredAutoSDKInstalled()
1824 Объявляет — private int SDKCheckStatus = -1;
1827 Объявляет — private bool bLocalProcessSetupAutoSDK = false;
1829 Вложенное определение — protected bool HasSetupAutoSDK()
1834 Вложенное определение — protected bool HasParentProcessSetupAutoSDK([NotNullWhen(true)] out string? outAutoSDKSetupValue)
1846 Вложенное определение — public SDKStatus HasRequiredManualSDK()
1858 Вложенное определение — protected virtual bool HasAnyManualInstall()
1864 Вложенное определение — protected virtual SDKStatus HasRequiredManualSDKInternal()
1874 Вложенное определение — protected virtual bool AllowInvalidManualInstall()
1880 Вложенное определение — protected virtual bool PreferAutoSDK()
1888 Вложенное определение — protected virtual bool IsAutoSDKDestructive()
1898 Вложенное определение — private void SetupAutoSDK()
1958 Вложенное определение — public virtual string? GetInternalSDKPath()
1963 Операция — #endregion
1965 Операция — #region public AutoSDKs Utility
1970 Объявляет — public enum SDKHookType
1971 Операция — { Install, Uninstall }
1977 Объявляет — public static bool bAllowAutoSDKSwitching = true;
1979 Вложенное определение — public SDKStatus SetupEnvironmentFromAutoSDK()
1997 Вложенное определение — public SDKStatus HasRequiredSDKsInstalled()
2012 Вложенное определение — public void ManageAndValidateSDK()
2042 Операция — #endregion
```

<a id="sym-9221"></a>

## EnumerateSubclasses

Source/Programs/Shared/EpicGames.Build/System/AppDomainExtensions.cs, строка 22 · method

```
EnumerateSubclasses(this AppDomain domain, Type baseClass)
```

AST · строки 22–53

```
24 Объявляет — Assembly baseAssembly = baseClass.Assembly;
25 Объявляет — AssemblyName baseAssemblyName = baseAssembly.GetName();
28 Перебор — foreach (Assembly assembly in domain.GetAssemblies().Where(x => !x.IsDynamic))
30   Если !ReferenceEquals(assembly, baseAssembly)
32     Защищённый блок — try
34       Если !assembly .GetReferencedAssemblies() .Any(x => AssemblyName.ReferenceMatchesDefinition(x, baseAssemblyName))
38         Переходит к следующей итерации — continue;
41       Обработчик исключения — catch
43         Переходит к следующей итерации — continue;
47   Объявляет — Type[] types = assembly.SafeGetLoadedTypes();
48   Перебор — foreach (Type t in types.Where(t => t.IsClass && !t.IsAbstract && t.IsSubclassOf(baseClass)))
50     Передаёт управление итератору — yield return t;
```

<a id="sym-9222"></a>

## SafeGetLoadedTypes

Source/Programs/Shared/EpicGames.Build/System/AssemblyExtensions.cs, строка 19 · method

```
SafeGetLoadedTypes(this Assembly assembly)
```

AST · строки 19–29

```
21 Защищённый блок — try
23   Возвращает assembly.GetTypes()
25   Обработчик исключения — catch (ReflectionTypeLoadException e)
27     Возвращает [.. e.Types.OfType<Type>()]
```

<a id="sym-9223"></a>

## Add

Source/Programs/Shared/EpicGames.Build/System/BloomFilter.cs, строка 21 · method

```
Add(ReadOnlySpan<char> s)
```

AST · строки 21–28

```
23 Объявляет — uint hash = (uint)IoHash.Compute(s).GetHashCode();
24 Объявляет — int bitIndex = (int)(hash % (ByteCount * 8));
25 Объявляет — int byteIndex = bitIndex / 8;
26 Объявляет — int bitInByte = bitIndex - byteIndex * 8;
27 Обновляет _bits[byteIndex] операцией |= с (byte)(1 << bitInByte)
```

<a id="sym-9224"></a>

## AddRange

Source/Programs/Shared/EpicGames.Build/System/BloomFilter.cs, строка 34 · method

```
AddRange(IEnumerable<string> strings)
```

AST · строки 34–40

```
36 Перебор — foreach (string s in strings)
38   Вызывает Add(s)
```

<a id="sym-9225"></a>

## MightContain

Source/Programs/Shared/EpicGames.Build/System/BloomFilter.cs, строка 46 · method

```
MightContain(ReadOnlySpan<char> s)
```

AST · строки 46–53

```
48 Объявляет — uint hash = (uint)IoHash.Compute(s).GetHashCode();
49 Объявляет — int bitIndex = (int)(hash % (ByteCount * 8));
50 Объявляет — int byteIndex = bitIndex / 8;
51 Объявляет — int bitInByte = bitIndex - byteIndex * 8;
52 Возвращает (_bits[byteIndex] & (1 << bitInByte)) != 0
```

<a id="sym-9226"></a>

## MightContainSubString

Source/Programs/Shared/EpicGames.Build/System/BloomFilter.cs, строка 61 · method

```
MightContainSubString(ReadOnlySpan<char> span, char separator)
```

AST · строки 61–73

```
63 Объявляет — int separatorIndex;
64 Цикл с условием — while ((separatorIndex = span.IndexOf(separator)) != -1)
66   Если MightContain(span.Slice(0, separatorIndex))
68     Возвращает true
70   Записывает в span значение span.Slice(separatorIndex + 1)
72 Возвращает MightContain(span)
```

<a id="sym-9227"></a>

## Hook

Source/Programs/Shared/EpicGames.Build/System/CompileScriptModules.cs, строка 64 · method

```
Hook(ILogger InLogger, Rules.RulesFileType InRulesFileType)
```

Границы Ctags · строки 64–78

```
66 Записывает в Logger значение InLogger
67 Выбор ветви — switch (InRulesFileType)
68   Операция — { case Rules.RulesFileType.AutomationModule: BuildRecordDirectory = "ScriptModules"; break; case Rules.RulesFileType.UbtPlugin: BuildRecordDirectory = "ScriptModules.UBT"; break; default: throw new ArgumentException("Unexpected rules file type"); }
```

<a id="sym-9228"></a>

## GetLastWriteTime

Source/Programs/Shared/EpicGames.Build/System/CompileScriptModules.cs, строка 80 · method

```
GetLastWriteTime(DirectoryReference BasePath, string RelativeFilePath)
```

AST · строки 80–83

```
82 Возвращает GetLastWriteTime(BasePath.FullName, RelativeFilePath)
```

<a id="sym-9229"></a>

## GetLastWriteTime

Source/Programs/Shared/EpicGames.Build/System/CompileScriptModules.cs, строка 85 · method

```
GetLastWriteTime(string BasePath, string RelativeFilePath)
```

AST · строки 85–89

```
87 Объявляет — string NormalizedPath = Path.GetFullPath(RelativeFilePath, BasePath);
88 Возвращает WriteTimes.GetOrAdd(NormalizedPath, File.GetLastWriteTime)
```

<a id="sym-9230"></a>

## GetBuildRecordDirectory

Source/Programs/Shared/EpicGames.Build/System/CompileScriptModules.cs, строка 91 · method

```
GetBuildRecordDirectory(DirectoryReference BasePath)
```

AST · строки 91–94

```
93 Возвращает DirectoryReference.Combine(BasePath, "Intermediate", BuildRecordDirectory)
```

<a id="sym-9231"></a>

## ValidateRecursively

Source/Programs/Shared/EpicGames.Build/System/CompileScriptModules.cs, строка 96 · method

```
ValidateRecursively(Dictionary<FileReference, CsProjBuildRecordEntry> BuildRecords, FileReference ProjectPath)
```

AST · строки 96–99

```
98 Вызывает ValidateBuildRecordRecursively(BuildRecords, ProjectPath, this, Logger)
```

<a id="sym-9232"></a>

## SetValidBuildRecords

Source/Programs/Shared/EpicGames.Build/System/CompileScriptModules.cs, строка 101 · method

```
SetValidBuildRecords(IReadOnlyDictionary<FileReference, CsProjBuildRecordEntry> Records)
```

AST · строки 101–104

```
103 Записывает в ValidBuildRecords значение new(Records.Where(x => x.Value.Status == CsProjBuildRecordStatus.Valid))
```

<a id="sym-9233"></a>

## GetTargetPaths

Source/Programs/Shared/EpicGames.Build/System/CompileScriptModules.cs, строка 120 · method

```
GetTargetPaths(IReadOnlyDictionary<FileReference, CsProjBuildRecordEntry> BuildRecords)
```

AST · строки 120–123

```
122 Возвращает [.. BuildRecords.Select(GetTargetPath)]
```

<a id="sym-9234"></a>

## GetTargetPath

Source/Programs/Shared/EpicGames.Build/System/CompileScriptModules.cs, строка 130 · method

```
GetTargetPath(KeyValuePair<FileReference, CsProjBuildRecordEntry> BuildRecord)
```

AST · строки 130–133

```
132 Возвращает FileReference.Combine(BuildRecord.Key.Directory, BuildRecord.Value.BuildRecord.TargetPath!)
```

<a id="sym-9235"></a>

## InitializeScriptModules

Source/Programs/Shared/EpicGames.Build/System/CompileScriptModules.cs, строка 148 · method

```
InitializeScriptModules(Rules.RulesFileType RulesFileType, string? ScriptsForProjectFileName, List<string>? AdditionalScriptsFolders, List<string>? AutomationProjectIncludeFilter, bool bForceCompile, bool bNoCompile, bool bUseBuildRecords, out bool bBuildSuccess, ILogger Logger)
```

AST · строки 148–249

```
152 Объявляет — Stopwatch Timer = Stopwatch.StartNew();
153 Объявляет — List<DirectoryReference> GameDirectories = GetGameDirectories(ScriptsForProjectFileName, Logger);
154 Объявляет — List<DirectoryReference> AdditionalDirectories = GetAdditionalDirectories(AdditionalScriptsFolders);
155 Объявляет — List<DirectoryReference> GameBuildDirectories = GetAdditionalBuildDirectories(GameDirectories);
158 Объявляет — List<DirectoryReference> BaseDirectories = [ Unreal.EngineDirectory, .. GameDirectories, .. AdditionalDirectories, ];
164 Записывает в BaseDirectories значение [.. BaseDirectories.Distinct()]
165 Вызывает Logger.LogDebug("Find {Count} directories time: {TimeSeconds:0.00} s", BaseDirectories.Count, Timer.Elapsed.TotalSeconds)
167 Вызывает Timer.Restart()
168 Объявляет — HashSet<FileReference> FoundProjects = [.. Rules.FindAllRulesSourceFiles(RulesFileType, // Project scripts require source engine builds GameFolders: Unreal.IsEngineInstalled() ? GameDirectories : [], ForeignPlugins: null, AdditionalSearchPaths: [.. AdditionalDirectories, .. GameBuildDirectories])];
173 Если AutomationProjectIncludeFilter != null && AutomationProjectIncludeFilter.Count > 0
175   Записывает в FoundProjects значение [.. FoundProjects.Where(x => (AutomationProjectIncludeFilter.Contains(x.GetFileNameWithoutAnyExtensions(), StringComparer.OrdinalIgnoreCase)))]
177 Вызывает Logger.LogDebug("Find {Count} projects time: {TimeSeconds:0.00} s", FoundProjects.Count, Timer.Elapsed.TotalSeconds)
179 Объявляет — BuildFlags BuildFlags = BuildFlags.None;
180 Если bForceCompile
182   Обновляет BuildFlags операцией |= с BuildFlags.ForceCompile
184 Если bNoCompile
186   Обновляет BuildFlags операцией |= с BuildFlags.NoCompile
188 Если bUseBuildRecords
190   Обновляет BuildFlags операцией |= с BuildFlags.UseBuildRecords
193 Объявляет — Dictionary<FileReference, CsProjBuildRecordEntry> BuildResults;
194 Если Unreal.IsEngineInstalled()
197   Если BuildFlags.HasFlag(BuildFlags.ForceCompile)
199     Вызывает Logger.LogWarning("ForceCompile not supported if Unreal.IsEngineInstalled() == true")
201   Если !BuildFlags.HasFlag(BuildFlags.UseBuildRecords)
203     Вызывает Logger.LogWarning("Disabling UseBuildRecords not supported if Unreal.IsEngineInstalled() == true")
205   Объявляет — BuildFlags EngineBuildFlags = BuildFlags | BuildFlags.UseBuildRecords | BuildFlags.NoCompile | BuildFlags.ErrorOnMissingTarget;
207   Объявляет — bool bEngineBuildSuccess = false;
208   Объявляет — Dictionary<FileReference, CsProjBuildRecordEntry> EngineBuildResults = Build( RulesFileType, [.. FoundProjects.Where(x => x.IsUnderDirectory(Unreal.EngineDirectory))], [.. BaseDirectories.Where(x => x.IsUnderDirectory(Unreal.EngineDirectory))], null, EngineBuildFlags, out bEngineBuildSuccess, Logger);
217   Объявляет — bool bProjectBuildSuccess = false;
218   Объявляет — BuildFlags ProjectBuildFlags = BuildFlags | BuildFlags.UseBuildRecords;
220   Если ProjectBuildFlags.HasFlag(BuildFlags.ForceCompile)
222     Обновляет ProjectBuildFlags операцией &= с ~BuildFlags.ForceCompile
224   Объявляет — Dictionary<FileReference, CsProjBuildRecordEntry> ProjectBuildResults = Build( RulesFileType, [.. FoundProjects.Where(x => !x.IsUnderDirectory(Unreal.EngineDirectory))], BaseDirectories, null, ProjectBuildFlags, out bProjectBuildSuccess, Logger);
233   Записывает в bBuildSuccess значение bEngineBuildSuccess && bProjectBuildSuccess
234   Записывает в BuildResults значение new(EngineBuildResults)
235   Перебор — foreach (KeyValuePair<FileReference, CsProjBuildRecordEntry> Item in ProjectBuildResults)
237     Если !BuildResults.ContainsKey(Item.Key)
239       Вызывает BuildResults.Add(Item.Key, Item.Value)
244 Иначе
245   Записывает в BuildResults значение Build(RulesFileType, FoundProjects, BaseDirectories, null, BuildFlags, out bBuildSuccess, Logger)
248 Возвращает GetTargetPaths(BuildResults)
```

<a id="sym-9236"></a>

## AreScriptModulesUpToDate

Source/Programs/Shared/EpicGames.Build/System/CompileScriptModules.cs, строка 259 · method

```
AreScriptModulesUpToDate(Rules.RulesFileType RulesFileType, HashSet<FileReference> FoundProjects, List<DirectoryReference> BaseDirectories, ILogger Logger)
```

AST · строки 259–273

```
261 Объявляет — CsProjBuildHook Hook = new Hook(Logger, RulesFileType);
264 Объявляет — Dictionary<FileReference, CsProjBuildRecordEntry> BuildRecords = LoadExistingBuildRecords(Hook, BaseDirectories, Logger);
265 Перебор — foreach (FileReference Project in FoundProjects)
267   Вызывает ValidateBuildRecordRecursively(BuildRecords, Project, Hook, Logger)
271 Объявляет — Dictionary<FileReference, CsProjBuildRecordEntry> ValidBuildRecords = new(BuildRecords.Where(x => x.Value.Status == CsProjBuildRecordStatus.Valid));
272 Возвращает FoundProjects.All(x => ValidBuildRecords.ContainsKey(x))
```

<a id="sym-9237"></a>

## Build

Source/Programs/Shared/EpicGames.Build/System/CompileScriptModules.cs, строка 286 · method

```
Build(Rules.RulesFileType RulesFileType, HashSet<FileReference> FoundProjects, IEnumerable<DirectoryReference> BaseDirectories, IReadOnlyDictionary<string, IEnumerable<string>>? CustomGlobalProperties, BuildFlags BuildFlags, out bool bBuildSuccess, ILogger Logger)
```

AST · строки 286–393

```
290 Объявляет — CsProjBuildHook Hook = new Hook(Logger, RulesFileType);
293 Объявляет — Dictionary<FileReference, CsProjBuildRecordEntry> BuildRecords = LoadExistingBuildRecords(Hook, BaseDirectories, Logger);
296 Если BuildFlags.HasFlag(BuildFlags.UseBuildRecords)
298   Если Unreal.IsEngineInstalled()
301     Перебор — foreach (FileReference Project in FoundProjects)
303       Вызывает ValidateBuildRecordRecursively(BuildRecords, Project, Hook, Logger)
307   Иначе
309     Перебор — foreach (FileReference Project in BuildRecords.Keys)
311       Вызывает ValidateBuildRecordRecursively(BuildRecords, Project, Hook, Logger)
316 Иначе
318   Перебор — foreach (CsProjBuildRecordEntry Record in BuildRecords.Values)
320     Записывает в Record.Status значение CsProjBuildRecordStatus.Invalid
322   Обновляет BuildFlags операцией |= с BuildFlags.ForceCompile
326 Если BuildFlags.HasFlag(BuildFlags.NoCompile)
328   Объявляет — string FilterExtension = String.Empty;
329   Выбор ветви — switch (RulesFileType)
330     Операция — { case Rules.RulesFileType.AutomationModule: FilterExtension = ".Automation.json"; break; case Rules.RulesFileType.UbtPlugin: FilterExtension = ".ubtplugin.json"; break; default: throw new Exception("Unsupported rules file type"); }
340   Объявляет — Dictionary<FileReference, CsProjBuildRecordEntry> OutRecords = new(BuildRecords.Count);
341   Перебор — foreach (KeyValuePair<FileReference, CsProjBuildRecordEntry> Record in BuildRecords.Where(x => x.Value.BuildRecordFile.HasExtension(FilterExtension)))
343     Объявляет — FileReference TargetPath = FileReference.Combine(Record.Key.Directory, Record.Value.BuildRecord.TargetPath!);
345     Если FileReference.Exists(TargetPath)
347       Вызывает OutRecords.Add(Record.Key, Record.Value)
350     Иначе
351       Если !BuildFlags.HasFlag(BuildFlags.ErrorOnMissingTarget)
354         Вызывает Logger.LogWarning("Script module \"{TargetPath}\" not found for record \"{BuildRecordPath}\"", TargetPath, Record.Value.BuildRecordFile)
357       Иначе
359         Выбрасывает исключение — throw new Exception($"Script module \"{TargetPath}\" not found for record \"{Record.Value.BuildRecordFile}\"");
363   Записывает в bBuildSuccess значение true
364   Возвращает OutRecords
367 Иначе
369   Перебор — foreach (CsProjBuildRecordEntry Entry in BuildRecords.Values.Where(x => x.Status == CsProjBuildRecordStatus.Invalid))
371     Если Entry.BuildRecordFile != null
373       Вызывает Logger.LogDebug("Deleting invalid build record \"{BuildRecordPath}\"", Entry.BuildRecordFile)
374       Вызывает FileReference.Delete(Entry.BuildRecordFile)
379 Если !BuildFlags.HasFlag(BuildFlags.ForceCompile)
382   Объявляет — Dictionary<FileReference, CsProjBuildRecordEntry> ValidBuildRecords = new(BuildRecords.Where(x => x.Value.Status == CsProjBuildRecordStatus.Valid));
383   Если FoundProjects.All(x => ValidBuildRecords.ContainsKey(x))
385     Записывает в bBuildSuccess значение true
386     Возвращает new(ValidBuildRecords.Where(x => FoundProjects.Contains(x.Key)))
388   Вызывает Hook.SetValidBuildRecords(ValidBuildRecords)
392 Возвращает Build(FoundProjects, BuildFlags.HasFlag(BuildFlags.ForceCompile), out bBuildSuccess, Hook, BaseDirectories, CustomGlobalProperties, Logger)
```

<a id="sym-9238"></a>

## Build

Source/Programs/Shared/EpicGames.Build/System/CompileScriptModules.cs, строка 401 · method

```
Build(HashSet<FileReference> FoundProjects, bool bForceCompile, out bool bBuildSuccess, CsProjBuildHook Hook, IEnumerable<DirectoryReference> BaseDirectories, IReadOnlyDictionary<string, IEnumerable<string>>? CustomGlobalProperties, ILogger Logger)
```

AST · строки 401–406

```
405 Возвращает CsProjBuilder.Build(FoundProjects, bForceCompile, out bBuildSuccess, Hook, BaseDirectories, CustomGlobalProperties ?? ImmutableDictionary<string, IEnumerable<string>>.Empty, Logger)
```

<a id="sym-9239"></a>

## LoadExistingBuildRecords

Source/Programs/Shared/EpicGames.Build/System/CompileScriptModules.cs, строка 415 · method

```
LoadExistingBuildRecords(CsProjBuildHook Hook, IEnumerable<DirectoryReference> BaseDirectories, ILogger Logger)
```

AST · строки 415–460

```
417 Объявляет — Dictionary<FileReference, CsProjBuildRecordEntry> LoadedBuildRecords = [];
419 Перебор — foreach (DirectoryReference Directory in BaseDirectories)
421   Объявляет — DirectoryReference IntermediateDirectory = Hook.GetBuildRecordDirectory(Directory);
422   Если !DirectoryReference.Exists(IntermediateDirectory)
424     Переходит к следующей итерации — continue;
427   Перебор — foreach (FileReference JsonFile in DirectoryReference.EnumerateFiles(IntermediateDirectory, "*.json"))
429     Объявляет — CsProjBuildRecord? BuildRecord = default;
433     Защищённый блок — try
435       Записывает в BuildRecord значение JsonSerializer.Deserialize<CsProjBuildRecord>(FileReference.ReadAllText(JsonFile))
436       Вызывает Logger.LogTrace("Loaded script module build record {JsonFile}", JsonFile)
438       Обработчик исключения — catch (Exception ex)
440         Вызывает Logger.LogWarning(ex, "[{JsonFile}] Failed to load build record: {Message}", JsonFile, ex.Message)
443     Если BuildRecord != null && BuildRecord.ProjectPath != null
445       Объявляет — CsProjBuildRecordEntry Entry = new( new(Path.GetFullPath(BuildRecord.ProjectPath, JsonFile.Directory.FullName)), JsonFile, BuildRecord);
449       Вызывает LoadedBuildRecords.Add(Entry.ProjectFile, Entry)
452     Иначе
454       Вызывает Logger.LogWarning("Deleting invalid build record {JsonFile}", JsonFile)
459 Возвращает LoadedBuildRecords
```

<a id="sym-9240"></a>

## ValidateGlobbedFiles

Source/Programs/Shared/EpicGames.Build/System/CompileScriptModules.cs, строка 462 · method

```
ValidateGlobbedFiles(DirectoryReference ProjectDirectory, List<CsProjBuildRecord.Glob> Globs, HashSet<string> Dependencies, out string ValidationFailureMessage)
```

AST · строки 462–519

```
464 Объявляет — string[] AllFiles = [.. Directory.EnumerateFiles(ProjectDirectory.FullName, "*", SearchOption.AllDirectories)];
470 Объявляет — Dictionary<string, HashSet<string>> Files = [];
471 Перебор — foreach (CsProjBuildRecord.Glob Glob in Globs)
473   Объявляет — HashSet<string>? TypedFiles;
474   Если !Files.TryGetValue(Glob.ItemType!, out TypedFiles)
476     Записывает в TypedFiles значение []
477     Вызывает Files.Add(Glob.ItemType!, TypedFiles)
480   Объявляет — Matcher matcher = new();
481   Если Glob.Include?.Count > 0
483     Вызывает matcher.AddIncludePatterns(Glob.Include)
485   Если Glob.Exclude?.Count > 0
487     Вызывает matcher.AddExcludePatterns(Glob.Exclude)
492   Если OperatingSystem.IsWindows()
494     Вызывает TypedFiles.UnionWith(matcher.Match(ProjectDirectory.FullName, AllFiles).Files.Select(x => x.Path.Replace('/', Path.DirectorySeparatorChar)))
497   Иначе
498     Вызывает TypedFiles.UnionWith(matcher.Match(ProjectDirectory.FullName, AllFiles).Files.Select(x => x.Path))
501   Если Glob.Remove?.Count > 0
505     Объявляет — Matcher removeMatcher = new();
506     Вызывает removeMatcher.AddIncludePatterns(Glob.Remove)
507     Вызывает TypedFiles.RemoveWhere(F => removeMatcher.Match(F).HasMatches)
514 Объявляет — HashSet<string> newFiles = [.. Files.Values.SelectMany(x => x)];
515 Вызывает newFiles.ExceptWith(Dependencies)
516 Записывает в ValidationFailureMessage значение newFiles.Count > 0 ? $"Found additional files: {String.Join(Environment.NewLine, newFiles.Order())}" : String.Empty
518 Возвращает newFiles.Count == 0
```

<a id="sym-9241"></a>

## ValidateBuildRecord

Source/Programs/Shared/EpicGames.Build/System/CompileScriptModules.cs, строка 521 · method

```
ValidateBuildRecord(CsProjBuildRecord BuildRecord, DirectoryReference ProjectDirectory, out string ValidationFailureMessage, CsProjBuildHook Hook)
```

AST · строки 521–582

```
523 Если BuildRecord.Version != CsProjBuildRecord.CurrentVersion
525   Записывает в ValidationFailureMessage значение $"version does not match: build record has version {BuildRecord.Version}; current version is {CsProjBuildRecord.CurrentVersion}"
527   Возвращает false
530 Если BuildRecord.RuntimeVersion != Environment.Version
532   Записывает в ValidationFailureMessage значение $"runtime version does not match: build record has version {BuildRecord.RuntimeVersion}; current version is {Environment.Version}"
534   Возвращает false
537 Если BuildRecord.TargetConfiguration != CsProjBuildRecord.CurrentConfiguration
539   Записывает в ValidationFailureMessage значение $"recorded target configuration ({BuildRecord.TargetConfiguration}) does not match ({CsProjBuildRecord.CurrentConfiguration})"
541   Возвращает false
544 Объявляет — string TargetRelativePath = Path.GetRelativePath(Unreal.EngineDirectory.FullName, BuildRecord.TargetPath!);
545 Объявляет — string NormalizedPath = Path.GetFullPath(BuildRecord.TargetPath!, ProjectDirectory.FullName);
546 Если !File.Exists(NormalizedPath)
548   Записывает в ValidationFailureMessage значение $"{TargetRelativePath} not found"
549   Возвращает false
552 Объявляет — DateTime TargetWriteTime = Hook.GetLastWriteTime(ProjectDirectory, BuildRecord.TargetPath!);
553 Если BuildRecord.TargetBuildTime != TargetWriteTime
555   Записывает в ValidationFailureMessage значение $"recorded target build time ({BuildRecord.TargetBuildTime}) does not match {TargetRelativePath} ({TargetWriteTime})"
557   Возвращает false
560 Перебор — foreach (string Dependency in BuildRecord.Dependencies)
562   Записывает в NormalizedPath значение Path.GetFullPath(Dependency, ProjectDirectory.FullName)
563   Если !File.Exists(NormalizedPath)
565     Записывает в ValidationFailureMessage значение $"{Dependency} not found"
566     Возвращает false
569   Если Hook.GetLastWriteTime(ProjectDirectory, Dependency) > TargetWriteTime
571     Записывает в ValidationFailureMessage значение $"{Dependency} is newer than {TargetRelativePath}"
572     Возвращает false
576 Если !ValidateGlobbedFiles(ProjectDirectory, BuildRecord.Globs, BuildRecord.Dependencies, out ValidationFailureMessage)
578   Возвращает false
581 Возвращает true
```

<a id="sym-9242"></a>

## ValidateBuildRecordRecursively

Source/Programs/Shared/EpicGames.Build/System/CompileScriptModules.cs, строка 584 · method

```
ValidateBuildRecordRecursively( Dictionary<FileReference, CsProjBuildRecordEntry> BuildRecords, FileReference ProjectPath, CsProjBuildHook Hook, ILogger Logger)
```

AST · строки 584–670

```
589 Если !BuildRecords.TryGetValue(ProjectPath, out CsProjBuildRecordEntry? Entry)
591   Вызывает Logger.LogTrace("Found project {ProjectPath} with no existing build record", ProjectPath)
592   Завершает вызов без значения
596 Если Entry.Status != CsProjBuildRecordStatus.Unknown
599   Завершает вызов без значения
605 Если Unreal.IsEngineInstalled() && ProjectPath.IsUnderDirectory(Unreal.EngineDirectory)
607   Записывает в Entry.Status значение CsProjBuildRecordStatus.Valid
608   Завершает вызов без значения
612 Если !ValidateBuildRecord(Entry.BuildRecord, ProjectPath.Directory, out string ValidationFailureMessage, Hook)
614   Объявляет — string ProjectRelativePath = Path.GetRelativePath(Unreal.EngineDirectory.FullName, ProjectPath.FullName);
615   Вызывает Logger.LogTrace("[{ProjectRelativePath}] {ValidationFailureMessage}", ProjectRelativePath, ValidationFailureMessage)
616   Записывает в Entry.Status значение CsProjBuildRecordStatus.Invalid
617   Завершает вызов без значения
621 Перебор — foreach (CsProjBuildRecordRef ReferencedProject in Entry.BuildRecord.ProjectReferencesAndTimes)
623   Объявляет — FileReference FullProjectPath = new(Path.GetFullPath(ReferencedProject.ProjectPath, ProjectPath.Directory.FullName));
624   Вызывает ValidateBuildRecordRecursively(BuildRecords, FullProjectPath, Hook, Logger)
626   Если !BuildRecords.TryGetValue(FullProjectPath, out CsProjBuildRecordEntry? RefEntry)
628     Объявляет — string ProjectRelativePath = Path.GetRelativePath(Unreal.EngineDirectory.FullName, ProjectPath.FullName);
629     Объявляет — string DependencyRelativePath = Path.GetRelativePath(Unreal.EngineDirectory.FullName, FullProjectPath.FullName);
630     Вызывает Logger.LogTrace("[{ProjectRelativePath}] Existing output is not valid because dependency {DependencyRelativePath} could not be found", ProjectRelativePath, DependencyRelativePath)
631     Записывает в Entry.Status значение CsProjBuildRecordStatus.Invalid
632     Завершает вызов без значения
635   Если RefEntry.Status != CsProjBuildRecordStatus.Valid
637     Объявляет — string ProjectRelativePath = Path.GetRelativePath(Unreal.EngineDirectory.FullName, ProjectPath.FullName);
638     Объявляет — string DependencyRelativePath = Path.GetRelativePath(Unreal.EngineDirectory.FullName, FullProjectPath.FullName);
639     Вызывает Logger.LogTrace("[{ProjectRelativePath}] Existing output is not valid because dependency {DependencyRelativePath} is not valid", ProjectRelativePath, DependencyRelativePath)
640     Записывает в Entry.Status значение CsProjBuildRecordStatus.Invalid
641     Завершает вызов без значения
645   Если ReferencedProject.TargetBuildTime == DateTime.MinValue
647     Если Entry.BuildRecord.TargetBuildTime < RefEntry.BuildRecord.TargetBuildTime
649       Объявляет — string ProjectRelativePath = Path.GetRelativePath(Unreal.EngineDirectory.FullName, ProjectPath.FullName);
650       Объявляет — string DependencyRelativePath = Path.GetRelativePath(Unreal.EngineDirectory.FullName, FullProjectPath.FullName);
651       Вызывает Logger.LogTrace("[{ProjectRelativePath}] Existing output is not valid because dependency {DependencyRelativePath} is newer", ProjectRelativePath, DependencyRelativePath)
652       Записывает в Entry.Status значение CsProjBuildRecordStatus.Invalid
653       Завершает вызов без значения
657   Иначе
658     Если ReferencedProject.TargetBuildTime != RefEntry.BuildRecord.TargetBuildTime
660       Объявляет — string ProjectRelativePath = Path.GetRelativePath(Unreal.EngineDirectory.FullName, ProjectPath.FullName);
661       Объявляет — string DependencyRelativePath = Path.GetRelativePath(Unreal.EngineDirectory.FullName, FullProjectPath.FullName);
662       Вызывает Logger.LogTrace("[{ProjectRelativePath}] Existing dependency output time stamp for {DependencyRelativePath} does not match expected value", ProjectRelativePath, DependencyRelativePath)
663       Записывает в Entry.Status значение CsProjBuildRecordStatus.Invalid
664       Завершает вызов без значения
669 Записывает в Entry.Status значение CsProjBuildRecordStatus.Valid
```

<a id="sym-9243"></a>

## GetGameDirectories

Source/Programs/Shared/EpicGames.Build/System/CompileScriptModules.cs, строка 672 · method

```
GetGameDirectories(string? ScriptsForProjectFileName, ILogger Logger)
```

AST · строки 672–687

```
674 Объявляет — List<DirectoryReference> GameDirectories = [];
676 Если String.IsNullOrEmpty(ScriptsForProjectFileName)
678   Записывает в GameDirectories значение [.. NativeProjectsBase.EnumerateProjectFiles(Logger).Select(x => x.Directory)]
681 Иначе
682   Объявляет — DirectoryReference ScriptsDir = new(Path.GetDirectoryName(ScriptsForProjectFileName)!);
683   Записывает в ScriptsDir значение DirectoryReference.FindCorrectCase(ScriptsDir)
684   Вызывает GameDirectories.Add(ScriptsDir)
686 Возвращает GameDirectories
```

<a id="sym-9244"></a>

## Entry

Source/Programs/Shared/EpicGames.Build/System/DirectoryEnumerator.cs, строка 25 · method

```
Entry(string Name, long Size, FileAttributes Attributes, DateTime CreationTimeUtc, DateTime LastWriteTimeUtc)
```

Комментарий исходника

```
<summary>
Struct representing a file system entry
</summary>
<param name="Name"></param>
<param name="Size"></param>
<param name="Attributes"></param>
<param name="CreationTimeUtc"></param>
<param name="LastWriteTimeUtc"></param>
```

<a id="sym-9245"></a>

## Enumerate

Source/Programs/Shared/EpicGames.Build/System/DirectoryEnumerator.cs, строка 33 · method

```
Enumerate(string directoryPath, int bufferSize = 128 * 1024)
```

AST · строки 33–123

```
35 Если OperatingSystem.IsWindows()
37   Объявляет — string ntPath;
38   Если directoryPath[0] == '\\'
40     Записывает в ntPath значение @"\??\UNC\" + directoryPath.TrimStart('\\')
43   Иначе
44     Записывает в ntPath значение @"\??\" + directoryPath
47   Объявляет — IntPtr dirHandle = IntPtr.Zero;
49   Операция — fixed (char* p = ntPath) { UNICODE_STRING name = new() { Length = (ushort)(ntPath.Length * sizeof(char)), MaximumLength = (ushort)((ntPath.Length + 1) * sizeof(char)), Buffer = p }; OBJECT_ATTRIBUTES oa = new() { Length = (uint)sizeof(OBJECT_ATTRIBUTES), RootDirectory = IntPtr.Zero, ObjectName = &name, Attributes = OBJ_CASE_INSENSITIVE, SecurityDescriptor = IntPtr.Zero, SecurityQualityOfService = IntPtr.Zero }; long alloc = 0; int status = NtCreateFile(out dirHandle, FILE_LIST_DIRECTORY | SYNCHRONIZE, ref oa, out IO_STATUS_BLOCK iosb, ref alloc, 0u, FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE, FILE_OPEN, FILE_DIRECTORY_FILE | FILE_SYNCHRONOUS_IO_NONALERT, IntPtr.Zero, 0u); if (status != STATUS_SUCCESS) { return null; //ThrowIo(status, $"NtCreateFile('{directoryPath}')"); } }
77   Защищённый блок — try
79     Объявляет — List<Entry> entries = new(256);
81     Если bufferSize <= 128 * 1024
83       Объявляет — byte* buf = stackalloc byte[bufferSize];
84       Вызывает EnumerateWithBuffer(dirHandle, buf, bufferSize, entries)
87     Иначе
88       Объявляет — byte[] rented = ArrayPool<byte>.Shared.Rent(bufferSize);
89       Защищённый блок — try
91         Операция — fixed (byte* buf = rented) { EnumerateWithBuffer(dirHandle, buf, bufferSize, entries); }
96       finally
98         Вызывает ArrayPool<byte>.Shared.Return(rented)
102     Возвращает entries
104   finally
106     Если dirHandle != IntPtr.Zero
108       Объявляет — int v = NtClose(dirHandle);
113 Иначе
114   Объявляет — List<Entry> entries = new(256);
115   Перебор — foreach (FileSystemInfo entry in (new DirectoryInfo(directoryPath)).EnumerateFileSystemInfos())
117     Объявляет — long size = (entry.Attributes & FileAttributes.Directory) == 0 ? ((FileInfo)entry).Length : 0;
118     Вызывает entries.Add(new Entry(entry.Name, size, entry.Attributes, entry.CreationTimeUtc, entry.LastWriteTimeUtc))
121   Возвращает entries
```

<a id="sym-9246"></a>

## TryGetFileFromPath

Source/Programs/Shared/EpicGames.Build/System/DirectoryEnumerator.cs, строка 131 · method

```
TryGetFileFromPath(string path, out Entry entry)
```

AST · строки 131–145

```
133 Если OperatingSystem.IsWindows()
135   Возвращает TryGetEntryFromPath(path, out entry) && (entry.Attributes & FileAttributes.Directory) == 0
137 Объявляет — FileInfo info = new(path);
138 Если !info.Exists
140   Записывает в entry значение default
141   Возвращает false
143 Записывает в entry значение new("", info.Length, info.Attributes, info.CreationTimeUtc, info.LastWriteTimeUtc)
144 Возвращает true
```

<a id="sym-9247"></a>

## TryGetDirectoryFromPath

Source/Programs/Shared/EpicGames.Build/System/DirectoryEnumerator.cs, строка 153 · method

```
TryGetDirectoryFromPath(string path, out Entry entry)
```

AST · строки 153–167

```
155 Если OperatingSystem.IsWindows()
157   Возвращает TryGetEntryFromPath(path, out entry) && (entry.Attributes & FileAttributes.Directory) != 0
159 Объявляет — DirectoryInfo info = new(path);
160 Если !info.Exists
162   Записывает в entry значение default
163   Возвращает false
165 Записывает в entry значение new("", 0, info.Attributes, info.CreationTimeUtc, info.LastWriteTimeUtc)
166 Возвращает true
```

<a id="sym-9248"></a>

## TryGetEntryFromPath

Source/Programs/Shared/EpicGames.Build/System/DirectoryEnumerator.cs, строка 169 · method

```
TryGetEntryFromPath(string path, out Entry entry)
```

AST · строки 169–184

```
171 Если !GetFileAttributesExW(path, GET_FILEEX_INFO_LEVELS.GetFileExInfoStandard, out WIN32_FILE_ATTRIBUTE_DATA data)
173   Записывает в entry значение default
174   Возвращает false
177 Объявляет — FileAttributes attrs = (FileAttributes)data.dwFileAttributes;
178 Объявляет — long size = ((long)data.nFileSizeHigh << 32) | data.nFileSizeLow;
179 Объявляет — DateTime c = DateTimeOffset.FromFileTime(((long)data.ftCreationTime.dwHighDateTime << 32) | data.ftCreationTime.dwLowDateTime).UtcDateTime;
180 Объявляет — DateTime w = DateTimeOffset.FromFileTime(((long)data.ftLastWriteTime.dwHighDateTime << 32) | data.ftLastWriteTime.dwLowDateTime).UtcDateTime;
182 Записывает в entry значение new("", size, attrs, c, w)
183 Возвращает true
```

<a id="sym-9249"></a>

## EnumerateWithBuffer

Source/Programs/Shared/EpicGames.Build/System/DirectoryEnumerator.cs, строка 186 · method

```
EnumerateWithBuffer(IntPtr dirHandle, byte* buf, int bufferSize, List<Entry> entries)
```

AST · строки 186–229

```
188 Объявляет — bool restart = true;
190 Цикл с условием — while (true)
192   Объявляет — int status = NtQueryDirectoryFile(dirHandle, IntPtr.Zero, IntPtr.Zero, IntPtr.Zero, out IO_STATUS_BLOCK iosbLocal, buf, (uint)bufferSize, FILE_INFORMATION_CLASS.FileFullDirectoryInformation, false, null, restart);
194   Если status == STATUS_NO_MORE_FILES
196     Выходит из ближайшего цикла или switch — break;
199   Если status != STATUS_SUCCESS
201     Вызывает ThrowIo(status, "NtQueryDirectoryFile")
204   Объявляет — byte* cursor = buf;
205   Цикл с условием — while (true)
207     Объявляет — FILE_FULL_DIR_INFORMATION* info = (FILE_FULL_DIR_INFORMATION*)cursor;
209     Объявляет — int nameBytes = checked((int)info->FileNameLength);
210     Объявляет — char* namePtr = &info->FileName;
211     Объявляет — int nameChars = nameBytes / 2;
213     Если !(nameChars == 1 && namePtr[0] == '.') && !(nameChars == 2 && namePtr[0] == '.' && namePtr[1] == '.')
215       Объявляет — string name = new(namePtr, 0, nameChars);
216       Вызывает entries.Add(new Entry(name, info->EndOfFile, (FileAttributes)info->FileAttributes, DateTimeOffset.FromFileTime(info->CreationTime).UtcDateTime, DateTimeOffset.FromFileTime(info->LastWriteTime).UtcDateTime))
219     Если info->NextEntryOffset == 0
221       Выходит из ближайшего цикла или switch — break;
224     Обновляет cursor операцией += с info->NextEntryOffset
227   Записывает в restart значение false
```

<a id="sym-9250"></a>

## ThrowIo

Source/Programs/Shared/EpicGames.Build/System/DirectoryEnumerator.cs, строка 231 · method

```
ThrowIo(int ntstatus, string op)
```

AST · строки 231–236

```
233 Объявляет — int win32 = RtlNtStatusToDosError(ntstatus);
234 Объявляет — Win32Exception ex = new(unchecked(win32));
235 Выбрасывает исключение — throw new IOException($"{op} Failed: 0x{ntstatus:X8} ({ex.Message})", ex);
```

<a id="sym-9251"></a>

## NtClose

Source/Programs/Shared/EpicGames.Build/System/DirectoryEnumerator.cs, строка 253 · method

```
NtClose(IntPtr handle)
```

Явное объявление · строки 253–253

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-9252"></a>

## RtlNtStatusToDosError

Source/Programs/Shared/EpicGames.Build/System/DirectoryEnumerator.cs, строка 256 · method

```
RtlNtStatusToDosError(int status)
```

Явное объявление · строки 256–256

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-9253"></a>

## NtCreateFile

Source/Programs/Shared/EpicGames.Build/System/DirectoryEnumerator.cs, строка 259 · method

```
NtCreateFile( out IntPtr FileHandle, uint DesiredAccess, ref OBJECT_ATTRIBUTES ObjectAttributes, out IO_STATUS_BLOCK IoStatusBlock, ref long AllocationSize, uint FileAttributes, uint ShareAccess, uint CreateDisposition, uint CreateOptions, IntPtr EaBuffer, uint EaLength)
```

Явное объявление · строки 259–259

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-9254"></a>

## NtQueryDirectoryFile

Source/Programs/Shared/EpicGames.Build/System/DirectoryEnumerator.cs, строка 273 · method

```
NtQueryDirectoryFile( IntPtr FileHandle, IntPtr Event, IntPtr ApcRoutine, IntPtr ApcContext, out IO_STATUS_BLOCK IoStatusBlock, void* FileInformation, uint Length, FILE_INFORMATION_CLASS FileInformationClass, [MarshalAs(UnmanagedType.U1)] bool ReturnSingleEntry, UNICODE_STRING* FileName, [MarshalAs(UnmanagedType.U1)] bool RestartScan)
```

Явное объявление · строки 273–273

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-9255"></a>

## GetFileAttributesExW

Source/Programs/Shared/EpicGames.Build/System/DirectoryEnumerator.cs, строка 287 · method

```
GetFileAttributesExW(string lpFileName, GET_FILEEX_INFO_LEVELS fInfoLevelId, out WIN32_FILE_ATTRIBUTE_DATA fileData)
```

Явное объявление · строки 287–287

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-9256"></a>

## GetParentDirectoryItem

Source/Programs/Shared/EpicGames.Build/System/DirectoryItem.cs, строка 62 · method

```
GetParentDirectoryItem()
```

AST · строки 62–66

```
64 Объявляет — DirectoryReference? parent = Location.ParentDirectory;
65 Возвращает parent != null ? GetItemByDirectoryReference(parent) : null
```

<a id="sym-9257"></a>

## Combine

Source/Programs/Shared/EpicGames.Build/System/DirectoryItem.cs, строка 74 · method

```
Combine(DirectoryItem BaseDirectory, params string[] Fragments)
```

AST · строки 74–75

```
75 Результат выражения — GetItemByDirectoryReference(DirectoryReference.Combine(BaseDirectory.Location, Fragments))
```

<a id="sym-9258"></a>

## GetItemByPath

Source/Programs/Shared/EpicGames.Build/System/DirectoryItem.cs, строка 82 · method

```
GetItemByPath(string Location)
```

AST · строки 82–82

```
82 Результат выражения — GetItemByDirectoryReference(new(Location))
```

<a id="sym-9259"></a>

## ResetCachedInfo

Source/Programs/Shared/EpicGames.Build/System/DirectoryItem.cs, строка 102 · method

```
ResetCachedInfo()
```

AST · строки 102–119

```
104 Записывает в _info значение null
106 Если _cache.IsValueCreated
108   Записывает в (Dictionary<string, DirectoryItem> dirs, Dictionary<string, FileItem> files) значение _cache.Value
109   Перебор — foreach (DirectoryItem SubDirectory in dirs.Values)
111     Вызывает SubDirectory.ResetCachedInfo()
113   Перебор — foreach (FileItem File in files.Values)
115     Вызывает File.ResetCachedInfo()
117   Записывает в _cache значение new(Scan)
```

<a id="sym-9260"></a>

## PrepopulateCache

Source/Programs/Shared/EpicGames.Build/System/DirectoryItem.cs, строка 126 · method

```
PrepopulateCache(List<string> files)
```

AST · строки 126–160

```
128 Объявляет — Dictionary<string, FileItem> cacheFiles = new(files.Count, FileSystemReference.Comparer);
129 Перебор — foreach (string file in files)
131   Объявляет — FileReference fileRef = FileReference.Combine(Location, file);
132   Объявляет — FileItem fileItem = FileItem.GetItemByFileReference(fileRef);
133   Вызывает fileItem.Update(new() { Attributes = FileAttributes.Normal, Size = long.MaxValue }, true)
134   Вызывает cacheFiles.TryAdd(file, fileItem)
137 Записывает в _cache значение new((new(FileSystemReference.Comparer), cacheFiles))
140 Объявляет — DirectoryItem? toUpdate = this;
141 Объявляет — DirectoryItem? childDir = null;
142 Цикл с условием — while (toUpdate is not null)
144   Если childDir is not null
146     Под блокировкой — lock (toUpdate)
148       Записывает в toUpdate.Directories[childDir.Name] значение childDir
152   Если !toUpdate.Exists
154     Вызывает toUpdate.Update(new DirectoryEnumerator.Entry { Attributes = FileAttributes.Directory }, force: true)
157   Записывает в childDir значение toUpdate
158   Записывает в toUpdate значение toUpdate.GetParentDirectoryItem()
```

<a id="sym-9261"></a>

## ResetCachedInfo

Source/Programs/Shared/EpicGames.Build/System/DirectoryItem.cs, строка 165 · method

```
ResetCachedInfo(string Path)
```

AST · строки 165–171

```
167 Если LocationToItem.TryGetValue(new DirectoryReference(Path), out DirectoryItem? Result)
169   Вызывает Result.ResetCachedInfo()
```

<a id="sym-9262"></a>

## ResetAllCachedInfo_SLOW

Source/Programs/Shared/EpicGames.Build/System/DirectoryItem.cs, строка 176 · method

```
ResetAllCachedInfo_SLOW()
```

AST · строки 176–184

```
178 Вызывает LocationToItem.Values.AsParallel().ForAll(Item => { Item._info = null; Item._cache = new(Item.Scan); })
183 Вызывает FileItem.ResetAllCachedInfo_SLOW()
```

<a id="sym-9263"></a>

## CacheDirectories

Source/Programs/Shared/EpicGames.Build/System/DirectoryItem.cs, строка 189 · method

```
CacheDirectories()
```

AST · строки 189–189

```
189 Результат выражения — _cache.Value.Item1 != null
```

<a id="sym-9264"></a>

## EnumerateDirectories

Source/Programs/Shared/EpicGames.Build/System/DirectoryItem.cs, строка 195 · method

```
EnumerateDirectories()
```

AST · строки 195–199

```
197 Вызывает CacheDirectories()
198 Возвращает Directories.Values
```

<a id="sym-9265"></a>

## TryGetDirectory

Source/Programs/Shared/EpicGames.Build/System/DirectoryItem.cs, строка 207 · method

```
TryGetDirectory(string Name, [NotNullWhen(true)] out DirectoryItem? OutDirectory)
```

AST · строки 207–225

```
209 Если Name.Length > 0 && Name[0] == '.'
211   Если Name.Length == 1
213     Записывает в OutDirectory значение this
214     Возвращает true
216   Иначе
216     Если Name.Length == 2 && Name[1] == '.'
218       Записывает в OutDirectory значение GetParentDirectoryItem()
219       Возвращает OutDirectory != null
223 Вызывает CacheDirectories()
224 Возвращает Directories.TryGetValue(Name, out OutDirectory)
```

<a id="sym-9266"></a>

## DirectoryItem

Source/Programs/Shared/EpicGames.Build/System/DirectoryItem.cs, строка 228 · method

```
DirectoryItem(DirectoryReference location, string name, Info? info)
```

Границы Ctags · строки 228–235

```
230 Записывает в Location значение location
231 Записывает в Name значение name
232 Записывает в _info значение info
234 Записывает в _cache значение new(Scan)
```

<a id="sym-9267"></a>

## Update

Source/Programs/Shared/EpicGames.Build/System/DirectoryItem.cs, строка 237 · method

```
Update()
```

AST · строки 237–252

```
239 Если _info != null
241   Возвращает _info
243 Объявляет — Info newInfo = new();
244 Если DirectoryEnumerator.TryGetDirectoryFromPath(FullName, out DirectoryEnumerator.Entry entry)
246   Записывает в newInfo.Exists значение true
247   Записывает в newInfo.LastWriteTimeUtc значение entry.LastWriteTimeUtc
248   Записывает в newInfo.CreationTimeUtc значение entry.CreationTimeUtc
250 Записывает в _info значение newInfo
251 Возвращает newInfo
```

<a id="sym-9268"></a>

## Update

Source/Programs/Shared/EpicGames.Build/System/DirectoryItem.cs, строка 254 · method

```
Update(DirectoryEnumerator.Entry entry, bool force)
```

AST · строки 254–260

```
256 Если _info == null || force
258   Записывает в _info значение new() { Exists = entry.Attributes != FileAttributes.None, LastWriteTimeUtc = entry.LastWriteTimeUtc, CreationTimeUtc = entry.CreationTimeUtc }
```

<a id="sym-9269"></a>

## Scan

Source/Programs/Shared/EpicGames.Build/System/DirectoryItem.cs, строка 266 · method

```
Scan()
```

AST · строки 266–331

```
268 Если _info != null && !_info.Exists
270   Возвращает (new(FileSystemReference.Comparer), new(FileSystemReference.Comparer))
273 Защищённый блок — try
275   Объявляет — List<DirectoryEnumerator.Entry>? entries = DirectoryEnumerator.Enumerate(FullName);
277   Если entries == null
279     Записывает в _info значение new Info() { Exists = false }
280     Возвращает (new(FileSystemReference.Comparer), new(FileSystemReference.Comparer))
282   Объявляет — int dirCount = 0;
283   Перебор — foreach (DirectoryEnumerator.Entry entry in entries)
285     Если (entry.Attributes & FileAttributes.Directory) != 0
287       Операция — ++dirCount
291   Объявляет — Dictionary<string, DirectoryItem>? newDirs = new(dirCount, FileSystemReference.Comparer);
292   Объявляет — Dictionary<string, FileItem>? newFiles = new(entries.Count - dirCount, FileSystemReference.Comparer);
294   Перебор — foreach (DirectoryEnumerator.Entry entry in entries)
296     Если (entry.Attributes & FileAttributes.Directory) != 0
298       Объявляет — Info info = new() { Exists = true, LastWriteTimeUtc = entry.LastWriteTimeUtc, CreationTimeUtc = entry.CreationTimeUtc };
299       Объявляет — DirectoryReference loc = DirectoryReference.Combine(Location, entry.Name);
300       Объявляет — DirectoryItem dir = LocationToItem.GetOrAdd(loc, loc => new DirectoryItem(loc, entry.Name, info));
304       Вызывает newDirs.TryAdd(entry.Name, dir)
307     Иначе
308       Объявляет — FileReference loc = FileReference.Combine(Location, entry.Name);
309       Объявляет — FileItem file = FileItem.UniqueSourceFileMap.GetOrAdd(loc, loc => new FileItem(loc, entry.Name, new() { Attributes = entry.Attributes, Length = entry.Size, LastWriteTimeUtc = entry.LastWriteTimeUtc, CreationTimeUtc = entry.CreationTimeUtc }, this));
310       Вызывает file.Update(entry, false)
314       Вызывает newFiles.TryAdd(entry.Name, file)
318   Возвращает (newDirs, newFiles)
320   Обработчик исключения — catch (DirectoryNotFoundException)
323   Обработчик исключения — catch (SecurityException)
326   Обработчик исключения — catch (UnauthorizedAccessException)
330 Возвращает ([], [])
```

<a id="sym-9270"></a>

## CacheFiles

Source/Programs/Shared/EpicGames.Build/System/DirectoryItem.cs, строка 336 · method

```
CacheFiles()
```

AST · строки 336–336

```
336 Результат выражения — _cache.Value.Item2 != null
```

<a id="sym-9271"></a>

## EnumerateFiles

Source/Programs/Shared/EpicGames.Build/System/DirectoryItem.cs, строка 342 · method

```
EnumerateFiles()
```

AST · строки 342–346

```
344 Вызывает CacheFiles()
345 Возвращает Files.Values
```

<a id="sym-9272"></a>

## ContainsFiles

Source/Programs/Shared/EpicGames.Build/System/DirectoryItem.cs, строка 353 · method

```
ContainsFiles(SearchOption searchOption = SearchOption.TopDirectoryOnly)
```

AST · строки 353–356

```
355 Возвращает searchOption == SearchOption.TopDirectoryOnly ? EnumerateFiles().Any(x => x.Exists) : (EnumerateFiles().Any(x => x.Exists) || EnumerateDirectories().Any(x => x.ContainsFiles(searchOption)))
```

<a id="sym-9273"></a>

## TryGetFile

Source/Programs/Shared/EpicGames.Build/System/DirectoryItem.cs, строка 365 · method

```
TryGetFile(string Name, [NotNullWhen(true)] out FileItem? OutFile)
```

AST · строки 365–369

```
367 Вызывает CacheFiles()
368 Возвращает Files.TryGetValue(Name, out OutFile)
```

<a id="sym-9274"></a>

## ToString

Source/Programs/Shared/EpicGames.Build/System/DirectoryItem.cs, строка 375 · method

```
ToString()
```

AST · строки 375–375

```
375 Результат выражения — Location.ToString()
```

<a id="sym-9275"></a>

## WriteDebugFileWithAllEnumeratedFiles

Source/Programs/Shared/EpicGames.Build/System/DirectoryItem.cs, строка 385 · method

```
WriteDebugFileWithAllEnumeratedFiles(string OutFile)
```

AST · строки 385–399

```
387 Объявляет — SortedSet<string> AllFiles = [];
388 Перебор — foreach (DirectoryItem Item in LocationToItem.Values)
390   Если Item.Files != null
392     Перебор — foreach (FileItem File in Item.EnumerateFiles())
394       Вызывает AllFiles.Add(File.FullName)
398 Вызывает File.WriteAllLines(OutFile, AllFiles)
```

<a id="sym-9276"></a>

## ReadDirectoryItem

Source/Programs/Shared/EpicGames.Build/System/DirectoryItem.cs, строка 443 · method

```
ReadDirectoryItem(this BinaryArchiveReader Reader)
```

AST · строки 443–447

```
446 Возвращает Reader.ReadObjectReference(Reader => DirectoryItem.GetItemByDirectoryReference(Reader.ReadDirectoryReferenceNotNull()))
```

<a id="sym-9277"></a>

## WriteDirectoryItem

Source/Programs/Shared/EpicGames.Build/System/DirectoryItem.cs, строка 454 · method

```
WriteDirectoryItem(this BinaryArchiveWriter Writer, DirectoryItem DirectoryItem)
```

AST · строки 454–458

```
457 Вызывает Writer.WriteObjectReference(DirectoryItem, (Writer, DirectoryItem) => Writer.WriteDirectoryReference(DirectoryItem.Location))
```

<a id="sym-9278"></a>

## WriteCompactDirectoryReference

Source/Programs/Shared/EpicGames.Build/System/DirectoryItem.cs, строка 465 · method

```
WriteCompactDirectoryReference(this BinaryArchiveWriter Writer, DirectoryReference Directory)
```

AST · строки 465–469

```
467 Объявляет — DirectoryItem Item = DirectoryItem.GetItemByDirectoryReference(Directory);
468 Вызывает Writer.WriteDirectoryItem(Item)
```

<a id="sym-9279"></a>

## ReadCompactDirectoryReference

Source/Programs/Shared/EpicGames.Build/System/DirectoryItem.cs, строка 476 · method

```
ReadCompactDirectoryReference(this BinaryArchiveReader Reader)
```

AST · строки 476–479

```
478 Возвращает Reader.ReadDirectoryItem()!.Location
```

<a id="sym-9280"></a>

## FileExists

Source/Programs/Shared/EpicGames.Build/System/DirectoryLookupCache.cs, строка 12 · method

```
FileExists(FileReference File)
```

AST · строки 12–15

```
14 Возвращает FileItem.GetItemByFileReference(File).Exists
```

<a id="sym-9281"></a>

## DirectoryExists

Source/Programs/Shared/EpicGames.Build/System/DirectoryLookupCache.cs, строка 17 · method

```
DirectoryExists(DirectoryReference Directory)
```

AST · строки 17–20

```
19 Возвращает DirectoryItem.GetItemByDirectoryReference(Directory).Exists
```

<a id="sym-9282"></a>

## DirectoryExistsAndContainsFiles

Source/Programs/Shared/EpicGames.Build/System/DirectoryLookupCache.cs, строка 22 · method

```
DirectoryExistsAndContainsFiles(DirectoryReference Directory, SearchOption searchOption = SearchOption.TopDirectoryOnly)
```

AST · строки 22–26

```
24 Объявляет — DirectoryItem item = DirectoryItem.GetItemByDirectoryReference(Directory);
25 Возвращает item.Exists && item.ContainsFiles(searchOption)
```

<a id="sym-9283"></a>

## EnumerateFiles

Source/Programs/Shared/EpicGames.Build/System/DirectoryLookupCache.cs, строка 28 · method

```
EnumerateFiles(DirectoryReference Directory)
```

AST · строки 28–31

```
30 Возвращает DirectoryItem.GetItemByDirectoryReference(Directory).EnumerateFiles().Select(x => x.Location)
```

<a id="sym-9284"></a>

## EnumerateDirectories

Source/Programs/Shared/EpicGames.Build/System/DirectoryLookupCache.cs, строка 33 · method

```
EnumerateDirectories(DirectoryReference Directory)
```

AST · строки 33–36

```
35 Возвращает DirectoryItem.GetItemByDirectoryReference(Directory).EnumerateDirectories().Select(x => x.Location)
```

<a id="sym-9285"></a>

## InvalidateCachedDirectory

Source/Programs/Shared/EpicGames.Build/System/DirectoryLookupCache.cs, строка 38 · method

```
InvalidateCachedDirectory(DirectoryReference Directory)
```

AST · строки 38–41

```
40 Вызывает DirectoryItem.GetItemByDirectoryReference(Directory).ResetCachedInfo()
```

<a id="sym-9286"></a>

## InvalidateCache_SLOW

Source/Programs/Shared/EpicGames.Build/System/EnumeratePlugins.cs, строка 29 · method

```
InvalidateCache_SLOW()
```

AST · строки 29–33

```
31 Записывает в PluginFileCache значение new()
32 Вызывает DirectoryItem.ResetAllCachedInfo_SLOW()
```

<a id="sym-9287"></a>

## EnumeratePlugins

Source/Programs/Shared/EpicGames.Build/System/EnumeratePlugins.cs, строка 55 · method

```
EnumeratePlugins(DirectoryReference ParentDirectory)
```

AST · строки 55–73

```
57 Возвращает PluginFileCache.GetOrAdd(ParentDirectory, new Lazy<List<FileReference>>(() => { List<FileReference> FileNames = []; DirectoryItem ParentDirectoryItem = DirectoryItem.GetItemByDirectoryReference(ParentDirectory); if (ParentDirectoryItem.Exists) { ParallelQueue Queue = new(); EnumeratePluginsInternal(ParentDirectoryItem, FileNames, Queue); Queue.Drain(); } // Sort the filenames to ensure that the plugin order is deterministic; otherwise response files will change with each build. FileNames.Sort(); return FileNames; })).Value
```

<a id="sym-9288"></a>

## EnumeratePluginsInternal

Source/Programs/Shared/EpicGames.Build/System/EnumeratePlugins.cs, строка 81 · method

```
EnumeratePluginsInternal(DirectoryItem ParentDirectory, List<FileReference> FileNames, ParallelQueue Queue)
```

AST · строки 81–107

```
83 Перебор — foreach (DirectoryItem ChildDirectory in ParentDirectory.EnumerateDirectories())
85   Объявляет — bool bSearchSubDirectories = true;
86   Перебор — foreach (FileItem PluginFile in ChildDirectory.EnumerateFiles())
88     Если PluginFile.HasExtension(".uplugin")
90       Под блокировкой — lock (FileNames)
92         Вызывает FileNames.Add(PluginFile.Location)
94       Записывает в bSearchSubDirectories значение false
96     Иначе
96       Если PluginFile.Name == ".ubtignore"
98         Записывает в bSearchSubDirectories значение false
102   Если bSearchSubDirectories
104     Вызывает Queue.Enqueue(() => EnumeratePluginsInternal(ChildDirectory, FileNames, Queue))
```

<a id="sym-9289"></a>

## BuildUbtPluginsInternal

Source/Programs/Shared/EpicGames.Build/System/EnumeratePlugins.cs, строка 185 · method

```
BuildUbtPluginsInternal(PluginSet PluginSet, FileReference? ProjectFile, List<FileReference> Built, IEnumerable<FileReference> NotBuilt, IReadOnlyDictionary<string, IEnumerable<string>>? CustomGlobalProperties, ILogger Logger)
```

AST · строки 185–235

```
189 Объявляет — IEnumerable<FileReference>? ToBuild = null;
190 Объявляет — List<DirectoryReference> BaseDirectories = [];
191 Объявляет — CompileScriptModule.BuildFlags BuildFlags = CompileScriptModule.BuildFlags.UseBuildRecords;
192 Выбор ветви — switch (PluginSet)
193   Операция — { case PluginSet.EngineOnly: BaseDirectories.Add(Unreal.EngineDirectory); BuildFlags |= CompileScriptModule.BuildFlags.NoCompile | CompileScriptModule.BuildFlags.ErrorOnMissingTarget; ToBuild = NotBuilt.Where(P => P.IsUnderDirectory(Unreal.EngineDirectory)); break; case PluginSet.ProjectOnly: if (ProjectFile != null) { BaseDirectories.Add(ProjectFile.Directory); ToBuild = NotBuilt.Where(P => !P.IsUnderDirectory(Unreal.EngineDirectory)); } break; case PluginSet.Both: BaseDirectories.Add(Unreal.EngineDirectory); if (ProjectFile != null) { BaseDirectories.Add(ProjectFile.Directory); } ToBuild = NotBuilt; break; }
217 Если ToBuild == null || !ToBuild.Any() || BaseDirectories.Count == 0
219   Возвращает true
223 Объявляет — bool bBuildSuccess = true;
224 Объявляет — Dictionary<FileReference, CsProjBuildRecordEntry>? BuiltPlugins = CompileScriptModule.Build(Rules.RulesFileType.UbtPlugin, [.. NotBuilt], BaseDirectories, CustomGlobalProperties, CompileScriptModule.BuildFlags.UseBuildRecords, out bBuildSuccess, Logger);
229 Перебор — foreach (KeyValuePair<FileReference, CsProjBuildRecordEntry> BuiltPlugin in BuiltPlugins)
231   Вызывает Built.Add(BuiltPlugin.Key)
232   Вызывает UbtPluginFileCache.Add(BuiltPlugin.Key, CompileScriptModule.GetTargetPath(BuiltPlugin))
234 Возвращает bBuildSuccess
```

<a id="sym-9290"></a>

## HasExtension

Source/Programs/Shared/EpicGames.Build/System/FileItem.cs, строка 83 · method

```
HasExtension(string Extension)
```

AST · строки 83–83

```
83 Результат выражения — Location.HasExtension(Extension)
```

<a id="sym-9291"></a>

## GetDirectoryItem

Source/Programs/Shared/EpicGames.Build/System/FileItem.cs, строка 89 · method

```
GetDirectoryItem()
```

AST · строки 89–89

```
89 Результат выражения — Directory
```

<a id="sym-9292"></a>

## UpdateCachedDirectory

Source/Programs/Shared/EpicGames.Build/System/FileItem.cs, строка 95 · method

```
UpdateCachedDirectory(DirectoryItem Directory)
```

AST · строки 95–102

```
97 Вызывает Debug.Assert(Directory.Location == Location.Directory)
98 Если !_cachedDirectory.IsValueCreated
100   Записывает в _cachedDirectory значение new(Directory)
```

<a id="sym-9293"></a>

## GetItemByPath

Source/Programs/Shared/EpicGames.Build/System/FileItem.cs, строка 114 · method

```
GetItemByPath(string FilePath)
```

AST · строки 114–114

```
114 Результат выражения — GetItemByFileReference(new(FilePath))
```

<a id="sym-9294"></a>

## Delete

Source/Programs/Shared/EpicGames.Build/System/FileItem.cs, строка 134 · method

```
Delete(ILogger Logger)
```

AST · строки 134–176

```
136 Вызывает Debug.Assert(Exists)
138 Объявляет — int MaxRetryCount = 3;
139 Объявляет — int DeleteTryCount = 0;
140 Объявляет — bool bFileDeletedSuccessfully = false;
141 Тело цикла — do
144   Если DeleteTryCount > 0
146     Вызывает Thread.Sleep(1000)
148   Операция — DeleteTryCount++
149   Защищённый блок — try
152     Объявляет — FileInfo DeletedFileInfo = new(AbsolutePath);
153     Если DeletedFileInfo.Exists
155       Записывает в DeletedFileInfo.IsReadOnly значение false
156       Вызывает DeletedFileInfo.Delete()
159     Записывает в bFileDeletedSuccessfully значение true
161     Обработчик исключения — catch (Exception Ex)
163       Вызывает Logger.LogInformation(Ex, "Failed to delete file '{Location}'", Location)
164       Вызывает Logger.LogInformation("    Exception: {Message}", Ex.Message)
165       Если DeleteTryCount < MaxRetryCount
167         Вызывает Logger.LogInformation("Attempting to retry...")
170       Иначе
171         Вызывает Logger.LogError("ERROR: Exhausted all retries!")
141 Условие продолжения — !bFileDeletedSuccessfully && (DeleteTryCount < MaxRetryCount)
```

<a id="sym-9295"></a>

## ResetCachedInfo

Source/Programs/Shared/EpicGames.Build/System/FileItem.cs, строка 181 · method

```
ResetCachedInfo()
```

AST · строки 181–184

```
183 Записывает в _info значение null
```

<a id="sym-9296"></a>

## ResetCachedInfo

Source/Programs/Shared/EpicGames.Build/System/FileItem.cs, строка 189 · method

```
ResetCachedInfo(string Path)
```

AST · строки 189–195

```
191 Если UniqueSourceFileMap.TryGetValue(new(Path), out FileItem? Result)
193   Вызывает Result.ResetCachedInfo()
```

<a id="sym-9297"></a>

## ResetAllCachedInfo_SLOW

Source/Programs/Shared/EpicGames.Build/System/FileItem.cs, строка 200 · method

```
ResetAllCachedInfo_SLOW()
```

AST · строки 200–203

```
202 Вызывает UniqueSourceFileMap.Values.AsParallel().ForAll(Item => Item.ResetCachedInfo())
```

<a id="sym-9298"></a>

## ToString

Source/Programs/Shared/EpicGames.Build/System/FileItem.cs, строка 209 · method

```
ToString()
```

AST · строки 209–209

```
209 Результат выражения — Location.ToString()
```

<a id="sym-9299"></a>

## FileItem

Source/Programs/Shared/EpicGames.Build/System/FileItem.cs, строка 222 · method

```
FileItem(FileReference Location, string name, Info? info, DirectoryItem? directory)
```

Границы Ctags · строки 222–231

```
224 Записывает в this.Location значение Location
225 Записывает в Name значение name
226 Записывает в _info значение info
228 Записывает в _cachedDirectory значение directory != null ? new(directory) : new(() => DirectoryItem.GetItemByDirectoryReference(Location.Directory))
```

<a id="sym-9300"></a>

## Update

Source/Programs/Shared/EpicGames.Build/System/FileItem.cs, строка 233 · method

```
Update()
```

AST · строки 233–250

```
235 Если _info != null
237   Возвращает _info
240 Объявляет — Info newInfo = new();
241 Если DirectoryEnumerator.TryGetFileFromPath(FullName, out DirectoryEnumerator.Entry entry)
243   Записывает в newInfo.Attributes значение entry.Attributes
244   Записывает в newInfo.Length значение entry.Size
245   Записывает в newInfo.LastWriteTimeUtc значение entry.LastWriteTimeUtc
246   Записывает в newInfo.CreationTimeUtc значение entry.CreationTimeUtc
248 Записывает в _info значение newInfo
249 Возвращает newInfo
```

<a id="sym-9301"></a>

## UpdateCheckPlaceholder

Source/Programs/Shared/EpicGames.Build/System/FileItem.cs, строка 252 · method

```
UpdateCheckPlaceholder(string property)
```

AST · строки 252–260

```
254 Объявляет — Info info = Update();
255 Если info.Length == long.MaxValue
257   Выбрасывает исключение — throw new Exception($"{property} can't be accessed, file {FullName} is placeholder");
259 Возвращает info
```

<a id="sym-9302"></a>

## Update

Source/Programs/Shared/EpicGames.Build/System/FileItem.cs, строка 262 · method

```
Update(DirectoryEnumerator.Entry entry, bool force)
```

AST · строки 262–268

```
264 Если _info == null || force
266   Записывает в _info значение new() { Attributes = entry.Attributes, Length = entry.Size, LastWriteTimeUtc = entry.LastWriteTimeUtc, CreationTimeUtc = entry.CreationTimeUtc }
```

<a id="sym-9303"></a>

## ReadFileItem

Source/Programs/Shared/EpicGames.Build/System/FileItem.cs, строка 316 · method

```
ReadFileItem(this BinaryArchiveReader Reader)
```

AST · строки 316–319

```
318 Возвращает Reader.ReadObjectReference(Reader => FileItem.GetItemByFileReference(Reader.ReadFileReference()))
```

<a id="sym-9304"></a>

## WriteFileItem

Source/Programs/Shared/EpicGames.Build/System/FileItem.cs, строка 326 · method

```
WriteFileItem(this BinaryArchiveWriter Writer, FileItem? FileItem)
```

AST · строки 326–329

```
328 Вызывает Writer.WriteObjectReference(FileItem!, () => Writer.WriteFileReference(FileItem!.Location))
```

<a id="sym-9305"></a>

## ReadCompactFileItemData

Source/Programs/Shared/EpicGames.Build/System/FileItem.cs, строка 338 · method

```
ReadCompactFileItemData(this BinaryArchiveReader Reader)
```

AST · строки 338–346

```
340 Объявляет — DirectoryItem Directory = Reader.ReadDirectoryItem()!;
341 Объявляет — string Name = Reader.ReadString()!;
342 Объявляет — FileReference fileRef = FileReference.Combine(Directory.Location, Name);
343 Объявляет — FileItem FileItem = FileItem.UniqueSourceFileMap.GetOrAdd(fileRef, loc => new FileItem(loc, Name, null, Directory));
344 Вызывает FileItem.UpdateCachedDirectory(Directory)
345 Возвращает FileItem
```

<a id="sym-9306"></a>

## ReadCompactFileItem

Source/Programs/Shared/EpicGames.Build/System/FileItem.cs, строка 354 · method

```
ReadCompactFileItem(this BinaryArchiveReader Reader)
```

AST · строки 354–358

```
357 Возвращает Reader.ReadObjectReference(ReadCompactFileItemData)!
```

<a id="sym-9307"></a>

## WriteCompactFileItem

Source/Programs/Shared/EpicGames.Build/System/FileItem.cs, строка 365 · method

```
WriteCompactFileItem(this BinaryArchiveWriter Writer, FileItem FileItem)
```

AST · строки 365–373

```
368 Вызывает Writer.WriteObjectReference<FileItem>(FileItem, (Writer, FileItem) => { Writer.WriteDirectoryItem(FileItem.GetDirectoryItem()); Writer.WriteString(FileItem.Name); })
```

<a id="sym-9308"></a>

## GetUniqueMutexForPath

Source/Programs/Shared/EpicGames.Build/System/GlobalSingleInstanceMutex.cs, строка 22 · method

```
GetUniqueMutexForPath(string name, string uniquePath)
```

AST · строки 22–26

```
25 Возвращает $"Global\\{name}_{IoHash.Compute(uniquePath.ToUpperInvariant())}"
```

<a id="sym-9309"></a>

## GetUniqueMutexForPath

Source/Programs/Shared/EpicGames.Build/System/GlobalSingleInstanceMutex.cs, строка 33 · method

```
GetUniqueMutexForPath(string name, FileSystemReference? uniquePath)
```

AST · строки 33–33

```
33 Результат выражения — GetUniqueMutexForPath(name, uniquePath?.FullName ?? String.Empty)
```

<a id="sym-9310"></a>

## AcquireNowOrThrow

Source/Programs/Shared/EpicGames.Build/System/GlobalSingleInstanceMutex.cs, строка 41 · method

```
AcquireNowOrThrow(string name)
```

AST · строки 41–48

```
43 Если !SingleInstanceMutex.TryAcquire(name, out IDisposable? mutex)
45   Выбрасывает исключение — throw new BuildLogEventException(new CompilationResultException(CompilationResult.ConflictingInstance), "A conflicting instance of {Mutex} is already running.", name);
47 Возвращает mutex
```

<a id="sym-9311"></a>

## ClearCacheBase

Source/Programs/Shared/EpicGames.Build/System/NativeProjectsBase.cs, строка 36 · method

```
ClearCacheBase()
```

AST · строки 36–40

```
38 Записывает в CachedBaseDirectories значение null
39 Записывает в CachedProjectFiles значение null
```

<a id="sym-9312"></a>

## EnumerateBaseDirectories

Source/Programs/Shared/EpicGames.Build/System/NativeProjectsBase.cs, строка 45 · method

```
EnumerateBaseDirectories(ILogger Logger)
```

AST · строки 45–81

```
47 Если CachedBaseDirectories == null
49   Под блокировкой — lock (LockObject)
51     Если CachedBaseDirectories == null
53       Объявляет — HashSet<DirectoryReference> BaseDirs = [];
54       Перебор — foreach (FileReference RootFile in DirectoryLookupCache.EnumerateFiles(Unreal.RootDirectory))
56         Если RootFile.HasExtension(".uprojectdirs")
58           Перебор — foreach (string Line in File.ReadAllLines(RootFile.FullName))
60             Объявляет — string TrimLine = Line.Trim();
61             Если !TrimLine.StartsWith(';')
63               Объявляет — DirectoryReference BaseProjectDir = DirectoryReference.Combine(Unreal.RootDirectory, TrimLine);
64               Если BaseProjectDir.IsUnderDirectory(Unreal.RootDirectory)
66                 Вызывает BaseDirs.Add(BaseProjectDir)
69               Иначе
70                 Вызывает Logger.LogWarning("Project search path '{SearchPath}' referenced by '{ProjectDirFile}' is not under '{RootDir}', ignoring.", TrimLine, RootFile, Unreal.RootDirectory)
76       Записывает в CachedBaseDirectories значение BaseDirs
80 Возвращает CachedBaseDirectories
```

<a id="sym-9313"></a>

## EnumerateProjectFiles

Source/Programs/Shared/EpicGames.Build/System/NativeProjectsBase.cs, строка 87 · method

```
EnumerateProjectFiles(ILogger Logger)
```

AST · строки 87–124

```
89 Если CachedProjectFiles == null
91   Под блокировкой — lock (LockObject)
93     Если CachedProjectFiles == null
95       Объявляет — HashSet<FileReference> ProjectFiles = [];
96       Перебор — foreach (DirectoryReference BaseDirectory in EnumerateBaseDirectories(Logger))
98         Если DirectoryLookupCache.DirectoryExists(BaseDirectory)
100           Перебор — foreach (DirectoryReference SubDirectory in DirectoryLookupCache.EnumerateDirectories(BaseDirectory))
103             Объявляет — string DirectoryName = SubDirectory.GetDirectoryName();
104             Если DirectoryName.StartsWith('.')
106               Переходит к следующей итерации — continue;
109             Перебор — foreach (FileReference File in DirectoryLookupCache.EnumerateFiles(SubDirectory))
111               Если File.HasExtension(".uproject")
113                 Вызывает ProjectFiles.Add(File)
119       Записывает в CachedProjectFiles значение ProjectFiles
123 Возвращает CachedProjectFiles
```

<a id="sym-9314"></a>

## FindRelativeFileReference

Source/Programs/Shared/EpicGames.Build/System/NativeProjectsBase.cs, строка 132 · method

```
FindRelativeFileReference(string File, ILogger Logger)
```

AST · строки 132–137

```
134 Возвращает EnumerateBaseDirectories(Logger) .Select(x => FileReference.Combine(x, File)) .FirstOrDefault(x => FileReference.Exists(x))
```

<a id="sym-9315"></a>

## FindRelativeDirectoryReference

Source/Programs/Shared/EpicGames.Build/System/NativeProjectsBase.cs, строка 145 · method

```
FindRelativeDirectoryReference(string Directory, ILogger Logger)
```

AST · строки 145–150

```
147 Возвращает EnumerateBaseDirectories(Logger) .Select(x => DirectoryReference.Combine(x, Directory)) .FirstOrDefault(x => DirectoryReference.Exists(x))
```

<a id="sym-9316"></a>

## FindProjectFile

Source/Programs/Shared/EpicGames.Build/System/NativeProjectsBase.cs, строка 158 · method

```
FindProjectFile(string Project, ILogger Logger)
```

AST · строки 158–178

```
161 Если File.Exists(Project)
163   Возвращает new FileReference(Project)
166 Если Path.IsPathFullyQualified(Project)
169   Возвращает null
172 Объявляет — string ProjectName = Path.GetFileNameWithoutExtension(Project);
175 Возвращает EnumerateProjectFiles(Logger).FirstOrDefault(x => String.Equals(x.GetFileNameWithoutExtension(), ProjectName, StringComparison.OrdinalIgnoreCase)) ?? FindRelativeFileReference(Project, Logger) ?? FindRelativeFileReference(Path.Combine(ProjectName, $"{ProjectName}.uproject"), Logger)
```

<a id="sym-9317"></a>

## IsNativeProject

Source/Programs/Shared/EpicGames.Build/System/NativeProjectsBase.cs, строка 186 · method

```
IsNativeProject(FileReference ProjectFile, ILogger Logger)
```

AST · строки 186–190

```
188 Вызывает EnumerateProjectFiles(Logger)
189 Возвращает CachedProjectFiles!.Contains(ProjectFile)
```

<a id="sym-9318"></a>

## ForEach

Source/Programs/Shared/EpicGames.Build/System/Parallel2.cs, строка 32 · method

```
ForEach(IEnumerable<TSource> source, Action<TSource> body, int helperCount = -1, bool useTasks = true)
```

AST · строки 32–119

```
34 Объявляет — using ManualResetEventSlim Handle = new(initialState: false, spinCount: 20);
36 Объявляет — ForEachContext<TSource> context = new() { Enumerator = source.GetEnumerator(), Handle = Handle };
38 Вложенное определение — void WorkerLoop()
88 Если helperCount == -1
90   Записывает в helperCount значение MaxHelperCount - 1
93 Если helperCount > 0 && source.TryGetNonEnumeratedCount(out int count)
95   Записывает в helperCount значение Math.Min(count, helperCount)
96   Если helperCount > 0
98     Операция — --helperCount
102 Цикл — for (int i = 0; i != helperCount; ++i)
104   Если useTasks
106     Вызывает Task.Run(WorkerLoop)
109   Иначе
110     Вызывает (new Thread(WorkerLoop)).Start()
114 Вызывает WorkerLoop()
116 Вызывает context.Handle.Wait()
118 Вызывает context.Exception?.Throw()
```

<a id="sym-9319"></a>

## For

Source/Programs/Shared/EpicGames.Build/System/Parallel2.cs, строка 129 · method

```
For(int from, int to, Action<int> body, int helperCount = -1, bool useTasks = true)
```

AST · строки 129–203

```
131 Объявляет — int distance = to - from;
132 Если distance <= 1
134   Если distance == 1
136     Вызывает body(from)
138   Завершает вызов без значения
141 Объявляет — using ManualResetEventSlim Handle = new(initialState: false, spinCount: 20);
143 Объявляет — ForContext context = new() { Handle = Handle, Index = from, End = to, Finished = from };
145 Вложенное определение — void WorkerLoop()
172 Если helperCount == -1
174   Записывает в helperCount значение MaxHelperCount - 1
177 Если helperCount > 0
179   Записывает в helperCount значение Math.Min(distance, helperCount)
180   Если helperCount > 0
182     Операция — --helperCount
186 Цикл — for (int i = 0; i != helperCount; ++i)
188   Если useTasks
190     Вызывает Task.Run(WorkerLoop)
193   Иначе
194     Вызывает (new Thread(WorkerLoop)).Start()
198 Вызывает WorkerLoop()
200 Вызывает context.Handle.Wait()
202 Вызывает context.Exception?.Throw()
```

<a id="sym-9320"></a>

## Enqueue

Source/Programs/Shared/EpicGames.Build/System/Parallel2.cs, строка 239 · method

```
Enqueue(Action body)
```

AST · строки 239–249

```
241 Если Volatile.Read(ref _accepting) == 0
243   Выбрасывает исключение — throw new Exception("Queue is closed");
246 Вызывает Interlocked.Increment(ref _outstanding)
247 Вызывает _queue.Enqueue(body)
248 Вызывает _available.Release()
```

<a id="sym-9321"></a>

## Drain

Source/Programs/Shared/EpicGames.Build/System/Parallel2.cs, строка 256 · method

```
Drain(int helperCount = -1, bool useTasks = true)
```

AST · строки 256–320

```
258 Если _queue.IsEmpty
260   Завершает вызов без значения
263 Записывает в _helperCount значение helperCount == -1 ? MaxHelperCount - 1 : helperCount
264 Записывает в _workerCount значение _helperCount + 1
266 Вложенное определение — void WorkerLoop()
305 Цикл — for (int i = 0; i != _helperCount; ++i)
307   Если useTasks
309     Вызывает Task.Run(WorkerLoop)
312   Иначе
313     Вызывает (new Thread(WorkerLoop)).Start()
317 Вызывает WorkerLoop()
319 Вызывает _exception?.Throw()
```

<a id="sym-9322"></a>

## Dispose

Source/Programs/Shared/EpicGames.Build/System/Parallel2.cs, строка 322 · method

```
Dispose()
```

AST · строки 322–330

```
326 Если _helperCount == 0
328   Вызывает _available.Dispose()
```

<a id="sym-9323"></a>

## FindAllRulesSourceFiles

Source/Programs/Shared/EpicGames.Build/System/Rules.cs, строка 50 · method

```
FindAllRulesSourceFiles(RulesFileType RulesFileType, List<DirectoryReference>? GameFolders, List<FileReference>? ForeignPlugins, List<DirectoryReference>? AdditionalSearchPaths, bool bIncludeEngine = true, bool bIncludeTempTargets = true)
```

AST · строки 50–122

```
52 Объявляет — List<DirectoryReference> Folders = [];
55 Если bIncludeEngine
57   Вызывает Folders.AddRange(Unreal.GetExtensionDirs(Unreal.EngineDirectory, "Source"))
63 Объявляет — List<DirectoryReference> RootFolders = [];
64 Если bIncludeEngine
66   Вызывает RootFolders.AddRange(Unreal.GetExtensionDirs(Unreal.EngineDirectory))
68 Если GameFolders != null
70   Вызывает RootFolders.AddRange(GameFolders.SelectMany(x => Unreal.GetExtensionDirs(x)))
74 Вызывает Parallel2.ForEach(RootFolders, (RootFolder) => { DirectoryReference PluginsFolder = DirectoryReference.Combine(RootFolder, "Plugins"); foreach (FileReference PluginFile in PluginsBase.EnumeratePlugins(PluginsFolder)) { lock (Folders) { Folders.Add(DirectoryReference.Combine(PluginFile.Directory, "Source")); Folders.Add(DirectoryReference.Combine(PluginFile.Directory, "Tests")); Folders.Add(DirectoryReference.Combine(PluginFile.Directory, "Build")); // this is to pick up plugin's C# automation projects } } })
89 Если ForeignPlugins != null
91   Перебор — foreach (FileReference ForeignPlugin in ForeignPlugins)
93     Вызывает Folders.Add(DirectoryReference.Combine(ForeignPlugin.Directory, "Source"))
98 Если GameFolders != null
100   Перебор — foreach (DirectoryReference GameFolder in GameFolders)
102     Вызывает Folders.AddRange(Unreal.GetExtensionDirs(GameFolder, "Source"))
104     Если bIncludeTempTargets
106       Объявляет — DirectoryReference GameIntermediateSourceFolder = DirectoryReference.Combine(GameFolder, "Intermediate", "Source");
107       Вызывает Folders.Add(GameIntermediateSourceFolder)
113 Если AdditionalSearchPaths != null
115   Вызывает Folders.AddRange(AdditionalSearchPaths.Where(x => x != null && DirectoryReference.Exists(x)))
118 Вызывает Populate(Folders)
119 Объявляет — List<FileReference> files = Get(Folders, RulesFileType);
120 Вызывает DistinctSortedList(files)
121 Возвращает files
```

<a id="sym-9324"></a>

## InvalidateRulesFileCache

Source/Programs/Shared/EpicGames.Build/System/Rules.cs, строка 128 · method

```
InvalidateRulesFileCache(string DirectoryPath)
```

AST · строки 128–142

```
130 Объявляет — DirectoryReference dirRef = new(DirectoryPath);
131 Под блокировкой — lock (Root)
133   Объявляет — Directory? dir = FindDirectory(dirRef, false);
134   Если dir != null
136     Записывает в dir.IsScanned значение false
137     Записывает в dir.Files значение null
138     Записывает в dir.SubDirectories значение null
141 Вызывает DirectoryLookupCache.InvalidateCachedDirectory(dirRef)
```

<a id="sym-9325"></a>

## FindDirectory

Source/Programs/Shared/EpicGames.Build/System/Rules.cs, строка 161 · method

```
FindDirectory(DirectoryReference dirRef, bool createIfNotFound)
```

AST · строки 161–182

```
163 Объявляет — string[] parts = dirRef.FullName.Split(Path.DirectorySeparatorChar);
165 Объявляет — Directory parentDir = Root;
166 Цикл — for (int i = 0; i != parts.Length; ++i)
168   Обновляет parentDir.SubDirectories операцией ??= с new(FileSystemReference.Comparer)
169   Если !parentDir.SubDirectories.TryGetValue(parts[i], out Directory? dir)
171     Если !createIfNotFound
173       Возвращает null
175     Записывает в dir значение new Directory()
176     Записывает в parentDir.SubDirectories[parts[i]] значение dir
178   Записывает в parentDir значение dir
181 Возвращает parentDir
```

<a id="sym-9326"></a>

## Populate

Source/Programs/Shared/EpicGames.Build/System/Rules.cs, строка 188 · method

```
Populate(IEnumerable<DirectoryReference> dirs)
```

AST · строки 188–223

```
190 Вызывает RootLock.EnterWriteLock()
191 Объявляет — ParallelQueue? queue = null;
192 Защищённый блок — try
194   Перебор — foreach (DirectoryReference dirRef in dirs)
196     Объявляет — Directory dir = FindDirectory(dirRef, true)!;
198     Если dir.IsScanned
200       Переходит к следующей итерации — continue;
203     Записывает в dir.IsScanned значение true
204     Обновляет queue операцией ??= с new()
206     Вызывает queue.Enqueue(() => { DirectoryItem dirItem = DirectoryItem.GetItemByDirectoryReference(dirRef); PopulateRecursively(dirItem, dir, queue); })
212   Вызывает queue?.Drain()
214   Обработчик исключения — catch (Exception)
216     Выбрасывает исключение — throw;
218 finally
220   Вызывает queue?.Dispose()
221   Вызывает RootLock.ExitWriteLock()
```

<a id="sym-9327"></a>

## Get

Source/Programs/Shared/EpicGames.Build/System/Rules.cs, строка 231 · method

```
Get(IEnumerable<DirectoryReference> dirs, RulesFileType type)
```

AST · строки 231–256

```
233 Вызывает RootLock.EnterReadLock()
234 Защищённый блок — try
236   Объявляет — List<FileReference> files = [];
237   Перебор — foreach (DirectoryReference dirRef in dirs)
239     Объявляет — Directory? dir = FindDirectory(dirRef, false);
240     Если dir != null
242       Вызывает GetRecursively(files, dir, type)
245   Вызывает files.Sort(static (A, B) => A.CompareTo(B))
246   Возвращает files
248   Обработчик исключения — catch (Exception)
250     Выбрасывает исключение — throw;
252 finally
254   Вызывает RootLock.ExitReadLock()
```

<a id="sym-9328"></a>

## DistinctSortedList

Source/Programs/Shared/EpicGames.Build/System/Rules.cs, строка 258 · method

```
DistinctSortedList(List<FileReference> files)
```

AST · строки 258–282

```
260 Если files.Count <= 1
262   Завершает вызов без значения
265 Объявляет — int write = 1;
266 Объявляет — FileReference prev = files[0];
268 Цикл — for (int i = 1; i < files.Count; i++)
270   Объявляет — FileReference x = files[i];
271   Если x != prev
273     Записывает в files[write++] значение x
274     Записывает в prev значение x
278 Если write < files.Count
280   Вызывает files.RemoveRange(write, files.Count - write)
```

<a id="sym-9329"></a>

## GetRecursively

Source/Programs/Shared/EpicGames.Build/System/Rules.cs, строка 284 · method

```
GetRecursively(List<FileReference> outFiles, Directory dir, RulesFileType type)
```

AST · строки 284–316

```
286 Если dir.Files != null
288   Если type == RulesFileType.Module
290     Вызывает outFiles.AddRange(dir.Files.ModuleRules)
292   Иначе
292     Если type == RulesFileType.Target
294       Вызывает outFiles.AddRange(dir.Files.TargetRules)
296     Иначе
296       Если type == RulesFileType.AutomationModule
298         Вызывает outFiles.AddRange(dir.Files.AutomationModules)
300       Иначе
300         Если type == RulesFileType.UbtPlugin
302           Вызывает outFiles.AddRange(dir.Files.UbtPlugins)
305         Иначе
306           Выбрасывает исключение — throw new Exception($"Unhandled rules type: {type}");
309 Если dir.SubDirectories != null
311   Перебор — foreach (KeyValuePair<string, Directory> kv in dir.SubDirectories)
313     Вызывает GetRecursively(outFiles, kv.Value, type)
```

<a id="sym-9330"></a>

## PopulateRecursively

Source/Programs/Shared/EpicGames.Build/System/Rules.cs, строка 318 · method

```
PopulateRecursively(DirectoryItem dirItem, Directory dir, ParallelQueue queue)
```

AST · строки 318–425

```
320 Объявляет — bool bSearchSubFolders = true;
321 Объявляет — bool bIsPlugin = false;
322 Объявляет — bool bIsCsProj = false;
324 Перебор — foreach (FileItem File in dirItem.EnumerateFiles())
326   Если File.HasExtension(".build.cs")
328     Обновляет dir.Files операцией ??= с new()
329     Вызывает dir.Files.ModuleRules.Add(File.Location)
330     Записывает в bSearchSubFolders значение false
332   Иначе
332     Если File.HasExtension(".target.cs")
334       Обновляет dir.Files операцией ??= с new()
335       Вызывает dir.Files.TargetRules.Add(File.Location)
337     Иначе
337       Если File.HasExtension(".automation.csproj")
339         Обновляет dir.Files операцией ??= с new()
340         Вызывает dir.Files.AutomationModules.Add(File.Location)
341         Записывает в bSearchSubFolders значение false
343       Иначе
343         Если File.HasExtension(".ubtplugin.csproj")
345           Обновляет dir.Files операцией ??= с new()
346           Вызывает dir.Files.UbtPlugins.Add(File.Location)
347           Записывает в bSearchSubFolders значение false
349         Иначе
349           Если File.HasExtension(".uplugin")
351             Записывает в bIsPlugin значение true
352             Записывает в bSearchSubFolders значение false
354           Иначе
354             Если File.HasExtension(".csproj")
356               Записывает в bIsCsProj значение true
358             Иначе
358               Если File.Name == ".ubtignore"
360                 Записывает в bSearchSubFolders значение false
364 Объявляет — bool checkExisting = dir.SubDirectories != null;
366 Вложенное определение — void QueueSubDir(DirectoryItem subDirItem)
386 Если bIsPlugin
388   Если dirItem.TryGetDirectory("Source", out DirectoryItem? sourceDirItem)
390     Вызывает QueueSubDir(sourceDirItem)
392   Если dirItem.TryGetDirectory("Build", out DirectoryItem? buildDirItem)
394     Вызывает QueueSubDir(buildDirItem)
399 Если !bSearchSubFolders
401   Завершает вызов без значения
404 Перебор — foreach (DirectoryItem subDirectory in dirItem.EnumerateDirectories())
406   Если bIsCsProj
408     Если subDirectory.Name == "bin" || subDirectory.Name == "obj"
410       Переходит к следующей итерации — continue;
413   Иначе
413     Если subDirectory.Name.StartsWith("__External", StringComparison.Ordinal)
416       Переходит к следующей итерации — continue;
423   Вызывает QueueSubDir(subDirectory)
```

<a id="sym-9331"></a>

## Finish

Source/Programs/Shared/EpicGames.Build/System/Timeline.cs, строка 18 · method

```
Finish()
```

Явное объявление · строки 18–18

```
18 Объявляет член интерфейса ITimelineEvent. Метод завершается точкой с запятой. Для вызова используется реализация соответствующего типа.
```

<a id="sym-9332"></a>

## Event

Source/Programs/Shared/EpicGames.Build/System/Timeline.cs, строка 72 · method

```
Event(string Name, TimeSpan StartTime, TimeSpan? FinishTime = null, ILogger? Logger = null, LogLevel? Verbosity = null)
```

Границы Ctags · строки 72–85

```
74 Записывает в this.Name значение Name
75 Записывает в this.StartTime значение StartTime
76 Записывает в this.FinishTime значение FinishTime
77 Записывает в this.Logger значение Logger
78 Записывает в this.Verbosity значение Verbosity
79 Записывает в Span значение TraceSpan.Create(Name)
81 Если OnEventBegin != null
83   Записывает в Id значение OnEventBegin.Invoke(Name)
```

<a id="sym-9333"></a>

## Finish

Source/Programs/Shared/EpicGames.Build/System/Timeline.cs, строка 90 · method

```
Finish()
```

AST · строки 90–107

```
92 Если !FinishTime.HasValue
94   Если Id != 0 && OnEventEnd != null
96     Вызывает OnEventEnd.Invoke(Id)
99   Записывает в FinishTime значение Stopwatch.Elapsed
100   Если Logger != null && Verbosity != null
102     Объявляет — double Duration = ((TimeSpan)FinishTime - StartTime).TotalSeconds;
103     Вызывает Logger.Log((LogLevel)Verbosity, "{Name} took {Duration:0.00}s", Name, Duration)
106 Вызывает Span.Dispose()
```

<a id="sym-9334"></a>

## Dispose

Source/Programs/Shared/EpicGames.Build/System/Timeline.cs, строка 112 · method

```
Dispose()
```

AST · строки 112–115

```
114 Вызывает Finish()
```

<a id="sym-9335"></a>

## Start

Source/Programs/Shared/EpicGames.Build/System/Timeline.cs, строка 139 · method

```
Start()
```

AST · строки 139–142

```
141 Вызывает Stopwatch.Restart()
```

<a id="sym-9336"></a>

## Stop

Source/Programs/Shared/EpicGames.Build/System/Timeline.cs, строка 147 · method

```
Stop()
```

AST · строки 147–150

```
149 Вызывает Stopwatch.Stop()
```

<a id="sym-9337"></a>

## AddEvent

Source/Programs/Shared/EpicGames.Build/System/Timeline.cs, строка 156 · method

```
AddEvent(string Name)
```

AST · строки 156–163

```
158 Объявляет — TimeSpan Time = Stopwatch.Elapsed;
159 Под блокировкой — lock (Events)
161   Вызывает Events.Add(new Event(Name, Time, Time))
```

<a id="sym-9338"></a>

## ScopeEvent

Source/Programs/Shared/EpicGames.Build/System/Timeline.cs, строка 170 · method

```
ScopeEvent(string Name)
```

AST · строки 170–178

```
172 Объявляет — Event Event = new(Name, Stopwatch.Elapsed, null);
173 Под блокировкой — lock (Events)
175   Вызывает Events.Add(Event)
177 Возвращает Event
```

<a id="sym-9339"></a>

## ScopeEvent

Source/Programs/Shared/EpicGames.Build/System/Timeline.cs, строка 188 · method

```
ScopeEvent(string Name, ILogger Logger, LogLevel Verbosity = LogLevel.Information)
```

AST · строки 188–196

```
190 Объявляет — Event Event = new(Name, Stopwatch.Elapsed, null, Logger, Verbosity);
191 Под блокировкой — lock (Events)
193   Вызывает Events.Add(Event)
195 Возвращает Event
```

<a id="sym-9340"></a>

## UpdateLastEventTime

Source/Programs/Shared/EpicGames.Build/System/Timeline.cs, строка 290 · method

```
UpdateLastEventTime(ref TimeSpan LastTime, TimeSpan NewTime, TimeSpan MaxUnknownTime, List<Event> OuterEvents, LogLevel Verbosity, ILogger Logger)
```

AST · строки 290–298

```
292 Объявляет — const string UnknownEvent = "<unknown>";
293 Если NewTime - LastTime > MaxUnknownTime
295   Вызывает Print(LastTime, NewTime, null, UnknownEvent, OuterEvents, Verbosity, Logger)
297 Записывает в LastTime значение NewTime
```

<a id="sym-9341"></a>

## Print

Source/Programs/Shared/EpicGames.Build/System/Timeline.cs, строка 310 · method

```
Print(TimeSpan StartTime, TimeSpan? FinishTime, TimeSpan? MinKnownTime, string Label, List<Event> OuterEvents, LogLevel Verbosity, ILogger Logger)
```

AST · строки 310–338

```
312 Объявляет — StringBuilder Prefix = new();
314 Цикл — for (int Idx = 0; Idx < OuterEvents.Count - 1; Idx++)
316   Вызывает Prefix.AppendFormat(" {0,7}          ", FormatTime(StartTime - OuterEvents[Idx].StartTime))
319 Вызывает Prefix.AppendFormat("[{0,7}]", FormatTime(StartTime - OuterEvents[^1].StartTime))
321 Объявляет — bool UseDebugVerbosity = MinKnownTime != null;
322 Если !FinishTime.HasValue
324   Вызывает Prefix.AppendFormat("{0,8}", "???")
326 Иначе
326   Если FinishTime.Value == StartTime
328     Вызывает Prefix.Append(" ------ ")
331   Иначе
332     Вызывает Prefix.AppendFormat("{0,8}", "+" + FormatTime(FinishTime.Value - StartTime))
333     Обновляет UseDebugVerbosity операцией &= с (FinishTime.Value - StartTime) < MinKnownTime
336 Объявляет — LogLevel PrintVerbosity = UseDebugVerbosity && Verbosity > LogLevel.Debug ? LogLevel.Debug : Verbosity;
337 Вызывает Logger.Log(PrintVerbosity, "{Prefix} {Label}", Prefix.ToString(), Label)
```

<a id="sym-9342"></a>

## FormatTime

Source/Programs/Shared/EpicGames.Build/System/Timeline.cs, строка 345 · method

```
FormatTime(TimeSpan Time)
```

AST · строки 345–349

```
347 Объявляет — int TotalMilliseconds = (int)Time.TotalMilliseconds;
348 Возвращает String.Format("{0}.{1:000}", TotalMilliseconds / 1000, TotalMilliseconds % 1000)
```

<a id="sym-9343"></a>

## Dispose

Source/Programs/Shared/EpicGames.Build/System/Timeline.cs, строка 376 · method

```
Dispose()
```

AST · строки 376–380

```
378 Обновляет Timeline.OnEventBegin операцией -= с _begin
379 Обновляет Timeline.OnEventEnd операцией -= с _end
```

<a id="sym-9344"></a>

## FindRootDirectory

Source/Programs/Shared/EpicGames.Build/Unreal.cs, строка 17 · method

```
FindRootDirectory()
```

AST · строки 17–98

```
19 Если LocationOverride.RootDirectory != null
21   Возвращает DirectoryReference.FindCorrectCase(LocationOverride.RootDirectory)
24 Объявляет — string? overrideArg = Environment.GetCommandLineArgs().FirstOrDefault(x => x?.StartsWith("-rootdirectory=", StringComparison.OrdinalIgnoreCase) ?? false, null);
25 Если overrideArg != null
27   Объявляет — string[] parts = overrideArg.Split('=', 2);
28   Возвращает new(Path.GetFullPath(parts[1]))
35 Объявляет — string assemblyLocation = Assembly.GetEntryAssembly()!.GetOriginalLocation();
37 Объявляет — DirectoryReference? foundRootDirectory = DirectoryReference.FindCorrectCase(DirectoryReference.FromString(assemblyLocation)!);
40 Цикл с условием — while (foundRootDirectory != null)
42   Если String.Equals("DotNET", foundRootDirectory.GetDirectoryName(), StringComparison.OrdinalIgnoreCase)
44     Записывает в foundRootDirectory значение foundRootDirectory.ParentDirectory
45     Если foundRootDirectory != null && String.Equals("Binaries", foundRootDirectory.GetDirectoryName(), StringComparison.OrdinalIgnoreCase)
47       Записывает в foundRootDirectory значение foundRootDirectory.ParentDirectory
48       Если foundRootDirectory != null && String.Equals("Engine", foundRootDirectory.GetDirectoryName(), StringComparison.OrdinalIgnoreCase)
50         Записывает в foundRootDirectory значение foundRootDirectory.ParentDirectory
51         Выходит из ближайшего цикла или switch — break;
53       Переходит к следующей итерации — continue;
55     Переходит к следующей итерации — continue;
57   Записывает в foundRootDirectory значение foundRootDirectory.ParentDirectory
61 Если foundRootDirectory == null
63   Записывает в foundRootDirectory значение DirectoryReference.FindCorrectCase(DirectoryReference.FromString(assemblyLocation)!)
64   Цикл с условием — while (foundRootDirectory != null)
66     Если String.Equals("Programs", foundRootDirectory.GetDirectoryName(), StringComparison.OrdinalIgnoreCase)
68       Записывает в foundRootDirectory значение foundRootDirectory.ParentDirectory
69       Если foundRootDirectory != null && String.Equals("Source", foundRootDirectory.GetDirectoryName(), StringComparison.OrdinalIgnoreCase)
71         Записывает в foundRootDirectory значение foundRootDirectory.ParentDirectory
72         Если foundRootDirectory != null && String.Equals("Engine", foundRootDirectory.GetDirectoryName(), StringComparison.OrdinalIgnoreCase)
74           Записывает в foundRootDirectory значение foundRootDirectory.ParentDirectory
75           Выходит из ближайшего цикла или switch — break;
77         Переходит к следующей итерации — continue;
79       Переходит к следующей итерации — continue;
81     Записывает в foundRootDirectory значение foundRootDirectory.ParentDirectory
85 Если foundRootDirectory == null
87   Выбрасывает исключение — throw new Exception($"This code requires that applications using it are launched from a path containing \"Engine/Binaries/DotNET\" or \"Engine/Source/Programs\". This application was launched from {Path.GetDirectoryName(assemblyLocation)}");
91 Объявляет — FileReference expectedExistingFile = FileReference.Combine(foundRootDirectory, "Engine", "Build", "Build.version");
92 Если !FileReference.Exists(expectedExistingFile)
94   Выбрасывает исключение — throw new Exception($"Expected file \"Engine/Build/Build.version\" was not found at {expectedExistingFile.FullName}");
97 Возвращает foundRootDirectory
```

<a id="sym-9345"></a>

## FindUnrealBuildToolDll

Source/Programs/Shared/EpicGames.Build/Unreal.cs, строка 100 · method

```
FindUnrealBuildToolDll()
```

AST · строки 100–120

```
103 Объявляет — FileReference? entryDll = FileReference.FromString(Assembly.GetEntryAssembly()?.GetOriginalLocation());
104 Если entryDll?.GetFileName().Equals("UnrealBuildTool.dll", StringComparison.OrdinalIgnoreCase) == true
106   Возвращает FileReference.FindCorrectCase(entryDll)
110 Объявляет — FileReference unrealBuildToolDllPath = FileReference.Combine(EngineDirectory, "Binaries", "DotNET", "UnrealBuildTool", "UnrealBuildTool.dll");
112 Записывает в unrealBuildToolDllPath значение FileReference.FindCorrectCase(unrealBuildToolDllPath)
114 Если !FileReference.Exists(unrealBuildToolDllPath)
116   Выбрасывает исключение — throw new Exception($"Unable to find UnrealBuildTool.dll in the expected location at {unrealBuildToolDllPath.FullName}");
119 Возвращает unrealBuildToolDllPath
```

<a id="sym-9346"></a>

## FindRelativeDotnetDirectory

Source/Programs/Shared/EpicGames.Build/Unreal.cs, строка 124 · method

```
FindRelativeDotnetDirectory(RuntimePlatform.Type hostPlatform)
```

AST · строки 124–145

```
126 Объявляет — string platform;
127 Объявляет — string architecture;
129 Выбор ветви — switch (hostPlatform)
130   Операция — { case RuntimePlatform.Type.Linux: platform = "linux"; break; case RuntimePlatform.Type.Mac: platform = "mac"; break; case RuntimePlatform.Type.Windows: platform = "win"; break; default: throw new PlatformNotSupportedException($"Unsupported host platform {hostPlatform}"); }
137 Выбор ветви — switch (RuntimeInformation.ProcessArchitecture)
138   Операция — { case Architecture.Arm64: architecture = "arm64"; break; case Architecture.X64: architecture = "x64"; break; default: throw new PlatformNotSupportedException($"Unsupported host architecture {hostPlatform} {RuntimeInformation.ProcessArchitecture}"); }
144 Возвращает Path.Combine("Binaries", "ThirdParty", "DotNet", DotnetVersionDirectory, $"{platform}-{architecture}")
```

<a id="sym-9347"></a>

## FindRelativeDotnetDirectory

Source/Programs/Shared/EpicGames.Build/Unreal.cs, строка 147 · method

```
FindRelativeDotnetDirectory()
```

AST · строки 147–147

```
147 Результат выражения — FindRelativeDotnetDirectory(RuntimePlatform.Current)
```

<a id="sym-9348"></a>

## GetDotnetFileVersion

Source/Programs/Shared/EpicGames.Build/Unreal.cs, строка 149 · method

```
GetDotnetFileVersion()
```

AST · строки 149–157

```
151 Если !FileReference.Exists(DotnetPath)
153   Выбрасывает исключение — throw new FileNotFoundException("Unable to query FileVersion", DotnetPath.FullName);
155 Объявляет — FileVersionInfo versionInfo = FileVersionInfo.GetVersionInfo(DotnetPath.FullName);
156 Возвращает new Version(versionInfo.FileMajorPart, versionInfo.FileMinorPart, versionInfo.FileBuildPart)
```

<a id="sym-9349"></a>

## FindDotnetDirectory

Source/Programs/Shared/EpicGames.Build/Unreal.cs, строка 166 · method

```
FindDotnetDirectory()
```

AST · строки 166–166

```
166 Результат выражения — DirectoryReference.Combine(EngineDirectory, RelativeDotnetDirectory)
```

<a id="sym-9350"></a>

## IsBuildMachine

Source/Programs/Shared/EpicGames.Build/Unreal.cs, строка 250 · method

```
IsBuildMachine()
```

AST · строки 250–250

```
250 Результат выражения — s_isBuildMachine.Value
```

<a id="sym-9351"></a>

## IsEngineInstalled

Source/Programs/Shared/EpicGames.Build/Unreal.cs, строка 257 · method

```
IsEngineInstalled()
```

AST · строки 257–257

```
257 Результат выражения — s_isEngineInstalled.Value
```

<a id="sym-9352"></a>

## IsProjectInstalled

Source/Programs/Shared/EpicGames.Build/Unreal.cs, строка 289 · method

```
IsProjectInstalled()
```

AST · строки 289–289

```
289 Результат выражения — s_installedProjectFile.Value != null
```

<a id="sym-9353"></a>

## GetInstalledProjectFile

Source/Programs/Shared/EpicGames.Build/Unreal.cs, строка 295 · method

```
GetInstalledProjectFile()
```

AST · строки 295–295

```
295 Результат выражения — s_installedProjectFile.Value
```

<a id="sym-9354"></a>

## IsFileInstalled

Source/Programs/Shared/EpicGames.Build/Unreal.cs, строка 302 · method

```
IsFileInstalled(FileReference file)
```

AST · строки 302–313

```
304 Если IsEngineInstalled() && file.IsUnderDirectory(EngineDirectory)
306   Возвращает true
308 Если IsProjectInstalled() && file.IsUnderDirectory(s_installedProjectFile.Value!.Directory)
310   Возвращает true
312 Возвращает false
```

<a id="sym-9355"></a>

## FindOriginalCompilationRootDirectory

Source/Programs/Shared/EpicGames.Build/Unreal.cs, строка 315 · method

```
FindOriginalCompilationRootDirectory()
```

AST · строки 315–347

```
317 Если IsEngineInstalled()
320   Объявляет — DirectoryReference buildRules = DirectoryReference.Combine(EngineDirectory, "Intermediate", "Build", "BuildRules");
321   Объявляет — FileReference? rulesManifest = DirectoryReference.EnumerateFiles(buildRules, "*RulesManifest.json").FirstOrDefault();
322   Если rulesManifest != null
324     Объявляет — JsonObject manifest = JsonObject.Read(rulesManifest);
325     Если manifest.TryGetStringArrayField("SourceFiles", out string[]? sourceFiles)
327       Объявляет — FileReference? sourceFile = FileReference.FromString(sourceFiles.FirstOrDefault());
328       Если sourceFile != null && !sourceFile.IsUnderDirectory(EngineDirectory)
331         Объявляет — DirectoryReference? directory = sourceFile.Directory;
332         Цикл с условием — while (directory != null && !directory.IsRootDirectory())
334           Если directory.GetDirectoryName() == "Engine" && directory.ParentDirectory != null
336             Возвращает directory.ParentDirectory
339           Записывает в directory значение directory.ParentDirectory
346 Возвращает RootDirectory
```

<a id="sym-9356"></a>

## DataDrivenPlatformInfoIniIsPresent

Source/Programs/Shared/EpicGames.Build/Unreal.cs, строка 392 · method

```
DataDrivenPlatformInfoIniIsPresent(string platformName)
```

AST · строки 392–392

```
392 Результат выражения — s_iniPresentForPlatform.Value.Contains(platformName)
```

<a id="sym-9357"></a>

## GetExtensionDirs

Source/Programs/Shared/EpicGames.Build/Unreal.cs, строка 405 · method

```
GetExtensionDirs(DirectoryReference baseDir, bool bIncludePlatformDirectories = true, bool bIncludeRestrictedDirectories = true, bool bIncludeBaseDirectory = true)
```

AST · строки 405–456

```
407 Объявляет — (List<DirectoryReference>, List<DirectoryReference>) cachedDirs = s_cachedExtensionDirectories.GetOrAdd(baseDir, new Lazy<(List<DirectoryReference>, List<DirectoryReference>)>(() => { (List<DirectoryReference>, List<DirectoryReference>) newCachedDirs = new([], []); DirectoryItem baseDirItem = DirectoryItem.GetItemByDirectoryReference(baseDir); if (baseDirItem.TryGetDirectory("Platforms", out DirectoryItem? platformExtensionBaseDir)) { newCachedDirs.Item1.AddRange(platformExtensionBaseDir.EnumerateDirectories().Select(d => d.Location)); } if (baseDirItem.TryGetDirectory("Restricted", out DirectoryItem? restrictedBaseDir)) { IEnumerable<DirectoryItem> restrictedDirs = restrictedBaseDir.EnumerateDirectories(); newCachedDirs.Item2.AddRange(restrictedDirs.Select(d => d.Location)); // also look for nested platforms in the restricted foreach (DirectoryItem restrictedDir in restrictedDirs) { if (restrictedDir.TryGetDirectory("Platforms", out DirectoryItem? restrictedPlatformExtensionBaseDir)) { newCachedDirs.Item1.AddRange(restrictedPlatformExtensionBaseDir.EnumerateDirectories().Select(d => d.Location)); } } } // remove any platform directories in non-engine locations if the engine doesn't have the platform 
				if (baseDir != EngineDirectory && newCachedDirs.Item1.Count > 0)
				{
					// if the DDPI.ini file doesn't exist, we haven't synced the platform, so just skip this directory newCachedDirs.Item1.RemoveAll(x => !DataDrivenPlatformInfoIniIsPresent(x.GetDirectoryName())); } return newCachedDirs; })).Value;
442 Объявляет — List<DirectoryReference> extensionDirs = [];
443 Если bIncludeBaseDirectory
445   Вызывает extensionDirs.Add(baseDir)
447 Если bIncludePlatformDirectories
449   Вызывает extensionDirs.AddRange(cachedDirs.Item1)
451 Если bIncludeRestrictedDirectories
453   Вызывает extensionDirs.AddRange(cachedDirs.Item2)
455 Возвращает extensionDirs
```

<a id="sym-9358"></a>

## GetExtensionDirs

Source/Programs/Shared/EpicGames.Build/Unreal.cs, строка 467 · method

```
GetExtensionDirs(DirectoryReference baseDir, string subDir, bool bIncludePlatformDirectories = true, bool bIncludeRestrictedDirectories = true, bool bIncludeBaseDirectory = true)
```

AST · строки 467–472

```
469 Возвращает [.. GetExtensionDirs(baseDir, bIncludePlatformDirectories, bIncludeRestrictedDirectories, bIncludeBaseDirectory) .Select(x => DirectoryReference.Combine(x, subDir)) .Where(DirectoryReference.Exists)]
```

<a id="sym-9359"></a>

## GetApplicationSettingDirectory

Source/Programs/Shared/EpicGames.Build/Unreal.cs, строка 477 · method

```
GetApplicationSettingDirectory()
```

AST · строки 477–480

```
477 Результат выражения — OperatingSystem.IsMacOS() || OperatingSystem.IsLinux() ? new DirectoryReference(Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.ApplicationData), "Epic")) : new DirectoryReference(Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.CommonApplicationData), "Epic"))
```

<a id="sym-9360"></a>

## GetUserSettingDirectory

Source/Programs/Shared/EpicGames.Build/Unreal.cs, строка 485 · method

```
GetUserSettingDirectory()
```

AST · строки 485–510

```
487 Если OperatingSystem.IsMacOS() || OperatingSystem.IsLinux()
490   Возвращает GetApplicationSettingDirectory()
493 Иначе
495   Объявляет — List<Environment.SpecialFolder> dataFolders = [ Environment.SpecialFolder.LocalApplicationData, Environment.SpecialFolder.CommonApplicationData ];
499   Перебор — foreach (Environment.SpecialFolder dataFolder in dataFolders)
501     Объявляет — string directoryName = Environment.GetFolderPath(dataFolder);
502     Если !String.IsNullOrEmpty(directoryName)
504       Возвращает new(directoryName)
509 Возвращает DirectoryReference.Combine(EngineDirectory, "Saved")
```

<a id="sym-9361"></a>

## GetUserDirectory

Source/Programs/Shared/EpicGames.Build/Unreal.cs, строка 515 · method

```
GetUserDirectory()
```

AST · строки 515–526

```
518 Объявляет — string personalFolder = Environment.GetFolderPath(Environment.SpecialFolder.Personal);
519 Если !String.IsNullOrEmpty(personalFolder)
521   Возвращает OperatingSystem.IsMacOS() || OperatingSystem.IsLinux() ? new(Path.Combine(personalFolder, "Documents")) : new(personalFolder)
525 Возвращает null
```

<a id="sym-9362"></a>

## UpdateVersionFiles

Source/Programs/Shared/EpicGames.BuildGraph.Tests/GraphTests.cs, строка 14 · method

```
UpdateVersionFiles()
```

AST · строки 14–14

```
14 Результат выражения — Task.CompletedTask
```

<a id="sym-9363"></a>

## CompileShooterGameWin64

Source/Programs/Shared/EpicGames.BuildGraph.Tests/GraphTests.cs, строка 15 · method

```
CompileShooterGameWin64()
```

AST · строки 15–15

```
15 Результат выражения — Task.CompletedTask
```

<a id="sym-9364"></a>

## CookShooterGameWin64

Source/Programs/Shared/EpicGames.BuildGraph.Tests/GraphTests.cs, строка 16 · method

```
CookShooterGameWin64()
```

AST · строки 16–16

```
16 Результат выражения — Task.CompletedTask
```

<a id="sym-9365"></a>

## PackageShooterGameWin64

Source/Programs/Shared/EpicGames.BuildGraph.Tests/GraphTests.cs, строка 17 · method

```
PackageShooterGameWin64()
```

AST · строки 17–17

```
17 Результат выражения — Task.CompletedTask
```

<a id="sym-9366"></a>

## Evaluate

Source/Programs/Shared/EpicGames.BuildGraph.Tests/GraphTests.cs, строка 19 · method

```
Evaluate(BgExpr expr)
```

AST · строки 19–24

```
21 Записывает в (byte[] data, BgThunkDef[] methods) значение BgCompiler.Compile(expr)
22 Объявляет — BgInterpreter interpreter = new(data, methods, new Dictionary<string, string>());
23 Возвращает interpreter.Evaluate()
```

<a id="sym-9367"></a>

## NodeTest

Source/Programs/Shared/EpicGames.BuildGraph.Tests/GraphTests.cs, строка 27 · method

```
NodeTest()
```

AST · строки 27–53

```
29 Объявляет — BgAgent agent = new("name", "type");
30 Объявляет — BgNode nodeSpec1 = agent.AddNode(x => UpdateVersionFiles());
32 Объявляет — BgNode nodeSpec2 = agent.AddNode(x => CompileShooterGameWin64()).Requires(nodeSpec1);
34 Объявляет — BgNode nodeSpec3 = agent.AddNode(x => CookShooterGameWin64()).Requires(BgList<BgFileSet>.Create(nodeSpec2.DefaultOutput));
36 Объявляет — BgNodeDef node3 = ((BgObjectDef)Evaluate(nodeSpec3)).Deserialize<BgNodeExpressionDef>();
37 Вызывает Assert.AreEqual("Cook Shooter Game Win64", node3.Name)
38 Вызывает Assert.AreEqual(2, node3.InputDependencies.Count)
39 Вызывает Assert.AreEqual(1, node3.Inputs.Count)
40 Вызывает Assert.AreEqual(0, node3.OptionalInputs.Count)
42 Объявляет — BgNodeDef node2 = node3.Inputs[0].ProducingNode;
43 Вызывает Assert.AreEqual("Compile Shooter Game Win64", node2.Name)
44 Вызывает Assert.AreEqual(1, node2.InputDependencies.Count)
45 Вызывает Assert.AreEqual(1, node2.Inputs.Count)
46 Вызывает Assert.AreEqual(0, node2.OptionalInputs.Count)
48 Объявляет — BgNodeDef node1 = node2.Inputs[0].ProducingNode;
49 Вызывает Assert.AreEqual("Update Version Files", node1.Name)
50 Вызывает Assert.AreEqual(0, node1.InputDependencies.Count)
51 Вызывает Assert.AreEqual(0, node1.Inputs.Count)
52 Вызывает Assert.AreEqual(0, node1.OptionalInputs.Count)
```

<a id="sym-9368"></a>

## NodeWithOptionalRequiresTest

Source/Programs/Shared/EpicGames.BuildGraph.Tests/GraphTests.cs, строка 56 · method

```
NodeWithOptionalRequiresTest()
```

AST · строки 56–82

```
58 Объявляет — BgAgent agent = new("name", "type");
59 Объявляет — BgNode nodeSpec1 = agent.AddNode(x => UpdateVersionFiles());
61 Объявляет — BgNode nodeSpec2 = agent.AddNode(x => CompileShooterGameWin64()).OptionalRequires(nodeSpec1);
63 Объявляет — BgNode nodeSpec3 = agent.AddNode(x => CookShooterGameWin64()).OptionalRequires(BgList<BgFileSet>.Create(nodeSpec2.DefaultOutput));
65 Объявляет — BgNodeDef node3 = ((BgObjectDef)Evaluate(nodeSpec3)).Deserialize<BgNodeExpressionDef>();
66 Вызывает Assert.AreEqual("Cook Shooter Game Win64", node3.Name)
67 Вызывает Assert.AreEqual(0, node3.InputDependencies.Count)
68 Вызывает Assert.AreEqual(0, node3.Inputs.Count)
69 Вызывает Assert.AreEqual(1, node3.OptionalInputs.Count)
71 Объявляет — BgNodeDef node2 = node3.OptionalInputs[0].ProducingNode;
72 Вызывает Assert.AreEqual("Compile Shooter Game Win64", node2.Name)
73 Вызывает Assert.AreEqual(0, node2.InputDependencies.Count)
74 Вызывает Assert.AreEqual(0, node2.Inputs.Count)
75 Вызывает Assert.AreEqual(1, node2.OptionalInputs.Count)
77 Объявляет — BgNodeDef node1 = node2.OptionalInputs[0].ProducingNode;
78 Вызывает Assert.AreEqual("Update Version Files", node1.Name)
79 Вызывает Assert.AreEqual(0, node1.InputDependencies.Count)
80 Вызывает Assert.AreEqual(0, node1.Inputs.Count)
81 Вызывает Assert.AreEqual(0, node1.OptionalInputs.Count)
```

<a id="sym-9369"></a>

## NodeWithRequiresAndOptionalRequiresTest

Source/Programs/Shared/EpicGames.BuildGraph.Tests/GraphTests.cs, строка 85 · method

```
NodeWithRequiresAndOptionalRequiresTest()
```

AST · строки 85–121

```
87 Объявляет — BgAgent agent = new("name", "type");
88 Объявляет — BgNode nodeSpec1 = agent.AddNode(x => UpdateVersionFiles());
90 Объявляет — BgNode nodeSpec2 = agent.AddNode(x => CompileShooterGameWin64()).Requires(nodeSpec1);
92 Объявляет — BgNode nodeSpec3 = agent.AddNode(x => CookShooterGameWin64()).Requires(nodeSpec1);
94 Объявляет — BgNode nodeSpec4 = agent.AddNode(x => PackageShooterGameWin64()). Requires(BgList<BgFileSet>.Create(nodeSpec2.DefaultOutput)). OptionalRequires(BgList<BgFileSet>.Create(nodeSpec3.DefaultOutput));
98 Объявляет — BgNodeDef node4 = ((BgObjectDef)Evaluate(nodeSpec4)).Deserialize<BgNodeExpressionDef>();
99 Вызывает Assert.AreEqual("Package Shooter Game Win64", node4.Name)
100 Вызывает Assert.AreEqual(2, node4.InputDependencies.Count)
101 Вызывает Assert.AreEqual(1, node4.Inputs.Count)
102 Вызывает Assert.AreEqual(1, node4.OptionalInputs.Count)
104 Объявляет — BgNodeDef node3 = node4.OptionalInputs[0].ProducingNode;
105 Вызывает Assert.AreEqual("Cook Shooter Game Win64", node3.Name)
106 Вызывает Assert.AreEqual(1, node3.InputDependencies.Count)
107 Вызывает Assert.AreEqual(1, node3.Inputs.Count)
108 Вызывает Assert.AreEqual(0, node3.OptionalInputs.Count)
110 Объявляет — BgNodeDef node2 = node4.Inputs[0].ProducingNode;
111 Вызывает Assert.AreEqual("Compile Shooter Game Win64", node2.Name)
112 Вызывает Assert.AreEqual(1, node2.InputDependencies.Count)
113 Вызывает Assert.AreEqual(1, node2.Inputs.Count)
114 Вызывает Assert.AreEqual(0, node2.OptionalInputs.Count)
116 Объявляет — BgNodeDef node1 = node2.Inputs[0].ProducingNode;
117 Вызывает Assert.AreEqual("Update Version Files", node1.Name)
118 Вызывает Assert.AreEqual(0, node1.InputDependencies.Count)
119 Вызывает Assert.AreEqual(0, node1.Inputs.Count)
120 Вызывает Assert.AreEqual(0, node1.OptionalInputs.Count)
```

<a id="sym-9370"></a>

## OptionalRequiresChainsThruRequiredDependenciesTest

Source/Programs/Shared/EpicGames.BuildGraph.Tests/GraphTests.cs, строка 124 · method

```
OptionalRequiresChainsThruRequiredDependenciesTest()
```

AST · строки 124–146

```
126 Объявляет — BgAgent agent = new("name", "type");
127 Объявляет — BgNode nodeSpec1 = agent.AddNode(x => UpdateVersionFiles());
128 Объявляет — BgNode nodeSpec2 = agent.AddNode(x => CompileShooterGameWin64()).Requires(nodeSpec1);
129 Объявляет — BgNode nodeSpec3 = agent.AddNode(x => CookShooterGameWin64()).OptionalRequires(nodeSpec2);
131 Объявляет — BgNodeDef node3 = ((BgObjectDef)Evaluate(nodeSpec3)).Deserialize<BgNodeExpressionDef>();
134 Вызывает Assert.IsEmpty(node3.InputDependencies)
135 Вызывает Assert.IsEmpty(node3.Inputs)
138 Вызывает Assert.HasCount(2, node3.OptionalInputs)
139 Вызывает Assert.IsTrue(node3.OptionalInputs.Any(x => x.ProducingNode.Name == "Update Version Files"))
140 Вызывает Assert.IsTrue(node3.OptionalInputs.Any(x => x.ProducingNode.Name == "Compile Shooter Game Win64"))
143 Вызывает Assert.HasCount(2, node3.OptionalInputDependencies)
144 Вызывает Assert.IsTrue(node3.OptionalInputDependencies.Any(x => x.Name == "Update Version Files"))
145 Вызывает Assert.IsTrue(node3.OptionalInputDependencies.Any(x => x.Name == "Compile Shooter Game Win64"))
```

<a id="sym-9371"></a>

## RequiredDependencyChainsThruOptionalDependenciesTest

Source/Programs/Shared/EpicGames.BuildGraph.Tests/GraphTests.cs, строка 149 · method

```
RequiredDependencyChainsThruOptionalDependenciesTest()
```

AST · строки 149–175

```
151 Объявляет — BgAgent agent = new("name", "type");
152 Объявляет — BgNode nodeSpec1 = agent.AddNode(x => UpdateVersionFiles());
153 Объявляет — BgNode nodeSpec2 = agent.AddNode(x => CompileShooterGameWin64()).OptionalRequires(nodeSpec1);
154 Объявляет — BgNode nodeSpec3 = agent.AddNode(x => CookShooterGameWin64()).Requires(nodeSpec2);
156 Объявляет — BgNodeDef node3 = ((BgObjectDef)Evaluate(nodeSpec3)).Deserialize<BgNodeExpressionDef>();
163 Вызывает Assert.HasCount(2, node3.InputDependencies)
164 Вызывает Assert.IsTrue(node3.InputDependencies.Any(x => x.Name == "Compile Shooter Game Win64"))
165 Вызывает Assert.IsTrue(node3.InputDependencies.Any(x => x.Name == "Update Version Files"))
168 Вызывает Assert.IsEmpty(node3.OptionalInputDependencies)
171 Объявляет — BgNodeDef node2 = node3.InputDependencies.First(x => x.Name == "Compile Shooter Game Win64");
172 Вызывает Assert.IsEmpty(node2.InputDependencies)
173 Вызывает Assert.HasCount(1, node2.OptionalInputDependencies)
174 Вызывает Assert.IsTrue(node2.OptionalInputDependencies.Any(x => x.Name == "Update Version Files"))
```

<a id="sym-9372"></a>

## GetDirectOptionalInputDependenciesExcludesTransitiveRequiredTest

Source/Programs/Shared/EpicGames.BuildGraph.Tests/GraphTests.cs, строка 178 · method

```
GetDirectOptionalInputDependenciesExcludesTransitiveRequiredTest()
```

AST · строки 178–196

```
181 Объявляет — BgAgent agent = new("name", "type");
182 Объявляет — BgNode nodeSpec1 = agent.AddNode(x => UpdateVersionFiles());
183 Объявляет — BgNode nodeSpec2 = agent.AddNode(x => CompileShooterGameWin64()).Requires(nodeSpec1);
184 Объявляет — BgNode nodeSpec3 = agent.AddNode(x => CookShooterGameWin64()).OptionalRequires(nodeSpec2);
186 Объявляет — BgNodeDef node3 = ((BgObjectDef)Evaluate(nodeSpec3)).Deserialize<BgNodeExpressionDef>();
189 Вызывает Assert.HasCount(2, node3.OptionalInputDependencies)
193 Объявляет — List<BgNodeDef> directOptionalDeps = [.. node3.GetDirectOptionalInputDependencies()];
194 Вызывает Assert.HasCount(1, directOptionalDeps)
195 Вызывает Assert.AreEqual("Compile Shooter Game Win64", directOptionalDeps[0].Name)
```

<a id="sym-9373"></a>

## GetDirectInputDependenciesExcludesTransitiveOptionalTest

Source/Programs/Shared/EpicGames.BuildGraph.Tests/GraphTests.cs, строка 199 · method

```
GetDirectInputDependenciesExcludesTransitiveOptionalTest()
```

AST · строки 199–217

```
202 Объявляет — BgAgent agent = new("name", "type");
203 Объявляет — BgNode nodeSpec1 = agent.AddNode(x => UpdateVersionFiles());
204 Объявляет — BgNode nodeSpec2 = agent.AddNode(x => CompileShooterGameWin64()).OptionalRequires(nodeSpec1);
205 Объявляет — BgNode nodeSpec3 = agent.AddNode(x => CookShooterGameWin64()).Requires(nodeSpec2);
207 Объявляет — BgNodeDef node3 = ((BgObjectDef)Evaluate(nodeSpec3)).Deserialize<BgNodeExpressionDef>();
210 Вызывает Assert.HasCount(2, node3.InputDependencies)
214 Объявляет — List<BgNodeDef> directInputDeps = [.. node3.GetDirectInputDependencies()];
215 Вызывает Assert.HasCount(1, directInputDeps)
216 Вызывает Assert.AreEqual("Compile Shooter Game Win64", directInputDeps[0].Name)
```

<a id="sym-9374"></a>

## AgentTest

Source/Programs/Shared/EpicGames.BuildGraph.Tests/GraphTests.cs, строка 220 · method

```
AgentTest()
```

AST · строки 220–236

```
222 Объявляет — BgAgent expr = new("TestAgent", BgList<BgString>.Create("win64", "incremental"));
224 Объявляет — BgAgentDef agent = ((BgObjectDef)Evaluate(expr)).Deserialize<BgAgentDef>();
225 Вызывает Assert.AreEqual("TestAgent", agent.Name)
227 Вызывает Assert.AreEqual(2, agent.PossibleTypes.Count)
228 Вызывает Assert.AreEqual("win64", agent.PossibleTypes[0])
229 Вызывает Assert.AreEqual("incremental", agent.PossibleTypes[1])
```

<a id="sym-9375"></a>

## AggregateTest

Source/Programs/Shared/EpicGames.BuildGraph.Tests/GraphTests.cs, строка 239 · method

```
AggregateTest()
```

AST · строки 239–263

```
241 Объявляет — BgAgent agent = new("test", "test");
243 Объявляет — BgNode nodeSpec1 = agent.AddNode(x => UpdateVersionFiles());
244 Объявляет — BgNode nodeSpec2 = agent.AddNode(x => CompileShooterGameWin64());
246 Объявляет — BgLabel labelSpec = new("name", "category");
247 Объявляет — BgAggregate aggregateSpec = new("All nodes", BgList.Create(nodeSpec1, nodeSpec2), labelSpec);
249 Объявляет — BgAggregateExpressionDef aggregateExpr = ((BgObjectDef)Evaluate(aggregateSpec)).Deserialize<BgAggregateExpressionDef>();
250 Объявляет — BgAggregateDef aggregate = aggregateExpr.ToAggregateDef();
251 Вызывает Assert.AreEqual("All nodes", aggregate.Name)
253 Объявляет — BgNodeDef node1 = aggregate.RequiredNodes.OrderBy(x => x.Name).ElementAt(0);
254 Вызывает Assert.AreEqual("Compile Shooter Game Win64", node1.Name)
256 Объявляет — BgNodeDef node2 = aggregate.RequiredNodes.OrderBy(x => x.Name).ElementAt(1);
257 Вызывает Assert.AreEqual("Update Version Files", node2.Name)
259 Объявляет — BgLabelDef? label = aggregateExpr.Label;
260 Вызывает Assert.IsNotNull(label)
261 Вызывает Assert.AreEqual("name", label!.DashboardName)
262 Вызывает Assert.AreEqual("category", label!.DashboardCategory)
```

<a id="sym-9376"></a>

## LabelTest

Source/Programs/Shared/EpicGames.BuildGraph.Tests/GraphTests.cs, строка 266 · method

```
LabelTest()
```

AST · строки 266–276

```
268 Объявляет — BgLabel labelSpec = new("name", "category", "ugsBadge", "ugsProject", BgLabelChange.Code);
270 Объявляет — BgLabelDef label = ((BgObjectDef)Evaluate(labelSpec)).Deserialize<BgLabelDef>();
271 Вызывает Assert.AreEqual("name", label.DashboardName)
272 Вызывает Assert.AreEqual("category", label.DashboardCategory)
273 Вызывает Assert.AreEqual("ugsBadge", label.UgsBadge)
274 Вызывает Assert.AreEqual("ugsProject", label.UgsProject)
275 Вызывает Assert.AreEqual(BgLabelChange.Code, label.Change)
```

<a id="sym-9377"></a>

## GraphTest

Source/Programs/Shared/EpicGames.BuildGraph.Tests/GraphTests.cs, строка 279 · method

```
GraphTest()
```

AST · строки 279–305

```
281 Объявляет — BgAgent agent = new("test", "test");
283 Объявляет — BgNode nodeSpec1 = agent.AddNode(x => UpdateVersionFiles());
284 Объявляет — BgNode nodeSpec2 = agent.AddNode(x => CompileShooterGameWin64());
286 Объявляет — BgAggregate aggregateSpec = new("All nodes", BgList.Create(nodeSpec1, nodeSpec2), new BgLabel("name", "category"));
287 Объявляет — BgGraph graphSpec = new(BgList.Create(nodeSpec1, nodeSpec2), BgList.Create(aggregateSpec));
289 Объявляет — BgGraphDef graph = ((BgObjectDef)Evaluate(graphSpec)).Deserialize<BgGraphExpressionDef>().ToGraphDef();
290 Вызывает Assert.AreEqual(2, graph.NameToNode.Count)
291 Вызывает Assert.AreEqual(1, graph.NameToAggregate.Count)
292 Вызывает Assert.AreEqual(1, graph.Labels.Count)
294 Объявляет — BgNodeDef node1 = graph.NameToNode["Update Version Files"];
296 Объявляет — BgNodeDef node2 = graph.NameToNode["Compile Shooter Game Win64"];
298 Объявляет — BgLabelDef label = graph.Labels[0];
299 Вызывает Assert.AreEqual("name", label!.DashboardName)
300 Вызывает Assert.AreEqual("category", label!.DashboardCategory)
301 Вызывает Assert.IsTrue(label!.RequiredNodes.Contains(node1))
302 Вызывает Assert.IsTrue(label!.RequiredNodes.Contains(node2))
303 Вызывает Assert.IsTrue(label!.IncludedNodes.Contains(node1))
304 Вызывает Assert.IsTrue(label!.IncludedNodes.Contains(node2))
```

<a id="sym-9378"></a>

## TryResolveInputReferenceIncludesOptionalInputsTest

Source/Programs/Shared/EpicGames.BuildGraph.Tests/GraphTests.cs, строка 308 · method

```
TryResolveInputReferenceIncludesOptionalInputsTest()
```

AST · строки 308–328

```
310 Объявляет — BgAgent agent = new("test", "test");
311 Объявляет — BgNode nodeSpec1 = agent.AddNode(x => UpdateVersionFiles());
312 Объявляет — BgNode nodeSpec2 = agent.AddNode(x => CompileShooterGameWin64()).Requires(nodeSpec1);
313 Объявляет — BgNode nodeSpec3 = agent.AddNode(x => CookShooterGameWin64()).OptionalRequires(nodeSpec2);
315 Объявляет — BgGraph graphSpec = new(BgList.Create(nodeSpec1, nodeSpec2, nodeSpec3), BgList<BgAggregate>.Empty);
316 Объявляет — BgGraphDef graph = ((BgObjectDef)Evaluate(graphSpec)).Deserialize<BgGraphExpressionDef>().ToGraphDef();
319 Объявляет — bool resolved = graph.TryResolveInputReference("Cook Shooter Game Win64", out BgNodeOutput[]? outputs);
320 Вызывает Assert.IsTrue(resolved)
321 Вызывает Assert.IsNotNull(outputs)
322 Вызывает Assert.HasCount(3, outputs)
324 Объявляет — string[] tagNames = [.. outputs.Select(x => x.TagName)];
325 Вызывает Assert.Contains("#Cook Shooter Game Win64", tagNames)
326 Вызывает Assert.Contains("#Compile Shooter Game Win64", tagNames)
327 Вызывает Assert.Contains("#Update Version Files", tagNames)
```

<a id="sym-9379"></a>

## TryResolveInputReferenceAggregateIncludesOptionalInputsTest

Source/Programs/Shared/EpicGames.BuildGraph.Tests/GraphTests.cs, строка 331 · method

```
TryResolveInputReferenceAggregateIncludesOptionalInputsTest()
```

AST · строки 331–350

```
333 Объявляет — BgAgent agent = new("test", "test");
334 Объявляет — BgNode nodeSpec1 = agent.AddNode(x => UpdateVersionFiles());
335 Объявляет — BgNode nodeSpec2 = agent.AddNode(x => CompileShooterGameWin64()).OptionalRequires(nodeSpec1);
337 Объявляет — BgAggregate aggregateSpec = new("All nodes", BgList.Create(nodeSpec2));
338 Объявляет — BgGraph graphSpec = new(BgList.Create(nodeSpec1, nodeSpec2), BgList.Create(aggregateSpec));
339 Объявляет — BgGraphDef graph = ((BgObjectDef)Evaluate(graphSpec)).Deserialize<BgGraphExpressionDef>().ToGraphDef();
342 Объявляет — bool resolved = graph.TryResolveInputReference("All nodes", out BgNodeOutput[]? outputs);
343 Вызывает Assert.IsTrue(resolved)
344 Вызывает Assert.IsNotNull(outputs)
345 Вызывает Assert.HasCount(2, outputs)
347 Объявляет — string[] tagNames = [.. outputs.Select(x => x.TagName)];
348 Вызывает Assert.Contains("#Compile Shooter Game Win64", tagNames)
349 Вызывает Assert.Contains("#Update Version Files", tagNames)
```

<a id="sym-9380"></a>

## Evaluate

Source/Programs/Shared/EpicGames.BuildGraph.Tests/OpcodeTests.cs, строка 16 · method

```
Evaluate(BgExpr expr)
```

AST · строки 16–21

```
18 Записывает в (byte[] data, BgThunkDef[] methods) значение BgCompiler.Compile(expr)
19 Объявляет — BgInterpreter interpreter = new(data, methods, new Dictionary<string, string>());
20 Возвращает interpreter.Evaluate()
```

<a id="sym-9381"></a>

## EvaluateOption

Source/Programs/Shared/EpicGames.BuildGraph.Tests/OpcodeTests.cs, строка 23 · method

```
EvaluateOption(BgExpr expr)
```

AST · строки 23–29

```
25 Записывает в (byte[] data, BgThunkDef[] methods) значение BgCompiler.Compile(expr)
26 Объявляет — BgInterpreter interpreter = new(data, methods, new Dictionary<string, string>());
27 Вызывает interpreter.Evaluate()
28 Возвращает interpreter.OptionDefs[0]
```

<a id="sym-9382"></a>

## BoolFalse

Source/Programs/Shared/EpicGames.BuildGraph.Tests/OpcodeTests.cs, строка 34 · method

```
BoolFalse()
```

AST · строки 34–38

```
36 Объявляет — object result = Evaluate((BgBool)false);
37 Вызывает Assert.AreEqual(false, result)
```

<a id="sym-9383"></a>

## BoolTrue

Source/Programs/Shared/EpicGames.BuildGraph.Tests/OpcodeTests.cs, строка 41 · method

```
BoolTrue()
```

AST · строки 41–45

```
43 Объявляет — object result = Evaluate((BgBool)true);
44 Вызывает Assert.AreEqual(true, result)
```

<a id="sym-9384"></a>

## BoolNot

Source/Programs/Shared/EpicGames.BuildGraph.Tests/OpcodeTests.cs, строка 48 · method

```
BoolNot()
```

AST · строки 48–55

```
50 Объявляет — object result1 = Evaluate(!(BgBool)true);
51 Вызывает Assert.AreEqual(false, result1)
53 Объявляет — object result2 = Evaluate(!(BgBool)false);
54 Вызывает Assert.AreEqual(true, result2)
```

<a id="sym-9385"></a>

## BoolAnd

Source/Programs/Shared/EpicGames.BuildGraph.Tests/OpcodeTests.cs, строка 58 · method

```
BoolAnd()
```

AST · строки 58–71

```
60 Объявляет — object result1 = Evaluate((BgBool)false & (BgBool)false);
61 Вызывает Assert.AreEqual(false, result1)
63 Объявляет — object result2 = Evaluate((BgBool)false & (BgBool)true);
64 Вызывает Assert.AreEqual(false, result2)
66 Объявляет — object result3 = Evaluate((BgBool)true & (BgBool)false);
67 Вызывает Assert.AreEqual(false, result3)
69 Объявляет — object result4 = Evaluate((BgBool)true & (BgBool)true);
70 Вызывает Assert.AreEqual(true, result4)
```

<a id="sym-9386"></a>

## BoolOr

Source/Programs/Shared/EpicGames.BuildGraph.Tests/OpcodeTests.cs, строка 74 · method

```
BoolOr()
```

AST · строки 74–87

```
76 Объявляет — object result1 = Evaluate((BgBool)false | (BgBool)false);
77 Вызывает Assert.AreEqual(false, result1)
79 Объявляет — object result2 = Evaluate((BgBool)false | (BgBool)true);
80 Вызывает Assert.AreEqual(true, result2)
82 Объявляет — object result3 = Evaluate((BgBool)true | (BgBool)false);
83 Вызывает Assert.AreEqual(true, result3)
85 Объявляет — object result4 = Evaluate((BgBool)true | (BgBool)true);
86 Вызывает Assert.AreEqual(true, result4)
```

<a id="sym-9387"></a>

## BoolXor

Source/Programs/Shared/EpicGames.BuildGraph.Tests/OpcodeTests.cs, строка 90 · method

```
BoolXor()
```

AST · строки 90–103

```
92 Объявляет — object result1 = Evaluate((BgBool)false ^ (BgBool)false);
93 Вызывает Assert.AreEqual(false, result1)
95 Объявляет — object result2 = Evaluate((BgBool)false ^ (BgBool)true);
96 Вызывает Assert.AreEqual(true, result2)
98 Объявляет — object result3 = Evaluate((BgBool)true ^ (BgBool)false);
99 Вызывает Assert.AreEqual(true, result3)
101 Объявляет — object result4 = Evaluate((BgBool)true ^ (BgBool)true);
102 Вызывает Assert.AreEqual(false, result4)
```

<a id="sym-9388"></a>

## BoolEq

Source/Programs/Shared/EpicGames.BuildGraph.Tests/OpcodeTests.cs, строка 106 · method

```
BoolEq()
```

AST · строки 106–119

```
108 Объявляет — object result1 = Evaluate((BgBool)false == (BgBool)false);
109 Вызывает Assert.AreEqual(true, result1)
111 Объявляет — object result2 = Evaluate((BgBool)false == (BgBool)true);
112 Вызывает Assert.AreEqual(false, result2)
114 Объявляет — object result3 = Evaluate((BgBool)true == (BgBool)false);
115 Вызывает Assert.AreEqual(false, result3)
117 Объявляет — object result4 = Evaluate((BgBool)true == (BgBool)true);
118 Вызывает Assert.AreEqual(true, result4)
```

<a id="sym-9389"></a>

## BoolOption

Source/Programs/Shared/EpicGames.BuildGraph.Tests/OpcodeTests.cs, строка 122 · method

```
BoolOption()
```

AST · строки 122–128

```
124 Объявляет — BgBoolOptionDef result = (BgBoolOptionDef)EvaluateOption(new BgBoolOption("boolOption", "description", defaultValue: true));
125 Вызывает Assert.AreEqual("boolOption", result.Name)
126 Вызывает Assert.AreEqual("description", result.Description)
127 Вызывает Assert.AreEqual(true, result.DefaultValue)
```

<a id="sym-9390"></a>

## IntLiteral

Source/Programs/Shared/EpicGames.BuildGraph.Tests/OpcodeTests.cs, строка 135 · method

```
IntLiteral()
```

AST · строки 135–139

```
137 Объявляет — object result = Evaluate((BgInt)123);
138 Вызывает Assert.AreEqual(123, result)
```

<a id="sym-9391"></a>

## IntEq

Source/Programs/Shared/EpicGames.BuildGraph.Tests/OpcodeTests.cs, строка 142 · method

```
IntEq()
```

AST · строки 142–152

```
144 Объявляет — object result1 = Evaluate((BgInt)123 == (BgInt)124);
145 Вызывает Assert.AreEqual(false, result1)
147 Объявляет — object result2 = Evaluate((BgInt)123 == (BgInt)123);
148 Вызывает Assert.AreEqual(true, result2)
150 Объявляет — object result3 = Evaluate((BgInt)123 == (BgInt)122);
151 Вызывает Assert.AreEqual(false, result3)
```

<a id="sym-9392"></a>

## IntLt

Source/Programs/Shared/EpicGames.BuildGraph.Tests/OpcodeTests.cs, строка 155 · method

```
IntLt()
```

AST · строки 155–165

```
157 Объявляет — object result1 = Evaluate((BgInt)123 < (BgInt)124);
158 Вызывает Assert.AreEqual(true, result1)
160 Объявляет — object result2 = Evaluate((BgInt)123 < (BgInt)123);
161 Вызывает Assert.AreEqual(false, result2)
163 Объявляет — object result3 = Evaluate((BgInt)123 < (BgInt)122);
164 Вызывает Assert.AreEqual(false, result3)
```

<a id="sym-9393"></a>

## IntGt

Source/Programs/Shared/EpicGames.BuildGraph.Tests/OpcodeTests.cs, строка 168 · method

```
IntGt()
```

AST · строки 168–178

```
170 Объявляет — object result1 = Evaluate((BgInt)123 > (BgInt)124);
171 Вызывает Assert.AreEqual(false, result1)
173 Объявляет — object result2 = Evaluate((BgInt)123 > (BgInt)123);
174 Вызывает Assert.AreEqual(false, result2)
176 Объявляет — object result3 = Evaluate((BgInt)123 > (BgInt)122);
177 Вызывает Assert.AreEqual(true, result3)
```

<a id="sym-9394"></a>

## IntAdd

Source/Programs/Shared/EpicGames.BuildGraph.Tests/OpcodeTests.cs, строка 181 · method

```
IntAdd()
```

AST · строки 181–185

```
183 Объявляет — object result = Evaluate((BgInt)1 + (BgInt)2);
184 Вызывает Assert.AreEqual(3, result)
```

<a id="sym-9395"></a>

## IntMultiply

Source/Programs/Shared/EpicGames.BuildGraph.Tests/OpcodeTests.cs, строка 188 · method

```
IntMultiply()
```

AST · строки 188–192

```
190 Объявляет — object result = Evaluate((BgInt)3 * (BgInt)7);
191 Вызывает Assert.AreEqual(21, result)
```

<a id="sym-9396"></a>

## IntDivide

Source/Programs/Shared/EpicGames.BuildGraph.Tests/OpcodeTests.cs, строка 195 · method

```
IntDivide()
```

AST · строки 195–199

```
197 Объявляет — object result = Evaluate((BgInt)21 / (BgInt)3);
198 Вызывает Assert.AreEqual(7, result)
```

<a id="sym-9397"></a>

## IntModulo

Source/Programs/Shared/EpicGames.BuildGraph.Tests/OpcodeTests.cs, строка 202 · method

```
IntModulo()
```

AST · строки 202–206

```
204 Объявляет — object result = Evaluate((BgInt)23 % (BgInt)7);
205 Вызывает Assert.AreEqual(2, result)
```

<a id="sym-9398"></a>

## IntNegate

Source/Programs/Shared/EpicGames.BuildGraph.Tests/OpcodeTests.cs, строка 209 · method

```
IntNegate()
```

AST · строки 209–213

```
211 Объявляет — object result = Evaluate(-(BgInt)123);
212 Вызывает Assert.AreEqual(-123, result)
```

<a id="sym-9399"></a>

## IntOption

Source/Programs/Shared/EpicGames.BuildGraph.Tests/OpcodeTests.cs, строка 216 · method

```
IntOption()
```

AST · строки 216–224

```
218 Объявляет — BgIntOptionDef result = (BgIntOptionDef)EvaluateOption(new BgIntOption("intOption", "description", defaultValue: 1, minValue: 4, maxValue: 5));
219 Вызывает Assert.AreEqual("intOption", result.Name)
220 Вызывает Assert.AreEqual("description", result.Description)
221 Вызывает Assert.AreEqual(1, result.DefaultValue)
222 Вызывает Assert.AreEqual(4, result.MinValue)
223 Вызывает Assert.AreEqual(5, result.MaxValue)
```

<a id="sym-9400"></a>

## StrEmpty

Source/Programs/Shared/EpicGames.BuildGraph.Tests/OpcodeTests.cs, строка 230 · method

```
StrEmpty()
```

AST · строки 230–234

```
232 Объявляет — object result = Evaluate(BgString.Empty);
233 Вызывает Assert.AreEqual(String.Empty, result)
```

<a id="sym-9401"></a>

## StrLiteral

Source/Programs/Shared/EpicGames.BuildGraph.Tests/OpcodeTests.cs, строка 237 · method

```
StrLiteral()
```

AST · строки 237–241

```
239 Объявляет — object result = Evaluate((BgString)"hello world");
240 Вызывает Assert.AreEqual("hello world", result)
```

<a id="sym-9402"></a>

## StrCompare

Source/Programs/Shared/EpicGames.BuildGraph.Tests/OpcodeTests.cs, строка 244 · method

```
StrCompare()
```

AST · строки 244–290

```
247 Объявляет — object result1 = Evaluate((BgString)"hello world" == (BgString)"hello world");
248 Вызывает Assert.AreEqual(true, result1)
250 Объявляет — object result2 = Evaluate((BgString)"hello world" == (BgString)"HELLO WORLD");
251 Вызывает Assert.AreEqual(false, result2)
253 Объявляет — object result3 = Evaluate((BgString)"HELLO WORLD" == (BgString)"hello world");
254 Вызывает Assert.AreEqual(false, result3)
256 Объявляет — object result4 = Evaluate((BgString)"HELLO WORLD" == (BgString)"HELLO WORLD");
257 Вызывает Assert.AreEqual(true, result4)
261 Объявляет — int result1 = (int)Evaluate(BgString.Compare("hello world", "hello world", StringComparison.Ordinal));
262 Вызывает Assert.IsTrue(result1 == 0)
264 Объявляет — int result2 = (int)Evaluate(BgString.Compare("hello world", "HELLO WORLD", StringComparison.Ordinal));
265 Вызывает Assert.IsTrue(result2 > 0)
267 Объявляет — int result3 = (int)Evaluate(BgString.Compare("HELLO WORLD", "hello world", StringComparison.Ordinal));
268 Вызывает Assert.IsTrue(result3 < 0)
270 Объявляет — int result4 = (int)Evaluate(BgString.Compare("HELLO WORLD", "HELLO WORLD", StringComparison.Ordinal));
271 Вызывает Assert.IsTrue(result4 == 0)
275 Объявляет — int result1 = (int)Evaluate(BgString.Compare("hello world", "hello world", StringComparison.OrdinalIgnoreCase));
276 Вызывает Assert.IsTrue(result1 == 0)
278 Объявляет — int result2 = (int)Evaluate(BgString.Compare("hello world", "HELLO WORLD", StringComparison.OrdinalIgnoreCase));
279 Вызывает Assert.IsTrue(result2 == 0)
281 Объявляет — int result3 = (int)Evaluate(BgString.Compare("HELLO WORLD", "hello world", StringComparison.OrdinalIgnoreCase));
282 Вызывает Assert.IsTrue(result3 == 0)
284 Объявляет — int result4 = (int)Evaluate(BgString.Compare("HELLO WORLD", "HELLO WORLD", StringComparison.OrdinalIgnoreCase));
285 Вызывает Assert.IsTrue(result4 == 0)
287 Объявляет — int result5 = (int)Evaluate(BgString.Compare("HELLO WORLD", "HELLO WORLD2", StringComparison.OrdinalIgnoreCase));
288 Вызывает Assert.IsTrue(result5 < 0)
```

<a id="sym-9403"></a>

## StrConcat

Source/Programs/Shared/EpicGames.BuildGraph.Tests/OpcodeTests.cs, строка 293 · method

```
StrConcat()
```

AST · строки 293–297

```
295 Объявляет — object result = Evaluate((BgString)"hello" + (BgString)" " + (BgString)"world");
296 Вызывает Assert.AreEqual("hello world", result)
```

<a id="sym-9404"></a>

## StrFormat

Source/Programs/Shared/EpicGames.BuildGraph.Tests/OpcodeTests.cs, строка 300 · method

```
StrFormat()
```

AST · строки 300–304

```
302 Объявляет — object result = Evaluate(BgString.Format("result is {0}", (BgInt)1 + (BgInt)2));
303 Вызывает Assert.AreEqual("result is 3", result)
```

<a id="sym-9405"></a>

## StrSplit

Source/Programs/Shared/EpicGames.BuildGraph.Tests/OpcodeTests.cs, строка 307 · method

```
StrSplit()
```

AST · строки 307–311

```
309 Объявляет — object result = Evaluate(((BgString)"1+2+3").Split("+"));
310 Вызывает Assert.IsTrue(Enumerable.SequenceEqual((IEnumerable<object>)result, ["1", "2", "3"]))
```

<a id="sym-9406"></a>

## StrJoin

Source/Programs/Shared/EpicGames.BuildGraph.Tests/OpcodeTests.cs, строка 314 · method

```
StrJoin()
```

AST · строки 314–318

```
316 Объявляет — object result = Evaluate(BgString.Join("+", BgList<BgString>.Create("1", "2", "3")));
317 Вызывает Assert.AreEqual("1+2+3", result)
```

<a id="sym-9407"></a>

## StrMatch

Source/Programs/Shared/EpicGames.BuildGraph.Tests/OpcodeTests.cs, строка 321 · method

```
StrMatch()
```

AST · строки 321–334

```
323 Объявляет — object result1 = Evaluate(((BgString)"hello world").Match("wor"));
324 Вызывает Assert.AreEqual(true, result1)
326 Объявляет — object result2 = Evaluate(((BgString)"hello world").Match("war"));
327 Вызывает Assert.AreEqual(false, result2)
329 Объявляет — object result3 = Evaluate(((BgString)"hello world").Match(@"^hello"));
330 Вызывает Assert.AreEqual(true, result3)
332 Объявляет — object result4 = Evaluate(((BgString)"hello world").Match(@"^world"));
333 Вызывает Assert.AreEqual(false, result4)
```

<a id="sym-9408"></a>

## StrReplace

Source/Programs/Shared/EpicGames.BuildGraph.Tests/OpcodeTests.cs, строка 337 · method

```
StrReplace()
```

AST · строки 337–341

```
339 Объявляет — object result1 = Evaluate(((BgString)"hello world").Replace("(w[orl]+d)", "-> $1"));
340 Вызывает Assert.AreEqual("hello -> world", result1)
```

<a id="sym-9409"></a>

## StrOption

Source/Programs/Shared/EpicGames.BuildGraph.Tests/OpcodeTests.cs, строка 344 · method

```
StrOption()
```

AST · строки 344–354

```
346 Объявляет — BgStringOptionDef result = (BgStringOptionDef)EvaluateOption(new BgStringOption("stringOption", "description", defaultValue: "value", pattern: "abc", patternFailed: "def", values: BgList<BgString>.Create("value1", "value2"), valueDescriptions: BgList<BgString>.Create("desc1", "desc2")));
347 Вызывает Assert.AreEqual("stringOption", result.Name)
348 Вызывает Assert.AreEqual("description", result.Description)
349 Вызывает Assert.AreEqual("value", result.DefaultValue)
350 Вызывает Assert.AreEqual("abc", result.Pattern)
351 Вызывает Assert.AreEqual("def", result.PatternFailed)
352 Вызывает Assert.IsTrue(result.Values!.SequenceEqual(["value1", "value2"]))
353 Вызывает Assert.IsTrue(result.ValueDescriptions!.SequenceEqual(["desc1", "desc2"]))
```

<a id="sym-9410"></a>

## EnumConstant

Source/Programs/Shared/EpicGames.BuildGraph.Tests/OpcodeTests.cs, строка 367 · method

```
EnumConstant()
```

AST · строки 367–371

```
369 Объявляет — object result = Evaluate((BgEnum<TestEnum>)TestEnum.ValueIs123);
370 Вызывает Assert.AreEqual(123, result)
```

<a id="sym-9411"></a>

## EnumParse

Source/Programs/Shared/EpicGames.BuildGraph.Tests/OpcodeTests.cs, строка 374 · method

```
EnumParse()
```

AST · строки 374–383

```
376 Объявляет — object result1 = Evaluate(BgEnum<TestEnum>.Parse(nameof(TestEnum.ValueIs123)));
377 Вызывает Assert.AreEqual((int)TestEnum.ValueIs123, result1)
379 Объявляет — object result2 = Evaluate(BgEnum<TestEnum>.Parse(nameof(TestEnum.ValueIs456)));
380 Вызывает Assert.AreEqual((int)TestEnum.ValueIs456, result2)
382 Вызывает Assert.ThrowsExactly<InvalidDataException>(() => Evaluate(BgEnum<TestEnum>.Parse("Other")))
```

<a id="sym-9412"></a>

## EnumToString

Source/Programs/Shared/EpicGames.BuildGraph.Tests/OpcodeTests.cs, строка 386 · method

```
EnumToString()
```

AST · строки 386–396

```
388 Объявляет — object result1 = Evaluate(((BgEnum<TestEnum>)TestEnum.ValueIs123).ToBgString());
389 Вызывает Assert.AreEqual(nameof(TestEnum.ValueIs123), result1)
391 Объявляет — object result2 = Evaluate(((BgEnum<TestEnum>)TestEnum.ValueIs456).ToBgString());
392 Вызывает Assert.AreEqual(nameof(TestEnum.ValueIs456), result2)
394 Объявляет — object result3 = Evaluate(((BgEnum<TestEnum>)(TestEnum)789).ToBgString());
395 Вызывает Assert.AreEqual("789", result3)
```

<a id="sym-9413"></a>

## ListEmpty

Source/Programs/Shared/EpicGames.BuildGraph.Tests/OpcodeTests.cs, строка 403 · method

```
ListEmpty()
```

AST · строки 403–407

```
405 Объявляет — object result = Evaluate(BgList<BgInt>.Empty);
406 Вызывает Assert.IsTrue(Enumerable.SequenceEqual([], (IEnumerable<object>)result))
```

<a id="sym-9414"></a>

## ListCount

Source/Programs/Shared/EpicGames.BuildGraph.Tests/OpcodeTests.cs, строка 410 · method

```
ListCount()
```

AST · строки 410–414

```
412 Объявляет — object result = Evaluate(BgList<BgInt>.Empty.Add(1, 2, 3).Count);
413 Вызывает Assert.AreEqual(3, result)
```

<a id="sym-9415"></a>

## ListElement

Source/Programs/Shared/EpicGames.BuildGraph.Tests/OpcodeTests.cs, строка 417 · method

```
ListElement()
```

AST · строки 417–421

```
419 Объявляет — object result = Evaluate(BgList<BgInt>.Create(1, 2, 3)[2]);
420 Вызывает Assert.AreEqual(3, result)
```

<a id="sym-9416"></a>

## ListPush

Source/Programs/Shared/EpicGames.BuildGraph.Tests/OpcodeTests.cs, строка 424 · method

```
ListPush()
```

AST · строки 424–431

```
426 Объявляет — object result1 = Evaluate(BgList<BgInt>.Empty.Add(1));
427 Вызывает Assert.IsTrue(Enumerable.SequenceEqual([1], (IEnumerable<object>)result1))
429 Объявляет — object result2 = Evaluate(BgList<BgInt>.Empty.Add(1, 2).Add(3));
430 Вызывает Assert.IsTrue(Enumerable.SequenceEqual([1, 2, 3], (IEnumerable<object>)result2))
```

<a id="sym-9417"></a>

## ListConcat

Source/Programs/Shared/EpicGames.BuildGraph.Tests/OpcodeTests.cs, строка 434 · method

```
ListConcat()
```

AST · строки 434–438

```
436 Объявляет — object result = Evaluate(BgList<BgInt>.Concat(BgList<BgInt>.Create(1, 2), BgList<BgInt>.Create(3)));
437 Вызывает Assert.IsTrue(Enumerable.SequenceEqual([1, 2, 3], (IEnumerable<object>)result))
```

<a id="sym-9418"></a>

## ListUnion

Source/Programs/Shared/EpicGames.BuildGraph.Tests/OpcodeTests.cs, строка 441 · method

```
ListUnion()
```

AST · строки 441–448

```
443 Объявляет — object result1 = Evaluate(BgList<BgInt>.Create(1, 2).Union(BgList<BgInt>.Create(3)));
444 Вызывает Assert.IsTrue(Enumerable.SequenceEqual([1, 2, 3], (IEnumerable<object>)result1))
446 Объявляет — object result2 = Evaluate(BgList<BgInt>.Create(1, 2, 3).Union(BgList<BgInt>.Create(3)));
447 Вызывает Assert.IsTrue(Enumerable.SequenceEqual([1, 2, 3], (IEnumerable<object>)result2))
```

<a id="sym-9419"></a>

## ListExcept

Source/Programs/Shared/EpicGames.BuildGraph.Tests/OpcodeTests.cs, строка 451 · method

```
ListExcept()
```

AST · строки 451–458

```
453 Объявляет — object result1 = Evaluate(BgList<BgInt>.Create(1, 2).Except(BgList<BgInt>.Create(3)));
454 Вызывает Assert.IsTrue(Enumerable.SequenceEqual([1, 2], (IEnumerable<object>)result1))
456 Объявляет — object result2 = Evaluate(BgList<BgInt>.Create(1, 2, 3).Except(BgList<BgInt>.Create(3)));
457 Вызывает Assert.IsTrue(Enumerable.SequenceEqual([1, 2], (IEnumerable<object>)result2))
```

<a id="sym-9420"></a>

## ListSelect

Source/Programs/Shared/EpicGames.BuildGraph.Tests/OpcodeTests.cs, строка 461 · method

```
ListSelect()
```

AST · строки 461–465

```
463 Объявляет — object result = Evaluate(BgList<BgInt>.Create(1, 1, 2, 2, 3).Select(x => x * 9));
464 Вызывает Assert.IsTrue(Enumerable.SequenceEqual([9, 9, 18, 18, 27], (IEnumerable<object>)result))
```

<a id="sym-9421"></a>

## ListWhere

Source/Programs/Shared/EpicGames.BuildGraph.Tests/OpcodeTests.cs, строка 468 · method

```
ListWhere()
```

AST · строки 468–472

```
470 Объявляет — object result = Evaluate(BgList<BgInt>.Create(1, 1, 2, 2, 3).Where(x => x >= 2));
471 Вызывает Assert.IsTrue(Enumerable.SequenceEqual([2, 2, 3], (IEnumerable<object>)result))
```

<a id="sym-9422"></a>

## ListDistinct

Source/Programs/Shared/EpicGames.BuildGraph.Tests/OpcodeTests.cs, строка 475 · method

```
ListDistinct()
```

AST · строки 475–479

```
477 Объявляет — object result = Evaluate(BgList<BgInt>.Concat(BgList<BgInt>.Empty.Add(1, 1, 2, 2, 3), BgList<BgInt>.Empty.Add(3)).Distinct());
478 Вызывает Assert.IsTrue(Enumerable.SequenceEqual([1, 2, 3], (IEnumerable<object>)result))
```

<a id="sym-9423"></a>

## ListOption

Source/Programs/Shared/EpicGames.BuildGraph.Tests/OpcodeTests.cs, строка 482 · method

```
ListOption()
```

AST · строки 482–490

```
484 Объявляет — BgListOptionDef result = (BgListOptionDef)EvaluateOption(new BgListOption("stringOption", "description", defaultValue: "value", values: BgList<BgString>.Create("value1", "value2"), valueDescriptions: BgList<BgString>.Create("desc1", "desc2")));
485 Вызывает Assert.AreEqual("stringOption", result.Name)
486 Вызывает Assert.AreEqual("description", result.Description)
487 Вызывает Assert.AreEqual("value", result.DefaultValue)
488 Вызывает Assert.IsTrue(result.Values!.SequenceEqual(["value1", "value2"]))
489 Вызывает Assert.IsTrue(result.ValueDescriptions!.SequenceEqual(["desc1", "desc2"]))
```

<a id="sym-9424"></a>

## ObjEmpty

Source/Programs/Shared/EpicGames.BuildGraph.Tests/OpcodeTests.cs, строка 503 · method

```
ObjEmpty()
```

AST · строки 503–507

```
505 Объявляет — object result = Evaluate(BgObject<TestObject>.Empty);
506 Вызывает Assert.AreEqual(0, ((BgObjectDef)result).Properties.Count)
```

<a id="sym-9425"></a>

## ObjSet

Source/Programs/Shared/EpicGames.BuildGraph.Tests/OpcodeTests.cs, строка 510 · method

```
ObjSet()
```

AST · строки 510–517

```
512 Объявляет — object result1 = Evaluate(BgObject<TestObject>.Empty.Set<BgInt, int>(x => x.IntegerValue, 999));
513 Вызывает Assert.AreEqual(999, ((BgObjectDef)result1).Get(nameof(TestObject.IntegerValue), null))
515 Объявляет — object result2 = Evaluate(BgObject<TestObject>.Empty.Set<BgString, string>(x => x.StringValue, "foo"));
516 Вызывает Assert.AreEqual("foo", ((BgObjectDef)result2).Get(nameof(TestObject.StringValue), null))
```

<a id="sym-9426"></a>

## ObjGet

Source/Programs/Shared/EpicGames.BuildGraph.Tests/OpcodeTests.cs, строка 520 · method

```
ObjGet()
```

AST · строки 520–527

```
522 Объявляет — object result1 = Evaluate(BgObject<TestObject>.Empty.Get<BgInt, int>(x => x.IntegerValue, 1234));
523 Вызывает Assert.AreEqual(1234, result1)
525 Объявляет — object result2 = Evaluate(BgObject<TestObject>.Empty.Get<BgString, string>(x => x.StringValue, "hello world"));
526 Вызывает Assert.AreEqual("hello world", result2)
```

<a id="sym-9427"></a>

## Throw

Source/Programs/Shared/EpicGames.BuildGraph.Tests/OpcodeTests.cs, строка 534 · method

```
Throw()
```

AST · строки 534–537

```
536 Вызывает Assert.ThrowsExactly<BgBytecodeException>(() => Evaluate(BgExpr.Throw<BgInt>("this is an exception")))
```

<a id="sym-9428"></a>

## NativeMethod

Source/Programs/Shared/EpicGames.BuildGraph.Tests/OpcodeTests.cs, строка 539 · method

```
NativeMethod(BgInt a, BgString b, int c, string d)
```

AST · строки 539–539

```
539 Результат выражения — throw new NotImplementedException()
```

<a id="sym-9429"></a>

## NativeMethodWithReturnValue

Source/Programs/Shared/EpicGames.BuildGraph.Tests/OpcodeTests.cs, строка 540 · method

```
NativeMethodWithReturnValue(BgInt a, BgString b, int c, string d)
```

AST · строки 540–540

```
540 Результат выражения — throw new NotImplementedException()
```

<a id="sym-9430"></a>

## Thunk

Source/Programs/Shared/EpicGames.BuildGraph.Tests/OpcodeTests.cs, строка 543 · method

```
Thunk()
```

AST · строки 543–574

```
545 Объявляет — BgInt a = (BgInt)100 + (BgInt)20 + (BgInt)3;
546 Объявляет — BgString b = (BgString)"4" + (BgString)"5" + (BgString)"6";
549 Объявляет — BgThunk thunk = BgThunk.Create(() => NativeMethod(a, b, 3, "4"));
550 Вызывает Assert.IsTrue(ReferenceEquals(thunk.Arguments[0], a))
551 Вызывает Assert.IsTrue(ReferenceEquals(thunk.Arguments[1], b))
552 Вызывает Assert.AreEqual(3, thunk.Arguments[2])
553 Вызывает Assert.AreEqual("4", thunk.Arguments[3])
555 Объявляет — BgThunkDef thunkDef = (BgThunkDef)Evaluate(thunk);
556 Вызывает Assert.IsTrue(thunkDef.Arguments[0] is BgIntConstantExpr constInt && constInt.Value == 123)
557 Вызывает Assert.IsTrue(thunkDef.Arguments[1] is BgStringConstantExpr constStr && constStr.Value == "456")
558 Вызывает Assert.AreEqual(3, thunkDef.Arguments[2])
559 Вызывает Assert.AreEqual("4", thunkDef.Arguments[3])
562 Объявляет — BgThunk<BgFileSet> thunk = BgThunk.Create(() => NativeMethodWithReturnValue(a, b, 3, "4"));
563 Вызывает Assert.IsTrue(ReferenceEquals(thunk.Arguments[0], a))
564 Вызывает Assert.IsTrue(ReferenceEquals(thunk.Arguments[1], b))
565 Вызывает Assert.AreEqual(3, thunk.Arguments[2])
566 Вызывает Assert.AreEqual("4", thunk.Arguments[3])
568 Объявляет — BgThunkDef thunkDef = (BgThunkDef)Evaluate(thunk);
569 Вызывает Assert.IsTrue(thunkDef.Arguments[0] is BgIntConstantExpr constInt && constInt.Value == 123)
570 Вызывает Assert.IsTrue(thunkDef.Arguments[1] is BgStringConstantExpr constStr && constStr.Value == "456")
571 Вызывает Assert.AreEqual(3, thunkDef.Arguments[2])
572 Вызывает Assert.AreEqual("4", thunkDef.Arguments[3])
```

<a id="sym-9431"></a>

## Call

Source/Programs/Shared/EpicGames.BuildGraph.Tests/OpcodeTests.cs, строка 581 · method

```
Call()
```

AST · строки 581–599

```
583 Объявляет — BgFunc<BgBool> func = new(() => true);
584 Объявляет — object result1 = Evaluate(func.Call());
585 Вызывает Assert.AreEqual(true, result1)
587 Объявляет — BgFunc<BgInt, BgInt> func2 = new(x => (x * 3) + 2);
588 Объявляет — object result2 = Evaluate(func2.Call(7));
589 Вызывает Assert.AreEqual(23, result2)
591 Объявляет — BgFunc<BgInt, BgInt> func3a = new(x => x * 3);
592 Объявляет — BgFunc<BgInt, BgInt> func3b = new(x => func3a.Call(x) + 2);
593 Объявляет — object result3 = Evaluate(func3b.Call(7));
594 Вызывает Assert.AreEqual(23, result3)
596 Объявляет — BgFunc<BgInt, BgInt, BgInt> func4 = new((x, y) => (x + y));
597 Объявляет — object result4 = Evaluate(func4.Call(7, 9));
598 Вызывает Assert.AreEqual(16, result4)
```

<a id="sym-9432"></a>

## BasicTests

Source/Programs/Shared/EpicGames.BuildGraph.Tests/SerializationTests.cs, строка 24 · method

```
BasicTests()
```

AST · строки 24–29

```
26 Объявляет — BgObjectDef def = new BgObjectDef().Set(nameof(RootObject.Nested), new BgObjectDef().Set(nameof(NestedObject.Value), 123));
27 Объявляет — RootObject obj = def.Deserialize<RootObject>();
28 Вызывает Assert.AreEqual(123, obj.Nested!.Value)
```

<a id="sym-9433"></a>

## StringListTests

Source/Programs/Shared/EpicGames.BuildGraph.Tests/SerializationTests.cs, строка 32 · method

```
StringListTests()
```

AST · строки 32–40

```
34 Объявляет — BgObjectDef def = new BgObjectDef().Set(nameof(RootObject.StringList), new[] { "hello", "world" });
35 Объявляет — RootObject obj = def.Deserialize<RootObject>();
36 Вызывает Assert.IsNotNull(obj.StringList)
37 Вызывает Assert.AreEqual(2, obj.StringList!.Count)
38 Вызывает Assert.AreEqual("hello", obj.StringList[0])
39 Вызывает Assert.AreEqual("world", obj.StringList[1])
```

<a id="sym-9434"></a>

## ObjectListTests

Source/Programs/Shared/EpicGames.BuildGraph.Tests/SerializationTests.cs, строка 43 · method

```
ObjectListTests()
```

AST · строки 43–49

```
45 Объявляет — BgObjectDef def = new BgObjectDef().Set(nameof(RootObject.NestedList), new[] { new BgObjectDef().Set(nameof(NestedObject.Value), 123) });
46 Объявляет — RootObject obj = def.Deserialize<RootObject>();
47 Вызывает Assert.AreEqual(1, obj.NestedList.Count)
48 Вызывает Assert.AreEqual(123, obj.NestedList[0].Value)
```

<a id="sym-9435"></a>

## BgAgentDef

Source/Programs/Shared/EpicGames.BuildGraph/BgAgentDef.cs, строка 40 · method

```
BgAgentDef(string name)
```

Границы Ctags · строки 40–43

```
42 Записывает в Name значение name
```

<a id="sym-9436"></a>

## Deserialize

Source/Programs/Shared/EpicGames.BuildGraph/BgAgentDef.cs, строка 49 · method

```
Deserialize(BgObjectDef<BgAgentDef> obj)
```

AST · строки 49–54

```
51 Объявляет — BgAgentDef agent = new(obj.Get(x => x.Name, ""));
52 Вызывает obj.CopyTo(agent)
53 Возвращает agent
```

<a id="sym-9437"></a>

## BgAggregateDef

Source/Programs/Shared/EpicGames.BuildGraph/BgAggregateDef.cs, строка 26 · method

```
BgAggregateDef(string name)
```

Границы Ctags · строки 26–29

```
28 Записывает в Name значение name
```

<a id="sym-9438"></a>

## ToString

Source/Programs/Shared/EpicGames.BuildGraph/BgAggregateDef.cs, строка 35 · method

```
ToString()
```

AST · строки 35–38

```
37 Возвращает Name
```

<a id="sym-9439"></a>

## BgAggregateExpressionDef

Source/Programs/Shared/EpicGames.BuildGraph/BgAggregateDef.cs, строка 61 · method

```
BgAggregateExpressionDef(string name)
```

Границы Ctags · строки 61–64

```
63 Записывает в Name значение name
```

<a id="sym-9440"></a>

## ToAggregateDef

Source/Programs/Shared/EpicGames.BuildGraph/BgAggregateDef.cs, строка 70 · method

```
ToAggregateDef()
```

AST · строки 70–75

```
72 Объявляет — BgAggregateDef aggregate = new(Name);
73 Вызывает aggregate.RequiredNodes.UnionWith(RequiredNodes)
74 Возвращает aggregate
```

<a id="sym-9441"></a>

## Deserialize

Source/Programs/Shared/EpicGames.BuildGraph/BgAggregateDef.cs, строка 81 · method

```
Deserialize(BgObjectDef<BgAggregateExpressionDef> obj)
```

AST · строки 81–86

```
83 Объявляет — BgAggregateExpressionDef aggregate = new(obj.Get(x => x.Name, ""));
84 Вызывает obj.CopyTo(aggregate)
85 Возвращает aggregate
```

<a id="sym-9442"></a>

## BgAnnotationDef

Source/Programs/Shared/EpicGames.BuildGraph/BgAnnotationDef.cs, строка 23 · method

```
BgAnnotationDef(string name, string value)
```

Границы Ctags · строки 23–27

```
25 Записывает в Name значение name
26 Записывает в Value значение value
```

<a id="sym-9443"></a>

## ToString

Source/Programs/Shared/EpicGames.BuildGraph/BgAnnotationDef.cs, строка 32 · method

```
ToString()
```

AST · строки 32–35

```
34 Возвращает Name
```

<a id="sym-9444"></a>

## BgArtifactDef

Source/Programs/Shared/EpicGames.BuildGraph/BgArtifactDef.cs, строка 63 · method

```
BgArtifactDef(string name, string? type, string? description, string? basePath, string? nodeName, string? tagName, IReadOnlyList<string> keys, IReadOnlyList<string> metadata)
```

Границы Ctags · строки 63–73

```
65 Записывает в Name значение name
66 Записывает в Type значение type
67 Записывает в Description значение description
68 Записывает в BasePath значение basePath
69 Записывает в NodeName значение nodeName
70 Записывает в TagName значение tagName
71 Записывает в Keys значение keys
72 Записывает в Metadata значение metadata
```

<a id="sym-9445"></a>

## ToString

Source/Programs/Shared/EpicGames.BuildGraph/BgArtifactDef.cs, строка 79 · method

```
ToString()
```

AST · строки 79–82

```
81 Возвращает Name
```

<a id="sym-9446"></a>

## BgBadgeDef

Source/Programs/Shared/EpicGames.BuildGraph/BgBadgeDef.cs, строка 38 · method

```
BgBadgeDef(string inName, string inProject, int inChange)
```

Границы Ctags · строки 38–43

```
40 Записывает в Name значение inName
41 Записывает в Project значение inProject
42 Записывает в Change значение inChange
```

<a id="sym-9447"></a>

## ToString

Source/Programs/Shared/EpicGames.BuildGraph/BgBadgeDef.cs, строка 49 · method

```
ToString()
```

AST · строки 49–52

```
51 Возвращает Name
```

<a id="sym-9448"></a>

## WriteOpcode

Source/Programs/Shared/EpicGames.BuildGraph/BgBytecodeWriter.cs, строка 14 · method

```
WriteOpcode(BgOpcode opcode)
```

Явное объявление · строки 14–14

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-9449"></a>

## WriteString

Source/Programs/Shared/EpicGames.BuildGraph/BgBytecodeWriter.cs, строка 20 · method

```
WriteString(string str)
```

Явное объявление · строки 20–20

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-9450"></a>

## WriteName

Source/Programs/Shared/EpicGames.BuildGraph/BgBytecodeWriter.cs, строка 26 · method

```
WriteName(string name)
```

Явное объявление · строки 26–26

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-9451"></a>

## WriteSignedInteger

Source/Programs/Shared/EpicGames.BuildGraph/BgBytecodeWriter.cs, строка 32 · method

```
WriteSignedInteger(long value)
```

Явное объявление · строки 32–32

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-9452"></a>

## WriteUnsignedInteger

Source/Programs/Shared/EpicGames.BuildGraph/BgBytecodeWriter.cs, строка 38 · method

```
WriteUnsignedInteger(int value)
```

AST · строки 38–38

```
38 Результат выражения — WriteUnsignedInteger((ulong)value)
```

<a id="sym-9453"></a>

## WriteUnsignedInteger

Source/Programs/Shared/EpicGames.BuildGraph/BgBytecodeWriter.cs, строка 44 · method

```
WriteUnsignedInteger(ulong value)
```

Явное объявление · строки 44–44

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-9454"></a>

## WriteExpr

Source/Programs/Shared/EpicGames.BuildGraph/BgBytecodeWriter.cs, строка 50 · method

```
WriteExpr(BgExpr expr)
```

Явное объявление · строки 50–50

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-9455"></a>

## WriteExprAsFragment

Source/Programs/Shared/EpicGames.BuildGraph/BgBytecodeWriter.cs, строка 56 · method

```
WriteExprAsFragment(BgExpr expr)
```

Явное объявление · строки 56–56

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-9456"></a>

## WriteThunk

Source/Programs/Shared/EpicGames.BuildGraph/BgBytecodeWriter.cs, строка 62 · method

```
WriteThunk(BgThunkDef thunk)
```

Явное объявление · строки 62–62

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-9457"></a>

## Equals

Source/Programs/Shared/EpicGames.BuildGraph/BgCompiler.cs, строка 30 · method

```
Equals([AllowNull] object x, [AllowNull] object y)
```

AST · строки 30–30

```
30 Результат выражения — ReferenceEquals(x, y)
```

<a id="sym-9458"></a>

## FragmentCollector

Source/Programs/Shared/EpicGames.BuildGraph/BgCompiler.cs, строка 42 · method

```
FragmentCollector(List<BgExpr> fragments, Dictionary<BgExpr, int> exprToFragmentIdx)
```

Границы Ctags · строки 42–46

```
44 Записывает в _fragments значение fragments
45 Записывает в _exprToFragmentIndex значение exprToFragmentIdx
```

<a id="sym-9459"></a>

## WriteExpr

Source/Programs/Shared/EpicGames.BuildGraph/BgCompiler.cs, строка 49 · method

```
WriteExpr(BgExpr expr)
```

AST · строки 49–63

```
51 Если (expr.Flags & BgExprFlags.ForceFragment) != 0 && false
53   Вызывает RegisterFragment(expr)
55 Иначе
55   Если _uniqueExprs.Add(expr) || (expr.Flags & BgExprFlags.NotInterned) != 0
57     Вызывает expr.Write(this)
60   Иначе
61     Вызывает RegisterFragment(expr)
```

<a id="sym-9460"></a>

## WriteExprAsFragment

Source/Programs/Shared/EpicGames.BuildGraph/BgCompiler.cs, строка 66 · method

```
WriteExprAsFragment(BgExpr expr)
```

AST · строки 66–74

```
68 Вызывает RegisterFragment(expr)
70 Если _uniqueExprs.Add(expr)
72   Вызывает expr.Write(this)
```

<a id="sym-9461"></a>

## RegisterFragment

Source/Programs/Shared/EpicGames.BuildGraph/BgCompiler.cs, строка 80 · method

```
RegisterFragment(BgExpr expr)
```

AST · строки 80–88

```
82 Если !_exprToFragmentIndex.ContainsKey(expr)
84   Объявляет — int index = _exprToFragmentIndex.Count;
85   Вызывает _fragments.Add(expr)
86   Записывает в _exprToFragmentIndex[expr] значение index
```

<a id="sym-9462"></a>

## WriteOpcode

Source/Programs/Shared/EpicGames.BuildGraph/BgCompiler.cs, строка 91 · method

```
WriteOpcode(BgOpcode opcode)
```

AST · строки 91–91

```
91 Пустое тело функции.
```

<a id="sym-9463"></a>

## WriteName

Source/Programs/Shared/EpicGames.BuildGraph/BgCompiler.cs, строка 94 · method

```
WriteName(string str)
```

AST · строки 94–94

```
94 Пустое тело функции.
```

<a id="sym-9464"></a>

## WriteString

Source/Programs/Shared/EpicGames.BuildGraph/BgCompiler.cs, строка 97 · method

```
WriteString(string str)
```

AST · строки 97–97

```
97 Пустое тело функции.
```

<a id="sym-9465"></a>

## WriteSignedInteger

Source/Programs/Shared/EpicGames.BuildGraph/BgCompiler.cs, строка 100 · method

```
WriteSignedInteger(long value)
```

AST · строки 100–100

```
100 Пустое тело функции.
```

<a id="sym-9466"></a>

## WriteUnsignedInteger

Source/Programs/Shared/EpicGames.BuildGraph/BgCompiler.cs, строка 103 · method

```
WriteUnsignedInteger(ulong value)
```

AST · строки 103–103

```
103 Пустое тело функции.
```

<a id="sym-9467"></a>

## WriteThunk

Source/Programs/Shared/EpicGames.BuildGraph/BgCompiler.cs, строка 106 · method

```
WriteThunk(BgThunkDef handler)
```

AST · строки 106–106

```
106 Пустое тело функции.
```

<a id="sym-9468"></a>

## ForwardWriter

Source/Programs/Shared/EpicGames.BuildGraph/BgCompiler.cs, строка 117 · method

```
ForwardWriter(ByteArrayBuilder builder, Dictionary<BgExpr, int> exprToFragmentIdx, List<string> names, List<BgThunkDef> thunks)
```

Границы Ctags · строки 117–128

```
119 Записывает в _builder значение builder
120 Записывает в _exprToFragmentIdx значение exprToFragmentIdx
121 Записывает в _names значение names
122 Записывает в _thunks значение thunks
124 Цикл — for (int idx = 0; idx < _names.Count; idx++)
126   Записывает в _nameToIndex[_names[idx]] значение idx
```

<a id="sym-9469"></a>

## WriteExpr

Source/Programs/Shared/EpicGames.BuildGraph/BgCompiler.cs, строка 131 · method

```
WriteExpr(BgExpr expr)
```

AST · строки 131–143

```
133 Объявляет — int index;
134 Если _exprToFragmentIdx.TryGetValue(expr, out index)
136   Вызывает WriteOpcode(BgOpcode.Jump)
137   Вызывает WriteUnsignedInteger((ulong)index)
140 Иначе
141   Вызывает expr.Write(this)
```

<a id="sym-9470"></a>

## WriteExprAsFragment

Source/Programs/Shared/EpicGames.BuildGraph/BgCompiler.cs, строка 146 · method

```
WriteExprAsFragment(BgExpr expr)
```

AST · строки 146–149

```
148 Вызывает WriteUnsignedInteger(_exprToFragmentIdx[expr])
```

<a id="sym-9471"></a>

## WriteOpcode

Source/Programs/Shared/EpicGames.BuildGraph/BgCompiler.cs, строка 152 · method

```
WriteOpcode(BgOpcode opcode)
```

AST · строки 152–155

```
154 Вызывает _builder.WriteUInt8((byte)opcode)
```

<a id="sym-9472"></a>

## WriteName

Source/Programs/Shared/EpicGames.BuildGraph/BgCompiler.cs, строка 158 · method

```
WriteName(string name)
```

AST · строки 158–168

```
160 Объявляет — int index;
161 Если !_nameToIndex.TryGetValue(name, out index)
163   Записывает в index значение _names.Count
164   Вызывает _names.Add(name)
165   Вызывает _nameToIndex.Add(name, index)
167 Вызывает WriteUnsignedInteger((ulong)index)
```

<a id="sym-9473"></a>

## WriteString

Source/Programs/Shared/EpicGames.BuildGraph/BgCompiler.cs, строка 171 · method

```
WriteString(string str)
```

AST · строки 171–179

```
173 Объявляет — int textLength = Encoding.UTF8.GetByteCount(str);
174 Объявляет — int lengthLength = VarInt.MeasureUnsigned(textLength);
176 Объявляет — Span<byte> buffer = _builder.GetSpanAndAdvance(lengthLength + textLength);
177 Вызывает VarInt.WriteUnsigned(buffer, textLength)
178 Вызывает Encoding.UTF8.GetBytes(str, buffer.Slice(lengthLength))
```

<a id="sym-9474"></a>

## WriteSignedInteger

Source/Programs/Shared/EpicGames.BuildGraph/BgCompiler.cs, строка 182 · method

```
WriteSignedInteger(long value)
```

AST · строки 182–182

```
182 Результат выражения — _builder.WriteSignedVarInt(value)
```

<a id="sym-9475"></a>

## WriteUnsignedInteger

Source/Programs/Shared/EpicGames.BuildGraph/BgCompiler.cs, строка 185 · method

```
WriteUnsignedInteger(ulong value)
```

AST · строки 185–185

```
185 Результат выражения — _builder.WriteUnsignedVarInt(value)
```

<a id="sym-9476"></a>

## WriteThunk

Source/Programs/Shared/EpicGames.BuildGraph/BgCompiler.cs, строка 188 · method

```
WriteThunk(BgThunkDef thunk)
```

AST · строки 188–192

```
190 Вызывает _builder.WriteUnsignedVarInt(_thunks.Count)
191 Вызывает _thunks.Add(thunk)
```

<a id="sym-9477"></a>

## Compile

Source/Programs/Shared/EpicGames.BuildGraph/BgCompiler.cs, строка 200 · method

```
Compile(BgExpr expr)
```

AST · строки 200–236

```
202 Объявляет — List<BgExpr> fragments = [];
203 Объявляет — Dictionary<BgExpr, int> exprToFragmentIndex = new(ReferenceEqualityComparer.Instance);
206 Объявляет — FragmentCollector collector = new(fragments, exprToFragmentIndex);
207 Вызывает collector.WriteExprAsFragment(expr)
210 Объявляет — ByteArrayBuilder code = new();
211 Объявляет — List<int> fragmentLengths = new(fragments.Count);
213 Объявляет — List<BgThunkDef> thunks = [];
214 Объявляет — List<string> names = [];
216 Объявляет — ForwardWriter writer = new(code, exprToFragmentIndex, names, thunks);
217 Цикл — for (int idx = 0; idx < fragments.Count; idx++)
219   Объявляет — int fragmentOffset = code.Length;
220   Вызывает fragments[idx].Write(writer)
221   Вызывает fragmentLengths.Add(code.Length - fragmentOffset)
225 Объявляет — ByteArrayBuilder header = new();
226 Вызывает header.WriteUnsignedVarInt((int)BgBytecodeVersion.Current)
227 Вызывает header.WriteVariableLengthArray(names, x => header.WriteString(x))
228 Вызывает header.WriteVariableLengthArray(fragmentLengths, x => header.WriteUnsignedVarInt(x))
231 Объявляет — byte[] output = new byte[header.Length + code.Length];
232 Вызывает header.CopyTo(output)
233 Вызывает code.CopyTo(output.AsSpan(header.Length))
235 Возвращает (output, thunks.ToArray())
```

<a id="sym-9478"></a>

## BgContext

Source/Programs/Shared/EpicGames.BuildGraph/BgContext.cs, строка 50 · method

```
BgContext(Dictionary<string, FileSet> tagNameToFileSet)
```

Границы Ctags · строки 50–53

```
52 Записывает в _tagNameToFileSet значение tagNameToFileSet
```

<a id="sym-9479"></a>

## Get

Source/Programs/Shared/EpicGames.BuildGraph/BgContext.cs, строка 104 · method

```
Get(BgFileSet fileSet)
```

AST · строки 104–116

```
106 Объявляет — FileSet result = FileSet.Empty;
108 Объявляет — BgFileSetInputExpr input = (BgFileSetInputExpr)fileSet;
109 Перебор — foreach (BgNodeOutput output in input.Outputs)
111   Объявляет — FileSet set = _tagNameToFileSet[output.TagName];
112   Записывает в result значение FileSet.Union(result, set)
115 Возвращает result
```

<a id="sym-9480"></a>

## Get

Source/Programs/Shared/EpicGames.BuildGraph/BgContext.cs, строка 123 · method

```
Get(BgList<BgFileSet> fileSets)
```

AST · строки 123–131

```
125 Объявляет — FileSet result = FileSet.Empty;
126 Перебор — foreach (BgFileSet fileSet in ((BgListConstantExpr<BgFileSet>)fileSets).Value)
128   Обновляет result операцией += с Get(fileSet)
130 Возвращает result
```

<a id="sym-9481"></a>

## BgDiagnosticDef

Source/Programs/Shared/EpicGames.BuildGraph/BgDiagnosticDef.cs, строка 47 · method

```
BgDiagnosticDef(string file, int line, LogLevel level, string message, bool reportOnExecution, string[] reportOnNodes)
```

Границы Ctags · строки 47–55

```
49 Записывает в File значение file
50 Записывает в Line значение line
51 Записывает в Level значение level
52 Записывает в Message значение message
53 Записывает в ReportOnExecution значение reportOnExecution
54 Записывает в ReportOnNodes значение reportOnNodes
```

<a id="sym-9482"></a>

## BgGraphDef

Source/Programs/Shared/EpicGames.BuildGraph/BgGraphDef.cs, строка 106 · method

```
BgGraphDef()
```

Границы Ctags · строки 106–108

```
107 Пустое тело функции.
```

<a id="sym-9483"></a>

## ContainsName

Source/Programs/Shared/EpicGames.BuildGraph/BgGraphDef.cs, строка 115 · method

```
ContainsName(string name)
```

AST · строки 115–118

```
117 Возвращает NameToNode.ContainsKey(name) || NameToReport.ContainsKey(name) || NameToAggregate.ContainsKey(name)
```

<a id="sym-9484"></a>

## GetAllDiagnostics

Source/Programs/Shared/EpicGames.BuildGraph/BgGraphDef.cs, строка 124 · method

```
GetAllDiagnostics()
```

AST · строки 124–136

```
126 Объявляет — List<BgDiagnosticDef> diagnostics = [.. Diagnostics];
127 Перебор — foreach (BgAgentDef agent in Agents)
129   Вызывает diagnostics.AddRange(agent.Diagnostics)
130   Перебор — foreach (BgNodeDef node in agent.Nodes)
132     Вызывает diagnostics.AddRange(node.Diagnostics)
135 Возвращает diagnostics
```

<a id="sym-9485"></a>

## TryResolveReference

Source/Programs/Shared/EpicGames.BuildGraph/BgGraphDef.cs, строка 144 · method

```
TryResolveReference(string name, [NotNullWhen(true)] out BgNodeDef[]? outNodes)
```

AST · строки 144–187

```
147 Если name.StartsWith('#')
150   Объявляет — BgNodeOutput? output;
151   Если TagNameToNodeOutput.TryGetValue(name, out output)
153     Записывает в outNodes значение [output.ProducingNode]
154     Возвращает true
158 Иначе
160   Объявляет — BgNodeDef? node;
161   Если NameToNode.TryGetValue(name, out node)
163     Записывает в outNodes значение [node]
164     Возвращает true
168   Объявляет — BgAggregateDef? aggregate;
169   Если NameToAggregate.TryGetValue(name, out aggregate)
171     Записывает в outNodes значение [.. aggregate.RequiredNodes]
172     Возвращает true
176   Объявляет — BgAgentDef? agent;
177   Если NameToAgent.TryGetValue(name, out agent)
179     Записывает в outNodes значение [.. agent.Nodes]
180     Возвращает true
185 Записывает в outNodes значение null
186 Возвращает false
```

<a id="sym-9486"></a>

## TryResolveInputReference

Source/Programs/Shared/EpicGames.BuildGraph/BgGraphDef.cs, строка 195 · method

```
TryResolveInputReference(string name, [NotNullWhen(true)] out BgNodeOutput[]? outOutputs)
```

AST · строки 195–227

```
198 Если name.StartsWith('#')
201   Если TagNameToNodeOutput.TryGetValue(name, out BgNodeOutput? output)
203     Записывает в outOutputs значение [output]
204     Возвращает true
208 Иначе
210   Если NameToNode.TryGetValue(name, out BgNodeDef? node)
212     Записывает в outOutputs значение [.. node.Outputs.Union(node.Inputs).Union(node.OptionalInputs)]
213     Возвращает true
217   Если NameToAggregate.TryGetValue(name, out BgAggregateDef? aggregate)
219     Записывает в outOutputs значение [.. aggregate.RequiredNodes.SelectMany(x => x.Outputs.Union(x.Inputs).Union(x.OptionalInputs)).Distinct()]
220     Возвращает true
225 Записывает в outOutputs значение null
226 Возвращает false
```

<a id="sym-9487"></a>

## AddDependencies

Source/Programs/Shared/EpicGames.BuildGraph/BgGraphDef.cs, строка 229 · method

```
AddDependencies(BgNodeDef node, HashSet<BgNodeDef> retainNodes)
```

AST · строки 229–243

```
231 Если retainNodes.Add(node)
233   Перебор — foreach (BgNodeDef inputDependency in node.InputDependencies)
235     Вызывает AddDependencies(inputDependency, retainNodes)
238   Перебор — foreach (BgNodeDef optionalInputDependency in node.OptionalInputDependencies)
240     Вызывает AddDependencies(optionalInputDependency, retainNodes)
```

<a id="sym-9488"></a>

## Select

Source/Programs/Shared/EpicGames.BuildGraph/BgGraphDef.cs, строка 249 · method

```
Select(IEnumerable<BgNodeDef> targetNodes)
```

AST · строки 249–318

```
252 Объявляет — HashSet<BgNodeDef> retainNodes = [];
253 Перебор — foreach (BgNodeDef targetNode in targetNodes)
255   Вызывает AddDependencies(targetNode, retainNodes)
259 Перебор — foreach (BgAgentDef agent in Agents)
261   Записывает в agent.Nodes значение [.. agent.Nodes.Where(x => retainNodes.Contains(x))]
265 Вызывает Agents.RemoveAll(x => x.Nodes.Count == 0)
268 Перебор — foreach (BgReport report in NameToReport.Values)
270   Вызывает report.Nodes.RemoveWhere(x => !retainNodes.Contains(x))
274 Записывает в NameToReport значение NameToReport.Where(x => x.Value.Nodes.Count > 0).ToDictionary(pair => pair.Key, pair => pair.Value, StringComparer.InvariantCultureIgnoreCase)
277 Перебор — foreach (BgNodeDef node in retainNodes)
279   Вызывает node.OrderDependencies.RemoveAll(x => !retainNodes.Contains(x))
283 Объявляет — Dictionary<string, BgAggregateDef> newNameToAggregate = new(NameToAggregate.Comparer);
284 Перебор — foreach (BgAggregateDef aggregate in NameToAggregate.Values)
286   Если aggregate.RequiredNodes.All(x => retainNodes.Contains(x))
288     Записывает в newNameToAggregate[aggregate.Name] значение aggregate
291 Записывает в NameToAggregate значение newNameToAggregate
294 Перебор — foreach (BgLabelDef label in Labels)
296   Вызывает label.RequiredNodes.RemoveWhere(x => !retainNodes.Contains(x))
297   Вызывает label.IncludedNodes.RemoveWhere(x => !retainNodes.Contains(x))
299 Вызывает Labels.RemoveAll(x => x.RequiredNodes.Count == 0)
302 Вызывает Badges.RemoveAll(x => x.Nodes.Any(y => !retainNodes.Contains(y)))
305 Объявляет — Dictionary<string, BgNodeOutput> newTagNameToNodeOutput = new(TagNameToNodeOutput.Comparer);
306 Перебор — foreach (BgNodeOutput output in Agents.SelectMany(x => x.Nodes).SelectMany(x => x.Outputs))
308   Вызывает newTagNameToNodeOutput.Add(output.TagName, output)
310 Записывает в TagNameToNodeOutput значение newTagNameToNodeOutput
313 Вызывает Artifacts.RemoveAll(x => x.TagName != null && !TagNameToNodeOutput.ContainsKey(x.TagName))
316 Объявляет — HashSet<string> newNodeNames = Agents.SelectMany(x => x.Nodes).Select(x => x.Name).ToHashSet(StringComparer.OrdinalIgnoreCase);
317 Вызывает Artifacts.RemoveAll(x => x.NodeName != null && !newNodeNames.Contains(x.NodeName))
```

<a id="sym-9489"></a>

## Export

Source/Programs/Shared/EpicGames.BuildGraph/BgGraphDef.cs, строка 325 · method

```
Export(FileReference file, HashSet<BgNodeDef> completedNodes)
```

AST · строки 325–436

```
328 Объявляет — HashSet<BgNodeDef> nodesToExecute = [];
329 Перебор — foreach (BgNodeDef node in Agents.SelectMany(x => x.Nodes))
331   Если !completedNodes.Contains(node)
333     Вызывает nodesToExecute.Add(node)
338 Область использования — using (JsonWriter jsonWriter = new(file.FullName))
340   Вызывает jsonWriter.WriteObjectStart()
343   Вызывает jsonWriter.WriteArrayStart("Groups")
344   Перебор — foreach (BgAgentDef agent in Agents)
346     Объявляет — BgNodeDef[] nodes = [.. agent.Nodes.Where(x => nodesToExecute.Contains(x))];
347     Если nodes.Length > 0
349       Вызывает jsonWriter.WriteObjectStart()
350       Вызывает jsonWriter.WriteValue("Name", agent.Name)
351       Вызывает jsonWriter.WriteArrayStart("Agent Types")
352       Перебор — foreach (string agentType in agent.PossibleTypes)
354         Вызывает jsonWriter.WriteValue(agentType)
356       Вызывает jsonWriter.WriteArrayEnd()
357       Вызывает jsonWriter.WriteArrayStart("Nodes")
358       Перебор — foreach (BgNodeDef node in nodes)
360         Вызывает jsonWriter.WriteObjectStart()
361         Вызывает jsonWriter.WriteValue("Name", node.Name)
362         Вызывает jsonWriter.WriteValue("DependsOn", String.Join(";", node.GetDirectOrderDependencies().Where(x => nodesToExecute.Contains(x))))
363         Вызывает jsonWriter.WriteValue("RunEarly", node.RunEarly)
364         Вызывает jsonWriter.WriteValue("AllowRetry", node.AllowRetry)
365         Вызывает jsonWriter.WriteObjectStart("Notify")
366         Вызывает jsonWriter.WriteValue("Default", String.Join(";", node.NotifyUsers))
367         Вызывает jsonWriter.WriteValue("Submitters", String.Join(";", node.NotifySubmitters))
368         Вызывает jsonWriter.WriteValue("Warnings", node.NotifyOnWarnings)
369         Вызывает jsonWriter.WriteObjectEnd()
370         Вызывает jsonWriter.WriteObjectEnd()
372       Вызывает jsonWriter.WriteArrayEnd()
373       Вызывает jsonWriter.WriteObjectEnd()
376   Вызывает jsonWriter.WriteArrayEnd()
379   Вызывает jsonWriter.WriteArrayStart("Badges")
380   Перебор — foreach (BgBadgeDef badge in Badges)
382     Объявляет — BgNodeDef[] dependencies = [.. badge.Nodes.Where(x => nodesToExecute.Contains(x))];
383     Если dependencies.Length > 0
386       Объявляет — HashSet<BgNodeDef> directDependencies = [.. dependencies];
387       Перебор — foreach (BgNodeDef dependency in dependencies)
389         Вызывает directDependencies.ExceptWith(dependency.OrderDependencies)
392       Вызывает jsonWriter.WriteObjectStart()
393       Вызывает jsonWriter.WriteValue("Name", badge.Name)
394       Если !String.IsNullOrEmpty(badge.Project)
396         Вызывает jsonWriter.WriteValue("Project", badge.Project)
398       Если badge.Change != 0
400         Вызывает jsonWriter.WriteValue("Change", badge.Change)
402       Вызывает jsonWriter.WriteValue("AllDependencies", String.Join(";", Agents.SelectMany(x => x.Nodes).Where(x => dependencies.Contains(x)).Select(x => x.Name)))
403       Вызывает jsonWriter.WriteValue("DirectDependencies", String.Join(";", directDependencies.Select(x => x.Name)))
404       Вызывает jsonWriter.WriteObjectEnd()
407   Вызывает jsonWriter.WriteArrayEnd()
410   Вызывает jsonWriter.WriteArrayStart("Reports")
411   Перебор — foreach (BgReport report in NameToReport.Values)
413     Объявляет — BgNodeDef[] dependencies = [.. report.Nodes.Where(x => nodesToExecute.Contains(x))];
414     Если dependencies.Length > 0
417       Объявляет — HashSet<BgNodeDef> directDependencies = [.. dependencies];
418       Перебор — foreach (BgNodeDef dependency in dependencies)
420         Вызывает directDependencies.ExceptWith(dependency.OrderDependencies)
423       Вызывает jsonWriter.WriteObjectStart()
424       Вызывает jsonWriter.WriteValue("Name", report.Name)
425       Вызывает jsonWriter.WriteValue("AllDependencies", String.Join(";", Agents.SelectMany(x => x.Nodes).Where(x => dependencies.Contains(x)).Select(x => x.Name)))
426       Вызывает jsonWriter.WriteValue("DirectDependencies", String.Join(";", directDependencies.Select(x => x.Name)))
427       Вызывает jsonWriter.WriteValue("Notify", String.Join(";", report.NotifyUsers))
428       Вызывает jsonWriter.WriteValue("IsTrigger", false)
429       Вызывает jsonWriter.WriteObjectEnd()
432   Вызывает jsonWriter.WriteArrayEnd()
434   Вызывает jsonWriter.WriteObjectEnd()
```

<a id="sym-9490"></a>

## ExportForHorde

Source/Programs/Shared/EpicGames.BuildGraph/BgGraphDef.cs, строка 442 · method

```
ExportForHorde(FileReference file)
```

AST · строки 442–662

```
444 Вызывает DirectoryReference.CreateDirectory(file.Directory)
445 Область использования — using (JsonWriter jsonWriter = new(file.FullName))
447   Вызывает jsonWriter.WriteObjectStart()
449   Вызывает jsonWriter.WriteArrayStart("Artifacts")
450   Перебор — foreach (BgArtifactDef artifact in Artifacts)
452     Вызывает jsonWriter.WriteObjectStart()
453     Вызывает jsonWriter.WriteValue("Name", artifact.Name)
454     Если !String.IsNullOrEmpty(artifact.Type)
456       Вызывает jsonWriter.WriteValue("Type", artifact.Type)
458     Если !String.IsNullOrEmpty(artifact.Description)
460       Вызывает jsonWriter.WriteValue("Description", artifact.Description)
462     Если !String.IsNullOrEmpty(artifact.BasePath)
464       Вызывает jsonWriter.WriteValue("BasePath", artifact.BasePath)
467     Если artifact.Keys.Count > 0
469       Вызывает jsonWriter.WriteArrayStart("Keys")
470       Перебор — foreach (string key in artifact.Keys)
472         Вызывает jsonWriter.WriteValue(key)
474       Вызывает jsonWriter.WriteArrayEnd()
477     Если artifact.Metadata.Count > 0
479       Вызывает jsonWriter.WriteArrayStart("Metadata")
480       Перебор — foreach (string metadata in artifact.Metadata)
482         Вызывает jsonWriter.WriteValue(metadata)
484       Вызывает jsonWriter.WriteArrayEnd()
487     Если !String.IsNullOrEmpty(artifact.NodeName)
489       Вызывает jsonWriter.WriteValue("NodeName", artifact.NodeName)
491     Если !String.IsNullOrEmpty(artifact.TagName)
493       Вызывает jsonWriter.WriteValue("OutputName", artifact.TagName)
496     Вызывает jsonWriter.WriteObjectEnd()
498   Вызывает jsonWriter.WriteArrayEnd()
500   Вызывает jsonWriter.WriteArrayStart("Groups")
501   Перебор — foreach (BgAgentDef agent in Agents)
503     Вызывает jsonWriter.WriteObjectStart()
504     Вызывает jsonWriter.WriteArrayStart("Types")
505     Перебор — foreach (string possibleType in agent.PossibleTypes)
507       Вызывает jsonWriter.WriteValue(possibleType)
509     Вызывает jsonWriter.WriteArrayEnd()
510     Вызывает jsonWriter.WriteArrayStart("Nodes")
511     Перебор — foreach (BgNodeDef node in agent.Nodes)
513       Вызывает jsonWriter.WriteObjectStart()
514       Вызывает jsonWriter.WriteValue("Name", node.Name)
515       Вызывает jsonWriter.WriteValue("RunEarly", node.RunEarly)
516       Вызывает jsonWriter.WriteValue("AllowRetry", node.AllowRetry)
517       Вызывает jsonWriter.WriteValue("Warnings", node.NotifyOnWarnings)
519       Вызывает jsonWriter.WriteArrayStart("Inputs")
520       Перебор — foreach (BgNodeOutput input in node.Inputs)
522         Вызывает jsonWriter.WriteValue(input.TagName)
524       Вызывает jsonWriter.WriteArrayEnd()
526       Вызывает jsonWriter.WriteArrayStart("OptionalInputs")
527       Перебор — foreach (BgNodeOutput optionalInput in node.OptionalInputs)
529         Вызывает jsonWriter.WriteValue(optionalInput.TagName)
531       Вызывает jsonWriter.WriteArrayEnd()
533       Вызывает jsonWriter.WriteArrayStart("Outputs")
534       Перебор — foreach (BgNodeOutput output in node.Outputs)
536         Вызывает jsonWriter.WriteValue(output.TagName)
538       Вызывает jsonWriter.WriteArrayEnd()
540       Вызывает jsonWriter.WriteArrayStart("InputDependencies")
541       Перебор — foreach (string inputDependency in node.GetDirectInputDependencies().Select(x => x.Name))
543         Вызывает jsonWriter.WriteValue(inputDependency)
545       Вызывает jsonWriter.WriteArrayEnd()
547       Вызывает jsonWriter.WriteArrayStart("OptionalInputDependencies")
548       Перебор — foreach (string optionalInputDependency in node.GetDirectOptionalInputDependencies().Select(x => x.Name))
550         Вызывает jsonWriter.WriteValue(optionalInputDependency)
552       Вызывает jsonWriter.WriteArrayEnd()
554       Вызывает jsonWriter.WriteArrayStart("OrderDependencies")
555       Перебор — foreach (string orderDependency in node.GetDirectOrderDependencies().Select(x => x.Name))
557         Вызывает jsonWriter.WriteValue(orderDependency)
559       Вызывает jsonWriter.WriteArrayEnd()
561       Вызывает jsonWriter.WriteObjectStart("Annotations")
562       Перебор — foreach (BgAnnotationDef annotation in node.Annotations)
564         Вызывает jsonWriter.WriteValue(annotation.Name, annotation.Value)
566       Вызывает jsonWriter.WriteObjectEnd()
568       Вызывает jsonWriter.WriteObjectEnd()
570     Вызывает jsonWriter.WriteArrayEnd()
571     Вызывает jsonWriter.WriteObjectEnd()
573   Вызывает jsonWriter.WriteArrayEnd()
575   Вызывает jsonWriter.WriteArrayStart("Aggregates")
576   Перебор — foreach (BgAggregateDef aggregate in NameToAggregate.Values)
578     Вызывает jsonWriter.WriteObjectStart()
579     Вызывает jsonWriter.WriteValue("Name", aggregate.Name)
580     Вызывает jsonWriter.WriteArrayStart("Nodes")
581     Перебор — foreach (BgNodeDef requiredNode in aggregate.RequiredNodes.OrderBy(x => x.Name))
583       Вызывает jsonWriter.WriteValue(requiredNode.Name)
585     Вызывает jsonWriter.WriteArrayEnd()
586     Вызывает jsonWriter.WriteObjectEnd()
588   Вызывает jsonWriter.WriteArrayEnd()
590   Вызывает jsonWriter.WriteArrayStart("Labels")
591   Перебор — foreach (BgLabelDef label in Labels)
593     Вызывает jsonWriter.WriteObjectStart()
594     Если !String.IsNullOrEmpty(label.DashboardName)
596       Вызывает jsonWriter.WriteValue("Name", label.DashboardName)
598     Если !String.IsNullOrEmpty(label.DashboardCategory)
600       Вызывает jsonWriter.WriteValue("Category", label.DashboardCategory)
602     Если !String.IsNullOrEmpty(label.UgsBadge)
604       Вызывает jsonWriter.WriteValue("UgsBadge", label.UgsBadge)
606     Если !String.IsNullOrEmpty(label.UgsProject)
608       Вызывает jsonWriter.WriteValue("UgsProject", label.UgsProject)
610     Если label.Change != BgLabelChange.Current
612       Вызывает jsonWriter.WriteValue("Change", label.Change.ToString())
615     Вызывает jsonWriter.WriteArrayStart("RequiredNodes")
616     Перебор — foreach (BgNodeDef requiredNode in label.RequiredNodes.OrderBy(x => x.Name))
618       Вызывает jsonWriter.WriteValue(requiredNode.Name)
620     Вызывает jsonWriter.WriteArrayEnd()
621     Вызывает jsonWriter.WriteArrayStart("IncludedNodes")
622     Перебор — foreach (BgNodeDef includedNode in label.IncludedNodes.OrderBy(x => x.Name))
624       Вызывает jsonWriter.WriteValue(includedNode.Name)
626     Вызывает jsonWriter.WriteArrayEnd()
627     Вызывает jsonWriter.WriteObjectEnd()
629   Вызывает jsonWriter.WriteArrayEnd()
631   Вызывает jsonWriter.WriteArrayStart("Badges")
632   Перебор — foreach (BgBadgeDef badge in Badges)
634     Объявляет — HashSet<BgNodeDef> dependencies = badge.Nodes;
635     Если dependencies.Count > 0
638       Объявляет — HashSet<BgNodeDef> directDependencies = [.. dependencies];
639       Перебор — foreach (BgNodeDef dependency in dependencies)
641         Вызывает directDependencies.ExceptWith(dependency.OrderDependencies)
644       Вызывает jsonWriter.WriteObjectStart()
645       Вызывает jsonWriter.WriteValue("Name", badge.Name)
646       Если !String.IsNullOrEmpty(badge.Project)
648         Вызывает jsonWriter.WriteValue("Project", badge.Project)
650       Если badge.Change != 0
652         Вызывает jsonWriter.WriteValue("Change", badge.Change)
654       Вызывает jsonWriter.WriteValue("Dependencies", String.Join(";", directDependencies.Select(x => x.Name)))
655       Вызывает jsonWriter.WriteObjectEnd()
658   Вызывает jsonWriter.WriteArrayEnd()
660   Вызывает jsonWriter.WriteObjectEnd()
```

<a id="sym-9491"></a>

## Print

Source/Programs/Shared/EpicGames.BuildGraph/BgGraphDef.cs, строка 670 · method

```
Print(HashSet<BgNodeDef> completedNodes, GraphPrintOptions printOptions, ILogger logger)
```

AST · строки 670–788

```
673 Если (printOptions & GraphPrintOptions.ShowCommandLineOptions) != 0
676   Объявляет — List<KeyValuePair<string, string>> parameters = [];
677   Перебор — foreach (BgOptionDef option in Options)
679     Объявляет — string name = String.Format("-set:{0}=...", option.Name);
681     Объявляет — StringBuilder description = new(option.Description);
683     Объявляет — string? defaultValue = null;
684     Если option is BgBoolOptionDef boolOption
686       Записывает в defaultValue значение boolOption.DefaultValue.ToString()
688     Иначе
688       Если option is BgIntOptionDef intOption
690         Записывает в defaultValue значение intOption.DefaultValue.ToString()
692       Иначе
692         Если option is BgStringOptionDef stringOption
694           Записывает в defaultValue значение stringOption.DefaultValue
697     Если !String.IsNullOrEmpty(defaultValue)
699       Вызывает description.AppendFormat(" (Default: {0})", defaultValue)
702     Вызывает parameters.Add(new KeyValuePair<string, string>(name, description.ToString()))
706   Если parameters.Count > 0
708     Вызывает logger.LogInformation("")
709     Вызывает logger.LogInformation("Options:")
710     Вызывает logger.LogInformation("")
712     Объявляет — List<string> lines = [];
713     Вызывает HelpUtils.FormatTable(parameters, 4, 24, HelpUtils.WindowWidth - 20, lines)
715     Перебор — foreach (string line in lines)
717       Вызывает logger.Log(LogLevel.Information, "{Line}", line)
723 Вызывает logger.LogInformation("")
724 Вызывает logger.LogInformation("Graph:")
725 Перебор — foreach (BgAgentDef agent in Agents)
727   Вызывает logger.LogInformation("        Agent: {Name} ({Types})", agent.Name, String.Join(";", agent.PossibleTypes))
728   Перебор — foreach (BgNodeDef node in agent.Nodes)
730     Вызывает logger.LogInformation("            Node: {Name}{Type}{Retry}", node.Name, completedNodes.Contains(node) ? " (completed)" : node.RunEarly ? " (early)" : "", !node.AllowRetry ? " (retry disabled)" : "")
731     Если printOptions.HasFlag(GraphPrintOptions.ShowDependencies)
733       Объявляет — HashSet<BgNodeDef> inputDependencies = [.. node.GetDirectInputDependencies()];
734       Перебор — foreach (BgNodeDef inputDependency in inputDependencies)
736         Вызывает logger.LogInformation("                input> {Name}", inputDependency.Name)
738       Объявляет — HashSet<BgNodeDef> optionalInputDependencies = [.. node.GetDirectOptionalInputDependencies()];
739       Перебор — foreach (BgNodeDef optionalInputDependency in optionalInputDependencies)
741         Вызывает logger.LogInformation("                optional> {Name}", optionalInputDependency.Name)
743       Объявляет — HashSet<BgNodeDef> orderDependencies = [.. node.GetDirectOrderDependencies()];
744       Перебор — foreach (BgNodeDef orderDependency in orderDependencies.Except(inputDependencies).Except(optionalInputDependencies))
746         Вызывает logger.LogInformation("                after> {Name}", orderDependency.Name)
749     Если printOptions.HasFlag(GraphPrintOptions.ShowNotifications)
751       Объявляет — string label = node.NotifyOnWarnings ? "warnings" : "errors";
752       Перебор — foreach (string user in node.NotifyUsers)
754         Вызывает logger.LogInformation("                {Name}> {User}", label, user)
756       Перебор — foreach (string submitter in node.NotifySubmitters)
758         Вызывает logger.LogInformation("                {Name}> submitters to {Submitter}", label, submitter)
763 Вызывает logger.LogInformation("")
766 Объявляет — BgAggregateDef[] aggregates = [.. NameToAggregate.Values.OrderBy(x => x.Name)];
767 Если aggregates.Length > 0
769   Вызывает logger.LogInformation("Aggregates:")
770   Перебор — foreach (string aggregateName in aggregates.Select(x => x.Name))
772     Вызывает logger.LogInformation("    {Aggregate}", aggregateName)
774   Вызывает logger.LogInformation("")
778 Объявляет — BgArtifactDef[] artifacts = [.. Artifacts.OrderBy(x => x.Name)];
779 Если artifacts.Length > 0
781   Вызывает logger.LogInformation("Artifacts:")
782   Перебор — foreach (BgArtifactDef artifact in artifacts.OrderBy(x => x.Description))
784     Вызывает logger.LogInformation("    {Name}", artifact.Name)
786   Вызывает logger.LogInformation("")
```

<a id="sym-9492"></a>

## ToGraphDef

Source/Programs/Shared/EpicGames.BuildGraph/BgGraphDef.cs, строка 810 · method

```
ToGraphDef()
```

AST · строки 810–849

```
812 Объявляет — List<BgNodeExpressionDef> nodes = [.. Nodes];
814 Объявляет — BgGraphDef graph = new();
815 Перебор — foreach (BgAggregateExpressionDef aggregate in Aggregates)
817   Записывает в graph.NameToAggregate[aggregate.Name] значение aggregate.ToAggregateDef()
818   Вызывает nodes.AddRange(aggregate.RequiredNodes.Select(x => (BgNodeExpressionDef)x))
821 Объявляет — HashSet<BgNodeDef> uniqueNodes = [];
822 Объявляет — HashSet<BgAgentDef> uniqueAgents = [];
823 Перебор — foreach (BgNodeExpressionDef node in nodes)
825   Вызывает RegisterNode(graph, node, uniqueNodes, uniqueAgents)
828 Объявляет — HashSet<BgLabelDef> labels = [];
829 Перебор — foreach (BgNodeExpressionDef node in nodes)
831   Перебор — foreach (BgLabelDef label in node.Labels)
833     Вызывает label.RequiredNodes.Add(node)
834     Вызывает label.IncludedNodes.Add(node)
835     Вызывает labels.Add(label)
838 Перебор — foreach (BgAggregateExpressionDef aggregate in Aggregates)
840   Если aggregate.Label != null
842     Вызывает aggregate.Label.RequiredNodes.UnionWith(aggregate.RequiredNodes)
843     Вызывает aggregate.Label.IncludedNodes.UnionWith(aggregate.RequiredNodes)
844     Вызывает labels.Add(aggregate.Label)
847 Вызывает graph.Labels.AddRange(labels)
848 Возвращает graph
```

<a id="sym-9493"></a>

## RegisterNode

Source/Programs/Shared/EpicGames.BuildGraph/BgGraphDef.cs, строка 851 · method

```
RegisterNode(BgGraphDef graph, BgNodeExpressionDef node, HashSet<BgNodeDef> uniqueNodes, HashSet<BgAgentDef> uniqueAgents)
```

AST · строки 851–874

```
853 Если uniqueNodes.Add(node)
855   Перебор — foreach (BgNodeExpressionDef inputNode in node.InputDependencies.OfType<BgNodeExpressionDef>())
857     Вызывает RegisterNode(graph, inputNode, uniqueNodes, uniqueAgents)
859   Перебор — foreach (BgNodeExpressionDef optionalInputNode in node.OptionalInputDependencies.OfType<BgNodeExpressionDef>())
861     Вызывает RegisterNode(graph, optionalInputNode, uniqueNodes, uniqueAgents)
864   Объявляет — BgAgentDef agent = node.Agent;
865   Если uniqueAgents.Add(agent)
867     Вызывает graph.Agents.Add(agent)
868     Вызывает graph.NameToAgent.Add(agent.Name, agent)
871   Вызывает agent.Nodes.Add(node)
872   Вызывает graph.NameToNode.Add(node.Name, node)
```

<a id="sym-9494"></a>

## BgBytecodeException

Source/Programs/Shared/EpicGames.BuildGraph/BgInterpreter.cs, строка 43 · method

```
BgBytecodeException(string sourceFile, int sourceLine, string diagnostic)
```

Границы Ctags · строки 43–48

```
45 Записывает в SourceFile значение sourceFile
46 Записывает в SourceLine значение sourceLine
47 Записывает в Diagnostic значение diagnostic
```

<a id="sym-9495"></a>

## ToString

Source/Programs/Shared/EpicGames.BuildGraph/BgInterpreter.cs, строка 51 · method

```
ToString()
```

AST · строки 51–51

```
51 Результат выражения — $"{SourceFile}({SourceLine}): {Diagnostic}"
```

<a id="sym-9496"></a>

## BgOpcodeInfo

Source/Programs/Shared/EpicGames.BuildGraph/BgInterpreter.cs, строка 76 · method

```
BgOpcodeInfo(BgArg arg1)
```

Границы Ctags · строки 76–76

```
76 Пустое тело функции.
```

<a id="sym-9497"></a>

## BgOpcodeInfo

Source/Programs/Shared/EpicGames.BuildGraph/BgInterpreter.cs, строка 77 · method

```
BgOpcodeInfo(BgArg arg1, BgArg arg2)
```

Границы Ctags · строки 77–77

```
77 Пустое тело функции.
```

<a id="sym-9498"></a>

## BgOpcodeInfo

Source/Programs/Shared/EpicGames.BuildGraph/BgInterpreter.cs, строка 78 · method

```
BgOpcodeInfo(BgArg arg1, BgArg arg2, BgArg arg3)
```

Границы Ctags · строки 78–78

```
78 Пустое тело функции.
```

<a id="sym-9499"></a>

## BgOpcodeInfo

Source/Programs/Shared/EpicGames.BuildGraph/BgInterpreter.cs, строка 80 · method

```
BgOpcodeInfo(int count, BgArg arg1, BgArg arg2, BgArg arg3)
```

Границы Ctags · строки 80–83

```
82 Записывает в _data значение (uint)arg1 | ((uint)arg2 << 4) | ((uint)arg3 << 8) | ((uint)count << 12)
```

<a id="sym-9500"></a>

## GetArg

Source/Programs/Shared/EpicGames.BuildGraph/BgInterpreter.cs, строка 91 · method

```
GetArg(int idx)
```

AST · строки 91–91

```
91 Результат выражения — (BgArg)((_data >> (idx * 4)) & 0xf)
```

<a id="sym-9501"></a>

## Frame

Source/Programs/Shared/EpicGames.BuildGraph/BgInterpreter.cs, строка 100 · method

```
Frame(Frame other)
```

Границы Ctags · строки 100–105

```
102 Записывает в Offset значение other.Offset
103 Записывает в Arguments значение other.Arguments
104 Записывает в Objects значение other.Objects
```

<a id="sym-9502"></a>

## Frame

Source/Programs/Shared/EpicGames.BuildGraph/BgInterpreter.cs, строка 107 · method

```
Frame(int offset, IReadOnlyList<object> arguments)
```

Границы Ctags · строки 107–112

```
109 Записывает в Offset значение offset
110 Записывает в Arguments значение arguments
111 Записывает в Objects значение []
```

<a id="sym-9503"></a>

## CreateOpcodeLookup

Source/Programs/Shared/EpicGames.BuildGraph/BgInterpreter.cs, строка 130 · method

```
CreateOpcodeLookup()
```

AST · строки 130–198

```
132 Объявляет — BgOpcodeInfo[] opcodes = new BgOpcodeInfo[256];
134 Записывает в opcodes[(int)BgOpcode.BoolFalse] значение new BgOpcodeInfo()
135 Записывает в opcodes[(int)BgOpcode.BoolTrue] значение new BgOpcodeInfo()
136 Записывает в opcodes[(int)BgOpcode.BoolNot] значение new BgOpcodeInfo(BgArg.Value)
137 Записывает в opcodes[(int)BgOpcode.BoolAnd] значение new BgOpcodeInfo(BgArg.Value, BgArg.Value)
138 Записывает в opcodes[(int)BgOpcode.BoolOr] значение new BgOpcodeInfo(BgArg.Value, BgArg.Value)
139 Записывает в opcodes[(int)BgOpcode.BoolXor] значение new BgOpcodeInfo(BgArg.Value, BgArg.Value)
140 Записывает в opcodes[(int)BgOpcode.BoolEq] значение new BgOpcodeInfo(BgArg.Value, BgArg.Value)
141 Записывает в opcodes[(int)BgOpcode.BoolOption] значение new BgOpcodeInfo(BgArg.Value)
143 Записывает в opcodes[(int)BgOpcode.IntLiteral] значение new BgOpcodeInfo(BgArg.VarIntSigned)
144 Записывает в opcodes[(int)BgOpcode.IntEq] значение new BgOpcodeInfo(BgArg.Value, BgArg.Value)
145 Записывает в opcodes[(int)BgOpcode.IntLt] значение new BgOpcodeInfo(BgArg.Value, BgArg.Value)
146 Записывает в opcodes[(int)BgOpcode.IntGt] значение new BgOpcodeInfo(BgArg.Value, BgArg.Value)
147 Записывает в opcodes[(int)BgOpcode.IntAdd] значение new BgOpcodeInfo(BgArg.Value, BgArg.Value)
148 Записывает в opcodes[(int)BgOpcode.IntMultiply] значение new BgOpcodeInfo(BgArg.Value, BgArg.Value)
149 Записывает в opcodes[(int)BgOpcode.IntDivide] значение new BgOpcodeInfo(BgArg.Value, BgArg.Value)
150 Записывает в opcodes[(int)BgOpcode.IntModulo] значение new BgOpcodeInfo(BgArg.Value, BgArg.Value)
151 Записывает в opcodes[(int)BgOpcode.IntNegate] значение new BgOpcodeInfo(BgArg.Value)
152 Записывает в opcodes[(int)BgOpcode.IntOption] значение new BgOpcodeInfo(BgArg.Value)
154 Записывает в opcodes[(int)BgOpcode.StrEmpty] значение new BgOpcodeInfo()
155 Записывает в opcodes[(int)BgOpcode.StrLiteral] значение new BgOpcodeInfo(BgArg.StringLiteral)
156 Записывает в opcodes[(int)BgOpcode.StrCompare] значение new BgOpcodeInfo(BgArg.Value, BgArg.Value, BgArg.VarIntUnsigned)
157 Записывает в opcodes[(int)BgOpcode.StrConcat] значение new BgOpcodeInfo(BgArg.Value, BgArg.Value)
158 Записывает в opcodes[(int)BgOpcode.StrFormat] значение new BgOpcodeInfo(BgArg.Value, BgArg.ArgList)
159 Записывает в opcodes[(int)BgOpcode.StrSplit] значение new BgOpcodeInfo(BgArg.Value, BgArg.Value)
160 Записывает в opcodes[(int)BgOpcode.StrJoin] значение new BgOpcodeInfo(BgArg.Value, BgArg.Value)
161 Записывает в opcodes[(int)BgOpcode.StrMatch] значение new BgOpcodeInfo(BgArg.Value, BgArg.Value)
162 Записывает в opcodes[(int)BgOpcode.StrReplace] значение new BgOpcodeInfo(BgArg.Value, BgArg.Value, BgArg.Value)
163 Записывает в opcodes[(int)BgOpcode.StrOption] значение new BgOpcodeInfo(BgArg.Value)
165 Записывает в opcodes[(int)BgOpcode.EnumConstant] значение new BgOpcodeInfo(BgArg.VarIntSigned)
166 Записывает в opcodes[(int)BgOpcode.EnumParse] значение new BgOpcodeInfo(BgArg.Value, BgArg.Value, BgArg.Value)
167 Записывает в opcodes[(int)BgOpcode.EnumToString] значение new BgOpcodeInfo(BgArg.Value, BgArg.Value, BgArg.Value)
169 Записывает в opcodes[(int)BgOpcode.ListEmpty] значение new BgOpcodeInfo()
170 Записывает в opcodes[(int)BgOpcode.ListPush] значение new BgOpcodeInfo(BgArg.Value, BgArg.Value)
171 Записывает в opcodes[(int)BgOpcode.ListPushLazy] значение new BgOpcodeInfo(BgArg.Value, BgArg.Fragment)
172 Записывает в opcodes[(int)BgOpcode.ListCount] значение new BgOpcodeInfo(BgArg.Value)
173 Записывает в opcodes[(int)BgOpcode.ListElement] значение new BgOpcodeInfo(BgArg.Value, BgArg.Value)
174 Записывает в opcodes[(int)BgOpcode.ListConcat] значение new BgOpcodeInfo(BgArg.Value, BgArg.Value)
175 Записывает в opcodes[(int)BgOpcode.ListUnion] значение new BgOpcodeInfo(BgArg.Value, BgArg.Value)
176 Записывает в opcodes[(int)BgOpcode.ListExcept] значение new BgOpcodeInfo(BgArg.Value, BgArg.Value)
177 Записывает в opcodes[(int)BgOpcode.ListSelect] значение new BgOpcodeInfo(BgArg.Value, BgArg.Fragment)
178 Записывает в opcodes[(int)BgOpcode.ListWhere] значение new BgOpcodeInfo(BgArg.Value, BgArg.Fragment)
179 Записывает в opcodes[(int)BgOpcode.ListDistinct] значение new BgOpcodeInfo(BgArg.Value)
180 Записывает в opcodes[(int)BgOpcode.ListContains] значение new BgOpcodeInfo(BgArg.Value, BgArg.Value)
181 Записывает в opcodes[(int)BgOpcode.ListLazy] значение new BgOpcodeInfo(BgArg.Fragment)
182 Записывает в opcodes[(int)BgOpcode.ListOption] значение new BgOpcodeInfo(BgArg.Value)
184 Записывает в opcodes[(int)BgOpcode.ObjEmpty] значение new BgOpcodeInfo()
185 Записывает в opcodes[(int)BgOpcode.ObjGet] значение new BgOpcodeInfo(BgArg.Value, BgArg.Name, BgArg.Value)
186 Записывает в opcodes[(int)BgOpcode.ObjSet] значение new BgOpcodeInfo(BgArg.Value, BgArg.Name, BgArg.Value)
188 Записывает в opcodes[(int)BgOpcode.Call] значение new BgOpcodeInfo(BgArg.Fragment, BgArg.ArgList)
189 Записывает в opcodes[(int)BgOpcode.Argument] значение new BgOpcodeInfo(BgArg.VarIntUnsigned)
190 Записывает в opcodes[(int)BgOpcode.Jump] значение new BgOpcodeInfo(BgArg.Fragment)
192 Записывает в opcodes[(int)BgOpcode.Choose] значение new BgOpcodeInfo(BgArg.Value, BgArg.Fragment, BgArg.Fragment)
193 Записывает в opcodes[(int)BgOpcode.Throw] значение new BgOpcodeInfo(BgArg.StringLiteral, BgArg.VarIntUnsigned, BgArg.Value)
194 Записывает в opcodes[(int)BgOpcode.Null] значение new BgOpcodeInfo()
195 Записывает в opcodes[(int)BgOpcode.Thunk] значение new BgOpcodeInfo(BgArg.Thunk, BgArg.ArgList)
197 Возвращает opcodes
```

<a id="sym-9504"></a>

## BgInterpreter

Source/Programs/Shared/EpicGames.BuildGraph/BgInterpreter.cs, строка 206 · method

```
BgInterpreter(byte[] data, BgThunkDef[] thunks, IReadOnlyDictionary<string, string> options)
```

Границы Ctags · строки 206–226

```
208 Записывает в _data значение data
209 Записывает в _thunks значение thunks
210 Записывает в _options значение options
212 Объявляет — MemoryReader reader = new(data);
214 Записывает в _version значение (BgBytecodeVersion)reader.ReadUnsignedVarInt()
215 Записывает в _names значение reader.ReadVariableLengthArray(() => reader.ReadString())
216 Объявляет — int[] fragmentLengths = reader.ReadVariableLengthArray(() => (int)reader.ReadUnsignedVarInt());
218 Объявляет — int offset = data.Length - reader.RemainingMemory.Length;
220 Записывает в _fragments значение new int[fragmentLengths.Length]
221 Цикл — for (int idx = 0; idx < _fragments.Length; idx++)
223   Записывает в _fragments[idx] значение offset
224   Обновляет offset операцией += с fragmentLengths[idx]
```

<a id="sym-9505"></a>

## Evaluate

Source/Programs/Shared/EpicGames.BuildGraph/BgInterpreter.cs, строка 231 · method

```
Evaluate()
```

AST · строки 231–237

```
236 Возвращает Evaluate(new Frame(_fragments[0], []))
```

<a id="sym-9506"></a>

## Evaluate

Source/Programs/Shared/EpicGames.BuildGraph/BgInterpreter.cs, строка 239 · method

```
Evaluate(Frame frame)
```

AST · строки 239–249

```
241 Объявляет — BgOpcode opcode = ReadOpcode(frame);
242 Объявляет — BgOpcodeInfo opcodeInfo = s_opcodeTable[(int)opcode];
244 Объявляет — object arg0 = ReadArgument(frame, opcodeInfo.Arg0);
245 Объявляет — object arg1 = ReadArgument(frame, opcodeInfo.Arg1);
246 Объявляет — object arg2 = ReadArgument(frame, opcodeInfo.Arg2);
248 Возвращает Evaluate(frame, opcode, arg0, arg1, arg2)
```

<a id="sym-9507"></a>

## ReadArgument

Source/Programs/Shared/EpicGames.BuildGraph/BgInterpreter.cs, строка 251 · method

```
ReadArgument(Frame frame, BgArg type)
```

AST · строки 251–286

```
253 Выбор ветви — switch (type)
254   Операция — { case BgArg.None: return null!; case BgArg.Value: return Evaluate(frame); case BgArg.Name: return ReadName(frame); case BgArg.Fragment: return ReadFragment(frame); case BgArg.VarIntSigned: return ReadSignedInteger(frame); case BgArg.VarIntUnsigned: return ReadUnsignedInteger(frame); case BgArg.StringLiteral: return ReadString(frame); case BgArg.ArgList: { int argCount = (int)ReadUnsignedInteger(frame); object[] argList = new object[argCount]; for (int argIdx = 0; argIdx < argCount; argIdx++) { argList[argIdx] = Evaluate(frame); } return argList; } case BgArg.Thunk: return _thunks[(int)ReadUnsignedInteger(frame)]; default: throw new InvalidDataException(); }
```

<a id="sym-9508"></a>

## Evaluate

Source/Programs/Shared/EpicGames.BuildGraph/BgInterpreter.cs, строка 288 · method

```
Evaluate(Frame frame, BgOpcode opcode, object arg0, object arg1, object arg2)
```

AST · строки 288–703

```
290 Выбор ветви — switch (opcode)
291   Операция — { #region Bool opcodes case BgOpcode.BoolFalse: return false; case BgOpcode.BoolTrue: return true; case BgOpcode.BoolNot: return !(bool)arg0; case BgOpcode.BoolAnd: { bool lhs = (bool)arg0; bool rhs = (bool)arg1; return lhs & rhs; } case BgOpcode.BoolOr: { bool lhs = (bool)arg0; bool rhs = (bool)arg1; return lhs | rhs; } case BgOpcode.BoolXor: { bool lhs = (bool)arg0; bool rhs = (bool)arg1; return lhs ^ rhs; } case BgOpcode.BoolEq: { bool lhs = (bool)arg0; bool rhs = (bool)arg1; return lhs == rhs; } case BgOpcode.BoolOption: { BgObjectDef obj = (BgObjectDef)arg0; BgBoolOptionDef option = obj.Deserialize<BgBoolOptionDef>(); _optionDefs.Add(option); bool value = option.DefaultValue; if (_options.TryGetValue(option.Name, out string? str)) { value = Boolean.Parse(str); } return value; } #endregion #region Integer opcodes case BgOpcode.IntLiteral: return arg0; case BgOpcode.IntEq: { int lhs = (int)arg0; int rhs = (int)arg1; return lhs == rhs; } case BgOpcode.IntLt: { int lhs = (int)arg0; int rhs = (int)arg1; return lhs < rhs; } case BgOpcode.IntGt: { int lhs = (int)arg0; int rhs = (int)arg1; return lhs > rhs; } case BgOpcode.IntAdd: { int lhs = (int)arg0; int rhs = (int)arg1; return lhs + rhs; } case BgOpcode.IntMultiply: { int lhs = (int)arg0; int rhs = (int)arg1; return lhs * rhs; } case BgOpcode.IntDivide: { int lhs = (int)arg0; int rhs = (int)arg1; return lhs / rhs; } case BgOpcode.IntModulo: { int lhs = (int)arg0; int rhs = (int)arg1; return lhs % rhs; } case BgOpcode.IntNegate: return -(int)arg0; case BgOpcode.IntOption: { BgObjectDef obj = (BgObjectDef)arg0; BgIntOptionDef option = obj.Deserialize<BgIntOptionDef>(); _optionDefs.Add(option); int value = option.DefaultValue; if (_options.TryGetValue(option.Name, out string? str)) { value = Int32.Parse(str); } return value; } #endregion #region String opcodes case BgOpcode.StrEmpty: return String.Empty; case BgOpcode.StrLiteral: return arg0; case BgOpcode.StrCompare: { string lhs = (string)arg0; string rhs = (string)arg1; StringComparison comparison = (StringComparison)(ulong)arg2; return String.Compare(lhs, rhs, comparison); } case BgOpcode.StrConcat: { string lhs = (string)arg0; string rhs = (string)arg1; return lhs + rhs; } case BgOpcode.StrFormat: { string format = (string)arg0; object?[] arguments = (object?[])arg1; return String.Format(format, arguments); } case BgOpcode.StrSplit: { string source = (string)arg0; string separator = (string)arg1; return source.Split(separator, StringSplitOptions.RemoveEmptyEntries); } case BgOpcode.StrJoin: { string lhs = (string)arg0; IEnumerable<object> rhs = (IEnumerable<object>)arg1; return String.Join(lhs, rhs); } case BgOpcode.StrMatch: { string input = (string)arg0; string pattern = (string)arg1; return Regex.IsMatch(input, pattern); } case BgOpcode.StrReplace: { string input = (string)arg0; string pattern = (string)arg1; string replacement = (string)arg2; return Regex.Replace(input, pattern, replacement); } case BgOpcode.StrOption: { BgObjectDef obj = (BgObjectDef)arg0; BgStringOptionDef option = obj.Deserialize<BgStringOptionDef>(); _optionDefs.Add(option); string value = option.DefaultValue; if (_options.TryGetValue(option.Name, out string? result)) { value = result; } return value; } #endregion #region Enum opcodes case BgOpcode.EnumConstant: return (int)arg0; case BgOpcode.EnumParse: { string name = (string)arg0; List<string> names = GetListArg<string>(arg1); List<int> values = GetListArg<int>(arg2); for (int idx = 0; idx < names.Count; idx++) { if (String.Equals(names[idx], name, StringComparison.OrdinalIgnoreCase)) { return values[idx]; } } throw new InvalidDataException($"Unable to parse enum '{name}'"); } case BgOpcode.EnumToString: { int value = (int)arg0; List<string> names = GetListArg<string>(arg1); List<int> values = GetListArg<int>(arg2); for (int idx = 0; idx < names.Count; idx++) { if (value == values[idx]) { return names[idx]; } } return $"{value}"; } #endregion #region List opcodes case BgOpcode.ListEmpty: return Enumerable.Empty<object>(); case BgOpcode.ListPush: { IEnumerable<object> list = (IEnumerable<object>)arg0; object item = arg1; return list.Concat([item]); } case BgOpcode.ListPushLazy: { IEnumerable<object> list = (IEnumerable<object>)arg0; int fragment = (int)arg1; IEnumerable<object> item = LazyEvaluateItem(new Frame(frame), fragment); return list.Concat(item); } case BgOpcode.ListCount: { IEnumerable<object> list = (IEnumerable<object>)arg0; return list.Count(); } case BgOpcode.ListElement: { IEnumerable<object> list = (IEnumerable<object>)arg0; int index = (int)arg1; return list.ElementAt(index); } case BgOpcode.ListConcat: { IEnumerable<object> lhs = (IEnumerable<object>)arg0; IEnumerable<object> rhs = (IEnumerable<object>)arg1; return Enumerable.Concat(lhs, rhs); } case BgOpcode.ListUnion: { IEnumerable<object> lhs = (IEnumerable<object>)arg0; IEnumerable<object> rhs = (IEnumerable<object>)arg1; return lhs.Union(rhs); } case BgOpcode.ListExcept: { IEnumerable<object> lhs = (IEnumerable<object>)arg0; IEnumerable<object> rhs = (IEnumerable<object>)arg1; return lhs.Except(rhs); } case BgOpcode.ListSelect: { IEnumerable<object> source = (IEnumerable<object>)arg0; int fragment = (int)arg1; return source.Select(x => Call(fragment, [x])); } case BgOpcode.ListWhere: { IEnumerable<object> source = (IEnumerable<object>)arg0; int fragment = (int)arg1; return source.Where(x => (bool)Call(fragment, [x])); } case BgOpcode.ListDistinct: { IEnumerable<object> source = (IEnumerable<object>)arg0; return source.Distinct(); } case BgOpcode.ListContains: { IEnumerable<object> source = (IEnumerable<object>)arg0; object item = arg1; return source.Contains(item); } case BgOpcode.ListLazy: { int fragment = (int)arg0; return LazyEvaluateList(new Frame(frame), fragment); } case BgOpcode.ListOption: { BgObjectDef obj = (BgObjectDef)arg0; BgListOptionDef option = obj.Deserialize<BgListOptionDef>(); _optionDefs.Add(option); string? value = option.DefaultValue ?? String.Empty; if (_options.TryGetValue(option.Name, out string? result)) { value = result; } return value!.Split(['+', ';'], StringSplitOptions.RemoveEmptyEntries).Select(x => (object)x).ToList(); } #endregion #region Object opcodes case BgOpcode.ObjEmpty: return new BgObjectDef(); case BgOpcode.ObjGet: { BgObjectDef obj = (BgObjectDef)arg0; string name = (string)arg1; object defaultValue = arg2; object? value; if (!obj.Properties.TryGetValue(name, out value)) { value = defaultValue; } return value!; } case BgOpcode.ObjSet: { BgObjectDef obj = (BgObjectDef)arg0; string name = (string)arg1; object value = arg2; return obj.Set(name, value); } #endregion #region Function opcodes case BgOpcode.Call: { int function = (int)arg0; object[] arguments = (object[])arg1; return Evaluate(new Frame(_fragments[function], arguments)); } case BgOpcode.Argument: { int index = (int)(ulong)arg0; return frame.Arguments[index]; } case BgOpcode.Jump: { int fragment = (int)arg0; return Jump(frame, fragment); } #endregion #region Generic opcodes case BgOpcode.Choose: { bool condition = (bool)arg0; int fragmentIfTrue = (int)arg1; int fragmentIfFalse = (int)arg2; return Jump(frame, condition ? fragmentIfTrue : fragmentIfFalse); } case BgOpcode.Throw: { string sourceFile = (string)arg0; int sourceLine = (int)(ulong)arg1; string message = (string)arg2; throw new BgBytecodeException(sourceFile, sourceLine, message); } case BgOpcode.Null: return null!; case BgOpcode.Thunk: { BgThunkDef method = (BgThunkDef)arg0; object[] arguments = (object[])arg1; object[] thunkArgs = new object[arguments.Length]; ParameterInfo[] parameters = method.Method.GetParameters(); for (int idx = 0; idx < arguments.Length; idx++) { object value = arguments[idx]; if (typeof(BgExpr).IsAssignableFrom(parameters[idx].ParameterType)) { thunkArgs[idx] = BgType.Constant(parameters[idx].ParameterType, value); } else { thunkArgs[idx] = method.Arguments[idx]!; } } return new BgThunkDef(method.Method, thunkArgs); } #endregion default: throw new InvalidDataException($"Invalid opcode: {opcode}"); }
```

<a id="sym-9509"></a>

## GetListArg

Source/Programs/Shared/EpicGames.BuildGraph/BgInterpreter.cs, строка 705 · method

```
GetListArg(object value)
```

AST · строки 705–708

```
707 Возвращает [.. ((IEnumerable<object>)value).Select(x => (T)x)]
```

<a id="sym-9510"></a>

## LazyEvaluateItem

Source/Programs/Shared/EpicGames.BuildGraph/BgInterpreter.cs, строка 710 · method

```
LazyEvaluateItem(Frame frame, int fragment)
```

AST · строки 710–713

```
712 Передаёт управление итератору — yield return Jump(frame, fragment);
```

<a id="sym-9511"></a>

## LazyEvaluateList

Source/Programs/Shared/EpicGames.BuildGraph/BgInterpreter.cs, строка 715 · method

```
LazyEvaluateList(Frame frame, int fragment)
```

AST · строки 715–722

```
717 Объявляет — IEnumerable<object> result = (IEnumerable<object>)Jump(frame, fragment);
718 Перебор — foreach (object item in result)
720   Передаёт управление итератору — yield return item;
```

<a id="sym-9512"></a>

## Jump

Source/Programs/Shared/EpicGames.BuildGraph/BgInterpreter.cs, строка 724 · method

```
Jump(Frame frame, int fragment)
```

AST · строки 724–739

```
726 Объявляет — object? result;
727 Если !frame.Objects.TryGetValue(fragment, out result)
729   Объявляет — int prevOffset = frame.Offset;
731   Записывает в frame.Offset значение _fragments[fragment]
733   Записывает в result значение Evaluate(frame)
734   Вызывает frame.Objects.Add(fragment, result)
736   Записывает в frame.Offset значение prevOffset
738 Возвращает result
```

<a id="sym-9513"></a>

## Call

Source/Programs/Shared/EpicGames.BuildGraph/BgInterpreter.cs, строка 741 · method

```
Call(int fragment, object[] arguments)
```

AST · строки 741–745

```
743 Объявляет — int offset = _fragments[fragment];
744 Возвращает Evaluate(new Frame(offset, arguments))
```

<a id="sym-9514"></a>

## ReadFragment

Source/Programs/Shared/EpicGames.BuildGraph/BgInterpreter.cs, строка 747 · method

```
ReadFragment(Frame frame)
```

AST · строки 747–750

```
749 Возвращает (int)ReadUnsignedInteger(frame)
```

<a id="sym-9515"></a>

## ReadOpcode

Source/Programs/Shared/EpicGames.BuildGraph/BgInterpreter.cs, строка 756 · method

```
ReadOpcode(Frame frame)
```

AST · строки 756–760

```
758 Объявляет — BgOpcode opcode = (BgOpcode)_data[frame.Offset++];
759 Возвращает opcode
```

<a id="sym-9516"></a>

## ReadName

Source/Programs/Shared/EpicGames.BuildGraph/BgInterpreter.cs, строка 765 · method

```
ReadName(Frame frame)
```

AST · строки 765–769

```
767 Объявляет — int index = (int)ReadUnsignedInteger(frame);
768 Возвращает _names[index]
```

<a id="sym-9517"></a>

## ReadString

Source/Programs/Shared/EpicGames.BuildGraph/BgInterpreter.cs, строка 774 · method

```
ReadString(Frame frame)
```

AST · строки 774–785

```
776 Объявляет — ReadOnlySpan<byte> buffer = _data.AsSpan(frame.Offset);
778 Объявляет — int length = (int)VarInt.ReadUnsigned(buffer, out int bytesRead);
779 Обновляет frame.Offset операцией += с bytesRead
781 Объявляет — string text = Encoding.UTF8.GetString(buffer.Slice(bytesRead, length));
782 Обновляет frame.Offset операцией += с length
784 Возвращает text
```

<a id="sym-9518"></a>

## ReadSignedInteger

Source/Programs/Shared/EpicGames.BuildGraph/BgInterpreter.cs, строка 791 · method

```
ReadSignedInteger(Frame frame)
```

AST · строки 791–795

```
793 Объявляет — ulong encoded = ReadUnsignedInteger(frame);
794 Возвращает DecodeSignedInteger(encoded)
```

<a id="sym-9519"></a>

## ReadUnsignedInteger

Source/Programs/Shared/EpicGames.BuildGraph/BgInterpreter.cs, строка 801 · method

```
ReadUnsignedInteger(Frame frame)
```

AST · строки 801–806

```
803 Объявляет — ulong value = VarInt.ReadUnsigned(_data.AsSpan(frame.Offset), out int bytesRead);
804 Обновляет frame.Offset операцией += с bytesRead
805 Возвращает value
```

<a id="sym-9520"></a>

## DecodeSignedInteger

Source/Programs/Shared/EpicGames.BuildGraph/BgInterpreter.cs, строка 813 · method

```
DecodeSignedInteger(ulong value)
```

AST · строки 813–823

```
815 Если (value & 1) != 0
817   Возвращает -(int)(value >> 1)
820 Иначе
821   Возвращает (int)(value >> 1)
```

<a id="sym-9521"></a>

## Disassemble

Source/Programs/Shared/EpicGames.BuildGraph/BgInterpreter.cs, строка 829 · method

```
Disassemble(ILogger logger)
```

AST · строки 829–838

```
831 Вызывает logger.LogInformation("Version: {Version}", _version)
832 Цикл — for (int idx = 0; idx < _fragments.Length; idx++)
834   Вызывает logger.LogInformation("")
835   Вызывает logger.LogInformation("Fragment {Idx}:", idx)
836   Вызывает Disassemble(new Frame(_fragments[idx], []), logger)
```

<a id="sym-9522"></a>

## Disassemble

Source/Programs/Shared/EpicGames.BuildGraph/BgInterpreter.cs, строка 840 · method

```
Disassemble(Frame frame, ILogger logger)
```

AST · строки 840–884

```
842 Объявляет — BgOpcode opcode = Trace(frame, null, ReadOpcode, logger);
843 Объявляет — BgOpcodeInfo opcodeInfo = s_opcodeTable[(int)opcode];
845 Цикл — for (int idx = 0; idx < opcodeInfo.ArgCount; idx++)
847   Объявляет — BgArg arg = opcodeInfo.GetArg(idx);
848   Выбор ветви — switch (arg)
849     Операция — { case BgArg.Value: Disassemble(frame, logger); break; case BgArg.Name: Trace(frame, ReadName, x => $"name: {x}", logger); break; case BgArg.Fragment: TraceFragment(frame, logger); break; case BgArg.VarIntSigned: Trace(frame, "int:", ReadSignedInteger, logger); break; case BgArg.VarIntUnsigned: Trace(frame, "uint:", ReadUnsignedInteger, logger); break; case BgArg.StringLiteral: Trace(frame, ReadString, x => $"\"{x}\"", logger); break; case BgArg.ArgList: { int argCount = (int)Trace(frame, "count", ReadUnsignedInteger, logger); for (int argIdx = 0; argIdx < argCount; argIdx++) { Disassemble(frame, logger); } break; } case BgArg.Thunk: Trace(frame, "thunk", ReadUnsignedInteger, logger); break; default: throw new InvalidDataException(); }
```

<a id="sym-9523"></a>

## TraceFragment

Source/Programs/Shared/EpicGames.BuildGraph/BgInterpreter.cs, строка 886 · method

```
TraceFragment(Frame frame, ILogger logger)
```

AST · строки 886–889

```
888 Возвращает Trace(frame, "-> Fragment", ReadFragment, logger)
```

<a id="sym-9524"></a>

## Trace

Source/Programs/Shared/EpicGames.BuildGraph/BgInterpreter.cs, строка 891 · method

```
Trace(Frame frame, string? type, Func<Frame, T> readValue, ILogger logger)
```

AST · строки 891–900

```
893 Объявляет — int offset = frame.Offset;
894 Объявляет — T value = readValue(frame);
895 Объявляет — int length = frame.Offset - offset;
897 Объявляет — string valueAndType = (type == null) ? $"{value}" : $"{type} {value}";
898 Вызывает Trace<T>(offset, length, valueAndType, logger)
899 Возвращает value
```

<a id="sym-9525"></a>

## Trace

Source/Programs/Shared/EpicGames.BuildGraph/BgInterpreter.cs, строка 902 · method

```
Trace(Frame frame, Func<Frame, T> readValue, Func<T, object> formatValue, ILogger logger)
```

AST · строки 902–910

```
904 Объявляет — int offset = frame.Offset;
905 Объявляет — T value = readValue(frame);
906 Объявляет — int length = frame.Offset - offset;
908 Вызывает Trace<T>(offset, length, formatValue(value), logger)
909 Возвращает value
```

<a id="sym-9526"></a>

## Trace

Source/Programs/Shared/EpicGames.BuildGraph/BgInterpreter.cs, строка 912 · method

```
Trace(int offset, int length, object value, ILogger logger)
```

AST · строки 912–916

```
914 Объявляет — string bytes = String.Join(" ", _data.AsSpan(offset, length).ToArray().Select(x => $"{x:x2}"));
915 Вызывает logger.LogInformation("{Offset,6}: {Value,-20} {Bytes}", offset, value, bytes)
```

<a id="sym-9527"></a>

## BgLabelDef

Source/Programs/Shared/EpicGames.BuildGraph/BgLabelDef.cs, строка 68 · method

```
BgLabelDef()
```

Границы Ctags · строки 68–70

```
69 Пустое тело функции.
```

<a id="sym-9528"></a>

## BgLabelDef

Source/Programs/Shared/EpicGames.BuildGraph/BgLabelDef.cs, строка 80 · method

```
BgLabelDef(string? inDashboardName = null, string? inDashboardCategory = null, string? inUgsBadge = null, string? inUgsProject = null, BgLabelChange inChange = BgLabelChange.Current)
```

Границы Ctags · строки 80–87

```
82 Записывает в DashboardName значение inDashboardName
83 Записывает в DashboardCategory значение inDashboardCategory
84 Записывает в UgsBadge значение inUgsBadge
85 Записывает в UgsProject значение inUgsProject
86 Записывает в Change значение inChange
```

<a id="sym-9529"></a>

## ToString

Source/Programs/Shared/EpicGames.BuildGraph/BgLabelDef.cs, строка 93 · method

```
ToString()
```

AST · строки 93–103

```
95 Если !String.IsNullOrEmpty(DashboardName)
97   Возвращает String.Format("{0}/{1}", DashboardCategory, DashboardName)
100 Иначе
101   Возвращает UgsBadge ?? "Unknown"
```

<a id="sym-9530"></a>

## BgNodeOutput

Source/Programs/Shared/EpicGames.BuildGraph/BgNodeDef.cs, строка 31 · method

```
BgNodeOutput(BgNodeDef producingNode, string tagName)
```

Границы Ctags · строки 31–35

```
33 Записывает в ProducingNode значение producingNode
34 Записывает в TagName значение tagName
```

<a id="sym-9531"></a>

## ToString

Source/Programs/Shared/EpicGames.BuildGraph/BgNodeDef.cs, строка 41 · method

```
ToString()
```

AST · строки 41–44

```
43 Возвращает String.Format("{0} [{1}]", TagName, ProducingNode.Name)
```

<a id="sym-9532"></a>

## BgNodeOutputExprDef

Source/Programs/Shared/EpicGames.BuildGraph/BgNodeDef.cs, строка 68 · method

```
BgNodeOutputExprDef(BgNodeExpressionDef producingNode, int outputIndex)
```

Границы Ctags · строки 68–72

```
70 Записывает в ProducingNode значение producingNode
71 Записывает в OutputIndex значение outputIndex
```

<a id="sym-9533"></a>

## Flatten

Source/Programs/Shared/EpicGames.BuildGraph/BgNodeDef.cs, строка 78 · method

```
Flatten()
```

AST · строки 78–88

```
80 Если OutputIndex == -1
82   Возвращает [.. ProducingNode.InputDependencies.SelectMany(x => x.Outputs), .. ProducingNode.OptionalInputDependencies.SelectMany(x => x.Outputs), .. ProducingNode.Outputs]
85 Иначе
86   Возвращает [ProducingNode.Outputs[OutputIndex]]
```

<a id="sym-9534"></a>

## Deserialize

Source/Programs/Shared/EpicGames.BuildGraph/BgNodeDef.cs, строка 94 · method

```
Deserialize(BgObjectDef<BgNodeOutputExprDef> obj)
```

AST · строки 94–97

```
96 Возвращает new BgNodeOutputExprDef(obj.Get(x => x.ProducingNode, null!), obj.Get(x => x.OutputIndex, -1))
```

<a id="sym-9535"></a>

## BgNodeDef

Source/Programs/Shared/EpicGames.BuildGraph/BgNodeDef.cs, строка 193 · method

```
BgNodeDef(string name, BgThunkDef? thunk, IReadOnlyList<string> outputNames)
```

Границы Ctags · строки 193–204

```
195 Записывает в Name значение name
196 Записывает в Thunk значение thunk
198 Объявляет — List<BgNodeOutput> allOutputs = [ new BgNodeOutput(this, "#" + Name), .. outputNames.Where(x => !String.Equals(x, Name, StringComparison.OrdinalIgnoreCase)).Select(x => new BgNodeOutput(this, x)), ];
203 Записывает в Outputs значение [.. allOutputs]
```

<a id="sym-9536"></a>

## BgNodeDef

Source/Programs/Shared/EpicGames.BuildGraph/BgNodeDef.cs, строка 218 · method

```
BgNodeDef(string name, IReadOnlyList<BgNodeOutput> inputs, IReadOnlyList<BgNodeOutput> optionalInputs, IReadOnlyList<string> outputNames, IReadOnlyList<BgNodeDef> inputDependencies, IReadOnlyList<BgNodeDef> optionalInputDependencies, IReadOnlyList<BgNodeDef> orderDependencies, IReadOnlyList<FileReference> requiredTokens, IReadOnlyList<string> ignoreModified)
```

Границы Ctags · строки 218–229

```
221 Записывает в Name значение name
222 Вызывает Inputs.AddRange(inputs)
223 Вызывает OptionalInputs.AddRange(optionalInputs)
224 Вызывает InputDependencies.AddRange(inputDependencies)
225 Вызывает OptionalInputDependencies.AddRange(optionalInputDependencies)
226 Вызывает OrderDependencies.AddRange(orderDependencies)
227 Вызывает RequiredTokens.AddRange(requiredTokens)
228 Вызывает IgnoreModified.AddRange(ignoreModified)
```

<a id="sym-9537"></a>

## GetDirectInputDependencies

Source/Programs/Shared/EpicGames.BuildGraph/BgNodeDef.cs, строка 240 · method

```
GetDirectInputDependencies()
```

AST · строки 240–249

```
242 Объявляет — HashSet<BgNodeDef> directDependencies = [.. InputDependencies];
243 Перебор — foreach (BgNodeDef inputDependency in InputDependencies)
245   Вызывает directDependencies.ExceptWith(inputDependency.InputDependencies)
246   Вызывает directDependencies.ExceptWith(inputDependency.OptionalInputDependencies)
248 Возвращает directDependencies
```

<a id="sym-9538"></a>

## GetDirectOptionalInputDependencies

Source/Programs/Shared/EpicGames.BuildGraph/BgNodeDef.cs, строка 255 · method

```
GetDirectOptionalInputDependencies()
```

AST · строки 255–264

```
257 Объявляет — HashSet<BgNodeDef> directDependencies = [.. OptionalInputDependencies];
258 Перебор — foreach (BgNodeDef optionalInputDependency in OptionalInputDependencies)
260   Вызывает directDependencies.ExceptWith(optionalInputDependency.OptionalInputDependencies)
261   Вызывает directDependencies.ExceptWith(optionalInputDependency.InputDependencies)
263 Возвращает directDependencies
```

<a id="sym-9539"></a>

## GetDirectOrderDependencies

Source/Programs/Shared/EpicGames.BuildGraph/BgNodeDef.cs, строка 270 · method

```
GetDirectOrderDependencies()
```

AST · строки 270–278

```
272 Объявляет — HashSet<BgNodeDef> directDependencies = [.. OrderDependencies];
273 Перебор — foreach (BgNodeDef orderDependency in OrderDependencies)
275   Вызывает directDependencies.ExceptWith(orderDependency.OrderDependencies)
277 Возвращает directDependencies
```

<a id="sym-9540"></a>

## ToString

Source/Programs/Shared/EpicGames.BuildGraph/BgNodeDef.cs, строка 284 · method

```
ToString()
```

AST · строки 284–287

```
286 Возвращает Name
```

<a id="sym-9541"></a>

## BgNodeExpressionDef

Source/Programs/Shared/EpicGames.BuildGraph/BgNodeDef.cs, строка 329 · method

```
BgNodeExpressionDef(BgAgentDef agent, string name, BgThunkDef thunk, int outputCount)
```

Границы Ctags · строки 329–334

```
332 Записывает в Agent значение agent
333 Записывает в OutputCount значение outputCount
```

<a id="sym-9542"></a>

## GetOutputNames

Source/Programs/Shared/EpicGames.BuildGraph/BgNodeDef.cs, строка 336 · method

```
GetOutputNames(string name, int numOutputs)
```

AST · строки 336–339

```
338 Возвращает [.. Enumerable.Range(0, numOutputs).Select(x => BgNode.GetDefaultTagName(name, x))]
```

<a id="sym-9543"></a>

## Deserialize

Source/Programs/Shared/EpicGames.BuildGraph/BgNodeDef.cs, строка 345 · method

```
Deserialize(BgObjectDef<BgNodeExpressionDef> obj)
```

AST · строки 345–377

```
347 Объявляет — BgNodeExpressionDef node = new(obj.Get(x => x.Agent, null!), obj.Get(x => x.Name, ""), obj.Get(x => x.Thunk!, null!), obj.Get(x => x.OutputCount, 0));
348 Вызывает obj.CopyTo(node)
350 Вызывает node.Inputs.AddRange(node.InputExprs.SelectMany(x => x.Flatten()))
351 Вызывает node.OptionalInputs.AddRange(node.OptionalInputExprs.SelectMany(x => x.Flatten()))
353 Объявляет — HashSet<BgNodeDef> inputDependencies = [];
354 Перебор — foreach (BgNodeOutput input in node.Inputs)
356   Вызывает inputDependencies.Add(input.ProducingNode)
357   Вызывает inputDependencies.UnionWith(input.ProducingNode.InputDependencies)
360 Вызывает inputDependencies.ExceptWith(node.InputDependencies)
361 Вызывает node.InputDependencies.AddRange(inputDependencies)
363 Вызывает node.OrderDependencies.AddRange(node.OrderExprs)
365 Объявляет — HashSet<BgNodeDef> optionalInputDependencies = [];
366 Перебор — foreach (BgNodeOutput optionalInput in node.OptionalInputs)
368   Вызывает optionalInputDependencies.Add(optionalInput.ProducingNode)
369   Вызывает optionalInputDependencies.UnionWith(optionalInput.ProducingNode.InputDependencies)
370   Вызывает optionalInputDependencies.UnionWith(optionalInput.ProducingNode.OptionalInputDependencies)
373 Вызывает optionalInputDependencies.ExceptWith(node.OptionalInputDependencies)
374 Вызывает node.OptionalInputDependencies.AddRange(optionalInputDependencies)
376 Возвращает node
```

<a id="sym-9544"></a>

## BgObjectDef

Source/Programs/Shared/EpicGames.BuildGraph/BgObjectDef.cs, строка 31 · method

```
BgObjectDef()
```

Границы Ctags · строки 31–34

```
33 Записывает в Properties значение ImmutableDictionary<string, object?>.Empty.WithComparers(StringComparer.Ordinal)
```

<a id="sym-9545"></a>

## BgObjectDef

Source/Programs/Shared/EpicGames.BuildGraph/BgObjectDef.cs, строка 39 · method

```
BgObjectDef(ImmutableDictionary<string, object?> properties)
```

Границы Ctags · строки 39–42

```
41 Записывает в Properties значение properties
```

<a id="sym-9546"></a>

## Set

Source/Programs/Shared/EpicGames.BuildGraph/BgObjectDef.cs, строка 50 · method

```
Set(string name, object? value)
```

AST · строки 50–53

```
52 Возвращает new BgObjectDef(Properties.SetItem(name, value))
```

<a id="sym-9547"></a>

## Get

Source/Programs/Shared/EpicGames.BuildGraph/BgObjectDef.cs, строка 61 · method

```
Get(string name, object? defaultValue)
```

AST · строки 61–69

```
63 Объявляет — object? value;
64 Если !Properties.TryGetValue(name, out value)
66   Записывает в value значение defaultValue
68 Возвращает value
```

<a id="sym-9548"></a>

## WithType

Source/Programs/Shared/EpicGames.BuildGraph/BgObjectDef.cs, строка 76 · method

```
WithType()
```

AST · строки 76–76

```
76 Результат выражения — new(Properties)
```

<a id="sym-9549"></a>

## Deserialize

Source/Programs/Shared/EpicGames.BuildGraph/BgObjectDef.cs, строка 88 · method

```
Deserialize(Type type)
```

AST · строки 88–102

```
90 Если _value == null
92   Объявляет — BgObjectSerializer? serializer;
93   Если !s_typeToSerializer.TryGetValue(type, out serializer)
95     Объявляет — Type serializerType = type.GetCustomAttribute<BgObjectAttribute>()?.SerializerType ?? typeof(BgDefaultObjectSerializer<>).MakeGenericType(type);
96     Записывает в serializer значение (BgObjectSerializer)Activator.CreateInstance(serializerType)!
97     Записывает в serializer значение s_typeToSerializer.GetOrAdd(type, serializer)
99   Записывает в _value значение serializer.Deserialize(this)
101 Возвращает _value
```

<a id="sym-9550"></a>

## Deserialize

Source/Programs/Shared/EpicGames.BuildGraph/BgObjectDef.cs, строка 109 · method

```
Deserialize()
```

AST · строки 109–109

```
109 Результат выражения — (T)Deserialize(typeof(T))
```

<a id="sym-9551"></a>

## SetValue

Source/Programs/Shared/EpicGames.BuildGraph/BgObjectDef.cs, строка 124 · method

```
SetValue(object instance, object? value)
```

AST · строки 124–124

```
124 Результат выражения — Property.SetValue(instance, ConvertValue(value, Property.PropertyType))
```

<a id="sym-9552"></a>

## CollectionPropertySetter

Source/Programs/Shared/EpicGames.BuildGraph/BgObjectDef.cs, строка 129 · method

```
CollectionPropertySetter(PropertyInfo property)
```

Границы Ctags · строки 129–132

```
131 Пустое тело функции.
```

<a id="sym-9553"></a>

## SetValue

Source/Programs/Shared/EpicGames.BuildGraph/BgObjectDef.cs, строка 134 · method

```
SetValue(object instance, object? value)
```

AST · строки 134–158

```
136 Объявляет — ICollection<TElement>? list = (ICollection<TElement>?)Property.GetValue(instance)!;
137 Если list == null
139   Записывает в list значение (ICollection<TElement>)Activator.CreateInstance(Property.PropertyType)!
140   Вызывает Property.SetValue(instance, list)
143 Объявляет — IEnumerable<object> elements = (IEnumerable<object>)value!;
144 Перебор — foreach (object element in elements)
146   Если element is IEnumerable<TElement> range
148     Перебор — foreach (object? rangeElement in range)
150       Вызывает list.Add((TElement)ConvertValue(rangeElement, typeof(TElement))!)
154   Иначе
155     Вызывает list.Add((TElement)ConvertValue(element, typeof(TElement))!)
```

<a id="sym-9554"></a>

## BgObjectDef

Source/Programs/Shared/EpicGames.BuildGraph/BgObjectDef.cs, строка 166 · method

```
BgObjectDef()
```

Границы Ctags · строки 166–168

```
167 Пустое тело функции.
```

<a id="sym-9555"></a>

## BgObjectDef

Source/Programs/Shared/EpicGames.BuildGraph/BgObjectDef.cs, строка 173 · method

```
BgObjectDef(ImmutableDictionary<string, object?> properties)
```

Границы Ctags · строки 173–176

```
175 Пустое тело функции.
```

<a id="sym-9556"></a>

## Get

Source/Programs/Shared/EpicGames.BuildGraph/BgObjectDef.cs, строка 185 · method

```
Get(Expression<Func<T, TValue>> property, TValue defaultValue)
```

AST · строки 185–191

```
187 Объявляет — MemberExpression member = ((MemberExpression)property.Body);
188 Объявляет — PropertyInfo propertyInfo = (PropertyInfo)member.Member;
189 Объявляет — string name = propertyInfo.GetCustomAttribute<BgPropertyAttribute>()?.Name ?? propertyInfo.Name;
190 Возвращает (TValue)ConvertValue(Get(name, defaultValue), typeof(TValue))!
```

<a id="sym-9557"></a>

## CopyTo

Source/Programs/Shared/EpicGames.BuildGraph/BgObjectDef.cs, строка 197 · method

```
CopyTo(object instance)
```

AST · строки 197–206

```
199 Перебор — foreach ((string name, object? value) in Properties)
201   Если s_nameToSetter.TryGetValue(name, out PropertySetter? propertySetter)
203     Вызывает propertySetter.SetValue(instance, value)
```

<a id="sym-9558"></a>

## GetPropertyMap

Source/Programs/Shared/EpicGames.BuildGraph/BgObjectDef.cs, строка 238 · method

```
GetPropertyMap()
```

AST · строки 238–255

```
240 Объявляет — Dictionary<string, PropertySetter> nameToProperty = new(StringComparer.Ordinal);
242 Объявляет — PropertyInfo[] properties = typeof(T).GetProperties(BindingFlags.Public | BindingFlags.Instance);
243 Перебор — foreach (PropertyInfo property in properties)
245   Объявляет — PropertySetter? setter = CreateSetter(property);
246   Если setter != null
248     Объявляет — BgPropertyAttribute? attribute = property.GetCustomAttribute<BgPropertyAttribute>();
249     Объявляет — string name = attribute?.Name ?? property.Name;
250     Записывает в nameToProperty[name] значение setter
254 Возвращает nameToProperty
```

<a id="sym-9559"></a>

## CreateSetter

Source/Programs/Shared/EpicGames.BuildGraph/BgObjectDef.cs, строка 257 · method

```
CreateSetter(PropertyInfo property)
```

AST · строки 257–272

```
259 Объявляет — Type? collectionInterface = property.PropertyType.GetInterfaces().FirstOrDefault(x => x.IsGenericType && x.GetGenericTypeDefinition() == typeof(ICollection<>));
260 Если collectionInterface != null
262   Объявляет — Type setterType = typeof(CollectionPropertySetter<>).MakeGenericType(typeof(T), collectionInterface.GetGenericArguments()[0]);
263   Возвращает (PropertySetter)Activator.CreateInstance(setterType, property)!
266 Если property.SetMethod != null
268   Возвращает new PropertySetter(property)
271 Возвращает null
```

<a id="sym-9560"></a>

## BgPropertyAttribute

Source/Programs/Shared/EpicGames.BuildGraph/BgObjectDef.cs, строка 289 · method

```
BgPropertyAttribute(string? name = null)
```

Границы Ctags · строки 289–292

```
291 Записывает в Name значение name
```

<a id="sym-9561"></a>

## BgObjectAttribute

Source/Programs/Shared/EpicGames.BuildGraph/BgObjectDef.cs, строка 310 · method

```
BgObjectAttribute(Type serializerType)
```

Границы Ctags · строки 310–313

```
312 Записывает в SerializerType значение serializerType
```

<a id="sym-9562"></a>

## Deserialize

Source/Programs/Shared/EpicGames.BuildGraph/BgObjectDef.cs, строка 326 · method

```
Deserialize(BgObjectDef obj)
```

Явное объявление · строки 326–326

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-9563"></a>

## Deserialize

Source/Programs/Shared/EpicGames.BuildGraph/BgObjectDef.cs, строка 343 · method

```
Deserialize(BgObjectDef<T> obj)
```

Явное объявление · строки 343–343

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-9564"></a>

## Deserialize

Source/Programs/Shared/EpicGames.BuildGraph/BgObjectDef.cs, строка 353 · method

```
Deserialize(BgObjectDef<T> obj)
```

AST · строки 353–358

```
355 Объявляет — T result = new();
356 Вызывает obj.CopyTo(result)
357 Возвращает result
```

<a id="sym-9565"></a>

## BgOptionDef

Source/Programs/Shared/EpicGames.BuildGraph/BgOptionDef.cs, строка 32 · method

```
BgOptionDef(string name)
```

Границы Ctags · строки 32–35

```
34 Записывает в Name значение name
```

<a id="sym-9566"></a>

## GetDefaultArgument

Source/Programs/Shared/EpicGames.BuildGraph/BgOptionDef.cs, строка 41 · method

```
GetDefaultArgument()
```

Явное объявление · строки 41–41

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-9567"></a>

## ToString

Source/Programs/Shared/EpicGames.BuildGraph/BgOptionDef.cs, строка 47 · method

```
ToString()
```

AST · строки 47–50

```
49 Возвращает Name
```

<a id="sym-9568"></a>

## BgBoolOptionDef

Source/Programs/Shared/EpicGames.BuildGraph/BgOptionDef.cs, строка 68 · method

```
BgBoolOptionDef(string name)
```

Границы Ctags · строки 68–71

```
70 Пустое тело функции.
```

<a id="sym-9569"></a>

## GetDefaultArgument

Source/Programs/Shared/EpicGames.BuildGraph/BgOptionDef.cs, строка 74 · method

```
GetDefaultArgument()
```

AST · строки 74–74

```
74 Результат выражения — DefaultValue.ToString()
```

<a id="sym-9570"></a>

## Deserialize

Source/Programs/Shared/EpicGames.BuildGraph/BgOptionDef.cs, строка 83 · method

```
Deserialize(BgObjectDef<BgBoolOptionDef> obj)
```

AST · строки 83–88

```
85 Объявляет — BgBoolOptionDef option = new(obj.Get(x => x.Name, null!));
86 Вызывает obj.CopyTo(option)
87 Возвращает option
```

<a id="sym-9571"></a>

## BgIntOptionDef

Source/Programs/Shared/EpicGames.BuildGraph/BgOptionDef.cs, строка 116 · method

```
BgIntOptionDef(string name)
```

Границы Ctags · строки 116–119

```
118 Пустое тело функции.
```

<a id="sym-9572"></a>

## GetDefaultArgument

Source/Programs/Shared/EpicGames.BuildGraph/BgOptionDef.cs, строка 122 · method

```
GetDefaultArgument()
```

AST · строки 122–122

```
122 Результат выражения — DefaultValue.ToString()
```

<a id="sym-9573"></a>

## Deserialize

Source/Programs/Shared/EpicGames.BuildGraph/BgOptionDef.cs, строка 131 · method

```
Deserialize(BgObjectDef<BgIntOptionDef> obj)
```

AST · строки 131–136

```
133 Объявляет — BgIntOptionDef option = new(obj.Get(x => x.Name, null!));
134 Вызывает obj.CopyTo(option)
135 Возвращает option
```

<a id="sym-9574"></a>

## BgStringOptionDef

Source/Programs/Shared/EpicGames.BuildGraph/BgOptionDef.cs, строка 195 · method

```
BgStringOptionDef(string name)
```

Границы Ctags · строки 195–198

```
197 Пустое тело функции.
```

<a id="sym-9575"></a>

## GetDefaultArgument

Source/Programs/Shared/EpicGames.BuildGraph/BgOptionDef.cs, строка 201 · method

```
GetDefaultArgument()
```

AST · строки 201–201

```
201 Результат выражения — DefaultValue
```

<a id="sym-9576"></a>

## Deserialize

Source/Programs/Shared/EpicGames.BuildGraph/BgOptionDef.cs, строка 210 · method

```
Deserialize(BgObjectDef<BgStringOptionDef> obj)
```

AST · строки 210–215

```
212 Объявляет — BgStringOptionDef option = new(obj.Get(x => x.Name, null!));
213 Вызывает obj.CopyTo(option)
214 Возвращает option
```

<a id="sym-9577"></a>

## BgListOptionDef

Source/Programs/Shared/EpicGames.BuildGraph/BgOptionDef.cs, строка 264 · method

```
BgListOptionDef(string name)
```

Границы Ctags · строки 264–267

```
266 Пустое тело функции.
```

<a id="sym-9578"></a>

## GetDefaultArgument

Source/Programs/Shared/EpicGames.BuildGraph/BgOptionDef.cs, строка 270 · method

```
GetDefaultArgument()
```

AST · строки 270–270

```
270 Результат выражения — DefaultValue
```

<a id="sym-9579"></a>

## Deserialize

Source/Programs/Shared/EpicGames.BuildGraph/BgOptionDef.cs, строка 279 · method

```
Deserialize(BgObjectDef<BgListOptionDef> obj)
```

AST · строки 279–284

```
281 Объявляет — BgListOptionDef option = new(obj.Get(x => x.Name, null!));
282 Вызывает obj.CopyTo(option)
283 Возвращает option
```

<a id="sym-9580"></a>

## BgReport

Source/Programs/Shared/EpicGames.BuildGraph/BgReport.cs, строка 32 · method

```
BgReport(string inName)
```

Границы Ctags · строки 32–35

```
34 Записывает в Name значение inName
```

<a id="sym-9581"></a>

## ToString

Source/Programs/Shared/EpicGames.BuildGraph/BgReport.cs, строка 41 · method

```
ToString()
```

AST · строки 41–44

```
43 Возвращает Name
```

<a id="sym-9582"></a>

## BgThunkDef

Source/Programs/Shared/EpicGames.BuildGraph/BgThunkDef.cs, строка 26 · method

```
BgThunkDef(MethodInfo method, IReadOnlyList<object?> arguments)
```

Границы Ctags · строки 26–30

```
28 Записывает в Method значение method
29 Записывает в Arguments значение arguments
```

<a id="sym-9583"></a>

## BgThunkOutputDef

Source/Programs/Shared/EpicGames.BuildGraph/BgThunkDef.cs, строка 53 · method

```
BgThunkOutputDef(BgThunkDef thunk, int index)
```

Границы Ctags · строки 53–57

```
55 Записывает в Thunk значение thunk
56 Записывает в Index значение index
```

<a id="sym-9584"></a>

## BgAgent

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgAgent.cs, строка 23 · method

```
BgAgent(BgString name, BgString type)
```

Границы Ctags · строки 23–26

```
25 Пустое тело функции.
```

<a id="sym-9585"></a>

## BgAgent

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgAgent.cs, строка 31 · method

```
BgAgent(BgString name, BgList<BgString> types)
```

Границы Ctags · строки 31–36

```
34 Записывает в Name значение name
35 Записывает в Types значение types
```

<a id="sym-9586"></a>

## Write

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgAgent.cs, строка 39 · method

```
Write(BgBytecodeWriter writer)
```

AST · строки 39–45

```
41 Объявляет — BgObject<BgAgentDef> obj = BgObject<BgAgentDef>.Empty;
42 Записывает в obj значение obj.Set(x => x.Name, Name)
43 Записывает в obj значение obj.Set(x => x.PossibleTypes, Types)
44 Вызывает writer.WriteExpr(obj)
```

<a id="sym-9587"></a>

## ToBgString

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgAgent.cs, строка 48 · method

```
ToBgString()
```

AST · строки 48–48

```
48 Результат выражения — "{Agent}"
```

<a id="sym-9588"></a>

## BgAggregate

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgAggregate.cs, строка 28 · method

```
BgAggregate(BgString name, params BgNode[] requires)
```

Границы Ctags · строки 28–31

```
30 Пустое тело функции.
```

<a id="sym-9589"></a>

## BgAggregate

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgAggregate.cs, строка 36 · method

```
BgAggregate(BgString name, params BgList<BgNode>[] requires)
```

Границы Ctags · строки 36–39

```
38 Пустое тело функции.
```

<a id="sym-9590"></a>

## BgAggregate

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgAggregate.cs, строка 44 · method

```
BgAggregate(BgString name, BgList<BgNode> requires, string label)
```

Границы Ctags · строки 44–47

```
46 Пустое тело функции.
```

<a id="sym-9591"></a>

## BgAggregate

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgAggregate.cs, строка 52 · method

```
BgAggregate(BgString name, BgList<BgNode> requires, BgLabel? label = null)
```

Границы Ctags · строки 52–58

```
55 Записывает в Name значение name
56 Записывает в Requires значение requires
57 Записывает в Label значение label
```

<a id="sym-9592"></a>

## Write

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgAggregate.cs, строка 61 · method

```
Write(BgBytecodeWriter writer)
```

AST · строки 61–71

```
63 Объявляет — BgObject<BgAggregateExpressionDef> obj = BgObject<BgAggregateExpressionDef>.Empty;
64 Записывает в obj значение obj.Set(x => x.Name, Name)
65 Записывает в obj значение obj.Set(x => x.RequiredNodes, Requires)
66 Если Label != null
68   Записывает в obj значение obj.Set(x => x.Label, Label)
70 Вызывает writer.WriteExpr(obj)
```

<a id="sym-9593"></a>

## ToBgString

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgAggregate.cs, строка 74 · method

```
ToBgString()
```

AST · строки 74–74

```
74 Результат выражения — Name
```

<a id="sym-9594"></a>

## BgAnnotation

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgAnnotation.cs, строка 21 · method

```
BgAnnotation(BgString name, BgString value)
```

Границы Ctags · строки 21–26

```
24 Записывает в Name значение name
25 Записывает в Value значение value
```

<a id="sym-9595"></a>

## Write

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgAnnotation.cs, строка 29 · method

```
Write(BgBytecodeWriter writer)
```

AST · строки 29–35

```
31 Объявляет — BgObject<BgAnnotationDef> obj = BgObject<BgAnnotationDef>.Empty;
32 Записывает в obj значение obj.Set(x => x.Name, Name)
33 Записывает в obj значение obj.Set(x => x.Value, Value)
34 Вызывает writer.WriteExpr(obj)
```

<a id="sym-9596"></a>

## ToBgString

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgAnnotation.cs, строка 38 · method

```
ToBgString()
```

AST · строки 38–38

```
38 Результат выражения — "{Annotation}"
```

<a id="sym-9597"></a>

## BgBool

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgBool.cs, строка 27 · method

```
BgBool(BgExprFlags flags)
```

Границы Ctags · строки 27–30

```
29 Пустое тело функции.
```

<a id="sym-9598"></a>

## operator BgBool

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgBool.cs, строка 35 · method

```
operator BgBool(bool value)
```

Границы Ctags · строки 35–38

```
37 Возвращает new BgBoolConstantExpr(value)
```

<a id="sym-9599"></a>

## operator &

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgBool.cs, строка 44 · method

```
operator &(BgBool lhs, BgBool rhs)
```

Комментарий исходника

```
<inheritdoc/>
```

<a id="sym-9600"></a>

## operator |

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgBool.cs, строка 47 · method

```
operator |(BgBool lhs, BgBool rhs)
```

Комментарий исходника

```
<inheritdoc/>
```

<a id="sym-9601"></a>

## operator ^

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgBool.cs, строка 50 · method

```
operator ^(BgBool lhs, BgBool rhs)
```

Комментарий исходника

```
<inheritdoc/>
```

<a id="sym-9602"></a>

## operator ==

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgBool.cs, строка 53 · method

```
operator ==(BgBool lhs, BgBool rhs)
```

Комментарий исходника

```
<inheritdoc/>
```

<a id="sym-9603"></a>

## operator !=

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgBool.cs, строка 56 · method

```
operator !=(BgBool lhs, BgBool rhs)
```

Комментарий исходника

```
<inheritdoc/>
```

<a id="sym-9604"></a>

## GetHashCode

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgBool.cs, строка 62 · method

```
GetHashCode()
```

AST · строки 62–62

```
62 Результат выражения — throw new InvalidOperationException()
```

<a id="sym-9605"></a>

## ToBgString

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgBool.cs, строка 65 · method

```
ToBgString()
```

AST · строки 65–65

```
65 Результат выражения — new BgBoolToBgStringExpr(this)
```

<a id="sym-9606"></a>

## BgBoolNotExpr

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgBool.cs, строка 86 · method

```
BgBoolNotExpr(BgBool inner)
```

Границы Ctags · строки 86–90

```
89 Записывает в Inner значение inner
```

<a id="sym-9607"></a>

## Write

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgBool.cs, строка 92 · method

```
Write(BgBytecodeWriter writer)
```

AST · строки 92–96

```
94 Вызывает writer.WriteOpcode(BgOpcode.BoolNot)
95 Вызывает writer.WriteExpr(Inner)
```

<a id="sym-9608"></a>

## BgBoolBinaryExpr

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgBool.cs, строка 105 · method

```
BgBoolBinaryExpr(BgOpcode opcode, BgBool lhs, BgBool rhs)
```

Границы Ctags · строки 105–111

```
108 Записывает в Opcode значение opcode
109 Записывает в Lhs значение lhs
110 Записывает в Rhs значение rhs
```

<a id="sym-9609"></a>

## Write

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgBool.cs, строка 113 · method

```
Write(BgBytecodeWriter writer)
```

AST · строки 113–118

```
115 Вызывает writer.WriteOpcode(Opcode)
116 Вызывает writer.WriteExpr(Lhs)
117 Вызывает writer.WriteExpr(Rhs)
```

<a id="sym-9610"></a>

## BgBoolConstantExpr

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgBool.cs, строка 125 · method

```
BgBoolConstantExpr(bool value)
```

Границы Ctags · строки 125–129

```
128 Записывает в Value значение value
```

<a id="sym-9611"></a>

## BgBoolWrappedExpr

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgBool.cs, строка 138 · method

```
BgBoolWrappedExpr(BgExpr expr)
```

Границы Ctags · строки 138–142

```
141 Записывает в Expr значение expr
```

<a id="sym-9612"></a>

## BgBoolToBgStringExpr

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgBool.cs, строка 151 · method

```
BgBoolToBgStringExpr(BgExpr expr)
```

Границы Ctags · строки 151–155

```
154 Записывает в Expr значение expr
```

<a id="sym-9613"></a>

## Write

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgBool.cs, строка 157 · method

```
Write(BgBytecodeWriter writer)
```

AST · строки 157–161

```
159 Вызывает writer.WriteOpcode(BgOpcode.BoolToString)
160 Вызывает writer.WriteExpr(Expr)
```

<a id="sym-9614"></a>

## BgBoolOption

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgBool.cs, строка 194 · method

```
BgBoolOption(BgString name, BgString? description = null, BgBool? defaultValue = null)
```

Границы Ctags · строки 194–197

```
196 Пустое тело функции.
```

<a id="sym-9615"></a>

## BgBoolOption

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgBool.cs, строка 202 · method

```
BgBoolOption(BgString name, BgString? label, BgString? description, BgBool? defaultValue)
```

Границы Ctags · строки 202–209

```
205 Записывает в Name значение name
206 Записывает в Label значение label
207 Записывает в Description значение description
208 Записывает в DefaultValue значение defaultValue
```

<a id="sym-9616"></a>

## Write

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgBool.cs, строка 212 · method

```
Write(BgBytecodeWriter writer)
```

AST · строки 212–216

```
214 Вызывает writer.WriteOpcode(BgOpcode.BoolOption)
215 Вызывает writer.WriteExpr(CreateOptionsObject())
```

<a id="sym-9617"></a>

## CreateOptionsObject

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgBool.cs, строка 218 · method

```
CreateOptionsObject()
```

AST · строки 218–235

```
220 Объявляет — BgObject<BgBoolOptionDef> option = BgObject<BgBoolOptionDef>.Empty;
221 Записывает в option значение option.Set(x => x.Name, Name)
222 Если Label is not null
224   Записывает в option значение option.Set(x => x.Label, Label)
226 Если Description is not null
228   Записывает в option значение option.Set(x => x.Description, Description)
230 Если DefaultValue is not null
232   Записывает в option значение option.Set(x => x.DefaultValue, DefaultValue)
234 Возвращает option
```

<a id="sym-9618"></a>

## BgEnum

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgEnum.cs, строка 30 · method

```
BgEnum(BgExprFlags flags)
```

Границы Ctags · строки 30–33

```
32 Пустое тело функции.
```

<a id="sym-9619"></a>

## operator BgEnum<TEnum>

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgEnum.cs, строка 38 · method

```
operator BgEnum<TEnum>(TEnum value)
```

Границы Ctags · строки 38–41

```
40 Возвращает new BgEnumConstantExpr<TEnum>(value)
```

<a id="sym-9620"></a>

## Parse

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgEnum.cs, строка 46 · method

```
Parse(BgString value)
```

AST · строки 46–49

```
48 Возвращает new BgEnumParseExpr<TEnum>(value)
```

<a id="sym-9621"></a>

## ToBgString

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgEnum.cs, строка 52 · method

```
ToBgString()
```

AST · строки 52–52

```
52 Результат выражения — new BgEnumToStringExpr<TEnum>(this)
```

<a id="sym-9622"></a>

## Constant

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgEnum.cs, строка 61 · method

```
Constant(object value)
```

AST · строки 61–64

```
63 Возвращает new BgEnumConstantExpr<TEnum>((TEnum)value)
```

<a id="sym-9623"></a>

## Wrap

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgEnum.cs, строка 67 · method

```
Wrap(BgExpr expr)
```

AST · строки 67–70

```
69 Выбрасывает исключение — throw new NotImplementedException();
```

<a id="sym-9624"></a>

## BgEnumConstantExpr

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgEnum.cs, строка 79 · method

```
BgEnumConstantExpr(TEnum value)
```

Границы Ctags · строки 79–83

```
82 Записывает в Value значение value
```

<a id="sym-9625"></a>

## Write

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgEnum.cs, строка 85 · method

```
Write(BgBytecodeWriter writer)
```

AST · строки 85–89

```
87 Вызывает writer.WriteOpcode(BgOpcode.EnumConstant)
88 Вызывает writer.WriteSignedInteger((int)(object)Value)
```

<a id="sym-9626"></a>

## BgEnumParseExpr

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgEnum.cs, строка 96 · method

```
BgEnumParseExpr(BgString value)
```

Границы Ctags · строки 96–100

```
99 Записывает в Value значение value
```

<a id="sym-9627"></a>

## Write

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgEnum.cs, строка 102 · method

```
Write(BgBytecodeWriter writer)
```

AST · строки 102–108

```
104 Вызывает writer.WriteOpcode(BgOpcode.EnumParse)
105 Вызывает writer.WriteExpr(Value)
106 Вызывает writer.WriteExpr(Names)
107 Вызывает writer.WriteExpr(Values)
```

<a id="sym-9628"></a>

## BgEnumToStringExpr

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgEnum.cs, строка 115 · method

```
BgEnumToStringExpr(BgEnum<TEnum> expr)
```

Границы Ctags · строки 115–119

```
118 Записывает в Expr значение expr
```

<a id="sym-9629"></a>

## Write

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgEnum.cs, строка 121 · method

```
Write(BgBytecodeWriter writer)
```

AST · строки 121–127

```
123 Вызывает writer.WriteOpcode(BgOpcode.EnumToString)
124 Вызывает writer.WriteExpr(Expr)
125 Вызывает writer.WriteExpr(BgEnum<TEnum>.Names)
126 Вызывает writer.WriteExpr(BgEnum<TEnum>.Values)
```

<a id="sym-9630"></a>

## BgEnumWrappedExpr

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgEnum.cs, строка 134 · method

```
BgEnumWrappedExpr(BgExpr expr)
```

Границы Ctags · строки 134–138

```
137 Записывает в Expr значение expr
```

<a id="sym-9631"></a>

## Write

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgEnum.cs, строка 140 · method

```
Write(BgBytecodeWriter writer)
```

AST · строки 140–143

```
142 Вызывает Expr.Write(writer)
```

<a id="sym-9632"></a>

## BgExpr

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgExpr.cs, строка 56 · method

```
BgExpr(BgExprFlags flags)
```

Границы Ctags · строки 56–59

```
58 Записывает в Flags значение flags
```

<a id="sym-9633"></a>

## Write

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgExpr.cs, строка 90 · method

```
Write(BgBytecodeWriter writer)
```

Явное объявление · строки 90–90

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-9634"></a>

## ToBgString

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgExpr.cs, строка 95 · method

```
ToBgString()
```

Явное объявление · строки 95–95

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-9635"></a>

## BgChooseExpr

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgExpr.cs, строка 104 · method

```
BgChooseExpr(BgBool condition, T valueIfTrue, T valueIfFalse)
```

Границы Ctags · строки 104–110

```
107 Записывает в Condition значение condition
108 Записывает в ValueIfTrue значение valueIfTrue
109 Записывает в ValueIfFalse значение valueIfFalse
```

<a id="sym-9636"></a>

## Write

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgExpr.cs, строка 112 · method

```
Write(BgBytecodeWriter writer)
```

AST · строки 112–118

```
114 Вызывает writer.WriteOpcode(BgOpcode.Choose)
115 Вызывает writer.WriteExpr(Condition)
116 Вызывает writer.WriteExprAsFragment(ValueIfTrue)
117 Вызывает writer.WriteExprAsFragment(ValueIfFalse)
```

<a id="sym-9637"></a>

## ToBgString

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgExpr.cs, строка 120 · method

```
ToBgString()
```

AST · строки 120–120

```
120 Результат выражения — throw new InvalidOperationException()
```

<a id="sym-9638"></a>

## BgThrowExpr

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgExpr.cs, строка 129 · method

```
BgThrowExpr(string sourcePath, int sourceLine, BgString message)
```

Границы Ctags · строки 129–135

```
132 Записывает в SourcePath значение sourcePath
133 Записывает в SourceLine значение sourceLine
134 Записывает в Message значение message
```

<a id="sym-9639"></a>

## Write

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgExpr.cs, строка 137 · method

```
Write(BgBytecodeWriter writer)
```

AST · строки 137–143

```
139 Вызывает writer.WriteOpcode(BgOpcode.Throw)
140 Вызывает writer.WriteString(SourcePath)
141 Вызывает writer.WriteUnsignedInteger(SourceLine)
142 Вызывает writer.WriteExpr(Message)
```

<a id="sym-9640"></a>

## ToBgString

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgExpr.cs, строка 145 · method

```
ToBgString()
```

AST · строки 145–145

```
145 Результат выражения — Message
```

<a id="sym-9641"></a>

## BgNullExpr

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgExpr.cs, строка 150 · method

```
BgNullExpr()
```

Границы Ctags · строки 150–153

```
152 Пустое тело функции.
```

<a id="sym-9642"></a>

## Write

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgExpr.cs, строка 155 · method

```
Write(BgBytecodeWriter writer)
```

AST · строки 155–158

```
157 Вызывает writer.WriteOpcode(BgOpcode.Null)
```

<a id="sym-9643"></a>

## ToBgString

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgExpr.cs, строка 160 · method

```
ToBgString()
```

AST · строки 160–160

```
160 Результат выражения — "null"
```

<a id="sym-9644"></a>

## BgFileSet

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgFileSet.cs, строка 24 · method

```
BgFileSet(BgExprFlags flags)
```

Границы Ctags · строки 24–27

```
26 Пустое тело функции.
```

<a id="sym-9645"></a>

## operator BgFileSet

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgFileSet.cs, строка 33 · method

```
operator BgFileSet(FileSet fileSet)
```

Границы Ctags · строки 33–36

```
35 Возвращает new BgFileSetOutputExpr(fileSet)
```

<a id="sym-9646"></a>

## ToBgString

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgFileSet.cs, строка 39 · method

```
ToBgString()
```

AST · строки 39–39

```
39 Результат выражения — "{FileSet}"
```

<a id="sym-9647"></a>

## Constant

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgFileSet.cs, строка 48 · method

```
Constant(object value)
```

AST · строки 48–53

```
50 Объявляет — BgObjectDef obj = (BgObjectDef)value;
51 Объявляет — BgNodeOutput[] outputs = [.. obj.Deserialize<BgNodeOutputExprDef>().Flatten()];
52 Возвращает new BgFileSetInputExpr(outputs)
```

<a id="sym-9648"></a>

## BgFileSetInputExpr

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgFileSet.cs, строка 65 · method

```
BgFileSetInputExpr(BgNodeOutput[] outputs)
```

Границы Ctags · строки 65–69

```
68 Записывает в Outputs значение outputs
```

<a id="sym-9649"></a>

## Write

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgFileSet.cs, строка 71 · method

```
Write(BgBytecodeWriter writer)
```

AST · строки 71–74

```
73 Выбрасывает исключение — throw new NotImplementedException();
```

<a id="sym-9650"></a>

## BgFileSetOutputExpr

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgFileSet.cs, строка 91 · method

```
BgFileSetOutputExpr(FileSet value)
```

Границы Ctags · строки 91–95

```
94 Записывает в Value значение value
```

<a id="sym-9651"></a>

## Write

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgFileSet.cs, строка 98 · method

```
Write(BgBytecodeWriter writer)
```

AST · строки 98–101

```
100 Выбрасывает исключение — throw new NotImplementedException();
```

<a id="sym-9652"></a>

## BgFileSetFromNodeExpr

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgFileSet.cs, строка 108 · method

```
BgFileSetFromNodeExpr(BgNode node)
```

Границы Ctags · строки 108–112

```
111 Записывает в Node значение node
```

<a id="sym-9653"></a>

## Write

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgFileSet.cs, строка 114 · method

```
Write(BgBytecodeWriter writer)
```

AST · строки 114–119

```
116 Объявляет — BgObject<BgNodeOutputExprDef> obj = BgObject<BgNodeOutputExprDef>.Empty;
117 Записывает в obj значение obj.Set(x => x.ProducingNode, Node)
118 Вызывает writer.WriteExpr(obj)
```

<a id="sym-9654"></a>

## BgFileSetFromNodeOutputExpr

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgFileSet.cs, строка 127 · method

```
BgFileSetFromNodeOutputExpr(BgNode node, int outputIndex)
```

Границы Ctags · строки 127–132

```
130 Записывает в Node значение node
131 Записывает в OutputIndex значение outputIndex
```

<a id="sym-9655"></a>

## Write

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgFileSet.cs, строка 134 · method

```
Write(BgBytecodeWriter writer)
```

AST · строки 134–140

```
136 Объявляет — BgObject<BgNodeOutputExprDef> obj = BgObject<BgNodeOutputExprDef>.Empty;
137 Записывает в obj значение obj.Set(x => x.ProducingNode, Node)
138 Записывает в obj значение obj.Set(x => x.OutputIndex, (BgInt)OutputIndex)
139 Вызывает writer.WriteExpr(obj)
```

<a id="sym-9656"></a>

## BgFileSetWrappedExpr

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgFileSet.cs, строка 147 · method

```
BgFileSetWrappedExpr(BgExpr expr)
```

Границы Ctags · строки 147–151

```
150 Записывает в Expr значение expr
```

<a id="sym-9657"></a>

## BgFunc

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgFunc.cs, строка 21 · method

```
BgFunc(BgExpr body)
```

Границы Ctags · строки 21–26

```
25 Записывает в Body значение body
```

<a id="sym-9658"></a>

## BgFunc

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgFunc.cs, строка 40 · method

```
BgFunc(Func<TResult> func)
```

Границы Ctags · строки 40–43

```
42 Пустое тело функции.
```

<a id="sym-9659"></a>

## Call

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgFunc.cs, строка 54 · method

```
Call()
```

AST · строки 54–54

```
54 Результат выражения — BgType.Wrap<TResult>(new BgFuncCallExpr<TResult>(this))
```

<a id="sym-9660"></a>

## BgFunc

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgFunc.cs, строка 70 · method

```
BgFunc(Func<TArg, TResult> func)
```

Границы Ctags · строки 70–73

```
72 Пустое тело функции.
```

<a id="sym-9661"></a>

## BgFunc

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgFunc.cs, строка 103 · method

```
BgFunc(Func<TArg1, TArg2, TResult> func)
```

Границы Ctags · строки 103–106

```
105 Пустое тело функции.
```

<a id="sym-9662"></a>

## Call

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgFunc.cs, строка 119 · method

```
Call(TArg1 arg1, TArg2 arg2)
```

AST · строки 119–119

```
119 Результат выражения — BgType.Wrap<TResult>(new BgFuncCallExpr<TResult>(this, arg1, arg2))
```

<a id="sym-9663"></a>

## BgFuncArgumentExpr

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgFunc.cs, строка 128 · method

```
BgFuncArgumentExpr(uint index)
```

Границы Ctags · строки 128–132

```
131 Записывает в Index значение index
```

<a id="sym-9664"></a>

## Write

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgFunc.cs, строка 134 · method

```
Write(BgBytecodeWriter writer)
```

AST · строки 134–138

```
136 Вызывает writer.WriteOpcode(BgOpcode.Argument)
137 Вызывает writer.WriteUnsignedInteger(Index)
```

<a id="sym-9665"></a>

## ToBgString

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgFunc.cs, строка 140 · method

```
ToBgString()
```

AST · строки 140–140

```
140 Результат выражения — "{Function}"
```

<a id="sym-9666"></a>

## BgFuncCallExpr

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgFunc.cs, строка 148 · method

```
BgFuncCallExpr(BgFunc function, params BgExpr[] arguments)
```

Границы Ctags · строки 148–153

```
151 Записывает в _function значение function
152 Записывает в _arguments значение arguments
```

<a id="sym-9667"></a>

## Write

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgFunc.cs, строка 155 · method

```
Write(BgBytecodeWriter writer)
```

AST · строки 155–164

```
157 Вызывает writer.WriteOpcode(BgOpcode.Call)
158 Вызывает writer.WriteExprAsFragment(_function.Body)
159 Вызывает writer.WriteUnsignedInteger((uint)_arguments.Length)
160 Перебор — foreach (BgExpr argument in _arguments)
162   Вызывает argument.Write(writer)
```

<a id="sym-9668"></a>

## ToBgString

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgFunc.cs, строка 166 · method

```
ToBgString()
```

AST · строки 166–166

```
166 Результат выражения — throw new InvalidOperationException()
```

<a id="sym-9669"></a>

## BgGraph

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgGraph.cs, строка 23 · method

```
BgGraph(BgList<BgNode> nodes, BgList<BgAggregate> aggregates)
```

Границы Ctags · строки 23–28

```
26 Записывает в Nodes значение nodes
27 Записывает в Aggregates значение aggregates
```

<a id="sym-9670"></a>

## operator BgGraph

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgGraph.cs, строка 33 · method

```
operator BgGraph(BgNode node)
```

Границы Ctags · строки 33–36

```
35 Возвращает new BgGraph(node, BgList<BgAggregate>.Empty)
```

<a id="sym-9671"></a>

## operator BgGraph

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgGraph.cs, строка 41 · method

```
operator BgGraph(BgList<BgNode> nodes)
```

Границы Ctags · строки 41–44

```
43 Возвращает new BgGraph(nodes, BgList<BgAggregate>.Empty)
```

<a id="sym-9672"></a>

## operator BgGraph

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgGraph.cs, строка 49 · method

```
operator BgGraph(BgAggregate aggregate)
```

Границы Ctags · строки 49–52

```
51 Возвращает new BgGraph(BgList<BgNode>.Empty, aggregate)
```

<a id="sym-9673"></a>

## operator BgGraph

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgGraph.cs, строка 57 · method

```
operator BgGraph(BgList<BgAggregate> aggregates)
```

Границы Ctags · строки 57–60

```
59 Возвращает new BgGraph(BgList<BgNode>.Empty, aggregates)
```

<a id="sym-9674"></a>

## Write

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgGraph.cs, строка 63 · method

```
Write(BgBytecodeWriter writer)
```

AST · строки 63–69

```
65 Объявляет — BgObject<BgGraphExpressionDef> obj = BgObject<BgGraphExpressionDef>.Empty;
66 Записывает в obj значение obj.Set(x => x.Nodes, Nodes)
67 Записывает в obj значение obj.Set(x => x.Aggregates, Aggregates)
68 Вызывает writer.WriteExpr(obj)
```

<a id="sym-9675"></a>

## ToBgString

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgGraph.cs, строка 72 · method

```
ToBgString()
```

AST · строки 72–72

```
72 Результат выражения — "{Graph}"
```

<a id="sym-9676"></a>

## operator BgInt

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgInt.cs, строка 16 · method

```
operator BgInt(int value)
```

Границы Ctags · строки 16–19

```
18 Возвращает new BgIntConstantExpr(value)
```

<a id="sym-9677"></a>

## BgInt

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgInt.cs, строка 25 · method

```
BgInt(BgExprFlags flags)
```

Границы Ctags · строки 25–28

```
27 Пустое тело функции.
```

<a id="sym-9678"></a>

## operator +

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgInt.cs, строка 34 · method

```
operator +(BgInt lhs, BgInt rhs)
```

Комментарий исходника

```
<inheritdoc/>
```

<a id="sym-9679"></a>

## operator -

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgInt.cs, строка 37 · method

```
operator -(BgInt lhs, BgInt rhs)
```

Комментарий исходника

```
<inheritdoc/>
```

<a id="sym-9680"></a>

## operator *

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgInt.cs, строка 40 · method

```
operator *(BgInt lhs, BgInt rhs)
```

Комментарий исходника

```
<inheritdoc/>
```

<a id="sym-9681"></a>

## operator /

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgInt.cs, строка 43 · method

```
operator /(BgInt lhs, BgInt rhs)
```

Комментарий исходника

```
<inheritdoc/>
```

<a id="sym-9682"></a>

## operator %

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgInt.cs, строка 46 · method

```
operator %(BgInt lhs, BgInt rhs)
```

Комментарий исходника

```
<inheritdoc/>
```

<a id="sym-9683"></a>

## operator <

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgInt.cs, строка 49 · method

```
operator <(BgInt lhs, BgInt rhs)
```

Комментарий исходника

```
<inheritdoc/>
```

<a id="sym-9684"></a>

## operator >

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgInt.cs, строка 52 · method

```
operator >(BgInt lhs, BgInt rhs)
```

Комментарий исходника

```
<inheritdoc/>
```

<a id="sym-9685"></a>

## operator ==

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgInt.cs, строка 55 · method

```
operator ==(BgInt lhs, BgInt rhs)
```

Комментарий исходника

```
<inheritdoc/>
```

<a id="sym-9686"></a>

## operator !=

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgInt.cs, строка 58 · method

```
operator !=(BgInt lhs, BgInt rhs)
```

Комментарий исходника

```
<inheritdoc/>
```

<a id="sym-9687"></a>

## operator <=

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgInt.cs, строка 61 · method

```
operator <=(BgInt lhs, BgInt rhs)
```

Комментарий исходника

```
<inheritdoc/>
```

<a id="sym-9688"></a>

## operator >=

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgInt.cs, строка 64 · method

```
operator >=(BgInt lhs, BgInt rhs)
```

Комментарий исходника

```
<inheritdoc/>
```

<a id="sym-9689"></a>

## GetHashCode

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgInt.cs, строка 70 · method

```
GetHashCode()
```

AST · строки 70–70

```
70 Результат выражения — throw new InvalidOperationException()
```

<a id="sym-9690"></a>

## ToBgString

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgInt.cs, строка 73 · method

```
ToBgString()
```

AST · строки 73–76

```
75 Выбрасывает исключение — throw new NotImplementedException();
```

<a id="sym-9691"></a>

## BgIntUnaryExpr

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgInt.cs, строка 98 · method

```
BgIntUnaryExpr(BgOpcode opcode, BgInt value)
```

Границы Ctags · строки 98–103

```
101 Записывает в Opcode значение opcode
102 Записывает в Value значение value
```

<a id="sym-9692"></a>

## Write

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgInt.cs, строка 105 · method

```
Write(BgBytecodeWriter writer)
```

AST · строки 105–109

```
107 Вызывает writer.WriteOpcode(Opcode)
108 Вызывает writer.WriteExpr(Value)
```

<a id="sym-9693"></a>

## BgIntBinaryExpr

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgInt.cs, строка 118 · method

```
BgIntBinaryExpr(BgOpcode opcode, BgInt lhs, BgInt rhs)
```

Границы Ctags · строки 118–124

```
121 Записывает в Opcode значение opcode
122 Записывает в Lhs значение lhs
123 Записывает в Rhs значение rhs
```

<a id="sym-9694"></a>

## Write

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgInt.cs, строка 126 · method

```
Write(BgBytecodeWriter writer)
```

AST · строки 126–131

```
128 Вызывает writer.WriteOpcode(Opcode)
129 Вызывает writer.WriteExpr(Lhs)
130 Вызывает writer.WriteExpr(Rhs)
```

<a id="sym-9695"></a>

## BgIntTestExpr

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgInt.cs, строка 140 · method

```
BgIntTestExpr(BgOpcode opcode, BgInt lhs, BgInt rhs)
```

Границы Ctags · строки 140–146

```
143 Записывает в Opcode значение opcode
144 Записывает в Lhs значение lhs
145 Записывает в Rhs значение rhs
```

<a id="sym-9696"></a>

## Write

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgInt.cs, строка 148 · method

```
Write(BgBytecodeWriter writer)
```

AST · строки 148–153

```
150 Вызывает writer.WriteOpcode(Opcode)
151 Вызывает writer.WriteExpr(Lhs)
152 Вызывает writer.WriteExpr(Rhs)
```

<a id="sym-9697"></a>

## BgIntChooseExpr

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgInt.cs, строка 162 · method

```
BgIntChooseExpr(BgBool condition, BgInt valueIfTrue, BgInt valueIfFalse)
```

Границы Ctags · строки 162–168

```
165 Записывает в Condition значение condition
166 Записывает в ValueIfTrue значение valueIfTrue
167 Записывает в ValueIfFalse значение valueIfFalse
```

<a id="sym-9698"></a>

## Write

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgInt.cs, строка 170 · method

```
Write(BgBytecodeWriter writer)
```

AST · строки 170–176

```
172 Вызывает writer.WriteOpcode(BgOpcode.Choose)
173 Вызывает writer.WriteExpr(Condition)
174 Вызывает writer.WriteExpr(ValueIfTrue)
175 Вызывает writer.WriteExpr(ValueIfFalse)
```

<a id="sym-9699"></a>

## BgIntConstantExpr

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgInt.cs, строка 183 · method

```
BgIntConstantExpr(int value)
```

Границы Ctags · строки 183–187

```
186 Записывает в Value значение value
```

<a id="sym-9700"></a>

## Write

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgInt.cs, строка 189 · method

```
Write(BgBytecodeWriter writer)
```

AST · строки 189–193

```
191 Вызывает writer.WriteOpcode(BgOpcode.IntLiteral)
192 Вызывает writer.WriteSignedInteger(Value)
```

<a id="sym-9701"></a>

## BgIntWrappedExpr

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgInt.cs, строка 200 · method

```
BgIntWrappedExpr(BgExpr expr)
```

Границы Ctags · строки 200–204

```
203 Записывает в Expr значение expr
```

<a id="sym-9702"></a>

## BgIntToBgStringExpr

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgInt.cs, строка 213 · method

```
BgIntToBgStringExpr(BgInt expr)
```

Границы Ctags · строки 213–217

```
216 Записывает в Expr значение expr
```

<a id="sym-9703"></a>

## Write

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgInt.cs, строка 219 · method

```
Write(BgBytecodeWriter writer)
```

AST · строки 219–223

```
221 Вызывает writer.WriteOpcode(BgOpcode.IntToString)
222 Вызывает writer.WriteExpr(Expr)
```

<a id="sym-9704"></a>

## BgIntOption

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgInt.cs, строка 266 · method

```
BgIntOption(string name, BgString? description = null, BgInt? defaultValue = null, BgInt? minValue = null, BgInt? maxValue = null, BgString? label = null)
```

Границы Ctags · строки 266–275

```
269 Записывает в Name значение name
270 Записывает в Label значение label
271 Записывает в Description значение description
272 Записывает в DefaultValue значение defaultValue
273 Записывает в MinValue значение minValue
274 Записывает в MaxValue значение maxValue
```

<a id="sym-9705"></a>

## Write

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgInt.cs, строка 278 · method

```
Write(BgBytecodeWriter writer)
```

AST · строки 278–282

```
280 Вызывает writer.WriteOpcode(BgOpcode.IntOption)
281 Вызывает writer.WriteExpr(CreateOptionsObject())
```

<a id="sym-9706"></a>

## CreateOptionsObject

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgInt.cs, строка 284 · method

```
CreateOptionsObject()
```

AST · строки 284–309

```
286 Объявляет — BgObject<BgIntOptionDef> option = BgObject<BgIntOptionDef>.Empty;
287 Записывает в option значение option.Set(x => x.Name, Name)
288 Если Label is not null
290   Записывает в option значение option.Set(x => x.Label, Label)
292 Если Description is not null
294   Записывает в option значение option.Set(x => x.Description, Description)
296 Если DefaultValue is not null
298   Записывает в option значение option.Set(x => x.DefaultValue, DefaultValue)
300 Если MinValue is not null
302   Записывает в option значение option.Set(x => x.MinValue, MinValue)
304 Если MaxValue is not null
306   Записывает в option значение option.Set(x => x.MaxValue, MaxValue)
308 Возвращает option
```

<a id="sym-9707"></a>

## base

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgLabel.cs, строка 39 · method

```
base(BgExprFlags.ForceFragment)
```

Границы Ctags · строки 39–46

```
41 Записывает в DashboardName значение name
42 Записывает в DashboardCategory значение category
43 Записывает в UgsBadge значение ugsBadge
44 Записывает в UgsProject значение ugsProject
45 Записывает в Change значение change
```

<a id="sym-9708"></a>

## Write

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgLabel.cs, строка 49 · method

```
Write(BgBytecodeWriter writer)
```

AST · строки 49–73

```
51 Объявляет — BgObject<BgLabelDef> obj = BgObject<BgLabelDef>.Empty;
52 Если DashboardName is not null
54   Записывает в obj значение obj.Set(x => x.DashboardName, DashboardName)
56 Если DashboardCategory is not null
58   Записывает в obj значение obj.Set(x => x.DashboardCategory, DashboardCategory)
60 Если UgsBadge is not null
62   Записывает в obj значение obj.Set(x => x.UgsBadge, UgsBadge)
64 Если UgsProject is not null
66   Записывает в obj значение obj.Set(x => x.UgsProject, UgsProject)
68 Если Change is not null
70   Записывает в obj значение obj.Set(x => x.Change, Change)
72 Вызывает writer.WriteExpr(obj)
```

<a id="sym-9709"></a>

## ToBgString

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgLabel.cs, строка 76 · method

```
ToBgString()
```

AST · строки 76–76

```
76 Результат выражения — "{Label}"
```

<a id="sym-9710"></a>

## Create

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgList.cs, строка 34 · method

```
Create(params string[] items)
```

AST · строки 34–34

```
34 Результат выражения — BgList<BgString>.Create(items.Select(x => (BgString)x))
```

<a id="sym-9711"></a>

## BgList

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgList.cs, строка 86 · method

```
BgList(BgExprFlags flags)
```

Границы Ctags · строки 86–89

```
88 Пустое тело функции.
```

<a id="sym-9712"></a>

## Concat

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgList.cs, строка 129 · method

```
Concat(BgList<T> lhs, BgList<T> rhs)
```

AST · строки 129–129

```
129 Результат выражения — new BgListConcatExpr<T>(lhs, rhs)
```

<a id="sym-9713"></a>

## Concat

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgList.cs, строка 136 · method

```
Concat(params BgList<T>[] others)
```

AST · строки 136–144

```
138 Объявляет — BgList<T> result = Empty;
139 Цикл — for (int idx = 0; idx < others.Length; idx++)
141   Записывает в result значение Concat(result, others[idx])
143 Возвращает result
```

<a id="sym-9714"></a>

## Add

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgList.cs, строка 170 · method

```
Add(IEnumerable<T> items)
```

AST · строки 170–178

```
172 Объявляет — BgList<T> list = this;
173 Перебор — foreach (T item in items)
175   Записывает в list значение list.Add(item)
177 Возвращает list
```

<a id="sym-9715"></a>

## Distinct

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgList.cs, строка 204 · method

```
Distinct()
```

AST · строки 204–204

```
204 Результат выражения — new BgListDistinctExpr<T>(this)
```

<a id="sym-9716"></a>

## Lazy

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgList.cs, строка 222 · method

```
Lazy()
```

AST · строки 222–222

```
222 Результат выражения — new BgListLazyEval<T>(this)
```

<a id="sym-9717"></a>

## ToBgString

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgList.cs, строка 225 · method

```
ToBgString()
```

AST · строки 225–225

```
225 Результат выражения — "{List}"
```

<a id="sym-9718"></a>

## Constant

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgList.cs, строка 234 · method

```
Constant(object value)
```

AST · строки 234–245

```
236 Объявляет — IEnumerable<object> elements = (IEnumerable<object>)value;
238 Объявляет — List<T> items = [];
239 Перебор — foreach (object element in elements)
241   Вызывает items.Add(BgType.Constant<T>(element))
244 Возвращает new BgListConstantExpr<T>(items)
```

<a id="sym-9719"></a>

## BgListEmptyExpr

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgList.cs, строка 256 · method

```
BgListEmptyExpr()
```

Границы Ctags · строки 256–259

```
258 Пустое тело функции.
```

<a id="sym-9720"></a>

## Write

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgList.cs, строка 261 · method

```
Write(BgBytecodeWriter writer)
```

AST · строки 261–264

```
263 Вызывает writer.WriteOpcode(BgOpcode.ListEmpty)
```

<a id="sym-9721"></a>

## BgListConstantExpr

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgList.cs, строка 271 · method

```
BgListConstantExpr(IEnumerable<T> value)
```

Границы Ctags · строки 271–275

```
274 Записывает в Value значение [.. value]
```

<a id="sym-9722"></a>

## Write

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgList.cs, строка 277 · method

```
Write(BgBytecodeWriter writer)
```

AST · строки 277–280

```
279 Выбрасывает исключение — throw new NotImplementedException();
```

<a id="sym-9723"></a>

## BgListPushExpr

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgList.cs, строка 288 · method

```
BgListPushExpr(BgList<T> list, T item)
```

Границы Ctags · строки 288–293

```
291 Записывает в List значение list
292 Записывает в Item значение item
```

<a id="sym-9724"></a>

## Write

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgList.cs, строка 295 · method

```
Write(BgBytecodeWriter writer)
```

AST · строки 295–309

```
297 Если (Item.Flags & BgExprFlags.Eager) != 0
299   Вызывает writer.WriteOpcode(BgOpcode.ListPush)
300   Вызывает writer.WriteExpr(List)
301   Вызывает writer.WriteExpr(Item)
304 Иначе
305   Вызывает writer.WriteOpcode(BgOpcode.ListPushLazy)
306   Вызывает writer.WriteExpr(List)
307   Вызывает writer.WriteExprAsFragment(Item)
```

<a id="sym-9725"></a>

## BgListCountExpr

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgList.cs, строка 316 · method

```
BgListCountExpr(BgList<T> list)
```

Границы Ctags · строки 316–320

```
319 Записывает в List значение list
```

<a id="sym-9726"></a>

## Write

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgList.cs, строка 322 · method

```
Write(BgBytecodeWriter writer)
```

AST · строки 322–326

```
324 Вызывает writer.WriteOpcode(BgOpcode.ListCount)
325 Вызывает writer.WriteExpr(List)
```

<a id="sym-9727"></a>

## BgListConcatExpr

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgList.cs, строка 334 · method

```
BgListConcatExpr(BgList<T> lhs, BgList<T> rhs)
```

Границы Ctags · строки 334–339

```
337 Записывает в Lhs значение lhs
338 Записывает в Rhs значение rhs.Lazy()
```

<a id="sym-9728"></a>

## Write

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgList.cs, строка 341 · method

```
Write(BgBytecodeWriter writer)
```

AST · строки 341–346

```
343 Вызывает writer.WriteOpcode(BgOpcode.ListConcat)
344 Вызывает writer.WriteExpr(Lhs)
345 Вызывает writer.WriteExpr(Rhs)
```

<a id="sym-9729"></a>

## BgListElementExpr

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgList.cs, строка 354 · method

```
BgListElementExpr(BgList<T> list, BgInt index)
```

Границы Ctags · строки 354–359

```
357 Записывает в List значение list
358 Записывает в Index значение index
```

<a id="sym-9730"></a>

## Write

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgList.cs, строка 361 · method

```
Write(BgBytecodeWriter writer)
```

AST · строки 361–366

```
363 Вызывает writer.WriteOpcode(BgOpcode.ListElement)
364 Вызывает writer.WriteExpr(List)
365 Вызывает writer.WriteExpr(Index)
```

<a id="sym-9731"></a>

## ToBgString

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgList.cs, строка 368 · method

```
ToBgString()
```

AST · строки 368–368

```
368 Результат выражения — throw new InvalidOperationException()
```

<a id="sym-9732"></a>

## BgListDistinctExpr

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgList.cs, строка 375 · method

```
BgListDistinctExpr(BgList<T> source)
```

Границы Ctags · строки 375–379

```
378 Записывает в Source значение source
```

<a id="sym-9733"></a>

## Write

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgList.cs, строка 381 · method

```
Write(BgBytecodeWriter writer)
```

AST · строки 381–385

```
383 Вызывает writer.WriteOpcode(BgOpcode.ListDistinct)
384 Вызывает writer.WriteExpr(Source)
```

<a id="sym-9734"></a>

## BgListSelectExpr

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgList.cs, строка 393 · method

```
BgListSelectExpr(BgList<TIn> source, BgFunc<TIn, TOut> function)
```

Границы Ctags · строки 393–398

```
396 Записывает в Source значение source
397 Записывает в Function значение function
```

<a id="sym-9735"></a>

## Write

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgList.cs, строка 400 · method

```
Write(BgBytecodeWriter writer)
```

AST · строки 400–405

```
402 Вызывает writer.WriteOpcode(BgOpcode.ListSelect)
403 Вызывает writer.WriteExpr(Source)
404 Вызывает writer.WriteExprAsFragment(Function.Body)
```

<a id="sym-9736"></a>

## BgListWhereExpr

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgList.cs, строка 413 · method

```
BgListWhereExpr(BgList<T> source, BgFunc<T, BgBool> predicate)
```

Границы Ctags · строки 413–418

```
416 Записывает в Source значение source
417 Записывает в Predicate значение predicate
```

<a id="sym-9737"></a>

## Write

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgList.cs, строка 420 · method

```
Write(BgBytecodeWriter writer)
```

AST · строки 420–425

```
422 Вызывает writer.WriteOpcode(BgOpcode.ListWhere)
423 Вызывает writer.WriteExpr(Source)
424 Вызывает writer.WriteExprAsFragment(Predicate.Body)
```

<a id="sym-9738"></a>

## BgListUnionExpr

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgList.cs, строка 433 · method

```
BgListUnionExpr(BgList<T> input, BgList<T> other)
```

Границы Ctags · строки 433–438

```
436 Записывает в Input значение input
437 Записывает в Other значение other.Lazy()
```

<a id="sym-9739"></a>

## Write

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgList.cs, строка 440 · method

```
Write(BgBytecodeWriter writer)
```

AST · строки 440–445

```
442 Вызывает writer.WriteOpcode(BgOpcode.ListUnion)
443 Вызывает writer.WriteExpr(Input)
444 Вызывает writer.WriteExpr(Other)
```

<a id="sym-9740"></a>

## BgListExceptExpr

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgList.cs, строка 453 · method

```
BgListExceptExpr(BgList<T> input, BgList<T> other)
```

Границы Ctags · строки 453–458

```
456 Записывает в Input значение input
457 Записывает в Other значение other
```

<a id="sym-9741"></a>

## Write

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgList.cs, строка 460 · method

```
Write(BgBytecodeWriter writer)
```

AST · строки 460–465

```
462 Вызывает writer.WriteOpcode(BgOpcode.ListExcept)
463 Вызывает writer.WriteExpr(Input)
464 Вызывает writer.WriteExpr(Other)
```

<a id="sym-9742"></a>

## BgListContainsExpr

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgList.cs, строка 473 · method

```
BgListContainsExpr(BgList<T> list, T item)
```

Границы Ctags · строки 473–478

```
476 Записывает в List значение list
477 Записывает в Item значение item
```

<a id="sym-9743"></a>

## Write

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgList.cs, строка 480 · method

```
Write(BgBytecodeWriter writer)
```

AST · строки 480–485

```
482 Вызывает writer.WriteOpcode(BgOpcode.ListContains)
483 Вызывает writer.WriteExpr(List)
484 Вызывает writer.WriteExpr(Item)
```

<a id="sym-9744"></a>

## BgListLazyEval

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgList.cs, строка 492 · method

```
BgListLazyEval(BgList<T> list)
```

Границы Ctags · строки 492–496

```
495 Записывает в List значение list
```

<a id="sym-9745"></a>

## Write

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgList.cs, строка 498 · method

```
Write(BgBytecodeWriter writer)
```

AST · строки 498–502

```
500 Вызывает writer.WriteOpcode(BgOpcode.ListLazy)
501 Вызывает writer.WriteExprAsFragment(List)
```

<a id="sym-9746"></a>

## BgListWrappedExpr

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgList.cs, строка 509 · method

```
BgListWrappedExpr(BgExpr expr)
```

Границы Ctags · строки 509–513

```
512 Записывает в Expr значение expr
```

<a id="sym-9747"></a>

## BgListOption

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgList.cs, строка 563 · method

```
BgListOption(string name, BgString? description = null, BgString? defaultValue = null, BgListOptionStyle style = BgListOptionStyle.CheckList, BgList<BgString>? values = null, BgList<BgString>? valueDescriptions = null, BgString? label = null)
```

Границы Ctags · строки 563–573

```
566 Записывает в Name значение name
567 Записывает в Label значение label
568 Записывает в Description значение description
569 Записывает в DefaultValue значение defaultValue
570 Записывает в Style значение style
571 Записывает в Values значение values
572 Записывает в ValueDescriptions значение valueDescriptions
```

<a id="sym-9748"></a>

## Write

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgList.cs, строка 576 · method

```
Write(BgBytecodeWriter writer)
```

AST · строки 576–580

```
578 Вызывает writer.WriteOpcode(BgOpcode.ListOption)
579 Вызывает writer.WriteExpr(CreateOptionsObject())
```

<a id="sym-9749"></a>

## CreateOptionsObject

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgList.cs, строка 582 · method

```
CreateOptionsObject()
```

AST · строки 582–611

```
584 Объявляет — BgObject<BgListOptionDef> option = BgObject<BgListOptionDef>.Empty;
585 Записывает в option значение option.Set(x => x.Name, Name)
586 Если Label is not null
588   Записывает в option значение option.Set(x => x.Label, Label)
590 Если Description is not null
592   Записывает в option значение option.Set(x => x.Description, Description)
594 Если DefaultValue is not null
596   Записывает в option значение option.Set(x => x.DefaultValue, DefaultValue)
598 Если Style is not null
600   Записывает в option значение option.Set(x => x.Style, Style)
602 Если Values is not null
604   Записывает в option значение option.Set(x => x.Values, Values)
606 Если ValueDescriptions is not null
608   Записывает в option значение option.Set(x => x.ValueDescriptions, ValueDescriptions)
610 Возвращает option
```

<a id="sym-9750"></a>

## BgNodeException

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgNode.cs, строка 23 · method

```
BgNodeException(string message)
```

Границы Ctags · строки 23–25

```
24 Пустое тело функции.
```

<a id="sym-9751"></a>

## BgNodeNameAttribute

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgNode.cs, строка 43 · method

```
BgNodeNameAttribute(string template)
```

Границы Ctags · строки 43–46

```
45 Записывает в Template значение template
```

<a id="sym-9752"></a>

## BgNode

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgNode.cs, строка 112 · method

```
BgNode(BgThunk thunk, BgAgent agent, BgString? name = null)
```

Границы Ctags · строки 112–119

```
115 Записывает в Name значение name ?? GetDefaultNodeName(thunk)
116 Записывает в Thunk значение thunk
117 Записывает в Agent значение agent
118 Записывает в DefaultOutput значение new BgFileSetFromNodeOutputExpr(this, 0)
```

<a id="sym-9753"></a>

## BgNode

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgNode.cs, строка 125 · method

```
BgNode(BgNode node)
```

Границы Ctags · строки 125–138

```
128 Записывает в Name значение node.Name
129 Записывает в Thunk значение node.Thunk
130 Записывает в Agent значение node.Agent
131 Записывает в DefaultOutput значение new BgFileSetFromNodeOutputExpr(this, 0)
132 Записывает в Inputs значение node.Inputs
133 Записывает в OptionalInputs значение node.OptionalInputs
134 Записывает в Fences значение node.Fences
135 Записывает в RunEarly значение node.RunEarly
136 Записывает в Labels значение node.Labels
137 Записывает в Annotations значение node.Annotations
```

<a id="sym-9754"></a>

## Write

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgNode.cs, строка 141 · method

```
Write(BgBytecodeWriter writer)
```

AST · строки 141–156

```
143 Объявляет — BgObject<BgNodeExpressionDef> obj = BgObject<BgNodeExpressionDef>.Empty;
144 Записывает в obj значение obj.Set(x => x.Name, Name)
145 Записывает в obj значение obj.Set(x => x.Agent, Agent)
146 Записывает в obj значение obj.Set(x => x.Thunk, Thunk)
147 Записывает в obj значение obj.Set(x => x.OutputCount, (BgInt)OutputCount)
148 Записывает в obj значение obj.Set(x => x.InputExprs, Inputs)
149 Записывает в obj значение obj.Set(x => x.OptionalInputExprs, OptionalInputs)
150 Записывает в obj значение obj.Set(x => x.OrderExprs, Fences)
151 Записывает в obj значение obj.Set(x => x.OrderDependencies, Fences)
152 Записывает в obj значение obj.Set(x => x.RunEarly, RunEarly)
153 Записывает в obj значение obj.Set(x => x.Labels, Labels)
154 Записывает в obj значение obj.Set(x => x.Annotations, Annotations)
155 Вызывает writer.WriteExpr(obj)
```

<a id="sym-9755"></a>

## Clone

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgNode.cs, строка 209 · method

```
Clone()
```

AST · строки 209–209

```
209 Результат выражения — new(this)
```

<a id="sym-9756"></a>

## GetDefaultTagName

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgNode.cs, строка 217 · method

```
GetDefaultTagName(string name, int index)
```

AST · строки 217–220

```
219 Возвращает $"#{name}${index}"
```

<a id="sym-9757"></a>

## GetDefaultNodeName

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgNode.cs, строка 222 · method

```
GetDefaultNodeName(BgThunk thunk)
```

AST · строки 222–234

```
225 Объявляет — BgNodeNameAttribute? nameAttr = thunk.Method.GetCustomAttribute<BgNodeNameAttribute>();
226 Если nameAttr != null
228   Возвращает GetNodeNameFromTemplate(nameAttr.Template, thunk.Method.GetParameters(), thunk.Arguments)
231 Иначе
232   Возвращает GetNodeNameFromMethodName(thunk.Method.Name)
```

<a id="sym-9758"></a>

## GetNodeNameFromTemplate

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgNode.cs, строка 236 · method

```
GetNodeNameFromTemplate(string template, ParameterInfo[] parameters, IReadOnlyList<object?> arguments)
```

AST · строки 236–302

```
239 Объявляет — List<BgString> fragments = [];
241 Объявляет — int lastIdx = 0;
242 Цикл — for (int nextIdx = 0; nextIdx < template.Length; nextIdx++)
244   Если template[nextIdx] == '{'
246     Если nextIdx + 1 < template.Length && template[nextIdx + 1] == '{'
248       Вызывает fragments.Add(template.Substring(lastIdx, nextIdx - lastIdx))
249       Записывает в lastIdx значение ++nextIdx
252     Иначе
253       Вызывает fragments.Add(template.Substring(lastIdx, nextIdx - lastIdx))
254       Операция — nextIdx++
256       Объявляет — int endIdx = template.IndexOf('}', nextIdx);
257       Если endIdx == -1
259         Выбрасывает исключение — throw new BgNodeException($"Unterminated parameter expression for {nameof(BgNodeNameAttribute)} in {template}");
262       Объявляет — StringView paramName = new(template, nextIdx, endIdx - nextIdx);
264       Объявляет — int paramIdx = Array.FindIndex(parameters, x => x.Name != null && paramName.Equals(x.Name, StringComparison.Ordinal));
265       Если paramIdx == -1
267         Выбрасывает исключение — throw new BgNodeException($"Unable to find parameter named {paramName} in {template}");
270       Объявляет — object? arg = arguments[paramIdx];
271       Если typeof(BgExpr).IsAssignableFrom(parameters[paramIdx].ParameterType)
273         Вызывает fragments.Add(((BgExpr)arg!).ToBgString())
275       Иначе
275         Если arg != null
277           Вызывает fragments.Add(arg.ToString() ?? String.Empty)
280       Записывает в lastIdx значение nextIdx = endIdx + 1
283   Иначе
283     Если template[nextIdx] == '}'
285       Если nextIdx + 1 < template.Length && template[nextIdx + 1] == '{'
287         Вызывает fragments.Add(template.Substring(lastIdx, nextIdx - lastIdx))
288         Записывает в lastIdx значение ++nextIdx
292 Вызывает fragments.Add(template.Substring(lastIdx, template.Length - lastIdx))
294 Если fragments.Count == 1
296   Возвращает fragments[0]
299 Иначе
300   Возвращает BgString.Join(BgString.Empty, fragments)
```

<a id="sym-9759"></a>

## GetNodeNameFromMethodName

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgNode.cs, строка 307 · method

```
GetNodeNameFromMethodName(string methodName)
```

AST · строки 307–340

```
309 Объявляет — StringBuilder name = new();
310 Вызывает name.Append(methodName[0])
312 Объявляет — int length = methodName.Length;
313 Если length > 5 && methodName.EndsWith("Async", StringComparison.Ordinal)
315   Обновляет length операцией -= с 5
318 Объявляет — bool bIsAcronym = false;
319 Цикл — for (int idx = 1; idx < length; idx++)
321   Объявляет — bool bLastIsUpper = Char.IsUpper(methodName[idx - 1]);
322   Объявляет — bool bNextIsUpper = Char.IsUpper(methodName[idx]);
323   Если bLastIsUpper && bNextIsUpper
325     Записывает в bIsAcronym значение true
327   Иначе
327     Если bIsAcronym
329       Вызывает name.Insert(name.Length - 2, ' ')
330       Записывает в bIsAcronym значение false
332     Иначе
332       Если !bLastIsUpper && bNextIsUpper
334         Вызывает name.Append(' ')
336   Вызывает name.Append(methodName[idx])
339 Возвращает name.ToString()
```

<a id="sym-9760"></a>

## operator BgFileSet

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgNode.cs, строка 346 · method

```
operator BgFileSet(BgNode node)
```

Границы Ctags · строки 346–349

```
348 Возвращает new BgFileSetFromNodeExpr(node)
```

<a id="sym-9761"></a>

## operator BgList<BgFileSet>

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgNode.cs, строка 355 · method

```
operator BgList<BgFileSet>(BgNode node)
```

Границы Ctags · строки 355–358

```
357 Возвращает (BgFileSet)node
```

<a id="sym-9762"></a>

## ToBgString

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgNode.cs, строка 361 · method

```
ToBgString()
```

AST · строки 361–361

```
361 Результат выражения — Name ?? BgString.Empty
```

<a id="sym-9763"></a>

## BgNode

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgNode.cs, строка 378 · method

```
BgNode(BgThunk<T> thunk, BgAgent agent, BgString? name = null)
```

Границы Ctags · строки 378–382

```
381 Записывает в Output значение CreateOutput()
```

<a id="sym-9764"></a>

## BgNode

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgNode.cs, строка 387 · method

```
BgNode(BgNode<T> other)
```

Границы Ctags · строки 387–391

```
390 Записывает в Output значение CreateOutput()
```

<a id="sym-9765"></a>

## Clone

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgNode.cs, строка 397 · method

```
Clone()
```

AST · строки 397–397

```
397 Результат выражения — new BgNode<T>(this)
```

<a id="sym-9766"></a>

## CreateOutput

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgNode.cs, строка 399 · method

```
CreateOutput()
```

AST · строки 399–414

```
401 Объявляет — Type type = typeof(T);
402 Если IsValueTuple(type)
404   Объявляет — BgExpr[] outputs = CreateOutputExprs(type.GetGenericArguments());
405   Записывает в OutputCount значение outputs.Length
406   Возвращает (T)Activator.CreateInstance(type, outputs)!
409 Иначе
410   Объявляет — BgExpr[] outputs = CreateOutputExprs([type]);
411   Записывает в OutputCount значение outputs.Length
412   Возвращает (T)(object)outputs[0]
```

<a id="sym-9767"></a>

## CreateOutputExprs

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgNode.cs, строка 416 · method

```
CreateOutputExprs(Type[] types)
```

AST · строки 416–424

```
418 Объявляет — BgExpr[] outputs = new BgExpr[types.Length];
419 Цикл — for (int idx = 0; idx < types.Length; idx++)
421   Записывает в outputs[idx] значение CreateOutputExpr(types[idx], idx)
423 Возвращает outputs
```

<a id="sym-9768"></a>

## CreateOutputExpr

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgNode.cs, строка 426 · method

```
CreateOutputExpr(Type type, int index)
```

AST · строки 426–443

```
428 Если type == typeof(BgFileSet)
437   Возвращает new BgFileSetFromNodeOutputExpr(this, index + 1)
440 Иначе
441   Выбрасывает исключение — throw new NotImplementedException();
```

<a id="sym-9769"></a>

## IsValueTuple

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgNode.cs, строка 445 · method

```
IsValueTuple(Type returnType)
```

AST · строки 445–456

```
447 Если returnType.IsGenericType
449   Объявляет — Type genericType = returnType.GetGenericTypeDefinition();
450   Если genericType.FullName != null && genericType.FullName.StartsWith("System.ValueTuple`", StringComparison.Ordinal)
452     Возвращает true
455 Возвращает false
```

<a id="sym-9770"></a>

## AddNode

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgNode.cs, строка 470 · method

```
AddNode(this BgAgent agent, Expression<Func<BgContext, Task>> func)
```

AST · строки 470–474

```
472 Объявляет — BgThunk thunk = BgThunk.Create(func);
473 Возвращает new BgNode(thunk, agent)
```

<a id="sym-9771"></a>

## AddNode

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgNode.cs, строка 484 · method

```
AddNode(this BgAgent agent, BgString name, Expression<Func<BgContext, Task>> func)
```

AST · строки 484–488

```
486 Объявляет — BgThunk thunk = BgThunk.Create(func);
487 Возвращает new BgNode(thunk, agent, name)
```

<a id="sym-9772"></a>

## AddNode

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgNode.cs, строка 496 · method

```
AddNode(this BgAgent agent, Expression<Func<BgContext, Task<T>>> func)
```

AST · строки 496–500

```
498 Объявляет — BgThunk<T> thunk = BgThunk.Create(func);
499 Возвращает new BgNode<T>(thunk, agent)
```

<a id="sym-9773"></a>

## AddNode

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgNode.cs, строка 509 · method

```
AddNode(this BgAgent agent, BgString name, Expression<Func<BgContext, Task<T>>> func)
```

AST · строки 509–513

```
511 Объявляет — BgThunk<T> thunk = BgThunk.Create(func);
512 Возвращает new BgNode<T>(thunk, agent, name)
```

<a id="sym-9774"></a>

## BgObject

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgObject.cs, строка 26 · method

```
BgObject(BgExprFlags flags)
```

Границы Ctags · строки 26–29

```
28 Пустое тело функции.
```

<a id="sym-9775"></a>

## Set

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgObject.cs, строка 37 · method

```
Set(string name, BgExpr value)
```

AST · строки 37–37

```
37 Результат выражения — new BgObjectSetExpr<T>(this, name, value)
```

<a id="sym-9776"></a>

## ToBgString

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgObject.cs, строка 76 · method

```
ToBgString()
```

AST · строки 76–76

```
76 Результат выражения — "{Object}"
```

<a id="sym-9777"></a>

## BgObjectEmptyExpr

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgObject.cs, строка 95 · method

```
BgObjectEmptyExpr()
```

Границы Ctags · строки 95–98

```
97 Пустое тело функции.
```

<a id="sym-9778"></a>

## Write

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgObject.cs, строка 100 · method

```
Write(BgBytecodeWriter writer)
```

AST · строки 100–103

```
102 Вызывает writer.WriteOpcode(BgOpcode.ObjEmpty)
```

<a id="sym-9779"></a>

## BgObjectConstantExpr

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgObject.cs, строка 110 · method

```
BgObjectConstantExpr(ImmutableDictionary<string, object> fields)
```

Границы Ctags · строки 110–114

```
113 Записывает в Fields значение fields
```

<a id="sym-9780"></a>

## Write

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgObject.cs, строка 116 · method

```
Write(BgBytecodeWriter writer)
```

AST · строки 116–119

```
118 Выбрасывает исключение — throw new NotImplementedException();
```

<a id="sym-9781"></a>

## BgObjectSetExpr

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgObject.cs, строка 128 · method

```
BgObjectSetExpr(BgObject<T> obj, string name, BgExpr value)
```

Границы Ctags · строки 128–134

```
131 Записывает в Object значение obj
132 Записывает в Name значение name
133 Записывает в Value значение value
```

<a id="sym-9782"></a>

## Write

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgObject.cs, строка 136 · method

```
Write(BgBytecodeWriter writer)
```

AST · строки 136–142

```
138 Вызывает writer.WriteOpcode(BgOpcode.ObjSet)
139 Вызывает writer.WriteExpr(Object)
140 Вызывает writer.WriteName(Name)
141 Вызывает writer.WriteExpr(Value)
```

<a id="sym-9783"></a>

## BgObjectGetExpr

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgObject.cs, строка 151 · method

```
BgObjectGetExpr(BgObject<T> obj, string name, BgExpr defaultValue)
```

Границы Ctags · строки 151–157

```
154 Записывает в Object значение obj
155 Записывает в Name значение name
156 Записывает в DefaultValue значение defaultValue
```

<a id="sym-9784"></a>

## Write

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgObject.cs, строка 159 · method

```
Write(BgBytecodeWriter writer)
```

AST · строки 159–165

```
161 Вызывает writer.WriteOpcode(BgOpcode.ObjGet)
162 Вызывает writer.WriteExpr(Object)
163 Вызывает writer.WriteName(Name)
164 Вызывает writer.WriteExpr(DefaultValue)
```

<a id="sym-9785"></a>

## BgObjectWrappedExpr

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgObject.cs, строка 172 · method

```
BgObjectWrappedExpr(BgExpr expr)
```

Границы Ctags · строки 172–176

```
175 Записывает в Expr значение expr
```

<a id="sym-9786"></a>

## BgString

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgString.cs, строка 23 · method

```
BgString(BgExprFlags flags)
```

Границы Ctags · строки 23–26

```
25 Пустое тело функции.
```

<a id="sym-9787"></a>

## operator BgString

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgString.cs, строка 31 · method

```
operator BgString(string value)
```

Границы Ctags · строки 31–34

```
33 Возвращает new BgStringConstantExpr(value)
```

<a id="sym-9788"></a>

## Equals

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgString.cs, строка 37 · method

```
Equals(BgString lhs, BgString rhs, StringComparison comparison = StringComparison.CurrentCulture)
```

AST · строки 37–37

```
37 Результат выражения — Compare(lhs, rhs, comparison) == 0
```

<a id="sym-9789"></a>

## Compare

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgString.cs, строка 40 · method

```
Compare(BgString lhs, BgString rhs, StringComparison comparison = StringComparison.CurrentCulture)
```

AST · строки 40–40

```
40 Результат выражения — new BgStringCompareExpr(lhs, rhs, comparison)
```

<a id="sym-9790"></a>

## Join

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgString.cs, строка 43 · method

```
Join(BgString separator, BgList<BgString> values)
```

AST · строки 43–43

```
43 Результат выражения — new BgStringJoinExpr(separator, values)
```

<a id="sym-9791"></a>

## Format

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgString.cs, строка 49 · method

```
Format(string format, params BgExpr[] args)
```

AST · строки 49–49

```
49 Результат выражения — new BgStringFormatExpr(format, args)
```

<a id="sym-9792"></a>

## operator +

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgString.cs, строка 52 · method

```
operator +(BgString lhs, BgString rhs)
```

Комментарий исходника

```
<inheritdoc/>
```

<a id="sym-9793"></a>

## operator ==

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgString.cs, строка 55 · method

```
operator ==(BgString lhs, BgString rhs)
```

Комментарий исходника

```
<inheritdoc/>
```

<a id="sym-9794"></a>

## operator !=

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgString.cs, строка 58 · method

```
operator !=(BgString lhs, BgString rhs)
```

Комментарий исходника

```
<inheritdoc/>
```

<a id="sym-9795"></a>

## Replace

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgString.cs, строка 69 · method

```
Replace(BgString pattern, BgString replace)
```

AST · строки 69–69

```
69 Результат выражения — new BgStringReplaceExpr(this, pattern, replace)
```

<a id="sym-9796"></a>

## GetHashCode

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgString.cs, строка 75 · method

```
GetHashCode()
```

AST · строки 75–75

```
75 Результат выражения — throw new InvalidOperationException()
```

<a id="sym-9797"></a>

## ToBgString

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgString.cs, строка 78 · method

```
ToBgString()
```

AST · строки 78–78

```
78 Операция — => this
```

<a id="sym-9798"></a>

## BgStringCompareExpr

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgString.cs, строка 101 · method

```
BgStringCompareExpr(BgString lhs, BgString rhs, StringComparison comparison)
```

Границы Ctags · строки 101–107

```
104 Записывает в Lhs значение lhs
105 Записывает в Rhs значение rhs
106 Записывает в Comparison значение comparison
```

<a id="sym-9799"></a>

## Write

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgString.cs, строка 109 · method

```
Write(BgBytecodeWriter writer)
```

AST · строки 109–115

```
111 Вызывает writer.WriteOpcode(BgOpcode.StrCompare)
112 Вызывает writer.WriteExpr(Lhs)
113 Вызывает writer.WriteExpr(Rhs)
114 Вызывает writer.WriteUnsignedInteger((uint)Comparison)
```

<a id="sym-9800"></a>

## ToString

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgString.cs, строка 117 · method

```
ToString()
```

AST · строки 117–117

```
117 Результат выражения — $"Compare({Lhs}, {Rhs})"
```

<a id="sym-9801"></a>

## BgStringConcatExpr

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgString.cs, строка 125 · method

```
BgStringConcatExpr(BgString lhs, BgString rhs)
```

Границы Ctags · строки 125–130

```
128 Записывает в Lhs значение lhs
129 Записывает в Rhs значение rhs
```

<a id="sym-9802"></a>

## Write

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgString.cs, строка 132 · method

```
Write(BgBytecodeWriter writer)
```

AST · строки 132–137

```
134 Вызывает writer.WriteOpcode(BgOpcode.StrConcat)
135 Вызывает writer.WriteExpr(Lhs)
136 Вызывает writer.WriteExpr(Rhs)
```

<a id="sym-9803"></a>

## ToString

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgString.cs, строка 139 · method

```
ToString()
```

AST · строки 139–139

```
139 Результат выражения — $"Concat({Lhs}, {Rhs})"
```

<a id="sym-9804"></a>

## BgStringJoinExpr

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgString.cs, строка 147 · method

```
BgStringJoinExpr(BgString separator, BgList<BgString> values)
```

Границы Ctags · строки 147–152

```
150 Записывает в Separator значение separator
151 Записывает в Values значение values
```

<a id="sym-9805"></a>

## Write

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgString.cs, строка 154 · method

```
Write(BgBytecodeWriter writer)
```

AST · строки 154–159

```
156 Вызывает writer.WriteOpcode(BgOpcode.StrJoin)
157 Вызывает writer.WriteExpr(Separator)
158 Вызывает writer.WriteExpr(Values)
```

<a id="sym-9806"></a>

## ToString

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgString.cs, строка 161 · method

```
ToString()
```

AST · строки 161–161

```
161 Результат выражения — $"Join({Separator}, {Values})"
```

<a id="sym-9807"></a>

## BgStringSplitExpr

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgString.cs, строка 169 · method

```
BgStringSplitExpr(BgString source, BgString separator)
```

Границы Ctags · строки 169–174

```
172 Записывает в Source значение source
173 Записывает в Separator значение separator
```

<a id="sym-9808"></a>

## Write

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgString.cs, строка 176 · method

```
Write(BgBytecodeWriter writer)
```

AST · строки 176–181

```
178 Вызывает writer.WriteOpcode(BgOpcode.StrSplit)
179 Вызывает writer.WriteExpr(Source)
180 Вызывает writer.WriteExpr(Separator)
```

<a id="sym-9809"></a>

## ToString

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgString.cs, строка 183 · method

```
ToString()
```

AST · строки 183–183

```
183 Результат выражения — $"Split({Source}, {Separator})"
```

<a id="sym-9810"></a>

## BgStringMatchExpr

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgString.cs, строка 191 · method

```
BgStringMatchExpr(BgString input, BgString pattern)
```

Границы Ctags · строки 191–196

```
194 Записывает в Input значение input
195 Записывает в Pattern значение pattern
```

<a id="sym-9811"></a>

## Write

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgString.cs, строка 198 · method

```
Write(BgBytecodeWriter writer)
```

AST · строки 198–203

```
200 Вызывает writer.WriteOpcode(BgOpcode.StrMatch)
201 Вызывает writer.WriteExpr(Input)
202 Вызывает writer.WriteExpr(Pattern)
```

<a id="sym-9812"></a>

## BgStringReplaceExpr

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgString.cs, строка 212 · method

```
BgStringReplaceExpr(BgString input, BgString pattern, BgString replacement)
```

Границы Ctags · строки 212–218

```
215 Записывает в Input значение input
216 Записывает в Pattern значение pattern
217 Записывает в Replacement значение replacement
```

<a id="sym-9813"></a>

## Write

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgString.cs, строка 220 · method

```
Write(BgBytecodeWriter writer)
```

AST · строки 220–226

```
222 Вызывает writer.WriteOpcode(BgOpcode.StrReplace)
223 Вызывает writer.WriteExpr(Input)
224 Вызывает writer.WriteExpr(Pattern)
225 Вызывает writer.WriteExpr(Replacement)
```

<a id="sym-9814"></a>

## BgStringFormatExpr

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgString.cs, строка 234 · method

```
BgStringFormatExpr(BgString format, BgExpr[] arguments)
```

Границы Ctags · строки 234–239

```
237 Записывает в _format значение format
238 Записывает в _arguments значение arguments
```

<a id="sym-9815"></a>

## Write

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgString.cs, строка 241 · method

```
Write(BgBytecodeWriter writer)
```

AST · строки 241–250

```
243 Вызывает writer.WriteOpcode(BgOpcode.StrFormat)
244 Вызывает writer.WriteExpr(_format)
245 Вызывает writer.WriteUnsignedInteger((ulong)_arguments.Length)
246 Перебор — foreach (BgExpr argument in _arguments)
248   Вызывает writer.WriteExpr(argument)
```

<a id="sym-9816"></a>

## BgStringEmptyExpr

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgString.cs, строка 255 · method

```
BgStringEmptyExpr()
```

Границы Ctags · строки 255–258

```
257 Пустое тело функции.
```

<a id="sym-9817"></a>

## Write

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgString.cs, строка 260 · method

```
Write(BgBytecodeWriter writer)
```

AST · строки 260–263

```
262 Вызывает writer.WriteOpcode(BgOpcode.StrEmpty)
```

<a id="sym-9818"></a>

## BgStringConstantExpr

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgString.cs, строка 270 · method

```
BgStringConstantExpr(string value)
```

Границы Ctags · строки 270–274

```
273 Записывает в Value значение value
```

<a id="sym-9819"></a>

## Write

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgString.cs, строка 276 · method

```
Write(BgBytecodeWriter writer)
```

AST · строки 276–280

```
278 Вызывает writer.WriteOpcode(BgOpcode.StrLiteral)
279 Вызывает writer.WriteString(Value)
```

<a id="sym-9820"></a>

## BgStringWrappedExpr

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgString.cs, строка 287 · method

```
BgStringWrappedExpr(BgExpr expr)
```

Границы Ctags · строки 287–291

```
290 Записывает в Expr значение expr
```

<a id="sym-9821"></a>

## BgStringOption

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgString.cs, строка 367 · method

```
BgStringOption(string name, BgString? description = null, BgString? defaultValue = null, BgEnum<BgStringOptionStyle>? style = null, BgString? pattern = null, BgString? patternFailed = null, BgList<BgString>? values = null, BgList<BgString>? valueDescriptions = null, BgString? label = null)
```

Границы Ctags · строки 367–379

```
370 Записывает в Name значение name
371 Записывает в Label значение label
372 Записывает в Description значение description
373 Записывает в Style значение style
374 Записывает в DefaultValue значение defaultValue
375 Записывает в Pattern значение pattern
376 Записывает в PatternFailed значение patternFailed
377 Записывает в Values значение values
378 Записывает в ValueDescriptions значение valueDescriptions
```

<a id="sym-9822"></a>

## Write

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgString.cs, строка 382 · method

```
Write(BgBytecodeWriter writer)
```

AST · строки 382–386

```
384 Вызывает writer.WriteOpcode(BgOpcode.StrOption)
385 Вызывает writer.WriteExpr(CreateOptionsObject())
```

<a id="sym-9823"></a>

## CreateOptionsObject

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgString.cs, строка 388 · method

```
CreateOptionsObject()
```

AST · строки 388–425

```
390 Объявляет — BgObject<BgStringOptionDef> option = BgObject<BgStringOptionDef>.Empty;
391 Записывает в option значение option.Set(x => x.Name, Name)
392 Если Label is not null
394   Записывает в option значение option.Set(x => x.Label, Label)
396 Если Description is not null
398   Записывает в option значение option.Set(x => x.Description, Description)
400 Если DefaultValue is not null
402   Записывает в option значение option.Set(x => x.DefaultValue, DefaultValue)
404 Если Style is not null
406   Записывает в option значение option.Set(x => x.Style, Style)
408 Если Pattern is not null
410   Записывает в option значение option.Set(x => x.Pattern, Pattern)
412 Если PatternFailed is not null
414   Записывает в option значение option.Set(x => x.PatternFailed, PatternFailed)
416 Если Values is not null
418   Записывает в option значение option.Set(x => x.Values, Values)
420 Если ValueDescriptions is not null
422   Записывает в option значение option.Set(x => x.ValueDescriptions, ValueDescriptions)
424 Возвращает option
```

<a id="sym-9824"></a>

## Create

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgThunk.cs, строка 31 · method

```
Create(Expression<Func<Task>> expr)
```

AST · строки 31–35

```
33 Объявляет — MethodCallExpression call = (MethodCallExpression)expr.Body;
34 Возвращает new BgThunk(call)
```

<a id="sym-9825"></a>

## Create

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgThunk.cs, строка 43 · method

```
Create(Expression<Func<Task<TRet>>> expr)
```

AST · строки 43–47

```
45 Объявляет — MethodCallExpression call = (MethodCallExpression)expr.Body;
46 Возвращает new BgThunk<TRet>(call)
```

<a id="sym-9826"></a>

## Create

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgThunk.cs, строка 55 · method

```
Create(Expression<Func<TArg, Task>> expr)
```

AST · строки 55–59

```
57 Объявляет — MethodCallExpression call = (MethodCallExpression)expr.Body;
58 Возвращает new BgThunk(call)
```

<a id="sym-9827"></a>

## Create

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgThunk.cs, строка 68 · method

```
Create(Expression<Func<TArg, Task<TRet>>> expr)
```

AST · строки 68–72

```
70 Объявляет — MethodCallExpression call = (MethodCallExpression)expr.Body;
71 Возвращает new BgThunk<TRet>(call)
```

<a id="sym-9828"></a>

## BgThunk

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgThunk.cs, строка 78 · method

```
BgThunk(MethodCallExpression call)
```

Границы Ctags · строки 78–83

```
81 Записывает в Method значение call.Method
82 Записывает в Arguments значение GetArguments(call)
```

<a id="sym-9829"></a>

## GetArguments

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgThunk.cs, строка 85 · method

```
GetArguments(MethodCallExpression call)
```

AST · строки 85–105

```
87 Объявляет — object?[] args = new object?[call.Arguments.Count];
88 Цикл — for (int idx = 0; idx < call.Arguments.Count; idx++)
90   Объявляет — Expression argumentExpr = call.Arguments[idx];
91   Если argumentExpr is ParameterExpression parameterExpr
93     Если parameterExpr.Type != typeof(BgContext)
95       Выбрасывает исключение — throw new BgNodeException($"Unable to determine type of parameter '{parameterExpr.Name}'");
99   Иначе
100     Объявляет — Delegate compiled = Expression.Lambda(argumentExpr).Compile();
101     Записывает в args[idx] значение compiled.DynamicInvoke()
104 Возвращает args
```

<a id="sym-9830"></a>

## Write

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgThunk.cs, строка 108 · method

```
Write(BgBytecodeWriter writer)
```

AST · строки 108–127

```
110 Вызывает writer.WriteOpcode(BgOpcode.Thunk)
111 Вызывает writer.WriteThunk(new BgThunkDef(Method, Arguments))
113 Объявляет — ParameterInfo[] parameters = Method.GetParameters();
114 Вызывает writer.WriteUnsignedInteger(parameters.Length)
116 Цикл — for (int idx = 0; idx < parameters.Length; idx++)
118   Если typeof(BgExpr).IsAssignableFrom(parameters[idx].ParameterType)
120     Вызывает writer.WriteExpr((BgExpr)Arguments[idx]!)
123   Иначе
124     Вызывает writer.WriteOpcode(BgOpcode.Null)
```

<a id="sym-9831"></a>

## ToBgString

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgThunk.cs, строка 130 · method

```
ToBgString()
```

AST · строки 130–130

```
130 Результат выражения — "{Method}"
```

<a id="sym-9832"></a>

## BgThunk

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgThunk.cs, строка 143 · method

```
BgThunk(MethodCallExpression expr)
```

Границы Ctags · строки 143–146

```
145 Пустое тело функции.
```

<a id="sym-9833"></a>

## Constant

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgType.cs, строка 19 · method

```
Constant(object value)
```

Явное объявление · строки 19–19

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-9834"></a>

## Constant

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgType.cs, строка 31 · method

```
Constant(object value)
```

Явное объявление · строки 31–31

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-9835"></a>

## Wrap

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgType.cs, строка 38 · method

```
Wrap(BgExpr expr)
```

Явное объявление · строки 38–38

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-9836"></a>

## BgTypeAttribute

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgType.cs, строка 56 · method

```
BgTypeAttribute(Type type)
```

Границы Ctags · строки 56–59

```
58 Записывает в Type значение type
```

<a id="sym-9837"></a>

## CreateInstance

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgType.cs, строка 79 · method

```
CreateInstance(Type type)
```

AST · строки 79–90

```
81 Объявляет — BgTypeAttribute converterAttr = type.GetCustomAttribute<BgTypeAttribute>(true) ?? throw new InvalidOperationException($"Missing [BgType] attribute on {type.Name}");
83 Объявляет — Type converterType = converterAttr.Type;
84 Если converterType.IsGenericType
86   Записывает в converterType значение converterType.MakeGenericType(type.GetGenericArguments())
89 Возвращает Activator.CreateInstance(converterType)!
```

<a id="sym-9838"></a>

## Get

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgType.cs, строка 97 · method

```
Get(Type type)
```

AST · строки 97–100

```
99 Возвращает s_typeCache.GetOrAdd(type, CreateTypeInstance)
```

<a id="sym-9839"></a>

## CreateTypeInstance

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgType.cs, строка 102 · method

```
CreateTypeInstance(Type type)
```

AST · строки 102–106

```
104 Объявляет — Type concreteType = typeof(BgTypeCache<>).MakeGenericType(type);
105 Возвращает (IBgType)concreteType.GetProperty(nameof(BgTypeCache<BgInt>.Instance))!.GetValue(null)!
```

<a id="sym-9840"></a>

## Constant

Source/Programs/Shared/EpicGames.BuildGraph/Expressions/BgType.cs, строка 145 · method

```
Constant(Type type, object value)
```

AST · строки 145–148

```
147 Возвращает Get(type).Constant(value)
```

<a id="sym-9841"></a>

## AppContainerTests

Source/Programs/Shared/EpicGames.Core.Tests/AppContainerTests.cs, строка 33 · method

```
AppContainerTests()
```

Границы Ctags · строки 33–40

```
35 Объявляет — string uniqueTempDir = Path.Join(Path.GetTempPath(), Path.GetRandomFileName());
36 Объявляет — string uniqueTempFile = Path.Join(uniqueTempDir, Path.GetRandomFileName());
37 Записывает в _tempDir значение Directory.CreateDirectory(uniqueTempDir)
38 Записывает в _tempFile значение new FileInfo(uniqueTempFile)
39 Вызывает File.WriteAllText(uniqueTempFile, FileContent)
```

<a id="sym-9842"></a>

## ClassInit

Source/Programs/Shared/EpicGames.Core.Tests/AppContainerTests.cs, строка 43 · method

```
ClassInit(TestContext _)
```

AST · строки 43–49

```
45 Если !RuntimeInformation.IsOSPlatform(OSPlatform.Windows)
47   Вызывает Assert.Inconclusive("AppContainer tests only run on Windows")
```

<a id="sym-9843"></a>

## Cleanup

Source/Programs/Shared/EpicGames.Core.Tests/AppContainerTests.cs, строка 52 · method

```
Cleanup()
```

AST · строки 52–60

```
54 Перебор — foreach (string containerName in s_allocatedNames)
56   Вызывает AppContainer.Delete(containerName)
59 Вызывает _tempDir.Delete(true)
```

<a id="sym-9844"></a>

## CreateOrUseExisting

Source/Programs/Shared/EpicGames.Core.Tests/AppContainerTests.cs, строка 63 · method

```
CreateOrUseExisting()
```

AST · строки 63–75

```
65 Объявляет — string containerName = GetName(20);
66 Вызывает AppContainer.Delete(containerName)
67 Объявляет — using AppContainer ac = AppContainer.Create(containerName, DisplayName, Description);
68 Объявляет — using AppContainer sameAc = AppContainer.Create(containerName, DisplayName, Description);
70 Вызывает Assert.ThrowsExactly<AppContainerException>(() => { using AppContainer errored = AppContainer.Create(containerName, DisplayName, Description, true); })
74 Вызывает Assert.AreEqual(ac.ContainerName, sameAc.ContainerName)
```

<a id="sym-9845"></a>

## FileSystem_CanRead_AllowedDir_Async

Source/Programs/Shared/EpicGames.Core.Tests/AppContainerTests.cs, строка 78 · method

```
FileSystem_CanRead_AllowedDir_Async()
```

AST · строки 78–85

```
80 Объявляет — using AppContainer appContainer = Create();
81 Вызывает Assert.IsTrue(await IsFileReadableAsync(null, _tempFile.FullName))
82 Вызывает Assert.IsFalse(await IsFileReadableAsync(appContainer, _tempFile.FullName))
83 Вызывает appContainer.AddDirectoryAccess(_tempDir, FileSystemRights.FullControl)
84 Вызывает Assert.IsTrue(await IsFileReadableAsync(appContainer, _tempFile.FullName))
```

<a id="sym-9846"></a>

## FileSystem_CannotRead_DefaultTempDir_Async

Source/Programs/Shared/EpicGames.Core.Tests/AppContainerTests.cs, строка 88 · method

```
FileSystem_CannotRead_DefaultTempDir_Async()
```

AST · строки 88–93

```
90 Объявляет — using AppContainer appContainer = Create();
91 Вызывает Assert.IsTrue(await IsFileReadableAsync(null))
92 Вызывает Assert.IsFalse(await IsFileReadableAsync(appContainer))
```

<a id="sym-9847"></a>

## FileSystem_CanRead_WindowsDir_Async

Source/Programs/Shared/EpicGames.Core.Tests/AppContainerTests.cs, строка 96 · method

```
FileSystem_CanRead_WindowsDir_Async()
```

AST · строки 96–102

```
99 Объявляет — using AppContainer appContainer = Create();
100 Вызывает Assert.IsTrue(await IsFileReadableAsync(null, RegeditExePath, "run in DOS mode"))
101 Вызывает Assert.IsTrue(await IsFileReadableAsync(appContainer, RegeditExePath, "run in DOS mode"))
```

<a id="sym-9848"></a>

## GetName

Source/Programs/Shared/EpicGames.Core.Tests/AppContainerTests.cs, строка 134 · method

```
GetName(int? id = null)
```

AST · строки 134–140

```
136 Обновляет id операцией ??= с Interlocked.Increment(ref s_idCounter)
137 Объявляет — string containerName = "EpicGames-UE-Test-" + id;
138 Вызывает s_allocatedNames.Add(containerName)
139 Возвращает containerName
```

<a id="sym-9849"></a>

## Create

Source/Programs/Shared/EpicGames.Core.Tests/AppContainerTests.cs, строка 142 · method

```
Create()
```

AST · строки 142–147

```
144 Объявляет — string containerName = GetName();
145 Вызывает AppContainer.Delete(containerName)
146 Возвращает AppContainer.Create(containerName, DisplayName, Description)
```

<a id="sym-9850"></a>

## RunProcessAsync

Source/Programs/Shared/EpicGames.Core.Tests/AppContainerTests.cs, строка 149 · method

```
RunProcessAsync(string fileName, string commandLine, AppContainer? appContainer)
```

AST · строки 149–156

```
151 Объявляет — using ManagedProcess process = new(null, fileName, commandLine, null, null, null, ProcessPriorityClass.Normal, appContainer);
152 Объявляет — using MemoryStream ms = new(500);
153 Операция — await process.CopyToAsync((buffer, offset, length) => { ms.Write(buffer, offset, length); }, 4096, CancellationToken.None)
154 Операция — await process.WaitForExitAsync(CancellationToken.None)
155 Возвращает (process.ExitCode, Encoding.UTF8.GetString(ms.ToArray()))
```

<a id="sym-9851"></a>

## Dispose

Source/Programs/Shared/EpicGames.Core.Tests/AsyncThreadPoolWorkQueueTests.cs, строка 16 · method

```
Dispose()
```

AST · строки 16–19

```
18 Вызывает _queue.Dispose()
```

<a id="sym-9852"></a>

## ExecuteEnqueuedTasksAsync

Source/Programs/Shared/EpicGames.Core.Tests/AsyncThreadPoolWorkQueueTests.cs, строка 22 · method

```
ExecuteEnqueuedTasksAsync()
```

AST · строки 22–37

```
24 Объявляет — int c = 0;
25 Операция — await _queue.EnqueueAsync((_) => { Interlocked.Increment(ref c); return Task.CompletedTask; })
30 Операция — await _queue.EnqueueAsync((_) => { Interlocked.Increment(ref c); return Task.CompletedTask; })
35 Операция — await _queue.ExecuteAsync()
36 Вызывает Assert.AreEqual(2, c)
```

<a id="sym-9853"></a>

## ExecuteManyEnqueuedTasksAsync

Source/Programs/Shared/EpicGames.Core.Tests/AsyncThreadPoolWorkQueueTests.cs, строка 40 · method

```
ExecuteManyEnqueuedTasksAsync()
```

AST · строки 40–56

```
42 Объявляет — int c = 0;
43 Объявляет — int numTasks = 100000;
45 Цикл — for (int i = 0; i < numTasks; i++)
47   Операция — await _queue.EnqueueAsync((_) => { Interlocked.Increment(ref c); return Task.CompletedTask; })
54 Операция — await _queue.ExecuteAsync()
55 Вызывает Assert.AreEqual(numTasks, c)
```

<a id="sym-9854"></a>

## ExecuteNestedEnqueuedTasksAsync

Source/Programs/Shared/EpicGames.Core.Tests/AsyncThreadPoolWorkQueueTests.cs, строка 59 · method

```
ExecuteNestedEnqueuedTasksAsync()
```

AST · строки 59–85

```
61 Объявляет — bool task1 = false;
62 Объявляет — bool task2 = false;
63 Объявляет — bool task3 = false;
65 Операция — await _queue.EnqueueAsync(async (ct1) => { await Task.Delay(10, ct1); await _queue.EnqueueAsync(async (ct2) => { await Task.Delay(10, ct2); await _queue.EnqueueAsync(async (ct3) => { await Task.Delay(10, ct3); task3 = true; }); task2 = true; }); task1 = true; })
81 Операция — await _queue.ExecuteAsync()
82 Вызывает Assert.IsTrue(task1)
83 Вызывает Assert.IsTrue(task2)
84 Вызывает Assert.IsTrue(task3)
```

<a id="sym-9855"></a>

## VerifyMaxConcurrencyAsync

Source/Programs/Shared/EpicGames.Core.Tests/AsyncThreadPoolWorkQueueTests.cs, строка 89 · method

```
VerifyMaxConcurrencyAsync()
```

AST · строки 89–111

```
91 Объявляет — const int NumTasks = 10000;
92 Объявляет — const int NumWorkers = 3;
93 Объявляет — int c = 0;
94 Объявляет — using AsyncThreadPoolWorkQueue queue = new(NumWorkers);
96 Объявляет — HashSet<int> uniqueTaskIds = new(NumTasks);
97 Цикл — for (int i = 0; i < NumTasks; i++)
99   Операция — await queue.EnqueueAsync((_) => { uniqueTaskIds.Add(Task.CurrentId!.Value); Interlocked.Increment(ref c); return Task.CompletedTask; })
107 Операция — await queue.ExecuteAsync()
109 Вызывает Assert.AreEqual(NumTasks, c)
110 Вызывает Assert.AreEqual(NumWorkers, uniqueTaskIds.Count)
```

<a id="sym-9856"></a>

## AddSub

Source/Programs/Shared/EpicGames.Core.Tests/BuzHashTests.cs, строка 14 · method

```
AddSub()
```

AST · строки 14–30

```
16 Объявляет — byte[] bytes = RandomNumberGenerator.GetBytes(4096);
18 Объявляет — const int WindowLength = 32;
20 Объявляет — uint rollingHash = BuzHash.Add(0, bytes.AsSpan(0, WindowLength - 1));
21 Цикл — for (int idx = WindowLength; idx < bytes.Length; idx++)
23   Записывает в rollingHash значение BuzHash.Add(rollingHash, bytes[idx - 1])
25   Объявляет — uint newRollingHash = BuzHash.Add(0, bytes.AsSpan(idx - WindowLength, WindowLength));
26   Вызывает Assert.AreEqual(rollingHash, newRollingHash)
28   Записывает в rollingHash значение BuzHash.Sub(rollingHash, bytes[idx - WindowLength], WindowLength)
```

<a id="sym-9857"></a>

## AddSubStepped

Source/Programs/Shared/EpicGames.Core.Tests/BuzHashTests.cs, строка 33 · method

```
AddSubStepped()
```

AST · строки 33–50

```
35 Объявляет — byte[] bytes = RandomNumberGenerator.GetBytes(4096);
37 Объявляет — const int WindowLength = 32;
38 Объявляет — const int WindowStep = 8;
40 Объявляет — uint rollingHash = BuzHash.Add(0, bytes.AsSpan(0, WindowLength - WindowStep));
41 Цикл — for (int idx = WindowLength; idx < bytes.Length; idx += WindowStep)
43   Записывает в rollingHash значение BuzHash.Add(rollingHash, bytes.AsSpan(idx - WindowStep, WindowStep))
45   Объявляет — uint newRollingHash = BuzHash.Add(0, bytes.AsSpan(idx - WindowLength, WindowLength));
46   Вызывает Assert.AreEqual(rollingHash, newRollingHash)
48   Записывает в rollingHash значение BuzHash.Sub(rollingHash, bytes.AsSpan(idx - WindowLength, WindowStep), WindowLength)
```

<a id="sym-9858"></a>

## Candidates

Source/Programs/Shared/EpicGames.Core.Tests/BuzHashTests.cs, строка 53 · method

```
Candidates()
```

AST · строки 53–87

```
55 Объявляет — Random random = new(0);
57 Объявляет — byte[] bytes = new byte[16 * 1024 * 1024];
58 Вызывает random.NextBytes(bytes)
60 Объявляет — const int MinSize = 16 * 1024;
61 Объявляет — const int TargetSize = 32 * 1024;
62 Объявляет — const int MaxSize = 128 * 1024;
64 Объявляет — List<(int Offset, uint Hash)> expected = BuzHash.FindSplitPoints(bytes, MinSize, MaxSize, TargetSize);
65 Объявляет — List<(int Offset, uint Hash)> candidates = BuzHash.FindCandidateSplitPoints(bytes, MinSize, BuzHash.GetThreshold(TargetSize - MinSize));
67 Объявляет — int idx = 0;
69 Объявляет — int lastOffset = 0;
70 Перебор — foreach ((int offset, _) in candidates)
72   Цикл с условием — while (offset >= lastOffset + MaxSize)
74     Вызывает Assert.AreEqual(lastOffset + MaxSize, expected[idx].Offset)
75     Операция — idx++
76     Обновляет lastOffset операцией += с MaxSize
78   Если offset >= lastOffset + MinSize
80     Вызывает Assert.AreEqual(offset, expected[idx].Offset)
81     Операция — idx++
82     Записывает в lastOffset значение offset
86 Вызывает Assert.AreEqual(idx, expected.Count)
```

<a id="sym-9859"></a>

## AddVertex

Source/Programs/Shared/EpicGames.Core.Tests/CondensedGraphBuilderTests.cs, строка 36 · method

```
AddVertex(int v, params int[] edges)
```

AST · строки 36–43

```
38 Цикл с условием — while (_adjacency.Count <= v)
40   Вызывает _adjacency.Add([])
42 Записывает в _adjacency[v] значение edges
```

<a id="sym-9860"></a>

## AddExpectedComponent

Source/Programs/Shared/EpicGames.Core.Tests/CondensedGraphBuilderTests.cs, строка 45 · method

```
AddExpectedComponent(params int[] vertices)
```

AST · строки 45–48

```
47 Вызывает _expectedComponents.Add(vertices)
```

<a id="sym-9861"></a>

## Clear

Source/Programs/Shared/EpicGames.Core.Tests/CondensedGraphBuilderTests.cs, строка 50 · method

```
Clear()
```

AST · строки 50–54

```
52 Вызывает _adjacency.Clear()
53 Вызывает _expectedComponents.Clear()
```

<a id="sym-9862"></a>

## ConfirmResults

Source/Programs/Shared/EpicGames.Core.Tests/CondensedGraphBuilderTests.cs, строка 60 · method

```
ConfirmResults(string testCaseName)
```

AST · строки 60–248

```
63 Объявляет — List<Tuple<int, int>> edges = [];
64 Цикл — for (int v = 0; v < _adjacency.Count; ++v)
66   Перебор — foreach (int u in _adjacency[v])
68     Вызывает edges.Add(Tuple.Create(v, u))
72 Объявляет — CondensedGraphBuilder<int> builder = new(edges);
73 Объявляет — bool result = builder.Build();
76 Объявляет — bool expectedResult = _expectedComponents.Count > 0;
77 Вызывает Assert.AreEqual(expectedResult, result, $"[{testCaseName}] Build() returned {result} but expected {expectedResult}.")
80 Объявляет — List<int[]> sCCs = builder.GetSCCs();
81 Объявляет — IReadOnlyDictionary<int, int> nodeToSCC = builder.GetNodeToSCCIndex();
82 Объявляет — List<int[]> condensedEdges = builder.GetCondensedEdges();
84 Объявляет — int numVertices = _adjacency.Count;
85 Объявляет — int numOutVertices = sCCs.Count;
89 Объявляет — int[] actualInVertexToOutVertex = new int[numVertices];
90 Объявляет — bool[] assigned = new bool[numVertices];
92 Объявляет — int componentIndex = 0;
93 Перебор — foreach (int[] componentVertices in sCCs)
95   Перебор — foreach (int inVertex in componentVertices)
97     Вызывает Assert.IsFalse(assigned[inVertex], $"[{testCaseName}] OutVertexToInVertices has vertex {inVertex} in multiple SCCs " + $"(seen again in SCC {componentIndex}, previously in SCC {actualInVertexToOutVertex[inVertex]}).")
101     Записывает в assigned[inVertex] значение true
102     Записывает в actualInVertexToOutVertex[inVertex] значение componentIndex
104   Операция — ++componentIndex
107 Цикл — for (int inVertex = 0; inVertex < numVertices; ++inVertex)
109   Вызывает Assert.IsTrue(assigned[inVertex], $"[{testCaseName}] OutVertexToInVertices is missing vertex {inVertex}.")
112   Вызывает Assert.AreEqual(actualInVertexToOutVertex[inVertex], nodeToSCC[inVertex], $"[{testCaseName}] GetNodeToSCCIndex()[{inVertex}] = {nodeToSCC[inVertex]} " + $"but GetSCCs() places it in SCC {actualInVertexToOutVertex[inVertex]}.")
119 Объявляет — int[] expectedInVertexToOutVertex = new int[numVertices];
120 Объявляет — List<List<int>> allExpectedComponents = [];
122 Вызывает Array.Clear(assigned, 0, numVertices)
123 Объявляет — int expComponentIndex = 0;
124 Перебор — foreach (int[] comp in _expectedComponents)
126   Объявляет — List<int> compList = [.. comp];
127   Вызывает allExpectedComponents.Add(compList)
128   Перебор — foreach (int v in comp)
130     Записывает в assigned[v] значение true
131     Записывает в expectedInVertexToOutVertex[v] значение expComponentIndex
133   Операция — ++expComponentIndex
135 Цикл — for (int inVertex = 0; inVertex < numVertices; ++inVertex)
137   Если !assigned[inVertex]
139     Записывает в expectedInVertexToOutVertex[inVertex] значение expComponentIndex++
140     Вызывает allExpectedComponents.Add([inVertex])
145 Вызывает Array.Clear(assigned, 0, numVertices)
146 Цикл — for (int inVertex = 0; inVertex < numVertices; ++inVertex)
148   Если assigned[inVertex]
150     Переходит к следующей итерации — continue;
153   Объявляет — int actualSCCIndex = actualInVertexToOutVertex[inVertex];
154   Объявляет — int expectedSCCIndex = expectedInVertexToOutVertex[inVertex];
156   Объявляет — int[] actualMembers = [.. sCCs[actualSCCIndex].OrderBy(x => x)];
157   Объявляет — int[] expectedMembers = [.. allExpectedComponents[expectedSCCIndex].OrderBy(x => x)];
159   Вызывает CollectionAssert.AreEqual(expectedMembers, actualMembers, $"[{testCaseName}] Vertex {inVertex} is in SCC {{{String.Join(",", actualMembers)}}} " + $"but expected SCC {{{String.Join(",", expectedMembers)}}}.")
163   Перебор — foreach (int m in actualMembers)
165     Записывает в assigned[m] значение true
169 Если result
172   Цикл — for (int inSourceVertex = 0; inSourceVertex < numVertices; ++inSourceVertex)
174     Объявляет — int outSourceVertex = actualInVertexToOutVertex[inSourceVertex];
175     Перебор — foreach (int inEdgeVertex in _adjacency[inSourceVertex])
177       Объявляет — int expectedOutEdgeVertex = actualInVertexToOutVertex[inEdgeVertex];
178       Если expectedOutEdgeVertex == outSourceVertex
180         Переходит к следующей итерации — continue;
182       Вызывает Assert.IsTrue(condensedEdges[outSourceVertex].Contains(expectedOutEdgeVertex), $"[{testCaseName}] Missing Condensed edge: expected SCC {outSourceVertex} -> " + $"SCC {expectedOutEdgeVertex} (from input edge {inSourceVertex} -> {inEdgeVertex}).")
190   Цикл — for (int outVertex = 0; outVertex < numOutVertices; ++outVertex)
192     Объявляет — HashSet<int> expectedOutEdges = [];
193     Перебор — foreach (int inVertex in sCCs[outVertex])
195       Перебор — foreach (int sourceEdgeVertex in _adjacency[inVertex])
197         Объявляет — int outEdgeVertex = actualInVertexToOutVertex[sourceEdgeVertex];
198         Если outEdgeVertex != outVertex
200           Вызывает expectedOutEdges.Add(outEdgeVertex)
205     Объявляет — int[] sortedActual = [.. condensedEdges[outVertex].OrderBy(x => x)];
206     Объявляет — int[] sortedExpected = [.. expectedOutEdges.OrderBy(x => x)];
208     Вызывает CollectionAssert.AreEqual(sortedExpected, sortedActual, $"[{testCaseName}] SCC {outVertex}: expected edges " + $"{{{String.Join(",", sortedExpected)}}} but got " + $"{{{String.Join(",", sortedActual)}}}.")
216   Цикл — for (int root = 0; root < numOutVertices; ++root)
218     Объявляет — HashSet<int> seen = [root];
219     Объявляет — Stack<int> toVisit = new();
220     Вызывает toVisit.Push(root)
222     Цикл с условием — while (toVisit.Count > 0)
224       Объявляет — int cur = toVisit.Pop();
225       Перебор — foreach (int neighbor in condensedEdges[cur])
227         Если seen.Add(neighbor)
229           Вызывает toVisit.Push(neighbor)
234     Перебор — foreach (int reachableVertex in seen)
236       Вызывает Assert.IsTrue(reachableVertex >= root, $"[{testCaseName}] SCC {reachableVertex} is reachable from SCC {root} " + $"but has a lower index (output is not root-to-leaf sorted).")
243 Иначе
245   Вызывает Assert.AreEqual(0, condensedEdges.Count, $"[{testCaseName}] Expected GetCondensedEdges() to be empty when Build() returns false.")
```

<a id="sym-9863"></a>

## EachNodeDependsOnThePreviousOne

Source/Programs/Shared/EpicGames.Core.Tests/CondensedGraphBuilderTests.cs, строка 255 · method

```
EachNodeDependsOnThePreviousOne()
```

AST · строки 255–262

```
257 Вызывает Clear()
258 Вызывает AddVertex(0)
259 Вызывает AddVertex(1, 0)
260 Вызывает AddVertex(2, 1)
261 Вызывает ConfirmResults("Each node depends on the previous one")
```

<a id="sym-9864"></a>

## EachNodeDependsOnTheNextOne

Source/Programs/Shared/EpicGames.Core.Tests/CondensedGraphBuilderTests.cs, строка 265 · method

```
EachNodeDependsOnTheNextOne()
```

AST · строки 265–272

```
267 Вызывает Clear()
268 Вызывает AddVertex(0, 1)
269 Вызывает AddVertex(1, 2)
270 Вызывает AddVertex(2)
271 Вызывает ConfirmResults("Each node depends on the next one")
```

<a id="sym-9865"></a>

## SelfReferences

Source/Programs/Shared/EpicGames.Core.Tests/CondensedGraphBuilderTests.cs, строка 275 · method

```
SelfReferences()
```

AST · строки 275–282

```
277 Вызывает Clear()
278 Вызывает AddVertex(0, 0)
279 Вызывает AddVertex(1, 0, 1)
280 Вызывает AddVertex(2, 1, 2)
281 Вызывает ConfirmResults("SelfReferences")
```

<a id="sym-9866"></a>

## SketchedOutExample1

Source/Programs/Shared/EpicGames.Core.Tests/CondensedGraphBuilderTests.cs, строка 285 · method

```
SketchedOutExample1()
```

AST · строки 285–310

```
298 Вызывает Clear()
299 Вызывает AddVertex(6, 5, 7)
300 Вызывает AddVertex(5, 0, 1)
301 Вызывает AddVertex(7, 8)
302 Вызывает AddVertex(0, 3)
303 Вызывает AddVertex(1, 3, 4)
304 Вызывает AddVertex(8, 9)
305 Вызывает AddVertex(3, 2)
306 Вызывает AddVertex(4, 9)
307 Вызывает AddVertex(9, 2)
308 Вызывает AddVertex(2)
309 Вызывает ConfirmResults("SketchedOutExample1")
```

<a id="sym-9867"></a>

## SimpleCycle

Source/Programs/Shared/EpicGames.Core.Tests/CondensedGraphBuilderTests.cs, строка 313 · method

```
SimpleCycle()
```

AST · строки 313–320

```
315 Вызывает Clear()
316 Вызывает AddVertex(0, 0, 1)
317 Вызывает AddVertex(1, 0, 1)
318 Вызывает AddExpectedComponent(0, 1)
319 Вызывает ConfirmResults("Simple cycle")
```

<a id="sym-9868"></a>

## ShortCycleInALongCycle

Source/Programs/Shared/EpicGames.Core.Tests/CondensedGraphBuilderTests.cs, строка 323 · method

```
ShortCycleInALongCycle()
```

AST · строки 323–331

```
325 Вызывает Clear()
326 Вызывает AddVertex(0, 1)
327 Вызывает AddVertex(1, 0, 1, 2)
328 Вызывает AddVertex(2, 2, 0)
329 Вызывает AddExpectedComponent(0, 1, 2)
330 Вызывает ConfirmResults("Short cycle in a long cycle")
```

<a id="sym-9869"></a>

## CycleInRootDependingOnChain

Source/Programs/Shared/EpicGames.Core.Tests/CondensedGraphBuilderTests.cs, строка 334 · method

```
CycleInRootDependingOnChain()
```

AST · строки 334–343

```
336 Вызывает Clear()
337 Вызывает AddVertex(0, 1)
338 Вызывает AddVertex(1, 0, 2)
339 Вызывает AddVertex(2, 3)
340 Вызывает AddVertex(3)
341 Вызывает AddExpectedComponent(0, 1)
342 Вызывает ConfirmResults("Cycle in the root and with the root cycle depending on a chain of non-cycle verts")
```

<a id="sym-9870"></a>

## CycleInRootDependingOnChainReverse

Source/Programs/Shared/EpicGames.Core.Tests/CondensedGraphBuilderTests.cs, строка 346 · method

```
CycleInRootDependingOnChainReverse()
```

AST · строки 346–355

```
348 Вызывает Clear()
349 Вызывает AddVertex(0)
350 Вызывает AddVertex(1, 0)
351 Вызывает AddVertex(2, 1, 3)
352 Вызывает AddVertex(3, 2)
353 Вызывает AddExpectedComponent(2, 3)
354 Вызывает ConfirmResults("Cycle in the root and with the root cycle depending on a chain of non-cycle verts, submitted in reverse")
```

<a id="sym-9871"></a>

## CycleAtLeafWithChainFromRoot

Source/Programs/Shared/EpicGames.Core.Tests/CondensedGraphBuilderTests.cs, строка 358 · method

```
CycleAtLeafWithChainFromRoot()
```

AST · строки 358–367

```
360 Вызывает Clear()
361 Вызывает AddVertex(0, 1)
362 Вызывает AddVertex(1, 2)
363 Вызывает AddVertex(2, 3)
364 Вызывает AddVertex(3, 2)
365 Вызывает AddExpectedComponent(2, 3)
366 Вызывает ConfirmResults("Cycle at a leaf and a chain from the root depending on that cycle")
```

<a id="sym-9872"></a>

## CycleInRootWithChainDependents

Source/Programs/Shared/EpicGames.Core.Tests/CondensedGraphBuilderTests.cs, строка 370 · method

```
CycleInRootWithChainDependents()
```

AST · строки 370–379

```
372 Вызывает Clear()
373 Вызывает AddVertex(0, 1)
374 Вызывает AddVertex(1, 0)
375 Вызывает AddVertex(2, 1)
376 Вызывает AddVertex(3, 2)
377 Вызывает AddExpectedComponent(0, 1)
378 Вызывает ConfirmResults("Cycle in the root and with the root cycle depending on a chain of non-cycle verts")
```

<a id="sym-9873"></a>

## VertexDependentUponACycle

Source/Programs/Shared/EpicGames.Core.Tests/CondensedGraphBuilderTests.cs, строка 382 · method

```
VertexDependentUponACycle()
```

AST · строки 382–391

```
384 Вызывает Clear()
385 Вызывает AddVertex(0, 1)
386 Вызывает AddVertex(1, 2, 3)
387 Вызывает AddVertex(2, 1, 3)
388 Вызывает AddVertex(3, 1, 2)
389 Вызывает AddExpectedComponent(1, 2, 3)
390 Вызывает ConfirmResults("Vertex dependent upon a cycle")
```

<a id="sym-9874"></a>

## OneCycleDependentUponAnother

Source/Programs/Shared/EpicGames.Core.Tests/CondensedGraphBuilderTests.cs, строка 394 · method

```
OneCycleDependentUponAnother()
```

AST · строки 394–411

```
400 Вызывает Clear()
401 Вызывает AddVertex(0, 1)
402 Вызывает AddVertex(1, 2)
403 Вызывает AddVertex(2, 3, 5)
404 Вызывает AddVertex(3, 1)
405 Вызывает AddVertex(4, 5)
406 Вызывает AddVertex(5, 6)
407 Вызывает AddVertex(6, 4)
408 Вызывает AddExpectedComponent(1, 2, 3)
409 Вызывает AddExpectedComponent(4, 5, 6)
410 Вызывает ConfirmResults("One cycle dependent upon another")
```

<a id="sym-9875"></a>

## MutuallyReachableSetProblem1

Source/Programs/Shared/EpicGames.Core.Tests/CondensedGraphBuilderTests.cs, строка 414 · method

```
MutuallyReachableSetProblem1()
```

AST · строки 414–432

```
422 Вызывает Clear()
423 Вызывает AddVertex(0, 1, 3)
424 Вызывает AddVertex(1, 2)
425 Вызывает AddVertex(2, 1, 5)
426 Вызывает AddVertex(3, 4)
427 Вызывает AddVertex(4, 3)
428 Вызывает AddVertex(5, 0)
429 Вызывает AddExpectedComponent(0, 1, 2, 5)
430 Вызывает AddExpectedComponent(3, 4)
431 Вызывает ConfirmResults("MutuallyReachableSet Problem1")
```

<a id="sym-9876"></a>

## FullyConnectedGraph

Source/Programs/Shared/EpicGames.Core.Tests/CondensedGraphBuilderTests.cs, строка 435 · method

```
FullyConnectedGraph()
```

AST · строки 435–448

```
437 Вызывает Clear()
438 Объявляет — List<int> allButItself = [0, 1, 2, 3, 4, 5];
439 Объявляет — int[] all = [0, 1, 2, 3, 4, 5];
440 Цикл — for (int vertex = 0; vertex < 6; ++vertex)
442   Вызывает allButItself.Remove(vertex)
443   Вызывает AddVertex(vertex, [.. allButItself])
444   Вызывает allButItself.Add(vertex)
446 Вызывает AddExpectedComponent(all)
447 Вызывает ConfirmResults("FullyConnectedGraph")
```

<a id="sym-9877"></a>

## CycleOfCycles

Source/Programs/Shared/EpicGames.Core.Tests/CondensedGraphBuilderTests.cs, строка 451 · method

```
CycleOfCycles()
```

AST · строки 451–472

```
460 Вызывает Clear()
461 Вызывает AddVertex(0, 1, 3)
462 Вызывает AddVertex(1, 2)
463 Вызывает AddVertex(2, 0)
464 Вызывает AddVertex(3, 4)
465 Вызывает AddVertex(4, 5)
466 Вызывает AddVertex(5, 3, 8)
467 Вызывает AddVertex(6, 7)
468 Вызывает AddVertex(7, 1, 8)
469 Вызывает AddVertex(8, 6)
470 Вызывает AddExpectedComponent(0, 1, 2, 3, 4, 5, 6, 7, 8)
471 Вызывает ConfirmResults("Cycle of cycles")
```

<a id="sym-9878"></a>

## TreeOfCycles

Source/Programs/Shared/EpicGames.Core.Tests/CondensedGraphBuilderTests.cs, строка 475 · method

```
TreeOfCycles()
```

AST · строки 475–506

```
488 Вызывает Clear()
489 Вызывает AddVertex(0, 1, 5)
490 Вызывает AddVertex(1, 0, 2)
491 Вызывает AddVertex(2, 0, 6)
492 Вызывает AddVertex(3, 5)
493 Вызывает AddVertex(4, 3, 5, 8)
494 Вызывает AddVertex(5, 4)
495 Вызывает AddVertex(6, 7)
496 Вызывает AddVertex(7, 6, 11)
497 Вызывает AddVertex(8, 9, 10)
498 Вызывает AddVertex(9, 8, 10)
499 Вызывает AddVertex(10, 8, 9)
500 Вызывает AddVertex(11)
501 Вызывает AddExpectedComponent(0, 1, 2)
502 Вызывает AddExpectedComponent(3, 4, 5)
503 Вызывает AddExpectedComponent(6, 7)
504 Вызывает AddExpectedComponent(8, 9, 10)
505 Вызывает ConfirmResults("Tree of cycles")
```

<a id="sym-9879"></a>

## FileSetTests

Source/Programs/Shared/EpicGames.Core.Tests/FileSetTests.cs, строка 15 · method

```
FileSetTests()
```

Границы Ctags · строки 15–18

```
17 Записывает в _tempDir значение CreateTempDir()
```

<a id="sym-9880"></a>

## FileSetContainsAllFiles

Source/Programs/Shared/EpicGames.Core.Tests/FileSetTests.cs, строка 21 · method

```
FileSetContainsAllFiles()
```

AST · строки 21–25

```
23 Объявляет — FileSet allFiles = FileSet.FromDirectory(new DirectoryReference(_tempDir.FullName));
24 Вызывает Assert.IsTrue(allFiles.Count() == 4)
```

<a id="sym-9881"></a>

## FileSetFilterContainsOnlyFileTypeWildcard

Source/Programs/Shared/EpicGames.Core.Tests/FileSetTests.cs, строка 28 · method

```
FileSetFilterContainsOnlyFileTypeWildcard()
```

AST · строки 28–39

```
30 Объявляет — FileSet allFiles = FileSet.FromDirectory(new DirectoryReference(_tempDir.FullName));
33 Объявляет — FileSet justMdFile = allFiles.Filter("*.md");
34 Вызывает Assert.IsTrue(justMdFile.Count() == 1)
37 Объявляет — FileSet justTxtFile = allFiles.Filter("*.txt");
38 Вызывает Assert.IsTrue(justTxtFile.Count() == 2)
```

<a id="sym-9882"></a>

## FileSetFilterExcludesWildcardWithMinus

Source/Programs/Shared/EpicGames.Core.Tests/FileSetTests.cs, строка 42 · method

```
FileSetFilterExcludesWildcardWithMinus()
```

AST · строки 42–51

```
44 Объявляет — FileSet allFiles = FileSet.FromDirectory(new DirectoryReference(_tempDir.FullName));
46 Объявляет — FileSet withoutMd = allFiles.Filter("*;-*.md");
47 Вызывает Assert.IsTrue(withoutMd.Count() == 3)
49 Объявляет — FileSet withoutTxtFile = allFiles.Filter("*;-*.txt");
50 Вызывает Assert.IsTrue(withoutTxtFile.Count() == 2)
```

<a id="sym-9883"></a>

## FileSetExceptExcludesFileTypeWildcard

Source/Programs/Shared/EpicGames.Core.Tests/FileSetTests.cs, строка 54 · method

```
FileSetExceptExcludesFileTypeWildcard()
```

AST · строки 54–65

```
56 Объявляет — FileSet allFiles = FileSet.FromDirectory(new DirectoryReference(_tempDir.FullName));
59 Объявляет — FileSet withoutMd = allFiles.Except("*.md");
60 Вызывает Assert.IsTrue(withoutMd.Count() == 3)
63 Объявляет — FileSet withoutTxtFile = allFiles.Except("*.txt");
64 Вызывает Assert.IsTrue(withoutTxtFile.Count() == 2)
```

<a id="sym-9884"></a>

## FileSetFilterContainsDirectoryName

Source/Programs/Shared/EpicGames.Core.Tests/FileSetTests.cs, строка 68 · method

```
FileSetFilterContainsDirectoryName()
```

AST · строки 68–74

```
70 Объявляет — FileSet allFiles = FileSet.FromDirectory(new DirectoryReference(_tempDir.FullName));
72 Объявляет — FileSet results = allFiles.Filter("dir1/dir1.txt");
73 Вызывает Assert.IsTrue(results.Count() == 1)
```

<a id="sym-9885"></a>

## FileSetFilterContainsMultipleDirectoryName

Source/Programs/Shared/EpicGames.Core.Tests/FileSetTests.cs, строка 77 · method

```
FileSetFilterContainsMultipleDirectoryName()
```

AST · строки 77–83

```
79 Объявляет — FileSet allFiles = FileSet.FromDirectory(new DirectoryReference(_tempDir.FullName));
81 Объявляет — FileSet results = allFiles.Filter("dir1/dir2/dir2.md");
82 Вызывает Assert.IsTrue(results.Count() == 1)
```

<a id="sym-9886"></a>

## FileSetFilterContainsTripleDotSuffix

Source/Programs/Shared/EpicGames.Core.Tests/FileSetTests.cs, строка 86 · method

```
FileSetFilterContainsTripleDotSuffix()
```

AST · строки 86–92

```
88 Объявляет — FileSet allFiles = FileSet.FromDirectory(new DirectoryReference(_tempDir.FullName));
90 Объявляет — FileSet results = allFiles.Filter("dir1/...");
91 Вызывает Assert.IsTrue(results.Count() == 2)
```

<a id="sym-9887"></a>

## FileSetFilterContainsTripleDotPrefixAndSuffix

Source/Programs/Shared/EpicGames.Core.Tests/FileSetTests.cs, строка 95 · method

```
FileSetFilterContainsTripleDotPrefixAndSuffix()
```

AST · строки 95–101

```
97 Объявляет — FileSet allFiles = FileSet.FromDirectory(new DirectoryReference(_tempDir.FullName));
99 Объявляет — FileSet results = allFiles.Filter(".../dir2/...");
100 Вызывает Assert.IsTrue(results.Count() == 1)
```

<a id="sym-9888"></a>

## SetupTempDir

Source/Programs/Shared/EpicGames.Core.Tests/FileSetTests.cs, строка 104 · method

```
SetupTempDir()
```

AST · строки 104–123

```
106 Объявляет — string rootTxt = Path.Join(_tempDir.FullName, "root.txt");
107 Вызывает File.WriteAllText(rootTxt, "placeholder")
109 Объявляет — string rootPdb = Path.Join(_tempDir.FullName, "rootPdb.pdb");
110 Вызывает File.WriteAllText(rootPdb, "placeholder")
112 Объявляет — string dir1 = Path.Join(_tempDir.FullName, "dir1");
113 Вызывает Directory.CreateDirectory(dir1)
115 Объявляет — string dir1Txt = Path.Join(dir1, "dir1.txt");
116 Вызывает File.WriteAllText(dir1Txt, "placeholder")
118 Объявляет — string dir2 = Path.Join(dir1, "dir2");
119 Вызывает Directory.CreateDirectory(dir2)
121 Объявляет — string dir2Md = Path.Join(dir2, "dir2.md");
122 Вызывает File.WriteAllText(dir2Md, "placeholder")
```

<a id="sym-9889"></a>

## RemoveTempDir

Source/Programs/Shared/EpicGames.Core.Tests/FileSetTests.cs, строка 126 · method

```
RemoveTempDir()
```

AST · строки 126–132

```
128 Если Directory.Exists(_tempDir.FullName)
130   Вызывает Directory.Delete(_tempDir.FullName, true)
```

<a id="sym-9890"></a>

## CreateTempDir

Source/Programs/Shared/EpicGames.Core.Tests/FileSetTests.cs, строка 134 · method

```
CreateTempDir()
```

AST · строки 134–139

```
136 Объявляет — string tempDir = Path.Join(Path.GetTempPath(), "epicgames-core-tests-" + Guid.NewGuid().ToString()[..8]);
137 Вызывает Directory.CreateDirectory(tempDir)
138 Возвращает new DirectoryReference(tempDir)
```

<a id="sym-9891"></a>

## FileUtilsTest

Source/Programs/Shared/EpicGames.Core.Tests/FileUtilsTests.cs, строка 18 · method

```
FileUtilsTest()
```

Границы Ctags · строки 18–21

```
20 Записывает в _tempDir значение CreateTempDir()
```

<a id="sym-9892"></a>

## ForceDeleteDirectoryNormalPath

Source/Programs/Shared/EpicGames.Core.Tests/FileUtilsTests.cs, строка 24 · method

```
ForceDeleteDirectoryNormalPath()
```

AST · строки 24–30

```
26 Объявляет — string subDir = Path.Join(_tempDir.FullName, "Foo");
27 Вызывает Directory.CreateDirectory(subDir)
28 Вызывает FileUtils.ForceDeleteDirectory(subDir)
29 Вызывает Assert.IsFalse(Directory.Exists(subDir))
```

<a id="sym-9893"></a>

## ForceDeleteDirectoryLongPath

Source/Programs/Shared/EpicGames.Core.Tests/FileUtilsTests.cs, строка 33 · method

```
ForceDeleteDirectoryLongPath()
```

AST · строки 33–38

```
35 Объявляет — string subDir = CreateSubDirWithLongPath();
36 Вызывает FileUtils.ForceDeleteDirectory(subDir)
37 Вызывает Assert.IsFalse(Directory.Exists(subDir))
```

<a id="sym-9894"></a>

## ForceDeleteDirectoryContentsNormalPath

Source/Programs/Shared/EpicGames.Core.Tests/FileUtilsTests.cs, строка 41 · method

```
ForceDeleteDirectoryContentsNormalPath()
```

AST · строки 41–51

```
43 Объявляет — string subDir = Path.Join(_tempDir.FullName, "Foo");
44 Вызывает Directory.CreateDirectory(subDir)
45 Объявляет — string filePath = Path.Join(subDir, "file.txt");
46 Вызывает File.WriteAllText(filePath, "placeholder")
48 Вызывает FileUtils.ForceDeleteDirectoryContents(subDir)
49 Вызывает Assert.IsTrue(Directory.Exists(subDir))
50 Вызывает Assert.IsFalse(File.Exists(filePath))
```

<a id="sym-9895"></a>

## ForceDeleteDirectoryContentsLongPath

Source/Programs/Shared/EpicGames.Core.Tests/FileUtilsTests.cs, строка 54 · method

```
ForceDeleteDirectoryContentsLongPath()
```

AST · строки 54–63

```
56 Объявляет — string subDir = CreateSubDirWithLongPath();
57 Объявляет — string filePath = Path.Join(subDir, "file.txt");
58 Вызывает File.WriteAllText(filePath, "placeholder")
60 Вызывает FileUtils.ForceDeleteDirectoryContents(subDir)
61 Вызывает Assert.IsTrue(Directory.Exists(subDir))
62 Вызывает Assert.IsFalse(File.Exists(filePath))
```

<a id="sym-9896"></a>

## RemoveTempDir

Source/Programs/Shared/EpicGames.Core.Tests/FileUtilsTests.cs, строка 66 · method

```
RemoveTempDir()
```

AST · строки 66–72

```
68 Если Directory.Exists(_tempDir.FullName)
70   Вызывает Directory.Delete(_tempDir.FullName, true)
```

<a id="sym-9897"></a>

## CreateSubDirWithLongPath

Source/Programs/Shared/EpicGames.Core.Tests/FileUtilsTests.cs, строка 74 · method

```
CreateSubDirWithLongPath()
```

AST · строки 74–82

```
76 Объявляет — const string LongDirNameA = "ThisIsAVeryLongDirectoryName";
77 Объявляет — const string LongDirNameB = "AnotherLongDirectoryNameThatIsUsed";
78 Объявляет — string subDir = Path.Join(_tempDir.FullName, "Foo", LongDirNameA, LongDirNameB, LongDirNameA, LongDirNameB, LongDirNameA, LongDirNameB, LongDirNameA, LongDirNameB);
79 Вызывает Assert.IsTrue(subDir.Length > 260, "Longer than Windows MAX_PATH")
80 Вызывает Directory.CreateDirectory(subDir)
81 Возвращает subDir
```

<a id="sym-9898"></a>

## CreateTempDir

Source/Programs/Shared/EpicGames.Core.Tests/FileUtilsTests.cs, строка 84 · method

```
CreateTempDir()
```

AST · строки 84–89

```
86 Объявляет — string tempDir = Path.Join(Path.GetTempPath(), "epicgames-core-tests-" + Guid.NewGuid().ToString()[..8]);
87 Вызывает Directory.CreateDirectory(tempDir)
88 Возвращает new DirectoryReference(tempDir)
```

<a id="sym-9899"></a>

## CheckWindows

Source/Programs/Shared/EpicGames.Core.Tests/FileUtilsTests.cs, строка 99 · method

```
CheckWindows()
```

AST · строки 99–105

```
101 Если !OperatingSystem.IsWindows()
103   Вызывает Assert.Inconclusive("This test only runs on Windows")
```

<a id="sym-9900"></a>

## RemoveTempDir

Source/Programs/Shared/EpicGames.Core.Tests/FileUtilsTests.cs, строка 108 · method

```
RemoveTempDir()
```

AST · строки 108–114

```
110 Если Directory.Exists(_tempDir.FullName)
112   Вызывает Directory.Delete(_tempDir.FullName, true)
```

<a id="sym-9901"></a>

## ForceDeleteDirectory_LockedFile_IncludesLockInfo

Source/Programs/Shared/EpicGames.Core.Tests/FileUtilsTests.cs, строка 117 · method

```
ForceDeleteDirectory_LockedFile_IncludesLockInfo()
```

AST · строки 117–133

```
119 Объявляет — string subDir = Path.Join(_tempDir.FullName, "LockedDir");
120 Вызывает Directory.CreateDirectory(subDir)
121 Объявляет — string tempFile = Path.Join(subDir, "locked_file.txt");
122 Вызывает File.WriteAllText(tempFile, "test content")
124 Объявляет — using FileStream lockedStream = new(tempFile, FileMode.Open, FileAccess.Read, FileShare.None);
125 Объявляет — WrappedFileOrDirectoryException ex = Assert.ThrowsExactly<WrappedFileOrDirectoryException>(() => FileUtils.ForceDeleteDirectory(subDir));
128 Объявляет — string msg = ex.Message;
129 Вызывает StringAssert.Contains(msg, "locked_file.txt", StringComparison.Ordinal)
130 Вызывает StringAssert.Contains(msg, "Processes with open handles", StringComparison.Ordinal)
131 Вызывает StringAssert.Contains(msg, $"{Environment.ProcessId}: ", StringComparison.Ordinal)
132 Вызывает StringAssert.Contains(msg, "Command line:", StringComparison.Ordinal)
```

<a id="sym-9902"></a>

## ForceDeleteFileWin32_NormalFile_Deleted

Source/Programs/Shared/EpicGames.Core.Tests/FileUtilsTests.cs, строка 136 · method

```
ForceDeleteFileWin32_NormalFile_Deleted()
```

AST · строки 136–142

```
138 Объявляет — string filePath = Path.Join(_tempDir.FullName, "normal.txt");
139 Вызывает File.WriteAllText(filePath, "content")
140 Вызывает FileUtils.ForceDeleteFileWin32(filePath)
141 Вызывает Assert.IsFalse(File.Exists(filePath))
```

<a id="sym-9903"></a>

## ForceDeleteFileWin32_NonExistentFile_NoThrow

Source/Programs/Shared/EpicGames.Core.Tests/FileUtilsTests.cs, строка 145 · method

```
ForceDeleteFileWin32_NonExistentFile_NoThrow()
```

AST · строки 145–149

```
147 Объявляет — string filePath = Path.Join(_tempDir.FullName, "does_not_exist.txt");
148 Вызывает FileUtils.ForceDeleteFileWin32(filePath)
```

<a id="sym-9904"></a>

## ForceDeleteFileWin32_ReadOnlyFile_Deleted

Source/Programs/Shared/EpicGames.Core.Tests/FileUtilsTests.cs, строка 152 · method

```
ForceDeleteFileWin32_ReadOnlyFile_Deleted()
```

AST · строки 152–159

```
154 Объявляет — string filePath = Path.Join(_tempDir.FullName, "readonly.txt");
155 Вызывает File.WriteAllText(filePath, "content")
156 Вызывает File.SetAttributes(filePath, FileAttributes.ReadOnly)
157 Вызывает FileUtils.ForceDeleteFileWin32(filePath)
158 Вызывает Assert.IsFalse(File.Exists(filePath))
```

<a id="sym-9905"></a>

## ForceDeleteFileWin32_LockedFile_ThrowsWithLockInfo

Source/Programs/Shared/EpicGames.Core.Tests/FileUtilsTests.cs, строка 162 · method

```
ForceDeleteFileWin32_LockedFile_ThrowsWithLockInfo()
```

AST · строки 162–174

```
164 Объявляет — string filePath = Path.Join(_tempDir.FullName, "locked.txt");
165 Вызывает File.WriteAllText(filePath, "content")
167 Объявляет — using FileStream lockedStream = new(filePath, FileMode.Open, FileAccess.Read, FileShare.None);
168 Объявляет — WrappedFileOrDirectoryException ex = Assert.ThrowsExactly<WrappedFileOrDirectoryException>(() => FileUtils.ForceDeleteFileWin32(filePath));
170 Объявляет — string msg = ex.Message;
171 Вызывает StringAssert.Contains(msg, "locked.txt", StringComparison.Ordinal)
172 Вызывает StringAssert.Contains(msg, "Processes with open handles", StringComparison.Ordinal)
173 Вызывает StringAssert.Contains(msg, $"{Environment.ProcessId}: ", StringComparison.Ordinal)
```

<a id="sym-9906"></a>

## CreateFileW

Source/Programs/Shared/EpicGames.Core.Tests/FileUtilsTests.cs, строка 177 · method

```
CreateFileW(string lpFileName, uint dwDesiredAccess, uint dwShareMode, IntPtr lpSecurityAttributes, uint dwCreationDisposition, uint dwFlagsAndAttributes, IntPtr hTemplateFile)
```

Явное объявление · строки 177–177

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-9907"></a>

## HoldDirectoryHandle

Source/Programs/Shared/EpicGames.Core.Tests/FileUtilsTests.cs, строка 179 · method

```
HoldDirectoryHandle(string path)
```

AST · строки 179–184

```
181 Объявляет — SafeFileHandle handle = CreateFileW(path, 0x80000000 /* GENERIC_READ */, 0x01 /* FILE_SHARE_READ */, IntPtr.Zero, 3 /* OPEN_EXISTING */, 0x02000000 /* FILE_FLAG_BACKUP_SEMANTICS */, IntPtr.Zero);
182 Вызывает Assert.IsFalse(handle.IsInvalid, $"Failed to open directory handle on {path}")
183 Возвращает handle
```

<a id="sym-9908"></a>

## AssertDiagnosticInfo

Source/Programs/Shared/EpicGames.Core.Tests/FileUtilsTests.cs, строка 186 · method

```
AssertDiagnosticInfo(string message)
```

AST · строки 186–193

```
188 Вызывает Assert.IsTrue( message.Contains("Directory is empty but could not be removed", StringComparison.Ordinal) || message.Contains("Processes with open handles", StringComparison.Ordinal) || message.Contains("Failed to gather lock diagnostics", StringComparison.Ordinal), $"Expected diagnostic info in message but got: {message}")
```

<a id="sym-9909"></a>

## ForceDeleteDirectory_ReadOnlySubdirectory_Deleted

Source/Programs/Shared/EpicGames.Core.Tests/FileUtilsTests.cs, строка 196 · method

```
ForceDeleteDirectory_ReadOnlySubdirectory_Deleted()
```

AST · строки 196–205

```
198 Объявляет — string subDir = Path.Join(_tempDir.FullName, "Parent");
199 Объявляет — string childDir = Path.Join(subDir, "ReadOnlyChild");
200 Вызывает Directory.CreateDirectory(childDir)
201 Вызывает File.SetAttributes(childDir, File.GetAttributes(childDir) | FileAttributes.ReadOnly)
203 Вызывает FileUtils.ForceDeleteDirectory(subDir)
204 Вызывает Assert.IsFalse(Directory.Exists(subDir))
```

<a id="sym-9910"></a>

## ForceDeleteDirectory_ReadOnlyDirectory_Deleted

Source/Programs/Shared/EpicGames.Core.Tests/FileUtilsTests.cs, строка 208 · method

```
ForceDeleteDirectory_ReadOnlyDirectory_Deleted()
```

AST · строки 208–216

```
210 Объявляет — string subDir = Path.Join(_tempDir.FullName, "ReadOnlyDir");
211 Вызывает Directory.CreateDirectory(subDir)
212 Вызывает File.SetAttributes(subDir, File.GetAttributes(subDir) | FileAttributes.ReadOnly)
214 Вызывает FileUtils.ForceDeleteDirectory(subDir)
215 Вызывает Assert.IsFalse(Directory.Exists(subDir))
```

<a id="sym-9911"></a>

## ForceDeleteDirectory_OpenDirectoryHandle_ThrowsWithDiagnostics

Source/Programs/Shared/EpicGames.Core.Tests/FileUtilsTests.cs, строка 219 · method

```
ForceDeleteDirectory_OpenDirectoryHandle_ThrowsWithDiagnostics()
```

AST · строки 219–228

```
221 Объявляет — string subDir = Path.Join(_tempDir.FullName, "HandleDir");
222 Вызывает Directory.CreateDirectory(subDir)
224 Объявляет — using SafeFileHandle _ = HoldDirectoryHandle(subDir);
226 Объявляет — WrappedFileOrDirectoryException ex = Assert.ThrowsExactly<WrappedFileOrDirectoryException>(() => FileUtils.ForceDeleteDirectory(subDir));
227 Вызывает AssertDiagnosticInfo(ex.Message)
```

<a id="sym-9912"></a>

## GetFileLockInfoWin32_ReturnsCommandLineAndParentInfo

Source/Programs/Shared/EpicGames.Core.Tests/FileUtilsTests.cs, строка 231 · method

```
GetFileLockInfoWin32_ReturnsCommandLineAndParentInfo()
```

AST · строки 231–262

```
233 Объявляет — string tempFile = Path.Combine(_tempDir.FullName, "locked_file.txt");
234 Вызывает File.WriteAllText(tempFile, "test content")
237 Объявляет — using FileStream lockedStream = new (tempFile, FileMode.Open, FileAccess.Read, FileShare.None);
238 Объявляет — List<FileLockInfoWin32> lockInfoList = FileUtils.GetFileLockInfoWin32(tempFile);
239 Вызывает Assert.IsNotEmpty(lockInfoList)
242 Объявляет — int currentPid = Environment.ProcessId;
243 Объявляет — FileLockInfoWin32? ourLock = lockInfoList.Find(l => l.ProcessId == currentPid);
244 Вызывает Assert.IsNotNull(ourLock)
247 Вызывает Assert.IsNotNull(ourLock.CommandLine)
248 Вызывает Assert.IsGreaterThan(0, ourLock.CommandLine.Length)
251 Вызывает Assert.IsGreaterThan(0, ourLock.ParentProcessId)
254 Объявляет — string lockString = ourLock.ToString();
255 Вызывает Assert.IsTrue(lockString.Contains(ourLock.ProcessId.ToString(), StringComparison.Ordinal))
256 Вызывает Assert.IsTrue(lockString.Contains("Command line:", StringComparison.Ordinal))
257 Вызывает Assert.IsTrue(lockString.Contains("Parent:", StringComparison.Ordinal))
260 Объявляет — string[] lines = lockString.Split('\n');
261 Вызывает Assert.IsGreaterThanOrEqualTo(2, lines.Length)
```

<a id="sym-9913"></a>

## RedactedUriTest

Source/Programs/Shared/EpicGames.Core.Tests/HttpClientTests.cs, строка 12 · method

```
RedactedUriTest()
```

AST · строки 12–18

```
14 Вызывает AssertRedactedUri("http://a.com/path?foo=bar&hello=world", "http://a.com/path?foo=bar&hello=world")
15 Вызывает AssertRedactedUri("http://a.com/path?AWSAccessKeyId=redacted", "http://a.com/path?AWSAccessKeyId=bar")
16 Вызывает AssertRedactedUri("http://a.com/path?AWSACCESSKEYID=redacted&foo=bar", "http://a.com/path?AWSACCESSKEYID=bar&foo=bar")
17 Вызывает AssertRedactedUri("http://a.com/path", "http://a.com/path")
```

<a id="sym-9914"></a>

## AssertRedactedUri

Source/Programs/Shared/EpicGames.Core.Tests/HttpClientTests.cs, строка 20 · method

```
AssertRedactedUri(string expectedUri, string actualUri)
```

AST · строки 20–24

```
22 Объявляет — using HttpRequestMessage req = new(HttpMethod.Get, actualUri);
23 Вызывает Assert.AreEqual(expectedUri, req.RedactedRequestUri()!.ToString())
```

<a id="sym-9915"></a>

## Log

Source/Programs/Shared/EpicGames.Core.Tests/ILoggerPropertyTests.cs, строка 26 · method

```
Log(LogLevel logLevel, EventId eventId, TState? state, Exception? exception, Func<TState, Exception?, string> formatter)
```

AST · строки 26–29

```
28 Вызывает ReceivedLogStates.Add(state)
```

<a id="sym-9916"></a>

## IsEnabled

Source/Programs/Shared/EpicGames.Core.Tests/ILoggerPropertyTests.cs, строка 31 · method

```
IsEnabled(LogLevel logLevel)
```

AST · строки 31–34

```
33 Возвращает true
```

<a id="sym-9917"></a>

## FakeLoggerProvider

Source/Programs/Shared/EpicGames.Core.Tests/ILoggerPropertyTests.cs, строка 44 · method

```
FakeLoggerProvider(ILogger logger)
```

Границы Ctags · строки 44–54

```
46 Вложенное определение — public ILogger CreateLogger(string categoryName)
51 Вложенное определение — public void Dispose()
```

<a id="sym-9918"></a>

## AttachPropertiesToScopeTest

Source/Programs/Shared/EpicGames.Core.Tests/ILoggerPropertyTests.cs, строка 60 · method

```
AttachPropertiesToScopeTest()
```

AST · строки 60–74

```
62 Объявляет — SpyLogger logger = new();
63 Объявляет — using LoggerFactory loggerFactory = new();
64 Объявляет — using ILoggerProvider provider = new FakeLoggerProvider(logger);
65 Вызывает loggerFactory.AddProvider(provider)
67 Область использования — using (logger.WithProperty("user", "foobar").BeginScope())
69   Вызывает logger.LogInformation("Some log info")
72 Объявляет — Dictionary<string, object> scopeState = (Dictionary<string, object>)logger.ScopesStarted[0].State!;
73 Вызывает Assert.AreEqual("foobar", scopeState["user"])
```

<a id="sym-9919"></a>

## Append

Source/Programs/Shared/EpicGames.Core.Tests/JsonExtensionsTests.cs, строка 18 · method

```
Append(ReadOnlyMemory<byte> memory)
```

AST · строки 18–23

```
20 Объявляет — BufferSegment next = new(memory) { RunningIndex = RunningIndex + Memory.Length };
21 Записывает в Next значение next
22 Возвращает next
```

<a id="sym-9920"></a>

## GetUtf8StringFromSingleSegment

Source/Programs/Shared/EpicGames.Core.Tests/JsonExtensionsTests.cs, строка 26 · method

```
GetUtf8StringFromSingleSegment(string jsonLiteral)
```

AST · строки 26–32

```
28 Объявляет — byte[] json = Encoding.UTF8.GetBytes(jsonLiteral);
29 Объявляет — Utf8JsonReader reader = new(json);
30 Вызывает reader.Read()
31 Возвращает Encoding.UTF8.GetString(reader.GetUtf8String())
```

<a id="sym-9921"></a>

## GetUtf8StringFromMultiSegment

Source/Programs/Shared/EpicGames.Core.Tests/JsonExtensionsTests.cs, строка 34 · method

```
GetUtf8StringFromMultiSegment(string jsonLiteral, int splitPoint)
```

AST · строки 34–50

```
36 Объявляет — byte[] json = Encoding.UTF8.GetBytes(jsonLiteral);
37 Если splitPoint < 0
39   Записывает в splitPoint значение json.Length / 2
41 Объявляет — byte[] firstPart = json[..splitPoint];
42 Объявляет — byte[] secondPart = json[splitPoint..];
43 Объявляет — BufferSegment first = new(firstPart);
44 Объявляет — BufferSegment last = first.Append(secondPart);
45 Объявляет — ReadOnlySequence<byte> sequence = new(first, 0, last, secondPart.Length);
47 Объявляет — Utf8JsonReader reader = new(sequence);
48 Вызывает reader.Read()
49 Возвращает Encoding.UTF8.GetString(reader.GetUtf8String())
```

<a id="sym-9922"></a>

## SingleSegment

Source/Programs/Shared/EpicGames.Core.Tests/JsonExtensionsTests.cs, строка 57 · method

```
SingleSegment(string jsonLiteral, string expected)
```

AST · строки 57–60

```
59 Вызывает Assert.AreEqual(expected, GetUtf8StringFromSingleSegment(jsonLiteral))
```

<a id="sym-9923"></a>

## MultiSegment

Source/Programs/Shared/EpicGames.Core.Tests/JsonExtensionsTests.cs, строка 67 · method

```
MultiSegment(string jsonLiteral, string expected, int splitPoint)
```

AST · строки 67–70

```
69 Вызывает Assert.AreEqual(expected, GetUtf8StringFromMultiSegment(jsonLiteral, splitPoint))
```

<a id="sym-9924"></a>

## JsonObjectTests

Source/Programs/Shared/EpicGames.Core.Tests/JsonObjectTests.cs, строка 23 · method

```
JsonObjectTests()
```

Границы Ctags · строки 23–30

```
25 Записывает в s_tempDirectory значение CreateTempDir()
27 Записывает в s_jsonOptions значение new()
28 Вызывает s_jsonOptions.Converters.Add(new JsonStringEnumConverter(null))
29 Записывает в s_jsonOptions.WriteIndented значение true
```

<a id="sym-9925"></a>

## RemoveTempDir

Source/Programs/Shared/EpicGames.Core.Tests/JsonObjectTests.cs, строка 33 · method

```
RemoveTempDir()
```

AST · строки 33–39

```
35 Если Directory.Exists(s_tempDirectory.FullName)
37   Вызывает Directory.Delete(s_tempDirectory.FullName, true)
```

<a id="sym-9926"></a>

## InitializeTest

Source/Programs/Shared/EpicGames.Core.Tests/JsonObjectTests.cs, строка 42 · method

```
InitializeTest()
```

AST · строки 42–48

```
44 Объявляет — Enemy enemy1 = CreateValidJsonDataSource();
45 Записывает в _testJsonText значение JsonSerializer.Serialize(enemy1, s_jsonOptions)
46 Записывает в _validTestObject значение CreateValidJsonObject()
47 Записывает в _validJsonDataSource значение enemy1
```

<a id="sym-9927"></a>

## ParseValidJsonText

Source/Programs/Shared/EpicGames.Core.Tests/JsonObjectTests.cs, строка 51 · method

```
ParseValidJsonText()
```

AST · строки 51–54

```
53 Вызывает JsonObject.Parse(_testJsonText)
```

<a id="sym-9928"></a>

## ParseInvalidJsonText

Source/Programs/Shared/EpicGames.Core.Tests/JsonObjectTests.cs, строка 57 · method

```
ParseInvalidJsonText()
```

AST · строки 57–61

```
59 Вызывает MakeTestJsonTextInvalid()
60 Вызывает Assert.Throws<JsonException>(() => JsonObject.Parse(_testJsonText))
```

<a id="sym-9929"></a>

## ParseEmptyText

Source/Programs/Shared/EpicGames.Core.Tests/JsonObjectTests.cs, строка 64 · method

```
ParseEmptyText()
```

AST · строки 64–67

```
66 Вызывает Assert.Throws<JsonException>(() => JsonObject.Parse(""))
```

<a id="sym-9930"></a>

## TryParseValidJsonText

Source/Programs/Shared/EpicGames.Core.Tests/JsonObjectTests.cs, строка 70 · method

```
TryParseValidJsonText()
```

AST · строки 70–75

```
72 Объявляет — JsonObject? testObject;
73 Вызывает Assert.IsTrue(JsonObject.TryParse(_testJsonText, out testObject))
74 Вызывает Assert.IsNotNull(testObject)
```

<a id="sym-9931"></a>

## TryParseInvalidJsonText

Source/Programs/Shared/EpicGames.Core.Tests/JsonObjectTests.cs, строка 78 · method

```
TryParseInvalidJsonText()
```

AST · строки 78–84

```
80 Вызывает MakeTestJsonTextInvalid()
81 Объявляет — JsonObject? testObject;
82 Вызывает Assert.IsFalse(JsonObject.TryParse(_testJsonText, out testObject))
83 Вызывает Assert.IsNull(testObject)
```

<a id="sym-9932"></a>

## TryParseEmptyJsonText

Source/Programs/Shared/EpicGames.Core.Tests/JsonObjectTests.cs, строка 87 · method

```
TryParseEmptyJsonText()
```

AST · строки 87–92

```
89 Объявляет — JsonObject? testObject;
90 Вызывает Assert.IsFalse(JsonObject.TryParse("", out testObject))
91 Вызывает Assert.IsNull(testObject)
```

<a id="sym-9933"></a>

## ReadValidJsonText

Source/Programs/Shared/EpicGames.Core.Tests/JsonObjectTests.cs, строка 95 · method

```
ReadValidJsonText()
```

AST · строки 95–100

```
97 Объявляет — FileReference inputFileReference = CreateTempJsonFile("Valid.json", _testJsonText);
98 Объявляет — JsonObject testObject = JsonObject.Read(inputFileReference);
99 Вызывает Assert.IsNotNull(testObject)
```

<a id="sym-9934"></a>

## ReadInvalidJsonText

Source/Programs/Shared/EpicGames.Core.Tests/JsonObjectTests.cs, строка 103 · method

```
ReadInvalidJsonText()
```

AST · строки 103–108

```
105 Вызывает MakeTestJsonTextInvalid()
106 Объявляет — FileReference inputFileReference = CreateTempJsonFile("Invalid.json", _testJsonText);
107 Вызывает Assert.Throws<JsonException>(() => JsonObject.Read(inputFileReference))
```

<a id="sym-9935"></a>

## ReadEmptyJsonText

Source/Programs/Shared/EpicGames.Core.Tests/JsonObjectTests.cs, строка 111 · method

```
ReadEmptyJsonText()
```

AST · строки 111–115

```
113 Объявляет — FileReference inputFileReference = CreateTempJsonFile("Empty.json", "");
114 Вызывает Assert.Throws<JsonException>(() => JsonObject.Read(inputFileReference))
```

<a id="sym-9936"></a>

## TryReadValidJsonText

Source/Programs/Shared/EpicGames.Core.Tests/JsonObjectTests.cs, строка 118 · method

```
TryReadValidJsonText()
```

AST · строки 118–124

```
120 Объявляет — FileReference inputFileReference = CreateTempJsonFile("Valid.json", _testJsonText);
121 Объявляет — JsonObject? testObject;
122 Вызывает Assert.IsTrue(JsonObject.TryRead(inputFileReference, out testObject))
123 Вызывает Assert.IsNotNull(testObject)
```

<a id="sym-9937"></a>

## TryReadInvalidJsonText

Source/Programs/Shared/EpicGames.Core.Tests/JsonObjectTests.cs, строка 127 · method

```
TryReadInvalidJsonText()
```

AST · строки 127–134

```
129 Вызывает MakeTestJsonTextInvalid()
130 Объявляет — FileReference inputFileReference = CreateTempJsonFile("Invalid.json", _testJsonText);
131 Объявляет — JsonObject? testObject;
132 Вызывает Assert.IsFalse(JsonObject.TryRead(inputFileReference, out testObject))
133 Вызывает Assert.IsNull(testObject)
```

<a id="sym-9938"></a>

## TryReadEmptyJsonText

Source/Programs/Shared/EpicGames.Core.Tests/JsonObjectTests.cs, строка 137 · method

```
TryReadEmptyJsonText()
```

AST · строки 137–143

```
139 Объявляет — FileReference inputFileReference = CreateTempJsonFile("Empty.json", "");
140 Объявляет — JsonObject? testObject;
141 Вызывает Assert.IsFalse(JsonObject.TryRead(inputFileReference, out testObject))
142 Вызывает Assert.IsNull(testObject)
```

<a id="sym-9939"></a>

## GetIntegerValidField

Source/Programs/Shared/EpicGames.Core.Tests/JsonObjectTests.cs, строка 146 · method

```
GetIntegerValidField()
```

AST · строки 146–154

```
148 Объявляет — string fieldName = "Hp";
149 Объявляет — int correctValue = _validJsonDataSource.Hp;
150 Вызывает Assert.AreEqual(correctValue, _validTestObject.GetIntegerField(fieldName))
151 Объявляет — int outValue;
152 Вызывает Assert.IsTrue(_validTestObject.TryGetIntegerField(fieldName, out outValue))
153 Вызывает Assert.AreEqual(correctValue, outValue)
```

<a id="sym-9940"></a>

## GetIntegerInvalidField

Source/Programs/Shared/EpicGames.Core.Tests/JsonObjectTests.cs, строка 157 · method

```
GetIntegerInvalidField()
```

AST · строки 157–165

```
159 Объявляет — string fieldName = "Invalid";
160 Объявляет — int correctValue = _validJsonDataSource.Hp;
161 Вызывает Assert.ThrowsExactly<JsonException>(() => _validTestObject.GetIntegerField(fieldName))
162 Объявляет — int outValue;
163 Вызывает Assert.IsFalse(_validTestObject.TryGetIntegerField(fieldName, out outValue))
164 Вызывает Assert.AreNotEqual(correctValue, outValue)
```

<a id="sym-9941"></a>

## GetStringValidField

Source/Programs/Shared/EpicGames.Core.Tests/JsonObjectTests.cs, строка 168 · method

```
GetStringValidField()
```

AST · строки 168–176

```
170 Объявляет — string fieldName = "Name";
171 Объявляет — string correctValue = _validJsonDataSource.Name;
172 Вызывает Assert.AreEqual(correctValue, _validTestObject.GetStringField(fieldName))
173 Объявляет — string? outValue;
174 Вызывает Assert.IsTrue(_validTestObject.TryGetStringField(fieldName, out outValue))
175 Вызывает Assert.AreEqual(correctValue, outValue)
```

<a id="sym-9942"></a>

## GetStringInvalidField

Source/Programs/Shared/EpicGames.Core.Tests/JsonObjectTests.cs, строка 179 · method

```
GetStringInvalidField()
```

AST · строки 179–187

```
181 Объявляет — string fieldName = "Invalid";
182 Объявляет — string correctValue = _validJsonDataSource.Name;
183 Вызывает Assert.ThrowsExactly<JsonException>(() => _validTestObject.GetStringField(fieldName))
184 Объявляет — string? outValue;
185 Вызывает Assert.IsFalse(_validTestObject.TryGetStringField(fieldName, out outValue))
186 Вызывает Assert.AreNotEqual(correctValue, outValue)
```

<a id="sym-9943"></a>

## GetObjectValidField

Source/Programs/Shared/EpicGames.Core.Tests/JsonObjectTests.cs, строка 190 · method

```
GetObjectValidField()
```

AST · строки 190–199

```
192 Объявляет — string fieldName = "StrongestAttack";
193 Объявляет — JsonObject correctValue = _validJsonDataSource.StrongestAttack.ToJsonObject();
194 Объявляет — JsonObject returnValue = _validTestObject.GetObjectField(fieldName);
195 Вызывает Assert.AreEqual(correctValue, returnValue)
196 Объявляет — JsonObject? outValue;
197 Вызывает Assert.IsTrue(_validTestObject.TryGetObjectField(fieldName, out outValue))
198 Вызывает Assert.AreEqual(correctValue, outValue)
```

<a id="sym-9944"></a>

## GetObjectInvalidField

Source/Programs/Shared/EpicGames.Core.Tests/JsonObjectTests.cs, строка 202 · method

```
GetObjectInvalidField()
```

AST · строки 202–209

```
204 Объявляет — string fieldName = "Invalid";
205 Вызывает Assert.ThrowsExactly<JsonException>(() => _validTestObject.GetObjectField(fieldName))
206 Объявляет — JsonObject? outValue;
207 Вызывает Assert.IsFalse(_validTestObject.TryGetObjectField(fieldName, out outValue))
208 Вызывает Assert.IsNull(outValue)
```

<a id="sym-9945"></a>

## GetObjectArrayValidField

Source/Programs/Shared/EpicGames.Core.Tests/JsonObjectTests.cs, строка 212 · method

```
GetObjectArrayValidField()
```

AST · строки 212–221

```
214 Объявляет — string fieldName = "Attacks";
215 Объявляет — JsonObject[] correctValue = [.. _validJsonDataSource.Attacks.Select(x => x.ToJsonObject())];
216 Объявляет — JsonObject[] result = _validTestObject.GetObjectArrayField(fieldName);
217 Вызывает CollectionAssert.AreEqual(correctValue, result)
218 Объявляет — JsonObject[]? outValue;
219 Вызывает Assert.IsTrue(_validTestObject.TryGetObjectArrayField(fieldName, out outValue))
220 Вызывает CollectionAssert.AreEqual(correctValue, outValue)
```

<a id="sym-9946"></a>

## GetObjectArrayInvalidField

Source/Programs/Shared/EpicGames.Core.Tests/JsonObjectTests.cs, строка 224 · method

```
GetObjectArrayInvalidField()
```

AST · строки 224–231

```
226 Объявляет — string fieldName = "Invalid";
227 Вызывает Assert.ThrowsExactly<JsonException>(() => _validTestObject.GetObjectArrayField(fieldName))
228 Объявляет — JsonObject[]? outValue;
229 Вызывает Assert.IsFalse(_validTestObject.TryGetObjectArrayField(fieldName, out outValue))
230 Вызывает Assert.IsNull(outValue)
```

<a id="sym-9947"></a>

## GetStringArrayValidField

Source/Programs/Shared/EpicGames.Core.Tests/JsonObjectTests.cs, строка 234 · method

```
GetStringArrayValidField()
```

AST · строки 234–243

```
236 Объявляет — string fieldName = "Skills";
237 Объявляет — string[] correctValue = [.. _validJsonDataSource.Skills];
238 Объявляет — string[] result = _validTestObject.GetStringArrayField(fieldName);
239 Вызывает CollectionAssert.AreEqual(correctValue, result)
240 Объявляет — string[]? outValue;
241 Вызывает Assert.IsTrue(_validTestObject.TryGetStringArrayField(fieldName, out outValue))
242 Вызывает CollectionAssert.AreEqual(correctValue, outValue)
```

<a id="sym-9948"></a>

## GetStringArrayInvalidField

Source/Programs/Shared/EpicGames.Core.Tests/JsonObjectTests.cs, строка 246 · method

```
GetStringArrayInvalidField()
```

AST · строки 246–254

```
248 Объявляет — string fieldName = "Invalid";
249 Объявляет — string[] correctValue = [.. _validJsonDataSource.Skills];
250 Вызывает Assert.ThrowsExactly<JsonException>(() => _validTestObject.GetStringArrayField(fieldName))
251 Объявляет — string[]? outValue;
252 Вызывает Assert.IsFalse(_validTestObject.TryGetStringArrayField(fieldName, out outValue))
253 Вызывает Assert.IsNull(outValue)
```

<a id="sym-9949"></a>

## GetEnumValidField

Source/Programs/Shared/EpicGames.Core.Tests/JsonObjectTests.cs, строка 257 · method

```
GetEnumValidField()
```

AST · строки 257–265

```
259 Объявляет — string fieldName = "CurrentStatusEffect";
260 Объявляет — StatusEffect correctValue = _validJsonDataSource.CurrentStatusEffect;
261 Вызывает Assert.AreEqual(correctValue, _validTestObject.GetEnumField<StatusEffect>(fieldName))
262 Объявляет — StatusEffect outValue;
263 Вызывает Assert.IsTrue(_validTestObject.TryGetEnumField<StatusEffect>(fieldName, out outValue))
264 Вызывает Assert.AreEqual(correctValue, outValue)
```

<a id="sym-9950"></a>

## GetEnumInvalidField

Source/Programs/Shared/EpicGames.Core.Tests/JsonObjectTests.cs, строка 268 · method

```
GetEnumInvalidField()
```

AST · строки 268–276

```
270 Объявляет — string fieldName = "Invalid";
271 Объявляет — StatusEffect correctValue = _validJsonDataSource.CurrentStatusEffect;
272 Вызывает Assert.ThrowsExactly<JsonException>(() => _validTestObject.GetEnumField<StatusEffect>(fieldName))
273 Объявляет — StatusEffect outValue;
274 Вызывает Assert.IsFalse(_validTestObject.TryGetEnumField<StatusEffect>(fieldName, out outValue))
275 Вызывает Assert.AreEqual(default, outValue)
```

<a id="sym-9951"></a>

## GetEnumArrayValidField

Source/Programs/Shared/EpicGames.Core.Tests/JsonObjectTests.cs, строка 279 · method

```
GetEnumArrayValidField()
```

AST · строки 279–286

```
281 Объявляет — string fieldName = "ImmuneStatusEffects";
282 Объявляет — StatusEffect[] correctValue = [.. _validJsonDataSource.ImmuneStatusEffects];
283 Объявляет — StatusEffect[]? outValue;
284 Вызывает Assert.IsTrue(_validTestObject.TryGetEnumArrayField<StatusEffect>(fieldName, out outValue))
285 Вызывает CollectionAssert.AreEqual(correctValue, outValue)
```

<a id="sym-9952"></a>

## GetEnumArrayInvalidField

Source/Programs/Shared/EpicGames.Core.Tests/JsonObjectTests.cs, строка 289 · method

```
GetEnumArrayInvalidField()
```

AST · строки 289–297

```
291 Объявляет — string fieldName = "Invalid";
292 Объявляет — StatusEffect[] correctValu = [.. _validJsonDataSource.ImmuneStatusEffects];
293 Объявляет — StatusEffect[]? outValue;
294 Вызывает Assert.IsFalse(_validTestObject.TryGetEnumArrayField(fieldName, out outValue))
295 Вызывает Assert.IsNull(outValue)
296 Вызывает CollectionAssert.AreNotEqual(correctValu, outValue)
```

<a id="sym-9953"></a>

## GetBoolValidField

Source/Programs/Shared/EpicGames.Core.Tests/JsonObjectTests.cs, строка 300 · method

```
GetBoolValidField()
```

AST · строки 300–308

```
302 Объявляет — string fieldName = "IsAlive";
303 Объявляет — bool correctValue = _validJsonDataSource.IsAlive;
304 Вызывает Assert.AreEqual(correctValue, _validTestObject.GetBoolField(fieldName))
305 Объявляет — bool outValue;
306 Вызывает Assert.IsTrue(_validTestObject.TryGetBoolField(fieldName, out outValue))
307 Вызывает Assert.AreEqual(correctValue, outValue)
```

<a id="sym-9954"></a>

## GetBoolInvalidField

Source/Programs/Shared/EpicGames.Core.Tests/JsonObjectTests.cs, строка 311 · method

```
GetBoolInvalidField()
```

AST · строки 311–318

```
313 Объявляет — string fieldName = "Invalid";
314 Вызывает Assert.ThrowsExactly<JsonException>(() => _validTestObject.GetBoolField(fieldName))
315 Объявляет — bool outValue = false;
316 Вызывает Assert.IsFalse(_validTestObject.TryGetBoolField(fieldName, out outValue))
317 Вызывает Assert.IsFalse(outValue)
```

<a id="sym-9955"></a>

## ContainsField

Source/Programs/Shared/EpicGames.Core.Tests/JsonObjectTests.cs, строка 321 · method

```
ContainsField()
```

AST · строки 321–327

```
323 Объявляет — string fieldName1 = "Name";
324 Объявляет — string fieldName2 = "Invalid";
325 Вызывает Assert.IsTrue(_validTestObject.ContainsField(fieldName1))
326 Вызывает Assert.IsFalse(_validTestObject.ContainsField(fieldName2))
```

<a id="sym-9956"></a>

## SetIntegerField

Source/Programs/Shared/EpicGames.Core.Tests/JsonObjectTests.cs, строка 330 · method

```
SetIntegerField()
```

AST · строки 330–343

```
332 Объявляет — string fieldName = "Hp";
333 Вызывает Assert.IsTrue(_validTestObject.ContainsField(fieldName))
334 Объявляет — int setValue = 60;
335 Вызывает _validTestObject.AddOrSetFieldValue(fieldName, setValue)
336 Вызывает Assert.AreEqual(setValue, _validTestObject.GetIntegerField(fieldName))
338 Объявляет — string newFieldName = "New";
339 Вызывает Assert.IsFalse(_validTestObject.ContainsField(newFieldName))
340 Вызывает _validTestObject.AddOrSetFieldValue(newFieldName, setValue)
341 Вызывает Assert.IsTrue(_validTestObject.ContainsField(newFieldName))
342 Вызывает Assert.AreEqual(setValue, _validTestObject.GetIntegerField(newFieldName))
```

<a id="sym-9957"></a>

## SetDoubleField

Source/Programs/Shared/EpicGames.Core.Tests/JsonObjectTests.cs, строка 346 · method

```
SetDoubleField()
```

AST · строки 346–359

```
348 Объявляет — string fieldName = "CriticalHitRate";
349 Вызывает Assert.IsTrue(_validTestObject.ContainsField(fieldName))
350 Объявляет — double setValue = 1.0;
351 Вызывает _validTestObject.AddOrSetFieldValue(fieldName, setValue)
352 Вызывает Assert.AreEqual(setValue, _validTestObject.GetDoubleField(fieldName))
354 Объявляет — string newFieldName = "New";
355 Вызывает Assert.IsFalse(_validTestObject.ContainsField(newFieldName))
356 Вызывает _validTestObject.AddOrSetFieldValue(newFieldName, setValue)
357 Вызывает Assert.IsTrue(_validTestObject.ContainsField(newFieldName))
358 Вызывает Assert.AreEqual(setValue, _validTestObject.GetDoubleField(newFieldName))
```

<a id="sym-9958"></a>

## SetStringField

Source/Programs/Shared/EpicGames.Core.Tests/JsonObjectTests.cs, строка 362 · method

```
SetStringField()
```

AST · строки 362–381

```
364 Объявляет — string fieldName = "Name";
365 Объявляет — string setValue = "NewValue";
366 Вызывает Assert.IsTrue(_validTestObject.ContainsField(fieldName))
367 Вызывает _validTestObject.AddOrSetFieldValue(fieldName, setValue)
368 Вызывает Assert.AreEqual(setValue, _validTestObject.GetStringField(fieldName))
370 Объявляет — string newFieldName = "New";
371 Вызывает Assert.IsFalse(_validTestObject.ContainsField(newFieldName))
372 Вызывает _validTestObject.AddOrSetFieldValue(newFieldName, setValue)
373 Вызывает Assert.IsTrue(_validTestObject.ContainsField(newFieldName))
374 Вызывает Assert.AreEqual(setValue, _validTestObject.GetStringField(newFieldName))
376 Объявляет — string nullFieldName = "Null";
377 Объявляет — string? nullString = null;
378 Вызывает Assert.IsFalse(_validTestObject.ContainsField(nullFieldName))
379 Вызывает _validTestObject.AddOrSetFieldValue(nullFieldName, nullString)
380 Вызывает Assert.AreEqual("", _validTestObject.GetStringField(nullFieldName))
```

<a id="sym-9959"></a>

## SetStringArrayField

Source/Programs/Shared/EpicGames.Core.Tests/JsonObjectTests.cs, строка 384 · method

```
SetStringArrayField()
```

AST · строки 384–415

```
386 Объявляет — string fieldName = "Skills";
387 Объявляет — string[] setValue = ["SetValue1", "SetValue2", "SetValue3", "SetValue4"];
388 Вызывает Assert.IsTrue(_validTestObject.ContainsField(fieldName))
389 Вызывает _validTestObject.AddOrSetFieldValue(fieldName, setValue)
390 Вызывает CollectionAssert.AreEqual(setValue, _validTestObject.GetStringArrayField(fieldName))
392 Объявляет — string newFieldName = "New";
393 Вызывает Assert.IsFalse(_validTestObject.ContainsField(newFieldName))
394 Вызывает _validTestObject.AddOrSetFieldValue(newFieldName, setValue)
395 Вызывает Assert.IsTrue(_validTestObject.ContainsField(newFieldName))
396 Вызывает CollectionAssert.AreEqual(setValue, _validTestObject.GetStringArrayField(newFieldName))
399 Объявляет — string nullFieldName = "Null";
400 Объявляет — string?[] nullStringArray = ["String1", null, "String2"];
401 Объявляет — string[] correctNullStringArray = ["String1", "", "String2"];
402 Вызывает Assert.IsFalse(_validTestObject.ContainsField(nullFieldName))
403 Вызывает _validTestObject.AddOrSetFieldValue(nullFieldName, nullStringArray)
404 Вызывает CollectionAssert.AreEqual(correctNullStringArray, _validTestObject.GetStringArrayField(nullFieldName))
408 Объявляет — string emptyFieldName = "Empty";
409 Вызывает Assert.IsFalse(_validTestObject.ContainsField(emptyFieldName))
410 Объявляет — string[] emptyStringArray = [];
411 Вызывает _validTestObject.AddOrSetFieldValue(emptyFieldName, emptyStringArray)
412 Вызывает Assert.IsTrue(_validTestObject.ContainsField(emptyFieldName))
413 Объявляет — string[] returnArray = _validTestObject.GetStringArrayField(emptyFieldName);
414 Вызывает Assert.IsTrue(returnArray.Length == 0)
```

<a id="sym-9960"></a>

## SetObjectField

Source/Programs/Shared/EpicGames.Core.Tests/JsonObjectTests.cs, строка 418 · method

```
SetObjectField()
```

AST · строки 418–431

```
420 Объявляет — string fieldName = "StrongestAttack";
421 Вызывает Assert.IsTrue(_validTestObject.ContainsField(fieldName))
422 Объявляет — EnemyAttack setValue = new("Ultima", 300, StatusEffect.None);
423 Объявляет — JsonObject setValueObject = setValue.ToJsonObject();
424 Вызывает _validTestObject.AddOrSetFieldValue(fieldName, setValue.ToJsonObject())
425 Вызывает Assert.AreEqual(setValueObject, _validTestObject.GetObjectField(fieldName))
427 Объявляет — string newFieldName = "New";
428 Вызывает Assert.IsFalse(_validTestObject.ContainsField(newFieldName))
429 Вызывает _validTestObject.AddOrSetFieldValue(newFieldName, setValue.ToJsonObject())
430 Вызывает Assert.AreEqual(setValueObject, _validTestObject.GetObjectField(newFieldName))
```

<a id="sym-9961"></a>

## SetObjectArrayField

Source/Programs/Shared/EpicGames.Core.Tests/JsonObjectTests.cs, строка 434 · method

```
SetObjectArrayField()
```

AST · строки 434–452

```
436 Объявляет — string fieldName = "Attacks";
437 Объявляет — EnemyAttack[] attacks = [ new EnemyAttack("Attack1", 40, StatusEffect.Sleep), new EnemyAttack("Attack2", 100, StatusEffect.Burn) ];
442 Вызывает Assert.IsTrue(_validTestObject.ContainsField(fieldName))
443 Объявляет — JsonObject[] setValue = [.. attacks.Select(x => x.ToJsonObject())];
444 Вызывает _validTestObject.AddOrSetFieldValue(fieldName, setValue)
445 Вызывает CollectionAssert.AreEqual(setValue, _validTestObject.GetObjectArrayField(fieldName))
447 Объявляет — string newFieldName = "New";
448 Вызывает Assert.IsFalse(_validTestObject.ContainsField(newFieldName))
449 Вызывает _validTestObject.AddOrSetFieldValue(newFieldName, setValue)
450 Вызывает Assert.IsTrue(_validTestObject.ContainsField(newFieldName))
451 Вызывает CollectionAssert.AreEqual(setValue, _validTestObject.GetObjectArrayField(newFieldName))
```

<a id="sym-9962"></a>

## SetEnumField

Source/Programs/Shared/EpicGames.Core.Tests/JsonObjectTests.cs, строка 455 · method

```
SetEnumField()
```

AST · строки 455–468

```
457 Объявляет — string fieldName = "CurrentStatusEffect";
458 Объявляет — StatusEffect setValue = StatusEffect.Burn;
459 Вызывает Assert.IsTrue(_validTestObject.ContainsField(fieldName))
460 Вызывает _validTestObject.AddOrSetFieldValue(fieldName, setValue)
461 Вызывает Assert.AreEqual(setValue, _validTestObject.GetEnumField<StatusEffect>(fieldName))
463 Объявляет — string newFieldName = "New";
464 Вызывает Assert.IsFalse(_validTestObject.ContainsField(newFieldName))
465 Вызывает _validTestObject.AddOrSetFieldValue(newFieldName, setValue)
466 Вызывает Assert.IsTrue(_validTestObject.ContainsField(newFieldName))
467 Вызывает Assert.AreEqual(setValue, _validTestObject.GetEnumField<StatusEffect>(newFieldName))
```

<a id="sym-9963"></a>

## SetEnumArrayField

Source/Programs/Shared/EpicGames.Core.Tests/JsonObjectTests.cs, строка 471 · method

```
SetEnumArrayField()
```

AST · строки 471–497

```
473 Объявляет — string fieldName = "ImmuneStatusEffects";
474 Объявляет — StatusEffect[] setValue = [StatusEffect.Sleep, StatusEffect.Poison, StatusEffect.Frozen, StatusEffect.Burn];
475 Вызывает Assert.IsTrue(_validTestObject.ContainsField(fieldName))
476 Вызывает _validTestObject.AddOrSetFieldValue(fieldName, setValue)
477 Объявляет — StatusEffect[]? outValue;
478 Вызывает Assert.IsTrue(_validTestObject.TryGetEnumArrayField(fieldName, out outValue))
479 Вызывает CollectionAssert.AreEqual(setValue, outValue)
481 Объявляет — string newFieldName = "New";
482 Вызывает Assert.IsFalse(_validTestObject.ContainsField(newFieldName))
483 Вызывает _validTestObject.AddOrSetFieldValue(newFieldName, setValue)
484 Объявляет — StatusEffect[]? outValue2;
485 Вызывает Assert.IsTrue(_validTestObject.TryGetEnumArrayField(newFieldName, out outValue2))
486 Вызывает CollectionAssert.AreEqual(setValue, outValue2)
489 Объявляет — string emptyFieldName = "Empty";
490 Объявляет — StatusEffect[] setValueEmpty = [];
491 Вызывает Assert.IsFalse(_validTestObject.ContainsField(emptyFieldName))
492 Вызывает _validTestObject.AddOrSetFieldValue(emptyFieldName, setValueEmpty)
493 Вызывает Assert.IsTrue(_validTestObject.ContainsField(emptyFieldName))
494 Объявляет — StatusEffect[]? outValue4;
495 Вызывает Assert.IsTrue(_validTestObject.TryGetEnumArrayField<StatusEffect>(emptyFieldName, out outValue4))
496 Вызывает CollectionAssert.AreEqual(setValueEmpty, outValue4)
```

<a id="sym-9964"></a>

## SetEmptyArrayField

Source/Programs/Shared/EpicGames.Core.Tests/JsonObjectTests.cs, строка 500 · method

```
SetEmptyArrayField()
```

AST · строки 500–510

```
502 Объявляет — string emptyFieldName = "Empty";
503 Вызывает Assert.IsFalse(_validTestObject.ContainsField(emptyFieldName))
504 Объявляет — string[] setValue = [];
505 Вызывает _validTestObject.AddOrSetFieldValue(emptyFieldName, setValue)
506 Вызывает Assert.IsTrue(_validTestObject.ContainsField(emptyFieldName))
507 Объявляет — string[] returnValue = _validTestObject.GetStringArrayField(emptyFieldName);
508 Вызывает CollectionAssert.AreEqual(setValue, returnValue)
509 Вызывает Assert.IsTrue(returnValue.Length == 0)
```

<a id="sym-9965"></a>

## SetBoolField

Source/Programs/Shared/EpicGames.Core.Tests/JsonObjectTests.cs, строка 513 · method

```
SetBoolField()
```

AST · строки 513–526

```
515 Объявляет — string fieldName = "IsAlive";
516 Объявляет — bool setValue = false;
517 Вызывает Assert.IsTrue(_validTestObject.ContainsField(fieldName))
518 Вызывает _validTestObject.AddOrSetFieldValue(fieldName, setValue)
519 Вызывает Assert.AreEqual(setValue, _validTestObject.GetBoolField(fieldName))
521 Объявляет — string newFieldName = "New";
522 Вызывает Assert.IsFalse(_validTestObject.ContainsField(newFieldName))
523 Вызывает _validTestObject.AddOrSetFieldValue(newFieldName, setValue)
524 Вызывает Assert.IsTrue(_validTestObject.ContainsField(newFieldName))
525 Вызывает Assert.AreEqual(setValue, _validTestObject.GetBoolField(newFieldName))
```

<a id="sym-9966"></a>

## Constructor

Source/Programs/Shared/EpicGames.Core.Tests/JsonObjectTests.cs, строка 529 · method

```
Constructor()
```

AST · строки 529–533

```
531 Объявляет — JsonObject obj = new();
532 Вызывает Assert.AreEqual(0, obj.KeyNames.Count())
```

<a id="sym-9967"></a>

## ToJsonString

Source/Programs/Shared/EpicGames.Core.Tests/JsonObjectTests.cs, строка 536 · method

```
ToJsonString()
```

AST · строки 536–553

```
538 Объявляет — string stringToMatch = new(_testJsonText.ToCharArray());
539 Объявляет — string[] lines = stringToMatch.Split([Environment.NewLine], StringSplitOptions.None);
540 Объявляет — StringBuilder jsonStringBuilder = new();
541 Перебор — foreach (string line in lines)
544   Объявляет — int numLeadingSpaces = line.TakeWhile(x => x == ' ').Count();
545   Объявляет — int numLeadingTabs = numLeadingSpaces / 2;
546   Вызывает jsonStringBuilder.Append('\t', numLeadingTabs)
547   Вызывает jsonStringBuilder.AppendLine(line.Substring(numLeadingSpaces))
549 Записывает в stringToMatch значение jsonStringBuilder.ToString()
551 Объявляет — string jsonObjectString = _validTestObject.ToJsonString();
552 Вызывает Assert.AreEqual(stringToMatch, jsonObjectString)
```

<a id="sym-9968"></a>

## ToStringEscapeCharacters

Source/Programs/Shared/EpicGames.Core.Tests/JsonObjectTests.cs, строка 556 · method

```
ToStringEscapeCharacters()
```

AST · строки 556–570

```
558 Объявляет — string escapeCharacterFieldName = "Escape";
560 Объявляет — string escapeString = "++MyTest+Test<>`&";
561 Объявляет — StringBuilder builder = new();
562 Вызывает builder.AppendLine("{")
563 Вызывает builder.AppendLine($"\t\"{escapeCharacterFieldName}\": \"{escapeString}\"")
564 Вызывает builder.AppendLine("}")
565 Объявляет — string correctString = builder.ToString();
566 Объявляет — JsonObject jsonObject = new();
567 Вызывает jsonObject.AddOrSetFieldValue(escapeCharacterFieldName, escapeString)
568 Объявляет — string jsonString = jsonObject.ToJsonString();
569 Вызывает Assert.AreEqual(correctString, jsonString)
```

<a id="sym-9969"></a>

## KeyNameCaseSensitivity

Source/Programs/Shared/EpicGames.Core.Tests/JsonObjectTests.cs, строка 572 · method

```
KeyNameCaseSensitivity()
```

AST · строки 572–586

```
575 Объявляет — string fieldName = "Hp";
576 Объявляет — string caseInsensitiveFieldName = "hp";
577 Объявляет — int correctValue = _validJsonDataSource.Hp;
578 Вызывает Assert.AreEqual(correctValue, _validTestObject.GetIntegerField(fieldName))
579 Вызывает Assert.AreEqual(_validTestObject.GetIntegerField(fieldName), _validTestObject.GetIntegerField(caseInsensitiveFieldName))
580 Объявляет — int outValue;
581 Объявляет — int caseInsensitiveOutValue;
582 Вызывает Assert.IsTrue(_validTestObject.TryGetIntegerField(fieldName, out outValue))
583 Вызывает Assert.IsTrue(_validTestObject.TryGetIntegerField(caseInsensitiveFieldName, out caseInsensitiveOutValue))
584 Вызывает Assert.AreEqual(correctValue, outValue)
585 Вызывает Assert.AreEqual(outValue, caseInsensitiveOutValue)
```

<a id="sym-9970"></a>

## CreateValidJsonDataSource

Source/Programs/Shared/EpicGames.Core.Tests/JsonObjectTests.cs, строка 588 · method

```
CreateValidJsonDataSource()
```

AST · строки 588–611

```
590 Объявляет — Enemy enemy1 = new();
591 Записывает в enemy1.Name значение "Monster"
592 Записывает в enemy1.Hp значение 100
593 Записывает в enemy1.CriticalHitRate значение 3.0
596 Вызывает enemy1.Attacks.Add(new EnemyAttack("Slash", 10))
597 Вызывает enemy1.Attacks.Add(new EnemyAttack("Ice Blade", 20, StatusEffect.Frozen))
599 Записывает в enemy1.StrongestAttack значение new EnemyAttack("Ultimate", 100, StatusEffect.Poison)
601 Записывает в enemy1.Skills значение ["Skill 1", "Skill 2"]
604 Вызывает enemy1.ImmuneStatusEffects.Add(StatusEffect.Frozen)
605 Вызывает enemy1.ImmuneStatusEffects.Add(StatusEffect.Sleep)
607 Записывает в enemy1.IsAlive значение true
608 Записывает в enemy1.CurrentStatusEffect значение StatusEffect.Poison
610 Возвращает enemy1
```

<a id="sym-9971"></a>

## CreateValidJsonObject

Source/Programs/Shared/EpicGames.Core.Tests/JsonObjectTests.cs, строка 613 · method

```
CreateValidJsonObject()
```

AST · строки 613–617

```
615 Объявляет — JsonObject validObject = JsonObject.Parse(_testJsonText);
616 Возвращает validObject
```

<a id="sym-9972"></a>

## CreateTempJsonFile

Source/Programs/Shared/EpicGames.Core.Tests/JsonObjectTests.cs, строка 619 · method

```
CreateTempJsonFile(string fileName, string? fileContent)
```

AST · строки 619–625

```
621 Объявляет — string inputFile = Path.Join(s_tempDirectory.FullName, fileName);
622 Объявляет — FileReference inputFileReference = new(inputFile);
623 Вызывает File.WriteAllText(inputFile, fileContent)
624 Возвращает inputFileReference
```

<a id="sym-9973"></a>

## MakeTestJsonTextInvalid

Source/Programs/Shared/EpicGames.Core.Tests/JsonObjectTests.cs, строка 627 · method

```
MakeTestJsonTextInvalid()
```

AST · строки 627–630

```
629 Обновляет _testJsonText операцией += с @"blah}blah"
```

<a id="sym-9974"></a>

## CreateTempDir

Source/Programs/Shared/EpicGames.Core.Tests/JsonObjectTests.cs, строка 632 · method

```
CreateTempDir()
```

AST · строки 632–637

```
634 Объявляет — string tempDir = Path.Join(Path.GetTempPath(), "epicgames-core-tests-" + Guid.NewGuid().ToString()[..8]);
635 Вызывает Directory.CreateDirectory(tempDir)
636 Возвращает new DirectoryReference(tempDir)
```

<a id="sym-9975"></a>

## EnemyAttack

Source/Programs/Shared/EpicGames.Core.Tests/JsonObjectTests.cs, строка 662 · method

```
EnemyAttack(string name, int damage, StatusEffect effect = StatusEffect.None)
```

Границы Ctags с фрагментами · строки 662–675

```
664 Вложенное определение — public JsonObject ToJsonObject()
672 Объявляет — public string Name
672 Фрагмент с неоднозначным синтаксисом — get
672 Операция — ;
672 Фрагмент с неоднозначным синтаксисом — set
672 Операция — ;
672 Записывает в  значение name
673 Объявляет — public int Damage
673 Фрагмент с неоднозначным синтаксисом — get
673 Операция — ;
673 Фрагмент с неоднозначным синтаксисом — set
673 Операция — ;
673 Записывает в  значение damage
674 Объявляет — public StatusEffect Effect
674 Фрагмент с неоднозначным синтаксисом — get
674 Операция — ;
674 Фрагмент с неоднозначным синтаксисом — set
674 Операция — ;
674 Записывает в  значение effect
```

<a id="sym-9976"></a>

## Run

Source/Programs/Shared/EpicGames.Core.Tests/JsonTracerTests.cs, строка 19 · method

```
Run()
```

AST · строки 19–30

```
21 Объявляет — JsonTracer tracer = new();
22 Область использования — using (IScope scope1 = tracer.BuildSpan("bogusOp1").StartActive())
25 Область использования — using (IScope scope2 = tracer.BuildSpan("bogusOp2").StartActive())
29 Вызывает Assert.AreEqual(2, tracer.GetFinishedSpans().Count)
```

<a id="sym-9977"></a>

## SpansWithTags

Source/Programs/Shared/EpicGames.Core.Tests/JsonTracerTests.cs, строка 33 · method

```
SpansWithTags()
```

AST · строки 33–47

```
35 Объявляет — JsonTracer tracer = new();
36 Область использования — using (IScope scope1 = tracer.BuildSpan("bogusOp1").WithTag("age", 94).StartActive())
39 Область использования — using (IScope scope2 = tracer.BuildSpan("bogusOp1").WithTag("foo", "bar").StartActive())
43 Объявляет — List<JsonTracerSpan> spans = tracer.GetFinishedSpans();
45 Вызывает Assert.AreEqual(2, spans.Count)
46 Вызывает Assert.AreEqual("bogusOp1", spans[0].OperationName)
```

<a id="sym-9978"></a>

## SerializeToJson

Source/Programs/Shared/EpicGames.Core.Tests/JsonTracerTests.cs, строка 50 · method

```
SerializeToJson()
```

AST · строки 50–77

```
52 Объявляет — JsonTracer tracer = new();
53 Область использования — using (IScope scope1 = tracer.BuildSpan("bogusOp1").WithTag("age", 94).WithTag("foo", "bar").StartActive())
56 Область использования — using (IScope scope2 = tracer.BuildSpan("bogusOp2").WithTag("Service", "myService").WithTag("Resource", "myResource").StartActive())
60 Объявляет — using StringWriter sw = new();
61 Объявляет — using JsonWriter jw = new(sw);
62 Вызывает tracer.GetFinishedSpansAsJson(jw)
63 Объявляет — byte[] data = Encoding.ASCII.GetBytes(sw.ToString());
65 Область использования — using (JsonDocument document = JsonDocument.Parse(data.AsMemory()))
67   Объявляет — JsonElement root = document.RootElement;
68   Объявляет — JsonElement spansElement = root.GetProperty("Spans");
69   Объявляет — List<JsonElement> spansList = [.. spansElement.EnumerateArray()];
70   Вызывает Console.WriteLine(spansList[0])
71   Вызывает Assert.AreEqual("bogusOp1", spansList[0].GetProperty("Name").GetString())
72   Вызывает Assert.IsNotNull(spansList[0].GetProperty("StartTime").GetDateTime())
73   Вызывает Assert.IsNotNull(spansList[0].GetProperty("FinishTime").GetDateTime())
74   Вызывает Assert.AreEqual("myService", spansList[1].GetProperty("Service").GetString())
75   Вызывает Assert.AreEqual("myResource", spansList[1].GetProperty("Resource").GetString())
```

<a id="sym-9979"></a>

## SpansWithParallelFor

Source/Programs/Shared/EpicGames.Core.Tests/JsonTracerTests.cs, строка 80 · method

```
SpansWithParallelFor()
```

AST · строки 80–97

```
82 Объявляет — JsonTracer tracer = new();
83 Область использования — using (IScope parentScope = tracer.BuildSpan("Parent").StartActive())
85   Вызывает Parallel.For(0, 100, index => { using (IScope childScope = tracer.BuildSpan("Child").StartActive()) { Assert.AreEqual(tracer.ActiveSpan, childScope.Span); Assert.AreEqual(((JsonTracerSpan)childScope.Span).ParentId, ((JsonTracerSpan)parentScope.Span).Context.SpanId); } Assert.AreEqual(tracer.ActiveSpan, parentScope.Span); })
94   Вызывает Assert.AreEqual(tracer.ActiveSpan, parentScope.Span)
96 Вызывает Assert.AreEqual(null, tracer.ActiveSpan)
```

<a id="sym-9980"></a>

## AsyncSpanTestAsync

Source/Programs/Shared/EpicGames.Core.Tests/JsonTracerTests.cs, строка 99 · method

```
AsyncSpanTestAsync(JsonTracer tracer, IScope parentScope)
```

AST · строки 99–120

```
101 Цикл — for (int index = 0; index < 100; index++)
103   Область использования — using (IScope asyncChildScope = tracer.BuildSpan("AsyncChild").StartActive())
105     Операция — await Task.Run(() => { using (IScope taskChildScope = tracer.BuildSpan("TaskChild").StartActive()) { Assert.AreEqual(tracer.ActiveSpan, taskChildScope.Span); Assert.AreEqual(((JsonTracerSpan)taskChildScope.Span).ParentId, ((JsonTracerSpan)asyncChildScope.Span).Context.SpanId); return true; } })
114     Вызывает Assert.AreEqual(tracer.ActiveSpan, asyncChildScope.Span)
115     Вызывает Assert.AreEqual(((JsonTracerSpan)asyncChildScope.Span).ParentId, ((JsonTracerSpan)parentScope.Span).Context.SpanId)
117   Вызывает Assert.AreEqual(tracer.ActiveSpan, parentScope.Span)
119 Возвращает true
```

<a id="sym-9981"></a>

## SpansWithAsync

Source/Programs/Shared/EpicGames.Core.Tests/JsonTracerTests.cs, строка 123 · method

```
SpansWithAsync()
```

AST · строки 123–134

```
125 Объявляет — JsonTracer tracer = new();
126 Область использования — using (IScope parentScope = tracer.BuildSpan("Parent").StartActive())
128   Вызывает Assert.AreEqual(tracer.ActiveSpan, parentScope.Span)
129   Вызывает AsyncSpanTestAsync(tracer, parentScope).Wait()
130   Вызывает Assert.AreEqual(tracer.ActiveSpan, parentScope.Span)
133 Вызывает Assert.AreEqual(null, tracer.ActiveSpan)
```

<a id="sym-9982"></a>

## ForEachAsyncSpanTestAsync

Source/Programs/Shared/EpicGames.Core.Tests/JsonTracerTests.cs, строка 136 · method

```
ForEachAsyncSpanTestAsync(JsonTracer tracer, IScope parentScope)
```

AST · строки 136–149

```
138 Объявляет — int[] values = [.. Enumerable.Range(0, 10000)];
139 Операция — await Parallel.ForEachAsync(values, new ParallelOptions { MaxDegreeOfParallelism = 10000 }, async (i, token) => { using (IScope childScope = tracer.BuildSpan("Child").StartActive()) { Assert.AreEqual(tracer.ActiveSpan, childScope.Span); Assert.AreEqual(((JsonTracerSpan)childScope.Span).ParentId, ((JsonTracerSpan)parentScope.Span).Context.SpanId); await Task.Delay(10, token); } Assert.AreEqual(tracer.ActiveSpan, parentScope.Span); })
```

<a id="sym-9983"></a>

## SpansWithParallelForEachAsync

Source/Programs/Shared/EpicGames.Core.Tests/JsonTracerTests.cs, строка 152 · method

```
SpansWithParallelForEachAsync()
```

AST · строки 152–163

```
154 Объявляет — JsonTracer tracer = new();
155 Область использования — using (IScope parentScope = tracer.BuildSpan("Parent").StartActive())
157   Вызывает Assert.AreEqual(tracer.ActiveSpan, parentScope.Span)
158   Вызывает ForEachAsyncSpanTestAsync(tracer, parentScope).Wait()
159   Вызывает Assert.AreEqual(tracer.ActiveSpan, parentScope.Span)
162 Вызывает Assert.AreEqual(null, tracer.ActiveSpan)
```

<a id="sym-9984"></a>

## TestAllMatchersAreTried

Source/Programs/Shared/EpicGames.Core.Tests/LogEventParserTests.cs, строка 18 · method

```
TestAllMatchersAreTried()
```

AST · строки 18–32

```
20 Объявляет — LoggerCapture capture = new();
21 Объявляет — TestMatcher highest = new(LogEventPriority.Highest, LogLevel.Critical);
22 Объявляет — TestMatcher lowest = new(LogEventPriority.Lowest, LogLevel.Debug);
24 Область использования — using (LogEventParser parser = new(capture))
26   Вызывает parser.AddMatchers([highest, lowest])
27   Вызывает parser.WriteLine(LineToLog)
30 Вызывает Assert.AreEqual(1, highest.MatchCalls)
31 Вызывает Assert.AreEqual(1, lowest.MatchCalls)
```

<a id="sym-9985"></a>

## TestHighestPriorityMatcherWins

Source/Programs/Shared/EpicGames.Core.Tests/LogEventParserTests.cs, строка 35 · method

```
TestHighestPriorityMatcherWins()
```

AST · строки 35–50

```
37 Объявляет — LoggerCapture capture = new();
38 Объявляет — TestMatcher highest = new(LogEventPriority.Highest, LogLevel.Critical);
39 Объявляет — TestMatcher lowest = new(LogEventPriority.Lowest, LogLevel.Debug);
41 Область использования — using (LogEventParser parser = new(capture))
43   Вызывает parser.AddMatchers([highest, lowest])
44   Вызывает parser.WriteLine(LineToLog)
47 Вызывает Assert.AreEqual(1, capture.Events.Count)
48 Вызывает Assert.AreEqual(LineToLog, capture.Events[0].Message)
49 Вызывает Assert.AreEqual(highest.Level, capture.Events[0].Level)
```

<a id="sym-9986"></a>

## TestTogglingOneMatcherOnce

Source/Programs/Shared/EpicGames.Core.Tests/LogEventParserTests.cs, строка 53 · method

```
TestTogglingOneMatcherOnce()
```

AST · строки 53–93

```
55 Объявляет — LoggerCapture capture = new();
56 Объявляет — TestMatcher highest = new(LogEventPriority.Highest, LogLevel.Critical);
57 Объявляет — TestMatcher lowest = new(LogEventPriority.Lowest, LogLevel.Debug);
59 Объявляет — using LogEventParser parser = new(capture);
60 Вызывает parser.AddMatchers([highest, lowest])
62 Вызывает parser.WriteLine(LineToLog)
64 Вызывает Assert.AreEqual(1, highest.MatchCalls)
65 Вызывает Assert.AreEqual(1, lowest.MatchCalls)
67 Вызывает parser.WriteLine("<-- logeventparser suspend highest -->")
68 Вызывает parser.WriteLine(LineToLog)
70 Вызывает CollectionAssert.AreEquivalent<ILogEventMatcher>(parser.EnabledMatchers, [lowest], ReferenceEqualityComparer.Instance)
72 Вызывает Assert.AreEqual(1, highest.MatchCalls)
73 Вызывает Assert.AreEqual(2, lowest.MatchCalls)
75 Вызывает Assert.AreEqual(2, capture.Events.Count)
77 Вызывает Assert.AreEqual(LineToLog, capture.Events[^1].Message)
79 Вызывает Assert.AreEqual(lowest.Level, capture.Events[^1].Level)
81 Вызывает parser.WriteLine("<-- logeventparser resume highest -->")
82 Вызывает parser.WriteLine(LineToLog)
85 Вызывает Assert.AreEqual(2, highest.MatchCalls)
86 Вызывает Assert.AreEqual(3, lowest.MatchCalls)
88 Вызывает Assert.AreEqual(3, capture.Events.Count)
90 Вызывает Assert.AreEqual(LineToLog, capture.Events[^1].Message)
92 Вызывает Assert.AreEqual(highest.Level, capture.Events[^1].Level)
```

<a id="sym-9987"></a>

## TestTogglingAllMatchersIndividuallyOnce

Source/Programs/Shared/EpicGames.Core.Tests/LogEventParserTests.cs, строка 96 · method

```
TestTogglingAllMatchersIndividuallyOnce()
```

AST · строки 96–118

```
98 Объявляет — LoggerCapture capture = new();
99 Объявляет — TestMatcher highest = new(LogEventPriority.Highest, LogLevel.Critical);
100 Объявляет — TestMatcher lowest = new(LogEventPriority.Lowest, LogLevel.Debug);
102 Объявляет — using LogEventParser parser = new(capture);
103 Вызывает parser.AddMatchers([highest, lowest])
105 Вызывает parser.WriteLine("<-- logeventparser suspend highest -->")
106 Вызывает parser.WriteLine("<-- logeventparser suspend lowest -->")
107 Вызывает parser.WriteLine(LineToLog)
109 Вызывает Assert.AreEqual(0, parser.EnabledMatchers.Count())
111 Вызывает Assert.AreEqual(0, highest.MatchCalls)
112 Вызывает Assert.AreEqual(0, lowest.MatchCalls)
115 Вызывает Assert.AreEqual(1, capture.Events.Count)
117 Вызывает Assert.AreEqual(new EventId(0), capture.Events[0].Id)
```

<a id="sym-9988"></a>

## TestTogglingAllWildcardAndReenablingOneMatcher

Source/Programs/Shared/EpicGames.Core.Tests/LogEventParserTests.cs, строка 121 · method

```
TestTogglingAllWildcardAndReenablingOneMatcher()
```

AST · строки 121–152

```
123 Объявляет — LoggerCapture capture = new();
124 Объявляет — TestMatcher highest = new(LogEventPriority.Highest, LogLevel.Critical);
125 Объявляет — TestMatcher lowest = new(LogEventPriority.Lowest, LogLevel.Debug);
127 Объявляет — using LogEventParser parser = new(capture);
128 Вызывает parser.AddMatchers([highest, lowest])
130 Вызывает parser.WriteLine("<-- logeventparser suspend * -->")
131 Вызывает parser.WriteLine(LineToLog)
134 Вызывает Assert.AreEqual(0, highest.MatchCalls)
135 Вызывает Assert.AreEqual(0, lowest.MatchCalls)
138 Вызывает Assert.AreEqual(1, capture.Events.Count)
140 Вызывает Assert.AreEqual(new EventId(0), capture.Events[0].Id)
142 Вызывает parser.WriteLine("<-- logeventparser resume lowest -->")
143 Вызывает parser.WriteLine(LineToLog)
146 Вызывает Assert.AreEqual(0, highest.MatchCalls)
147 Вызывает Assert.AreEqual(1, lowest.MatchCalls)
149 Вызывает Assert.AreEqual(LineToLog, capture.Events[^1].Message)
151 Вызывает Assert.AreEqual(lowest.Level, capture.Events[^1].Level)
```

<a id="sym-9989"></a>

## TestPoppingUndoesToggles

Source/Programs/Shared/EpicGames.Core.Tests/LogEventParserTests.cs, строка 155 · method

```
TestPoppingUndoesToggles()
```

AST · строки 155–179

```
157 Объявляет — LoggerCapture capture = new();
158 Объявляет — TestMatcher highest = new(LogEventPriority.Highest, LogLevel.Critical);
159 Объявляет — TestMatcher lowest = new(LogEventPriority.Lowest, LogLevel.Debug);
161 Объявляет — using LogEventParser parser = new(capture);
162 Вызывает parser.AddMatchers([highest, lowest])
164 Вызывает parser.WriteLine("<-- logeventparser suspend * -->")
165 Вызывает parser.WriteLine("<-- logeventparser resume lowest -->")
166 Вызывает parser.WriteLine("<-- logeventparser pop -->")
167 Вызывает parser.WriteLine(LineToLog)
170 Вызывает Assert.AreEqual(0, highest.MatchCalls)
171 Вызывает Assert.AreEqual(0, lowest.MatchCalls)
173 Вызывает parser.WriteLine("<-- logeventparser pop -->")
174 Вызывает parser.WriteLine(LineToLog)
177 Вызывает Assert.AreEqual(1, highest.MatchCalls)
178 Вызывает Assert.AreEqual(1, lowest.MatchCalls)
```

<a id="sym-9990"></a>

## TestLayersStackCorrectly

Source/Programs/Shared/EpicGames.Core.Tests/LogEventParserTests.cs, строка 182 · method

```
TestLayersStackCorrectly()
```

AST · строки 182–214

```
184 Объявляет — LoggerCapture capture = new();
185 Объявляет — TestMatcher highest = new(LogEventPriority.Highest, LogLevel.Critical);
186 Объявляет — TestMatcher lowest = new(LogEventPriority.Lowest, LogLevel.Debug);
188 Объявляет — using LogEventParser parser = new(capture);
189 Вызывает parser.AddMatchers([highest, lowest])
191 Вызывает parser.WriteLine("<-- logeventparser suspend * -->")
192 Вызывает parser.WriteLine("<-- logeventparser suspend * -->")
193 Вызывает parser.WriteLine("<-- logeventparser resume lowest -->")
194 Вызывает parser.WriteLine(LineToLog)
197 Вызывает Assert.AreEqual(0, highest.MatchCalls)
198 Вызывает Assert.AreEqual(0, lowest.MatchCalls)
200 Вызывает parser.WriteLine("<-- logeventparser pop -->")
201 Вызывает parser.WriteLine("<-- logeventparser pop -->")
202 Вызывает parser.WriteLine(LineToLog)
205 Вызывает Assert.AreEqual(0, highest.MatchCalls)
206 Вызывает Assert.AreEqual(0, lowest.MatchCalls)
208 Вызывает parser.WriteLine("<-- logeventparser pop -->")
209 Вызывает parser.WriteLine(LineToLog)
212 Вызывает Assert.AreEqual(1, highest.MatchCalls)
213 Вызывает Assert.AreEqual(1, lowest.MatchCalls)
```

<a id="sym-9991"></a>

## TestAllowsEnablingBeforeDisabling

Source/Programs/Shared/EpicGames.Core.Tests/LogEventParserTests.cs, строка 217 · method

```
TestAllowsEnablingBeforeDisabling()
```

AST · строки 217–240

```
219 Объявляет — LoggerCapture capture = new();
220 Объявляет — TestMatcher highest = new(LogEventPriority.Highest, LogLevel.Critical);
221 Объявляет — TestMatcher lowest = new(LogEventPriority.Lowest, LogLevel.Debug);
223 Объявляет — using LogEventParser parser = new(capture);
224 Вызывает parser.AddMatchers([highest, lowest])
226 Вызывает parser.WriteLine("<-- logeventparser resume lowest -->")
227 Вызывает parser.WriteLine("<-- logeventparser suspend * -->")
228 Вызывает parser.WriteLine(LineToLog)
231 Вызывает Assert.AreEqual(0, highest.MatchCalls)
232 Вызывает Assert.AreEqual(1, lowest.MatchCalls)
234 Вызывает parser.WriteLine("<-- logeventparser pop -->")
235 Вызывает parser.WriteLine(LineToLog)
238 Вызывает Assert.AreEqual(1, highest.MatchCalls)
239 Вызывает Assert.AreEqual(2, lowest.MatchCalls)
```

<a id="sym-9992"></a>

## TestMismatchedLayerNamesWarns

Source/Programs/Shared/EpicGames.Core.Tests/LogEventParserTests.cs, строка 243 · method

```
TestMismatchedLayerNamesWarns()
```

AST · строки 243–275

```
245 Объявляет — LoggerCapture capture = new();
246 Объявляет — TestMatcher highest = new(LogEventPriority.Highest, LogLevel.Critical);
247 Объявляет — TestMatcher lowest = new(LogEventPriority.Lowest, LogLevel.Debug);
249 Объявляет — using LogEventParser parser = new(capture);
250 Вызывает parser.AddMatchers([highest, lowest])
252 Вызывает parser.WriteLine("<-- logeventparser layer=thing1 suspend * -->")
253 Вызывает parser.WriteLine("<-- logeventparser layer=thing2 suspend * -->")
254 Вызывает parser.WriteLine("<-- logeventparser layer=thing1 pop -->")
257 Вызывает Assert.AreEqual(0, highest.MatchCalls)
258 Вызывает Assert.AreEqual(0, lowest.MatchCalls)
261 Вызывает Assert.AreEqual(1, capture.Events.Count)
262 Вызывает Assert.AreEqual("[LogEventParser] Given layer 'thing1' is not the same as last pushed layer 'thing2', please check your logic.", capture.Events[^1].Message)
263 Вызывает Assert.AreEqual(LogLevel.Warning, capture.Events[^1].Level)
265 Вызывает parser.WriteLine("<-- logeventparser pop -->")
268 Вызывает Assert.AreEqual(1, capture.Events.Count)
270 Вызывает parser.WriteLine(LineToLog)
273 Вызывает Assert.AreEqual(1, highest.MatchCalls)
274 Вызывает Assert.AreEqual(1, lowest.MatchCalls)
```

<a id="sym-9993"></a>

## TestHangingLines

Source/Programs/Shared/EpicGames.Core.Tests/LogEventParserTests.cs, строка 278 · method

```
TestHangingLines()
```

AST · строки 278–336

```
280 Объявляет — LoggerCapture capture = new();
281 Объявляет — TestHangingLinesMatcher highest = new(LogEventPriority.Highest, LogLevel.Critical);
282 Объявляет — TestMatcher lowest = new(LogEventPriority.Lowest, LogLevel.Debug, 3);
284 Объявляет — using LogEventParser parser = new(capture);
285 Вызывает parser.AddMatchers([highest, lowest])
287 Вызывает parser.WriteLine(LineToLog)
288 Вызывает Assert.AreEqual(1, highest.MatchCalls)
289 Вызывает Assert.AreEqual(1, lowest.MatchCalls)
291 Вызывает Assert.AreEqual(0, capture.Events.Count)
293 Вызывает parser.WriteLine("\t" + LineToLog)
294 Вызывает Assert.AreEqual(2, highest.MatchCalls)
295 Вызывает Assert.AreEqual(2, lowest.MatchCalls)
297 Вызывает Assert.AreEqual(0, capture.Events.Count)
299 Вызывает parser.WriteLine("\t" + LineToLog)
300 Вызывает Assert.AreEqual(3, highest.MatchCalls)
301 Вызывает Assert.AreEqual(3, lowest.MatchCalls)
303 Вызывает Assert.AreEqual(3, capture.Events.Count)
305 Вызывает parser.WriteLine("\t" + LineToLog)
306 Вызывает Assert.AreEqual(4, highest.MatchCalls)
308 Вызывает Assert.AreEqual(3, lowest.MatchCalls)
310 Вызывает Assert.AreEqual(4, capture.Events.Count)
312 Вызывает parser.WriteLine(LineToLog)
314 Вызывает Assert.AreEqual(6, highest.MatchCalls)
315 Вызывает Assert.AreEqual(4, lowest.MatchCalls)
317 Вызывает Assert.AreEqual(4, capture.Events.Count)
319 Вызывает parser.WriteLine(LineToLog)
320 Вызывает Assert.AreEqual(7, highest.MatchCalls)
321 Вызывает Assert.AreEqual(5, lowest.MatchCalls)
323 Вызывает Assert.AreEqual(4, capture.Events.Count)
325 Вызывает parser.WriteLine(LineToLog)
326 Вызывает Assert.AreEqual(9, highest.MatchCalls)
327 Вызывает Assert.AreEqual(7, lowest.MatchCalls)
329 Вызывает Assert.AreEqual(5, capture.Events.Count)
331 Вызывает parser.Flush()
332 Вызывает Assert.AreEqual(11, highest.MatchCalls)
333 Вызывает Assert.AreEqual(9, lowest.MatchCalls)
335 Вызывает Assert.AreEqual(7, capture.Events.Count)
```

<a id="sym-9994"></a>

## TestDiscoverIgnorePatternFiles_EngineDir

Source/Programs/Shared/EpicGames.Core.Tests/LogEventParserTests.cs, строка 341 · method

```
TestDiscoverIgnorePatternFiles_EngineDir()
```

AST · строки 341–350

```
343 Объявляет — using TempWorkspace workspace = new();
344 Вызывает workspace.CreatePatternFile("Engine/Build/Horde/IgnorePatterns.txt", ".*test.*")
346 Объявляет — List<FileReference> files = LogEventParser.DiscoverIgnorePatternFiles(workspace.Dir);
348 Вызывает Assert.AreEqual(1, files.Count)
349 Вызывает Assert.IsTrue(files[0].FullName.Contains("Engine", StringComparison.Ordinal))
```

<a id="sym-9995"></a>

## TestDiscoverIgnorePatternFiles_ProjectDir

Source/Programs/Shared/EpicGames.Core.Tests/LogEventParserTests.cs, строка 353 · method

```
TestDiscoverIgnorePatternFiles_ProjectDir()
```

AST · строки 353–364

```
355 Объявляет — using TempWorkspace workspace = new();
356 Вызывает workspace.CreatePatternFile("Engine/Build/Horde/IgnorePatterns.txt", ".*engine.*")
357 Вызывает workspace.CreatePatternFile("MyGame/Build/Horde/IgnorePatterns.txt", ".*game.*")
359 Объявляет — List<FileReference> files = LogEventParser.DiscoverIgnorePatternFiles(workspace.Dir);
361 Вызывает Assert.AreEqual(2, files.Count)
362 Вызывает Assert.IsTrue(files.Any(f => f.FullName.Contains("Engine", StringComparison.Ordinal)))
363 Вызывает Assert.IsTrue(files.Any(f => f.FullName.Contains("MyGame", StringComparison.Ordinal)))
```

<a id="sym-9996"></a>

## TestDiscoverIgnorePatternFiles_RestrictedAndPlatforms

Source/Programs/Shared/EpicGames.Core.Tests/LogEventParserTests.cs, строка 367 · method

```
TestDiscoverIgnorePatternFiles_RestrictedAndPlatforms()
```

AST · строки 367–380

```
369 Объявляет — using TempWorkspace workspace = new();
370 Вызывает workspace.CreatePatternFile("Engine/Build/Horde/IgnorePatterns.txt", ".*engine.*")
371 Вызывает workspace.CreatePatternFile("Engine/Restricted/ConsoleX/Build/Horde/IgnorePatterns.txt", ".*consolex.*")
372 Вызывает workspace.CreatePatternFile("MyGame/Platforms/PS5/Build/Horde/IgnorePatterns.txt", ".*ps5.*")
374 Объявляет — List<FileReference> files = LogEventParser.DiscoverIgnorePatternFiles(workspace.Dir);
376 Вызывает Assert.AreEqual(3, files.Count)
377 Вызывает Assert.IsTrue(files.Any(f => f.FullName.Contains(Path.Combine("Engine", "Build"), StringComparison.Ordinal)))
378 Вызывает Assert.IsTrue(files.Any(f => f.FullName.Contains("ConsoleX", StringComparison.Ordinal)))
379 Вызывает Assert.IsTrue(files.Any(f => f.FullName.Contains("PS5", StringComparison.Ordinal)))
```

<a id="sym-9997"></a>

## TestDiscoverIgnorePatternFiles_ProjectRestrictedSubdirs

Source/Programs/Shared/EpicGames.Core.Tests/LogEventParserTests.cs, строка 383 · method

```
TestDiscoverIgnorePatternFiles_ProjectRestrictedSubdirs()
```

AST · строки 383–396

```
385 Объявляет — using TempWorkspace workspace = new();
386 Вызывает workspace.CreatePatternFile("MyGame/Build/Horde/IgnorePatterns.txt", ".*game.*")
387 Вызывает workspace.CreatePatternFile("MyGame/Restricted/Internal/Build/Horde/IgnorePatterns.txt", ".*internal.*")
388 Вызывает workspace.CreatePatternFile("MyGame/Platforms/Switch/Build/Horde/IgnorePatterns.txt", ".*switch.*")
390 Объявляет — List<FileReference> files = LogEventParser.DiscoverIgnorePatternFiles(workspace.Dir);
392 Вызывает Assert.AreEqual(3, files.Count)
393 Вызывает Assert.IsTrue(files.Any(f => f.FullName.Contains(Path.Combine("MyGame", "Build"), StringComparison.Ordinal)))
394 Вызывает Assert.IsTrue(files.Any(f => f.FullName.Contains("Internal", StringComparison.Ordinal)))
395 Вызывает Assert.IsTrue(files.Any(f => f.FullName.Contains("Switch", StringComparison.Ordinal)))
```

<a id="sym-9998"></a>

## TestDiscoverIgnorePatternFiles_EmptyWorkspace

Source/Programs/Shared/EpicGames.Core.Tests/LogEventParserTests.cs, строка 399 · method

```
TestDiscoverIgnorePatternFiles_EmptyWorkspace()
```

AST · строки 399–406

```
401 Объявляет — using TempWorkspace workspace = new();
403 Объявляет — List<FileReference> files = LogEventParser.DiscoverIgnorePatternFiles(workspace.Dir);
405 Вызывает Assert.AreEqual(0, files.Count)
```

<a id="sym-9999"></a>

## TestDiscoverIgnorePatternFiles_EngineDirNotDuplicated

Source/Programs/Shared/EpicGames.Core.Tests/LogEventParserTests.cs, строка 409 · method

```
TestDiscoverIgnorePatternFiles_EngineDirNotDuplicated()
```

AST · строки 409–419

```
411 Объявляет — using TempWorkspace workspace = new();
412 Вызывает workspace.CreatePatternFile("Engine/Build/Horde/IgnorePatterns.txt", ".*test.*")
414 Объявляет — List<FileReference> files = LogEventParser.DiscoverIgnorePatternFiles(workspace.Dir);
417 Объявляет — int engineCount = files.Count(f => f.FullName.Contains(Path.Combine("Engine", "Build", "Horde", "IgnorePatterns.txt"), StringComparison.Ordinal));
418 Вызывает Assert.AreEqual(1, engineCount)
```

<a id="sym-10000"></a>

## TestDiscoverIgnorePatternFiles_CustomEnginePath

Source/Programs/Shared/EpicGames.Core.Tests/LogEventParserTests.cs, строка 422 · method

```
TestDiscoverIgnorePatternFiles_CustomEnginePath()
```

AST · строки 422–434

```
424 Объявляет — using TempWorkspace workspace = new();
425 Вызывает workspace.CreatePatternFile("CustomEngine/Build/Horde/IgnorePatterns.txt", ".*custom.*")
426 Вызывает workspace.CreatePatternFile("Engine/Build/Horde/IgnorePatterns.txt", ".*default.*")
428 Объявляет — List<FileReference> files = LogEventParser.DiscoverIgnorePatternFiles(workspace.Dir, "CustomEngine");
431 Вызывает Assert.AreEqual(2, files.Count)
432 Вызывает Assert.IsTrue(files.Any(f => f.FullName.Contains("CustomEngine", StringComparison.Ordinal)))
433 Вызывает Assert.IsTrue(files.Any(f => f.FullName.Contains(Path.Combine("Engine", "Build"), StringComparison.Ordinal)))
```

