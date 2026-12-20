# Записи 13001–14000

[По модулям](README.md) · [Предыдущий том](symbols-0013.md) · [Следующий том](symbols-0015.md)

<a id="sym-13001"></a>

## CreateHttpClient

Source/Programs/Shared/EpicGames.Horde/HordeClient.cs, строка 205 · method

```
CreateHttpClient()
```

AST · строки 205–206

```
206 Результат выражения — new(CreateAuthenticatedHttpClient())
```

<a id="sym-13002"></a>

## CreateComputeClient

Source/Programs/Shared/EpicGames.Horde/HordeClient.cs, строка 209 · method

```
CreateComputeClient()
```

AST · строки 209–222

```
211 Объявляет — string? sessionId = null;
212 Объявляет — string? jobId = Environment.GetEnvironmentVariable("UE_HORDE_JOBID");
213 Объявляет — string? batchId = Environment.GetEnvironmentVariable("UE_HORDE_BATCHID");
214 Объявляет — string? stepId = Environment.GetEnvironmentVariable("UE_HORDE_STEPID");
216 Если jobId != null && batchId != null && stepId != null
218   Записывает в sessionId значение $"{jobId}-{batchId}-{stepId}"
221 Возвращает new ServerComputeClient(CreateAuthenticatedHttpClient(), sessionId, _loggerFactory.CreateLogger<ServerComputeClient>())
```

<a id="sym-13003"></a>

## GetStorageNamespace

Source/Programs/Shared/EpicGames.Horde/HordeClient.cs, строка 225 · method

```
GetStorageNamespace(string basePath, string? accessToken = null)
```

AST · строки 225–249

```
227 Вложенное определение — HttpClient CreateClient()
245 Вложенное определение — static HttpClient CreateUploadRedirectClient() => new(HttpMessageHandlers.CreateDefaultHandler());
247 Объявляет — HttpStorageBackend httpStorageBackend = new(basePath, CreateClient, CreateUploadRedirectClient, _loggerFactory.CreateLogger<HttpStorageBackend>());
248 Возвращает new BundleStorageNamespace(httpStorageBackend, _bundleCache, _hordeOptions.Bundle, _loggerFactory.CreateLogger<BundleStorageNamespace>())
```

<a id="sym-13004"></a>

## CreateServerLogger

Source/Programs/Shared/EpicGames.Horde/HordeClient.cs, строка 252 · method

```
CreateServerLogger(LogId logId, LogLevel minimumLevel = LogLevel.Information)
```

AST · строки 252–253

```
253 Результат выражения — new ServerLogger(this, logId, minimumLevel, _logger)
```

<a id="sym-13005"></a>

## CreateAuthenticatedHttpClient

Source/Programs/Shared/EpicGames.Horde/HordeClient.cs, строка 258 · method

```
CreateAuthenticatedHttpClient()
```

Явное объявление · строки 258–258

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-13006"></a>

## CreateUnauthenticatedHttpClient

Source/Programs/Shared/EpicGames.Horde/HordeClient.cs, строка 263 · method

```
CreateUnauthenticatedHttpClient()
```

Явное объявление · строки 263–263

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-13007"></a>

## HordeClientWithStaticCredentials

Source/Programs/Shared/EpicGames.Horde/HordeClient.cs, строка 277 · method

```
HordeClientWithStaticCredentials(Uri serverUrl, string? accessToken, IHordeHttpMessageHandler httpMessageHandler, BundleCache bundleCache, IOptionsSnapshot<HordeOptions> hordeOptions, ILoggerFactory loggerFactory)
```

Границы Ctags · строки 277–282

```
280 Записывает в _accessToken значение accessToken
281 Записывает в _httpMessageHandler значение httpMessageHandler
```

<a id="sym-13008"></a>

## DisposeAsync

Source/Programs/Shared/EpicGames.Horde/HordeClient.cs, строка 285 · method

```
DisposeAsync()
```

AST · строки 285–288

```
287 Операция — await base.DisposeAsync()
```

<a id="sym-13009"></a>

## LoginAsync

Source/Programs/Shared/EpicGames.Horde/HordeClient.cs, строка 291 · method

```
LoginAsync(bool allowLogin, CancellationToken cancellationToken)
```

AST · строки 291–299

```
293 Область использования — using (HttpClient httpClient = CreateAuthenticatedHttpClient())
295   Объявляет — using HttpRequestMessage request = new(HttpMethod.Get, "api/v1/dashboard/challenge");
296   Объявляет — using HttpResponseMessage response = await httpClient.SendAsync(request, cancellationToken);
297   Возвращает response.IsSuccessStatusCode
```

<a id="sym-13010"></a>

## HasValidAccessToken

Source/Programs/Shared/EpicGames.Horde/HordeClient.cs, строка 302 · method

```
HasValidAccessToken()
```

AST · строки 302–303

```
303 Результат выражения — true
```

<a id="sym-13011"></a>

## GetAccessTokenAsync

Source/Programs/Shared/EpicGames.Horde/HordeClient.cs, строка 306 · method

```
GetAccessTokenAsync(bool interactive, CancellationToken cancellationToken)
```

AST · строки 306–307

```
307 Результат выражения — Task.FromResult(_accessToken)
```

<a id="sym-13012"></a>

## CreateAuthenticatedHttpClient

Source/Programs/Shared/EpicGames.Horde/HordeClient.cs, строка 310 · method

```
CreateAuthenticatedHttpClient()
```

AST · строки 310–319

```
312 Объявляет — HttpClient httpClient = new(_httpMessageHandler.Instance, false);
313 Записывает в httpClient.BaseAddress значение ServerUrl
314 Если !String.IsNullOrEmpty(_accessToken)
316   Записывает в httpClient.DefaultRequestHeaders.Authorization значение new AuthenticationHeaderValue("Bearer", _accessToken)
318 Возвращает httpClient
```

<a id="sym-13013"></a>

## CreateUnauthenticatedHttpClient

Source/Programs/Shared/EpicGames.Horde/HordeClient.cs, строка 322 · method

```
CreateUnauthenticatedHttpClient()
```

AST · строки 322–327

```
324 Объявляет — HttpClient httpClient = new(_httpMessageHandler.Instance, false);
325 Записывает в httpClient.BaseAddress значение ServerUrl
326 Возвращает httpClient
```

<a id="sym-13014"></a>

## HordeClientWithDynamicCredentials

Source/Programs/Shared/EpicGames.Horde/HordeClient.cs, строка 349 · method

```
HordeClientWithDynamicCredentials(Uri serverUrl, BundleCache bundleCache, IHordeHttpMessageHandler baseHttpMessageHandler, IOptionsSnapshot<HordeOptions> hordeOptions, ILoggerFactory loggerFactory)
```

Границы Ctags · строки 349–365

```
352 Записывает в _baseHttpMessageHandler значение baseHttpMessageHandler
354 Записывает в _tokenStore значение TokenStoreFactory.CreateTokenStore(loggerFactory)
355 Записывает в _hordeAuthConfigProvider значение new HordeAuthConfigProvider(_baseHttpMessageHandler.Instance, serverUrl, loggerFactory.CreateLogger<HordeAuthConfigProvider>())
357 Объявляет — IOidcTokenManager oidcTokenManager = new HordeOidcTokenManager(_hordeAuthConfigProvider, _tokenStore, loggerFactory.CreateLogger<HordeOidcTokenManager>(), loggerFactory);
358 Объявляет — IStaticAccessTokenProvider staticAccessTokenProvider = new HordeStaticAccessTokenProvider(hordeOptions);
359 Объявляет — HttpOidcAuthHandlerConfig httpOidcAuthHandlerConfig = HordeOptionsToIHttpOidcAuthHandlerConfig(hordeOptions.Value);
360 Объявляет — IClock clock = new DefaultClock();
361 Записывает в _authHandlerState значение new OidcAuthState(oidcTokenManager, staticAccessTokenProvider, clock, _hordeAuthConfigProvider, loggerFactory.CreateLogger<OidcAuthState>())
362 Записывает в _authHttpMessageHandler значение new HttpOidcAuthHandler(_baseHttpMessageHandler.Instance, _authHandlerState, httpOidcAuthHandlerConfig, loggerFactory.CreateLogger<HttpOidcAuthHandler>())
364 Обновляет _authHandlerState.OnStateChanged операцией += с NotifyAuthStateChanged
```

<a id="sym-13015"></a>

## DisposeAsync

Source/Programs/Shared/EpicGames.Horde/HordeClient.cs, строка 368 · method

```
DisposeAsync()
```

AST · строки 368–376

```
370 Обновляет _authHandlerState.OnStateChanged операцией -= с NotifyAuthStateChanged
372 Операция — await _authHandlerState.DisposeAsync()
373 Вызывает _hordeAuthConfigProvider.Dispose()
374 Вызывает _tokenStore.Dispose()
375 Операция — await base.DisposeAsync()
```

<a id="sym-13016"></a>

## LoginAsync

Source/Programs/Shared/EpicGames.Horde/HordeClient.cs, строка 379 · method

```
LoginAsync(bool allowLogin, CancellationToken cancellationToken)
```

AST · строки 379–393

```
382 Вызывает _authHandlerState.Reset()
385 Область использования — using (HttpClient httpClient = CreateAuthenticatedHttpClient())
387   Объявляет — using HttpRequestMessage request = new(HttpMethod.Get, "api/v1/dashboard/challenge");
388   Вызывает request.Options.Set(s_allowInteractiveLogin, allowLogin)
390   Объявляет — using HttpResponseMessage response = await httpClient.SendAsync(request, cancellationToken);
391   Возвращает response.IsSuccessStatusCode
```

<a id="sym-13017"></a>

## HasValidAccessToken

Source/Programs/Shared/EpicGames.Horde/HordeClient.cs, строка 396 · method

```
HasValidAccessToken()
```

AST · строки 396–406

```
398 Защищённый блок — try
400   Возвращает _authHandlerState.IsLoggedIn
402   Обработчик исключения — catch
404     Возвращает false
```

<a id="sym-13018"></a>

## GetAccessTokenAsync

Source/Programs/Shared/EpicGames.Horde/HordeClient.cs, строка 409 · method

```
GetAccessTokenAsync(bool interactive, CancellationToken cancellationToken)
```

AST · строки 409–410

```
410 Результат выражения — _authHandlerState.GetAccessTokenAsync(interactive, cancellationToken)
```

<a id="sym-13019"></a>

## CreateAuthenticatedHttpClient

Source/Programs/Shared/EpicGames.Horde/HordeClient.cs, строка 413 · method

```
CreateAuthenticatedHttpClient()
```

AST · строки 413–418

```
415 Объявляет — HttpClient httpClient = new(_authHttpMessageHandler, false);
416 Записывает в httpClient.BaseAddress значение ServerUrl
417 Возвращает httpClient
```

<a id="sym-13020"></a>

## CreateUnauthenticatedHttpClient

Source/Programs/Shared/EpicGames.Horde/HordeClient.cs, строка 421 · method

```
CreateUnauthenticatedHttpClient()
```

AST · строки 421–426

```
423 Объявляет — HttpClient httpClient = new(_baseHttpMessageHandler.Instance, false);
424 Записывает в httpClient.BaseAddress значение ServerUrl
425 Возвращает httpClient
```

<a id="sym-13021"></a>

## HordeClientFactory

Source/Programs/Shared/EpicGames.Horde/HordeClient.cs, строка 445 · method

```
HordeClientFactory(BundleCache bundleCache, IHordeHttpMessageHandler httpMessageHandler, IOptionsSnapshot<HordeOptions> hordeOptions, ILoggerFactory loggerFactory)
```

Границы Ctags · строки 445–451

```
447 Записывает в _bundleCache значение bundleCache
448 Записывает в _httpMessageHandler значение httpMessageHandler
449 Записывает в _hordeOptions значение hordeOptions
450 Записывает в _loggerFactory значение loggerFactory
```

<a id="sym-13022"></a>

## GetDefaultServerUrl

Source/Programs/Shared/EpicGames.Horde/HordeClient.cs, строка 453 · method

```
GetDefaultServerUrl()
```

AST · строки 453–461

```
455 Объявляет — Uri? serverUrl = _hordeOptions.Value.GetServerUrlOrDefault();
456 Если serverUrl == null
458   Выбрасывает исключение — throw new Exception("No Horde server is configured, or can be detected from the environment. Consider specifying a URL when calling AddHordeHttpClient().");
460 Возвращает serverUrl
```

<a id="sym-13023"></a>

## AddHorde

Source/Programs/Shared/EpicGames.Horde/HordeExtensions.cs, строка 23 · method

```
AddHorde(this IServiceCollection serviceCollection)
```

AST · строки 23–43

```
25 Вложенное определение — static StorageBackendCache CreateBackendCache(IServiceProvider serviceProvider)
32 Вызывает serviceCollection.AddLogging()
34 Вызывает serviceCollection.AddHttpClient()
35 Вызывает serviceCollection.AddHttpClient(HordeHttpClient.StorageHttpClientName).AddPolicyHandler(HordeHttpMessageHandler.CreateDefaultTransientErrorPolicy())
36 Вызывает serviceCollection.AddSingleton<BundleCache>(sp => new BundleCache(sp.GetRequiredService<IOptions<HordeOptions>>().Value.BundleCache))
37 Вызывает serviceCollection.AddSingleton<StorageBackendCache>(CreateBackendCache)
38 Вызывает serviceCollection.AddSingleton<HttpStorageBackendFactory>()
39 Вызывает serviceCollection.AddSingleton<HttpStorageClient>()
40 Вызывает serviceCollection.AddSingleton<IHordeHttpMessageHandler, HordeHttpMessageHandler>()
41 Вызывает serviceCollection.AddSingleton<IHordeClient>(sp => sp.GetRequiredService<HordeClientFactory>().Create())
42 Вызывает serviceCollection.AddSingleton<HordeClientFactory>()
```

<a id="sym-13024"></a>

## AddHorde

Source/Programs/Shared/EpicGames.Horde/HordeExtensions.cs, строка 50 · method

```
AddHorde(this IServiceCollection serviceCollection, Action<HordeOptions> configureHorde)
```

AST · строки 50–54

```
52 Вызывает serviceCollection.Configure(configureHorde)
53 Вызывает AddHorde(serviceCollection)
```

<a id="sym-13025"></a>

## HordeHttpClient

Source/Programs/Shared/EpicGames.Horde/HordeHttpClient.cs, строка 99 · method

```
HordeHttpClient(HttpClient httpClient)
```

Границы Ctags · строки 99–102

```
101 Записывает в _httpClient значение httpClient
```

<a id="sym-13026"></a>

## Dispose

Source/Programs/Shared/EpicGames.Horde/HordeHttpClient.cs, строка 105 · method

```
Dispose()
```

AST · строки 105–108

```
107 Вызывает _httpClient.Dispose()
```

<a id="sym-13027"></a>

## CheckConnectionAsync

Source/Programs/Shared/EpicGames.Horde/HordeHttpClient.cs, строка 121 · method

```
CheckConnectionAsync(CancellationToken cancellationToken = default)
```

AST · строки 121–126

```
123 Объявляет — HttpResponseMessage response = await _httpClient.GetAsync("account", cancellationToken);
125 Возвращает response.IsSuccessStatusCode
```

<a id="sym-13028"></a>

## GetAgentAsync

Source/Programs/Shared/EpicGames.Horde/HordeHttpClient.cs, строка 154 · method

```
GetAgentAsync(AgentId agentId, CancellationToken cancellationToken = default)
```

AST · строки 154–157

```
156 Возвращает GetAsync<GetAgentResponse>(_httpClient, $"api/v1/agents/{agentId}", cancellationToken)
```

<a id="sym-13029"></a>

## CreateArtifactAsync

Source/Programs/Shared/EpicGames.Horde/HordeHttpClient.cs, строка 222 · method

```
CreateArtifactAsync(ArtifactName name, ArtifactType type, string? description, StreamId streamId, CommitId commitId, IEnumerable<string>? keys = null, IEnumerable<string>? metadata = null, CancellationToken cancellationToken = default)
```

AST · строки 222–225

```
224 Возвращает PostAsync<CreateArtifactResponse, CreateArtifactRequest>(_httpClient, $"api/v2/artifacts", new CreateArtifactRequest(name, type, description, streamId, keys?.ToList() ?? [], metadata?.ToList() ?? []) { CommitId = commitId }, cancellationToken)
```

<a id="sym-13030"></a>

## DeleteArtifactAsync

Source/Programs/Shared/EpicGames.Horde/HordeHttpClient.cs, строка 232 · method

```
DeleteArtifactAsync(ArtifactId id, CancellationToken cancellationToken = default)
```

AST · строки 232–235

```
234 Операция — await DeleteAsync(_httpClient, $"api/v2/artifacts/{id}", cancellationToken)
```

<a id="sym-13031"></a>

## GetArtifactAsync

Source/Programs/Shared/EpicGames.Horde/HordeHttpClient.cs, строка 242 · method

```
GetArtifactAsync(ArtifactId id, CancellationToken cancellationToken = default)
```

AST · строки 242–245

```
244 Возвращает GetAsync<GetArtifactResponse>(_httpClient, $"api/v2/artifacts/{id}", cancellationToken)
```

<a id="sym-13032"></a>

## GetArtifactZipAsync

Source/Programs/Shared/EpicGames.Horde/HordeHttpClient.cs, строка 252 · method

```
GetArtifactZipAsync(ArtifactId id, CancellationToken cancellationToken = default)
```

AST · строки 252–255

```
254 Возвращает await _httpClient.GetStreamAsync($"api/v2/artifacts/{id}/zip", cancellationToken)
```

<a id="sym-13033"></a>

## CreateDashbordPreviewAsync

Source/Programs/Shared/EpicGames.Horde/HordeHttpClient.cs, строка 343 · method

```
CreateDashbordPreviewAsync(CreateDashboardPreviewRequest request, CancellationToken cancellationToken = default)
```

AST · строки 343–346

```
345 Возвращает PostAsync<GetDashboardPreviewResponse, CreateDashboardPreviewRequest>(_httpClient, $"api/v1/dashboard/preview", request, cancellationToken)
```

<a id="sym-13034"></a>

## UpdateDashbordPreviewAsync

Source/Programs/Shared/EpicGames.Horde/HordeHttpClient.cs, строка 352 · method

```
UpdateDashbordPreviewAsync(UpdateDashboardPreviewRequest request, CancellationToken cancellationToken = default)
```

AST · строки 352–355

```
354 Возвращает PutAsync<GetDashboardPreviewResponse, UpdateDashboardPreviewRequest>(_httpClient, $"api/v1/dashboard/preview", request, cancellationToken)
```

<a id="sym-13035"></a>

## GetDashbordPreviewsAsync

Source/Programs/Shared/EpicGames.Horde/HordeHttpClient.cs, строка 361 · method

```
GetDashbordPreviewsAsync(bool open = true, CancellationToken cancellationToken = default)
```

AST · строки 361–364

```
363 Возвращает GetAsync<List<GetDashboardPreviewResponse>>(_httpClient, $"api/v1/dashboard/preview?open={open}", cancellationToken)
```

<a id="sym-13036"></a>

## GetParametersAsync

Source/Programs/Shared/EpicGames.Horde/HordeHttpClient.cs, строка 375 · method

```
GetParametersAsync(CancellationToken cancellationToken = default)
```

AST · строки 375–378

```
377 Возвращает GetParametersAsync(null, cancellationToken)
```

<a id="sym-13037"></a>

## GetParametersAsync

Source/Programs/Shared/EpicGames.Horde/HordeHttpClient.cs, строка 386 · method

```
GetParametersAsync(string? path, CancellationToken cancellationToken = default)
```

AST · строки 386–394

```
388 Объявляет — string url = "api/v1/parameters";
389 Если !String.IsNullOrEmpty(path)
391   Записывает в url значение $"{url}/{path}"
393 Возвращает GetAsync<JsonObject>(_httpClient, url, cancellationToken)
```

<a id="sym-13038"></a>

## GetProjectsAsync

Source/Programs/Shared/EpicGames.Horde/HordeHttpClient.cs, строка 407 · method

```
GetProjectsAsync(bool includeStreams = false, bool includeCategories = false, CancellationToken cancellationToken = default)
```

AST · строки 407–410

```
409 Возвращает GetAsync<List<GetProjectResponse>>(_httpClient, $"api/v1/projects?includeStreams={includeStreams}&includeCategories={includeCategories}", cancellationToken)
```

<a id="sym-13039"></a>

## GetProjectAsync

Source/Programs/Shared/EpicGames.Horde/HordeHttpClient.cs, строка 418 · method

```
GetProjectAsync(ProjectId projectId, CancellationToken cancellationToken = default)
```

AST · строки 418–421

```
420 Возвращает GetAsync<GetProjectResponse>(_httpClient, $"api/v1/projects/{projectId}", cancellationToken)
```

<a id="sym-13040"></a>

## GetSecretsAsync

Source/Programs/Shared/EpicGames.Horde/HordeHttpClient.cs, строка 432 · method

```
GetSecretsAsync(CancellationToken cancellationToken = default)
```

AST · строки 432–435

```
434 Возвращает GetAsync<GetSecretsResponse>(_httpClient, $"api/v1/secrets", cancellationToken)
```

<a id="sym-13041"></a>

## GetSecretAsync

Source/Programs/Shared/EpicGames.Horde/HordeHttpClient.cs, строка 443 · method

```
GetSecretAsync(SecretId secretId, CancellationToken cancellationToken = default)
```

AST · строки 443–446

```
445 Возвращает GetAsync<GetSecretResponse>(_httpClient, $"api/v1/secrets/{secretId}", cancellationToken)
```

<a id="sym-13042"></a>

## ResolveSecretAsync

Source/Programs/Shared/EpicGames.Horde/HordeHttpClient.cs, строка 455 · method

```
ResolveSecretAsync(string value, CancellationToken cancellationToken = default)
```

AST · строки 455–458

```
457 Возвращает GetAsync<GetSecretPropertyResponse>(_httpClient, $"api/v1/secrets/resolve/{value}", cancellationToken)
```

<a id="sym-13043"></a>

## GetServerInfoAsync

Source/Programs/Shared/EpicGames.Horde/HordeHttpClient.cs, строка 469 · method

```
GetServerInfoAsync(CancellationToken cancellationToken = default)
```

AST · строки 469–472

```
471 Возвращает GetAsync<GetServerInfoResponse>(_httpClient, "api/v1/server/info", cancellationToken)
```

<a id="sym-13044"></a>

## TryReadRefAsync

Source/Programs/Shared/EpicGames.Horde/HordeHttpClient.cs, строка 484 · method

```
TryReadRefAsync(string path, RefCacheTime cacheTime = default, CancellationToken cancellationToken = default)
```

AST · строки 484–509

```
486 Область использования — using (HttpRequestMessage request = new(HttpMethod.Get, path))
488   Если cacheTime.IsSet()
490     Записывает в request.Headers.CacheControl значение new CacheControlHeaderValue { MaxAge = cacheTime.MaxAge }
493   Область использования — using (HttpResponseMessage response = await _httpClient.SendAsync(request, cancellationToken))
495     Если response.StatusCode == HttpStatusCode.NotFound
497       Возвращает null
499     Иначе
499       Если !response.IsSuccessStatusCode
501         Выбрасывает исключение — throw new StorageException($"Unable to read ref '{path}' (status: {response.StatusCode}, body: {await response.Content.ReadAsStringAsync(cancellationToken)}");
504       Иначе
505         Возвращает await response.Content.ReadFromJsonAsync<ReadRefResponse>(cancellationToken: cancellationToken)
```

<a id="sym-13045"></a>

## PostTelemetryAsync

Source/Programs/Shared/EpicGames.Horde/HordeHttpClient.cs, строка 526 · method

```
PostTelemetryAsync(string appId, int appVersion, string appEnvironment, object[] payloads, string? sessionId = null, CancellationToken cancellationToken = default)
```

AST · строки 526–570

```
528 Объявляет — QueryStringBuilder queryParams = new();
529 Вызывает queryParams.Add("appId", appId)
530 Вызывает queryParams.Add("appVersion", appVersion.ToString())
531 Вызывает queryParams.Add("appEnvironment", appEnvironment)
532 Вызывает queryParams.Add("uploadType", "EtEventStream")
534 Если !String.IsNullOrEmpty(sessionId)
536   Вызывает queryParams.Add("SessionId", sessionId)
539 Объявляет — PostTelemetryEventStreamRequest request = new();
541 Защищённый блок — try
543   Цикл — for (int i = 0; i < payloads.Length; ++i)
545     Объявляет — object payload = payloads[i];
546     Объявляет — JsonElement element = JsonSerializer.SerializeToElement(payload, JsonSerializerOptions);
548     Если element.ValueKind == JsonValueKind.Object
550       Вызывает request.Events.Add(element)
553     Иначе
554       Возвращает new HttpResponseMessage(HttpStatusCode.BadRequest)
558   Обработчик исключения — catch (NotSupportedException) // The scenario where a type doesn't contain a JsonConverter.
560     Возвращает new HttpResponseMessage(HttpStatusCode.BadRequest)
562   Обработчик исключения — catch (JsonException) // The scenario where a type encounters a json exception upon serialization.
564     Возвращает new HttpResponseMessage(HttpStatusCode.BadRequest)
567 Объявляет — HttpResponseMessage response = await PostAsync(_httpClient, $"/api/v1/telemetry?{queryParams}", request, cancellationToken);
569 Возвращает response
```

<a id="sym-13046"></a>

## GetTelemetryAsync

Source/Programs/Shared/EpicGames.Horde/HordeHttpClient.cs, строка 579 · method

```
GetTelemetryAsync(DateTime endDate, int range, int? tzOffset = null, CancellationToken cancellationToken = default)
```

AST · строки 579–588

```
581 Объявляет — QueryStringBuilder queryParams = new();
582 Вызывает queryParams.Add("Range", range.ToString())
583 Если tzOffset != null
585   Вызывает queryParams.Add("TzOffset", tzOffset.Value.ToString())
587 Возвращает GetAsync<List<GetUtilizationDataResponse>>(_httpClient, $"api/v1/reports/utilization/{endDate}?{queryParams}", cancellationToken)
```

<a id="sym-13047"></a>

## GetToolsAsync

Source/Programs/Shared/EpicGames.Horde/HordeHttpClient.cs, строка 597 · method

```
GetToolsAsync(CancellationToken cancellationToken = default)
```

AST · строки 597–600

```
599 Возвращает GetAsync<GetToolsSummaryResponse>(_httpClient, "api/v1/tools", cancellationToken)
```

<a id="sym-13048"></a>

## GetToolAsync

Source/Programs/Shared/EpicGames.Horde/HordeHttpClient.cs, строка 605 · method

```
GetToolAsync(ToolId id, CancellationToken cancellationToken = default)
```

AST · строки 605–608

```
607 Возвращает GetAsync<GetToolResponse>(_httpClient, $"api/v1/tools/{id}", cancellationToken)
```

<a id="sym-13049"></a>

## GetToolDeploymentAsync

Source/Programs/Shared/EpicGames.Horde/HordeHttpClient.cs, строка 613 · method

```
GetToolDeploymentAsync(ToolId id, ToolDeploymentId deploymentId, CancellationToken cancellationToken = default)
```

AST · строки 613–616

```
615 Возвращает GetAsync<GetToolDeploymentResponse>(_httpClient, $"api/v1/tools/{id}/deployments/{deploymentId}", cancellationToken)
```

<a id="sym-13050"></a>

## GetToolDeploymentZipAsync

Source/Programs/Shared/EpicGames.Horde/HordeHttpClient.cs, строка 621 · method

```
GetToolDeploymentZipAsync(ToolId id, ToolDeploymentId? deploymentId, CancellationToken cancellationToken = default)
```

AST · строки 621–631

```
623 Если deploymentId == null
625   Возвращает await _httpClient.GetStreamAsync($"api/v1/tools/{id}?action=zip", cancellationToken)
628 Иначе
629   Возвращает await _httpClient.GetStreamAsync($"api/v1/tools/{id}/deployments/{deploymentId}?action=zip", cancellationToken)
```

<a id="sym-13051"></a>

## CreateToolDeploymentAsync

Source/Programs/Shared/EpicGames.Horde/HordeHttpClient.cs, строка 642 · method

```
CreateToolDeploymentAsync(ToolId id, string? version, double? duration, bool? createPaused, HashedBlobRefValue target, CancellationToken cancellationToken = default)
```

AST · строки 642–647

```
644 Объявляет — CreateToolDeploymentRequest request = new(version ?? String.Empty, duration, createPaused, target);
645 Объявляет — CreateToolDeploymentResponse response = await PostAsync<CreateToolDeploymentResponse, CreateToolDeploymentRequest>(_httpClient, $"api/v2/tools/{id}/deployments", request, cancellationToken);
646 Возвращает response.Id
```

<a id="sym-13052"></a>

## UpdateToolDeploymentAsync

Source/Programs/Shared/EpicGames.Horde/HordeHttpClient.cs, строка 656 · method

```
UpdateToolDeploymentAsync(ToolId id, ToolDeploymentId deploymentId, UpdateDeploymentRequest request, CancellationToken cancellationToken = default)
```

AST · строки 656–659

```
658 Возвращает PatchAsync(_httpClient, $"api/v1/tools/{id}/deployments/{deploymentId}", request, cancellationToken)
```

<a id="sym-13053"></a>

## CreateToolDeploymentFromStreamAsync

Source/Programs/Shared/EpicGames.Horde/HordeHttpClient.cs, строка 671 · method

```
CreateToolDeploymentFromStreamAsync(ToolId id, string version, Stream content, string fileName, TimeSpan? duration = null, bool createPaused = false, CancellationToken cancellationToken = default)
```

AST · строки 671–702

```
673 Операция — #pragma warning disable IDE0028 // Collection initialization can be simplified - conditional Add calls prevent collection expression
674 Объявляет — using MultipartFormDataContent formContent = new();
675 Операция — #pragma warning restore IDE0028
677 Операция — #pragma warning disable CA2000 // Disposed by MultipartFormDataContent
678 Вызывает formContent.Add(new StreamContent(content), "file", fileName)
679 Вызывает formContent.Add(new StringContent(version), "Version")
680 Если duration != null
682   Вызывает formContent.Add(new StringContent(duration.Value.TotalSeconds.ToString()), "Duration")
684 Если createPaused
686   Вызывает formContent.Add(new StringContent("true"), "CreatePaused")
688 Операция — #pragma warning restore CA2000
690 Объявляет — using HttpResponseMessage response = await _httpClient.PostAsync($"api/v1/tools/{id}/deployments", formContent, cancellationToken);
691 Если !response.IsSuccessStatusCode
693   Объявляет — string body = await response.Content.ReadAsStringAsync(cancellationToken);
694   Выбрасывает исключение — throw new HttpRequestException( $"Failed to create tool deployment for '{id}' (status: {(int)response.StatusCode} {response.StatusCode}, body: {body})", inner: null, statusCode: response.StatusCode);
700 Объявляет — CreateToolDeploymentResponse? result = await response.Content.ReadFromJsonAsync<CreateToolDeploymentResponse>(JsonSerializerOptions, cancellationToken);
701 Возвращает result?.Id ?? throw new InvalidOperationException("Expected non-null response from tool deployment upload")
```

<a id="sym-13054"></a>

## GetJobAsync

Source/Programs/Shared/EpicGames.Horde/HordeHttpClient.cs, строка 713 · method

```
GetJobAsync(JobId id, CancellationToken cancellationToken = default)
```

AST · строки 713–716

```
715 Возвращает GetAsync<GetJobResponse>(_httpClient, $"api/v1/jobs/{id}", cancellationToken)
```

<a id="sym-13055"></a>

## PutJobMetadataAsync

Source/Programs/Shared/EpicGames.Horde/HordeHttpClient.cs, строка 726 · method

```
PutJobMetadataAsync(JobId id, IEnumerable<string>? jobMetaData = null, Dictionary<string, List<string>>? stepMetaData = null, CancellationToken cancellationToken = default)
```

AST · строки 726–729

```
728 Возвращает PutAsync(_httpClient, $"api/v1/jobs/{id}/metadata", new PutJobMetadataRequest() { JobMetaData = jobMetaData?.ToList(), StepMetaData = stepMetaData }, cancellationToken)
```

<a id="sym-13056"></a>

## GetJobsAsync

Source/Programs/Shared/EpicGames.Horde/HordeHttpClient.cs, строка 745 · method

```
GetJobsAsync( StreamId streamId, IEnumerable<TemplateId>? templateIds = null, List<string>? filters = null, CommitId? minChange = null, CommitId? maxChange = null, DateTimeOffset? minCreateTime = null, DateTimeOffset? maxCreateTime = null, bool includePreflight = false, int count = 100, CancellationToken cancellationToken = default)
```

AST · строки 745–794

```
757 Объявляет — StringBuilder queryBuilder = new($"/api/v1/jobs?streamId={streamId}&count={count}&includePreflight={(includePreflight ? "true" : "false")}");
759 Если templateIds != null
761   Перебор — foreach (TemplateId templateId in templateIds)
763     Вызывает queryBuilder.Append($"&t={templateId}")
767 Если minChange != null
769   Вызывает queryBuilder.Append($"&minChange={minChange}")
772 Если maxChange != null
774   Вызывает queryBuilder.Append($"&maxChange={maxChange}")
777 Если minCreateTime != null
779   Вызывает queryBuilder.Append($"&minCreateTime={Uri.EscapeDataString(minCreateTime.Value.ToString("o"))}")
782 Если maxCreateTime != null
784   Вызывает queryBuilder.Append($"&maxCreateTime={Uri.EscapeDataString(maxCreateTime.Value.ToString("o"))}")
787 Обновляет filters операцией ??= с ["id", "name", "change", "preflightChange", "createTime"]
788 Если filters.Count > 0
790   Вызывает queryBuilder.Append($"&filter={Uri.EscapeDataString(String.Join(",", filters))}")
793 Возвращает GetAsync<List<GetJobResponse>>(_httpClient, queryBuilder.ToString(), cancellationToken)
```

<a id="sym-13057"></a>

## GetSearchLogAsync

Source/Programs/Shared/EpicGames.Horde/HordeHttpClient.cs, строка 807 · method

```
GetSearchLogAsync(LogId logId, string searchText, int count = 5, CancellationToken cancellationToken = default)
```

AST · строки 807–810

```
809 Возвращает GetAsync<SearchLogResponse>(_httpClient, $"/api/v1/logs/{logId}/search?Text={Uri.EscapeDataString(searchText)}&count={count}", cancellationToken)
```

<a id="sym-13058"></a>

## GetLogLinesAsync

Source/Programs/Shared/EpicGames.Horde/HordeHttpClient.cs, строка 820 · method

```
GetLogLinesAsync(LogId logId, int startIndex, int count, CancellationToken cancellationToken = default)
```

AST · строки 820–823

```
822 Возвращает GetAsync<LogLinesResponse>(_httpClient, $"/api/v1/logs/{logId}/lines?index={startIndex}&count={count}", cancellationToken)
```

<a id="sym-13059"></a>

## GetBatchLogEventsAsync

Source/Programs/Shared/EpicGames.Horde/HordeHttpClient.cs, строка 832 · method

```
GetBatchLogEventsAsync(GetBatchLogEventsRequest request, CancellationToken cancellationToken = default)
```

AST · строки 832–835

```
834 Возвращает PostAsync<GetBatchLogEventsResponse, GetBatchLogEventsRequest>(_httpClient, "/api/v1/logs/events", request, cancellationToken)
```

<a id="sym-13060"></a>

## GetGraphAsync

Source/Programs/Shared/EpicGames.Horde/HordeHttpClient.cs, строка 847 · method

```
GetGraphAsync(JobId jobId, CancellationToken cancellationToken = default)
```

AST · строки 847–850

```
849 Возвращает GetAsync<GetGraphResponse>(_httpClient, $"/api/v1/jobs/{jobId}/graph", cancellationToken)
```

<a id="sym-13061"></a>

## GetUgsMetadataAsync

Source/Programs/Shared/EpicGames.Horde/HordeHttpClient.cs, строка 863 · method

```
GetUgsMetadataAsync(StreamId streamId, CommitId commitId, ProjectId projectId, CancellationToken cancellationToken = default)
```

AST · строки 863–876

```
865 Объявляет — Regex streamRe = new(@"(.*?)\-(.*)");
866 Объявляет — Match streamMatch = streamRe.Match(streamId.ToString());
867 Если streamMatch.Success
869   Объявляет — string streamName = $"//{streamMatch.Groups[1]}/{streamMatch.Groups[2]}";
870   Возвращает GetAsync<GetUgsMetadataListResponse>(_httpClient, $"/ugs/api/metadata?stream={streamName}&change={commitId.GetPerforceChange()}&project={projectId}", cancellationToken)
873 Иначе
874   Выбрасывает исключение — throw new ArgumentException($"StreamId '{streamId} is invalid'");
```

<a id="sym-13062"></a>

## GetDevicesAsync

Source/Programs/Shared/EpicGames.Horde/HordeHttpClient.cs, строка 886 · method

```
GetDevicesAsync(CancellationToken cancellationToken = default)
```

AST · строки 886–889

```
888 Возвращает GetAsync<List<GetDeviceResponse>>(_httpClient, $"/api/v2/devices", cancellationToken)
```

<a id="sym-13063"></a>

## GetDeviceAsync

Source/Programs/Shared/EpicGames.Horde/HordeHttpClient.cs, строка 897 · method

```
GetDeviceAsync(string deviceId, CancellationToken cancellationToken = default)
```

AST · строки 897–900

```
899 Возвращает GetAsync<GetDeviceResponse>(_httpClient, $"/api/v2/devices/{deviceId}", cancellationToken)
```

<a id="sym-13064"></a>

## PutDeviceUpdateAsync

Source/Programs/Shared/EpicGames.Horde/HordeHttpClient.cs, строка 909 · method

```
PutDeviceUpdateAsync(string deviceId, UpdateDeviceRequest request, CancellationToken cancellationToken = default)
```

AST · строки 909–912

```
911 Возвращает PutAsync(_httpClient, $"/api/v2/devices/{deviceId}", request, cancellationToken)
```

<a id="sym-13065"></a>

## HordeHttpMessageHandler

Source/Programs/Shared/EpicGames.Horde/HordeHttpMessageHandler.cs, строка 31 · method

```
HordeHttpMessageHandler(ILogger<HordeHttpMessageHandler> logger)
```

Границы Ctags · строки 31–36

```
33 Записывает в _instance значение HttpMessageHandlers.CreateDefaultHandler()
34 Записывает в _instance значение new PolicyHttpMessageHandler(request => CreateDefaultTimeoutRetryPolicy(request, logger)) { InnerHandler = _instance }
35 Записывает в _instance значение new PolicyHttpMessageHandler(request => CreateHordeTransientErrorPolicy(request, logger)) { InnerHandler = _instance }
```

<a id="sym-13066"></a>

## Dispose

Source/Programs/Shared/EpicGames.Horde/HordeHttpMessageHandler.cs, строка 39 · method

```
Dispose()
```

AST · строки 39–40

```
40 Результат выражения — _instance.Dispose()
```

<a id="sym-13067"></a>

## CreateDefaultTimeoutRetryPolicy

Source/Programs/Shared/EpicGames.Horde/HordeHttpMessageHandler.cs, строка 45 · method

```
CreateDefaultTimeoutRetryPolicy(HttpRequestMessage request, ILogger logger)
```

AST · строки 45–65

```
48 Вложенное определение — Task OnTimeoutAsync(Context context, TimeSpan timespan, Task timeoutTask)
54 Объявляет — AsyncTimeoutPolicy<HttpResponseMessage> timeoutPolicy = Policy.TimeoutAsync<HttpResponseMessage>(60, OnTimeoutAsync);
57 Вложенное определение — void OnRetry(Exception ex, TimeSpan timespan)
62 Объявляет — TimeSpan[] retryTimes = [TimeSpan.FromSeconds(5.0), TimeSpan.FromSeconds(10.0), TimeSpan.FromSeconds(15.0)];
63 Объявляет — AsyncRetryPolicy retryPolicy = Policy.Handle<TimeoutRejectedException>().WaitAndRetryAsync(retryTimes, OnRetry);
64 Возвращает retryPolicy.WrapAsync(timeoutPolicy)
```

<a id="sym-13068"></a>

## CreateHordeTransientErrorPolicy

Source/Programs/Shared/EpicGames.Horde/HordeHttpMessageHandler.cs, строка 70 · method

```
CreateHordeTransientErrorPolicy(HttpRequestMessage request, ILogger logger)
```

AST · строки 70–86

```
72 Вложенное определение — Task OnTimeoutAsync(DelegateResult<HttpResponseMessage> outcome, TimeSpan timespan, int retryAttempt, Context context)
78 Объявляет — TimeSpan[] retryTimes = [TimeSpan.FromSeconds(1.0), TimeSpan.FromSeconds(5.0), TimeSpan.FromSeconds(10.0), TimeSpan.FromSeconds(30.0), TimeSpan.FromSeconds(30.0)];
82 Возвращает Policy<HttpResponseMessage> .Handle<HttpRequestException>() .OrResult(x => (x.StatusCode >= HttpStatusCode.InternalServerError && x.StatusCode != HttpStatusCode.ServiceUnavailable) || x.StatusCode == HttpStatusCode.RequestTimeout) .WaitAndRetryAsync(retryTimes, OnTimeoutAsync)
```

<a id="sym-13069"></a>

## CreateDefaultTransientErrorPolicy

Source/Programs/Shared/EpicGames.Horde/HordeHttpMessageHandler.cs, строка 91 · method

```
CreateDefaultTransientErrorPolicy()
```

AST · строки 91–100

```
93 Возвращает HttpPolicyExtensions .HandleTransientHttpError() .Or<TaskCanceledException>(ex => ex.InnerException is TimeoutException && ex.InnerException.Message.Contains("ConnectTimeout", StringComparison.Ordinal)) .OrResult(response => response.StatusCode == HttpStatusCode.ServiceUnavailable) .WaitAndRetryAsync(6, retryAttempt => TimeSpan.FromSeconds(Math.Pow(2, retryAttempt)))
```

<a id="sym-13070"></a>

## CreateJsonSerializerOptions

Source/Programs/Shared/EpicGames.Horde/HordeHttpRequest.cs, строка 27 · method

```
CreateJsonSerializerOptions()
```

AST · строки 27–32

```
29 Объявляет — JsonSerializerOptions options = new();
30 Вызывает ConfigureJsonSerializer(options)
31 Возвращает options
```

<a id="sym-13071"></a>

## ConfigureJsonSerializer

Source/Programs/Shared/EpicGames.Horde/HordeHttpRequest.cs, строка 38 · method

```
ConfigureJsonSerializer(JsonSerializerOptions options)
```

AST · строки 38–49

```
40 Записывает в options.AllowTrailingCommas значение true
41 Записывает в options.ReadCommentHandling значение JsonCommentHandling.Skip
42 Записывает в options.DefaultIgnoreCondition значение JsonIgnoreCondition.WhenWritingNull
43 Записывает в options.PropertyNamingPolicy значение JsonNamingPolicy.CamelCase
44 Записывает в options.PropertyNameCaseInsensitive значение true
45 Вызывает options.Converters.Add(new JsonStringEnumConverter())
46 Вызывает options.Converters.Add(new StringIdJsonConverterFactory())
47 Вызывает options.Converters.Add(new BinaryIdJsonConverterFactory())
48 Вызывает options.Converters.Add(new SubResourceIdJsonConverterFactory())
```

<a id="sym-13072"></a>

## DeleteAsync

Source/Programs/Shared/EpicGames.Horde/HordeHttpRequest.cs, строка 57 · method

```
DeleteAsync(HttpClient httpClient, string relativePath, CancellationToken cancellationToken = default)
```

AST · строки 57–61

```
59 Объявляет — using HttpResponseMessage response = await httpClient.DeleteAsync(relativePath, cancellationToken);
60 Вызывает response.EnsureSuccessStatusCode()
```

<a id="sym-13073"></a>

## GetAsync

Source/Programs/Shared/EpicGames.Horde/HordeHttpRequest.cs, строка 71 · method

```
GetAsync(HttpClient httpClient, string relativePath, CancellationToken cancellationToken = default)
```

AST · строки 71–75

```
73 Объявляет — TResponse? response = await httpClient.GetFromJsonAsync<TResponse>(relativePath, s_jsonSerializerOptions, cancellationToken);
74 Возвращает response ?? throw new InvalidCastException($"Expected non-null response from GET to {relativePath}")
```

<a id="sym-13074"></a>

## PostAsync

Source/Programs/Shared/EpicGames.Horde/HordeHttpRequest.cs, строка 86 · method

```
PostAsync(HttpClient httpClient, string relativePath, TRequest request, CancellationToken cancellationToken = default)
```

AST · строки 86–89

```
88 Возвращает await httpClient.PostAsJsonAsync<TRequest>(relativePath, request, s_jsonSerializerOptions, cancellationToken)
```

<a id="sym-13075"></a>

## PostAsync

Source/Programs/Shared/EpicGames.Horde/HordeHttpRequest.cs, строка 101 · method

```
PostAsync(HttpClient httpClient, string relativePath, TRequest request, CancellationToken cancellationToken = default)
```

AST · строки 101–114

```
103 Область использования — using (HttpResponseMessage response = await PostAsync<TRequest>(httpClient, relativePath, request, cancellationToken))
105   Если !response.IsSuccessStatusCode
107     Объявляет — string body = await response.Content.ReadAsStringAsync(cancellationToken);
108     Выбрасывает исключение — throw new HttpRequestException($"{(int)response.StatusCode} ({response.StatusCode}) posting to {new Uri(httpClient.BaseAddress!, relativePath)}: {body}", null, response.StatusCode);
111   Объявляет — TResponse? responseValue = await response.Content.ReadFromJsonAsync<TResponse>(s_jsonSerializerOptions, cancellationToken);
112   Возвращает responseValue ?? throw new InvalidCastException($"Expected non-null response from POST to {relativePath}")
```

<a id="sym-13076"></a>

## PutAsync

Source/Programs/Shared/EpicGames.Horde/HordeHttpRequest.cs, строка 125 · method

```
PutAsync(HttpClient httpClient, string relativePath, TRequest request, CancellationToken cancellationToken)
```

AST · строки 125–128

```
127 Возвращает await httpClient.PutAsJsonAsync<TRequest>(relativePath, request, s_jsonSerializerOptions, cancellationToken)
```

<a id="sym-13077"></a>

## PutAsync

Source/Programs/Shared/EpicGames.Horde/HordeHttpRequest.cs, строка 140 · method

```
PutAsync(HttpClient httpClient, string relativePath, TRequest request, CancellationToken cancellationToken)
```

AST · строки 140–153

```
142 Область использования — using (HttpResponseMessage response = await httpClient.PutAsJsonAsync<TRequest>(relativePath, request, s_jsonSerializerOptions, cancellationToken))
144   Если !response.IsSuccessStatusCode
146     Объявляет — string body = await response.Content.ReadAsStringAsync(cancellationToken);
147     Выбрасывает исключение — throw new HttpRequestException($"{response.StatusCode} put to {new Uri(httpClient.BaseAddress!, relativePath)}: {body}", null, response.StatusCode);
150   Объявляет — TResponse? responseValue = await response.Content.ReadFromJsonAsync<TResponse>(s_jsonSerializerOptions, cancellationToken);
151   Возвращает responseValue ?? throw new InvalidCastException($"Expected non-null response from PUT to {relativePath}")
```

<a id="sym-13078"></a>

## PatchAsync

Source/Programs/Shared/EpicGames.Horde/HordeHttpRequest.cs, строка 163 · method

```
PatchAsync(HttpClient httpClient, string relativePath, TRequest request, CancellationToken cancellationToken = default)
```

AST · строки 163–167

```
165 Объявляет — using HttpResponseMessage response = await httpClient.PatchAsJsonAsync(relativePath, request, s_jsonSerializerOptions, cancellationToken);
166 Вызывает response.EnsureSuccessStatusCode()
```

<a id="sym-13079"></a>

## GetServerUrlOrDefault

Source/Programs/Shared/EpicGames.Horde/HordeOptions.cs, строка 56 · method

```
GetServerUrlOrDefault()
```

AST · строки 56–57

```
57 Результат выражения — ServerUrl ?? GetServerUrlFromEnvironment() ?? GetDefaultServerUrl()
```

<a id="sym-13080"></a>

## GetServerUrlFromEnvironment

Source/Programs/Shared/EpicGames.Horde/HordeOptions.cs, строка 62 · method

```
GetServerUrlFromEnvironment()
```

AST · строки 62–70

```
64 Объявляет — string? hordeUrlEnvVar = Environment.GetEnvironmentVariable(HordeHttpClient.HordeUrlEnvVarName);
65 Если String.IsNullOrEmpty(hordeUrlEnvVar)
67   Возвращает null
69 Возвращает new Uri(hordeUrlEnvVar)
```

<a id="sym-13081"></a>

## GetDefaultServerUrl

Source/Programs/Shared/EpicGames.Horde/HordeOptions.cs, строка 76 · method

```
GetDefaultServerUrl()
```

AST · строки 76–123

```
78 Если RuntimeInformation.IsOSPlatform(OSPlatform.Windows)
80   Объявляет — string? url = (Registry.GetValue(@"HKEY_CURRENT_USER\SOFTWARE\Epic Games\Horde", "Url", null) as string) ?? (Registry.GetValue(@"HKEY_LOCAL_MACHINE\SOFTWARE\Epic Games\Horde", "Url", null) as string);
84   Если !String.IsNullOrEmpty(url)
86     Защищённый блок — try
88       Возвращает new Uri(url)
90       Обработчик исключения — catch (UriFormatException)
96 Иначе
97   Объявляет — FileReference? configFile = GetConfigFile();
98   Если configFile != null && FileReference.Exists(configFile)
100     Объявляет — byte[] data = FileReference.ReadAllBytes(configFile);
102     Объявляет — JsonObject? root = JsonNode.Parse(data, new JsonNodeOptions { PropertyNameCaseInsensitive = true }, new JsonDocumentOptions { AllowTrailingCommas = true }) as JsonObject;
103     Обновляет root операцией ??= с []
105     Объявляет — JsonNode? value;
106     Если root.TryGetPropertyValue("server", out value)
108       Объявляет — string? stringValue = (string?)value;
109       Если stringValue != null
111         Защищённый блок — try
113           Возвращает new Uri(stringValue)
115           Обработчик исключения — catch (UriFormatException)
122 Возвращает null
```

<a id="sym-13082"></a>

## SetDefaultServerUrl

Source/Programs/Shared/EpicGames.Horde/HordeOptions.cs, строка 129 · method

```
SetDefaultServerUrl(Uri serverUrl)
```

AST · строки 129–173

```
131 Если !serverUrl.OriginalString.EndsWith('/')
133   Записывает в serverUrl значение new Uri(serverUrl.OriginalString + "/")
136 Если RuntimeInformation.IsOSPlatform(OSPlatform.Windows)
138   Объявляет — string? newServerUrl = serverUrl.ToString();
139   Объявляет — string? defaultServerUrl = Registry.GetValue(@"HKEY_LOCAL_MACHINE\SOFTWARE\Epic Games\Horde", "Url", null) as string;
141   Если String.Equals(newServerUrl, defaultServerUrl, StringComparison.Ordinal)
143     Объявляет — using RegistryKey key = Registry.CurrentUser.CreateSubKey("SOFTWARE\\Epic Games\\Horde");
144     Вызывает DeleteRegistryKey(key, "Url")
147   Иначе
148     Вызывает Registry.SetValue(@"HKEY_CURRENT_USER\SOFTWARE\Epic Games\Horde", "Url", serverUrl.ToString())
152 Иначе
153   Объявляет — FileReference? configFile = GetConfigFile();
154   Если configFile != null
156     Объявляет — JsonObject? root = null;
157     Если FileReference.Exists(configFile)
159       Объявляет — byte[] data = FileReference.ReadAllBytes(configFile);
160       Записывает в root значение JsonNode.Parse(data, new JsonNodeOptions { PropertyNameCaseInsensitive = true }, new JsonDocumentOptions { AllowTrailingCommas = true }) as JsonObject
163     Обновляет root операцией ??= с []
164     Записывает в root["server"] значение serverUrl.ToString()
166     Область использования — using (FileStream stream = FileReference.Open(configFile, FileMode.Create, FileAccess.ReadWrite, FileShare.Read))
168       Объявляет — using Utf8JsonWriter writer = new(stream, new JsonWriterOptions { Indented = true });
169       Вызывает root.WriteTo(writer)
```

<a id="sym-13083"></a>

## GetConfigFile

Source/Programs/Shared/EpicGames.Horde/HordeOptions.cs, строка 175 · method

```
GetConfigFile()
```

AST · строки 175–181

```
177 Объявляет — DirectoryReference? userFolder = DirectoryReference.GetSpecialFolder(Environment.SpecialFolder.UserProfile);
178 Обновляет userFolder операцией ??= с DirectoryReference.GetSpecialFolder(Environment.SpecialFolder.LocalApplicationData)
179 Обновляет userFolder операцией ??= с DirectoryReference.GetCurrentDirectory()
180 Возвращает FileReference.Combine(userFolder, ".horde.json")
```

<a id="sym-13084"></a>

## DeleteRegistryKey

Source/Programs/Shared/EpicGames.Horde/HordeOptions.cs, строка 184 · method

```
DeleteRegistryKey(RegistryKey key, string name)
```

AST · строки 184–197

```
186 Объявляет — string[] valueNames = key.GetValueNames();
187 Если valueNames.Any(x => String.Equals(x, name, StringComparison.OrdinalIgnoreCase))
189   Защищённый блок — try
191     Вызывает key.DeleteValue(name)
193     Обработчик исключения — catch
```

<a id="sym-13085"></a>

## LoginAsync

Source/Programs/Shared/EpicGames.Horde/IHordeClient.cs, строка 64 · method

```
LoginAsync(bool interactive, CancellationToken cancellationToken)
```

Комментарий исходника

```
<summary>
Connect to the Horde server
</summary>
<param name="interactive">Whether to allow prompting for credentials</param>
<param name="cancellationToken">Cancellation token for the operation</param>
<returns>True if the connection succeded</returns>
```

<a id="sym-13086"></a>

## HasValidAccessToken

Source/Programs/Shared/EpicGames.Horde/IHordeClient.cs, строка 69 · method

```
HasValidAccessToken()
```

Комментарий исходника

```
<summary>
Gets the current connection state
</summary>
```

<a id="sym-13087"></a>

## GetAccessTokenAsync

Source/Programs/Shared/EpicGames.Horde/IHordeClient.cs, строка 74 · method

```
GetAccessTokenAsync(bool interactive, CancellationToken cancellationToken = default)
```

Комментарий исходника

```
<summary>
Gets an access token for the server
</summary>
```

<a id="sym-13088"></a>

## CreateHttpClient

Source/Programs/Shared/EpicGames.Horde/IHordeClient.cs, строка 84 · method

```
CreateHttpClient()
```

Комментарий исходника

```
<summary>
Creates a Horde HTTP client
</summary>
```

<a id="sym-13089"></a>

## GetStorageNamespace

Source/Programs/Shared/EpicGames.Horde/IHordeClient.cs, строка 89 · method

```
GetStorageNamespace(string relativePath, string? accessToken = null)
```

Комментарий исходника

```
<summary>
Creates a storage namespace for the given base path
</summary>
```

<a id="sym-13090"></a>

## CreateServerLogger

Source/Programs/Shared/EpicGames.Horde/IHordeClient.cs, строка 94 · method

```
CreateServerLogger(LogId logId, LogLevel minimumLevel = LogLevel.Information)
```

Комментарий исходника

```
<summary>
Creates a logger device that writes data to the server
</summary>
```

<a id="sym-13091"></a>

## GetStorageNamespace

Source/Programs/Shared/EpicGames.Horde/IHordeClient.cs, строка 112 · method

```
GetStorageNamespace(this IHordeClient hordeClient, NamespaceId namespaceId, string? accessToken = null)
```

AST · строки 112–113

```
113 Результат выражения — hordeClient.GetStorageNamespace($"api/v1/storage/{namespaceId}", accessToken)
```

<a id="sym-13092"></a>

## GetStorageNamespace

Source/Programs/Shared/EpicGames.Horde/IHordeClient.cs, строка 118 · method

```
GetStorageNamespace(this IHordeClient hordeClient, ArtifactId artifactId)
```

AST · строки 118–119

```
119 Результат выражения — hordeClient.GetStorageNamespace($"api/v2/artifacts/{artifactId}")
```

<a id="sym-13093"></a>

## GetStorageNamespace

Source/Programs/Shared/EpicGames.Horde/IHordeClient.cs, строка 124 · method

```
GetStorageNamespace(this IHordeClient hordeClient, LogId logId)
```

AST · строки 124–125

```
125 Результат выражения — hordeClient.GetStorageNamespace($"api/v1/logs/{logId}")
```

<a id="sym-13094"></a>

## GetStorageNamespace

Source/Programs/Shared/EpicGames.Horde/IHordeClient.cs, строка 130 · method

```
GetStorageNamespace(this IHordeClient hordeClient, ToolId toolId)
```

AST · строки 130–131

```
131 Результат выражения — hordeClient.GetStorageNamespace($"api/v1/tools/{toolId}")
```

<a id="sym-13095"></a>

## TryReadRefAsync

Source/Programs/Shared/EpicGames.Horde/IHordeClient.cs, строка 136 · method

```
TryReadRefAsync(this IHordeClient hordeClient, string path, RefCacheTime cacheTime = default, CancellationToken cancellationToken = default)
```

AST · строки 136–146

```
138 Объявляет — ReadRefResponse? response = await hordeClient.CreateHttpClient().TryReadRefAsync(path, cacheTime, cancellationToken);
139 Если response == null
141   Возвращает null
144 Объявляет — IStorageNamespace storageNamespace = hordeClient.GetStorageNamespace(response.BasePath);
145 Возвращает storageNamespace.CreateBlobRef(response.Target)
```

<a id="sym-13096"></a>

## TryReadRefAsync

Source/Programs/Shared/EpicGames.Horde/IHordeClient.cs, строка 151 · method

```
TryReadRefAsync(this IHordeClient hordeClient, string path, RefCacheTime cacheTime = default, CancellationToken cancellationToken = default)
```

AST · строки 151–155

```
153 Объявляет — IBlobRef? blobRef = await hordeClient.TryReadRefAsync(path, cacheTime, cancellationToken);
154 Возвращает blobRef?.ForType<T>()
```

<a id="sym-13097"></a>

## IsMatchingEventId

Source/Programs/Shared/EpicGames.Horde/Issues/Handlers/BuildGraphIssueHandler.cs, строка 25 · method

```
IsMatchingEventId(EventId eventId)
```

AST · строки 25–28

```
27 Возвращает eventId == KnownLogEvents.AutomationTool_BuildGraphScript
```

<a id="sym-13098"></a>

## HandleEvent

Source/Programs/Shared/EpicGames.Horde/Issues/Handlers/BuildGraphIssueHandler.cs, строка 33 · method

```
HandleEvent(IssueEvent issueEvent)
```

AST · строки 33–54

```
35 Если issueEvent.EventId.HasValue
37   Объявляет — EventId eventId = issueEvent.EventId.Value;
38   Если IsMatchingEventId(eventId)
40     Объявляет — IssueEventGroup issue = new("BuildGraph", "BuildGraph {Severity} in {Files}", IssueChangeFilter.All);
41     Вызывает issue.Events.Add(issueEvent)
42     Вызывает issue.Keys.AddSourceFiles(issueEvent)
43     Вызывает _issues.Add(issue)
44     Вызывает issueEvent.AuditLogger?.LogDebug("BuildGraph issue added for event: '{Event}'", issueEvent.Render())
46     Возвращает true
48   Иначе
48     Если _issues.Count > 0 && IsMaskedEventId(eventId)
50       Возвращает true
53 Возвращает false
```

<a id="sym-13099"></a>

## GetIssues

Source/Programs/Shared/EpicGames.Horde/Issues/Handlers/BuildGraphIssueHandler.cs, строка 57 · method

```
GetIssues()
```

AST · строки 57–57

```
57 Результат выражения — _issues
```

<a id="sym-13100"></a>

## CompileIssueHandler

Source/Programs/Shared/EpicGames.Horde/Issues/Handlers/CompileIssueHandler.cs, строка 34 · method

```
CompileIssueHandler(IssueHandlerContext context)
```

Границы Ctags · строки 34–37

```
36 Записывает в _context значение context
```

<a id="sym-13101"></a>

## IsMatchingEventId

Source/Programs/Shared/EpicGames.Horde/Issues/Handlers/CompileIssueHandler.cs, строка 44 · method

```
IsMatchingEventId(EventId eventId)
```

AST · строки 44–47

```
46 Возвращает eventId == KnownLogEvents.Compiler || eventId == KnownLogEvents.UHT || eventId == KnownLogEvents.AutomationTool_SourceFileLine || eventId == KnownLogEvents.MSBuild
```

<a id="sym-13102"></a>

## HandleEvent

Source/Programs/Shared/EpicGames.Horde/Issues/Handlers/CompileIssueHandler.cs, строка 52 · method

```
HandleEvent(IssueEvent issueEvent)
```

AST · строки 52–86

```
54 Если issueEvent.EventId.HasValue
56   Объявляет — EventId eventId = issueEvent.EventId.Value;
57   Если IsMatchingEventId(eventId)
59     Объявляет — string compileType = "Compile";
60     Если _context.NodeAnnotations.TryGetValue(CompileTypeAnnotation, out string? type)
62       Записывает в compileType значение type
65     Объявляет — string fingerprintType = "Compile";
66     Если _context.NodeAnnotations.TryGetValue(CompileGroupAnnotation, out string? group)
68       Записывает в fingerprintType значение $"{fingerprintType}:{group}"
71     Объявляет — IssueEventGroup issue = new(fingerprintType, "{Meta:CompileType} {Severity} in {Files}", IssueChangeFilter.Code);
72     Вызывает issue.Events.Add(issueEvent)
73     Вызывает issue.Keys.AddSourceFiles(issueEvent)
74     Вызывает issue.Metadata.Add(CompileTypeAnnotation, compileType)
75     Вызывает _issues.Add(issue)
76     Вызывает issueEvent.AuditLogger?.LogDebug("{IssueType} issue added for event: '{Event}'", fingerprintType, issueEvent.Render())
78     Возвращает true
80   Иначе
80     Если _issues.Count > 0 && IsMaskedEventId(eventId)
82       Возвращает true
85 Возвращает false
```

<a id="sym-13103"></a>

## GetIssues

Source/Programs/Shared/EpicGames.Horde/Issues/Handlers/CompileIssueHandler.cs, строка 89 · method

```
GetIssues()
```

AST · строки 89–89

```
89 Результат выражения — _issues
```

<a id="sym-13104"></a>

## HandleEvent

Source/Programs/Shared/EpicGames.Horde/Issues/Handlers/ContentIssueHandler.cs, строка 24 · method

```
HandleEvent(IssueEvent issueEvent)
```

AST · строки 24–45

```
26 Если issueEvent.EventId != null
28   Объявляет — EventId eventId = issueEvent.EventId.Value;
29   Если IsMatchingEventId(eventId)
31     Объявляет — IssueEventGroup issue = new("Content", "{Severity} in {Files}", IssueChangeFilter.Content);
32     Вызывает issue.Events.Add(issueEvent)
33     Вызывает issue.Keys.AddAssets(issueEvent)
34     Вызывает _issues.Add(issue)
35     Вызывает issueEvent.AuditLogger?.LogDebug("{IssueType} issue added for event: '{Event}'", issue.Type, issueEvent.Render())
37     Возвращает true
39   Иначе
39     Если _issues.Count > 0 && IsMaskedEventId(eventId)
41       Возвращает true
44 Возвращает false
```

<a id="sym-13105"></a>

## GetIssues

Source/Programs/Shared/EpicGames.Horde/Issues/Handlers/ContentIssueHandler.cs, строка 48 · method

```
GetIssues()
```

AST · строки 48–48

```
48 Результат выражения — _issues
```

<a id="sym-13106"></a>

## HandleEvent

Source/Programs/Shared/EpicGames.Horde/Issues/Handlers/CopyrightIssueHandler.cs, строка 21 · method

```
HandleEvent(IssueEvent issueEvent)
```

AST · строки 21–34

```
23 Если issueEvent.EventId == KnownLogEvents.AutomationTool_MissingCopyright
25   Объявляет — IssueEventGroup issue = new("Copyright", "Missing copyright notice in {Files}", IssueChangeFilter.Code);
26   Вызывает issue.Events.Add(issueEvent)
27   Вызывает issue.Keys.AddSourceFiles(issueEvent)
28   Вызывает _issues.Add(issue)
29   Вызывает issueEvent.AuditLogger?.LogDebug("{IssueType} issue added for event: '{Event}'", issue.Type, issueEvent.Render())
31   Возвращает true
33 Возвращает false
```

<a id="sym-13107"></a>

## GetIssues

Source/Programs/Shared/EpicGames.Horde/Issues/Handlers/CopyrightIssueHandler.cs, строка 37 · method

```
GetIssues()
```

AST · строки 37–37

```
37 Результат выражения — _issues
```

<a id="sym-13108"></a>

## HandleEvent

Source/Programs/Shared/EpicGames.Horde/Issues/Handlers/DefaultIssueHandler.cs, строка 26 · method

```
HandleEvent(IssueEvent issueEvent)
```

AST · строки 26–38

```
28 Если _issue == null
30   Записывает в _issue значение new IssueEventGroup("Default", "{Severity} in {Meta:Node}", IssueChangeFilter.All)
31   Вызывает _issue.Metadata.Add("Node", _context.NodeName)
32   Вызывает _issue.Keys.Add(IssueKey.FromStep(_context.StreamId, _context.TemplateId, _context.NodeName))
33   Вызывает issueEvent.AuditLogger?.LogDebug("Fingerprint key: '{Key}' generated from event: '{Event}'", IssueKey.FromStep(_context.StreamId, _context.TemplateId, _context.NodeName), issueEvent.Render())
36 Вызывает _issue.Events.Add(issueEvent)
37 Возвращает true
```

<a id="sym-13109"></a>

## GetIssues

Source/Programs/Shared/EpicGames.Horde/Issues/Handlers/DefaultIssueHandler.cs, строка 41 · method

```
GetIssues()
```

AST · строки 41–47

```
43 Если _issue != null
45   Передаёт управление итератору — yield return _issue;
```

<a id="sym-13110"></a>

## HandleEvent

Source/Programs/Shared/EpicGames.Horde/Issues/Handlers/ExternalIssueHandler.cs, строка 28 · method

```
HandleEvent(IssueEvent issueEvent)
```

AST · строки 28–52

```
30 Перебор — foreach (JsonLogEvent line in issueEvent.Lines)
32   Объявляет — IssueFingerprint? issueData = ParseIssueFingerprint(line);
33   Если issueData != null
35     Объявляет — IssueEventGroup group = new(issueData.Type, issueData.SummaryTemplate, issueData.ChangeFilter);
36     Если issueData.Keys != null
38       Вызывает group.Keys.UnionWith(issueData.Keys)
40     Если issueData.Metadata != null
42       Вызывает group.Metadata.UnionWith(issueData.Metadata)
44     Вызывает group.Events.Add(issueEvent)
46     Вызывает _issues.Add(group)
47     Вызывает issueEvent.AuditLogger?.LogDebug("{IssueType} issue added for event: '{Event}'", group.Type, issueEvent.Render())
48     Возвращает true
51 Возвращает false
```

<a id="sym-13111"></a>

## GetIssues

Source/Programs/Shared/EpicGames.Horde/Issues/Handlers/ExternalIssueHandler.cs, строка 55 · method

```
GetIssues()
```

AST · строки 55–56

```
56 Результат выражения — _issues
```

<a id="sym-13112"></a>

## ParseIssueFingerprint

Source/Programs/Shared/EpicGames.Horde/Issues/Handlers/ExternalIssueHandler.cs, строка 58 · method

```
ParseIssueFingerprint(JsonLogEvent line)
```

AST · строки 58–78

```
60 Объявляет — JsonNode? node = JsonNode.Parse(line.Data.Span, s_jsonNodeOptions);
61 Если node != null
63   Объявляет — JsonObject? properties = node["properties"] as JsonObject;
64   Если properties != null
66     Объявляет — JsonObject? issue = properties["$issue"] as JsonObject;
67     Если issue != null
69       Объявляет — IssueFingerprint? fingerprint = JsonSerializer.Deserialize<IssueFingerprint>(issue, s_jsonSerializerOptions);
70       Если fingerprint != null
72         Возвращает fingerprint
77 Возвращает null
```

<a id="sym-13113"></a>

## IsMatchingEventId

Source/Programs/Shared/EpicGames.Horde/Issues/Handlers/GauntletIssueHandler.cs, строка 142 · method

```
IsMatchingEventId(EventId eventId)
```

AST · строки 142–145

```
144 Возвращает s_knownGauntletEvents.ContainsKey(eventId)
```

<a id="sym-13114"></a>

## GetEventPrefix

Source/Programs/Shared/EpicGames.Horde/Issues/Handlers/GauntletIssueHandler.cs, строка 152 · method

```
GetEventPrefix(EventId eventId)
```

AST · строки 152–155

```
154 Возвращает s_knownGauntletEvents[eventId]
```

<a id="sym-13115"></a>

## GetHash

Source/Programs/Shared/EpicGames.Horde/Issues/Handlers/GauntletIssueHandler.cs, строка 164 · method

```
GetHash(IssueEvent issueEvent, HashSet<IssueKey> keys, HashSet<IssueMetadata> metadata, bool hasCallstack)
```

AST · строки 164–185

```
166 Если TryGetHash(issueEvent, out Md5Hash hash)
168   Объявляет — string key = $"hash:{hash}";
169   Если !hasCallstack
172     Обновляет key операцией += с $":{_context.NodeName}"
174   Вызывает keys.Add(key, IssueKeyType.None)
175   Вызывает issueEvent.AuditLogger?.LogDebug("Fingerprint key: '{Key}' generated from event: '{Event}'", key, issueEvent.Render())
176   Вызывает metadata.Add("Hash", hash.ToString())
179 Иначе
181   Вызывает keys.Add($"{_context.NodeName}", IssueKeyType.None)
182   Вызывает issueEvent.AuditLogger?.LogDebug("Fingerprint key: '{Key}' generated from event: '{Event}'", $"{_context.NodeName}", issueEvent.Render())
184 Вызывает metadata.Add("Node", _context.NodeName)
```

<a id="sym-13116"></a>

## TryGetHash

Source/Programs/Shared/EpicGames.Horde/Issues/Handlers/GauntletIssueHandler.cs, строка 187 · method

```
TryGetHash(IssueEvent issueEvent, out Md5Hash hash)
```

AST · строки 187–214

```
190 Объявляет — string? summary = GetSummaryProperty(issueEvent);
192 Если summary != null && s_unspecificSummaries.Any(k => summary.Contains(k, StringComparison.InvariantCultureIgnoreCase))
194   Записывает в summary значение null
196 Объявляет — string sanitized = summary ?? issueEvent.Render();
197 Записывает в sanitized значение String.Join("\n", sanitized.Split("\n", MaxLines + 1).Take(MaxLines))
198 Записывает в sanitized значение sanitized.Length > MaxMessageLength ? sanitized.Substring(0, MaxMessageLength) : sanitized
199 Записывает в sanitized значение sanitized.Trim().ToUpperInvariant()
200 Записывает в sanitized значение Regex.Replace(sanitized, @"(?:(?<![A-Z])|HTTPS*:)(?:[A-Z]:|[/\\])[\w/\\.:+?=%-]+", "{path}")
201 Записывает в sanitized значение Regex.Replace(sanitized, @"0X[0-9A-F]+", "H")
202 Записывает в sanitized значение Regex.Replace(sanitized, @"\d[\d.,:]*", "n")
204 Если sanitized.Length > 30
206   Записывает в hash значение Md5Hash.Compute(Encoding.UTF8.GetBytes(sanitized))
207   Возвращает true
210 Иначе
211   Записывает в hash значение Md5Hash.Zero
212   Возвращает false
```

<a id="sym-13117"></a>

## EventHasCallstackProperty

Source/Programs/Shared/EpicGames.Horde/Issues/Handlers/GauntletIssueHandler.cs, строка 216 · method

```
EventHasCallstackProperty(IssueEvent issueEvent)
```

AST · строки 216–219

```
218 Возвращает issueEvent.Lines.Any(x => FindNestedPropertyOfType(x, CallstackLogType) != null)
```

<a id="sym-13118"></a>

## GetSummaryProperty

Source/Programs/Shared/EpicGames.Horde/Issues/Handlers/GauntletIssueHandler.cs, строка 221 · method

```
GetSummaryProperty(IssueEvent issueEvent)
```

AST · строки 221–247

```
223 Объявляет — StringBuilder? summary = null;
224 Перебор — foreach (JsonLogEvent logEvent in issueEvent.Lines)
226   Объявляет — JsonProperty? property = FindNestedPropertyOfType(logEvent, SummaryLogType);
227   Если property != null
229     Обновляет summary операцией ??= с new()
230     Объявляет — JsonElement value = property.Value.Value;
231     Если value.ValueKind == JsonValueKind.String // handle LogValue type || (value.TryGetProperty(LogEventPropertyName.Text.Span, out value) && value.ValueKind == JsonValueKind.String)
235       Вызывает summary.Append(value.GetString() + '\n')
236       Переходит к следующей итерации — continue;
238     Вызывает summary.Append(value.ToString() + '\n')
240   Иначе
240     Если summary != null
243       Возвращает summary.ToString()
246 Возвращает summary?.ToString()
```

<a id="sym-13119"></a>

## FindNestedPropertyOfType

Source/Programs/Shared/EpicGames.Horde/Issues/Handlers/GauntletIssueHandler.cs, строка 249 · method

```
FindNestedPropertyOfType(JsonLogEvent logEvent, string searchType)
```

AST · строки 249–270

```
251 Объявляет — JsonElement line = JsonDocument.Parse(logEvent.Data).RootElement;
252 Объявляет — JsonElement properties;
253 Если line.TryGetProperty("properties", out properties) && properties.ValueKind == JsonValueKind.Object
255   Перебор — foreach (JsonProperty property in properties.EnumerateObject())
257     Если property.Name.StartsWith(searchType, StringComparison.OrdinalIgnoreCase)
260       Если property.Name.Length > searchType.Length && property.Name.Substring(searchType.Length, 1) != "$"
262         Переходит к следующей итерации — continue;
264       Возвращает property
269 Возвращает null
```

<a id="sym-13120"></a>

## HandleEvent

Source/Programs/Shared/EpicGames.Horde/Issues/Handlers/GauntletIssueHandler.cs, строка 273 · method

```
HandleEvent(IssueEvent issueEvent)
```

AST · строки 273–356

```
275 Если issueEvent.EventId != null && IsMatchingEventId(issueEvent.EventId.Value)
277   Если s_skipGauntletEvents.Contains(issueEvent.EventId.Value)
280     Возвращает true
283   Объявляет — bool hasCallstack = EventHasCallstackProperty(issueEvent);
285   Если issueEvent.Severity == LogLevel.Warning && !hasCallstack
290     Возвращает true
293   Объявляет — bool isSevereEvent = s_knownSevereGauntletEvents.Contains(issueEvent.EventId.Value);
294   Объявляет — bool isTestEvent = !isSevereEvent && s_knownTestGauntletEvents.Contains(issueEvent.EventId.Value);
295   Объявляет — bool isErrorEvent = issueEvent.Severity >= LogLevel.Error;
296   Если (_wasSevereEventReported && !isSevereEvent) || (_wasTestEventReported && !isTestEvent && !isSevereEvent) || (_wasErrorEventReported && !isErrorEvent)
300     Возвращает true
303   Объявляет — bool isEnsure = false;
304   Если hasCallstack
306     Объявляет — string rendered = issueEvent.Render();
307     Если issueEvent.Render().Contains("Ensure condition failed", StringComparison.OrdinalIgnoreCase)
309       Записывает в isEnsure значение true
313   Объявляет — string callstack = isEnsure ? "ensure callstack" : "callstack";
315   Объявляет — string summaryTemplate = hasCallstack ? "Automation {Meta:GauntletType} " + callstack + " {Severity} in {Meta:Node}" : "Automation {Meta:GauntletType} {Severity} in {Meta:Node}";
317   Объявляет — string gauntletType = GetEventPrefix(issueEvent.EventId!.Value);
318   Объявляет — IssueEventGroup issue = new($"Gauntlet:{gauntletType}", summaryTemplate, IssueChangeFilter.All);
319   Вызывает issue.Events.Add(issueEvent)
320   Вызывает GetHash(issueEvent, issue.Keys, issue.Metadata, hasCallstack)
321   Вызывает issue.Metadata.Add("GauntletType", gauntletType)
322   Если hasCallstack
324     Объявляет — string? hash = issue.Metadata.FindValues("Hash").FirstOrDefault();
325     Записывает в issue.Type значение $"{issue.Type}:with-callstack:{hash}"
328   Если isErrorEvent && !_wasErrorEventReported
332     Вызывает _issues.RemoveAll((issue) => issue.Events.Any(x => x.Severity <= LogLevel.Warning))
333     Записывает в _wasErrorEventReported значение true
336   Если isSevereEvent
340     Вызывает _issues.RemoveAll((issue) => !issue.Events.Any(x => s_knownSevereGauntletEvents.Contains(x.EventId!.Value)))
341     Записывает в _wasSevereEventReported значение true
343   Иначе
343     Если isTestEvent && !_wasTestEventReported
347       Вызывает _issues.RemoveAll((issue) => !issue.Events.Any(x => s_knownTestGauntletEvents.Contains(x.EventId!.Value)))
348       Записывает в _wasTestEventReported значение true
351   Вызывает _issues.Add(issue)
353   Возвращает true
355 Возвращает false
```

<a id="sym-13121"></a>

## GetIssues

Source/Programs/Shared/EpicGames.Horde/Issues/Handlers/GauntletIssueHandler.cs, строка 359 · method

```
GetIssues()
```

AST · строки 359–359

```
359 Результат выражения — _issues
```

<a id="sym-13122"></a>

## IsGeneralEventId

Source/Programs/Shared/EpicGames.Horde/Issues/Handlers/HashedIssueHandler.cs, строка 38 · method

```
IsGeneralEventId(EventId eventId)
```

AST · строки 38–41

```
40 Возвращает s_knownGeneralEvents.Contains(eventId) || (eventId.Id >= KnownLogEvents.Systemic.Id && eventId.Id <= KnownLogEvents.Systemic_Max.Id)
```

<a id="sym-13123"></a>

## HandleEvent

Source/Programs/Shared/EpicGames.Horde/Issues/Handlers/HashedIssueHandler.cs, строка 47 · method

```
HandleEvent(IssueEvent logEvent)
```

AST · строки 47–51

```
49 Вызывает _issueEvents.Add(logEvent)
50 Возвращает true
```

<a id="sym-13124"></a>

## GetLogChannel

Source/Programs/Shared/EpicGames.Horde/Issues/Handlers/HashedIssueHandler.cs, строка 57 · method

```
GetLogChannel(IssueEvent logEvent)
```

AST · строки 57–93

```
59 Защищённый блок — try
62   Объявляет — string? channel = null;
64   Перебор — foreach (JsonLogEvent line in logEvent.Lines)
66     Объявляет — using JsonDocument document = JsonDocument.Parse(line.Data);
68     Объявляет — string? channelType;
69     Объявляет — string? channelText;
70     Если document.RootElement.TryGetNestedProperty("properties._channel.$type", out channelType) && document.RootElement.TryGetNestedProperty("properties._channel.$text", out channelText)
72       Если channelType != "Channel"
74         Переходит к следующей итерации — continue;
77       Записывает в channel значение channelText
79       Если !String.IsNullOrEmpty(channel)
81         Выходит из ближайшего цикла или switch — break;
86   Возвращает channel
89   Обработчик исключения — catch
91     Возвращает null
```

<a id="sym-13125"></a>

## GetIssues

Source/Programs/Shared/EpicGames.Horde/Issues/Handlers/HashedIssueHandler.cs, строка 96 · method

```
GetIssues()
```

AST · строки 96–230

```
98 Объявляет — List<IssueEventGroup> issues = [];
101 Объявляет — bool allGeneral = _issueEvents.FirstOrDefault(stepEvent => stepEvent.EventId == null || !IsGeneralEventId(stepEvent.EventId.Value)) == null;
103 Объявляет — Dictionary<string, List<IssueEvent>> fingerEvents = [];
104 Объявляет — Dictionary<IssueEvent, string?> eventScopes = [];
106 Перебор — foreach (IssueEvent stepEvent in _issueEvents)
108   Объявляет — string? channelGroup = null;
109   Если _context.ChannelGroups.Count > 0
111     Объявляет — string? channel = GetLogChannel(stepEvent);
112     Вызывает eventScopes.Add(stepEvent, channel)
113     Если !String.IsNullOrEmpty(channel)
115       Вызывает _context.ChannelGroups.TryGetValue(channel, out channelGroup)
119   Объявляет — string fingerprint = "Hashed";
121   Если !String.IsNullOrEmpty(channelGroup)
123     Обновляет fingerprint операцией += с $":{channelGroup}"
126   Объявляет — List<IssueEvent>? events = null;
127   Если !fingerEvents.TryGetValue(fingerprint, out events)
129     Записывает в events значение []
130     Вызывает fingerEvents.Add(fingerprint, events)
133   Вызывает events.Add(stepEvent)
136 Перебор — foreach (KeyValuePair<string, List<IssueEvent>> item in fingerEvents)
138   Объявляет — string fingerprintType = item.Key;
140   Объявляет — IssueEventGroup? genericFingerprint = null;
141   Объявляет — IssueEventGroup? genericErrorsFingerprint = null;
142   Объявляет — HashSet<Md5Hash> hashes = [];
144   Перебор — foreach (IssueEvent stepEvent in item.Value)
146     Объявляет — string hashSource = stepEvent.Render();
150     Объявляет — string? crashSummary = GetStringProperty(stepEvent, "CrashSummary");
151     Если crashSummary != null
153       Записывает в hashSource значение crashSummary
156     Объявляет — string? channel = null;
157     Вызывает eventScopes.TryGetValue(stepEvent, out channel)
159     Если !allGeneral && stepEvent.EventId != null
163       Если IsGeneralEventId(stepEvent.EventId.Value)
165         Обновляет hashSource операцией += с $"step:{_context.StreamId}:{_context.TemplateId}"
169     Объявляет — string summaryTemplate = channel == null ? "{Severity} in {Meta:Node}" : "{Meta:Channel} {Severity} in {Meta:Node}";
171     Если hashes.Count < 25 && TryGetHash(hashSource, out Md5Hash hash)
173       Вызывает hashes.Add(hash)
175       Объявляет — IssueEventGroup issue = new(fingerprintType, summaryTemplate, IssueChangeFilter.All);
176       Вызывает issue.Events.Add(stepEvent)
177       Вызывает issue.Keys.AddHash(hash)
178       Вызывает stepEvent.AuditLogger?.LogDebug("Fingerprint key: '{Key}' generated from event: '{Event}'", hash, stepEvent.Render())
179       Вызывает AddFileMetadata(issue, stepEvent)
180       Вызывает issue.Metadata.Add("Node", _context.NodeName)
181       Если !String.IsNullOrEmpty(channel)
183         Вызывает issue.Metadata.Add("Channel", channel)
185       Вызывает issues.Add(issue)
188     Иначе
189       Если stepEvent.Severity == LogLevel.Error || stepEvent.Severity == LogLevel.Critical
191         Если genericErrorsFingerprint == null
193           Записывает в genericErrorsFingerprint значение new IssueEventGroup(fingerprintType, summaryTemplate, IssueChangeFilter.All)
194           Вызывает genericErrorsFingerprint.Keys.Add(IssueKey.FromStepAndSeverity(_context.StreamId, _context.TemplateId, _context.NodeName, LogLevel.Error))
195           Вызывает stepEvent.AuditLogger?.LogDebug("Fingerprint key: '{Key}' generated from event: '{Event}'", IssueKey.FromStepAndSeverity(_context.StreamId, _context.TemplateId, _context.NodeName, LogLevel.Error), stepEvent.Render())
196           Вызывает genericErrorsFingerprint.Metadata.Add("Node", _context.NodeName)
197           Если !String.IsNullOrEmpty(channel)
199             Вызывает genericErrorsFingerprint.Metadata.Add("Channel", channel)
202           Вызывает issues.Add(genericErrorsFingerprint)
204         Вызывает genericErrorsFingerprint.Events.Add(stepEvent)
205         Вызывает AddFileMetadata(genericErrorsFingerprint, stepEvent)
208       Иначе
209         Если genericFingerprint == null
211           Записывает в genericFingerprint значение new IssueEventGroup(fingerprintType, summaryTemplate, IssueChangeFilter.All)
212           Вызывает genericFingerprint.Keys.Add(IssueKey.FromStep(_context.StreamId, _context.TemplateId, _context.NodeName))
213           Вызывает stepEvent.AuditLogger?.LogDebug("Fingerprint key: '{Key}' generated from event: '{Event}'", IssueKey.FromStep(_context.StreamId, _context.TemplateId, _context.NodeName), stepEvent.Render())
214           Вызывает genericFingerprint.Metadata.Add("Node", _context.NodeName)
215           Если !String.IsNullOrEmpty(channel)
217             Вызывает genericFingerprint.Metadata.Add("Channel", channel)
220           Вызывает issues.Add(genericFingerprint)
222         Вызывает genericFingerprint.Events.Add(stepEvent)
223         Вызывает AddFileMetadata(genericFingerprint, stepEvent)
229 Возвращает issues
```

<a id="sym-13126"></a>

## GetStringProperty

Source/Programs/Shared/EpicGames.Horde/Issues/Handlers/HashedIssueHandler.cs, строка 235 · method

```
GetStringProperty(IssueEvent logEvent, string propertyName)
```

AST · строки 235–256

```
237 Защищённый блок — try
239   Перебор — foreach (JsonLogEvent line in logEvent.Lines)
241     Объявляет — using JsonDocument document = JsonDocument.Parse(line.Data);
242     Если document.RootElement.TryGetProperty("properties", out JsonElement properties) && properties.ValueKind == JsonValueKind.Object && properties.TryGetProperty(propertyName, out JsonElement value) && value.ValueKind == JsonValueKind.String
247       Возвращает value.GetString()
251   Обработчик исключения — catch
255 Возвращает null
```

<a id="sym-13127"></a>

## AddFileMetadata

Source/Programs/Shared/EpicGames.Horde/Issues/Handlers/HashedIssueHandler.cs, строка 258 · method

```
AddFileMetadata(IssueEventGroup issue, IssueEvent stepEvent)
```

AST · строки 258–287

```
260 Защищённый блок — try
262   Перебор — foreach (JsonLogEvent line in stepEvent.Lines)
264     Объявляет — using JsonDocument document = JsonDocument.Parse(line.Data);
265     Объявляет — JsonElement properties;
266     Если document.RootElement.TryGetProperty("properties", out properties) && properties.ValueKind == JsonValueKind.Object
268       Перебор — foreach (JsonProperty property in properties.EnumerateObject())
270         Если property.NameEquals("file") && property.Value.ValueKind == JsonValueKind.String
272           Объявляет — string file = property.Value.GetString()!;
273           Объявляет — int endIdx = file.LastIndexOfAny(['/', '\\']) + 1;
274           Объявляет — string fileName = file.Substring(endIdx);
276           Вызывает issue.Metadata.Add("File", fileName)
277           Вызывает stepEvent.AuditLogger?.LogDebug("Metadata added for file: '{File}'", fileName)
283   Обработчик исключения — catch (System.Exception ex)
285     Вызывает stepEvent.AuditLogger?.LogError("Exception adding file metadata to issue: '{Exception}'", ex)
```

<a id="sym-13128"></a>

## TryGetHash

Source/Programs/Shared/EpicGames.Horde/Issues/Handlers/HashedIssueHandler.cs, строка 289 · method

```
TryGetHash(string message, out Md5Hash hash)
```

AST · строки 289–308

```
291 Объявляет — string sanitized = message.ToUpperInvariant();
292 Записывает в sanitized значение Regex.Replace(sanitized, @"(?<![a-zA-Z])(?:[A-Z]:|/)[^ :]+[/\\]SYNC[/\\]", "{root}/")
293 Записывает в sanitized значение Regex.Replace(sanitized, @"0[xX][0-9a-fA-F]+", "H")
294 Записывает в sanitized значение Regex.Replace(sanitized, @"\d[\d.,:]*", "n")
295 Записывает в sanitized значение Regex.Replace(sanitized, @"\\", "/")
296 Записывает в sanitized значение Regex.Replace(sanitized, @"\[CookWorker \d{1,2}\]", "[CookWorker X]")
298 Если sanitized.Length > 30
300   Записывает в hash значение Md5Hash.Compute(Encoding.UTF8.GetBytes(sanitized))
301   Возвращает true
304 Иначе
305   Записывает в hash значение Md5Hash.Zero
306   Возвращает false
```

<a id="sym-13129"></a>

## IsMatchingEventId

Source/Programs/Shared/EpicGames.Horde/Issues/Handlers/IgnoredIssueHandler.cs, строка 28 · method

```
IsMatchingEventId(EventId eventId)
```

AST · строки 28–31

```
30 Возвращает s_handledEvents.Contains(eventId)
```

<a id="sym-13130"></a>

## IgnoredIssueHandler

Source/Programs/Shared/EpicGames.Horde/Issues/Handlers/IgnoredIssueHandler.cs, строка 38 · method

```
IgnoredIssueHandler()
```

Границы Ctags · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-13131"></a>

## HandleEvent

Source/Programs/Shared/EpicGames.Horde/Issues/Handlers/IgnoredIssueHandler.cs, строка 41 · method

```
HandleEvent(IssueEvent logEvent)
```

AST · строки 41–52

```
43 Если logEvent.EventId != null
45   Если IsMatchingEventId(logEvent.EventId.Value)
47     Вызывает logEvent.AuditLogger?.LogDebug("IgnoreIssueHandler matched event: '{Event}'", logEvent.Render())
48     Возвращает true
51 Возвращает false
```

<a id="sym-13132"></a>

## GetIssues

Source/Programs/Shared/EpicGames.Horde/Issues/Handlers/IgnoredIssueHandler.cs, строка 55 · method

```
GetIssues()
```

AST · строки 55–55

```
55 Результат выражения — _issues
```

<a id="sym-13133"></a>

## HasLocalizationKey

Source/Programs/Shared/EpicGames.Horde/Issues/Handlers/LocalizationIssueHandler.cs, строка 30 · method

```
HasLocalizationKey()
```

AST · строки 30–30

```
30 Возвращает !System.String.IsNullOrEmpty(_localizationKey)
```

<a id="sym-13134"></a>

## GetNamespaceKeyString

Source/Programs/Shared/EpicGames.Horde/Issues/Handlers/LocalizationIssueHandler.cs, строка 31 · method

```
GetNamespaceKeyString()
```

AST · строки 31–31

```
31 Возвращает HasLocalizationKey() ? _localizationNamespace + "," + _localizationKey : ""
```

<a id="sym-13135"></a>

## HasFile

Source/Programs/Shared/EpicGames.Horde/Issues/Handlers/LocalizationIssueHandler.cs, строка 33 · method

```
HasFile()
```

AST · строки 33–33

```
33 Возвращает !System.String.IsNullOrEmpty(_file)
```

<a id="sym-13136"></a>

## HasConflictFile

Source/Programs/Shared/EpicGames.Horde/Issues/Handlers/LocalizationIssueHandler.cs, строка 34 · method

```
HasConflictFile()
```

AST · строки 34–34

```
34 Возвращает !System.String.IsNullOrEmpty(_conflictFile)
```

<a id="sym-13137"></a>

## HasAnyFile

Source/Programs/Shared/EpicGames.Horde/Issues/Handlers/LocalizationIssueHandler.cs, строка 35 · method

```
HasAnyFile()
```

AST · строки 35–35

```
35 Возвращает HasFile() || HasConflictFile()
```

<a id="sym-13138"></a>

## LocalizationIssueHandler

Source/Programs/Shared/EpicGames.Horde/Issues/Handlers/LocalizationIssueHandler.cs, строка 48 · method

```
LocalizationIssueHandler(IssueHandlerContext context)
```

Границы Ctags · строки 48–52

```
50 Записывает в _context значение context
51 Записывает в _issuesWithoutClearSuspects значение CreateNewIssueGroup()
```

<a id="sym-13139"></a>

## IsMaskedEventId

Source/Programs/Shared/EpicGames.Horde/Issues/Handlers/LocalizationIssueHandler.cs, строка 69 · method

```
IsMaskedEventId(EventId eventId)
```

AST · строки 69–72

```
71 Возвращает eventId == KnownLogEvents.ExitCode
```

<a id="sym-13140"></a>

## CreateNewIssueGroup

Source/Programs/Shared/EpicGames.Horde/Issues/Handlers/LocalizationIssueHandler.cs, строка 74 · method

```
CreateNewIssueGroup()
```

AST · строки 74–93

```
76 Объявляет — string localizationIssueGroup = "Localization";
77 Объявляет — string localizationSummaryTemplate = System.String.Format("{0}Localization {{Severity}}{1}", System.String.IsNullOrEmpty(_context.NodeName) ? "" : "{Meta:Node}: ", System.String.IsNullOrEmpty(_context.StreamId.ToString()) ? "" : " in {Meta:Stream}");
81 Объявляет — IssueEventGroup newIssueGroup = new(localizationIssueGroup, localizationSummaryTemplate, IssueChangeFilter.All);
83 Если !System.String.IsNullOrEmpty(_context.NodeName)
85   Вызывает newIssueGroup.Metadata.Add("Node", _context.NodeName)
87 Если !System.String.IsNullOrEmpty(_context.StreamId.ToString())
89   Вызывает newIssueGroup.Metadata.Add("Stream", _context.StreamId.ToString())
92 Возвращает newIssueGroup
```

<a id="sym-13141"></a>

## AddLocalizationIssueKeys

Source/Programs/Shared/EpicGames.Horde/Issues/Handlers/LocalizationIssueHandler.cs, строка 100 · method

```
AddLocalizationIssueKeys(HashSet<IssueKey> keys, LocalizationData data)
```

AST · строки 100–116

```
102 Если data.HasFile()
104   Вызывает keys.AddSourceFile(data._file, IssueKeyType.File)
107 Если data.HasConflictFile()
109   Вызывает keys.AddSourceFile(data._conflictFile, IssueKeyType.File)
112 Если data.HasLocalizationKey()
114   Вызывает keys.Add(new IssueKey(data.GetNamespaceKeyString(), IssueKeyType.None))
```

<a id="sym-13142"></a>

## GetLocalizationData

Source/Programs/Shared/EpicGames.Horde/Issues/Handlers/LocalizationIssueHandler.cs, строка 122 · method

```
GetLocalizationData(IssueEvent issueEvent)
```

AST · строки 122–184

```
124 Объявляет — LocalizationData data = new();
126 Перебор — foreach (JsonLogEvent line in issueEvent.Lines)
128   Объявляет — JsonDocument document = JsonDocument.Parse(line.Data);
130   Объявляет — JsonElement properties;
131   Если document.RootElement.TryGetProperty("properties", out properties) && properties.ValueKind == JsonValueKind.Object
133     Перебор — foreach (JsonProperty property in properties.EnumerateObject())
135       Если property.NameEquals("file") && property.Value.ValueKind == JsonValueKind.String
137         Записывает в data._file значение property.Value.GetString()!
139       Иначе
139         Если property.NameEquals("line") && property.Value.ValueKind == JsonValueKind.Number
141           Записывает в data._line значение property.Value.GetInt32()
143         Иначе
143           Если property.NameEquals("location") && property.Value.ValueKind == JsonValueKind.String
145             Записывает в data._location значение property.Value.GetString()!
147           Иначе
147             Если property.NameEquals("locNamespace") && property.Value.ValueKind == JsonValueKind.String
149               Записывает в data._localizationNamespace значение property.Value.GetString()!
152             Иначе
152               Если (property.NameEquals("locKey") || property.NameEquals("locID")) && property.Value.ValueKind == JsonValueKind.String
154                 Записывает в data._localizationKey значение property.Value.GetString()!
156               Иначе
156                 Если property.NameEquals("conflictFile") && property.Value.ValueKind == JsonValueKind.String
158                   Записывает в data._conflictFile значение property.Value.GetString()!
160                 Иначе
160                   Если property.NameEquals("conflictLine") && property.Value.ValueKind == JsonValueKind.Number
162                     Записывает в data._conflictLine значение property.Value.GetInt32()
164                   Иначе
164                     Если property.NameEquals("conflictLocation") && property.Value.ValueKind == JsonValueKind.String
166                       Записывает в data._conflictLocation значение property.Value.GetString()!
168                     Иначе
168                       Если property.NameEquals("conflictLocNamespace") && property.Value.ValueKind == JsonValueKind.String
170                         Записывает в data._conflictLocalizationNamespace значение property.Value.GetString()!
172                       Иначе
172                         Если property.NameEquals("conflictLocKey") && property.Value.ValueKind == JsonValueKind.String
174                           Записывает в data._conflictLocalizationKey значение property.Value.GetString()!
180 Вызывает ConvertLocationToFile(data)
181 Вызывает RemoveFilesExtension(data)
183 Возвращает data
```

<a id="sym-13143"></a>

## ConvertLocationToFile

Source/Programs/Shared/EpicGames.Horde/Issues/Handlers/LocalizationIssueHandler.cs, строка 190 · method

```
ConvertLocationToFile(LocalizationData data)
```

AST · строки 190–218

```
192 Защищённый блок — try
194   Если !System.String.IsNullOrEmpty(data._location)
197     Объявляет — int startExtensionIndex = data._location.IndexOf('.', System.StringComparison.Ordinal);
198     Если startExtensionIndex > 0 && System.String.IsNullOrEmpty(data._file)
200       Записывает в data._file значение data._location.Substring(0, startExtensionIndex)
203   Если !System.String.IsNullOrEmpty(data._conflictLocation)
206     Объявляет — int startExtensionIndex = data._conflictLocation.IndexOf('.', System.StringComparison.Ordinal);
207     Если startExtensionIndex > 0 && System.String.IsNullOrEmpty(data._conflictFile)
209       Записывает в data._conflictFile значение data._conflictLocation.Substring(0, startExtensionIndex)
213   Обработчик исключения — catch
215     Записывает в data._file значение ""
216     Записывает в data._conflictFile значение ""
```

<a id="sym-13144"></a>

## RemoveFilesExtension

Source/Programs/Shared/EpicGames.Horde/Issues/Handlers/LocalizationIssueHandler.cs, строка 224 · method

```
RemoveFilesExtension(LocalizationData data)
```

AST · строки 224–244

```
226 Если !System.String.IsNullOrEmpty(data._file)
229   Объявляет — int startExtensionIndex = data._file.IndexOf('.', System.StringComparison.Ordinal);
230   Если startExtensionIndex > 0
232     Записывает в data._file значение data._file.Substring(0, startExtensionIndex)
235 Если !System.String.IsNullOrEmpty(data._conflictFile)
238   Объявляет — int startExtensionIndex = data._conflictFile.IndexOf('.', System.StringComparison.Ordinal);
239   Если startExtensionIndex > 0
241     Записывает в data._conflictFile значение data._conflictFile.Substring(0, startExtensionIndex)
```

<a id="sym-13145"></a>

## HandleEvent

Source/Programs/Shared/EpicGames.Horde/Issues/Handlers/LocalizationIssueHandler.cs, строка 247 · method

```
HandleEvent(IssueEvent issueEvent)
```

AST · строки 247–289

```
249 Если issueEvent.EventId != null
251   Объявляет — EventId eventId = issueEvent.EventId.Value;
252   Если IsMatchingEventId(eventId)
254     Объявляет — LocalizationData data = GetLocalizationData(issueEvent);
256     Объявляет — IssueEventGroup issueGroup;
257     Если data.HasAnyFile()
260       Записывает в issueGroup значение CreateNewIssueGroup()
263     Иначе
267       Записывает в issueGroup значение _issuesWithoutClearSuspects
271     Вызывает issueGroup.Events.Add(issueEvent)
273     Вызывает AddLocalizationIssueKeys(issueGroup.Keys, data)
275     Если issueGroup.Keys.Count > 0 && !_issues.Contains(issueGroup)
277       Вызывает _issues.Add(issueGroup)
278       Вызывает issueEvent.AuditLogger?.LogDebug("{IssueType} issue added for event: '{Event}'", issueGroup.Type, issueEvent.Render())
281     Возвращает true
283   Иначе
283     Если _issues.Count > 0 && IsMaskedEventId(eventId)
285       Возвращает true
288 Возвращает false
```

<a id="sym-13146"></a>

## GetIssues

Source/Programs/Shared/EpicGames.Horde/Issues/Handlers/LocalizationIssueHandler.cs, строка 292 · method

```
GetIssues()
```

AST · строки 292–292

```
292 Результат выражения — _issues
```

<a id="sym-13147"></a>

## IsMatchingEventId

Source/Programs/Shared/EpicGames.Horde/Issues/Handlers/PerforceCaseIssueHandler.cs, строка 25 · method

```
IsMatchingEventId(EventId eventId)
```

AST · строки 25–28

```
27 Возвращает eventId == KnownLogEvents.AutomationTool_PerforceCase
```

<a id="sym-13148"></a>

## HandleEvent

Source/Programs/Shared/EpicGames.Horde/Issues/Handlers/PerforceCaseIssueHandler.cs, строка 31 · method

```
HandleEvent(IssueEvent issueEvent)
```

AST · строки 31–44

```
33 Если issueEvent.EventId != null && IsMatchingEventId(issueEvent.EventId.Value)
35   Объявляет — IssueEventGroup issue = new("PerforceCase", "Inconsistent case for {Files}", IssueChangeFilter.All);
36   Вызывает issue.Events.Add(issueEvent)
37   Вызывает issue.Keys.AddDepotPaths(issueEvent)
38   Вызывает _issues.Add(issue)
39   Вызывает issueEvent.AuditLogger?.LogDebug("{IssueType} issue added for event: '{Event}'", issue.Type, issueEvent.Render())
41   Возвращает true
43 Возвращает false
```

<a id="sym-13149"></a>

## GetIssues

Source/Programs/Shared/EpicGames.Horde/Issues/Handlers/PerforceCaseIssueHandler.cs, строка 47 · method

```
GetIssues()
```

AST · строки 47–47

```
47 Результат выражения — _issues
```

<a id="sym-13150"></a>

## FindAnnotation

Source/Programs/Shared/EpicGames.Horde/Issues/Handlers/SanitizerIssueHandler.cs, строка 39 · method

```
FindAnnotation(IssueEvent issueEvent, Utf8String annotation, ref string result)
```

AST · строки 39–51

```
41 Перебор — foreach (JsonProperty property in issueEvent.Lines.SelectMany(x => x.FindPropertiesOfType(annotation)))
43   Объявляет — JsonElement value;
44   Если property.Value.TryGetProperty(LogEventPropertyName.Text.Span, out value) && value.ValueKind == JsonValueKind.String
46     Записывает в result значение value.GetString() ?? ""
47     Возвращает true
50 Возвращает false
```

<a id="sym-13151"></a>

## HandleEvent

Source/Programs/Shared/EpicGames.Horde/Issues/Handlers/SanitizerIssueHandler.cs, строка 54 · method

```
HandleEvent(IssueEvent issueEvent)
```

AST · строки 54–83

```
56 Объявляет — int eventIdValue = (issueEvent.EventId.HasValue ? issueEvent.EventId.Value.Id : 0) - KnownLogEvents.Sanitizer.Id;
57 Объявляет — bool bIsSanitizerEvent = eventIdValue >= 0 && eventIdValue < 100;
58 Если bIsSanitizerEvent
60   Объявляет — string summaryReason = "error";
61   Объявляет — string summaryFile = "";
62   Объявляет — string sanitizerName = "";
64   Вызывает FindAnnotation(issueEvent, s_summaryReasonAnnotation, ref summaryReason)
65   Вызывает FindAnnotation(issueEvent, s_summarySourceFileAnnotation, ref summaryFile)
66   Вызывает FindAnnotation(issueEvent, s_sanitizerNameAnnotation, ref sanitizerName)
67   Объявляет — string fingerprint = $"{sanitizerName}Sanitizer:{summaryReason}:{summaryFile}";
69   Объявляет — IssueEventGroup issue = new(fingerprint, $"{{Meta:{s_sanitizerNameAnnotation}}} found '{{Meta:{s_summaryReasonAnnotation}}}' in {{Meta:{s_summarySourceFileAnnotation}}}", IssueChangeFilter.Code);
70   Вызывает issue.Keys.Add(sanitizerName, IssueKeyType.None)
71   Вызывает issue.Metadata.Add(s_sanitizerNameAnnotation.ToString(), sanitizerName)
72   Вызывает issue.Keys.Add(summaryReason, IssueKeyType.Note)
73   Вызывает issue.Metadata.Add(s_summaryReasonAnnotation.ToString(), summaryReason)
74   Вызывает issue.Keys.AddSourceFile(summaryFile, IssueKeyType.File)
75   Вызывает issue.Metadata.Add(s_summarySourceFileAnnotation.ToString(), summaryFile)
76   Вызывает issue.Events.Add(issueEvent)
78   Вызывает _issues.Add(issue)
79   Вызывает issueEvent.AuditLogger?.LogDebug("{IssueType} issue added for event: '{Event}'", issue.Type, issueEvent.Render())
80   Возвращает true
82 Возвращает false
```

<a id="sym-13152"></a>

## GetIssues

Source/Programs/Shared/EpicGames.Horde/Issues/Handlers/SanitizerIssueHandler.cs, строка 86 · method

```
GetIssues()
```

AST · строки 86–86

```
86 Результат выражения — _issues
```

<a id="sym-13153"></a>

## HandleEvent

Source/Programs/Shared/EpicGames.Horde/Issues/Handlers/ScopedIssueHandler.cs, строка 33 · method

```
HandleEvent(IssueEvent logEvent)
```

AST · строки 33–84

```
35 Объявляет — string? scope = null;
37 Перебор — foreach (JsonLogEvent line in logEvent.Lines)
39   Объявляет — JsonDocument document = JsonDocument.Parse(line.Data);
41   Объявляет — string? channelType;
42   Объявляет — string? channelText;
43   Если document.RootElement.TryGetNestedProperty("properties.channel.$type", out channelType) && document.RootElement.TryGetNestedProperty("properties.channel.$text", out channelText)
45     Если channelType != "Channel" || !channelText.StartsWith("Log", StringComparison.Ordinal)
47       Записывает в scope значение null
48       Выходит из ближайшего цикла или switch — break;
51     Если scope != null && scope != channelText
53       Записывает в scope значение null
54       Выходит из ближайшего цикла или switch — break;
57     Записывает в scope значение channelText
61 Если scope == null
63   Возвращает false
66 Объявляет — string fingerprintType = $"Scoped:{scope}";
68 Объявляет — string hashSource = logEvent.Render();
70 Если TryGetHash(hashSource, out Md5Hash hash)
72   Объявляет — IssueEventGroup issue = new(fingerprintType, "{Severity} in {Meta:Node} - {Meta:Scope}", IssueChangeFilter.All);
73   Вызывает issue.Events.Add(logEvent)
74   Вызывает issue.Keys.Add(IssueKey.FromHash(hash))
75   Вызывает issue.Metadata.Add(NodeName, _context.NodeName)
76   Вызывает issue.Metadata.Add(ScopeName, scope)
77   Вызывает _issues.Add(issue)
78   Вызывает logEvent.AuditLogger?.LogDebug("{IssueType} issue added for event: '{Event}'", issue.Type, logEvent.Render())
80   Возвращает true
83 Возвращает false
```

<a id="sym-13154"></a>

## GetIssues

Source/Programs/Shared/EpicGames.Horde/Issues/Handlers/ScopedIssueHandler.cs, строка 87 · method

```
GetIssues()
```

AST · строки 87–87

```
87 Результат выражения — _issues
```

<a id="sym-13155"></a>

## TryGetHash

Source/Programs/Shared/EpicGames.Horde/Issues/Handlers/ScopedIssueHandler.cs, строка 89 · method

```
TryGetHash(string message, out Md5Hash hash)
```

AST · строки 89–98

```
91 Объявляет — string sanitized = message.ToUpperInvariant();
92 Записывает в sanitized значение Regex.Replace(sanitized, @"(?<![a-zA-Z])(?:[A-Z]:|/)[^ :]+[/\\]SYNC[/\\]", "{root}/")
93 Записывает в sanitized значение Regex.Replace(sanitized, @"0[xX][0-9a-fA-F]+", "H")
94 Записывает в sanitized значение Regex.Replace(sanitized, @"\d[\d.,:]*", "n")
96 Записывает в hash значение Md5Hash.Compute(Encoding.UTF8.GetBytes(sanitized))
97 Возвращает true
```

<a id="sym-13156"></a>

## HandleEvent

Source/Programs/Shared/EpicGames.Horde/Issues/Handlers/ShaderIssueHandler.cs, строка 32 · method

```
HandleEvent(IssueEvent logEvent)
```

AST · строки 32–72

```
34 Если logEvent.EventId.HasValue
36   Объявляет — EventId eventId = logEvent.EventId.Value;
37   Если IsMatchingEventId(eventId)
42     Объявляет — string? materialPath = TryGetMaterialPath(logEvent);
44     Объявляет — IssueEventGroup issue;
45     Если materialPath != null
48       Записывает в issue значение new IssueEventGroup("Shader", "Shader compile {Severity} in {Meta:Material}", IssueChangeFilter.Code)
49       Вызывает issue.Keys.Add(new IssueKey(materialPath, IssueKeyType.File))
50       Вызывает issue.Metadata.Add("Material", GetMaterialDisplayName(materialPath))
51       Вызывает logEvent.AuditLogger?.LogDebug("{IssueType} issue added for material '{Material}': '{Event}'", issue.Type, materialPath, logEvent.Render())
54     Иначе
56       Записывает в issue значение new IssueEventGroup("Shader", "Shader compile {Severity} in {Files}", IssueChangeFilter.Code)
57       Вызывает issue.Keys.AddSourceFiles(logEvent)
58       Вызывает logEvent.AuditLogger?.LogDebug("{IssueType} issue added for event: '{Event}'", issue.Type, logEvent.Render())
61     Вызывает issue.Events.Add(logEvent)
62     Вызывает _issues.Add(issue)
64     Возвращает true
66   Иначе
66     Если _issues.Count > 0 && IsMaskedEventId(eventId)
68       Возвращает true
71 Возвращает false
```

<a id="sym-13157"></a>

## TryGetMaterialPath

Source/Programs/Shared/EpicGames.Horde/Issues/Handlers/ShaderIssueHandler.cs, строка 78 · method

```
TryGetMaterialPath(IssueEvent logEvent)
```

AST · строки 78–99

```
80 Перебор — foreach (JsonLogEvent line in logEvent.Lines)
82   Защищённый блок — try
84     Объявляет — using JsonDocument document = JsonDocument.Parse(line.Data);
85     Если document.RootElement.TryGetProperty("properties", out JsonElement properties) && properties.ValueKind == JsonValueKind.Object && properties.TryGetProperty("material", out JsonElement materialElement) && materialElement.ValueKind == JsonValueKind.String
90       Возвращает materialElement.GetString()
93     Обработчик исключения — catch (JsonException)
98 Возвращает null
```

<a id="sym-13158"></a>

## GetMaterialDisplayName

Source/Programs/Shared/EpicGames.Horde/Issues/Handlers/ShaderIssueHandler.cs, строка 105 · method

```
GetMaterialDisplayName(string materialPath)
```

AST · строки 105–119

```
109 Объявляет — int lastSlash = materialPath.LastIndexOf('/');
110 Объявляет — string name = lastSlash >= 0 ? materialPath.Substring(lastSlash + 1) : materialPath;
112 Объявляет — int dotIndex = name.IndexOf('.', System.StringComparison.Ordinal);
113 Если dotIndex > 0
115   Записывает в name значение name.Substring(0, dotIndex)
118 Возвращает name
```

<a id="sym-13159"></a>

## GetIssues

Source/Programs/Shared/EpicGames.Horde/Issues/Handlers/ShaderIssueHandler.cs, строка 122 · method

```
GetIssues()
```

AST · строки 122–122

```
122 Результат выражения — _issues
```

<a id="sym-13160"></a>

## IsMatchingEventId

Source/Programs/Shared/EpicGames.Horde/Issues/Handlers/SymbolIssueHandler.cs, строка 27 · method

```
IsMatchingEventId(EventId eventId)
```

AST · строки 27–30

```
29 Возвращает eventId == KnownLogEvents.Linker_UndefinedSymbol || eventId == KnownLogEvents.Linker_DuplicateSymbol || eventId == KnownLogEvents.Linker
```

<a id="sym-13161"></a>

## IsMaskedEventId

Source/Programs/Shared/EpicGames.Horde/Issues/Handlers/SymbolIssueHandler.cs, строка 37 · method

```
IsMaskedEventId(EventId eventId)
```

AST · строки 37–40

```
39 Возвращает eventId == KnownLogEvents.ExitCode || eventId == KnownLogEvents.Systemic_Xge_BuildFailed
```

<a id="sym-13162"></a>

## HandleEvent

Source/Programs/Shared/EpicGames.Horde/Issues/Handlers/SymbolIssueHandler.cs, строка 43 · method

```
HandleEvent(IssueEvent issueEvent)
```

AST · строки 43–72

```
45 Если issueEvent.EventId != null
47   Объявляет — EventId eventId = issueEvent.EventId.Value;
48   Если IsMatchingEventId(eventId)
50     Объявляет — IssueEventGroup issue = new("Symbol", "{LegacySymbolIssueHandler}", IssueChangeFilter.Code);
51     Вызывает issue.Events.Add(issueEvent)
52     Вызывает issue.Keys.AddSymbols(issueEvent)
53     Вызывает issue.Metadata.Add(EventIdName, eventId.Id.ToString())
55     Если issue.Keys.Count > 0
57       Вызывает _issues.Add(issue)
58       Вызывает issueEvent.AuditLogger?.LogDebug("{IssueType} issue added for event: '{Event}'", issue.Type, issueEvent.Render())
59       Возвращает true
61     Если _issues.Count > 0
63       Возвращает true
66   Иначе
66     Если _issues.Count > 0 && IsMaskedEventId(eventId)
68       Возвращает true
71 Возвращает false
```

<a id="sym-13163"></a>

## GetIssues

Source/Programs/Shared/EpicGames.Horde/Issues/Handlers/SymbolIssueHandler.cs, строка 75 · method

```
GetIssues()
```

AST · строки 75–75

```
75 Результат выражения — _issues
```

<a id="sym-13164"></a>

## IsMatchingEventId

Source/Programs/Shared/EpicGames.Horde/Issues/Handlers/SystemicIssueHandler.cs, строка 28 · method

```
IsMatchingEventId(EventId eventId)
```

AST · строки 28–31

```
30 Возвращает s_knownSystemic.Contains(eventId) || (eventId.Id >= KnownLogEvents.Systemic.Id && eventId.Id <= KnownLogEvents.Systemic_Max.Id)
```

<a id="sym-13165"></a>

## HandleEvent

Source/Programs/Shared/EpicGames.Horde/Issues/Handlers/SystemicIssueHandler.cs, строка 43 · method

```
HandleEvent(IssueEvent logEvent)
```

AST · строки 43–71

```
45 Если logEvent.EventId != null
47   Если IsMatchingEventId(logEvent.EventId.Value)
49     Если _nonSystemicError
51       Возвращает true
54     Иначе
55       Объявляет — IssueEventGroup issue = new("Systemic", "Systemic {Severity} in {Nodes}", IssueChangeFilter.None);
56       Вызывает issue.Keys.Add(IssueKey.FromStep(_context.StreamId, _context.TemplateId, _context.NodeName))
57       Вызывает issue.Events.Add(logEvent)
58       Вызывает _issues.Add(issue)
59       Вызывает logEvent.AuditLogger?.LogDebug("Fingerprint key: '{Key}' generated from event: '{Event}'", $"{_context.StreamId}:{_context.NodeName}", logEvent.Render())
61       Возвращает true
64   Иначе
64     Если logEvent.Severity >= LogLevel.Error
67       Записывает в _nonSystemicError значение true
70 Возвращает false
```

<a id="sym-13166"></a>

## GetIssues

Source/Programs/Shared/EpicGames.Horde/Issues/Handlers/SystemicIssueHandler.cs, строка 74 · method

```
GetIssues()
```

AST · строки 74–74

```
74 Результат выражения — _issues
```

<a id="sym-13167"></a>

## HandleEvent

Source/Programs/Shared/EpicGames.Horde/Issues/Handlers/UnacceptableWordsIssueHandler.cs, строка 21 · method

```
HandleEvent(IssueEvent issueEvent)
```

AST · строки 21–34

```
23 Если issueEvent.EventId == KnownLogEvents.AutomationTool_UnacceptableWords
25   Объявляет — IssueEventGroup issue = new("UnacceptableWords", "Unacceptable words in {Files}", IssueChangeFilter.Code);
26   Вызывает issue.Events.Add(issueEvent)
27   Вызывает issue.Keys.AddSourceFiles(issueEvent)
28   Вызывает _issues.Add(issue)
29   Вызывает issueEvent.AuditLogger?.LogDebug("{IssueType} issue added for event: '{Event}'", issue.Type, issueEvent.Render())
31   Возвращает true
33 Возвращает false
```

<a id="sym-13168"></a>

## GetIssues

Source/Programs/Shared/EpicGames.Horde/Issues/Handlers/UnacceptableWordsIssueHandler.cs, строка 37 · method

```
GetIssues()
```

AST · строки 37–37

```
37 Результат выражения — _issues
```

<a id="sym-13169"></a>

## FindAnnotation

Source/Programs/Shared/EpicGames.Horde/Issues/Handlers/WorldLeakIssueHandler.cs, строка 39 · method

```
FindAnnotation(IssueEvent issueEvent, Utf8String annotation, ref string result)
```

AST · строки 39–51

```
41 Перебор — foreach (JsonProperty property in issueEvent.Lines.SelectMany(x => x.FindPropertiesOfType(annotation)))
43   Объявляет — JsonElement value;
44   Если property.Value.TryGetProperty(LogEventPropertyName.Text.Span, out value) && value.ValueKind == JsonValueKind.String
46     Записывает в result значение value.GetString() ?? ""
47     Возвращает true
50 Возвращает false
```

<a id="sym-13170"></a>

## HandleEvent

Source/Programs/Shared/EpicGames.Horde/Issues/Handlers/WorldLeakIssueHandler.cs, строка 54 · method

```
HandleEvent(IssueEvent issueEvent)
```

AST · строки 54–83

```
56 Объявляет — EventId? eventId = issueEvent.EventId;
57 Если eventId == KnownLogEvents.WorldLeak
59   Объявляет — string lingeringReference = "";
60   Объявляет — string firstObjectFlags = "";
61   Объявляет — string firstObjectText = "";
63   Вызывает FindAnnotation(issueEvent, s_lingeringReferenceAnnotation, ref lingeringReference)
64   Вызывает FindAnnotation(issueEvent, s_objectFlagsAnnotation, ref firstObjectFlags)
65   Вызывает FindAnnotation(issueEvent, s_objectTextAnnotation, ref firstObjectText)
67   Объявляет — string fingerprint = $"WorldLeak:{lingeringReference}:{firstObjectFlags} {firstObjectText}";
69   Объявляет — IssueEventGroup issue = new(fingerprint, $"World Leak Detected: '{{Meta:{s_lingeringReferenceAnnotation}}}' is preventing GC. Reference chain begins from '{{Meta:{s_objectFlagsAnnotation}}} {{Meta:{s_objectTextAnnotation}}}'", IssueChangeFilter.All);
70   Вызывает issue.Keys.Add(lingeringReference, IssueKeyType.Hash)
71   Вызывает issue.Metadata.Add(s_lingeringReferenceAnnotation.ToString(), lingeringReference)
72   Вызывает issue.Keys.Add(firstObjectFlags, IssueKeyType.None)
73   Вызывает issue.Metadata.Add(s_objectFlagsAnnotation.ToString(), firstObjectFlags)
74   Вызывает issue.Keys.Add(firstObjectText, IssueKeyType.None)
75   Вызывает issue.Metadata.Add(s_objectTextAnnotation.ToString(), firstObjectText)
76   Вызывает issue.Events.Add(issueEvent)
78   Вызывает _issues.Add(issue)
79   Вызывает issueEvent.AuditLogger?.LogDebug("{IssueType} issue added for event: '{Event}'", fingerprint, issueEvent.Render())
80   Возвращает true
82 Возвращает false
```

<a id="sym-13171"></a>

## GetIssues

Source/Programs/Shared/EpicGames.Horde/Issues/Handlers/WorldLeakIssueHandler.cs, строка 86 · method

```
GetIssues()
```

AST · строки 86–86

```
86 Результат выражения — _issues
```

<a id="sym-13172"></a>

## IsMatch

Source/Programs/Shared/EpicGames.Horde/Issues/IIssueFingerprint.cs, строка 56 · method

```
IsMatch(this IIssueFingerprint fingerprint, IIssueFingerprint other)
```

AST · строки 56–85

```
58 Если !fingerprint.Type.Equals(other.Type, StringComparison.Ordinal)
60   Возвращает false
62 Если !fingerprint.SummaryTemplate.Equals(other.SummaryTemplate, StringComparison.Ordinal)
64   Возвращает false
66 Если fingerprint.Keys.Count == 0
68   Если other.Keys.Count > 0
70     Возвращает false
74 Иначе
75   Если !fingerprint.Keys.Any(x => other.Keys.Contains(x))
77     Возвращает false
80 Если fingerprint.RejectKeys != null && fingerprint.RejectKeys.Any(x => other.Keys.Contains(x))
82   Возвращает false
84 Возвращает true
```

<a id="sym-13173"></a>

## IsMatchForNewSpan

Source/Programs/Shared/EpicGames.Horde/Issues/IIssueFingerprint.cs, строка 93 · method

```
IsMatchForNewSpan(this IIssueFingerprint fingerprint, IIssueFingerprint other)
```

AST · строки 93–104

```
95 Если !fingerprint.Type.Equals(other.Type, StringComparison.Ordinal)
97   Возвращает false
99 Если fingerprint.RejectKeys != null && fingerprint.RejectKeys.Any(x => other.Keys.Contains(x))
101   Возвращает false
103 Возвращает true
```

<a id="sym-13174"></a>

## IssueEvent

Source/Programs/Shared/EpicGames.Horde/Issues/IssueEvent.cs, строка 44 · method

```
IssueEvent(int lineIndex, LogLevel severity, EventId? eventId, IReadOnlyList<JsonLogEvent> lines)
```

Границы Ctags · строки 44–50

```
46 Записывает в LineIndex значение lineIndex
47 Записывает в Severity значение severity
48 Записывает в EventId значение eventId
49 Записывает в Lines значение lines
```

<a id="sym-13175"></a>

## Render

Source/Programs/Shared/EpicGames.Horde/Issues/IssueEvent.cs, строка 55 · method

```
Render()
```

AST · строки 55–56

```
56 Результат выражения — String.Join("\n", Lines.Select(x => x.GetRenderedMessage().ToString()))
```

<a id="sym-13176"></a>

## ToString

Source/Programs/Shared/EpicGames.Horde/Issues/IssueEvent.cs, строка 59 · method

```
ToString()
```

AST · строки 59–59

```
59 Результат выражения — $"[{LineIndex}] {Render()}"
```

<a id="sym-13177"></a>

## IssueEventGroup

Source/Programs/Shared/EpicGames.Horde/Issues/IssueEvent.cs, строка 103 · method

```
IssueEventGroup(string type, string summaryTemplate, string changeFilter)
```

Границы Ctags · строки 103–108

```
105 Записывает в Type значение type
106 Записывает в SummaryTemplate значение summaryTemplate
107 Записывает в ChangeFilter значение changeFilter
```

<a id="sym-13178"></a>

## IssueEventGroup

Source/Programs/Shared/EpicGames.Horde/Issues/IssueEvent.cs, строка 116 · method

```
IssueEventGroup(string type, string summaryTemplate, IReadOnlyList<string> changeFilter)
```

Границы Ctags · строки 116–119

```
118 Пустое тело функции.
```

<a id="sym-13179"></a>

## IssueAuditLogger

Source/Programs/Shared/EpicGames.Horde/Issues/IssueEvent.cs, строка 138 · method

```
IssueAuditLogger()
```

Границы Ctags · строки 138–141

```
140 Записывает в _entries значение []
```

<a id="sym-13180"></a>

## GetEntries

Source/Programs/Shared/EpicGames.Horde/Issues/IssueEvent.cs, строка 147 · method

```
GetEntries()
```

AST · строки 147–150

```
149 Возвращает _entries
```

<a id="sym-13181"></a>

## Log

Source/Programs/Shared/EpicGames.Horde/Issues/IssueEvent.cs, строка 161 · method

```
Log(LogLevel logLevel, EventId eventId, TState state, Exception? exception, Func<TState, Exception?, string> formatter)
```

AST · строки 161–184

```
164 Объявляет — string? messageTemplate = null;
165 Объявляет — List<object> args = [];
166 Объявляет — IEnumerable<KeyValuePair<string, object>>? innerEnumerable = state as IEnumerable<KeyValuePair<string, object>>;
167 Если innerEnumerable != null
169   Перебор — foreach (KeyValuePair<string, object> pair in innerEnumerable)
171     Если pair.Key.Equals("{OriginalFormat}", StringComparison.Ordinal)
173       Записывает в messageTemplate значение pair.Value.ToString()
176     Иначе
177       Вызывает args.Add(pair.Value)
182 Объявляет — IssueAuditLogEntry entry = new(logLevel, messageTemplate ?? "", [.. args]);
183 Вызывает _entries.Add(entry)
```

<a id="sym-13182"></a>

## IssueAuditLogEntry

Source/Programs/Shared/EpicGames.Horde/Issues/IssueEvent.cs, строка 193 · method

```
IssueAuditLogEntry(LogLevel logLevel, string messageTemplate, object[]? args)
```

Границы Ctags с фрагментами · строки 193–310

```
198 Объявляет — private readonly LogLevel _logLevel = logLevel;
203 Объявляет — private readonly string _messageTemplate = messageTemplate;
208 Объявляет — private readonly object[]? _args = args;
213 Вложенное определение — public readonly LogLevel GetLogLevel()
221 Вложенное определение — public readonly string? GetMessageTemplate()
229 Вложенное определение — public readonly object[]? GetArgs()
239 Вложенное определение — public readonly bool Equals(IssueAuditLogEntry otherEntry)
284 Вложенное определение — public override readonly int GetHashCode()
290 Вложенное определение — public override readonly bool Equals(object? obj)
298 Вложенное определение — public static bool operator ==(IssueAuditLogEntry left, IssueAuditLogEntry right)
306 Вложенное определение — public static bool operator !=(IssueAuditLogEntry left, IssueAuditLogEntry right)
```

<a id="sym-13183"></a>

## AddIssueFingerprint

Source/Programs/Shared/EpicGames.Horde/Issues/IssueExtensions.cs, строка 20 · method

```
AddIssueFingerprint(this LogEvent logEvent, IssueFingerprint fingerprint)
```

AST · строки 20–21

```
21 Результат выражения — logEvent.AddProperty("@$issue", fingerprint)
```

<a id="sym-13184"></a>

## BeginIssueScope

Source/Programs/Shared/EpicGames.Horde/Issues/IssueExtensions.cs, строка 29 · method

```
BeginIssueScope(this ILogger logger, IssueFingerprint fingerprint)
```

AST · строки 29–35

```
31 Объявляет — Dictionary<string, object> properties = new(1);
32 Вызывает properties.Add("@$issue", fingerprint)
34 Возвращает logger.BeginScope(properties)
```

<a id="sym-13185"></a>

## IssueFingerprint

Source/Programs/Shared/EpicGames.Horde/Issues/IssueFingerprint.cs, строка 80 · method

```
IssueFingerprint()
```

Границы Ctags · строки 80–82

```
81 Пустое тело функции.
```

<a id="sym-13186"></a>

## IssueFingerprint

Source/Programs/Shared/EpicGames.Horde/Issues/IssueFingerprint.cs, строка 87 · method

```
IssueFingerprint(string type, string summaryTemplate)
```

Границы Ctags · строки 87–91

```
89 Записывает в Type значение type
90 Записывает в SummaryTemplate значение summaryTemplate
```

<a id="sym-13187"></a>

## HandleEvent

Source/Programs/Shared/EpicGames.Horde/Issues/IssueHandler.cs, строка 37 · method

```
HandleEvent(IssueEvent issueEvent)
```

Явное объявление · строки 37–37

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-13188"></a>

## GetIssues

Source/Programs/Shared/EpicGames.Horde/Issues/IssueHandler.cs, строка 43 · method

```
GetIssues()
```

Явное объявление · строки 43–43

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-13189"></a>

## IssueHandlerContext

Source/Programs/Shared/EpicGames.Horde/Issues/IssueHandler.cs, строка 79 · method

```
IssueHandlerContext(StreamId streamId, TemplateId templateId, string nodeName, IReadOnlyDictionary<string, string> channelGroups, IReadOnlyDictionary<string, string> nodeAnnotations)
```

Границы Ctags · строки 79–86

```
81 Записывает в StreamId значение streamId
82 Записывает в TemplateId значение templateId
83 Записывает в NodeName значение nodeName
84 Записывает в NodeAnnotations значение nodeAnnotations
85 Записывает в ChannelGroups значение channelGroups
```

<a id="sym-13190"></a>

## IssueKey

Source/Programs/Shared/EpicGames.Horde/Issues/IssueKey.cs, строка 76 · method

```
IssueKey(string name, IssueKeyType type)
```

Границы Ctags · строки 76–80

```
78 Записывает в Name значение name
79 Записывает в Type значение type
```

<a id="sym-13191"></a>

## IssueKey

Source/Programs/Shared/EpicGames.Horde/Issues/IssueKey.cs, строка 86 · method

```
IssueKey(string name, IssueKeyType type, string? scope = null)
```

Границы Ctags · строки 86–91

```
88 Записывает в Name значение name
89 Записывает в Type значение type
90 Записывает в Scope значение scope
```

<a id="sym-13192"></a>

## FromFile

Source/Programs/Shared/EpicGames.Horde/Issues/IssueKey.cs, строка 96 · method

```
FromFile(string file, bool note = false)
```

AST · строки 96–96

```
96 Результат выражения — new(file, note ? IssueKeyType.Note : IssueKeyType.File)
```

<a id="sym-13193"></a>

## FromSymbol

Source/Programs/Shared/EpicGames.Horde/Issues/IssueKey.cs, строка 101 · method

```
FromSymbol(string name)
```

AST · строки 101–101

```
101 Результат выражения — new(name, IssueKeyType.Symbol)
```

<a id="sym-13194"></a>

## FromStep

Source/Programs/Shared/EpicGames.Horde/Issues/IssueKey.cs, строка 111 · method

```
FromStep(StreamId streamId, TemplateId templateId, string nodeName)
```

AST · строки 111–111

```
111 Результат выражения — new($"{streamId}:{templateId}:{nodeName}", IssueKeyType.Step)
```

<a id="sym-13195"></a>

## FromStepAndSeverity

Source/Programs/Shared/EpicGames.Horde/Issues/IssueKey.cs, строка 116 · method

```
FromStepAndSeverity(StreamId streamId, TemplateId templateId, string nodeName, LogLevel severity)
```

AST · строки 116–116

```
116 Результат выражения — new($"{streamId}:{templateId}:{nodeName}:{severity}", IssueKeyType.Step)
```

<a id="sym-13196"></a>

## GetHashCode

Source/Programs/Shared/EpicGames.Horde/Issues/IssueKey.cs, строка 125 · method

```
GetHashCode()
```

AST · строки 125–125

```
125 Результат выражения — HashCode.Combine(String.GetHashCode(Name, StringComparison.OrdinalIgnoreCase), Type, Scope?.GetHashCode(StringComparison.Ordinal) ?? 0)
```

<a id="sym-13197"></a>

## ToString

Source/Programs/Shared/EpicGames.Horde/Issues/IssueKey.cs, строка 128 · method

```
ToString()
```

AST · строки 128–128

```
128 Результат выражения — Name
```

<a id="sym-13198"></a>

## operator ==

Source/Programs/Shared/EpicGames.Horde/Issues/IssueKey.cs, строка 131 · method

```
operator ==(IssueKey left, IssueKey right)
```

Комментарий исходника

```
<inheritdoc/>
```

<a id="sym-13199"></a>

## operator !=

Source/Programs/Shared/EpicGames.Horde/Issues/IssueKey.cs, строка 134 · method

```
operator !=(IssueKey left, IssueKey right)
```

Комментарий исходника

```
<inheritdoc/>
```

<a id="sym-13200"></a>

## Add

Source/Programs/Shared/EpicGames.Horde/Issues/IssueKey.cs, строка 145 · method

```
Add(this HashSet<IssueKey> entries, string name, IssueKeyType type, string? scope = null)
```

AST · строки 145–148

```
147 Вызывает entries.Add(new IssueKey(name, type, scope))
```

<a id="sym-13201"></a>

## AddAssets

Source/Programs/Shared/EpicGames.Horde/Issues/IssueKey.cs, строка 155 · method

```
AddAssets(this HashSet<IssueKey> keys, IssueEvent issueEvent)
```

AST · строки 155–170

```
157 Перебор — foreach (JsonLogEvent line in issueEvent.Lines)
159   Объявляет — JsonDocument document = JsonDocument.Parse(line.Data);
161   Объявляет — string? relativePath;
162   Если document.RootElement.TryGetNestedProperty("properties.asset.relativePath", out relativePath) || document.RootElement.TryGetNestedProperty("properties.asset.$text", out relativePath)
164     Объявляет — int endIdx = relativePath.LastIndexOfAny(['/', '\\']) + 1;
165     Объявляет — string fileName = relativePath.Substring(endIdx);
166     Объявляет — IssueKey issueKey = new(fileName, IssueKeyType.File);
167     Вызывает keys.Add(issueKey)
```

<a id="sym-13202"></a>

## AddDepotPaths

Source/Programs/Shared/EpicGames.Horde/Issues/IssueKey.cs, строка 177 · method

```
AddDepotPaths(this HashSet<IssueKey> keys, IssueEvent issueEvent)
```

AST · строки 177–189

```
179 Перебор — foreach (JsonProperty property in issueEvent.Lines.SelectMany(x => x.FindPropertiesOfType(LogValueType.DepotPath)))
181   Объявляет — JsonElement value;
182   Если property.Value.TryGetProperty(LogEventPropertyName.Text.Span, out value) && value.ValueKind == JsonValueKind.String
184     Объявляет — string path = value.GetString() ?? String.Empty;
185     Объявляет — string fileName = path.Substring(path.LastIndexOf('/') + 1);
186     Вызывает keys.Add(new IssueKey(fileName, IssueKeyType.File))
```

<a id="sym-13203"></a>

## AddHash

Source/Programs/Shared/EpicGames.Horde/Issues/IssueKey.cs, строка 197 · method

```
AddHash(this HashSet<IssueKey> keys, Md5Hash hash, string? scope = null)
```

AST · строки 197–200

```
199 Вызывает keys.Add(hash.ToString(), IssueKeyType.Hash, scope)
```

<a id="sym-13204"></a>

## AddSourceFiles

Source/Programs/Shared/EpicGames.Horde/Issues/IssueKey.cs, строка 208 · method

```
AddSourceFiles(this HashSet<IssueKey> keys, IssueEvent issueEvent, string? scope = null)
```

AST · строки 208–236

```
210 Перебор — foreach (JsonLogEvent line in issueEvent.Lines)
212   Объявляет — JsonDocument document = JsonDocument.Parse(line.Data);
214   Объявляет — JsonElement properties;
215   Если document.RootElement.TryGetProperty("properties", out properties) && properties.ValueKind == JsonValueKind.Object
217     Объявляет — IssueKeyType type = IssueKeyType.File;
218     Если properties.TryGetProperty("note", out JsonElement noteElement) && noteElement.GetBoolean()
220       Записывает в type значение IssueKeyType.Note
223     Перебор — foreach (JsonProperty property in properties.EnumerateObject())
225       Если property.NameEquals("file") && property.Value.ValueKind == JsonValueKind.String
227         Вызывает keys.AddSourceFile(property.Value.GetString()!, type, scope)
229       Если property.Value.HasStringProperty("$type", "SourceFile") && property.Value.TryGetStringProperty("relativePath", out string? value)
231         Вызывает keys.AddSourceFile(value, type, scope)
```

<a id="sym-13205"></a>

## AddSourceFile

Source/Programs/Shared/EpicGames.Horde/Issues/IssueKey.cs, строка 245 · method

```
AddSourceFile(this HashSet<IssueKey> keys, string relativePath, IssueKeyType type, string? scope = null)
```

AST · строки 245–253

```
247 Объявляет — int endIdx = relativePath.LastIndexOfAny(['/', '\\']) + 1;
249 Объявляет — string fileName = relativePath.Substring(endIdx);
250 Объявляет — IssueKey key = new(fileName, type, scope);
252 Вызывает keys.Add(key)
```

<a id="sym-13206"></a>

## AddSymbols

Source/Programs/Shared/EpicGames.Horde/Issues/IssueKey.cs, строка 260 · method

```
AddSymbols(this HashSet<IssueKey> keys, IssueEvent eventData)
```

AST · строки 260–273

```
262 Перебор — foreach (JsonLogEvent line in eventData.Lines)
264   Объявляет — JsonDocument document = JsonDocument.Parse(line.Data);
266   Объявляет — string? identifier;
267   Если document.RootElement.TryGetNestedProperty("properties.symbol.identifier", out identifier)
269     Объявляет — IssueKey key = new(identifier, IssueKeyType.Symbol);
270     Вызывает keys.Add(key)
```

<a id="sym-13207"></a>

## CreateExternalIssueResponse

Source/Programs/Shared/EpicGames.Horde/Issues/IssueMessages.cs, строка 984 · method

```
CreateExternalIssueResponse(string key, string? link)
```

Границы Ctags · строки 984–988

```
986 Записывает в Key значение key
987 Записывает в Link значение link
```

<a id="sym-13208"></a>

## IssueMetadata

Source/Programs/Shared/EpicGames.Horde/Issues/IssueMetadata.cs, строка 28 · method

```
IssueMetadata(string key, string value)
```

Границы Ctags · строки 28–32

```
30 Записывает в Key значение key
31 Записывает в Value значение value
```

<a id="sym-13209"></a>

## GetHashCode

Source/Programs/Shared/EpicGames.Horde/Issues/IssueMetadata.cs, строка 35 · method

```
GetHashCode()
```

AST · строки 35–35

```
35 Результат выражения — HashCode.Combine(Key.GetHashCode(StringComparison.OrdinalIgnoreCase), Value.GetHashCode(StringComparison.OrdinalIgnoreCase))
```

<a id="sym-13210"></a>

## ToString

Source/Programs/Shared/EpicGames.Horde/Issues/IssueMetadata.cs, строка 44 · method

```
ToString()
```

AST · строки 44–44

```
44 Результат выражения — $"{Key}={Value}"
```

<a id="sym-13211"></a>

## Add

Source/Programs/Shared/EpicGames.Horde/Issues/IssueMetadata.cs, строка 55 · method

```
Add(this HashSet<IssueMetadata> entries, string key, string value)
```

AST · строки 55–58

```
57 Вызывает entries.Add(new IssueMetadata(key, value))
```

<a id="sym-13212"></a>

## FindValues

Source/Programs/Shared/EpicGames.Horde/Issues/IssueMetadata.cs, строка 66 · method

```
FindValues(this IReadOnlySet<IssueMetadata> entries, string key)
```

AST · строки 66–75

```
68 Перебор — foreach (IssueMetadata entry in entries)
70   Если entry.Key.Equals(key, StringComparison.OrdinalIgnoreCase)
72     Передаёт управление итератору — yield return entry.Value;
```

<a id="sym-13213"></a>

## WorkflowId

Source/Programs/Shared/EpicGames.Horde/Issues/WorkflowId.cs, строка 17 · method

```
WorkflowId(StringId Id)
```

AST · строки 17–36

```
27 Инициализирует — : this(new StringId(id))
28 Пустое тело функции.
```

<a id="sym-13214"></a>

## GetWorkflowResponse

Source/Programs/Shared/EpicGames.Horde/Issues/WorkflowMessages.cs, строка 109 · method

```
GetWorkflowResponse()
```

Границы Ctags · строки 109–114

```
111 Записывает в ReportTimes значение []
112 Записывает в EscalateTimes значение []
113 Записывает в EscalateRootCauseAnalysisTimes значение []
```

<a id="sym-13215"></a>

## GetWorkflowResponse

Source/Programs/Shared/EpicGames.Horde/Issues/WorkflowMessages.cs, строка 119 · method

```
GetWorkflowResponse(IWorkflow workflow)
```

Границы Ctags · строки 119–148

```
121 Записывает в Id значение workflow.Id
122 Записывает в ReportTimes значение [.. workflow.ReportTimes]
123 Записывает в SummaryTab значение workflow.SummaryTab
124 Записывает в ReportChannel значение workflow.ReportChannel
125 Записывает в ReportWarnings значение workflow.ReportWarnings
126 Записывает в GroupIssuesByTemplate значение workflow.GroupIssuesByTemplate
127 Записывает в TriageChannel значение workflow.TriageChannel
128 Записывает в TriagePrefix значение workflow.TriagePrefix
129 Записывает в TriageSuffix значение workflow.TriageSuffix
130 Записывает в TriageInstructions значение workflow.TriageInstructions
131 Записывает в TriageAlias значение workflow.TriageAlias
132 Записывает в TriageTypeAliases значение workflow.TriageTypeAliases?.ToDictionary()
133 Записывает в TriageWarnings значение workflow.TriageWarnings
134 Записывает в TriageErrors значение workflow.TriageErrors
135 Записывает в EscalateAlias значение workflow.EscalateAlias
136 Записывает в EscalateTimes значение [.. workflow.EscalateTimes]
137 Записывает в EscalateRootCauseAnalysisTimes значение [.. workflow.EscalateRootCauseAnalysisTimes]
138 Записывает в AutoRcaEnabled значение workflow.AutoRcaEnabled
139 Записывает в AutoRcaSlackEnabled значение workflow.AutoRcaSlackEnabled
140 Записывает в MaxMentions значение workflow.MaxMentions
141 Записывает в AllowMentions значение workflow.AllowMentions
142 Записывает в InviteRestrictedUsers значение workflow.InviteRestrictedUsers
143 Записывает в SkipWhenEmpty значение workflow.SkipWhenEmpty
144 Записывает в ShowMergeWarnings значение workflow.ShowMergeWarnings
145 Записывает в Annotations значение new NodeAnnotations(workflow.Annotations)
146 Записывает в ExternalIssues значение (workflow.ExternalIssues == null) ? null : new GetWorkflowExternalIssuesResponse(workflow.ExternalIssues)
147 Записывает в IssueHandlers значение workflow.IssueHandlers?.ToList()
```

<a id="sym-13216"></a>

## GetWorkflowExternalIssuesResponse

Source/Programs/Shared/EpicGames.Horde/Issues/WorkflowMessages.cs, строка 168 · method

```
GetWorkflowExternalIssuesResponse()
```

Границы Ctags · строки 168–173

```
170 Записывает в ProjectKey значение String.Empty
171 Записывает в DefaultComponentId значение String.Empty
172 Записывает в DefaultIssueTypeId значение String.Empty
```

<a id="sym-13217"></a>

## GetWorkflowExternalIssuesResponse

Source/Programs/Shared/EpicGames.Horde/Issues/WorkflowMessages.cs, строка 178 · method

```
GetWorkflowExternalIssuesResponse(IWorkflowExternalIssues issues)
```

Границы Ctags · строки 178–183

```
180 Записывает в ProjectKey значение issues.ProjectKey
181 Записывает в DefaultComponentId значение issues.DefaultComponentId
182 Записывает в DefaultIssueTypeId значение issues.DefaultIssueTypeId
```

<a id="sym-13218"></a>

## BisectTaskId

Source/Programs/Shared/EpicGames.Horde/Jobs/Bisect/BisectTaskId.cs, строка 16 · method

```
BisectTaskId(BinaryId Id)
```

Границы Ctags · строки 16–23

```
19 Вложенное определение — public static BisectTaskId Parse(string text) => new(BinaryId.Parse(text));
22 Вложенное определение — public override string ToString() => Id.ToString();
```

<a id="sym-13219"></a>

## GetNodeResponse

Source/Programs/Shared/EpicGames.Horde/Jobs/Graphs/GraphMessages.cs, строка 93 · method

```
GetNodeResponse(string name)
```

Границы Ctags · строки 93–96

```
95 Записывает в Name значение name
```

<a id="sym-13220"></a>

## GetGroupResponse

Source/Programs/Shared/EpicGames.Horde/Jobs/Graphs/GraphMessages.cs, строка 117 · method

```
GetGroupResponse(string agentType)
```

Границы Ctags · строки 117–120

```
119 Записывает в AgentType значение agentType
```

<a id="sym-13221"></a>

## GetAggregateResponse

Source/Programs/Shared/EpicGames.Horde/Jobs/Graphs/GraphMessages.cs, строка 141 · method

```
GetAggregateResponse(string name)
```

Границы Ctags · строки 141–144

```
143 Записывает в Name значение name
```

<a id="sym-13222"></a>

## GetGraphResponse

Source/Programs/Shared/EpicGames.Horde/Jobs/Graphs/GraphMessages.cs, строка 221 · method

```
GetGraphResponse(string hash)
```

Границы Ctags · строки 221–224

```
223 Записывает в Hash значение hash
```

<a id="sym-13223"></a>

## GetNode

Source/Programs/Shared/EpicGames.Horde/Jobs/Graphs/IGraph.cs, строка 62 · method

```
GetNode(this IGraph graph, NodeRef nodeRef)
```

AST · строки 62–65

```
64 Возвращает graph.Groups[nodeRef.GroupIdx].Nodes[nodeRef.NodeIdx]
```

<a id="sym-13224"></a>

## TryFindNode

Source/Programs/Shared/EpicGames.Horde/Jobs/Graphs/IGraph.cs, строка 74 · method

```
TryFindNode(this IGraph graph, string nodeName, out NodeRef nodeRef)
```

AST · строки 74–92

```
76 Цикл — for (int groupIdx = 0; groupIdx < graph.Groups.Count; groupIdx++)
78   Объявляет — INodeGroup group = graph.Groups[groupIdx];
79   Цикл — for (int nodeIdx = 0; nodeIdx < group.Nodes.Count; nodeIdx++)
81     Объявляет — INode node = group.Nodes[nodeIdx];
82     Если String.Equals(node.Name, nodeName, StringComparison.OrdinalIgnoreCase)
84       Записывает в nodeRef значение new NodeRef(groupIdx, nodeIdx)
85       Возвращает true
90 Записывает в nodeRef значение new NodeRef(0, 0)
91 Возвращает false
```

<a id="sym-13225"></a>

## TryFindNode

Source/Programs/Shared/EpicGames.Horde/Jobs/Graphs/IGraph.cs, строка 101 · method

```
TryFindNode(this IGraph graph, string nodeName, [NotNullWhen(true)] out INode? node)
```

AST · строки 101–114

```
103 Объявляет — NodeRef nodeRef;
104 Если TryFindNode(graph, nodeName, out nodeRef)
106   Записывает в node значение graph.Groups[nodeRef.GroupIdx].Nodes[nodeRef.NodeIdx]
107   Возвращает true
110 Иначе
111   Записывает в node значение null
112   Возвращает false
```

<a id="sym-13226"></a>

## TryFindAggregate

Source/Programs/Shared/EpicGames.Horde/Jobs/Graphs/IGraph.cs, строка 123 · method

```
TryFindAggregate(this IGraph graph, string name, out int aggregateIdx)
```

AST · строки 123–127

```
125 Записывает в aggregateIdx значение graph.Aggregates.FindIndex(x => x.Name.Equals(name, StringComparison.OrdinalIgnoreCase))
126 Возвращает aggregateIdx != -1
```

<a id="sym-13227"></a>

## TryFindAggregate

Source/Programs/Shared/EpicGames.Horde/Jobs/Graphs/IGraph.cs, строка 136 · method

```
TryFindAggregate(this IGraph graph, string name, [NotNullWhen(true)] out IAggregate? aggregate)
```

AST · строки 136–149

```
138 Объявляет — int aggregateIdx;
139 Если TryFindAggregate(graph, name, out aggregateIdx)
141   Записывает в aggregate значение graph.Aggregates[aggregateIdx]
142   Возвращает true
145 Иначе
146   Записывает в aggregate значение null
147   Возвращает false
```

<a id="sym-13228"></a>

## GetDependencies

Source/Programs/Shared/EpicGames.Horde/Jobs/Graphs/IGraph.cs, строка 157 · method

```
GetDependencies(this IGraph graph, INode node)
```

AST · строки 157–160

```
159 Возвращает Enumerable.Concat(node.InputDependencies, node.OrderDependencies).Concat(node.OptionalInputDependencies).Select(x => graph.GetNode(x))
```

<a id="sym-13229"></a>

## NodeRef

Source/Programs/Shared/EpicGames.Horde/Jobs/Graphs/IGraph.cs, строка 274 · method

```
NodeRef()
```

Границы Ctags · строки 274–278

```
276 Записывает в GroupIdx значение 0
277 Записывает в NodeIdx значение 0
```

<a id="sym-13230"></a>

## NodeRef

Source/Programs/Shared/EpicGames.Horde/Jobs/Graphs/IGraph.cs, строка 285 · method

```
NodeRef(int groupIdx, int nodeIdx)
```

Границы Ctags · строки 285–289

```
287 Записывает в GroupIdx значение groupIdx
288 Записывает в NodeIdx значение nodeIdx
```

<a id="sym-13231"></a>

## GetHashCode

Source/Programs/Shared/EpicGames.Horde/Jobs/Graphs/IGraph.cs, строка 299 · method

```
GetHashCode()
```

AST · строки 299–302

```
301 Возвращает HashCode.Combine(GroupIdx, NodeIdx)
```

<a id="sym-13232"></a>

## ToNode

Source/Programs/Shared/EpicGames.Horde/Jobs/Graphs/IGraph.cs, строка 309 · method

```
ToNode(IReadOnlyList<INodeGroup> groups)
```

AST · строки 309–312

```
311 Возвращает groups[GroupIdx].Nodes[NodeIdx]
```

<a id="sym-13233"></a>

## NodeOutputRef

Source/Programs/Shared/EpicGames.Horde/Jobs/Graphs/IGraph.cs, строка 334 · method

```
NodeOutputRef(NodeRef nodeRef, int outputIdx)
```

Границы Ctags · строки 334–338

```
336 Записывает в NodeRef значение nodeRef
337 Записывает в OutputIdx значение outputIdx
```

<a id="sym-13234"></a>

## GetHashCode

Source/Programs/Shared/EpicGames.Horde/Jobs/Graphs/IGraph.cs, строка 344 · method

```
GetHashCode()
```

AST · строки 344–344

```
344 Результат выражения — HashCode.Combine(NodeRef.GetHashCode(), OutputIdx)
```

<a id="sym-13235"></a>

## GetDependencies

Source/Programs/Shared/EpicGames.Horde/Jobs/Graphs/IGraph.cs, строка 431 · method

```
GetDependencies(this ILabel label, IReadOnlyList<INodeGroup> groups)
```

AST · строки 431–441

```
433 Перебор — foreach (NodeRef requiredNode in label.RequiredNodes)
435   Передаёт управление итератору — yield return requiredNode.ToNode(groups);
437 Перебор — foreach (NodeRef includedNode in label.IncludedNodes)
439   Передаёт управление итератору — yield return includedNode.ToNode(groups);
```

<a id="sym-13236"></a>

## NewNode

Source/Programs/Shared/EpicGames.Horde/Jobs/Graphs/IGraph.cs, строка 582 · method

```
NewNode(string name, List<string>? inputs = null, List<string>? optionalInputs = null, List<string>? outputs = null, List<string>? inputDependencies = null, List<string>? optionalInputDependencies = null, List<string>? orderDependencies = null, Priority? priority = null, bool? allowRetry = null, bool? runEarly = null, bool? warnings = null, Dictionary<string, string>? credentials = null, Dictionary<string, string>? properties = null, IReadOnlyNodeAnnotations? annotations = null)
```

Границы Ctags · строки 582–601

```
584 Записывает в Name значение name
585 Записывает в Inputs значение inputs
586 Записывает в OptionalInputs значение optionalInputs
587 Записывает в Outputs значение outputs
588 Записывает в InputDependencies значение inputDependencies
589 Записывает в OptionalInputDependencies значение optionalInputDependencies
590 Записывает в OrderDependencies значение orderDependencies
591 Записывает в Priority значение priority
592 Записывает в AllowRetry значение allowRetry
593 Записывает в RunEarly значение runEarly
594 Записывает в Warnings значение warnings
595 Записывает в Credentials значение credentials
596 Записывает в Properties значение properties
597 Если annotations != null
599   Записывает в Annotations значение new NodeAnnotations(annotations)
```

<a id="sym-13237"></a>

## NewNode

Source/Programs/Shared/EpicGames.Horde/Jobs/Graphs/IGraph.cs, строка 608 · method

```
NewNode(IGraph graph, INode node)
```

Границы Ctags · строки 608–611

```
610 Пустое тело функции.
```

<a id="sym-13238"></a>

## NewGroup

Source/Programs/Shared/EpicGames.Horde/Jobs/Graphs/IGraph.cs, строка 634 · method

```
NewGroup(string agentType, List<NewNode> nodes)
```

Границы Ctags · строки 634–638

```
636 Записывает в AgentType значение agentType
637 Записывает в Nodes значение nodes
```

<a id="sym-13239"></a>

## NewGroup

Source/Programs/Shared/EpicGames.Horde/Jobs/Graphs/IGraph.cs, строка 645 · method

```
NewGroup(IGraph graph, INodeGroup group)
```

Границы Ctags · строки 645–648

```
647 Пустое тело функции.
```

<a id="sym-13240"></a>

## NewAggregate

Source/Programs/Shared/EpicGames.Horde/Jobs/Graphs/IGraph.cs, строка 724 · method

```
NewAggregate(string name, List<string> nodes)
```

Границы Ctags · строки 724–728

```
726 Записывает в Name значение name
727 Записывает в Nodes значение nodes
```

<a id="sym-13241"></a>

## NewGraphArtifact

Source/Programs/Shared/EpicGames.Horde/Jobs/Graphs/IGraph.cs, строка 734 · method

```
NewGraphArtifact(ArtifactName Name, ArtifactType Type, string Description, string BasePath, List<string> Keys, List<string> Metadata, string? NodeName, string? OutputName)
```

Комментарий исходника

```
<summary>
Information about an artifact
</summary>
```

<a id="sym-13242"></a>

## NodeAnnotations

Source/Programs/Shared/EpicGames.Horde/Jobs/Graphs/NodeAnnotations.cs, строка 94 · method

```
NodeAnnotations()
```

Границы Ctags · строки 94–97

```
96 Пустое тело функции.
```

<a id="sym-13243"></a>

## NodeAnnotations

Source/Programs/Shared/EpicGames.Horde/Jobs/Graphs/NodeAnnotations.cs, строка 103 · method

```
NodeAnnotations(IReadOnlyDictionary<string, string> annotations)
```

Границы Ctags · строки 103–107

```
106 Вызывает Merge(annotations)
```

<a id="sym-13244"></a>

## GetBoolValue

Source/Programs/Shared/EpicGames.Horde/Jobs/Graphs/NodeAnnotations.cs, строка 181 · method

```
GetBoolValue(string key)
```

AST · строки 181–196

```
183 Объявляет — string? value = GetStringValue(key);
184 Если value != null
186   Если value.Equals("0", StringComparison.Ordinal) || value.Equals("false", StringComparison.OrdinalIgnoreCase)
188     Возвращает false
190   Если value.Equals("1", StringComparison.Ordinal) || value.Equals("true", StringComparison.OrdinalIgnoreCase)
192     Возвращает true
195 Возвращает null
```

<a id="sym-13245"></a>

## SetBoolValue

Source/Programs/Shared/EpicGames.Horde/Jobs/Graphs/NodeAnnotations.cs, строка 198 · method

```
SetBoolValue(string key, bool? value)
```

AST · строки 198–208

```
200 Если value == null
202   Вызывает Remove(key)
205 Иначе
206   Вызывает SetStringValue(key, value.Value ? "1" : "0")
```

<a id="sym-13246"></a>

## GetStringValue

Source/Programs/Shared/EpicGames.Horde/Jobs/Graphs/NodeAnnotations.cs, строка 210 · method

```
GetStringValue(string key)
```

AST · строки 210–214

```
212 Вызывает TryGetValue(key, out string? value)
213 Возвращает value
```

<a id="sym-13247"></a>

## SetStringValue

Source/Programs/Shared/EpicGames.Horde/Jobs/Graphs/NodeAnnotations.cs, строка 216 · method

```
SetStringValue(string key, string? value)
```

AST · строки 216–226

```
218 Если value == null
220   Вызывает Remove(key)
223 Иначе
224   Записывает в this[key] значение value
```

<a id="sym-13248"></a>

## Merge

Source/Programs/Shared/EpicGames.Horde/Jobs/Graphs/NodeAnnotations.cs, строка 232 · method

```
Merge(IReadOnlyDictionary<string, string> other)
```

AST · строки 232–238

```
234 Перебор — foreach ((string key, string value) in other)
236   Записывает в this[key] значение value
```

<a id="sym-13249"></a>

## RefreshAsync

Source/Programs/Shared/EpicGames.Horde/Jobs/IJob.cs, строка 271 · method

```
RefreshAsync(CancellationToken cancellationToken = default)
```

Комментарий исходника

```
<summary>
Gets the latest job state
</summary>
<param name="cancellationToken">Cancellation token for the operation</param>
```

<a id="sym-13250"></a>

## TryGetBatch

Source/Programs/Shared/EpicGames.Horde/Jobs/IJob.cs, строка 279 · method

```
TryGetBatch(JobStepBatchId batchId, [NotNullWhen(true)] out IJobStepBatch? batch)
```

Комментарий исходника

```
<summary>
Attempt to get a batch with the given id
</summary>
<param name="batchId">The job batch id</param>
<param name="batch">Receives the batch interface on success</param>
<returns>True if the batch was found</returns>
```

<a id="sym-13251"></a>

## TryGetStep

Source/Programs/Shared/EpicGames.Horde/Jobs/IJob.cs, строка 287 · method

```
TryGetStep(JobStepId stepId, [NotNullWhen(true)] out IJobStep? step)
```

Комментарий исходника

```
<summary>
Attempt to get a step with the given id
</summary>
<param name="stepId">The job step id</param>
<param name="step">Receives the step interface on success</param>
<returns>True if the step was found</returns>
```

<a id="sym-13252"></a>

## TryDeleteAsync

Source/Programs/Shared/EpicGames.Horde/Jobs/IJob.cs, строка 294 · method

```
TryDeleteAsync(CancellationToken cancellationToken = default)
```

Комментарий исходника

```
<summary>
Attempt to delete the job
</summary>
<param name="cancellationToken">Cancellation token for the operation</param>
<returns>True if the job was deleted. False if the job is not the latest revision.</returns>
```

<a id="sym-13253"></a>

## TryRemoveFromDispatchQueueAsync

Source/Programs/Shared/EpicGames.Horde/Jobs/IJob.cs, строка 301 · method

```
TryRemoveFromDispatchQueueAsync(CancellationToken cancellationToken = default)
```

Комментарий исходника

```
<summary>
Removes a job from the dispatch queue. Ignores the state of any batches still remaining to execute. Should only be used to correct for inconsistent state.
</summary>
<param name="cancellationToken">Cancellation token for the operation</param>
<returns></returns>
```

<a id="sym-13254"></a>

## TryUpdateJobAsync

Source/Programs/Shared/EpicGames.Horde/Jobs/IJob.cs, строка 319 · method

```
TryUpdateJobAsync(string? name = null, Priority? priority = null, bool? autoSubmit = null, int? autoSubmitChange = null, string? autoSubmitMessage = null, UserId? abortedByUserId = null, NotificationTriggerId? notificationTriggerId = null, List<JobReport>? reports = null, List<string>? arguments = null, KeyValuePair<int, NotificationTriggerId>? labelIdxToTriggerId = null, KeyValuePair<TemplateId, JobId>? jobTrigger = null, string? cancellationReason = null, CancellationToken cancellationToken = default)
```

Комментарий исходника

```
<summary>
Updates a new job
</summary>
<param name="name">Name of the job</param>
<param name="priority">Priority of the job</param>
<param name="autoSubmit">Automatically submit the job on completion</param>
<param name="autoSubmitChange">Changelist that was automatically submitted</param>
<param name="autoSubmitMessage"></param>
<param name="abortedByUserId">Name of the user that aborted the job</param>
<param name="notificationTriggerId">Id for a notification trigger</param>
<param name="reports">New reports</param>
<param name="arguments">New arguments for the job</param>
<param name="labelIdxToTriggerId">New trigger ID for a label in the job</param>
<param name="jobTrigger">New downstream job id</param>
<param name="cancellationReason">Optional reason why the job was canceled</param>
<param name="cancellationToken">Cancellation token for the operation</param>
```

<a id="sym-13255"></a>

## TryUpdateBatchAsync

Source/Programs/Shared/EpicGames.Horde/Jobs/IJob.cs, строка 330 · method

```
TryUpdateBatchAsync(JobStepBatchId batchId, LogId? newLogId, JobStepBatchState? newState, JobStepBatchError? newError, CancellationToken cancellationToken = default)
```

Комментарий исходника

```
<summary>
Updates the state of a batch
</summary>
<param name="batchId">Unique id of the batch to update</param>
<param name="newLogId">The new log file id</param>
<param name="newState">New state of the jobstep</param>
<param name="newError">Error code for the batch</param>
<param name="cancellationToken">Cancellation token for the operation</param>
<returns>True if the job was updated, false if it was deleted</returns>
```

<a id="sym-13256"></a>

## TryUpdateStepAsync

Source/Programs/Shared/EpicGames.Horde/Jobs/IJob.cs, строка 352 · method

```
TryUpdateStepAsync(JobStepBatchId batchId, JobStepId stepId, JobStepState newState = default, JobStepOutcome newOutcome = default, JobStepError? newError = null, bool? newAbortRequested = null, UserId? newAbortByUserId = null, LogId? newLogId = null, NotificationTriggerId? newNotificationTriggerId = null, UserId? newRetryByUserId = null, Priority? newPriority = null, List<JobReport>? newReports = null, Dictionary<string, string?>? newProperties = null, string? newCancellationReason = null, JobId? newSpawnedJob = null, CancellationToken cancellationToken = default)
```

Комментарий исходника

```
<summary>
Update a jobstep state
</summary>
<param name="batchId">Unique id of the batch containing the step</param>
<param name="stepId">Unique id of the step to update</param>
<param name="newState">New state of the jobstep</param>
<param name="newOutcome">New outcome of the jobstep</param>
<param name="newError">New error annotation for this jobstep</param>
<param name="newAbortRequested">New state of request abort</param>
<param name="newAbortByUserId">New name of user that requested the abort</param>
<param name="newLogId">New log id for the jobstep</param>
<param name="newNotificationTriggerId">New id for a notification trigger</param>
<param name="newRetryByUserId">Whether the step should be retried</param>
<param name="newPriority">New priority for this step</param>
<param name="newReports">New report documents</param>
<param name="newProperties">Property changes. Any properties with a null value will be removed.</param>
<param name="newCancellationReason">The reason the job step was canceled</param>
<param name="newSpawnedJob">JobId of any job this step spawned</param>
<param name="cancellationToken">Cancellation token for the operation</param>
<returns>True if the job was updated, false if it was deleted in the meantime</returns>
```

<a id="sym-13257"></a>

## TryUpdateGraphAsync

Source/Programs/Shared/EpicGames.Horde/Jobs/IJob.cs, строка 360 · method

```
TryUpdateGraphAsync(IGraph newGraph, CancellationToken cancellationToken = default)
```

Комментарий исходника

```
<summary>
Attempts to update the node groups to be executed for a job. Fails if another write happens in the meantime.
</summary>
<param name="newGraph">New graph for this job</param>
<param name="cancellationToken">Cancellation token for the operation</param>
<returns>True if the groups were updated to the given list. False if another write happened first.</returns>
```

<a id="sym-13258"></a>

## TrySkipAllBatchesAsync

Source/Programs/Shared/EpicGames.Horde/Jobs/IJob.cs, строка 368 · method

```
TrySkipAllBatchesAsync(JobStepBatchError reason, CancellationToken cancellationToken = default)
```

Комментарий исходника

```
<summary>
Marks a job as skipped
</summary>
<param name="reason">Reason for this batch being failed</param>
<param name="cancellationToken">Cancellation token for the operation</param>
<returns>Updated version of the job</returns>
```

<a id="sym-13259"></a>

## TrySkipBatchAsync

Source/Programs/Shared/EpicGames.Horde/Jobs/IJob.cs, строка 377 · method

```
TrySkipBatchAsync(JobStepBatchId batchId, JobStepBatchError reason, CancellationToken cancellationToken = default)
```

Комментарий исходника

```
<summary>
Marks a batch as skipped
</summary>
<param name="batchId">The batch to mark as skipped</param>
<param name="reason">Reason for this batch being failed</param>
<param name="cancellationToken">Cancellation token for the operation</param>
<returns>Updated version of the job</returns>
```

<a id="sym-13260"></a>

## TryFailBatchAsync

Source/Programs/Shared/EpicGames.Horde/Jobs/IJob.cs, строка 386 · method

```
TryFailBatchAsync(int batchIdx, JobStepBatchError reason, CancellationToken cancellationToken = default)
```

Комментарий исходника

```
<summary>
Abort an agent's lease, and update the payload accordingly
</summary>
<param name="batchIdx">Index of the batch to cancel</param>
<param name="reason">Reason for this batch being failed</param>
<param name="cancellationToken">Cancellation token for the operation</param>
<returns>True if the job is updated</returns>
```

<a id="sym-13261"></a>

## TryAssignLeaseAsync

Source/Programs/Shared/EpicGames.Horde/Jobs/IJob.cs, строка 399 · method

```
TryAssignLeaseAsync(int batchIdx, PoolId poolId, AgentId agentId, SessionId sessionId, LeaseId leaseId, LogId logId, CancellationToken cancellationToken = default)
```

Комментарий исходника

```
<summary>
Attempt to assign a lease to execute a batch
</summary>
<param name="batchIdx">Index of the batch</param>
<param name="poolId">The pool id</param>
<param name="agentId">New agent to execute the batch</param>
<param name="sessionId">Session of the agent that is to execute the batch</param>
<param name="leaseId">The lease unique id</param>
<param name="logId">Unique id of the log for the batch</param>
<param name="cancellationToken">Cancellation token for the operation</param>
<returns>True if the batch is updated</returns>
```

<a id="sym-13262"></a>

## TryCancelLeaseAsync

Source/Programs/Shared/EpicGames.Horde/Jobs/IJob.cs, строка 407 · method

```
TryCancelLeaseAsync(int batchIdx, CancellationToken cancellationToken = default)
```

Комментарий исходника

```
<summary>
Cancel a lease reservation on a batch (before it has started)
</summary>
<param name="batchIdx">Index of the batch to cancel</param>
<param name="cancellationToken">Cancellation token for the operation</param>
<returns>True if the job is updated</returns>
```

<a id="sym-13263"></a>

## GetState

Source/Programs/Shared/EpicGames.Horde/Jobs/IJob.cs, строка 420 · method

```
GetState(this IJob job)
```

AST · строки 420–445

```
422 Объявляет — bool waiting = false;
423 Перебор — foreach (IJobStepBatch batch in job.Batches)
425   Перебор — foreach (IJobStep step in batch.Steps)
427     Если step.State == JobStepState.Running
429       Возвращает JobState.Running
431     Иначе
431       Если step.State == JobStepState.Ready || step.State == JobStepState.Waiting
433         Если batch.State == JobStepBatchState.Starting || batch.State == JobStepBatchState.Running
435           Возвращает JobState.Running
438         Иначе
439           Записывает в waiting значение true
444 Возвращает waiting ? JobState.Waiting : JobState.Complete
```

<a id="sym-13264"></a>

## GetTargetState

Source/Programs/Shared/EpicGames.Horde/Jobs/IJob.cs, строка 452 · method

```
GetTargetState(this IJob job)
```

AST · строки 452–456

```
454 Объявляет — IReadOnlyDictionary<NodeRef, IJobStep> nodeToStep = GetStepForNodeMap(job);
455 Возвращает GetTargetState(nodeToStep.Values)
```

<a id="sym-13265"></a>

## GetTargetState

Source/Programs/Shared/EpicGames.Horde/Jobs/IJob.cs, строка 465 · method

```
GetTargetState(this IJob job, IGraph graph, string? target)
```

AST · строки 465–506

```
467 Если target == null
469   Возвращает GetTargetState(job)
472 Объявляет — NodeRef nodeRef;
473 Если graph.TryFindNode(target, out nodeRef)
475   Объявляет — IJobStep? step;
476   Если job.TryGetStepForNode(nodeRef, out step)
478     Возвращает (step.State, step.Outcome)
481   Иначе
482     Возвращает null
486 Объявляет — IAggregate? aggregate;
487 Если graph.TryFindAggregate(target, out aggregate)
489   Объявляет — IReadOnlyDictionary<NodeRef, IJobStep> stepForNode = GetStepForNodeMap(job);
491   Объявляет — List<IJobStep> steps = [];
492   Перебор — foreach (NodeRef aggregateNodeRef in aggregate.Nodes)
494     Объявляет — IJobStep? step;
495     Если !stepForNode.TryGetValue(aggregateNodeRef, out step)
497       Возвращает null
499     Вызывает steps.Add(step)
502   Возвращает GetTargetState(steps)
505 Возвращает null
```

<a id="sym-13266"></a>

## GetTargetState

Source/Programs/Shared/EpicGames.Horde/Jobs/IJob.cs, строка 513 · method

```
GetTargetState(IEnumerable<IJobStep> steps)
```

AST · строки 513–530

```
515 Объявляет — bool anySkipped = false;
516 Объявляет — bool anyWarnings = false;
517 Объявляет — bool anyFailed = false;
518 Объявляет — bool anyPending = false;
519 Перебор — foreach (IJobStep step in steps)
521   Обновляет anyPending операцией |= с step.IsPending()
522   Обновляет anySkipped операцией |= с step.State == JobStepState.Aborted || step.State == JobStepState.Skipped
523   Обновляет anyFailed операцией |= с (step.Outcome == JobStepOutcome.Failure)
524   Обновляет anyWarnings операцией |= с (step.Outcome == JobStepOutcome.Warnings)
527 Объявляет — JobStepState newState = anyPending ? JobStepState.Running : JobStepState.Completed;
528 Объявляет — JobStepOutcome newOutcome = anyFailed ? JobStepOutcome.Failure : anyWarnings ? JobStepOutcome.Warnings : anySkipped ? JobStepOutcome.Unspecified : JobStepOutcome.Success;
529 Возвращает (newState, newOutcome)
```

<a id="sym-13267"></a>

## GetTargetOutcome

Source/Programs/Shared/EpicGames.Horde/Jobs/IJob.cs, строка 539 · method

```
GetTargetOutcome(this IJob job, IGraph graph, string target)
```

AST · строки 539–578

```
541 Объявляет — NodeRef nodeRef;
542 Если graph.TryFindNode(target, out nodeRef)
544   Объявляет — IJobStep? step;
545   Если job.TryGetStepForNode(nodeRef, out step)
547     Возвращает step.Outcome
550   Иначе
551     Возвращает JobStepOutcome.Unspecified
555 Объявляет — IAggregate? aggregate;
556 Если graph.TryFindAggregate(target, out aggregate)
558   Объявляет — IReadOnlyDictionary<NodeRef, IJobStep> stepForNode = GetStepForNodeMap(job);
560   Объявляет — bool warnings = false;
561   Перебор — foreach (NodeRef aggregateNodeRef in aggregate.Nodes)
563     Объявляет — IJobStep? step;
564     Если !stepForNode.TryGetValue(aggregateNodeRef, out step)
566       Возвращает JobStepOutcome.Unspecified
568     Если step.Outcome == JobStepOutcome.Failure
570       Возвращает JobStepOutcome.Failure
572     Обновляет warnings операцией |= с (step.Outcome == JobStepOutcome.Warnings)
574   Возвращает warnings ? JobStepOutcome.Warnings : JobStepOutcome.Success
577 Возвращает JobStepOutcome.Unspecified
```

<a id="sym-13268"></a>

## TryGetStepForNode

Source/Programs/Shared/EpicGames.Horde/Jobs/IJob.cs, строка 587 · method

```
TryGetStepForNode(this IJob job, NodeRef nodeRef, [NotNullWhen(true)] out IJobStep? jobStep)
```

AST · строки 587–604

```
589 Записывает в jobStep значение null
590 Перебор — foreach (IJobStepBatch batch in job.Batches)
592   Если batch.GroupIdx == nodeRef.GroupIdx
594     Перебор — foreach (IJobStep batchStep in batch.Steps)
596       Если batchStep.NodeIdx == nodeRef.NodeIdx
598         Записывает в jobStep значение batchStep
603 Возвращает jobStep != null
```

<a id="sym-13269"></a>

## GetStepForNodeMap

Source/Programs/Shared/EpicGames.Horde/Jobs/IJob.cs, строка 612 · method

```
GetStepForNodeMap(this IJob job)
```

AST · строки 612–624

```
614 Объявляет — Dictionary<NodeRef, IJobStep> stepForNode = [];
615 Перебор — foreach (IJobStepBatch batch in job.Batches)
617   Перебор — foreach (IJobStep batchStep in batch.Steps)
619     Объявляет — NodeRef batchNodeRef = new(batch.GroupIdx, batchStep.NodeIdx);
620     Записывает в stepForNode[batchNodeRef] значение batchStep
623 Возвращает stepForNode
```

<a id="sym-13270"></a>

## FindLatestStepForNode

Source/Programs/Shared/EpicGames.Horde/Jobs/IJob.cs, строка 632 · method

```
FindLatestStepForNode(this IJob job, NodeRef nodeRef)
```

AST · строки 632–650

```
634 Цикл — for (int batchIdx = job.Batches.Count - 1; batchIdx >= 0; batchIdx--)
636   Объявляет — IJobStepBatch batch = job.Batches[batchIdx];
637   Если batch.GroupIdx == nodeRef.GroupIdx
639     Цикл — for (int stepIdx = batch.Steps.Count - 1; stepIdx >= 0; stepIdx--)
641       Объявляет — IJobStep step = batch.Steps[stepIdx];
642       Если step.NodeIdx == nodeRef.NodeIdx
644         Возвращает new JobStepRefId(job.Id, batch.Id, step.Id)
649 Возвращает null
```

<a id="sym-13271"></a>

## GetTimingInfo

Source/Programs/Shared/EpicGames.Horde/Jobs/IJob.cs, строка 660 · method

```
GetTimingInfo(this IJob job, IGraph graph, IJobTiming jobTiming, ILogger logger)
```

AST · строки 660–746

```
662 Операция — #pragma warning disable IDE0054 // Use compound assignment
663 Объявляет — TimeSpan currentTime = DateTime.UtcNow - job.CreateTimeUtc;
665 Объявляет — Dictionary<INode, TimingInfo> nodeToTimingInfo = graph.Groups.SelectMany(x => x.Nodes).ToDictionary(x => x, x => new TimingInfo());
666 Перебор — foreach (IJobStepBatch batch in job.Batches)
668   Объявляет — INodeGroup group = graph.Groups[batch.GroupIdx];
671   Объявляет — TimingInfo timingInfo = new();
674   Объявляет — HashSet<INode> dependencyNodes = batch.GetStartDependencies(graph.Groups);
675   Вызывает timingInfo.WaitForAll(dependencyNodes.Select(x => nodeToTimingInfo[x]))
678   Если batch.StartTimeUtc != null
680     Записывает в timingInfo.TotalTimeToComplete значение batch.StartTimeUtc - job.CreateTimeUtc
684   Объявляет — TimeSpan? averageWaitTime = GetAverageWaitTime(graph, batch, jobTiming, logger);
685   Объявляет — TimeSpan? averageInitTime = GetAverageInitTime(graph, batch, jobTiming, logger);
688   Записывает в timingInfo.TotalWaitTime значение timingInfo.TotalWaitTime + (batch.GetWaitTime() ?? averageWaitTime)
689   Записывает в timingInfo.TotalInitTime значение timingInfo.TotalInitTime + (batch.GetInitTime() ?? averageInitTime)
692   Записывает в timingInfo.AverageTotalWaitTime значение timingInfo.AverageTotalWaitTime + averageWaitTime
693   Записывает в timingInfo.AverageTotalInitTime значение timingInfo.AverageTotalInitTime + averageInitTime
696   Перебор — foreach (IJobStep step in batch.Steps)
698     Объявляет — INode node = group.Nodes[step.NodeIdx];
701     Объявляет — IJobStepTiming? stepTimingInfo;
702     Вызывает jobTiming.TryGetStepTiming(node.Name, logger, out stepTimingInfo)
705     Если step.StartTimeUtc != null
707       Записывает в timingInfo.TotalTimeToComplete значение step.StartTimeUtc.Value - job.CreateTimeUtc
711     Если step.StartTimeUtc == null && currentTime > timingInfo.TotalTimeToComplete
713       Записывает в timingInfo.TotalTimeToComplete значение currentTime
717     Вызывает timingInfo.WaitForAll(graph.GetDependencies(node).Select(x => nodeToTimingInfo[x]))
720     Если step.FinishTimeUtc != null
722       Записывает в timingInfo.TotalTimeToComplete значение step.FinishTimeUtc.Value - job.CreateTimeUtc
725     Иначе
726       Записывает в timingInfo.TotalTimeToComplete значение timingInfo.TotalTimeToComplete + NullableTimeSpanFromSeconds(stepTimingInfo?.AverageDuration)
730     Если step.FinishTimeUtc == null && currentTime > timingInfo.TotalTimeToComplete
732       Записывает в timingInfo.TotalTimeToComplete значение currentTime
736     Записывает в timingInfo.AverageTotalTimeToComplete значение timingInfo.AverageTotalTimeToComplete + NullableTimeSpanFromSeconds(stepTimingInfo?.AverageDuration)
739     Объявляет — TimingInfo nodeTimingInfo = new(timingInfo);
740     Записывает в nodeTimingInfo.StepTiming значение stepTimingInfo
741     Записывает в nodeToTimingInfo[node] значение nodeTimingInfo
744 Возвращает nodeToTimingInfo
745 Операция — #pragma warning restore IDE0054 // Use compound assignment
```

<a id="sym-13272"></a>

## GetStepCompletionInfo

Source/Programs/Shared/EpicGames.Horde/Jobs/IJob.cs, строка 754 · method

```
GetStepCompletionInfo(this IJob job)
```

AST · строки 754–794

```
756 Объявляет — JobStepsCompletionInfo jobStepsCompletionInfo = new();
758 Перебор — foreach (IJobStepBatch batch in job.Batches)
760   Перебор — foreach (IJobStep step in batch.Steps)
762     Операция — jobStepsCompletionInfo.StepTotalCount++
764     Если step.State != JobStepState.Completed && step.State != JobStepState.Aborted && step.State != JobStepState.Skipped
766       Переходит к следующей итерации — continue;
769     Если step.FinishTimeUtc != null && step.StartTimeUtc != null
771       Объявляет — TimeSpan? stepDuration = step.FinishTimeUtc.Value - step.StartTimeUtc;
773       Если stepDuration != null
775         Обновляет jobStepsCompletionInfo.JobStepsTotalTime операцией += с (float)stepDuration.Value.TotalSeconds
779     Выбор ветви — switch (step.Outcome)
780       Операция — { case JobStepOutcome.Success: jobStepsCompletionInfo.StepPassCount++; break; case JobStepOutcome.Warnings: jobStepsCompletionInfo.StepWarningCount++; break; case JobStepOutcome.Failure: jobStepsCompletionInfo.StepFailureCount++; break; }
793 Возвращает jobStepsCompletionInfo
```

<a id="sym-13273"></a>

## GetAverageWaitTime

Source/Programs/Shared/EpicGames.Horde/Jobs/IJob.cs, строка 804 · method

```
GetAverageWaitTime(IGraph graph, IJobStepBatch batch, IJobTiming jobTiming, ILogger logger)
```

AST · строки 804–823

```
806 Объявляет — TimeSpan? waitTime = null;
807 Перебор — foreach (IJobStep step in batch.Steps)
809   Объявляет — INode node = graph.Groups[batch.GroupIdx].Nodes[step.NodeIdx];
810   Если jobTiming.TryGetStepTiming(node.Name, logger, out IJobStepTiming? timingInfo)
812     Если timingInfo.AverageWaitTime != null
814       Объявляет — TimeSpan stepWaitTime = TimeSpan.FromSeconds(timingInfo.AverageWaitTime.Value);
815       Если waitTime == null || stepWaitTime > waitTime.Value
817         Записывает в waitTime значение stepWaitTime
822 Возвращает waitTime
```

<a id="sym-13274"></a>

## GetAverageInitTime

Source/Programs/Shared/EpicGames.Horde/Jobs/IJob.cs, строка 833 · method

```
GetAverageInitTime(IGraph graph, IJobStepBatch batch, IJobTiming jobTiming, ILogger logger)
```

AST · строки 833–852

```
835 Объявляет — TimeSpan? initTime = null;
836 Перебор — foreach (IJobStep step in batch.Steps)
838   Объявляет — INode node = graph.Groups[batch.GroupIdx].Nodes[step.NodeIdx];
839   Если jobTiming.TryGetStepTiming(node.Name, logger, out IJobStepTiming? timingInfo)
841     Если timingInfo.AverageInitTime != null
843       Объявляет — TimeSpan stepInitTime = TimeSpan.FromSeconds(timingInfo.AverageInitTime.Value);
844       Если initTime == null || stepInitTime > initTime.Value
846         Записывает в initTime значение stepInitTime
851 Возвращает initTime
```

<a id="sym-13275"></a>

## NullableTimeSpanFromSeconds

Source/Programs/Shared/EpicGames.Horde/Jobs/IJob.cs, строка 859 · method

```
NullableTimeSpanFromSeconds(float? seconds)
```

AST · строки 859–869

```
861 Если seconds == null
863   Возвращает null
866 Иначе
867   Возвращает TimeSpan.FromSeconds(seconds.Value)
```

<a id="sym-13276"></a>

## TryGetStep

Source/Programs/Shared/EpicGames.Horde/Jobs/IJob.cs, строка 879 · method

```
TryGetStep(this IJob job, JobStepBatchId batchId, JobStepId stepId, [NotNullWhen(true)] out IJobStep? step)
```

AST · строки 879–887

```
881 Если !job.TryGetStep(stepId, out step) || step.Batch.Id != batchId
883   Записывает в step значение null
884   Возвращает false
886 Возвращает true
```

<a id="sym-13277"></a>

## GetNodesForLabel

Source/Programs/Shared/EpicGames.Horde/Jobs/IJob.cs, строка 896 · method

```
GetNodesForLabel(this IJob job, IGraph graph, int labelIdx)
```

AST · строки 896–927

```
898 Если labelIdx != -1 && labelIdx != graph.Labels.Count
901   Возвращает [.. graph.Labels[labelIdx].IncludedNodes]
904 Иначе
906   Объявляет — HashSet<NodeRef> unlabeledNodes = [];
907   Цикл — for (int groupIdx = 0; groupIdx < graph.Groups.Count; groupIdx++)
909     Объявляет — INodeGroup group = graph.Groups[groupIdx];
910     Цикл — for (int nodeIdx = 0; nodeIdx < group.Nodes.Count; nodeIdx++)
912       Вызывает unlabeledNodes.Add(new NodeRef(groupIdx, nodeIdx))
917   Объявляет — IReadOnlyDictionary<NodeRef, IJobStep> stepForNode = job.GetStepForNodeMap();
918   Перебор — foreach (ILabel label in graph.Labels)
920     Если label.RequiredNodes.Any(x => stepForNode.ContainsKey(x))
922       Вызывает unlabeledNodes.ExceptWith(label.IncludedNodes)
925   Возвращает unlabeledNodes
```

<a id="sym-13278"></a>

## GetLabelStateResponses

Source/Programs/Shared/EpicGames.Horde/Jobs/IJob.cs, строка 936 · method

```
GetLabelStateResponses(this IJob job, IGraph graph, List<GetLabelStateResponse> responses)
```

AST · строки 936–1025

```
939 Объявляет — IReadOnlyDictionary<NodeRef, IJobStep> stepForNode = job.GetStepForNodeMap();
942 Объявляет — HashSet<NodeRef> unlabeledNodes = [];
943 Цикл — for (int groupIdx = 0; groupIdx < graph.Groups.Count; groupIdx++)
945   Объявляет — INodeGroup group = graph.Groups[groupIdx];
946   Цикл — for (int nodeIdx = 0; nodeIdx < group.Nodes.Count; nodeIdx++)
948     Вызывает unlabeledNodes.Add(new NodeRef(groupIdx, nodeIdx))
953 Перебор — foreach (ILabel label in graph.Labels)
956   Объявляет — LabelState newState = LabelState.Unspecified;
957   Перебор — foreach (NodeRef requiredNodeRef in label.RequiredNodes)
959     Если stepForNode.ContainsKey(requiredNodeRef)
961       Записывает в newState значение LabelState.Complete
962       Выходит из ближайшего цикла или switch — break;
967   Объявляет — LabelOutcome newOutcome = LabelOutcome.Success;
968   Если newState == LabelState.Complete
970     Вызывает GetLabelState(label.IncludedNodes, stepForNode, out newState, out newOutcome)
971     Вызывает unlabeledNodes.ExceptWith(label.IncludedNodes)
975   Объявляет — GetLabelStateResponse response = new();
976   Записывает в response.DashboardName значение label.DashboardName
977   Записывает в response.DashboardCategory значение label.DashboardCategory
978   Записывает в response.UgsName значение label.UgsName
979   Записывает в response.UgsProject значение label.UgsProject
980   Записывает в response.State значение newState
981   Записывает в response.Outcome значение newOutcome
983   Перебор — foreach (NodeRef includedNodeRef in label.IncludedNodes)
985     Объявляет — IJobStep? includedStep;
986     Если stepForNode.TryGetValue(includedNodeRef, out includedStep)
988       Вызывает response.Steps.Add(includedStep.Id)
992   Вызывает responses.Add(response)
996 Вызывает unlabeledNodes.RemoveWhere(x => !stepForNode.ContainsKey(x))
999 Если graph.Groups.Count > 1 && graph.Groups[0].Nodes.Count > 0
1001   Объявляет — INode node = graph.Groups[0].Nodes[0];
1002   Если node.Name == IJob.SetupNodeName
1004     Объявляет — NodeRef nodeRef = new(0, 0);
1005     Если unlabeledNodes.Contains(nodeRef)
1007       Объявляет — IJobStep step = stepForNode[nodeRef];
1008       Если step.State == JobStepState.Completed && step.Outcome == JobStepOutcome.Success && responses.Count > 0
1010         Вызывает unlabeledNodes.Remove(nodeRef)
1017 Вызывает GetLabelState(unlabeledNodes, stepForNode, out LabelState otherState, out LabelOutcome otherOutcome)
1019 Объявляет — GetDefaultLabelStateResponse defaultResponse = new();
1020 Записывает в defaultResponse.State значение otherState
1021 Записывает в defaultResponse.Outcome значение otherOutcome
1022 Вызывает defaultResponse.Nodes.AddRange(unlabeledNodes.Select(x => graph.GetNode(x).Name))
1023 Вызывает defaultResponse.Steps.AddRange(unlabeledNodes.Select(x => stepForNode[x].Id))
1024 Возвращает defaultResponse
```

<a id="sym-13279"></a>

## GetLabelStates

Source/Programs/Shared/EpicGames.Horde/Jobs/IJob.cs, строка 1033 · method

```
GetLabelStates(this IJob job, IGraph graph)
```

AST · строки 1033–1074

```
1035 Объявляет — IReadOnlyDictionary<NodeRef, IJobStep> stepForNodeRef = job.GetStepForNodeMap();
1037 Объявляет — List<(LabelState, LabelOutcome)> states = [];
1038 Цикл — for (int idx = 0; idx < graph.Labels.Count; idx++)
1040   Объявляет — ILabel label = graph.Labels[idx];
1043   Объявляет — LabelState newState = LabelState.Unspecified;
1044   Объявляет — LabelOutcome newOutcome = LabelOutcome.Unspecified;
1047   Если label.RequiredNodes.Any(x => stepForNodeRef.ContainsKey(x))
1050     Объявляет — bool anySkipped = false;
1051     Объявляет — bool anyWarnings = false;
1052     Объявляет — bool anyFailed = false;
1053     Объявляет — bool anyPending = false;
1054     Перебор — foreach (NodeRef includedNode in label.IncludedNodes)
1056       Объявляет — IJobStep? step;
1057       Если stepForNodeRef.TryGetValue(includedNode, out step)
1059         Обновляет anyPending операцией |= с step.IsPending()
1060         Обновляет anySkipped операцией |= с step.State == JobStepState.Aborted || step.State == JobStepState.Skipped
1061         Обновляет anyFailed операцией |= с (step.Outcome == JobStepOutcome.Failure)
1062         Обновляет anyWarnings операцией |= с (step.Outcome == JobStepOutcome.Warnings)
1067     Записывает в newState значение anyPending ? LabelState.Running : LabelState.Complete
1068     Записывает в newOutcome значение anyFailed ? LabelOutcome.Failure : anyWarnings ? LabelOutcome.Warnings : anySkipped ? LabelOutcome.Unspecified : LabelOutcome.Success
1071   Вызывает states.Add((newState, newOutcome))
1073 Возвращает states
```

<a id="sym-13280"></a>

## GetUgsBadgeStates

Source/Programs/Shared/EpicGames.Horde/Jobs/IJob.cs, строка 1082 · method

```
GetUgsBadgeStates(this IJob job, IGraph graph)
```

AST · строки 1082–1086

```
1084 Объявляет — IReadOnlyList<(LabelState, LabelOutcome)> labelStates = GetLabelStates(job, graph);
1085 Возвращает job.GetUgsBadgeStates(graph, labelStates)
```

<a id="sym-13281"></a>

## GetUgsBadgeStates

Source/Programs/Shared/EpicGames.Horde/Jobs/IJob.cs, строка 1096 · method

```
GetUgsBadgeStates(this IJob job, IGraph graph, IReadOnlyList<(LabelState, LabelOutcome)> labelStates)
```

AST · строки 1096–1155

```
1099 Объявляет — Dictionary<int, UgsBadgeState> ugsBadgeStates = [];
1100 Цикл — for (int labelIdx = 0; labelIdx < labelStates.Count; ++labelIdx)
1102   Если graph.Labels[labelIdx].UgsName == null
1104     Переходит к следующей итерации — continue;
1107   Записывает в (LabelState state, LabelOutcome outcome) значение labelStates[labelIdx]
1108   Выбор ветви — switch (state)
1109     Операция — { case LabelState.Complete: { switch (outcome) { case LabelOutcome.Success: { ugsBadgeStates.Add(labelIdx, UgsBadgeState.Success); break; } case LabelOutcome.Warnings: { ugsBadgeStates.Add(labelIdx, UgsBadgeState.Warning); break; } case LabelOutcome.Failure: { ugsBadgeStates.Add(labelIdx, UgsBadgeState.Failure); break; } case LabelOutcome.Unspecified: { ugsBadgeStates.Add(labelIdx, UgsBadgeState.Skipped); break; } } break; } case LabelState.Running: { ugsBadgeStates.Add(labelIdx, UgsBadgeState.Starting); break; } case LabelState.Unspecified: { ugsBadgeStates.Add(labelIdx, UgsBadgeState.Skipped); break; } }
1154 Возвращает ugsBadgeStates
```

<a id="sym-13282"></a>

## GetJobState

Source/Programs/Shared/EpicGames.Horde/Jobs/IJob.cs, строка 1164 · method

```
GetJobState(this IJob job, IReadOnlyDictionary<NodeRef, IJobStep> stepForNode, out LabelState newState, out LabelOutcome newOutcome)
```

AST · строки 1164–1175

```
1166 Объявляет — List<NodeRef> nodes = [];
1167 Перебор — foreach (IJobStepBatch batch in job.Batches)
1169   Перебор — foreach (IJobStep step in batch.Steps)
1171     Вызывает nodes.Add(new NodeRef(batch.GroupIdx, step.NodeIdx))
1174 Вызывает GetLabelState(nodes, stepForNode, out newState, out newOutcome)
```

<a id="sym-13283"></a>

## GetLabelState

Source/Programs/Shared/EpicGames.Horde/Jobs/IJob.cs, строка 1184 · method

```
GetLabelState(IEnumerable<NodeRef> includedNodes, IReadOnlyDictionary<NodeRef, IJobStep> stepForNode, out LabelState newState, out LabelOutcome newOutcome)
```

AST · строки 1184–1210

```
1186 Записывает в newState значение LabelState.Complete
1187 Записывает в newOutcome значение LabelOutcome.Success
1188 Перебор — foreach (NodeRef includedNodeRef in includedNodes)
1190   Объявляет — IJobStep? includedStep;
1191   Если stepForNode.TryGetValue(includedNodeRef, out includedStep)
1194     Если includedStep.State != JobStepState.Completed && includedStep.State != JobStepState.Skipped && includedStep.State != JobStepState.Aborted
1196       Записывает в newState значение LabelState.Running
1200     Если includedStep.State == JobStepState.Skipped || includedStep.State == JobStepState.Aborted || includedStep.Outcome == JobStepOutcome.Failure
1202       Записывает в newOutcome значение LabelOutcome.Failure
1204     Иначе
1204       Если includedStep.Outcome == JobStepOutcome.Warnings && newOutcome == LabelOutcome.Success
1206         Записывает в newOutcome значение LabelOutcome.Warnings
```

<a id="sym-13284"></a>

## GetArtifactKey

Source/Programs/Shared/EpicGames.Horde/Jobs/IJob.cs, строка 1215 · method

```
GetArtifactKey(this IJob job)
```

AST · строки 1215–1218

```
1217 Возвращает $"job:{job.Id}"
```

<a id="sym-13285"></a>

## GetArtifactKey

Source/Programs/Shared/EpicGames.Horde/Jobs/IJob.cs, строка 1223 · method

```
GetArtifactKey(this IJob job, IJobStep jobStep)
```

AST · строки 1223–1226

```
1225 Возвращает $"job:{job.Id}/step:{jobStep.Id}"
```

<a id="sym-13286"></a>

## SkipBatchAsync

Source/Programs/Shared/EpicGames.Horde/Jobs/IJob.cs, строка 1229 · method

```
SkipBatchAsync(this IJob job, JobStepBatchId batchId, JobStepBatchError error, CancellationToken cancellationToken)
```

AST · строки 1229–1247

```
1231 Цикл — for (; ; )
1233   Объявляет — IJob? newJob = await job.TrySkipBatchAsync(batchId, error, cancellationToken);
1234   Если newJob != null
1236     Возвращает newJob
1239   Записывает в newJob значение await job.RefreshAsync(cancellationToken)
1240   Если newJob == null
1242     Возвращает null
1245   Записывает в job значение newJob
```

<a id="sym-13287"></a>

## SkipAllBatchesAsync

Source/Programs/Shared/EpicGames.Horde/Jobs/IJob.cs, строка 1250 · method

```
SkipAllBatchesAsync(this IJob job, JobStepBatchError reason, CancellationToken cancellationToken)
```

AST · строки 1250–1268

```
1252 Цикл — for (; ; )
1254   Объявляет — IJob? newJob = await job.TrySkipAllBatchesAsync(reason, cancellationToken);
1255   Если newJob != null
1257     Возвращает newJob
1260   Записывает в newJob значение await job.RefreshAsync(cancellationToken)
1261   Если newJob == null
1263     Возвращает null
1266   Записывает в job значение newJob
```

<a id="sym-13288"></a>

## TryGetStep

Source/Programs/Shared/EpicGames.Horde/Jobs/IJob.cs, строка 1374 · method

```
TryGetStep(this IJobStepBatch batch, JobStepId stepId, [NotNullWhen(true)] out IJobStep? step)
```

AST · строки 1374–1378

```
1376 Записывает в step значение batch.Steps.FirstOrDefault(x => x.Id == stepId)
1377 Возвращает step != null
```

<a id="sym-13289"></a>

## CanBeAppendedTo

Source/Programs/Shared/EpicGames.Horde/Jobs/IJob.cs, строка 1385 · method

```
CanBeAppendedTo(this IJobStepBatch batch)
```

AST · строки 1385–1388

```
1387 Возвращает batch.State <= JobStepBatchState.Running
```

<a id="sym-13290"></a>

## GetWaitTime

Source/Programs/Shared/EpicGames.Horde/Jobs/IJob.cs, строка 1395 · method

```
GetWaitTime(this IJobStepBatch batch)
```

AST · строки 1395–1405

```
1397 Если batch.StartTimeUtc == null || batch.ReadyTimeUtc == null
1399   Возвращает null
1402 Иначе
1403   Возвращает batch.StartTimeUtc.Value - batch.ReadyTimeUtc.Value
```

<a id="sym-13291"></a>

## GetInitTime

Source/Programs/Shared/EpicGames.Horde/Jobs/IJob.cs, строка 1412 · method

```
GetInitTime(this IJobStepBatch batch)
```

AST · строки 1412–1425

```
1414 Если batch.StartTimeUtc != null
1416   Перебор — foreach (IJobStep step in batch.Steps)
1418     Если step.StartTimeUtc != null
1420       Возвращает step.StartTimeUtc - batch.StartTimeUtc.Value
1424 Возвращает null
```

<a id="sym-13292"></a>

## GetStartDependencies

Source/Programs/Shared/EpicGames.Horde/Jobs/IJob.cs, строка 1433 · method

```
GetStartDependencies(this IJobStepBatch batch, IReadOnlyList<INodeGroup> groups)
```

AST · строки 1433–1437

```
1435 Объявляет — List<INode> batchNodes = batch.Steps.ConvertAll(x => groups[batch.GroupIdx].Nodes[x.NodeIdx]);
1436 Возвращает GetStartDependencies(batchNodes, groups)
```

<a id="sym-13293"></a>

## GetStartDependencies

Source/Programs/Shared/EpicGames.Horde/Jobs/IJob.cs, строка 1445 · method

```
GetStartDependencies(IEnumerable<INode> batchNodes, IReadOnlyList<INodeGroup> groups)
```

AST · строки 1445–1466

```
1448 Объявляет — List<INode> nodes = [.. batchNodes];
1449 Если nodes.Any(x => x.RunEarly)
1451   Вызывает nodes.RemoveAll(x => !x.RunEarly)
1455 Объявляет — HashSet<INode> dependencies = [];
1456 Перебор — foreach (INode node in nodes)
1458   Вызывает dependencies.UnionWith(node.InputDependencies.Select(x => groups[x.GroupIdx].Nodes[x.NodeIdx]))
1459   Вызывает dependencies.UnionWith(node.OptionalInputDependencies.Select(x => groups[x.GroupIdx].Nodes[x.NodeIdx]))
1460   Вызывает dependencies.UnionWith(node.OrderDependencies.Select(x => groups[x.GroupIdx].Nodes[x.NodeIdx]))
1464 Вызывает dependencies.ExceptWith(batchNodes)
1465 Возвращает dependencies
```

<a id="sym-13294"></a>

## IsPendingState

Source/Programs/Shared/EpicGames.Horde/Jobs/IJob.cs, строка 1654 · method

```
IsPendingState(JobStepState state)
```

AST · строки 1654–1657

```
1656 Возвращает state != JobStepState.Aborted && state != JobStepState.Completed && state != JobStepState.Skipped
```

<a id="sym-13295"></a>

## IsPending

Source/Programs/Shared/EpicGames.Horde/Jobs/IJob.cs, строка 1663 · method

```
IsPending(this IJobStep step)
```

AST · строки 1663–1664

```
1664 Результат выражения — IsPendingState(step.State)
```

<a id="sym-13296"></a>

## HasTimedOut

Source/Programs/Shared/EpicGames.Horde/Jobs/IJob.cs, строка 1672 · method

```
HasTimedOut(this IJobStep step, DateTime utcNow)
```

AST · строки 1672–1683

```
1674 Если step.State == JobStepState.Running && step.StartTimeUtc != null
1676   Объявляет — TimeSpan elapsed = utcNow - step.StartTimeUtc.Value;
1677   Если elapsed > TimeSpan.FromHours(24.0)
1679     Возвращает true
1682 Возвращает false
```

<a id="sym-13297"></a>

## TimingInfo

Source/Programs/Shared/EpicGames.Horde/Jobs/IJob.cs, строка 1729 · method

```
TimingInfo()
```

Границы Ctags · строки 1729–1738

```
1731 Записывает в TotalWaitTime значение TimeSpan.Zero
1732 Записывает в TotalInitTime значение TimeSpan.Zero
1733 Записывает в TotalTimeToComplete значение TimeSpan.Zero
1735 Записывает в AverageTotalWaitTime значение TimeSpan.Zero
1736 Записывает в AverageTotalInitTime значение TimeSpan.Zero
1737 Записывает в AverageTotalTimeToComplete значение TimeSpan.Zero
```

<a id="sym-13298"></a>

## TimingInfo

Source/Programs/Shared/EpicGames.Horde/Jobs/IJob.cs, строка 1744 · method

```
TimingInfo(TimingInfo other)
```

Границы Ctags · строки 1744–1753

```
1746 Записывает в TotalWaitTime значение other.TotalWaitTime
1747 Записывает в TotalInitTime значение other.TotalInitTime
1748 Записывает в TotalTimeToComplete значение other.TotalTimeToComplete
1750 Записывает в AverageTotalWaitTime значение other.AverageTotalWaitTime
1751 Записывает в AverageTotalInitTime значение other.AverageTotalInitTime
1752 Записывает в AverageTotalTimeToComplete значение other.AverageTotalTimeToComplete
```

<a id="sym-13299"></a>

## WaitFor

Source/Programs/Shared/EpicGames.Horde/Jobs/IJob.cs, строка 1759 · method

```
WaitFor(TimingInfo other)
```

AST · строки 1759–1780

```
1761 Если TotalTimeToComplete != null
1763   Если other.TotalTimeToComplete == null || other.TotalTimeToComplete.Value > TotalTimeToComplete.Value
1765     Записывает в TotalInitTime значение other.TotalInitTime
1766     Записывает в TotalWaitTime значение other.TotalWaitTime
1767     Записывает в TotalTimeToComplete значение other.TotalTimeToComplete
1771 Если AverageTotalTimeToComplete != null
1773   Если other.AverageTotalTimeToComplete == null || other.AverageTotalTimeToComplete.Value > AverageTotalTimeToComplete.Value
1775     Записывает в AverageTotalInitTime значение other.AverageTotalInitTime
1776     Записывает в AverageTotalWaitTime значение other.AverageTotalWaitTime
1777     Записывает в AverageTotalTimeToComplete значение other.AverageTotalTimeToComplete
```

<a id="sym-13300"></a>

## WaitForAll

Source/Programs/Shared/EpicGames.Horde/Jobs/IJob.cs, строка 1786 · method

```
WaitForAll(IEnumerable<TimingInfo> others)
```

AST · строки 1786–1792

```
1788 Перебор — foreach (TimingInfo other in others)
1790   Вызывает WaitFor(other)
```

<a id="sym-13301"></a>

## Max

Source/Programs/Shared/EpicGames.Horde/Jobs/IJob.cs, строка 1799 · method

```
Max(IEnumerable<TimingInfo> others)
```

AST · строки 1799–1804

```
1801 Объявляет — TimingInfo timingInfo = new();
1802 Вызывает timingInfo.WaitForAll(others)
1803 Возвращает timingInfo
```

<a id="sym-13302"></a>

## CopyToResponse

Source/Programs/Shared/EpicGames.Horde/Jobs/IJob.cs, строка 1809 · method

```
CopyToResponse(GetTimingInfoResponse response)
```

AST · строки 1809–1818

```
1811 Записывает в response.TotalWaitTime значение (float?)TotalWaitTime?.TotalSeconds
1812 Записывает в response.TotalInitTime значение (float?)TotalInitTime?.TotalSeconds
1813 Записывает в response.TotalTimeToComplete значение (float?)TotalTimeToComplete?.TotalSeconds
1815 Записывает в response.AverageTotalWaitTime значение (float?)AverageTotalWaitTime?.TotalSeconds
1816 Записывает в response.AverageTotalInitTime значение (float?)AverageTotalInitTime?.TotalSeconds
1817 Записывает в response.AverageTotalTimeToComplete значение (float?)AverageTotalTimeToComplete?.TotalSeconds
```

<a id="sym-13303"></a>

## JobId

Source/Programs/Shared/EpicGames.Horde/Jobs/JobId.cs, строка 16 · method

```
JobId(BinaryId Id)
```

Границы Ctags с фрагментами · строки 16–28

```
21 Объявляет — public static JobId Empty
21 Фрагмент с неоднозначным синтаксисом — { get; } = default;
24 Вложенное определение — public static JobId Parse(string text) => new(BinaryId.Parse(text));
27 Вложенное определение — public override string ToString() => Id.ToString();
```

<a id="sym-13304"></a>

## MergeDefaults

Source/Programs/Shared/EpicGames.Horde/Jobs/JobMessages.cs, строка 114 · method

```
MergeDefaults(JobOptions other)
```

AST · строки 114–123

```
116 Обновляет Executor операцией ??= с other.Executor
117 Обновляет UseWine операцией ??= с other.UseWine
118 Обновляет RunInSeparateProcess операцией ??= с other.RunInSeparateProcess
119 Обновляет WorkspaceMaterializer операцией ??= с other.WorkspaceMaterializer
120 Вызывает Container.MergeDefaults(other.Container)
121 Обновляет ExpireAfterDays операцией ??= с other.ExpireAfterDays
122 Обновляет Driver операцией ??= с other.Driver
```

<a id="sym-13305"></a>

## MergeDefaults

Source/Programs/Shared/EpicGames.Horde/Jobs/JobMessages.cs, строка 180 · method

```
MergeDefaults(JobContainerOptions other)
```

AST · строки 180–186

```
182 Обновляет Enabled операцией ??= с other.Enabled
183 Обновляет ImageUrl операцией ??= с other.ImageUrl
184 Обновляет ContainerEngineExecutable операцией ??= с other.ContainerEngineExecutable
185 Обновляет ExtraArguments операцией ??= с other.ExtraArguments
```

<a id="sym-13306"></a>

## ChangeQueryMessage

Source/Programs/Shared/EpicGames.Horde/Jobs/JobMessages.cs, строка 216 · method

```
ChangeQueryMessage()
```

Границы Ctags · строки 216–217

```
217 Пустое тело функции.
```

<a id="sym-13307"></a>

## ChangeQueryMessage

Source/Programs/Shared/EpicGames.Horde/Jobs/JobMessages.cs, строка 222 · method

```
ChangeQueryMessage(IChangeQuery other)
```

Границы Ctags · строки 222–230

```
224 Записывает в Name значение other.Name
225 Записывает в Condition значение other.Condition
226 Записывает в TemplateId значение other.TemplateId
227 Записывает в Target значение other.Target
228 Записывает в Outcomes значение other.Outcomes?.ToList()
229 Записывает в CommitTag значение other.CommitTag
```

<a id="sym-13308"></a>

## CreateJobRequest

Source/Programs/Shared/EpicGames.Horde/Jobs/JobMessages.cs, строка 370 · method

```
CreateJobRequest(StreamId streamId, TemplateId templateId)
```

Границы Ctags · строки 370–374

```
372 Записывает в StreamId значение streamId
373 Записывает в TemplateId значение templateId
```

<a id="sym-13309"></a>

## CreateJobResponse

Source/Programs/Shared/EpicGames.Horde/Jobs/JobMessages.cs, строка 391 · method

```
CreateJobResponse(string id)
```

Границы Ctags · строки 391–394

```
393 Записывает в Id значение id
```

<a id="sym-13310"></a>

## GetJobReportResponse

Source/Programs/Shared/EpicGames.Horde/Jobs/JobMessages.cs, строка 503 · method

```
GetJobReportResponse(string name, JobReportPlacement placement)
```

Границы Ctags · строки 503–507

```
505 Записывает в Name значение name
506 Записывает в Placement значение placement
```

<a id="sym-13311"></a>

## GetJobResponse

Source/Programs/Shared/EpicGames.Horde/Jobs/JobMessages.cs, строка 761 · method

```
GetJobResponse(JobId jobId, StreamId streamId, TemplateId templateId, string name)
```

Границы Ctags · строки 761–767

```
763 Записывает в Id значение jobId
764 Записывает в StreamId значение streamId
765 Записывает в TemplateId значение templateId
766 Записывает в Name значение name
```

<a id="sym-13312"></a>

## GetJobResponse

Source/Programs/Shared/EpicGames.Horde/Jobs/JobMessages.cs, строка 773 · method

```
GetJobResponse()
```

Границы Ctags · строки 773–776

```
775 Записывает в Name значение ""
```

<a id="sym-13313"></a>

## FindJobTimingsResponse

Source/Programs/Shared/EpicGames.Horde/Jobs/JobMessages.cs, строка 848 · method

```
FindJobTimingsResponse(Dictionary<string, GetJobTimingResponse> timings)
```

Границы Ctags · строки 848–851

```
850 Записывает в Timings значение timings
```

<a id="sym-13314"></a>

## JobStepOutputRef

Source/Programs/Shared/EpicGames.Horde/Jobs/JobMessages.cs, строка 921 · method

```
JobStepOutputRef(JobStepId StepId, int OutputIdx)
```

Комментарий исходника

```
<summary>
Reference to the output of a step within the job
</summary>
<param name="StepId">Step producing the output</param>
<param name="OutputIdx">Index of the output from this step</param>
```

<a id="sym-13315"></a>

## JobStepBatchId

Source/Programs/Shared/EpicGames.Horde/Jobs/JobStepBatchId.cs, строка 16 · method

```
JobStepBatchId(SubResourceId SubResourceId)
```

AST · строки 16–34

```
21 Инициализирует — : this(new SubResourceId(value))
22 Пустое тело функции.
```

<a id="sym-13316"></a>

## JobStepId

Source/Programs/Shared/EpicGames.Horde/Jobs/JobStepId.cs, строка 16 · method

```
JobStepId(SubResourceId Id)
```

AST · строки 16–49

```
21 Инициализирует — : this(new SubResourceId(value))
22 Пустое тело функции.
```

<a id="sym-13317"></a>

## JobStepRefId

Source/Programs/Shared/EpicGames.Horde/Jobs/JobStepRefId.cs, строка 34 · method

```
JobStepRefId(JobId jobId, JobStepBatchId batchId, JobStepId stepId)
```

Границы Ctags · строки 34–39

```
36 Записывает в JobId значение jobId
37 Записывает в BatchId значение batchId
38 Записывает в StepId значение stepId
```

<a id="sym-13318"></a>

## Parse

Source/Programs/Shared/EpicGames.Horde/Jobs/JobStepRefId.cs, строка 46 · method

```
Parse(string text)
```

AST · строки 46–50

```
48 Объявляет — string[] components = text.Split(':');
49 Возвращает new JobStepRefId(JobId.Parse(components[0]), JobStepBatchId.Parse(components[1]), JobStepId.Parse(components[2]))
```

<a id="sym-13319"></a>

## ToString

Source/Programs/Shared/EpicGames.Horde/Jobs/JobStepRefId.cs, строка 56 · method

```
ToString()
```

AST · строки 56–59

```
58 Возвращает $"{JobId}:{BatchId}:{StepId}"
```

<a id="sym-13320"></a>

## GetHashCode

Source/Programs/Shared/EpicGames.Horde/Jobs/JobStepRefId.cs, строка 62 · method

```
GetHashCode()
```

AST · строки 62–62

```
62 Результат выражения — HashCode.Combine(JobId, BatchId, StepId)
```

<a id="sym-13321"></a>

## Equals

Source/Programs/Shared/EpicGames.Horde/Jobs/JobStepRefId.cs, строка 68 · method

```
Equals(JobStepRefId other)
```

AST · строки 68–71

```
70 Возвращает JobId.Equals(other.JobId) && BatchId.Equals(other.BatchId) && StepId.Equals(other.StepId)
```

<a id="sym-13322"></a>

## CompareTo

Source/Programs/Shared/EpicGames.Horde/Jobs/JobStepRefId.cs, строка 74 · method

```
CompareTo(JobStepRefId other)
```

AST · строки 74–89

```
76 Объявляет — int result = JobId.Id.CompareTo(other.JobId.Id);
77 Если result != 0
79   Возвращает result
82 Записывает в result значение BatchId.SubResourceId.Value.CompareTo(other.BatchId.SubResourceId.Value)
83 Если result != 0
85   Возвращает result
88 Возвращает StepId.Id.Value.CompareTo(other.StepId.Id.Value)
```

<a id="sym-13323"></a>

## operator ==

Source/Programs/Shared/EpicGames.Horde/Jobs/JobStepRefId.cs, строка 92 · method

```
operator ==(JobStepRefId lhs, JobStepRefId rhs)
```

Комментарий исходника

```
<inheritdoc/>
```

<a id="sym-13324"></a>

## operator !=

Source/Programs/Shared/EpicGames.Horde/Jobs/JobStepRefId.cs, строка 95 · method

```
operator !=(JobStepRefId lhs, JobStepRefId rhs)
```

Комментарий исходника

```
<inheritdoc/>
```

<a id="sym-13325"></a>

## operator <

Source/Programs/Shared/EpicGames.Horde/Jobs/JobStepRefId.cs, строка 98 · method

```
operator <(JobStepRefId lhs, JobStepRefId rhs)
```

Комментарий исходника

```
<inheritdoc/>
```

<a id="sym-13326"></a>

## operator <=

Source/Programs/Shared/EpicGames.Horde/Jobs/JobStepRefId.cs, строка 104 · method

```
operator <=(JobStepRefId lhs, JobStepRefId rhs)
```

Комментарий исходника

```
<inheritdoc/>
```

<a id="sym-13327"></a>

## operator >=

Source/Programs/Shared/EpicGames.Horde/Jobs/JobStepRefId.cs, строка 107 · method

```
operator >=(JobStepRefId lhs, JobStepRefId rhs)
```

Комментарий исходника

```
<inheritdoc/>
```

<a id="sym-13328"></a>

## GetNextTriggerTimeUtc

Source/Programs/Shared/EpicGames.Horde/Jobs/Schedules/ISchedule.cs, строка 151 · method

```
GetNextTriggerTimeUtc(this ISchedule schedule, TimeZoneInfo timeZone)
```

AST · строки 151–154

```
153 Возвращает schedule.GetNextTriggerTimeUtc(schedule.LastTriggerTimeUtc, timeZone)
```

<a id="sym-13329"></a>

## GetNextTriggerTimeUtc

Source/Programs/Shared/EpicGames.Horde/Jobs/Schedules/ISchedule.cs, строка 163 · method

```
GetNextTriggerTimeUtc(this ISchedule schedule, DateTime lastTimeUtc, TimeZoneInfo timeZone)
```

AST · строки 163–175

```
165 Объявляет — DateTime? nextTriggerTimeUtc = null;
166 Перебор — foreach (ISchedulePattern pattern in schedule.Patterns)
168   Объявляет — DateTime patternTriggerTime = pattern.GetNextTriggerTimeUtc(lastTimeUtc, timeZone);
169   Если nextTriggerTimeUtc == null || patternTriggerTime < nextTriggerTimeUtc
171     Записывает в nextTriggerTimeUtc значение patternTriggerTime
174 Возвращает nextTriggerTimeUtc
```

<a id="sym-13330"></a>

## GetNextTriggerTimeUtc

Source/Programs/Shared/EpicGames.Horde/Jobs/Schedules/ISchedule.cs, строка 184 · method

```
GetNextTriggerTimeUtc(this ISchedulePattern pattern, DateTime lastTimeUtc, TimeZoneInfo timeZone)
```

AST · строки 184–223

```
187 Объявляет — DateTimeOffset lastTime = TimeZoneInfo.ConvertTime((DateTimeOffset)lastTimeUtc, timeZone);
190 Объявляет — DateTimeOffset baseTime = new(lastTime.Year, lastTime.Month, lastTime.Day, 0, 0, 0, lastTime.Offset);
191 Цикл — for (; ; )
193   Если pattern.DaysOfWeek == null || pattern.DaysOfWeek.Contains(baseTime.DayOfWeek)
196     Объявляет — int lastTimeMinutes = (int)(lastTime - baseTime).TotalMinutes;
199     Если lastTimeMinutes < pattern.MinTime.Minutes
201       Возвращает baseTime.AddMinutes(pattern.MinTime.Minutes).UtcDateTime
205     Если pattern.Interval != null && pattern.Interval.Minutes > 0
207       Объявляет — int actualMaxTime = pattern.MaxTime?.Minutes ?? ((24 * 60) - 1);
208       Если lastTimeMinutes < actualMaxTime
210         Объявляет — int lastIndex = (lastTimeMinutes - pattern.MinTime.Minutes) / pattern.Interval.Minutes;
211         Объявляет — int nextIndex = lastIndex + 1;
213         Объявляет — int nextTimeMinutes = pattern.MinTime.Minutes + (nextIndex * pattern.Interval.Minutes);
214         Если nextTimeMinutes <= actualMaxTime
216           Возвращает baseTime.AddMinutes(nextTimeMinutes).UtcDateTime
221   Записывает в baseTime значение baseTime.AddDays(1.0)
```

<a id="sym-13331"></a>

## ScheduleInterval

Source/Programs/Shared/EpicGames.Horde/Jobs/Schedules/ScheduleInterval.cs, строка 17 · method

```
ScheduleInterval(int Minutes)
```

Границы Ctags · строки 17–25

```
22 Вложенное определение — [return: NotNullIfNotNull(nameof(text))]
```

<a id="sym-13332"></a>

## Read

Source/Programs/Shared/EpicGames.Horde/Jobs/Schedules/ScheduleInterval.cs, строка 30 · method

```
Read(ref Utf8JsonReader reader, Type typeToConvert, JsonSerializerOptions options)
```

AST · строки 30–40

```
32 Если reader.TokenType == JsonTokenType.Number
34   Возвращает new ScheduleInterval(reader.GetInt32())
37 Иначе
38   Возвращает ScheduleInterval.Parse(reader.GetString())
```

<a id="sym-13333"></a>

## Write

Source/Programs/Shared/EpicGames.Horde/Jobs/Schedules/ScheduleInterval.cs, строка 43 · method

```
Write(Utf8JsonWriter writer, ScheduleInterval value, JsonSerializerOptions options)
```

AST · строки 43–46

```
45 Вызывает writer.WriteNumberValue(value.Minutes)
```

<a id="sym-13334"></a>

## GetScheduleResponse

Source/Programs/Shared/EpicGames.Horde/Jobs/Schedules/ScheduleMessages.cs, строка 98 · method

```
GetScheduleResponse()
```

Границы Ctags · строки 98–104

```
100 Записывает в Patterns значение []
101 Записывает в TemplateParameters значение []
102 Записывает в NextTriggerTimesUTC значение []
103 Записывает в ActiveJobs значение []
```

<a id="sym-13335"></a>

## GetScheduleResponse

Source/Programs/Shared/EpicGames.Horde/Jobs/Schedules/ScheduleMessages.cs, строка 111 · method

```
GetScheduleResponse(ISchedule schedule, TimeZoneInfo schedulerTimeZone)
```

Границы Ctags · строки 111–138

```
113 Записывает в Enabled значение schedule.Enabled
114 Записывает в MaxActive значение schedule.MaxActive
115 Записывает в MaxChanges значение schedule.MaxChanges
116 Записывает в RequireSubmittedChange значение schedule.RequireSubmittedChange
117 Записывает в Gate значение (schedule.Gate == null) ? null : new GetScheduleGateResponse(schedule.Gate)
118 Записывает в Commits значение schedule.Commits?.ToList()
119 Записывает в TemplateParameters значение schedule.TemplateParameters.ToDictionary()
120 Записывает в Patterns значение schedule.Patterns.ConvertAll(x => new GetSchedulePatternResponse(x))
121 Записывает в LastTriggerCommitId значение schedule.LastTriggerCommitId
122 Записывает в LastTriggerTime значение schedule.LastTriggerTimeUtc
123 Записывает в ActiveJobs значение [.. schedule.ActiveJobs]
125 Объявляет — DateTime curTime = schedule.LastTriggerTimeUtc;
126 Записывает в NextTriggerTimesUTC значение []
127 Цикл — for (int i = 0; i < 16; i++)
129   Объявляет — DateTime? nextTime = schedule.GetNextTriggerTimeUtc(curTime, schedulerTimeZone);
130   Если nextTime == null
132     Выходит из ближайшего цикла или switch — break;
135   Записывает в curTime значение nextTime.Value
136   Вызывает NextTriggerTimesUTC.Add(curTime)
```

<a id="sym-13336"></a>

## GetScheduleGateResponse

Source/Programs/Shared/EpicGames.Horde/Jobs/Schedules/ScheduleMessages.cs, строка 159 · method

```
GetScheduleGateResponse()
```

Границы Ctags · строки 159–162

```
161 Записывает в Target значение String.Empty
```

<a id="sym-13337"></a>

## GetScheduleGateResponse

Source/Programs/Shared/EpicGames.Horde/Jobs/Schedules/ScheduleMessages.cs, строка 167 · method

```
GetScheduleGateResponse(IScheduleGate gate)
```

Границы Ctags · строки 167–171

```
169 Записывает в TemplateId значение gate.TemplateId
170 Записывает в Target значение gate.Target
```

<a id="sym-13338"></a>

## GetSchedulePatternResponse

Source/Programs/Shared/EpicGames.Horde/Jobs/Schedules/ScheduleMessages.cs, строка 202 · method

```
GetSchedulePatternResponse()
```

Границы Ctags · строки 202–204

```
203 Пустое тело функции.
```

<a id="sym-13339"></a>

## GetSchedulePatternResponse

Source/Programs/Shared/EpicGames.Horde/Jobs/Schedules/ScheduleMessages.cs, строка 209 · method

```
GetSchedulePatternResponse(ISchedulePattern pattern)
```

Границы Ctags · строки 209–215

```
211 Записывает в DaysOfWeek значение pattern.DaysOfWeek?.ToList()
212 Записывает в MinTime значение pattern.MinTime
213 Записывает в MaxTime значение pattern.MaxTime
214 Записывает в Interval значение pattern.Interval
```

<a id="sym-13340"></a>

## GetScheduleForecastResponse

Source/Programs/Shared/EpicGames.Horde/Jobs/Schedules/ScheduleMessages.cs, строка 232 · method

```
GetScheduleForecastResponse(List<DateTime> times)
```

Границы Ctags · строки 232–235

```
234 Записывает в Times значение times
```

<a id="sym-13341"></a>

## ScheduleTimeOfDay

Source/Programs/Shared/EpicGames.Horde/Jobs/Schedules/ScheduleTimeOfDay.cs, строка 17 · method

```
ScheduleTimeOfDay(int Minutes)
```

Границы Ctags · строки 17–25

```
22 Вложенное определение — [return: NotNullIfNotNull(nameof(text))]
```

<a id="sym-13342"></a>

## Read

Source/Programs/Shared/EpicGames.Horde/Jobs/Schedules/ScheduleTimeOfDay.cs, строка 30 · method

```
Read(ref Utf8JsonReader reader, Type typeToConvert, JsonSerializerOptions options)
```

AST · строки 30–40

```
32 Если reader.TokenType == JsonTokenType.Number
34   Возвращает new ScheduleTimeOfDay(reader.GetInt32())
37 Иначе
38   Возвращает ScheduleTimeOfDay.Parse(reader.GetString())
```

<a id="sym-13343"></a>

## Write

Source/Programs/Shared/EpicGames.Horde/Jobs/Schedules/ScheduleTimeOfDay.cs, строка 43 · method

```
Write(Utf8JsonWriter writer, ScheduleTimeOfDay value, JsonSerializerOptions options)
```

AST · строки 43–46

```
45 Вызывает writer.WriteNumberValue(value.Minutes)
```

<a id="sym-13344"></a>

## SubResourceId

Source/Programs/Shared/EpicGames.Horde/Jobs/SubResourceId.cs, строка 28 · method

```
SubResourceId(ushort value)
```

Границы Ctags · строки 28–31

```
30 Записывает в Value значение value
```

<a id="sym-13345"></a>

## GenerateNewId

Source/Programs/Shared/EpicGames.Horde/Jobs/SubResourceId.cs, строка 37 · method

```
GenerateNewId()
```

AST · строки 37–40

```
39 Возвращает new SubResourceId((ushort)Stopwatch.GetTimestamp())
```

<a id="sym-13346"></a>

## Next

Source/Programs/Shared/EpicGames.Horde/Jobs/SubResourceId.cs, строка 46 · method

```
Next()
```

AST · строки 46–50

```
49 Возвращает new SubResourceId((ushort)((int)Value + 771))
```

<a id="sym-13347"></a>

## Parse

Source/Programs/Shared/EpicGames.Horde/Jobs/SubResourceId.cs, строка 57 · method

```
Parse(string text)
```

AST · строки 57–60

```
59 Возвращает new SubResourceId(UInt16.Parse(text, NumberStyles.HexNumber, CultureInfo.InvariantCulture))
```

<a id="sym-13348"></a>

## TryParse

Source/Programs/Shared/EpicGames.Horde/Jobs/SubResourceId.cs, строка 68 · method

```
TryParse(string text, out SubResourceId subResourceId)
```

AST · строки 68–81

```
70 Объявляет — ushort result;
71 Если UInt16.TryParse(text, NumberStyles.HexNumber, CultureInfo.InvariantCulture, out result)
73   Записывает в subResourceId значение new SubResourceId(result)
74   Возвращает true
77 Иначе
78   Записывает в subResourceId значение default
79   Возвращает false
```

<a id="sym-13349"></a>

## ToString

Source/Programs/Shared/EpicGames.Horde/Jobs/SubResourceId.cs, строка 87 · method

```
ToString()
```

AST · строки 87–90

```
89 Возвращает Value.ToString("x4", CultureInfo.InvariantCulture)
```

<a id="sym-13350"></a>

## Equals

Source/Programs/Shared/EpicGames.Horde/Jobs/SubResourceId.cs, строка 99 · method

```
Equals(SubResourceId other)
```

AST · строки 99–102

```
101 Возвращает Value == other.Value
```

<a id="sym-13351"></a>

## GetHashCode

Source/Programs/Shared/EpicGames.Horde/Jobs/SubResourceId.cs, строка 105 · method

```
GetHashCode()
```

AST · строки 105–108

```
107 Возвращает (int)Value
```

<a id="sym-13352"></a>

## operator ==

Source/Programs/Shared/EpicGames.Horde/Jobs/SubResourceId.cs, строка 116 · method

```
operator ==(SubResourceId left, SubResourceId right)
```

Границы Ctags · строки 116–119

```
118 Возвращает left.Value == right.Value
```

<a id="sym-13353"></a>

## operator !=

Source/Programs/Shared/EpicGames.Horde/Jobs/SubResourceId.cs, строка 127 · method

```
operator !=(SubResourceId left, SubResourceId right)
```

Границы Ctags · строки 127–130

```
129 Возвращает left.Value != right.Value
```

<a id="sym-13354"></a>

## ToSubResourceId

Source/Programs/Shared/EpicGames.Horde/Jobs/SubResourceId.cs, строка 143 · method

```
ToSubResourceId(this string text)
```

AST · строки 143–146

```
145 Возвращает new SubResourceId(UInt16.Parse(text, NumberStyles.HexNumber, CultureInfo.InvariantCulture))
```

<a id="sym-13355"></a>

## ToSubResourceId

Source/Programs/Shared/EpicGames.Horde/Jobs/SubResourceIdConverter.cs, строка 21 · method

```
ToSubResourceId(T value)
```

Явное объявление · строки 21–21

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-13356"></a>

## FromSubResourceId

Source/Programs/Shared/EpicGames.Horde/Jobs/SubResourceIdConverter.cs, строка 26 · method

```
FromSubResourceId(SubResourceId id)
```

Явное объявление · строки 26–26

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-13357"></a>

## Read

Source/Programs/Shared/EpicGames.Horde/Jobs/SubResourceIdConverter.cs, строка 99 · method

```
Read(ref Utf8JsonReader reader, Type typeToConvert, JsonSerializerOptions options)
```

AST · строки 99–99

```
99 Результат выражения — _converter.FromSubResourceId(SubResourceId.Parse(reader.GetString() ?? String.Empty))
```

<a id="sym-13358"></a>

## Write

Source/Programs/Shared/EpicGames.Horde/Jobs/SubResourceIdConverter.cs, строка 102 · method

```
Write(Utf8JsonWriter writer, TValue value, JsonSerializerOptions options)
```

AST · строки 102–102

```
102 Результат выражения — writer.WriteStringValue(_converter.ToSubResourceId(value).ToString())
```

<a id="sym-13359"></a>

## CreateConverter

Source/Programs/Shared/EpicGames.Horde/Jobs/SubResourceIdConverter.cs, строка 114 · method

```
CreateConverter(Type type, JsonSerializerOptions options)
```

AST · строки 114–122

```
116 Объявляет — SubResourceIdConverterAttribute? attribute = type.GetCustomAttribute<SubResourceIdConverterAttribute>();
117 Если attribute == null
119   Возвращает null
121 Возвращает (JsonConverter?)Activator.CreateInstance(typeof(SubResourceIdJsonConverter<,>).MakeGenericType(type, attribute.ConverterType))
```

<a id="sym-13360"></a>

## GetArguments

Source/Programs/Shared/EpicGames.Horde/Jobs/Templates/ITemplate.cs, строка 90 · method

```
GetArguments(IReadOnlyDictionary<ParameterId, string> parameters, bool scheduledBuild, List<string> arguments)
```

Комментарий исходника

```
<summary>
Gets the arguments for a job given a set of parameters
</summary>
<param name="parameters">Map of parameter id to value</param>
<param name="scheduledBuild">Whether this is a scheduled build</param>
<param name="arguments">Receives command line arguments for the job</param>
```

<a id="sym-13361"></a>

## GetDefaultParameters

Source/Programs/Shared/EpicGames.Horde/Jobs/Templates/ITemplate.cs, строка 97 · method

```
GetDefaultParameters(Dictionary<ParameterId, string> parameters, bool scheduledBuild)
```

Комментарий исходника

```
<summary>
Gets the default arguments for this parameter and its children
</summary>
<param name="parameters">List of default parameters</param>
<param name="scheduledBuild">Whether the arguments are being queried for a scheduled build</param>
```

<a id="sym-13362"></a>

## GetArgumentsForParameters

Source/Programs/Shared/EpicGames.Horde/Jobs/Templates/ITemplate.cs, строка 308 · method

```
GetArgumentsForParameters(this ITemplate template, IReadOnlyDictionary<ParameterId, string> parameters, List<string> arguments)
```

AST · строки 308–316

```
310 Вызывает arguments.AddRange(template.Arguments)
312 Перебор — foreach (ITemplateParameter parameter in template.Parameters)
314   Вызывает parameter.GetArguments(parameters, false, arguments)
```

<a id="sym-13363"></a>

## GetDefaultParameters

Source/Programs/Shared/EpicGames.Horde/Jobs/Templates/ITemplate.cs, строка 322 · method

```
GetDefaultParameters(this ITemplate template, Dictionary<ParameterId, string> parameters, bool scheduledBuild)
```

AST · строки 322–328

```
324 Перебор — foreach (ITemplateParameter parameter in template.Parameters)
326   Вызывает parameter.GetDefaultParameters(parameters, scheduledBuild)
```

<a id="sym-13364"></a>

## GetAsync

Source/Programs/Shared/EpicGames.Horde/Jobs/Templates/ITemplateCollection.cs, строка 18 · method

```
GetAsync(ContentHash templateId)
```

Комментарий исходника

```
<summary>
Gets a template by ID
</summary>
<param name="templateId">Unique id of the template</param>
<returns>The template document</returns>
```

<a id="sym-13365"></a>

## ParameterId

Source/Programs/Shared/EpicGames.Horde/Jobs/Templates/ParameterId.cs, строка 13 · method

```
ParameterId(StringId Id)
```

AST · строки 13–28

```
18 Инициализирует — : this(new StringId(id))
19 Пустое тело функции.
```

<a id="sym-13366"></a>

## TemplateId

Source/Programs/Shared/EpicGames.Horde/Jobs/Templates/TemplateId.cs, строка 18 · method

```
TemplateId(StringId Id)
```

AST · строки 18–32

```
23 Инициализирует — : this(new StringId(id))
24 Пустое тело функции.
```

<a id="sym-13367"></a>

## GetTemplateResponseBase

Source/Programs/Shared/EpicGames.Horde/Jobs/Templates/TemplateMessages.cs, строка 65 · method

```
GetTemplateResponseBase()
```

Границы Ctags · строки 65–71

```
67 Записывает в Name значение null!
68 Записывает в AllowPreflights значение true
69 Записывает в Arguments значение []
70 Записывает в Parameters значение []
```

<a id="sym-13368"></a>

## GetTemplateResponseBase

Source/Programs/Shared/EpicGames.Horde/Jobs/Templates/TemplateMessages.cs, строка 77 · method

```
GetTemplateResponseBase(ITemplate template)
```

Границы Ctags · строки 77–88

```
79 Записывает в Name значение template.Name
80 Записывает в Description значение template.Description
81 Записывает в Priority значение template.Priority
82 Записывает в AllowPreflights значение template.AllowPreflights
83 Записывает в UpdateIssues значение template.UpdateIssues
84 Записывает в InitialAgentType значение template.InitialAgentType
85 Записывает в SubmitNewChange значение template.SubmitNewChange
86 Записывает в Arguments значение [.. template.Arguments]
87 Записывает в Parameters значение template.Parameters.ConvertAll(x => CreateParameterResponse(x))
```

<a id="sym-13369"></a>

## CreateParameterResponse

Source/Programs/Shared/EpicGames.Horde/Jobs/Templates/TemplateMessages.cs, строка 90 · method

```
CreateParameterResponse(ITemplateParameter parameter)
```

AST · строки 90–105

```
92 Возвращает parameter switch { ITemplateBoolParameter boolParameter => new GetTemplateBoolParameterResponse(boolParameter), ITemplateTextParameter textParameter => new GetTemplateTextParameterResponse(textParameter), ITemplateListParameter listParameter => new GetTemplateListParameterResponse(listParameter), _ => throw new NotImplementedException() }
```

<a id="sym-13370"></a>

## GetTemplateResponse

Source/Programs/Shared/EpicGames.Horde/Jobs/Templates/TemplateMessages.cs, строка 121 · method

```
GetTemplateResponse()
```

Границы Ctags · строки 121–125

```
124 Записывает в Id значение null!
```

<a id="sym-13371"></a>

## GetTemplateResponse

Source/Programs/Shared/EpicGames.Horde/Jobs/Templates/TemplateMessages.cs, строка 131 · method

```
GetTemplateResponse(ITemplate template)
```

Границы Ctags · строки 131–135

```
134 Записывает в Id значение template.Hash.ToString()
```

<a id="sym-13372"></a>

## ITemplateParameter.GetArguments

Source/Programs/Shared/EpicGames.Horde/Jobs/Templates/TemplateMessages.cs, строка 144 · method

```
ITemplateParameter.GetArguments(IReadOnlyDictionary<ParameterId, string> parameters, bool scheduledBuild, List<string> arguments)
```

AST C# · строки 144–145

```
145 Результат выражения — throw new NotSupportedException()
```

<a id="sym-13373"></a>

## ITemplateParameter.GetDefaultParameters

Source/Programs/Shared/EpicGames.Horde/Jobs/Templates/TemplateMessages.cs, строка 147 · method

```
ITemplateParameter.GetDefaultParameters(Dictionary<ParameterId, string> parameters, bool scheduledBuild)
```

AST C# · строки 147–148

```
148 Результат выражения — throw new NotSupportedException()
```

<a id="sym-13374"></a>

## GetTemplateBoolParameterResponse

Source/Programs/Shared/EpicGames.Horde/Jobs/Templates/TemplateMessages.cs, строка 190 · method

```
GetTemplateBoolParameterResponse()
```

Границы Ctags · строки 190–193

```
192 Записывает в Label значение String.Empty
```

<a id="sym-13375"></a>

## GetTemplateBoolParameterResponse

Source/Programs/Shared/EpicGames.Horde/Jobs/Templates/TemplateMessages.cs, строка 198 · method

```
GetTemplateBoolParameterResponse(ITemplateBoolParameter parameter)
```

Границы Ctags · строки 198–209

```
200 Записывает в Id значение parameter.Id
201 Записывает в Label значение parameter.Label
202 Записывает в ArgumentIfEnabled значение parameter.ArgumentIfEnabled
203 Записывает в ArgumentsIfEnabled значение parameter.ArgumentsIfEnabled?.ToList()
204 Записывает в ArgumentIfDisabled значение parameter.ArgumentIfDisabled
205 Записывает в ArgumentsIfDisabled значение parameter.ArgumentsIfDisabled?.ToList()
206 Записывает в Default значение parameter.Default
207 Записывает в ScheduleOverride значение parameter.ScheduleOverride
208 Записывает в ToolTip значение parameter.ToolTip
```

<a id="sym-13376"></a>

## GetTemplateTextParameterResponse

Source/Programs/Shared/EpicGames.Horde/Jobs/Templates/TemplateMessages.cs, строка 248 · method

```
GetTemplateTextParameterResponse()
```

Границы Ctags · строки 248–253

```
250 Записывает в Label значение String.Empty
251 Записывает в Argument значение String.Empty
252 Записывает в Default значение String.Empty
```

<a id="sym-13377"></a>

## GetTemplateTextParameterResponse

Source/Programs/Shared/EpicGames.Horde/Jobs/Templates/TemplateMessages.cs, строка 258 · method

```
GetTemplateTextParameterResponse(ITemplateTextParameter parameter)
```

Границы Ctags · строки 258–269

```
260 Записывает в Id значение parameter.Id
261 Записывает в Label значение parameter.Label
262 Записывает в Argument значение parameter.Argument
263 Записывает в Default значение parameter.Default
264 Записывает в ScheduleOverride значение parameter.ScheduleOverride
265 Записывает в Hint значение parameter.Hint
266 Записывает в Validation значение parameter.Validation
267 Записывает в ValidationError значение parameter.ValidationError
268 Записывает в ToolTip значение parameter.ToolTip
```

<a id="sym-13378"></a>

## GetTemplateListParameterResponse

Source/Programs/Shared/EpicGames.Horde/Jobs/Templates/TemplateMessages.cs, строка 295 · method

```
GetTemplateListParameterResponse()
```

Границы Ctags · строки 295–299

```
297 Записывает в Label значение String.Empty
298 Записывает в Items значение []
```

<a id="sym-13379"></a>

## GetTemplateListParameterResponse

Source/Programs/Shared/EpicGames.Horde/Jobs/Templates/TemplateMessages.cs, строка 304 · method

```
GetTemplateListParameterResponse(ITemplateListParameter parameter)
```

Границы Ctags · строки 304–310

```
306 Записывает в Label значение parameter.Label
307 Записывает в Style значение parameter.Style
308 Записывает в Items значение parameter.Items.ConvertAll(x => new GetTemplateListParameterItemResponse(x))
309 Записывает в ToolTip значение parameter.ToolTip
```

<a id="sym-13380"></a>

## GetTemplateListParameterItemResponse

Source/Programs/Shared/EpicGames.Horde/Jobs/Templates/TemplateMessages.cs, строка 351 · method

```
GetTemplateListParameterItemResponse()
```

Границы Ctags · строки 351–354

```
353 Записывает в Text значение String.Empty
```

<a id="sym-13381"></a>

## GetTemplateListParameterItemResponse

Source/Programs/Shared/EpicGames.Horde/Jobs/Templates/TemplateMessages.cs, строка 359 · method

```
GetTemplateListParameterItemResponse(ITemplateListParameterItem item)
```

Границы Ctags · строки 359–370

```
361 Записывает в Id значение item.Id
362 Записывает в Group значение item.Group
363 Записывает в Text значение item.Text
364 Записывает в ArgumentIfEnabled значение item.ArgumentIfEnabled
365 Записывает в ArgumentsIfEnabled значение item.ArgumentsIfEnabled?.ToList()
366 Записывает в ArgumentIfDisabled значение item.ArgumentIfDisabled
367 Записывает в ArgumentsIfDisabled значение item.ArgumentsIfDisabled?.ToList()
368 Записывает в Default значение item.Default
369 Записывает в ScheduleOverride значение item.ScheduleOverride
```

<a id="sym-13382"></a>

## CreateTestDataResponse

Source/Programs/Shared/EpicGames.Horde/Jobs/TestData/TestDataMessages.cs, строка 109 · method

```
CreateTestDataResponse(string id)
```

Границы Ctags · строки 109–112

```
111 Записывает в Id значение id
```

<a id="sym-13383"></a>

## TryGetStepTiming

Source/Programs/Shared/EpicGames.Horde/Jobs/Timing/IJobTiming.cs, строка 20 · method

```
TryGetStepTiming(string name, ILogger logger, [NotNullWhen(true)] out IJobStepTiming? timing)
```

Комментарий исходника

```
<summary>
Gets timing information for a particular step
</summary>
<param name="name">Name of the node being executed</param>
<param name="logger">Logger for diagnostic messages</param>
<param name="timing">Receives the timing information for the given step</param>
<returns>True if the timing was found</returns>
```

<a id="sym-13384"></a>

## StopAsync

Source/Programs/Shared/EpicGames.Horde/Logs/IServerLogger.cs, строка 17 · method

```
StopAsync()
```

Комментарий исходника

```
<summary>
Flushes the logger with the server and stops the background work
</summary>
```

<a id="sym-13385"></a>

## ServerLoggerWithLeaseLogger

Source/Programs/Shared/EpicGames.Horde/Logs/IServerLogger.cs, строка 30 · method

```
ServerLoggerWithLeaseLogger(IServerLogger serverLogger, ILogger localLogger)
```

Границы Ctags · строки 30–34

```
32 Записывает в _serverLogger значение serverLogger
33 Записывает в _localLogger значение localLogger
```

<a id="sym-13386"></a>

## DisposeAsync

Source/Programs/Shared/EpicGames.Horde/Logs/IServerLogger.cs, строка 41 · method

```
DisposeAsync()
```

AST · строки 41–42

```
42 Результат выражения — _serverLogger.DisposeAsync()
```

<a id="sym-13387"></a>

## Log

Source/Programs/Shared/EpicGames.Horde/Logs/IServerLogger.cs, строка 49 · method

```
Log(LogLevel logLevel, EventId eventId, TState state, Exception? exception, Func<TState, Exception?, string> formatter)
```

AST · строки 49–53

```
51 Вызывает _serverLogger.Log(logLevel, eventId, state, exception, formatter)
52 Вызывает _localLogger.Log(logLevel, eventId, state, exception, formatter)
```

<a id="sym-13388"></a>

## StopAsync

Source/Programs/Shared/EpicGames.Horde/Logs/IServerLogger.cs, строка 56 · method

```
StopAsync()
```

AST · строки 56–57

```
57 Результат выражения — _serverLogger.StopAsync()
```

<a id="sym-13389"></a>

## WithLocalLogger

Source/Programs/Shared/EpicGames.Horde/Logs/IServerLogger.cs, строка 66 · method

```
WithLocalLogger(this IServerLogger serverLogger, ILogger localLogger)
```

AST · строки 66–69

```
68 Возвращает new ServerLoggerWithLeaseLogger(serverLogger, localLogger)
```

<a id="sym-13390"></a>

## GetEnumerator

Source/Programs/Shared/EpicGames.Horde/Logs/LogChunkNode.cs, строка 41 · method

```
GetEnumerator()
```

AST · строки 41–47

```
43 Цикл — for (int idx = 0; idx < Count; idx++)
45   Передаёт управление итератору — yield return _owner.GetLine(idx);
```

<a id="sym-13391"></a>

## IEnumerable.GetEnumerator

Source/Programs/Shared/EpicGames.Horde/Logs/LogChunkNode.cs, строка 50 · method

```
IEnumerable.GetEnumerator()
```

Комментарий исходника

```
<inheritdoc/>
```

<a id="sym-13392"></a>

## LogChunkNode

Source/Programs/Shared/EpicGames.Horde/Logs/LogChunkNode.cs, строка 91 · method

```
LogChunkNode()
```

Границы Ctags · строки 91–94

```
93 Пустое тело функции.
```

<a id="sym-13393"></a>

## LogChunkNode

Source/Programs/Shared/EpicGames.Horde/Logs/LogChunkNode.cs, строка 100 · method

```
LogChunkNode(ReadOnlyMemory<byte> data)
```

Границы Ctags · строки 100–103

```
102 Пустое тело функции.
```

<a id="sym-13394"></a>

## LogChunkNode

Source/Programs/Shared/EpicGames.Horde/Logs/LogChunkNode.cs, строка 108 · method

```
LogChunkNode(ReadOnlyMemory<byte> data, IReadOnlyList<int> lineOffsets)
```

Границы Ctags · строки 108–113

```
110 Записывает в Data значение data
111 Записывает в Lines значение new LinesCollection(this)
112 Записывает в LineOffsets значение lineOffsets
```

<a id="sym-13395"></a>

## GetLine

Source/Programs/Shared/EpicGames.Horde/Logs/LogChunkNode.cs, строка 120 · method

```
GetLine(int idx)
```

AST · строки 120–120

```
120 Результат выражения — new(Data.Slice(LineOffsets[idx], LineOffsets[idx + 1] - LineOffsets[idx] - 1))
```

<a id="sym-13396"></a>

## GetLineWithNewline

Source/Programs/Shared/EpicGames.Horde/Logs/LogChunkNode.cs, строка 127 · method

```
GetLineWithNewline(int idx)
```

AST · строки 127–127

```
127 Результат выражения — new(Data.Slice(LineOffsets[idx], LineOffsets[idx + 1] - LineOffsets[idx]))
```

<a id="sym-13397"></a>

## GetLineIndexForOffset

Source/Programs/Shared/EpicGames.Horde/Logs/LogChunkNode.cs, строка 134 · method

```
GetLineIndexForOffset(int offset)
```

AST · строки 134–142

```
136 Объявляет — int lineIdx = LineOffsets.BinarySearch(offset);
137 Если lineIdx < 0
139   Записывает в lineIdx значение ~lineIdx - 1
141 Возвращает lineIdx
```

<a id="sym-13398"></a>

## FindLineOffsets

Source/Programs/Shared/EpicGames.Horde/Logs/LogChunkNode.cs, строка 149 · method

```
FindLineOffsets(ReadOnlySpan<byte> data)
```

AST · строки 149–154

```
151 Объявляет — List<int> lineOffsets = [0];
152 Вызывает UpdateLineOffsets(data, 0, lineOffsets)
153 Возвращает lineOffsets
```

<a id="sym-13399"></a>

## UpdateLineOffsets

Source/Programs/Shared/EpicGames.Horde/Logs/LogChunkNode.cs, строка 162 · method

```
UpdateLineOffsets(ReadOnlySpan<byte> data, int start, List<int> lineOffsets)
```

AST · строки 162–171

```
164 Цикл — for (int idx = start; idx < data.Length; idx++)
166   Если data[idx] == '\n'
168     Вызывает lineOffsets.Add(idx + 1)
```

<a id="sym-13400"></a>

## Read

Source/Programs/Shared/EpicGames.Horde/Logs/LogChunkNode.cs, строка 180 · method

```
Read(IBlobReader reader, BlobSerializerOptions options)
```

AST · строки 180–184

```
182 Объявляет — byte[] data = reader.ReadVariableLengthBytes().ToArray();
183 Возвращает new LogChunkNode(data)
```

<a id="sym-13401"></a>

## Write

Source/Programs/Shared/EpicGames.Horde/Logs/LogChunkNode.cs, строка 187 · method

```
Write(IBlobWriter writer, LogChunkNode value, BlobSerializerOptions options)
```

AST · строки 187–191

```
189 Вызывает writer.WriteVariableLengthBytes(value.Data.Span)
190 Возвращает LogChunkNode.BlobType
```

<a id="sym-13402"></a>

## LogChunkRef

Source/Programs/Shared/EpicGames.Horde/Logs/LogChunkNode.cs, строка 232 · method

```
LogChunkRef(int lineIndex, int lineCount, long offset, int length, IHashedBlobRef<LogChunkNode> target)
```

Границы Ctags · строки 232–239

```
234 Записывает в LineIndex значение lineIndex
235 Записывает в LineCount значение lineCount
236 Записывает в Offset значение offset
237 Записывает в Length значение length
238 Записывает в Target значение target
```

<a id="sym-13403"></a>

## LogChunkRef

Source/Programs/Shared/EpicGames.Horde/Logs/LogChunkNode.cs, строка 245 · method

```
LogChunkRef(IBlobReader reader)
```

Границы Ctags · строки 245–252

```
247 Записывает в Target значение reader.ReadBlobRef<LogChunkNode>()
248 Записывает в LineIndex значение (int)reader.ReadUnsignedVarInt()
249 Записывает в LineCount значение (int)reader.ReadUnsignedVarInt()
250 Записывает в Offset значение (long)reader.ReadUnsignedVarInt()
251 Записывает в Length значение (int)reader.ReadUnsignedVarInt()
```

<a id="sym-13404"></a>

## Serialize

Source/Programs/Shared/EpicGames.Horde/Logs/LogChunkNode.cs, строка 255 · method

```
Serialize(IBlobWriter writer)
```

AST · строки 255–262

```
257 Вызывает writer.WriteBlobRef(Target)
258 Вызывает writer.WriteUnsignedVarInt(LineIndex)
259 Вызывает writer.WriteUnsignedVarInt(LineCount)
260 Вызывает writer.WriteUnsignedVarInt((ulong)Offset)
261 Вызывает writer.WriteUnsignedVarInt(Length)
```

<a id="sym-13405"></a>

## LogChunkBuilder

Source/Programs/Shared/EpicGames.Horde/Logs/LogChunkNode.cs, строка 303 · method

```
LogChunkBuilder(int maxLength = 64 * 1024)
```

Границы Ctags · строки 303–306

```
305 Записывает в _data значение new byte[maxLength]
```

<a id="sym-13406"></a>

## LogChunkBuilder

Source/Programs/Shared/EpicGames.Horde/Logs/LogChunkNode.cs, строка 313 · method

```
LogChunkBuilder(byte[] data, int length)
```

Границы Ctags · строки 313–316

```
315 Пустое тело функции.
```

<a id="sym-13407"></a>

## LogChunkBuilder

Source/Programs/Shared/EpicGames.Horde/Logs/LogChunkNode.cs, строка 324 · method

```
LogChunkBuilder(byte[] data, int length, List<int> lineOffsets)
```

Границы Ctags · строки 324–329

```
326 Записывает в _data значение data
327 Записывает в _length значение length
328 Записывает в _lineOffsets значение lineOffsets
```

<a id="sym-13408"></a>

## Clear

Source/Programs/Shared/EpicGames.Horde/Logs/LogChunkNode.cs, строка 334 · method

```
Clear()
```

AST · строки 334–338

```
336 Записывает в _length значение 0
337 Вызывает _lineOffsets.RemoveRange(1, _lineOffsets.Count - 1)
```

<a id="sym-13409"></a>

## GetLine

Source/Programs/Shared/EpicGames.Horde/Logs/LogChunkNode.cs, строка 345 · method

```
GetLine(int index)
```

AST · строки 345–345

```
345 Результат выражения — new(_data.AsMemory(_lineOffsets[index], _lineOffsets[index + 1] - _lineOffsets[index]))
```

<a id="sym-13410"></a>

## Append

Source/Programs/Shared/EpicGames.Horde/Logs/LogChunkNode.cs, строка 353 · method

```
Append(ReadOnlySpan<byte> textData)
```

AST · строки 353–362

```
355 Вызывает CreateOutputSpace(textData.Length)
356 Вызывает textData.CopyTo(_data.AsSpan(_length, textData.Length))
358 Объявляет — int prevLength = _length;
359 Обновляет _length операцией += с textData.Length
361 Вызывает LogChunkNode.UpdateLineOffsets(_data.AsSpan(0, _length), prevLength, _lineOffsets)
```

<a id="sym-13411"></a>

## AppendJsonAsPlainText

Source/Programs/Shared/EpicGames.Horde/Logs/LogChunkNode.cs, строка 367 · method

```
AppendJsonAsPlainText(ReadOnlySpan<byte> inputLine, ILogger logger)
```

AST · строки 367–381

```
369 Вызывает CreateOutputSpace(inputLine.Length)
370 Защищённый блок — try
372   Записывает в _length значение ConvertToPlainText(inputLine, _data, _length)
374   Обработчик исключения — catch (Exception ex)
376     Вызывает inputLine.CopyTo(_data.AsSpan(_length))
377     Обновляет _length операцией += с inputLine.Length
378     Вызывает logger.LogWarning(ex, "Exception while attempting to parse log text as JSON. Line: \"{Line}\"", Encoding.UTF8.GetString(inputLine).Trim())
380 Вызывает _lineOffsets.Add(_length)
```

<a id="sym-13412"></a>

## AppendJsonAsPlainText

Source/Programs/Shared/EpicGames.Horde/Logs/LogChunkNode.cs, строка 386 · method

```
AppendJsonAsPlainText(LogChunkNode srcText, int srcLineIndex, int srcLineCount, ILogger logger)
```

AST · строки 386–395

```
388 Цикл — for (int idx = 0; idx < srcLineCount; idx++)
390   Объявляет — int lineOffset = srcText.LineOffsets[srcLineIndex + idx];
391   Объявляет — int nextLineOffset = srcText.LineOffsets[srcLineIndex + idx + 1];
392   Объявляет — ReadOnlySpan<byte> inputLine = srcText.Data.Slice(lineOffset, nextLineOffset - lineOffset).Span;
393   Вызывает AppendJsonAsPlainText(inputLine, logger)
```

<a id="sym-13413"></a>

## CreateOutputSpace

Source/Programs/Shared/EpicGames.Horde/Logs/LogChunkNode.cs, строка 401 · method

```
CreateOutputSpace(int appendLength)
```

AST · строки 401–408

```
403 Объявляет — int requiredLength = _length + appendLength;
404 Если _data.Length < requiredLength
406   Вызывает Array.Resize(ref _data, requiredLength)
```

<a id="sym-13414"></a>

## IsEmptyOrWhitespace

Source/Programs/Shared/EpicGames.Horde/Logs/LogChunkNode.cs, строка 415 · method

```
IsEmptyOrWhitespace(ReadOnlySpan<byte> input)
```

AST · строки 415–426

```
417 Цикл — for (int idx = 0; idx < input.Length; idx++)
419   Объявляет — byte v = input[idx];
420   Если v != (byte)'\n' && v != '\r' && v != ' '
422     Возвращает false
425 Возвращает true
```

<a id="sym-13415"></a>

## ConvertToPlainText

Source/Programs/Shared/EpicGames.Horde/Logs/LogChunkNode.cs, строка 435 · method

```
ConvertToPlainText(ReadOnlySpan<byte> input, byte[] output, int outputOffset)
```

AST · строки 435–469

```
437 Если IsEmptyOrWhitespace(input)
439   Записывает в output[outputOffset] значение (byte)'\n'
440   Возвращает outputOffset + 1
443 Объявляет — Utf8JsonReader reader = new(input);
444 Если reader.Read() && reader.TokenType == JsonTokenType.StartObject
446   Цикл с условием — while (reader.Read() && reader.TokenType == JsonTokenType.PropertyName)
448     Если !reader.ValueTextEquals("message")
450       Вызывает reader.Skip()
451       Переходит к следующей итерации — continue;
453     Если !reader.Read() || reader.TokenType != JsonTokenType.String
455       Вызывает reader.Skip()
456       Переходит к следующей итерации — continue;
459     Объявляет — int unescapedLength = UnescapeUtf8(reader.ValueSpan, output.AsSpan(outputOffset));
460     Обновляет outputOffset операцией += с unescapedLength
462     Записывает в output[outputOffset] значение (byte)'\n'
463     Операция — outputOffset++
465     Выходит из ближайшего цикла или switch — break;
468 Возвращает outputOffset
```

<a id="sym-13416"></a>

## UnescapeUtf8

Source/Programs/Shared/EpicGames.Horde/Logs/LogChunkNode.cs, строка 477 · method

```
UnescapeUtf8(ReadOnlySpan<byte> source, Span<byte> target)
```

AST · строки 477–526

```
479 Объявляет — int length = 0;
480 Цикл — for (; ; )
483   Объявляет — int backslash = source.IndexOf((byte)'\\');
484   Если backslash == -1
486     Вызывает source.CopyTo(target)
487     Обновляет length операцией += с source.Length
488     Выходит из ближайшего цикла или switch — break;
490   Иначе
490     Если backslash > 0
492       Вызывает source.Slice(0, backslash).CopyTo(target)
493       Записывает в source значение source.Slice(backslash)
494       Записывает в target значение target.Slice(backslash)
495       Обновляет length операцией += с backslash
499   Если source[1] == 'u'
501     Объявляет — char[] chars = [(char)((StringUtils.ParseHexByte(source, 2) << 8) | StringUtils.ParseHexByte(source, 4))];
502     Объявляет — int encodedLength = Encoding.UTF8.GetBytes(chars.AsSpan(), target);
503     Записывает в source значение source.Slice(6)
504     Записывает в target значение target.Slice(encodedLength)
505     Обновляет length операцией += с encodedLength
508   Иначе
509     Записывает в target[0] значение source[1] switch { (byte)'\"' => (byte)'\"', (byte)'\\' => (byte)'\\', (byte)'b' => (byte)'\b', (byte)'f' => (byte)'\f', (byte)'n' => (byte)'\n', (byte)'r' => (byte)'\r', (byte)'t' => (byte)'\t', _ => source[1] }
520     Записывает в source значение source.Slice(2)
521     Записывает в target значение target.Slice(1)
522     Операция — length++
525 Возвращает length
```

<a id="sym-13417"></a>

## Shrink

Source/Programs/Shared/EpicGames.Horde/Logs/LogChunkNode.cs, строка 531 · method

```
Shrink()
```

AST · строки 531–537

```
533 Если _data.Length > _length
535   Вызывает Array.Resize(ref _data, _length)
```

<a id="sym-13418"></a>

## ToArray

Source/Programs/Shared/EpicGames.Horde/Logs/LogChunkNode.cs, строка 543 · method

```
ToArray()
```

AST · строки 543–551

```
545 Объявляет — Utf8String[] lines = new Utf8String[LineCount];
546 Цикл — for (int idx = 0; idx < LineCount; idx++)
548   Записывает в lines[idx] значение new Utf8String(_data, _lineOffsets[idx], _lineOffsets[idx + 1] - 1).Clone()
550 Возвращает lines
```

<a id="sym-13419"></a>

## ToLogChunk

Source/Programs/Shared/EpicGames.Horde/Logs/LogChunkNode.cs, строка 557 · method

```
ToLogChunk()
```

AST · строки 557–557

```
557 Результат выражения — new(_data.AsMemory(0, _length).ToArray(), [.. _lineOffsets])
```

<a id="sym-13420"></a>

## LogChunkSequenceBuilder

Source/Programs/Shared/EpicGames.Horde/Logs/LogChunkNode.cs, строка 594 · method

```
LogChunkSequenceBuilder(int chunkSize)
```

Границы Ctags · строки 594–598

```
596 Записывает в ChunkSize значение chunkSize
597 Записывает в _nextChunkBuilder значение new LogChunkBuilder(chunkSize)
```

<a id="sym-13421"></a>

## Clear

Source/Programs/Shared/EpicGames.Horde/Logs/LogChunkNode.cs, строка 603 · method

```
Clear()
```

AST · строки 603–609

```
605 Вызывает _chunks.Clear()
606 Вызывает _nextChunkBuilder.Clear()
607 Записывает в _flushedLength значение 0
608 Записывает в _flushedLineCount значение 0
```

<a id="sym-13422"></a>

## Remove

Source/Programs/Shared/EpicGames.Horde/Logs/LogChunkNode.cs, строка 615 · method

```
Remove(int count)
```

AST · строки 615–624

```
617 Цикл — for (int idx = 0; idx < count; idx++)
619   Объявляет — LogChunkNode chunk = _chunks[idx];
620   Обновляет _flushedLength операцией -= с chunk.Length
621   Обновляет _flushedLineCount операцией -= с chunk.LineCount
623 Вызывает _chunks.RemoveRange(0, count)
```

<a id="sym-13423"></a>

## Append

Source/Programs/Shared/EpicGames.Horde/Logs/LogChunkNode.cs, строка 627 · method

```
Append(ReadOnlySpan<byte> textData)
```

AST · строки 627–647

```
629 Если textData.Length == 0
631   Завершает вызов без значения
633 Если textData[^1] != (byte)'\n'
635   Выбрасывает исключение — throw new ArgumentException("Text data to append must end with a newline", nameof(textData));
638 Цикл с условием — while (textData.Length > 0)
640   Объявляет — ReadOnlySpan<byte> lineData = textData.Slice(0, textData.IndexOf((byte)'\n') + 1);
642   Вызывает CreateOutputSpace(lineData.Length)
643   Вызывает _nextChunkBuilder.Append(lineData)
645   Записывает в textData значение textData.Slice((int)lineData.Length)
```

<a id="sym-13424"></a>

## AppendJsonAsPlainText

Source/Programs/Shared/EpicGames.Horde/Logs/LogChunkNode.cs, строка 650 · method

```
AppendJsonAsPlainText(ReadOnlySpan<byte> textData, ILogger logger)
```

AST · строки 650–670

```
652 Если textData.Length == 0
654   Завершает вызов без значения
656 Если textData[^1] != (byte)'\n'
658   Выбрасывает исключение — throw new ArgumentException("Text data to append must end with a newline", nameof(textData));
661 Цикл с условием — while (textData.Length > 0)
663   Объявляет — ReadOnlySpan<byte> lineData = textData.Slice(0, textData.IndexOf((byte)'\n') + 1);
665   Вызывает CreateOutputSpace(lineData.Length)
666   Вызывает _nextChunkBuilder.AppendJsonAsPlainText(lineData, logger)
668   Записывает в textData значение textData.Slice((int)lineData.Length)
```

<a id="sym-13425"></a>

## Flush

Source/Programs/Shared/EpicGames.Horde/Logs/LogChunkNode.cs, строка 675 · method

```
Flush()
```

AST · строки 675–685

```
677 Если _nextChunkBuilder.Length > 0
679   Объявляет — LogChunkNode nextChunk = _nextChunkBuilder.ToLogChunk();
680   Вызывает _chunks.Add(nextChunk)
681   Вызывает _nextChunkBuilder.Clear()
682   Обновляет _flushedLength операцией += с nextChunk.Length
683   Обновляет _flushedLineCount операцией += с nextChunk.LineCount
```

<a id="sym-13426"></a>

## EnumerateLines

Source/Programs/Shared/EpicGames.Horde/Logs/LogChunkNode.cs, строка 692 · method

```
EnumerateLines(int startIdx = 0)
```

AST · строки 692–707

```
694 Объявляет — int lineIdx = startIdx;
695 Перебор — foreach (LogChunkNode chunk in _chunks)
697   Цикл — for (; lineIdx < chunk.LineCount; lineIdx++)
699     Передаёт управление итератору — yield return chunk.GetLineWithNewline(lineIdx);
701   Обновляет lineIdx операцией -= с chunk.LineCount
703 Цикл — for (; lineIdx < _nextChunkBuilder.LineCount; lineIdx++)
705   Передаёт управление итератору — yield return _nextChunkBuilder.GetLine(lineIdx);
```

<a id="sym-13427"></a>

## CreateOutputSpace

Source/Programs/Shared/EpicGames.Horde/Logs/LogChunkNode.cs, строка 713 · method

```
CreateOutputSpace(int requiredSpace)
```

AST · строки 713–719

```
715 Если _nextChunkBuilder.Length + requiredSpace > ChunkSize
717   Вызывает Flush()
```

<a id="sym-13428"></a>

## GetChunkForOffset

Source/Programs/Shared/EpicGames.Horde/Logs/LogChunkNode.cs, строка 733 · method

```
GetChunkForOffset(this IReadOnlyList<LogChunkRef> chunks, long offset)
```

AST · строки 733–741

```
735 Объявляет — int chunkIndex = chunks.BinarySearch(x => x.Offset, offset);
736 Если chunkIndex < 0
738   Записывает в chunkIndex значение ~chunkIndex - 1
740 Возвращает chunkIndex
```

<a id="sym-13429"></a>

## GetChunkForLine

Source/Programs/Shared/EpicGames.Horde/Logs/LogChunkNode.cs, строка 749 · method

```
GetChunkForLine(this IReadOnlyList<LogChunkRef> chunks, int lineIndex)
```

AST · строки 749–757

```
751 Объявляет — int chunkIndex = chunks.BinarySearch(x => x.LineIndex, lineIndex);
752 Если chunkIndex < 0
754   Записывает в chunkIndex значение ~chunkIndex - 1
756 Возвращает chunkIndex
```

<a id="sym-13430"></a>

## ConvertJsonToPlainText

Source/Programs/Shared/EpicGames.Horde/Logs/LogChunkNode.cs, строка 765 · method

```
ConvertJsonToPlainText(this LogChunkNode logText, ILogger logger)
```

AST · строки 765–770

```
767 Объявляет — LogChunkBuilder other = new();
768 Вызывает other.AppendJsonAsPlainText(logText, 0, logText.LineCount, logger)
769 Возвращает other.ToLogChunk()
```

<a id="sym-13431"></a>

## LogId

Source/Programs/Shared/EpicGames.Horde/Logs/LogId.cs, строка 16 · method

```
LogId(BinaryId Id)
```

Границы Ctags с фрагментами · строки 16–43

```
21 Объявляет — public static LogId Empty
21 Фрагмент с неоднозначным синтаксисом — { get; } =
21 Операция — new LogId(default)
24 Вложенное определение — public static LogId Parse(string text) => new(BinaryId.Parse(text));
27 Вложенное определение — public static bool TryParse(string text, out LogId id)
42 Вложенное определение — public override string ToString() => Id.ToString();
```

<a id="sym-13432"></a>

## LogIndexNode

Source/Programs/Shared/EpicGames.Horde/Logs/LogIndexNode.cs, строка 75 · method

```
LogIndexNode(NgramSet ngramSet, int numChunkBits, LogChunkRef[] plainTextChunkRefs)
```

Границы Ctags · строки 75–80

```
77 Записывает в NgramSet значение ngramSet
78 Записывает в NumChunkBits значение numChunkBits
79 Записывает в _plainTextChunkRefs значение plainTextChunkRefs
```

<a id="sym-13433"></a>

## AppendAsync

Source/Programs/Shared/EpicGames.Horde/Logs/LogIndexNode.cs, строка 89 · method

```
AppendAsync(IBlobWriter writer, IReadOnlyList<LogChunkNode> appendPlainTextChunks, CancellationToken cancellationToken)
```

AST · строки 89–142

```
91 Объявляет — using IScope scope = GlobalTracer.Instance.BuildSpan("LogIndex.Append").StartActive();
94 Объявляет — LogChunkRef[] newChunks = new LogChunkRef[_plainTextChunkRefs.Length + appendPlainTextChunks.Count];
95 Цикл — for (int idx = 0; idx < _plainTextChunkRefs.Length; idx++)
97   Записывает в newChunks[idx] значение _plainTextChunkRefs[idx]
100 Объявляет — int lineIndex = LineCount;
101 Объявляет — long offset = Length;
102 Цикл — for (int idx = 0; idx < appendPlainTextChunks.Count; idx++)
104   Объявляет — LogChunkNode newChunk = appendPlainTextChunks[idx];
105   Объявляет — IHashedBlobRef<LogChunkNode> newChunkRef = await writer.WriteBlobAsync(newChunk, cancellationToken);
106   Записывает в newChunks[_plainTextChunkRefs.Length + idx] значение new LogChunkRef(lineIndex, newChunk.LineCount, offset, newChunk.Length, newChunkRef)
107   Обновляет lineIndex операцией += с newChunk.LineCount
108   Обновляет offset операцией += с newChunk.Length
112 Объявляет — int newNumBlockBits = 0;
113 Цикл с условием — while (newChunks.Length > (1 << newNumBlockBits))
115   Обновляет newNumBlockBits операцией += с 4
119 Объявляет — NgramSetBuilder newNgramSetBuilder = new();
121 Объявляет — ulong blockMask = ((1UL << NumChunkBits) - 1);
122 Перебор — foreach (ulong value in NgramSet)
124   Объявляет — ulong token = value >> NumChunkBits;
125   Объявляет — ulong blockIdx = value & blockMask;
127   Объявляет — ulong newToken = (token << newNumBlockBits) | (blockIdx);
128   Вызывает newNgramSetBuilder.Add(newToken)
132 Цикл — for (int idx = 0; idx < appendPlainTextChunks.Count; idx++)
134   Объявляет — LogChunkNode appendTextBlock = appendPlainTextChunks[idx];
135   Объявляет — int blockIdx = _plainTextChunkRefs.Length + idx;
136   Вызывает Ngram.Decompose(appendTextBlock.Span, token => newNgramSetBuilder.Add((token << newNumBlockBits) | (uint)blockIdx))
140 Объявляет — NgramSet newNgramSet = newNgramSetBuilder.ToNgramSet();
141 Возвращает new LogIndexNode(newNgramSet, newNumBlockBits, newChunks)
```

<a id="sym-13434"></a>

## SearchAsync

Source/Programs/Shared/EpicGames.Horde/Logs/LogIndexNode.cs, строка 152 · method

```
SearchAsync(int firstLineIndex, SearchTerm text, SearchStats stats, [EnumeratorCancellation] CancellationToken cancellationToken = default)
```

AST · строки 152–206

```
154 Объявляет — int lastBlockCount = 0;
155 Перебор — foreach (int blockIdx in EnumeratePossibleChunks(text.Bytes, firstLineIndex))
157   Объявляет — LogChunkRef indexChunk = _plainTextChunkRefs[blockIdx];
159   Операция — stats.NumScannedBlocks++
162   Обновляет stats.NumSkippedBlocks операцией += с blockIdx - lastBlockCount
163   Записывает в lastBlockCount значение blockIdx + 1
166   Объявляет — LogChunkNode chunk = await indexChunk.Target.ReadBlobAsync(cancellationToken);
169   Объявляет — int offset = 0;
170   Если firstLineIndex > indexChunk.LineIndex
172     Объявляет — int lineIndexWithinBlock = firstLineIndex - indexChunk.LineIndex;
173     Записывает в offset значение chunk.LineOffsets[lineIndexWithinBlock]
177   Цикл — for (; ; )
180     Объявляет — int nextOffset = chunk.Data.Span.FindNextOcurrence(offset, text);
181     Если nextOffset == -1
183       Обновляет stats.NumScannedBytes операцией += с chunk.Data.Length - offset
184       Выходит из ближайшего цикла или switch — break;
188     Обновляет stats.NumScannedBytes операцией += с nextOffset - offset
189     Записывает в offset значение nextOffset
192     Объявляет — int lineIndexWithinBlock = chunk.GetLineIndexForOffset(offset);
193     Передаёт управление итератору — yield return indexChunk.LineIndex + lineIndexWithinBlock;
196     Записывает в offset значение chunk.LineOffsets[lineIndexWithinBlock + 1]
200   Если offset == 0 && NgramSet != null
202     Операция — stats.NumFalsePositiveBlocks++
205 Обновляет stats.NumSkippedBlocks операцией += с _plainTextChunkRefs.Length - lastBlockCount
```

<a id="sym-13435"></a>

## EnumeratePossibleChunks

Source/Programs/Shared/EpicGames.Horde/Logs/LogIndexNode.cs, строка 214 · method

```
EnumeratePossibleChunks(ReadOnlyMemory<byte> text, int lineIndex)
```

AST · строки 214–304

```
217 Объявляет — int chunkIdx = _plainTextChunkRefs.BinarySearch(x => x.LineIndex, lineIndex);
218 Если chunkIdx < 0
220   Записывает в chunkIdx значение Math.Max(~chunkIdx - 1, 0)
224 Если chunkIdx < _plainTextChunkRefs.Length
230   Объявляет — List<IEnumerator<int>> enumerators = [Enumerable.Range(chunkIdx, _plainTextChunkRefs.Length - chunkIdx).GetEnumerator()];
234   Объявляет — List<Predicate<int>> predicates = [];
237   Если NgramSet != null
240     Объявляет — HashSet<ulong> tokens = [];
241     Цикл — for (int tokenPos = 0; tokenPos < text.Length;)
243       Объявляет — ReadOnlySpan<byte> token = Ngram.GetText(text.Span, tokenPos);
244       Если tokenPos == 0
246         Вызывает GetUnalignedTokenPredicate(token, token.Length == text.Length, predicates)
249       Иначе
250         Вызывает GetAlignedTokenPredicate(token, tokenPos + token.Length == text.Length, tokens, predicates)
252       Обновляет tokenPos операцией += с token.Length
256     Перебор — foreach (ulong token in tokens)
258       Объявляет — ulong minValue = (token << NumChunkBits) | (ulong)(long)chunkIdx;
259       Объявляет — ulong maxValue = minValue + (1UL << NumChunkBits) - 1;
261       Объявляет — IEnumerator<int> enumerator = NgramSet.EnumerateRange(minValue, maxValue).Select(x => (int)(x - minValue)).GetEnumerator();
262       Если !enumerator.MoveNext()
264         Передаёт управление итератору — yield break;
267       Вызывает enumerators.Add(enumerator)
272   Цикл — for (; ; )
275     Объявляет — bool match = true;
276     Перебор — foreach (IEnumerator<int> enumerator in enumerators)
278       Цикл с условием — while (enumerator.Current < chunkIdx)
280         Если !enumerator.MoveNext()
282           Передаёт управление итератору — yield break;
286       Если enumerator.Current > chunkIdx
288         Записывает в chunkIdx значение enumerator.Current
289         Записывает в match значение false
294     Если match
296       Если predicates.All(predicate => predicate(chunkIdx))
298         Передаёт управление итератору — yield return chunkIdx;
300       Операция — chunkIdx++
```

<a id="sym-13436"></a>

## GetAlignedTokenPredicate

Source/Programs/Shared/EpicGames.Horde/Logs/LogIndexNode.cs, строка 313 · method

```
GetAlignedTokenPredicate(ReadOnlySpan<byte> text, bool allowPartialMatch, HashSet<ulong> tokens, List<Predicate<int>> predicates)
```

AST · строки 313–326

```
315 Цикл — for (int offset = 0; offset < text.Length; offset += Ngram.MaxBytes)
317   Объявляет — ulong token = Ngram.GetWindowedValue(text, offset);
318   Если offset + Ngram.MaxBytes > text.Length && allowPartialMatch
320     Объявляет — ulong tokenMask = Ngram.GetWindowedMask(text, offset, true);
321     Вызывает predicates.Add(chunkIdx => ChunkContainsToken(chunkIdx, token, tokenMask))
322     Выходит из ближайшего цикла или switch — break;
324   Вызывает tokens.Add(token)
```

<a id="sym-13437"></a>

## GetUnalignedTokenPredicate

Source/Programs/Shared/EpicGames.Horde/Logs/LogIndexNode.cs, строка 334 · method

```
GetUnalignedTokenPredicate(ReadOnlySpan<byte> text, bool allowPartialMatch, List<Predicate<int>> predicates)
```

AST · строки 334–357

```
336 Объявляет — byte[] textCopy = text.ToArray();
338 Объявляет — Lazy<HashSet<int>> lazyChunks = new(() => { HashSet<int> union = []; for (int shift = 0; shift < Ngram.MaxBytes; shift++) { HashSet<int> chunks = [.. ChunksContainingNgram(textCopy.AsSpan(), -shift, allowPartialMatch)]; for (int offset = -shift + Ngram.MaxBytes; offset < textCopy.Length && chunks.Count > 0; offset += Ngram.MaxBytes) { chunks.IntersectWith(ChunksContainingNgram(textCopy.AsSpan(), offset, allowPartialMatch)); } if (chunks.Count > 0) { union.UnionWith(chunks); } } return union; });
356 Вызывает predicates.Add(chunkIdx => lazyChunks.Value.Contains(chunkIdx))
```

<a id="sym-13438"></a>

## ChunkContainsToken

Source/Programs/Shared/EpicGames.Horde/Logs/LogIndexNode.cs, строка 366 · method

```
ChunkContainsToken(int chunkIdx, ulong token, ulong tokenMask)
```

AST · строки 366–371

```
368 Записывает в token значение (token << NumChunkBits) | (uint)chunkIdx
369 Записывает в tokenMask значение (tokenMask << NumChunkBits) | ((1UL << NumChunkBits) - 1)
370 Возвращает NgramSet!.EnumerateValues((value, valueMask) => (value & tokenMask) == (token & valueMask)).Any()
```

<a id="sym-13439"></a>

## ChunksContainingNgram

Source/Programs/Shared/EpicGames.Horde/Logs/LogIndexNode.cs, строка 380 · method

```
ChunksContainingNgram(ReadOnlySpan<byte> text, int offset, bool allowPartialMatch)
```

AST · строки 380–386

```
382 Объявляет — ulong token = Ngram.GetWindowedValue(text, offset) << NumChunkBits;
383 Объявляет — ulong tokenMask = Ngram.GetWindowedMask(text, offset, allowPartialMatch) << NumChunkBits;
384 Объявляет — ulong blockMask = (1UL << NumChunkBits) - 1;
385 Возвращает NgramSet!.EnumerateValues((value, valueMask) => (value & tokenMask) == (token & valueMask)).Select(x => (int)(x & blockMask)).Distinct()
```

<a id="sym-13440"></a>

## Read

Source/Programs/Shared/EpicGames.Horde/Logs/LogIndexNode.cs, строка 402 · method

```
Read(IBlobReader reader, BlobSerializerOptions options)
```

AST · строки 402–415

```
404 Объявляет — int version = (int)reader.ReadUnsignedVarInt();
405 Если version != CurrentVersion
407   Выбрасывает исключение — throw new InvalidDataException("Incorrect version number for log data");
410 Объявляет — NgramSet ngramSet = reader.ReadNgramSet();
411 Объявляет — int numChunkBits = (int)reader.ReadUnsignedVarInt();
412 Объявляет — LogChunkRef[] plainTextChunkRefs = reader.ReadVariableLengthArray(() => new LogChunkRef(reader));
414 Возвращает new LogIndexNode(ngramSet, numChunkBits, plainTextChunkRefs)
```

<a id="sym-13441"></a>

## Write

Source/Programs/Shared/EpicGames.Horde/Logs/LogIndexNode.cs, строка 418 · method

```
Write(IBlobWriter writer, LogIndexNode value, BlobSerializerOptions options)
```

AST · строки 418–426

```
420 Вызывает writer.WriteUnsignedVarInt(CurrentVersion)
421 Вызывает writer.WriteNgramSet(value.NgramSet)
422 Вызывает writer.WriteUnsignedVarInt(value.NumChunkBits)
423 Вызывает writer.WriteVariableLengthArray(value.PlainTextChunkRefs, x => x.Serialize(writer))
425 Возвращает BlobType
```

<a id="sym-13442"></a>

## LogNode

Source/Programs/Shared/EpicGames.Horde/Logs/LogNode.cs, строка 71 · method

```
LogNode(LogFormat format, int lineCount, long length, IReadOnlyList<LogChunkRef> textChunkRefs, IHashedBlobRef<LogIndexNode> indexRef, bool complete)
```

Границы Ctags · строки 71–79

```
73 Записывает в Format значение format
74 Записывает в LineCount значение lineCount
75 Записывает в Length значение length
76 Записывает в TextChunkRefs значение [.. textChunkRefs]
77 Записывает в IndexRef значение indexRef
78 Записывает в Complete значение complete
```

<a id="sym-13443"></a>

## Read

Source/Programs/Shared/EpicGames.Horde/Logs/LogNode.cs, строка 93 · method

```
Read(IBlobReader reader, BlobSerializerOptions options)
```

AST · строки 93–103

```
95 Объявляет — LogFormat format = (LogFormat)reader.ReadUInt8();
96 Объявляет — int lineCount = (int)reader.ReadUnsignedVarInt();
97 Объявляет — long length = (long)reader.ReadUnsignedVarInt();
98 Объявляет — IHashedBlobRef<LogIndexNode> indexRef = reader.ReadBlobRef<LogIndexNode>();
99 Объявляет — List<LogChunkRef> textChunkRefs = reader.ReadList(() => new LogChunkRef(reader));
100 Объявляет — bool complete = reader.ReadBoolean();
102 Возвращает new LogNode(format, lineCount, length, textChunkRefs, indexRef, complete)
```

<a id="sym-13444"></a>

## Write

Source/Programs/Shared/EpicGames.Horde/Logs/LogNode.cs, строка 106 · method

```
Write(IBlobWriter writer, LogNode value, BlobSerializerOptions options)
```

AST · строки 106–116

```
108 Вызывает writer.WriteUInt8((byte)value.Format)
109 Вызывает writer.WriteUnsignedVarInt(value.LineCount)
110 Вызывает writer.WriteUnsignedVarInt((ulong)value.Length)
111 Вызывает writer.WriteBlobRef(value.IndexRef)
112 Вызывает writer.WriteList(value.TextChunkRefs, x => x.Serialize(writer))
113 Вызывает writer.WriteBoolean(value.Complete)
115 Возвращает BlobType
```

<a id="sym-13445"></a>

## LogBuilder

Source/Programs/Shared/EpicGames.Horde/Logs/LogNode.cs, строка 162 · method

```
LogBuilder(LogFormat format, ILogger logger)
```

Границы Ctags · строки 162–165

```
164 Пустое тело функции.
```

<a id="sym-13446"></a>

## LogBuilder

Source/Programs/Shared/EpicGames.Horde/Logs/LogNode.cs, строка 174 · method

```
LogBuilder(LogFormat format, int maxTextBlockLength, int maxIndexBlockLength, ILogger logger)
```

Границы Ctags · строки 174–180

```
176 Записывает в _format значение format
177 Записывает в _textBuilder значение new LogChunkSequenceBuilder(maxTextBlockLength)
178 Записывает в _indexTextBuilder значение new LogChunkSequenceBuilder(maxIndexBlockLength)
179 Записывает в _logger значение logger
```

<a id="sym-13447"></a>

## ReadTailData

Source/Programs/Shared/EpicGames.Horde/Logs/LogNode.cs, строка 188 · method

```
ReadTailData(int firstLineIdx, int maxLength)
```

AST · строки 188–224

```
190 Под блокировкой — lock (_lockObject)
193   Объявляет — int flushedLineCount = _root?.LineCount ?? 0;
194   Записывает в firstLineIdx значение Math.Max(firstLineIdx, flushedLineCount)
197   Объявляет — int length = 0;
198   Объявляет — int lineCount = 0;
199   Перебор — foreach (Utf8String line in _textBuilder.EnumerateLines(firstLineIdx))
201     Объявляет — int nextLength = length + line.Length;
202     Если length > 0 && nextLength > maxLength
204       Выходит из ближайшего цикла или switch — break;
206     Записывает в length значение nextLength
207     Операция — lineCount++
211   Объявляет — byte[] buffer = new byte[length];
214   Объявляет — Span<byte> output = buffer.AsSpan();
215   Перебор — foreach (Utf8String line in _textBuilder.EnumerateLines(firstLineIdx).Take(lineCount))
217     Вызывает line.Span.CopyTo(output)
218     Записывает в output значение output.Slice(line.Length)
220   Вызывает Debug.Assert(output.Length == 0)
222   Возвращает (firstLineIdx, buffer)
```

<a id="sym-13448"></a>

## WriteData

Source/Programs/Shared/EpicGames.Horde/Logs/LogNode.cs, строка 230 · method

```
WriteData(ReadOnlyMemory<byte> data)
```

AST · строки 230–259

```
232 Под блокировкой — lock (_lockObject)
234   Объявляет — ReadOnlyMemory<byte> remaining = data;
235   Цикл — for (; ; )
237     Объявляет — int newlineIdx = remaining.Span.IndexOf((byte)'\n');
238     Если newlineIdx == -1
240       Выходит из ближайшего цикла или switch — break;
243     Объявляет — ReadOnlyMemory<byte> line = remaining.Slice(0, newlineIdx + 1);
244     Вызывает _textBuilder.Append(line.Span)
245     Операция — _lineCount++
247     Если _format == LogFormat.Json
249       Вызывает _indexTextBuilder.AppendJsonAsPlainText(line.Span, _logger)
252     Иначе
253       Вызывает _indexTextBuilder.Append(line.Span)
256     Записывает в remaining значение remaining.Slice(newlineIdx + 1)
```

<a id="sym-13449"></a>

## FlushAsync

Source/Programs/Shared/EpicGames.Horde/Logs/LogNode.cs, строка 267 · method

```
FlushAsync(IBlobWriter writer, bool complete, CancellationToken cancellationToken)
```

AST · строки 267–312

```
270 Объявляет — IReadOnlyList<LogChunkNode> writeTextChunks;
271 Объявляет — IReadOnlyList<LogChunkNode> writeIndexTextChunks;
273 Под блокировкой — lock (_lockObject)
275   Вызывает _textBuilder.Flush()
276   Записывает в writeTextChunks значение [.. _textBuilder.Chunks]
278   Вызывает _indexTextBuilder.Flush()
279   Записывает в writeIndexTextChunks значение [.. _indexTextBuilder.Chunks]
283 Объявляет — LogIndexNode newIndex = await _index.AppendAsync(writer, writeIndexTextChunks, cancellationToken);
284 Объявляет — IHashedBlobRef<LogIndexNode> newIndexRef = await writer.WriteBlobAsync(newIndex, cancellationToken);
286 Объявляет — List<LogChunkRef> newJsonChunkRefs = [.. _root?.TextChunkRefs ?? []];
287 Объявляет — int lineCount = _root?.LineCount ?? 0;
288 Объявляет — long length = _root?.Length ?? 0;
289 Перебор — foreach (LogChunkNode writeTextChunk in writeTextChunks)
291   Объявляет — IHashedBlobRef<LogChunkNode> writeTextChunkRef = await writer.WriteBlobAsync(writeTextChunk, cancellationToken);
292   Вызывает newJsonChunkRefs.Add(new LogChunkRef(lineCount, writeTextChunk.LineCount, length, writeTextChunk.Length, writeTextChunkRef))
293   Обновляет lineCount операцией += с writeTextChunk.LineCount
294   Обновляет length операцией += с writeTextChunk.Length
297 Объявляет — LogNode newRoot = new(_format, lineCount, length, newJsonChunkRefs, newIndexRef, complete);
298 Объявляет — IHashedBlobRef<LogNode> newRootRef = await writer.WriteBlobAsync(newRoot, cancellationToken);
300 Операция — await writer.FlushAsync(cancellationToken)
303 Под блокировкой — lock (_lockObject)
305   Записывает в _root значение newRoot
306   Записывает в _index значение newIndex
307   Вызывает _textBuilder.Remove(writeTextChunks.Count)
308   Вызывает _indexTextBuilder.Remove(writeIndexTextChunks.Count)
311 Возвращает newRootRef
```

<a id="sym-13450"></a>

## ReadLogAsync

Source/Programs/Shared/EpicGames.Horde/Logs/LogNode.cs, строка 326 · method

```
ReadLogAsync(this LogNode logNode, [EnumeratorCancellation] CancellationToken cancellationToken = default)
```

AST · строки 326–333

```
328 Перебор — foreach (LogChunkRef textChunkRef in logNode.TextChunkRefs)
330   Объявляет — LogChunkNode textChunk = await textChunkRef.Target.ReadBlobAsync(cancellationToken);
331   Передаёт управление итератору — yield return textChunk.Data;
```

<a id="sym-13451"></a>

## ReadLogLinesAsync

Source/Programs/Shared/EpicGames.Horde/Logs/LogNode.cs, строка 342 · method

```
ReadLogLinesAsync(this LogNode logNode, int index, [EnumeratorCancellation] CancellationToken cancellationToken = default)
```

AST · строки 342–361

```
344 Перебор — foreach (LogChunkRef textChunkRef in logNode.TextChunkRefs)
346   Объявляет — int lineIdx = Math.Max(index - textChunkRef.LineIndex, 0);
347   Если lineIdx < textChunkRef.LineCount
349     Объявляет — LogChunkNode textChunk = await textChunkRef.Target.ReadBlobAsync(cancellationToken);
351     Объявляет — int offset = textChunk.LineOffsets[lineIdx];
352     Цикл — for (; lineIdx < textChunk.LineCount; lineIdx++)
354       Объявляет — int nextOffset = textChunk.LineOffsets[lineIdx + 1];
355       Объявляет — ReadOnlyMemory<byte> line = textChunk.Data.Slice(offset, nextOffset - offset);
356       Передаёт управление итератору — yield return line;
357       Записывает в offset значение nextOffset
```

<a id="sym-13452"></a>

## Read

Source/Programs/Shared/EpicGames.Horde/Logs/Ngram.cs, строка 37 · method

```
Read(ReadOnlySpan<byte> text)
```

AST · строки 37–42

```
39 Объявляет — ulong token = 0;
40 Вызывает Decompose(text, x => token = x)
41 Возвращает token
```

<a id="sym-13453"></a>

## Decompose

Source/Programs/Shared/EpicGames.Horde/Logs/Ngram.cs, строка 49 · method

```
Decompose(ReadOnlySpan<byte> text, Action<ulong> addNgram)
```

AST · строки 49–74

```
51 Если text.Length > 0
53   Объявляет — int type = s_tokenTypes[text[0]];
54   Объявляет — int numTokenBits = 8;
55   Объявляет — ulong token = s_tokenChars[text[0]];
57   Цикл — for (int textIdx = 1; textIdx < text.Length; textIdx++)
59     Объявляет — byte nextChar = s_tokenChars[text[textIdx]];
60     Объявляет — int nextType = s_tokenTypes[nextChar];
61     Если type != nextType || numTokenBits + 8 > MaxBits
63       Вызывает addNgram(token << (MaxBits - numTokenBits))
64       Записывает в token значение 0
65       Записывает в numTokenBits значение 0
66       Записывает в type значение nextType
68     Записывает в token значение (token << 8) | nextChar
69     Обновляет numTokenBits операцией += с 8
72   Вызывает addNgram(token << (MaxBits - numTokenBits))
```

<a id="sym-13454"></a>

## Decompose

Source/Programs/Shared/EpicGames.Horde/Logs/Ngram.cs, строка 81 · method

```
Decompose(ReadOnlySpan<byte> text)
```

AST · строки 81–86

```
83 Объявляет — NgramSetBuilder builder = new();
84 Вызывает Decompose(text, builder.Add)
85 Возвращает builder.ToNgramSet()
```

<a id="sym-13455"></a>

## GetText

Source/Programs/Shared/EpicGames.Horde/Logs/Ngram.cs, строка 94 · method

```
GetText(ReadOnlySpan<byte> text, int pos)
```

AST · строки 94–104

```
96 Объявляет — int type = s_tokenTypes[text[pos]];
97 Цикл — for (int end = pos + 1; ; end++)
99   Если end == text.Length || s_tokenTypes[text[end]] != type
101     Возвращает text.Slice(pos, end - pos)
```

<a id="sym-13456"></a>

## GetWindowedValue

Source/Programs/Shared/EpicGames.Horde/Logs/Ngram.cs, строка 112 · method

```
GetWindowedValue(ReadOnlySpan<byte> text, int offset)
```

AST · строки 112–125

```
114 Объявляет — ulong token = 0;
115 Цикл — for (int idx = 0; idx < MaxBytes; idx++)
117   Обновляет token операцией <<= с 8
118   Если offset >= 0 && offset < text.Length
120     Обновляет token операцией |= с s_tokenChars[text[offset]]
122   Операция — offset++
124 Возвращает token
```

<a id="sym-13457"></a>

## GetWindowedMask

Source/Programs/Shared/EpicGames.Horde/Logs/Ngram.cs, строка 134 · method

```
GetWindowedMask(ReadOnlySpan<byte> text, int offset, bool allowPartialMatch)
```

AST · строки 134–147

```
136 Объявляет — ulong token = 0;
137 Цикл — for (int idx = 0; idx < MaxBytes; idx++)
139   Обновляет token операцией <<= с 8
140   Если offset >= 0 && (offset < text.Length || !allowPartialMatch)
142     Обновляет token операцией |= с 0xff
144   Операция — offset++
146 Возвращает token
```

<a id="sym-13458"></a>

## GetTokenTypes

Source/Programs/Shared/EpicGames.Horde/Logs/Ngram.cs, строка 153 · method

```
GetTokenTypes()
```

AST · строки 153–172

```
155 Объявляет — byte[] charTypes = new byte[256];
156 Цикл — for (int idx = 'a'; idx <= 'z'; idx++)
158   Записывает в charTypes[idx] значение 1
160 Цикл — for (int idx = 'A'; idx <= 'Z'; idx++)
162   Записывает в charTypes[idx] значение 1
164 Цикл — for (int idx = '0'; idx <= '9'; idx++)
166   Записывает в charTypes[idx] значение 2
168 Записывает в charTypes[' '] значение 3
169 Записывает в charTypes['\t'] значение 3
170 Записывает в charTypes['\n'] значение 4
171 Возвращает charTypes
```

<a id="sym-13459"></a>

## GetTokenChars

Source/Programs/Shared/EpicGames.Horde/Logs/Ngram.cs, строка 178 · method

```
GetTokenChars()
```

AST · строки 178–190

```
180 Объявляет — byte[] chars = new byte[256];
181 Цикл — for (int idx = 0; idx < 256; idx++)
183   Записывает в chars[idx] значение (byte)idx
185 Цикл — for (int idx = 'A'; idx <= 'Z'; idx++)
187   Записывает в chars[idx] значение (byte)('a' + idx - 'A')
189 Возвращает chars
```

<a id="sym-13460"></a>

## VisitorDelegate

Source/Programs/Shared/EpicGames.Horde/Logs/NgramSet.cs, строка 49 · method

```
VisitorDelegate(ulong value, ulong mask)
```

Явное объявление · строки 49–49

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-13461"></a>

## NgramSet

Source/Programs/Shared/EpicGames.Horde/Logs/NgramSet.cs, строка 80 · method

```
NgramSet(ushort[] nodeData)
```

Границы Ctags · строки 80–84

```
82 Записывает в _nodeData значение nodeData
83 Записывает в _firstChildIndex значение CreateChildLookup(nodeData)
```

<a id="sym-13462"></a>

## Contains

Source/Programs/Shared/EpicGames.Horde/Logs/NgramSet.cs, строка 91 · method

```
Contains(ulong value)
```

AST · строки 91–115

```
93 Объявляет — int index = 0;
94 Цикл — for (int shift = (sizeof(ulong) * 8) - 4; shift >= 0; shift -= 4)
96   Объявляет — int mask = _nodeData[index];
97   Объявляет — int flag = 1 << (int)((value >> shift) & 15);
98   Если (mask & flag) == 0
100     Возвращает false
103   Записывает в index значение _firstChildIndex[index]
104   Цикл — for (; ; )
106     Обновляет mask операцией &= с (mask - 1)
107     Если (mask & flag) == 0
109       Выходит из ближайшего цикла или switch — break;
111     Операция — index++
114 Возвращает true
```

<a id="sym-13463"></a>

## GetEnumerator

Source/Programs/Shared/EpicGames.Horde/Logs/NgramSet.cs, строка 118 · method

```
GetEnumerator()
```

AST · строки 118–121

```
120 Возвращает EnumerateRange(UInt64.MinValue, UInt64.MaxValue).GetEnumerator()
```

<a id="sym-13464"></a>

## IEnumerable.GetEnumerator

Source/Programs/Shared/EpicGames.Horde/Logs/NgramSet.cs, строка 124 · method

```
IEnumerable.GetEnumerator()
```

Комментарий исходника

```
<inheritdoc/>
```

<a id="sym-13465"></a>

## EnumerateValues

Source/Programs/Shared/EpicGames.Horde/Logs/NgramSet.cs, строка 131 · method

```
EnumerateValues(VisitorDelegate predicate)
```

AST · строки 131–194

```
133 Объявляет — int depth = 0;
134 Объявляет — ulong value = 0;
136 Объявляет — StackItem[] stack = new StackItem[Height];
137 Записывает в stack[1]._index значение _firstChildIndex[0]
139 Цикл — for (; ; )
141   Объявляет — StackItem current = stack[depth];
142   Если current._value >= 16
145     Операция — depth--
146     Если depth < 0
148       Передаёт управление итератору — yield break;
150     Операция — stack[depth]._value++
153     Операция — stack[depth + 1]._index++
155   Иначе
155     Если (_nodeData[current._index] & (1 << current._value)) == 0
158       Операция — stack[depth]._value++
161     Иначе
163       Объявляет — int shift = (stack.Length - depth - 1) * 4;
164       Объявляет — ulong mask = ~((1UL << shift) - 1);
165       Записывает в value значение (value & (mask << 4)) | ((ulong)(uint)current._value << shift)
167       Если !predicate(value, mask)
170         Операция — stack[depth]._value++
171         Если depth + 1 < stack.Length
173           Операция — stack[depth + 1]._index++
176       Иначе
176         Если depth + 1 < stack.Length
179           Операция — depth++
180           Записывает в stack[depth]._value значение 0
181           Если depth + 1 < stack.Length
183             Записывает в stack[depth + 1]._index значение _firstChildIndex[stack[depth]._index]
187         Иначе
189           Передаёт управление итератору — yield return value;
190           Операция — stack[depth]._value++
```

<a id="sym-13466"></a>

## EnumerateRange

Source/Programs/Shared/EpicGames.Horde/Logs/NgramSet.cs, строка 202 · method

```
EnumerateRange(ulong minValue, ulong maxValue)
```

AST · строки 202–205

```
204 Возвращает EnumerateValues((value, mask) => (value >= (minValue & mask) && value <= (maxValue & mask)))
```

<a id="sym-13467"></a>

## CreateChildLookup

Source/Programs/Shared/EpicGames.Horde/Logs/NgramSet.cs, строка 212 · method

```
CreateChildLookup(ushort[] nodeData)
```

AST · строки 212–239

```
214 Объявляет — List<int> childOffsets = [];
215 Если nodeData.Length > 0
217   Объявляет — int nodeCount = 1;
219   Объявляет — int index = 0;
220   Объявляет — int childIndex = nodeCount;
222   Цикл — for (int level = 0; level < Height; level++)
224     Объявляет — int nextNodeCount = 0;
225     Цикл — for (int idx = 0; idx < nodeCount; idx++)
227       Объявляет — ushort node = nodeData[index++];
229       Объявляет — int numChildren = CountBits(node);
230       Вызывает childOffsets.Add(childIndex)
231       Обновляет childIndex операцией += с numChildren
233       Обновляет nextNodeCount операцией += с numChildren
235     Записывает в nodeCount значение nextNodeCount
238 Возвращает [.. childOffsets]
```

<a id="sym-13468"></a>

## CountBits

Source/Programs/Shared/EpicGames.Horde/Logs/NgramSet.cs, строка 246 · method

```
CountBits(ushort value)
```

AST · строки 246–254

```
248 Объявляет — int count = value;
249 Записывает в count значение (count & 0b0101010101010101) + ((count >> 1) & 0b0101010101010101)
250 Записывает в count значение (count & 0b0011001100110011) + ((count >> 2) & 0b0011001100110011)
251 Записывает в count значение (count & 0b0000111100001111) + ((count >> 4) & 0b0000111100001111)
252 Записывает в count значение (count & 0b0000000011111111) + ((count >> 8) & 0b0000000011111111)
253 Возвращает count
```

<a id="sym-13469"></a>

## Read

Source/Programs/Shared/EpicGames.Horde/Logs/NgramSet.cs, строка 261 · method

```
Read(IMemoryReader reader)
```

AST · строки 261–266

```
263 Объявляет — ReadOnlyMemory<byte> nodes = reader.ReadVariableLengthBytesWithInt32Length();
264 Объявляет — ushort[] nodeData = MemoryMarshal.Cast<byte, ushort>(nodes.Span).ToArray();
265 Возвращает new NgramSet(nodeData)
```

<a id="sym-13470"></a>

## Write

Source/Programs/Shared/EpicGames.Horde/Logs/NgramSet.cs, строка 272 · method

```
Write(IMemoryWriter writer)
```

AST · строки 272–275

```
274 Вызывает writer.WriteVariableLengthBytesWithInt32Length(MemoryMarshal.AsBytes<ushort>(_nodeData))
```

<a id="sym-13471"></a>

## GetSerializedSize

Source/Programs/Shared/EpicGames.Horde/Logs/NgramSet.cs, строка 281 · method

```
GetSerializedSize()
```

AST · строки 281–284

```
283 Возвращает (sizeof(int) + _nodeData.Length * sizeof(ushort))
```

<a id="sym-13472"></a>

## ReadNgramSet

Source/Programs/Shared/EpicGames.Horde/Logs/NgramSet.cs, строка 297 · method

```
ReadNgramSet(this IMemoryReader reader)
```

AST · строки 297–300

```
299 Возвращает NgramSet.Read(reader)
```

<a id="sym-13473"></a>

## WriteNgramSet

Source/Programs/Shared/EpicGames.Horde/Logs/NgramSet.cs, строка 307 · method

```
WriteNgramSet(this IMemoryWriter writer, NgramSet set)
```

AST · строки 307–310

```
309 Вызывает set.Write(writer)
```

<a id="sym-13474"></a>

## NgramSetBuilder

Source/Programs/Shared/EpicGames.Horde/Logs/NgramSetBuilder.cs, строка 28 · method

```
NgramSetBuilder()
```

Границы Ctags · строки 28–31

```
30 Записывает в _root значение new Node()
```

<a id="sym-13475"></a>

## Add

Source/Programs/Shared/EpicGames.Horde/Logs/NgramSetBuilder.cs, строка 37 · method

```
Add(ulong value)
```

AST · строки 37–48

```
40 Объявляет — Node leaf = _root;
41 Цикл — for (int shift = (sizeof(ulong) * 8) - 4; shift >= 0; shift -= 4)
43   Объявляет — int index = (int)(value >> shift) & 15;
44   Обновляет leaf._children операцией ??= с new Node[16]
45   Обновляет leaf._children[index] операцией ??= с new Node()
46   Записывает в leaf значение leaf._children[index]!
```

<a id="sym-13476"></a>

## Contains

Source/Programs/Shared/EpicGames.Horde/Logs/NgramSetBuilder.cs, строка 54 · method

```
Contains(ulong value)
```

AST · строки 54–72

```
57 Объявляет — Node leaf = _root;
58 Цикл — for (int shift = (sizeof(ulong) * 8) - 4; shift >= 0; shift -= 4)
60   Объявляет — int index = (int)(value >> shift) & 15;
61   Если leaf._children == null
63     Возвращает false
65   Если leaf._children[index] == null
67     Возвращает false
69   Записывает в leaf значение leaf._children[index]!
71 Возвращает true
```

<a id="sym-13477"></a>

## ToNgramSet

Source/Programs/Shared/EpicGames.Horde/Logs/NgramSetBuilder.cs, строка 78 · method

```
ToNgramSet()
```

AST · строки 78–107

```
80 Объявляет — List<ushort> values = [];
82 Объявляет — List<Node> nodes = [_root];
84 Цикл — for (int bits = 0; bits < (sizeof(ulong) * 8); bits += 4)
86   Объявляет — List<Node> nextNodes = [];
87   Перебор — foreach (Node node in nodes)
89     Объявляет — ushort value = 0;
90     Если node._children != null
92       Цикл — for (int idx = 0; idx < node._children.Length; idx++)
94         Если node._children[idx] != null
96           Обновляет value операцией |= с (ushort)(1 << idx)
97           Вызывает nextNodes.Add(node._children[idx]!)
101     Вызывает values.Add(value)
103   Записывает в nodes значение nextNodes
106 Возвращает new NgramSet([.. values])
```

<a id="sym-13478"></a>

## SearchTerm

Source/Programs/Shared/EpicGames.Horde/Logs/SearchTerm.cs, строка 38 · method

```
SearchTerm(string text)
```

Границы Ctags · строки 38–76

```
40 Объявляет — byte[] bytes = Encoding.UTF8.GetBytes(text);
41 Записывает в Bytes значение bytes
42 Записывает в Text значение text
45 Записывает в _searchBytes значение new byte[bytes.Length]
46 Цикл — for (int idx = 0; idx < _searchBytes.Length; idx++)
48   Если bytes[idx] >= 'A' && bytes[idx] <= 'Z'
50     Записывает в _searchBytes[idx] значение (byte)('a' + (bytes[idx] - 'A'))
53   Иначе
54     Записывает в _searchBytes[idx] значение bytes[idx]
59 Записывает в _skipTable значение new byte[256]
60 Цикл — for (int idx = 0; idx < 256; idx++)
62   Записывает в _skipTable[idx] значение (byte)_searchBytes.Length
64 Цикл — for (int idx = 0; idx < _searchBytes.Length - 1; idx++)
66   Объявляет — byte character = _searchBytes[idx];
68   Объявляет — byte skipBytes = (byte)(_searchBytes.Length - 1 - idx);
69   Записывает в _skipTable[character] значение skipBytes
71   Если character >= 'a' && character <= 'z'
73     Записывает в _skipTable['A' + (character - 'a')] значение skipBytes
```

<a id="sym-13479"></a>

## FindOcurrences

Source/Programs/Shared/EpicGames.Horde/Logs/SearchTerm.cs, строка 84 · method

```
FindOcurrences(ReadOnlyMemory<byte> buffer, SearchTerm text)
```

AST · строки 84–95

```
86 Цикл — for (int offset = 0; ; offset++)
88   Записывает в offset значение FindNextOcurrence(buffer.Span, offset, text)
89   Если offset == -1
91     Выходит из ближайшего цикла или switch — break;
93   Передаёт управление итератору — yield return offset;
```

<a id="sym-13480"></a>

## FindNextOcurrence

Source/Programs/Shared/EpicGames.Horde/Logs/SearchTerm.cs, строка 104 · method

```
FindNextOcurrence(ReadOnlySpan<byte> buffer, int offset, SearchTerm text)
```

AST · строки 104–118

```
106 Цикл с условием — while (offset + text._searchBytes.Length <= buffer.Length)
108   Если Matches(buffer, offset, text)
110     Возвращает offset
113   Иначе
114     Обновляет offset операцией += с text._skipTable[buffer[offset + text._searchBytes.Length - 1]]
117 Возвращает -1
```

<a id="sym-13481"></a>

## Matches

Source/Programs/Shared/EpicGames.Horde/Logs/SearchTerm.cs, строка 127 · method

```
Matches(ReadOnlySpan<byte> buffer, int offset, SearchTerm text)
```

AST · строки 127–142

```
129 Цикл — for (int idx = text._searchBytes.Length - 1; idx >= 0; idx--)
131   Объявляет — byte character = buffer[offset + idx];
132   Если character >= 'A' && character <= 'Z'
134     Записывает в character значение (byte)('a' + (character - 'A'))
136   Если character != text._searchBytes[idx]
138     Возвращает false
141 Возвращает true
```

<a id="sym-13482"></a>

## FindOcurrences

Source/Programs/Shared/EpicGames.Horde/Logs/SearchTerm.cs, строка 156 · method

```
FindOcurrences(this ReadOnlyMemory<byte> buffer, SearchTerm text)
```

AST · строки 156–159

```
158 Возвращает SearchTerm.FindOcurrences(buffer, text)
```

<a id="sym-13483"></a>

## FindNextOcurrence

Source/Programs/Shared/EpicGames.Horde/Logs/SearchTerm.cs, строка 168 · method

```
FindNextOcurrence(this ReadOnlySpan<byte> buffer, int offset, SearchTerm text)
```

AST · строки 168–171

```
170 Возвращает SearchTerm.FindNextOcurrence(buffer, offset, text)
```

<a id="sym-13484"></a>

## Matches

Source/Programs/Shared/EpicGames.Horde/Logs/SearchTerm.cs, строка 180 · method

```
Matches(this ReadOnlySpan<byte> buffer, int offset, SearchTerm text)
```

AST · строки 180–183

```
182 Возвращает SearchTerm.Matches(buffer, offset, text)
```

<a id="sym-13485"></a>

## FormattedLine

Source/Programs/Shared/EpicGames.Horde/Logs/ServerLogPacketBuilder.cs, строка 30 · method

```
FormattedLine(string format)
```

Границы Ctags · строки 30–33

```
32 Записывает в Format значение format
```

<a id="sym-13486"></a>

## ServerLogPacketBuilder

Source/Programs/Shared/EpicGames.Horde/Logs/ServerLogPacketBuilder.cs, строка 68 · method

```
ServerLogPacketBuilder(int maxLineLength = 64 * 1024, int maxPacketLength = 256 * 1024)
```

Границы Ctags · строки 68–75

```
70 Записывает в MaxLineLength значение maxLineLength
71 Записывает в _lineWriter значение new ArrayBufferWriter<byte>(maxLineLength)
73 Записывает в MaxPacketLength значение maxPacketLength
74 Записывает в _packetWriter значение new ArrayBufferWriter<byte>(maxPacketLength)
```

<a id="sym-13487"></a>

## CreatePacket

Source/Programs/Shared/EpicGames.Horde/Logs/ServerLogPacketBuilder.cs, строка 81 · method

```
CreatePacket()
```

AST · строки 81–100

```
83 Вызывает _packetWriter.Clear()
85 Объявляет — int eventCount = 0;
86 Цикл — for (; eventCount < _logEvents.Count && (eventCount == 0 || _packetWriter.WrittenCount + _logEvents[eventCount].Data.Length + 1 < MaxPacketLength); eventCount++)
88   Объявляет — JsonLogEvent jsonLogEvent = _logEvents[eventCount];
90   Объявляет — Span<byte> span = _packetWriter.GetSpan(jsonLogEvent.Data.Length + 1);
91   Вызывает jsonLogEvent.Data.Span.CopyTo(span)
92   Записывает в span[jsonLogEvent.Data.Length] значение (byte)'\n'
93   Вызывает _packetWriter.Advance(jsonLogEvent.Data.Length + 1)
95   Обновляет _packetLength операцией -= с jsonLogEvent.Data.Length + 1
97 Вызывает _logEvents.RemoveRange(0, eventCount)
99 Возвращает (_packetWriter.WrittenMemory, eventCount)
```

<a id="sym-13488"></a>

## SanitizeAndWriteEvent

Source/Programs/Shared/EpicGames.Horde/Logs/ServerLogPacketBuilder.cs, строка 106 · method

```
SanitizeAndWriteEvent(JsonLogEvent jsonLogEvent)
```

AST · строки 106–136

```
108 Защищённый блок — try
110   Возвращает SanitizeAndWriteEventInternal(jsonLogEvent)
112   Обработчик исключения — catch (Exception ex)
114     Объявляет — StringBuilder escapedLineBuilder = new();
116     Объявляет — ReadOnlySpan<byte> span = jsonLogEvent.Data.Span;
117     Цикл — for (int idx = 0; idx < span.Length; idx++)
119       Если span[idx] >= 32 && span[idx] <= 127
121         Вызывает escapedLineBuilder.Append((char)span[idx])
124       Иначе
125         Вызывает escapedLineBuilder.Append($"\\x{span[idx]:x2}")
129     Объявляет — string escapedLine = escapedLineBuilder.ToString();
130     Объявляет — KeyValuePair<string, object?>[] properties = [new KeyValuePair<string, object?>("Text", escapedLine)];
131     Объявляет — LogEvent newLogEvent = new(DateTime.UtcNow, LogLevel.Error, default, $"Invalid json log event: {escapedLineBuilder}", "Invalid json log event: {Text}", properties, LogException.FromException(ex));
132     Объявляет — JsonLogEvent newJsonLogEvent = new(newLogEvent);
134     Возвращает SanitizeAndWriteEventInternal(newJsonLogEvent)
```

<a id="sym-13489"></a>

## SanitizeAndWriteEventInternal

Source/Programs/Shared/EpicGames.Horde/Logs/ServerLogPacketBuilder.cs, строка 138 · method

```
SanitizeAndWriteEventInternal(JsonLogEvent jsonLogEvent)
```

AST · строки 138–160

```
140 Объявляет — ReadOnlySpan<byte> span = jsonLogEvent.Data.Span;
141 Если jsonLogEvent.LineCount == 1 && span.IndexOf(s_escapedNewline) != -1
143   Объявляет — JsonObject obj = (JsonObject)JsonNode.Parse(span)!;
145   Объявляет — JsonValue? formatValue = obj["format"] as JsonValue;
146   Если formatValue != null && formatValue.TryGetValue(out string? format)
148     Возвращает WriteEventWithFormat(jsonLogEvent, obj, format)
151   Объявляет — JsonValue? messageValue = obj["message"] as JsonValue;
152   Если messageValue != null && messageValue.TryGetValue(out string? message)
154     Возвращает WriteEventWithMessage(jsonLogEvent, obj, message)
158 Вызывает WriteEventInternal(jsonLogEvent)
159 Возвращает 1
```

<a id="sym-13490"></a>

## WriteEventWithFormat

Source/Programs/Shared/EpicGames.Horde/Logs/ServerLogPacketBuilder.cs, строка 165 · method

```
WriteEventWithFormat(JsonLogEvent jsonLogEvent, JsonObject obj, string format)
```

AST · строки 165–264

```
168 Объявляет — IEnumerable<KeyValuePair<string, object?>> propertyValueList = [];
171 Объявляет — string[] formatLines = format.Split('\n');
172 Объявляет — List<FormattedLine> lines = [];
175 Объявляет — JsonObject? properties = obj["properties"] as JsonObject;
176 Если properties == null
178   Вызывает lines.AddRange(formatLines.Select(x => new FormattedLine(x)))
181 Иначе
183   Объявляет — Dictionary<string, string> propertyValues = new(StringComparer.OrdinalIgnoreCase);
184   Перебор — foreach ((string name, JsonNode? node) in properties)
186     Объявляет — string value = String.Empty;
187     Если node != null
189       Если node is JsonObject valueObject
191         Записывает в value значение valueObject["$text"]?.ToString() ?? String.Empty
194       Иначе
195         Записывает в value значение node.ToString()
198     Записывает в propertyValues[name] значение value
202   Перебор — foreach (string formatLine in formatLines)
204     Вызывает lines.Add(new FormattedLine(formatLine))
205     Цикл — for (; ; )
207       Объявляет — FormattedLine line = lines[^1];
208       Если !TryGetNextMultiLineProperty(line.Format, propertyValues, out string? prefix, out string? suffix, out string? propertyName, out string[]? propertyLines)
210         Выходит из ближайшего цикла или switch — break;
213       Вызывает properties!.Remove(propertyName)
215       Объявляет — StringBuilder builder = new();
216       Вызывает builder.Append(prefix)
218       Цикл — for (int lineNum = 0; ; lineNum++)
220         Объявляет — string newPropertyName = $"{propertyName}${lineNum}";
221         Вызывает builder.Append($"{{{newPropertyName}}}")
223         Вызывает line.Properties.Add(newPropertyName, propertyLines[lineNum])
225         Если lineNum + 1 >= propertyLines.Length
227           Выходит из ближайшего цикла или switch — break;
230         Записывает в line.Format значение builder.ToString()
231         Вызывает builder.Clear()
233         Записывает в line значение new FormattedLine(String.Empty)
234         Вызывает lines.Add(line)
237       Вызывает builder.Append(suffix)
238       Записывает в line.Format значение builder.ToString()
243   Записывает в propertyValueList значение propertyValues.Select(x => new KeyValuePair<string, object?>(x.Key, x.Value))
247 Цикл — for (int idx = 0; idx < lines.Count; idx++)
249   Объявляет — FormattedLine line = lines[idx];
250   Перебор — foreach ((string name, string value) in line.Properties)
252     Записывает в properties![name] значение value
255   Объявляет — string message = MessageTemplate.Render(lines[idx].Format, propertyValueList.Concat(line.Properties.Select(x => new KeyValuePair<string, object?>(x.Key, x.Value))));
256   Вызывает WriteSingleEvent(jsonLogEvent, obj, message, lines[idx].Format, idx, lines.Count)
258   Перебор — foreach ((string name, _) in line.Properties)
260     Вызывает properties!.Remove(name)
263 Возвращает lines.Count
```

<a id="sym-13491"></a>

## TryGetNextMultiLineProperty

Source/Programs/Shared/EpicGames.Horde/Logs/ServerLogPacketBuilder.cs, строка 266 · method

```
TryGetNextMultiLineProperty(string format, Dictionary<string, string> properties, [NotNullWhen(true)] out string? prefix, [NotNullWhen(true)] out string? suffix, [NotNullWhen(true)] out string? propertyName, [NotNullWhen(true)] out string[]? propertyLines)
```

AST · строки 266–297

```
268 Объявляет — int nameStart = -1;
269 Цикл — for (int idx = 0; idx < format.Length; idx++)
271   Если format[idx] == '{'
273     Записывает в nameStart значение idx + 1
275   Иначе
275     Если format[idx] == '}' && nameStart != -1
277       Объявляет — string name = format.Substring(nameStart, idx - nameStart);
278       Если properties.TryGetValue(name, out string? text)
280         Если text.Contains('\n', StringComparison.Ordinal)
282           Записывает в prefix значение format.Substring(0, nameStart - 1)
283           Записывает в suffix значение format.Substring(idx + 1)
284           Записывает в propertyName значение name
285           Записывает в propertyLines значение text.Split('\n')
286           Возвращает true
292 Записывает в prefix значение null
293 Записывает в suffix значение null
294 Записывает в propertyName значение null
295 Записывает в propertyLines значение null
296 Возвращает false
```

<a id="sym-13492"></a>

## WriteEventWithMessage

Source/Programs/Shared/EpicGames.Horde/Logs/ServerLogPacketBuilder.cs, строка 299 · method

```
WriteEventWithMessage(JsonLogEvent jsonLogEvent, JsonObject obj, string message)
```

AST · строки 299–307

```
301 Объявляет — string[] lines = message.Split('\n');
302 Цикл — for (int idx = 0; idx < lines.Length; idx++)
304   Вызывает WriteSingleEvent(jsonLogEvent, obj, lines[idx], null, idx, lines.Length)
306 Возвращает lines.Length
```

<a id="sym-13493"></a>

## WriteSingleEvent

Source/Programs/Shared/EpicGames.Horde/Logs/ServerLogPacketBuilder.cs, строка 309 · method

```
WriteSingleEvent(JsonLogEvent jsonLogEvent, JsonObject obj, string message, string? format, int line, int lineCount)
```

AST · строки 309–330

```
311 Записывает в obj[s_messagePropertyName] значение message
312 Если format != null
314   Записывает в obj[s_formatPropertyName] значение format
316 Если lineCount > 1
318   Записывает в obj[s_linePropertyName] значение line
319   Записывает в obj[s_lineCountPropertyName] значение lineCount
322 Вызывает _lineWriter.Clear()
323 Область использования — using (Utf8JsonWriter jsonWriter = new(_lineWriter))
325   Вызывает obj.WriteTo(jsonWriter)
328 Объявляет — JsonLogEvent nextEvent = new(jsonLogEvent.Level, jsonLogEvent.EventId, line, lineCount, _lineWriter.WrittenMemory.ToArray());
329 Вызывает WriteEventInternal(nextEvent)
```

<a id="sym-13494"></a>

## WriteEventInternal

Source/Programs/Shared/EpicGames.Horde/Logs/ServerLogPacketBuilder.cs, строка 332 · method

```
WriteEventInternal(JsonLogEvent jsonLogEvent)
```

AST · строки 332–352

```
334 Если jsonLogEvent.Data.Length > MaxLineLength
336   Объявляет — LogEvent logEvent = LogEvent.Read(jsonLogEvent.Data.Span);
338   Объявляет — int maxMessageLength = Math.Max(10, MaxLineLength - 50);
340   Объявляет — string message = logEvent.Message;
341   Если message.Length > maxMessageLength
343     Записывает в message значение message.Substring(0, maxMessageLength)
346   Записывает в logEvent значение new LogEvent(logEvent.Time, logEvent.Frame, logEvent.Level, logEvent.Id, logEvent.LineIndex, logEvent.LineCount, $"{message} [...]", null, null, logEvent.Exception)
347   Записывает в jsonLogEvent значение new JsonLogEvent(logEvent)
350 Вызывает _logEvents.Add(jsonLogEvent)
351 Обновляет _packetLength операцией += с jsonLogEvent.Data.Length + 1
```

<a id="sym-13495"></a>

## ServerLogger

Source/Programs/Shared/EpicGames.Horde/Logs/ServerLogger.cs, строка 60 · method

```
ServerLogger(IHordeClient hordeClient, LogId logId, LogLevel minimumLevel, ILogger internalLogger, TimeSpan? flushInterval = null)
```

Границы Ctags · строки 60–76

```
62 Записывает в _hordeClient значение hordeClient
63 Записывает в _logId значение logId
64 Записывает в _minimumLevel значение minimumLevel
65 Записывает в _internalLogger значение internalLogger
66 Записывает в _flushInterval значение flushInterval ?? TimeSpan.FromSeconds(30)
67 Записывает в _builder значение new LogBuilder(LogFormat.Json, internalLogger)
68 Записывает в _store значение _hordeClient.GetStorageNamespace(logId)
69 Записывает в _writer значение _store.CreateBlobWriter($"{logId}")
71 Записывает в _tailTaskStop значение new AsyncEvent()
72 Записывает в _tailTask значение Task.Run(() => TickTailAsync())
74 Записывает в _dataChannel значение Channel.CreateUnbounded<JsonLogEvent>()
75 Записывает в _dataWriter значение Task.Run(() => RunDataWriterAsync())
```

<a id="sym-13496"></a>

## Log

Source/Programs/Shared/EpicGames.Horde/Logs/ServerLogger.cs, строка 79 · method

```
Log(LogLevel logLevel, EventId eventId, TState state, Exception? exception, Func<TState, Exception?, string> formatter)
```

AST · строки 79–83

```
81 Объявляет — JsonLogEvent jsonLogEvent = JsonLogEvent.FromLoggerState(logLevel, eventId, state, exception, formatter);
82 Вызывает WriteFormattedEvent(jsonLogEvent)
```

<a id="sym-13497"></a>

## WriteFormattedEvent

Source/Programs/Shared/EpicGames.Horde/Logs/ServerLogger.cs, строка 92 · method

```
WriteFormattedEvent(JsonLogEvent jsonLogEvent)
```

AST · строки 92–98

```
94 Если !_dataChannel.Writer.TryWrite(jsonLogEvent)
96   Вызывает _internalLogger.LogWarning(KnownLogEvents.Systemic_Horde, "Channel for sending logs to Horde server is closed. Unable to write {LogEvent}. Closed by {Stacktrace}", jsonLogEvent, _closedByStackTrace)
```

<a id="sym-13498"></a>

## StopAsync

Source/Programs/Shared/EpicGames.Horde/Logs/ServerLogger.cs, строка 104 · method

```
StopAsync()
```

AST · строки 104–113

```
106 Если _dataWriter != null
108   Записывает в _closedByStackTrace значение Environment.StackTrace
109   Вызывает _dataChannel.Writer.TryComplete()
110   Операция — await _dataWriter
111   Записывает в _dataWriter значение null
```

<a id="sym-13499"></a>

## DisposeAsync

Source/Programs/Shared/EpicGames.Horde/Logs/ServerLogger.cs, строка 118 · method

```
DisposeAsync()
```

AST · строки 118–148

```
120 Операция — await StopAsync()
122 Вызывает _internalLogger.LogInformation("Disposing json log task")
124 Если _tailTaskStop != null
126   Вызывает _tailTaskStop.Latch()
127   Вызывает _newTailDataEvent.Latch()
129   Защищённый блок — try
131     Операция — await _tailTask
133     Обработчик исключения — catch (Exception ex)
135       Вызывает _internalLogger.LogError(ex, "Exception while waiting for tail task to complete (log {LogId})", _logId)
137   Записывает в _tailTaskStop значение null!
140 Защищённый блок — try
142   Операция — await _writer.DisposeAsync()
144   Обработчик исключения — catch (Exception ex)
146     Вызывает _internalLogger.LogError(ex, "Exception while disposing blob writer (log {LogId})", _logId)
```

<a id="sym-13500"></a>

## RunDataWriterAsync

Source/Programs/Shared/EpicGames.Horde/Logs/ServerLogger.cs, строка 154 · method

```
RunDataWriterAsync()
```

AST · строки 154–208

```
156 Объявляет — long packetOffset = 0;
157 Объявляет — int packetLineIndex = 0;
158 Объявляет — int nextLineIndex = 0;
160 Объявляет — ServerLogPacketBuilder writer = new();
161 Объявляет — List<RpcCreateLogEventRequest> events = [];
163 Цикл — for (; ; )
165   Вызывает events.Clear()
168   Записывает в nextLineIndex значение await ReadEventsIntoBatchAsync(writer, events, nextLineIndex)
171   Если writer.PacketLength > 0
173     Записывает в (ReadOnlyMemory<byte> packet, int packetLineCount) значение writer.CreatePacket()
174     Защищённый блок — try
176       Операция — await WriteOutputAsync(packet, false, CancellationToken.None)
177       Обновляет packetOffset операцией += с packet.Length
178       Обновляет packetLineIndex операцией += с packetLineCount
180       Обработчик исключения — catch (Exception ex)
182         Вызывает _internalLogger.LogWarning(ex, "Unable to write data to server (log {LogId}, offset {Offset}, length {Length}, lines {StartLine}-{EndLine})", _logId, packetOffset, packet.Length, packetLineIndex, packetLineIndex + packetLineCount)
187   Если events.Count > 0
189     Защищённый блок — try
191       Операция — await WriteEventsAsync(events, CancellationToken.None)
193       Обработчик исключения — catch (Exception ex)
195         Вызывает _internalLogger.LogWarning(ex, "Unable to create events")
200   Если writer.PacketLength <= 0
202     Если !await WaitForDataWithPeriodicFlushAsync(packetOffset)
204       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-13501"></a>

## ReadEventsIntoBatchAsync

Source/Programs/Shared/EpicGames.Horde/Logs/ServerLogger.cs, строка 214 · method

```
ReadEventsIntoBatchAsync(ServerLogPacketBuilder writer, List<RpcCreateLogEventRequest> events, int nextLineIndex)
```

AST · строки 214–244

```
216 Объявляет — using CancellationTokenSource timeoutCts = new(TimeSpan.FromSeconds(2.0));
217 Цикл с условием — while (writer.PacketLength < writer.MaxPacketLength)
219   Если _dataChannel.Reader.TryRead(out JsonLogEvent jsonLogEvent)
221     Объявляет — int lineCount = writer.SanitizeAndWriteEvent(jsonLogEvent);
222     Вызывает ClassifyAndAddEvent(jsonLogEvent, nextLineIndex, lineCount, events)
223     Обновляет nextLineIndex операцией += с lineCount
226   Иначе
228     Объявляет — bool hasMore;
229     Защищённый блок — try
231       Записывает в hasMore значение await _dataChannel.Reader.WaitToReadAsync(timeoutCts.Token)
233       Обработчик исключения — catch (OperationCanceledException)
235         Выходит из ближайшего цикла или switch — break;
237     Если !hasMore
239       Выходит из ближайшего цикла или switch — break;
243 Возвращает nextLineIndex
```

<a id="sym-13502"></a>

## ClassifyAndAddEvent

Source/Programs/Shared/EpicGames.Horde/Logs/ServerLogger.cs, строка 250 · method

```
ClassifyAndAddEvent(JsonLogEvent jsonLogEvent, int lineIndex, int lineCount, List<RpcCreateLogEventRequest> events)
```

AST · строки 250–266

```
252 Если jsonLogEvent.LineIndex != 0
254   Завершает вызов без значения
257 Объявляет — int effectiveLineCount = Math.Max(lineCount, jsonLogEvent.LineCount);
258 Если jsonLogEvent.Level == LogLevel.Warning && ++_numWarnings <= MaxWarnings
260   Вызывает AddEvent(jsonLogEvent.Data.Span, lineIndex, effectiveLineCount, LogEventSeverity.Warning, events)
262 Иначе
262   Если jsonLogEvent.Level is LogLevel.Error or LogLevel.Critical && ++_numErrors <= MaxErrors
264     Вызывает AddEvent(jsonLogEvent.Data.Span, lineIndex, effectiveLineCount, LogEventSeverity.Error, events)
```

<a id="sym-13503"></a>

## WaitForDataWithPeriodicFlushAsync

Source/Programs/Shared/EpicGames.Horde/Logs/ServerLogger.cs, строка 272 · method

```
WaitForDataWithPeriodicFlushAsync(long packetOffset)
```

AST · строки 272–322

```
274 Объявляет — Task<bool> waitForData = _dataChannel.Reader.WaitToReadAsync().AsTask();
279 Цикл с условием — while (_bufferLength > 0)
281   Объявляет — double flushDelay = Math.Max(0, _flushInterval.TotalSeconds - _timeSinceFlush.Elapsed.TotalSeconds);
282   Если flushDelay > 0
284     Объявляет — Task delayTask = Task.Delay(TimeSpan.FromSeconds(flushDelay));
285     Операция — await Task.WhenAny(waitForData, delayTask)
287     Если waitForData.IsCompleted
289       Выходит из ближайшего цикла или switch — break;
294   Защищённый блок — try
296     Операция — await WriteOutputAsync(ReadOnlyMemory<byte>.Empty, false, CancellationToken.None)
298     Обработчик исключения — catch (Exception ex)
300       Вызывает _internalLogger.LogWarning(ex, "Unable to flush data to server (log {LogId}, offset {Offset})", _logId, packetOffset)
308 Если !await waitForData
311   Защищённый блок — try
313     Операция — await WriteOutputAsync(ReadOnlyMemory<byte>.Empty, true, CancellationToken.None)
315     Обработчик исключения — catch (Exception ex)
317       Вызывает _internalLogger.LogWarning(ex, "Unable to flush data to server (log {LogId}, offset {Offset})", _logId, packetOffset)
319   Возвращает false
321 Возвращает true
```

<a id="sym-13504"></a>

## AddEvent

Source/Programs/Shared/EpicGames.Horde/Logs/ServerLogger.cs, строка 324 · method

```
AddEvent(ReadOnlySpan<byte> span, int lineIndex, int lineCount, LogEventSeverity severity, List<RpcCreateLogEventRequest> events)
```

AST · строки 324–334

```
326 Защищённый блок — try
328   Вызывает events.Add(new RpcCreateLogEventRequest { Severity = (int)severity, LogId = _logId.ToString(), LineIndex = lineIndex, LineCount = lineCount })
330   Обработчик исключения — catch (Exception ex)
332     Вызывает _internalLogger.LogError(ex, "Exception while trying to parse line count from data ({Message})", Encoding.UTF8.GetString(span))
```

<a id="sym-13505"></a>

## TickTailAsync

Source/Programs/Shared/EpicGames.Horde/Logs/ServerLogger.cs, строка 336 · method

```
TickTailAsync()
```

AST · строки 336–356

```
338 Цикл — for (; ; )
340   Защищённый блок — try
342     Операция — await TickTailInternalAsync()
343     Выходит из ближайшего цикла или switch — break;
345     Обработчик исключения — catch (OperationCanceledException ex)
347       Вызывает _internalLogger.LogInformation(ex, "Cancelled log tailing task")
348       Выходит из ближайшего цикла или switch — break;
350     Обработчик исключения — catch (Exception ex)
352       Вызывает _internalLogger.LogError(ex, "Exception on log tailing task ({LogId}): {Message}", _logId, ex.Message)
353       Операция — await Task.Delay(TimeSpan.FromSeconds(10.0))
```

<a id="sym-13506"></a>

## TickTailInternalAsync

Source/Programs/Shared/EpicGames.Horde/Logs/ServerLogger.cs, строка 358 · method

```
TickTailInternalAsync()
```

AST · строки 358–406

```
360 Объявляет — int tailNext = -1;
361 Объявляет — Task tickTask = Task.CompletedTask;
362 Цикл с условием — while (!_tailTaskStop.IsSet())
364   Объявляет — Task newTailDataTask = _newTailDataEvent.Task;
365   Объявляет — int initialTailNext = tailNext;
368   Объявляет — ReadOnlyMemory<byte> tailData = ReadOnlyMemory<byte>.Empty;
369   Если tailNext != -1
371     Записывает в (tailNext, tailData) значение _builder.ReadTailData(tailNext, 16 * 1024)
377   Если tailNext != -1 && tailData.IsEmpty && tailNext == initialTailNext && !tickTask.IsCompleted
379     Вызывает _internalLogger.LogInformation("No tail data available for log {LogId} after line {TailNext}; waiting for more...", _logId, tailNext)
380     Операция — await Task.WhenAny(newTailDataTask, tickTask)
381     Переходит к следующей итерации — continue;
384   Объявляет — string start = "";
385   Если tailData.Length > 0
387     Записывает в start значение Encoding.UTF8.GetString(tailData.Slice(0, Math.Min(tailData.Length, 256)).Span)
391   Объявляет — int numLines = CountLines(tailData.Span);
392   Вызывает _internalLogger.LogInformation("Setting log {LogId} tail = {TailNext}, data = {TailDataSize} bytes, {NumLines} lines ('{Start}')", _logId, tailNext, tailData.Length, numLines, start)
394   Объявляет — int newTailNext = await UpdateLogTailAsync(tailNext, tailData, CancellationToken.None);
395   Вызывает _internalLogger.LogInformation("Log {LogId} tail next = {TailNext}", _logId, newTailNext)
397   Если newTailNext != tailNext
399     Записывает в tailNext значение newTailNext
400     Вызывает _internalLogger.LogInformation("Modified tail position for log {LogId} to {TailNext}", _logId, tailNext)
403   Записывает в tickTask значение Task.Delay(TimeSpan.FromSeconds(10.0))
405 Вызывает _internalLogger.LogInformation("Finishing log tail task")
```

<a id="sym-13507"></a>

## CountLines

Source/Programs/Shared/EpicGames.Horde/Logs/ServerLogger.cs, строка 408 · method

```
CountLines(ReadOnlySpan<byte> data)
```

AST · строки 408–419

```
410 Объявляет — int lines = 0;
411 Цикл — for (int idx = 0; idx < data.Length; idx++)
413   Если data[idx] == '\n'
415     Операция — lines++
418 Возвращает lines
```

<a id="sym-13508"></a>

## WriteEventsAsync

Source/Programs/Shared/EpicGames.Horde/Logs/ServerLogger.cs, строка 421 · method

```
WriteEventsAsync(List<RpcCreateLogEventRequest> events, CancellationToken cancellationToken)
```

AST · строки 421–429

```
423 Объявляет — LogRpc.LogRpcClient logRpc = await _hordeClient.CreateGrpcClientAsync<LogRpc.LogRpcClient>(cancellationToken);
425 Объявляет — RpcCreateLogEventsRequest request = new();
426 Вызывает request.Events.AddRange(events)
428 Операция — await logRpc.CreateLogEventsAsync(request, cancellationToken: cancellationToken)
```

<a id="sym-13509"></a>

## WriteOutputAsync

Source/Programs/Shared/EpicGames.Horde/Logs/ServerLogger.cs, строка 431 · method

```
WriteOutputAsync(ReadOnlyMemory<byte> data, bool flush, CancellationToken cancellationToken)
```

AST · строки 431–451

```
433 Вызывает _builder.WriteData(data)
434 Обновляет _bufferLength операцией += с data.Length
436 Если flush || _bufferLength > FlushLength || (_bufferLength > 0 && _timeSinceFlush.Elapsed > _flushInterval)
438   Защищённый блок — try
440     Объявляет — IHashedBlobRef<LogNode> target = await _builder.FlushAsync(_writer, flush, cancellationToken);
441     Операция — await UpdateLogAsync(target, _builder.LineCount, flush, cancellationToken)
442     Записывает в _bufferLength значение 0
444   finally
446     Вызывает _timeSinceFlush.Restart()
450 Вызывает _newTailDataEvent.Set()
```

<a id="sym-13510"></a>

## UpdateLogAsync

Source/Programs/Shared/EpicGames.Horde/Logs/ServerLogger.cs, строка 455 · method

```
UpdateLogAsync(IHashedBlobRef target, int lineCount, bool complete, CancellationToken cancellationToken)
```

AST · строки 455–468

```
457 Вызывает _internalLogger.LogInformation("Updating log {LogId} to line {LineCount}, target {Locator}", _logId, lineCount, target.GetLocator())
459 Объявляет — RpcUpdateLogRequest request = new();
460 Записывает в request.LogId значение _logId.ToString()
461 Записывает в request.LineCount значение lineCount
462 Записывает в request.TargetHash значение target.Hash.ToString()
463 Записывает в request.TargetLocator значение target.GetLocator().ToString()
464 Записывает в request.Complete значение complete
466 Объявляет — LogRpc.LogRpcClient clientRef = await _hordeClient.CreateGrpcClientAsync<LogRpc.LogRpcClient>(cancellationToken);
467 Операция — await clientRef.UpdateLogAsync(request, cancellationToken: cancellationToken)
```

<a id="sym-13511"></a>

## UpdateLogTailAsync

Source/Programs/Shared/EpicGames.Horde/Logs/ServerLogger.cs, строка 470 · method

```
UpdateLogTailAsync(int tailNext, ReadOnlyMemory<byte> tailData, CancellationToken cancellationToken)
```

AST · строки 470–517

```
472 Объявляет — DateTime deadline = DateTime.UtcNow.AddMinutes(2.0);
473 Защищённый блок — try
475   Объявляет — LogRpc.LogRpcClient clientRef = await _hordeClient.CreateGrpcClientAsync<LogRpc.LogRpcClient>(cancellationToken);
476   Объявляет — using AsyncDuplexStreamingCall<RpcUpdateLogTailRequest, RpcUpdateLogTailResponse> call = clientRef.UpdateLogTail(deadline: deadline, cancellationToken: cancellationToken);
479   Объявляет — RpcUpdateLogTailRequest request = new();
480   Записывает в request.LogId значение _logId.ToString()
481   Записывает в request.TailNext значение tailNext
482   Записывает в request.TailData значение UnsafeByteOperations.UnsafeWrap(tailData)
483   Операция — await call.RequestStream.WriteAsync(request, cancellationToken)
484   Вызывает _internalLogger.LogInformation("Writing log data: {LogId}, {TailNext}, {TailData} bytes", _logId, tailNext, tailData.Length)
487   Объявляет — Task<bool> moveNextAsync = call.ResponseStream.MoveNext();
489   Объявляет — Task task = await Task.WhenAny(moveNextAsync, _tailTaskStop.Task, Task.Delay(TimeSpan.FromMinutes(1.0), CancellationToken.None));
490   Если task == _tailTaskStop.Task
492     Вызывает _internalLogger.LogInformation("Cancelling long poll from client side (complete)")
496   Операция — await call.RequestStream.CompleteAsync()
499   Объявляет — RpcUpdateLogTailResponse? response = null;
500   Цикл с условием — while (await moveNextAsync)
502     Записывает в response значение call.ResponseStream.Current
503     Записывает в moveNextAsync значение call.ResponseStream.MoveNext()
505   Возвращает response?.TailNext ?? -1
507   Обработчик исключения — catch (RpcException ex) when (ex.StatusCode == StatusCode.DeadlineExceeded)
509     Вызывает _internalLogger.LogInformation(ex, "Log tail deadline exceeded, ignoring.")
510     Возвращает -1
512   Обработчик исключения — catch (Exception ex)
514     Вызывает _internalLogger.LogWarning(ex, "Exception while updating log: {Message}", ex.Message)
515     Выбрасывает исключение — throw;
```

<a id="sym-13512"></a>

## NotificationTriggerId

Source/Programs/Shared/EpicGames.Horde/Notifications/NotificationTriggerId.cs, строка 16 · method

```
NotificationTriggerId(BinaryId Id)
```

Границы Ctags · строки 16–23

```
19 Вложенное определение — public static NotificationTriggerId Parse(string text) => new(BinaryId.Parse(text));
22 Вложенное определение — public override readonly string ToString() => Id.ToString();
```

<a id="sym-13513"></a>

## UpdatePerformanceBudgetAsync

Source/Programs/Shared/EpicGames.Horde/PerformanceTrends/IPerformanceBudgetCollection.cs, строка 32 · method

```
UpdatePerformanceBudgetAsync(PerformanceBudgetId budgetId, PerformanceBudgetUpdateRequest request, CancellationToken cancellationToken)
```

Комментарий исходника

```
<summary>
Updates an existing performance budget.
</summary>
<param name="budgetId">The id of the budget to update.</param>
<param name="request">The update request containing fields to modify.</param>
<param name="cancellationToken">The cancellation token to use throughout the operation.</param>
<returns>The updated budget, if applicable; null if no updates were enacted.</returns>
<remarks>The provided owner must be the budget owner to perform the update.</remarks>
```

<a id="sym-13514"></a>

## GetPerformanceBudgetAsync

Source/Programs/Shared/EpicGames.Horde/PerformanceTrends/IPerformanceBudgetCollection.cs, строка 40 · method

```
GetPerformanceBudgetAsync(PerformanceBudgetId budgetId, CancellationToken cancellationToken)
```

Комментарий исходника

```
<summary>
Gets a single performance budget by ID.
</summary>
<param name="budgetId">The id of the budget to retrieve.</param>
<param name="cancellationToken">The cancellation token to use throughout the operation.</param>
<returns>The budget, if found.</returns>
```

<a id="sym-13515"></a>

## GetPerformanceBudgetsAsync

Source/Programs/Shared/EpicGames.Horde/PerformanceTrends/IPerformanceBudgetCollection.cs, строка 50 · method

```
GetPerformanceBudgetsAsync(string computedStream, string? testProject = null, string? platform = null, CancellationToken cancellationToken = default)
```

Комментарий исходника

```
<summary>
Gets performance budgets matching the specified criteria.
</summary>
<param name="computedStream">The computed stream to filter budgets by (e.g., stream-main (Horde semantics) or "++Stream+Main" (branch semantics)).</param>
<param name="testProject">Optional test project name filter.</param>
<param name="platform">Optional platform filter. Returns budgets that include this platform or have no platform restriction.</param>
<param name="cancellationToken">The cancellation token to use throughout the operation.</param>
<returns>A list of matching budgets.</returns>
```

<a id="sym-13516"></a>

## DeletePerformanceBudgetAsync

Source/Programs/Shared/EpicGames.Horde/PerformanceTrends/IPerformanceBudgetCollection.cs, строка 59 · method

```
DeletePerformanceBudgetAsync(PerformanceBudgetId budgetId, CancellationToken cancellationToken)
```

Комментарий исходника

```
<summary>
Deletes a performance budget.
</summary>
<param name="budgetId">The id of the budget to delete.</param>
<param name="cancellationToken">The cancellation token to use throughout the operation.</param>
<returns>True if the budget was deleted successfully, false otherwise.</returns>
<remarks>Only the owner of an owned budget can delete it. Unowned budgets can be deleted by any user.</remarks>
```

<a id="sym-13517"></a>

## PerformanceBudgetId

Source/Programs/Shared/EpicGames.Horde/PerformanceTrends/PerformanceBudgetId.cs, строка 15 · method

```
PerformanceBudgetId(BinaryId Id)
```

Границы Ctags с фрагментами · строки 15–27

```
20 Объявляет — public static PerformanceBudgetId Empty
20 Фрагмент с неоднозначным синтаксисом — { get; } = default;
23 Вложенное определение — public static PerformanceBudgetId Parse(string text) => new(BinaryId.Parse(text));
26 Вложенное определение — public override string ToString() => Id.ToString();
```

<a id="sym-13518"></a>

## MetricThresholdResponse

Source/Programs/Shared/EpicGames.Horde/PerformanceTrends/PerformanceBudgetMessages.cs, строка 217 · method

```
MetricThresholdResponse(IMetricThreshold threshold)
```

Границы Ctags · строки 217–223

```
219 Записывает в TestType значение threshold.TestType
220 Записывает в MetricName значение threshold.MetricName
221 Записывает в ThresholdValue значение threshold.ThresholdValue
222 Записывает в LargerIsWorse значение threshold.LargerIsWorse
```

<a id="sym-13519"></a>

## PerformanceBudgetResponse

Source/Programs/Shared/EpicGames.Horde/PerformanceTrends/PerformanceBudgetMessages.cs, строка 281 · method

```
PerformanceBudgetResponse(IPerformanceBudget budget)
```

Границы Ctags · строки 281–292

```
283 Записывает в Id значение budget.Id
284 Записывает в Owner значение null
285 Записывает в Name значение budget.Name
286 Записывает в Description значение budget.Description
287 Записывает в ComputedStream значение budget.ComputedStream
288 Записывает в TestProject значение budget.TestProject
289 Записывает в Platforms значение budget.Platforms?.ToList()
290 Записывает в Thresholds значение [.. budget.Thresholds.Select(t => new MetricThresholdResponse(t))]
291 Записывает в UpdateTimeUtc значение budget.UpdateTimeUtc
```

<a id="sym-13520"></a>

## PerformanceBudgetResponse

Source/Programs/Shared/EpicGames.Horde/PerformanceTrends/PerformanceBudgetMessages.cs, строка 299 · method

```
PerformanceBudgetResponse(IPerformanceBudget budget, GetThinUserInfoResponse owner)
```

Границы Ctags · строки 299–310

```
301 Записывает в Id значение budget.Id
302 Записывает в Owner значение owner
303 Записывает в Name значение budget.Name
304 Записывает в Description значение budget.Description
305 Записывает в ComputedStream значение budget.ComputedStream
306 Записывает в TestProject значение budget.TestProject
307 Записывает в Platforms значение budget.Platforms?.ToList()
308 Записывает в Thresholds значение [.. budget.Thresholds.Select(t => new MetricThresholdResponse(t))]
309 Записывает в UpdateTimeUtc значение budget.UpdateTimeUtc
```

<a id="sym-13521"></a>

## Project

Source/Programs/Shared/EpicGames.Horde/Projects/HttpProjectCollection.cs, строка 24 · method

```
Project(GetProjectResponse response)
```

Границы Ctags · строки 24–28

```
26 Записывает в _response значение response
27 Записывает в _projectStreams значение (IReadOnlyList<ProjectStream>?)response.Streams?.ConvertAll(x => new ProjectStream(x)) ?? []
```

<a id="sym-13522"></a>

## GetAsync

Source/Programs/Shared/EpicGames.Horde/Projects/HttpProjectCollection.cs, строка 51 · method

```
GetAsync(ProjectId projectId, CancellationToken cancellationToken)
```

AST · строки 51–56

```
53 Объявляет — HordeHttpClient hordeHttpClient = _hordeClient.CreateHttpClient();
54 Объявляет — GetProjectResponse? response = await hordeHttpClient.GetProjectAsync(projectId, cancellationToken);
55 Возвращает new Project(response)
```

<a id="sym-13523"></a>

## GetAllAsync

Source/Programs/Shared/EpicGames.Horde/Projects/HttpProjectCollection.cs, строка 59 · method

```
GetAllAsync(CancellationToken cancellationToken)
```

AST · строки 59–64

```
61 Объявляет — HordeHttpClient hordeHttpClient = _hordeClient.CreateHttpClient();
62 Объявляет — List<GetProjectResponse> responses = await hordeHttpClient.GetProjectsAsync(cancellationToken: cancellationToken);
63 Возвращает responses.ConvertAll(x => new Project(x))
```

<a id="sym-13524"></a>

## GetAsync

Source/Programs/Shared/EpicGames.Horde/Projects/IProjectCollection.cs, строка 20 · method

```
GetAsync(ProjectId projectId, CancellationToken cancellationToken = default)
```

Комментарий исходника

```
<summary>
Retrieve information about a specific project
</summary>
<param name="projectId">Id of the project to get information about</param>
<param name="cancellationToken">Cancellation token for the operation</param>
<returns>Information about the requested project</returns>
```

<a id="sym-13525"></a>

## GetAllAsync

Source/Programs/Shared/EpicGames.Horde/Projects/IProjectCollection.cs, строка 27 · method

```
GetAllAsync(CancellationToken cancellationToken = default)
```

Комментарий исходника

```
<summary>
Query all the projects
</summary>
<param name="cancellationToken">Cancellation token for the operation</param>
<returns>Information about all the projects</returns>
```

<a id="sym-13526"></a>

## ProjectId

Source/Programs/Shared/EpicGames.Horde/Projects/ProjectId.cs, строка 18 · method

```
ProjectId(StringId Id)
```

AST · строки 18–32

```
23 Инициализирует — : this(new StringId(id))
24 Пустое тело функции.
```

<a id="sym-13527"></a>

## GetProjectResponse

Source/Programs/Shared/EpicGames.Horde/Projects/ProjectMessages.cs, строка 47 · method

```
GetProjectResponse(ProjectId id, string name, int order)
```

Границы Ctags · строки 47–52

```
49 Записывает в Id значение id
50 Записывает в Name значение name
51 Записывает в Order значение order
```

<a id="sym-13528"></a>

## GetProjectStreamResponse

Source/Programs/Shared/EpicGames.Horde/Projects/ProjectMessages.cs, строка 74 · method

```
GetProjectStreamResponse(string id, string name)
```

Границы Ctags · строки 74–78

```
76 Записывает в Id значение id
77 Записывает в Name значение name
```

<a id="sym-13529"></a>

## GetProjectCategoryResponse

Source/Programs/Shared/EpicGames.Horde/Projects/ProjectMessages.cs, строка 120 · method

```
GetProjectCategoryResponse(string name, int row)
```

Границы Ctags · строки 120–124

```
122 Записывает в Name значение name
123 Записывает в Row значение row
```

<a id="sym-13530"></a>

## ReplicatorId

Source/Programs/Shared/EpicGames.Horde/Replicators/ReplicatorId.cs, строка 21 · method

```
ReplicatorId(StreamId StreamId, StreamReplicatorId StreamReplicatorId)
```

Границы Ctags · строки 21–56

```
26 Вложенное определение — public static ReplicatorId Parse(string text)
39 Вложенное определение — public static bool TryParse(string text, out ReplicatorId replicatorId)
55 Вложенное определение — public override string ToString() => $"{StreamId}:{StreamReplicatorId}";
```

<a id="sym-13531"></a>

## Read

Source/Programs/Shared/EpicGames.Horde/Replicators/ReplicatorId.cs, строка 61 · method

```
Read(ref Utf8JsonReader reader, Type typeToConvert, JsonSerializerOptions options)
```

AST · строки 61–62

```
62 Результат выражения — ReplicatorId.Parse(reader.GetString() ?? String.Empty)
```

<a id="sym-13532"></a>

## Write

Source/Programs/Shared/EpicGames.Horde/Replicators/ReplicatorId.cs, строка 65 · method

```
Write(Utf8JsonWriter writer, ReplicatorId value, JsonSerializerOptions options)
```

AST · строки 65–66

```
66 Результат выражения — writer.WriteStringValue(value.ToString())
```

<a id="sym-13533"></a>

## StreamReplicatorId

Source/Programs/Shared/EpicGames.Horde/Replicators/ReplicatorId.cs, строка 107 · method

```
StreamReplicatorId(StringId Id)
```

AST · строки 107–121

```
112 Инициализирует — : this(new StringId(id))
113 Пустое тело функции.
```

<a id="sym-13534"></a>

## GetAsync

Source/Programs/Shared/EpicGames.Horde/Secrets/HttpSecretCollection.cs, строка 44 · method

```
GetAsync(SecretId secretId, CancellationToken cancellationToken)
```

AST · строки 44–49

```
46 Объявляет — HordeHttpClient hordeHttpClient = _hordeClient.CreateHttpClient();
47 Объявляет — GetSecretResponse response = await hordeHttpClient.GetSecretAsync(secretId, cancellationToken);
48 Возвращает new Secret(response)
```

<a id="sym-13535"></a>

## GetAsync

Source/Programs/Shared/EpicGames.Horde/Secrets/HttpSecretCollection.cs, строка 52 · method

```
GetAsync(SecretId secretId, object config, CancellationToken cancellationToken)
```

AST · строки 52–55

```
54 Выбрасывает исключение — throw new NotImplementedException();
```

<a id="sym-13536"></a>

## ResolveAsync

Source/Programs/Shared/EpicGames.Horde/Secrets/HttpSecretCollection.cs, строка 58 · method

```
ResolveAsync(string value, CancellationToken cancellationToken = default)
```

AST · строки 58–63

```
60 Объявляет — HordeHttpClient hordeHttpClient = _hordeClient.CreateHttpClient();
61 Объявляет — GetSecretPropertyResponse response = await hordeHttpClient.ResolveSecretAsync(value, cancellationToken);
62 Возвращает new SecretProperty(response)
```

<a id="sym-13537"></a>

## GetAsync

Source/Programs/Shared/EpicGames.Horde/Secrets/ISecretCollection.cs, строка 18 · method

```
GetAsync(SecretId secretId, CancellationToken cancellationToken = default)
```

Комментарий исходника

```
<summary>
Resolve a secret to concrete values
</summary>
<param name="secretId">Identifier for the secret</param>
<param name="cancellationToken">Cancellation token for the operation</param>
```

<a id="sym-13538"></a>

## GetAsync

Source/Programs/Shared/EpicGames.Horde/Secrets/ISecretCollection.cs, строка 27 · method

```
GetAsync(SecretId secretId, object config, CancellationToken cancellationToken = default)
```

Комментарий исходника

```
<summary>
Resolve a secret to concrete values
</summary>
<param name="secretId">Identifier for the secret</param>
<param name="config">A SecretsConfig object</param>
<param name="cancellationToken">Cancellation token for the operation</param>
<remarks>The method should only be used when the config cannot be retrieved from global config object, for example when it as not initialized during a config load</remarks>
```

<a id="sym-13539"></a>

## ResolveAsync

Source/Programs/Shared/EpicGames.Horde/Secrets/ISecretCollection.cs, строка 35 · method

```
ResolveAsync(string value, CancellationToken cancellationToken = default)
```

Комментарий исходника

```
<summary>
Converts the string representation of a secret and property to a concrete value
The format of the string is 'horde:secret:secret-id.property-name'
</summary>
<param name="value">A string that contains a secret ID and property name</param>
<param name="cancellationToken">Cancellation token for the operation</param>
```

<a id="sym-13540"></a>

## SecretId

Source/Programs/Shared/EpicGames.Horde/Secrets/SecretId.cs, строка 18 · method

```
SecretId(StringId Id)
```

AST · строки 18–32

```
23 Инициализирует — : this(new StringId(id))
24 Пустое тело функции.
```

<a id="sym-13541"></a>

## GetSecretResponse

Source/Programs/Shared/EpicGames.Horde/Secrets/SecretMessages.cs, строка 45 · method

```
GetSecretResponse(SecretId id, Dictionary<string, string> data)
```

Границы Ctags · строки 45–49

```
47 Записывает в Id значение id
48 Записывает в Data значение data
```

<a id="sym-13542"></a>

## GetSecretPropertyResponse

Source/Programs/Shared/EpicGames.Horde/Secrets/SecretMessages.cs, строка 76 · method

```
GetSecretPropertyResponse(SecretId id, string name, string value)
```

Границы Ctags · строки 76–81

```
78 Записывает в Id значение id
79 Записывает в Name значение name
80 Записывает в Value значение value
```

<a id="sym-13543"></a>

## CreateNoticeRequest

Source/Programs/Shared/EpicGames.Horde/Server/Notices/NoticeMessages.cs, строка 33 · method

```
CreateNoticeRequest(string message)
```

Границы Ctags · строки 33–36

```
35 Записывает в Message значение message
```

<a id="sym-13544"></a>

## UpdateNoticeRequest

Source/Programs/Shared/EpicGames.Horde/Server/Notices/NoticeMessages.cs, строка 67 · method

```
UpdateNoticeRequest(string id)
```

Границы Ctags · строки 67–70

```
69 Записывает в Id значение id
```

<a id="sym-13545"></a>

## ServerPluginInfoResponse

Source/Programs/Shared/EpicGames.Horde/Server/ServerMessages.cs, строка 263 · method

```
ServerPluginInfoResponse(string Name, string? Description, bool Loaded, string? Version = null, string[]? UserAcls = null)
```

Комментарий исходника

```
<summary>
Information about a server plugin
</summary>
<param name="Name">Name of the plugin</param>
<param name="Description">Optional description of the plugin</param>
<param name="Loaded">Whether the plugin is loaded</param>
<param name="Version">The version of the plugin assembly</param>
<param name="UserAcls">List of ACL actions the current user has for this plugin</param>
```

<a id="sym-13546"></a>

## ServiceAccountId

Source/Programs/Shared/EpicGames.Horde/ServiceAccounts/ServiceAccountId.cs, строка 16 · method

```
ServiceAccountId(BinaryId Id)
```

Границы Ctags · строки 16–23

```
19 Вложенное определение — public static ServiceAccountId Parse(string text) => new(BinaryId.Parse(text));
22 Вложенное определение — public override string ToString() => Id.ToString();
```

<a id="sym-13547"></a>

## CreateServiceAccountRequest

Source/Programs/Shared/EpicGames.Horde/ServiceAccounts/ServiceAccountMessages.cs, строка 17 · method

```
CreateServiceAccountRequest(string Name, string Description, List<AccountClaimMessage> Claims, bool? Enabled = true)
```

Комментарий исходника

```
<summary>
Creates a new user account
</summary>
<param name="Name">Name of the account</param>
<param name="Description">Description for the account</param>
<param name="Claims">Claims for the user</param>
<param name="Enabled">Whether the account is enabled</param>
```

<a id="sym-13548"></a>

## CreateServiceAccountResponse

Source/Programs/Shared/EpicGames.Horde/ServiceAccounts/ServiceAccountMessages.cs, строка 24 · method

```
CreateServiceAccountResponse(ServiceAccountId Id, string SecretToken)
```

Комментарий исходника

```
<summary>
Response from the request to create a new user account
</summary>
<param name="Id">The created account id</param>
<param name="SecretToken">Secret used to auth with this account</param>
```

<a id="sym-13549"></a>

## UpdateServiceAccountRequest

Source/Programs/Shared/EpicGames.Horde/ServiceAccounts/ServiceAccountMessages.cs, строка 34 · method

```
UpdateServiceAccountRequest(string? Name = null, string? Description = null, List<AccountClaimMessage>? Claims = null, bool? ResetToken = null, bool? Enabled = null)
```

Комментарий исходника

```
<summary>
Update request for a user account
</summary>
<param name="Name">Name of the account</param>
<param name="Description">Description for the account</param>
<param name="Claims">Claims for the user</param>
<param name="ResetToken">Request that the token get reset</param>
<param name="Enabled">Whether the account is enabled</param>
```

<a id="sym-13550"></a>

## UpdateServiceAccountResponse

Source/Programs/Shared/EpicGames.Horde/ServiceAccounts/ServiceAccountMessages.cs, строка 39 · method

```
UpdateServiceAccountResponse(string? NewSecretToken = null)
```

Комментарий исходника

```
<summary>
Response from updating a user account
</summary>
```

<a id="sym-13551"></a>

## GetServiceAccountResponse

Source/Programs/Shared/EpicGames.Horde/ServiceAccounts/ServiceAccountMessages.cs, строка 48 · method

```
GetServiceAccountResponse(ServiceAccountId Id, List<AccountClaimMessage> Claims, string Description, bool Enabled)
```

Комментарий исходника

```
<summary>
Creates a new user account
</summary>
<param name="Id">Id of the account</param>
<param name="Claims">Claims for the user</param>
<param name="Description">Description for the account</param>
<param name="Enabled">Whether the account is enabled</param>
```

<a id="sym-13552"></a>

## FileStorageBackend

Source/Programs/Shared/EpicGames.Horde/Storage/Backends/FileStorageBackend.cs, строка 31 · method

```
FileStorageBackend(FileObjectStore objectStore, ILogger logger)
```

Границы Ctags · строки 31–36

```
33 Записывает в _rootDir значение objectStore.BaseDir
34 Записывает в _objectStore значение objectStore
35 Записывает в _logger значение logger
```

<a id="sym-13553"></a>

## FileStorageBackend

Source/Programs/Shared/EpicGames.Horde/Storage/Backends/FileStorageBackend.cs, строка 41 · method

```
FileStorageBackend(DirectoryReference rootDir, MemoryMappedFileCache memoryMappedFileCache, ILogger logger)
```

Границы Ctags · строки 41–44

```
43 Пустое тело функции.
```

<a id="sym-13554"></a>

## OpenBlobAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Backends/FileStorageBackend.cs, строка 54 · method

```
OpenBlobAsync(BlobLocator locator, int offset, int? length, CancellationToken cancellationToken)
```

AST · строки 54–55

```
55 Результат выражения — _objectStore.OpenAsync(GetBlobFile(locator), offset, length, cancellationToken)
```

<a id="sym-13555"></a>

## Read

Source/Programs/Shared/EpicGames.Horde/Storage/Backends/FileStorageBackend.cs, строка 64 · method

```
Read(BlobLocator locator, int offset, int? length)
```

AST · строки 64–65

```
65 Результат выражения — _objectStore.Read(GetBlobFile(locator), offset, length)
```

<a id="sym-13556"></a>

## ReadBlobAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Backends/FileStorageBackend.cs, строка 68 · method

```
ReadBlobAsync(BlobLocator locator, int offset, int? length, CancellationToken cancellationToken = default)
```

AST · строки 68–69

```
69 Результат выражения — _objectStore.ReadAsync(GetBlobFile(locator), offset, length, cancellationToken)
```

<a id="sym-13557"></a>

## WriteBlobAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Backends/FileStorageBackend.cs, строка 72 · method

```
WriteBlobAsync(BlobLocator locator, Stream stream, IReadOnlyCollection<BlobLocator>? imports, CancellationToken cancellationToken = default)
```

AST · строки 72–73

```
73 Результат выражения — _objectStore.WriteAsync(GetBlobFile(locator), stream, cancellationToken)
```

<a id="sym-13558"></a>

## WriteBlobAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Backends/FileStorageBackend.cs, строка 76 · method

```
WriteBlobAsync(Stream stream, IReadOnlyCollection<BlobLocator>? imports, string? prefix = null, CancellationToken cancellationToken = default)
```

AST · строки 76–81

```
78 Объявляет — BlobLocator locator = StorageHelpers.CreateUniqueLocator(prefix);
79 Операция — await WriteBlobAsync(locator, stream, imports, cancellationToken)
80 Возвращает locator
```

<a id="sym-13559"></a>

## TryGetBlobReadRedirectAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Backends/FileStorageBackend.cs, строка 84 · method

```
TryGetBlobReadRedirectAsync(BlobLocator path, CancellationToken cancellationToken = default)
```

AST · строки 84–85

```
85 Результат выражения — default
```

<a id="sym-13560"></a>

## TryGetBlobWriteRedirectAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Backends/FileStorageBackend.cs, строка 88 · method

```
TryGetBlobWriteRedirectAsync(BlobLocator path, IReadOnlyCollection<BlobLocator>? imports = null, CancellationToken cancellationToken = default)
```

AST · строки 88–89

```
89 Результат выражения — default
```

<a id="sym-13561"></a>

## ReadRefAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Backends/FileStorageBackend.cs, строка 100 · method

```
ReadRefAsync(FileReference file)
```

AST · строки 100–104

```
102 Объявляет — string text = await FileReference.ReadAllTextAsync(file);
103 Возвращает new BlobLocator(text)
```

<a id="sym-13562"></a>

## EnumerateRefs

Source/Programs/Shared/EpicGames.Horde/Storage/Backends/FileStorageBackend.cs, строка 112 · method

```
EnumerateRefs(DirectoryReference rootDir)
```

AST · строки 112–119

```
114 Перебор — foreach (FileReference refFile in DirectoryReference.EnumerateFiles(rootDir, "*.ref", SearchOption.AllDirectories))
116   Объявляет — string name = Path.GetFileNameWithoutExtension(refFile.MakeRelativeTo(rootDir)).Replace(Path.DirectorySeparatorChar, '/');
117   Передаёт управление итератору — yield return new RefName(name);
```

<a id="sym-13563"></a>

## AddAliasAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Backends/FileStorageBackend.cs, строка 124 · method

```
AddAliasAsync(string name, BlobLocator locator, int rank = 0, ReadOnlyMemory<byte> data = default, CancellationToken cancellationToken = default)
```

AST · строки 124–125

```
125 Результат выражения — throw new NotSupportedException("File storage backend does not currently support aliases.")
```

<a id="sym-13564"></a>

## RemoveAliasAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Backends/FileStorageBackend.cs, строка 128 · method

```
RemoveAliasAsync(string name, BlobLocator locator, CancellationToken cancellationToken = default)
```

AST · строки 128–129

```
129 Результат выражения — throw new NotSupportedException("File storage backend does not currently support aliases.")
```

<a id="sym-13565"></a>

## FindAliasesAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Backends/FileStorageBackend.cs, строка 132 · method

```
FindAliasesAsync(string alias, int? maxResults = null, CancellationToken cancellationToken = default)
```

AST · строки 132–133

```
133 Результат выражения — throw new NotSupportedException("File storage backend does not currently support aliases.")
```

<a id="sym-13566"></a>

## DeleteRef

Source/Programs/Shared/EpicGames.Horde/Storage/Backends/FileStorageBackend.cs, строка 140 · method

```
DeleteRef(RefName name)
```

AST · строки 140–143

```
142 Вызывает FileReference.Delete(GetRefFile(name))
```

<a id="sym-13567"></a>

## TryReadRefAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Backends/FileStorageBackend.cs, строка 146 · method

```
TryReadRefAsync(RefName name, RefCacheTime cacheTime = default, CancellationToken cancellationToken = default)
```

AST · строки 146–161

```
148 Объявляет — FileReference file = GetRefFile(name);
149 Если !FileReference.Exists(file)
151   Возвращает null
154 Вызывает _logger.LogInformation("Reading {File}", file)
155 Объявляет — string[] lines = await FileReference.ReadAllLinesAsync(file, cancellationToken);
157 Объявляет — IoHash hash = IoHash.Parse(lines[0].Trim());
158 Объявляет — BlobLocator locator = new(lines[1].Trim());
160 Возвращает new HashedBlobRefValue(hash, locator)
```

<a id="sym-13568"></a>

## WriteRefAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Backends/FileStorageBackend.cs, строка 164 · method

```
WriteRefAsync(RefName name, HashedBlobRefValue value, CancellationToken cancellationToken = default)
```

AST · строки 164–183

```
166 Объявляет — FileReference file = GetRefFile(name);
167 Вызывает DirectoryReference.CreateDirectory(file.Directory)
168 Вызывает _logger.LogInformation("Writing {File}", file)
170 Цикл — for (int attempt = 0; ; attempt++)
172   Защищённый блок — try
174     Операция — await FileReference.WriteAllTextAsync(file, $"{value.Hash}\n{value.Locator}\n", cancellationToken)
175     Выходит из ближайшего цикла или switch — break;
177     Обработчик исключения — catch (IOException ex) when (attempt < 3)
179       Вызывает _logger.LogDebug(ex, "Unable to write to {File}; retrying...", file)
180       Операция — await Task.Delay(100 * attempt, cancellationToken)
```

<a id="sym-13569"></a>

## UpdateMetadataAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Backends/FileStorageBackend.cs, строка 188 · method

```
UpdateMetadataAsync(UpdateMetadataRequest request, CancellationToken cancellationToken = default)
```

AST · строки 188–206

```
190 Перебор — foreach (AddAliasRequest addAlias in request.AddAliases)
192   Операция — await AddAliasAsync(addAlias.Name, addAlias.Target, addAlias.Rank, addAlias.Data, cancellationToken)
194 Перебор — foreach (RemoveAliasRequest removeAlias in request.RemoveAliases)
196   Операция — await RemoveAliasAsync(removeAlias.Name, removeAlias.Target, cancellationToken)
198 Перебор — foreach (AddRefRequest addRef in request.AddRefs)
200   Операция — await WriteRefAsync(addRef.RefName, new HashedBlobRefValue(addRef.Hash, addRef.Target), cancellationToken)
202 Перебор — foreach (RemoveRefRequest removeRef in request.RemoveRefs)
204   Вызывает DeleteRef(removeRef.RefName)
```

<a id="sym-13570"></a>

## ResponseOwningStream

Source/Programs/Shared/EpicGames.Horde/Storage/Backends/HttpStorageBackend.cs, строка 37 · method

```
ResponseOwningStream(HttpResponseMessage response, Stream inner)
```

Границы Ctags с фрагментами · строки 37–83

```
39 Объявляет — public override bool CanRead => inner.CanRead;
40 Объявляет — public override bool CanSeek => inner.CanSeek;
41 Объявляет — public override bool CanWrite => inner.CanWrite;
42 Объявляет — public override long Length => inner.Length;
43 Объявляет — public override long Position
43 Операция — get => inner.Position
43 Фрагмент с неоднозначным синтаксисом — set => inner.Position = value
43 Операция — ;
45 Вложенное определение — public override int Read(byte[] buffer, int offset, int count) => inner.Read(buffer, offset, count);
46 Вложенное определение — public override Task<int> ReadAsync(byte[] buffer, int offset, int count, CancellationToken cancellationToken) => inner.ReadAsync(buffer, offset, count, cancellationToken);
47 Вложенное определение — public override ValueTask<int> ReadAsync(Memory<byte> buffer, CancellationToken cancellationToken = default) => inner.ReadAsync(buffer, cancellationToken);
48 Вложенное определение — public override long Seek(long offset, SeekOrigin origin) => inner.Seek(offset, origin);
49 Вложенное определение — public override void SetLength(long value) => inner.SetLength(value);
50 Вложенное определение — public override void Write(byte[] buffer, int offset, int count) => inner.Write(buffer, offset, count);
51 Вложенное определение — public override void Flush() => inner.Flush();
52 Вложенное определение — public override Task FlushAsync(CancellationToken cancellationToken) => inner.FlushAsync(cancellationToken);
53 Вложенное определение — public override Task CopyToAsync(Stream destination, int bufferSize, CancellationToken cancellationToken) => inner.CopyToAsync(destination, bufferSize, cancellationToken);
55 Вложенное определение — protected override void Dispose(bool disposing)
71 Вложенное определение — public override async ValueTask DisposeAsync()
```

<a id="sym-13571"></a>

## HttpStorageBackend

Source/Programs/Shared/EpicGames.Horde/Storage/Backends/HttpStorageBackend.cs, строка 102 · method

```
HttpStorageBackend(string basePath, Func<HttpClient> createClient, Func<HttpClient> createUploadRedirectClient, ILogger logger)
```

Границы Ctags · строки 102–108

```
104 Записывает в _basePath значение basePath.TrimEnd('/')
105 Записывает в _createClient значение createClient
106 Записывает в _createUploadRedirectClient значение createUploadRedirectClient
107 Записывает в _logger значение logger
```

<a id="sym-13572"></a>

## OpenBlobAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Backends/HttpStorageBackend.cs, строка 113 · method

```
OpenBlobAsync(BlobLocator locator, int offset, int? length, CancellationToken cancellationToken = default)
```

AST · строки 113–197

```
115 Объявляет — Stopwatch blobTimer = Stopwatch.StartNew();
116 Защищённый блок — try
118   Под блокировкой — lock (_readTime)
120     Если ++_numActive == 1
122       Вызывает _readTime.Start()
126   Если offset == 0 && length == null
128     Вызывает _logger.LogDebug("Reading {Locator}", locator)
130   Иначе
130     Если length == null
132       Вызывает _logger.LogDebug("Reading {Locator} ({Offset}..)", locator, offset)
135     Иначе
136       Вызывает _logger.LogDebug("Reading {Locator} ({Offset}+{Length})", locator, offset, length)
139   Если length.HasValue && length.Value == 0
141     Возвращает new MemoryStream([])
144   Объявляет — HttpClient httpClient = _createClient();
145   Защищённый блок — try
147     Объявляет — IAsyncPolicy<HttpResponseMessage> retryPolicy = HordeHttpMessageHandler.CreateDefaultTransientErrorPolicy();
149     Объявляет — HttpResponseMessage response = await retryPolicy.ExecuteAsync(async () => { using (HttpRequestMessage request = new(HttpMethod.Get, $"{_basePath}/blobs/{locator}")) { if (offset != 0 || length != null) { request.Headers.Range = new RangeHeaderValue(offset, (length == null) ? null : (offset + (length - 1))); } HttpResponseMessage requestResponse = await httpClient.SendAsync(request, cancellationToken); return requestResponse; } });
164     Операция — await EnsureSuccessAsync(response, cancellationToken)
166     Объявляет — Stream stream = await response.Content.ReadAsStreamAsync(cancellationToken);
168     Защищённый блок — try
170       Вызывает Interlocked.Add(ref _numBytes, response.Content.Headers.ContentLength ?? stream.Length)
172       Обработчик исключения — catch
178     Возвращает new ResponseOwningStream(response, stream)
180     Обработчик исключения — catch
182       Вызывает httpClient.Dispose()
183       Выбрасывает исключение — throw;
186 finally
188   Под блокировкой — lock (_readTime)
190     Обновляет _sequentialReadTime операцией += с blobTimer.Elapsed
191     Если --_numActive == 0
193       Вызывает _readTime.Stop()
```

<a id="sym-13573"></a>

## ReadBlobAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Backends/HttpStorageBackend.cs, строка 200 · method

```
ReadBlobAsync(BlobLocator locator, int offset, int? length, CancellationToken cancellationToken = default)
```

AST · строки 200–207

```
202 Область использования — using (Stream stream = await OpenBlobAsync(locator, offset, length, cancellationToken))
204   Объявляет — byte[] data = await stream.ReadAllBytesAsync(cancellationToken);
205   Возвращает ReadOnlyMemoryOwner.Create(data)
```

<a id="sym-13574"></a>

## WriteBlobAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Backends/HttpStorageBackend.cs, строка 210 · method

```
WriteBlobAsync(BlobLocator locator, Stream stream, IReadOnlyCollection<BlobLocator>? imports, CancellationToken cancellationToken = default)
```

AST · строки 210–211

```
211 Результат выражения — WriteBlobAsync(locator, stream, imports, null, cancellationToken)
```

<a id="sym-13575"></a>

## WriteBlobAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Backends/HttpStorageBackend.cs, строка 214 · method

```
WriteBlobAsync(Stream stream, IReadOnlyCollection<BlobLocator>? imports, string? prefix = null, CancellationToken cancellationToken = default)
```

AST · строки 214–215

```
215 Результат выражения — WriteBlobAsync(null, stream, imports, prefix, cancellationToken)
```

<a id="sym-13576"></a>

## TryGetBlobReadRedirectAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Backends/HttpStorageBackend.cs, строка 321 · method

```
TryGetBlobReadRedirectAsync(BlobLocator locator, CancellationToken cancellationToken = default)
```

AST · строки 321–325

```
324 Возвращает default
```

<a id="sym-13577"></a>

## TryGetBlobWriteRedirectAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Backends/HttpStorageBackend.cs, строка 328 · method

```
TryGetBlobWriteRedirectAsync(BlobLocator locator, IReadOnlyCollection<BlobLocator> imports, CancellationToken cancellationToken = default)
```

AST · строки 328–339

```
330 Если _supportsUploadRedirects
332   Объявляет — WriteBlobResponse redirectResponse = await SendWriteRequestAsync(locator, null, imports, null, cancellationToken);
333   Если redirectResponse.UploadUrl != null
335     Возвращает redirectResponse.UploadUrl
338 Возвращает null
```

<a id="sym-13578"></a>

## FindAliasesAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Backends/HttpStorageBackend.cs, строка 360 · method

```
FindAliasesAsync(string alias, int? maxResults = null, CancellationToken cancellationToken = default)
```

AST · строки 360–390

```
362 Вызывает _logger.LogDebug("Finding nodes with alias {Alias}", alias)
363 Область использования — using (HttpClient httpClient = _createClient())
365   Объявляет — string queryPath = $"{_basePath}/nodes?alias={HttpUtility.UrlEncode(alias.ToString())}";
366   Если maxResults != null
368     Обновляет queryPath операцией += с $"&maxResults={maxResults.Value}"
371   Область использования — using (HttpRequestMessage request = new(HttpMethod.Get, queryPath))
373     Область использования — using (HttpResponseMessage response = await httpClient.SendAsync(request, cancellationToken))
375       Операция — await EnsureSuccessAsync(response, cancellationToken)
377       Объявляет — FindNodesResponse? message = await response.Content.ReadFromJsonAsync<FindNodesResponse>(cancellationToken: cancellationToken);
379       Объявляет — BlobAliasLocator[] aliases = new BlobAliasLocator[message!.Nodes.Count];
380       Цикл — for (int idx = 0; idx < message.Nodes.Count; idx++)
382         Объявляет — FindNodeResponse node = message.Nodes[idx];
383         Записывает в aliases[idx] значение new BlobAliasLocator(node.Blob, node.Rank, node.Data)
386       Возвращает aliases
```

<a id="sym-13579"></a>

## TryReadRefAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Backends/HttpStorageBackend.cs, строка 397 · method

```
TryReadRefAsync(RefName name, RefCacheTime cacheTime = default, CancellationToken cancellationToken = default)
```

AST · строки 397–432

```
399 Область использования — using (HttpClient httpClient = _createClient())
401   Область использования — using (HttpRequestMessage request = new(HttpMethod.Get, $"{_basePath}/refs/{name}"))
403     Если cacheTime.IsSet()
405       Записывает в request.Headers.CacheControl значение new CacheControlHeaderValue { MaxAge = cacheTime.MaxAge }
408     Область использования — using (HttpResponseMessage response = await httpClient.SendAsync(request, cancellationToken))
410       Если response.StatusCode == HttpStatusCode.NotFound
412         Вызывает _logger.LogDebug("Read ref {RefName} -> None", name)
413         Возвращает null
415       Иначе
415         Если !response.IsSuccessStatusCode
417           Вызывает _logger.LogError("Unable to read ref {RefName} (status: {StatusCode}, body: {Body})", name, response.StatusCode, await response.Content.ReadAsStringAsync(cancellationToken))
418           Выбрасывает исключение — throw new StorageException($"Unable to read ref '{name}'");
421         Иначе
422           Операция — await EnsureSuccessAsync(response, cancellationToken)
424           Объявляет — ReadRefResponse? data = await response.Content.ReadFromJsonAsync<ReadRefResponse>(cancellationToken: cancellationToken);
425           Вызывает _logger.LogDebug("Read ref {RefName} -> {Hash} / {Locator}", name, data!.Hash, data!.Target)
427           Возвращает new HashedBlobRefValue(data.Hash, data.Target)
```

<a id="sym-13580"></a>

## UpdateMetadataAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Backends/HttpStorageBackend.cs, строка 437 · method

```
UpdateMetadataAsync(UpdateMetadataRequest request, CancellationToken cancellationToken = default)
```

AST · строки 437–454

```
439 Перебор — foreach (AddRefRequest addRef in request.AddRefs)
441   Вызывает _logger.LogDebug("Writing ref {RefName} -> {Hash} / {Locator}", addRef.RefName, addRef.Hash, addRef.Target)
443 Перебор — foreach (RemoveRefRequest removeRef in request.RemoveRefs)
445   Вызывает _logger.LogDebug("Deleting ref {RefName}", removeRef.RefName)
448 Область использования — using (HttpClient httpClient = _createClient())
450   Объявляет — IAsyncPolicy<HttpResponseMessage> retryPolicy = HordeHttpMessageHandler.CreateDefaultTransientErrorPolicy();
451   Объявляет — using HttpResponseMessage response = await retryPolicy.ExecuteAsync(() => httpClient.PostAsJsonAsync($"{_basePath}", request, cancellationToken: cancellationToken));
452   Операция — await EnsureSuccessAsync(response, cancellationToken)
```

<a id="sym-13581"></a>

## GetStats

Source/Programs/Shared/EpicGames.Horde/Storage/Backends/HttpStorageBackend.cs, строка 457 · method

```
GetStats(StorageStats stats)
```

AST · строки 457–466

```
459 Вызывает stats.Add("backend.http.wall_time_secs", (long)_readTime.Elapsed.TotalSeconds)
460 Вызывает stats.Add("backend.http.num_bytes", _numBytes)
461 Если _readTime.Elapsed > TimeSpan.Zero
463   Вызывает stats.Add("backend.http.speed_mb_sec", (long)(_numBytes / (1024.0 * 1024.0 * _readTime.Elapsed.TotalSeconds)))
464   Вызывает stats.Add("backend.http.concurrency_ratio", (long)(_sequentialReadTime.TotalSeconds * 100.0 / _readTime.Elapsed.TotalSeconds))
```

<a id="sym-13582"></a>

## EnsureSuccessAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Backends/HttpStorageBackend.cs, строка 468 · method

```
EnsureSuccessAsync(HttpResponseMessage message, CancellationToken cancellationToken)
```

AST · строки 468–476

```
470 Если !message.IsSuccessStatusCode
472   Объявляет — string response = await message.Content.ReadAsStringAsync(cancellationToken);
473   Вызывает _logger.LogError("Http response {StatusCode} (Content: {Response})", message.StatusCode, response)
474   Выбрасывает исключение — throw new StorageException($"Http response {message.StatusCode} (Content: {response})");
```

<a id="sym-13583"></a>

## HttpStorageBackendFactory

Source/Programs/Shared/EpicGames.Horde/Storage/Backends/HttpStorageBackend.cs, строка 491 · method

```
HttpStorageBackendFactory(IHttpClientFactory httpClientFactory, StorageBackendCache backendCache, ILogger<HttpStorageBackend> backendLogger)
```

Границы Ctags · строки 491–496

```
493 Записывает в _httpClientFactory значение httpClientFactory
494 Записывает в _backendCache значение backendCache
495 Записывает в _backendLogger значение backendLogger
```

<a id="sym-13584"></a>

## CreateBackend

Source/Programs/Shared/EpicGames.Horde/Storage/Backends/HttpStorageBackend.cs, строка 504 · method

```
CreateBackend(string basePath, string? accessToken = null, bool withBackendCache = true)
```

AST · строки 504–525

```
506 Вложенное определение — HttpClient CreateClient()
516 Вложенное определение — HttpClient CreateUploadRedirectClient() => _httpClientFactory.CreateClient(HordeHttpClient.UploadRedirectHttpClientName);
518 Объявляет — IStorageBackend backend = new HttpStorageBackend(basePath, CreateClient, CreateUploadRedirectClient, _backendLogger);
519 Если _backendCache != null && withBackendCache
521   Записывает в backend значение _backendCache.CreateWrapper(basePath, backend)
524 Возвращает backend
```

<a id="sym-13585"></a>

## CreateBackend

Source/Programs/Shared/EpicGames.Horde/Storage/Backends/HttpStorageBackend.cs, строка 533 · method

```
CreateBackend(NamespaceId namespaceId, string? accessToken = null, bool withBackendCache = true)
```

AST · строки 533–533

```
533 Результат выражения — CreateBackend($"api/v1/storage/{namespaceId}", accessToken, withBackendCache)
```

<a id="sym-13586"></a>

## WriteBlobResponse

Source/Programs/Shared/EpicGames.Horde/Storage/Backends/JupiterStorageBackend.cs, строка 51 · method

```
WriteBlobResponse(string Identifier)
```

Явное объявление · строки 51–51

```
51 Первичный конструктор типа WriteBlobResponse. При создании экземпляра передаются параметры (string Identifier). Вид объявления — record_declaration.
```

<a id="sym-13587"></a>

## JupiterStorageBackend

Source/Programs/Shared/EpicGames.Horde/Storage/Backends/JupiterStorageBackend.cs, строка 64 · method

```
JupiterStorageBackend(NamespaceId namespaceId, string bucketId, Func<HttpClient> createClient, ILogger logger)
```

Границы Ctags · строки 64–70

```
66 Записывает в _namespaceId значение namespaceId
67 Записывает в _bucketId значение bucketId
68 Записывает в _createClient значение createClient
69 Записывает в _logger значение logger
```

<a id="sym-13588"></a>

## TryGetBinaryAttachment

Source/Programs/Shared/EpicGames.Horde/Storage/Backends/JupiterStorageBackend.cs, строка 72 · method

```
TryGetBinaryAttachment(Utf8String path, out CbBinaryAttachment attachment)
```

AST · строки 72–85

```
74 Объявляет — IoHash hash;
75 Если path.EndsWith(BinaryExtension) && IoHash.TryParse(path.Substring(0, path.Length - BinaryExtension.Length), out hash)
77   Записывает в attachment значение new CbBinaryAttachment(hash)
78   Возвращает true
81 Иначе
82   Записывает в attachment значение default
83   Возвращает false
```

<a id="sym-13589"></a>

## TryGetObjectAttachment

Source/Programs/Shared/EpicGames.Horde/Storage/Backends/JupiterStorageBackend.cs, строка 87 · method

```
TryGetObjectAttachment(Utf8String path, out CbObjectAttachment attachment)
```

AST · строки 87–100

```
89 Объявляет — IoHash hash;
90 Если path.EndsWith(ObjectExtension) && IoHash.TryParse(path.Substring(0, path.Length - ObjectExtension.Length), out hash)
92   Записывает в attachment значение new CbObjectAttachment(hash)
93   Возвращает true
96 Иначе
97   Записывает в attachment значение default
98   Возвращает false
```

<a id="sym-13590"></a>

## OpenBlobAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Backends/JupiterStorageBackend.cs, строка 105 · method

```
OpenBlobAsync(BlobLocator locator, int offset, int? length, CancellationToken cancellationToken = default)
```

AST · строки 105–109

```
107 Объявляет — ReadOnlyMemory<byte> data = await ReadBlobDataAsync(locator, offset, length, cancellationToken);
108 Возвращает new ReadOnlyMemoryStream(data)
```

<a id="sym-13591"></a>

## ReadBlobAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Backends/JupiterStorageBackend.cs, строка 112 · method

```
ReadBlobAsync(BlobLocator locator, int offset, int? length, CancellationToken cancellationToken = default)
```

AST · строки 112–116

```
114 Объявляет — ReadOnlyMemory<byte> data = await ReadBlobDataAsync(locator, offset, length, cancellationToken);
115 Возвращает ReadOnlyMemoryOwner.Create(data)
```

<a id="sym-13592"></a>

## ReadBlobDataAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Backends/JupiterStorageBackend.cs, строка 118 · method

```
ReadBlobDataAsync(BlobLocator locator, int offset, int? length, CancellationToken cancellationToken = default)
```

AST · строки 118–162

```
120 Если offset == 0 && length == null
122   Вызывает _logger.LogDebug("Reading {Locator}", locator)
124 Иначе
124   Если length == null
126     Вызывает _logger.LogDebug("Reading {Locator} ({Offset}..)", locator, offset)
129   Иначе
130     Вызывает _logger.LogDebug("Reading {Locator} ({Offset}+{Length})", locator, offset, length)
133 Объявляет — ReadOnlyMemory<byte> data = ReadOnlyMemory<byte>.Empty;
134 Если !length.HasValue || length.Value > 0
136   Если TryGetBinaryAttachment(locator.Path, out CbBinaryAttachment binaryAttachment)
138     Объявляет — byte[] encodedData = await ReadEncodedBlobDataAsync(binaryAttachment.Hash, cancellationToken);
139     Записывает в data значение encodedData
141   Иначе
141     Если TryGetObjectAttachment(locator.Path, out CbObjectAttachment objectAttachment)
143       Объявляет — byte[] encodedData = await ReadEncodedBlobDataAsync(objectAttachment.Hash, cancellationToken);
144       Записывает в data значение UnwrapDataFromCbObject(encodedData)
147     Иначе
148       Выбрасывает исключение — throw new InvalidOperationException($"Locator is not a valid form for Jupiter ({locator})");
152 Если offset > 0
154   Записывает в data значение data.Slice(offset)
156 Если length.HasValue
158   Записывает в data значение data.Slice(0, length.Value)
161 Возвращает data
```

<a id="sym-13593"></a>

## UnwrapDataFromCbObject

Source/Programs/Shared/EpicGames.Horde/Storage/Backends/JupiterStorageBackend.cs, строка 165 · method

```
UnwrapDataFromCbObject(ReadOnlyMemory<byte> encodedData)
```

AST · строки 165–169

```
167 Объявляет — CbObject obj = new(encodedData);
168 Возвращает obj[ObjectFieldNames.Data].AsBinary()
```

<a id="sym-13594"></a>

## ReadEncodedBlobDataAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Backends/JupiterStorageBackend.cs, строка 172 · method

```
ReadEncodedBlobDataAsync(IoHash hash, CancellationToken cancellationToken = default)
```

AST · строки 172–185

```
174 Область использования — using (HttpClient httpClient = _createClient())
176   Область использования — using (HttpRequestMessage request = new(HttpMethod.Get, $"api/v1/blobs/{_namespaceId}/{hash}"))
178     Объявляет — HttpResponseMessage response = await httpClient.SendAsync(request, cancellationToken);
179     Операция — await EnsureSuccessAsync(response, cancellationToken)
181     Объявляет — byte[] data = await response.Content.ReadAsByteArrayAsync(cancellationToken);
182     Возвращает data
```

<a id="sym-13595"></a>

## WriteBlobAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Backends/JupiterStorageBackend.cs, строка 188 · method

```
WriteBlobAsync(BlobLocator locator, Stream stream, IReadOnlyCollection<BlobLocator>? imports, CancellationToken cancellationToken = default)
```

AST · строки 188–195

```
190 Объявляет — BlobLocator result = await WriteBlobAsync(stream, imports, null, cancellationToken);
191 Если locator != result
193   Выбрасывает исключение — throw new InvalidOperationException("Incorrect locator passed to Jupiter backend for upload.");
```

<a id="sym-13596"></a>

## CreateCbObject

Source/Programs/Shared/EpicGames.Horde/Storage/Backends/JupiterStorageBackend.cs, строка 197 · method

```
CreateCbObject(byte[] payload, IReadOnlyCollection<BlobLocator> imports)
```

AST · строки 197–244

```
199 Объявляет — CbWriter writer = new();
200 Вызывает writer.BeginObject()
201 Вызывает writer.WriteBinaryArray(ObjectFieldNames.Data, payload)
203 Объявляет — List<CbBinaryAttachment> binaryAttachments = [];
204 Объявляет — List<CbObjectAttachment> objectAttachments = [];
205 Перебор — foreach (BlobLocator import in imports)
207   Если TryGetBinaryAttachment(import.Path, out CbBinaryAttachment binaryAttachment)
209     Вызывает binaryAttachments.Add(binaryAttachment)
211   Иначе
211     Если TryGetObjectAttachment(import.Path, out CbObjectAttachment objectAttachment)
213       Вызывает objectAttachments.Add(objectAttachment)
216     Иначе
217       Выбрасывает исключение — throw new InvalidOperationException("Cannot reference objects that are not in Jupiter store.");
221 Если binaryAttachments.Count > 0
223   Вызывает writer.BeginArray(ObjectFieldNames.BinaryAttachments)
224   Перебор — foreach (CbBinaryAttachment binaryAttachment in binaryAttachments)
226     Вызывает writer.WriteBinaryAttachmentValue(binaryAttachment)
228   Вызывает writer.EndArray()
231 Если objectAttachments.Count > 0
233   Вызывает writer.BeginArray(ObjectFieldNames.ObjectAttachments)
234   Перебор — foreach (CbObjectAttachment objectAttachment in objectAttachments)
236     Вызывает writer.WriteObjectAttachmentValue(objectAttachment)
238   Вызывает writer.EndArray()
241 Вызывает writer.EndObject()
243 Возвращает writer.ToByteArray()
```

<a id="sym-13597"></a>

## WriteBlobAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Backends/JupiterStorageBackend.cs, строка 247 · method

```
WriteBlobAsync(Stream stream, IReadOnlyCollection<BlobLocator>? imports, string? prefix = null, CancellationToken cancellationToken = default)
```

AST · строки 247–286

```
250 Объявляет — byte[] data = await stream.ReadAllBytesAsync(cancellationToken);
253 Объявляет — Utf8String extension = BinaryExtension;
254 Если imports != null && imports.Count > 0
256   Записывает в data значение CreateCbObject(data, imports)
257   Записывает в extension значение ObjectExtension
261 Область использования — using (HttpClient httpClient = _createClient())
263   Объявляет — using ByteArrayContent content = new(data);
264   Записывает в content.Headers.ContentType значение new MediaTypeHeaderValue(MediaTypeNames.Application.Octet)
266   Область использования — using (HttpRequestMessage request = new(HttpMethod.Post, $"api/v1/blobs/{_namespaceId}"))
268     Записывает в request.Content значение content
270     Область использования — using (HttpResponseMessage response = await httpClient.SendAsync(request, cancellationToken))
272       Если !response.IsSuccessStatusCode
274         Объявляет — string responseText = await response.Content.ReadAsStringAsync(cancellationToken);
275         Выбрасывает исключение — throw new StorageException($"Upload to {request.RequestUri} failed ({response.StatusCode}). Response: {responseText}");
278       Объявляет — WriteBlobResponse responseBody = await response.Content.ReadFromJsonAsync<WriteBlobResponse>(cancellationToken: cancellationToken) ?? throw new InvalidDataException("Expected non-null response");
281       Вызывает _logger.LogDebug("Written blob {BlobId}", responseBody.Identifier)
282       Возвращает new BlobLocator(responseBody.Identifier + extension)
```

<a id="sym-13598"></a>

## TryGetBlobReadRedirectAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Backends/JupiterStorageBackend.cs, строка 289 · method

```
TryGetBlobReadRedirectAsync(BlobLocator locator, CancellationToken cancellationToken = default)
```

AST · строки 289–290

```
290 Результат выражения — default
```

<a id="sym-13599"></a>

## TryGetBlobWriteRedirectAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Backends/JupiterStorageBackend.cs, строка 293 · method

```
TryGetBlobWriteRedirectAsync(BlobLocator locator, IReadOnlyCollection<BlobLocator> imports, CancellationToken cancellationToken = default)
```

AST · строки 293–294

```
294 Результат выражения — default
```

<a id="sym-13600"></a>

## AddAliasAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Backends/JupiterStorageBackend.cs, строка 305 · method

```
AddAliasAsync(string name, BlobLocator target, int rank = 0, ReadOnlyMemory<byte> data = default, CancellationToken cancellationToken = default)
```

AST · строки 305–306

```
306 Результат выражения — throw new NotSupportedException("Aliases are not currently supported for the Jupiter backend.")
```

<a id="sym-13601"></a>

## RemoveAliasAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Backends/JupiterStorageBackend.cs, строка 309 · method

```
RemoveAliasAsync(string name, BlobLocator target, CancellationToken cancellationToken = default)
```

AST · строки 309–310

```
310 Результат выражения — throw new NotSupportedException("Aliases are not currently supported for the Jupiter backend.")
```

<a id="sym-13602"></a>

## FindAliasesAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Backends/JupiterStorageBackend.cs, строка 313 · method

```
FindAliasesAsync(string alias, int? maxResults = null, CancellationToken cancellationToken = default)
```

AST · строки 313–314

```
314 Результат выражения — throw new NotSupportedException("Aliases are not currently supported for the Jupiter backend.")
```

<a id="sym-13603"></a>

## DeleteRefAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Backends/JupiterStorageBackend.cs, строка 321 · method

```
DeleteRefAsync(RefName name, CancellationToken cancellationToken)
```

AST · строки 321–345

```
323 Вызывает _logger.LogDebug("Deleting ref {RefName}", name)
324 Область использования — using (HttpClient httpClient = _createClient())
326   Объявляет — IoHash refId = IoHash.Compute(name.Text);
327   Область использования — using (HttpRequestMessage request = new(HttpMethod.Delete, $"api/v1/refs/{_namespaceId}/{_bucketId}/{refId}"))
329     Область использования — using (HttpResponseMessage response = await httpClient.SendAsync(request, cancellationToken))
331       Если response.IsSuccessStatusCode
333         Возвращает true
335       Если response.StatusCode == HttpStatusCode.NotFound
337         Возвращает false
340       Операция — await EnsureSuccessAsync(response, cancellationToken)
341       Возвращает false
```

<a id="sym-13604"></a>

## TryReadRefAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Backends/JupiterStorageBackend.cs, строка 348 · method

```
TryReadRefAsync(RefName name, RefCacheTime cacheTime = default, CancellationToken cancellationToken = default)
```

AST · строки 348–412

```
350 Область использования — using (HttpClient httpClient = _createClient())
352   Объявляет — IoHash refId = IoHash.Compute(name.Text.Span);
354   Область использования — using (HttpRequestMessage request = new(HttpMethod.Get, $"api/v1/refs/{_namespaceId}/{_bucketId}/{refId}"))
356     Если cacheTime.IsSet()
358       Записывает в request.Headers.CacheControl значение new CacheControlHeaderValue { MaxAge = cacheTime.MaxAge }
361     Область использования — using (HttpResponseMessage response = await httpClient.SendAsync(request, cancellationToken))
363       Если response.StatusCode == HttpStatusCode.NotFound
365         Вызывает _logger.LogDebug("Read ref {RefName} -> None", name)
366         Возвращает null
368       Иначе
368         Если !response.IsSuccessStatusCode
370           Вызывает _logger.LogError("Unable to read ref {RefName} (status: {StatusCode}, body: {Body})", name, response.StatusCode, await response.Content.ReadAsStringAsync(cancellationToken))
371           Выбрасывает исключение — throw new StorageException($"Unable to read ref '{name}'");
374         Иначе
375           Операция — await EnsureSuccessAsync(response, cancellationToken)
377           Если !String.Equals(response.Content.Headers.ContentType?.MediaType, CompactBinaryMimeType, StringComparison.Ordinal)
379             Выбрасывает исключение — throw new NotSupportedException("Unknown response type. Expected compact binary.");
382           Объявляет — byte[] encodedData = await response.Content.ReadAsByteArrayAsync(cancellationToken);
384           Объявляет — CbObject objectData = new(encodedData);
385           Объявляет — CbField target = objectData[RefFieldNames.Target];
387           Объявляет — IoHash hash;
388           Объявляет — BlobLocator locator;
390           Если target.IsBinaryAttachment()
392             Записывает в hash значение target.AsBinaryAttachment().Hash
393             Записывает в locator значение new BlobLocator(hash.ToUtf8String() + BinaryExtension)
395           Иначе
395             Если target.IsObjectAttachment()
397               Записывает в hash значение target.AsObjectAttachment().Hash
398               Записывает в locator значение new BlobLocator(hash.ToUtf8String() + ObjectExtension)
401             Иначе
402               Вызывает _logger.LogDebug("Ref {RefName} exists but does not contain a target field", name)
403               Возвращает null
406           Вызывает _logger.LogDebug("Read ref {RefName} -> {Locator}", name, locator)
407           Возвращает new HashedBlobRefValue(hash, locator)
```

<a id="sym-13605"></a>

## WriteRefAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Backends/JupiterStorageBackend.cs, строка 415 · method

```
WriteRefAsync(RefName name, HashedBlobRefValue value, CancellationToken cancellationToken = default)
```

AST · строки 415–454

```
417 Вызывает _logger.LogDebug("Writing ref {RefName} -> {Locator}", name, value.Locator)
418 Область использования — using (HttpClient httpClient = _createClient())
420   Объявляет — IoHash refId = IoHash.Compute(name.Text.Span);
421   Область использования — using (HttpRequestMessage request = new(HttpMethod.Put, $"api/v1/refs/{_namespaceId}/{_bucketId}/{refId}"))
423     Объявляет — CbWriter writer = new();
424     Вызывает writer.BeginObject()
426     Если TryGetBinaryAttachment(value.Locator.Path, out CbBinaryAttachment binaryAttachment)
428       Вызывает writer.WriteBinaryAttachment(RefFieldNames.Target, binaryAttachment)
430     Иначе
430       Если TryGetObjectAttachment(value.Locator.Path, out CbObjectAttachment objectAttachment)
432         Вызывает writer.WriteObjectAttachment(RefFieldNames.Target, objectAttachment)
435       Иначе
436         Выбрасывает исключение — throw new InvalidOperationException($"Cannot write ref to non-Jupiter blob ({value.Locator})");
439     Вызывает writer.EndObject()
441     Объявляет — byte[] data = writer.ToByteArray();
442     Объявляет — IoHash hash = IoHash.Compute(data);
443     Вызывает request.Headers.Add(HeaderNames.JupiterIoHash, hash.ToString())
445     Записывает в request.Content значение new ByteArrayContent(data)
446     Записывает в request.Content.Headers.ContentType значение new MediaTypeHeaderValue(CompactBinaryMimeType)
448     Область использования — using (HttpResponseMessage response = await httpClient.SendAsync(request, cancellationToken))
450       Операция — await EnsureSuccessAsync(response, cancellationToken)
```

<a id="sym-13606"></a>

## UpdateMetadataAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Backends/JupiterStorageBackend.cs, строка 459 · method

```
UpdateMetadataAsync(UpdateMetadataRequest request, CancellationToken cancellationToken = default)
```

AST · строки 459–477

```
461 Перебор — foreach (AddAliasRequest addAlias in request.AddAliases)
463   Операция — await AddAliasAsync(addAlias.Name, addAlias.Target, addAlias.Rank, addAlias.Data, cancellationToken)
465 Перебор — foreach (RemoveAliasRequest removeAlias in request.RemoveAliases)
467   Операция — await RemoveAliasAsync(removeAlias.Name, removeAlias.Target, cancellationToken)
469 Перебор — foreach (AddRefRequest addRef in request.AddRefs)
471   Операция — await WriteRefAsync(addRef.RefName, new HashedBlobRefValue(addRef.Hash, addRef.Target), cancellationToken)
473 Перебор — foreach (RemoveRefRequest removeRef in request.RemoveRefs)
475   Операция — await DeleteRefAsync(removeRef.RefName, cancellationToken)
```

<a id="sym-13607"></a>

## GetStats

Source/Programs/Shared/EpicGames.Horde/Storage/Backends/JupiterStorageBackend.cs, строка 480 · method

```
GetStats(StorageStats stats)
```

AST · строки 480–481

```
481 Пустое тело функции.
```

<a id="sym-13608"></a>

## EnsureSuccessAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Backends/JupiterStorageBackend.cs, строка 483 · method

```
EnsureSuccessAsync(HttpResponseMessage message, CancellationToken cancellationToken)
```

AST · строки 483–490

```
485 Если !message.IsSuccessStatusCode
487   Объявляет — string response = await message.Content.ReadAsStringAsync(cancellationToken);
488   Выбрасывает исключение — throw new StorageException($"Http response {message.StatusCode} (Content: {response})");
```

<a id="sym-13609"></a>

## AliasListNode

Source/Programs/Shared/EpicGames.Horde/Storage/Backends/MemoryStorageBackend.cs, строка 18 · method

```
AliasListNode(BlobLocator Locator, int Rank, ReadOnlyMemory<byte> Data, AliasListNode? Next)
```

Явное объявление · строки 18–18

```
18 Первичный конструктор типа AliasListNode. При создании экземпляра передаются параметры (BlobLocator Locator, int Rank, ReadOnlyMemory<byte> Data, AliasListNode? Next). Вид объявления — record_declaration.
```

<a id="sym-13610"></a>

## OpenBlobAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Backends/MemoryStorageBackend.cs, строка 40 · method

```
OpenBlobAsync(BlobLocator locator, int offset, int? length, CancellationToken cancellationToken = default)
```

AST · строки 40–44

```
42 Объявляет — ReadOnlyMemory<byte> memory = GetBlob(locator, offset, length);
43 Возвращает Task.FromResult<Stream>(new ReadOnlyMemoryStream(memory))
```

<a id="sym-13611"></a>

## ReadBlobAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Backends/MemoryStorageBackend.cs, строка 47 · method

```
ReadBlobAsync(BlobLocator locator, int offset, int? length, CancellationToken cancellationToken = default)
```

AST · строки 47–51

```
49 Объявляет — ReadOnlyMemory<byte> memory = GetBlob(locator, offset, length);
50 Возвращает Task.FromResult<IReadOnlyMemoryOwner<byte>>(ReadOnlyMemoryOwner.Create<byte>(memory))
```

<a id="sym-13612"></a>

## GetBlob

Source/Programs/Shared/EpicGames.Horde/Storage/Backends/MemoryStorageBackend.cs, строка 53 · method

```
GetBlob(BlobLocator locator, int offset, int? length)
```

AST · строки 53–65

```
55 Объявляет — ReadOnlyMemory<byte> memory = _blobs[locator];
56 Если offset != 0
58   Записывает в memory значение memory.Slice(offset)
60 Если length != null
62   Записывает в memory значение memory.Slice(0, Math.Min(length.Value, memory.Length))
64 Возвращает memory
```

<a id="sym-13613"></a>

## WriteBlobAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Backends/MemoryStorageBackend.cs, строка 68 · method

```
WriteBlobAsync(BlobLocator locator, Stream stream, IReadOnlyCollection<BlobLocator>? imports, CancellationToken cancellationToken = default)
```

AST · строки 68–75

```
70 Объявляет — byte[] data = await stream.ReadAllBytesAsync(cancellationToken);
71 Если !_blobs.TryAdd(locator, data)
73   Выбрасывает исключение — throw new InvalidOperationException($"Locator {locator} has already been written");
```

<a id="sym-13614"></a>

## WriteBlobAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Backends/MemoryStorageBackend.cs, строка 78 · method

```
WriteBlobAsync(Stream stream, IReadOnlyCollection<BlobLocator>? imports, string? prefix = null, CancellationToken cancellationToken = default)
```

AST · строки 78–83

```
80 Объявляет — BlobLocator locator = StorageHelpers.CreateUniqueLocator(prefix);
81 Операция — await WriteBlobAsync(locator, stream, imports, cancellationToken)
82 Возвращает locator
```

<a id="sym-13615"></a>

## TryGetBlobReadRedirectAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Backends/MemoryStorageBackend.cs, строка 86 · method

```
TryGetBlobReadRedirectAsync(BlobLocator locator, CancellationToken cancellationToken = default)
```

AST · строки 86–87

```
87 Результат выражения — default
```

<a id="sym-13616"></a>

## TryGetBlobWriteRedirectAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Backends/MemoryStorageBackend.cs, строка 90 · method

```
TryGetBlobWriteRedirectAsync(BlobLocator locator, IReadOnlyCollection<BlobLocator> imports, CancellationToken cancellationToken = default)
```

AST · строки 90–91

```
91 Результат выражения — default
```

<a id="sym-13617"></a>

## TryGetBlobWriteRedirectAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Backends/MemoryStorageBackend.cs, строка 94 · method

```
TryGetBlobWriteRedirectAsync(IReadOnlyCollection<BlobLocator> imports, string? prefix = null, CancellationToken cancellationToken = default)
```

AST · строки 94–95

```
95 Результат выражения — default
```

<a id="sym-13618"></a>

## AddAlias

Source/Programs/Shared/EpicGames.Horde/Storage/Backends/MemoryStorageBackend.cs, строка 102 · method

```
AddAlias(string name, BlobLocator locator, int rank = 0, ReadOnlyMemory<byte> data = default)
```

AST · строки 102–105

```
104 Вызывает _aliases.AddOrUpdate(name, _ => new AliasListNode(locator, rank, data, null), (_, entry) => new AliasListNode(locator, rank, data, entry))
```

<a id="sym-13619"></a>

## RemoveAlias

Source/Programs/Shared/EpicGames.Horde/Storage/Backends/MemoryStorageBackend.cs, строка 108 · method

```
RemoveAlias(string name, BlobLocator locator)
```

AST · строки 108–139

```
110 Цикл — for (; ; )
112   Объявляет — AliasListNode? entry;
113   Если !_aliases.TryGetValue(name, out entry)
115     Выходит из ближайшего цикла или switch — break;
118   Объявляет — AliasListNode? newEntry = RemoveAliasFromList(entry, locator);
119   Если entry == newEntry
121     Выходит из ближайшего цикла или switch — break;
124   Если newEntry == null
126     Если _aliases.TryRemove(new KeyValuePair<string, AliasListNode?>(name, entry))
128       Выходит из ближайшего цикла или switch — break;
132   Иначе
133     Если _aliases.TryUpdate(name, newEntry, entry)
135       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-13620"></a>

## FindAliasesAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Backends/MemoryStorageBackend.cs, строка 161 · method

```
FindAliasesAsync(string alias, int? maxResults = null, CancellationToken cancellationToken = default)
```

AST · строки 161–172

```
163 Объявляет — List<BlobAliasLocator> aliases = [];
164 Если _aliases.TryGetValue(alias, out AliasListNode? entry)
166   Цикл — for (; entry != null; entry = entry.Next)
168     Вызывает aliases.Add(new BlobAliasLocator(entry.Locator, entry.Rank, entry.Data))
171 Возвращает Task.FromResult(aliases.ToArray())
```

<a id="sym-13621"></a>

## TryReadRefAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Backends/MemoryStorageBackend.cs, строка 179 · method

```
TryReadRefAsync(RefName name, RefCacheTime cacheTime = default, CancellationToken cancellationToken = default)
```

AST · строки 179–190

```
181 Объявляет — HashedBlobRefValue? value;
182 Если _refs.TryGetValue(name, out value)
184   Возвращает Task.FromResult<HashedBlobRefValue?>(value)
187 Иначе
188   Возвращает Task.FromResult<HashedBlobRefValue?>(null)
```

<a id="sym-13622"></a>

## UpdateMetadataAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Backends/MemoryStorageBackend.cs, строка 195 · method

```
UpdateMetadataAsync(UpdateMetadataRequest request, CancellationToken cancellationToken = default)
```

AST · строки 195–214

```
197 Перебор — foreach (AddAliasRequest addAlias in request.AddAliases)
199   Вызывает AddAlias(addAlias.Name, addAlias.Target, addAlias.Rank, addAlias.Data)
201 Перебор — foreach (RemoveAliasRequest removeAlias in request.RemoveAliases)
203   Вызывает RemoveAlias(removeAlias.Name, removeAlias.Target)
205 Перебор — foreach (AddRefRequest addRef in request.AddRefs)
207   Записывает в _refs[addRef.RefName] значение new HashedBlobRefValue(addRef.Hash, addRef.Target)
209 Перебор — foreach (RemoveRefRequest removeRef in request.RemoveRefs)
211   Вызывает _refs.TryRemove(removeRef.RefName, out _)
213 Возвращает Task.CompletedTask
```

<a id="sym-13623"></a>

## GetStats

Source/Programs/Shared/EpicGames.Horde/Storage/Backends/MemoryStorageBackend.cs, строка 217 · method

```
GetStats(StorageStats stats)
```

AST · строки 217–219

```
218 Пустое тело функции.
```

<a id="sym-13624"></a>

## BlobReadRequest

Source/Programs/Shared/EpicGames.Horde/Storage/BatchBlobReader.cs, строка 21 · method

```
BlobReadRequest(IHashedBlobRef BlobRef)
```

Комментарий исходника

```
<summary>
Request for a blob to be read
</summary>
<param name="BlobRef">Reference to the blob data</param>
```

<a id="sym-13625"></a>

## BlobReadResponse

Source/Programs/Shared/EpicGames.Horde/Storage/BatchBlobReader.cs, строка 26 · method

```
BlobReadResponse(TRequest Request, BlobData Data)
```

Границы Ctags · строки 26–31

```
29 Вложенное определение — public void Dispose()
```

<a id="sym-13626"></a>

## BatchReaderStats

Source/Programs/Shared/EpicGames.Horde/Storage/BatchBlobReader.cs, строка 36 · method

```
BatchReaderStats(int NumRequests, int NumReads, int NumBundles, int NumPackets, long BytesRead, long BytesDecoded)
```

Комментарий исходника

```
<summary>
Stats for a batch read
</summary>
```

<a id="sym-13627"></a>

## BundleRequest

Source/Programs/Shared/EpicGames.Horde/Storage/BatchBlobReader.cs, строка 44 · method

```
BundleRequest(BundleHandle Handle, int MinOffset, int MaxOffset, List<PacketRequest> Packets)
```

Явное объявление · строки 44–44

```
44 Первичный конструктор типа BundleRequest. При создании экземпляра передаются параметры (BundleHandle Handle, int MinOffset, int MaxOffset, List<PacketRequest> Packets). Вид объявления — record_declaration.
```

<a id="sym-13628"></a>

## BundleResponse

Source/Programs/Shared/EpicGames.Horde/Storage/BatchBlobReader.cs, строка 46 · method

```
BundleResponse(IReadOnlyMemoryOwner<byte> Data, int MinOffset, int MaxOffset, List<PacketRequest> Packets)
```

Границы Ctags · строки 46–50

```
48 Вложенное определение — public void Dispose()
```

<a id="sym-13629"></a>

## PacketRequest

Source/Programs/Shared/EpicGames.Horde/Storage/BatchBlobReader.cs, строка 52 · method

```
PacketRequest(FlushedPacketHandle Handle, List<ExportRequest> Exports)
```

Границы Ctags · строки 52–56

```
54 Результат выражения — Handle.PacketOffset
```

<a id="sym-13630"></a>

## ExportRequest

Source/Programs/Shared/EpicGames.Horde/Storage/BatchBlobReader.cs, строка 58 · method

```
ExportRequest(IoHash Hash, ExportHandle Handle, TRequest OriginalRequest)
```

Явное объявление · строки 58–58

```
58 Первичный конструктор типа ExportRequest. При создании экземпляра передаются параметры (IoHash Hash, ExportHandle Handle, TRequest OriginalRequest). Вид объявления — record_declaration.
```

<a id="sym-13631"></a>

## PacketResponse

Source/Programs/Shared/EpicGames.Horde/Storage/BatchBlobReader.cs, строка 60 · method

```
PacketResponse(IReadOnlyMemoryOwner<byte> Data, List<ExportRequest> Exports)
```

Границы Ctags · строки 60–64

```
62 Вложенное определение — public void Dispose()
```

<a id="sym-13632"></a>

## BatchBlobReader

Source/Programs/Shared/EpicGames.Horde/Storage/BatchBlobReader.cs, строка 97 · method

```
BatchBlobReader()
```

Границы Ctags · строки 97–103

```
99 Записывает в _otherRequests значение Channel.CreateUnbounded<TRequest>()
100 Записывает в _bundleRequests значение Channel.CreateUnbounded<BundleRequest>()
101 Записывает в _bundleResponses значение Channel.CreateBounded<BundleResponse>(new BoundedChannelOptions(32))
102 Записывает в _packetResponses значение Channel.CreateBounded<PacketResponse>(new BoundedChannelOptions(128))
```

<a id="sym-13633"></a>

## Dispose

Source/Programs/Shared/EpicGames.Horde/Storage/BatchBlobReader.cs, строка 106 · method

```
Dispose()
```

AST · строки 106–110

```
108 Вызывает Dispose(true)
109 Вызывает GC.SuppressFinalize(this)
```

<a id="sym-13634"></a>

## Dispose

Source/Programs/Shared/EpicGames.Horde/Storage/BatchBlobReader.cs, строка 115 · method

```
Dispose(bool disposing)
```

AST · строки 115–129

```
117 Если disposing
119   Цикл с условием — while (_bundleResponses.Reader.TryRead(out BundleResponse? item))
121     Вызывает item.Dispose()
124   Цикл с условием — while (_packetResponses.Reader.TryRead(out PacketResponse? item))
126     Вызывает item.Dispose()
```

<a id="sym-13635"></a>

## GetStats

Source/Programs/Shared/EpicGames.Horde/Storage/BatchBlobReader.cs, строка 134 · method

```
GetStats()
```

AST · строки 134–135

```
135 Результат выражения — new(_numRequests, _numReads, _numBundles, _numPackets, _bytesRead, _bytesDecoded)
```

<a id="sym-13636"></a>

## AddToPipeline

Source/Programs/Shared/EpicGames.Horde/Storage/BatchBlobReader.cs, строка 140 · method

```
AddToPipeline(AsyncPipeline pipeline, int numReadTasks, int numDecodeTasks, ChannelReader<TRequest> requestReader)
```

AST · строки 140–154

```
142 Записывает в _ значение pipeline.AddTask(cancellationToken => CreateBundleRequestsAsync(requestReader, cancellationToken))
143 Объявляет — Task otherTask = pipeline.AddTask(HandleOtherRequestsAsync);
146 Объявляет — Task[] bundleTasks = pipeline.AddTasks(numReadTasks, ReadBundlesAsync);
147 Записывает в _ значение Task.WhenAll(bundleTasks).ContinueWith(_ => _bundleResponses.Writer.TryComplete(), TaskScheduler.Default)
150 Объявляет — Task[] packetTasks = pipeline.AddTasks(numDecodeTasks, ReadPacketsAsync);
153 Возвращает [.. packetTasks, otherTask]
```

<a id="sym-13637"></a>

## HandleOtherRequestsAsync

Source/Programs/Shared/EpicGames.Horde/Storage/BatchBlobReader.cs, строка 157 · method

```
HandleOtherRequestsAsync(CancellationToken cancellationToken)
```

AST · строки 157–175

```
159 Перебор — await foreach (TRequest request in _otherRequests.Reader.ReadAllAsync(cancellationToken))
161   Операция — #pragma warning disable CA2000
162   Объявляет — BlobData? blobData = null;
163   Защищённый блок — try
165     Записывает в blobData значение await request.BlobRef.ReadBlobDataAsync(cancellationToken)
166     Вызывает VerifyHash(request.BlobRef, blobData.Data.Span, request.BlobRef.Hash)
167     Операция — await HandleResponsesAsync([new BlobReadResponse<TRequest>(request, blobData)], cancellationToken)
169     Обработчик исключения — catch
171       Вызывает blobData?.Dispose()
173   Операция — #pragma warning restore CA2000
```

<a id="sym-13638"></a>

## HandleResponsesAsync

Source/Programs/Shared/EpicGames.Horde/Storage/BatchBlobReader.cs, строка 182 · method

```
HandleResponsesAsync(List<BlobReadResponse<TRequest>> responses, CancellationToken cancellationToken)
```

Явное объявление · строки 182–182

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-13639"></a>

## PacketExport

Source/Programs/Shared/EpicGames.Horde/Storage/BatchBlobReader.cs, строка 186 · method

```
PacketExport(FlushedPacketHandle PacketHandle, IoHash ExportHash, ExportHandle ExportHandle, TRequest OriginalRequest)
```

Явное объявление · строки 186–186

```
186 Первичный конструктор типа PacketExport. При создании экземпляра передаются параметры (FlushedPacketHandle PacketHandle, IoHash ExportHash, ExportHandle ExportHandle, TRequest OriginalRequest). Вид объявления — record_declaration.
```

<a id="sym-13640"></a>

## CreateBundleRequestsAsync

Source/Programs/Shared/EpicGames.Horde/Storage/BatchBlobReader.cs, строка 188 · method

```
CreateBundleRequestsAsync(ChannelReader<TRequest> requestReader, CancellationToken cancellationToken)
```

AST · строки 188–254

```
190 Объявляет — int queueLength = 0;
191 Объявляет — Queue<BundleHandle> bundleQueue = new();
192 Объявляет — Dictionary<BundleHandle, List<PacketExport>> bundleHandleToExportBatch = [];
194 Цикл — for (; ; )
197   Цикл — for (; ; )
199     Объявляет — TRequest? request;
200     Если !requestReader.TryRead(out request)
202       Если queueLength >= MinQueueLength
204         Выходит из ближайшего цикла или switch — break;
206       Если !await requestReader.WaitToReadAsync(cancellationToken)
208         Выходит из ближайшего цикла или switch — break;
212     Иначе
213       Вызывает Interlocked.Increment(ref _numRequests)
215       Объявляет — PacketExport? outputExport;
216       Если !TryGetPacketExport(request, out outputExport)
218         Операция — await _otherRequests.Writer.WriteAsync(request, cancellationToken)
221       Иначе
222         Объявляет — BundleHandle bundleHandle = outputExport.PacketHandle.Bundle;
223         Если !bundleHandleToExportBatch.TryGetValue(bundleHandle, out List<PacketExport>? existingExportBatch)
225           Записывает в existingExportBatch значение []
226           Вызывает bundleHandleToExportBatch.Add(bundleHandle, existingExportBatch)
227           Вызывает bundleQueue.Enqueue(bundleHandle)
230         Вызывает existingExportBatch.Add(outputExport)
231         Операция — queueLength++
237   Если queueLength == 0
239     Вызывает _bundleRequests.Writer.TryComplete()
240     Вызывает _otherRequests.Writer.TryComplete()
241     Выходит из ближайшего цикла или switch — break;
246   Объявляет — BundleHandle bundleHandle = bundleQueue.Dequeue();
247   Объявляет — List<PacketExport> exportBatch = bundleHandleToExportBatch[bundleHandle];
248   Обновляет queueLength операцией -= с exportBatch.Count
249   Вызывает bundleHandleToExportBatch.Remove(bundleHandle)
251   Операция — await WriteBundleRequestsAsync(bundleHandle, exportBatch, cancellationToken)
```

<a id="sym-13641"></a>

## WriteBundleRequestsAsync

Source/Programs/Shared/EpicGames.Horde/Storage/BatchBlobReader.cs, строка 256 · method

```
WriteBundleRequestsAsync(BundleHandle bundleHandle, List<PacketExport> exports, CancellationToken cancellationToken)
```

AST · строки 256–285

```
258 Вызывает Interlocked.Increment(ref _numBundles)
261 Объявляет — List<PacketRequest> packetRequests = [];
262 Перебор — foreach (IGrouping<int, PacketExport> group in exports.GroupBy(x => x.PacketHandle.PacketOffset))
264   Объявляет — List<ExportRequest> exportRequests = [.. group.Select(x => new ExportRequest(x.ExportHash, x.ExportHandle, x.OriginalRequest))];
265   Объявляет — PacketRequest packetRequest = new(group.First().PacketHandle, exportRequests);
266   Вызывает packetRequests.Add(packetRequest)
268 Вызывает packetRequests.SortBy(x => x.MinOffset)
271 Цикл — for (int maxIdx = 0; maxIdx < packetRequests.Count; maxIdx++)
273   Объявляет — int minIdx = maxIdx;
274   Цикл с условием — while (maxIdx + 1 < packetRequests.Count && packetRequests[maxIdx + 1].MinOffset < packetRequests[maxIdx].MaxOffset + CoalesceReadsBelowSize)
276     Операция — maxIdx++
279   Объявляет — int minOffset = packetRequests[minIdx].MinOffset;
280   Объявляет — int maxOffset = packetRequests[maxIdx].MaxOffset;
282   Объявляет — BundleRequest request = new(bundleHandle, minOffset, maxOffset, packetRequests.GetRange(minIdx, (maxIdx + 1) - minIdx));
283   Операция — await _bundleRequests.Writer.WriteAsync(request, cancellationToken)
```

<a id="sym-13642"></a>

## TryGetPacketExport

Source/Programs/Shared/EpicGames.Horde/Storage/BatchBlobReader.cs, строка 287 · method

```
TryGetPacketExport(TRequest request, [NotNullWhen(true)] out PacketExport? export)
```

AST · строки 287–299

```
289 Если request.BlobRef.Innermost is ExportHandle exportHandle && exportHandle.Packet is FlushedPacketHandle packetHandle
291   Записывает в export значение new PacketExport(packetHandle, request.BlobRef.Hash, exportHandle, request)
292   Возвращает true
295 Иначе
296   Записывает в export значение null
297   Возвращает false
```

<a id="sym-13643"></a>

## ReadBundlesAsync

Source/Programs/Shared/EpicGames.Horde/Storage/BatchBlobReader.cs, строка 304 · method

```
ReadBundlesAsync(CancellationToken cancellationToken)
```

AST · строки 304–325

```
306 Перебор — await foreach (BundleRequest request in _bundleRequests.Reader.ReadAllAsync(cancellationToken))
308   Объявляет — IReadOnlyMemoryOwner<byte>? data = null;
309   Защищённый блок — try
311     Записывает в data значение await request.Handle.ReadAsync(request.MinOffset, request.MaxOffset - request.MinOffset, cancellationToken)
312     Вызывает Interlocked.Increment(ref _numReads)
313     Вызывает Interlocked.Add(ref _bytesRead, data.Memory.Length)
314     Операция — #pragma warning disable CA2000
315     Объявляет — BundleResponse response = new(data, request.MinOffset, request.MaxOffset, request.Packets);
316     Операция — await _bundleResponses.Writer.WriteAsync(response, cancellationToken)
317     Операция — #pragma warning restore CA2000
319     Обработчик исключения — catch
321       Вызывает data?.Dispose()
322       Выбрасывает исключение — throw;
```

<a id="sym-13644"></a>

## VerifyHash

Source/Programs/Shared/EpicGames.Horde/Storage/BatchBlobReader.cs, строка 327 · method

```
VerifyHash(IBlobRef blobRef, ReadOnlySpan<byte> data, IoHash hash)
```

AST · строки 327–337

```
329 Если VerifyHashes
331   Объявляет — IoHash actualHash = IoHash.Compute(data);
332   Если actualHash != hash
334     Выбрасывает исключение — throw new InvalidDataException($"Invalid hash while reading {blobRef.GetLocator()}: Expected {hash}, got {actualHash}.");
```

<a id="sym-13645"></a>

## ReadPacketsAsync

Source/Programs/Shared/EpicGames.Horde/Storage/BatchBlobReader.cs, строка 342 · method

```
ReadPacketsAsync(CancellationToken cancellationToken)
```

AST · строки 342–382

```
344 Перебор — await foreach (BundleResponse bundleResponse in _bundleResponses.Reader.ReadAllAsync(cancellationToken))
346   Объявляет — using IDisposable lifetime = bundleResponse;
348   Операция — #pragma warning disable CA2000
349   Объявляет — List<BlobReadResponse<TRequest>> responses = [];
350   Защищённый блок — try
352     Перебор — foreach (PacketRequest packetRequest in bundleResponse.Packets)
355       Объявляет — ReadOnlyMemory<byte> memory = bundleResponse.Data.Memory.Slice(packetRequest.Handle.PacketOffset - bundleResponse.MinOffset, packetRequest.Handle.PacketLength);
357       Объявляет — using PacketReader packetReader = packetRequest.Handle.CreatePacketReader(memory);
358       Вызывает Interlocked.Increment(ref _numPackets)
359       Вызывает Interlocked.Add(ref _bytesDecoded, packetReader.Packet.Length)
362       Цикл — for (int idx = 0; idx < packetRequest.Exports.Count; idx++)
364         Объявляет — ExportRequest exportRequest = packetRequest.Exports[idx];
365         Объявляет — BlobData blobData = packetReader.ReadExport(exportRequest.Handle.ExportIdx);
366         Вызывает responses.Add(new BlobReadResponse<TRequest>(exportRequest.OriginalRequest, blobData))
367         Вызывает VerifyHash(exportRequest.Handle, blobData.Data.Span, exportRequest.Hash)
370     Операция — await HandleResponsesAsync(responses, cancellationToken)
372     Обработчик исключения — catch
374       Перебор — foreach (BlobReadResponse<TRequest> response in responses)
376         Вызывает response.Dispose()
378       Выбрасывает исключение — throw;
380   Операция — #pragma warning restore CA2000
```

<a id="sym-13646"></a>

## ChunkReadRequest

Source/Programs/Shared/EpicGames.Horde/Storage/BatchChunkReader.cs, строка 17 · method

```
ChunkReadRequest(OutputFile File, long Offset, IHashedBlobRef Handle)
```

Комментарий исходника

```
<summary>
Request for a chunk to be read before being written to disk
</summary>
<param name="File">File to read from</param>
<param name="Offset">Offset within the output file</param>
<param name="Handle">Handle to the blob data</param>
```

<a id="sym-13647"></a>

## BatchChunkReader

Source/Programs/Shared/EpicGames.Horde/Storage/BatchChunkReader.cs, строка 47 · method

```
BatchChunkReader(ChannelWriter<OutputChunk[]> writer)
```

Границы Ctags · строки 47–50

```
49 Записывает в _writer значение writer
```

<a id="sym-13648"></a>

## HandleResponsesAsync

Source/Programs/Shared/EpicGames.Horde/Storage/BatchChunkReader.cs, строка 53 · method

```
HandleResponsesAsync(List<BlobReadResponse<ChunkReadRequest>> responses, CancellationToken cancellationToken)
```

AST · строки 53–69

```
55 Цикл — for (int idx = 0; idx < responses.Count;)
57   Объявляет — int firstIdx = idx;
59   Объявляет — List<OutputChunk> batch = [];
60   Цикл — for (; idx < responses.Count && batch.Count < MaxBatchSize && responses[idx].Request.File == responses[firstIdx].Request.File; idx++)
62     Объявляет — BlobReadResponse<ChunkReadRequest> response = responses[idx];
63     Объявляет — OutputChunk chunk = new(response.Request.File, response.Request.Offset, response.Data.Data, response.Request.Handle, response.Data);
64     Вызывает batch.Add(chunk)
67   Операция — await _writer.WriteAsync([.. batch], cancellationToken)
```

<a id="sym-13649"></a>

## OutputFile

Source/Programs/Shared/EpicGames.Horde/Storage/BatchOutputWriter.cs, строка 42 · method

```
OutputFile(string path, FileInfo fileInfo, FileEntry fileEntry)
```

Границы Ctags · строки 42–47

```
44 Записывает в Path значение path
45 Записывает в FileInfo значение fileInfo
46 Записывает в FileEntry значение fileEntry
```

<a id="sym-13650"></a>

## IncrementRemaining

Source/Programs/Shared/EpicGames.Horde/Storage/BatchOutputWriter.cs, строка 49 · method

```
IncrementRemaining()
```

AST · строки 49–49

```
49 Результат выражения — Interlocked.Increment(ref _remainingChunks)
```

<a id="sym-13651"></a>

## DecrementRemaining

Source/Programs/Shared/EpicGames.Horde/Storage/BatchOutputWriter.cs, строка 50 · method

```
DecrementRemaining()
```

AST · строки 50–50

```
50 Результат выражения — Interlocked.Decrement(ref _remainingChunks)
```

<a id="sym-13652"></a>

## OpenStream

Source/Programs/Shared/EpicGames.Horde/Storage/BatchOutputWriter.cs, строка 55 · method

```
OpenStream()
```

AST · строки 55–111

```
57 Под блокировкой — lock (FileEntry)
59   Если !_createdFile
61     Если FileInfo.Exists
63       Если FileInfo.LinkTarget != null
65         Вызывает FileInfo.Delete()
67       Иначе
67         Если FileInfo.IsReadOnly
69           Записывает в FileInfo.IsReadOnly значение false
73     Иначе
74       Вызывает FileInfo.Directory?.Create()
78   Объявляет — FileStream? stream = null;
79   Защищённый блок — try
81     Защищённый блок — try
83       Записывает в stream значение FileInfo.Open(FileMode.OpenOrCreate, FileAccess.ReadWrite, FileShare.ReadWrite)
85       Обработчик исключения — catch (IOException ex)
87         Объявляет — string? lockInfo = FileUtils.GetFileLockInfo(FileInfo.FullName);
88         Если lockInfo == null
90           Выбрасывает исключение — throw;
93         Иначе
94           Выбрасывает исключение — throw new WrappedFileOrDirectoryException(ex, $"{ex.Message}\n{lockInfo}");
98     Если !_createdFile
100       Вызывает stream.SetLength(FileEntry.Length)
101       Записывает в _createdFile значение true
103     Возвращает stream
105     Обработчик исключения — catch
107       Вызывает stream?.Dispose()
108       Выбрасывает исключение — throw;
```

<a id="sym-13653"></a>

## CompleteAsync

Source/Programs/Shared/EpicGames.Horde/Storage/BatchOutputWriter.cs, строка 116 · method

```
CompleteAsync(CancellationToken cancellationToken)
```

AST · строки 116–117

```
117 Результат выражения — default
```

<a id="sym-13654"></a>

## OutputChunk

Source/Programs/Shared/EpicGames.Horde/Storage/BatchOutputWriter.cs, строка 123 · method

```
OutputChunk(OutputFile File, long Offset, ReadOnlyMemory<byte> Data, object Source, IDisposable? DataOwner)
```

Границы Ctags · строки 123–128

```
126 Вложенное определение — public void Dispose()
```

<a id="sym-13655"></a>

## BatchOutputWriter

Source/Programs/Shared/EpicGames.Horde/Storage/BatchOutputWriter.cs, строка 182 · method

```
BatchOutputWriter(ILogger logger)
```

Границы Ctags · строки 182–186

```
184 Записывает в _channel значение Channel.CreateBounded<OutputChunk[]>(new BoundedChannelOptions(128))
185 Записывает в _logger значение logger
```

<a id="sym-13656"></a>

## Dispose

Source/Programs/Shared/EpicGames.Horde/Storage/BatchOutputWriter.cs, строка 191 · method

```
Dispose()
```

AST · строки 191–200

```
193 Цикл с условием — while (_channel.Reader.TryRead(out OutputChunk[]? chunks))
195   Перебор — foreach (OutputChunk chunk in chunks)
197     Вызывает chunk.Dispose()
```

<a id="sym-13657"></a>

## AddToPipeline

Source/Programs/Shared/EpicGames.Horde/Storage/BatchOutputWriter.cs, строка 207 · method

```
AddToPipeline(AsyncPipeline pipeline, int numWriteTasks)
```

AST · строки 207–210

```
209 Возвращает pipeline.AddTasks(numWriteTasks, ProcessAsync)
```

<a id="sym-13658"></a>

## ProcessAsync

Source/Programs/Shared/EpicGames.Horde/Storage/BatchOutputWriter.cs, строка 216 · method

```
ProcessAsync(CancellationToken cancellationToken)
```

AST · строки 216–237

```
218 Перебор — await foreach (OutputChunk[] chunks in _channel.Reader.ReadAllAsync(cancellationToken))
220   Защищённый блок — try
222     Операция — await WriteChunksAsync(chunks, cancellationToken)
224     Обработчик исключения — catch (Exception ex) when (ex is not OperationCanceledException)
226       Вызывает _logger.LogError(ex, "Error writing to disk: {Message}", ex.Message)
227       Выбрасывает исключение — throw;
229   finally
231     Перебор — foreach (OutputChunk chunk in chunks)
233       Вызывает chunk.Dispose()
```

<a id="sym-13659"></a>

## WriteChunksAsync

Source/Programs/Shared/EpicGames.Horde/Storage/BatchOutputWriter.cs, строка 239 · method

```
WriteChunksAsync(OutputChunk[] chunks, CancellationToken cancellationToken)
```

AST · строки 239–266

```
241 Цикл — for (int requestIdx = 0; requestIdx < chunks.Length;)
243   Объявляет — OutputFile outputFile = chunks[requestIdx].File;
245   Объявляет — int maxChunkIdx = requestIdx + 1;
246   Цикл с условием — while (maxChunkIdx < chunks.Length && chunks[maxChunkIdx].File == outputFile)
248     Операция — maxChunkIdx++
251   Защищённый блок — try
253     Операция — await ExtractChunksToFileAsync(outputFile, new ArraySegment<OutputChunk>(chunks, requestIdx, maxChunkIdx - requestIdx), cancellationToken)
255     Обработчик исключения — catch (OperationCanceledException)
257       Выбрасывает исключение — throw;
259     Обработчик исключения — catch (Exception ex)
261       Выбрасывает исключение — throw new StorageException($"Unable to extract {outputFile.FileInfo.FullName}: {ex.Message}", ex);
264   Записывает в requestIdx значение maxChunkIdx
```

<a id="sym-13660"></a>

## ExtractChunksToFileAsync

Source/Programs/Shared/EpicGames.Horde/Storage/BatchOutputWriter.cs, строка 268 · method

```
ExtractChunksToFileAsync(OutputFile outputFile, ArraySegment<OutputChunk> chunks, CancellationToken cancellationToken)
```

AST · строки 268–340

```
270 Объявляет — using PlatformFileLock? fileLock = await PlatformFileLock.CreateAsync(cancellationToken);
273 Объявляет — int remainingChunks = 0;
274 Область использования — await using (FileStream stream = outputFile.OpenStream())
276   Если outputFile.FileEntry.Length == 0 || !EnableOutput
279     Цикл — for (int idx = 0; idx < chunks.Count; idx++)
281       Записывает в remainingChunks значение outputFile.DecrementRemaining()
285   Иначе
287     Объявляет — using MemoryMappedFile memoryMappedFile = MemoryMappedFile.CreateFromFile(stream, null, outputFile.FileEntry.Length, MemoryMappedFileAccess.ReadWrite, HandleInheritability.None, false);
288     Объявляет — using MemoryMappedView memoryMappedView = CreateMemoryMappedView(memoryMappedFile, outputFile);
290     Цикл — for (int chunkIdx = 0; chunkIdx < chunks.Count; chunkIdx++)
292       Объявляет — OutputChunk chunk = chunks[chunkIdx];
293       Вызывает cancellationToken.ThrowIfCancellationRequested()
295       Если VerboseOutput
297         Вызывает _logger.LogInformation("Writing {File},{Offset} ({Source})", outputFile.Path, chunk.Offset, chunk.Source)
301       Объявляет — ReadOnlyMemory<byte> memory = chunk.Data;
302       Вызывает memory.CopyTo(memoryMappedView!.GetMemory(chunk.Offset, memory.Length))
305       Записывает в remainingChunks значение outputFile.DecrementRemaining()
306       Вызывает Interlocked.Add(ref _writtenBytes, memory.Length)
312 Если remainingChunks == 0
314   Если VerifyOutput
316     Объявляет — IoHash computedHash;
317     Область использования — using (Stream stream = outputFile.OpenStream())
319       Записывает в computedHash значение await IoHash.ComputeAsync(stream, cancellationToken)
321     Если computedHash != outputFile.FileEntry.Hash
323       Выбрасывает исключение — throw new InvalidDataException($"File {outputFile.Path} does not have correct hash after extract; expected {outputFile.FileEntry.Hash}, got {computedHash}.");
325     Вызывает _logger.LogDebug("Verified hash of {Path}: {Hash}", outputFile.Path, computedHash)
328   Вызывает outputFile.FileInfo.Refresh()
329   Вызывает FileEntry.SetPermissions(outputFile.FileInfo!, outputFile.FileEntry.Flags)
331   Если (outputFile.FileEntry.Flags & FileEntryFlags.HasModTime) != 0
333     Записывает в outputFile.FileInfo.LastWriteTimeUtc значение outputFile.FileEntry.ModTime
336   Вызывает Interlocked.Increment(ref _writtenFiles)
338   Операция — await outputFile.CompleteAsync(cancellationToken)
```

<a id="sym-13661"></a>

## CreateMemoryMappedView

Source/Programs/Shared/EpicGames.Horde/Storage/BatchOutputWriter.cs, строка 342 · method

```
CreateMemoryMappedView(MemoryMappedFile memoryMappedFile, OutputFile file)
```

AST · строки 342–354

```
344 Защищённый блок — try
346   Объявляет — MemoryMappedView view = new(memoryMappedFile, 0, file.FileEntry.Length);
347   Возвращает view
349   Обработчик исключения — catch (Exception ex)
351     Вызывает file.FileInfo.Refresh()
352     Выбрасывает исключение — throw new StorageException($"Unable to create mapped view of file (entry length: {file.FileEntry.Length}, file length: {file.FileInfo.Length}): {ex.Message}", ex);
```

<a id="sym-13662"></a>

## BlobAlias

Source/Programs/Shared/EpicGames.Horde/Storage/BlobAlias.cs, строка 13 · method

```
BlobAlias(IBlobRef Target, int Rank, ReadOnlyMemory<byte> Data)
```

Комментарий исходника

```
<summary>
Data for an alias in the storage system. An alias is a named weak reference to a node.
</summary>
<param name="Target">Handle to the target blob for the alias</param>
<param name="Rank">Rank for the alias</param>
<param name="Data">Data stored inline with the alias</param>
```

<a id="sym-13663"></a>

## BlobAliasLocator

Source/Programs/Shared/EpicGames.Horde/Storage/BlobAlias.cs, строка 21 · method

```
BlobAliasLocator(BlobLocator Target, int Rank, ReadOnlyMemory<byte> Data)
```

Комментарий исходника

```
<summary>
Data for an alias in the storage system. An alias is a named weak reference to a node.
</summary>
<param name="Target">Handle to the target blob for the alias</param>
<param name="Rank">Rank for the alias</param>
<param name="Data">Data stored inline with the alias</param>
```

<a id="sym-13664"></a>

## CanConvert

Source/Programs/Shared/EpicGames.Horde/Storage/BlobConverter.cs, строка 34 · method

```
CanConvert(Type typeToConvert)
```

Явное объявление · строки 34–34

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-13665"></a>

## Read

Source/Programs/Shared/EpicGames.Horde/Storage/BlobConverter.cs, строка 48 · method

```
Read(IBlobReader reader, BlobSerializerOptions options)
```

Явное объявление · строки 48–48

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-13666"></a>

## Write

Source/Programs/Shared/EpicGames.Horde/Storage/BlobConverter.cs, строка 53 · method

```
Write(IBlobWriter writer, T value, BlobSerializerOptions options)
```

Явное объявление · строки 53–53

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-13667"></a>

## BlobData

Source/Programs/Shared/EpicGames.Horde/Storage/BlobData.cs, строка 32 · method

```
BlobData(BlobType type, ReadOnlyMemory<byte> data, IReadOnlyList<IBlobRef> imports)
```

Границы Ctags · строки 32–37

```
34 Записывает в Type значение type
35 Записывает в Data значение data
36 Записывает в Imports значение imports
```

<a id="sym-13668"></a>

## Dispose

Source/Programs/Shared/EpicGames.Horde/Storage/BlobData.cs, строка 40 · method

```
Dispose()
```

AST · строки 40–44

```
42 Вызывает Dispose(true)
43 Вызывает GC.SuppressFinalize(this)
```

<a id="sym-13669"></a>

## Dispose

Source/Programs/Shared/EpicGames.Horde/Storage/BlobData.cs, строка 50 · method

```
Dispose(bool disposing)
```

AST · строки 50–52

```
51 Пустое тело функции.
```

<a id="sym-13670"></a>

## BlobDataWithOwner

Source/Programs/Shared/EpicGames.Horde/Storage/BlobData.cs, строка 65 · method

```
BlobDataWithOwner(BlobType type, ReadOnlyMemory<byte> data, IReadOnlyList<IBlobRef> imports, IDisposable owner)
```

Границы Ctags · строки 65–69

```
68 Записывает в _owner значение owner
```

<a id="sym-13671"></a>

## Dispose

Source/Programs/Shared/EpicGames.Horde/Storage/BlobData.cs, строка 72 · method

```
Dispose(bool disposing)
```

AST · строки 72–80

```
74 Вызывает base.Dispose(disposing)
76 Если disposing
78   Вызывает _owner.Dispose()
```

<a id="sym-13672"></a>

## BlobLocator

Source/Programs/Shared/EpicGames.Horde/Storage/BlobLocator.cs, строка 38 · method

```
BlobLocator(string path)
```

AST файла · строки 38–38

```
38 Результат выражения — _path = new Utf8String(path)
```

<a id="sym-13673"></a>

## BlobLocator

Source/Programs/Shared/EpicGames.Horde/Storage/BlobLocator.cs, строка 45 · method

```
BlobLocator(BlobLocator outer, string fragment)
```

Границы Ctags · строки 45–48

```
47 Пустое тело функции.
```

<a id="sym-13674"></a>

## BlobLocator

Source/Programs/Shared/EpicGames.Horde/Storage/BlobLocator.cs, строка 55 · method

```
BlobLocator(BlobLocator outer, ReadOnlySpan<byte> fragment)
```

Границы Ctags · строки 55–62

```
57 Объявляет — byte[] buffer = new byte[outer._path.Length + 1 + fragment.Length];
58 Вызывает outer._path.Span.CopyTo(buffer)
59 Записывает в buffer[outer._path.Length] значение (byte)'#'
60 Вызывает fragment.CopyTo(buffer.AsSpan(outer._path.Length + 1))
61 Записывает в _path значение new Utf8String(buffer)
```

<a id="sym-13675"></a>

## IsValid

Source/Programs/Shared/EpicGames.Horde/Storage/BlobLocator.cs, строка 67 · method

```
IsValid()
```

AST · строки 67–67

```
67 Результат выражения — !_path.IsEmpty
```

<a id="sym-13676"></a>

## CanUnwrap

Source/Programs/Shared/EpicGames.Horde/Storage/BlobLocator.cs, строка 96 · method

```
CanUnwrap()
```

AST · строки 96–96

```
96 Результат выражения — _path.IndexOf('#') != -1
```

<a id="sym-13677"></a>

## TryUnwrap

Source/Programs/Shared/EpicGames.Horde/Storage/BlobLocator.cs, строка 104 · method

```
TryUnwrap(out BlobLocator baseLocator, out Utf8String fragment)
```

AST · строки 104–119

```
106 Объявляет — int hashIdx = _path.LastIndexOf('#');
107 Если hashIdx == -1
109   Записывает в baseLocator значение this
110   Записывает в fragment значение default
111   Возвращает false
114 Иначе
115   Записывает в baseLocator значение new BlobLocator(_path.Slice(0, hashIdx))
116   Записывает в fragment значение _path.Slice(hashIdx + 1)
117   Возвращает true
```

<a id="sym-13678"></a>

## WithinFolder

Source/Programs/Shared/EpicGames.Horde/Storage/BlobLocator.cs, строка 126 · method

```
WithinFolder(Utf8String folderName)
```

AST · строки 126–130

```
128 Объявляет — Utf8String path = Path;
129 Возвращает path.Length > folderName.Length && path.StartsWith(folderName) && path[folderName.Length] == '/'
```

<a id="sym-13679"></a>

## GetHashCode

Source/Programs/Shared/EpicGames.Horde/Storage/BlobLocator.cs, строка 136 · method

```
GetHashCode()
```

AST · строки 136–136

```
136 Результат выражения — _path.GetHashCode()
```

<a id="sym-13680"></a>

## ToString

Source/Programs/Shared/EpicGames.Horde/Storage/BlobLocator.cs, строка 142 · method

```
ToString()
```

AST · строки 142–142

```
142 Результат выражения — _path.ToString()
```

<a id="sym-13681"></a>

## operator ==

Source/Programs/Shared/EpicGames.Horde/Storage/BlobLocator.cs, строка 145 · method

```
operator ==(BlobLocator left, BlobLocator right)
```

Комментарий исходника

```
<inheritdoc/>
```

<a id="sym-13682"></a>

## operator !=

Source/Programs/Shared/EpicGames.Horde/Storage/BlobLocator.cs, строка 148 · method

```
operator !=(BlobLocator left, BlobLocator right)
```

Комментарий исходника

```
<inheritdoc/>
```

<a id="sym-13683"></a>

## Read

Source/Programs/Shared/EpicGames.Horde/Storage/BlobLocator.cs, строка 194 · method

```
Read(ref Utf8JsonReader reader, Type typeToConvert, JsonSerializerOptions options)
```

AST · строки 194–194

```
194 Результат выражения — new(new Utf8String(reader.GetUtf8String().ToArray()))
```

<a id="sym-13684"></a>

## Write

Source/Programs/Shared/EpicGames.Horde/Storage/BlobLocator.cs, строка 197 · method

```
Write(Utf8JsonWriter writer, BlobLocator value, JsonSerializerOptions options)
```

AST · строки 197–197

```
197 Результат выражения — writer.WriteStringValue(value.ToString())
```

<a id="sym-13685"></a>

## BlobRequest

Source/Programs/Shared/EpicGames.Horde/Storage/BlobPipeline.cs, строка 19 · method

```
BlobRequest(IBlobRef Handle, TUserData UserData)
```

Комментарий исходника

```
<summary>
Request to read a blob from storage
</summary>
```

<a id="sym-13686"></a>

## BlobResponse

Source/Programs/Shared/EpicGames.Horde/Storage/BlobPipeline.cs, строка 24 · method

```
BlobResponse(BlobData BlobData, TUserData UserData)
```

Границы Ctags · строки 24–29

```
27 Вложенное определение — public void Dispose()
```

<a id="sym-13687"></a>

## BlobResponseBatch

Source/Programs/Shared/EpicGames.Horde/Storage/BlobPipeline.cs, строка 34 · method

```
BlobResponseBatch(BlobResponse<TUserData>[] Responses)
```

Границы Ctags · строки 34–44

```
37 Вложенное определение — public void Dispose()
```

<a id="sym-13688"></a>

## BlobPipeline

Source/Programs/Shared/EpicGames.Horde/Storage/BlobPipeline.cs, строка 86 · method

```
BlobPipeline()
```

Границы Ctags · строки 86–88

```
88 Пустое тело функции.
```

<a id="sym-13689"></a>

## BlobPipeline

Source/Programs/Shared/EpicGames.Horde/Storage/BlobPipeline.cs, строка 93 · method

```
BlobPipeline(BlobPipelineOptions options)
```

Границы Ctags · строки 93–103

```
95 Записывает в _options значение options
97 Записывает в _requestChannel значение Channel.CreateUnbounded<BlobRequest<TUserData>>()
98 Записывает в _requestBatchChannel значение Channel.CreateUnbounded<BlobRequest<TUserData>[]>()
99 Записывает в _responseBatchChannel значение Channel.CreateBounded<BlobResponseBatch<TUserData>>(new BoundedChannelOptions(options.ResponseBufferSize) { FullMode = BoundedChannelFullMode.Wait })
101 Вызывает _tasks.Add(Task.Run(() => BatchLoopAsync(_cancellationTokenSource.Token), _cancellationTokenSource.Token))
102 Вызывает _tasks.Add(Task.Run(() => FetchLoopAsync(_cancellationTokenSource.Token), _cancellationTokenSource.Token))
```

<a id="sym-13690"></a>

## DisposeAsync

Source/Programs/Shared/EpicGames.Horde/Storage/BlobPipeline.cs, строка 106 · method

```
DisposeAsync()
```

AST · строки 106–128

```
108 Если _tasks.Count > 0
110   Операция — await _cancellationTokenSource.CancelAsync()
111   Защищённый блок — try
113     Операция — await Task.WhenAll(_tasks)
115     Обработчик исключения — catch (OperationCanceledException)
118   Вызывает _tasks.Clear()
121 Вызывает _cancellationTokenSource.Dispose()
123 Объявляет — BlobResponseBatch<TUserData>? batch;
124 Цикл с условием — while (_responseBatchChannel.Reader.TryRead(out batch))
126   Вызывает batch.Dispose()
```

<a id="sym-13691"></a>

## Add

Source/Programs/Shared/EpicGames.Horde/Storage/BlobPipeline.cs, строка 134 · method

```
Add(BlobRequest<TUserData> request)
```

AST · строки 134–140

```
136 Если !_requestChannel.Writer.TryWrite(request)
138   Выбрасывает исключение — throw new InvalidOperationException("Cannot write request to channel");
```

<a id="sym-13692"></a>

## AddSource

Source/Programs/Shared/EpicGames.Horde/Storage/BlobPipeline.cs, строка 146 · method

```
AddSource(Func<CancellationToken, IAsyncEnumerator<BlobRequest<TUserData>>> factory)
```

AST · строки 146–150

```
148 Вызывает AdjustWriterCount(1)
149 Вызывает _tasks.Add(Task.Run(() => CopyToRequestChannelAsync(factory, _cancellationTokenSource.Token), _cancellationTokenSource.Token))
```

<a id="sym-13693"></a>

## CopyToRequestChannelAsync

Source/Programs/Shared/EpicGames.Horde/Storage/BlobPipeline.cs, строка 152 · method

```
CopyToRequestChannelAsync(Func<CancellationToken, IAsyncEnumerator<BlobRequest<TUserData>>> factory, CancellationToken cancellationToken)
```

AST · строки 152–160

```
154 Объявляет — await using IAsyncEnumerator<BlobRequest<TUserData>> source = factory(cancellationToken);
155 Цикл с условием — while (await source.MoveNextAsync())
157   Операция — await _requestChannel.Writer.WriteAsync(source.Current, cancellationToken)
159 Вызывает AdjustWriterCount(-1)
```

<a id="sym-13694"></a>

## FinishAdding

Source/Programs/Shared/EpicGames.Horde/Storage/BlobPipeline.cs, строка 165 · method

```
FinishAdding()
```

AST · строки 165–172

```
167 Если !_writerFinished
169   Вызывает AdjustWriterCount(-1)
170   Записывает в _writerFinished значение true
```

<a id="sym-13695"></a>

## AdjustWriterCount

Source/Programs/Shared/EpicGames.Horde/Storage/BlobPipeline.cs, строка 174 · method

```
AdjustWriterCount(int delta)
```

AST · строки 174–192

```
176 Цикл — for (; ; )
178   Объявляет — int writerCount = Interlocked.CompareExchange(ref _writerCount, 0, 0);
179   Если writerCount == 0
181     Выбрасывает исключение — throw new InvalidOperationException("Reading has already been marked complete");
183   Если Interlocked.CompareExchange(ref _writerCount, writerCount + delta, writerCount) == writerCount
185     Если writerCount + delta == 0
187       Вызывает _requestChannel.Writer.TryComplete()
189     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-13696"></a>

## BundleRequest

Source/Programs/Shared/EpicGames.Horde/Storage/BlobPipeline.cs, строка 194 · method

```
BundleRequest(BundleHandle BundleHandle, int PacketOffset, int ExportIdx, BlobRequest<TUserData> OriginalRequest)
```

Явное объявление · строки 194–194

```
194 Первичный конструктор типа BundleRequest. При создании экземпляра передаются параметры (BundleHandle BundleHandle, int PacketOffset, int ExportIdx, BlobRequest<TUserData> OriginalRequest). Вид объявления — record_declaration.
```

<a id="sym-13697"></a>

## BundleBatchRequest

Source/Programs/Shared/EpicGames.Horde/Storage/BlobPipeline.cs, строка 195 · method

```
BundleBatchRequest(BundleHandle BundleHandle, List<BundleRequest> Requests)
```

Явное объявление · строки 195–195

```
195 Первичный конструктор типа BundleBatchRequest. При создании экземпляра передаются параметры (BundleHandle BundleHandle, List<BundleRequest> Requests). Вид объявления — record_declaration.
```

<a id="sym-13698"></a>

## BatchLoopAsync

Source/Programs/Shared/EpicGames.Horde/Storage/BlobPipeline.cs, строка 197 · method

```
BatchLoopAsync(CancellationToken cancellationToken)
```

AST · строки 197–248

```
199 Объявляет — int queueLength = 0;
200 Объявляет — Queue<BundleBatchRequest> bundleBatchQueue = new();
201 Объявляет — Dictionary<BundleHandle, BundleBatchRequest> bundleHandleToBatch = [];
203 Цикл — for (; ; )
206   Цикл — for (; ; )
208     Объявляет — BlobRequest<TUserData>? request;
209     Если _requestChannel.Reader.TryRead(out request)
211       Если TryAddBundleRequest(request, bundleBatchQueue, bundleHandleToBatch)
213         Операция — queueLength++
216       Иначе
217         Операция — await _requestBatchChannel.Writer.WriteAsync([request], cancellationToken)
221     Иначе
222       Если queueLength > _options.FlushBatchLength
224         Выходит из ближайшего цикла или switch — break;
226       Если !await _requestChannel.Reader.WaitToReadAsync(cancellationToken)
228         Выходит из ближайшего цикла или switch — break;
234   Если queueLength == 0
236     Вызывает _requestBatchChannel.Writer.TryComplete()
237     Выходит из ближайшего цикла или switch — break;
241   Объявляет — BundleBatchRequest exportBatch = bundleBatchQueue.Dequeue();
242   Обновляет queueLength операцией -= с exportBatch.Requests.Count
243   Вызывает bundleHandleToBatch.Remove(exportBatch.BundleHandle)
245   Объявляет — BlobRequest<TUserData>[] chunkBatch = [.. exportBatch.Requests.OrderBy(x => x.PacketOffset).ThenBy(x => x.ExportIdx).Select(x => x.OriginalRequest)];
246   Операция — await _requestBatchChannel.Writer.WriteAsync(chunkBatch, cancellationToken)
```

<a id="sym-13699"></a>

## TryAddBundleRequest

Source/Programs/Shared/EpicGames.Horde/Storage/BlobPipeline.cs, строка 250 · method

```
TryAddBundleRequest(BlobRequest<TUserData> request, Queue<BundleBatchRequest> bundleBatchQueue, Dictionary<BundleHandle, BundleBatchRequest> bundleHandleToBatch)
```

AST · строки 250–275

```
252 Объявляет — ExportHandle? exportHandle = request.Handle.Innermost as ExportHandle;
253 Если exportHandle == null
255   Возвращает false
258 Объявляет — FlushedPacketHandle? packetHandle = exportHandle.Packet as FlushedPacketHandle;
259 Если packetHandle == null
261   Возвращает false
264 Объявляет — BundleBatchRequest? bundleBatchRequest;
265 Если !bundleHandleToBatch.TryGetValue(packetHandle.Bundle, out bundleBatchRequest)
267   Записывает в bundleBatchRequest значение new BundleBatchRequest(packetHandle.Bundle, [])
268   Вызывает bundleBatchQueue.Enqueue(bundleBatchRequest)
269   Вызывает bundleHandleToBatch.Add(packetHandle.Bundle, bundleBatchRequest)
272 Объявляет — BundleRequest bundleRequest = new(packetHandle.Bundle, packetHandle.PacketOffset, exportHandle.ExportIdx, request);
273 Вызывает bundleBatchRequest.Requests.Add(bundleRequest)
274 Возвращает true
```

<a id="sym-13700"></a>

## FetchLoopAsync

Source/Programs/Shared/EpicGames.Horde/Storage/BlobPipeline.cs, строка 277 · method

```
FetchLoopAsync(CancellationToken cancellationToken)
```

AST · строки 277–294

```
279 Защищённый блок — try
281   Объявляет — List<Task> tasks = [];
282   Цикл — for (int idx = 0; idx < _options.NumFetchTasks; idx++)
284     Вызывает tasks.Add(Task.Run(() => FetchWorkerAsync(cancellationToken), cancellationToken))
286   Операция — await Task.WhenAll(tasks)
288   Вызывает _responseBatchChannel.Writer.TryComplete()
290   Обработчик исключения — catch (Exception ex)
292     Вызывает _responseBatchChannel.Writer.TryComplete(ex)
```

<a id="sym-13701"></a>

## FetchWorkerAsync

Source/Programs/Shared/EpicGames.Horde/Storage/BlobPipeline.cs, строка 296 · method

```
FetchWorkerAsync(CancellationToken cancellationToken)
```

AST · строки 296–316

```
298 Цикл с условием — while (await _requestBatchChannel.Reader.WaitToReadAsync(cancellationToken))
300   Объявляет — BlobRequest<TUserData>[]? requestBatch;
301   Если _requestBatchChannel.Reader.TryRead(out requestBatch)
303     Объявляет — BlobResponse<TUserData>[] responseBatch = new BlobResponse<TUserData>[requestBatch.Length];
304     Цикл — for (int idx = 0; idx < requestBatch.Length; idx++)
306       Объявляет — BlobRequest<TUserData> request = requestBatch[idx];
307       Объявляет — BlobData blobData = await requestBatch[idx].Handle.ReadBlobDataAsync(cancellationToken);
308       Объявляет — BlobResponse<TUserData> response = new(blobData, request.UserData);
309       Записывает в responseBatch[idx] значение response
311     Операция — #pragma warning disable CA2000
312     Операция — await _responseBatchChannel.Writer.WriteAsync(new BlobResponseBatch<TUserData>(responseBatch), cancellationToken)
313     Операция — #pragma warning restore CA2000
```

<a id="sym-13702"></a>

## ReadAllAsync

Source/Programs/Shared/EpicGames.Horde/Storage/BlobPipeline.cs, строка 322 · method

```
ReadAllAsync([EnumeratorCancellation] CancellationToken cancellationToken = default)
```

AST · строки 322–348

```
324 Цикл с условием — while (await WaitToReadAsync(cancellationToken))
326   Операция — #pragma warning disable CA2000
327   Объявляет — BlobResponseBatch<TUserData>? batch;
328   Если TryReadBatch(out batch)
330     Объявляет — int idx = 0;
331     Защищённый блок — try
333       Цикл — for (; idx < batch.Responses.Length; idx++)
335         Передаёт управление итератору — yield return batch.Responses[idx];
338     finally
340       Цикл — for (; idx < batch.Responses.Length; idx++)
342         Вызывает batch.Responses[idx].Dispose()
346   Операция — #pragma warning restore CA2000
```

<a id="sym-13703"></a>

## Deserialize

Source/Programs/Shared/EpicGames.Horde/Storage/BlobSerializer.cs, строка 25 · method

```
Deserialize(BlobData blobData, BlobSerializerOptions? options = null)
```

AST · строки 25–30

```
27 Обновляет options операцией ??= с BlobSerializerOptions.Default
28 Объявляет — BlobReader reader = new(blobData, options);
29 Возвращает options.GetConverter<T>().Read(reader, options)
```

<a id="sym-13704"></a>

## Serialize

Source/Programs/Shared/EpicGames.Horde/Storage/BlobSerializer.cs, строка 40 · method

```
Serialize(IBlobWriter writer, T value, BlobSerializerOptions? options = null)
```

AST · строки 40–44

```
42 Обновляет options операцией ??= с BlobSerializerOptions.Default
43 Возвращает options.GetConverter<T>().Write(writer, value, options)
```

<a id="sym-13705"></a>

## FreezableList

Source/Programs/Shared/EpicGames.Horde/Storage/BlobSerializer.cs, строка 57 · method

```
FreezableList(BlobSerializerOptions owner)
```

Границы Ctags · строки 57–61

```
59 Записывает в _owner значение owner
60 Записывает в _list значение []
```

<a id="sym-13706"></a>

## Add

Source/Programs/Shared/EpicGames.Horde/Storage/BlobSerializer.cs, строка 76 · method

```
Add(T item)
```

AST · строки 76–80

```
78 Вызывает _owner.CheckMutable()
79 Вызывает _list.Add(item)
```

<a id="sym-13707"></a>

## Clear

Source/Programs/Shared/EpicGames.Horde/Storage/BlobSerializer.cs, строка 82 · method

```
Clear()
```

AST · строки 82–86

```
84 Вызывает _owner.CheckMutable()
85 Вызывает _list.Clear()
```

<a id="sym-13708"></a>

## CopyTo

Source/Programs/Shared/EpicGames.Horde/Storage/BlobSerializer.cs, строка 89 · method

```
CopyTo(T[] array, int arrayIndex)
```

AST · строки 89–89

```
89 Результат выражения — _list.CopyTo(array, arrayIndex)
```

<a id="sym-13709"></a>

## GetEnumerator

Source/Programs/Shared/EpicGames.Horde/Storage/BlobSerializer.cs, строка 90 · method

```
GetEnumerator()
```

AST · строки 90–90

```
90 Результат выражения — _list.GetEnumerator()
```

<a id="sym-13710"></a>

## Insert

Source/Programs/Shared/EpicGames.Horde/Storage/BlobSerializer.cs, строка 93 · method

```
Insert(int index, T item)
```

AST · строки 93–97

```
95 Вызывает _owner.CheckMutable()
96 Вызывает _list.Insert(index, item)
```

<a id="sym-13711"></a>

## Remove

Source/Programs/Shared/EpicGames.Horde/Storage/BlobSerializer.cs, строка 99 · method

```
Remove(T item)
```

AST · строки 99–103

```
101 Вызывает _owner.CheckMutable()
102 Возвращает _list.Remove(item)
```

<a id="sym-13712"></a>

## RemoveAt

Source/Programs/Shared/EpicGames.Horde/Storage/BlobSerializer.cs, строка 105 · method

```
RemoveAt(int index)
```

AST · строки 105–109

```
107 Вызывает _owner.CheckMutable()
108 Вызывает _list.RemoveAt(index)
```

<a id="sym-13713"></a>

## IEnumerable.GetEnumerator

Source/Programs/Shared/EpicGames.Horde/Storage/BlobSerializer.cs, строка 111 · method

```
IEnumerable.GetEnumerator()
```

AST C# · строки 111–111

```
111 Результат выражения — _list.GetEnumerator()
```

<a id="sym-13714"></a>

## BlobSerializerOptions

Source/Programs/Shared/EpicGames.Horde/Storage/BlobSerializer.cs, строка 134 · method

```
BlobSerializerOptions()
```

Границы Ctags · строки 134–137

```
136 Записывает в _converters значение new FreezableList<BlobConverter>(this)
```

<a id="sym-13715"></a>

## CheckMutable

Source/Programs/Shared/EpicGames.Horde/Storage/BlobSerializer.cs, строка 139 · method

```
CheckMutable()
```

AST · строки 139–145

```
141 Если _readOnly
143   Выбрасывает исключение — throw new NotSupportedException("Options instance is read-only");
```

<a id="sym-13716"></a>

## CreateDefaultOptions

Source/Programs/Shared/EpicGames.Horde/Storage/BlobSerializer.cs, строка 147 · method

```
CreateDefaultOptions()
```

AST · строки 147–152

```
149 Объявляет — BlobSerializerOptions options = new();
150 Вызывает options.MakeReadOnly()
151 Возвращает options
```

<a id="sym-13717"></a>

## MakeReadOnly

Source/Programs/Shared/EpicGames.Horde/Storage/BlobSerializer.cs, строка 158 · method

```
MakeReadOnly()
```

AST · строки 158–158

```
158 Результат выражения — _readOnly = true
```

<a id="sym-13718"></a>

## GetConverter

Source/Programs/Shared/EpicGames.Horde/Storage/BlobSerializer.cs, строка 163 · method

```
GetConverter()
```

AST · строки 163–166

```
165 Возвращает (BlobConverter<T>)_cachedConverters.GetOrAdd(typeof(T), CreateConverter)
```

<a id="sym-13719"></a>

## CreateConverter

Source/Programs/Shared/EpicGames.Horde/Storage/BlobSerializer.cs, строка 168 · method

```
CreateConverter(Type type)
```

AST · строки 168–178

```
170 Перебор — foreach (BlobConverter converter in Converters)
172   Если converter.CanConvert(type)
174     Возвращает converter
177 Возвращает s_cachedDefaultConverters.GetOrAdd(type, s_createDefaultConverter)
```

<a id="sym-13720"></a>

## CreateDefaultConverter

Source/Programs/Shared/EpicGames.Horde/Storage/BlobSerializer.cs, строка 180 · method

```
CreateDefaultConverter(Type type)
```

AST · строки 180–193

```
182 Объявляет — BlobConverterAttribute? attribute = type.GetCustomAttribute<BlobConverterAttribute>();
183 Если attribute != null
185   Объявляет — Type converterType = attribute.ConverterType;
186   Если converterType.IsGenericTypeDefinition
188     Записывает в converterType значение converterType.MakeGenericType(type.GetGenericArguments())
190   Возвращает (BlobConverter)Activator.CreateInstance(converterType)!
192 Выбрасывает исключение — throw new NotSupportedException($"No converter is available to handle type {type.Name}");
```

<a id="sym-13721"></a>

## Create

Source/Programs/Shared/EpicGames.Horde/Storage/BlobSerializer.cs, строка 199 · method

```
Create(HordeApiVersion version)
```

AST · строки 199–205

```
201 Объявляет — BlobSerializerOptions options = new();
202 Вызывает options.Converters.Add(new InteriorChunkedDataNodeConverter(version))
203 Вызывает options.Converters.Add(new DirectoryNodeConverter(version))
204 Возвращает options
```

<a id="sym-13722"></a>

## ReadBlobAsync

Source/Programs/Shared/EpicGames.Horde/Storage/BlobSerializer.cs, строка 220 · method

```
ReadBlobAsync(this IBlobRef handle, BlobSerializerOptions? options = null, CancellationToken cancellationToken = default)
```

AST · строки 220–224

```
222 Объявляет — using BlobData data = await handle.ReadBlobDataAsync(cancellationToken);
223 Возвращает BlobSerializer.Deserialize<T>(data, options)
```

<a id="sym-13723"></a>

## ReadBlobAsync

Source/Programs/Shared/EpicGames.Horde/Storage/BlobSerializer.cs, строка 232 · method

```
ReadBlobAsync(this IBlobRef<T> handle, CancellationToken cancellationToken = default)
```

AST · строки 232–236

```
234 Объявляет — using BlobData data = await handle.ReadBlobDataAsync(cancellationToken);
235 Возвращает BlobSerializer.Deserialize<T>(data, handle.SerializerOptions)
```

<a id="sym-13724"></a>

## ReadBlobAsync

Source/Programs/Shared/EpicGames.Horde/Storage/BlobSerializer.cs, строка 244 · method

```
ReadBlobAsync(this IHashedBlobRef<T> handle, CancellationToken cancellationToken = default)
```

AST · строки 244–248

```
246 Объявляет — using BlobData data = await handle.ReadBlobDataAsync(cancellationToken);
247 Возвращает BlobSerializer.Deserialize<T>(data, handle.SerializerOptions)
```

<a id="sym-13725"></a>

## WriteBlobAsync

Source/Programs/Shared/EpicGames.Horde/Storage/BlobSerializer.cs, строка 257 · method

```
WriteBlobAsync(this IBlobWriter writer, T value, CancellationToken cancellationToken = default)
```

AST · строки 257–261

```
259 Объявляет — BlobType blobType = BlobSerializer.Serialize<T>(writer, value, writer.Options);
260 Возвращает await writer.CompleteAsync<T>(blobType, cancellationToken)
```

<a id="sym-13726"></a>

## BlobType

Source/Programs/Shared/EpicGames.Horde/Storage/BlobType.cs, строка 14 · method

```
BlobType(Guid Guid, int Version)
```

AST · строки 14–51

```
25 Инициализирует — : this(Guid.Parse(guid), version)
26 Пустое тело функции.
```

<a id="sym-13727"></a>

## BundleSignature

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/Bundle.cs, строка 73 · method

```
BundleSignature(BundleVersion Version, int HeaderLength)
```

Границы Ctags · строки 73–123

```
78 Объявляет — public const int NumBytes = 8;
85 Вложенное определение — public static BundleSignature Read(ReadOnlySpan<byte> span)
104 Вложенное определение — public void Write(Span<byte> span)
```

<a id="sym-13728"></a>

## BundlePageCacheKey

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/BundleCache.cs, строка 46 · method

```
BundlePageCacheKey(BundleHandle Bundle, int Index)
```

Границы Ctags · строки 46–50

```
48 Вложенное определение — public override string ToString()
```

<a id="sym-13729"></a>

## BundleCache

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/BundleCache.cs, строка 109 · method

```
BundleCache()
```

Границы Ctags · строки 109–112

```
111 Пустое тело функции.
```

<a id="sym-13730"></a>

## BundleCache

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/BundleCache.cs, строка 118 · method

```
BundleCache(BundleCacheOptions options)
```

Границы Ctags · строки 118–121

```
120 Пустое тело функции.
```

<a id="sym-13731"></a>

## BundleCache

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/BundleCache.cs, строка 128 · method

```
BundleCache(BundleCacheOptions options, IMemoryAllocator<byte> innerAllocator)
```

Границы Ctags с фрагментами · строки 128–166

```
130 Записывает в _options значение options
131 Ветка препроцессора — #if DEBUG
132   Записывает в innerAllocator значение new TrackingMemoryAllocator(innerAllocator)
134 Записывает в Allocator значение innerAllocator
136 Вызывает _packetReaderCache = new ConcurrentLruBuilder<PacketReaderCacheKey, PacketReader>() .WithCapacity(_options.PacketReaderCount) .WithAtomicGetOrAdd() #if TRACE .WithMetrics() #endif .AsAsyncCache() .AsScopedCache() .Build()
146 Вызывает _bundlePageCache = new ConcurrentLruBuilder<BundlePageCacheKey, IReadOnlyMemoryOwner<byte>>() .WithCapacity(_options.BundlePageCount) .WithAtomicGetOrAdd() #if TRACE .WithMetrics() #endif .AsAsyncCache() .AsScopedCache() .Build()
156 Если options.HeaderCacheSize > 0
158   Записывает в _headerCache значение new MemoryCache(new MemoryCacheOptions { SizeLimit = options.HeaderCacheSize })
160 Если options.PacketCacheSize > 0
162   Записывает в _packetCache значение new MemoryCache(new MemoryCacheOptions { SizeLimit = options.PacketCacheSize })
165 Записывает в _writeSemaphore значение new SemaphoreSlim(64)
```

<a id="sym-13732"></a>

## DisposeAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/BundleCache.cs, строка 169 · method

```
DisposeAsync()
```

AST · строки 169–182

```
171 Вызывает WriteSemaphore.Dispose()
173 Вызывает _packetReaderCache.Clear()
174 Вызывает _bundlePageCache.Clear()
176 Вызывает _headerCache?.Dispose()
177 Вызывает _packetCache?.Dispose()
179 Вызывает _cancellationSource.Dispose()
181 Возвращает default
```

<a id="sym-13733"></a>

## GetStats

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/BundleCache.cs, строка 187 · method

```
GetStats(StorageStats stats)
```

AST · строки 187–202

```
189 Объявляет — Optional<ICacheMetrics> packetMetrics = PacketReaderCache.Metrics;
190 Если packetMetrics.Value != null
192   Вызывает stats.Add("bundle.packet_cache.hits", packetMetrics.Value.Hits)
193   Вызывает stats.Add("bundle.packet_cache.misses", packetMetrics.Value.Misses)
196 Объявляет — Optional<ICacheMetrics> bundleMetrics = BundlePageCache.Metrics;
197 Если bundleMetrics.Value != null
199   Вызывает stats.Add("bundle.bundle_cache.hits", bundleMetrics.Value.Hits)
200   Вызывает stats.Add("bundle.bundle_cache.misses", bundleMetrics.Value.Misses)
```

<a id="sym-13734"></a>

## GetEncodedPacketCacheKey

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/BundleCache.cs, строка 229 · method

```
GetEncodedPacketCacheKey(BlobLocator locator, int packetIdx)
```

AST · строки 229–229

```
229 Результат выражения — $"encoded-packet:{locator}#{packetIdx}"
```

<a id="sym-13735"></a>

## GetDecodedPacketCacheKey

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/BundleCache.cs, строка 230 · method

```
GetDecodedPacketCacheKey(BlobLocator locator, int packetIdx)
```

AST · строки 230–230

```
230 Результат выражения — $"decoded-packet:{locator}#{packetIdx}"
```

<a id="sym-13736"></a>

## AddCachedHeader

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/BundleCache.cs, строка 235 · method

```
AddCachedHeader(BlobLocator locator, Bundles.V1.BundleInfo bundleInfo)
```

AST · строки 235–238

```
237 Вызывает AddCachedValue(_headerCache, GetBundleInfoCacheKey(locator), bundleInfo, bundleInfo.HeaderLength)
```

<a id="sym-13737"></a>

## TryGetCachedHeader

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/BundleCache.cs, строка 243 · method

```
TryGetCachedHeader(BlobLocator locator, [NotNullWhen(true)] out Bundles.V1.BundleInfo? bundleInfo)
```

AST · строки 243–246

```
245 Возвращает TryGetCachedValue(_headerCache, GetBundleInfoCacheKey(locator), out bundleInfo)
```

<a id="sym-13738"></a>

## AddCachedEncodedPacket

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/BundleCache.cs, строка 251 · method

```
AddCachedEncodedPacket(BlobLocator locator, int packetIdx, ReadOnlyMemory<byte> data)
```

AST · строки 251–254

```
253 Вызывает AddCachedValue(_packetCache, GetEncodedPacketCacheKey(locator, packetIdx), data, data.Length)
```

<a id="sym-13739"></a>

## TryGetCachedEncodedPacket

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/BundleCache.cs, строка 259 · method

```
TryGetCachedEncodedPacket(BlobLocator locator, int packetIdx, out ReadOnlyMemory<byte> data)
```

AST · строки 259–262

```
261 Возвращает TryGetCachedValue(_packetCache, GetEncodedPacketCacheKey(locator, packetIdx), out data)
```

<a id="sym-13740"></a>

## AddCachedDecodedPacket

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/BundleCache.cs, строка 267 · method

```
AddCachedDecodedPacket(BlobLocator locator, int packetIdx, ReadOnlyMemory<byte> data)
```

AST · строки 267–270

```
269 Вызывает AddCachedValue(_packetCache, GetDecodedPacketCacheKey(locator, packetIdx), data, data.Length)
```

<a id="sym-13741"></a>

## TryGetCachedDecodedPacket

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/BundleCache.cs, строка 275 · method

```
TryGetCachedDecodedPacket(BlobLocator locator, int packetIdx, out ReadOnlyMemory<byte> data)
```

AST · строки 275–278

```
277 Возвращает TryGetCachedValue(_packetCache, GetDecodedPacketCacheKey(locator, packetIdx), out data)
```

<a id="sym-13742"></a>

## Compress

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/BundleCompression.cs, строка 62 · method

```
Compress(BundleCompressionFormat format, ReadOnlyMemory<byte> input)
```

AST · строки 62–67

```
64 Объявляет — ArrayMemoryWriter writer = new(0);
65 Вызывает Compress(format, input, writer)
66 Возвращает writer.WrittenMemory.ToArray()
```

<a id="sym-13743"></a>

## Compress

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/BundleCompression.cs, строка 76 · method

```
Compress(BundleCompressionFormat format, ReadOnlyMemory<byte> input, IMemoryWriter writer)
```

AST · строки 76–148

```
78 Выбор ветви — switch (format)
79   Операция — { case BundleCompressionFormat.None: { writer.WriteFixedLengthBytes(input.Span); return input.Length; } case BundleCompressionFormat.LZ4: { int maxSize = LZ4Codec.MaximumOutputSize(input.Length); Span<byte> buffer = writer.GetSpan(maxSize); int encodedLength = LZ4Codec.Encode(input.Span, buffer); writer.Advance(encodedLength); return encodedLength; } case BundleCompressionFormat.Gzip: { using MemoryStream outputStream = new(input.Length); using (GZipStream gzipStream = new(outputStream, CompressionLevel.Fastest, true)) { gzipStream.Write(input.Span); } writer.WriteFixedLengthBytes(outputStream.ToArray()); return (int)outputStream.Length; } case BundleCompressionFormat.Oodle: { int maxSize = Oodle.MaximumOutputSize(OodleCompressorType.Selkie, input.Length); Span<byte> outputSpan = writer.GetSpan(maxSize); int encodedLength = Oodle.Compress(OodleCompressorType.Selkie, input.Span, outputSpan, OodleCompressionLevel.Normal); writer.Advance(encodedLength); return encodedLength; } case BundleCompressionFormat.Brotli: { int maxSize = BrotliEncoder.GetMaxCompressedLength(input.Length); Span<byte> buffer = writer.GetSpan(maxSize); if (!BrotliEncoder.TryCompress(input.Span, buffer, out int encodedLength)) { throw new InvalidOperationException("Unable to compress data using Brotli"); } writer.Advance(encodedLength); return encodedLength; } case BundleCompressionFormat.Zstd: { int maxSize = ZstdCompressor.GetCompressBound(input.Length); using ZstdCompressor compressor = new(); Span<byte> buffer = writer.GetSpan(maxSize); if (!compressor.TryWrap(input.Span, buffer, out int encodedLength)) { throw new InvalidOperationException("Unable to compress data using Zstd"); } writer.Advance(encodedLength); return encodedLength; } default: throw new InvalidDataException($"Invalid compression format '{(int)format}'"); }
```

<a id="sym-13744"></a>

## Decompress

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/BundleCompression.cs, строка 156 · method

```
Decompress(BundleCompressionFormat format, ReadOnlyMemory<byte> input, Memory<byte> output)
```

AST · строки 156–223

```
158 Выбор ветви — switch (format)
159   Операция — { case BundleCompressionFormat.None: input.CopyTo(output); break; case BundleCompressionFormat.LZ4: { int length = LZ4Codec.Decode(input.Span, output.Span); if (length != output.Length) { throw new InvalidDataException($"Decoded data is shorter than expected (expected {output.Length} bytes, got {length} bytes)"); } break; } case BundleCompressionFormat.Gzip: { using ReadOnlyMemoryStream inputStream = new(input); using GZipStream inflatedStream = new(inputStream, CompressionMode.Decompress, true); int length = 0; for (; ; ) { int count = inflatedStream.Read(output.Span.Slice(length)); if (count == 0) { break; } length += count; } if (length != output.Length) { throw new InvalidDataException($"Decoded data is shorter than expected (expected {output.Length} bytes, got {length} bytes)"); } break; } case BundleCompressionFormat.Oodle: #if WITH_OODLE Oodle.Decompress(input.Span, output.Span); break; #else throw new NotSupportedException("Oodle is not compiled into this build."); #endif case BundleCompressionFormat.Brotli: { int bytesWritten; if (!BrotliDecoder.TryDecompress(input.Span, output.Span, out bytesWritten) || bytesWritten != output.Length) { throw new InvalidOperationException("Unable to decompress data using Brotli"); } break; } case BundleCompressionFormat.Zstd: { using ZstdDecompressor decompressor = new(); if (!decompressor.TryUnwrap(input.Span, output.Span, out int bytesWritten) || bytesWritten != output.Length) { throw new InvalidOperationException("Unable to decompress data using Zstd"); } break; } default: throw new InvalidDataException($"Invalid compression format '{(int)format}'"); }
```

<a id="sym-13745"></a>

## FlushAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/BundleHandle.cs, строка 29 · method

```
FlushAsync(CancellationToken cancellationToken = default)
```

Явное объявление · строки 29–29

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-13746"></a>

## OpenAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/BundleHandle.cs, строка 34 · method

```
OpenAsync(int offset = 0, int? length = null, CancellationToken cancellationToken = default)
```

Явное объявление · строки 34–34

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-13747"></a>

## ReadAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/BundleHandle.cs, строка 39 · method

```
ReadAsync(int offset, int? length, CancellationToken cancellationToken = default)
```

Явное объявление · строки 39–39

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-13748"></a>

## TryGetLocator

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/BundleHandle.cs, строка 44 · method

```
TryGetLocator(out BlobLocator locator)
```

AST · строки 44–48

```
46 Записывает в locator значение Locator
47 Возвращает true
```

<a id="sym-13749"></a>

## FlushedBundleHandle

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/BundleHandle.cs, строка 61 · method

```
FlushedBundleHandle(BundleStorageNamespace storageNamespace, BlobLocator locator)
```

Границы Ctags · строки 61–65

```
64 Записывает в _storageNamespace значение storageNamespace
```

<a id="sym-13750"></a>

## FlushAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/BundleHandle.cs, строка 68 · method

```
FlushAsync(CancellationToken cancellationToken = default)
```

AST · строки 68–68

```
68 Результат выражения — default
```

<a id="sym-13751"></a>

## OpenAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/BundleHandle.cs, строка 71 · method

```
OpenAsync(int offset = 0, int? length = null, CancellationToken cancellationToken = default)
```

AST · строки 71–72

```
72 Результат выражения — _storageNamespace.Backend.OpenBlobAsync(Locator, offset, length, cancellationToken)
```

<a id="sym-13752"></a>

## ReadAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/BundleHandle.cs, строка 75 · method

```
ReadAsync(int offset, int? length, CancellationToken cancellationToken = default)
```

AST · строки 75–76

```
76 Результат выражения — await _storageNamespace.Backend.ReadBlobAsync(Locator, offset, length, cancellationToken)
```

<a id="sym-13753"></a>

## GetHashCode

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/BundleHandle.cs, строка 82 · method

```
GetHashCode()
```

AST · строки 82–82

```
82 Результат выражения — Locator.GetHashCode()
```

<a id="sym-13754"></a>

## ToString

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/BundleHandle.cs, строка 85 · method

```
ToString()
```

AST · строки 85–85

```
85 Результат выражения — Locator.ToString()
```

<a id="sym-13755"></a>

## StorageWriterImpl

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/BundleStorageNamespace.cs, строка 27 · method

```
StorageWriterImpl(BundleStorageNamespace outer, IStorageBackend storageBackend, CancellationToken cancellationToken)
```

Границы Ctags · строки 27–31

```
30 Записывает в _outer значение outer
```

<a id="sym-13756"></a>

## CreateBlobWriter

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/BundleStorageNamespace.cs, строка 33 · method

```
CreateBlobWriter(string? basePath = null, BlobSerializerOptions? serializerOptions = null, CancellationToken cancellationToken = default)
```

AST · строки 33–34

```
34 Результат выражения — _outer.CreateBlobWriter(basePath, serializerOptions, cancellationToken)
```

<a id="sym-13757"></a>

## BundleStorageNamespace

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/BundleStorageNamespace.cs, строка 69 · method

```
BundleStorageNamespace(IStorageBackend backend, BundleCache cache, BundleOptions? options, ILogger logger)
```

Границы Ctags · строки 69–76

```
71 Записывает в _backend значение backend
72 Записывает в _cache значение cache
73 Записывает в _options значение options ?? BundleOptions.Default
74 Записывает в _bundleReader значение new Bundles.V1.BundleReader(this, cache, logger)
75 Записывает в _logger значение logger
```

<a id="sym-13758"></a>

## CreateFromDirectory

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/BundleStorageNamespace.cs, строка 96 · method

```
CreateFromDirectory(DirectoryReference rootDir, BundleCache cache, MemoryMappedFileCache memoryMappedFileCache, ILogger logger)
```

AST · строки 96–97

```
97 Результат выражения — CreateFromDirectory(rootDir, cache, memoryMappedFileCache, null, logger)
```

<a id="sym-13759"></a>

## CreateFromDirectory

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/BundleStorageNamespace.cs, строка 102 · method

```
CreateFromDirectory(DirectoryReference rootDir, BundleCache cache, MemoryMappedFileCache memoryMappedFileCache, BundleOptions? options, ILogger logger)
```

AST · строки 102–106

```
104 Объявляет — FileStorageBackend backend = new(new FileObjectStore(rootDir, memoryMappedFileCache), logger);
105 Возвращает new BundleStorageNamespace(backend, cache, options, logger)
```

<a id="sym-13760"></a>

## ReadBundleReferencesAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/BundleStorageNamespace.cs, строка 111 · method

```
ReadBundleReferencesAsync(BlobLocator locator, CancellationToken cancellationToken)
```

AST · строки 111–115

```
113 Объявляет — using IReadOnlyMemoryOwner<byte> data = await Backend.ReadBlobAsync(locator, 0, 32 * 1024 * 1024, cancellationToken);
114 Возвращает ReadBundleReferences(data.Memory)
```

<a id="sym-13761"></a>

## ReadBundleReferences

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/BundleStorageNamespace.cs, строка 120 · method

```
ReadBundleReferences(ReadOnlyMemory<byte> data)
```

AST · строки 120–135

```
122 Объявляет — BundleSignature signature = BundleSignature.Read(data.Span);
123 Если signature.Version <= BundleVersion.LatestV1
125   Возвращает ReadImportsFromDataV1(data)
127 Иначе
127   Если signature.Version <= BundleVersion.LatestV2
129     Возвращает ReadImportsFromDataV2(data)
132   Иначе
133     Выбрасывает исключение — throw new InvalidOperationException($"Unsupported bundle version {(int)signature.Version}");
```

<a id="sym-13762"></a>

## ReadImportsFromDataV1

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/BundleStorageNamespace.cs, строка 137 · method

```
ReadImportsFromDataV1(ReadOnlyMemory<byte> data)
```

AST · строки 137–141

```
139 Объявляет — BundleHeader header = BundleHeader.Read(data);
140 Возвращает header.Imports.Select(x => x.BaseLocator)
```

<a id="sym-13763"></a>

## ReadImportsFromDataV2

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/BundleStorageNamespace.cs, строка 143 · method

```
ReadImportsFromDataV2(ReadOnlyMemory<byte> data)
```

AST · строки 143–163

```
145 Объявляет — HashSet<BlobLocator> locators = [];
146 Цикл с условием — while (data.Length > 0)
148   Объявляет — BundleSignature signature = BundleSignature.Read(data.Span);
150   Объявляет — using IRefCountedHandle<Bundles.V2.Packet> packet = Packet.Decode(data, Cache.Allocator, nameof(ReadImportsFromDataV2));
151   Цикл — for (int idx = 0; idx < packet.Target.GetImportCount(); idx++)
153     Объявляет — PacketImport import = packet.Target.GetImport(idx);
154     Если import.BaseIdx == -1
156       Вызывает locators.Add(new BlobLocator(import.Fragment.Clone()))
160   Записывает в data значение data.Slice(signature.HeaderLength)
162 Возвращает locators
```

<a id="sym-13764"></a>

## CreateBlobRef

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/BundleStorageNamespace.cs, строка 172 · method

```
CreateBlobRef(BlobLocator locator)
```

AST · строки 172–195

```
174 Если !locator.TryUnwrap(out BlobLocator baseLocator, out Utf8String fragment)
176   Выбрасывает исключение — throw new Exception($"{locator} is not valid");
179 Объявляет — FlushedBundleHandle bundleHandle = new(this, baseLocator);
181 Объявляет — int exportIdx;
182 Если Utf8Parser.TryParse(fragment.Span, out exportIdx, out int numBytesRead) && numBytesRead == fragment.Length
184   Возвращает new Bundles.V1.FlushedNodeHandle(_bundleReader, baseLocator, bundleHandle, exportIdx)
187 Объявляет — int ampIdx = fragment.IndexOf('&');
188 Если ampIdx == -1
190   Выбрасывает исключение — throw new Exception($"{locator} is not valid");
193 Объявляет — Bundles.V2.PacketHandle packetHandle = new Bundles.V2.FlushedPacketHandle(this, bundleHandle, fragment.Slice(0, ampIdx).Span, _cache);
194 Возвращает new Bundles.V2.ExportHandle(packetHandle, fragment.Slice(ampIdx + 1))
```

<a id="sym-13765"></a>

## CreateBlobWriter

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/BundleStorageNamespace.cs, строка 198 · method

```
CreateBlobWriter(string? basePath = null, BlobSerializerOptions? serializerOptions = null, CancellationToken cancellationToken = default)
```

AST · строки 198–213

```
200 Объявляет — BundleVersion version = _options.MaxVersion;
201 Если version == BundleVersion.LatestV1
203   Возвращает new Bundles.V1.BundleWriter(this, _bundleReader, basePath, _options)
205 Иначе
205   Если version == BundleVersion.LatestV2
207     Возвращает new Bundles.V2.BundleWriter(this, basePath, _cache, _options, serializerOptions, _logger, cancellationToken)
210   Иначе
211     Выбрасывает исключение — throw new InvalidOperationException($"Unsupported bundle version: {(int)version}");
```

<a id="sym-13766"></a>

## FindAliasesAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/BundleStorageNamespace.cs, строка 220 · method

```
FindAliasesAsync(string name, int? maxLength = null, CancellationToken cancellationToken = default)
```

AST · строки 220–231

```
222 Объявляет — BlobAliasLocator[] aliases = await _backend.FindAliasesAsync(name, maxLength, cancellationToken);
224 Объявляет — BlobAlias[] result = new BlobAlias[aliases.Length];
225 Цикл — for (int idx = 0; idx < aliases.Length; idx++)
227   Объявляет — BlobAliasLocator alias = aliases[idx];
228   Записывает в result[idx] значение new BlobAlias(CreateBlobRef(alias.Target), alias.Rank, alias.Data)
230 Возвращает result
```

<a id="sym-13767"></a>

## TryReadRefAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/BundleStorageNamespace.cs, строка 238 · method

```
TryReadRefAsync(RefName name, RefCacheTime cacheTime = default, CancellationToken cancellationToken = default)
```

AST · строки 238–246

```
240 Объявляет — HashedBlobRefValue? target = await _backend.TryReadRefAsync(name, cacheTime, cancellationToken);
241 Если target == null
243   Возвращает null
245 Возвращает this.CreateBlobRef(target.Hash, target.Locator)
```

<a id="sym-13768"></a>

## GetStats

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/BundleStorageNamespace.cs, строка 251 · method

```
GetStats(StorageStats stats)
```

AST · строки 251–257

```
253 Вызывает _cache.GetStats(stats)
254 Вызывает _backend.GetStats(stats)
255 Вызывает _bundleReader.GetStats(stats)
256 Вызывает _packetReaderStats.GetStats(stats)
```

<a id="sym-13769"></a>

## BundleHeader

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V1/BundleHeader.cs, строка 102 · method

```
BundleHeader(BundleTypeCollection types, BundleImportCollection imports, BundleExportCollection exports, BundlePacketCollection packets)
```

Границы Ctags · строки 102–108

```
104 Записывает в Types значение types
105 Записывает в Imports значение imports
106 Записывает в Exports значение exports
107 Записывает в Packets значение packets
```

<a id="sym-13770"></a>

## BundleHeader

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V1/BundleHeader.cs, строка 113 · method

```
BundleHeader(BlobType[] types, BlobLocator[] imports, BundleExport[] exports, BundlePacket[] packets)
```

Границы Ctags · строки 113–119

```
115 Записывает в Types значение new BundleTypeCollection(types)
116 Записывает в Imports значение new BundleImportCollection(imports)
117 Записывает в Exports значение new BundleExportCollection(exports)
118 Записывает в Packets значение new BundlePacketCollection(packets)
```

<a id="sym-13771"></a>

## AppendTo

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V1/BundleHeader.cs, строка 124 · method

```
AppendTo(ReadOnlySequenceBuilder<byte> builder)
```

AST · строки 124–153

```
127 Объявляет — ChunkedArrayMemoryWriter writer = new();
130 Объявляет — Span<byte> signatureData = writer.GetSpanAndAdvance(BundleSignature.NumBytes);
133 Вызывает WriteSectionHeader(writer, BundleSectionType.Types, Types.Measure())
134 Вызывает Types.Write(writer)
136 Вызывает WriteSectionHeader(writer, BundleSectionType.Imports, Imports.Measure())
137 Вызывает Imports.Write(writer)
139 Вызывает WriteSectionHeader(writer, BundleSectionType.ExportHeaders, Exports.MeasureHeaders())
140 Вызывает Exports.WriteHeaders(writer)
142 Вызывает WriteSectionHeader(writer, BundleSectionType.ExportReferences, Exports.MeasureRefs())
143 Вызывает Exports.WriteRefs(writer)
145 Вызывает WriteSectionHeader(writer, BundleSectionType.Packets, Packets.Measure())
146 Вызывает Packets.Write(writer)
149 Объявляет — BundleSignature signature = new(BundleVersion.LatestV1, writer.Length);
150 Вызывает signature.Write(signatureData)
152 Вызывает writer.AppendTo(builder)
```

<a id="sym-13772"></a>

## ToByteArray

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V1/BundleHeader.cs, строка 158 · method

```
ToByteArray()
```

AST · строки 158–163

```
160 Объявляет — ReadOnlySequenceBuilder<byte> builder = new();
161 Вызывает AppendTo(builder)
162 Возвращает builder.Construct().ToArray()
```

<a id="sym-13773"></a>

## WriteSectionHeader

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V1/BundleHeader.cs, строка 167 · method

```
WriteSectionHeader(IMemoryWriter writer, BundleSectionType type, int length)
```

AST · строки 167–174

```
169 Если length >= 0x1000000
171   Выбрасывает исключение — throw new InvalidDataException($"Section header exceeds maximum allowed size (type: {type}, length: {length:n0}");
173 Вызывает writer.WriteInt32((int)type | (length << 8))
```

<a id="sym-13774"></a>

## ExportInfo

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V1/BundleHeader.cs, строка 176 · method

```
ExportInfo(int TypeIdx, int Length, List<BundleExportRef> References)
```

Явное объявление · строки 176–176

```
176 Первичный конструктор типа ExportInfo. При создании экземпляра передаются параметры (int TypeIdx, int Length, List<BundleExportRef> References). Вид объявления — record_declaration.
```

<a id="sym-13775"></a>

## Read

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V1/BundleHeader.cs, строка 184 · method

```
Read(ReadOnlyMemory<byte> memory)
```

AST · строки 184–188

```
186 Объявляет — using ReadOnlyMemoryStream stream = new(memory);
187 Возвращает ReadAsync(stream).Result
```

<a id="sym-13776"></a>

## ReadAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V1/BundleHeader.cs, строка 197 · method

```
ReadAsync(Stream stream, CancellationToken cancellationToken = default)
```

AST · строки 197–203

```
199 Объявляет — byte[] prelude = new byte[BundleSignature.NumBytes];
200 Операция — await stream.ReadFixedLengthBytesAsync(prelude, cancellationToken)
202 Возвращает await ReadAsync(BundleSignature.Read(prelude), stream, cancellationToken)
```

<a id="sym-13777"></a>

## ReadAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V1/BundleHeader.cs, строка 212 · method

```
ReadAsync(BundleSignature signature, Stream stream, CancellationToken cancellationToken = default)
```

AST · строки 212–229

```
214 Если signature.Version > BundleVersion.LatestV1
216   Возвращает new BundleHeader(new BundleTypeCollection(), new BundleImportCollection(), new BundleExportCollection(), new BundlePacketCollection())
218 Иначе
218   Если signature.Version >= BundleVersion.InPlace
220     Возвращает await ReadLatestAsync(signature.Version, stream, signature.HeaderLength - BundleSignature.NumBytes, cancellationToken)
223   Иначе
224     Объявляет — byte[] data = new byte[signature.HeaderLength - BundleSignature.NumBytes];
225     Операция — await stream.ReadFixedLengthBytesAsync(data, cancellationToken)
227     Возвращает ReadLegacy(data)
```

<a id="sym-13778"></a>

## ReadLatestAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V1/BundleHeader.cs, строка 238 · method

```
ReadLatestAsync(BundleVersion version, Stream stream, int length, CancellationToken cancellationToken)
```

AST · строки 238–290

```
240 Объявляет — byte[] exportHeaders = [];
241 Объявляет — byte[] exportReferences = [];
243 Объявляет — BundleTypeCollection types = new();
244 Объявляет — BundleImportCollection imports = new();
245 Объявляет — BundleExportCollection exports = new();
246 Объявляет — BundlePacketCollection packets = new();
248 Объявляет — byte[] sectionHeader = new byte[SectionHeaderLength];
249 Цикл — for (int offset = 0; offset < length;)
251   Операция — await stream.ReadFixedLengthBytesAsync(sectionHeader, cancellationToken)
252   Обновляет offset операцией += с SectionHeaderLength
254   Объявляет — BundleSectionType sectionType = (BundleSectionType)(sectionHeader[0] & 255);
255   Объявляет — int sectionLength = (int)(BinaryPrimitives.ReadUInt32LittleEndian(sectionHeader) >> 8);
257   Выбор ветви — switch (sectionType)
258     Операция — { case BundleSectionType.Types: types = await BundleTypeCollection.ReadAsync(stream, sectionLength, cancellationToken); break; case BundleSectionType.Imports: imports = await BundleImportCollection.ReadAsync(stream, sectionLength, cancellationToken); break; case BundleSectionType.Exports: exports = await BundleExportCollection.ReadAsync(stream, sectionLength, cancellationToken); break; case BundleSectionType.ExportHeaders: exportHeaders = new byte[sectionLength]; await stream.ReadFixedLengthBytesAsync(exportHeaders, cancellationToken); break; case BundleSectionType.ExportReferences: exportReferences = new byte[sectionLength]; await stream.ReadFixedLengthBytesAsync(exportReferences, cancellationToken); break; case BundleSectionType.Packets: packets = await BundlePacketCollection.ReadAsync(stream, sectionLength, cancellationToken); break; }
281   Обновляет offset операцией += с sectionLength
284 Если exportHeaders.Length > 0
286   Записывает в exports значение BundleExportCollection.Read(exportHeaders, exportReferences, version)
289 Возвращает new BundleHeader(types, imports, exports, packets)
```

<a id="sym-13779"></a>

## ReadLegacy

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V1/BundleHeader.cs, строка 292 · method

```
ReadLegacy(ReadOnlyMemory<byte> memory)
```

AST · строки 292–414

```
294 Объявляет — MemoryReader reader = new(memory);
296 Объявляет — BundleVersion version = (BundleVersion)reader.ReadUnsignedVarInt();
297 Если version > BundleVersion.RemoveAliases
299   Выбрасывает исключение — throw new InvalidDataException($"Invalid bundle version {(int)version}. Max supported version in legacy format is {(int)BundleVersion.RemoveAliases}.");
302 Объявляет — BundleCompressionFormat compressionFormat = (BundleCompressionFormat)reader.ReadUnsignedVarInt();
305 Объявляет — int numTypes = (int)reader.ReadUnsignedVarInt();
306 Объявляет — List<BlobType> types = new(numTypes);
308 Цикл — for (int typeIdx = 0; typeIdx < numTypes; typeIdx++)
310   Объявляет — Guid guid = reader.ReadGuidUnrealOrder();
311   Объявляет — int serializerVersion = (int)reader.ReadUnsignedVarInt();
313   Вызывает types.Add(new BlobType(guid, serializerVersion))
317 Объявляет — int numImports = (int)reader.ReadUnsignedVarInt();
318 Объявляет — List<BlobLocator> imports = new(numImports);
319 Объявляет — List<BundleExportRef> allExportReferences = [];
321 Цикл — for (int importIdx = 0; importIdx < numImports; importIdx++)
323   Объявляет — BlobLocator locator = new(reader.ReadUtf8String());
324   Вызывает imports.Add(locator)
326   Объявляет — int[] exportIndexes = reader.ReadVariableLengthArray(() => (int)reader.ReadUnsignedVarInt());
327   Цикл — for (int exportIdx = 0; exportIdx < exportIndexes.Length; exportIdx++)
329     Объявляет — BundleExportRef exportReference = new(imports.Count - 1, exportIndexes[exportIdx]);
330     Вызывает allExportReferences.Add(exportReference)
335 Объявляет — int numExports = (int)reader.ReadUnsignedVarInt();
336 Объявляет — List<ExportInfo> exportInfos = new(numExports);
338 Цикл — for (int exportIdx = 0; exportIdx < numExports; exportIdx++)
340   Вызывает allExportReferences.Add(new BundleExportRef(-1, exportIdx))
342   Объявляет — int typeIdx = (int)reader.ReadUnsignedVarInt();
343   Записывает в _ значение reader.ReadIoHash()
344   Объявляет — int length = (int)reader.ReadUnsignedVarInt();
346   Объявляет — List<BundleExportRef> exportRefs = [];
348   Объявляет — int numReferences = (int)reader.ReadUnsignedVarInt();
349   Если numReferences > 0
351     Цикл — for (int idx = 0; idx < numReferences; idx++)
353       Объявляет — int referenceIdx = (int)reader.ReadUnsignedVarInt();
354       Вызывает exportRefs.Add(allExportReferences[referenceIdx])
358   Если version == BundleVersion.ExportAliases
360     Записывает в _ значение reader.ReadUtf8String()
363   Вызывает exportInfos.Add(new ExportInfo(typeIdx, length, exportRefs))
367 Объявляет — List<BundlePacket> packets;
368 Если compressionFormat == BundleCompressionFormat.None
370   Записывает в packets значение new List<BundlePacket>(exportInfos.Count)
372   Объявляет — int encodedOffset = 0;
373   Перебор — foreach (ExportInfo export in exportInfos)
375     Вызывает packets.Add(new BundlePacket(compressionFormat, encodedOffset, export.Length, export.Length))
376     Обновляет encodedOffset операцией += с export.Length
380 Иначе
381   Объявляет — int numPackets = (int)reader.ReadUnsignedVarInt();
382   Записывает в packets значение new List<BundlePacket>(numPackets)
384   Объявляет — int encodedOffset = 0;
385   Цикл — for (int packetIdx = 0; packetIdx < numPackets; packetIdx++)
387     Объявляет — int encodedLength = (int)reader.ReadUnsignedVarInt();
388     Объявляет — int decodedLength = (int)reader.ReadUnsignedVarInt();
389     Вызывает packets.Add(new BundlePacket(compressionFormat, encodedOffset, encodedLength, decodedLength))
390     Обновляет encodedOffset операцией += с encodedLength
395 Объявляет — List<BundleExport> exports = [];
397 Объявляет — int packetIdx = 0;
398 Объявляет — int packetOffset = 0;
400 Перебор — foreach (ExportInfo exportInfo in exportInfos)
402   Если packetOffset + exportInfo.Length > packets[packetIdx].DecodedLength
404     Операция — packetIdx++
405     Записывает в packetOffset значение 0
408   Вызывает exports.Add(new BundleExport(exportInfo.TypeIdx, packetIdx, packetOffset, exportInfo.Length, exportInfo.References))
409   Обновляет packetOffset операцией += с exportInfo.Length
413 Возвращает new BundleHeader([.. types], [.. imports], [.. exports], [.. packets])
```

<a id="sym-13780"></a>

## BundleTypeCollection

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V1/BundleHeader.cs, строка 430 · method

```
BundleTypeCollection()
```

Границы Ctags · строки 430–430

```
430 Пустое тело функции.
```

<a id="sym-13781"></a>

## Read

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V1/BundleHeader.cs, строка 440 · method

```
Read(ReadOnlyMemory<byte> data)
```

AST · строки 440–449

```
442 Объявляет — BlobType[] types = new BlobType[data.Length / BlobType.NumBytes];
443 Цикл — for (int idx = 0; idx < types.Length; idx++)
445   Записывает в types[idx] значение BlobType.Read(data.Span.Slice(idx * BlobType.NumBytes))
448 Возвращает new BundleTypeCollection(types)
```

<a id="sym-13782"></a>

## ReadAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V1/BundleHeader.cs, строка 454 · method

```
ReadAsync(Stream stream, int length, CancellationToken cancellationToken)
```

AST · строки 454–459

```
456 Объявляет — byte[] data = new byte[length];
457 Операция — await stream.ReadFixedLengthBytesAsync(data, cancellationToken)
458 Возвращает Read(data)
```

<a id="sym-13783"></a>

## Measure

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V1/BundleHeader.cs, строка 465 · method

```
Measure()
```

AST · строки 465–465

```
465 Результат выражения — _types.Length * BlobType.NumBytes
```

<a id="sym-13784"></a>

## Write

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V1/BundleHeader.cs, строка 471 · method

```
Write(IMemoryWriter writer)
```

AST · строки 471–479

```
473 Объявляет — Span<byte> span = writer.GetSpanAndAdvance(_types.Length * BlobType.NumBytes);
474 Перебор — foreach (BlobType type in _types)
476   Вызывает type.Write(span)
477   Записывает в span значение span.Slice(BlobType.NumBytes)
```

<a id="sym-13785"></a>

## GetEnumerator

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V1/BundleHeader.cs, строка 485 · method

```
GetEnumerator()
```

AST · строки 485–485

```
485 Результат выражения — ((IEnumerable<BlobType>)_types).GetEnumerator()
```

<a id="sym-13786"></a>

## IEnumerable.GetEnumerator

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V1/BundleHeader.cs, строка 488 · method

```
IEnumerable.GetEnumerator()
```

Комментарий исходника

```
<inheritdoc/>
```

<a id="sym-13787"></a>

## BundleImportCollection

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V1/BundleHeader.cs, строка 504 · method

```
BundleImportCollection()
```

Границы Ctags · строки 504–504

```
504 Пустое тело функции.
```

<a id="sym-13788"></a>

## Read

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V1/BundleHeader.cs, строка 514 · method

```
Read(ReadOnlyMemory<byte> data)
```

AST · строки 514–528

```
516 Объявляет — ReadOnlySpan<byte> span = data.Span;
517 Объявляет — int count = (span.Length == 0) ? 0 : BinaryPrimitives.ReadInt32LittleEndian(span) / sizeof(int);
519 Объявляет — BlobLocator[] imports = new BlobLocator[count];
520 Цикл — for (int idx = 0; idx < count; idx++)
522   Объявляет — int offset = BinaryPrimitives.ReadInt32LittleEndian(span.Slice(idx * sizeof(int)));
523   Объявляет — int length = span.Slice(offset).IndexOf((byte)0);
524   Записывает в imports[idx] значение new BlobLocator(new Utf8String(data.Slice(offset, length)))
527 Возвращает new BundleImportCollection(imports)
```

<a id="sym-13789"></a>

## ReadAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V1/BundleHeader.cs, строка 533 · method

```
ReadAsync(Stream stream, int length, CancellationToken cancellationToken)
```

AST · строки 533–538

```
535 Объявляет — byte[] data = new byte[length];
536 Операция — await stream.ReadFixedLengthBytesAsync(data, cancellationToken)
537 Возвращает Read(data)
```

<a id="sym-13790"></a>

## GetEnumerator

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V1/BundleHeader.cs, строка 544 · method

```
GetEnumerator()
```

AST · строки 544–544

```
544 Результат выражения — _imports.AsEnumerable().GetEnumerator()
```

<a id="sym-13791"></a>

## IEnumerable.GetEnumerator

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V1/BundleHeader.cs, строка 547 · method

```
IEnumerable.GetEnumerator()
```

Комментарий исходника

```
<inheritdoc/>
```

<a id="sym-13792"></a>

## Measure

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V1/BundleHeader.cs, строка 553 · method

```
Measure()
```

AST · строки 553–553

```
553 Результат выражения — _imports.Sum(x => sizeof(int) + x.Path.Length + 1)
```

<a id="sym-13793"></a>

## Write

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V1/BundleHeader.cs, строка 559 · method

```
Write(IMemoryWriter writer)
```

AST · строки 559–571

```
561 Объявляет — int offset = _imports.Length * sizeof(int);
562 Перебор — foreach (BlobLocator import in _imports)
564   Вызывает writer.WriteInt32(offset)
565   Обновляет offset операцией += с import.Path.Length + 1
567 Перебор — foreach (BlobLocator import in _imports)
569   Вызывает writer.WriteNullTerminatedUtf8String(import.Path)
```

<a id="sym-13794"></a>

## BundlePacket

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V1/BundleHeader.cs, строка 611 · method

```
BundlePacket(BundleCompressionFormat compressionFormat, int encodedOffset, int encodedLength, int decodedLength)
```

Границы Ctags · строки 611–617

```
613 Записывает в CompressionFormat значение compressionFormat
614 Записывает в EncodedOffset значение encodedOffset
615 Записывает в EncodedLength значение encodedLength
616 Записывает в DecodedLength значение decodedLength
```

<a id="sym-13795"></a>

## Read

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V1/BundleHeader.cs, строка 622 · method

```
Read(ReadOnlySpan<byte> span)
```

AST · строки 622–629

```
624 Объявляет — BundleCompressionFormat compressionFormat = (BundleCompressionFormat)BinaryPrimitives.ReadInt32LittleEndian(span);
625 Объявляет — int encodedOffset = BinaryPrimitives.ReadInt32LittleEndian(span.Slice(4));
626 Объявляет — int encodedLength = BinaryPrimitives.ReadInt32LittleEndian(span.Slice(8));
627 Объявляет — int decodedLength = BinaryPrimitives.ReadInt32LittleEndian(span.Slice(12));
628 Возвращает new BundlePacket(compressionFormat, encodedOffset, encodedLength, decodedLength)
```

<a id="sym-13796"></a>

## Write

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V1/BundleHeader.cs, строка 634 · method

```
Write(Span<byte> span)
```

AST · строки 634–640

```
636 Вызывает BinaryPrimitives.WriteInt32LittleEndian(span, (int)CompressionFormat)
637 Вызывает BinaryPrimitives.WriteInt32LittleEndian(span.Slice(4), EncodedOffset)
638 Вызывает BinaryPrimitives.WriteInt32LittleEndian(span.Slice(8), EncodedLength)
639 Вызывает BinaryPrimitives.WriteInt32LittleEndian(span.Slice(12), DecodedLength)
```

<a id="sym-13797"></a>

## BundlePacketCollection

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V1/BundleHeader.cs, строка 656 · method

```
BundlePacketCollection()
```

Границы Ctags · строки 656–656

```
656 Пустое тело функции.
```

<a id="sym-13798"></a>

## Read

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V1/BundleHeader.cs, строка 666 · method

```
Read(ReadOnlyMemory<byte> data)
```

AST · строки 666–677

```
668 Объявляет — int count = data.Length / BundlePacket.NumBytes;
670 Объявляет — BundlePacket[] packets = new BundlePacket[count];
671 Цикл — for (int idx = 0; idx < count; idx++)
673   Записывает в packets[idx] значение BundlePacket.Read(data.Span.Slice(idx * BundlePacket.NumBytes))
676 Возвращает new BundlePacketCollection(packets)
```

<a id="sym-13799"></a>

## ReadAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V1/BundleHeader.cs, строка 682 · method

```
ReadAsync(Stream stream, int length, CancellationToken cancellationToken)
```

AST · строки 682–687

```
684 Объявляет — byte[] data = new byte[length];
685 Операция — await stream.ReadFixedLengthBytesAsync(data, cancellationToken)
686 Возвращает Read(data)
```

<a id="sym-13800"></a>

## GetEnumerator

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V1/BundleHeader.cs, строка 693 · method

```
GetEnumerator()
```

AST · строки 693–693

```
693 Результат выражения — _packets.AsEnumerable().GetEnumerator()
```

<a id="sym-13801"></a>

## IEnumerable.GetEnumerator

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V1/BundleHeader.cs, строка 696 · method

```
IEnumerable.GetEnumerator()
```

Комментарий исходника

```
<inheritdoc/>
```

<a id="sym-13802"></a>

## Measure

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V1/BundleHeader.cs, строка 702 · method

```
Measure()
```

AST · строки 702–702

```
702 Результат выражения — BundlePacket.NumBytes * _packets.Length
```

<a id="sym-13803"></a>

## Write

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V1/BundleHeader.cs, строка 708 · method

```
Write(IMemoryWriter writer)
```

AST · строки 708–716

```
710 Объявляет — Span<byte> span = writer.GetMemoryAndAdvance(_packets.Length * BundlePacket.NumBytes).Span;
711 Перебор — foreach (BundlePacket packet in _packets)
713   Вызывает packet.Write(span)
714   Записывает в span значение span.Slice(BundlePacket.NumBytes)
```

<a id="sym-13804"></a>

## BundleExport

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V1/BundleHeader.cs, строка 772 · method

```
BundleExport(ReadOnlyMemory<byte> data)
```

Границы Ctags · строки 772–775

```
774 Записывает в Data значение data
```

<a id="sym-13805"></a>

## BundleExport

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V1/BundleHeader.cs, строка 780 · method

```
BundleExport(int typeIdx, int packetIdx, int offset, int length, IReadOnlyList<BundleExportRef> references)
```

Границы Ctags · строки 780–791

```
782 Объявляет — byte[] data = new byte[NumHeaderBytes + (BundleExportRef.NumBytes * references.Count)];
783 Вызывает WriteHeader(data, typeIdx, packetIdx, offset, length)
785 Цикл — for (int idx = 0; idx < references.Count; idx++)
787   Вызывает references[idx].CopyTo(data.AsSpan(NumHeaderBytes + (BundleExportRef.NumBytes * idx)))
790 Записывает в Data значение data
```

<a id="sym-13806"></a>

## WriteHeader

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V1/BundleHeader.cs, строка 796 · method

```
WriteHeader(Span<byte> data, int typeIdx, int packet, int offset, int length)
```

AST · строки 796–803

```
798 Вызывает IoHash.Zero.CopyTo(data)
799 Вызывает BinaryPrimitives.WriteUInt16LittleEndian(data.Slice(20), (ushort)typeIdx)
800 Вызывает BinaryPrimitives.WriteUInt16LittleEndian(data.Slice(22), (ushort)packet)
801 Вызывает BinaryPrimitives.WriteInt32LittleEndian(data.Slice(24), offset)
802 Вызывает BinaryPrimitives.WriteInt32LittleEndian(data.Slice(28), length)
```

<a id="sym-13807"></a>

## BundleExportCollection

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V1/BundleHeader.cs, строка 819 · method

```
BundleExportCollection()
```

Границы Ctags · строки 819–819

```
819 Пустое тело функции.
```

<a id="sym-13808"></a>

## Read

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V1/BundleHeader.cs, строка 829 · method

```
Read(ReadOnlyMemory<byte> data, ReadOnlyMemory<byte> refs, BundleVersion version)
```

AST · строки 829–876

```
831 Объявляет — int count = data.Length / BundleExport.NumHeaderBytes;
833 Если version < BundleVersion.ImportHashes && refs.Length > 0
835   Объявляет — const int OldRefNumBytes = 4;
837   Объявляет — int headerLength = BinaryPrimitives.ReadInt32LittleEndian(refs.Span);
838   Объявляет — int refCount = (refs.Length - headerLength) / OldRefNumBytes;
840   Объявляет — byte[] newRefs = new byte[headerLength + (refCount * BundleExportRef.NumBytes)];
841   Цикл — for (int headerOffset = 0; headerOffset < headerLength; headerOffset += sizeof(int))
843     Объявляет — int index = (BinaryPrimitives.ReadInt32LittleEndian(refs.Slice(headerOffset).Span) - headerLength) / OldRefNumBytes;
844     Вызывает BinaryPrimitives.WriteInt32LittleEndian(newRefs.AsSpan(headerOffset), headerLength + (index * BundleExportRef.NumBytes))
846   Цикл — for (int index = 0; index < refCount; index++)
848     Объявляет — ReadOnlyMemory<byte> source = refs.Slice(headerLength + (index * OldRefNumBytes), OldRefNumBytes);
849     Вызывает source.CopyTo(newRefs.AsMemory(headerLength + (index * BundleExportRef.NumBytes)))
852   Записывает в refs значение newRefs
855 Объявляет — BundleExport[] exports = new BundleExport[count];
856 Цикл — for (int index = 0; index < count; index++)
858   Объявляет — ReadOnlyMemory<byte> exportData = data.Slice(index * BundleExport.NumHeaderBytes, BundleExport.NumHeaderBytes);
860   Объявляет — BundleExportRefCollection exportRefs = new();
861   Если refs.Length > 0
863     Объявляет — int minOffset = BinaryPrimitives.ReadInt32LittleEndian(refs.Span.Slice(index * sizeof(int)));
864     Объявляет — int maxOffset = (index == count - 1) ? refs.Length : BinaryPrimitives.ReadInt32LittleEndian(refs.Span.Slice((index + 1) * sizeof(int)));
865     Записывает в exportRefs значение new BundleExportRefCollection(refs.Slice(minOffset, maxOffset - minOffset))
868   Объявляет — byte[] export = new byte[BundleExport.NumHeaderBytes + exportRefs.Data.Length];
869   Вызывает exportData.CopyTo(export)
870   Вызывает exportRefs.Data.CopyTo(export.AsMemory(BundleExport.NumHeaderBytes))
872   Записывает в exports[index] значение new BundleExport(export)
875 Возвращает new BundleExportCollection(exports)
```

<a id="sym-13809"></a>

## ReadAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V1/BundleHeader.cs, строка 881 · method

```
ReadAsync(Stream stream, int sectionLength, CancellationToken cancellationToken)
```

AST · строки 881–940

```
883 Объявляет — BundleExport[] exports = [];
884 Если sectionLength > 0
886   Объявляет — const int MaxPageLength = 16384;
889   Объявляет — byte[] headerBuffer = new byte[sizeof(int)];
890   Операция — await stream.ReadFixedLengthBytesAsync(headerBuffer, cancellationToken)
892   Объявляет — int headerLength = BinaryPrimitives.ReadInt32LittleEndian(headerBuffer);
893   Вызывает Array.Resize(ref headerBuffer, headerLength)
895   Операция — await stream.ReadFixedLengthBytesAsync(headerBuffer.AsMemory(sizeof(int)), cancellationToken)
898   Объявляет — int exportCount = headerLength / sizeof(int);
899   Записывает в exports значение new BundleExport[exportCount]
902   Объявляет — int exportIdx = 0;
903   Цикл — for (int exportOffset = headerLength; exportOffset < sectionLength;)
905     Объявляет — int pageOffset = exportOffset;
908     Объявляет — int nextPageOffset = sectionLength;
909     Цикл — for (int nextExportIdx = exportIdx + 1; nextExportIdx < exportCount; nextExportIdx++)
911       Объявляет — int nextExportOffset = BinaryPrimitives.ReadInt32LittleEndian(headerBuffer.AsSpan(nextExportIdx * sizeof(int)));
912       Если nextExportOffset > pageOffset + MaxPageLength
914         Записывает в nextPageOffset значение nextExportOffset
915         Выходит из ближайшего цикла или switch — break;
920     Объявляет — byte[] pageBuffer = new byte[nextPageOffset - pageOffset];
921     Операция — await stream.ReadFixedLengthBytesAsync(pageBuffer, cancellationToken)
924     Цикл — for (; exportOffset < nextPageOffset; exportIdx++)
926       Объявляет — int startExportOffset = exportOffset;
927       Если exportIdx + 1 < exportCount
929         Записывает в exportOffset значение BinaryPrimitives.ReadInt32LittleEndian(headerBuffer.AsSpan((exportIdx + 1) * sizeof(int)))
932       Иначе
933         Записывает в exportOffset значение nextPageOffset
935       Записывает в exports[exportIdx] значение new BundleExport(pageBuffer.AsMemory(startExportOffset - pageOffset, exportOffset - startExportOffset))
939 Возвращает new BundleExportCollection(exports)
```

<a id="sym-13810"></a>

## GetEnumerator

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V1/BundleHeader.cs, строка 946 · method

```
GetEnumerator()
```

AST · строки 946–946

```
946 Результат выражения — _exports.AsEnumerable().GetEnumerator()
```

<a id="sym-13811"></a>

## IEnumerable.GetEnumerator

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V1/BundleHeader.cs, строка 949 · method

```
IEnumerable.GetEnumerator()
```

Комментарий исходника

```
<inheritdoc/>
```

<a id="sym-13812"></a>

## Write

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V1/BundleHeader.cs, строка 954 · method

```
Write(IMemoryWriter writer)
```

AST · строки 954–967

```
956 Объявляет — int offset = _exports.Length * sizeof(int);
957 Объявляет — Span<byte> index = writer.GetSpanAndAdvance(offset);
959 Перебор — foreach (BundleExport export in _exports)
961   Вызывает BinaryPrimitives.WriteInt32LittleEndian(index, offset)
962   Записывает в index значение index.Slice(sizeof(int))
964   Вызывает writer.WriteFixedLengthBytes(export.Data.Span)
965   Обновляет offset операцией += с export.Data.Length
```

<a id="sym-13813"></a>

## MeasureHeaders

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V1/BundleHeader.cs, строка 973 · method

```
MeasureHeaders()
```

AST · строки 973–973

```
973 Результат выражения — BundleExport.NumHeaderBytes * _exports.Length
```

<a id="sym-13814"></a>

## WriteHeaders

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V1/BundleHeader.cs, строка 979 · method

```
WriteHeaders(IMemoryWriter writer)
```

AST · строки 979–985

```
981 Перебор — foreach (BundleExport export in _exports)
983   Вызывает writer.WriteFixedLengthBytes(export.HeaderData.Span)
```

<a id="sym-13815"></a>

## MeasureRefs

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V1/BundleHeader.cs, строка 991 · method

```
MeasureRefs()
```

AST · строки 991–991

```
991 Результат выражения — (sizeof(int) * _exports.Length) + _exports.Sum(x => x.References.Data.Length)
```

<a id="sym-13816"></a>

## WriteRefs

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V1/BundleHeader.cs, строка 997 · method

```
WriteRefs(IMemoryWriter writer)
```

AST · строки 997–1009

```
999 Объявляет — int offset = sizeof(int) * _exports.Length;
1000 Перебор — foreach (BundleExport export in _exports)
1002   Вызывает writer.WriteInt32(offset)
1003   Обновляет offset операцией += с export.References.Data.Length
1005 Перебор — foreach (BundleExport export in _exports)
1007   Вызывает writer.WriteFixedLengthBytes(export.References.Data.Span)
```

<a id="sym-13817"></a>

## BundleExportRef

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V1/BundleHeader.cs, строка 1017 · method

```
BundleExportRef(int ImportIdx, int NodeIdx)
```

Границы Ctags · строки 1017–1051

```
1022 Объявляет — public const int NumBytes = 4 + IoHash.NumBytes;
1027 Вложенное определение — public static BundleExportRef Read(ReadOnlySpan<byte> data)
1037 Вложенное определение — public void CopyTo(Span<byte> data)
```

<a id="sym-13818"></a>

## BundleExportRefCollection

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V1/BundleHeader.cs, строка 1071 · method

```
BundleExportRefCollection(IReadOnlyList<BundleExportRef> exportRefs)
```

Границы Ctags · строки 1071–1079

```
1073 Объявляет — byte[] data = new byte[exportRefs.Count * BundleExportRef.NumBytes];
1074 Цикл — for (int idx = 0; idx < exportRefs.Count; idx++)
1076   Вызывает exportRefs[idx].CopyTo(data.AsSpan(idx * BundleExportRef.NumBytes))
1078 Записывает в Data значение data
```

<a id="sym-13819"></a>

## GetEnumerator

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V1/BundleHeader.cs, строка 1095 · method

```
GetEnumerator()
```

AST · строки 1095–1103

```
1097 Объявляет — ReadOnlyMemory<byte> data = Data;
1098 Цикл с условием — while (data.Length > 0)
1100   Передаёт управление итератору — yield return BundleExportRef.Read(data.Span);
1101   Записывает в data значение data.Slice(BundleExportRef.NumBytes)
```

<a id="sym-13820"></a>

## IEnumerable.GetEnumerator

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V1/BundleHeader.cs, строка 1106 · method

```
IEnumerable.GetEnumerator()
```

Комментарий исходника

```
<inheritdoc/>
```

<a id="sym-13821"></a>

## BundleInfo

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V1/BundleReader.cs, строка 38 · method

```
BundleInfo(BlobLocator locator, BundleHeader header, int headerLength)
```

Границы Ctags · строки 38–43

```
40 Записывает в Locator значение locator
41 Записывает в Header значение header
42 Записывает в HeaderLength значение headerLength
```

<a id="sym-13822"></a>

## QueuedBundle

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V1/BundleReader.cs, строка 66 · method

```
QueuedBundle(BlobLocator locator)
```

Границы Ctags · строки 66–69

```
68 Записывает в Locator значение locator
```

<a id="sym-13823"></a>

## AddPacket

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V1/BundleReader.cs, строка 71 · method

```
AddPacket(int packetIdx)
```

AST · строки 71–83

```
73 Объявляет — QueuedPacket packet = new(packetIdx);
75 Объявляет — int insertIdx = QueuedPackets.BinarySearch(packet);
76 Если insertIdx < 0
78   Записывает в insertIdx значение ~insertIdx
80 Вызывает QueuedPackets.Insert(insertIdx, packet)
82 Возвращает packet
```

<a id="sym-13824"></a>

## QueuedPacket

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V1/BundleReader.cs, строка 96 · method

```
QueuedPacket(int packetIdx)
```

AST файла · строки 96–96

```
96 Результат выражения — PacketIdx = packetIdx
```

<a id="sym-13825"></a>

## PendingRead

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V1/BundleReader.cs, строка 109 · method

```
PendingRead(int minPacketIdx, int maxPacketIdx, CancellationToken cancellationToken)
```

Границы Ctags · строки 109–114

```
111 Записывает в MinPacketIdx значение minPacketIdx
112 Записывает в MaxPacketIdx значение maxPacketIdx
113 Записывает в CancellationSource значение CancellationTokenSource.CreateLinkedTokenSource(cancellationToken)
```

<a id="sym-13826"></a>

## Dispose

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V1/BundleReader.cs, строка 116 · method

```
Dispose()
```

AST · строки 116–119

```
118 Вызывает CancellationSource.Dispose()
```

<a id="sym-13827"></a>

## BundleReader

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V1/BundleReader.cs, строка 152 · method

```
BundleReader(BundleStorageNamespace store, BundleCache cache, ILogger logger)
```

Границы Ctags · строки 152–157

```
154 Записывает в _store значение store
155 Записывает в _cache значение cache
156 Записывает в _logger значение logger
```

<a id="sym-13828"></a>

## ReadHeaderAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V1/BundleReader.cs, строка 167 · method

```
ReadHeaderAsync(BlobLocator locator, CancellationToken cancellationToken)
```

AST · строки 167–193

```
170 Если _cache.TryGetCachedHeader(locator, out BundleInfo? cachedBundleInfo)
172   Возвращает cachedBundleInfo.Header
176 Объявляет — QueuedBundle? bundle = null;
177 Под блокировкой — lock (_queueLock)
179   Записывает в bundle значение FindOrAddBundle(locator)
180   Операция — bundle.InfoRefCount++
184 Защищённый блок — try
186   Объявляет — BundleInfo bundleInfo = await bundle.BundleInfo.Task.WaitAsync(cancellationToken);
187   Возвращает bundleInfo.Header
189 finally
191   Операция — await CancelBundleRequestAsync(bundle, () => bundle.InfoRefCount--)
```

<a id="sym-13829"></a>

## GetDecodeTaskKey

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V1/BundleReader.cs, строка 195 · method

```
GetDecodeTaskKey(BlobLocator locator, int packetIdx)
```

AST · строки 195–195

```
195 Результат выражения — $"{locator}#{packetIdx}"
```

<a id="sym-13830"></a>

## ReadPacketAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V1/BundleReader.cs, строка 204 · method

```
ReadPacketAsync(BlobLocator locator, int packetIdx, CancellationToken cancellationToken)
```

AST · строки 204–230

```
206 Объявляет — ReadOnlyMemory<byte> cachedDecodedPacket;
207 Если _cache.TryGetCachedDecodedPacket(locator, packetIdx, out cachedDecodedPacket)
209   Возвращает cachedDecodedPacket
213 Объявляет — Task<ReadOnlyMemory<byte>>? decodeTask;
214 Под блокировкой — lock (_queueLock)
216   Если _cache.TryGetCachedDecodedPacket(locator, packetIdx, out cachedDecodedPacket)
218     Возвращает cachedDecodedPacket
221   Объявляет — string decodedCacheKey = GetDecodeTaskKey(locator, packetIdx);
222   Если !_decodeTasks.TryGetValue(decodedCacheKey, out decodeTask)
224     Записывает в decodeTask значение Task.Run(() => ReadAndDecodePacketAsync(locator, packetIdx, CancellationToken.None), CancellationToken.None)
225     Вызывает _decodeTasks.Add(decodedCacheKey, decodeTask)
229 Возвращает await decodeTask.WaitAsync(cancellationToken)
```

<a id="sym-13831"></a>

## ReadAndDecodePacketAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V1/BundleReader.cs, строка 232 · method

```
ReadAndDecodePacketAsync(BlobLocator locator, int packetIdx, CancellationToken cancellationToken)
```

AST · строки 232–252

```
234 Объявляет — BundleHeader header = await ReadHeaderAsync(locator, cancellationToken);
235 Объявляет — ReadOnlyMemory<byte> encodedPacket = await ReadEncodedPacketAsync(locator, packetIdx, cancellationToken);
237 Объявляет — BundlePacket packet = header.Packets[packetIdx];
239 Объявляет — byte[] decodedPacket = new byte[packet.DecodedLength];
240 Объявляет — Stopwatch decodeTimer = Stopwatch.StartNew();
241 Вызывает BundleData.Decompress(packet.CompressionFormat, encodedPacket, decodedPacket)
242 Вызывает Interlocked.Add(ref _decodeTimeTicks, decodeTimer.ElapsedTicks)
243 Вызывает _cache.AddCachedDecodedPacket(locator, packetIdx, decodedPacket)
245 Под блокировкой — lock (_queueLock)
247   Объявляет — string decodedCacheKey = GetDecodeTaskKey(locator, packetIdx);
248   Вызывает _decodeTasks.Remove(decodedCacheKey)
251 Возвращает decodedPacket
```

<a id="sym-13832"></a>

## ReadEncodedPacketAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V1/BundleReader.cs, строка 261 · method

```
ReadEncodedPacketAsync(BlobLocator locator, int packetIdx, CancellationToken cancellationToken)
```

AST · строки 261–289

```
264 Объявляет — QueuedBundle? bundle = null;
265 Объявляет — QueuedPacket? packet = null;
266 Под блокировкой — lock (_queueLock)
268   Если _cache.TryGetCachedEncodedPacket(locator, packetIdx, out ReadOnlyMemory<byte> cachedEncodedPacket)
270     Возвращает cachedEncodedPacket
273   Записывает в bundle значение FindOrAddBundle(locator)
274   Записывает в packet значение bundle.AddPacket(packetIdx)
278 Область использования — using (CancellationTokenRegistration registration = cancellationToken.Register(() => packet.CompletionSource.TrySetCanceled()))
280   Защищённый блок — try
282     Возвращает await packet.CompletionSource.Task
284   finally
286     Операция — await CancelBundleRequestAsync(bundle, () => bundle.QueuedPackets.Remove(packet))
```

<a id="sym-13833"></a>

## FindOrAddBundle

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V1/BundleReader.cs, строка 291 · method

```
FindOrAddBundle(BlobLocator locator)
```

AST · строки 291–301

```
293 Объявляет — QueuedBundle? bundle = _queuedBundles.FirstOrDefault(x => x.Locator == locator);
294 Если bundle == null
296   Записывает в bundle значение new QueuedBundle(locator)
297   Записывает в bundle.WorkerTask значение Task.Run(() => HandleBundleRequestsAsync(bundle), bundle.CancellationSource.Token)
298   Вызывает _queuedBundles.Add(bundle)
300 Возвращает bundle
```

<a id="sym-13834"></a>

## HandleBundleRequestsAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V1/BundleReader.cs, строка 303 · method

```
HandleBundleRequestsAsync(QueuedBundle bundle)
```

AST · строки 303–395

```
306 Объявляет — BundleInfo? bundleInfo;
307 Если !_cache.TryGetCachedHeader(bundle.Locator, out bundleInfo)
309   Защищённый блок — try
311     Записывает в bundleInfo значение await ReadBundleInfoAsync(bundle, bundle.CancellationSource.Token)
312     Вызывает _cache.AddCachedHeader(bundle.Locator, bundleInfo)
314     Обработчик исключения — catch (Exception ex)
316       Вызывает bundle.BundleInfo.SetException(ex)
317       Завершает вызов без значения
320 Вызывает bundle.BundleInfo.SetResult(bundleInfo)
323 Цикл — for (; ; )
326   Объявляет — PendingRead? pendingRead;
327   Под блокировкой — lock (_queueLock)
330     Вызывает bundle.PendingRead?.Dispose()
331     Записывает в bundle.PendingRead значение null
334     Если bundle.QueuedPackets.Count == 0
336       Записывает в bundle.Complete значение true
337       Вызывает _queuedBundles.Remove(bundle)
338       Выходит из ближайшего цикла или switch — break;
342     Объявляет — int minPacketIdx = bundle.QueuedPackets[0].PacketIdx;
343     Объявляет — int maxPacketIdx = minPacketIdx;
345     Объявляет — long length = 0;
346     Цикл — for (int packetIdx = minPacketIdx; packetIdx < bundleInfo.Header.Packets.Count; packetIdx++)
348       Обновляет length операцией += с bundleInfo.Header.Packets[packetIdx].EncodedLength
349       Если length > DefaultFetchSize
351         Выходит из ближайшего цикла или switch — break;
353       Записывает в maxPacketIdx значение packetIdx
357     Записывает в pendingRead значение new PendingRead(minPacketIdx, maxPacketIdx, bundle.CancellationSource.Token)
358     Записывает в bundle.PendingRead значение pendingRead
362   Защищённый блок — try
364     Операция — await ReadEncodedPacketsAsync(bundle, bundle.PendingRead.MinPacketIdx, bundle.PendingRead.MaxPacketIdx, pendingRead.CancellationSource.Token)
366     Обработчик исключения — catch (OperationCanceledException ex)
368       Вызывает _logger.LogTrace(ex, "Read from bundle was cancelled")
370     Обработчик исключения — catch (Exception ex)
372       Вызывает _logger.LogError(ex, "Error reading from bundle: {Message}", ex.Message)
374       Под блокировкой — lock (_queueLock)
376         Объявляет — List<QueuedPacket> packets = bundle.QueuedPackets;
377         Цикл — for (int idx = 0; idx < packets.Count && packets[idx].PacketIdx <= pendingRead.MaxPacketIdx; idx++)
379           Если packets[idx].PacketIdx >= pendingRead.MinPacketIdx
381             Вызывает packets[idx].CompletionSource.TrySetException(ex)
382             Вызывает packets.RemoveAt(idx--)
390 Под блокировкой — lock (_queueLock)
392   Вызывает bundle.CancellationSource.Dispose()
393   Записывает в bundle.CancellationSource значение null!
```

<a id="sym-13835"></a>

## CancelBundleRequestAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V1/BundleReader.cs, строка 397 · method

```
CancelBundleRequestAsync(QueuedBundle bundle, Action updateAction)
```

AST · строки 397–424

```
400 Объявляет — Task? workerTask = null;
401 Под блокировкой — lock (_queueLock)
403   Вызывает updateAction()
406   Если bundle.InfoRefCount == 0 && bundle.QueuedPackets.Count == 0
408     Записывает в workerTask значение bundle.WorkerTask
409     Вызывает _queuedBundles.Remove(bundle)
414 Если workerTask != null
416   Операция — await workerTask
418   Защищённый блок — try
420     Операция — await bundle.BundleInfo.Task
422     Обработчик исключения — catch
```

<a id="sym-13836"></a>

## ReadBundleInfoAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V1/BundleReader.cs, строка 435 · method

```
ReadBundleInfoAsync(QueuedBundle bundle, CancellationToken cancellationToken)
```

AST · строки 435–482

```
437 Вызывает Interlocked.Increment(ref _numHeaderReads)
439 Объявляет — int prefetchSize = _cache != null ? DefaultFetchSize : DefaultUncachedFetchSize;
440 Цикл — for (; ; )
442   Область использования — await using (Stream stream = await _store.Backend.OpenBlobAsync(bundle.Locator, 0, prefetchSize, cancellationToken))
445     Объявляет — byte[] prelude = new byte[BundleSignature.NumBytes];
446     Операция — await stream.ReadFixedLengthBytesAsync(prelude, cancellationToken)
449     Объявляет — BundleSignature signature = BundleSignature.Read(prelude);
450     Если signature.HeaderLength > prefetchSize
452       Записывает в prefetchSize значение signature.HeaderLength
453       Переходит к следующей итерации — continue;
457     Объявляет — BundleHeader header = await BundleHeader.ReadAsync(signature, stream, cancellationToken);
460     Объявляет — BundleInfo bundleInfo = new(bundle.Locator, header, signature.HeaderLength);
463     Объявляет — int packetOffset = signature.HeaderLength;
464     Цикл — for (int packetIdx = 0; packetIdx < header.Packets.Count; packetIdx++)
466       Объявляет — BundlePacket packet = header.Packets[packetIdx];
468       Объявляет — int packetLength = packet.EncodedLength;
469       Если packetOffset + packetLength > prefetchSize
471         Выходит из ближайшего цикла или switch — break;
473       Обновляет packetOffset операцией += с packetLength
475       Операция — await ReadEncodedPacketFromStreamAsync(bundle, packetIdx, packet, stream, cancellationToken)
478     Вызывает Interlocked.Add(ref _numBytesRead, packetOffset)
479     Возвращает bundleInfo
```

<a id="sym-13837"></a>

## ReadEncodedPacketsAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V1/BundleReader.cs, строка 484 · method

```
ReadEncodedPacketsAsync(QueuedBundle bundle, int minPacketIdx, int maxPacketIdx, CancellationToken cancellationToken)
```

AST · строки 484–506

```
486 Объявляет — BundleInfo bundleInfo = await bundle.BundleInfo.Task;
488 Объявляет — BundlePacket minPacket = bundleInfo.Header.Packets[minPacketIdx];
489 Объявляет — int minOffset = minPacket.EncodedOffset;
491 Объявляет — BundlePacket maxPacket = bundleInfo.Header.Packets[maxPacketIdx];
492 Объявляет — int maxOffset = maxPacket.EncodedOffset + maxPacket.EncodedLength;
494 Вызывает Interlocked.Increment(ref _numPacketReads)
495 Вызывает Interlocked.Add(ref _numBytesRead, maxOffset - minOffset)
497 Область использования — await using (Stream stream = await _store.Backend.OpenBlobAsync(bundleInfo.Locator, bundleInfo.HeaderLength + minOffset, maxOffset - minOffset, cancellationToken))
500   Цикл — for (int packetIdx = minPacketIdx; packetIdx <= maxPacketIdx; packetIdx++)
502     Объявляет — BundlePacket packet = bundleInfo.Header.Packets[packetIdx];
503     Операция — await ReadEncodedPacketFromStreamAsync(bundle, packetIdx, packet, stream, cancellationToken)
```

<a id="sym-13838"></a>

## ReadEncodedPacketFromStreamAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V1/BundleReader.cs, строка 508 · method

```
ReadEncodedPacketFromStreamAsync(QueuedBundle bundle, int packetIdx, BundlePacket packet, Stream stream, CancellationToken cancellationToken)
```

AST · строки 508–527

```
510 Объявляет — byte[] data = new byte[packet.EncodedLength];
511 Операция — await stream.ReadFixedLengthBytesAsync(data, cancellationToken)
513 Под блокировкой — lock (_queueLock)
515   Вызывает _cache.AddCachedEncodedPacket(bundle.Locator, packetIdx, data)
517   Объявляет — List<QueuedPacket> packets = bundle.QueuedPackets;
518   Цикл — for (int idx = 0; idx < packets.Count && packets[idx].PacketIdx <= packetIdx; idx++)
520     Если packets[idx].PacketIdx == packetIdx
522       Вызывает packets[idx].CompletionSource.TrySetResult(data)
523       Вызывает packets.RemoveAt(idx--)
```

<a id="sym-13839"></a>

## ReadNodeDataAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V1/BundleReader.cs, строка 538 · method

```
ReadNodeDataAsync(BlobLocator bundleLocator, int exportIdx, CancellationToken cancellationToken = default)
```

AST · строки 538–578

```
540 Объявляет — BundleHeader header = await ReadHeaderAsync(bundleLocator, cancellationToken);
541 Объявляет — BundleExport export = header.Exports[exportIdx];
543 Объявляет — Dictionary<BlobLocator, BundleHandle> locatorToBundleHandle = [];
545 Объявляет — List<IBlobRef> imports = new(export.References.Count);
546 Перебор — foreach (BundleExportRef reference in export.References)
548   Объявляет — BlobLocator importBlob;
549   Если reference.ImportIdx == -1
551     Записывает в importBlob значение bundleLocator
554   Иначе
555     Записывает в importBlob значение header.Imports[reference.ImportIdx]
558   Объявляет — BundleHandle? importBundle;
559   Если !locatorToBundleHandle.TryGetValue(importBlob, out importBundle)
561     Записывает в importBundle значение new FlushedBundleHandle(_store, importBlob)
562     Вызывает locatorToBundleHandle.Add(importBlob, importBundle)
565   Вызывает Debug.Assert(importBlob.IsValid())
566   Вызывает imports.Add(new FlushedNodeHandle(this, importBlob, importBundle, reference.NodeIdx))
569 Объявляет — ReadOnlyMemory<byte> nodeData = ReadOnlyMemory<byte>.Empty;
570 Если export.Length > 0
572   Объявляет — ReadOnlyMemory<byte> packetData = await ReadPacketAsync(bundleLocator, export.Packet, cancellationToken);
573   Записывает в nodeData значение packetData.Slice(export.Offset, export.Length)
576 Объявляет — BlobType nodeType = header.Types[export.TypeIdx];
577 Возвращает new BlobData(nodeType, nodeData, imports)
```

<a id="sym-13840"></a>

## GetStats

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V1/BundleReader.cs, строка 583 · method

```
GetStats(StorageStats stats)
```

AST · строки 583–601

```
585 Если _numBytesRead > 0
587   Вызывает stats.Add("Num bytes read (v1)", _numBytesRead)
589 Если _numHeaderReads > 0
591   Вызывает stats.Add("Num header reads (v1)", _numHeaderReads)
593 Если _numPacketReads > 0
595   Вызывает stats.Add("Num packet reads (v1)", _numPacketReads)
597 Если _decodeTimeTicks > 0
599   Вызывает stats.Add("Decode time (ms) (v1)", (_decodeTimeTicks * 1000) / Stopwatch.Frequency)
```

<a id="sym-13841"></a>

## FlushedNodeHandle

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V1/BundleWriter.cs, строка 36 · method

```
FlushedNodeHandle(BundleReader reader, BlobLocator bundleLocator, BundleHandle bundleHandle, int exportIdx)
```

Границы Ctags · строки 36–44

```
38 Вызывает Debug.Assert(!bundleLocator.CanUnwrap())
40 Записывает в _reader значение reader
41 Записывает в BundleLocator значение bundleLocator
42 Записывает в Outer значение bundleHandle
43 Записывает в ExportIdx значение exportIdx
```

<a id="sym-13842"></a>

## FlushedNodeHandle

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V1/BundleWriter.cs, строка 46 · method

```
FlushedNodeHandle(BundleReader reader, BlobLocator bundleLocator, BundleHandle bundleHandle, ReadOnlySpan<byte> fragment)
```

Границы Ctags · строки 46–60

```
48 Вызывает Debug.Assert(!bundleLocator.CanUnwrap())
50 Записывает в _reader значение reader
51 Записывает в BundleLocator значение bundleLocator
52 Записывает в Outer значение bundleHandle
54 Если !Utf8Parser.TryParse(fragment, out int exportIdx, out int bytesConsumed) || bytesConsumed != fragment.Length
56   Выбрасывает исключение — throw new ArgumentException($"Fragment {Encoding.UTF8.GetString(fragment)} is not valid for a bundle export");
59 Записывает в ExportIdx значение exportIdx
```

<a id="sym-13843"></a>

## TryAppendIdentifier

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V1/BundleWriter.cs, строка 63 · method

```
TryAppendIdentifier(Utf8StringBuilder builder)
```

AST · строки 63–67

```
65 Вызывает builder.Append(ExportIdx)
66 Возвращает true
```

<a id="sym-13844"></a>

## TryGetLocator

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V1/BundleWriter.cs, строка 70 · method

```
TryGetLocator(out BlobLocator locator)
```

AST · строки 70–74

```
72 Записывает в locator значение new BlobLocator($"{BundleLocator}#{ExportIdx}")
73 Возвращает true
```

<a id="sym-13845"></a>

## ReadBlobDataAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V1/BundleWriter.cs, строка 77 · method

```
ReadBlobDataAsync(CancellationToken cancellationToken = default)
```

AST · строки 77–77

```
77 Результат выражения — _reader.ReadNodeDataAsync(BundleLocator, ExportIdx, cancellationToken)
```

<a id="sym-13846"></a>

## FlushAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V1/BundleWriter.cs, строка 80 · method

```
FlushAsync(CancellationToken cancellationToken = default)
```

AST · строки 80–80

```
80 Результат выражения — new()
```

<a id="sym-13847"></a>

## GetHashCode

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V1/BundleWriter.cs, строка 86 · method

```
GetHashCode()
```

AST · строки 86–86

```
86 Результат выражения — HashCode.Combine(BundleLocator, ExportIdx)
```

<a id="sym-13848"></a>

## PendingNode

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V1/BundleWriter.cs, строка 119 · method

```
PendingNode(BundleReader reader, BlobType blobType, IoHash hash, int packet, int offset, int length, IReadOnlyList<IBlobRef> imports, IReadOnlyList<AliasInfo> aliases, PendingBundle pendingBundle)
```

Границы Ctags · строки 119–132

```
121 Записывает в _reader значение reader
123 Записывает в BlobType значение blobType
124 Записывает в Hash значение hash
125 Записывает в Packet значение packet
126 Записывает в Offset значение offset
127 Записывает в Length значение length
128 Записывает в Imports значение [.. imports.Select(x => x.Innermost)]
129 Записывает в Aliases значение [.. aliases]
131 Записывает в _pendingBundle значение pendingBundle
```

<a id="sym-13849"></a>

## TryAppendIdentifier

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V1/BundleWriter.cs, строка 135 · method

```
TryAppendIdentifier(Utf8StringBuilder builder)
```

AST · строки 135–138

```
137 Возвращает _flushedHandle?.TryAppendIdentifier(builder) ?? false
```

<a id="sym-13850"></a>

## MarkAsWritten

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V1/BundleWriter.cs, строка 140 · method

```
MarkAsWritten(FlushedNodeHandle flushedHandle)
```

AST · строки 140–148

```
142 Под блокировкой — lock (LockObject)
144   Вызывает Debug.Assert(_flushedHandle == null)
145   Записывает в _flushedHandle значение flushedHandle
146   Записывает в _pendingBundle значение null
```

<a id="sym-13851"></a>

## ReadBlobDataAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V1/BundleWriter.cs, строка 151 · method

```
ReadBlobDataAsync(CancellationToken cancellationToken = default)
```

AST · строки 151–166

```
153 Если _flushedHandle == null
155   Под блокировкой — lock (LockObject)
157     Если _flushedHandle == null
159       Объявляет — ReadOnlyMemory<byte> data = _pendingBundle!.GetNodeData(Packet, Offset, Length);
160       Возвращает new BlobData(BlobType, data, Imports)
165 Возвращает await _flushedHandle!.ReadBlobDataAsync(cancellationToken)
```

<a id="sym-13852"></a>

## FlushAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V1/BundleWriter.cs, строка 169 · method

```
FlushAsync(CancellationToken cancellationToken = default)
```

AST · строки 169–186

```
171 Если _flushedHandle != null
173   Завершает вызов без значения
176 Перебор — foreach (IBlobRef import in Imports)
178   Операция — await import.FlushAsync(cancellationToken)
181 Объявляет — PendingBundle? pendingBundle = _pendingBundle;
182 Если pendingBundle != null
184   Операция — await pendingBundle.FlushAsync(cancellationToken)
```

<a id="sym-13853"></a>

## TryGetLocator

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V1/BundleWriter.cs, строка 189 · method

```
TryGetLocator(out BlobLocator locator)
```

AST · строки 189–197

```
191 Если _flushedHandle == null
193   Записывает в locator значение default
194   Возвращает false
196 Возвращает _flushedHandle.TryGetLocator(out locator)
```

<a id="sym-13854"></a>

## GetHashCode

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V1/BundleWriter.cs, строка 203 · method

```
GetHashCode()
```

AST · строки 203–203

```
203 Результат выражения — RuntimeHelpers.GetHashCode(this)
```

<a id="sym-13855"></a>

## PendingBundle

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V1/BundleWriter.cs, строка 261 · method

```
PendingBundle(BundleReader treeReader, BundleWriter treeWriter, int maxPacketSize, BundleCompressionFormat compressionFormat)
```

Границы Ctags · строки 261–268

```
263 Записывает в _treeReader значение treeReader
264 Записывает в _treeWriter значение treeWriter
265 Записывает в _maxPacketSize значение maxPacketSize
266 Записывает в _compressionFormat значение compressionFormat
267 Записывает в _encodedPacketWriter значение new ChunkedMemoryWriter(1024 * 1024)
```

<a id="sym-13856"></a>

## Dispose

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V1/BundleWriter.cs, строка 271 · method

```
Dispose()
```

AST · строки 271–281

```
273 Если !CompleteTask.IsCompleted
275   Вызывает _completeEvent.TrySetException(new ObjectDisposedException($"Bundle {BundleId} has been disposed. Make sure to call FlushAsync() on forked writers that may have dependencies before disposing.", $"Bundle {BundleId}"))
278 Вызывает _currentPacket?.Dispose()
279 Записывает в _currentPacket значение null
280 Вызывает _encodedPacketWriter.Dispose()
```

<a id="sym-13857"></a>

## IsFull

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V1/BundleWriter.cs, строка 284 · method

```
IsFull()
```

AST · строки 284–284

```
284 Результат выражения — (_queue.Count + 1000) >= BundleHeader.MaxExports || (_queuedRefs + 1000) >= BundleHeader.MaxExportRefs
```

<a id="sym-13858"></a>

## IsComplete

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V1/BundleWriter.cs, строка 287 · method

```
IsComplete()
```

AST · строки 287–287

```
287 Результат выражения — CompleteTask.IsCompleted
```

<a id="sym-13859"></a>

## AddDependencyOn

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V1/BundleWriter.cs, строка 290 · method

```
AddDependencyOn(PendingBundle bundle, ILogger? traceLogger)
```

AST · строки 290–299

```
292 Если bundle != this
294   Если _dependencies.Add(bundle.CompleteTask)
296     Вызывает traceLogger?.LogInformation("Added dependency from bundle {BundleId} on {OtherBundleId}", BundleId, bundle.BundleId)
```

<a id="sym-13860"></a>

## GetBuffer

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V1/BundleWriter.cs, строка 302 · method

```
GetBuffer(int usedSize, int desiredSize)
```

AST · строки 302–319

```
304 Если _currentPacket == null
306   Записывает в _currentPacket значение MemoryPool<byte>.Shared.Rent(Math.Max(_maxPacketSize, desiredSize))
308 Иначе
308   Если _currentPacketLength + desiredSize > _currentPacket.Memory.Length
310     Объявляет — IMemoryOwner<byte> nextPacket = MemoryPool<byte>.Shared.Rent(Math.Max(_maxPacketSize, desiredSize));
311     Если usedSize > 0
313       Вызывает _currentPacket.Memory.Slice(_currentPacketLength, usedSize).CopyTo(nextPacket.Memory)
315     Вызывает FlushPacket()
316     Записывает в _currentPacket значение nextPacket
318 Возвращает _currentPacket.Memory.Slice(_currentPacketLength, desiredSize)
```

<a id="sym-13861"></a>

## WriteNode

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V1/BundleWriter.cs, строка 322 · method

```
WriteNode(BlobType blobType, int size, IReadOnlyList<IBlobRef> refs, IReadOnlyList<AliasInfo> aliases)
```

AST · строки 322–334

```
324 Объявляет — IoHash hash = IoHash.Compute(GetBuffer(size, size).Span);
326 Объявляет — PendingNode pendingNode = new(_treeReader, blobType, hash, _currentPacketIdx, _currentPacketLength, (int)size, refs, aliases, this);
327 Обновляет _currentPacketLength операцией += с pendingNode.Length
328 Обновляет UncompressedLength операцией += с pendingNode.Length
330 Вызывает _queue.Add(pendingNode)
331 Обновляет _queuedRefs операцией += с pendingNode.Imports.Length
333 Возвращает pendingNode
```

<a id="sym-13862"></a>

## GetNodeData

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V1/BundleWriter.cs, строка 336 · method

```
GetNodeData(int packetIdx, int offset, int length)
```

AST · строки 336–365

```
338 Под блокировкой — lock (_lockObject)
340   Если packetIdx < _packets.Count
342     Объявляет — BundlePacket packet = _packets[packetIdx];
344     Объявляет — ReadOnlySequence<byte> sequence = _encodedPacketWriter.AsSequence(packet.EncodedOffset, packet.EncodedLength);
345     Если !sequence.IsSingleSegment
347       Выбрасывает исключение — throw new InvalidOperationException();
350     Область использования — using (IMemoryOwner<byte> decodeBuffer = MemoryPool<byte>.Shared.Rent(packet.DecodedLength))
352       Вызывает BundleData.Decompress(_compressionFormat, sequence.First, decodeBuffer.Memory)
353       Возвращает decodeBuffer.Memory.Slice(offset, length).ToArray()
356   Иначе
356     Если packetIdx == _currentPacketIdx
358       Возвращает _currentPacket!.Memory.Slice(offset, length).ToArray()
361     Иначе
362       Возвращает ReadOnlyMemory<byte>.Empty
```

<a id="sym-13863"></a>

## FlushPacket

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V1/BundleWriter.cs, строка 368 · method

```
FlushPacket()
```

AST · строки 368–388

```
370 Если _currentPacket != null
372   Объявляет — IMemoryOwner<byte> currentPacket = _currentPacket;
373   Объявляет — int currentPacketLength = _currentPacketLength;
375   Если currentPacketLength > 0
377     Записывает в _compressPacketsTask значение _compressPacketsTask.ContinueWith(x => CompressPacket(currentPacket, currentPacketLength), TaskScheduler.Default)
378     Операция — _currentPacketIdx++
381   Иначе
382     Вызывает currentPacket.Dispose()
385   Записывает в _currentPacket значение null
386   Записывает в _currentPacketLength значение 0
```

<a id="sym-13864"></a>

## CompressPacket

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V1/BundleWriter.cs, строка 390 · method

```
CompressPacket(IMemoryOwner<byte> packetData, int length)
```

AST · строки 390–403

```
392 Под блокировкой — lock (_lockObject)
394   Объявляет — int encodedLength = BundleData.Compress(_compressionFormat, packetData.Memory.Slice(0, length), _encodedPacketWriter);
396   Объявляет — int encodedOffset = (_packets.Count == 0) ? 0 : _packets[^1].EncodedOffset + _packets[^1].EncodedLength;
397   Объявляет — BundlePacket packet = new(_compressionFormat, encodedOffset, encodedLength, length);
398   Вызывает _packets.Add(packet)
399   Вызывает Interlocked.Add(ref _compressedLength, encodedLength)
401   Вызывает packetData.Dispose()
```

<a id="sym-13865"></a>

## WriteAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V1/BundleWriter.cs, строка 426 · method

```
WriteAsync(BundleStorageNamespace store, string? basePath, ILogger? traceLogger)
```

AST · строки 426–481

```
428 Вызывает traceLogger?.LogInformation("Marking bundle {BundleId} as complete ({NumNodes} nodes); adding to write queue.", BundleId, _queue.Count)
430 Операция — await FlushDependenciesAsync(traceLogger, CancellationToken.None)
432 Защищённый блок — try
434   Записывает в (BundleHeader header, List<ReadOnlyMemory<byte>> packets) значение CreateBundle()
437   Объявляет — HashSet<BlobLocator> imports = [];
438   Перебор — foreach (BlobLocator import in header.Imports)
440     Вызывает imports.Add(import.BaseLocator)
444   Объявляет — ReadOnlySequenceBuilder<byte> sequence = new();
445   Вызывает header.AppendTo(sequence)
447   Перебор — foreach (ReadOnlyMemory<byte> packet in packets)
449     Вызывает sequence.Append(packet)
453   Объявляет — BlobLocator locator;
454   Область использования — using (ReadOnlySequenceStream stream = new(sequence.Construct()))
456     Записывает в locator значение await store.Backend.WriteBlobAsync(stream, imports, basePath, CancellationToken.None)
459   Вызывает traceLogger?.LogInformation("Written bundle {BundleId} as {Locator}", BundleId, locator)
461   Объявляет — FlushedBundleHandle handle = new(store, locator);
462   Цикл — for (int idx = 0; idx < _queue.Count; idx++)
464     Объявляет — PendingNode node = _queue[idx];
466     Объявляет — FlushedNodeHandle flushedHandle = new(_treeReader, locator, handle, idx);
467     Вызывает _queue[idx].MarkAsWritten(flushedHandle)
469     Перебор — foreach (AliasInfo alias in node.Aliases)
471       Операция — await store.AddAliasAsync(alias.Name, flushedHandle, alias.Rank, alias.Data, CancellationToken.None)
475   Вызывает _completeEvent.SetResult(true)
477   Обработчик исключения — catch (Exception ex)
479     Вызывает _completeEvent.SetException(ex)
```

<a id="sym-13866"></a>

## CreateBundle

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V1/BundleWriter.cs, строка 487 · method

```
CreateBundle()
```

AST · строки 487–493

```
489 Под блокировкой — lock (_lockObject)
491   Возвращает CreateBundleInternal()
```

<a id="sym-13867"></a>

## CreateBundleInternal

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V1/BundleWriter.cs, строка 495 · method

```
CreateBundleInternal()
```

AST · строки 495–567

```
498 Объявляет — List<BlobLocator> imports = [];
499 Объявляет — Dictionary<BlobLocator, int> importToIndex = [];
502 Объявляет — List<BlobType> types = [];
503 Объявляет — Dictionary<BlobType, int> typeToIndex = [];
506 Объявляет — Dictionary<IBlobRef, BundleExportRef> nodeHandleToExportRef = [];
507 Цикл — for (int exportIdx = 0; exportIdx < _queue.Count; exportIdx++)
509   Объявляет — IBlobRef handle = _queue[exportIdx];
510   Записывает в nodeHandleToExportRef[handle] значение new BundleExportRef(-1, exportIdx)
514 Объявляет — List<BundleExport> exports = new(_queue.Count);
515 Перебор — foreach (PendingNode nodeInfo in _queue)
517   Объявляет — int typeIdx = FindOrAddItemIndex(nodeInfo.BlobType, types, typeToIndex);
519   Объявляет — List<BundleExportRef> exportRefs = [];
520   Перебор — foreach (IBlobRef import in nodeInfo.Imports)
522     Объявляет — BundleExportRef exportRef;
523     Если !nodeHandleToExportRef.TryGetValue(import, out exportRef)
525       Объявляет — FlushedNodeHandle? flushedHandle = import as FlushedNodeHandle;
526       Если flushedHandle == null
528         Записывает в flushedHandle значение (import as PendingNode)?.FlushedNodeHandle
529         Если flushedHandle == null
531           Выбрасывает исключение — throw new InvalidOperationException($"Node {import.GetLocator()} is not a bundle node");
535       Объявляет — int importIdx = FindOrAddItemIndex(flushedHandle.BundleLocator, imports, importToIndex);
536       Записывает в exportRef значение new BundleExportRef(importIdx, flushedHandle.ExportIdx)
538     Вызывает exportRefs.Add(exportRef)
541   Объявляет — BundleExport export = new(typeIdx, nodeInfo.Packet, nodeInfo.Offset, nodeInfo.Length, exportRefs);
542   Вызывает exports.Add(export)
546 Объявляет — List<ReadOnlyMemory<byte>> packetData = new(_packets.Count);
547 Перебор — foreach (ReadOnlyMemory<byte> segment in _encodedPacketWriter.AsSequence())
549   Объявляет — int offset = 0;
550   Цикл с условием — while (packetData.Count < _packets.Count)
552     Объявляет — BundlePacket packet = _packets[packetData.Count];
553     Объявляет — int next = offset + packet.EncodedLength;
555     Если next > segment.Length
557       Выходит из ближайшего цикла или switch — break;
559     Вызывает packetData.Add(segment.Slice(offset, packet.EncodedLength))
560     Записывает в offset значение next
565 Объявляет — BundleHeader header = new([.. types], [.. imports], [.. exports], [.. _packets]);
566 Возвращает (header, packetData)
```

<a id="sym-13868"></a>

## WriteQueue

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V1/BundleWriter.cs, строка 593 · method

```
WriteQueue(BundleStorageNamespace store, string? basePath, long maxMemoryFootprint, ILogger? traceLogger)
```

Границы Ctags · строки 593–600

```
595 Записывает в _store значение store
596 Записывает в _basePath значение basePath
597 Записывает в _maxMemoryFootprint значение maxMemoryFootprint
598 Записывает в _refCount значение 1
599 Записывает в _traceLogger значение traceLogger
```

<a id="sym-13869"></a>

## AddRef

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V1/BundleWriter.cs, строка 602 · method

```
AddRef()
```

AST · строки 602–605

```
604 Вызывает Interlocked.Increment(ref _refCount)
```

<a id="sym-13870"></a>

## ReleaseAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V1/BundleWriter.cs, строка 607 · method

```
ReleaseAsync()
```

AST · строки 607–613

```
609 Если Interlocked.Decrement(ref _refCount) == 0
611   Операция — await FlushAsync(CancellationToken.None)
```

<a id="sym-13871"></a>

## AddAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V1/BundleWriter.cs, строка 615 · method

```
AddAsync(PendingBundle pendingBundle, CancellationToken cancellationToken)
```

AST · строки 615–645

```
617 Под блокировкой — lock (_writeTasks)
619   Вызывает _writeTasks.RemoveCompleteTasks()
622 Операция — await pendingBundle.FlushDependenciesAsync(_traceLogger, cancellationToken)
624 Цикл — for (; ; )
626   Объявляет — Task completeTask = _completeEvent.Task;
628   Объявляет — long memoryFootprint = Interlocked.CompareExchange(ref _memoryFootprint, 0, 0);
629   Объявляет — long newMemoryFootprint = memoryFootprint + pendingBundle.CompressedLength;
631   Если memoryFootprint > 0 && newMemoryFootprint > _maxMemoryFootprint
633     Операция — await completeTask
635   Иначе
635     Если Interlocked.CompareExchange(ref _memoryFootprint, newMemoryFootprint, memoryFootprint) == memoryFootprint
637       Выходит из ближайшего цикла или switch — break;
641 Под блокировкой — lock (_writeTasks)
643   Вызывает _writeTasks.Add(WriteAsync(pendingBundle))
```

<a id="sym-13872"></a>

## FlushAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V1/BundleWriter.cs, строка 647 · method

```
FlushAsync(CancellationToken cancellationToken)
```

AST · строки 647–655

```
649 Объявляет — Task[] writeTasks;
650 Под блокировкой — lock (_writeTasks)
652   Записывает в writeTasks значение [.. _writeTasks]
654 Операция — await Task.WhenAll(writeTasks).WaitAsync(cancellationToken)
```

<a id="sym-13873"></a>

## WriteAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V1/BundleWriter.cs, строка 657 · method

```
WriteAsync(PendingBundle pendingBundle)
```

AST · строки 657–663

```
659 Операция — await pendingBundle.WriteAsync(_store, _basePath, _traceLogger)
660 Вызывает Interlocked.Add(ref _memoryFootprint, -pendingBundle.CompressedLength)
661 Вызывает pendingBundle.Dispose()
662 Вызывает _completeEvent.Pulse()
```

<a id="sym-13874"></a>

## BundleWriter

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V1/BundleWriter.cs, строка 690 · method

```
BundleWriter(BundleStorageNamespace store, BundleReader reader, string? basePath, BundleOptions? bundleOptions = null, BlobSerializerOptions? blobSerializerOptions = null, ILogger? traceLogger = null)
```

Границы Ctags · строки 690–693

```
692 Пустое тело функции.
```

<a id="sym-13875"></a>

## BundleWriter

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V1/BundleWriter.cs, строка 699 · method

```
BundleWriter(BundleWriter other)
```

Границы Ctags · строки 699–703

```
702 Вызывает _writeQueue.AddRef()
```

<a id="sym-13876"></a>

## BundleWriter

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V1/BundleWriter.cs, строка 708 · method

```
BundleWriter(BundleStorageNamespace store, BundleReader reader, string? basePath, BundleOptions? bundleOptions, WriteQueue? writeQueue, BlobSerializerOptions? blobSerializerOptions, ILogger? traceLogger = null)
```

Границы Ctags · строки 708–717

```
711 Записывает в _store значение store
712 Записывает в _reader значение reader
713 Записывает в _basePath значение basePath
714 Записывает в _bundleOptions значение bundleOptions ?? s_defaultOptions
715 Записывает в _writeQueue значение writeQueue ?? new WriteQueue(store, basePath, _bundleOptions.MaxWriteQueueLength, traceLogger)
716 Записывает в TraceLogger значение traceLogger
```

<a id="sym-13877"></a>

## Fork

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V1/BundleWriter.cs, строка 720 · method

```
Fork()
```

AST · строки 720–720

```
720 Результат выражения — new BundleWriter(this)
```

<a id="sym-13878"></a>

## DisposeAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V1/BundleWriter.cs, строка 723 · method

```
DisposeAsync()
```

AST · строки 723–734

```
725 Если !_disposed
727   Операция — await FlushAsync()
728   Операция — await _writeQueue.ReleaseAsync()
729   Записывает в _disposed значение true
732 Вызывает _currentBundle?.Dispose()
733 Записывает в _currentBundle значение null
```

<a id="sym-13879"></a>

## CompleteAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V1/BundleWriter.cs, строка 739 · method

```
CompleteAsync(CancellationToken cancellationToken)
```

AST · строки 739–746

```
741 Если _currentBundle != null
743   Операция — await _writeQueue.AddAsync(_currentBundle, cancellationToken)
744   Записывает в _currentBundle значение null
```

<a id="sym-13880"></a>

## GetOutputBuffer

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V1/BundleWriter.cs, строка 754 · method

```
GetOutputBuffer(int usedSize, int desiredSize)
```

AST · строки 754–758

```
756 Объявляет — PendingBundle currentBundle = GetCurrentBundle();
757 Возвращает currentBundle.GetBuffer(usedSize, desiredSize)
```

<a id="sym-13881"></a>

## WriteBlobAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V1/BundleWriter.cs, строка 769 · method

```
WriteBlobAsync(BlobType type, int size, IReadOnlyList<IBlobRef> imports, IReadOnlyList<AliasInfo> aliases, CancellationToken cancellationToken = default)
```

AST · строки 769–794

```
771 Объявляет — PendingBundle currentBundle = GetCurrentBundle();
774 Объявляет — PendingNode pendingNode = currentBundle.WriteNode(type, size, imports, aliases);
775 Вызывает TraceLogger?.LogInformation("Added new node for {NodeKey} in bundle {BundleId}", pendingNode, currentBundle.BundleId)
778 Перебор — foreach (IBlobRef import in imports)
780   Объявляет — PendingNode? pendingReference = import.Innermost as PendingNode;
781   Если pendingReference?.PendingBundle != null
783     Вызывает currentBundle.AddDependencyOn(pendingReference.PendingBundle, TraceLogger)
788 Если currentBundle.UncompressedLength > _bundleOptions.MaxBlobSize || currentBundle.IsFull()
790   Операция — await CompleteAsync(cancellationToken)
793 Возвращает pendingNode
```

<a id="sym-13882"></a>

## GetCurrentBundle

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V1/BundleWriter.cs, строка 796 · method

```
GetCurrentBundle()
```

AST · строки 796–804

```
798 Если _currentBundle == null
800   Объявляет — int bufferSize = (int)(_bundleOptions.MinCompressionPacketSize * 1.2);
801   Записывает в _currentBundle значение new PendingBundle(_reader, this, bufferSize, _bundleOptions.CompressionFormat)
803 Возвращает _currentBundle
```

<a id="sym-13883"></a>

## FlushAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V1/BundleWriter.cs, строка 811 · method

```
FlushAsync(CancellationToken cancellationToken = default)
```

AST · строки 811–817

```
813 Вызывает ObjectDisposedException.ThrowIf(_disposed, this)
815 Операция — await CompleteAsync(cancellationToken)
816 Операция — await _writeQueue.FlushAsync(cancellationToken)
```

<a id="sym-13884"></a>

## FlushAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V2/BundleWriter.cs, строка 33 · method

```
FlushAsync(CancellationToken cancellationToken = default)
```

AST · строки 33–34

```
34 Результат выражения — _bundle.FlushAsync(cancellationToken)
```

<a id="sym-13885"></a>

## ReadExportAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V2/BundleWriter.cs, строка 39 · method

```
ReadExportAsync(int exportIdx, CancellationToken cancellationToken = default)
```

AST · строки 39–49

```
41 Под блокировкой — lock (_bundle.LockObject)
43   Если _flushedHandle == null
45     Возвращает _bundle.GetPendingExport(exportIdx)
48 Возвращает await _flushedHandle!.ReadExportAsync(exportIdx, cancellationToken)
```

<a id="sym-13886"></a>

## PendingBundleHandle

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V2/BundleWriter.cs, строка 83 · method

```
PendingBundleHandle(BundleWriter outer, BlobLocator locator)
```

Границы Ctags · строки 83–94

```
86 Записывает в _outer значение outer
87 Записывает в _storageNamespace значение _outer._storageNamespace
88 Записывает в _bundleCache значение _outer._bundleCache
89 Записывает в _bundleOptions значение _outer._bundleOptions
91 Записывает в _encodedPacketWriter значение new RefCountedMemoryWriter(_bundleCache.Allocator, 65536, nameof(PendingBundleHandle))
93 Вызывает StartPacket()
```

<a id="sym-13887"></a>

## Dispose

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V2/BundleWriter.cs, строка 96 · method

```
Dispose()
```

AST · строки 96–96

```
96 Результат выражения — ReleaseResources()
```

<a id="sym-13888"></a>

## ReleaseResources

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V2/BundleWriter.cs, строка 98 · method

```
ReleaseResources()
```

AST · строки 98–108

```
100 Вызывает _packetWriter?.Dispose()
101 Записывает в _packetWriter значение null
102 Вызывает _encodedPacketWriter?.Dispose()
103 Записывает в _encodedPacketWriter значение null
106 Записывает в _packetHandle значение null
107 Записывает в _pendingExportAliases значение null
```

<a id="sym-13889"></a>

## GetOutputBuffer

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V2/BundleWriter.cs, строка 110 · method

```
GetOutputBuffer(int usedSize, int desiredSize)
```

AST · строки 110–114

```
112 Вызывает RuntimeAssert(_packetWriter != null)
113 Возвращает _packetWriter!.GetOutputBuffer(usedSize, desiredSize)
```

<a id="sym-13890"></a>

## GetPendingExport

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V2/BundleWriter.cs, строка 116 · method

```
GetPendingExport(int exportIdx)
```

AST · строки 116–120

```
118 Вызывает RuntimeAssert(_packetWriter != null)
119 Возвращает _packetWriter.GetExport(exportIdx)
```

<a id="sym-13891"></a>

## CompleteExport

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V2/BundleWriter.cs, строка 122 · method

```
CompleteExport(BlobType type, int size, IReadOnlyList<IBlobRef> imports, IReadOnlyList<AliasInfo> aliases)
```

AST · строки 122–145

```
124 Вызывает RuntimeAssert(_packetWriter != null)
125 Вызывает RuntimeAssert(_packetHandle != null)
127 Объявляет — IoHash hash = IoHash.Compute(_packetWriter.GetOutputBuffer(size, size).Span);
129 Объявляет — int exportIdx = _packetWriter.CompleteExport(size, type, imports);
130 Объявляет — HashedExportHandle exportHandle = new(hash, _packetHandle, exportIdx);
132 Если aliases.Count > 0
134   Обновляет _pendingExportAliases операцией ??= с []
135   Вызывает _pendingExportAliases.AddRange(aliases.Select(x => ((ExportHandle)exportHandle, x)))
138 Если _packetWriter.Length > Math.Min(_bundleOptions.MinCompressionPacketSize, _bundleOptions.MaxBlobSize)
140   Вызывает FinishPacket()
141   Вызывает StartPacket()
144 Возвращает exportHandle
```

<a id="sym-13892"></a>

## StartPacket

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V2/BundleWriter.cs, строка 147 · method

```
StartPacket()
```

AST · строки 147–154

```
149 Вызывает RuntimeAssert(_packetHandle == null)
150 Вызывает RuntimeAssert(_packetWriter == null)
152 Записывает в _packetHandle значение new PendingPacketHandle(this)
153 Записывает в _packetWriter значение new PacketWriter(this, _packetHandle, _bundleCache.Allocator, LockObject)
```

<a id="sym-13893"></a>

## FinishPacket

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V2/BundleWriter.cs, строка 156 · method

```
FinishPacket()
```

AST · строки 156–183

```
158 Вызывает RuntimeAssert(_packetHandle != null)
159 Вызывает RuntimeAssert(_packetWriter != null)
160 Вызывает RuntimeAssert(_encodedPacketWriter != null)
162 Если _packetWriter.GetExportCount() > 0
164   Объявляет — int packetOffset = _encodedPacketWriter.Length;
165   Объявляет — Packet packet = _packetWriter.CompletePacket();
166   Вызывает packet.Encode(_bundleOptions.CompressionFormat, _encodedPacketWriter)
167   Объявляет — int packetLength = _encodedPacketWriter.Length - packetOffset;
170   Под блокировкой — lock (LockObject)
172     Объявляет — FlushedPacketHandle flushedPacketHandle = new(_storageNamespace, this, packetOffset, packetLength, _bundleCache);
173     Вызывает _packetHandle.CompletePacket(flushedPacketHandle)
177 Вызывает _bundleImports.UnionWith(_packetWriter.BundleImports)
179 Вызывает _packetWriter.Dispose()
180 Записывает в _packetWriter значение null
182 Записывает в _packetHandle значение null
```

<a id="sym-13894"></a>

## FlushAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V2/BundleWriter.cs, строка 185 · method

```
FlushAsync(CancellationToken cancellationToken = default)
```

AST · строки 185–192

```
187 Если _flushedHandle == null
189   Объявляет — Task writeTask = await _outer.StartWriteAsync(this, cancellationToken);
190   Операция — await writeTask.WaitAsync(cancellationToken)
```

<a id="sym-13895"></a>

## WriteAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V2/BundleWriter.cs, строка 195 · method

```
WriteAsync(CancellationToken cancellationToken = default)
```

AST · строки 195–238

```
197 Если _encodedPacketWriter == null
199   Завершает вызов без значения
202 Если _packetWriter != null
204   Вызывает FinishPacket()
207 Если _encodedPacketWriter.Length == 0
209   Завершает вызов без значения
213 Объявляет — FlushedBundleHandle flushedHandle;
214 Область использования — using (ReadOnlySequenceStream stream = new(_encodedPacketWriter.AsSequence()))
216   Операция — await _storageNamespace.Backend.WriteBlobAsync(Locator, stream, _bundleImports, cancellationToken)
217   Записывает в flushedHandle значение new FlushedBundleHandle(_storageNamespace, Locator)
221 Объявляет — List<(ExportHandle, AliasInfo)>? pendingExportAliases = _pendingExportAliases;
222 Под блокировкой — lock (LockObject)
224   Записывает в _flushedHandle значение flushedHandle
225   Вызывает ReleaseResources()
231 Если pendingExportAliases != null
233   Перебор — foreach ((ExportHandle exportHandle, AliasInfo aliasInfo) in pendingExportAliases)
235     Операция — await _storageNamespace.AddAliasAsync(aliasInfo.Name, exportHandle, aliasInfo.Rank, aliasInfo.Data, cancellationToken)
```

<a id="sym-13896"></a>

## OpenAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V2/BundleWriter.cs, строка 241 · method

```
OpenAsync(int offset, int? length, CancellationToken cancellationToken = default)
```

AST · строки 241–250

```
243 Если _flushedHandle == null
245   Объявляет — IReadOnlyMemoryOwner<byte> owner = await ReadAsync(offset, length, cancellationToken);
246   Возвращает owner.AsStream()
249 Возвращает await _flushedHandle.OpenAsync(offset, length, cancellationToken)
```

<a id="sym-13897"></a>

## ReadAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V2/BundleWriter.cs, строка 253 · method

```
ReadAsync(int offset, int? length, CancellationToken cancellationToken = default)
```

AST · строки 253–273

```
255 Если _flushedHandle == null
257   Под блокировкой — lock (LockObject)
259     Операция — #pragma warning disable CA1508 // Avoid dead conditional code - need to re-check after locking.
260     Если _flushedHandle == null
263       Вызывает Debug.Assert(_encodedPacketWriter != null)
264       Объявляет — int fetchLength = length ?? (_encodedPacketWriter.Length - offset);
266       Объявляет — IRefCountedHandle<ReadOnlyMemory<byte>> handle = _encodedPacketWriter.AsRefCountedMemory(offset, fetchLength);
267       Возвращает ReadOnlyMemoryOwner.Create(handle.Target, handle)
272 Возвращает await _flushedHandle.ReadAsync(offset, length, cancellationToken)
```

<a id="sym-13898"></a>

## BundleWriter

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V2/BundleWriter.cs, строка 294 · method

```
BundleWriter(BundleStorageNamespace storageNamespace, string? basePath, BundleCache bundleCache, BundleOptions bundleOptions, BlobSerializerOptions? blobOptions, ILogger logger, CancellationToken cancellationToken)
```

Границы Ctags · строки 294–320

```
297 Объявляет — string instanceSuffix = Guid.NewGuid().ToString("n");
299 Записывает в _storageNamespace значение storageNamespace
300 Записывает в _basePath значение basePath
301 Записывает в _bundleOptions значение bundleOptions
302 Записывает в _bundleCache значение bundleCache
303 Записывает в _logger значение logger
304 Записывает в _cancellationToken значение cancellationToken
306 Если String.IsNullOrEmpty(basePath)
308   Записывает в _locatorPrefix значение instanceSuffix
310 Иначе
310   Если basePath.EndsWith('/')
312     Записывает в _locatorPrefix значение $"{basePath}{instanceSuffix}"
315   Иначе
316     Записывает в _locatorPrefix значение $"{basePath}/{instanceSuffix}"
319 Записывает в _currentBundle значение new PendingBundleHandle(this, GetNextLocator())
```

<a id="sym-13899"></a>

## GetNextLocator

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V2/BundleWriter.cs, строка 322 · method

```
GetNextLocator()
```

AST · строки 322–323

```
323 Результат выражения — new($"{_locatorPrefix}_{Interlocked.Increment(ref _locatorSuffix)}")
```

<a id="sym-13900"></a>

## DisposeAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V2/BundleWriter.cs, строка 326 · method

```
DisposeAsync()
```

AST · строки 326–330

```
328 Операция — await FlushAsync()
329 Вызывает _currentBundle.Dispose()
```

<a id="sym-13901"></a>

## WriteCurrentBundleAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V2/BundleWriter.cs, строка 332 · method

```
WriteCurrentBundleAsync(CancellationToken cancellationToken = default)
```

AST · строки 332–336

```
334 Операция — await StartWriteAsync(_currentBundle, cancellationToken)
335 Записывает в _currentBundle значение new PendingBundleHandle(this, GetNextLocator())
```

<a id="sym-13902"></a>

## StartWriteAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V2/BundleWriter.cs, строка 338 · method

```
StartWriteAsync(PendingBundleHandle bundle, CancellationToken cancellationToken)
```

AST · строки 338–362

```
340 Под блокировкой — lock (bundle.LockObject)
342   Объявляет — Task lockTask = bundle._lockTask ??= _bundleCache.WriteSemaphore.WaitAsync(_cancellationToken);
343   Обновляет bundle._writeTask операцией ??= с Task.Run(() => HandleBundleWriteAsync(lockTask, bundle), CancellationToken.None)
346 Защищённый блок — try
348   Операция — await bundle._lockTask.WaitAsync(cancellationToken)
350   Обработчик исключения — catch
352     Операция — await bundle._writeTask
353     Выбрасывает исключение — throw;
356 Под блокировкой — lock (_lockObject)
358   Записывает в _flushTask значение Task.WhenAll(_flushTask, bundle._writeTask)
361 Возвращает bundle._writeTask
```

<a id="sym-13903"></a>

## HandleBundleWriteAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V2/BundleWriter.cs, строка 364 · method

```
HandleBundleWriteAsync(Task lockTask, PendingBundleHandle bundle)
```

AST · строки 364–389

```
367 Операция — await lockTask
370 Защищённый блок — try
372   Операция — await bundle.WriteAsync(_cancellationToken)
374   Обработчик исключения — catch (OperationCanceledException)
376     Вызывает _logger.LogDebug("Write of {Locator} was cancelled", bundle.Locator)
377     Выбрасывает исключение — throw;
379   Обработчик исключения — catch (Exception ex)
381     Вызывает _logger.LogError(ex, "Error writing {Locator}: {Message}", bundle.Locator, ex.Message)
382     Выбрасывает исключение — throw;
384 finally
386   Вызывает bundle.Dispose()
387   Вызывает _bundleCache.WriteSemaphore.Release()
```

<a id="sym-13904"></a>

## FlushAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V2/BundleWriter.cs, строка 392 · method

```
FlushAsync(CancellationToken cancellationToken = default)
```

AST · строки 392–403

```
394 Операция — await WriteCurrentBundleAsync(cancellationToken)
396 Объявляет — Task flushTask;
397 Под блокировкой — lock (_lockObject)
399   Записывает в flushTask значение _flushTask
402 Операция — await flushTask.WaitAsync(cancellationToken)
```

<a id="sym-13905"></a>

## Fork

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V2/BundleWriter.cs, строка 406 · method

```
Fork()
```

AST · строки 406–407

```
407 Результат выражения — new BundleWriter(_storageNamespace, _basePath, _bundleCache, _bundleOptions, Options, _logger, _cancellationToken)
```

<a id="sym-13906"></a>

## GetOutputBuffer

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V2/BundleWriter.cs, строка 410 · method

```
GetOutputBuffer(int usedSize, int desiredSize)
```

AST · строки 410–411

```
411 Результат выражения — _currentBundle.GetOutputBuffer(usedSize, desiredSize)
```

<a id="sym-13907"></a>

## WriteBlobAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V2/BundleWriter.cs, строка 414 · method

```
WriteBlobAsync(BlobType type, int size, IReadOnlyList<IBlobRef> references, IReadOnlyList<AliasInfo> aliases, CancellationToken cancellationToken = default)
```

AST · строки 414–422

```
416 Объявляет — HashedExportHandle exportHandle = _currentBundle.CompleteExport(type, size, references, aliases);
417 Если _currentBundle.Length > _bundleOptions.MaxBlobSize
419   Операция — await WriteCurrentBundleAsync(cancellationToken)
421 Возвращает exportHandle
```

<a id="sym-13908"></a>

## RuntimeAssert

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V2/BundleWriter.cs, строка 427 · method

```
RuntimeAssert([DoesNotReturnIf(false)] bool condition, [CallerArgumentExpression(nameof(condition))] string? message = null)
```

AST · строки 427–433

```
429 Если !condition
431   Выбрасывает исключение — throw new InvalidOperationException($"Condition failed: {message}");
```

<a id="sym-13909"></a>

## ExportHandle

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V2/ExportHandle.cs, строка 38 · method

```
ExportHandle(PacketHandle packet, int exportIdx)
```

Границы Ctags · строки 38–42

```
40 Записывает в _packet значение packet
41 Записывает в _exportIdx значение exportIdx
```

<a id="sym-13910"></a>

## ExportHandle

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V2/ExportHandle.cs, строка 47 · method

```
ExportHandle(PacketHandle packet, ReadOnlySpan<byte> fragment)
```

Границы Ctags · строки 47–54

```
49 Записывает в _packet значение packet
50 Если !TryParse(fragment, out _exportIdx)
52   Выбрасывает исключение — throw new ArgumentException("Invalid fragment");
```

<a id="sym-13911"></a>

## FlushAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V2/ExportHandle.cs, строка 57 · method

```
FlushAsync(CancellationToken cancellationToken = default)
```

AST · строки 57–58

```
58 Результат выражения — Packet.FlushAsync(cancellationToken)
```

<a id="sym-13912"></a>

## ReadBlobDataAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V2/ExportHandle.cs, строка 61 · method

```
ReadBlobDataAsync(CancellationToken cancellationToken = default)
```

AST · строки 61–62

```
62 Результат выражения — Packet.ReadExportAsync(ExportIdx, cancellationToken)
```

<a id="sym-13913"></a>

## TryParse

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V2/ExportHandle.cs, строка 67 · method

```
TryParse(ReadOnlySpan<byte> fragment, out int exportIdx)
```

AST · строки 67–83

```
69 Если !fragment.StartsWith(s_fragmentPrefix)
71   Записывает в exportIdx значение 0
72   Возвращает false
75 Записывает в fragment значение fragment.Slice(s_fragmentPrefix.Length)
76 Если !Utf8Parser.TryParse(fragment, out exportIdx, out int numBytesRead) || numBytesRead != fragment.Length
78   Записывает в exportIdx значение 0
79   Возвращает false
82 Возвращает true
```

<a id="sym-13914"></a>

## GetIdentifier

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V2/ExportHandle.cs, строка 88 · method

```
GetIdentifier()
```

AST · строки 88–93

```
90 Объявляет — Utf8StringBuilder builder = new();
91 Вызывает AppendIdentifier(builder)
92 Возвращает builder.ToUtf8String()
```

<a id="sym-13915"></a>

## TryAppendLocator

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V2/ExportHandle.cs, строка 98 · method

```
TryAppendLocator(Utf8StringBuilder builder)
```

AST · строки 98–107

```
100 Если Packet.TryAppendLocator(builder)
102   Вызывает builder.Append('&')
103   Вызывает AppendIdentifier(builder)
104   Возвращает true
106 Возвращает false
```

<a id="sym-13916"></a>

## AppendIdentifier

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V2/ExportHandle.cs, строка 112 · method

```
AppendIdentifier(Utf8StringBuilder builder)
```

AST · строки 112–116

```
114 Вызывает builder.Append(s_fragmentPrefix)
115 Вызывает builder.Append(_exportIdx)
```

<a id="sym-13917"></a>

## TryGetLocator

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V2/ExportHandle.cs, строка 119 · method

```
TryGetLocator([NotNullWhen(true)] out BlobLocator locator)
```

AST · строки 119–132

```
121 Объявляет — Utf8StringBuilder builder = new();
122 Если TryAppendLocator(builder)
124   Записывает в locator значение new BlobLocator(builder.ToUtf8String())
125   Возвращает true
128 Иначе
129   Записывает в locator значение default
130   Возвращает false
```

<a id="sym-13918"></a>

## GetHashCode

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V2/ExportHandle.cs, строка 139 · method

```
GetHashCode()
```

AST · строки 139–140

```
140 Результат выражения — HashCode.Combine(Packet, ExportIdx)
```

<a id="sym-13919"></a>

## HashedExportHandle

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V2/ExportHandle.cs, строка 156 · method

```
HashedExportHandle(IoHash hash, PacketHandle packet, int exportIdx)
```

Границы Ctags · строки 156–160

```
159 Записывает в _hash значение hash
```

<a id="sym-13920"></a>

## DebugProxy

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V2/Packet.cs, строка 67 · method

```
DebugProxy(Packet packet)
```

Границы Ctags · строки 67–72

```
69 Записывает в Types значение [.. Enumerable.Range(0, packet.GetTypeCount()).Select(packet.GetType)]
70 Записывает в Imports значение [.. Enumerable.Range(0, packet.GetImportCount()).Select(packet.GetImport)]
71 Записывает в Exports значение [.. Enumerable.Range(0, packet.GetExportCount()).Select(packet.GetExport)]
```

<a id="sym-13921"></a>

## GetTypeCount

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V2/Packet.cs, строка 96 · method

```
GetTypeCount()
```

AST · строки 96–101

```
98 Объявляет — ReadOnlySpan<byte> span = _data.Span;
99 Объявляет — int typeTableOffset = BinaryPrimitives.ReadInt32LittleEndian(span[8..]);
100 Возвращает BinaryPrimitives.ReadInt32LittleEndian(span[typeTableOffset..])
```

<a id="sym-13922"></a>

## GetType

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V2/Packet.cs, строка 106 · method

```
GetType(int typeIdx)
```

AST · строки 106–119

```
108 Объявляет — ReadOnlySpan<byte> span = _data.Span;
109 Объявляет — int typeTableOffset = BinaryPrimitives.ReadInt32LittleEndian(span[8..]);
111 Объявляет — int typeCount = BinaryPrimitives.ReadInt32LittleEndian(span[typeTableOffset..]);
112 Если typeIdx < 0 || typeIdx >= typeCount
114   Выбрасывает исключение — throw new IndexOutOfRangeException();
117 Объявляет — int typeOffset = typeTableOffset + sizeof(int) + typeIdx * BlobType.NumBytes;
118 Возвращает BlobType.Read(span[typeOffset..])
```

<a id="sym-13923"></a>

## GetImportCount

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V2/Packet.cs, строка 124 · method

```
GetImportCount()
```

AST · строки 124–129

```
126 Объявляет — ReadOnlySpan<byte> span = _data.Span;
127 Объявляет — int importTableOffset = BinaryPrimitives.ReadInt32LittleEndian(span[12..]);
128 Возвращает BinaryPrimitives.ReadInt32LittleEndian(span[importTableOffset..])
```

<a id="sym-13924"></a>

## GetImport

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V2/Packet.cs, строка 135 · method

```
GetImport(int importIdx)
```

AST · строки 135–152

```
137 Объявляет — ReadOnlySpan<byte> span = _data.Span;
138 Объявляет — int importTableOffset = BinaryPrimitives.ReadInt32LittleEndian(span[12..]);
140 Объявляет — int importCount = BinaryPrimitives.ReadInt32LittleEndian(span[importTableOffset..]);
141 Если importIdx < 0 || importIdx >= importCount
143   Выбрасывает исключение — throw new IndexOutOfRangeException();
146 Объявляет — int importEntryOffset = importTableOffset + sizeof(int) + importIdx * sizeof(int);
148 Объявляет — int importOffset = BinaryPrimitives.ReadInt32LittleEndian(span[importEntryOffset..]);
149 Объявляет — int importLength = BinaryPrimitives.ReadInt32LittleEndian(span[(importEntryOffset + 4)..]) - importOffset;
151 Возвращает PacketImport.Read(_data.Slice(importOffset, importLength))
```

<a id="sym-13925"></a>

## GetExportCount

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V2/Packet.cs, строка 157 · method

```
GetExportCount()
```

AST · строки 157–162

```
159 Объявляет — ReadOnlySpan<byte> span = _data.Span;
160 Объявляет — int exportTableOffset = BinaryPrimitives.ReadInt32LittleEndian(span[16..]);
161 Возвращает BinaryPrimitives.ReadInt32LittleEndian(span[exportTableOffset..])
```

<a id="sym-13926"></a>

## GetExport

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V2/Packet.cs, строка 168 · method

```
GetExport(int exportIdx)
```

AST · строки 168–185

```
170 Объявляет — ReadOnlySpan<byte> span = _data.Span;
171 Объявляет — int exportTableOffset = BinaryPrimitives.ReadInt32LittleEndian(span[16..]);
173 Объявляет — int exportCount = BinaryPrimitives.ReadInt32LittleEndian(span[exportTableOffset..]);
174 Если exportIdx < 0 || exportIdx >= exportCount
176   Выбрасывает исключение — throw new IndexOutOfRangeException();
179 Объявляет — int exportEntryOffset = exportTableOffset + sizeof(int) + exportIdx * sizeof(int);
181 Объявляет — int exportOffset = BinaryPrimitives.ReadInt32LittleEndian(span[exportEntryOffset..]);
182 Объявляет — int exportLength = BinaryPrimitives.ReadInt32LittleEndian(span[(exportEntryOffset + 4)..]) - exportOffset;
184 Возвращает new PacketExport(_data.Slice(exportOffset, exportLength))
```

<a id="sym-13927"></a>

## Encode

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V2/Packet.cs, строка 192 · method

```
Encode(BundleCompressionFormat format, IMemoryWriter writer)
```

AST · строки 192–202

```
194 Объявляет — Span<byte> signatureSpan = writer.GetSpanAndAdvance(BundleSignature.NumBytes);
195 Вызывает writer.WriteInt32(_data.Length)
196 Вызывает writer.WriteUInt8((byte)format)
198 Объявляет — int encodedLength = BundleData.Compress(format, _data, writer);
200 Объявляет — BundleSignature signature = new(BundleVersion.LatestV2, BundleSignature.NumBytes + encodedLength + sizeof(int) + 1);
201 Вызывает signature.Write(signatureSpan)
```

<a id="sym-13928"></a>

## Decode

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V2/Packet.cs, строка 207 · method

```
Decode(ReadOnlyMemory<byte> data, IMemoryAllocator<byte> allocator, object? allocationTag)
```

AST · строки 207–231

```
209 Объявляет — BundleSignature signature = BundleSignature.Read(data.Span);
210 Если signature.Version <= BundleVersion.LatestV1 || signature.Version > BundleVersion.LatestV2
212   Выбрасывает исключение — throw new InvalidOperationException($"Cannot read bundle packet; unsupported version {(int)signature.Version}");
215 Записывает в data значение data.Slice(0, signature.HeaderLength)
216 Объявляет — ReadOnlySpan<byte> span = data.Span.Slice(BundleSignature.NumBytes);
218 Объявляет — int decodedLength = BinaryPrimitives.ReadInt32LittleEndian(span);
219 Записывает в span значение span[4..]
221 Объявляет — BundleCompressionFormat format = (BundleCompressionFormat)span[0];
222 Записывает в span значение span[1..]
224 Объявляет — IMemoryOwner<byte> owner = allocator.Alloc(decodedLength, allocationTag);
225 Объявляет — Memory<byte> memory = owner.Memory.Slice(0, decodedLength);
227 Вызывает BundleData.Decompress(format, data.Slice(data.Length - span.Length), memory)
229 Объявляет — Packet packet = new(memory);
230 Возвращает RefCountedHandle.Create(packet, owner)
```

<a id="sym-13929"></a>

## PacketImport

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V2/Packet.cs, строка 239 · method

```
PacketImport(int BaseIdx, Utf8String Fragment)
```

Границы Ctags · строки 239–271

```
244 Объявляет — public const int Bias = 3;
249 Объявляет — public const int InvalidBaseIdx = -1;
254 Объявляет — public const int CurrentPacketBaseIdx = -2;
259 Объявляет — public const int CurrentBundleBaseIdx = -3;
264 Вложенное определение — public static PacketImport Read(ReadOnlyMemory<byte> data)
```

<a id="sym-13930"></a>

## DebugProxy

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V2/Packet.cs, строка 285 · method

```
DebugProxy(PacketExport export)
```

Границы Ctags · строки 285–291

```
287 Объявляет — PacketExportHeader header = export.GetHeader();
288 Записывает в TypeIdx значение header.TypeIdx
289 Записывает в Imports значение header.Imports
290 Записывает в Payload значение export.GetPayload()
```

<a id="sym-13931"></a>

## GetHeader

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V2/Packet.cs, строка 307 · method

```
GetHeader()
```

AST · строки 307–312

```
309 Объявляет — ReadOnlySpan<byte> span = Data.Span;
310 Объявляет — int payloadLength = BinaryPrimitives.ReadInt32LittleEndian(span);
311 Возвращает new PacketExportHeader(span.Slice(sizeof(int) + payloadLength))
```

<a id="sym-13932"></a>

## GetPayload

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V2/Packet.cs, строка 317 · method

```
GetPayload()
```

AST · строки 317–322

```
319 Объявляет — ReadOnlySpan<byte> span = Data.Span;
320 Объявляет — int payloadLength = BinaryPrimitives.ReadInt32LittleEndian(span);
321 Возвращает Data.Slice(sizeof(int), payloadLength)
```

<a id="sym-13933"></a>

## PacketExportHeader

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V2/Packet.cs, строка 343 · method

```
PacketExportHeader(ReadOnlySpan<byte> span)
```

Границы Ctags · строки 343–359

```
345 Объявляет — int bytesRead;
347 Записывает в TypeIdx значение (int)VarInt.ReadUnsigned(span, out bytesRead)
348 Записывает в span значение span[bytesRead..]
350 Объявляет — int numImports = (int)VarInt.ReadUnsigned(span, out bytesRead);
351 Записывает в span значение span[bytesRead..]
353 Записывает в Imports значение new int[numImports]
354 Цикл — for (int idx = 0; idx < numImports; idx++)
356   Записывает в Imports[idx] значение (int)VarInt.ReadUnsigned(span, out bytesRead)
357   Записывает в span значение span[bytesRead..]
```

<a id="sym-13934"></a>

## FlushAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V2/PacketHandle.cs, строка 26 · method

```
FlushAsync(CancellationToken cancellationToken = default)
```

Явное объявление · строки 26–26

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-13935"></a>

## ReadExportAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V2/PacketHandle.cs, строка 31 · method

```
ReadExportAsync(int exportIdx, CancellationToken cancellationToken = default)
```

Явное объявление · строки 31–31

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-13936"></a>

## TryAppendIdentifier

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V2/PacketHandle.cs, строка 36 · method

```
TryAppendIdentifier(Utf8StringBuilder builder)
```

Явное объявление · строки 36–36

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-13937"></a>

## TryAppendLocator

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V2/PacketHandle.cs, строка 41 · method

```
TryAppendLocator(Utf8StringBuilder builder)
```

AST · строки 41–51

```
43 Объявляет — BlobLocator locator;
44 Если Bundle.TryGetLocator(out locator)
46   Вызывает builder.Append(locator.Path)
47   Вызывает builder.Append('#')
48   Возвращает TryAppendIdentifier(builder)
50 Возвращает false
```

<a id="sym-13938"></a>

## FlushedPacketHandle

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V2/PacketHandle.cs, строка 83 · method

```
FlushedPacketHandle(BundleStorageNamespace storageNamespace, BundleHandle outer, int packetOffset, int packetLength, BundleCache cache)
```

Границы Ctags · строки 83–91

```
85 Записывает в _storageNamespace значение storageNamespace
87 Записывает в _outer значение outer
88 Записывает в _packetOffset значение packetOffset
89 Записывает в _packetLength значение packetLength
90 Записывает в _cache значение cache
```

<a id="sym-13939"></a>

## FlushedPacketHandle

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V2/PacketHandle.cs, строка 96 · method

```
FlushedPacketHandle(BundleStorageNamespace storageNamespace, BundleHandle outer, ReadOnlySpan<byte> fragment, BundleCache cache)
```

Границы Ctags · строки 96–107

```
98 Записывает в _storageNamespace значение storageNamespace
100 Записывает в _outer значение outer
101 Записывает в _cache значение cache
103 Если !TryParse(fragment, out _packetOffset, out _packetLength)
105   Выбрасывает исключение — throw new FormatException($"Cannot parse fragment {Encoding.UTF8.GetString(fragment)} relative to {outer}");
```

<a id="sym-13940"></a>

## TryParse

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V2/PacketHandle.cs, строка 112 · method

```
TryParse(ReadOnlySpan<byte> fragment, out int packetOffset, out int packetLength)
```

AST · строки 112–142

```
114 Если !fragment.StartsWith(s_fragmentPrefix.Span)
116   Записывает в packetOffset значение packetLength = 0
117   Возвращает false
120 Записывает в fragment значение fragment.Slice(s_fragmentPrefix.Length)
121 Если !Utf8Parser.TryParse(fragment, out packetOffset, out int numBytesRead)
123   Записывает в packetOffset значение packetLength = 0
124   Возвращает false
127 Записывает в fragment значение fragment[numBytesRead..]
128 Если fragment.Length == 0 || fragment[0] != (byte)','
130   Записывает в packetOffset значение packetLength = 0
131   Возвращает false
134 Записывает в fragment значение fragment[1..]
135 Если !Utf8Parser.TryParse(fragment, out packetLength, out numBytesRead) || numBytesRead != fragment.Length
137   Записывает в packetOffset значение packetLength = 0
138   Возвращает false
141 Возвращает true
```

<a id="sym-13941"></a>

## GetLocator

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V2/PacketHandle.cs, строка 148 · method

```
GetLocator()
```

AST · строки 148–156

```
150 Объявляет — Utf8StringBuilder builder = new();
151 Если !TryAppendLocator(builder)
153   Выбрасывает исключение — throw new NotImplementedException();
155 Возвращает builder.ToUtf8String()
```

<a id="sym-13942"></a>

## FlushAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V2/PacketHandle.cs, строка 159 · method

```
FlushAsync(CancellationToken cancellationToken = default)
```

AST · строки 159–159

```
159 Результат выражения — default
```

<a id="sym-13943"></a>

## ReadExportAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V2/PacketHandle.cs, строка 166 · method

```
ReadExportAsync(int exportIdx, CancellationToken cancellationToken = default)
```

AST · строки 166–187

```
168 Защищённый блок — try
170   Объявляет — using Lifetime<PacketReader> packetReaderHandle = await GetPacketReaderAsync(cancellationToken);
171   Возвращает packetReaderHandle.Value.ReadExport(exportIdx)
173   Обработчик исключения — catch (OperationCanceledException)
175     Выбрасывает исключение — throw;
177   Обработчик исключения — catch (ObjectNotFoundException ex)
179     Объявляет — Utf8String locator = GetLocator();
180     Выбрасывает исключение — throw new ObjectNotFoundException(ex.Key, $"Unable to read {locator}: {ex.Message}", ex);
182   Обработчик исключения — catch (Exception ex)
184     Объявляет — Utf8String locator = GetLocator();
185     Выбрасывает исключение — throw new StorageException($"Unable to read {locator}: {ex.Message}", ex);
```

<a id="sym-13944"></a>

## TryAppendIdentifier

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V2/PacketHandle.cs, строка 190 · method

```
TryAppendIdentifier(Utf8StringBuilder builder)
```

AST · строки 190–194

```
192 Вызывает AppendIdentifier(builder, _packetOffset, _packetLength)
193 Возвращает true
```

<a id="sym-13945"></a>

## AppendIdentifier

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V2/PacketHandle.cs, строка 199 · method

```
AppendIdentifier(Utf8StringBuilder builder, int packetOffset, int packetLength)
```

AST · строки 199–205

```
201 Вызывает builder.Append(s_fragmentPrefix)
202 Вызывает builder.Append(packetOffset)
203 Вызывает builder.Append((byte)',')
204 Вызывает builder.Append(packetLength)
```

<a id="sym-13946"></a>

## GetHashCode

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V2/PacketHandle.cs, строка 212 · method

```
GetHashCode()
```

AST · строки 212–213

```
213 Результат выражения — HashCode.Combine(_outer, _packetOffset)
```

<a id="sym-13947"></a>

## GetPacketReaderAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V2/PacketHandle.cs, строка 217 · method

```
GetPacketReaderAsync(CancellationToken cancellationToken = default)
```

AST · строки 217–221

```
219 Объявляет — PacketReaderCacheKey cacheKey = new(_outer, _packetOffset);
220 Возвращает await _cache.PacketReaderCache.ScopedGetOrAddAsync(cacheKey, CreatePacketReaderAsync, cancellationToken)
```

<a id="sym-13948"></a>

## CreatePacketReader

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V2/PacketHandle.cs, строка 223 · method

```
CreatePacketReader(ReadOnlyMemory<byte> encodedData)
```

AST · строки 223–228

```
225 Объявляет — PacketReaderCacheKey cacheKey = new(_outer, _packetOffset);
226 Объявляет — IRefCountedHandle<Packet> packet = Packet.Decode(encodedData, _cache.Allocator, cacheKey);
227 Возвращает new PacketReader(_storageNamespace, _cache, _outer, this, packet.Target, packet)
```

<a id="sym-13949"></a>

## CreatePacketReaderAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V2/PacketHandle.cs, строка 230 · method

```
CreatePacketReaderAsync(PacketReaderCacheKey cacheKey, CancellationToken cancellationToken)
```

AST · строки 230–239

```
232 Объявляет — using IReadOnlyMemoryOwner<byte> encodedData = await ReadEncodedPacketAsync(cancellationToken);
233 Объявляет — IRefCountedHandle<Packet> packet = Packet.Decode(encodedData.Memory, _cache.Allocator, cacheKey);
234 Вызывает Interlocked.Add(ref _storageNamespace.PacketReaderStats._numDecodedBytesRead, packet.Target.Length)
235 Операция — #pragma warning disable CA2000
236 Объявляет — PacketReader reader = new(_storageNamespace, _cache, _outer, this, packet.Target, packet);
237 Возвращает new Scoped<PacketReader>(reader)
238 Операция — #pragma warning restore CA2000
```

<a id="sym-13950"></a>

## ReadEncodedPacketAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V2/PacketHandle.cs, строка 241 · method

```
ReadEncodedPacketAsync(CancellationToken cancellationToken)
```

AST · строки 241–267

```
243 Вызывает Interlocked.Add(ref _storageNamespace.PacketReaderStats._numEncodedBytesRead, _packetLength)
245 Объявляет — int minPageIdx = _packetOffset / _cache.BundlePageSize;
246 Объявляет — int maxPageIdx = ((_packetOffset + _packetLength) + (_cache.BundlePageSize - 1)) / _cache.BundlePageSize;
249 Если maxPageIdx == minPageIdx + 1
251   Объявляет — Lifetime<IReadOnlyMemoryOwner<byte>> pageData = await ReadBundlePageAsync(minPageIdx, cancellationToken);
252   Возвращает ReadOnlyMemoryOwner.Create(pageData.Value.Memory.Slice(_packetOffset - (minPageIdx * _cache.BundlePageSize), _packetLength), pageData)
256 Объявляет — IMemoryOwner<byte> owner = PoolAllocator.Shared.Alloc(_packetLength, null);
257 Защищённый блок — try
259   Операция — await Parallel.ForEachAsync(Enumerable.Range(minPageIdx, maxPageIdx - minPageIdx), cancellationToken, async (pageIdx, ctx) => await ReadBundlePageAsync(pageIdx, owner.Memory, ctx))
260   Возвращает ReadOnlyMemoryOwner.Create<byte>(owner.Memory.Slice(0, _packetLength), owner)
262   Обработчик исключения — catch
264     Вызывает owner.Dispose()
265     Выбрасывает исключение — throw;
```

<a id="sym-13951"></a>

## ReadBundlePageAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V2/PacketHandle.cs, строка 269 · method

```
ReadBundlePageAsync(int pageIdx, CancellationToken cancellationToken)
```

AST · строки 269–273

```
271 Объявляет — BundlePageCacheKey bundlePageCacheKey = new(_outer, pageIdx);
272 Возвращает await _cache.BundlePageCache.ScopedGetOrAddAsync(bundlePageCacheKey, ReadBundlePageInternalAsync, cancellationToken)
```

<a id="sym-13952"></a>

## ReadBundlePageAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V2/PacketHandle.cs, строка 275 · method

```
ReadBundlePageAsync(int pageIdx, Memory<byte> targetMemory, CancellationToken cancellationToken)
```

AST · строки 275–286

```
277 Объявляет — using Lifetime<IReadOnlyMemoryOwner<byte>> pageData = await ReadBundlePageAsync(pageIdx, cancellationToken);
279 Объявляет — int pageBase = pageIdx * _cache.BundlePageSize;
281 Объявляет — int minOffset = Math.Max(_packetOffset, pageBase);
282 Объявляет — int maxOffset = Math.Min(_packetOffset + _packetLength, pageBase + _cache.BundlePageSize);
284 Объявляет — ReadOnlyMemory<byte> sourceMemory = pageData.Value.Memory.Slice(minOffset - pageBase, maxOffset - minOffset);
285 Вызывает sourceMemory.CopyTo(targetMemory.Slice(minOffset - _packetOffset))
```

<a id="sym-13953"></a>

## ReadBundlePageInternalAsync

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V2/PacketHandle.cs, строка 288 · method

```
ReadBundlePageInternalAsync(BundlePageCacheKey key, CancellationToken cancellationToken)
```

AST · строки 288–293

```
290 Объявляет — IReadOnlyMemoryOwner<byte> owner = await _outer.ReadAsync(key.Index * _cache.BundlePageSize, _cache.BundlePageSize, cancellationToken);
291 Вызывает Interlocked.Add(ref _storageNamespace.PacketReaderStats._numBytesRead, owner.Memory.Length)
292 Возвращает new Scoped<IReadOnlyMemoryOwner<byte>>(owner)
```

<a id="sym-13954"></a>

## GetStats

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V2/PacketReader.cs, строка 18 · method

```
GetStats(StorageStats stats)
```

AST · строки 18–23

```
20 Вызывает stats.Add("bundle.packet_reader.num_bytes_read", _numBytesRead)
21 Вызывает stats.Add("bundle.packet_reader.num_encoded_bytes_read", _numEncodedBytesRead)
22 Вызывает stats.Add("bundle.packet_reader.num_decoded_bytes_read", _numDecodedBytesRead)
```

<a id="sym-13955"></a>

## PacketReaderCacheKey

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V2/PacketReader.cs, строка 26 · method

```
PacketReaderCacheKey(BundleHandle Bundle, int Offset)
```

Границы Ctags · строки 26–30

```
28 Вложенное определение — public override string ToString()
```

<a id="sym-13956"></a>

## PacketReader

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V2/PacketReader.cs, строка 60 · method

```
PacketReader(BundleStorageNamespace storageNamespace, BundleCache cache, BundleHandle bundleHandle, FlushedPacketHandle packetHandle, Packet decodedPacket, IRefCountedHandle memoryOwner)
```

Границы Ctags · строки 60–69

```
62 Записывает в _storageNamespace значение storageNamespace
63 Записывает в _cache значение cache
64 Записывает в _bundleHandle значение bundleHandle
65 Записывает в _packetHandle значение packetHandle
66 Записывает в _decodedPacket значение decodedPacket
67 Записывает в _memoryOwner значение memoryOwner
68 Записывает в _cachedImportHandles значение new object?[_decodedPacket.GetImportCount()]
```

<a id="sym-13957"></a>

## Dispose

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V2/PacketReader.cs, строка 72 · method

```
Dispose()
```

AST · строки 72–82

```
74 Если _memoryOwner != null
76   Вызывает _memoryOwner.Dispose()
77   Записывает в _memoryOwner значение null!
80 Записывает в _decodedPacket значение null!
81 Записывает в _cachedImportHandles значение null!
```

<a id="sym-13958"></a>

## Read

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V2/PacketReader.cs, строка 87 · method

```
Read()
```

AST · строки 87–95

```
89 Объявляет — IBlobRef[] imports = new IBlobRef[_decodedPacket.GetImportCount()];
90 Цикл — for (int idx = 0; idx < imports.Length; idx++)
92   Записывает в imports[idx] значение GetImportedBlobHandle(idx)
94 Возвращает new BlobDataWithOwner(Packet.BlobType, _decodedPacket.Data, imports, _memoryOwner.AddRef())
```

<a id="sym-13959"></a>

## ReadExport

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V2/PacketReader.cs, строка 101 · method

```
ReadExport(int exportIdx)
```

AST · строки 101–122

```
103 Объявляет — PacketExport export = _decodedPacket.GetExport(exportIdx);
104 Объявляет — PacketExportHeader exportHeader = export.GetHeader();
106 Объявляет — BlobType type = _decodedPacket.GetType(exportHeader.TypeIdx);
108 Объявляет — IBlobRef[] imports = new IBlobRef[exportHeader.Imports.Length];
109 Цикл — for (int idx = 0; idx < exportHeader.Imports.Length; idx++)
111   Записывает в imports[idx] значение GetImportedBlobHandle(exportHeader.Imports[idx])
114 Если _memoryOwner == null
116   Возвращает new BlobData(type, export.GetPayload(), imports)
119 Иначе
120   Возвращает new BlobDataWithOwner(type, export.GetPayload(), imports, _memoryOwner.AddRef())
```

<a id="sym-13960"></a>

## ReadExportBody

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V2/PacketReader.cs, строка 128 · method

```
ReadExportBody(int exportIdx)
```

AST · строки 128–132

```
130 Объявляет — PacketExport export = _decodedPacket.GetExport(exportIdx);
131 Возвращает ReadOnlyMemoryOwner.Create(export.GetPayload(), _memoryOwner?.AddRef())
```

<a id="sym-13961"></a>

## GetImportedBlobHandle

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V2/PacketReader.cs, строка 137 · method

```
GetImportedBlobHandle(int blobIdx)
```

AST · строки 137–152

```
139 Объявляет — IBlobRef? blobHandle = _cachedImportHandles[blobIdx] as IBlobRef;
140 Если blobHandle is null
142   Объявляет — PacketImport blobImportInfo = _decodedPacket.GetImport(blobIdx);
143   Вызывает Trace.Assert(blobImportInfo.BaseIdx != -1)
145   Объявляет — int packetIdx = blobImportInfo.BaseIdx;
146   Объявляет — PacketHandle packetHandle = GetImportedPacketHandle(packetIdx);
148   Записывает в blobHandle значение new ExportHandle(packetHandle, blobImportInfo.Fragment)
149   Записывает в _cachedImportHandles[blobIdx] значение blobHandle
151 Возвращает blobHandle
```

<a id="sym-13962"></a>

## GetImportedPacketHandle

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V2/PacketReader.cs, строка 154 · method

```
GetImportedPacketHandle(int packetIdx)
```

AST · строки 154–174

```
156 Если packetIdx == PacketImport.CurrentPacketBaseIdx
158   Возвращает _packetHandle
161 Объявляет — PacketHandle? packetHandle = _cachedImportHandles[packetIdx] as PacketHandle;
162 Если packetHandle is null
164   Объявляет — PacketImport packetImport = _decodedPacket.GetImport(packetIdx);
165   Вызывает Trace.Assert(packetImport.BaseIdx != -1)
167   Объявляет — int bundleIdx = packetImport.BaseIdx;
168   Объявляет — BundleHandle bundleHandle = GetImportedBundleHandle(bundleIdx);
170   Записывает в packetHandle значение new FlushedPacketHandle(_storageNamespace, bundleHandle, packetImport.Fragment, _cache)
171   Записывает в _cachedImportHandles[packetIdx] значение packetHandle
173 Возвращает packetHandle
```

<a id="sym-13963"></a>

## GetImportedBundleHandle

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V2/PacketReader.cs, строка 176 · method

```
GetImportedBundleHandle(int bundleIdx)
```

AST · строки 176–193

```
178 Если bundleIdx == PacketImport.CurrentBundleBaseIdx
180   Возвращает _bundleHandle
183 Объявляет — BundleHandle? bundleHandle = _cachedImportHandles[bundleIdx] as BundleHandle;
184 Если bundleHandle is null
186   Объявляет — PacketImport bundleImport = _decodedPacket.GetImport(bundleIdx);
187   Вызывает Trace.Assert(bundleImport.BaseIdx == -1)
189   Записывает в bundleHandle значение new FlushedBundleHandle(_storageNamespace, new BlobLocator(bundleImport.Fragment.Clone()))
190   Записывает в _cachedImportHandles[bundleIdx] значение bundleHandle
192 Возвращает bundleHandle
```

<a id="sym-13964"></a>

## PacketWriter

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V2/PacketWriter.cs, строка 52 · method

```
PacketWriter(BundleHandle bundleHandle, PacketHandle packetHandle, IMemoryAllocator<byte> allocator, Lock lockObject)
```

Границы Ctags · строки 52–78

```
54 Записывает в _bundleHandle значение bundleHandle
55 Записывает в _packetHandle значение packetHandle
56 Записывает в _allocator значение allocator
57 Записывает в _lockObject значение lockObject
59 Цикл — for (int idx = 0; idx < PacketImport.Bias; idx++)
61   Вызывает _importHandles.Add(null!)
64 Записывает в _importHandles[PacketImport.CurrentBundleBaseIdx + PacketImport.Bias] значение _bundleHandle
65 Записывает в _importHandles[PacketImport.CurrentPacketBaseIdx + PacketImport.Bias] значение _packetHandle
67 Записывает в _importMap[_bundleHandle] значение PacketImport.CurrentBundleBaseIdx
68 Записывает в _importMap[_packetHandle] значение PacketImport.CurrentPacketBaseIdx
70 Записывает в _bufferHandle значение RefCountedHandle.Create(_allocator.Alloc(1024, AllocationTag))
71 Записывает в _buffer значение _bufferHandle.Target
73 Объявляет — BundleSignature signature = new(BundleVersion.LatestV2, 0);
74 Вызывает signature.Write(_buffer.Span)
76 Записывает в _length значение BundleSignature.NumBytes + (sizeof(int) * 3)
77 Вызывает _exportOffsets.Add(_length)
```

<a id="sym-13965"></a>

## Dispose

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V2/PacketWriter.cs, строка 81 · method

```
Dispose()
```

AST · строки 81–90

```
83 Записывает в _buffer значение Memory<byte>.Empty
85 Если _bufferHandle != null
87   Вызывает _bufferHandle.Dispose()
88   Записывает в _bufferHandle значение null!
```

<a id="sym-13966"></a>

## GetExportCount

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V2/PacketWriter.cs, строка 95 · method

```
GetExportCount()
```

AST · строки 95–95

```
95 Результат выражения — _exportOffsets.Count - 1
```

<a id="sym-13967"></a>

## CompleteExport

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V2/PacketWriter.cs, строка 103 · method

```
CompleteExport(int size, BlobType type, IReadOnlyList<IBlobRef> imports)
```

AST · строки 103–113

```
105 Объявляет — int[] importIndices = new int[imports.Count];
106 Цикл — for (int idx = 0; idx < imports.Count; idx++)
108   Записывает в importIndices[idx] значение FindOrAddImport(imports[idx].Innermost)
111 Объявляет — int typeIdx = FindOrAddType(type);
112 Возвращает CompleteExport(size, typeIdx, importIndices)
```

<a id="sym-13968"></a>

## CompleteExport

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V2/PacketWriter.cs, строка 121 · method

```
CompleteExport(int size, int typeIdx, int[] imports)
```

AST · строки 121–144

```
124 Вызывает BinaryPrimitives.WriteInt32LittleEndian(_buffer.Slice(_length).Span, size)
125 Обновляет _length операцией += с sizeof(int) + size
128 Объявляет — Span<byte> span = GetOutputBufferInternal(0, (imports.Length + 2) * 5).Span;
129 Объявляет — int offset = 0;
131 Обновляет offset операцией += с VarInt.WriteUnsigned(span[offset..], typeIdx)
132 Обновляет offset операцией += с VarInt.WriteUnsigned(span[offset..], imports.Length)
134 Цикл — for (int idx = 0; idx < imports.Length; idx++)
136   Обновляет offset операцией += с VarInt.WriteUnsigned(span[offset..], imports[idx])
139 Записывает в _length значение Align(_length + offset, 4)
142 Вызывает _exportOffsets.Add(_length)
143 Возвращает _exportOffsets.Count - 2
```

<a id="sym-13969"></a>

## GetExport

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V2/PacketWriter.cs, строка 151 · method

```
GetExport(int exportIdx)
```

AST · строки 151–171

```
153 Под блокировкой — lock (_lockObject)
155   Объявляет — int offset = _exportOffsets[exportIdx];
156   Объявляет — int length = _exportOffsets[exportIdx + 1] - offset;
158   Объявляет — PacketExport export = new(_buffer.Slice(offset, length));
159   Объявляет — PacketExportHeader header = export.GetHeader();
161   Объявляет — IBlobRef[] imports = new IBlobRef[header.Imports.Length];
162   Цикл — for (int idx = 0; idx < header.Imports.Length; idx++)
164     Объявляет — int importIdx = header.Imports[idx];
165     Записывает в imports[idx] значение (IBlobRef)_importHandles[importIdx + PacketImport.Bias]
168   Объявляет — IReadOnlyMemoryOwner<byte> body = ReadOnlyMemoryOwner.Create(export.GetPayload(), _bufferHandle.AddRef());
169   Возвращает new BlobDataWithOwner(_types[header.TypeIdx], body.Memory, imports, body)
```

<a id="sym-13970"></a>

## FindOrAddType

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V2/PacketWriter.cs, строка 178 · method

```
FindOrAddType(BlobType type)
```

AST · строки 178–187

```
180 Объявляет — int idx = _types.IndexOf(type);
181 Если idx == -1
183   Записывает в idx значение _types.Count
184   Вызывает _types.Add(type)
186 Возвращает idx
```

<a id="sym-13971"></a>

## AddImport

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V2/PacketWriter.cs, строка 189 · method

```
AddImport(int baseIdx, Utf8String fragment, object handle)
```

AST · строки 189–200

```
191 Объявляет — PacketImport import = new(baseIdx, fragment);
192 Объявляет — int idx = _imports.Count;
193 Вызывает _imports.Add(import)
194 Вызывает _importMap.Add(handle, idx)
196 Вызывает Debug.Assert(idx + PacketImport.Bias == _importHandles.Count)
197 Вызывает _importHandles.Add(handle)
199 Возвращает idx
```

<a id="sym-13972"></a>

## FindOrAddImportInternal

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V2/PacketWriter.cs, строка 209 · method

```
FindOrAddImportInternal(object handle)
```

AST · строки 209–257

```
211 Объявляет — int idx;
212 Если _importMap.TryGetValue(handle, out idx)
214   Возвращает idx
216 Иначе
216   Если handle is ExportHandle exportHandle
218     Объявляет — int baseIdx = FindOrAddImportInternal(exportHandle.Packet);
219     Возвращает AddImport(baseIdx, exportHandle.GetIdentifier(), handle)
221   Иначе
221     Если handle is PacketHandle packetHandle
223       Объявляет — Utf8StringBuilder builder = new();
224       Если !packetHandle.TryAppendIdentifier(builder)
226         Выбрасывает исключение — throw new NotSupportedException("Referenced blob has not been flushed to storage yet");
229       Объявляет — int baseIdx = FindOrAddImportInternal(packetHandle.Bundle);
230       Возвращает AddImport(baseIdx, builder.ToUtf8String(), handle)
232     Иначе
232       Если handle is BundleHandle bundleHandle
234         Объявляет — BlobLocator locator;
235         Если !bundleHandle.TryGetLocator(out locator)
237           Выбрасывает исключение — throw new NotSupportedException("Referenced blob has not been flushed to storage yet");
240         Объявляет — int bundleImportIdx = AddImport(-1, locator.Path, handle);
241         Вызывает _bundleImportIndices.Add(bundleImportIdx)
242         Возвращает bundleImportIdx
244       Иначе
244         Если handle is IBlobRef blobHandle
246           Объявляет — BlobLocator locator;
247           Если !blobHandle.TryGetLocator(out locator)
249             Выбрасывает исключение — throw new NotSupportedException("Referenced blob has not been flushed to storage yet");
251           Возвращает AddImport(-1, locator.Path, handle)
254         Иначе
255           Выбрасывает исключение — throw new NotSupportedException("Unknown blob type");
```

<a id="sym-13973"></a>

## GetImport

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V2/PacketWriter.cs, строка 262 · method

```
GetImport(int importIdx)
```

AST · строки 262–263

```
263 Результат выражения — (_importHandles[importIdx + PacketImport.Bias] as IBlobRef) ?? throw new InvalidOperationException("Import is not a blob handle")
```

<a id="sym-13974"></a>

## GetImportLocator

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V2/PacketWriter.cs, строка 268 · method

```
GetImportLocator(int importIdx)
```

AST · строки 268–273

```
270 Объявляет — Utf8StringBuilder builder = new();
271 Вызывает BuildImportLocator(importIdx, builder)
272 Возвращает new BlobLocator(builder.ToUtf8String())
```

<a id="sym-13975"></a>

## BuildImportLocator

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V2/PacketWriter.cs, строка 275 · method

```
BuildImportLocator(int importIdx, Utf8StringBuilder builder)
```

AST · строки 275–283

```
277 Объявляет — PacketImport import = _imports[importIdx];
278 Если import.BaseIdx != -1
280   Вызывает BuildImportLocator(import.BaseIdx, builder)
282 Вызывает builder.Append(import.Fragment)
```

<a id="sym-13976"></a>

## GetOutputBuffer

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V2/PacketWriter.cs, строка 291 · method

```
GetOutputBuffer(int usedSize, int desiredSize)
```

AST · строки 291–301

```
293 Объявляет — int totalUsedSize = 0;
294 Если usedSize > 0
296   Записывает в totalUsedSize значение sizeof(int) + usedSize
299 Объявляет — Memory<byte> memory = GetOutputBufferInternal(totalUsedSize, sizeof(int) + desiredSize);
300 Возвращает memory[4..]
```

<a id="sym-13977"></a>

## Align

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V2/PacketWriter.cs, строка 306 · method

```
Align(int value, int alignment)
```

AST · строки 306–306

```
306 Результат выражения — (value + (alignment - 1)) & ~(alignment - 1)
```

<a id="sym-13978"></a>

## GetOutputBufferInternal

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V2/PacketWriter.cs, строка 311 · method

```
GetOutputBufferInternal(int usedSize, int desiredSize)
```

AST · строки 311–328

```
313 Если _length + desiredSize > _buffer.Length
315   Под блокировкой — lock (_lockObject)
317     Объявляет — int newSize = (_length + desiredSize + 4096 + 16384) & ~16384;
319     Объявляет — IRefCountedHandle<Memory<byte>> newBufferHandle = RefCountedHandle.Create(_allocator.Alloc(newSize, AllocationTag));
320     Вызывает _buffer.Slice(0, _length + usedSize).CopyTo(newBufferHandle.Target)
321     Записывает в _buffer значение newBufferHandle.Target
322     Вызывает _bufferHandle.Dispose()
324     Записывает в _bufferHandle значение newBufferHandle
327 Возвращает _buffer.Slice(_length)
```

<a id="sym-13979"></a>

## GetOutputSpanAndAdvance

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V2/PacketWriter.cs, строка 333 · method

```
GetOutputSpanAndAdvance(int length)
```

AST · строки 333–338

```
335 Объявляет — Span<byte> span = GetOutputBufferInternal(0, length).Span;
336 Обновляет _length операцией += с length
337 Возвращает span.Slice(0, length)
```

<a id="sym-13980"></a>

## CompletePacket

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V2/PacketWriter.cs, строка 343 · method

```
CompletePacket()
```

AST · строки 343–355

```
345 Записывает в _length значение Align(_length, 4)
348 Вызывает WriteTypeTable()
349 Вызывает WriteImportTable()
350 Вызывает WriteExportTable()
353 Вызывает BinaryPrimitives.WriteInt32LittleEndian(_buffer.Span.Slice(4), _length)
354 Возвращает new Packet(_buffer.Slice(0, _length))
```

<a id="sym-13981"></a>

## WriteTypeTable

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V2/PacketWriter.cs, строка 357 · method

```
WriteTypeTable()
```

AST · строки 357–373

```
360 Вызывает BinaryPrimitives.WriteInt32LittleEndian(_buffer.Span.Slice(8), _length)
363 Объявляет — Span<byte> span = GetOutputSpanAndAdvance(sizeof(int) + _types.Count * BlobType.NumBytes);
365 Вызывает BinaryPrimitives.WriteInt32LittleEndian(span, _types.Count)
366 Записывает в span значение span[4..]
368 Перебор — foreach (BlobType type in _types)
370   Вызывает type.Write(span)
371   Записывает в span значение span[IoHash.NumBytes..]
```

<a id="sym-13982"></a>

## WriteImportTable

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V2/PacketWriter.cs, строка 375 · method

```
WriteImportTable()
```

AST · строки 375–410

```
378 Вызывает BinaryPrimitives.WriteInt32LittleEndian(_buffer.Span.Slice(12), _length)
381 Объявляет — int importDataLength = 0;
382 Перебор — foreach (PacketImport import in _imports)
384   Обновляет importDataLength операцией += с VarInt.MeasureUnsigned(import.BaseIdx + PacketImport.Bias) + import.Fragment.Length
386 Записывает в importDataLength значение Align(importDataLength, 4)
389 Объявляет — int importHeaderLength = (_imports.Count + 2) * sizeof(int);
390 Объявляет — int importDataOffset = _length + importHeaderLength;
391 Объявляет — Span<byte> span = GetOutputSpanAndAdvance(importHeaderLength + importDataLength);
394 Вызывает BinaryPrimitives.WriteInt32LittleEndian(span, _imports.Count)
395 Записывает в span значение span[4..]
397 Перебор — foreach (PacketImport import in _imports)
399   Вызывает BinaryPrimitives.WriteInt32LittleEndian(span, importDataOffset)
400   Записывает в span значение span[4..]
402   Объявляет — Span<byte> baseSpan = _buffer.Span.Slice(importDataOffset);
403   Обновляет importDataOffset операцией += с VarInt.WriteUnsigned(baseSpan, import.BaseIdx + PacketImport.Bias)
405   Объявляет — Span<byte> fragmentSpan = _buffer.Span.Slice(importDataOffset);
406   Вызывает import.Fragment.Span.CopyTo(fragmentSpan)
407   Обновляет importDataOffset операцией += с import.Fragment.Length
409 Вызывает BinaryPrimitives.WriteInt32LittleEndian(span, importDataOffset)
```

<a id="sym-13983"></a>

## WriteExportTable

Source/Programs/Shared/EpicGames.Horde/Storage/Bundles/V2/PacketWriter.cs, строка 412 · method

```
WriteExportTable()
```

AST · строки 412–425

```
415 Вызывает BinaryPrimitives.WriteInt32LittleEndian(_buffer.Span.Slice(16), _length)
418 Объявляет — Span<int> span = MemoryMarshal.Cast<byte, int>(GetOutputSpanAndAdvance((_exportOffsets.Count + 1) * sizeof(int)));
420 Записывает в span[0] значение _exportOffsets.Count - 1
421 Цикл — for (int idx = 0; idx < _exportOffsets.Count; idx++)
423   Записывает в span[idx + 1] значение _exportOffsets[idx]
```

<a id="sym-13984"></a>

## StartReadAsync

Source/Programs/Shared/EpicGames.Horde/Storage/ContentChunker.cs, строка 53 · method

```
StartReadAsync(Memory<byte> memory, CancellationToken cancellationToken = default)
```

Явное объявление · строки 53–53

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-13985"></a>

## FileChunkerSource

Source/Programs/Shared/EpicGames.Horde/Storage/ContentChunker.cs, строка 72 · method

```
FileChunkerSource(FileInfo fileInfo, object? userData)
```

Границы Ctags · строки 72–76

```
74 Записывает в _fileInfo значение fileInfo
75 Записывает в _userData значение userData
```

<a id="sym-13986"></a>

## StartReadAsync

Source/Programs/Shared/EpicGames.Horde/Storage/ContentChunker.cs, строка 83 · method

```
StartReadAsync(Memory<byte> memory, CancellationToken cancellationToken = default)
```

AST · строки 83–88

```
85 Объявляет — long offset = _offset;
86 Обновляет _offset операцией += с memory.Length
87 Возвращает Task.FromResult(HandleReadAsync(offset, memory, cancellationToken))
```

<a id="sym-13987"></a>

## HandleReadAsync

Source/Programs/Shared/EpicGames.Horde/Storage/ContentChunker.cs, строка 91 · method

```
HandleReadAsync(long offset, Memory<byte> memory, CancellationToken cancellationToken)
```

AST · строки 91–99

```
93 Объявляет — using PlatformFileLock? platformFileLock = await PlatformFileLock.CreateAsync(cancellationToken);
95 Объявляет — FileStreamOptions options = new() { Mode = FileMode.Open, Access = FileAccess.Read, Options = FileOptions.Asynchronous };
96 Объявляет — using FileStream stream = _fileInfo.Open(options);
97 Вызывает stream.Seek(offset, SeekOrigin.Begin)
98 Операция — await stream.ReadExactlyAsync(memory, cancellationToken)
```

<a id="sym-13988"></a>

## StartReadAsync

Source/Programs/Shared/EpicGames.Horde/Storage/ContentChunker.cs, строка 120 · method

```
StartReadAsync(Memory<byte> memory, CancellationToken cancellationToken = default)
```

AST · строки 120–125

```
122 Вызывает _data.Slice(_offset, memory.Length).CopyTo(memory)
123 Обновляет _offset операцией += с memory.Length
124 Возвращает Task.FromResult(Task.CompletedTask)
```

<a id="sym-13989"></a>

## MoveNextAsync

Source/Programs/Shared/EpicGames.Horde/Storage/ContentChunker.cs, строка 153 · method

```
MoveNextAsync(CancellationToken cancellationToken = default)
```

Явное объявление · строки 153–153

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-13990"></a>

## Output

Source/Programs/Shared/EpicGames.Horde/Storage/ContentChunker.cs, строка 176 · method

```
Output(SerialBuzHashChunker pipeline, ChunkerSource input)
```

Границы Ctags · строки 176–180

```
178 Записывает в _pipeline значение pipeline
179 Записывает в Input значение input
```

<a id="sym-13991"></a>

## MoveNextAsync

Source/Programs/Shared/EpicGames.Horde/Storage/ContentChunker.cs, строка 183 · method

```
MoveNextAsync(CancellationToken cancellationToken = default)
```

AST · строки 183–184

```
184 Результат выражения — _pipeline.MoveNextAsync(Input, this, cancellationToken)
```

<a id="sym-13992"></a>

## SerialBuzHashChunker

Source/Programs/Shared/EpicGames.Horde/Storage/ContentChunker.cs, строка 208 · method

```
SerialBuzHashChunker(AsyncPipeline pipeline, Memory<byte> buffer, LeafChunkedDataNodeOptions options)
```

Границы Ctags · строки 208–216

```
210 Записывает в _buffer значение buffer
211 Записывает в _sourceChannel значение Channel.CreateUnbounded<ChunkerSource>()
212 Записывает в _outputChannel значение Channel.CreateUnbounded<ChunkerOutput>()
213 Записывает в _options значение options
215 Записывает в _ значение pipeline.AddTask(ProcessInputAsync)
```

<a id="sym-13993"></a>

## ProcessInputAsync

Source/Programs/Shared/EpicGames.Horde/Storage/ContentChunker.cs, строка 218 · method

```
ProcessInputAsync(CancellationToken cancellationToken)
```

AST · строки 218–240

```
220 Объявляет — ChannelReader<ChunkerSource> inputReader = _sourceChannel.Reader;
221 Объявляет — ChannelWriter<ChunkerOutput> outputWriter = _outputChannel.Writer;
223 Цикл с условием — while (await inputReader.WaitToReadAsync(cancellationToken))
225   Цикл с условием — while (inputReader.TryRead(out ChunkerSource? input))
227     Объявляет — Output output = new(this, input);
228     Если input.Length > 0
230       Под блокировкой — lock (_order)
232         Вызывает _order.Enqueue(output)
235     Операция — await outputWriter.WriteAsync(output, cancellationToken)
239 Вызывает outputWriter.Complete()
```

<a id="sym-13994"></a>

## MoveNextAsync

Source/Programs/Shared/EpicGames.Horde/Storage/ContentChunker.cs, строка 242 · method

```
MoveNextAsync(ChunkerSource input, Output output, CancellationToken cancellationToken)
```

AST · строки 242–299

```
244 Объявляет — bool firstOutput = output._firstOutput;
245 Записывает в output._firstOutput значение false
247 Если output._outputOffset == output.Input.Length
249   Записывает в output._data значение ReadOnlyMemory<byte>.Empty
250   Возвращает firstOutput
253 Иначе
254   Под блокировкой — lock (_order)
256     Цикл с условием — while (_order.TryPeek(out Output? current) && current._outputOffset == current.Input.Length)
258       Вызывает _order.Dequeue()
260     Если output != _order.Peek()
262       Выбрасывает исключение — throw new InvalidOperationException();
267   Обновляет _bufferOffset операцией += с _chunkLength
268   Обновляет _bufferLength операцией -= с _chunkLength
271   Если _bufferLength < _options.MaxSize
274     Если _bufferOffset > 0
276       Объявляет — Memory<byte> source = _buffer.Slice(_bufferOffset, _bufferLength);
277       Вызывает source.CopyTo(_buffer)
278       Записывает в _bufferOffset значение 0
282     Объявляет — int readLength = (int)Math.Min(input.Length - output._inputOffset, _buffer.Length - _bufferLength);
283     Если readLength > 0
285       Объявляет — Task readTask = await input.StartReadAsync(_buffer.Slice(_bufferLength, readLength), cancellationToken);
286       Операция — await readTask
288       Обновляет output._inputOffset операцией += с readLength
289       Обновляет _bufferLength операцией += с readLength
294   Записывает в _chunkLength значение BuzHash.FindChunkLength(_buffer.Span.Slice(_bufferOffset, _bufferLength), _options.MinSize, _options.MaxSize, _options.TargetSize, out output._rollingHash)
295   Записывает в output._data значение _buffer.Slice(_bufferOffset, _chunkLength)
296   Обновляет output._outputOffset операцией += с _chunkLength
297   Возвращает true
```

<a id="sym-13995"></a>

## InputRequest

Source/Programs/Shared/EpicGames.Horde/Storage/ContentChunker.cs, строка 309 · method

```
InputRequest(ChunkerSource Input, TaskCompletionSource<Block> FirstBlockTcs)
```

Явное объявление · строки 309–309

```
309 Первичный конструктор типа InputRequest. При создании экземпляра передаются параметры (ChunkerSource Input, TaskCompletionSource<Block> FirstBlockTcs). Вид объявления — record_declaration.
```

<a id="sym-13996"></a>

## BlockRequest

Source/Programs/Shared/EpicGames.Horde/Storage/ContentChunker.cs, строка 310 · method

```
BlockRequest(int BufferOffset, int Length, Task ReadTask, TaskCompletionSource<Block> BlockTcs, Task<Block>? NextBlock)
```

Явное объявление · строки 310–310

```
310 Первичный конструктор типа BlockRequest. При создании экземпляра передаются параметры (int BufferOffset, int Length, Task ReadTask, TaskCompletionSource<Block> BlockTcs, Task<Block>? NextBlock). Вид объявления — record_declaration.
```

<a id="sym-13997"></a>

## Block

Source/Programs/Shared/EpicGames.Horde/Storage/ContentChunker.cs, строка 311 · method

```
Block(int BufferOffset, int Length, List<(int, uint)> Boundaries, Task<Block>? Next)
```

Явное объявление · строки 311–311

```
311 Первичный конструктор типа Block. При создании экземпляра передаются параметры (int BufferOffset, int Length, List<(int, uint)> Boundaries, Task<Block>? Next). Вид объявления — record_declaration.
```

<a id="sym-13998"></a>

## RingBuffer

Source/Programs/Shared/EpicGames.Horde/Storage/ContentChunker.cs, строка 324 · method

```
RingBuffer(Memory<byte> data, int wrapSize)
```

Границы Ctags · строки 324–328

```
326 Записывает в _data значение data
327 Записывает в _wrapSize значение wrapSize
```

<a id="sym-13999"></a>

## GetData

Source/Programs/Shared/EpicGames.Horde/Storage/ContentChunker.cs, строка 330 · method

```
GetData(int offset, int length)
```

AST · строки 330–331

```
331 Результат выражения — _data.Slice(offset, length)
```

<a id="sym-14000"></a>

## AllocAsync

Source/Programs/Shared/EpicGames.Horde/Storage/ContentChunker.cs, строка 333 · method

```
AllocAsync(int blockSize, CancellationToken cancellationToken)
```

AST · строки 333–367

```
335 Если blockSize > _wrapSize
337   Выбрасывает исключение — throw new ArgumentException($"Requested block size is too large ({blockSize} > {_wrapSize})", nameof(blockSize));
340 Цикл — for (; ; )
342   Объявляет — Task freeTask = _freeEvent.Task;
344   Под блокировкой — lock (_lockObject)
347     Объявляет — int allocResult = _head;
348     Объявляет — int allocLength = blockSize;
349     Если _head + blockSize > _wrapSize
351       Записывает в allocResult значение 0
352       Обновляет allocLength операцией += с (_wrapSize - _head)
356     Если _size + allocLength <= _wrapSize
358       Записывает в _head значение allocResult + blockSize
359       Обновляет _size операцией += с allocLength
360       Возвращает allocResult
365   Операция — await freeTask.WaitAsync(cancellationToken)
```

