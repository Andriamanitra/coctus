mod common;

fn test_stub_builder(generator: &str, expected: &str) {
    common::test_stub_builder("clojure", generator, expected);
}

#[test]
fn test_stub_summary() {
    let generator = "";
    let expected = r##"(ns Solution
  (:require [clojure.string :as str])
  (:gen-class))

(defn output [msg] (println msg) (flush))
(defn debug [msg] (binding [*out* *err*] (println msg) (flush)))


(defn -main [& args]
)
"##;

    test_stub_builder(generator, expected);
}
