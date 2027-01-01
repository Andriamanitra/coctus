mod common;

use indoc::indoc;

fn test_stub_builder(generator: &str, expected: &str) {
    common::test_stub_builder("clojure", generator, expected);
}

#[test]
fn test_stub_summary() {
    let generator = common::SUMMARY_GENERATOR;
    let expected = indoc! {r##"
        (ns Solution
          (:require [clojure.string :as str])
          (:gen-class))

        (defn debug [msg] (binding [*out* *err*] (println msg)))

        ;; This is the statement

        (defn -main [& args]
          (let [;; An input comment over anInt
                an-int (Integer/parseInt (read-line))
                a-float (Float/parseFloat (read-line))
                long (Long/parseLong (read-line))
                a-word (read-line)
                boolean (not= "0" (read-line))
                abc1abc-1a-bc1ab-c1abc-1 (Integer/parseInt (read-line))
                string (read-line)
                [an-int-2 a-float-2 long-2 a-word-2 boolean-2] (filter #(not-empty %) (str/split (read-line) #" "))
                an-int-2 (Integer/parseInt an-int-2)
                a-float-2 (Float/parseFloat a-float-2)
                long-2 (Long/parseLong long-2)
                boolean-2 (not= "0" boolean-2)]
            (dotimes [i an-int]
              (let [x (Integer/parseInt (read-line))]
                ()))
            (dotimes [i an-int]
              (let [[x f] (filter #(not-empty %) (str/split (read-line) #" "))
                    x (Integer/parseInt x)
                    f (Float/parseFloat f)]
                ()))
            (dotimes [i an-int]
              (dotimes [j an-int]
                (let [[x y] (map #(Integer/parseInt %) (filter #(not-empty %) (str/split (read-line) #" ")))]
                  ())))
            (doseq [x (map #(Integer/parseInt %) (filter #(not-empty %) (str/split (read-line) #" ")))]
              ())
            (doseq [w (filter #(not-empty %) (str/split (read-line) #" "))]
              ())
            (doseq [[x f w] (map (fn [[x f w]] [(Integer/parseInt x) (Float/parseFloat f) w]) (partition 3 (filter #(not-empty %) (str/split (read-line) #" "))))]
              ())
            ;; An output comment
            (println "result")
            (println an-int a-float long boolean)
            (println a-word "literal" string)))
    "##};

    test_stub_builder(generator, expected);
}
