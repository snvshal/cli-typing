use rand::seq::SliceRandom;

const WORDS: &[&str] = &[
    "the", "be", "to", "of", "and", "a", "in", "that", "have", "it", "for", "not", "on", "with",
    "he", "as", "you", "do", "at", "this", "but", "his", "by", "from", "they", "we", "say", "her",
    "she", "or", "an", "will", "my", "one", "all", "would", "there", "their", "what", "so", "up",
    "out", "if", "about", "who", "get", "which", "go", "me", "when", "make", "can", "like", "time",
    "no", "just", "him", "know", "take", "people", "into", "year", "your", "good", "some", "could",
    "them", "see", "other", "than", "then", "now", "look", "only", "come", "its", "over", "think",
    "also", "back", "after", "use", "two", "how", "our", "work", "first", "well", "way", "even",
    "new", "want", "because", "any", "these", "give", "day", "most", "us", "great", "between",
    "need", "large", "often", "hand", "high", "place", "small", "under", "long", "right", "still",
    "last", "here", "ask", "very", "try", "keep", "put", "start", "always", "every", "own",
    "while", "mean", "might", "show", "part", "world", "tell", "set", "life", "change", "play",
    "found", "house", "point", "page", "letter", "mother", "answer", "found", "study", "still",
    "learn", "should", "country", "world", "every", "city", "tree", "cross", "farm", "garden",
    "shop", "metal", "wood", "fire", "water", "wind", "earth", "light", "dark", "sound", "music",
    "color", "shape", "force", "move", "open", "close", "begin", "bring", "build", "carry",
    "catch", "drive", "fight", "fly", "grow", "hold", "jump", "lead", "leave", "lose", "love",
    "make", "mark", "miss", "move", "offer", "open", "plant", "point", "prove", "pull", "push",
    "raise", "reach", "read", "ride", "ring", "rise", "roll", "rule", "run", "save", "search",
    "send", "serve", "settle", "shake", "shine", "shoot", "show", "sing", "sit", "sleep", "slide",
    "speak", "spend", "stand", "start", "stay", "step", "stop", "suit", "supply", "swim", "take",
    "talk", "teach", "tell", "think", "throw", "touch", "train", "travel", "try", "turn", "use",
    "visit", "wait", "walk", "want", "warm", "wash", "watch", "win", "wish", "work", "write",
];

const PASSAGES: &[&str] = &[
    "The quick brown fox jumps over the lazy dog. This sentence contains every letter of the alphabet, making it a classic choice for typing practice. Give it a try and see how fast you can type it without making any mistakes.",
    "In the middle of a vast forest, there stood a tall oak tree. Its branches stretched toward the sky like arms reaching for the stars. Beneath its shade, a small stream flowed gently, carrying leaves and memories downstream.",
    "The sun set behind the mountains, painting the sky in shades of orange and pink. Birds returned to their nests, and the world grew quiet. It was that peaceful moment between day and night when everything felt perfectly still.",
    "Technology moves at an incredible pace. What seemed impossible yesterday is common today, and today's innovations will be tomorrow's foundations. Adapting to change is not just a skill but a necessity in the modern world.",
    "Reading is to the mind what exercise is to the body. A good book can transport you to another world, teach you something new, or show you a different perspective on life. Every page turned is a step toward growth.",
    "Success is not the key to happiness. Happiness is the key to success. If you love what you are doing, you will be successful. This simple truth is easy to forget when chasing goals and ambitions.",
    "The ocean waves crashed against the shore with a steady rhythm. Seagulls called out overhead as the salty breeze carried the scent of adventure. Each footprint in the sand would soon be washed away, a reminder of nature's gentle persistence.",
    "Coding is the art of telling a computer what to do. Like any language, it takes practice to become fluent. The best programmers are not those who know every syntax detail, but those who know how to solve problems creatively.",
    "A journey of a thousand miles begins with a single step. The hardest part of any task is often just starting. Once you begin, momentum carries you forward, and the path ahead becomes clearer with each step you take.",
    "In the quiet moments of early morning, the world feels full of possibility. The coffee is hot, the day is fresh, and anything seems achievable. This is the time when dreams are born and plans are made.",
];

pub fn random_words(count: usize) -> String {
    let mut rng = rand::thread_rng();
    let mut result = Vec::with_capacity(count);
    for _ in 0..count {
        if let Some(word) = WORDS.choose(&mut rng) {
            result.push(word.to_string());
        }
    }
    result.join(" ")
}

pub fn random_passage() -> String {
    let mut rng = rand::thread_rng();
    PASSAGES
        .choose(&mut rng)
        .map(|s| s.to_string())
        .unwrap_or_else(|| PASSAGES[0].to_string())
}
