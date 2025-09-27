// Tower gives you a collection of ready-made middlewares (timeout, retry, load-shed, buffer, concurrency-limit,
// tracing, etc.), all built on the same Service trait.

// ✅ If you want, you just plug them in and save yourself time.
// ✅ If you don’t like how they work, you can write your own middleware (by implementing Service) and still chain it with Tower’s ones.
// ✅ Because everything follows the same trait, they compose cleanly (like Lego).

// So in short:
// 👉 Tower = a framework for services + reusable middleware library.

// in a real server you often need extra features:
// retries
// rate limiting
// timeouts
// load shedding
// tracing/logging
// backpressure (don’t overload the server)
// async pipelines (futures that may not be ready immediately)
// You could sprinkle these everywhere by hand, but it quickly becomes messy.

// . What is ServiceBuilder?

// Think of ServiceBuilder as a middleware pipeline builder.

// In Express.js, you might do:

// app.use(loggingMiddleware);
// app.use(corsMiddleware);

// → That’s stacking middleware.
// In Axum, ServiceBuilder does exactly that, but in a type-safe way.

// 2. What is .layer(...)?

// Each .layer(...) adds one middleware (called a Layer) to the stack.

// Middleware wrap around your app like onions layers 🧅:
// First added → wraps inside.
// Next added → wraps outside.

// SOME Middlewares
// TraceLayer::new_for_http()

//     Provided by tower-http.
//     Logs every incoming HTTP request and response (like request method, path, status code).
//     Good for debugging / monitoring.

// b) CorsLayer::permissive()

//     Handles CORS (Cross-Origin Resource Sharing).
//     permissive means: allow everything → any origin, any method, any headers.
//     Useful for local dev, but in production you’d restrict it.
